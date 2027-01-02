# DS Connect v2 — Stick Labs Slot Launcher, Omah Pawon Settings Modal & Dynamic Diagrams Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper` (or follow-on UI branch)  
**Scope:** Frontend-only UI & UX upgrade inside `d:\Web Project\Gamesir to DS5\ds5-connect` (`src/`). Backend Rust DSP, ViGEm/HID polling, IPC commands, and `profiles.json` schemas (`src-tauri/src/*.rs`) remain strictly unchanged.

---

## 1. Intent & Aesthetic Direction

Users with large profile libraries (e.g., 16 tuned FPS profiles) currently face a bloated card wall on `HomeOverviewPanel.vue`, zero inline popup tuning, and rigid/flat polyline curve visualizers (`StickCurveEditor.vue`, `StickVisualizer.vue`).

Applying the **unslop** design discipline alongside curated **21st.dev** patterns (`Modal Dialog id 45761`, `Area Chart id 10106`, `Radio cards id 51753`) and user references (Stick Labs Vortex 1.1 Home + Omah Pawon Split Modal):

- **Product:** Live DualSense DSP workstation for competitive players with rapid 4-slot (`P1–P4`) game launcher switching, split-pane profile settings popup, and reactive spline/polar diagrams.
- **Character:** Calm, exact, tactile, dark obsidian instrument.
- **World:** Precision hardware bench and telemetry oscilloscope — neutral graphite/paper ramps, hairline borders (`6–10%` ink), `--coral` single primary accent, `--ice` secondary trace, `--ok` status dot.
- **Moments:**
  1. Centered sculpted DualSense flanked by animated Stick Labs concentric dot-matrix polar scopes on `Home`.
  2. Omah Pawon–inspired split modal dialog (`ProfileSettingsModal.vue`) combining visual hero + 3-stat architectural block with interactive checklist rows & quick sliders.
  3. Fluid cubic-spline Curve Editor & reactive Dot-Matrix Polar Visualizer with pointer-hover crosshair HUD tooltips and directional vector illumination.
- **Signature Detail:** Concentric dot-matrix reticle + `6px` status dot + monospaced tabular coordinates.

---

## 2. Architecture & Approaches

### Selected Approach: Frontend `P1–P4` Quick-Slot Binding Layer over All Saved Backend Profiles
- A pure frontend persistence layer (`ds5_connect_slot_deck_v1` in `localStorage`) manages **4 Quick Slots (`P1`, `P2`, `P3`, `P4`)**.
- Each slot stores:
  - `slotId`: `"P1" | "P2" | "P3" | "P4"`
  - `games`: string array (`1..3` game titles per slot, e.g., `["Apex Legends"]`)
  - `activeGameIndex`: number (selected game entry inside that slot)
  - `profileName`: exact string matching a profile in `ProfileStoreSnapshot.profiles`
- Switching to slot `Px` resolves its bound `profileName` in `store.profiles`, invokes existing `switch_profile` IPC, and updates active UI state. All 16 backend profiles remain safely intact and selectable inside both any slot's modal dropdown and `Settings -> General & Profiles`.

### Rejected Alternative: Restricting Backend Store to 4 Profiles
- Mutating `src-tauri/src/profiles.rs` to cap/replace `profiles.json` at 4 entries risks losing user-calibrated `Steady Beam Treshold 1..13` setups and violates the non-destructive backend constraint.

---

## 3. Component Designs & Behavior

### 3.1 Stick Labs–Inspired Home Overview (`HomeOverviewPanel.vue` + `StickDotMatrixScope.vue`)

1. **Upper 3-Column Telemetry Stage:**
   - **Left Wing (`Left stick >`, clickable to `Sticks -> Left -> Curve`):** Interactive minimalist `StickDotMatrixScope.vue` tracking `telemetry.left_out` (`out_norm_x`, `out_norm_y`) over concentric radial dot rings, with inner deadzone halo and bold tabular percentage readout (`2%` inner DZ) centered below.
   - **Center Stage:** `"You're on P{N}"` status eyebrow + `{Active Game} · {Profile Name}` pill/sub-label + Output Route toggle (`Virtual DS4 | Pass-Thru`) above `DualSenseHeroStage.vue` (`CFI-ZCT1W` SVG with live analog movement, trigger fill slits, lightbar slits, and active keycaps).
   - **Right Wing (`Right stick >`, clickable to `Sticks -> Right -> Curve`):** Matching `StickDotMatrixScope.vue` tracking `telemetry.right_out`, bold inner DZ (`1%`), and compact RC readout (`95 → -240`) below.
