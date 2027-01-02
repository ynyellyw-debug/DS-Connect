import assert from "node:assert/strict";
import test from "node:test";

import { createPreviewBootstrap } from "../src/utils/previewFallback.ts";
import {
  DEFAULT_SLOT_GAMES,
  applyDraftPatchToProfile,
  applyProfileSelectionToDraft,
  createModalDraft,
  deriveGameMonogram,
  executeSaveModalDraftSequence,
  isModalDraftDirty,
  loadSlotDeck,
  parseGameTagsInput,
  reconcileSlotDeck,
  resolveSlotForProfileSwitch,
  syncPrimaryGameToLegacyMap,
  togglePointAdjInDraft,
  updateYRecoilInDraft,
} from "../src/utils/profileSlotMeta.ts";

function setupStorageMock(initial = null) {
  const store = new Map();
  if (initial !== null) {
    store.set("ds5_connect_slot_deck_v1", initial);
  }
  globalThis.window = {
    localStorage: {
      getItem: (k) => store.get(k) ?? null,
      setItem: (k, v) => store.set(k, v),
    },
  };
  return store;
}

test("loadSlotDeck seeds P1..P4 with Apex Legends, Warzone, Fortnite, Delta Force and recovers corrupt data", () => {
  setupStorageMock("{invalid-json");
  const boot = createPreviewBootstrap();
  const profiles = boot.store.profiles;
  const deck = loadSlotDeck(profiles, boot.store.active_index, {});

  assert.equal(deck.length, 4);
  assert.deepEqual(
    deck.map((s) => [s.slotId, s.games[0]]),
    [
      ["P1", DEFAULT_SLOT_GAMES.P1],
      ["P2", DEFAULT_SLOT_GAMES.P2],
      ["P3", DEFAULT_SLOT_GAMES.P3],
      ["P4", DEFAULT_SLOT_GAMES.P4],
    ],
  );
  // Every bound profile exists in store.profiles
  const profileSet = new Set(profiles.map((p) => p.name));
  for (const slot of deck) {
    assert.ok(profileSet.has(slot.profileName), `${slot.slotId} bound missing profile ${slot.profileName}`);
  }
  assert.equal(deck[0].profileName, profiles[boot.store.active_index].name);
  assert.equal(deck[1].profileName, "CoD Ranked SMG");
});

test("reconcileSlotDeck updates renamed bindings and falls back deleted bindings to profiles[0]", () => {
  setupStorageMock();
  const boot = createPreviewBootstrap();
  const deck = loadSlotDeck(boot.store.profiles, 0, {});

  const renamed = reconcileSlotDeck(
    deck,
    { type: "rename", from: "CoD Ranked SMG", to: "Warzone Beam V2" },
    [{ ...boot.store.profiles[0] }, { ...boot.store.profiles[2], name: "Warzone Beam V2" }],
  );
  assert.equal(renamed[1].profileName, "Warzone Beam V2");

  const pruned = reconcileSlotDeck(
    renamed,
    { type: "delete", name: "Warzone Beam V2", remainingNames: [boot.store.profiles[0].name] },
    [boot.store.profiles[0]],
  );
  assert.equal(pruned[1].profileName, boot.store.profiles[0].name);
});

test("resolveSlotForProfileSwitch disambiguates duplicate bindings and unslotted profiles", () => {
  setupStorageMock();
  const boot = createPreviewBootstrap();
  const deck = loadSlotDeck(boot.store.profiles, 0, {});
  // Assign P1 and P3 to the same profile
  deck[2] = { ...deck[2], profileName: deck[0].profileName };

  assert.equal(resolveSlotForProfileSwitch(deck, "P3", deck[0].profileName), "P3");
  assert.equal(resolveSlotForProfileSwitch(deck, "P2", deck[0].profileName), "P1");
  assert.equal(resolveSlotForProfileSwitch(deck, "P1", "Nonexistent Slotted Profile"), null);
});

test("modal buffered draft keeps source profile pristine, tracks dirty state, latches PointAdj OFF, and decouples RC vs Snapback", () => {
  const boot = createPreviewBootstrap();
  const p = structuredClone(boot.store.profiles[0]);
  p.right_stick.deadzone.inner = 0.02;
  p.right_stick.rc_filter.enabled = true;
  p.right_stick.snapback_filter.enabled = false;
  p.right_stick.point_adjustment = { enabled: false, x_offset: 0, y_offset: 0, mode: "always" };
  p.gyro = { ...(p.gyro ?? { enabled: false, output_mode: "off" }) };
  p.gyro.enabled = false;
  p.gyro.output_mode = "off";

  const slot = {
    slotId: "P1",
    games: ["Apex Legends"],
    activeGameIndex: 0,
    profileName: p.name,
  };
  const initial = createModalDraft(slot, p);
  let draft = structuredClone(initial);
  assert.equal(isModalDraftDirty(initial, draft), false);

  // Dragging Y-Recoil from 0 -> +0.05 auto-enables Point Adj in safe while_firing mode
  draft = updateYRecoilInDraft(draft, 0.05);
  assert.equal(draft.pointAdjEnabled, true);
  assert.equal(isModalDraftDirty(initial, draft), true);

  // Explicit OFF latch disables Point Adj without losing yOffset, and negative offsets clamp cleanly to -0.20
  let latched = togglePointAdjInDraft(draft, false);
  assert.equal(latched.pointAdjEnabled, false);
  assert.equal(latched.pointAdjLatchedOff, true);
  latched = updateYRecoilInDraft(latched, -0.08);
  assert.equal(latched.yOffset, -0.08);
  assert.equal(latched.pointAdjEnabled, true);

  // Live profile remains untouched until Save & Apply!
  assert.equal(p.right_stick.point_adjustment.enabled, false);
  assert.equal(p.right_stick.point_adjustment.y_offset, 0);

  // Apply onto target preserves Snapback OFF when toggling RC and defaults gyro to stick_fusion when enabled
  draft.gyroEnabled = true;
  const flags = applyDraftPatchToProfile(p, draft);
  assert.equal(flags.stickChanged, true);
  assert.equal(flags.gyroChanged, true);
  assert.equal(p.right_stick.rc_filter.enabled, true);
  assert.equal(p.right_stick.snapback_filter.enabled, false);
  assert.equal(p.right_stick.point_adjustment.enabled, true);
  assert.equal(p.right_stick.point_adjustment.y_offset, 0.05);
  assert.equal(p.right_stick.point_adjustment.mode, "while_firing");
  assert.equal(p.gyro?.enabled, true);
  assert.equal(p.gyro?.output_mode, "stick_fusion");

  // Swapping bound profile inside modal resets draft preview without touching hardware
  const nextDraft = applyProfileSelectionToDraft(draft, boot.store.profiles[2]);
  assert.equal(nextDraft.profileName, "CoD Ranked SMG");
  assert.equal(nextDraft.bitZonesEnabled, true);
});

