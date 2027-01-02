# DS Connect — Neon Genesis Evangelion NERV MAGI Emergency Theme Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper` (frontend layer in `d:\Web Project\Gamesir to DS5\ds5-connect`)  
**Scope:** Frontend-only theme, typography, and CSS architecture upgrade (`src/`, `package.json`, `tests/`). Backend Rust DSP, ViGEm/USB loops, IPC commands, `profiles.json` schemas (`src-tauri/src/*.rs`), and the 8 existing themes (`obsidian-studio` through `nier-yorha`) remain completely unchanged.

---

## 1. Intent, Visual Direction & User Decisions

Add a high-craft **Neon Genesis Evangelion — NERV MAGI Emergency OS** selectable theme (`id: "evangelion-magi"`, display name **"NERV MAGI"**) alongside `Obsidian Studio`, `Persona 5`, `Persona 3`, and `NieR YoRHa` inside `Settings -> Appearance`. Grounded in the NERV Supercomputer command center (`MELCHIOR-1 / BALTHASAR-2 / CASPER-3`) during **Emergency / Red Alert**, the theme delivers an orthogonal `0deg` CRT terminal experience distinct from Persona 5's diagonal zine paper collage via crimson-obsidian hexagonal honeycomb void backdrops, 45° diagonal hazard warning bars, tactical amber corner L-brackets, blazing `#FF9D3B` / `#FFE8D1` phosphor readouts, and phosphor green `#39FF6A` dual vectors.

### Locked User Decisions
1. **Emergency Mode (`1. emergency mode`):** Use **NERV Emergency Alert** visual identity (`#090304` CRT void, `#A80D18` / `#FF424E` Emergency Red plates & signals, `#FF9D3B` Tactical Amber readouts & corner brackets, `#39FF6A` Phosphor System Green lock indicators, `#FFCC00` caution pip accents, 45° crimson/black hazard bars, and crisp CRT honeycomb lattice) — avoiding eye-straining red-on-red body paragraphs by pairing `#FFE8D1` cream-amber & `#FF9D3B` amber text against `#120607` CRT panels.
2. **Dark CRT Calibration Scopes (`2. setuju`):** Calibration curve charts, Stick dot-matrix wings, and stick circularity scopes render inside dark cathode-tube scopes (`#060203` / `#0A0304`) mapped cleanly to the existing CSS custom-property slots without editing `.vue` templates: CRT amber grid (`rgba(255, 140, 0, 0.12)`), cream-amber primary spline & oscilloscope text (`#FFE8D1` via `--scope-ink`), phosphor green curve halo & circularity rim (`#39FF6A` via `--ice` & `--scope-ring`), and hazard red 1:1 dashed reference / cardinal ticks / interactive hover trace (`#FF424E` via `--coral` & `--scope-dash`), strictly pinned to `transform: none`.
3. **Typography & Safe Default (`Obsidian Studio` preserved):** Self-host `@fontsource/shippori-mincho` (`800.css` heavy *EVA-Matisse EB* style Mincho serif for display titles, `P1–P4` MAGI IDs, and JA display headings) paired with existing `@fontsource/barlow-condensed/700.css` (condensed industrial control labels), `@fontsource-variable/noto-sans-jp` (compact JA UI controls), and `JetBrains Mono Variable` (`tabular-nums`). `DEFAULT_DESIGN_PREFS.themeId` stays `"obsidian-studio"` (`THEME_CONCEPTS[0]`); `"evangelion-magi"` appends at `THEME_CONCEPTS[8]`.

### Non-Goals & Anti-Goals
- Do NOT touch Rust DSP code, ViGEm/HidHide polling, profile JSON persistence, or `src-tauri/src/*.rs` (keep uncommitted pre-existing `M src-tauri/src/profiles.rs` untouched).
- Do NOT leak MAGI crimson/amber styles, honeycomb patterns, or Mincho fonts into any sibling theme (`obsidian-studio` through `nier-yorha`).
- Do NOT use `backdrop-filter: blur(...)`, animated blinking alarm strobe keyframes, or skewed/slanted text containers (`0deg` strictly orthogonal hardware terminal).
- Do NOT imitate Persona 5 (white+black tilted comic slashes/halftones) or place low-contrast red text on dark red backgrounds.

---

