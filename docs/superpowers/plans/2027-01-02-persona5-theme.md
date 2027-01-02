# Persona 5 Extreme Zine Theme Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add an authentic, isolated Persona 5 Extreme Zine selectable theme (`id: "persona5"`) with self-hosted EN/ID/JA Fontsource display typography, while preserving Obsidian Studio as the boot default and leaving all 5 existing Studio themes and backend Rust code untouched.

**Architecture:** Register `"persona5"` as the 6th entry in `THEME_CONCEPTS` inside `src/themes.ts` (keeping `Obsidian Studio` at index `0` and default), bundle `@fontsource/archivo-black`, `@fontsource/barlow-condensed`, and `@fontsource/dela-gothic-one` in `package.json`, and isolate all Extreme Zine polygon cutouts, tilted `P1–P4` collage cards, halftone gradients, and `SYSTEM -> CONFIG` modal rows inside `src/styles/persona5.css` imported after `src/styles.css` in `src/main.ts`.

**Tech Stack:** Vue 3, TypeScript, Vite, Node built-in test runner (`node --test`), `@vue/compiler-sfc`, `@fontsource/{archivo-black,barlow-condensed,dela-gothic-one}`, Playwright browser verification, Tauri CLI.

**Spec:** [2027-01-02-persona5-theme-design.md](file:///d:/Web%20Project/Gamesir%20to%20DS5/ds5-connect/docs/superpowers/specs/2027-01-02-persona5-theme-design.md)

## Global Constraints

- `DEFAULT_DESIGN_PREFS.themeId` MUST remain `"obsidian-studio"` and `THEME_CONCEPTS[0].id` MUST remain `"obsidian-studio"`.
- Zero edits to `src-tauri/src/*.rs` (keep pre-existing uncommitted `M src-tauri/src/profiles.rs` untouched).
- Zero edits to `src/styles.css` rules asserted by `tests/design-tokens.test.ts` (circular base thumb and single glass `.topbar-shell` block).
- Zero style leakage into `"obsidian-studio"`, `"braun-atelier"`, `"nordic-pane"`, `"instrument-mono"`, or `"paper-swiss"`.
- Offline Tauri CSP `default-src 'self'`: zero external CDN URLs, fonts must bundle via `@fontsource/*` `.woff2` assets.
- Budget-PC GPU restraint: zero `backdrop-filter: blur(...)` layers, zero animated SVG filters, and zero idle CSS animation loops under `[data-theme="persona5"]`.
- Multilingual EN / ID / JA compliance: under `[data-theme="persona5"][data-lang="ja"]`, use `"Dela Gothic One"` / `"Noto Sans JP Variable"` upright (`font-style: normal; line-break: strict`) with zero Kanji-distorting italic or text skews.
- All PowerShell verification commands run inside `Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"` using `;` separators and `$LASTEXITCODE`, calling `npm.cmd` and `.\node_modules\.bin\vue-tsc.cmd`.

## Review Focus

1. **Default & Sibling Theme Leakage:** Deselecting `Persona 5` back to `Obsidian Studio` leaves leftover skew/border/shadow or flips `DEFAULT_DESIGN_PREFS.themeId` away from `"obsidian-studio"`. (Pinned in Task 1 & Task 2 + live toggle check in Task 3.)
2. **Import Order & Token Regression:** Importing `./styles/persona5.css` before `./styles.css` or leaving invalid `sliderFill` hex breaks cascade precedence and `tests/design-tokens.test.ts`. (Pinned in Task 1 & Task 2.)
3. **Japanese Kanji/Kana Clipping or Skewing:** Applying aggressive `-8deg` skew or italic styles onto `JA` labels clips glyphs inside `.topbar-tab`, `.slot-game-title`, and `.pawon-check-row`. (Pinned in Task 2 + `JA` browser verification in Task 3.)
4. **Distorted Calibration SVGs:** Inheriting card skew transforms onto `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, or `.ds5-canvas-el` corrupts deadzone and spline visuals. (Pinned in Task 2 + visual inspection in Task 3.)
5. **Tilted Collage Overflow at 1020x700:** Tilted `P1–P4` cards or `4px` hard ink drop shadows trigger `document.documentElement.scrollWidth > window.innerWidth` or slice active card corners inside `.bench` / `.slots-grid-4`. (Pinned in Task 2 CSS layout + programmatic overflow assertions at `1280x760` & `1020x700` in Task 3.)

---

### Task 1: Fontsource Typography Packages, Theme Token Entry & Multilingual Concept Labels

**Files:**
- Modify: `package.json`, `package-lock.json`
- Modify: `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`
- Modify: `src/themes.ts`
- Modify: `src/components/ThemeStudioPanel.vue`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Produces in `src/i18n/locales/{en,id,ja}.ts`: `MessageKey` keys `"studio.concept.persona5.arch"` and `"studio.concept.persona5.tagline"`.
- Produces in `src/themes.ts`: `ThemeId` union member `"persona5"`, optional `archKey?: MessageKey` & `taglineKey?: MessageKey` on `ThemeConcept`, and `"persona5"` entry appended as `THEME_CONCEPTS[5]`.
- Consumes in `src/components/ThemeStudioPanel.vue`: `concept.archKey ? t(concept.archKey) : concept.architectureNote` and `concept.taglineKey ? t(concept.taglineKey) : concept.tagline`.

- [ ] **Step 1: Install self-hosted Fontsource dependencies**

Run in PowerShell:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; npm.cmd install --save @fontsource/archivo-black @fontsource/barlow-condensed @fontsource/dela-gothic-one
```
Expected: exit 0; `package.json` dependencies include `@fontsource/archivo-black`, `@fontsource/barlow-condensed`, `@fontsource/dela-gothic-one`, and inspect `node_modules/@fontsource/*/*.css` to verify exact CSS entry imports (`index.css`, `600.css`, `700.css`, `800.css`).

- [ ] **Step 2: Write failing unit tests in `tests/design-tokens.test.ts` for `"persona5"` tokens, i18n keys, and Studio template binding**

Add imports/checks in `tests/design-tokens.test.ts`:
```ts
import fs from "node:fs";
import path from "node:path";
import { parse, compileTemplate } from "@vue/compiler-sfc";
import { en } from "../src/i18n/locales/en.ts";
import { id } from "../src/i18n/locales/id.ts";
import { ja } from "../src/i18n/locales/ja.ts";

test("persona5 theme concept is registered cleanly without displacing Obsidian Studio default", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "obsidian-studio");
  assert.equal(THEME_CONCEPTS[0]?.id, "obsidian-studio");

  const p5 = THEME_CONCEPTS.find((c) => c.id === "persona5");
  assert.ok(p5, "Expected persona5 entry in THEME_CONCEPTS");
  assert.equal(p5.name, "Persona 5");
  assert.equal(p5.colorScheme, "dark");
  assert.equal(p5.typoVoice, "sans");
  assert.deepEqual(p5.recommended, { layout: "topbar", surface: "elevated", radius: "sharp" });
  assert.equal(p5.tokens.coral, "#e60012");
  assert.equal(p5.tokens.chassis, "#0a0a0c");
  assert.equal(p5.tokens.sliderFill, "#e60012");
  assert.equal(p5.tokens.cardShadow, "4px 4px 0 #000000");

  for (const dict of [en, id, ja]) {
    assert.ok(dict["studio.concept.persona5.arch"]?.trim().length > 0);
    assert.ok(dict["studio.concept.persona5.tagline"]?.trim().length > 0);
  }
});

test("ThemeStudioPanel renders localized optional concept archKey/taglineKey safely and compiles cleanly", () => {
  const relPath = "src/components/ThemeStudioPanel.vue";
  const src = fs.readFileSync(path.join(process.cwd(), relPath), "utf8");
  const { descriptor } = parse(src);
  const compiled = compileTemplate({
    id: "theme-studio-panel-check",
    filename: relPath,
    source: descriptor.template?.content ?? "",
  });
  assert.equal(compiled.errors.length, 0, compiled.errors.join("; "));
  assert.match(src, /concept\.archKey \? t\(concept\.archKey\) : concept\.architectureNote/);
  assert.match(src, /concept\.taglineKey \? t\(concept\.taglineKey\) : concept\.tagline/);
});
```

- [ ] **Step 3: Run tests to verify RED failure**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/design-tokens.test.ts
```
Expected: FAIL — `Expected persona5 entry in THEME_CONCEPTS` and missing i18n keys / `ThemeStudioPanel.vue` assertions.

- [ ] **Step 4: Add localized keys in `src/i18n/locales/{en,id,ja}.ts`, register `persona5` in `src/themes.ts`, and wire fallback keys in `src/components/ThemeStudioPanel.vue`**

1. In `src/i18n/locales/en.ts`, append `"studio.concept.persona5.arch": "Extreme Zine topbar, paper-cut collage"` and `"studio.concept.persona5.tagline": "Stark ink obsidian, phantom crimson slashes, inverted CONFIG plates"`. Mirror idiomatic translations into `id.ts` and `ja.ts` (`id.ts` keys must match `en.ts` `MessageKey` contract).
2. In `src/themes.ts`, import `type { MessageKey } from "./i18n/locales/en.ts";`, add `"persona5"` to `ThemeId`, add optional `archKey?: MessageKey; taglineKey?: MessageKey;` to `ThemeConcept`, and append `"persona5"` to `THEME_CONCEPTS` using the exact color tokens (`#0a0a0c` chassis, static crimson halftone/slash `chassisFx`, `#111115` panel, `#18181f` panel2, `#070709` well, `#ffffff` text, `#d8dce6` text2, `#a1a8b8` muted, `#e60012` coral & sliderFill, `#38bdf8` ice, `#ffe600` ok, `#ff5a1f` warn, `"4px 4px 0 #000000"` cardShadow) and `archKey` / `taglineKey`.
3. In `src/components/ThemeStudioPanel.vue`, render `concept.archKey ? t(concept.archKey) : concept.architectureNote` and `concept.taglineKey ? t(concept.taglineKey) : concept.tagline`.

- [ ] **Step 5: Run all test suites and type-check to verify GREEN**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }
```
Expected: All unit tests PASS, `vue-tsc` exit 0.

- [ ] **Step 6: Commit Task 1 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts src/components/ThemeStudioPanel.vue tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): register persona5 tokens and offline Fontsource fonts" -- package.json package-lock.json src/themes.ts src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts src/components/ThemeStudioPanel.vue tests/design-tokens.test.ts }
```

