import assert from "node:assert/strict";
import test from "node:test";

import {
  buildHeroPressedState,
  clampNorm,
  computeStickCapOffset,
  computeTriggerFillPct,
  resolveHeroLedHex,
} from "../src/utils/heroStageGeometry.ts";

test("clampNorm bounds finite numbers to [-1, 1] and defaults NaN/Infinity/nullish to 0", () => {
  assert.equal(clampNorm(NaN), 0);
  assert.equal(clampNorm(Infinity), 0);
  assert.equal(clampNorm(-Infinity), 0);
  assert.equal(clampNorm(null), 0);
  assert.equal(clampNorm(undefined), 0);
  assert.equal(clampNorm(1.75), 1);
  assert.equal(clampNorm(-2.5), -1);
  assert.equal(clampNorm(0.45), 0.45);
});

test("computeStickCapOffset computes bounded SVG displacement without NaN", () => {
  assert.deepEqual(computeStickCapOffset(NaN, undefined, 10), { dx: 0, dy: 0 });
  assert.deepEqual(computeStickCapOffset(1, -1, 10), { dx: 10, dy: -10 });
  assert.deepEqual(computeStickCapOffset(-0.5, 0.25, 12), { dx: -6, dy: 3 });
});

test("computeTriggerFillPct returns 0..100 safely across corrupt inputs", () => {
  assert.equal(computeTriggerFillPct(NaN), 0);
  assert.equal(computeTriggerFillPct(-0.2), 0);
  assert.equal(computeTriggerFillPct(1.6), 100);
  assert.equal(computeTriggerFillPct(0.55), 55);
});

test("resolveHeroLedHex converts clamped RGB triplets to valid hex and falls back safely", () => {
  assert.equal(resolveHeroLedHex([229, 72, 77], "#3b9cd4"), "#e5484d");
  assert.equal(resolveHeroLedHex([300, -10, 16], "#3b9cd4"), "#ff0010");
  assert.equal(resolveHeroLedHex(null, "#3b9cd4"), "#3b9cd4");
  assert.equal(resolveHeroLedHex(undefined, "#3b9cd4"), "#3b9cd4");
});

test("buildHeroPressedState decodes raw DualSense masks using ds5Buttons logic cleanly", () => {
  const neutral = buildHeroPressedState(0x0008, 0);
  assert.equal(neutral.up, false);
  assert.equal(neutral.cross, false);
  assert.equal(neutral.l1, false);
  assert.equal(neutral.activeLabels.length, 0);

  // L1 (0x0100) + Cross (0x0020) + D-pad Up (hat = 0) + Touchpad (special 0x02)
  const pressed = buildHeroPressedState(0x0120, 0x02);
  assert.equal(pressed.up, true);
  assert.equal(pressed.cross, true);
  assert.equal(pressed.l1, true);
  assert.equal(pressed.touchpad, true);
  assert.ok(pressed.activeLabels.includes("L1"));
  assert.ok(pressed.activeLabels.includes("✕"));
});
