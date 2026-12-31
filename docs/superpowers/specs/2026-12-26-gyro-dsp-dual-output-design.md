# Dual-System Low-Latency Gyro DSP Architecture Design

**Date:** 2026-12-26  
**Project:** DS5 Connect (`ds5-connect`)  
**Goal:** Add an ultra-low-latency, hardware-synchronized DualSense 6-axis Gyro + Accelerometer DSP subsystem that tightly links the physical controller board IMU & analog sticks with both **Virtual DS4 Right Stick Fusion** (preserving controller Aim Assist) and **Raw Windows Sub-Pixel Mouse (`SendInput`)**.

---

## 1. Intent & Motivation

Players tuning sticks in DS5 Connect run high-frequency HID polling (`1000 Hz – 8000 Hz` via `hidusbf`) and rely on sub-millisecond timing (`3 MHz` crystal timestamps) for responsive anti-recoil and tracking. Adding a decoupled or smoothed external gyro wrapper introduces input lag, sample-jitter, double-deadzone spikes, and drift.

This design embeds gyro sensing and filtering **directly into the existing `TIME_CRITICAL` (`HIGH_PRIORITY_CLASS` + `timeBeginPeriod(1)`) HID loop**, driven by the DualSense MCU's `0.333µs` crystal clock, and exposes **two hardware-optimized output paths** selectable per profile:

1. **System 1 — Stick Fusion (`Virtual DS4` Right Stick)**: Fuses zero-drift gyro angular velocity directly with the post-DSP physical Right Stick vector inside the same frame before `DS4Report` submission. Keeps controller-only input active so game Aim Assist remains 100% intact.
2. **System 2 — Direct PC Mouse (`SendInput` Sub-Pixel)**: Integrates physical degrees rotated per crystal-timed frame into raw relative OS mouse deltas with persistent fractional sub-pixel accumulators—bypassing in-game stick curves and deadzones completely.
3. **Hybrid Mode (`HybridAdsStick`)**: Automatically engages **Stick Fusion while ADS** (maximum Aim Assist lock when tracking beams) and **Direct PC Mouse** outside ADS (instantaneous hip turns), flushing residual accumulators cleanly across transitions.

---

## 2. Constraints, Non-Goals & Anti-Goals

- **Latency floor:** Gyro processing executes inline per unique MCU packet (`!is_duplicate_mcu_sample`) in `ds5-dsp-loop` with zero cross-thread buffering delays.
- **Clock accuracy:** All smoothing, integration ($\Delta\theta = \omega \cdot \Delta t$), and bias drift updates use `firmware_dt_secs` (`3_000_000 ticks/sec`), falling back cleanly to host elapsed batch time only if sensor timestamps are unavailable.
- **Backward compatibility:** Existing user profiles in `profiles.json` must deserialize safely (`#[serde(default)] pub gyro: GyroConfig`); existing stick, trigger, bumper, and calibration behavior must remain untouched when `gyro.enabled == false` or `output_mode == "off"`.
- **Anti-goal (No Simulator Leakage):** Disconnected UI preview mode (`set_simulated_gyro`) may drive visualizers and `TelemetryFrame` output, but MUST NEVER emit Win32 `SendInput` events to the OS cursor.
- **Safety:** Do not rely on `DS4ReportEx` in `vigem-client` `0.1.4` (unimplemented in crate) or unsupported native PC PS4 gyro hooks.

---

## 3. Architecture & Data Flow

### 3.1 Board HID & Factory Calibration (`dualsense.rs`)

- **Input Report Parsing (`0x01` USB `off = 1`, `0x31` BT `off = 2`)**:
  - When `buf.len() >= off + 27`, parse little-endian `i16`:
    - `raw_gyro: [i16; 3]` (`[pitch_x, yaw_y, roll_z]` from `off + 15..21`)
    - `raw_accel: [i16; 3]` (`[x, y, z]` from `off + 21..27`)
    - `has_imu: true`
  - Shorter reports (< `off + 27` bytes) preserve `has_imu: false` and zeroed arrays for full backwards test compatibility.
