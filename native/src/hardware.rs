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
    #[serde(
        alias = "fallback_371",
        alias = "fallback-371",
        alias = "fallback371",
        alias = "v371",
        alias = "v3.7.1",
        alias = "3.7.1",
        alias = "371",
        alias = "fallback_360",
        alias = "fallback-360",
        alias = "fallback360",
        alias = "v360",
        alias = "v3.6.0",
        alias = "3.6.0",
        alias = "360",
        alias = "amd",
        alias = "legacy",
        alias = "legacy-amd",
        alias = "legacy_amd"
    )]
    Fallback,
    #[serde(
        rename = "fallback_359",
        alias = "fallback-359",
        alias = "fallback359",
        alias = "v359",
        alias = "v3.5.9",
        alias = "3.5.9",
        alias = "359",
        alias = "fallback_358",
        alias = "fallback-358",
        alias = "fallback358",
        alias = "v358",
        alias = "v3.5.8",
        alias = "3.5.8",
        alias = "358",
        alias = "fallback_353",
        alias = "fallback-353",
        alias = "fallback353",
        alias = "v353",
        alias = "v3.5.3",
        alias = "3.5.3",
        alias = "353",
        alias = "fallback_345",
        alias = "fallback-345",
        alias = "fallback345",
        alias = "v345",
        alias = "v3.4.5",
        alias = "3.4.5",
        alias = "345",
        alias = "fallback_344",
        alias = "fallback-344",
        alias = "fallback344",
        alias = "v344",
        alias = "v3.4.4",
        alias = "3.4.4",
        alias = "344"
    )]
    Fallback359,
}

impl ActiveEngine {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unified => "unified",
            Self::Fallback => "fallback",
            Self::Fallback359 => "fallback_359",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Unified => "LEONI Unified",
            Self::Fallback => "LEONI Fallback v3.7.1",
            Self::Fallback359 => "LEONI Fallback v3.5.9",
        }
    }

    pub fn version_label(self) -> &'static str {
        match self {
            Self::Unified => "LEONI Unified v4.0.2",
            Self::Fallback => "LEONI Fallback v3.7.1",
            Self::Fallback359 => "LEONI Fallback v3.5.9",
        }
    }

    pub fn binary_name(self) -> &'static str {
        match self {
            Self::Unified => "leoni-unified.exe",
            Self::Fallback => "leoni-fallback.exe",
            Self::Fallback359 => "leoni-fallback-359.exe",
        }
    }

    pub fn shader_replace_dirname(self) -> &'static str {
        match self {
            Self::Unified => "shader-replace-unified",
            Self::Fallback => "shader-replace-fallback",
            Self::Fallback359 => "shader-replace-fallback-359",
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
    #[serde(default)]
    pub gpu_arch: String,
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
        let gpu_arch = detect_gpu_arch(gpu_vendor, &gpu_name).to_string();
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
            gpu_arch,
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

    pub fn arch_str(&self) -> &str {
        if !self.gpu_arch.is_empty() {
            &self.gpu_arch
        } else {
            detect_gpu_arch(self.gpu_vendor, &self.gpu_name)
        }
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
        matches!(self.arch_str(), "ada" | "blackwell")
    }

    #[allow(dead_code)]
    pub fn supports_dlss_mfg(&self) -> bool {
        self.supports_dlss_sr() && self.arch_str() == "blackwell"
    }

    /// Native FP8/WMMA FSR 4 hardware support (AMD RDNA 4 / RX 9000 series).
    #[allow(dead_code)]
    pub fn supports_fsr4_native(&self) -> bool {
        self.gpu_vendor == GpuVendor::Amd && self.arch_str() == "rdna4"
    }

    /// FSR 4 (FP16 / FP8) support across AMD RDNA 2/3/4 (RX 6000 / 7000 / 9000 & Radeon 680M/780M/890M).
    pub fn supports_fsr4(&self) -> bool {
        self.gpu_vendor == GpuVendor::Amd
            && matches!(self.arch_str(), "rdna2" | "rdna3" | "rdna4")
    }
}

