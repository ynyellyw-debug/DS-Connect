export type DeadzoneMode = "radial" | "axial";
export type ShapingMode = "circular" | "raw_square";
export type OutputMode = "virtual_ds4" | "native_pass_through";
export type StickSide = "left" | "right";
export type HairTriggerMode = "off" | "fixed" | "adaptive";
export type PhysicalTriggerStop = "off" | "clicky_snap" | "light_wall" | "firm_wall";
export type FilterUiMode = "simple" | "advanced";
export type AngleSnapMode = "off" | "cardinal" | "octagonal";
export type PointAdjMode = "always" | "while_ads" | "while_firing" | "ads_and_firing";
export type BitZoneActivationMode =
  | "always"
  | "while_ads"
  | "while_firing"
  | "ads_or_firing"
  | "ads_and_firing";
export type DirectionalBitMode = "one_by_one" | "in_pairs";

export interface BitZoneInputMask {
  ads_l1: boolean;
  ads_l2: boolean;
  fire_r1: boolean;
  fire_r2: boolean;
}

export interface RadialBitZone {
  end_pct: number;
  bits: number | null;
}

export interface StickBitZoneLayer {
  radial_enabled: boolean;
  radial_count: number;
  radial_zones: [RadialBitZone, RadialBitZone, RadialBitZone, RadialBitZone];
  blend_width: number;
  directional_enabled: boolean;
  directional_mode: DirectionalBitMode;
  dir_bits: [
    number | null,
    number | null,
    number | null,
    number | null,
    number | null,
    number | null,
    number | null,
    number | null,
  ];
  straight_pct: number;
}

export interface StickBitZonesConfig {
  enabled: boolean;
  base: StickBitZoneLayer;
  combat_enabled: boolean;
  combat_activation: BitZoneActivationMode;
  combat_sources: BitZoneInputMask;
  combat_blend_ms: number;
  combat: StickBitZoneLayer;
}
export type GyroOutputMode = "off" | "stick_fusion" | "mouse_direct" | "hybrid_ads_stick";
export type GyroActivationMode =
  | "always"
  | "while_ads"
  | "while_firing"
  | "ads_or_firing"
  | "ads_and_firing"
  | "touchpad_hold";
export type GyroSpace = "player_space" | "local_yaw" | "local_roll";
export type GyroStickBlend = "additive" | "max_priority";

export interface GyroCalibration {
  bias_dps: [number, number, number];
  noise_rms_dps: number;
  calibrated: boolean;
}

export interface GyroConfig {
  enabled: boolean;
  output_mode: GyroOutputMode;
  activation: GyroActivationMode;
  space: GyroSpace;
  sens_x: number;
  sens_y: number;
  invert_x: boolean;
  invert_y: boolean;
  tightening_dps: number;
  smoothing_ms: number;
  accel_curve: number;
  stick_max_dps: number;
  stick_anti_deadzone: number;
  stick_curve_power: number;
  stick_blend_mode: GyroStickBlend;
  mouse_counts_per_deg: number;
  mouse_fov_scale: number;
  auto_bias_drift: boolean;
  calibration: GyroCalibration;
}

export interface GyroOutput {
  active: boolean;
  route_mode: GyroOutputMode;
  gyro_dps: [number, number, number];
  accel_g: [number, number, number];
  rate_x_dps: number;
  rate_y_dps: number;
  stick_dx: number;
  stick_dy: number;
  mouse_dx: number;
  mouse_dy: number;
  tilt_pitch_deg: number;
  tilt_roll_deg: number;
  bias_dps: [number, number, number];
  sample_dt_ms: number;
}

export interface GyroCalibrationSnapshot {
  active: boolean;
  progress: number;
  collected: number;
  target: number;
  bias_dps: [number, number, number];
  noise_rms_dps: number;
  done: boolean;
}

export interface GyroPreset {
  id: string;
  name: string;
  description: string;
  config: GyroConfig;
}

export interface PointAdjustmentConfig {
  enabled: boolean;
  x_offset: number;
  y_offset: number;
  mode: PointAdjMode;
}

export interface AngleMapEntry {
  input: number;
  output: number;
  deadzone: number;
  enabled: boolean;
}

