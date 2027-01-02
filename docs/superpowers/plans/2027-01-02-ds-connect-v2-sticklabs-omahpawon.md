# DS Connect v2 — Stick Labs Slot Launcher, Omah Pawon Modal & Dynamic Diagrams Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Upgrade DS Connect v2 Home into a Stick Labs–inspired 4-slot (`P1–P4`) quick-launcher with reactive dot-matrix scopes, an Omah Pawon–style buffered split-pane `ProfileSettingsModal`, and fluid interactive spline/polar diagrams across Curve views — all 100% localized in EN/ID/JA with zero Rust backend edits.

**Architecture:** A pure TypeScript slot store (`src/utils/profileSlotMeta.ts`, `localStorage` key `ds5_connect_slot_deck_v1`) maps slots `P1–P4` (`Apex Legends`, `Warzone`, `Fortnite`, `Delta Force`) onto existing backend `ProfileStoreSnapshot.profiles`, synchronized via `reconcileSlotDeck` and existing `switch_profile`/`update_stick_config`/`save_profiles` IPC calls. Pure diagram math (`src/utils/diagramGeometry.ts`) adds monotone Fritsch-Carlson spline curves (bypassing smoothing on binary/piecewise-linear segments), pointer hover interpolation, and radial dot-matrix illumination weights consumed cleanly by reactive Vue 3 components.

**Tech Stack:** Vue 3 (`<script setup lang="ts">`), TypeScript (`vue-tsc --noEmit`), Vite 6, SVG 2D graphics, `node --test`, `@vue/compiler-sfc`, Tauri v2 IPC (`src-tauri` read-only).

**Spec:** [`2027-01-02-ds-connect-v2-sticklabs-omahpawon-design.md`](../specs/2027-01-02-ds-connect-v2-sticklabs-omahpawon-design.md)

## Global Constraints
- Strictly zero modifications to `src-tauri/src/*.rs`, IPC contracts, or `profiles.json` schemas; preserve pre-existing uncommitted `src-tauri/src/profiles.rs`.
- Zero unslop anti-patterns: no exclamation marks (`!`) or emoji icons in UI strings, no glowing neon boxes/blobs, use existing `--slider-pct` fill track and neutral ramp tokens (`themes.ts`), single easing `cubic-bezier(0.22, 1, 0.36, 1)` respecting `prefers-reduced-motion`.
- Full EN / ID / JA dictionary key & `{placeholder}` parity checked via `tests/i18n.test.ts`.
- Windows builds execute inside `d:\Web Project\Gamesir to DS5\ds5-connect` with `npm.cmd` and `node --test tests/*.test.ts`.

## Review Focus
1. **Corrupt/empty `ds5_connect_slot_deck_v1` or missing bound profile name after external `profiles.json` change:** `loadSlotDeck()` must recover cleanly to the 4 default game slots (`P1: Apex Legends`, `P2: Warzone`, `P3: Fortnite`, `P4: Delta Force`) bound to valid existing profiles without throwing or leaving dangling `profileName`.
2. **Duplicate slot bindings or unslotted profile selected from `Settings -> General`:** UI must rely on tracked `activeSlotId` (`P1..P4 | null`) rather than blindly highlighting every slot referencing the same profile name.
3. **Buffered draft safety on `ProfileSettingsModal` (`Opsi 1`):** Switching `<select>` profile inside the modal, dragging `Y-Recoil` (`-20%..+20%`), toggling features, and pressing `Esc` / `×` / backdrop must leave live hardware & backend profiles untouched, and toggling `Point Adjustment` OFF must latch against re-enabling unless the `Y-Recoil` slider is explicitly dragged again.
4. **Truthful DSP curves under spline smoothing:** `buildSmoothSplinePath` must render straight piecewise segments when `linearSegmentsOnly: true` (`snap_binary === true` or `Custom` with `curvature < 0.05`) so sharp binary steps and sharp vertices never render false smooth shoulders, and `evaluateCurveHoverAt` must handle degenerate/out-of-bounds `normX` (`NaN`, `<0`, `>1`) safely.
5. **1020x700 viewport fit across EN/ID/JA & zero `v-for` template-ref errors:** `P1–P4` dock, `Omah Pawon` split modal, and `Sticks -> Curve` visualizers must fit cleanly at `1020x700` and `1280x760` with zero console errors or overflowing controls.

