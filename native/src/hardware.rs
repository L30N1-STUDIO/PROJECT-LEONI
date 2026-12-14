use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

impl GpuVendor {
    pub fn from_vendor_id(id: u32) -> Self {
        match id {
            0x10DE => Self::Nvidia,
            0x1002 | 0x1022 => Self::Amd,
            0x8086 => Self::Intel,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActiveEngine {
    #[serde(alias = "nvidia")]
    Unified,
    #[serde(alias = "legacy-amd", alias = "legacy_amd")]
    Amd,
}

impl ActiveEngine {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unified => "unified",
            Self::Amd => "amd",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Unified => "LEONI Unified",
            Self::Amd => "LEONI Legacy AMD",
        }
    }

    pub fn version_label(self) -> &'static str {
        match self {
            Self::Unified => "LEONI Unified v3.0.0",
            Self::Amd => "LEONI Legacy AMD",
        }
    }

    pub fn binary_name(self) -> &'static str {
        match self {
            Self::Unified => "leoni-unified.exe",
            Self::Amd => "leoni-amd.exe",
        }
    }

    pub fn shader_replace_dirname(self) -> &'static str {
        match self {
            Self::Unified => "shader-replace-unified",
            Self::Amd => "shader-replace-amd",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceTier {
    HandheldIgpu,
    Entry,
    Mid,
    High,
    Flagship,
}

impl DeviceTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HandheldIgpu => "handheld",
            Self::Entry => "entry",
            Self::Mid => "mid",
            Self::High => "high",
            Self::Flagship => "flagship",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::HandheldIgpu => "Handheld / iGPU (<=6 GB)",
            Self::Entry => "Entry (8 GB)",
            Self::Mid => "Mid-Range (10-12 GB)",
            Self::High => "High-End (16 GB)",
            Self::Flagship => "Flagship (20+ GB)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub gpu_name: String,
    pub gpu_vendor: GpuVendor,
    pub gpu_vendor_id: u32,
    pub gpu_vram_mb: u64,
    pub gpu_tier: String,
    pub device_tier_label: String,
    pub all_gpus: Vec<String>,
    pub cpu_name: String,
    pub cpu_physical_cores: u32,
    pub cpu_logical_threads: u32,
    pub ram_total_mb: u64,
    pub monitor_width: u32,
    pub monitor_height: u32,
    pub monitor_hz: u32,
    pub recommended_engine: ActiveEngine,
    pub high_perf_gpu_registered: bool,
}

impl HardwareProfile {
    pub fn detect() -> Self {
        let (gpu_name, gpu_vendor_id, gpu_vram_mb, all_gpus) = detect_primary_gpu();
        let gpu_vendor = GpuVendor::from_vendor_id(gpu_vendor_id);
        let tier = classify_device_tier(&gpu_name, gpu_vram_mb);
        let gpu_tier = tier.as_str().to_string();
        let device_tier_label = tier.label().to_string();
        let cpu_name = detect_cpu_name();
        let cpu_logical_threads = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(8);
        let cpu_physical_cores =
            detect_physical_cores().unwrap_or_else(|| (cpu_logical_threads / 2).max(1));
        let ram_total_mb = detect_total_ram_mb();
        let (monitor_width, monitor_height, monitor_hz) = detect_primary_monitor();
        let recommended_engine = recommended_engine_for_vendor(gpu_vendor);

        Self {
            gpu_name,
            gpu_vendor,
            gpu_vendor_id,
            gpu_vram_mb,
            gpu_tier,
            device_tier_label,
            all_gpus,
            cpu_name,
            cpu_physical_cores,
            cpu_logical_threads,
            ram_total_mb,
            monitor_width,
            monitor_height,
            monitor_hz,
            recommended_engine,
            high_perf_gpu_registered: false,
        }
    }

    pub fn device_tier(&self) -> DeviceTier {
        classify_device_tier(&self.gpu_name, self.gpu_vram_mb)
    }

    pub fn is_ultrawide_monitor(&self) -> bool {
        let aspect = self.monitor_width as f64 / self.monitor_height.max(1) as f64;
        aspect >= 2.1
    }

    pub fn supports_dlss_sr(&self) -> bool {
        self.gpu_vendor == GpuVendor::Nvidia
            && self.gpu_name.to_ascii_uppercase().contains("RTX")
    }

