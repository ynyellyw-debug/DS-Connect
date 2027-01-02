# DS Connect — Persona 3 Reload Hydro-Kinetic Shard Theme Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper` (frontend layer in `d:\Web Project\Gamesir to DS5\ds5-connect`)  
**Scope:** Frontend-only theme, typography, and CSS architecture upgrade (`src/`, `package.json`, `tests/`). Backend Rust DSP, ViGEm/USB loops, IPC commands, `profiles.json` schemas (`src-tauri/src/*.rs`), and the 6 existing themes (`obsidian-studio` through `persona5`) remain completely unchanged.

---

## 1. Intent, Visual Direction & User Decisions

Add a high-craft **Persona 3** selectable theme (`id: "persona3"`, named **"Persona 3"**) alongside `Obsidian Studio` and `Persona 5` inside `Settings -> Appearance`. Grounded in research on *Persona 3 Reload* (*P3R*) UI, combat HUD, `SYSTEM -> CONFIG`, and typography, this theme embodies P3R's **underwater light refraction & shattered hydro-glass shards** aesthetic—sharply distinct from Persona 5's black/red magazine papercut collage.

### Locked User Decisions
1. **Approach (`1. A` — P3 Reload Hydro-Kinetic Shard):** Deep Midnight Abyss Navy (`#061124`) canvas paired with chamfered/chamfer-beveled geometric shard panels (`clip-path` diagonal cuts at ~12–16°, **no crooked card rotation** on `P1–P4` slots), Electric Cyan (`#00e5ff`) primary highlights, Stark White (`#ffffff`) selection inversion, Cobalt offset depth (`4px 4px 0 #004e98`), Vivid Magenta-Pink (`#ff477e`) secondary curve/dual-layer highlights, and Selection Gold (`#f0c420`) cautions—isolated strictly under `:root[data-theme="persona3"]` with un-skewed geometric DSP calibration plots.
2. **Offline Fonts (`2. setuju`):** Self-host `@fontsource/chakra-petch` (`600.css`, `700.css`) in `package.json` for lightweight Latin Y2K angular display typography (`EN / ID`), while keeping existing `@fontsource-variable/noto-sans-jp` (`JA`, echoing *Rodin/Skip* clean proportions without adding >1 MB of new CJK glyphs) and `@fontsource-variable/jetbrains-mono` (`tabular-nums` telemetry).
3. **Default Boot Theme (`3. iya`):** Retain `"obsidian-studio"` as `DEFAULT_DESIGN_PREFS.themeId` (`THEME_CONCEPTS[0]`). `"persona3"` appends cleanly as `THEME_CONCEPTS[6]`.

### Non-Goals & Anti-Goals
- Do NOT modify Rust DSP code, ViGEm/HidHide polling, profile JSON persistence, or `src-tauri/src/*.rs` (keep uncommitted pre-existing `M src-tauri/src/profiles.rs` untouched).
- Do NOT leak Persona 3 shard cuts, cyan refraction gradients, fonts, or shadows into sibling themes (`obsidian-studio`, `braun-atelier`, `nordic-pane`, `instrument-mono`, `paper-swiss`, `persona5`).
- Do NOT add `backdrop-filter: blur(...)`, animated CSS/SVG noise loops, or GPU shader passes under `[data-theme="persona3"]`.
- Do NOT apply italics (`font-style: italic`) or text-distorting skews to Japanese Kanji/Kana text.

---

## 2. Approaches Considered

### Approach A: Hydro-Kinetic Shard Stylesheet `src/styles/persona3.css` + Self-Hosted Fontsource (Selected)
- Add `"persona3"` to `ThemeId` and `THEME_CONCEPTS` inside `src/themes.ts` (`THEME_CONCEPTS[0]` stays `"obsidian-studio"`).
- Install `@fontsource/chakra-petch` (`600.css`, `700.css`) and import it before `src/styles.css` in `src/main.ts`.
- Author all Persona 3 structural styling exclusively under `:root[data-theme="persona3"]` in a dedicated `src/styles/persona3.css` imported right after `src/styles/persona5.css` in `src/main.ts`.
- **Why this wins:** Mirrors the clean modular architecture proved by `persona5.css`, preserves `tests/design-tokens.test.ts` checks on `src/styles.css`, keeps zero conditional theme styling in `.vue` templates, and eliminates cross-theme leakage.

