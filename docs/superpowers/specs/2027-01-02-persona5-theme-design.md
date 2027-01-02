# DS Connect — Extreme Zine Persona 5 Theme Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper` (frontend layer in `d:\Web Project\Gamesir to DS5\ds5-connect`)  
**Scope:** Frontend-only theme, typography, and CSS architecture upgrade (`src/`, `package.json`, `tests/`). Backend Rust DSP, ViGEm/USB loops, IPC commands, `profiles.json` schemas (`src-tauri/src/*.rs`), and the 5 existing Studio themes remain completely unchanged.

---

## 1. Intent, Visual Direction & User Decisions

Add a high-craft **Persona 5** selectable visual theme (`id: "persona5"`) alongside the existing five Studio concepts in `Settings -> Appearance`. Rather than merely swapping accent hex values, this theme captures Persona 5's signature visual grammar—diegetic Phantom Thieves calling-card zine collisions, high-contrast stark black/crimson/white inversions, physical papercut collage framing, and `SYSTEM -> CONFIG` strip UI—while keeping DSP controls crisp and analog/curve calibration plots geometrically accurate.

### Locked User Decisions
1. **Approach (`1. B` — Extreme Zine):** Full asymmetric papercut zine styling on Persona 5 (angled topbar plaques, tilted `P1–P4` game slot cards, hard ink drop shadows, halftone dot textures, alternating `CONFIG` modal strips, yellow `★` active trims), isolated under `[data-theme="persona5"]` so existing Studio themes are untouched. Inner DSP curve, polar dot-matrix, and angle-wheel SVGs remain un-skewed for geometric accuracy.
2. **Offline Fonts (`2. setuju`):** Self-host `@fontsource/archivo-black`, `@fontsource/barlow-condensed`, and `@fontsource/dela-gothic-one` inside `package.json` for crisp display typography compatible with Tauri's strict offline `default-src 'self'` CSP, alongside existing `JetBrains Mono Variable` and `Noto Sans JP Variable`.
3. **Default Boot Theme (`3. obsidian`):** `DEFAULT_DESIGN_PREFS.themeId` remains `"obsidian-studio"`. Users select `Persona 5` cleanly from `Settings -> Appearance` or the Topbar theme quick-pill.

### Non-Goals & Anti-Goals
- Do NOT alter DSP tuning behavior, slider min/max bounds, ViGEm/HidHide IPC, or `src-tauri/src/*.rs`.
- Do NOT leak any skew transforms, tilted borders, hard comic drop shadows, or display fonts into `obsidian-studio`, `braun-atelier`, `nordic-pane`, `instrument-mono`, or `paper-swiss`.
- Do NOT add muddy CSS neon glows (`box-shadow: 0 0 24px ...`), idle CSS animation loops, or `backdrop-filter: blur(...)` layers that elevate idle GPU load on budget PCs.
- Do NOT apply italics (`font-style: italic`) or text-clipping skews to Japanese Kanji/Kana strings.

---

## 2. Approaches Considered

### Approach A: Token-Only Palette Swap inside `themes.ts` (Rejected)
Swapping `--chassis`, `--panel`, `--coral`, and `--well` without dedicated typography or structural cutout rules keeps crisp hardware polish, but makes Persona 5 feel like a generic dark-red skin rather than Persona 5's unmistakable zine collage, black/white selection inversion, and combat/`CONFIG` rhythm.

### Approach B: Scoped Structural Stylesheet `src/styles/persona5.css` + Self-Hosted Fontsource (Selected)
- Register `"persona5"` as the 6th entry in `THEME_CONCEPTS` inside `src/themes.ts` (`THEME_CONCEPTS[0]` stays `"obsidian-studio"`).
- Bundle `@fontsource/archivo-black`, `@fontsource/barlow-condensed`, and `@fontsource/dela-gothic-one` in `package.json` and import them before `./styles.css` in `src/main.ts`.
- Author all Persona 5 zine styling exclusively under `:root[data-theme="persona5"]` selectors in a dedicated `src/styles/persona5.css` imported right after `./styles.css`.
- **Why this wins:** CSS cascade order + `[data-theme="persona5"]` selector specificity (`>= 0,3,0`) cleanly overrides even `<style scoped>` component rules (`[data-v-xxx]`, specificity `0,2,0`) without scattering theme conditionals through Vue templates, preserves `tests/design-tokens.test.ts` invariants on `src/styles.css`, and guarantees zero style leakage when switching back to `Obsidian Studio`.

