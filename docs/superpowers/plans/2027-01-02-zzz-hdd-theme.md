# Zenless Zone Zero Phaethon HDD CRT Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add an authentic Cassette-Futurism *Zenless Zone Zero — Phaethon HDD CRT* selectable theme (`id: "zzz-hdd"`, `THEME_CONCEPTS[9]`, display `"ZZZ Phaethon"`) featuring molded matte charcoal bezels, subtle static horizontal CRT scanlines, orange/lime cassette spines, recessed wing CRT bezels, high-contrast `#101013` ink on Acid Volt Lime (`#C8FF00`) / Safety Orange (`#FF7B1C`), and self-hosted `@fontsource/space-grotesk`, while leaving `Obsidian Studio` default and all 9 sibling themes & Rust code untouched.

**Architecture:** Register `"zzz-hdd"` as `THEME_CONCEPTS[9]` in `src/themes.ts`, install `@fontsource/space-grotesk` (`500.css`, `700.css`) imported before `./styles.css` in `src/main.ts`, add EN/ID/JA localization strings, and isolate every Phaethon HDD rule strictly under `:root[data-theme="zzz-hdd"]` in `src/styles/zzz.css` imported after `src/styles/evangelion.css`.

**Tech Stack:** Vue 3, TypeScript, Vite, Node built-in test runner (`node --test`), `@fontsource/space-grotesk`, Playwright browser verification, Tauri CLI.

**Spec:** [2027-01-02-zzz-hdd-theme-design.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-02-zzz-hdd-theme-design.md)

## Global Constraints

- `DEFAULT_DESIGN_PREFS.themeId` MUST remain `"obsidian-studio"` and `THEME_CONCEPTS[0].id` MUST remain `"obsidian-studio"`.
- Zero edits to `src-tauri/src/*.rs` (keep pre-existing uncommitted `M src-tauri/src/profiles.rs` untouched).
- Zero edits to `.vue` components, `src/styles.css`, `src/styles/persona5.css`, `src/styles/persona3.css`, `src/styles/nier.css`, or `src/styles/evangelion.css`.
- Zero style leakage into any of the 9 sibling themes (`obsidian-studio` through `evangelion-magi`).
- Offline Tauri CSP `default-src 'self'`: fonts bundle into `dist/assets/*.woff2` via `@fontsource/space-grotesk/{500,700}.css`.
- AAA dark-ink legibility on lime/orange: `#101013` ink over `#c8ff00` (**16.06:1**) and `#ff7b1c` (**7.33:1**); body text `#f3f4f6` on `#17171b` (**16.24:1**) / `#212127` (**14.55:1**), `muted` `#a6aab7` on `#212127` (**6.90:1**) / `#0c0d10` (**8.38:1**). `--zzz-orange` remains `#ff7b1c` on filled controls so custom accent swatches never violate contrast.
- GPU restraint: explicit `backdrop-filter: none` across `[data-surface="glass"] :is(.topbar-shell, .bench, .oled-stage, .strip, .pawon-backdrop)`, `.pawon-float-pill`, and `.monogram-chip`; zero `@keyframes` / chroma glitch animations.
- Multilingual typography: `.pill:not(.mono)` preserves monospace language badges; `[data-lang="ja"]` uses upright `"Noto Sans JP Variable", sans-serif` (`font-style: normal; line-break: strict; font-synthesis-weight: none; text-shadow: none; letter-spacing: 0;`) and `[data-lang="ja"][data-typo="mono"]` restores `var(--mono)`.
- PowerShell execution inside `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"` with `;` and `$LASTEXITCODE`, using `npm.cmd` and `.\node_modules\.bin\vue-tsc.cmd`.

## Review Focus

