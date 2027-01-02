# Evangelion NERV MAGI Emergency Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add an authentic, high-contrast *Neon Genesis Evangelion — NERV MAGI Emergency OS* theme (`id: "evangelion-magi"`, `THEME_CONCEPTS[8]`, display `"NERV MAGI"`) featuring orthogonal `0deg` CRT honeycomb backdrops, 45° emergency hazard bars, tactical amber corner L-brackets, `#39FF6A` phosphor signals, dark CRT scopes, and self-hosted `@fontsource/shippori-mincho/800.css`, while leaving `Obsidian Studio` default and all 8 sibling themes & Rust code untouched.

**Architecture:** Register `"evangelion-magi"` as `THEME_CONCEPTS[8]` in `src/themes.ts`, install `@fontsource/shippori-mincho` (importing only `800.css` before `./styles.css` in `src/main.ts` alongside already-bundled `@fontsource/barlow-condensed/700.css` and `@fontsource-variable/noto-sans-jp`), add localized EN/ID/JA strings, and isolate all NERV MAGI Emergency rules strictly under `:root[data-theme="evangelion-magi"]` inside `src/styles/evangelion.css` imported after `src/styles/nier.css`.

**Tech Stack:** Vue 3, TypeScript, Vite, Node built-in test runner (`node --test`), `@fontsource/shippori-mincho`, Playwright browser verification, Tauri CLI.

**Spec:** [2027-01-02-evangelion-magi-theme-design.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-02-evangelion-magi-theme-design.md)

## Global Constraints

- `DEFAULT_DESIGN_PREFS.themeId` MUST remain `"obsidian-studio"` and `THEME_CONCEPTS[0].id` MUST remain `"obsidian-studio"`.
- Zero edits to `src-tauri/src/*.rs` (keep pre-existing uncommitted `M src-tauri/src/profiles.rs` untouched).
- Zero edits to `src/styles.css`, `src/styles/persona5.css`, `src/styles/persona3.css`, or `src/styles/nier.css`.
- Zero `.vue` template edits and zero style leakage into any of the 8 sibling themes (`obsidian-studio` through `nier-yorha`).
- Offline Tauri CSP `default-src 'self'`: fonts bundle into `dist/assets/*.woff2` via `@fontsource/shippori-mincho/800.css`.
- High-contrast CRT Emergency palette (`WCAG AA/AAA`): cream-amber `#ffe8d1` on `#120607` (**16.79:1**) / `#1c090b` (**16.20:1**), amber `#ff9d3b` (**9.61:1** / **9.88:1** on `#090304`), alert red `#a80d18` with cream `#ffe8d1` (**6.48:1**) / yellow `#ffcc00` (**5.08:1**) / green `#39ff6a` (**5.73:1**), crimson trace `#ff424e` (**5.82:1** on `#120607`), green trace `#39ff6a` (**15.26:1** on `#0a0304`).
- GPU restraint: explicit `backdrop-filter: none` across `[data-surface="glass"] :is(.topbar-shell, .bench, .oled-stage, .strip, .pawon-backdrop)`, `.pawon-float-pill`, and `.monogram-chip`; zero `@keyframes` / idle strobe animations.
- Multilingual two-tier JA typography: `@fontsource/shippori-mincho/800.css` on large display headings only; `"Noto Sans JP Variable", sans-serif` on compact `11px` interactive controls (`.topbar-tab`, `.btn`, `.seg-btn`, `.pill`, `.card-title`); `[data-lang="ja"][data-typo="mono"]` restores `var(--mono)`. Strict `font-style: normal; line-break: strict; font-synthesis-weight: none; text-shadow: none; letter-spacing: 0;` across JA rules.
- PowerShell execution inside `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"` with `;` and `$LASTEXITCODE`, using `npm.cmd` and `.\node_modules\.bin\vue-tsc.cmd`.

## Review Focus

