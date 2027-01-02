import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";

import { en } from "../src/i18n/locales/en.ts";
import { id } from "../src/i18n/locales/id.ts";
import { ja } from "../src/i18n/locales/ja.ts";
import {
  LOCALE_OPTIONS,
  initLocale,
  locale,
  setLocale,
  t,
  tPresetDesc,
} from "../src/i18n/index.ts";

function setupEnv(initialLang = null) {
  const store = new Map();
  if (initialLang !== null) {
    store.set("ds_connect_locale_v1", initialLang);
  }
  const dataset = {};
  let langAttr = "en";
  globalThis.window = {
    localStorage: {
      getItem: (k) => store.get(k) ?? null,
      setItem: (k, v) => store.set(k, v),
    },
  };
  globalThis.document = {
    documentElement: {
      dataset,
      set lang(v) {
        langAttr = v;
      },
      get lang() {
        return langAttr;
      },
    },
  };
  return { store, dataset };
}

function extractPlaceholders(str) {
  return [...str.matchAll(/\{([a-zA-Z0-9_]+)\}/g)].map((m) => m[1]).sort();
}

const EMOJI_RE = /[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]/u;

test("en, id, and ja dictionaries have exact key and placeholder parity with clean unslop copy", () => {
  const enKeys = Object.keys(en).sort();
  const idKeys = Object.keys(id).sort();
  const jaKeys = Object.keys(ja).sort();

  assert.deepEqual(idKeys, enKeys, "id keys must match en keys");
  assert.deepEqual(jaKeys, enKeys, "ja keys must match en keys");
  assert.ok(enKeys.length >= 120, `expected comprehensive UI dictionary, got ${enKeys.length}`);

  for (const [code, dict] of [
    ["en", en],
    ["id", id],
    ["ja", ja],
  ]) {
    for (const k of enKeys) {
      const val = dict[k];
      assert.equal(typeof val, "string", `${code}.${k} must be string`);
      assert.ok(val.trim().length > 0, `${code}.${k} must not be empty`);
      assert.ok(!val.includes("!"), `${code}.${k} contains forbidden exclamation mark: ${val}`);
      assert.ok(!EMOJI_RE.test(val), `${code}.${k} contains emoji icon: ${val}`);
      if (code !== "en") {
        assert.deepEqual(
          extractPlaceholders(val),
          extractPlaceholders(en[k]),
          `${code}.${k} placeholders must match en.${k}`,
        );
      }
    }
  }
});

test("LOCALE_OPTIONS exposes en, id, and ja and setLocale syncs document lang/dataset/localStorage", () => {
  assert.deepEqual(
    LOCALE_OPTIONS.map((o) => o.code),
    ["en", "id", "ja"],
  );
  const { store, dataset } = setupEnv();
  assert.equal(initLocale(), "en");
  setLocale("ja");
  assert.equal(locale.value, "ja");
  assert.equal(dataset.lang, "ja");
  assert.equal(globalThis.document.documentElement.lang, "ja");
  assert.equal(store.get("ds_connect_locale_v1"), "ja");

  const label = t("nav.settings");
  assert.equal(label, ja["nav.settings"]);
  setLocale("en");
});

test("t interpolates params and tPresetDesc translates known IDs with safe fallback", () => {
  setupEnv("id");
  initLocale();
  const text = t("stick.pointsCount", { used: 6, max: 10 });
  assert.ok(text.includes("6") && text.includes("10"), `got: ${text}`);
  assert.notEqual(
    tPresetDesc("sharp_sticky_aa", "RAW fallback"),
    "RAW fallback",
  );
  assert.equal(tPresetDesc("unknown_custom_id", "Custom user preset"), "Custom user preset");

  for (const kind of ["gulikit_linear_tmr", "ksilver_js13pro_plus", "aknes_hallpi_v7"]) {
    setLocale("ja");
    const desc = tPresetDesc(kind, "FALLBACK");
    assert.notEqual(desc, "FALLBACK", `missing translation for ${kind}`);
  }
  setLocale("en");
});

