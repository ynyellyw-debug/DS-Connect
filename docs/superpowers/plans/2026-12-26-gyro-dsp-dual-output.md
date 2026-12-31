# Dual-System Low-Latency Gyro DSP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and verify hardware-synchronized DualSense Gyroscope + Accelerometer DSP supporting ultra-low-latency Virtual DS4 Right Stick Fusion and Win32 `SendInput` sub-pixel Mouse output, complete with factory + still bias calibration and a dedicated dual-pane Studio UI.

**Architecture:** Extract raw 6-axis IMU frames (`off+15..26`) and Feature Report `0x05` factory scales in `dualsense.rs`, process calibrated rates using 3 MHz hardware `firmware_dt_secs` inside a dedicated `gyro.rs` module embedded in the `TIME_CRITICAL` `router.rs` loop, fuse post-DSP Right Stick + Gyro cleanly for Virtual DS4 or emit residual-accumulated Win32 mouse deltas, and expose live telemetry/controls via `GyroPanel.vue`.

**Tech Stack:** Rust (`hidapi 2.6`, `vigem-client 0.1.4`, `winapi 0.3` `winuser::SendInput`, `serde`), Tauri v2, Vue 3 + TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-26-gyro-dsp-dual-output-design.md`

## Global Constraints

- Execute gyro DSP inside the existing `ds5-dsp-loop` thread strictly once per unique MCU sample (`!is_duplicate_mcu_sample`) using `firmware_dt_secs`.
- Preserve 100% backward compatibility with existing `profiles.json` files via `#[serde(default)]`.
- Disconnected UI preview mode (`!connected || !input.has_imu`) MUST NEVER invoke OS `SendInput` mouse movement.
- Maintain existing UI craft: 1-step precision `ValStepper` on all continuous controls, `.apply-toast` + `.just-applied` feedback on preset/apply actions, symmetric panel padding matching all 5 themes.

## Review Focus

- Short HID buffers (< 27 payload bytes, used by existing USB/BT unit tests) must still parse cleanly with `has_imu = false` without panic or regression.
- Zeroed or corrupted Feature Report `0x05` calibration payloads must never divide by zero or produce `NaN`, falling back to nominal `2000.0 / 32768.0 deg/s/LSB` and `8192.0 LSB/g`.
- Stick + Gyro radial anti-deadzone must boost at most once after combining stick and gyro vectors so simultaneous thumb + wrist input never double-jumps.
- Slow sub-pixel mouse motion (`< 0.5 count/tick` at `1000–4000 Hz`) must accumulate fractional remainders accurately instead of truncating every micro-aim to `0`.
- Switching activation or output modes (`WhileAds` release or toggling `StickFusion <-> MouseDirect`) must zero pending mouse fractional remainder and smoothing filter memory immediately so aim never jerks on re-entry.

---

### Task 1: DualSense Raw IMU & Feature Report `0x05` Factory Calibration

**Files:**
- Modify: `ds5-connect/src-tauri/src/dualsense.rs`
- Test: `ds5-connect/src-tauri/src/dualsense.rs` (`mod tests`)