1. **Molded Radius Override & Compact Topbar Clearance:** Ensure `[data-radius="soft"]` (`12px / 10px / 7px !important`), `[data-radius="precision"]`, `[data-radius="sharp"]`, and `[data-surface="glass"]` override inline JS vars, and compact `<=1200px` topbar rules clamp `.topbar-profile-chip` (`132px`) & `.topbar-theme-chip` (`108px`) without tab collisions in JA `1020x700`. (Pinned in Task 2 CSS assertions + Task 3 JA browser check.)
2. **White-on-Orange Prevention & Preset/Disabled Distinction:** Ensure filled `#c8ff00` / `#ff7b1c` controls (`.btn-primary`, `.btn-accent`, `.switch-pill[aria-checked="true"] .switch-thumb`, `.just-applied`, `.topbar-tab.active`, `.slot-state-txt.on`) pair dark `#101013` ink, while `:is(.preset-chips .btn-primary, .btn.btn-selected)` use cassette `#212127` + Lime bottom bar and `.btn-primary:disabled` stays muted. (Pinned in Task 2 tests + Task 3 Settings/Sticks checks.)
3. **Wing CRT Housing (`StickDotMatrixScope`) & `Frost` Blur Clear:** Ensure `.dot-matrix-btn` sits inside `#0e0f13` CRT screens purely via CSS (`var(--scope-dish)`) without touching `.vue` files, and `[data-surface="glass"]` removes `backdrop-filter` across `.topbar-shell`, `.bench`, `.oled-stage`, `.strip`, `.pawon-backdrop`. (Pinned in Task 2 tests + Task 3 Home/Frost browser checks.)
4. **`DualRangeSlider` `4px` Track Centering & Divider Resets:** Keep `height: 4px; background: transparent; border: none;` on `.thumb-input::-webkit-slider-runnable-track`, `.strip-block:not(:last-child)` `border-bottom-color`, `:is(.tel-cell, .sig-card)` `border-right-color`, and scoped `:first-child` padding. (Pinned in Task 2 tests + Task 3 Sticks check.)
5. **Contrast on `.concept-row`/`.lang-card`, `.topbar-theme-chip .theme-dot`, and JA Mono Override:** Keep `#101013` dark dot contrast on `.topbar-theme-chip.just-applied .theme-dot`, readable AA/AAA ink on `.concept-row.active`/`.just-applied` and `.lang-card.active`/`.just-applied`, `.pill:not(.mono)` preservation, and upright JA typography supporting `Typography: Mono`. (Pinned in Task 2 tests + Task 3 ID/JA browser checks.)

---

### Task 1: Self-Hosted Space Grotesk Font, ZZZ Phaethon Tokens & Translations

**Files:**
- Modify: `package.json`, `package-lock.json`
- Modify: `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`
- Modify: `src/themes.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Produces in `src/i18n/locales/{en,id,ja}.ts`: `MessageKey` keys `"studio.concept.zzz-hdd.arch"` and `"studio.concept.zzz-hdd.tagline"`.
- Produces in `src/themes.ts`: `ThemeId` member `"zzz-hdd"`, `THEME_CONCEPTS[9]` (`id: "zzz-hdd"`, `name: "ZZZ Phaethon"`, `colorScheme: "dark"`, `typoVoice: "sans"`, `recommended: { layout: "topbar", surface: "elevated", radius: "soft" }`, `chassis: "#121215"`, `panel: "#17171b"`, `panel2: "#212127"`, `well: "#0c0d10"`, `text: "#f3f4f6"`, `text2: "#d4d6dc"`, `muted: "#a6aab7"`, `inkDark: "#101013"`, `solidLight: "#c8ff00"`, `coral: "#ff7b1c"`, `ice: "#c8ff00"`, `ok: "#c8ff00"`, `warn: "#ffb800"`, `sliderFill: "#c8ff00"`, `scopeBg: "#0b0c0f"`, `scopeDish: "#0e0f13"`, `scopeInk: "#f3f4f6"`).

- [ ] **Step 1: Install `@fontsource/space-grotesk`**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npm.cmd install --save @fontsource/space-grotesk; if ($LASTEXITCODE -eq 0) { Test-Path node_modules\@fontsource\space-grotesk\500.css; Test-Path node_modules\@fontsource\space-grotesk\700.css }
```
Expected: exit 0; `500.css` and `700.css` both return `True`.

