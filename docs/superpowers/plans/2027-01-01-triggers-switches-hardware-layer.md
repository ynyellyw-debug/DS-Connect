# Unified Hardware Layer: Triggers, Bumpers, Face Buttons, D-Pad & L3/R3 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Extend DS Connect's non-destructive upstream hardware conditioning and **Virtual 16-Bit / 8K** low-latency signal architecture to **Triggers (`L2`/`R2`)**, **Bumpers (`L1`/`R1`)**, **Right Face Buttons (`△/○/✕/□`)**, **Left D-Pad (`↑/↓/←/→`)**, and optional **`L3`/`R3` Clicks** while preserving all user game profile sliders cleanly.

**Architecture:** Global hardware trigger and digital switch settings live alongside `hardware_modules` on `ProfileStore` (`#[serde(default)]`) with strict finite sanitization. The engine thread runs upstream trigger conditioning (`TriggerConfig::process_with_hardware`) and a shared `12`-channel `DigitalSwitchState` matrix (`0 ms` rising edge on action buttons/D-Pad/Bumpers + Strict 4-Way D-Pad lock + optional `L3/R3` press guard) per genuine DualSense MCU frame prior to ViGEm `125 us` / edge-immediate submission, surfaced in `AnalogModulePanel.vue` under `Sticks | Triggers | Switches & D-Pad`.

**Tech Stack:** Rust (`ds5-connect/src-tauri`: `serde`, `hidapi`, `vigem-client`, `tauri v2`), Vue 3 + TypeScript (`ds5-connect/src`).

**Spec:** [2027-01-01-triggers-switches-hardware-layer-design.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-01-triggers-switches-hardware-layer-design.md)

## Global Constraints

- Legacy `TriggerConfig::process_dt(...)` MUST preserve `100%` bit-identical behavior relative to existing callers/tests (`RawBypass`, `low_latency: false`).
- `Opsi 1` default: `DualTriggerHardwareConfig::default()` initializes to `OemPotTrigger` and `HardwareSwitchConfig::default()` initializes to `OemSiliconeMembrane` (`dpad_strict_4way: false`, `l3_press_guard_ms: 0.0`, `r3_press_guard_ms: 0.0`), while profile `Pure Raw (0ms)` (`BumperConfig::stabilizer_enabled == false`) cleanly bypasses upstream bumper hold/chatter gating.
- Action buttons (`L1/R1`, `△/○/✕/□`, `D-Pad`) MUST NEVER incur `press_guard > 0` rising-edge delay (`0 ms` lag on first active MCU frame); `press_guard_ms` (`0..30 ms`) applies ONLY to `L3`/`R3`.
- `Create (0x1000)`, `Options (0x2000)`, `PS`, and `Touchpad` bits stay unmodified pass-through (`12`-channel switch matrix only).
- `TelemetryFrame.raw_buttons`, `raw_l2`, `raw_r2`, `BumperOutput.raw_pressed`, and `TriggerOutput.raw_norm` MUST ALWAYS record true unmodified hardware HID values prior to upstream conditioning.
- All IPC config structs MUST implement `#[serde(default)]` and `.sanitize_finite()` clamping; UI `ValStepper` / sliders MUST use synchronous local draft state (`localConfig`) so `@commit` never reverts stale props.
- `npx.cmd vue-tsc --noEmit && npm.cmd run build`, `cargo test`, `cargo clippy --lib`, multi-theme headless screenshot verification, and release `npx.cmd tauri build` MUST pass cleanly.

## Review Focus

