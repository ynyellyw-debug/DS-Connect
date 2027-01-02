import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { parse, compileTemplate } from "@vue/compiler-sfc";
import { en } from "../src/i18n/locales/en.ts";
import { id } from "../src/i18n/locales/id.ts";
import { ja } from "../src/i18n/locales/ja.ts";
import {
  DEFAULT_DESIGN_PREFS,
  THEME_CONCEPTS,
  applyDesignPrefsToRoot,
  findThemeConcept,
  loadDesignPrefs,
} from "../src/themes.ts";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, "..");

function setupDomMock(stored = null) {
  const props = new Map();
  const dataset = {};
  let lang = "en";
  const storage = new Map();
  if (stored !== null) {
    storage.set("ds5_connect_design_prefs_v2", stored);
  }
  globalThis.window = {
    localStorage: {
      getItem: (k) => storage.get(k) ?? null,
      setItem: (k, v) => storage.set(k, v),
    },
  };
  globalThis.document = {
    documentElement: {
      dataset,
      style: {
        colorScheme: "dark",
        setProperty: (k, v) => props.set(k, v),
      },
      set lang(v) {
        lang = v;
      },
      get lang() {
        return lang;
      },
    },
  };
  return { props, dataset };
}

test("DEFAULT_DESIGN_PREFS defaults to NERV MAGI with auto typography and migrates removed/legacy presets", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "evangelion-magi");
  assert.equal(DEFAULT_DESIGN_PREFS.typographyVoice, "auto");
  assert.deepEqual(
    THEME_CONCEPTS.map((c) => c.id),
    ["persona5", "persona3", "nier-yorha", "evangelion-magi", "zzz-hdd"],
  );
  assert.equal(findThemeConcept("obsidian-studio" as never).id, "evangelion-magi");

  for (const retired of [
    "obsidian-studio",
    "braun-atelier",
    "nordic-pane",
    "instrument-mono",
    "paper-swiss",
    "carbon-edge",
  ]) {
    setupDomMock(
      JSON.stringify({
        themeId: retired,
        layout: "console",
        surface: "matte",
        radius: "precision",
        motion: "smooth",
        customAccent: null,
      }),
    );
    const loaded = loadDesignPrefs();
    assert.equal(loaded.themeId, "evangelion-magi", `Retired preset ${retired} should migrate to NERV MAGI`);
    assert.equal(loaded.typographyVoice, "auto");
  }
});

