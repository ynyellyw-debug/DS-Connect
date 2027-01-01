# Analog Module Hardware Layer & Virtual 16-Bit / 8K Low-Latency Pipeline Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement a non-destructive hardware analog-module compensation layer (`GuliKit Linear TMR`, `DS5 OEM ALPS Pot`, `K-Silver JS13Pro+`, `Aknes HallPi V7`, `Ginfull RS13 TMR`, `Standard Hall Effect`, `Custom`) plus a bounded **Virtual 16-Bit / 8K Feel** low-latency signal pipeline and 3-step auto-detect probe, followed by release `.exe` + NSIS installer build and live verification.

**Architecture:** Global per-stick hardware configuration (`DualStickModuleConfig`) lives on `ProfileStore.hardware_modules` upstream of game profiles, never mutating saved profile sliders. `StickConfig::process_with_hardware(...)` runs drift tracking, anchor-windowed noise gating, monotonic $\Phi(r_u; k)$ radial linearization, `4`-harmonic diagonal trimming (auto-released for `RawSquare` corners and `360° Rim Calibration`), $C^1$ breakaway stiction compensation, non-destructive runtime snapback/noise scaling, plateau-safe ZOH phase-advance lead, and unified `64-bit -> sub-LSB` encoding across sticks and `StickFusion` gyro.

**Tech Stack:** Rust (`dsp.rs`, `router.rs`, `profiles.rs`, `lib.rs`), Tauri 2 IPC, Vue 3 + TypeScript (`src/types.ts`, `src/App.vue`, `src/components/NavIcon.vue`, `src/components/AnalogModulePanel.vue`), Cargo + Vite + NSIS bundler.

**Spec:** [docs/superpowers/specs/2027-01-01-analog-module-sensor-dsp-design.md](../specs/2027-01-01-analog-module-sensor-dsp-design.md)

## Global Constraints

- Legacy `StickConfig::process_with_context(...)` MUST preserve bit-identical behavior relative to existing callers/tests when `gulikit_linear_tmr` + `low_latency: false` are active.
- Resting neutral sticks inside deadzone/center MUST strictly output `out_u8 == 128` (`sub_lsb_rem == 0.0`) and `0.0` phase-advance lead (zero rotational idle drift).
- Do NOT introduce any `8000 Hz` busy-spin timer loop; ViGEm pacing drops from `350 us` to `125 us` only when report bytes change (`p == next => false`).
- `CalibrationSession`, `recent_raw_samples`, and `ModuleProbeSession` MUST consume unmodified hardware `(u8, u8)` samples prior to sensor transformations.
- All IPC config structs MUST pass `.sanitize_finite()` (`NaN`/`Infinity` rejection) and strict clamping; `GuliKitLinearTmr` + `low_latency_8k_16bit: true` defaults in `DualStickModuleConfig::default()`, with `#[serde(default)]` backward-safe `profiles.json` migration.
- Existing `npx vue-tsc --noEmit && npm run build`, `cargo test`, `cargo clippy --lib`, and Windows release build (`DS Connect.exe` + NSIS installer) MUST pass cleanly.

## Review Focus

1. **`8-bit` Quantized Chatter in Drift Tracker & Noise Guard:** An `ALPS Pot` oscillating `±1 LSB` (`127 <-> 128 <-> 129`) at `1000 Hz` must converge `drift_offset` safely after `>= 2.5s` undisturbed and settle cleanly to exact `(128, 128)` when untouched—never stalling on raw finite-difference speed or freezing `a_noise != 0` at `128`. *(Pinned in Task 1)*
2. **`1000–8000 Hz` Quantization Plateaus in Phase-Advance:** Slow tracking (`0.25–0.5 LSB/ms`) holds identical `u8` frames across multiple polls; `PhaseAxisState` must hold and decay velocity cleanly across zero-step plateaus while zeroing immediately on real opposite-sign reversals and ignoring single `1-LSB` idle ticks. *(Pinned in Task 1)*
3. **`Axial` + `RawSquare` Diagonal Corner Reach (`255, 255`):** Even with negative `diagonal_balance` presets (`ksilver_js13pro_plus`, `ginfull_rs13_tmr`, `standard_hall`), full `(255, 255)` raw input (`nx = 1.0, ny = 1.0`) MUST remain unclipped at `out_u8 = (255, 255)` without circular shrinkage to `(0.707, 0.707)`. *(Pinned in Task 1)*
4. **Gyro `StickFusion` Sub-LSB Continuity vs Tremor Silence:** Under `low_latency: true`, active `StickFusion` gyro micro-motion (`>= 0.8°/s`) must drive smooth `denormalize_u8_sub_lsb` transitions even when the physical Right Stick sits untouched, while resting tremor (`< 0.8°/s` / `gyro_out.stick_daxis < 0.002`) stays locked at `128`. *(Pinned in Task 3)*
5. **`ModuleProbeSession` Edge Inputs & UI Telemetry Churn:** Uncalibrated sticks, bumped neutral samples (`> 4.0 LSB`), skipped phases, and `NaN` IPC inputs must not panic, poison `ProfileStore`, or wake `60 Hz` Chromium repaints during `±1 LSB` idle ADC chatter. *(Pinned in Tasks 2, 3, and 4)*

