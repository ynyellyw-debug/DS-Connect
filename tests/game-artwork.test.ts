import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";

import { resolveGameArtwork } from "../src/utils/gameArtwork.ts";

const rootDir = path.resolve(import.meta.dirname, "..");

test("resolveGameArtwork maps P1-P4 flagship games to bundled offline JPEG covers", () => {
  const apex = resolveGameArtwork("Apex Legends");
  assert.equal(apex.id, "apex");
  assert.equal(apex.src, "/games/apex.jpg");
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/apex.jpg")));

  const wz = resolveGameArtwork("Warzone");
  assert.equal(wz.src, "/games/warzone.jpg");
  assert.equal(resolveGameArtwork("Call of Duty BO6").src, "/games/cod.jpg");
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/warzone.jpg")));
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/cod.jpg")));

  const fn = resolveGameArtwork("Fortnite");
  assert.equal(fn.src, "/games/fortnite.jpg");
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/fortnite.jpg")));

  const df = resolveGameArtwork("Delta Force");
  assert.equal(df.src, "/games/delta-force.jpg");
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/delta-force.jpg")));

  for (const [title, rel] of [
    ["Valorant", "public/games/valorant.jpg"],
    ["Counter-Strike 2", "public/games/cs2.jpg"],
    ["PUBG Battlegrounds", "public/games/pubg.jpg"],
    ["Overwatch 2", "public/games/overwatch.jpg"],
    ["Rainbow Six Siege", "public/games/siege.jpg"],
    ["The Finals", "public/games/finals.jpg"],
  ]) {
    assert.equal(resolveGameArtwork(title).src, `/${rel.replace("public/", "")}`);
    assert.ok(fs.existsSync(path.join(rootDir, rel)), `missing official cover: ${rel}`);
  }
});

test("resolveGameArtwork synthesizes safe offline SVG insignia art for custom games without XML injection", () => {
  const custom = resolveGameArtwork("<script> & Co");
  assert.ok(custom.src.startsWith("data:image/svg+xml;charset=utf-8,"));
  assert.ok(!decodeURIComponent(custom.src).includes("<script>"));
});
