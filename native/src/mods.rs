use crate::core::{LeoniConfig, LeoniPaths};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const ASI_HOSTS: &[&str] = &["vicehook.dll"];

#[derive(Debug, Clone, Serialize)]
pub struct ModEntry {
    pub id: String,
    pub name: String,
    pub file_name: String,
    pub kind: String,      // "asi" | "dll" | "host"
    pub enabled: bool,
    pub size_bytes: u64,
    pub path: String,
    pub source: String,    // "mods" | "bin/mods"
    pub has_config: bool,
    pub managed_by_host: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModListResponse {
    pub mods_dir: String,
    pub bin_mods_dir: String,
    pub mods_enabled: bool,
    pub active_count: usize,
    pub total_count: usize,
    pub has_asi_host: bool,
    pub mods: Vec<ModEntry>,
}

pub fn resolve_mods_dir(cfg: &LeoniConfig, paths: &LeoniPaths) -> PathBuf {
    let trimmed = cfg.mods_dir.trim();
    if trimmed.is_empty() {
        paths.default_mods_dir.clone()
    } else {
        PathBuf::from(trimmed)
    }
}

fn classify_mod_filename(file_name: &str) -> Option<(String, bool, String)> {
    let lower = file_name.to_ascii_lowercase();
    if let Some(base) = lower.strip_suffix(".disabled") {
        if base.ends_with(".asi") {
            let stem = &file_name[..file_name.len() - ".asi.disabled".len()];
            return Some((stem.to_string(), false, "asi".to_string()));
        }
        if base.ends_with(".dll") {
            let stem = &file_name[..file_name.len() - ".dll.disabled".len()];
            let kind = if ASI_HOSTS.contains(&base) { "host" } else { "dll" };
            return Some((stem.to_string(), false, kind.to_string()));
        }
        return None;
    }
    if lower.ends_with(".asi") {
        let stem = &file_name[..file_name.len() - 4];
        return Some((stem.to_string(), true, "asi".to_string()));
    }
    if lower.ends_with(".dll") {
        let stem = &file_name[..file_name.len() - 4];
        let kind = if ASI_HOSTS.contains(&lower.as_str()) { "host" } else { "dll" };
        return Some((stem.to_string(), true, kind.to_string()));
    }
    None
}

fn has_companion_config(dir: &Path, stem: &str) -> bool {
    for ext in ["ini", "json", "toml", "cfg"] {
        if dir.join(format!("{stem}.{ext}")).is_file() {
            return true;
        }
    }
    false
}

fn scan_dir(dir: &Path, source: &str, seen_keys: &mut HashSet<String>) -> Vec<ModEntry> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    paths.sort();

    let mut entries = Vec::new();
    for path in paths {
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some((stem, enabled, kind)) = classify_mod_filename(file_name) else {
            continue;
        };
        let dedup_key = file_name
            .to_ascii_lowercase()
            .trim_end_matches(".disabled")
            .to_string();
        if !seen_keys.insert(dedup_key) {
            continue;
        }
        let size_bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let has_config = has_companion_config(dir, &stem);
        entries.push(ModEntry {
            id: path.to_string_lossy().into_owned(),
            name: stem,
            file_name: file_name.to_string(),
            kind,
            enabled,
            size_bytes,
            path: path.to_string_lossy().into_owned(),
            source: source.to_string(),
            has_config,
            managed_by_host: false,
        });
    }
    let has_active_host = entries.iter().any(|e| e.kind == "host" && e.enabled);
    if has_active_host {
        for e in &mut entries {
            if e.kind == "asi" && e.enabled {
                e.managed_by_host = true;
            }
        }
    }
    entries
}

