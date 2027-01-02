# DS Connect v2 Top-Bar Workstation & 21st/Unslop Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rebuild the DS Connect desktop UI into a pure `52px` Top-Bar workstation with an interactive sculpted 2D DualSense `Home` stage, Per-Game Profile switcher cards, relocated `Active profile` management inside `Settings`, cohesive `21st` + `unslop` controls across every screen (including full fixes for `AnalogModulePanel` defects spotted in `media_1798867394503_844fe521.jpg`), and 100% EN/ID/JA localization while leaving `src-tauri/src/*.rs` DSP runtime untouched.

**Architecture:** Remove the `252px` left vertical sidebar from `App.vue` so the full viewport width opens into a 2-column balanced workbench (`44% / 56%`) driven by pure TypeScript helpers (`settingsRoute.ts`, `profileGameMeta.ts`, `heroStageGeometry.ts`), calm neutral design tokens (`themes.ts`, `styles.css`), a dedicated `HomeOverviewPanel.vue` + `DualSenseHeroStage.vue` centerpiece, consolidated `SettingsHubPanel.vue`, and unified tactile controls across all child components.

**Tech Stack:** Vue 3 (`<script setup lang="ts">`), TypeScript (`vue-tsc`), Vite 6, plain CSS custom properties with bundled `@fontsource-variable/*` offline fonts, Three.js (`HairlineConsole.vue` preserved in `Lightbar` and `Appearance`), Node.js built-in test runner (`node --test`), Tauri v2 desktop binary (`src-tauri` Rust backend unchanged).

**Spec:** [docs/superpowers/specs/2027-01-02-ds-connect-v2-topbar-redesign.md](../specs/2027-01-02-ds-connect-v2-topbar-redesign.md)

## Global Constraints

- **Zero backend runtime modifications:** Do NOT alter `src-tauri/src/*.rs` DSP logic, Tauri IPC signatures, `ProfileState` / `RcFilterPreset` JSON serialization, or uncommitted `src-tauri/src/profiles.rs` (`Steady Beam Treshold 13`).
- **Offline CSP strictness:** `src-tauri/tauri.conf.json` enforces `default-src 'self'`; zero external CDN URLs or `<link>` fonts. Use bundled `@fontsource-variable/*` fonts (`Geist Variable`, `JetBrains Mono Variable`, `Noto Sans JP Variable`) only.
- **Zero persistent left sidebar:** Pure Top-Bar shell (`52px`) on every layout (`console`/`topbar` full-bleed, `floating` elevated framed sheet, `compact` denser spacing).
- **One accent & zero neon slop:** Neutral graphite/warm/ink surface ramp; no solid `#EDEDED` flat white option bricks on active tabs/presets/segments; circular `14px` spherical slider thumbs on `4px` neutral tracks; neutral pills with `6px` semantic dot; `Geist Variable` + `tabular-nums` default UI typography (monospace restricted to coordinates, hex masks, and raw byte units).
- **Active profile in Settings + Home per-game cards:** `Active profile` selector, `New / Clone / Rename / Del`, and `Virtual DS4 / Pass-Thru` live inside `Settings -> General`; `Home` displays per-game profile cards (`P1..Pn`) + sculpted 2D SVG `DualSenseHeroStage.vue`; Top-Bar profile chip jumps directly to `Settings -> General`.
- **100% EN / ID / JA coverage:** Zero hardcoded untranslated UI chrome across all components, tabs, dialogs, and preset cards; `[data-lang="ja"]` applies `line-break: strict`.
- **Windows PowerShell verification discipline:** Always run `npm.cmd`, `.\node_modules\.bin\vue-tsc.cmd`, `node --test`, and Playwright checks cleanly after edits.

## Review Focus

