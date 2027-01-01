# Bit Zones (Radial & 8-Way Directional) + ADS & Bumper/Trigger Layer Design

**Date:** 2027-01-01  
**Branch:** `feat/bit-zones-ads-bumper` (branched from `feat/triggers-switches-hardware-layer` @ `baca851`)  
**Approach Selected:** Approach 1 — Per-Profile Stick DSP (`Left Stick` & `Right Stick`) with full `Virtual 16-Bit / Sub-LSB`, `Zone Feather Blending`, and Bumper/Trigger (`L1`/`R1` + `L2`/`R2`) Combat-Layer Awareness.

---

## 1. Intent & Why

Extend **DS Connect** with precision **Radial Bit Zones** (up to `4` concentric rings, `2..14 bit` or `FULL / 16-bit`) and **8-Direction Polar Bit Zones** (`2..14 bit` or `Off` per sector + `Straight part` corridor width) inside each game profile's `StickConfig`, improving upon Stick Labs Vortex 1.1 in four concrete ways while staying `100%` hardware-accurate and zero-risk in user-space (no MCU flashing):

1. **Resolves the `Virtual 16-Bit / 8K` vs `quantization_bits` conflict cleanly:** Today, enabling `Virtual 16-Bit / 8K Feel` (`low_latency_8k_16bit: true`) sets `eff_qbits = None`, bypassing `quantization_bits` completely. Under `Bit Zones`, fine zones (`9..14 bit` or `None / FULL`) shape target grid precision in `f64` **and** preserve temporal `sub-LSB` diffusion (`denormalize_u8_sub_lsb`), whereas coarse zones (`2..8 bit`) enforce exact hardware ViGEm byte locks with `sub-LSB` dithering disabled so `2-bit` digital strafe (`0 / 128 / 255`) or low-bit step holds never smear.
2. **Smooth Zone Feather Blending (`blend_width`) & Low-Bit Anti-Deadzone Continuity:** Optional spatial feather blending cross-fades quantized grids smoothly across radial ring boundaries (`±blend_width`), and non-zero minimum-step rounding ensures deflections immediately past deadzone never collapse back down to `0.0` at `2..7 bit` (solving both boundary crosshair jumps and massive unintended deadzones).
3. **Bumper (`L1`/`R1`) & Trigger (`L2`/`R2`) Combat-Aware Bit Zones (`combat_enabled`):** Users who scope/fire via **Bumpers** (`L1` / `R1`) or **Triggers** (`L2` / `R2`)—or switch between games using either layout—can run distinct Hipfire vs ADS/Firing Bit Zones with smooth temporal slewing (`combat_blend_ms`) and per-button source masks (`ads_l1`, `ads_l2`, `fire_r1`, `fire_r2`) driven by stabilized pre-Turbo hold flags (`held_pressed` / `held_actuated`), preventing `Turbo` flicker or Tactical `L1` false triggers.
4. **Full Hardware & Gyro Fusion Synchronization:** Runs downstream of DualSense `3 MHz` crystal-timestamp filtering, Hardware Module Layer (`GuliKit / Pot Ori / RS13`), `360°` Rim Calibration, `RC / Snapback`, `Angle Correction`, and `Point Adjustment`, and stays honored inside `Gyro` `StickFusion` / `HybridAdsStick` outputs before `DS4Report` submission.

---

## 2. Architecture & Data Structures

All profile settings live cleanly inside `StickConfig` (`src-tauri/src/dsp.rs`) using `#[serde(default)]` and `.sanitize_finite()` clamping so every existing profile JSON loads `100%` unchanged with `bit_zones.enabled = false` by default.

### 2.1 Rust Configuration Types (`src-tauri/src/dsp.rs`)