2. **Lower 4-Slot Quick Launcher Deck (`P1`–`P4`):**
   - Renders exactly **4 equal-width horizontal slot cards** (`repeat(4, minmax(0, 1fr))`, wrapping to `2x2` `< 920px`).
   - Initial default seed (when `localStorage` key `ds5_connect_slot_deck_v1` is absent/empty):
     - **`P1`:** Game `Apex Legends` → bound to current `store.profiles[store.active_index].name` (or matching `Apex`/`Steady Beam` profile)
     - **`P2`:** Game `Warzone` → bound to matching `Warzone`/`CoD` profile or distinct fallback `store.profiles[min(1, len - 1)].name`
     - **`P3`:** Game `Fortnite` → bound to matching `Fortnite` profile or `store.profiles[min(2, len - 1)].name`
     - **`P4`:** Game `Delta Force` → bound to matching `Delta Force`/`DF` profile or `store.profiles[min(3, len - 1)].name`
   - **Card Anatomy:** Top header (`P1` muted mono slot ID on left; `On now` with green dot when active, or `Switch to P2` when inactive) + interactive game pill rows (`[Game Badge] Apex Legends  •` inside card, supporting 1–2 games stacked cleanly like Stick Labs `P4`).
   - **Click Interaction Rule (Exact Workflow):**
     - **Clicking an inactive slot (`Px` != active):** Calls `selectSlot(slotIndex)` → switches active backend profile (`await switch_profile`) and activates that slot cleanly (`On now`), **without** opening the popup modal yet.
     - **Clicking an active slot or clicking a game item on the ALREADY-active slot** (e.g., pressing `Apex Legends` on active `P1`): Updates `activeGameIndex` if multiple games are in that slot and **opens `ProfileSettingsModal`** immediately for that slot & active profile!
     - Accessibility: Each inactive slot card is focusable/clickable; each game row inside an active slot has `role="button"`/`<button>` semantics, plus a subtle `⚙` quick-edit button visible on slot hover/focus for keyboard convenience.

### 3.2 Omah Pawon–Style Split Profile Settings Pop-Up (`ProfileSettingsModal.vue`)

Centered modal overlay (`max-width: 780px`, `border-radius: 16px`, backdrop dim `rgba(0,0,0,0.68)` + `blur(8px)`, `Esc` / `×` / backdrop dismiss, focus trapped cleanly within dialog on open, enter/exit ease `cubic-bezier(0.22, 1, 0.36, 1)` obeying `prefers-reduced-motion`). Uses pure surface elevation (`--panel`, `--well`, `1px` `--line-hi` hairline border; zero neon glow blobs).

1. **Left Column (~42% width):**
   - **Slot & Game Preview Card (`border-radius: 12px`):**
     - Top-left status pill (`Active · P1` / `Slot P2`), stylized monogram/game artwork tile (`APEX`, `WZ`, `FN`, `DF` derived from active game title), plus a **live miniature curve & dot-matrix spark preview** reflecting the bound profile's live `curve_mode`, `deadzone`, and `rc_filter`!
   - **3-Column Stats Block directly beneath preview card:**
     1. `{rightDZ}% / {leftDZ}%` (`Deadzone`)
     2. `{rcIdle} → {rcMax}` (`RC Filter` or `Bypass`)
     3. `{Virtual DS4 | Pass-Thru}` (`Output`)
2. **Right Column (~58% width):**
   - **Header:** Accent category eyebrow (`{SlotId} · Profile Settings`), bold headline (`{Active Game Title}`, e.g. `Apex Legends`), muted sub-line (`{Bound Profile Name}`). Close `×` button top-right.
   - **Bound Profile & Output Route Selectors (Omah Pawon pill cadence):**
     - Profile selector `<select>` listing all `store.profiles` (`1..N`) so the user can swap which saved tuning profile `Slot P1` activates.
     - Tactile pill row: Output Route (`Virtual DS4 | Pass-Thru`) + Stick Curve Mode (`Linear | Precision | Fast | Custom`).
   - **Quick-Tune Sliders (Right Aim Stick):**
     - `Deadzone Inner` (`0%`–`25%`, updates `right_stick.deadzone.inner`) with live badge and `--slider-pct` fill.
     - `Y-Recoil (Anti-Recoil)` (`0%`–`15%`, step `0.2%`, updates `right_stick.point_adjustment.y_offset`; moving slider above `0%` auto-enables `point_adjustment.enabled` unless user toggles Point Adj OFF).
   - **Interactive Hardware Checklist Rows (Omah Pawon `Pelengkap` bordered stack):**
     - Crisp checkbox toggle + title left + live setting meta right:
       1. **RC Filter & Snapback Guard** (toggles `right_stick.rc_filter.enabled` + `snapback_filter.enabled`; right readout `95 → -240` or `Bypass`).
       2. **Point Adjustment (AR & AA)** (toggles `right_stick.point_adjustment.enabled`; right readout `+Y% · AA%`).
       3. **Bit Zones (Radial & 8-Dir)** (toggles `right_stick.bit_zones.enabled`; right readout `Active` / `Bypass`).
       4. **Gyro Aim Assist** (toggles `gyro.enabled`, defaulting `output_mode = "stick_fusion"` if turning ON from `"off"`; right readout `Stick AA` / `Mouse` / `Hybrid` / `Off`).
   - **Game Slot Tags / Rename Field (Omah Pawon `Catatan` field):**
     - Single clean text input editing the slot's game tag(s) (comma-separated, max 2–3 games e.g. `Apex Legends` or `Apex Legends, Ranked`, validated cleanly via `profileSlotMeta.ts` helper).
   - **Sticky Modal Footer Bar:**
     - Left: Slot quick-switch steppers `[< P1 >]` (cycles slots `P1..P4` right inside popup) + Secondary action `[Tune Full Curve →]` (navigates directly to `Sticks -> Right -> Curve` and closes modal).
     - Right: Secondary `[Clone]` + Primary CTA button **`Save & Apply`** (commits slot game metadata + flushes `syncStickConfig(true)` / `syncGyroConfig(true)` / `save_profiles` and closes popup cleanly).