**Interfaces:**
- Produces in `crate::dualsense`:
  - Extended `DualSenseInput` fields: `pub has_imu: bool`, `pub raw_gyro: [i16; 3]`, `pub raw_accel: [i16; 3]` (defaulting to `false` / `[0; 3]` in `Default`).
  - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct ImuFactoryCalibration { pub gyro_bias: [f64; 3], pub gyro_scale_dps: [f64; 3], pub accel_mid: [f64; 3], pub accel_scale_g: [f64; 3], pub factory_calibrated: bool }` with `Default` yielding `[0.0; 3]`, `[2000.0 / 32768.0; 3]`, `[0.0; 3]`, `[8192.0; 3]`, `false`.
  - `pub fn parse_imu_calibration_report(buf: &[u8]) -> Option<ImuFactoryCalibration>`
  - `pub fn calibrated_gyro_dps(&self, raw: [i16; 3]) -> [f64; 3]` & `pub fn calibrated_accel_g(&self, raw: [i16; 3]) -> [f64; 3]` on `ImuFactoryCalibration`.

- [ ] **Step 1: Write failing IMU & Feature Report `0x05` tests in `dualsense.rs`**

Add unit tests covering:
1. `parses_usb_and_bt_imu_gyro_accel_vectors`: builds 64-byte USB `0x01` and 78-byte BT `0x31` packets with known little-endian `i16` values at `off+15..27`, asserting `has_imu == true`, `raw_gyro == [328, -655, 164]`, `raw_accel == [120, 8192, -45]`, and unchanged short-packet parsing (`has_imu == false`).
2. `parses_feature_report_0x05_calibration_and_handles_invalid_zeros`: asserts valid 41-byte `0x05` buffer computes positive finite `gyro_scale_dps` (`speed_2x / denom`) and `accel_scale_g`, and all-zero `0x05` falls back to safe default scales without `NaN` or division by zero.

- [ ] **Step 2: Run tests to confirm failure**

Run: `cargo test dualsense::tests --color never` (from `src-tauri`)
Expected: Compile FAIL (`no field has_imu` / `parse_imu_calibration_report not found`).

- [ ] **Step 3: Implement IMU extraction and `ImuFactoryCalibration` in `dualsense.rs`**

Implement field additions on `DualSenseInput`, extract `[raw_gyro; 3]` (`off+15..21`) & `[raw_accel; 3]` (`off+21..27`) when `buf.len() >= off + 27`, implement `ImuFactoryCalibration` + `parse_imu_calibration_report` checking minimum slice length `>= 35`, `buf[0] == 0x05`, finite `denom >= 100.0`, `speed_2x >= 100.0`, and `acc_range >= 1000.0`.

- [ ] **Step 4: Run `dualsense::tests`**

Run: `cargo test dualsense::tests --color never`
Expected: All existing + new `dualsense::tests` PASS.

---

### Task 2: Core Gyro DSP, Still Calibration, Stick Fusion & Sub-Pixel Mouse Accumulator (`gyro.rs`)

**Files:**
- Create: `ds5-connect/src-tauri/src/gyro.rs`
- Modify: `ds5-connect/src-tauri/src/lib.rs` (`pub mod gyro;`)
- Test: `ds5-connect/src-tauri/src/gyro.rs` (`mod tests`)

**Interfaces:**
- Produces in `crate::gyro`:
  - Enums (`#[serde(rename_all = "snake_case")]`): `GyroOutputMode { Off, StickFusion, MouseDirect, HybridAdsStick }`, `GyroActivationMode { Always, WhileAds, WhileFiring, AdsOrFiring, AdsAndFiring, TouchpadHold }`, `GyroSpace { PlayerSpace, LocalYaw, LocalRoll }`, `GyroStickBlend { Additive, MaxPriority }`
  - Structs (`Serialize`, `Deserialize`, `Default` with `#[serde(default)]` on every field): `GyroCalibration { pub bias_dps: [f64; 3], pub noise_rms_dps: f64, pub calibrated: bool }`, `GyroConfig`, `GyroOutput { pub active: bool, pub route_mode: GyroOutputMode, pub gyro_dps: [f64; 3], pub accel_g: [f64; 3], pub rate_x_dps: f64, pub rate_y_dps: f64, pub stick_dx: f64, pub stick_dy: f64, pub mouse_dx: i32, pub mouse_dy: i32, pub tilt_pitch_deg: f64, pub tilt_roll_deg: f64, pub bias_dps: [f64; 3], pub sample_dt_ms: f64 }`, `GyroCalibrationSnapshot { pub active: bool, pub progress: f64, pub collected: u32, pub target: u32, pub bias_dps: [f64; 3], pub noise_rms_dps: f64, pub done: bool }`
  - Stateful processor: `GyroProcessor` with:
    - `pub fn reset_filters(&mut self)`
    - `pub fn process(&mut self, cfg: &GyroConfig, raw_gyro: [i16; 3], raw_accel: [i16; 3], cal: &ImuFactoryCalibration, dt_secs: f64, ads_active: bool, fire_active: bool, touchpad_held: bool) -> GyroOutput`
  - Vector fusion function: `pub fn fuse_stick_with_gyro(stick_x: f64, stick_y: f64, gyro_dx: f64, gyro_dy: f64, blend: GyroStickBlend, anti_deadzone: f64) -> (f64, f64)`
  - Still calibration session: `GyroCalibrationSession` with `start(target: u32)`, `push_sample(&mut self, gyro_dps: [f64; 3])`, `apply_to(&self, prev: &GyroCalibration) -> GyroCalibration`, `snapshot(&self) -> GyroCalibrationSnapshot`
  - Presets: `pub fn builtin_gyro_presets() -> Vec<GyroPreset>`
  - Win32 emitter: `pub fn emit_mouse_delta(dx: i32, dy: i32)` (`#[cfg(target_os = "windows")]` calling `SendInput` only when `dx != 0 || dy != 0`).

