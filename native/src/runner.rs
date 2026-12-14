use crate::core::{self, LeoniConfig, LeoniPaths};
use crate::hardware::{self, ActiveEngine, HardwareProfile};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::io::AsRawHandle;
#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunnerState {
    Idle,
    Running,
    Warming,
    Stopping,
}

impl RunnerState {
    pub fn as_str(self) -> &'static str {
        match self {
            RunnerState::Idle => "idle",
            RunnerState::Running => "running",
            RunnerState::Warming => "warming",
            RunnerState::Stopping => "stopping",
        }
    }
}

#[derive(Debug, Clone)]
pub enum UiEvent {
    Log(String),
    ClearPendingLogs,
    RunnerState(&'static str),
}

pub type EventSink = Arc<dyn Fn(UiEvent) + Send + Sync>;

fn open_session_log(logs_dir: &Path, pid: u32) -> Option<(PathBuf, Arc<Mutex<BufWriter<File>>>)> {
    let _ = fs::create_dir_all(logs_dir);
    // Keep the 10 most recent leoni-play-*.log files to bound disk usage.
    if let Ok(rd) = fs::read_dir(logs_dir) {
        let mut existing: Vec<(SystemTime, PathBuf)> = rd
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with("leoni-play-") && name.ends_with(".log") {
                    let mt = e.metadata().ok()?.modified().ok()?;
                    Some((mt, e.path()))
                } else {
                    None
                }
            })
            .collect();
        existing.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, old) in existing.into_iter().skip(10) {
            let _ = fs::remove_file(old);
        }
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let path = logs_dir.join(format!("leoni-play-{secs}-{pid}.log"));
    let file = File::create(&path).ok()?;
    Some((path, Arc::new(Mutex::new(BufWriter::with_capacity(64 * 1024, file)))))
}

fn write_log_line(log_file: &Option<Arc<Mutex<BufWriter<File>>>>, line: &str) {
    if let Some(writer) = log_file
        && let Ok(mut w) = writer.lock()
    {
        let _ = writeln!(w, "{line}");
    }
}

pub fn apply_clean_leoni_env(command: &mut Command, env_vars: &[(String, String)]) {
    for (k, _) in std::env::vars_os() {
        let upper = k.to_string_lossy().to_ascii_uppercase();
        if upper.starts_with("LARP_") || upper.starts_with("LEONI_") {
            command.env_remove(&k);
        }
    }
    for (k, v) in env_vars {
        command.env(k, v);
    }
}

#[cfg(windows)]
struct JobGuard(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
unsafe impl Send for JobGuard {}

#[cfg(windows)]
impl JobGuard {
    fn create_and_assign(child: &std::process::Child) -> Option<Self> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW};
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return None;
            }
            let proc_handle = child.as_raw_handle();
            if AssignProcessToJobObject(job, proc_handle) == 0 {
                CloseHandle(job);
                return None;
            }
            Some(Self(job))
        }
    }

    fn terminate(self) -> bool {
        use windows_sys::Win32::System::JobObjects::TerminateJobObject;
        let ok = unsafe { TerminateJobObject(self.0, 1) != 0 };
        drop(self);
        ok
    }
}

#[cfg(windows)]
impl Drop for JobGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.0);
            }
            self.0 = std::ptr::null_mut();
        }
    }
}