### Rejected Alternatives
- **Classic FES Retro Only:** Too rigid/PS2-dated for a modern esports DSP workstation compared to *P3 Reload*'s luminous cyan/navy glass shard clarity.
- **Token Swap Only in `themes.ts`:** Re-coloring Obsidian panels blue without diagonal shard bevels, angular Y2K type, and P3R's white + cyan/magenta `CONFIG` strip inversion fails to deliver authentic Persona 3 character.

---

## 3. Token, Typography & Font Architecture

### 3.1 `src/themes.ts` Registration
- Extend `ThemeId` union with `"persona3"`.
- Append `{ id: "persona3", name: "Persona 3", ... }` as `THEME_CONCEPTS[6]`.
- **Recommended layout & tokens:**
  - `colorScheme: "dark"`, `typoVoice: "sans"`, `recommended: { layout: "topbar", surface: "elevated", radius: "sharp" }`
  - `chassis: "#061124"` (Deep Midnight Abyss Navy)
  - `chassisFx`: static layered CSS diagonal cerulean light beam + geometric diamond-shard refraction rule (`linear-gradient(128deg, rgba(0, 229, 255, 0.14) 0%, rgba(0, 102, 204, 0.10) 26%, transparent 26.2%, transparent 66%, rgba(0, 229, 255, 0.08) 66%, rgba(0, 229, 255, 0.08) 72%, transparent 72%), radial-gradient(rgba(125, 211, 252, 0.09) 1px, transparent 1px), linear-gradient(170deg, #091d3e 0%, #061124 58%, #030914 100%)`), static gradients only (zero animated shaders or SVG filters)
  - `chassisFxSize: "100% 100%, 14px 14px, 100% 100%"`, `chassisFxRepeat: "no-repeat, repeat, no-repeat"`
  - `benchFx: "radial-gradient(rgba(0, 229, 255, 0.045) 1px, transparent 1px)"`, `benchFxSize: "16px 16px"`, `benchFxRepeat: "repeat"`
  - `logoFilter: "drop-shadow(1px 1px 0 #00e5ff)"`
  - `panel: "#0b1b36"`, `panel2: "#10284d"`, `well: "#040c1b"`
  - `line: "rgba(125, 211, 252, 0.24)"`, `lineHi: "rgba(0, 229, 255, 0.85)"`
  - `text: "#ffffff"`, `text2: "#cbe6ff"`, `muted: "#84add6"`
  - `inkDark: "#050d1c"`, `solidLight: "#ffffff"`
  - `coral: "#00e5ff"` (Primary Electric Cyan lead)
  - `ice: "#ff477e"` (Vivid P3R Magenta-Pink dual-channel/boost trace — clearly separates Pitch vs Yaw, X vs Y, and Boost vs Damp across charts)
  - `ok: "#2ce6ff"` (Bright Aqua active status)
  - `warn: "#f0c420"` (Classic P3 Selection Gold caution)
  - `sliderTrack: "rgba(148, 209, 255, 0.24)"`, `sliderFill: "#00e5ff"` (valid 6-char hex for `tests/design-tokens.test.ts`)
  - `scopeBg: "#040c1b"`, `scopeDish: "#081730"`, `scopeInk: "#ffffff"`, `scopeGrid: "rgba(0, 229, 255, 0.12)"`, `scopeDash: "rgba(255, 71, 126, 0.45)"`, `scopeRing: "rgba(148, 209, 255, 0.36)"`
  - `cardShadow: "4px 4px 0 #004e98"`
- Localized keys in `src/i18n/locales/{en,id,ja}.ts`:
  - Add `"studio.concept.persona3.arch"` and `"studio.concept.persona3.tagline"`, wired via `archKey` and `taglineKey` on `THEME_CONCEPTS[6]`.