```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BitZoneActivationMode {
    Always,
    WhileAds,
    WhileFiring,
    AdsOrFiring,
    AdsAndFiring,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct BitZoneInputMask {
    pub ads_l1: bool,   // Default: true (Left Bumper Scope)
    pub ads_l2: bool,   // Default: true (Left Trigger Scope)
    pub fire_r1: bool,  // Default: true (Right Bumper Shoot)
    pub fire_r2: bool,  // Default: true (Right Trigger Shoot)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DirectionalBitMode {
    OneByOne,
    InPairs,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RadialBitZone {
    /// Outer boundary in (0.05..=1.0]; rings are sorted ascending and the last active ring ends at 1.0.
    pub end_pct: f64,
    /// Quantization depth: Some(2..=16), or None = FULL / Virtual 16-bit unquantized.
    pub bits: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StickBitZoneLayer {
    pub radial_enabled: bool,
    pub radial_count: u8,               // Clamped 1..=4 (default 3)
    pub radial_zones: [RadialBitZone; 4],
    pub blend_width: f64,               // Clamped 0.0..=0.10 (default 0.04 = +-4%)
    pub directional_enabled: bool,
    pub directional_mode: DirectionalBitMode, // Default OneByOne
    /// Compass order: 0=Up(0°), 1=UR(45°), 2=Right(90°), 3=DR(135°), 4=Down(180°), 5=DL(225°), 6=Left(270°), 7=UL(315°)
    pub dir_bits: [Option<u8>; 8],      // None = Off/Smooth, Some(2..=16) = active limit
    pub straight_pct: f64,              // Clamped 0.0..=1.0 (default 0.70 -> +-15.75° corridor)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct StickBitZonesConfig {
    pub enabled: bool,                  // Default false (zero mutation to existing profiles)
    pub base: StickBitZoneLayer,
    pub combat_enabled: bool,           // Default true when configuring combat presets; false cleanly on clean init
    pub combat_activation: BitZoneActivationMode, // Default AdsOrFiring
    pub combat_sources: BitZoneInputMask,         // Default all true: L1/L2 + R1/R2
    pub combat_blend_ms: f64,           // Clamped 0.0..=60.0 (default 20.0 ms)
    pub combat: StickBitZoneLayer,
}
```

#### Defaults (`Default` Impls)
- `BitZoneInputMask::default()`: `{ ads_l1: true, ads_l2: true, fire_r1: true, fire_r2: true }` (immediately works for Bumper Scope+Shoot `L1+R1`, Hybrid `L2+R1`, and Trigger `L2+R2`).
- `StickBitZoneLayer::default()`:
  - `radial_enabled: false`, `radial_count: 3`
  - `radial_zones`: `[ { end_pct: 0.50, bits: Some(14) }, { end_pct: 0.75, bits: Some(12) }, { end_pct: 1.00, bits: Some(10) }, { end_pct: 1.00, bits: None } ]`
  - `blend_width: 0.04` (`±4%`)
  - `directional_enabled: false`, `directional_mode: OneByOne`
  - `dir_bits: [None; 8]`
  - `straight_pct: 0.70` (`±15.75°` cardinal corridor width)
- `StickBitZonesConfig::default()`:
  - `enabled: false`, `base: StickBitZoneLayer::default()`, `combat_enabled: true`, `combat_activation: AdsOrFiring`, `combat_sources: BitZoneInputMask::default()`, `combat_blend_ms: 20.0`, `combat`: `{ radial_enabled: true, radial_count: 3, radial_zones: [ { end_pct: 0.60, bits: None }, { end_pct: 0.82, bits: Some(14) }, { end_pct: 1.00, bits: Some(12) }, { end_pct: 1.00, bits: None } ], blend_width: 0.04, ..default }`.
- `StickConfig::bit_zones: StickBitZonesConfig` added with `#[serde(default)]` and `.sanitize_finite()` clamping all bounds safely:
  - Ring `end_pct` finite clamped to `[0.05, 1.0]`, sorted ascending across active `0..radial_count`, with ring `radial_count - 1` forced to `1.0`. Adjacent rings with zero gap resolve cleanly without NaN (`min_gap.max(1e-4)`).
  - `bits`: each `Some(b)` clamped to `2..=16`; `None` means unquantized `FULL`.
  - `blend_width` finite clamped to `[0.0, 0.10]`.
  - `straight_pct` finite clamped to `[0.0, 1.0]`.
  - `combat_blend_ms` finite clamped to `[0.0, 60.0]`.

