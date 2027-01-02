# DS Connect — Zenless Zone Zero Phaethon HDD CRT Theme Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper` (frontend layer in `d:\Web Project\Gamesir to DS5\ds5-connect`)  
**Scope:** Frontend-only theme, typography, and CSS architecture upgrade (`src/`, `package.json`, `tests/`). Backend Rust DSP, ViGEm/USB loops, IPC commands, `profiles.json` schemas (`src-tauri/src/*.rs`), and the 9 existing themes (`obsidian-studio` through `evangelion-magi`) remain completely unchanged.

---

## 1. Intent, Visual Direction & User Decisions

Add a high-craft **Zenless Zone Zero — Phaethon HDD CRT OS** selectable theme (`id: "zzz-hdd"`, display name **"ZZZ Phaethon"**) alongside `Obsidian Studio`, `Persona 5`, `Persona 3`, `NieR YoRHa`, and `NERV MAGI` inside `Settings -> Appearance`. Grounded in *Random Play*'s Cassette-Futurism VHS rental desk and the *Phaethon* Hollow Deep Dive (`HDD`) CRT array, the theme contrasts against the sharp `0deg` edges of earlier themes through molded matte charcoal plastic bezels (`#121215` / `#17171b`), subtle CRT horizontal scanlines, rounded tactile pill controls (`recommended.radius: "soft"`), **Acid Volt Lime (`#C8FF00`) × Safety Orange (`#FF7B1C`)** badges with dark charcoal ink (`#101013`), and CRT monitor calibration scopes.

### Locked User Decisions
1. **Phaethon Dark Plastic Deck + Molded Cassette Corners (`1. setuju`):** Deep charcoal CRT hardware deck (`#121215` void, `#17171b` matte bezel cards, `#212127` raised cassette controls) accented by **Acid Volt Lime (`#C8FF00`)** and **Safety Orange (`#FF7B1C`)** with `border-radius` molded hardware rounding (`recommended: { layout: "topbar", surface: "elevated", radius: "soft" }`), keeping dark `#101013` ink on bright lime/orange filled buttons & pills so WCAG AAA legibility never degrades into low-contrast white-on-orange.
2. **Dark CRT Monitor Scopes (`2. setuju`):** Calibration curve charts, Stick dot-matrix wings, and stick circularity scopes render inside dark cathode-tube TV screens (`#0b0c0f` / `#0e0f13`) mapped cleanly to existing CSS custom properties without `.vue` template edits: neutral crisp CRT grid (`rgba(255, 255, 255, 0.08)`), bright readable spline & axis text (`#F3F4F6` via `--scope-ink`), Acid Volt Lime curve halo & circularity target rim (`#C8FF00` via `--ice` & `--scope-ring`), and Safety Orange 1:1 dashed baseline / cardinal ticks / interactive vector marker (`#FF7B1C` via `--coral` & `--scope-dash`), strictly pinned to `transform: none`.
3. **Lightweight Urban-Tech Font & Safe Default:** Self-host `@fontsource/space-grotesk` (`500.css`, `700.css`) paired with `JetBrains Mono Variable` (`tabular-nums`) and `@fontsource-variable/noto-sans-jp` (`JA` crisp upright UI). `DEFAULT_DESIGN_PREFS.themeId` stays `"obsidian-studio"` (`THEME_CONCEPTS[0]`); `"zzz-hdd"` appends at `THEME_CONCEPTS[9]`.

### Non-Goals & Anti-Goals
- Do NOT touch Rust DSP code, ViGEm/HidHide polling, profile JSON persistence, or `src-tauri/src/*.rs` (keep uncommitted pre-existing `M src-tauri/src/profiles.rs` untouched).
- Do NOT modify `.vue` component files, `src/styles.css`, or any sibling theme stylesheet (`persona5.css`, `persona3.css`, `nier.css`, `evangelion.css`).
- Do NOT use `backdrop-filter: blur(...)`, VHS chroma glitch keyframes, tilted/skewed frames, or white text over Safety Orange / Acid Lime fills.

---

## 2. Approaches Considered

