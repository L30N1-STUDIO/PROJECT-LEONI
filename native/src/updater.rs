use crate::core::LeoniPaths;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const DEFAULT_UPDATE_REPO: &str = "L30N1-STUDIO/PROJECT-LEONI";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub release_name: String,
    pub published_at: String,
    pub release_notes: String,
    pub html_url: String,
    pub asset_name: String,
    pub download_url: String,
    pub asset_size: u64,
    pub update_available: bool,
    pub repo: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInstallResult {
    pub ok: bool,
    pub installer_path: String,
    pub message: String,
    pub launched: bool,
    pub should_exit: bool,
}

/// Validates and normalizes an `owner/repo` GitHub slug.
pub fn normalize_repo(raw: &str) -> String {
    let trimmed = raw
        .trim()
        .trim_start_matches("https://github.com/")
        .trim_start_matches("http://github.com/")
        .trim_end_matches(".git")
        .trim_matches('/');
    if let Some((owner, repo)) = trimmed.split_once('/') {
        let valid_part = |s: &str| {
            !s.is_empty()
                && s.len() <= 100
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        };
        if !repo.contains('/') && valid_part(owner) && valid_part(repo) {
            return format!("{owner}/{repo}");
        }
    }
    DEFAULT_UPDATE_REPO.to_string()
}

/// Parses a semantic version tag such as `"v4.0.0"`, `"4.1.2"`, or `"v4.1.0-rc1"`
/// into `((major, minor, patch), is_prerelease)`.
pub fn parse_semver(raw: &str) -> Option<((u64, u64, u64), bool)> {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = match clean.split_once('-') {
        Some((c, p)) => (c, !p.is_empty()),
        None => (clean, false),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some(((major, minor, patch), pre))
}

/// Returns true when `latest` is strictly newer than `current`.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let Some((cur_v, cur_pre)) = parse_semver(current) else {
        return false;
    };
    let Some((lat_v, lat_pre)) = parse_semver(latest) else {
        return false;
    };
    if lat_v != cur_v {
        lat_v > cur_v
    } else {
        // Stable release (pre == false) beats prerelease of the same version.
        cur_pre && !lat_pre
    }
}

fn is_allowed_download_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://github.com/")
        || lower.starts_with("https://objects.githubusercontent.com/")
        || lower.starts_with("https://release-assets.githubusercontent.com/")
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

fn pick_best_asset(assets: &[Value]) -> (String, String, u64) {
    let mut best: Option<(u8, String, String, u64)> = None;
    for a in assets {
        let name = a.get("name").and_then(Value::as_str).unwrap_or("");
        let url = a
            .get("browser_download_url")
            .and_then(Value::as_str)
            .unwrap_or("");
        let size = a.get("size").and_then(Value::as_u64).unwrap_or(0);
        if name.is_empty() || url.is_empty() || !is_allowed_download_url(url) {
            continue;
        }
        let low = name.to_ascii_lowercase();
        let rank = if low.ends_with(".exe") && low.contains("setup") {
            0
        } else if low.ends_with(".exe") {
            1
        } else if low.ends_with(".zip") {
            2
        } else {
            continue;
        };
        if best.as_ref().is_none_or(|b| rank < b.0) {
            best = Some((rank, name.to_string(), url.to_string(), size));
        }
    }
    best.map(|(_, n, u, s)| (n, u, s))
        .unwrap_or_else(|| (String::new(), String::new(), 0))
}

fn fetch_github_release_json(repo: &str) -> Result<Value, String> {
    let latest_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let list_url = format!("https://api.github.com/repos/{repo}/releases?per_page=1");
    let script = r#"
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13
$headers = @{
  'User-Agent' = 'PROJECT-LEONI-Launcher/4.0.3'
  'Accept' = 'application/vnd.github+json'
}
try {
  $resp = Invoke-WebRequest -Uri $env:LEONI_UPD_LATEST -Headers $headers -TimeoutSec 12 -UseBasicParsing
  [Console]::Out.Write($resp.Content)
} catch {
  $resp = Invoke-WebRequest -Uri $env:LEONI_UPD_LIST -Headers $headers -TimeoutSec 12 -UseBasicParsing
  [Console]::Out.Write($resp.Content)
}
"#;
    let mut cmd = Command::new(powershell_exe());
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("LEONI_UPD_LATEST", &latest_url)
        .env("LEONI_UPD_LIST", &list_url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to invoke Windows HTTP client: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Could not reach GitHub Releases. Check your internet connection.".to_string()
        } else {
            format!("GitHub update check failed: {stderr}")
        });
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let parsed: Value = serde_json::from_str(&body)
        .map_err(|e| format!("Invalid GitHub Releases JSON response: {e}"))?;
    if let Some(arr) = parsed.as_array() {
        arr.first()
            .cloned()
            .ok_or_else(|| format!("No published releases found on github.com/{repo}."))
    } else {
        Ok(parsed)
    }
}