---

## File Structure

| File | Responsibility |
|---|---|
| `src-tauri/src/dsp.rs` | `AnalogModuleKind`, `AnalogModuleConfig` + 6 named presets, `LowLatencyConfig`, `DualStickModuleConfig`, `StickHardwareFilterState`, `process_with_hardware(...)` |
| `src-tauri/src/profiles.rs` | Add `hardware_modules: DualStickModuleConfig` to `ProfileStore`, normalize/sanitize on load |
| `src-tauri/src/router.rs` | `ModuleProbePhase`, `ModuleProbeSnapshot`, `ModuleProbeResult`, `ModuleProbeSession` + classifier/custom builder; `apply_right_gyro_fusion` low-latency support; `should_submit_vigem_report_with_gap`; wire `hardware_modules` & telemetry fields in engine thread |
| `src-tauri/src/lib.rs` | Add `hardware_modules` to `StoreSnapshot`; reset filter drift on `calibrate_center`; register 6 Tauri commands |
| `src/types.ts` | Mirror `AnalogModuleKind`, `AnalogModuleConfig`, `DualStickModuleConfig`, `ModulePresetInfo`, `ModuleProbeSnapshot`, `ModuleProbeResult`, and telemetry extensions |
| `src/components/NavIcon.vue` | Add `"modules"` crisp SVG icon |
| `src/components/AnalogModulePanel.vue` | Left hardware controls (Virtual 16-Bit/8K toggle, L/R stick cards, steppers) + Right SVG linearity/harmonic transfer scope, 4-cell latency strip, and 3-step auto-detect probe |
| `src/App.vue` | Mount `Analog Modules` under `Hardware` sidebar, topbar header/badge, `Resolution / Bit` active override badge, and probe/config listeners |

---

### Task 1: Core Hardware Sensor Types, Presets & Math Pipeline in `dsp.rs`

**Files:**
- Modify: `ds5-connect/src-tauri/src/dsp.rs`

**Interfaces:**
- Consumes: Existing `StickConfig`, `StickCalibration`, `StickFilterState`, `StickOutput`, `RcFilterConfig`, `SnapbackFilterConfig`, `finite_or`, `normalize_axis`, `quantize_norm`, `denormalize_u8`, `denormalize_u8_sub_lsb`.
- Produces:
  - `pub enum AnalogModuleKind { GulikitLinearTmr, AlpsPotOri, KsilverJs13ProPlus, AknesHallPiV7, GinfullRs13Tmr, StandardHall, Custom }`
  - `pub struct AnalogModuleConfig` with `from_preset(kind: AnalogModuleKind) -> Self` and `pub fn sanitize_finite(&mut self)`
  - `pub struct ModulePresetInfo { pub kind: AnalogModuleKind, pub name: &'static str, pub architecture: &'static str, pub tension: &'static str, pub summary: &'static str, pub config: AnalogModuleConfig }` + `pub fn builtin_module_presets() -> Vec<ModulePresetInfo>`
  - `pub struct LowLatencyConfig { pub enabled: bool }` and `pub struct DualStickModuleConfig { pub left: AnalogModuleConfig, pub right: AnalogModuleConfig, pub low_latency_8k_16bit: bool }` (+ `.sanitize_finite()`)
  - `pub struct StickHardwareFilterState` embedded on `StickFilterState` with `.drift_lsb() -> (f64, f64)` & `.last_phase_lead_ms() -> f64`
  - `StickConfig::process_with_hardware(&self, raw_x: u8, raw_y: u8, filter: Option<&mut StickFilterState>, dt_secs: f64, ads_active: bool, fire_active: bool, hw_mod: &AnalogModuleConfig, low_latency: &LowLatencyConfig) -> StickOutput`

