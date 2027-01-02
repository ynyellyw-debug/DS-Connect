# DS Connect v2 — Top-Bar Studio Workstation, Per-Game Home & Unslop UI Overhaul Spec

## 1. Intent & Why

Although an earlier pass added design tokens and localization scaffolding, desktop screenshots revealed five unresolved UX flaws:
1. The left vertical sidebar (`252px`) crushed the left control column into a dense single-column stack while leaving ~45% of the right-hand canvas empty dead black space.
2. Status chips, nav badges, `.pill` indicators, stark white solid buttons, and bright red square-thumbed range sliders looked noisy ("norak" / neon gamer chrome) rather than calm, deliberate instrument engineering.
3. Heavy reliance on monospace typography made general UI labels look rigid.
4. Roughly half of secondary labels, tooltips, select options, and preset tags remained hardcoded in English/Indonesian rather than following the selected language (`EN / ID / JA`).
5. `Active profile` cluttered the bottom-left dock instead of living in `Settings` while a dedicated `Home` view should present per-game active profile cards and an organic sculpted DualSense `Live Input` hardware model.

This specification establishes the approved **v2 Top-Bar Studio Workstation** overhaul built strictly on **21st.dev** patterns and **Unslop** craft principles, leaving all Rust backend DSP math, Tauri IPC contracts, and existing `profiles.json` configs untouched.

---

## 2. Approaches Considered

- **Approach A (Selected — Pure Top-Bar Studio Workstation + Per-Game Home + `Active Profile` in Settings):**
  Remove the left vertical sidebar completely (`+252px` horizontal workspace reclaimed). Use a clean `52px` horizontal Top Bar (`Home`, `Sticks`, `Triggers`, `Bumpers`, `Gyro`, `Lightbar`, `Settings`) + compact right status/language/profile chip, move full profile CRUD to `Settings -> General & Profiles`, showcase per-game profile cards and a sculpted `Live Input` DualSense hero stage on `Home`, and balance every tuning screen as an even 2-column split (`44%` Visuals + Presets / `56%` 2-Column Parameter Cards).
  - *Trade-off:* Removes persistent sidebar visibility across tabs, solved cleanly by placing `Live Input` on `Home` (Option A approved) and `Lightbar`, and linking active profile click-through to `Settings`.
- **Approach B (Rejected — Narrowed `180px` Left Sidebar):**
  Retains `180px` vertical chrome, still forcing parameter cards into narrow single-column scrolls on `1200–1340px` non-maximized windows and cramping long `ID` / `JA` translations.

---

## 3. Core Architecture & Navigation

### 3.1 Single Top-Bar Chrome (Zero Vertical Sidebar)
- **Window Ergonomics:** Tuned first for windowed desktop usage (`1200×760`–`1340×840`, scaling cleanly down to `minWidth: 1020`, `minHeight: 700`) with zero horizontal page overflow.
- **Top Header Row (`52px` height, `1px` bottom hairline):**
  - Left: Compact `DS Connect` brand mark + wordmark.
  - Center-Left: **7 Top-Level Tabs** (`Home` · `Sticks` · `Triggers` · `Bumpers` · `Gyro` · `Lightbar` · `Settings`) with clean active bottom hairline/surface highlight (no neon glow pills).
  - Right: Quiet hardware status dot + controller short name (`DualSense · 1000 Hz` clicking to `Settings -> Hardware & USB`), active profile quick chip (clicking opens `Home` or `Settings`), compact `EN / ID / JA` language toggle, and Theme quick cycle button.

