# Unified Hardware Layer: Triggers (L2/R2), Bumpers (L1/R1), Face Buttons, D-Pad & L3/R3 Design

**Date:** 2027-01-01  
**Project:** DS Connect (`ds5-connect`)  
**Builds On:** [Analog Module Hardware Layer & Virtual 16-Bit / 8K Low-Latency Pipeline](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-01-analog-module-sensor-dsp-design.md)  
**Goal:** Extend DS Connect's non-destructive upstream hardware conditioning and low-latency signal architecture to **Triggers (`L2` / `R2`)**, **Bumpers (`L1` / `R1`)**, **Right Face Buttons (`△`, `○`, `✕`, `□`)**, **Left D-Pad (`↑`, `↓`, `←`, `→`)**, and optional **Stick Clicks (`L3` / `R3`)**—keeping ADS/Fire signals rock-solid for Rotational Aim Assist and recoil tracking without mutating any user game profile sliders (`profiles.json`).

---

## 1. Intent & Engineering Rationale

On DualSense controllers (`VID 0x054C / PID 0x0CE6 & 0x0DF2`), aim consistency and Rotational Aim Assist stability depend on more than the right and left thumbsticks alone:

1. **Triggers (`L2` / `R2`) drive `ads_active` and `fire_active`:**
   - Factory DualSense `L2`/`R2` triggers use geared rotary potentiometers prone to low-end gear backlash, `±1 LSB` wiper noise during feather holds, and USB polling quantization (`1.0 ms` intervals at `1000 Hz`). Aftermarket mods (Hall/magnetic trigger kits or tactile microswitch mouse-click triggers) have completely different response curves and contact bounce characteristics.
   - Mid-spray wiper flutter or contact drop momentarily clears `ads_active` / `fire_active`, which interrupts `AA Boost`, `Point Adjustment`, and `Gyro` gating at critical duel frames.
2. **Bumpers (`L1` / `R1`) & Right Face Buttons (`△`, `○`, `✕`, `□`):**
   - Stock conductive silicone membrane domes and aging tactile microswitches experience two opposite failure modes: brief mid-hold dropouts (`2–6 ms`, breaking hold-to-crouch / ADS / sprint / slide transitions) and mechanical release contact rebound (*double-clicks*).
   - Adding a press delay (`> 0 ms`) to fix bounce makes movement feel heavy; therefore, hardware switch conditioning MUST enforce **strict `0 ms` rising-edge latency** while suppressing post-release chatter and bridging micro-dropouts.
3. **Left D-Pad (`↑`, `↓`, `←`, `→`):**
   - DualSense uses a single monolithic rocker pivot. Pushing Left/Right or Up/Down slightly off-axis during combat frequently bleeds into an unintended diagonal (`hat ∈ {1, 3, 5, 7}`), misfiring heals/pings/weapon swaps.
4. **Stick Clicks (`L3` / `R3`):**
   - `R3` sits directly beneath the aiming thumb. High-tension tracking flicks routinely exert brief unintentional downward pressure spikes (`< 10 ms`), firing accidental melee/crouch that jerks the reticle off target and drops Aim Assist. Allowing an optional micro press-guard **exclusively on `L3` / `R3`** stops accidental combat slips while leaving `△/○/✕/□`, `L1/R1`, and `D-Pad` at **`0 ms` instant response**.

---

## 2. Approaches Considered & Chosen Design

1. **Approach A — Unified Upstream Hardware Layer *(Selected by User)***:
   - Store trigger hardware presets (`DualTriggerHardwareConfig`) and digital switch/D-Pad conditioning (`HardwareSwitchConfig`) globally in `ProfileStore` (`#[serde(default)]`) alongside `hardware_modules`.
   - Execute sensor linearization, noise pre-gating, directional ZOH trigger lead, `sub-LSB` trigger diffusion, `0 ms` instant rising-edge switch de-bouncing, `Strict 4-Way D-Pad Lock`, and optional `L3/R3` accidental press guard **strictly upstream** of user profile `TriggerConfig` / `BumperConfig` settings and ViGEm submission.
   - Expose controls under the single existing **Hardware → Analog & Switch Modules** panel via a clean `Sticks | Triggers | Switches` switcher—zero new sidebar clutter and zero bloated per-button remappers/turbos.
   - **Why selected:** Minimal latency path, preserves shared game profiles unchanged, directly protects Aim Assist / recoil signals (`ads_active`, `fire_active`, strafe/crouch, accidental `R3`), and keeps RAM/CPU footprint minimal.
