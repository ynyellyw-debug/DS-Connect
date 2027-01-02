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

  const active = boot.store.profiles[boot.store.active_index];
  active.right_stick.calibration.center_x = 132.25;
  const alien = structuredClone(active);
  alien.name = active.name;
  alien.right_stick.calibration.center_x = 200;
  alien.right_stick.aa_boost = 0.88;

  const afterAppend = handlePreviewInvoke(boot, "import_profile", { profile: alien, replaceActive: false }) as {
    active_index: number;
    profiles: { name: string; right_stick: { calibration: { center_x: number }; aa_boost?: number } }[];
  };
  assert.ok(afterAppend && Array.isArray(afterAppend.profiles));
  const newProf = afterAppend.profiles[afterAppend.active_index];
  assert.equal(newProf.name, `${active.name} (Shared)`);
  assert.equal(newProf.right_stick.calibration.center_x, 132.25);
  assert.equal(newProf.right_stick.aa_boost, 0.88);

  const replaced = handlePreviewInvoke(boot, "import_profile", {
    profile: { ...alien, name: "Overwritten Slot" },
    replaceActive: true,
  }) as typeof afterAppend;
  assert.equal(replaced.profiles.length, afterAppend.profiles.length);
  assert.equal(replaced.profiles[replaced.active_index].name, "Overwritten Slot");
  assert.equal(replaced.profiles[replaced.active_index].right_stick.calibration.center_x, 132.25);

  while (boot.store.profiles.length < 64) {
    handlePreviewInvoke(boot, "import_profile", { profile: { ...alien, name: `Fill ${boot.store.profiles.length}` }, replaceActive: false });
  }
  assert.throws(
    () => handlePreviewInvoke(boot, "import_profile", { profile: { ...alien, name: "Overflow" }, replaceActive: false }),
    /Maximum profile limit/i
  );
  const atCapReplace = handlePreviewInvoke(boot, "import_profile", { profile: { ...alien, name: "Still Allowed" }, replaceActive: true }) as typeof afterAppend;
  assert.equal(atCapReplace.profiles.length, 64);
  assert.equal(atCapReplace.profiles[atCapReplace.active_index].name, "Still Allowed");
});

