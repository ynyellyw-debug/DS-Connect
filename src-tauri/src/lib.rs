pub mod bumpers;
pub mod dsp;
pub mod dualsense;
pub mod gyro;
pub mod profiles;
pub mod router;
pub mod triggers;
pub mod usb_polling;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use serde::Serialize;
use tauri::State;

use bumpers::{
    builtin_switch_presets, BumperConfig, HardwareSwitchConfig, SwitchPresetInfo,
};
use dsp::{
    builtin_module_presets, builtin_presets, CurvePoint, CurvePreset, DualStickModuleConfig,
    ModulePresetInfo, RcFilterConfig, SnapbackFilterConfig, StickCalibration, StickConfig,
};
#[cfg(test)]
use dsp::AnalogModuleKind;
use dualsense::LightbarConfig;
use gyro::{
    builtin_gyro_presets, GyroCalibration, GyroCalibrationSession, GyroCalibrationSnapshot,
    GyroConfig, GyroPreset,
};
use profiles::RcFilterPreset;
use router::{
    build_quick_profile, check_hidhide_installed, spawn_engine_thread, CalibrationSession,
    CalibrationSnapshot, ModuleProbeResult, ModuleProbeSession, ModuleProbeSnapshot, OutputMode,
    ProfileState, RouterState, StickSide, TelemetryFrame,
};
use triggers::{
    builtin_trigger_presets, DualTriggerHardwareConfig, TriggerConfig, TriggerPresetInfo,
};

struct AppState(Arc<Mutex<RouterState>>);

fn lock_state(state: &Mutex<RouterState>) -> std::sync::MutexGuard<'_, RouterState> {
    state.lock().unwrap_or_else(|p| p.into_inner())
}

#[derive(Serialize)]
struct StoreSnapshot {
    active_index: usize,
    profiles: Vec<ProfileState>,
    filter_presets: Vec<RcFilterPreset>,
    hardware_modules: DualStickModuleConfig,
    hardware_triggers: DualTriggerHardwareConfig,
    hardware_switches: HardwareSwitchConfig,
    storage_path: String,
}

fn snapshot_from_guard(guard: &RouterState) -> StoreSnapshot {
    StoreSnapshot {
        active_index: guard.store.active_index,
        profiles: guard.store.profiles.clone(),
        filter_presets: guard.store.filter_presets.clone(),
        hardware_modules: guard.store.hardware_modules.clone(),
        hardware_triggers: guard.store.hardware_triggers.clone(),
        hardware_switches: guard.store.hardware_switches,
        storage_path: guard.store_path.to_string_lossy().into_owned(),
    }
}

#[tauri::command]
fn get_profile_store(state: State<AppState>) -> StoreSnapshot {
    let guard = lock_state(&state.0);
    snapshot_from_guard(&guard)
}

#[tauri::command]
fn save_profiles(state: State<AppState>) -> Result<(), String> {
    let (path, snapshot) = {
        let guard = lock_state(&state.0);
        (guard.store_path.clone(), guard.store.clone())
    };
    profiles::save_to_path(&path, &snapshot)
}