- **Per-game metadata integrity across profile mutations:** Renaming a profile (`onRenameProfile`), deleting an arbitrary index (`onDeleteProfile`), or cloning a profile (`onCloneProfile`) must migrate or clean up its stored game tag in `localStorage` cleanly without leaking orphaned keys or corrupting neighbor indices. (Pinned by `tests/profile-game-meta.test.ts`.)
- **Legacy v1 `localStorage` design preferences migration:** Stored `layout: "console" | "floating" | "compact" | "topbar"` or legacy theme IDs (`carbon-edge`, `oled-studio`) must load without crashing and map cleanly onto Top-Bar CSS tokens without re-mounting a missing sidebar. (Pinned by `tests/design-tokens.test.ts`.)
- **Strict null / NaN / out-of-range telemetry safety in `DualSenseHeroStage.vue`:** Disconnected controller (`telemetry === null`), `NaN` floats, or saturated raw ADC bytes (`0..255`) must never inject `NaN` into SVG `<circle>` / `<path>` attributes or break L2/R2 bar widths. (Pinned by `tests/hero-stage-geometry.test.ts`.)
- **Top-Bar navigation & Settings deep links (`home` default boot):** Booting the app lands on `"home"`; clicking Top-Bar `Active Profile` badge jumps to `settings` (`general`); clicking `Hardware` links on `Bumpers`/`Sticks`/`Home` routes to the exact `hardwareSubTab`. (Pinned by `tests/settings-routing.test.ts`.)
- **Tri-lingual i18n parity & raw-copy leak prevention:** Every key in `en.ts` must exist non-empty in `id.ts` and `ja.ts` with matching `{placeholder}` variables, AND modified UI panels must not retain untranslated legacy labels from screenshots (`Target Stick Channel`, `Virtual 16-Bit / 8K Feel`, `Start Auto-Detect`, `Quick Setup`, etc.). (Pinned by `tests/i18n.test.ts`.)

---

### Task 1: Unslop & 21st Design Tokens, Top-Bar Shell CSS, Sliders & Switches

**Files:**
- Modify: `src/themes.ts`
- Modify: `src/styles.css`
- Modify: `src/components/ValStepper.vue`
- Modify: `src/components/DualRangeSlider.vue`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Produces in `src/themes.ts`: `ThemeTokens.sliderFill: string`, calmed `THEME_CONCEPTS` tokens (`ok`, `ice`, `coral`, `sliderTrack`, `sliderFill`), `applyDesignPrefsToRoot(prefs)` setting `--slider-fill`, `--accent-line`, and Geist default sans voice (`typoVoice`).
- Produces in `src/styles.css`: `.topbar-shell`, `.topbar-nav`, `.topbar-tab`, `.topbar-right`, `.status-dot`, circular `14px` slider thumb (`border-radius: 50%`), `21st`-style raised `.seg-btn.active` / `.curve-card.active`, `.switch-pill` capsule switch, `[data-lang="ja"]` CJK line-breaking rules.

- [ ] **Step 1: Write failing assertions in `tests/design-tokens.test.ts`**

Add tests checking:
1. Every `THEME_CONCEPTS` entry defines `tokens.sliderFill` and `tokens.text2`, with calibrated non-neon `--ok` / `--ice`.
2. `applyDesignPrefsToRoot()` sets `--slider-fill` on `documentElement.style` and defaults `data-lang` typography cleanly.
3. `src/styles.css` defines `.topbar-shell`, `.topbar-tab.active`, `.status-dot`, `border-radius: 50%` on slider thumbs, and `line-break: strict` under `[data-lang="ja"]`, and removes persistent `.hw-rail` left-column grid tracks.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test tests/design-tokens.test.ts`
Expected: FAIL because `sliderFill`, `.topbar-shell`, and `.status-dot` do not exist yet.

- [ ] **Step 3: Calm theme tokens in `src/themes.ts`**

Add `sliderFill: string` to `ThemeTokens`, calm `--ok` (`#38B27A` dark, `#16A34A` light) and `--ice` (`#60A5FA` dark, `#2563EB` light), refine `ACCENT_SWATCHES` and theme surface steps to `unslop` graphite/warm/ink ramps, and emit `--slider-fill` in `applyDesignPrefsToRoot()`.

- [ ] **Step 4: Overhaul shell, tabs, sliders, buttons, pills, and toggles in `src/styles.css`, `ValStepper.vue`, and `DualRangeSlider.vue`**