## 2. Approaches Considered

### Approach A: Isolated Stylesheet `src/styles/evangelion.css` + Self-Hosted Fontsource (Selected)
- Add `"evangelion-magi"` to `ThemeId` and append it as `THEME_CONCEPTS[8]` in `src/themes.ts`.
- Install `@fontsource/shippori-mincho` (`800.css`) in `package.json` and import before `./styles.css` in `src/main.ts`.
- Author all NERV MAGI Emergency rules strictly under `:root[data-theme="evangelion-magi"]` in `src/styles/evangelion.css` imported right after `src/styles/nier.css` in `src/main.ts`.
- **Why this wins:** Matches the clean isolated architecture established by `persona5.css`, `persona3.css`, and `nier.css`, guarantees zero bleed across all 8 other themes, requires zero `.vue` template branching, and keeps bundle bloat controlled because Vite bundles only the imported `800.css` subset.

---

## 3. Token, Typography & WCAG Contrast Architecture

### 3.1 `src/themes.ts` Registration
- Extend `ThemeId` union with `"evangelion-magi"`.
- Append `{ id: "evangelion-magi", name: "NERV MAGI", ... }` as `THEME_CONCEPTS[8]`.
- **Recommended layout & WCAG-verified CRT Emergency tokens (`colorScheme: "dark"`):**
  - `typoVoice: "sans"`, `recommended: { layout: "topbar", surface: "elevated", radius: "sharp" }`
  - `chassis: "#090304"` (Deep CRT Burgundy-Obsidian Void)
  - `chassisFx`: static CSS honeycomb hexagon lattice + CRT vignette (`linear-gradient(30deg, rgba(230, 0, 18, 0.07) 12%, transparent 12.5%, transparent 87%, rgba(230, 0, 18, 0.07) 87.5%), linear-gradient(150deg, rgba(230, 0, 18, 0.07) 12%, transparent 12.5%, transparent 87%, rgba(230, 0, 18, 0.07) 87.5%), linear-gradient(60deg, rgba(255, 140, 0, 0.045) 25%, transparent 25.5%, transparent 75%, rgba(255, 140, 0, 0.045) 75%), linear-gradient(172deg, #130406 0%, #090304 65%, #050202 100%)`)
  - `chassisFxSize: "24px 42px, 24px 42px, 24px 42px, 100% 100%"`, `chassisFxRepeat: "repeat, repeat, repeat, no-repeat"`
  - `benchFx: "radial-gradient(rgba(255, 140, 0, 0.055) 1px, transparent 1px)"`, `benchFxSize: "16px 16px"`, `benchFxRepeat: "repeat"`
  - `logoFilter: "sepia(1) saturate(4.2) hue-rotate(-14deg) brightness(1.06) drop-shadow(1px 1px 0 #e60012)"`
  - `panel: "#120607"` (CRT dark maroon-umber card), `panel2: "#1c090b"` (Raised MAGI module plate), `well: "#070203"` (Recessed cathode tube)
  - `line: "rgba(255, 140, 0, 0.24)"`, `lineHi: "rgba(230, 0, 18, 0.85)"`
  - `text: "#ffe8d1"` (**16.79:1** on `panel`, **16.20:1** on `panel2`), `text2: "#ff9d3b"` (Tactical Amber **9.61:1** on `panel`, **9.27:1** on `panel2`), `muted: "#d28f76"` (**7.25:1** on `panel2`, **7.73:1** on `chassis`)
  - `inkDark: "#090304"` (**9.88:1** on `#ff9d3b`), `solidLight: "#ff9d3b"` (Amber-Black primary hardware button)
  - `coral: "#ff424e"` (**5.82:1** on `panel`, **5.62:1** on `panel2` — crisp CRT alert scarlet traces/highlights)
  - `ice: "#39ff6a"` (Phosphor System Green secondary vector, **15.26:1** on `scopeDish`)
  - `ok: "#39ff6a"` (**14.87:1** on `panel`, **15.39:1** on `well`)
  - `warn: "#ffcc00"` (**13.17:1** on `panel`, **5.08:1** on alert fill `#a80d18`)
  - `sliderTrack: "rgba(255, 140, 0, 0.24)"`, `sliderFill: "#e60012"` (valid 6-char hex)
  - `scopeBg: "#060203"`, `scopeDish: "#0a0304"`, `scopeInk: "#ffe8d1"`, `scopeGrid: "rgba(255, 140, 0, 0.12)"`, `scopeDash: "rgba(255, 46, 61, 0.52)"`, `scopeRing: "rgba(57, 255, 106, 0.34)"`
  - `cardShadow: "0 0 0 1px rgba(255, 140, 0, 0.18), 4px 4px 0 #1a0204"`