pub fn detect_gpu_arch(vendor: GpuVendor, gpu_name: &str) -> &'static str {
    let u = gpu_name.to_ascii_uppercase();
    match vendor {
        GpuVendor::Nvidia => {
            if u.contains("RTX 50") || u.contains("BLACKWELL") {
                "blackwell"
            } else if u.contains("RTX 40") || u.contains("RTX PRO") || u.contains("ADA") {
                "ada"
            } else if u.contains("RTX 30") || u.contains("AMPERE") {
                "ampere"
            } else if u.contains("RTX 20") || u.contains("GTX 16") || u.contains("TURING") {
                "turing"
            } else {
                "other"
            }
        }
        GpuVendor::Amd => {
            if u.contains("RX 90") || u.contains("RX 9") || u.contains("RADEON AI PRO R9") {
                "rdna4"
            } else if u.contains("RX 7")
                || u.contains("780M")
                || u.contains("880M")
                || u.contains("890M")
                || u.contains("RADEON PRO W7")
            {
                "rdna3"
            } else if u.contains("RX 6") || u.contains("680M") || u.contains("RADEON PRO W6") {
                "rdna2"
            } else if u.contains("RX 5") {
                "rdna1"
            } else {
                "other"
            }
        }
        GpuVendor::Intel => {
            if u.contains("ARC") {
                "arc"
            } else {
                "other"
            }
        }
        GpuVendor::Other => "other",
    }
}

pub fn recommended_engine_for_vendor(_vendor: GpuVendor) -> ActiveEngine {
    // LEONI Unified v4.0.0 supports AMD Radeon, Intel Arc, and NVIDIA GeForce via one runtime.
    ActiveEngine::Unified
}

pub fn resolve_engine(engine_mode: &str, hw: &HardwareProfile) -> ActiveEngine {
    match engine_mode.trim().to_ascii_lowercase().as_str() {
        "fallback_359" | "fallback-359" | "fallback359" | "v359" | "v3.5.9" | "3.5.9" | "359"
        | "fallback_358" | "fallback-358" | "fallback358" | "v358" | "v3.5.8" | "3.5.8" | "358"
        | "fallback_353" | "fallback-353" | "fallback353" | "v353" | "v3.5.3" | "3.5.3" | "353"
        | "fallback_345" | "fallback-345" | "fallback345" | "v345" | "v3.4.5" | "3.4.5" | "345"
        | "fallback_344" | "fallback-344" | "fallback344" | "v344" | "v3.4.4" | "3.4.4" | "344" => {
            ActiveEngine::Fallback359
        }
        "fallback" | "fallback_371" | "fallback-371" | "fallback371" | "v371" | "v3.7.1"
        | "3.7.1" | "371" | "fallback_360" | "fallback-360" | "fallback360" | "v360" | "v3.6.0"
        | "3.6.0" | "360" | "amd" | "legacy" | "legacy-amd" | "legacy_amd" => {
            ActiveEngine::Fallback
        }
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcSetupCheck {
    pub id: &'static str,
    pub title: &'static str,
    pub status: &'static str, // "ok" | "warn" | "info"
    pub detail: String,
    pub fix_label: Option<&'static str>,
    pub needs_reboot: bool,
}

#[cfg(windows)]
fn read_hklm_dword(subkey: &str, value_name: &str) -> Option<u32> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD, RegCloseKey, RegOpenKeyExW,
        RegQueryValueExW,
    };

    let sub: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let val: Vec<u16> = value_name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut hkey: HKEY = std::ptr::null_mut();
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            sub.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        )
    };
    if open != ERROR_SUCCESS || hkey.is_null() {
        return None;
    }
    let mut data: u32 = 0;
    let mut byte_len = std::mem::size_of::<u32>() as u32;
    let mut kind = 0u32;
    let q = unsafe {
        RegQueryValueExW(
            hkey,
            val.as_ptr(),
            std::ptr::null(),
            &mut kind,
            &mut data as *mut u32 as *mut u8,
            &mut byte_len,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }
    (q == ERROR_SUCCESS && kind == REG_DWORD).then_some(data)
}

#[cfg(windows)]
fn read_hklm_string(subkey: &str, value_name: &str) -> Option<String> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, RegCloseKey, RegOpenKeyExW, RegQueryValueExW,
    };

    let sub: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let val: Vec<u16> = value_name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut hkey: HKEY = std::ptr::null_mut();
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            sub.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        )
    };
    if open != ERROR_SUCCESS || hkey.is_null() {
        return None;
    }
    let mut buf = [0u16; 256];
    let mut byte_len = (buf.len() * 2) as u32;
    let mut kind = 0u32;
    let q = unsafe {
        RegQueryValueExW(
            hkey,
            val.as_ptr(),
            std::ptr::null(),
            &mut kind,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }
    if q == ERROR_SUCCESS && kind == REG_SZ {
        let units = (byte_len as usize / 2).min(buf.len());
        let nul = buf[..units].iter().position(|&c| c == 0).unwrap_or(units);
        return Some(String::from_utf16_lossy(&buf[..nul]).trim().to_string());
    }
    None
}