export interface AngleCorrectionConfig {
  enabled: boolean;
  angle_offset: number;
  angle_snap: AngleSnapMode;
  snap_width: number;
  basic_map: AngleMapEntry[];
  user_map_count: number;
  user_map: AngleMapEntry[];
}

export interface RcFilterConfig {
  enabled: boolean;
  mode: FilterUiMode;
  filter_value: number;
  idle_value: number;
  p1_vel: number;
  p1_value: number;
  p2_vel: number;
  p2_value: number;
  max_speed_value: number;
  time_constant_ms: number;
  micro_threshold: number;
}

export interface SnapbackFilterConfig {
  enabled: boolean;
  mode: FilterUiMode;
  strength: number;
  sensitivity: number;
  time_ticks: number;
  rc_filter: number;
}

export interface WaveSample {
  rx: number;
  ry: number;
  fx: number;
  fy: number;
}

export type CurveMode =
  | { type: "linear" }
  | { type: "concave"; curvature: number }
  | { type: "convex"; curvature: number }
  | { type: "custom"; curvature: number };

export interface CurvePoint {
  x: number;
  y: number;
}

export interface StickCalibration {
  center_x: number;
  center_y: number;
  min_x: number;
  max_x: number;
  min_y: number;
  max_y: number;
  neutral_trim_x?: number;
  neutral_trim_y?: number;
  up_scale?: number;
  down_scale?: number;
  left_scale?: number;
  right_scale?: number;
  rim_cal_enabled?: boolean;
  rim_gains?: number[];
}

export type CalibrationPhase = "idle" | "neutral" | "cardinal" | "rim_sweep" | "done";

export interface CalibrationSnapshot {
  active_side: StickSide | null;
  phase: CalibrationPhase;
  neutral_progress: number;
  jitter_x_lsb: number;
  jitter_y_lsb: number;
  sampled_cx: number;
  sampled_cy: number;
  cardinal_step: number;
  cardinal_done: boolean[];
  cardinal_min_x: number;
  cardinal_max_x: number;
  cardinal_min_y: number;
  cardinal_max_y: number;
  cardinal_holding: boolean;
  rim_max: number[];
  rim_coverage_pct: number;
  err_before_pct: number;
  err_after_pct: number;
}

export interface DeadzoneConfig {
  mode: DeadzoneMode;
  inner: number;
  outer: number;
  anti_inner: number;
  anti_outer: number;
}

export interface StickConfig {
  calibration: StickCalibration;
  deadzone: DeadzoneConfig;
  curve_mode: CurveMode;
  control_points: CurvePoint[];
  shaping: ShapingMode;
  invert_x: boolean;
  invert_y: boolean;
  quantization_bits: number | null;
  anti_jitter: number;
  rc_filter: RcFilterConfig;
  snapback_filter: SnapbackFilterConfig;
  angle_correction: AngleCorrectionConfig;
  x_scale: number;
  y_scale: number;
  point_adjustment?: PointAdjustmentConfig;
  aa_boost?: number;
  bit_zones?: StickBitZonesConfig;
}

export interface TriggerConfig {
  deadzone: DeadzoneConfig;
  curve_mode: CurveMode;
  control_points: CurvePoint[];
  hair_mode: HairTriggerMode;
  actuation_point: number;
  fixed_max: number;
  rapid_press_delta: number;
  rapid_release_delta: number;
  physical_stop: PhysicalTriggerStop;
  hysteresis: number;
  min_pulse_ms: number;
  release_hold_ms: number;
  turbo_enabled?: boolean;
  turbo_rate_hz?: number;
  turbo_duty_pct?: number;
  continuous_trigger?: boolean;
}

export interface BumperConfig {
  stabilizer_enabled: boolean;
  press_deadzone_ms: number;
  anti_deadzone_ms: number;
  release_hold_ms: number;
  chatter_guard_ms: number;
  turbo_enabled?: boolean;
  turbo_rate_hz?: number;
  turbo_duty_pct?: number;
  continuous_trigger?: boolean;
}

export interface StickOutput {
  raw_norm_x: number;
  raw_norm_y: number;
  filtered_norm_x: number;
  filtered_norm_y: number;
  out_norm_x: number;
  out_norm_y: number;
  out_u8_x: number;
  out_u8_y: number;
  r_raw: number;
  r_normalized: number;
  r_curved: number;
  r_final: number;
  snapbacks_blocked: number;
  snapback_active: boolean;
  stick_velocity: number;
  effective_rc_value: number;
  raw_angle_deg: number;
  out_angle_deg: number;
  active_bit_depth?: number;
  combat_zone_blend?: number;
}

