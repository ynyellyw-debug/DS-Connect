# Third-Party Notices & Attributions

DS Connect bundles or interacts with the following third-party assets and dependencies:

## 3D Controller Model (`public/models/dualsense.glb`)
- **Attribution:** DualSense (CFI-ZCT1W) 3D model adapted from **Taohid Animation**'s work (used in `src/hairline/ds5ThreeStage.ts` with interactive sub-assemblies).
- **License:** Creative Commons Attribution 4.0 International (**CC BY 4.0**) — https://creativecommons.org/licenses/by/4.0/

## Software Dependencies & External Runtime Drivers
- **Rust & npm packages:** Governed by their respective open-source licenses declared in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, and `src-tauri/Cargo.lock`.
- **ViGEmBus / HidHide (External Drivers):** Virtual DS4 emulation and HID device cloaking rely on user-installed Nefarius Software Solutions drivers (`ViGEmBus` and `HidHide`), which are separate upstream projects and are **not** bundled inside this repository.