#[cfg(windows)]
fn detect_amd_ulps_enabled() -> Option<bool> {
    let base = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut found_amd = false;
    let mut any_enabled = false;
    for idx in 0..16 {
        let sub = format!("{base}\\{idx:04}");
        let Some(provider) = read_hklm_string(&sub, "ProviderName") else {
            continue;
        };
        let u = provider.to_ascii_uppercase();
        if u.contains("AMD") || u.contains("ADVANCED MICRO DEVICES") {
            found_amd = true;
            if read_hklm_dword(&sub, "EnableUlps") == Some(1) {
                any_enabled = true;
            }
        }
    }
    found_amd.then_some(any_enabled)
}

#[cfg(windows)]
fn detect_pagefile_gb() -> Option<f64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut st: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    st.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut st) } != 0 {
        let page_bytes = st.ullTotalPageFile.saturating_sub(st.ullTotalPhys);
        Some(page_bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else {
        None
    }
}

#[cfg(windows)]
fn detect_free_disk_gb(path: &Path) -> Option<f64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let probe = if path.exists() {
        path
    } else {
        path.parent().filter(|p| p.exists()).unwrap_or_else(|| Path::new("C:\\"))
    };
    let wide: Vec<u16> = probe
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut free_avail: u64 = 0;
    let mut total: u64 = 0;
    let mut total_free: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_avail,
            &mut total,
            &mut total_free,
        )
    };
    (ok != 0).then_some(free_avail as f64 / (1024.0 * 1024.0 * 1024.0))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RamSmbiosInfo {
    dimm_count: usize,
    mem_type: &'static str,
    configured_mts: u32,
    rated_mts: u32,
}

fn smbios_mem_type_name(code: u8) -> &'static str {
    match code {
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x1E => "LPDDR4",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        _ => "RAM",
    }
}

/// Parses a raw SMBIOS `RSMB` firmware blob (`GetSystemFirmwareTable`) and
/// summarizes populated Type 17 Memory Device entries.
fn parse_smbios_ram(raw: &[u8]) -> Option<RamSmbiosInfo> {
    if raw.len() < 8 {
        return None;
    }
    let table_len = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;
    let data = &raw[8..8 + table_len.min(raw.len() - 8)];
    let mut off = 0usize;
    let mut dimm_count = 0usize;
    let mut mem_type = "RAM";
    let mut configured_mts = 0u32;
    let mut rated_mts = 0u32;

    while off + 4 <= data.len() {
        let stype = data[off];
        let slen = data[off + 1] as usize;
        if slen < 4 || off + slen > data.len() {
            break;
        }
        if stype == 127 {
            break;
        }
        if stype == 17 && slen >= 0x17 {
            let size_raw = u16::from_le_bytes([data[off + 0x0C], data[off + 0x0D]]);
            let populated = size_raw != 0 && size_raw != 0xFFFF;
            if populated {
                dimm_count += 1;
                let t = smbios_mem_type_name(data[off + 0x12]);
                if t != "RAM" {
                    mem_type = t;
                }
                let mut rated = u32::from(u16::from_le_bytes([data[off + 0x15], data[off + 0x16]]));
                if rated == 0xFFFF && slen >= 0x58 {
                    rated = u32::from_le_bytes([
                        data[off + 0x54],
                        data[off + 0x55],
                        data[off + 0x56],
                        data[off + 0x57],
                    ]);
                }
                let mut cfg = if slen >= 0x22 {
                    u32::from(u16::from_le_bytes([data[off + 0x20], data[off + 0x21]]))
                } else {
                    0
                };
                if cfg == 0xFFFF && slen >= 0x5C {
                    cfg = u32::from_le_bytes([
                        data[off + 0x58],
                        data[off + 0x59],
                        data[off + 0x5A],
                        data[off + 0x5B],
                    ]);
                }
                if cfg == 0 {
                    cfg = rated;
                }
                if cfg > 0 {
                    configured_mts = if configured_mts == 0 { cfg } else { configured_mts.min(cfg) };
                }
                if rated > rated_mts {
                    rated_mts = rated;
                }
            }
        }
        // Advance past formatted structure and null-terminated string set.
        let mut next = off + slen;
        while next + 1 < data.len() {
            if data[next] == 0 && data[next + 1] == 0 {
                next += 2;
                break;
            }
            next += 1;
        }
        if next <= off {
            break;
        }
        off = next;
    }

    (dimm_count > 0).then_some(RamSmbiosInfo {
        dimm_count,
        mem_type,
        configured_mts,
        rated_mts,
    })
}