1. **CRT Dark Logo & Monochrome SVG Readability:** Ensure `logoFilter`, `solidLight: "#ff9d3b"`, `inkDark: "#090304"`, and amber/crimson stroke tokens keep `logo.png`, `DualSenseHeroStage`, and cathode-tube scopes crisp on `#090304` / `#120607` without dark crush. (Pinned in Task 1 tokens + Task 3 Home/Settings inspection.)
2. **Honeycomb Tile Alignment & `Frost` Blur Suppression:** Ensure `chassisFxSize: "24px 42px, 24px 42px, 24px 42px, 100% 100%"` renders continuous hexagons cleanly and `[data-surface="glass"]` clears `backdrop-filter` across `.topbar-shell`, `.bench`, `.oled-stage`, `.strip`, and `.pawon-backdrop`. (Pinned in Task 1 tokens, Task 2 bounded tests, Task 3 Frost browser check.)
3. **`DualRangeSlider` `4px` Alignment & Structural Divider Resets:** Ensure `.thumb-input::-webkit-slider-runnable-track` keeps `height: 4px; border: none; background: transparent;` (avoiding `8px` upward thumb shift), non-clobbering `-color` divider rules preserve `.diag-grid-2` / `<=720px` resets, and `.tel-cell:first-child` scoping leaves `.diag-grid-2` padding intact. (Pinned in Task 2 tests + Task 3 Sticks browser check.)
4. **Inline Custom Property Priority (`themes.ts` & `App.vue` dot):** Ensure `!important` on `[data-radius="sharp|precision|soft"]`, `[data-surface="glass"]`, and `.topbar-theme-chip .theme-dot` (`#ffcc00 !important`) overrides JS inline styles cleanly. (Pinned in Task 2 tests.)
5. **JA `800` Stroke Crowding & Active/Flash Card Contrasts:** Ensure `Shippori Mincho 800` stays on display titles while compact JA controls use crisp `Noto Sans JP Variable` (preserving `Mono` mode in JA), and enforce WCAG AA on `.concept-row.active`/`.just-applied` (`.concept-name-row strong`, `.concept-arch`, `.concept-desc`) and `.lang-card.active`/`.just-applied`. (Pinned in Task 2 tests + Task 3 `1020x700` ID/JA browser checks.)

---

### Task 1: Self-Hosted Shippori Mincho Font, NERV MAGI Tokens & Translations

**Files:**
- Modify: `package.json`, `package-lock.json`
- Modify: `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`
- Modify: `src/themes.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Produces in `src/i18n/locales/{en,id,ja}.ts`: `MessageKey` entries `"studio.concept.evangelion-magi.arch"` and `"studio.concept.evangelion-magi.tagline"`.
- Produces in `src/themes.ts`: `ThemeId` member `"evangelion-magi"`, `THEME_CONCEPTS[8]` with `id: "evangelion-magi"`, `name: "NERV MAGI"`, `colorScheme: "dark"`, `chassis: "#090304"`, `panel: "#120607"`, `panel2: "#1c090b"`, `well: "#070203"`, `text: "#ffe8d1"`, `text2: "#ff9d3b"`, `muted: "#d28f76"`, `inkDark: "#090304"`, `solidLight: "#ff9d3b"`, `coral: "#ff424e"`, `ice: "#39ff6a"`, `ok: "#39ff6a"`, `warn: "#ffcc00"`, `sliderFill: "#e60012"`, `scopeBg: "#060203"`, `scopeDish: "#0a0304"`, `scopeInk: "#ffe8d1"`, `cardShadow: "0 0 0 1px rgba(255, 140, 0, 0.18), 4px 4px 0 #1a0204"`.

- [ ] **Step 1: Install `@fontsource/shippori-mincho`**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npm.cmd install --save @fontsource/shippori-mincho
```
Expected: exit 0; `node_modules/@fontsource/shippori-mincho/800.css` exists.

- [ ] **Step 2: Write failing unit test in `tests/design-tokens.test.ts` for `"evangelion-magi"` registration & translations**

Append to `tests/design-tokens.test.ts`:
```ts
test("evangelion-magi theme concept is registered as 9th CRT emergency entry without displacing Obsidian Studio", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "obsidian-studio");
  assert.equal(THEME_CONCEPTS[0]?.id, "obsidian-studio");

  const eva = THEME_CONCEPTS.find((c) => c.id === "evangelion-magi");
  assert.ok(eva, "Expected evangelion-magi entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[8]?.id, "evangelion-magi");
  assert.equal(eva.name, "NERV MAGI");
  assert.equal(eva.colorScheme, "dark");
  assert.equal(eva.typoVoice, "sans");
  assert.deepEqual(eva.recommended, { layout: "topbar", surface: "elevated", radius: "sharp" });
  assert.equal(eva.tokens.chassis, "#090304");
  assert.equal(eva.tokens.panel, "#120607");
  assert.equal(eva.tokens.panel2, "#1c090b");
  assert.equal(eva.tokens.well, "#070203");
  assert.equal(eva.tokens.coral, "#ff424e");
  assert.equal(eva.tokens.ice, "#39ff6a");
  assert.equal(eva.tokens.ok, "#39ff6a");
  assert.equal(eva.tokens.warn, "#ffcc00");
  assert.equal(eva.tokens.sliderFill, "#e60012");
  assert.equal(eva.tokens.scopeInk, "#ffe8d1");

  for (const dict of [en, id, ja]) {
    assert.ok(dict["studio.concept.evangelion-magi.arch"]?.trim().length > 0);
    assert.ok(dict["studio.concept.evangelion-magi.tagline"]?.trim().length > 0);
  }
});
```