pub fn check_for_updates(raw_repo: &str) -> Result<UpdateCheckResult, String> {
    let repo = normalize_repo(raw_repo);
    let rel = fetch_github_release_json(&repo)?;

    let tag_name = rel
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if tag_name.is_empty() {
        return Err(format!("Latest GitHub release on {repo} has no tag_name."));
    }
    let latest_version = tag_name.trim_start_matches(['v', 'V']).to_string();
    let release_name = rel
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(&tag_name)
        .trim()
        .to_string();
    let published_at = rel
        .get("published_at")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let raw_notes = rel.get("body").and_then(Value::as_str).unwrap_or("").trim();
    let release_notes = if raw_notes.chars().count() > 1200 {
        let truncated: String = raw_notes.chars().take(1200).collect();
        format!("{truncated}...")
    } else {
        raw_notes.to_string()
    };
    let html_url = rel
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|u| u.starts_with("https://github.com/"))
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("https://github.com/{repo}/releases"));

    let assets = rel
        .get("assets")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let (asset_name, download_url, asset_size) = pick_best_asset(assets);
    let update_available = is_newer_version(CURRENT_VERSION, &latest_version);

    Ok(UpdateCheckResult {
        current_version: CURRENT_VERSION.to_string(),
        latest_version,
        tag_name,
        release_name,
        published_at,
        release_notes,
        html_url,
        asset_name,
        download_url,
        asset_size,
        update_available,
        repo,
    })
}

fn sanitize_filename(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("PROJECT-LEONI-Update.exe");
    let cleaned: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if cleaned.is_empty() {
        "PROJECT-LEONI-Update.exe".to_string()
    } else {
        cleaned
    }
}