### 3.3 Dynamic Curve & Polar Diagrams (`diagramGeometry.ts`, `StickCurveEditor.vue`, `StickVisualizer.vue`, `AnalogModulePanel.vue`)

Eliminates flat static polyline segments and lifeless square dishes:

1. **Smooth Spline & Differential Shading (`diagramGeometry.ts`):**
   - Add pure helper `buildSmoothSplinePath(samples, mapX, mapY)` implementing **monotone cubic Hermite interpolation** (`Fritsch-Carlson` slopes) across sampled curve points so rendered paths glide smoothly without overshoot or flat corners.
   - Add pure helper `evaluateCurveHoverAt(samples, normX)` returning interpolated `{ x, y, slope, rawByte }` for pointer crosshair telemetry.
   - Add pure helper `buildPolarDotMatrix(rings, spokes, activeVec)` returning precomputed radial lattice coordinates with proximity illumination weights `[0..1]` so JS animation stays allocation-light at 60Hz.
2. **Upgraded `StickCurveEditor.vue` (`Sticks -> Curve` & `Triggers`):**
   - Uses expanded aspect ratio (`viewBox 0 0 320 264`) with radial dark optic vignette backdrop (`radialGradient`), subtle minor gridlines, clean inline axis labels, and full-width fit inside `.dual-scopes`.
   - Renders `1:1` diagonal identity reference + shaded differential comparison envelope (`buildDeviationBandPath` filled subtly warm `--coral` above diagonal / `--ice` below diagonal) + soft vertical gradient area under the smooth spline (`buildSmoothSplinePath`).
   - **Interactive Pointer Hover Crosshair & Dynamic HUD Pill:** Hovering anywhere over the plot area (`@pointermove`, `@pointerleave`) draws precision vertical/horizontal hairline guides, glowing snap marker on the spline, and updates the floating telemetry pill (`In X% → Out Y% · ×Gain · B{0..255}`); dragging in `Custom` mode gives haptic-feeling animated handle rings (`transition: transform/stroke var(--dur-fast) var(--ease-ui)`), clicking on/near the spline while in Custom mode adds a new interior control point cleanly (up to 10 points total), and live controller deflection renders a pulsing coral/ice orb sliding along the curve.
3. **Upgraded `StickVisualizer.vue` (`Sticks -> Curve` & shared `StickDotMatrixScope.vue`):**
   - Replaces plain static crosshairs with the **Stick Labs concentric dot-matrix lattice** (`buildPolarDotMatrix`) whose dots subtly brighten along the deflected stick vector, framed by an outer 360° graduated tick ring.
   - Renders directional force sector glow arc (`buildDeadzoneWedgePath`), smooth fading 14-point velocity comet ribbon (`motionTrail`), circularity trace ring, and live deflection vector + orb.
4. **Upgraded `AnalogModulePanel.vue` Transfer Graphs:**
   - Applies `buildSmoothSplinePath` + pointer-hover crosshair & readout pill to `Sensor Transfer & Diagonal Balance` and `Trigger Sensor Transfer & Pull Response` using shared `diagramGeometry.ts` helpers so all response charts share consistent craft.

### 3.4 Complete EN / ID / JA Localization
- Every new key under `slots.*`, `modal.*`, `home.*`, `curveEd.*`, and `stickVis.*` is added with exact placeholder & tone parity to [`en.ts`](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/src/i18n/locales/en.ts), [`id.ts`](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/src/i18n/locales/id.ts), and [`ja.ts`](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/src/i18n/locales/ja.ts), enforced by `tests/i18n.test.ts`.

---

## 4. Boundaries & Constraints Left to Builder
- Exact SVG pixel offsets, responsive CSS grid tracks at `1280x760` and `1020x700`, and localStorage JSON versioning details follow existing `themes.ts` / `styles.css` patterns (`cubic-bezier(0.22, 1, 0.36, 1)`, 4px scale, `--slider-pct` fill).
- Existing legacy `profileGameMap` keys are preserved without breaking `Settings -> General` game tag input (`settings.vue`).
- Pre-existing uncommitted `src-tauri/src/profiles.rs` edit stays untouched.
