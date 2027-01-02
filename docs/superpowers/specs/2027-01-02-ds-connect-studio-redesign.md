# DS Connect — Studio Workstation & Dynamic Telemetry UI Redesign Spec

**Date:** 2027-01-02  
**Target Scope:** `ds5-connect/src/` frontend presentation layer, bundled offline fonts, i18n dictionary (`en` / `id` / `ja`), tabbed Settings hub, responsive workspace grid, tactile button/control craft, and instrument-grade dynamic SVG diagrams/curves/gauges.  
**Design References:** `21st.dev` ([Linear Settings](https://21st.dev/ref/live-screen-linear/3b1597fa14da9330), [Obvious Preferences](https://21st.dev/ref/live-screen-obvious/946307dc377f1230), Button `138`, Segmented Control `34763`, Preferences Card `30553`, Switch List Card `29793`, Gauge `50438`) + `unslop` craft & CJK typography rules.

---

## 1. Intent, Constraints & Non-Goals

### Why
Live inspection of `DS Connect` screenshots highlights five core UX/visual failures:
1. **Left rail overflow & clipping:** Packing `Inputs`, `Hardware`, `Interface`, `MiniDualSenseMonitor`, and `Active Profile` into one `252px` rail pushes the active profile dropdown/buttons off the bottom of `1020×700`–`1340×840` windows.
2. **Cramped controls vs. empty dead voids:** Left control strips jam sliders tightly in narrow columns while the right-hand scope stages leave ~40% vertical dead space beneath preset bars (especially on Stick Curve, Gyro, Bit Zones, and Analog Modules).
3. **Flat, uniform controls:** Action buttons, steppers, toggles, and presets share nearly identical `1px` borders with weak hierarchy and cramped padding.
4. **System fallback typography:** CSS declares `"Plus Jakarta Sans"` and `"IBM Plex Mono"`, but CSP (`default-src 'self'`) blocks external fonts and no local font assets are bundled, causing fallback to system UI fonts (`Segoe UI` / legacy CJK fallback).
5. **Static black diagram boxes:** Curves, stick circles, gyro attitude/traces, angle wheels, bit-zone radars, trigger gauges, and sensor linearity charts look like flat dark boxes with plain thin polylines.

### Hard Constraints & Non-Goals
- **Zero backend / DSP mutation:** Do **not** alter `src-tauri/src/*.rs`, DSP formulas, Tauri IPC signatures, `profiles.json` schema, or any setting value defaults/ranges.
- **Zero lost controls:** Every control, preset, telemetry metric, and simulation control present today remains accessible.
- **Preserve existing animations:** Keep `MiniDualSenseMonitor.vue`, `HairlineConsole.vue` (`ds5ThreeStage.ts` interactive 3D controller stage), `LightbarPanel.vue` live LED ring preview animation, `.just-applied` micro-flash feedback, and `apply-toast` notifications functionally intact.
- **Zero continuous idle animation bloat:** New diagram trails, ticks, area envelopes, and gauges update reactively on telemetry/pointer events without adding idle `requestAnimationFrame` loops that burn GPU power when idle.
- **Offline CSP compliance:** Strict `default-src 'self'` CSP in `tauri.conf.json` must remain intact; all fonts are bundled locally via npm (`@fontsource-variable/*`).
- **Windowed-first layout target (`Design call`):** Optimize layout proportions, font legibility, card grouping, and vertical rhythm first for comfortable **non-maximized desktop windows (`1200×760` to `1340×840`)** while fitting cleanly down to `1020×700` without sidebar clipping or giant dead zones.
- **Zero performance regression:** Pure lightweight reactive SVG + CSS only (`zero` continuous background `feGaussianBlur` filters, `zero` extra `requestAnimationFrame` loops when idle) so runtime CPU/GPU remains ultra-light.

---

## 2. Offline Typography & CJK Compliance (`EN` / `ID` / `JA`)

### Local Bundled Font Stack
Install and import in `src/main.ts`:
- `@fontsource-variable/geist` (`"Geist Variable"`) — primary UI sans for English & Bahasa Indonesia (`weights 400, 500, 600`; tabular numbers enabled for controls).
- `@fontsource-variable/jetbrains-mono` (`"JetBrains Mono Variable"`) — numeric figures, telemetry readouts, `Hz` / `°` / `%` / DS4 bytes (`font-variant-numeric: tabular-nums`).
- `@fontsource-variable/noto-sans-jp` (`"Noto Sans JP Variable"`) — Japanese script family with real `400`, `500`, `600`, `700` weights.

CSS family rules (`src/styles.css`):
- Default (`en`, `id`):
  - `--sans: "Geist Variable", "Segoe UI", system-ui, sans-serif;`
  - `--mono: "JetBrains Mono Variable", "Cascadia Mono", ui-monospace, monospace;`
- Japanese (`:root[data-lang="ja"]` + `document.documentElement.lang = "ja"`):
  - `--sans: "Noto Sans JP Variable", "Geist Variable", "Hiragino Sans", "Yu Gothic UI", sans-serif;`
  - `--mono: "JetBrains Mono Variable", "Noto Sans JP Variable", "Cascadia Mono", ui-monospace, monospace;` *(Design call: ensures Japanese glyphs inside Mono voice never fall back to jagged legacy Windows CJK fonts while numbers stay JetBrains Mono.)*
  - Line height `1.55` for body copy, `letter-spacing: 0` on small/body labels, headings/card titles allowed `font-weight: 600`, zero faux `italic`, `line-break: strict`, and `text-wrap: balance` on headings.

---

## 3. Multi-Language System (`English`, `Indonesia`, `日本語`)

### Architecture
Create standalone frontend localization module:
- `src/i18n/index.ts`: exports `LocaleCode = "en" | "id" | "ja"`, `LOCALE_OPTIONS`, `locale` reactive ref persisted in `localStorage` (`ds_connect_locale_v1`, default `"en"`), `setLocale(code)` (updates `<html lang="...">`, `<html data-lang="...">`, and `localStorage`), and `t(key, params?)` helper.
- `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`: typed flat-or-namespaced dictionaries matching key parity enforced by TypeScript (`type Messages = typeof en`).

### Coverage Rules
- Translate **100%** of UI chrome, navigation labels, sub-tabs, card headers, slider/stepper labels, preset hints, cautions, Settings pages, toast confirmations, and diagram axis/legend labels cleanly across all three languages (`en`, `id`, `ja`).
- **Rust preset metadata & runtime diagnostics (`Design call`):** Built-in static preset descriptions (`curvePreset`, `gyroPreset`, `modulePreset` / `triggerPreset` / `switchPreset` summary fields) translate smoothly via frontend lookup keyed by preset `id` / `kind` (falling back to the Rust string when custom/unknown). User-defined profile names, backend `preset.name`, device names, and dynamically formatted backend errors/reasons (`telemetry.last_error`, `lastProbeResult.reason`, `usbStatus.message`) stay verbatim English without altering `src-tauri/`.
- Follow `unslop` copy discipline:
  - No exclamation marks (`!` / `!!`), no emoji icons inside UI labels, no trailing periods on short headings/buttons/labels.
  - Japanese uses full-width punctuation (`、。「」`) cleanly in multi-sentence descriptions and keeps technical symbols (`Hz`, `LSB`, `ViGEm`, `HidHide`, `DS4`, `TMR`, `ADS`, `PCHIP`) untranslated where natural.
- Keep user-saved profile names and Rust-supplied `preset.name` / hardware telemetry device names verbatim from backend (`StoreSnapshot` / `TelemetryFrame`).

---

## 4. Navigation Restructuring & Unified `Settings` Hub

### Left Navigation Rail (Slim Workstation Rail)
Refactor left rail in `src/App.vue` (`252px` docked / `240px` compact) to eliminate overflow/clipping at `700px+` viewport heights:
1. **Brand Header:** Flat monochrome-friendly brand mark + `DS Connect` + concise role subtitle.
2. **Hardware Telemetry Pill Card (`hw-unit`):** Connected controller name (or `Simulator`), clickable host polling `Hz` pill (navigates straight to `Settings -> Hardware & USB`), and crisp status dots/labels for `ViGEm` and `HidHide`.
3. **Primary Daily-Tuning Nav (flat quiet list, no multi-group accordion clutter):**
   - `Right Stick` (`% DZ` tag)
   - `Left Stick` (`% DZ` tag)
   - `Triggers` (`Hair % / Analog / Turbo` tag)
   - `Bumpers` (`Anti-Drop / Raw / Turbo` tag)
   - `Gyro` (`Route / Off` tag)
   - `Lightbar` (`Mode` tag)
   - *Subtle `1px` separator*
   - `Settings` (unified icon + current theme/language badge; navigates to the 3-tab `Settings` workspace)
4. **`MiniDualSenseMonitor.vue`:** Compact balanced height cleanly stacked above Profile Dock (existing live button/stick/trigger/LED animations untouched).
5. **`Profile Dock`:** `Active profile` header + saved state dot, profile `<select>` (with quick setup entries), **New / Rename / Del** tactile buttons, and `Virtual DS4 | Pass-Thru` sliding segmented switch. Guaranteed visible without rail clipping inside `1020×700` and `1340×840`:
   - **Minimum-window responsive rules (`Design call`):** Keep `.console-frame` 2-column even down to `minWidth: 1020` (shrinking rail width to `228px` under `1120px`, while stacking `.bench-workspace` cleanly to `1fr` inside `.bench` with inner vertical scroll rather than unpinning the rail). Below `760px` viewport height (`@media (max-height: 760px)`), compact rail gaps (`6px`), nav row height (`30px`), and cap `MiniDualSenseMonitor.vue` height (`max-height: 108px`, with a quiet collapsible header toggle if height `< 640px`) so the Profile Dock never clips.

*Note on `topbar` layout mode (`LayoutMode = "topbar"`):* When user selects `topbar` in Appearance, the top rail renders `Brand + compact telemetry + 7 primary nav icons/labels (incl. Settings) + compact Profile selector`, keeping all 4 layout presets (`Docked / Floating / Compact / Topbar`) functional.

### Unified `Settings` Workspace (`src/components/SettingsHubPanel.vue`)
Active topbar segmented sub-tabs inside `Settings` (Linear / Obvious pattern):
1. **Tab 1 — `General & Language` (`general`)**:
   - **Language Switch Card (`English` / `Bahasa Indonesia` / `日本語`)**: 3 crisp interactive locale cards/segments with script preview and instant switch (no restart needed).
   - **Active Profile & Output Mode (`Design call`):** Mirrors existing Rust commands cleanly with zero backend changes — `Active Profile Output Mode` (`Virtual DS4` vs `Native Pass-Thru`, bound directly to `set_output_mode` so it remains accessible in `Topbar` mode), profile actions (`Clone Active` via `create_profile`, `Quick Setup`, `Rename`, `Delete`), plus active storage path display (`store.storage_path`) with copy-path button & backup hint.
   - **System Diagnostics Strip:** Real-time ViGEmBus, HidHide, USB Host Hz, MCU Hz, Monitor VBlank Hz, DualSense Firmware version (`telemetry.firmware_info`) clearly grouped in aligned tabular rows.
2. **Tab 2 — `Appearance` (`appearance`)**:
   - Hosts `ThemeStudioPanel.vue` (5 curated theme concepts, Docked/Floating/Compact/Topbar layout, Matte/Tactile/Frost surface, 4/8/12px radius, Smooth/Snappy/Reduced motion, Accent swatches + custom picker, new optional **Typography Voice** override `Auto | Sans | Mono` added cleanly to `DesignPreferences` with default `"auto"`, and `HairlineConsole` 3D DualSense interactive showcase completely preserved).
3. **Tab 3 — `Hardware & USB` (`hardware`)**:
   - Consolidates **`AnalogModulePanel.vue`** and **`UsbPollingPanel.vue`** into **4 flat sub-tabs (`Design call`):** **`Stick Modules & 8K | Triggers HW | Digital Switches | USB Polling Rate`**, preserving every existing control, 3-step Auto-Detector, and direct deep-links (`StickCalibrationPanel`, `Triggers`, `Bumpers` -> `Settings -> Hardware & USB`) without nested tab-in-tab clutter.

---

## 5. Tactile Component Hierarchy & Balanced Workspace Grid (`21st` + `unslop`)

### Rhythm, Proportions & Eliminating Voids
- **Strict 4px grid:** Spacing scale `4, 8, 12, 16, 20, 24, 32`. Cards share consistent `16px–20px` padding; nested radii strictly obey `inner = outer - padding` (`ctrl 6px`, `card 10px`, `frame 14px` in precision preset).
- **2-Column Bench Balance (`App.vue` + child panels):**
  - Left controls rail widened slightly (`minmax(396px, 444px)`) with grouped **Control Cards** (`--panel` or elevated hairline card per logical group: e.g. Deadzone & Anti-Deadzone Card, Curve & Shaping Card, Axis Ratio & Stabilizer Card, Point Adjustment Card) so controls feel structured and breathable rather than an endless thin divider list.
  - Right visualization stage (`oled-stage`) uses balanced vertical flex proportions:
    1. Top header + live quick summary pills;
    2. Main Scope Grid (`dual-scopes` / `angle-top-grid` / `bz-grid`) expanding cleanly to fill available vertical room;
    3. Architectural `telemetry-strip` (4-column hairline tabular readout);
    4. `signal-summary` + **Presets Card Bar** anchored cleanly with consistent rhythm — eliminating the ~40% bottom dead area visible in the current screenshots.
- **No Unslop Violations:**
  - Single neutral graphite/slate/warm/ink ramp per theme in `src/themes.ts`, 3 clear text tiers (`--text`, `--text-2`, `--muted`), 1 primary accent (`--coral` / custom swatch) + semantic `--ok`/`--warn`/`--ice` only for signal states.
  - Zero glowing drop-shadows, zero neon borders, zero emoji decoration icons, zero uppercase `LETTER-SPACED` headers (use calm sentence-case `12px–13px` labels with `500` weight).

### Redesigned Control Elements (`src/styles.css` + Vue Components)
- **Buttons (`Origin UI 138` inspired):**
  - `.btn` (Secondary): raised `--panel-2` surface, `--line-hi` hairline border, subtle `inset 0 1px 0 var(--bevel-hi)` top edge, `32px–34px` unified height, smooth `transform: scale(0.98)` press.
  - `.btn-primary`: solid high-contrast primary (`--solid-light` fill, `--ink-dark` bold-500/600 ink on dark; inverse dark fill on light) reserved strictly for active presets / main Apply actions.
  - `.btn-accent`: accent tint (`--accent`) only on high-priority triggers (`Start Auto-Detect`, `Apply`, active confirm).
  - `.btn-ghost`: borderless quiet action collapsing cleanly to `--panel-2` hover.
- **Segmented Controls (`Halaska 34763` inspired):**
  - `.seg-group`: recessed `--well` track (`padding: 3px`, `1px` `--line` hairline), active `.seg-btn.active` lifts with `--panel-2` + `--line-hi` border + subtle top bevel (`inset 0 1px 0 var(--bevel-hi)`), clean animated indicator highlight across segments without bounce overshoot (`cubic-bezier(0.22, 1, 0.36, 1)`).
- **Switches & Cards (`Switch List Card 29793` / `Preferences Card 30553`):**
  - Toggle switches replace scattered raw checkboxes in feature headers & Settings rows (accessible `role="switch"` + `:aria-checked`, smooth pill thumb).
- **Numeric Stepper (`ValStepper.vue`):**
  - Unified composite pill (`[ - | value | + ]`) inside a single `--well` capsule with crisp `1px` divider hairlines and tabular monospace value — clean 1-step `-` / `+` clicks without scattered detached `20×20` boxes.
- **Topbar Chrome:**
  - Cleaner workspace header displaying current view title / Stick sub-tabs on the left, live tabular Telemetry Pills (`RC`, `Snapback`, `Angle`, `Mon Hz`) + 1-click **Quick Language pill (`EN / ID / JA`)** + **Theme pill** on the right.

---

## 6. Dynamic Instrument Diagrams, Circles, Curves & Gauges

All existing interactive inputs (point dragging, simulated pointer aiming, calibration arcs, slider sync) stay 100% intact. Every static SVG plot upgrades into a cohesive precision telemetry instrument driven purely by reactive Vue state (`<svg>` gradients/defs using theme CSS vars `--coral`, `--ice`, `--ok`, `--warn`, `--scope-*` so they automatically adapt to all 5 Light & Dark themes):

1. **`StickCurveEditor.vue` (Response Curve Scope):**
   - Subtle `<linearGradient>` shaded area envelope beneath the plotted curve + optional subtle dotted coordinate matrix (`10%` minor grid ticks + `25%` major axes labeled `0..100`).
   - Shaded **Inner Deadzone** (`0 → inner`) and **Anti-Deadzone Floor** bands rendered directly on the axes so deadzone adjustments show immediate spatial meaning.
   - Live crosshair dashed projections to the exact operating coordinate `(r_normalized, r_curved)` plus an inline floating monospace HUD badge showing live **`Input % → Output %`** and local curve gain (`×gain`).
   - Tactile PCHIP draggable nodes (`r=5` outer halo ring on hover/drag, crisp inner core) and clean inline preset row alignment.

2. **`StickVisualizer.vue` (Polar Aim Scope):**
   - Graduated **360° Polar Compass Reticle** (outer tick ring every `15°` with cardinal degree markers `0°/90°/180°/270°` and soft inner radial zone rings).
   - Visualized **Deadzone / Anti-Deadzone rings** tinted subtly inside center, plus outer **Circular vs Raw Square** boundary polygon clearly contrasted.
   - **Motion Vector Trail:** Watch `(out_norm_x, out_norm_y)` and retain a fixed ring-buffer of the last `14` active coordinates (only appended on actual stick coordinate change — **zero idle timer/RAF**) drawn as a fading tapered SVG polyline trail behind the live crosshair, plus a thin vector chord connecting Raw phantom dot to Processed Output target.
   - Live 72-sector rim circularity points rendered cleanly with hover/summary coverage arc.

3. **`TriggerVisualizer.vue` (Segmented Tick-Arc Gauge — inspired by `Gauge 50438`):**
   - Replace flat thick SVG circles with a **41-Tick Radial Sweep Arc (`260°` sweep)**: individual radially-oriented instrument ticks that illuminate progressively up to live `out_norm`, switching cleanly from `--ice` to `--coral` past the live **Actuation / Rapid Trigger** tick threshold.
   - Dedicated inner raw-stroke trace needle/dot + distinct **Peak-Hold marker tick** (`~900ms` hold timestamp reset on higher stroke, checked passively on stroke changes / `setTimeout` cleanup without idle loop!) + prominent tabular `%` center figure and crisp `Raw → Out` sub-readout.

4. **`GyroPanel.vue` (`Horizon & Aim Vector` + `Rate Trace`):**
   - **Left (`Horizon & Aim Vector`)**: Transform plain circle into a clipped **Attitude Horizon Scope** (`clipPath` inside inner bezel): rotating bank degree arc around perimeter, moving vertical pitch-ladder ticks (`-20°, -10°, +10°, +20°`), tilted artificial horizon line driven by `tilt_pitch_deg` / `tilt_roll_deg`, plus glowing crisp Aim Injection Vector arrow & reticle.
   - **Right (`Rate Trace ±180°/s`)**: Dual-channel **Shaded Area Oscilloscope** with soft gradient fill under active `Yaw` (`--coral`) & `Pitch` (`--ice`) waveforms, calibrated horizontal zero/±90/±180 graticule ticks, inline RMS/Peak `°/s` live corner tag, and balanced **Gyro FPS Presets + Telemetry Cards** aligned below so zero dead void remains.

5. **`StickFilterPanel.vue` (`RC Velocity Curve` + `Snapback Oscilloscope`):**
   - **RC Velocity Curve (`0..128`):** Split **Bi-Polar Shaded Area Fill** around `0` baseline (`+RC Smooth` translucent ice envelope upward, `-RC Lead` translucent coral envelope downward), fine velocity ticks (`0, 16, 32, 64, 96, 128`), vertical live velocity beam + numeric operating gain HUD (`vel` & `effective_rc_value`), and tactile draggable `Idle / P1 / P2 / Max` anchors.
   - **Snapback Waveform Scope:** Shaded safe/suppression zone envelopes (`±Release Thr`, `±Max Rebound`), subtle horizontal time graticule, dim raw bounce trace (`30%`) vs solid stabilized filtered waveform, plus aligned live trigger counter badge.

6. **`StickAnglePanel.vue` (`8-Way Polar Compass Wheel`):**
   - Replace flat outer circle with an **Angular Sector Wedge Map**: shaded octant tolerance/deadzone petals cleanly showing each anchor's deadzone (`°`) & snap-width cone directly around the wheel, compass degree tick marks (`15°` ticks + `45°` cardinal/diagonal indices), vector chord from raw dot to angle-corrected reticle, and clean aligned 4-card readout below (`16-Bit Coords`, `Norm XY`, `Angle Shift`, `Magnitude`).

7. **`StickBitZonesPanel.vue` (`Radial + 8-Dir Polar Radar`):**
   - Tinted concentric annulus zones (`FULL 16b` inner clarity -> `14b` -> `12b` -> `10b` outer damping) with smooth feather-blend ring halos, symmetric translucent cyan straight corridors (`Base` / `Combat` live blend), 360° perimeter tick graduations, **fading motion trail** on live stick cursor, and unified bottom Layer Summary / Effective Bit Depth / DS4 Bytes telemetry deck eliminating right-column bottom space.

8. **`StickCalibrationPanel.vue` & `AnalogModulePanel.vue` (`Rim 72-Sector Radar` & `Linearity Transfer Graph`):**
   - **`StickCalibrationPanel.vue`**: 72-sector radial spoke deviation gauge showing per-sector radius error relative to `100%` target circle (`--ok` inside tolerance, `--warn` where rim clips/overshoots) + sweeping active sector cursor.
   - **`AnalogModulePanel.vue` (`Sensor Linearity` & `Trigger Transfer`)**: Shaded error-band polygon between `1:1 Target` and `Equalized Out`, graduated tick axes (`0%, 25%, 50%, 75%, 100%`), crisp curved vector paths, and balanced preset/diagnostic layout.

---

## 7. File Organization & Builder Boundaries

### Expected New / Modified Frontend Files
- `ds5-connect/package.json`: add `@fontsource-variable/geist`, `@fontsource-variable/jetbrains-mono`, `@fontsource-variable/noto-sans-jp`.
- `ds5-connect/src/main.ts` & `ds5-connect/index.html`: import bundled fonts cleanly; initialize saved `<html lang>` & locale early.
- `ds5-connect/src/i18n/index.ts` & `src/i18n/locales/{en,id,ja}.ts`: localized dictionaries + reactive `t()` & `setLocale()`.
- `ds5-connect/src/styles.css` & `src/themes.ts`: updated font variables, CJK `:root[data-lang="ja"]` rules, unslopped neutral ramps, tactile `21st` buttons/segmented tracks/switches/steppers, unified `.ctrl-card` control grouping, responsive `.bench-workspace` grid balance, and non-clipped `.hw-rail`.
- `ds5-connect/src/components/ValStepper.vue`: unified capsule numeric stepper (`- | val | +`).
- `ds5-connect/src/components/NavIcon.vue`: add `settings` / `globe` clean `16×16` `stroke-width: 1.5` icons matching the existing set.
- `ds5-connect/src/components/SettingsHubPanel.vue`: unified 3-tab `Settings` view (`General & Language`, `Appearance`, `Hardware & USB`).
- `ds5-connect/src/components/`: `StickCurveEditor.vue`, `StickVisualizer.vue`, `TriggerVisualizer.vue`, `GyroPanel.vue`, `StickFilterPanel.vue`, `StickAnglePanel.vue`, `StickBitZonesPanel.vue`, `StickCalibrationPanel.vue`, `AnalogModulePanel.vue`, `BumperPanel.vue`, `LightbarPanel.vue`, `ThemeStudioPanel.vue`, `UsbPollingPanel.vue`, `App.vue` (reorganized layout, localized copy, upgraded SVG diagrams, untouched animation engines).

### Left to the Builder (Planned During `writing-plans`)
- Exact CSS hex refinements per `themeId` (`obsidian-studio`, `braun-atelier`, `nordic-pane`, `instrument-mono`, `paper-swiss`) ensuring `>= 4.5:1` contrast in both Light and Dark themes.
- Exact key-by-key Indonesian and Japanese translation strings, verified with `vue-tsc --noEmit` key-parity type checking and Playwright/UI build checks.
- Responsive breakpoint tuning for `1020×700` minimum window vs `1340×840` default window and `topbar` shell layout.