- [ ] **Step 1: Write failing unit tests in `ds5-connect/src-tauri/src/dsp.rs` (`mod tests`)**

Add 6 targeted unit tests covering every mathematical invariant and review focus:
1. `gulikit_identity_matches_legacy_process_across_full_grid`: sweeps `(rx, ry)` pairs (`0..=255` step 17 + `126..=130`) across Linear/Custom/Radial/Axial configs comparing `process_with_context` vs `process_with_hardware(..., AnalogModuleConfig::from_preset(GulikitLinearTmr), &LowLatencyConfig { enabled: false })` -> exact equality (`0` diff in `out_u8_x/y`, `out_norm_x/y`).
2. `module_sensor_curves_are_strictly_monotonic_and_preserve_raw_square_corners`: for every preset (`GulikitLinearTmr`, `AlpsPotOri`, `KsilverJs13ProPlus`, `AknesHallPiV7`, `GinfullRs13Tmr`, `StandardHall`):
   - Radial sweep `0..=127` strictly non-decreasing (`out_norm_x` monotonic) and pure cardinal `c=0` / `s=0` unaffected by `diagonal_balance`;
   - When `rim_cal_enabled == true && rim_gains.len() == 72`, `diagonal_balance` auto-disables (`w_rim = 0.0`);
   - Under `DeadzoneMode::Axial` + `ShapingMode::RawSquare` (`outer = 1.0`), raw `(255, 255)` still outputs exact `(255, 255)` / `(1.0, 1.0)`.
3. `alps_pot_noise_guard_and_drift_tracker_converge_to_strict_center`: feeds 3000 frames (`1 ms` dt) of `±1 LSB` wiper bounce around `+1 LSB` resting offset (`129 -> 130 -> 129 -> 128`) with `alps_pot_ori`; verifies `drift_offset_x_lsb` converges cleanly inside `[0.6, 1.25]`, output settles at `128`, and active step (`145`) exits noise guard with `0` extra drag; also verifies release back to `128` settles strictly to `0.0`.
4. `ginfull_rs13_scales_snapback_non_destructively`: runs flick-and-release rebound test with `GinfullRs13Tmr` vs `GulikitLinearTmr` on identical unmutated `SnapbackFilterConfig`, asserting `GinfullRs13Tmr` amplifies effective snapback damping (`spring_recoil_damping = 1.24`) without changing `SnapbackFilterConfig` fields.
5. `low_latency_virtual_16bit_sub_lsb_and_plateau_safe_phase_lead`:
   - At `1000 Hz` (`1 ms` dt) with slow moving ramp (`quantization_bits: Some(8)` & `aa_boost: 0.0`), `low_latency: true` bypasses coarse 8-bit pre-snap and emits interleaved `128/129` sub-LSB steps with `dt_comp ~ 0.4375 ms`;
   - Across multi-frame zero-step plateaus (`128 -> 130 -> 130 -> 130 -> 131` at `1000 Hz`), `phase_vel_ema` sustains without dropping to zero immediately and cancels cleanly on reversal (`135 -> 130`), while isolated `1-LSB` idle ticks at center output strict `128` (`0.0` lead);
   - At `8000 Hz` (`0.125 ms` dt) with TMR, `last_phase_lead_ms()` drops to `0.0` ms.
6. `sanitize_hardware_modules_clamps_extremes_and_replaces_non_finite`: checks `NaN`/`Infinity` fallback to preset defaults and clamping (`linearity_bias ∈ [-0.30, 0.30]`, `diagonal_balance ∈ [-0.12, 0.12]`, `micro_stiction_comp ∈ [0.0, 0.25]`, `idle_noise_lsb ∈ [0.0, 2.0]`, `spring_recoil_damping ∈ [0.70, 1.50]`, `phase_lag_comp_ms ∈ [0.0, 2.0]`, `drift_track_lsb ∈ [0.0, 2.5]`).