### 2.2 Granular Bumper & Trigger Combat Signals

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CombatInputSignals {
    pub l1: bool, // Stabilized L1 Bumper hold (held_pressed)
    pub l2: bool, // Stabilized L2 Trigger actuation (held_actuated)
    pub r1: bool, // Stabilized R1 Bumper hold (held_pressed)
    pub r2: bool, // Stabilized R2 Trigger actuation (held_actuated)
}
```
Evaluated against `BitZoneInputMask` + `BitZoneActivationMode`:
- `ads_sig = (mask.ads_l1 && sig.l1) || (mask.ads_l2 && sig.l2)`
- `fire_sig = (mask.fire_r1 && sig.r1) || (mask.fire_r2 && sig.r2)`
- `combat_active` resolves:
  - `Always => false` (stays cleanly on `base`)
  - `WhileAds => ads_sig`
  - `WhileFiring => fire_sig`
  - `AdsOrFiring => ads_sig || fire_sig` *(Default: covers L1/L2 ADS and R1/R2 Bumper/Trigger Shoot!)*
  - `AdsAndFiring => ads_sig && fire_sig`

*Backward compatibility:* Existing `StickConfig::process_with_hardware(..., ads_active, fire_active, ...)` builds `CombatInputSignals { l1: ads_active, l2: ads_active, r1: fire_active, r2: fire_active }` and delegates to `StickConfig::process_with_hardware_signals(..., signals, ...)` called directly by `router.rs`. Notice `held_pressed` / `held_actuated` come from `HardwareSwitchMatrix -> BumperState -> TriggerState` (post-`Anti-Drop` stabilizer, pre-`Turbo` oscillator), so Bumper Turbo (`20–30 Hz`) never toggles Bit Zones on and off rapidly mid-spray!

### 2.3 Extended `StickOutput` & State Telemetry
- Add `#[serde(default)] pub active_bit_depth: f64` (`16.0` when `FULL`, or effective `2.0..=16.0` value) and `#[serde(default)] pub combat_zone_blend: f64` (`0.0..=1.0`) to `StickOutput` (`dsp.rs` & `src/types.ts`).
- Inside `StickFilterState::hardware`: store `pub combat_zone_weight: f64` (`0.0..=1.0`) and `pub last_combat_bits_active: bool`.

---

## 3. Exact Mathematics & Signal Ordering

### 3.1 Placement in Pipeline
Inside `StickConfig::process_with_hardware_signals`:
1. Drift + Center Calibration + HW Noise Guard + Linearity/Diagonal/Stiction HW Comp
2. Snapback + RC + Anti-Jitter + Phase Lead (`Virtual 16-Bit`)
3. Angle Correction (`AngleCorrectionConfig::apply_xy`)
4. Deadzone (`Radial` / `Axial`) + Curve + Shaping (`Circular` / `RawSquare`) -> `(ox, oy)`
5. `x_scale` / `y_scale` + Micro `aa_boost` calm + `point_adjustment` offset -> `(ox, oy)`
6. **Quantization Stage (`!bit_zones.enabled` legacy path vs `bit_zones.enabled` Bit Zones path)**:
   - **Legacy (`!bit_zones.enabled`):** `100%` unchanged! If `low_latency.enabled && quantization_bits < 16`, bypass quantization (`eff_qbits = None`) and run `denormalize_u8_sub_lsb`; otherwise run legacy `quantize_norm` + `denormalize_u8`.
   - **Bit Zones (`bit_zones.enabled == true`):**
     - Update temporal `combat_weight`:
       - Target `t_target = if bit_zones.combat_enabled && combat_active { 1.0 } else { 0.0 }`.
       - If `combat_blend_ms <= 0.1` or `filter.is_none()`: jump immediately `combat_weight = t_target`.
       - Else: slew linearly toward `t_target` at `step = dt_secs / (combat_blend_ms / 1000.0)` clamped within `[0.0, 1.0]`.
     - If `ox.abs() < 1e-6 && oy.abs() < 1e-6`: return strictly centered `(0.0, 0.0)` and DS4 `(128, 128)` (`sub_lsb` cleared cleanly — zero center drift!).
     - Evaluate layers:
       - `w <= 1e-6`: evaluate `base` layer once.
       - `w >= 1.0 - 1e-6`: evaluate `combat` layer once.
       - `0 < w < 1`: evaluate both `base` and `combat`, linearly interpolate output `(ox, oy)`, active bit display `eff_bits`, and select `allow_sub_lsb` cleanly from weighted bit depth (`eff_bits >= 9.0`).
     - Send `(ox, oy)` directly to `denormalize_u8_sub_lsb` iff `allow_sub_lsb && sub_lsb_axis_gate`, else `denormalize_u8` (`0..255` locked step without dither smear!).

### 3.2 Single-Layer Evaluation Math (`eval_bit_zone_layer(ox, oy, layer)`)
Let $r = \text{hypot}(ox, oy).\min(1.0)$, and compass angle $\theta = \text{wrap\_deg\_360}(\text{atan2}(ox, -oy).\text{to\_degrees}())$ (`0° = Up`, `90° = Right`, `180° = Down`, `270° = Left`).