---

## 3. Token, Typography & Font Architecture

### 3.1 `src/themes.ts` Registration
- Expand `ThemeId` union with `"persona5"`.
- Append `{ id: "persona5", name: "Persona 5", ... }` as the 6th entry in `THEME_CONCEPTS` (leaving index `0` as `"obsidian-studio"`).
- **Recommended layout & tokens:**
  - `colorScheme: "dark"`, `typoVoice: "sans"`, `recommended: { layout: "topbar", surface: "elevated", radius: "sharp" }`
  - `chassis: "#0a0a0c"` (Void Obsidian Ink)
  - `chassisFx`: pure CSS diagonal crimson paper-cut slash + subtle top-corner crimson Ben-Day halftone gradient (static `radial-gradient` / `linear-gradient`, zero SVG filters or continuous animations)
  - `panel: "#111115"`, `panel2: "#18181f"`, `well: "#070709"`
  - `line: "rgba(255, 255, 255, 0.22)"`, `lineHi: "rgba(230, 0, 18, 0.85)"`
  - `text: "#ffffff"`, `text2: "#d8dce6"`, `muted: "#a1a8b8"`
  - `inkDark: "#0a0a0c"`, `solidLight: "#ffffff"`
  - `coral: "#e60012"` (Signature Phantom Crimson)
  - `ice: "#38bdf8"` (Clean Safe/Telemetry Blue)
  - `ok: "#ffe600"` (Star Yellow active confirmation trim) / `warn: "#ff5a1f"`
  - `sliderTrack: "rgba(255, 255, 255, 0.22)"`, `sliderFill: "#e60012"` (valid 6-char hex for `tests/design-tokens.test.ts`)
  - `scopeBg: "#070709"`, `scopeDish: "#0c0c10"`, `scopeInk: "#ffffff"`, `scopeGrid: "rgba(255, 255, 255, 0.10)"`, `scopeDash: "rgba(230, 0, 18, 0.45)"`, `scopeRing: "rgba(255, 255, 255, 0.34)"`
  - `cardShadow: "4px 4px 0 #000000"`
- Define auxiliary CSS tokens inside `src/styles/persona5.css` (`:root[data-theme="persona5"]`):
  - `--p5-red: var(--coral)` (so user-picked `ACCENT_SWATCHES` override cleanly while defaulting to `#e60012`), `--p5-ink: #0a0a0c`, `--p5-paper: #ffffff`, `--p5-star: #ffe600`, `--p5-display: "Archivo Black", "Barlow Condensed", sans-serif`, `--p5-condensed: "Barlow Condensed", "Geist Variable", sans-serif`, `--p5-display-ja: "Dela Gothic One", "Noto Sans JP Variable", sans-serif`.
- **Studio Controls vs. Zine Corners & Hard Shadows (Our Call):** Keep `ThemeStudioPanel.vue` template completely unmodified by routing Persona 5 corners and comic shadows through `[data-theme="persona5"]` surface/radius attribute hooks so every Studio toggle stays functional:
  - Under `[data-radius="sharp"]` (auto-selected via `recommended.radius: "sharp"`), override `--radius-frame: 2px; --radius-card: 2px; --radius-ctrl: 1px;` for authentic papercut edges; explicit `precision` (`6px / 4px / 2px`) and `soft` (`10px / 7px / 4px`) scale card/button radii smoothly while keeping topbar polygon `clip-path` sharp.
  - Under `[data-surface="elevated"]` (auto-selected via `recommended.surface: "elevated"`) and `[data-surface="glass"]`, activate `--p5-shadow-blk: 4px 4px 0 #000000`, `--p5-shadow-red: 4px 4px 0 var(--p5-red)`, and `--p5-modal-shadow: 8px 8px 0 #000000`; explicit `surface="matte"` (or keeping `Matte` via `Keep layout`) sets `--p5-shadow-*: none` for clean flat borders, while `surface="glass"` adds dark halftone translucency (`rgba(17, 17, 21, 0.90)`) with zero `backdrop-filter: blur(...)`.