pub fn list_mods(cfg: &LeoniConfig, paths: &LeoniPaths) -> ModListResponse {
    let primary = resolve_mods_dir(cfg, paths);
    let bin_mods = paths.bin_dir.join("mods");
    let mut seen = HashSet::new();

    let mut mods = scan_dir(&primary, "mods", &mut seen);
    if !paths_equal_ci(&primary, &bin_mods) {
        mods.extend(scan_dir(&bin_mods, "bin/mods", &mut seen));
    }
    mods.sort_by(|a, b| {
        let rank = |k: &str| match k {
            "host" => 0,
            "asi" => 1,
            _ => 2,
        };
        rank(&a.kind)
            .cmp(&rank(&b.kind))
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });

    let active_count = mods.iter().filter(|m| m.enabled).count();
    let total_count = mods.len();
    let has_asi_host = mods.iter().any(|m| m.kind == "host" && m.enabled);

    ModListResponse {
        mods_dir: primary.to_string_lossy().into_owned(),
        bin_mods_dir: bin_mods.to_string_lossy().into_owned(),
        mods_enabled: !cfg.disable_native_mods,
        active_count,
        total_count,
        has_asi_host,
        mods,
    }
}

fn paths_equal_ci(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .eq_ignore_ascii_case(b.to_string_lossy().trim_end_matches(['\\', '/']))
}

fn is_inside_allowed_mod_dirs(target: &Path, cfg: &LeoniConfig, paths: &LeoniPaths) -> bool {
    let Some(parent) = target.parent() else {
        return false;
    };
    let primary = resolve_mods_dir(cfg, paths);
    let bin_mods = paths.bin_dir.join("mods");
    paths_equal_ci(parent, &primary) || paths_equal_ci(parent, &bin_mods)
}

pub fn toggle_mod(
    mod_path: &str,
    enable: bool,
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
) -> Result<ModListResponse, String> {
    let target = PathBuf::from(mod_path);
    if !is_inside_allowed_mod_dirs(&target, cfg, paths) {
        return Err("Refused to modify file outside the configured mods folder.".to_string());
    }
    if !target.is_file() {
        return Err("Mod file no longer exists on disk.".to_string());
    }
    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid mod filename.".to_string())?;
    let (_, cur_enabled, _) = classify_mod_filename(file_name)
        .ok_or_else(|| "File is not a supported .dll or .asi mod.".to_string())?;

    if cur_enabled == enable {
        return Ok(list_mods(cfg, paths));
    }

    let next_name = if enable {
        file_name
            .strip_suffix(".disabled")
            .or_else(|| file_name.strip_suffix(".DISABLED"))
            .unwrap_or(file_name)
            .to_string()
    } else {
        format!("{file_name}.disabled")
    };
    let next_path = target.with_file_name(&next_name);
    if next_path.exists() {
        return Err(format!("A file named {next_name} already exists in this folder."));
    }
    fs::rename(&target, &next_path)
        .map_err(|e| format!("Failed to rename mod file (is the game still running?): {e}"))?;
    Ok(list_mods(cfg, paths))
}

pub fn remove_mod(
    mod_path: &str,
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
) -> Result<ModListResponse, String> {
    let target = PathBuf::from(mod_path);
    if !is_inside_allowed_mod_dirs(&target, cfg, paths) {
        return Err("Refused to delete file outside the configured mods folder.".to_string());
    }
    if !target.is_file() {
        return Ok(list_mods(cfg, paths));
    }
    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid mod filename.".to_string())?;
    if classify_mod_filename(file_name).is_none() {
        return Err("Refused to remove non-mod file.".to_string());
    }
    fs::remove_file(&target)
        .map_err(|e| format!("Failed to remove mod file (is the game still running?): {e}"))?;
    Ok(list_mods(cfg, paths))
}

fn powershell_exe() -> PathBuf {
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let candidate = Path::new(&sys_root)
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    if candidate.is_file() {
        candidate
    } else {
        PathBuf::from("powershell.exe")
    }
}