- [ ] **Step 2: Write failing unit test in `tests/design-tokens.test.ts` for `"zzz-hdd"` registration & translations**

Append to `tests/design-tokens.test.ts`:
```ts
test("zzz-hdd theme concept is registered as 10th cassette-futurism CRT entry without displacing Obsidian Studio", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "obsidian-studio");
  assert.equal(THEME_CONCEPTS[0]?.id, "obsidian-studio");

  const zzz = THEME_CONCEPTS.find((c) => c.id === "zzz-hdd");
  assert.ok(zzz, "Expected zzz-hdd entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[9]?.id, "zzz-hdd");
  assert.equal(zzz.name, "ZZZ Phaethon");
  assert.equal(zzz.colorScheme, "dark");
  assert.equal(zzz.typoVoice, "sans");
  assert.deepEqual(zzz.recommended, { layout: "topbar", surface: "elevated", radius: "soft" });
  assert.equal(zzz.tokens.chassis, "#121215");
  assert.equal(zzz.tokens.panel, "#17171b");
  assert.equal(zzz.tokens.panel2, "#212127");
  assert.equal(zzz.tokens.well, "#0c0d10");
  assert.equal(zzz.tokens.coral, "#ff7b1c");
  assert.equal(zzz.tokens.ice, "#c8ff00");
  assert.equal(zzz.tokens.ok, "#c8ff00");
  assert.equal(zzz.tokens.warn, "#ffb800");
  assert.equal(zzz.tokens.sliderFill, "#c8ff00");
  assert.equal(zzz.tokens.scopeInk, "#f3f4f6");

  for (const dict of [en, id, ja]) {
    assert.ok(dict["studio.concept.zzz-hdd.arch"]?.trim().length > 0);
    assert.ok(dict["studio.concept.zzz-hdd.tagline"]?.trim().length > 0);
  }
});
```

- [ ] **Step 3: Run test to verify RED failure**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/design-tokens.test.ts
```
Expected: FAIL — `Expected zzz-hdd entry in THEME_CONCEPTS`.

- [ ] **Step 4: Add localized keys (`en.ts`, `id.ts`, `ja.ts`) and register `"zzz-hdd"` in `src/themes.ts`**

1. Append `"studio.concept.zzz-hdd.arch"` and `"studio.concept.zzz-hdd.tagline"` cleanly in `en.ts`, `id.ts`, and `ja.ts`.
2. Add `"zzz-hdd"` to `ThemeId` union and append `THEME_CONCEPTS[9]` in `src/themes.ts` using exact CRT scanline/volt tokens and verified AAA contrast values from Spec Section 3.1.

- [ ] **Step 5: Run full test suite and type-check to verify GREEN**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }
```
Expected: All unit tests PASS (73/73), `vue-tsc` exit 0.

- [ ] **Step 6: Commit Task 1 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): register zzz-hdd tokens and Space Grotesk font" -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts }
```

---

### Task 2: Isolated ZZZ Phaethon Stylesheet (`src/styles/zzz.css`) & Main Entry Wiring

**Files:**
- Create: `src/styles/zzz.css`
- Modify: `src/main.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Consumes from `src/themes.ts`: `data-theme="zzz-hdd"`, `data-layout`, `data-surface`, `data-radius`, `data-motion`, `data-typo`, `data-lang`, `--coral`, `--ice`, `--panel`, `--well`, `--scope-*`.
- Preserves upright geometric diagrams (`transform: none`): `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, `.ds5-canvas-el`.

- [ ] **Step 1: Write failing unit tests in `tests/design-tokens.test.ts` guarding `main.ts` imports and bounded `src/styles/zzz.css` invariants**

Append to `tests/design-tokens.test.ts`:
```ts
test("main.ts loads Space Grotesk 500/700 fonts and imports zzz.css after evangelion.css", () => {
  const mainSrc = fs.readFileSync(path.join(rootDir, "src/main.ts"), "utf8");
  assert.match(mainSrc, /@fontsource\/space-grotesk\/500\.css/);
  assert.match(mainSrc, /@fontsource\/space-grotesk\/700\.css/);
  const baseIdx = mainSrc.indexOf('import "./styles.css"');
  const evaIdx = mainSrc.indexOf('import "./styles/evangelion.css"');
  const zzzIdx = mainSrc.indexOf('import "./styles/zzz.css"');
  assert.ok(baseIdx !== -1 && evaIdx > baseIdx && zzzIdx > evaIdx, "zzz.css must import after styles.css & evangelion.css");
});

