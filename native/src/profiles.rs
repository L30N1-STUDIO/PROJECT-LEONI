use crate::core::{LeoniConfig, LeoniPaths};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedProfileFile {
    pub id: String,
    pub name: String,
    pub saved_at: String,
    pub saved_epoch: u64,
    pub config: LeoniConfig,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileEntry {
    pub id: String,
    pub name: String,
    pub saved_at: String,
    pub saved_epoch: u64,
    pub summary: String,
    pub active: bool,
}

pub fn profiles_dir(paths: &LeoniPaths) -> PathBuf {
    paths.leoni_home.join("profiles")
}

pub fn slugify_profile_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Enter a profile name first.".to_string());
    }
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in trimmed.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
        if slug.len() >= 48 {
            break;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        return Err("Profile name must contain letters or numbers.".to_string());
    }
    Ok(slug)
}

pub fn validate_profile_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || id.len() > 48
        || id.starts_with('-')
        || id.ends_with('-')
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err("Invalid profile identifier.".to_string());
    }
    Ok(())
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn format_timestamp_utc(secs: u64) -> String {
    // Civil date from Unix days (Howard Hinnant algorithm) to avoid adding chrono.
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02} {hour:02}:{min:02} UTC")
}

/// Strips machine-local file paths and updater flags so comparing two configs reflects only
/// gameplay, display, RT, frame-gen, engine, audio, and controller settings.
fn settings_fingerprint(cfg: &LeoniConfig) -> String {
    let mut c = cfg.clone();
    c.game_exe.clear();
    c.anr_dir.clear();
    c.fsr_dir.clear();
    c.dlss_dir.clear();
    c.xess_dir.clear();
    c.mods_dir.clear();
    c.auto_check_updates = false;
    c.auto_update = false;
    c.update_repo.clear();
    serde_json::to_string(&c).unwrap_or_default()
}

pub fn summarize_profile_config(cfg: &LeoniConfig) -> String {
    let console = match cfg.console.as_str() {
        "ps5-pro" => "PS5 Pro",
        "series-s" => "Series S",
        _ => "Series X",
    };

    let scale = match cfg.upscaler.as_str() {
        "off" => format!("{} Native", cfg.scaling_mode),
        "fsr" => {
            let mode = match cfg.upscaler_mode.as_str() {
                "native" => "Native AA",
                "ultra_quality" => "Ultra Quality",
                "quality" => "Quality",
                "balanced" => "Balanced",
                "performance" => "Performance",
                "ultra_performance" => "Ultra Perf",
                other => other,
            };
            format!("FSR {} {}", cfg.fsr_version, mode)
        }
        "dlss" => format!("DLSS {}", cfg.upscaler_mode),
        "xess" => format!("XeSS {}", cfg.upscaler_mode),
        "nis" => "NIS".to_string(),
        other => other.to_uppercase(),
    };

    let rt = match cfg.rt_mode.as_str() {
        "off" => "RT Off",
        "no_shadows" => "RT No Shadows",
        "gi_only" => "RT GI Only",
        _ => "Full RT",
    };

    let fg = match cfg.frame_gen_mode.as_str() {
        "anr" => format!("ANR {}X", cfg.fg_multiplier),
        "fsr" => "FSR FG 2X".to_string(),
        "dlss" => format!("DLSS FG {}X", cfg.fg_multiplier),
        "xess" => format!("XeSS FG {}X", cfg.fg_multiplier),
        _ => {
            if cfg.antilag2 {
                "FG Off · Anti-Lag 2".to_string()
            } else {
                "FG Off".to_string()
            }
        }
    };

    let mut parts = vec![
        console.to_string(),
        cfg.resolution.clone(),
        scale,
        rt.to_string(),
        fg,
    ];

    if cfg.graphics_preset != "default" {
        let gfx = match cfg.graphics_preset.as_str() {
            "low" => "Low",
            "medium" => "Medium",
            "high" => "High",
            "ultra" => "Ultra",
            "default_lod" => "Default LOD",
            "cpu_boost" => "CPU Boost",
            other => other,
        };
        parts.push(gfx.to_string());
    }

    if cfg.adaptive_city_cull_mode != "off" {
        let acc = match cfg.adaptive_city_cull_mode.as_str() {
            "subtle" => "ACC Subtle",
            "balanced" => "ACC Balanced",
            "aggressive" => "ACC Aggressive",
            _ => "ACC On",
        };
        parts.push(acc.to_string());
    }

    if cfg.rt_denoise != "off" {
        let rtd = match cfg.rt_denoise.as_str() {
            "subtle" => "RT Denoise Subtle",
            "balanced" => "RT Denoise Balanced",
            "strong" => "RT Denoise Strong",
            _ => "RT Denoise On",
        };
        parts.push(rtd.to_string());
    }

    parts.join(" · ")
}

