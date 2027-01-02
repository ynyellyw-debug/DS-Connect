# Bit Zones (Radial & 8-Way Directional) + ADS & Bumper/Trigger Combat Layer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add per-profile Radial (`1..4` rings, `2..14 bit` / `FULL` + feather blending) and 8-Direction Polar Bit Zones (`2..14 bit` / `Off` + `Straight part` corridor) with Bumper (`L1`/`R1`) and Trigger (`L2`/`R2`) combat-layer switching synchronized across `Virtual 16-Bit (8K)`, `Gyro StickFusion`, and `DS4Report` outputs.

**Architecture:** `StickConfig` gains `#[serde(default)] pub bit_zones: StickBitZonesConfig` sanitized in place alongside existing stick settings (`enabled: false` by default). Inside `StickConfig::process_with_hardware_signals`, Bit Zones run downstream of deadzone/curves/XY-scale and **before** `point_adjustment`, gating temporal `sub-LSB` error-diffusion (`>= 9` bits + `low_latency.enabled`) while preserving byte-exact DS4 locks (`<= 8` bits), Left Stick combat isolation, and single-pass `Gyro StickFusion` (`pre_bz_x/y`, `pa_offset_x/y`). The frontend adds a dedicated `Bit Zones` sub-tab (`StickBitZonesPanel.vue`) with Live Polar/Radial SVG diagrams, Bumper/Trigger layout quick chips, and 1-step `ValStepper` controls.

**Tech Stack:** Rust (`ds5-connect/src-tauri`: `serde`, `dsp.rs`, `profiles.rs`, `router.rs`), Vue 3 + TypeScript (`src/types.ts`, `src/components/StickBitZonesPanel.vue`, `src/App.vue`), Vite, Tauri v2.

**Spec:** [2027-01-01-bit-zones-ads-bumper-design.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-01-bit-zones-ads-bumper-design.md)

## Global Constraints

- `StickBitZonesConfig::default().enabled` MUST be `false` and `combat_enabled` MUST be `false` on clean default structs; when `!bit_zones.enabled`, legacy `process_dt` / `process_with_hardware` paths stay `100%` bit-identical.
- Low-bit anti-deadzone floor (`raw_lvl.max(1.0)` for `2..=7` bit) MUST apply ONLY to the dominant axis (`|x| >= |y|` or vice versa) when the stick physically exits deadzone (`allow_min_floor == true`), never blowing up minor orthogonal wobble (`< 0.5 / half_levels`) or resting-stick micro-gyro deltas into `45°` (`255, 255`) / `±100%` jumps.
- `Bit Zones` MUST execute **before** `point_adjustment` so anti-recoil (`+0.8%..+6.5%`) and Rotational AA offsets are never swallowed by `Straight part` corridors or blown up at stick rest.
- `Left Stick` MUST continue receiving `ads_active = false, fire_active = false` for legacy stages while receiving live `CombatInputSignals { l1, l2, r1, r2 }` strictly for `left_cfg.bit_zones`.
- `CombatInputSignals` MUST read stabilized pre-Turbo button holds (`last_l1_out.held_pressed`, `last_l2_out.held_actuated`, `last_r1_out.held_pressed`, `last_r2_out.held_actuated`) so `20–30 Hz` Turbo never flickers Bit Zones.
- `sub-LSB` temporal diffusion engages ONLY when `low_latency.enabled == true` (honoring `Native Timing`) AND resolved zone bit depth is `>= 9` (`FULL` = `16`); coarse zones (`2..=8` bit) disable `sub-LSB` cleanly so byte locks (`0 / 128 / 255`) never smear.
- `npx.cmd vue-tsc --noEmit && npm.cmd run build`, `cargo test`, `cargo clippy --lib`, multi-theme headless screenshots, and release `npx.cmd tauri build` MUST pass cleanly.

## Review Focus

