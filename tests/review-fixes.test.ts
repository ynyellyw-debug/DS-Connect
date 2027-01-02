import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { parse, compileTemplate } from "@vue/compiler-sfc";

import { computeRangePct } from "../src/utils/rangeTrackSync.ts";
import { runConfigureProfileSequence } from "../src/utils/profileGameMeta.ts";

const rootDir = path.resolve(import.meta.dirname, "..");

function compileSfcCheck(relPath) {
  const src = fs.readFileSync(path.join(rootDir, relPath), "utf8");
  const { descriptor } = parse(src);
  const compiled = compileTemplate({
    id: relPath.replace(/[^a-zA-Z0-9]/g, "-"),
    filename: relPath,
    source: descriptor.template?.content ?? "",
  });
  assert.equal(compiled.errors.length, 0, `${relPath} template compile errors: ${compiled.errors.join("; ")}`);
  return { src, code: compiled.code };
}

test("App.vue binds @update-game on SettingsHubPanel so Settings game edits persist", () => {
  const appSrc = fs.readFileSync(path.join(rootDir, "src/App.vue"), "utf8");
  const match = appSrc.match(/<SettingsHubPanel[\s\S]*?\/>/);
  assert.ok(match, "SettingsHubPanel usage not found in App.vue");
  assert.match(
    match[0],
    /@update-game="onUpdateProfileGame"/,
    "SettingsHubPanel must bind @update-game='onUpdateProfileGame'",
  );
});