Implement:
- Pure Top-Bar `.console-frame` (`grid-template-rows: 52px minmax(0, 1fr)`) with `.topbar-shell`, `.topbar-nav`, underline-accented `.topbar-tab.active`, and `.topbar-right`.
- Keep `.bench-workspace` balanced `minmax(350px, 44%) minmax(440px, 56%)` with `.strip` and `.oled-stage` sharing card radius/hairlines cleanly; handle `<= 960px` breakpoint cleanly.
- Replace bright `#ededed` bricks on `.seg-btn.active` and `.curve-card.active` with `var(--panel-2)` raised matte fill + `1px solid var(--line-hi)` + `inset 0 1px 0 var(--bevel-hi)` + subtle `2px` accent bottom/left indicator (`var(--coral)`). Reserve `.btn-primary` solid fill strictly for explicit CTA buttons.
- Replace rectangular red-bordered range slider thumbs with `14px` circular spherical thumbs (`border-radius: 50%`, neutral ivory fill, subtle dark hairline border) and calm `var(--slider-track)` / `var(--slider-fill)` bars.
- Style `.pill` neutrally with `6px` `.status-dot` semantic indicators (`ok`, `info`, `warn`, `coral`).
- Update `DualRangeSlider.vue` thumb & active bar tokens to use `var(--slider-fill)` / `var(--coral)` without harsh neon glow, and ensure `ValStepper.vue` uses `Geist Variable` + `tabular-nums`.

- [ ] **Step 5: Run tests & typecheck**

Run: `node --test tests/design-tokens.test.ts`
Expected: PASS

- [ ] **Step 6: Commit Task 1**

```bash
git add src/themes.ts src/styles.css src/components/ValStepper.vue src/components/DualRangeSlider.vue tests/design-tokens.test.ts
git commit -m "feat(ui): apply unslop and 21st token, slider, pill, and topbar shell foundation"
```

---

### Task 2: Top-Bar Routes, Per-Game Profile Store & `DualSenseHeroStage.vue`

**Files:**
- Modify: `src/utils/settingsRoute.ts`
- Create: `src/utils/profileGameMeta.ts`
- Create: `src/utils/heroStageGeometry.ts`
- Create: `src/components/DualSenseHeroStage.vue`
- Test: `tests/settings-routing.test.ts`
- Test: `tests/profile-game-meta.test.ts`
- Test: `tests/hero-stage-geometry.test.ts`

**Interfaces:**
- Produces in `src/utils/settingsRoute.ts`:
  - `export type AppTabId = "home" | "sticks" | "triggers" | "bumpers" | "gyro" | "lightbar" | "settings";`
  - `export type TopbarNavId = "home" | "sticks" | "triggers" | "bumpers" | "gyro" | "lightbar" | "settings";`
  - `export const DEFAULT_BOOT_TAB: AppTabId = "home";`
  - `export const PRIMARY_TOPBAR_ITEMS: TopbarNavItem[];` (keep `PRIMARY_RAIL_ITEMS` temporarily during Task 2–3 so `App.vue` passes `vue-tsc` at every commit; remove legacy rail symbols cleanly in Task 4)
  - `resolveDeepLinkRoute(target: DeepLinkKind): DeepLinkResolution`
- Produces in `src/utils/profileGameMeta.ts`:
  - `export interface ProfileGameMeta { game: string; note?: string }`
  - `inferGameForProfileName(name: string): string`
  - `loadProfileGameMap(): Record<string, ProfileGameMeta>`
  - `saveProfileGameMap(map: Record<string, ProfileGameMeta>): void`
  - `getProfileGame(map: Record<string, ProfileGameMeta>, name: string): string`
  - `setProfileGame(map: Record<string, ProfileGameMeta>, name: string, game: string): Record<string, ProfileGameMeta>`
  - `reconcileProfileGameMap(map: Record<string, ProfileGameMeta>, action: { type: "rename"; from: string; to: string } | { type: "delete"; name: string; remainingNames: string[] } | { type: "clone"; from: string; to: string }): Record<string, ProfileGameMeta>`
- Produces in `src/utils/heroStageGeometry.ts`:
  - `clampNorm(value: unknown): number`
  - `computeStickCapOffset(normX: unknown, normY: unknown, maxOffsetPx?: number): { dx: number; dy: number }`
  - `computeTriggerFillPct(norm: unknown): number`
  - `resolveHeroLedHex(rgb: [number, number, number] | null | undefined, accentFallback?: string): string`
  - `buildHeroPressedState(rawButtons: number | undefined, rawSpecial: number | undefined): HeroPressedState`

- [ ] **Step 1: Write failing tests for routing, game meta, and hero geometry**

