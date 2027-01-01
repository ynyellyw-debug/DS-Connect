# Analog Module Hardware Layer & Virtual 16-Bit / 8K Low-Latency Pipeline Design

**Date:** 2027-01-01  
**Project:** DS Connect (`ds5-connect`)  
**Goal:** Introduce a non-destructive hardware sensor compensation layer for Sony DualSense boards equipped with different analog thumbstick modules (`GuliKit Linear TMR`, `OEM ALPS Potentiometer`, `K-Silver JS13Pro+`, `Aknes HallPi V7 TMR`, `Ginfull RS13 TMR`, `Standard Hall Effect`, and `Custom`) paired with a mathematically bounded **Virtual 16-Bit / 8K Feel** low-latency signal pipeline—without altering any user-tuned game profile sliders (`profiles.json`).

---

## 1. Intent & Motivation

Players share DS Connect profiles across DualSense (`CFI-ZCT1W` / `Edge`) controllers that share the same OEM PCB/MCU (`VID 0x054C / PID 0x0CE6 & 0x0DF2`) but house physically different analog modules:

- **Resistive Carbon Potentiometers** (OEM DualSense ALPS RKJXV) have linear angle-to-voltage slope when new, but suffer from carbon-wiper stiction near rest (`0–2%`), contact micro-jitter (`~0.5–0.9 LSB`), and gradual resting DC drift.
- **Angular TMR Modules** (`K-Silver JS13Pro+`, `Aknes HallPi V7 TMR`, `Ginfull RS13 TMR`) sense rotational magnet angle rather than planar linear displacement. Without trigonometric/harmonic compensation, center-to-mid slope and `45°` diagonal circularity differ from `Linear TMR` (`GuliKit TMR`), and lighter-spring modules (`Ginfull RS13`) exhibit stronger return snapback and recoil micro-overshoot.
- **Standard Planar Hall Effect Modules** (`Ginfull V5/V6`, `JH16`) exhibit a slight central magnetic flux flat-spot, outer cosine compression, higher IC quiescent noise, and thermal center drift.

Because raw sensor errors enter *before* deadzone, curve, RC filter, and Rotational Aim Assist evaluation, compensating them at the profile level forces players to bloat `deadzone.inner` or `anti_jitter`—destroying Rotational Aim Assist engagement and breaking shared profiles. Separating **physical module conditioning** into a dedicated upstream hardware layer normalizes every module into a crisp, zero-backlash, linear sensor before profile DSP executes, while preserving `100%` backward-compatible bit behavior for existing `GuliKit Linear TMR` setups.

---

## 2. Approaches Considered & Chosen Design

1. **Approach 1 — Global Hardware Sensor Layer Upstream of Profiles *(Selected)***:
   - Store left/right analog module definitions and low-latency pipeline settings once globally in `ProfileStore.hardware_modules` (`#[serde(default)]`).
   - Run sensor linearization, noise pre-gating, breakaway compensation, runtime spring-snapback scaling, phase-advance lead, and sub-LSB error-diffusion *around* existing `StickConfig` logic via `process_with_hardware(...)` so user profile sliders stay completely untouched.
   - **Why selected:** Preserves existing `GuliKit TMR` tuning (`Identity` pass for `GuliKitLinearTmr`), guarantees Rotational Aim Assist stays sharp on any module, and lets players swap controllers or profiles freely without recalibrating game profiles.
2. **Approach 2 — Global Hardware Layer + One-Click "Load Starter Profile" Button**:
   - Rejected for scope minimalism (`YAGNI`): the upstream normalization already eliminates hardware mismatches cleanly, and users already have `Quick Setup` profiles (`Casual Friendly`, `FPS Aim Assist+`, `Steady Beam Treshold *`) in the profile dock.
3. **Approach 3 — Overwrite Profile Sliders on Module Change**:
   - Rejected: destroys user-tuned `RCF` / `Curve` / `Point Adjustment` profiles and cannot fix trigonometric angular/cosine distortion or mechanical wiper stiction upstream of deadzone.

---

## 3. Goals, Non-Goals & Anti-Goals

### Goals
- Support left and right analog modules independently (`Right Stick` and `Left Stick` frequently use different replacements).
- Include complete, physically grounded compensation profiles for:
  1. `gulikit_linear_tmr` — GuliKit Linear TMR (stock tension, identity baseline)
  2. `alps_pot_ori` — Original DualSense ALPS RKJXV Potentiometer (stock tension)
  3. `ksilver_js13pro_plus` — K-Silver JS13Pro+ Angular TMR (balanced/stock tension)
  4. `aknes_hallpi_v7` — Aknes HallPi V7 Angular TMR (stock tension)
  5. `ginfull_rs13_tmr` — Ginfull RS13 / DS13 Max Angular TMR (lighter spring tension)
  6. `standard_hall` — Standard Planar Hall Effect (`Ginfull V5/V6`, `JH16`)
  7. `custom` — User-tunable hardware coefficients