test("THEME_CONCEPTS expose distinct text-2 and sliderFill tokens and apply typography override", () => {
  for (const theme of THEME_CONCEPTS) {
    assert.ok(theme.tokens.text2, `${theme.id} missing tokens.text2`);
    assert.match(theme.tokens.sliderFill ?? "", /^#[0-9a-fA-F]{6}$/, `${theme.id} missing hex tokens.sliderFill`);
  }
  const { props, dataset } = setupDomMock();
  applyDesignPrefsToRoot({
    ...DEFAULT_DESIGN_PREFS,
    themeId: "evangelion-magi",
    typographyVoice: "mono",
  });
  assert.equal(dataset.typo, "mono");
  assert.ok(props.get("--text-2"));
  assert.ok(props.get("--slider-fill"));
});

test("styles.css defines topbar shell, status-dot, circular thumbs, CJK strict rules, and no fixed sidebar grid", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles.css"), "utf8");
  assert.match(css, /Geist Variable/);
  assert.match(css, /JetBrains Mono Variable/);
  assert.match(css, /:root\[data-lang="ja"\]/);
  assert.match(css, /line-break:\s*strict/);
  assert.match(css, /Noto Sans JP Variable/);
  assert.match(css, /\.topbar-shell\s*\{/);
  assert.match(css, /\.topbar-tab\.active/);
  assert.match(css, /\.status-dot\s*\{/);
  assert.match(css, /input\[type="range"\]::-webkit-slider-thumb[\s\S]*border-radius:\s*50%/);
  assert.doesNotMatch(css, /grid-template-columns:\s*252px\s+minmax/);
  assert.match(css, /\.ctrl-card\s*\{/);
  assert.match(css, /\.switch-pill/);
  assert.equal(
    (css.match(/:root\[data-surface="glass"\]\s+\.topbar-shell/g) ?? []).length,
    1,
    "glass surface rule must not be duplicated",
  );
  assert.doesNotMatch(css, /\.rail-btn\b|\.mini-ds5-dock\b|\.hw-unit\b|\.profile-dock\b/);
  assert.doesNotMatch(css, /:root\[data-layout="topbar"\]\s+\.bench\b[^}]*?border-radius:/);
  assert.match(css, /input\[type="range"\]::-webkit-slider-runnable-track[\s\S]*?--slider-pct/);
});

test("DualRangeSlider.vue uses neutral slider fill and circular spherical thumbs", () => {
  const sfc = fs.readFileSync(path.join(rootDir, "src/components/DualRangeSlider.vue"), "utf8");
  assert.match(sfc, /var\(--slider-fill/);
  assert.match(sfc, /::-webkit-slider-thumb[\s\S]*border-radius:\s*50%/);
});

test("persona5 theme concept is registered cleanly as 1st iconic entry with NERV MAGI default", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "evangelion-magi");

  const p5 = THEME_CONCEPTS.find((c) => c.id === "persona5");
  assert.ok(p5, "Expected persona5 entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[0]?.id, "persona5");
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
  const src = fs.readFileSync(path.join(rootDir, relPath), "utf8");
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

function splitTopLevelCommas(selectorList: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < selectorList.length; i++) {
    const ch = selectorList[i];
    if (ch === "(" || ch === "[") depth++;
    else if (ch === ")" || ch === "]") depth = Math.max(0, depth - 1);
    else if (ch === "," && depth === 0) {
      out.push(selectorList.slice(start, i).trim());
      start = i + 1;
    }
  }
  const tail = selectorList.slice(start).trim();
  if (tail) out.push(tail);
  return out;
}

test("main.ts loads Persona 5 Fontsource fonts and imports persona5.css after styles.css", () => {
  const mainSrc = fs.readFileSync(path.join(rootDir, "src/main.ts"), "utf8");
  assert.match(mainSrc, /@fontsource\/archivo-black/);
  assert.match(mainSrc, /@fontsource\/barlow-condensed\/600\.css/);
  assert.match(mainSrc, /@fontsource\/barlow-condensed\/700\.css/);
  assert.match(mainSrc, /@fontsource\/barlow-condensed\/800\.css/);
  assert.match(mainSrc, /@fontsource\/dela-gothic-one/);
  const baseIdx = mainSrc.indexOf('import "./styles.css"');
  const p5Idx = mainSrc.indexOf('import "./styles/persona5.css"');
  assert.ok(baseIdx !== -1 && p5Idx > baseIdx, "persona5.css must import strictly after styles.css");
});

test("persona5.css scopes every selector strictly, guards JA typography, avoids blur, and keeps plot SVGs unskewed", () => {
  const p5CssPath = path.join(rootDir, "src/styles/persona5.css");
  const css = fs.readFileSync(p5CssPath, "utf8");

  assert.match(css, /:root\[data-theme="persona5"\]/);
  assert.match(css, /:root\[data-theme="persona5"\]\[data-lang="ja"\][\s\S]*Dela Gothic One/);
  assert.match(css, /:root\[data-theme="persona5"\]\[data-lang="ja"\][\s\S]*font-style:\s*normal/);
  assert.match(css, /backdrop-filter:\s*none/);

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
  assert.ok(ruleHeaders.length > 10, "Expected substantive Persona 5 selector rules");
  for (const header of ruleHeaders) {
    for (const part of splitTopLevelCommas(header)) {
      assert.match(
        part,
        /^:root\[data-theme="persona5"\]/,
        `Unscoped selector leaks outside Persona 5 theme: ${part}`,
      );
    }
  }
});

test("persona5.css fixes just-applied white/yellow contrast, JA kanji title shadow, active dot, and compact topbar fit", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/persona5.css"), "utf8");
  assert.match(css, /:root\[data-theme="persona5"\]\s+:is\([^)]*\.theme-quick-btn[^)]*\)\.just-applied[\s\S]*background:\s*var\(--p5-ink\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+\.concept-row\.just-applied[\s\S]*background:\s*var\(--p5-paper\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+\.slot-game-row\.current\s+\.status-dot\.ok[\s\S]*background:\s*var\(--p5-red\)/);
  assert.match(css, /:root\[data-theme="persona5"\]\[data-lang="ja"\][\s\S]*font-weight:\s*400[\s\S]*font-synthesis-weight:\s*none[\s\S]*text-shadow:\s*none/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+\.home-center-stage[\s\S]*min-width:\s*0/);
  assert.match(css, /@media\s*\(max-width:\s*1140px\)[\s\S]*\.topbar-profile-chip[\s\S]*max-width:\s*132px/);
});

test("persona5.css Pro review fixes: important radius/glass tokens, DualRangeSlider track, nested strips, yellow theme dot, zero modal blur", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/persona5.css"), "utf8");
  assert.match(css, /:root\[data-theme="persona5"\]\[data-radius="sharp"\][\s\S]*--radius-frame:\s*2px\s*!important/);
  assert.match(css, /:root\[data-theme="persona5"\]\[data-surface="glass"\][\s\S]*--panel:\s*rgba\([^)]+\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+input\[type="range"\]:not\(\.thumb-input\)::-webkit-slider-runnable-track/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track[\s\S]*border:\s*none/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+\.slider-track\s+\.track-fill[\s\S]*background:\s*var\(--p5-red\)/);
  assert.doesNotMatch(css, /:is\([^)]*(?:\.strip-block|\.tel-cell|\.sig-card)[^)]*\)\s*\{[^}]*box-shadow:\s*var\(--p5-shadow-blk\)/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+\.topbar-theme-chip\s+\.theme-dot[\s\S]*background:\s*var\(--p5-star\)\s*!important/);
  assert.match(css, /:root\[data-theme="persona5"\]\s+:is\(\.pawon-float-pill,\s*\.monogram-chip\)[\s\S]*backdrop-filter:\s*none/);
});

