# DS Connect v2 — Stick Labs Slot Launcher, Omah Pawon Settings Modal & Dynamic Diagrams Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper` (UI layer in `d:\Web Project\Gamesir to DS5\ds5-connect`)  
**Scope:** Frontend-only UI & UX upgrade (`src/` & `tests/`). Backend Rust DSP, ViGEm/HID polling, IPC commands, and `profiles.json` schemas (`src-tauri/src/*.rs`) remain strictly unchanged.

---

## 1. Intent & Aesthetic Direction

Users with large profile libraries (e.g., 16 tuned FPS profiles) currently face a bloated card wall on `HomeOverviewPanel.vue`, no quick inline popup editor, and rigid/flat polyline curve visualizers (`StickCurveEditor.vue`, `StickVisualizer.vue`).

Applying the **unslop** design discipline alongside curated **21st.dev** patterns (`Modal Dialog id 45761`, `Area Chart id 10106`, `Radio cards id 51753`) and user references (**Stick Labs Vortex 1.1 Home** + **Omah Pawon Split Modal**):

- **Product:** Live DualSense DSP workstation for competitive players with rapid 4-slot (`P1–P4`) game launcher switching, buffered split-pane profile settings popup, and reactive spline/polar diagrams.
- **Character:** Calm, exact, tactile, dark obsidian instrument.
- **World:** Precision hardware bench and telemetry oscilloscope — neutral graphite/paper ramps, hairline borders (`6–10%` ink), `--coral` single primary accent, `--ice` secondary trace, `--ok` status dot.
- **Moments:**
  1. Centered sculpted DualSense flanked by animated Stick Labs concentric dot-matrix polar scopes on `Home`.
  2. Omah Pawon–inspired split modal dialog (`ProfileSettingsModal.vue`) pairing a visual preview + 3-stat architectural block on the left with buffered profile controls, checklist toggles, and quick sliders on the right.
  3. Fluid cubic-spline Curve Editor & reactive Dot-Matrix Polar Visualizer with pointer-hover crosshair HUD tooltips and directional vector illumination.
- **Signature Detail:** Concentric dot-matrix reticle + `6px` status dot + monospaced tabular coordinates.

---

## 2. Architecture & Approaches

### Selected Approach: Frontend `P1–P4` Quick-Slot Binding Layer over All Saved Backend Profiles
- A pure frontend persistence layer (`ds5_connect_slot_deck_v1` in `localStorage`) manages **4 Quick Slots (`P1`, `P2`, `P3`, `P4`)** plus active UI slot tracking (`activeSlotId: SlotId | null`).
- Each slot stores:
  - `slotId`: `"P1" | "P2" | "P3" | "P4"`
  - `games`: string array (`1..3` game titles per slot)
  - `activeGameIndex`: index of active game chip inside that slot
  - `profileName`: exact name matching a profile in `ProfileStoreSnapshot.profiles`
- **Reconciliation & Sync Rules (Builder-Check Calls):**
  - `reconcileSlotDeck` runs on profile rename (`profileName === from -> to`), profile delete (rebinds deleted slots to `store.profiles[0].name`), and store load.
  - Multiple slots may reference the same backend profile; tracking `activeSlotId` determines unambiguously which card renders `On now` and `"You're on P{N}"`. Selecting an unslotted profile in `Settings -> General` leaves `activeSlotId = null` (or highlights matching slot if unique) and shows the active profile name directly in the Home header.
  - Saving a slot's primary game tag updates `profileGameMap` (`setProfileGame(profileName, primaryGame)`) so `Settings -> General` and `Top-Bar` tooltips remain synchronized.
  - `[Clone]` inside the modal duplicates the selected source profile via `onCloneProfileAt`, selects that fresh cloned copy into `draft.profileName`, and keeps changes buffered cleanly until `Save & Apply`.

