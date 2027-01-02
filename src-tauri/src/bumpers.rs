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

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SwitchModuleKind {
    OemSiliconeMembrane,
    MicroswitchClicky,
    WornChatterGuard,
    RawBypass,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SwitchGroupConfig {
    pub kind: SwitchModuleKind,
    /// [0.0, 20.0] Minimum hold bridge across mid-press contact dropouts.
    pub release_hold_ms: f64,
    /// [0.0, 25.0] Post-release mechanical contact bounce blocker.
    pub chatter_guard_ms: f64,
}

impl SwitchGroupConfig {
    pub fn raw_bypass() -> Self {
        Self {
            kind: SwitchModuleKind::RawBypass,
            release_hold_ms: 0.0,
            chatter_guard_ms: 0.0,
        }
    }

    pub fn from_preset(kind: SwitchModuleKind) -> Self {
        match kind {
            SwitchModuleKind::OemSiliconeMembrane => Self {
                kind,
                release_hold_ms: 3.0,
                chatter_guard_ms: 4.0,
            },
            SwitchModuleKind::MicroswitchClicky => Self {
                kind,
                release_hold_ms: 0.0,
                chatter_guard_ms: 3.5,
            },
            SwitchModuleKind::WornChatterGuard => Self {
                kind,
                release_hold_ms: 8.0,
                chatter_guard_ms: 12.0,
            },
            SwitchModuleKind::RawBypass => Self::raw_bypass(),
            SwitchModuleKind::Custom => Self {
                kind: SwitchModuleKind::Custom,
                ..Self::from_preset(SwitchModuleKind::OemSiliconeMembrane)
            },
        }
    }

    pub fn sanitize_finite(&mut self) {
        let def = match self.kind {
            SwitchModuleKind::Custom => Self::from_preset(SwitchModuleKind::OemSiliconeMembrane),
            other => Self::from_preset(other),
        };
        self.release_hold_ms = finite_or(self.release_hold_ms, def.release_hold_ms).clamp(0.0, 20.0);
        self.chatter_guard_ms =
            finite_or(self.chatter_guard_ms, def.chatter_guard_ms).clamp(0.0, 25.0);
    }
}

impl Default for SwitchGroupConfig {
    fn default() -> Self {
        Self::from_preset(SwitchModuleKind::OemSiliconeMembrane)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct HardwareSwitchConfig {
    pub bumpers: SwitchGroupConfig,
    pub face: SwitchGroupConfig,
    pub dpad: SwitchGroupConfig,
    pub stick_clicks: SwitchGroupConfig,
    /// Single-pivot DualSense D-Pad Strict 4-Way Cardinal Priority Lock.
    pub dpad_strict_4way: bool,
    /// [0.0, 30.0] Optional accidental press guard exclusively for L3 & R3 thumbstick clicks.
    pub l3_press_guard_ms: f64,
    pub r3_press_guard_ms: f64,
}

impl HardwareSwitchConfig {
    pub fn raw_bypass() -> Self {
        Self {
            bumpers: SwitchGroupConfig::raw_bypass(),
            face: SwitchGroupConfig::raw_bypass(),
            dpad: SwitchGroupConfig::raw_bypass(),
            stick_clicks: SwitchGroupConfig::raw_bypass(),
            dpad_strict_4way: false,
            l3_press_guard_ms: 0.0,
            r3_press_guard_ms: 0.0,
        }
    }

    pub fn sanitize_finite(&mut self) {
        self.bumpers.sanitize_finite();
        self.face.sanitize_finite();
        self.dpad.sanitize_finite();
        self.stick_clicks.sanitize_finite();
        self.l3_press_guard_ms = finite_or(self.l3_press_guard_ms, 0.0).clamp(0.0, 30.0);
        self.r3_press_guard_ms = finite_or(self.r3_press_guard_ms, 0.0).clamp(0.0, 30.0);
    }
}

impl Default for HardwareSwitchConfig {
    fn default() -> Self {
        Self {
            bumpers: SwitchGroupConfig::from_preset(SwitchModuleKind::OemSiliconeMembrane),
            face: SwitchGroupConfig::from_preset(SwitchModuleKind::OemSiliconeMembrane),
            dpad: SwitchGroupConfig::from_preset(SwitchModuleKind::OemSiliconeMembrane),
            stick_clicks: SwitchGroupConfig::from_preset(SwitchModuleKind::OemSiliconeMembrane),
            dpad_strict_4way: false,
            l3_press_guard_ms: 0.0,
            r3_press_guard_ms: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchPresetInfo {
    pub kind: SwitchModuleKind,
    pub name: &'static str,
    pub architecture: &'static str,
    pub summary: &'static str,
    pub config: SwitchGroupConfig,
}

pub fn builtin_switch_presets() -> Vec<SwitchPresetInfo> {
    vec![
        SwitchPresetInfo {
            kind: SwitchModuleKind::OemSiliconeMembrane,
            name: "DS5 OEM Silicone Dome",
            architecture: "Conductive Silicone Rubber Pad",
            summary: "Strict 0ms press edge + 3ms mid-hold anti-drop + 4ms post-release chatter blocker.",
            config: SwitchGroupConfig::from_preset(SwitchModuleKind::OemSiliconeMembrane),
        },
        SwitchPresetInfo {
            kind: SwitchModuleKind::MicroswitchClicky,
            name: "Mouse-Click / Omron Mod",
            architecture: "Tactile Microswitch Dome",
            summary: "Crisp 0ms press & 0ms hold release with 3.5ms mechanical spring-bounce guard.",
            config: SwitchGroupConfig::from_preset(SwitchModuleKind::MicroswitchClicky),
        },
        SwitchPresetInfo {
            kind: SwitchModuleKind::WornChatterGuard,
            name: "Worn Pad / Double-Click Fix",
            architecture: "Heavy Bounce Stabilization",
            summary: "8ms anti-drop hold + 12ms post-release guard for aging or oxidizing switch contacts.",
            config: SwitchGroupConfig::from_preset(SwitchModuleKind::WornChatterGuard),
        },
        SwitchPresetInfo {
            kind: SwitchModuleKind::RawBypass,
            name: "Raw Bypass (1:1)",
            architecture: "Direct Unfiltered Bit Pass-Through",
            summary: "Bypasses all hold bridges and bounce blockers cleanly at 0ms.",
            config: SwitchGroupConfig::from_preset(SwitchModuleKind::RawBypass),
        },
    ]
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct HardwareSwitchStats {
    pub dropouts_bridged: u64,
    pub chatter_blocked: u64,
    pub dpad_diagonals_blocked: u64,
    pub stick_clicks_blocked: u64,
    pub conditioned_buttons: u16,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DigitalSwitchState {
    output: bool,
    prev_raw: bool,
    press_elapsed_ms: f64,
    release_elapsed_ms: f64,
    post_release_ms: f64,
    in_guard: bool,
    had_short_spike: bool,
}

struct SwitchStepResult {
    output: bool,
    dropout_bridged: bool,
    chatter_blocked: bool,
    stick_click_blocked: bool,
}

impl DigitalSwitchState {
    fn cancel_release_hold(&mut self) {
        if self.output {
            self.output = false;
            self.release_elapsed_ms = 0.0;
            self.press_elapsed_ms = 0.0;
        }
    }

    fn bypass(&mut self, raw: bool) -> SwitchStepResult {
        self.output = raw;
        self.prev_raw = raw;
        self.press_elapsed_ms = 0.0;
        self.release_elapsed_ms = 0.0;
        self.post_release_ms = 0.0;
        self.in_guard = false;
        self.had_short_spike = false;
        SwitchStepResult {
            output: raw,
            dropout_bridged: false,
            chatter_blocked: false,
            stick_click_blocked: false,
        }
    }

    fn step(
        &mut self,
        raw: bool,
        press_guard_ms: f64,
        release_hold_ms: f64,
        chatter_guard_ms: f64,
        dt_ms: f64,
    ) -> SwitchStepResult {
        let dt = dt_ms.clamp(0.05, 50.0);
        let p_guard = press_guard_ms.clamp(0.0, 30.0);
        let r_hold = release_hold_ms.clamp(0.0, 20.0);
        let c_guard = chatter_guard_ms.clamp(0.0, 25.0);

        if self.in_guard {
            self.post_release_ms += dt;
            if self.post_release_ms >= c_guard {
                self.in_guard = false;
                self.post_release_ms = 0.0;
            }
        }

        let raw_rising = raw && !self.prev_raw;
        self.prev_raw = raw;
        let mut dropout_bridged = false;
        let mut chatter_blocked = false;
        let mut stick_click_blocked = false;

        if self.output {
            if raw {
                if self.release_elapsed_ms > 0.0 {
                    dropout_bridged = true;
                    self.release_elapsed_ms = 0.0;
                }
            } else if r_hold <= 1e-6 {
                self.output = false;
                self.release_elapsed_ms = 0.0;
                self.post_release_ms = 0.0;
                self.in_guard = c_guard > 0.0;
            } else {
                self.release_elapsed_ms += dt;
                if self.release_elapsed_ms >= r_hold {
                    self.output = false;
                    self.release_elapsed_ms = 0.0;
                    self.press_elapsed_ms = 0.0;
                    self.post_release_ms = 0.0;
                    self.in_guard = c_guard > 0.0;
                }
            }
        } else if self.in_guard {
            if raw_rising {
                chatter_blocked = true;
            }
            self.press_elapsed_ms = 0.0;
        } else if raw {
            if p_guard <= 1e-6 {
                self.output = true;
                self.press_elapsed_ms = 0.0;
                self.release_elapsed_ms = 0.0;
            } else {
                self.had_short_spike = true;
                self.press_elapsed_ms += dt;
                if self.press_elapsed_ms >= p_guard {
                    self.output = true;
                    self.had_short_spike = false;
                    self.press_elapsed_ms = 0.0;
                    self.release_elapsed_ms = 0.0;
                }
            }
        } else {
            if self.had_short_spike {
                stick_click_blocked = true;
                self.had_short_spike = false;
            }
            self.press_elapsed_ms = 0.0;
        }

        SwitchStepResult {
            output: self.output,
            dropout_bridged,
            chatter_blocked,
            stick_click_blocked,
        }
    }
}

/// Shared 12-channel digital hardware switch matrix:
/// L1/R1 (2) + Square/Cross/Circle/Triangle (4) + D-Pad Up/Right/Down/Left (4) + L3/R3 (2).
#[derive(Debug, Clone, Copy, Default)]
pub struct HardwareSwitchMatrix {
    bumpers: [DigitalSwitchState; 2],
    face: [DigitalSwitchState; 4],
    dpad: [DigitalSwitchState; 4],
    stick_clicks: [DigitalSwitchState; 2],
    latched_dpad: Option<usize>,
    prev_diag_suppressed: bool,
    prev_dpad_in: [bool; 4],
    stats: HardwareSwitchStats,
}

#[inline]
fn decode_dpad_cardinals(hat: u16) -> [bool; 4] {
    [
        matches!(hat, 0 | 1 | 7), // Up
        matches!(hat, 1 | 2 | 3), // Right
        matches!(hat, 3 | 4 | 5), // Down
        matches!(hat, 5 | 6 | 7), // Left
    ]
}

#[inline]
fn encode_dpad_hat(dirs: [bool; 4]) -> u16 {
    match dirs {
        [true, false, false, false] => 0,
        [true, true, false, false] => 1,
        [false, true, false, false] => 2,
        [false, true, true, false] => 3,
        [false, false, true, false] => 4,
        [false, false, true, true] => 5,
        [false, false, false, true] => 6,
        [true, false, false, true] => 7,
        _ => 8,
    }
}

impl HardwareSwitchMatrix {
    pub fn reset_stats(&mut self) {
        let cur_btns = self.stats.conditioned_buttons;
        self.stats = HardwareSwitchStats {
            conditioned_buttons: cur_btns,
            ..HardwareSwitchStats::default()
        };
    }

    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    pub fn stats(&self) -> HardwareSwitchStats {
        self.stats
    }

    /// Synchronizes an externally stabilized bumper (L1=0, R1=1) into Switch Monitor telemetry
    /// so merged profile+hardware stabilization avoids double-counting or serial timer stacking.
    pub fn sync_external_bumper(
        &mut self,
        idx: usize,
        conditioned_pressed: bool,
        dropout_bridged: bool,
        chatter_blocked: bool,
    ) {
        let mask = match idx {
            0 => 0x0100,
            1 => 0x0200,
            _ => return,
        };
        if conditioned_pressed {
            self.stats.conditioned_buttons |= mask;
        } else {
            self.stats.conditioned_buttons &= !mask;
        }
        if dropout_bridged {
            self.stats.dropouts_bridged += 1;
        }
        if chatter_blocked {
            self.stats.chatter_blocked += 1;
        }
    }

    fn accum(&mut self, res: &SwitchStepResult) {
        if res.dropout_bridged {
            self.stats.dropouts_bridged += 1;
        }
        if res.chatter_blocked {
            self.stats.chatter_blocked += 1;
        }
        if res.stick_click_blocked {
            self.stats.stick_clicks_blocked += 1;
        }
    }

    /// Processes the 12 switch channels while leaving Create (0x1000), Options (0x2000),
    /// and L2/R2 trigger flags (0x0400/0x0800) untouched.
    pub fn process_buttons(
        &mut self,
        raw_buttons: u16,
        cfg: &HardwareSwitchConfig,
        l1_bypass: bool,
        r1_bypass: bool,
        dt_ms: f64,
    ) -> (u16, HardwareSwitchStats) {
        // 1. Bumpers L1 (0x0100) / R1 (0x0200): strictly 0ms press guard, honoring Pure Raw (0ms).
        let l1_raw = (raw_buttons & 0x0100) != 0;
        let r1_raw = (raw_buttons & 0x0200) != 0;
        let l1_res = if l1_bypass || cfg.bumpers.kind == SwitchModuleKind::RawBypass {
            self.bumpers[0].bypass(l1_raw)
        } else {
            self.bumpers[0].step(
                l1_raw,
                0.0,
                cfg.bumpers.release_hold_ms,
                cfg.bumpers.chatter_guard_ms,
                dt_ms,
            )
        };
        let r1_res = if r1_bypass || cfg.bumpers.kind == SwitchModuleKind::RawBypass {
            self.bumpers[1].bypass(r1_raw)
        } else {
            self.bumpers[1].step(
                r1_raw,
                0.0,
                cfg.bumpers.release_hold_ms,
                cfg.bumpers.chatter_guard_ms,
                dt_ms,
            )
        };
        self.accum(&l1_res);
        self.accum(&r1_res);

        // 2. Face buttons: Square (0x0010), Cross (0x0020), Circle (0x0040), Triangle (0x0080).
        const FACE_MASKS: [u16; 4] = [0x0010, 0x0020, 0x0040, 0x0080];
        let mut face_out_bits = 0u16;
        for (idx, &mask) in FACE_MASKS.iter().enumerate() {
            let pressed = (raw_buttons & mask) != 0;
            let res = if cfg.face.kind == SwitchModuleKind::RawBypass {
                self.face[idx].bypass(pressed)
            } else {
                self.face[idx].step(
                    pressed,
                    0.0,
                    cfg.face.release_hold_ms,
                    cfg.face.chatter_guard_ms,
                    dt_ms,
                )
            };
            self.accum(&res);
            if res.output {
                face_out_bits |= mask;
            }
        }

        // 3. D-Pad (0x000F): optional Strict 4-Way Cardinal Priority Lock + instant tail cancellation.
        let raw_card = decode_dpad_cardinals(raw_buttons & 0x000F);
        let active_cnt = raw_card.iter().filter(|&&b| b).count();
        let cond_in = if cfg.dpad_strict_4way {
            if active_cnt == 0 {
                self.latched_dpad = None;
                self.prev_diag_suppressed = false;
                [false; 4]
            } else if active_cnt == 1 {
                let d = raw_card.iter().position(|&b| b).unwrap_or(0);
                self.latched_dpad = Some(d);
                self.prev_diag_suppressed = false;
                raw_card
            } else {
                let keep = match self.latched_dpad {
                    Some(d) if raw_card[d] => d,
                    _ => [3usize, 1, 0, 2]
                        .into_iter()
                        .find(|&idx| raw_card[idx])
                        .unwrap_or(0),
                };
                self.latched_dpad = Some(keep);
                if !self.prev_diag_suppressed {
                    self.stats.dpad_diagonals_blocked += 1;
                    self.prev_diag_suppressed = true;
                }
                let mut only = [false; 4];
                only[keep] = true;
                only
            }
        } else {
            self.latched_dpad = None;
            self.prev_diag_suppressed = false;
            raw_card
        };

        let newly_active_any = (0..4).any(|i| cond_in[i] && !self.prev_dpad_in[i]);
        self.prev_dpad_in = cond_in;
        if newly_active_any {
            for i in 0..4 {
                if !cond_in[i] {
                    self.dpad[i].cancel_release_hold();
                }
            }
        }

        let mut dpad_out = [false; 4];
        for i in 0..4 {
            let res = if cfg.dpad.kind == SwitchModuleKind::RawBypass {
                self.dpad[i].bypass(cond_in[i])
            } else {
                self.dpad[i].step(
                    cond_in[i],
                    0.0,
                    cfg.dpad.release_hold_ms,
                    cfg.dpad.chatter_guard_ms,
                    dt_ms,
                )
            };
            self.accum(&res);
            dpad_out[i] = res.output;
        }
        // Defensively clear opposing cardinals if simultaneous release tails ever coincided.
        if dpad_out[1] && dpad_out[3] {
            if cond_in[1] && !cond_in[3] {
                dpad_out[3] = false;
            } else if cond_in[3] && !cond_in[1] {
                dpad_out[1] = false;
            } else {
                dpad_out[1] = false;
                dpad_out[3] = false;
            }
        }
        if dpad_out[0] && dpad_out[2] {
            if cond_in[0] && !cond_in[2] {
                dpad_out[2] = false;
            } else if cond_in[2] && !cond_in[0] {
                dpad_out[0] = false;
            } else {
                dpad_out[0] = false;
                dpad_out[2] = false;
            }
        }
        let dpad_hat = encode_dpad_hat(dpad_out);

        // 4. Stick clicks: L3 (0x4000) & R3 (0x8000) with dedicated accidental press guard.
        let l3_raw = (raw_buttons & 0x4000) != 0;
        let r3_raw = (raw_buttons & 0x8000) != 0;
        let l3_res = if cfg.stick_clicks.kind == SwitchModuleKind::RawBypass
            && cfg.l3_press_guard_ms <= 1e-6
        {
            self.stick_clicks[0].bypass(l3_raw)
        } else {
            let (rh, cg) = if cfg.stick_clicks.kind == SwitchModuleKind::RawBypass {
                (0.0, 0.0)
            } else {
                (
                    cfg.stick_clicks.release_hold_ms,
                    cfg.stick_clicks.chatter_guard_ms,
                )
            };
            self.stick_clicks[0].step(l3_raw, cfg.l3_press_guard_ms, rh, cg, dt_ms)
        };
        let r3_res = if cfg.stick_clicks.kind == SwitchModuleKind::RawBypass
            && cfg.r3_press_guard_ms <= 1e-6
        {
            self.stick_clicks[1].bypass(r3_raw)
        } else {
            let (rh, cg) = if cfg.stick_clicks.kind == SwitchModuleKind::RawBypass {
                (0.0, 0.0)
            } else {
                (
                    cfg.stick_clicks.release_hold_ms,
                    cfg.stick_clicks.chatter_guard_ms,
                )
            };
            self.stick_clicks[1].step(r3_raw, cfg.r3_press_guard_ms, rh, cg, dt_ms)
        };
        self.accum(&l3_res);
        self.accum(&r3_res);

        // Preserve untouched Create (0x1000), Options (0x2000), and raw L2/R2 bits (0x0400/0x0800).
        let passthrough = raw_buttons & (0x1000 | 0x2000 | 0x0400 | 0x0800);
        let mut out_buttons = passthrough | dpad_hat | face_out_bits;
        if l1_res.output {
            out_buttons |= 0x0100;
        }
        if r1_res.output {
            out_buttons |= 0x0200;
        }
        if l3_res.output {
            out_buttons |= 0x4000;
        }
        if r3_res.output {
            out_buttons |= 0x8000;
        }

        self.stats.conditioned_buttons = out_buttons;
        (out_buttons, self.stats)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BumperState {
    pub output_pressed: bool,
    prev_raw: bool,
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
        self.process_with_hardware_step(
            raw_pressed,
            cfg,
            &SwitchGroupConfig::from_preset(SwitchModuleKind::RawBypass),
            dt_ms,
        )
        .0
    }

    /// Processes a raw digital bumper using unified `.max(profile, hardware)` hold/chatter limits
    /// so timers never stack serially and `press_deadzone_ms` sees true physical press durations.
    /// Returns `(output, dropout_bridged_tick, chatter_blocked_tick)`.
    pub fn process_with_hardware_step(
        &mut self,
        raw_pressed: bool,
        cfg: &BumperConfig,
        hw: &SwitchGroupConfig,
        dt_ms: f64,
    ) -> (BumperOutput, bool, bool) {
        let dt = dt_ms.clamp(0.05, 50.0);
        let raw_rising = raw_pressed && !self.prev_raw;
        self.prev_raw = raw_pressed;

        if !cfg.stabilizer_enabled {
            self.output_pressed = raw_pressed;
            self.press_elapsed_ms = 0.0;
            self.active_elapsed_ms = 0.0;
            self.release_elapsed_ms = 0.0;
            self.in_guard = false;
            let (out_pressed, held_pressed, turbo_active) = self.apply_turbo(raw_pressed, cfg, dt);
            return (
                BumperOutput {
                    raw_pressed,
                    out_pressed,
                    held_pressed,
                    turbo_active,
                    dropouts_bridged: self.dropouts_bridged,
                    max_dropout_ms: self.max_dropout_ms,
                },
                false,
                false,
            );
        }

        let hw_hold = if hw.kind == SwitchModuleKind::RawBypass {
            0.0
        } else {
            hw.release_hold_ms.clamp(0.0, 20.0)
        };
        let hw_chatter = if hw.kind == SwitchModuleKind::RawBypass {
            0.0
        } else {
            hw.chatter_guard_ms.clamp(0.0, 20.0)
        };
        let deadzone_ms = cfg.press_deadzone_ms.clamp(0.0, 30.0);
        let anti_dz_ms = cfg.anti_deadzone_ms.clamp(0.0, 60.0);
        let hold_ms = cfg.release_hold_ms.max(hw_hold).clamp(0.0, 60.0);
        let guard_ms = cfg.chatter_guard_ms.max(hw_chatter).clamp(0.0, 20.0);

        let mut dropout_bridged_tick = false;
        let mut chatter_blocked_tick = false;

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
                    dropout_bridged_tick = true;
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
        } else if self.in_guard {
            if raw_rising {
                chatter_blocked_tick = true;
            }
            self.press_elapsed_ms = 0.0;
        } else if raw_pressed {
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

        (
            BumperOutput {
                raw_pressed,
                out_pressed,
                held_pressed,
                turbo_active,
                dropouts_bridged: self.dropouts_bridged,
                max_dropout_ms: self.max_dropout_ms,
            },
            dropout_bridged_tick,
            chatter_blocked_tick,
        )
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

    #[test]
    fn switch_matrix_zero_delay_press_chords_and_chatter_lockout() {
        let mut matrix = HardwareSwitchMatrix::default();
        let cfg = HardwareSwitchConfig::default(); // OemSiliconeMembrane (3ms hold, 4ms chatter, 0ms press)

        // Triangle + Circle + Square + Options all register on frame 1 (0 ms press delay)
        let chord = 0x0008 | 0x0080 | 0x0040 | 0x0010 | 0x2000;
        let (out1, _) = matrix.process_buttons(chord, &cfg, false, false, 1.0);
        assert_eq!(out1, chord);

        // 2.5 ms dropout on Square bridges cleanly via 3 ms release_hold_ms
        let (held, _) = matrix.process_buttons(0x0008 | 0x0080 | 0x0040 | 0x2000, &cfg, false, false, 2.5);
        assert_ne!(held & 0x0010, 0);
        let (rec, st_rec) = matrix.process_buttons(chord, &cfg, false, false, 0.5);
        assert_ne!(rec & 0x0010, 0);
        assert_eq!(st_rec.dropouts_bridged, 1);

        // Genuine release past 3 ms drops Square, then 1 ms bounce pulse is blocked once
        let _ = matrix.process_buttons(0x0008, &cfg, false, false, 3.2);
        let (bounce, st_b) = matrix.process_buttons(0x0008 | 0x0010, &cfg, false, false, 1.0);
        assert_eq!(bounce & 0x0010, 0);
        assert_eq!(st_b.chatter_blocked, 1);
        let _ = matrix.process_buttons(0x0008, &cfg, false, false, 0.5);

        // Holding cleanly past chatter window re-engages Square
        let _ = matrix.process_buttons(0x0008 | 0x0010, &cfg, false, false, 2.8);
        let (re_press, _) = matrix.process_buttons(0x0008 | 0x0010, &cfg, false, false, 1.0);
        assert_ne!(re_press & 0x0010, 0);
    }

    #[test]
    fn dpad_fast_direction_switch_cancels_release_hold_with_zero_overlap() {
        let mut matrix = HardwareSwitchMatrix::default();
        let mut cfg = HardwareSwitchConfig::default();
        cfg.dpad.release_hold_ms = 8.0;
        cfg.dpad.chatter_guard_ms = 0.0;
        cfg.dpad_strict_4way = false;

        // Press Left (6) -> release (0.5ms < 8ms hold keeps 6 alive) -> fast snap to Right (2)
        assert_eq!(matrix.process_buttons(0x0006, &cfg, false, false, 1.0).0 & 0x000F, 6);
        assert_eq!(matrix.process_buttons(0x0008, &cfg, false, false, 1.0).0 & 0x000F, 6);
        assert_eq!(
            matrix.process_buttons(0x0002, &cfg, false, false, 1.0).0 & 0x000F,
            2,
            "fast opposite switch must immediately cancel left release hold"
        );

        // Reset to neutral past 8ms then enable Strict 4-Way D-Pad lock
        let _ = matrix.process_buttons(0x0008, &cfg, false, false, 10.0);
        cfg.dpad_strict_4way = true;

        assert_eq!(matrix.process_buttons(0x0006, &cfg, false, false, 1.0).0 & 0x000F, 6);
        // Thumb rocker slips onto Down+Left (5): stays strictly locked on 6 across frames, counting 1 slip event
        let (lock1, s1) = matrix.process_buttons(0x0005, &cfg, false, false, 1.0);
        let (lock2, s2) = matrix.process_buttons(0x0005, &cfg, false, false, 1.0);
        assert_eq!(lock1 & 0x000F, 6);
        assert_eq!(lock2 & 0x000F, 6);
        assert_eq!(s1.dpad_diagonals_blocked, 1);
        assert_eq!(s2.dpad_diagonals_blocked, 1);

        // Intentionally releasing Left into Down (4) transitions immediately on tick 1
        assert_eq!(matrix.process_buttons(0x0004, &cfg, false, false, 1.0).0 & 0x000F, 4);
    }

    #[test]
    fn stick_click_r3_press_guard_and_bumper_pure_raw_override() {
        let mut matrix = HardwareSwitchMatrix::default();
        let mut cfg = HardwareSwitchConfig::default();
        cfg.r3_press_guard_ms = 12.0;

        // 8ms accidental R3 spike (4 x 2ms) is suppressed while Square still fires at 0ms
        for _ in 0..4 {
            let (out, _) = matrix.process_buttons(0x8000 | 0x0010 | 0x0008, &cfg, false, false, 2.0);
            assert_eq!(out & 0x8000, 0);
            assert_ne!(out & 0x0010, 0);
        }
        let (rel, st) = matrix.process_buttons(0x0008, &cfg, false, false, 1.0);
        assert_eq!(rel & 0x8000, 0);
        assert_eq!(st.stick_clicks_blocked, 1);

        // Sustained >= 12ms R3 press triggers cleanly
        let mut activated = false;
        for _ in 0..7 {
            let (out, _) = matrix.process_buttons(0x8000 | 0x0008, &cfg, false, false, 2.0);
            if (out & 0x8000) != 0 {
                activated = true;
            }
        }
        assert!(activated, "intentional >= 12ms R3 click must pass");

        // l1_bypass skips upstream 3ms release hold on L1 for Pure Raw (0ms)
        let _ = matrix.process_buttons(0x0100 | 0x0008, &cfg, true, false, 1.0);
        let (l1_drop, _) = matrix.process_buttons(0x0008, &cfg, true, false, 1.0);
        assert_eq!(l1_drop & 0x0100, 0, "l1_bypass must drop L1 with 0ms hold");
    }

    #[test]
    fn bumper_hardware_merge_prevents_serial_hold_stack_and_brush_inflation() {
        let mut st = BumperState::default();
        let cfg = BumperConfig {
            stabilizer_enabled: true,
            press_deadzone_ms: 0.0,
            anti_deadzone_ms: 12.0,
            release_hold_ms: 6.0,
            chatter_guard_ms: 0.0,
            turbo_enabled: false,
            turbo_rate_hz: 20.0,
            turbo_duty_pct: 50.0,
            continuous_trigger: false,
        };
        let hw_oem = SwitchGroupConfig::from_preset(SwitchModuleKind::OemSiliconeMembrane);

        // Hold cleanly past 12ms anti-deadzone
        for _ in 0..15 {
            assert!(st.process_with_hardware_step(true, &cfg, &hw_oem, 1.0).0.out_pressed);
        }
        // Release: max(6.0, 3.0) == 6.0 ms (NOT 9.0 ms serial stack)
        for ms in 1..6 {
            let (out, _, _) = st.process_with_hardware_step(false, &cfg, &hw_oem, 1.0);
            assert!(out.out_pressed, "must stay held at {ms}ms < 6ms");
        }
        let (dropped, _, _) = st.process_with_hardware_step(false, &cfg, &hw_oem, 1.0);
        assert!(
            !dropped.out_pressed,
            "hold must drop at 6ms without serial 3+6=9ms stacking"
        );

        // 2ms accidental brush under press_deadzone_ms=4.0 must be rejected even with OEM 3ms hold
        let mut brush_st = BumperState::default();
        let brush_cfg = BumperConfig {
            press_deadzone_ms: 4.0,
            ..cfg.clone()
        };
        assert!(!brush_st.process_with_hardware_step(true, &brush_cfg, &hw_oem, 1.0).0.out_pressed);
        assert!(!brush_st.process_with_hardware_step(true, &brush_cfg, &hw_oem, 1.0).0.out_pressed);
        for _ in 0..6 {
            assert!(!brush_st.process_with_hardware_step(false, &brush_cfg, &hw_oem, 1.0).0.out_pressed);
        }

        // Pure Raw (stabilizer_enabled = false) bypasses even WornChatterGuard hold/chatter
        let mut raw_st = BumperState::default();
        let raw_cfg = BumperConfig {
            stabilizer_enabled: false,
            ..cfg.clone()
        };
        let hw_worn = SwitchGroupConfig::from_preset(SwitchModuleKind::WornChatterGuard);
        assert!(raw_st.process_with_hardware_step(true, &raw_cfg, &hw_worn, 1.0).0.out_pressed);
        assert!(!raw_st.process_with_hardware_step(false, &raw_cfg, &hw_worn, 1.0).0.out_pressed);

        // WornChatterGuard (8ms hold, 12ms guard) bridges a 5ms dropout cleanly and updates counts
        let mut worn_st = BumperState::default();
        for _ in 0..15 {
            let _ = worn_st.process_with_hardware_step(true, &cfg, &hw_worn, 1.0);
        }
        for _ in 0..5 {
            assert!(worn_st.process_with_hardware_step(false, &cfg, &hw_worn, 1.0).0.out_pressed);
        }
        let (rec, bridged, _) = worn_st.process_with_hardware_step(true, &cfg, &hw_worn, 1.0);
        assert!(rec.out_pressed && bridged && rec.dropouts_bridged == 1);

        // Genuine release past 8ms triggers 12ms chatter guard and flags bounce
        for _ in 0..8 {
            let _ = worn_st.process_with_hardware_step(false, &cfg, &hw_worn, 1.0);
        }
        let (bounce_out, _, chatter_hit) =
            worn_st.process_with_hardware_step(true, &cfg, &hw_worn, 2.0);
        assert!(!bounce_out.out_pressed && chatter_hit);
    }
}