1. **Trigger `RawBypass` vs Global `low_latency_8k_16bit: true`:** Selecting `RawBypass` on a trigger MUST skip ZOH pull phase lead, noise guard, `sub-LSB` diffusion, `spray_hold_ms`, and `post_release_chatter_ms` completely even while thumbstick `Virtual 16-Bit / 8K` is active (`OemPot`/`Hall`/`Custom` follow `low_latency_8k_16bit`). *(Pinned in Task 1)*
2. **Fast D-Pad Transitions Under `release_hold_ms > 0` (`← -> ↑` / `← -> →`):** Pressing a new D-Pad direction MUST cancel any active `release_hold_ms` lingering tail on other directions immediately (`0 ms` overlap and zero invalid opposing `L+R` hat encodings in both 4-way and 8-way modes). *(Pinned in Task 2)*
3. **`MouseClickTrigger` Binary Snap Under `Custom` Edits + Single-Stage Bounce Lockout:** Tweaking `post_release_chatter_ms` (`3.5 -> 5.0 ms`) sets `kind = "custom"` in UI while preserving `snap_binary: true`, and lockout triggers once after genuine release rather than double-gating across spray holds. *(Pinned in Task 1)*
4. **`Pure Raw (0ms)` Profile Exemption & Unmodified Raw UI Telemetry:** Disabling `BumperConfig::stabilizer_enabled` on `L1`/`R1` bypasses `OemSiliconeMembrane` `release_hold_ms`/`chatter_guard_ms` while `BumperOutput.raw_pressed` still mirrors true physical `(pkt.ds4_buttons & bit) != 0`. *(Pinned in Task 2 & Task 4)*
5. **USB Packet Burst `mid_report` Ordering & Zero Idle Wakeups:** Multi-packet USB batches apply the `12`-channel switch matrix to intermediate `mid_report` flushes (`Switch -> Bumper -> Trigger`), and `±1 LSB` idle ADC/PWM flicker wakes zero `60 Hz` WebView2 repaints. *(Pinned in Task 4)*

---

## File Structure

| File | Responsibility |
|---|---|
| `src-tauri/src/triggers.rs` | `TriggerModuleKind`, `TriggerPresetInfo`, `TriggerHardwareConfig`, `DualTriggerHardwareConfig`, `TriggerNoiseGuard`, `PhaseTriggerState`, sub-LSB trigger encoder, `TriggerConfig::process_with_hardware` |
| `src-tauri/src/bumpers.rs` | `SwitchModuleKind`, `SwitchPresetInfo`, `SwitchGroupConfig`, `HardwareSwitchConfig`, `DigitalSwitchState`, `HardwareSwitchStats`, `HardwareSwitchMatrix` (`12` channels + Strict 4-Way D-Pad lock) |
| `src-tauri/src/profiles.rs` | Persist/sanitize `hardware_triggers` & `hardware_switches` in `ProfileStore` with legacy JSON safety |
| `src-tauri/src/router.rs` | Cache hardware configs, execute switch matrix & trigger hardware DSP in live/sim loops + `mid_report`, add switch stats & trigger phase lead telemetry |
| `src-tauri/src/lib.rs` | Expose preset/config/reset Tauri commands, extend `StoreSnapshot`, avoid resetting stick/gyro filters during switch/trigger edits |
| `src/types.ts` | TypeScript interfaces matching new Rust hardware structs & telemetry fields |
| `src/components/AnalogModulePanel.vue` | Add `Sticks \| Triggers \| Switches & D-Pad` segmented views, transfer curve SVG, live switch matrix & counters using synchronous `localConfig` |
| `src/App.vue` | Wire new Tauri IPC handlers, fallback defaults, telemetry equality checks, and quick-jump hardware badges inside `Triggers` / `Bumpers` tabs |

---

### Task 1: Trigger Hardware Layer (`src-tauri/src/triggers.rs`)

**Files:**
- Modify: `src-tauri/src/triggers.rs`