2. **Approach B — Full Per-Button Inputs Tab (Turbo + Remap + Profiles):**
   - Rejected: duplicates trigger/bumper Turbo systems already in `Inputs`, adds bloat, risks competitive instability via per-button auto-fire timing jitter, and blurs hardware compensation vs gameplay macros.

---

## 3. Goals, Non-Goals & Anti-Goals

### Goals
- Support independent **`L2`** and **`R2`** hardware sensor presets (`oem_pot_trigger`, `hall_trigger`, `mouse_click_trigger`, `raw_bypass`, `custom`) + shared **`Virtual 16-Bit / 8K Feel`** pipeline (`low_latency_8k_16bit`).
- Extend **Virtual 16-Bit (`f64` precision + `sub-LSB` temporal diffusion + directional ZOH phase lead)** to analog Triggers (`L2/R2`) while keeping Hair Trigger / Rapid Trigger (`Adaptive`) actuation/reset razor-sharp.
- Protect **`L1/R1` Bumpers**, **`△/○/✕/□` Face Buttons**, **`↑/↓/←/→` D-Pad**, and **`L3/R3`** with a shared `12`-channel `DigitalSwitchState` engine enforcing **`0 ms` press latency** on action buttons/D-Pad/bumpers, switch hardware presets (`oem_silicone_membrane`, `microswitch_clicky`, `worn_chatter_guard`, `raw_bypass`, `custom`), post-release chatter guard, and anti-drop hold.
- Provide **`Strict 4-Way D-Pad Lock`** eliminating single-pivot accidental diagonals cleanly.
- Provide an optional **`Accidental Click Guard` (`0..30 ms`)** isolated exclusively to **`L3`** and **`R3`**.
- Honor profile-level **`Pure Raw (0 ms)`** (`BumperConfig::stabilizer_enabled == false`) by cleanly bypassing upstream bumper hold/chatter conditioning on that channel, while `raw_bypass` / `low_latency: false` restores `100%` bit-identical legacy passthrough.

### Non-Goals & Anti-Goals
- **No press delay (`press_guard > 0`) on `L1/R1`, `△/○/✕/□`, or `D-Pad`:** Rising edges MUST submit on the first MCU frame (`0 ms` lag).
- **No trigger release lag:** `PhaseTriggerState` ONLY leads on committed pull acceleration (`dp > 0`) and immediately zeroes velocity on release (`dp < -0.008`)—never slowing down `Adaptive` Rapid Trigger resets.
- **No hidden mutation of `MiniDualSenseMonitor` raw state or `profiles.json` sliders:** `TelemetryFrame.raw_buttons`, `raw_l2`, `raw_r2`, `BumperOutput.raw_pressed`, and `TriggerOutput.raw_norm` MUST ALWAYS record true unmodified physical HID values prior to upstream hardware conditioning; profile configs (`left_trigger`, `right_trigger`, `left_bumper`, `right_bumper`) stay untouched.
- **No remap or per-face-button Turbo macros** in this layer.

---

## 4. Constraints & Bitwise Mapping

- **DualSense HID & ViGEm DS4 Button Layout (verified in [ds5Buttons.ts](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/src/ds5Buttons.ts) & [dualsense.rs](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/src-tauri/src/dualsense.rs)):**
  - `ds4_buttons & 0x000F`: 4-bit D-Pad Hat (`0=U, 1=UR, 2=R, 3=DR, 4=D, 5=DL, 6=L, 7=UL, 8=Neutral`)
  - `0x0010`: Square (`□`), `0x0020`: Cross (`✕`), `0x0040`: Circle (`○`), `0x0080`: Triangle (`△`)
  - `0x0100`: `L1`, `0x0200`: `R1`
  - `0x0400`: `L2` digital flag, `0x0800`: `R2` digital flag (owned downstream by `apply_triggers`)
  - `0x1000`: Create/Share, `0x2000`: Options (untouched pass-through)
  - `0x4000`: `L3`, `0x8000`: `R3`
- **Genuine MCU Timing:** All `NoiseGuard`, `PhaseTriggerState`, and `DigitalSwitchState` timers advance ONLY on non-duplicate DualSense MCU samples (`!is_duplicate_mcu_sample`) using crystal `sample_dt` / `sample_dt_ms`, and run across batched multi-packet loops identically to Sticks (including `mid_report` flushes inside USB packet bursts).