- **Factory Calibration (`Feature Report 0x05`, 41 bytes)**:
  - Query `dev.get_feature_report(&mut cal_buf)` (`cal_buf[0] = 0x05`) once upon opening a DualSense HID device.
  - Parse signed `i16` bias/plus/minus/speed fields into `ImuFactoryCalibration` via `parse_imu_calibration_report(buf: &[u8])`.
  - Compute per-axis gyro scale: $\text{scale}_a = \frac{\text{speed}_{2x}}{|\text{plus}_a - \text{bias}_a| + |\text{minus}_a - \text{bias}_a|}$ (`deg/s per LSB`), falling back cleanly to nominal `2000.0 / 32768.0` (`~0.061035 deg/s/LSB`) and `8192.0 LSB/g` if report `0x05` is unavailable or invalid.

### 3.2 Gyro DSP Pipeline (`gyro.rs`)

1. **Calibration & Bias Stripping:**
   - Converts `raw_gyro` & `raw_accel` to `deg/s` and `g` via `ImuFactoryCalibration`.
   - Subtracts user still-calibrated `bias_dps: [f64; 3]` plus subtle adaptive thermal drift tracker (`auto_bias_drift`), which only updates (`τ = 3.0s` EMA) when total angular magnitude $< 0.75^\circ/\text{s}$ and accel magnitude $\in [0.92g, 1.08g]$ for $> 450\text{ ms}$.
2. **Coordinate Space Mapping (`GyroSpace`):**
   - **Player Space (`player_space`):** Maintains a gravity up-vector $\hat{g}$ (low-pass smoothed `accel` at $\tau = 60\text{ ms}$ gated to $[0.75g, 1.25g]$). Computes world horizontal turn rate via dot projection $\omega_{\text{turn}} = -(\vec{\omega} \cdot \hat{g})$ and lateral pitch $\omega_{\text{pitch}} = \omega_x$, keeping horizontal aim level regardless of controller hold incline.
   - **Local Yaw (`local_yaw`):** Uses `-gyro_y` for X and `gyro_x` for Y.
   - **Local Roll (`local_roll`):** Uses `-gyro_z` (steering twist) for X and `gyro_x` for Y.
3. **Activation Gate (`GyroActivationMode`):**
   - Evaluates against post-stabilizer trigger/bumper states (`ads_active`, `fire_active`) plus `Touchpad` click bit (`ds4_special & 0x02`): `Always`, `WhileAds`, `WhileFiring`, `AdsOrFiring`, `AdsAndFiring`, `TouchpadHold`.
   - Smoothly resets EMA/sub-pixel accumulators on deactivation edges so stale deltas never leak on next activation.
4. **Zero-Lag Anti-Tremor & Acceleration:**
   - **Tightening (`tightening_dps`, `0.0–5.0 deg/s`):** Smooth ramp $r' = r \cdot \min(1, \|r\| / T)$ beneath threshold $T$ removes heartbeat tremor without hard deadzone sticking.
   - **Acceleration (`accel_curve`, `0.0–2.0`):** Progressive high-speed flick gain above `45 deg/s` while keeping `< 45 deg/s` micro-tracking strictly `1.0×`.
   - **Smoothing (`smoothing_ms`, `0.0–12.0 ms`):** Exact frame-rate-independent $\alpha = 1 - e^{-\Delta t / \tau}$; `0.0 ms` bypasses filtering completely for zero added phase delay.

### 3.3 Output Fusion & Injection (`router.rs` + Win32 `SendInput`)

