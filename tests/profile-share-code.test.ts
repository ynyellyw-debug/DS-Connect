import assert from "node:assert/strict";
import test from "node:test";
import type { ProfileState } from "../src/types.ts";
import { createPreviewBootstrap } from "../src/utils/previewFallback.ts";
import {
  buildProfileFromShareImport,
  decodeProfileShareCode,
  encodeProfileShareCode,
  SHARE_CODE_PREFIX,
} from "../src/utils/profileShareCode.ts";

function makeCustomProfile(): ProfileState {
  const base = structuredClone(createPreviewBootstrap().store.profiles[0]);
  base.name = "Apex Pred Beam v9";
  base.output_mode = "native_pass_through";
  base.right_stick.calibration = {
    center_x: 141.5,
    center_y: 118.25,
    min_x: 12,
    max_x: 244,
    min_y: 10,
    max_y: 245,
    neutral_trim_x: -1.8,
    neutral_trim_y: 2.4,
    up_scale: 1.07,
    down_scale: 0.94,
    left_scale: 1.02,
    right_scale: 0.96,
    rim_cal_enabled: true,
    rim_gains: new Array(32).fill(1.135),
  };
  base.left_stick.calibration = {
    ...base.right_stick.calibration,
    center_x: 119.0,
    center_y: 136.0,
  };
  base.right_stick.deadzone = {
    mode: "axial",
    inner: 0.035,
    outer: 0.97,
    anti_inner: 0.045,
    anti_outer: 0.99,
  };
  base.right_stick.curve_mode = { type: "custom", curvature: 0.62 };
  base.right_stick.control_points = [
    { x: 0.14, y: 0.19 },
    { x: 0.42, y: 0.48 },
    { x: 0.76, y: 0.84 },
  ];
  base.right_stick.shaping = "raw_square";
  base.right_stick.invert_x = true;
  base.right_stick.invert_y = true;
  base.right_stick.quantization_bits = 10;
  base.right_stick.anti_jitter = 0.22;
  base.right_stick.x_scale = 0.92;
  base.right_stick.y_scale = 1.16;
  base.right_stick.aa_boost = 0.68;
  base.right_stick.point_adjustment = {
    enabled: true,
    x_offset: -0.015,
    y_offset: 0.048,
    mode: "while_firing",
  };
  base.right_stick.rc_filter = {
    enabled: true,
    mode: "advanced",
    filter_value: 20,
    idle_value: 240,
    p1_vel: 5,
    p1_value: -20,
    p2_vel: 16,
    p2_value: -135,
    max_speed_value: -215,
    time_constant_ms: 5.8,
    micro_threshold: 0.004,
  };
  base.right_stick.snapback_filter = {
    enabled: true,
    mode: "advanced",
    strength: 14,
    sensitivity: 12,
    time_ticks: 4,
    rc_filter: 11,
  };
  base.right_stick.angle_correction.enabled = true;
  base.right_stick.angle_correction.angle_offset = -2.5;
  base.right_stick.angle_correction.angle_snap = "cardinal";
  base.right_stick.angle_correction.snap_width = 5.5;
  if (base.right_stick.bit_zones) {
    base.right_stick.bit_zones.enabled = true;
    base.right_stick.bit_zones.combat_enabled = true;
    base.right_stick.bit_zones.combat_activation = "ads_and_firing";
    base.right_stick.bit_zones.combat_sources = {
      ads_l1: true,
      ads_l2: false,
      fire_r1: true,
      fire_r2: true,
    };
  }
  base.right_trigger.hair_mode = "adaptive";
  base.right_trigger.rapid_press_delta = 0.035;
  base.right_bumper.turbo_enabled = true;
  base.right_bumper.turbo_rate_hz = 18;
  base.gyro = {
    ...base.gyro!,
    enabled: true,
    output_mode: "hybrid_ads_stick",
    sens_x: 2.25,
    sens_y: 1.9,
    calibration: {
      bias_dps: [2.45, -1.75, 0.85],
      noise_rms_dps: 0.42,
      calibrated: true,
    },
  };
  base.lightbar = {
    mode: "dual_pulse",
    color: [255, 64, 96],
    secondary: [0, 229, 255],
    brightness_pct: 72,
    speed_pct: 64,
    player_leds: 3,
  };
  return base;
}