- **CSS Variables & Studio Control Hooks (`!important` over `applyDesignPrefsToRoot` inline styles):**
  - Auxiliary vars inside `:root[data-theme="persona3"]`: `--p3-cyan: var(--coral)` (so Studio accent swatches override cleanly while defaulting `#00e5ff`), `--p3-navy: #061124`, `--p3-slate: #0b1b36`, `--p3-cobalt: #004e98`, `--p3-magenta: #ff477e`, `--p3-paper: #ffffff`, `--p3-gold: #f0c420`, `--p3-shadow-shard: 4px 4px 0 #004e98`, `--p3-shadow-accent: 4px 4px 0 var(--p3-cyan)`, `--p3-modal-shadow: 7px 7px 0 #004e98`, `--p3-display: "Chakra Petch", "Geist Variable", sans-serif`.
  - `[data-radius="sharp"]`: `--radius-frame: 1px !important; --radius-card: 1px !important; --radius-ctrl: 0px !important;`
  - `[data-radius="precision"]`: `--radius-frame: 5px !important; --radius-card: 3px !important; --radius-ctrl: 2px !important;`
  - `[data-radius="soft"]`: `--radius-frame: 9px !important; --radius-card: 6px !important; --radius-ctrl: 3px !important;`
  - `[data-surface="matte"]`: `--p3-shadow-shard: none; --p3-shadow-accent: none; --p3-modal-shadow: none;`
  - `[data-surface="glass"]`: `--panel: rgba(11, 27, 54, 0.88) !important; --panel-2: rgba(16, 40, 77, 0.90) !important; --well: rgba(4, 12, 27, 0.84) !important;` with explicit `backdrop-filter: none; -webkit-backdrop-filter: none;`.

### 3.2 Multilingual Typography Rules (`EN / ID / JA` & `TypographyVoiceMode`)
- **`EN` & `ID` under `data-typo="sans"` (Studio `"Auto"` / `"Sans"`):**
  - Display headers & angular controls (`.brand-title`, `.home-center-headline`, `.slot-id-label`, `.pawon-title`, `.studio-title`, `.wing-dz`, `.topbar-tab`, `.seg-btn`, `.btn`, `.card-title`, `.curve-title`, `.slot-game-title`, `.wing-title-btn`, `.curve-card`, `.topbar-chip`, `.theme-quick-btn`): `--p3-display` (`"Chakra Petch"` weights `600`/`700` explicitly bundled, zero synthetic bolding).
  - Body hints & dense copy (`.caution-note`, `.studio-sub`, `.curve-footer`) stay crisp `--sans` (`Geist Variable`); numbers stay `--mono` (`JetBrains Mono Variable`, `tabular-nums`).
- **`JA` (`:root[data-theme="persona3"][data-lang="ja"]`):**
  - Override `--p3-display` to `"Noto Sans JP Variable", sans-serif` with `font-style: normal`, `line-break: strict`, `text-shadow: none`, and `font-synthesis-weight: none` (zero CJK stroke smearing, zero skewed Kanji labels).
- **`Mono` Override (`:root[data-theme="persona3"][data-typo="mono"]`):**
  - Switch display/control selectors cleanly to `var(--mono)` while preserving abyss-navy / cyan shard styling.

---

## 4. Extreme Hydro-Kinetic Shard Styling (`src/styles/persona3.css`)

### 4.1 Topbar Shell & Diagonal Command Blades
- `.topbar-shell`: deep `#050e1e` strip framed by a sharp `2px solid var(--p3-cyan)` bottom light beam (`box-shadow: 0 2px 0 rgba(0, 229, 255, 0.25)`).
- `.topbar-tab`: crisp forward-slanted P3R blade (`clip-path: polygon(9px 0%, 100% 0%, calc(100% - 9px) 100%, 0% 100%)`), frosted-ice slate fill (`rgba(0, 229, 255, 0.06)`), crisp `#cbe6ff` text.
  - `:hover`: electric cyan highlight fill (`rgba(0, 229, 255, 0.22)`), crisp white text, subtle `-1px` lift.
  - `.active`: **Stark White `#ffffff` fill + Deep Navy `#050d1c` ink** sliced on the left edge by a `5px` Electric Cyan stripe and accented by a razor diagonal Magenta-Cyan chevron/diamond pip (`clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%)` filled `#ff2b5e` on white for accessible high contrast!).
- `.topbar-theme-chip .theme-dot`: `background: var(--p3-magenta) !important; border: 1px solid #040c1b;` (overrides inline `App.vue` dot color cleanly!).
- Compact `@media (max-width: 1140px)`: shrink `.topbar-tab` (`padding: 4px 7px; font-size: 11.5px; clip-path: polygon(5px 0%, 100% 0%, calc(100% - 5px) 100%, 0% 100%)`), hide chevron pip, clamp `.topbar-profile-chip { max-width: 132px; }` & `.topbar-theme-chip { max-width: 108px; }` so all 7 JA tabs (`ホーム ... 設定`) stay fully visible at `1020x700`.

