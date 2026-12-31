use serde::{Deserialize, Serialize};

use crate::triggers::PhysicalTriggerStop;

pub const SONY_VID: u16 = 0x054C;
pub const DUALSENSE_PID: u16 = 0x0CE6;
pub const DUALSENSE_EDGE_PID: u16 = 0x0DF2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Usb,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DualSenseInput {
    pub transport: Transport,
    pub lx: u8,
    pub ly: u8,
    pub rx: u8,
    pub ry: u8,
    pub l2: u8,
    pub r2: u8,
    /// DualSense MCU rolling packet sequence counter (increments once per genuine internal sample).
    pub seq_number: u8,
    /// DualSense MCU hardware crystal timestamp in 1/3 microsecond ticks (3_000_000 ticks/sec).
    pub sensor_timestamp: Option<u32>,
    /// True when the report carried full 6-axis IMU gyro/accel vectors.
    pub has_imu: bool,
    /// Raw hardware gyroscope angular rate [pitch_x, yaw_y, roll_z] in signed 16-bit counts.
    pub raw_gyro: [i16; 3],
    /// Raw hardware accelerometer vector [x, y, z] in signed 16-bit counts.
    pub raw_accel: [i16; 3],
    /// Low byte: DPad hat (0..=8) + Square/Cross/Circle/Triangle; High byte: L1..R3
    pub ds4_buttons: u16,
    /// Bit 0 = PS, Bit 1 = Touchpad click
    pub ds4_special: u8,
    /// Separate DualSense Mute button bit (b2 & 0x04), kept separate from ViGEm DS4 special mask.
    pub mute_pressed: bool,
}

impl Default for DualSenseInput {
    fn default() -> Self {
        Self {
            transport: Transport::Usb,
            lx: 128,
            ly: 128,
            rx: 128,
            ry: 128,
            l2: 0,
            r2: 0,
            seq_number: 0,
            sensor_timestamp: None,
            has_imu: false,
            raw_gyro: [0; 3],
            raw_accel: [0; 3],
            ds4_buttons: 0x08, // neutral D-pad
            ds4_special: 0,
            mute_pressed: false,
        }
    }
}

/// Factory IMU calibration extracted from DualSense HID Feature Report 0x05 (41 bytes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuFactoryCalibration {
    pub gyro_bias: [f64; 3],
    pub gyro_scale_dps: [f64; 3],
    pub accel_mid: [f64; 3],
    pub accel_scale_g: [f64; 3],
    pub factory_calibrated: bool,
}

impl Default for ImuFactoryCalibration {
    fn default() -> Self {
        Self {
            gyro_bias: [0.0; 3],
            gyro_scale_dps: [2000.0 / 32768.0; 3],
            accel_mid: [0.0; 3],
            accel_scale_g: [8192.0; 3],
            factory_calibrated: false,
        }
    }
}

impl ImuFactoryCalibration {
    /// Converts raw signed 16-bit hardware gyro counts to physical degrees per second.
    pub fn calibrated_gyro_dps(&self, raw: [i16; 3]) -> [f64; 3] {
        [
            (raw[0] as f64 - self.gyro_bias[0]) * self.gyro_scale_dps[0],
            (raw[1] as f64 - self.gyro_bias[1]) * self.gyro_scale_dps[1],
            (raw[2] as f64 - self.gyro_bias[2]) * self.gyro_scale_dps[2],
        ]
    }

    /// Converts raw signed 16-bit hardware accelerometer counts to Earth gravity (g) units.
    pub fn calibrated_accel_g(&self, raw: [i16; 3]) -> [f64; 3] {
        [
            (raw[0] as f64 - self.accel_mid[0]) / self.accel_scale_g[0],
            (raw[1] as f64 - self.accel_mid[1]) / self.accel_scale_g[1],
            (raw[2] as f64 - self.accel_mid[2]) / self.accel_scale_g[2],
        ]
    }
}

/// Hardware & firmware metadata parsed read-only from DualSense Feature Report 0x20.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DualSenseFirmwareInfo {
    pub build_date: String,
    pub fw_version: String,
    pub hw_info: String,
    pub update_version: String,
}