### Approach A: Isolated Stylesheet `src/styles/zzz.css` + Self-Hosted Fontsource (Selected)
- Add `"zzz-hdd"` to `ThemeId` and append it as `THEME_CONCEPTS[9]` in `src/themes.ts`.
- Install `@fontsource/space-grotesk` (`500.css`, `700.css`) in `package.json` and import before `./styles.css` in `src/main.ts`.
- Author all Phaethon HDD rules strictly under `:root[data-theme="zzz-hdd"]` in `src/styles/zzz.css` imported right after `src/styles/evangelion.css` in `src/main.ts`.
- **Why this wins:** Identical isolated boundary architecture to P5, P3, NieR, and Evangelion, guarantees zero style bleed across all 9 existing themes, keeps `.vue` templates untouched, and adds lightweight geometry typography.

---

## 3. Token, Typography & WCAG Contrast Architecture

### 3.1 `src/themes.ts` Registration
- Extend `ThemeId` union with `"zzz-hdd"`.
- Append `{ id: "zzz-hdd", name: "ZZZ Phaethon", ... }` as `THEME_CONCEPTS[9]`.
- **Recommended layout & WCAG-verified Cassette-Futurism tokens (`colorScheme: "dark"`):**
  - `typoVoice: "sans"`, `recommended: { layout: "topbar", surface: "elevated", radius: "soft" }`
  - `chassis: "#121215"` (Matte CRT Plastic Housing)
  - `chassisFx`: static faint CRT scanline & volt-dot matrix (`repeating-linear-gradient(0deg, rgba(255, 255, 255, 0.022) 0 1px, transparent 1px 3px), radial-gradient(rgba(200, 255, 0, 0.04) 1px, transparent 1px), radial-gradient(circle at 50% 0%, rgba(255, 123, 28, 0.08) 0%, transparent 58%), linear-gradient(180deg, #17171c 0%, #101014 100%)`)
  - `chassisFxSize: "100% 3px, 18px 18px, 100% 100%, 100% 100%"`, `chassisFxRepeat: "repeat-y, repeat, no-repeat, no-repeat"`
  - `benchFx: "radial-gradient(rgba(255, 255, 255, 0.038) 1px, transparent 1px)"`, `benchFxSize: "14px 14px"`, `benchFxRepeat: "repeat"`
  - `logoFilter: "brightness(1.08) contrast(1.12) drop-shadow(1px 1px 0 #c8ff00)"`
  - `panel: "#17171b"` (Matte HDD Monitor Frame), `panel2: "#212127"` (Raised Cassette Module Plate), `well: "#0c0d10"` (Deep Recessed CRT Tube)
  - `line: "rgba(255, 255, 255, 0.14)"`, `lineHi: "rgba(200, 255, 0, 0.72)"`
  - `text: "#f3f4f6"` (**16.24:1** on `panel`, **14.55:1** on `panel2`), `text2: "#d4d6dc"` (**12.30:1** on `panel`), `muted: "#a6aab7"` (**6.90:1** on `panel2`, **8.38:1** on `well`)
  - `inkDark: "#101013"` (**16.06:1** on `#c8ff00`, **7.33:1** on `#ff7b1c`), `solidLight: "#c8ff00"` (Acid Volt Lime primary button)
  - `coral: "#ff7b1c"` (**6.90:1** on `panel`, **7.55:1** on `scopeDish`, **7.33:1** with `#101013` ink)
  - `ice: "#c8ff00"` (**15.12:1** on `panel`, **16.55:1** on `scopeDish`)
  - `ok: "#c8ff00"`, `warn: "#ffb800"` (**10.31:1** on `panel`)
  - `sliderTrack: "rgba(255, 255, 255, 0.14)"`, `sliderFill: "#c8ff00"` (valid 6-char hex)
  - `scopeBg: "#0b0c0f"`, `scopeDish: "#0e0f13"`, `scopeInk: "#f3f4f6"`, `scopeGrid: "rgba(255, 255, 255, 0.08)"`, `scopeDash: "rgba(255, 123, 28, 0.56)"`, `scopeRing: "rgba(200, 255, 0, 0.42)"`
  - `cardShadow: "0 1px 0 rgba(255, 255, 255, 0.06), 3px 3px 0 #09090b"`
