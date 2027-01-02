import type {
  AnalogModuleConfig,
  CurveMode,
  CurvePoint,
  CurvePreset,
  DualStickModuleConfig,
  DualTriggerHardwareConfig,
  GyroConfig,
  GyroPreset,
  HardwareSwitchConfig,
  LightbarConfig,
  ModulePresetInfo,
  ProfileState,
  ProfileStoreSnapshot,
  StickConfig,
  SwitchPresetInfo,
  TelemetryFrame,
  TriggerConfig,
  TriggerPresetInfo,
} from "../types";

const BASE_DIRS = [0, 45, 90, 135, 180, 225, 270, 315].map((deg) => ({
  input: deg,
  output: deg,
  deadzone: 0,
  enabled: false,
}));

function makeStick(isRight: boolean): StickConfig {
  return {
    calibration: { center_x: 128, center_y: 128, min_x: 0, max_x: 255, min_y: 0, max_y: 255 },
    deadzone: { mode: "radial", inner: isRight ? 0.01 : 0.02, outer: 1.0, anti_inner: isRight ? 0.01 : 0.02, anti_outer: 1.0 },
    curve_mode: { type: "convex", curvature: 0.42 },
    control_points: [{ x: 0.25, y: 0.35 }, { x: 0.75, y: 0.85 }],
    shaping: "circular",
    invert_x: false,
    invert_y: false,
    quantization_bits: null,
    anti_jitter: 0.08,
    rc_filter: {
      enabled: true,
      mode: "advanced",
      filter_value: 0,
      idle_value: isRight ? 300 : 0,
      p1_vel: 36,
      p1_value: isRight ? 85 : 0,
      p2_vel: 88,
      p2_value: isRight ? -45 : 0,
      max_speed_value: isRight ? -105 : 0,
      time_constant_ms: 8.5,
      micro_threshold: 0.008,
    },
    snapback_filter: { enabled: true, mode: "advanced", strength: 55, sensitivity: 55, time_ticks: 9, rc_filter: 11 },
    angle_correction: { enabled: false, angle_offset: 0, angle_snap: "off", snap_width: 4, basic_map: BASE_DIRS.map((d) => ({ ...d })), user_map_count: 0, user_map: [] },
    x_scale: 1.0,
    y_scale: 1.0,
    point_adjustment: { enabled: false, x_offset: 0, y_offset: 0, mode: "always" },
    aa_boost: 0,
    bit_zones: {
      enabled: false,
      base: {
        radial_enabled: true,
        radial_count: 2,
        radial_zones: [{ end_pct: 0.45, bits: null }, { end_pct: 1.0, bits: 10 }, { end_pct: 1.0, bits: 10 }, { end_pct: 1.0, bits: null }],
        blend_width: 0.05,
        directional_enabled: false,
        directional_mode: "one_by_one",
        dir_bits: [null, null, null, null, null, null, null, null],
        straight_pct: 0.7,
      },
      combat_enabled: true,
      combat_activation: "ads_or_firing",
      combat_sources: { ads_l1: true, ads_l2: true, fire_r1: true, fire_r2: true },
      combat_blend_ms: 20,
      combat: {
        radial_enabled: true,
        radial_count: 2,
        radial_zones: [{ end_pct: 0.65, bits: null }, { end_pct: 1.0, bits: 12 }, { end_pct: 1.0, bits: 12 }, { end_pct: 1.0, bits: null }],
        blend_width: 0.04,
        directional_enabled: false,
        directional_mode: "one_by_one",
        dir_bits: [null, null, null, null, null, null, null, null],
        straight_pct: 0.7,
      },
    },
  };
}

function makeTrigger(): TriggerConfig {
  return {
    deadzone: { mode: "radial", inner: 0.01, outer: 1.0, anti_inner: 0.01, anti_outer: 1.0 },
    curve_mode: { type: "linear" },
    control_points: [{ x: 0.5, y: 0.5 }],
    hair_mode: "fixed",
    actuation_point: 0.12,
    fixed_max: 0.5,
    rapid_press_delta: 0.05,
    rapid_release_delta: 0.05,
    physical_stop: "off",
    hysteresis: 0.02,
    min_pulse_ms: 12,
    release_hold_ms: 0,
  };
}