export interface TriggerOutput {
  raw_norm: number;
  out_norm: number;
  out_u8: number;
  actuated: boolean;
  held_actuated?: boolean;
  turbo_active?: boolean;
  phase_lead_ms?: number;
}

export interface BumperOutput {
  raw_pressed: boolean;
  out_pressed: boolean;
  held_pressed?: boolean;
  turbo_active?: boolean;
  dropouts_bridged: number;
  max_dropout_ms: number;
}

export interface CurvePreset {
  id: string;
  name: string;
  description: string;
  curve_mode: CurveMode;
  control_points: CurvePoint[];
}

export type LightbarMode =
  | "off"
  | "static"
  | "breathing"
  | "rainbow"
  | "dual_pulse"
  | "reactive_aim";

export interface LightbarConfig {
  mode: LightbarMode;
  color: [number, number, number];
  secondary: [number, number, number];
  brightness_pct: number;
  speed_pct: number;
  player_leds: number;
}

export interface ProfileState {
  name: string;
  output_mode: OutputMode;
  left_stick: StickConfig;
  right_stick: StickConfig;
  left_trigger: TriggerConfig;
  right_trigger: TriggerConfig;
  left_bumper: BumperConfig;
  right_bumper: BumperConfig;
  gyro?: GyroConfig;
  lightbar?: LightbarConfig;
}

export interface RcFilterPreset {
  id: string;
  name: string;
  builtin_kind?: string | null;
  rc_filter: RcFilterConfig;
  snapback_filter: SnapbackFilterConfig;
}

export interface ProfileStoreSnapshot {
  active_index: number;
  profiles: ProfileState[];
  filter_presets: RcFilterPreset[];
  storage_path: string;
  hardware_modules?: DualStickModuleConfig;
  hardware_triggers?: DualTriggerHardwareConfig;
  hardware_switches?: HardwareSwitchConfig;
}

export interface UsbPollingDevice {
  instance_id: string;
  hardware_label: string;
  attached: boolean;
  service: string;
  driver_key: string | null;
  location_info: string | null;
  port_number: number | null;
  filter_on: boolean;
  lower_filters: string[];
  registry_binterval: number | null;
  configured_hz: number | null;
  usb_speed: number;
  speed_label: string;
  live_ep_binterval: number | null;
  live_hz: number | null;
  child_hid_filtered: boolean;
}

export interface UsbPollingStatus {
  driver_file_exists: boolean;
  service_installed: boolean;
  service_start_type: number | null;
  service_running: boolean;
  process_elevated: boolean;
  patch_usb_port: number | null;
  patch_usb_xhci: number | null;
  supported_rates_hz: number[];
  devices: UsbPollingDevice[];
  active_instance_id: string | null;
}

export interface UsbPollingApplyResult {
  ok: boolean;
  restarted: boolean;
  replug_recommended: boolean;
  used_elevation: boolean;
  message: string;
  status: UsbPollingStatus;
}

export interface DualSenseFirmwareInfo {
  build_date: string;
  fw_version: string;
  hw_info: string;
  update_version: string;
}

export interface TelemetryFrame {
  connected: boolean;
  transport: "usb" | "bluetooth" | "simulated";
  device_name: string;
  polling_hz: number;
  mcu_hz?: number;
  monitor_hz?: number;
  firmware_info?: DualSenseFirmwareInfo | null;
  vigem_available: boolean;
  hidhide_detected: boolean;
  output_mode: OutputMode;
  active_profile: string;
  raw_lx: number;
  raw_ly: number;
  raw_rx: number;
  raw_ry: number;
  raw_l2: number;
  raw_r2: number;
  left_out: StickOutput;
  right_out: StickOutput;
  left_wave: WaveSample[];
  right_wave: WaveSample[];
  left_trigger_out: TriggerOutput;
  right_trigger_out: TriggerOutput;
  left_bumper_out: BumperOutput;
  right_bumper_out: BumperOutput;
  calibration?: CalibrationSnapshot;
  gyro_out?: GyroOutput;
  gyro_calibration?: GyroCalibrationSnapshot;
  lightbar_rgb?: [number, number, number];
  raw_buttons?: number;
  raw_special?: number;
  left_hw_drift_lsb?: [number, number];
  right_hw_drift_lsb?: [number, number];
  effective_phase_lead_ms?: number;
  virtual_16bit_active?: boolean;
  module_probe?: ModuleProbeSnapshot;
  hardware_switch_stats?: HardwareSwitchStats;
  left_trigger_phase_lead_ms?: number;
  right_trigger_phase_lead_ms?: number;
  last_error: string | null;
}