- Optional i18n keys (`archKey`, `taglineKey` on `ThemeConcept`) for `"persona5"` localized across `src/i18n/locales/{en,id,ja}.ts` (`ThemeStudioPanel.vue` uses `t(concept.archKey)` when present, keeping `architectureNote` and `tagline` strings populated for programmatic callers and tests).

### 3.2 Multilingual Typography Rules (`EN / ID / JA` & `TypographyVoiceMode`)
- **`EN` & `ID` under `data-typo="sans"` (Studio `"Auto"` or `"Sans"`):**
  - Display headings (`.brand-title`, `.home-center-headline`, `.slot-id-label`, `.pawon-title`, `.studio-title`): `--p5-display`, bold tracking (`-0.02em`), uppercase cutout energy where appropriate.
  - Structural controls (`.topbar-tab`, `.seg-btn`, `.btn`, `.card-title`, `.slot-game-title`, `.curve-title`, `.curve-card`): `--p5-condensed`, crisp `700` weight, tight leading (`1.15`).
  - Dense micro-copy (`.caution-note`, `.studio-sub`, `.settings-row-sub`) & numeric telemetry (`Hz`, `%`, `XY`, raw bytes): keep `--sans` (`Geist Variable`) / `--mono` (`JetBrains Mono Variable`, `font-variant-numeric: tabular-nums`).
- **`JA` (`:root[data-theme="persona5"][data-lang="ja"]`):**
  - Override display family (`--p5-display`, `--p5-condensed`) to `"Dela Gothic One", "Noto Sans JP Variable", sans-serif` on major display titles while keeping standard controls in crisp `"Noto Sans JP Variable"` (`700` weight) with `font-style: normal` and `line-break: strict`.
  - Disable text-skew transforms on JA labels so Kanji/Kana strokes remain undistorted inside angular `clip-path` plaques.
- **`Mono` Override (`:root[data-theme="persona5"][data-typo="mono"]`):**
  - Preserve Persona 5 palette, collage plates, and polygon cutouts, while routing UI text back to `var(--mono)` for technical clarity when explicitly chosen in `ThemeStudioPanel`.

---

## 4. Extreme Zine Component Styling Spec (`src/styles/persona5.css`)

### 4.1 Topbar Shell & Command Tabs
- `.topbar-shell`: stark `#0a0a0c` slab anchored by a `3px solid var(--p5-red)` bottom edge and subtle white geometric framing; flat black top strip (`Floating` / `Compact` layouts add crisp `2px solid #ffffff` ink frame + `--p5-shadow-blk`, zero blur).
- `.topbar-tab`: polygon papercut plaque (`clip-path: polygon(8px 0%, 100% 0%, calc(100% - 8px) 100%, 0% 100%)`), bold uppercase/condensed text; `overflow-x: auto` preserved so `1020x700` never clips tabs.
  - `:hover`: crimson `#e60012` background backing + crisp white ink.
  - `.active`: **Stark Paper White `#ffffff` fill + `#0a0a0c` ink** with a yellow `★` micro-emblem (`::after` CSS polygon star on `--p5-star` `#ffe600` backing, hidden on narrow screens only if needed, sizing safely inside button padding `padding: 0 12px`).
- `.topbar-chip`, `.theme-quick-btn`: sharp rectangular zine tags with `1px solid rgba(255,255,255,0.45)`, `2px 2px 0 var(--p5-red)` shadow, hard hover inversion.

### 4.2 Home Overview (`HomeOverviewPanel.vue` + `StickDotMatrixScope.vue`)
- **Upper 3-Column Hero Stage (`.home-hero-stage`):**
  - Left/Right `.dot-scope-wing` frames become crisp ink/paper cards (`border: 2px solid #ffffff`, `--p5-shadow-blk`), topped by skewed Crimson `.wing-title-btn` title strips with white counter-skew text. Inner `.dot-matrix-svg` stays un-skewed.
  - `.home-center-stage` sets bold zine hero typography on `.home-center-headline` (`text-shadow: 2px 2px 0 var(--p5-red)`) and crisp black/white/crimson output-route switcher (`.seg-group` / `.seg-btn`).
