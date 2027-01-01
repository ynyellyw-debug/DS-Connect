use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::bumpers::HardwareSwitchConfig;
use crate::dsp::{DualStickModuleConfig, FilterUiMode, RcFilterConfig, SnapbackFilterConfig};
use crate::router::ProfileState;
use crate::triggers::DualTriggerHardwareConfig;

pub const MAX_PROFILES: usize = 64;
pub const MAX_PROFILE_NAME_LEN: usize = 64;
pub const MAX_FILTER_PRESETS: usize = 64;
pub const MAX_FILTER_PRESET_NAME_LEN: usize = 96;
const MAX_STORE_BYTES: u64 = 4 * 1024 * 1024;

fn sanitize_name_with_limit(raw: &str, max_len: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(max_len)
        .collect();
    cleaned.trim().to_string()
}

/// Removes control characters and bounds profile names to a safe length.
pub fn sanitize_profile_name(raw: &str) -> String {
    sanitize_name_with_limit(raw, MAX_PROFILE_NAME_LEN)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RcFilterPreset {
    pub id: String,
    pub name: String,
    pub builtin_kind: Option<String>,
    pub rc_filter: RcFilterConfig,
    pub snapback_filter: SnapbackFilterConfig,
}

impl Default for RcFilterPreset {
    fn default() -> Self {
        Self {
            id: "rcf_default".to_string(),
            name: "RCF-1".to_string(),
            builtin_kind: None,
            rc_filter: RcFilterConfig::default(),
            snapback_filter: SnapbackFilterConfig::default(),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn make_adv_rc(
    filter_value: i32,
    idle_value: i32,
    p1_vel: u8,
    p1_value: i32,
    p2_vel: u8,
    p2_value: i32,
    max_speed_value: i32,
    time_constant_ms: f64,
    micro_threshold: f64,
) -> RcFilterConfig {
    RcFilterConfig {
        enabled: true,
        mode: FilterUiMode::Advanced,
        filter_value,
        idle_value,
        p1_vel,
        p1_value,
        p2_vel,
        p2_value,
        max_speed_value,
        time_constant_ms,
        micro_threshold,
    }
}

fn make_adv_sb(sensitivity: u8, time_ticks: u8, rc_filter: u8, strength: u8) -> SnapbackFilterConfig {
    SnapbackFilterConfig {
        enabled: true,
        mode: FilterUiMode::Advanced,
        strength,
        sensitivity,
        time_ticks,
        rc_filter,
    }
}

/// Default RC & Snapback presets (3 kept reference labels + RCF-1..14).
pub fn default_filter_presets() -> Vec<RcFilterPreset> {
    vec![
        RcFilterPreset {
            id: "sharp_sticky_aa".to_string(),
            name: "Sharp Tracking & Sticky AA (12-Bit · Zero-Drag Strafe · +18→-215 RC · While-Fire AR)".to_string(),
            builtin_kind: Some("sharp_sticky_aa".to_string()),
            rc_filter: make_adv_rc(-20, 18, 5, -20, 16, -135, -215, 5.8, 0.0038),
            snapback_filter: make_adv_sb(12, 3, 10, 12),
        },
        RcFilterPreset {
            id: "lotr31_smg".to_string(),
            name: "TheLOTR31 SMG 1x/Hip (+330→+22→-160 · SB 13/9ms · All-Range AA)".to_string(),
            builtin_kind: Some("lotr31_smg".to_string()),
            rc_filter: make_adv_rc(22, 330, 9, 22, 18, -75, -160, 7.3, 0.0045),
            snapback_filter: make_adv_sb(13, 3, 12, 16),
        },
        RcFilterPreset {
            id: "tested_allrange".to_string(),
            name: "Tested All-Range 1x (+165→-100 · SB 10/9ms · Smooth Lock)".to_string(),
            builtin_kind: Some("tested_allrange".to_string()),
            rc_filter: make_adv_rc(-10, 165, 6, -10, 15, -45, -100, 7.0, 0.0050),
            snapback_filter: make_adv_sb(10, 3, 10, 16),
        },
        RcFilterPreset {
            id: "bypass".to_string(),
            name: "RCF-1".to_string(),
            builtin_kind: Some("bypass".to_string()),
            rc_filter: RcFilterConfig {
                enabled: true,
                mode: FilterUiMode::Simple,
                filter_value: 0,
                ..RcFilterConfig::default()
            },
            snapback_filter: SnapbackFilterConfig {
                enabled: false,
                ..SnapbackFilterConfig::default()
            },
        },
        RcFilterPreset {
            id: "revzenant_9bit".to_string(),
            name: "RCF-2".to_string(),
            builtin_kind: Some("revzenant_9bit".to_string()),
            rc_filter: make_adv_rc(-15, 45, 5, -15, 16, -155, -225, 5.5, 0.0040),
            snapback_filter: make_adv_sb(12, 3, 12, 16),
        },
        RcFilterPreset {
            id: "beam_t4".to_string(),
            name: "RCF-3".to_string(),
            builtin_kind: Some("beam_t4".to_string()),
            rc_filter: make_adv_rc(-58, 14, 4, -58, 14, -158, -255, 6.4, 0.0038),
            snapback_filter: make_adv_sb(12, 4, 14, 16),
        },
        RcFilterPreset {
            id: "beam_t6".to_string(),
            name: "RCF-4".to_string(),
            builtin_kind: Some("beam_t6".to_string()),
            rc_filter: make_adv_rc(-58, 4, 4, -58, 14, -144, -236, 6.2, 0.0050),
            snapback_filter: make_adv_sb(14, 4, 16, 16),
        },
        RcFilterPreset {
            id: "beam_t5".to_string(),
            name: "RCF-5".to_string(),
            builtin_kind: Some("beam_t5".to_string()),
            rc_filter: make_adv_rc(-60, 2, 4, -60, 14, -145, -236, 6.2, 0.0040),
            snapback_filter: make_adv_sb(14, 4, 16, 16),
        },
        RcFilterPreset {
            id: "koyful_43".to_string(),
            name: "RCF-6".to_string(),
            builtin_kind: Some("koyful_43".to_string()),
            rc_filter: make_adv_rc(-10, 30, 4, -10, 13, -105, -215, 6.0, 0.011),
            snapback_filter: make_adv_sb(14, 4, 16, 16),
        },
        RcFilterPreset {
            id: "tmr_midbeam".to_string(),
            name: "RCF-7".to_string(),
            builtin_kind: Some("tmr_midbeam".to_string()),
            rc_filter: make_adv_rc(10, 55, 5, 10, 16, -65, -160, 6.5, 0.010),
            snapback_filter: make_adv_sb(14, 4, 16, 16),
        },
        RcFilterPreset {
            id: "gulikit_tmr".to_string(),
            name: "RCF-8".to_string(),
            builtin_kind: Some("gulikit_tmr".to_string()),
            rc_filter: make_adv_rc(-20, 35, 5, -20, 16, -110, -200, 6.0, 0.010),
            snapback_filter: make_adv_sb(16, 4, 16, 16),
        },
        RcFilterPreset {
            id: "idnhazel_steady".to_string(),
            name: "RCF-9".to_string(),
            builtin_kind: Some("idnhazel_steady".to_string()),
            rc_filter: make_adv_rc(-60, 25, 5, -60, 15, -150, -240, 6.5, 0.012),
            snapback_filter: make_adv_sb(14, 4, 16, 16),
        },
        RcFilterPreset {
            id: "arufa_r99".to_string(),
            name: "RCF-10".to_string(),
            builtin_kind: Some("arufa_r99".to_string()),
            rc_filter: make_adv_rc(-200, 40, 5, -120, 14, -280, -340, 6.5, 0.012),
            snapback_filter: make_adv_sb(14, 4, 16, 16),
        },
        RcFilterPreset {
            id: "beam_track".to_string(),
            name: "RCF-11".to_string(),
            builtin_kind: Some("beam_track".to_string()),
            rc_filter: make_adv_rc(0, 110, 6, 35, 18, -160, -260, 6.5, 0.014),
            snapback_filter: make_adv_sb(12, 4, 16, 16),
        },
        RcFilterPreset {
            id: "firebird_lead".to_string(),
            name: "RCF-12".to_string(),
            builtin_kind: Some("firebird_lead".to_string()),
            rc_filter: make_adv_rc(-400, -400, 5, -370, 10, -350, -320, 8.0, 0.012),
            snapback_filter: make_adv_sb(16, 5, 16, 16),
        },
        RcFilterPreset {
            id: "crisp".to_string(),
            name: "RCF-13".to_string(),
            builtin_kind: Some("crisp".to_string()),
            rc_filter: make_adv_rc(-200, -260, 8, -180, 28, -80, 0, 7.0, 0.014),
            snapback_filter: make_adv_sb(24, 6, 20, 16),
        },
        RcFilterPreset {
            id: "smooth".to_string(),
            name: "RCF-14".to_string(),
            builtin_kind: Some("smooth".to_string()),
            rc_filter: RcFilterConfig {
                enabled: true,
                mode: FilterUiMode::Simple,
                filter_value: 60,
                time_constant_ms: 8.0,
                ..RcFilterConfig::default()
            },
            snapback_filter: SnapbackFilterConfig {
                enabled: true,
                mode: FilterUiMode::Simple,
                strength: 30,
                ..SnapbackFilterConfig::default()
            },
        },
        RcFilterPreset {
            id: "mouse_linear_beam".to_string(),
            name: "RCF-15".to_string(),
            builtin_kind: Some("mouse_linear_beam".to_string()),
            rc_filter: make_adv_rc(0, 300, 7, 0, 18, 0, -105, 6.5, 0.0040),
            snapback_filter: make_adv_sb(11, 3, 8, 11),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileStore {
    pub active_index: usize,
    pub profiles: Vec<ProfileState>,
    #[serde(default)]
    pub filter_presets: Vec<RcFilterPreset>,
    #[serde(default)]
    pub hardware_modules: DualStickModuleConfig,
    #[serde(default)]
    pub hardware_triggers: DualTriggerHardwareConfig,
    #[serde(default)]
    pub hardware_switches: HardwareSwitchConfig,
}

impl Default for ProfileStore {
    fn default() -> Self {
        Self {
            active_index: 0,
            profiles: vec![ProfileState::default()],
            filter_presets: default_filter_presets(),
            hardware_modules: DualStickModuleConfig::default(),
            hardware_triggers: DualTriggerHardwareConfig::default(),
            hardware_switches: HardwareSwitchConfig::default(),
        }
    }
}

impl ProfileStore {
    pub fn active(&self) -> &ProfileState {
        let idx = self.active_index.min(self.profiles.len().saturating_sub(1));
        &self.profiles[idx]
    }

    pub fn active_mut(&mut self) -> &mut ProfileState {
        if self.profiles.is_empty() {
            self.profiles.push(ProfileState::default());
        }
        let idx = self.active_index.min(self.profiles.len() - 1);
        self.active_index = idx;
        &mut self.profiles[idx]
    }

    pub fn normalize(&mut self) {
        if self.profiles.is_empty() {
            self.profiles.push(ProfileState::default());
        }
        if self.profiles.len() > MAX_PROFILES {
            self.profiles.truncate(MAX_PROFILES);
        }
        for (idx, prof) in self.profiles.iter_mut().enumerate() {
            let clean = sanitize_profile_name(&prof.name);
            prof.name = if clean.is_empty() {
                format!("Profile {}", idx + 1)
            } else {
                clean
            };
            prof.left_stick.sanitize_finite();
            prof.right_stick.sanitize_finite();
            prof.left_trigger.sanitize_finite();
            prof.right_trigger.sanitize_finite();
            prof.left_bumper.sanitize_finite();
            prof.right_bumper.sanitize_finite();
            prof.gyro.sanitize_finite();
        }
        if self.active_index >= self.profiles.len() {
            self.active_index = self.profiles.len() - 1;
        }
        if self.filter_presets.is_empty() {
            self.filter_presets = default_filter_presets();
        } else {
            if self.filter_presets.len() > MAX_FILTER_PRESETS {
                self.filter_presets.truncate(MAX_FILTER_PRESETS);
            }
            for (idx, preset) in self.filter_presets.iter_mut().enumerate() {
                let clean_name = sanitize_name_with_limit(&preset.name, MAX_FILTER_PRESET_NAME_LEN);
                preset.name = if clean_name.is_empty() {
                    format!("RCF-{}", idx + 1)
                } else {
                    clean_name
                };
                let clean_id = sanitize_name_with_limit(&preset.id, 64);
                if clean_id.is_empty() {
                    preset.id = format!("rcf_migrated_{}", idx + 1);
                } else {
                    preset.id = clean_id;
                }
                preset.rc_filter.sanitize_finite();
            }
        }
        self.hardware_modules.sanitize_finite();
        self.hardware_triggers.sanitize_finite();
        self.hardware_switches.sanitize_finite();
    }

    pub fn next_rcf_name(&self) -> String {
        let max_num = self
            .filter_presets
            .iter()
            .filter_map(|p| {
                let up = p.name.trim().to_ascii_uppercase();
                up.strip_prefix("RCF-")?.trim().parse::<usize>().ok()
            })
            .max()
            .unwrap_or(0);
        format!("RCF-{}", max_num + 1)
    }

    pub fn create_filter_preset(
        &mut self,
        name: String,
        rc_filter: RcFilterConfig,
        snapback_filter: SnapbackFilterConfig,
    ) -> Result<String, String> {
        if self.filter_presets.len() >= MAX_FILTER_PRESETS {
            return Err(format!("Maximum RC preset limit ({MAX_FILTER_PRESETS}) reached"));
        }
        let clean = sanitize_name_with_limit(&name, MAX_FILTER_PRESET_NAME_LEN);
        let final_name = if clean.is_empty() {
            self.next_rcf_name()
        } else {
            clean
        };
        let mut seq = self.filter_presets.len() + 1;
        let id = loop {
            let candidate = format!("rcf_custom_{seq}");
            if !self.filter_presets.iter().any(|p| p.id == candidate) {
                break candidate;
            }
            seq += 1;
        };
        let mut rc_filter = rc_filter;
        rc_filter.sanitize_finite();
        self.filter_presets.push(RcFilterPreset {
            id: id.clone(),
            name: final_name,
            builtin_kind: None,
            rc_filter,
            snapback_filter,
        });
        Ok(id)
    }

    pub fn rename_filter_preset(&mut self, id: &str, name: String) -> Result<(), String> {
        let clean = sanitize_name_with_limit(&name, MAX_FILTER_PRESET_NAME_LEN);
        if clean.is_empty() {
            return Err("RC preset name cannot be empty".to_string());
        }
        let Some(preset) = self.filter_presets.iter_mut().find(|p| p.id == id) else {
            return Err("RC preset not found".to_string());
        };
        preset.name = clean;
        Ok(())
    }

    pub fn delete_filter_preset(&mut self, id: &str) -> Result<(), String> {
        if self.filter_presets.len() <= 1 {
            return Err("Cannot delete the last remaining RC preset".to_string());
        }
        let Some(pos) = self.filter_presets.iter().position(|p| p.id == id) else {
            return Err("RC preset not found".to_string());
        };
        self.filter_presets.remove(pos);
        Ok(())
    }

    pub fn create_from_active(&mut self, name: String) -> usize {
        if self.profiles.len() >= MAX_PROFILES {
            return self.active_index.min(self.profiles.len() - 1);
        }
        let clean = sanitize_profile_name(&name);
        let final_name = if clean.is_empty() {
            format!("Profile {}", self.profiles.len() + 1)
        } else {
            clean
        };
        let mut cloned = self.active().clone();
        cloned.name = final_name;
        self.profiles.push(cloned);
        self.active_index = self.profiles.len() - 1;
        self.active_index
    }

    pub fn switch_to(&mut self, index: usize) -> bool {
        if index < self.profiles.len() {
            self.active_index = index;
            true
        } else {
            false
        }
    }

    pub fn rename(&mut self, index: usize, name: String) -> bool {
        let clean = sanitize_profile_name(&name);
        if clean.is_empty() || index >= self.profiles.len() {
            return false;
        }
        self.profiles[index].name = clean;
        true
    }

    pub fn delete(&mut self, index: usize) -> bool {
        if self.profiles.len() <= 1 || index >= self.profiles.len() {
            return false;
        }
        self.profiles.remove(index);
        if self.active_index >= self.profiles.len() {
            self.active_index = self.profiles.len() - 1;
        } else if index < self.active_index {
            self.active_index -= 1;
        }
        true
    }
}

pub fn default_store_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let next = base.join("ds-connect").join("profiles.json");
    let legacy = base.join("ds5-connect").join("profiles.json");
    if !next.exists() && legacy.exists() {
        if let Some(parent) = next.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::copy(&legacy, &next);
    }
    next
}

pub fn load_from_path(path: &Path) -> ProfileStore {
    let Ok(meta) = fs::metadata(path) else {
        return ProfileStore::default();
    };
    if meta.len() > MAX_STORE_BYTES {
        return ProfileStore::default();
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return ProfileStore::default();
    };
    match serde_json::from_str::<ProfileStore>(&raw) {
        Ok(mut store) => {
            store.normalize();
            store
        }
        Err(_) => ProfileStore::default(),
    }
}

pub fn save_to_path(path: &Path, store: &ProfileStore) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create_dir_all failed: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(store).map_err(|e| format!("serialize failed: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("write temp failed: {e}"))?;

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use winapi::um::winbase::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH};
        let src: Vec<u16> = tmp.as_os_str().encode_wide().chain(Some(0)).collect();
        let dst: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let ok = unsafe {
            MoveFileExW(
                src.as_ptr(),
                dst.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if ok == 0 {
            let err = std::io::Error::last_os_error();
            let _ = fs::remove_file(&tmp);
            return Err(format!("atomic replace failed: {err}"));
        }
    }
    #[cfg(not(target_os = "windows"))]
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("rename failed: {e}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{CurvePoint, DeadzoneMode};
    use crate::router::OutputMode;

    fn temp_file(tag: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("ds5_connect_test_{}_{}.json", tag, std::process::id()));
        p
    }

    #[test]
    fn round_trip_save_and_load_preserves_custom_tuning() {
        let path = temp_file("roundtrip");
        let _ = fs::remove_file(&path);

        let mut store = ProfileStore::default();
        store.active_mut().output_mode = OutputMode::NativePassThrough;
        store.active_mut().right_stick.deadzone.mode = DeadzoneMode::Axial;
        store.active_mut().right_stick.deadzone.inner = 0.12;
        store.active_mut().right_stick.control_points = vec![
            CurvePoint { x: 0.2, y: 0.1 },
            CurvePoint { x: 0.5, y: 0.4 },
            CurvePoint { x: 0.8, y: 0.85 },
        ];
        store.create_from_active("Apex Linear".to_string());

        save_to_path(&path, &store).expect("save succeeds");
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.profiles.len(), 2);
        assert_eq!(loaded.active_index, 1);
        assert_eq!(loaded.active().name, "Apex Linear");
        assert_eq!(loaded.active().output_mode, OutputMode::NativePassThrough);
        assert_eq!(loaded.active().right_stick.deadzone.mode, DeadzoneMode::Axial);
        assert!((loaded.active().right_stick.deadzone.inner - 0.12).abs() < 1e-9);
        assert_eq!(loaded.active().right_stick.control_points.len(), 3);
    }

    #[test]
    fn corrupt_file_falls_back_to_default_store() {
        let path = temp_file("corrupt");
        fs::write(&path, "{ not valid json !!!").unwrap();

        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.profiles.len(), 1);
        assert_eq!(loaded.active_index, 0);
    }

    #[test]
    fn delete_keeps_at_least_one_profile_and_adjusts_active_index() {
        let mut store = ProfileStore::default();
        store.create_from_active("Second".to_string());
        store.create_from_active("Third".to_string());
        assert_eq!(store.active_index, 2);

        // Deleting index 0 shifts active_index from 2 -> 1
        assert!(store.delete(0));
        assert_eq!(store.active_index, 1);
        assert_eq!(store.active().name, "Third");

        assert!(store.delete(1));
        assert_eq!(store.profiles.len(), 1);
        assert_eq!(store.active_index, 0);

        // Cannot delete the final remaining profile
        assert!(!store.delete(0));
    }

    #[test]
    fn legacy_profile_json_without_gyro_deserializes_safely() {
        let mut store = ProfileStore::default();
        store.active_mut().name = "Legacy Apex".to_string();
        let mut val = serde_json::to_value(&store).unwrap();
        val["profiles"][0].as_object_mut().unwrap().remove("gyro");
        let path = temp_file("legacy_no_gyro");
        fs::write(&path, serde_json::to_string_pretty(&val).unwrap()).unwrap();

        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(loaded.active().name, "Legacy Apex");
        assert!(!loaded.active().gyro.enabled);
    }

    #[test]
    fn sanitizes_profile_names_and_caps_oversized_store() {
        let clean = sanitize_profile_name("  \u{0000}Apex\n\tRanked  ");
        assert_eq!(clean, "ApexRanked");
        let long = sanitize_profile_name(&"A".repeat(128));
        assert_eq!(long.chars().count(), MAX_PROFILE_NAME_LEN);

        let path = temp_file("oversized");
        let oversized = vec![b' '; (MAX_STORE_BYTES as usize) + 64];
        fs::write(&path, oversized).unwrap();
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(loaded.profiles.len(), 1);
    }

    #[test]
    fn filter_presets_support_create_rename_delete_and_persistence() {
        let mut store = ProfileStore::default();
        assert_eq!(store.filter_presets.len(), 18);
        assert_eq!(store.next_rcf_name(), "RCF-16");

        let new_id = store
            .create_filter_preset(
                String::new(),
                RcFilterConfig::default(),
                SnapbackFilterConfig::default(),
            )
            .expect("create succeeds");
        assert_eq!(store.filter_presets.last().unwrap().name, "RCF-16");

        store
            .rename_filter_preset(&new_id, "  My Beam RC \n".to_string())
            .expect("rename succeeds");
        assert_eq!(store.filter_presets.last().unwrap().name, "My Beam RC");

        let path = temp_file("rc_presets");
        save_to_path(&path, &store).unwrap();
        let reloaded = load_from_path(&path);
        let _ = fs::remove_file(&path);
        assert!(reloaded
            .filter_presets
            .iter()
            .any(|p| p.id == new_id && p.name == "My Beam RC"));

        let mut store2 = reloaded;
        store2.delete_filter_preset(&new_id).expect("delete succeeds");
        assert_eq!(store2.filter_presets.len(), 18);
    }

    #[test]
    fn save_to_path_atomically_overwrites_existing_store() {
        let path = temp_file("atomic_overwrite");
        let mut store = ProfileStore::default();
        save_to_path(&path, &store).unwrap();
        store.create_from_active("Second Profile".to_string());
        save_to_path(&path, &store).unwrap();
        let reloaded = load_from_path(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(reloaded.profiles.len(), 2);
        assert_eq!(reloaded.profiles[1].name, "Second Profile");
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn legacy_store_without_hardware_modules_defaults_cleanly_to_gulikit_low_latency() {
        let store = ProfileStore::default();
        let mut val = serde_json::to_value(&store).unwrap();
        val.as_object_mut().unwrap().remove("hardware_modules");

        let path = temp_file("legacy_hw_mods");
        fs::write(&path, serde_json::to_string_pretty(&val).unwrap()).unwrap();
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(
            loaded.hardware_modules.left.kind,
            crate::dsp::AnalogModuleKind::GulikitLinearTmr
        );
        assert_eq!(
            loaded.hardware_modules.right.kind,
            crate::dsp::AnalogModuleKind::GulikitLinearTmr
        );
        assert!(loaded.hardware_modules.low_latency_8k_16bit);
    }

    #[test]
    fn normalize_sanitizes_hardware_module_non_finite_values_and_round_trips() {
        let mut store = ProfileStore::default();
        store.hardware_modules.left =
            crate::dsp::AnalogModuleConfig::from_preset(crate::dsp::AnalogModuleKind::AlpsPotOri);
        store.hardware_modules.right = crate::dsp::AnalogModuleConfig::from_preset(
            crate::dsp::AnalogModuleKind::KsilverJs13ProPlus,
        );
        store.hardware_modules.right.linearity_bias = f64::NAN;
        store.normalize();
        assert!(store.hardware_modules.right.linearity_bias.is_finite());

        let path = temp_file("hw_mods_roundtrip");
        save_to_path(&path, &store).unwrap();
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(
            loaded.hardware_modules.left.kind,
            crate::dsp::AnalogModuleKind::AlpsPotOri
        );
        assert_eq!(
            loaded.hardware_modules.right.kind,
            crate::dsp::AnalogModuleKind::KsilverJs13ProPlus
        );
    }

    #[test]
    fn legacy_store_without_triggers_or_switches_defaults_to_opsi1_oem_presets() {
        let store = ProfileStore::default();
        let mut val = serde_json::to_value(&store).unwrap();
        val.as_object_mut().unwrap().remove("hardware_triggers");
        val.as_object_mut().unwrap().remove("hardware_switches");

        let path = temp_file("legacy_hw_trig_sw");
        fs::write(&path, serde_json::to_string_pretty(&val).unwrap()).unwrap();
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(
            loaded.hardware_triggers.left.kind,
            crate::triggers::TriggerModuleKind::OemPotTrigger
        );
        assert_eq!(
            loaded.hardware_triggers.right.kind,
            crate::triggers::TriggerModuleKind::OemPotTrigger
        );
        assert_eq!(
            loaded.hardware_switches.bumpers.kind,
            crate::bumpers::SwitchModuleKind::OemSiliconeMembrane
        );
        assert!(!loaded.hardware_switches.dpad_strict_4way);
        assert_eq!(loaded.hardware_switches.r3_press_guard_ms, 0.0);
    }

    #[test]
    fn normalize_sanitizes_hardware_triggers_and_switches_non_finite() {
        let mut store = ProfileStore::default();
        store.hardware_triggers.left.linearity_bias = f64::NAN;
        store.hardware_triggers.right.spray_hold_ms = 99.0;
        store.hardware_switches.face.chatter_guard_ms = f64::INFINITY;
        store.hardware_switches.r3_press_guard_ms = -5.0;
        store.hardware_switches.l3_press_guard_ms = 99.0;

        store.normalize();

        assert_eq!(store.hardware_triggers.left.linearity_bias, 0.0);
        assert_eq!(store.hardware_triggers.right.spray_hold_ms, 15.0);
        assert!(store.hardware_switches.face.chatter_guard_ms.is_finite());
        assert_eq!(store.hardware_switches.r3_press_guard_ms, 0.0);
        assert_eq!(store.hardware_switches.l3_press_guard_ms, 30.0);

        let path = temp_file("hw_trig_sw_roundtrip");
        save_to_path(&path, &store).unwrap();
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(loaded.hardware_triggers.right.spray_hold_ms, 15.0);
        assert_eq!(loaded.hardware_switches.l3_press_guard_ms, 30.0);
    }

    #[test]
    fn legacy_profile_without_bit_zones_deserializes_with_disabled_safe_defaults() {
        let store = ProfileStore::default();
        let mut val = serde_json::to_value(&store).unwrap();
        for p in val["profiles"].as_array_mut().unwrap() {
            p["left_stick"].as_object_mut().unwrap().remove("bit_zones");
            p["right_stick"].as_object_mut().unwrap().remove("bit_zones");
        }
        let path = temp_file("legacy_bit_zones");
        fs::write(&path, serde_json::to_string_pretty(&val).unwrap()).unwrap();
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);

        let rs_bz = &loaded.active().right_stick.bit_zones;
        assert!(!rs_bz.enabled);
        assert!(!rs_bz.combat_enabled);
        assert_eq!(
            rs_bz.combat_sources,
            crate::dsp::BitZoneInputMask {
                ads_l1: true,
                ads_l2: true,
                fire_r1: true,
                fire_r2: true,
            }
        );
    }

    #[test]
    fn bit_zones_round_trip_and_sanitize_degenerate_rings_and_nan() {
        let mut store = ProfileStore::default();
        {
            let bz = &mut store.active_mut().right_stick.bit_zones;
            bz.enabled = true;
            bz.combat_enabled = true;
            bz.combat_sources.ads_l1 = false;
            bz.combat_blend_ms = f64::INFINITY;
            bz.base.radial_enabled = true;
            bz.base.radial_count = 9;
            bz.base.blend_width = 5.0;
            bz.base.radial_zones = [
                crate::dsp::RadialBitZone { end_pct: 0.70, bits: Some(14) },
                crate::dsp::RadialBitZone { end_pct: f64::NAN, bits: Some(1) },
                crate::dsp::RadialBitZone { end_pct: 0.20, bits: Some(10) },
                crate::dsp::RadialBitZone { end_pct: 0.40, bits: Some(2) },
            ];
            bz.base.directional_enabled = true;
            bz.base.dir_bits[6] = Some(1);
            bz.base.straight_pct = 1.5;
        }
        store.normalize();

        let bz = &store.active().right_stick.bit_zones;
        assert_eq!(bz.base.radial_count, 4);
        assert_eq!(bz.base.blend_width, 0.10);
        assert_eq!(bz.combat_blend_ms, 20.0);
        assert_eq!(bz.base.straight_pct, 1.0);
        assert_eq!(bz.base.dir_bits[6], Some(2));
        let ends: Vec<f64> = bz.base.radial_zones.iter().map(|z| z.end_pct).collect();
        assert_eq!(ends, vec![0.20, 0.40, 0.70, 1.00]);
        assert!(bz.base.radial_zones.iter().all(|z| z.bits.unwrap_or(16) >= 2));

        let path = temp_file("bit_zones_roundtrip");
        save_to_path(&path, &store).unwrap();
        let loaded = load_from_path(&path);
        let _ = fs::remove_file(&path);
        let reloaded_bz = &loaded.active().right_stick.bit_zones;
        assert!(reloaded_bz.enabled && reloaded_bz.combat_enabled);
        assert!(!reloaded_bz.combat_sources.ads_l1);
        assert!(reloaded_bz.combat_sources.fire_r1);
    }
}