/// Parses DualSense Feature Report 0x20 (Firmware Date/Version & Board Hardware Info).
pub fn parse_firmware_info_report(buf: &[u8]) -> Option<DualSenseFirmwareInfo> {
    if buf.len() < 52 || buf[0] != 0x20 {
        return None;
    }
    let date_raw = &buf[1..12];
    let end = date_raw.iter().position(|&b| b == 0).unwrap_or(date_raw.len());
    let build_date = String::from_utf8_lossy(&date_raw[..end]).trim().to_string();
    let hw_raw = u32::from_le_bytes([buf[24], buf[25], buf[26], buf[27]]);
    let fw_raw = u32::from_le_bytes([buf[28], buf[29], buf[30], buf[31]]);
    let upd_raw = u16::from_le_bytes([buf[44], buf[45]]);
    let major = (fw_raw >> 24) & 0xFF;
    let minor = (fw_raw >> 16) & 0xFF;
    let patch = fw_raw & 0xFFFF;
    Some(DualSenseFirmwareInfo {
        build_date,
        fw_version: format!("{major}.{minor:02}.{patch:04x}"),
        hw_info: format!("0x{hw_raw:08X}"),
        update_version: format!("0x{upd_raw:04X}"),
    })
}

fn le_i16(buf: &[u8], idx: usize) -> i16 {
    i16::from_le_bytes([buf[idx], buf[idx + 1]])
}

/// Parses Sony DualSense Feature Report 0x05 (41 bytes) into per-axis gyro & accel scale factors.
pub fn parse_imu_calibration_report(buf: &[u8]) -> Option<ImuFactoryCalibration> {
    if buf.len() < 35 || buf[0] != 0x05 {
        return None;
    }

    let g_bias = [le_i16(buf, 1) as f64, le_i16(buf, 3) as f64, le_i16(buf, 5) as f64];
    let g_plus = [le_i16(buf, 7) as f64, le_i16(buf, 11) as f64, le_i16(buf, 15) as f64];
    let g_minus = [le_i16(buf, 9) as f64, le_i16(buf, 13) as f64, le_i16(buf, 17) as f64];
    let speed_plus = le_i16(buf, 19) as f64;
    let speed_minus = le_i16(buf, 21) as f64;
    let speed_2x = speed_plus + speed_minus;
    if !speed_2x.is_finite() || speed_2x < 100.0 {
        return None;
    }

    let mut gyro_scale_dps = [0.0_f64; 3];
    for a in 0..3 {
        let denom = (g_plus[a] - g_bias[a]).abs() + (g_minus[a] - g_bias[a]).abs();
        if !denom.is_finite() || denom < 100.0 {
            return None;
        }
        gyro_scale_dps[a] = speed_2x / denom;
    }

    let mut accel_mid = [0.0_f64; 3];
    let mut accel_scale_g = [8192.0_f64; 3];
    for a in 0..3 {
        let ap = le_i16(buf, 23 + a * 4) as f64;
        let am = le_i16(buf, 25 + a * 4) as f64;
        let range_2g = (ap - am).abs();
        if !range_2g.is_finite() || range_2g < 2000.0 {
            return None;
        }
        accel_mid[a] = (ap + am) * 0.5;
        accel_scale_g[a] = range_2g * 0.5;
    }

    Some(ImuFactoryCalibration {
        gyro_bias: g_bias,
        gyro_scale_dps,
        accel_mid,
        accel_scale_g,
        factory_calibrated: true,
    })
}

/// Computes exact hardware sample delta-time (seconds) from DualSense 0.333us crystal timestamps.
/// Returns `Some(0.0)` when an overclocked USB poll re-reads the exact same MCU sample.
pub fn firmware_dt_secs(prev_ts: Option<u32>, curr_ts: Option<u32>) -> Option<f64> {
    let (p, c) = (prev_ts?, curr_ts?);
    let ticks = c.wrapping_sub(p);
    if ticks == 0 {
        return Some(0.0);
    }
    let dt = (ticks as f64) / 3_000_000.0;
    (0.00008..=0.050).contains(&dt).then_some(dt)
}

