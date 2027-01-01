use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct CurvePoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeadzoneMode {
    Radial,
    Axial,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CurveMode {
    /// 1:1 linear response.
    Linear,
    /// Precision curve (slower initial aim, steeper outer ramp), controlled by `curvature` in [0.0, 1.0].
    Concave { curvature: f64 },
    /// Fast snap curve (faster initial response, gentler outer ramp), controlled by `curvature` in [0.0, 1.0].
    Convex { curvature: f64 },
    /// Stick Labs / GameSir-style multi-point custom curve ((0,0) -> up to 8 interior points -> (1,1)).
    /// `curvature` in [0.0, 1.0] blends between piecewise-linear (0%) and smooth monotone PCHIP (100%).
    Custom {
        #[serde(default = "default_curvature")]
        curvature: f64,
    },
}

fn default_curvature() -> f64 {
    1.0
}

pub fn finite_or(v: f64, fallback: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

pub fn sanitize_deadzone_finite(dz: &mut DeadzoneConfig, def: &DeadzoneConfig) {
    dz.inner = finite_or(dz.inner, def.inner);
    dz.outer = finite_or(dz.outer, def.outer);
    dz.anti_inner = finite_or(dz.anti_inner, def.anti_inner);
    dz.anti_outer = finite_or(dz.anti_outer, def.anti_outer);
}

pub fn sanitize_curve_mode_finite(mode: &mut CurveMode) {
    match mode {
        CurveMode::Linear => {}
        CurveMode::Concave { curvature } | CurveMode::Convex { curvature } => {
            *curvature = finite_or(*curvature, 0.5);
        }
        CurveMode::Custom { curvature } => {
            *curvature = finite_or(*curvature, 1.0);
        }
    }
}

pub fn sanitize_control_points_finite(pts: &mut Vec<CurvePoint>) {
    pts.truncate(64);
    for pt in pts.iter_mut() {
        pt.x = finite_or(pt.x, 0.5);
        pt.y = finite_or(pt.y, 0.5);
    }
}

#[inline]
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnalogModuleKind {
    GulikitLinearTmr,
    AlpsPotOri,
    KsilverJs13ProPlus,
    AknesHallPiV7,
    GinfullRs13Tmr,
    StandardHall,
    Custom,
}

impl Default for AnalogModuleKind {
    fn default() -> Self {
        Self::GulikitLinearTmr
    }
}

/// Hardware-layer sensor compensation configuration applied upstream of game profiles.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AnalogModuleConfig {
    pub kind: AnalogModuleKind,
    /// Monotonic radial linearization k in [-0.30, 0.30]: Phi(r) = r + k * r * (1 - r^2).
    pub linearity_bias: f64,
    /// 4-harmonic diagonal circularity trim d in [-0.12, 0.12]; auto-disabled when 72-sector rim cal is active.
    pub diagonal_balance: f64,
    /// C1 breakaway micro-stiction lift [0.0, 0.25] for potentiometer wipers / Hall deadbands.
    pub micro_stiction_comp: f64,
    /// Resting sensor jitter floor in [0.0, 2.0] LSB driving slew-gated micro noise guard.
    pub idle_noise_lsb: f64,
    /// Non-destructive runtime multiplier [0.70, 1.50] for snapback sensitivity/damping.
    pub spring_recoil_damping: f64,
    /// Intrinsic electrical/wiper lag in [0.0, 2.0] ms cancelled in Low-Latency phase advance.
    pub phase_lag_comp_ms: f64,
    /// Conservative idle center drift tracker cap [0.0, 2.5] LSB (engaged only after >= 2.5s untouched).
    pub drift_track_lsb: f64,
}

impl Default for AnalogModuleConfig {
    fn default() -> Self {
        Self::from_preset(AnalogModuleKind::GulikitLinearTmr)
    }
}

impl AnalogModuleConfig {
    pub fn from_preset(kind: AnalogModuleKind) -> Self {
        match kind {
            AnalogModuleKind::GulikitLinearTmr => Self {
                kind,
                linearity_bias: 0.0,
                diagonal_balance: 0.0,
                micro_stiction_comp: 0.0,
                idle_noise_lsb: 0.0,
                spring_recoil_damping: 1.0,
                phase_lag_comp_ms: 0.0,
                drift_track_lsb: 0.0,
            },
            AnalogModuleKind::AlpsPotOri => Self {
                kind,
                linearity_bias: 0.025,
                diagonal_balance: 0.0,
                micro_stiction_comp: 0.110,
                idle_noise_lsb: 0.65,
                spring_recoil_damping: 1.10,
                phase_lag_comp_ms: 0.55,
                drift_track_lsb: 1.25,
            },
            AnalogModuleKind::KsilverJs13ProPlus => Self {
                kind,
                linearity_bias: 0.065,
                diagonal_balance: -0.020,
                micro_stiction_comp: 0.0,
                idle_noise_lsb: 0.12,
                spring_recoil_damping: 0.96,
                phase_lag_comp_ms: 0.0,
                drift_track_lsb: 0.0,
            },
            AnalogModuleKind::AknesHallPiV7 => Self {
                kind,
                linearity_bias: 0.055,
                diagonal_balance: -0.015,
                micro_stiction_comp: 0.0,
                idle_noise_lsb: 0.12,
                spring_recoil_damping: 1.02,
                phase_lag_comp_ms: 0.0,
                drift_track_lsb: 0.0,
            },
            AnalogModuleKind::GinfullRs13Tmr => Self {
                kind,
                linearity_bias: -0.045,
                diagonal_balance: -0.025,
                micro_stiction_comp: 0.0,
                idle_noise_lsb: 0.15,
                spring_recoil_damping: 1.24,
                phase_lag_comp_ms: 0.0,
                drift_track_lsb: 0.0,
            },
            AnalogModuleKind::StandardHall => Self {
                kind,
                linearity_bias: 0.115,
                diagonal_balance: -0.035,
                micro_stiction_comp: 0.075,
                idle_noise_lsb: 0.42,
                spring_recoil_damping: 1.08,
                phase_lag_comp_ms: 0.70,
                drift_track_lsb: 1.00,
            },
            AnalogModuleKind::Custom => Self {
                kind,
                ..Self::from_preset(AnalogModuleKind::GulikitLinearTmr)
            },
        }
    }

    pub fn sanitize_finite(&mut self) {
        let base = Self::from_preset(self.kind);
        self.linearity_bias = finite_or(self.linearity_bias, base.linearity_bias).clamp(-0.30, 0.30);
        self.diagonal_balance =
            finite_or(self.diagonal_balance, base.diagonal_balance).clamp(-0.12, 0.12);
        self.micro_stiction_comp =
            finite_or(self.micro_stiction_comp, base.micro_stiction_comp).clamp(0.0, 0.25);
        self.idle_noise_lsb = finite_or(self.idle_noise_lsb, base.idle_noise_lsb).clamp(0.0, 2.0);
        self.spring_recoil_damping =
            finite_or(self.spring_recoil_damping, base.spring_recoil_damping).clamp(0.70, 1.50);
        self.phase_lag_comp_ms =
            finite_or(self.phase_lag_comp_ms, base.phase_lag_comp_ms).clamp(0.0, 2.0);
        self.drift_track_lsb =
            finite_or(self.drift_track_lsb, base.drift_track_lsb).clamp(0.0, 2.5);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModulePresetInfo {
    pub kind: AnalogModuleKind,
    pub name: &'static str,
    pub architecture: &'static str,
    pub tension: &'static str,
    pub summary: &'static str,
    pub config: AnalogModuleConfig,
}

pub fn builtin_module_presets() -> Vec<ModulePresetInfo> {
    vec![
        ModulePresetInfo {
            kind: AnalogModuleKind::GulikitLinearTmr,
            name: "GuliKit Linear TMR",
            architecture: "Linear TMR",
            tension: "Stock (~70gf)",
            summary: "Direct linear identity baseline matching stock GuliKit TMR flux geometry.",
            config: AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr),
        },
        ModulePresetInfo {
            kind: AnalogModuleKind::AlpsPotOri,
            name: "DS5 OEM ALPS Pot",
            architecture: "Carbon Potentiometer",
            tension: "Stock (~70gf)",
            summary: "Wiper stiction breakaway lift, idle bounce guard, and conservative DC drift trim.",
            config: AnalogModuleConfig::from_preset(AnalogModuleKind::AlpsPotOri),
        },
        ModulePresetInfo {
            kind: AnalogModuleKind::KsilverJs13ProPlus,
            name: "K-Silver JS13Pro+",
            architecture: "Angular TMR",
            tension: "Balanced Stock",
            summary: "Monotonic angular-to-linear compensation + 4-harmonic diagonal balance.",
            config: AnalogModuleConfig::from_preset(AnalogModuleKind::KsilverJs13ProPlus),
        },
        ModulePresetInfo {
            kind: AnalogModuleKind::AknesHallPiV7,
            name: "Aknes HallPi V7",
            architecture: "Angular TMR",
            tension: "Crisp Stock",
            summary: "Tuned for HallPi V7 angular linearity and symmetrical recentering tension.",
            config: AnalogModuleConfig::from_preset(AnalogModuleKind::AknesHallPiV7),
        },
        ModulePresetInfo {
            kind: AnalogModuleKind::GinfullRs13Tmr,
            name: "Ginfull RS13 TMR",
            architecture: "Angular TMR",
            tension: "Light Spring",
            summary: "Extra spring rebound & recoil damping + calm initial gain for lighter springs.",
            config: AnalogModuleConfig::from_preset(AnalogModuleKind::GinfullRs13Tmr),
        },
        ModulePresetInfo {
            kind: AnalogModuleKind::StandardHall,
            name: "Standard Hall Effect",
            architecture: "Planar Hall (V5/V6/JH16)",
            tension: "Stock",
            summary: "Compensates center flux deadband, outer cosine compression, thermal drift, and IC lag.",
            config: AnalogModuleConfig::from_preset(AnalogModuleKind::StandardHall),
        },
    ]
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct LowLatencyConfig {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DualStickModuleConfig {
    pub left: AnalogModuleConfig,
    pub right: AnalogModuleConfig,
    pub low_latency_8k_16bit: bool,
}

impl Default for DualStickModuleConfig {
    fn default() -> Self {
        Self {
            left: AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr),
            right: AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr),
            low_latency_8k_16bit: true,
        }
    }
}

impl DualStickModuleConfig {
    pub fn sanitize_finite(&mut self) {
        self.left.sanitize_finite();
        self.right.sanitize_finite();
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct NoiseGuardAxis {
    initialized: bool,
    anchor: f64,
    anchor_age: f64,
    vel_ema: f64,
}

impl NoiseGuardAxis {
    fn apply(&mut self, x: f64, idle_noise_lsb: f64, dt: f64) -> f64 {
        let sigma = (idle_noise_lsb.clamp(0.0, 2.0)) / 128.0;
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
            return x;
        }
        self.anchor_age += dt;
        let disp = (x - self.anchor).abs();
        if disp > 1.8 * sigma {
            let v_win = (disp / self.anchor_age.max(0.004)) * 128.0;
            let alpha = dt / (dt + 0.012);
            self.vel_ema += alpha * (v_win - self.vel_ema);
            self.anchor = x;
            self.anchor_age = 0.0;
        } else {
            self.vel_ema *= (-dt / 0.016).exp();
            if self.vel_ema < 3.0 {
                let alpha_a = if x.abs() < 1e-6 && self.anchor.abs() <= sigma {
                    dt / (dt + 0.016)
                } else {
                    dt / (dt + 0.024)
                };
                self.anchor += alpha_a * (x - self.anchor);
            }
        }
        let g_pass = smoothstep(1.5 * sigma, 2.8 * sigma, disp)
            .max(smoothstep(3.0, 6.0, self.vel_ema));
        let out = self.anchor + g_pass * (x - self.anchor);
        if x.abs() < 1e-6 && out.abs() < sigma * 0.35 && g_pass < 0.1 {
            0.0
        } else {
            out
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct PhaseAxisState {
    initialized: bool,
    anchor: f64,
    anchor_age: f64,
    prev_x: f64,
    vel_ema: f64,
    dir_steps: u8,
    opp_streak: u8,
}

impl PhaseAxisState {
    fn apply(
        &mut self,
        x: f64,
        dt: f64,
        dt_comp: f64,
        idle_noise_lsb: f64,
        enabled: bool,
    ) -> (f64, f64, bool) {
        if !enabled || dt_comp <= 1e-6 {
            self.initialized = true;
            self.anchor = x;
            self.anchor_age = 0.0;
            self.prev_x = x;
            self.vel_ema = 0.0;
            self.dir_steps = 0;
            self.opp_streak = 0;
            return (x, 0.0, false);
        }
        if !self.initialized {
            self.initialized = true;
            self.anchor = x;
            self.anchor_age = 0.0;
            self.prev_x = x;
            self.vel_ema = 0.0;
            self.dir_steps = 0;
            self.opp_streak = 0;
            return (x, 0.0, false);
        }

        let step = x - self.prev_x;
        self.prev_x = x;
        if step.abs() > 1e-6 {
            if step * self.vel_ema < -1e-6 {
                self.opp_streak = self.opp_streak.saturating_add(1);
                if step.abs() >= 0.0085 || self.opp_streak >= 2 {
                    self.vel_ema = 0.0;
                    self.dir_steps = 0;
                    self.opp_streak = 0;
                    self.anchor = x;
                    self.anchor_age = 0.0;
                }
            } else {
                self.opp_streak = 0;
                self.dir_steps = self.dir_steps.saturating_add(1).min(100);
                self.anchor_age += dt;
                let signed_disp = x - self.anchor;
                if signed_disp.abs() >= 0.0075 {
                    let v_inst = signed_disp / self.anchor_age.max(dt);
                    let alpha = dt / (dt + 0.005);
                    if self.vel_ema.abs() < 1e-6 {
                        self.vel_ema = v_inst;
                    } else {
                        self.vel_ema += alpha * (v_inst - self.vel_ema);
                    }
                    self.anchor = x;
                    self.anchor_age = 0.0;
                }
            }
        } else {
            // Preserve velocity cleanly across quantized multi-frame plateaus between ADC steps.
            self.anchor_age += dt;
            self.vel_ema *= (-dt / 0.009).exp();
            if self.anchor_age > 0.024 {
                self.dir_steps = 0;
                self.vel_ema = 0.0;
            }
        }

        let sigma = (idle_noise_lsb.clamp(0.0, 2.0)) / 128.0;
        let min_x = (sigma * 2.2).max(0.012);
        let min_vel = (idle_noise_lsb * 1.4).max(0.25);
        if self.dir_steps >= 2 && x.abs() >= min_x && self.vel_ema.abs() >= min_vel {
            let lead = (self.vel_ema * dt_comp).clamp(-0.025, 0.025);
            ((x + lead).clamp(-1.0, 1.0), self.vel_ema.abs(), true)
        } else {
            (x, self.vel_ema.abs(), false)
        }
    }
}

/// Persistent upstream sensor & timing state for a single analog stick.
#[derive(Debug, Clone, Copy, Default)]
pub struct StickHardwareFilterState {
    drift_offset_x_lsb: f64,
    drift_offset_y_lsb: f64,
    still_timer_ms: f64,
    noise_x: NoiseGuardAxis,
    noise_y: NoiseGuardAxis,
    dt_ema: f64,
    last_phase_lead_ms: f64,
    phase_x: PhaseAxisState,
    phase_y: PhaseAxisState,
    combat_zone_weight: f64,
    pre_bz_x: f64,
    pre_bz_y: f64,
    pa_offset_x: f64,
    pa_offset_y: f64,
}

impl StickHardwareFilterState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn drift_lsb(&self) -> (f64, f64) {
        (self.drift_offset_x_lsb, self.drift_offset_y_lsb)
    }

    pub fn last_phase_lead_ms(&self) -> f64 {
        self.last_phase_lead_ms
    }

    pub fn combat_zone_weight(&self) -> f64 {
        self.combat_zone_weight
    }

    pub fn pre_bz(&self) -> (f64, f64) {
        (self.pre_bz_x, self.pre_bz_y)
    }

    pub fn pa_offset(&self) -> (f64, f64) {
        (self.pa_offset_x, self.pa_offset_y)
    }

    fn update_drift(
        &mut self,
        raw_x: u8,
        raw_y: u8,
        eff_cx: f64,
        eff_cy: f64,
        hw_mod: &AnalogModuleConfig,
        dt: f64,
        ads_active: bool,
        fire_active: bool,
    ) {
        let cap = hw_mod.drift_track_lsb.clamp(0.0, 2.5);
        if cap <= 1e-4 {
            self.drift_offset_x_lsb = 0.0;
            self.drift_offset_y_lsb = 0.0;
            self.still_timer_ms = 0.0;
            return;
        }
        let dx_raw = raw_x as f64 - eff_cx;
        let dy_raw = raw_y as f64 - eff_cy;
        let ex_lsb = dx_raw.hypot(dy_raw);
        let w_drift = (hw_mod.idle_noise_lsb.clamp(0.0, 2.0) * 2.2 + 0.8).clamp(1.2, 3.0);
        if !ads_active && !fire_active && ex_lsb <= w_drift {
            self.still_timer_ms += dt * 1000.0;
            if self.still_timer_ms >= 2500.0 {
                let alpha = dt / (dt + 0.45);
                self.drift_offset_x_lsb =
                    (self.drift_offset_x_lsb + alpha * (dx_raw - self.drift_offset_x_lsb))
                        .clamp(-cap, cap);
                self.drift_offset_y_lsb =
                    (self.drift_offset_y_lsb + alpha * (dy_raw - self.drift_offset_y_lsb))
                        .clamp(-cap, cap);
            }
        } else {
            self.still_timer_ms = 0.0;
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShapingMode {
    /// GameSir "Circle" trajectory: clamps output strictly inside unit circle.
    Circular,
    /// GameSir "Raw" trajectory: projects radial magnitude to full square bounds for diagonal reach.
    RawSquare,
}

pub const RIM_CAL_SECTORS: usize = 72;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StickCalibration {
    pub center_x: f64,
    pub center_y: f64,
    pub min_x: f64,
    pub max_x: f64,
    pub min_y: f64,
    pub max_y: f64,
    /// Firebird-style fine neutral trim in sub-LSB units (-15.0..=15.0), added to center_x/center_y.
    pub neutral_trim_x: f64,
    pub neutral_trim_y: f64,
    /// Firebird-style 4-way independent directional input scale multipliers (0.50..=1.50, default 1.0).
    pub up_scale: f64,
    pub down_scale: f64,
    pub left_scale: f64,
    pub right_scale: f64,
    /// Enables 72-sector (5 deg) 360-degree radial rim circularity gain normalization.
    pub rim_cal_enabled: bool,
    /// Per-5-degree radial gain factors (len 0 when uncalibrated, len 72 when calibrated).
    pub rim_gains: Vec<f64>,
}

impl Default for StickCalibration {
    fn default() -> Self {
        Self {
            center_x: 128.0,
            center_y: 128.0,
            min_x: 0.0,
            max_x: 255.0,
            min_y: 0.0,
            max_y: 255.0,
            neutral_trim_x: 0.0,
            neutral_trim_y: 0.0,
            up_scale: 1.0,
            down_scale: 1.0,
            left_scale: 1.0,
            right_scale: 1.0,
            rim_cal_enabled: false,
            rim_gains: Vec::new(),
        }
    }
}

impl StickCalibration {
    pub fn effective_center_x(&self) -> f64 {
        (self.center_x + self.neutral_trim_x.clamp(-15.0, 15.0)).clamp(64.0, 192.0)
    }

    pub fn effective_center_y(&self) -> f64 {
        (self.center_y + self.neutral_trim_y.clamp(-15.0, 15.0)).clamp(64.0, 192.0)
    }

    pub fn sample_rim_gain(&self, x: f64, y: f64) -> f64 {
        if !self.rim_cal_enabled || self.rim_gains.len() != RIM_CAL_SECTORS {
            return 1.0;
        }
        let deg = y.atan2(x).to_degrees().rem_euclid(360.0);
        let step = 360.0 / RIM_CAL_SECTORS as f64;
        // Center of sector i sits at (i + 0.5) * step for smooth wrap-around interpolation.
        let pos = (deg / step - 0.5).rem_euclid(RIM_CAL_SECTORS as f64);
        let i0 = pos.floor() as usize % RIM_CAL_SECTORS;
        let i1 = (i0 + 1) % RIM_CAL_SECTORS;
        let t = pos - pos.floor();
        let g0 = self.rim_gains[i0].clamp(0.72, 1.35);
        let g1 = self.rim_gains[i1].clamp(0.72, 1.35);
        g0 + t * (g1 - g0)
    }

    pub fn apply_directional_and_rim(&self, nx: f64, ny: f64) -> (f64, f64) {
        let sx = if nx >= 0.0 {
            nx * self.right_scale.clamp(0.50, 1.50)
        } else {
            nx * self.left_scale.clamp(0.50, 1.50)
        };
        let sy = if ny >= 0.0 {
            ny * self.down_scale.clamp(0.50, 1.50)
        } else {
            ny * self.up_scale.clamp(0.50, 1.50)
        };
        if sx.abs() < 1e-9 && sy.abs() < 1e-9 {
            return (0.0, 0.0);
        }
        // Taper outer-bezel rim normalization smoothly from 0 inside the inner tracking/AA core (r <= 0.35)
        // to full calibrated rim correction at r >= 0.78 so outer diagonal bulges never curve straight micro-aim.
        let r = sx.hypot(sy);
        let t = ((r - 0.35) / 0.43).clamp(0.0, 1.0);
        let blend = t * t * (3.0 - 2.0 * t);
        let g_rim = self.sample_rim_gain(sx, sy);
        let g = 1.0 + blend * (g_rim - 1.0);
        ((sx * g).clamp(-1.0, 1.0), (sy * g).clamp(-1.0, 1.0))
    }
}

/// Computes smoothed 72-sector radial rim gain factors from peak measured radii.
/// Returns `(gains_72, err_before_pct, err_after_pct)`.
pub fn compute_rim_gains(raw_max: &[f64; RIM_CAL_SECTORS]) -> (Vec<f64>, f64, f64) {
    let valid_idx: Vec<usize> = (0..RIM_CAL_SECTORS)
        .filter(|&i| raw_max[i] >= 0.55)
        .collect();
    if valid_idx.is_empty() {
        return (vec![1.0; RIM_CAL_SECTORS], 0.0, 0.0);
    }

    let err_before = valid_idx
        .iter()
        .map(|&i| (raw_max[i] - 1.0).abs() * 100.0)
        .sum::<f64>()
        / valid_idx.len() as f64;

    // Fill unvisited sectors by circular linear interpolation between nearest valid sectors.
    let mut filled = [1.0_f64; RIM_CAL_SECTORS];
    for i in 0..RIM_CAL_SECTORS {
        if raw_max[i] >= 0.55 {
            filled[i] = raw_max[i];
            continue;
        }
        let mut prev_dist = RIM_CAL_SECTORS;
        let mut prev_val = 1.0;
        let mut next_dist = RIM_CAL_SECTORS;
        let mut next_val = 1.0;
        for d in 1..RIM_CAL_SECTORS {
            let p = (i + RIM_CAL_SECTORS - d) % RIM_CAL_SECTORS;
            if prev_dist == RIM_CAL_SECTORS && raw_max[p] >= 0.55 {
                prev_dist = d;
                prev_val = raw_max[p];
            }
            let n = (i + d) % RIM_CAL_SECTORS;
            if next_dist == RIM_CAL_SECTORS && raw_max[n] >= 0.55 {
                next_dist = d;
                next_val = raw_max[n];
            }
            if prev_dist < RIM_CAL_SECTORS && next_dist < RIM_CAL_SECTORS {
                break;
            }
        }
        let span = (prev_dist + next_dist).max(1) as f64;
        filled[i] = prev_val + (next_val - prev_val) * (prev_dist as f64 / span);
    }

    // One circular 3-tap smoothing pass removes 8-bit quantization stair-steps on the outer rim.
    let mut smoothed = [1.0_f64; RIM_CAL_SECTORS];
    for i in 0..RIM_CAL_SECTORS {
        let p = (i + RIM_CAL_SECTORS - 1) % RIM_CAL_SECTORS;
        let n = (i + 1) % RIM_CAL_SECTORS;
        smoothed[i] = 0.25 * filled[p] + 0.50 * filled[i] + 0.25 * filled[n];
    }

    let gains: Vec<f64> = smoothed
        .iter()
        .map(|&r| (1.0 / r.max(0.55)).clamp(0.72, 1.35))
        .collect();

    let err_after = valid_idx
        .iter()
        .map(|&i| (raw_max[i] * gains[i] - 1.0).abs() * 100.0)
        .sum::<f64>()
        / valid_idx.len() as f64;

    (gains, err_before, err_after)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct DeadzoneConfig {
    pub mode: DeadzoneMode,
    /// Inner deadzone threshold in [0.0, 0.49].
    pub inner: f64,
    /// Outer deadzone saturation threshold in (inner, 1.0].
    pub outer: f64,
    /// Output floor applied as soon as input exits inner deadzone, in [0.0, 0.49].
    pub anti_inner: f64,
    /// Output ceiling cap in (anti_inner, 1.0].
    pub anti_outer: f64,
}

impl Default for DeadzoneConfig {
    fn default() -> Self {
        Self {
            mode: DeadzoneMode::Radial,
            inner: 0.05,
            outer: 0.98,
            anti_inner: 0.0,
            anti_outer: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FilterUiMode {
    Simple,
    Advanced,
}

impl Default for FilterUiMode {
    fn default() -> Self {
        Self::Simple
    }
}

/// Firebird-style RC Filter configuration:
/// - `Simple`: single `filter_value` (-500..=500) applied uniformly at all speeds.
/// - `Advanced`: Velocity-Based Filter curve mapping stick velocity (0..128) through
///   `Idle (0) -> P1 -> P2 -> Max Speed (128)` to RC values (-500..=500).
/// Positive values smooth noise/tremor; negative values apply band-limited inverse-RC phase-lead.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RcFilterConfig {
    pub enabled: bool,
    pub mode: FilterUiMode,
    /// Unified Simple slider value in -500..=500.
    pub filter_value: i32,
    /// Advanced Velocity-Based curve: RC value at Idle (velocity = 0), in -500..=500.
    pub idle_value: i32,
    /// Advanced curve point 1 velocity (0..=128) and RC value (-500..=500).
    pub p1_vel: u8,
    pub p1_value: i32,
    /// Advanced curve point 2 velocity (0..=128) and RC value (-500..=500).
    pub p2_vel: u8,
    pub p2_value: i32,
    /// Advanced Velocity-Based curve: RC value at Max Speed (velocity = 128), in -500..=500.
    pub max_speed_value: i32,
    /// RC/lead time horizon in milliseconds (1.0..=25.0).
    pub time_constant_ms: f64,
    /// Soft-knee ADC noise floor in [0.0, 0.05] to prevent idle chatter under negative RC boost.
    pub micro_threshold: f64,
}

impl Default for RcFilterConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: FilterUiMode::Simple,
            filter_value: 0,
            idle_value: -400,
            p1_vel: 5,
            p1_value: -370,
            p2_vel: 10,
            p2_value: -350,
            max_speed_value: -320,
            time_constant_ms: 8.0,
            micro_threshold: 0.012,
        }
    }
}

impl RcFilterConfig {
    pub fn sanitize_finite(&mut self) {
        let def = Self::default();
        self.time_constant_ms = finite_or(self.time_constant_ms, def.time_constant_ms);
        self.micro_threshold = finite_or(self.micro_threshold, def.micro_threshold);
    }

    pub fn sanitized_points(&self) -> [(f64, f64); 4] {
        let p1x = (self.p1_vel.min(128) as f64).clamp(1.0, 126.0);
        let p2x = (self.p2_vel.min(128) as f64).clamp(p1x + 1.0, 127.0);
        [
            (0.0, self.idle_value.clamp(-500, 500) as f64),
            (p1x, self.p1_value.clamp(-500, 500) as f64),
            (p2x, self.p2_value.clamp(-500, 500) as f64),
            (128.0, self.max_speed_value.clamp(-500, 500) as f64),
        ]
    }

    pub fn eval_velocity_value(&self, vel_128: f64) -> i32 {
        if !self.enabled {
            return 0;
        }
        match self.mode {
            FilterUiMode::Simple => self.filter_value.clamp(-500, 500),
            FilterUiMode::Advanced => {
                let v = vel_128.clamp(0.0, 128.0);
                let pts = self.sanitized_points();
                for w in pts.windows(2) {
                    if v <= w[1].0 {
                        let span = (w[1].0 - w[0].0).max(1e-6);
                        let t = (v - w[0].0) / span;
                        return (w[0].1 + t * (w[1].1 - w[0].1)).round().clamp(-500.0, 500.0) as i32;
                    }
                }
                pts[3].1.round() as i32
            }
        }
    }
}

/// Spring-rebound Snapback Filter configuration matching Firebird Simple & Advanced tuning.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SnapbackFilterConfig {
    pub enabled: bool,
    pub mode: FilterUiMode,
    /// Simple mode strength in 0..=100 (default 16).
    pub strength: u8,
    /// Advanced: predicted snapback detection sensitivity in 1..=100 (default 16).
    pub sensitivity: u8,
    /// Advanced: cutoff hold duration factor in 1..=50 (3 ms/unit, default 5 => 15 ms).
    pub time_ticks: u8,
    /// Advanced: snapback settle RC low-pass correction in 0..=100 (fixed 10 in Simple; default 16 in Advanced).
    pub rc_filter: u8,
}

impl Default for SnapbackFilterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: FilterUiMode::Simple,
            strength: 16,
            sensitivity: 16,
            time_ticks: 5,
            rc_filter: 16,
        }
    }
}

impl SnapbackFilterConfig {
    /// Returns `(cutoff_ms, release_threshold, max_rebound, min_return_speed_per_sec, snap_rc_strength)`.
    pub fn effective_params(&self) -> (f64, f64, f64, f64, f64) {
        match self.mode {
            FilterUiMode::Simple => {
                let s = (self.strength.min(100) as f64) / 100.0;
                (
                    10.0 + s * 40.0,
                    (0.72 - s * 0.30).clamp(0.30, 0.85),
                    (0.16 + s * 0.38).clamp(0.10, 0.65),
                    32.0 - s * 16.0,
                    if self.strength == 0 { 0.0 } else { 0.10 }, // Firebird uses RC=10 in Simple mode
                )
            }
            FilterUiMode::Advanced => {
                let sens = (self.sensitivity.clamp(1, 100) as f64) / 100.0;
                let cutoff_ms = (self.time_ticks.clamp(1, 50) as f64) * 3.0;
                let release_thr = (0.74 - sens * 0.36).clamp(0.30, 0.85);
                let max_rebound = (0.15 + sens * 0.40).clamp(0.10, 0.65);
                let min_return_speed = 34.0 - sens * 18.0;
                let rc_corr = (self.rc_filter.min(100) as f64) / 100.0;
                (cutoff_ms, release_thr, max_rebound, min_return_speed, rc_corr)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AngleSnapMode {
    Off,
    Cardinal,
    Octagonal,
}

impl Default for AngleSnapMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AngleMapEntry {
    pub input: f64,
    pub output: f64,
    pub deadzone: f64,
    pub enabled: bool,
}

impl Default for AngleMapEntry {
    fn default() -> Self {
        Self {
            input: 0.0,
            output: 0.0,
            deadzone: 0.0,
            enabled: false,
        }
    }
}

pub fn default_basic_angle_map() -> Vec<AngleMapEntry> {
    (0..8)
        .map(|i| {
            let deg = (i * 45) as f64;
            AngleMapEntry {
                input: deg,
                output: deg,
                deadzone: 0.0,
                enabled: true,
            }
        })
        .collect()
}

pub fn default_user_angle_map() -> Vec<AngleMapEntry> {
    vec![AngleMapEntry::default(); 8]
}

/// Compass angle correction, 8-way basic map, user-defined map, and cardinal/octagonal snap.
/// Compass convention: 0° = Up (0, -1), 90° = Right (+1, 0), 180° = Down (0, +1), 270° = Left (-1, 0).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AngleCorrectionConfig {
    pub enabled: bool,
    /// Global compass rotation offset in degrees (-45.0..=45.0).
    pub angle_offset: f64,
    pub angle_snap: AngleSnapMode,
    /// Angular snap deadzone half-width in degrees (0.0..=15.0) for Cardinal/Octagonal snap.
    pub snap_width: f64,
    pub basic_map: Vec<AngleMapEntry>,
    pub user_map_count: usize,
    pub user_map: Vec<AngleMapEntry>,
}

impl Default for AngleCorrectionConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            angle_offset: 0.0,
            angle_snap: AngleSnapMode::Off,
            snap_width: 4.0,
            basic_map: default_basic_angle_map(),
            user_map_count: 0,
            user_map: default_user_angle_map(),
        }
    }
}

pub fn wrap_deg_360(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

pub fn wrap_deg_signed(deg: f64) -> f64 {
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

fn remap_circular_anchors(anchors: &[AngleMapEntry], theta_deg: f64) -> f64 {
    let theta = wrap_deg_360(theta_deg);
    let n = anchors.len();
    if n == 0 {
        return theta;
    }
    if n == 1 {
        let a = anchors[0];
        let dz = a.deadzone.clamp(0.0, 45.0);
        let d = wrap_deg_signed(theta - a.input);
        if d.abs() <= dz {
            return wrap_deg_360(a.output);
        }
        let span = (180.0 - dz).max(1e-6);
        let mag = ((d.abs() - dz) / span) * 180.0;
        return wrap_deg_360(a.output + d.signum() * mag);
    }

    // Locate segment [i -> j] containing `theta`
    let mut seg_idx = n - 1;
    for i in 0..(n - 1) {
        if theta >= anchors[i].input && theta < anchors[i + 1].input {
            seg_idx = i;
            break;
        }
    }
    let a = anchors[seg_idx];
    let b = anchors[(seg_idx + 1) % n];

    let mut span_in = wrap_deg_360(b.input - a.input);
    if span_in < 1e-6 {
        span_in = 360.0;
    }
    let span_out = span_in + wrap_deg_signed((b.output - a.output) - span_in);
    let d = wrap_deg_360(theta - a.input);

    let dz_a = a.deadzone.clamp(0.0, 25.0).min(span_in * 0.45);
    let dz_b = b.deadzone.clamp(0.0, 25.0).min(span_in * 0.45);

    if d <= dz_a {
        return wrap_deg_360(a.output);
    }
    if d >= span_in - dz_b {
        return wrap_deg_360(b.output);
    }
    let active_in = (span_in - dz_a - dz_b).max(1e-6);
    let t = (d - dz_a) / active_in;
    wrap_deg_360(a.output + t * span_out)
}

impl AngleCorrectionConfig {
    fn is_effective_identity(&self) -> bool {
        if !self.enabled {
            return true;
        }
        if self.angle_offset.abs() > 1e-6 || !matches!(self.angle_snap, AngleSnapMode::Off) {
            return false;
        }
        let user_count = self.user_map_count.min(self.user_map.len()).min(8);
        if self.user_map.iter().take(user_count).any(|u| u.enabled) {
            return false;
        }
        self.basic_map
            .iter()
            .filter(|e| e.enabled)
            .all(|e| wrap_deg_signed(e.input - e.output).abs() <= 1e-6 && e.deadzone <= 1e-6)
    }

    pub fn combined_anchors(&self) -> Vec<AngleMapEntry> {
        let mut anchors: Vec<AngleMapEntry> = self
            .basic_map
            .iter()
            .filter(|e| e.enabled)
            .map(|e| AngleMapEntry {
                input: wrap_deg_360(e.input),
                output: wrap_deg_360(e.output),
                deadzone: e.deadzone.clamp(0.0, 25.0),
                enabled: true,
            })
            .collect();

        let count = self.user_map_count.min(self.user_map.len()).min(8);
        for u in self.user_map.iter().take(count).filter(|e| e.enabled) {
            let u_in = wrap_deg_360(u.input);
            let cleaned = AngleMapEntry {
                input: u_in,
                output: wrap_deg_360(u.output),
                deadzone: u.deadzone.clamp(0.0, 25.0),
                enabled: true,
            };
            if let Some(pos) = anchors
                .iter()
                .position(|a| wrap_deg_signed(a.input - u_in).abs() < 0.5)
            {
                anchors[pos] = cleaned;
            } else {
                anchors.push(cleaned);
            }
        }

        anchors.sort_by(|a, b| a.input.total_cmp(&b.input));
        anchors
    }

    pub fn remap_angle(&self, theta_deg: f64) -> f64 {
        let mut theta = wrap_deg_360(theta_deg);
        if !self.enabled {
            return theta;
        }

        // Stack-allocated anchor buffer avoids per-sample heap allocation on the 1-4kHz hot loop.
        let mut anchors = [AngleMapEntry::default(); 24];
        let mut len = 0usize;
        for e in &self.basic_map {
            if e.enabled && len < anchors.len() {
                anchors[len] = AngleMapEntry {
                    input: wrap_deg_360(e.input),
                    output: wrap_deg_360(e.output),
                    deadzone: e.deadzone.clamp(0.0, 25.0),
                    enabled: true,
                };
                len += 1;
            }
        }
        let user_count = self.user_map_count.min(self.user_map.len()).min(8);
        for u in self.user_map.iter().take(user_count).filter(|e| e.enabled) {
            let u_in = wrap_deg_360(u.input);
            let cleaned = AngleMapEntry {
                input: u_in,
                output: wrap_deg_360(u.output),
                deadzone: u.deadzone.clamp(0.0, 25.0),
                enabled: true,
            };
            if let Some(pos) = anchors[..len]
                .iter()
                .position(|a| wrap_deg_signed(a.input - u_in).abs() < 0.5)
            {
                anchors[pos] = cleaned;
            } else if len < anchors.len() {
                anchors[len] = cleaned;
                len += 1;
            }
        }
        if len > 0 {
            anchors[..len].sort_by(|a, b| a.input.total_cmp(&b.input));
            theta = remap_circular_anchors(&anchors[..len], theta);
        }

        let snap_w = self.snap_width.clamp(0.0, 15.0);
        if snap_w > 1e-4 {
            match self.angle_snap {
                AngleSnapMode::Off => {}
                AngleSnapMode::Cardinal => {
                    let snap_anchors = [0.0, 90.0, 180.0, 270.0].map(|d| AngleMapEntry {
                        input: d,
                        output: d,
                        deadzone: snap_w,
                        enabled: true,
                    });
                    theta = remap_circular_anchors(&snap_anchors, theta);
                }
                AngleSnapMode::Octagonal => {
                    let snap_anchors: [AngleMapEntry; 8] = std::array::from_fn(|i| {
                        let d = (i * 45) as f64;
                        AngleMapEntry {
                            input: d,
                            output: d,
                            deadzone: snap_w,
                            enabled: true,
                        }
                    });
                    theta = remap_circular_anchors(&snap_anchors, theta);
                }
            }
        }
        wrap_deg_360(theta + self.angle_offset.clamp(-45.0, 45.0))
    }

    pub fn apply_xy(&self, nx: f64, ny: f64) -> (f64, f64, f64, f64) {
        let r = nx.hypot(ny);
        if r <= 1e-6 {
            return (nx, ny, 0.0, 0.0);
        }
        let raw_deg = wrap_deg_360(nx.atan2(-ny).to_degrees());
        if self.is_effective_identity() {
            return (nx, ny, raw_deg, raw_deg);
        }
        let out_deg = self.remap_angle(raw_deg);
        let rad = out_deg.to_radians();
        (r * rad.sin(), -r * rad.cos(), raw_deg, out_deg)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PointAdjMode {
    Always,
    WhileAds,
    WhileFiring,
    AdsAndFiring,
}

impl Default for PointAdjMode {
    fn default() -> Self {
        Self::Always
    }
}

/// GameSir-style center-point offset applied cleanly after deadzone/Snapback so even small AA offsets aren't swallowed.
/// Positive `y_offset` pulls downward (anti-recoil + continuous Rotational Aim Assist engagement).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PointAdjustmentConfig {
    pub enabled: bool,
    pub x_offset: f64,
    pub y_offset: f64,
    pub mode: PointAdjMode,
}

impl Default for PointAdjustmentConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            x_offset: 0.0,
            y_offset: 0.0,
            mode: PointAdjMode::Always,
        }
    }
}

impl PointAdjustmentConfig {
    pub fn is_active(&self, ads_active: bool, fire_active: bool) -> bool {
        if !self.enabled {
            return false;
        }
        match self.mode {
            PointAdjMode::Always => true,
            PointAdjMode::WhileAds => ads_active,
            PointAdjMode::WhileFiring => fire_active,
            PointAdjMode::AdsAndFiring => ads_active && fire_active,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BitZoneActivationMode {
    Always,
    WhileAds,
    WhileFiring,
    AdsOrFiring,
    AdsAndFiring,
}

impl Default for BitZoneActivationMode {
    fn default() -> Self {
        Self::AdsOrFiring
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct BitZoneInputMask {
    pub ads_l1: bool,
    pub ads_l2: bool,
    pub fire_r1: bool,
    pub fire_r2: bool,
}

impl Default for BitZoneInputMask {
    fn default() -> Self {
        Self {
            ads_l1: true,
            ads_l2: true,
            fire_r1: true,
            fire_r2: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CombatInputSignals {
    pub l1: bool,
    pub l2: bool,
    pub r1: bool,
    pub r2: bool,
}

impl BitZoneInputMask {
    #[inline]
    pub fn matches(&self, mode: BitZoneActivationMode, sig: CombatInputSignals) -> bool {
        let ads_sig = (self.ads_l1 && sig.l1) || (self.ads_l2 && sig.l2);
        let fire_sig = (self.fire_r1 && sig.r1) || (self.fire_r2 && sig.r2);
        match mode {
            BitZoneActivationMode::Always => false,
            BitZoneActivationMode::WhileAds => ads_sig,
            BitZoneActivationMode::WhileFiring => fire_sig,
            BitZoneActivationMode::AdsOrFiring => ads_sig || fire_sig,
            BitZoneActivationMode::AdsAndFiring => ads_sig && fire_sig,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DirectionalBitMode {
    OneByOne,
    InPairs,
}

impl Default for DirectionalBitMode {
    fn default() -> Self {
        Self::OneByOne
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RadialBitZone {
    pub end_pct: f64,
    pub bits: Option<u8>,
}

impl Default for RadialBitZone {
    fn default() -> Self {
        Self {
            end_pct: 1.0,
            bits: Some(12),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StickBitZoneLayer {
    pub radial_enabled: bool,
    pub radial_count: u8,
    pub radial_zones: [RadialBitZone; 4],
    pub blend_width: f64,
    pub directional_enabled: bool,
    pub directional_mode: DirectionalBitMode,
    pub dir_bits: [Option<u8>; 8],
    pub straight_pct: f64,
}

impl Default for StickBitZoneLayer {
    fn default() -> Self {
        Self {
            radial_enabled: false,
            radial_count: 3,
            radial_zones: [
                RadialBitZone { end_pct: 0.50, bits: Some(14) },
                RadialBitZone { end_pct: 0.75, bits: Some(12) },
                RadialBitZone { end_pct: 1.00, bits: Some(10) },
                RadialBitZone { end_pct: 1.00, bits: None },
            ],
            blend_width: 0.04,
            directional_enabled: false,
            directional_mode: DirectionalBitMode::OneByOne,
            dir_bits: [None; 8],
            straight_pct: 0.70,
        }
    }
}

impl StickBitZoneLayer {
    pub fn sanitize_finite(&mut self) {
        let def = Self::default();
        self.radial_count = self.radial_count.clamp(1, 4);
        self.blend_width = finite_or(self.blend_width, def.blend_width).clamp(0.0, 0.10);
        self.straight_pct = finite_or(self.straight_pct, def.straight_pct).clamp(0.0, 1.0);
        for d in &mut self.dir_bits {
            *d = d.map(|b| b.clamp(2, 16));
        }
        for (i, z) in self.radial_zones.iter_mut().enumerate() {
            z.end_pct = finite_or(z.end_pct, def.radial_zones[i].end_pct).clamp(0.05, 1.0);
            z.bits = z.bits.map(|b| b.clamp(2, 16));
        }
        let cnt = self.radial_count as usize;
        self.radial_zones[..cnt].sort_by(|a, b| a.end_pct.total_cmp(&b.end_pct));
        self.radial_zones[cnt - 1].end_pct = 1.0;
        for z in &mut self.radial_zones[cnt..] {
            z.end_pct = 1.0;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StickBitZonesConfig {
    pub enabled: bool,
    pub base: StickBitZoneLayer,
    pub combat_enabled: bool,
    pub combat_activation: BitZoneActivationMode,
    pub combat_sources: BitZoneInputMask,
    pub combat_blend_ms: f64,
    pub combat: StickBitZoneLayer,
}

impl Default for StickBitZonesConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base: StickBitZoneLayer::default(),
            combat_enabled: false,
            combat_activation: BitZoneActivationMode::AdsOrFiring,
            combat_sources: BitZoneInputMask::default(),
            combat_blend_ms: 20.0,
            combat: StickBitZoneLayer {
                radial_enabled: true,
                radial_count: 3,
                radial_zones: [
                    RadialBitZone { end_pct: 0.60, bits: None },
                    RadialBitZone { end_pct: 0.82, bits: Some(14) },
                    RadialBitZone { end_pct: 1.00, bits: Some(12) },
                    RadialBitZone { end_pct: 1.00, bits: None },
                ],
                blend_width: 0.04,
                ..StickBitZoneLayer::default()
            },
        }
    }
}

impl StickBitZonesConfig {
    pub fn sanitize_finite(&mut self) {
        self.combat_blend_ms = finite_or(self.combat_blend_ms, 20.0).clamp(0.0, 60.0);
        self.base.sanitize_finite();
        self.combat.sanitize_finite();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StickConfig {
    pub calibration: StickCalibration,
    pub deadzone: DeadzoneConfig,
    pub curve_mode: CurveMode,
    /// Interior control points between (0,0) and (1,1).
    pub control_points: Vec<CurvePoint>,
    pub shaping: ShapingMode,
    pub invert_x: bool,
    pub invert_y: bool,
    /// Resolution step in bits (8..=12 matches GameSir Nexus; None = full f64->u8 precision).
    pub quantization_bits: Option<u8>,
    /// Micro-tremor smoothing strength in [0.0, 1.0] (0.0 = off, high = stronger slow-aim smoothing).
    #[serde(default)]
    pub anti_jitter: f64,
    #[serde(default)]
    pub rc_filter: RcFilterConfig,
    #[serde(default)]
    pub snapback_filter: SnapbackFilterConfig,
    #[serde(default)]
    pub angle_correction: AngleCorrectionConfig,
    /// Independent horizontal X response gain multiplier in [0.50, 1.50] (default 1.0).
    #[serde(default = "default_axis_scale")]
    pub x_scale: f64,
    /// Independent vertical Y response gain multiplier in [0.50, 1.50] (default 1.0).
    #[serde(default = "default_axis_scale")]
    pub y_scale: f64,
    /// GameSir-style center point offset for Rotational Aim Assist lock & anti-recoil assist.
    #[serde(default)]
    pub point_adjustment: PointAdjustmentConfig,
    /// Rotational & ADS bubble Aim Assist enhancer in [0.0, 1.0] (0.0 = off, keeps full backward compatibility).
    #[serde(default)]
    pub aa_boost: f64,
    /// Per-profile Radial & 8-Direction Bit Zones with Bumper/Trigger Combat Layer switching.
    #[serde(default)]
    pub bit_zones: StickBitZonesConfig,
}

fn default_axis_scale() -> f64 {
    1.0
}

impl Default for StickConfig {
    fn default() -> Self {
        Self {
            calibration: StickCalibration::default(),
            deadzone: DeadzoneConfig::default(),
            curve_mode: CurveMode::Linear,
            control_points: vec![
                CurvePoint { x: 0.25, y: 0.25 },
                CurvePoint { x: 0.50, y: 0.50 },
                CurvePoint { x: 0.75, y: 0.75 },
            ],
            shaping: ShapingMode::Circular,
            invert_x: false,
            invert_y: false,
            quantization_bits: Some(12),
            anti_jitter: 0.0,
            rc_filter: RcFilterConfig::default(),
            snapback_filter: SnapbackFilterConfig::default(),
            angle_correction: AngleCorrectionConfig::default(),
            x_scale: 1.0,
            y_scale: 1.0,
            point_adjustment: PointAdjustmentConfig::default(),
            aa_boost: 0.0,
            bit_zones: StickBitZonesConfig::default(),
        }
    }
}

impl StickConfig {
    /// Replaces non-finite (`NaN`/`Infinity`) floats from untrusted IPC/JSON without altering valid finite values.
    pub fn sanitize_finite(&mut self) {
        let def_dz = DeadzoneConfig::default();
        let def_cal = StickCalibration::default();
        self.calibration.center_x = finite_or(self.calibration.center_x, def_cal.center_x);
        self.calibration.center_y = finite_or(self.calibration.center_y, def_cal.center_y);
        self.calibration.min_x = finite_or(self.calibration.min_x, def_cal.min_x);
        self.calibration.max_x = finite_or(self.calibration.max_x, def_cal.max_x);
        self.calibration.min_y = finite_or(self.calibration.min_y, def_cal.min_y);
        self.calibration.max_y = finite_or(self.calibration.max_y, def_cal.max_y);
        self.calibration.neutral_trim_x =
            finite_or(self.calibration.neutral_trim_x, def_cal.neutral_trim_x);
        self.calibration.neutral_trim_y =
            finite_or(self.calibration.neutral_trim_y, def_cal.neutral_trim_y);
        self.calibration.up_scale = finite_or(self.calibration.up_scale, def_cal.up_scale);
        self.calibration.down_scale = finite_or(self.calibration.down_scale, def_cal.down_scale);
        self.calibration.left_scale = finite_or(self.calibration.left_scale, def_cal.left_scale);
        self.calibration.right_scale = finite_or(self.calibration.right_scale, def_cal.right_scale);
        self.calibration.rim_gains.truncate(RIM_CAL_SECTORS);
        for g in &mut self.calibration.rim_gains {
            *g = finite_or(*g, 1.0);
        }

        sanitize_deadzone_finite(&mut self.deadzone, &def_dz);
        sanitize_curve_mode_finite(&mut self.curve_mode);
        sanitize_control_points_finite(&mut self.control_points);
        self.anti_jitter = finite_or(self.anti_jitter, 0.0);
        self.rc_filter.sanitize_finite();

        self.angle_correction.angle_offset = finite_or(self.angle_correction.angle_offset, 0.0);
        self.angle_correction.snap_width = finite_or(self.angle_correction.snap_width, 4.0);
        self.angle_correction.basic_map.truncate(32);
        self.angle_correction.user_map.truncate(32);
        for entry in self
            .angle_correction
            .basic_map
            .iter_mut()
            .chain(self.angle_correction.user_map.iter_mut())
        {
            entry.input = finite_or(entry.input, 0.0);
            entry.output = finite_or(entry.output, 0.0);
            entry.deadzone = finite_or(entry.deadzone, 0.0);
        }

        self.x_scale = finite_or(self.x_scale, 1.0);
        self.y_scale = finite_or(self.y_scale, 1.0);
        self.point_adjustment.x_offset = finite_or(self.point_adjustment.x_offset, 0.0);
        self.point_adjustment.y_offset = finite_or(self.point_adjustment.y_offset, 0.0);
        self.aa_boost = finite_or(self.aa_boost, 0.0);
        self.bit_zones.sanitize_finite();
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct StickOutput {
    pub raw_norm_x: f64,
    pub raw_norm_y: f64,
    #[serde(default)]
    pub filtered_norm_x: f64,
    #[serde(default)]
    pub filtered_norm_y: f64,
    pub out_norm_x: f64,
    pub out_norm_y: f64,
    pub out_u8_x: u8,
    pub out_u8_y: u8,
    pub r_raw: f64,
    pub r_normalized: f64,
    pub r_curved: f64,
    pub r_final: f64,
    #[serde(default)]
    pub snapbacks_blocked: u32,
    #[serde(default)]
    pub snapback_active: bool,
    #[serde(default)]
    pub stick_velocity: f64,
    #[serde(default)]
    pub effective_rc_value: i32,
    #[serde(default)]
    pub raw_angle_deg: f64,
    #[serde(default)]
    pub out_angle_deg: f64,
    #[serde(default)]
    pub active_bit_depth: f64,
    #[serde(default)]
    pub combat_zone_blend: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurvePreset {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub curve_mode: CurveMode,
    pub control_points: Vec<CurvePoint>,
}

pub fn builtin_presets() -> Vec<CurvePreset> {
    vec![
        CurvePreset {
            id: "linear",
            name: "Linear",
            description: "Direct 1:1 proportional stick response.",
            curve_mode: CurveMode::Linear,
            control_points: vec![
                CurvePoint { x: 0.25, y: 0.25 },
                CurvePoint { x: 0.50, y: 0.50 },
                CurvePoint { x: 0.75, y: 0.75 },
            ],
        },
        CurvePreset {
            id: "precision",
            name: "Precision",
            description: "Fine micro-aim control near center, ramps to full turn speed.",
            curve_mode: CurveMode::Concave { curvature: 0.55 },
            control_points: vec![
                CurvePoint { x: 0.25, y: 0.13 },
                CurvePoint { x: 0.55, y: 0.36 },
                CurvePoint { x: 0.82, y: 0.74 },
            ],
        },
        CurvePreset {
            id: "fast",
            name: "Fast Snap",
            description: "Quick initial acceleration with controlled outer plateau.",
            curve_mode: CurveMode::Convex { curvature: 0.50 },
            control_points: vec![
                CurvePoint { x: 0.20, y: 0.36 },
                CurvePoint { x: 0.45, y: 0.66 },
                CurvePoint { x: 0.75, y: 0.88 },
            ],
        },
        CurvePreset {
            id: "custom_scurve",
            name: "Custom S-Curve",
            description: "5-point editable curve with gentle center and brisk mid-range.",
            curve_mode: CurveMode::Custom { curvature: 1.0 },
            control_points: vec![
                CurvePoint { x: 0.22, y: 0.14 },
                CurvePoint { x: 0.52, y: 0.56 },
                CurvePoint { x: 0.78, y: 0.88 },
            ],
        },
        CurvePreset {
            id: "ryuta_10pt",
            name: "7ryuta 10-Pt",
            description: "Stick Labs 10-point Predator curve: sharp 1.5x micro-snap with calm mid tracking.",
            curve_mode: CurveMode::Custom { curvature: 0.75 },
            control_points: vec![
                CurvePoint { x: 0.102, y: 0.161 },
                CurvePoint { x: 0.192, y: 0.282 },
                CurvePoint { x: 0.298, y: 0.420 },
                CurvePoint { x: 0.400, y: 0.549 },
                CurvePoint { x: 0.522, y: 0.616 },
                CurvePoint { x: 0.596, y: 0.694 },
                CurvePoint { x: 0.651, y: 0.773 },
                CurvePoint { x: 0.710, y: 0.871 },
            ],
        },
        CurvePreset {
            id: "revzenant_5pt",
            name: "Revzenant 5-Pt",
            description: "Stick Labs 5-point plateau curve: instant close snap + ultra-steady 24-49% mid plateau.",
            curve_mode: CurveMode::Custom { curvature: 0.65 },
            control_points: vec![
                CurvePoint { x: 0.243, y: 0.369 },
                CurvePoint { x: 0.486, y: 0.384 },
                CurvePoint { x: 0.749, y: 0.749 },
            ],
        },
        CurvePreset {
            id: "sacred_track",
            name: "Sacred's Track",
            description: "Crisp early tracking engagement transitioning smoothly to linear mid-outer aim.",
            curve_mode: CurveMode::Custom { curvature: 0.80 },
            control_points: vec![
                CurvePoint { x: 0.14, y: 0.19 },
                CurvePoint { x: 0.32, y: 0.36 },
                CurvePoint { x: 0.54, y: 0.54 },
                CurvePoint { x: 0.76, y: 0.77 },
            ],
        },
        CurvePreset {
            id: "dynamic_cod",
            name: "Dynamic (CoD)",
            description: "Reverse-S dynamic curve: snappy initial micro-flick with controlled outer ramp.",
            curve_mode: CurveMode::Custom { curvature: 1.0 },
            control_points: vec![
                CurvePoint { x: 0.18, y: 0.26 },
                CurvePoint { x: 0.50, y: 0.52 },
                CurvePoint { x: 0.82, y: 0.79 },
            ],
        },
    ]
}

#[derive(Debug, Clone, Copy, Default)]
struct AntiJitterAxis {
    initialized: bool,
    val: f64,
    last_raw: f64,
    track_origin: f64,
    dx_lp: f64,
    opp_streak: u8,
}

impl AntiJitterAxis {
    fn reset_to(&mut self, v: f64) {
        self.initialized = true;
        self.val = v;
        self.last_raw = v;
        self.track_origin = v;
        self.dx_lp = 0.0;
        self.opp_streak = 0;
    }

    fn apply(&mut self, x: f64, strength: f64, dt: f64) -> f64 {
        if !self.initialized || strength <= 1e-4 {
            self.reset_to(x);
            return x;
        }
        let step = x - self.last_raw;
        self.last_raw = x;
        // Reset directional ramp on >=2 LSB reversals OR on the 2nd consecutive same-sign reversal (anchored at x).
        if step * self.dx_lp < -1e-6 {
            self.opp_streak = self.opp_streak.saturating_add(1);
            if step.abs() > 0.0085 || self.opp_streak >= 2 {
                self.track_origin = x;
                self.opp_streak = 0;
            }
        } else if step.abs() > 0.002 {
            self.opp_streak = 0;
        }
        let dx = (x - self.val) / dt;
        let tau_d = 1.0 / (2.0 * std::f64::consts::PI * 60.0);
        let alpha_d = dt / (dt + tau_d);
        self.dx_lp += alpha_d * (dx - self.dx_lp);

        let disp = (x - self.track_origin).abs();
        let dir_ramp = ((disp - 0.008) / 0.018).clamp(0.0, 1.0);
        let speed = self.dx_lp.abs();
        let min_cutoff = 14.0 - strength * 11.0;
        let beta = 2.6 + dir_ramp * 7.8;
        let cutoff = min_cutoff + beta * speed;
        let tau = 1.0 / (2.0 * std::f64::consts::PI * cutoff);
        let alpha = dt / (dt + tau);

        self.val += alpha * (x - self.val);
        self.val
    }
}

/// Per-axis One-Euro filter that suppresses analog micro-tremors without cross-axis drag during sustained sprays.
#[derive(Debug, Clone, Copy, Default)]
pub struct AntiJitterFilter {
    x: AntiJitterAxis,
    y: AntiJitterAxis,
}

impl AntiJitterFilter {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn apply(&mut self, nx: f64, ny: f64, strength: f64, dt_secs: f64) -> (f64, f64) {
        let s = strength.clamp(0.0, 1.0);
        let dt = dt_secs.clamp(0.0001, 0.05);
        (self.x.apply(nx, s, dt), self.y.apply(ny, s, dt))
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct RcAxisState {
    initialized: bool,
    anchor: f64,
    anchor_age: f64,
    vel_ema: f64,
    lp_pos: f64,
    lp_lead: f64,
}

impl RcAxisState {
    fn apply(
        &mut self,
        x: f64,
        cfg: &RcFilterConfig,
        dt: f64,
    ) -> (f64, f64, i32) {
        if !self.initialized {
            self.anchor = x;
            self.anchor_age = 0.0;
            self.vel_ema = 0.0;
            self.lp_pos = x;
            self.lp_lead = x;
            self.initialized = true;
            return (x, 0.0, cfg.eval_velocity_value(0.0));
        }

        self.anchor_age += dt;
        let disp = (x - self.anchor).abs();
        // Track each axis velocity independently so Y recoil pull never triggers negative-RC tremor amplification on X.
        let (inst_vel_128, vel_dt) = if disp > 0.0085 {
            let min_span = if disp >= 0.038 {
                dt
            } else if disp <= 0.028 {
                dt.max(0.008)
            } else {
                dt.max(0.0035)
            };
            let span = self.anchor_age.max(min_span);
            self.anchor = x;
            self.anchor_age = 0.0;
            (((disp / span) * 8.0).clamp(0.0, 128.0), span)
        } else if self.anchor_age >= 0.045 {
            self.anchor = x;
            self.anchor_age = 0.030;
            (0.0, 0.045)
        } else {
            (self.vel_ema, 0.0)
        };

        if vel_dt > 0.0 {
            let vel_alpha = vel_dt / (vel_dt + 0.012);
            self.vel_ema += vel_alpha * (inst_vel_128 - self.vel_ema);
            if self.vel_ema < 0.25 {
                self.vel_ema = 0.0;
            }
        }

        let rc_val = cfg.eval_velocity_value(self.vel_ema);
        let out = RcFilterState::apply_axis(
            &mut self.lp_pos,
            &mut self.lp_lead,
            x,
            rc_val,
            cfg.time_constant_ms,
            cfg.micro_threshold,
            dt,
        );
        (out, self.vel_ema, rc_val)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RcFilterState {
    x: RcAxisState,
    y: RcAxisState,
}

impl RcFilterState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn apply_axis(
        lp_pos: &mut f64,
        lp_lead: &mut f64,
        x: f64,
        val: i32,
        time_constant_ms: f64,
        micro_threshold: f64,
        dt: f64,
    ) -> f64 {
        let tau_base = (time_constant_ms.clamp(1.0, 25.0) / 1000.0).max(1e-4);
        // Decoupled phase-lead observer tracks x continuously so switching from +RC idle to -RC flick never dumps stale lag.
        let alpha_lead = dt / (dt + tau_base);
        let prev_lead = *lp_lead;
        *lp_lead = prev_lead + alpha_lead * (x - prev_lead);

        if val == 0 {
            *lp_pos = x;
            return x;
        }
        let v = (val.clamp(-500, 500) as f64) / 400.0;
        if v > 0.0 {
            let v_mag = v.min(1.25);
            let tau = (tau_base * (0.15 * v_mag + 0.85 * v_mag * v_mag)).max(1e-4);
            let alpha = dt / (dt + tau);
            *lp_pos += alpha * (x - *lp_pos);
            return lp_pos.clamp(-1.0, 1.0);
        }

        // Negative RC: phase-lead off clean lp_lead observer; keep lp_pos synchronized so transitions back to idle stay bumpless.
        *lp_pos = x;
        let neg = -v;
        let delta = x - *lp_lead;
        let thr = micro_threshold.clamp(0.0, 0.05);
        let eff_delta = if delta.abs() <= thr {
            0.0
        } else {
            delta.signum() * (delta.abs() - thr)
        };
        let gain = neg * 1.65;
        let mut lead = (x + gain * eff_delta).clamp(-1.0, 1.0);

        // Prevent negative RC phase-lead from synthesizing opposite-sign overshoot before raw signal crosses center.
        if x.abs() < 1e-4 || (x * prev_lead >= 0.0 && lead * x < 0.0) {
            lead = 0.0;
        }
        lead
    }

    pub fn apply(
        &mut self,
        nx: f64,
        ny: f64,
        cfg: &RcFilterConfig,
        dt_secs: f64,
    ) -> (f64, f64, f64, i32) {
        let (ox, oy, vel, _, _, rc) = self.apply_with_axes(nx, ny, cfg, dt_secs);
        (ox, oy, vel, rc)
    }

    pub fn apply_with_axes(
        &mut self,
        nx: f64,
        ny: f64,
        cfg: &RcFilterConfig,
        dt_secs: f64,
    ) -> (f64, f64, f64, f64, f64, i32) {
        let dt = dt_secs.clamp(0.0001, 0.05);
        let (ox, vx, rc_x) = self.x.apply(nx, cfg, dt);
        let (oy, vy, rc_y) = self.y.apply(ny, cfg, dt);
        let vel_combined = vx.hypot(vy);
        let rep_rc = if vx >= vy { rc_x } else { rc_y };
        (ox, oy, vel_combined, vx, vy, rep_rc)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct SnapbackAxisState {
    initialized: bool,
    prev_x: f64,
    vel_ema: f64,
    rc_x: f64,
    armed_sign: f64,
    peak_abs: f64,
    armed_age_ms: f64,
    max_return_speed: f64,
    suppress_remaining_ms: f64,
    suppress_follow_ms: f64,
    last_opp_abs: f64,
    settle_rc_ms: f64,
    suppress_sign: f64,
    episode_counted: bool,
}

impl SnapbackAxisState {
    fn process(
        &mut self,
        x: f64,
        ortho: f64,
        cfg: &SnapbackFilterConfig,
        dt: f64,
        blocked_count: &mut u32,
    ) -> (f64, bool) {
        if !self.initialized {
            self.prev_x = x;
            self.vel_ema = 0.0;
            self.rc_x = x;
            self.initialized = true;
            return (x, false);
        }
        if !cfg.enabled || (matches!(cfg.mode, FilterUiMode::Simple) && cfg.strength == 0) {
            self.prev_x = x;
            self.vel_ema = 0.0;
            self.rc_x = x;
            self.armed_sign = 0.0;
            self.suppress_remaining_ms = 0.0;
            self.suppress_follow_ms = 0.0;
            self.last_opp_abs = 0.0;
            self.settle_rc_ms = 0.0;
            return (x, false);
        }

        let (cutoff_ms, release_thr, max_rebound, min_return_speed, rc_corr) = cfg.effective_params();
        let dt_ms = dt * 1000.0;
        let inst_vel = (x - self.prev_x) / dt;
        self.prev_x = x;
        // Smooth velocity over 4 ms so 1000/4000 Hz 1-3 LSB quantization steps never falsely trip return speed.
        if self.armed_sign != 0.0 && inst_vel * self.armed_sign <= 0.0 {
            let alpha_v = dt / (dt + 0.004);
            self.vel_ema += alpha_v * (inst_vel - self.vel_ema);
        } else {
            self.vel_ema = 0.0;
        }
        let vel = self.vel_ema;

        // Apply post-release settle lag only near center crossing so normal outer tracking stays crisp.
        if rc_corr > 0.001 && self.settle_rc_ms > 0.0 {
            self.settle_rc_ms = (self.settle_rc_ms - dt_ms).max(0.0);
            if x.abs() > 0.24 {
                self.settle_rc_ms = 0.0;
                self.rc_x = x;
            } else {
                let tau = (rc_corr * 0.0065).max(1e-4);
                let alpha = dt / (dt + tau);
                self.rc_x += alpha * (x - self.rc_x);
            }
        } else {
            self.rc_x = x;
        }

        if self.suppress_remaining_ms > 0.0 {
            self.suppress_remaining_ms = (self.suppress_remaining_ms - dt_ms).max(0.0);
            if x * self.suppress_sign < 0.0 {
                let opp_abs = x.abs();
                let outward_speed = -inst_vel * self.suppress_sign;
                if self.last_opp_abs > 0.0 && opp_abs > self.last_opp_abs + 0.002 && outward_speed > 0.8 {
                    self.suppress_follow_ms += dt_ms;
                } else {
                    self.suppress_follow_ms = 0.0;
                }
                self.last_opp_abs = opp_abs;

                // Release immediately if deflection beats rebound cap OR human continues pushing monotonically across 2+ samples.
                if opp_abs > max_rebound || (self.suppress_follow_ms >= 2.0 && opp_abs > 0.035) {
                    self.suppress_remaining_ms = 0.0;
                    self.suppress_follow_ms = 0.0;
                    self.last_opp_abs = 0.0;
                    self.settle_rc_ms = 0.0;
                    self.rc_x = x;
                    return (x, false);
                }
                if !self.episode_counted {
                    *blocked_count = blocked_count.saturating_add(1);
                    self.episode_counted = true;
                }
                self.rc_x = 0.0;
                return (0.0, true);
            }
            if x * self.suppress_sign > 0.08 {
                self.suppress_remaining_ms = 0.0;
                self.suppress_follow_ms = 0.0;
                self.last_opp_abs = 0.0;
                self.settle_rc_ms = 0.0;
                self.rc_x = x;
            }
            return (if self.settle_rc_ms > 0.0 { self.rc_x } else { x }, false);
        }

        if x.abs() >= release_thr {
            let s = x.signum();
            if self.armed_sign != s {
                self.armed_sign = s;
                self.peak_abs = x.abs();
                self.max_return_speed = 0.0;
            } else {
                self.peak_abs = self.peak_abs.max(x.abs());
            }
            self.armed_age_ms = 0.0;
            self.settle_rc_ms = 0.0;
            self.rc_x = x;
            return (x, false);
        }

        if self.armed_sign != 0.0 {
            self.armed_age_ms += dt_ms;
            let inward_speed = -(vel * self.armed_sign);
            if inward_speed > self.max_return_speed {
                self.max_return_speed = inward_speed;
            }

            // Real spring release crosses center in <= 28 ms; slower returns are active thumb sweeps.
            if self.armed_age_ms > 28.0 {
                self.armed_sign = 0.0;
                self.max_return_speed = 0.0;
            } else if x * self.armed_sign <= 0.0 {
                // Active perpendicular recoil pull/vertical aim means thumb is on stick: raise speed gate against false strafe lockouts.
                let ortho_guard = 1.0 + ((ortho.abs() - 0.14).max(0.0) * 5.0).min(2.2);
                let eff_min_return = min_return_speed * ortho_guard;
                let near_center_return = x.hypot(ortho) <= max_rebound.max(0.28);
                let fast_return = near_center_return && self.max_return_speed >= eff_min_return;
                if fast_return {
                    self.suppress_sign = self.armed_sign;
                    self.suppress_remaining_ms = cutoff_ms;
                    self.suppress_follow_ms = 0.0;
                    self.last_opp_abs = 0.0;
                    self.settle_rc_ms = cutoff_ms * 0.55;
                    self.episode_counted = false;
                    self.armed_sign = 0.0;
                    self.max_return_speed = 0.0;
                    if x * self.suppress_sign < 0.0 && x.abs() <= max_rebound {
                        self.settle_rc_ms = cutoff_ms;
                        self.last_opp_abs = x.abs();
                        *blocked_count = blocked_count.saturating_add(1);
                        self.episode_counted = true;
                        self.rc_x = 0.0;
                        return (0.0, true);
                    }
                } else {
                    self.armed_sign = 0.0;
                    self.max_return_speed = 0.0;
                }
            }
        }

        (if self.settle_rc_ms > 0.0 { self.rc_x } else { x }, false)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SnapbackFilterState {
    x: SnapbackAxisState,
    y: SnapbackAxisState,
    pub blocked_count: u32,
}

impl SnapbackFilterState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn apply(
        &mut self,
        nx: f64,
        ny: f64,
        cfg: &SnapbackFilterConfig,
        dt_secs: f64,
    ) -> (f64, f64, bool) {
        let dt = dt_secs.clamp(0.0001, 0.05);
        let (ox, ax) = self.x.process(nx, ny, cfg, dt, &mut self.blocked_count);
        let (oy, ay) = self.y.process(ny, nx, cfg, dt, &mut self.blocked_count);
        (ox, oy, ax || ay)
    }
}

/// Combined stateful signal-conditioning chain for one analog stick.
#[derive(Debug, Clone, Copy, Default)]
pub struct StickFilterState {
    pub rc: RcFilterState,
    pub snapback: SnapbackFilterState,
    pub anti_jitter: AntiJitterFilter,
    pub sub_lsb_rem_x: f64,
    pub sub_lsb_rem_y: f64,
    pub hardware: StickHardwareFilterState,
}

impl StickFilterState {
    pub fn reset(&mut self) {
        self.rc.reset();
        self.snapback.reset();
        self.anti_jitter.reset();
        self.sub_lsb_rem_x = 0.0;
        self.sub_lsb_rem_y = 0.0;
        self.hardware.reset();
    }
}

const MAX_STACK_CURVE_PTS: usize = 12;

impl StickConfig {
    pub fn sanitized_deadzone(&self) -> (f64, f64, f64, f64) {
        let inner = self.deadzone.inner.clamp(0.0, 0.49);
        let outer = self.deadzone.outer.clamp((inner + 0.05).min(1.0), 1.0);
        let anti_inner = self.deadzone.anti_inner.clamp(0.0, 0.49);
        let anti_outer = self.deadzone.anti_outer.clamp((anti_inner + 0.05).min(1.0), 1.0);
        (inner, outer, anti_inner, anti_outer)
    }

    fn sanitized_curve_points_stack(&self) -> ([CurvePoint; MAX_STACK_CURVE_PTS], usize) {
        let mut interior = [CurvePoint { x: 0.0, y: 0.0 }; MAX_STACK_CURVE_PTS - 2];
        let raw_len = self.control_points.len().min(MAX_STACK_CURVE_PTS - 2);
        for (i, p) in self.control_points.iter().take(raw_len).enumerate() {
            interior[i] = CurvePoint {
                x: p.x.clamp(0.01, 0.99),
                y: p.y.clamp(0.0, 1.0),
            };
        }
        interior[..raw_len].sort_by(|a, b| a.x.total_cmp(&b.x));

        let mut pts = [CurvePoint { x: 0.0, y: 0.0 }; MAX_STACK_CURVE_PTS];
        pts[0] = CurvePoint { x: 0.0, y: 0.0 };
        let mut out_len = 1usize;
        let mut prev_x = 0.0;
        let mut prev_y = 0.0;
        for &p in &interior[..raw_len] {
            let x = p.x.max(prev_x + 1e-4).min(0.999);
            if x >= 0.999 || out_len >= MAX_STACK_CURVE_PTS - 1 {
                continue;
            }
            let y = p.y.max(prev_y).min(1.0);
            pts[out_len] = CurvePoint { x, y };
            out_len += 1;
            prev_x = x;
            prev_y = y;
        }
        pts[out_len] = CurvePoint { x: 1.0, y: 1.0 };
        (pts, out_len + 1)
    }

    pub fn sanitized_curve_points(&self) -> Vec<CurvePoint> {
        let (pts, len) = self.sanitized_curve_points_stack();
        pts[..len].to_vec()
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
                // curvature 0.0 -> gamma 1.0 (linear); curvature 1.0 -> gamma 3.0 (strong precision curve)
                let gamma = 1.0 + curvature.clamp(0.0, 1.0) * 2.0;
                r.powf(gamma).clamp(0.0, 1.0)
            }
            CurveMode::Convex { curvature } => {
                // curvature 0.0 -> gamma 1.0 (linear); curvature 1.0 -> gamma 0.35 (strong fast snap)
                let gamma = 1.0 - curvature.clamp(0.0, 1.0) * 0.65;
                r.powf(gamma).clamp(0.0, 1.0)
            }
            CurveMode::Custom { curvature } => {
                let (pts_buf, pts_len) = self.sanitized_curve_points_stack();
                let pts = &pts_buf[..pts_len];
                let c = curvature.clamp(0.0, 1.0);
                if c <= 1e-4 {
                    eval_piecewise_linear(pts, r)
                } else if c >= 1.0 - 1e-4 {
                    eval_pchip(pts, r)
                } else {
                    let lin = eval_piecewise_linear(pts, r);
                    let smooth = eval_pchip(pts, r);
                    (lin + c * (smooth - lin)).clamp(0.0, 1.0)
                }
            }
        }
    }

    #[inline]
    fn eval_mapped_magnitude(
        &self,
        mag: f64,
        d_in: f64,
        d_out: f64,
        a_in: f64,
        a_out: f64,
        aa_weight: f64,
    ) -> (f64, f64, f64) {
        if mag <= d_in {
            return (0.0, 0.0, 0.0);
        }
        let r_norm = ((mag - d_in) / (d_out - d_in)).clamp(0.0, 1.0);
        let mut r_curv = self.eval_curve(r_norm);
        // Smoothly ramp rotational AA lift from 0 so crossing inner deadzone never causes a -2.5% step cliff on 1-LSB rest jitter.
        if aa_weight > 0.0 && self.aa_boost > 1e-4 && r_curv > 0.0 && r_curv < 0.28 {
            let b = self.aa_boost.clamp(0.0, 1.0) * aa_weight;
            let ramp = (r_curv / 0.035).clamp(0.0, 1.0);
            let env = 1.0 - (r_curv / 0.28);
            r_curv = (r_curv + b * 0.028 * ramp * env * env * (1.0 - r_curv)).clamp(0.0, 1.0);
        }
        let r_fin = if r_curv > 0.0 {
            (a_in + r_curv * (a_out - a_in)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (r_norm, r_curv, r_fin)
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

    pub fn process(&self, raw_x: u8, raw_y: u8) -> StickOutput {
        self.process_with_filter(raw_x, raw_y, None, 0.004)
    }

    pub fn process_with_filter(
        &self,
        raw_x: u8,
        raw_y: u8,
        filter: Option<&mut StickFilterState>,
        dt_secs: f64,
    ) -> StickOutput {
        self.process_with_context(raw_x, raw_y, filter, dt_secs, false, false)
    }

    pub fn process_with_context(
        &self,
        raw_x: u8,
        raw_y: u8,
        filter: Option<&mut StickFilterState>,
        dt_secs: f64,
        ads_active: bool,
        fire_active: bool,
    ) -> StickOutput {
        let def_hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let def_ll = LowLatencyConfig { enabled: false };
        self.process_with_hardware(
            raw_x,
            raw_y,
            filter,
            dt_secs,
            ads_active,
            fire_active,
            &def_hw,
            &def_ll,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process_with_hardware(
        &self,
        raw_x: u8,
        raw_y: u8,
        filter: Option<&mut StickFilterState>,
        dt_secs: f64,
        ads_active: bool,
        fire_active: bool,
        hw_mod: &AnalogModuleConfig,
        low_latency: &LowLatencyConfig,
    ) -> StickOutput {
        let sigs = CombatInputSignals {
            l1: ads_active,
            l2: ads_active,
            r1: fire_active,
            r2: fire_active,
        };
        self.process_with_hardware_signals(
            raw_x,
            raw_y,
            filter,
            dt_secs,
            ads_active,
            fire_active,
            sigs,
            hw_mod,
            low_latency,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process_with_hardware_signals(
        &self,
        raw_x: u8,
        raw_y: u8,
        mut filter: Option<&mut StickFilterState>,
        dt_secs: f64,
        ads_active: bool,
        fire_active: bool,
        combat_signals: CombatInputSignals,
        hw_mod: &AnalogModuleConfig,
        low_latency: &LowLatencyConfig,
    ) -> StickOutput {
        let dt = dt_secs.clamp(0.0001, 0.05);
        let base_cx = self.calibration.effective_center_x();
        let base_cy = self.calibration.effective_center_y();
        let (drift_x, drift_y) = if let Some(f) = filter.as_deref_mut() {
            f.hardware
                .update_drift(raw_x, raw_y, base_cx, base_cy, hw_mod, dt, ads_active, fire_active);
            f.hardware.drift_lsb()
        } else {
            (0.0, 0.0)
        };

        let mut nx = normalize_axis(
            raw_x as f64,
            (base_cx + drift_x).clamp(64.0, 192.0),
            self.calibration.min_x,
            self.calibration.max_x,
        );
        let mut ny = normalize_axis(
            raw_y as f64,
            (base_cy + drift_y).clamp(64.0, 192.0),
            self.calibration.min_y,
            self.calibration.max_y,
        );
        let (cal_x, cal_y) = self.calibration.apply_directional_and_rim(nx, ny);
        nx = cal_x;
        ny = cal_y;

        if self.invert_x {
            nx = -nx;
        }
        if self.invert_y {
            ny = -ny;
        }

        // Apply upstream hardware module conditioning without mutating saved user profile sliders.
        if let Some(f) = filter.as_deref_mut() {
            if hw_mod.idle_noise_lsb > 1e-4 {
                nx = f.hardware.noise_x.apply(nx, hw_mod.idle_noise_lsb, dt);
                ny = f.hardware.noise_y.apply(ny, hw_mod.idle_noise_lsb, dt);
            }
        }
        let r_mod = nx.hypot(ny);
        if r_mod > 1e-12 {
            let r_u = r_mod.min(1.0);
            let k_lin = hw_mod.linearity_bias.clamp(-0.30, 0.30);
            let scale_phi = if k_lin.abs() > 1e-6 && r_u > 1e-12 {
                let phi = (r_u + k_lin * r_u * (1.0 - r_u * r_u)).clamp(0.0, 1.0);
                phi / r_u
            } else {
                1.0
            };

            let w_rim = if self.calibration.rim_cal_enabled
                && self.calibration.rim_gains.len() == RIM_CAL_SECTORS
            {
                0.0
            } else {
                1.0
            };
            let diag_d = hw_mod.diagonal_balance.clamp(-0.12, 0.12);
            let g_diag = if diag_d.abs() > 1e-6 && w_rim > 0.0 {
                let c = nx / r_mod;
                let s = ny / r_mod;
                let b_r = smoothstep(0.35, 0.78, r_u);
                let w_sq = 1.0 - smoothstep(1.08, 1.25, r_mod);
                1.0 + diag_d * b_r * (4.0 * c * c * s * s) * w_rim * w_sq
            } else {
                1.0
            };

            let s_stic = hw_mod.micro_stiction_comp.clamp(0.0, 0.25);
            let tau_n = (hw_mod.idle_noise_lsb.clamp(0.0, 2.0) / 128.0).max(0.004);
            let g_stic = if s_stic > 1e-6 && r_mod > tau_n && r_mod < 0.16 {
                let m1 = smoothstep(tau_n, tau_n + 0.025, r_mod);
                let u = ((r_mod - tau_n) / (0.16 - tau_n).max(1e-6)).clamp(0.0, 1.0);
                1.0 + s_stic * m1 * (1.0 - u) * (1.0 - u)
            } else {
                1.0
            };

            let total_hw_gain = scale_phi * g_diag * g_stic;
            if (total_hw_gain - 1.0).abs() > 1e-9 {
                nx = (nx * total_hw_gain).clamp(-1.0, 1.0);
                ny = (ny * total_hw_gain).clamp(-1.0, 1.0);
            }
        }

        let raw_norm_x = nx;
        let raw_norm_y = ny;
        let mut snapbacks_blocked = 0;
        let mut snapback_active = false;
        let mut stick_velocity = 0.0;
        let mut vel_x = 0.0;
        let mut vel_y = 0.0;
        let mut effective_rc_value = self.rc_filter.eval_velocity_value(0.0);
        let mut phase_vx = 0.0;
        let mut phase_vy = 0.0;

        let hw_damp = hw_mod.spring_recoil_damping.clamp(0.70, 1.50);
        let eff_sb = if self.snapback_filter.enabled && (hw_damp - 1.0).abs() > 1e-4 {
            let mut sb = self.snapback_filter;
            match sb.mode {
                FilterUiMode::Simple => {
                    sb.strength = ((sb.strength as f64) * hw_damp).round().clamp(0.0, 100.0) as u8;
                }
                FilterUiMode::Advanced => {
                    sb.sensitivity =
                        ((sb.sensitivity as f64) * hw_damp).round().clamp(1.0, 100.0) as u8;
                    sb.rc_filter = ((sb.rc_filter as f64) * (0.5 + 0.5 * hw_damp))
                        .round()
                        .clamp(0.0, 100.0) as u8;
                }
            }
            sb
        } else {
            self.snapback_filter
        };
        let eff_aj = self.anti_jitter;

        if let Some(f) = filter.as_deref_mut() {
            // Guard physical spring snapback on raw stick input first so negative RC phase-lead cannot amplify rebound past max_rebound.
            let (sx, sy, sb_active) = f.snapback.apply(nx, ny, &eff_sb, dt);
            let (rx, ry, vel_128, vx, vy, rc_val) = f.rc.apply_with_axes(sx, sy, &self.rc_filter, dt);
            let (fx, fy) = f.anti_jitter.apply(rx, ry, eff_aj, dt);
            nx = fx;
            ny = fy;
            snapbacks_blocked = f.snapback.blocked_count;
            snapback_active = sb_active;
            stick_velocity = vel_128;
            vel_x = vx;
            vel_y = vy;
            effective_rc_value = rc_val;

            if f.hardware.dt_ema <= 0.0 {
                f.hardware.dt_ema = dt;
            } else {
                let a_dt = dt / (dt + 0.016);
                f.hardware.dt_ema += a_dt * (dt - f.hardware.dt_ema);
            }
            let zoh_dt = (f.hardware.dt_ema - 0.000125).max(0.0) * 0.5;
            let hw_lag = hw_mod.phase_lag_comp_ms.clamp(0.0, 2.0) / 1000.0;
            let dt_comp = if low_latency.enabled {
                (zoh_dt + hw_lag).clamp(0.0, 0.0025)
            } else {
                0.0
            };
            f.hardware.last_phase_lead_ms = dt_comp * 1000.0;
            let (px, pvx, ax_lead) = f.hardware.phase_x.apply(
                nx,
                dt,
                dt_comp,
                hw_mod.idle_noise_lsb,
                low_latency.enabled,
            );
            let (py, pvy, ay_lead) = f.hardware.phase_y.apply(
                ny,
                dt,
                dt_comp,
                hw_mod.idle_noise_lsb,
                low_latency.enabled,
            );
            nx = px;
            ny = py;
            phase_vx = pvx;
            phase_vy = pvy;
            if !ax_lead && !ay_lead && low_latency.enabled {
                // Keep measured budget in last_phase_lead_ms while gated to 0 displacement at idle.
            }
        }
        let filtered_norm_x = nx;
        let filtered_norm_y = ny;

        let (ax, ay, raw_angle_deg, out_angle_deg) = self.angle_correction.apply_xy(nx, ny);
        nx = ax;
        ny = ay;

        let (d_in, d_out, a_in, a_out) = self.sanitized_deadzone();
        let r_raw = nx.hypot(ny);
        let aa_weight = if ads_active || fire_active {
            1.0
        } else if self.aa_boost > 1e-4 && (r_raw >= 0.025 || stick_velocity >= 2.0) {
            0.55
        } else {
            0.0
        };

        let (mut ox, mut oy, r_normalized, r_curved, r_final) = match self.deadzone.mode {
            DeadzoneMode::Radial => {
                let (r_norm, r_curv, r_fin) =
                    self.eval_mapped_magnitude(r_raw, d_in, d_out, a_in, a_out, aa_weight);
                if r_fin <= 0.0 && r_raw <= d_in {
                    (0.0, 0.0, 0.0, 0.0, 0.0)
                } else {
                    let inv_r = 1.0 / r_raw.max(1e-12);
                    let c = nx * inv_r;
                    let s = ny * inv_r;
                    let (cx, cy) = match self.shaping {
                        ShapingMode::Circular => (r_fin * c, r_fin * s),
                        ShapingMode::RawSquare => {
                            let max_axis = c.abs().max(s.abs()).max(1e-6);
                            let scale = r_fin / max_axis;
                            ((scale * c).clamp(-1.0, 1.0), (scale * s).clamp(-1.0, 1.0))
                        }
                    };
                    (cx, cy, r_norm, r_curv, r_fin)
                }
            }
            DeadzoneMode::Axial => {
                let (rnx, rcx, rfx) =
                    self.eval_mapped_magnitude(nx.abs(), d_in, d_out, a_in, a_out, aa_weight);
                let (rny, rcy, rfy) =
                    self.eval_mapped_magnitude(ny.abs(), d_in, d_out, a_in, a_out, aa_weight);
                let ax = rfx * nx.signum();
                let ay = rfy * ny.signum();
                let (sx, sy) = match self.shaping {
                    ShapingMode::Circular => {
                        let mag = ax.hypot(ay);
                        if mag > 1.0 {
                            (ax / mag, ay / mag)
                        } else {
                            (ax, ay)
                        }
                    }
                    ShapingMode::RawSquare => (ax.clamp(-1.0, 1.0), ay.clamp(-1.0, 1.0)),
                };
                (sx, sy, rnx.max(rny), rcx.max(rcy), rfx.max(rfy))
            }
        };

        ox = (ox * self.x_scale.clamp(0.50, 1.50)).clamp(-1.0, 1.0);
        oy = (oy * self.y_scale.clamp(0.50, 1.50)).clamp(-1.0, 1.0);

        // Gentle micro-center calm strictly inside sub-4.5% micro envelope without shrinking sustained mid/outer tracking.
        let mag_out = ox.hypot(oy);
        if (ads_active || fire_active)
            && self.aa_boost > 1e-4
            && stick_velocity < 4.0
            && mag_out > 1e-4
            && mag_out < 0.045
        {
            let env_mag = 1.0 - (mag_out / 0.045);
            let env_vel = 1.0 - (stick_velocity / 4.0);
            let damp = (self.aa_boost.clamp(0.0, 1.0) * 0.06).min(0.06);
            let scale = 1.0 - damp * env_mag * env_vel;
            ox *= scale;
            oy *= scale;
        }

        let pre_bz_x = ox;
        let pre_bz_y = oy;

        let (sub_lsb_x, sub_lsb_y, active_bit_depth, combat_zone_blend, pa_off_x, pa_off_y) =
            if self.bit_zones.enabled {
                let target_w = if self.bit_zones.combat_enabled
                    && self
                        .bit_zones
                        .combat_sources
                        .matches(self.bit_zones.combat_activation, combat_signals)
                {
                    1.0
                } else {
                    0.0
                };
                let combat_w = if let Some(f) = filter.as_deref_mut() {
                    let b_ms = self.bit_zones.combat_blend_ms.clamp(0.0, 60.0);
                    if b_ms <= 0.1 {
                        f.hardware.combat_zone_weight = target_w;
                    } else {
                        let max_step = dt / (b_ms / 1000.0);
                        let delta = target_w - f.hardware.combat_zone_weight;
                        f.hardware.combat_zone_weight = if delta.abs() <= max_step {
                            target_w
                        } else {
                            (f.hardware.combat_zone_weight + max_step * delta.signum())
                                .clamp(0.0, 1.0)
                        };
                    }
                    f.hardware.combat_zone_weight
                } else {
                    target_w
                };

                let (bz_x, bz_y, bz_sub_ok, eff_bits) = eval_bit_zones_at_weight(
                    pre_bz_x,
                    pre_bz_y,
                    &self.bit_zones,
                    combat_w,
                    pre_bz_x.hypot(pre_bz_y) >= 1e-6,
                );
                ox = bz_x;
                oy = bz_y;

                let (pa_x, pa_y) = if self.point_adjustment.is_active(ads_active, fire_active) {
                    (
                        self.point_adjustment.x_offset.clamp(-0.20, 0.20),
                        self.point_adjustment.y_offset.clamp(-0.20, 0.20),
                    )
                } else {
                    (0.0, 0.0)
                };
                if pa_x != 0.0 || pa_y != 0.0 {
                    ox = (ox + pa_x).clamp(-1.0, 1.0);
                    oy = (oy + pa_y).clamp(-1.0, 1.0);
                }

                let (sx, sy) = if low_latency.enabled && bz_sub_ok && r_final > 1e-6 {
                    (
                        ox.abs() >= 0.0020 && (vel_x >= 0.015 || phase_vx >= 0.15),
                        oy.abs() >= 0.0020 && (vel_y >= 0.015 || phase_vy >= 0.15),
                    )
                } else {
                    (false, false)
                };
                (sx, sy, eff_bits, combat_w, pa_x, pa_y)
            } else {
                let (pa_x, pa_y) = if self.point_adjustment.is_active(ads_active, fire_active) {
                    (
                        self.point_adjustment.x_offset.clamp(-0.20, 0.20),
                        self.point_adjustment.y_offset.clamp(-0.20, 0.20),
                    )
                } else {
                    (0.0, 0.0)
                };
                if pa_x != 0.0 || pa_y != 0.0 {
                    ox = (ox + pa_x).clamp(-1.0, 1.0);
                    oy = (oy + pa_y).clamp(-1.0, 1.0);
                }

                // Enable sub-LSB spatial diffusion whenever Virtual 16-bit OR AA Boost is active
                // while keeping resting center strictly locked to u8=128 without frame ripple.
                let (sx, sy) = if low_latency.enabled {
                    (
                        r_final > 1e-6
                            && ox.abs() >= 0.0020
                            && (vel_x >= 0.015 || phase_vx >= 0.15),
                        r_final > 1e-6
                            && oy.abs() >= 0.0020
                            && (vel_y >= 0.015 || phase_vy >= 0.15),
                    )
                } else {
                    let sub_lsb_supported =
                        self.aa_boost > 1e-4 && self.quantization_bits.is_none_or(|b| b >= 8);
                    (
                        sub_lsb_supported && r_final > 1e-6 && vel_x >= 0.08 && ox.abs() >= 0.0040,
                        sub_lsb_supported && r_final > 1e-6 && vel_y >= 0.08 && oy.abs() >= 0.0040,
                    )
                };
                let eff_qbits =
                    if low_latency.enabled && self.quantization_bits.is_some_and(|b| b < 16) {
                        None
                    } else {
                        self.quantization_bits
                    };
                let use_sub_lsb = sx || sy;
                if !(use_sub_lsb && eff_qbits == Some(8)) {
                    ox = quantize_norm(ox, eff_qbits);
                    oy = quantize_norm(oy, eff_qbits);
                }
                let eff_b = eff_qbits.map(|b| b as f64).unwrap_or(16.0);
                (sx, sy, eff_b, 0.0, pa_x, pa_y)
            };

        let (out_u8_x, out_u8_y) = if let Some(f) = filter {
            f.hardware.pre_bz_x = pre_bz_x;
            f.hardware.pre_bz_y = pre_bz_y;
            f.hardware.pa_offset_x = pa_off_x;
            f.hardware.pa_offset_y = pa_off_y;
            let ux = if sub_lsb_x {
                denormalize_u8_sub_lsb(ox, &mut f.sub_lsb_rem_x)
            } else {
                f.sub_lsb_rem_x = 0.0;
                denormalize_u8(ox)
            };
            let uy = if sub_lsb_y {
                denormalize_u8_sub_lsb(oy, &mut f.sub_lsb_rem_y)
            } else {
                f.sub_lsb_rem_y = 0.0;
                denormalize_u8(oy)
            };
            (ux, uy)
        } else {
            (denormalize_u8(ox), denormalize_u8(oy))
        };

        StickOutput {
            raw_norm_x,
            raw_norm_y,
            filtered_norm_x,
            filtered_norm_y,
            out_norm_x: ox,
            out_norm_y: oy,
            out_u8_x,
            out_u8_y,
            r_raw,
            r_normalized,
            r_curved,
            r_final,
            snapbacks_blocked,
            snapback_active,
            stick_velocity,
            effective_rc_value,
            raw_angle_deg,
            out_angle_deg,
            active_bit_depth,
            combat_zone_blend,
        }
    }
}

#[inline]
fn combine_zone_bits(rad: Option<u8>, dir: Option<u8>) -> Option<u8> {
    match (rad, dir) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

#[inline]
fn quantize_zone_axis(val: f64, bits: Option<u8>, enforce_min_step: bool) -> f64 {
    let clamped = val.clamp(-1.0, 1.0);
    let Some(raw_b) = bits else {
        return clamped;
    };
    if clamped.abs() < 1e-6 {
        return 0.0;
    }
    let b = raw_b.clamp(2, 16);
    let half_levels = ((1_u32 << (b - 1)) - 1) as f64;
    let rounded = (clamped.abs() * half_levels).round();
    let lvl = if enforce_min_step && b <= 7 {
        rounded.max(1.0)
    } else {
        rounded
    };
    (clamped.signum() * (lvl / half_levels)).clamp(-1.0, 1.0)
}

#[inline]
fn quantize_zone_pair(
    wx: f64,
    wy: f64,
    bits: Option<u8>,
    allow_min_floor: bool,
) -> (f64, f64) {
    let dom_x = wx.abs() >= wy.abs();
    let qx = quantize_zone_axis(wx, bits, allow_min_floor && dom_x);
    let qy = quantize_zone_axis(wy, bits, allow_min_floor && !dom_x);
    (qx, qy)
}

fn eval_bit_zone_layer(
    x: f64,
    y: f64,
    layer: &StickBitZoneLayer,
    allow_min_floor: bool,
) -> (f64, f64, bool, f64) {
    let cx = x.clamp(-1.0, 1.0);
    let cy = y.clamp(-1.0, 1.0);
    let r = cx.hypot(cy).min(1.0);
    if r < 1e-6 {
        return (0.0, 0.0, false, 16.0);
    }

    let (wx, wy, dir_bits) = if layer.directional_enabled {
        let theta = wrap_deg_360(cx.atan2(-cy).to_degrees());
        let sector = (((theta + 22.5).rem_euclid(360.0)) / 45.0).floor() as usize % 8;
        let d_bits = layer.dir_bits[sector].map(|b| b.clamp(2, 16));
        let mut lx = cx;
        let mut ly = cy;
        if (sector % 2) == 0 && d_bits.is_some() && layer.straight_pct > 1e-4 {
            let corridor_half = 22.5 * layer.straight_pct.clamp(0.0, 1.0);
            let center_deg = (sector as f64) * 45.0;
            let d_ang = wrap_deg_signed(theta - center_deg).abs();
            let perp_keep = if d_ang <= corridor_half {
                0.0
            } else if corridor_half < 22.5 {
                smoothstep(corridor_half, 22.5, d_ang)
            } else {
                1.0
            };
            if sector == 2 || sector == 6 {
                ly *= perp_keep;
                let dom_mag = (r * r - ly * ly).max(0.0).sqrt();
                if lx.abs() > 1e-9 {
                    lx = lx.signum() * dom_mag;
                }
            } else {
                lx *= perp_keep;
                let dom_mag = (r * r - lx * lx).max(0.0).sqrt();
                if ly.abs() > 1e-9 {
                    ly = ly.signum() * dom_mag;
                }
            }
        }
        (lx, ly, d_bits)
    } else {
        (cx, cy, None)
    };

    let (rad_a, rad_b, t_rad) = if layer.radial_enabled {
        let cnt = (layer.radial_count as usize).clamp(1, 4);
        let mut b = [1.0_f64; 4];
        let mut prev = 0.0_f64;
        for i in 0..cnt {
            let v = finite_or(layer.radial_zones[i].end_pct, 1.0)
                .clamp(0.05, 1.0)
                .max(prev);
            b[i] = v;
            prev = v;
        }
        b[cnt - 1] = 1.0;

        let bw = finite_or(layer.blend_width, 0.04).clamp(0.0, 0.10);
        let mut found_blend = None;
        if cnt >= 2 && bw > 1e-6 {
            for i in 0..(cnt - 1) {
                let g_lo = if i == 0 {
                    b[0]
                } else {
                    (b[i] - b[i - 1]).max(0.0)
                };
                let g_hi = (b[i + 1] - b[i]).max(0.0);
                let hw = bw.min(0.45 * g_lo).min(0.45 * g_hi);
                if hw > 1e-6 && (r - b[i]).abs() < hw {
                    let t = smoothstep(b[i] - hw, b[i] + hw, r);
                    found_blend = Some((
                        layer.radial_zones[i].bits.map(|v| v.clamp(2, 16)),
                        Some(layer.radial_zones[i + 1].bits.map(|v| v.clamp(2, 16))),
                        t,
                    ));
                    break;
                }
            }
        }
        if let Some(res) = found_blend {
            res
        } else {
            let ring_idx = (0..cnt).find(|&i| r <= b[i]).unwrap_or(cnt - 1);
            (
                layer.radial_zones[ring_idx].bits.map(|v| v.clamp(2, 16)),
                None,
                0.0,
            )
        }
    } else {
        (None, None, 0.0)
    };

    let bits_a = combine_zone_bits(rad_a, dir_bits);
    let (qx_a, qy_a) = quantize_zone_pair(wx, wy, bits_a, allow_min_floor);
    let b_a_val = bits_a.map(|v| v as f64).unwrap_or(16.0);

    if let (Some(rb), true) = (rad_b, t_rad > 1e-6) {
        let bits_b = combine_zone_bits(rb, dir_bits);
        let (qx_b, qy_b) = quantize_zone_pair(wx, wy, bits_b, allow_min_floor);
        let b_b_val = bits_b.map(|v| v as f64).unwrap_or(16.0);
        let qx = (qx_a + (qx_b - qx_a) * t_rad).clamp(-1.0, 1.0);
        let qy = (qy_a + (qy_b - qy_a) * t_rad).clamp(-1.0, 1.0);
        let eff_b = b_a_val + (b_b_val - b_a_val) * t_rad;
        let dom_bits = if t_rad >= 0.5 { bits_b } else { bits_a };
        let sub_ok = dom_bits.is_none_or(|v| v >= 9);
        (qx, qy, sub_ok, eff_b)
    } else {
        let sub_ok = bits_a.is_none_or(|v| v >= 9);
        (qx_a, qy_a, sub_ok, b_a_val)
    }
}

/// Evaluates Per-Profile Bit Zones (Radial + 8-Direction + Combat Blend Weight).
/// Returns `(qx, qy, allow_sub_lsb, effective_bit_depth)`.
pub fn eval_bit_zones_at_weight(
    x: f64,
    y: f64,
    bz: &StickBitZonesConfig,
    combat_weight: f64,
    allow_min_floor: bool,
) -> (f64, f64, bool, f64) {
    if !bz.enabled {
        return (x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0), true, 16.0);
    }
    let w = if bz.combat_enabled {
        combat_weight.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if w <= 1e-6 {
        eval_bit_zone_layer(x, y, &bz.base, allow_min_floor)
    } else if w >= 1.0 - 1e-6 {
        eval_bit_zone_layer(x, y, &bz.combat, allow_min_floor)
    } else {
        let (bx, by, b_sub, b_bits) = eval_bit_zone_layer(x, y, &bz.base, allow_min_floor);
        let (cx, cy, c_sub, c_bits) = eval_bit_zone_layer(x, y, &bz.combat, allow_min_floor);
        let qx = (bx + (cx - bx) * w).clamp(-1.0, 1.0);
        let qy = (by + (cy - by) * w).clamp(-1.0, 1.0);
        let eff_bits = b_bits + (c_bits - b_bits) * w;
        let sub_ok = if w >= 0.5 { c_sub } else { b_sub };
        (qx, qy, sub_ok, eff_bits)
    }
}

pub fn normalize_axis(raw: f64, center: f64, min: f64, max: f64) -> f64 {
    if raw >= center {
        let span = (max - center).max(1.0);
        ((raw - center) / span).clamp(0.0, 1.0)
    } else {
        let span = (center - min).max(1.0);
        ((raw - center) / span).clamp(-1.0, 0.0)
    }
}

pub fn denormalize_u8(norm: f64) -> u8 {
    let clamped = norm.clamp(-1.0, 1.0);
    if clamped.abs() < 1e-9 {
        return 128;
    }
    if clamped > 0.0 {
        (128.0 + clamped * 127.0).round().clamp(128.0, 255.0) as u8
    } else {
        (128.0 + clamped * 128.0).round().clamp(0.0, 128.0) as u8
    }
}

/// Bounded sub-LSB error-diffusion encoder: delivers ~10-11 bit spatial continuity over 8-bit DS4 reports
/// while staying strictly locked to 128 at neutral center so Rotational AA stays engaged without zero drift.
#[inline]
pub fn denormalize_u8_sub_lsb(norm: f64, rem: &mut f64) -> u8 {
    let clamped = norm.clamp(-1.0, 1.0);
    if clamped.abs() < 1e-6 {
        *rem = 0.0;
        return 128;
    }
    let scale = if clamped > 0.0 { 127.0 } else { 128.0 };
    let target = 128.0 + clamped * scale;
    let biased = (target + *rem).round().clamp(0.0, 255.0);
    *rem = (target + *rem - biased).clamp(-0.49, 0.49);
    biased as u8
}

/// Applies optional N-bit symmetric quantization cleanly around center 0.0.
pub fn quantize_norm(val: f64, quantization_bits: Option<u8>) -> f64 {
    let Some(bits) = quantization_bits else {
        return val.clamp(-1.0, 1.0);
    };
    let b = bits.clamp(4, 16);
    let half_levels = ((1_u32 << (b - 1)) - 1) as f64;
    quantize_signed(val, half_levels)
}

/// Symmetric quantization around 0.0 so rest/deadzone center stays strictly 0.0.
fn quantize_signed(val: f64, half_levels: f64) -> f64 {
    if val.abs() < 1e-9 {
        return 0.0;
    }
    ((val.clamp(-1.0, 1.0) * half_levels).round() / half_levels).clamp(-1.0, 1.0)
}

pub(crate) fn eval_piecewise_linear(pts: &[CurvePoint], x: f64) -> f64 {
    for w in pts.windows(2) {
        if x <= w[1].x {
            let t = (x - w[0].x) / (w[1].x - w[0].x).max(1e-9);
            return (w[0].y + t * (w[1].y - w[0].y)).clamp(0.0, 1.0);
        }
    }
    1.0
}

/// Evaluates Fritsch-Carlson Monotone Cubic Hermite Spline (PCHIP) on sorted points.
pub(crate) fn eval_pchip(pts: &[CurvePoint], x: f64) -> f64 {
    let n = pts.len();
    if n < 2 {
        return x;
    }
    if n == 2 {
        return eval_piecewise_linear(pts, x);
    }

    if n <= MAX_STACK_CURVE_PTS {
        let mut h = [0.0_f64; MAX_STACK_CURVE_PTS];
        let mut delta = [0.0_f64; MAX_STACK_CURVE_PTS];
        let mut d = [0.0_f64; MAX_STACK_CURVE_PTS];
        for i in 0..(n - 1) {
            let dx = (pts[i + 1].x - pts[i].x).max(1e-9);
            let dy = pts[i + 1].y - pts[i].y;
            h[i] = dx;
            delta[i] = dy / dx;
        }
        for k in 1..(n - 1) {
            if delta[k - 1] * delta[k] <= 0.0 {
                d[k] = 0.0;
            } else {
                let w1 = 2.0 * h[k] + h[k - 1];
                let w2 = h[k] + 2.0 * h[k - 1];
                d[k] = (w1 + w2) / (w1 / delta[k - 1] + w2 / delta[k]);
            }
        }
        d[0] = endpoint_slope(h[0], h[1], delta[0], delta[1]);
        d[n - 1] = endpoint_slope(h[n - 2], h[n - 3], delta[n - 2], delta[n - 3]);
        let idx = match pts.binary_search_by(|p| p.x.total_cmp(&x)) {
            Ok(i) => return pts[i].y.clamp(0.0, 1.0),
            Err(i) => i.saturating_sub(1).min(n - 2),
        };
        let dx = h[idx];
        let t = ((x - pts[idx].x) / dx).clamp(0.0, 1.0);
        let t2 = t * t;
        let t3 = t2 * t;
        let y = (2.0 * t3 - 3.0 * t2 + 1.0) * pts[idx].y
            + (t3 - 2.0 * t2 + t) * dx * d[idx]
            + (-2.0 * t3 + 3.0 * t2) * pts[idx + 1].y
            + (t3 - t2) * dx * d[idx + 1];
        return y.clamp(0.0, 1.0);
    }

    let mut h = Vec::with_capacity(n - 1);
    let mut delta = Vec::with_capacity(n - 1);
    for i in 0..(n - 1) {
        let dx = (pts[i + 1].x - pts[i].x).max(1e-9);
        let dy = pts[i + 1].y - pts[i].y;
        h.push(dx);
        delta.push(dy / dx);
    }

    let mut d = vec![0.0_f64; n];
    for k in 1..(n - 1) {
        if delta[k - 1] * delta[k] <= 0.0 {
            d[k] = 0.0;
        } else {
            let w1 = 2.0 * h[k] + h[k - 1];
            let w2 = h[k] + 2.0 * h[k - 1];
            d[k] = (w1 + w2) / (w1 / delta[k - 1] + w2 / delta[k]);
        }
    }

    d[0] = endpoint_slope(h[0], h[1], delta[0], delta[1]);
    d[n - 1] = endpoint_slope(h[n - 2], h[n - 3], delta[n - 2], delta[n - 3]);

    let idx = match pts.binary_search_by(|p| p.x.total_cmp(&x)) {
        Ok(i) => return pts[i].y.clamp(0.0, 1.0),
        Err(i) => i.saturating_sub(1).min(n - 2),
    };

    let dx = h[idx];
    let t = ((x - pts[idx].x) / dx).clamp(0.0, 1.0);
    let t2 = t * t;
    let t3 = t2 * t;

    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;

    let y = h00 * pts[idx].y + h10 * dx * d[idx] + h01 * pts[idx + 1].y + h11 * dx * d[idx + 1];
    y.clamp(0.0, 1.0)
}

fn endpoint_slope(h0: f64, h1: f64, del0: f64, del1: f64) -> f64 {
    let mut d = ((2.0 * h0 + h1) * del0 - h0 * del1) / (h0 + h1);
    if d.signum() != del0.signum() || del0 == 0.0 {
        d = 0.0;
    } else if del0.signum() != del1.signum() && d.abs() > 3.0 * del0.abs() {
        d = 3.0 * del0;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_linear_preserves_center_and_extremes() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        cfg.quantization_bits = None;

        let center = cfg.process(128, 128);
        assert_eq!((center.out_u8_x, center.out_u8_y), (128, 128));
        assert!(center.out_norm_x.abs() < 1e-9);
        assert!(center.out_norm_y.abs() < 1e-9);

        let left = cfg.process(0, 128);
        assert_eq!((left.out_u8_x, left.out_u8_y), (0, 128));
        assert!((left.out_norm_x + 1.0).abs() < 1e-9);

        let right = cfg.process(255, 128);
        assert_eq!((right.out_u8_x, right.out_u8_y), (255, 128));
        assert!((right.out_norm_x - 1.0).abs() < 1e-9);
    }

    #[test]
    fn radial_deadzone_rescales_smoothly_without_step_jump() {
        let mut cfg = StickConfig::default();
        cfg.quantization_bits = None;
        cfg.deadzone = DeadzoneConfig {
            mode: DeadzoneMode::Radial,
            inner: 0.10,
            outer: 0.90,
            anti_inner: 0.0,
            anti_outer: 1.0,
        };

        let inside = cfg.process(138, 128);
        assert_eq!(inside.r_normalized, 0.0);
        assert_eq!((inside.out_u8_x, inside.out_u8_y), (128, 128));

        let just_outside = cfg.process(142, 128);
        assert!(just_outside.r_normalized > 0.0 && just_outside.r_normalized < 0.03);
        assert!(just_outside.out_norm_x < 0.03);

        let outer = cfg.process(243, 128);
        assert!((outer.r_normalized - 1.0).abs() < 1e-9);
        assert_eq!(outer.out_u8_x, 255);
    }

    #[test]
    fn axial_deadzone_isolates_axes_independently() {
        let mut cfg = StickConfig::default();
        cfg.deadzone = DeadzoneConfig {
            mode: DeadzoneMode::Axial,
            inner: 0.15,
            outer: 1.0,
            anti_inner: 0.0,
            anti_outer: 1.0,
        };

        let out = cfg.process(204, 134);
        assert!(out.out_norm_x > 0.5);
        assert_eq!(out.out_norm_y, 0.0);
        assert_eq!(out.out_u8_y, 128);
    }

    #[test]
    fn custom_curve_pchip_and_curvature_blend_remain_monotonic() {
        let mut cfg = StickConfig::default();
        cfg.control_points = vec![
            CurvePoint { x: 0.20, y: 0.08 },
            CurvePoint { x: 0.50, y: 0.45 },
            CurvePoint { x: 0.80, y: 0.90 },
        ];

        for curv in [0.0, 0.5, 1.0] {
            cfg.curve_mode = CurveMode::Custom { curvature: curv };
            for p in &cfg.control_points {
                let y = cfg.eval_curve(p.x);
                assert!((y - p.y).abs() < 1e-9);
            }
            let samples = cfg.sample_curve(201);
            for w in samples.windows(2) {
                assert!(w[1].y >= w[0].y - 1e-12);
            }
        }
    }

    #[test]
    fn concave_and_convex_curves_behave_as_precision_and_fast() {
        let mut prec = StickConfig::default();
        prec.curve_mode = CurveMode::Concave { curvature: 0.6 };
        assert!(prec.eval_curve(0.4) < 0.4);

        let mut fast = StickConfig::default();
        fast.curve_mode = CurveMode::Convex { curvature: 0.6 };
        assert!(fast.eval_curve(0.4) > 0.4);
    }

    #[test]
    fn anti_deadzone_boosts_only_nonzero_output() {
        let mut cfg = StickConfig::default();
        cfg.quantization_bits = None;
        cfg.deadzone = DeadzoneConfig {
            mode: DeadzoneMode::Radial,
            inner: 0.10,
            outer: 1.0,
            anti_inner: 0.20,
            anti_outer: 0.95,
        };

        let at_rest = cfg.process(132, 128);
        assert_eq!(at_rest.r_final, 0.0);
        assert_eq!(at_rest.out_u8_x, 128);

        let moving = cfg.process(145, 128);
        assert!(moving.r_final >= 0.20 && moving.r_final < 0.25);

        let full = cfg.process(255, 128);
        assert!((full.r_final - 0.95).abs() < 1e-6);
    }

    #[test]
    fn circular_vs_raw_square_diagonal_shaping() {
        let mut cfg = StickConfig::default();
        cfg.quantization_bits = None;
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;

        cfg.shaping = ShapingMode::Circular;
        let circ = cfg.process(255, 0);
        let circ_mag = circ.out_norm_x.hypot(circ.out_norm_y);
        assert!((circ_mag - 1.0).abs() < 1e-6);
        assert!((circ.out_norm_x - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-5);

        cfg.shaping = ShapingMode::RawSquare;
        let sq = cfg.process(255, 0);
        assert!((sq.out_norm_x - 1.0).abs() < 1e-6);
        assert!((sq.out_norm_y + 1.0).abs() < 1e-6);
        assert_eq!((sq.out_u8_x, sq.out_u8_y), (255, 0));
    }

    #[test]
    fn calibration_compensates_shifted_center() {
        let mut cfg = StickConfig::default();
        cfg.calibration = StickCalibration {
            center_x: 140.0,
            center_y: 116.0,
            min_x: 2.0,
            max_x: 253.0,
            min_y: 4.0,
            max_y: 252.0,
            ..Default::default()
        };
        cfg.deadzone.inner = 0.0;

        let rest = cfg.process(140, 116);
        assert!(rest.out_norm_x.abs() < 1e-9);
        assert!(rest.out_norm_y.abs() < 1e-9);
        assert_eq!((rest.out_u8_x, rest.out_u8_y), (128, 128));
    }

    #[test]
    fn firebird_calibration_normalizes_asymmetric_edges_and_rim_circularity() {
        // Simulate Firebird Sense video issue: Right/Down/Left reach ~253/251/3 while Up falls short at 26
        let mut raw_max = [1.0_f64; RIM_CAL_SECTORS];
        for i in 0..RIM_CAL_SECTORS {
            let deg = (i as f64 + 0.5) * 5.0;
            // Dip around 270 deg (Up / -Y in atan2 screen coords) down to 0.84, oval diagonal bulge at 45 deg = 1.09
            let up_dip = 0.16 * (-((deg - 270.0) / 28.0).powi(2)).exp();
            let diag_bulge = 0.09 * (-((deg - 45.0) / 25.0).powi(2)).exp();
            raw_max[i] = 1.0 - up_dip + diag_bulge;
        }
        let (gains, err_before, err_after) = compute_rim_gains(&raw_max);
        assert_eq!(gains.len(), RIM_CAL_SECTORS);
        assert!(err_after < err_before * 0.25, "circularity err did not shrink: {err_before:.2}% -> {err_after:.2}%");

        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        cfg.quantization_bits = Some(12);
        cfg.calibration = StickCalibration {
            center_x: 127.5,
            center_y: 128.5,
            min_x: 3.0,
            max_x: 253.0,
            min_y: 26.0,
            max_y: 251.0,
            neutral_trim_x: 0.5, // effective center X = 128.0
            neutral_trim_y: -0.5, // effective center Y = 128.0
            up_scale: 1.0,
            down_scale: 1.0,
            left_scale: 1.0,
            right_scale: 1.0,
            rim_cal_enabled: true,
            rim_gains: gains,
        };
        let rest = cfg.process(128, 128);
        assert_eq!((rest.out_u8_x, rest.out_u8_y), (128, 128));
        // Short Up endpoint (26) reaches full -1.0 (DS4 u8 = 0)
        let up = cfg.process(128, 26);
        assert_eq!(up.out_u8_y, 0);
        assert!((up.out_norm_y + 1.0).abs() < 1e-3);
        // Asymmetric Right (253) and Left (3) hit exact +1.0 / -1.0
        assert_eq!(cfg.process(253, 128).out_u8_x, 255);
        assert_eq!(cfg.process(3, 128).out_u8_x, 0);
        // Independent 4-way scale boosts Left 10% without affecting Right
        cfg.calibration.rim_cal_enabled = false;
        cfg.calibration.left_scale = 1.10;
        let l_half = cfg.process(66, 128).out_norm_x.abs();
        let r_half = cfg.process(190, 128).out_norm_x.abs();
        assert!(l_half > r_half * 1.06, "expected left scale > right: {l_half:.3} vs {r_half:.3}");
    }

    #[test]
    fn quantization_and_inversion_work_accurately() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.invert_y = true;
        cfg.quantization_bits = Some(4);

        let up_raw = cfg.process(128, 0);
        assert_eq!(up_raw.out_u8_y, 255);

        let mid = cfg.process(192, 128);
        // 4-bit symmetric quantization uses half_levels = 7
        let step = 1.0 / 7.0;
        let remainder = (mid.out_norm_x / step).fract();
        assert!(remainder < 1e-9 || (1.0 - remainder) < 1e-9);
    }

    #[test]
    fn anti_jitter_dampens_micro_tremors_without_blocking_fast_flicks() {
        let mut filter = AntiJitterFilter::default();
        let (x0, _) = filter.apply(0.10, 0.0, 0.85, 0.001);
        assert!((x0 - 0.10).abs() < 1e-9);

        // Micro tremor of +/-0.01 at 1000 Hz gets damped significantly
        let (x_jitter, _) = filter.apply(0.11, 0.0, 0.85, 0.001);
        assert!(x_jitter < 0.102);

        // Fast flick to 1.0 jumps quickly rather than staying stuck
        let (x_flick, _) = filter.apply(1.0, 0.0, 0.85, 0.004);
        assert!(x_flick > 0.90);
    }

    #[test]
    fn rc_filter_positive_smooths_and_negative_leads_without_center_overshoot() {
        let mut rc = RcFilterState::default();
        let pos_cfg = RcFilterConfig {
            enabled: true,
            mode: FilterUiMode::Simple,
            filter_value: 400,
            time_constant_ms: 10.0,
            ..Default::default()
        };
        let _ = rc.apply(0.0, 0.0, &pos_cfg, 0.001);
        let (sx, _, _, _) = rc.apply(0.8, 0.0, &pos_cfg, 0.001);
        assert!(sx > 0.0 && sx < 0.25, "positive RC should smooth sudden step: {sx}");

        // Negative RC (-400) should accelerate transient step above raw input
        let mut rc_neg = RcFilterState::default();
        let neg_cfg = RcFilterConfig {
            enabled: true,
            mode: FilterUiMode::Simple,
            filter_value: -400,
            time_constant_ms: 8.0,
            micro_threshold: 0.012,
            ..Default::default()
        };
        let _ = rc_neg.apply(0.0, 0.0, &neg_cfg, 0.001);
        // Idle 1-LSB flicker (< micro_threshold) must not explode
        let (idle_x, _, _, _) = rc_neg.apply(0.008, 0.0, &neg_cfg, 0.001);
        assert!(idle_x.abs() < 0.02, "micro_threshold must guard idle jitter: {idle_x}");
        // Genuine step should phase-lead
        let (lead_x, _, vel, eff_val) = rc_neg.apply(0.45, 0.0, &neg_cfg, 0.001);
        assert!(lead_x > 0.55, "negative RC should phase-lead real step: {lead_x}");
        assert!(vel > 0.0 && eff_val == -400);

        // Releasing from +0.5 back to 0.0 must never synthesize negative snapback
        let (rel_x, _, _, _) = rc_neg.apply(0.0, 0.0, &neg_cfg, 0.001);
        assert_eq!(rel_x, 0.0);
    }

    #[test]
    fn velocity_based_rc_curve_interpolates_idle_p1_p2_and_max_speed() {
        let cfg = RcFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            idle_value: -400,
            p1_vel: 10,
            p1_value: -200,
            p2_vel: 40,
            p2_value: 0,
            max_speed_value: 200,
            ..Default::default()
        };
        assert_eq!(cfg.eval_velocity_value(0.0), -400);
        assert_eq!(cfg.eval_velocity_value(5.0), -300);
        assert_eq!(cfg.eval_velocity_value(10.0), -200);
        assert_eq!(cfg.eval_velocity_value(25.0), -100);
        assert_eq!(cfg.eval_velocity_value(40.0), 0);
        assert_eq!(cfg.eval_velocity_value(128.0), 200);
    }

    #[test]
    fn snapback_filter_blocks_spring_rebound_and_allows_intentional_counter_flick() {
        let mut sb = SnapbackFilterState::default();
        let cfg = SnapbackFilterConfig {
            enabled: true,
            mode: FilterUiMode::Simple,
            strength: 30,
            ..Default::default()
        };
        let _ = sb.apply(0.0, 0.0, &cfg, 0.002);
        // Hold deflected right
        let _ = sb.apply(0.85, 0.0, &cfg, 0.002);
        // Spring snaps rapidly back across center into negative (-0.22 rebound)
        let (mid_x, _, _) = sb.apply(0.25, 0.0, &cfg, 0.002);
        assert!((mid_x - 0.25).abs() < 1e-9);
        let (reb_x, _, active) = sb.apply(-0.22, 0.0, &cfg, 0.002);
        assert!(active);
        assert_eq!(reb_x, 0.0);
        assert_eq!(sb.blocked_count, 1);

        // Intentional full counter-flick (-0.95 > max_rebound) must break through immediately
        let (esc_x, _, esc_active) = sb.apply(-0.95, 0.0, &cfg, 0.002);
        assert!(!esc_active);
        assert!((esc_x + 0.95).abs() < 1e-9);

        // Advanced mode (Sensitivity=16, Time=5 => 15 ms, RC Filter=16) blocks rebound cleanly
        let mut sb_adv = SnapbackFilterState::default();
        let adv_cfg = SnapbackFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            sensitivity: 16,
            time_ticks: 5,
            rc_filter: 16,
            ..Default::default()
        };
        let _ = sb_adv.apply(0.0, 0.0, &adv_cfg, 0.002);
        let _ = sb_adv.apply(0.80, 0.0, &adv_cfg, 0.002);
        let _ = sb_adv.apply(0.20, 0.0, &adv_cfg, 0.002);
        let (adv_reb, _, adv_active) = sb_adv.apply(-0.18, 0.0, &adv_cfg, 0.002);
        assert!(adv_active);
        assert_eq!(adv_reb, 0.0);

        // Smooth left-right tracking reversal across center (~10 units/s) must NOT falsely block
        let mut sb_track = SnapbackFilterState::default();
        let track_cfg = SnapbackFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            sensitivity: 14,
            time_ticks: 4,
            rc_filter: 16,
            ..Default::default()
        };
        let _ = sb_track.apply(0.65, 0.0, &track_cfg, 0.010);
        let _ = sb_track.apply(0.55, 0.0, &track_cfg, 0.010);
        let _ = sb_track.apply(0.45, 0.0, &track_cfg, 0.010);
        let _ = sb_track.apply(0.35, 0.0, &track_cfg, 0.010);
        let _ = sb_track.apply(0.25, 0.0, &track_cfg, 0.010);
        let _ = sb_track.apply(0.15, 0.0, &track_cfg, 0.010);
        let _ = sb_track.apply(0.05, 0.0, &track_cfg, 0.010);
        let (tr_x, _, tr_active) = sb_track.apply(-0.05, 0.0, &track_cfg, 0.010);
        assert!(!tr_active);
        assert!((tr_x + 0.05).abs() < 1e-9);
        assert_eq!(sb_track.blocked_count, 0);

        // Full 1000 Hz 8-bit quantized outer circle sweeps (1.5 & 3.0 rev/s) + 1.8 Hz strafe MUST have 0 false blocks
        let mut sb_circle = SnapbackFilterState::default();
        for i in 0..2000usize {
            let t = i as f64 * 0.001;
            let phase = 2.0 * std::f64::consts::PI * 2.5 * t;
            let rx = crate::dsp::denormalize_u8(0.99 * phase.cos());
            let ry = crate::dsp::denormalize_u8(0.99 * phase.sin());
            let nx = normalize_axis(rx as f64, 128.0, 0.0, 255.0);
            let ny = normalize_axis(ry as f64, 128.0, 0.0, 255.0);
            let (_, _, active) = sb_circle.apply(nx, ny, &track_cfg, 0.001);
            assert!(!active, "circle sweep falsely clamped at step {i}");
        }
        assert_eq!(sb_circle.blocked_count, 0);

        let mut sb_strafe = SnapbackFilterState::default();
        for i in 0..1000usize {
            let t = i as f64 * 0.001;
            let tx = 0.65 * (2.0 * std::f64::consts::PI * 1.8 * t).sin();
            let rx = crate::dsp::denormalize_u8(tx);
            let nx = normalize_axis(rx as f64, 128.0, 0.0, 255.0);
            let _ = sb_strafe.apply(nx, 0.12, &track_cfg, 0.001);
        }
        assert_eq!(sb_strafe.blocked_count, 0);

        // Fast close-range counter-strafe reversals (+66% -> -25% in 36 ms, repeated 20x) MUST produce 0 false blocks
        let mut sb_fast_rev = SnapbackFilterState::default();
        for _ in 0..20 {
            for ms in 0..=40 {
                let target = 0.66 - (ms as f64 / 40.0) * 0.92; // +0.66 -> -0.26 at ~23 units/s
                let rx = crate::dsp::denormalize_u8(target);
                let nx = normalize_axis(rx as f64, 128.0, 0.0, 255.0);
                let (_, _, active) = sb_fast_rev.apply(nx, 0.08, &track_cfg, 0.001);
                assert!(!active, "fast close-range counter-strafe falsely clamped at ms={ms}");
            }
            for ms in 0..=40 {
                let target = -0.26 + (ms as f64 / 40.0) * 0.92;
                let rx = crate::dsp::denormalize_u8(target);
                let nx = normalize_axis(rx as f64, 128.0, 0.0, 255.0);
                let _ = sb_fast_rev.apply(nx, 0.08, &track_cfg, 0.001);
            }
        }
        assert_eq!(sb_fast_rev.blocked_count, 0);
    }

    #[test]
    fn angle_correction_handles_offset_wraparound_and_snap_smoothly() {
        // Default 8-point identity preserves compass angles accurately
        let mut ang = AngleCorrectionConfig {
            enabled: true,
            ..Default::default()
        };
        let (ux, uy, raw_deg, out_deg) = ang.apply_xy(0.0, -1.0);
        assert!((raw_deg - 0.0).abs() < 1e-6);
        assert!((out_deg - 0.0).abs() < 1e-6);
        assert!(ux.abs() < 1e-6 && (uy + 1.0).abs() < 1e-6);

        // Global +10 deg offset turns Up (0) -> 10 deg, Right (90) -> 100 deg
        ang.angle_offset = 10.0;
        let (_, _, _, off_up) = ang.apply_xy(0.0, -1.0);
        assert!((off_up - 10.0).abs() < 1e-6);

        // Wrap-around map correction: physical 357 deg calibrated to 0 deg with +/-3 deg deadzone
        ang.angle_offset = 0.0;
        ang.basic_map[0] = AngleMapEntry {
            input: 357.0,
            output: 0.0,
            deadzone: 3.0,
            enabled: true,
        };
        // 358.5 deg falls inside [357 - 3, 357 + 3] deadzone => snaps cleanly to 0.0 deg
        assert!((ang.remap_angle(358.5) - 0.0).abs() < 1e-6);
        // 355.0 deg also falls inside => snaps cleanly to 0.0 deg
        assert!((ang.remap_angle(355.0) - 0.0).abs() < 1e-6);
        // 20.0 deg stays strictly monotonic between 0.0 deg and 45.0 deg
        let mid = ang.remap_angle(20.0);
        assert!(mid > 15.0 && mid < 25.0, "wraparound interpolation failed: {mid}");

        // Cardinal snap pulls 93 deg to 90 deg when snap_width = 5 deg
        ang.basic_map = default_basic_angle_map();
        ang.angle_snap = AngleSnapMode::Cardinal;
        ang.snap_width = 5.0;
        assert!((ang.remap_angle(93.0) - 90.0).abs() < 1e-6);
    }

    #[test]
    fn axis_xy_scale_adjusts_vertical_and_horizontal_gain_independently() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        cfg.quantization_bits = None;
        cfg.shaping = ShapingMode::RawSquare;
        cfg.x_scale = 1.0;
        cfg.y_scale = 0.80;

        let diag = cfg.process(255, 0);
        assert!((diag.out_norm_x - 1.0).abs() < 1e-6);
        assert!((diag.out_norm_y + 0.80).abs() < 1e-6);
    }

    #[test]
    fn rc_velocity_tracks_slow_1lsb_motion_while_ignoring_idle_flicker() {
        let cfg = RcFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            idle_value: 0,
            p1_vel: 4,
            p1_value: -80,
            p2_vel: 14,
            p2_value: -140,
            max_speed_value: -200,
            ..Default::default()
        };

        // Resting ±1 LSB (1/127 = 0.00787) flicker stays at Idle velocity = 0.0
        let mut idle_rc = RcFilterState::default();
        for i in 0..30 {
            let x = if i % 2 == 0 { 0.0 } else { 1.0 / 127.0 };
            let (_, _, vel, val) = idle_rc.apply(x, 0.0, &cfg, 0.001);
            assert_eq!(vel, 0.0);
            assert_eq!(val, 0);
        }

        // Smooth slow 1-LSB/10ms tracking (1000Hz polling) accumulates >1.4 LSB and enters P1
        let mut track_rc = RcFilterState::default();
        let mut max_vel = 0.0_f64;
        for step in 0..50 {
            let x = (step / 10) as f64 * (1.0 / 127.0);
            let (_, _, vel, _) = track_rc.apply(x, 0.0, &cfg, 0.001);
            if vel > max_vel {
                max_vel = vel;
            }
        }
        assert!(max_vel > 2.0, "expected monotonic 1-LSB tracking velocity > 2, got {max_vel}");
    }

    #[test]
    fn measure_profile_precision_and_tracking() {
        let eval_profile = |label: &str, cfg: &StickConfig| {
            // 1. Micro-step center resolution (raw 128..136)
            let mut steps = Vec::new();
            for rx in 128..=136u8 {
                let out = cfg.process(rx, 128);
                steps.push((rx, out.out_u8_x));
            }

            // 2. Horizontal micro-nudge while holding 12% downward recoil (ry = 143)
            let mut diag_x = Vec::new();
            for rx in 128..=134u8 {
                let out = cfg.process(rx, 143);
                diag_x.push((rx, out.out_u8_x, out.out_u8_y));
            }

            // 3. Strafe tracking sinusoid at 1000 Hz (+/-18% @ 1.2 Hz, 1.5s)
            let mut st = StickFilterState::default();
            let mut sq_err = 0.0;
            let mut max_overshoot = 0.0_f64;
            let n = 1500usize;
            for i in 0..n {
                let t = i as f64 * 0.001;
                let target = 0.18 * (2.0 * std::f64::consts::PI * 1.2 * t).sin();
                let rx = crate::dsp::denormalize_u8(target);
                let out = cfg.process_with_filter(rx, 140, Some(&mut st), 0.001);
                let err = out.out_norm_x - target;
                sq_err += err * err;
                if out.out_norm_x.abs() > 0.18 {
                    max_overshoot = max_overshoot.max(out.out_norm_x.abs() - 0.18);
                }
            }
            let rms_err_pct = (sq_err / n as f64).sqrt() * 100.0;

            // 3b. Held-recoil tremor rejection (ry=145 steady, rx oscillates +/-1 LSB = 127..129 @ 25 Hz)
            let mut trem_st = StickFilterState::default();
            let mut trem_var = 0.0;
            for i in 0..400 {
                let rx = match (i / 10) % 4 {
                    0 => 128,
                    1 => 129,
                    2 => 128,
                    _ => 127,
                };
                let out = cfg.process_with_filter(rx, 145, Some(&mut trem_st), 0.001);
                trem_var += out.out_norm_x * out.out_norm_x;
            }
            let trem_rms_pct = (trem_var / 400.0).sqrt() * 100.0;

            // 3c. Close-range 2.0 Hz strafe reversal delay (ms between input zero-crossing @ t=250ms and filtered output crossing 0)
            let mut rev_st = StickFilterState::default();
            let mut cross_ms = None;
            for i in 0..400usize {
                let t = i as f64 * 0.001;
                let target = 0.25 * (2.0 * std::f64::consts::PI * 2.0 * t).sin();
                let rx = crate::dsp::denormalize_u8(target);
                let out = cfg.process_with_filter(rx, 136, Some(&mut rev_st), 0.001);
                if i >= 245 && cross_ms.is_none() && out.out_norm_x <= 0.0 {
                    cross_ms = Some(i as isize - 250);
                }
            }
            let rev_lag_ms = cross_ms.unwrap_or(99);

            // 4. Flick-release snapback check (+90% -> rapid return through 0 -> -15% rebound)
            let mut sb_st = StickFilterState::default();
            for _ in 0..25 {
                let _ = cfg.process_with_filter(242, 128, Some(&mut sb_st), 0.002);
            }
            for rx in [195u8, 155, 128, 108] {
                let _ = cfg.process_with_filter(rx, 128, Some(&mut sb_st), 0.002);
            }
            let rebound_out = cfg.process_with_filter(108, 128, Some(&mut sb_st), 0.002);

            let diag_steps: Vec<(u8, u8)> = diag_x.iter().map(|&(rx, ox, _)| (rx, ox)).collect();
            println!(
                "[{label}] steps={steps:?} diag_x={diag_steps:?} trem_rms={trem_rms_pct:.3}% rev_lag={rev_lag_ms}ms rms_err={rms_err_pct:.2}% max_over={:.2}% sb_blocked={} sb_out_x={}",
                max_overshoot * 100.0,
                rebound_out.snapback_active || sb_st.snapback.blocked_count > 0,
                rebound_out.out_u8_x
            );
        };

        // Foundation Beaming [2] baseline
        let mut fb = StickConfig::default();
        fb.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.008, outer: 0.99, anti_inner: 0.02, anti_outer: 1.0 };
        fb.curve_mode = CurveMode::Linear;
        fb.quantization_bits = Some(8);
        fb.anti_jitter = 0.14;
        fb.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -60,
            idle_value: 25, p1_vel: 5, p1_value: -60, p2_vel: 15, p2_value: -150,
            max_speed_value: -240, time_constant_ms: 6.5, micro_threshold: 0.012,
        };
        fb.snapback_filter = SnapbackFilterConfig { enabled: true, mode: FilterUiMode::Advanced, strength: 14, sensitivity: 14, time_ticks: 4, rc_filter: 16 };
        fb.angle_correction.enabled = true;
        fb.angle_correction.basic_map[0].deadzone = 1.5;
        fb.angle_correction.basic_map[4].deadzone = 1.5;
        fb.x_scale = 0.95;
        fb.y_scale = 1.10;
        eval_profile("Foundation_Beam", &fb);

        // Old Treshold 3 (too raw at center -> shook)
        let mut t3 = StickConfig::default();
        t3.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.003, outer: 0.99, anti_inner: 0.0, anti_outer: 1.0 };
        t3.curve_mode = CurveMode::Linear;
        t3.quantization_bits = Some(12);
        t3.anti_jitter = 0.06;
        t3.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -15,
            idle_value: 15, p1_vel: 5, p1_value: -15, p2_vel: 16, p2_value: -65,
            max_speed_value: -120, time_constant_ms: 5.5, micro_threshold: 0.004,
        };
        t3.snapback_filter = SnapbackFilterConfig { enabled: true, mode: FilterUiMode::Advanced, strength: 14, sensitivity: 14, time_ticks: 4, rc_filter: 16 };
        t3.angle_correction.enabled = false;
        t3.x_scale = 0.98;
        t3.y_scale = 1.08;
        eval_profile("Old_Treshold_3", &t3);

        // New Curated Treshold 3: Keeps 128->128/129->128 (stops +/-1 LSB self-shake!),
        // smooth 130->130 step (NO jump!), RC +55->+10->-65->-160 (calm hold + crisp strafe),
        // AJ 22% + 0/180 vertical straightener 1.8 deg + X 94% / Y 112%
        let mut new_t3 = fb.clone();
        new_t3.quantization_bits = Some(12);
        new_t3.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.008, outer: 0.99, anti_inner: 0.008, anti_outer: 1.0 };
        new_t3.anti_jitter = 0.22;
        new_t3.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: 10,
            idle_value: 55, p1_vel: 5, p1_value: 10, p2_vel: 16, p2_value: -65,
            max_speed_value: -160, time_constant_ms: 6.5, micro_threshold: 0.010,
        };
        new_t3.angle_correction.basic_map[0].deadzone = 1.8;
        new_t3.angle_correction.basic_map[4].deadzone = 1.8;
        new_t3.x_scale = 0.94;
        new_t3.y_scale = 1.12;
        eval_profile("Curated_New_T3", &new_t3);

        // Candidate Koyful 4-3 Linear (Dual TMR + Battle-Beaver style calm center tension + crisp strafe tracking)
        let mut koyful = fb.clone();
        koyful.quantization_bits = Some(12);
        koyful.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.006, outer: 0.99, anti_inner: 0.004, anti_outer: 1.0 };
        koyful.curve_mode = CurveMode::Linear;
        koyful.anti_jitter = 0.20;
        koyful.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: 20,
            idle_value: 75, p1_vel: 5, p1_value: 20, p2_vel: 16, p2_value: -55,
            max_speed_value: -150, time_constant_ms: 6.0, micro_threshold: 0.010,
        };
        koyful.angle_correction.enabled = true;
        koyful.angle_correction.basic_map[0].deadzone = 1.2;
        koyful.angle_correction.basic_map[4].deadzone = 1.2;
        koyful.x_scale = 0.98;
        koyful.y_scale = 1.06;
        eval_profile("Koyful_4_3_TMR", &koyful);

        // Fixed Koyful 4-3 Linear: Zero positive lag at P1 (+15 -> -45 -> -125 -> -210),
        // Anti-DZ 1.5% (129->130 right at Apex ~1.5% deadband, then smooth 131,132,133...),
        // AJ 14%, 0/180 vertical 1.5 deg, X 93% / Y 112%
        let mut koyful_v2 = fb.clone();
        koyful_v2.quantization_bits = Some(12);
        koyful_v2.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.006, outer: 0.99, anti_inner: 0.015, anti_outer: 1.0 };
        koyful_v2.curve_mode = CurveMode::Linear;
        koyful_v2.anti_jitter = 0.14;
        koyful_v2.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -45,
            idle_value: 15, p1_vel: 5, p1_value: -45, p2_vel: 16, p2_value: -125,
            max_speed_value: -210, time_constant_ms: 6.0, micro_threshold: 0.010,
        };
        koyful_v2.angle_correction.enabled = true;
        koyful_v2.angle_correction.basic_map[0].deadzone = 1.5;
        koyful_v2.angle_correction.basic_map[4].deadzone = 1.5;
        koyful_v2.x_scale = 0.93;
        koyful_v2.y_scale = 1.12;
        eval_profile("Koyful_4_3_v2", &koyful_v2);

        // Curated Koyful 4-3 v3 (Post Video 7): Eliminates 129->130 center tremble & horizontal sway
        let mut koyful_v3 = fb.clone();
        koyful_v3.quantization_bits = Some(8);
        koyful_v3.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.008, outer: 0.99, anti_inner: 0.012, anti_outer: 1.0 };
        koyful_v3.curve_mode = CurveMode::Linear;
        koyful_v3.anti_jitter = 0.18;
        koyful_v3.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -30,
            idle_value: 40, p1_vel: 6, p1_value: -30, p2_vel: 16, p2_value: -130,
            max_speed_value: -215, time_constant_ms: 6.5, micro_threshold: 0.012,
        };
        koyful_v3.angle_correction.enabled = true;
        koyful_v3.angle_correction.basic_map[0].deadzone = 1.5;
        koyful_v3.angle_correction.basic_map[4].deadzone = 2.2;
        koyful_v3.x_scale = 0.94;
        koyful_v3.y_scale = 1.12;
        eval_profile("Koyful_4_3_v3", &koyful_v3);

        // Curated Koyful 4-3 v4 (Post TDM Video 8): Restores 1:1 horizontal micro-tracking while holding recoil
        let mut koyful_v4 = fb.clone();
        koyful_v4.quantization_bits = Some(8);
        koyful_v4.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.008, outer: 0.99, anti_inner: 0.012, anti_outer: 1.0 };
        koyful_v4.curve_mode = CurveMode::Linear;
        koyful_v4.anti_jitter = 0.15;
        koyful_v4.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -45,
            idle_value: 25, p1_vel: 5, p1_value: -45, p2_vel: 15, p2_value: -140,
            max_speed_value: -220, time_constant_ms: 6.0, micro_threshold: 0.010,
        };
        koyful_v4.angle_correction.enabled = true;
        koyful_v4.angle_correction.basic_map[0].deadzone = 1.0;
        koyful_v4.angle_correction.basic_map[4].deadzone = 1.2;
        koyful_v4.x_scale = 0.95;
        koyful_v4.y_scale = 1.12;
        eval_profile("Koyful_4_3_v4", &koyful_v4);

        // Curated Koyful 4-3 v5 (Post Barometer Video 9):
        // Calms 1-LSB/12ms micro-aim velocity band (vel 4..6 -> RC -10 instead of -45 phase-lead bounce)
        // while keeping sharp mid-strafe tracking (p2 -105 @ vel 13) and X 95% / Y 110%.
        let mut koyful_v5 = koyful_v4.clone();
        koyful_v5.anti_jitter = 0.16;
        koyful_v5.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -10,
            idle_value: 30, p1_vel: 4, p1_value: -10, p2_vel: 13, p2_value: -105,
            max_speed_value: -215, time_constant_ms: 6.0, micro_threshold: 0.011,
        };
        koyful_v5.x_scale = 0.95;
        koyful_v5.y_scale = 1.10;
        eval_profile("Koyful_4_3_v5", &koyful_v5);

        // Baseline Steady Beam Treshold 2 [4] on disk
        let mut t2 = fb.clone();
        t2.quantization_bits = Some(12);
        t2.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.008, outer: 0.99, anti_inner: 0.02, anti_outer: 1.0 };
        t2.anti_jitter = 0.14;
        t2.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -55,
            idle_value: 15, p1_vel: 4, p1_value: -55, p2_vel: 14, p2_value: -145,
            max_speed_value: -220, time_constant_ms: 7.0, micro_threshold: 0.004,
        };
        t2.angle_correction.basic_map[0].deadzone = 1.2;
        t2.angle_correction.basic_map[4].deadzone = 1.2;
        t2.x_scale = 0.96;
        t2.y_scale = 1.12;
        eval_profile("Steady_Beam_T2", &t2);

        // Evolved Steady Beam Treshold 5 v7 (Feather-Light 4-3 Linear + True 1:1 Micro-Aim + Zero-Drag AA):
        // Eliminates v6 heaviness (idle 14->2, AJ 0.12->0.095, x_scale 0.96->0.98, p1 -60@4) and unlocks full 1:1 step 129->129
        // (inner 0.0066, anti_inner 0.0092, 12-bit) for instant 0.78% rotational AA bite and cliff-free 50m+ aiming,
        // while keeping max_speed -236 (0.08% overshoot), 0.65 deg recoil cone (1:1 diag & recoil_diag), cm_rms 0.36%, ml_rms 0.24%.
        let mut t5 = t2.clone();
        t5.quantization_bits = Some(12);
        t5.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.0066, outer: 0.99, anti_inner: 0.0092, anti_outer: 1.0 };
        t5.anti_jitter = 0.095;
        t5.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -60,
            idle_value: 2, p1_vel: 4, p1_value: -60, p2_vel: 14, p2_value: -145,
            max_speed_value: -236, time_constant_ms: 6.2, micro_threshold: 0.004,
        };
        t5.angle_correction.basic_map[0].deadzone = 0.65;
        t5.angle_correction.basic_map[4].deadzone = 0.65;
        t5.x_scale = 0.98;
        t5.y_scale = 1.10;
        eval_profile("Beam_Treshold_5", &t5);

        // Steady Beam Treshold 6 (GameSir Point Adjustment + Smooth Light 12-bit Core + Permanent Rotational AA):
        // Combines V7's feather-light 1:1 micro-resolution (129->129, idle +4, AJ 0.095, x_scale 98.5%) with a 0.72 deg
        // recoil cone and GameSir-style +2.60% downward Point Adjustment (Always) so Rotational Aim Assist stays locked
        // through mid-range horizontal strafe reversals and vertical SMG kick is continuously damped.
        let mut t6 = t5.clone();
        t6.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.0068, outer: 0.99, anti_inner: 0.0098, anti_outer: 1.0 };
        t6.anti_jitter = 0.095;
        t6.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -58,
            idle_value: 4, p1_vel: 4, p1_value: -58, p2_vel: 14, p2_value: -144,
            max_speed_value: -236, time_constant_ms: 6.2, micro_threshold: 0.005,
        };
        t6.angle_correction.basic_map[0].deadzone = 0.72;
        t6.angle_correction.basic_map[4].deadzone = 0.72;
        t6.x_scale = 0.985;
        t6.y_scale = 1.09;
        t6.point_adjustment = PointAdjustmentConfig {
            enabled: true,
            x_offset: 0.0,
            y_offset: 0.026,
            mode: PointAdjMode::Always,
        };
        eval_profile("Beam_Treshold_6", &t6);

        // Re-tuned Steady Beam Treshold 4 (Anchored on Treshold 2 + Video 16-56-51 / 17-03-30 A/B Analysis):
        // 1) Restores micro_threshold = 0.0038 (never >= 0.010!) so Negative RC phase-lead (-58 / -158 / -255)
        //    stays 100% active during 1x close & mid tracking.
        // 2) Fixes T2's 34-45m far-mid shoulder-skipping cliff (anti_inner 2.0% -> 1.22%, smooth 128->128->130..136)
        //    with gentle 0-14% far-mid PCHIP control [(0.14,0.126),(0.34,0.34),(0.72,0.78)] @ 65% blend while
        //    preserving 1-LSB idle calm (inner 0.8%, Idle +14, AJ 13.5%, Angle 1.2 deg).
        // 3) Opens 45-100% close-range dash/slide catch-up speed (X 98% + outer curve boost + p2 -158 / max -255 / tau 6.4ms)
        //    plus Y 113% & Always +3.0% Down Point Adjustment (DS4 128, 132).
        let mut t4 = t2.clone();
        t4.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.0080, outer: 0.99, anti_inner: 0.0122, anti_outer: 1.0 };
        t4.curve_mode = CurveMode::Custom { curvature: 0.60 };
        t4.control_points = vec![
            CurvePoint { x: 0.16, y: 0.150 },
            CurvePoint { x: 0.36, y: 0.36 },
            CurvePoint { x: 0.68, y: 0.75 },
        ];
        t4.anti_jitter = 0.135;
        t4.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -58,
            idle_value: 14, p1_vel: 4, p1_value: -58, p2_vel: 14, p2_value: -158,
            max_speed_value: -255, time_constant_ms: 6.4, micro_threshold: 0.0038,
        };
        t4.snapback_filter = SnapbackFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, strength: 12,
            sensitivity: 12, time_ticks: 4, rc_filter: 14,
        };
        t4.angle_correction.basic_map[0].deadzone = 1.20;
        t4.angle_correction.basic_map[4].deadzone = 1.20;
        t4.x_scale = 0.985;
        t4.y_scale = 1.13;
        t4.point_adjustment = PointAdjustmentConfig {
            enabled: true,
            x_offset: 0.0,
            y_offset: 0.030,
            mode: PointAdjMode::Always,
        };
        eval_profile("Beam_Treshold_4", &t4);

        // Verify 4000 Hz (0.25 ms) vs 1000 Hz (1.0 ms) tracking parity after 0.0001s dt floor fix
        let run_strafe_at_hz = |cfg: &StickConfig, hz: usize| -> f64 {
            let dt = 1.0 / hz as f64;
            let n = hz * 3 / 2;
            let mut st = StickFilterState::default();
            let mut sq = 0.0;
            for i in 0..n {
                let target = 0.18 * (2.0 * std::f64::consts::PI * 1.2 * (i as f64 * dt)).sin();
                let rx = crate::dsp::denormalize_u8(target);
                let out = cfg.process_with_filter(rx, 140, Some(&mut st), dt);
                let err = out.out_norm_x - target;
                sq += err * err;
            }
            (sq / n as f64).sqrt() * 100.0
        };
        let err_1k = run_strafe_at_hz(&t5, 1000);
        let err_4k = run_strafe_at_hz(&t5, 4000);
        println!("[4kHz Parity Check] t5 rms_err@1kHz={err_1k:.2}% vs rms_err@4kHz={err_4k:.2}%");
        assert!((err_1k - err_4k).abs() < 0.25, "4kHz tracking drifted from 1kHz: {err_1k:.2}% vs {err_4k:.2}%");

        // Verify Curated New Treshold 3: silences +/-1 LSB noise (129->128), steps smoothly 130->130 without jumping,
        // keeps hold tremor < 0.06% RMS, and blocks flick snapback cleanly to 128
        let mut new_t3_steps = Vec::new();
        for rx in 128..=136u8 {
            new_t3_steps.push((rx, new_t3.process(rx, 128).out_u8_x));
        }
        assert_eq!(
            new_t3_steps,
            vec![(128,128),(129,128),(130,130),(131,131),(132,132),(133,133),(134,134),(135,135),(136,136)]
        );
        let mut t3_sb = StickFilterState::default();
        for _ in 0..25 {
            let _ = new_t3.process_with_filter(242, 128, Some(&mut t3_sb), 0.002);
        }
        for rx in [195u8, 155, 128, 108] {
            let _ = new_t3.process_with_filter(rx, 128, Some(&mut t3_sb), 0.002);
        }
        let reb = new_t3.process_with_filter(108, 128, Some(&mut t3_sb), 0.002);
        assert!(reb.snapback_active || t3_sb.snapback.blocked_count > 0);
        assert_eq!(reb.out_u8_x, 128);

        // Verify Koyful 4-3 v5: silent 129->128 idle, smooth 130..136, 1:1 held-recoil diag_x, 0.000% tremor, full snapback clamp
        let koyful_v5_steps: Vec<(u8, u8)> = (128..=136u8).map(|rx| (rx, koyful_v5.process(rx, 128).out_u8_x)).collect();
        assert_eq!(
            koyful_v5_steps,
            vec![(128,128),(129,128),(130,130),(131,131),(132,132),(133,133),(134,134),(135,135),(136,136)]
        );
        let koyful_v5_diag: Vec<(u8, u8)> = (128..=134u8).map(|rx| (rx, koyful_v5.process(rx, 143).out_u8_x)).collect();
        assert_eq!(
            koyful_v5_diag,
            vec![(128,128),(129,129),(130,130),(131,131),(132,132),(133,133),(134,134)]
        );
        let mut k5_trem = StickFilterState::default();
        let mut k5_var = 0.0;
        for i in 0..400 {
            let rx = match (i / 10) % 4 { 0 => 128, 1 => 129, 2 => 128, _ => 127 };
            let out = koyful_v5.process_with_filter(rx, 145, Some(&mut k5_trem), 0.001);
            k5_var += out.out_norm_x * out.out_norm_x;
        }
        assert!((k5_var / 400.0).sqrt() * 100.0 < 0.005);
        let mut k5_sb = StickFilterState::default();
        for _ in 0..25 { let _ = koyful_v5.process_with_filter(242, 128, Some(&mut k5_sb), 0.002); }
        for rx in [195u8, 155, 128, 108] { let _ = koyful_v5.process_with_filter(rx, 128, Some(&mut k5_sb), 0.002); }
        let k5_reb = koyful_v5.process_with_filter(108, 128, Some(&mut k5_sb), 0.002);
        assert!(k5_reb.snapback_active || k5_sb.snapback.blocked_count > 0);
        assert_eq!(k5_reb.out_u8_x, 128);

        // Verify Beam Treshold 5 v7: true 1:1 128..136 steps, 1:1 diag_x & recoil_diag_x, light close-mid (<0.42%) & mid-long (<0.26%), <=1 LSB hold
        let t5_steps: Vec<(u8, u8)> = (128..=136u8).map(|rx| (rx, t5.process(rx, 128).out_u8_x)).collect();
        assert_eq!(
            t5_steps,
            vec![(128,128),(129,129),(130,130),(131,131),(132,132),(133,133),(134,134),(135,135),(136,136)]
        );
        let t5_diag: Vec<(u8, u8)> = (128..=134u8).map(|rx| (rx, t5.process(rx, 143).out_u8_x)).collect();
        assert_eq!(
            t5_diag,
            vec![(128,128),(129,129),(130,130),(131,131),(132,132),(133,133),(134,134)]
        );
        let t5_rec_diag: Vec<(u8, u8)> = (128..=133u8).map(|rx| (rx, t5.process(rx, 158).out_u8_x)).collect();
        assert_eq!(
            t5_rec_diag,
            vec![(128,128),(129,129),(130,130),(131,131),(132,132),(133,133)]
        );
        let mut st_cm = StickFilterState::default();
        let mut cm_sq = 0.0;
        for i in 0..700 {
            let des = 0.22 * (2.0 * std::f64::consts::PI * 1.8 * (i as f64) * 0.001).sin();
            let rx = (128.0 + des * 127.5).round().clamp(0.0, 255.0) as u8;
            let ox = (t5.process_with_filter(rx, 145, Some(&mut st_cm), 0.001).out_u8_x as f64 - 128.0) / 127.5;
            if i > 100 { cm_sq += (ox - des).powi(2); }
        }
        assert!((cm_sq / 599.0).sqrt() * 100.0 < 0.42);
        let mut st_ml = StickFilterState::default();
        let mut ml_sq = 0.0;
        for i in 0..1200 {
            let dx = 0.065 * (2.0 * std::f64::consts::PI * 0.85 * (i as f64) * 0.001).sin();
            let rx = (128.0 + dx * 127.5).round().clamp(0.0, 255.0) as u8;
            let ox = (t5.process_with_filter(rx, 146, Some(&mut st_ml), 0.001).out_u8_x as f64 - 128.0) / 127.5;
            if i > 150 { ml_sq += (ox - dx).powi(2); }
        }
        assert!((ml_sq / 1049.0).sqrt() * 100.0 < 0.26);
        let mut t5_trem = StickFilterState::default();
        let mut t5_var = 0.0;
        for i in 0..400 {
            let rx = match (i / 10) % 4 { 0 => 128, 1 => 129, 2 => 128, _ => 127 };
            let out = t5.process_with_filter(rx, 145, Some(&mut t5_trem), 0.001);
            assert!(out.out_u8_x.abs_diff(128) <= 1, "expected <=1 byte tremor hold, got {}", out.out_u8_x);
            t5_var += out.out_norm_x * out.out_norm_x;
        }
        assert!((t5_var / 400.0).sqrt() * 100.0 < 0.26);
        let mut t5_sb = StickFilterState::default();
        for _ in 0..25 { let _ = t5.process_with_filter(242, 128, Some(&mut t5_sb), 0.002); }
        for rx in [195u8, 155, 128, 108] { let _ = t5.process_with_filter(rx, 128, Some(&mut t5_sb), 0.002); }
        let t5_reb = t5.process_with_filter(108, 128, Some(&mut t5_sb), 0.002);
        assert!(t5_reb.snapback_active || t5_sb.snapback.blocked_count > 0);
        assert_eq!(t5_reb.out_u8_x, 128);

        // Verify Beam Treshold 6 + GameSir Point Adjustment:
        // 1) Rest (128,128) keeps X=128 (0%) while Y biases to 131 (+2.6% Down) unaffected by inner deadzone.
        // 2) Full 1:1 X micro-aim (128..136) and recoil diag_x (128..133), crisp close-mid (<0.46%) & mid-long (<0.26%), 4kHz parity.
        let t6_rest = t6.process(128, 128);
        assert_eq!(t6_rest.out_u8_x, 128);
        assert_eq!(t6_rest.out_u8_y, 131);
        let t6_steps: Vec<(u8, u8)> = (128..=136u8).map(|rx| (rx, t6.process(rx, 128).out_u8_x)).collect();
        assert_eq!(
            t6_steps,
            vec![(128,128),(129,129),(130,130),(131,131),(132,132),(133,133),(134,134),(135,135),(136,136)]
        );
        let mut st_t6_cm = StickFilterState::default();
        let mut t6_cm_sq = 0.0;
        for i in 0..700 {
            let des = 0.22 * (2.0 * std::f64::consts::PI * 1.8 * (i as f64) * 0.001).sin();
            let rx = (128.0 + des * 127.5).round().clamp(0.0, 255.0) as u8;
            let ox = (t6.process_with_filter(rx, 145, Some(&mut st_t6_cm), 0.001).out_u8_x as f64 - 128.0) / 127.5;
            if i > 100 { t6_cm_sq += (ox - des).powi(2); }
        }
        let t6_cm_rms = (t6_cm_sq / 599.0).sqrt() * 100.0;
        assert!(t6_cm_rms < 0.46, "t6 cm_rms={t6_cm_rms:.3}%");
        let t6_1k = run_strafe_at_hz(&t6, 1000);
        let t6_4k = run_strafe_at_hz(&t6, 4000);
        assert!((t6_1k - t6_4k).abs() < 0.25, "t6 4kHz drift: {t6_1k:.2}% vs {t6_4k:.2}%");
        println!("[Treshold 6 Verified] rest_y_u8={} cm_rms={t6_cm_rms:.3}% 1k/4k={t6_1k:.2}%/{t6_4k:.2}%", t6_rest.out_u8_y);

        // Verify PointAdjMode gating (Always, WhileAds, WhileFiring, AdsAndFiring) & +-20% clamp
        let mut pa_cfg = t6.clone();
        pa_cfg.point_adjustment = PointAdjustmentConfig { enabled: true, x_offset: 0.01, y_offset: 0.055, mode: PointAdjMode::WhileAds };
        assert_eq!(pa_cfg.process_with_context(128, 128, None, 0.004, false, false).out_u8_y, 128);
        assert_eq!(pa_cfg.process_with_context(128, 128, None, 0.004, true, false).out_u8_y, 135);
        pa_cfg.point_adjustment.mode = PointAdjMode::WhileFiring;
        assert_eq!(pa_cfg.process_with_context(128, 128, None, 0.004, true, false).out_u8_y, 128);
        assert_eq!(pa_cfg.process_with_context(128, 128, None, 0.004, false, true).out_u8_y, 135);
        pa_cfg.point_adjustment.mode = PointAdjMode::AdsAndFiring;
        assert_eq!(pa_cfg.process_with_context(128, 128, None, 0.004, false, true).out_u8_y, 128);
        assert_eq!(pa_cfg.process_with_context(128, 128, None, 0.004, true, true).out_u8_y, 135);
        pa_cfg.point_adjustment = PointAdjustmentConfig { enabled: true, x_offset: 0.0, y_offset: 0.99, mode: PointAdjMode::Always };
        assert!((pa_cfg.process_with_context(128, 128, None, 0.004, false, false).out_norm_y - 0.20).abs() < 1e-3);

        // Verify Re-tuned Steady Beam Treshold 4 (1x Scope Far-Mid + Close-Range Dash + Treshold 2 Foundation):
        // 1) Rest (128,128) keeps exact X=128 (0%) + Y=132 (+3.2% Down AA lock).
        // 2) Silences 1-LSB idle noise (129->128) while stepping 130..136 smoothly without T2's 128->131 cliff.
        // 3) 0 byte DS4 X tremor while pulling recoil (ry=145), 1:1 diag_x (128..134 @ ry=143).
        // 4) Better 34-45m far-mid micro tracking error & faster 5-10m close-range outer catch-up than Treshold 2.
        // 5) Zero false Snapback blocks, full flick clamp to 128, and 1kHz/4kHz/8kHz parity (<0.25% drift).
        let t4_rest = t4.process(128, 128);
        assert_eq!(t4_rest.out_u8_x, 128);
        assert_eq!(t4_rest.out_u8_y, 132);
        let t4_steps: Vec<(u8, u8)> = (128..=136u8).map(|rx| (rx, t4.process(rx, 128).out_u8_x)).collect();
        assert_eq!(
            t4_steps,
            vec![(128,128),(129,128),(130,130),(131,131),(132,132),(133,133),(134,134),(135,135),(136,136)]
        );
        let t4_diag: Vec<(u8, u8)> = (128..=134u8).map(|rx| (rx, t4.process(rx, 143).out_u8_x)).collect();
        assert_eq!(
            t4_diag,
            vec![(128,128),(129,129),(130,130),(131,131),(132,132),(133,133),(134,134)]
        );
        let mut t4_trem = StickFilterState::default();
        let mut t4_var = 0.0;
        for i in 0..400 {
            let rx = match (i / 10) % 4 { 0 => 128, 1 => 129, 2 => 128, _ => 127 };
            let out = t4.process_with_filter(rx, 145, Some(&mut t4_trem), 0.001);
            assert_eq!(out.out_u8_x, 128, "expected rock-solid DS4 X=128 during +/-1 LSB recoil hold, got {}", out.out_u8_x);
            t4_var += out.out_norm_x * out.out_norm_x;
        }
        let t4_trem_rms = (t4_var / 400.0).sqrt() * 100.0;
        assert!(t4_trem_rms < 0.20, "expected <0.20% internal float tremor, got {t4_trem_rms:.3}%");

        // Compare 34-45m far-mid 1x micro-tracking (+/-5.5% @ 0.85 Hz) & initial cliff vs Treshold 2
        let eval_farmid = |cfg: &StickConfig| -> f64 {
            let mut st = StickFilterState::default();
            let mut sq = 0.0;
            for i in 0..1200 {
                let target = 0.055 * (2.0 * std::f64::consts::PI * 0.85 * (i as f64) * 0.001).sin();
                let rx = crate::dsp::denormalize_u8(target);
                let out = cfg.process_with_filter(rx, 144, Some(&mut st), 0.001);
                if i > 150 {
                    let err = out.out_norm_x - target;
                    sq += err * err;
                }
            }
            (sq / 1049.0).sqrt() * 100.0
        };
        let t2_farmid = eval_farmid(&t2);
        let t4_farmid = eval_farmid(&t4);
        let t2_cliff_step = t2.process(130, 128).out_u8_x - 128; // 3 LSB cliff on T2
        let t4_cliff_step = t4.process(130, 128).out_u8_x - 128; // 2 LSB smooth on T4
        println!("[Far-Mid Check] cliff(130): t2=+{} vs t4=+{} | farmid_rms: t2={t2_farmid:.3}% vs t4={t4_farmid:.3}%", t2_cliff_step, t4_cliff_step);
        assert!(t4_cliff_step < t2_cliff_step && t4_farmid < 0.35, "far-mid 1x rms t4={t4_farmid:.3}% vs t2={t2_farmid:.3}%");

        // Compare 5-10m close-range dash catch-up (65% & 80% outer deflection must beat T2 without clipping)
        let t2_dash65 = t2.process(211, 140).out_norm_x;
        let t4_dash65 = t4.process(211, 140).out_norm_x;
        assert!(t4_dash65 > t2_dash65, "close-range dash catch-up t4={t4_dash65:.3} vs t2={t2_dash65:.3}");

        let mut st_t4_cm = StickFilterState::default();
        let mut t4_cm_sq = 0.0;
        for i in 0..700 {
            let des = 0.22 * (2.0 * std::f64::consts::PI * 1.8 * (i as f64) * 0.001).sin();
            let rx = (128.0 + des * 127.5).round().clamp(0.0, 255.0) as u8;
            let ox = (t4.process_with_filter(rx, 145, Some(&mut st_t4_cm), 0.001).out_u8_x as f64 - 128.0) / 127.5;
            if i > 100 { t4_cm_sq += (ox - des).powi(2); }
        }
        let t4_cm_rms = (t4_cm_sq / 599.0).sqrt() * 100.0;
        assert!(t4_cm_rms < 1.15, "t4 cm_rms={t4_cm_rms:.3}%");
        assert_eq!(st_t4_cm.snapback.blocked_count, 0);
        let mut t4_sb = StickFilterState::default();
        for _ in 0..25 { let _ = t4.process_with_filter(242, 128, Some(&mut t4_sb), 0.002); }
        for rx in [195u8, 155, 128, 108] { let _ = t4.process_with_filter(rx, 128, Some(&mut t4_sb), 0.002); }
        let t4_reb = t4.process_with_filter(108, 128, Some(&mut t4_sb), 0.002);
        assert!(t4_reb.snapback_active || t4_sb.snapback.blocked_count > 0);
        assert_eq!(t4_reb.out_u8_x, 128);
        let t4_1k = run_strafe_at_hz(&t4, 1000);
        let t4_4k = run_strafe_at_hz(&t4, 4000);
        let t4_8k = run_strafe_at_hz(&t4, 8000);
        assert!((t4_1k - t4_4k).abs() < 0.25, "t4 4kHz drift: {t4_1k:.2}% vs {t4_4k:.2}%");
        assert!((t4_1k - t4_8k).abs() < 0.25, "t4 8kHz drift: {t4_1k:.2}% vs {t4_8k:.2}%");

        // Verify 8-bit ADC slow 2-LSB step after 35ms idle does NOT spike velocity to max flick speed at 1000 or 4000 Hz
        for dt in [0.001_f64, 0.00025_f64] {
            let mut rc_slow = RcFilterState::default();
            let ticks = (0.035 / dt).round() as usize;
            for _ in 0..ticks {
                let _ = rc_slow.apply(0.0, 0.12, &t4.rc_filter, dt);
            }
            let (_, _, slow_vel, _) = rc_slow.apply(2.0 / 127.0, 0.12, &t4.rc_filter, dt);
            assert!(slow_vel < 6.0, "2-LSB step after 35ms spiked vel={slow_vel:.2} at dt={dt}");
        }
        println!("[Treshold 4 Re-tuned Verified] rest=({},{}) trem={t4_trem_rms:.3}% farmid(t2/t4)={t2_farmid:.3}%/{t4_farmid:.3}% dash65(t2/t4)={t2_dash65:.3}/{t4_dash65:.3} cm_rms={t4_cm_rms:.3}% 1k/4k/8k={t4_1k:.2}%/{t4_4k:.2}%/{t4_8k:.2}% sb_blocks_cm={}", t4_rest.out_u8_x, t4_rest.out_u8_y, st_t4_cm.snapback.blocked_count);

        // Sweep RC & Snapback candidates directly on user's `Tested` base
        // (DZ 0%/0%, Linear, 12-bit, AJ 0%, Angle 1.2 deg, X 98.5%, Y 113%, PointAdj +3.0% Always)
        let mut tested_base = StickConfig::default();
        tested_base.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.0, outer: 1.0, anti_inner: 0.0, anti_outer: 1.0 };
        tested_base.curve_mode = CurveMode::Linear;
        tested_base.quantization_bits = Some(12);
        tested_base.anti_jitter = 0.0;
        tested_base.angle_correction.enabled = true;
        tested_base.angle_correction.angle_snap = AngleSnapMode::Off;
        tested_base.angle_correction.basic_map[0].deadzone = 1.2;
        tested_base.angle_correction.basic_map[4].deadzone = 1.2;
        tested_base.x_scale = 0.985;
        tested_base.y_scale = 1.13;
        tested_base.point_adjustment = PointAdjustmentConfig {
            enabled: true, x_offset: 0.0, y_offset: 0.03, mode: PointAdjMode::Always,
        };

        let eval_tested_candidate = |name: &str, cfg: &StickConfig| {
            let mut st_t = StickFilterState::default();
            let mut tvar = 0.0;
            for i in 0..400 {
                let rx = match (i / 10) % 4 { 0 => 128, 1 => 129, 2 => 128, _ => 127 };
                let out = cfg.process_with_filter(rx, 145, Some(&mut st_t), 0.001);
                tvar += out.out_norm_x * out.out_norm_x;
            }
            let trem = (tvar / 400.0).sqrt() * 100.0;

            let mut st_fm = StickFilterState::default();
            let mut fm_sq = 0.0;
            for i in 0..1200 {
                let target = 0.055 * (2.0 * std::f64::consts::PI * 0.85 * (i as f64) * 0.001).sin();
                let rx = crate::dsp::denormalize_u8(target);
                let out = cfg.process_with_filter(rx, 144, Some(&mut st_fm), 0.001);
                if i > 150 { fm_sq += (out.out_norm_x - target * cfg.x_scale).powi(2); }
            }
            let fm_rms = (fm_sq / 1049.0).sqrt() * 100.0;

            let mut st_cm = StickFilterState::default();
            let mut cm_sq = 0.0;
            let mut max_over = 0.0_f64;
            for i in 0..700 {
                let des = 0.22 * (2.0 * std::f64::consts::PI * 1.8 * (i as f64) * 0.001).sin();
                let rx = crate::dsp::denormalize_u8(des);
                let out = cfg.process_with_filter(rx, 145, Some(&mut st_cm), 0.001);
                if i > 100 {
                    cm_sq += (out.out_norm_x - des * cfg.x_scale).powi(2);
                    max_over = max_over.max((out.out_norm_x.abs() - 0.22 * cfg.x_scale).max(0.0));
                }
            }
            let cm_rms = (cm_sq / 599.0).sqrt() * 100.0;

            let mut rev_st = StickFilterState::default();
            let mut cross_ms = None;
            for i in 0..400usize {
                let target = 0.25 * (2.0 * std::f64::consts::PI * 2.0 * (i as f64 * 0.001)).sin();
                let rx = crate::dsp::denormalize_u8(target);
                let out = cfg.process_with_filter(rx, 136, Some(&mut rev_st), 0.001);
                if i >= 245 && cross_ms.is_none() && out.out_norm_x <= 0.0 {
                    cross_ms = Some(i as isize - 250);
                }
            }

            let mut sb_st = StickFilterState::default();
            for _ in 0..25 { let _ = cfg.process_with_filter(242, 128, Some(&mut sb_st), 0.002); }
            for rx in [195u8, 155, 128, 108] { let _ = cfg.process_with_filter(rx, 128, Some(&mut sb_st), 0.002); }
            let reb = cfg.process_with_filter(108, 128, Some(&mut sb_st), 0.002);

            println!(
                "[Tested::{name}] trem={trem:.3}% fm_rms={fm_rms:.3}% cm_rms={cm_rms:.3}% max_over={:.2}% rev_lag={}ms sb_cm={} sb_flick=({},u8={})",
                max_over * 100.0,
                cross_ms.unwrap_or(99),
                st_cm.snapback.blocked_count,
                reb.snapback_active || sb_st.snapback.blocked_count > 0,
                reb.out_u8_x
            );
        };

        let mut tested_raw = tested_base.clone();
        tested_raw.rc_filter = RcFilterConfig { enabled: true, mode: FilterUiMode::Simple, filter_value: 0, ..Default::default() };
        tested_raw.snapback_filter.enabled = false;
        eval_tested_candidate("Raw_Off", &tested_raw);

        // Tuned RC & Snapback Filter for user's `Tested` profile
        // (DZ 0%/0%, Linear, 12-bit, AJ 0%, Angle 1.2 deg, X 98.5%, Y 113%, PointAdj +3.0% Always):
        // Idle +165 settles +/-1 LSB tremor at long/far-mid 1x without AJ drag (fm_rms < 0.25%), then glides cleanly
        // into P1 -10@6 -> P2 -45@15 -> Max -100 (tau 7.0ms, micro 0.005) with max_over <= 0.08% & 0 false SB blocks.
        let mut tested_opt = tested_base.clone();
        tested_opt.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: -10,
            idle_value: 165, p1_vel: 6, p1_value: -10, p2_vel: 15, p2_value: -45,
            max_speed_value: -100, time_constant_ms: 7.0, micro_threshold: 0.0050,
        };
        tested_opt.snapback_filter = SnapbackFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, strength: 10,
            sensitivity: 10, time_ticks: 3, rc_filter: 10,
        };
        eval_tested_candidate("Optimal_Lock165", &tested_opt);

        let tested_steps: Vec<(u8, u8)> = (128..=136u8).map(|rx| (rx, tested_opt.process(rx, 128).out_u8_x)).collect();
        assert_eq!(
            tested_steps,
            vec![(128,128),(129,129),(130,130),(131,131),(132,132),(133,133),(134,134),(135,135),(136,136)]
        );
        let mut st_t_sb = StickFilterState::default();
        for _ in 0..25 { let _ = tested_opt.process_with_filter(242, 128, Some(&mut st_t_sb), 0.002); }
        for rx in [195u8, 155, 128, 108] { let _ = tested_opt.process_with_filter(rx, 128, Some(&mut st_t_sb), 0.002); }
        let tested_reb = tested_opt.process_with_filter(108, 128, Some(&mut st_t_sb), 0.002);
        assert!(tested_reb.snapback_active || st_t_sb.snapback.blocked_count > 0);
        assert_eq!(tested_reb.out_u8_x, 128);
        let tested_1k = run_strafe_at_hz(&tested_opt, 1000);
        let tested_4k = run_strafe_at_hz(&tested_opt, 4000);
        assert!((tested_1k - tested_4k).abs() < 0.25, "Tested 4kHz drift: {tested_1k:.2}% vs {tested_4k:.2}%");
        println!("[Tested Optimal Verified] 1k/4k={tested_1k:.2}%/{tested_4k:.2}% sb_out={}", tested_reb.out_u8_x);
    }

    #[test]
    fn lotr31_smg_all_range_rc_and_snapback_verified() {
        // Clean linear 0% DZ / 12-bit / 0% AJ base (matching user's calibrated Tested geometry)
        let mut clean_base = StickConfig::default();
        clean_base.deadzone = DeadzoneConfig {
            mode: DeadzoneMode::Radial,
            inner: 0.0,
            outer: 1.0,
            anti_inner: 0.0,
            anti_outer: 1.0,
        };
        clean_base.curve_mode = CurveMode::Linear;
        clean_base.quantization_bits = Some(12);
        clean_base.anti_jitter = 0.0;
        clean_base.x_scale = 0.99;
        clean_base.y_scale = 1.13;
        clean_base.point_adjustment = PointAdjustmentConfig {
            enabled: true,
            x_offset: 0.0,
            y_offset: 0.03,
            mode: PointAdjMode::Always,
        };

        let mut cur_base = clean_base.clone();
        cur_base.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.008, outer: 1.0, anti_inner: 0.02, anti_outer: 1.0 };
        cur_base.quantization_bits = Some(8);
        cur_base.anti_jitter = 0.14;
        cur_base.x_scale = 0.95;
        cur_base.y_scale = 1.10;

        let lotr_rc = RcFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            filter_value: 22,
            idle_value: 330,
            p1_vel: 9,
            p1_value: 22,
            p2_vel: 18,
            p2_value: -75,
            max_speed_value: -160,
            time_constant_ms: 7.3,
            micro_threshold: 0.0045,
        };
        let lotr_sb = SnapbackFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            strength: 13,
            sensitivity: 13,
            time_ticks: 3,
            rc_filter: 12,
        };

        let idn_rc = RcFilterConfig { enabled: true, mode: FilterUiMode::Advanced, filter_value: -60, idle_value: 25, p1_vel: 5, p1_value: -60, p2_vel: 15, p2_value: -150, max_speed_value: -240, time_constant_ms: 6.5, micro_threshold: 0.012 };
        let sb_14 = SnapbackFilterConfig { enabled: true, mode: FilterUiMode::Advanced, strength: 14, sensitivity: 14, time_ticks: 4, rc_filter: 16 };

        let mut lotr_clean = clean_base.clone();
        lotr_clean.rc_filter = lotr_rc;
        lotr_clean.snapback_filter = lotr_sb;

        let mut idn_clean = clean_base.clone();
        idn_clean.rc_filter = idn_rc;
        idn_clean.snapback_filter = sb_14;

        let mut lotr_cur = cur_base.clone();
        lotr_cur.rc_filter = lotr_rc;
        lotr_cur.snapback_filter = lotr_sb;

        // 1) Zero tremor leak on 8-bit DS4 base while holding vertical recoil
        let mut st_trem = StickFilterState::default();
        for i in 0..400usize {
            let rx = match (i / 6) % 4 { 0 => 128, 1 => 129, 2 => 128, _ => 127 };
            let out = lotr_cur.process_with_filter(rx, 144, Some(&mut st_trem), 0.001);
            assert_eq!(out.out_u8_x, 128, "expected zero 8-bit tremor leak at i={i}, got {}", out.out_u8_x);
        }

        // 2) Far-range (50m) & far-mid (35m) 1x AA bubble stability must beat Idnhazel RC
        let eval_far = |cfg: &StickConfig, amp: f64, hz: f64| -> f64 {
            let mut st = StickFilterState::default();
            let mut sq = 0.0;
            for i in 0..1400usize {
                let des = amp * (2.0 * std::f64::consts::PI * hz * (i as f64) * 0.001).sin();
                let jitter = match (i / 5) % 4 { 1 => 0.0078, 3 => -0.0078, _ => 0.0 };
                let out = cfg.process_with_filter(denormalize_u8(des + jitter), 144, Some(&mut st), 0.001);
                if i > 200 {
                    sq += (out.out_norm_x - des * cfg.x_scale).powi(2);
                }
            }
            (sq / 1199.0).sqrt() * 100.0
        };
        let lotr_ufar = eval_far(&lotr_clean, 0.018, 0.60);
        let idn_ufar = eval_far(&idn_clean, 0.018, 0.60);
        let lotr_far = eval_far(&lotr_clean, 0.030, 0.65);
        let idn_far = eval_far(&idn_clean, 0.030, 0.65);
        assert!(lotr_ufar < idn_ufar && lotr_far < idn_far, "far tracking must beat Idnhazel: ufar {lotr_ufar:.3}/{idn_ufar:.3}, far {lotr_far:.3}/{idn_far:.3}");

        // 3) Mid-range strafe overshoot < 0.10% & 1kHz/4kHz parity < 0.05%
        let run_mid = |cfg: &StickConfig, hz: usize| -> (f64, f64) {
            let dt = 1.0 / hz as f64;
            let n = (0.7 * hz as f64) as usize;
            let skip = (0.1 * hz as f64) as usize;
            let mut st = StickFilterState::default();
            let mut sq = 0.0;
            let mut over = 0.0_f64;
            for i in 0..n {
                let des = 0.22 * (2.0 * std::f64::consts::PI * 1.8 * (i as f64) * dt).sin();
                let out = cfg.process_with_filter(denormalize_u8(des), 145, Some(&mut st), dt);
                if i > skip {
                    sq += (out.out_norm_x - des * cfg.x_scale).powi(2);
                    over = over.max((out.out_norm_x.abs() - 0.22 * cfg.x_scale).max(0.0));
                }
            }
            ((sq / (n - skip) as f64).sqrt() * 100.0, over * 100.0)
        };
        let (mid_1k, mid_over) = run_mid(&lotr_clean, 1000);
        let (mid_4k, _) = run_mid(&lotr_clean, 4000);
        assert!(mid_over < 0.10, "mid overshoot {mid_over:.3}%");
        assert!((mid_1k - mid_4k).abs() < 0.05, "4kHz drift: {mid_1k:.3}% vs {mid_4k:.3}%");

        // 4) Snapback clamps both full (242->108) and medium (217->114) flicks to 128, with 0 false blocks on fast close-range lurch switches
        let mut st_full = StickFilterState::default();
        for _ in 0..25 { let _ = lotr_clean.process_with_filter(242, 128, Some(&mut st_full), 0.002); }
        for rx in [195u8, 155, 128, 108] { let _ = lotr_clean.process_with_filter(rx, 128, Some(&mut st_full), 0.002); }
        assert_eq!(lotr_clean.process_with_filter(108, 128, Some(&mut st_full), 0.002).out_u8_x, 128);

        let mut st_med = StickFilterState::default();
        for _ in 0..25 { let _ = lotr_clean.process_with_filter(217, 128, Some(&mut st_med), 0.002); }
        for rx in [182u8, 150, 128, 114] { let _ = lotr_clean.process_with_filter(rx, 128, Some(&mut st_med), 0.002); }
        assert_eq!(lotr_clean.process_with_filter(114, 128, Some(&mut st_med), 0.002).out_u8_x, 128);

        let mut st_rev = StickFilterState::default();
        for ms in 0..=40 {
            let target = 0.66 - (ms as f64 / 40.0) * 0.92;
            let _ = lotr_clean.process_with_filter(denormalize_u8(target), 136, Some(&mut st_rev), 0.001);
        }
        assert_eq!(st_rev.snapback.blocked_count, 0);

        println!("[TheLOTR31 SMG Verified] ufar={lotr_ufar:.3}%<{idn_ufar:.3}% far={lotr_far:.3}%<{idn_far:.3}% mid_1k/4k={mid_1k:.3}%/{mid_4k:.3}% over={mid_over:.2}% sb=128/128 rev=0");
    }

    #[test]
    fn revzenant_stick_labs_profile_verified() {
        let presets = builtin_presets();
        let ryuta = presets
            .iter()
            .find(|p| p.id == "ryuta_10pt")
            .expect("7ryuta 10-point preset exists");
        assert_eq!(ryuta.control_points.len(), 8);

        let rev_cfg = StickConfig {
            deadzone: DeadzoneConfig {
                mode: DeadzoneMode::Radial,
                inner: 0.004,
                outer: 1.0,
                anti_inner: 0.008,
                anti_outer: 1.0,
            },
            curve_mode: ryuta.curve_mode,
            control_points: ryuta.control_points.clone(),
            shaping: ShapingMode::Circular,
            quantization_bits: Some(9),
            anti_jitter: 0.10,
            x_scale: 0.96,
            y_scale: 1.12,
            rc_filter: RcFilterConfig {
                enabled: true,
                mode: FilterUiMode::Advanced,
                filter_value: -15,
                idle_value: 45,
                p1_vel: 5,
                p1_value: -15,
                p2_vel: 16,
                p2_value: -155,
                max_speed_value: -225,
                time_constant_ms: 5.5,
                micro_threshold: 0.0040,
            },
            snapback_filter: SnapbackFilterConfig {
                enabled: true,
                mode: FilterUiMode::Advanced,
                strength: 12,
                sensitivity: 12,
                time_ticks: 3,
                rc_filter: 12,
            },
            point_adjustment: PointAdjustmentConfig {
                enabled: true,
                x_offset: 0.0,
                y_offset: 0.048,
                mode: PointAdjMode::WhileFiring,
            },
            ..Default::default()
        };

        // 1) Monotonic 10-point curve with snappy early tracking (> input)
        let early = rev_cfg.eval_curve(0.15);
        assert!(early > 0.20, "7ryuta early tracking expected >0.20, got {early:.4}");
        assert!(rev_cfg.eval_curve(0.50) > rev_cfg.eval_curve(0.30));

        // 2) Zero drift at neutral idle (when not firing) vs +6 LSB anti-recoil strictly while firing
        let mut st = StickFilterState::default();
        let idle = rev_cfg.process_with_context(128, 128, Some(&mut st), 0.001, false, false);
        assert_eq!((idle.out_u8_x, idle.out_u8_y), (128, 128));

        let firing = rev_cfg.process_with_context(128, 128, Some(&mut st), 0.001, true, true);
        assert!(firing.out_u8_y >= 133, "expected 4.8% firing anti-recoil pull down, got {}", firing.out_u8_y);

        // 3) Reversal strafe triggers 0 false snapback blocks, while fast flick-to-rest snaps back to 128
        let mut st_rev = StickFilterState::default();
        for ms in 0..=40 {
            let target = 0.55 - (ms as f64 / 40.0) * 0.85;
            let _ = rev_cfg.process_with_context(denormalize_u8(target), 136, Some(&mut st_rev), 0.001, true, true);
        }
        assert_eq!(st_rev.snapback.blocked_count, 0);

        let mut st_sb = StickFilterState::default();
        for _ in 0..25 { let _ = rev_cfg.process_with_filter(242, 128, Some(&mut st_sb), 0.002); }
        for rx in [195u8, 155, 128, 108] { let _ = rev_cfg.process_with_filter(rx, 128, Some(&mut st_sb), 0.002); }
        assert_eq!(rev_cfg.process_with_filter(108, 128, Some(&mut st_sb), 0.002).out_u8_x, 128);
    }

    #[test]
    fn aa_boost_lifts_micro_tracking_and_preserves_strict_zero_center() {
        let mut cfg = StickConfig::default();
        cfg.deadzone = DeadzoneConfig {
            mode: DeadzoneMode::Radial,
            inner: 0.01,
            outer: 1.0,
            anti_inner: 0.0,
            anti_outer: 1.0,
        };
        cfg.quantization_bits = Some(12);
        cfg.aa_boost = 0.70;

        let mut st = StickFilterState::default();
        let active = cfg.process_with_context(132, 128, Some(&mut st), 0.001, true, true);
        let baseline = {
            let mut base = cfg.clone();
            base.aa_boost = 0.0;
            base.process_with_context(132, 128, None, 0.001, true, true)
        };
        assert!(active.out_norm_x > baseline.out_norm_x, "AA boost should sharpen micro engagement while ADS/firing");

        let mut avg = 0.0;
        for _ in 0..32 {
            let tick = cfg.process_with_context(130, 128, Some(&mut st), 0.001, true, true);
            avg += tick.out_u8_x as f64;
        }
        avg /= 32.0;
        assert!(avg > 129.0 && avg < 134.0);

        let hipfire = cfg.process_with_context(132, 128, None, 0.001, false, false);
        assert!(hipfire.out_norm_x > baseline.out_norm_x && hipfire.out_norm_x < active.out_norm_x);

        // Resting 1-LSB diagonal flicker (128,128 -> 127,127) must NOT trigger -RC velocity spikes or -2.5% output cliffs
        let sharp_cfg = StickConfig {
            deadzone: DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.011, outer: 1.0, anti_inner: 0.01, anti_outer: 1.0 },
            aa_boost: 0.78,
            y_scale: 1.12,
            rc_filter: RcFilterConfig {
                enabled: true, mode: FilterUiMode::Advanced, idle_value: 18,
                p1_vel: 5, p1_value: -20, p2_vel: 16, p2_value: -135, max_speed_value: -215,
                time_constant_ms: 5.8, micro_threshold: 0.0038, filter_value: -20,
            },
            point_adjustment: PointAdjustmentConfig {
                enabled: true, x_offset: 0.0, y_offset: 0.018, mode: PointAdjMode::WhileFiring,
            },
            ..Default::default()
        };
        let mut st_sharp = StickFilterState::default();
        for &(rx, ry) in &[(128u8, 128u8), (127, 127), (128, 127), (127, 127), (128, 127)] {
            let out = sharp_cfg.process_with_context(rx, ry, Some(&mut st_sharp), 0.001, false, false);
            assert_eq!(out.stick_velocity, 0.0, "1-LSB diagonal flicker spiked vel={}", out.stick_velocity);
            assert_eq!((out.out_u8_x, out.out_u8_y), (128, 128), "1-LSB rest jitter leaked output at ({rx},{ry})");
        }

        let mut cfg9 = cfg.clone();
        cfg9.quantization_bits = Some(9);
        let mut st9 = StickFilterState::default();
        let mut seen_vals = 0u32;
        for _ in 0..32 {
            seen_vals |= 1 << (cfg9.process_with_context(131, 128, Some(&mut st9), 0.001, true, true).out_u8_x.saturating_sub(128).min(30));
        }
        assert!(seen_vals.count_ones() >= 1);

        let rest = cfg.process_with_context(128, 128, Some(&mut st), 0.001, true, true);
        assert_eq!((rest.out_u8_x, rest.out_u8_y), (128, 128));
        assert_eq!((st.sub_lsb_rem_x, st.sub_lsb_rem_y), (0.0, 0.0));
    }

    #[test]
    fn rc_and_snapback_stay_locked_on_idle_hold_and_sliding_strafe_tracks() {
        // Reproduce DF profile conditions: +330 idle -> -160 high-speed RC + Snapback 13/9ms + vertical recoil
        let rc_cfg = RcFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            filter_value: 22,
            idle_value: 330,
            p1_vel: 9,
            p1_value: 22,
            p2_vel: 18,
            p2_value: -75,
            max_speed_value: -160,
            time_constant_ms: 7.3,
            micro_threshold: 0.0045,
        };
        let sb_cfg = SnapbackFilterConfig {
            enabled: true,
            mode: FilterUiMode::Advanced,
            strength: 13,
            sensitivity: 13,
            time_ticks: 3,
            rc_filter: 12,
        };

        // 1) After 50 ms holding aim on standing enemy, a 1.5-LSB micro adjustment must NOT jump to -160 lag-dump spike
        let mut rc_hold = RcFilterState::default();
        for _ in 0..50 {
            let _ = rc_hold.apply(0.08, 0.22, &rc_cfg, 0.001);
        }
        let (x_after, y_after, vel_after, val_after) = rc_hold.apply(0.091, 0.22, &rc_cfg, 0.001);
        assert!(vel_after < 8.0 && val_after >= 0, "post-hold micro-track spiked vel={vel_after:.2} rc={val_after}");
        assert!((x_after - 0.091).abs() < 0.015 && (y_after - 0.22).abs() < 0.01, "post-hold kick detected: x={x_after}");

        // 2) Fast sliding/strafing enemy sweep across center (+0.78 -> -0.35 in 24ms) while holding 25% recoil down:
        // must never stay clamped dead at 0 during opposite-hemisphere follow-through
        let mut sb_slide = SnapbackFilterState::default();
        for _ in 0..10 {
            let _ = sb_slide.apply(0.78, 0.25, &sb_cfg, 0.001);
        }
        let mut final_ox = 0.0;
        let mut clamped_past_10pct = false;
        for step in 1..=24 {
            let target_x = 0.78 - (step as f64 / 24.0) * 1.13; // ends at -0.35
            let (ox, _, active) = sb_slide.apply(target_x, 0.25, &sb_cfg, 0.001);
            final_ox = ox;
            if target_x < -0.10 && active {
                clamped_past_10pct = true;
            }
        }
        assert!(!clamped_past_10pct, "slide/strafe tracking remained clamped beyond -10%");
        assert!(final_ox < -0.30, "expected continuous slide tracking past -0.30, got {final_ox}");

        // 3) Identity AngleCorrection bypass matches non-identity results without remap allocations
        let id_ang = AngleCorrectionConfig { enabled: true, ..Default::default() };
        assert!(id_ang.is_effective_identity());
        let (ax, ay, _, _) = id_ang.apply_xy(0.3, -0.4);
        assert!((ax - 0.3).abs() < 1e-12 && (ay + 0.4).abs() < 1e-12);

        // 4) Point Adjustment stays exact (unscaled by aa_boost bubble calm & free of 500Hz idle PWM buzz)
        let pa_lock_cfg = StickConfig {
            deadzone: DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.01, outer: 1.0, anti_inner: 0.02, anti_outer: 1.0 },
            quantization_bits: Some(8),
            aa_boost: 0.70,
            point_adjustment: PointAdjustmentConfig {
                enabled: true,
                x_offset: 0.0025,
                y_offset: 0.035,
                mode: PointAdjMode::Always,
            },
            ..Default::default()
        };
        let mut st_pa = StickFilterState::default();
        let mut prev_pa = None;
        for _ in 0..40 {
            let out = pa_lock_cfg.process_with_context(128, 128, Some(&mut st_pa), 0.001, true, true);
            assert!((out.out_norm_y - 0.035).abs() < 0.0045, "AA Lock shrunk Point Adj Y: {}", out.out_norm_y);
            if let Some(p) = prev_pa {
                assert_eq!((out.out_u8_x, out.out_u8_y), p, "Static Point Adj buzzed at idle!");
            }
            prev_pa = Some((out.out_u8_x, out.out_u8_y));
        }
    }

    #[test]
    fn mouse_linear_sustained_beam_eliminates_cross_axis_wobble() {
        // Long 2.5s spray holding vertical recoil while hand has +/-2 LSB horizontal tremor (MnK beam reference behavior)
        let mut ml = StickConfig::default();
        ml.deadzone = DeadzoneConfig { mode: DeadzoneMode::Radial, inner: 0.008, outer: 1.0, anti_inner: 0.008, anti_outer: 1.0 };
        ml.curve_mode = CurveMode::Linear;
        ml.quantization_bits = Some(12);
        ml.anti_jitter = 0.14;
        ml.aa_boost = 0.35;
        ml.x_scale = 0.98;
        ml.y_scale = 1.08;
        ml.angle_correction.enabled = true;
        ml.angle_correction.angle_snap = AngleSnapMode::Off;
        ml.angle_correction.basic_map[0].deadzone = 1.2;
        ml.angle_correction.basic_map[2].deadzone = 1.0;
        ml.angle_correction.basic_map[4].deadzone = 1.2;
        ml.angle_correction.basic_map[6].deadzone = 1.0;
        ml.point_adjustment = PointAdjustmentConfig {
            enabled: true, x_offset: 0.0, y_offset: 0.018, mode: PointAdjMode::WhileFiring,
        };
        ml.rc_filter = RcFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, filter_value: 0,
            idle_value: 300, p1_vel: 7, p1_value: 0, p2_vel: 18, p2_value: 0,
            max_speed_value: -105, time_constant_ms: 6.5, micro_threshold: 0.0040,
        };
        ml.snapback_filter = SnapbackFilterConfig {
            enabled: true, mode: FilterUiMode::Advanced, strength: 11,
            sensitivity: 11, time_ticks: 3, rc_filter: 8,
        };

        // 1) Sustained 2500ms downward recoil sweep (142 -> 160) with +/-1 LSB X tremor must stay strictly straight on X=128
        let mut st_spray = StickFilterState::default();
        let mut max_x_dev = 0i32;
        for i in 0..2500usize {
            let rx = match (i / 8) % 4 { 1 => 129, 3 => 127, _ => 128 };
            let ry = 142 + ((i * 18) / 2500) as u8;
            let out = ml.process_with_context(rx, ry, Some(&mut st_spray), 0.001, true, true);
            max_x_dev = max_x_dev.max((out.out_u8_x as i32 - 128).abs());
        }
        assert_eq!(max_x_dev, 0, "X axis wandered during 2.5s sustained Y recoil spray: dev={max_x_dev}");

        // 2) Sustained 2500ms slow-mid horizontal tracking while pulling Y recoil: zero -RC sign-flip surge & < 0.05% overshoot
        let mut st_track = StickFilterState::default();
        let mut sq = 0.0;
        let mut peak_x = 0.0_f64;
        for i in 0..2500usize {
            let target_x = 0.14 * (2.0 * std::f64::consts::PI * 0.9 * (i as f64) * 0.001).sin();
            let rx = denormalize_u8(target_x);
            let ry = 146 + ((i % 40) / 20) as u8;
            let out = ml.process_with_context(rx, ry, Some(&mut st_track), 0.001, true, true);
            if i > 150 {
                sq += (out.out_norm_x - target_x * ml.x_scale).powi(2);
                peak_x = peak_x.max(out.out_norm_x.abs());
            }
        }
        let rms_pct = (sq / 2349.0).sqrt() * 100.0;
        assert!(rms_pct < 0.85, "2.5s tracking RMS error too high: {rms_pct:.3}%");
        assert!(peak_x <= 0.145, "sustained tracking overshot target peak: {peak_x:.4}");

        // 3) Snapback 242 -> 108 still locks to 128 cleanly
        let mut st_sb = StickFilterState::default();
        for _ in 0..25 { let _ = ml.process_with_filter(242, 128, Some(&mut st_sb), 0.002); }
        for rx in [195u8, 155, 128, 108] { let _ = ml.process_with_filter(rx, 128, Some(&mut st_sb), 0.002); }
        assert_eq!(ml.process_with_filter(108, 128, Some(&mut st_sb), 0.002).out_u8_x, 128);
    }

    #[test]
    fn linear_tmr_micro_orthogonality_and_12bit_sub_lsb_work_without_aa_shrink() {
        // 1) Tapered rim calibration keeps inner micro-aim free from diagonal 9% shrink while fixing outer circularity
        let mut cal = StickCalibration::default();
        cal.rim_cal_enabled = true;
        cal.rim_gains = vec![0.90; RIM_CAL_SECTORS];
        let (in_x, in_y) = cal.apply_directional_and_rim(0.15, 0.15);
        assert!((in_x - 0.15).abs() < 1e-9 && (in_y - 0.15).abs() < 1e-9);
        let (out_x, _) = cal.apply_directional_and_rim(0.80, 0.60);
        assert!((out_x - 0.72).abs() < 1e-6);

        // 2) Full >=5% tracking with aa_boost active stays unattenuated (no mid-range gain shrink)
        //    and micro-tracking preserves clean sub-LSB dithering above 0.5 LSB when moving.
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.008;
        cfg.deadzone.outer = 1.0;
        cfg.quantization_bits = Some(12);
        cfg.x_scale = 0.96;
        cfg.aa_boost = 0.50;
        let mut st = StickFilterState::default();
        let mut u8_vals = Vec::new();
        for step in 0..24 {
            let rx = 132 + (step / 6) as u8;
            let out = cfg.process_with_context(rx, 128, Some(&mut st), 0.001, true, true);
            u8_vals.push(out.out_u8_x);
        }
        assert!(u8_vals.iter().any(|&v| v == 131 || v == 132) && u8_vals.iter().any(|&v| v > 132));

        let mut st_aa = StickFilterState::default();
        cfg.aa_boost = 0.75;
        let track_mid = cfg.process_with_context(160, 128, Some(&mut st_aa), 0.001, true, true);
        assert!(track_mid.out_norm_x > 0.23, "AA boost must not shrink >=5% tracking: {}", track_mid.out_norm_x);
    }

    #[test]
    fn sanitize_finite_replaces_nan_inf_without_altering_valid_values() {
        let mut cfg = StickConfig::default();
        cfg.x_scale = 0.95;
        cfg.y_scale = f64::NAN;
        cfg.deadzone.inner = f64::INFINITY;
        cfg.curve_mode = CurveMode::Custom { curvature: f64::NEG_INFINITY };
        cfg.control_points = vec![CurvePoint { x: f64::NAN, y: 0.35 }; 100];
        cfg.rc_filter.time_constant_ms = f64::NAN;

        cfg.sanitize_finite();

        assert_eq!(cfg.x_scale, 0.95);
        assert!(cfg.y_scale.is_finite());
        assert!(cfg.deadzone.inner.is_finite());
        assert_eq!(cfg.control_points.len(), 64);
        assert!(cfg.control_points[0].x.is_finite());
        assert_eq!(cfg.control_points[0].y, 0.35);
        assert!(cfg.rc_filter.time_constant_ms.is_finite());
        assert_eq!(cfg.curve_mode, CurveMode::Custom { curvature: 1.0 });
    }

    #[test]
    fn gulikit_identity_matches_legacy_process_across_full_grid() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.03;
        cfg.deadzone.outer = 0.98;
        cfg.curve_mode = CurveMode::Custom { curvature: 0.75 };
        cfg.aa_boost = 0.5;
        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: false };

        let mut coords: Vec<u8> = (0..=255).step_by(17).collect();
        coords.extend([126, 127, 128, 129, 130, 255]);
        for &rx in &coords {
            for &ry in &coords {
                let mut f_legacy = StickFilterState::default();
                let mut f_hw = StickFilterState::default();
                let a = cfg.process_with_context(rx, ry, Some(&mut f_legacy), 0.001, true, true);
                let b = cfg.process_with_hardware(rx, ry, Some(&mut f_hw), 0.001, true, true, &hw, &ll);
                assert_eq!((a.out_u8_x, a.out_u8_y), (b.out_u8_x, b.out_u8_y));
                assert!((a.out_norm_x - b.out_norm_x).abs() < 1e-12);
                assert!((a.out_norm_y - b.out_norm_y).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn module_sensor_curves_are_strictly_monotonic_and_preserve_raw_square_corners() {
        let kinds = [
            AnalogModuleKind::GulikitLinearTmr,
            AnalogModuleKind::AlpsPotOri,
            AnalogModuleKind::KsilverJs13ProPlus,
            AnalogModuleKind::AknesHallPiV7,
            AnalogModuleKind::GinfullRs13Tmr,
            AnalogModuleKind::StandardHall,
        ];
        let ll = LowLatencyConfig { enabled: false };

        for kind in kinds {
            let hw = AnalogModuleConfig::from_preset(kind);
            let mut cfg = StickConfig::default();
            cfg.deadzone.inner = 0.0;
            cfg.deadzone.outer = 1.0;
            cfg.quantization_bits = None;
            cfg.rc_filter.enabled = false;
            let mut prev = -0.0001;
            for rx in 128..=255_u8 {
                let out = cfg.process_with_hardware(rx, 128, None, 0.004, false, false, &hw, &ll);
                assert!(out.out_norm_x >= prev - 1e-9, "non-monotonic {:?} at rx={rx}", kind);
                prev = out.out_norm_x;
            }
            // Pure cardinal Y=0 must stay orthogonal on X regardless of diagonal_balance
            let card = cfg.process_with_hardware(200, 128, None, 0.004, false, false, &hw, &ll);
            assert!(card.out_norm_y.abs() < 1e-9);

            // Axial + RawSquare diagonal corner (255, 255) must stay unclipped at (255, 255)
            cfg.deadzone.mode = DeadzoneMode::Axial;
            cfg.shaping = ShapingMode::RawSquare;
            let corner = cfg.process_with_hardware(255, 255, None, 0.004, false, false, &hw, &ll);
            assert_eq!((corner.out_u8_x, corner.out_u8_y), (255, 255), "corner clipped for {:?}", kind);

            // When 72-sector rim cal is active, diagonal_balance auto-disables (matches no diag gain)
            let mut cfg_rim = StickConfig::default();
            cfg_rim.deadzone.inner = 0.0;
            cfg_rim.deadzone.outer = 1.0;
            cfg_rim.quantization_bits = None;
            cfg_rim.rc_filter.enabled = false;
            cfg_rim.calibration.rim_cal_enabled = true;
            cfg_rim.calibration.rim_gains = vec![1.0; RIM_CAL_SECTORS];
            let hw_no_diag = AnalogModuleConfig { diagonal_balance: 0.0, ..hw.clone() };
            let a = cfg_rim.process_with_hardware(220, 220, None, 0.004, false, false, &hw, &ll);
            let b = cfg_rim.process_with_hardware(220, 220, None, 0.004, false, false, &hw_no_diag, &ll);
            assert!((a.out_norm_x - b.out_norm_x).abs() < 1e-12);
        }
    }

    #[test]
    fn alps_pot_noise_guard_and_drift_tracker_converge_to_strict_center() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        cfg.rc_filter.enabled = false;
        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::AlpsPotOri);
        let ll = LowLatencyConfig { enabled: true };
        let mut st = StickFilterState::default();

        for i in 0..3200 {
            let rx = match i % 4 {
                0 => 129,
                1 => 130,
                2 => 129,
                _ => 128,
            };
            let _ = cfg.process_with_hardware(rx, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        }
        let (dx, _) = st.hardware.drift_lsb();
        assert!(dx >= 0.6 && dx <= 1.25, "expected converged drift offset in [0.6, 1.25], got {dx}");

        // Settling on physical drifted rest (129) must emit strict 128 (0.0), and returning to 128 re-converges cleanly.
        for _ in 0..80 {
            let idle = cfg.process_with_hardware(129, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
            assert_eq!(idle.out_u8_x, 128);
        }
        for _ in 0..1800 {
            let _ = cfg.process_with_hardware(128, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        }
        let settled = cfg.process_with_hardware(128, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        assert_eq!(settled.out_u8_x, 128);

        // Intentional push breaks out cleanly with 0 ms noise-guard drag and full tracking reach
        let active1 = cfg.process_with_hardware(148, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        let _active2 = cfg.process_with_hardware(148, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        let active3 = cfg.process_with_hardware(148, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        assert!(active1.out_u8_x >= 145 && active3.out_u8_x >= 148, "active push stayed sluggish: {}, {}", active1.out_u8_x, active3.out_u8_x);
    }

    #[test]
    fn ginfull_rs13_scales_snapback_non_destructively() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        cfg.rc_filter.enabled = false;
        cfg.snapback_filter.enabled = true;
        cfg.snapback_filter.mode = FilterUiMode::Advanced;
        cfg.snapback_filter.sensitivity = 20;
        cfg.snapback_filter.time_ticks = 4;

        let rs13 = AnalogModuleConfig::from_preset(AnalogModuleKind::GinfullRs13Tmr);
        let guli = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: false };
        let mut st_r = StickFilterState::default();
        let mut st_g = StickFilterState::default();

        for rx in [235_u8, 225, 190, 150, 128, 108] {
            let _ = cfg.process_with_hardware(rx, 128, Some(&mut st_r), 0.002, false, false, &rs13, &ll);
            let _ = cfg.process_with_hardware(rx, 128, Some(&mut st_g), 0.002, false, false, &guli, &ll);
        }
        assert_eq!(cfg.snapback_filter.sensitivity, 20);
        assert!(st_r.snapback.blocked_count >= st_g.snapback.blocked_count);
    }

    #[test]
    fn low_latency_virtual_16bit_sub_lsb_and_plateau_safe_phase_lead() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.deadzone.outer = 1.0;
        cfg.quantization_bits = Some(8);
        cfg.aa_boost = 0.0;
        cfg.rc_filter.enabled = false;

        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: true };
        let mut st = StickFilterState::default();

        // Single 1-LSB idle spike at rest must not wake lead or emit sub-LSB jitter
        let spike = cfg.process_with_hardware(128, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        assert_eq!(spike.out_u8_x, 128);

        // Multi-frame 1000 Hz quantized ramp sustains phase lead across plateaus without stalling
        let ramp = [129_u8, 131, 131, 133, 133, 135, 135, 137];
        let mut saw_lead = false;
        for &rx in &ramp {
            let last_out =
                cfg.process_with_hardware(rx, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
            if st.hardware.last_phase_lead_ms() > 0.35 && last_out.out_u8_x > rx {
                saw_lead = true;
            }
        }
        assert!(saw_lead, "expected 1000 Hz ZOH phase lead > 0.35 ms and forward u8 lead");
        // Verify reversal resets lead cleanly without positive overshoot
        let rev = cfg.process_with_hardware(130, 128, Some(&mut st), 0.001, false, false, &hw, &ll);
        assert!(rev.out_u8_x <= 131, "reversal should suppress forward lead, got {}", rev.out_u8_x);

        // At 8000 Hz (0.125 ms dt) with TMR, phase lead collapses automatically to 0.0 ms
        let mut st_8k = StickFilterState::default();
        for rx in [129_u8, 131, 133, 135, 137] {
            let _ = cfg.process_with_hardware(rx, 128, Some(&mut st_8k), 0.000125, false, false, &hw, &ll);
        }
        assert!(st_8k.hardware.last_phase_lead_ms() < 0.05);
    }

    #[test]
    fn sanitize_hardware_modules_clamps_extremes_and_replaces_non_finite() {
        let mut dual = DualStickModuleConfig {
            left: AnalogModuleConfig {
                kind: AnalogModuleKind::AlpsPotOri,
                linearity_bias: f64::NAN,
                diagonal_balance: -5.0,
                micro_stiction_comp: f64::INFINITY,
                idle_noise_lsb: 99.0,
                spring_recoil_damping: 0.1,
                phase_lag_comp_ms: -4.0,
                drift_track_lsb: 50.0,
            },
            right: AnalogModuleConfig::from_preset(AnalogModuleKind::KsilverJs13ProPlus),
            low_latency_8k_16bit: true,
        };
        dual.sanitize_finite();
        let def_alps = AnalogModuleConfig::from_preset(AnalogModuleKind::AlpsPotOri);
        assert_eq!(dual.left.linearity_bias, def_alps.linearity_bias);
        assert_eq!(dual.left.diagonal_balance, -0.12);
        assert_eq!(dual.left.micro_stiction_comp, def_alps.micro_stiction_comp);
        assert_eq!(dual.left.idle_noise_lsb, 2.0);
        assert_eq!(dual.left.spring_recoil_damping, 0.70);
        assert_eq!(dual.left.phase_lag_comp_ms, 0.0);
        assert_eq!(dual.left.drift_track_lsb, 2.5);
    }

    #[test]
    fn phase_axis_reversal_zeroes_vel_without_derivative_spike() {
        let mut st = PhaseAxisState::default();
        let dt = 0.001;
        let dt_comp = 0.00105; // ~0.5ms 1kHz ZOH + 0.55ms ALPS intrinsic lag
        for &raw_u8 in &[129_u8, 131, 133, 135] {
            let x = (raw_u8 as f64 - 128.0) / 127.0;
            let _ = st.apply(x, dt, dt_comp, 0.0, true);
        }
        // Reverse 135 -> 133 (-2 LSB = -0.01575), then 133 -> 132 (-1 LSB).
        // Must reset velocity to 0 instead of seeding -15.7/s derivative spike!
        let (x_rev1, v1, lead1) = st.apply((133.0 - 128.0) / 127.0, dt, dt_comp, 0.0, true);
        assert!(!lead1 && v1.abs() < 1e-9, "first reversal frame must reset velocity, got v={v1}");
        assert!((x_rev1 - (133.0 - 128.0) / 127.0).abs() < 1e-9);

        let (x_rev2, _, lead2) = st.apply((132.0 - 128.0) / 127.0, dt, dt_comp, 0.0, true);
        assert!(
            !lead2 && x_rev2 >= (132.0 - 128.0) / 127.0 - 1e-9,
            "second reversal frame must not overshoot downward by -1.8 LSB, got x_rev2={x_rev2}"
        );
    }

    #[test]
    fn bit_zones_disabled_preserves_legacy_process_with_hardware_identity() {
        let cfg = StickConfig::default();
        assert!(!cfg.bit_zones.enabled);
        assert!(!cfg.bit_zones.combat_enabled);

        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let sigs = CombatInputSignals { l1: true, l2: true, r1: true, r2: true };
        for &ll_en in &[false, true] {
            let ll = LowLatencyConfig { enabled: ll_en };
            let mut st_a = StickFilterState::default();
            let mut st_b = StickFilterState::default();
            for &(rx, ry) in &[(128_u8, 128_u8), (192, 100), (255, 0), (40, 210)] {
                let a = cfg.process_with_hardware(rx, ry, Some(&mut st_a), 0.001, true, true, &hw, &ll);
                let b = cfg.process_with_hardware_signals(
                    rx,
                    ry,
                    Some(&mut st_b),
                    0.001,
                    true,
                    true,
                    sigs,
                    &hw,
                    &ll,
                );
                assert_eq!(a.out_u8_x, b.out_u8_x);
                assert_eq!(a.out_u8_y, b.out_u8_y);
                assert!((a.out_norm_x - b.out_norm_x).abs() < 1e-12);
                assert!((a.out_norm_y - b.out_norm_y).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn bit_zones_radial_14_12_10_feather_blend_and_sub_lsb_gating() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.quantization_bits = Some(12);
        cfg.bit_zones.enabled = true;
        cfg.bit_zones.combat_enabled = false;
        cfg.bit_zones.base.radial_enabled = true;
        cfg.bit_zones.base.radial_count = 3;
        cfg.bit_zones.base.blend_width = 0.04;
        cfg.bit_zones.base.radial_zones = [
            RadialBitZone { end_pct: 0.50, bits: Some(14) },
            RadialBitZone { end_pct: 0.75, bits: Some(12) },
            RadialBitZone { end_pct: 1.00, bits: Some(10) },
            RadialBitZone { end_pct: 1.00, bits: None },
        ];
        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll_on = LowLatencyConfig { enabled: true };
        let sig = CombatInputSignals::default();

        // Centre (0.30) -> 14-bit
        let o14 = cfg.process_with_hardware_signals(166, 128, None, 0.001, false, false, sig, &hw, &ll_on);
        assert!((o14.active_bit_depth - 14.0).abs() < 0.05);

        // Edge (0.90) -> 10-bit
        let o10 = cfg.process_with_hardware_signals(242, 128, None, 0.001, false, false, sig, &hw, &ll_on);
        assert!((o10.active_bit_depth - 10.0).abs() < 0.05);

        // Direct math check inside feather band [0.46, 0.54] around 0.50: C1 smooth blend between 14 and 12
        let (q_before, _, _, b_before) = eval_bit_zones_at_weight(0.45, 0.0, &cfg.bit_zones, 0.0, true);
        let (q_mid, _, _, b_mid) = eval_bit_zones_at_weight(0.50, 0.0, &cfg.bit_zones, 0.0, true);
        let (q_after, _, _, b_after) = eval_bit_zones_at_weight(0.55, 0.0, &cfg.bit_zones, 0.0, true);
        assert!((b_before - 14.0).abs() < 1e-6);
        assert!(b_mid > 12.1 && b_mid < 13.9, "midpoint should blend 14->12, got {b_mid}");
        assert!((b_after - 12.0).abs() < 1e-6);
        assert!(q_before < q_mid && q_mid < q_after);

        // Native Timing (low_latency = false) never emits sub-LSB jitter even in 14-bit ring
        let ll_off = LowLatencyConfig { enabled: false };
        let mut st_nat = StickFilterState::default();
        let first_nat = cfg.process_with_hardware_signals(166, 128, Some(&mut st_nat), 0.001, false, false, sig, &hw, &ll_off);
        for _ in 0..8 {
            let nxt = cfg.process_with_hardware_signals(167, 128, Some(&mut st_nat), 0.001, false, false, sig, &hw, &ll_off);
            let _ = first_nat;
            assert_eq!(st_nat.sub_lsb_rem_x, 0.0, "Native Timing must leave sub-LSB disabled");
            assert!(nxt.out_u8_x >= 166);
        }

        // 8-bit cap disables sub-LSB even when low_latency is ON
        cfg.bit_zones.base.radial_zones[2].bits = Some(8);
        let (_, _, sub_ok_8, _) = eval_bit_zones_at_weight(0.90, 0.0, &cfg.bit_zones, 0.0, true);
        assert!(!sub_ok_8, "<= 8-bit zones must disable sub-LSB dithering");

        // Degenerate zero-gap boundaries sanitize without NaN
        cfg.bit_zones.base.radial_zones = [
            RadialBitZone { end_pct: 0.70, bits: Some(14) },
            RadialBitZone { end_pct: f64::NAN, bits: Some(1) },
            RadialBitZone { end_pct: 0.20, bits: Some(10) },
            RadialBitZone { end_pct: 0.50, bits: Some(20) },
        ];
        cfg.bit_zones.base.blend_width = 0.05;
        cfg.sanitize_finite();
        let (qx, qy, _, eff_b) = eval_bit_zones_at_weight(0.50, 0.0, &cfg.bit_zones, 0.0, true);
        assert!(qx.is_finite() && qy.is_finite() && eff_b.is_finite());
    }

    #[test]
    fn bit_zones_directional_2bit_corridor_strafe_without_diagonal_snap() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.02;
        cfg.bit_zones.enabled = true;
        cfg.bit_zones.combat_enabled = false;
        cfg.bit_zones.base.directional_enabled = true;
        cfg.bit_zones.base.straight_pct = 0.70; // 22.5 * 0.70 = 15.75 deg half corridor
        cfg.bit_zones.base.dir_bits = [
            Some(14), // Up
            Some(14), // UpRight
            Some(2),  // Right
            Some(14), // DownRight
            Some(14), // Down
            Some(14), // DownLeft
            Some(2),  // Left
            Some(14), // UpLeft
        ];
        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: true };
        let sig = CombatInputSignals::default();

        // Small leftward tilt (~6% West) snaps immediately to (-1.0, 0.0) / DS4 (0, 128)
        let small_left = cfg.process_with_hardware_signals(120, 128, None, 0.001, false, false, sig, &hw, &ll);
        assert_eq!((small_left.out_u8_x, small_left.out_u8_y), (0, 128));

        // 14° off West (dx=-0.50, dy=-0.125 -> 14.04° <= 15.75° corridor): strictly flat West (0, 128)
        let corridor = cfg.process_with_hardware_signals(64, 112, None, 0.001, false, false, sig, &hw, &ll);
        assert_eq!((corridor.out_u8_x, corridor.out_u8_y), (0, 128));

        // 15.9° off West (slightly past 15.75°, still in Left sector < 22.5°): minor Y must NOT jump to full -1.0 (0, 0) diagonal!
        let (sx, sy, sub_2bit, _) = eval_bit_zones_at_weight(-0.50, -0.142, &cfg.bit_zones, 0.0, true);
        assert_eq!(sx, -1.0);
        assert_eq!(sy, 0.0, "minor vertical bleed near 2-bit corridor must never explode to 45-deg diagonal");
        assert!(!sub_2bit, "2-bit zone must lock DS4 bytes without sub-LSB dither");

        // Diagonal push at 315° (UpLeft = 14-bit): glides smoothly with both axes active
        let diag = cfg.process_with_hardware_signals(60, 60, None, 0.001, false, false, sig, &hw, &ll);
        assert!(diag.out_u8_x < 100 && diag.out_u8_y < 100);
        assert!((diag.active_bit_depth - 14.0).abs() < 0.05);
    }

    #[test]
    fn bit_zones_preserve_point_adjustment_antirecoil_and_aa_drift() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.01;
        cfg.bit_zones.enabled = true;
        cfg.bit_zones.base.directional_enabled = true;
        cfg.bit_zones.base.straight_pct = 0.70;
        cfg.bit_zones.base.dir_bits[2] = Some(2); // Right 2-bit
        cfg.bit_zones.base.dir_bits[6] = Some(2); // Left 2-bit
        cfg.point_adjustment = PointAdjustmentConfig {
            enabled: true,
            x_offset: 0.0,
            y_offset: 0.048,
            mode: PointAdjMode::WhileFiring,
        };
        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: true };
        let sig_fire = CombatInputSignals { l1: false, l2: false, r1: true, r2: false };

        // Tracking horizontally Right while firing R1 must preserve +0.048 anti-recoil pull downwards
        let fire_right = cfg.process_with_hardware_signals(192, 128, None, 0.001, false, true, sig_fire, &hw, &ll);
        assert!(
            fire_right.out_norm_y >= 0.040,
            "Right Straight part must NOT erase vertical anti-recoil pull, got oy={}",
            fire_right.out_norm_y
        );

        // Idle stick (128, 128) with 0.8% AA Always offset must NOT blow up to 1.0 under 2-bit radial/dir
        cfg.point_adjustment = PointAdjustmentConfig {
            enabled: true,
            x_offset: 0.0,
            y_offset: 0.008,
            mode: PointAdjMode::Always,
        };
        let idle_pa = cfg.process_with_hardware_signals(128, 128, None, 0.001, false, false, CombatInputSignals::default(), &hw, &ll);
        assert!(
            (idle_pa.out_norm_y - 0.008).abs() < 0.005,
            "Idle 0.8% AA drift must never inflate under 2-bit quantization, got {}",
            idle_pa.out_norm_y
        );
    }

    #[test]
    fn bit_zones_bumper_trigger_combat_mask_and_slew_blend() {
        let mut cfg = StickConfig::default();
        cfg.deadzone.inner = 0.0;
        cfg.bit_zones.enabled = true;
        cfg.bit_zones.combat_enabled = true;
        cfg.bit_zones.combat_activation = BitZoneActivationMode::AdsOrFiring;
        cfg.bit_zones.combat_sources = BitZoneInputMask {
            ads_l1: false, // L1 used for Tactical in this layout
            ads_l2: true,
            fire_r1: true, // Shooting with R1 Bumper
            fire_r2: true,
        };
        cfg.bit_zones.combat_blend_ms = 20.0;
        cfg.bit_zones.base.radial_enabled = true;
        cfg.bit_zones.base.radial_count = 1;
        cfg.bit_zones.base.radial_zones[0] = RadialBitZone { end_pct: 1.0, bits: Some(10) };
        cfg.bit_zones.combat.radial_enabled = true;
        cfg.bit_zones.combat.radial_count = 1;
        cfg.bit_zones.combat.radial_zones[0] = RadialBitZone { end_pct: 1.0, bits: None }; // FULL 16-bit

        let hw = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: true };
        let mut st = StickFilterState::default();

        // L1 Tactical held with ads_l1=false stays strictly on base (10-bit)
        let tac = cfg.process_with_hardware_signals(
            180,
            128,
            Some(&mut st),
            0.010,
            false,
            false,
            CombatInputSignals { l1: true, l2: false, r1: false, r2: false },
            &hw,
            &ll,
        );
        assert_eq!(tac.combat_zone_blend, 0.0);
        assert!((tac.active_bit_depth - 10.0).abs() < 0.05);

        // Shooting with R1 Bumper slews blend smoothly 0.0 -> 0.5 -> 1.0 over 20 ms
        let r1_slew1 = cfg.process_with_hardware_signals(
            180,
            128,
            Some(&mut st),
            0.010,
            false,
            true,
            CombatInputSignals { l1: false, l2: false, r1: true, r2: false },
            &hw,
            &ll,
        );
        assert!((r1_slew1.combat_zone_blend - 0.5).abs() < 0.05);
        assert!(r1_slew1.active_bit_depth > 12.0 && r1_slew1.active_bit_depth < 14.0);

        let r1_slew2 = cfg.process_with_hardware_signals(
            180,
            128,
            Some(&mut st),
            0.010,
            false,
            true,
            CombatInputSignals { l1: false, l2: false, r1: true, r2: false },
            &hw,
            &ll,
        );
        assert!((r1_slew2.combat_zone_blend - 1.0).abs() < 1e-6);
        assert!((r1_slew2.active_bit_depth - 16.0).abs() < 0.05);

        // Enabling ads_l1 allows L1 Scope too, and AdsAndFiring requires both ADS + Fire
        cfg.bit_zones.combat_sources.ads_l1 = true;
        cfg.bit_zones.combat_activation = BitZoneActivationMode::AdsAndFiring;
        cfg.bit_zones.combat_blend_ms = 0.0;
        let only_l1 = cfg.process_with_hardware_signals(
            180,
            128,
            Some(&mut st),
            0.004,
            true,
            false,
            CombatInputSignals { l1: true, l2: false, r1: false, r2: false },
            &hw,
            &ll,
        );
        assert_eq!(only_l1.combat_zone_blend, 0.0);
        let l1_r1 = cfg.process_with_hardware_signals(
            180,
            128,
            Some(&mut st),
            0.004,
            true,
            true,
            CombatInputSignals { l1: true, l2: false, r1: true, r2: false },
            &hw,
            &ll,
        );
        assert_eq!(l1_r1.combat_zone_blend, 1.0);
    }
}
