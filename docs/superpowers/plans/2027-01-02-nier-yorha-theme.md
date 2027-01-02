# NieR:Automata YoRHa Bunker OS Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add an authentic, light-mode *NieR:Automata — YoRHa Bunker OS* theme (`id: "nier-yorha"`, `THEME_CONCEPTS[7]`) featuring warm parchment tones, double-line frames, square `■` selection cursors, light schematic scopes, and self-hosted `@fontsource/ibm-plex-sans`, while keeping `Obsidian Studio` as default and leaving all 7 sibling themes and Rust backend untouched.

**Architecture:** Register `"nier-yorha"` as `THEME_CONCEPTS[7]` in `src/themes.ts`, install `@fontsource/ibm-plex-sans` (`500.css`, `600.css`) in `package.json` imported before `./styles.css` in `src/main.ts`, add EN/ID/JA localization strings, and isolate every warm-parchment / double-border rule strictly under `:root[data-theme="nier-yorha"]` inside `src/styles/nier.css` imported after `src/styles/persona3.css`.

**Tech Stack:** Vue 3, TypeScript, Vite, Node built-in test runner (`node --test`), `@fontsource/ibm-plex-sans`, Playwright browser verification, Tauri CLI.

**Spec:** [2027-01-02-nier-yorha-theme-design.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-02-nier-yorha-theme-design.md)

## Global Constraints

- `DEFAULT_DESIGN_PREFS.themeId` MUST remain `"obsidian-studio"` and `THEME_CONCEPTS[0].id` MUST remain `"obsidian-studio"`.
- Zero edits to `src-tauri/src/*.rs` (keep pre-existing uncommitted `M src-tauri/src/profiles.rs` untouched).
- Zero edits to `src/styles.css`, `src/styles/persona5.css`, or `src/styles/persona3.css`.
- Zero style leakage into any of the 7 sibling themes (`obsidian-studio` through `persona3`).
- Offline Tauri CSP `default-src 'self'`: fonts must bundle into `dist/assets/*.woff2` via `@fontsource/ibm-plex-sans`.
- Light-mode WCAG contrast compliance across warm parchment (`#d6d0b8` / `#ebe6d3`): body ink `#35332d` (~10.1:1), muted `#5c574b` (~5.6:1), active `#f4f1ea` on `#454239` (~9.2:1), terracotta `#9e3b25` (>=5.6:1 / ~6.2:1 with `#f4f1ea`).
- Budget-PC GPU restraint: explicit `backdrop-filter: none` across shell, cards, modal backdrop, `.pawon-float-pill`, and `.monogram-chip`; zero idle keyframes.
- Multilingual EN / ID / JA compliance: `[data-theme="nier-yorha"][data-lang="ja"]` uses upright `"Noto Sans JP Variable"` (`font-style: normal; line-break: strict; font-synthesis-weight: none; text-shadow: none; letter-spacing: 0`), zero skewed Kanji/Kana.
- All PowerShell commands run inside `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"` with `;` separators and `$LASTEXITCODE`, calling `npm.cmd` and `.\node_modules\.bin\vue-tsc.cmd`.

## Review Focus

1. **Light-Mode SVG Contrast & Logo Inversion:** On warm `#d6d0b8` / `#e3dec8` / `#dad4bc` surfaces, white logo assets or subtle translucent highlights disappear unless `logoFilter`, `inkDark`, `solidLight`, and light `scopeBg`/`scopeDish`/`scopeInk`/`scopeGrid` tokens balance cleanly. (Pinned in Task 1 tokens + Task 3 visual inspection on Home & Sticks -> Curve.)
2. **Divider & `DualRangeSlider` Specificity Collisions:** Re-declaring `border-right` or `border-bottom` directly on `.tel-cell`/`.sig-card`/`.strip-block` or unguarded range tracks breaks responsive `nth-child(2n)` / `:last-child` resets and `DualRangeSlider.vue` tracks. (Pinned in Task 2 CSS tests.)
3. **Inline Custom Property Priority (`themes.ts` & `App.vue` dot):** Missing `!important` on `[data-radius="sharp|precision|soft"]`, `[data-surface="glass"]`, and `.topbar-theme-chip .theme-dot` lets inline JS styles silently override YoRHa sharp corners, Frost translucency, and the terracotta badge dot. (Pinned in Task 2 tests.)
4. **Compact `1020x700` ID/JA Topbar & `vis-stage` Wrap:** Long `"Galat Lingkar -- (0%)"`, `"Reset"`, `(128,128) → (128,128)` footers, or JA katakana topbar labels can clip without `.vis-top`/`.vis-actions`/`.vis-footer` wrapping and `<=1200px` topbar chip clamps. (Pinned in Task 2 tests & Task 3 `1020x700` ID/JA browser checks.)
5. **Apply-Flash (`.just-applied`) & Disabled Button Washout:** `.just-applied` defaults (`--ok`) or bright button hovers on `:disabled` can create unreadable contrast against light cream/charcoal surfaces unless scoped cleanly (`:hover:not(:disabled)`, charcoal+cream button flash, terracotta primary flash, light sepia `.concept-row.just-applied`). (Pinned in Task 2 tests & Task 3 Studio click check.)

