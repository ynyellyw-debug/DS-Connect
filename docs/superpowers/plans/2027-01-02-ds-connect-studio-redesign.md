# DS Connect — Studio Workstation & Dynamic Telemetry UI Redesign Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` or `superpowers:executing-plans` to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Redesign the entire `ds5-connect` Vue 3 desktop UI with bundled offline fonts (`Geist Variable`, `JetBrains Mono Variable`, `Noto Sans JP Variable`), tactile `21st` button/segmented/switch controls, 3-language localization (`en` / `id` / `ja`), a slim unclipped navigation rail + 3-tab `Settings` hub, windowed-first balanced layouts (`1200×760`–`1340×840`, scaling cleanly to `1020×700`), and dynamic instrument-grade SVG diagrams/curves/gauges — while leaving Rust backend logic, DSP settings, and controller/LED animations untouched.

**Architecture:** Extract localization (`src/i18n/`) and theme/typography prefs (`src/themes.ts`, `src/styles.css`) first so every panel shares the same design tokens, bundled WOFF2 font stacks, tactile button classes, and reactive `t()` API. Consolidate system/hardware/theme settings into `SettingsHubPanel.vue` (`General & Language`, `Appearance`, `Hardware & USB` 4 flat sub-tabs) inside `App.vue`'s slimmer workspace frame, then upgrade each telemetry visualizer into lightweight pure-SVG shaded curves, polar trails, attitude dials, and segmented 41-tick gauges driven strictly by existing reactive telemetry/props without idle `requestAnimationFrame` loops.

**Tech Stack:** Vue 3.5 (`<script setup lang="ts">`), Vite 6, TypeScript ~5.6 (`vue-tsc`), Tauri 2 (`src-tauri` Rust unchanged), Node `v26` built-in test runner (`node --test`), `@fontsource-variable/geist`, `@fontsource-variable/jetbrains-mono`, `@fontsource-variable/noto-sans-jp`.

**Spec:** [2027-01-02-ds-connect-studio-redesign.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-02-ds-connect-studio-redesign.md)

## Global Constraints

- Zero modifications to `src-tauri/src/*.rs` runtime DSP math, ViGEm/HidHide pipeline, Tauri IPC command names/payloads, or `profiles.json` schema (`profiles.rs` and `StickBitZonesPanel.vue` pre-existing Treshold 13 work stays intact).
- Zero loss of existing controls, sliders, presets, simulation inputs, `MiniDualSenseMonitor.vue`, `HairlineConsole.vue` (`ds5ThreeStage.ts`), `LightbarPanel.vue` live LED preview, `.just-applied` flashes, or `apply-toast`.
- Strict `default-src 'self'` CSP in `ds5-connect/src-tauri/tauri.conf.json`: zero external CDN stylesheet/font requests; bundle `@fontsource-variable/*` locally.
- Prioritize crisp non-maximized windowed ergonomics (`1200×760`–`1340×840`, min `1020×700`): zero clipped `Active profile` dock on left rail and zero empty vertical dead bands under right-side charts.
- Lightweight GPU/CPU performance: zero continuous idle `requestAnimationFrame` polling, zero `feGaussianBlur` SVG filter chains, zero unbounded arrays.
- Copy hygiene: zero `!` / `!!`, zero emoji UI icons, zero trailing periods on headings/buttons/labels; Japanese uses `Noto Sans JP Variable`, `line-break: strict`, `letter-spacing: 0`, weight `600` headings, and full-width `。、「」` for multi-sentence notes.
- Notice on branch hygiene: keep pre-existing uncommitted work in `src-tauri/src/profiles.rs` & `src/components/StickBitZonesPanel.vue` isolated until intentionally verified/committed, or commit only task files explicitly by path.

## Review Focus