### Rejected Alternative: Capping Backend `profiles.json` to 4 Entries
- Truncating `profiles.json` in `src-tauri/` would delete/hide user-calibrated `Steady Beam Treshold 1..13` setups and violate the zero-backend-change constraint.

---

## 3. Component Designs & Behavior

### 3.1 Stick Labs–Inspired Home Overview (`HomeOverviewPanel.vue` + `StickDotMatrixScope.vue`)

1. **Upper 3-Column Telemetry Stage:**
   - **Left Wing (`Left stick >`, clickable to `Sticks -> Left -> Curve`):** Minimalist `StickDotMatrixScope.vue` tracking `telemetry.left_out` (`out_norm_x`, `out_norm_y`) over concentric radial dot rings, with inner deadzone halo and bold tabular percentage readout (`{L DZ}%`) centered below.
   - **Center Stage:** `"You're on P{N}"` eyebrow (or active profile label when unslotted) + `{Active Game} · {Profile Name}` pill + Output Route quick switch (`Virtual DS4 | Pass-Thru`) above `DualSenseHeroStage.vue` (`CFI-ZCT1W` SVG with live analog movement, trigger fill slits, lightbar slits, and active keycaps).
   - **Right Wing (`Right stick >`, clickable to `Sticks -> Right -> Curve`):** Matching `StickDotMatrixScope.vue` tracking `telemetry.right_out`, bold inner DZ (`{R DZ}%`), and compact RC indicator underneath.
2. **Lower 4-Slot Quick Launcher Deck (`P1`–`P4`):**
   - Header strip keeps a subtle right link (`Manage in Settings` opening `Settings -> General & Profiles` so all 16 profiles remain 1 click away).
   - Fixed 4-column horizontal grid (`repeat(4, minmax(0, 1fr))` on desktop; `2x2` below `920px`).
   - Initial default seed (when `ds5_connect_slot_deck_v1` is absent/corrupt):
     - **`P1`:** `["Apex Legends"]` → bound to active profile (`store.profiles[store.active_index].name` or `Apex`/`Steady Beam` match)
     - **`P2`:** `["Warzone"]` → bound to `Warzone`/`CoD` match or `store.profiles[min(1, len - 1)].name`
     - **`P3`:** `["Fortnite"]` → bound to `Fortnite` match or `store.profiles[min(2, len - 1)].name`
     - **`P4`:** `["Delta Force"]` → bound to `Delta Force`/`DF` match or `store.profiles[min(3, len - 1)].name`
   - **Card Layout:** Top bar (`P1` slot ID left; `On now` with green dot when active, or `Switch to P2` when inactive) + interactive game pill entries inside card (`[Monogram] Apex Legends  •`, supporting 1–2 games cleanly stacked like Stick Labs `P4`).
   - **Click Interaction Contract (`User Choice: A`):**
     - Clicking an **inactive slot (`Px !== activeSlotId`)** immediately invokes `switch_profile` to that slot's bound profile and makes `Px` active (`On now`), **without** opening the modal.
     - Clicking a **game row inside the ALREADY-active slot** (or clicking an explicit configure button inside the active card) sets `activeGameIndex` and opens **`ProfileSettingsModal`** for that slot and game!

### 3.2 Omah Pawon–Style Split Profile Settings Pop-Up (`ProfileSettingsModal.vue`)

Centered split modal (`max-width: 780px`, `border-radius: 16px`, backdrop dim `rgba(0,0,0,0.68)` + `blur(8px)`, `Esc` / `×` / backdrop dismiss, focus trapped cleanly within dialog on open, enter/exit ease `cubic-bezier(0.22, 1, 0.36, 1)` obeying `prefers-reduced-motion`). Uses neutral dark surfaces (`--panel`, `--well`, `1px` `--line-hi` hairline border; zero neon glow blobs).

