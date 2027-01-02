import type {
  AngleCorrectionConfig,
  AngleMapEntry,
  AngleSnapMode,
  BitZoneActivationMode,
  BitZoneInputMask,
  BumperConfig,
  CurveMode,
  CurvePoint,
  DeadzoneConfig,
  DeadzoneMode,
  DirectionalBitMode,
  FilterUiMode,
  GyroActivationMode,
  GyroConfig,
  GyroOutputMode,
  GyroSpace,
  GyroStickBlend,
  HairTriggerMode,
  LightbarConfig,
  LightbarMode,
  OutputMode,
  PhysicalTriggerStop,
  PointAdjMode,
  PointAdjustmentConfig,
  ProfileState,
  RadialBitZone,
  RcFilterConfig,
  ShapingMode,
  SnapbackFilterConfig,
  StickBitZoneLayer,
  StickBitZonesConfig,
  StickConfig,
  TriggerConfig,
} from "../types";

export const SHARE_CODE_PREFIX = "DS5C1:";
const MAX_CODE_CHARS = 16_384;
const MAX_INFLATED_BYTES = 65_536;
const DANGEROUS_KEYS = new Set(["__proto__", "constructor", "prototype"]);

export type ShareStickConfig = Omit<StickConfig, "calibration">;
export type ShareGyroConfig = Omit<GyroConfig, "calibration">;

export interface DecodedSharePayload {
  name: string;
  gameTag?: string;
  output_mode: OutputMode;
  left_stick: ShareStickConfig;
  right_stick: ShareStickConfig;
  left_trigger: TriggerConfig;
  right_trigger: TriggerConfig;
  left_bumper: BumperConfig;
  right_bumper: BumperConfig;
  gyro: ShareGyroConfig;
  lightbar: LightbarConfig;
}

export interface DecodedShareSummary {
  curveType: CurveMode["type"];
  deadzoneInnerPct: number;
  rcSummary: string;
  pointAdjPct: number | null;
  bitZonesEnabled: boolean;
  gyroEnabled: boolean;
}

export type ShareCodeErrorCode =
  | "empty"
  | "payload_too_large"
  | "invalid_format"
  | "checksum_mismatch"
  | "unsupported_version"
  | "corrupt_payload";

export type DecodedShareCodeResult =
  | { ok: true; payload: DecodedSharePayload; summary: DecodedShareSummary }
  | { ok: false; errorCode: ShareCodeErrorCode };

function buildBasicAngleMapDefault(): AngleMapEntry[] {
  return Array.from({ length: 8 }, (_, i) => {
    const deg = i * 45;
    return { input: deg, output: deg, deadzone: 0, enabled: true };
  });
}

function buildUserAngleMapDefault(): AngleMapEntry[] {
  return Array.from({ length: 8 }, () => ({
    input: 0,
    output: 0,
    deadzone: 0,
    enabled: false,
  }));
}

function createBaseLayer(combat = false): StickBitZoneLayer {
  return {
    radial_enabled: combat,
    radial_count: 3,
    radial_zones: combat
      ? [
          { end_pct: 0.6, bits: null },
          { end_pct: 0.82, bits: 14 },
          { end_pct: 1.0, bits: 12 },
          { end_pct: 1.0, bits: null },
        ]
      : [
          { end_pct: 0.5, bits: 14 },
          { end_pct: 0.75, bits: 12 },
          { end_pct: 1.0, bits: 10 },
          { end_pct: 1.0, bits: null },
        ],
    blend_width: 0.04,
    directional_enabled: false,
    directional_mode: "one_by_one",
    dir_bits: [null, null, null, null, null, null, null, null],
    straight_pct: 0.7,
  };
}

function createBaseBitZones(): StickBitZonesConfig {
  return {
    enabled: false,
    base: createBaseLayer(false),
    combat_enabled: false,
    combat_activation: "ads_or_firing",
    combat_sources: {
      ads_l1: true,
      ads_l2: true,
      fire_r1: true,
      fire_r2: true,
    },
    combat_blend_ms: 20,
    combat: createBaseLayer(true),
  };
}

function createBaseShareStick(): ShareStickConfig {
  return {
    deadzone: { mode: "radial", inner: 0.02, outer: 1.0, anti_inner: 0.0, anti_outer: 1.0 },
    curve_mode: { type: "linear" },
    control_points: [
      { x: 0.25, y: 0.25 },
      { x: 0.5, y: 0.5 },
      { x: 0.75, y: 0.75 },
    ],
    shaping: "circular",
    invert_x: false,
    invert_y: false,
    quantization_bits: 12,
    anti_jitter: 0,
    rc_filter: {
      enabled: true,
      mode: "simple",
      filter_value: 0,
      idle_value: -400,
      p1_vel: 5,
      p1_value: -370,
      p2_vel: 10,
      p2_value: -350,
      max_speed_value: -320,
      time_constant_ms: 8.0,
      micro_threshold: 0.012,
    },
    snapback_filter: {
      enabled: false,
      mode: "simple",
      strength: 16,
      sensitivity: 16,
      time_ticks: 5,
      rc_filter: 16,
    },
    angle_correction: {
      enabled: false,
      angle_offset: 0,
      angle_snap: "off",
      snap_width: 4,
      basic_map: buildBasicAngleMapDefault(),
      user_map_count: 0,
      user_map: buildUserAngleMapDefault(),
    },
    x_scale: 1.0,
    y_scale: 1.0,
    point_adjustment: { enabled: false, x_offset: 0, y_offset: 0, mode: "always" },
    aa_boost: 0,
    bit_zones: createBaseBitZones(),
  };
}