1. **CSP Font Loading & Japanese Mono Fallback (`Task 1`, `Task 6`):** Verify `dist/assets/*.woff2` bundle locally without external HTTP requests and confirm `--mono` cascades through `"Noto Sans JP Variable"` when `data-lang="ja"` + `data-typo="mono"` so Japanese text never falls back to legacy Windows CJK fonts.
2. **Non-Maximized & Min-Window `1020×700` Profile Dock Visibility (`Task 3`, `Task 6`):** Verify `.console-frame` remains 2-column down to `1020×700` and `Active profile` dock (`select` + `New/Rename/Del` + `Virtual DS4 / Pass-Thru`) has `bottom <= viewportHeight` without scrolling `.hw-rail`.
3. **Topbar Layout & Deep-Link Continuity After Moving Utilities into `Settings` (`Task 3`, `Task 6`):** Verify `Topbar` mode still exposes Settings/Profile/Output Mode controls cleanly and `HW →` deep-links from `Triggers`, `Bumpers`, and `Calibrate` route directly into the matching `Settings -> Hardware & USB` sub-tab (`triggers` / `switches` / `sticks`).
4. **Tri-Lingual (`en`/`id`/`ja`) Dictionary Parity & Overflow Safety (`Task 2`, `Task 6`):** Automated `node --test` verifies identical key sets across `en.ts`/`id.ts`/`ja.ts`, placeholder parity, zero `!`/emoji leaks, and Playwright UI check verifies longer Indonesian/Japanese labels never wrap into overflowing/clipped buttons.
5. **Lightweight Reactive SVG Guards (`Task 4`, `Task 5`, `Task 6`):** Verify motion trail buffers cap cleanly (`<= 14` points), Trigger peak-hold timers clean up on unmount without idle intervals, and zero heavy SVG filters or new `requestAnimationFrame` loops exist in refactored components.

---

### Task 1: Bundle Offline Fonts, Design Tokens, Tactile `21st` CSS System & `ValStepper` Capsule

**Files:**
- Modify: `ds5-connect/package.json` (add 3 `@fontsource-variable/*` deps)
- Modify: `ds5-connect/index.html`
- Modify: `ds5-connect/src/main.ts`
- Modify: `ds5-connect/src/themes.ts`
- Modify: `ds5-connect/src/styles.css`
- Modify: `ds5-connect/src/components/ValStepper.vue`
- Modify: `ds5-connect/src/components/NavIcon.vue`
- Test: `ds5-connect/tests/design-tokens.test.ts`

**Interfaces:**
- Consumes: `DesignPreferences` (`ds5-connect/src/themes.ts`).
- Produces:
  - `export type TypographyVoiceMode = "auto" | "sans" | "mono"` and `typographyVoice: TypographyVoiceMode` field on `DesignPreferences` (default `"auto"`, gracefully migrating v2 `localStorage` entries lacking it).
  - Global CSS tokens (`--sans`, `--mono`, `--text-2`, `--ctrl-h`, `.ctrl-card`, `.btn`, `.btn-primary`, `.btn-accent`, `.btn-ghost`, `.seg-group`, `.seg-btn`, `.switch-pill`, compact `.val-stepper` capsule) and `:root[data-lang="ja"]` CJK typography rules.
  - `NavIcon` supporting `"settings"` and `"globe"` (`16×16` `stroke-width="1.5"`).

- [ ] **Step 1: Write failing design-token & theme migration unit test**

Create `ds5-connect/tests/design-tokens.test.ts` importing stripped TypeScript cleanly under Node v26:
- Assert every `ThemeConcept` defines distinct `--text`, muted contrast helpers, and `recommend` values.
- Assert migrating stored v2 JSON missing `typographyVoice` falls back cleanly to `"auto"`, and `TypographyVoiceMode` (`"auto" | "sans" | "mono"`) maps cleanly to `data-typo` (`concept.typoVoice` vs explicit override).
- Assert `styles.css` defines `:root[data-lang="ja"]`, `"Noto Sans JP Variable"` inside both `--sans` and `--mono` Japanese overrides, `.ctrl-card`, and zero `!important` on glow/backdrop rules.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\design-tokens.test.ts'`
Expected: FAIL (`typographyVoice` not on `DEFAULT_DESIGN_PREFS` / missing `:root[data-lang="ja"]`).

- [ ] **Step 3: Install bundled font packages cleanly**

Run in `d:\Web Project\Gamesir to DS5\ds5-connect`:
`npm.cmd install @fontsource-variable/geist @fontsource-variable/jetbrains-mono @fontsource-variable/noto-sans-jp`
Verify all 3 resolve under `node_modules/@fontsource-variable/*`.

- [ ] **Step 4: Wire offline fonts and `DesignPreferences.typographyVoice` + unslopped neutral ramps**