Write tests in:
- `tests/settings-routing.test.ts`: Assert `DEFAULT_BOOT_TAB === "home"`, `PRIMARY_TOPBAR_ITEMS` lists `[home, sticks, triggers, bumpers, gyro, lightbar, settings]`, and `resolveDeepLinkRoute` routes `"general"`, `"appearance"`, `"sticks"`, `"triggers"`, `"switches"`, `"usb"`.
- `tests/profile-game-meta.test.ts`: Test `inferGameForProfileName` (`"Apex..."` -> `"Apex Legends"`, `"Casual..."` -> `"Casual / Story"`, `"LOTR"` / `"Steady Beam..."` -> `"Competitive FPS"`, generic fallback `"Custom Setup"`), persistence mock, safe plain-text sanitization, and `reconcileProfileGameMap` on rename/delete/clone without leaking stale entries.
- `tests/hero-stage-geometry.test.ts`: Test `clampNorm` with `NaN`, `Infinity`, `-5`, `+5`, `null`; `computeStickCapOffset` bounded inside circular travel; `computeTriggerFillPct` `0..100`; `resolveHeroLedHex` safe RGB clamp; `buildHeroPressedState` decoding L1/R1/L2/R2/D-Pad/Triangle/Circle/Cross/Square/L3/R3/Touchpad/PS cleanly.

- [ ] **Step 2: Run tests to verify failure**

Run: `node --test tests/settings-routing.test.ts tests/profile-game-meta.test.ts tests/hero-stage-geometry.test.ts`
Expected: FAIL on missing files/exports.

- [ ] **Step 3: Implement `settingsRoute.ts`, `profileGameMeta.ts`, and `heroStageGeometry.ts`**

Implement each helper cleanly using zero external dependencies. Ensure all strings trimmed & capped reasonably (`<= 36` chars for game tags).

- [ ] **Step 4: Run tests to verify pass**

Run: `node --test tests/settings-routing.test.ts tests/profile-game-meta.test.ts tests/hero-stage-geometry.test.ts`
Expected: PASS

- [ ] **Step 5: Build sculpted organic `src/components/DualSenseHeroStage.vue`**

Render a detailed sculpted DualSense silhouette SVG (`viewBox="0 0 360 225"`):
- Asymmetric contoured two-tone body shell & ergonomic grips with soft neutral surface shading gradients (`<linearGradient>` / `<radialGradient>` using `--panel`, `--panel-2`, `--well`, zero neon glow).
- Top L2 / R2 depth meter shoulder wings + L1 / R1 bumper plates that animate cleanly with `leftTriggerOut` / `rightTriggerOut` and `HeroPressedState`.
- Concave sculpted L3 / R3 analog caps + recessed gimbal shadows displaced smoothly via `computeStickCapOffset`.
- Crisp D-pad cross, PlayStation action glyphs (`△ ○ ✕ □`), and central touchpad framed by live RGB lightbar LED slit using `resolveHeroLedHex`.
- Emits `inspect-zone` on direct surface clicks (`"l-stick"`, `"r-aim"`, `"triggers"`, `"bumpers"`).

- [ ] **Step 6: Run TypeScript check (`vue-tsc`) and commit Task 2**

Run: `.\node_modules\.bin\vue-tsc.cmd --noEmit`
Expected: Exit code 0.
Commit:
```bash
git add src/utils/settingsRoute.ts src/utils/profileGameMeta.ts src/utils/heroStageGeometry.ts src/components/DualSenseHeroStage.vue tests/settings-routing.test.ts tests/profile-game-meta.test.ts tests/hero-stage-geometry.test.ts
git commit -m "feat(hero): add top-bar route model, per-game profile store, and sculpted 2D DualSense stage"
```

---

### Task 3: Build `HomeOverviewPanel.vue` & Consolidate Active Profile into `SettingsHubPanel.vue`

**Files:**
- Create: `src/components/HomeOverviewPanel.vue`
- Modify: `src/components/SettingsHubPanel.vue`

**Interfaces:**
- `HomeOverviewPanel.vue` props:
  - `store: ProfileStoreSnapshot`, `profile: ProfileState`, `activeIndex: number`, `telemetry: TelemetryFrame | null`, `connected: boolean`, `gameMap: Record<string, ProfileGameMeta>`
- `HomeOverviewPanel.vue` emits:
  - `"select-profile": [idx: number]`, `"clone-profile": [idx: number]`, `"update-game": [profileName: string, gameTag: string]`, `"configure-profile": [target: "sticks" | "triggers" | "bumpers" | "gyro" | "lightbar" | "settings"]`, `"set-output-mode": [mode: OutputMode]`