- **System 1 (`StickFusion`):**
  - Maps filtered `rate_dps` to signed unit stick delta `[-1, 1]` via `stick_max_dps` and power curve `stick_curve_power`.
  - Fuses onto `(right_out.out_norm_x, right_out.out_norm_y)` cleanly (`Additive` or `MaxPriority`).
  - Applies radial `stick_anti_deadzone` boost **at most once on the fused vector** whenever combined magnitude is nonzero and under the anti-deadzone floor, clamping radius circularly to `1.0` before DS4 `u8` quantization—eliminating Stick+Gyro double-jump seams while keeping `PointAdjustment` recoil offset active.
- **System 2 (`MouseDirect`):**
  - Computes $\Delta x = \text{rate}_x \cdot \Delta t \cdot \text{counts\_per\_deg} \cdot \text{ads\_scale}$, $\Delta y = -\text{rate}_y \cdot \Delta t \cdot \text{counts\_per\_deg} \cdot \text{ads\_scale}$.
  - Accumulates sub-pixel remainders persistently so slow micro-tracking (`0.02 count/ms` @ `4000 Hz`) integrates losslessly into `i32` steps emitted via single batched Win32 `SendInput(MOUSEEVENTF_MOVE)` calls (only when hardware IMU is live and `(dx, dy) != (0, 0)`).

### 3.4 Frontend UI (`GyroPanel.vue` + `App.vue`)

- Add `05 · Gyro` (`NavIcon name="gyro"`) in sidebar `Inputs`.
- Follow the established dual-pane studio layout (`Control .strip` on left + `.oled-stage` scopes on right):
  - **Left `.strip`:** Enable & Output Mode (`Stick Fusion` / `Direct Mouse` / `Hybrid ADS→Stick`), Activation Trigger, Space (`Player Space` / `Local Yaw` / `Roll`), Sensitivity & Axis Invert, Anti-Tremor & Zero-Lag Smoothing (`ValStepper` 1-step precision on all controls), System-specific tuning sections (`Stick Fusion Tuning` & `PC Mouse SendInput Tuning`), and **Still Gyro Calibration** (`Calibrate Still 1.5s` / `Reset`).
  - **Right `.oled-stage`:** Dual live scopes: **Attitude / Gravity & Aim Vector Gimbal** (`SVG`) + **Gyro Angular Velocity Waveform** (`Canvas/SVG` showing raw vs filtered `deg/s`), 4-cell live telemetry (`IMU Clock`, `Raw °/s (X/Y/Z)`, `Still Bias / Drift`, `Fused Output`), and Quick FPS Presets (*Micro-Beam AA (ADS Stick)*, *Zero-Lag Raw Mouse 1:1*, *Hybrid Apex (Hip Mouse + ADS Stick)*, *Zero-Recoil ADS Stabilizer*).

---

## 4. Planned File Changes

| File | Role |
|---|---|
| `src-tauri/src/dualsense.rs` | Parse `raw_gyro`, `raw_accel`, `has_imu`, and 41-byte Feature Report `0x05` `ImuFactoryCalibration` |
| `src-tauri/src/gyro.rs` | Core Gyro DSP (`GyroConfig`, `GyroProcessor`, calibration session, vector fusion helper, `emit_mouse_delta`) |
| `src-tauri/src/router.rs` | Embed `gyro: GyroConfig` in `ProfileState`, read Report `0x05`, run `GyroProcessor` inline with sticks, emit `SendInput`, populate `TelemetryFrame` |
| `src-tauri/src/lib.rs` | Register module & Tauri commands (`update_gyro_config`, `start_gyro_calibration`, `reset_gyro_calibration`, `set_simulated_gyro`) |
| `src/types.ts` | TypeScript interfaces for `GyroConfig`, `GyroOutput`, `GyroCalibrationSnapshot`, `ProfileState`, `TelemetryFrame` |
| `src/components/NavIcon.vue` | Add crisp `"gyro"` SVG icon |
| `src/components/GyroPanel.vue` | Dedicated dual-pane UI + live gimbal/rate visualizer + calibration flow + presets |
| `src/App.vue` | Wire `05 · Gyro` channel, config syncing, calibration listener, and `DEFAULT_TELEMETRY` defaults |