function makeGyro(): GyroConfig {
  return {
    enabled: false,
    output_mode: "off",
    activation: "while_ads",
    space: "player_space",
    sens_x: 1.5,
    sens_y: 1.35,
    invert_x: false,
    invert_y: false,
    tightening_dps: 1.2,
    smoothing_ms: 0,
    accel_curve: 0.25,
    stick_max_dps: 140,
    stick_anti_deadzone: 0.06,
    stick_curve_power: 1.0,
    stick_blend_mode: "additive",
    mouse_counts_per_deg: 18,
    mouse_fov_scale: 0.75,
    auto_bias_drift: true,
    calibration: { bias_dps: [0, 0, 0], noise_rms_dps: 0, calibrated: false },
  };
}

function makeLightbar(): LightbarConfig {
  return { mode: "static", color: [252, 87, 94], secondary: [56, 189, 248], brightness_pct: 90, speed_pct: 50, player_leds: 0x04 };
}

function makeModule(kind: AnalogModuleConfig["kind"] = "gulikit_linear_tmr"): AnalogModuleConfig {
  return { kind, linearity_bias: 0, diagonal_balance: 0, micro_stiction_comp: 0, idle_noise_lsb: 0.05, spring_recoil_damping: 1, phase_lag_comp_ms: 0.45, drift_track_lsb: 0 };
}

export function evalPreviewCurve(mode: CurveMode, controlPoints: CurvePoint[], steps = 101): CurvePoint[] {
  const n = Math.max(2, Math.min(201, steps));
  const out: CurvePoint[] = [];
  for (let i = 0; i < n; i++) {
    const x = i / (n - 1);
    let y = x;
    if (mode.type === "convex") {
      const k = Math.max(0.05, Math.min(0.95, mode.curvature));
      y = Math.pow(x, 1 - k * 0.6);
    } else if (mode.type === "concave") {
      const k = Math.max(0.05, Math.min(0.95, mode.curvature));
      y = Math.pow(x, 1 + k * 0.85);
    } else if (mode.type === "custom" && controlPoints.length > 0) {
      const pts = [{ x: 0, y: 0 }, ...controlPoints, { x: 1, y: 1 }].sort((a, b) => a.x - b.x);
      let seg = 0;
      for (let j = 0; j < pts.length - 1; j++) {
        if (x >= pts[j].x) seg = j;
      }
      const a = pts[seg];
      const b = pts[Math.min(pts.length - 1, seg + 1)];
      const span = Math.max(1e-5, b.x - a.x);
      const t = Math.max(0, Math.min(1, (x - a.x) / span));
      y = a.y + (b.y - a.y) * t;
    }
    out.push({ x, y: Math.max(0, Math.min(1, y)) });
  }
  return out;
}

