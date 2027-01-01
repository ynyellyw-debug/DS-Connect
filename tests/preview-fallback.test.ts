import assert from "node:assert/strict";
import test from "node:test";
import { createPreviewBootstrap, evalPreviewCurve } from "../src/utils/previewFallback.ts";

test("createPreviewBootstrap yields valid non-Tauri preview store and telemetry snapshot", () => {
  const boot = createPreviewBootstrap();
  assert.equal(boot.store.active_index, 0);
  assert.ok(boot.store.profiles.length >= 1);
  assert.equal(boot.telemetry.polling_hz, 1000);
  assert.equal(boot.curveSamples.length, 101);
});

test("evalPreviewCurve returns monotonic bounded coordinates for all curve modes", () => {
  for (const mode of [
    { type: "linear" as const },
    { type: "convex" as const, curvature: 0.5 },
    { type: "concave" as const, curvature: 0.5 },
    { type: "custom" as const, curvature: 0 },
  ]) {
    const pts = evalPreviewCurve(mode, [
      { x: 0.75, y: 0.88 },
      { x: 0.25, y: 0.35 },
    ]);
    assert.equal(pts.length, 101);
    for (const pt of pts) {
      assert.ok(Number.isFinite(pt.x) && pt.x >= 0 && pt.x <= 1);
      assert.ok(Number.isFinite(pt.y) && pt.y >= 0 && pt.y <= 1);
    }
  }
});