- [ ] **Step 1: Write `gyro.rs` unit tests first (TDD)**

Create `src-tauri/src/gyro.rs` containing data structures + comprehensive tests before completing full processing bodies:
1. `player_space_projects_yaw_across_pitch_incline`: tilting controller 45° upright (`accel ≈ (0, 5792, -5792)`) and turning along world vertical (`ω = (0, -100, +100) deg/s`) produces clean horizontal `rate_x_dps` without losing sensitivity (`~141 deg/s`).
2. `tightening_dampens_tremor_without_hard_step`: rate `0.8 deg/s` under `tightening_dps = 2.0` attenuates smoothly to `0.32 deg/s` without zero-cliff jump.
3. `still_calibration_removes_bias_and_auto_drift_converges`: feeding static biased samples `[1.5, -2.0, 0.4] deg/s` zeroes steady residual drift cleanly.
4. `subpixel_mouse_accumulates_fractional_deltas_losslessly`: 100 steps at `1000 Hz` (`dt = 0.001`) moving `0.33 counts/ms` emits `33` exact integer counts with residual `< 1.0`.
5. `stick_fusion_applies_anti_deadzone_once_on_combined_vector`: simultaneous stick `(0.30, 0.0)` and small gyro `(0.02, 0.0)` with `anti_deadzone = 0.12` produces `(0.32, 0.0)`—no double boost—whereas tiny gyro `(0.02, 0.0)` with centered stick `(0.0, 0.0)` lifts smoothly past `0.12`.
6. `deactivation_resets_mouse_remainder_and_ema`: releasing ADS under `WhileAds` clears partial mouse remainder cleanly so next ADS entry starts at zero residual.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test gyro::tests --color never`
Expected: FAIL (`unimplemented!()` / assertions fail).

- [ ] **Step 3: Implement `GyroProcessor`, `fuse_stick_with_gyro`, `GyroCalibrationSession`, presets, and Win32 `emit_mouse_delta`**

Write full pure math, exact frame-rate-invariant smoothing $\alpha = 1 - e^{-\Delta t / \tau}$, gravity vector EMA (`τ = 60ms` gated by $0.75 \le |\vec{a}| \le 1.25$), tightening ramp, progressive acceleration curve, fused stick vector clamping, sub-pixel accumulator, and guarded `winapi::um::winuser::SendInput`.

- [ ] **Step 4: Run `cargo test gyro::tests --color never`**

Expected: All 6+ gyro unit tests PASS.

---

### Task 3: Integrate IMU Calibration, Inline Gyro Loop, Commands & Persistence (`router.rs` + `lib.rs` + `profiles.rs`)

**Files:**
- Modify: `ds5-connect/src-tauri/src/router.rs`
- Modify: `ds5-connect/src-tauri/src/lib.rs`
- Modify: `ds5-connect/src-tauri/src/profiles.rs` (compatibility test)
- Test: `ds5-connect/src-tauri/src/router.rs` & `profiles.rs`

**Interfaces:**
- Consumes from Task 1 & 2: `DualSenseInput::{has_imu, raw_gyro, raw_accel}`, `parse_imu_calibration_report`, `GyroConfig`, `GyroProcessor`, `fuse_stick_with_gyro`, `emit_mouse_delta`, `GyroCalibrationSession`, `GyroCalibrationSnapshot`.
- Updates:
  - `ProfileState`: `#[serde(default)] pub gyro: GyroConfig`
  - `TelemetryFrame`: `#[serde(default)] pub gyro_out: GyroOutput`, `#[serde(default)] pub gyro_calibration: GyroCalibrationSnapshot`
  - `RouterState`: `sim_gyro: [f64; 3]`, `gyro_calibration_session: Option<GyroCalibrationSession>`
  - Tauri commands in `lib.rs`: `update_gyro_config`, `list_gyro_presets`, `start_gyro_calibration`, `cancel_gyro_calibration`, `finish_gyro_calibration`, `reset_gyro_calibration`, `set_simulated_gyro`.