- `SettingsHubPanel.vue` consumes active-profile CRUD props/emits cleanly on `general` tab alongside Language & System Telemetry.

- [ ] **Step 1: Verify component interfaces compile cleanly in `HomeOverviewPanel.vue`**

Build `HomeOverviewPanel.vue` with two balanced tiers fitting comfortably within `1280x760` and `1020x700`:
- **Upper 3-Column Live Hero Stage (`home-hero-grid`):**
  - Left column (`Left Stick & Trigger`): crisp tabular live coordinates (`LX / LY`), Inner/Outer DZ summary, Curve type, L2/L1 travel readout, quick button -> `Configure Left Stick`.
  - Center column (`DualSenseHeroStage`): quiet top strip showing active profile title + game badge + `Output` (`Virtual DS4` / `Pass-Thru`), the sculpted `DualSenseHeroStage` SVG, and live button activity badge row.
  - Right column (`Right Stick, Recoil & Aim`): crisp tabular live coordinates (`RX / RY`), Curve + RC/Snapback summary + Bit Zones status + Gyro status + R2/R1 travel readout, quick button -> `Configure Right Stick`.
- **Lower Per-Game Profile Grid (`home-profiles-grid`):**
  - Section header with title `Game Profiles`, count (`N profiles`), and quick `+ New Profile` button.
  - Uniform multi-column grid (`grid-template-columns: repeat(auto-fill, minmax(230px, 1fr))`) displaying `P1..Pn`:
    - Top row: `P{idx + 1}` badge + active semantic dot + inline game-tag pill (`Apex Legends`, `Delta Force`, `Casual / Story`, click to edit inline `<input>` with preset suggestions).
    - Middle: Profile name + clean 3-item summary grid (`DZ L/R`, `Curve + RC`, `Bit Zones / Output`).
    - Bottom row: `Activate` (or `Active` indicator), `Clone`, and `Configure` (`->` navigates straight into tuning).

- [ ] **Step 2: Move `Active profile` CRUD cleanly into `SettingsHubPanel.vue`**

In `SettingsHubPanel.vue` (`General & Profiles` tab):
- Present `Active profile` selector dropdown, inline `Rename`, `New`, `Clone Active`, `+ Casual Friendly (Light DS5)`, `+ FPS Aim Assist+ (Sticky)`, `Delete`, `Virtual DS4 / Pass-Thru` toggle, and `Profile Store File` copy action cleanly organized inside a 2-column balanced layout alongside `Interface Language (EN / ID / JA)` and `System & Driver Telemetry` (fixing the bottom void seen in `media_1798866176898_a0288fa4.jpg`!).
- Preserve all i18n keys (`t("profile.*")`, `t("settings.*")`).

- [ ] **Step 3: Check compilation with `vue-tsc`**

Run: `.\node_modules\.bin\vue-tsc.cmd --noEmit`
Expected: 0 errors (even before `App.vue` wires it).

- [ ] **Step 4: Commit Task 3**

```bash
git add src/components/HomeOverviewPanel.vue src/components/SettingsHubPanel.vue
git commit -m "feat(home,settings): add per-game Home overview stage and relocate profile CRUD to Settings"
```

---

### Task 4: Top-Bar Shell Migration (`App.vue`) & Component-Wide 21st/Unslop Overhaul

**Files:**
- Modify: `src/App.vue`
- Modify: `src/components/AnalogModulePanel.vue`
- Modify: `src/components/StickFilterPanel.vue`
- Modify: `src/components/StickBitZonesPanel.vue`
- Modify: `src/components/GyroPanel.vue`
- Modify: `src/components/LightbarPanel.vue`
- Modify: `src/components/BumperPanel.vue`
- Modify: `src/components/StickAnglePanel.vue`
- Modify: `src/components/StickCalibrationPanel.vue`
- Modify: `src/components/TriggerVisualizer.vue`
- Modify: `src/components/ThemeStudioPanel.vue`
- Modify: `src/components/UsbPollingPanel.vue`
- Delete: `src/components/MiniDualSenseMonitor.vue`

- [ ] **Step 1: Wire Top-Bar Shell & `HomeOverviewPanel` in `App.vue`**