- Provide **Virtual 16-Bit / 8K Feel (`LowLatencyConfig`)** that reduces perceived input-to-game latency on `8-bit`/`12-bit @ 1000 Hz` (and `250 Hz` BT) closer to `16-bit 8KHz` without spinning idle CPU or introducing artificial overshoot.
- Include an optional **3-Step Module Auto-Detector (`ModuleProbeSession`)** in the UI for users unsure which module is soldered onto a controller.
- Keep `GuliKitLinearTmr` (`low_latency_boost` toggleable independently) bit-compatible and keep all existing `75` unit tests in `dsp::tests` intact.

### Non-Goals & Anti-Goals
- **No synthetic controller packet spoofing when idle:** Sub-LSB accumulation and phase-lead compensation MUST output strict `128` (`0.0`) inside resting center/deadzone so rotational drift never triggers when untouched.
- **No `8000 Hz` busy-spin loop:** Never wake an idle thread at `8000 Hz` when no HID input arrives (must preserve ~`0.1%` idle CPU and low RAM).
- **No breaking change to `Zero Center` / `360° Rim Calibration`:** `CalibrationSession` and `recent_raw_samples` MUST keep reading unconditioned hardware `(u8, u8)` before any sensor transform.
- **No automatic rewriting of `profiles.json` sliders:** Selecting a module only updates `hardware_modules` in `ProfileStore`, never mutating `profiles[i].left_stick` / `right_stick`.

---

## 4. Constraints & Architecture Seams

- **Physical Wire Constraints:** Standard USB DualSense HID (`0x01`) transmits `8-bit` stick axes (`0..255`, center `128`) at `~250 Hz` native (`1000–8000 Hz` when `hidusbf` overclocked), and `ViGEmBus` (`DS4Report`) expects `u8` (`0..255`). Therefore, "16-bit 8K equivalence" MUST be realized in `64-bit` floating DSP precision (`>= 16-bit` internal continuity) + bounded temporal error-diffusion on the `u8` wire + zero-order-hold phase-advance compensation + `125 us` (`8000 Hz`) ViGEm submit pacing when changes occur.
- **Timing Baseline:** All filters, drift estimators, and phase-advance differentiators run inline per genuine DualSense MCU frame (`!is_duplicate_mcu_sample` in `router.rs`) using `firmware_dt_secs` (`3 MHz` crystal timestamp), avoiding frame bursts from double-stepping `IIR` state under `4000–8000 Hz` USB overclocking.
- **Security Constraints:** `AnalogModuleConfig` / `DualStickModuleConfig` MUST implement `.sanitize_finite()` (`dsp::finite_or`) and strict clamp ranges matching existing IPC hardening in `lib.rs` and atomic save in `profiles.rs`.

---

## 5. Mathematical Model & Signal Pipeline

### 5.1 Pipeline Ordering (`process_with_hardware`)

Inside `router.rs`, each genuine MCU packet passes through `StickConfig::process_with_hardware(...)` (existing `StickConfig::process_with_context(...)` remains untouched and simply forwards to `process_with_hardware` with neutral `GulikitLinearTmr` / `low_latency: false` defaults so existing callers and tests stay unchanged):

```text
Raw HID (u8) ──► [ CalibrationSession / recent_raw_samples ]  (Unmodified physical ADC truth)
     │
     ▼
1. Bounded Idle Drift Trim (±drift_track_lsb, frozen unless untouched >= 2.5s)
     │
     ▼
2. normalize_axis(raw, effective_center, min, max) + 4-Way Scale & 72-Sector Rim Calibration
     │
     ▼
3. Sensor Hardware Conditioning (per active AnalogModuleConfig)
   ├── (3a) Slew/Displacement-Gated Micro Noise Guard (active ONLY inside idle_noise_lsb band)
   ├── (3b) Monotonic Radial Linearization: Φ(r; k) = r + k·r·(1 − r²)   (k ∈ [-0.30, 0.30])
   ├── (3c) 4-Harmonic Diagonal Circularity Trim: 1 + d·blend(r)·(4c²s²)·w_rim  (auto-disabled if 72-sector rim active)
   └── (3d) C¹ Micro-Stiction Breakaway Taper (potentiometer wiper / Hall deadband release)
     │
     ▼
4. Existing Conditioning Chain with Module Runtime Scaling (non-destructive)
   ├── Snapback Filter (sensitivity/cutoff scaled by spring_recoil_damping ∈ [0.70, 1.50])
   ├── Velocity RC Filter (simple / 4-pt curve + lp_pos / lp_lead)
   └── One-Euro Anti-Jitter (effective_strength = cfg.anti_jitter.max(module_idle_floor))
     │
     ▼
5. Virtual 16-Bit / 8K Feel Phase-Advance Compensator (ONLY if low_latency.enabled)
   └── Cancels half-sample ZOH lag ((T_s - 0.125ms)/2) + module intrinsic lag (τ_hw)
     │
     ▼
6. Existing Profile Response Chain (Angle Offset/Snap -> Deadzone -> Curve -> X/Y Scale -> AA Micro-Calm -> Point Adj)
     │
     ▼
7. Output Quantizer & Encoder
   ├── low_latency.enabled == true: preserve f64 (16-bit+ continuity), skip coarse 8-bit pre-snapping,
   │   and always engage bounded error-diffusion (`denormalize_u8_sub_lsb`) on moving deflections >= 0.002
   └── low_latency.enabled == false: preserve existing quantize_norm + aa_boost-gated sub-LSB behavior
```