function createBaseTrigger(): TriggerConfig {
  return {
    deadzone: { mode: "radial", inner: 0.02, outer: 0.98, anti_inner: 0.0, anti_outer: 1.0 },
    curve_mode: { type: "linear" },
    control_points: [
      { x: 0.25, y: 0.25 },
      { x: 0.5, y: 0.5 },
      { x: 0.75, y: 0.75 },
    ],
    hair_mode: "off",
    actuation_point: 0.03,
    fixed_max: 0.03,
    rapid_press_delta: 0.02,
    rapid_release_delta: 0.06,
    physical_stop: "off",
    hysteresis: 0.005,
    min_pulse_ms: 0,
    release_hold_ms: 0,
    turbo_enabled: false,
    turbo_rate_hz: 16,
    turbo_duty_pct: 50,
    continuous_trigger: false,
  };
}

function createBaseBumper(): BumperConfig {
  return {
    stabilizer_enabled: true,
    press_deadzone_ms: 0,
    anti_deadzone_ms: 12,
    release_hold_ms: 6,
    chatter_guard_ms: 0,
    turbo_enabled: false,
    turbo_rate_hz: 20,
    turbo_duty_pct: 50,
    continuous_trigger: false,
  };
}

function createBaseShareGyro(): ShareGyroConfig {
  return {
    enabled: false,
    output_mode: "stick_fusion",
    activation: "while_ads",
    space: "player_space",
    sens_x: 1.5,
    sens_y: 1.35,
    invert_x: false,
    invert_y: false,
    tightening_dps: 1.2,
    smoothing_ms: 0,
    accel_curve: 0.25,
    stick_max_dps: 140,
    stick_anti_deadzone: 0.06,
    stick_curve_power: 1.0,
    stick_blend_mode: "additive",
    mouse_counts_per_deg: 12,
    mouse_fov_scale: 0.75,
    auto_bias_drift: true,
  };
}

function createBaseLightbar(): LightbarConfig {
  return {
    mode: "static",
    color: [56, 189, 248],
    secondary: [252, 87, 94],
    brightness_pct: 85,
    speed_pct: 50,
    player_leds: 4,
  };
}

const BASE_DEFAULTS = {
  stick: createBaseShareStick(),
  trigger: createBaseTrigger(),
  bumper: createBaseBumper(),
  gyro: createBaseShareGyro(),
  lightbar: createBaseLightbar(),
};

const CRC_TABLE = (() => {
  const tbl = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    tbl[i] = c >>> 0;
  }
  return tbl;
})();

function crc32Hex(bytes: Uint8Array): string {
  let crc = 0xffffffff;
  for (let i = 0; i < bytes.length; i++) {
    crc = CRC_TABLE[(crc ^ bytes[i]) & 0xff] ^ (crc >>> 8);
  }
  return ((crc ^ 0xffffffff) >>> 0).toString(16).padStart(8, "0");
}

function toBase64Url(bytes: Uint8Array): string {
  let bin = "";
  const chunk = 0x4000;
  for (let i = 0; i < bytes.length; i += chunk) {
    bin += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
}

function fromBase64Url(str: string): Uint8Array | null {
  const padded = str.replace(/-/g, "+").replace(/_/g, "/") + "===".slice((str.length + 3) % 4);
  try {
    const bin = atob(padded);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) {
      out[i] = bin.charCodeAt(i);
    }
    return out;
  } catch {
    return null;
  }
}

async function deflateRaw(input: Uint8Array): Promise<Uint8Array> {
  const cs = new CompressionStream("deflate-raw");
  const readPromise = new Response(cs.readable).arrayBuffer();
  const writer = cs.writable.getWriter();
  const writePromise = writer.write(input as unknown as BufferSource).then(() => writer.close());
  const [buf] = await Promise.all([readPromise, writePromise]);
  return new Uint8Array(buf);
}