pub fn is_dualsense_pid(pid: u16) -> bool {
    pid == DUALSENSE_PID || pid == DUALSENSE_EDGE_PID
}

/// Parses a raw DualSense HID input report (USB 0x01 or Bluetooth 0x31).
pub fn parse_input_report(buf: &[u8]) -> Option<DualSenseInput> {
    if buf.is_empty() {
        return None;
    }

    let (transport, off) = match buf[0] {
        0x01 if buf.len() >= 11 => (Transport::Usb, 1usize),
        0x31 if buf.len() >= 12 => (Transport::Bluetooth, 2usize),
        _ => return None,
    };

    let lx = buf[off];
    let ly = buf[off + 1];
    let rx = buf[off + 2];
    let ry = buf[off + 3];
    let l2 = buf[off + 4];
    let r2 = buf[off + 5];
    let seq_number = buf[off + 6];
    let b0 = buf[off + 7];
    let b1 = buf[off + 8];
    let b2 = buf[off + 9];

    let (has_imu, raw_gyro, raw_accel) = if buf.len() >= off + 27 {
        (
            true,
            [
                le_i16(buf, off + 15),
                le_i16(buf, off + 17),
                le_i16(buf, off + 19),
            ],
            [
                le_i16(buf, off + 21),
                le_i16(buf, off + 23),
                le_i16(buf, off + 25),
            ],
        )
    } else {
        (false, [0; 3], [0; 3])
    };

    let sensor_timestamp = if buf.len() >= off + 31 {
        let ts = u32::from_le_bytes([
            buf[off + 27],
            buf[off + 28],
            buf[off + 29],
            buf[off + 30],
        ]);
        (ts != 0).then_some(ts)
    } else {
        None
    };

    let ds4_buttons = u16::from_le_bytes([b0, b1]);
    let ds4_special = b2 & 0x03;
    let mute_pressed = (b2 & 0x04) != 0;

    Some(DualSenseInput {
        transport,
        lx,
        ly,
        rx,
        ry,
        l2,
        r2,
        seq_number,
        sensor_timestamp,
        has_imu,
        raw_gyro,
        raw_accel,
        ds4_buttons,
        ds4_special,
        mute_pressed,
    })
}

/// Computes standard IEEE 802.3 CRC-32 with DualSense Bluetooth Output Report seed (0xA2).
pub fn bt_output_crc32(report_without_crc: &[u8]) -> u32 {
    let mut crc = crc32_update(0xFFFF_FFFF, &[0xA2]);
    crc = crc32_update(crc, report_without_crc);
    !crc
}

fn crc32_update(mut crc: u32, data: &[u8]) -> u32 {
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc
}

/// Encodes the 11-byte DualSense adaptive trigger effect block for a PhysicalTriggerStop preset.
fn encode_trigger_stop_block(stop: PhysicalTriggerStop) -> [u8; 11] {
    let mut b = [0u8; 11];
    match stop {
        PhysicalTriggerStop::Off => {
            b[0] = 0x05; // Off (zero resistance)
        }
        PhysicalTriggerStop::ClickySnap => {
            // Mode 0x02 (Section / Weapon Click): crisp light break between ~2.5% and ~11%, then free!
            b[0] = 0x02;
            b[1] = 0x06; // start ~2.4%
            b[2] = 0x1C; // release ~11%
            b[3] = 0x80; // moderate tactile snap (never heavy)
        }
        PhysicalTriggerStop::LightWall => {
            b[0] = 0x01; // Continuous resistance starting after early travel
            b[1] = 0x38; // ~22% start position
            b[2] = 0x80; // light wall force
        }
        PhysicalTriggerStop::FirmWall => {
            b[0] = 0x01;
            b[1] = 0x26; // ~15% start position
            b[2] = 0xC8; // firm wall force
        }
    }
    b
}

