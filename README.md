# DS Connect

Windows desktop controller DSP & DualSense tuning application built with **Tauri 2**, **Rust**, **Vue 3**, **TypeScript**, and **Three.js**.

## Key Capabilities

- **Low-Latency DualSense HID Pipeline:** Reads wired USB and Bluetooth DualSense reports and routes to Virtual DS4 (`ViGEmBus`) or native pass-through with optional `HidHide` cloaking.
- **Stick DSP & Telemetry:** Configurable radial/axial deadzones, anti-deadzone floors, Linear/Concave/Convex/Custom PCHIP response curves, circular vs. raw-square shaping, X/Y scaling, point adjustment offset, rotational AA boost, 8–12 bit quantization, and live calibration scope.
- **Velocity-Based RC & Snapback Filtering:** Simple and Advanced velocity-mapped RC/lead filters, spring-rebound snapback suppression, compass angle correction, and full 72-sector 360-degree rim circularity calibration.
- **Triggers, Bumpers, Gyro & Lightbar:** Hair Trigger & Rapid Trigger with physical stop presets, digital bumper stabilizer + rapid-fire turbo/continuous modes, calibrated gyro DSP (`StickFusion`, `MouseDirect`, `HybridAdsStick`), static/dynamic DualSense LED control, USB polling rate tool, and multi-profile persistence (`%APPDATA%\ds-connect\profiles.json`).
- **Process Hardening:** `/DEPENDENTLOADFLAG:0x800` + System32 DLL search hardening, CFG, ASLR, `ExtensionPointDisable` on main process, protected DACLs on both the main process and descendant `msedgewebview2.exe` processes, local-origin navigation guard, and atomic profile saves.

## Windows Prerequisites

- Windows 10 / 11 (x64)
- Node.js 20+ & npm
- Rust toolchain (`stable`, MSVC target)
- External drivers (installed separately by the user):
  - **ViGEmBus** (required for Virtual DS4 output)
  - **HidHide** (optional, recommended to cloak the physical DualSense from games)

## Development & Build

```powershell
# Install frontend dependencies
npm ci

# Typecheck & build frontend bundle
npm run build

# Run Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build standalone desktop executable & NSIS installer
npm run tauri build
```

## Security & Third-Party Notices

- Security reporting policy: [SECURITY.md](SECURITY.md)
- 3D asset & external dependency attributions: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