- [ ] **Step 3: Run test to verify RED failure**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/design-tokens.test.ts
```
Expected: FAIL — `Expected evangelion-magi entry in THEME_CONCEPTS`.

- [ ] **Step 4: Add localized keys (`en.ts`, `id.ts`, `ja.ts`) and register `"evangelion-magi"` in `src/themes.ts`**

1. Append `"studio.concept.evangelion-magi.arch"` and `"studio.concept.evangelion-magi.tagline"` cleanly in `en.ts`, `id.ts`, and `ja.ts`.
2. Add `"evangelion-magi"` to `ThemeId` union and append `THEME_CONCEPTS[8]` in `src/themes.ts` using exact honeycomb hex CSS gradients, dark CRT Emergency tokens, and contrast-verified values from Spec Section 3.1.

- [ ] **Step 5: Run full test suite and type-check to verify GREEN**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }
```
Expected: All unit tests PASS (69/69), `vue-tsc` exit 0.

- [ ] **Step 6: Commit Task 1 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): register evangelion-magi tokens and Shippori Mincho font" -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts }
```

---

### Task 2: Isolated NERV MAGI Stylesheet (`src/styles/evangelion.css`) & Main Entry Wiring

**Files:**
- Create: `src/styles/evangelion.css`
- Modify: `src/main.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Consumes from `src/themes.ts`: `data-theme="evangelion-magi"`, `data-layout`, `data-surface`, `data-radius`, `data-motion`, `data-typo`, `data-lang`, `--coral`, `--ice`, `--panel`, `--well`, `--scope-*`.
- Preserves upright geometric diagrams (`transform: none`): `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, `.ds5-canvas-el`.

- [ ] **Step 1: Write failing unit tests in `tests/design-tokens.test.ts` guarding `main.ts` imports and bounded `src/styles/evangelion.css` invariants**

Append to `tests/design-tokens.test.ts`:
```ts
test("main.ts loads Shippori Mincho 800 font and imports evangelion.css after nier.css", () => {
  const mainSrc = fs.readFileSync(path.join(rootDir, "src/main.ts"), "utf8");
  assert.match(mainSrc, /@fontsource\/shippori-mincho\/800\.css/);
  const baseIdx = mainSrc.indexOf('import "./styles.css"');
  const nierIdx = mainSrc.indexOf('import "./styles/nier.css"');
  const evaIdx = mainSrc.indexOf('import "./styles/evangelion.css"');
  assert.ok(baseIdx !== -1 && nierIdx > baseIdx && evaIdx > nierIdx, "evangelion.css must import after styles.css & nier.css");
});