pub fn download_and_install_update(
    download_url: &str,
    asset_name: &str,
    expected_size: u64,
    paths: &LeoniPaths,
    dry_run: bool,
) -> Result<UpdateInstallResult, String> {
    if !is_allowed_download_url(download_url) {
        return Err("Refused to download update from an untrusted URL.".to_string());
    }
    let safe_name = sanitize_filename(asset_name);
    let staging_dir = std::env::temp_dir().join("PROJECT-LEONI-Updates");
    fs::create_dir_all(&staging_dir)
        .map_err(|e| format!("Failed to prepare update staging directory: {e}"))?;
    let dest = staging_dir.join(&safe_name);

    if dry_run {
        return Ok(UpdateInstallResult {
            ok: true,
            installer_path: dest.to_string_lossy().into_owned(),
            message: format!("Dry-run mode: skipped downloading {safe_name}."),
            launched: false,
            should_exit: false,
        });
    }

    let dl_script = r#"
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13
$headers = @{ 'User-Agent' = 'PROJECT-LEONI-Launcher/4.0.3' }
Invoke-WebRequest -Uri $env:LEONI_UPD_URL -OutFile $env:LEONI_UPD_DEST -Headers $headers -TimeoutSec 300 -UseBasicParsing
"#;
    let mut cmd = Command::new(powershell_exe());
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", dl_script])
        .env("LEONI_UPD_URL", download_url)
        .env("LEONI_UPD_DEST", &dest)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to download update package: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let _ = fs::remove_file(&dest);
        return Err(if stderr.is_empty() {
            "Update download failed.".to_string()
        } else {
            format!("Update download failed: {stderr}")
        });
    }

    let meta = fs::metadata(&dest)
        .map_err(|e| format!("Downloaded update file is unreadable: {e}"))?;
    if meta.len() == 0 || (expected_size > 0 && meta.len() != expected_size) {
        let actual = meta.len();
        let _ = fs::remove_file(&dest);
        return Err(format!(
            "Downloaded file size mismatch (expected {expected_size} bytes, got {actual} bytes)."
        ));
    }

    let lower = safe_name.to_ascii_lowercase();
    if lower.ends_with(".exe") {
        // Inno Setup 6 unattended update into the current LEONI directory.
        let dir_arg = format!("/DIR={}", paths.root_dir.to_string_lossy());
        Command::new(&dest)
            .args([
                "/SILENT",
                "/CLOSEAPPLICATIONS",
                "/RESTARTAPPLICATIONS",
                "/NORESTART",
                &dir_arg,
            ])
            .spawn()
            .map_err(|e| format!("Failed to launch update installer: {e}"))?;
        Ok(UpdateInstallResult {
            ok: true,
            installer_path: dest.to_string_lossy().into_owned(),
            message: format!(
                "Update installer ({safe_name}) launched. Closing launcher to apply update..."
            ),
            launched: true,
            should_exit: true,
        })
    } else if lower.ends_with(".zip") {
        // Detached PowerShell helper waits briefly, extracts ZIP over root_dir, and relaunches LEONI.exe.
        let apply_script = staging_dir.join("apply-zip-update.ps1");
        let helper = r#"
param([string]$ZipPath, [string]$TargetDir, [string]$RelaunchExe)
Start-Sleep -Seconds 2
$stage = Join-Path ([System.IO.Path]::GetTempPath()) "PROJECT-LEONI-ZipStage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
Expand-Archive -Path $ZipPath -DestinationPath $stage -Force
Copy-Item -Path (Join-Path $stage "*") -Destination $TargetDir -Recurse -Force
if (Test-Path $RelaunchExe) { Start-Process -FilePath $RelaunchExe }
"#;
        fs::write(&apply_script, helper)
            .map_err(|e| format!("Failed to write ZIP update helper: {e}"))?;
        let mut proc = Command::new(powershell_exe());
        proc.args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &apply_script.to_string_lossy(),
            "-ZipPath",
            &dest.to_string_lossy(),
            "-TargetDir",
            &paths.root_dir.to_string_lossy(),
            "-RelaunchExe",
            &paths.launcher_exe().to_string_lossy(),
        ]);
        #[cfg(windows)]
        proc.creation_flags(CREATE_NO_WINDOW);
        proc.spawn()
            .map_err(|e| format!("Failed to launch ZIP update helper: {e}"))?;
        Ok(UpdateInstallResult {
            ok: true,
            installer_path: dest.to_string_lossy().into_owned(),
            message: format!("Applying {safe_name}. Closing launcher to finish update..."),
            launched: true,
            should_exit: true,
        })
    } else {
        Err(format!("Unsupported update package format: {safe_name}"))
    }
}

pub fn open_url_in_browser(url: &str) -> Result<(), String> {
    if !url.starts_with("https://github.com/") {
        return Err("Refused to open non-GitHub URL.".to_string());
    }
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_and_repo_normalization_work_strictly() {
        assert!(is_newer_version("4.0.0", "4.0.1"));
        assert!(is_newer_version("4.0.1", "4.0.2"));
        assert!(is_newer_version("4.0.2", "4.0.3"));
        assert!(is_newer_version("4.0.0", "v4.1.0"));
        assert!(is_newer_version("3.7.1", "v4.0.0"));
        assert!(is_newer_version("4.0.0-beta.1", "4.0.0"));
        assert!(!is_newer_version("4.0.0", "4.0.0"));
        assert!(!is_newer_version("4.0.0", "v3.7.1"));
        assert!(!is_newer_version("4.0.0", "4.0.0-beta.1"));

        assert_eq!(
            normalize_repo("https://github.com/L30N1-STUDIO/PROJECT-LEONI.git"),
            "L30N1-STUDIO/PROJECT-LEONI"
        );
        assert_eq!(normalize_repo("invalid repo / bad / url"), DEFAULT_UPDATE_REPO);
        assert!(is_allowed_download_url(
            "https://github.com/L30N1-STUDIO/PROJECT-LEONI/releases/download/v4.1.0/PROJECT-LEONI-v4.1.0-Setup.exe"
        ));
        assert!(!is_allowed_download_url("http://evil.example.com/setup.exe"));
    }
}