- Localized keys in `src/i18n/locales/{en,id,ja}.ts`:
  - Add `"studio.concept.zzz-hdd.arch"` and `"studio.concept.zzz-hdd.tagline"`, wired via `archKey` and `taglineKey`.
- **CSS Variables & Studio Control Hooks (`!important` over `applyDesignPrefsToRoot` inline styles):**
  - Auxiliary tokens in `:root[data-theme="zzz-hdd"]`: `--zzz-lime: #c8ff00`, `--zzz-orange: #ff7b1c` (intentionally brand-locked to `#ff7b1c` — NOT aliased to `var(--coral)` so `#101013` dark-ink fills stay >=7.33:1 AAA while `customAccent` adjusts `--coral` CRT vectors, focus rings, DualSense hovers, and `StickDotMatrixScope` active signals), `--zzz-ink: #101013`, `--zzz-white: #f3f4f6`, `--zzz-muted-ink: #d4d6dc`, `--zzz-panel: #17171b`, `--zzz-flash-row: #2b2c34`, `--zzz-shadow-blk: 0 1px 0 rgba(255, 255, 255, 0.06), 3px 3px 0 #09090b`, `--zzz-shadow-modal: 0 0 0 1px rgba(200, 255, 0, 0.35), 6px 6px 0 #09090b`, `--zzz-display: "Space Grotesk", "Geist Variable", "Noto Sans JP Variable", sans-serif`.
  - `[data-radius="sharp"]`: `--radius-frame: 0px !important; --radius-card: 0px !important; --radius-ctrl: 0px !important;`
  - `[data-radius="precision"]`: `--radius-frame: 6px !important; --radius-card: 5px !important; --radius-ctrl: 4px !important;`
  - `[data-radius="soft"]` (recommended default): `--radius-frame: 12px !important; --radius-card: 10px !important; --radius-ctrl: 7px !important;`
  - `[data-surface="matte"]`: `--zzz-shadow-blk: none; --zzz-shadow-modal: none;`
  - `[data-surface="glass"]`: `--panel: rgba(23, 23, 27, 0.88) !important; --panel-2: rgba(33, 33, 39, 0.90) !important; --well: rgba(12, 13, 16, 0.86) !important;` plus explicit `backdrop-filter: none; -webkit-backdrop-filter: none;` selector covering `:is(.topbar-shell, .bench, .oled-stage, .strip, .pawon-backdrop)`.

### 3.2 Multilingual Typography Rules (`EN / ID / JA` & `TypographyVoiceMode`)
- **`EN` & `ID` under `data-typo="sans"` (Studio `"Auto"` / `"Sans"`):**
  - Display headings (`h1`, `h2`, `h3`, `.brand-title`, `.home-center-headline`, `.pawon-title`, `.pawon-game-display`, `.slot-id-label`, `.concept-name-row strong`) and interactive street-tech chrome (`.topbar-tab`, `.card-title`, `.wing-title-btn`, `.concept-state`, `.btn`, `.seg-btn`, `.pill:not(.mono)`) use `--zzz-display` (`"Space Grotesk"`, weight `500`/`700`, `line-height: normal`). Notice `.pill:not(.mono)` preserves monospace `JetBrains Mono` on `EN`/`ID`/`JA` language pill badges.
- **`JA` (`:root[data-theme="zzz-hdd"][data-lang="ja"]`):**
  - Set `"Noto Sans JP Variable", sans-serif` across display & control typography with strict `font-style: normal; line-break: strict; font-synthesis-weight: none; text-shadow: none; letter-spacing: 0;` — and restore `var(--mono)` under `[data-lang="ja"][data-typo="mono"]`.
- **`Mono` Override (`[data-typo="mono"]`):**
  - Override `--zzz-display: var(--mono);` seamlessly.

---

## 4. Phaethon HDD Component Styling (`src/styles/zzz.css`)