test("primary templates use t() instead of leftover hardcoded UI strings", () => {
  const root = path.resolve(import.meta.dirname, "..", "src");
  const files = [
    path.join(root, "App.vue"),
    path.join(root, "components", "DualSenseHeroStage.vue"),
    path.join(root, "components", "HomeOverviewPanel.vue"),
    path.join(root, "components", "StickDotMatrixScope.vue"),
    path.join(root, "components", "ProfileSettingsModal.vue"),
    path.join(root, "components", "SettingsHubPanel.vue"),
    path.join(root, "components", "StickBitZonesPanel.vue"),
    path.join(root, "components", "StickAnglePanel.vue"),
    path.join(root, "components", "AnalogModulePanel.vue"),
    path.join(root, "components", "GyroPanel.vue"),
    path.join(root, "components", "ThemeStudioPanel.vue"),
    path.join(root, "components", "LightbarPanel.vue"),
  ];
  const forbidden = /(untuk ubah|Standar DS5 Paling Ringan|Kuantisasi zona presisi|Samakan modul Left Stick|Buka Radial & 8-Direction Bit Zones|Deadzone Range|Anti-Deadzone Boost|Response Curve|Micro-Tremor Anti-Jitter|Trigger Firing Presets|Bumper Firing Presets|3-Step Module Auto-Detector|Hardware Layer Target|Opsi 1 · Non-Destructive|Sensor Transfer &amp; Diagonal Balance|Horizontal Sens \(X\)|Diam redup warna primer|Short-Stroke aktif|Rapid Trigger aktif|Native Timing|Target Stick Channel|Analog Module Profile|Hardware Compensation|Reset 1:1|Left D-Pad Directional Lock|Stick Click Accidental Guard|Switch Group Channel|Finish &amp; Classify|Apply Measured Custom|Reset Stats|Select active profile|Stick Fusion \(Virtual DS4\)|Static Color|Rainbow Cycle|Reset applied|Standar 12-Bit|標準 12-Bit)/;
  for (const f of files) {
    const raw = fs.readFileSync(f, "utf8");
    const src = raw.replace(/<!--[\s\S]*?-->/g, "");
    assert.equal(forbidden.test(src), false, `leftover hardcoded string found in ${path.basename(f)}`);
  }
  const homeSrc = fs.readFileSync(path.join(root, "components", "HomeOverviewPanel.vue"), "utf8");
  assert.match(homeSrc, /t\(["']slots\.onNow["']\)/);
  assert.match(homeSrc, /t\(["']slots\.youreOn["']/);
  for (const k of [
    "slots.onNow",
    "slots.switchTo",
    "slots.youreOn",
    "slots.leftWing",
    "slots.rightWing",
    "modal.titlePrefix",
    "modal.saveApply",
    "modal.boundProfile",
    "modal.rcFilter",
    "modal.snapbackGuard",
    "modal.pointAdj",
    "modal.bitZones",
    "modal.gyroAa",
    "modal.gameTagsLabel",
    "modal.deadzoneShort",
    "modal.prevSlotAria",
    "modal.nextSlotAria",
    "modal.savedToast",
    "curveEd.rawByte",
  ]) {
    assert.ok(k in en && k in id && k in ja, `missing new key ${k} across locales`);
  }
  const modSrc = fs.readFileSync(path.join(root, "components", "AnalogModulePanel.vue"), "utf8");
  assert.doesNotMatch(modSrc, /\bByte\s*\{\{/, "AnalogModulePanel hover HUD must localize raw byte via t('curveEd.rawByte')");
  const modalSrc = fs.readFileSync(path.join(root, "components", "ProfileSettingsModal.vue"), "utf8");
  assert.doesNotMatch(modalSrc, /return "Bypass"|aria-label="Previous slot"|aria-label="Next slot"|>Deadzone<\/span>/);
  const appSrc = fs.readFileSync(path.join(root, "App.vue"), "utf8");
  assert.match(appSrc, /modal\.savedToast/);
  assert.ok(fs.readFileSync(path.join(root, "components", "GyroPanel.vue"), "utf8").includes("t("));
  assert.ok(fs.readFileSync(path.join(root, "components", "DualSenseHeroStage.vue"), "utf8").includes("t("));
  assert.ok(homeSrc.includes("t("));
});