pub fn list_profiles(current_cfg: &LeoniConfig, paths: &LeoniPaths) -> Vec<ProfileEntry> {
    let dir = profiles_dir(paths);
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let current_fp = settings_fingerprint(current_cfg);
    let mut entries = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(mut saved) = serde_json::from_str::<SavedProfileFile>(&text) else {
            continue;
        };
        if validate_profile_id(&saved.id).is_err() {
            continue;
        }
        saved.config = saved.config.normalize(paths);
        let active = settings_fingerprint(&saved.config) == current_fp;
        entries.push(ProfileEntry {
            id: saved.id,
            name: saved.name,
            saved_at: saved.saved_at,
            saved_epoch: saved.saved_epoch,
            summary: summarize_profile_config(&saved.config),
            active,
        });
    }
    entries.sort_by(|a, b| {
        b.saved_epoch
            .cmp(&a.saved_epoch)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

pub fn save_profile(
    name: &str,
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
) -> Result<(ProfileEntry, Vec<ProfileEntry>), String> {
    let display_name = name.trim();
    if display_name.chars().count() > 48 {
        return Err("Profile name must be 48 characters or fewer.".to_string());
    }
    let id = slugify_profile_name(display_name)?;
    validate_profile_id(&id)?;

    let dir = profiles_dir(paths);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create profiles directory: {e}"))?;

    let clean = cfg.clone().normalize(paths);

    let now = current_unix_secs();
    let file = SavedProfileFile {
        id: id.clone(),
        name: display_name.to_string(),
        saved_at: format_timestamp_utc(now),
        saved_epoch: now,
        config: clean.clone(),
    };

    let target = dir.join(format!("{id}.json"));
    let json = serde_json::to_string_pretty(&file)
        .map_err(|e| format!("Failed to serialize profile: {e}"))?;
    fs::write(&target, json).map_err(|e| format!("Failed to write profile file: {e}"))?;

    let entry = ProfileEntry {
        id: file.id,
        name: file.name,
        saved_at: file.saved_at,
        saved_epoch: file.saved_epoch,
        summary: summarize_profile_config(&clean),
        active: true,
    };
    let all = list_profiles(&clean, paths);
    Ok((entry, all))
}

pub fn load_profile(
    id: &str,
    current_cfg: &LeoniConfig,
    paths: &LeoniPaths,
) -> Result<(String, LeoniConfig), String> {
    validate_profile_id(id)?;
    let target = profiles_dir(paths).join(format!("{id}.json"));
    let text = fs::read_to_string(&target)
        .map_err(|_| format!("Saved profile '{id}' was not found."))?;
    let saved: SavedProfileFile = serde_json::from_str(&text)
        .map_err(|e| format!("Saved profile '{id}' is corrupted: {e}"))?;

    let mut loaded = saved.config;
    // Preserve machine-local paths and auto-updater preferences from the current setup.
    loaded.game_exe = current_cfg.game_exe.clone();
    loaded.anr_dir = current_cfg.anr_dir.clone();
    loaded.fsr_dir = current_cfg.fsr_dir.clone();
    loaded.dlss_dir = current_cfg.dlss_dir.clone();
    loaded.xess_dir = current_cfg.xess_dir.clone();
    loaded.mods_dir = current_cfg.mods_dir.clone();
    loaded.auto_check_updates = current_cfg.auto_check_updates;
    loaded.auto_update = current_cfg.auto_update;
    loaded.update_repo = current_cfg.update_repo.clone();
    let loaded = loaded.normalize(paths);

    Ok((saved.name, loaded))
}

pub fn delete_profile(
    id: &str,
    current_cfg: &LeoniConfig,
    paths: &LeoniPaths,
) -> Result<Vec<ProfileEntry>, String> {
    validate_profile_id(id)?;
    let target = profiles_dir(paths).join(format!("{id}.json"));
    if target.is_file() {
        fs::remove_file(&target)
            .map_err(|e| format!("Failed to remove profile '{id}': {e}"))?;
    }
    Ok(list_profiles(current_cfg, paths))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_paths(tag: &str) -> LeoniPaths {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("leoni-prof-{tag}-{nanos}"));
        fs::create_dir_all(&root).unwrap();
        let mut paths = LeoniPaths::from_root(root.clone());
        paths.leoni_home = root.join("home");
        paths.data_dir = paths.leoni_home.join("data");
        paths
    }

    #[test]
    fn slugify_and_validate_reject_traversal_and_empty() {
        assert_eq!(slugify_profile_name("Sweet Spot 1080p!").unwrap(), "sweet-spot-1080p");
        assert_eq!(slugify_profile_name("  60 FPS   Native  ").unwrap(), "60-fps-native");
        assert!(slugify_profile_name("   ").is_err());
        assert!(slugify_profile_name("!!!").is_err());
        assert!(validate_profile_id("sweet-spot-1080p").is_ok());
        assert!(validate_profile_id("../escape").is_err());
        assert!(validate_profile_id("a/b").is_err());
        assert!(validate_profile_id("a\\b").is_err());
        assert!(validate_profile_id("-leading").is_err());
    }

    #[test]
    fn save_load_list_and_delete_preserve_local_paths() {
        let paths = test_paths("roundtrip");
        let mut cfg_a = LeoniConfig::defaults(&paths);
        cfg_a.game_exe = r"C:\Games\Original\game.exe".to_string();
        cfg_a.console = "series-x".to_string();
        cfg_a.upscaler = "fsr".to_string();
        cfg_a.upscaler_mode = "native".to_string();
        cfg_a.frame_gen_mode = "anr".to_string();
        cfg_a.fg_multiplier = 2;
        cfg_a.adaptive_city_cull_mode = "aggressive".to_string();

        let (entry, listed) = save_profile("Sweet Spot", &cfg_a, &paths).unwrap();
        assert_eq!(entry.id, "sweet-spot");
        assert!(entry.active);
        assert!(entry.summary.contains("Series X"));
        assert!(entry.summary.contains("ANR 2X"));
        assert_eq!(listed.len(), 1);
        assert!(listed[0].active);

        let mut cfg_b = LeoniConfig::defaults(&paths);
        cfg_b.game_exe = r"D:\Moved\game.exe".to_string();
        cfg_b.console = "series-s".to_string();
        cfg_b.graphics_preset = "low".to_string();
        cfg_b.frame_gen_mode = "off".to_string();
        cfg_b.antilag2 = true;
        save_profile("60 FPS Test", &cfg_b, &paths).unwrap();

        let after_b = list_profiles(&cfg_b, &paths);
        assert_eq!(after_b.len(), 2);
        assert!(after_b.iter().any(|p| p.id == "60-fps-test" && p.active));
        assert!(after_b.iter().any(|p| p.id == "sweet-spot" && !p.active));

        // Load profile A onto machine B -> settings switch to A, but game_exe stays D:\Moved\game.exe.
        let (loaded_name, loaded_cfg) = load_profile("sweet-spot", &cfg_b, &paths).unwrap();
        assert_eq!(loaded_name, "Sweet Spot");
        assert_eq!(loaded_cfg.console, "series-x");
        assert_eq!(loaded_cfg.frame_gen_mode, "anr");
        assert_eq!(loaded_cfg.game_exe, r"D:\Moved\game.exe");

        let remaining = delete_profile("60-fps-test", &loaded_cfg, &paths).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, "sweet-spot");
        assert!(remaining[0].active);

        let _ = fs::remove_dir_all(&paths.root_dir);
    }
}