test("HomeOverviewPanel renders StickDotMatrixScope wings + P1-P4 slots with Option A click contract", () => {
  const { src, code } = compileSfcCheck("src/components/HomeOverviewPanel.vue");
  assert.match(src, /StickDotMatrixScope/);
  assert.match(src, /emit\(["']activate-slot["']/);
  assert.match(src, /emit\(["']open-slot-modal["']/);
  assert.doesNotMatch(
    code,
    /"rF":\s*true|rF:\s*true/,
    "Compiled HomeOverviewPanel must never emit v-for array ref bugs",
  );
});

test("StickDotMatrixScope and ProfileSettingsModal compile cleanly with buffered draft & keyboard Esc trap", () => {
  const scope = compileSfcCheck("src/components/StickDotMatrixScope.vue");
  assert.match(scope.src, /buildPolarDotMatrix/);

  const modal = compileSfcCheck("src/components/ProfileSettingsModal.vue");
  assert.match(modal.src, /role="dialog"/);
  assert.match(modal.src, /aria-modal="true"/);
  assert.match(modal.src, /Escape/);
  assert.match(modal.src, /isModalDraftDirty/);
  assert.match(modal.src, /rcEnabled/);
  assert.match(modal.src, /snapEnabled/);
  assert.match(modal.src, /pointAdjEnabled/);
  assert.match(modal.src, /bitZonesEnabled/);
  assert.match(modal.src, /gyroEnabled/);
});

test("Task 4 diagrams compile cleanly with smooth splines, polar dot-matrix, and hover telemetry", () => {
  const curveEd = compileSfcCheck("src/components/StickCurveEditor.vue");
  assert.match(curveEd.src, /buildSmoothSplinePath/);
  assert.match(curveEd.src, /evaluateCurveHoverAt/);
  assert.match(curveEd.src, /buildSignedDeviationPaths/);
  assert.match(curveEd.src, /linearSegmentsOnly/);
  assert.match(curveEd.src, /hoverNormX/);
  assert.match(curveEd.src, /rawByte/);

  const vis = compileSfcCheck("src/components/StickVisualizer.vue");
  assert.match(vis.src, /buildPolarDotMatrix/);
  assert.match(vis.src, /buildDeadzoneWedgePath/);

  const modPanel = compileSfcCheck("src/components/AnalogModulePanel.vue");
  assert.match(modPanel.src, /buildSmoothSplinePath/);
  assert.match(modPanel.src, /evaluateCurveHoverAt/);
  assert.match(modPanel.src, /linearSegmentsOnly:\s*activeTrigHw\.value\.snap_binary/);
});

test("App.vue wires Stick Labs P1-P4 Home slots, Omah Pawon modal, and slot deck reconciliation", () => {
  const appSrc = fs.readFileSync(path.join(rootDir, "src/App.vue"), "utf8");
  const homeMatch = appSrc.match(/<HomeOverviewPanel[\s\S]*?\/>/);
  assert.ok(homeMatch, "HomeOverviewPanel usage not found in App.vue");
  assert.match(homeMatch[0], /@activate-slot="onActivateSlot"/);
  assert.match(homeMatch[0], /@open-slot-modal="onOpenSlotModal"/);

  const modalMatch = appSrc.match(/<ProfileSettingsModal[\s\S]*?\/>/);
  assert.ok(modalMatch, "ProfileSettingsModal usage not found in App.vue");
  assert.match(modalMatch[0], /@save-apply="onSaveModalDraft"/);
  assert.match(modalMatch[0], /@switch-modal-slot=/);
  assert.match(modalMatch[0], /@clone-profile=/);
  assert.match(modalMatch[0], /@open-full-curve=/);

  assert.match(appSrc, /loadSlotDeck/);
  assert.match(appSrc, /reconcileSlotDeck/);
  assert.match(appSrc, /resolveSlotForProfileSwitch/);
  assert.match(appSrc, /executeSaveModalDraftSequence/);
});

test("Review hardening: modal traps Tab focus + atomic save-switch, 3 Home game slots, signed curve bands, and clone slot reconcile", () => {
  const home = compileSfcCheck("src/components/HomeOverviewPanel.vue");
  assert.doesNotMatch(home.src, /\.slice\(0,\s*2\)/, "Home slot must display all 3 allowed slot games");

  const modal = compileSfcCheck("src/components/ProfileSettingsModal.vue");
  assert.match(modal.src, /ev\.key === "Tab"/);
  assert.match(modal.src, /:for="`prof-\$\{uid\}`"/);
  assert.match(modal.src, /:for="`tags-\$\{uid\}`"/);
  const confirmFn = modal.src.match(/function confirmPendingSlot[\s\S]*?\n\}/);
  assert.ok(confirmFn, "confirmPendingSlot function found");
  assert.match(confirmFn[0], /if\s*\(saveFirst\)\s*\{\s*emit\("save-apply",\s*\{\s*\.\.\.draft\.value\s*\},\s*target\);\s*return;\s*\}/);

  const curveEd = compileSfcCheck("src/components/StickCurveEditor.vue");
  assert.match(curveEd.src, /buildSignedDeviationPaths/);

  const appSrc = fs.readFileSync(path.join(rootDir, "src/App.vue"), "utf8");
  const cloneMatch = appSrc.match(/async function onCloneProfileAt[\s\S]*?\n\}/);
  assert.ok(cloneMatch, "onCloneProfileAt found");
  assert.match(cloneMatch[0], /resolveSlotForProfileSwitch/);
  assert.match(cloneMatch[0], /prevCount/);
  const createMatch = appSrc.match(/async function onCreateProfile[\s\S]*?\n\}/);
  assert.ok(createMatch, "onCreateProfile found");
  assert.match(createMatch[0], /resolveSlotForProfileSwitch/);
  const quickMatch = appSrc.match(/async function applyQuickProfileKind[\s\S]*?\n\}/);
  assert.ok(quickMatch, "applyQuickProfileKind found");
  assert.match(quickMatch[0], /resolveSlotForProfileSwitch/);
});

test("P1-P4 cards & Omah Pawon modal render game cover artwork, and Curve card matches StickVisualizer theme", () => {
  const home = compileSfcCheck("src/components/HomeOverviewPanel.vue");
  assert.match(home.src, /resolveGameArtwork/);
  assert.match(home.src, /slot-art-img/);

  const modal = compileSfcCheck("src/components/ProfileSettingsModal.vue");
  assert.match(modal.src, /resolveGameArtwork/);
  assert.match(modal.src, /pawon-art-banner/);

  const curveEd = compileSfcCheck("src/components/StickCurveEditor.vue");
  assert.match(curveEd.src, /curve-stage/);
  assert.match(curveEd.src, /curve-top/);
  assert.match(curveEd.src, /curve-hud-pill/);
  assert.match(curveEd.src, /curve-footer/);
  assert.doesNotMatch(curveEd.src, /bgGradId/, "must use crisp theme-native scope surface without muddy radial vignette");
});

test("runConfigureProfileSequence awaits async profile switch before navigating away from Home", async () => {
  const events = [];
  let resolveSwitch;
  const switchPromise = new Promise((res) => {
    resolveSwitch = res;
  });

  const pending = runConfigureProfileSequence(
    2,
    async (idx) => {
      events.push(`switch:start:${idx}`);
      await switchPromise;
      events.push(`switch:done:${idx}`);
    },
    (target) => {
      events.push(`navigate:${target.tab}:${target.side}:${target.section}`);
    },
  );

  await Promise.resolve();
  assert.deepEqual(events, ["switch:start:2"], "navigation must wait until switch resolves");
  resolveSwitch();
  await pending;
  assert.deepEqual(events, [
    "switch:start:2",
    "switch:done:2",
    "navigate:sticks:right:curve",
  ]);
});

test("computeRangePct calculates clamped track fill percentages across signed and invalid bounds", () => {
  assert.equal(computeRangePct(0, -30, 30), "50%");
  assert.equal(computeRangePct(25, 0, 100), "25%");
  assert.equal(computeRangePct(-50, -30, 30), "0%");
  assert.equal(computeRangePct(999, 0, 200), "100%");
  assert.equal(computeRangePct(Number.NaN, 0, 100), "0%");
  assert.equal(computeRangePct(5, 10, 10), "0%");
});

test("Point Adjustment uses dedicated 24px square .pa-dpad buttons (min-height: 0), separate preset grid, and localized mode labels", () => {
  const styles = fs.readFileSync(path.join(rootDir, "src/styles.css"), "utf8");
  assert.match(styles, /\.pa-dpad\s*\{[\s\S]*grid-template-columns:\s*24px\s+64px\s+24px/);
  assert.match(styles, /\.btn\.pa-nudge-btn\s*\{[\s\S]*min-height:\s*0/);
  assert.match(styles, /\.btn\.pa-nudge-btn\s*\{[\s\S]*width:\s*24px/);
  assert.match(styles, /\.btn\.pa-nudge-btn\s*\{[\s\S]*height:\s*24px/);
  assert.match(styles, /\.pa-presets-row\s*\{[\s\S]*grid-template-columns:\s*repeat\(4,\s*minmax\(0,\s*1fr\)\)/);

  const { src } = compileSfcCheck("src/App.vue");
  const paBlock = src.match(/<!-- GAMESIR-STYLE POINT ADJUSTMENT[\s\S]*?<\/div>\s*<\/section>/);
  assert.ok(paBlock, "Point Adjustment section must exist in App.vue");
  assert.match(paBlock[0], /class="pa-workspace"/);
  assert.match(paBlock[0], /class="pa-dpad"/);
  assert.match(paBlock[0], /class="btn pa-nudge-btn"/);
  assert.match(paBlock[0], /class="pa-radar-svg"/);
  assert.match(paBlock[0], /class="seg-group pa-mode-row"/);
  assert.match(paBlock[0], /t\(["']stick\.modeAlways["']\)/);
  assert.match(paBlock[0], /t\(["']stick\.modeAds["']\)/);
  assert.match(paBlock[0], /t\(["']stick\.modeFiring["']\)/);
  assert.match(paBlock[0], /t\(["']stick\.modeAdsFire["']\)/);
  assert.match(paBlock[0], /class="pa-presets-row"/);
  assert.match(paBlock[0], /btn btn-sm pa-preset-btn/);
  assert.doesNotMatch(paBlock[0], /grid-template-rows:\s*18px\s+60px\s+18px/);

  for (const sheet of ["src/styles/persona3.css", "src/styles/persona5.css", "src/styles/nier.css", "src/styles/evangelion.css", "src/styles/zzz.css"]) {
    const css = fs.readFileSync(path.join(rootDir, sheet), "utf8");
    assert.match(css, /\.btn\.btn-selected/, `${sheet} must style .btn.btn-selected so active Point Adj / curve presets stand out`);
  }
});

test("ProfileShareBar compiles cleanly and wires Copy/Import Code into SettingsHubPanel, ProfileSettingsModal, App.vue, and locales", async () => {
  const { en } = await import("../src/i18n/locales/en.ts");
  const { id } = await import("../src/i18n/locales/id.ts");
  const { ja } = await import("../src/i18n/locales/ja.ts");
  for (const k of [
    "share.copyCode",
    "share.importBtn",
    "share.applyNew",
    "share.applyReplace",
    "share.calPreservedHint",
    "share.errChecksum",
    "share.importedToast",
  ]) {
    assert.ok(k in en && k in id && k in ja, `Missing share locale key ${k}`);
  }

  const shareBar = compileSfcCheck("src/components/ProfileShareBar.vue");
  assert.match(shareBar.src, /encodeProfileShareCode/);
  assert.match(shareBar.src, /decodeProfileShareCode/);
  assert.match(shareBar.src, /share\.calPreservedHint/);

  const settingsHub = compileSfcCheck("src/components/SettingsHubPanel.vue");
  assert.match(settingsHub.src, /ProfileShareBar/);
  assert.match(settingsHub.src, /import-profile/);

  const modal = compileSfcCheck("src/components/ProfileSettingsModal.vue");
  assert.match(modal.src, /ProfileShareBar/);
  assert.match(modal.src, /import-profile/);

  const appSrc = fs.readFileSync(path.join(rootDir, "src/App.vue"), "utf8");
  assert.match(appSrc, /buildProfileFromShareImport/);
  assert.match(appSrc, /@import-profile="onImportShareCode"/);
  assert.match(appSrc, /invoke<ProfileStoreSnapshot>\("import_profile"/);
  assert.match(appSrc, /:import-result="modalImportResult"/);

  // Modal import recovery, sourceProfileName targeting, and slot-deck reconciliation
  assert.match(modal.src, /importResult/);
  assert.match(modal.src, /sourceProfileName/);
  const importFn = appSrc.match(/async function onImportShareCode[\s\S]*?\n\}/);
  assert.ok(importFn, "onImportShareCode found");
  assert.match(importFn[0], /switch_profile/);
  assert.match(importFn[0], /reconcileSlotDeck/);
  assert.doesNotMatch(importFn[0], /\}\s*else\s*if\s*\(\s*opts\.replaceActive/);

  // Localized preview badges & clipboard timeout fallback in ProfileShareBar
  assert.match(shareBar.src, /onUnmounted/);
  assert.match(shareBar.src, /t\(["']modal\.bitZones["']\)/);
  assert.match(shareBar.src, /t\(["']nav\.gyro["']\)/);
  assert.match(shareBar.src, /execCommand/);
});
