export interface Point2D {
  x: number;
  y: number;
}

export interface DeadzoneBandRects {
  innerWidth: number;
  outerX: number;
  outerWidth: number;
  antiInnerY: number;
}

function clamp01(v: number): number {
  if (!Number.isFinite(v)) return 0;
  return Math.max(0, Math.min(1, v));
}

function fmtPt(x: number, y: number): string {
  return `${x.toFixed(1)},${y.toFixed(1)}`;
}

/**
 * Builds a closed SVG polygon fill path anchored along the bottom baseline
 * of a normalized `[0..1] × [0..1]` plot area.
 */
export function buildAreaFillPath(
  samples: readonly Point2D[],
  padX: number,
  plotW: number,
  padY = padX,
  plotH = plotW,
): string {
  if (samples.length < 2 || plotW <= 0 || plotH <= 0) return "";
  const baseY = padY + plotH;
  const coords = samples.map((pt) => ({
    px: padX + clamp01(pt.x) * plotW,
    py: padY + (1 - clamp01(pt.y)) * plotH,
  }));
  const first = coords[0];
  const last = coords[coords.length - 1];
  const segments = [`M${fmtPt(first.px, baseY)}`];
  for (const pt of coords) {
    segments.push(`L${fmtPt(pt.px, pt.py)}`);
  }
  segments.push(`L${fmtPt(last.px, baseY)}`);
  segments.push(`L${fmtPt(first.px, baseY)} Z`);
  return segments.join(" ");
}

/**
 * Computes clamped deadzone overlay band rectangles and anti-deadzone floor height.
 */
export function buildDeadzoneBands(
  deadzone: { inner: number; outer: number; anti_inner: number },
  pad: number,
  plot: number,
): DeadzoneBandRects {
  const inner = clamp01(deadzone.inner);
  const outer = clamp01(deadzone.outer);
  const antiInner = clamp01(deadzone.anti_inner);
  const outerX = pad + outer * plot;
  return {
    innerWidth: inner * plot,
    outerX,
    outerWidth: Math.max(0, pad + plot - outerX),
    antiInnerY: pad + (1 - antiInner) * plot,
  };
}

/**
 * Splits a pixel-space curve into clean positive (above `zeroY`) and negative
 * (below `zeroY`) closed fill polygons with exact linear zero-crossing interpolation.
 */
export function buildBipolarAreaPaths(
  points: readonly Point2D[],
  zeroY: number,
): { posPath: string; negPath: string } {
  if (points.length < 2 || !Number.isFinite(zeroY)) {
    return { posPath: "", negPath: "" };
  }

  const expanded: Point2D[] = [{ ...points[0] }];
  for (let i = 0; i < points.length - 1; i++) {
    const a = points[i];
    const b = points[i + 1];
    const da = zeroY - a.y;
    const db = zeroY - b.y;
    if ((da > 0 && db < 0) || (da < 0 && db > 0)) {
      const t = da / (da - db);
      expanded.push({ x: a.x + (b.x - a.x) * t, y: zeroY });
    }
    expanded.push({ ...b });
  }

  const posRunPolys: string[] = [];
  const negRunPolys: string[] = [];

  const flushRun = (run: Point2D[], sign: 1 | -1) => {
    if (run.length < 2) return;
    const parts: string[] = [];
    const first = run[0];
    const last = run[run.length - 1];
    parts.push(`M${fmtPt(first.x, zeroY)}`);
    if (Math.abs(first.y - zeroY) > 0.05) {
      parts.push(`L${fmtPt(first.x, first.y)}`);
    }
    for (let i = 1; i < run.length - 1; i++) {
      parts.push(`L${fmtPt(run[i].x, run[i].y)}`);
    }
    if (Math.abs(last.y - zeroY) > 0.05) {
      parts.push(`L${fmtPt(last.x, last.y)}`);
      parts.push(`L${fmtPt(last.x, zeroY)}`);
    } else {
      parts.push(`L${fmtPt(last.x, zeroY)}`);
    }
    parts.push("Z");
    const target = sign === 1 ? posRunPolys : negRunPolys;
    target.push(parts.join(" "));
  };

  let curRun: Point2D[] = [];
  let curSign: 0 | 1 | -1 = 0;

  for (let i = 0; i < expanded.length - 1; i++) {
    const a = expanded[i];
    const b = expanded[i + 1];
    const midDelta = zeroY - (a.y + b.y) * 0.5;
    const segSign: 0 | 1 | -1 = Math.abs(midDelta) <= 0.05 ? 0 : midDelta > 0 ? 1 : -1;

    if (segSign === 0) {
      if (curSign !== 0) {
        flushRun(curRun, curSign);
        curRun = [];
        curSign = 0;
      }
      continue;
    }

    if (segSign === curSign) {
      curRun.push(b);
    } else {
      if (curSign !== 0) flushRun(curRun, curSign);
      curSign = segSign;
      curRun = [a, b];
    }
  }
  if (curSign !== 0) flushRun(curRun, curSign);

  return {
    posPath: posRunPolys.join(" "),
    negPath: negRunPolys.join(" "),
  };
}

/**
 * Computes instantaneous response slope (dOut / dIn) around `inputX` safely.
 */
export function computeLocalSlope(samples: readonly Point2D[], inputX: number): number {
  if (samples.length < 2 || !Number.isFinite(inputX)) return 0;
  const x = clamp01(inputX);
  let idx = 0;
  for (let i = 0; i < samples.length - 1; i++) {
    if (samples[i].x <= x) idx = i;
  }
  const a = samples[idx];
  const b = samples[Math.min(samples.length - 1, idx + 1)];
  const dx = b.x - a.x;
  if (Math.abs(dx) < 1e-6) return 0;
  const slope = (b.y - a.y) / dx;
  return Number.isFinite(slope) ? Math.max(-25, Math.min(25, slope)) : 0;
}

/**
 * Builds a closed polygon spanning between an upper/primary point sequence
 * and a lower/reference point sequence (in SVG pixel coordinates).
 */
export function buildDeviationBandPath(
  curveA: readonly Point2D[],
  curveB: readonly Point2D[],
): string {
  if (curveA.length < 2 || curveB.length < 2) return "";
  const cmds: string[] = [`M${fmtPt(curveA[0].x, curveA[0].y)}`];
  for (let i = 1; i < curveA.length; i++) {
    cmds.push(`L${fmtPt(curveA[i].x, curveA[i].y)}`);
  }
  for (let i = curveB.length - 1; i >= 0; i--) {
    cmds.push(`L${fmtPt(curveB[i].x, curveB[i].y)}`);
  }
  cmds.push("Z");
  return cmds.join(" ");
}