---

### 5.2 Exact Equations & Stability Guarantees

Let $(n_x, n_y)$ be the normalized, 4-way/rim-calibrated stick vector with radial magnitude $r = \hypot(n_x, n_y)$, clamped radius $r_u = \min(r, 1.0)$, and unit direction $(c, s) = (n_x / r, n_y / r)$ for $r > 10^{-12}$. Keep per-axis bounds `[-1.0, 1.0]` instead of radially clamping `r <= 1.0` in Steps 3 and 5 so `DeadzoneMode::Axial` + `ShapingMode::RawSquare` diagonal corners (`(1.0, 1.0)`, $r = \sqrt{2}$) preserve full `(255, 255)` corner reach.

#### A. Bounded Resting Drift Tracker (`drift_track_lsb`)
For resistive potentiometers (`alps_pot_ori`) and older Hall ICs (`standard_hall`), carbon wear or temperature shifts resting voltage by $0.4\text{--}1.5\text{ LSB}$ without user touch.
- State tracked in `StickHardwareFilterState`: `drift_offset_x_lsb: f64`, `drift_offset_y_lsb: f64`, `still_timer_ms: f64`.
- Define excursion bounds (no finite-difference derivative used here so `±1 LSB` quantization chatter never falsifies stillness):
  - Radial excursion from calibrated center: $e_{\text{lsb}} = \hypot(raw_x - c_{\text{eff},x},\; raw_y - c_{\text{eff},y})$.
  - Resting window threshold: $W_{\text{drift}} = \text{clamp}(\text{idle\_noise\_lsb} \cdot 2.2 + 0.8,\; 1.2,\; 3.0)\text{ LSB}$.
- Update condition: `!ads_active && !fire_active && e_lsb <= W_drift`.
  - Accumulate `still_timer_ms += dt * 1000.0`.
  - When `still_timer_ms >= 2500.0` (player has genuinely let go for `2.5s`):
    $$\alpha_{\text{drift}} = \frac{\Delta t}{\Delta t + 8.0}, \qquad d_{x} \leftarrow \text{clamp}\!\left(d_x + \alpha_{\text{drift}}\cdot((raw_x - c_{\text{eff},x}) - d_x),\; -L_{\max},\; +L_{\max}\right)$$
    where $L_{\max} = \text{drift\_track\_lsb.clamp}(0.0, 2.5)$ (and identically for $d_y$).
  - When `!ads_active && !fire_active && e_lsb <= W_drift` fails (user touches stick), reset `still_timer_ms = 0.0` while holding the latest bounded `drift_offset`.
- When `drift_track_lsb <= 1e-4` (default for all TMR modules): `drift_offset = (0.0, 0.0)` and `normalize_axis` sees exact unchanged `effective_center`.
- Calling `calibrate_center` / resetting filters zeroes `drift_offset` and `still_timer_ms`.

#### B. Anchor-Windowed Slew-Gated Micro Noise Guard (`idle_noise_lsb`)
Finite differences on quantized `8-bit` samples at `1000 Hz` turn a `1-LSB` wiper spike into `~1000 LSB/s`, so the noise guard MUST use displacement anchoring (matching `RcAxisState` in `dsp.rs`), NOT raw single-frame speed:
- State per axis in `StickHardwareFilterState`: `noise_anchor: f64`, `noise_anchor_age: f64`, `noise_vel_ema: f64` (`x` and `y`).
- Define normalized noise floor $\sigma = (\text{idle\_noise\_lsb.clamp}(0.0, 2.0)) / 128.0$. When $\sigma \le 10^{-5}$, bypass identically (`0.0 ms` delay).
- Per step:
  - Track displacement from anchor $d = |x - a_{\text{noise}}|$ and increment $t_a \leftarrow t_a + \Delta t$.
  - Whenever $d > 1.8\sigma$ (deflection escaped noise box): compute displacement velocity $v_{\text{win}} = \frac{d}{\max(t_a, 0.004)} \cdot 128.0$ (LSB/s), blend into `noise_vel_ema` (`alpha = dt / (dt + 0.012)`), and snap $a_{\text{noise}} \leftarrow x$, $t_a \leftarrow 0$.
  - While $d \le 1.8\sigma$: let `noise_vel_ema` decay exponentially ($v \leftarrow v \cdot e^{-\Delta t / 0.016}$) and gently track micro DC offset ($a_{\text{noise}} \leftarrow a_{\text{noise}} + \frac{\Delta t}{\Delta t + 0.024}(x - a_{\text{noise}})$) only when `noise_vel_ema < 3.0 LSB/s`.
  - Compute smooth gate factor $g_{\text{pass}} = \max\!\left(\text{smoothstep}(1.5\sigma,\; 2.8\sigma,\; d),\; \text{smoothstep}(3.0,\; 6.0,\; v_{\text{vel\_ema}})\right) \in [0, 1]$ and emit `a_noise + g_pass * (x - a_noise)`.
  - Above `2.8*sigma` displacement or `6.0 LSB/s` sustained tracking speed, `g_pass == 1.0` (`0.0 ms` phase delay).

