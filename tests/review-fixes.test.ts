import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { parse, compileTemplate } from "@vue/compiler-sfc";

import { computeRangePct } from "../src/utils/rangeTrackSync.ts";
import { runConfigureProfileSequence } from "../src/utils/profileGameMeta.ts";

const rootDir = path.resolve(import.meta.dirname, "..");

test("App.vue binds @update-game on SettingsHubPanel so Settings game edits persist", () => {
  const appSrc = fs.readFileSync(path.join(rootDir, "src/App.vue"), "utf8");
  const match = appSrc.match(/<SettingsHubPanel[\s\S]*?\/>/);
  assert.ok(match, "SettingsHubPanel usage not found in App.vue");
  assert.match(
    match[0],
    /@update-game="onUpdateProfileGame"/,
    "SettingsHubPanel must bind @update-game='onUpdateProfileGame'",
  );
});

test("HomeOverviewPanel uses a function ref for inline game input so v-for never turns it into an array", () => {
  const homeSrc = fs.readFileSync(path.join(rootDir, "src/components/HomeOverviewPanel.vue"), "utf8");
  const { descriptor } = parse(homeSrc);
  const compiled = compileTemplate({
    id: "home-overview-test",
    filename: "HomeOverviewPanel.vue",
    source: descriptor.template?.content ?? "",
  });
  assert.equal(compiled.errors.length, 0, `Template compile errors: ${compiled.errors.join("; ")}`);
  assert.doesNotMatch(
    homeSrc,
    /\sref="gameInputRef"/,
    "Do not use string ref='gameInputRef' inside v-for (causes array ref TypeError)",
  );
  assert.doesNotMatch(
    compiled.code,
    /"rF":\s*true|rF:\s*true/,
    "Compiled template must not emit rF: true on game input ref",
  );
});

test("Configure button awaits async profile switch before navigating away from Home", async () => {
  const events = [];
  let resolveSwitch;
  const switchPromise = new Promise((res) => {
    resolveSwitch = res;
  });

  const pending = runConfigureProfileSequence(
    2,
    async (idx) => {
      events.push(`switch:start:${idx}`);
      await switchPromise;
      events.push(`switch:done:${idx}`);
    },
    (target) => {
      events.push(`navigate:${target.tab}:${target.side}:${target.section}`);
    },
  );

  await Promise.resolve();
  assert.deepEqual(events, ["switch:start:2"], "navigation must wait until switch resolves");
  resolveSwitch();
  await pending;
  assert.deepEqual(events, [
    "switch:start:2",
    "switch:done:2",
    "navigate:sticks:right:curve",
  ]);

  const homeSrc = fs.readFileSync(path.join(rootDir, "src/components/HomeOverviewPanel.vue"), "utf8");
  const appSrc = fs.readFileSync(path.join(rootDir, "src/App.vue"), "utf8");
  assert.match(homeSrc, /emit\('configure-profile',\s*idx\)/);
  assert.match(appSrc, /@configure-profile="onConfigureProfileFromHome"/);
});

test("computeRangePct calculates clamped track fill percentages across signed and invalid bounds", () => {
  assert.equal(computeRangePct(0, -30, 30), "50%");
  assert.equal(computeRangePct(25, 0, 100), "25%");
  assert.equal(computeRangePct(-50, -30, 30), "0%");
  assert.equal(computeRangePct(999, 0, 200), "100%");
  assert.equal(computeRangePct(Number.NaN, 0, 100), "0%");
  assert.equal(computeRangePct(5, 10, 10), "0%");
});
