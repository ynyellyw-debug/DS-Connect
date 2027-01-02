# Point Adjustment Fix & Profile Share Code Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix the misaligned Point Adjustment D-pad and footer buttons in `Sticks → Curve`, and add an offline `DS5C1:` compressed Profile Share-Code encode/decode/import system across Settings, Home P1–P4 Modal, Rust backend, and preview fallback.

**Architecture:** Extract pure layout CSS classes for Point Adjustment (`.pa-dpad`, `.btn.pa-nudge-btn`, `.pa-presets-row`) in `src/styles.css` + `src/App.vue`, and build a zero-dependency TypeScript codec (`src/utils/profileShareCode.ts`) backed by native `CompressionStream('deflate-raw')` + CRC-32 + strict clamping. Pair it with an atomic `import_profile` command in `src-tauri/src/profiles.rs` / `lib.rs` (plus `previewFallback.ts`) that preserves target stick/gyro physical calibration on import.

**Tech Stack:** Vue 3 + TypeScript (`vue-tsc`, `node --test`), Vanilla CSS (`styles.css` + 5 theme sheets), Rust (`tauri`, `serde_json`, `cargo test`).

**Spec:** `docs/superpowers/specs/2027-01-02-point-adj-layout-and-profile-share-code-design.md`

## Global Constraints

- Zero new external npm or Cargo dependencies (`CompressionStream('deflate-raw')` and built-in TypeScript/Rust only).
- `en.ts`, `id.ts`, and `ja.ts` must keep exact key and `{placeholder}` parity, with zero `!` and zero emoji characters (`tests/i18n.test.ts`).
- Importing a profile share code must NEVER overwrite the target user's `left_stick.calibration`, `right_stick.calibration`, `gyro.calibration`, or `hardware_modules` / `hardware_triggers` / `hardware_switches`.
- Must pass `node --test tests/*.test.ts`, `.\node_modules\.bin\vue-tsc.cmd --noEmit`, `cargo test --manifest-path src-tauri/Cargo.toml`, live browser check across themes + EN/ID/JA, and Windows Tauri `.exe` build (`DS Connect.exe` synced).

## Review Focus

1. Truncated or mistyped share code (missing tail characters or altered byte): CRC-32 check fails before parsing JSON and returns deterministic checksum error without mutating active profiles.
2. Zip-bomb / huge payload pasted into import box: Decoder enforces 16 KB string cap + 64 KB streaming inflation byte limit cleanly.
3. Malformed JSON / `__proto__` prototype pollution / `NaN` / `Infinity` / out-of-range floats: Sanitizer strips dangerous keys and clamps floats to Rust DSP safe bounds.
4. Importing onto a different controller / colliding profile name: Target stick/gyro `calibration` and store-level `hardware_modules` stay untouched; duplicate name appends `(Shared)` / `(Shared N)` automatically.
5. Theme compatibility for Point Adjustment controls: `.btn.pa-nudge-btn` keeps `min-height: 0` and clean `24×24px` spacing across all 5 active themes (`persona5`, `persona3`, `nier-yorha`, `evangelion-magi`, `zzz-hdd`) without overlapping the SVG dial.

---

### Task 1: Fix Point Adjustment Button Positioning & Mode Localization

**Files:**
- Modify: `src/styles.css`
- Modify: `src/App.vue`
- Test: `tests/review-fixes.test.ts`

**Interfaces:**
- Consumes: `t("stick.modeAlways" | "stick.modeAds" | "stick.modeFiring" | "stick.modeAdsFire")`, `.btn`, `.btn-sm`, `.btn-selected`, `.seg-group`, `.seg-btn` from `src/styles.css` and `src/i18n/`.
- Produces: Clean `.pa-workspace`, `.pa-dpad`, `.btn.pa-nudge-btn`, `.pa-mode-row`, `.pa-presets-row`, `.pa-preset-btn` CSS rules and aligned Point Adjustment markup in `src/App.vue`.

- [ ] **Step 1: Write failing regression test for Point Adjustment layout classes & mode localization**