export type TriggerModuleKind =
  | "oem_pot_trigger"
  | "hall_trigger"
  | "mouse_click_trigger"
  | "raw_bypass"
  | "custom";

export interface TriggerHardwareConfig {
  kind: TriggerModuleKind;
  snap_binary: boolean;
  linearity_bias: number;
  micro_stiction_comp: number;
  idle_noise_lsb: number;
  phase_lag_comp_ms: number;
  spray_hold_ms: number;
  post_release_chatter_ms: number;
}

export interface DualTriggerHardwareConfig {
  left: TriggerHardwareConfig;
  right: TriggerHardwareConfig;
}

export interface TriggerPresetInfo {
  kind: TriggerModuleKind;
  name: string;
  architecture: string;
  summary: string;
  config: TriggerHardwareConfig;
}

export type SwitchModuleKind =
  | "oem_silicone_membrane"
  | "microswitch_clicky"
  | "worn_chatter_guard"
  | "raw_bypass"
  | "custom";

export interface SwitchGroupConfig {
  kind: SwitchModuleKind;
  release_hold_ms: number;
  chatter_guard_ms: number;
}

export interface HardwareSwitchConfig {
  bumpers: SwitchGroupConfig;
  face: SwitchGroupConfig;
  dpad: SwitchGroupConfig;
  stick_clicks: SwitchGroupConfig;
  dpad_strict_4way: boolean;
  l3_press_guard_ms: number;
  r3_press_guard_ms: number;
}

export interface SwitchPresetInfo {
  kind: SwitchModuleKind;
  name: string;
  architecture: string;
  summary: string;
  config: SwitchGroupConfig;
}

export interface HardwareSwitchStats {
  dropouts_bridged: number;
  chatter_blocked: number;
  dpad_diagonals_blocked: number;
  stick_clicks_blocked: number;
  conditioned_buttons: number;
}

export type AnalogModuleKind =
  | "gulikit_linear_tmr"
  | "alps_pot_ori"
  | "ksilver_js13pro_plus"
  | "aknes_hallpi_v7"
  | "ginfull_rs13_tmr"
  | "standard_hall"
  | "custom";

export interface AnalogModuleConfig {
  kind: AnalogModuleKind;
  linearity_bias: number;
  diagonal_balance: number;
  micro_stiction_comp: number;
  idle_noise_lsb: number;
  spring_recoil_damping: number;
  phase_lag_comp_ms: number;
  drift_track_lsb: number;
}

export interface DualStickModuleConfig {
  left: AnalogModuleConfig;
  right: AnalogModuleConfig;
  low_latency_8k_16bit: boolean;
}

export interface ModulePresetInfo {
  kind: AnalogModuleKind;
  name: string;
  architecture: string;
  tension: string;
  summary: string;
  config: AnalogModuleConfig;
}

export type ModuleProbePhase =
  | "idle"
  | "idle_noise"
  | "diagonal_sweep"
  | "release_snapback"
  | "done";

export interface ModuleProbeSnapshot {
  active_side: StickSide | null;
  phase: ModuleProbePhase;
  idle_progress: number;
  sweep_coverage_pct: number;
  release_count: number;
  release_target: number;
  idle_rms_lsb: number;
  drift_span_lsb: number;
  diag_err_pct: number;
  rebound_pct: number;
  return_vel_max: number;
}

export interface ModuleProbeResult {
  side: StickSide;
  recommended_kind: AnalogModuleKind;
  confidence_pct: number;
  reason: string;
  idle_rms_lsb: number;
  drift_span_lsb: number;
  diag_err_pct: number;
  rebound_pct: number;
  return_vel_max: number;
  custom_config: AnalogModuleConfig;
}