- [ ] **Step 1: Add failing backward-compat deserialization & Stick+Gyro router fusion tests**

1. In `profiles.rs`: add test verifying legacy JSON without `"gyro"` field deserializes cleanly into `ProfileStore` with default disabled `GyroConfig`.
2. In `router.rs`: add test verifying simulated/hardware Stick + `StickFusion` fuses combined vector into `DS4Report.thumb_rx/thumb_ry` cleanly, AND `HybridAdsStick` outputs stick when `ads_active == true` vs mouse delta when `ads_active == false` without calling Win32 `SendInput` in test mode.

- [ ] **Step 2: Run targeted tests to verify initial failure**

Run: `cargo test profiles::tests --color never; cargo test router::tests --color never`
Expected: Compile FAIL (`no field gyro`).

- [ ] **Step 3: Wire `GyroConfig`, `ImuFactoryCalibration`, `GyroProcessor`, fusion helper, `emit_mouse_delta`, and Tauri commands**

1. On device open in `router.rs`, call `dev.get_feature_report(&mut cal_buf)` (`cal_buf[0] = 0x05`) into `imu_cal: ImuFactoryCalibration`.
2. Inside the per-MCU-packet loop (`for (idx, pkt) in pkt_batch`), right after `last_right_out` is computed:
   - Process `gyro_proc.process(&gyro_cfg, pkt.raw_gyro, pkt.raw_accel, &imu_cal, sample_dt, ads_active, fire_active, (pkt.ds4_special & 0x02) != 0)`.
   - Push calibrated `gyro_dps` into `gyro_calibration_session` if active (auto-completing once target samples collected!).
   - If active output routes to Right Stick (`StickFusion` or `HybridAdsStick` while ADS), call `fuse_stick_with_gyro` on `(last_right_out.out_norm_x, last_right_out.out_norm_y)`, update `out_norm_x/y`, re-apply `right_cfg.quantization_bits`, and write updated `out_u8_x/y`.
   - Accumulate `batch_mouse_dx += g_out.mouse_dx` & `batch_mouse_dy += g_out.mouse_dy` ONLY when `connected && pkt.has_imu` and mouse output mode is active; emit single `emit_mouse_delta(batch_mouse_dx, batch_mouse_dy)` once per batch cleanly so 4000 Hz bursts produce 1 atomic OS mouse packet!
3. Also process disconnected `sim_gyro` cleanly for UI visualizers without calling `emit_mouse_delta`.
4. Register new commands in `lib.rs` `tauri::generate_handler![]`.

- [ ] **Step 4: Run full Rust test suite**

Run: `cargo test --color never`
Expected: ALL unit tests PASS (`45` prior + new IMU, gyro, profile, router tests; `1 ignored` hardware probe).

---

### Task 4: Frontend Types, Navigation Icon & Gyro Studio Panel (`types.ts`, `NavIcon.vue`, `GyroPanel.vue`, `App.vue`)

**Files:**
- Modify: `ds5-connect/src/types.ts`
- Modify: `ds5-connect/src/components/NavIcon.vue`
- Create: `ds5-connect/src/components/GyroPanel.vue`
- Modify: `ds5-connect/src/App.vue`