1. **Zero-Gap / Degenerate Ring Boundaries & NaN JSON (`[0.50, 0.50, 1.0]` + `blend_width = 0.05`):** Sanitizing and evaluating rings with identical radii, unsorted input, or `NaN` values MUST sort ascending, clamp `end_pct` to `[0.05, 1.0]`, clamp last active ring to `1.0`, never divide by zero, and never output `NaN` DS4 bytes. *(Pinned in Task 1 & Task 2)*
2. **`2-bit` Directional Corridor Sweep (`Left = 2-bit`, `UpLeft = 14-bit`, `straight_pct = 0.70`):** Sweeping from `270°` (`(-1.0, 0.0)`) across `15.75°` into diagonal `14-bit` (`245°`) MUST output flat `(-1.0, 0.0)` inside `±15.75°`, never snap `(0, 255)` from minor vertical bleed at `15.8°`, and release smoothly into diagonal `14-bit`. *(Pinned in Task 1)*
3. **`Point Adjustment` Anti-Recoil Preserved Under Horizontal `Straight part` & Idle (`y_offset = +0.048 WhileFiring` + `Right = 2-bit / 70%`):** Tracking horizontally while shooting (`R1`) MUST retain vertical `oy >= 0.04` anti-recoil pull, and idle stick `(0, 0)` with `0.8% AA Drift` MUST stay near `0.8%` rather than jumping to `100%`. *(Pinned in Task 1)*
4. **Bumper `R1 Turbo` Stability + Hybrid `L1` Tactical Exemption + Left Stick Isolation:** Holding `R1` under `30 Hz` Turbo MUST keep `combat_zone_blend` pinned at `1.0` with zero pulse drops, pressing `L1` Tactical with `ads_l1: false` MUST stay on `base`, and `Left Stick` MUST NOT freeze drift or inject Right Stick AA while `R1`/`L1` are held. *(Pinned in Task 3)*
5. **`Gyro StickFusion` Single-Pass Without Micro-Gyro Snap (`stick = center`, `gyro = 2.5 deg/s` under `2-bit` & `14/12/10` rings):** When Right Stick sits at idle `(128, 128)` and fine Gyro moves (`stick_dx = 0.003`), `apply_right_gyro_fusion_with_mode` MUST move smoothly without `2-bit` `100%` blow-up, and deflected stick + gyro runs `eval_bit_zones_at_weight` once. *(Pinned in Task 3)*

---

## File Structure

| File | Responsibility |
|---|---|
| `src-tauri/src/dsp.rs` | `BitZoneActivationMode`, `BitZoneInputMask`, `DirectionalBitMode`, `RadialBitZone`, `StickBitZoneLayer`, `StickBitZonesConfig`, `CombatInputSignals`, `.sanitize_finite()`, `eval_bit_zone_layer`, `eval_bit_zones_at_weight`, pipeline integration, `StickOutput` / `StickHardwareFilterState` fields |
| `src-tauri/src/profiles.rs` | Legacy JSON deserialization tests (`bit_zones.enabled == false`) & `NaN`/degenerate ring sanitization persistence tests |
| `src-tauri/src/router.rs` | Pass `CombatInputSignals` from `held_pressed`/`held_actuated` cleanly, keep Left Stick `ads_active/fire_active` isolated, update `apply_right_gyro_fusion_with_mode` to single-pass pre-BZ fusion + integration tests |
| `src/types.ts` | Mirror new Rust structs/enums & optional `StickOutput` telemetry fields |
| `src/components/StickBitZonesPanel.vue` | Dedicated `Bit Zones` tuning panel with presets, Bumper/Trigger source chips & live combat badge, `Base`/`Combat` switcher, Dual Polar/Radial SVG Visualizer, and 1-step `ValStepper` controls |
| `src/App.vue` | Add `bitzones` 5th `stickSection` sub-tab, Response Curve badge shortcut, and telemetry equality checks |

---

### Task 1: Core Bit Zones Types, Feather Math & Stick DSP Pipeline (`src-tauri/src/dsp.rs`)

