import assert from "node:assert/strict";
import test from "node:test";

import {
  PRIMARY_RAIL_ITEMS,
  SETTINGS_HARDWARE_SUBTABS,
  SETTINGS_TABS,
  resolveDeepLinkRoute,
} from "../src/utils/settingsRoute.ts";

test("PRIMARY_RAIL_ITEMS lists strictly 7 concise top-level destinations", () => {
  const keys = PRIMARY_RAIL_ITEMS.map((item) => item.id);
  assert.deepEqual(keys, [
    "right_stick",
    "left_stick",
    "triggers",
    "bumpers",
    "gyro",
    "lightbar",
    "settings",
  ]);
});

test("SETTINGS_TABS and SETTINGS_HARDWARE_SUBTABS expose 3 and 4 structured tabs", () => {
  assert.deepEqual(SETTINGS_TABS, ["general", "appearance", "hardware"]);
  assert.deepEqual(SETTINGS_HARDWARE_SUBTABS, [
    "sticks",
    "triggers",
    "switches",
    "usb",
  ]);
});

test("resolveDeepLinkRoute routes USB, Triggers HW, Bumpers HW, Stick Cal HW, and Theme shortcuts cleanly", () => {
  assert.deepEqual(resolveDeepLinkRoute("usb"), {
    activeTab: "settings",
    settingsTab: "hardware",
    hardwareSubTab: "usb",
  });
  assert.deepEqual(resolveDeepLinkRoute("triggers"), {
    activeTab: "settings",
    settingsTab: "hardware",
    hardwareSubTab: "triggers",
  });
  assert.deepEqual(resolveDeepLinkRoute("switches"), {
    activeTab: "settings",
    settingsTab: "hardware",
    hardwareSubTab: "switches",
  });
  assert.deepEqual(resolveDeepLinkRoute("sticks"), {
    activeTab: "settings",
    settingsTab: "hardware",
    hardwareSubTab: "sticks",
  });
  assert.deepEqual(resolveDeepLinkRoute("appearance"), {
    activeTab: "settings",
    settingsTab: "appearance",
    hardwareSubTab: "sticks",
  });
  assert.deepEqual(resolveDeepLinkRoute("general"), {
    activeTab: "settings",
    settingsTab: "general",
    hardwareSubTab: "sticks",
  });
});