---

### Task 1: Self-Hosted IBM Plex Sans Package, NieR YoRHa Tokens & Translations

**Files:**
- Modify: `package.json`, `package-lock.json`
- Modify: `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`
- Modify: `src/themes.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Produces in `src/i18n/locales/{en,id,ja}.ts`: `MessageKey` keys `"studio.concept.nier-yorha.arch"` and `"studio.concept.nier-yorha.tagline"`.
- Produces in `src/themes.ts`: `ThemeId` member `"nier-yorha"`, `THEME_CONCEPTS[7]` with `id: "nier-yorha"`, `name: "NieR YoRHa"`, `colorScheme: "light"`, `chassis: "#d6d0b8"`, `panel: "#ebe6d3"`, `text: "#35332d"`, `muted: "#5c574b"`, `coral: "#9e3b25"`, `ice: "#225c6e"`, `ok: "#2f6f3e"`, `warn: "#9e4a12"`, `sliderFill: "#454239"`, `scopeBg: "#e3dec8"`, `scopeDish: "#dad4bc"`, `scopeInk: "#35332d"`, `cardShadow: "3px 3px 0 rgba(69, 66, 57, 0.28)"`.

- [ ] **Step 1: Install `@fontsource/ibm-plex-sans`**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npm.cmd install --save @fontsource/ibm-plex-sans
```
Expected: exit 0; `package.json` includes `@fontsource/ibm-plex-sans` and `500.css`/`600.css` exist in `node_modules/@fontsource/ibm-plex-sans/`.

- [ ] **Step 2: Write failing unit test in `tests/design-tokens.test.ts` for `"nier-yorha"` registration & translations**

Append to `tests/design-tokens.test.ts`:
```ts
test("nier-yorha theme concept is registered as 8th light-parchment entry without displacing Obsidian Studio", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "obsidian-studio");
  assert.equal(THEME_CONCEPTS[0]?.id, "obsidian-studio");

  const nier = THEME_CONCEPTS.find((c) => c.id === "nier-yorha");
  assert.ok(nier, "Expected nier-yorha entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[7]?.id, "nier-yorha");
  assert.equal(nier.name, "NieR YoRHa");
  assert.equal(nier.colorScheme, "light");
  assert.equal(nier.typoVoice, "sans");
  assert.deepEqual(nier.recommended, { layout: "topbar", surface: "elevated", radius: "sharp" });
  assert.equal(nier.tokens.chassis, "#d6d0b8");
  assert.equal(nier.tokens.panel, "#ebe6d3");
  assert.equal(nier.tokens.coral, "#9e3b25");
  assert.equal(nier.tokens.ice, "#225c6e");
  assert.equal(nier.tokens.ok, "#2f6f3e");
  assert.equal(nier.tokens.sliderFill, "#454239");
  assert.equal(nier.tokens.scopeInk, "#35332d");
  assert.equal(nier.tokens.cardShadow, "3px 3px 0 rgba(69, 66, 57, 0.28)");

  for (const dict of [en, id, ja]) {
    assert.ok(dict["studio.concept.nier-yorha.arch"]?.trim().length > 0);
    assert.ok(dict["studio.concept.nier-yorha.tagline"]?.trim().length > 0);
  }
});
```

- [ ] **Step 3: Run test to verify RED failure**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/design-tokens.test.ts
```
Expected: FAIL — `Expected nier-yorha entry in THEME_CONCEPTS`.

- [ ] **Step 4: Add localized keys (`en.ts`, `id.ts`, `ja.ts`) and register `"nier-yorha"` in `src/themes.ts`**

1. Append `"studio.concept.nier-yorha.arch"` and `"studio.concept.nier-yorha.tagline"` cleanly in `en.ts`, `id.ts`, and `ja.ts`.
2. Add `"nier-yorha"` to `ThemeId` union and append `THEME_CONCEPTS[7]` in `src/themes.ts` using exact parchment tokens, light schematic scope values, and sepia-invert `logoFilter` from Spec Section 3.1.

- [ ] **Step 5: Run full test suite and type-check to verify GREEN**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }
```
Expected: All unit tests PASS (65/65), `vue-tsc` exit 0.