### 4.1 Topbar Shell, Cassette Pill Nav & Indicator
- `.topbar-shell`: `#17171b` matte bezel bounded by `border-bottom: 2px solid #2b2b34` + subtle bottom lime hairline shadow (`inset 0 -1px 0 rgba(200, 255, 0, 0.14), 0 3px 0 #0a0a0d`), explicit `backdrop-filter: none`.
- `.brand-title`: crisp white-silver geometric `--zzz-display` `700` logotype.
- `.topbar-nav`: `align-items: center;` cleanly housing compact pill buttons.
- `.topbar-tab`: `height: 30px; padding: 0 10px; border-radius: 999px; background: #0c0d10; border: 1px solid rgba(255, 255, 255, 0.12); color: #f3f4f6;`.
  - `.active`: **Acid Volt Lime Pill (`background: var(--zzz-lime); color: var(--zzz-ink); font-weight: 700; border-color: var(--zzz-lime); box-shadow: 0 2px 0 rgba(16, 16, 19, 0.85);`)** (**16.06:1 AAA**); `.nav-icon` inherits dark `#101013`.
- `.topbar-theme-chip`: `#212127` cassette chip (`border-color: rgba(200, 255, 0, 0.55); color: var(--zzz-white);`); `.topbar-theme-chip .theme-dot` forced via `background: #ff7b1c !important; border: 1px solid #101013;`; during `.just-applied`, `.topbar-theme-chip.just-applied .theme-dot { background: var(--zzz-ink) !important; border-color: var(--zzz-lime); }`.
- `.topbar-profile-chip` clamped cleanly (`max-width: 164px`); `@media (max-width: 1200px)` compacts `.topbar-tab { height: 28px; padding: 0 7px; font-size: 11px; }`, clamps `.topbar-profile-chip { max-width: 132px; }`, `.topbar-theme-chip { max-width: 108px; }`, `.topbar-shell { gap: 6px; padding: 0 8px; }`.

### 4.2 Home Overview (`HomeOverviewPanel.vue` + `StickDotMatrixScope.vue`)
- **Upper 3-Column CRT Array (`Home`):**
  - `.dot-scope-wing`: `#17171b` molded bezel (`border: 1.5px solid rgba(255, 255, 255, 0.14); border-radius: var(--radius-card); box-shadow: inset 0 2px 0 rgba(255, 255, 255, 0.08), var(--zzz-shadow-blk);`) topped by `.wing-title-btn` pill (`background: #212127; border: 1px solid rgba(200, 255, 0, 0.45); border-radius: 999px; color: #f3f4f6;`), hover flips to **Safety Orange `#ff7b1c` with `#101013` ink** (`7.33:1`).
  - `.dot-matrix-btn`: CSS-only recessed CRT monitor housing (`background: var(--scope-dish); border: 2px solid #2b2b34; box-shadow: inset 0 0 0 1px rgba(200, 255, 0, 0.22); padding: 8px;`) so both `StickDotMatrixScope` wings sit inside `#0e0f13` CRT screens cleanly without editing `.vue` templates.
  - `.home-center-stage`: `min-width: 0; background: var(--well); border: 2px solid #2b2b34; border-radius: var(--radius-frame); padding: 12px 14px;`; `.home-center-headline` flanked by `5px solid var(--zzz-lime); padding-left: 8px;`.
- **Lower `P1–P4` Random Play VHS Cassette Bay (`.slots-grid-4`, `.slot-card`):**
  - `.slot-card`: molded cassette plate (`background: var(--panel); border: 1.5px solid rgba(255, 255, 255, 0.14); border-radius: var(--radius-card);`).
  - Inactive `P2–P4` `.slot-id-label`: dark recessed pill (`background: var(--well); color: var(--muted); border: 1px solid rgba(255, 255, 255, 0.14); border-radius: 999px; padding: 1px 8px; font-weight: 700;`).
  - **Active Card (`.slot-card.active`):** `border: 1.5px solid var(--zzz-lime);` topped with **5px Safety Orange × Volt Lime split cassette spine (`background-image: linear-gradient(90deg, #ff7b1c 0 38%, #c8ff00 38% 100%); background-size: 100% 5px; background-position: top left; background-repeat: no-repeat;`)** + active **`.slot-id-label` (`background: var(--zzz-lime); color: var(--zzz-ink);`)** + **`.slot-state-txt.on` (`background: var(--zzz-orange); color: var(--zzz-ink); border-radius: 999px; padding: 2px 8px; font-weight: 700;`)** with dark `●` REC dot (`::before`).
  - `.slot-game-row:hover` & `.slot-game-row.current`: invert cleanly into **`var(--zzz-lime)` background with `var(--zzz-ink)` text (`16.06:1`)**, and `.slot-game-row.current .status-dot.ok` renders `background: var(--zzz-orange); border: 1.5px solid var(--zzz-ink);`.