---

## 5. Mathematical Model & Signal Architecture

### 5.1 Triggers (`L2` / `R2`) Hardware Conditioning (`triggers.rs`)

#### Data Structures
```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TriggerModuleKind {
    OemPotTrigger,
    HallTrigger,
    MouseClickTrigger,
    RawBypass,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TriggerHardwareConfig {
    pub kind: TriggerModuleKind,
    /// When true, acts as digital snap at 50% threshold (e.g. Omron/Kailh Mouse-Click Trigger Mod), preserved across Custom edits.
    pub snap_binary: bool,
    /// [-0.25, 0.25] Cubic linearity shaping upstream of user trigger deadzone/curve.
    pub linearity_bias: f64,
    /// [0.0, 0.25] Initial mechanical/spring breakaway taper across (tau_n, 0.14).
    pub micro_stiction_comp: f64,
    /// [0.0, 3.0] Wiper/IC jitter suppression window in 8-bit LSB.
    pub idle_noise_lsb: f64,
    /// [0.0, 2.0] Physical sensor lag compensation in ms (pull-direction ZOH lead).
    pub phase_lag_comp_ms: f64,
    /// [0.0, 15.0] Upstream anti-drop hold (ms) protecting ADS/Fire spray holds (bypassed in Adaptive mode).
    pub spray_hold_ms: f64,
    /// [0.0, 20.0] Single-stage post-release bounce guard (ms) blocking contact chatter on microswitch mods.
    pub post_release_chatter_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DualTriggerHardwareConfig {
    pub left: TriggerHardwareConfig,
    pub right: TriggerHardwareConfig,
}
```

#### Preset Table (`builtin_trigger_presets`)
| Kind | `snap_binary` | `linearity_bias` | `micro_stiction_comp` | `idle_noise_lsb` | `phase_lag_comp_ms` | `spray_hold_ms` | `post_release_chatter_ms` | Rationale |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `OemPotTrigger` | `false` | `0.00` | `0.03` | `0.45` | `0.35` | `4.0` | `2.0` | Default DS5 Ori trigger: clears gear backlash & ±0.45 LSB flutter, bridges 4ms mid-spray drops |
| `HallTrigger` | `false` | `+0.08` | `0.02` | `0.15` | `0.25` | `3.0` | `0.0` | Lifts early magnetic S-curve lag, near-zero noise floor |
| `MouseClickTrigger` | `true` | `0.00` | `0.00` | `0.00` | `0.00` | `0.0` | `3.5` | Tactile clicky binary snap (protected by single-stage 3.5ms leaf-spring chatter guard) |
| `RawBypass` | `false` | `0.00` | `0.00` | `0.00` | `0.00` | `0.0` | `0.0` | Strict 1:1 bypass (skips noise guard, curve shaping, ZOH phase lead, sub-LSB diffusion, & spray/chatter holds regardless of `low_latency_8k_16bit`) |

*Confirmed User Decision & Builder Calls:*
- **User Decision (Opsi 1):** `DualTriggerHardwareConfig::default()` initializes both `left` and `right` to `OemPotTrigger` so stock DualSense controllers get active wiper/spray protection out of the box without mutating profile sliders (`TriggerConfig::process_dt` keeps calling `process_with_hardware(..., &TriggerHardwareConfig::raw_bypass(), false)` so existing tests stay unchanged).
- **Builder Call (`RawBypass`):** `TriggerModuleKind::RawBypass` explicitly short-circuits the shared `low_latency_8k_16bit` ZOH lead and sub-LSB diffusion so "RawBypass" guarantees strict 1:1 passthrough, while `OemPotTrigger`, `HallTrigger`, and `Custom` consume `low_latency_8k_16bit`.

#### Signal Pipeline Order (`TriggerConfig::process_with_hardware`)
Given raw unmodified `raw: u8` (`raw_norm = raw as f64 / 255.0`), `dt_ms: f64`, `hw: &TriggerHardwareConfig`, `low_latency: bool`:
1. If `hw.kind == TriggerModuleKind::RawBypass`: skip Steps 2–5 & 7, evaluate downstream `TriggerConfig` directly (`raw_norm` untouched, `sub_lsb` off, `phase_lead_ms = 0.0`).
2. **Unidirectional Noise Guard (`TriggerNoiseGuard`):**
   - Suppresses minor wiper flicker (`window = hw.idle_noise_lsb.clamp(0.0, 3.0) / 255.0`): updates `anchor` immediately if motion exceeds `window`, while locking `p0 <= window` cleanly to `0.0` so resting finger weight near rest never leaks `ADS`/`Fire`. Note `TriggerOutput.raw_norm` ALWAYS preserves the unmodified input `raw as f64 / 255.0`.