### 3.2 `Home` — Per-Game Profiles & Sculpted `Live Input` Stage (Option A)
- **Top Symmetrical Hero (`~52%` height, 3 columns `28% / 44% / 28%`):**
  - **Left Column (`Left Stick Snapshot`):** Live mini polar scope + concise key metrics (`Inner/Outer DZ`, `Curve`, `RC Filter`, `Output XY`) + `Tune Left Stick` action link.
  - **Center Column (`Active Profile & Sculpted Live Input DualSense`):**
    - Displays active profile name, bound game badge (editable chip cleanly persisted per profile in frontend `localStorage` via `src/utils/profileMetadata.ts` so `profiles.json` Rust schema stays 100% unmodified), and output route (`Virtual DS4` / `Pass-Thru`).
    - Renders the **upgraded sculpted organic DualSense hardware visualizer (`DualSenseHeroStage.vue`, also embedded cleanly in `Lightbar`)**: multi-stop matte ceramic/graphite SVG shell, contoured ergonomic grips, recessed analog wells with shaded 3D concave thumbstick caps that deflect dynamically with ambient rim shadow, chamfered `△ ○ ✕ □` and D-Pad domes with subtle press-depth shading, glassy center touchpad bevel with clean lightbar LED slit synced live, and progressive `L1/L2/R1/R2` actuators.
  - **Right Column (`Right Stick & Trigger Snapshot`):** Live mini polar scope + key metrics (`Inner/Outer DZ`, `Curve`, `Bit Zones`, `Hair Trigger`, `Gyro`) + `Tune Right Stick` action link.
- **Bottom Grid (`Game & Profile Slots` — 4 columns desktop, 2 columns at `<1120px`):**
  - Renders cards (`P1`, `P2`, ...) for all saved profiles in `store.profiles`.
  - Each card includes: slot pill (`P1`), **Game Category / Custom Game Tag** (e.g., `Apex Legends`, `Call of Duty`, `Delta Force`, `Valorant`, `Fortnite`, `General / Casual` — user-editable inline via small tag dropdown, defaulting gracefully via keyword heuristics on profile name like `LOTR` / `SMG` / `Casual` / `Beam`), profile title, quiet summary metrics differentiating its settings (`DZ`, `Curve`, `RC/Snap`, `Bit Zones`, `Trigger`, `Output Route`), one-click profile activation (`switch_profile` IPC), and a subtle `Configure` link jumping to `Sticks`.
  - Selected active card shows calm elevated charcoal fill with thin neutral highlight border and quiet status dot (`Active`), zero neon glow.

### 3.3 `Active Profile` Management Moved Exclusively to `Settings`
- All profile CRUD controls (`Active Profile` selector, game-tag binding editor, `Clone Active`, `+ Casual Friendly`, `+ FPS Aim Assist+`, `Rename`, `Delete`, `Virtual DS4 / Pass-Thru` switch, `Profile Store File` copy path) reside exclusively in **`Settings -> General & Profiles`** alongside **`Interface Language (EN / ID / JA)`** and **`System & Driver Telemetry`** in a gap-free balanced 2-column grid (plus full-width telemetry row).

---

## 4. Visual System Overhaul (`21st` + `Unslop`)

### 4.1 Color Ramp & Elimination of Neon Slop
- **Surface Hierarchy (`Obsidian Studio` default dark; proportional adjustments across all 5 themes):**
  - Window Canvas `#09090B` -> Recessed Well `#0D0E11` -> Primary Card `#121317` -> Raised Control `#191B21` -> Elevated Active Surface `#23262F`.
  - Hairline borders strictly neutral `rgba(255, 255, 255, 0.08)` resting / `0.15` interactive / `0.32` active selection.
  - **Zero Neon Chrome:** Remove cyan `#7dd3fc`, neon green `#4cc38a`, neon yellow, and crimson borders from navigation badges, info chips (`ViGEm OK`, `HidHide OK`, `Virtual 16-Bit`, `Hz` metrics), telemetry headers, and pills. Replace status badges with neutral slate capsules containing neutral secondary text (`#A1A6B3`) paired with one subtle `6px` semantic dot (`#3AA876` ready / `#E5484D` action or alert).
  - **Single Controlled Accent:** Matte Warm Crimson (`#E5484D` dark / `#D94826` light) reserved strictly for active primary chart vector, active toggle tracks, active slider indicator accent, and live actuation dot. No glaring `#FFFFFF` flat blocks across button rows (`curve-card.active` and `.seg-btn.active` use raised tactile slate `#242731` + crisp `rgba(255,255,255,0.28)` hairline + subtle inset highlight + optional tiny active dot; clean ivory primary CTA `#E8EAEF` / `#0B0C0E` used strictly once per calibration/confirm action).