### 4.3 Phaethon HDD `SYSTEM` Modal (`ProfileSettingsModal.vue`)
- `.pawon-backdrop`: `#0c0d10` smoke scrim (`rgba(12, 12, 15, 0.78)`) + horizontal scanline gradient (**explicit `backdrop-filter: none`**).
- `.pawon-modal`: `#17171b` molded plastic dialog topped with `5px` orange/lime cassette spine, `2px solid rgba(255, 255, 255, 0.18)` border, `border-radius: var(--radius-frame)`.
- `:is(.pawon-float-pill, .monogram-chip)`: **explicit `backdrop-filter: none`**, solid `#101013` badge with `#f3f4f6` ink & `1px solid var(--zzz-lime)` border.
- `.pawon-stat-cell`: `#0c0d10` cell anchored by `3px solid var(--zzz-orange)` left stripe.
- `.pawon-check-row`: inactive `#0c0d10` cassette row (`color: var(--zzz-white)`); `:hover` & `.checked` = `#212127` border `1.5px solid var(--zzz-lime)` (`color: var(--zzz-white)`) + **Acid Volt Lime `■` square indicator (`::after` inside `.pawon-check-meta`)**.
- `.pawon-footer` primary CTA (`.btn-primary` / `.btn-accent`): Volt Lime `#c8ff00` with dark ink `#101013` (**16.06:1**); hover flips cleanly to Safety Orange `#ff7b1c` with `#101013` ink (**7.33:1**).

### 4.4 Hardware Workbench, CRT Scopes, Non-Clobbering Dividers & Sliders
- **Geometry-Protected Diagrams (`transform: none`):** Pin all 15 SVG/Canvas selectors (`.curve-svg` through `.ds5-canvas-el`) strictly to `transform: none`.
- **Dividers & Wrap Safety:** `.strip-block:not(:last-child)` uses ONLY `border-bottom-color`; `:is(.tel-cell, .sig-card)` uses ONLY `border-right-color` (no `border-right`); `:is(.telemetry-strip .tel-cell:first-child, .signal-summary .sig-card:first-child)` keeps `padding-left: 8px`; `.vis-top`, `.vis-actions`, `.err-badge { white-space: normal; font-size: 10px; }`, `.vis-footer` wrap safely for `1020x700` ID/JA.
- **Range Sliders & `DualRangeSlider` (`4px` Track):** Generic tracks exclude `:not(.thumb-input)`; single sliders use rounded capsule Volt Lime thumbs turning Safety Orange on hover/focus; `.thumb-input::-webkit-slider-runnable-track { height: 4px; background: transparent; border: none; }`; `:is(.slider-track, .slider-track:hover, .slider-track:focus-within) .track-fill { background: var(--zzz-lime); }`.
- **Buttons, Molded Cards, Concept Rows, Language Cards & `.just-applied` Contrasts:**
  - `:is(.ctrl-card, .angle-box, .settings-card, .oled-stage, .vis-stage, .curve-stage)` adopt `border: 1.5px solid rgba(255, 255, 255, 0.14); border-radius: var(--radius-card); box-shadow: var(--zzz-shadow-blk); backdrop-filter: none; -webkit-backdrop-filter: none;`.
  - Never allow white text on orange/lime fills: `:is(.btn-primary, .btn-accent)` use `#c8ff00` + `#101013`, hover `#ff7b1c` + `#101013`. `.btn-primary:disabled` reverts cleanly (`background: var(--panel-2); border-color: var(--line); color: var(--muted); box-shadow: none;`), `:is(.preset-chips .btn-primary, .btn.btn-selected)` uses raised cassette plate (`background: var(--panel-2); border-color: var(--zzz-lime); color: var(--zzz-white); box-shadow: inset 0 -2px 0 var(--zzz-lime);`), and `.switch-pill[aria-checked="true"] .switch-thumb` sets `background: var(--zzz-ink);`.
  - `:is(.concept-row.active, .concept-row.just-applied) :is(.concept-arch, .concept-desc)` -> `color: var(--zzz-white);` (**14.55:1**).
  - `.concept-row.active .concept-state` -> `background: var(--zzz-lime); color: var(--zzz-ink); border-color: var(--zzz-lime); font-weight: 700;`.
  - `.concept-row.just-applied` -> `background: var(--zzz-flash-row) !important; color: var(--zzz-white) !important; border-color: var(--zzz-lime) !important;`.
  - `.lang-card.active :is(.lang-badge, .lang-sample)` -> `color: var(--zzz-lime);`.
  - `:is(.btn, .theme-quick-btn, .topbar-chip, .curve-card, .lang-card).just-applied` -> `background: var(--zzz-orange) !important; color: var(--zzz-ink) !important; border-color: var(--zzz-lime) !important;` + `.lang-card.just-applied :is(.lang-badge, .lang-sample) { color: var(--zzz-ink) !important; }` (**7.33:1**).
  - `:is(.btn-primary.just-applied, .btn-accent.just-applied, .concept-row.active.just-applied .concept-state)` -> `background: var(--zzz-orange) !important; color: var(--zzz-ink) !important; border-color: var(--zzz-lime) !important;` (**7.33:1**).