/// Builds a 48-byte USB (0x02) or 78-byte Bluetooth (0x31) output report that zeros residual rumble/haptic
/// motor current so stray actuator coil flux cannot disturb linear TMR stick sensors near rest.
pub fn build_motor_quiesce_report(transport: Transport) -> Vec<u8> {
    match transport {
        Transport::Usb => {
            let mut pkt = vec![0u8; 48];
            pkt[0] = 0x02;
            pkt[1] = 0x01 | 0x02; // enable rumble motor zero write (motor_right=0, motor_left=0)
            pkt
        }
        Transport::Bluetooth => {
            let mut pkt = vec![0u8; 78];
            pkt[0] = 0x31;
            pkt[1] = 0x02;
            pkt[2] = 0x01 | 0x02;
            let crc = bt_output_crc32(&pkt[..74]);
            pkt[74..78].copy_from_slice(&crc.to_le_bytes());
            pkt
        }
    }
}

/// Builds a 48-byte USB (0x02) or 78-byte Bluetooth (0x31) DualSense output report for L2/R2 adaptive trigger stops.
pub fn build_trigger_stop_report(
    transport: Transport,
    left_stop: PhysicalTriggerStop,
    right_stop: PhysicalTriggerStop,
) -> Vec<u8> {
    let r2 = encode_trigger_stop_block(right_stop);
    let l2 = encode_trigger_stop_block(left_stop);
    match transport {
        Transport::Usb => {
            let mut pkt = vec![0u8; 48];
            pkt[0] = 0x02;
            pkt[1] = 0x04 | 0x08; // enable R2 & L2 adaptive trigger motor updates
            pkt[11..22].copy_from_slice(&r2);
            pkt[22..33].copy_from_slice(&l2);
            pkt
        }
        Transport::Bluetooth => {
            let mut pkt = vec![0u8; 78];
            pkt[0] = 0x31;
            pkt[1] = 0x02;
            pkt[2] = 0x04 | 0x08;
            pkt[12..23].copy_from_slice(&r2);
            pkt[23..34].copy_from_slice(&l2);
            let crc = bt_output_crc32(&pkt[..74]);
            pkt[74..78].copy_from_slice(&crc.to_le_bytes());
            pkt
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LightbarMode {
    Off,
    Static,
    Breathing,
    Rainbow,
    DualPulse,
    ReactiveAim,
}

impl Default for LightbarMode {
    fn default() -> Self {
        Self::Static
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LightbarConfig {
    pub mode: LightbarMode,
    /// Primary lightbar RGB [R, G, B] (0..=255).
    pub color: [u8; 3],
    /// Secondary RGB for DualPulse & ReactiveAim firing state.
    pub secondary: [u8; 3],
    /// Master brightness scaling 10..=100%.
    pub brightness_pct: u8,
    /// Animation cycle speed 10..=100% for dynamic modes.
    pub speed_pct: u8,
    /// DualSense 5-LED player indicator bitmask (0x00..=0x1F).
    pub player_leds: u8,
}

impl Default for LightbarConfig {
    fn default() -> Self {
        Self {
            mode: LightbarMode::Static,
            color: [56, 189, 248],
            secondary: [252, 87, 94],
            brightness_pct: 85,
            speed_pct: 50,
            player_leds: 0x04,
        }
    }
}

fn hsv_to_rgb(hue_deg: f64, s: f64, v: f64) -> [u8; 3] {
    let h = hue_deg.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = if h < 1.0 {
        (c, x, 0.0)
    } else if h < 2.0 {
        (x, c, 0.0)
    } else if h < 3.0 {
        (0.0, c, x)
    } else if h < 4.0 {
        (0.0, x, c)
    } else if h < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    [
        ((r1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

fn scale_rgb(rgb: [u8; 3], factor: f64) -> [u8; 3] {
    let f = factor.clamp(0.0, 1.0);
    [
        ((rgb[0] as f64) * f).round().clamp(0.0, 255.0) as u8,
        ((rgb[1] as f64) * f).round().clamp(0.0, 255.0) as u8,
        ((rgb[2] as f64) * f).round().clamp(0.0, 255.0) as u8,
    ]
}

fn blend_rgb(a: [u8; 3], b: [u8; 3], t: f64, brightness: f64) -> [u8; 3] {
    let u = t.clamp(0.0, 1.0);
    let f = brightness.clamp(0.0, 1.0);
    [
        (((a[0] as f64) * (1.0 - u) + (b[0] as f64) * u) * f).round().clamp(0.0, 255.0) as u8,
        (((a[1] as f64) * (1.0 - u) + (b[1] as f64) * u) * f).round().clamp(0.0, 255.0) as u8,
        (((a[2] as f64) * (1.0 - u) + (b[2] as f64) * u) * f).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Evaluates the instantaneous DualSense Lightbar RGB output for static & dynamic effects.
pub fn evaluate_lightbar_rgb(
    cfg: &LightbarConfig,
    time_secs: f64,
    ads_active: bool,
    fire_active: bool,
) -> [u8; 3] {
    let bright = (cfg.brightness_pct.clamp(10, 100) as f64) / 100.0;
    let speed = (cfg.speed_pct.clamp(10, 100) as f64) / 100.0;
    match cfg.mode {
        LightbarMode::Off => [0, 0, 0],
        LightbarMode::Static => scale_rgb(cfg.color, bright),
        LightbarMode::Breathing => {
            let hz = 0.22 + speed * 0.95;
            let wave = 0.5 - 0.5 * (std::f64::consts::TAU * hz * time_secs).cos();
            scale_rgb(cfg.color, bright * (0.12 + 0.88 * wave))
        }
        LightbarMode::DualPulse => {
            let hz = 0.25 + speed * 1.1;
            let wave = 0.5 - 0.5 * (std::f64::consts::TAU * hz * time_secs).cos();
            blend_rgb(cfg.color, cfg.secondary, wave, bright)
        }
        LightbarMode::Rainbow => {
            let deg_per_sec = 24.0 + speed * 150.0;
            hsv_to_rgb(time_secs * deg_per_sec, 0.92, bright)
        }
        LightbarMode::ReactiveAim => {
            if fire_active {
                scale_rgb(cfg.secondary, bright)
            } else if ads_active {
                scale_rgb(cfg.color, bright)
            } else {
                scale_rgb(cfg.color, bright * 0.42)
            }
        }
    }
}

/// Builds a 48-byte USB (0x02) or 78-byte Bluetooth (0x31) DualSense output report for Lightbar RGB & Player LEDs.
pub fn build_led_output_report(transport: Transport, r: u8, g: u8, b: u8, player_leds: u8) -> Vec<u8> {
    match transport {
        Transport::Usb => {
            let mut pkt = vec![0u8; 48];
            pkt[0] = 0x02;
            pkt[2] = 0x04 | 0x10; // allow lightbar RGB + player LEDs
            pkt[39] = 0x02;       // valid_flag2: lightbar setup control enable
            pkt[42] = 0x02;       // lightbar_setup: light on directly (clears default startup pulse)
            pkt[44] = player_leds & 0x1F;
            pkt[45] = r;
            pkt[46] = g;
            pkt[47] = b;
            pkt
        }
        Transport::Bluetooth => {
            let mut pkt = vec![0u8; 78];
            pkt[0] = 0x31;
            pkt[1] = 0x02;
            pkt[3] = 0x04 | 0x10;
            pkt[40] = 0x02;       // valid_flag2: lightbar setup control enable
            pkt[43] = 0x02;       // lightbar_setup: light on directly
            pkt[45] = player_leds & 0x1F;
            pkt[46] = r;
            pkt[47] = g;
            pkt[48] = b;
            let crc = bt_output_crc32(&pkt[..74]);
            pkt[74..78].copy_from_slice(&crc.to_le_bytes());
            pkt
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usb_report_correctly() {
        let mut raw = [0u8; 64];
        raw[0] = 0x01;
        raw[1] = 10; // LX
        raw[2] = 240; // LY
        raw[3] = 128; // RX
        raw[4] = 128; // RY
        raw[5] = 200; // L2
        raw[6] = 55; // R2
        raw[7] = 42; // seq_number
        raw[8] = 0x28; // DPad neutral (0x08) + Cross (0x20)
        raw[9] = 0x03; // L1 + R1
        raw[10] = 0x05; // PS + Mute
        raw[28..32].copy_from_slice(&300_000_u32.to_le_bytes()); // 100.0 ms in 1/3 us ticks

        let parsed = parse_input_report(&raw).expect("valid USB report");
        assert_eq!(parsed.transport, Transport::Usb);
        assert_eq!((parsed.lx, parsed.ly, parsed.rx, parsed.ry), (10, 240, 128, 128));
        assert_eq!((parsed.l2, parsed.r2), (200, 55));
        assert_eq!(parsed.seq_number, 42);
        assert_eq!(parsed.sensor_timestamp, Some(300_000));
        assert_eq!(parsed.ds4_buttons, u16::from_le_bytes([0x28, 0x03]));
        assert_eq!(parsed.ds4_special, 0x01);
        assert!(parsed.mute_pressed);

        // Verify 1.000 ms (3000 ticks), duplicate poll (0 ticks), and u32 wraparound
        assert_eq!(firmware_dt_secs(Some(300_000), Some(300_000)), Some(0.0));
        let dt_1ms = firmware_dt_secs(Some(300_000), Some(303_000)).unwrap();
        assert!((dt_1ms - 0.001).abs() < 1e-9);
        let dt_wrap = firmware_dt_secs(Some(u32::MAX - 1499), Some(1500)).unwrap();
        assert!((dt_wrap - 0.001).abs() < 1e-9);
    }

    #[test]
    fn parses_bluetooth_report_correctly() {
        let mut raw = [0u8; 78];
        raw[0] = 0x31;
        raw[1] = 0x10;
        raw[2] = 255; // LX
        raw[3] = 0; // LY
        raw[4] = 64; // RX
        raw[5] = 192; // RY
        raw[9] = 0x18; // Dpad neutral + Square
        raw[10] = 0x20; // Options
        raw[11] = 0x02; // Touchpad click

        let parsed = parse_input_report(&raw).expect("valid BT report");
        assert_eq!(parsed.transport, Transport::Bluetooth);
        assert_eq!((parsed.lx, parsed.ly, parsed.rx, parsed.ry), (255, 0, 64, 192));
        assert_eq!(parsed.ds4_special, 0x02);
    }

    #[test]
    fn rejects_invalid_or_truncated_reports() {
        assert!(parse_input_report(&[]).is_none());
        assert!(parse_input_report(&[0x01, 128, 128]).is_none());
        assert!(parse_input_report(&[0x99; 64]).is_none());
    }

    #[test]
    fn bt_output_report_includes_valid_length_and_crc() {
        let pkt = build_led_output_report(Transport::Bluetooth, 56, 189, 248, 0x04);
        assert_eq!(pkt.len(), 78);
        assert_eq!(pkt[0], 0x31);
        assert_eq!(pkt[40], 0x02);
        assert_eq!(pkt[43], 0x02);
        assert_eq!((pkt[45], pkt[46], pkt[47], pkt[48]), (0x04, 56, 189, 248));
        let expected = bt_output_crc32(&pkt[..74]).to_le_bytes();
        assert_eq!(&pkt[74..78], &expected);

        let usb = build_led_output_report(Transport::Usb, 252, 87, 94, 0x1F);
        assert_eq!(usb.len(), 48);
        assert_eq!((usb[0], usb[2], usb[39], usb[42]), (0x02, 0x14, 0x02, 0x02));
        assert_eq!((usb[44], usb[45], usb[46], usb[47]), (0x1F, 252, 87, 94));
    }

    #[test]
    fn lightbar_static_and_dynamic_modes_evaluate_accurately() {
        let base = LightbarConfig {
            mode: LightbarMode::Static,
            color: [100, 200, 250],
            secondary: [250, 50, 50],
            brightness_pct: 50,
            speed_pct: 50,
            player_leds: 0x04,
        };
        assert_eq!(evaluate_lightbar_rgb(&base, 0.0, false, false), [50, 100, 125]);

        let off = LightbarConfig { mode: LightbarMode::Off, ..base };
        assert_eq!(evaluate_lightbar_rgb(&off, 1.0, true, true), [0, 0, 0]);

        let reactive = LightbarConfig { mode: LightbarMode::ReactiveAim, ..base };
        let idle = evaluate_lightbar_rgb(&reactive, 0.0, false, false);
        let ads = evaluate_lightbar_rgb(&reactive, 0.0, true, false);
        let fire = evaluate_lightbar_rgb(&reactive, 0.0, true, true);
        assert!(ads[2] > idle[2]);
        assert_eq!(fire, [125, 25, 25]);

        let rainbow = LightbarConfig { mode: LightbarMode::Rainbow, ..base };
        let r0 = evaluate_lightbar_rgb(&rainbow, 0.0, false, false);
        let r1 = evaluate_lightbar_rgb(&rainbow, 2.0, false, false);
        assert_ne!(r0, r1);
    }

    #[test]
    fn trigger_stop_output_reports_encode_usb_and_bt_correctly() {
        let usb = build_trigger_stop_report(
            Transport::Usb,
            PhysicalTriggerStop::Off,
            PhysicalTriggerStop::ClickySnap,
        );
        assert_eq!(usb.len(), 48);
        assert_eq!(usb[0], 0x02);
        assert_eq!(usb[1], 0x0C);
        assert_eq!(usb[11], 0x02); // R2 section clicky snap
        assert_eq!(usb[14], 0x80);
        assert_eq!(usb[22], 0x05); // L2 off

        let bt = build_trigger_stop_report(
            Transport::Bluetooth,
            PhysicalTriggerStop::FirmWall,
            PhysicalTriggerStop::ClickySnap,
        );
        assert_eq!(bt.len(), 78);
        assert_eq!(bt[12], 0x02);
        assert_eq!(bt[23], 0x01);
        let expected = bt_output_crc32(&bt[..74]).to_le_bytes();
        assert_eq!(&bt[74..78], &expected);
    }

    #[test]
    fn parses_usb_and_bt_imu_gyro_accel_vectors() {
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        usb[1] = 128;
        usb[2] = 128;
        usb[3] = 128;
        usb[4] = 128;
        // USB payload offset off=1 => gyro at 16..22, accel at 22..28
        usb[16..18].copy_from_slice(&(328_i16).to_le_bytes());
        usb[18..20].copy_from_slice(&(-655_i16).to_le_bytes());
        usb[20..22].copy_from_slice(&(164_i16).to_le_bytes());
        usb[22..24].copy_from_slice(&(120_i16).to_le_bytes());
        usb[24..26].copy_from_slice(&(8192_i16).to_le_bytes());
        usb[26..28].copy_from_slice(&(-45_i16).to_le_bytes());
        usb[28..32].copy_from_slice(&600_000_u32.to_le_bytes());

        let u = parse_input_report(&usb).expect("valid full USB frame");
        assert!(u.has_imu);
        assert_eq!(u.raw_gyro, [328, -655, 164]);
        assert_eq!(u.raw_accel, [120, 8192, -45]);

        let mut bt = [0u8; 78];
        bt[0] = 0x31;
        bt[1] = 0x10;
        // BT payload offset off=2 => gyro at 17..23, accel at 23..29
        bt[17..19].copy_from_slice(&(-120_i16).to_le_bytes());
        bt[19..21].copy_from_slice(&(900_i16).to_le_bytes());
        bt[21..23].copy_from_slice(&(42_i16).to_le_bytes());
        bt[23..25].copy_from_slice(&(0_i16).to_le_bytes());
        bt[25..27].copy_from_slice(&(4096_i16).to_le_bytes());
        bt[27..29].copy_from_slice(&(7000_i16).to_le_bytes());

        let b = parse_input_report(&bt).expect("valid full BT frame");
        assert!(b.has_imu);
        assert_eq!(b.raw_gyro, [-120, 900, 42]);
        assert_eq!(b.raw_accel, [0, 4096, 7000]);

        // Short report preserves backwards compatibility without IMU panic
        let short = [0x01_u8; 11];
        let s = parse_input_report(&short).expect("valid short frame");
        assert!(!s.has_imu);
        assert_eq!(s.raw_gyro, [0, 0, 0]);
        assert_eq!(s.raw_accel, [0, 0, 0]);
    }

    #[test]
    fn parses_feature_report_0x05_calibration_and_handles_invalid_zeros() {
        let mut rep = [0u8; 41];
        rep[0] = 0x05;
        rep[1..3].copy_from_slice(&(10_i16).to_le_bytes()); // gyro pitch bias
        rep[3..5].copy_from_slice(&(-12_i16).to_le_bytes()); // gyro yaw bias
        rep[5..7].copy_from_slice(&(4_i16).to_le_bytes()); // gyro roll bias
        rep[7..9].copy_from_slice(&(8857_i16).to_le_bytes()); // pitch + (+8847 net)
        rep[9..11].copy_from_slice(&(-8837_i16).to_le_bytes()); // pitch - (-8847 net)
        rep[11..13].copy_from_slice(&(8835_i16).to_le_bytes()); // yaw +
        rep[13..15].copy_from_slice(&(-8859_i16).to_le_bytes()); // yaw -
        rep[15..17].copy_from_slice(&(8851_i16).to_le_bytes()); // roll +
        rep[17..19].copy_from_slice(&(-8843_i16).to_le_bytes()); // roll -
        rep[19..21].copy_from_slice(&(540_i16).to_le_bytes()); // speed + (540 deg/s)
        rep[21..23].copy_from_slice(&(540_i16).to_le_bytes()); // speed - (540 deg/s)
        rep[23..25].copy_from_slice(&(8192_i16).to_le_bytes()); // acc x+
        rep[25..27].copy_from_slice(&(-8192_i16).to_le_bytes()); // acc x-
        rep[27..29].copy_from_slice(&(8200_i16).to_le_bytes()); // acc y+
        rep[29..31].copy_from_slice(&(-8184_i16).to_le_bytes()); // acc y-
        rep[31..33].copy_from_slice(&(8192_i16).to_le_bytes()); // acc z+
        rep[33..35].copy_from_slice(&(-8192_i16).to_le_bytes()); // acc z-

        let cal = parse_imu_calibration_report(&rep).expect("valid 0x05 calibration");
        assert!(cal.factory_calibrated);
        let dps = cal.calibrated_gyro_dps([8857, -12, 4]);
        assert!((dps[0] - 540.0).abs() < 0.05, "dps[0]={}", dps[0]);
        assert!(dps[1].abs() < 1e-6 && dps[2].abs() < 1e-6);
        let g = cal.calibrated_accel_g([0, 8200, 0]);
        assert!((g[1] - 1.0).abs() < 1e-3, "g[1]={}", g[1]);

        // Zeroed feature report must fail gracefully to None and Default must remain safe
        let zero_rep = [0x05_u8; 41];
        assert!(parse_imu_calibration_report(&zero_rep).is_none());
        let fallback = ImuFactoryCalibration::default();
        assert!(!fallback.factory_calibrated);
        let d_dps = fallback.calibrated_gyro_dps([16384, 0, -16384]);
        assert!((d_dps[0] - 1000.0).abs() < 0.1 && (d_dps[2] + 1000.0).abs() < 0.1);
    }

    #[test]
    fn parses_feature_report_0x20_firmware_info_and_builds_motor_quiesce() {
        let mut rep = [0u8; 64];
        rep[0] = 0x20;
        rep[1..12].copy_from_slice(b"Sep 16 2024");
        rep[24..28].copy_from_slice(&0x0104_0300_u32.to_le_bytes());
        rep[28..32].copy_from_slice(&0x010D_0002_u32.to_le_bytes());
        rep[44..46].copy_from_slice(&0x0510_u16.to_le_bytes());

        let info = parse_firmware_info_report(&rep).expect("valid 0x20 report");
        assert_eq!(info.build_date, "Sep 16 2024");
        assert_eq!(info.fw_version, "1.13.0002");
        assert_eq!(info.hw_info, "0x01040300");
        assert_eq!(info.update_version, "0x0510");
        assert!(parse_firmware_info_report(&[0x20; 16]).is_none());

        let q_usb = build_motor_quiesce_report(Transport::Usb);
        assert_eq!(q_usb.len(), 48);
        assert_eq!((q_usb[0], q_usb[1], q_usb[3], q_usb[4]), (0x02, 0x03, 0, 0));

        let q_bt = build_motor_quiesce_report(Transport::Bluetooth);
        assert_eq!(q_bt.len(), 78);
        let expected = bt_output_crc32(&q_bt[..74]).to_le_bytes();
        assert_eq!(&q_bt[74..78], &expected);
    }
}