---

### File Map
- `src/utils/profileSlotMeta.ts` *(create)* & `tests/profile-slot-meta.test.ts` *(create)* — Slot deck seed, persistence, rename/delete reconciliation, monogram badge formatting, Omah Pawon modal buffered draft build/patch/dirty/save helpers.
- `src/utils/diagramGeometry.ts` *(modify)* & `tests/diagram-geometry.test.ts` *(modify)* — `buildSmoothSplinePath`, `evaluateCurveHoverAt`, `buildPolarDotMatrix`.
- `src/components/StickDotMatrixScope.vue` *(create)* — Stick Labs left/right dot-matrix reticle card (`Left stick >` / `Right stick >`) for `Home`.
- `src/components/ProfileSettingsModal.vue` *(create)* — Centered Omah Pawon split modal with left visual hero + 3 stats, right buffered profile/sliders/checklist/game tags + sticky footer.
- `src/components/HomeOverviewPanel.vue` *(modify)* — Stick Labs 3-column stage + `P1–P4` horizontal deck adhering to Option A click contract.
- `src/components/StickCurveEditor.vue`, `src/components/StickVisualizer.vue`, `src/components/AnalogModulePanel.vue` *(modify)* — Dynamic spline curve + differential shading + interactive hover crosshair/HUD + dot-matrix vector polar reticle.
- `src/App.vue`, `src/i18n/locales/{en,id,ja}.ts`, `tests/i18n.test.ts`, `tests/review-fixes.test.ts` *(modify)* — App-level slot deck & modal draft commit orchestration (`switch_profile` -> config updates -> `save_profiles`), full 3-language localization, contract tests.

---

### Task 1: Quick-Slot Store (`P1–P4`) & Buffered Modal Draft Logic

**Files:**
- Create: `src/utils/profileSlotMeta.ts`
- Create: `tests/profile-slot-meta.test.ts`

**Interfaces:**
- Consumes: `ProfileState`, `ProfileStoreSnapshot`, `OutputMode`, `CurveMode` (`src/types.ts`), `setProfileGame`, `getProfileGame` (`src/utils/profileGameMeta.ts`).
- Produces:
  - `SlotId = "P1" | "P2" | "P3" | "P4"`, `GameSlotEntry`, `ProfileSlotModalDraft`
  - `DEFAULT_SLOT_GAMES`, `loadSlotDeck(profiles, activeIndex, legacyGameMap): GameSlotEntry[]`
  - `saveSlotDeck(deck): void`, `parseGameTagsInput(raw): string[]`, `deriveGameMonogram(title): string`
  - `reconcileSlotDeck(deck, action, profiles): GameSlotEntry[]`
  - `resolveSlotForProfileSwitch(deck, activeSlotId, profileName): SlotId | null`
  - `createModalDraft(slot, profile): ProfileSlotModalDraft`, `applyProfileSelectionToDraft(draft, nextProfile): ProfileSlotModalDraft`, `isModalDraftDirty(initial, current): boolean`, `applyDraftPatchToProfile(target, draft): { stickChanged: boolean; gyroChanged: boolean; outputModeChanged: boolean }`

- [ ] **Step 1: Write failing RED unit tests in `tests/profile-slot-meta.test.ts`**