- [ ] **Step 2: Run tests to verify compilation failure**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml dsp::tests --color never`
Expected: FAIL (`AnalogModuleKind`, `process_with_hardware` not found).

- [ ] **Step 3: Implement module database, state, and exact math in `ds5-connect/src-tauri/src/dsp.rs`**

Implement the structs/enums from Interfaces plus these exact pipeline rules inside `StickConfig::process_with_hardware`:
1. Add `smoothstep(edge0, edge1, x) -> f64` helper (`t = ((x - edge0) / (edge1 - edge0).max(1e-9)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t)`).
2. Add `StickHardwareFilterState::update_drift(...)` (Spec §5.2.A: radial excursion `e_lsb <= W_drift`, `still_timer_ms >= 2500.0`, EMA `tau = 8.0s`, clamped to `±drift_track_lsb`) and use `(eff_cx + drift_x, eff_cy + drift_y).clamp(64.0..192.0)` in `normalize_axis`.
3. Add `NoiseGuardAxis::apply(...)` (Spec §5.2.B + idle snap guard: track `noise_anchor`/`noise_anchor_age`/`noise_vel_ema`, update anchor cleanly inside `1.8*sigma` at `noise_vel < 3.0 LSB/s`, compute `g_pass`, and add the resting snap guard: when `x.abs() < 1e-6 && self.anchor.abs() <= sigma`, decay anchor toward `0.0` (`tau = 0.016s`) and zero tiny output `< 0.35 * sigma` so releasing to `128` never locks above `0.0`).
4. Implement geometric conditioning steps §5.2.C (`Phi(r_u; k)`), §5.2.D (`g_diag` with `w_rim` and `w_sq = 1.0 - smoothstep(1.08, 1.25, r)`), and §5.2.E (`g_stic` $C^1$ breakaway taper), clamped strictly per-axis to `[-1.0, 1.0]`.
5. Compute runtime `eff_snapback` & `eff_anti_jitter` (§5.2.F).
6. Implement `PhaseAxisState::apply(...)` (§5.2.G.1: plateau decay `tau = 0.009s` on `step == 0`, reset on genuine reversal `step * vel_ema < -1e-6` once `step.abs() >= 0.0085 || opp_streak >= 2`, gate lead `lead = clamp(vel_ema * dt_comp, -0.025, 0.025)` ONLY when `dir_steps >= 2 && |x| >= max(0.012, 2.2 * sigma) && vel_ema >= max(0.25, idle_noise_lsb * 1.4)`). Track `dt_ema` (`tau = 0.016s`) and `last_phase_lead_ms` on `StickHardwareFilterState`.
7. Implement Virtual 16-bit encoder in §5.2.G.2: when `low_latency.enabled`, skip coarse `quantize_norm` for `quantization_bits < Some(16)` and use `denormalize_u8_sub_lsb` whenever `r_final > 1e-6 && out_axis.abs() >= 0.0020 && (vel_axis >= 0.015 || phase_vel >= 0.15)` (emitting strict `128` / `rem = 0.0` when `|norm| < 1e-6`).
8. Have `StickConfig::process_with_context(...)` delegate directly to `process_with_hardware(...)` with `&AnalogModuleConfig::from_preset(AnalogModuleKind::GulikitLinearTmr)` and `&LowLatencyConfig { enabled: false }`.

- [ ] **Step 4: Run `dsp::tests` and verify pass**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml dsp::tests --color never`
Expected: PASS (all existing + 6 new `dsp::tests` ok, 0 failed).

- [ ] **Step 5: Commit Task 1**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/dsp.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(dsp): add analog module sensor conditioning and Virtual 16-bit/8K pipeline"
```

---

### Task 2: Persistence Migration in `profiles.rs`

**Files:**
- Modify: `ds5-connect/src-tauri/src/profiles.rs`

**Interfaces:**
- Consumes: `crate::dsp::DualStickModuleConfig` from Task 1.
- Produces: `pub hardware_modules: DualStickModuleConfig` (`#[serde(default)]`) on `ProfileStore`, sanitized in `ProfileStore::normalize()`.

- [ ] **Step 1: Write failing persistence tests in `ds5-connect/src-tauri/src/profiles.rs`**

Add 2 unit tests:
1. `legacy_store_without_hardware_modules_defaults_cleanly_to_gulikit_low_latency`: strips `"hardware_modules"` from serialized JSON, loads via `load_from_path`, asserts `hardware_modules.left.kind == GulikitLinearTmr`, `right.kind == GulikitLinearTmr`, `low_latency_8k_16bit == true`.
2. `normalize_sanitizes_hardware_module_non_finite_values_and_round_trips`: injects `KsilverJs13ProPlus` on right stick, `AlpsPotOri` on left stick, `NaN` in `linearity_bias`, runs `save_to_path` / `load_from_path` (plus direct `normalize()`), asserts round-trip preserves kinds and replaces `NaN` cleanly.