async function inflateRawBounded(
  compressed: Uint8Array,
  maxBytes: number
): Promise<{ ok: true; data: Uint8Array } | { ok: false; errorCode: ShareCodeErrorCode }> {
  const ds = new DecompressionStream("deflate-raw");
  const writer = ds.writable.getWriter();
  const writePromise = writer.write(compressed as unknown as BufferSource).then(() => writer.close()).catch(() => {});
  const reader = ds.readable.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      if (!value) continue;
      total += value.byteLength;
      if (total > maxBytes) {
        await reader.cancel().catch(() => {});
        return { ok: false, errorCode: "payload_too_large" };
      }
      chunks.push(value);
    }
  } catch {
    return { ok: false, errorCode: "corrupt_payload" };
  } finally {
    await writePromise;
  }
  const merged = new Uint8Array(total);
  let offset = 0;
  for (const c of chunks) {
    merged.set(c, offset);
    offset += c.byteLength;
  }
  return { ok: true, data: merged };
}

function isPlainRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

function stripDangerousKeys(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map((item) => stripDangerousKeys(item));
  }
  if (!isPlainRecord(value)) {
    return value;
  }
  const out: Record<string, unknown> = {};
  for (const key of Object.keys(value)) {
    if (DANGEROUS_KEYS.has(key)) continue;
    out[key] = stripDangerousKeys(value[key]);
  }
  return out;
}

function deepEqualJson(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (Array.isArray(a) && Array.isArray(b)) {
    if (a.length !== b.length) return false;
    return a.every((item, idx) => deepEqualJson(item, b[idx]));
  }
  if (isPlainRecord(a) && isPlainRecord(b)) {
    const keysA = Object.keys(a);
    const keysB = Object.keys(b);
    if (keysA.length !== keysB.length) return false;
    return keysA.every((k) => Object.prototype.hasOwnProperty.call(b, k) && deepEqualJson(a[k], b[k]));
  }
  return false;
}

function diffAgainstDefault(current: Record<string, unknown>, base: Record<string, unknown>): Record<string, unknown> {
  const diff: Record<string, unknown> = {};
  for (const key of Object.keys(current)) {
    const curVal = current[key];
    const baseVal = base[key];
    if (curVal === undefined) continue;
    if (isPlainRecord(curVal) && isPlainRecord(baseVal)) {
      const nested = diffAgainstDefault(curVal, baseVal);
      if (Object.keys(nested).length > 0) {
        diff[key] = nested;
      }
    } else if (!deepEqualJson(curVal, baseVal)) {
      diff[key] = curVal;
    }
  }
  return diff;
}

function sanitizeTextLabel(raw: unknown, maxLen: number, fallback: string): string {
  if (typeof raw !== "string") return fallback;
  let clean = "";
  for (const ch of raw) {
    const cp = ch.codePointAt(0) ?? 0;
    if (cp >= 0x20 && cp !== 0x7f) {
      clean += ch;
    }
  }
  clean = Array.from(clean.trim()).slice(0, maxLen).join("").trim();
  return clean || fallback;
}

function numIn(raw: unknown, min: number, max: number, fallback: number): number {
  const n = typeof raw === "number" ? raw : Number.NaN;
  if (!Number.isFinite(n)) return fallback;
  return Math.min(max, Math.max(min, n));
}

function intIn(raw: unknown, min: number, max: number, fallback: number): number {
  const n = typeof raw === "number" ? Math.round(raw) : Number.NaN;
  if (!Number.isFinite(n)) return fallback;
  return Math.min(max, Math.max(min, n));
}

function boolOr(raw: unknown, fallback: boolean): boolean {
  return typeof raw === "boolean" ? raw : fallback;
}

function enumIn<T extends string>(raw: unknown, allowed: readonly T[], fallback: T): T {
  return typeof raw === "string" && (allowed as readonly string[]).includes(raw) ? (raw as T) : fallback;
}

function sanitizeDeadzone(raw: unknown, def: DeadzoneConfig): DeadzoneConfig {
  const r = isPlainRecord(raw) ? raw : {};
  const mode = enumIn<DeadzoneMode>(r.mode, ["radial", "axial"], def.mode);
  const inner = numIn(r.inner, 0, 0.49, def.inner);
  const outer = numIn(r.outer, Math.min(1, inner + 0.05), 1.0, def.outer);
  const antiInner = numIn(r.anti_inner, 0, 0.49, def.anti_inner);
  const antiOuter = numIn(r.anti_outer, Math.min(1, antiInner + 0.05), 1.0, def.anti_outer);
  return { mode, inner, outer, anti_inner: antiInner, anti_outer: antiOuter };
}

function sanitizeCurveMode(raw: unknown, def: CurveMode): CurveMode {
  if (!isPlainRecord(raw)) return { ...def };
  const t = raw.type;
  if (t === "linear") return { type: "linear" };
  if (t === "concave" || t === "convex" || t === "custom") {
    return { type: t, curvature: numIn(raw.curvature, 0, 1, 0.5) };
  }
  return { ...def };
}