- **Lower `P1–P4` Slot Collage Deck (`.slots-dock-section`, `.slots-grid-4`, `.slot-card`):**
  - Provide breathing room (`.slots-grid-4` padding + gap headroom) so tilted card edges and `4px` hard comic shadows never get sliced off while horizontal viewport overflow remains strictly `0`.
  - Inactive cards alternate comic resting angles (`P1: -1.1deg`, `P2: 1.0deg`, `P3: -0.9deg`, `P4: 1.15deg`), rendered in Void Obsidian `#111115` with `2px solid rgba(255,255,255,0.88)` paper border and `--p5-shadow-blk`.
  - **Active Card (`.slot-card.active`):** snaps straight (`transform: rotate(0deg) translateY(-2px)`), switches frame border to `#ffe600` / Crimson header tag (`--p5-red`), casts `--p5-shadow-red`, and renders an unmistakable yellow `★` indicator + Crimson `On now` ribbon inside `.slot-state-txt.on`.
  - `.slot-id-label` (`P1–P4`) uses bold high-contrast Confidant-style index block formatting (`#0a0a0c` on `#ffe600` when active, `#ffffff` on `#e60012` when idle); `.slot-game-row` rows invert sharply on hover/current selection (`background: #ffffff; color: #0a0a0c`).

### 4.3 Omah Pawon Calling-Card Config Modal (`ProfileSettingsModal.vue`)
- `.pawon-backdrop`: solid dark ink veil (`rgba(8, 8, 10, 0.84)`) paired with a crisp halftone dot overlay—**zero `backdrop-filter: blur`** so low-spec GPUs render modal entry cleanly at 60+ FPS.
- `.pawon-modal`: stark `#0a0a0c` frame, `2px solid var(--p5-red)` border, corners via `var(--radius-frame)` (`2px` in `sharp`), and `var(--p5-modal-shadow)` (`8px 8px 0 #000000` when `elevated`/`glass`).
- Left column (`.pawon-left`): Calling-card header banner (`.pawon-art-banner` given diagonal `clip-path` slice accent border without cutting game hero subject), sharp dark `.pawon-spark-svg` well (`border: 1.5px solid #ffffff`), and stark 3-tile `.pawon-stat-cell` blocks alternating dark/crimson trim.
- Right column (`SYSTEM -> CONFIG` mechanics):
  - `.pawon-title` in large ink/white header with red underline slash.
  - `.pawon-check-row`: alternating Persona 5 Config strip cadence—unchecked rows sit on deep obsidian ink (`#121218`) with crisp white border; hover/checked rows flash `#ffffff` paper backing + `#0a0a0c` bold ink + `--p5-red` left accent bar + crisp yellow `★` CSS polygon badge.
  - `.pawon-footer` `Save & Apply` CTA (`.btn-accent`) styled as an aggressive Crimson calling-card button (`#e60012` fill, stark white bold border, `3px 3px 0 #ffffff` on hover).

### 4.4 Hardware Workbench, Curves, Sliders & Settings (`Sticks`, `Triggers`, `Bumpers`, `Gyro`, `Lightbar`, `Settings`)
- **Geometry-First Diagrams:** `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, and `.ds5-canvas-el` MUST maintain `transform: none` so calibrated curves, circularity error rings, and stick vectors stay undistorted. Chrome wrappers (`.curve-stage`, `.vis-stage`, `.ctrl-card`, `.strip-block`, `.settings-card`, `.tel-cell`, `.concept-row`) get `var(--radius-card)` corners, crisp `1.5px` ink/paper borders, and `var(--p5-shadow-blk)`.
- **Curve Header Plaques & Preset Strip (`.curve-top`, `.vis-top`, `.curve-hud-pill`, `.curve-card`):** Crimson/obsidian angled ribbon headers, bold high-contrast white HUD badges, and `.curve-card.active` white paper inversion with bottom crimson slash.
- **Notched Persona 5 Range Sliders:** `:root[data-theme="persona5"] input[type="range"]`: rectangular angular track with `4px` height, `--p5-red` progress fill, and a sharp parallelogram/square thumb (`border-radius: 1px`, `#ffffff` core + `2px solid #0a0a0c` outline; turns `--p5-star` yellow border on focus/hover).
- **Theme Studio (`ThemeStudioPanel.vue`):** `.concept-row.active` switches cleanly to P5 paper-white/obsidian inversion with yellow `★` marker when `Persona 5` is active. Notice `HairlineConsole.vue` inherits theme tokens automatically (`--hairline-plate`, `--hairline-hi: #e60012`, `--hairline-edge: #ffffff`).

