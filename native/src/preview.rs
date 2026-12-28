use crate::core::{self, LeoniConfig, LeoniPaths};
use crate::hardware::{self, HardwareProfile};
use crate::runner::{EventSink, ProcessManager, UiEvent};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

pub const HTML: &[u8] = include_bytes!("../ui/index.html");
pub const CSS: &[u8] = include_bytes!("../ui/styles.css");
pub const JS: &[u8] = include_bytes!("../ui/app.js");
pub const LOGO_SVG: &[u8] = include_bytes!("../../assets/leoni-logo.svg");
pub const HERO_SVG: &[u8] = include_bytes!("../../assets/leoni-hero.svg");
pub const LOGO_PNG: &[u8] = include_bytes!("../../assets/leoni-logo.png");

pub fn static_asset(path: &str) -> Option<(&'static str, &'static [u8])> {
    Some(match path {
        "/" | "/index.html" => ("text/html; charset=utf-8", HTML),
        "/styles.css" => ("text/css; charset=utf-8", CSS),
        "/app.js" => ("application/javascript; charset=utf-8", JS),
        "/logo.svg" => ("image/svg+xml", LOGO_SVG),
        "/hero-art.svg" => ("image/svg+xml", HERO_SVG),
        "/logo.png" => ("image/png", LOGO_PNG),
        "/fonts/permanent-marker-400.woff2" => (
            "font/woff2",
            include_bytes!("../ui/fonts/permanent-marker-400.woff2"),
        ),
        "/fonts/plus-jakarta-sans-400.woff2" => (
            "font/woff2",
            include_bytes!("../ui/fonts/plus-jakarta-sans-400.woff2"),
        ),
        "/fonts/plus-jakarta-sans-500.woff2" => (
            "font/woff2",
            include_bytes!("../ui/fonts/plus-jakarta-sans-500.woff2"),
        ),
        "/fonts/plus-jakarta-sans-600.woff2" => (
            "font/woff2",
            include_bytes!("../ui/fonts/plus-jakarta-sans-600.woff2"),
        ),
        "/fonts/plus-jakarta-sans-700.woff2" => (
            "font/woff2",
            include_bytes!("../ui/fonts/plus-jakarta-sans-700.woff2"),
        ),
        "/fonts/plus-jakarta-sans-800.woff2" => (
            "font/woff2",
            include_bytes!("../ui/fonts/plus-jakarta-sans-800.woff2"),
        ),
        "/fonts/ibm-plex-mono-400.woff2" => {
            ("font/woff2", include_bytes!("../ui/fonts/ibm-plex-mono-400.woff2"))
        }
        "/fonts/ibm-plex-mono-500.woff2" => {
            ("font/woff2", include_bytes!("../ui/fonts/ibm-plex-mono-500.woff2"))
        }
        "/fonts/ibm-plex-mono-600.woff2" => {
            ("font/woff2", include_bytes!("../ui/fonts/ibm-plex-mono-600.woff2"))
        }
        _ => return None,
    })
}

fn active_engine_json(cfg: &LeoniConfig, hw: &HardwareProfile) -> Value {
    let eng = hardware::resolve_engine(&cfg.engine_mode, hw);
    json!({
        "id": eng.as_str(),
        "name": eng.display_name(),
        "version": eng.version_label(),
        "binary": eng.binary_name(),
        "shader_replace": eng.shader_replace_dirname(),
        "is_auto": cfg.engine_mode == "auto",
    })
}