- [ ] **Step 2: Run `profiles::tests` to verify failure**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml profiles::tests --color never`
Expected: FAIL (`no field hardware_modules on ProfileStore`).

- [ ] **Step 3: Add `hardware_modules` field + `normalize()` call in `ds5-connect/src-tauri/src/profiles.rs`**

Add `#[serde(default)] pub hardware_modules: DualStickModuleConfig` to `ProfileStore`, initialize `DualStickModuleConfig::default()` in `ProfileStore::default()`, and invoke `self.hardware_modules.sanitize_finite()` inside `ProfileStore::normalize()`.

- [ ] **Step 4: Run `profiles::tests` and verify pass**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml profiles::tests --color never`
Expected: PASS.

- [ ] **Step 5: Commit Task 2**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/profiles.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(profiles): persist global DualStickModuleConfig with finite sanitization"
```

---

### Task 3: Engine Integration, Gyro `StickFusion` Sub-LSB, ViGEm `125 us` Pacing & `ModuleProbeSession` in `router.rs`

**Files:**
- Modify: `ds5-connect/src-tauri/src/router.rs`

**Interfaces:**
- Consumes: `AnalogModuleKind`, `AnalogModuleConfig`, `LowLatencyConfig`, `DualStickModuleConfig`, `StickConfig::process_with_hardware` from Task 1; `ProfileStore.hardware_modules` from Task 2.
- Produces:
  - `pub enum ModuleProbePhase { Idle, IdleNoise, DiagonalSweep, ReleaseSnapback, Done }`
  - `pub struct ModuleProbeSnapshot` (for live telemetry progress)
  - `pub struct ModuleProbeResult` (returned read-only by `ModuleProbeSession::finalize()`)
  - `pub struct ModuleProbeSession` (`start(side, cal)`, `push_sample(rx, ry, dt_secs)`, `advance()`, `snapshot()`, `finalize()`)
  - `pub fn classify_module_signature(idle_rms_lsb: f64, diag_err_pct: f64, rebound_pct: f64, return_vel_max: f64) -> (AnalogModuleKind, u8, String)`
  - `pub fn build_custom_from_probe(idle_rms_lsb: f64, diag_err_pct: f64, rebound_pct: f64, drift_span_lsb: f64, base_kind: AnalogModuleKind) -> AnalogModuleConfig`
  - Updated `pub fn should_submit_vigem_report_with_gap(prev: Option<&DS4Report>, next: &DS4Report, elapsed: Duration, min_analog_gap: Duration) -> bool` (keeping existing `should_submit_vigem_report` forwarding `350 us`)
  - Updated `pub fn apply_right_gyro_fusion_with_mode(right_cfg: &StickConfig, gyro_cfg: &GyroConfig, right_out: &mut StickOutput, gyro_out: &GyroOutput, low_latency: bool, filter: &mut StickFilterState)` (keeping `apply_right_gyro_fusion` backward-compatible wrapper!)
  - `RouterState.module_probe: Option<ModuleProbeSession>` + `TelemetryFrame` fields: `left_hw_drift_lsb: [f64; 2]`, `right_hw_drift_lsb: [f64; 2]`, `effective_phase_lead_ms: f64`, `virtual_16bit_active: bool`, `module_probe: ModuleProbeSnapshot`

- [ ] **Step 1: Write failing unit tests in `ds5-connect/src-tauri/src/router.rs`**

Add 4 unit tests covering Tasks 3 review items:
1. `vigem_report_pacing_honors_125us_low_latency_floor_and_skips_identical`: asserts `should_submit_vigem_report_with_gap(..., Duration::from_micros(100), Duration::from_micros(125)) == false`, at `125 us` `== true` on analog change, identical report at `500 us` `== false`, button edge at `10 us` `== true`.
2. `gyro_stick_fusion_uses_sub_lsb_in_low_latency_without_idle_tremor_dither`: feeds untouched stick (`128, 128`) + active gyro (`rate_y_dps = 2.5`, `stick_dx = 0.003` -> not full LSB yet!) with `low_latency: true` vs `false`; verifies `low_latency: true` bypasses `< 16`-bit snap and accumulates sub-LSB transitions (`128 -> 129`), whereas tremor below gate (`rate_y_dps = 0.4`, `stick_dx = 0.001`) locks at `128`.
3. `module_probe_classifies_alps_pot_rs13_js13pro_and_synthesizes_custom`: verifies `classify_module_signature` separates `AlpsPotOri` (`idle_rms=0.65, diag=0.5`), `StandardHall` (`idle_rms=0.45, diag=3.1`), `GinfullRs13Tmr` (`idle_rms=0.12, rebound=14.0`), `GulikitLinearTmr` (`idle_rms=0.08, diag=0.4, rebound=5.0`), `AknesHallPiV7` (`idle_rms=0.10, diag=-2.0, rebound=5.0`), `KsilverJs13ProPlus` (`idle_rms=0.10, diag=-2.2, rebound=8.8`), and verifies `build_custom_from_probe` yields clamped finite fields.
4. `module_probe_session_resets_idle_on_bump_and_advances_cleanly`: feeds neutral `(128,128)` -> simulated bump `(160,128)` -> clean neutral frames -> circle sectors -> flick-release cycles -> `finalize()`, verifying unbumped idle RMS calculation and `ModuleProbeResult`.

