import assert from "node:assert/strict";
import test from "node:test";

import {
  DEFAULT_BOOT_TAB,
  PRIMARY_RAIL_ITEMS,
  PRIMARY_TOPBAR_ITEMS,
  SETTINGS_HARDWARE_SUBTABS,
  SETTINGS_TABS,
  resolveDeepLinkRoute,
} from "../src/utils/settingsRoute.ts";

test("DEFAULT_BOOT_TAB boots to home and PRIMARY_TOPBAR_ITEMS exposes 7 horizontal workstation tabs", () => {
  assert.equal(DEFAULT_BOOT_TAB, "home");
  assert.deepEqual(
    PRIMARY_TOPBAR_ITEMS.map((item) => item.id),
    ["home", "sticks", "triggers", "bumpers", "gyro", "lightbar", "settings"],
  );
  // Transitional rail check removed once App.vue finishes migrating in Task 4
  assert.equal(PRIMARY_RAIL_ITEMS.length, 7);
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