### 4.2 Typography Overhaul (`Geist Sans` + `Noto Sans JP` + `tabular-nums`)
- All primary headings, control labels, card titles, buttons, status readouts, and telemetry metrics use **`Geist Variable`** (`Noto Sans JP Variable` under `data-lang="ja"`), regular `400` and medium `500` (`600` max on Japanese headings or rare primary titles).
- Remove unnecessary `.mono` overuse on labels, tags, preset headers, and buttons; use native **`font-variant-numeric: tabular-nums`** cleanly in `Geist Sans`, reserving monospace exclusively in small muted size (`11px`) for raw ADC byte tuples (`127, 128`) or storage file paths.
- Follow all `unslop` copy hygiene rules (sentence case everywhere, zero uppercase tracked labels, zero `!` / `!!`, zero emojis, zero trailing periods on titles/labels/buttons).

### 4.3 Redesigned Controls & Balanced Tuning Layouts
- **Sliders (`input[type="range"]` & `DualRangeSlider.vue`):**
  - Replace thick bright-red bars and rectangular white thumbs with `4px` calm slate tracks (`rgba(255,255,255,0.12)`), clean progress tint via CSS linear-gradient (`--slider-pct` muted steel/soft coral), and **`14px` circular thumb** (`#F4F4F6` with `2px` dark card rim ring `#121317`, soft hover scale `1.08`).
- **Steppers & Segmented Controls & Switches (`21st` tactile style):**
  - `ValStepper.vue`: Sleek `26px`-tall dark recessed capsule (`#0E0F12` bg, subtle border) with clean rounded `−` / `+` buttons (`aria-label` localized) and `tabular-nums` value.
  - `SwitchPill`: Matte `34×18px` pill switch (`#E5484D` when ON, `#1E2028` when OFF, circular thumb).
- **Balanced 2-Column Tuning Split (Eliminating Dead Right Voids & Left Overflow):**
  - **`Sticks` (`Left Stick | Right Stick` switch in clean underline sub-bar alongside `Curve | RC & Snapback | Angle | Bit Zones | Calibrate`):**
    - On `Curve`: Left (`44%`) pairs **Curve Graph + Polar Vector Scope** above **Live Telemetry Summary** + **2-column `Curve Presets` Grid**; Right (`56%`) arranges **`Deadzone Range | Anti-Deadzone Boost`** side-by-side (`2-col`), **`Response Curve` + `Smoothness/Curvature`** compact card, **`Axis Ratio & Stabilization`** (`2×2` internal slider grid!), and **`Geometry & Centering | Point Adjustment`** side-by-side (`2-col`). Both columns match height evenly without awkward bottom dead voids!
    - On `RC & Snapback`, `Angle`, `Bit Zones`, `Calibrate`, `Triggers`, `Bumpers`, `Gyro`, `Lightbar`: Each view aligns interactive visual stages + preset grids on one side (`44%`) with cleanly structured multi-column control cards on the other (`56%`), and **`Settings`** splits into `General & Profiles` | `Appearance` | `Hardware & USB` (`Stick Modules & 8K | Triggers HW | Digital Switches | USB Polling`).
  - Note on `Appearance`: Keep Theme Concepts (`Obsidian Studio`, `Braun Atelier`, `Arctic`, `Instrument Mono`, `Paper Swiss`), Surface, Corner Scale, Motion Speed, Typography Voice, and Accent controls cleanly active on the Top-Bar Workstation without breaking theme persistence! (Legacy `layout: console/floating/compact/topbar` selector collapses cleanly into Topbar Workspace Density (`Standard` / `Compact`) while preserving stored `DesignPreferences` backward compatibility.)

---

## 5. Complete Tri-Lingual Localization (`EN / ID / JA`) & Zero Backend Drift