- Import font entry CSS inside `src/main.ts` (`@fontsource-variable/geist`, `@fontsource-variable/jetbrains-mono`, `@fontsource-variable/noto-sans-jp`) before `./styles.css`.
- Update `src/themes.ts`: add `TypographyVoiceMode = "auto" | "sans" | "mono"`, `typographyVoice: "auto"` in `DEFAULT_DESIGN_PREFS`, backfill `"auto"` in `loadDesignPrefs()`, resolve `root.dataset.typo = prefs.typographyVoice === "auto" ? concept.typoVoice : prefs.typographyVoice` inside `applyDesignPrefsToRoot()`, add `--text-2` secondary neutral text token across all 5 `ThemeConcept` entries for true 3-tier text contrast (`--text`, `--text-2`, `--muted`).

- [ ] **Step 5: Overhaul `src/styles.css`, `ValStepper.vue`, and `NavIcon.vue`**

- Set bundled `--sans` / `--mono` stacks in `styles.css` and `:root[data-lang="ja"]` CJK stack (`Noto Sans JP Variable` in both `--sans` and CJK fallback slot of `--mono`, `line-height: 1.55`, `letter-spacing: 0`, `font-style: normal`, `line-break: strict`, `text-wrap: balance` on titles).
- Implement tactile `21st`-inspired buttons (`.btn`, `.btn-primary`, `.btn-accent`, `.btn-ghost`), `.seg-group`/`.seg-btn` track with bevel highlight, accessible `.switch-pill` toggle track, unified `.ctrl-card` control containers (`4px` grid spacing), windowed-first `.console-frame` keeping 2 columns (`228px` rail under `1120px`, stacking `.bench-workspace` inside `.bench`), and compact `< 760px` height rules (`minHeight: 700` safe).
- Update `ValStepper.vue` into one merged pill capsule (`[ - | value | + ]`) keeping identical `modelValue`, `min`, `max`, `step`, `precision`, `suffix`, `disabled` props and emits; add `settings` and `globe` `16×16` SVG glyphs to `NavIcon.vue`.

- [ ] **Step 6: Verify unit test and TypeScript/Vite build pass**

Run:
- `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\design-tokens.test.ts'`
- `Push-Location 'd:\Web Project\Gamesir to DS5\ds5-connect'; npm.cmd run build; Pop-Location`
Expected: PASS, WOFF2 font assets emitted in `dist/assets/`, zero TS errors.

- [ ] **Step 7: Commit Task 1 files by path**

Commit `package.json`, `package-lock.json`, `index.html`, `src/main.ts`, `src/themes.ts`, `src/styles.css`, `src/components/ValStepper.vue`, `src/components/NavIcon.vue`, `tests/design-tokens.test.ts`.

---

### Task 2: 3-Language i18n Engine (`EN` / `ID` / `JA`) & Dictionary Verification

**Files:**
- Create: `ds5-connect/src/i18n/index.ts`
- Create: `ds5-connect/src/i18n/locales/en.ts`
- Create: `ds5-connect/src/i18n/locales/id.ts`
- Create: `ds5-connect/src/i18n/locales/ja.ts`
- Test: `ds5-connect/tests/i18n.test.ts`

**Interfaces:**
- Produces:
  - `export type LocaleCode = "en" | "id" | "ja"`
  - `export const LOCALE_OPTIONS: Array<{ code: LocaleCode; nativeLabel: string; shortLabel: string; sample: string }>`
  - `export const locale: Ref<LocaleCode>`
  - `export function initLocale(): LocaleCode`
  - `export function setLocale(code: LocaleCode): void`
  - `export function t(key: MessageKey, params?: Record<string, string | number>): string`
  - `export function tPresetDesc(kindOrId: string, fallback: string): string` (maps built-in preset descriptions cleanly by ID/kind without changing Rust structs).

- [ ] **Step 1: Write failing i18n parity and copy-hygiene unit test**

Create `ds5-connect/tests/i18n.test.ts`:
- Load `en.ts`, `id.ts`, `ja.ts` and assert 100% identical key sets across all three locales (zero missing keys, zero extra stale keys, zero empty values).
- Assert identical `{placeholder}` parameter tokens in every translated string matching `en.ts`.
- Assert zero exclamation marks (`!`) and zero emoji characters across all `en`/`id`/`ja` strings (`unslop` copy hygiene), and assert `tPresetDesc` returns localized summaries for built-in IDs while gracefully returning `fallback` for custom/unknown keys.
- Assert `setLocale("ja")` switches `document.documentElement.lang` / `dataset.lang` and persists under `ds_connect_locale_v1`.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\i18n.test.ts'`
Expected: FAIL (`Cannot find module '../src/i18n/index.ts'`).

