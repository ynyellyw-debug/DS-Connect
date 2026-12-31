use serde::{Deserialize, Serialize};

use crate::dsp::finite_or;
use crate::dualsense::ImuFactoryCalibration;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GyroOutputMode {
    Off,
    StickFusion,
    MouseDirect,
    HybridAdsStick,
}

impl Default for GyroOutputMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GyroActivationMode {
    Always,
    WhileAds,
    WhileFiring,
    AdsOrFiring,
    AdsAndFiring,
    TouchpadHold,
}

impl Default for GyroActivationMode {
    fn default() -> Self {
        Self::WhileAds
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GyroSpace {
    PlayerSpace,
    LocalYaw,
    LocalRoll,
}

impl Default for GyroSpace {
    fn default() -> Self {
        Self::PlayerSpace
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GyroStickBlend {
    Additive,
    MaxPriority,
}

impl Default for GyroStickBlend {
    fn default() -> Self {
        Self::Additive
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GyroCalibration {
    pub bias_dps: [f64; 3],
    pub noise_rms_dps: f64,
    pub calibrated: bool,
}

impl Default for GyroCalibration {
    fn default() -> Self {
        Self {
            bias_dps: [0.0; 3],
            noise_rms_dps: 0.0,
            calibrated: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GyroConfig {
    pub enabled: bool,
    pub output_mode: GyroOutputMode,
    pub activation: GyroActivationMode,
    pub space: GyroSpace,
    pub sens_x: f64,
    pub sens_y: f64,
    pub invert_x: bool,
    pub invert_y: bool,
    pub tightening_dps: f64,
    pub smoothing_ms: f64,
    pub accel_curve: f64,
    pub stick_max_dps: f64,
    pub stick_anti_deadzone: f64,
    pub stick_curve_power: f64,
    pub stick_blend_mode: GyroStickBlend,
    pub mouse_counts_per_deg: f64,
    pub mouse_fov_scale: f64,
    pub auto_bias_drift: bool,
    pub calibration: GyroCalibration,
}

impl Default for GyroConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            output_mode: GyroOutputMode::StickFusion,
            activation: GyroActivationMode::WhileAds,
            space: GyroSpace::PlayerSpace,
            sens_x: 1.5,
            sens_y: 1.35,
            invert_x: false,
            invert_y: false,
            tightening_dps: 1.2,
            smoothing_ms: 0.0,
            accel_curve: 0.25,
            stick_max_dps: 140.0,
            stick_anti_deadzone: 0.06,
            stick_curve_power: 1.0,
            stick_blend_mode: GyroStickBlend::Additive,
            mouse_counts_per_deg: 12.0,
            mouse_fov_scale: 0.75,
            auto_bias_drift: true,
            calibration: GyroCalibration::default(),
        }
    }
}

impl GyroConfig {
    pub fn sanitize_finite(&mut self) {
        let def = Self::default();
        self.sens_x = finite_or(self.sens_x, def.sens_x);
        self.sens_y = finite_or(self.sens_y, def.sens_y);
        self.tightening_dps = finite_or(self.tightening_dps, def.tightening_dps);
        self.smoothing_ms = finite_or(self.smoothing_ms, def.smoothing_ms);
        self.accel_curve = finite_or(self.accel_curve, def.accel_curve);
        self.stick_max_dps = finite_or(self.stick_max_dps, def.stick_max_dps);
        self.stick_anti_deadzone = finite_or(self.stick_anti_deadzone, def.stick_anti_deadzone);
        self.stick_curve_power = finite_or(self.stick_curve_power, def.stick_curve_power);
        self.mouse_counts_per_deg = finite_or(self.mouse_counts_per_deg, def.mouse_counts_per_deg);
        self.mouse_fov_scale = finite_or(self.mouse_fov_scale, def.mouse_fov_scale);
        self.calibration.noise_rms_dps = finite_or(self.calibration.noise_rms_dps, 0.0);
        for b in &mut self.calibration.bias_dps {
            *b = finite_or(*b, 0.0);
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GyroOutput {
    pub active: bool,
    pub route_mode: GyroOutputMode,
    pub gyro_dps: [f64; 3],
    pub accel_g: [f64; 3],
    pub rate_x_dps: f64,
    pub rate_y_dps: f64,
    pub stick_dx: f64,
    pub stick_dy: f64,
    pub mouse_dx: i32,
    pub mouse_dy: i32,
    pub tilt_pitch_deg: f64,
    pub tilt_roll_deg: f64,
    pub bias_dps: [f64; 3],
    pub sample_dt_ms: f64,
}

impl Default for GyroOutput {
    fn default() -> Self {
        Self {
            active: false,
            route_mode: GyroOutputMode::Off,
            gyro_dps: [0.0; 3],
            accel_g: [0.0, 1.0, 0.0],
            rate_x_dps: 0.0,
            rate_y_dps: 0.0,
            stick_dx: 0.0,
            stick_dy: 0.0,
            mouse_dx: 0,
            mouse_dy: 0,
            tilt_pitch_deg: 0.0,
            tilt_roll_deg: 0.0,
            bias_dps: [0.0; 3],
            sample_dt_ms: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GyroCalibrationSnapshot {
    pub active: bool,
    pub progress: f64,
    pub collected: u32,
    pub target: u32,
    pub bias_dps: [f64; 3],
    pub noise_rms_dps: f64,
    pub done: bool,
}

impl Default for GyroCalibrationSnapshot {
    fn default() -> Self {
        Self {
            active: false,
            progress: 0.0,
            collected: 0,
            target: 0,
            bias_dps: [0.0; 3],
            noise_rms_dps: 0.0,
            done: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GyroPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub config: GyroConfig,
}

#[derive(Debug, Clone)]
pub struct GyroProcessor {
    grav: [f64; 3],
    drift_offset: [f64; 3],
    last_cal_bias: [f64; 3],
    still_elapsed: f64,
    ema_x: f64,
    ema_y: f64,
    mouse_rem_x: f64,
    mouse_rem_y: f64,
    prev_active: bool,
    prev_route: Option<GyroOutputMode>,
}

impl Default for GyroProcessor {
    fn default() -> Self {
        Self {
            grav: [0.0, 1.0, 0.0],
            drift_offset: [0.0; 3],
            last_cal_bias: [0.0; 3],
            still_elapsed: 0.0,
            ema_x: 0.0,
            ema_y: 0.0,
            mouse_rem_x: 0.0,
            mouse_rem_y: 0.0,
            prev_active: false,
            prev_route: None,
        }
    }
}

impl GyroProcessor {
    /// Clears smoothing filter history and residual sub-pixel mouse fractional deltas.
    pub fn reset_filters(&mut self) {
        self.ema_x = 0.0;
        self.ema_y = 0.0;
        self.mouse_rem_x = 0.0;
        self.mouse_rem_y = 0.0;
    }

    pub fn reset_drift(&mut self) {
        self.drift_offset = [0.0; 3];
        self.still_elapsed = 0.0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process(
        &mut self,
        cfg: &GyroConfig,
        raw_gyro: [i16; 3],
        raw_accel: [i16; 3],
        cal: &ImuFactoryCalibration,
        dt_secs: f64,
        ads_active: bool,
        fire_active: bool,
        touchpad_held: bool,
    ) -> GyroOutput {
        let gyro_dps = cal.calibrated_gyro_dps(raw_gyro);
        let accel_g = cal.calibrated_accel_g(raw_accel);
        self.process_dps(
            cfg,
            gyro_dps,
            accel_g,
            dt_secs,
            ads_active,
            fire_active,
            touchpad_held,
        )
    }

    /// Processes already-scaled deg/s and g vectors using exact hardware sample delta time.
    #[allow(clippy::too_many_arguments)]
    pub fn process_dps(
        &mut self,
        cfg: &GyroConfig,
        gyro_dps: [f64; 3],
        accel_g: [f64; 3],
        dt_secs: f64,
        ads_active: bool,
        fire_active: bool,
        touchpad_held: bool,
    ) -> GyroOutput {
        let dt = dt_secs.clamp(0.00005, 0.05);

        if (self.last_cal_bias[0] - cfg.calibration.bias_dps[0]).abs() > 1e-6
            || (self.last_cal_bias[1] - cfg.calibration.bias_dps[1]).abs() > 1e-6
            || (self.last_cal_bias[2] - cfg.calibration.bias_dps[2]).abs() > 1e-6
        {
            self.last_cal_bias = cfg.calibration.bias_dps;
            self.reset_drift();
        }

        // Smooth gravity up-vector only while controller acceleration stays near 1g so flicks don't skew axes.
        let acc_mag = (accel_g[0] * accel_g[0] + accel_g[1] * accel_g[1] + accel_g[2] * accel_g[2]).sqrt();
        if (0.75..=1.25).contains(&acc_mag) {
            let alpha_g = 1.0 - (-dt / 0.060).exp();
            for i in 0..3 {
                self.grav[i] += alpha_g * (accel_g[i] - self.grav[i]);
            }
        }
        let g_mag = (self.grav[0] * self.grav[0] + self.grav[1] * self.grav[1] + self.grav[2] * self.grav[2])
            .sqrt()
            .max(1e-6);
        let g_hat = [self.grav[0] / g_mag, self.grav[1] / g_mag, self.grav[2] / g_mag];

        // Subtract manual resting bias first, then optionally track slow thermal drift while resting still.
        let net = [
            gyro_dps[0] - cfg.calibration.bias_dps[0],
            gyro_dps[1] - cfg.calibration.bias_dps[1],
            gyro_dps[2] - cfg.calibration.bias_dps[2],
        ];
        let mut debiased = [
            net[0] - self.drift_offset[0],
            net[1] - self.drift_offset[1],
            net[2] - self.drift_offset[2],
        ];

        if cfg.auto_bias_drift {
            let deb_mag = (debiased[0] * debiased[0] + debiased[1] * debiased[1] + debiased[2] * debiased[2]).sqrt();
            if deb_mag < 0.75 && (0.90..=1.12).contains(&acc_mag) {
                self.still_elapsed += dt;
                if self.still_elapsed >= 0.45 {
                    let alpha_d = 1.0 - (-dt / 0.90).exp();
                    for i in 0..3 {
                        self.drift_offset[i] += alpha_d * (net[i] - self.drift_offset[i]);
                        debiased[i] = net[i] - self.drift_offset[i];
                    }
                }
            } else {
                self.still_elapsed = 0.0;
            }
        } else {
            self.drift_offset = [0.0; 3];
            self.still_elapsed = 0.0;
        }

        let tilt_pitch_deg = (-g_hat[2]).atan2(g_hat[1]).to_degrees();
        let tilt_roll_deg = g_hat[0].atan2(g_hat[1].hypot(g_hat[2])).to_degrees();
        let total_bias = [
            cfg.calibration.bias_dps[0] + self.drift_offset[0],
            cfg.calibration.bias_dps[1] + self.drift_offset[1],
            cfg.calibration.bias_dps[2] + self.drift_offset[2],
        ];

        let route_mode = match cfg.output_mode {
            GyroOutputMode::HybridAdsStick => {
                if ads_active {
                    GyroOutputMode::StickFusion
                } else {
                    GyroOutputMode::MouseDirect
                }
            }
            other => other,
        };

        let gate_ok = match cfg.activation {
            GyroActivationMode::Always => true,
            GyroActivationMode::WhileAds => ads_active,
            GyroActivationMode::WhileFiring => fire_active,
            GyroActivationMode::AdsOrFiring => ads_active || fire_active,
            GyroActivationMode::AdsAndFiring => ads_active && fire_active,
            GyroActivationMode::TouchpadHold => touchpad_held,
        };
        let active = cfg.enabled && cfg.output_mode != GyroOutputMode::Off && gate_ok;

        if (self.prev_active && !active) || (self.prev_route != Some(route_mode)) {
            self.reset_filters();
        }
        self.prev_active = active;
        self.prev_route = Some(route_mode);

        if !active {
            return GyroOutput {
                active: false,
                route_mode,
                gyro_dps: debiased,
                accel_g,
                rate_x_dps: 0.0,
                rate_y_dps: 0.0,
                stick_dx: 0.0,
                stick_dy: 0.0,
                mouse_dx: 0,
                mouse_dy: 0,
                tilt_pitch_deg,
                tilt_roll_deg,
                bias_dps: total_bias,
                sample_dt_ms: dt * 1000.0,
            };
        }

        let raw_turn_right = match cfg.space {
            GyroSpace::PlayerSpace => {
                -(debiased[0] * g_hat[0] + debiased[1] * g_hat[1] + debiased[2] * g_hat[2])
            }
            GyroSpace::LocalYaw => -debiased[1],
            GyroSpace::LocalRoll => -debiased[2],
        };
        let raw_pitch_up = debiased[0];

        let mag = raw_turn_right.hypot(raw_pitch_up);
        let tight = cfg.tightening_dps.clamp(0.0, 5.0);
        let tight_scale = if tight > 1e-6 && mag < tight {
            mag / tight
        } else {
            1.0
        };
        let accel_c = cfg.accel_curve.clamp(0.0, 2.0);
        let accel_gain = if accel_c > 1e-6 && mag > 45.0 {
            1.0 + accel_c * ((mag - 45.0) / 135.0).min(1.5)
        } else {
            1.0
        };

        let target_x = raw_turn_right
            * tight_scale
            * accel_gain
            * cfg.sens_x.clamp(0.05, 16.0)
            * if cfg.invert_x { -1.0 } else { 1.0 };
        let target_y = raw_pitch_up
            * tight_scale
            * accel_gain
            * cfg.sens_y.clamp(0.05, 16.0)
            * if cfg.invert_y { -1.0 } else { 1.0 };

        let smooth_ms = cfg.smoothing_ms.clamp(0.0, 20.0);
        if smooth_ms <= 0.01 {
            self.ema_x = target_x;
            self.ema_y = target_y;
        } else {
            let alpha = 1.0 - (-dt / (smooth_ms * 0.001)).exp();
            self.ema_x += alpha * (target_x - self.ema_x);
            self.ema_y += alpha * (target_y - self.ema_y);
        }

        let rate_x = self.ema_x;
        let rate_y = self.ema_y;

        let (stick_dx, stick_dy, mouse_dx, mouse_dy) = match route_mode {
            GyroOutputMode::StickFusion => {
                let max_dps = cfg.stick_max_dps.clamp(15.0, 500.0);
                let pwr = cfg.stick_curve_power.clamp(0.4, 2.0);
                let nx = (rate_x / max_dps).clamp(-1.0, 1.0);
                let ny = (-rate_y / max_dps).clamp(-1.0, 1.0);
                let sx = nx.signum() * nx.abs().powf(pwr);
                let sy = ny.signum() * ny.abs().powf(pwr);
                (sx, sy, 0, 0)
            }
            GyroOutputMode::MouseDirect => {
                let ads_mult = if ads_active {
                    cfg.mouse_fov_scale.clamp(0.2, 2.0)
                } else {
                    1.0
                };
                let scale = cfg.mouse_counts_per_deg.clamp(0.1, 100.0) * ads_mult * dt;
                self.mouse_rem_x += rate_x * scale;
                self.mouse_rem_y += (-rate_y) * scale;
                let emit_x = self.mouse_rem_x.trunc() as i32;
                let emit_y = self.mouse_rem_y.trunc() as i32;
                self.mouse_rem_x -= emit_x as f64;
                self.mouse_rem_y -= emit_y as f64;
                (0.0, 0.0, emit_x, emit_y)
            }
            GyroOutputMode::Off | GyroOutputMode::HybridAdsStick => (0.0, 0.0, 0, 0),
        };

        GyroOutput {
            active: true,
            route_mode,
            gyro_dps: debiased,
            accel_g,
            rate_x_dps: rate_x,
            rate_y_dps: rate_y,
            stick_dx,
            stick_dy,
            mouse_dx,
            mouse_dy,
            tilt_pitch_deg,
            tilt_roll_deg,
            bias_dps: total_bias,
            sample_dt_ms: dt * 1000.0,
        }
    }
}

/// Fuses post-DSP Right Stick output with calibrated gyro deflection cleanly,
/// lifting past in-game radial deadzone at most once on the combined vector.
pub fn fuse_stick_with_gyro(
    stick_x: f64,
    stick_y: f64,
    gyro_dx: f64,
    gyro_dy: f64,
    blend: GyroStickBlend,
    anti_deadzone: f64,
) -> (f64, f64) {
    let g_mag = gyro_dx.hypot(gyro_dy);
    if g_mag < 1e-7 {
        return (stick_x.clamp(-1.0, 1.0), stick_y.clamp(-1.0, 1.0));
    }

    let (mut cx, mut cy) = match blend {
        GyroStickBlend::Additive => (stick_x + gyro_dx, stick_y + gyro_dy),
        GyroStickBlend::MaxPriority => {
            let s_mag = stick_x.hypot(stick_y);
            if g_mag > s_mag {
                (gyro_dx, gyro_dy)
            } else {
                (stick_x, stick_y)
            }
        }
    };

    let mut r = cx.hypot(cy);
    let anti = anti_deadzone.clamp(0.0, 0.35);
    let knee = (anti * 2.0).min(1.0);
    if r > 1e-7 && anti > 1e-6 && r < knee {
        // C0-continuous floor lift on [0..2*anti_dz] -> [anti_dz..2*anti_dz], preserving stick>knee unchanged.
        let target_r = anti + 0.5 * r;
        let k = target_r / r;
        cx *= k;
        cy *= k;
        r = target_r;
    }

    if r > 1.0 {
        cx /= r;
        cy /= r;
    }

    (cx.clamp(-1.0, 1.0), cy.clamp(-1.0, 1.0))
}

#[derive(Debug, Clone)]
pub struct GyroCalibrationSession {
    target: u32,
    samples: Vec<[f64; 3]>,
    pub done: bool,
}

impl GyroCalibrationSession {
    pub fn start(target: u32) -> Self {
        let tgt = target.max(16);
        Self {
            target: tgt,
            samples: Vec::with_capacity(tgt as usize),
            done: false,
        }
    }

    pub fn push_sample(&mut self, gyro_dps: [f64; 3]) -> bool {
        if self.done {
            return true;
        }
        self.samples.push(gyro_dps);
        if self.samples.len() >= self.target as usize {
            self.done = true;
        }
        self.done
    }

    fn compute_stats(&self) -> ([f64; 3], f64) {
        if self.samples.is_empty() {
            return ([0.0; 3], 0.0);
        }
        let n = self.samples.len() as f64;
        let mut sum = [0.0; 3];
        for s in &self.samples {
            sum[0] += s[0];
            sum[1] += s[1];
            sum[2] += s[2];
        }
        let mean = [sum[0] / n, sum[1] / n, sum[2] / n];
        let mut sq = 0.0;
        for s in &self.samples {
            let dx = s[0] - mean[0];
            let dy = s[1] - mean[1];
            let dz = s[2] - mean[2];
            sq += dx * dx + dy * dy + dz * dz;
        }
        let rms = (sq / (n * 3.0)).sqrt();
        (
            [
                (mean[0] * 1000.0).round() / 1000.0,
                (mean[1] * 1000.0).round() / 1000.0,
                (mean[2] * 1000.0).round() / 1000.0,
            ],
            (rms * 1000.0).round() / 1000.0,
        )
    }

    pub fn apply_to(&self, prev: &GyroCalibration) -> GyroCalibration {
        if self.samples.is_empty() {
            return *prev;
        }
        let (bias_dps, noise_rms_dps) = self.compute_stats();
        GyroCalibration {
            bias_dps,
            noise_rms_dps,
            calibrated: true,
        }
    }

    pub fn snapshot(&self) -> GyroCalibrationSnapshot {
        let (bias_dps, noise_rms_dps) = self.compute_stats();
        let collected = self.samples.len() as u32;
        GyroCalibrationSnapshot {
            active: !self.done,
            progress: (collected as f64 / self.target as f64).min(1.0),
            collected,
            target: self.target,
            bias_dps,
            noise_rms_dps,
            done: self.done,
        }
    }
}

pub fn builtin_gyro_presets() -> Vec<GyroPreset> {
    vec![
        GyroPreset {
            id: "apex_aa_stick".to_string(),
            name: "Apex AA Stick-Fusion (ADS)".to_string(),
            description: "Fuses zero-lag Player Space gyro into Right Stick while ADS; preserves full controller Aim Assist & Point Adjustment.".to_string(),
            config: GyroConfig {
                enabled: true,
                output_mode: GyroOutputMode::StickFusion,
                activation: GyroActivationMode::WhileAds,
                space: GyroSpace::PlayerSpace,
                sens_x: 1.55,
                sens_y: 1.35,
                tightening_dps: 1.1,
                smoothing_ms: 0.0,
                accel_curve: 0.25,
                stick_max_dps: 135.0,
                stick_anti_deadzone: 0.05,
                stick_curve_power: 1.0,
                stick_blend_mode: GyroStickBlend::Additive,
                ..Default::default()
            },
        },
        GyroPreset {
            id: "raw_mouse_flick".to_string(),
            name: "Zero-Lag Raw Mouse 1:1".to_string(),
            description: "Direct Win32 sub-pixel SendInput mouse with 0 ms smoothing for crisp micro-aim without stick deadzones.".to_string(),
            config: GyroConfig {
                enabled: true,
                output_mode: GyroOutputMode::MouseDirect,
                activation: GyroActivationMode::WhileAds,
                space: GyroSpace::PlayerSpace,
                sens_x: 1.0,
                sens_y: 0.9,
                tightening_dps: 0.9,
                smoothing_ms: 0.0,
                accel_curve: 0.35,
                mouse_counts_per_deg: 16.0,
                mouse_fov_scale: 0.72,
                ..Default::default()
            },
        },
        GyroPreset {
            id: "hybrid_ads_stick".to_string(),
            name: "Hybrid (Mouse Hip + AA ADS)".to_string(),
            description: "Instant PC Mouse turns out of ADS; switches cleanly to Right Stick Fusion when L2/L1 ADS engages.".to_string(),
            config: GyroConfig {
                enabled: true,
                output_mode: GyroOutputMode::HybridAdsStick,
                activation: GyroActivationMode::Always,
                space: GyroSpace::PlayerSpace,
                sens_x: 1.4,
                sens_y: 1.25,
                tightening_dps: 1.0,
                smoothing_ms: 0.0,
                accel_curve: 0.30,
                stick_max_dps: 145.0,
                stick_anti_deadzone: 0.05,
                mouse_counts_per_deg: 14.0,
                mouse_fov_scale: 0.75,
                ..Default::default()
            },
        },
        GyroPreset {
            id: "beam_micro_recoil".to_string(),
            name: "SMG Beam Micro-Tracker".to_string(),
            description: "Low-tremor tight tracking active on ADS or Firing to lock moving strafe targets at mid range.".to_string(),
            config: GyroConfig {
                enabled: true,
                output_mode: GyroOutputMode::StickFusion,
                activation: GyroActivationMode::AdsOrFiring,
                space: GyroSpace::PlayerSpace,
                sens_x: 1.25,
                sens_y: 1.15,
                tightening_dps: 1.6,
                smoothing_ms: 1.5,
                accel_curve: 0.10,
                stick_max_dps: 160.0,
                stick_anti_deadzone: 0.04,
                stick_curve_power: 1.08,
                ..Default::default()
            },
        },
    ]
}

/// Injects an atomic relative hardware mouse delta to Windows via SendInput.
/// Safety: caller must only invoke when live physical DualSense IMU packets are flowing.
pub fn emit_mouse_delta(dx: i32, dy: i32) {
    if dx == 0 && dy == 0 {
        return;
    }
    #[cfg(target_os = "windows")]
    unsafe {
        use std::mem::{size_of, zeroed};
        use winapi::um::winuser::{SendInput, INPUT, INPUT_MOUSE, MOUSEEVENTF_MOVE};

        let mut input: INPUT = zeroed();
        input.type_ = INPUT_MOUSE;
        {
            let mi = input.u.mi_mut();
            mi.dx = dx;
            mi.dy = dy;
            mi.dwFlags = MOUSEEVENTF_MOVE;
        }
        SendInput(1, &mut input, size_of::<INPUT>() as i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_space_projects_yaw_across_pitch_incline() {
        let mut proc = GyroProcessor::default();
        let cfg = GyroConfig {
            enabled: true,
            output_mode: GyroOutputMode::MouseDirect,
            activation: GyroActivationMode::Always,
            space: GyroSpace::PlayerSpace,
            sens_x: 1.0,
            sens_y: 1.0,
            tightening_dps: 0.0,
            smoothing_ms: 0.0,
            accel_curve: 0.0,
            auto_bias_drift: false,
            ..Default::default()
        };
        let cal = ImuFactoryCalibration::default();
        let accel = [0, 5792, -5792];
        for _ in 0..80 {
            proc.process(&cfg, [0, 0, 0], accel, &cal, 0.004, false, false, false);
        }
        let out = proc.process(&cfg, [0, -1638, 1638], accel, &cal, 0.001, false, false, false);
        assert!(out.active);
        assert!(
            (out.rate_x_dps - 141.4).abs() < 2.0,
            "expected world turn ~141.4 deg/s, got {}",
            out.rate_x_dps
        );
        assert!(out.rate_y_dps.abs() < 0.5);
    }

    #[test]
    fn tightening_dampens_tremor_without_hard_step() {
        let mut proc = GyroProcessor::default();
        let cfg = GyroConfig {
            enabled: true,
            output_mode: GyroOutputMode::MouseDirect,
            activation: GyroActivationMode::Always,
            space: GyroSpace::LocalYaw,
            sens_x: 1.0,
            sens_y: 1.0,
            tightening_dps: 2.0,
            smoothing_ms: 0.0,
            accel_curve: 0.0,
            auto_bias_drift: false,
            ..Default::default()
        };
        let out = proc.process_dps(&cfg, [0.0, -0.8, 0.0], [0.0, 1.0, 0.0], 0.001, false, false, false);
        assert!(
            (out.rate_x_dps - 0.32).abs() < 0.02,
            "expected tightened 0.32 deg/s, got {}",
            out.rate_x_dps
        );
    }

    #[test]
    fn still_calibration_removes_bias_and_auto_drift_converges() {
        let mut sess = GyroCalibrationSession::start(64);
        for _ in 0..64 {
            sess.push_sample([1.5, -2.0, 0.4]);
        }
        assert!(sess.done);
        let cal_cfg = sess.apply_to(&GyroCalibration::default());
        assert!(cal_cfg.calibrated);
        assert!((cal_cfg.bias_dps[0] - 1.5).abs() < 1e-6);
        assert!((cal_cfg.bias_dps[1] + 2.0).abs() < 1e-6);
        assert!((cal_cfg.bias_dps[2] - 0.4).abs() < 1e-6);

        let mut proc = GyroProcessor::default();
        let cfg = GyroConfig {
            enabled: true,
            output_mode: GyroOutputMode::MouseDirect,
            activation: GyroActivationMode::Always,
            space: GyroSpace::LocalYaw,
            sens_x: 1.0,
            sens_y: 1.0,
            tightening_dps: 0.0,
            smoothing_ms: 0.0,
            accel_curve: 0.0,
            auto_bias_drift: true,
            calibration: cal_cfg,
            ..Default::default()
        };
        let mut last = GyroOutput::default();
        for _ in 0..2500 {
            last = proc.process_dps(
                &cfg,
                [1.5, -2.4, 0.4],
                [0.0, 1.0, 0.0],
                0.002,
                false,
                false,
                false,
            );
        }
        assert!(
            last.rate_x_dps.abs() < 0.2,
            "thermal drift should converge toward 0, got {}",
            last.rate_x_dps
        );
    }

    #[test]
    fn subpixel_mouse_accumulates_fractional_deltas_losslessly() {
        let mut proc = GyroProcessor::default();
        let cfg = GyroConfig {
            enabled: true,
            output_mode: GyroOutputMode::MouseDirect,
            activation: GyroActivationMode::Always,
            space: GyroSpace::LocalYaw,
            sens_x: 1.0,
            sens_y: 1.0,
            tightening_dps: 0.0,
            smoothing_ms: 0.0,
            accel_curve: 0.0,
            mouse_counts_per_deg: 1.0,
            mouse_fov_scale: 1.0,
            auto_bias_drift: false,
            ..Default::default()
        };
        let mut total_dx = 0i32;
        for _ in 0..100 {
            let out = proc.process_dps(
                &cfg,
                [0.0, -330.0, 0.0],
                [0.0, 1.0, 0.0],
                0.001,
                false,
                false,
                false,
            );
            total_dx += out.mouse_dx;
        }
        assert_eq!(total_dx, 33);
    }

    #[test]
    fn stick_fusion_applies_anti_deadzone_once_on_combined_vector() {
        let (fx1, fy1) = fuse_stick_with_gyro(0.30, 0.0, 0.02, 0.0, GyroStickBlend::Additive, 0.12);
        assert!((fx1 - 0.32).abs() < 1e-9 && fy1.abs() < 1e-9);

        let (fx2, fy2) = fuse_stick_with_gyro(0.0, 0.0, 0.02, 0.0, GyroStickBlend::Additive, 0.12);
        assert!(fx2 >= 0.12 && fy2.abs() < 1e-9);

        let (fx3, fy3) = fuse_stick_with_gyro(0.0, 0.0, 0.0, 0.0, GyroStickBlend::Additive, 0.12);
        assert_eq!((fx3, fy3), (0.0, 0.0));
    }

    #[test]
    fn deactivation_resets_mouse_remainder_and_ema() {
        let mut proc = GyroProcessor::default();
        let cfg = GyroConfig {
            enabled: true,
            output_mode: GyroOutputMode::MouseDirect,
            activation: GyroActivationMode::WhileAds,
            space: GyroSpace::LocalYaw,
            sens_x: 1.0,
            sens_y: 1.0,
            tightening_dps: 0.0,
            smoothing_ms: 0.0,
            accel_curve: 0.0,
            mouse_counts_per_deg: 1.0,
            mouse_fov_scale: 1.0,
            auto_bias_drift: false,
            ..Default::default()
        };
        let a1 = proc.process_dps(&cfg, [0.0, -450.0, 0.0], [0.0, 1.0, 0.0], 0.001, true, false, false);
        let a2 = proc.process_dps(&cfg, [0.0, -450.0, 0.0], [0.0, 1.0, 0.0], 0.001, true, false, false);
        assert_eq!((a1.mouse_dx, a2.mouse_dx), (0, 0));

        let off = proc.process_dps(&cfg, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.001, false, false, false);
        assert!(!off.active && off.mouse_dx == 0);

        let re = proc.process_dps(&cfg, [0.0, -450.0, 0.0], [0.0, 1.0, 0.0], 0.001, true, false, false);
        assert_eq!(re.mouse_dx, 0);
    }
}