#### C. Monotonic Radial Linearization $\Phi(r_u; k)$
For $k = \text{linearity\_bias.clamp}(-0.30, 0.30)$, evaluate scalar gain using clamped radius $r_u = \min(r, 1.0)$:
$$\Phi(r_u; k) = \text{clamp}\!\left(r_u + k \cdot r_u \cdot (1 - r_u^2),\; 0.0,\; 1.0\right), \qquad \text{scale}_{\Phi} = \begin{cases} \Phi(r_u; k) / r_u & r_u > 10^{-12} \\ 1.0 & \text{otherwise} \end{cases}$$
- Boundary invariant: $\Phi(0; k) = 0$ and $\Phi(1; k) = 1$, so `Axial` + `RawSquare` corners ($r \ge 1 \implies r_u = 1 \implies \text{scale}_{\Phi} = 1.0$) retain exact `1.0` axis saturation.
- Derivative proof of strict monotonicity:
  $$\Phi'(r_u; k) = 1 + k(1 - 3r_u^2) \ge 1 - 2|k| \ge 0.40 > 0 \quad \forall r_u \in [0, 1],\; k \in [-0.30, 0.30]$$
- Zero inflection points, zero slope inversions, $C^\infty$ smooth.

#### D. 4-Harmonic Diagonal Circularity Trim $\Psi(c, s, r, r_u; d)$
Corrects sensor-chip diagonal/octagonal geometric warp ($\cos 4\phi$ component) without calling `atan2`:
- Let $w_{\text{rim}} = 0.0$ if `calibration.rim_cal_enabled && calibration.rim_gains.len() == 72`, else $1.0$.
- Let inner micro-aim taper $b(r_u) = t^2(3 - 2t)$ where $t = \text{clamp}\!\left(\frac{r_u - 0.35}{0.43}, 0, 1\right)$ (identically `0` inside $r \le 0.35$, matching existing Linear TMR micro-orthogonality invariant).
- Let square-corner saturation release $w_{\text{sq}} = 1.0 - \text{smoothstep}(1.08, 1.25, r)$ so physical circular bezels ($r \le 1.08$) receive full circularity trimming while synthetic/square-gate corners (`Axial` + `RawSquare` at `(1.0, 1.0)`, $r = \sqrt{2} \approx 1.414$) release cleanly to `1.0`.
- Harmonic gain factor:
  $$g_{\text{diag}} = 1.0 + \text{clamp}(d, -0.12, 0.12) \cdot b(r_u) \cdot (4 c^2 s^2) \cdot w_{\text{rim}} \cdot w_{\text{sq}}$$
- Notice $4c^2 s^2 = \sin^2(2\phi) \in [0, 1]$ vanishes identically on horizontal/vertical axes (`c = 0` or `s = 0`), guaranteeing straight cardinal vertical/horizontal aim is never skewed diagonally.

#### E. $C^1$ Micro-Stiction Breakaway Taper (`micro_stiction_comp`)
For resistive carbon wipers or planar Hall center flat-spots ($s_{\mu} = \text{micro\_stiction\_comp.clamp}(0.0, 0.25)$):
- Noise engagement floor $\tau_n = \max(0.004,\; \text{idle\_noise\_lsb} / 128.0)$ so resting wiper jitter never enters the breakaway lift.
- For $r \in (\tau_n, 0.16)$, let $t_1 = \text{clamp}\!\left(\frac{r - \tau_n}{0.025}, 0, 1\right)$, smooth ramp $m_1 = t_1^2(3 - 2t_1)$, and outer fade $u = \text{clamp}\!\left(\frac{r - \tau_n}{0.16 - \tau_n}, 0, 1\right)$:
  $$g_{\text{stic}} = 1.0 + s_{\mu} \cdot m_1 \cdot (1.0 - u)^2$$
- Apply combined scalar transform per-axis cleanly: $(n_x', n_y') = \big(\text{clamp}(n_x \cdot \text{scale}_{\Phi} \cdot g_{\text{diag}} \cdot g_{\text{stic}}, -1, 1),\; \text{clamp}(n_y \cdot \text{scale}_{\Phi} \cdot g_{\text{diag}} \cdot g_{\text{stic}}, -1, 1)\big)$.
- Bounded, $C^1$-smooth at $r = \tau_n$, zero residual effect at $r \ge 0.16$, strictly monotonic for all $s_{\mu} \in [0, 0.25]$, and preserves `RawSquare` outer corners (`scale = 1.0`).