Cover:
1. Default seed when `ds5_connect_slot_deck_v1` is missing/corrupt builds `P1 Apex Legends`, `P2 Warzone`, `P3 Fortnite`, `P4 Delta Force` mapped cleanly to distinct `profiles` when available (`1..16` profiles safe).
2. `reconcileSlotDeck` handles `rename`, `delete` (fallback to `profiles[0].name`), and corrupted storage gracefully (Review Focus #1).
3. `resolveSlotForProfileSwitch` keeps `activeSlotId` pinned unambiguously even when two slots point to the same profile and returns `null` when switching to an unslotted profile (Review Focus #2).
4. `createModalDraft`, `applyProfileSelectionToDraft`, `isModalDraftDirty`, `parseGameTagsInput` (`1..3` cleaned tags), `deriveGameMonogram`, and `applyDraftPatchToProfile` verify:
   - Non-mutating draft editing (Review Focus #3).
   - `y_offset` preserves `-0.20..+0.20`; sliding `Y-Recoil` from `0` while `point_adjustment.enabled === false` enables `point_adjustment.enabled = true` and switches `"always"` -> `"while_firing"`; unchecking latches OFF (`pointAdjLatchedOff`) so slider only re-arms on explicit drag.
   - `rcEnabled` and `snapEnabled` stay completely decoupled in `applyDraftPatchToProfile` (`rc_filter.enabled` vs `snapback_filter.enabled`).

- [ ] **Step 2: Run test to verify RED failure**

Run: `node --test tests/profile-slot-meta.test.ts`
Expected: FAIL with `ERR_MODULE_NOT_FOUND` for `../src/utils/profileSlotMeta.ts`.

- [ ] **Step 3: Implement `src/utils/profileSlotMeta.ts`**

Implement pure slot deck persistence, monogram badges (`APEX`, `WZ`, `FN`, `DF`, or clean initials), `reconcileSlotDeck`, `resolveSlotForProfileSwitch`, `parseGameTagsInput`, and modal buffered draft helpers matching exact exported signatures.

- [ ] **Step 4: Run test & typecheck to verify GREEN pass**

Run: `node --test tests/profile-slot-meta.test.ts; .\node_modules\.bin\vue-tsc.cmd --noEmit`
Expected: All assertions pass (`0` fail) and `vue-tsc` exits `0`.

- [ ] **Step 5: Commit**

```bash
git add src/utils/profileSlotMeta.ts tests/profile-slot-meta.test.ts
git commit -m "feat(slots): add P1-P4 quick-slot store and buffered modal draft logic"
```

---

### Task 2: Dynamic Spline, Hover Telemetry & Polar Dot-Matrix Helpers

**Files:**
- Modify: `src/utils/diagramGeometry.ts`
- Modify: `tests/diagram-geometry.test.ts`

**Interfaces:**
- Consumes: `Point2D` (`src/utils/diagramGeometry.ts`).
- Produces:
  - `buildSmoothSplinePath(samples: readonly Point2D[], mapX: (nx: number) => number, mapY: (ny: number) => number, opts?: { linearSegmentsOnly?: boolean }): string`
  - `evaluateCurveHoverAt(samples: readonly Point2D[], normX: number): { x: number; y: number; slope: number; rawByte: number } | null`
  - `PolarDot { x: number; y: number; ringFrac: number; glow: number; r: number }`
  - `buildPolarDotMatrix(rings: readonly { radius: number; count: number }[], cx: number, cy: number, plotR: number, activeX: number, activeY: number): PolarDot[]`

- [ ] **Step 1: Add failing RED unit tests to `tests/diagram-geometry.test.ts`**

Cover:
1. `buildSmoothSplinePath` outputs smooth `C` cubic Bezier segments by default on smooth/curved points, AND emits pure `M / L` segments when `{ linearSegmentsOnly: true }` (Review Focus #4).
2. `evaluateCurveHoverAt` interpolates normalized `y`, finite `slope`, and clamped `rawByte` (`0..255`), returning `null` on `<2` samples or `NaN` `normX`, clamping out-of-range `<0` / `>1` cleanly (Review Focus #4).
3. `buildPolarDotMatrix` places concentric rings around `(cx, cy)` and increases `.glow` `[0..1]` & radius only on dots angularly/radially close to `(activeX, activeY)`, keeping zero glow at `(0, 0)`.

- [ ] **Step 2: Run test to verify RED failure**

Run: `node --test tests/diagram-geometry.test.ts`
Expected: FAIL because new exports are undefined.

- [ ] **Step 3: Implement `buildSmoothSplinePath`, `evaluateCurveHoverAt`, and `buildPolarDotMatrix` in `src/utils/diagramGeometry.ts`**

Compute Fritsch-Carlson monotone tangents clamped safely when monotonicity changes (`secant === 0` or opposite signs -> `0` tangent) so SVG splines never overshoot `[0, 1]`, falling back to `M/L` when `linearSegmentsOnly: true`.

- [ ] **Step 4: Run test & typecheck to verify GREEN pass**

Run: `node --test tests/diagram-geometry.test.ts; .\node_modules\.bin\vue-tsc.cmd --noEmit`
Expected: All assertions pass (`0` fail) and `vue-tsc` exits `0`.

- [ ] **Step 5: Commit**

```bash
git add src/utils/diagramGeometry.ts tests/diagram-geometry.test.ts
git commit -m "feat(diagrams): add Fritsch-Carlson spline, hover interpolation, and polar dot-matrix math"
```

---

### Task 3: Stick Labs Home Components (`StickDotMatrixScope.vue` & `HomeOverviewPanel.vue`) + `ProfileSettingsModal.vue` + i18n

**Files:**
- Modify: `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`
- Modify: `tests/i18n.test.ts`
- Create: `src/components/StickDotMatrixScope.vue`
- Create: `src/components/ProfileSettingsModal.vue`
- Modify: `src/components/HomeOverviewPanel.vue`
- Create/Modify Tests: `tests/profile-slot-meta.test.ts`, `tests/review-fixes.test.ts`

**Interfaces:**
- Consumes: Task 1 (`profileSlotMeta.ts`), Task 2 (`buildPolarDotMatrix`, `buildSmoothSplinePath`), `DualSenseHeroStage.vue`, `NavIcon.vue`, `ValStepper.vue`, `src/utils/rangeTrackSync.ts`.
- Produces:
  - `StickDotMatrixScope.vue` (`title`, `normX`, `normY`, `deadzoneInnerPct`, `badgeText?`, `side: "left" | "right"`, emits `open-stick`)
  - `ProfileSettingsModal.vue` (`open`, `slot`, `slots`, `profiles`, `activeProfileName`, emits `close`, `switch-modal-slot`, `save-apply`, `clone-profile`, `open-full-curve`)
  - Updated `HomeOverviewPanel.vue` (`slots`, `activeSlotId`, `store`, `profile`, `telemetry`, emits `activate-slot`, `open-slot-modal`, `set-output-mode`, `navigate-tool`)

- [ ] **Step 1: Update `tests/i18n.test.ts` & add failing RED template/modal assertions in `tests/review-fixes.test.ts`**

Add keys assertion in `tests/i18n.test.ts` replacing obsolete `formatTriggerHairLabel`/`formatGyroModeLabel` Home checks with slot/modal key parity (`slots.onNow`, `slots.switchTo`, `slots.manageAll`, `modal.saveApply`, `modal.rcFilter`, `modal.snapbackGuard`, `modal.pointAdj`, `modal.bitZones`, `modal.gyroAa`, `curveEd.rawByte`), and add RED test in `tests/review-fixes.test.ts` asserting `ProfileSettingsModal.vue` compiles via `@vue/compiler-sfc`, handles `Esc` / backdrop dismiss cleanly, and `HomeOverviewPanel.vue` uses `StickDotMatrixScope` + 4-slot `P1–P4` dock.

- [ ] **Step 2: Run tests to verify RED failure**

Run: `node --test tests/i18n.test.ts tests/review-fixes.test.ts`
Expected: FAIL on missing files/keys.

- [ ] **Step 3: Populate new EN/ID/JA keys (`slots.*`, `modal.*`, `curveEd.*`), create `StickDotMatrixScope.vue` & `ProfileSettingsModal.vue`, and rewrite `HomeOverviewPanel.vue`**

Implement:
- `StickDotMatrixScope.vue`: Stick Labs clickable header (`Left stick >` / `Right stick >`), concentric SVG dot-matrix driven by `buildPolarDotMatrix`, deadzone threshold ring, live orb & vector chord, and bold bottom percentage figure.
- `ProfileSettingsModal.vue`: Split dialog (`max-width: 780px`) with keyboard focus/Esc trap, left game visual preview + miniature live curve SVG + 3-stat architectural strip (`R/L DZ`, `RC Filter`, `Output`), right profile `<select>`, `Virtual DS4 | Pass-Thru` & `Linear | Precision | Fast | Custom` pills, `Deadzone Inner` (`0..25%`) & `Y-Recoil` (`-20%..+20%`, latched Point Adj OFF safety & `while_firing` auto-arm) sliders, 5 separate interactive hardware checklist rows (`RC Filter`, `Snapback Guard`, `Point Adj`, `Bit Zones`, `Gyro AA`), game tags input (`1..3` tags), inline unsaved dirty prompt on `< P1 >` switch, `[Clone]`, `[Open Curve ->]`, and primary **`Save & Apply`** CTA.
- `HomeOverviewPanel.vue`: 3-column Stick Labs stage (`Left stick >` dot scope | `"You're on P1"` + active game + `DualSenseHeroStage` | `Right stick >` dot scope) over crisp 4-column horizontal `P1..P4` dock enforcing `Opsi A` (inactive slot switches slot; active slot / game row opens `ProfileSettingsModal`) + `Manage in Settings` shortcut.

- [ ] **Step 4: Run tests & `vue-tsc` to verify GREEN pass**

Run: `node --test tests/*.test.ts; .\node_modules\.bin\vue-tsc.cmd --noEmit`
Expected: All unit tests pass and `vue-tsc` exits `0`.

- [ ] **Step 5: Commit**

```bash
git add src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts src/components/StickDotMatrixScope.vue src/components/ProfileSettingsModal.vue src/components/HomeOverviewPanel.vue tests/i18n.test.ts tests/review-fixes.test.ts
git commit -m "feat(home,modal): build Stick Labs P1-P4 Home and buffered Omah Pawon settings modal"
```

---

### Task 4: Upgrade Interactive Diagrams (`StickCurveEditor.vue`, `StickVisualizer.vue`, `AnalogModulePanel.vue`)

**Files:**
- Modify: `src/components/StickCurveEditor.vue`
- Modify: `src/components/StickVisualizer.vue`
- Modify: `src/components/AnalogModulePanel.vue`
- Modify Tests: `tests/review-fixes.test.ts`

**Interfaces:**
- Consumes: Task 2 (`buildSmoothSplinePath`, `evaluateCurveHoverAt`, `buildPolarDotMatrix`).
- Produces: Reactive hover crosshair HUD, Fritsch-Carlson cubic splines with differential `1:1` comparison ribbons, click-to-add custom curve point, truthful piecewise linear render for `snap_binary` / sharp linear custom curves, and reactive dot-matrix polar scope in `Sticks`.

- [ ] **Step 1: Add failing RED component checks in `tests/review-fixes.test.ts`**

Verify `@vue/compiler-sfc` compilation and confirm:
- `StickCurveEditor.vue` imports `buildSmoothSplinePath` + `evaluateCurveHoverAt`, renders hover crosshair + interactive curve path (`linearSegmentsOnly: curveMode.type === 'custom' && curveMode.curvature < 0.05`), and supports differential `buildDeviationBandPath` shading against `1:1` identity.
- `StickVisualizer.vue` imports `buildPolarDotMatrix` + `buildDeadzoneWedgePath` for reactive vector illumination and directional arc feedback.
- `AnalogModulePanel.vue` passes `linearSegmentsOnly: activeTrigHw.snap_binary` when smoothing trigger curves (`mouse_click_trigger` truthfulness).

- [ ] **Step 2: Run test to verify RED failure**

Run: `node --test tests/review-fixes.test.ts`
Expected: FAIL before diagram components are updated.

- [ ] **Step 3: Upgrade `StickCurveEditor.vue`, `StickVisualizer.vue`, and `AnalogModulePanel.vue` charts**

Upgrade visuals smoothly using existing theme CSS variables (`--scope-bg`, `--coral`, `--ice`, `--warn`), subtle optical radial vignette backgrounds, smooth spline + bidirectional delta fill, pointer hover crosshair + dynamic floating HUD pill (`In % → Out % · ×Slope · B{0..255}`), click-near-spline add-point when in Custom mode (`<= 8` interior points), and dot-matrix proximity illumination in `StickVisualizer.vue`.

- [ ] **Step 4: Run tests, `vue-tsc`, and `vite build` to verify GREEN pass**

Run: `node --test tests/*.test.ts; npm.cmd run build`
Expected: `0` TS test failures, `vue-tsc` + `vite build` exit `0` with `0` warnings.

- [ ] **Step 5: Commit**

```bash
git add src/components/StickCurveEditor.vue src/components/StickVisualizer.vue src/components/AnalogModulePanel.vue tests/review-fixes.test.ts
git commit -m "feat(diagrams): upgrade curve editor and polar visualizer with smooth splines, hover HUD, and dot-matrix reticle"
```

---

### Task 5: Wire Slot Deck + Buffered Modal Commit Pipeline in `App.vue`, Audit Live Screenshots (`1280x760` & `1020x700`), & Final Verification

**Files:**
- Modify: `src/App.vue`
- Modify: `src/styles.css` (responsive & modal styles if shared globals needed)
- Modify/Verify: `tests/review-fixes.test.ts`, `tests/i18n.test.ts`, `tests/design-tokens.test.ts`

**Interfaces:**
- Consumes: Tasks 1–4 (`profileSlotMeta.ts`, `HomeOverviewPanel.vue`, `ProfileSettingsModal.vue`).
- Produces: Complete end-to-end Home slot activation, active-slot modal launch, buffered modal `Save & Apply` IPC commit (`switch_profile` -> `update_stick_config` -> `update_gyro_config` -> `set_output_mode` -> `save_profiles`), profile rename/delete reconciliation into `slotDeck`.

- [ ] **Step 1: Update `tests/review-fixes.test.ts` (if needed) to verify `App.vue` mounts `<ProfileSettingsModal>` and runs `reconcileSlotDeck` on profile rename/delete**

Assert `App.vue` compiles/contains `@activate-slot`, `@open-slot-modal`, `<ProfileSettingsModal`, and `reconcileSlotDeck` calls in `renameActiveProfileDirect` & `onDeleteProfile`.

- [ ] **Step 2: Run test to verify RED failure**

Run: `node --test tests/review-fixes.test.ts`
Expected: FAIL before `App.vue` is wired.

- [ ] **Step 3: Wire `slotDeck`, `activeSlotId`, `modalSlotId`, buffered `saveModalDraft`, and `reconcileSlotDeck` inside `src/App.vue`**

Ensure:
- Switching slots via `Home` (`activate-slot`) invokes `await onSwitchProfile(idx)` only when changing backend profile and updates `activeSlotId`.
- Saving from `ProfileSettingsModal` (`save-apply`) switches profile if bound `profileName` changed, applies draft patches onto `store.value.profiles[active_index]` + commits `update_stick_config` / `update_gyro_config` / `set_output_mode` / `save_profiles`, updates `slotDeck` + `profileGameMap`, calls `refreshCurveSamples()`, shows localized toast, and closes cleanly.
- Switching profiles from `Settings -> General` updates `activeSlotId = resolveSlotForProfileSwitch(...)`.

- [ ] **Step 4: Run Full Test Suite (`node --test`, `vue-tsc`, `vite build`, `cargo test --lib`) & Headless Chromium Live Verification (`1280x760` + `1020x700` across EN/ID/JA)**

Verify live:
1. Home displays 4 slots (`P1 Apex Legends`, `P2 Warzone`, `P3 Fortnite`, `P4 Delta Force`) + dot-matrix left/right wings flanking DualSense hero.
2. Clicking `P2` switches to `P2` (`On now`) without opening modal; clicking `Warzone` on now-active `P2` opens Omah Pawon `ProfileSettingsModal`.
3. Inside modal: changing profile `<select>` / dragging sliders / hitting `Esc` leaves active profile intact; changing + clicking `Save & Apply` persists cleanly.
4. `Sticks -> Curve`: smooth spline + differential fill + hover crosshair tooltip + dot-matrix polar reticle animate smoothly with zero console/page errors at both `1280x760` and `1020x700`.

- [ ] **Step 5: Final Commit & Whole-Branch Pro Review + Tauri Desktop Build**

Commit final `App.vue` + style polish, run whole-branch Pro code review (`e53df6b..HEAD`), resolve any findings, rebuild `DS Connect.exe` / NSIS installer via `npm.cmd run tauri build`.
