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

export interface TickArcMark {
  index: number;
  pct: number;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  angleDeg: number;
}

/**
 * Computes radial gauge tick endpoints evenly spaced along an angular sweep
 * (standard polar SVG degrees where `-90` is top 12-o'clock, increasing clockwise).
 */
export function computeTickArcMarks(
  count: number,
  opts: {
    cx?: number;
    cy?: number;
    innerR?: number;
    outerR?: number;
    startDeg?: number;
    sweepDeg?: number;
  } = {},
): TickArcMark[] {
  if (!Number.isFinite(count) || count < 1) return [];
  const total = Math.floor(count);
  const cx = opts.cx ?? 105;
  const cy = opts.cy ?? 105;
  const innerR = opts.innerR ?? 68;
  const outerR = opts.outerR ?? 80;
  const startDeg = opts.startDeg ?? -220;
  const sweepDeg = opts.sweepDeg ?? 260;

  const marks: TickArcMark[] = [];
  for (let i = 0; i < total; i++) {
    const pct = total <= 1 ? 0 : i / (total - 1);
    const angleDeg = startDeg + pct * sweepDeg;
    const rad = (angleDeg * Math.PI) / 180;
    const cos = Math.cos(rad);
    const sin = Math.sin(rad);
    marks.push({
      index: i,
      pct,
      x1: cx + innerR * cos,
      y1: cy + innerR * sin,
      x2: cx + outerR * cos,
      y2: cy + outerR * sin,
      angleDeg,
    });
  }
  return marks;
}

/**
 * Appends a normalized coordinate to a capped fading motion trail, returning
 * the existing trail reference unchanged when stationary jitter is below `minDelta`.
 */
export function appendTrailPoint(
  trail: readonly Point2D[],
  x: number,
  y: number,
  maxLen = 14,
  minDelta = 0.004,
): Point2D[] {
  if (!Number.isFinite(x) || !Number.isFinite(y) || maxLen < 1) {
    return trail as Point2D[];
  }
  const last = trail.length > 0 ? trail[trail.length - 1] : null;
  if (last && Math.hypot(x - last.x, y - last.y) < minDelta) {
    return trail as Point2D[];
  }
  const next = [...trail, { x, y }];
  return next.length > maxLen ? next.slice(next.length - maxLen) : next;
}

/**
 * Builds an SVG sector/annular wedge path around `compassDeg` (`0°` Up, `+90°` Right).
 */
export function buildDeadzoneWedgePath(
  cx: number,
  cy: number,
  rInner: number,
  rOuter: number,
  compassDeg: number,
  halfWidthDeg: number,
): string {
  if (
    !Number.isFinite(halfWidthDeg) ||
    halfWidthDeg <= 0.01 ||
    !Number.isFinite(rOuter) ||
    rOuter <= 0 ||
    rOuter <= rInner
  ) {
    return "";
  }
  const half = Math.min(89.5, halfWidthDeg);
  const a1 = ((compassDeg - half) * Math.PI) / 180;
  const a2 = ((compassDeg + half) * Math.PI) / 180;
  const ox1 = cx + rOuter * Math.sin(a1);
  const oy1 = cy - rOuter * Math.cos(a1);
  const ox2 = cx + rOuter * Math.sin(a2);
  const oy2 = cy - rOuter * Math.cos(a2);
  const large = half * 2 > 180 ? 1 : 0;

  if (rInner <= 0.5) {
    return `M${fmtPt(cx, cy)} L${fmtPt(ox1, oy1)} A${rOuter.toFixed(1)},${rOuter.toFixed(1)} 0 ${large} 1 ${fmtPt(ox2, oy2)} Z`;
  }
  const ix1 = cx + rInner * Math.sin(a1);
  const iy1 = cy - rInner * Math.cos(a1);
  const ix2 = cx + rInner * Math.sin(a2);
  const iy2 = cy - rInner * Math.cos(a2);
  return [
    `M${fmtPt(ix1, iy1)}`,
    `L${fmtPt(ox1, oy1)}`,
    `A${rOuter.toFixed(1)},${rOuter.toFixed(1)} 0 ${large} 1 ${fmtPt(ox2, oy2)}`,
    `L${fmtPt(ix2, iy2)}`,
    `A${rInner.toFixed(1)},${rInner.toFixed(1)} 0 ${large} 0 ${fmtPt(ix1, iy1)} Z`,
  ].join(" ");
}

/**
 * Evaluates peak-hold state transitions so partial trigger releases always
 * schedule a final decay timer down to the settled level instead of sticking.
 */
export function stepPeakHoldDecay(
  peakNorm: number,
  currentOut: number,
  hasActiveTimer: boolean,
): { nextPeak: number; shouldScheduleDecay: boolean } {
  const cur = Number.isFinite(currentOut) ? Math.max(0, Math.min(1, currentOut)) : 0;
  const peak = Number.isFinite(peakNorm) ? Math.max(0, Math.min(1, peakNorm)) : 0;
  if (cur >= peak && cur > 0.02) {
    return { nextPeak: cur, shouldScheduleDecay: true };
  }
  if (peak > cur + 0.025 && !hasActiveTimer) {
    return { nextPeak: peak, shouldScheduleDecay: true };
  }
  return { nextPeak: peak, shouldScheduleDecay: false };
}