#### F. Non-Destructive Spring & Noise Scaling of Existing Filters
Compute ephemeral runtime copies of `SnapbackFilterConfig` and `anti_jitter`:
- `damp = spring_recoil_damping.clamp(0.70, 1.50)`:
  - If `snapback_filter.enabled`:
    - `Simple`: `eff_strength = clamp(round(strength * damp), 0, 100)`
    - `Advanced`: `eff_sens = clamp(round(sensitivity * damp), 1, 100)` and `eff_rc = clamp(round(rc_filter * (0.5 + 0.5 * damp)), 0, 100)`
- `idle_stabilizer_floor = (idle_noise_lsb * 0.14).clamp(0.0, 0.22)` -> `eff_anti_jitter = cfg.anti_jitter.max(idle_stabilizer_floor)` (equals `cfg.anti_jitter` cleanly for all TMR modules with `idle_noise_lsb <= 0.15` when `anti_jitter` is tuned, and for `GuliKitLinearTmr` where `idle_noise_lsb == 0.0`, `eff_anti_jitter == cfg.anti_jitter` identically).

#### G. Virtual 16-Bit / 8K Feel Pipeline (`LowLatencyConfig`)
When `low_latency.enabled == true` (controlled globally by `hardware_modules.low_latency_8k_16bit`):
1. **Quantized-Safe Zero-Order-Hold & Sensor Phase-Advance Compensator (Right after RC Filter, before Curve/Deadzone):**
   - Measure actual sample period $\Delta t$ (via DualSense 3 MHz crystal `firmware_dt_secs`, smoothed over `16 ms` EMA `dt_ema`).
   - Compute ZOH lag relative to an `8000 Hz` (`125 us`) polling baseline plus hardware sensor lag:
     $$\Delta t_{\text{comp}} = \text{clamp}\!\left(\frac{\max(0.0,\; dt_{\text{ema}} - 0.000125)}{2.0} + \frac{\text{phase\_lag\_comp\_ms}}{1000.0},\; 0.0,\; 0.0025\right)$$
     - At `1000 Hz` (`1.0 ms`) with TMR (`0.0 ms` hw lag): $\Delta t_{\text{comp}} = 0.4375\text{ ms}$.
     - At `4000 Hz` (`0.25 ms`) with TMR: $\Delta t_{\text{comp}} = 0.0625\text{ ms}$.
     - At `8000 Hz` (`0.125 ms`) with TMR: $\Delta t_{\text{comp}} = 0.0\text{ ms}$ (automatic zero double-lead).
     - At `1000 Hz` with OEM ALPS Pot (`0.55 ms` lag): $\Delta t_{\text{comp}} = 0.9875\text{ ms}$.
   - **Plateau-Safe `8-bit` Velocity Estimator (`PhaseAxisState` per axis):** track `(anchor, anchor_age, prev_x, vel_ema, dir_steps, opp_streak)` so `1000–8000 Hz` quantization plateaus (`x == prev_x` across `1–8` frames) do NOT wipe velocity to `0`:
     - On change `step = x - prev_x != 0`:
       - If `step * vel_ema < -1e-6` (genuine reversal): increment `opp_streak`; reset `vel_ema = 0.0`, `dir_steps = 0`, `anchor = x`, `anchor_age = 0.0` once `step.abs() >= 0.0085 || opp_streak >= 2`.
       - Else (same direction): reset `opp_streak = 0`, increment `dir_steps`, and when `disp = |x - anchor| >= 0.0075`, update `vel_ema` toward `disp / max(anchor_age, dt)` (`tau = 0.005 s`) and re-anchor (`anchor = x; anchor_age = 0.0`).
     - On plateau (`step == 0`, e.g. frames between `8-bit` steps during slow continuous tracking): hold and gently decay `vel_ema *= (-dt / 0.009).exp()` and increment `anchor_age += dt`—if untouched > `24 ms`, decay clears `dir_steps = 0` cleanly.
   - **Engagement Gate:** apply `lead = clamp(vel_ema * dt_comp, -0.025, 0.025)` ONLY when `dir_steps >= 2` AND `|x| >= max(0.012, 2.2 * sigma)` AND `vel_ema >= max(0.25, idle_noise_lsb * 1.4)` (zero reaction to single idle 1-LSB rest ticks or zero-center noise). Output per axis clamped cleanly to `[-1.0, 1.0]` without truncating `RawSquare` corner saturation.