function sanitizeControlPoints(raw: unknown, def: CurvePoint[]): CurvePoint[] {
  if (!Array.isArray(raw)) return def.map((p) => ({ ...p }));
  const pts: CurvePoint[] = [];
  for (const item of raw.slice(0, 8)) {
    if (!isPlainRecord(item)) continue;
    pts.push({
      x: numIn(item.x, 0.01, 0.99, 0.5),
      y: numIn(item.y, 0, 1, 0.5),
    });
  }
  pts.sort((a, b) => a.x - b.x);
  let prevX = 0;
  let prevY = 0;
  const monotonic: CurvePoint[] = [];
  for (const pt of pts) {
    const x = Math.min(0.999, Math.max(prevX + 0.001, pt.x));
    if (x >= 0.999) continue;
    const y = Math.min(1, Math.max(prevY, pt.y));
    monotonic.push({ x, y });
    prevX = x;
    prevY = y;
  }
  return monotonic;
}

function sanitizeRcFilter(raw: unknown, def: RcFilterConfig): RcFilterConfig {
  const r = isPlainRecord(raw) ? raw : {};
  const p1Vel = intIn(r.p1_vel, 1, 126, def.p1_vel);
  const p2Vel = intIn(r.p2_vel, Math.min(127, p1Vel + 1), 127, Math.max(p1Vel + 1, def.p2_vel));
  return {
    enabled: boolOr(r.enabled, def.enabled),
    mode: enumIn<FilterUiMode>(r.mode, ["simple", "advanced"], def.mode),
    filter_value: intIn(r.filter_value, -500, 500, def.filter_value),
    idle_value: intIn(r.idle_value, -500, 500, def.idle_value),
    p1_vel: p1Vel,
    p1_value: intIn(r.p1_value, -500, 500, def.p1_value),
    p2_vel: p2Vel,
    p2_value: intIn(r.p2_value, -500, 500, def.p2_value),
    max_speed_value: intIn(r.max_speed_value, -500, 500, def.max_speed_value),
    time_constant_ms: numIn(r.time_constant_ms, 0, 50, def.time_constant_ms),
    micro_threshold: numIn(r.micro_threshold, 0, 0.25, def.micro_threshold),
  };
}

function sanitizeSnapback(raw: unknown, def: SnapbackFilterConfig): SnapbackFilterConfig {
  const r = isPlainRecord(raw) ? raw : {};
  return {
    enabled: boolOr(r.enabled, def.enabled),
    mode: enumIn<FilterUiMode>(r.mode, ["simple", "advanced"], def.mode),
    strength: intIn(r.strength, 0, 100, def.strength),
    sensitivity: intIn(r.sensitivity, 1, 100, def.sensitivity),
    time_ticks: intIn(r.time_ticks, 1, 50, def.time_ticks),
    rc_filter: intIn(r.rc_filter, 0, 100, def.rc_filter),
  };
}

function sanitizeAngleMapEntries(raw: unknown, def: AngleMapEntry[], maxLen: number): AngleMapEntry[] {
  if (!Array.isArray(raw) || raw.length === 0) return def.map((e) => ({ ...e }));
  const entries: AngleMapEntry[] = [];
  for (let i = 0; i < Math.min(maxLen, raw.length); i++) {
    const item = raw[i];
    const fb = def[i] ?? { input: 0, output: 0, deadzone: 0, enabled: false };
    if (!isPlainRecord(item)) {
      entries.push({ ...fb });
      continue;
    }
    entries.push({
      input: numIn(item.input, -360, 360, fb.input),
      output: numIn(item.output, -360, 360, fb.output),
      deadzone: numIn(item.deadzone, 0, 45, fb.deadzone),
      enabled: boolOr(item.enabled, fb.enabled),
    });
  }
  return entries;
}

function sanitizeAngleCorrection(raw: unknown, def: AngleCorrectionConfig): AngleCorrectionConfig {
  const r = isPlainRecord(raw) ? raw : {};
  return {
    enabled: boolOr(r.enabled, def.enabled),
    angle_offset: numIn(r.angle_offset, -45, 45, def.angle_offset),
    angle_snap: enumIn<AngleSnapMode>(r.angle_snap, ["off", "cardinal", "octagonal"], def.angle_snap),
    snap_width: numIn(r.snap_width, 0, 15, def.snap_width),
    basic_map: sanitizeAngleMapEntries(r.basic_map, def.basic_map, 32),
    user_map_count: intIn(r.user_map_count, 0, 8, def.user_map_count),
    user_map: sanitizeAngleMapEntries(r.user_map, def.user_map, 32),
  };
}

function sanitizePointAdjustment(raw: unknown, def: PointAdjustmentConfig): PointAdjustmentConfig {
  const r = isPlainRecord(raw) ? raw : {};
  return {
    enabled: boolOr(r.enabled, def.enabled),
    x_offset: numIn(r.x_offset, -0.2, 0.2, def.x_offset),
    y_offset: numIn(r.y_offset, -0.2, 0.2, def.y_offset),
    mode: enumIn<PointAdjMode>(r.mode, ["always", "while_ads", "while_firing", "ads_and_firing"], def.mode),
  };
}

