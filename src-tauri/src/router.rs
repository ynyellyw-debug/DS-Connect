use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use vigem_client::{Client as VigemClient, DS4Report, DualShock4Wired, TargetId};

use crate::bumpers::{
    BumperConfig, BumperOutput, BumperState, HardwareSwitchMatrix, HardwareSwitchStats,
};
use crate::dsp::{
    compute_rim_gains, denormalize_u8, denormalize_u8_sub_lsb, eval_bit_zones_at_weight,
    normalize_axis, quantize_norm, AnalogModuleConfig, AnalogModuleKind, CombatInputSignals,
    LowLatencyConfig, StickCalibration, StickConfig, StickFilterState, StickOutput,
    RIM_CAL_SECTORS,
};
use crate::dualsense::{
    build_led_output_report, build_motor_quiesce_report, build_trigger_stop_report,
    evaluate_lightbar_rgb, firmware_dt_secs, is_dualsense_pid, parse_firmware_info_report,
    parse_imu_calibration_report, parse_input_report, DualSenseFirmwareInfo, DualSenseInput,
    ImuFactoryCalibration, LightbarConfig, Transport, SONY_VID,
};
use crate::gyro::{
    emit_mouse_delta, fuse_stick_with_gyro, GyroCalibration, GyroCalibrationSession,
    GyroCalibrationSnapshot, GyroConfig, GyroOutput, GyroOutputMode, GyroProcessor,
};
use crate::profiles::{default_store_path, load_from_path, save_to_path, ProfileStore};
use crate::triggers::{PhysicalTriggerStop, TriggerConfig, TriggerOutput, TriggerState};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OutputMode {
    VirtualDs4,
    NativePassThrough,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StickSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileState {
    pub name: String,
    pub output_mode: OutputMode,
    pub left_stick: StickConfig,
    pub right_stick: StickConfig,
    #[serde(default)]
    pub left_trigger: TriggerConfig,
    #[serde(default)]
    pub right_trigger: TriggerConfig,
    #[serde(default)]
    pub left_bumper: BumperConfig,
    #[serde(default)]
    pub right_bumper: BumperConfig,
    #[serde(default)]
    pub gyro: GyroConfig,
    #[serde(default)]
    pub lightbar: LightbarConfig,
}

impl Default for ProfileState {
    fn default() -> Self {
        Self {
            name: "Steady Beam Treshold 1".to_string(),
            output_mode: OutputMode::VirtualDs4,
            left_stick: StickConfig::default(),
            right_stick: StickConfig::default(),
            left_trigger: TriggerConfig::default(),
            right_trigger: TriggerConfig::default(),
            left_bumper: BumperConfig::default(),
            right_bumper: BumperConfig::default(),
            gyro: GyroConfig::default(),
            lightbar: LightbarConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WaveSample {
    pub rx: i8,
    pub ry: i8,
    pub fx: i8,
    pub fy: i8,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CalibrationPhase {
    Idle,
    Neutral,
    Cardinal,
    RimSweep,
    Done,
}

impl Default for CalibrationPhase {
    fn default() -> Self {
        Self::Idle
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationSnapshot {
    pub active_side: Option<StickSide>,
    pub phase: CalibrationPhase,
    pub neutral_progress: f64,
    pub jitter_x_lsb: f64,
    pub jitter_y_lsb: f64,
    pub sampled_cx: f64,
    pub sampled_cy: f64,
    pub cardinal_step: u8,
    pub cardinal_done: [bool; 4],
    pub cardinal_min_x: f64,
    pub cardinal_max_x: f64,
    pub cardinal_min_y: f64,
    pub cardinal_max_y: f64,
    pub cardinal_holding: bool,
    pub rim_max: Vec<f64>,
    pub rim_coverage_pct: f64,
    pub err_before_pct: f64,
    pub err_after_pct: f64,
}

impl Default for CalibrationSnapshot {
    fn default() -> Self {
        Self {
            active_side: None,
            phase: CalibrationPhase::Idle,
            neutral_progress: 0.0,
            jitter_x_lsb: 0.0,
            jitter_y_lsb: 0.0,
            sampled_cx: 128.0,
            sampled_cy: 128.0,
            cardinal_step: 0,
            cardinal_done: [false; 4],
            cardinal_min_x: 0.0,
            cardinal_max_x: 255.0,
            cardinal_min_y: 0.0,
            cardinal_max_y: 255.0,
            cardinal_holding: false,
            rim_max: vec![0.0; RIM_CAL_SECTORS],
            rim_coverage_pct: 0.0,
            err_before_pct: 0.0,
            err_after_pct: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CalibrationSession {
    pub side: StickSide,
    pub phase: CalibrationPhase,
    neutral_target: u32,
    neutral_count: u32,
    sum_x: f64,
    sum_y: f64,
    n_min_x: u8,
    n_max_x: u8,
    n_min_y: u8,
    n_max_y: u8,
    pub sampled_cx: f64,
    pub sampled_cy: f64,
    pub cardinal_step: u8,
    pub cardinal_done: [bool; 4],
    pub cardinal_holding: bool,
    pub cardinal_min_x: f64,
    pub cardinal_max_x: f64,
    pub cardinal_min_y: f64,
    pub cardinal_max_y: f64,
    pub rim_max: [f64; RIM_CAL_SECTORS],
}

impl CalibrationSession {
    pub fn start(side: StickSide, neutral_target: u32) -> Self {
        Self {
            side,
            phase: CalibrationPhase::Neutral,
            neutral_target: neutral_target.max(16),
            neutral_count: 0,
            sum_x: 0.0,
            sum_y: 0.0,
            n_min_x: 255,
            n_max_x: 0,
            n_min_y: 255,
            n_max_y: 0,
            sampled_cx: 128.0,
            sampled_cy: 128.0,
            cardinal_step: 0,
            cardinal_done: [false; 4],
            cardinal_holding: false,
            cardinal_min_x: 128.0,
            cardinal_max_x: 128.0,
            cardinal_min_y: 128.0,
            cardinal_max_y: 128.0,
            rim_max: [0.0; RIM_CAL_SECTORS],
        }
    }

    pub fn push_sample(&mut self, rx: u8, ry: u8) {
        let fx = rx as f64;
        let fy = ry as f64;
        match self.phase {
            CalibrationPhase::Neutral => {
                self.sum_x += fx;
                self.sum_y += fy;
                self.n_min_x = self.n_min_x.min(rx);
                self.n_max_x = self.n_max_x.max(rx);
                self.n_min_y = self.n_min_y.min(ry);
                self.n_max_y = self.n_max_y.max(ry);
                self.neutral_count += 1;
                self.sampled_cx = self.sum_x / self.neutral_count as f64;
                self.sampled_cy = self.sum_y / self.neutral_count as f64;
                if self.neutral_count >= self.neutral_target {
                    self.cardinal_min_x = self.sampled_cx;
                    self.cardinal_max_x = self.sampled_cx;
                    self.cardinal_min_y = self.sampled_cy;
                    self.cardinal_max_y = self.sampled_cy;
                    self.cardinal_step = 0;
                    self.cardinal_holding = false;
                    self.phase = CalibrationPhase::Cardinal;
                }
            }
            CalibrationPhase::Cardinal => {
                match self.cardinal_step {
                    0 => {
                        // Right (+X)
                        if fx - self.sampled_cx >= 65.0 {
                            self.cardinal_holding = true;
                            self.cardinal_max_x = self.cardinal_max_x.max(fx);
                        } else if self.cardinal_holding && fx - self.sampled_cx <= 28.0 {
                            self.cardinal_done[0] = true;
                            self.cardinal_holding = false;
                            self.cardinal_step = 1;
                        }
                    }
                    1 => {
                        // Down (+Y)
                        if fy - self.sampled_cy >= 65.0 {
                            self.cardinal_holding = true;
                            self.cardinal_max_y = self.cardinal_max_y.max(fy);
                        } else if self.cardinal_holding && fy - self.sampled_cy <= 28.0 {
                            self.cardinal_done[1] = true;
                            self.cardinal_holding = false;
                            self.cardinal_step = 2;
                        }
                    }
                    2 => {
                        // Left (-X)
                        if self.sampled_cx - fx >= 65.0 {
                            self.cardinal_holding = true;
                            self.cardinal_min_x = self.cardinal_min_x.min(fx);
                        } else if self.cardinal_holding && self.sampled_cx - fx <= 28.0 {
                            self.cardinal_done[2] = true;
                            self.cardinal_holding = false;
                            self.cardinal_step = 3;
                        }
                    }
                    _ => {
                        // Up (-Y)
                        if self.sampled_cy - fy >= 65.0 {
                            self.cardinal_holding = true;
                            self.cardinal_min_y = self.cardinal_min_y.min(fy);
                        } else if self.cardinal_holding && self.sampled_cy - fy <= 28.0 {
                            self.cardinal_done[3] = true;
                            self.cardinal_holding = false;
                            self.phase = CalibrationPhase::RimSweep;
                        }
                    }
                }
            }
            CalibrationPhase::RimSweep => {
                let min_x = if self.cardinal_min_x < self.sampled_cx - 40.0 {
                    self.cardinal_min_x
                } else {
                    0.0
                };
                let max_x = if self.cardinal_max_x > self.sampled_cx + 40.0 {
                    self.cardinal_max_x
                } else {
                    255.0
                };
                let min_y = if self.cardinal_min_y < self.sampled_cy - 40.0 {
                    self.cardinal_min_y
                } else {
                    0.0
                };
                let max_y = if self.cardinal_max_y > self.sampled_cy + 40.0 {
                    self.cardinal_max_y
                } else {
                    255.0
                };
                let nx = normalize_axis(fx, self.sampled_cx, min_x, max_x);
                let ny = normalize_axis(fy, self.sampled_cy, min_y, max_y);
                let r = nx.hypot(ny);
                if r >= 0.55 {
                    let deg = ny.atan2(nx).to_degrees().rem_euclid(360.0);
                    let idx = (deg / (360.0 / RIM_CAL_SECTORS as f64)).floor() as usize
                        % RIM_CAL_SECTORS;
                    if r > self.rim_max[idx] {
                        self.rim_max[idx] = r;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn advance(&mut self) {
        match self.phase {
            CalibrationPhase::Neutral => {
                if self.neutral_count == 0 {
                    self.sampled_cx = 128.0;
                    self.sampled_cy = 128.0;
                }
                self.cardinal_min_x = self.sampled_cx;
                self.cardinal_max_x = self.sampled_cx;
                self.cardinal_min_y = self.sampled_cy;
                self.cardinal_max_y = self.sampled_cy;
                self.cardinal_step = 0;
                self.cardinal_holding = false;
                self.phase = CalibrationPhase::Cardinal;
            }
            CalibrationPhase::Cardinal => {
                let s = self.cardinal_step as usize;
                if s < 4 {
                    self.cardinal_done[s] = true;
                }
                self.cardinal_holding = false;
                if self.cardinal_step >= 3 {
                    self.phase = CalibrationPhase::RimSweep;
                } else {
                    self.cardinal_step += 1;
                }
            }
            _ => {}
        }
    }

    pub fn apply_to(&self, prev: &StickCalibration) -> StickCalibration {
        let cx = if self.neutral_count > 0 {
            (self.sampled_cx * 100.0).round() / 100.0
        } else {
            prev.center_x
        };
        let cy = if self.neutral_count > 0 {
            (self.sampled_cy * 100.0).round() / 100.0
        } else {
            prev.center_y
        };
        let min_x = if self.cardinal_min_x < cx - 40.0 {
            self.cardinal_min_x.round()
        } else {
            prev.min_x
        };
        let max_x = if self.cardinal_max_x > cx + 40.0 {
            self.cardinal_max_x.round()
        } else {
            prev.max_x
        };
        let min_y = if self.cardinal_min_y < cy - 40.0 {
            self.cardinal_min_y.round()
        } else {
            prev.min_y
        };
        let max_y = if self.cardinal_max_y > cy + 40.0 {
            self.cardinal_max_y.round()
        } else {
            prev.max_y
        };
        let covered = self.rim_max.iter().filter(|&&r| r >= 0.55).count();
        let (rim_gains, rim_cal_enabled) = if covered >= 8 {
            let (gains, _, _) = compute_rim_gains(&self.rim_max);
            (gains, true)
        } else {
            (prev.rim_gains.clone(), prev.rim_cal_enabled)
        };
        StickCalibration {
            center_x: cx,
            center_y: cy,
            min_x,
            max_x,
            min_y,
            max_y,
            neutral_trim_x: 0.0,
            neutral_trim_y: 0.0,
            up_scale: prev.up_scale,
            down_scale: prev.down_scale,
            left_scale: prev.left_scale,
            right_scale: prev.right_scale,
            rim_cal_enabled,
            rim_gains,
        }
    }

    pub fn snapshot(&self) -> CalibrationSnapshot {
        let covered = self.rim_max.iter().filter(|&&r| r >= 0.55).count();
        let (_, err_before, err_after) = if covered >= 4 {
            compute_rim_gains(&self.rim_max)
        } else {
            (Vec::new(), 0.0, 0.0)
        };
        CalibrationSnapshot {
            active_side: Some(self.side),
            phase: self.phase,
            neutral_progress: (self.neutral_count as f64 / self.neutral_target as f64).min(1.0),
            jitter_x_lsb: if self.neutral_count > 0 {
                (self.n_max_x.saturating_sub(self.n_min_x)) as f64
            } else {
                0.0
            },
            jitter_y_lsb: if self.neutral_count > 0 {
                (self.n_max_y.saturating_sub(self.n_min_y)) as f64
            } else {
                0.0
            },
            sampled_cx: self.sampled_cx,
            sampled_cy: self.sampled_cy,
            cardinal_step: self.cardinal_step,
            cardinal_done: self.cardinal_done,
            cardinal_min_x: self.cardinal_min_x,
            cardinal_max_x: self.cardinal_max_x,
            cardinal_min_y: self.cardinal_min_y,
            cardinal_max_y: self.cardinal_max_y,
            cardinal_holding: self.cardinal_holding,
            rim_max: self.rim_max.to_vec(),
            rim_coverage_pct: (covered as f64 / RIM_CAL_SECTORS as f64) * 100.0,
            err_before_pct: err_before,
            err_after_pct: err_after,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModuleProbePhase {
    #[default]
    Idle,
    IdleNoise,
    DiagonalSweep,
    ReleaseSnapback,
    Done,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ModuleProbeSnapshot {
    pub active_side: Option<StickSide>,
    pub phase: ModuleProbePhase,
    pub idle_progress: f64,
    pub sweep_coverage_pct: f64,
    pub release_count: u8,
    pub release_target: u8,
    pub idle_rms_lsb: f64,
    pub drift_span_lsb: f64,
    pub diag_err_pct: f64,
    pub rebound_pct: f64,
    pub return_vel_max: f64,
}

impl Default for ModuleProbeSnapshot {
    fn default() -> Self {
        Self {
            active_side: None,
            phase: ModuleProbePhase::Idle,
            idle_progress: 0.0,
            sweep_coverage_pct: 0.0,
            release_count: 0,
            release_target: 2,
            idle_rms_lsb: 0.0,
            drift_span_lsb: 0.0,
            diag_err_pct: 0.0,
            rebound_pct: 0.0,
            return_vel_max: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModuleProbeResult {
    pub side: StickSide,
    pub recommended_kind: AnalogModuleKind,
    pub confidence_pct: u8,
    pub reason: String,
    pub idle_rms_lsb: f64,
    pub drift_span_lsb: f64,
    pub diag_err_pct: f64,
    pub rebound_pct: f64,
    pub return_vel_max: f64,
    pub custom_config: AnalogModuleConfig,
}

pub fn classify_module_signature(
    idle_rms_lsb: f64,
    diag_err_pct: f64,
    rebound_pct: f64,
    return_vel_max: f64,
) -> (AnalogModuleKind, u8, String) {
    if idle_rms_lsb >= 0.30 {
        if diag_err_pct.abs() >= 2.2 {
            (
                AnalogModuleKind::StandardHall,
                84,
                format!(
                    "Elevated sensor noise ({idle_rms_lsb:.2} LSB) with {diag_err_pct:+.1}% diagonal variance matches planar Hall Effect."
                ),
            )
        } else {
            (
                AnalogModuleKind::AlpsPotOri,
                88,
                format!(
                    "Wiper micro-noise ({idle_rms_lsb:.2} LSB) with linear cardinals ({diag_err_pct:+.1}%) matches ALPS potentiometer."
                ),
            )
        }
    } else if rebound_pct >= 10.5 || return_vel_max >= 28.0 {
        (
            AnalogModuleKind::GinfullRs13Tmr,
            82,
            format!(
                "Low TMR noise ({idle_rms_lsb:.2} LSB) + strong spring rebound ({rebound_pct:.1}%, {return_vel_max:.1}/s) indicates light-spring Ginfull RS13 TMR."
            ),
        )
    } else if diag_err_pct.abs() < 1.2 {
        (
            AnalogModuleKind::GulikitLinearTmr,
            80,
            format!(
                "Ultra-low TMR noise ({idle_rms_lsb:.2} LSB) and balanced rim ({diag_err_pct:+.1}%) align with GuliKit Linear TMR."
            ),
        )
    } else if rebound_pct < 7.5 {
        (
            AnalogModuleKind::AknesHallPiV7,
            76,
            format!(
                "Low TMR noise ({idle_rms_lsb:.2} LSB), angular diagonal signature ({diag_err_pct:+.1}%), and firm center stop ({rebound_pct:.1}% rebound) align with Aknes HallPi V7."
            ),
        )
    } else {
        (
            AnalogModuleKind::KsilverJs13ProPlus,
            76,
            format!(
                "Low TMR noise ({idle_rms_lsb:.2} LSB) and angular diagonal curve ({diag_err_pct:+.1}%) align with K-Silver JS13Pro+."
            ),
        )
    }
}

pub fn build_custom_from_probe(
    idle_rms_lsb: f64,
    diag_err_pct: f64,
    rebound_pct: f64,
    drift_span_lsb: f64,
    base_kind: AnalogModuleKind,
) -> AnalogModuleConfig {
    let base = AnalogModuleConfig::from_preset(base_kind);
    let mut cfg = AnalogModuleConfig {
        kind: AnalogModuleKind::Custom,
        linearity_bias: base.linearity_bias,
        diagonal_balance: (-(diag_err_pct / 100.0) * 0.85).clamp(-0.12, 0.12),
        micro_stiction_comp: if idle_rms_lsb >= 0.30 {
            ((idle_rms_lsb - 0.25) * 0.22).clamp(0.04, 0.18)
        } else {
            0.0
        },
        idle_noise_lsb: if idle_rms_lsb < 0.08 {
            0.0
        } else {
            (idle_rms_lsb * 1.35).clamp(0.0, 2.0)
        },
        spring_recoil_damping: (0.95 + rebound_pct / 40.0).clamp(0.70, 1.50),
        phase_lag_comp_ms: base.phase_lag_comp_ms,
        drift_track_lsb: if idle_rms_lsb >= 0.30 {
            (drift_span_lsb * 0.5).clamp(0.60, 1.50)
        } else {
            0.0
        },
    };
    cfg.sanitize_finite();
    cfg
}

#[derive(Debug, Clone)]
pub struct ModuleProbeSession {
    pub side: StickSide,
    pub phase: ModuleProbePhase,
    cal: StickCalibration,
    idle_target: u32,
    idle_count: u32,
    idle_elapsed_s: f64,
    idle_sum_x: f64,
    idle_sum_y: f64,
    idle_min_x: u8,
    idle_max_x: u8,
    idle_min_y: u8,
    idle_max_y: u8,
    prev_idle: Option<(u8, u8)>,
    idle_diff_sq_sum: f64,
    sector_max: [f64; RIM_CAL_SECTORS],
    release_count: u8,
    release_target: u8,
    rel_prev_r: f64,
    rel_peak_r: f64,
    rel_peak_sign_x: f64,
    rel_peak_sign_y: f64,
    rel_armed: bool,
    rel_elapsed_since_drop_s: f64,
    rel_crossing_watch_s: f64,
    rel_watching_rebound: bool,
    rel_peak_vel_acc: f64,
    rebound_sum_pct: f64,
    return_vel_max: f64,
}

impl ModuleProbeSession {
    pub fn start(side: StickSide, cal: StickCalibration) -> Self {
        let mut eff_cal = cal;
        let cx = eff_cal.effective_center_x();
        let cy = eff_cal.effective_center_y();
        if (eff_cal.max_x - cx) < 40.0 || (cx - eff_cal.min_x) < 40.0 {
            eff_cal.min_x = 0.0;
            eff_cal.max_x = 255.0;
        }
        if (eff_cal.max_y - cy) < 40.0 || (cy - eff_cal.min_y) < 40.0 {
            eff_cal.min_y = 0.0;
            eff_cal.max_y = 255.0;
        }
        Self {
            side,
            phase: ModuleProbePhase::IdleNoise,
            cal: eff_cal,
            idle_target: 400,
            idle_count: 0,
            idle_elapsed_s: 0.0,
            idle_sum_x: 0.0,
            idle_sum_y: 0.0,
            idle_min_x: 255,
            idle_max_x: 0,
            idle_min_y: 255,
            idle_max_y: 0,
            prev_idle: None,
            idle_diff_sq_sum: 0.0,
            sector_max: [0.0; RIM_CAL_SECTORS],
            release_count: 0,
            release_target: 2,
            rel_prev_r: 0.0,
            rel_peak_r: 0.0,
            rel_peak_sign_x: 0.0,
            rel_peak_sign_y: 0.0,
            rel_armed: false,
            rel_elapsed_since_drop_s: 0.0,
            rel_watching_rebound: false,
            rel_crossing_watch_s: 0.0,
            rel_peak_vel_acc: 0.0,
            rebound_sum_pct: 0.0,
            return_vel_max: 0.0,
        }
    }

    fn reset_idle_capture(&mut self) {
        self.idle_count = 0;
        self.idle_elapsed_s = 0.0;
        self.idle_sum_x = 0.0;
        self.idle_sum_y = 0.0;
        self.idle_min_x = 255;
        self.idle_max_x = 0;
        self.idle_min_y = 255;
        self.idle_max_y = 0;
        self.prev_idle = None;
        self.idle_diff_sq_sum = 0.0;
    }

    fn idle_metrics(&self) -> (f64, f64) {
        let rms = if self.idle_count > 1 {
            (self.idle_diff_sq_sum / ((self.idle_count - 1) as f64 * 2.0)).sqrt()
        } else {
            0.0
        };
        let span = if self.idle_count > 0 {
            ((self.idle_max_x.saturating_sub(self.idle_min_x)) as f64)
                .max((self.idle_max_y.saturating_sub(self.idle_min_y)) as f64)
        } else {
            0.0
        };
        (rms, span)
    }

    fn diag_error_pct(&self) -> f64 {
        let mut card_sum = 0.0;
        let mut card_cnt = 0usize;
        let mut diag_sum = 0.0;
        let mut diag_cnt = 0usize;
        for (i, &val) in self.sector_max.iter().enumerate() {
            if val < 0.65 {
                continue;
            }
            let deg = (i as f64 + 0.5) * 5.0;
            let mod90 = deg.rem_euclid(90.0);
            if mod90 <= 12.5 || mod90 >= 77.5 {
                card_sum += val;
                card_cnt += 1;
            } else if (mod90 - 45.0).abs() <= 12.5 {
                diag_sum += val;
                diag_cnt += 1;
            }
        }
        if card_cnt == 0 || diag_cnt == 0 {
            return 0.0;
        }
        let mc = card_sum / card_cnt as f64;
        let md = diag_sum / diag_cnt as f64;
        if mc <= 1e-6 {
            0.0
        } else {
            ((md - mc) / mc) * 100.0
        }
    }

    pub fn push_sample(&mut self, rx: u8, ry: u8, dt_secs: f64) {
        let dt = dt_secs.clamp(0.0001, 0.05);
        match self.phase {
            ModuleProbePhase::IdleNoise => {
                let fx = rx as f64;
                let fy = ry as f64;
                if self.idle_count > 0 {
                    let mean_x = self.idle_sum_x / self.idle_count as f64;
                    let mean_y = self.idle_sum_y / self.idle_count as f64;
                    if (fx - mean_x).hypot(fy - mean_y) > 4.0 {
                        self.reset_idle_capture();
                        return;
                    }
                }
                if let Some((px, py)) = self.prev_idle {
                    let dx = fx - px as f64;
                    let dy = fy - py as f64;
                    self.idle_diff_sq_sum += dx * dx + dy * dy;
                }
                self.prev_idle = Some((rx, ry));
                self.idle_count += 1;
                self.idle_elapsed_s += dt;
                self.idle_sum_x += fx;
                self.idle_sum_y += fy;
                self.idle_min_x = self.idle_min_x.min(rx);
                self.idle_max_x = self.idle_max_x.max(rx);
                self.idle_min_y = self.idle_min_y.min(ry);
                self.idle_max_y = self.idle_max_y.max(ry);

                if self.idle_count >= self.idle_target && self.idle_elapsed_s >= 0.80 {
                    self.phase = ModuleProbePhase::DiagonalSweep;
                }
            }
            ModuleProbePhase::DiagonalSweep => {
                let nx = normalize_axis(
                    rx as f64,
                    self.cal.effective_center_x(),
                    self.cal.min_x,
                    self.cal.max_x,
                );
                let ny = normalize_axis(
                    ry as f64,
                    self.cal.effective_center_y(),
                    self.cal.min_y,
                    self.cal.max_y,
                );
                let r = nx.hypot(ny);
                if r >= 0.65 {
                    let deg = ny.atan2(nx).to_degrees().rem_euclid(360.0);
                    let idx =
                        (deg / (360.0 / RIM_CAL_SECTORS as f64)).floor() as usize % RIM_CAL_SECTORS;
                    if r > self.sector_max[idx] {
                        self.sector_max[idx] = r;
                    }
                }
                let covered = self.sector_max.iter().filter(|&&v| v >= 0.65).count();
                if covered >= 56 {
                    self.phase = ModuleProbePhase::ReleaseSnapback;
                }
            }
            ModuleProbePhase::ReleaseSnapback => {
                let nx = normalize_axis(
                    rx as f64,
                    self.cal.effective_center_x(),
                    self.cal.min_x,
                    self.cal.max_x,
                );
                let ny = normalize_axis(
                    ry as f64,
                    self.cal.effective_center_y(),
                    self.cal.min_y,
                    self.cal.max_y,
                );
                let r = nx.hypot(ny);
                let vel = (self.rel_prev_r - r) / dt;

                if self.rel_watching_rebound {
                    self.rel_crossing_watch_s += dt;
                    let opp = -(nx * self.rel_peak_sign_x + ny * self.rel_peak_sign_y);
                    if opp > self.rel_peak_r {
                        self.rel_peak_r = opp;
                    }
                    if self.rel_crossing_watch_s >= 0.035
                        || (r <= 0.05 && self.rel_crossing_watch_s >= 0.020)
                        || r >= 0.45
                    {
                        let rebound = (self.rel_peak_r.max(0.0)) * 100.0;
                        self.rebound_sum_pct += rebound;
                        self.return_vel_max = self.return_vel_max.max(self.rel_peak_vel_acc);
                        self.release_count += 1;
                        self.rel_watching_rebound = false;
                        if r >= 0.65 {
                            self.rel_armed = true;
                            self.rel_elapsed_since_drop_s = 0.0;
                            self.rel_peak_vel_acc = 0.0;
                            self.rel_peak_sign_x = nx / r;
                            self.rel_peak_sign_y = ny / r;
                        } else {
                            self.rel_armed = false;
                        }
                        if self.release_count >= self.release_target {
                            self.phase = ModuleProbePhase::Done;
                        }
                    }
                } else if r >= 0.65 {
                    self.rel_armed = true;
                    self.rel_elapsed_since_drop_s = 0.0;
                    self.rel_peak_vel_acc = 0.0;
                    if r > 1e-6 {
                        self.rel_peak_sign_x = nx / r;
                        self.rel_peak_sign_y = ny / r;
                    }
                } else if self.rel_armed {
                    self.rel_elapsed_since_drop_s += dt;
                    if vel > self.rel_peak_vel_acc {
                        self.rel_peak_vel_acc = vel;
                    }
                    if r <= 0.15 && self.rel_elapsed_since_drop_s <= 0.080 && self.rel_peak_vel_acc >= 4.0 {
                        self.rel_watching_rebound = true;
                        self.rel_crossing_watch_s = 0.0;
                        self.rel_peak_r = -(nx * self.rel_peak_sign_x + ny * self.rel_peak_sign_y).min(0.0);
                    } else if self.rel_elapsed_since_drop_s > 0.120 {
                        self.rel_armed = false;
                    }
                }
                self.rel_prev_r = r;
            }
            ModuleProbePhase::Idle | ModuleProbePhase::Done => {}
        }
    }

    pub fn advance(&mut self) {
        self.phase = match self.phase {
            ModuleProbePhase::Idle => ModuleProbePhase::IdleNoise,
            ModuleProbePhase::IdleNoise => ModuleProbePhase::DiagonalSweep,
            ModuleProbePhase::DiagonalSweep => ModuleProbePhase::ReleaseSnapback,
            ModuleProbePhase::ReleaseSnapback | ModuleProbePhase::Done => ModuleProbePhase::Done,
        };
    }

    pub fn snapshot(&self) -> ModuleProbeSnapshot {
        let (idle_rms, drift_span) = self.idle_metrics();
        let covered = self.sector_max.iter().filter(|&&v| v >= 0.65).count();
        let rebound_avg = if self.release_count > 0 {
            self.rebound_sum_pct / self.release_count as f64
        } else {
            0.0
        };
        ModuleProbeSnapshot {
            active_side: Some(self.side),
            phase: self.phase,
            idle_progress: (self.idle_count as f64 / self.idle_target as f64).min(1.0),
            sweep_coverage_pct: (covered as f64 / RIM_CAL_SECTORS as f64) * 100.0,
            release_count: self.release_count,
            release_target: self.release_target,
            idle_rms_lsb: idle_rms,
            drift_span_lsb: drift_span,
            diag_err_pct: self.diag_error_pct(),
            rebound_pct: rebound_avg,
            return_vel_max: self.return_vel_max,
        }
    }

    pub fn finalize(self) -> Result<ModuleProbeResult, String> {
        let covered_sectors = self.sector_max.iter().filter(|&&v| v >= 0.65).count();
        if self.idle_count < 30 && covered_sectors < 16 && self.release_count == 0 {
            return Err("Insufficient sensor samples collected — let Step 1 sample idle noise cleanly before finishing.".to_string());
        }
        if covered_sectors < 8 && self.release_count == 0 {
            return Err("Insufficient sweep or flick data — sweep around the 45° diagonal ring or flick before finishing.".to_string());
        }
        let (idle_rms, drift_span) = self.idle_metrics();
        let diag_err = self.diag_error_pct();
        let rebound_avg = if self.release_count > 0 {
            self.rebound_sum_pct / self.release_count as f64
        } else {
            6.5
        };
        let vel_max = if self.release_count > 0 {
            self.return_vel_max
        } else {
            18.0
        };
        let (recommended_kind, confidence_pct, reason) =
            classify_module_signature(idle_rms, diag_err, rebound_avg, vel_max);
        let custom_config =
            build_custom_from_probe(idle_rms, diag_err, rebound_avg, drift_span, recommended_kind);
        Ok(ModuleProbeResult {
            side: self.side,
            recommended_kind,
            confidence_pct,
            reason,
            idle_rms_lsb: idle_rms,
            drift_span_lsb: drift_span,
            diag_err_pct: diag_err,
            rebound_pct: rebound_avg,
            return_vel_max: vel_max,
            custom_config,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryFrame {
    pub connected: bool,
    pub transport: &'static str,
    pub device_name: String,
    pub polling_hz: u32,
    #[serde(default)]
    pub mcu_hz: u32,
    #[serde(default)]
    pub monitor_hz: u32,
    #[serde(default)]
    pub firmware_info: Option<DualSenseFirmwareInfo>,
    pub vigem_available: bool,
    pub hidhide_detected: bool,
    pub output_mode: OutputMode,
    pub active_profile: String,
    pub raw_lx: u8,
    pub raw_ly: u8,
    pub raw_rx: u8,
    pub raw_ry: u8,
    pub raw_l2: u8,
    pub raw_r2: u8,
    pub left_out: StickOutput,
    pub right_out: StickOutput,
    pub left_wave: Vec<WaveSample>,
    pub right_wave: Vec<WaveSample>,
    pub left_trigger_out: TriggerOutput,
    pub right_trigger_out: TriggerOutput,
    pub left_bumper_out: BumperOutput,
    pub right_bumper_out: BumperOutput,
    #[serde(default)]
    pub calibration: CalibrationSnapshot,
    #[serde(default)]
    pub gyro_out: GyroOutput,
    #[serde(default)]
    pub gyro_calibration: GyroCalibrationSnapshot,
    #[serde(default)]
    pub lightbar_rgb: [u8; 3],
    #[serde(default = "default_neutral_buttons")]
    pub raw_buttons: u16,
    #[serde(default)]
    pub raw_special: u8,
    #[serde(default)]
    pub left_hw_drift_lsb: [f64; 2],
    #[serde(default)]
    pub right_hw_drift_lsb: [f64; 2],
    #[serde(default)]
    pub effective_phase_lead_ms: f64,
    #[serde(default)]
    pub virtual_16bit_active: bool,
    #[serde(default)]
    pub module_probe: ModuleProbeSnapshot,
    #[serde(default)]
    pub hardware_switch_stats: HardwareSwitchStats,
    #[serde(default)]
    pub left_trigger_phase_lead_ms: f64,
    #[serde(default)]
    pub right_trigger_phase_lead_ms: f64,
    pub last_error: Option<String>,
}

fn default_neutral_buttons() -> u16 {
    0x0008
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct UiEmitSig {
    lx: u8,
    ly: u8,
    rx: u8,
    ry: u8,
    l2: u8,
    r2: u8,
    out_lx: u8,
    out_ly: u8,
    out_rx: u8,
    out_ry: u8,
    out_l2: u8,
    out_r2: u8,
    buttons: u16,
    conditioned_buttons: u16,
    switch_counters: (u64, u64, u64, u64),
    bit_zone_sig: (u16, u16, u8, u8),
    special: u8,
    lightbar: [u8; 3],
    connected: bool,
    polling_hz: u32,
    probe_state_sig: u32,
}

#[inline]
fn ui_significant_change(prev: Option<&UiEmitSig>, next: &UiEmitSig) -> bool {
    let Some(p) = prev else {
        return true;
    };
    if p.connected != next.connected
        || p.buttons != next.buttons
        || p.conditioned_buttons != next.conditioned_buttons
        || p.switch_counters != next.switch_counters
        || p.bit_zone_sig != next.bit_zone_sig
        || p.special != next.special
        || p.lightbar != next.lightbar
        || p.out_lx != next.out_lx
        || p.out_ly != next.out_ly
        || p.out_rx != next.out_rx
        || p.out_ry != next.out_ry
        || p.out_l2 != next.out_l2
        || p.out_r2 != next.out_r2
        || p.probe_state_sig != next.probe_state_sig
        || p.l2.abs_diff(next.l2) >= 2
        || p.r2.abs_diff(next.r2) >= 2
    {
        return true;
    }
    // Suppress +-1 LSB resting ADC flicker at idle so Chromium GPU stays idle instead of repainting 240+ FPS.
    p.lx.abs_diff(next.lx) >= 2
        || p.ly.abs_diff(next.ly) >= 2
        || p.rx.abs_diff(next.rx) >= 2
        || p.ry.abs_diff(next.ry) >= 2
}

#[inline]
pub fn should_emit_ui_telemetry(
    ui_active: bool,
    ui_focused: bool,
    changed: bool,
    exact_same: bool,
    elapsed: Duration,
) -> bool {
    if !ui_active {
        return false;
    }
    if changed {
        let min_gap_ms = if ui_focused { 16 } else { 160 };
        return elapsed >= Duration::from_millis(min_gap_ms);
    }
    if exact_same {
        let keepalive_ms = if ui_focused { 1000 } else { 2000 };
        return elapsed >= Duration::from_millis(keepalive_ms);
    }
    let idle_ms = if ui_focused { 250 } else { 600 };
    elapsed >= Duration::from_millis(idle_ms)
}

pub fn detect_monitor_refresh_hz() -> u32 {
    #[cfg(target_os = "windows")]
    unsafe {
        use winapi::um::wingdi::DEVMODEW;
        use winapi::um::winuser::{EnumDisplaySettingsW, ENUM_CURRENT_SETTINGS};
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0 {
            let hz = dm.dmDisplayFrequency;
            if (24..=500).contains(&hz) {
                return hz;
            }
        }
        60
    }
    #[cfg(not(target_os = "windows"))]
    {
        60
    }
}

pub fn build_quick_profile(kind: &str) -> Option<ProfileState> {
    match kind {
        "casual" => Some(ProfileState {
            name: "Casual Friendly (DS5)".to_string(),
            output_mode: OutputMode::NativePassThrough,
            left_stick: StickConfig {
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.04,
                    outer: 1.0,
                    anti_inner: 0.0,
                    anti_outer: 1.0,
                },
                rc_filter: crate::dsp::RcFilterConfig {
                    enabled: false,
                    ..Default::default()
                },
                ..Default::default()
            },
            right_stick: StickConfig {
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.04,
                    outer: 1.0,
                    anti_inner: 0.0,
                    anti_outer: 1.0,
                },
                rc_filter: crate::dsp::RcFilterConfig {
                    enabled: false,
                    ..Default::default()
                },
                ..Default::default()
            },
            left_trigger: TriggerConfig {
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.02,
                    outer: 1.0,
                    anti_inner: 0.0,
                    anti_outer: 1.0,
                },
                hair_mode: crate::triggers::HairTriggerMode::Off,
                actuation_point: 0.12,
                physical_stop: PhysicalTriggerStop::Off,
                ..Default::default()
            },
            right_trigger: TriggerConfig {
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.02,
                    outer: 1.0,
                    anti_inner: 0.0,
                    anti_outer: 1.0,
                },
                hair_mode: crate::triggers::HairTriggerMode::Off,
                actuation_point: 0.12,
                physical_stop: PhysicalTriggerStop::Off,
                ..Default::default()
            },
            left_bumper: BumperConfig {
                stabilizer_enabled: false,
                ..Default::default()
            },
            right_bumper: BumperConfig {
                stabilizer_enabled: false,
                ..Default::default()
            },
            gyro: GyroConfig {
                enabled: false,
                output_mode: GyroOutputMode::Off,
                ..Default::default()
            },
            lightbar: LightbarConfig::default(),
        }),
        "fps_aa" => Some(ProfileState {
            name: "FPS Aim Assist+".to_string(),
            output_mode: OutputMode::VirtualDs4,
            left_stick: StickConfig {
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.02,
                    outer: 1.0,
                    anti_inner: 0.0,
                    anti_outer: 1.0,
                },
                rc_filter: crate::dsp::RcFilterConfig {
                    enabled: false,
                    ..Default::default()
                },
                ..Default::default()
            },
            right_stick: StickConfig {
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.011,
                    outer: 1.0,
                    anti_inner: 0.01,
                    anti_outer: 1.0,
                },
                anti_jitter: 0.08,
                aa_boost: 0.78,
                x_scale: 0.96,
                y_scale: 1.12,
                rc_filter: crate::dsp::RcFilterConfig {
                    enabled: true,
                    mode: crate::dsp::FilterUiMode::Advanced,
                    filter_value: -20,
                    idle_value: 18,
                    p1_vel: 5,
                    p1_value: -20,
                    p2_vel: 16,
                    p2_value: -135,
                    max_speed_value: -215,
                    time_constant_ms: 5.8,
                    micro_threshold: 0.0038,
                },
                snapback_filter: crate::dsp::SnapbackFilterConfig {
                    enabled: true,
                    mode: crate::dsp::FilterUiMode::Advanced,
                    strength: 12,
                    sensitivity: 12,
                    time_ticks: 3,
                    rc_filter: 10,
                },
                point_adjustment: crate::dsp::PointAdjustmentConfig {
                    enabled: true,
                    x_offset: 0.0,
                    y_offset: 0.018,
                    mode: crate::dsp::PointAdjMode::WhileFiring,
                },
                ..Default::default()
            },
            left_trigger: TriggerConfig {
                hair_mode: crate::triggers::HairTriggerMode::Fixed,
                actuation_point: 0.01,
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.0,
                    outer: 0.98,
                    anti_inner: 0.0,
                    anti_outer: 1.0,
                },
                ..Default::default()
            },
            right_trigger: TriggerConfig {
                hair_mode: crate::triggers::HairTriggerMode::Fixed,
                actuation_point: 0.01,
                deadzone: crate::dsp::DeadzoneConfig {
                    mode: crate::dsp::DeadzoneMode::Radial,
                    inner: 0.0,
                    outer: 0.98,
                    anti_inner: 0.0,
                    anti_outer: 1.0,
                },
                ..Default::default()
            },
            left_bumper: BumperConfig {
                stabilizer_enabled: true,
                press_deadzone_ms: 0.0,
                anti_deadzone_ms: 8.0,
                release_hold_ms: 4.0,
                chatter_guard_ms: 0.0,
                ..Default::default()
            },
            right_bumper: BumperConfig {
                stabilizer_enabled: true,
                press_deadzone_ms: 0.0,
                anti_deadzone_ms: 10.0,
                release_hold_ms: 6.0,
                chatter_guard_ms: 0.0,
                ..Default::default()
            },
            gyro: GyroConfig::default(),
            lightbar: LightbarConfig::default(),
        }),
        _ => None,
    }
}

pub struct RouterState {
    pub store: ProfileStore,
    pub store_path: PathBuf,
    pub config_revision: u64,
    pub ui_active: bool,
    pub ui_focused: bool,
    pub ui_wave_active: bool,
    pub force_ui_emit: bool,
    pub sim_lx: u8,
    pub sim_ly: u8,
    pub sim_rx: u8,
    pub sim_ry: u8,
    pub sim_l2: u8,
    pub sim_r2: u8,
    pub sim_l1: bool,
    pub sim_r1: bool,
    pub sim_gyro: [f64; 3],
    pub reset_filter_req: bool,
    pub switch_stats_reset_req: bool,
    /// Rolling buffer of recent genuine hardware (lx, ly, rx, ry) samples for sub-LSB Zero Center.
    pub recent_raw_samples: VecDeque<(u8, u8, u8, u8)>,
    pub calibration_session: Option<CalibrationSession>,
    pub gyro_calibration_session: Option<GyroCalibrationSession>,
    pub module_probe: Option<ModuleProbeSession>,
    pub suspend_hid_until: Option<Instant>,
    pub latest_telemetry: TelemetryFrame,
}

impl RouterState {
    pub fn new(vigem_available: bool, hidhide_detected: bool) -> Self {
        let store_path = default_store_path();
        let store = load_from_path(&store_path);
        let active = store.active().clone();
        let left_out = active.left_stick.process(128, 128);
        let right_out = active.right_stick.process(128, 128);
        let mut t_state = TriggerState::default();
        let left_trigger_out = active.left_trigger.process(0, &mut t_state);
        let right_trigger_out = active.right_trigger.process(0, &mut t_state);
        let left_bumper_out = BumperOutput::default();
        let right_bumper_out = left_bumper_out;
        let lightbar_rgb = evaluate_lightbar_rgb(&active.lightbar, 0.0, false, false);
        let monitor_hz = detect_monitor_refresh_hz();
        Self {
            latest_telemetry: TelemetryFrame {
                connected: false,
                transport: "simulated",
                device_name: "None".to_string(),
                polling_hz: 0,
                mcu_hz: 0,
                monitor_hz,
                firmware_info: None,
                vigem_available,
                hidhide_detected,
                output_mode: active.output_mode,
                active_profile: active.name,
                raw_lx: 128,
                raw_ly: 128,
                raw_rx: 128,
                raw_ry: 128,
                raw_l2: 0,
                raw_r2: 0,
                left_out,
                right_out,
                left_wave: Vec::new(),
                right_wave: Vec::new(),
                left_trigger_out,
                right_trigger_out,
                left_bumper_out,
                right_bumper_out,
                calibration: CalibrationSnapshot::default(),
                gyro_out: GyroOutput::default(),
                gyro_calibration: GyroCalibrationSnapshot::default(),
                lightbar_rgb,
                raw_buttons: 0x0008,
                raw_special: 0,
                left_hw_drift_lsb: [0.0, 0.0],
                right_hw_drift_lsb: [0.0, 0.0],
                effective_phase_lead_ms: 0.0,
                virtual_16bit_active: active_low_latency_init(&store),
                module_probe: ModuleProbeSnapshot::default(),
                hardware_switch_stats: HardwareSwitchStats {
                    conditioned_buttons: 0x0008,
                    ..HardwareSwitchStats::default()
                },
                left_trigger_phase_lead_ms: 0.0,
                right_trigger_phase_lead_ms: 0.0,
                last_error: None,
            },
            store,
            store_path,
            config_revision: 1,
            ui_active: true,
            ui_focused: true,
            ui_wave_active: false,
            force_ui_emit: false,
            sim_lx: 128,
            sim_ly: 128,
            sim_rx: 128,
            sim_ry: 128,
            sim_l2: 0,
            sim_r2: 0,
            sim_l1: false,
            sim_r1: false,
            sim_gyro: [0.0; 3],
            reset_filter_req: false,
            switch_stats_reset_req: false,
            recent_raw_samples: VecDeque::with_capacity(256),
            calibration_session: None,
            gyro_calibration_session: None,
            module_probe: None,
            suspend_hid_until: None,
        }
    }

    pub fn bump_revision(&mut self) {
        self.config_revision = self.config_revision.wrapping_add(1);
    }

    pub fn persist_store(&self) -> Result<(), String> {
        save_to_path(&self.store_path, &self.store)
    }
}

fn active_low_latency_init(store: &ProfileStore) -> bool {
    store.hardware_modules.low_latency_8k_16bit
}

pub fn check_hidhide_installed() -> bool {
    std::path::Path::new(r"C:\Windows\System32\drivers\HidHide.sys").exists()
}

fn strip_win_verbatim_and_quotes(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"').trim();
    trimmed
        .strip_prefix(r"\\?\")
        .unwrap_or(trimmed)
        .to_string()
}

fn normalize_win_exe_path(raw: &str) -> String {
    strip_win_verbatim_and_quotes(raw)
        .replace('/', r"\")
        .to_ascii_lowercase()
}

fn hidhide_app_list_contains(app_list_stdout: &str, exe_path: &str) -> bool {
    let target = normalize_win_exe_path(exe_path);
    if target.is_empty() {
        return false;
    }
    app_list_stdout.lines().any(|line| {
        let entry = line
            .trim()
            .strip_prefix("--app-reg")
            .map(str::trim)
            .unwrap_or_else(|| line.trim());
        normalize_win_exe_path(entry) == target
    })
}

fn hidhide_dev_list_has_dualsense(dev_list_stdout: &str) -> bool {
    dev_list_stdout.lines().any(|line| {
        let upper = line.to_ascii_uppercase();
        upper.contains("VID_054C&PID_0CE6") || upper.contains("VID_054C&PID_0DF2")
    })
}

fn dualsense_candidate_priority(usage_page: u16, usage: u16) -> u8 {
    if usage_page == 0x0001 && (usage == 0x0005 || usage == 0x0004) {
        0
    } else if usage_page == 0x0001 {
        1
    } else {
        2
    }
}

#[cfg(target_os = "windows")]
fn read_hklm_program_files_roots() -> Vec<std::path::PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use winapi::shared::minwindef::HKEY;
    use winapi::shared::winerror::ERROR_SUCCESS;
    use winapi::um::winnt::{KEY_READ, REG_SZ};
    use winapi::um::winreg::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY_LOCAL_MACHINE,
    };

    let subkey: Vec<u16> = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\0"
        .encode_utf16()
        .collect();
    let mut hkey: HKEY = std::ptr::null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    let mut roots = Vec::new();
    if rc == ERROR_SUCCESS as i32 && !hkey.is_null() {
        for val_name in ["ProgramW6432Dir\0", "ProgramFilesDir\0", "ProgramFilesDir (x86)\0"] {
            let wname: Vec<u16> = val_name.encode_utf16().collect();
            let mut ty: u32 = 0;
            let mut bytes: u32 = 0;
            let q1 = unsafe {
                RegQueryValueExW(
                    hkey,
                    wname.as_ptr(),
                    std::ptr::null_mut(),
                    &mut ty,
                    std::ptr::null_mut(),
                    &mut bytes,
                )
            };
            if q1 == ERROR_SUCCESS as i32 && ty == REG_SZ && bytes >= 2 {
                let mut buf = vec![0u16; (bytes as usize + 1) / 2];
                let q2 = unsafe {
                    RegQueryValueExW(
                        hkey,
                        wname.as_ptr(),
                        std::ptr::null_mut(),
                        &mut ty,
                        buf.as_mut_ptr() as *mut u8,
                        &mut bytes,
                    )
                };
                if q2 == ERROR_SUCCESS as i32 {
                    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                    let s = OsString::from_wide(&buf[..end]).to_string_lossy().into_owned();
                    if !s.is_empty() && !s.starts_with(r"\\") {
                        let pb = std::path::PathBuf::from(s);
                        if !roots.contains(&pb) {
                            roots.push(pb);
                        }
                    }
                }
            }
        }
        unsafe {
            RegCloseKey(hkey);
        }
    }
    roots
}

#[cfg(target_os = "windows")]
fn hidhide_cli_path() -> Option<std::path::PathBuf> {
    // Only trust HKLM ProgramFiles registry roots so user environment variables cannot hijack HidHideCLI.exe.
    for root in read_hklm_program_files_roots() {
        let p = root.join(r"Nefarius Software Solutions\HidHide\x64\HidHideCLI.exe");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn run_hidhide_cli(cli: &std::path::Path, args: &[&str]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut child = Command::new(cli)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        // Prevent HidHideCLI from waiting indefinitely on inherited non-interactive stdin
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("HidHideCLI spawn failed: {e}"))?;

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => {
                let out = child
                    .wait_with_output()
                    .map_err(|e| format!("HidHideCLI output failed: {e}"))?;
                let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                if out.status.success() {
                    return Ok(stdout);
                }
                let msg = if !stderr.is_empty() {
                    stderr
                } else {
                    stdout.trim().to_string()
                };
                return Err(if msg.is_empty() {
                    format!("HidHideCLI exit {:?}", out.status.code())
                } else {
                    msg
                });
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("HidHideCLI timed out".to_string());
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(format!("HidHideCLI wait failed: {e}")),
        }
    }
}

#[cfg(target_os = "windows")]
fn ensure_hidhide_exe_allowed(exe_path: &std::path::Path) -> Result<bool, String> {
    let Some(cli) = hidhide_cli_path() else {
        return Ok(false);
    };
    let clean_exe = strip_win_verbatim_and_quotes(&exe_path.to_string_lossy());
    if clean_exe.is_empty() {
        return Ok(false);
    }
    if let Ok(app_list) = run_hidhide_cli(&cli, &["--app-list"]) {
        if hidhide_app_list_contains(&app_list, &clean_exe) {
            return Ok(false);
        }
    }
    run_hidhide_cli(&cli, &["--app-reg", &clean_exe])
        .map(|_| true)
        .map_err(|e| {
            format!("DualSense tersembunyi oleh HidHide ({e}) — izinkan DS Connect di HidHide Client atau Run as Admin.")
        })
}

#[cfg(target_os = "windows")]
fn diagnose_hidhide_blocking(exe_path: &std::path::Path) -> Option<String> {
    let cli = hidhide_cli_path()?;
    let cloak = run_hidhide_cli(&cli, &["--cloak-state"]).ok()?;
    if !cloak.to_ascii_lowercase().contains("--cloak-on") {
        return None;
    }
    let devs = run_hidhide_cli(&cli, &["--dev-list"]).ok()?;
    if !hidhide_dev_list_has_dualsense(&devs) {
        return None;
    }
    let clean_exe = strip_win_verbatim_and_quotes(&exe_path.to_string_lossy());
    let listed = run_hidhide_cli(&cli, &["--app-list"])
        .ok()
        .is_some_and(|list| hidhide_app_list_contains(&list, &clean_exe));
    if !listed {
        Some(
            "DualSense diblokir HidHide — jalankan DS Connect sebagai Administrator atau tambahkan DS Connect.exe ke HidHide Client."
                .to_string(),
        )
    } else {
        Some(
            "DualSense terdeteksi di HidHide (--cloak-on) — cabut-pasang USB DualSense atau restart service HidHide."
                .to_string(),
        )
    }
}

#[cfg(not(target_os = "windows"))]
fn ensure_hidhide_exe_allowed(_exe_path: &std::path::Path) -> Result<bool, String> {
    Ok(false)
}

#[cfg(not(target_os = "windows"))]
fn diagnose_hidhide_blocking(_exe_path: &std::path::Path) -> Option<String> {
    None
}

fn try_open_dualsense(
    api: &mut hidapi::HidApi,
    active_dev: &mut Option<(hidapi::HidDevice, String)>,
    imu_cal: &mut ImuFactoryCalibration,
    fw_info: &mut Option<DualSenseFirmwareInfo>,
) -> Result<bool, String> {
    if let Err(e) = api.refresh_devices() {
        return Err(format!("HID refresh failed: {e}"));
    }
    let mut candidates: Vec<&hidapi::DeviceInfo> = api
        .device_list()
        .filter(|d| d.vendor_id() == SONY_VID && is_dualsense_pid(d.product_id()))
        .collect();
    if candidates.is_empty() {
        return Ok(false);
    }
    candidates.sort_by_key(|d| dualsense_candidate_priority(d.usage_page(), d.usage()));
    let mut last_open_err: Option<String> = None;
    for info in candidates {
        match info.open_device(api) {
            Ok(dev) => {
                let _ = dev.set_blocking_mode(false);
                let mut cal_buf = [0u8; 41];
                cal_buf[0] = 0x05;
                *imu_cal = match dev.get_feature_report(&mut cal_buf) {
                    Ok(n) => parse_imu_calibration_report(&cal_buf[..n]).unwrap_or_default(),
                    Err(_) => ImuFactoryCalibration::default(),
                };
                let mut fw_buf = [0u8; 64];
                fw_buf[0] = 0x20;
                *fw_info = match dev.get_feature_report(&mut fw_buf) {
                    Ok(n) => parse_firmware_info_report(&fw_buf[..n]),
                    Err(_) => None,
                };
                let quiesce_usb = build_motor_quiesce_report(Transport::Usb);
                let _ = dev.write(&quiesce_usb);
                let name = info
                    .product_string()
                    .unwrap_or("Sony DualSense")
                    .to_string();
                *active_dev = Some((dev, name));
                return Ok(true);
            }
            Err(e) => {
                last_open_err = Some(format!("DualSense open failed: {e}"));
            }
        }
    }
    Err(last_open_err.unwrap_or_default())
}

#[inline]
fn step_switches_and_bumpers(
    raw_buttons: u16,
    hw_sw: &crate::bumpers::HardwareSwitchConfig,
    left_bump_cfg: &BumperConfig,
    right_bump_cfg: &BumperConfig,
    dt_ms: f64,
    switch_matrix: &mut crate::bumpers::HardwareSwitchMatrix,
    l1_state: &mut BumperState,
    r1_state: &mut BumperState,
) -> (
    u16,
    crate::bumpers::HardwareSwitchStats,
    crate::bumpers::BumperOutput,
    crate::bumpers::BumperOutput,
) {
    // Bypass L1/R1 inside switch_matrix so BumperState merges profile+hardware via .max() with zero serial stacking.
    let _ = switch_matrix.process_buttons(raw_buttons, hw_sw, true, true, dt_ms);
    let l1_phys = (raw_buttons & 0x0100) != 0;
    let r1_phys = (raw_buttons & 0x0200) != 0;
    let (l1_out, l1_bridged, l1_chatter) =
        l1_state.process_with_hardware_step(l1_phys, left_bump_cfg, &hw_sw.bumpers, dt_ms);
    let (r1_out, r1_bridged, r1_chatter) =
        r1_state.process_with_hardware_step(r1_phys, right_bump_cfg, &hw_sw.bumpers, dt_ms);
    switch_matrix.sync_external_bumper(0, l1_state.output_pressed, l1_bridged, l1_chatter);
    switch_matrix.sync_external_bumper(1, r1_state.output_pressed, r1_bridged, r1_chatter);
    let stats = switch_matrix.stats();
    (stats.conditioned_buttons, stats, l1_out, r1_out)
}

/// Applies independent Bumper (L1/R1) outputs strictly to DS4 L1 (0x0100) and R1 (0x0200) bits.
pub fn apply_bumpers(base_buttons: u16, left: &BumperOutput, right: &BumperOutput) -> u16 {
    let mut buttons = base_buttons & !(0x0100 | 0x0200);
    if left.out_pressed {
        buttons |= 0x0100;
    }
    if right.out_pressed {
        buttons |= 0x0200;
    }
    buttons
}

/// Resolves hardware HID state cleanly: retains the last real hardware report on read timeouts
/// instead of resetting sticks to (128, 128) and releasing held buttons.
pub fn resolve_hw_input(
    last_hw: &mut Option<DualSenseInput>,
    latest_parsed: Option<DualSenseInput>,
) -> Option<(DualSenseInput, bool)> {
    if let Some(parsed) = latest_parsed {
        *last_hw = Some(parsed);
        Some((parsed, true))
    } else {
        last_hw.map(|prev| (prev, false))
    }
}

/// Detects redundant USB overclock polls (e.g. 4000/8000 Hz hidusbf reading the same DualSense MCU frame)
/// so stateful IIR stick/bumper/trigger filters step strictly once per genuine ADC conversion or button change.
pub fn is_duplicate_mcu_sample(prev: Option<&DualSenseInput>, next: &DualSenseInput) -> bool {
    let Some(p) = prev else {
        return false;
    };
    next.sensor_timestamp.is_some()
        && p.sensor_timestamp == next.sensor_timestamp
        && p.seq_number == next.seq_number
        && p.lx == next.lx
        && p.ly == next.ly
        && p.rx == next.rx
        && p.ry == next.ry
        && p.l2 == next.l2
        && p.r2 == next.r2
        && p.ds4_buttons == next.ds4_buttons
        && p.ds4_special == next.ds4_special
}

pub fn should_submit_vigem_report_with_gap(
    prev: Option<&DS4Report>,
    next: &DS4Report,
    elapsed_since_submit: Duration,
    min_analog_gap: Duration,
) -> bool {
    match prev {
        None => true,
        Some(p) if p == next => false,
        Some(p)
            if p.buttons != next.buttons
                || p.special != next.special
                || p.trigger_l != next.trigger_l
                || p.trigger_r != next.trigger_r =>
        {
            true
        }
        Some(_) => elapsed_since_submit >= min_analog_gap,
    }
}

/// Submits digital button/trigger edges with zero delay while pacing analog-only updates cleanly.
pub fn should_submit_vigem_report(
    prev: Option<&DS4Report>,
    next: &DS4Report,
    elapsed_since_submit: Duration,
) -> bool {
    should_submit_vigem_report_with_gap(prev, next, elapsed_since_submit, Duration::from_micros(350))
}

/// Applies triggers strictly to DS4 L2/R2 bits (0x0400/0x0800) & analog bytes.
pub fn apply_triggers(
    base_buttons: u16,
    left: &TriggerOutput,
    right: &TriggerOutput,
) -> (u16, u8, u8) {
    let mut buttons = base_buttons & !(0x0400 | 0x0800);
    if left.actuated {
        buttons |= 0x0400;
    }
    if right.actuated {
        buttons |= 0x0800;
    }
    (buttons, left.out_u8, right.out_u8)
}

#[inline]
fn combat_signals_from_outputs(
    l1: &BumperOutput,
    l2: &TriggerOutput,
    r1: &BumperOutput,
    r2: &TriggerOutput,
) -> CombatInputSignals {
    CombatInputSignals {
        l1: l1.held_pressed,
        l2: l2.held_actuated,
        r1: r1.held_pressed,
        r2: r2.held_actuated,
    }
}

/// Fuses gyro stick deflection into post-DSP Right Stick output & updates quantized DS4 u8 bytes.
pub fn apply_right_gyro_fusion_with_mode(
    right_cfg: &StickConfig,
    gyro_cfg: &GyroConfig,
    right_out: &mut StickOutput,
    gyro_out: &GyroOutput,
    low_latency: bool,
    filter: &mut StickFilterState,
) {
    if !gyro_out.active || gyro_out.route_mode != GyroOutputMode::StickFusion {
        return;
    }
    let (base_x, base_y) = if right_cfg.bit_zones.enabled {
        filter.hardware.pre_bz()
    } else {
        (right_out.out_norm_x, right_out.out_norm_y)
    };
    let (fx, fy) = fuse_stick_with_gyro(
        base_x,
        base_y,
        gyro_out.stick_dx,
        gyro_out.stick_dy,
        gyro_cfg.stick_blend_mode,
        gyro_cfg.stick_anti_deadzone,
    );
    let (qx, qy, sub_lsb_ok) = if right_cfg.bit_zones.enabled {
        let stick_deflected = base_x.hypot(base_y) >= 1e-4;
        let (bz_x, bz_y, bz_sub, eff_b) = eval_bit_zones_at_weight(
            fx,
            fy,
            &right_cfg.bit_zones,
            filter.hardware.combat_zone_weight(),
            stick_deflected,
        );
        let (pa_x, pa_y) = filter.hardware.pa_offset();
        if !stick_deflected && !bz_sub {
            right_out.active_bit_depth = 16.0;
            (
                (fx + pa_x).clamp(-1.0, 1.0),
                (fy + pa_y).clamp(-1.0, 1.0),
                low_latency,
            )
        } else {
            right_out.active_bit_depth = eff_b;
            (
                (bz_x + pa_x).clamp(-1.0, 1.0),
                (bz_y + pa_y).clamp(-1.0, 1.0),
                low_latency && bz_sub,
            )
        }
    } else if low_latency && right_cfg.quantization_bits.is_some_and(|b| b < 16) {
        (fx.clamp(-1.0, 1.0), fy.clamp(-1.0, 1.0), true)
    } else {
        (
            quantize_norm(fx, right_cfg.quantization_bits),
            quantize_norm(fy, right_cfg.quantization_bits),
            low_latency,
        )
    };
    right_out.out_norm_x = qx;
    right_out.out_norm_y = qy;
    right_out.r_final = qx.hypot(qy).min(1.0);

    if sub_lsb_ok {
        let gyro_mag = gyro_out.rate_x_dps.hypot(gyro_out.rate_y_dps);
        let gyro_active_x = gyro_out.stick_dx.abs() >= 0.0020 && gyro_mag >= 0.8;
        let gyro_active_y = gyro_out.stick_dy.abs() >= 0.0020 && gyro_mag >= 0.8;
        let stick_active_x = right_out.filtered_norm_x.abs() >= 0.0020 && right_out.stick_velocity >= 0.25;
        let stick_active_y = right_out.filtered_norm_y.abs() >= 0.0020 && right_out.stick_velocity >= 0.25;

        right_out.out_u8_x = if qx.abs() >= 1e-6 && (stick_active_x || gyro_active_x) {
            denormalize_u8_sub_lsb(qx, &mut filter.sub_lsb_rem_x)
        } else {
            filter.sub_lsb_rem_x = 0.0;
            denormalize_u8(qx)
        };
        right_out.out_u8_y = if qy.abs() >= 1e-6 && (stick_active_y || gyro_active_y) {
            denormalize_u8_sub_lsb(qy, &mut filter.sub_lsb_rem_y)
        } else {
            filter.sub_lsb_rem_y = 0.0;
            denormalize_u8(qy)
        };
    } else {
        filter.sub_lsb_rem_x = 0.0;
        filter.sub_lsb_rem_y = 0.0;
        right_out.out_u8_x = denormalize_u8(qx);
        right_out.out_u8_y = denormalize_u8(qy);
    }
}

pub fn apply_right_gyro_fusion(
    right_cfg: &StickConfig,
    gyro_cfg: &GyroConfig,
    right_out: &mut StickOutput,
    gyro_out: &GyroOutput,
) {
    let mut dummy = StickFilterState::default();
    apply_right_gyro_fusion_with_mode(right_cfg, gyro_cfg, right_out, gyro_out, false, &mut dummy);
}

/// Guards Win32 SendInput mouse deltas strictly to connected physical DualSense IMU frames.
pub fn should_emit_os_mouse(connected: bool, has_imu: bool) -> bool {
    connected && has_imu
}

fn boost_input_thread_priority() {
    #[cfg(target_os = "windows")]
    unsafe {
        use std::ffi::c_void;
        use winapi::um::libloaderapi::{GetModuleHandleA, GetProcAddress, LoadLibraryExA};
        use winapi::um::processthreadsapi::{
            GetCurrentProcess, GetCurrentThread, SetPriorityClass, SetThreadPriority,
        };
        use winapi::um::timeapi::timeBeginPeriod;
        use winapi::um::winbase::{HIGH_PRIORITY_CLASS, THREAD_PRIORITY_TIME_CRITICAL};
        const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;
        // Lock 1.0 ms Windows kernel timer resolution so Balanced power plan never stretches HID waits to 15.6 ms.
        timeBeginPeriod(1);
        SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS);
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL as i32);

        // Disable Windows 11 EcoQoS throttling for process & HID engine thread when minimized behind fullscreen games.
        #[repr(C)]
        struct PowerThrottlingState {
            version: u32,
            control_mask: u32,
            state_mask: u32,
        }
        let mut pts = PowerThrottlingState {
            version: 1,
            control_mask: 1, // PROCESS_POWER_THROTTLING_EXECUTION_SPEED
            state_mask: 0,
        };
        let k32 = GetModuleHandleA(b"kernel32.dll\0".as_ptr() as *const i8);
        if !k32.is_null() {
            type SetInfoFn = unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32) -> i32;
            let p_proc = GetProcAddress(k32, b"SetProcessInformation\0".as_ptr() as *const i8);
            if !p_proc.is_null() {
                let f: SetInfoFn = std::mem::transmute(p_proc);
                let _ = f(
                    GetCurrentProcess() as *mut c_void,
                    4, // ProcessPowerThrottling
                    &pts as *const _ as *const c_void,
                    std::mem::size_of::<PowerThrottlingState>() as u32,
                );
            }
            let p_thr = GetProcAddress(k32, b"SetThreadInformation\0".as_ptr() as *const i8);
            if !p_thr.is_null() {
                let f: SetInfoFn = std::mem::transmute(p_thr);
                let _ = f(
                    GetCurrentThread() as *mut c_void,
                    3, // ThreadPowerThrottling
                    &mut pts as *mut _ as *mut c_void,
                    std::mem::size_of::<PowerThrottlingState>() as u32,
                );
            }
        }

        // Request MMCSS "Games" real-time multimedia scheduling on kernel audio/input class (System32 only).
        let avrt = LoadLibraryExA(
            b"avrt.dll\0".as_ptr() as *const i8,
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if !avrt.is_null() {
            type AvSetMmFn = unsafe extern "system" fn(*const u16, *mut u32) -> *mut c_void;
            let p_av = GetProcAddress(avrt, b"AvSetMmThreadCharacteristicsW\0".as_ptr() as *const i8);
            if !p_av.is_null() {
                let f: AvSetMmFn = std::mem::transmute(p_av);
                let task: [u16; 6] = [b'G' as u16, b'a' as u16, b'm' as u16, b'e' as u16, b's' as u16, 0];
                let mut idx: u32 = 0;
                let _ = f(task.as_ptr(), &mut idx);
            }
        }
    }
}

fn lower_ipc_thread_priority() {
    #[cfg(target_os = "windows")]
    unsafe {
        use winapi::um::processthreadsapi::{GetCurrentThread, SetThreadPriority};
        use winapi::um::winbase::THREAD_PRIORITY_BELOW_NORMAL;
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL as i32);
    }
}

pub fn spawn_engine_thread(app: AppHandle, state: Arc<Mutex<RouterState>>) {
    let (ui_tx, ui_rx) = mpsc::sync_channel::<TelemetryFrame>(1);
    let _ = thread::Builder::new()
        .name("ds5-telemetry-ipc".to_string())
        .spawn(move || {
            lower_ipc_thread_priority();
            while let Ok(frame) = ui_rx.recv() {
                let _ = app.emit("telemetry-frame", &frame);
            }
        });

    thread::Builder::new()
        .name("ds5-dsp-loop".to_string())
        .spawn(move || {
            // Exceed game (-high) thread scheduling & lock 1ms kernel timer so HID->DSP->ViGEm never stalls.
            boost_input_thread_priority();

            let mut hidhide_ok = check_hidhide_installed();
            let mut hidhide_blocked_msg: Option<String> = None;
            let mut hidhide_checked_while_disconnected = false;
            if hidhide_ok {
                if let Ok(exe) = std::env::current_exe() {
                    if let Err(e) = ensure_hidhide_exe_allowed(&exe) {
                        hidhide_blocked_msg = Some(e);
                    }
                }
            }

            let mut hid_init_err: Option<String> = None;
            let mut hid = match hidapi::HidApi::new() {
                Ok(api) => Some(api),
                Err(e) => {
                    hid_init_err = Some(format!("HID init failed: {e}"));
                    None
                }
            };
            let mut hid_scan_err: Option<String> = None;
            let mut active_dev: Option<(hidapi::HidDevice, String)> = None;
            let mut vigem_target: Option<DualShock4Wired<VigemClient>> = None;

            let mut poll_count: u32 = 0;
            let mut mcu_count: u32 = 0;
            let mut poll_window_start = Instant::now();
            let mut measured_hz: u32 = 0;
            let mut measured_mcu_hz: u32 = 0;
            let mut monitor_hz: u32 = detect_monitor_refresh_hz();
            let mut last_ui_emit = Instant::now();
            let mut last_wave_sample = Instant::now();
            let mut last_frame_time = Instant::now();
            let mut last_stick_time = Instant::now();
            let mut left_filter = StickFilterState::default();
            let mut right_filter = StickFilterState::default();
            let mut gyro_proc = GyroProcessor::default();
            let mut imu_cal = ImuFactoryCalibration::default();
            let mut fw_info: Option<DualSenseFirmwareInfo> = None;
            let mut last_hw_input: Option<DualSenseInput> = None;
            let mut last_left_out = StickConfig::default().process(128, 128);
            let mut last_right_out = StickConfig::default().process(128, 128);
            let mut last_gyro_out = GyroOutput::default();
            let mut left_wave_buf: Vec<WaveSample> = Vec::with_capacity(24);
            let mut right_wave_buf: Vec<WaveSample> = Vec::with_capacity(24);
            let mut l2_state = TriggerState::default();
            let mut r2_state = TriggerState::default();
            let mut l1_state = BumperState::default();
            let mut r1_state = BumperState::default();
            let mut switch_matrix = HardwareSwitchMatrix::default();
            let mut last_switch_buttons: u16 = 0x0008;
            let mut last_switch_stats = HardwareSwitchStats {
                conditioned_buttons: 0x0008,
                ..HardwareSwitchStats::default()
            };
            let mut last_l1_out = BumperOutput::default();
            let mut last_r1_out = last_l1_out;
            let mut last_l2_out = TriggerConfig::default().process(0, &mut TriggerState::default());
            let mut last_r2_out = last_l2_out;
            let mut last_stops: Option<(OutputMode, PhysicalTriggerStop, PhysicalTriggerStop)> =
                None;
            let mut last_led_sent: Option<(Transport, [u8; 3], u8)> = None;
            let mut last_led_write = Instant::now() - Duration::from_secs(1);
            let mut last_ui_sig: Option<UiEmitSig> = None;
            let lightbar_epoch = Instant::now();
            let mut last_sent_report: Option<DS4Report> = None;
            let mut pending_vigem_flush = false;
            let mut last_vigem_submit = Instant::now() - Duration::from_millis(5);
            let mut last_transport = Transport::Usb;
            let mut last_scan = Instant::now() - Duration::from_secs(5);
            let mut last_env_poll = Instant::now() - Duration::from_secs(5);
            let mut vigem_ok = VigemClient::connect().is_ok();
            let mut buf = [0u8; 128];
            let mut pkt_batch: Vec<DualSenseInput> = Vec::with_capacity(64);
            let mut cached_rev: u64 = 0;
            let (mut cached_profile, mut cached_hw_mods, mut cached_hw_triggers, mut cached_hw_switches) = {
                let g = state.lock().unwrap_or_else(|p| p.into_inner());
                (
                    g.store.active().clone(),
                    g.store.hardware_modules.clone(),
                    g.store.hardware_triggers.clone(),
                    g.store.hardware_switches,
                )
            };

            let mut was_usb_suspended = false;
            loop {
                let (
                    sim_sticks,
                    sim_shoulders,
                    sim_gyro,
                    reset_filters,
                    reset_sw_stats,
                    usb_suspended,
                    ui_active,
                    ui_focused,
                    ui_wave_active,
                    force_ui_emit,
                    gcal_active,
                ) = {
                    let mut guard = state.lock().unwrap_or_else(|p| p.into_inner());
                    if guard.config_revision != cached_rev {
                        cached_profile = guard.store.active().clone();
                        cached_hw_mods = guard.store.hardware_modules.clone();
                        cached_hw_triggers = guard.store.hardware_triggers.clone();
                        cached_hw_switches = guard.store.hardware_switches;
                        cached_rev = guard.config_revision;
                    }
                    let reset_req = guard.reset_filter_req;
                    guard.reset_filter_req = false;
                    let reset_sw_req = guard.switch_stats_reset_req;
                    guard.switch_stats_reset_req = false;
                    let force_emit = guard.force_ui_emit;
                    guard.force_ui_emit = false;
                    let usb_susp = guard
                        .suspend_hid_until
                        .is_some_and(|until| Instant::now() < until);
                    if !usb_susp {
                        guard.suspend_hid_until = None;
                    }
                    (
                        (guard.sim_lx, guard.sim_ly, guard.sim_rx, guard.sim_ry),
                        (guard.sim_l2, guard.sim_r2, guard.sim_l1, guard.sim_r1),
                        guard.sim_gyro,
                        reset_req,
                        reset_sw_req,
                        usb_susp,
                        guard.ui_active,
                        guard.ui_focused,
                        guard.ui_wave_active,
                        force_emit,
                        guard.gyro_calibration_session.as_ref().is_some_and(|g| !g.done),
                    )
                };
                let desired_mode = cached_profile.output_mode;
                let left_cfg = &cached_profile.left_stick;
                let right_cfg = &cached_profile.right_stick;
                let left_trig_cfg = &cached_profile.left_trigger;
                let right_trig_cfg = &cached_profile.right_trigger;
                let left_bump_cfg = &cached_profile.left_bumper;
                let right_bump_cfg = &cached_profile.right_bumper;
                let gyro_cfg = &cached_profile.gyro;
                let lightbar_cfg = cached_profile.lightbar;
                let prof_name = &cached_profile.name;

                if usb_suspended {
                    if active_dev.is_some() {
                        active_dev = None;
                        imu_cal = ImuFactoryCalibration::default();
                        fw_info = None;
                        last_hw_input = None;
                        last_stops = None;
                        last_led_sent = None;
                        pending_vigem_flush = false;
                        measured_hz = 0;
                        measured_mcu_hz = 0;
                        poll_count = 0;
                        mcu_count = 0;
                    }
                    was_usb_suspended = true;
                    thread::sleep(Duration::from_millis(25));
                    continue;
                }
                if was_usb_suspended {
                    was_usb_suspended = false;
                    hidhide_checked_while_disconnected = false;
                    last_scan = Instant::now() - Duration::from_secs(5);
                }

                if last_env_poll.elapsed() >= Duration::from_secs(5) {
                    last_env_poll = Instant::now();
                    let next_hidhide_ok = check_hidhide_installed();
                    if next_hidhide_ok && !hidhide_ok {
                        hidhide_checked_while_disconnected = false;
                    }
                    hidhide_ok = next_hidhide_ok;
                    vigem_ok = vigem_target.is_some() || VigemClient::connect().is_ok();
                    monitor_hz = detect_monitor_refresh_hz();
                }

                if active_dev.is_none() && last_scan.elapsed() >= Duration::from_secs(1) {
                    last_scan = Instant::now();
                    if active_dev.is_none() {
                        if hid.is_none() {
                            match hidapi::HidApi::new() {
                                Ok(api) => {
                                    hid_init_err = None;
                                    hid = Some(api);
                                }
                                Err(e) => {
                                    hid_init_err = Some(format!("HID init failed: {e}"));
                                }
                            }
                        }
                        let ran_hidhide_check_now = hidhide_ok && !hidhide_checked_while_disconnected;
                        if !hidhide_ok {
                            hidhide_blocked_msg = None;
                        }
                        if ran_hidhide_check_now {
                            hidhide_checked_while_disconnected = true;
                            if let Ok(exe) = std::env::current_exe() {
                                hidhide_blocked_msg = ensure_hidhide_exe_allowed(&exe).err();
                            }
                        }
                        if let Some(ref mut api) = hid {
                            match try_open_dualsense(api, &mut active_dev, &mut imu_cal, &mut fw_info) {
                                Ok(true) => {
                                    hid_scan_err = None;
                                    hidhide_blocked_msg = None;
                                    last_stops = None;
                                    last_led_sent = None;
                                    last_ui_sig = None;
                                    pending_vigem_flush = false;
                                    hidhide_checked_while_disconnected = false;
                                }
                                Ok(false) => {
                                    hid_scan_err = None;
                                    if ran_hidhide_check_now && hidhide_blocked_msg.is_none() {
                                        if let Ok(exe) = std::env::current_exe() {
                                            hidhide_blocked_msg = diagnose_hidhide_blocking(&exe);
                                        }
                                    }
                                }
                                Err(e) => {
                                    hid_scan_err = Some(e);
                                }
                            }
                        } else {
                            hid_scan_err = hid_init_err.clone();
                        }
                    }
                }
                if reset_filters {
                    left_filter.reset();
                    right_filter.reset();
                    gyro_proc.reset_filters();
                }
                if reset_sw_stats {
                    switch_matrix.reset_stats();
                    last_switch_stats = HardwareSwitchStats {
                        conditioned_buttons: last_switch_buttons,
                        ..HardwareSwitchStats::default()
                    };
                }

                let mut last_error: Option<String> = if active_dev.is_none() {
                    hid_scan_err.clone().or_else(|| hidhide_blocked_msg.clone())
                } else {
                    None
                };

                match desired_mode {
                    OutputMode::VirtualDs4 => {
                        if vigem_target.is_none() && active_dev.is_some() {
                            match VigemClient::connect() {
                                Ok(client) => {
                                    let mut target =
                                        DualShock4Wired::new(client, TargetId::DUALSHOCK4_WIRED);
                                    if let Err(e) = target.plugin().and_then(|_| target.wait_ready()) {
                                        last_error = Some(format!("ViGEm plugin error: {e:?}"));
                                    } else {
                                        vigem_target = Some(target);
                                    }
                                }
                                Err(e) => {
                                    last_error = Some(format!("ViGEmBus unavailable: {e:?}"));
                                }
                            }
                        }
                    }
                    OutputMode::NativePassThrough => {
                        if vigem_target.is_some() {
                            vigem_target = None;
                            last_sent_report = None;
                        }
                    }
                }

                let mut cal_or_gcal_active = gcal_active;
                if let Ok(g) = state.try_lock() {
                    if g.calibration_session.is_some() || g.module_probe.is_some() {
                        cal_or_gcal_active = true;
                    }
                }
                let low_latency_cfg = LowLatencyConfig {
                    enabled: cached_hw_mods.low_latency_8k_16bit,
                };
                let passthrough_eco_idle = matches!(desired_mode, OutputMode::NativePassThrough)
                    && !ui_active
                    && !cal_or_gcal_active
                    && !gyro_cfg.enabled;

                let mut connected = false;
                let mut transport_label = "simulated";
                let mut sim_buttons = 0x0008_u16;
                if sim_shoulders.2 {
                    sim_buttons |= 0x0100;
                }
                if sim_shoulders.3 {
                    sim_buttons |= 0x0200;
                }
                let mut input = DualSenseInput {
                    lx: sim_sticks.0,
                    ly: sim_sticks.1,
                    rx: sim_sticks.2,
                    ry: sim_sticks.3,
                    l2: sim_shoulders.0,
                    r2: sim_shoulders.1,
                    ds4_buttons: sim_buttons,
                    ..Default::default()
                };

                let mut has_input_ready = true;
                pkt_batch.clear();

                if let Some((ref dev, ref _name)) = active_dev {
                    connected = true;
                    if passthrough_eco_idle {
                        // In Casual/Pass-Through while game runs full-screen, drain HID cleanly at ~60Hz (~0% CPU).
                        while let Ok(m) = dev.read(&mut buf) {
                            if m == 0 {
                                break;
                            }
                            if let Some(parsed) = parse_input_report(&buf[..m]) {
                                input = parsed;
                                last_hw_input = Some(parsed);
                                last_transport = parsed.transport;
                                transport_label = match parsed.transport {
                                    Transport::Usb => "usb",
                                    Transport::Bluetooth => "bluetooth",
                                };
                            }
                        }
                        thread::sleep(Duration::from_millis(16));
                    } else {
                        let read_wait_ms = if pending_vigem_flush { 1 } else { 2 };
                        match dev.read_timeout(&mut buf, read_wait_ms) {
                            Ok(n) if n > 0 => {
                                if let Some(parsed) = parse_input_report(&buf[..n]) {
                                    pkt_batch.push(parsed);
                                    poll_count += 1;
                                }
                                let mut drained = 0u32;
                                while drained < 63 {
                                    match dev.read(&mut buf) {
                                        Ok(m) if m > 0 => {
                                            if let Some(parsed) = parse_input_report(&buf[..m]) {
                                                pkt_batch.push(parsed);
                                                poll_count += 1;
                                            }
                                            drained += 1;
                                        }
                                        _ => break,
                                    }
                                }
                            }
                            Ok(_) => {}
                            Err(_) => {
                                active_dev = None;
                                imu_cal = ImuFactoryCalibration::default();
                                fw_info = None;
                                vigem_target = None;
                                last_sent_report = None;
                                pending_vigem_flush = false;
                                last_hw_input = None;
                                connected = false;
                                last_stops = None;
                                last_led_sent = None;
                            }
                        }

                        if connected {
                            if let Some(&latest_pkt) = pkt_batch.last() {
                                // Keep last_hw_input pointing to the pre-batch sample so the sequential loop below
                                // computes firmware_dt_secs(prev_ts, pkt_batch[0].ts) and deduplicates accurately.
                                input = latest_pkt;
                                last_transport = latest_pkt.transport;
                                transport_label = match latest_pkt.transport {
                                    Transport::Usb => "usb",
                                    Transport::Bluetooth => "bluetooth",
                                };
                            } else if let Some((hw_in, _)) = resolve_hw_input(&mut last_hw_input, None)
                            {
                                input = hw_in;
                                last_transport = hw_in.transport;
                                transport_label = match hw_in.transport {
                                    Transport::Usb => "usb",
                                    Transport::Bluetooth => "bluetooth",
                                };
                            } else {
                                has_input_ready = false;
                            }
                        }
                    }
                } else {
                    last_hw_input = None;
                    let idle_ms = if ui_active && ui_focused { 16 } else { 60 };
                    thread::sleep(Duration::from_millis(idle_ms));
                }

                // Sync physical DualSense Adaptive Trigger feel only when mode/stop config changes
                if let Some((ref dev, _)) = active_dev {
                    let target_stops = match desired_mode {
                        OutputMode::VirtualDs4 => (
                            desired_mode,
                            left_trig_cfg.physical_stop,
                            right_trig_cfg.physical_stop,
                        ),
                        OutputMode::NativePassThrough => (
                            desired_mode,
                            PhysicalTriggerStop::Off,
                            PhysicalTriggerStop::Off,
                        ),
                    };
                    if last_stops != Some(target_stops) {
                        let pkt = build_trigger_stop_report(
                            last_transport,
                            target_stops.1,
                            target_stops.2,
                        );
                        let _ = dev.write(&pkt);
                        last_stops = Some(target_stops);
                    }
                }

                if poll_window_start.elapsed() >= Duration::from_secs(1) {
                    measured_hz = poll_count;
                    measured_mcu_hz = mcu_count;
                    poll_count = 0;
                    mcu_count = 0;
                    poll_window_start = Instant::now();
                }

                let sim_dt_secs = last_frame_time.elapsed().as_secs_f64();
                last_frame_time = Instant::now();

                let (left_out, right_out, gyro_out, left_bumper_out, right_bumper_out, left_trigger_out, right_trigger_out) =
                    if connected {
                        if !has_input_ready {
                            (
                                last_left_out.clone(),
                                last_right_out.clone(),
                                last_gyro_out,
                                last_l1_out,
                                last_r1_out,
                                last_l2_out,
                                last_r2_out,
                            )
                        } else if !pkt_batch.is_empty() {
                            let host_batch_dt = last_stick_time.elapsed().as_secs_f64();
                            // Count genuine new MCU frames so host fallback dt distributes evenly across bursts.
                            let mut probe_prev = last_hw_input;
                            let mut new_samples = 0usize;
                            for pkt in &pkt_batch {
                                if !is_duplicate_mcu_sample(probe_prev.as_ref(), pkt) {
                                    new_samples += 1;
                                    probe_prev = Some(*pkt);
                                }
                            }
                            if new_samples > 0 {
                                last_stick_time = Instant::now();
                            }
                            let fallback_dt =
                                (host_batch_dt / (new_samples.max(1) as f64)).clamp(0.0001, 0.05);
                            let mut batch_mouse_dx = 0i32;
                            let mut batch_mouse_dy = 0i32;

                            for (idx, pkt) in pkt_batch.iter().copied().enumerate() {
                                if is_duplicate_mcu_sample(last_hw_input.as_ref(), &pkt) {
                                    continue;
                                }
                                mcu_count += 1;
                                let prev_ts = last_hw_input.and_then(|h| h.sensor_timestamp);
                                let sample_dt = firmware_dt_secs(prev_ts, pkt.sensor_timestamp)
                                    .filter(|&d| d > 0.0)
                                    .unwrap_or(fallback_dt);
                                let sample_dt_ms = sample_dt * 1000.0;
                                last_hw_input = Some(pkt);
                                input = pkt;

                                let (sw_btns, sw_stats, l1_out_val, r1_out_val) = step_switches_and_bumpers(
                                    pkt.ds4_buttons,
                                    &cached_hw_switches,
                                    left_bump_cfg,
                                    right_bump_cfg,
                                    sample_dt_ms,
                                    &mut switch_matrix,
                                    &mut l1_state,
                                    &mut r1_state,
                                );
                                last_switch_buttons = sw_btns;
                                last_switch_stats = sw_stats;
                                last_l1_out = l1_out_val;
                                last_r1_out = r1_out_val;
                                last_l2_out = left_trig_cfg.process_with_hardware(
                                    pkt.l2,
                                    &mut l2_state,
                                    sample_dt_ms,
                                    &cached_hw_triggers.left,
                                    cached_hw_mods.low_latency_8k_16bit,
                                );
                                last_r2_out = right_trig_cfg.process_with_hardware(
                                    pkt.r2,
                                    &mut r2_state,
                                    sample_dt_ms,
                                    &cached_hw_triggers.right,
                                    cached_hw_mods.low_latency_8k_16bit,
                                );

                                let ads_active = last_l1_out.held_pressed || last_l2_out.held_actuated;
                                let fire_active = last_r1_out.held_pressed || last_r2_out.held_actuated;
                                let touchpad_held = (pkt.ds4_special & 0x02) != 0;

                                let mut finished_gyro_cal: Option<GyroCalibration> = None;
                                if ui_active || cal_or_gcal_active {
                                    if let Ok(mut guard) = state.try_lock() {
                                        if ui_active {
                                            if guard.recent_raw_samples.len() >= 256 {
                                                guard.recent_raw_samples.pop_front();
                                            }
                                            guard
                                                .recent_raw_samples
                                                .push_back((pkt.lx, pkt.ly, pkt.rx, pkt.ry));
                                        }
                                        if let Some(ref mut sess) = guard.calibration_session {
                                            let (cx, cy) = match sess.side {
                                                StickSide::Left => (pkt.lx, pkt.ly),
                                                StickSide::Right => (pkt.rx, pkt.ry),
                                            };
                                            sess.push_sample(cx, cy);
                                        }
                                        if let Some(ref mut mprobe) = guard.module_probe {
                                            let (px, py) = match mprobe.side {
                                                StickSide::Left => (pkt.lx, pkt.ly),
                                                StickSide::Right => (pkt.rx, pkt.ry),
                                            };
                                            mprobe.push_sample(px, py, sample_dt);
                                        }
                                        if pkt.has_imu && gcal_active {
                                            let raw_gyro_dps = imu_cal.calibrated_gyro_dps(pkt.raw_gyro);
                                            if let Some(ref mut gcal) = guard.gyro_calibration_session {
                                                if !gcal.done && gcal.push_sample(raw_gyro_dps) {
                                                    finished_gyro_cal =
                                                        Some(gcal.apply_to(&gyro_cfg.calibration));
                                                }
                                            }
                                            if let Some(c) = finished_gyro_cal {
                                                guard.store.active_mut().gyro.calibration = c;
                                                guard.bump_revision();
                                            }
                                        }
                                    }
                                }

                                let combat_sigs = combat_signals_from_outputs(
                                    &last_l1_out,
                                    &last_l2_out,
                                    &last_r1_out,
                                    &last_r2_out,
                                );
                                last_left_out = left_cfg.process_with_hardware_signals(
                                    pkt.lx,
                                    pkt.ly,
                                    Some(&mut left_filter),
                                    sample_dt,
                                    false,
                                    false,
                                    combat_sigs,
                                    &cached_hw_mods.left,
                                    &low_latency_cfg,
                                );
                                last_right_out = right_cfg.process_with_hardware_signals(
                                    pkt.rx,
                                    pkt.ry,
                                    Some(&mut right_filter),
                                    sample_dt,
                                    ads_active,
                                    fire_active,
                                    combat_sigs,
                                    &cached_hw_mods.right,
                                    &low_latency_cfg,
                                );
                                if pkt.has_imu && gyro_cfg.enabled {
                                    if let Some(c) = finished_gyro_cal {
                                        let mut next = gyro_cfg.clone();
                                        next.calibration = c;
                                        last_gyro_out = gyro_proc.process(
                                            &next,
                                            pkt.raw_gyro,
                                            pkt.raw_accel,
                                            &imu_cal,
                                            sample_dt,
                                            ads_active,
                                            fire_active,
                                            touchpad_held,
                                        );
                                        apply_right_gyro_fusion_with_mode(
                                            right_cfg,
                                            &next,
                                            &mut last_right_out,
                                            &last_gyro_out,
                                            cached_hw_mods.low_latency_8k_16bit,
                                            &mut right_filter,
                                        );
                                    } else {
                                        last_gyro_out = gyro_proc.process(
                                            gyro_cfg,
                                            pkt.raw_gyro,
                                            pkt.raw_accel,
                                            &imu_cal,
                                            sample_dt,
                                            ads_active,
                                            fire_active,
                                            touchpad_held,
                                        );
                                        apply_right_gyro_fusion_with_mode(
                                            right_cfg,
                                            gyro_cfg,
                                            &mut last_right_out,
                                            &last_gyro_out,
                                            cached_hw_mods.low_latency_8k_16bit,
                                            &mut right_filter,
                                        );
                                    }
                                    batch_mouse_dx += last_gyro_out.mouse_dx;
                                    batch_mouse_dy += last_gyro_out.mouse_dy;
                                } else if !gyro_cfg.enabled && last_gyro_out.active {
                                    last_gyro_out = GyroOutput::default();
                                }

                                // Flush intermediate digital button/trigger transitions inside multi-packet bursts immediately
                                if idx + 1 < pkt_batch.len() {
                                    if let (OutputMode::VirtualDs4, Some(ref mut target)) =
                                        (desired_mode, &mut vigem_target)
                                    {
                                        let b_mid = apply_bumpers(last_switch_buttons, &last_l1_out, &last_r1_out);
                                        let (btns_mid, l2_mid, r2_mid) =
                                            apply_triggers(b_mid, &last_l2_out, &last_r2_out);
                                        let mid_report = DS4Report {
                                            thumb_lx: last_left_out.out_u8_x,
                                            thumb_ly: last_left_out.out_u8_y,
                                            thumb_rx: last_right_out.out_u8_x,
                                            thumb_ry: last_right_out.out_u8_y,
                                            buttons: btns_mid,
                                            special: pkt.ds4_special,
                                            trigger_l: l2_mid,
                                            trigger_r: r2_mid,
                                        };
                                        if last_sent_report.as_ref().is_some_and(|p| {
                                            p.buttons != mid_report.buttons
                                                || p.special != mid_report.special
                                                || p.trigger_l != mid_report.trigger_l
                                                || p.trigger_r != mid_report.trigger_r
                                        }) && target.update(&mid_report).is_ok()
                                        {
                                            last_sent_report = Some(mid_report);
                                            last_vigem_submit = Instant::now();
                                        }
                                    }
                                }
                            }
                            if should_emit_os_mouse(connected, last_hw_input.is_some_and(|h| h.has_imu))
                                && (batch_mouse_dx != 0 || batch_mouse_dy != 0)
                            {
                                emit_mouse_delta(batch_mouse_dx, batch_mouse_dy);
                            }
                            (
                                last_left_out,
                                last_right_out,
                                last_gyro_out,
                                last_l1_out,
                                last_r1_out,
                                last_l2_out,
                                last_r2_out,
                            )
                        } else {
                            (
                                last_left_out,
                                last_right_out,
                                last_gyro_out,
                                last_l1_out,
                                last_r1_out,
                                last_l2_out,
                                last_r2_out,
                            )
                        }
                    } else {
                        // Disconnected Interactive Preview mode (never fires OS SendInput mouse events)
                        if let Ok(mut guard) = state.lock() {
                            if let Some(ref mut sess) = guard.calibration_session {
                                let (cx, cy) = match sess.side {
                                    StickSide::Left => (input.lx, input.ly),
                                    StickSide::Right => (input.rx, input.ry),
                                };
                                sess.push_sample(cx, cy);
                            }
                            if let Some(ref mut mprobe) = guard.module_probe {
                                let (px, py) = match mprobe.side {
                                    StickSide::Left => (input.lx, input.ly),
                                    StickSide::Right => (input.rx, input.ry),
                                };
                                mprobe.push_sample(px, py, sim_dt_secs);
                            }
                            let mut finished_sim_cal: Option<GyroCalibration> = None;
                            if gcal_active {
                                if let Some(ref mut gcal) = guard.gyro_calibration_session {
                                    if !gcal.done && gcal.push_sample(sim_gyro) {
                                        finished_sim_cal =
                                            Some(gcal.apply_to(&gyro_cfg.calibration));
                                    }
                                }
                            }
                            if let Some(c) = finished_sim_cal {
                                guard.store.active_mut().gyro.calibration = c;
                                guard.bump_revision();
                            }
                        }
                        let sim_dt_ms = sim_dt_secs * 1000.0;
                        let (sw_btns, sw_stats, l1_out_val, r1_out_val) = step_switches_and_bumpers(
                            input.ds4_buttons,
                            &cached_hw_switches,
                            left_bump_cfg,
                            right_bump_cfg,
                            sim_dt_ms,
                            &mut switch_matrix,
                            &mut l1_state,
                            &mut r1_state,
                        );
                        last_switch_buttons = sw_btns;
                        last_switch_stats = sw_stats;
                        last_l1_out = l1_out_val;
                        last_r1_out = r1_out_val;
                        last_l2_out = left_trig_cfg.process_with_hardware(
                            input.l2,
                            &mut l2_state,
                            sim_dt_ms,
                            &cached_hw_triggers.left,
                            cached_hw_mods.low_latency_8k_16bit,
                        );
                        last_r2_out = right_trig_cfg.process_with_hardware(
                            input.r2,
                            &mut r2_state,
                            sim_dt_ms,
                            &cached_hw_triggers.right,
                            cached_hw_mods.low_latency_8k_16bit,
                        );
                        let ads_active = last_l1_out.held_pressed || last_l2_out.held_actuated;
                        let fire_active = last_r1_out.held_pressed || last_r2_out.held_actuated;
                        let combat_sigs = combat_signals_from_outputs(
                            &last_l1_out,
                            &last_l2_out,
                            &last_r1_out,
                            &last_r2_out,
                        );
                        last_left_out = left_cfg.process_with_hardware_signals(
                            input.lx,
                            input.ly,
                            Some(&mut left_filter),
                            sim_dt_secs,
                            false,
                            false,
                            combat_sigs,
                            &cached_hw_mods.left,
                            &low_latency_cfg,
                        );
                        last_right_out = right_cfg.process_with_hardware_signals(
                            input.rx,
                            input.ry,
                            Some(&mut right_filter),
                            sim_dt_secs,
                            ads_active,
                            fire_active,
                            combat_sigs,
                            &cached_hw_mods.right,
                            &low_latency_cfg,
                        );
                        if gyro_cfg.enabled {
                            last_gyro_out = gyro_proc.process_dps(
                                gyro_cfg,
                                sim_gyro,
                                [0.0, 1.0, 0.0],
                                sim_dt_secs,
                                ads_active,
                                fire_active,
                                false,
                            );
                            apply_right_gyro_fusion_with_mode(
                                right_cfg,
                                gyro_cfg,
                                &mut last_right_out,
                                &last_gyro_out,
                                cached_hw_mods.low_latency_8k_16bit,
                                &mut right_filter,
                            );
                        } else if last_gyro_out.active {
                            last_gyro_out = GyroOutput::default();
                        }
                        (
                            last_left_out,
                            last_right_out,
                            last_gyro_out,
                            last_l1_out,
                            last_r1_out,
                            last_l2_out,
                            last_r2_out,
                        )
                    };

                // Critical latency path: submit Virtual DS4 output immediately before wave buffers, LED writes, or UI IPC.
                let buttons_with_bumpers =
                    apply_bumpers(last_switch_buttons, &left_bumper_out, &right_bumper_out);
                let (out_buttons, out_l2, out_r2) =
                    apply_triggers(buttons_with_bumpers, &left_trigger_out, &right_trigger_out);

                if let (OutputMode::VirtualDs4, Some(ref mut target)) =
                    (desired_mode, &mut vigem_target)
                {
                    if connected && has_input_ready {
                        let report = DS4Report {
                            thumb_lx: left_out.out_u8_x,
                            thumb_ly: left_out.out_u8_y,
                            thumb_rx: right_out.out_u8_x,
                            thumb_ry: right_out.out_u8_y,
                            buttons: out_buttons,
                            special: input.ds4_special,
                            trigger_l: out_l2,
                            trigger_r: out_r2,
                        };
                        let min_vigem_gap = if cached_hw_mods.low_latency_8k_16bit {
                            Duration::from_micros(125)
                        } else {
                            Duration::from_micros(350)
                        };
                        if should_submit_vigem_report_with_gap(
                            last_sent_report.as_ref(),
                            &report,
                            last_vigem_submit.elapsed(),
                            min_vigem_gap,
                        ) {
                            if let Err(e) = target.update(&report) {
                                last_error = Some(format!("DS4 submit error: {e:?}"));
                            } else {
                                last_sent_report = Some(report);
                                last_vigem_submit = Instant::now();
                                pending_vigem_flush = false;
                            }
                        } else {
                            pending_vigem_flush = last_sent_report.as_ref() != Some(&report);
                        }
                    }
                }

                // Sample waveforms only while UI waveform monitor is visible to save heap & IPC churn.
                if ui_active && ui_wave_active {
                    if last_wave_sample.elapsed() >= Duration::from_millis(2) {
                        last_wave_sample = Instant::now();
                        let to_i8 = |v: f64| -> i8 { (v.clamp(-1.0, 1.0) * 127.0).round() as i8 };
                        if left_wave_buf.len() < 24 {
                            left_wave_buf.push(WaveSample {
                                rx: to_i8(left_out.raw_norm_x),
                                ry: to_i8(left_out.raw_norm_y),
                                fx: to_i8(left_out.filtered_norm_x),
                                fy: to_i8(left_out.filtered_norm_y),
                            });
                        }
                        if right_wave_buf.len() < 24 {
                            right_wave_buf.push(WaveSample {
                                rx: to_i8(right_out.raw_norm_x),
                                ry: to_i8(right_out.raw_norm_y),
                                fx: to_i8(right_out.filtered_norm_x),
                                fy: to_i8(right_out.filtered_norm_y),
                            });
                        }
                    }
                } else {
                    left_wave_buf.clear();
                    right_wave_buf.clear();
                }

                let lightbar_rgb = evaluate_lightbar_rgb(
                    &lightbar_cfg,
                    lightbar_epoch.elapsed().as_secs_f64(),
                    last_l1_out.held_pressed || last_l2_out.held_actuated,
                    last_r1_out.held_pressed || last_r2_out.held_actuated,
                );
                if let Some((ref dev, _)) = active_dev {
                    let target_led = (
                        last_transport,
                        lightbar_rgb,
                        lightbar_cfg.player_leds & 0x1F,
                    );
                    let led_min_interval = match last_transport {
                        Transport::Usb => Duration::from_millis(45),
                        Transport::Bluetooth => Duration::from_millis(100),
                    };
                    // Defer periodic HID OUT writes on queued burst frames so synchronous writes never stall IN polling.
                    let safe_to_write_led =
                        pkt_batch.len() <= 1 || last_led_write.elapsed() >= Duration::from_millis(200);
                    if safe_to_write_led
                        && last_led_sent != Some(target_led)
                        && last_led_write.elapsed() >= led_min_interval
                    {
                        let pkt = build_led_output_report(
                            target_led.0,
                            target_led.1[0],
                            target_led.1[1],
                            target_led.1[2],
                            target_led.2,
                        );
                        let _ = dev.write(&pkt);
                        last_led_sent = Some(target_led);
                        last_led_write = Instant::now();
                    }
                }

                let ui_special =
                    (input.ds4_special & 0x03) | if input.mute_pressed { 0x04 } else { 0x00 };
                let (cal_snap, gcal_snap, mprobe_snap, probe_sig) = state
                    .try_lock()
                    .ok()
                    .map(|g| {
                        let msnap = g.module_probe.as_ref().map(|m| m.snapshot()).unwrap_or_default();
                        let psig = ((msnap.phase as u32) << 24)
                            | (((msnap.idle_progress * 100.0) as u32) << 12)
                            | ((msnap.release_count as u32) << 8)
                            | ((msnap.sweep_coverage_pct as u32) & 0xFF);
                        (
                            g.calibration_session.as_ref().map(|s| s.snapshot()).unwrap_or_default(),
                            g.gyro_calibration_session.as_ref().map(|s| s.snapshot()).unwrap_or_default(),
                            msnap,
                            psig,
                        )
                    })
                    .unwrap_or_default();
                let ui_sig = UiEmitSig {
                    lx: input.lx,
                    ly: input.ly,
                    rx: input.rx,
                    ry: input.ry,
                    l2: input.l2,
                    r2: input.r2,
                    out_lx: left_out.out_u8_x,
                    out_ly: left_out.out_u8_y,
                    out_rx: right_out.out_u8_x,
                    out_ry: right_out.out_u8_y,
                    out_l2,
                    out_r2,
                    buttons: input.ds4_buttons,
                    conditioned_buttons: last_switch_stats.conditioned_buttons,
                    switch_counters: (
                        last_switch_stats.dropouts_bridged,
                        last_switch_stats.chatter_blocked,
                        last_switch_stats.dpad_diagonals_blocked,
                        last_switch_stats.stick_clicks_blocked,
                    ),
                    bit_zone_sig: (
                        (last_left_out.active_bit_depth * 10.0).round() as u16,
                        (last_right_out.active_bit_depth * 10.0).round() as u16,
                        (last_left_out.combat_zone_blend * 100.0).round() as u8,
                        (last_right_out.combat_zone_blend * 100.0).round() as u8,
                    ),
                    special: ui_special,
                    lightbar: lightbar_rgb,
                    connected,
                    polling_hz: measured_hz,
                    probe_state_sig: probe_sig,
                };
                let has_waves = !left_wave_buf.is_empty() || !right_wave_buf.is_empty();
                let ui_changed =
                    ui_significant_change(last_ui_sig.as_ref(), &ui_sig) || force_ui_emit;
                let exact_same = last_ui_sig == Some(ui_sig) && !has_waves && !force_ui_emit;
                if should_emit_ui_telemetry(
                    ui_active,
                    ui_focused,
                    ui_changed,
                    exact_same,
                    last_ui_emit.elapsed(),
                ) {
                    last_ui_emit = Instant::now();
                    last_ui_sig = Some(ui_sig);
                    let final_dev_name = if connected {
                        active_dev
                            .as_ref()
                            .map(|(_, n)| n.as_str())
                            .unwrap_or("Sony DualSense")
                    } else {
                        "Interactive Preview"
                    };
                    let l_drift = left_filter.hardware.drift_lsb();
                    let r_drift = right_filter.hardware.drift_lsb();
                    let frame = TelemetryFrame {
                        connected,
                        transport: transport_label,
                        device_name: final_dev_name.to_string(),
                        polling_hz: measured_hz,
                        mcu_hz: measured_mcu_hz,
                        monitor_hz,
                        firmware_info: fw_info.clone(),
                        vigem_available: vigem_ok,
                        hidhide_detected: hidhide_ok,
                        output_mode: desired_mode,
                        active_profile: prof_name.clone(),
                        raw_lx: input.lx,
                        raw_ly: input.ly,
                        raw_rx: input.rx,
                        raw_ry: input.ry,
                        raw_l2: input.l2,
                        raw_r2: input.r2,
                        left_out,
                        right_out,
                        left_wave: std::mem::take(&mut left_wave_buf),
                        right_wave: std::mem::take(&mut right_wave_buf),
                        left_trigger_out,
                        right_trigger_out,
                        left_bumper_out,
                        right_bumper_out,
                        calibration: cal_snap,
                        gyro_out,
                        gyro_calibration: gcal_snap,
                        lightbar_rgb,
                        raw_buttons: input.ds4_buttons,
                        raw_special: ui_special,
                        left_hw_drift_lsb: [l_drift.0, l_drift.1],
                        right_hw_drift_lsb: [r_drift.0, r_drift.1],
                        effective_phase_lead_ms: right_filter.hardware.last_phase_lead_ms(),
                        virtual_16bit_active: cached_hw_mods.low_latency_8k_16bit,
                        module_probe: mprobe_snap,
                        hardware_switch_stats: last_switch_stats,
                        left_trigger_phase_lead_ms: left_trigger_out.phase_lead_ms,
                        right_trigger_phase_lead_ms: right_trigger_out.phase_lead_ms,
                        last_error,
                    };
                    if let Ok(mut guard) = state.try_lock() {
                        guard.latest_telemetry = frame.clone();
                    }
                    let _ = ui_tx.try_send(frame);
                }
            }
        })
        .expect("failed to spawn ds5-dsp-loop thread");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_ui_emit_pacing_bursts_on_input_change() {
        assert!(!should_emit_ui_telemetry(false, true, true, false, Duration::from_millis(50)));
        assert!(!should_emit_ui_telemetry(true, true, true, false, Duration::from_millis(8)));
        assert!(should_emit_ui_telemetry(true, true, true, false, Duration::from_millis(16)));
        assert!(!should_emit_ui_telemetry(true, false, true, false, Duration::from_millis(120)));
        assert!(should_emit_ui_telemetry(true, false, true, false, Duration::from_millis(160)));
        assert!(!should_emit_ui_telemetry(true, true, false, true, Duration::from_millis(300)));
        assert!(should_emit_ui_telemetry(true, true, false, true, Duration::from_millis(1000)));
        assert!(!should_emit_ui_telemetry(true, false, false, true, Duration::from_millis(1200)));
        assert!(should_emit_ui_telemetry(true, false, false, true, Duration::from_millis(2000)));

        // +-1 LSB idle ADC noise at rest must not wake 60 Hz UI redraws
        let a = UiEmitSig {
            lx: 128, ly: 128, rx: 128, ry: 128, l2: 0, r2: 0,
            out_lx: 128, out_ly: 128, out_rx: 128, out_ry: 128, out_l2: 0, out_r2: 0,
            buttons: 0x0008, conditioned_buttons: 0x0008, switch_counters: (0, 0, 0, 0), bit_zone_sig: (160, 160, 0, 0), special: 0, lightbar: [0; 3], connected: true, polling_hz: 1000,
            probe_state_sig: 0,
        };
        let idle_noise = UiEmitSig { rx: 127, ..a };
        let active_move = UiEmitSig { rx: 130, out_rx: 130, ..a };
        assert!(!ui_significant_change(Some(&a), &idle_noise));
        assert!(ui_significant_change(Some(&a), &active_move));
    }

    #[test]
    fn bumpers_and_triggers_route_independently_without_overlap() {
        let lb = BumperOutput {
            raw_pressed: true,
            out_pressed: true,
            held_pressed: true,
            turbo_active: false,
            dropouts_bridged: 0,
            max_dropout_ms: 0.0,
        };
        let rb = BumperOutput::default();
        let lt = TriggerOutput::default();
        let rt = TriggerOutput {
            raw_norm: 0.5,
            out_norm: 1.0,
            out_u8: 255,
            actuated: true,
            held_actuated: true,
            turbo_active: false,
            phase_lead_ms: 0.0,
        };

        let after_bumpers = apply_bumpers(0x0008, &lb, &rb);
        assert_eq!(after_bumpers & 0x0300, 0x0100); // L1 only

        let (final_btns, l2, r2) = apply_triggers(after_bumpers, &lt, &rt);
        assert_eq!(final_btns & 0x0F00, 0x0100 | 0x0800); // L1 + R2 digital, R1 & L2 clear
        assert_eq!((l2, r2), (0, 255));
    }

    #[test]
    fn hw_timeout_retains_last_stick_and_buttons_instead_of_centering() {
        let mut last = None;
        assert!(resolve_hw_input(&mut last, None).is_none());

        let active = DualSenseInput {
            transport: Transport::Usb,
            lx: 200,
            ly: 128,
            rx: 155,
            ry: 162,
            l2: 240,
            r2: 255,
            ds4_buttons: 0x0308, // L1 + R1 held
            ds4_special: 0,
            ..Default::default()
        };
        let (first, fresh1) = resolve_hw_input(&mut last, Some(active)).expect("fresh frame");
        assert!(fresh1);
        assert_eq!(first, active);

        // Read timeout (latest_parsed = None) MUST preserve sticks & held L1/R1/R2 instead of 128,128
        let (held, fresh2) = resolve_hw_input(&mut last, None).expect("held frame");
        assert!(!fresh2);
        assert_eq!(held, active);
    }

    #[test]
    fn analog_only_updates_are_paced_while_bumper_edges_flush_immediately() {
        let base = DS4Report {
            thumb_lx: 128,
            thumb_ly: 128,
            thumb_rx: 128,
            thumb_ry: 128,
            buttons: 0x0008,
            special: 0,
            trigger_l: 0,
            trigger_r: 0,
        };
        let stick_step = DS4Report { thumb_rx: 132, ..base.clone() };
        let l1_press = DS4Report { buttons: 0x0108, ..stick_step.clone() };

        // Identical frame skipped; 250 us (4000 Hz) analog-only frame paced until 350 us window; L1 press flushes in 0 us
        assert!(!should_submit_vigem_report(Some(&base), &base, Duration::from_millis(5)));
        assert!(!should_submit_vigem_report(Some(&base), &stick_step, Duration::from_micros(250)));
        assert!(should_submit_vigem_report(Some(&base), &stick_step, Duration::from_micros(350)));
        assert!(should_submit_vigem_report(Some(&stick_step), &l1_press, Duration::from_micros(100)));

        // Duplicate 4000/8000 Hz overclock poll of same MCU sample is filtered, while new MCU timestamp or button edge passes
        let mcu1 = DualSenseInput {
            seq_number: 17,
            sensor_timestamp: Some(900_000),
            rx: 140,
            ..Default::default()
        };
        assert!(is_duplicate_mcu_sample(Some(&mcu1), &mcu1));
        let mcu2 = DualSenseInput {
            seq_number: 18,
            sensor_timestamp: Some(903_000),
            ..mcu1
        };
        assert!(!is_duplicate_mcu_sample(Some(&mcu1), &mcu2));
        let btn_edge = DualSenseInput {
            ds4_buttons: 0x0208,
            ..mcu1
        };
        assert!(!is_duplicate_mcu_sample(Some(&mcu1), &btn_edge));
    }

    #[test]
    fn calibration_session_completes_neutral_cardinals_and_rim_sweep() {
        let mut sess = CalibrationSession::start(StickSide::Right, 20);
        // Step 1: Neutral average across oscillating 127/128 (true center 127.50) and 128/129 (128.50)
        for i in 0..20u8 {
            sess.push_sample(if i % 2 == 0 { 127 } else { 128 }, if i % 2 == 0 { 128 } else { 129 });
        }
        assert_eq!(sess.phase, CalibrationPhase::Cardinal);
        assert!((sess.sampled_cx - 127.5).abs() < 1e-6);
        assert!((sess.sampled_cy - 128.5).abs() < 1e-6);

        // Step 2: 4-way cardinal sweeps (Right=252, Down=250, Left=4, Up=22 short) with return to center
        sess.push_sample(252, 128);
        sess.push_sample(128, 128);
        sess.push_sample(128, 250);
        sess.push_sample(128, 128);
        sess.push_sample(4, 128);
        sess.push_sample(128, 128);
        sess.push_sample(128, 22);
        sess.push_sample(128, 128);
        assert_eq!(sess.phase, CalibrationPhase::RimSweep);
        assert!(sess.cardinal_done.iter().all(|&d| d));

        // Step 3: 360-degree sweep with slight diagonal bulge
        for i in 0..72 {
            let deg = (i as f64 + 0.5) * 5.0;
            let rad = deg.to_radians();
            let r = 0.94 + 0.06 * (2.0 * rad).sin().abs();
            let rx = (sess.sampled_cx + r * 120.0 * rad.cos()).clamp(0.0, 255.0) as u8;
            let ry = (sess.sampled_cy + r * 105.0 * rad.sin()).clamp(0.0, 255.0) as u8;
            sess.push_sample(rx, ry);
        }
        let snap = sess.snapshot();
        assert!(snap.rim_coverage_pct >= 95.0, "coverage={:.1}%", snap.rim_coverage_pct);
        assert!(snap.err_after_pct < snap.err_before_pct);

        let mut prev = StickCalibration::default();
        prev.up_scale = 1.04;
        let out = sess.apply_to(&prev);
        assert_eq!((out.min_x, out.max_x, out.min_y, out.max_y), (4.0, 252.0, 22.0, 250.0));
        assert!(out.rim_cal_enabled && out.rim_gains.len() == RIM_CAL_SECTORS);
        assert!((out.up_scale - 1.04).abs() < 1e-6);
    }

    #[test]
    fn router_gyro_stick_fusion_and_os_mouse_safety_guard() {
        let stick_cfg = StickConfig::default();
        let mut stick_out = stick_cfg.process(128, 128);
        let gyro_cfg = crate::gyro::GyroConfig {
            enabled: true,
            output_mode: crate::gyro::GyroOutputMode::HybridAdsStick,
            stick_anti_deadzone: 0.08,
            stick_blend_mode: crate::gyro::GyroStickBlend::Additive,
            ..Default::default()
        };
        let gyro_stick = crate::gyro::GyroOutput {
            active: true,
            route_mode: crate::gyro::GyroOutputMode::StickFusion,
            stick_dx: 0.25,
            stick_dy: -0.10,
            ..Default::default()
        };
        apply_right_gyro_fusion(&stick_cfg, &gyro_cfg, &mut stick_out, &gyro_stick);
        assert!(stick_out.out_u8_x > 155, "expected fused +X, got {}", stick_out.out_u8_x);
        assert!(stick_out.out_u8_y < 118, "expected fused -Y, got {}", stick_out.out_u8_y);

        // MouseDirect frame must never fuse into Virtual DS4 Right Stick and must guard OS emission
        let neutral_out = stick_cfg.process(128, 128);
        let mut mouse_stick_out = neutral_out.clone();
        let gyro_mouse = crate::gyro::GyroOutput {
            active: true,
            route_mode: crate::gyro::GyroOutputMode::MouseDirect,
            stick_dx: 0.5,
            stick_dy: 0.5,
            mouse_dx: 12,
            mouse_dy: -4,
            ..Default::default()
        };
        apply_right_gyro_fusion(&stick_cfg, &gyro_cfg, &mut mouse_stick_out, &gyro_mouse);
        assert_eq!(mouse_stick_out.out_u8_x, 128);
        assert_eq!(mouse_stick_out.out_u8_y, 128);

        assert!(!should_emit_os_mouse(false, true));
        assert!(!should_emit_os_mouse(true, false));
        assert!(should_emit_os_mouse(true, true));
    }

    #[test]
    fn hidhide_whitelist_and_dualsense_priority_match_windows_paths() {
        let app_list = r#"
--app-reg "C:\Program Files\Nefarius Software Solutions\HidHide\x64\HidHideCLI.exe"
--app-reg "D:\Apps\DS Connect\DS Connect.exe"
"#;
        assert!(hidhide_app_list_contains(
            app_list,
            r"\\?\d:/Apps/DS Connect/ds connect.exe"
        ));
        assert!(!hidhide_app_list_contains(
            app_list,
            r"D:\Apps\DS Connect\Other.exe"
        ));

        let devs = "--dev-hide \"HID\\VID_054C&PID_0CE6&MI_03\\7&2e95718d&0&0000\"\n";
        assert!(hidhide_dev_list_has_dualsense(devs));
        assert!(!hidhide_dev_list_has_dualsense(
            "--dev-hide \"HID\\VID_054C&PID_05C4\\123\""
        ));

        assert!(dualsense_candidate_priority(0x0001, 0x0005) < dualsense_candidate_priority(0x0001, 0x0000));
        assert!(dualsense_candidate_priority(0x0001, 0x0000) < dualsense_candidate_priority(0xFF00, 0x0001));
    }

    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "Live check against local HidHideCLI and attached DualSense"]
    fn live_probe_dualsense_with_hidhide_whitelist() {
        let exe = std::env::current_exe().expect("current_exe");
        let clean = strip_win_verbatim_and_quotes(&exe.to_string_lossy());
        let newly_registered = ensure_hidhide_exe_allowed(&exe).expect("hidhide whitelist");

        let mut api = hidapi::HidApi::new().expect("hidapi");
        let mut active_dev = None;
        let mut imu_cal = ImuFactoryCalibration::default();
        let mut fw_info = None;
        let opened = try_open_dualsense(&mut api, &mut active_dev, &mut imu_cal, &mut fw_info)
            .expect("try_open_dualsense should not error");
        let detected_name = active_dev.as_ref().map(|(_, n)| n.clone());
        drop(active_dev);

        if newly_registered {
            if let Some(cli) = hidhide_cli_path() {
                let _ = run_hidhide_cli(&cli, &["--app-unreg", &clean]);
            }
        }
        assert!(opened, "Expected live DualSense to open after HidHide whitelist; detected={detected_name:?}");
    }

    #[test]
    fn vigem_report_pacing_honors_125us_low_latency_floor_and_skips_identical() {
        let base = DS4Report {
            thumb_lx: 128,
            thumb_ly: 128,
            thumb_rx: 128,
            thumb_ry: 128,
            buttons: 0x0008,
            special: 0,
            trigger_l: 0,
            trigger_r: 0,
        };
        let step = DS4Report { thumb_rx: 129, ..base.clone() };
        let btn = DS4Report { buttons: 0x0108, ..base.clone() };

        assert!(!should_submit_vigem_report_with_gap(
            Some(&base),
            &step,
            Duration::from_micros(100),
            Duration::from_micros(125)
        ));
        assert!(should_submit_vigem_report_with_gap(
            Some(&base),
            &step,
            Duration::from_micros(125),
            Duration::from_micros(125)
        ));
        assert!(!should_submit_vigem_report_with_gap(
            Some(&base),
            &base,
            Duration::from_micros(500),
            Duration::from_micros(125)
        ));
        assert!(should_submit_vigem_report_with_gap(
            Some(&base),
            &btn,
            Duration::from_micros(10),
            Duration::from_micros(125)
        ));
    }

    #[test]
    fn gyro_stick_fusion_uses_sub_lsb_in_low_latency_without_idle_tremor_dither() {
        let stick_cfg = StickConfig::default();
        let gyro_cfg = crate::gyro::GyroConfig {
            enabled: true,
            output_mode: crate::gyro::GyroOutputMode::StickFusion,
            stick_anti_deadzone: 0.0,
            stick_blend_mode: crate::gyro::GyroStickBlend::Additive,
            ..Default::default()
        };

        // Tremor below 0.8 deg/s & < 0.002 stick delta must stay strictly locked at 128
        let mut tremor_filter = StickFilterState::default();
        let mut tremor_stick = stick_cfg.process(128, 128);
        let tremor_gyro = crate::gyro::GyroOutput {
            active: true,
            route_mode: crate::gyro::GyroOutputMode::StickFusion,
            rate_x_dps: 0.3,
            rate_y_dps: 0.4,
            stick_dx: 0.001,
            stick_dy: 0.0,
            ..Default::default()
        };
        apply_right_gyro_fusion_with_mode(
            &stick_cfg,
            &gyro_cfg,
            &mut tremor_stick,
            &tremor_gyro,
            true,
            &mut tremor_filter,
        );
        assert_eq!(tremor_stick.out_u8_x, 128);
        assert_eq!(tremor_filter.sub_lsb_rem_x, 0.0);

        // Genuine micro-gyro motion (2.5 deg/s, stick_dx = 0.003) triggers fractional sub-LSB steps in low_latency
        let mut active_filter = StickFilterState::default();
        let active_gyro = crate::gyro::GyroOutput {
            active: true,
            route_mode: crate::gyro::GyroOutputMode::StickFusion,
            rate_x_dps: 0.0,
            rate_y_dps: 2.5,
            stick_dx: 0.003,
            stick_dy: 0.0,
            ..Default::default()
        };
        let mut outputs = Vec::new();
        for _ in 0..4 {
            let mut st = stick_cfg.process(128, 128);
            apply_right_gyro_fusion_with_mode(
                &stick_cfg,
                &gyro_cfg,
                &mut st,
                &active_gyro,
                true,
                &mut active_filter,
            );
            outputs.push(st.out_u8_x);
        }
        assert!(outputs.contains(&129), "expected fractional 128->129 accumulation, got {outputs:?}");
    }

    #[test]
    fn module_probe_classifies_alps_pot_rs13_js13pro_and_synthesizes_custom() {
        assert_eq!(
            classify_module_signature(0.65, 0.5, 5.0, 14.0).0,
            crate::dsp::AnalogModuleKind::AlpsPotOri
        );
        assert_eq!(
            classify_module_signature(0.45, 3.1, 6.0, 14.0).0,
            crate::dsp::AnalogModuleKind::StandardHall
        );
        assert_eq!(
            classify_module_signature(0.12, 1.8, 14.0, 30.0).0,
            crate::dsp::AnalogModuleKind::GinfullRs13Tmr
        );
        assert_eq!(
            classify_module_signature(0.08, 0.4, 5.0, 18.0).0,
            crate::dsp::AnalogModuleKind::GulikitLinearTmr
        );
        assert_eq!(
            classify_module_signature(0.10, -2.0, 5.0, 18.0).0,
            crate::dsp::AnalogModuleKind::AknesHallPiV7
        );
        assert_eq!(
            classify_module_signature(0.10, -2.2, 8.8, 22.0).0,
            crate::dsp::AnalogModuleKind::KsilverJs13ProPlus
        );

        let custom = build_custom_from_probe(
            0.55,
            2.4,
            12.0,
            1.6,
            crate::dsp::AnalogModuleKind::AlpsPotOri,
        );
        assert_eq!(custom.kind, crate::dsp::AnalogModuleKind::Custom);
        assert!(custom.diagonal_balance >= -0.12 && custom.diagonal_balance <= 0.12);
        assert!(custom.idle_noise_lsb > 0.5);
        assert!(custom.spring_recoil_damping > 1.1);
        assert!(custom.drift_track_lsb >= 0.6);
    }

    #[test]
    fn module_probe_session_resets_idle_on_bump_and_advances_cleanly() {
        let cal = StickCalibration::default();
        let mut sess = ModuleProbeSession::start(StickSide::Right, cal);
        assert_eq!(sess.phase, ModuleProbePhase::IdleNoise);

        // Simulate accidental bump after initial clean samples -> resets counter
        for _ in 0..30 {
            sess.push_sample(128, 128, 0.002);
        }
        sess.push_sample(165, 128, 0.002);
        assert_eq!(sess.snapshot().idle_progress, 0.0);

        // Feed >= 400 clean idle frames across >= 800 ms with mild TMR noise (0.1 LSB)
        for i in 0..420 {
            let rx = if i % 20 == 0 { 129 } else { 128 };
            sess.push_sample(rx, 128, 0.0022);
        }
        assert_eq!(sess.phase, ModuleProbePhase::DiagonalSweep);

        // Cover >= 48 sectors around rim
        for i in 0..72 {
            let rad = ((i as f64 + 0.5) * 5.0).to_radians();
            let r = 0.96;
            let rx = (128.0 + r * 124.0 * rad.cos()).clamp(0.0, 255.0) as u8;
            let ry = (128.0 + r * 124.0 * rad.sin()).clamp(0.0, 255.0) as u8;
            sess.push_sample(rx, ry, 0.025);
        }
        assert_eq!(sess.phase, ModuleProbePhase::ReleaseSnapback);

        // 2 flick-and-release cycles cleanly reaching edge (>=0.65) and releasing back <= 0.15
        for _ in 0..2 {
            for &rx in &[235_u8, 220, 180, 145, 126, 128, 128, 128, 128, 128] {
                sess.push_sample(rx, 128, 0.004);
            }
        }
        assert_eq!(sess.phase, ModuleProbePhase::Done);
        let res = sess.finalize().expect("valid probe result");
        assert!(res.idle_rms_lsb >= 0.0 && res.confidence_pct >= 55);
    }

    #[test]
    fn module_probe_finalize_rejects_insufficient_samples() {
        let mut sess = ModuleProbeSession::start(StickSide::Right, StickCalibration::default());
        for _ in 0..5 {
            sess.push_sample(128, 128, 0.001);
        }
        assert!(
            sess.finalize().is_err(),
            "empty/incomplete probe session must not report 80% fake GuliKit confidence"
        );
    }

    #[test]
    fn switch_matrix_preserves_raw_bumper_telemetry_and_pure_raw_override() {
        let mut matrix = crate::bumpers::HardwareSwitchMatrix::default();
        let hw_sw = crate::bumpers::HardwareSwitchConfig::default();
        let mut l1_st = BumperState::default();
        let pure_raw_cfg = BumperConfig {
            stabilizer_enabled: false,
            ..Default::default()
        };

        // Press physical L1 (0x0100), then release on tick 2 with Pure Raw (stabilizer_enabled: false)
        let (b1, _) = matrix.process_buttons(0x0108, &hw_sw, !pure_raw_cfg.stabilizer_enabled, false, 1.0);
        let out1 = l1_st.process((b1 & 0x0100) != 0, &pure_raw_cfg, 1.0);
        assert!(out1.raw_pressed && out1.out_pressed);

        let (b2, _) = matrix.process_buttons(0x0008, &hw_sw, !pure_raw_cfg.stabilizer_enabled, false, 1.0);
        let mut out2 = l1_st.process((b2 & 0x0100) != 0, &pure_raw_cfg, 1.0);
        out2.raw_pressed = false;
        assert!(!out2.raw_pressed && !out2.out_pressed);

        // Verify step_switches_and_bumpers merges Anti-Drop (6ms) + OemSilicone (3ms) via max(6,3)=6ms and syncs L1 stats
        let mut s_matrix = crate::bumpers::HardwareSwitchMatrix::default();
        let mut s_l1 = BumperState::default();
        let mut s_r1 = BumperState::default();
        let anti_drop = BumperConfig {
            stabilizer_enabled: true,
            press_deadzone_ms: 0.0,
            anti_deadzone_ms: 12.0,
            release_hold_ms: 6.0,
            chatter_guard_ms: 0.0,
            ..Default::default()
        };
        for _ in 0..15 {
            let _ = step_switches_and_bumpers(0x0108, &hw_sw, &anti_drop, &pure_raw_cfg, 1.0, &mut s_matrix, &mut s_l1, &mut s_r1);
        }
        // 3ms dropout recovers cleanly and increments both BumperOutput and HardwareSwitchStats once
        for _ in 0..3 {
            let (btns, _, _, _) = step_switches_and_bumpers(0x0008, &hw_sw, &anti_drop, &pure_raw_cfg, 1.0, &mut s_matrix, &mut s_l1, &mut s_r1);
            assert_ne!(btns & 0x0100, 0);
        }
        let (btns_rec, stats_rec, l1_rec, _) = step_switches_and_bumpers(0x0108, &hw_sw, &anti_drop, &pure_raw_cfg, 1.0, &mut s_matrix, &mut s_l1, &mut s_r1);
        assert_ne!(btns_rec & 0x0100, 0);
        assert_eq!(l1_rec.dropouts_bridged, 1);
        assert_eq!(stats_rec.dropouts_bridged, 1);
        // Dropping for 6ms clears L1 without serial 9ms delay
        for _ in 0..5 {
            let _ = step_switches_and_bumpers(0x0008, &hw_sw, &anti_drop, &pure_raw_cfg, 1.0, &mut s_matrix, &mut s_l1, &mut s_r1);
        }
        let (btns_drop, _, l1_drop, _) = step_switches_and_bumpers(0x0008, &hw_sw, &anti_drop, &pure_raw_cfg, 1.0, &mut s_matrix, &mut s_l1, &mut s_r1);
        assert_eq!(btns_drop & 0x0100, 0);
        assert!(!l1_drop.out_pressed);

        // Verify HardwareSwitchStats type and TelemetryFrame fields exist and track conditioned buttons
        let state = RouterState::new(false, false);
        assert_eq!(state.latest_telemetry.hardware_switch_stats.conditioned_buttons, 0x0008);
        assert_eq!(state.latest_telemetry.left_trigger_phase_lead_ms, 0.0);
        assert_eq!(state.latest_telemetry.right_trigger_phase_lead_ms, 0.0);
    }

    #[test]
    fn ui_significant_change_tracks_conditioned_buttons_without_idle_wakeup() {
        let base = UiEmitSig {
            lx: 128,
            ly: 128,
            rx: 128,
            ry: 128,
            l2: 0,
            r2: 0,
            out_lx: 128,
            out_ly: 128,
            out_rx: 128,
            out_ry: 128,
            out_l2: 0,
            out_r2: 0,
            buttons: 0x0008,
            conditioned_buttons: 0x0008,
            switch_counters: (0, 0, 0, 0),
            bit_zone_sig: (160, 160, 0, 0),
            special: 0,
            lightbar: [0, 0, 0],
            connected: true,
            polling_hz: 1000,
            probe_state_sig: 0,
        };
        let idle_flicker = UiEmitSig {
            lx: 129,
            ry: 127,
            r2: 1,
            ..base
        };
        assert!(!ui_significant_change(Some(&base), &idle_flicker));

        let sw_changed = UiEmitSig {
            conditioned_buttons: 0x0018,
            ..base
        };
        assert!(ui_significant_change(Some(&base), &sw_changed));

        let counter_changed = UiEmitSig {
            switch_counters: (0, 0, 0, 1),
            ..base
        };
        assert!(ui_significant_change(Some(&base), &counter_changed));

        let bz_slew_changed = UiEmitSig {
            bit_zone_sig: (160, 130, 0, 50),
            ..base
        };
        assert!(ui_significant_change(Some(&base), &bz_slew_changed));
    }

    #[test]
    fn combat_signals_route_bumper_turbo_steadily_and_isolate_left_stick() {
        let mut matrix = crate::bumpers::HardwareSwitchMatrix::default();
        let hw_sw = crate::bumpers::HardwareSwitchConfig::default();
        let mut r1_st = BumperState::default();
        let mut l1_st = BumperState::default();
        let r1_turbo_cfg = BumperConfig {
            stabilizer_enabled: true,
            press_deadzone_ms: 0.0,
            anti_deadzone_ms: 0.0,
            release_hold_ms: 3.0,
            chatter_guard_ms: 0.0,
            turbo_enabled: true,
            turbo_rate_hz: 30.0,
            turbo_duty_pct: 50.0,
            continuous_trigger: false,
        };
        let l1_raw_cfg = BumperConfig {
            stabilizer_enabled: false,
            ..Default::default()
        };

        let mut right_cfg = StickConfig::default();
        right_cfg.deadzone.inner = 0.0;
        right_cfg.bit_zones.enabled = true;
        right_cfg.bit_zones.combat_enabled = true;
        right_cfg.bit_zones.combat_activation = crate::dsp::BitZoneActivationMode::AdsOrFiring;
        right_cfg.bit_zones.combat_sources = crate::dsp::BitZoneInputMask {
            ads_l1: false, // L1 used for Tactical
            ads_l2: true,
            fire_r1: true,
            fire_r2: true,
        };
        right_cfg.bit_zones.combat_blend_ms = 0.0;

        let mut left_cfg = StickConfig::default();
        left_cfg.point_adjustment = crate::dsp::PointAdjustmentConfig {
            enabled: true,
            x_offset: 0.0,
            y_offset: 0.05,
            mode: crate::dsp::PointAdjMode::WhileFiring,
        };

        let hw_mod = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: true };
        let mut right_filter = StickFilterState::default();
        let mut left_filter = StickFilterState::default();
        let l2_out = TriggerOutput::default();
        let r2_out = TriggerOutput::default();

        // Step L1 Tactical only -> stays on base layer cleanly
        let (_, _, l1_tac, r1_idle) = step_switches_and_bumpers(
            0x0108,
            &hw_sw,
            &l1_raw_cfg,
            &r1_turbo_cfg,
            2.0,
            &mut matrix,
            &mut l1_st,
            &mut r1_st,
        );
        let sig_tac = combat_signals_from_outputs(&l1_tac, &l2_out, &r1_idle, &r2_out);
        let right_tac = right_cfg.process_with_hardware_signals(
            180,
            128,
            Some(&mut right_filter),
            0.002,
            l1_tac.held_pressed,
            r1_idle.held_pressed,
            sig_tac,
            &hw_mod,
            &ll,
        );
        assert_eq!(right_tac.combat_zone_blend, 0.0);

        // Hold R1 under 30 Hz Turbo across 30 ticks (60 ms covering ON & OFF turbo half-cycles):
        // combat_zone_blend stays locked at 1.0, and Left Stick never triggers Point Adjustment
        let mut saw_turbo_off_pulse = false;
        for _ in 0..30 {
            let (_, _, l1_o, r1_o) = step_switches_and_bumpers(
                0x0208,
                &hw_sw,
                &l1_raw_cfg,
                &r1_turbo_cfg,
                2.0,
                &mut matrix,
                &mut l1_st,
                &mut r1_st,
            );
            if !r1_o.out_pressed {
                saw_turbo_off_pulse = true;
            }
            let sig = combat_signals_from_outputs(&l1_o, &l2_out, &r1_o, &r2_out);
            let r_out = right_cfg.process_with_hardware_signals(
                180,
                128,
                Some(&mut right_filter),
                0.002,
                l1_o.held_pressed,
                r1_o.held_pressed,
                sig,
                &hw_mod,
                &ll,
            );
            assert_eq!(r_out.combat_zone_blend, 1.0, "30Hz Turbo off-cycle must NOT flicker Bit Zones");

            let l_out = left_cfg.process_with_hardware_signals(
                128,
                128,
                Some(&mut left_filter),
                0.002,
                false,
                false,
                sig,
                &hw_mod,
                &ll,
            );
            assert!((l_out.out_norm_y).abs() < 1e-9, "Left Stick must stay isolated from WhileFiring PA");
        }
        assert!(saw_turbo_off_pulse, "expected 30 Hz Turbo to pulse low while held_pressed stays high");
    }

    #[test]
    fn gyro_stick_fusion_uses_single_pass_bit_zones_without_micro_snap() {
        let mut right_cfg = StickConfig::default();
        right_cfg.deadzone.inner = 0.0;
        right_cfg.bit_zones.enabled = true;
        right_cfg.bit_zones.base.radial_enabled = true;
        right_cfg.bit_zones.base.radial_count = 1;
        right_cfg.bit_zones.base.radial_zones[0] =
            crate::dsp::RadialBitZone { end_pct: 1.0, bits: Some(2) };

        let gyro_cfg = crate::gyro::GyroConfig {
            enabled: true,
            output_mode: crate::gyro::GyroOutputMode::StickFusion,
            stick_anti_deadzone: 0.0,
            stick_blend_mode: crate::gyro::GyroStickBlend::Additive,
            ..Default::default()
        };
        let hw_mod = AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr);
        let ll = LowLatencyConfig { enabled: true };
        let mut right_filter = StickFilterState::default();

        // 1) Resting Right Stick (128, 128) + subtle 2.5 deg/s Gyro (stick_dx=0.003) under 2-bit zone:
        // must NOT explode to 1.0 (+100%)
        let gyro_micro = crate::gyro::GyroOutput {
            active: true,
            route_mode: crate::gyro::GyroOutputMode::StickFusion,
            rate_x_dps: 0.0,
            rate_y_dps: 2.5,
            stick_dx: 0.003,
            stick_dy: 0.0,
            ..Default::default()
        };
        let mut r_out = right_cfg.process_with_hardware_signals(
            128,
            128,
            Some(&mut right_filter),
            0.001,
            true,
            false,
            CombatInputSignals::default(),
            &hw_mod,
            &ll,
        );
        apply_right_gyro_fusion_with_mode(&right_cfg, &gyro_cfg, &mut r_out, &gyro_micro, true, &mut right_filter);
        assert!(
            r_out.out_norm_x > 0.001 && r_out.out_norm_x < 0.05,
            "resting stick + fine gyro must stay gentle, got {}",
            r_out.out_norm_x
        );

        // 2) Deflected stick (14/12/10 rings) + Gyro runs a single Bit Zones pass cleanly
        right_cfg.bit_zones.base.radial_count = 3;
        right_cfg.bit_zones.base.radial_zones[0] = crate::dsp::RadialBitZone { end_pct: 0.50, bits: Some(14) };
        right_cfg.bit_zones.base.radial_zones[1] = crate::dsp::RadialBitZone { end_pct: 0.75, bits: Some(12) };
        right_cfg.bit_zones.base.radial_zones[2] = crate::dsp::RadialBitZone { end_pct: 1.00, bits: Some(10) };
        right_cfg.bit_zones.base.blend_width = 0.0;
        let mut rf2 = StickFilterState::default();
        let mut r_def = right_cfg.process_with_hardware_signals(
            166,
            128,
            Some(&mut rf2),
            0.001,
            true,
            false,
            CombatInputSignals::default(),
            &hw_mod,
            &ll,
        );
        apply_right_gyro_fusion_with_mode(&right_cfg, &gyro_cfg, &mut r_def, &gyro_micro, true, &mut rf2);
        assert!((r_def.active_bit_depth - 14.0).abs() < 0.05);
        assert!(r_def.out_norm_x > 0.29 && r_def.out_norm_x < 0.35);

        // 3) Idle stick + gyro during 8-bit -> 10-bit combat blend slew (eff_b in 8.0..9.0 gap) must not attenuate micro-gyro
        let mut blend_cfg = StickConfig::default();
        blend_cfg.deadzone.inner = 0.0;
        blend_cfg.bit_zones.enabled = true;
        blend_cfg.bit_zones.combat_enabled = true;
        blend_cfg.bit_zones.combat_blend_ms = 20.0;
        blend_cfg.bit_zones.base.radial_enabled = true;
        blend_cfg.bit_zones.base.radial_count = 1;
        blend_cfg.bit_zones.base.radial_zones[0] = crate::dsp::RadialBitZone { end_pct: 1.0, bits: Some(8) };
        blend_cfg.bit_zones.combat.radial_enabled = true;
        blend_cfg.bit_zones.combat.radial_count = 1;
        blend_cfg.bit_zones.combat.radial_zones[0] = crate::dsp::RadialBitZone { end_pct: 1.0, bits: Some(10) };
        let mut bf = StickFilterState::default();
        let mut b_out = blend_cfg.process_with_hardware_signals(
            128,
            128,
            Some(&mut bf),
            0.009, // weight = 0.45 -> eff_b = 8.9 (strictly in old 8.0..9.0 gap!)
            true,
            false,
            CombatInputSignals { l1: true, l2: false, r1: false, r2: false },
            &hw_mod,
            &ll,
        );
        apply_right_gyro_fusion_with_mode(&blend_cfg, &gyro_cfg, &mut b_out, &gyro_micro, true, &mut bf);
        assert!(
            b_out.out_norm_x >= 0.0029,
            "8-bit->10-bit blend gap attenuated resting micro-gyro to {}",
            b_out.out_norm_x
        );
    }
}