2. **Virtual 16-Bit Continuous Quantization & Sub-LSB Error-Diffusion (Unified Across `dsp.rs` & `apply_right_gyro_fusion`):**
   - When `low_latency.enabled == true`, bypass ALL `< 16`-bit coarse pre-snapping (`quantization_bits = Some(8..=12)` is ignored for intermediate output quantization so Curve, Anti-Deadzone, `X/Y Scale`, and `StickFusion` stay in continuous `64-bit` float precision even on profiles saved at `8/9/12-bit`, AND in `App.vue` the `Resolution / Bit` control displays an active `"Virtual 16-Bit (Low-Latency ON)"` indicator so users know why coarse stepping is overridden; turning `Virtual 16-Bit / 8K` OFF immediately restores raw `8..12`-bit stepping including `9-bit` profiles).
   - In `StickConfig::process_with_hardware`: enable `denormalize_u8_sub_lsb` whenever `r_final > 1e-6 && out_axis.abs() >= 0.0020 && (vel_axis >= 0.015 || phase_vel >= 0.15)`.
   - In `apply_right_gyro_fusion(..., low_latency: bool, filter: &mut StickFilterState)`: bypass `< 16`-bit quantization when `low_latency == true`, and engage `denormalize_u8_sub_lsb(f_axis, &mut filter.sub_lsb_rem_axis)` whenever `(right_out.out_norm_axis.abs() >= 0.0020 && right_out.stick_velocity >= 0.25) || (gyro_out.stick_daxis.abs() >= 0.0020 && gyro_out.rate_x_dps.hypot(gyro_out.rate_y_dps) >= 0.8)` (keeping idle hand tremor `< 0.8°/s` locked without dithering around `stick_anti_deadzone`, and keeping `StickOutput` `Copy`-light). Both emit strict `u8 = 128` (`rem = 0.0`) inside resting neutral/deadzone. Over rapid host polling, this renders sub-step tracking continuity without `0.78%` (`1/128`) staircase threshold lag.
3. **ViGEm `8000 Hz` Submit Ceiling (`router.rs`):**
   - Pass `min_analog_gap = if hardware_modules.low_latency_8k_16bit { Duration::from_micros(125) } else { Duration::from_micros(350) }` into `should_submit_vigem_report_with_gap(...)`.
   - Maintain immediate `0 us` flush on all button/trigger state transitions and skip identical reports (`p == next => false`) so CPU usage stays near zero when stationary.

---

### 5.3 Hardware Module Reference Database Table

| `AnalogModuleKind` | Display Name | Architecture & Spring | `linearity_bias` | `diagonal_balance` | `micro_stiction_comp` | `idle_noise_lsb` | `spring_recoil_damping` | `phase_lag_comp_ms` | `drift_track_lsb` |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `gulikit_linear_tmr` | **GuliKit Linear TMR** | Linear TMR · Stock (~70gf) | `0.000` | `0.000` | `0.000` | `0.00` | `1.00` | `0.00` | `0.00` |
| `alps_pot_ori` | **DS5 OEM ALPS Pot** | Carbon Pot · Stock | `+0.025` | `0.000` | `0.110` | `0.65` | `1.10` | `0.55` | `1.25` |
| `ksilver_js13pro_plus` | **K-Silver JS13Pro+** | Angular TMR · Balanced/Stock | `+0.065` | `-0.020` | `0.000` | `0.12` | `0.96` | `0.00` | `0.00` |
| `aknes_hallpi_v7` | **Aknes HallPi V7** | Angular TMR · Stock | `+0.055` | `-0.015` | `0.000` | `0.12` | `1.02` | `0.00` | `0.00` |
| `ginfull_rs13_tmr` | **Ginfull RS13 TMR** | Angular TMR · Light Spring | `-0.045` | `-0.025` | `0.000` | `0.15` | `1.24` | `0.00` | `0.00` |
| `standard_hall` | **Standard Hall Effect** | Planar Hall (V5/V6/JH16) | `+0.115` | `-0.035` | `0.075` | `0.42` | `1.08` | `0.70` | `1.00` |

> **Backward Compatibility Invariant:** With `gulikit_linear_tmr` selected and `low_latency_8k_16bit == false`, EVERY stage above reduces algebraically to `1:1` identity relative to the pre-existing `StickConfig::process_with_context` codepath.

---

### 5.4 Auto-Detect Sensor Probe (`ModuleProbeSession` — Optional)

Users unsure which analog module is inside a DualSense can launch a deterministic **3-step probe** on the chosen stick (`left` or `right`), modeled directly on `CalibrationSession` and consuming unconditioned raw HID `(u8, u8)` samples normalized against the stick's current `StickCalibration` (or provisional observed bounds if uncalibrated):

1. **`IdleNoise` (`target = 400 samples` across >= `800 ms` untouched, OR manual Skip via `advance_module_probe`):**
   - Requires excursion from running center mean `<= 4.0 LSB`; if bumped during idle collection, resets the idle buffer cleanly instead of corrupting the floor.
   - Measures sample-to-sample RMS jitter `idle_rms_lsb` ($\sqrt{\frac{1}{N-1}\sum \frac{(\Delta x_i)^2 + (\Delta y_i)^2}{2}}$) and resting span `drift_span_lsb`.
2. **`DiagonalSweep` (requires >= `48 / 72` sectors covered at `r >= 0.65`, OR manual Skip via `advance_module_probe`):**
   - User sweeps stick slowly in a full outer circle. Records sector peak radii in `72` `5°`-buckets, separating cardinal sectors ($0^\circ, 90^\circ, 180^\circ, 270^\circ \pm 10^\circ$) from diagonal sectors ($45^\circ, 135^\circ, 225^\circ, 315^\circ \pm 10^\circ$) to compute `diag_err_pct = (mean_diag_r - mean_cardinal_r) / mean_cardinal_r * 100.0`.
