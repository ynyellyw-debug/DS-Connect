# DS Connect — NieR:Automata YoRHa Bunker OS Theme Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper` (frontend layer in `d:\Web Project\Gamesir to DS5\ds5-connect`)  
**Scope:** Frontend-only theme, typography, and CSS architecture upgrade (`src/`, `package.json`, `tests/`). Backend Rust DSP, ViGEm/USB loops, IPC commands, `profiles.json` schemas (`src-tauri/src/*.rs`), and the 7 existing themes (`obsidian-studio` through `persona3`) remain completely unchanged.

---

## 1. Intent, Visual Direction & User Decisions

Add a high-craft **NieR:Automata — YoRHa Bunker OS** selectable theme (`id: "nier-yorha"`, display name **"NieR YoRHa"**) alongside `Obsidian Studio`, `Persona 5`, and `Persona 3` inside `Settings -> Appearance`. Drawing directly from YoRHa's tactical android OS, Plug-in Chip grid menus, and `SYSTEM` screen architecture under Yoko Taro's *"warm beige"* directive, this theme brings a crisp, warm monochrome-parchment mechanical UI distinct from all existing dark themes and cool Swiss Paper.

### Locked User Decisions
1. **Sequence & Approach (`1. setuju` — Stage 1 of `NieR -> Evangelion -> ZZZ`, *YoRHa Warm Parchment*):** Implement `"nier-yorha"` first as a warm light-mode parchment workstation (`#d6d0b8` chassis, `#ebe6d3` panels, `#454239` charcoal-sepia ink, subtle graph-grid hairlines, double-border container framing, `■` block cursor active indicators, and `#9e3b25` rust-terracotta alerts), isolated strictly under `:root[data-theme="nier-yorha"]`.
2. **Light Parchment Scope Plots (`2a`):** Calibration curve charts, Stick dot-matrix radar wings, and stick circularity scopes use warm schematic parchment fills (`#e3dec8` / `#dad4bc`) paired with high-contrast charcoal splines (`#35332d`), steel-teal secondary traces (`#225c6e`), and rust-terracotta accents (`#9e3b25`), remaining strictly un-skewed (`transform: none`).
3. **Font & Boot Default (`3. obsidian`):** Install self-hosted `@fontsource/ibm-plex-sans` (`500.css`, `600.css`, Latin weights) paired with existing `Noto Sans JP Variable` (`JA`, matching clean *FOT-Rodin* geometric legibility) and `JetBrains Mono Variable` (`tabular-nums`). Keep `DEFAULT_DESIGN_PREFS.themeId === "obsidian-studio"` (`THEME_CONCEPTS[0]`); append `"nier-yorha"` as `THEME_CONCEPTS[7]`.

### Non-Goals & Anti-Goals
- Do NOT touch Rust DSP code, ViGEm/HidHide polling, profile JSON persistence, or `src-tauri/src/*.rs` (keep uncommitted pre-existing `M src-tauri/src/profiles.rs` untouched).
- Do NOT leak beige parchment styles, hairline double borders, or `IBM Plex Sans` into any sibling theme (`obsidian-studio` through `persona3`).
- Do NOT use `backdrop-filter: blur(...)`, animated CRT scanline flicker shaders, or idle CSS animations that stress low-spec GPUs.
- Do NOT use low-contrast muddy tan text on parchment or apply italic/skew transforms to Japanese Kanji/Kana strings.

---

## 2. Approaches Considered

### Approach A: Isolated Stylesheet `src/styles/nier.css` + Self-Hosted Fontsource (Selected)
- Add `"nier-yorha"` to `ThemeId` and append it as `THEME_CONCEPTS[7]` in `src/themes.ts`.
- Install `@fontsource/ibm-plex-sans` (`500.css`, `600.css`) in `package.json` and import before `./styles.css` in `src/main.ts`.
- Author all YoRHa Bunker UI rules strictly under `:root[data-theme="nier-yorha"]` in `src/styles/nier.css` imported right after `src/styles/persona3.css` in `src/main.ts`.
- **Why this wins:** Matches the clean isolated architecture established by `persona5.css` and `persona3.css`, preserves `src/styles.css` base test invariants, avoids Vue template conditionals, and eliminates cross-theme leaks cleanly.

---