### 4.2 Home Overview (`HomeOverviewPanel.vue` + `StickDotMatrixScope.vue`)
- **Upper 3-Column Tartarus / Analyze Wings (`.dot-scope-wing` & `.home-center-stage`):**
  - `.dot-scope-wing`: layered Abyss Slate `#0b1b36` card with chamfered top-right shard corner (`clip-path` subtle bezel OR `1.5px solid rgba(0, 229, 255, 0.65)`), cobalt shadow (`var(--p3-shadow-shard)`), crowned by slanted Electric Cyan `.wing-title-btn` (`background: var(--p3-cyan); color: #050d1c` with counter-skewed Latin text, reset to upright on `JA`).
  - `.home-center-stage`: `min-width: 0;`, translucent abyss gradient framing DualSense, `.home-center-headline` anchored by `4px solid var(--p3-cyan)` left beam + subtle magenta-cyan gradient aura line.
- **Lower `P1–P4` Upright Tactical Shard Dock (`.slots-grid-4`, `.slot-card`):**
  - Distinct from Persona 5: `P1–P4` stay **crisply aligned upright (0deg rotation)** with angular `var(--radius-card)` corners (`border: 1.5px solid rgba(125, 211, 252, 0.55)`, `box-shadow: var(--p3-shadow-shard)`), avoiding `clip-path` on outer shadowed card frames so cobalt offset shadows render cleanly without clipping. This gives modern Y2K hydro-tech discipline instead of chaotic zine tilt!
  - **Active Slot Card (`.slot-card.active`):** ignites with `border-color: var(--p3-cyan)`, bright inner cyan refraction gradient (`linear-gradient(155deg, rgba(0, 229, 255, 0.14) 0%, #0b1b36 52%)`), `box-shadow: var(--p3-shadow-accent)`, `.slot-id-label` diamond badge (`#050d1c` text on `#00e5ff`), and `.slot-state-txt.on` vivid P3R Magenta/Cyan active badge (`background: #d91b4c` / border `var(--p3-cyan)` crisp `#ffffff` ink).
  - `.slot-game-row:hover` & `.slot-game-row.current`: invert crisply to `#ffffff` white plate with `#050d1c` ink, cyan border, and vivid `#d91b4c` active indicator dot (`.status-dot.ok` overrides pale cyan so white-row dots pop clearly!).

### 4.3 P3R Calling & `SYSTEM -> CONFIG` Modal (`ProfileSettingsModal.vue`)
- `.pawon-backdrop`: deep ocean midnight scrim (`rgba(4, 10, 24, 0.86)`) with diagonal cerulean refraction beams — **explicit `backdrop-filter: none; -webkit-backdrop-filter: none;`** (and likewise `backdrop-filter: none` on `.pawon-float-pill`, `.monogram-chip` inside the modal!).
- `.pawon-modal`: deep `#061124` frame, `2px solid var(--p3-cyan)` border, chamfered `.pawon-art-banner` diagonal cut (`clip-path: polygon(0 0, 100% 0, 100% calc(100% - 10px), 10px 100%, 0 100%)`), cobalt `7px 7px 0 #004e98` offset shadow.
- `.pawon-check-row` (**P3R `CONFIG` dual-layer highlight**): inactive rows sit cleanly on `#08162e` navy with cerulean line; hover/checked rows flash to crisp **#ffffff white slab + #050d1c ink** edged with **Electric Cyan (`var(--p3-cyan)`) border** + **Magenta (`3px 3px 0 #ff2b5e`) hard offset** + diamond marker (`clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%)` in `#d91b4c`).
- `.pawon-footer` primary CTA (`.btn-accent` / `.btn-primary`): **Electric Cyan `#00e5ff` fill + Void Navy `#050d1c` bold ink** with white border; hover shifts crisply to `#ffffff` white + `#ff2b5e` magenta shadow!