pub fn dispatch_rpc(
    action: &str,
    payload: &Value,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
    runner: &ProcessManager,
    sink: EventSink,
    allow_dialogs: bool,
) -> Result<Value, String> {
    match action {
        "init" => {
            let cfg = LeoniConfig::load_or_optimize(paths, hw);
            let health = core::verify_environment(&cfg, paths, hw);
            let command = core::format_command_preview(&cfg, paths, hw);
            let presets = core::evaluate_presets_for_hardware(hw);
            let vram_fit = core::evaluate_vram_fit(&cfg, hw, paths);
            let pc_setup = hardware::run_pc_setup_checks(hw, &paths.shader_cache_dir);
            let last_crash = core::analyze_last_crash(paths, hw);
            let mods = crate::mods::list_mods(&cfg, paths);
            let profiles = crate::profiles::list_profiles(&cfg, paths);
            Ok(json!({
                "app_version": crate::updater::CURRENT_VERSION,
                "config": cfg,
                "defaults": LeoniConfig::defaults(paths),
                "hardware": hw,
                "active_engine": active_engine_json(&cfg, hw),
                "fallback_available": paths.fallback_runtime_exe.is_file(),
                "fallback_359_available": paths.fallback_359_runtime_exe.is_file(),
                "presets": presets,
                "profiles": profiles,
                "health": health,
                "vram_fit": vram_fit,
                "pc_setup": pc_setup,
                "last_crash": last_crash,
                "mods": mods,
                "command_preview": command,
                "runner_state": runner.state().as_str(),
            }))
        }
        "auto_optimize" => {
            let base = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let updated = base.auto_optimize(hw, paths);
            core::save_and_sync_all(&updated, paths, hw)?;
            Ok(json!({
                "config": updated,
                "hardware": hw,
                "active_engine": active_engine_json(&updated, hw),
                "presets": core::evaluate_presets_for_hardware(hw),
                "profiles": crate::profiles::list_profiles(&updated, paths),
                "health": core::verify_environment(&updated, paths, hw),
                "vram_fit": core::evaluate_vram_fit(&updated, hw, paths),
                "command_preview": core::format_command_preview(&updated, paths, hw),
                "summary": core::describe_active_mode(&updated, paths, hw),
            }))
        }
        "apply_preset" => {
            let preset_key = payload
                .get("preset")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing preset key.".to_string())?;
            let base = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let updated = base.apply_preset_for(preset_key, hw, paths);
            core::save_and_sync_all(&updated, paths, hw)?;
            let evaluated = core::evaluate_presets_for_hardware(hw);
            let meta = evaluated.iter().find(|p| p.key == preset_key);
            Ok(json!({
                "config": updated,
                "active_engine": active_engine_json(&updated, hw),
                "presets": evaluated,
                "profiles": crate::profiles::list_profiles(&updated, paths),
                "health": core::verify_environment(&updated, paths, hw),
                "vram_fit": core::evaluate_vram_fit(&updated, hw, paths),
                "command_preview": core::format_command_preview(&updated, paths, hw),
                "preset_label": meta.map(|m| m.label.as_str()).unwrap_or(preset_key),
                "preset_title": meta.map(|m| m.title).unwrap_or(preset_key),
            }))
        }
        "save_config" => {
            let cfg_val = payload
                .get("config")
                .ok_or_else(|| "Missing config object.".to_string())?;
            let cfg = LeoniConfig::from_json_value(cfg_val, paths);
            core::save_and_sync_all(&cfg, paths, hw)?;
            Ok(json!({
                "config": cfg,
                "active_engine": active_engine_json(&cfg, hw),
                "profiles": crate::profiles::list_profiles(&cfg, paths),
                "health": core::verify_environment(&cfg, paths, hw),
                "vram_fit": core::evaluate_vram_fit(&cfg, hw, paths),
                "command_preview": core::format_command_preview(&cfg, paths, hw),
            }))
        }
        "check_health" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            Ok(json!({
                "active_engine": active_engine_json(&cfg, hw),
                "fallback_available": paths.fallback_runtime_exe.is_file(),
                "fallback_359_available": paths.fallback_359_runtime_exe.is_file(),
                "health": core::verify_environment(&cfg, paths, hw),
                "pc_setup": hardware::run_pc_setup_checks(hw, &paths.shader_cache_dir),
            }))
        }
        "preview_command" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            Ok(json!({
                "active_engine": active_engine_json(&cfg, hw),
                "vram_fit": core::evaluate_vram_fit(&cfg, hw, paths),
                "command_preview": core::format_command_preview(&cfg, paths, hw),
                "health": core::verify_environment(&cfg, paths, hw),
            }))
        }
        "trim_vram_fit" => {
            let base = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let trimmed = core::apply_vram_trim(&base, hw, paths);
            core::save_and_sync_all(&trimmed, paths, hw)?;
            Ok(json!({
                "config": trimmed,
                "active_engine": active_engine_json(&trimmed, hw),
                "vram_fit": core::evaluate_vram_fit(&trimmed, hw, paths),
                "health": core::verify_environment(&trimmed, paths, hw),
                "command_preview": core::format_command_preview(&trimmed, paths, hw),
            }))
        }
        "get_pc_setup" => Ok(json!({
            "pc_setup": hardware::run_pc_setup_checks(hw, &paths.shader_cache_dir),
        })),
        "apply_pc_setup_fix" => {
            let fix_id = payload
                .get("fix_id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing fix_id.".to_string())?;
            let message = hardware::apply_pc_setup_fix(fix_id, hw)?;
            Ok(json!({
                "message": message,
                "pc_setup": hardware::run_pc_setup_checks(hw, &paths.shader_cache_dir),
            }))
        }
        "dismiss_crash" => {
            let crash_id = payload
                .get("crash_id")
                .and_then(Value::as_str)
                .unwrap_or("");
            if !crash_id.is_empty() {
                let _ = core::dismiss_crash(paths, crash_id);
            }
            Ok(json!({ "ok": true }))
        }
        "launch_game" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let clean = runner.launch_game(cfg, paths.clone(), hw.clone(), sink)?;
            Ok(json!({
                "config": clean,
                "active_engine": active_engine_json(&clean, hw),
                "runner_state": runner.state().as_str(),
            }))
        }
        "stop_game" => {
            runner.stop_game(sink)?;
            Ok(json!({
                "ok": true,
                "runner_state": runner.state().as_str(),
            }))
        }
        "prewarm" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            runner.prewarm(cfg, paths.clone(), hw.clone(), sink)?;
            Ok(json!({
                "ok": true,
                "runner_state": runner.state().as_str(),
            }))
        }
        "open_logs" => {
            if allow_dialogs {
                crate::runner::open_folder(&paths.logs_dir())?;
            }
            Ok(json!({ "path": paths.logs_dir().to_string_lossy() }))
        }
        "open_saves" => {
            if allow_dialogs {
                crate::runner::open_folder(&paths.saves_dir())?;
            }
            Ok(json!({ "path": paths.saves_dir().to_string_lossy() }))
        }
        "check_updates" => {
            let repo = payload
                .get("repo")
                .and_then(Value::as_str)
                .map(ToString::to_string)
                .unwrap_or_else(|| LeoniConfig::load(paths).update_repo);
            let info = crate::updater::check_for_updates(&repo)?;
            Ok(json!(info))
        }
        "install_update" => {
            if runner.state() != crate::runner::RunnerState::Idle {
                return Err("Stop the running game or shader pre-warm before installing an update.".to_string());
            }
            let url = payload
                .get("download_url")
                .and_then(Value::as_str)
                .unwrap_or("");
            let asset_name = payload
                .get("asset_name")
                .and_then(Value::as_str)
                .unwrap_or("PROJECT-LEONI-Update.exe");
            let expected_size = payload
                .get("asset_size")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            sink(UiEvent::Log(format!("Updater: Downloading {asset_name} from GitHub Releases...")));
            let res = crate::updater::download_and_install_update(
                url,
                asset_name,
                expected_size,
                paths,
                !allow_dialogs,
            )?;
            sink(UiEvent::Log(format!("Updater: {}", res.message)));
            Ok(json!(res))
        }
        "open_url" => {
            let url = payload
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or("");
            if allow_dialogs {
                crate::updater::open_url_in_browser(url)?;
            }
            Ok(json!({ "ok": true }))
        }
        "list_mods" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            Ok(json!(crate::mods::list_mods(&cfg, paths)))
        }
        "toggle_mod" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let mod_path = payload
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing mod path.".to_string())?;
            let enabled = payload
                .get("enabled")
                .and_then(Value::as_bool)
                .ok_or_else(|| "Missing enabled state.".to_string())?;
            let list = crate::mods::toggle_mod(mod_path, enabled, &cfg, paths)?;
            Ok(json!(list))
        }
        "remove_mod" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let mod_path = payload
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing mod path.".to_string())?;
            let list = crate::mods::remove_mod(mod_path, &cfg, paths)?;
            Ok(json!(list))
        }
        "add_mods" => {
            if !allow_dialogs {
                return Ok(json!({ "installed": 0 }));
            }
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let picked = rfd::FileDialog::new()
                .set_title("Select .dll, .asi, or .zip mod files")
                .add_filter("LEONI Mods (*.dll, *.asi, *.zip)", &["dll", "asi", "zip"])
                .pick_files();
            let Some(files) = picked else {
                return Ok(json!({ "installed": 0, "mods": crate::mods::list_mods(&cfg, paths) }));
            };
            let (installed, list) = crate::mods::install_mod_files(&files, &cfg, paths)?;
            sink(UiEvent::Log(format!("Mods: Installed {installed} mod file(s) into {}.", list.mods_dir)));
            Ok(json!({ "installed": installed, "mods": list }))
        }
        "list_profiles" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            Ok(json!({
                "profiles": crate::profiles::list_profiles(&cfg, paths),
            }))
        }
        "save_profile" => {
            let name = payload
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing profile name.".to_string())?;
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let (profile, profiles) = crate::profiles::save_profile(name, &cfg, paths)?;
            sink(UiEvent::Log(format!("Profiles: Saved profile '{}'.", profile.name)));
            Ok(json!({
                "profile": profile,
                "profiles": profiles,
            }))
        }
        "load_profile" => {
            let id = payload
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing profile id.".to_string())?;
            let base = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let (profile_name, updated) = crate::profiles::load_profile(id, &base, paths)?;
            core::save_and_sync_all(&updated, paths, hw)?;
            let profiles = crate::profiles::list_profiles(&updated, paths);
            sink(UiEvent::Log(format!("Profiles: Loaded profile '{profile_name}' and synced settings.")));
            Ok(json!({
                "profile_name": profile_name,
                "config": updated,
                "active_engine": active_engine_json(&updated, hw),
                "presets": core::evaluate_presets_for_hardware(hw),
                "profiles": profiles,
                "health": core::verify_environment(&updated, paths, hw),
                "vram_fit": core::evaluate_vram_fit(&updated, hw, paths),
                "command_preview": core::format_command_preview(&updated, paths, hw),
            }))
        }
        "delete_profile" => {
            let id = payload
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing profile id.".to_string())?;
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let profiles = crate::profiles::delete_profile(id, &cfg, paths)?;
            sink(UiEvent::Log(format!("Profiles: Deleted profile '{id}'.")));
            Ok(json!({
                "profiles": profiles,
            }))
        }
        "open_profiles" => {
            let dir = crate::profiles::profiles_dir(paths);
            let _ = std::fs::create_dir_all(&dir);
            if allow_dialogs {
                crate::runner::open_folder(&dir)?;
            }
            Ok(json!({ "path": dir.to_string_lossy() }))
        }
        "open_mods" => {
            let cfg = payload
                .get("config")
                .map(|v| LeoniConfig::from_json_value(v, paths))
                .unwrap_or_else(|| LeoniConfig::load(paths));
            let dir = crate::mods::resolve_mods_dir(&cfg, paths);
            let _ = std::fs::create_dir_all(&dir);
            if allow_dialogs {
                crate::runner::open_folder(&dir)?;
            }
            Ok(json!({ "path": dir.to_string_lossy() }))
        }
        "browse_path" => {
            if !allow_dialogs {
                return Ok(json!({ "path": null }));
            }
            let kind = payload.get("kind").and_then(Value::as_str).unwrap_or("dir");
            let current = payload.get("current").and_then(Value::as_str).unwrap_or("");
            let start_dir = Path::new(current)
                .parent()
                .filter(|p| p.is_dir())
                .or_else(|| {
                    let p = Path::new(current);
                    if p.is_dir() { Some(p) } else { None }
                });

            let picked = if kind == "file" {
                let mut dlg = rfd::FileDialog::new().add_filter("Executable", &["exe"]);
                if let Some(d) = start_dir {
                    dlg = dlg.set_directory(d);
                }
                dlg.pick_file()
            } else {
                let mut dlg = rfd::FileDialog::new();
                if let Some(d) = start_dir {
                    dlg = dlg.set_directory(d);
                }
                dlg.pick_folder()
            };
            Ok(json!({
                "path": picked.map(|p| p.to_string_lossy().into_owned())
            }))
        }
        other => Err(format!("Unknown RPC action: {other}")),
    }
}