- Localized keys in `src/i18n/locales/{en,id,ja}.ts`:
  - Add `"studio.concept.evangelion-magi.arch"` and `"studio.concept.evangelion-magi.tagline"`, wired via `archKey` and `taglineKey`.
- **CSS Variables & Studio Control Hooks (`!important` over `applyDesignPrefsToRoot` inline styles):**
  - Auxiliary tokens in `:root[data-theme="evangelion-magi"]`: `--eva-amber: #ff9d3b`, `--eva-cream: #ffe8d1`, `--eva-void: #090304`, `--eva-panel: #120607`, `--eva-panel-deep: #2a0c0f`, `--eva-alert-fill: #a80d18` (**6.48:1** with `--eva-cream`), `--eva-phosphor: #39ff6a` (**5.73:1** on `--eva-alert-fill`), `--eva-hazard-yellow: #ffcc00`, `--eva-shadow-blk: 0 0 0 1px rgba(255, 140, 0, 0.18), 4px 4px 0 #1a0204`, `--eva-shadow-modal: 0 0 0 1px rgba(255, 157, 59, 0.45), 6px 6px 0 #240205`, `--eva-display: "Shippori Mincho", "Noto Sans JP Variable", Georgia, serif`, `--eva-cond: "Barlow Condensed", "Geist Variable", "Noto Sans JP Variable", sans-serif`.
  - `[data-radius="sharp"]` (recommended default): `--radius-frame: 0px !important; --radius-card: 0px !important; --radius-ctrl: 0px !important;`
  - `[data-radius="precision"]`: `--radius-frame: 3px !important; --radius-card: 2px !important; --radius-ctrl: 1px !important;`
  - `[data-radius="soft"]`: `--radius-frame: 6px !important; --radius-card: 4px !important; --radius-ctrl: 2px !important;`
  - `[data-surface="matte"]`: `--eva-shadow-blk: none; --eva-shadow-modal: none;`
  - `[data-surface="glass"]`: `--panel: rgba(18, 6, 7, 0.88) !important; --panel-2: rgba(28, 9, 11, 0.90) !important; --well: rgba(7, 2, 3, 0.86) !important;` plus explicit `backdrop-filter: none; -webkit-backdrop-filter: none;` selector covering `:is(.topbar-shell, .bench, .oled-stage, .strip, .pawon-backdrop)`.

### 3.2 Multilingual Typography Rules (`EN / ID / JA` & `TypographyVoiceMode`)
- **`EN` & `ID` under `data-typo="sans"` (Studio `"Auto"` / `"Sans"`):**
  - Display headings (`h1`, `h2`, `h3`, `.brand-title`, `.home-center-headline`, `.pawon-game-display`, `.pawon-title`, `.slot-id-label`, `.concept-name-row strong`) render in `--eva-display` (*Shippori Mincho 800* bold serif homage to *Matisse EB* with tight display tracking `-0.01em`).
  - Topbar tabs, `.card-title`, `.wing-title-btn`, `.btn`, `.seg-btn` use `--eva-cond` (`Barlow Condensed 700/800`, crisp tracked industrial CRT labels with `line-height: normal` so tall glyphs never clip).
  - Readouts & coordinates stay `--mono` (`JetBrains Mono Variable`, `tabular-nums`).