- [ ] **Step 6: Commit Task 1 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): register nier-yorha tokens and IBM Plex Sans font" -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts }
```

---

### Task 2: Isolated YoRHa Stylesheet (`src/styles/nier.css`) & Main Entry Wiring

**Files:**
- Create: `src/styles/nier.css`
- Modify: `src/main.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Consumes from `src/themes.ts`: `data-theme="nier-yorha"`, `data-layout`, `data-surface`, `data-radius`, `data-motion`, `data-typo`, `data-lang`, `--coral`, `--ice`, `--panel`, `--well`, `--scope-*`.
- Preserves upright geometric diagrams (`transform: none`): `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, `.ds5-canvas-el`.

- [ ] **Step 1: Write failing unit tests in `tests/design-tokens.test.ts` guarding `main.ts` imports and `src/styles/nier.css` invariants**

Append to `tests/design-tokens.test.ts`:
```ts
test("main.ts loads IBM Plex Sans 500/600 fonts and imports nier.css after persona3.css", () => {
  const mainSrc = fs.readFileSync(path.join(rootDir, "src/main.ts"), "utf8");
  assert.match(mainSrc, /@fontsource\/ibm-plex-sans\/500\.css/);
  assert.match(mainSrc, /@fontsource\/ibm-plex-sans\/600\.css/);
  const baseIdx = mainSrc.indexOf('import "./styles.css"');
  const p3Idx = mainSrc.indexOf('import "./styles/persona3.css"');
  const nierIdx = mainSrc.indexOf('import "./styles/nier.css"');
  assert.ok(baseIdx !== -1 && p3Idx > baseIdx && nierIdx > p3Idx, "nier.css must import after styles.css & persona3.css");
});