## 3. Token, Typography & WCAG Contrast Architecture

### 3.1 `src/themes.ts` Registration
- Extend `ThemeId` union with `"nier-yorha"`.
- Append `{ id: "nier-yorha", name: "NieR YoRHa", ... }` as `THEME_CONCEPTS[7]` (`name` stays concise so `.topbar-theme-chip` never truncates prematurely).
- **Recommended layout & WCAG-checked tokens (`colorScheme: "light"`):**
  - `typoVoice: "sans"`, `recommended: { layout: "topbar", surface: "elevated", radius: "sharp" }`
  - `chassis: "#d6d0b8"` (Warm YoRHa Parchment)
  - `chassisFx`: static delicate graph-paper hairline grid (`linear-gradient(rgba(69, 66, 57, 0.055) 1px, transparent 1px), linear-gradient(90deg, rgba(69, 66, 57, 0.055) 1px, transparent 1px), linear-gradient(165deg, #dfd9c3 0%, #cfc9b0 100%)`)
  - `chassisFxSize: "24px 24px, 24px 24px, 100% 100%"`, `chassisFxRepeat: "repeat, repeat, no-repeat"`
  - `benchFx: "radial-gradient(rgba(69, 66, 57, 0.07) 1px, transparent 1px)"`, `benchFxSize: "16px 16px"`, `benchFxRepeat: "repeat"`
  - `logoFilter: "invert(0.91) sepia(0.24) saturate(1.45) hue-rotate(-6deg) contrast(1.18)"` (renders crisp sepia DS logo on light topbar)
  - `panel: "#ebe6d3"` (Warm Ivory-Beige card), `panel2: "#c8c2aa"` (Tactile pressed plate), `well: "#dfd9c3"` (Recessed parchment tray)
  - `line: "rgba(69, 66, 57, 0.24)"`, `lineHi: "rgba(69, 66, 57, 0.72)"`
  - `text: "#35332d"` (~10.1:1 on `panel`), `text2: "#4d493f"` (~7.4:1 on `panel`), `muted: "#5c574b"` (~5.6:1 AA on `panel`)
  - `inkDark: "#f4f1ea"` (Cream text/fill used where themes expect contrasting light-on-dark surface ink), `solidLight: "#454239"` (YoRHa dark charcoal-sepia active block)
  - `coral: "#9e3b25"` (Rust-Terracotta warning/alert primary, ~5.6:1 on parchment & ~6.2:1 with `#f4f1ea`)
  - `ice: "#225c6e"` (Steel Terminal Teal secondary trace, >=6.4:1 on `#dad4bc` parchment scopes)
  - `ok: "#2f6f3e"` (Tactical YoRHa Moss Green, >=5.2:1 on `panel`)
  - `warn: "#9e4a12"` (Burnished Amber Alert)
  - `sliderTrack: "rgba(69, 66, 57, 0.24)"`, `sliderFill: "#454239"` (valid 6-char hex)
  - `scopeBg: "#e3dec8"`, `scopeDish: "#dad4bc"`, `scopeInk: "#35332d"`, `scopeGrid: "rgba(53, 51, 45, 0.14)"`, `scopeDash: "rgba(158, 59, 37, 0.48)"`, `scopeRing: "rgba(53, 51, 45, 0.36)"`
  - `cardShadow: "3px 3px 0 rgba(69, 66, 57, 0.28)"`
- Localized keys in `src/i18n/locales/{en,id,ja}.ts`:
  - Add `"studio.concept.nier-yorha.arch"` and `"studio.concept.nier-yorha.tagline"`, wired via `archKey` and `taglineKey`.