3. **`ReleaseSnapback` (captures `2` flick-and-release episodes reaching `r >= 0.65` and releasing to `<= 0.15` within `80 ms`, OR manual Skip/Finish):**
   - Measures peak cross-zero opposite rebound `rebound_pct = max_opp_r * 100.0` within `35 ms` after zero crossing, and peak return speed `return_vel_max` (`norm/s`).

#### Heuristic Classifier & Custom Synthesis Rules
- **Known-module classification** (returning `recommended_kind`, `confidence_pct` `55..95`, and short explanatory reason—always noting in UI that TMR subtypes have close tolerances so close matches can be compared):
  - If `idle_rms_lsb >= 0.30`: if `diag_err_pct.abs() >= 2.2` -> `StandardHall`, else -> `AlpsPotOri`.
  - Else (`idle_rms_lsb < 0.30`, TMR family):
    - If `rebound_pct >= 10.5` or `return_vel_max >= 28.0` -> `GinfullRs13Tmr`.
    - Else if `diag_err_pct.abs() < 1.2` -> `GulikitLinearTmr`.
    - Else if `rebound_pct < 7.5` -> `AknesHallPiV7`, else -> `KsilverJs13ProPlus`.
- **Measured `Custom` Synthesis (`build_custom_from_probe`):**
  - `diagonal_balance = (-(diag_err_pct / 100.0) * 0.85).clamp(-0.12, 0.12)`
  - `idle_noise_lsb = if idle_rms_lsb < 0.08 { 0.0 } else { (idle_rms_lsb * 1.35).clamp(0.0, 2.0) }`
  - `spring_recoil_damping = (0.95 + rebound_pct / 40.0).clamp(0.70, 1.50)`
  - `micro_stiction_comp = if idle_rms_lsb >= 0.30 { ((idle_rms_lsb - 0.25) * 0.22).clamp(0.04, 0.18) } else { 0.0 }`
  - `drift_track_lsb = if idle_rms_lsb >= 0.30 { (drift_span_lsb * 0.5).clamp(0.60, 1.50) } else { 0.0 }`
  - `linearity_bias` & `phase_lag_comp_ms`: seeded from the classified architectural preset baseline (since outer circle sweeps cannot directly observe internal mid-tilt $\Phi(r)$ slope).
- **Read-Only Finalization Contract:** `finish_module_probe` clears the active probe session and returns `Result<ModuleProbeResult, String>` (holding `recommended_kind`, `confidence_pct`, measured metrics `(idle_rms_lsb, diag_err_pct, rebound_pct, drift_span_lsb)`, and synthesized `custom_config`) without touching `ProfileStore` until the user clicks **Apply Recommended Module** or **Apply Measured Custom** (which calls `update_hardware_modules`).

---

## 6. Persistence, IPC & UI Integration

### Backend (`src-tauri/src/`)
1. **`dsp.rs`**:
   - Define `AnalogModuleKind`, `AnalogModuleConfig` (with `from_preset(kind)` + `.sanitize_finite()`), `LowLatencyConfig`, `DualStickModuleConfig`, and `ModulePresetInfo` (`builtin_module_presets()`).
   - Add `StickHardwareFilterState` (inside `StickFilterState`, reset cleanly by `StickFilterState::reset()`) with fields: `drift_offset_x_lsb`, `drift_offset_y_lsb`, `still_timer_ms`, per-axis noise guard state (`noise_anchor_x/y`, `noise_anchor_age_x/y`, `noise_vel_x/y`), `dt_ema`, and per-axis plateau-safe phase-advance state (`phase_x/y`: `anchor`, `anchor_age`, `prev_x`, `vel_ema`, `dir_steps`, `opp_streak`).
   - Add `StickConfig::process_with_hardware(..., hw_mod: &AnalogModuleConfig, low_latency: &LowLatencyConfig, ...)` and have `process_with_context(...)` delegate to it with neutral defaults (`GulikitLinearTmr`, `low_latency: false`) so all existing `dsp::tests` remain bit-identical.