1. **Directional Sector Lookup & `Straight part` Corridor (`layer.directional_enabled`):**
   - Nearest of `8` `45°` wedges: `sector = ((theta + 22.5).rem_euclid(360.0) / 45.0).floor() as usize % 8`.
   - Directional cap: `dir_bits = layer.dir_bits[sector]` (`None` = Smooth/No extra cap, `Some(2..=16)`).
   - Straight corridor orthogonal clamp (when `sector` is Cardinal `0, 2, 4, 6`, `dir_bits.is_some()`, and `layer.straight_pct > 0.0`):
     - Let `corridor_half = 22.5 * layer.straight_pct.clamp(0.0, 1.0)` (at `0.70`, `corridor_half = 15.75°`, matching *"stays straight up to ~16° off"*).
     - Let `d_ang = wrap_deg_signed(theta - (sector as f64 * 45.0)).abs()`.
     - Compute perpendicular retention factor `perp_keep`:
       - If `d_ang <= corridor_half`: `perp_keep = 0.0` (locks perpendicular axis strictly flat for zero accidental forward/backward bleed while horizontal-strafing at `2-bit`!).
       - Else if `corridor_half < 22.5`: smooth ramp `perp_keep = smoothstep(corridor_half, 22.5, d_ang)` before entering diagonal sector at `22.5°`!
     - Apply `perp_keep` only to the orthogonal component (`oy *= perp_keep` on East/West `2, 6`; `ox *= perp_keep` on North/South `0, 4`), re-preserving cardinal vector magnitude cleanly (`r`).

2. **Radial Zone Ring Lookup & Feather Blending (`layer.radial_enabled`):**
   - Active rings $0 \dots K-1$ ($K = \text{radial\_count} \in 1..=4$) with effective radii $b_0 \le b_1 \le \dots \le b_{K-1} = 1.0$.
   - Without blending (`K == 1` or `blend_width <= 1e-6`): select first ring $i$ where $r \le b_i$, yielding `(ring_i.bits, None, 0.0)`.
   - With feather blending (`blend_width > 0` and $K \ge 2$):
     - For boundary $i \in 0..K-1$, max non-overlapping half-width around boundary $b_i$ is:
       - Lower gap `g_lo = if i == 0 { b_0 } else { b_i - b_{i-1} }`
       - Upper gap `g_hi = b_{i+1} - b_i`
       - `hw_i = layer.blend_width.min(0.45 * g_lo).min(0.45 * g_hi)`
     - If `hw_i > 1e-6` and $|r - b_i| < hw_i$: compute `t = smoothstep(b_i - hw_i, b_i + hw_i, r)`, returning `(ring_i.bits, Some(ring_{i+1}.bits), t)`!
     - Else pick enclosing ring $i$ cleanly with `(ring_i.bits, None, 0.0)`.

3. **Bit Resolution Combining & Low-Bit Anti-Deadzone Quantizer:**
   - Helper `combine_bits(rad: Option<u8>, dir: Option<u8>) -> Option<u8>`: picks tighter numerical cap (`min(a, b)` when both `Some`, else whichever is `Some`, else `None` = `FULL`).
   - Helper `quantize_zone_axis(v: f64, bits: Option<u8>) -> f64`:
     - If `bits` is `None`: `v.clamp(-1.0, 1.0)`.
     - Else `b = bits.clamp(2, 16)`: if `v.abs() < 1e-6`, return `0.0`.
     - Compute `half_levels = ((1_u32 << (b - 1)) - 1) as f64`.
     - For `b <= 7` (`half_levels <= 63`): `let lvl = (v.abs() * half_levels).round().max(1.0); v.signum() * (lvl / half_levels).min(1.0)` — guaranteeing `2-bit` (`half_levels = 1`) snaps immediately to `±1.0` upon exiting deadzone (`2.8% -> 100%` digital strafe) and `3..7 bit` never lose initial travel past inner deadzone!
     - For `b >= 8`: `(v.clamp(-1.0, 1.0) * half_levels).round() / half_levels`.
   - Evaluate `bits_a = combine_bits(rad_a, dir_bits)` and quantize `(wx, wy) -> q_a`. If blended (`t > 0.0`), evaluate `bits_b = combine_bits(rad_b, dir_bits)` -> `q_b`, and blend `lerp(q_a, q_b, t)`.
   - Determine `allow_sub_lsb`: active target bits (from closer side of `t` threshold `0.5`) is `None` (`16`) or `Some(b)` with `b >= 9`. (Crucially: `2..8 bit` locks cleanly onto discrete DS4 integers without temporal sub-LSB dithering, while `9..14 bit` / `FULL` flows cleanly through `sub-LSB` error diffusion at `125 µs` ViGEm cadence!).

