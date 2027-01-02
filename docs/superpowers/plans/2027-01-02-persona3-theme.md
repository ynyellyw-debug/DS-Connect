# Persona 3 Reload Hydro-Kinetic Shard Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add an authentic, strictly isolated Persona 3 Reload (*Hydro-Kinetic Shard*) selectable theme (`id: "persona3"`) with self-hosted `@fontsource/chakra-petch` Latin display type, while keeping Obsidian Studio as boot default and leaving all 6 existing themes (`obsidian-studio` through `persona5`) and Rust backend untouched.

**Architecture:** Append `"persona3"` as `THEME_CONCEPTS[6]` in `src/themes.ts` (preserving `"obsidian-studio"` at index `0` and `DEFAULT_DESIGN_PREFS.themeId`), install `@fontsource/chakra-petch` (`600.css`, `700.css`) in `package.json` imported before `./styles.css` in `src/main.ts`, and isolate every Abyss Navy / Electric Cyan / Neon Magenta shard style cleanly under `:root[data-theme="persona3"]` inside `src/styles/persona3.css` imported after `src/styles/persona5.css`.

**Tech Stack:** Vue 3, TypeScript, Vite, Node built-in test runner (`node --test`), `@vue/compiler-sfc`, `@fontsource/chakra-petch`, Playwright browser verification, Tauri CLI.

**Spec:** [2027-01-02-persona3-theme-design.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-02-persona3-theme-design.md)

## Global Constraints

- `DEFAULT_DESIGN_PREFS.themeId` MUST remain `"obsidian-studio"` and `THEME_CONCEPTS[0].id` MUST remain `"obsidian-studio"`.
- Zero edits to `src-tauri/src/*.rs` (keep pre-existing uncommitted `M src-tauri/src/profiles.rs` untouched).
- Zero edits to `src/styles.css` or `src/styles/persona5.css`.
- Zero style leakage into any sibling theme (`obsidian-studio`, `braun-atelier`, `nordic-pane`, `instrument-mono`, `paper-swiss`, `persona5`).
- Strict offline Tauri CSP `default-src 'self'`: fonts must bundle into `dist/assets/*.woff2` via `@fontsource/chakra-petch`.
- Budget-PC GPU restraint: explicit `backdrop-filter: none` across shell, cards, modal backdrop, `.pawon-float-pill`, and `.monogram-chip`; static gradients only, zero idle keyframes.
- Multilingual EN / ID / JA compliance: `[data-theme="persona3"][data-lang="ja"]` uses upright `"Noto Sans JP Variable"` (`font-style: normal; line-break: strict; text-shadow: none; font-synthesis-weight: none`), zero skewed Kanji/Kana.
- Outer shadowed cards keep `clip-path: none` so cobalt drop shadows (`4px 4px 0 #004e98` / `7px 7px 0 #004e98`) render unclipped; `clip-path` is restricted to inner plaques (`.topbar-tab`, `.pawon-art-banner`, micro active pips).
- All PowerShell verification commands run inside `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"` using `;` separators and `$LASTEXITCODE`, calling `npm.cmd` and `.\node_modules\.bin\vue-tsc.cmd`.

## Review Focus

1. **Inline Style Priority Loss in `themes.ts`:** Without `!important` on `[data-radius="..."]` and `[data-surface="glass"]` custom properties and `.topbar-theme-chip .theme-dot`, `applyDesignPrefsToRoot()` and inline `<span style="background: var(--coral)">` silently override Persona 3 corners, translucency, and the yellow/magenta switcher dot. (Pinned in Task 2 tests & Step 3 browser check.)
2. **`DualRangeSlider.vue` Hover Specificity & Track Bleed:** Vue scoped `.slider-track:hover .track-fill[data-v-xxx]` `(0,4,0)` and `.thumb-input::-webkit-slider-runnable-track` can clash with unguarded range selectors. (Pinned in Task 2 tests via `:not(.thumb-input)` and `.slider-track:hover .track-fill` specificity + live Sticks check in Task 3.)
3. **Japanese Kanji Distortion & `1020x700` Compact Topbar Pinched Tabs:** Unclamped `.topbar-profile-chip` or missing JA font resets can pinch `"ライトバー"` / `"設定"` or smear Kanji at `1020x700`. (Pinned in Task 2 tests + live `JA` `1020x700` screenshot check in Task 3.)
4. **Distorted Calibration Plots or Boxed Telemetry Dividers:** Inheriting skews onto the 15 calibration SVG/Canvas elements or boxing `.strip-block`/`.tel-cell`/`.sig-card` without padding ruins calibration UX. (Pinned in Task 2 tests.)
5. **Cross-Theme & `.just-applied` Contrast Washout:** Clicking `.concept-row.just-applied` or `.theme-quick-btn.just-applied`, or switching `Persona 3 -> Persona 5 -> Obsidian Studio`, must leave zero black-on-black text or leftover shard shadows. (Pinned in Task 2 tests + browser roundtrip in Task 3.)