test("parseGameTagsInput and deriveGameMonogram sanitize 1..3 tags cleanly", () => {
  assert.deepEqual(parseGameTagsInput(" Apex Legends, , Ranked Duo , Trio, Extra "), [
    "Apex Legends",
    "Ranked Duo",
    "Trio",
  ]);
  assert.deepEqual(parseGameTagsInput("   "), ["Competitive FPS"]);
  assert.equal(deriveGameMonogram("Apex Legends"), "APEX");
  assert.equal(deriveGameMonogram("Warzone"), "WZ");
  assert.equal(deriveGameMonogram("Fortnite"), "FN");
  assert.equal(deriveGameMonogram("Delta Force"), "DF");
  assert.equal(deriveGameMonogram("Valorant"), "VA");
});

test("applyDraftPatchToProfile clamps anti_inner >= inner and syncPrimaryGameToLegacyMap persists primary game", () => {
  const boot = createPreviewBootstrap();
  const slotDeck = loadSlotDeck(boot.store.profiles, boot.store.active_index, {});
  const target = structuredClone(boot.store.profiles[0]);
  target.right_stick.deadzone.inner = 0.01;
  target.right_stick.deadzone.anti_inner = 0.02;

  const draft = createModalDraft(slotDeck[0], target);
  draft.deadzoneInner = 0.14;
  draft.gamesText = "Apex Legends, Arena";
  draft.activeGameIndex = 1;
  applyDraftPatchToProfile(target, draft);
  assert.equal(target.right_stick.deadzone.inner, 0.14);
  assert.equal(target.right_stick.deadzone.anti_inner, 0.14);

  const updatedSlot = { ...slotDeck[0], games: ["Apex Legends", "Arena"], activeGameIndex: 1 };
  const nextLegacy = syncPrimaryGameToLegacyMap({}, updatedSlot);
  assert.equal(nextLegacy[updatedSlot.profileName]?.game, "Arena");
});

test("executeSaveModalDraftSequence commits sequentially before switching slot and aborts cleanly if profile is missing", async () => {
  const boot = createPreviewBootstrap();
  const store = structuredClone(boot.store);
  const deck = loadSlotDeck(store.profiles, store.active_index, {});
  const events: string[] = [];

  const missingDraft = createModalDraft(deck[0], store.profiles[0]);
  missingDraft.profileName = "NonExistent Profile XYZ";
  const aborted = await executeSaveModalDraftSequence({
    draft: missingDraft,
    store,
    slotDeck: deck,
    legacyGameMap: {},
    flushDiskSave: async () => {
      events.push("flush");
    },
    switchProfile: async () => {
      events.push("switch");
      return store;
    },
    commitProfile: async () => {
      events.push("commit");
    },
    openSlotModal: async (slotId) => {
      events.push(`open:${slotId}`);
    },
  });
  assert.equal(aborted.saved, false);
  assert.deepEqual(events, [], "missing profileName must abort before flushing or mutating backend");

  events.length = 0;
  const targetDraft = createModalDraft(deck[0], store.profiles[0]);
  targetDraft.deadzoneInner = 0.09;
  targetDraft.gamesText = "Apex Legends, Ranked";
  const savedThenSwitched = await executeSaveModalDraftSequence({
    draft: targetDraft,
    nextSlotId: "P2",
    store,
    slotDeck: deck,
    legacyGameMap: {},
    flushDiskSave: async () => {
      events.push("flush");
    },
    switchProfile: async (idx) => {
      events.push(`switch:${idx}`);
      store.active_index = idx;
      return store;
    },
    commitProfile: async () => {
      events.push("commit");
    },
    openSlotModal: async (slotId) => {
      events.push(`open:${slotId}`);
    },
  });
  assert.equal(savedThenSwitched.saved, true);
  assert.equal(savedThenSwitched.keepOpenForSlot, "P2");
  assert.deepEqual(events, ["flush", "commit", "open:P2"]);
});