- [ ] **Step 2: Run `router::tests` to verify failure**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml router::tests --color never`
Expected: FAIL (`ModuleProbeSession`, `apply_right_gyro_fusion_with_mode` not found).

- [ ] **Step 3: Implement `ModuleProbeSession`, low-latency pacing, gyro fusion helper, and engine wiring in `ds5-connect/src-tauri/src/router.rs`**

1. Implement `ModuleProbePhase`, `ModuleProbeSnapshot`, `ModuleProbeResult`, `ModuleProbeSession` (with uncalibrated raw `(0..255, center 128)` fallback if stick lacks valid span, bump reset at `> 4.0 LSB`, 72-sector cardinal vs diagonal bin collector, and flick peak/cross-zero rebound tracker + `classify_module_signature` / `build_custom_from_probe` matching Spec §5.4).
2. Add `apply_right_gyro_fusion_with_mode` implementing §5.2.G.2 sub-LSB continuity (preserving `apply_right_gyro_fusion` signature untouched for existing tests) and `should_submit_vigem_report_with_gap`.
3. In `spawn_engine_thread`:
   - Cache `cached_hw_mods = guard.store.hardware_modules.clone()` alongside `cached_profile` whenever `config_revision != cached_rev`.
   - Call `left_cfg.process_with_hardware(..., &cached_hw_mods.left, &LowLatencyConfig { enabled: cached_hw_mods.low_latency_8k_16bit })` and likewise for `right_cfg` in both live hardware & disconnected preview branches.
   - Feed unmodified raw `(pkt.lx, pkt.ly)` / `(pkt.rx, pkt.ry)` and `sample_dt` into `guard.module_probe` if active.
   - Call `apply_right_gyro_fusion_with_mode(..., cached_hw_mods.low_latency_8k_16bit, &mut right_filter)`.
   - Use `Duration::from_micros(if cached_hw_mods.low_latency_8k_16bit { 125 } else { 350 })` in `should_submit_vigem_report_with_gap`.
   - Populate `left_hw_drift_lsb`, `right_hw_drift_lsb`, `effective_phase_lead_ms`, `virtual_16bit_active`, and `module_probe` into `TelemetryFrame` (include `module_probe_sig` or `force_ui_emit` only on active phase/progress change so `ui_significant_change` never wakes at idle).

- [ ] **Step 4: Run `router::tests` and verify pass**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml router::tests --color never`
Expected: PASS.

- [ ] **Step 5: Commit Task 3**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/router.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(router): integrate analog module DSP, 125us ViGEm pacing, and auto-detect probe"
```

---

### Task 4: Tauri IPC Commands, StoreSnapshot & Drift Reset in `lib.rs`

**Files:**
- Modify: `ds5-connect/src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: `builtin_module_presets`, `DualStickModuleConfig`, `ModulePresetInfo` (Task 1); `ModuleProbeSession`, `ModuleProbeSnapshot`, `ModuleProbeResult` (Task 3).
- Produces:
  - `StoreSnapshot.hardware_modules: DualStickModuleConfig`
  - Tauri commands: `list_analog_modules`, `update_hardware_modules`, `start_module_probe`, `advance_module_probe`, `cancel_module_probe`, `finish_module_probe`.
  - `calibrate_center` sets `guard.reset_filter_req = true`.

- [ ] **Step 1: Add command unit test / IPC sanity test in `ds5-connect/src-tauri/src/lib.rs`**

Add `builtin_module_presets_cover_all_supported_hardware_modules` verifying all 6 named modules (`gulikit_linear_tmr` .. `standard_hall`) exist, default `DualStickModuleConfig` uses `GulikitLinearTmr` + `low_latency_8k_16bit == true`, and finite sanitization rejects `NaN` in `DualStickModuleConfig`.