test("persona3 theme concept is registered as 2nd iconic entry", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "evangelion-magi");

  const p3 = THEME_CONCEPTS.find((c) => c.id === "persona3");
  assert.ok(p3, "Expected persona3 entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[1]?.id, "persona3");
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
  assert.match(css, /@media\s*\(max-width:\s*1200px\)[\s\S]*\.topbar-profile-chip[\s\S]*max-width:\s*132px/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.topbar-profile-chip[\s\S]*max-width:\s*164px/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.vis-top[\s\S]*flex-wrap:\s*wrap/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.vis-actions[\s\S]*flex-shrink:\s*1/);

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

test("persona3.css Pro review fixes: WCAG AA crimson flash contrast and non-clobbering divider color overrides", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/persona3.css"), "utf8");
  assert.match(
    css,
    /:root\[data-theme="persona3"\]\s+:is\(\.btn-primary\.just-applied,\s*\.btn-accent\.just-applied,\s*\.concept-row\.active\.just-applied\s+\.concept-state\)[\s\S]*background:\s*var\(--p3-crimson-pill\)\s*!important/,
  );
  assert.match(css, /:root\[data-theme="persona3"\]\s+\.strip-block:not\(:last-child\)\s*\{[\s\S]*border-bottom-color:/);
  assert.match(css, /:root\[data-theme="persona3"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{\s*border-right-color:/);
  assert.doesNotMatch(css, /:root\[data-theme="persona3"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{[^}]*border-right:\s/);
});

test("nier-yorha theme concept is registered as 3rd iconic entry", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "evangelion-magi");

  const nier = THEME_CONCEPTS.find((c) => c.id === "nier-yorha");
  assert.ok(nier, "Expected nier-yorha entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[2]?.id, "nier-yorha");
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

  assert.match(css, /:root\[data-theme="nier-yorha"\]\[data-radius="sharp"\]\s*\{[^}]*--radius-frame:\s*0px\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\[data-surface="glass"\]\s*\{[^}]*--panel:\s*rgba\([^)]+\)\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+input\[type="range"\]:not\(\.thumb-input\)::-webkit-slider-runnable-track/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track\s*\{[^}]*border:\s*none/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.slider-track,\s*\.slider-track:hover,\s*\.slider-track:focus-within\)\s+\.track-fill\s*\{[^}]*background:\s*var\(--nier-charcoal\)/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.strip-block:not\(:last-child\)\s*\{[^}]*border-bottom-color:/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{\s*border-right-color:/);
  assert.doesNotMatch(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.tel-cell,\s*\.sig-card\)\s*\{[^}]*border-right:\s/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.topbar-theme-chip\s+\.theme-dot\s*\{[^}]*background:\s*#e06c50\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.pawon-float-pill,\s*\.monogram-chip\)\s*\{[^}]*backdrop-filter:\s*none/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\([^)]*\.theme-quick-btn[^)]*\)\.just-applied\s*\{[^}]*background:\s*var\(--nier-charcoal\)\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.concept-row\.just-applied\s*\{[^}]*background:\s*#c8c2aa\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+:is\(\.btn-primary\.just-applied,\s*\.btn-accent\.just-applied,\s*\.concept-row\.active\.just-applied\s+\.concept-state\)\s*\{[^}]*background:\s*#9e3b25\s*!important/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.slot-game-row\.current\s+\.status-dot\.ok\s*\{[^}]*background:\s*#e06c50/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\[data-lang="ja"\]\s+:is\([^)]+\)\s*\{[^}]*font-style:\s*normal[^}]*line-break:\s*strict[^}]*font-synthesis-weight:\s*none[^}]*text-shadow:\s*none/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.home-center-stage\s*\{[^}]*min-width:\s*0/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.vis-top\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /:root\[data-theme="nier-yorha"\]\s+\.vis-footer\s*\{[^}]*flex-wrap:\s*wrap/);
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

test("nier.css Pro review fixes: glass container blur off, DualRangeSlider 4px track height, and AA contrast on concept/lang cards", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/nier.css"), "utf8");

  assert.match(
    css,
    /:root\[data-theme="nier-yorha"\]\[data-surface="glass"\]\s+:is\(\.topbar-shell,\s*\.bench,\s*\.oled-stage,\s*\.strip,\s*\.pawon-backdrop\)\s*\{[^}]*backdrop-filter:\s*none/,
  );
  assert.match(
    css,
    /:root\[data-theme="nier-yorha"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track\s*\{[^}]*height:\s*4px/,
  );
  assert.match(
    css,
    /:root\[data-theme="nier-yorha"\]\s+:is\(\.concept-row\.active,\s*\.concept-row\.just-applied\)\s+:is\(\.concept-arch,\s*\.concept-desc\)\s*\{[^}]*color:\s*var\(--nier-ink\)/,
  );
  assert.match(
    css,
    /:root\[data-theme="nier-yorha"\]\s+\.lang-card\.active\s+:is\(\.lang-badge,\s*\.lang-sample\)\s*\{[^}]*color:\s*var\(--nier-ink\)/,
  );
  assert.match(
    css,
    /:root\[data-theme="nier-yorha"\]\s+:is\([^)]*\.lang-card[^)]*\)\.just-applied\s*\{[^}]*background:\s*var\(--nier-charcoal\)\s*!important/,
  );
  assert.match(
    css,
    /:root\[data-theme="nier-yorha"\]\s+\.lang-card\.just-applied\s+:is\(\.lang-badge,\s*\.lang-sample\)\s*\{[^}]*color:\s*var\(--nier-cream\)\s*!important/,
  );
});

test("evangelion-magi theme concept is registered as 4th iconic entry and default", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "evangelion-magi");

  const eva = THEME_CONCEPTS.find((c) => c.id === "evangelion-magi");
  assert.ok(eva, "Expected evangelion-magi entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[3]?.id, "evangelion-magi");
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

test("evangelion.css Pro review fixes: seamless honeycomb lattice, centered 30px topbar tabs exposing 3px hazard stripe, and transparent DualRangeSlider track", () => {
  const eva = THEME_CONCEPTS.find((c) => c.id === "evangelion-magi");
  assert.ok(eva, "Expected evangelion-magi entry");
  assert.doesNotMatch(eva.tokens.chassisFx, /30deg,\s*rgba\(230,\s*0,\s*18/, "Broken 3-layer wedge gradient must be replaced");

  const css = fs.readFileSync(path.join(rootDir, "src/styles/evangelion.css"), "utf8");
  assert.match(
    css,
    /:root\[data-theme="evangelion-magi"\]\s+body\s*\{[^}]*background-image:[^}]*data:image\/svg\+xml[^}]*background-size:\s*42px\s+24px/,
  );
  assert.match(
    css,
    /:root\[data-theme="evangelion-magi"\]\s+\.topbar-nav\s*\{[^}]*align-items:\s*center[^}]*padding-top:\s*3px/,
  );
  assert.match(
    css,
    /:root\[data-theme="evangelion-magi"\]\s+\.topbar-tab\s*\{[^}]*height:\s*30px/,
  );
  assert.match(
    css,
    /:root\[data-theme="evangelion-magi"\]\s+input\[type="range"\]\.thumb-input::-webkit-slider-runnable-track\s*\{[^}]*background:\s*transparent/,
  );
});

test("zzz-hdd theme concept is registered as 5th iconic entry", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.themeId, "evangelion-magi");

  const zzz = THEME_CONCEPTS.find((c) => c.id === "zzz-hdd");
  assert.ok(zzz, "Expected zzz-hdd entry in THEME_CONCEPTS");
  assert.equal(THEME_CONCEPTS[4]?.id, "zzz-hdd");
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
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\[data-lang="ja"\]\s+:is\((?:[^()]|\([^)]*\))+\)\s*\{[^}]*font-style:\s*normal[^}]*line-break:\s*strict[^}]*font-synthesis-weight:\s*none[^}]*text-shadow:\s*none/);
  assert.match(css, /:root\[data-theme="zzz-hdd"\]\[data-lang="ja"\]\[data-typo="mono"\]\s+:is\((?:[^()]|\([^)]*\))+\)\s*\{[^}]*font-family:\s*var\(--mono\)/);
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