3. **Optional Binary Microswitch Snap (`hw.snap_binary == true`):**
   - Converts microswitch input (`p >= 0.5 ? 1.0 : 0.0`), preserving snap behavior even when the user edits `post_release_chatter_ms` into `Custom`. When `snap_binary == true`, skip Step 4 analog curve shaping and Step 7 sub-LSB analog diffusion.
4. **Monotonic Linearity + Breakaway Lift:**
   - For `p > 0.0`:
     $$\Phi_t(p; k) = \operatorname{clamp}\big(p + k \cdot p \cdot (1 - p^2),\; 0,\; 1\big), \quad k \in [-0.25, 0.25]$$
   - Tapered stiction boost $g_{\text{stic}} = 1 + s \cdot m_1 \cdot (1 - u)^2$ across $p \in (\tau_n, 0.14)$, where $\tau_n = \max(0.004, w_{\text{noise}})$ and $u = (p - \tau_n) / (0.14 - \tau_n)$. Note: $p = 0 \implies 0$ and $p = 1 \implies 1$ strictly.
5. **Pull-Only ZOH Phase Lead (`PhaseTriggerState`):**
   - Tracks `dt_ema` over genuine MCU steps (`tau = 16 ms`). When `low_latency == true && !hw.snap_binary`:
     $$\Delta t_{\text{comp}} = \operatorname{clamp}\big((\Delta t_{\text{ema}} - 0.000125) \cdot 0.5 + \frac{\text{phase\_lag\_comp\_ms}}{1000},\; 0,\; 0.0025\big)$$
   - `vel_ema` only advances output when `dp > 0` across `dir_steps >= 2` committed forward ticks:
     $$p_{\text{lead}} = \operatorname{clamp}(p + \operatorname{clamp}(\dot{p}_{\text{ema}} \cdot \Delta t_{\text{comp}},\; 0.0,\; 0.04),\; 0,\; 1)$$
   - On any release movement (`dp < -0.008` or plateau idle `> 20 ms`), `vel_ema = 0.0` and `dir_steps = 0` immediately—**0.0 release overshoot and 0 ms delay on Rapid Trigger resets**.
6. **Downstream `TriggerConfig` Evaluation & Single-Stage Bounce Guard:**
   - Pass conditioned `p_cond` (`0.0..1.0`) cleanly into user `deadzone`, `curve_mode`, `hair_mode` (`Off` / `Fixed` / `Adaptive`), `min_pulse_ms`, `effective_release_hold_ms`, and `Turbo`.
   - `effective_release_hold_ms`: if `self.hair_mode == HairTriggerMode::Adaptive`, keep `0.0` (never delay Rapid Trigger!); otherwise `self.release_hold_ms.max(hw.spray_hold_ms)`.
   - **Single-stage post-release chatter guard:** Only in one place—after active trigger engagement (pre-Turbo `out_norm`) transitions from active (`> 0.0`) back down to `0.0` (`min_pulse_ms` and `effective_release_hold_ms` finished), latch `post_release_chatter_remaining = hw.post_release_chatter_ms`. Any contact bounce re-triggering within that window is blocked cleanly without double-gating; Turbo square-wave off cycles do not trigger chatter lockout.
7. **Continuous Sub-LSB Diffusion (`TriggerOutput`):**
   - When `low_latency == true && !hw.snap_binary` and output is in continuous analog motion (`0.002 < final_norm < 0.998` and active velocity), compute `out_u8 = denormalize_u8_trigger_sub_lsb(final_norm, &mut state.sub_lsb_rem)` using asymmetric bounds `[0, 255]` (`rem` bounded in `[-0.49, 0.49]`; `final_norm <= 1e-6 => rem = 0, u8 = 0`; `final_norm >= 0.999999 => rem = 0, u8 = 255`).
   - Add `#[serde(default)] pub phase_lead_ms: f64` telemetry field to `TriggerOutput` (or `TelemetryFrame`), keeping `TriggerOutput.raw_norm` equal to unmodified `(raw as f64 / 255.0)`.

---