- **Modal State Lifecycle (`User Choice: Opsi 1 — Buffered Draft`):**
  - Opening the modal clones a clean `draft` snapshot (`games`, `activeGameIndex`, `profileName`, `outputMode`, `deadzoneInner`, `yOffset`, `pointAdjEnabled`, `pointAdjLatchedOff`, `rcEnabled`, `snapEnabled`, `bitZonesEnabled`, `gyroEnabled`, `gyroOutputMode`, `curveType`).
  - Swapping `<select>` bound profile inside the modal updates the modal's `draft` fields & live preview from `store.profiles[idx]` cleanly without calling backend IPC prematurely.
  - Dismissing via `Esc`, `×`, or backdrop click discards `draft` cleanly with zero hardware side-effects.
  - Clicking **`Save & Apply`** executes sequentially: switches `switch_profile` if `draft.profileName` changed, applies `output_mode`, updates `right_stick` (`deadzone.inner`, `curve_mode`, `point_adjustment`, `rc_filter.enabled`, `snapback_filter.enabled`, `bit_zones.enabled`) via `update_stick_config`, updates `gyro` via `update_gyro_config` if toggled, calls `save_profiles`, commits `slotDeck` + `profileGameMap`, refreshes `curveSamples`, shows toast, and closes modal.
  - Slot cycle buttons (`< P1 >`): switch slot immediately when `!isDirty`; if `isDirty`, show a clean inline confirmation bar (`Unsaved changes · [Save & Switch] [Discard & Switch]`) so edits are never lost silently.

1. **Left Column (~42% width):**
   - **Slot & Game Hero Card (`border-radius: 12px`):** Top-left status pill (`Active · P1` / `Slot P2`), crisp game monogram badge (`APEX`, `WZ`, `FN`, `DF`), plus **live miniature Response Curve & curve-mode sparkline preview** driven directly by `draft`.
   - **3-Column Stats Footer directly below preview card:**
     1. `{draftDZ}% / {leftDZ}%` (`R / L Deadzone`)
     2. `{rcReadout}` (`RC Filter`: `idle → max` in advanced mode, `filter_value` in simple mode, or `Bypass`)
     3. `{Virtual DS4 | Pass-Thru}` (`Output`)
2. **Right Column (~58% width):**
   - **Header:** Accent category eyebrow (`{SlotId} · Profile Settings`), bold headline (`{Active Game Title}`), muted sub-line (`{draft.profileName}`). Close `×` button top-right.
   - **Profile Binding & Mode Pills:**
     - `<select>` listing all `store.profiles` (`1..N`).
     - Segmented pills: Output Mode (`Virtual DS4 | Pass-Thru`) + Curve Shape (`Linear | Precision | Fast | Custom`).
   - **Quick-Tune Sliders (Circular `14px` thumbs + `--slider-pct` fill track):**
     - `Deadzone Inner` (`0%`–`25%`, step `1%`).
     - `Y-Recoil (Anti-Recoil)` (`-20%`–`+20%`, step `0.2%`, preserving any negative/high existing `y_offset` without truncation). Adjusting `Y-Recoil` away from `0` auto-enables `point_adjustment.enabled = true` **and** upgrades `mode` from default `"always"` to `"while_firing"` when first enabling from OFF—unless the user explicitly unchecked `Point Adjustment` in this session (latch resets when the slider is intentionally dragged afterward).
   - **Interactive Hardware Checklist Rows (Omah Pawon bordered `Pelengkap` rows, separate truthful states):**
     1. **RC Velocity Filter** (`draft.rcEnabled` — displays `idle → max` in advanced mode, `filter_value` in simple mode, or `Bypass`)
     2. **Snapback Guard** (`draft.snapEnabled` — displays `sens / timeMs` or `Str X`, or `Off` — decoupled so turning RC ON never forces Snapback ON unexpectedly)
     3. **Point Adjustment (AR & AA)** (`draft.pointAdjEnabled` — displays `+Y%` / `mode`)
     4. **Radial & 8-Dir Bit Zones** (`draft.bitZonesEnabled` — displays `Active` / `Bypass`)
     5. **Gyro Aim Assist** (`draft.gyroEnabled` — turns ON defaulting to `"stick_fusion"` if `"off"`; displays localized `Stick AA` / `Mouse` / `Hybrid` / `Off`)
   - **Game Slot Tags Input (`Omah Pawon Notes` row):**
     - Comma-separated game tags (max 3 tags per slot, validated & trimmed cleanly via `profileSlotMeta.ts`).
   - **Sticky Modal Footer Bar:**
     - Left: Slot stepper `[ < P1 > ]` + `[Clone]` + `[Open Curve →]` (or `[Save & Open Curve →]` when `isDirty`).
     - Right: Primary CTA **`Save & Apply`**.