### 4.5 Layout & Performance Guardrails
- At both `1280x760` and `1020x700` across `EN`, `ID`, and `JA`:
  - `document.documentElement.scrollWidth <= window.innerWidth` (`0px` horizontal scrollbar across all tabs and modal states).
  - Topbar stays single-row without squishing or hiding the language/theme pills.
  - `.bench` maintains vertical scrolling cleanly when compact (`overflow-y: auto; overflow-x: hidden;`) while tilted cards stay clipped within safe internal deck padding rather than causing page horizontal scroll.
- Under `data-motion="reduced"` or `@media (prefers-reduced-motion: reduce)`: zero CSS transforms transitions on hover/active (`transition: none` or `0ms`), keeping `rotate(...)` resting layout crisp with zero movement jitter.
- No `surface="glass"` blur filter under `data-theme="persona5"` (uses opaque obsidian + ink halftone texture cleanly for budget PCs).

---

## 5. Verification Plan

1. **Automated Unit & Token Tests (`node --test tests/*.test.ts`):**
   - Extend `tests/design-tokens.test.ts` to assert `"persona5"` exists in `THEME_CONCEPTS` with valid `text2` and 6-digit hex `sliderFill`, `DEFAULT_DESIGN_PREFS.themeId === "obsidian-studio"` unchanged, `src/main.ts` imports `@fontsource/archivo-black`, `@fontsource/barlow-condensed`, `@fontsource/dela-gothic-one`, and `./styles/persona5.css` after `./styles.css`, and `src/styles/persona5.css` contains scoped `[data-theme="persona5"]` rules + preserves `data-lang="ja"` upright/non-italic legibility without modifying `src/styles.css` thumb/glass invariants.
   - Verify localized `i18n` coverage in `en.ts`, `id.ts`, and `ja.ts` for any new Persona 5 concept metadata keys.
2. **Type-Check & Production Asset Build:**
   - Run `.\node_modules\.bin\vue-tsc.cmd --noEmit` and `npm.cmd run build`; verify `dist/assets/` bundles the `.woff2` font files cleanly (offline Tauri `'self'` CSP compliance).
3. **Live Browser Visual Verification (via `browser` subagent):**
   - Boot Vite dev server (`npm.cmd run dev -- --port 1420`) and inspect rendered UI at `1280x760` and `1020x700`:
     - Verify boot defaults to `Obsidian Studio`.
     - Switch to `Persona 5` in `Settings -> Appearance`.
     - Capture and visually inspect: `Home` (`P1–P4` tilted collage cards + active upright `★` card), `ProfileSettingsModal` (`SYSTEM -> CONFIG` alternating white/black strips + crimson sliders), `Sticks -> Curve` (accurate un-skewed spline SVG inside zine card), and `Settings -> Appearance` across `EN`, `ID`, and `JA`.
     - Programmatically assert zero horizontal overflow (`document.documentElement.scrollWidth <= window.innerWidth`) and zero un-loaded fonts (`document.fonts`).
     - Switch back to `Obsidian Studio` and assert zero residual Persona 5 skew/shadows remain.
4. **Pro Code Review & Desktop Executable Build:**
   - Dispatch Pro code reviewer subagent after all changes settle, fix any findings, re-verify full tests + `cargo test --lib` (if needed/clean check), and build final Windows `.exe` installer cleanly.