test("zzz.css isolates selectors strictly, enforces molded soft radius, Frost blur clear, CRT wing bezels, AAA orange/lime ink, DualRangeSlider 4px, and JA rules", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/zzz.css"), "utf8");

  assert.match(css, /:root\[data-theme="zzz-hdd"\]\[data-radius="soft"\]\s*\{[^}]*--radius-frame:\s*12px\s*!important/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\[data-surface="glass"\]\s*\{[^}]*--panel:\s*rgba\([^)]+\)\s*!important/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\[data-surface="glass"\]\s+:is\(\.topbar-shell,\s*\.bench,\s*\.oled-stage,\s*\.strip,\s*\.pawon-backdrop\)\s*\{[^}]*backdrop-filter:\s*none/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.dot-matrix-btn\s*\{[^}]*background:\s*var\(--scope-dish\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+input\[type="range"\]:not\(\.thumb-input\)::-webkit-slider-runnable-track/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track\s*\{[^}]*height:\s*4px[^}]*background:\s*transparent[^}]*border:\s*none/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.slider-track,\s*\.slider-track:hover,\s*\.slider-track:focus-within\)\s+\.track-fill\s*\{[^}]*background:\s*var\(--zzz-lime\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.strip-block:not\(:last-child\)\s*\{[^}]*border-bottom-color:/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{\s*border-right-color:/);
  assert.doesNotMatch(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{[^}]*border-right:\s/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.telemetry-strip\s+\.tel-cell:first-child,\s*\.signal-summary\s+\.sig-card:first-child\)\s*\{[^}]*padding-left:\s*8px/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.topbar-theme-chip\s+\.theme-dot\s*\{[^}]*background:\s*#ff7b1c\s*!important/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.topbar-theme-chip\.just-applied\s+\.theme-dot\s*\{[^}]*background:\s*var\(--zzz-ink\)\s*!important/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.pawon-float-pill,\s*\.monogram-chip\)\s*\{[^}]*backdrop-filter:\s*none/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.btn-primary,\s*\.btn-accent\)\s*\{[^}]*background:\s*var\(--zzz-lime\)[^}]*color:\s*var\(--zzz-ink\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.preset-chips\s+\.btn-primary,\s*\.btn\.btn-selected\)\s*\{[^}]*background:\s*var\(--panel-2\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.btn-primary:disabled\s*\{[^}]*background:\s*var\(--panel-2\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.switch-pill\[aria-checked="true"\]\s+\.switch-thumb\s*\{[^}]*background:\s*var\(--zzz-ink\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\(\.concept-row\.active,\s*\.concept-row\.just-applied\)\s+:is\(\.concept-arch,\s*\.concept-desc\)\s*\{[^}]*color:\s*var\(--zzz-white\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.lang-card\.active\s+:is\(\.lang-badge,\s*\.lang-sample\)\s*\{[^}]*color:\s*var\(--zzz-lime\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+:is\([^)]*\.lang-card[^)]*\)\.just-applied\s*\{[^}]*background:\s*var\(--zzz-orange\)\s*!important[^}]*color:\s*var\(--zzz-ink\)\s*!important/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.lang-card\.just-applied\s+:is\(\.lang-badge,\s*\.lang-sample\)\s*\{[^}]*color:\s*var\(--zzz-ink\)\s*!important/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.concept-row\.just-applied\s*\{[^}]*background:\s*var\(--zzz-flash-row\)\s*!important/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.pill:not\(\.mono\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\[data-lang="ja"\]\s+:is\([^)]+\)\s*\{[^}]*font-style:\s*normal[^}]*line-break:\s*strict[^}]*font-synthesis-weight:\s*none[^}]*text-shadow:\s*none/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\[data-lang="ja"\]\[data-typo="mono"\]\s+:is\([^)]+\)\s*\{[^}]*font-family:\s*var\(--mono\)/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.home-center-stage\s*\{[^}]*min-width:\s*0/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.vis-top\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.vis-footer\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\s+\.err-badge\s*\{[^}]*white-space:\s*normal/);
  assert.match(css, /@media\s*\(max-width:\s*1200px\)\s*\{[^@]*\.topbar-profile-chip\s*\{[^}]*max-width:\s*132px/);

  for (const sel of [
    ".curve-svg", ".dish-svg", ".dot-matrix-svg", ".pawon-spark-svg", ".wheel-svg",
    ".scope-svg", ".vel-svg", ".cal-radar", ".bz-svg", ".gauge-svg",
    ".gimbal-svg", ".wave-svg", ".mod-chart", ".hero-ds5-svg", ".ds5-canvas-el",
  ]) {
    assert.ok(css.includes(sel), `Expected geometry protection rule for ${sel}`);
  }

  const stripped = css
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/@media\s*[^{]+\{/g, "");
  const ruleHeaders = [...stripped.matchAll(/(?:^|\})\s*([^{}@]+)\{/g)]
    .map((m) => m[1].trim())
    .filter(Boolean);
  assert.ok(ruleHeaders.length > 10, "Expected substantive ZZZ Phaethon selector rules");
  for (const header of ruleHeaders) {
    for (const part of splitTopLevelCommas(header)) {
      assert.match(
        part,
        /^:root\[data-theme="zzz-hdd"\]/,
        `Unscoped selector leaks outside ZZZ Phaethon theme: ${part}`,
      );
    }
  }
});
```

- [ ] **Step 2: Run test to verify RED failure**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/design-tokens.test.ts
```
Expected: FAIL — missing `@fontsource/space-grotesk/500.css` in `src/main.ts` and `ENOENT src/styles/zzz.css`.

- [ ] **Step 3: Author `src/styles/zzz.css` and update `src/main.ts`**

1. Create `src/styles/zzz.css` implementing Spec Sections 3–4 cleanly (`:root[data-theme="zzz-hdd"]` scoping on all rules, molded matte plastic bezels, centered capsule topbar nav with Acid Volt Lime active tabs, CRT wing bezels `.dot-matrix-btn`, VHS split orange/lime active `P1–P4` cassette spines with `#ff7b1c` REC pill & `#101013` ink, HDD modal without blur, distinct `.preset-chips .btn-primary` / `.btn-primary:disabled` / `.switch-pill` thumb contrasts, non-clobbering dividers, `4px` `DualRangeSlider` track + capsule thumbs, `.concept-row`/`.lang-card`/`.just-applied` AAA dark-ink contrasts, `.pill:not(.mono)`, JA upright + Mono override, `<=1200px` topbar & `.vis-stage` wrapping, and `transform: none` across all 15 SVG/Canvases).
2. Update `src/main.ts` to import `@fontsource/space-grotesk/500.css` and `700.css` before `./styles.css` and `./styles/zzz.css` after `./styles/evangelion.css`.

- [ ] **Step 4: Run tests, `vue-tsc`, Vite build, and verify `.woff2` bundle**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run build }; if ($LASTEXITCODE -eq 0) { Get-ChildItem dist\assets\*space-grotesk* | Select-Object Name, Length }
```
Expected: All tests PASS (75/75), `vue-tsc` exit 0, `vite build` exit 0, `dist/assets/` contains `space-grotesk-latin-(500|700)-normal-*.woff2`.

- [ ] **Step 5: Commit Task 2 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- src/main.ts src/styles/zzz.css tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): add ZZZ Phaethon HDD stylesheet and Space Grotesk wiring" -- src/main.ts src/styles/zzz.css tests/design-tokens.test.ts }
```