- **Reduced Motion:** Neutralize transitions cleanly under `[data-motion="reduced"]` & `@media (prefers-reduced-motion: reduce)`.

---

## 5. Verification Plan

1. **Automated Unit & Token Tests (`node --test tests/*.test.ts`):**
   - Assert `"zzz-hdd"` registered at `THEME_CONCEPTS[9]` (`name: "ZZZ Phaethon"`, `colorScheme: "dark"`, `recommended.radius: "soft"`, `sliderFill: "#c8ff00"`, `coral: "#ff7b1c"`, `ice: "#c8ff00"`) while `DEFAULT_DESIGN_PREFS.themeId === "obsidian-studio"` & `THEME_CONCEPTS[0].id === "obsidian-studio"` stay intact, and EN/ID/JA localized keys exist.
   - Assert `src/main.ts` imports `@fontsource/space-grotesk/500.css` & `700.css` before `./styles.css` and `./styles/zzz.css` after `./styles/evangelion.css`.
   - Assert strict `:root[data-theme="zzz-hdd"]` scoping on all comma-separated rule headers, bounded `[^}]*` property checks (`[data-radius]` `!important`, `Frost` blur clear across all 5 containers, centered `4px` `DualRangeSlider` with `background: transparent`, non-clobbering dividers, `#ff7b1c !important` theme dot + orange flash dot contrast, `.concept-row`/`.lang-card`/`.btn-accent` AAA contrast with `#101013` ink on orange/lime, `.pill:not(.mono)`, `[data-lang="ja"]` + `[data-typo="mono"]`, `<=1200px` topbar rules, and `transform: none` on all 15 SVG/Canvases).
2. **Type-Check & Production Build:** Run `vue-tsc --noEmit` & `npm.cmd run build`; verify `space-grotesk-*.woff2` bundled cleanly in `dist/assets/`.
3. **Live Browser Verification (`1280x760` & `1020x700` across `EN / ID / JA`):**
   - Boot `Obsidian Studio` -> select `ZZZ Phaethon` -> inspect `Home` (CRT plastic deck, molded cassette `P1–P4` slots, orange/lime top tape spines, `DualSenseHeroStage`), `ProfileSettingsModal` (no blur, molded pills, lime-bordered checklist), `Sticks -> Curve` (`DualRangeSlider` alignment, CRT scopes), `Frost` check, `.lang-card` flash check, `1020x700` ID & JA wrap checks, JA Mono mode, and roundtrip across all 5 iconic themes back to `Obsidian Studio`.
4. **Pro Review & Final Desktop `.exe` Build:** Fresh `research` (`Model: "pro"`) review, TDD fix pass if needed, full test suite verification, and `npm.cmd run tauri build` emitting final `DS Connect_0.1.0_x64-setup.exe`.
