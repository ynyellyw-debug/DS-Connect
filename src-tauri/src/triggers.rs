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
        let raw_norm = (raw as f64 / 255.0).clamp(0.0, 1.0);
        let (d_in, d_out, a_in, a_out) = self.sanitized_deadzone();
        let dt = dt_ms.clamp(0.0, 50.0);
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
        let rel_hold = match self.hair_mode {
            HairTriggerMode::Adaptive => 0.0,
            _ => self.release_hold_ms.clamp(0.0, 40.0),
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

        let out_u8 = (final_norm * 255.0).round().clamp(0.0, 255.0) as u8;
        TriggerOutput {
            raw_norm,
            out_norm: final_norm,
            out_u8,
            actuated: out_u8 > 0,
            held_actuated,
            turbo_active,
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
}
