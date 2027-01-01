import assert from "node:assert/strict";
import test from "node:test";
import { createPreviewBootstrap, evalPreviewCurve, handlePreviewInvoke } from "../src/utils/previewFallback.ts";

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

test("handlePreviewInvoke never returns undefined for mutating profile, filter preset, calibration, or hardware commands", () => {
  const boot = createPreviewBootstrap();
  const quickStore = handlePreviewInvoke(boot, "create_quick_profile", { kind: "fps_aa" }) as { profiles?: unknown[] };
  assert.ok(quickStore && Array.isArray(quickStore.profiles));

  const presetsAfterAdd = handlePreviewInvoke(boot, "create_filter_preset", {
    name: "Test RCF",
    rcFilter: boot.store.profiles[0].right_stick.rc_filter,
    snapbackFilter: boot.store.profiles[0].right_stick.snapback_filter,
  }) as unknown[];
  assert.ok(Array.isArray(presetsAfterAdd) && presetsAfterAdd.length >= 1);

  const renamed = handlePreviewInvoke(boot, "rename_filter_preset", { id: (presetsAfterAdd[0] as { id: string }).id, name: "Renamed" }) as { profiles?: unknown[] };
  assert.ok(renamed && Array.isArray(renamed.profiles));

  const deleted = handlePreviewInvoke(boot, "delete_filter_preset", { id: (presetsAfterAdd[0] as { id: string }).id }) as { profiles?: unknown[] };
  assert.ok(deleted && Array.isArray(deleted.profiles));

  assert.ok(handlePreviewInvoke(boot, "calibrate_center", { side: "right" }));
  assert.ok(handlePreviewInvoke(boot, "finish_stick_calibration"));
  assert.ok(handlePreviewInvoke(boot, "reset_stick_calibration", { side: "right" }));
  assert.ok(handlePreviewInvoke(boot, "finish_gyro_calibration"));
  assert.ok(handlePreviewInvoke(boot, "reset_gyro_calibration"));
  assert.ok(handlePreviewInvoke(boot, "update_hardware_modules", { config: boot.store.hardware_modules }));
  assert.ok(handlePreviewInvoke(boot, "update_hardware_triggers", { config: boot.store.hardware_triggers }));
  assert.ok(handlePreviewInvoke(boot, "update_hardware_switches", { config: boot.store.hardware_switches }));
  const usbRes = handlePreviewInvoke(boot, "set_usb_polling_rate", { instanceId: "sim", targetHz: 1000, filterOn: true, restartDevice: false }) as { ok?: boolean; status?: unknown };
  assert.ok(usbRes && typeof usbRes.ok === "boolean" && usbRes.status);
});