**Interfaces:**
- Produces:
  - `pub enum TriggerModuleKind { OemPotTrigger, HallTrigger, MouseClickTrigger, RawBypass, Custom }`
  - `pub struct TriggerHardwareConfig` (fields: `kind`, `snap_binary: bool`, `linearity_bias`, `micro_stiction_comp`, `idle_noise_lsb`, `phase_lag_comp_ms`, `spray_hold_ms`, `post_release_chatter_ms`; methods `.sanitize_finite()`, `.from_preset(kind)`, `.raw_bypass()`)
  - `pub struct DualTriggerHardwareConfig { pub left: TriggerHardwareConfig, pub right: TriggerHardwareConfig }` (`Default` = `OemPotTrigger`, `.sanitize_finite()`)
  - `pub struct TriggerPresetInfo { pub kind: TriggerModuleKind, pub name: &'static str, pub architecture: &'static str, pub summary: &'static str, pub config: TriggerHardwareConfig }`
  - `pub fn builtin_trigger_presets() -> Vec<TriggerPresetInfo>`
  - `TriggerOutput::phase_lead_ms: f64` (`#[serde(default)]`)
  - `TriggerConfig::process_with_hardware(&self, raw: u8, state: &mut TriggerState, dt_ms: f64, hw: &TriggerHardwareConfig, low_latency: bool) -> TriggerOutput`

- [ ] **Step 1: Write failing tests in `src-tauri/src/triggers.rs`**

Add unit tests covering:
1. `trigger_raw_bypass_preserves_legacy_identity_even_with_low_latency`: verifies `RawBypass` with `low_latency: true` emits exact `0.0` `phase_lead_ms`, ignores ZOH/sub-LSB, and matches `process_dt(...)` bit-for-bit across `raw in 0..=255`.
2. `oem_pot_noise_guard_and_pull_only_phase_lead_without_release_overshoot`: verifies `OemPotTrigger` clamps resting `raw = 1` (`0.45 LSB` window) to `0.0`, tracks fast pull ramps with positive `phase_lead_ms`, zeroes phase velocity immediately on downward release (`dp < -0.008`), and preserves `Adaptive` Rapid Trigger reset with zero `spray_hold_ms` lag.
3. `mouse_click_snap_binary_preserved_under_custom_and_single_chatter_gate`: verifies `MouseClickTrigger` mutated to `Custom` (`snap_binary == true`, `post_release_chatter_ms = 5.0`) snaps `raw = 130` to `255`, blocks mechanical contact rebound `< 5.0 ms` post-release once, and allows intentional re-press past `5.0 ms`.
4. `hall_trigger_sub_lsb_diffusion_preserves_zero_and_255_locks`: verifies `HallTrigger` monotonic linearity and unidirectional sub-LSB encoder (`final_norm == 0 => out_u8 == 0`, `>= 0.999999 => 255`, intermediate continuous ramp emits `floor`/`ceil` dither smoothly).

- [ ] **Step 2: Run `triggers::tests` to confirm compilation fails (RED)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml triggers::tests --color never`
Expected: FAIL (`TriggerModuleKind`, `TriggerHardwareConfig`, `process_with_hardware` undefined).

- [ ] **Step 3: Implement Trigger hardware types, presets, filters, & `process_with_hardware` in `src-tauri/src/triggers.rs`**

Implement types per Spec §5.1 (`TriggerHardwareConfig::from_preset` constants verbatim, `.sanitize_finite()` using strict finite checks & clamps `[-0.25, 0.25]`, `[0.0, 0.25]`, `[0.0, 3.0]`, `[0.0, 2.0]`, `[0.0, 15.0]`, `[0.0, 20.0]`), `TriggerNoiseGuard`, `PhaseTriggerState` (pull-only lead capped `[0.0, 0.04]`, reset on `dp < -0.008` or `plateau > 20 ms`), `denormalize_u8_trigger_sub_lsb`, single-stage post-release chatter gate on pre-Turbo active release transitions, `TriggerOutput.raw_norm` preserved strictly as raw `raw as f64 / 255.0`, and `process_dt` delegating to `process_with_hardware(..., &TriggerHardwareConfig::raw_bypass(), false)`.

- [ ] **Step 4: Run `triggers::tests` to verify pass (GREEN)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml triggers::tests --color never`
Expected: PASS (all existing + 4 new tests pass, `0` failed).