---

### Task 2: Isolated Extreme Zine Stylesheet (`src/styles/persona5.css`) & Main Entry Wiring

**Files:**
- Create: `src/styles/persona5.css`
- Modify: `src/main.ts`
- Test: `tests/design-tokens.test.ts`

**Interfaces:**
- Consumes from `src/themes.ts`: `root.dataset.theme === "persona5"`, `data-layout`, `data-surface`, `data-radius`, `data-motion`, `data-typo`, `--coral`, `--ice`, `--panel`, `--well`.
- Consumes from `src/styles.css` & components: `.topbar-shell`, `.topbar-tab`, `.topbar-chip`, `.theme-quick-btn`, `.bench`, `.ctrl-card`, `.strip-block`, `.seg-group`, `.seg-btn`, `.btn`, `.btn-primary`, `.btn-accent`, `.curve-cards`, `.curve-card`, `.curve-top`, `.curve-hud-pill`, `.vis-top`, `.dot-scope-wing`, `.wing-title-btn`, `.home-center-headline`, `.slots-dock-section`, `.slots-grid-4`, `.slot-card`, `.slot-id-label`, `.slot-state-txt`, `.slot-game-row`, `.pawon-backdrop`, `.pawon-modal`, `.pawon-left`, `.pawon-right`, `.pawon-art-banner`, `.pawon-title`, `.pawon-stat-cell`, `.pawon-check-row`, `.pawon-footer`, `.concept-row`, `.tel-cell`, `input[type="range"]`.
- Preserves upright geometric diagrams (`transform: none`): `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, `.ds5-canvas-el`.

- [ ] **Step 1: Write failing tests in `tests/design-tokens.test.ts` guarding import order, strict `[data-theme="persona5"]` isolation, JA typography safety, and geometry-first SVGs**

Add tests in `tests/design-tokens.test.ts`:
```ts
test("main.ts loads Persona 5 Fontsource fonts and imports persona5.css after styles.css", () => {
  const mainSrc = fs.readFileSync(path.join(process.cwd(), "src/main.ts"), "utf8");
  assert.match(mainSrc, /@fontsource\/archivo-black/);
  assert.match(mainSrc, /@fontsource\/barlow-condensed\/700\.css/);
  assert.match(mainSrc, /@fontsource\/dela-gothic-one/);
  const baseIdx = mainSrc.indexOf('import "./styles.css"');
  const p5Idx = mainSrc.indexOf('import "./styles/persona5.css"');
  assert.ok(baseIdx !== -1 && p5Idx > baseIdx, "persona5.css must import strictly after styles.css");
});

