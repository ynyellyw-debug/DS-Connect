import assert from "node:assert/strict";
import test from "node:test";
import {
  buildAreaFillPath,
  buildBipolarAreaPaths,
  buildDeadzoneBands,
  buildDeviationBandPath,
  computeLocalSlope,
} from "../src/utils/diagramGeometry.ts";

test("buildAreaFillPath returns closed baseline polygon for valid curve samples", () => {
  const path = buildAreaFillPath(
    [
      { x: 0, y: 0 },
      { x: 0.5, y: 0.75 },
      { x: 1, y: 1 },
    ],
    26,
    208,
  );
  assert.ok(path.startsWith("M26.0,234.0 "));
  assert.ok(path.includes("L130.0,78.0 "));
  assert.ok(path.endsWith("L234.0,234.0 L26.0,234.0 Z"));
  assert.equal(buildAreaFillPath([{ x: 0, y: 0 }], 26, 208), "");
});

test("buildDeadzoneBands computes clamped SVG rectangles and anti-deadzone floor", () => {
  const bands = buildDeadzoneBands({ inner: 0.08, outer: 0.92, anti_inner: 0.14 }, 26, 208);
  assert.equal(bands.innerWidth, 0.08 * 208);
  assert.equal(bands.outerX, 26 + 0.92 * 208);
  assert.equal(bands.outerWidth, 26 + 208 - (26 + 0.92 * 208));
  assert.equal(bands.antiInnerY, 26 + (1 - 0.14) * 208);

  const clamped = buildDeadzoneBands({ inner: -0.5, outer: 1.5, anti_inner: 2 }, 26, 208);
  assert.equal(clamped.innerWidth, 0);
  assert.equal(clamped.outerWidth, 0);
  assert.equal(clamped.antiInnerY, 26);
});

test("buildBipolarAreaPaths splits positive and negative segments cleanly across zero crossing", () => {
  // SVG Y-up is negative pixels: zeroY = 80; above zeroY (y=40) is +RC, below zeroY (y=120) is -RC
  const { posPath, negPath } = buildBipolarAreaPaths(
    [
      { x: 0, y: 40 },
      { x: 100, y: 120 },
    ],
    80,
  );
  // Crossing occurs midway at x = 50.0, y = 80.0
  assert.ok(posPath.includes("M0.0,80.0 L0.0,40.0 L50.0,80.0 Z"), `unexpected posPath: ${posPath}`);
  assert.ok(negPath.includes("M50.0,80.0 L100.0,120.0 L100.0,80.0 Z"), `unexpected negPath: ${negPath}`);
});

test("computeLocalSlope returns finite gain and handles degenerate endpoints without NaN", () => {
  const linear = [
    { x: 0, y: 0 },
    { x: 0.5, y: 0.5 },
    { x: 1, y: 1 },
  ];
  assert.equal(Math.round(computeLocalSlope(linear, 0.5) * 100) / 100, 1);

  const flatDup = [
    { x: 0.2, y: 0.2 },
    { x: 0.2, y: 0.5 },
  ];
  const slope = computeLocalSlope(flatDup, 0.2);
  assert.ok(Number.isFinite(slope));
  assert.equal(computeLocalSlope([], 0.5), 0);
});

test("buildDeviationBandPath creates closed envelope between reference and compensated curves", () => {
  const d = buildDeviationBandPath(
    [
      { x: 36, y: 184 },
      { x: 404, y: 16 },
    ],
    [
      { x: 36, y: 184 },
      { x: 220, y: 80 },
      { x: 404, y: 16 },
    ],
  );
  assert.ok(d.startsWith("M36.0,184.0 "));
  assert.ok(d.includes("L220.0,80.0 "));
  assert.ok(d.endsWith(" Z"));
});