2. **`profiles.rs` & `lib.rs`**:
   - Add `#[serde(default)] pub hardware_modules: DualStickModuleConfig` to `ProfileStore` and `StoreSnapshot`.
   - Default `DualStickModuleConfig`: `left: GulikitLinearTmr`, `right: GulikitLinearTmr`, `low_latency_8k_16bit: true` (immediately delivers Virtual 16-Bit / 8K continuity + phase-advance on user's setup while keeping linear curve/RC intact and offering a 1-click UI toggle). Call `.sanitize_finite()` inside `ProfileStore::normalize()`.
   - Add Tauri commands in `lib.rs`:
     - `list_analog_modules() -> Vec<ModulePresetInfo>`
     - `update_hardware_modules(state, config: DualStickModuleConfig) -> Result<StoreSnapshot, String>` (sanitizes finite floats, updates state, saves atomically via `profiles::save_to_path`, bumps revision + sets `force_ui_emit`)
     - `start_module_probe(state, side: StickSide) -> ModuleProbeSnapshot`
     - `advance_module_probe(state) -> ModuleProbeSnapshot`
     - `cancel_module_probe(state)`
     - `finish_module_probe(state) -> Result<ModuleProbeResult, String>`
3. **`router.rs`**:
   - Pass cached `&cached_hardware_modules` into `left_cfg.process_with_hardware(...)` and `right_cfg.process_with_hardware(...)`, apply unified `low_latency` handling inside `apply_right_gyro_fusion` (passing `low_latency_8k_16bit` and `&mut right_filter` so `StickFusion` shares continuous `64-bit` precision and noise-gated `denormalize_u8_sub_lsb` without adding non-`Copy` state to `StickOutput`), pass `low_latency_8k_16bit` (`125 us` vs `350 us`) into `should_submit_vigem_report_with_gap`, and populate `module_probe` + hardware drift/latency telemetry into `TelemetryFrame` (updating `ui_significant_change` and `isSameVisualTelemetry` cleanly).

### Backend Note: `CalibrationSession` & `ui_significant_change`
- Ensure `calibrate_center` (`lib.rs`) also sets `reset_filter_req = true` so `drift_offset` zeroes cleanly after manual Zero Center.
- In `TelemetryFrame` (`router.rs`), include optional lightweight hardware telemetry (`hw_drift_x_lsb`, `hw_drift_y_lsb`, `effective_phase_lead_ms`, `virtual_16bit_active`) and `module_probe: ModuleProbeSnapshot` without bloating `StickOutput` (`Copy`).

### Frontend (`src/`)
- Add `02 · Analog Modules` (`activeTab = "modules"`) inside the collapsible **`Hardware`** sidebar rail in `App.vue` (right alongside `USB Polling` and `Lightbar LED`), plus a clickable quick badge pill (`Module: ... · Virtual 16-Bit 8K`) in the Sticks calibration header that jumps straight to `Analog Modules`.
- Create `src/components/AnalogModulePanel.vue` matching existing `.strip` + `.oled-stage` studio styling (`ValStepper` 1-step precision, active `.just-applied` button flash, toast feedback):
  - **Left `.strip`:** Master `Virtual 16-Bit / 8K Low-Latency Pipeline` toggle + Left/Right Stick selector (`Mirror R -> L` shortcut) + 6 Named Module Cards + fine-tunable parameter steppers + `Reset to Module Preset`.
  - **Right `.oled-stage`:** Dual diagnostic views: (1) **Sensor Linearity & 4-Harmonic Transfer SVG** comparing Uncompensated Sensor Curve vs Normalized Linear Output; (2) **Live Latency & Resolution Strip** (`ADC Raw 8-Bit` vs `DSP 16-Bit (0..65535)` + `Active ZOH/Sensor Lead ms` + `ViGEm Pacing Floor`) + **3-Step Sensor Auto-Detector** card.

---

## 7. Verification Criteria

- **Mathematical Invariant Tests (`dsp.rs`):**
  - `gulikit_linear_tmr` with `low_latency = false` matches legacy `process_with_context` output identically across full `(0..=255)` grid (`0` LSB diff).
  - Strict monotonicity across all `r ∈ [0, 1]` for every preset (`linearity_bias`, `micro_stiction_comp`, `diagonal_balance`).
  - Zero cardinal contamination (`c = 0` or `s = 0` produces `diagonal_balance` gain = `1.0`), and `Axial` + `RawSquare` corner saturation (`(255, 255)` -> `(1.0, 1.0)`) remains unclipped across Steps 3 and 5.
  - Strict neutral lock (`out_u8 == 128`, `sub_lsb_rem == 0.0`, zero phase-lead jump when stationary or reversing at rest) even with `low_latency = true` and `alps_pot_ori` noise up to `±1 LSB`, while multi-frame `1000 Hz` plateau tracking sustains smooth sub-step advancement and `idle_rms` rest noise triggers drift tracking cleanly.
  - Virtual 16-bit sub-LSB encoder proves sub-step fractional tracking (`0.25 LSB/frame` advances smoothly) while high-rate `8000 Hz` (`125 us`) input automatically scales ZOH lead down to `0.0 ms`.
- **IPC / Persistence Tests (`profiles.rs`, `router.rs`):**
  - Legacy `profiles.json` missing `hardware_modules` deserializes cleanly; `sanitize_finite()` rejects `NaN`/`Infinity`; `should_submit_vigem_report_with_gap` honors `125 us` floor without breaking digital button immediate flush; `apply_right_gyro_fusion` respects `low_latency` precision.
- **UI & Build Verification:** `vue-tsc --noEmit`, `vite build`, `cargo test`, `cargo clippy`, and headless Chrome visual screenshot inspection across all themes (`Obsidian Studio`, `Braun Atelier`, `Arctic Topbar`, `Swiss Paper`) before any merge.
