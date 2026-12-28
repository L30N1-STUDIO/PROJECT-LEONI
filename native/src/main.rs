#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod hardware;
mod mods;
mod preview;
mod profiles;
mod runner;
mod updater;

use crate::core::{LeoniConfig, LeoniPaths};
use crate::hardware::HardwareProfile;
use crate::preview::{dispatch_rpc, static_asset};
use crate::runner::{EventSink, ProcessManager, UiEvent};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::env;
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use wry::http::Response;
use wry::{WebContext, WebViewBuilder};

const ICON_PNG: &[u8] = include_bytes!("../../assets/leoni-icon-64.png");

enum AppEvent {
    EvalScript(String),
    LogBatch { epoch: u64, script: String },
    Quit,
}

fn decode_window_icon() -> Option<Icon> {
    let decoder = png::Decoder::new(ICON_PNG);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in buf[..info.buffer_size()].as_chunks::<3>().0 {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        _ => return None,
    };
    Icon::from_rgba(rgba, info.width, info.height).ok()
}

#[cfg(windows)]
fn apply_dark_titlebar(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_CAPTION_COLOR: u32 = 35;

    let hwnd = window.hwnd() as *mut std::ffi::c_void;
    let enabled: i32 = 1;
    // COLORREF is 0x00BBGGRR for #090B0E -> 0x000E0B09
    let caption_color: u32 = 0x000E_0B09;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &enabled as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption_color as *const u32 as *const std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(windows)]