Add a test in `tests/review-fixes.test.ts` reading `src/App.vue` and `src/styles.css` verifying `.pa-dpad` uses `24px 64px 24px` tracks (no hardcoded `18px`/`20px` colliding with `min-height: 30px`), `.btn.pa-nudge-btn` sets `min-height: 0` and uniform width/height, presets use `.pa-presets-row` with `.btn.btn-sm.pa-preset-btn` (not stacked `.seg-group`), and Point Adjustment mode buttons bind `t("stick.modeAlways")`, `t("stick.modeAds")`, `t("stick.modeFiring")`, `t("stick.modeAdsFire")`.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test tests/review-fixes.test.ts`
Expected: FAIL asserting `.pa-dpad`, `.pa-nudge-btn`, `.pa-presets-row` and `t("stick.modeAlways")` in Point Adjustment block.

- [ ] **Step 3: Add `.pa-*` layout CSS in `src/styles.css` and update Point Adjustment markup in `src/App.vue`**

Add compact centered D-pad layout (`.pa-workspace`, `.pa-dpad`, `.pa-radar-svg`, `.btn.pa-nudge-btn` with `min-height: 0; width: 24px; height: 24px; padding: 0;`), `.pa-mode-row`, and `.pa-presets-row` / `.btn.pa-preset-btn` in `src/styles.css`. Update `src/App.vue` lines 2948–3136 to use these classes and localized `t("stick.mode*")` labels.

- [ ] **Step 4: Run tests to verify Point Adjustment layout checks & typecheck pass**

Run: `node --test tests/review-fixes.test.ts && .\node_modules\.bin\vue-tsc.cmd --noEmit`
Expected: PASS and exit 0.

- [ ] **Step 5: Commit Task 1**

`git add tests/review-fixes.test.ts src/styles.css src/App.vue && git commit -m "fix(ui): align point adjustment dpad, preset buttons, and mode i18n"`

---

### Task 2: Build Offline Profile Share-Code Codec (`DS5C1:...`) with Strict Validation

**Files:**
- Create: `src/utils/profileShareCode.ts`
- Test: `tests/profile-share-code.test.ts`

**Interfaces:**
- Consumes: `ProfileState`, `StickConfig`, `TriggerConfig`, `BumperConfig`, `GyroConfig`, `LightbarConfig` from `../types`.
- Produces:
  - `SHARE_CODE_PREFIX = "DS5C1:"`
  - `encodeProfileShareCode(profile: ProfileState, gameTag?: string): Promise<string>`
  - `decodeProfileShareCode(raw: string): Promise<DecodedShareCodeResult>`
  - `buildProfileFromShareImport(baseProfile: ProfileState, decoded: DecodedSharePayload, overrideName?: string): ProfileState`

- [ ] **Step 1: Write failing tests covering encode/decode roundtrip, privacy/calibration strip, CRC mismatch, zip-bomb cap, and pollution/range clamp**

Create `tests/profile-share-code.test.ts` testing:
1. Roundtrip full profile (`right_stick` curve, bit zones, point adjustment, triggers, bumpers, gyro, lightbar, `output_mode`, optional `gameTag`) produces a compact `DS5C1:` string and restores every tuning setting accurately.
2. Source stick `calibration` (`center_x: 133`, `rim_gains: [1.18, ...]`) and `gyro.calibration.bias_dps` are NOT leaked in encoded payload and `buildProfileFromShareImport` keeps the receiver's local calibration untouched.
3. Corrupting 1 character triggers `{ ok: false, errorCode: "checksum_mismatch" }`.
4. Wrong prefix/base64 returns `{ ok: false, errorCode: "invalid_format" }` and inflated > 64 KB bombs return `{ ok: false, errorCode: "payload_too_large" }`.
5. Prototype pollution (`__proto__`) and out-of-range floats (`deadzone.inner: 5`, `point_adjustment.y_offset: 9`) clamp cleanly within safe bounds.

- [ ] **Step 2: Run test to verify it fails**

Run: `node --test tests/profile-share-code.test.ts`
Expected: FAIL cannot resolve `../src/utils/profileShareCode.ts`.

- [ ] **Step 3: Implement `src/utils/profileShareCode.ts`**

Implement table-driven CRC-32, base64url helpers, `CompressionStream("deflate-raw")` / bounded `DecompressionStream("deflate-raw")` (`MAX_INFLATED_BYTES = 65536`), baseline canonical profile omission (stripping all `calibration` fields cleanly), prototype-safe sanitizer + domain clamping matching Rust DSP ranges, preview summary extractor, and `buildProfileFromShareImport`.

- [ ] **Step 4: Run share-code tests**

Run: `node --test tests/profile-share-code.test.ts`
Expected: PASS (all cases green).

- [ ] **Step 5: Commit Task 2**

`git add tests/profile-share-code.test.ts src/utils/profileShareCode.ts && git commit -m "feat(profile): add offline compressed DS5C1 share code codec and validator"`

---

### Task 3: Add Calibration-Safe `import_profile` in Rust Backend & Browser Preview Fallback

**Files:**
- Modify: `src-tauri/src/profiles.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src/utils/previewFallback.ts`
- Test: `tests/preview-fallback.test.ts` (+ Rust `profiles.rs` unit tests)

**Interfaces:**
- Consumes: `ProfileState`, `ProfileStore`, `profiles::save_to_path`, `sanitize_profile_name` (`MAX_PROFILES = 64`).
- Produces:
  - Rust: `ProfileStore::import_profile(&mut self, imported: ProfileState, replace_active: bool) -> Result<usize, String>` and `#[tauri::command] fn import_profile(state: State<AppState>, profile: ProfileState, replace_active: bool) -> Result<StoreSnapshot, String>`.
  - Frontend Preview: `import_profile` handler in `src/utils/previewFallback.ts`.