- **`JA` (`:root[data-theme="evangelion-magi"][data-lang="ja"]` — Two-Tier Display vs Control Split):**
  - Large display headings (`h1`, `h2`, `h3`, `.brand-title`, `.home-center-headline`, `.pawon-game-display`, `.pawon-title`, `.slot-id-label`, `.concept-name-row strong`) apply `"Shippori Mincho", "Noto Sans JP Variable", serif` cleanly upright (`font-style: normal; line-break: strict; font-synthesis-weight: none; text-shadow: none; letter-spacing: 0`).
  - Compact interactive controls (`.topbar-tab`, `.card-title`, `.wing-title-btn`, `.concept-state`, `.topbar-chip`, `.theme-quick-btn`, `.btn`, `.seg-btn`, `.pill`) use crisp upright `"Noto Sans JP Variable", sans-serif` (same strict `font-style: normal; line-break: strict; font-synthesis-weight: none; text-shadow: none; letter-spacing: 0`) so `11px` compact controls remain crisp instead of crowding at ExtraBold `800`.
  - `[data-lang="ja"][data-typo="mono"]` overrides both display & control typography cleanly to `var(--mono)` so **Studio -> Typography: Mono** remains honored in Japanese.

---

## 4. NERV MAGI Emergency Component Styling (`src/styles/evangelion.css`)

### 4.1 Topbar Shell, Hazard Rim & MAGI Command Tabs
- `.topbar-shell`: `#120607` CRT console plate grounded by a `2px solid #ff9d3b` amber bottom hairline + subtle `3px` diagonal 45° red/black caution strip (`::after` or layered `border-bottom`/`background-image` gradient at bottom edge, `backdrop-filter: none`).
- `.brand-title`: crisp `#ff9d3b` *Shippori Mincho* uppercase logotype (`NERV // DS CONNECT` feel via typography only — preserves localization strings).
- `.topbar-tab`: `#090304` recessed rectangular cell with subtle amber hairline `1px solid rgba(255, 140, 0, 0.25)` and cream `#ffe8d1` text; `:hover` illuminates `#2a0c0f` border `#ff9d3b`.
  - `.active`: **NERV Emergency Crimson Slab (`background: var(--eva-alert-fill); color: var(--eva-cream); border: 1px solid var(--eva-amber);`)** preceded by a sharp **`3px x 11px` phosphor amber/yellow pip (`background: var(--eva-hazard-yellow)`)**.
- `.topbar-theme-chip`: `#a80d18` crimson badge (`border-color: var(--eva-amber); color: var(--eva-cream);`), `.topbar-theme-chip .theme-dot` forced via `background: #ffcc00 !important; border: 1px solid #ffe8d1;` (**5.08:1** on `#a80d18`, beating `App.vue` inline dot style!).
- `.topbar-profile-chip` (`max-width: 164px`); `@media (max-width: 1200px)` compacts `.topbar-tab { padding: 4px 7px; font-size: 11px; }`, hides `.topbar-tab.active::before`, clamps `.topbar-profile-chip { max-width: 132px; }`, `.topbar-theme-chip { max-width: 108px; }`, and tightens `.topbar-shell { gap: 6px; padding: 0 8px; }` so all 7 JA tabs (`ホーム ... 設定`) stay cleanly on one row at `1020x700`.

### 4.2 Home Overview (`HomeOverviewPanel.vue` + `StickDotMatrixScope.vue`)
- **Upper 3-Column MAGI Telemetry Wings & DualSense Schematic:**
  - `.dot-scope-wing`: `#120607` CRT wing bounded by `1px solid rgba(255, 140, 0, 0.48)`, topped with static **3px 45° red/amber hazard stripe accent** along upper border + **amber L-bracket corner crosshair ticks** (`background-image` linear-gradient corner segments in `#ff9d3b` + dark fill), and `#a80d18` emergency crimson `.wing-title-btn` (`color: #ffe8d1`, hover flips to `#ff9d3b` amber with `#090304` ink).
  - `.home-center-stage`: `min-width: 0;`, deep `#070203` cathode enclosure, `.home-center-headline` flanked by `#ff424e` emergency rule (`border-left: 5px solid #ff424e; padding-left: 8px;`). `DualSenseHeroStage` stays sharply shaded on CRT dark with crisp amber lines and red active highlights.