- Audit **100%** of `.vue` files under `src/` (`App.vue`, `HomeOverviewPanel.vue`, `DualSenseHeroStage.vue`, `StickCurveEditor.vue`, `StickVisualizer.vue`, `TriggerVisualizer.vue`, `GyroPanel.vue`, `StickFilterPanel.vue`, `StickAnglePanel.vue`, `StickBitZonesPanel.vue`, `StickCalibrationPanel.vue`, `BumperPanel.vue`, `LightbarPanel.vue`, `AnalogModulePanel.vue`, `UsbPollingPanel.vue`, `SettingsHubPanel.vue`, `ThemeStudioPanel.vue`, `TurboControlBlock.vue`, `DualRangeSlider.vue`, `ValStepper.vue`).
- Extend `tests/i18n.test.ts` to scan all `.vue` templates automatically for untranslated leftover prose, enforce 100% key and `{placeholder}` parity across `en.ts`, `id.ts`, and `ja.ts`, and verify zero `!`/emoji leaks.
- **Hard Preservation Rule:** Zero edits to `src-tauri/src/*.rs` runtime DSP math, USB polling engine, ViGEm/HidHide pipeline, `tauri.conf.json` CSP, or backend IPC names. Keep pre-existing uncommitted `src-tauri/src/profiles.rs` intact until the user confirms final commit + `DS Connect.exe` rebuild.

---

## 6. Verification Plan & Success Criteria

1. `node --test tests/*.test.ts` passes all unit suites (tokens, i18n full scan + parity, diagram geometry, top-bar routing, per-game profile metadata helpers, standalone preview bridge).
2. `npm.cmd run build` (`vue-tsc --noEmit && vite build`) exits `0` with all `@fontsource-variable/*` WOFF2 files bundled cleanly offline.
3. `cargo test --manifest-path "d:\Web Project\Gamesir to DS5\ds5-connect\src-tauri\Cargo.toml" --lib` remains `115 passed, 0 failed, 2 ignored`.
4. Live headless browser inspection (`1280×760` and `1020×700`) confirms `0` console/CSP errors, verified zero empty dead voids or cramped vertical overlaps, calm neutral chrome without neon slop, organic `Live Input` rendering on `Home` & `Lightbar`, clear per-game profile differentiation on `Home`, complete switching across `EN`, `ID`, and `JA`, and rebuild of `DS Connect.exe` once requested/confirmed by the user.

---

## 7. Locked Architectural Rulings (Builder-Check Resolutions)