**Files:**
- Modify: `src-tauri/src/dsp.rs`

**Interfaces:**
- Produces:
  - `BitZoneActivationMode { Always, WhileAds, WhileFiring, AdsOrFiring, AdsAndFiring }`
  - `BitZoneInputMask { pub ads_l1: bool, pub ads_l2: bool, pub fire_r1: bool, pub fire_r2: bool }`
  - `DirectionalBitMode { OneByOne, InPairs }`
  - `RadialBitZone { pub end_pct: f64, pub bits: Option<u8> }`
  - `StickBitZoneLayer` & `StickBitZonesConfig` (both with `.sanitize_finite()`)
  - `CombatInputSignals { pub l1: bool, pub l2: bool, pub r1: bool, pub r2: bool }`
  - `StickConfig::bit_zones: StickBitZonesConfig`
  - `StickOutput::active_bit_depth: f64`, `StickOutput::combat_zone_blend: f64`
  - `StickHardwareFilterState::{ combat_zone_weight, pre_bz_x, pre_bz_y, pa_offset_x, pa_offset_y }` helpers (`pre_bz()`, `pa_offset()`, `combat_zone_weight()`)
  - `pub fn eval_bit_zones_at_weight(x: f64, y: f64, bz: &StickBitZonesConfig, combat_weight: f64, allow_min_floor: bool) -> (f64, f64, bool, f64)` *(returns `(qx, qy, allow_sub_lsb, eff_bits_display)`)*
  - `StickConfig::process_with_hardware_signals(&self, raw_x: u8, raw_y: u8, filter: Option<&mut StickFilterState>, dt_secs: f64, ads_active: bool, fire_active: bool, combat_signals: CombatInputSignals, hw_mod: &AnalogModuleConfig, low_latency: &LowLatencyConfig) -> StickOutput`

- [ ] **Step 1: Write failing tests in `src-tauri/src/dsp.rs`**

Add 5 tests exercising:
1. `bit_zones_disabled_preserves_legacy_process_with_hardware_identity`: verifies `StickBitZonesConfig::default()` (`enabled: false`, `combat_enabled: false`) reproduces legacy `process_with_hardware` byte-for-byte with `low_latency` both ON and OFF.
2. `bit_zones_radial_14_12_10_feather_blend_and_sub_lsb_gating`: verifies `14/12/10` rings produce monotonic $C^1$-smooth cross-fade across `blend_width = 0.04` boundary `0.50`, enables `sub-LSB` for `>= 9` bit when `low_latency.enabled == true`, disables `sub-LSB` when `low_latency.enabled == false` or when `<= 8` bit (`8-bit` lock), and clamps degenerate `[0.50, 0.50, 1.0]` rings safely with zero NaN.
3. `bit_zones_directional_2bit_corridor_strafe_without_diagonal_snap`: verifies Left Stick `Left = Some(2), Right = Some(2), UpLeft = Some(14)` with `straight_pct = 0.70` outputs exact `(-1.0, 0.0)` / DS4 `(0, 128)` from `2.8%` past deadzone across `±15.75°`, does **not** snap `(0, 255)` at `15.8°` or tiny minor wobble (`0.2°`), and releases smoothly past `22.5°` into `14-bit` diagonal (`Review Focus #2`).
4. `bit_zones_preserve_point_adjustment_antirecoil_and_aa_drift`: verifies `Right Stick` horizontal tracking (`ox = 0.50`) with `y_offset = +0.048 WhileFiring` and `2-bit / Straight 70%` preserves downward `oy >= 0.04` pull, and idle `(128, 128)` with `0.8% AA Always` never blows up to `100%` (`Review Focus #3`).
5. `bit_zones_bumper_trigger_combat_mask_and_slew_blend`: verifies `L1 Scope + R1 Shoot` (`AdsOrFiring`), `L1` Tactical exemption (`ads_l1 = false` + `l1 = true` stays on `base`), `WhileAds` / `WhileFiring` / `AdsAndFiring`, and `combat_blend_ms = 20.0` slews `combat_zone_blend` `0.0 -> 0.5 -> 1.0` smoothly over `dt = 0.010s` steps.