export function createPreviewBootstrap() {
  const hwModules: DualStickModuleConfig = {
    left: makeModule("gulikit_linear_tmr"),
    right: makeModule("gulikit_linear_tmr"),
    low_latency_8k_16bit: true,
  };
  const hwTriggers: DualTriggerHardwareConfig = {
    left: { kind: "oem_pot_trigger", snap_binary: false, linearity_bias: 0, micro_stiction_comp: 0.04, idle_noise_lsb: 0.45, phase_lag_comp_ms: 0.4, spray_hold_ms: 4, post_release_chatter_ms: 3 },
    right: { kind: "oem_pot_trigger", snap_binary: false, linearity_bias: 0, micro_stiction_comp: 0.04, idle_noise_lsb: 0.45, phase_lag_comp_ms: 0.4, spray_hold_ms: 4, post_release_chatter_ms: 3 },
  };
  const hwSwitches: HardwareSwitchConfig = {
    bumpers: { kind: "oem_silicone_membrane", release_hold_ms: 3, chatter_guard_ms: 4 },
    face: { kind: "oem_silicone_membrane", release_hold_ms: 2, chatter_guard_ms: 3 },
    dpad: { kind: "oem_silicone_membrane", release_hold_ms: 2, chatter_guard_ms: 3 },
    stick_clicks: { kind: "oem_silicone_membrane", release_hold_ms: 4, chatter_guard_ms: 5 },
    dpad_strict_4way: false,
    l3_press_guard_ms: 0,
    r3_press_guard_ms: 0,
  };
  const profile: ProfileState = {
    name: "Steady Beam Treshold 13",
    output_mode: "virtual_ds4",
    left_stick: makeStick(false),
    right_stick: makeStick(true),
    left_trigger: makeTrigger(),
    right_trigger: makeTrigger(),
    left_bumper: { stabilizer_enabled: true, press_deadzone_ms: 0, anti_deadzone_ms: 12, release_hold_ms: 4, chatter_guard_ms: 3 },
    right_bumper: { stabilizer_enabled: true, press_deadzone_ms: 0, anti_deadzone_ms: 12, release_hold_ms: 4, chatter_guard_ms: 3 },
    gyro: makeGyro(),
    lightbar: makeLightbar(),
  };

  const apexProfile: ProfileState = {
    ...profile,
    name: "Apex Linear Beam",
    left_stick: makeStick(false),
    right_stick: {
      ...makeStick(true),
      curve_mode: { type: "linear" },
      deadzone: { mode: "radial", inner: 0.01, outer: 1.0, anti_inner: 0.01, anti_outer: 1.0 },
    },
  };
  const codProfile: ProfileState = {
    ...profile,
    name: "CoD Ranked SMG",
    left_stick: makeStick(false),
    right_stick: {
      ...makeStick(true),
      curve_mode: { type: "convex", curvature: 0.55 },
      bit_zones: { ...makeStick(true).bit_zones!, enabled: true },
    },
  };
  const casualProfile: ProfileState = {
    ...profile,
    name: "Casual Light DS5",
    left_stick: makeStick(false),
    right_stick: {
      ...makeStick(true),
      curve_mode: { type: "linear" },
      rc_filter: { ...makeStick(true).rc_filter, enabled: false },
    },
  };

  const store: ProfileStoreSnapshot = {
    active_index: 0,
    profiles: [profile, apexProfile, codProfile, casualProfile],
    filter_presets: [],
    storage_path: "%APPDATA%\\ds-connect\\profiles.json",
    hardware_modules: hwModules,
    hardware_triggers: hwTriggers,
    hardware_switches: hwSwitches,
  };

  const presets: CurvePreset[] = [
    { id: "linear", name: "Linear", description: "1:1 Linear response", curve_mode: { type: "linear" }, control_points: [] },
    { id: "precision", name: "Precision", description: "Micro-aim precision", curve_mode: { type: "concave", curvature: 0.45 }, control_points: [] },
    { id: "fast", name: "Fast", description: "Quick turn initiation", curve_mode: { type: "convex", curvature: 0.5 }, control_points: [] },
  ];

  const gyroPresets: GyroPreset[] = [
    { id: "apex_aa", name: "Apex AA Stick-Fusion", description: "Sticky AA fusion", config: { ...makeGyro(), enabled: true, output_mode: "stick_fusion" } },
    { id: "zero_lag_mouse", name: "Zero-Lag Mouse 1:1", description: "Direct mouse", config: { ...makeGyro(), enabled: true, output_mode: "mouse_direct" } },
  ];

  const modulePresets: ModulePresetInfo[] = [
    { kind: "gulikit_linear_tmr", name: "GuliKit TMR", architecture: "TMR", tension: "Stock (~70gf)", summary: "Linear baseline", config: makeModule("gulikit_linear_tmr") },
    { kind: "alps_pot_ori", name: "DS5 Pot Ori", architecture: "Pot", tension: "Stock (~70gf)", summary: "Alps wiper", config: makeModule("alps_pot_ori") },
    { kind: "ksilver_js13pro_plus", name: "Balanced Stock", architecture: "TMR", tension: "", summary: "Balanced angular linear", config: makeModule("ksilver_js13pro_plus") },
    { kind: "aknes_hallpi_v7", name: "Crisp Stock", architecture: "Hall", tension: "", summary: "Symmetrical snap", config: makeModule("aknes_hallpi_v7") },
    { kind: "ginfull_rs13_tmr", name: "Ginfull RS13 TMR", architecture: "TMR", tension: "Light Spring", summary: "Light spring rebound", config: makeModule("ginfull_rs13_tmr") },
    { kind: "standard_hall", name: "Standard Hall", architecture: "Hall", tension: "Stock", summary: "Balanced Hall flux", config: makeModule("standard_hall") },
  ];

  const triggerPresets: TriggerPresetInfo[] = [
    { kind: "oem_pot_trigger", name: "OEM Pot Trigger", architecture: "Pot", summary: "OEM", config: hwTriggers.right },
    { kind: "mouse_click_trigger", name: "Mouse Click Mod", architecture: "Switch", summary: "Binary 50%", config: { ...hwTriggers.right, kind: "mouse_click_trigger", snap_binary: true } },
  ];

  const switchPresets: SwitchPresetInfo[] = [
    { kind: "oem_silicone_membrane", name: "OEM Silicone", architecture: "Membrane", summary: "0ms edge", config: hwSwitches.bumpers },
    { kind: "microswitch_clicky", name: "Clicky Microswitch", architecture: "Tactile", summary: "0ms snap", config: { kind: "microswitch_clicky", release_hold_ms: 0, chatter_guard_ms: 3.5 } },
  ];

  const zeroStick = {
    raw_norm_x: 0,
    raw_norm_y: 0,
    filtered_norm_x: 0,
    filtered_norm_y: 0,
    out_norm_x: 0,
    out_norm_y: 0,
    out_u8_x: 128,
    out_u8_y: 128,
    r_raw: 0,
    r_normalized: 0,
    r_curved: 0,
    r_final: 0,
    snapbacks_blocked: 0,
    snapback_active: false,
    stick_velocity: 0,
    effective_rc_value: 0,
    raw_angle_deg: 0,
    out_angle_deg: 0,
    active_bit_depth: 16,
    combat_zone_blend: 0,
  };

  const telemetry: TelemetryFrame = {
    connected: false,
    transport: "simulated",
    device_name: "Preview DualSense (Web)",
    polling_hz: 1000,
    mcu_hz: 1000,
    monitor_hz: 240,
    vigem_available: true,
    hidhide_detected: true,
    output_mode: "virtual_ds4",
    active_profile: profile.name,
    raw_lx: 128,
    raw_ly: 128,
    raw_rx: 128,
    raw_ry: 128,
    raw_l2: 0,
    raw_r2: 0,
    left_out: { ...zeroStick },
    right_out: { ...zeroStick },
    left_wave: [],
    right_wave: [],
    left_trigger_out: { raw_norm: 0, out_norm: 0, out_u8: 0, actuated: false },
    right_trigger_out: { raw_norm: 0, out_norm: 0, out_u8: 0, actuated: false },
    left_bumper_out: { raw_pressed: false, out_pressed: false, dropouts_bridged: 0, max_dropout_ms: 0 },
    right_bumper_out: { raw_pressed: false, out_pressed: false, dropouts_bridged: 0, max_dropout_ms: 0 },
    lightbar_rgb: [252, 87, 94],
    last_error: null,
  };

  return {
    store,
    presets,
    gyroPresets,
    modulePresets,
    triggerPresets,
    switchPresets,
    telemetry,
    curveSamples: evalPreviewCurve(profile.right_stick.curve_mode, profile.right_stick.control_points),
  };
}