- **CSS Variables & Studio Control Hooks (`!important` over `applyDesignPrefsToRoot` inline styles):**
  - Auxiliary tokens in `:root[data-theme="nier-yorha"]`: `--nier-charcoal: #454239`, `--nier-ink: #35332d`, `--nier-cream: #f4f1ea`, `--nier-parchment: #ebe6d3`, `--nier-parchment-deep: #d6d0b8`, `--nier-rust: var(--coral)`, `--nier-teal: var(--ice)`, `--nier-shadow-blk: 3px 3px 0 rgba(69, 66, 57, 0.28)`, `--nier-shadow-modal: 6px 6px 0 rgba(69, 66, 57, 0.36)`, `--nier-display: "IBM Plex Sans", "Geist Variable", sans-serif`.
  - `[data-radius="sharp"]` (recommended default): `--radius-frame: 0px !important; --radius-card: 0px !important; --radius-ctrl: 0px !important;`
  - `[data-radius="precision"]`: `--radius-frame: 3px !important; --radius-card: 2px !important; --radius-ctrl: 1px !important;`
  - `[data-radius="soft"]`: `--radius-frame: 6px !important; --radius-card: 4px !important; --radius-ctrl: 2px !important;`
  - `[data-surface="matte"]`: `--nier-shadow-blk: none; --nier-shadow-modal: none;`
  - `[data-surface="glass"]`: `--panel: rgba(235, 230, 211, 0.90) !important; --panel-2: rgba(200, 194, 170, 0.92) !important; --well: rgba(223, 217, 195, 0.86) !important;` with explicit `backdrop-filter: none; -webkit-backdrop-filter: none;`.

### 3.2 Multilingual Typography Rules (`EN / ID / JA` & `TypographyVoiceMode`)
- **`EN` & `ID` under `data-typo="sans"` (Studio `"Auto"` / `"Sans"`):**
  - Headings, topbar tabs, card titles, buttons, and slot IDs use `--nier-display` (`"IBM Plex Sans"` `500`/`600`, wide clean architectural tracking `0.02em`), avoiding uppercase bloat where mixed-case mechanical log legibility reads sharper (`brand-title` & card headers crisp uppercase/tracking).
  - Body text & hint notes keep `--sans`; coordinates & telemetry keep `--mono` (`JetBrains Mono Variable`, `tabular-nums`).
- **`JA` (`:root[data-theme="nier-yorha"][data-lang="ja"]`):**
  - Override `--nier-display` cleanly to `"Noto Sans JP Variable", sans-serif` with `font-style: normal`, `line-break: strict`, `font-synthesis-weight: none`, `text-shadow: none`, and `letter-spacing: 0` across all headers, tabs, buttons, chips, and badges.
- **`Mono` Override (`:root[data-theme="nier-yorha"][data-typo="mono"]`):**
  - Apply `var(--mono)` across display/tab/control typography while keeping warm parchment YoRHa styling intact.

---

## 4. YoRHa Bunker OS Component Styling (`src/styles/nier.css`)

### 4.1 Topbar Shell & Terminal Command Strip
- `.topbar-shell`: warm beige `#ebe6d3` plate grounded by a thick `2px solid #454239` bottom hairline + secondary `1px` lower rule (`box-shadow: 0 2px 0 rgba(69, 66, 57, 0.16)`).
- `.topbar-tab`: sharp rectangular terminal block (`border-radius: 0`, crisp spacing); inactive = `#35332d` ink on subtle `#d6d0b8` tray (`rgba(69, 66, 57, 0.06)`).
  - `:hover`: darkens cleanly (`rgba(69, 66, 57, 0.16)`).
  - `.active`: **YoRHa Block Inversion (`background: #454239; color: #f4f1ea;`)** prefixed by a crisp **`■` square cursor pip (`::before` `width: 7px; height: 7px; background: #f4f1ea; flex-shrink: 0`)**; `.nav-icon` inherits crisp `#f4f1ea`.
- `.topbar-theme-chip`: `#454239` charcoal badge with `#f4f1ea` cream ink; `.topbar-theme-chip .theme-dot` uses `background: #e06c50 !important; border: 1px solid #f4f1ea;` (clean terracotta pip visible on `#454239`, overriding `App.vue` inline dot color!).
- `.topbar-profile-chip` clamped cleanly (`max-width: 164px`); `@media (max-width: 1200px)` compacts topbar padding (`4px 7px`, `.topbar-profile-chip { max-width: 132px; }`, `.topbar-theme-chip { max-width: 108px; }`) and hides `.topbar-tab.active::before` so all 7 JA tabs (`ホーム ... 設定`) stay visible at `1020x700` without overlap or pinch.