    pub fn supports_dlss_fg(&self) -> bool {
        if !self.supports_dlss_sr() {
            return false;
        }
        let u = self.gpu_name.to_ascii_uppercase();
        u.contains("RTX 40")
            || u.contains("RTX 50")
            || u.contains("RTX PRO")
            || u.contains("ADA")
            || u.contains("BLACKWELL")
    }

    #[allow(dead_code)]
    pub fn supports_dlss_mfg(&self) -> bool {
        if !self.supports_dlss_sr() {
            return false;
        }
        let u = self.gpu_name.to_ascii_uppercase();
        u.contains("RTX 50") || u.contains("BLACKWELL")
    }

    pub fn supports_fsr4(&self) -> bool {
        if self.gpu_vendor != GpuVendor::Amd {
            return false;
        }
        let u = self.gpu_name.to_ascii_uppercase();
        // RDNA 2/3/4 (RX 6000 / 7000 / 9000 & Radeon 680M/780M/890M) support FSR 4 (INT8/FP8)
        u.contains("RX 9")
            || u.contains("RX 7")
            || u.contains("RX 6")
            || u.contains("780M")
            || u.contains("880M")
            || u.contains("890M")
            || u.contains("RADEON PRO W6")
            || u.contains("RADEON PRO W7")
    }
}

pub fn recommended_engine_for_vendor(_vendor: GpuVendor) -> ActiveEngine {
    // LEONI Unified v3.0.0 combines the high-throughput v3 core with full
    // runtime-gated AMD Radeon, Intel Arc, and NVIDIA GeForce support.
    ActiveEngine::Unified
}

pub fn resolve_engine(engine_mode: &str, hw: &HardwareProfile) -> ActiveEngine {
    match engine_mode.trim().to_ascii_lowercase().as_str() {
        "amd" | "legacy" | "legacy-amd" | "legacy_amd" => ActiveEngine::Amd,
        "unified" | "nvidia" => ActiveEngine::Unified,
        _ => hw.recommended_engine,
    }
}

pub fn classify_device_tier(gpu_name: &str, vram_mb: u64) -> DeviceTier {
    let u = gpu_name.to_ascii_uppercase();
    let looks_igpu = u.contains("RADEON GRAPHICS")
        || u.contains("RADEON(TM) GRAPHICS")
        || u.contains("780M")
        || u.contains("680M")
        || u.contains("880M")
        || u.contains("890M")
        || u.contains("VEGA 8")
        || u.contains("VEGA 7")
        || u.contains("UHD GRAPHICS")
        || u.contains("IRIS(R) XE")
        || u.contains("IRIS XE")
        || u.contains("VAN GOGH");
    if vram_mb <= 6_144 || (looks_igpu && vram_mb <= 8_192) {
        DeviceTier::HandheldIgpu
    } else if vram_mb <= 8_704 {
        DeviceTier::Entry
    } else if vram_mb <= 13_312 {
        DeviceTier::Mid
    } else if vram_mb <= 18_432 {
        DeviceTier::High
    } else {
        DeviceTier::Flagship
    }
}

#[allow(dead_code)]
pub fn classify_vram_tier(vram_mb: u64) -> &'static str {
    classify_device_tier("", vram_mb).as_str()
}

/// Picks the largest supported launcher resolution that fits within the user's
/// monitor bounds so DXGI borderless flip never becomes oversized (`tearing=false`).
pub fn fit_resolution_to_monitor(monitor_w: u32, monitor_h: u32) -> &'static str {
    const CANDIDATES: &[(&str, u32, u32)] = &[
        ("3840x2400", 3840, 2400),
        ("3840x2160", 3840, 2160),
        ("3440x1440", 3440, 1440),
        ("2560x1600", 2560, 1600),
        ("2560x1440", 2560, 1440),
        ("1920x1200", 1920, 1200),
        ("1920x1080", 1920, 1080),
        ("1680x1050", 1680, 1050),
        ("1664x936", 1664, 936),
        ("1280x800", 1280, 800),
        ("1280x720", 1280, 720),
    ];
    // Exact match first.
    for &(label, w, h) in CANDIDATES {
        if w == monitor_w && h == monitor_h {
            return label;
        }
    }
    // Otherwise pick the largest candidate matching aspect band that fits inside monitor.
    let mon_aspect = monitor_w as f64 / monitor_h.max(1) as f64;
    let mut best: Option<(&'static str, f64, u64)> = None;
    for &(label, w, h) in CANDIDATES {
        if w <= monitor_w && h <= monitor_h {
            let aspect = w as f64 / h as f64;
            let diff = (aspect - mon_aspect).abs();
            let area = u64::from(w) * u64::from(h);
            let better = match best {
                None => true,
                Some((_, best_diff, best_area)) => {
                    if (diff - best_diff).abs() > 0.12 {
                        diff < best_diff
                    } else {
                        area > best_area
                    }
                }
            };
            if better {
                best = Some((label, diff, area));
            }
        }
    }
    best.map(|(l, _, _)| l).unwrap_or("1920x1080")
}