---

### Task 1: Self-Hosted Chakra Petch Package, Persona 3 Tokens & Localization

**Files:**
- Modify: `package.json`, `package-lock.json`
- Modify: `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`
- Modify: `src/themes.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Produces in `src/i18n/locales/{en,id,ja}.ts`: `MessageKey` entries `"studio.concept.persona3.arch"` and `"studio.concept.persona3.tagline"`.
- Produces in `src/themes.ts`: `ThemeId` member `"persona3"`, `THEME_CONCEPTS[6]` with `id: "persona3"`, `name: "Persona 3"`, `coral: "#00e5ff"`, `ice: "#ff477e"`, `ok: "#2ce6ff"`, `warn: "#f0c420"`, `sliderFill: "#00e5ff"`, `cardShadow: "4px 4px 0 #004e98"`.

- [ ] **Step 1: Install `@fontsource/chakra-petch`**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npm.cmd install --save @fontsource/chakra-petch
```
Expected: exit 0; `package.json` dependencies include `@fontsource/chakra-petch`.

- [ ] **Step 2: Write failing unit test in `tests/design-tokens.test.ts` for Persona 3 registration & i18n keys**

Append to `tests/design-tokens.test.ts`:
```ts
test("persona3 theme concept is registered as 7th entry without displacing Obsidian Studio or Persona 5", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "obsidian-studio");
  assert.equal(THEME_CONCEPTS[0]?.id, "obsidian-studio");

  const p3 = THEME_CONCEPTS.find((c) => c.id === "persona3");
  assert.ok(p3, "Expected persona3 entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[6]?.id, "persona3");
  assert.equal(p3.name, "Persona 3");
  assert.equal(p3.colorScheme, "dark");
  assert.equal(p3.typoVoice, "sans");
  assert.deepEqual(p3.recommended, { layout: "topbar", surface: "elevated", radius: "sharp" });
  assert.equal(p3.tokens.chassis, "#061124");
  assert.equal(p3.tokens.coral, "#00e5ff");
  assert.equal(p3.tokens.ice, "#ff477e");
  assert.equal(p3.tokens.ok, "#2ce6ff");
  assert.equal(p3.tokens.warn, "#f0c420");
  assert.equal(p3.tokens.sliderFill, "#00e5ff");
  assert.equal(p3.tokens.cardShadow, "4px 4px 0 #004e98");

  for (const dict of [en, id, ja]) {
    assert.ok(dict["studio.concept.persona3.arch"]?.trim().length > 0);
    assert.ok(dict["studio.concept.persona3.tagline"]?.trim().length > 0);
  }
});
```

- [ ] **Step 3: Run test to verify RED failure**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/design-tokens.test.ts
```
Expected: FAIL — `Expected persona3 entry in THEME_CONCEPTS`.

- [ ] **Step 4: Add localized strings (`en.ts`, `id.ts`, `ja.ts`) and register `"persona3"` in `src/themes.ts`**

1. Append `"studio.concept.persona3.arch"` and `"studio.concept.persona3.tagline"` across `en.ts`, `id.ts`, and `ja.ts` (`en.ts`: `"Hydro-kinetic shard topbar, midnight abyss"` / `"Deep abyss navy, electric cyan refraction, P3 Reload CONFIG plates"`; idiomatic equivalents in `id.ts` & `ja.ts`).
2. Update `ThemeId` union and append `{ id: "persona3", name: "Persona 3", ... }` as `THEME_CONCEPTS[6]` in `src/themes.ts` using all exact token hexes & static cerulean beam/dot `chassisFx` / `benchFx` values from Spec Section 3.1.

- [ ] **Step 5: Run full test suite and typecheck to verify GREEN**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }
```
Expected: All tests PASS (61/61), `vue-tsc` exit 0.