- **Lower `P1–P4` MAGI Deliberation Slot Grid (`.slots-grid-4`, `.slot-card`):**
  - Strictly orthogonal `0deg` industrial cards bordered in amber/crimson wireframes with corner ticks.
  - **Active Card (`.slot-card.active`):** `#1c090b` raised crimson CRT cell with top `4px` 45° hazard stripe (`repeating-linear-gradient(-45deg, #a80d18 0 6px, #120607 6px 12px)`), `4px` solid `#ff424e` left bar, **`.slot-id-label` in Tactical Amber (`#ff9d3b` fill, `#090304` ink, 9.88:1)**, and **`.slot-state-txt.on` in Phosphor System Green (`#39ff6a` text on `#070203` badge + CSS diamond/hex pip, or `#a80d18` emergency tag with `#39ff6a` dot!)**.
  - `.slot-game-row:hover` & `.slot-game-row.current`: invert into **`#a80d18` Emergency Red Alert Plate with `#ffe8d1` cream text (`6.48:1`), `#ff9d3b` border**, and **blazing `#39ff6a` phosphor active `.status-dot.ok` (`5.73:1` against `#a80d18`)**!

### 4.3 NERV `MAGI CONFIG` Emergency Modal (`ProfileSettingsModal.vue`)
- `.pawon-backdrop`: dark CRT emergency scrim (`rgba(10, 2, 3, 0.78)`) overlaid with faint crimson hex/scan lattice — **explicit `backdrop-filter: none`** on `.pawon-backdrop`, `.pawon-float-pill`, `.monogram-chip` (pills use solid opaque `#a80d18` emergency crimson with `#ffe8d1` cream ink & `#ff9d3b` 1px border — >=6.48:1 over any game cover art!).
- `.pawon-modal`: `#120607` CRT box bounded by `2px solid #ff9d3b` + `4px` top diagonal red/black warning strip + `--eva-shadow-modal`.
- Left `.pawon-left` (`#070203`) & `.pawon-stat-cell` (`#120607`, anchored by `3px solid #ff9d3b` amber left rule).
- Right **MAGI Override Checklist Rows (`.pawon-check-row`):** inactive = `#070203` recessed row with `#ffe8d1` text; `:hover` & `.checked` = **`#a80d18` Emergency Red Alert fill with `#ffe8d1` cream text (`font-weight: 600`, `6.48:1`) + `#ff9d3b` border**, with `#39ff6a` phosphor green `■` pip appended cleanly inside `.pawon-check-meta::after`.
- `.pawon-footer` primary CTA (`.btn-primary` / `.btn-accent`): Tactical Amber (`#ff9d3b`, `#090304` ink, **9.88:1**); hover flips cleanly to `#a80d18` Emergency Red (`#ffe8d1` ink, **6.48:1**).

### 4.4 Hardware Workbench, CRT Scopes, Non-Clobbering Dividers & Sliders
- **Geometry-Protected Diagrams (`transform: none`):** Pin `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, and `.ds5-canvas-el` strictly to `transform: none`.
- **Outer Cards vs Architectural Dividers:** Outer cards (`:is(.ctrl-card, .angle-box, .settings-card, .vis-stage, .curve-stage, .oled-stage)`) carry subtle CRT amber hairlines (`rgba(255, 140, 0, 0.36)`) + `--eva-shadow-blk`. Inner dividers use `.strip-block:not(:last-child)` (`border-bottom-color` only), `:is(.tel-cell, .sig-card)` (`border-right-color` only), and `:is(.telemetry-strip .tel-cell:first-child, .signal-summary .sig-card:first-child)` (`padding-left: 8px`, leaving `.diag-grid-2` cell alignment intact).
- **`vis-stage` Wrap Safety (`1020x700` ID/JA):** `.vis-top { flex-wrap: wrap; min-width: 0; }`, `.vis-actions { min-width: 0; max-width: 100%; flex-shrink: 1; flex-wrap: wrap; }`, `.err-badge { white-space: normal; font-size: 10px; }`, `.vis-footer { flex-wrap: wrap; gap: 4px; font-size: 10px; }`.
- **Range Sliders & `DualRangeSlider` Alignment (`4px` Track):**
  - Generic tracks exclude `:not(.thumb-input)`; single sliders render crisp `8px x 16px` rectangular CRT amber thumbs (`background: #ff9d3b; border: 1.5px solid #090304;`) turning crimson on hover/focus.
  - `.thumb-input::-webkit-slider-runnable-track { background: transparent; border: none; height: 4px; }` preserves dead-center vertical alignment of `DualRangeSlider.vue`'s `14px` circular thumbs!
  - `:is(.slider-track, .slider-track:hover, .slider-track:focus-within) .track-fill { background: var(--coral); }`.