/// Ensures Windows DirectX `UserGpuPreferences` sets `GpuPreference=2;` (High Performance)
/// for each existing executable so Windows never routes the game onto a laptop iGPU or power-saver tier.
#[cfg(windows)]
pub fn ensure_high_performance_gpu_preferences(exes: &[&Path]) -> bool {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
        RegCloseKey, RegCreateKeyExW, RegQueryValueExW, RegSetValueExW,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\DirectX\\UserGpuPreferences\0"
        .encode_utf16()
        .collect();
    let mut hkey: HKEY = std::ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        )
    };
    if status != ERROR_SUCCESS || hkey.is_null() {
        return false;
    }

    let desired: Vec<u16> = "GpuPreference=2;\0".encode_utf16().collect();
    let mut all_ok = true;
    for exe in exes {
        if !exe.is_file() {
            continue;
        }
        let Ok(canon) = std::fs::canonicalize(exe) else {
            continue;
        };
        let path_str = canon.to_string_lossy();
        let clean_path = path_str.strip_prefix(r"\\?\").unwrap_or(&path_str);
        let value_name: Vec<u16> = clean_path.encode_utf16().chain(std::iter::once(0)).collect();

        // Skip registry write if already set to High Performance.
        let mut buf = [0u16; 64];
        let mut byte_len = (buf.len() * 2) as u32;
        let mut kind = 0u32;
        let q = unsafe {
            RegQueryValueExW(
                hkey,
                value_name.as_ptr(),
                std::ptr::null(),
                &mut kind,
                buf.as_mut_ptr() as *mut u8,
                &mut byte_len,
            )
        };
        if q == ERROR_SUCCESS && kind == REG_SZ {
            let units = (byte_len as usize / 2).min(buf.len());
            let existing = String::from_utf16_lossy(&buf[..units]);
            if existing.contains("GpuPreference=2;") {
                continue;
            }
        }

        let s = unsafe {
            RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                desired.as_ptr() as *const u8,
                (desired.len() * 2) as u32,
            )
        };
        if s != ERROR_SUCCESS {
            all_ok = false;
        }
    }

    unsafe {
        RegCloseKey(hkey);
    }
    all_ok
}

#[cfg(not(windows))]
pub fn ensure_high_performance_gpu_preferences(_exes: &[&Path]) -> bool {
    false
}