fn evaluate_ram_check(info: &RamSmbiosInfo) -> (&'static str, String) {
    let speed_str = if info.configured_mts > 0 {
        format!("{} {} MT/s", info.mem_type, info.configured_mts)
    } else {
        info.mem_type.to_string()
    };
    if info.dimm_count == 1 {
        return (
            "warn",
            format!(
                "Single-channel RAM detected (1 populated DIMM, {speed_str}). Adding a matching second stick for dual-channel bandwidth reduces dense-city CPU/memory stalls."
            ),
        );
    }
    if info.configured_mts > 0 && info.rated_mts > info.configured_mts + 200 {
        return (
            "warn",
            format!(
                "{} DIMMs of {} running at {} MT/s (rated {} MT/s). Enable XMP/DOCP/EXPO in BIOS for full memory bandwidth.",
                info.dimm_count, info.mem_type, info.configured_mts, info.rated_mts
            ),
        );
    }
    if info.mem_type == "DDR4" && info.configured_mts > 0 && info.configured_mts <= 2666 {
        return (
            "warn",
            format!(
                "{} DIMMs of DDR4 running at {} MT/s (stock JEDEC). Enable XMP/DOCP in BIOS if your kit is rated 3200-3600 MT/s.",
                info.dimm_count, info.configured_mts
            ),
        );
    }
    if info.mem_type == "DDR5" && info.configured_mts > 0 && info.configured_mts <= 4800 {
        return (
            "info",
            format!(
                "{} DIMMs of DDR5 running at {} MT/s (JEDEC base). Enable EXPO/XMP in BIOS if your kit supports higher speeds.",
                info.dimm_count, info.configured_mts
            ),
        );
    }
    (
        "ok",
        format!(
            "{} populated DIMMs detected ({speed_str}, multi-channel active).",
            info.dimm_count
        ),
    )
}

#[cfg(windows)]
fn detect_ram_smbios() -> Option<RamSmbiosInfo> {
    use windows_sys::Win32::System::SystemInformation::GetSystemFirmwareTable;
    const RSMB: u32 = u32::from_be_bytes(*b"RSMB");
    let needed = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
    if needed < 8 || needed > 4 * 1024 * 1024 {
        return None;
    }
    let mut buf = vec![0u8; needed as usize];
    let got = unsafe { GetSystemFirmwareTable(RSMB, 0, buf.as_mut_ptr().cast(), needed) };
    if got < 8 {
        return None;
    }
    buf.truncate(got as usize);
    parse_smbios_ram(&buf)
}

/// Probes `D3D12_FEATURE_D3D12_OPTIONS16::GPUUploadHeapSupported` via dynamic
/// `d3d12.dll` lookup (<5 ms, zero extra crate dependencies). Returns `Some(true)`
/// when ReBAR / Smart Access Memory GPU Upload Heaps are active, `Some(false)`
/// when unsupported/disabled, or `None` if system `d3d12.dll` does not recognize
/// `OPTIONS16`.
#[cfg(windows)]
fn detect_rebar_gpu_upload_heap() -> Option<bool> {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::FreeLibrary;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }
    #[repr(C)]
    struct D3D12Options16 {
        dynamic_depth_bias_supported: i32,
        gpu_upload_heap_supported: i32,
    }

    const IID_ID3D12_DEVICE: Guid = Guid {
        data1: 0x1898_19f1,
        data2: 0x1db6,
        data3: 0x4b57,
        data4: [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7],
    };
    const D3D_FEATURE_LEVEL_11_0: u32 = 0xB000;
    const D3D12_FEATURE_D3D12_OPTIONS16: i32 = 45;

    let dll: Vec<u16> = "d3d12.dll\0".encode_utf16().collect();
    let module = unsafe { LoadLibraryW(dll.as_ptr()) };
    if module.is_null() {
        return None;
    }
    let result = (|| -> Option<bool> {
        let proc = unsafe { GetProcAddress(module, b"D3D12CreateDevice\0".as_ptr()) }?;
        type CreateDeviceFn = unsafe extern "system" fn(
            *mut c_void,
            u32,
            *const Guid,
            *mut *mut c_void,
        ) -> i32;
        let create_device: CreateDeviceFn = unsafe { std::mem::transmute(proc) };
        let mut device: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            create_device(
                std::ptr::null_mut(),
                D3D_FEATURE_LEVEL_11_0,
                &IID_ID3D12_DEVICE,
                &mut device,
            )
        };
        if hr < 0 || device.is_null() {
            return None;
        }
        // ID3D12Device vtable: 0..2 IUnknown, 3..6 ID3D12Object, 7..12 device methods,
        // 13 CheckFeatureSupport(this, feature, data, data_size) -> HRESULT.
        let vtbl = unsafe { *(device as *const *const usize) };
        type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
        type CheckFeatureFn = unsafe extern "system" fn(*mut c_void, i32, *mut c_void, u32) -> i32;
        let release: ReleaseFn = unsafe { std::mem::transmute(*vtbl.add(2)) };
        let check_feature: CheckFeatureFn = unsafe { std::mem::transmute(*vtbl.add(13)) };

        let mut opts = D3D12Options16 {
            dynamic_depth_bias_supported: 0,
            gpu_upload_heap_supported: 0,
        };
        let feat_hr = unsafe {
            check_feature(
                device,
                D3D12_FEATURE_D3D12_OPTIONS16,
                (&raw mut opts).cast(),
                std::mem::size_of::<D3D12Options16>() as u32,
            )
        };
        unsafe { release(device) };
        (feat_hr >= 0).then_some(opts.gpu_upload_heap_supported != 0)
    })();
    unsafe { FreeLibrary(module) };
    result
}