test("persona5.css scopes rules strictly, guards JA typography, avoids blur, and keeps plot SVGs unskewed", () => {
  const p5CssPath = path.join(process.cwd(), "src/styles/persona5.css");
  const css = fs.readFileSync(p5CssPath, "utf8");

  assert.match(css, /:root\[data-theme="persona5"\]/);
  assert.match(css, /:root\[data-theme="persona5"\]\[data-lang="ja"\][\s\S]*Dela Gothic One/);
  assert.match(css, /:root\[data-theme="persona5"\]\[data-lang="ja"\][\s\S]*font-style:\s*normal/);
  assert.match(css, /backdrop-filter:\s*none/);

  // Every calibration plot SVG/Canvas selector must stay geometry-protected (transform: none)
  for (const sel of [
    ".curve-svg", ".dish-svg", ".dot-matrix-svg", ".pawon-spark-svg", ".wheel-svg",
    ".scope-svg", ".vel-svg", ".cal-radar", ".bz-svg", ".gauge-svg",
    ".gimbal-svg", ".wave-svg", ".mod-chart", ".hero-ds5-svg", ".ds5-canvas-el",
  ]) {
    assert.ok(css.includes(sel), `Expected geometry protection rule for ${sel}`);
  }

  // Flatten @media wrappers cleanly, then verify every CSS rule selector starts under :root[data-theme="persona5"]
  const stripped = css
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/@media\s*[^{]+\{/g, "");
  const ruleHeaders = [...stripped.matchAll(/(?:^|\})\s*([^{}@]+)\{/g)].map((m) => m[1].trim()).filter(Boolean);
  assert.ok(ruleHeaders.length > 10, "Expected substantive Persona 5 selector rules");
  for (const header of ruleHeaders) {
    assert.match(
      header,
      /:root\[data-theme="persona5"\]/,
      `Unscoped selector leaks outside Persona 5 theme: ${header}`,
    );
  }
});
```

- [ ] **Step 2: Run test to verify RED failure**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/design-tokens.test.ts
```
Expected: FAIL — `ENOENT` on `src/styles/persona5.css` / missing imports in `src/main.ts`.

- [ ] **Step 3: Author `src/styles/persona5.css` and wire fonts + stylesheet into `src/main.ts`**

1. Create `src/styles/persona5.css` following Sections 3.1, 3.2, and 4.1–4.5 of the spec cleanly:
   - Scope **every** selector to `:root[data-theme="persona5"]` (and optional reduced-motion media query wrapping `:root[data-theme="persona5"]`).
   - Implement surface/radius hooks (`data-radius="sharp|precision|soft"` -> `2px/2px/1px`, `6px/4px/2px`, `10px/7px/4px`; `data-surface="matte|elevated|glass"` -> flat vs `--p5-shadow-blk: 4px 4px 0 #000000` / `--p5-shadow-red: 4px 4px 0 var(--p5-red)` / `--p5-modal-shadow: 8px 8px 0 #000000`; `glass` sets translucent halftone obsidian surface + explicit `backdrop-filter: none; -webkit-backdrop-filter: none;`).
   - Implement font voices (`data-typo="sans"` activates `--p5-display` & `--p5-condensed`; `data-typo="mono"` keeps `var(--mono)`; `[data-lang="ja"]` uses `"Dela Gothic One"` upright headers, `font-style: normal`, `line-break: strict`, and neutralizes inner label skews).
   - Style Topbar tabs (`clip-path: polygon(...)`, white paper active inversion with CSS polygon yellow `★` pseudo pip), Home 3-column stage (wing comic frames + skewed `.wing-title-btn` plaques with counter-skewed Latin spans), tilted `P1–P4` collage cards (`rotate(-1.1deg)` / `1.0deg` / `-0.9deg` / `1.15deg`) with active card snapping upright (`rotate(0deg) translateY(-2px)`) + `#ffe600` yellow `★` crest + safe dock padding & `.bench { overflow-y: auto; overflow-x: hidden; }` preventing clipping and horizontal scrollbars.
   - Style `ProfileSettingsModal` (`SYSTEM -> CONFIG` inverted `.pawon-check-row` plates, calling-card left showcase, sharp halftone backdrop, crimson `Save & Apply`), curve/workbench chrome cards, notched rectangular range slider track & parallelogram thumb, and keep `.curve-svg`, `.dish-svg`, `.dot-matrix-svg`, `.pawon-spark-svg`, `.wheel-svg`, `.scope-svg`, `.vel-svg`, `.cal-radar`, `.bz-svg`, `.gauge-svg`, `.gimbal-svg`, `.wave-svg`, `.mod-chart`, `.hero-ds5-svg`, `.ds5-canvas-el` explicitly `transform: none`.
   - Respect `[data-motion="reduced"]` & `@media (prefers-reduced-motion: reduce)` (`transition-duration: 0ms !important` or `transition: none`).
2. Update `src/main.ts` to import `@fontsource/archivo-black`, `@fontsource/barlow-condensed/600.css`, `@fontsource/barlow-condensed/700.css`, `@fontsource/barlow-condensed/800.css`, `@fontsource/dela-gothic-one` (using exact installed CSS entry paths verified in Task 1 Step 1) before `./styles.css`, and import `./styles/persona5.css` cleanly right after `./styles.css`.

- [ ] **Step 4: Run full frontend test suite + `vue-tsc` + `vite build` + inspect bundled `.woff2` font files**

Run:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run build }; if ($LASTEXITCODE -eq 0) { Get-ChildItem dist\assets\*.woff2 | Select-Object Name }
```
Expected: All unit tests PASS, `vue-tsc` exit 0, `vite build` exit 0, and `dist/assets/` lists `.woff2` files for `archivo-black`, `barlow-condensed`, and `dela-gothic-one`.

- [ ] **Step 5: Commit Task 2 cleanly**

```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; git add -- src/main.ts src/styles/persona5.css tests/design-tokens.test.ts; if ($LASTEXITCODE -eq 0) { git commit -m "feat(theme): add Extreme Zine Persona 5 stylesheet and font wiring" -- src/main.ts src/styles/persona5.css tests/design-tokens.test.ts }
```

---

### Task 3: End-to-End Browser Verification (`EN / ID / JA`), Pro Whole-Branch Review & Windows `.exe` Build

**Files:**
- Inspect/Fix if visual audit reveals clipping or contrast defect: `src/styles/persona5.css`
- Verify build outputs: `src-tauri/target/release/bundle/nsis/DS Connect_0.1.0_x64-setup.exe`

**Interfaces:**
- Uses Vite preview/dev server + Playwright `browser` subagent at `1280x760` and `1020x700` across `EN`, `ID`, and `JA`.

- [ ] **Step 1: Verify visual rendering & DOM invariants in live browser across themes, viewports & locales**

Start `npm.cmd run dev -- --port 1420` daemon and dispatch `browser` subagent to check:
1. Boot default renders `"Obsidian Studio"` (`data-theme="obsidian-studio"`).
2. Switch to `"Persona 5"` in `Settings -> Appearance`.
3. Verify at `1280x760` and `1020x700` across `EN`, `ID`, and `JA`:
   - `Home` renders tilted `P1–P4` cards with upright `★` active card, un-skewed wing scopes & hero DualSense.
   - Open active slot modal (`ProfileSettingsModal`): crisp halftone backdrop, Calling-Card left banner, `SYSTEM -> CONFIG` inverted white/black rows, crimson CTA.
   - `Sticks -> Curve`: accurate un-skewed `.curve-svg` & `.dish-svg` inside zine frames.
   - Programmatically assert `document.documentElement.scrollWidth <= window.innerWidth` (`0px` horizontal overflow) and verify loaded Fontsource families via `document.fonts`.
4. Switch back to `"Obsidian Studio"` and verify clean return to neutral graphite with zero skew/shadow leaks.
Kill the background dev server when done. Fix any layout clipping or typography issues in `src/styles/persona5.css` and re-run `node --test tests/*.test.ts`.

- [ ] **Step 2: Run fresh Pro Code Reviewer over `ce83443..HEAD`**

Dispatch a fresh `research` subagent (`Model: "inherit"`) to audit `git diff ce83443..HEAD`, CSS specificity/isolation, `tests/design-tokens.test.ts` edge cases, and JA legibility. Fix any Critical/Important findings and re-run tests (`node --test tests/*.test.ts`, `vue-tsc`, `npm.cmd run build`).

- [ ] **Step 3: Final verification & Tauri desktop `.exe` build**

Run final verification and build:
```powershell
Set-Location "d:\Web Project\Gamesir to DS5\ds5-connect"; node --test tests/*.test.ts; if ($LASTEXITCODE -eq 0) { .\node_modules\.bin\vue-tsc.cmd --noEmit }; if ($LASTEXITCODE -eq 0) { npm.cmd run tauri build }
```
Expected: All frontend tests PASS, `vue-tsc` exit 0, `npm.cmd run tauri build` produces updated `ds5-connect.exe` and `DS Connect_0.1.0_x64-setup.exe`. Confirm pre-existing `M src-tauri/src/profiles.rs` was not staged or modified by our commits (`git status --short`).