#[cfg(windows)]
fn detect_primary_gpu() -> (String, u32, u64, Vec<String>) {
    use std::ffi::c_void;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct Luid {
        low_part: u32,
        high_part: i32,
    }

    #[repr(C)]
    struct DxgiAdapterDesc1 {
        description: [u16; 128],
        vendor_id: u32,
        device_id: u32,
        sub_sys_id: u32,
        revision: u32,
        dedicated_video_memory: usize,
        dedicated_system_memory: usize,
        shared_system_memory: usize,
        adapter_luid: Luid,
        flags: u32,
    }

    #[link(name = "dxgi")]
    unsafe extern "system" {
        fn CreateDXGIFactory1(riid: *const Guid, factory: *mut *mut c_void) -> i32;
    }

    const DXGI_ADAPTER_FLAG_SOFTWARE: u32 = 2;
    // IID_IDXGIFactory1: {770aae78-f26f-4dba-a829-253c83d1b387}
    const IID_IDXGIFACTORY1: Guid = Guid {
        data1: 0x770a_ae78,
        data2: 0xf26f,
        data3: 0x4dba,
        data4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
    };

    type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
    type EnumAdapters1Fn = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    type GetDesc1Fn = unsafe extern "system" fn(*mut c_void, *mut DxgiAdapterDesc1) -> i32;

    let mut factory: *mut c_void = std::ptr::null_mut();
    let hr = unsafe { CreateDXGIFactory1(&IID_IDXGIFACTORY1, &mut factory) };
    if hr < 0 || factory.is_null() {
        return ("Unknown GPU".to_string(), 0, 8192, Vec::new());
    }

    let mut best: Option<(String, u32, u64, u64)> = None;
    let mut all_gpus: Vec<String> = Vec::new();

    unsafe {
        let f_vtbl = *(factory as *const *const usize);
        let enum_adapters1: EnumAdapters1Fn = std::mem::transmute(*f_vtbl.add(12));
        let f_release: ReleaseFn = std::mem::transmute(*f_vtbl.add(2));

        let mut idx = 0u32;
        loop {
            let mut adapter: *mut c_void = std::ptr::null_mut();
            let hr_e = enum_adapters1(factory, idx, &mut adapter);
            if hr_e < 0 || adapter.is_null() {
                break;
            }
            let a_vtbl = *(adapter as *const *const usize);
            let get_desc1: GetDesc1Fn = std::mem::transmute(*a_vtbl.add(10));
            let a_release: ReleaseFn = std::mem::transmute(*a_vtbl.add(2));

            let mut desc: DxgiAdapterDesc1 = std::mem::zeroed();
            if get_desc1(adapter, &mut desc) >= 0 {
                let is_sw = (desc.flags & DXGI_ADAPTER_FLAG_SOFTWARE) != 0
                    || desc.vendor_id == 0x1414;
                if !is_sw {
                    let nul = desc
                        .description
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(desc.description.len());
                    let name = String::from_utf16_lossy(&desc.description[..nul])
                        .trim()
                        .to_string();
                    let vram_mb = (desc.dedicated_video_memory as u64) / (1024 * 1024);
                    let shared_mb = (desc.shared_system_memory as u64) / (1024 * 1024);
                    let score = vram_mb * 4 + shared_mb / 8;
                    if !name.is_empty() && !all_gpus.contains(&name) {
                        all_gpus.push(name.clone());
                    }
                    let take = match &best {
                        None => true,
                        Some((_, _, _, best_score)) => score > *best_score,
                    };
                    if take {
                        best = Some((name, desc.vendor_id, vram_mb, score));
                    }
                }
            }
            a_release(adapter);
            idx += 1;
            if idx >= 16 {
                break;
            }
        }
        f_release(factory);
    }

    match best {
        Some((name, vid, vram_mb, _)) => (
            if name.is_empty() {
                "Unknown GPU".to_string()
            } else {
                name
            },
            vid,
            vram_mb,
            all_gpus,
        ),
        None => ("Unknown GPU".to_string(), 0, 8192, all_gpus),
    }
}

#[cfg(not(windows))]
fn detect_primary_gpu() -> (String, u32, u64, Vec<String>) {
    ("Generic GPU".to_string(), 0, 8192, Vec::new())
}

#[cfg(windows)]
fn detect_cpu_name() -> String {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, RegCloseKey, RegOpenKeyExW, RegQueryValueExW,
    };

    let subkey: Vec<u16> = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0\0"
        .encode_utf16()
        .collect();
    let val_name: Vec<u16> = "ProcessorNameString\0".encode_utf16().collect();
    let mut hkey: HKEY = std::ptr::null_mut();
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            subkey.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        )
    };
    if open != ERROR_SUCCESS || hkey.is_null() {
        return "Unknown CPU".to_string();
    }

    let mut buf = [0u16; 256];
    let mut byte_len = (buf.len() * 2) as u32;
    let mut kind = 0u32;
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }

    if status == ERROR_SUCCESS && kind == REG_SZ {
        let units = (byte_len as usize / 2).min(buf.len());
        let nul = buf[..units].iter().position(|&c| c == 0).unwrap_or(units);
        let raw = String::from_utf16_lossy(&buf[..nul]);
        let collapsed: Vec<&str> = raw.split_whitespace().collect();
        if !collapsed.is_empty() {
            return collapsed.join(" ");
        }
    }
    "Unknown CPU".to_string()
}

#[cfg(not(windows))]
fn detect_cpu_name() -> String {
    "Unknown CPU".to_string()
}