function sanitizeBitLayer(raw: unknown, def: StickBitZoneLayer): StickBitZoneLayer {
  const r = isPlainRecord(raw) ? raw : {};
  const count = intIn(r.radial_count, 1, 4, def.radial_count);
  const rawZones = Array.isArray(r.radial_zones) ? r.radial_zones : [];
  const zones: [RadialBitZone, RadialBitZone, RadialBitZone, RadialBitZone] = [0, 1, 2, 3].map((idx) => {
    const z = rawZones[idx];
    const fb = def.radial_zones[idx];
    if (!isPlainRecord(z)) return { ...fb };
    return {
      end_pct: numIn(z.end_pct, 0.05, 1.0, fb.end_pct),
      bits: z.bits === undefined ? fb.bits : z.bits === null ? null : intIn(z.bits, 2, 16, fb.bits ?? 12),
    };
  }) as [RadialBitZone, RadialBitZone, RadialBitZone, RadialBitZone];

  const activeSlice = zones.slice(0, count).sort((a, b) => a.end_pct - b.end_pct);
  for (let i = 0; i < count; i++) zones[i] = activeSlice[i];
  zones[count - 1].end_pct = 1.0;
  for (let i = count; i < 4; i++) zones[i].end_pct = 1.0;

  const rawDirBits = Array.isArray(r.dir_bits) ? r.dir_bits : [];
  const dirBits = Array.from({ length: 8 }, (_, i) => {
    const b = rawDirBits[i];
    if (b === null || b === undefined) return null;
    return intIn(b, 2, 16, 12);
  }) as StickBitZoneLayer["dir_bits"];

  return {
    radial_enabled: boolOr(r.radial_enabled, def.radial_enabled),
    radial_count: count,
    radial_zones: zones,
    blend_width: numIn(r.blend_width, 0, 0.1, def.blend_width),
    directional_enabled: boolOr(r.directional_enabled, def.directional_enabled),
    directional_mode: enumIn<DirectionalBitMode>(r.directional_mode, ["one_by_one", "in_pairs"], def.directional_mode),
    dir_bits: dirBits,
    straight_pct: numIn(r.straight_pct, 0, 1, def.straight_pct),
  };
}

function sanitizeBitZones(raw: unknown, def: StickBitZonesConfig): StickBitZonesConfig {
  const r = isPlainRecord(raw) ? raw : {};
  const srcRaw = isPlainRecord(r.combat_sources) ? r.combat_sources : {};
  const sources: BitZoneInputMask = {
    ads_l1: boolOr(srcRaw.ads_l1, def.combat_sources.ads_l1),
    ads_l2: boolOr(srcRaw.ads_l2, def.combat_sources.ads_l2),
    fire_r1: boolOr(srcRaw.fire_r1, def.combat_sources.fire_r1),
    fire_r2: boolOr(srcRaw.fire_r2, def.combat_sources.fire_r2),
  };
  return {
    enabled: boolOr(r.enabled, def.enabled),
    base: sanitizeBitLayer(r.base, def.base),
    combat_enabled: boolOr(r.combat_enabled, def.combat_enabled),
    combat_activation: enumIn<BitZoneActivationMode>(
      r.combat_activation,
      ["always", "while_ads", "while_firing", "ads_or_firing", "ads_and_firing"],
      def.combat_activation
    ),
    combat_sources: sources,
    combat_blend_ms: numIn(r.combat_blend_ms, 0, 60, def.combat_blend_ms),
    combat: sanitizeBitLayer(r.combat, def.combat),
  };
}

function sanitizeStick(raw: unknown): ShareStickConfig {
  const def = BASE_DEFAULTS.stick;
  const r = isPlainRecord(raw) ? raw : {};
  const quantRaw = r.quantization_bits;
  const quantization_bits = quantRaw === null ? null : intIn(quantRaw, 8, 12, def.quantization_bits ?? 12);
  return {
    deadzone: sanitizeDeadzone(r.deadzone, def.deadzone),
    curve_mode: sanitizeCurveMode(r.curve_mode, def.curve_mode),
    control_points: sanitizeControlPoints(r.control_points, def.control_points),
    shaping: enumIn<ShapingMode>(r.shaping, ["circular", "raw_square"], def.shaping),
    invert_x: boolOr(r.invert_x, def.invert_x),
    invert_y: boolOr(r.invert_y, def.invert_y),
    quantization_bits,
    anti_jitter: numIn(r.anti_jitter, 0, 1, def.anti_jitter),
    rc_filter: sanitizeRcFilter(r.rc_filter, def.rc_filter),
    snapback_filter: sanitizeSnapback(r.snapback_filter, def.snapback_filter),
    angle_correction: sanitizeAngleCorrection(r.angle_correction, def.angle_correction),
    x_scale: numIn(r.x_scale, 0.5, 1.5, def.x_scale),
    y_scale: numIn(r.y_scale, 0.5, 1.5, def.y_scale),
    point_adjustment: sanitizePointAdjustment(r.point_adjustment, def.point_adjustment!),
    aa_boost: numIn(r.aa_boost, 0, 1, def.aa_boost ?? 0),
    bit_zones: sanitizeBitZones(r.bit_zones, def.bit_zones!),
  };
}