- [ ] **Step 2: Run `dsp::tests` to confirm failure (RED)**

Run: `cargo test --manifest-path "d:\Web Project\Gamesir to DS5\ds5-connect\src-tauri\Cargo.toml" dsp::tests --color never`
Expected: FAIL (`StickBitZonesConfig`, `CombatInputSignals`, `process_with_hardware_signals` undefined).

- [ ] **Step 3: Implement Bit Zones structs, sanitization, math engine, and pipeline wiring in `src-tauri/src/dsp.rs`**

Implement per Spec §§2.1–3.2 cleanly:
- Add structs & enums with `#[serde(default)]` and exact defaults (`combat_enabled: false` on clean `StickBitZonesConfig::default()`).
- Implement `StickBitZonesConfig::sanitize_finite()` enforcing finite clamps on `blend_width`, `straight_pct`, `combat_blend_ms`, `dir_bits[0..8]` (`2..=16`), active `radial_count` (`1..=4`), ring `end_pct` sorting (`[0.05, 1.0]`, last ring `1.0`).
- Implement `eval_bit_zone_layer` + `quantize_zone_pair` (dominant-axis `.max(1.0)` floor only when `allow_min_floor && b <= 7`, standard `.round()` on minor axis) + `eval_bit_zones_at_weight`.
- Wire `StickConfig::process_with_hardware_signals` (Bit Zones BEFORE `point_adjustment`), delegate `process_with_hardware`, update `StickFilterState::hardware` cache (`pre_bz_x/y`, `pa_offset_x/y`, `combat_zone_weight`), and run `sanitize_finite()` in `StickConfig::sanitize_finite()`.

- [ ] **Step 4: Run `dsp::tests` to confirm pass (GREEN)**

Run: `cargo test --manifest-path "d:\Web Project\Gamesir to DS5\ds5-connect\src-tauri\Cargo.toml" dsp::tests --color never`
Expected: PASS (`0` failed).

- [ ] **Step 5: Commit Task 1**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/dsp.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(dsp): add per-profile Radial and Directional Bit Zones with combat layer and feather blend"
```

---

### Task 2: Persistence & Backward Compatibility (`src-tauri/src/profiles.rs`, `src-tauri/src/lib.rs`)

**Files:**
- Modify: `src-tauri/src/profiles.rs`

**Interfaces:**
- Consumes: `StickConfig::bit_zones`, `StickBitZonesConfig::sanitize_finite()` from Task 1.
- Produces: Verified serialization/migration & NaN-clamping round-trip for `ProfileStore` (`update_stick_config` in `lib.rs` already invokes `config.sanitize_finite()`).

- [ ] **Step 1: Write failing tests in `src-tauri/src/profiles.rs`**

Add 2 tests:
1. `legacy_profile_without_bit_zones_deserializes_with_disabled_safe_defaults`: removes `"bit_zones"` from serialized JSON, reloads via `load_from_path`, asserts `bit_zones.enabled == false`, `combat_enabled == false`, `combat_sources == { ads_l1: true, ads_l2: true, fire_r1: true, fire_r2: true }`.
2. `bit_zones_round_trip_and_sanitize_degenerate_rings_and_nan`: configures corrupted `end_pct = [0.70, f64::NAN, 0.20, 0.40]`, `blend_width = 5.0`, `combat_blend_ms = f64::INFINITY`, `radial_count = 9`, `bits = Some(1)`, runs `normalize()` + `save_to_path` / `load_from_path`, asserts finite ascending `[0.20, 0.40, 0.70, 1.00]`, clamped `blend_width <= 0.10`, `combat_blend_ms <= 60.0`, `radial_count == 4`, `bits == Some(2)` *(Review Focus #1)*.

- [ ] **Step 2: Run `profiles::tests` to confirm RED/GREEN status & update `profiles.rs` test coverage**

Run: `cargo test --manifest-path "d:\Web Project\Gamesir to DS5\ds5-connect\src-tauri\Cargo.toml" profiles::tests --color never`
Expected: Fails before any missing `profiles.rs` fix or verifies `Task 1` `sanitize_finite()` cleanly, then passes `100%`.

- [ ] **Step 3: Commit Task 2**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/profiles.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "test(profiles): verify Bit Zones legacy migration and boundary sanitization"
```