- [ ] **Step 1: Write failing Rust & preview-fallback tests for `import_profile`**

Add Rust unit tests in `src-tauri/src/profiles.rs` for:
- Importing with `replace_active = false` creates a new deduplicated profile (`Name`, `Name (Shared)`, `Name (Shared 2)`), activates it, sanitizes non-finite values, and **preserves receiver's `left_stick.calibration`, `right_stick.calibration`, and `gyro.calibration`**.
- Importing with `replace_active = true` overwrites tuning of the active profile in-place while retaining active profile's physical calibrations.
- Enforces `MAX_PROFILES` when appending new profile.
Add matching test assertion in `tests/preview-fallback.test.ts` for `handlePreviewInvoke(boot, "import_profile", { profile: ..., replaceActive: false })`.

- [ ] **Step 2: Run Rust & preview tests to verify failure**

Run: `cargo test --manifest-path src-tauri/Cargo.toml import_profile ; node --test tests/preview-fallback.test.ts`
Expected: FAIL (`import_profile` not found).

- [ ] **Step 3: Implement `ProfileStore::import_profile`, Tauri command `import_profile`, and `previewFallback.ts` handler**

Implement `ProfileStore::import_profile` cleanly in `src-tauri/src/profiles.rs`, wire `#[tauri::command] fn import_profile` in `src-tauri/src/lib.rs` (including `tauri::generate_handler!`), and mirror exact calibration preservation + unique name dedupe in `src/utils/previewFallback.ts`.

- [ ] **Step 4: Run Rust tests and preview fallback tests**

Run: `cargo test --manifest-path src-tauri/Cargo.toml && node --test tests/preview-fallback.test.ts`
Expected: PASS (all Rust & preview tests green).

- [ ] **Step 5: Commit Task 3**

`git add src-tauri/src/profiles.rs src-tauri/src/lib.rs src/utils/previewFallback.ts tests/preview-fallback.test.ts && git commit -m "feat(backend): add calibration-safe import_profile IPC command and preview handler"`

---

### Task 4: Wire Copy Code & Import Code UI in Settings, Home P1–P4 Modal & Localization (EN / ID / JA)

**Files:**
- Modify: `src/i18n/locales/en.ts`, `src/i18n/locales/id.ts`, `src/i18n/locales/ja.ts`
- Modify: `src/components/SettingsHubPanel.vue`
- Modify: `src/components/ProfileSettingsModal.vue`
- Modify: `src/App.vue`
- Test: `tests/i18n.test.ts`, `tests/design-tokens.test.ts`