fn restrict_dll_search_to_system32() {
    use windows_sys::Win32::System::LibraryLoader::{
        LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
    };
    // Process-local only; child game processes keep normal mod DLL search.
    unsafe {
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
}

#[cfg(windows)]
fn attach_parent_console_if_present() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn detect_hardware_and_register_gpu(paths: &LeoniPaths) -> HardwareProfile {
    let mut hw = HardwareProfile::detect();
    let launcher_exe = paths.launcher_exe();
    hw.high_perf_gpu_registered = hardware::ensure_high_performance_gpu_preferences(&[
        launcher_exe.as_path(),
        paths.unified_runtime_exe.as_path(),
        paths.nvidia_runtime_exe.as_path(),
        paths.fallback_runtime_exe.as_path(),
        paths.fallback_359_runtime_exe.as_path(),
    ]);
    hw
}

fn run_cli_launch(preset_key: &str, paths: &LeoniPaths, hw: &HardwareProfile) -> ExitCode {
    #[cfg(windows)]
    attach_parent_console_if_present();

    let cfg = LeoniConfig::load_or_optimize(paths, hw).apply_preset_for(preset_key, hw, paths);
    if let Err(err) = core::save_and_sync_all(&cfg, paths, hw) {
        eprintln!("PROJECT LEONI error: {err}");
        return ExitCode::FAILURE;
    }
    println!(
        "PROJECT LEONI launching: {}",
        core::describe_active_mode(&cfg, paths, hw)
    );
    let cmd = core::build_command(&cfg, paths, hw);
    let env_vars = core::build_env_vars(&cfg, paths, hw);
    let mut command = Command::new(&cmd[0]);
    command.args(&cmd[1..]).current_dir(&paths.bin_dir);
    crate::runner::apply_clean_leoni_env(&mut command, &env_vars);
    match command.status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(err) => {
            eprintln!("LEONI launch failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_gui(paths: LeoniPaths, hw: HardwareProfile) -> Result<(), String> {
    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("PROJECT LEONI v4.0.3")
        .with_inner_size(LogicalSize::new(1260.0, 800.0))
        .with_min_inner_size(LogicalSize::new(420.0, 560.0));

    if let Some(icon) = decode_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }

    let window = wb
        .build(&event_loop)
        .map_err(|e| format!("Failed to create launcher window: {e}"))?;

    #[cfg(windows)]
    apply_dark_titlebar(&window);

    let runner = ProcessManager::new(false);
    let paths_ipc = paths.clone();
    let hw_ipc = hw.clone();
    let runner_ipc = runner.clone();
    let proxy_ipc = proxy.clone();

    let log_queue: Arc<(std::sync::Mutex<std::collections::VecDeque<String>>, std::sync::Condvar)> =
        Arc::new((
            std::sync::Mutex::new(std::collections::VecDeque::with_capacity(256)),
            std::sync::Condvar::new(),
        ));
    let log_epoch = Arc::new(AtomicU64::new(0));
    {
        let log_q = Arc::clone(&log_queue);
        let log_ep = Arc::clone(&log_epoch);
        let proxy_log = proxy.clone();
        thread::spawn(move || {
            loop {
                let (batch, epoch): (Vec<String>, u64) = {
                    let mut q = log_q.0.lock().unwrap_or_else(|e| e.into_inner());
                    while q.is_empty() {
                        q = log_q.1.wait(q).unwrap_or_else(|e| e.into_inner());
                    }
                    drop(q);
                    // Coalesce burst output (e.g. 50 lines/sec from runtime stderr)
                    // into at most one WebView2 DOM update every 60 ms.
                    thread::sleep(std::time::Duration::from_millis(60));
                    let mut q = log_q.0.lock().unwrap_or_else(|e| e.into_inner());
                    let ep = log_ep.load(Ordering::Acquire);
                    (q.drain(..).collect(), ep)
                };
                if batch.is_empty() || log_ep.load(Ordering::Acquire) != epoch {
                    continue;
                }
                let payload = json!({ "kind": "logs_batch", "lines": batch });
                if let Ok(encoded) = serde_json::to_string(&payload) {
                    if log_ep.load(Ordering::Acquire) != epoch {
                        continue;
                    }
                    let script = format!(
                        "window.__leoniReceiveEvent && window.__leoniReceiveEvent({encoded});"
                    );
                    if proxy_log
                        .send_event(AppEvent::LogBatch { epoch, script })
                        .is_err()
                    {
                        break;
                    }
                }
            }
        });
    }

    let log_epoch_sink = Arc::clone(&log_epoch);
    let sink: EventSink = Arc::new(move |evt| match evt {
        UiEvent::Log(line) => {
            let mut q = log_queue.0.lock().unwrap_or_else(|e| e.into_inner());
            let was_empty = q.is_empty();
            if q.len() >= 400 {
                q.pop_front();
            }
            q.push_back(line);
            if was_empty {
                log_queue.1.notify_one();
            }
        }
        UiEvent::ClearPendingLogs => {
            let mut q = log_queue.0.lock().unwrap_or_else(|e| e.into_inner());
            log_epoch_sink.fetch_add(1, Ordering::AcqRel);
            q.clear();
        }
        UiEvent::RunnerState(st) => {
            let payload = json!({ "kind": "runner_state", "state": st });
            if let Ok(encoded) = serde_json::to_string(&payload) {
                let script = format!(
                    "window.__leoniReceiveEvent && window.__leoniReceiveEvent({encoded});"
                );
                let _ = proxy.send_event(AppEvent::EvalScript(script));
            }
        }
    });
    let runner_close = runner.clone();
    let sink_close = sink.clone();
    let log_epoch_loop = Arc::clone(&log_epoch);

    let _ = std::fs::create_dir_all(&paths.webview2_data_dir);
    let mut web_context = WebContext::new(Some(paths.webview2_data_dir.clone()));
    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_background_color((9, 11, 14, 255))
        .with_custom_protocol("leoni".to_string(), move |_webview_id, request| {
            let uri_path = request.uri().path();
            let (status, mime, body) = match static_asset(uri_path) {
                Some((m, b)) => (200, m, b),
                None => (404, "text/plain", b"Not Found".as_slice()),
            };
            Response::builder()
                .status(status)
                .header("Content-Type", mime)
                .body(Cow::Borrowed(body))
                .unwrap()
        })
        .with_ipc_handler(move |req| {
            let raw = req.body().clone();
            let paths_t = paths_ipc.clone();
            let hw_t = hw_ipc.clone();
            let runner_t = runner_ipc.clone();
            let sink_t = sink.clone();
            let proxy_t = proxy_ipc.clone();

            thread::spawn(move || {
                let Ok(parsed) = serde_json::from_str::<Value>(&raw) else {
                    return;
                };
                let id = parsed.get("id").and_then(Value::as_u64).unwrap_or(0);
                let action = parsed.get("action").and_then(Value::as_str).unwrap_or("");
                let payload = parsed.get("payload").cloned().unwrap_or_else(|| json!({}));

                let reply = match dispatch_rpc(action, &payload, &paths_t, &hw_t, &runner_t, sink_t, true) {
                    Ok(data) => {
                        if data.get("should_exit").and_then(Value::as_bool) == Some(true) {
                            let proxy_exit = proxy_t.clone();
                            thread::spawn(move || {
                                thread::sleep(std::time::Duration::from_millis(450));
                                let _ = proxy_exit.send_event(AppEvent::Quit);
                            });
                        }
                        json!({ "id": id, "data": data })
                    }
                    Err(err) => json!({ "id": id, "error": err }),
                };
                if let Ok(encoded) = serde_json::to_string(&reply) {
                    let script = format!(
                        "window.__leoniReceiveResponse && window.__leoniReceiveResponse({encoded});"
                    );
                    let _ = proxy_t.send_event(AppEvent::EvalScript(script));
                }
            });
        })
        .with_url("http://leoni.localhost/")
        .build(&window)
        .map_err(|e| format!("Failed to initialize WebView2: {e}"))?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(AppEvent::EvalScript(script)) => {
                let _ = webview.evaluate_script(&script);
            }
            Event::UserEvent(AppEvent::LogBatch { epoch, script }) => {
                if log_epoch_loop.load(Ordering::Acquire) == epoch {
                    let _ = webview.evaluate_script(&script);
                }
            }
            Event::UserEvent(AppEvent::Quit) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if runner_close.state() == crate::runner::RunnerState::Warming {
                    let _ = runner_close.stop_game(sink_close.clone());
                }
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

fn main() -> ExitCode {
    #[cfg(windows)]
    restrict_dll_search_to_system32();

    let args: Vec<String> = env::args().skip(1).collect();
    let paths = LeoniPaths::discover();

    let mut i = 0;
    let mut launch_preset: Option<String> = None;
    let mut preview_port: Option<u16> = None;
    let mut dry_run = false;

    while i < args.len() {
        match args[i].as_str() {
            "--launch" => {
                if let Some(p) = args.get(i + 1) {
                    launch_preset = Some(p.clone());
                    i += 1;
                }
            }
            "--preview-server" => {
                if let Some(p) = args.get(i + 1) {
                    preview_port = p.parse::<u16>().ok();
                    i += 1;
                }
            }
            "--dry-run" => {
                dry_run = true;
            }
            "--help" | "-h" => {
                #[cfg(windows)]
                attach_parent_console_if_present();
                println!("PROJECT LEONI v4.0.3 - Native Desktop Launcher");
                println!("  LEONI.exe                       Open native launcher window");
                println!("  LEONI.exe --launch <preset>     Launch directly using a preset");
                println!("  LEONI.exe --preview-server <p>  Serve UI locally on 127.0.0.1:<p>");
                return ExitCode::SUCCESS;
            }
            _ => {}
        }
        i += 1;
    }

    let hw = detect_hardware_and_register_gpu(&paths);

    if let Some(preset) = launch_preset {
        return run_cli_launch(&preset, &paths, &hw);
    }

    if let Some(port) = preview_port {
        #[cfg(windows)]
        attach_parent_console_if_present();
        if let Err(err) = preview::serve_preview(port, paths, hw, dry_run) {
            eprintln!("Preview server error: {err}");
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }

    if let Err(err) = run_gui(paths, hw) {
        #[cfg(windows)]
        attach_parent_console_if_present();
        eprintln!("LEONI GUI error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    #[test]
    fn dll_search_restriction_runs_first_and_never_uses_set_dll_directory() {
        let src = include_str!("main.rs");
        let after_main = src.split_once("\nfn main() -> ExitCode {").unwrap().1;
        let first_stmt: String = after_main
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("//"))
            .take(2)
            .collect();
        assert_eq!(
            first_stmt.split_whitespace().collect::<String>(),
            "#[cfg(windows)]restrict_dll_search_to_system32();"
        );
        // Never use SetDllDirectoryW because child processes inherit it and game mods break.
        let non_test = src.split_once("#[cfg(test)]").unwrap().0;
        assert!(!non_test.contains("SetDllDirectory"));
        assert!(non_test.contains("SetDefaultDllDirectories"));
    }

    #[test]
    #[cfg(all(windows, target_env = "msvc"))]
    fn pe_dependent_load_flags_restricts_static_imports_to_system32() {
        use windows_sys::Win32::System::LibraryLoader::{
            GetModuleHandleW, LOAD_LIBRARY_SEARCH_SYSTEM32,
        };
        let flags = unsafe {
            let base = GetModuleHandleW(std::ptr::null()) as *const u8;
            assert!(!base.is_null());
            let u32_at = |offset: usize| base.add(offset).cast::<u32>().read_unaligned() as usize;
            let optional_header = u32_at(0x3c) + 24;
            let load_config = u32_at(optional_header + 112 + 10 * 8);
            assert_ne!(load_config, 0);
            assert!(u32_at(load_config) >= 80);
            base.add(load_config + 78).cast::<u16>().read_unaligned()
        };
        assert_eq!(u32::from(flags), LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
}