**Interfaces:**
- `types.ts`: mirrors Rust serde schema verbatim (`GyroOutputMode`, `GyroActivationMode`, `GyroSpace`, `GyroStickBlend`, `GyroConfig`, `GyroOutput`, `GyroPreset`, `GyroCalibrationSnapshot`, `ProfileState.gyro`, `TelemetryFrame.gyro_out`).
- `GyroPanel.vue`: accepts `:gyro-config`, `:gyro-out`, `:gyro-cal`, `:connected`, `@sync="(immediate: boolean) => ..."`, `@calibrate`, `@reset-cal`, `@apply-preset`, `@simulate`.

- [ ] **Step 1: Update `src/types.ts` & add `"gyro"` gimbal SVG to `src/components/NavIcon.vue`**

Define exact TypeScript types matching Rust serde JSON names and add clean 1.5px stroke gyroscope icon to `NavIcon.vue`.

- [ ] **Step 2: Build `src/components/GyroPanel.vue`**

Implement two-pane DSP studio layout (matching `.bench-workspace` left `.strip` + right `.oled-stage` patterns & theme CSS tokens cleanly):
- Left `.strip`:
  - Output Engine selector (`Off` / `Stick Fusion` / `Direct Mouse` / `Hybrid ADS`)
  - Activation Mode (`Always` / `While ADS` / `While Fire` / `ADS or Fire` / `ADS + Fire` / `Touchpad Hold`) & Axis Space (`Player Space` / `Local Yaw` / `Roll`)
  - Precision Tuning with `ValStepper` 1-step controls: `Sens X`, `Sens Y`, `Anti-Tremor Tightening (deg/s)`, `Zero-Lag Smoothing (ms)`, `Accel Curve`, `Inv X` / `Inv Y`
  - Context-sensitive System Controls:
    - When `StickFusion` or `HybridAdsStick`: `Max Turn Rate (°/s)`, `Radial Anti-DZ`, `Curve Power`, `Blend Mode` (`Additive` / `MaxPriority`)
    - When `MouseDirect` or `HybridAdsStick`: `Counts / Deg (OS Raw)`, `ADS FOV Scale`
  - Board IMU Still Calibration: live bias & noise readout, `Calibrate Gyro Still`, `Auto Drift` toggle, `Reset Bias`
- Right `.oled-stage`:
  - Live SVG **3D Tilt Horizon & Angular Aim Reticle** + **Live Pitch/Yaw Rate Sparkline (`°/s`)** + Interactive Simulator Sliders (when disconnected)
  - 4-cell `.telemetry-strip`: `IMU Sample Clock`, `Gyro Rate (X/Y/Z)`, `Bias & Tilt Angle`, `Output (Stick Δ / Mouse Δ)`
  - `.preset-bar` with `.just-applied` & toast feedback (*Apex AA Stick-Fusion*, *Zero-Lag Mouse 1:1*, *Hybrid (Mouse Hip + AA ADS)*, *Micro-Recoil Stabilizer*).

- [ ] **Step 3: Wire `05 · Gyro` channel & state sync into `src/App.vue`**

Add `"gyro"` to `activeTab`, place `05 · Gyro` button in `.rail-nav` (`Inputs` block) with live status tag (`Off` / `Stick` / `Mouse` / `Hybrid`), initialize fallback `profile.gyro` for legacy stores, add `syncGyroConfig`, `calibrateGyroStill`, `applyGyroPreset`, and update `DEFAULT_TELEMETRY` defaults cleanly.

- [ ] **Step 4: Type-check, build, verify visual layout in headless Chrome, and run `cargo test`**

Run:
1. `npx vue-tsc --noEmit && npm run build` (expect `TSC=0`, clean `dist/`)
2. Capture `Gyro` tab in headless Chrome (`Obsidian Studio`, `Braun Atelier`, `Arctic Topbar`, `Swiss Paper`) & inspect PNGs via `read_file` for zero cramped borders, 1-step precision, and theme contrast.
3. `cd src-tauri && cargo test --color never` (expect all unit tests passing, 0 failed).