test("zzz.css Pro review fixes: matte zero-shadow keeps multi-shadow bar valid and concept-row frames last-child cleanly", () => {
  const css = fs.readFileSync(path.join(rootDir, "src/styles/zzz.css"), "utf8");

  assert.match(
    css,
    /:root\[data-theme="zzz-hdd"\]\[data-surface="matte"\]\s*\{[^}]*--zzz-shadow-blk:\s*0\s+0\s+0\s+0\s+transparent[^}]*--zzz-shadow-modal:\s*0\s+0\s+0\s+0\s+transparent/,
  );
  assert.doesNotMatch(
    css,
    /:root\[data-theme="zzz-hdd"\]\[data-surface="matte"\]\s*\{[^}]*:\s*none\s*;/,
  );
  assert.match(
    css,
    /:root\[data-theme="zzz-hdd"\]\s+\.concept-row\s*\{[^}]*border:\s*1px\s+solid\s+rgba\(/,
  );
  assert.match(
    css,
    /:root\[data-theme="zzz-hdd"\]\s+\.concept-row\.active\s*\{[^}]*border-color:\s*var\(--zzz-lime\)/,
  );
  assert.match(
    css,
    /:root\[data-theme="zzz-hdd"\]\s+\.concept-row:last-child\s*\{[^}]*border-bottom:\s*1px\s+solid/,
  );
});