---

### Task 3: Live Browser Verification (`EN / ID / JA`, `1280x760` & `1020x700`), Pro Review & Final Windows `.exe` Build

**Files:**
- Inspect/Fix if visual or review check finds issue: `src/styles/zzz.css`, `tests/design-tokens.test.ts`
- Build artifacts: `src-tauri/target/release/ds5-connect.exe`, `src-tauri/target/release/bundle/nsis/DS Connect_0.1.0_x64-setup.exe`

- [ ] **Step 1: Verify live browser visuals, cassette contrast, Frost, DualRangeSlider alignment & roundtrips**

Start `npm.cmd run dev -- --port 1427 --strictPort` daemon and dispatch `browser` (`Model: "flash"`) to check:
1. Boot default `Obsidian Studio` preserved.
2. Select `ZZZ Phaethon` in `Settings -> Appearance` (`data-theme="zzz-hdd"`, `data-scheme="dark"`, `data-radius="soft"`, `space-grotesk` HTTP 200 `.woff2` load, `#ff7b1c` topbar theme dot, toggle `Frost` -> verify zero blur distortion across `.bench`/`.strip` -> restore `Tactile`).
3. Inspect `Settings -> General & Profiles`: click `Bahasa Indonesia` then `English` language cards to verify `.lang-card.active` / `.just-applied` contrast (`#ff7b1c` + `#101013` ink) and `.pill:not(.mono)` monospace `EN`/`ID` badge.
4. Inspect `Home` (`1280x760` EN): scanline plastic deck, recessed `#0e0f13` CRT `.dot-matrix-btn` wing housings, `DualSenseHeroStage`, VHS `P1–P4` slots (`P1` lime badge + orange `REC`/active pill + `5px` split cassette top spine + lime-inverted `Apex Legends` row).
5. Open `ProfileSettingsModal`: dark scanline scrim (no blur), `5px` top cassette spine, opaque `#101013` overlay pills, lime-bordered `.pawon-check-row.checked` rows + lime `Save & Apply` CTA -> Escape.
6. Open `Sticks -> Curve` (`1280x760` EN + `1020x700` ID): CRT monitor scopes (`white` spline, `lime` halo/ring, `orange` dashed 1:1 & markers), `.preset-chips .btn-primary` vs primary button contrast, dead-center circular thumbs on `4px` `DualRangeSlider` tracks, clean `.vis-top` / `.vis-footer` / `.err-badge` wrapping at `1020x700` ID.
7. Verify `JA` at `1020x700`: upright `Noto Sans JP Variable` tabs fit cleanly on one row without overlapping profile/theme chips, toggle **Typography: JetBrains Mono** in JA -> restore **Auto (Theme)**.
8. Full cross-theme roundtrip `ZZZ Phaethon -> NERV MAGI -> NieR YoRHa -> Persona 5 -> Persona 3 -> Obsidian Studio` on Home with zero bleed.
Kill dev daemon; fix any finding via RED -> GREEN tests + commit.

- [ ] **Step 2: Run fresh Pro Code Reviewer over Stage 3 commits (`55d772e..HEAD`)**

Dispatch fresh `research` (`Model: "pro"`) reviewer inspecting `git diff 55d772e..HEAD` against Spec, Plan, Review Focus, and interacting components. Rule on Declined to judge & minors; execute ONE TDD fix pass + browser spot-check if any Critical/Important finding appears.

- [ ] **Step 3: Final verification & Windows `.exe` build**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run tauri build }
```
Expected: All tests PASS, `vue-tsc` exit 0, `npm.cmd run tauri build` emits final `ds5-connect.exe` & `DS Connect_0.1.0_x64-setup.exe` with all 10 themes working seamlessly; `M src-tauri/src/profiles.rs` untouched.