- [ ] **Step 2: Run `cargo test --lib` to check current baseline**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml --color never`
Expected: New test fails before Step 3 wiring.

- [ ] **Step 3: Wire `StoreSnapshot`, `calibrate_center` reset, and 6 IPC commands in `ds5-connect/src-tauri/src/lib.rs`**

1. Add `hardware_modules: guard.store.hardware_modules.clone()` to `StoreSnapshot` & `snapshot_from_guard`.
2. In `calibrate_center` and `finish_calibration`, set `guard.reset_filter_req = true;` so resting drift offsets reset cleanly to `0.0`.
3. Add `list_analog_modules`, `update_hardware_modules(state, mut config: DualStickModuleConfig) -> Result<StoreSnapshot, String>` (calls `config.sanitize_finite()`, assigns `guard.store.hardware_modules = config`, sets `force_ui_emit = true`, `bump_revision()`, calls `profiles::save_to_path`), `start_module_probe`, `advance_module_probe`, `cancel_module_probe`, and `finish_module_probe`, and register all 6 inside `tauri::generate_handler!`.

- [ ] **Step 4: Run full Rust test suite & clippy check**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml --color never; cargo clippy --manifest-path ds5-connect/src-tauri/Cargo.toml --lib --color never`
Expected: All Rust unit tests pass (0 failed) and `clippy` finishes with exit code 0.

- [ ] **Step 5: Commit Task 4**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/lib.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(ipc): expose hardware module commands and module auto-detect probe"
```

---

### Task 5: TypeScript Types, Icon & `AnalogModulePanel.vue` Component

**Files:**
- Modify: `ds5-connect/src/types.ts`
- Modify: `ds5-connect/src/components/NavIcon.vue`
- Create: `ds5-connect/src/components/AnalogModulePanel.vue`

**Interfaces:**
- Consumes: Tauri commands (`list_analog_modules`, `update_hardware_modules`, `start_module_probe`, `advance_module_probe`, `cancel_module_probe`, `finish_module_probe`) & `TelemetryFrame` extensions from Tasks 3–4; existing `ValStepper.vue` component & studio CSS variables.
- Produces: Complete TypeScript definitions in `src/types.ts`, `"modules"` icon in `NavIcon.vue`, and reusable `<AnalogModulePanel>` component emitting `(updated: DualStickModuleConfig)` / `(applied: string)` / `(probe-state)`.

- [ ] **Step 1: Add TypeScript types to `ds5-connect/src/types.ts` and `"modules"` SVG icon to `NavIcon.vue`**

Match exact snake_case fields from Rust (`AnalogModuleKind`, `AnalogModuleConfig`, `DualStickModuleConfig`, `ModulePresetInfo`, `ModuleProbePhase`, `ModuleProbeSnapshot`, `ModuleProbeResult`, `ProfileStoreSnapshot.hardware_modules`, `TelemetryFrame` hardware telemetry fields). Add clean chip/gimbal `"modules"` icon to `NavIcon.vue`.

- [ ] **Step 2: Create `ds5-connect/src/components/AnalogModulePanel.vue`**

Structure following studio dual-pane `.strip` + `.oled-stage` convention with `ValStepper` 1-step precision and `.just-applied` pulse:
- **Left `.strip`**:
  - Top card: **`Virtual 16-Bit / 8K Feel`** toggle switch (`low_latency_8k_16bit`) + concise spec pill (`125 us ViGEm Pacing · ZOH Lead · Continuous Sub-LSB`)
  - Side tabs (`Right Stick (Aim)` / `Left Stick (Move)`) + `Copy R → L` button
  - Module selector cards/buttons for all presets (`GuliKit Linear TMR`, `DS5 OEM ALPS Pot`, `K-Silver JS13Pro+`, `Aknes HallPi V7`, `Ginfull RS13 TMR`, `Standard Hall Effect`, `Custom`) displaying sensor architecture & tension pills
  - Fine-tune `ValStepper` + range sliders for `Linearity Bias`, `Diagonal Balance`, `Breakaway Stiction`, `Idle Noise Floor`, `Spring Recoil Damping`, `Phase Lag Comp`, `Idle Drift Tracker` + `Reset to Module Preset` button
- **Right `.oled-stage`**:
  - **Sensor Transfer & Harmonic SVG**: renders uncompensated angular/Hall/pot curve vs normalized output `Φ(r; k)` (`0..1`) + subtle `cos(4phi)` diagonal vs circular rim comparison + live stick radial marker
  - **4-Cell Live Telemetry Strip**: `Active Module & Tension`, `ADC 8-Bit vs Virtual 16-Bit (0..65535)`, `Dynamic Drift Offset (X/Y LSB)`, `Effective Phase Lead & Poll Ceiling (ms / us)`
  - **3-Step Sensor Auto-Detector Card**: `Start Probe` / `Next Step` / `Finish` / `Cancel`, live progress (`Idle RMS`, `Diagonal Error %`, `Spring Rebound %`), confidence recommendation + `Apply Recommended Module` / `Apply Measured Custom` action buttons (uses only CSS variables `var(--panel)`, `var(--coral)`, `var(--ice)`, `var(--ok)`, etc. so all 5 light/dark studio themes render cleanly).

- [ ] **Step 3: Typecheck & build frontend (`vue-tsc --noEmit`)**

Run: `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npx.cmd vue-tsc --noEmit`
Expected: PASS (`exit code 0` before mounting into `App.vue`).

- [ ] **Step 4: Commit Task 5**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src/types.ts src/components/NavIcon.vue src/components/AnalogModulePanel.vue
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(ui): add AnalogModulePanel component and TypeScript contracts"
```