### 4.2 Home Overview (`HomeOverviewPanel.vue` + `StickDotMatrixScope.vue`)
- **Upper 3-Column Android Diagnostics (`Home`):**
  - `.dot-scope-wing`: YoRHa double-lined warm parchment container (`background: var(--panel); border: 1px solid var(--nier-charcoal); box-shadow: inset 0 0 0 2px var(--panel), inset 0 0 0 3px rgba(69, 66, 57, 0.25), var(--nier-shadow-blk);`) topped by an inverted `#454239` charcoal `.wing-title-btn` bar (`color: #f4f1ea`, zero skew transform!).
  - `.home-center-stage`: `min-width: 0;`, parchment subtle border frame, `.home-center-headline` flanked by YoRHa `■` dark charcoal rule (`border-left: 5px solid var(--nier-charcoal); padding-left: 8px`). Notice `DualSenseHeroStage` sits naturally over light parchment with soft `#c8c2aa` / `#ebe6d3` aluminum-beige shading and crisp dark seams.
- **Lower `P1–P4` Plug-in OS Chip Dock (`.slots-grid-4`, `.slot-card`):**
  - Crisp upright rectangular grid plates (`0deg` alignment) evoking YoRHa Plug-in Chip modules: `1px solid rgba(69, 66, 57, 0.55)` border, subtle `inset 0 2px 0 rgba(69, 66, 57, 0.14)` top header line, `box-shadow: var(--nier-shadow-blk)`.
  - **Active Card (`.slot-card.active`):** full `1.5px solid #454239` double-rule perimeter + left `#454239` `4px` chip latch strip + `.slot-id-label` (`#454239` charcoal block, `#f4f1ea` cream ink) + `.slot-state-txt.on` inverted rust-terracotta tag (`#9e3b25`, `#f4f1ea` text) with diamond `◆` CSS marker (`clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%)`).
  - `.slot-game-row:hover` & `.slot-game-row.current`: invert cleanly to `#454239` dark charcoal slab with `#f4f1ea` cream ink and `#e06c50` terracotta active `.status-dot.ok` dot!

### 4.3 YoRHa `SYSTEM` Modal (`ProfileSettingsModal.vue`)
- `.pawon-backdrop`: desaturated warm sepia scrim (`rgba(53, 51, 45, 0.72)`) with faint `14px` grid overlay — **explicit `backdrop-filter: none`** on `.pawon-backdrop`, `.pawon-float-pill`, and `.monogram-chip` (pills switch cleanly to opaque `#454239` charcoal backing with `#f4f1ea` cream text so overlay contrast over game artwork stays >=7:1!).
- `.pawon-modal`: `#ebe6d3` parchment dialog bounded by sharp `#454239` outer border + inner double hairline inset + `--nier-shadow-modal`.
- Left `.pawon-left` (light `#dfd9c3` tray) & `.pawon-stat-cell` (parchment cells anchored by `3px solid #454239` left terminal bar).
- Right **OS Configuration Rows (`.pawon-check-row`):** inactive = `#dfd9c3` recessed parchment with `#35332d` text; `:hover` & `.checked` = **YoRHa full `#454239` charcoal inversion with `#f4f1ea` cream text** (`font-weight: 600`) and crisp `#f4f1ea` **`■` square cursor box** (`::before` or trailing pip), `.pawon-check-meta` inverting cleanly to `#f4f1ea`!
- `.pawon-footer` primary CTA (`.btn-accent` / `.btn-primary`): solid `#454239` charcoal with `#f4f1ea` text; hover switches to `#9e3b25` rust-terracotta (`#f4f1ea` ink, >=6.2:1!).