#[cfg(windows)]
struct ProcGuard(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
unsafe impl Send for ProcGuard {}

#[cfg(windows)]
impl ProcGuard {
    fn duplicate_from_child(child: &std::process::Child) -> Option<Self> {
        use windows_sys::Win32::Foundation::{DuplicateHandle, HANDLE};
        use windows_sys::Win32::System::Threading::{
            GetCurrentProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
        };
        unsafe {
            let cur = GetCurrentProcess();
            let mut dup: HANDLE = std::ptr::null_mut();
            let ok = DuplicateHandle(
                cur,
                child.as_raw_handle(),
                cur,
                &mut dup,
                PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
                0,
                0,
            );
            if ok == 0 || dup.is_null() {
                None
            } else {
                Some(Self(dup))
            }
        }
    }

    fn wait_exit(&self, timeout_ms: u32) -> bool {
        use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
        use windows_sys::Win32::System::Threading::WaitForSingleObject;
        unsafe { WaitForSingleObject(self.0, timeout_ms) == WAIT_OBJECT_0 }
    }

    fn terminate(&self) -> bool {
        use windows_sys::Win32::System::Threading::TerminateProcess;
        unsafe { TerminateProcess(self.0, 1) != 0 }
    }
}

#[cfg(windows)]
impl Drop for ProcGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.0);
            }
            self.0 = std::ptr::null_mut();
        }
    }
}

/// Posts `WM_CLOSE` to any top-level window belonging to `pid` so the runtime
/// flushes `drawn-pipelines.txt` and pending shader cache blobs before exit.
#[cfg(windows)]
fn request_graceful_window_close(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
    };

    struct Ctx {
        target_pid: u32,
        posted: bool,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> i32 {
        let ctx = unsafe { &mut *(lparam as *mut Ctx) };
        let mut win_pid: u32 = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut win_pid);
            if win_pid == ctx.target_pid && PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0 {
                ctx.posted = true;
            }
        }
        1
    }

    let mut ctx = Ctx {
        target_pid: pid,
        posted: false,
    };
    unsafe {
        EnumWindows(Some(enum_proc), (&mut ctx as *mut Ctx) as LPARAM);
    }
    ctx.posted
}

#[cfg(windows)]
fn terminate_pid_taskkill(pid: u32) -> bool {
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let taskkill = Path::new(&sys_root).join("System32").join("taskkill.exe");
    let exe = if taskkill.is_file() {
        taskkill.as_os_str().to_os_string()
    } else {
        std::ffi::OsString::from("taskkill.exe")
    };
    Command::new(exe)
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .is_ok_and(|s| s.success())
}

struct Inner {
    state: RunnerState,
    active_pid: Option<u32>,
    #[cfg(windows)]
    active_job: Option<JobGuard>,
    #[cfg(windows)]
    active_proc: Option<ProcGuard>,
    run_gen: u64,
    stop_flag: Arc<AtomicBool>,
}

struct StateRollback<'a> {
    inner: &'a Mutex<Inner>,
    run_gen: u64,
    armed: bool,
}

impl<'a> StateRollback<'a> {
    fn new(inner: &'a Mutex<Inner>, run_gen: u64) -> Self {
        Self {
            inner,
            run_gen,
            armed: true,
        }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for StateRollback<'_> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.run_gen == self.run_gen {
            guard.state = RunnerState::Idle;
            guard.active_pid = None;
            #[cfg(windows)]
            {
                guard.active_job = None;
                guard.active_proc = None;
            }
        }
    }
}

#[derive(Clone)]
pub struct ProcessManager {
    inner: Arc<Mutex<Inner>>,
    next_gen: Arc<AtomicU64>,
    dry_run: bool,
}