1. **Accent Restraint vs Chart Series & Theme Identities (Our Call):** Neutral slate/graphite chrome (`#09090B..#23262F`) applies universally to navigation, pills, status badges, sliders, and telemetry captions (status dots `6px`, zero neon green/cyan/purple text or glowing borders). All 5 theme concepts preserve their distinct calm single accent (`#E5484D` Obsidian, `#D94826` Braun, `#3B9CD4` Arctic, `#D99326` Instrument Mono, `#2563EB` Paper Swiss). Inside technical scopes/oscilloscopes only, secondary muted data-series hues remain distinct so multi-channel signals (`Yaw` vs `Pitch`, `X` vs `Y`, `+Smooth` vs `-Lead`, threshold zones) stay immediately legible.
2. **`Home` (`DualSenseHeroStage.vue` 2D SVG) vs `Lightbar` / `Appearance` (`HairlineConsole.vue` 3D):** `Home` introduces the brand-new sculpted, non-rigid organic **2D SVG `DualSenseHeroStage.vue`** (zero startup WebGL cost, soft ceramic/matte depth, contoured grips, concave animated thumbsticks, progressive L2/R2 travel, live lightbar slit) and retires the boxy `MiniDualSenseMonitor.vue` sidebar widget. Both `Lightbar` and `Settings -> Appearance` preserve the existing interactive **3D WebGL `HairlineConsole.vue`** (and existing LED animation loops) untouched per user instruction to keep current animations intact.
3. **Startup Route & Top-Bar Profile Chip:** App launches cleanly onto **`Home`** (matching Stick Labs' per-game overview + live dual stick scopes immediately at boot). Clicking the compact **Active Profile** pill in the right side of the Top Bar navigates straight to **`Settings -> General & Profiles`** where full CRUD (`Clone`, `Quick Setup`, `Rename`, `Delete`, `Virtual DS4 / Pass-Thru`, `Game Tag`) lives; one-click game cards on `Home` handle fast profile switching via `switch_profile`.
4. **Typography Scope & `Instrument Mono`:** Default interface typography everywhere uses **`Geist Variable`** (`Noto Sans JP Variable` in `JA`) with `tabular-nums` on figures and zero `.mono` class bloat on headings, badges, telemetry titles, or buttons (small muted mono used strictly for raw ADC byte tuples and file paths). `Instrument Mono` and the `Typography Voice` (`Auto | Geist | JetBrains Mono`) opt-in switcher remain supported when explicitly chosen by the user.
5. **Top-Bar Shell Framing & Theme Switching:** All themes render on the **Top-Bar Workstation** shell (retiring left sidebar chrome across all presets). Existing `layout` tokens adapt cleanly to Top-Bar Density/Framing (`console`/`topbar` -> Full-Bleed Standard, `floating` -> Elevated Framed Sheet with outer backdrop & subtle shadow for `Braun Atelier` and `Paper Swiss`, `compact` -> Tighter Spacing), keeping backward compatibility with saved `DesignPreferences`.


## 8. 21st.dev & Unslop Element Addendum (Audit vs `media_1798867394503_844fe521.jpg`)

Based on visual inspection of `media_1798867394503_844fe521.jpg` (`Stick Modules & 8K`), earlier v1 screenshots, `unslop` token/sign rules, and curated `21st.dev` components (`Interfaces Slider 11890`, `Fluid Slider 10339`, `Theme Tabs 4106`, `indevuiTabs 2647`, `Interfaces Switch 11886`, `Card 7461`, `Vercel Navbar 9122`, `Better Stack Telemetry`), the v2 overhaul additionally enforces:

1. **Eliminate Blinding `#EDEDED` Active Tiles & Neon Chrome Pills:**
   - Segmented options (`.seg-btn.active`), curve cards (`.curve-card.active`), module preset cards (`.mod-preset-card.active`), and toggleable preset chips use **21st raised tactile matte surfaces** (`background: var(--panel-2)`, `border: 1px solid var(--line-hi)`, `box-shadow: inset 0 1px 0 var(--bevel-hi)`, `color: var(--text)`) with a subtle `2px` accent bar or `6px` status dot — replacing giant white brick rectangles while keeping high-contrast `.btn-primary` strictly for primary action CTAs (maximum 1–2 per panel, e.g. `Start Auto-Detect`, `Calibrate Still`).
   - All neon green/cyan/amber bordered pills (`ViGEm OK`, `HidHide OK`, `8K · 16-Bit ON`, `16-Bit Sub-LSB Interp Active`, `Ready`, `84% Confidence`) become calm neutral badges (`background: var(--well)`, `border: 1px solid var(--line)`, `color: var(--text-2)`) paired with a single `6px` semantic dot.
2. **21st Precision Sliders & Toggle Switches:**
   - Replace red slider progress bars and rectangular red-bordered white thumbs with `4px` neutral tracks (`var(--slider-track)`), calm steel/silver active progress fill (`var(--slider-fill)`, highlighting with `var(--coral)` only on active drag/focus), and crisp `14px` spherical circular thumbs (`border-radius: 50%`) with subtle dark hairline rings.
   - `.switch-pill` adopts the `36px × 20px` capsule switch pattern without glow.
3. **`AnalogModulePanel` (`Stick Modules & 8K`) Symmetry & Wide Graph Fix:**
   - Expand `Sensor Transfer & Diagonal Balance` SVG width across the full container (`viewBox="0 0 640 210"`, `width: 100%`, responsive plot bounds) so the graph spans edge-to-edge without large empty left/right margins inside its card.
   - Standardize `.mod-preset-grid` cards to uniform 2-line height (`min-height: 54px`; guarantee non-empty fallback subtitles for every preset key including `K-Silver JS13Pro+` / `Aknes HallPi V7` / `Balanced Stock` / `Crisp Stock`), and span the `Custom` selector cleanly across full 2-column width (`.mod-preset-card.wide`) so no orphan half-row cell appears.
   - Replace `--mono` overuse across labels/titles with `Geist Variable` + `tabular-nums`, keeping monospace strictly for raw ADC coordinates, hex masks (`0x0008`), and unit telemetry tables.