function sanitizeTrigger(raw: unknown): TriggerConfig {
  const def = BASE_DEFAULTS.trigger;
  const r = isPlainRecord(raw) ? raw : {};
  return {
    deadzone: sanitizeDeadzone(r.deadzone, def.deadzone),
    curve_mode: sanitizeCurveMode(r.curve_mode, def.curve_mode),
    control_points: sanitizeControlPoints(r.control_points, def.control_points),
    hair_mode: enumIn<HairTriggerMode>(r.hair_mode, ["off", "fixed", "adaptive"], def.hair_mode),
    actuation_point: numIn(r.actuation_point, 0.005, 0.95, def.actuation_point),
    fixed_max: numIn(r.fixed_max, 0.005, 1.0, def.fixed_max),
    rapid_press_delta: numIn(r.rapid_press_delta, 0.01, 0.3, def.rapid_press_delta),
    rapid_release_delta: numIn(r.rapid_release_delta, 0.03, 0.3, def.rapid_release_delta),
    physical_stop: enumIn<PhysicalTriggerStop>(
      r.physical_stop,
      ["off", "clicky_snap", "light_wall", "firm_wall"],
      def.physical_stop
    ),
    hysteresis: numIn(r.hysteresis, 0, 0.05, def.hysteresis),
    min_pulse_ms: numIn(r.min_pulse_ms, 0, 40, def.min_pulse_ms),
    release_hold_ms: numIn(r.release_hold_ms, 0, 40, def.release_hold_ms),
    turbo_enabled: boolOr(r.turbo_enabled, def.turbo_enabled ?? false),
    turbo_rate_hz: numIn(r.turbo_rate_hz, 1, 30, def.turbo_rate_hz ?? 16),
    turbo_duty_pct: numIn(r.turbo_duty_pct, 25, 75, def.turbo_duty_pct ?? 50),
    continuous_trigger: boolOr(r.continuous_trigger, def.continuous_trigger ?? false),
  };
}

function sanitizeBumper(raw: unknown): BumperConfig {
  const def = BASE_DEFAULTS.bumper;
  const r = isPlainRecord(raw) ? raw : {};
  return {
    stabilizer_enabled: boolOr(r.stabilizer_enabled, def.stabilizer_enabled),
    press_deadzone_ms: numIn(r.press_deadzone_ms, 0, 30, def.press_deadzone_ms),
    anti_deadzone_ms: numIn(r.anti_deadzone_ms, 0, 60, def.anti_deadzone_ms),
    release_hold_ms: numIn(r.release_hold_ms, 0, 60, def.release_hold_ms),
    chatter_guard_ms: numIn(r.chatter_guard_ms, 0, 20, def.chatter_guard_ms),
    turbo_enabled: boolOr(r.turbo_enabled, def.turbo_enabled ?? false),
    turbo_rate_hz: numIn(r.turbo_rate_hz, 1, 30, def.turbo_rate_hz ?? 20),
    turbo_duty_pct: numIn(r.turbo_duty_pct, 25, 75, def.turbo_duty_pct ?? 50),
    continuous_trigger: boolOr(r.continuous_trigger, def.continuous_trigger ?? false),
  };
}

function sanitizeGyro(raw: unknown): ShareGyroConfig {
  const def = BASE_DEFAULTS.gyro;
  const r = isPlainRecord(raw) ? raw : {};
  return {
    enabled: boolOr(r.enabled, def.enabled),
    output_mode: enumIn<GyroOutputMode>(
      r.output_mode,
      ["off", "stick_fusion", "mouse_direct", "hybrid_ads_stick"],
      def.output_mode
    ),
    activation: enumIn<GyroActivationMode>(
      r.activation,
      ["always", "while_ads", "while_firing", "ads_or_firing", "ads_and_firing", "touchpad_hold"],
      def.activation
    ),
    space: enumIn<GyroSpace>(r.space, ["player_space", "local_yaw", "local_roll"], def.space),
    sens_x: numIn(r.sens_x, 0.05, 16, def.sens_x),
    sens_y: numIn(r.sens_y, 0.05, 16, def.sens_y),
    invert_x: boolOr(r.invert_x, def.invert_x),
    invert_y: boolOr(r.invert_y, def.invert_y),
    tightening_dps: numIn(r.tightening_dps, 0, 5, def.tightening_dps),
    smoothing_ms: numIn(r.smoothing_ms, 0, 20, def.smoothing_ms),
    accel_curve: numIn(r.accel_curve, 0, 2, def.accel_curve),
    stick_max_dps: numIn(r.stick_max_dps, 15, 500, def.stick_max_dps),
    stick_anti_deadzone: numIn(r.stick_anti_deadzone, 0, 0.35, def.stick_anti_deadzone),
    stick_curve_power: numIn(r.stick_curve_power, 0.4, 2, def.stick_curve_power),
    stick_blend_mode: enumIn<GyroStickBlend>(r.stick_blend_mode, ["additive", "max_priority"], def.stick_blend_mode),
    mouse_counts_per_deg: numIn(r.mouse_counts_per_deg, 0.1, 100, def.mouse_counts_per_deg),
    mouse_fov_scale: numIn(r.mouse_fov_scale, 0.2, 2, def.mouse_fov_scale),
    auto_bias_drift: boolOr(r.auto_bias_drift, def.auto_bias_drift),
  };
}