- Remove `<aside class="hw-rail">` and `MiniDualSenseMonitor` completely; replace with `<header class="topbar-shell">`:
  - **Left:** DS Connect emblem + wordmark + concise controller connection dot + polling rate (`1000 Hz` / `Simulator`).
  - **Center:** `PRIMARY_TOPBAR_ITEMS` tabs (`Home | Sticks | Triggers | Bumpers | Gyro | Lightbar | Settings`) styled with `21st` underline indicator.
  - **Right:** Slim active-profile quick pill (displays active profile name + game tag -> clicking jumps straight to `Settings -> General`), locale quick pill (`EN/ID/JA`), theme quick button (`Settings -> Appearance`).
- Default `activeTab` to `"home"` (`DEFAULT_BOOT_TAB`), add `[Left Stick | Right Stick]` channel segmented switcher cleanly inside `Sticks` topbar next to `Curve | RC & Snapback | Angle | Bit Zones | Calibrate`.
- Pass `profileGameMeta` handlers (`onUpdateProfileGame`, `onRenameProfile`, `onDeleteProfile`, `onCloneProfile` reconciling game map cleanly via `reconcileProfileGameMap`).
- Rebalance `bench-workspace` card density across `Sticks` and `Triggers` so left `.strip` and right `.oled-stage` maintain visual parity without cramped scrolling or dead bottom voids.

- [ ] **Step 2: Fix `AnalogModulePanel.vue` (`media_1798867394503_844fe521.jpg` defects)**

- Expand `Sensor Transfer & Diagonal Balance` SVG width across full card (`viewBox="0 0 640 210"`, remove tiny narrow container cap so `0% Rest`..`100% Rim` fills cleanly from left to right).
- Standardize `.mod-preset-grid` to uniform 2-line height (`min-height: 54px`, supply fallback subtitle strings for EVERY preset kind including `Balanced Stock` / `Crisp Stock` / `K-Silver JS13Pro+` / `Aknes HallPi V7` / `Custom`), and apply `grid-column: 1 / -1` to the `Custom` tile so no half-empty orphan cell appears.
- Convert active tiles (`GuliKit TMR`, `16-Bit / 8K Feel`, `Start Auto-Detect`) to cohesive `21st` tactile states, replace neon pills with `.status-dot` neutral pills, and replace `--mono` prose typography with `Geist Variable` + `tabular-nums`.

- [ ] **Step 3: Harmonize remaining panels (`StickFilterPanel`, `StickBitZonesPanel`, `GyroPanel`, `LightbarPanel`, `BumperPanel`, `StickAnglePanel`, `StickCalibrationPanel`, `TriggerVisualizer`, `ThemeStudioPanel`, `UsbPollingPanel`)**

- Replace neon colored inline values/borders (`style="color: var(--ok)"` inside status badges, `margin-left: auto` neon `pill info` clutter) with clean `.status-dot` pills and quiet secondary buttons.
- Ensure `LightbarPanel` and `ThemeStudioPanel` keep 3D `HairlineConsole.vue` framed cleanly inside their left column.
- Delete `src/components/MiniDualSenseMonitor.vue` and verify zero lingering references.

- [ ] **Step 4: Run Vite build & TypeScript check**

Run: `.\node_modules\.bin\vue-tsc.cmd --noEmit ; npm.cmd run build`
Expected: `vue-tsc` clean, Vite production bundle builds with 0 errors.

- [ ] **Step 5: Commit Task 4**

```bash
git add -A
git commit -m "feat(ui): switch to topbar workstation and unify controls across all panels"
```

---

### Task 5: 100% EN / ID / JA Localization Sweep & Parity Guard Tests

**Files:**
- Modify: `src/i18n/locales/en.ts`
- Modify: `src/i18n/locales/id.ts`
- Modify: `src/i18n/locales/ja.ts`
- Modify: `src/App.vue` + all `.vue` panels needing missing `t(...)` keys
- Modify: `tests/i18n.test.ts`

- [ ] **Step 1: Extend `tests/i18n.test.ts` with comprehensive parity & raw-copy guard checks**