impl ProcessManager {
    pub fn new(dry_run: bool) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                state: RunnerState::Idle,
                active_pid: None,
                #[cfg(windows)]
                active_job: None,
                #[cfg(windows)]
                active_proc: None,
                run_gen: 0,
                stop_flag: Arc::new(AtomicBool::new(false)),
            })),
            next_gen: Arc::new(AtomicU64::new(1)),
            dry_run,
        }
    }

    pub fn state(&self) -> RunnerState {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .state
    }

    pub fn launch_game(
        &self,
        cfg: LeoniConfig,
        paths: LeoniPaths,
        hw: HardwareProfile,
        sink: EventSink,
    ) -> Result<LeoniConfig, String> {
        let clean = cfg.normalize(&paths);
        let engine = hardware::resolve_engine(&clean.engine_mode, &hw);
        let runtime_exe = paths.runtime_exe_for(engine).to_path_buf();
        let run_gen = self.next_gen.fetch_add(1, Ordering::Relaxed);
        let stop_flag = Arc::new(AtomicBool::new(false));
        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if guard.state != RunnerState::Idle {
                return Err("Another runtime task is already active.".to_string());
            }
            if !self.dry_run {
                if !runtime_exe.is_file() {
                    return Err(format!(
                        "{} binary missing: {}",
                        engine.display_name(),
                        runtime_exe.display()
                    ));
                }
                if clean.game_exe.is_empty() || !Path::new(&clean.game_exe).is_file() {
                    return Err(format!("Title executable not found: {}", clean.game_exe));
                }
            }
            // Atomically reserve Running state before disk I/O and spawn to prevent double-launch.
            guard.state = RunnerState::Running;
            guard.active_pid = None;
            #[cfg(windows)]
            {
                guard.active_job = None;
                guard.active_proc = None;
            }
            guard.run_gen = run_gen;
            guard.stop_flag = Arc::clone(&stop_flag);
        }
        let mut rollback = StateRollback::new(&self.inner, run_gen);

        core::save_and_sync_all(&clean, &paths, &hw)?;
        if stop_flag.load(Ordering::SeqCst) {
            return Err("Launch cancelled while starting.".to_string());
        }
        let cmd_args = core::build_command(&clean, &paths, &hw);
        let env_vars = core::build_env_vars(&clean, &paths, &hw);
        let summary = core::describe_active_mode(&clean, &paths, &hw);

        if self.dry_run {
            rollback.disarm();
            sink(UiEvent::Log(format!("[preview dry-run] Launching: {summary}")));
            sink(UiEvent::RunnerState("running"));
            return Ok(clean);
        }

        let launcher_exe = paths.launcher_exe();
        let _ = hardware::ensure_high_performance_gpu_preferences(&[
            launcher_exe.as_path(),
            paths.unified_runtime_exe.as_path(),
            paths.nvidia_runtime_exe.as_path(),
            paths.amd_runtime_exe.as_path(),
        ]);

        let _ = std::fs::create_dir_all(&paths.shader_cache_dir);
        let _ = std::fs::create_dir_all(&paths.data_dir);
        let mut command = Command::new(&cmd_args[0]);
        command
            .args(&cmd_args[1..])
            .current_dir(&paths.bin_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        apply_clean_leoni_env(&mut command, &env_vars);

        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);

        let mut child = command
            .spawn()
            .map_err(|e| format!("Failed to start {}: {e}", engine.binary_name()))?;

        let pid = child.id();
        #[cfg(windows)]
        let job = JobGuard::create_and_assign(&child);
        #[cfg(windows)]
        let proc_guard = ProcGuard::duplicate_from_child(&child);

        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if guard.run_gen != run_gen || stop_flag.load(Ordering::SeqCst) {
                drop(guard);
                #[cfg(windows)]
                {
                    if let Some(j) = job {
                        let _ = j.terminate();
                    }
                    if let Some(p) = proc_guard {
                        let _ = p.terminate();
                    }
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err("Launch cancelled while starting.".to_string());
            }
            guard.active_pid = Some(pid);
            #[cfg(windows)]
            {
                guard.active_job = job;
                guard.active_proc = proc_guard;
            }
        }
        rollback.disarm();

        sink(UiEvent::RunnerState("running"));
        sink(UiEvent::Log(format!("Launching (PID {pid}): {summary}")));

        let session_log = open_session_log(&paths.logs_dir(), pid);
        let log_writer = session_log.as_ref().map(|(_, w)| Arc::clone(w));
        if let Some((ref log_path, _)) = session_log {
            write_log_line(&log_writer, &format!("=== PROJECT LEONI session (PID {pid}): {summary} ==="));
            sink(UiEvent::Log(format!("Runtime log: {}", log_path.display())));
        }

        let mgr = self.clone();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        thread::spawn(move || {
            let err_handle = stderr.map(|err_pipe| {
                let s = sink.clone();
                let sf = Arc::clone(&stop_flag);
                let lw = log_writer.clone();
                thread::spawn(move || {
                    let reader = BufReader::new(err_pipe);
                    for line in reader.lines().map_while(Result::ok) {
                        if sf.load(Ordering::Relaxed) {
                            break;
                        }
                        write_log_line(&lw, &line);
                        s(UiEvent::Log(line));
                    }
                })
            });

            if let Some(out_pipe) = stdout {
                let reader = BufReader::new(out_pipe);
                for line in reader.lines().map_while(Result::ok) {
                    if stop_flag.load(Ordering::Relaxed) {
                        break;
                    }
                    write_log_line(&log_writer, &line);
                    sink(UiEvent::Log(line));
                }
            }

            if let Some(h) = err_handle {
                let _ = h.join();
            }
            if let Some(ref lw) = log_writer
                && let Ok(mut w) = lw.lock()
            {
                let _ = w.flush();
            }

            let wait_res = child.wait();
            let should_emit_idle = {
                let mut guard = mgr.inner.lock().unwrap_or_else(|e| e.into_inner());
                if guard.run_gen == run_gen {
                    guard.state = RunnerState::Idle;
                    guard.active_pid = None;
                    #[cfg(windows)]
                    {
                        guard.active_job = None;
                        guard.active_proc = None;
                    }
                    true
                } else {
                    false
                }
            };

            let stopped = stop_flag.load(Ordering::Relaxed);
            match wait_res {
                Ok(status) => {
                    if !stopped {
                        let code = status.code().unwrap_or(-1);
                        sink(UiEvent::Log(format!("Process exited with code {code}.")));
                    }
                }
                Err(err) => {
                    if !stopped {
                        sink(UiEvent::Log(format!("Process wait error: {err}")));
                    }
                }
            }

            if should_emit_idle {
                sink(UiEvent::RunnerState("idle"));
            }
        });

        Ok(clean)
    }

    pub fn stop_game(&self, sink: EventSink) -> Result<(), String> {
        let stop_gen = self.next_gen.fetch_add(1, Ordering::Relaxed);
        let (pid, job, proc_guard) = {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            match guard.state {
                RunnerState::Idle => {
                    return Err("No running title or pre-warm process to stop.".to_string());
                }
                RunnerState::Stopping => {
                    return Err("Stop is already in progress.".to_string());
                }
                RunnerState::Running | RunnerState::Warming => {}
            }
            let p = guard.active_pid.take();
            guard.stop_flag.store(true, Ordering::SeqCst);
            #[cfg(windows)]
            let j = guard.active_job.take();
            #[cfg(not(windows))]
            let j = ();
            #[cfg(windows)]
            let ph = guard.active_proc.take();
            #[cfg(not(windows))]
            let ph = ();
            guard.state = RunnerState::Stopping;
            // Advance run_gen so old reader/waiter threads never overwrite state.
            guard.run_gen = stop_gen;
            (p, j, ph)
        };
        let mut finalize = StateRollback::new(&self.inner, stop_gen);

        sink(UiEvent::RunnerState("stopping"));
        sink(UiEvent::ClearPendingLogs);

        if self.dry_run {
            finalize.disarm();
            {
                let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
                if guard.run_gen == stop_gen {
                    guard.state = RunnerState::Idle;
                }
            }
            sink(UiEvent::Log("[preview dry-run] Process stopped.".to_string()));
            sink(UiEvent::RunnerState("idle"));
            return Ok(());
        }

        let stop_msg: String;
        if let Some(pid) = pid {
            #[cfg(windows)]
            {
                let graceful_exit = if request_graceful_window_close(pid) {
                    proc_guard.as_ref().is_some_and(|ph| ph.wait_exit(3000))
                } else {
                    false
                };

                let dead = if graceful_exit {
                    drop(job);
                    true
                } else {
                    let job_ok = job.map(JobGuard::terminate).unwrap_or(false);
                    if let Some(ref ph) = proc_guard {
                        let mut exited = ph.wait_exit(1500);
                        if !exited {
                            let _ = ph.terminate();
                            exited = ph.wait_exit(1500);
                        }
                        if !exited {
                            let _ = terminate_pid_taskkill(pid);
                            exited = ph.wait_exit(1500);
                        }
                        exited
                    } else if job_ok {
                        true
                    } else {
                        terminate_pid_taskkill(pid)
                    }
                };
                drop(proc_guard);
                stop_msg = if graceful_exit {
                    format!("Gracefully closed runtime (PID {pid}) and flushed shader cache.")
                } else if dead {
                    format!("Stopped runtime process tree (PID {pid}).")
                } else {
                    format!(
                        "Stop signal sent to PID {pid}; process may still be releasing GPU resources."
                    )
                };
            }
            #[cfg(not(windows))]
            {
                let _ = (job, proc_guard);
                stop_msg = format!("Stopped process PID {pid}.");
            }
        } else {
            #[cfg(windows)]
            {
                if let Some(job) = job {
                    let _ = job.terminate();
                }
                if let Some(ph) = proc_guard
                    && !ph.wait_exit(500)
                {
                    let _ = ph.terminate();
                    let _ = ph.wait_exit(1500);
                }
            }
            #[cfg(not(windows))]
            let _ = (job, proc_guard);
            stop_msg = "Stopped active task.".to_string();
        }

        finalize.disarm();
        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if guard.run_gen == stop_gen {
                guard.state = RunnerState::Idle;
            }
        }
        sink(UiEvent::ClearPendingLogs);
        sink(UiEvent::Log(stop_msg));
        sink(UiEvent::RunnerState("idle"));
        Ok(())
    }

    pub fn prewarm(
        &self,
        cfg: LeoniConfig,
        paths: LeoniPaths,
        hw: HardwareProfile,
        sink: EventSink,
    ) -> Result<(), String> {
        let clean = cfg.normalize(&paths);
        let engine = hardware::resolve_engine(&clean.engine_mode, &hw);
        let runtime_exe = paths.runtime_exe_for(engine).to_path_buf();
        let run_gen = self.next_gen.fetch_add(1, Ordering::Relaxed);
        let stop_flag = Arc::new(AtomicBool::new(false));
        {
            let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if guard.state != RunnerState::Idle {
                return Err("Cannot pre-warm while another process is active.".to_string());
            }
            if !self.dry_run {
                if !runtime_exe.is_file() {
                    return Err(format!(
                        "{} binary missing: {}",
                        engine.display_name(),
                        runtime_exe.display()
                    ));
                }
                if clean.game_exe.is_empty() || !Path::new(&clean.game_exe).is_file() {
                    return Err(format!("Title executable not found: {}", clean.game_exe));
                }
            }
            guard.state = RunnerState::Warming;
            guard.active_pid = None;
            #[cfg(windows)]
            {
                guard.active_job = None;
                guard.active_proc = None;
            }
            guard.run_gen = run_gen;
            guard.stop_flag = Arc::clone(&stop_flag);
        }

        let cmd_args = core::build_prewarm_command(&clean, &paths, &hw);
        let prewarm_desc = match engine {
            ActiveEngine::Amd => format!(
                "Pre-warming {} shader translations & D3D12 pipelines offline (translate --pipelines)...",
                engine.version_label()
            ),
            ActiveEngine::Unified => format!(
                "Pre-warming {} shader translations & D3D12 pipelines offline (prepare-shaders --prepare-mode {})...",
                engine.version_label(),
                clean.prepare_mode
            ),
        };
        sink(UiEvent::RunnerState("warming"));
        sink(UiEvent::Log(prewarm_desc));

        if self.dry_run {
            let mgr = self.clone();
            thread::spawn(move || {
                thread::sleep(std::time::Duration::from_millis(350));
                if !stop_flag.load(Ordering::Relaxed) {
                    sink(UiEvent::Log("[preview dry-run] Pre-warm complete.".to_string()));
                }
                let should_emit = {
                    let mut guard = mgr.inner.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.run_gen == run_gen {
                        guard.state = RunnerState::Idle;
                        true
                    } else {
                        false
                    }
                };
                if should_emit {
                    sink(UiEvent::RunnerState("idle"));
                }
            });
            return Ok(());
        }

        let env_vars = core::build_env_vars(&clean, &paths, &hw);

        let mgr = self.clone();
        thread::spawn(move || {
            let _ = std::fs::create_dir_all(&paths.shader_cache_dir);
            let _ = std::fs::create_dir_all(&paths.data_dir);
            let _ = core::save_and_sync_all(&clean, &paths, &hw);

            let mut cmd = Command::new(&cmd_args[0]);
            cmd.args(&cmd_args[1..])
                .current_dir(&paths.bin_dir)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            apply_clean_leoni_env(&mut cmd, &env_vars);

            #[cfg(windows)]
            cmd.creation_flags(CREATE_NO_WINDOW);

            match cmd.spawn() {
                Ok(mut child) => {
                    let pid = child.id();
                    #[cfg(windows)]
                    let job = JobGuard::create_and_assign(&child);
                    #[cfg(windows)]
                    let proc_guard = ProcGuard::duplicate_from_child(&child);

                    {
                        let mut guard = mgr.inner.lock().unwrap_or_else(|e| e.into_inner());
                        if guard.run_gen != run_gen || stop_flag.load(Ordering::SeqCst) {
                            drop(guard);
                            #[cfg(windows)]
                            {
                                if let Some(j) = job {
                                    let _ = j.terminate();
                                }
                                if let Some(p) = proc_guard {
                                    let _ = p.terminate();
                                }
                            }
                            let _ = child.kill();
                            let _ = child.wait();
                            return;
                        }
                        guard.active_pid = Some(pid);
                        #[cfg(windows)]
                        {
                            guard.active_job = job;
                            guard.active_proc = proc_guard;
                        }
                    }

                    let err_h = child.stderr.take().map(|err_pipe| {
                        let s = sink.clone();
                        let sf = Arc::clone(&stop_flag);
                        thread::spawn(move || {
                            for line in BufReader::new(err_pipe).lines().map_while(Result::ok) {
                                if sf.load(Ordering::Relaxed) {
                                    break;
                                }
                                s(UiEvent::Log(line));
                            }
                        })
                    });
                    if let Some(out_pipe) = child.stdout.take() {
                        for line in BufReader::new(out_pipe).lines().map_while(Result::ok) {
                            if stop_flag.load(Ordering::Relaxed) {
                                break;
                            }
                            sink(UiEvent::Log(line));
                        }
                    }
                    if let Some(h) = err_h {
                        let _ = h.join();
                    }
                    let wait_res = child.wait();
                    match wait_res {
                        Ok(st) => {
                            if !stop_flag.load(Ordering::Relaxed) {
                                let code = st.code().unwrap_or(-1);
                                sink(UiEvent::Log(format!(
                                    "Pre-warm finished (exit code {code})."
                                )));
                            }
                        }
                        Err(err) => {
                            if !stop_flag.load(Ordering::Relaxed) {
                                sink(UiEvent::Log(format!("Pre-warm wait error: {err}")));
                            }
                        }
                    }
                }
                Err(err) => {
                    sink(UiEvent::Log(format!("Pre-warm error: {err}")));
                }
            }

            let should_emit = {
                let mut guard = mgr.inner.lock().unwrap_or_else(|e| e.into_inner());
                if guard.run_gen == run_gen {
                    guard.state = RunnerState::Idle;
                    guard.active_pid = None;
                    #[cfg(windows)]
                    {
                        guard.active_job = None;
                        guard.active_proc = None;
                    }
                    true
                } else {
                    false
                }
            };
            if should_emit {
                sink(UiEvent::RunnerState("idle"));
            }
        });

        Ok(())
    }
}

