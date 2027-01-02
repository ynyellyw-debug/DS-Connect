# Point Adjustment Button Layout Fix & Profile Share-Code Design

**Date:** 2027-01-02  
**Branch:** `feat/bit-zones-ads-bumper`  
**Status:** Approved (`seutuju dan opsi a`)

## Intent

1. Fix the cluttered, overlapping directional nudge buttons (`▲ ◀ ▶ ▼`) and stacked mode/preset button rows inside **Point Adjustment (AR & AA)** (`Sticks → Curve`).
2. Add an offline, portable **Profile Share Code** feature ("Copy Settings via Kode Profil") so Player A can share complete profile tuning with Player B via chat/Discord, while preserving Player B's physical controller calibration and analog module hardware compensation layer.

## Scope & Decisions

### 1. Point Adjustment Layout Fix (`Sticks → Curve`)
- **Root Cause:**
  - `.pa-dpad` directional buttons in `App.vue` inherit global `.btn { min-height: 30px; padding: 5px 12px; }` inside an undersized CSS grid (`20px 60px 20px` cols, `18px 60px 18px` rows), causing `▲` and `▼` to clip/overlap the 60px compass radar SVG and stretching `◀` / `▶` vertically.
  - Both the mode row (`Always` / `While ADS` / `While Firing` / `ADS + Fire`) and quick preset row (`0.8% AA` / `2.5% Light` / `4.8% SMG` / `6.5% Zero`) stack as two consecutive `.seg-group` tracks without clear button separation on presets, and the mode labels bypass `t("stick.mode*")` translations.
- **Solution:**
  - Dedicated classes `.pa-workspace`, `.pa-dpad`, `.pa-radar-svg`, `.btn.pa-nudge-btn` (`min-height: 0; width: 24px; height: 24px; padding: 0;`) around a `64×64` radar dial with `4px` grid gap.
  - `.pa-mode-row` uses localized `t("stick.modeAlways" | "stick.modeAds" | "stick.modeFiring" | "stick.modeAdsFire")`.
  - `.pa-presets-row` (`display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 6px;`) renders `.btn.btn-sm.pa-preset-btn` buttons with `.btn-selected` highlight when active across all 5 visual themes.

### 2. Offline Profile Share Code (`DS5C1-...`) — Opsi A
- **Approaches Considered:**
  - **Opsi A (Chosen): Offline Compressed Code (`DS5C1:<base64url>.<crc32hex>`)** using Web standard `CompressionStream("deflate-raw")` + `DecompressionStream("deflate-raw")`, compact default-omission serialization, and CRC-32 verification. Zero backend server, works offline forever, ~350–700 chars typical length.
  - **Opsi B (Rejected): Online Cloud Short Code** — requires server hosting, auth/abuse protection, and breaks offline.
- **Security & Calibration Isolation Guarantees:**
  - Encoder **never embeds** `left_stick.calibration`, `right_stick.calibration`, or `gyro.calibration` (nor hardware module layers, which live at store level).
  - Decoder strips whitespace/newlines, verifies `DS5C1:` prefix + 8-hex CRC-32 before inflation, hard-caps inflated byte length at `64 KiB` (deflate-bomb protection), strips `__proto__` / `constructor` / `prototype` keys, validates enums, clamps every numeric parameter to DSP bounds (`dsp.rs` / `triggers.rs` / `bumpers.rs` / `gyro.rs`), and returns a clean preview summary before applying.
- **Persistence & UX Behavior:**
  - Rust backend adds `import_profile(profile: ProfileState, replace_active: bool)` in `src-tauri/src/lib.rs` + `ProfileStore::import_profile` in `src-tauri/src/profiles.rs`, always retaining local device `calibration` from `store.active()`, sanitizing all floats/names, deduplicating profile names when creating a new profile, bumping revision, and writing atomically to `%APPDATA%\ds-connect\profiles.json`.
  - `src/utils/previewFallback.ts` implements matching `import_profile` behavior for browser/headless testing.
  - **Import behavior:** Creates a **new profile** by default (with optional `[ ] Replace active profile` checkbox and editable profile name before applying), updates Home slot game metadata if a `gameTag` is attached, and shows EN/ID/JA localized controls + clear checksum/format errors in **Settings → General & Profiles** (`SettingsHubPanel.vue`) and **Home P1–P4 Modal** (`ProfileSettingsModal.vue`).
