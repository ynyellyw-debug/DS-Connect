import assert from "node:assert/strict";
import test from "node:test";

import {
  GAME_SUGGESTIONS,
  getProfileGame,
  inferGameForProfileName,
  loadProfileGameMap,
  reconcileProfileGameMap,
  setProfileGame,
} from "../src/utils/profileGameMeta.ts";

function setupStorageMock(initial = null) {
  const store = new Map();
  if (initial !== null) {
    store.set("ds5_connect_profile_games_v1", initial);
  }
  globalThis.window = {
    localStorage: {
      getItem: (k) => store.get(k) ?? null,
      setItem: (k, v) => store.set(k, v),
    },
  };
  return store;
}

test("inferGameForProfileName maps built-in FPS and casual setups sensibly", () => {
  assert.equal(inferGameForProfileName("Apex Linear Beam"), "Apex Legends");
  assert.equal(inferGameForProfileName("Steady Beam Treshold 12"), "Competitive FPS");
  assert.equal(inferGameForProfileName("Tested LOTR Hybrid"), "Competitive FPS");
  assert.equal(inferGameForProfileName("CoD Ranked SMG"), "Call of Duty");
  assert.equal(inferGameForProfileName("Casual Light DS5"), "Casual / Story");
  assert.equal(inferGameForProfileName("Default Slot"), "General FPS");
  assert.ok(GAME_SUGGESTIONS.length >= 4);
});

test("setProfileGame sanitizes length, persists cleanly, and falls back on blank tags", () => {
  const store = setupStorageMock();
  const next = setProfileGame({}, "Alpha Slot", "   Delta Force   ");
  assert.equal(getProfileGame(next, "Alpha Slot"), "Delta Force");
  assert.ok(store.get("ds5_connect_profile_games_v1").includes("Delta Force"));

  const cleared = setProfileGame(next, "Apex Runner", "   ");
  assert.equal(getProfileGame(cleared, "Apex Runner"), "Apex Legends");

  const longTag = setProfileGame({}, "P1", "X".repeat(60));
  assert.equal(getProfileGame(longTag, "P1").length, 36);
});

test("loadProfileGameMap handles corrupt JSON safely", () => {
  setupStorageMock("{not-json");
  assert.deepEqual(loadProfileGameMap(), {});
});

test("reconcileProfileGameMap transfers tags on rename/clone and drops deleted keys", () => {
  setupStorageMock();
  const start = {
    SlotA: { game: "Apex Legends" },
    SlotB: { game: "Delta Force" },
  };
  const renamed = reconcileProfileGameMap(start, {
    type: "rename",
    from: "SlotA",
    to: "Apex Main",
  });
  assert.equal(renamed.SlotA, undefined);
  assert.equal(renamed["Apex Main"].game, "Apex Legends");
  assert.equal(renamed.SlotB.game, "Delta Force");

  const cloned = reconcileProfileGameMap(renamed, {
    type: "clone",
    from: "Apex Main",
    to: "Apex Alt",
  });
  assert.equal(cloned["Apex Alt"].game, "Apex Legends");

  const pruned = reconcileProfileGameMap(cloned, {
    type: "delete",
    name: "Apex Alt",
    remainingNames: ["Apex Main", "SlotB"],
  });
  assert.equal(pruned["Apex Alt"], undefined);
  assert.equal(pruned.SlotB.game, "Delta Force");
});