#[cfg(windows)]
pub fn run_pc_setup_checks(hw: &HardwareProfile, cache_dir: &Path) -> Vec<PcSetupCheck> {
    let mut checks = Vec::new();

    // 1. GPU TDR Timeout (60s prevents false 0x887A0005/0007 resets during heavy PSO/streaming bursts)
    let tdr_delay = read_hklm_dword(
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "TdrDelay",
    )
    .unwrap_or(2);
    let tdr_ddi = read_hklm_dword(
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "TdrDdiDelay",
    )
    .unwrap_or(5);
    if tdr_delay >= 60 && tdr_ddi >= 60 {
        checks.push(PcSetupCheck {
            id: "tdr",
            title: "GPU Driver Timeout (TDR)",
            status: "ok",
            detail: format!("TdrDelay={tdr_delay}s, TdrDdiDelay={tdr_ddi}s (protected against long shader/streaming stalls)."),
            fix_label: None,
            needs_reboot: false,
        });
    } else {
        checks.push(PcSetupCheck {
            id: "tdr",
            title: "GPU Driver Timeout (TDR)",
            status: "warn",
            detail: format!("Windows default TDR ({tdr_delay}s / {tdr_ddi}s) can trigger 0x887A0005/0007 GPU resets on heavy frames. Raise both to 60s."),
            fix_label: Some("Apply TDR 60s"),
            needs_reboot: true,
        });
    }

    // 2. Windows Multi-Plane Overlay (MPO)
    let mpo = read_hklm_dword(r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode");
    if mpo == Some(5) {
        checks.push(PcSetupCheck {
            id: "mpo",
            title: "Windows Multi-Plane Overlay (MPO)",
            status: "ok",
            detail: "MPO is disabled (OverlayTestMode=5). Borderless flip and VRR presentation stay clear of DWM plane stalls.".to_string(),
            fix_label: None,
            needs_reboot: false,
        });
    } else {
        checks.push(PcSetupCheck {
            id: "mpo",
            title: "Windows Multi-Plane Overlay (MPO)",
            status: if hw.gpu_vendor == GpuVendor::Amd { "warn" } else { "info" },
            detail: "MPO is currently active. Disabling MPO (OverlayTestMode=5) eliminates 1s borderless stalls and 0x887A0007 driver resets on AMD RDNA 2/3 and multi-display setups.".to_string(),
            fix_label: Some("Disable MPO"),
            needs_reboot: true,
        });
    }

    // 3. AMD Radeon ULPS (Ultra Low Power State)
    if hw.gpu_vendor == GpuVendor::Amd {
        match detect_amd_ulps_enabled() {
            Some(true) => checks.push(PcSetupCheck {
                id: "ulps",
                title: "AMD Radeon ULPS Power Saving",
                status: "warn",
                detail: "EnableUlps=1 is active on your AMD display adapter. Disabling ULPS prevents clock-gating freezes and 0x887A0007 GPU resets during long gameplay sessions.".to_string(),
                fix_label: Some("Disable ULPS"),
                needs_reboot: true,
            }),
            Some(false) => checks.push(PcSetupCheck {
                id: "ulps",
                title: "AMD Radeon ULPS Power Saving",
                status: "ok",
                detail: "EnableUlps=0 on AMD display adapter (clock-gating sleep disabled for stable pacing).".to_string(),
                fix_label: None,
                needs_reboot: false,
            }),
            None => {}
        }
    }

    // 4. Windows Pagefile / Virtual Memory
    if let Some(page_gb) = detect_pagefile_gb() {
        let ram_gb = hw.ram_total_mb as f64 / 1024.0;
        let low_commit = page_gb < 12.0 && ram_gb <= 34.0;
        checks.push(PcSetupCheck {
            id: "pagefile",
            title: "Windows Virtual Memory (Pagefile)",
            status: if low_commit { "warn" } else { "ok" },
            detail: if low_commit {
                format!("{page_gb:.1} GB pagefile with {ram_gb:.0} GB RAM. Increase Windows system-managed pagefile to at least 16 GB to prevent commit-limit crashes.")
            } else {
                format!("{page_gb:.1} GB pagefile available alongside {ram_gb:.0} GB physical RAM.")
            },
            fix_label: None,
            needs_reboot: false,
        });
    }

    // 5. High Performance GPU Preference
    checks.push(PcSetupCheck {
        id: "gpu_pref",
        title: "Windows High-Performance GPU",
        status: if hw.high_perf_gpu_registered { "ok" } else { "warn" },
        detail: if hw.high_perf_gpu_registered {
            format!("Registered GpuPreference=2 for LEONI executables ({}).", hw.gpu_name)
        } else {
            "Could not register Windows High-Performance GPU preference automatically.".to_string()
        },
        fix_label: None,
        needs_reboot: false,
    });

    // 6. Shader Cache Drive Free Space
    if let Some(free_gb) = detect_free_disk_gb(cache_dir) {
        let ok = free_gb >= 10.0;
        checks.push(PcSetupCheck {
            id: "disk_space",
            title: "Shader Cache Drive Free Space",
            status: if ok { "ok" } else { "warn" },
            detail: format!(
                "{free_gb:.1} GB free on cache volume ({}).{}",
                cache_dir.display(),
                if ok { "" } else { " Keep at least 10 GB free for shader/PSO caches." }
            ),
            fix_label: None,
            needs_reboot: false,
        });
    }

    // 7. Resizable BAR / AMD Smart Access Memory (D3D12 GPU Upload Heap)
    match detect_rebar_gpu_upload_heap() {
        Some(true) => checks.push(PcSetupCheck {
            id: "rebar",
            title: "Resizable BAR / Smart Access Memory",
            status: "ok",
            detail: "GPUUploadHeapSupported=true (ReBAR/SAM active). Fast dedicated VRAM copy-queue path is active by default (LARP_HEAP_DIRECT=submit opt-in).".to_string(),
            fix_label: None,
            needs_reboot: false,
        }),
        Some(false) => checks.push(PcSetupCheck {
            id: "rebar",
            title: "Resizable BAR / Smart Access Memory",
            status: "warn",
            detail: "GPUUploadHeapSupported=false. Enable Above 4G Decoding and Resizable BAR / Smart Access Memory in BIOS for faster RAM-to-VRAM streaming.".to_string(),
            fix_label: None,
            needs_reboot: false,
        }),
        None => checks.push(PcSetupCheck {
            id: "rebar",
            title: "Resizable BAR / Smart Access Memory",
            status: "info",
            detail: "System D3D12 did not report OPTIONS16 directly (Agility SDK checks GPUUploadHeapSupported on game launch). Ensure Above 4G Decoding and ReBAR/SAM are enabled in BIOS.".to_string(),
            fix_label: None,
            needs_reboot: false,
        }),
    }

    // 8. System RAM Channels & XMP/DOCP/EXPO Speed (SMBIOS Type 17)
    if let Some(ram) = detect_ram_smbios() {
        let (status, detail) = evaluate_ram_check(&ram);
        checks.push(PcSetupCheck {
            id: "ram_xmp",
            title: "System RAM Channels & Speed (XMP/EXPO)",
            status,
            detail,
            fix_label: None,
            needs_reboot: false,
        });
    }

    checks
}

#[cfg(not(windows))]
pub fn run_pc_setup_checks(_hw: &HardwareProfile, _cache_dir: &Path) -> Vec<PcSetupCheck> {
    Vec::new()
}

#[cfg(windows)]
pub fn apply_pc_setup_fix(fix_id: &str, hw: &HardwareProfile) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let (script, msg) = match fix_id {
        "tdr" => (
            r"$k='HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers'; if(!(Test-Path $k)){New-Item -Path $k -Force | Out-Null}; Set-ItemProperty -Path $k -Name TdrDelay -Type DWord -Value 60; Set-ItemProperty -Path $k -Name TdrDdiDelay -Type DWord -Value 60",
            "Set TdrDelay=60 and TdrDdiDelay=60. Restart Windows for the new GPU timeout to take effect.",
        ),
        "mpo" => (
            r"$k='HKLM:\SOFTWARE\Microsoft\Windows\Dwm'; if(!(Test-Path $k)){New-Item -Path $k -Force | Out-Null}; Set-ItemProperty -Path $k -Name OverlayTestMode -Type DWord -Value 5",
            "Disabled Windows MPO (OverlayTestMode=5). Restart Windows for the display compositor change to take effect.",
        ),
        "ulps" => {
            if hw.gpu_vendor != GpuVendor::Amd {
                return Err("AMD ULPS fix only applies to AMD Radeon GPUs.".to_string());
            }
            (
                r"$b='HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'; Get-ChildItem $b -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -match '^\d{4}$' } | ForEach-Object { $p=(Get-ItemProperty $_.PSPath -Name ProviderName -ErrorAction SilentlyContinue).ProviderName; if($p -match 'AMD|Advanced Micro Devices'){ Set-ItemProperty -Path $_.PSPath -Name EnableUlps -Type DWord -Value 0 -ErrorAction SilentlyContinue } }",
                "Disabled AMD ULPS (EnableUlps=0). Restart Windows to apply the driver setting.",
            )
        }
        other => return Err(format!("Unknown PC setup fix: {other}")),
    };

    let escaped = script.replace('\'', "''");
    let outer = format!(
        "try {{ $p = Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop -ArgumentList '-NoProfile','-NonInteractive','-Command','{escaped}' }} catch {{ exit 1223 }}; if (-not $p) {{ exit 1223 }}; exit $p.ExitCode"
    );
    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &outer,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Failed to start PowerShell: {e}"))?;

    if !status.success() {
        return Err("Administrator approval was canceled or the registry update failed.".to_string());
    }
    Ok(msg.to_string())
}

