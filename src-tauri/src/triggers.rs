use serde::{Deserialize, Serialize};

use crate::bumpers::{default_turbo_duty_pct, default_turbo_rate_hz, TurboPulseState};
use crate::dsp::{
    eval_pchip, eval_piecewise_linear, finite_or, sanitize_control_points_finite,
    sanitize_curve_mode_finite, sanitize_deadzone_finite, CurveMode, CurvePoint, DeadzoneConfig,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HairTriggerMode {
    /// Analog response shaped by Deadzone, Anti-Deadzone, and Curve.
    Off,
    /// Instant digital snap at a fixed actuation threshold (e.g. 2% pull -> immediate 100%).
    Fixed,
    /// Rapid Trigger: dynamically re-actuates/resets on small directional travel deltas anywhere in the stroke.
    Adaptive,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PhysicalTriggerStop {
    /// Zero motor resistance — lightest possible pull (0g extra force).
    Off,
    /// Crisp light section click (mode 0x02) near actuation, then releases cleanly.
    #[serde(alias = "hair_wall")]
    ClickySnap,
    /// Moderate wall resistance starting around 22% travel.
    LightWall,
    /// Firm wall resistance starting around 15% travel.
    FirmWall,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TriggerConfig {
    pub deadzone: DeadzoneConfig,
    pub curve_mode: CurveMode,
    pub control_points: Vec<CurvePoint>,
    pub hair_mode: HairTriggerMode,
    /// Fixed actuation start (`Initial`) in [0.005, 0.95], and initial floor in Adaptive.
    pub actuation_point: f64,
    /// Fixed mode saturation upper point (`Max`) in [0.005, 1.0]. When <= actuation_point + 0.004, snaps 0->100%.
    #[serde(default = "default_fixed_max")]
    pub fixed_max: f64,
    /// Downward travel delta in [0.01, 0.30] required to re-actuate in Adaptive Rapid Trigger mode.
    pub rapid_press_delta: f64,
    /// Upward release delta in [0.03, 0.30] required to reset in Adaptive Rapid Trigger mode.
    pub rapid_release_delta: f64,
    /// DualSense adaptive motor tactile feel preset.
    #[serde(default = "default_physical_stop")]
    pub physical_stop: PhysicalTriggerStop,
    /// Release hysteresis margin [0.0, 0.05] to stop threshold feather chatter.
    #[serde(default = "default_hysteresis")]
    pub hysteresis: f64,
    /// Minimum active firing pulse duration (ms) once actuated (0..40 ms, 0 = disabled).
    #[serde(default)]
    pub min_pulse_ms: f64,
    /// Anti-drop release hold (ms) across micro-dips during spray (0..40 ms, 0 = disabled).
    #[serde(default)]
    pub release_hold_ms: f64,
    /// Rapid-fire turbo oscillator (converts semi-auto trigger hold into repeating pulses at up to 30 Hz).
    #[serde(default)]
    pub turbo_enabled: bool,
    /// Repeat cadence in pulses per second [1..30 Hz] when turbo_enabled is active.
    #[serde(default = "default_turbo_rate_hz")]
    pub turbo_rate_hz: f64,
    /// Active pulse width percentage [25..75%] of each cycle.
    #[serde(default = "default_turbo_duty_pct")]
    pub turbo_duty_pct: f64,
    /// Latches continuous rapid-fire on one tap until tapped again.
    #[serde(default)]
    pub continuous_trigger: bool,
}

fn default_physical_stop() -> PhysicalTriggerStop {
    PhysicalTriggerStop::Off
}

fn default_fixed_max() -> f64 {
    0.02
}

fn default_hysteresis() -> f64 {
    0.005
}

impl Default for TriggerConfig {
    fn default() -> Self {
        Self {
            deadzone: DeadzoneConfig {
                mode: crate::dsp::DeadzoneMode::Radial,
                inner: 0.02,
                outer: 0.98,
                anti_inner: 0.0,
                anti_outer: 1.0,
            },
            curve_mode: CurveMode::Linear,
            control_points: vec![
                CurvePoint { x: 0.25, y: 0.25 },
                CurvePoint { x: 0.50, y: 0.50 },
                CurvePoint { x: 0.75, y: 0.75 },
            ],
            hair_mode: HairTriggerMode::Off,
            actuation_point: 0.03,
            fixed_max: 0.03,
            rapid_press_delta: 0.02,
            rapid_release_delta: 0.06,
            physical_stop: PhysicalTriggerStop::Off,
            hysteresis: 0.005,
            min_pulse_ms: 0.0,
            release_hold_ms: 0.0,
            turbo_enabled: false,
            turbo_rate_hz: 20.0,
            turbo_duty_pct: 50.0,
            continuous_trigger: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TriggerModuleKind {
    OemPotTrigger,
    HallTrigger,
    MouseClickTrigger,
    RawBypass,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TriggerHardwareConfig {
    pub kind: TriggerModuleKind,
    /// When true, acts as a 50% binary snap (e.g. Omron/Kailh Mouse-Click Mod), preserved across Custom edits.
    pub snap_binary: bool,
    /// [-0.25, 0.25] Cubic linearity shaping upstream of user trigger deadzone/curve.
    pub linearity_bias: f64,
    /// [0.0, 0.25] Initial spring/gear breakaway lift across (tau_n, 0.14).
    pub micro_stiction_comp: f64,
    /// [0.0, 3.0] Wiper/IC jitter suppression window in 8-bit LSB.
    pub idle_noise_lsb: f64,
    /// [0.0, 2.0] Physical sensor lag compensation in ms (pull-direction ZOH lead).
    pub phase_lag_comp_ms: f64,
    /// [0.0, 15.0] Upstream anti-drop hold (ms) protecting ADS/Fire spray holds (bypassed in Adaptive mode).
    pub spray_hold_ms: f64,
    /// [0.0, 20.0] Single-stage post-release bounce guard (ms) blocking contact chatter on microswitch mods.
    pub post_release_chatter_ms: f64,
}

impl TriggerHardwareConfig {
    pub fn raw_bypass() -> Self {
        Self {
            kind: TriggerModuleKind::RawBypass,
            snap_binary: false,
            linearity_bias: 0.0,
            micro_stiction_comp: 0.0,
            idle_noise_lsb: 0.0,
            phase_lag_comp_ms: 0.0,
            spray_hold_ms: 0.0,
            post_release_chatter_ms: 0.0,
        }
    }

    pub fn from_preset(kind: TriggerModuleKind) -> Self {
        match kind {
            TriggerModuleKind::OemPotTrigger => Self {
                kind,
                snap_binary: false,
                linearity_bias: 0.0,
                micro_stiction_comp: 0.03,
                idle_noise_lsb: 0.45,
                phase_lag_comp_ms: 0.35,
                spray_hold_ms: 4.0,
                post_release_chatter_ms: 2.0,
            },
            TriggerModuleKind::HallTrigger => Self {
                kind,
                snap_binary: false,
                linearity_bias: 0.08,
                micro_stiction_comp: 0.02,
                idle_noise_lsb: 0.15,
                phase_lag_comp_ms: 0.25,
                spray_hold_ms: 3.0,
                post_release_chatter_ms: 0.0,
            },
            TriggerModuleKind::MouseClickTrigger => Self {
                kind,
                snap_binary: true,
                linearity_bias: 0.0,
                micro_stiction_comp: 0.0,
                idle_noise_lsb: 0.0,
                phase_lag_comp_ms: 0.0,
                spray_hold_ms: 0.0,
                post_release_chatter_ms: 3.5,
            },
            TriggerModuleKind::RawBypass => Self::raw_bypass(),
            TriggerModuleKind::Custom => Self {
                kind: TriggerModuleKind::Custom,
                ..Self::from_preset(TriggerModuleKind::OemPotTrigger)
            },
        }
    }

    pub fn sanitize_finite(&mut self) {
        let def = match self.kind {
            TriggerModuleKind::Custom => Self::from_preset(TriggerModuleKind::OemPotTrigger),
            other => Self::from_preset(other),
        };
        self.linearity_bias = finite_or(self.linearity_bias, def.linearity_bias).clamp(-0.25, 0.25);
        self.micro_stiction_comp =
            finite_or(self.micro_stiction_comp, def.micro_stiction_comp).clamp(0.0, 0.25);
        self.idle_noise_lsb = finite_or(self.idle_noise_lsb, def.idle_noise_lsb).clamp(0.0, 3.0);
        self.phase_lag_comp_ms =
            finite_or(self.phase_lag_comp_ms, def.phase_lag_comp_ms).clamp(0.0, 2.0);
        self.spray_hold_ms = finite_or(self.spray_hold_ms, def.spray_hold_ms).clamp(0.0, 15.0);
        self.post_release_chatter_ms =
            finite_or(self.post_release_chatter_ms, def.post_release_chatter_ms).clamp(0.0, 20.0);
    }
}

impl Default for TriggerHardwareConfig {
    fn default() -> Self {
        Self::from_preset(TriggerModuleKind::OemPotTrigger)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DualTriggerHardwareConfig {
    pub left: TriggerHardwareConfig,
    pub right: TriggerHardwareConfig,
}

impl Default for DualTriggerHardwareConfig {
    fn default() -> Self {
        Self {
            left: TriggerHardwareConfig::from_preset(TriggerModuleKind::OemPotTrigger),
            right: TriggerHardwareConfig::from_preset(TriggerModuleKind::OemPotTrigger),
        }
    }
}

impl DualTriggerHardwareConfig {
    pub fn sanitize_finite(&mut self) {
        self.left.sanitize_finite();
        self.right.sanitize_finite();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerPresetInfo {
    pub kind: TriggerModuleKind,
    pub name: &'static str,
    pub architecture: &'static str,
    pub summary: &'static str,
    pub config: TriggerHardwareConfig,
}

pub fn builtin_trigger_presets() -> Vec<TriggerPresetInfo> {
    vec![
        TriggerPresetInfo {
            kind: TriggerModuleKind::OemPotTrigger,
            name: "DS5 OEM Pot / Gear",
            architecture: "Rotary Carbon Potentiometer + Gear Drum",
            summary: "Default DualSense Ori trigger: clears ±0.45 LSB flutter, gear stiction, and 4ms spray drops.",
            config: TriggerHardwareConfig::from_preset(TriggerModuleKind::OemPotTrigger),
        },
        TriggerPresetInfo {
            kind: TriggerModuleKind::HallTrigger,
            name: "Hall / Magnetic Trigger",
            architecture: "Linear / Curved Hall Effect Sensor",
            summary: "Compensates early magnetic S-curve lag (+8%) with low noise floor and 3ms hold guard.",
            config: TriggerHardwareConfig::from_preset(TriggerModuleKind::HallTrigger),
        },
        TriggerPresetInfo {
            kind: TriggerModuleKind::MouseClickTrigger,
            name: "Mouse-Click Mod",
            architecture: "Tactile Omron / Kailh Microswitch",
            summary: "Crisp 50% digital snap with single-stage 3.5ms leaf-spring bounce protection.",
            config: TriggerHardwareConfig::from_preset(TriggerModuleKind::MouseClickTrigger),
        },
        TriggerPresetInfo {
            kind: TriggerModuleKind::RawBypass,
            name: "Raw Bypass (1:1)",
            architecture: "Unfiltered Hardware Reference",
            summary: "Direct 1:1 passthrough skipping noise guard, phase lead, spray hold, and sub-LSB diffusion.",
            config: TriggerHardwareConfig::from_preset(TriggerModuleKind::RawBypass),
        },
    ]
}

#[inline]
fn smoothstep_trig(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn denormalize_u8_trigger_sub_lsb(norm: f64, rem: &mut f64) -> u8 {
    let clamped = norm.clamp(0.0, 1.0);
    if clamped <= 1e-6 {
        *rem = 0.0;
        return 0;
    }
    if clamped >= 1.0 - 1e-6 {
        *rem = 0.0;
        return 255;
    }
    let target = clamped * 255.0;
    let biased = (target + *rem).round().clamp(0.0, 255.0);
    *rem = (target + *rem - biased).clamp(-0.49, 0.49);
    biased as u8
}

#[derive(Debug, Clone, Copy, Default)]
struct TriggerNoiseGuard {
    initialized: bool,
    anchor: f64,
    anchor_age: f64,
    vel_ema: f64,
}

impl TriggerNoiseGuard {
    fn apply(&mut self, x: f64, idle_noise_lsb: f64, dt_s: f64) -> f64 {
        let sigma = idle_noise_lsb.clamp(0.0, 3.0) / 255.0;
        if sigma <= 1e-5 {
            self.initialized = true;
            self.anchor = x;
            self.anchor_age = 0.0;
            self.vel_ema = 0.0;
            return x;
        }
        if !self.initialized {
            self.initialized = true;
            self.anchor = x;
            self.anchor_age = 0.0;
            self.vel_ema = 0.0;
            return if x <= 2.3 * sigma { 0.0 } else { x };
        }
        self.anchor_age += dt_s;
        let disp = (x - self.anchor).abs();
        let rest_sub_thresh = x <= 2.3 * sigma && self.anchor <= 2.3 * sigma && self.vel_ema < 2.0;
        if disp > 1.8 * sigma && !rest_sub_thresh {
            let v_win = (disp / self.anchor_age.max(0.004)) * 255.0;
            let alpha = dt_s / (dt_s + 0.012);
            self.vel_ema += alpha * (v_win - self.vel_ema);
            self.anchor = x;
            self.anchor_age = 0.0;
        } else {
            self.vel_ema *= (-dt_s / 0.016).exp();
            if self.vel_ema < 3.0 {
                let alpha_a = if x <= 1e-6 && self.anchor <= sigma {
                    dt_s / (dt_s + 0.016)
                } else {
                    dt_s / (dt_s + 0.024)
                };
                self.anchor += alpha_a * (x - self.anchor);
            }
        }
        let g_pass = smoothstep_trig(1.5 * sigma, 2.8 * sigma, disp)
            .max(smoothstep_trig(3.0, 6.0, self.vel_ema));
        let out = (self.anchor + g_pass * (x - self.anchor)).clamp(0.0, 1.0);
        if x <= 2.3 * sigma && self.anchor <= 2.3 * sigma && self.vel_ema < 2.0 {
            0.0
        } else {
            out
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct PhaseTriggerState {
    initialized: bool,
    anchor: f64,
    anchor_age: f64,
    prev_x: f64,
    vel_ema: f64,
    dir_steps: u8,
}

impl PhaseTriggerState {
    fn apply(
        &mut self,
        p: f64,
        dt_s: f64,
        dt_comp: f64,
        idle_noise_lsb: f64,
        enabled: bool,
    ) -> f64 {
        if !enabled || dt_comp <= 1e-6 {
            self.initialized = true;
            self.anchor = p;
            self.anchor_age = 0.0;
            self.prev_x = p;
            self.vel_ema = 0.0;
            self.dir_steps = 0;
            return p;
        }
        if !self.initialized {
            self.initialized = true;
            self.anchor = p;
            self.anchor_age = 0.0;
            self.prev_x = p;
            self.vel_ema = 0.0;
            self.dir_steps = 0;
            return p;
        }
        let dp = p - self.prev_x;
        self.prev_x = p;
        if dp < -0.008 {
            // Pull-only lead: any release jump resets velocity to zero immediately so Rapid Trigger never lags.
            self.vel_ema = 0.0;
            self.dir_steps = 0;
            self.anchor = p;
            self.anchor_age = 0.0;
            return p;
        } else if dp > 1e-6 {
            self.dir_steps = self.dir_steps.saturating_add(1).min(100);
            self.anchor_age += dt_s;
            let disp = p - self.anchor;
            if disp >= 0.0075 {
                let v_inst = disp / self.anchor_age.max(dt_s);
                let alpha = dt_s / (dt_s + 0.005);
                if self.vel_ema <= 1e-6 {
                    self.vel_ema = v_inst;
                } else {
                    self.vel_ema += alpha * (v_inst - self.vel_ema);
                }
                self.anchor = p;
                self.anchor_age = 0.0;
            }
        } else {
            self.anchor_age += dt_s;
            self.vel_ema *= (-dt_s / 0.009).exp();
            if self.anchor_age > 0.020 {
                self.dir_steps = 0;
                self.vel_ema = 0.0;
            }
        }

        let min_p = ((idle_noise_lsb.clamp(0.0, 3.0) / 255.0) * 2.2).max(0.012);
        if self.dir_steps >= 2 && p >= min_p && self.vel_ema >= 0.25 {
            let lead = (self.vel_ema * dt_comp).clamp(0.0, 0.04);
            (p + lead).clamp(0.0, 1.0)
        } else {
            p
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TriggerHardwareFilterState {
    noise: TriggerNoiseGuard,
    phase: PhaseTriggerState,
    dt_ema: f64,
    last_phase_lead_ms: f64,
    chatter_guard_ms_left: f64,
    was_pre_turbo_engaged: bool,
    sub_lsb_rem: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TriggerState {
    pub active: bool,
    pub peak: f64,
    pub valley: f64,
    pub pulse_elapsed_ms: f64,
    pub release_drop_ms: f64,
    pub latched_out: f64,
    pub turbo_peak_norm: f64,
    pub turbo: TurboPulseState,
    pub hardware: TriggerHardwareFilterState,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct TriggerOutput {
    pub raw_norm: f64,
    pub out_norm: f64,
    pub out_u8: u8,
    pub actuated: bool,
    #[serde(default)]
    pub held_actuated: bool,
    #[serde(default)]
    pub turbo_active: bool,
    #[serde(default)]
    pub phase_lead_ms: f64,
}

impl TriggerConfig {
    pub fn sanitize_finite(&mut self) {
        let def = Self::default();
        sanitize_deadzone_finite(&mut self.deadzone, &def.deadzone);
        sanitize_curve_mode_finite(&mut self.curve_mode);
        sanitize_control_points_finite(&mut self.control_points);
        self.actuation_point = finite_or(self.actuation_point, def.actuation_point);
        self.fixed_max = finite_or(self.fixed_max, def.fixed_max);
        self.rapid_press_delta = finite_or(self.rapid_press_delta, def.rapid_press_delta);
        self.rapid_release_delta = finite_or(self.rapid_release_delta, def.rapid_release_delta);
        self.hysteresis = finite_or(self.hysteresis, def.hysteresis);
        self.min_pulse_ms = finite_or(self.min_pulse_ms, def.min_pulse_ms);
        self.release_hold_ms = finite_or(self.release_hold_ms, def.release_hold_ms);
        self.turbo_rate_hz = finite_or(self.turbo_rate_hz, def.turbo_rate_hz);
        self.turbo_duty_pct = finite_or(self.turbo_duty_pct, def.turbo_duty_pct);
    }

    pub fn sanitized_deadzone(&self) -> (f64, f64, f64, f64) {
        let inner = self.deadzone.inner.clamp(0.0, 0.49);
        let outer = self.deadzone.outer.clamp((inner + 0.05).min(1.0), 1.0);
        let anti_inner = self.deadzone.anti_inner.clamp(0.0, 0.49);
        let anti_outer = self.deadzone.anti_outer.clamp((anti_inner + 0.05).min(1.0), 1.0);
        (inner, outer, anti_inner, anti_outer)
    }

    pub fn sanitized_curve_points(&self) -> Vec<CurvePoint> {
        let mut interior: Vec<CurvePoint> = self
            .control_points
            .iter()
            .take(64)
            .map(|p| CurvePoint {
                x: p.x.clamp(0.01, 0.99),
                y: p.y.clamp(0.0, 1.0),
            })
            .collect();
        interior.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut pts = Vec::with_capacity(interior.len() + 2);
        pts.push(CurvePoint { x: 0.0, y: 0.0 });
        let mut prev_x = 0.0;
        let mut prev_y = 0.0;
        for p in interior {
            let x = p.x.max(prev_x + 1e-4).min(0.999);
            if x >= 0.999 {
                continue;
            }
            let y = p.y.max(prev_y).min(1.0);
            pts.push(CurvePoint { x, y });
            prev_x = x;
            prev_y = y;
        }
        pts.push(CurvePoint { x: 1.0, y: 1.0 });
        pts
    }

    pub fn eval_curve(&self, r_norm: f64) -> f64 {
        let r = r_norm.clamp(0.0, 1.0);
        if r <= 0.0 {
            return 0.0;
        }
        if r >= 1.0 {
            return 1.0;
        }
        match self.curve_mode {
            CurveMode::Linear => r,
            CurveMode::Concave { curvature } => {
                let gamma = 1.0 + curvature.clamp(0.0, 1.0) * 2.0;
                r.powf(gamma).clamp(0.0, 1.0)
            }
            CurveMode::Convex { curvature } => {
                let gamma = 1.0 - curvature.clamp(0.0, 1.0) * 0.65;
                r.powf(gamma).clamp(0.0, 1.0)
            }
            CurveMode::Custom { curvature } => {
                let pts = self.sanitized_curve_points();
                let c = curvature.clamp(0.0, 1.0);
                if c <= 1e-4 {
                    eval_piecewise_linear(&pts, r)
                } else if c >= 1.0 - 1e-4 {
                    eval_pchip(&pts, r)
                } else {
                    let lin = eval_piecewise_linear(&pts, r);
                    let smooth = eval_pchip(&pts, r);
                    (lin + c * (smooth - lin)).clamp(0.0, 1.0)
                }
            }
        }
    }

    pub fn sample_curve(&self, steps: usize) -> Vec<CurvePoint> {
        let n = steps.clamp(2, 501);
        (0..n)
            .map(|i| {
                let x = i as f64 / (n - 1) as f64;
                CurvePoint {
                    x,
                    y: self.eval_curve(x),
                }
            })
            .collect()
    }

    pub fn process(&self, raw: u8, state: &mut TriggerState) -> TriggerOutput {
        self.process_dt(raw, state, 4.0)
    }

    pub fn process_dt(&self, raw: u8, state: &mut TriggerState, dt_ms: f64) -> TriggerOutput {
        self.process_with_hardware(raw, state, dt_ms, &TriggerHardwareConfig::raw_bypass(), false)
    }

    pub fn process_with_hardware(
        &self,
        raw: u8,
        state: &mut TriggerState,
        dt_ms: f64,
        hw: &TriggerHardwareConfig,
        low_latency: bool,
    ) -> TriggerOutput {
        let physical_raw_norm = (raw as f64 / 255.0).clamp(0.0, 1.0);
        let dt = dt_ms.clamp(0.0, 50.0);
        let dt_s = (dt / 1000.0).clamp(0.0001, 0.05);
        let is_raw_bypass = hw.kind == TriggerModuleKind::RawBypass;

        let mut phase_lead_ms = 0.0;
        let mut active_vel = 0.0;
        let cond_raw = if is_raw_bypass {
            state.hardware.chatter_guard_ms_left = 0.0;
            state.hardware.was_pre_turbo_engaged = false;
            state.hardware.last_phase_lead_ms = 0.0;
            state.hardware.sub_lsb_rem = 0.0;
            physical_raw_norm
        } else {
            let mut p = if hw.idle_noise_lsb > 1e-4 {
                state
                    .hardware
                    .noise
                    .apply(physical_raw_norm, hw.idle_noise_lsb, dt_s)
            } else {
                physical_raw_norm
            };

            if hw.snap_binary {
                p = if p >= 0.5 { 1.0 } else { 0.0 };
                state.hardware.last_phase_lead_ms = 0.0;
            } else {
                if p > 0.0 {
                    let k_lin = hw.linearity_bias.clamp(-0.25, 0.25);
                    if k_lin.abs() > 1e-6 {
                        p = (p + k_lin * p * (1.0 - p * p)).clamp(0.0, 1.0);
                    }
                    let s_stic = hw.micro_stiction_comp.clamp(0.0, 0.25);
                    let tau_n = (hw.idle_noise_lsb.clamp(0.0, 3.0) / 255.0).max(0.004);
                    if s_stic > 1e-6 && p > tau_n && p < 0.14 {
                        let m1 = smoothstep_trig(tau_n, tau_n + 0.02, p);
                        let u = ((p - tau_n) / (0.14 - tau_n).max(1e-6)).clamp(0.0, 1.0);
                        p = (p * (1.0 + s_stic * m1 * (1.0 - u) * (1.0 - u))).clamp(0.0, 1.0);
                    }
                }
                if state.hardware.dt_ema <= 0.0 {
                    state.hardware.dt_ema = dt_s;
                } else {
                    let a_dt = dt_s / (dt_s + 0.016);
                    state.hardware.dt_ema += a_dt * (dt_s - state.hardware.dt_ema);
                }
                let zoh_dt = (state.hardware.dt_ema - 0.000125).max(0.0) * 0.5;
                let hw_lag = hw.phase_lag_comp_ms.clamp(0.0, 2.0) / 1000.0;
                let dt_comp = if low_latency {
                    (zoh_dt + hw_lag).clamp(0.0, 0.0025)
                } else {
                    0.0
                };
                phase_lead_ms = dt_comp * 1000.0;
                state.hardware.last_phase_lead_ms = phase_lead_ms;
                p = state.hardware.phase.apply(
                    p,
                    dt_s,
                    dt_comp,
                    hw.idle_noise_lsb,
                    low_latency && dt_comp > 1e-6,
                );
            }

            if self.hair_mode == HairTriggerMode::Adaptive && !hw.snap_binary {
                state.hardware.chatter_guard_ms_left = 0.0;
                state.hardware.was_pre_turbo_engaged = false;
            } else if state.hardware.chatter_guard_ms_left > 0.0 {
                state.hardware.chatter_guard_ms_left =
                    (state.hardware.chatter_guard_ms_left - dt).max(0.0);
                p = 0.0;
            }
            active_vel = state.hardware.phase.vel_ema.max(state.hardware.noise.vel_ema);
            p
        };

        let raw_norm = cond_raw;
        let (d_in, d_out, a_in, a_out) = self.sanitized_deadzone();
        let hyst = self.hysteresis.clamp(0.0, 0.05);

        let r_norm = if raw_norm <= d_in {
            0.0
        } else {
            ((raw_norm - d_in) / (d_out - d_in)).clamp(0.0, 1.0)
        };

        let was_active = state.active;
        let instant_out = match self.hair_mode {
            HairTriggerMode::Off => {
                let engaged = if was_active {
                    raw_norm > (d_in - hyst).max(0.0)
                } else {
                    r_norm > 0.0
                };
                state.active = engaged;
                if !engaged {
                    0.0
                } else if r_norm <= 0.0 {
                    // Within hysteresis band just below d_in: hold minimum anti-deadzone output
                    a_in.max(0.01)
                } else {
                    let curved = self.eval_curve(r_norm);
                    if curved > 0.0 {
                        (a_in + curved * (a_out - a_in)).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                }
            }
            HairTriggerMode::Fixed => {
                let thresh = self.actuation_point.clamp(0.005, 0.95).max(d_in);
                let release_thresh = (thresh - hyst).max(0.0);
                let active = if was_active {
                    raw_norm > release_thresh
                } else {
                    raw_norm > d_in && raw_norm >= thresh
                };
                state.active = active;
                if !active {
                    0.0
                } else {
                    let eff_max = self.fixed_max.clamp(thresh, 1.0);
                    if eff_max <= thresh + 0.004 {
                        a_out
                    } else {
                        let span_norm = ((raw_norm - thresh) / (eff_max - thresh)).clamp(0.0, 1.0);
                        let curved = self.eval_curve(span_norm);
                        let start = a_in.max(0.01);
                        (start + curved * (a_out - start)).clamp(0.0, 1.0)
                    }
                }
            }
            HairTriggerMode::Adaptive => {
                let floor = d_in.max(self.actuation_point.clamp(0.005, 0.95));
                let press_delta = self.rapid_press_delta.clamp(0.01, 0.30);
                // Minimum 3% release delta prevents 1-2% ADC / motor-stop jitter from dropping while held.
                let release_delta = self.rapid_release_delta.clamp(0.03, 0.30);

                if raw_norm <= d_in {
                    state.active = false;
                    state.peak = 0.0;
                    state.valley = raw_norm;
                } else if !state.active {
                    if raw_norm < state.valley {
                        state.valley = raw_norm;
                    }
                    if raw_norm >= floor
                        && (raw_norm - state.valley >= press_delta || state.valley <= d_in)
                    {
                        state.active = true;
                        state.peak = raw_norm;
                    }
                } else {
                    if raw_norm > state.peak {
                        state.peak = raw_norm;
                    }
                    if state.peak - raw_norm >= release_delta {
                        state.active = false;
                        state.valley = raw_norm;
                    }
                }

                if state.active {
                    a_out
                } else {
                    0.0
                }
            }
        };

        // Stabilizer envelope: zero press delay, protects feather taps (min_pulse) & light spray holds (release_hold).
        let min_pulse = self.min_pulse_ms.clamp(0.0, 40.0);
        let hw_spray = if is_raw_bypass {
            0.0
        } else {
            hw.spray_hold_ms.clamp(0.0, 15.0)
        };
        let rel_hold = match self.hair_mode {
            HairTriggerMode::Adaptive => 0.0,
            _ => self.release_hold_ms.max(hw_spray).clamp(0.0, 40.0),
        };

        let out_norm = if instant_out > 0.0 {
            if !was_active {
                state.pulse_elapsed_ms = dt;
            } else {
                state.pulse_elapsed_ms = (state.pulse_elapsed_ms + dt).min(1000.0);
            }
            state.release_drop_ms = 0.0;
            state.latched_out = instant_out;
            instant_out
        } else if state.latched_out > 0.0 {
            state.pulse_elapsed_ms = (state.pulse_elapsed_ms + dt).min(1000.0);
            state.release_drop_ms = (state.release_drop_ms + dt).min(1000.0);
            let within_pulse = min_pulse > 0.0 && state.pulse_elapsed_ms <= min_pulse;
            let within_hold = rel_hold > 0.0 && state.release_drop_ms <= rel_hold;
            if within_pulse || within_hold {
                state.latched_out
            } else {
                state.latched_out = 0.0;
                0.0
            }
        } else {
            0.0
        };

        let step_dt = dt.max(0.05);
        let engaged = out_norm > 0.0;
        if !is_raw_bypass && !(self.hair_mode == HairTriggerMode::Adaptive && !hw.snap_binary) {
            if engaged {
                state.hardware.was_pre_turbo_engaged = true;
            } else if state.hardware.was_pre_turbo_engaged {
                state.hardware.was_pre_turbo_engaged = false;
                let guard_ms = hw.post_release_chatter_ms.clamp(0.0, 20.0);
                if guard_ms > 0.0 {
                    state.hardware.chatter_guard_ms_left = guard_ms;
                }
            }
        }
        if engaged {
            state.turbo_peak_norm = out_norm.max(state.turbo_peak_norm.max(0.0));
        } else if !self.continuous_trigger || !self.turbo_enabled {
            state.turbo_peak_norm = 0.0;
        }

        let (pulse_high, held_actuated, turbo_active) = state.turbo.step(
            engaged,
            self.turbo_enabled,
            self.turbo_rate_hz,
            self.turbo_duty_pct,
            self.continuous_trigger,
            step_dt,
        );

        let final_norm = if self.turbo_enabled && self.turbo_rate_hz >= 1.0 {
            if turbo_active && pulse_high {
                if out_norm > 0.0 {
                    out_norm
                } else {
                    state.turbo_peak_norm.max(a_out)
                }
            } else {
                if !held_actuated {
                    state.turbo_peak_norm = 0.0;
                }
                0.0
            }
        } else {
            state.turbo_peak_norm = 0.0;
            out_norm
        };

        let use_sub_lsb = !is_raw_bypass
            && low_latency
            && !hw.snap_binary
            && final_norm > 0.002
            && final_norm < 0.998
            && (active_vel >= 0.03 || state.hardware.phase.dir_steps >= 1);
        let out_u8 = if use_sub_lsb {
            denormalize_u8_trigger_sub_lsb(final_norm, &mut state.hardware.sub_lsb_rem)
        } else {
            state.hardware.sub_lsb_rem = 0.0;
            (final_norm * 255.0).round().clamp(0.0, 255.0) as u8
        };
        TriggerOutput {
            raw_norm: physical_raw_norm,
            out_norm: final_norm,
            out_u8,
            actuated: out_u8 > 0,
            held_actuated,
            turbo_active,
            phase_lead_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_hair_trigger_snaps_instantly_at_threshold() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Fixed;
        cfg.actuation_point = 0.03;
        cfg.deadzone.inner = 0.01;
        let mut st = TriggerState::default();

        let idle = cfg.process(2, &mut st);
        assert_eq!(idle.out_u8, 0);
        assert!(!idle.actuated);

        let fire = cfg.process(9, &mut st);
        assert_eq!(fire.out_u8, 255);
        assert!(fire.actuated);
    }

    #[test]
    fn adaptive_rapid_trigger_resets_and_reactuates_mid_stroke() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Adaptive;
        cfg.actuation_point = 0.03;
        cfg.rapid_press_delta = 0.02;
        cfg.rapid_release_delta = 0.03;
        cfg.deadzone.inner = 0.01;
        let mut st = TriggerState::default();

        assert_eq!(cfg.process(102, &mut st).out_u8, 255);
        assert_eq!(cfg.process(92, &mut st).out_u8, 0);
        assert_eq!(cfg.process(100, &mut st).out_u8, 255);

        let mut noisy_cfg = cfg.clone();
        noisy_cfg.rapid_release_delta = 0.01;
        let mut noisy_st = TriggerState::default();
        assert_eq!(noisy_cfg.process(102, &mut noisy_st).out_u8, 255);
        assert_eq!(noisy_cfg.process(100, &mut noisy_st).out_u8, 255);
    }

    #[test]
    fn fixed_feather_hysteresis_and_min_pulse_stabilize_light_holds() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Fixed;
        cfg.deadzone.inner = 0.005;
        cfg.actuation_point = 0.015; // ~4/255
        cfg.fixed_max = 0.015;
        cfg.hysteresis = 0.006; // releases only below ~0.009 (<= 2/255)
        cfg.min_pulse_ms = 10.0;
        cfg.release_hold_ms = 5.0;
        let mut st = TriggerState::default();

        // Feather press to 4/255 (1.57%) fires immediately at 255
        assert_eq!(cfg.process_dt(4, &mut st, 1.0).out_u8, 255);
        // 1-LSB tremor dip to 3/255 (1.18%) stays locked active via hysteresis without dropping
        assert_eq!(cfg.process_dt(3, &mut st, 1.0).out_u8, 255);
        assert!(st.active);

        // Full release to 0 still honors min_pulse_ms (10 ms) & release_hold_ms (5 ms) before dropping
        assert_eq!(cfg.process_dt(0, &mut st, 4.0).out_u8, 255);
        assert_eq!(cfg.process_dt(0, &mut st, 4.0).out_u8, 255);
        assert_eq!(cfg.process_dt(0, &mut st, 4.0).out_u8, 0);
    }

    #[test]
    fn fixed_initial_max_ramps_short_stroke_proportionally() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Fixed;
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.anti_inner = 0.20;
        cfg.deadzone.anti_outer = 1.0;
        cfg.actuation_point = 0.02;
        cfg.fixed_max = 0.12;
        cfg.hysteresis = 0.0;
        let mut st = TriggerState::default();

        assert_eq!(cfg.process_dt(4, &mut st, 1.0).out_u8, 0);
        let mid = cfg.process_dt(18, &mut st, 1.0); // ~0.0706 -> halfway across 0.02..0.12
        assert!(mid.out_norm > 0.50 && mid.out_norm < 0.70);
        assert_eq!(cfg.process_dt(31, &mut st, 1.0).out_u8, 255); // >= 0.12 hits 100%
    }

    #[test]
    fn trigger_turbo_pulses_30hz_and_keeps_held_actuated_steady() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Fixed;
        cfg.actuation_point = 0.02;
        cfg.fixed_max = 0.02;
        cfg.hysteresis = 0.0;
        cfg.turbo_enabled = true;
        cfg.turbo_rate_hz = 30.0;
        cfg.turbo_duty_pct = 50.0;
        cfg.continuous_trigger = false;
        let mut st = TriggerState::default();

        // Feather pull R2 = 128 immediately triggers 255 on first frame with held_actuated steady
        let first = cfg.process_dt(128, &mut st, 1.0);
        assert_eq!(first.out_u8, 255);
        assert!(first.actuated && first.held_actuated && first.turbo_active);

        let mut prev_act = first.actuated;
        let mut rising_edges = 1u32;
        for _ in 1..100 {
            let out = cfg.process_dt(128, &mut st, 1.0);
            assert!(out.held_actuated, "trigger held_actuated must remain steady during turbo cycles");
            if out.actuated {
                assert_eq!(out.out_u8, 255);
            } else {
                assert_eq!(out.out_u8, 0);
            }
            if out.actuated && !prev_act {
                rising_edges += 1;
            }
            prev_act = out.actuated;
        }
        assert_eq!(rising_edges, 3, "expected 3 crisp cycles in 100ms at 30 Hz");

        // Releasing trigger stops cleanly
        let rel = cfg.process_dt(0, &mut st, 1.0);
        assert!(!rel.actuated && !rel.held_actuated && !rel.turbo_active && rel.out_u8 == 0);
    }

    #[test]
    fn trigger_continuous_lock_fires_on_single_tap_and_resets_cleanly() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Fixed;
        cfg.actuation_point = 0.02;
        cfg.fixed_max = 0.02;
        cfg.hysteresis = 0.0;
        cfg.turbo_enabled = true;
        cfg.turbo_rate_hz = 20.0;
        cfg.turbo_duty_pct = 50.0;
        cfg.continuous_trigger = true;
        let mut st = TriggerState::default();

        // Tap 1 ON then release: continuous 20 Hz auto-fire stays active
        assert_eq!(cfg.process_dt(200, &mut st, 1.0).out_u8, 255);
        assert!(cfg.process_dt(0, &mut st, 1.0).held_actuated);
        let mut saw_zero = false;
        let mut saw_full = false;
        for _ in 0..60 {
            let out = cfg.process_dt(0, &mut st, 1.0);
            assert!(out.held_actuated);
            if out.out_u8 == 255 { saw_full = true; } else if out.out_u8 == 0 { saw_zero = true; }
        }
        assert!(saw_zero && saw_full);

        // Tap 2 stops continuous lock cleanly
        let stop = cfg.process_dt(200, &mut st, 1.0);
        assert!(!stop.held_actuated && !stop.actuated && stop.out_u8 == 0);
    }

    #[test]
    fn trigger_raw_bypass_preserves_legacy_identity_even_with_low_latency() {
        let mut analog_cfg = TriggerConfig::default();
        analog_cfg.hair_mode = HairTriggerMode::Off;
        let hw = TriggerHardwareConfig::raw_bypass();

        let mut st_legacy = TriggerState::default();
        let mut st_hw = TriggerState::default();
        for raw in 0..=255_u8 {
            let a = analog_cfg.process_dt(raw, &mut st_legacy, 1.0);
            let b = analog_cfg.process_with_hardware(raw, &mut st_hw, 1.0, &hw, true);
            assert_eq!(a.out_u8, b.out_u8, "raw={raw} mismatch");
            assert!((a.out_norm - b.out_norm).abs() < 1e-12);
            assert_eq!(b.phase_lead_ms, 0.0);
        }
    }

    #[test]
    fn oem_pot_noise_guard_and_pull_only_phase_lead_without_release_overshoot() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Off;
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        let hw = TriggerHardwareConfig::from_preset(TriggerModuleKind::OemPotTrigger);
        let mut st = TriggerState::default();

        // Resting 1-LSB pot jitter must stay locked at 0 without triggering ADS/Fire
        let rest_tick = cfg.process_with_hardware(1, &mut st, 1.0, &hw, true);
        assert_eq!(rest_tick.out_u8, 0);
        assert!(!rest_tick.actuated);
        assert!((rest_tick.raw_norm - (1.0 / 255.0)).abs() < 1e-9);

        // Pull ramp under 1000 Hz develops positive pull phase lead
        let mut saw_lead = false;
        for raw in [15_u8, 35, 60, 90, 125, 160] {
            let out = cfg.process_with_hardware(raw, &mut st, 1.0, &hw, true);
            if out.phase_lead_ms > 0.45 && out.out_u8 > raw {
                saw_lead = true;
            }
        }
        assert!(saw_lead, "expected pull ZOH phase lead > 0.45 ms");

        // Releasing triggers immediate velocity reset -> zero overshoot downward
        let rel = cfg.process_with_hardware(140, &mut st, 1.0, &hw, true);
        assert!(rel.out_u8 >= 140, "release must not overshoot below physical 140, got {}", rel.out_u8);

        // Adaptive Rapid Trigger must NOT suffer spray_hold_ms release delay
        let mut adaptive = TriggerConfig::default();
        adaptive.hair_mode = HairTriggerMode::Adaptive;
        adaptive.deadzone.inner = 0.01;
        adaptive.actuation_point = 0.03;
        adaptive.rapid_press_delta = 0.02;
        adaptive.rapid_release_delta = 0.03;
        let mut ast = TriggerState::default();
        assert_eq!(adaptive.process_with_hardware(120, &mut ast, 1.0, &hw, true).out_u8, 255);
        assert_eq!(adaptive.process_with_hardware(105, &mut ast, 1.0, &hw, true).out_u8, 0);
    }

    #[test]
    fn mouse_click_snap_binary_preserved_under_custom_and_single_chatter_gate() {
        let cfg = TriggerConfig::default();
        let mut hw = TriggerHardwareConfig::from_preset(TriggerModuleKind::MouseClickTrigger);
        hw.kind = TriggerModuleKind::Custom;
        hw.post_release_chatter_ms = 5.0;
        assert!(hw.snap_binary);

        let mut st = TriggerState::default();
        // Microswitch cross 50% snaps immediately to 255
        let press = cfg.process_with_hardware(130, &mut st, 1.0, &hw, true);
        assert_eq!(press.out_u8, 255);
        assert!(press.actuated);

        // Clean release starts single-stage 5.0 ms bounce lockout
        let rel = cfg.process_with_hardware(0, &mut st, 1.0, &hw, true);
        assert_eq!(rel.out_u8, 0);
        let bounce = cfg.process_with_hardware(140, &mut st, 2.0, &hw, true);
        assert_eq!(bounce.out_u8, 0, "mechanical leaf bounce at 2ms < 5ms must be blocked");

        // Intentional press past 5.0 ms fires normally
        let _ = cfg.process_with_hardware(0, &mut st, 4.0, &hw, true);
        let intentional = cfg.process_with_hardware(140, &mut st, 1.0, &hw, true);
        assert_eq!(intentional.out_u8, 255);
    }

    #[test]
    fn hall_trigger_sub_lsb_diffusion_preserves_zero_and_255_locks() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Off;
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        let hw = TriggerHardwareConfig::from_preset(TriggerModuleKind::HallTrigger);
        let mut st = TriggerState::default();

        assert_eq!(cfg.process_with_hardware(0, &mut st, 1.0, &hw, true).out_u8, 0);
        assert_eq!(cfg.process_with_hardware(255, &mut st, 1.0, &hw, true).out_u8, 255);

        let mut values = Vec::new();
        for i in 1..=20 {
            let raw = 20 + (i / 3) as u8;
            let out = cfg.process_with_hardware(raw, &mut st, 1.0, &hw, true);
            assert!((out.raw_norm - (raw as f64 / 255.0)).abs() < 1e-9);
            values.push(out.out_u8);
        }
        assert!(values.last().unwrap() > values.first().unwrap());
    }

    #[test]
    fn adaptive_rapid_trigger_stationary_release_never_phantom_fires() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Adaptive;
        cfg.deadzone.inner = 0.01;
        cfg.actuation_point = 0.03;
        cfg.rapid_press_delta = 0.02;
        cfg.rapid_release_delta = 0.03;
        let hw = TriggerHardwareConfig::from_preset(TriggerModuleKind::OemPotTrigger);
        let mut st = TriggerState::default();

        // Pull to 120 -> fires
        assert_eq!(cfg.process_with_hardware(120, &mut st, 1.0, &hw, true).out_u8, 255);
        // Reset slightly to 105 -> stops firing immediately
        assert_eq!(cfg.process_with_hardware(105, &mut st, 1.0, &hw, true).out_u8, 0);
        // Hold stationary at 105 across multiple ticks spanning past post_release_chatter_ms (2.0 ms)
        for tick in 0..10 {
            let out = cfg.process_with_hardware(105, &mut st, 1.0, &hw, true);
            assert_eq!(
                out.out_u8, 0,
                "stationary Adaptive hold at tick {tick} must never phantom re-fire"
            );
        }
        // Genuine subsequent pull >= rapid_press_delta re-fires cleanly
        assert_eq!(cfg.process_with_hardware(115, &mut st, 1.0, &hw, true).out_u8, 255);
    }

    #[test]
    fn oem_pot_noise_guard_suppresses_initialized_rest_flicker() {
        let mut cfg = TriggerConfig::default();
        cfg.hair_mode = HairTriggerMode::Off;
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        let hw = TriggerHardwareConfig::from_preset(TriggerModuleKind::OemPotTrigger);
        let mut st = TriggerState::default();

        // Frame 0 initializes at rest = 0
        assert_eq!(cfg.process_with_hardware(0, &mut st, 1.0, &hw, true).out_u8, 0);
        // Subsequent 0 <-> 1 pot contact jitter must remain locked at 0
        for &raw in &[1_u8, 0, 1, 1, 0, 1, 0, 1] {
            let out = cfg.process_with_hardware(raw, &mut st, 1.0, &hw, true);
            assert_eq!(out.out_u8, 0, "resting 1-LSB flicker leaked on raw={raw}");
            assert!(!out.actuated, "resting 1-LSB flicker wrongly actuated on raw={raw}");
        }
        // Genuine pull past noise zone (raw = 3) engages immediately
        assert!(cfg.process_with_hardware(3, &mut st, 1.0, &hw, true).out_u8 > 0);
    }
}