**Interfaces:**
- Consumes: `encodeProfileShareCode`, `decodeProfileShareCode` from `../utils/profileShareCode`, Tauri `import_profile`, `t(...)`.
- Produces: Copy Code + collapsible/inline Import Code workflow in `SettingsHubPanel.vue` (`General & Profiles`) and `ProfileSettingsModal.vue`, synced in `App.vue` (`onImportShareCode`) including `slotDeck` / `profileGameMap` updates and EN/ID/JA localized copy/error messages.

- [ ] **Step 1: Write failing tests for i18n share-code keys & Settings/Modal/App SFC template integration**

Add assertions in `tests/review-fixes.test.ts` verifying EN/ID/JA share-code keys exist and pass clean-copy checks (`!`/emoji free via `tests/i18n.test.ts`), `SettingsHubPanel.vue`, `ProfileSettingsModal.vue`, and `App.vue` expose Copy/Import handlers and compile cleanly via `@vue/compiler-sfc`.

- [ ] **Step 2: Run test to verify failure**

Run: `node --test tests/review-fixes.test.ts tests/i18n.test.ts`
Expected: FAIL missing new share-code i18n keys / handlers.

- [ ] **Step 3: Add EN/ID/JA localization keys and implement Copy/Import UI + App.vue handler**

- Add `share.*` keys cleanly in `en.ts`, `id.ts`, and `ja.ts` (zero `!` or emoji!).
- Build shared/reusable lightweight share-code actions cleanly or focused inline card in `SettingsHubPanel.vue` + compact bar in `ProfileSettingsModal.vue` (Copy Code button + Import Code toggleable composer with live decoded summary preview, editable name, `[ ] Replace active profile` checkbox, inline validation feedback, and Apply button).
- Wire `onCopyProfileCode(targetProfile?)` and `onImportShareCode(decodedProfile, replaceActive, targetName, gameTag?)` in `src/App.vue`, invoking `import_profile`, refreshing `curveSamples`, updating `profileGameMap` & `slotDeck` / `activeSlotId`, and notifying toast cleanly.

- [ ] **Step 4: Run full frontend test suite + `vue-tsc` + Rust tests**

Run: `node --test tests/*.test.ts && .\node_modules\.bin\vue-tsc.cmd --noEmit && cargo test --manifest-path src-tauri/Cargo.toml`
Expected: 100% PASS, exit 0.

- [ ] **Step 5: Commit Task 4**

`git add src/i18n/locales/en.ts src/i18n/locales/id.ts src/i18n/locales/ja.ts src/components/SettingsHubPanel.vue src/components/ProfileSettingsModal.vue src/App.vue tests/review-fixes.test.ts && git commit -m "feat(ui): add Profile Share Code copy & import in Settings and Home modal"`

---

### Final Verification & Build Gate

1. **Automated Suite:** `node --test tests/*.test.ts`, `.\node_modules\.bin\vue-tsc.cmd --noEmit`, `cargo test --manifest-path src-tauri/Cargo.toml` — all green with 0 failures/skips.
2. **Browser Visual Inspection (via Vite + `browser` subagent):** Verify `Sticks → Curve` Point Adjustment D-pad + Mode + Preset rows look crisp and unclipped across themes (`NERV MAGI`, `Persona 5`, `Persona 3`, `NieR YoRHa`, `ZZZ Phaethon`), and test Copy Code + Import Code preview/apply workflow in `Settings → General & Profiles` + Home P1–P4 modal across EN / ID / JA.
3. **Whole-Branch Pro Review:** Dispatch fresh code reviewer across diff for regressions/security/UX bugs; fix any Critical/Important findings via TDD.
4. **Windows Release Build & Binary Sync:** Run `npm.cmd run tauri build` and sync `src-tauri\target\release\ds5-connect.exe` to `D:\Web Project\Gamesir to DS5\DS Connect.exe`, verifying identical byte size & SHA256.