Assert:
1. All keys match 1:1 across `en`, `id`, `ja`, with identical `{placeholder}` tokens and zero empty strings.
2. Required new v2 keys exist (`nav.home`, `home.title`, `home.activeCard`, `home.gamesTitle`, `home.editGame`, `home.configureBtn`, `settings.quickSetup`, `module.transferTitle`, `module.probeTitle`, etc.).
3. Static component audit confirming `App.vue`, `HomeOverviewPanel.vue`, `SettingsHubPanel.vue`, `AnalogModulePanel.vue`, `GyroPanel.vue`, `LightbarPanel.vue`, `BumperPanel.vue` use `t(...)` instead of leftover hardcoded UI strings flagged in screenshots.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test tests/i18n.test.ts`
Expected: FAIL on missing new i18n keys and remaining untranslated labels.

- [ ] **Step 3: Populate `en.ts`, `id.ts`, `ja.ts` and replace hardcoded UI strings across `.vue` panels**

- Write crisp idiomatic English, natural Indonesian (no mixed half-English labels like `"Atur Active profile"`), and natural Japanese (`line-break: strict`, proper full-width `、。「」` punctuation only where sentences need periods, zero periods on labels/buttons).
- Replace every leftover hardcoded English header, badge, button, and preset caption across `App.vue`, `HomeOverviewPanel.vue`, `SettingsHubPanel.vue`, `AnalogModulePanel.vue`, `StickFilterPanel.vue`, `StickBitZonesPanel.vue`, `GyroPanel.vue`, `LightbarPanel.vue`, `BumperPanel.vue`, `StickAnglePanel.vue`, `StickCalibrationPanel.vue`, `UsbPollingPanel.vue`, `ThemeStudioPanel.vue`.

- [ ] **Step 4: Run full frontend test suite + `vue-tsc` + `vite build`**

Run: `node --test tests/*.test.ts ; .\node_modules\.bin\vue-tsc.cmd --noEmit ; npm.cmd run build`
Expected: All test suites PASS, 0 errors.

- [ ] **Step 5: Commit Task 5**

```bash
git add src/i18n/ src/components/ src/App.vue tests/i18n.test.ts
git commit -m "feat(i18n): complete EN/ID/JA translations across topbar, Home, Settings, and hardware panels"
```

---

### Task 6: Live Headless Visual Verification, `21st` Check, Rust Check & Pro Review

**Files:**
- Modify (if visual defects found): targeted `.vue` / `src/styles.css`

- [ ] **Step 1: Run `21st_21st: check` on core modified UI files (`App.vue`, `styles.css`, `HomeOverviewPanel.vue`, `SettingsHubPanel.vue`, `AnalogModulePanel.vue`)**

Review any proven findings (contrasts, focus rings, spacing, reduced-motion, typography) and fix clean mechanical defects immediately.

- [ ] **Step 2: Serve live UI (`npm.cmd run dev`) & inspect real screenshots via `browser` subagent (`Model: "flash"`)**

Inspect screenshots across BOTH **`1280x760`** and **`1020x700`** desktop viewports:
1. `Home` (`EN` Obsidian Studio dark — sculpted DualSense, 3-col telemetry, P1–P4 game cards)
2. `Sticks -> Curve` (`Right Stick` + `Left Stick` toggle, circular slider thumbs, raised matte active tiles)
3. `Sticks -> RC & Snapback` and `Sticks -> Bit Zones`
4. `Triggers` & `Gyro` & `Lightbar`
5. `Settings -> General & Profiles` (Active profile CRUD + Language `ID` & `JA` live switch verification)
6. `Settings -> Hardware -> Stick Modules & 8K` (verify full-width Sensor Transfer chart, even 2-line preset grid, full-width Custom row, zero neon chrome!)
7. `Settings -> Appearance` (`Swiss Paper` light theme check + 3D HairlineConsole)

Read EVERY `BROWSER_HOST_FACTS` screenshot via `read_file` and verify zero overlapping elements, zero empty black voids, zero clipping at `1020x700`, and zero white brick / neon slop.

- [ ] **Step 3: Fix any spotted visual defects, re-verify screenshots + full test suite + `cargo test --lib`**

Run: `node --test tests/*.test.ts ; .\node_modules\.bin\vue-tsc.cmd --noEmit ; npm.cmd run build ; cargo test --lib` (from `src-tauri`).
Expected: All frontend tests PASS, build PASS, `cargo test --lib` PASS (`115 passed; 0 failed; 2 ignored`).

- [ ] **Step 4: Commit fixes (if any) & dispatch whole-branch Pro reviewer (`Model: "pro"`)**

Fix any Critical/Important review findings cleanly via TDD, confirm green suite, then rebuild `DS Connect.exe` (`npm.cmd run tauri build`) once verified!