---

### Task 3: Engine Combat Wiring & Single-Pass `Gyro StickFusion` (`src-tauri/src/router.rs`)

**Files:**
- Modify: `src-tauri/src/router.rs`

**Interfaces:**
- Consumes: `CombatInputSignals`, `StickConfig::process_with_hardware_signals`, `eval_bit_zones_at_weight`, `StickHardwareFilterState::{ pre_bz(), pa_offset(), combat_zone_weight() }` from Task 1.
- Produces: Granular `CombatInputSignals` routing in live MCU batch & preview loops (keeping `Left Stick` `ads_active/fire_active = false`), single-pass `apply_right_gyro_fusion_with_mode` preserving stick center micro-gyro + `point_adjustment`, and unit tests.

- [ ] **Step 1: Write failing tests in `src-tauri/src/router.rs`**

Add 2 tests covering:
1. `combat_signals_route_bumper_turbo_steadily_and_isolate_left_stick`: simulates `R1` under `30 Hz Turbo` (`held_pressed = true`, pulsing `out_pressed`) + `L1` Tactical with `ads_l1 = false`, asserting `Right Stick` `combat_zone_blend == 1.0` smoothly on `R1`, `0.0` on `L1` Tactical alone, and `Left Stick` never triggers `point_adjustment` (`y_offset = 0.05 WhileFiring`) or freezes drift even while `R1`/`L1` are active (`Review Focus #4`).
2. `gyro_stick_fusion_uses_single_pass_bit_zones_without_micro_snap`: enables `Right Stick` `bit_zones` (`2-bit` / `14-12-10` rings) + `GyroOutputMode::StickFusion`; tests (a) stick centered `(128, 128)` + subtle `2.5 deg/s` gyro (`stick_dx = 0.003`) stays smooth `< 0.15` (`never 100%` blow-up, `sub-LSB` active under `low_latency`), and (b) deflected stick + gyro runs `eval_bit_zones_at_weight` once cleanly without double quantization (`Review Focus #5`).

- [ ] **Step 2: Run `router::tests` to confirm RED failure**

Run: `cargo test --manifest-path "d:\Web Project\Gamesir to DS5\ds5-connect\src-tauri\Cargo.toml" router::tests --color never`
Expected: FAIL against old `apply_right_gyro_fusion_with_mode` / missing signal routing.

- [ ] **Step 3: Wire `CombatInputSignals` & update `apply_right_gyro_fusion_with_mode` in `src-tauri/src/router.rs`**

- Build `CombatInputSignals { l1: last_l1_out.held_pressed, l2: last_l2_out.held_actuated, r1: last_r1_out.held_pressed, r2: last_r2_out.held_actuated }` via a shared helper in both the live MCU loop and disconnected preview loop.
- Call `left_cfg.process_with_hardware_signals(..., false, false, combat_signals, ...)` and `right_cfg.process_with_hardware_signals(..., ads_active, fire_active, combat_signals, ...)`.
- Update `apply_right_gyro_fusion_with_mode`: when `right_cfg.bit_zones.enabled`, read `(pre_x, pre_y) = filter.hardware.pre_bz()`, fuse gyro onto `(pre_x, pre_y)`, run `eval_bit_zones_at_weight(fx, fy, &right_cfg.bit_zones, filter.hardware.combat_zone_weight(), pre_x.hypot(pre_y) >= 1e-4)`, re-add `filter.hardware.pa_offset()`, update `out_norm_x/y`, `r_final`, `active_bit_depth`, and emit `sub-LSB` cleanly for `allow_bz_sub_lsb` or fine idle gyro (`stick_deflected == false && gyro_active`).

