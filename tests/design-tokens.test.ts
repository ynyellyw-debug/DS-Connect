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

test("DEFAULT_DESIGN_PREFS defaults typographyVoice to auto and backfills v2 storage", () => {
  assert.equal(DEFAULT_DESIGN_PREFS.typographyVoice, "auto");
  setupDomMock(
    JSON.stringify({
      themeId: "obsidian-studio",
      layout: "console",
      surface: "matte",
      radius: "precision",
      motion: "smooth",
      customAccent: null,
    }),
  );
  const loaded = loadDesignPrefs();
  assert.equal(loaded.typographyVoice, "auto");
});

test("THEME_CONCEPTS expose distinct text-2 and sliderFill tokens and apply typography override", () => {
  for (const theme of THEME_CONCEPTS) {
    assert.ok(theme.tokens.text2, `${theme.id} missing tokens.text2`);
    assert.match(theme.tokens.sliderFill ?? "", /^#[0-9a-fA-F]{6}$/, `${theme.id} missing hex tokens.sliderFill`);
  }
  const { props, dataset } = setupDomMock();
  applyDesignPrefsToRoot({
    ...DEFAULT_DESIGN_PREFS,
    themeId: "obsidian-studio",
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