### 4.4 Hardware Workbench, Light Parchment Diagrams & Sliders
- **Geometry-Protected Diagrams (`transform: none`):** Explicitly pin `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, and `.ds5-canvas-el` to `transform: none`. Light parchment tokens (`#e3dec8`/`#dad4bc`) keep every chart spline, dot grid, deadzone arc, and DualSense overlay legible cleanly.
- **Outer Cards vs Architectural Dividers:** Outer cards (`:is(.ctrl-card, .angle-box, .settings-card, .vis-stage, .curve-stage, .oled-stage)`) carry YoRHa double-border hairline styling + `var(--nier-shadow-blk)`. Inner dividers use `.strip-block:not(:last-child)` (`border-bottom-color`) and `:is(.tel-cell, .sig-card)` (`border-right-color` + `padding-left: 8px` on `:first-child`) so `:last-child`, `:nth-child(2n)`, and `<=720px` `border-right: none` resets work seamlessly.
- **`vis-stage` Wrap Safety (`1020x700` ID/JA):** `.vis-top { flex-wrap: wrap; min-width: 0; }`, `.vis-actions { min-width: 0; max-width: 100%; flex-shrink: 1; flex-wrap: wrap; }`, `.vis-footer { flex-wrap: wrap; gap: 4px; font-size: 10px; }` prevent `Reset` button or telemetry coordinates from grazing the card border.
- **Range Sliders & `DualRangeSlider`:** Exclude `:not(.thumb-input)` on generic track rules, clear `.thumb-input::-webkit-slider-runnable-track`, outscore scoped hover via `:is(.slider-track, .slider-track:hover, .slider-track:focus-within) .track-fill { background: var(--nier-charcoal); }`, and render crisp `10px x 16px` rectangular YoRHa thumb sliders (`background: #454239`, border `1.5px solid #f4f1ea`, shadow `2px 2px 0 #9e3b25` on hover/focus).
- **Apply Flash & Disabled Controls:**
  - `:is(.btn, .theme-quick-btn, .topbar-chip, .curve-card).just-applied`: `#454239` charcoal fill + `#f4f1ea` cream ink (`9.2:1`) + `#9e3b25` border.
  - `.concept-row.just-applied`: `#c8c2aa` soft sepia highlight + `#35332d` ink + `#9e3b25` border.
  - `:is(.btn-primary.just-applied, .btn-accent.just-applied, .concept-row.active.just-applied .concept-state)`: `#9e3b25` rust-terracotta fill + `#f4f1ea` cream ink (`6.2:1`).
  - `:hover:not(:disabled)` on buttons & muted disabled appearance preserved cleanly.
- **Reduced Motion:** Neutralize transitions cleanly under `[data-motion="reduced"]` & `@media (prefers-reduced-motion: reduce)`.

---

## 5. Verification Plan

1. **Automated Unit & Token Tests (`node --test tests/*.test.ts`):**
   - Assert `"nier-yorha"` registered at `THEME_CONCEPTS[7]` while `DEFAULT_DESIGN_PREFS.themeId === "obsidian-studio"` & `THEME_CONCEPTS[0].id === "obsidian-studio"` stay intact, `sliderFill: "#454239"`, `colorScheme: "light"`, valid `text2`, and localized `archKey`/`taglineKey` across `en.ts`, `id.ts`, `ja.ts`.
   - Assert `src/main.ts` imports `@fontsource/ibm-plex-sans/{500,600}.css` before `./styles.css` and `./styles/nier.css` after `./styles/persona3.css`.
   - Assert `src/styles/nier.css` enforces strict `:root[data-theme="nier-yorha"]` scoping on every top-level comma selector, `!important` radius/glass props, `backdrop-filter: none`, `DualRangeSlider` specificity & `.strip-block`/`.tel-cell` non-clobbering border-color rules, JA upright typography, compact topbar & `.vis-stage` wrapping, and `transform: none` on all 15 SVG/Canvas selectors.
2. **Type-Check & Production Build:** Run `vue-tsc --noEmit` & `npm.cmd run build`; verify `ibm-plex-sans-*.woff2` bundled cleanly in `dist/assets/`.
3. **Live Browser Verification (`1280x760` & `1020x700` across `EN / ID / JA`):**
   - Boot default `Obsidian Studio` -> switch to `NieR YoRHa` -> inspect `Home` (warm parchment, `P1–P4` chip cards, light `.dot-matrix-svg`, crisp DualSense seams), `ProfileSettingsModal` (`SYSTEM` inverted charcoal rows & unblurred pills), `Sticks -> Curve` (`2a` light parchment `.curve-svg` & `.dish-svg`, single-track sliders, wrapped `Reset` & `vis-footer` at `1020x700` ID), `JA 1020x700` (all 7 tabs + crisp `Noto Sans JP`), and full roundtrip `NieR YoRHa -> Persona 5 -> Persona 3 -> Obsidian Studio` with zero style bleed.
4. **Pro Review & Desktop `.exe` Build:** Fresh `research` (`Model: "pro"`) review, fix any Critical/Important findings via TDD, re-verify full test suite, and compile updated `DS Connect_0.1.0_x64-setup.exe`.
