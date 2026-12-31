use serde::{Deserialize, Serialize};

use crate::dsp::finite_or;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BumperConfig {
    /// Enables time-domain Deadzone, Anti-Deadzone, and Anti-Drop stabilization for L1/R1.
    pub stabilizer_enabled: bool,
    /// Bumper Deadzone (ms): minimum continuous press time before firing (0 ms = instant, >0 filters accidental taps).
    #[serde(default)]
    pub press_deadzone_ms: f64,
    /// Bumper Anti-Deadzone (ms): minimum guaranteed active pulse once actuated so light taps always register in-game.
    #[serde(default = "default_anti_deadzone_ms")]
    pub anti_deadzone_ms: f64,
    /// Minimum release duration (ms) before dropping output (bridges micro-dropouts mid-spray).
    pub release_hold_ms: f64,
    /// Guard window (ms) after a genuine release to block switch contact bounce double-taps.
    pub chatter_guard_ms: f64,
    /// Rapid-fire turbo oscillator (converts semi-auto hold into repeating press pulses at up to 30 Hz).
    #[serde(default)]
    pub turbo_enabled: bool,
    /// Repeat cadence in pulses per second [1..30 Hz] when turbo_enabled is active.
    #[serde(default = "default_turbo_rate_hz")]
    pub turbo_rate_hz: f64,
    /// Active pulse width percentage [25..75%] of each cycle.
    #[serde(default = "default_turbo_duty_pct")]
    pub turbo_duty_pct: f64,
    /// Latches continuous rapid-fire on one tap until tapped again (GameSir Continuous Trigger mode).
    #[serde(default)]
    pub continuous_trigger: bool,
}

fn default_anti_deadzone_ms() -> f64 {
    12.0
}

pub fn default_turbo_rate_hz() -> f64 {
    20.0
}

pub fn default_turbo_duty_pct() -> f64 {
    50.0
}

impl BumperConfig {
    pub fn sanitize_finite(&mut self) {
        self.press_deadzone_ms = finite_or(self.press_deadzone_ms, 0.0);
        self.anti_deadzone_ms = finite_or(self.anti_deadzone_ms, default_anti_deadzone_ms());
        self.release_hold_ms = finite_or(self.release_hold_ms, 0.0);
        self.chatter_guard_ms = finite_or(self.chatter_guard_ms, 0.0);
        self.turbo_rate_hz = finite_or(self.turbo_rate_hz, default_turbo_rate_hz());
        self.turbo_duty_pct = finite_or(self.turbo_duty_pct, default_turbo_duty_pct());
    }
}

/// Shared rapid-fire pulse generator (1-30 Hz square wave + optional 1-Tap Continuous lock)
/// reused across digital Bumpers (L1/R1) and analog/hair Triggers (L2/R2).
#[derive(Debug, Clone, Copy, Default)]
pub struct TurboPulseState {
    prev_engaged: bool,
    continuous_latched: bool,
    turbo_phase_ms: f64,
}

impl TurboPulseState {
    /// Steps the pulse oscillator; returns `(pulse_high, held_engaged, turbo_active)`.
    pub fn step(
        &mut self,
        engaged: bool,
        enabled: bool,
        rate_hz: f64,
        duty_pct: f64,
        continuous: bool,
        dt: f64,
    ) -> (bool, bool, bool) {
        let rising = engaged && !self.prev_engaged;
        self.prev_engaged = engaged;

        if !enabled || rate_hz < 1.0 {
            self.continuous_latched = false;
            self.turbo_phase_ms = 0.0;
            return (engaged, engaged, false);
        }

        let held = if continuous {
            if rising {
                self.continuous_latched = !self.continuous_latched;
            }
            self.continuous_latched
        } else {
            self.continuous_latched = false;
            engaged
        };

        if !held {
            self.turbo_phase_ms = 0.0;
            return (false, false, false);
        }

        let rate = rate_hz.clamp(1.0, 30.0);
        let period_ms = 1000.0 / rate;
        let duty = duty_pct.clamp(25.0, 75.0) / 100.0;
        let on_ms = (period_ms * duty).clamp(8.0, (period_ms - 8.0).max(8.0));
        let pulse_high = self.turbo_phase_ms < on_ms;
        self.turbo_phase_ms = (self.turbo_phase_ms + dt) % period_ms;
        (pulse_high, true, true)
    }
}