- **Concept Rows, Language Cards & `.just-applied` WCAG AA Contrasts:**
  - `:is(.concept-row.active, .concept-row.just-applied) :is(.concept-arch, .concept-desc)` -> `color: var(--eva-cream);` (**16.20:1** on `#1c090b` / **15.30:1** on `#2a0c0f`).
  - `.concept-row.just-applied` -> `background: var(--eva-panel-deep) !important; color: var(--eva-cream) !important; border-color: var(--eva-amber) !important;`
  - `.lang-card.active :is(.lang-badge, .lang-sample)` -> `color: var(--eva-amber);` (**9.27:1** on `#1c090b`).
  - `:is(.btn, .theme-quick-btn, .topbar-chip, .curve-card, .lang-card).just-applied` -> `background: var(--eva-amber) !important; color: var(--eva-void) !important; border-color: var(--coral) !important;` + `.lang-card.just-applied :is(.lang-badge, .lang-sample) { color: var(--eva-void) !important; }` (**9.88:1**).
  - `:is(.btn-primary.just-applied, .btn-accent.just-applied, .concept-row.active.just-applied .concept-state)` -> `background: var(--eva-alert-fill) !important; color: var(--eva-cream) !important; border-color: var(--eva-amber) !important;` (**6.48:1**).
  - `:hover:not(:disabled)` prevents dead button washout.
- **Reduced Motion:** Neutralize transitions cleanly under `[data-motion="reduced"]` & `@media (prefers-reduced-motion: reduce)`.

---

## 5. Verification Plan

1. **Automated Unit & Token Tests (`node --test tests/*.test.ts`):**
   - Assert `"evangelion-magi"` registered at `THEME_CONCEPTS[8]` (`name: "NERV MAGI"`, `colorScheme: "dark"`, `sliderFill: "#e60012"`, `coral: "#ff424e"`, `ice: "#39ff6a"`) while `DEFAULT_DESIGN_PREFS.themeId === "obsidian-studio"` & `THEME_CONCEPTS[0].id === "obsidian-studio"` stay intact, and EN/ID/JA localized keys exist.
   - Assert `src/main.ts` imports `@fontsource/shippori-mincho/800.css` before `./styles.css` and `./styles/evangelion.css` after `./styles/nier.css`.
   - Assert strict `:root[data-theme="evangelion-magi"]` scoping on all comma-separated rule headers, bounded `[^}]*` property assertions (`important` radius/glass props, `backdrop-filter: none` on `.topbar-shell/.bench/.oled-stage/.strip/.pawon-backdrop`, `DualRangeSlider` `4px` runnable track, non-clobbering `.strip-block:not(:last-child)` & `border-right-color`, yellow/amber `.theme-dot`, `.concept-row`/`.lang-card` WCAG contrast, `[data-lang="ja"]` + `[data-lang="ja"][data-typo="mono"]`, `<=1200px` topbar rules, and `transform: none` on all 15 SVG/Canvases).
2. **Type-Check & Production Build:** Run `vue-tsc --noEmit` & `npm.cmd run build`; verify `shippori-mincho-*-800-normal-*.woff2` bundled cleanly in `dist/assets/`.
3. **Live Browser Verification (`1280x760` & `1020x700` across `EN / ID / JA`):**
   - Boot `Obsidian Studio` -> select `NERV MAGI` -> inspect `Home` (hex void, L-brackets, hazard stripes, P1–P4 MAGI slots), `ProfileSettingsModal` (unblurred scrim, crimson alert checklist rows, `#a80d18` overlay pills), `Sticks -> Curve` (`2` dark CRT `#0a0304` scopes with green/red traces, dead-center `DualRangeSlider` circular thumbs), `Settings -> Appearance` (`Frost` / `Glass` zero blur, `.concept-row.active`), `Settings -> General` (`.lang-card` click flash), `1020x700` ID & JA wrap checks, and roundtrip `NERV MAGI -> NieR YoRHa -> Persona 5 -> Persona 3 -> Obsidian Studio` with zero bleed.
4. **Pro Review & Desktop `.exe` Build:** Fresh `research` (`Model: "pro"`) review, TDD fix pass if needed, full suite run, and `npm.cmd run tauri build` emitting updated `DS Connect_0.1.0_x64-setup.exe`.
