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
  assert.equal(resolveGameArtwork("Call of Duty BO6").src, "/games/warzone.jpg");
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/warzone.jpg")));

  const fn = resolveGameArtwork("Fortnite");
  assert.equal(fn.src, "/games/fortnite.jpg");
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/fortnite.jpg")));

  const df = resolveGameArtwork("Delta Force");
  assert.equal(df.src, "/games/delta-force.jpg");
  assert.ok(fs.existsSync(path.join(rootDir, "public/games/delta-force.jpg")));
});

test("resolveGameArtwork synthesizes safe offline SVG insignia art for custom games without XML injection", () => {
  const val = resolveGameArtwork("Valorant");
  assert.ok(val.src.startsWith("data:image/svg+xml;charset=utf-8,"));
  assert.equal(val.monogram, "VA");

  const custom = resolveGameArtwork("<script> & Co");
  assert.ok(custom.src.startsWith("data:image/svg+xml;charset=utf-8,"));
  assert.ok(!decodeURIComponent(custom.src).includes("<script>"));
});