/// Copies a `.dll` or `.asi` file (or extracts a `.zip` mod bundle) into `mods_dir`.
pub fn install_mod_files(
    source_paths: &[PathBuf],
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
) -> Result<(usize, ModListResponse), String> {
    let dest_dir = resolve_mods_dir(cfg, paths);
    fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("Failed to create mods directory {}: {e}", dest_dir.display()))?;

    let mut installed = 0usize;
    for src in source_paths {
        if !src.is_file() {
            continue;
        }
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "dll" || ext == "asi" {
            let Some(name) = src.file_name() else {
                continue;
            };
            let dst = dest_dir.join(name);
            if !paths_equal_ci(src, &dst) {
                fs::copy(src, &dst)
                    .map_err(|e| format!("Failed to copy {}: {e}", src.display()))?;
            }
            installed += 1;
        } else if ext == "zip" {
            installed += extract_mod_zip(src, &dest_dir)?;
        }
    }

    if installed == 0 {
        return Err("No .dll or .asi mod files were found in the selected item(s).".to_string());
    }
    Ok((installed, list_mods(cfg, paths)))
}

fn extract_mod_zip(zip_path: &Path, dest_dir: &Path) -> Result<usize, String> {
    let stage = std::env::temp_dir().join(format!(
        "leoni-mod-extract-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage)
        .map_err(|e| format!("Failed to create temporary extract folder: {e}"))?;

    let script = r#"
$ErrorActionPreference = 'Stop'
Expand-Archive -LiteralPath $env:LEONI_MOD_ZIP -DestinationPath $env:LEONI_MOD_STAGE -Force
"#;
    let mut cmd = Command::new(powershell_exe());
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("LEONI_MOD_ZIP", zip_path)
        .env("LEONI_MOD_STAGE", &stage);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to extract mod archive: {e}"))?;
    if !out.status.success() {
        let _ = fs::remove_dir_all(&stage);
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("ZIP extraction failed: {stderr}"));
    }

    let mut count = 0usize;
    let mut stack = vec![stage.clone()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let keep = matches!(ext.as_str(), "dll" | "asi" | "ini" | "json" | "toml" | "cfg");
            if !keep {
                continue;
            }
            if let Some(fname) = p.file_name() {
                let dst = dest_dir.join(fname);
                fs::copy(&p, &dst)
                    .map_err(|e| format!("Failed to install extracted file {}: {e}", p.display()))?;
                if ext == "dll" || ext == "asi" {
                    count += 1;
                }
            }
        }
    }
    let _ = fs::remove_dir_all(&stage);
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_scanner_toggles_and_detects_vicehook_asi_host() {
        let td = std::env::temp_dir().join(format!("leoni-mods-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&td);
        let paths = LeoniPaths::from_root(td.clone());
        let mut cfg = LeoniConfig::defaults(&paths);
        let mods_dir = td.join("mods");
        fs::create_dir_all(&mods_dir).unwrap();
        cfg.mods_dir = mods_dir.to_string_lossy().into_owned();

        fs::write(mods_dir.join("ViceHook.dll"), b"host").unwrap();
        fs::write(mods_dir.join("Trainer.asi"), b"asi").unwrap();
        fs::write(mods_dir.join("Trainer.ini"), b"[cfg]").unwrap();
        fs::write(mods_dir.join("Paused.dll.disabled"), b"off").unwrap();

        let res = list_mods(&cfg, &paths);
        assert_eq!(res.total_count, 3);
        assert_eq!(res.active_count, 2);
        assert!(res.has_asi_host);
        let trainer = res.mods.iter().find(|m| m.name == "Trainer").unwrap();
        assert!(trainer.enabled);
        assert!(trainer.has_config);
        assert!(trainer.managed_by_host);

        // Disable Trainer.asi -> Trainer.asi.disabled
        let after_off = toggle_mod(&trainer.path, false, &cfg, &paths).unwrap();
        assert_eq!(after_off.active_count, 1);
        let disabled = after_off.mods.iter().find(|m| m.name == "Trainer").unwrap();
        assert!(!disabled.enabled);
        assert!(disabled.file_name.ends_with(".disabled"));

        // Re-enable -> Trainer.asi
        let after_on = toggle_mod(&disabled.path, true, &cfg, &paths).unwrap();
        assert_eq!(after_on.active_count, 2);

        // Remove Paused.dll.disabled
        let paused = after_on.mods.iter().find(|m| m.name == "Paused").unwrap();
        let after_rm = remove_mod(&paused.path, &cfg, &paths).unwrap();
        assert_eq!(after_rm.total_count, 2);

        let _ = fs::remove_dir_all(&td);
    }
}