pub fn open_folder(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create folder {}: {e}", dir.display()))?;
    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
    }
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn job_object_stop_kills_process_tree_and_halts_logs() {
        let mgr = ProcessManager::new(false);
        let mut child = Command::new("cmd.exe")
            .args([
                "/C",
                "for /L %i in (1,1,30) do @(echo tick %i & ping -n 2 127.0.0.1 >NUL)",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .expect("spawn cmd test process");
        let pid = child.id();
        let job = JobGuard::create_and_assign(&child).expect("assign to job object");
        let proc_guard = ProcGuard::duplicate_from_child(&child).expect("dup process handle");
        let proc_check = ProcGuard::duplicate_from_child(&child).expect("dup check handle");
        let stop_flag = Arc::new(AtomicBool::new(false));
        {
            let mut guard = mgr.inner.lock().unwrap();
            guard.state = RunnerState::Running;
            guard.active_pid = Some(pid);
            guard.active_job = Some(job);
            guard.active_proc = Some(proc_guard);
            guard.run_gen = 1;
            guard.stop_flag = Arc::clone(&stop_flag);
        }

        let events = Arc::new(Mutex::new(Vec::<String>::new()));
        let ev_sink = Arc::clone(&events);
        let sink: EventSink = Arc::new(move |e| match e {
            UiEvent::Log(l) => ev_sink.lock().unwrap().push(l),
            UiEvent::ClearPendingLogs => ev_sink.lock().unwrap().push("<CLEAR>".into()),
            UiEvent::RunnerState(s) => ev_sink.lock().unwrap().push(format!("<STATE:{s}>")),
        });

        mgr.stop_game(sink).expect("stop_game succeeds");

        assert!(stop_flag.load(Ordering::SeqCst));
        assert_eq!(mgr.state(), RunnerState::Idle);
        assert!(proc_check.wait_exit(2000), "child PID {pid} must be terminated");
        let _ = child.wait();

        let logged = events.lock().unwrap();
        let stopping_pos = logged.iter().position(|l| l == "<STATE:stopping>");
        let idle_pos = logged.iter().position(|l| l == "<STATE:idle>");
        assert!(stopping_pos.is_some(), "must emit stopping state");
        assert!(idle_pos.is_some(), "must emit idle state");
        assert!(stopping_pos.unwrap() < idle_pos.unwrap());
        assert!(logged.iter().any(|l| l == "<CLEAR>"));
        assert!(logged.iter().any(|l| l.contains("Stopped runtime process tree")));
    }

    #[test]
    fn state_guards_prevent_double_launch_and_stop_reentry() {
        let mgr = ProcessManager::new(false);
        let sink: EventSink = Arc::new(|_| {});
        assert!(mgr.stop_game(sink.clone()).is_err());

        {
            let mut guard = mgr.inner.lock().unwrap();
            guard.state = RunnerState::Stopping;
        }
        assert!(mgr.stop_game(sink.clone()).is_err());

        let paths = LeoniPaths::from_root(std::path::PathBuf::from("C:/nonexistent-leoni-test"));
        let hw = HardwareProfile::detect();
        let cfg = LeoniConfig::defaults(&paths);
        assert!(mgr.launch_game(cfg.clone(), paths.clone(), hw.clone(), sink.clone()).is_err());

        {
            let mut guard = mgr.inner.lock().unwrap();
            guard.state = RunnerState::Idle;
        }
        assert!(mgr.launch_game(cfg, paths, hw, sink).is_err());
        assert_eq!(mgr.state(), RunnerState::Idle);
    }
}