### 5.2 Digital Switches (`L1/R1`, `△/○/✕/□`, `D-Pad ↑/↓/←/→`, `L3/R3`) (`bumpers.rs`)

Because Bumpers (`L1/R1` = 2), Face Buttons (`□/✕/○/△` = 4), D-Pad (`↑/→/↓/←` = 4), and Stick Clicks (`L3/R3` = 2) are binary contact switches sharing identical electrical physics, **one shared helper `DigitalSwitchState` handles all `12` channels** (`Create 0x1000`, `Options 0x2000`, `PS`, and `Touchpad` stay unmodified pass-through).

#### Data Structures
```rust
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

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct HardwareSwitchConfig {
    pub bumpers: SwitchGroupConfig,
    pub face: SwitchGroupConfig,
    pub dpad: SwitchGroupConfig,
    pub stick_clicks: SwitchGroupConfig,
    /// Single-pivot DualSense D-Pad Strict 4-Way Cardinal Priority Lock.
    pub dpad_strict_4way: bool,
    /// [0.0, 30.0] Optional accidental press guard EXCLUSIVELY for L3 & R3 thumbstick clicks.
    pub l3_press_guard_ms: f64,
    pub r3_press_guard_ms: f64,
}
```

#### Preset Table (`builtin_switch_presets`)
| Kind | `release_hold_ms` | `chatter_guard_ms` | Press Delay (`L1/R1/Face/D-Pad`) | Use Case |
|---|---:|---:|---:|---|
| `OemSiliconeMembrane` | `3.0` | `4.0` | **`0.0 ms`** | Default stock DualSense conductive rubber dome protection |
| `MicroswitchClicky` | `0.0` | `3.5` | **`0.0 ms`** | Kailh/Omron mouse-click mod (`0 ms` tap+release, leaf bounce blocker) |
| `WornChatterGuard` | `8.0` | `12.0` | **`0.0 ms`** | Aging/oxidized pads causing mid-hold drops or double-clicks |
| `RawBypass` | `0.0` | `0.0` | **`0.0 ms`** | Bit-identical 1:1 passthrough |

*(Builder decision / default:* `HardwareSwitchConfig::default()` starts with `OemSiliconeMembrane` across groups, `dpad_strict_4way: false`, `l3_press_guard_ms: 0.0`, `r3_press_guard_ms: 0.0`, preserving casual/fighting diagonals and stock R3 click timing by default while allowing 1-click tightening).*

#### Shared State Machine (`DigitalSwitchState::step(raw, press_guard_ms, release_hold_ms, chatter_guard_ms, dt_ms)`)
- **Action Buttons (`press_guard_ms == 0.0` enforced on `L1/R1/Face/D-Pad`):**
  1. If currently `false` (`!in_chatter_guard`) and `raw == true`: **flip `output = true` on sample 1 (`0 ms` latency!)**.
  2. If `in_chatter_guard` (`post_release_ms < chatter_guard_ms`) and `raw == true`: suppress rebound and increment `chatter_blocked` **once per blocked contact bounce pulse** (transition `prev_raw: false -> true`, avoiding counting every poll frame while held inside guard). Notice: wait—if user holds continuously past `chatter_guard_ms`, once timer expires the intentional press immediately triggers! Let's verify that invariant carefully:
     - Genuine accidental switch bounce is a `2–8 ms` spike right after release; intentional quick re-tap held down (`raw == true` past `chatter_guard_ms`) fires smoothly as soon as `post_release_ms >= chatter_guard_ms`.
  3. While `output == true`: if `raw == false`, increment `release_elapsed_ms`; hold output `true` until `release_elapsed_ms >= release_hold_ms`. If `raw` returns `true` before `release_hold_ms` elapses, reset `release_elapsed_ms = 0.0` and increment `dropouts_bridged += 1` (contact dropout saved!).
- **`L3 / R3` (`press_guard_ms in 0..=30.0 ms`):**
  - When `press_guard_ms > 0.0`, accumulates `press_elapsed_ms` while `raw == true`. Only latches `output = true` once `press_elapsed_ms >= press_guard_ms`. If released earlier (`< press_guard_ms`), drops cleanly and increments `stick_clicks_blocked += 1`!