test("nier.css isolates selectors strictly, enforces important surface/radius/DualRangeSlider, non-clobbering dividers, contrast, JA safety, and upright SVGs", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/nier.css"), "utf8");

  assert.match(css, /:root\[data-theme="nier-yorha"\]\[data-radius="sharp"\][\s\S]*--radius-frame:\s*0px\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\[data-surface="glass"\][\s\S]*--panel:\s*rgba\([^)]+\)\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+input\[type="range"\]:not\(\.thumb-input\)::-webkit-slider-runnable-track/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track[\s\S]*border:\s*none/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.slider-track,\s*\.slider-track:hover,\s*\.slider-track:focus-within\)\s+\.track-fill[\s\S]*background:\s*var\(--nier-charcoal\)/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.strip-block:not\(:last-child\)\s*\{[\s\S]*border-bottom-color:/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{\s*border-right-color:/);
  assert.doesNotMatch(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{[^}]*border-right:\s/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.topbar-theme-chip\s+\.theme-dot[\s\S]*background:\s*#e06c50\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.pawon-float-pill,\s*\.monogram-chip\)[\s\S]*backdrop-filter:\s*none/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\([^)]*\.theme-quick-btn[^)]*\)\.just-applied[\s\S]*background:\s*var\(--nier-charcoal\)\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.concept-row\.just-applied[\s\S]*background:\s*#c8c2aa\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.btn-primary\.just-applied,\s*\.btn-accent\.just-applied,\s*\.concept-row\.active\.just-applied\s+\.concept-state\)[\s\S]*background:\s*#9e3b25\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.slot-game-row\.current\s+\.status-dot\.ok[\s\S]*background:\s*#e06c50/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\[data-lang="ja"\][\s\S]*font-style:\s*normal[\s\S]*line-break:\s*strict[\s\S]*font-synthesis-weight:\s*none[\s\S]*text-shadow:\s*none/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.home-center-stage[\s\S]*min-width:\s*0/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.vis-top[\s\S]*flex-wrap:\s*wrap/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.vis-footer[\s\S]*flex-wrap:\s*wrap/);
  assert.match(css, /@media\s*\(max-width:\s*1200px\)[\s\S]*\.topbar-profile-chip[\s\S]*max-width:\s*132px/);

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
  assert.ok(ruleHeaders.length > 10, "Expected substantive NieR YoRHa selector rules");
  for (const header of ruleHeaders) {
    for (const part of splitTopLevelCommas(header)) {
      assert.match(
        part,
        /^:root\[data-theme="nier-yorha"\]/,
        `Unscoped selector leaks outside NieR YoRHa theme: ${part}`,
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
Expected: FAIL — missing IBM Plex Sans imports in `src/main.ts` and `ENOENT src/styles/nier.css`.

- [ ] **Step 3: Author `src/styles/nier.css` and update `src/main.ts`**

1. Create `src/styles/nier.css` implementing Sections 3–4 cleanly (`:root[data-theme="nier-yorha"]` scoping on all selectors, sharp YoRHa double-border hairline frames, solid `■` cursor active tab indicator, upright OS Plug-in Chip `P1–P4` dock, `SYSTEM` modal charcoal inversions without GPU blur, light schematic scope readability, clean `.strip-block:not(:last-child)` & `border-right-color` dividers, crisp `DualRangeSlider` tracks, `.vis-top` / `.vis-footer` wrap guards, JA upright legibility, compact `<=1200px` topbar rules, and `transform: none` on all 15 SVG/Canvases).
2. Update `src/main.ts` to import `@fontsource/ibm-plex-sans/500.css` and `@fontsource/ibm-plex-sans/600.css` before `./styles.css` and `./styles/nier.css` after `./styles/persona3.css`.

- [ ] **Step 4: Run tests, `vue-tsc`, Vite build, and check `.woff2` bundle**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run build }; if ($LASTEXITCODE -eq 0) { Get-ChildItem dist\assets\*ibm-plex-sans* | Select-Object Name }
```
Expected: All tests PASS (67/67), `vue-tsc` exit 0, `vite build` exit 0, `dist/assets/` contains `ibm-plex-sans-*-(500|600)-normal-*.woff2`.

- [ ] **Step 5: Commit Task 2 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- src/main.ts src/styles/nier.css tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): add NieR YoRHa parchment stylesheet and font wiring" -- src/main.ts src/styles/nier.css tests/design-tokens.test.ts }
```

---

### Task 3: Live Browser Verification (`EN / ID / JA`, `1280x760` & `1020x700`), Pro Review & Windows `.exe` Build

**Files:**
- Inspect/Fix if visual or review check finds issue: `src/styles/nier.css`, `tests/design-tokens.test.ts`
- Build artifacts: `src-tauri/target/release/ds5-connect.exe`, `src-tauri/target/release/bundle/nsis/DS Connect_0.1.0_x64-setup.exe`

- [ ] **Step 1: Verify live browser visuals, light-mode contrast, wrap safety, and cross-theme roundtrips**

Start `npm.cmd run dev -- --port 1427 --strictPort` daemon and dispatch `browser` (`Model: "flash"`) to check:
1. Boot default `Obsidian Studio` preserved.
2. Select `NieR YoRHa` in `Settings -> Appearance` (check `.concept-row.active.just-applied` readability, `data-theme="nier-yorha"`, `data-scheme="light"`, `ibm-plex-sans` HTTP 200 `.woff2` loads, `• Simulator` + active `Settings` tab gap >= 20px, terracotta topbar dot).
3. Inspect `Home` (`1280x760` EN): warm parchment graph grid, sepia DualSense seams + light `.dot-matrix-svg` wing contrast, upright `P1–P4` double-bordered OS chip cards, `#454239` active `Apex Legends` row + rust indicator.
4. Open `ProfileSettingsModal`: warm sepia overlay (zero blur), parchment Calling Card showcase + light curve sparkline, full `#454239` charcoal inversion on checked `SYSTEM` rows, unclipped footer buttons -> Escape.
5. Open `Sticks -> Curve` (`1280x760` EN + `1020x700` ID): verify light parchment `.curve-svg` & `.dish-svg` (`2a`) legibility, single clean track on `DualRangeSlider`, no stray trailing divider on `.telemetry-strip`, and `Reset` + `.vis-footer` cleanly inside `.vis-stage` at `1020x700` ID.
6. Verify `JA` at `1020x700`: crisp upright `Noto Sans JP`, `[JA]` `.theme-quick-btn.just-applied` dark charcoal + cream text readability, all 7 topbar tabs visible in `Settings -> Appearance`.
7. Full roundtrip `NieR YoRHa -> Persona 5 -> Persona 3 -> Obsidian Studio`: zero style bleed in any direction.
Kill dev daemon when finished; fix any browser finding via RED -> GREEN tests + commit.

- [ ] **Step 2: Run fresh Pro Code Reviewer over NieR commits (`2a180ce..HEAD`)**

Dispatch fresh `research` (`Model: "pro"`) reviewer inspecting `git diff 2a180ce..HEAD` against Spec, Plan, and Review Focus. Fix any Critical/Important findings with TDD and re-verify full test suite.

- [ ] **Step 3: Final verification & Windows `.exe` build**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run tauri build }
```
Expected: All tests PASS, `vue-tsc` exit 0, `npm.cmd run tauri build` emits updated `ds5-connect.exe` & `DS Connect_0.1.0_x64-setup.exe`; `M src-tauri/src/profiles.rs` untouched.