### 3.3 `Gyro StickFusion` Consistency ([router.rs](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/src-tauri/src/router.rs#L1807-L1855))
- Inside `apply_right_gyro_fusion_with_mode`: after fusing `fx, fy = fuse_stick_with_gyro(...)`, if `right_cfg.bit_zones.enabled`, pass `(fx, fy)` through `eval_bit_zones_at_weight(fx, fy, &right_cfg.bit_zones, right_filter.hardware.combat_zone_weight)` to resolve `(qx, qy, gyro_bz_sub_lsb_ok)` so Gyro + Right Stick stays synchronized with active Bit Zones & ADS/Bumper state (`gyro_bz_sub_lsb_ok` governs whether `sub-LSB` emits fractional outputs).

---

## 4. UI Architecture (`src/App.vue` + New `src/components/StickBitZonesPanel.vue`)

Fits cleanly into the existing `Sticks` tab bar alongside `Response Curve | RC & Snapback | Angle Correction | Firebird Calibration` as a 5th sub-tab **`Bit Zones`**, plus a live clickable `Bit Zones` pill next to `Resolution / Bit` on `Response Curve` for fast discovery.

### `StickBitZonesPanel.vue` Layout (Theme-Aware across Obsidian / Braun / Swiss / Arctic / Velvet)
1. **Quick Preset Bar & Master Switch:**
   - Enable/Disable toggle (`bit_zones.enabled`) + Copy R -> L / Reset buttons.
   - Curated `Right Stick` presets (`Off`, `Vortex 14/12/10 + ADS Smooth`, `Mid/Long Beam Lock 14/10/8`, `Laser Aim FULL->10`) & `Left Stick` presets (`Off`, `2-Bit Instant Strafe 70%`, `4-Bit Tactical Strafe`).
2. **ADS & Bumper/Trigger Combat Selector Card:**
   - Toggle `ADS / Shoot Bumper & Trigger Override` (`combat_enabled`).
   - Quick Layout Chips: **`L1 Scope + R1 Shoot`**, **`L2 Scope + R1 Shoot`**, **`L2 Scope + R2 Shoot`**, **`All (L1/L2 & R1/R2)`**, plus individual source checkboxes **`[L1] [L2] [R1] [R2]`** and mode selector (`ADS Only` | `Shooting Only` | **`ADS or Shooting`** | `ADS & Shooting`) + `Combat Transition` slider (`0..60 ms`, `1 ms` step via `ValStepper`).
   - Live status badge (`BASE LAYER` vs glowing `COMBAT LAYER ACTIVE`) lighting up in real time whenever the matching bumper (`L1`/`R1`) or trigger (`L2`/`R2`) is pressed (in preview & hardware mode!).
   - Tab switcher: **Editing: `Hipfire / Base Layer` | `ADS / Shooting Layer`** (editing whichever `StickBitZoneLayer` is selected).
3. **Interactive Dual Polar SVG Visualizer (Right Column):**
   - Renders concentric **Radial Bit Zone rings** (`Centre`, `Middle`, `Edge`, `Outer`) with feather blend halos + **8-Direction Polar Wedges** with shaded **`Straight part` corridor fan** (`±16°` at `70%`), live input dot vs live quantized output vector, and live `Effective Bit Depth` telemetry (`e.g. 14.0-bit · Sub-LSB` or `2.0-bit Snap · L/R`).
4. **Controls (Left Column — all using `ValStepper` 1-step precision + synchronous sliders):**
   - **Radial Bit Zones**: On/Off, Ring Count (`1..4` segmented buttons), Blend Feather (`0..10%`, step `1%`), and per-ring `Bits` (`2..14`, `FULL`) + `End %` (`10%..99%` for inner rings; outer locked `100%`).
   - **Directional Bit Zones (8 Arah)**: On/Off, Mode (`One by One` | `In Pairs` mirrored editing), 8 compass steppers (`2..14 bit` or `Off`), and `Straight part` slider (`0..100%`, showing exact corridor `±X.X°`).

---

## 5. Error Handling & Boundary Guarantees
- `ProfileStore::normalize()` calls `stick.sanitize_finite()` on both `left_stick` and `right_stick`, guaranteeing corrupted/NaN JSON or out-of-range boundaries (`radial_count > 4`, `end_pct <= 0`, unsorted rings, `bits < 2 || > 16`, `blend_width > 0.10`, `combat_blend_ms < 0`) never panic, never divide by zero, and never produce NaN DS4 coordinates.
- When `!bit_zones.enabled`, existing tested presets (`Steady Beam 12`, `LOTR`, `RCF-1..14`, `quantization_bits`) run the exact bit-identical legacy quantization path.
- Interactive `App.vue` idle/visual diff equality (`isSameVisualTelemetry`) includes `out_u8_x/y`, `active_bit_depth`, and `combat_zone_blend` only when relevant without waking idle GPU frames.