#### Strict 4-Way & Anti-Overlap D-Pad Encoding + Bumper Pure-Raw Override
- **Respecting Profile `Pure Raw (0ms)` (`BumperConfig::stabilizer_enabled == false`):** Upstream hardware bumper conditioning (`L1`/`R1` `release_hold_ms` & `chatter_guard_ms`) is bypassed whenever that bumper's profile config disables stabilization (`stabilizer_enabled == false`), ensuring `Pure Raw (0ms)` truly runs unfiltered `0 ms` with zero hidden holds. Always record **unmodified** `(raw_buttons & bit) != 0` into `BumperOutput.raw_pressed` before running `BumperState`. (Note: in `BumperPanel`, display upstream hardware dropouts/chatter counts clearly alongside or within hardware switch telemetry.)
- **Strict 4-Way D-Pad Cardinal Lock & Instant Switch Tail Cancellation:**
  1. Decode raw hat `raw_buttons & 0x0F` into `(up, right, down, left)`.
  2. When `dpad_strict_4way == true`:
     - `count == 0`: clear `latched_dpad = None`.
     - `count == 1`: latch single cardinal `d`, pass directly (`0 ms` lag).
     - `count >= 2` (rocker diagonal bleed): retain `latched_dpad` if still pressed; otherwise resolve deterministically (`Left > Right > Up > Down`), incrementing `dpad_diagonals_blocked += 1` once per blocked cross-axis onset.
  3. Pass the 4 cardinal directions through their 4 independent `DigitalSwitchState` filters (`cfg.dpad`), **with one strict anti-overlap guarantee (applies to BOTH 4-way and 8-way modes):** whenever a directional axis newly engages (`raw == true` where that axis was inactive or suppressed) onto a different direction—or opposing axis (`L vs R`, `U vs D`)—immediately cancel any remaining `release_hold_ms` tail (`output = false`, `release_elapsed_ms = 0.0`) on the previously released direction (or non-active cardinals in 4-way mode). Thus fast `← →` or `← ↑` rolls emit cleanly on frame `0` with **zero `3 ms` overlap** and zero impossible `L+R` hat collisions!
  4. Encode cleanly back to Sony DS4 hat (`0..=8`; 4-way emits `{0, 2, 4, 6, 8}`).

#### Telemetry Extension (`HardwareSwitchStats`)
Returned inside `TelemetryFrame.hardware_switch_stats` (`#[serde(default)]`):
- `dropouts_bridged: u64`
- `chatter_blocked: u64`
- `dpad_diagonals_blocked: u64`
- `stick_clicks_blocked: u64`
- `conditioned_buttons: u16` (live output DS4 bitmask after switch/D-Pad conditioning, allowing UI to render conditioned vs raw LEDs side-by-side without mutating `raw_buttons`).
- Also add `left_trigger_phase_lead_ms?: number` and `right_trigger_phase_lead_ms?: number` (`f64` in Rust) on `TelemetryFrame` so `Triggers` shows live ZOH lead just like `Sticks`.

---

## 6. Persistence, IPC & UI Architecture

### Backend Persistence & Commands
- **`profiles.rs` (`ProfileStore`):**
  ```rust
  #[serde(default)]
  pub hardware_triggers: DualTriggerHardwareConfig,
  #[serde(default)]
  pub hardware_switches: HardwareSwitchConfig,
  ```
  `ProfileStore::normalize()` runs `sanitize_finite()` on both structs. Legacy `profiles.json` files without these keys deserialize cleanly via `#[serde(default)]`.
- **`lib.rs` IPC Commands (Strict `.sanitize_finite()` & Clamping + Thread Push via `bump_revision()`):**
  - `list_trigger_modules() -> Vec<TriggerPresetInfo>`
  - `list_switch_modules() -> Vec<SwitchPresetInfo>`
  - `update_hardware_triggers(config: DualTriggerHardwareConfig) -> StoreSnapshot` (Note: **do not** force `reset_filter_req = true` for whole stick/gyro state; reset only `l2_state` / `r2_state` safely or update `cached_hw_triggers` cleanly without disrupting live aim!)
  - `update_hardware_switches(config: HardwareSwitchConfig) -> StoreSnapshot`
  - `reset_hardware_switch_stats() -> void` (zeros `HardwareSwitchStats` live event counters)
  - Extend `StoreSnapshot` with `hardware_triggers` & `hardware_switches`.
  - *(Improvement built into design from prior review):* `update_hardware_modules` / `update_hardware_triggers` / `update_hardware_switches` should update only hardware config revisions rather than unnecessarily wiping `gyro_proc` / stick filters on unrelated edits (`reset_filter_req` only on Stick calibration resets!).