#[tauri::command]
fn create_profile(state: State<AppState>, name: String) -> Result<StoreSnapshot, String> {
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        guard.store.create_from_active(name);
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), snapshot_from_guard(&guard))
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn create_quick_profile(state: State<AppState>, kind: String) -> Result<StoreSnapshot, String> {
    let tpl = build_quick_profile(&kind).ok_or_else(|| format!("Unknown quick profile: {kind}"))?;
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        if let Some(pos) = guard.store.profiles.iter().position(|p| p.name == tpl.name) {
            guard.store.profiles[pos] = tpl;
            guard.store.active_index = pos;
        } else {
            if guard.store.profiles.len() >= profiles::MAX_PROFILES {
                return Err(format!("Maximum profile limit ({}) reached", profiles::MAX_PROFILES));
            }
            guard.store.profiles.push(tpl);
            guard.store.active_index = guard.store.profiles.len() - 1;
        }
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), snapshot_from_guard(&guard))
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn switch_profile(state: State<AppState>, index: usize) -> Result<StoreSnapshot, String> {
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        if !guard.store.switch_to(index) {
            return Err("Invalid profile index".to_string());
        }
        guard.force_ui_emit = true;
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), snapshot_from_guard(&guard))
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn rename_profile(
    state: State<AppState>,
    index: usize,
    name: String,
) -> Result<StoreSnapshot, String> {
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        if !guard.store.rename(index, name) {
            return Err("Invalid profile index or empty name".to_string());
        }
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), snapshot_from_guard(&guard))
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn delete_profile(state: State<AppState>, index: usize) -> Result<StoreSnapshot, String> {
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        if !guard.store.delete(index) {
            return Err("Cannot delete the last remaining profile".to_string());
        }
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), snapshot_from_guard(&guard))
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn import_profile(
    state: State<AppState>,
    profile: ProfileState,
    replace_active: bool,
) -> Result<StoreSnapshot, String> {
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        guard.store.import_profile(profile, replace_active)?;
        guard.force_ui_emit = true;
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), snapshot_from_guard(&guard))
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn create_filter_preset(
    state: State<AppState>,
    name: String,
    rc_filter: RcFilterConfig,
    snapback_filter: SnapbackFilterConfig,
) -> Result<(String, StoreSnapshot), String> {
    let (created_id, path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        let id = guard
            .store
            .create_filter_preset(name, rc_filter, snapback_filter)?;
        (
            id,
            guard.store_path.clone(),
            guard.store.clone(),
            snapshot_from_guard(&guard),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok((created_id, ui_snap))
}

#[tauri::command]
fn rename_filter_preset(
    state: State<AppState>,
    id: String,
    name: String,
) -> Result<StoreSnapshot, String> {
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        guard.store.rename_filter_preset(&id, name)?;
        (
            guard.store_path.clone(),
            guard.store.clone(),
            snapshot_from_guard(&guard),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn delete_filter_preset(state: State<AppState>, id: String) -> Result<StoreSnapshot, String> {
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        guard.store.delete_filter_preset(&id)?;
        (
            guard.store_path.clone(),
            guard.store.clone(),
            snapshot_from_guard(&guard),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn update_stick_config(state: State<AppState>, side: StickSide, mut config: StickConfig) {
    config.sanitize_finite();
    let mut guard = lock_state(&state.0);
    let active = guard.store.active_mut();
    match side {
        StickSide::Left => active.left_stick = config,
        StickSide::Right => active.right_stick = config,
    }
    guard.force_ui_emit = true;
    guard.bump_revision();
}

#[tauri::command]
fn update_trigger_config(state: State<AppState>, side: StickSide, mut config: TriggerConfig) {
    config.sanitize_finite();
    let mut guard = lock_state(&state.0);
    let active = guard.store.active_mut();
    match side {
        StickSide::Left => active.left_trigger = config,
        StickSide::Right => active.right_trigger = config,
    }
    guard.force_ui_emit = true;
    guard.bump_revision();
}

#[tauri::command]
fn update_bumper_config(state: State<AppState>, side: StickSide, mut config: BumperConfig) {
    config.sanitize_finite();
    let mut guard = lock_state(&state.0);
    let active = guard.store.active_mut();
    match side {
        StickSide::Left => active.left_bumper = config,
        StickSide::Right => active.right_bumper = config,
    }
    guard.force_ui_emit = true;
    guard.bump_revision();
}

#[tauri::command]
fn update_gyro_config(state: State<AppState>, mut config: GyroConfig) {
    config.sanitize_finite();
    let mut guard = lock_state(&state.0);
    guard.store.active_mut().gyro = config;
    guard.force_ui_emit = true;
    guard.bump_revision();
}

#[tauri::command]
fn update_lightbar_config(state: State<AppState>, config: LightbarConfig) {
    let mut guard = lock_state(&state.0);
    guard.store.active_mut().lightbar = config;
    guard.force_ui_emit = true;
    guard.bump_revision();
}

#[tauri::command]
fn set_ui_telemetry_mode(
    state: State<AppState>,
    active: bool,
    focused: Option<bool>,
    wave_active: bool,
) {
    let next_focused = active && focused.unwrap_or(true);
    let mut trimmed = false;
    {
        let mut guard = lock_state(&state.0);
        let waking = active && !guard.ui_active;
        if (!active && guard.ui_active) || (guard.ui_focused && !next_focused) {
            trimmed = true;
        }
        guard.ui_active = active;
        guard.ui_focused = next_focused;
        guard.ui_wave_active = active && wave_active;
        if waking {
            guard.force_ui_emit = true;
        }
    }
    if trimmed {
        trim_idle_working_set();
    }
}

fn trim_idle_working_set() {
    #[cfg(target_os = "windows")]
    unsafe {
        use winapi::um::handleapi::CloseHandle;
        use winapi::um::memoryapi::SetProcessWorkingSetSizeEx;
        use winapi::um::processthreadsapi::{GetCurrentProcess, GetCurrentProcessId, OpenProcess};
        use winapi::um::winnt::PROCESS_SET_QUOTA;

        let _ = SetProcessWorkingSetSizeEx(GetCurrentProcess(), usize::MAX, usize::MAX, 0);

        for child_pid in collect_descendant_pids(GetCurrentProcessId()) {
            let h = OpenProcess(PROCESS_SET_QUOTA, 0, child_pid);
            if !h.is_null() {
                let _ = SetProcessWorkingSetSizeEx(h, usize::MAX, usize::MAX, 0);
                CloseHandle(h);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn collect_descendant_pids(root_pid: u32) -> Vec<u32> {
    use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
    use winapi::um::tlhelp32::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                pairs.push((entry.th32ProcessID, entry.th32ParentProcessID));
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);

        // Walk all descendant generations so WebView2 Manager -> Browser -> GPU/Renderer children are captured.
        let mut tree_pids: Vec<u32> = Vec::new();
        let mut cursor = 0usize;
        loop {
            let target_parent = if cursor == 0 {
                root_pid
            } else if cursor - 1 < tree_pids.len() {
                tree_pids[cursor - 1]
            } else {
                break;
            };
            for &(pid, ppid) in &pairs {
                if ppid == target_parent && pid != root_pid && !tree_pids.contains(&pid) {
                    tree_pids.push(pid);
                }
            }
            cursor += 1;
        }
        tree_pids
    }
}

#[tauri::command]
fn list_gyro_presets() -> Vec<GyroPreset> {
    builtin_gyro_presets()
}

#[tauri::command]
fn start_gyro_calibration(state: State<AppState>) -> GyroCalibrationSnapshot {
    let mut guard = lock_state(&state.0);
    let target = if guard.latest_telemetry.connected { 240 } else { 40 };
    let sess = GyroCalibrationSession::start(target);
    let snap = sess.snapshot();
    guard.gyro_calibration_session = Some(sess);
    snap
}

#[tauri::command]
fn finish_gyro_calibration(state: State<AppState>) -> Result<GyroConfig, String> {
    let (path, snapshot, updated) = {
        let mut guard = lock_state(&state.0);
        if let Some(sess) = guard.gyro_calibration_session.take() {
            let prev = guard.store.active().gyro.calibration;
            guard.store.active_mut().gyro.calibration = sess.apply_to(&prev);
            guard.bump_revision();
        }
        (
            guard.store_path.clone(),
            guard.store.clone(),
            guard.store.active().gyro.clone(),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(updated)
}

#[tauri::command]
fn cancel_gyro_calibration(state: State<AppState>) {
    let mut guard = lock_state(&state.0);
    guard.gyro_calibration_session = None;
}

#[tauri::command]
fn reset_gyro_calibration(state: State<AppState>) -> Result<GyroConfig, String> {
    let (path, snapshot, updated) = {
        let mut guard = lock_state(&state.0);
        guard.gyro_calibration_session = None;
        guard.store.active_mut().gyro.calibration = GyroCalibration::default();
        guard.bump_revision();
        (
            guard.store_path.clone(),
            guard.store.clone(),
            guard.store.active().gyro.clone(),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(updated)
}

#[tauri::command]
fn set_simulated_gyro(state: State<AppState>, pitch_dps: f64, yaw_dps: f64, roll_dps: f64) {
    if !pitch_dps.is_finite() || !yaw_dps.is_finite() || !roll_dps.is_finite() {
        return;
    }
    let mut guard = lock_state(&state.0);
    guard.sim_gyro = [pitch_dps, yaw_dps, roll_dps];
}

#[tauri::command]
fn sample_curve(mut config: StickConfig, steps: usize) -> Vec<CurvePoint> {
    config.sanitize_finite();
    config.sample_curve(steps)
}

#[tauri::command]
fn sample_trigger_curve(mut config: TriggerConfig, steps: usize) -> Vec<CurvePoint> {
    config.sanitize_finite();
    config.sample_curve(steps)
}

#[tauri::command]
fn list_presets() -> Vec<CurvePreset> {
    builtin_presets()
}

#[tauri::command]
fn set_output_mode(state: State<AppState>, mode: OutputMode) -> Result<(), String> {
    let (path, snapshot) = {
        let mut guard = lock_state(&state.0);
        guard.store.active_mut().output_mode = mode;
        guard.force_ui_emit = true;
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone())
    };
    profiles::save_to_path(&path, &snapshot)
}

#[tauri::command]
fn calibrate_center(state: State<AppState>, side: StickSide) -> Result<StickConfig, String> {
    let (path, snapshot, updated) = {
        let mut guard = lock_state(&state.0);
        let (cx, cy) = if !guard.recent_raw_samples.is_empty() {
            let n = guard.recent_raw_samples.len() as f64;
            let (sx, sy) = guard
                .recent_raw_samples
                .iter()
                .fold((0.0_f64, 0.0_f64), |acc, &(lx, ly, rx, ry)| match side {
                    StickSide::Left => (acc.0 + lx as f64, acc.1 + ly as f64),
                    StickSide::Right => (acc.0 + rx as f64, acc.1 + ry as f64),
                });
            (((sx / n) * 100.0).round() / 100.0, ((sy / n) * 100.0).round() / 100.0)
        } else {
            match side {
                StickSide::Left => (
                    guard.latest_telemetry.raw_lx as f64,
                    guard.latest_telemetry.raw_ly as f64,
                ),
                StickSide::Right => (
                    guard.latest_telemetry.raw_rx as f64,
                    guard.latest_telemetry.raw_ry as f64,
                ),
            }
        };
        let stick = match side {
            StickSide::Left => &mut guard.store.active_mut().left_stick,
            StickSide::Right => &mut guard.store.active_mut().right_stick,
        };
        stick.calibration.center_x = cx;
        stick.calibration.center_y = cy;
        stick.calibration.neutral_trim_x = 0.0;
        stick.calibration.neutral_trim_y = 0.0;
        let updated = stick.clone();
        guard.reset_filter_req = true;
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), updated)
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(updated)
}

#[tauri::command]
fn start_stick_calibration(state: State<AppState>, side: StickSide) -> CalibrationSnapshot {
    let mut guard = lock_state(&state.0);
    let target = if guard.latest_telemetry.connected { 240 } else { 32 };
    let sess = CalibrationSession::start(side, target);
    let snap = sess.snapshot();
    guard.calibration_session = Some(sess);
    snap
}

#[tauri::command]
fn advance_stick_calibration(state: State<AppState>) -> Option<CalibrationSnapshot> {
    let mut guard = lock_state(&state.0);
    let sess = guard.calibration_session.as_mut()?;
    sess.advance();
    Some(sess.snapshot())
}

#[tauri::command]
fn finish_stick_calibration(state: State<AppState>) -> Result<StickConfig, String> {
    let (path, snapshot, updated) = {
        let mut guard = lock_state(&state.0);
        let sess = guard
            .calibration_session
            .take()
            .ok_or_else(|| "No active calibration session".to_string())?;
        let stick = match sess.side {
            StickSide::Left => &mut guard.store.active_mut().left_stick,
            StickSide::Right => &mut guard.store.active_mut().right_stick,
        };
        stick.calibration = sess.apply_to(&stick.calibration);
        let updated = stick.clone();
        guard.reset_filter_req = true;
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), updated)
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(updated)
}

#[tauri::command]
fn cancel_stick_calibration(state: State<AppState>) {
    let mut guard = lock_state(&state.0);
    guard.calibration_session = None;
}

#[tauri::command]
fn reset_stick_calibration(state: State<AppState>, side: StickSide) -> Result<StickConfig, String> {
    let (path, snapshot, updated) = {
        let mut guard = lock_state(&state.0);
        guard.calibration_session = None;
        let stick = match side {
            StickSide::Left => &mut guard.store.active_mut().left_stick,
            StickSide::Right => &mut guard.store.active_mut().right_stick,
        };
        stick.calibration = StickCalibration::default();
        let updated = stick.clone();
        guard.reset_filter_req = true;
        guard.bump_revision();
        (guard.store_path.clone(), guard.store.clone(), updated)
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(updated)
}

#[tauri::command]
fn list_analog_modules() -> Vec<ModulePresetInfo> {
    builtin_module_presets()
}

#[tauri::command]
fn update_hardware_modules(
    state: State<AppState>,
    mut config: DualStickModuleConfig,
) -> Result<StoreSnapshot, String> {
    config.sanitize_finite();
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        guard.store.hardware_modules = config;
        guard.force_ui_emit = true;
        guard.bump_revision();
        (
            guard.store_path.clone(),
            guard.store.clone(),
            snapshot_from_guard(&guard),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn list_trigger_modules() -> Vec<TriggerPresetInfo> {
    builtin_trigger_presets()
}

#[tauri::command]
fn list_switch_modules() -> Vec<SwitchPresetInfo> {
    builtin_switch_presets()
}

#[tauri::command]
fn update_hardware_triggers(
    state: State<AppState>,
    mut config: DualTriggerHardwareConfig,
) -> Result<StoreSnapshot, String> {
    config.sanitize_finite();
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        guard.store.hardware_triggers = config;
        guard.force_ui_emit = true;
        guard.bump_revision();
        (
            guard.store_path.clone(),
            guard.store.clone(),
            snapshot_from_guard(&guard),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn update_hardware_switches(
    state: State<AppState>,
    mut config: HardwareSwitchConfig,
) -> Result<StoreSnapshot, String> {
    config.sanitize_finite();
    let (path, snapshot, ui_snap) = {
        let mut guard = lock_state(&state.0);
        guard.store.hardware_switches = config;
        guard.force_ui_emit = true;
        guard.bump_revision();
        (
            guard.store_path.clone(),
            guard.store.clone(),
            snapshot_from_guard(&guard),
        )
    };
    profiles::save_to_path(&path, &snapshot)?;
    Ok(ui_snap)
}

#[tauri::command]
fn reset_hardware_switch_stats(state: State<AppState>) {
    let mut guard = lock_state(&state.0);
    guard.switch_stats_reset_req = true;
    guard.force_ui_emit = true;
}

#[tauri::command]
fn start_module_probe(state: State<AppState>, side: StickSide) -> ModuleProbeSnapshot {
    let mut guard = lock_state(&state.0);
    let cal = match side {
        StickSide::Left => guard.store.active().left_stick.calibration.clone(),
        StickSide::Right => guard.store.active().right_stick.calibration.clone(),
    };
    let sess = ModuleProbeSession::start(side, cal);
    let snap = sess.snapshot();
    guard.module_probe = Some(sess);
    guard.force_ui_emit = true;
    snap
}

#[tauri::command]
fn advance_module_probe(state: State<AppState>) -> Option<ModuleProbeSnapshot> {
    let mut guard = lock_state(&state.0);
    let sess = guard.module_probe.as_mut()?;
    sess.advance();
    let snap = sess.snapshot();
    guard.force_ui_emit = true;
    Some(snap)
}

#[tauri::command]
fn cancel_module_probe(state: State<AppState>) {
    let mut guard = lock_state(&state.0);
    guard.module_probe = None;
    guard.force_ui_emit = true;
}

#[tauri::command]
fn finish_module_probe(state: State<AppState>) -> Result<ModuleProbeResult, String> {
    let mut guard = lock_state(&state.0);
    let sess = guard
        .module_probe
        .take()
        .ok_or_else(|| "No active module probe session".to_string())?;
    guard.force_ui_emit = true;
    sess.finalize()
}

#[tauri::command]
fn set_simulated_stick(state: State<AppState>, side: StickSide, raw_x: u8, raw_y: u8) {
    let mut guard = lock_state(&state.0);
    match side {
        StickSide::Left => {
            guard.sim_lx = raw_x;
            guard.sim_ly = raw_y;
        }
        StickSide::Right => {
            guard.sim_rx = raw_x;
            guard.sim_ry = raw_y;
        }
    }
}

#[tauri::command]
fn set_simulated_trigger(state: State<AppState>, side: StickSide, raw_trigger: u8) {
    let mut guard = lock_state(&state.0);
    match side {
        StickSide::Left => guard.sim_l2 = raw_trigger,
        StickSide::Right => guard.sim_r2 = raw_trigger,
    }
}

#[tauri::command]
fn set_simulated_bumper(state: State<AppState>, side: StickSide, raw_bumper: bool) {
    let mut guard = lock_state(&state.0);
    match side {
        StickSide::Left => guard.sim_l1 = raw_bumper,
        StickSide::Right => guard.sim_r1 = raw_bumper,
    }
}

#[tauri::command]
fn reset_stick_filter_stats(state: State<AppState>) {
    let mut guard = lock_state(&state.0);
    guard.reset_filter_req = true;
}

#[tauri::command]
fn get_telemetry_snapshot(state: State<AppState>) -> TelemetryFrame {
    lock_state(&state.0).latest_telemetry.clone()
}

#[tauri::command]
fn get_usb_polling_status() -> usb_polling::UsbPollingStatus {
    usb_polling::get_usb_polling_status()
}

#[tauri::command]
fn set_usb_polling_rate(
    state: State<AppState>,
    instance_id: String,
    target_hz: u32,
    filter_on: bool,
    restart_device: bool,
) -> usb_polling::UsbPollingApplyResult {
    if restart_device {
        // Release our open HID handle briefly so Windows PnP / hidusbf restart is not blocked by us.
        if let Ok(mut guard) = state.0.lock() {
            guard.suspend_hid_until = Some(Instant::now() + Duration::from_secs(15));
        }
        std::thread::sleep(Duration::from_millis(120));
    }

    let result = usb_polling::apply_usb_polling_with_elevation(
        &instance_id,
        target_hz,
        filter_on,
        restart_device,
    );

    if restart_device {
        if let Ok(mut guard) = state.0.lock() {
            guard.suspend_hid_until = None;
        }
    }
    result
}

#[cfg(target_os = "windows")]
struct InstanceLock(winapi::um::winnt::HANDLE);

#[cfg(target_os = "windows")]
impl Drop for InstanceLock {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                winapi::um::handleapi::CloseHandle(self.0);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn normalize_win_exe_path(path: &std::path::Path) -> String {
    let s = path.to_string_lossy();
    let trimmed = s.strip_prefix(r"\\?\").unwrap_or(&s);
    trimmed.to_ascii_lowercase()
}

#[cfg(target_os = "windows")]
fn single_instance_mutex_name(norm_exe: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in norm_exe.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("Local\\DSConnectSingleInstanceMutex_{hash:016x}\0")
}

#[cfg(target_os = "windows")]
fn pid_matches_exe(pid: u32, expected_norm_exe: &str) -> bool {
    use std::ffi::{c_void, OsString};
    use std::os::windows::ffi::OsStringExt;
    use winapi::um::handleapi::CloseHandle;
    use winapi::um::libloaderapi::{GetModuleHandleA, GetProcAddress};
    use winapi::um::processthreadsapi::OpenProcess;
    use winapi::um::winnt::PROCESS_QUERY_LIMITED_INFORMATION;

    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let k32 = GetModuleHandleA(b"kernel32.dll\0".as_ptr() as *const i8);
        let p_qfn = if !k32.is_null() {
            GetProcAddress(k32, b"QueryFullProcessImageNameW\0".as_ptr() as *const i8)
        } else {
            std::ptr::null_mut()
        };
        let matched = if !p_qfn.is_null() {
            type QueryFn = unsafe extern "system" fn(*mut c_void, u32, *mut u16, *mut u32) -> i32;
            let f: QueryFn = std::mem::transmute(p_qfn);
            let mut buf = [0u16; 1024];
            let mut len: u32 = buf.len() as u32;
            if f(h as *mut c_void, 0, buf.as_mut_ptr(), &mut len) != 0 && len > 0 {
                let s = OsString::from_wide(&buf[..len as usize]);
                normalize_win_exe_path(std::path::Path::new(&s)) == expected_norm_exe
            } else {
                false
            }
        } else {
            false
        };
        CloseHandle(h);
        matched
    }
}

#[cfg(target_os = "windows")]
fn is_other_instance_running(expected_norm_exe: &str) -> bool {
    use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
    use winapi::um::processthreadsapi::GetCurrentProcessId;
    use winapi::um::tlhelp32::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    unsafe {
        let self_pid = GetCurrentProcessId();
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                if entry.th32ProcessID != self_pid
                    && pid_matches_exe(entry.th32ProcessID, expected_norm_exe)
                {
                    found = true;
                    break;
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        found
    }
}

/// Applies Win32 DLL-search, anti-injection mitigation policies, and protected process DACL.
#[cfg(target_os = "windows")]
const MAIN_PROCESS_PROTECTED_SDDL: &str =
    "D:P(A;;0x121401;;;OW)(A;;0x1fffff;;;SY)(A;;0x1fffff;;;BA)\0";

// Permit Owner query/suspend/set-quota/terminate/synchronize on WebView2 children while stripping
// injection & handle-steal rights (CREATE_THREAD, VM_WRITE, VM_OPERATION, VM_READ, DUP_HANDLE, WRITE_DAC).
#[cfg(target_os = "windows")]
const CHILD_WEBVIEW_PROTECTED_SDDL: &str =
    "D:P(A;;0x121f01;;;OW)(A;;0x1fffff;;;SY)(A;;0x1fffff;;;BA)\0";

#[cfg(target_os = "windows")]
unsafe fn apply_protected_dacl(process_handle: *mut std::ffi::c_void, sddl: &str) -> bool {
    use std::ffi::c_void;
    use winapi::um::libloaderapi::{GetModuleHandleA, GetProcAddress};
    use winapi::um::winbase::LocalFree;

    const SDDL_REVISION_1: u32 = 1;
    const DACL_SECURITY_INFORMATION: u32 = 0x0000_0004;
    const PROTECTED_DACL_SECURITY_INFORMATION: u32 = 0x8000_0000;

    let adv = GetModuleHandleA(c"advapi32.dll".as_ptr());
    if adv.is_null() {
        return false;
    }
    let p_sddl = GetProcAddress(
        adv,
        c"ConvertStringSecurityDescriptorToSecurityDescriptorW".as_ptr(),
    );
    let p_set_sec = GetProcAddress(adv, c"SetKernelObjectSecurity".as_ptr());
    if p_sddl.is_null() || p_set_sec.is_null() {
        return false;
    }
    type SddlFn =
        unsafe extern "system" fn(*const u16, u32, *mut *mut c_void, *mut u32) -> i32;
    type SetSecFn = unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> i32;
    let conv: SddlFn = std::mem::transmute(p_sddl);
    let set_sec: SetSecFn = std::mem::transmute(p_set_sec);
    let wide: Vec<u16> = sddl.encode_utf16().collect();
    let mut psd: *mut c_void = std::ptr::null_mut();
    let mut applied = false;
    if conv(wide.as_ptr(), SDDL_REVISION_1, &mut psd, std::ptr::null_mut()) != 0 && !psd.is_null()
    {
        applied = set_sec(
            process_handle,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            psd,
        ) != 0;
        LocalFree(psd);
    }
    applied
}

#[cfg(target_os = "windows")]
fn harden_descendant_processes(already_hardened: &mut std::collections::HashSet<u32>) {
    use winapi::um::handleapi::CloseHandle;
    use winapi::um::processthreadsapi::{GetCurrentProcessId, OpenProcess};
    const WRITE_DAC: u32 = 0x0004_0000;

    let children = collect_descendant_pids(unsafe { GetCurrentProcessId() });
    already_hardened.retain(|pid| children.contains(pid));
    for child_pid in children {
        if already_hardened.contains(&child_pid) {
            continue;
        }
        unsafe {
            let h = OpenProcess(WRITE_DAC, 0, child_pid);
            if !h.is_null() {
                let _ = apply_protected_dacl(h.cast(), CHILD_WEBVIEW_PROTECTED_SDDL);
                CloseHandle(h);
            }
        }
        already_hardened.insert(child_pid);
    }
}

#[cfg(target_os = "windows")]
fn spawn_descendant_hardening_thread() {
    let _ = std::thread::Builder::new()
        .name("ds-proc-guard".to_string())
        .spawn(|| {
            let mut hardened = std::collections::HashSet::new();
            for &delay_ms in &[120_u64, 250, 500, 1000, 1800] {
                std::thread::sleep(Duration::from_millis(delay_ms));
                harden_descendant_processes(&mut hardened);
            }
            loop {
                std::thread::sleep(Duration::from_millis(3000));
                harden_descendant_processes(&mut hardened);
            }
        });
}

#[cfg(target_os = "windows")]
fn harden_process_security() {
    use std::ffi::c_void;
    use winapi::um::libloaderapi::{GetModuleHandleA, GetProcAddress};
    use winapi::um::processthreadsapi::GetCurrentProcess;

    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;
    const PROCESS_EXTENSION_POINT_DISABLE_POLICY: u32 = 6;
    const PROCESS_IMAGE_LOAD_POLICY: u32 = 10;

    unsafe {
        let k32 = GetModuleHandleA(c"kernel32.dll".as_ptr());
        if !k32.is_null() {
            let p_ddl = GetProcAddress(k32, c"SetDefaultDllDirectories".as_ptr());
            if !p_ddl.is_null() {
                type SetDdlFn = unsafe extern "system" fn(u32) -> i32;
                let f: SetDdlFn = std::mem::transmute(p_ddl);
                let _ = f(LOAD_LIBRARY_SEARCH_SYSTEM32);
            }

            let p_mit = GetProcAddress(k32, c"SetProcessMitigationPolicy".as_ptr());
            if !p_mit.is_null() {
                type SetMitFn = unsafe extern "system" fn(u32, *const c_void, usize) -> i32;
                let f: SetMitFn = std::mem::transmute(p_mit);
                // Block global Windows hooks (SetWindowsHookEx), AppInit_DLLs, and Winsock LSP injection.
                let ext_flags: u32 = 1;
                let _ = f(
                    PROCESS_EXTENSION_POINT_DISABLE_POLICY,
                    &ext_flags as *const u32 as *const c_void,
                    std::mem::size_of::<u32>(),
                );
                // Reject UNC/network DLLs, Low-IL DLLs, and prefer System32 on dynamic loads.
                let img_flags: u32 = 0x1 | 0x2 | 0x4;
                let _ = f(
                    PROCESS_IMAGE_LOAD_POLICY,
                    &img_flags as *const u32 as *const c_void,
                    std::mem::size_of::<u32>(),
                );
            }
        }

        // Strip VM_WRITE/VM_OPERATION/CREATE_THREAD/DUP_HANDLE from same-user handles while keeping
        // SYSTEM & Administrators full access and Owner query/synchronize/terminate access.
        let _ = apply_protected_dacl(GetCurrentProcess(), MAIN_PROCESS_PROTECTED_SDDL);
    }
}

fn is_allowed_navigation_url(url: &tauri::Url) -> bool {
    let scheme = url.scheme();
    if scheme == "tauri" || url.as_str() == "about:blank" {
        return true;
    }
    if matches!(scheme, "http" | "https") && url.host_str() == Some("tauri.localhost") {
        return true;
    }
    #[cfg(debug_assertions)]
    if scheme == "http" && url.host_str() == Some("localhost") && url.port() == Some(1420) {
        return true;
    }
    false
}

fn build_navigation_guard_plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("nav-guard")
        .on_navigation(|_, url| is_allowed_navigation_url(url))
        .build()
}

#[cfg(target_os = "windows")]
fn acquire_single_instance_or_focus() -> Option<InstanceLock> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use winapi::shared::winerror::ERROR_ALREADY_EXISTS;
    use winapi::um::errhandlingapi::GetLastError;
    use winapi::um::handleapi::CloseHandle;
    use winapi::um::synchapi::CreateMutexW;
    use winapi::um::winuser::{
        FindWindowW, GetWindowThreadProcessId, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    let norm_exe = std::env::current_exe()
        .ok()
        .map(|p| normalize_win_exe_path(&p))
        .unwrap_or_default();
    let mutex_str = single_instance_mutex_name(&norm_exe);
    let name: Vec<u16> = OsStr::new(&mutex_str).encode_wide().collect();
    unsafe {
        let handle = CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr());
        if !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(handle);
            let title: Vec<u16> =
                OsStr::new("DS Connect — Controller DSP & DualSense Tuning\0")
                    .encode_wide()
                    .collect();
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                let mut pid: u32 = 0;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid != 0 && !norm_exe.is_empty() && pid_matches_exe(pid, &norm_exe) {
                    ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                    return None;
                }
            }
            if !norm_exe.is_empty() && is_other_instance_running(&norm_exe) {
                return None;
            }
            // Squatted or orphaned mutex with no running genuine instance: avoid DoS lock-out.
            return Some(InstanceLock(std::ptr::null_mut()));
        }
        Some(InstanceLock(handle))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "windows")]
    harden_process_security();

    if let Some(exit_code) = usb_polling::maybe_run_elevated_cli() {
        std::process::exit(exit_code);
    }
    #[cfg(target_os = "windows")]
    let _instance_lock = match acquire_single_instance_or_focus() {
        Some(lock) => lock,
        None => return,
    };
    // Always enforce hardened WebView2 flags rather than inheriting external environment overrides.
    #[cfg(target_os = "windows")]
    std::env::set_var(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "--disable-background-networking --disable-component-update --disable-domain-reliability --disable-breakpad --no-pings --disable-sync",
    );
    let vigem_ok = vigem_client::Client::connect().is_ok();
    let hidhide_ok = check_hidhide_installed();
    let shared = Arc::new(Mutex::new(RouterState::new(vigem_ok, hidhide_ok)));
    let thread_state = Arc::clone(&shared);

    tauri::Builder::default()
        .plugin(build_navigation_guard_plugin())
        .manage(AppState(shared))
        .setup(move |app| {
            #[cfg(target_os = "windows")]
            spawn_descendant_hardening_thread();
            spawn_engine_thread(app.handle().clone(), thread_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_profile_store,
            save_profiles,
            create_profile,
            create_quick_profile,
            switch_profile,
            rename_profile,
            delete_profile,
            import_profile,
            create_filter_preset,
            rename_filter_preset,
            delete_filter_preset,
            update_stick_config,
            update_trigger_config,
            update_bumper_config,
            update_gyro_config,
            update_lightbar_config,
            set_ui_telemetry_mode,
            list_gyro_presets,
            start_gyro_calibration,
            finish_gyro_calibration,
            cancel_gyro_calibration,
            reset_gyro_calibration,
            set_simulated_gyro,
            sample_curve,
            sample_trigger_curve,
            list_presets,
            set_output_mode,
            calibrate_center,
            start_stick_calibration,
            advance_stick_calibration,
            finish_stick_calibration,
            cancel_stick_calibration,
            reset_stick_calibration,
            list_analog_modules,
            update_hardware_modules,
            list_trigger_modules,
            list_switch_modules,
            update_hardware_triggers,
            update_hardware_switches,
            reset_hardware_switch_stats,
            start_module_probe,
            advance_module_probe,
            cancel_module_probe,
            finish_module_probe,
            set_simulated_stick,
            set_simulated_trigger,
            set_simulated_bumper,
            reset_stick_filter_stats,
            get_telemetry_snapshot,
            get_usb_polling_status,
            set_usb_polling_rate,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn derives_deterministic_single_instance_mutex_name() {
        let a = normalize_win_exe_path(std::path::Path::new(r"\\?\D:\Apps\DS Connect.exe"));
        let b = normalize_win_exe_path(std::path::Path::new(r"d:\apps\ds connect.exe"));
        assert_eq!(a, b);
        assert_eq!(single_instance_mutex_name(&a), single_instance_mutex_name(&b));
        assert!(single_instance_mutex_name(&a).starts_with("Local\\DSConnectSingleInstanceMutex_"));
    }

    #[test]
    fn navigation_guard_allows_only_local_app_origins() {
        let ok_tauri = tauri::Url::parse("tauri://localhost/index.html").unwrap();
        let ok_win = tauri::Url::parse("http://tauri.localhost/index.html").unwrap();
        let ok_win_https = tauri::Url::parse("https://tauri.localhost/").unwrap();
        let ok_blank = tauri::Url::parse("about:blank").unwrap();
        let bad_ext = tauri::Url::parse("https://evil.example/payload").unwrap();
        let bad_file = tauri::Url::parse("file:///C:/Windows/win.ini").unwrap();
        let bad_js = tauri::Url::parse("javascript:alert(1)").unwrap();

        assert!(is_allowed_navigation_url(&ok_tauri));
        assert!(is_allowed_navigation_url(&ok_win));
        assert!(is_allowed_navigation_url(&ok_win_https));
        assert!(is_allowed_navigation_url(&ok_blank));
        assert!(!is_allowed_navigation_url(&bad_ext));
        assert!(!is_allowed_navigation_url(&bad_file));
        assert!(!is_allowed_navigation_url(&bad_js));
    }

    #[test]
    fn builtin_module_presets_cover_all_supported_hardware_modules() {
        let presets = list_analog_modules();
        assert_eq!(presets.len(), 6);
        assert_eq!(presets[0].kind, AnalogModuleKind::GulikitLinearTmr);
        assert!(presets.iter().any(|p| p.kind == AnalogModuleKind::AlpsPotOri));
        assert!(presets.iter().any(|p| p.kind == AnalogModuleKind::KsilverJs13ProPlus));
        assert!(presets.iter().any(|p| p.kind == AnalogModuleKind::AknesHallPiV7));
        assert!(presets.iter().any(|p| p.kind == AnalogModuleKind::GinfullRs13Tmr));
        assert!(presets.iter().any(|p| p.kind == AnalogModuleKind::StandardHall));

        let snap = snapshot_from_guard(&RouterState::new(false, false));
        assert!(snap.hardware_modules.low_latency_8k_16bit);
    }

    #[test]
    fn builtin_trigger_and_switch_presets_match_spec_and_preserve_filters() {
        let trig_presets = list_trigger_modules();
        assert_eq!(trig_presets.len(), 4);
        assert_eq!(
            trig_presets[0].kind,
            triggers::TriggerModuleKind::OemPotTrigger
        );
        let sw_presets = list_switch_modules();
        assert_eq!(sw_presets.len(), 4);
        assert_eq!(
            sw_presets[0].kind,
            bumpers::SwitchModuleKind::OemSiliconeMembrane
        );

        let snap = snapshot_from_guard(&RouterState::new(false, false));
        assert_eq!(
            snap.hardware_triggers.right.kind,
            triggers::TriggerModuleKind::OemPotTrigger
        );
        assert_eq!(
            snap.hardware_switches.bumpers.kind,
            bumpers::SwitchModuleKind::OemSiliconeMembrane
        );
    }
}