#[cfg(not(windows))]
pub fn apply_pc_setup_fix(_fix_id: &str, _hw: &HardwareProfile) -> Result<String, String> {
    Err("Windows PC Setup fixes are only supported on Windows.".to_string())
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
    fn fallback_engine_aliases_and_metadata_resolve_to_v360_and_v359() {
        let mut hw = HardwareProfile::detect();
        hw.recommended_engine = ActiveEngine::Unified;

        assert_eq!(resolve_engine("auto", &hw), ActiveEngine::Unified);
        assert_eq!(resolve_engine("unified", &hw), ActiveEngine::Unified);
        assert_eq!(resolve_engine("nvidia", &hw), ActiveEngine::Unified);
        assert_eq!(ActiveEngine::Unified.version_label(), "LEONI Unified v4.0.2");
        assert_eq!(ActiveEngine::Unified.binary_name(), "leoni-unified.exe");
        assert_eq!(ActiveEngine::Unified.shader_replace_dirname(), "shader-replace-unified");

        for alias in [
            "fallback",
            "fallback_371",
            "fallback-371",
            "fallback371",
            "v371",
            "v3.7.1",
            "3.7.1",
            "371",
            "fallback_360",
            "fallback-360",
            "fallback360",
            "v360",
            "v3.6.0",
            "3.6.0",
            "360",
            "amd",
            "legacy",
            "legacy-amd",
            "legacy_amd",
        ] {
            assert_eq!(
                resolve_engine(alias, &hw),
                ActiveEngine::Fallback,
                "alias '{alias}' must resolve to ActiveEngine::Fallback"
            );
            let deserialized: ActiveEngine = serde_json::from_str(&format!("\"{alias}\""))
                .unwrap_or_else(|e| panic!("serde alias '{alias}' failed: {e}"));
            assert_eq!(deserialized, ActiveEngine::Fallback);
        }
        assert_eq!(ActiveEngine::Fallback.as_str(), "fallback");
        assert_eq!(ActiveEngine::Fallback.display_name(), "LEONI Fallback v3.7.1");
        assert_eq!(ActiveEngine::Fallback.version_label(), "LEONI Fallback v3.7.1");
        assert_eq!(ActiveEngine::Fallback.binary_name(), "leoni-fallback.exe");
        assert_eq!(ActiveEngine::Fallback.shader_replace_dirname(), "shader-replace-fallback");

        for alias in [
            "fallback_359",
            "fallback-359",
            "fallback359",
            "v359",
            "v3.5.9",
            "3.5.9",
            "359",
            "fallback_358",
            "fallback-358",
            "fallback358",
            "v358",
            "v3.5.8",
            "3.5.8",
            "358",
            "fallback_353",
            "fallback-353",
            "fallback353",
            "v353",
            "v3.5.3",
            "3.5.3",
            "353",
            "fallback_345",
            "fallback-345",
            "fallback345",
            "v345",
            "v3.4.5",
            "3.4.5",
            "345",
            "fallback_344",
            "fallback-344",
            "fallback344",
            "v344",
            "v3.4.4",
            "3.4.4",
            "344",
        ] {
            assert_eq!(
                resolve_engine(alias, &hw),
                ActiveEngine::Fallback359,
                "alias '{alias}' must resolve to ActiveEngine::Fallback359"
            );
            let deserialized: ActiveEngine = serde_json::from_str(&format!("\"{alias}\""))
                .unwrap_or_else(|e| panic!("serde alias '{alias}' failed: {e}"));
            assert_eq!(deserialized, ActiveEngine::Fallback359);
        }
        assert_eq!(ActiveEngine::Fallback359.as_str(), "fallback_359");
        assert_eq!(ActiveEngine::Fallback359.display_name(), "LEONI Fallback v3.5.9");
        assert_eq!(ActiveEngine::Fallback359.version_label(), "LEONI Fallback v3.5.9");
        assert_eq!(ActiveEngine::Fallback359.binary_name(), "leoni-fallback-359.exe");
        assert_eq!(
            ActiveEngine::Fallback359.shader_replace_dirname(),
            "shader-replace-fallback-359"
        );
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
    fn gpu_architecture_and_fsr4_native_detection_distinguish_rdna2_from_rdna4() {
        assert_eq!(detect_gpu_arch(GpuVendor::Amd, "AMD Radeon RX 6800"), "rdna2");
        assert_eq!(detect_gpu_arch(GpuVendor::Amd, "AMD Radeon RX 7900 XTX"), "rdna3");
        assert_eq!(detect_gpu_arch(GpuVendor::Amd, "AMD Radeon RX 9070 XT"), "rdna4");
        assert_eq!(detect_gpu_arch(GpuVendor::Nvidia, "NVIDIA GeForce RTX 5090"), "blackwell");
        assert_eq!(detect_gpu_arch(GpuVendor::Nvidia, "NVIDIA GeForce RTX 4080"), "ada");
        assert_eq!(detect_gpu_arch(GpuVendor::Nvidia, "NVIDIA GeForce RTX 3080"), "ampere");
        assert_eq!(detect_gpu_arch(GpuVendor::Nvidia, "NVIDIA GeForce RTX 2080 Ti"), "turing");
        assert_eq!(detect_gpu_arch(GpuVendor::Intel, "Intel(R) Arc(TM) B580 Graphics"), "arc");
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
        let checks = run_pc_setup_checks(&hw, std::path::Path::new("."));
        assert!(checks.iter().any(|c| c.id == "rebar"));
        for c in &checks {
            if c.id == "rebar" || c.id == "ram_xmp" {
                println!("PC Setup [{}] ({}): {}", c.id, c.status, c.detail);
            }
        }
    }

    #[test]
    fn smbios_type17_parser_detects_dimms_ddr_gen_and_xmp_warnings() {
        fn make_type17(size_mb: u16, mem_type: u8, rated: u16, configured: u16) -> Vec<u8> {
            let mut rec = vec![0u8; 0x24];
            rec[0] = 17;
            rec[1] = 0x24;
            rec[0x0C..0x0E].copy_from_slice(&size_mb.to_le_bytes());
            rec[0x12] = mem_type;
            rec[0x15..0x17].copy_from_slice(&rated.to_le_bytes());
            rec[0x20..0x22].copy_from_slice(&configured.to_le_bytes());
            rec.extend_from_slice(&[0, 0]); // empty string-set terminator
            rec
        }
        fn wrap_rsmb(body: &[u8]) -> Vec<u8> {
            let mut raw = vec![0u8, 3, 2, 0];
            raw.extend_from_slice(&(body.len() as u32).to_le_bytes());
            raw.extend_from_slice(body);
            raw
        }

        // Empty slot + 2 populated DDR4-3200 sticks -> ok.
        let mut body = Vec::new();
        body.extend_from_slice(&make_type17(0, 0x1A, 0, 0));
        body.extend_from_slice(&make_type17(16384, 0x1A, 3200, 3200));
        body.extend_from_slice(&make_type17(16384, 0x1A, 3200, 3200));
        let info = parse_smbios_ram(&wrap_rsmb(&body)).expect("parsed 2 DIMMs");
        assert_eq!(info.dimm_count, 2);
        assert_eq!(info.mem_type, "DDR4");
        assert_eq!(info.configured_mts, 3200);
        assert_eq!(evaluate_ram_check(&info).0, "ok");

        // 2 DDR4 sticks stuck at 2133 MT/s JEDEC -> warn XMP.
        let mut body_jedec = Vec::new();
        body_jedec.extend_from_slice(&make_type17(16384, 0x1A, 3200, 2133));
        body_jedec.extend_from_slice(&make_type17(16384, 0x1A, 3200, 2133));
        let info_jedec = parse_smbios_ram(&wrap_rsmb(&body_jedec)).unwrap();
        assert_eq!(evaluate_ram_check(&info_jedec).0, "warn");

        // Single DIMM DDR5-6000 -> warn single-channel.
        let info_single = parse_smbios_ram(&wrap_rsmb(&make_type17(16384, 0x22, 6000, 6000))).unwrap();
        assert_eq!(info_single.dimm_count, 1);
        assert_eq!(evaluate_ram_check(&info_single).0, "warn");

        // Truncated / empty VM SMBIOS -> None without panic.
        assert_eq!(parse_smbios_ram(&[]), None);
        assert_eq!(parse_smbios_ram(&wrap_rsmb(&make_type17(0, 0x1A, 0, 0))), None);
    }
}