function sanitizeLightbar(raw: unknown): LightbarConfig {
  const def = BASE_DEFAULTS.lightbar;
  const r = isPlainRecord(raw) ? raw : {};
  const c1 = Array.isArray(r.color) && r.color.length === 3 ? r.color : def.color;
  const c2 = Array.isArray(r.secondary) && r.secondary.length === 3 ? r.secondary : def.secondary;
  return {
    mode: enumIn<LightbarMode>(
      r.mode,
      ["off", "static", "breathing", "rainbow", "dual_pulse", "reactive_aim"],
      def.mode
    ),
    color: [intIn(c1[0], 0, 255, def.color[0]), intIn(c1[1], 0, 255, def.color[1]), intIn(c1[2], 0, 255, def.color[2])],
    secondary: [
      intIn(c2[0], 0, 255, def.secondary[0]),
      intIn(c2[1], 0, 255, def.secondary[1]),
      intIn(c2[2], 0, 255, def.secondary[2]),
    ],
    brightness_pct: intIn(r.brightness_pct, 10, 100, def.brightness_pct),
    speed_pct: intIn(r.speed_pct, 10, 100, def.speed_pct),
    player_leds: intIn(r.player_leds, 0, 31, def.player_leds),
  };
}

function stripStickForShare(stick: StickConfig): Record<string, unknown> {
  const normalized = sanitizeStick(stick);
  return diffAgainstDefault(
    normalized as unknown as Record<string, unknown>,
    BASE_DEFAULTS.stick as unknown as Record<string, unknown>
  );
}

function buildSummary(payload: DecodedSharePayload): DecodedShareSummary {
  const rs = payload.right_stick;
  const rc = rs.rc_filter;
  const rcSummary = !rc.enabled
    ? "Bypass"
    : rc.mode === "advanced"
      ? `${rc.idle_value}→${rc.max_speed_value}`
      : `${rc.filter_value}`;
  const pa = rs.point_adjustment;
  return {
    curveType: rs.curve_mode.type,
    deadzoneInnerPct: Math.round(rs.deadzone.inner * 1000) / 10,
    rcSummary,
    pointAdjPct: pa?.enabled ? Math.round(pa.y_offset * 1000) / 10 : null,
    bitZonesEnabled: Boolean(rs.bit_zones?.enabled),
    gyroEnabled: payload.gyro.enabled && payload.gyro.output_mode !== "off",
  };
}

export async function encodeProfileShareCode(profile: ProfileState, gameTag?: string): Promise<string> {
  const wire: Record<string, unknown> = {
    v: 1,
    n: sanitizeTextLabel(profile.name, 64, "Shared Profile"),
  };
  const cleanGame = gameTag ? sanitizeTextLabel(gameTag, 36, "") : "";
  if (cleanGame) wire.g = cleanGame;
  if (profile.output_mode !== "virtual_ds4") wire.om = profile.output_mode;

  const ls = stripStickForShare(profile.left_stick);
  const rs = stripStickForShare(profile.right_stick);
  const lt = diffAgainstDefault(
    sanitizeTrigger(profile.left_trigger) as unknown as Record<string, unknown>,
    BASE_DEFAULTS.trigger as unknown as Record<string, unknown>
  );
  const rt = diffAgainstDefault(
    sanitizeTrigger(profile.right_trigger) as unknown as Record<string, unknown>,
    BASE_DEFAULTS.trigger as unknown as Record<string, unknown>
  );
  const lb = diffAgainstDefault(
    sanitizeBumper(profile.left_bumper) as unknown as Record<string, unknown>,
    BASE_DEFAULTS.bumper as unknown as Record<string, unknown>
  );
  const rb = diffAgainstDefault(
    sanitizeBumper(profile.right_bumper) as unknown as Record<string, unknown>,
    BASE_DEFAULTS.bumper as unknown as Record<string, unknown>
  );
  const gy = profile.gyro
    ? diffAgainstDefault(
        sanitizeGyro(profile.gyro) as unknown as Record<string, unknown>,
        BASE_DEFAULTS.gyro as unknown as Record<string, unknown>
      )
    : {};
  const li = profile.lightbar
    ? diffAgainstDefault(
        sanitizeLightbar(profile.lightbar) as unknown as Record<string, unknown>,
        BASE_DEFAULTS.lightbar as unknown as Record<string, unknown>
      )
    : {};

  if (Object.keys(ls).length > 0) wire.ls = ls;
  if (Object.keys(rs).length > 0) wire.rs = rs;
  if (Object.keys(lt).length > 0) wire.lt = lt;
  if (Object.keys(rt).length > 0) wire.rt = rt;
  if (Object.keys(lb).length > 0) wire.lb = lb;
  if (Object.keys(rb).length > 0) wire.rb = rb;
  if (Object.keys(gy).length > 0) wire.gy = gy;
  if (Object.keys(li).length > 0) wire.li = li;

  const rawJson = new TextEncoder().encode(JSON.stringify(wire));
  const compressed = await deflateRaw(rawJson);
  return `${SHARE_CODE_PREFIX}${toBase64Url(compressed)}.${crc32Hex(compressed)}`;
}