export type PreviewBootstrapState = ReturnType<typeof createPreviewBootstrap>;

/**
 * Handles all standalone browser preview invoke calls consistently without
 * returning `undefined` to state-mutating callers in `App.vue` or panels.
 */
export function handlePreviewInvoke(
  p: PreviewBootstrapState,
  cmd: string,
  args?: Record<string, unknown>,
): unknown {
  const cloneStore = () => JSON.parse(JSON.stringify(p.store)) as ProfileStoreSnapshot;
  const activeProf = () => p.store.profiles[p.store.active_index] ?? p.store.profiles[0];

  switch (cmd) {
    case "get_profile_store":
      return p.store;
    case "list_presets":
      return p.presets;
    case "list_gyro_presets":
      return p.gyroPresets;
    case "list_analog_modules":
      return p.modulePresets;
    case "list_trigger_modules":
      return p.triggerPresets;
    case "list_switch_modules":
      return p.switchPresets;
    case "get_telemetry_snapshot":
      return p.telemetry;
    case "get_usb_polling_status":
      return {
        driver_file_exists: false,
        service_installed: false,
        service_start_type: null,
        service_running: false,
        process_elevated: false,
        patch_usb_port: null,
        patch_usb_xhci: null,
        supported_rates_hz: [0, 250, 500, 1000, 2000, 4000, 8000],
        devices: [],
        active_instance_id: null,
      };
    case "set_usb_polling_rate":
      return {
        ok: false,
        restarted: false,
        replug_recommended: false,
        used_elevation: false,
        message: "Browser preview: USB HID driver changes require the Windows desktop app.",
        status: handlePreviewInvoke(p, "get_usb_polling_status"),
      };
    case "sample_curve": {
      const cfg = args?.config as StickConfig | undefined;
      const steps = Number(args?.steps ?? 101);
      return cfg ? evalPreviewCurve(cfg.curve_mode, cfg.control_points, steps) : p.curveSamples;
    }
    case "sample_trigger_curve": {
      const cfg = args?.config as TriggerConfig | undefined;
      const steps = Number(args?.steps ?? 101);
      return cfg ? evalPreviewCurve(cfg.curve_mode, cfg.control_points, steps) : p.curveSamples;
    }
    case "switch_profile": {
      const idx = Number(args?.index ?? 0);
      p.store.active_index = Math.max(0, Math.min(p.store.profiles.length - 1, idx));
      return cloneStore();
    }
    case "create_profile": {
      const clone = JSON.parse(JSON.stringify(activeProf()));
      clone.name = String(args?.name ?? "Custom Profile");
      p.store.profiles.push(clone);
      p.store.active_index = p.store.profiles.length - 1;
      return cloneStore();
    }
    case "create_quick_profile": {
      const kind = String(args?.kind ?? "casual");
      const clone = JSON.parse(JSON.stringify(activeProf()));
      clone.name = kind === "casual" ? "Casual Friendly (DS5)" : "FPS Aim Assist+";
      p.store.profiles.push(clone);
      p.store.active_index = p.store.profiles.length - 1;
      return cloneStore();
    }
    case "rename_profile": {
      const idx = Number(args?.index ?? p.store.active_index);
      if (p.store.profiles[idx]) p.store.profiles[idx].name = String(args?.name ?? p.store.profiles[idx].name);
      return cloneStore();
    }
    case "delete_profile": {
      const idx = Number(args?.index ?? p.store.active_index);
      if (p.store.profiles.length > 1) {
        p.store.profiles.splice(idx, 1);
        p.store.active_index = Math.max(0, Math.min(p.store.profiles.length - 1, p.store.active_index));
      }
      return cloneStore();
    }
    case "import_profile": {
      const cur = activeProf();
      const replaceActive = Boolean(args?.replaceActive);
      const rawIncoming = args?.profile as ProfileState | undefined;
      if (!rawIncoming) return cloneStore();
      if (!replaceActive && p.store.profiles.length >= 64) {
        throw new Error("Maximum profile limit (64) reached");
      }
      const next: ProfileState = {
        ...JSON.parse(JSON.stringify(rawIncoming)),
        left_stick: {
          ...JSON.parse(JSON.stringify(rawIncoming.left_stick)),
          calibration: JSON.parse(JSON.stringify(cur.left_stick.calibration)),
        },
        right_stick: {
          ...JSON.parse(JSON.stringify(rawIncoming.right_stick)),
          calibration: JSON.parse(JSON.stringify(cur.right_stick.calibration)),
        },
        gyro: {
          ...JSON.parse(JSON.stringify(rawIncoming.gyro ?? cur.gyro ?? makeGyro())),
          calibration: JSON.parse(JSON.stringify((cur.gyro ?? makeGyro()).calibration)),
        },
      };
      const baseName =
        Array.from(String(next.name ?? "").trim()).slice(0, 64).join("").trim() ||
        `Shared Profile ${p.store.profiles.length + 1}`;
      if (replaceActive) {
        next.name = baseName;
        p.store.profiles[p.store.active_index] = next;
        return cloneStore();
      }
      let finalName = baseName;
      if (p.store.profiles.some((item) => item.name === finalName)) {
        let seq = 1;
        while (true) {
          const suffix = seq === 1 ? " (Shared)" : ` (Shared ${seq})`;
          const prefixLimit = Math.max(0, 64 - Array.from(suffix).length);
          const candidate = `${Array.from(baseName).slice(0, prefixLimit).join("").trimEnd()}${suffix}`;
          if (!p.store.profiles.some((item) => item.name === candidate)) {
            finalName = candidate;
            break;
          }
          seq++;
        }
      }
      next.name = finalName;
      p.store.profiles.push(next);
      p.store.active_index = p.store.profiles.length - 1;
      return cloneStore();
    }
    case "create_filter_preset": {
      const preset = {
        id: `preview_${Date.now()}`,
        name: String(args?.name ?? "Custom RCF"),
        builtin_kind: null,
        rc_filter: JSON.parse(JSON.stringify(args?.rcFilter ?? activeProf().right_stick.rc_filter)),
        snapback_filter: JSON.parse(JSON.stringify(args?.snapbackFilter ?? activeProf().right_stick.snapback_filter)),
      };
      p.store.filter_presets.push(preset);
      return [...p.store.filter_presets];
    }
    case "rename_filter_preset": {
      const id = String(args?.id ?? "");
      const target = p.store.filter_presets.find((item) => item.id === id);
      if (target) target.name = String(args?.name ?? target.name);
      return cloneStore();
    }
    case "delete_filter_preset": {
      const id = String(args?.id ?? "");
      p.store.filter_presets = p.store.filter_presets.filter((item) => item.id !== id);
      return cloneStore();
    }
    case "calibrate_center":
    case "finish_stick_calibration":
    case "reset_stick_calibration": {
      const side = String(args?.side ?? "right") === "left" ? "left_stick" : "right_stick";
      return JSON.parse(JSON.stringify(activeProf()[side].calibration));
    }
    case "finish_gyro_calibration":
    case "reset_gyro_calibration": {
      return JSON.parse(JSON.stringify(activeProf().gyro ?? makeGyro()));
    }
    case "update_hardware_modules": {
      const cfg = (args?.config as DualStickModuleConfig | undefined) ?? p.store.hardware_modules;
      if (cfg) p.store.hardware_modules = JSON.parse(JSON.stringify(cfg));
      return JSON.parse(JSON.stringify(p.store.hardware_modules));
    }
    case "update_hardware_triggers": {
      const cfg = (args?.config as DualTriggerHardwareConfig | undefined) ?? p.store.hardware_triggers;
      if (cfg) p.store.hardware_triggers = JSON.parse(JSON.stringify(cfg));
      return JSON.parse(JSON.stringify(p.store.hardware_triggers));
    }
    case "update_hardware_switches": {
      const cfg = (args?.config as HardwareSwitchConfig | undefined) ?? p.store.hardware_switches;
      if (cfg) p.store.hardware_switches = JSON.parse(JSON.stringify(cfg));
      return JSON.parse(JSON.stringify(p.store.hardware_switches));
    }
    case "finish_module_probe":
      return {
        side: "right",
        recommended_kind: "gulikit_linear_tmr",
        confidence_pct: 92,
        reason: "Preview sample baseline matches linear TMR flux",
        idle_rms_lsb: 0.05,
        drift_span_lsb: 0.08,
        diag_err_pct: 0.4,
        rebound_pct: 1.2,
        return_vel_max: 95,
        custom_config: makeModule("gulikit_linear_tmr"),
      };
    case "set_simulated_trigger": {
      const side = String(args?.side ?? "right");
      const raw = Math.max(0, Math.min(255, Number(args?.rawTrigger ?? 0)));
      const norm = raw / 255;
      if (side === "left") {
        p.telemetry.raw_l2 = raw;
        p.telemetry.left_trigger_out = { raw_norm: norm, out_norm: norm > 0.1 ? 1 : 0, out_u8: norm > 0.1 ? 255 : 0, actuated: norm > 0.1 };
      } else {
        p.telemetry.raw_r2 = raw;
        p.telemetry.right_trigger_out = { raw_norm: norm, out_norm: norm > 0.1 ? 1 : 0, out_u8: norm > 0.1 ? 255 : 0, actuated: norm > 0.1 };
      }
      return undefined;
    }
    default:
      return undefined;
  }
}