### 4.4 Hardware Workbench, Curves, Sliders & Settings (`Sticks`..`Settings`)
- **Geometry-Protected Diagrams (`transform: none`):** Explicitly pin `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, and `.ds5-canvas-el` to `transform: none`.
- **Clean Outer Cards vs Architectural Dividers:** Outer panel cards (`:is(.ctrl-card, .angle-box, .settings-card, .vis-stage, .curve-stage, .oled-stage)`) get crisp `1.5px solid rgba(125, 211, 252, 0.58)` borders, `var(--radius-card)`, and `var(--p3-shadow-shard)`. Nested strips (`.strip-block`, `.telemetry-strip`, `.tel-cell`, `.signal-summary`, `.sig-card`) remain borderless cards using subtle cyan horizontal/vertical rules and `padding-left: 8px` on `:first-child` (avoiding boxed double-shadows!).
- **DualRangeSlider & Single Range Track Isolation:** `:root[data-theme="persona3"] input[type="range"]:not(.thumb-input)::-webkit-slider-runnable-track` renders a clean angular `5px` bar with cyan progress fill; `.thumb-input::-webkit-slider-runnable-track` stays transparent & borderless, while `:is(.slider-track, .slider-track:hover, .slider-track:focus-within) .track-bg` & `.track-fill` outscore Vue scoped `:hover` specificity and render the sharp `5px` bar with `var(--p3-cyan)` fill. Thumbs render as crisp angular cyan-trimmed diamond/tall bars (`border-radius: 1px`, `#ffffff` core, `#050d1c` frame, hover highlights Magenta `#ff2b5e` border).
- **High-Contrast `.just-applied` Flash:** Button flash (`:is(.btn, .theme-quick-btn, .topbar-chip, .curve-card).just-applied`) switches to deep `#040c1b` background + `#00e5ff` cyan text/border (`>11:1` contrast); `.concept-row.just-applied` keeps white `#ffffff` backing + `#050d1c` ink + `#ff2b5e` magenta border; `.btn-primary.just-applied` uses Magenta `#ff2b5e` + white ink.
- **Reduced Motion (`data-motion="reduced"`, `prefers-reduced-motion: reduce`):** `transition: none` across interactive controls and range thumbs.

---

## 5. Verification Plan

1. **Automated Unit & Token Tests (`node --test tests/*.test.ts`):**
   - Extend `tests/design-tokens.test.ts` cleanly:
     - Verify `"persona3"` registered in `THEME_CONCEPTS[6]`, `DEFAULT_DESIGN_PREFS.themeId === "obsidian-studio"` unchanged, valid `text2` & hex `sliderFill` (`#00e5ff`), and localized `archKey` / `taglineKey` across `en.ts`, `id.ts`, `ja.ts`.
     - Verify `src/main.ts` imports `@fontsource/chakra-petch/{600,700}.css` before `./styles.css` and imports `./styles/persona3.css` after `./styles.css` without removing `./styles/persona5.css`.
     - Verify `src/styles/persona3.css` strictly prefixes every top-level CSS selector (including top-level comma items and inside `@media`) with `:root[data-theme="persona3"]`, enforces `!important` radius/glass custom properties, protects `.thumb-input` + `DualRangeSlider`, avoids heavy shadow nesting on `.strip-block`/`.tel-cell`/`.sig-card`, neutralizes all `backdrop-filter: none`, guards `data-lang="ja"` upright/non-faux-bold typography & `<=1140px` compact topbar fit, and pins `transform: none` on all 15 SVG/Canvas diagram selectors.
2. **Type-Check & Production Asset Build:**
   - Run `.\node_modules\.bin\vue-tsc.cmd --noEmit` and `npm.cmd run build`; verify Chakra Petch `.woff2` bundles exist in `dist/assets/` cleanly under CSP `'self'`.
3. **Live Browser Visual Verification (`1280x760` & `1020x700` across `EN / ID / JA`):**
   - Boot default `Obsidian Studio` -> switch to `Persona 3` -> inspect `Home` (chamfered cyan wings, upright aligned `P1–P4` shard deck, white active game dot crimson-magenta dot contrast), `ProfileSettingsModal` (`CONFIG` white+cyan+magenta inverted rows, crisp sliders, zero blur), `Sticks -> Curve` (straight `.curve-svg` & `.dish-svg`, single-track `DualRangeSlider`), `Settings -> Appearance` (`.just-applied` white card readability), `JA 1020x700` (all 7 tabs visible, `P1 を使用中` crisp `Noto Sans JP`), -> revert cleanly to `Obsidian Studio` and test zero leaks.
4. **Pro Code Review & Desktop `.exe` Build:**
   - Fresh `research` (`Model: "pro"`) whole-branch review, TDD fix any Important/Critical findings, re-verify full test suite, and rebuild Windows NSIS `.exe` via `npm.cmd run tauri build`.