### Frontend UI (`AnalogModulePanel.vue` Extended Cleanly)
- Keep navigation clean inside **Hardware → Analog & Switch Modules** (no extra cluttered sidebar tabs!) using a top segmented selector inside `AnalogModulePanel.vue`:
  - **`Sticks (L / R)`** — Existing analog stick hardware module compensation + 3-step Auto-Detector.
  - **`Triggers (L2 / R2)`** — `L2 / R2` channel toggle + `Copy R2 → L2`, Trigger Sensor Presets (`OEM Pot/Gear`, `Hall Effect`, `Mouse-Click`, `Raw Bypass`, `Custom`), 1-step precision `ValStepper` + range sliders, live Trigger Transfer SVG (`0..1` curve + raw vs equalized + live pull marker), 4-cell telemetry (`Active Module`, `ADC 8-Bit → Virtual 16-Bit (0..65535)` using `out_norm`, `ZOH Phase Lead & 125µs Pace`, `Spray Guard & Noise Floor`).
  - **`Switches & D-Pad`** — Quick group preset cards (`L1/R1 Bumpers`, `Face △/○/✕/□`, `D-Pad ↑/↓/←/→`, `Stick Clicks L3/R3`), prominent **`Strict 4-Way D-Pad Lock`** switch, dedicated **`L3` & `R3` Accidental Press Guard (`0..30 ms`)** sliders, live button indicator matrix (`Raw HID` vs `Clean Out`), and live protection counters (`Dropouts Bridged`, `Chatter Blocked`, `Diagonals Blocked`, `R3/L3 Slips Blocked` + `Reset Stats` button).
- Also display a small quick-link badge inside the **`Triggers`** and **`Bumpers`** (`Inputs`) strips showing the active upstream hardware module (e.g., `HW: OEM Pot · 16b/8K`) jumping to `Hardware → Analog & Switch Modules`.
- Strictly use CSS tokens (`--well`, `--panel`, `--line`, `--coral`, `--ice`, `--ok`, `--warn`) so all dark and light studio themes render cleanly, and use synchronous local config + throttled commit (`localConfig` pattern from commit `40254e8`) so `ValStepper` `+`/`−` never reverts.

---

## 7. Security & Verification Requirements

- **Input Bounds:** All floating-point fields clamped (`linearity_bias [-0.25, 0.25]`, `idle_noise_lsb [0.0, 3.0]`, `spray_hold_ms [0.0, 15.0]`, `chatter_guard_ms [0.0, 25.0]`, `l3/r3_press_guard_ms [0.0, 30.0]`) and sanitized via `finite_or(...)`.
- **ViGEm Idle Safety:** Conditioned `DS4Report` (`mid_report` & final `report`) still compares equality against `last_sent_report`—unchanged switches submit **0 ViGEm calls** (`idle CPU ~0.1%`).
- **UI Idle Safety:** `ui_significant_change` and `isSameVisualTelemetry` only wake WebView2 paints when active tab uses stats or conditioned button bits actually transition.
- **TDD Plan Verification Scope:**
  1. Unit tests in `triggers.rs`: legacy `RawBypass` bit-identity, `HallTrigger` monotonicity, pull-only ZOH phase lead (0 release overshoot & Adaptive Rapid Trigger reset intact), unidirectional `sub-LSB` diffusion (`0 -> 0`, `1 -> 255` exact center/rim lock), and `MouseClickTrigger` leaf-bounce guard.
  2. Unit tests in `bumpers.rs`: strict `0 ms` rising edge across `L1/R1/△/○/✕/□/D-Pad`, chord preservation (`○ + ✕`), mid-hold dropout bridging, post-release chatter block without starving sustained re-presses, `Strict 4-Way D-Pad Lock` cross-bleed suppression + clean release transition, and `R3` accidental `< 12 ms` click suppression vs `>= 15 ms` intentional click.
  3. Integration tests in `router.rs` & `profiles.rs`: batch `mid_report` flush ordering (`Switch -> Bumper -> Trigger`), legacy `profiles.json` migration, and `NaN`/`Inf` IPC rejection.
  4. UI typecheck, production Vite build, headless multi-theme Edge verification (covering `Sticks`, `Triggers`, and `Switches` views + `ValStepper`), and updated release `DS Connect.exe` + NSIS installer build + live `OpenProcess` DACL verification.