test("evangelion.css isolates selectors strictly, clears Frost blur, centers DualRangeSlider, secures AA contrast, enforces two-tier JA rules, and keeps SVGs upright", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/evangelion.css"), "utf8");

  assert.match(css, /:root\[data-theme="evangelion-magi"\]\[data-radius="sharp"\]\s*\{[^}]*--radius-frame:\s*0px\s*!important/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\[data-surface="glass"\]\s*\{[^}]*--panel:\s*rgba\([^)]+\)\s*!important/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\[data-surface="glass"\]\s+:is\(\.topbar-shell,\s*\.bench,\s*\.oled-stage,\s*\.strip,\s*\.pawon-backdrop\)\s*\{[^}]*backdrop-filter:\s*none/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+input\[type="range"\]:not\(\.thumb-input\)::-webkit-slider-runnable-track/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track\s*\{[^}]*height:\s*4px[^}]*border:\s*none/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+:is\(\.slider-track,\s*\.slider-track:hover,\s*\.slider-track:focus-within\)\s+\.track-fill\s*\{[^}]*background:\s*var\(--coral\)/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.strip-block:not\(:last-child\)\s*\{[^}]*border-bottom-color:/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{\s*border-right-color:/);
  assert.doesNotMatch(css, /:root\[data-theme="evangelion-magi"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{[^}]*border-right:\s/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+:is\(\.telemetry-strip\s+\.tel-cell:first-child,\s*\.signal-summary\s+\.sig-card:first-child\)\s*\{[^}]*padding-left:\s*8px/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.topbar-theme-chip\s+\.theme-dot\s*\{[^}]*background:\s*#ffcc00\s*!important/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+:is\(\.pawon-float-pill,\s*\.monogram-chip\)\s*\{[^}]*backdrop-filter:\s*none/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+:is\(\.concept-row\.active,\s*\.concept-row\.just-applied\)\s+:is\(\.concept-arch,\s*\.concept-desc\)\s*\{[^}]*color:\s*var\(--eva-cream\)/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.lang-card\.active\s+:is\(\.lang-badge,\s*\.lang-sample\)\s*\{[^}]*color:\s*var\(--eva-amber\)/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+:is\([^)]*\.lang-card[^)]*\)\.just-applied\s*\{[^}]*background:\s*var\(--eva-amber\)\s*!important/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.lang-card\.just-applied\s+:is\(\.lang-badge,\s*\.lang-sample\)\s*\{[^}]*color:\s*var\(--eva-void\)\s*!important/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.concept-row\.just-applied\s*\{[^}]*background:\s*var\(--eva-panel-deep\)\s*!important/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+:is\(\.btn-primary\.just-applied,\s*\.btn-accent\.just-applied,\s*\.concept-row\.active\.just-applied\s+\.concept-state\)\s*\{[^}]*background:\s*var\(--eva-alert-fill\)\s*!important/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.slot-game-row\.current\s+\.status-dot\.ok\s*\{[^}]*background:\s*var\(--eva-phosphor\)/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\[data-lang="ja"\]\s+:is\([^)]*\.concept-name-row\s+strong[^)]*\)\s*\{[^}]*font-family:\s*"Shippori Mincho"/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\[data-lang="ja"\]\s+:is\([^)]*\.topbar-tab[^)]*\)\s*\{[^}]*font-family:\s*"Noto Sans JP Variable"/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\[data-lang="ja"\]\[data-typo="mono"\]\s+:is\([^)]+\)\s*\{[^}]*font-family:\s*var\(--mono\)/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.home-center-stage\s*\{[^}]*min-width:\s*0/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.vis-top\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.vis-footer\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /:root\[data-theme="evangelion-magi"\]\s+\.err-badge\s*\{[^}]*white-space:\s*normal/);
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
  assert.ok(ruleHeaders.length > 10, "Expected substantive NERV MAGI selector rules");
  for (const header of ruleHeaders) {
    for (const part of splitTopLevelCommas(header)) {
      assert.match(
        part,
        /^:root\[data-theme="evangelion-magi"\]/,
        `Unscoped selector leaks outside NERV MAGI theme: ${part}`,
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
Expected: FAIL — missing `@fontsource/shippori-mincho/800.css` in `src/main.ts` and `ENOENT src/styles/evangelion.css`.

- [ ] **Step 3: Author `src/styles/evangelion.css` and update `src/main.ts`**

1. Create `src/styles/evangelion.css` implementing Spec Sections 3–4 cleanly (`:root[data-theme="evangelion-magi"]` scoping on every rule, orthogonal `0deg` CRT plates, 45° red/black diagonal hazard strips on topbar/wings/active `P1–P4` MAGI nodes/modal header, tactical amber corner L-brackets, `#a80d18` crimson inverted game rows & checked modal rows with `#39ff6a` phosphor pips, zero `backdrop-filter` across `[data-surface="glass"]` & modal, `4px` `DualRangeSlider` track + amber single thumbs, `.concept-row`/`.lang-card`/`.just-applied` contrast fixes, two-tier `Shippori Mincho` + `Noto Sans JP Variable` JA rules with `[data-typo="mono"]`, `<=1200px` topbar & `.vis-top`/`.vis-footer`/`.err-badge` wrap safety, and `transform: none` on all 15 SVG/Canvases).
2. Update `src/main.ts` to import `@fontsource/shippori-mincho/800.css` before `./styles.css` and `./styles/evangelion.css` after `./styles/nier.css`.

- [ ] **Step 4: Run tests, `vue-tsc`, Vite build, and check `.woff2` bundle**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run build }; if ($LASTEXITCODE -eq 0) { Get-ChildItem dist\assets\*shippori-mincho* | Select-Object Name, Length }
```
Expected: All tests PASS (71/71), `vue-tsc` exit 0, `vite build` exit 0, `dist/assets/` includes bundled `shippori-mincho-*-800-normal-*.woff2`.

- [ ] **Step 5: Commit Task 2 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- src/main.ts src/styles/evangelion.css tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): add NERV MAGI Emergency stylesheet and Shippori Mincho wiring" -- src/main.ts src/styles/evangelion.css tests/design-tokens.test.ts }
```

---

### Task 3: Live Browser Verification (`EN / ID / JA`, `1280x760` & `1020x700`), Pro Review & Windows `.exe` Build

**Files:**
- Inspect/Fix if visual or review check finds issue: `src/styles/evangelion.css`, `tests/design-tokens.test.ts`
- Build artifacts: `src-tauri/target/release/ds5-connect.exe`, `src-tauri/target/release/bundle/nsis/DS Connect_0.1.0_x64-setup.exe`

- [ ] **Step 1: Verify live browser visuals, CRT contrast, Frost, DualRangeSlider alignment & roundtrips**

Start `npm.cmd run dev -- --port 1427 --strictPort` daemon and dispatch `browser` (`Model: "flash"`) to check:
1. Boot default `Obsidian Studio` preserved.
2. Select `NERV MAGI` in `Settings -> Appearance` (check `.concept-row.active` readability, `data-theme="evangelion-magi"`, `data-scheme="dark"`, `shippori-mincho` HTTP 200 `.woff2` load, `#ffcc00` topbar theme dot, toggle **Panel Material: Frost** and confirm zero blur distortion across `.bench`/`.strip` -> switch back to Tactile).
3. Inspect `Settings -> General & Profiles`: click EN/ID language card to verify `.lang-card.active` / `.just-applied` contrast (`#ff9d3b` + `#090304`).
4. Inspect `Home` (`1280x760` EN): hex honeycomb CRT void, orthogonal L-bracket wings + `.wing-title-btn`, DualSense CRT readability, `P1–P4` MAGI hazard strips + `#a80d18` active `Apex Legends` row + `#39ff6a` phosphor dot.
5. Open `ProfileSettingsModal`: dark CRT scrim (zero blur), `#a80d18` opaque pills over art, dark CRT sparkline, `#a80d18` checked `SYSTEM` rows with `#ffe8d1` text + `#39ff6a` `■` pip, unclipped footer buttons -> Escape.
6. Open `Sticks -> Curve` (`1280x760` EN + `1020x700` ID): verify dark CRT scopes (`#0a0304` with green halo, cream spline, red dashed baseline), dead-center circular thumbs on `4px` `DualRangeSlider` tracks, no stray trailing divider, and clean wrap on `.vis-top` / `.vis-footer` / `Reset` at `1020x700` ID.
7. Verify `JA` at `1020x700`: two-tier typography (`Shippori Mincho` bold hero headings vs crisp upright `Noto Sans JP` `11px` topbar tabs without clipping), plus toggle **Studio -> Typography: JetBrains Mono** in JA to verify override works.
8. Roundtrip `NERV MAGI -> NieR YoRHa -> Persona 5 -> Persona 3 -> Obsidian Studio`: zero style bleed in any direction.
Kill dev daemon when finished; fix any finding via RED -> GREEN tests + commit.

- [ ] **Step 2: Run fresh Pro Code Reviewer over Stage 2 commits (`2b69124..HEAD`)**

Dispatch fresh `research` (`Model: "pro"`) reviewer inspecting `git diff 2b69124..HEAD` against Spec, Plan, Review Focus, and real interacting components. Rule on Declined to judge & minors; fix any Critical/Important findings with TDD and re-spot-check UI if CSS changed.

- [ ] **Step 3: Final verification & Windows `.exe` build**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run tauri build }
```
Expected: All tests PASS, `vue-tsc` exit 0, `npm.cmd run tauri build` emits updated `ds5-connect.exe` & `DS Connect_0.1.0_x64-setup.exe`; `M src-tauri/src/profiles.rs` untouched.