impl Default for BumperConfig {
    fn default() -> Self {
        Self {
            stabilizer_enabled: true,
            press_deadzone_ms: 0.0,
            anti_deadzone_ms: 12.0,
            release_hold_ms: 6.0,
            chatter_guard_ms: 0.0,
            turbo_enabled: false,
            turbo_rate_hz: 20.0,
            turbo_duty_pct: 50.0,
            continuous_trigger: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BumperState {
    pub output_pressed: bool,
    press_elapsed_ms: f64,
    active_elapsed_ms: f64,
    release_elapsed_ms: f64,
    post_release_ms: f64,
    in_guard: bool,
    turbo: TurboPulseState,
    pub dropouts_bridged: u64,
    pub max_dropout_ms: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct BumperOutput {
    pub raw_pressed: bool,
    pub out_pressed: bool,
    #[serde(default)]
    pub held_pressed: bool,
    #[serde(default)]
    pub turbo_active: bool,
    pub dropouts_bridged: u64,
    pub max_dropout_ms: f64,
}

impl Default for BumperOutput {
    fn default() -> Self {
        Self {
            raw_pressed: false,
            out_pressed: false,
            held_pressed: false,
            turbo_active: false,
            dropouts_bridged: 0,
            max_dropout_ms: 0.0,
        }
    }
}

impl BumperState {
    fn apply_turbo(&mut self, stabilized_pressed: bool, cfg: &BumperConfig, dt: f64) -> (bool, bool, bool) {
        self.turbo.step(
            stabilized_pressed,
            cfg.turbo_enabled,
            cfg.turbo_rate_hz,
            cfg.turbo_duty_pct,
            cfg.continuous_trigger,
            dt,
        )
    }

    /// Processes a raw digital bumper state with optional Deadzone/Anti-Drop stabilization and Turbo rapid-fire.
    pub fn process(&mut self, raw_pressed: bool, cfg: &BumperConfig, dt_ms: f64) -> BumperOutput {
        let dt = dt_ms.clamp(0.05, 50.0);
        if !cfg.stabilizer_enabled {
            self.output_pressed = raw_pressed;
            self.press_elapsed_ms = 0.0;
            self.active_elapsed_ms = 0.0;
            self.release_elapsed_ms = 0.0;
            self.in_guard = false;
            let (out_pressed, held_pressed, turbo_active) = self.apply_turbo(raw_pressed, cfg, dt);
            return BumperOutput {
                raw_pressed,
                out_pressed,
                held_pressed,
                turbo_active,
                dropouts_bridged: self.dropouts_bridged,
                max_dropout_ms: self.max_dropout_ms,
            };
        }

        let deadzone_ms = cfg.press_deadzone_ms.clamp(0.0, 30.0);
        let anti_dz_ms = cfg.anti_deadzone_ms.clamp(0.0, 60.0);
        let hold_ms = cfg.release_hold_ms.clamp(0.0, 60.0);
        let guard_ms = cfg.chatter_guard_ms.clamp(0.0, 20.0);

        if self.in_guard {
            self.post_release_ms += dt;
            if self.post_release_ms >= guard_ms {
                self.in_guard = false;
            }
        }

        if self.output_pressed {
            self.active_elapsed_ms += dt;
            if raw_pressed {
                if self.release_elapsed_ms > 0.0 {
                    self.dropouts_bridged += 1;
                    if self.release_elapsed_ms > self.max_dropout_ms {
                        self.max_dropout_ms = self.release_elapsed_ms;
                    }
                }
                self.release_elapsed_ms = 0.0;
            } else {
                self.release_elapsed_ms += dt;
                if self.active_elapsed_ms >= anti_dz_ms && self.release_elapsed_ms >= hold_ms {
                    self.output_pressed = false;
                    self.press_elapsed_ms = 0.0;
                    self.active_elapsed_ms = 0.0;
                    self.release_elapsed_ms = 0.0;
                    self.post_release_ms = 0.0;
                    self.in_guard = guard_ms > 0.0;
                }
            }
        } else if raw_pressed && !self.in_guard {
            if deadzone_ms <= 0.0 {
                self.output_pressed = true;
                self.press_elapsed_ms = 0.0;
                self.active_elapsed_ms = 0.0;
                self.release_elapsed_ms = 0.0;
            } else {
                self.press_elapsed_ms += dt;
                if self.press_elapsed_ms >= deadzone_ms {
                    self.output_pressed = true;
                    self.press_elapsed_ms = 0.0;
                    self.active_elapsed_ms = 0.0;
                    self.release_elapsed_ms = 0.0;
                }
            }
        } else {
            self.press_elapsed_ms = 0.0;
        }

        let (out_pressed, held_pressed, turbo_active) =
            self.apply_turbo(self.output_pressed, cfg, dt);

        BumperOutput {
            raw_pressed,
            out_pressed,
            held_pressed,
            turbo_active,
            dropouts_bridged: self.dropouts_bridged,
            max_dropout_ms: self.max_dropout_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_stabilizer_passes_raw_state_directly() {
        let mut cfg = BumperConfig::default();
        cfg.stabilizer_enabled = false;
        let mut st = BumperState::default();
        assert!(st.process(true, &cfg, 1.0).out_pressed);
        assert!(!st.process(false, &cfg, 1.0).out_pressed);
    }

    #[test]
    fn bumper_deadzone_filters_brief_accidental_spikes() {
        let cfg = BumperConfig {
            stabilizer_enabled: true,
            press_deadzone_ms: 4.0,
            anti_deadzone_ms: 0.0,
            release_hold_ms: 0.0,
            chatter_guard_ms: 0.0,
            ..Default::default()
        };
        let mut st = BumperState::default();

        // 2ms accidental brush (< 4ms deadzone) does not trigger
        assert!(!st.process(true, &cfg, 1.0).out_pressed);
        assert!(!st.process(true, &cfg, 1.0).out_pressed);
        assert!(!st.process(false, &cfg, 1.0).out_pressed);

        // Sustained >= 4ms press triggers cleanly
        for _ in 0..3 {
            assert!(!st.process(true, &cfg, 1.0).out_pressed);
        }
        assert!(st.process(true, &cfg, 1.0).out_pressed);
    }

    #[test]
    fn bumper_anti_deadzone_holds_light_tap_for_minimum_pulse() {
        let cfg = BumperConfig {
            stabilizer_enabled: true,
            press_deadzone_ms: 0.0,
            anti_deadzone_ms: 12.0,
            release_hold_ms: 0.0,
            chatter_guard_ms: 0.0,
            ..Default::default()
        };
        let mut st = BumperState::default();

        // Single 1ms light tap actuates immediately (0ms delay)
        assert!(st.process(true, &cfg, 1.0).out_pressed);
        // Even after releasing, output stays active until 12ms minimum pulse finishes
        for _ in 0..11 {
            assert!(st.process(false, &cfg, 1.0).out_pressed);
        }
        assert!(!st.process(false, &cfg, 1.0).out_pressed);
    }

    #[test]
    fn bumper_stabilizer_bridges_dropouts_and_guards_chatter() {
        let cfg = BumperConfig {
            stabilizer_enabled: true,
            press_deadzone_ms: 0.0,
            anti_deadzone_ms: 0.0,
            release_hold_ms: 10.0,
            chatter_guard_ms: 3.0,
            ..Default::default()
        };
        let mut st = BumperState::default();

        assert!(st.process(true, &cfg, 1.0).out_pressed);
        for _ in 0..4 {
            assert!(st.process(false, &cfg, 1.0).out_pressed);
        }
        let recovered = st.process(true, &cfg, 1.0);
        assert!(recovered.out_pressed);
        assert_eq!(recovered.dropouts_bridged, 1);
        assert!((recovered.max_dropout_ms - 4.0).abs() < 1e-6);

        for _ in 0..10 {
            st.process(false, &cfg, 1.0);
        }
        assert!(!st.process(false, &cfg, 1.0).out_pressed);
        assert!(!st.process(true, &cfg, 1.0).out_pressed);
        st.process(false, &cfg, 3.5);
        assert!(st.process(true, &cfg, 1.0).out_pressed);
    }

    #[test]
    fn turbo_pulses_at_30hz_with_zero_initial_lag_and_steady_held_flag() {
        let cfg = BumperConfig {
            stabilizer_enabled: false,
            turbo_enabled: true,
            turbo_rate_hz: 30.0,
            turbo_duty_pct: 50.0,
            continuous_trigger: false,
            ..Default::default()
        };
        let mut st = BumperState::default();

        // First millisecond triggers HIGH immediately (zero startup delay)
        let first = st.process(true, &cfg, 1.0);
        assert!(first.out_pressed && first.held_pressed && first.turbo_active);

        // Over 100 ms at 30 Hz (period 33.33ms -> 3 cycles), count rising edges while hold remains steady
        let mut prev_out = first.out_pressed;
        let mut rising_edges = 1u32;
        for _ in 1..100 {
            let out = st.process(true, &cfg, 1.0);
            assert!(out.held_pressed, "anti-recoil hold flag must never flicker");
            if out.out_pressed && !prev_out {
                rising_edges += 1;
            }
            prev_out = out.out_pressed;
        }
        assert_eq!(rising_edges, 3, "expected 3 crisp cycles in 100ms at 30 Hz");

        // Releasing stops turbo & clears phase so next press fires immediately again
        let rel = st.process(false, &cfg, 1.0);
        assert!(!rel.out_pressed && !rel.held_pressed && !rel.turbo_active);
        let re_tap = st.process(true, &cfg, 1.0);
        assert!(re_tap.out_pressed);
    }

    #[test]
    fn continuous_trigger_toggles_auto_fire_on_single_tap_and_resets_cleanly() {
        let mut cfg = BumperConfig {
            stabilizer_enabled: false,
            turbo_enabled: true,
            turbo_rate_hz: 20.0,
            turbo_duty_pct: 50.0,
            continuous_trigger: true,
            ..Default::default()
        };
        let mut st = BumperState::default();

        // Tap 1 ON then release: continuous turbo keeps pulsing
        assert!(st.process(true, &cfg, 1.0).out_pressed);
        assert!(st.process(false, &cfg, 1.0).held_pressed);
        let mut saw_low = false;
        let mut saw_high = false;
        for _ in 0..60 {
            let out = st.process(false, &cfg, 1.0);
            assert!(out.held_pressed);
            if out.out_pressed { saw_high = true; } else { saw_low = true; }
        }
        assert!(saw_low && saw_high);

        // Tap 2 stops continuous trigger immediately
        let stop = st.process(true, &cfg, 1.0);
        assert!(!stop.held_pressed && !stop.out_pressed);

        // Tap again to re-arm, then disable turbo -> latch must clear immediately
        assert!(st.process(false, &cfg, 1.0).out_pressed == false);
        assert!(st.process(true, &cfg, 1.0).held_pressed);
        cfg.turbo_enabled = false;
        let killed = st.process(false, &cfg, 1.0);
        assert!(!killed.held_pressed && !killed.out_pressed && !killed.turbo_active);
    }
}