- [ ] **Step 5: Commit Task 1**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/triggers.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(triggers): add upstream trigger hardware presets, phase lead, and sub-LSB diffusion"
```

---

### Task 2: Digital Switch Matrix & 4-Way D-Pad Engine (`src-tauri/src/bumpers.rs`)

**Files:**
- Modify: `src-tauri/src/bumpers.rs`

**Interfaces:**
- Produces:
  - `pub enum SwitchModuleKind { OemSiliconeMembrane, MicroswitchClicky, WornChatterGuard, RawBypass, Custom }`
  - `pub struct SwitchGroupConfig { pub kind: SwitchModuleKind, pub release_hold_ms: f64, pub chatter_guard_ms: f64 }` (`.from_preset`, `.raw_bypass`, `.sanitize_finite`)
  - `pub struct HardwareSwitchConfig { pub bumpers: SwitchGroupConfig, pub face: SwitchGroupConfig, pub dpad: SwitchGroupConfig, pub stick_clicks: SwitchGroupConfig, pub dpad_strict_4way: bool, pub l3_press_guard_ms: f64, pub r3_press_guard_ms: f64 }` (`Default` = `OemSiliconeMembrane`, `dpad_strict_4way: false`, `0.0` click guards; `.sanitize_finite`)
  - `pub struct SwitchPresetInfo { pub kind: SwitchModuleKind, pub name: &'static str, pub architecture: &'static str, pub summary: &'static str, pub config: SwitchGroupConfig }`
  - `pub fn builtin_switch_presets() -> Vec<SwitchPresetInfo>`
  - `pub struct HardwareSwitchStats { pub dropouts_bridged: u64, pub chatter_blocked: u64, pub dpad_diagonals_blocked: u64, pub stick_clicks_blocked: u64, pub conditioned_buttons: u16 }`
  - `pub struct HardwareSwitchMatrix` with `pub fn process_buttons(&mut self, raw_buttons: u16, cfg: &HardwareSwitchConfig, l1_bypass: bool, r1_bypass: bool, dt_ms: f64) -> (u16, HardwareSwitchStats)` & `pub fn reset_stats(&mut self)` & `pub fn reset_all(&mut self)`

- [ ] **Step 1: Write failing tests in `src-tauri/src/bumpers.rs`**

Add unit tests covering:
1. `switch_matrix_zero_delay_press_chords_and_chatter_lockout`: verifies `△ + ○ + □` fire on `sample 1` (`0 ms` lag), sustained hold bridges `2.5 ms` contact dropout under `OemSiliconeMembrane`, `4.0 ms` chatter guard blocks rapid double-click bounce without starving a sustained hold past `4.0 ms`, and `Options (0x2000)`/`Create (0x1000)` stay untouched.
2. `dpad_fast_direction_switch_cancels_release_hold_with_zero_overlap`: verifies `← (6)` -> immediate `→ (2)` or `↑ (0)` under `release_hold_ms: 8.0` cancels `←` tail immediately so output switches directly on tick 1 without opposing bits (`L+R`) or unwanted diagonal `7` in 8-way mode, and under `dpad_strict_4way: true` thumb tilt (`5 = DL` from `6 = L`) locks `6` and counts `dpad_diagonals_blocked == 1`.
3. `stick_click_r3_press_guard_and_bumper_pure_raw_override`: verifies `r3_press_guard_ms: 12.0` drops `< 10 ms` accidental right-stick spikes (`stick_clicks_blocked == 1`) while passing `>= 12 ms` real clicks cleanly and leaving `□/✕/○/△/L1/R1` at `0 ms`; verifies `l1_bypass: true` skips upstream `release_hold_ms` on `L1`.

- [ ] **Step 2: Run `bumpers::tests` to confirm compilation fails (RED)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml bumpers::tests --color never`
Expected: FAIL (`SwitchModuleKind`, `HardwareSwitchConfig`, `HardwareSwitchMatrix` not found).

- [ ] **Step 3: Implement Switch presets, `DigitalSwitchState`, & `HardwareSwitchMatrix` in `src-tauri/src/bumpers.rs`**

Reuse `DigitalSwitchState` across all `12` channels (`L1, R1, Square, Cross, Circle, Triangle, DPad U/R/D/L, L3, R3`), enforcing `press_guard_ms = 0.0` for non-click switches, rising-edge chatter counting, immediate cross-direction `release_hold` cancellation on new D-Pad direction presses in BOTH 4-way & 8-way modes, `dpad_strict_4way` locking (`Left > Right > Up > Down` initial tie-break), `l1_bypass` / `r1_bypass` support, and untouched `Create`/`Options`/`L2`/`R2` bits.

- [ ] **Step 4: Run `bumpers::tests` to verify pass (GREEN)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml bumpers::tests --color never`
Expected: PASS (all existing + 3 new tests pass, `0` failed).

- [ ] **Step 5: Commit Task 2**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/bumpers.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(bumpers): add 12-channel DigitalSwitchState matrix, 4-way D-Pad lock, and L3/R3 guard"
```

---

### Task 3: Persist Hardware Trigger & Switch Layers in `ProfileStore` (`src-tauri/src/profiles.rs`)

**Files:**
- Modify: `src-tauri/src/profiles.rs`

**Interfaces:**
- Consumes: `DualTriggerHardwareConfig` (`triggers.rs`), `HardwareSwitchConfig` (`bumpers.rs`).
- Produces: `ProfileStore::hardware_triggers`, `ProfileStore::hardware_switches` (`#[serde(default)]`, normalized in `ProfileStore::normalize()`).

- [ ] **Step 1: Write failing tests in `src-tauri/src/profiles.rs`**

Add tests checking:
1. `legacy_store_without_triggers_or_switches_defaults_to_opsi1_oem_presets`: deserializes JSON omitting `hardware_triggers` and `hardware_switches` -> asserts `OemPotTrigger` on `left`/`right` triggers and `OemSiliconeMembrane` (`dpad_strict_4way == false`, `r3_press_guard_ms == 0.0`) on switches.
2. `normalize_sanitizes_hardware_triggers_and_switches_non_finite`: injects `NaN`/`Infinity` and out-of-range clamps (`spray_hold_ms: 99.0`, `r3_press_guard_ms: -5.0`), runs `normalize()`, asserts finite sanitized bounds and JSON round-trip persistence.

- [ ] **Step 2: Run `profiles::tests` to confirm failure (RED)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml profiles::tests --color never`
Expected: FAIL (`no field hardware_triggers on ProfileStore`).

- [ ] **Step 3: Wire fields + `.sanitize_finite()` in `src-tauri/src/profiles.rs`**

Add `#[serde(default)] pub hardware_triggers: DualTriggerHardwareConfig` and `#[serde(default)] pub hardware_switches: HardwareSwitchConfig` to `ProfileStore` and sanitize them inside `ProfileStore::normalize()`.

- [ ] **Step 4: Run `profiles::tests` to verify pass (GREEN)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml profiles::tests --color never`
Expected: PASS.

- [ ] **Step 5: Commit Task 3**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/profiles.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(profiles): persist hardware_triggers and hardware_switches safely"
```

---

### Task 4: Engine Wiring, Burst Flush & Tauri IPC Commands (`src-tauri/src/router.rs`, `src-tauri/src/lib.rs`)

**Files:**
- Modify: `src-tauri/src/router.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: `triggers::*`, `bumpers::HardwareSwitchMatrix`, `bumpers::HardwareSwitchStats`, `ProfileStore`.
- Produces:
  - `RouterState::switch_stats_reset_req: bool`, `TelemetryFrame::hardware_switch_stats: HardwareSwitchStats`, `TelemetryFrame::left_trigger_phase_lead_ms: f64`, `TelemetryFrame::right_trigger_phase_lead_ms: f64`
  - `StoreSnapshot` extended with `hardware_triggers`, `hardware_switches`
  - Tauri commands: `list_trigger_modules`, `list_switch_modules`, `update_hardware_triggers`, `update_hardware_switches`, `reset_hardware_switch_stats`

- [ ] **Step 1: Write failing tests in `src-tauri/src/router.rs` & `src-tauri/src/lib.rs`**

Add tests covering:
1. (`router.rs`) `switch_matrix_preserves_raw_bumper_telemetry_and_pure_raw_override`: verifies `pkt.ds4_buttons` through `HardwareSwitchMatrix` keeps `raw_pressed` equal to physical bit while `BumperState` uses conditioned state (`l1_bypass = !left_bump_cfg.stabilizer_enabled` preserves `Pure Raw (0ms)`).
2. (`router.rs`) `ui_significant_change_tracks_conditioned_buttons_without_idle_wakeup`: verifies `UiEmitSig` fires when `conditioned_buttons` changes (e.g. `r3` slip guard or chatter suppression) while remaining quiet (`false`) under `±1 LSB` idle stick/trigger PWM noise.
3. (`lib.rs`) `builtin_trigger_and_switch_presets_match_spec_and_preserve_filters`: verifies `list_trigger_modules().len() == 4`, `list_switch_modules().len() == 4`, `update_hardware_triggers` & `update_hardware_switches` clamp `NaN` cleanly and do NOT set `reset_filter_req = true` on `Stick` / `Gyro` filters.

- [ ] **Step 2: Run tests to verify failure (RED)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml --color never`
Expected: FAIL (missing `hardware_switch_stats` / command functions).

- [ ] **Step 3: Wire engine loop in `router.rs` & IPC handlers in `lib.rs`**

1. In `router.rs`:
   - Add `hardware_switch_stats: HardwareSwitchStats` and `left_trigger_phase_lead_ms` / `right_trigger_phase_lead_ms` to `TelemetryFrame`, plus `conditioned_buttons` inside `UiEmitSig` (`ui_significant_change` checks `p.conditioned_buttons != next.conditioned_buttons`).
   - Instantiate `let mut switch_matrix = HardwareSwitchMatrix::default();` in `spawn_engine_thread`, cache `cached_hw_triggers` & `cached_hw_switches` on `config_revision` change, and handle `switch_stats_reset_req`.
   - Inside genuine MCU loop AND disconnected preview loop: run `let (sw_btns, sw_stats) = switch_matrix.process_buttons(pkt.ds4_buttons, &cached_hw_switches, !left_bump_cfg.stabilizer_enabled, !right_bump_cfg.stabilizer_enabled, sample_dt_ms);`. Feed `l1_raw_phys = (pkt.ds4_buttons & 0x0100) != 0` as raw UI telemetry while driving `l1_state.process((sw_btns & 0x0100) != 0, ...)` (so `BumperOutput.raw_pressed = l1_raw_phys` when `l1_bypass` or physical pin matches!). Feed `pkt.l2` / `pkt.r2` into `process_with_hardware(..., &cached_hw_triggers.left/right, cached_hw_mods.low_latency_8k_16bit)`. Use `sw_btns` in BOTH `mid_report` flush and final `DS4Report`! Preserve `TelemetryFrame.raw_buttons = input.ds4_buttons` unmodified.
2. In `lib.rs`:
   - Update `StoreSnapshot`, clear accidental `guard.reset_filter_req = true` from `update_hardware_modules` (only hardware-reset on Stick calibration/reset actions!), add & register `list_trigger_modules`, `list_switch_modules`, `update_hardware_triggers`, `update_hardware_switches`, `reset_hardware_switch_stats`.

- [ ] **Step 4: Run `cargo test` & `cargo clippy --lib` (GREEN)**

Run: `cargo test --manifest-path ds5-connect/src-tauri/Cargo.toml --color never; if ($LASTEXITCODE -eq 0) { cargo clippy --manifest-path ds5-connect/src-tauri/Cargo.toml --lib --color never }`
Expected: PASS (`0` failures, `0` clippy errors).

- [ ] **Step 5: Commit Task 4**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src-tauri/src/router.rs src-tauri/src/lib.rs
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(engine,ipc): wire trigger and switch hardware layers into engine and Tauri commands"
```

---

### Task 5: TypeScript Contracts & Unified Hardware Panel (`src/types.ts`, `src/components/AnalogModulePanel.vue`)

**Files:**
- Modify: `src/types.ts`
- Modify: `src/components/AnalogModulePanel.vue`

**Interfaces:**
- Consumes: `list_trigger_modules`, `list_switch_modules`, `update_hardware_triggers`, `update_hardware_switches`, `reset_hardware_switch_stats` from Task 4.
- Produces: TypeScript contracts (`TriggerModuleKind`, `TriggerHardwareConfig`, `DualTriggerHardwareConfig`, `TriggerPresetInfo`, `SwitchModuleKind`, `SwitchGroupConfig`, `HardwareSwitchConfig`, `SwitchPresetInfo`, `HardwareSwitchStats`) and `AnalogModulePanel.vue` 3-tab sub-view (`Sticks | Triggers | Switches & D-Pad`).

- [ ] **Step 1: Update `src/types.ts`**

Add exact TypeScript interfaces matching Rust serde snake_case fields (`TriggerModuleKind`, `TriggerHardwareConfig`, `DualTriggerHardwareConfig`, `TriggerPresetInfo`, `SwitchModuleKind`, `SwitchGroupConfig`, `HardwareSwitchConfig`, `SwitchPresetInfo`, `HardwareSwitchStats`) and extend `TriggerOutput` (`phase_lead_ms?`), `ProfileStoreSnapshot` (`hardware_triggers?`, `hardware_switches?`), and `TelemetryFrame` (`hardware_switch_stats?`, `left_trigger_phase_lead_ms?`, `right_trigger_phase_lead_ms?`).

- [ ] **Step 2: Expand `src/components/AnalogModulePanel.vue` with `Sticks | Triggers | Switches & D-Pad` tabs**

Keeping exact studio CSS variables and synchronous `localConfig` + `commit*` state (avoiding `ValStepper` revert bugs!):
- Top `.seg-group` channel bar: `Analog Sticks (L / R)` | `Triggers (L2 / R2)` | `Switches & D-Pad` (accepting optional `initialSubTab?: "sticks" | "triggers" | "switches"` prop so `App.vue` quick-badges jump directly to the requested sub-view).
- **`Triggers` view:** `L2 / R2` selector + `Copy R2 → L2`, Trigger preset cards (`OEM Pot`, `Hall Trigger`, `Mouse-Click`, `Raw Bypass`, `Custom`), 1-step precision `ValStepper` + `<input type="range">` for all trigger fields (`snap_binary` toggle/indicator, `linearity_bias`, `micro_stiction_comp`, `idle_noise_lsb`, `phase_lag_comp_ms`, `spray_hold_ms`, `post_release_chatter_ms`), 4-cell telemetry (`Active Module`, `ADC 8-Bit → Virtual 16-Bit (0..65535)` from `out_norm`, `ZOH Phase Lead · ViGEm`, `Guard & Hold`), and live Trigger Transfer SVG (`Phi_t + stiction` curve + live dot).
- **`Switches & D-Pad` view:** per-group preset selectors (`Bumpers L1/R1`, `Face △○✕□`, `D-Pad ↑↓←→`, `Stick Clicks L3/R3`), prominent **`Strict 4-Way D-Pad Lock`** toggle, dedicated **`L3` & `R3` Accidental Click Guard (`0..30 ms`)** sliders, live 12-button raw HID vs conditioned output badge matrix, and stats bar (`Dropouts Bridged`, `Chatter Blocked`, `Diagonals Blocked`, `R3/L3 Blocked` + `Reset Stats` button).

- [ ] **Step 3: Type-check frontend**

Run: `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npx.cmd vue-tsc --noEmit`
Expected: exit code `0`.

- [ ] **Step 4: Commit Task 5**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src/types.ts src/components/AnalogModulePanel.vue
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(ui): extend AnalogModulePanel with Triggers and Switches/D-Pad tabs"
```

---

### Task 6: Wire `App.vue`, Verify Visual Themes + Live Controller, Review Whole Branch, & Rebuild Executables

**Files:**
- Modify: `src/App.vue`

**Interfaces:**
- Consumes: `AnalogModulePanel.vue` props/emits, `src/types.ts`, Task 4 IPC commands.
- Produces: Integrated Hardware channel, quick badges in `Triggers` and `Bumpers` tabs, verified `.exe` + NSIS setup binaries.

- [ ] **Step 1: Wire trigger/switch hardware props, throttled IPC handlers, `isSameVisualTelemetry`, & quick badges in `src/App.vue`**

1. Fetch `list_trigger_modules` and `list_switch_modules` on mount cleanly with fallbacks (`DEFAULT_HARDWARE_TRIGGERS`, `DEFAULT_HARDWARE_SWITCHES`).
2. Add coalesced sequential sync handlers `syncHardwareTriggers` and `syncHardwareSwitches` (mutating ONLY `store.value.hardware_triggers` / `store.value.hardware_switches` with sequence guard + `flushDiskSave` flush), plus `resetHardwareSwitchStats`.
3. Update `isSameVisualTelemetry` to compare `hardware_switch_stats?.conditioned_buttons` / counters when `activeTab === 'modules'` cleanly without waking idle paints.
4. Add compact clickable `HW Layer` pills at the top of `Triggers` and `Bumpers` workspace cards jumping straight to `activeTab = 'modules'` (`initialSubTab` prop optional -> `"triggers"` or `"switches"`).

- [ ] **Step 2: Run full compile, test, clippy, and live attached DualSense check**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"
npx.cmd vue-tsc --noEmit; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
npm.cmd run build; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --manifest-path src-tauri/Cargo.toml --color never; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo clippy --manifest-path src-tauri/Cargo.toml --lib --color never
```
Expected: All pass cleanly (`0` errors, `0` failed tests).

- [ ] **Step 3: Interactive Headless Multi-Theme Verification (`Sticks`, `Triggers`, `Switches` + `ValStepper`)**

Capture screenshots across dark & light studio themes (`Obsidian Studio`, `Braun Atelier`, `Arctic Topbar`, `Swiss Paper`) switching between `Triggers` & `Switches & D-Pad`, verify `ValStepper` clicks persist cleanly without revert, and confirm `overflowX === 0`.

- [ ] **Step 4: Commit Task 6**

```powershell
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" add src/App.vue
git -C "d:\Web Project\Gamesir to DS5\ds5-connect" commit -m "feat(app): wire hardware triggers, switches, and D-Pad lock into App.vue"
```

- [ ] **Step 5: Fresh Whole-Branch Final Review + Release `.exe` / Installer Build (`tauri build`) & `OpenProcess` Verification**

Dispatch one fresh whole-branch reviewer (`pro`), resolve any Critical/Important findings via TDD, run `npx.cmd tauri build`, update root `DS Connect.exe`, record exact SHA-256 hashes & byte sizes, verify live window + `OpenProcess` injection denial (`err=5`), run live DualSense `-- --ignored` tests if attached, and finish branch workflow.