#[cfg(windows)]
fn detect_physical_cores() -> Option<u32> {
    use windows_sys::Win32::System::SystemInformation::{
        GetLogicalProcessorInformationEx, RelationProcessorCore,
        SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
    };

    let mut len = 0u32;
    unsafe {
        GetLogicalProcessorInformationEx(RelationProcessorCore, std::ptr::null_mut(), &mut len);
    }
    if len == 0 {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    let ok = unsafe {
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            buf.as_mut_ptr() as *mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
            &mut len,
        )
    };
    if ok == 0 {
        return None;
    }

    let mut count = 0u32;
    let mut offset = 0usize;
    let total = len as usize;
    // Each entry begins with Relationship (i32) + Size (u32) = 8-byte header,
    // and RelationProcessorCore entries are smaller than the full union size.
    while offset + 8 <= total {
        let info = unsafe {
            &*(buf.as_ptr().add(offset) as *const SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX)
        };
        let entry_size = info.Size as usize;
        if entry_size < 8 || offset + entry_size > total {
            break;
        }
        if info.Relationship == RelationProcessorCore {
            count += 1;
        }
        offset += entry_size;
    }
    (count > 0).then_some(count)
}

#[cfg(not(windows))]
fn detect_physical_cores() -> Option<u32> {
    None
}

#[cfg(windows)]
fn detect_total_ram_mb() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut st: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    st.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut st) } != 0 {
        st.ullTotalPhys / (1024 * 1024)
    } else {
        16_384
    }
}

#[cfg(not(windows))]
fn detect_total_ram_mb() -> u64 {
    16_384
}

#[cfg(windows)]
fn detect_primary_monitor() -> (u32, u32, u32) {
    use windows_sys::Win32::Graphics::Gdi::{
        DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
    dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
    if unsafe { EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) } != 0
        && dm.dmPelsWidth > 0
        && dm.dmPelsHeight > 0
    {
        let hz = if dm.dmDisplayFrequency >= 24 {
            dm.dmDisplayFrequency
        } else {
            60
        };
        return (dm.dmPelsWidth, dm.dmPelsHeight, hz);
    }

    let w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1280) as u32;
    let h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(720) as u32;
    (w, h, 60)
}

#[cfg(not(windows))]
fn detect_primary_monitor() -> (u32, u32, u32) {
    (1920, 1080, 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_routing_selects_unified_for_all_gpu_vendors() {
        assert_eq!(recommended_engine_for_vendor(GpuVendor::Nvidia), ActiveEngine::Unified);
        assert_eq!(recommended_engine_for_vendor(GpuVendor::Intel), ActiveEngine::Unified);
        assert_eq!(recommended_engine_for_vendor(GpuVendor::Amd), ActiveEngine::Unified);
        assert_eq!(recommended_engine_for_vendor(GpuVendor::Other), ActiveEngine::Unified);
    }

    #[test]
    fn monitor_resolution_fitting_never_oversizes_display() {
        assert_eq!(fit_resolution_to_monitor(1920, 1080), "1920x1080");
        assert_eq!(fit_resolution_to_monitor(2560, 1440), "2560x1440");
        assert_eq!(fit_resolution_to_monitor(3440, 1440), "3440x1440");
        assert_eq!(fit_resolution_to_monitor(3840, 2160), "3840x2160");
        assert_eq!(fit_resolution_to_monitor(1366, 768), "1280x720");
    }

    #[test]
    fn live_hardware_detection_succeeds_with_sane_values() {
        let hw = HardwareProfile::detect();
        println!(
            "Detected: {} ({} MB VRAM) | {} ({}C/{}T) | {} MB RAM | {}x{} @ {} Hz",
            hw.gpu_name,
            hw.gpu_vram_mb,
            hw.cpu_name,
            hw.cpu_physical_cores,
            hw.cpu_logical_threads,
            hw.ram_total_mb,
            hw.monitor_width,
            hw.monitor_height,
            hw.monitor_hz
        );
        assert!(!hw.gpu_name.is_empty());
        assert!(hw.cpu_logical_threads >= 1);
        assert!(hw.cpu_physical_cores >= 1);
        assert!(
            hw.cpu_physical_cores * 2 >= hw.cpu_logical_threads,
            "physical core count ({}) must not undercount logical threads ({})",
            hw.cpu_physical_cores,
            hw.cpu_logical_threads
        );
        assert!(hw.ram_total_mb >= 1024);
        assert!(hw.monitor_width >= 640);
        assert!(hw.monitor_height >= 480);
    }
}
