import assert from "node:assert/strict";
import test from "node:test";
import {
  appendTrailPoint,
  buildAreaFillPath,
  buildBipolarAreaPaths,
  buildDeadzoneBands,
  buildDeadzoneWedgePath,
  buildDeviationBandPath,
  buildPolarDotMatrix,
  buildSignedDeviationPaths,
  buildSmoothSplinePath,
  computeLocalSlope,
  computeTickArcMarks,
  evaluateCurveHoverAt,
  stepPeakHoldDecay,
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

test("computeTickArcMarks generates 41 finite ticks across normalized [0..1] sweep", () => {
  const ticks = computeTickArcMarks(41);
  assert.equal(ticks.length, 41);
  assert.equal(ticks[0].pct, 0);
  assert.equal(ticks[ticks.length - 1].pct, 1);
  for (const tk of ticks) {
    assert.ok(Number.isFinite(tk.x1) && Number.isFinite(tk.y1));
    assert.ok(Number.isFinite(tk.x2) && Number.isFinite(tk.y2));
  }
  assert.deepEqual(computeTickArcMarks(0), []);
});

test("appendTrailPoint caps history at 14 and skips micro stationary jitter", () => {
  let trail = appendTrailPoint([], 0, 0);
  // Stationary jitter below 0.004 threshold should not mutate or extend trail
  const unchanged = appendTrailPoint(trail, 0.001, 0.002);
  assert.equal(unchanged, trail);
  assert.equal(unchanged.length, 1);

  for (let i = 1; i <= 20; i++) {
    trail = appendTrailPoint(trail, i * 0.05, 0);
  }
  assert.equal(trail.length, 14);
  assert.ok(Math.abs(trail[trail.length - 1].x - 1.0) < 1e-6);
});

test("buildDeadzoneWedgePath builds closed SVG wedge sector paths", () => {
  const wedge = buildDeadzoneWedgePath(90, 90, 0, 72, 0, 10);
  assert.ok(wedge.startsWith("M90.0,90.0 "));
  assert.ok(wedge.includes(" A72.0,72.0 "));
  assert.ok(wedge.endsWith(" Z"));

  const annular = buildDeadzoneWedgePath(90, 90, 20, 72, 90, 15);
  assert.ok(annular.includes("A72.0,72.0") && annular.includes("A20.0,20.0"));
  assert.equal(buildDeadzoneWedgePath(90, 90, 20, 72, 90, 0), "");
});

test("stepPeakHoldDecay reschedules decay after partial hold release so peak never sticks above zero", () => {
  const pull = stepPeakHoldDecay(0, 0.8, false);
  assert.equal(pull.nextPeak, 0.8);
  assert.equal(pull.shouldScheduleDecay, true);

  // Timer fired while holding 0.5 -> peak drops to 0.5 and timer clears; now user releases to 0.0
  const release = stepPeakHoldDecay(0.5, 0.0, false);
  assert.equal(release.nextPeak, 0.5);
  assert.equal(release.shouldScheduleDecay, true);

  // While timer already active, lower value shouldn't restart early or drop peak prematurely
  const waiting = stepPeakHoldDecay(0.5, 0.0, true);
  assert.equal(waiting.nextPeak, 0.5);
  assert.equal(waiting.shouldScheduleDecay, false);
});

test("buildSmoothSplinePath emits cubic Bezier splines smoothly and honors linearSegmentsOnly for binary steps", () => {
  const pts = [
    { x: 0, y: 0 },
    { x: 0.25, y: 0.42 },
    { x: 0.65, y: 0.85 },
    { x: 1, y: 1 },
  ];
  const mapX = (x) => 20 + x * 200;
  const mapY = (y) => 220 - y * 200;

  const smooth = buildSmoothSplinePath(pts, mapX, mapY);
  assert.ok(smooth.startsWith("M20.0,220.0 "));
  assert.ok(smooth.includes(" C"), `expected cubic Bezier segments in: ${smooth}`);

  const linear = buildSmoothSplinePath(pts, mapX, mapY, { linearSegmentsOnly: true });
  assert.ok(linear.startsWith("M20.0,220.0 "));
  assert.ok(linear.includes(" L"), `expected straight line segments when linearSegmentsOnly: ${linear}`);
  assert.equal(linear.includes(" C"), false);
  assert.equal(buildSmoothSplinePath([{ x: 0, y: 0 }], mapX, mapY), "");
});

test("evaluateCurveHoverAt linearly interpolates Y, computes slope and byte value, and guards degenerate inputs", () => {
  const pts = [
    { x: 0, y: 0 },
    { x: 0.5, y: 0.7 },
    { x: 1, y: 1 },
  ];
  const mid = evaluateCurveHoverAt(pts, 0.25);
  assert.ok(mid);
  assert.ok(Math.abs(mid.x - 0.25) < 1e-6);
  assert.ok(Math.abs(mid.y - 0.35) < 1e-6);
  assert.ok(Math.abs(mid.slope - 1.4) < 1e-5);
  assert.equal(mid.rawByte, 64);

  const clampedHigh = evaluateCurveHoverAt(pts, 1.5);
  assert.equal(clampedHigh?.x, 1);
  assert.equal(clampedHigh?.rawByte, 255);

  assert.equal(evaluateCurveHoverAt(pts, Number.NaN), null);
  assert.equal(evaluateCurveHoverAt([], 0.5), null);
});

test("buildPolarDotMatrix lays out concentric rings cleanly and illuminates dots near the active vector", () => {
  const rings = [
    { radius: 0.35, count: 8 },
    { radius: 0.7, count: 16 },
    { radius: 1.0, count: 24 },
  ];
  const restDots = buildPolarDotMatrix(rings, 100, 100, 80, 0, 0);
  assert.equal(restDots.length, 48);
  assert.ok(restDots.every((d) => Number.isFinite(d.x) && Number.isFinite(d.y) && d.glow === 0));

  const rightDots = buildPolarDotMatrix(rings, 100, 100, 80, 0.95, 0);
  const brightRight = rightDots.filter((d) => d.x > 160 && Math.abs(d.y - 100) < 15);
  const farLeft = rightDots.filter((d) => d.x < 40);
  assert.ok(brightRight.length > 0 && brightRight[0].glow > 0.6);
  assert.ok(farLeft.length > 0 && farLeft.every((d) => d.glow < 0.1));
});

test("buildSignedDeviationPaths splits boost (above 1:1) and damp (below 1:1) across S-curve crossing", () => {
  const sCurve = [
    { x: 0, y: 0 },
    { x: 0.25, y: 0.12 },
    { x: 0.5, y: 0.5 },
    { x: 0.75, y: 0.88 },
    { x: 1, y: 1 },
  ];
  const mapX = (x) => 10 + x * 100;
  const mapY = (y) => 110 - y * 100;
  const signed = buildSignedDeviationPaths(sCurve, mapX, mapY);
  assert.ok(signed.boostPath.startsWith("M") && signed.boostPath.endsWith("Z"));
  assert.ok(signed.dampPath.startsWith("M") && signed.dampPath.endsWith("Z"));

  const linear = [
    { x: 0, y: 0 },
    { x: 0.5, y: 0.5 },
    { x: 1, y: 1 },
  ];
  assert.deepEqual(buildSignedDeviationPaths(linear, mapX, mapY), { boostPath: "", dampPath: "" });
});


