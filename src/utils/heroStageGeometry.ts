import { decodeDs5Buttons, type DecodedDs5Buttons } from "../ds5Buttons.ts";

export type HeroPressedState = DecodedDs5Buttons;

/** Bounds any incoming axis scalar safely to [-1, 1], rejecting NaN/Infinity. */
export function clampNorm(value: unknown): number {
  if (typeof value !== "number" || !Number.isFinite(value)) return 0;
  if (value > 1) return 1;
  if (value < -1) return -1;
  return value;
}

/** Computes bounded thumbstick cap SVG offset `(dx, dy)` in pixels. */
export function computeStickCapOffset(
  normX: unknown,
  normY: unknown,
  maxOffsetPx = 9
): { dx: number; dy: number } {
  const x = clampNorm(normX);
  const y = clampNorm(normY);
  const bound = typeof maxOffsetPx === "number" && Number.isFinite(maxOffsetPx) ? maxOffsetPx : 9;
  return {
    dx: Math.round(x * bound * 100) / 100,
    dy: Math.round(y * bound * 100) / 100,
  };
}

/** Converts normalized trigger deflection [0, 1] cleanly into [0, 100]. */
export function computeTriggerFillPct(norm: unknown): number {
  if (typeof norm !== "number" || !Number.isFinite(norm)) return 0;
  return Math.round(Math.min(1, Math.max(0, norm)) * 100);
}

/** Converts an RGB byte tuple cleanly into #rrggbb with theme fallback. */
export function resolveHeroLedHex(
  rgb: [number, number, number] | null | undefined,
  accentFallback = "#e5484d"
): string {
  if (!Array.isArray(rgb) || rgb.length < 3) return accentFallback;
  const toByteHex = (ch: unknown) => {
    const n = typeof ch === "number" && Number.isFinite(ch) ? Math.min(255, Math.max(0, Math.round(ch))) : 0;
    return n.toString(16).padStart(2, "0");
  };
  return `#${toByteHex(rgb[0])}${toByteHex(rgb[1])}${toByteHex(rgb[2])}`;
}

export function buildHeroPressedState(rawButtons = 0x0008, rawSpecial = 0): HeroPressedState {
  return decodeDs5Buttons(rawButtons, rawSpecial);
}