pub fn serve_preview(
    port: u16,
    paths: LeoniPaths,
    hw: HardwareProfile,
    dry_run: bool,
) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let runner = ProcessManager::new(dry_run);
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    eprintln!("PROJECT LEONI preview server listening at http://127.0.0.1:{port}/");

    for stream in listener.incoming().flatten() {
        let paths_c = paths.clone();
        let hw_c = hw.clone();
        let runner_c = runner.clone();
        let logs_c = logs.clone();
        thread::spawn(move || {
            let _ = handle_http(stream, &paths_c, &hw_c, &runner_c, &logs_c, dry_run);
        });
    }
    Ok(())
}

fn handle_http(
    mut stream: TcpStream,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
    runner: &ProcessManager,
    logs: &Arc<Mutex<Vec<String>>>,
    dry_run: bool,
) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
    let mut raw: Vec<u8> = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            return Ok(());
        }
        raw.extend_from_slice(&tmp[..n]);
        if raw.len() > 256 * 1024 {
            return Ok(());
        }
    };
    let head_str = String::from_utf8_lossy(&raw[..header_end]).into_owned();
    let content_length = head_str
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim()
                .eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0)
        .min(1024 * 1024);
    while raw.len() < header_end + content_length {
        let n = stream.read(&mut tmp)?;
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&tmp[..n]);
    }

    let mut lines = head_str.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/");
    let body_slice = &raw[header_end..raw.len().min(header_end + content_length)];
    let body = String::from_utf8_lossy(body_slice);

    match (method, path) {
        ("GET", p) if static_asset(p).is_some() => {
            let (mime, asset) = static_asset(p).unwrap();
            write_response(&mut stream, "200 OK", mime, asset)
        }
        ("POST", p) if p.starts_with("/api/") => {
            let action = &p["/api/".len()..];
            let payload: Value = serde_json::from_str(&body).unwrap_or_else(|_| json!({}));
            let logs_sink = logs.clone();
            let sink: EventSink = Arc::new(move |evt| {
                if let UiEvent::Log(line) = evt {
                    logs_sink.lock().unwrap_or_else(|e| e.into_inner()).push(line);
                }
            });
            match dispatch_rpc(action, &payload, paths, hw, runner, sink, !dry_run) {
                Ok(data) => {
                    let bytes = serde_json::to_vec(&data).unwrap_or_else(|_| b"{}".to_vec());
                    write_response(&mut stream, "200 OK", "application/json", &bytes)
                }
                Err(err) => {
                    let bytes = serde_json::to_vec(&json!({ "error": err }))
                        .unwrap_or_else(|_| b"{}".to_vec());
                    write_response(&mut stream, "400 Bad Request", "application/json", &bytes)
                }
            }
        }
        _ => write_response(&mut stream, "404 Not Found", "text/plain", b"Not Found"),
    }
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}