- [ ] **Step 3: Implement `src/i18n/index.ts` and typed `en.ts`, `id.ts`, `ja.ts` dictionaries**

- Cover all navigation items, profile dock labels, `Right Stick` / `Left Stick` controls, `Curve` / `RC & Snapback` / `Angle` / `Bit Zones` / `Calibrate` labels, `Triggers`, `Bumpers`, `Gyro`, `Lightbar`, `Settings` (General & Language, Appearance, Hardware & USB / Analog Modules / USB Polling), diagram legends/axis labels, and toast notifications.
- Enforce `export const id: typeof en = { ... }` and `export const ja: typeof en = { ... }` (`Record<MessageKey, string>`) so `vue-tsc` enforces compile-time parity permanently.

- [ ] **Step 4: Run test + `vue-tsc` to verify parity passes**

Run:
- `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\i18n.test.ts'`
- `Push-Location 'd:\Web Project\Gamesir to DS5\ds5-connect'; npx vue-tsc --noEmit; Pop-Location`
Expected: PASS (`0` missing keys, `0` TS errors).

- [ ] **Step 5: Commit Task 2 files by path**

Commit `src/i18n/**`, `tests/i18n.test.ts`.

---

### Task 3: Slim Unclipped Sidebar, Unified 3-Tab `SettingsHubPanel.vue`, & Balanced Shell Layout

**Files:**
- Create: `ds5-connect/src/components/SettingsHubPanel.vue`
- Create: `ds5-connect/src/utils/settingsRoute.ts`
- Modify: `ds5-connect/src/components/ThemeStudioPanel.vue`
- Modify: `ds5-connect/src/components/AnalogModulePanel.vue`
- Modify: `ds5-connect/src/components/UsbPollingPanel.vue`
- Modify: `ds5-connect/src/components/MiniDualSenseMonitor.vue`
- Modify: `ds5-connect/src/App.vue`
- Test: `ds5-connect/tests/settings-routing.test.ts`

**Interfaces:**
- Consumes: `DesignPreferences`, `applyDesignPrefsToRoot`, `t` / `locale` / `setLocale`, existing `App.vue` profile/hardware callbacks and Tauri telemetry/store state.
- Produces:
  - `SettingsHubPanel.vue` props: `initialSubTab: "general" | "appearance" | "hardware"`, `hardwareSubTab: "sticks" | "triggers" | "switches" | "usb"`, `prefs: DesignPreferences`, `store: StoreSnapshot`, `telemetry: TelemetryFrame | null`, `presets: ModulePresetInfo[]`, `triggerPresets`, `switchPresets`, `lastProbeResult`, `appliedFlashKey`.
  - `SettingsHubPanel.vue` emits: `update:subTab`, `update:hardwareSubTab`, `update:prefs`, `update:outputMode`, `create-profile`, `quick-setup`, `rename-profile`, `delete-profile`, `update-hardware-modules`, `update-hardware-triggers`, `update-hardware-switches`, `reset-switch-stats`, `start-probe`, `advance-probe`, `finish-probe`, `cancel-probe`, `usb-status-updated`, `inspect-zone`, `notify`.
  - Exported pure navigation/routing helper (`resolveSettingsTarget` & `PRIMARY_RAIL_ITEMS` inside `src/utils/settingsRoute.ts`) unit-tested cleanly.

- [ ] **Step 1: Write failing navigation/deep-link routing test**

Create `ds5-connect/tests/settings-routing.test.ts` verifying:
- Primary sidebar contains strictly the 7 concise items (`Right Stick`, `Left Stick`, `Triggers`, `Bumpers`, `Gyro`, `Lightbar`, `Settings`) — `usb`, `modules`, and `design` no longer crowd the primary rail.
- Clicking `USB Rate Hz` opens `Settings -> hardware -> usb`; clicking `Triggers HW →` opens `Settings -> hardware -> triggers`; clicking `Bumpers HW →` opens `Settings -> hardware -> switches`; clicking `Quick Theme` / `Appearance` opens `Settings -> appearance`.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\settings-routing.test.ts'`
Expected: FAIL.

- [ ] **Step 3: Build `SettingsHubPanel.vue` and update `ThemeStudioPanel.vue`, `AnalogModulePanel.vue`, `UsbPollingPanel.vue`**

