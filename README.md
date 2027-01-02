<div align="center">

<img src="public/logo.png" alt="DS Connect Logo" width="92" />

# DS Connect

**Low-latency DualSense controller DSP, Virtual DS4 routing, gyro fusion, and calibration suite for Windows.**

[![CI & Security Audit](https://github.com/ynyellyw-debug/DS-Connect/actions/workflows/ci.yml/badge.svg)](https://github.com/ynyellyw-debug/DS-Connect/actions/workflows/ci.yml)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D4)](#quick-start)
[![Stack](https://img.shields.io/badge/Stack-Tauri%202%20%C2%B7%20Rust%20%C2%B7%20Vue%203-orange)](#build-from-source)
[![Latest Release](https://img.shields.io/github/v/release/ynyellyw-debug/DS-Connect?display_name=tag&label=Download)](https://github.com/ynyellyw-debug/DS-Connect/releases)

[**Download App (Releases)**](https://github.com/ynyellyw-debug/DS-Connect/releases) · [Quick Start](#quick-start) · [Features](#features) · [Signal Pipeline](#signal-pipeline) · [Build from Source](#build-from-source) · [Security](#security) · [Credits](#credits--acknowledgments)

</div>

---

## Overview

**DS Connect** is a Windows desktop tuning utility built with **Tauri 2**, **Rust**, **Vue 3**, **TypeScript**, and **Three.js**. It reads Sony DualSense (`USB` and `Bluetooth`) HID reports directly, runs deterministic stick/trigger/bumper/gyro signal conditioning in Rust, and outputs to a Virtual DS4 controller via **ViGEmBus** (or native pass-through) with optional **HidHide** device cloaking.

---

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Analog Sticks &amp; Signal Filtering</h3>
      <ul>
        <li><strong>Deadzone &amp; Anti-Deadzone:</strong> Radial and Axial modes with independent inner/outer thresholds and floor/ceiling output mapping.</li>
        <li><strong>Response Curves:</strong> Linear, Concave, Convex, and monotone PCHIP Custom curves with 8 built-in curve presets.</li>
        <li><strong>Trajectory &amp; Gain:</strong> Circular vs. Raw Square shaping, independent X/Y multipliers, 8–12 bit quantization, sub-LSB dithering, Point Adjustment center offset, and rotational AA boost.</li>
        <li><strong>RC &amp; Snapback Filters:</strong> Simple and 4-point velocity-mapped RC/lead curves, spring-rebound snapback guard, built-in presets (<code>RCF-1</code>–<code>RCF-15</code> + reference profiles), and custom preset CRUD.</li>
        <li><strong>Calibration &amp; Angle Map:</strong> 256-sample Zero Center, 4-way edge scaling, 72-sector (5°) 360° rim circularity normalization, compass offset, and anchor angle mapping.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Triggers, Bumpers, Gyro &amp; Hardware</h3>
      <ul>
        <li><strong>Hair &amp; Rapid Trigger (L2/R2):</strong> Analog, Fixed actuation, and Adaptive Rapid Trigger modes with release hysteresis, anti-drop hold, and DualSense motor tactile stops (<code>Off</code>, <code>ClickySnap</code>, <code>LightWall</code>, <code>FirmWall</code>).</li>
        <li><strong>Bumpers (L1/R1) &amp; Turbo:</strong> Debounced press deadzone, minimum active pulse, dropout release hold, chatter guard, 1–30 Hz rapid-fire turbo, and 1-tap Continuous toggle.</li>
        <li><strong>Gyro DSP:</strong> Calibrated IMU sensor fusion (<code>StickFusion</code>, <code>MouseDirect</code> via Win32 <code>SendInput</code>, <code>HybridAdsStick</code>) with auto-bias drift tracking and built-in presets.</li>
        <li><strong>Hardware Controls:</strong> Wired USB &amp; Bluetooth HID parsing, factory IMU calibration (<code>0x05</code>), firmware reader (<code>0x20</code>), static/dynamic lightbar + 5-LED player indicators, and UAC-elevated USB polling rate configuration.</li>
        <li><strong>Studio UI &amp; Profiles:</strong> Interactive 3D DualSense view, live XY scope &amp; waveform monitor, 5 themes, and atomic multi-profile persistence in <code>%APPDATA%\ds-connect\profiles.json</code>.</li>
      </ul>
    </td>
  </tr>
</table>

<details>
<summary><strong>Included Presets &amp; Studio Themes Reference</strong></summary>

| Category | Included Presets / Options |
| :--- | :--- |
| **Stick Curves** | `Linear`, `Precision`, `Fast Snap`, `Custom S-Curve`, `7ryuta 10-Pt`, `Revzenant 5-Pt`, `Sacred's Track`, `Dynamic (CoD)` |
| **RC & Snapback** | `Sharp Tracking & Sticky AA`, `TheLOTR31 SMG 1x/Hip`, `Tested All-Range 1x`, `RCF-1` through `RCF-15` (+ custom user presets) |
| **Gyro Presets** | `Apex AA Stick-Fusion (ADS)`, `Zero-Lag Raw Mouse 1:1`, `Hybrid (Mouse Hip + AA ADS)`, `SMG Beam Micro-Tracker` |
| **Quick Profiles** | `Casual Friendly (DS5)`, `FPS Aim Assist+`, plus customizable profile slots |
| **UI Themes** | `Obsidian Studio`, `Braun Atelier`, `Arctic Topbar`, `Instrument Mono`, `Swiss Paper` |

</details>

---

## Signal Pipeline

```mermaid
flowchart LR
    DS["DualSense (USB / BT HID)"] --> Parse["HID & IMU Parser (dualsense.rs)"]
    Parse --> SB["Snapback & Velocity RC Filter"]
    SB --> CAL["Center / 4-Way Scale / 72-Sector Rim"]
    CAL --> ANG["Angle Offset & Snap / Map"]
    ANG --> MAP["Deadzone + Curve + Point Adj + AA"]
    MAP --> OUT["Sub-LSB & N-bit Encoder"]
    Parse --> TRG["Triggers / Bumpers / Gyro DSP"]
    OUT --> VGM["Virtual DS4 (ViGEmBus) / Pass-Through"]
    TRG --> VGM
    TRG --> MOUSE["Gyro Mouse Delta (SendInput)"]
    TRG --> FB["Lightbar RGB & Trigger Motor Stops"]
```

---

## Quick Start

> [!NOTE]
> Ready-to-run executables are published under [**GitHub Releases**](https://github.com/ynyellyw-debug/DS-Connect/releases) (not committed to the source tree).

### Step 1: Install Required & Optional Drivers

| Driver | Status | Direct Download | Purpose |
| :--- | :--- | :--- | :--- |
| **ViGEmBus** | **Required** | [**Download ViGEmBus (Latest Release)**](https://github.com/nefarius/ViGEmBus/releases/latest) | Virtual DualShock 4 driver needed for **Virtual DS4** output mode (`ViGEmBus_..._x64_x86_arm64.exe`). |
| **HidHide** | **Recommended** | [**Download HidHide (Latest Release)**](https://github.com/nefarius/HidHide/releases/latest) | Hides the physical DualSense from games to prevent double input (`HidHide_..._x64.exe`). Reboot Windows if prompted by the installer. |

### Step 2: Download & Run DS Connect

1. Open [**DS Connect Releases**](https://github.com/ynyellyw-debug/DS-Connect/releases) and download one of the assets under **Assets**:
   - **`DS Connect_0.1.0_x64-setup.exe`** — Windows installer *(recommended)*
   - **`DS Connect.exe`** — Standalone portable executable *(no install needed)*
2. *(Recommended)* Verify the **SHA-256 checksum** listed in the release notes before running:
   ```powershell
   Get-FileHash -Algorithm SHA256 ".\DS Connect.exe"
   ```
3. **Connect & Play:** Plug in your DualSense via USB (or pair via Bluetooth), launch **DS Connect**, and choose **Virtual DS4** (with HidHide enabled to cloak the raw DualSense) or **Pass-Thru**.

*(Unsigned binaries may show an initial Windows SmartScreen prompt on first launch; click **More info** -> **Run anyway** after checking the SHA-256 hash matches the release notes.)*

---

## Build from Source

### Requirements
- **Node.js 20+** and **npm**
- **Rust toolchain (`stable`, `x86_64-pc-windows-msvc`)**
- Windows SDK / MSVC build tools and Microsoft Edge WebView2 Runtime

### Commands

```powershell
# 1. Clone the repository
git clone https://github.com/ynyellyw-debug/DS-Connect.git
cd DS-Connect

# 2. Install frontend dependencies
npm ci

# 3. Typecheck and build frontend assets
npm run build

# 4. Run Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# 5. Build standalone release executable & NSIS installer
npm run tauri build
```

---

## Security

DS Connect includes process, IPC, and OS-level hardening without affecting controller polling latency:

- **Binary & Process Mitigations:** Linked with `/DEPENDENTLOADFLAG:0x800`, Control Flow Guard (`GUARD_CF`), High-Entropy ASLR, DEP (`NX_COMPAT`), `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`, `ExtensionPointDisable`, and System32-preferred image load policies.
- **Child WebView2 Isolation:** Protected DACLs are applied to both the main Rust process and descendant `msedgewebview2.exe` processes to block same-user `OpenProcess` memory/thread injection while preserving memory working-set trimming.
- **Navigation & Frontend CSP:** Enforces `default-src 'self'` CSP, limits Tauri permissions to `core:default`, and blocks external/non-app navigations via `on_navigation`.
- **Safe Privileged & IPC Paths:** Resolves `HidHideCLI.exe` exclusively from `HKLM` registry roots, strictly validates USB instance IDs and UAC report paths against traversal/ADS/system directories using `OPEN_EXISTING | FILE_FLAG_OPEN_REPARSE_POINT` with 128-bit `BCryptGenRandom` nonces, sanitizes `NaN`/`Infinity` floats at the IPC boundary, and saves profiles atomically via `MoveFileExW`.

See [SECURITY.md](SECURITY.md) for vulnerability reporting and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party attributions (`CC-BY-4.0` DualSense 3D asset by Taohid Animation and external driver notices).

---

## Credits & Acknowledgments

DS Connect is independently implemented in Rust and Vue, taking UI layout inspiration and controller tuning concepts from the following ecosystems:

- **GameSir (`GameSir Connect`)** — Inspired the desktop tuning layout, **Point Adjustment (AR & AA)** center bias controls, response curve workflow, and stick calibration scope structure.
- **Void Gaming (`Void Link` / FireBird)** — Inspired the 4-point velocity-mapped **RC Filter** (`idle → P1 → P2 → max_speed`), spring rebound **Snapback Guard**, directional **Angle Map**, and rim/edge calibration model.
- **Stick Labs (`Vortex` / `@RealKiyoshi`)** — Inspired the Home **P1–P4 game slot deck** with live dot-matrix stick scopes, Radial & 8-Direction **Bit Zones**, and shareable **Profile Share Codes**.

Additional third-party attributions, external driver links (`ViGEmBus` & `HidHide` by Nefarius Software Solutions), and `CC-BY-4.0` 3D controller asset credits (**Taohid Animation**) are documented in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