async function compressRawWithCrc(jsonStr: string): Promise<string> {
  const rawBytes = new TextEncoder().encode(jsonStr);
  const cs = new CompressionStream("deflate-raw");
  const writer = cs.writable.getWriter();
  await writer.write(rawBytes);
  await writer.close();
  const compressed = new Uint8Array(await new Response(cs.readable).arrayBuffer());
  const b64 = Buffer.from(compressed)
    .toString("base64")
    .replace(/\+/g, "-")
    .replace(/\//g, "_")
    .replace(/=+$/g, "");
  // Compute IEEE CRC-32 matching codec
  let crc = 0xffffffff;
  for (const byte of compressed) {
    crc ^= byte;
    for (let k = 0; k < 8; k++) {
      crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
    }
  }
  const crcHex = ((crc ^ 0xffffffff) >>> 0).toString(16).padStart(8, "0");
  return `${SHARE_CODE_PREFIX}${b64}.${crcHex}`;
}

test("encodeProfileShareCode -> decodeProfileShareCode roundtrips tuning while stripping calibrations", async () => {
  const source = makeCustomProfile();
  const code = await encodeProfileShareCode(source, "Apex Legends");
  assert.ok(code.startsWith(SHARE_CODE_PREFIX), `Expected prefix ${SHARE_CODE_PREFIX}`);
  assert.ok(code.length < 1800, `Expected compact compressed code, got ${code.length} chars`);

  // Ensure formatting noise / chat wrapping around code still decodes cleanly
  const wrapped = `  "\n  ${code.slice(0, 60)}\n${code.slice(60)}  "\n `;
  const decoded = await decodeProfileShareCode(wrapped);
  assert.equal(decoded.ok, true);
  if (!decoded.ok) throw new Error("unexpected decode failure");

  assert.equal(decoded.payload.name, "Apex Pred Beam v9");
  assert.equal(decoded.payload.gameTag, "Apex Legends");
  assert.equal(decoded.payload.output_mode, "native_pass_through");
  assert.deepEqual(decoded.payload.right_stick.deadzone, source.right_stick.deadzone);
  assert.deepEqual(decoded.payload.right_stick.curve_mode, source.right_stick.curve_mode);
  assert.deepEqual(decoded.payload.right_stick.control_points, source.right_stick.control_points);
  assert.deepEqual(decoded.payload.right_stick.point_adjustment, source.right_stick.point_adjustment);
  assert.deepEqual(decoded.payload.right_stick.rc_filter, source.right_stick.rc_filter);
  assert.deepEqual(decoded.payload.right_stick.snapback_filter, source.right_stick.snapback_filter);
  assert.equal(decoded.payload.right_stick.angle_correction.angle_snap, "cardinal");
  assert.equal(decoded.payload.right_stick.bit_zones?.combat_enabled, true);
  assert.equal(decoded.payload.right_stick.bit_zones?.combat_sources.ads_l1, true);
  assert.equal(decoded.payload.right_trigger.hair_mode, "adaptive");
  assert.equal(decoded.payload.right_bumper.turbo_rate_hz, 18);
  assert.equal(decoded.payload.gyro.output_mode, "hybrid_ads_stick");
  assert.deepEqual(decoded.payload.lightbar.color, [255, 64, 96]);

  // Verify privacy & calibration isolation on import build
  assert.equal("calibration" in decoded.payload.right_stick, false);
  assert.equal("calibration" in decoded.payload.left_stick, false);
  assert.equal("calibration" in decoded.payload.gyro, false);

  const receiverBase = structuredClone(createPreviewBootstrap().store.profiles[1]);
  receiverBase.left_stick.calibration.center_x = 127.75;
  receiverBase.right_stick.calibration.center_x = 128.9;
  receiverBase.right_stick.calibration.rim_gains = new Array(32).fill(1.04);
  receiverBase.gyro!.calibration = {
    bias_dps: [-0.31, 0.22, -0.14],
    noise_rms_dps: 0.11,
    calibrated: true,
  };

  const imported = buildProfileFromShareImport(new Proxy(receiverBase, {}), decoded.payload, "A's Beam Copy");
  assert.equal(imported.name, "A's Beam Copy");
  assert.equal(imported.right_stick.calibration.center_x, 128.9);
  assert.equal(imported.left_stick.calibration.center_x, 127.75);
  assert.equal(imported.right_stick.calibration.rim_gains?.[0], 1.04);
  assert.deepEqual(imported.gyro?.calibration.bias_dps, [-0.31, 0.22, -0.14]);
  assert.equal(imported.right_stick.point_adjustment?.y_offset, 0.048);
});

test("decodeProfileShareCode rejects mutated or truncated codes via CRC-32 checksum", async () => {
  const code = await encodeProfileShareCode(makeCustomProfile());
  const dotIdx = code.lastIndexOf(".");
  const corruptedBody =
    code.slice(0, dotIdx - 2) +
    (code[dotIdx - 2] === "A" ? "B" : "A") +
    code.slice(dotIdx - 1);

  const res1 = await decodeProfileShareCode(corruptedBody);
  assert.equal(res1.ok, false);
  if (!res1.ok) assert.equal(res1.errorCode, "checksum_mismatch");

  const truncated = code.slice(0, code.length - 3);
  const res2 = await decodeProfileShareCode(truncated);
  assert.equal(res2.ok, false);
  if (!res2.ok) assert.equal(res2.errorCode, "invalid_format");

  const badPrefix = await decodeProfileShareCode("NOTDS5:abc.12345678");
  assert.equal(badPrefix.ok, false);
  if (!badPrefix.ok) assert.equal(badPrefix.errorCode, "invalid_format");
});

test("decodeProfileShareCode blocks zip-bomb inflation payloads above 64 KiB and rejects oversized raw inputs", async () => {
  const hugeString = "X".repeat(90_000);
  const bombCode = await compressRawWithCrc(JSON.stringify({ v: 1, n: "Bomb", pad: hugeString }));
  assert.ok(bombCode.length < 4000, "Deflate bomb compresses small");

  const bombRes = await decodeProfileShareCode(bombCode);
  assert.equal(bombRes.ok, false);
  if (!bombRes.ok) assert.equal(bombRes.errorCode, "payload_too_large");

  const oversizedInput = `${SHARE_CODE_PREFIX}${"A".repeat(20_000)}.00000000`;
  const hugeInputRes = await decodeProfileShareCode(oversizedInput);
  assert.equal(hugeInputRes.ok, false);
  if (!hugeInputRes.ok) assert.equal(hugeInputRes.errorCode, "payload_too_large");
});

test("decodeProfileShareCode neutralizes prototype pollution, strips control chars, and clamps DSP bounds", async () => {
  const maliciousJson = `{
    "v": 1,
    "n": "Bad\\u0007\\nName  ",
    "g": "Apex<script>\\u0000",
    "om": "bogus_mode",
    "__proto__": { "pollutedShareProp": "yes" },
    "rs": {
      "deadzone": { "mode": "bad", "inner": 99, "outer": 0.01, "anti_inner": -5, "anti_outer": 2 },
      "point_adjustment": { "enabled": true, "x_offset": -9, "y_offset": 9, "mode": "exploit" },
      "quantization_bits": 64,
      "x_scale": 100,
      "y_scale": -20,
      "aa_boost": 4.2,
      "curve_mode": { "type": "custom", "curvature": 999 },
      "control_points": [
        { "x": 0.9, "y": 2.0 },
        { "x": 0.2, "y": -0.5 }
      ]
    }
  }`;
  const code = await compressRawWithCrc(maliciousJson);
  const res = await decodeProfileShareCode(code);
  assert.equal((Object.prototype as Record<string, unknown>).pollutedShareProp, undefined);
  assert.equal(res.ok, true);
  if (!res.ok) throw new Error("expected sanitized payload");

  assert.equal(res.payload.name, "BadName");
  assert.equal(res.payload.output_mode, "virtual_ds4");
  assert.equal(res.payload.right_stick.deadzone.mode, "radial");
  assert.ok(res.payload.right_stick.deadzone.inner <= 0.49);
  assert.ok(res.payload.right_stick.deadzone.outer >= res.payload.right_stick.deadzone.inner + 0.05);
  assert.equal(res.payload.right_stick.point_adjustment?.x_offset, -0.2);
  assert.equal(res.payload.right_stick.point_adjustment?.y_offset, 0.2);
  assert.equal(res.payload.right_stick.point_adjustment?.mode, "always");
  assert.equal(res.payload.right_stick.quantization_bits, 12);
  assert.equal(res.payload.right_stick.x_scale, 1.5);
  assert.equal(res.payload.right_stick.y_scale, 0.5);
  assert.equal(res.payload.right_stick.aa_boost, 1.0);
  assert.equal(res.payload.right_stick.control_points.length, 2);
  assert.ok(res.payload.right_stick.control_points[0].x <= res.payload.right_stick.control_points[1].x);
});

test("decodeProfileShareCode rejects unsupported versions, corrupt payloads, preserves omitted combat zone bits, and respects code-point limits", async () => {
  const unsupported = await compressRawWithCrc(JSON.stringify({ v: 99, n: "Future" }));
  const vRes = await decodeProfileShareCode(unsupported);
  assert.equal(vRes.ok, false);
  if (!vRes.ok) assert.equal(vRes.errorCode, "unsupported_version");

  const nonJson = await compressRawWithCrc("{broken json");
  const jsonErr = await decodeProfileShareCode(nonJson);
  assert.equal(jsonErr.ok, false);
  if (!jsonErr.ok) assert.equal(jsonErr.errorCode, "corrupt_payload");

  const nonObj = await compressRawWithCrc("42");
  const objErr = await decodeProfileShareCode(nonObj);
  assert.equal(objErr.ok, false);
  if (!objErr.ok) assert.equal(objErr.errorCode, "corrupt_payload");

  const exactAtCap = `${SHARE_CODE_PREFIX}${"A".repeat(16_368)}.00000000`;
  assert.equal(exactAtCap.length, 16_383);
  const capRes = await decodeProfileShareCode(exactAtCap);
  assert.equal(capRes.ok, false);
  if (!capRes.ok) assert.equal(capRes.errorCode, "checksum_mismatch");

  // Omitted bits on combat zone 0 must stay null (not turn into 12) and tight Rust DSP clamps must apply
  const starName = `${"★".repeat(62)}𝐀𝐁𝐂`; // 65 Unicode code points with supplementary surrogate pairs at tail
  const tightPayload = await compressRawWithCrc(
    JSON.stringify({
      v: 1,
      n: starName,
      rs: {
        bit_zones: {
          combat: {
            radial_zones: [
              { end_pct: 0.6 },
              { end_pct: 0.82, bits: 14 },
              { end_pct: 1.0, bits: 12 },
              { end_pct: 1.0 },
            ],
          },
        },
      },
      rt: { hysteresis: 0.25, actuation_point: 0.99, turbo_duty_pct: 90, min_pulse_ms: 150 },
      rb: { chatter_guard_ms: 80, turbo_duty_pct: 10 },
      gy: { tightening_dps: 15, smoothing_ms: 40, stick_anti_deadzone: 0.4, stick_curve_power: 3 },
      li: { brightness_pct: 0, speed_pct: 2 },
    })
  );
  const res = await decodeProfileShareCode(tightPayload);
  assert.equal(res.ok, true);
  if (!res.ok) throw new Error("expected valid clamped decode");

  assert.equal(Array.from(res.payload.name).length, 64);
  assert.ok(res.payload.name.isWellFormed(), "Must not end on orphaned UTF-16 surrogate");
  assert.ok(res.payload.name.endsWith("𝐀𝐁"), "Supplementary glyphs stay intact");
  assert.equal(res.payload.right_stick.bit_zones?.combat.radial_zones[0].bits, null);
  assert.equal(res.payload.right_stick.bit_zones?.combat.radial_zones[3].bits, null);
  assert.equal(res.payload.right_trigger.hysteresis, 0.05);
  assert.equal(res.payload.right_trigger.actuation_point, 0.95);
  assert.equal(res.payload.right_trigger.turbo_duty_pct, 75);
  assert.equal(res.payload.right_trigger.min_pulse_ms, 40);
  assert.equal(res.payload.right_bumper.chatter_guard_ms, 20);
  assert.equal(res.payload.right_bumper.turbo_duty_pct, 25);
  assert.equal(res.payload.gyro.tightening_dps, 5);
  assert.equal(res.payload.gyro.smoothing_ms, 20);
  assert.equal(res.payload.gyro.stick_anti_deadzone, 0.35);
  assert.equal(res.payload.gyro.stick_curve_power, 2);
  assert.equal(res.payload.lightbar.brightness_pct, 10);
  assert.equal(res.payload.lightbar.speed_pct, 10);
});

test("encodeProfileShareCode drains CompressionStream readable concurrently so backpressured WebView streams never deadlock", async () => {
  const OrigCompressionStream = globalThis.CompressionStream;
  // Model Blink/WebView2 CompressionStream where writer.close() blocks until readable is consumed (pull)
  class BackpressuredCompressionStream {
    readable: ReadableStream<Uint8Array>;
    writable: WritableStream<Uint8Array>;
    constructor(format: CompressionFormat) {
      const inner = new OrigCompressionStream(format);
      let pullResolve: (() => void) | null = null;
      const pullStarted = new Promise<void>((res) => {
        pullResolve = res;
      });
      const r = inner.readable.getReader();
      this.readable = new ReadableStream<Uint8Array>(
        {
          async pull(controller) {
            pullResolve?.();
            pullResolve = null;
            const { value, done } = await r.read();
            if (done) {
              controller.close();
            } else if (value) {
              controller.enqueue(value);
            }
          },
        },
        { highWaterMark: 0 }
      );
      this.writable = new WritableStream<Uint8Array>({
        async write(chunk) {
          const w = inner.writable.getWriter();
          await w.write(chunk);
          w.releaseLock();
        },
        async close() {
          const w = inner.writable.getWriter();
          await w.close();
          let timer: ReturnType<typeof setTimeout> | null = null;
          await Promise.race([
            pullStarted,
            new Promise<void>((res) => {
              timer = setTimeout(res, 1500);
            }),
          ]);
          if (timer !== null) clearTimeout(timer);
        },
      });
    }
  }
  globalThis.CompressionStream = BackpressuredCompressionStream as unknown as typeof CompressionStream;
  try {
    const t0 = Date.now();
    const code = await encodeProfileShareCode(makeCustomProfile(), "Apex Legends");
    const elapsed = Date.now() - t0;
    assert.ok(code.startsWith(SHARE_CODE_PREFIX));
    assert.ok(elapsed < 400, `Expected concurrent drain without waiting for backpressure, took ${elapsed}ms`);
  } finally {
    globalThis.CompressionStream = OrigCompressionStream;
  }
});