---

### Task 6: Wire `App.vue`, Build Release Standalone + Installer, & Final Verification

**Files:**
- Modify: `ds5-connect/src/App.vue`
- Modify: `ds5-connect/src-tauri/Cargo.toml` / none (no new deps needed)

**Interfaces:**
- Consumes: `AnalogModulePanel.vue`, `types.ts` extensions, Task 4 IPC commands.
- Produces: Integrated `Hardware -> Analog Modules` tab, live override indicator on `Resolution / Bit`, updated `DS Connect.exe` & `DS Connect_0.1.0_x64-setup.exe`.

- [ ] **Step 1: Wire `Analog Modules` into `ds5-connect/src/App.vue`**

1. Lazy-import `AnalogModulePanel` alongside `UsbPollingPanel` / `LightbarPanel`.
2. Expand `activeTab` union (`"modules"`) and add `01 · Analog Modules` inside the `Hardware` rail group (`has-active` highlights when `usb`, `lightbar`, or `modules` active) showing active module shorthand tag (`GuliKit · 8K` / `ALPS · 8K`, etc.).
3. Add topbar title (`Analog Stick Modules & Low-Latency Pipeline`), `.bench-meta` (`Left` / `Right` module & `Lead +0.xx ms`), and mount `<AnalogModulePanel>` cleanly in `<div class="bench-workspace wide" v-else-if="activeTab === 'modules'">`.
4. Add `DEFAULT_HARDWARE_MODULES` fallback for legacy snapshots, `isSameVisualTelemetry` comparison updates (comparing `left_hw_drift_lsb`, `right_hw_drift_lsb`, `effective_phase_lead_ms`, `virtual_16bit_active`, and `module_probe`), and show `"Virtual 16-Bit (Low-Latency ON)"` indicator next to `Resolution / Bit` when `store.hardware_modules.low_latency_8k_16bit` is true.
5. Also show a small clickable hardware pill (`Module: ...`) inside the Sticks top meta or calibration header jumping straight to `activeTab = 'modules'`.

- [ ] **Step 2: Run full typecheck, Vite build, Rust tests, and Clippy**

Run: `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npx.cmd vue-tsc --noEmit; npm.cmd run build; cargo test --manifest-path src-tauri/Cargo.toml --color never; cargo clippy --manifest-path src-tauri/Cargo.toml --lib --color never`
Expected: `vue-tsc` = 0 errors, `vite build` succeeds, `cargo test` passes 100% (`0` failed), `clippy` = 0 errors.

- [ ] **Step 3: Visual Verification across Studio Themes in Headless Browser**

Run Vite dev/preview or built app in headless Edge/Chrome (or Playwright) inspecting `Hardware -> Analog Modules` under `Obsidian Studio`, `Braun Atelier`, `Arctic Topbar`, and `Swiss Paper` via `read_file` screenshots to confirm zero clipped controls, crisp SVGs, readable contrast, and 1-step precision.

- [ ] **Step 4: Build Standalone Release `DS Connect.exe` & NSIS Setup Installer + Verify Live Mitigations**

Run `npx.cmd tauri build`, copy release binary to `d:\Web Project\Gamesir to DS5\DS Connect.exe`, verify SHA-256 hashes for both `DS Connect.exe` and `DS Connect_0.1.0_x64-setup.exe`, and run quick live `DS Connect.exe` smoke + `OpenProcess` anti-injection check confirming hardened DACLs still block injection.

- [ ] **Step 5: Commit Task 6**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src/App.vue
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(app): wire Analog Modules hardware channel and 16-bit/8K indicators"
```