- `SettingsHubPanel.vue`:
  - **General & Language**: 3-card Language Picker (`English` / `Bahasa Indonesia` / `日本語`), Active Profile & Output Mode mirror controls (`Virtual DS4 | Native Pass-Thru`, `Clone / New`, `Quick Setup`, `Rename`, `Delete` cleanly hooked to `App.vue`'s exact IPC handlers so `Topbar` mode has full control parity too), `profiles.json` path copy row, and compact ViGEm/HidHide/USB/MCU/FW Diagnostics strip.
  - **Appearance**: Embeds `ThemeStudioPanel.vue` + adds the new **`Typography Voice` (`Auto | Sans | Mono`)** control alongside Theme Concepts / Layout / Surface / Radius / Motion / Accent, preserving `HairlineConsole` 3D controller showcase intact.
  - **Hardware & USB**: 4 flat clean sub-tabs (**`Stick Modules & 8K | Triggers HW | Digital Switches | USB Polling Rate`**) rendering `AnalogModulePanel.vue` (`initialSubTab` synced without nested sub-tab bar duplication!) and `UsbPollingPanel.vue` inside full balanced workspace cards.
- Refactor control strips inside `App.vue` (`Curve`, `Triggers`) into clean grouped `.ctrl-card` blocks (`minmax(396px, 444px)` on windowed desktop) and cap `MiniDualSenseMonitor.vue` gracefully on shorter heights (`<= 760px`) while leaving its animated DualSense SVG & stick/button overlays completely untouched.
- Add 1-click quick **Language Cycle/Select pill (`EN / ID / JA`)** cleanly into `.bench-topbar` next to the quick Theme button.

- [ ] **Step 4: Run routing test + `npm.cmd run build`**

Run:
- `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\settings-routing.test.ts'`
- `Push-Location 'd:\Web Project\Gamesir to DS5\ds5-connect'; npm.cmd run build; Pop-Location`
Expected: PASS, zero TS/build warnings on interfaces.

- [ ] **Step 5: Commit Task 3 files by path**

Commit refactored shell & Settings files + routing test.

---

### Task 4: Upgrade Curves & Oscilloscopes (`StickCurveEditor.vue`, `StickFilterPanel.vue`, `AnalogModulePanel.vue` Charts)

**Files:**
- Create: `ds5-connect/src/utils/diagramGeometry.ts`
- Modify: `ds5-connect/src/components/StickCurveEditor.vue`
- Modify: `ds5-connect/src/components/StickFilterPanel.vue`
- Modify: `ds5-connect/src/components/AnalogModulePanel.vue`
- Test: `ds5-connect/tests/diagram-geometry.test.ts`

**Interfaces:**
- Consumes: unchanged component props/emits + `t()`.
- Produces: pure geometric SVG helpers (`buildAreaFillPath`, `buildDeadzoneBands`, `buildBipolarAreaPaths`, `computeLocalSlope`) inside `src/utils/diagramGeometry.ts`, testable via Node without DOM.

- [ ] **Step 1: Write failing SVG area/slope geometry test**

Create `ds5-connect/tests/diagram-geometry.test.ts` asserting:
- `buildAreaFillPath(samples, pad, plot)` produces closed valid SVG `M ... L ... L ... Z` polygons flush against the curve baseline (`0%`).
- `buildBipolarAreaPaths` cleanly separates positive (`+RC Smooth`) and negative (`-RC Lead`) fill regions crossing the zero velocity line cleanly.
- `computeLocalSlope` handles clamped zero/near-zero inputs safely without `NaN` / `Infinity`.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\diagram-geometry.test.ts'`
Expected: FAIL.

- [ ] **Step 3: Upgrade `StickCurveEditor.vue`, `StickFilterPanel.vue`, and `AnalogModulePanel.vue` Charts**

- **`StickCurveEditor.vue`:** Add subtle vertical gradient `<defs>` shaded fill beneath the curve (`--coral`/`--ice` at ~14% -> 0% alpha, zero glow filters), minor `10%` & major `25%` coordinate grid ticks, shaded Inner Deadzone & Anti-Deadzone floor zones, dashed crosshair lines tracking live `(liveInputR, liveCurvedR)` with an inline corner HUD badge (`In → Out · ×Gain`), and haloed tactile drag handles. Keep exact pointer drag math & preset/endpoint controls.
- **`StickFilterPanel.vue`:**
  - `RC Velocity Curve`: Bi-polar shaded area fill (`+RC` translucent `--ice`, `-RC` translucent `--coral`) around `0`, velocity grid ticks (`0, 16, 32, 64, 96, 128`), glowing velocity hairline cursor + live operating gain readout, grouped `.ctrl-card` layout balancing the left/right columns with zero bottom void.
  - `Snapback Oscilloscope`: Shaded safe/guard threshold bands (`±Release Thr` warn band, `±Max Rebound` ok band), crisp stabilized waveform traces vs 30% raw overshoot trace, aligned telemetry summary strip.
- **`AnalogModulePanel.vue` (`Sensor Linearity` & `Trigger Transfer`):** Shaded deviation band polygon between `1:1 Target` and `Equalized Out` + graduated tick axes + balanced preset/detector column alignment.

- [ ] **Step 4: Run geometry test + `npm.cmd run build`**

Run:
- `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\diagram-geometry.test.ts'`
- `Push-Location 'd:\Web Project\Gamesir to DS5\ds5-connect'; npm.cmd run build; Pop-Location`
Expected: PASS.

- [ ] **Step 5: Commit Task 4 files by path**

Commit curve & oscilloscope upgrades + geometry test.

---

### Task 5: Upgrade Polar Radars, Compass Trails, Horizon Gimbal & 41-Tick Trigger Gauge

**Files:**
- Modify: `ds5-connect/src/components/StickVisualizer.vue`
- Modify: `ds5-connect/src/components/TriggerVisualizer.vue`
- Modify: `ds5-connect/src/components/GyroPanel.vue`
- Modify: `ds5-connect/src/components/StickAnglePanel.vue`
- Modify: `ds5-connect/src/components/StickBitZonesPanel.vue`
- Modify: `ds5-connect/src/components/StickCalibrationPanel.vue`
- Extend: `ds5-connect/src/utils/diagramGeometry.ts` and `ds5-connect/tests/diagram-geometry.test.ts`

**Interfaces:**
- Consumes: existing telemetry/props + `t()`.
- Produces: pure helper functions inside `src/utils/diagramGeometry.ts` for `computeTickArcMarks(41 ticks, 260deg sweep)`, `appendTrailPoint(trail, x, y, maxLen=14)` (strictly capped array updated only on delta), and octant deadzone wedge paths.

- [ ] **Step 1: Add failing tick-arc & trail buffer assertions to `tests/diagram-geometry.test.ts`**

Assert:
- `computeTickArcMarks(41)` returns 41 finite tick endpoints across `[0..100%]` threshold transitions cleanly.
- `appendTrailPoint` never exceeds `14` points and skips near-identical stationary jitter (`< 0.004` norm) so resting hardware sends zero trail churn.

- [ ] **Step 2: Run test to verify failure**

Run: `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\diagram-geometry.test.ts'`
Expected: FAIL.

- [ ] **Step 3: Upgrade all 6 Polar / Radial / Gauge components (zero RAF idle loops)**

- **`StickVisualizer.vue`:** 360° graduated compass reticle (`15°`/`45°` ticks + cardinal degree markers), tinted Deadzone & Anti-Deadzone core rings, circular vs raw-square rim outline, 14-point fading vector motion trail + Raw-to-Output chord vector, and crisp rim circularity trace.
- **`TriggerVisualizer.vue` (`Gauge 50438` adapted to Vue SVG):** 41-tick progressive sweep arc (`--ice` up to actuation threshold tick, transitioning to `--coral` when actuated), raw stroke subtle outer arc, Hair/Rapid threshold tick notch, passive Peak-Hold tick (`900ms` timer cleaned up in `onUnmounted`), prominent center tabular `%` figure.
- **`GyroPanel.vue`:**
  - `Horizon & Aim Vector`: Clipped interior attitude scope (`clipPath`), perimeter bank tick ring, moving vertical pitch ladder lines tilted cleanly by `(tilt_pitch_deg, tilt_roll_deg)`, crisp directional Aim Injection vector arrow & target reticle.
  - `Rate Trace`: Dual-channel shaded area waveforms (`Yaw` `--coral`, `Pitch` `--ice`), `±90 / ±180°/s` calibrated graticule, inline RMS/Peak HUD tags, and compact bottom Telemetry + Gyro Preset matrix closing bottom whitespace.
- **`StickAnglePanel.vue`:** Octant deadzone wedge petals + snap-width arcs directly rendered on the 360° tick compass wheel, Raw-to-Corrected vector chord, aligned 4-card readout below without wrapping breakage.
- **`StickBitZonesPanel.vue`:** Tinted concentric bit-depth bands (`FULL → 14b → 12b → 10b`) with soft feather blend rings, symmetric corridor sectors, 360° perimeter ticks, fading motion trail, and aligned bottom live bit-depth/DS4 deck filling right column cleanly (leaving our Task/pre-existing `treshold_13` preset chip intact).
- **`StickCalibrationPanel.vue`:** 72-sector radial bar/spoke circularity error radar around ideal `100%` circle (`--ok` / `--warn`) + active sweeping vector indicator.

- [ ] **Step 4: Run tests + `npm.cmd run build`**

Run:
- `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\diagram-geometry.test.ts'`
- `Push-Location 'd:\Web Project\Gamesir to DS5\ds5-connect'; npm.cmd run build; Pop-Location`
Expected: PASS.

- [ ] **Step 5: Commit Task 5 files by path**

Commit all 6 upgraded polar/gauge panels + geometry test.

---

### Task 6: Final Localization Sweep (`EN/ID/JA`), Windowed Visual Check (`1020×700` & `1280×760`), `21st check`, & Full Regression Verification

**Files:**
- Modify (i18n wiring & spacing polish): `ds5-connect/src/components/BumperPanel.vue`, `ds5-connect/src/components/LightbarPanel.vue`, `ds5-connect/src/components/TurboControlBlock.vue`, `ds5-connect/src/components/DualRangeSlider.vue`, `ds5-connect/src/components/HairlineConsole.vue` (UI readout/preset chrome only — 3D stage stays intact!), `ds5-connect/src/App.vue` (any remaining strings).

- [ ] **Step 1: Complete `t(...)` wiring across remaining components**

Wire `BumperPanel.vue`, `LightbarPanel.vue` (preset labels/mode buttons while keeping LED preview RAF intact), `TurboControlBlock.vue`, `DualRangeSlider.vue`, and `HairlineConsole.vue` zone chips cleanly to `src/i18n`, re-running `tests/i18n.test.ts` and verifying zero raw hardcoded UI captions stay un-localized.

- [ ] **Step 2: Run full Node test suite, `vue-tsc --noEmit`, `vite build`, and Rust `cargo test --lib`**

Run:
- `node --test 'd:\Web Project\Gamesir to DS5\ds5-connect\tests\*.test.ts'`
- `Push-Location 'd:\Web Project\Gamesir to DS5\ds5-connect'; npm.cmd run build; Pop-Location`
- `cargo test --manifest-path 'd:\Web Project\Gamesir to DS5\ds5-connect\src-tauri\Cargo.toml' --lib`
Expected: 100% pass across all Node unit tests, `vue-tsc`, Vite build, and Rust unit tests (`115+ passed, 0 failed`).

- [ ] **Step 3: Audit changed UI files with `21st_21st: check` & verify live Vite preview across windowed viewports (`1280×760`, `1020×700`) and locales (`en`, `id`, `ja`)**

- Run `21st_21st: check` against modified core CSS/Vue components and address unambiguous craft findings safely without breaking behavior.
- Start Vite preview (`npm.cmd run dev`) briefly and inspect via headless Chromium / Playwright (via `playwright-cli` / Playwright script against `localhost` or browser verification cleanly):
  1. Confirm zero console/runtime JS errors and zero network errors from CSP/fonts (`Geist Variable`, `JetBrains Mono Variable`, `Noto Sans JP Variable` loaded from `localhost`!).
  2. Measure DOM bounding boxes at **`1280×760`** (non-maximized target window) and **`1020×700`** (minimum window): verify `Profile Dock` is `100%` within viewport (`bottom <= innerHeight`, zero `.hw-rail` vertical clip/overflow), zero horizontal page overflow, and balanced visual occupancy across `Sticks -> Curve`, `Gyro`, `Bit Zones`, `Triggers`, and `Settings` (`General & Language`, `Appearance`, `Hardware & USB`) across **EN / ID / JA** + Dark/Light themes!
  3. Capture before/after verification screenshots in scratch artifacts to inspect with `read_file` directly, fixing any spacing/wrapping/clipping flaw immediately before finishing.

- [ ] **Step 4: Commit final polish & confirm clean build (`DS Connect.exe` optional rebuild if user requests after inspection)**

Commit remaining Task 6 files by path and summarize verified test results, visual checks, and branch status honestly.