- [ ] **Step 6: Commit Task 1 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): register persona3 Reload tokens and Chakra Petch font" -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts tests/design-tokens.test.ts }
```

---

### Task 2: Isolated Hydro-Kinetic Shard Stylesheet (`src/styles/persona3.css`) & Main Entry Wiring

**Files:**
- Create: `src/styles/persona3.css`
- Modify: `src/main.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Consumes from `src/themes.ts`: `data-theme="persona3"`, `data-layout`, `data-surface`, `data-radius`, `data-motion`, `data-typo`, `data-lang`, `--coral`, `--ice`, `--panel`, `--well`.
- Preserves upright geometric diagrams (`transform: none`): `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, `.ds5-canvas-el`.

- [ ] **Step 1: Write failing unit tests in `tests/design-tokens.test.ts` for `main.ts` imports and `persona3.css` invariants**

Append to `tests/design-tokens.test.ts`:
```ts
test("main.ts loads Chakra Petch 600/700 fonts and imports persona3.css after styles.css", () => {
  const mainSrc = fs.readFileSync(path.join(rootDir, "src/main.ts"), "utf8");
  assert.match(mainSrc, /@fontsource\/chakra-petch\/600\.css/);
  assert.match(mainSrc, /@fontsource\/chakra-petch\/700\.css/);
  const baseIdx = mainSrc.indexOf('import "./styles.css"');
  const p5Idx = mainSrc.indexOf('import "./styles/persona5.css"');
  const p3Idx = mainSrc.indexOf('import "./styles/persona3.css"');
  assert.ok(baseIdx !== -1 && p5Idx > baseIdx && p3Idx > p5Idx, "persona3.css must import after styles.css & persona5.css");
});