- [ ] **Step 4: Run full Rust test suite (`cargo test`) to confirm GREEN**

Run: `cargo test --manifest-path "d:\Web Project\Gamesir to DS5\ds5-connect\src-tauri\Cargo.toml" --color never`
Expected: All existing + 9 new unit tests PASS (`0` failed).

- [ ] **Step 5: Commit Task 3**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/router.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(engine): wire Bumper/Trigger Bit Zone combat signals and single-pass Gyro fusion"
```

---

### Task 4: TypeScript Types & `StickBitZonesPanel.vue` (`src/types.ts`, `src/components/StickBitZonesPanel.vue`)

**Files:**
- Modify: `src/types.ts`
- Create: `src/components/StickBitZonesPanel.vue`

**Interfaces:**
- Consumes: `StickConfig.bit_zones`, `StickOutput.{ active_bit_depth, combat_zone_blend }` serialized from Task 1–3.
- Produces: Complete TypeScript definitions (`BitZoneActivationMode`, `BitZoneInputMask`, `DirectionalBitMode`, `RadialBitZone`, `StickBitZoneLayer`, `StickBitZonesConfig`) and reusable theme-aware `StickBitZonesPanel.vue` (`props: { side, sideLabel, bitZones, output, lowLatencyEnabled, interactive }`, `emits: sync(immediate), copy-to-other, reset, notify(text, flashKey?)`).

- [ ] **Step 1: Extend `src/types.ts`**

Add matching snake_case TS types matching `dsp.rs` serde layout, add `bit_zones?: StickBitZonesConfig` on `StickConfig`, and `active_bit_depth?: number`, `combat_zone_blend?: number` on `StickOutput`.

- [ ] **Step 2: Create `src/components/StickBitZonesPanel.vue`**

Build cleanly using existing studio CSS variables (`--panel`, `--panel-2`, `--line`, `--ink`, `--muted`, `--coral`, `--ice`, `--ok`, `--scope-dish`, `--scope-grid`) and synchronous `localBz` mirror + `ValStepper` (`1-step` precision without stale revert!):
- **Header & Presets Bar**: Master enable toggle, `Copy R ↔ L`, `Reset`, plus side-aware curated preset chips (`Off`, Right: `Vortex 14/12/10 + ADS/Shoot Smooth`, `Mid/Long Beam Lock 14/10/8`, `Laser Aim FULL→10`; Left: `2-Bit Strafe L/R (70%)`, `4-Bit Tactical Strafe`).
- **ADS & Bumper/Trigger Combat Selector**: Quick layout pills (`L1 Scope + R1 Shoot`, `L2 Scope + R1 Shoot`, `L2 Scope + R2 Shoot`, `All L1/L2 + R1/R2`), explicit source toggles `[L1] [L2] [R1] [R2]`, Activation Mode selector (`ADS Only | Shooting | ADS or Shoot | ADS & Shoot`), `Transition Blend (0..60 ms)` `ValStepper`, live status pill (`COMBAT ACTIVE` vs `BASE LAYER`), and `Hipfire / Base` vs `ADS / Shooting` layer editor tabs.
- **Interactive Polar & Radial SVG Visualizer**: Concentric `Centre / Middle / Edge / Outer` rings with feather halos, 8 directional wedges with shaded `Straight part` corridor fan (`±X.X°`), live dot & vector arrow (`raw_norm` vs quantized `out_norm`), and telemetry (`Effective Bit`, `Sub-LSB / Byte-Lock`, `Zone Blend`).
- **Radial & Directional Controls**: Ring count `1..4`, Feather `0..10%`, per-ring Bits (`2..14`, `FULL`) & `End %`, 8 compass direction steppers (`Off`, `2..14`), `One by One` / `In Pairs` mode, and `Straight part 0..100%` (`±22.5 * pct`).

- [ ] **Step 3: Type-check frontend**

Run: `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npx.cmd vue-tsc --noEmit`
Expected: exit code `0`.

- [ ] **Step 4: Commit Task 4**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src/types.ts src/components/StickBitZonesPanel.vue
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(ui): add Bit Zones TypeScript models and StickBitZonesPanel visualizer"
```