### 3.3 Dynamic Curve & Polar Diagrams (`diagramGeometry.ts`, `StickCurveEditor.vue`, `StickVisualizer.vue`, `AnalogModulePanel.vue`)

1. **Smooth Spline & Hover Math (`diagramGeometry.ts`):**
   - Add pure helper `buildSmoothSplinePath(samples, mapX, mapY, opts?)` implementing monotone cubic Hermite (`Fritsch-Carlson`) interpolation cleanly **when the curve is smooth**, and automatically preserving piecewise-linear `M / L` vertex segments when `linearSegmentsOnly` is set (`snap_binary === true` triggers or `custom` curves with `curvature < 0.05`) so sharp steps/knees remain physically truthful.
   - Add pure helper `evaluateCurveHoverAt(samples, normX)` returning `{ x, y, slope, rawByte }`.
   - Add pure helper `buildPolarDotMatrix(rings, spokes, activeVec)` computing concentric dot coordinates with proximity glow weights `[0..1]`.
2. **`StickCurveEditor.vue` (`Sticks -> Curve` & `Triggers`):**
   - Expanded canvas (`viewBox 0 0 320 264`) with radial optic vignette backdrop + hairline ticks.
   - Shaded bidirectional gain/precision differential envelope against `1:1` diagonal (`--coral` fill when above diagonal, `--ice` fill when below diagonal) + vertical gradient wash under smooth spline.
   - Interactive pointer-hover crosshair + floating HUD tooltip (`In X% → Out Y% · ×Gain · B{0..255}`); smooth spring hover/drag rings on custom handles + click-on-curve quick add-point (`up to 10 points total`).
3. **`StickVisualizer.vue` (`Sticks -> Curve` & shared `StickDotMatrixScope.vue`):**
   - Renders concentric Stick Labs dot-matrix field reacting dynamically to live deflection angle/magnitude, directional sector glow wedge (`buildDeadzoneWedgePath`), fading 14-point velocity comet ribbon, circularity rim scatter dots, and pulsing deadzone/anti-deadzone halos.
4. **`AnalogModulePanel.vue`:**
   - Applies `buildSmoothSplinePath` (`linearSegmentsOnly: activeTrigHw.snap_binary`) + pointer-hover crosshair & readout pill to Sensor Transfer & Trigger Sensor Transfer charts.

### 3.4 Complete EN / ID / JA Localization & Tests
- Add EN / ID / JA dictionaries (`slots.*`, `modal.*`, `curveEd.*` HUD strings, `stickVis.*`) strictly guarded by `tests/i18n.test.ts` (updating obsolete `HomeOverviewPanel` assertions cleanly to cover the new `P1..P4` slot deck & `ProfileSettingsModal`).
- Comprehensive unit tests for `profileSlotMeta.ts` (`seed/reconcile/dirty draft helpers`), `diagramGeometry.ts` (`buildSmoothSplinePath`, `evaluateCurveHoverAt`, `buildPolarDotMatrix`), `vue-tsc`, Vite build, `cargo test --lib`, and Chromium screenshots at `1280x760` & `1020x700`.