test("persona3.css isolates selectors strictly, enforces important surface/radius/DualRangeSlider, guards JA & compact topbar, disables blur, and keeps SVGs upright", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/persona3.css"), "utf8");

  assert.match(css, /:root\[data-theme="persona3"\]\[data-radius="sharp"\][\s\S]*--radius-frame:\s*1px\s*!important/);
  assert.match(css, /:root\[data-theme="persona3"\]\[data-surface="glass"\][\s\S]*--panel:\s*rgba\([^)]+\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+input\[type="range"\]:not\(\.thumb-input\)::-webkit-slider-runnable-track/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track[\s\S]*border:\s*none/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+:is\(\.slider-track,\s*\.slider-track:hover,\s*\.slider-track:focus-within\)\s+\.track-fill[\s\S]*background:\s*var\(--p3-cyan\)/);
  assert.doesNotMatch(css, /:is\([^)]*(?:\.strip-block|\.tel-cell|\.sig-card)[^)]*\)\s*\{[^}]*box-shadow:\s*var\(--p3-shadow-shard\)/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.topbar-theme-chip\s+\.theme-dot[\s\S]*background:\s*var\(--p3-magenta\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+:is\(\.pawon-float-pill,\s*\.monogram-chip\)[\s\S]*backdrop-filter:\s*none/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+:is\([^)]*\.theme-quick-btn[^)]*\)\.just-applied[\s\S]*background:\s*var\(--p3-navy-deep\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.concept-row\.just-applied[\s\S]*background:\s*var\(--p3-paper\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.slot-game-row\.current\s+\.status-dot\.ok[\s\S]*background:\s*#d91b4c/);
  assert.match(css, /:root\[data-theme="persona3"\]\[data-lang="ja"\][\s\S]*font-style:\s*normal[\s\S]*line-break:\s*strict[\s\S]*font-synthesis-weight:\s*none[\s\S]*text-shadow:\s*none/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.home-center-stage[\s\S]*min-width:\s*0/);
  assert.match(css, /@media\s*\(max-width:\s*1140px\)[\s\S]*\.topbar-profile-chip[\s\S]*max-width:\s*132px/);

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
  assert.ok(ruleHeaders.length > 10, "Expected substantive Persona 3 selector rules");
  for (const header of ruleHeaders) {
    for (const part of splitTopLevelCommas(header)) {
      assert.match(
        part,
        /^:root\[data-theme="persona3"\]/,
        `Unscoped selector leaks outside Persona 3 theme: ${part}`,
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
Expected: FAIL — missing Chakra Petch imports in `src/main.ts` and `ENOENT src/styles/persona3.css`.

- [ ] **Step 3: Author `src/styles/persona3.css` and update `src/main.ts`**

1. Create `src/styles/persona3.css` implementing every requirement from Spec Sections 3–4 cleanly (`:root[data-theme="persona3"]` prefix on every rule, chamfered blade topbar tabs with `#ff2b5e` active diamond pip & crisp `#050d1c`-on-`#ffffff` contrast, upright cobalt-shadowed `P1–P4` shard dock, `Home` Tartarus wings with skewed `.wing-title-btn`, `ProfileSettingsModal` white+cyan+magenta `CONFIG` rows with zero blur, clean `.strip-block`/`.tel-cell`/`.sig-card` dividers, `DualRangeSlider` single-track cyan bars with hover specificity `(0,5,0)`, upright 15 diagrams, JA legibility, `<=1140px` compact topbar fit, and `data-motion="reduced"` guard).
2. Update `src/main.ts` to import `@fontsource/chakra-petch/600.css` and `@fontsource/chakra-petch/700.css` before `./styles.css`, and `./styles/persona3.css` right after `./styles/persona5.css`.

- [ ] **Step 4: Run full unit test suite, `vue-tsc`, Vite build, and check `.woff2` output**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run build }; if ($LASTEXITCODE -eq 0) { Get-ChildItem dist\assets\*chakra* | Select-Object Name }
```
Expected: All tests PASS (63/63), `vue-tsc` exit 0, `vite build` exit 0, `dist/assets/` includes `chakra-petch-*-(600|700)-normal-*.woff2`.

- [ ] **Step 5: Commit Task 2 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- src/main.ts src/styles/persona3.css tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): add Persona 3 Hydro-Kinetic Shard CSS and Chakra Petch wiring" -- src/main.ts src/styles/persona3.css tests/design-tokens.test.ts }
```

---

### Task 3: Live Browser Verification (`EN / ID / JA`, `1280x760` & `1020x700`), Pro Review & Windows `.exe` Build

**Files:**
- Inspect/Fix if visual/review check spots issue: `src/styles/persona3.css`, `tests/design-tokens.test.ts`
- Build output: `src-tauri/target/release/ds5-connect.exe`, `src-tauri/target/release/bundle/nsis/DS Connect_0.1.0_x64-setup.exe`

- [ ] **Step 1: Verify live browser visuals & DOM invariants across viewports, languages, and theme transitions**

Start `npm.cmd run dev -- --port 1426 --strictPort` daemon and dispatch `browser` subagent (`Model: "flash"`) to check:
1. Boot default renders `Obsidian Studio` (`data-theme="obsidian-studio"`).
2. Switch to `Persona 3` in `Settings -> Appearance` (check `.concept-row.active.just-applied` crisp readability & `data-theme="persona3"`, `data-surface="elevated"`, `data-radius="sharp"`).
3. Inspect `Home` (`1280x760` EN): chamfered cyan wings + upright aligned `P1–P4` cards with cobalt shadows + `Apex Legends` active row white inversion + `#d91b4c` crimson dot, `.dot-matrix-svg` upright.
4. Open `ProfileSettingsModal` (`1280x760` EN): midnight navy/cerulean modal, white+cyan+magenta `CONFIG` rows, crisp cyan sliders, cyan `Save & Apply`. Press `Escape`.
5. Inspect `Sticks -> Curve` (`1280x760` EN): `DualRangeSlider` single clean cyan bar (zero double box track!), straight `.curve-svg` & `.dish-svg`, single-line divider telemetry strip inside `.oled-stage`.
6. Resize to `1020x700` across `ID` and `JA`: check `[JA]` `.theme-quick-btn.just-applied` high-contrast cyan on deep navy, `P1 を使用中` crisp `Noto Sans JP` upright without faux-bold smear, all 7 JA tabs (`ホーム ... 設定`) visible at `1020x700`, zero horizontal overflow on Home/Modal/Settings.
7. Switch cleanly `Persona 3 -> Persona 5 -> Obsidian Studio` at `1280x760`: confirm zero leakage in either direction.
Kill the dev server daemon when done; fix any visual finding via RED -> GREEN tests + commit.

- [ ] **Step 2: Run fresh Pro Code Reviewer over Persona 3 commits (`afc9e2a..HEAD`)**

Dispatch fresh `research` (`Model: "pro"`) reviewer inspecting `git diff afc9e2a..HEAD` against spec, plan, and Review Focus. Fix any Critical/Important findings with TDD and re-verify full suite (`node --test tests/*.test.ts`, `vue-tsc --noEmit`).

- [ ] **Step 3: Final verification & Tauri desktop `.exe` build**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run tauri build }
```
Expected: All tests PASS, `vue-tsc` exit 0, `npm.cmd run tauri build` emits updated `ds5-connect.exe` and `DS Connect_0.1.0_x64-setup.exe`. Confirm pre-existing `M src-tauri/src/profiles.rs` remains untouched.