---

### Task 5: Wire `App.vue`, Verify Multi-Theme UI & Live Runtime, Review & Build Release `.exe`

**Files:**
- Modify: `src/App.vue`

**Interfaces:**
- Consumes: `StickBitZonesPanel.vue`, `src/types.ts`, Task 1–3 backend pipeline.
- Produces: Integrated 5th Stick sub-tab `Bit Zones`, Response Curve shortcut badge, `isSameVisualTelemetry` bit-zone tracking, verified `.exe` + NSIS installer.

- [ ] **Step 1: Wire `StickBitZonesPanel` & defaults into `src/App.vue`**

1. Extend `stickSection` union to `"curve" | "filters" | "angle" | "bitzones" | "calibration"` and add a `Bit Zones` segmented button in the Stick section switcher cleanly alongside `Angle Correction` and `Firebird Calibration`.
2. Add `DEFAULT_BIT_ZONES()` helper hydrating missing `bit_zones` safely on old/custom objects before passing to `StickBitZonesPanel`, plus `copyBitZonesToOtherSide()` and `resetBitZones()`.
3. Add a compact clickable status pill near `Resolution / Bit` on `Response Curve` showing active `Bit Zones` (`e.g. 3R + Combat (L1/R1+L2/R2)` when enabled) that jumps straight to `stickSection = 'bitzones'`.
4. Extend `isSameVisualTelemetry` cleanly when `activeTab === 'sticks' && stickSection === 'bitzones'` to compare `active_bit_depth` and `combat_zone_blend` without idle GPU wakeups.

- [ ] **Step 2: Run full compile, test, and clippy suite**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"
npx.cmd vue-tsc --noEmit; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
npm.cmd run build; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --manifest-path src-tauri/Cargo.toml --color never; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo clippy --manifest-path src-tauri/Cargo.toml --lib --color never
```
Expected: All pass cleanly (`0` errors, `0` failed tests).

- [ ] **Step 3: Multi-Theme Headless Browser & Interactive `ValStepper` Verification**

Launch headless Edge CDP against `vite preview` across dark & light studio themes (`Obsidian Studio`, `Braun Atelier`, `Arctic Topbar`, `Swiss Paper`), verify `Bit Zones` sub-tab on both `Right Stick` (`Vortex 14/12/10 + ADS Smooth`, clicking `L1 Scope + R1 Shoot`, inspecting SVG & stepping `Combat Blend` / `Feather`) and `Left Stick` (`2-Bit Strafe 70%`), verify `overflowX === 0`, zero JS errors, and inspect all rendered PNG screenshots at high resolution.

- [ ] **Step 4: Commit Task 5**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src/App.vue
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(app): wire Bit Zones panel and Bumper/Trigger ADS integration into App.vue"
```

- [ ] **Step 5: Fresh Whole-Branch Final Review + Release Build (`tauri build`) & Smoke Check**

Execute whole-branch review (fresh `research` subagent on `pro` checking `docs/superpowers/specs/2027-01-01-bit-zones-ads-bumper-design.md`, this plan + `Review Focus` #1–#5, and full git diff from base), fix any Critical/Important findings via TDD, run `npx.cmd tauri build`, update root `DS Connect.exe`, record exact SHA-256 hashes & byte sizes, verify live `OpenProcess(0x002A)` returns `err=5`, run `cargo test -- --ignored` if physical controller available, and finish via `finishing-a-development-branch`.