export async function decodeProfileShareCode(raw: string): Promise<DecodedShareCodeResult> {
  const preTrimmed = raw.trim().replace(/^["'`]+|["'`]+$/g, "").replace(/\s+/g, "");
  if (!preTrimmed) {
    return { ok: false, errorCode: "empty" };
  }
  if (preTrimmed.length > MAX_CODE_CHARS) {
    return { ok: false, errorCode: "payload_too_large" };
  }
  const m = /^DS5C1:([A-Za-z0-9_-]+)\.([0-9a-fA-F]{8})$/.exec(preTrimmed);
  if (!m) {
    return { ok: false, errorCode: "invalid_format" };
  }
  const compressed = fromBase64Url(m[1]);
  if (!compressed || compressed.byteLength === 0) {
    return { ok: false, errorCode: "invalid_format" };
  }
  if (crc32Hex(compressed) !== m[2].toLowerCase()) {
    return { ok: false, errorCode: "checksum_mismatch" };
  }

  const inflated = await inflateRawBounded(compressed, MAX_INFLATED_BYTES);
  if (!inflated.ok) {
    return inflated;
  }

  let parsedRaw: unknown;
  try {
    parsedRaw = JSON.parse(new TextDecoder().decode(inflated.data));
  } catch {
    return { ok: false, errorCode: "corrupt_payload" };
  }

  const clean = stripDangerousKeys(parsedRaw);
  if (!isPlainRecord(clean)) {
    return { ok: false, errorCode: "corrupt_payload" };
  }
  if (clean.v !== 1) {
    return { ok: false, errorCode: "unsupported_version" };
  }

  const gameClean = clean.g ? sanitizeTextLabel(clean.g, 36, "") : "";
  const payload: DecodedSharePayload = {
    name: sanitizeTextLabel(clean.n, 64, "Imported Profile"),
    ...(gameClean ? { gameTag: gameClean } : {}),
    output_mode: enumIn<OutputMode>(clean.om, ["virtual_ds4", "native_pass_through"], "virtual_ds4"),
    left_stick: sanitizeStick(clean.ls),
    right_stick: sanitizeStick(clean.rs),
    left_trigger: sanitizeTrigger(clean.lt),
    right_trigger: sanitizeTrigger(clean.rt),
    left_bumper: sanitizeBumper(clean.lb),
    right_bumper: sanitizeBumper(clean.rb),
    gyro: sanitizeGyro(clean.gy),
    lightbar: sanitizeLightbar(clean.li),
  };

  return {
    ok: true,
    payload,
    summary: buildSummary(payload),
  };
}

function clonePlain<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

export function buildProfileFromShareImport(
  receiverBase: ProfileState,
  decoded: DecodedSharePayload,
  overrideName?: string
): ProfileState {
  const finalName = overrideName ? sanitizeTextLabel(overrideName, 64, decoded.name) : decoded.name;
  const fallbackGyroCal = receiverBase.gyro?.calibration ?? {
    bias_dps: [0, 0, 0],
    noise_rms_dps: 0,
    calibrated: false,
  };
  return {
    name: finalName,
    output_mode: decoded.output_mode,
    left_stick: {
      ...clonePlain(decoded.left_stick),
      calibration: clonePlain(receiverBase.left_stick.calibration),
    },
    right_stick: {
      ...clonePlain(decoded.right_stick),
      calibration: clonePlain(receiverBase.right_stick.calibration),
    },
    left_trigger: clonePlain(decoded.left_trigger),
    right_trigger: clonePlain(decoded.right_trigger),
    left_bumper: clonePlain(decoded.left_bumper),
    right_bumper: clonePlain(decoded.right_bumper),
    gyro: {
      ...clonePlain(decoded.gyro),
      calibration: clonePlain(fallbackGyroCal),
    },
    lightbar: clonePlain(decoded.lightbar),
  };
}
