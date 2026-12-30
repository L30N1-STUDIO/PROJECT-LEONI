use crate::hardware::{
    ActiveEngine, DeviceTier, GpuVendor, HardwareProfile, fit_resolution_to_monitor, resolve_engine,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const CONFIG_SCHEMA_VERSION: u32 = 8;

pub const ENGINE_MODES: &[&str] = &["auto", "unified", "fallback", "fallback_359"];
pub const CONSOLES: &[&str] = &["series-x", "series-s", "ps5-pro"];
pub const RESOLUTIONS: &[&str] = &[
    "auto",
    "3840x2400",
    "3840x2160",
    "3440x1440",
    "2560x1600",
    "2560x1440",
    "1920x1200",
    "1920x1080",
    "1680x1050",
    "1664x936",
    "1280x800",
    "1280x720",
];
pub const UPSCALERS: &[&str] = &["off", "dlss", "fsr", "xess"];
pub const UPSCALER_MODES: &[&str] = &[
    "native",
    "ultra quality",
    "quality",
    "balanced",
    "performance",
    "ultra performance",
];
pub const SCALING_MODES: &[&str] = &["1/1", "5/6", "3/4", "2/3"];
pub const FSR_VERSIONS: &[&str] = &["4", "3", "auto"];
pub const RT_MODES: &[&str] = &["on", "no_shadows", "gi_only", "off"];
pub const GRAPHICS_PRESETS: &[&str] = &["default", "default_lod", "cpu_boost", "uq_smooth", "uq_balanced", "uq_high", "low", "medium", "high", "ultra"];
pub const SHARPENING_LEVELS: &[&str] = &[
    "off", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1",
];
pub const FRAME_GEN_MODES: &[&str] = &["off", "anr", "dlss", "fsr", "xess", "mvfg"];
pub const FG_MULTIPLIERS: &[u32] = &[2, 3, 4, 5, 6];
pub const ANR_PATHS: &[&str] = &["auto", "packed", "portable", "dp4a", "coopmat"];
pub const DEFER_LIST_MODES: &[&str] = &["auto", "0", "1"];
pub const FPS_CAPS: &[u32] = &[20, 30, 40, 60, 90, 120, 144, 240];
pub const DISPLAY_MODES: &[&str] = &["borderless", "windowed"];
pub const TEXTURE_DETAILS: &[&str] = &["full", "1 level down", "2 levels down"];
pub const CONTROLS_MODES: &[&str] = &["auto", "mnk", "pad"];
pub const PROCESS_PRIORITIES: &[&str] = &["above_normal", "normal"];
pub const PANEL_SCALES: &[&str] = &["75%", "100%", "125%", "150%", "200%"];
pub const PANEL_POSITIONS: &[&str] = &["top-left", "top-right", "bottom-left", "bottom-right"];
pub const MENU_SCALES: &[&str] = &[
    "75%", "80%", "85%", "90%", "95%", "100%", "105%", "110%", "115%",
];
pub const OVERLAY_OPACITIES: &[&str] = &[
    "40%", "45%", "50%", "55%", "60%", "65%", "70%", "75%", "80%", "85%", "90%", "95%", "100%",
];
pub const OVERLAY_THEMES: &[&str] = &[
    "leoni", "obsidian", "ember", "vice", "ocean", "leonida", "paper",
];
pub const PERF_OVERLAY_MODES: &[&str] = &["full", "compact", "off"];
pub const GAME_LANGUAGES: &[&str] = &[
    "auto", "en-US", "fr-FR", "de-DE", "it-IT", "es-ES", "es-MX", "pt-BR", "pt-PT", "ru-RU",
    "pl-PL", "ko-KR", "zh-CN", "zh-TW",
];
pub const DRAW_SCALES: &[&str] = &[
    "20%", "30%", "40%", "50%", "60%", "70%", "80%", "90%", "100%", "125%", "150%",
];
pub const DENSITY_SCALES: &[&str] = &[
    "0%", "10%", "25%", "40%", "50%", "65%", "75%", "85%", "100%", "125%", "150%",
];
pub const PREPARE_MODES: &[&str] = &["full", "balanced", "fast"];
pub const DS_INPUT_MODES: &[&str] = &["auto", "native", "sdl"];
pub const DS_TRIGGER_STRENGTHS: &[&str] = &["strong", "medium", "weak", "off"];
pub const DS_LIGHTBAR_MODES: &[&str] = &[
    "dynamic", "off", "blue", "red", "amber", "magenta", "white",
];
pub const HDR_PEAK_VALUES: &[&str] = &[
    "default", "400", "500", "600", "700", "800", "900", "1000", "1100", "1200", "1300", "1400",
    "1500", "1600", "1700", "1800", "1900", "2000", "2500", "3000", "4000",
];
pub const HDR_LEVEL_VALUES: &[&str] = &[
    "default", "0", "5", "10", "15", "20", "25", "30", "35", "40", "45", "50", "55", "60", "65",
    "70", "75", "80", "85", "90", "95", "100",
];
pub const HDR_PAPER_WHITE_VALUES: &[&str] = &[
    "default", "80", "100", "120", "150", "180", "203", "250", "300", "400", "500",
];
pub const UPSCALER_SHARPENERS: &[&str] = &["rcas", "cas", "nis"];
pub const RT_DENOISE_MODES: &[&str] = &["off", "subtle", "balanced", "strong"];
pub const TAA_MODES: &[&str] = &["default", "0", "1", "2"];
pub const MOTION_BLUR_MODES: &[&str] = &["default", "on", "off"];
pub const MOTION_BLUR_LIMITS: &[&str] = &["default", "4", "8", "12", "16", "24", "32"];
pub const MOTION_BLUR_SCALES: &[&str] = &["default", "0.25", "0.5", "0.75", "1", "1.5", "2"];
pub const PERF_ALERT_MODES: &[&str] = &["auto", "always", "off"];
pub const NEURAL_RENDERING_SCALES: &[&str] = &["100%", "75%", "50%", "25%"];
pub const DLSS_PRESETS: &[&str] = &["default", "M", "L", "K", "J", "E", "D", "C", "B", "A"];
pub const DLSS_INT8_MODES: &[&str] = &[
    "off",
    "auto-precision",
    "auto-performance",
    "m-int8",
    "m-perf",
    "l-int8",
    "l-perf",
];
pub const REFLEX_MODES: &[&str] = &["default", "off", "on", "boost"];
pub const SL_REFLEX_SLEEP_MODES: &[&str] = &["auto", "on", "off"];
pub const REFLEX_CPU_SLEEP_MODES: &[&str] = &["auto", "always", "never"];
pub const DLSS_KEEP_SR_MODES: &[&str] = &["auto", "on", "off"];
pub const FRAME_WARP_REACHES: &[&str] = &["1.0", "1.5", "1.9", "2.5", "3.0", "4.0"];
pub const DEDICATED_PRESENT_QUEUE_MODES: &[&str] = &["auto", "on", "off"];
pub const CPU_CORE_MODES: &[&str] = &["auto", "fast", "ccd", "primary", "title", "free"];
pub const STICK_SENSITIVITIES: &[&str] = &[
    "25%", "50%", "60%", "70%", "80%", "90%", "100%", "110%", "120%", "130%", "140%", "150%",
    "175%", "200%",
];
pub const STICK_CURVES: &[&str] = &["linear", "quadratic"];
pub const TEX_DRAIN_BUDGET_VALUES: &[&str] = &["auto", "0", "0.5", "1.0", "1.5", "2.0", "3.0", "4.0"];
pub const TEX_DRAIN_FRAME_BUDGET_VALUES: &[&str] = &["auto", "0", "1.0", "2.0", "3.0", "4.0", "6.0", "8.0"];
pub const TRI_AUTO_ON_OFF: &[&str] = &["auto", "on", "off"];
pub const ADAPTIVE_CULL_MODES: &[&str] = &["off", "subtle", "balanced", "aggressive"];
pub const RAGE_QUALITY_CHOICES: &[&str] = &["default", "low", "medium", "high", "ultra"];
pub const RAGE_SWITCH_CHOICES: &[&str] = &["default", "off", "on"];
pub const RAGE_SS_SHADOW_CHOICES: &[&str] = &["default", "0", "1", "2", "3"];
pub const RAGE_LOD_CHOICES: &[&str] = &["default", "0.25", "0.5", "0.75", "1", "1.5", "2", "4"];
pub const RAGE_CULL_CHOICES: &[&str] = &["default", "0", "0.5", "1", "2", "4"];

fn default_schema_version() -> u32 {
    CONFIG_SCHEMA_VERSION
}

fn default_rt_mode() -> String {
    "on".to_string()
}

fn default_graphics_preset() -> String {
    "default".to_string()
}

fn default_true() -> bool {
    true
}

fn default_100_pct() -> String {
    "100%".to_string()
}

fn default_auto() -> String {
    "auto".to_string()
}

fn default_str_default() -> String {
    "default".to_string()
}

fn default_full() -> String {
    "full".to_string()
}

fn default_strong() -> String {
    "strong".to_string()
}

fn default_dynamic() -> String {
    "dynamic".to_string()
}

fn default_subrender_workers() -> u32 {
    0
}

fn default_rcas() -> String {
    "rcas".to_string()
}

fn default_off() -> String {
    "off".to_string()
}

fn default_frame_warp_reach() -> String {
    "1.9".to_string()
}

fn default_linear() -> String {
    "linear".to_string()
}

fn default_top_left() -> String {
    "top-left".to_string()
}

fn default_80_pct() -> String {
    "80%".to_string()
}

fn default_leoni() -> String {
    "leoni".to_string()
}

fn default_update_repo() -> String {
    crate::updater::DEFAULT_UPDATE_REPO.to_string()
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LeoniConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_auto")]
    pub engine_mode: String,
    pub preset: String,
    pub game_exe: String,
    pub anr_dir: String,
    pub fsr_dir: String,
    #[serde(default)]
    pub dlss_dir: String,
    #[serde(default)]
    pub xess_dir: String,
    #[serde(default)]
    pub mods_dir: String,
    pub console: String,
    pub resolution: String,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub scaling_mode: String,
    pub fsr_version: String,
    #[serde(default = "default_rt_mode")]
    pub rt_mode: String,
    #[serde(default = "default_graphics_preset")]
    pub graphics_preset: String,
    pub sharpening: String,
    pub frame_gen_mode: String,
    pub fg_multiplier: u32,
    pub anr_path: String,
    pub anr_scene_cut: bool,
    pub fps_cap: u32,
    pub display_mode: String,
    pub tearing: bool,
    #[serde(default)]
    pub vsync: bool,
    #[serde(default)]
    pub hdr: bool,
    #[serde(default = "default_str_default")]
    pub hdr_peak_brightness: String,
    #[serde(default = "default_str_default")]
    pub hdr_black_level: String,
    #[serde(default = "default_str_default")]
    pub hdr_brightness: String,
    #[serde(default = "default_str_default")]
    pub hdr_paper_white: String,
    #[serde(default = "default_str_default")]
    pub gamma: String,
    #[serde(default = "default_auto")]
    pub perf_alerts: String,
    #[serde(default = "default_str_default")]
    pub taa: String,
    #[serde(default = "default_rcas")]
    pub upscaler_sharpener: String,
    #[serde(default = "default_str_default")]
    pub motion_blur: String,
    #[serde(default = "default_str_default")]
    pub motion_blur_limit: String,
    #[serde(default = "default_str_default")]
    pub motion_blur_scale: String,
    #[serde(default)]
    pub rain_fix: bool,
    #[serde(default)]
    pub ray_reconstruction: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub ray_reconstruction_opt_out: bool,
    #[serde(default = "default_off")]
    pub rt_denoise: String,
    #[serde(default)]
    pub neural_rendering: bool,
    #[serde(default = "default_100_pct")]
    pub neural_rendering_scale: String,
    #[serde(default = "default_str_default")]
    pub dlss_preset: String,
    #[serde(default = "default_off")]
    pub dlss_int8: String,
    #[serde(default)]
    pub dlss_int8_fg: bool,
    #[serde(default = "default_auto")]
    pub dlss_keep_sr: String,
    #[serde(default)]
    pub use_mfg_unlocker: bool,
    #[serde(default = "default_str_default")]
    pub reflex_mode: String,
    #[serde(default = "default_auto")]
    pub sl_reflex_sleep: String,
    #[serde(default = "default_auto")]
    pub reflex_cpu_sleep: String,
    #[serde(default)]
    pub frame_catch_up: bool,
    #[serde(default)]
    pub pingpong_exchange: bool,
    #[serde(default)]
    pub frame_warp: bool,
    #[serde(default = "default_frame_warp_reach")]
    pub frame_warp_reach: String,
    #[serde(default = "default_true")]
    pub frame_warp_with_fg: bool,
    #[serde(default)]
    pub submit_ahead: bool,
    #[serde(default = "default_true")]
    pub defer_close: bool,
    #[serde(default = "default_true")]
    pub release_held: bool,
    #[serde(default = "default_true")]
    pub view_mirror: bool,
    #[serde(default = "default_true")]
    pub scoped_barriers: bool,
    #[serde(default = "default_true")]
    pub batch_detile: bool,
    #[serde(default = "default_true")]
    pub residency_priority: bool,
    #[serde(default = "default_true")]
    pub copy_slab_reuse: bool,
    #[serde(default = "default_true")]
    pub lighting_split: bool,
    #[serde(default = "default_true")]
    pub p11_split: bool,
    #[serde(default)]
    pub instance_list_guard: bool,
    #[serde(default)]
    pub async_close: bool,
    #[serde(default = "default_auto")]
    pub dedicated_present_queue: String,
    #[serde(default = "default_auto")]
    pub cpu_cores: String,
    #[serde(default)]
    pub audio_mmcss: bool,
    #[serde(default)]
    pub adaptive_mip_limits: bool,
    #[serde(default)]
    pub dstorage_workers: u32,
    #[serde(default)]
    pub ultrawide: bool,
    #[serde(default = "default_true")]
    pub perf_overlay: bool,
    #[serde(default = "default_full")]
    pub perf_overlay_mode: String,
    #[serde(default = "default_100_pct")]
    pub panel_scale: String,
    #[serde(default = "default_top_left")]
    pub panel_position: String,
    #[serde(default = "default_100_pct")]
    pub menu_scale: String,
    #[serde(default = "default_80_pct")]
    pub overlay_opacity: String,
    #[serde(default = "default_leoni")]
    pub overlay_theme: String,
    #[serde(default)]
    pub hide_pipeline_banner: bool,
    #[serde(default = "default_auto")]
    pub game_language: String,
    #[serde(default)]
    pub first_person: bool,
    #[serde(default = "default_str_default")]
    pub first_person_fov: String,
    #[serde(default = "default_100_pct")]
    pub draw_scale: String,
    #[serde(default = "default_100_pct")]
    pub crowd_density: String,
    #[serde(default = "default_100_pct")]
    pub traffic_density: String,
    #[serde(default = "default_true")]
    pub depth_of_field: bool,
    #[serde(default = "default_true")]
    pub vignette: bool,
    #[serde(default = "default_true")]
    pub aim_vignette: bool,
    #[serde(default = "default_true")]
    pub dark_edges: bool,
    #[serde(default = "default_true")]
    pub heat_haze: bool,
    #[serde(default = "default_true")]
    pub async_compute: bool,
    #[serde(default)]
    pub weather_fix: bool,
    #[serde(default = "default_subrender_workers")]
    pub subrender_workers: u32,
    #[serde(default = "default_auto")]
    pub defer_lists: String,
    #[serde(default)]
    pub lazy_pipelines: bool,
    #[serde(default = "default_full")]
    pub prepare_mode: String,
    #[serde(default = "default_auto")]
    pub mip_bias: String,
    #[serde(default)]
    pub kept_mips_mb: u32,
    #[serde(default)]
    pub card_budget_mb: u32,
    #[serde(default)]
    pub dstorage_cache_gb: u32,
    #[serde(default = "default_true")]
    pub dstorage_store_zlib: bool,
    #[serde(default)]
    pub gpu_crash_diagnostics: bool,
    #[serde(default)]
    pub disable_native_mods: bool,
    #[serde(default = "default_auto")]
    pub ds_input: String,
    #[serde(default = "default_true")]
    pub ds_triggers: bool,
    #[serde(default = "default_strong")]
    pub ds_trigger_strength: String,
    #[serde(default = "default_true")]
    pub ds_haptics: bool,
    #[serde(default = "default_dynamic")]
    pub ds_lightbar: String,
    #[serde(default)]
    pub ultimate_edition: bool,
    #[serde(default)]
    pub bonus_content_pack: bool,
    pub antilag2: bool,
    pub even_pacing: bool,
    pub pipeline_wait_ms: u32,
    pub pipeline_grace_frames: u32,
    pub keep_drawn_pipelines: bool,
    #[serde(default = "default_true")]
    pub keep_world_load: bool,
    pub audio_lock: bool,
    pub texture_at_cache: bool,
    pub copy_memo: bool,
    pub wait_spin_us: u32,
    pub dstorage_staging_mb: u32,
    pub process_priority: String,
    pub texture_detail: String,
    pub stream_budget_mb: u32,
    pub controls_mode: String,
    #[serde(default = "default_100_pct")]
    pub left_stick_sensitivity: String,
    #[serde(default = "default_linear")]
    pub left_stick_curve: String,
    #[serde(default = "default_100_pct")]
    pub right_stick_sensitivity: String,
    #[serde(default = "default_linear")]
    pub right_stick_curve: String,
    pub skip_intro: bool,
    pub extra_switches: String,
    // Auto-update settings (GitHub Releases)
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub auto_update: bool,
    #[serde(default = "default_update_repo")]
    pub update_repo: String,
    // v4.0.0 engine performance & audio tuning knobs
    #[serde(default)]
    pub adaptive_city_cull: bool,
    #[serde(default = "default_off")]
    pub adaptive_city_cull_mode: String,
    #[serde(default = "default_auto")]
    pub tex_drain_budget_ms: String,
    #[serde(default = "default_auto")]
    pub tex_drain_frame_budget_ms: String,
    #[serde(default = "default_auto")]
    pub amd_geom_fast_fp: String,
    #[serde(default = "default_auto")]
    pub amd_safe_hw_fp: String,
    #[serde(default = "default_auto")]
    pub rt_rehydrate_fast_trace: String,
    #[serde(default = "default_auto")]
    pub audio_async: String,
    #[serde(default)]
    pub audio_buffer_ms: u32,
    #[serde(default)]
    pub custom_env: String,
    // Curated RAGE [untested] graphics & RT overrides ("default" inherits preset/console)
    #[serde(default = "default_str_default")]
    pub rage_rt_directional_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_rt_local_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_rt_lod_light_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_rt_dynamic_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_bvh_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_directional_shadow_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_local_shadow_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_shadow_soft_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_shadow_grass_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_shadow_long_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_shadow_particle_shadows: String,
    #[serde(default = "default_str_default")]
    pub rage_directional_screen_space_shadow_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_global_illumination_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_lighting_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_reflection_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_mirror_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_volumetrics_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_water_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_water_reflection_ssr: String,
    #[serde(default = "default_str_default")]
    pub rage_lod_scale: String,
    #[serde(default = "default_str_default")]
    pub rage_grass_lod: String,
    #[serde(default = "default_str_default")]
    pub rage_small_cull_threshold: String,
    #[serde(default = "default_str_default")]
    pub rage_tree_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_tessellation: String,
    #[serde(default = "default_str_default")]
    pub rage_particle_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_decal_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_hair_simulation_quality: String,
    #[serde(default = "default_str_default")]
    pub rage_vrs_enabled: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvaluatedPreset {
    pub key: &'static str,
    pub label: String,
    pub title: &'static str,
    pub console_tag: &'static str,
    pub scale_tag: String,
    pub fg_tag: String,
    pub summary: String,
    pub fit: &'static str,       // "recommended" | "good" | "heavy"
    pub fit_label: &'static str, // "Recommended" | "Good Fit" | "Heavy"
    pub reason: String,
    pub score: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct HealthCheck {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct LeoniPaths {
    pub root_dir: PathBuf,
    pub bin_dir: PathBuf,
    pub unified_runtime_exe: PathBuf,
    pub fallback_runtime_exe: PathBuf,
    pub fallback_359_runtime_exe: PathBuf,
    pub nvidia_runtime_exe: PathBuf,
    pub unified_shader_replace_dir: PathBuf,
    pub fallback_shader_replace_dir: PathBuf,
    pub fallback_359_shader_replace_dir: PathBuf,
    pub nvidia_shader_replace_dir: PathBuf,
    pub d3d12_dir: PathBuf,
    pub default_anr_dir: PathBuf,
    pub default_fsr_dir: PathBuf,
    pub default_dlss_dir: PathBuf,
    pub default_xess_dir: PathBuf,
    pub default_mods_dir: PathBuf,
    pub default_game_exe: PathBuf,
    pub config_path: PathBuf,
    pub leoni_home: PathBuf,
    pub data_dir: PathBuf,
    pub shader_cache_dir: PathBuf,
    pub webview2_data_dir: PathBuf,
    pub settings_ini_path: PathBuf,
    pub menu_style_ini_path: PathBuf,
    #[allow(dead_code)]
    pub controls_ini_path: PathBuf,
}

fn find_default_game_exe(_root: &Path) -> PathBuf {
    PathBuf::new()
}

impl LeoniPaths {
    pub fn discover() -> Self {
        if let Ok(explicit) = env::var("LEONI_ROOT") {
            let p = PathBuf::from(explicit);
            if p.is_dir() {
                return Self::from_root(p);
            }
        }

        let mut candidates = Vec::new();
        if let Ok(exe) = env::current_exe()
            && let Some(dir) = exe.parent()
        {
            candidates.push(dir.to_path_buf());
            for anc in dir.ancestors().skip(1).take(5) {
                candidates.push(anc.to_path_buf());
            }
        }
        if let Ok(cwd) = env::current_dir() {
            candidates.push(cwd.clone());
            for anc in cwd.ancestors().skip(1).take(4) {
                candidates.push(anc.to_path_buf());
            }
        }

        for dir in &candidates {
            if dir.join("bin").join("leoni-unified.exe").is_file()
                || dir.join("bin").join("leoni-fallback.exe").is_file()
                || dir.join("bin").join("leoni-fallback-359.exe").is_file()
                || dir.join("bin").join("leoni-nvidia.exe").is_file()
                || dir.join("bin").join("leoni-runtime.exe").is_file()
                || dir.join("leoni-config.json").is_file()
                || dir.join("native").join("Cargo.toml").is_file()
            {
                return Self::from_root(dir.clone());
            }
        }

        let fallback = env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        Self::from_root(fallback)
    }

    pub fn from_root(root: PathBuf) -> Self {
        let bin_dir = root.join("bin");
        let unified_runtime_exe = bin_dir.join("leoni-unified.exe");
        let fallback_runtime_exe = bin_dir.join("leoni-fallback.exe");
        let fallback_359_runtime_exe = bin_dir.join("leoni-fallback-359.exe");
        let nvidia_runtime_exe = bin_dir.join("leoni-nvidia.exe");
        let unified_shader_replace_dir = bin_dir.join("shader-replace-unified");
        let fallback_shader_replace_dir = bin_dir.join("shader-replace-fallback");
        let fallback_359_shader_replace_dir = bin_dir.join("shader-replace-fallback-359");
        let nvidia_shader_replace_dir = bin_dir.join("shader-replace-nvidia");
        let d3d12_dir = bin_dir.join("D3D12");
        let default_anr_dir = root.join("anr");
        let default_fsr_dir = bin_dir.join("fsr");
        let default_dlss_dir = bin_dir.join("dlss");
        let default_xess_dir = bin_dir.join("xess");
        let default_mods_dir = root.join("mods");
        let default_game_exe = find_default_game_exe(&root);
        let config_path = root.join("leoni-config.json");
        let local_app_data = env::var("LOCALAPPDATA").unwrap_or_default();
        let leoni_home = if local_app_data.is_empty() {
            root.join(".leoni-home")
        } else {
            PathBuf::from(local_app_data).join("leoni")
        };
        let data_dir = leoni_home.join("data");
        let sibling_cache = root.parent().unwrap_or(&root).join("LEONI-Cache");
        let shader_cache_dir = env::var("LEONI_CACHE_DIR")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                if sibling_cache.is_dir() {
                    sibling_cache
                } else {
                    leoni_home.join("cache")
                }
            });
        let webview2_data_dir = leoni_home.join("webview2");
        let settings_ini_path = data_dir.join("7952987A").join("settings.ini");
        let menu_style_ini_path = data_dir.join("7952987A").join("menu_style.ini");
        let controls_ini_path = bin_dir.join("controls.ini");

        Self {
            root_dir: root,
            bin_dir,
            unified_runtime_exe,
            fallback_runtime_exe,
            fallback_359_runtime_exe,
            nvidia_runtime_exe,
            unified_shader_replace_dir,
            fallback_shader_replace_dir,
            fallback_359_shader_replace_dir,
            nvidia_shader_replace_dir,
            d3d12_dir,
            default_anr_dir,
            default_fsr_dir,
            default_dlss_dir,
            default_xess_dir,
            default_mods_dir,
            default_game_exe,
            config_path,
            leoni_home,
            data_dir,
            shader_cache_dir,
            webview2_data_dir,
            settings_ini_path,
            menu_style_ini_path,
            controls_ini_path,
        }
    }

    pub fn runtime_exe_for(&self, engine: ActiveEngine) -> &Path {
        match engine {
            ActiveEngine::Unified => {
                if self.unified_runtime_exe.is_file() || !self.nvidia_runtime_exe.is_file() {
                    &self.unified_runtime_exe
                } else {
                    &self.nvidia_runtime_exe
                }
            }
            ActiveEngine::Fallback => &self.fallback_runtime_exe,
            ActiveEngine::Fallback359 => &self.fallback_359_runtime_exe,
        }
    }

    pub fn shader_replace_dir_for(&self, engine: ActiveEngine) -> &Path {
        match engine {
            ActiveEngine::Fallback => &self.fallback_shader_replace_dir,
            ActiveEngine::Fallback359 => &self.fallback_359_shader_replace_dir,
            ActiveEngine::Unified => {
                if self.unified_shader_replace_dir.is_dir() {
                    &self.unified_shader_replace_dir
                } else if self.fallback_shader_replace_dir.is_dir() {
                    &self.fallback_shader_replace_dir
                } else if self.fallback_359_shader_replace_dir.is_dir() {
                    &self.fallback_359_shader_replace_dir
                } else if self.nvidia_shader_replace_dir.is_dir() {
                    &self.nvidia_shader_replace_dir
                } else {
                    &self.unified_shader_replace_dir
                }
            }
        }
    }

    pub fn launcher_exe(&self) -> PathBuf {
        self.root_dir.join("LEONI.exe")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.leoni_home.join("logs")
    }

    pub fn saves_dir(&self) -> PathBuf {
        self.data_dir.join("7952987A").join("saves")
    }
}

pub fn evaluate_presets_for_hardware(hw: &HardwareProfile) -> Vec<EvaluatedPreset> {
    let tier = hw.device_tier();
    let vram_gb = ((hw.gpu_vram_mb as f64) / 1024.0).round().max(1.0) as u64;
    let mon_w = hw.monitor_width;
    let mon_h = hw.monitor_height;
    let mon_hz = hw.monitor_hz;
    let high_hz = mon_hz >= 100;
    let ultra_hz = mon_hz >= 140;
    let is_uw = hw.is_ultrawide_monitor();
    let weak_cpu = hw.cpu_physical_cores <= 4;

    let up_name = if hw.supports_dlss_sr() {
        "DLSS"
    } else if hw.gpu_vendor == GpuVendor::Intel {
        "XeSS"
    } else if hw.supports_fsr4() {
        "FSR 4"
    } else {
        "FSR 3.1"
    };
    let fg_2x_name = if hw.supports_dlss_fg() {
        "DLSS FG 2X"
    } else {
        "ANR 2X"
    };
    let auto_console = if tier <= DeviceTier::Entry {
        "Series S"
    } else {
        "Series X"
    };
    let auto_res = if tier == DeviceTier::HandheldIgpu {
        "1280x720"
    } else {
        fit_resolution_to_monitor(mon_w, mon_h)
    };

    struct Spec {
        key: &'static str,
        title: &'static str,
        console_tag: &'static str,
        res_w: u32,
        res_h: u32,
        is_ultrawide: bool,
        min_tier: DeviceTier,
        ideal_min_tier: DeviceTier,
        uses_fg: bool,
        fg_mult: u32,
        is_native: bool,
        scale_tag: String,
        fg_tag: String,
        summary: String,
    }

    let specs = vec![
        Spec {
            key: "series-s-720-handheld",
            title: "Handheld / iGPU 720p Smooth",
            console_tag: "Series S",
            res_w: 1280,
            res_h: 720,
            is_ultrawide: false,
            min_tier: DeviceTier::HandheldIgpu,
            ideal_min_tier: DeviceTier::HandheldIgpu,
            uses_fg: false,
            fg_mult: 1,
            is_native: false,
            scale_tag: format!("0.67x {up_name} 720p"),
            fg_tag: "FG Off".to_string(),
            summary: format!(
                "Lightweight Series S profile at 1280x720 with {up_name} Quality, -2 texture levels, and 4 GB stream cap for handhelds, iGPUs, and 4 to 6 GB GPUs."
            ),
        },
        Spec {
            key: "series-s-1080-light",
            title: "Series S 8 GB Friendly",
            console_tag: "Series S",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::HandheldIgpu,
            ideal_min_tier: DeviceTier::Entry,
            uses_fg: false,
            fg_mult: 1,
            is_native: false,
            scale_tag: format!("0.67x {up_name}"),
            fg_tag: "FG Off".to_string(),
            summary: format!(
                "Lighter Series S world profile at 1080p with {up_name} Quality, -1 texture level, and safe 5.5 GB stream budget for 8 GB cards."
            ),
        },
        Spec {
            key: "series-x-1080-balanced",
            title: "1080p Sharp Balanced",
            console_tag: "Series X",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::Entry,
            ideal_min_tier: DeviceTier::Mid,
            uses_fg: false,
            fg_mult: 1,
            is_native: false,
            scale_tag: format!("0.77x {up_name} UQ"),
            fg_tag: "FG Off".to_string(),
            summary: format!(
                "Crisp 1080p Ultra Quality upscaling ({up_name}) with Full Hardware RT, full textures, and low-stutter frame pacing."
            ),
        },
        Spec {
            key: "series-x-1080-fluid-fg",
            title: "1080p Fluid 60+ FPS",
            console_tag: "Series X",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::Entry,
            ideal_min_tier: DeviceTier::Mid,
            uses_fg: true,
            fg_mult: 2,
            is_native: false,
            scale_tag: format!("0.77x {up_name} UQ"),
            fg_tag: fg_2x_name.to_string(),
            summary: format!(
                "1080p {up_name} Ultra Quality paired with {fg_2x_name} for smooth high-refresh play without sacrificing texture fidelity."
            ),
        },
        Spec {
            key: "series-x-1080-native",
            title: "1080p Native Pure",
            console_tag: "Series X",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::Mid,
            ideal_min_tier: DeviceTier::High,
            uses_fg: false,
            fg_mult: 1,
            is_native: true,
            scale_tag: "1/1 Native".to_string(),
            fg_tag: "FG Off".to_string(),
            summary: "Unscaled 1920x1080 1/1 render with Hardware RT Tier 1.1, full textures, and live F10 upscaler and Frame Gen hooks.".to_string(),
        },
        Spec {
            key: "series-x-1080-anr2x",
            title: "1080p Native AA + ANR 2X",
            console_tag: "Series X",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::Mid,
            ideal_min_tier: DeviceTier::High,
            uses_fg: true,
            fg_mult: 2,
            is_native: true,
            scale_tag: format!("1.0x {up_name} AA"),
            fg_tag: "ANR 2X".to_string(),
            summary: format!(
                "Full 1920x1080 {up_name} Native AA (zero downscaling) feeding native ANR V.B20 2X neural frame generation."
            ),
        },
        Spec {
            key: "ps5-pro-1080-sharp",
            title: "PS5 Pro 1080p Ultra Quality",
            console_tag: "PS5 Pro",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::Mid,
            ideal_min_tier: DeviceTier::High,
            uses_fg: false,
            fg_mult: 1,
            is_native: false,
            scale_tag: format!("0.77x {up_name} UQ"),
            fg_tag: "FG Off".to_string(),
            summary: format!(
                "PS5 Pro detail tier at 1080p with {up_name} Ultra Quality, Full Hardware RT, denser foliage, and full textures."
            ),
        },
        Spec {
            key: "ps5-pro-1080-fluid-fg",
            title: "PS5 Pro 1080p Fluid + FG 2X",
            console_tag: "PS5 Pro",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::Mid,
            ideal_min_tier: DeviceTier::High,
            uses_fg: true,
            fg_mult: 2,
            is_native: false,
            scale_tag: format!("0.77x {up_name} UQ"),
            fg_tag: fg_2x_name.to_string(),
            summary: format!(
                "PS5 Pro detail tier at 1080p with {up_name} Ultra Quality and {fg_2x_name} for high-refresh smoothness."
            ),
        },
        Spec {
            key: "ps5-pro-1440-sharp",
            title: "PS5 Pro 1440p QHD Quality",
            console_tag: "PS5 Pro",
            res_w: 2560,
            res_h: 1440,
            is_ultrawide: false,
            min_tier: DeviceTier::High,
            ideal_min_tier: DeviceTier::High,
            uses_fg: false,
            fg_mult: 1,
            is_native: false,
            scale_tag: format!("0.67x {up_name} 1440p"),
            fg_tag: "FG Off".to_string(),
            summary: format!(
                "PS5 Pro detail tier at 2560x1440 with {up_name} Quality upscaling and Full Hardware RT for 16 GB+ GPUs."
            ),
        },
        Spec {
            key: "ps5-pro-1440-fluid-fg",
            title: "PS5 Pro 1440p Fluid + FG 2X",
            console_tag: "PS5 Pro",
            res_w: 2560,
            res_h: 1440,
            is_ultrawide: false,
            min_tier: DeviceTier::High,
            ideal_min_tier: DeviceTier::Flagship,
            uses_fg: true,
            fg_mult: 2,
            is_native: false,
            scale_tag: format!("0.67x {up_name} 1440p"),
            fg_tag: fg_2x_name.to_string(),
            summary: format!(
                "PS5 Pro detail tier at 1440p QHD paired with {up_name} Quality and {fg_2x_name} for 16 GB+ GPUs."
            ),
        },
        Spec {
            key: "ps5-pro-4k-upscaled",
            title: "PS5 Pro 4K UHD + FG 2X",
            console_tag: "PS5 Pro",
            res_w: 3840,
            res_h: 2160,
            is_ultrawide: false,
            min_tier: DeviceTier::High,
            ideal_min_tier: DeviceTier::Flagship,
            uses_fg: true,
            fg_mult: 2,
            is_native: false,
            scale_tag: format!("0.58x {up_name} 4K"),
            fg_tag: fg_2x_name.to_string(),
            summary: format!(
                "PS5 Pro detail tier at 3840x2160 4K with {up_name} Balanced upscaling and {fg_2x_name} for flagship GPUs."
            ),
        },
        Spec {
            key: "series-x-1080-anr3x",
            title: "1080p Native AA + ANR 3X",
            console_tag: "Series X",
            res_w: 1920,
            res_h: 1080,
            is_ultrawide: false,
            min_tier: DeviceTier::High,
            ideal_min_tier: DeviceTier::High,
            uses_fg: true,
            fg_mult: 3,
            is_native: true,
            scale_tag: format!("1.0x {up_name} AA"),
            fg_tag: "ANR 3X".to_string(),
            summary: format!(
                "Full 1080p {up_name} Native AA paired with ANR V.B20 3X frame generation for 144 Hz+ monitors."
            ),
        },
        Spec {
            key: "series-x-1440-sharp",
            title: "1440p QHD Quality",
            console_tag: "Series X",
            res_w: 2560,
            res_h: 1440,
            is_ultrawide: false,
            min_tier: DeviceTier::Mid,
            ideal_min_tier: DeviceTier::Mid,
            uses_fg: false,
            fg_mult: 1,
            is_native: false,
            scale_tag: format!("0.67x {up_name} 1440p"),
            fg_tag: "FG Off".to_string(),
            summary: format!(
                "2560x1440 QHD output with {up_name} Quality upscaling, Full Hardware RT, and full texture detail."
            ),
        },
        Spec {
            key: "series-x-1440-fluid-fg",
            title: "1440p QHD Fluid 60+ FPS",
            console_tag: "Series X",
            res_w: 2560,
            res_h: 1440,
            is_ultrawide: false,
            min_tier: DeviceTier::Mid,
            ideal_min_tier: DeviceTier::High,
            uses_fg: true,
            fg_mult: 2,
            is_native: false,
            scale_tag: format!("0.67x {up_name} 1440p"),
            fg_tag: fg_2x_name.to_string(),
            summary: format!(
                "2560x1440 QHD with {up_name} Quality upscaling and {fg_2x_name} for smooth high-refresh 1440p gameplay."
            ),
        },
        Spec {
            key: "series-x-1440-native",
            title: "1440p Native Pure",
            console_tag: "Series X",
            res_w: 2560,
            res_h: 1440,
            is_ultrawide: false,
            min_tier: DeviceTier::High,
            ideal_min_tier: DeviceTier::Flagship,
            uses_fg: false,
            fg_mult: 1,
            is_native: true,
            scale_tag: "1/1 1440p".to_string(),
            fg_tag: "FG Off".to_string(),
            summary: "Unscaled 2560x1440 Xbox Series X output with Hardware RT Tier 1.1 for 16 GB+ GPUs.".to_string(),
        },
        Spec {
            key: "series-x-uw1440-sharp",
            title: "Ultrawide 3440x1440 Sharp",
            console_tag: "Series X",
            res_w: 3440,
            res_h: 1440,
            is_ultrawide: true,
            min_tier: DeviceTier::Mid,
            ideal_min_tier: DeviceTier::High,
            uses_fg: false,
            fg_mult: 1,
            is_native: false,
            scale_tag: format!("0.67x {up_name} 21:9"),
            fg_tag: "FG Off".to_string(),
            summary: format!(
                "3440x1440 21:9 ultrawide output with {up_name} Quality upscaling and built-in aspect support."
            ),
        },
        Spec {
            key: "series-x-4k-upscaled",
            title: "4K UHD + Frame Gen 2X",
            console_tag: "Series X",
            res_w: 3840,
            res_h: 2160,
            is_ultrawide: false,
            min_tier: DeviceTier::High,
            ideal_min_tier: DeviceTier::Flagship,
            uses_fg: true,
            fg_mult: 2,
            is_native: false,
            scale_tag: format!("0.58x {up_name} 4K"),
            fg_tag: fg_2x_name.to_string(),
            summary: format!(
                "3840x2160 4K output with {up_name} Balanced upscaling and {fg_2x_name} for flagship GPUs."
            ),
        },
    ];

    let mut out = Vec::with_capacity(specs.len() + 1);
    out.push(EvaluatedPreset {
        key: "auto-recommended",
        label: format!(
            "Auto-Recommended for This PC ({auto_console} {auto_res}, {up_name})"
        ),
        title: "Recommended for This PC",
        console_tag: auto_console,
        scale_tag: format!("{auto_res} {up_name}"),
        fg_tag: "Auto Tuned".to_string(),
        summary: format!(
            "Auto-configures {} ({auto_console}, {auto_res}, {up_name}, CPU threads, and VRAM budget) for your exact hardware.",
            hw.recommended_engine.version_label()
        ),
        fit: "recommended",
        fit_label: "Recommended",
        reason: format!(
            "Tailored for {} ({vram_gb} GB VRAM), {}C/{}T CPU, and {mon_w}x{mon_h} @ {mon_hz} Hz display.",
            hw.gpu_name, hw.cpu_physical_cores, hw.cpu_logical_threads
        ),
        score: 1000,
    });

    for s in specs {
        let oversized = s.res_w > mon_w || s.res_h > mon_h;
        let exact_mon = s.res_w == mon_w && s.res_h == mon_h;
        let below_vram = tier < s.min_tier;
        let uw_mismatch = s.is_ultrawide && !is_uw;

        let (fit, fit_label, mut score, reason) = if uw_mismatch {
            (
                "heavy",
                "Heavy",
                120,
                format!("Built for 21:9 ultrawide displays (your display is {mon_w}x{mon_h})."),
            )
        } else if oversized {
            (
                "heavy",
                "Heavy",
                150,
                format!(
                    "Exceeds your {mon_w}x{mon_h} display (borderless tearing/VRR disables above native resolution)."
                ),
            )
        } else if below_vram {
            (
                "heavy",
                "Heavy",
                180,
                format!(
                    "Heavy for {vram_gb} GB VRAM ({}); choose a lighter preset to avoid texture swaps.",
                    tier.as_str()
                ),
            )
        } else if s.key == "series-s-720-handheld" {
            if tier == DeviceTier::HandheldIgpu || mon_w <= 1366 {
                (
                    "recommended",
                    "Recommended",
                    920,
                    format!(
                        "Best fit for {} to hold steady frame times.",
                        hw.device_tier_label
                    ),
                )
            } else {
                (
                    "good",
                    "Good Fit",
                    420,
                    format!(
                        "Ultra-lightweight fallback (your {vram_gb} GB GPU can run higher resolution cleanly)."
                    ),
                )
            }
        } else if s.key == "series-s-1080-light" {
            if tier == DeviceTier::Entry || (tier == DeviceTier::HandheldIgpu && mon_w >= 1920) {
                (
                    "recommended",
                    "Recommended",
                    900,
                    format!(
                        "Matches 8 GB VRAM cards and keeps frame pacing steady on {mon_w}x{mon_h}."
                    ),
                )
            } else if weak_cpu {
                (
                    "recommended",
                    "Recommended",
                    860,
                    format!(
                        "Lighter Series S world density helps {}C CPUs stay smooth in dense city zones.",
                        hw.cpu_physical_cores
                    ),
                )
            } else {
                (
                    "good",
                    "Good Fit",
                    480,
                    format!(
                        "Runs easily with high headroom on your {vram_gb} GB GPU."
                    ),
                )
            }
        } else {
            // Series X presets that fit monitor and minimum VRAM tier
            let ideal_match = tier >= s.ideal_min_tier && exact_mon;
            let hz_bonus = if s.uses_fg && s.fg_mult == 2 && high_hz {
                35
            } else if s.uses_fg && s.fg_mult >= 3 && ultra_hz {
                20
            } else if !s.uses_fg && !high_hz {
                25
            } else {
                0
            };
            let cpu_penalty = if weak_cpu && (s.fg_mult >= 3 || s.is_native) {
                -180
            } else if weak_cpu {
                -60
            } else {
                0
            };

            let is_top_pick = if weak_cpu && s.fg_mult >= 3 {
                false
            } else if s.key == "series-x-1080-anr3x" {
                exact_mon && ultra_hz && tier >= DeviceTier::High
            } else if s.key == "series-x-1440-native" {
                exact_mon && tier >= DeviceTier::Flagship
            } else if s.key == "series-x-1080-native" {
                exact_mon && tier >= DeviceTier::High && !high_hz
            } else {
                ideal_match
                    || (exact_mon && tier >= s.min_tier && !s.is_native)
                    || (s.is_ultrawide && is_uw && tier >= DeviceTier::Mid)
            };

            if is_top_pick {
                let r = if s.uses_fg && high_hz {
                    format!(
                        "Matches your {vram_gb} GB GPU and {mon_w}x{mon_h} @ {mon_hz} Hz display with {}.",
                        s.fg_tag
                    )
                } else if exact_mon {
                    format!(
                        "Matches your {vram_gb} GB GPU and native {mon_w}x{mon_h} display with {}.",
                        s.scale_tag
                    )
                } else {
                    format!(
                        "Strong match for your {}.",
                        hw.device_tier_label
                    )
                };
                ("recommended", "Recommended", 840 + hz_bonus + cpu_penalty, r)
            } else {
                let r = if weak_cpu && (s.fg_mult >= 3 || s.is_native) {
                    format!(
                        "{}C CPU may dip in dense areas; try Series S or upscaled 2X for steadier pacing.",
                        hw.cpu_physical_cores
                    )
                } else if s.fg_mult >= 3 && !ultra_hz {
                    format!(
                        "Best suited for 144 Hz+ monitors (your display is {mon_hz} Hz)."
                    )
                } else if !exact_mon {
                    format!(
                        "Fits inside your {mon_w}x{mon_h} monitor at lower {}x{} resolution.",
                        s.res_w, s.res_h
                    )
                } else {
                    format!(
                        "Compatible with your {vram_gb} GB GPU at {mon_w}x{mon_h} ({}).",
                        s.scale_tag
                    )
                };
                ("good", "Good Fit", 580 + hz_bonus + cpu_penalty, r)
            }
        };

        // Mild tie-breaker favoring sharper/upscaled balanced choices before high-multiplier FG
        if s.key == "series-x-1080-balanced" || s.key == "series-x-1440-sharp" || s.key == "series-x-uw1440-sharp" {
            score += 20;
        } else if s.key == "series-x-1080-fluid-fg" || s.key == "series-x-1440-fluid-fg" || s.key == "series-x-4k-upscaled" {
            score += 15;
        }

        out.push(EvaluatedPreset {
            key: s.key,
            label: format!("{} - {} ({})", s.console_tag, s.title, s.scale_tag),
            title: s.title,
            console_tag: s.console_tag,
            scale_tag: s.scale_tag,
            fg_tag: s.fg_tag,
            summary: s.summary,
            fit,
            fit_label,
            reason,
            score,
        });
    }

    // Sort automatically: Recommended first, then Good Fit, then Heavy; tie-break by score desc.
    out.sort_by(|a, b| {
        let rank = |fit: &str| match fit {
            "recommended" => 0,
            "good" => 1,
            _ => 2,
        };
        rank(a.fit)
            .cmp(&rank(b.fit))
            .then_with(|| b.score.cmp(&a.score))
    });
    out
}

impl LeoniConfig {
    pub fn defaults(paths: &LeoniPaths) -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            engine_mode: "auto".to_string(),
            preset: "series-x-1080-native".to_string(),
            game_exe: paths.default_game_exe.to_string_lossy().into_owned(),
            anr_dir: paths.default_anr_dir.to_string_lossy().into_owned(),
            fsr_dir: paths.default_fsr_dir.to_string_lossy().into_owned(),
            dlss_dir: paths.default_dlss_dir.to_string_lossy().into_owned(),
            xess_dir: paths.default_xess_dir.to_string_lossy().into_owned(),
            mods_dir: paths.default_mods_dir.to_string_lossy().into_owned(),
            console: "series-x".to_string(),
            resolution: "1920x1080".to_string(),
            upscaler: "off".to_string(),
            upscaler_mode: "native".to_string(),
            scaling_mode: "1/1".to_string(),
            fsr_version: "auto".to_string(),
            rt_mode: "on".to_string(),
            graphics_preset: "default".to_string(),
            sharpening: "off".to_string(),
            frame_gen_mode: "off".to_string(),
            fg_multiplier: 2,
            anr_path: "auto".to_string(),
            anr_scene_cut: true,
            fps_cap: 60,
            display_mode: "borderless".to_string(),
            tearing: true,
            vsync: false,
            hdr: false,
            hdr_peak_brightness: "default".to_string(),
            hdr_black_level: "default".to_string(),
            hdr_brightness: "default".to_string(),
            hdr_paper_white: "default".to_string(),
            gamma: "default".to_string(),
            perf_alerts: "auto".to_string(),
            taa: "default".to_string(),
            upscaler_sharpener: "rcas".to_string(),
            motion_blur: "default".to_string(),
            motion_blur_limit: "default".to_string(),
            motion_blur_scale: "default".to_string(),
            rain_fix: false,
            ray_reconstruction: false,
            ray_reconstruction_opt_out: false,
            rt_denoise: "off".to_string(),
            neural_rendering: false,
            neural_rendering_scale: "100%".to_string(),
            dlss_preset: "default".to_string(),
            dlss_int8: "off".to_string(),
            dlss_int8_fg: false,
            dlss_keep_sr: "auto".to_string(),
            use_mfg_unlocker: false,
            reflex_mode: "default".to_string(),
            sl_reflex_sleep: "auto".to_string(),
            reflex_cpu_sleep: "auto".to_string(),
            frame_catch_up: false,
            pingpong_exchange: false,
            frame_warp: false,
            frame_warp_reach: "1.9".to_string(),
            frame_warp_with_fg: true,
            submit_ahead: false,
            defer_close: true,
            release_held: true,
            view_mirror: true,
            scoped_barriers: true,
            batch_detile: true,
            residency_priority: true,
            copy_slab_reuse: true,
            lighting_split: true,
            p11_split: true,
            instance_list_guard: false,
            async_close: false,
            dedicated_present_queue: "auto".to_string(),
            cpu_cores: "auto".to_string(),
            audio_mmcss: false,
            adaptive_mip_limits: false,
            dstorage_workers: 0,
            ultrawide: false,
            perf_overlay: true,
            perf_overlay_mode: "full".to_string(),
            panel_scale: "100%".to_string(),
            panel_position: "top-left".to_string(),
            menu_scale: "100%".to_string(),
            overlay_opacity: "80%".to_string(),
            overlay_theme: "leoni".to_string(),
            hide_pipeline_banner: false,
            game_language: "auto".to_string(),
            first_person: false,
            first_person_fov: "default".to_string(),
            draw_scale: "100%".to_string(),
            crowd_density: "100%".to_string(),
            traffic_density: "100%".to_string(),
            depth_of_field: true,
            vignette: true,
            aim_vignette: true,
            dark_edges: true,
            heat_haze: true,
            async_compute: true,
            weather_fix: false,
            subrender_workers: 0,
            defer_lists: "auto".to_string(),
            lazy_pipelines: false,
            prepare_mode: "full".to_string(),
            mip_bias: "auto".to_string(),
            kept_mips_mb: 0,
            card_budget_mb: 0,
            dstorage_cache_gb: 0,
            dstorage_store_zlib: true,
            gpu_crash_diagnostics: false,
            disable_native_mods: false,
            ds_input: "auto".to_string(),
            ds_triggers: true,
            ds_trigger_strength: "strong".to_string(),
            ds_haptics: true,
            ds_lightbar: "dynamic".to_string(),
            ultimate_edition: false,
            bonus_content_pack: false,
            antilag2: false,
            even_pacing: true,
            pipeline_wait_ms: 2,
            pipeline_grace_frames: 90,
            keep_drawn_pipelines: true,
            keep_world_load: true,
            audio_lock: true,
            texture_at_cache: true,
            copy_memo: true,
            wait_spin_us: 25,
            dstorage_staging_mb: 128,
            process_priority: "above_normal".to_string(),
            texture_detail: "full".to_string(),
            stream_budget_mb: 0,
            controls_mode: "auto".to_string(),
            left_stick_sensitivity: "100%".to_string(),
            left_stick_curve: "linear".to_string(),
            right_stick_sensitivity: "100%".to_string(),
            right_stick_curve: "linear".to_string(),
            skip_intro: true,
            extra_switches: String::new(),
            auto_check_updates: true,
            auto_update: false,
            update_repo: crate::updater::DEFAULT_UPDATE_REPO.to_string(),
            adaptive_city_cull: false,
            adaptive_city_cull_mode: "off".to_string(),
            tex_drain_budget_ms: "auto".to_string(),
            tex_drain_frame_budget_ms: "auto".to_string(),
            amd_geom_fast_fp: "auto".to_string(),
            amd_safe_hw_fp: "auto".to_string(),
            rt_rehydrate_fast_trace: "auto".to_string(),
            audio_async: "auto".to_string(),
            audio_buffer_ms: 0,
            custom_env: String::new(),
            rage_rt_directional_shadows: "default".to_string(),
            rage_rt_local_shadows: "default".to_string(),
            rage_rt_lod_light_shadows: "default".to_string(),
            rage_rt_dynamic_shadows: "default".to_string(),
            rage_bvh_quality: "default".to_string(),
            rage_directional_shadow_quality: "default".to_string(),
            rage_local_shadow_quality: "default".to_string(),
            rage_shadow_soft_shadows: "default".to_string(),
            rage_shadow_grass_shadows: "default".to_string(),
            rage_shadow_long_shadows: "default".to_string(),
            rage_shadow_particle_shadows: "default".to_string(),
            rage_directional_screen_space_shadow_quality: "default".to_string(),
            rage_global_illumination_quality: "default".to_string(),
            rage_lighting_quality: "default".to_string(),
            rage_reflection_quality: "default".to_string(),
            rage_mirror_quality: "default".to_string(),
            rage_volumetrics_quality: "default".to_string(),
            rage_water_quality: "default".to_string(),
            rage_water_reflection_ssr: "default".to_string(),
            rage_lod_scale: "default".to_string(),
            rage_grass_lod: "default".to_string(),
            rage_small_cull_threshold: "default".to_string(),
            rage_tree_quality: "default".to_string(),
            rage_tessellation: "default".to_string(),
            rage_particle_quality: "default".to_string(),
            rage_decal_quality: "default".to_string(),
            rage_hair_simulation_quality: "default".to_string(),
            rage_vrs_enabled: "default".to_string(),
        }
    }

    pub fn normalize(mut self, paths: &LeoniPaths) -> Self {
        let def = Self::defaults(paths);
        self.schema_version = CONFIG_SCHEMA_VERSION;
        match self.engine_mode.trim().to_ascii_lowercase().as_str() {
            "unified" | "nvidia" => self.engine_mode = "unified".to_string(),
            "fallback_359" | "fallback-359" | "fallback359" | "v359" | "v3.5.9" | "3.5.9"
            | "359" | "fallback_358" | "fallback-358" | "fallback358" | "v358" | "v3.5.8"
            | "3.5.8" | "358" | "fallback_353" | "fallback-353" | "fallback353" | "v353"
            | "v3.5.3" | "3.5.3" | "353" | "fallback_345" | "fallback-345" | "fallback345"
            | "v345" | "v3.4.5" | "3.4.5" | "345" | "fallback_344" | "fallback-344"
            | "fallback344" | "v344" | "v3.4.4" | "3.4.4" | "344" => {
                self.engine_mode = "fallback_359".to_string();
            }
            "fallback" | "fallback_371" | "fallback-371" | "fallback371" | "v371" | "v3.7.1"
            | "3.7.1" | "371" | "fallback_360" | "fallback-360" | "fallback360" | "v360"
            | "v3.6.0" | "3.6.0" | "360" | "amd" | "legacy" | "legacy-amd" | "legacy_amd" => {
                self.engine_mode = "fallback".to_string();
            }
            "auto" => self.engine_mode = "auto".to_string(),
            _ => self.engine_mode = def.engine_mode,
        }
        if !ENGINE_MODES.contains(&self.engine_mode.as_str()) {
            self.engine_mode = "auto".to_string();
        }
        if !CONSOLES.contains(&self.console.as_str()) {
            self.console = def.console;
        }
        self.resolution = normalize_resolution(&self.resolution)
            .unwrap_or(&def.resolution)
            .to_string();
        if !UPSCALERS.contains(&self.upscaler.as_str()) {
            self.upscaler = def.upscaler;
        }
        if !UPSCALER_MODES.contains(&self.upscaler_mode.as_str()) {
            self.upscaler_mode = def.upscaler_mode;
        }
        if !SCALING_MODES.contains(&self.scaling_mode.as_str()) {
            self.scaling_mode = def.scaling_mode;
        }
        if !FSR_VERSIONS.contains(&self.fsr_version.as_str()) {
            self.fsr_version = def.fsr_version;
        }
        if !RT_MODES.contains(&self.rt_mode.as_str()) {
            self.rt_mode = def.rt_mode;
        }
        if !GRAPHICS_PRESETS.contains(&self.graphics_preset.as_str()) {
            self.graphics_preset = def.graphics_preset;
        }
        if self.sharpening == "1.0" {
            self.sharpening = "1".to_string();
        }
        if !SHARPENING_LEVELS.contains(&self.sharpening.as_str()) {
            self.sharpening = def.sharpening;
        }
        if !FRAME_GEN_MODES.contains(&self.frame_gen_mode.as_str()) {
            self.frame_gen_mode = def.frame_gen_mode;
        }
        if !FG_MULTIPLIERS.contains(&self.fg_multiplier) {
            self.fg_multiplier = def.fg_multiplier;
        }
        if self.frame_gen_mode == "fsr" {
            self.fg_multiplier = 2;
        } else if matches!(self.frame_gen_mode.as_str(), "dlss" | "mvfg" | "xess")
            && self.fg_multiplier > 4
        {
            self.fg_multiplier = 4;
        }
        if !ANR_PATHS.contains(&self.anr_path.as_str()) {
            self.anr_path = def.anr_path;
        }
        if !FPS_CAPS.contains(&self.fps_cap) {
            self.fps_cap = closest_fps_cap(self.fps_cap);
        }
        if !DISPLAY_MODES.contains(&self.display_mode.as_str()) {
            self.display_mode = def.display_mode;
        }
        if !PANEL_SCALES.contains(&self.panel_scale.as_str()) {
            self.panel_scale = def.panel_scale;
        }
        if !PANEL_POSITIONS.contains(&self.panel_position.as_str()) {
            self.panel_position = def.panel_position;
        }
        if !MENU_SCALES.contains(&self.menu_scale.as_str()) {
            self.menu_scale = def.menu_scale;
        }
        if !OVERLAY_OPACITIES.contains(&self.overlay_opacity.as_str()) {
            self.overlay_opacity = def.overlay_opacity;
        }
        if !OVERLAY_THEMES.contains(&self.overlay_theme.as_str()) {
            self.overlay_theme = def.overlay_theme;
        }
        if !PERF_OVERLAY_MODES.contains(&self.perf_overlay_mode.as_str()) {
            self.perf_overlay_mode = def.perf_overlay_mode;
        }
        self.perf_overlay = self.perf_overlay_mode != "off";
        if !GAME_LANGUAGES.contains(&self.game_language.as_str()) {
            self.game_language = def.game_language;
        }
        self.first_person_fov = normalize_first_person_fov(&self.first_person_fov);
        if !DRAW_SCALES.contains(&self.draw_scale.as_str()) {
            self.draw_scale = def.draw_scale;
        }
        if !DENSITY_SCALES.contains(&self.crowd_density.as_str()) {
            self.crowd_density = def.crowd_density;
        }
        if !DENSITY_SCALES.contains(&self.traffic_density.as_str()) {
            self.traffic_density = def.traffic_density;
        }
        if self.subrender_workers != 0 {
            self.subrender_workers = self.subrender_workers.clamp(5, 8);
        }
        if !HDR_PEAK_VALUES.contains(&self.hdr_peak_brightness.as_str()) {
            self.hdr_peak_brightness = def.hdr_peak_brightness;
        }
        if !HDR_LEVEL_VALUES.contains(&self.hdr_black_level.as_str()) {
            self.hdr_black_level = def.hdr_black_level;
        }
        if !HDR_LEVEL_VALUES.contains(&self.hdr_brightness.as_str()) {
            self.hdr_brightness = def.hdr_brightness;
        }
        if !HDR_PAPER_WHITE_VALUES.contains(&self.hdr_paper_white.as_str()) {
            self.hdr_paper_white = def.hdr_paper_white;
        }
        self.gamma = normalize_gamma(&self.gamma);
        if !PERF_ALERT_MODES.contains(&self.perf_alerts.as_str()) {
            self.perf_alerts = def.perf_alerts;
        }
        if !TAA_MODES.contains(&self.taa.as_str()) {
            self.taa = def.taa;
        }
        if !UPSCALER_SHARPENERS.contains(&self.upscaler_sharpener.as_str()) {
            self.upscaler_sharpener = def.upscaler_sharpener;
        }
        if !MOTION_BLUR_MODES.contains(&self.motion_blur.as_str()) {
            self.motion_blur = def.motion_blur;
        }
        if !MOTION_BLUR_LIMITS.contains(&self.motion_blur_limit.as_str()) {
            self.motion_blur_limit = def.motion_blur_limit;
        }
        if !MOTION_BLUR_SCALES.contains(&self.motion_blur_scale.as_str()) {
            self.motion_blur_scale = def.motion_blur_scale;
        }
        if !NEURAL_RENDERING_SCALES.contains(&self.neural_rendering_scale.as_str()) {
            self.neural_rendering_scale = def.neural_rendering_scale;
        }
        if !DLSS_PRESETS.contains(&self.dlss_preset.as_str()) {
            self.dlss_preset = def.dlss_preset;
        }
        if !DLSS_INT8_MODES.contains(&self.dlss_int8.as_str()) {
            self.dlss_int8 = def.dlss_int8;
        }
        if !DLSS_KEEP_SR_MODES.contains(&self.dlss_keep_sr.as_str()) {
            self.dlss_keep_sr = def.dlss_keep_sr;
        }
        if !REFLEX_MODES.contains(&self.reflex_mode.as_str()) {
            self.reflex_mode = def.reflex_mode;
        }
        if !SL_REFLEX_SLEEP_MODES.contains(&self.sl_reflex_sleep.as_str()) {
            self.sl_reflex_sleep = def.sl_reflex_sleep;
        }
        if !REFLEX_CPU_SLEEP_MODES.contains(&self.reflex_cpu_sleep.as_str()) {
            self.reflex_cpu_sleep = def.reflex_cpu_sleep;
        }
        if self.console != "ps5-pro" || self.ray_reconstruction {
            self.ray_reconstruction_opt_out = false;
        }
        if !FRAME_WARP_REACHES.contains(&self.frame_warp_reach.as_str()) {
            self.frame_warp_reach = def.frame_warp_reach;
        }
        if !DEDICATED_PRESENT_QUEUE_MODES.contains(&self.dedicated_present_queue.as_str()) {
            self.dedicated_present_queue = def.dedicated_present_queue;
        }
        if !CPU_CORE_MODES.contains(&self.cpu_cores.as_str()) {
            self.cpu_cores = def.cpu_cores;
        }
        self.dstorage_workers = self.dstorage_workers.min(16);
        if !DEFER_LIST_MODES.contains(&self.defer_lists.as_str()) {
            self.defer_lists = def.defer_lists;
        }
        if !PREPARE_MODES.contains(&self.prepare_mode.as_str()) {
            self.prepare_mode = def.prepare_mode;
        }
        self.mip_bias = normalize_mip_bias(&self.mip_bias);
        self.kept_mips_mb = self.kept_mips_mb.min(8192);
        if self.card_budget_mb != 0 {
            self.card_budget_mb = self.card_budget_mb.clamp(2048, 24576);
        }
        self.dstorage_cache_gb = self.dstorage_cache_gb.min(64);
        if !DS_INPUT_MODES.contains(&self.ds_input.as_str()) {
            self.ds_input = def.ds_input;
        }
        if !DS_TRIGGER_STRENGTHS.contains(&self.ds_trigger_strength.as_str()) {
            self.ds_trigger_strength = def.ds_trigger_strength;
        }
        if !DS_LIGHTBAR_MODES.contains(&self.ds_lightbar.as_str()) {
            self.ds_lightbar = def.ds_lightbar;
        }
        if !TEXTURE_DETAILS.contains(&self.texture_detail.as_str()) {
            self.texture_detail = def.texture_detail;
        }
        if !CONTROLS_MODES.contains(&self.controls_mode.as_str()) {
            self.controls_mode = def.controls_mode;
        }
        if !STICK_SENSITIVITIES.contains(&self.left_stick_sensitivity.as_str()) {
            self.left_stick_sensitivity = def.left_stick_sensitivity;
        }
        if !STICK_CURVES.contains(&self.left_stick_curve.as_str()) {
            self.left_stick_curve = def.left_stick_curve;
        }
        if !STICK_SENSITIVITIES.contains(&self.right_stick_sensitivity.as_str()) {
            self.right_stick_sensitivity = def.right_stick_sensitivity;
        }
        if !STICK_CURVES.contains(&self.right_stick_curve.as_str()) {
            self.right_stick_curve = def.right_stick_curve;
        }
        if !PROCESS_PRIORITIES.contains(&self.process_priority.as_str()) {
            self.process_priority = def.process_priority;
        }
        self.pipeline_wait_ms = self.pipeline_wait_ms.min(50);
        self.pipeline_grace_frames = self.pipeline_grace_frames.min(300);
        self.wait_spin_us = self.wait_spin_us.min(200);
        self.dstorage_staging_mb = self.dstorage_staging_mb.clamp(32, 1024);
        if self.stream_budget_mb != 0 {
            self.stream_budget_mb = self.stream_budget_mb.clamp(2048, 14336);
        }
        self.game_exe = self.game_exe.trim().to_string();
        if self.game_exe.is_empty() {
            self.game_exe = def.game_exe;
        }
        self.anr_dir = self.anr_dir.trim().to_string();
        if self.anr_dir.is_empty() {
            self.anr_dir = def.anr_dir;
        }
        self.fsr_dir = self.fsr_dir.trim().to_string();
        if self.fsr_dir.is_empty() {
            self.fsr_dir = def.fsr_dir;
        }
        self.dlss_dir = self.dlss_dir.trim().to_string();
        if self.dlss_dir.is_empty() {
            self.dlss_dir = def.dlss_dir;
        }
        self.xess_dir = self.xess_dir.trim().to_string();
        if self.xess_dir.is_empty() {
            self.xess_dir = def.xess_dir;
        }
        self.mods_dir = self.mods_dir.trim().to_string();
        if self.mods_dir.is_empty() {
            self.mods_dir = def.mods_dir;
        }
        self.extra_switches = self.extra_switches.trim().to_string();
        self.update_repo = crate::updater::normalize_repo(&self.update_repo);
        if !ADAPTIVE_CULL_MODES.contains(&self.adaptive_city_cull_mode.as_str()) {
            self.adaptive_city_cull_mode = if self.adaptive_city_cull {
                "balanced".to_string()
            } else {
                "off".to_string()
            };
        }
        self.adaptive_city_cull = self.adaptive_city_cull_mode != "off";
        if !RT_DENOISE_MODES.contains(&self.rt_denoise.as_str()) {
            self.rt_denoise = "off".to_string();
        }
        if !TEX_DRAIN_BUDGET_VALUES.contains(&self.tex_drain_budget_ms.as_str()) {
            self.tex_drain_budget_ms = def.tex_drain_budget_ms;
        }
        if !TEX_DRAIN_FRAME_BUDGET_VALUES.contains(&self.tex_drain_frame_budget_ms.as_str()) {
            self.tex_drain_frame_budget_ms = def.tex_drain_frame_budget_ms;
        }
        for tri in [
            &mut self.amd_geom_fast_fp,
            &mut self.amd_safe_hw_fp,
            &mut self.rt_rehydrate_fast_trace,
            &mut self.audio_async,
        ] {
            if !TRI_AUTO_ON_OFF.contains(&tri.as_str()) {
                *tri = "auto".to_string();
            }
        }
        if self.audio_buffer_ms != 0 {
            self.audio_buffer_ms = self.audio_buffer_ms.clamp(20, 500);
        }
        self.custom_env = self.custom_env.trim().to_string();
        for q in [
            &mut self.rage_rt_directional_shadows,
            &mut self.rage_rt_local_shadows,
            &mut self.rage_bvh_quality,
            &mut self.rage_directional_shadow_quality,
            &mut self.rage_local_shadow_quality,
            &mut self.rage_shadow_soft_shadows,
            &mut self.rage_shadow_grass_shadows,
            &mut self.rage_global_illumination_quality,
            &mut self.rage_lighting_quality,
            &mut self.rage_reflection_quality,
            &mut self.rage_mirror_quality,
            &mut self.rage_volumetrics_quality,
            &mut self.rage_water_quality,
            &mut self.rage_tree_quality,
            &mut self.rage_tessellation,
            &mut self.rage_particle_quality,
            &mut self.rage_decal_quality,
            &mut self.rage_hair_simulation_quality,
        ] {
            if !RAGE_QUALITY_CHOICES.contains(&q.as_str()) {
                *q = "default".to_string();
            }
        }
        for sw in [
            &mut self.rage_rt_lod_light_shadows,
            &mut self.rage_rt_dynamic_shadows,
            &mut self.rage_shadow_long_shadows,
            &mut self.rage_shadow_particle_shadows,
            &mut self.rage_water_reflection_ssr,
            &mut self.rage_vrs_enabled,
        ] {
            if !RAGE_SWITCH_CHOICES.contains(&sw.as_str()) {
                *sw = "default".to_string();
            }
        }
        if !RAGE_SS_SHADOW_CHOICES.contains(&self.rage_directional_screen_space_shadow_quality.as_str()) {
            self.rage_directional_screen_space_shadow_quality = "default".to_string();
        }
        for lod in [&mut self.rage_lod_scale, &mut self.rage_grass_lod] {
            if !RAGE_LOD_CHOICES.contains(&lod.as_str()) {
                *lod = "default".to_string();
            }
        }
        if !RAGE_CULL_CHOICES.contains(&self.rage_small_cull_threshold.as_str()) {
            self.rage_small_cull_threshold = "default".to_string();
        }
        self
    }

    pub fn from_json_value(raw: &Value, paths: &LeoniPaths) -> Self {
        let mut cfg = Self::defaults(paths);
        let Some(obj) = raw.as_object() else {
            return cfg;
        };

        // Migrate pre-v2 (Darner) config cleanly to defaults while keeping game_exe & anr_dir.
        let version = obj.get("schema_version").and_then(Value::as_u64).unwrap_or(1);
        if version < 2 {
            if let Some(exe) = obj.get("game_exe").and_then(Value::as_str)
                && !exe.trim().is_empty()
            {
                cfg.game_exe = exe.trim().to_string();
            }
            if let Some(dir) = obj.get("anr_dir").and_then(Value::as_str)
                && !dir.trim().is_empty()
            {
                cfg.anr_dir = dir.trim().to_string();
            }
            return cfg.normalize(paths);
        }

        let get_str = |k: &str, cur: &mut String| {
            if let Some(s) = obj.get(k).and_then(Value::as_str) {
                *cur = s.to_string();
            }
        };
        let get_bool = |k: &str, cur: &mut bool| {
            if let Some(b) = obj.get(k).and_then(Value::as_bool) {
                *cur = b;
            }
        };
        let get_u32 = |k: &str, cur: &mut u32| {
            if let Some(n) = obj.get(k).and_then(Value::as_u64)
                && let Ok(v) = u32::try_from(n)
            {
                *cur = v;
            }
        };

        get_str("engine_mode", &mut cfg.engine_mode);
        get_str("preset", &mut cfg.preset);
        get_str("game_exe", &mut cfg.game_exe);
        get_str("anr_dir", &mut cfg.anr_dir);
        get_str("fsr_dir", &mut cfg.fsr_dir);
        get_str("dlss_dir", &mut cfg.dlss_dir);
        get_str("xess_dir", &mut cfg.xess_dir);
        get_str("mods_dir", &mut cfg.mods_dir);
        get_str("console", &mut cfg.console);
        get_str("resolution", &mut cfg.resolution);
        get_str("upscaler", &mut cfg.upscaler);
        get_str("upscaler_mode", &mut cfg.upscaler_mode);
        get_str("scaling_mode", &mut cfg.scaling_mode);
        get_str("fsr_version", &mut cfg.fsr_version);
        get_str("rt_mode", &mut cfg.rt_mode);
        get_str("graphics_preset", &mut cfg.graphics_preset);
        get_str("sharpening", &mut cfg.sharpening);
        get_str("frame_gen_mode", &mut cfg.frame_gen_mode);
        get_u32("fg_multiplier", &mut cfg.fg_multiplier);
        get_str("anr_path", &mut cfg.anr_path);
        get_bool("anr_scene_cut", &mut cfg.anr_scene_cut);
        get_u32("fps_cap", &mut cfg.fps_cap);
        get_str("display_mode", &mut cfg.display_mode);
        get_bool("tearing", &mut cfg.tearing);
        get_bool("vsync", &mut cfg.vsync);
        get_bool("hdr", &mut cfg.hdr);
        get_str("hdr_peak_brightness", &mut cfg.hdr_peak_brightness);
        get_str("hdr_black_level", &mut cfg.hdr_black_level);
        get_str("hdr_brightness", &mut cfg.hdr_brightness);
        get_str("hdr_paper_white", &mut cfg.hdr_paper_white);
        get_str("gamma", &mut cfg.gamma);
        get_str("perf_alerts", &mut cfg.perf_alerts);
        get_str("taa", &mut cfg.taa);
        get_str("upscaler_sharpener", &mut cfg.upscaler_sharpener);
        get_str("motion_blur", &mut cfg.motion_blur);
        get_str("motion_blur_limit", &mut cfg.motion_blur_limit);
        get_str("motion_blur_scale", &mut cfg.motion_blur_scale);
        get_bool("rain_fix", &mut cfg.rain_fix);
        get_bool("ray_reconstruction", &mut cfg.ray_reconstruction);
        get_bool("ray_reconstruction_opt_out", &mut cfg.ray_reconstruction_opt_out);
        get_str("rt_denoise", &mut cfg.rt_denoise);
        get_bool("neural_rendering", &mut cfg.neural_rendering);
        get_str("neural_rendering_scale", &mut cfg.neural_rendering_scale);
        get_str("dlss_preset", &mut cfg.dlss_preset);
        get_str("dlss_int8", &mut cfg.dlss_int8);
        get_bool("dlss_int8_fg", &mut cfg.dlss_int8_fg);
        get_str("dlss_keep_sr", &mut cfg.dlss_keep_sr);
        get_bool("use_mfg_unlocker", &mut cfg.use_mfg_unlocker);
        get_str("reflex_mode", &mut cfg.reflex_mode);
        get_str("sl_reflex_sleep", &mut cfg.sl_reflex_sleep);
        get_str("reflex_cpu_sleep", &mut cfg.reflex_cpu_sleep);
        get_bool("frame_catch_up", &mut cfg.frame_catch_up);
        get_bool("pingpong_exchange", &mut cfg.pingpong_exchange);
        get_bool("frame_warp", &mut cfg.frame_warp);
        get_str("frame_warp_reach", &mut cfg.frame_warp_reach);
        get_bool("frame_warp_with_fg", &mut cfg.frame_warp_with_fg);
        get_bool("submit_ahead", &mut cfg.submit_ahead);
        get_bool("defer_close", &mut cfg.defer_close);
        get_bool("release_held", &mut cfg.release_held);
        get_bool("view_mirror", &mut cfg.view_mirror);
        get_bool("scoped_barriers", &mut cfg.scoped_barriers);
        get_bool("batch_detile", &mut cfg.batch_detile);
        get_bool("residency_priority", &mut cfg.residency_priority);
        get_bool("copy_slab_reuse", &mut cfg.copy_slab_reuse);
        get_bool("lighting_split", &mut cfg.lighting_split);
        get_bool("p11_split", &mut cfg.p11_split);
        get_bool("instance_list_guard", &mut cfg.instance_list_guard);
        get_bool("async_close", &mut cfg.async_close);
        get_str("dedicated_present_queue", &mut cfg.dedicated_present_queue);
        get_str("cpu_cores", &mut cfg.cpu_cores);
        get_bool("audio_mmcss", &mut cfg.audio_mmcss);
        get_bool("adaptive_mip_limits", &mut cfg.adaptive_mip_limits);
        get_u32("dstorage_workers", &mut cfg.dstorage_workers);
        get_bool("ultrawide", &mut cfg.ultrawide);
        get_bool("perf_overlay", &mut cfg.perf_overlay);
        if obj.get("perf_overlay_mode").and_then(Value::as_str).is_some() {
            get_str("perf_overlay_mode", &mut cfg.perf_overlay_mode);
        } else if obj.get("perf_overlay").and_then(Value::as_bool).is_some() {
            cfg.perf_overlay_mode = if cfg.perf_overlay {
                "full".to_string()
            } else {
                "off".to_string()
            };
        }
        get_str("panel_scale", &mut cfg.panel_scale);
        get_str("panel_position", &mut cfg.panel_position);
        get_str("menu_scale", &mut cfg.menu_scale);
        get_str("overlay_opacity", &mut cfg.overlay_opacity);
        get_str("overlay_theme", &mut cfg.overlay_theme);
        get_bool("hide_pipeline_banner", &mut cfg.hide_pipeline_banner);
        get_str("game_language", &mut cfg.game_language);
        get_bool("first_person", &mut cfg.first_person);
        get_str("first_person_fov", &mut cfg.first_person_fov);
        get_str("draw_scale", &mut cfg.draw_scale);
        get_str("crowd_density", &mut cfg.crowd_density);
        get_str("traffic_density", &mut cfg.traffic_density);
        get_bool("depth_of_field", &mut cfg.depth_of_field);
        get_bool("vignette", &mut cfg.vignette);
        get_bool("aim_vignette", &mut cfg.aim_vignette);
        get_bool("dark_edges", &mut cfg.dark_edges);
        get_bool("heat_haze", &mut cfg.heat_haze);
        get_bool("async_compute", &mut cfg.async_compute);
        get_bool("weather_fix", &mut cfg.weather_fix);
        get_u32("subrender_workers", &mut cfg.subrender_workers);
        get_str("defer_lists", &mut cfg.defer_lists);
        get_bool("lazy_pipelines", &mut cfg.lazy_pipelines);
        get_str("prepare_mode", &mut cfg.prepare_mode);
        get_str("mip_bias", &mut cfg.mip_bias);
        get_u32("kept_mips_mb", &mut cfg.kept_mips_mb);
        get_u32("card_budget_mb", &mut cfg.card_budget_mb);
        get_u32("dstorage_cache_gb", &mut cfg.dstorage_cache_gb);
        get_bool("dstorage_store_zlib", &mut cfg.dstorage_store_zlib);
        get_bool("gpu_crash_diagnostics", &mut cfg.gpu_crash_diagnostics);
        get_bool("disable_native_mods", &mut cfg.disable_native_mods);
        get_str("ds_input", &mut cfg.ds_input);
        get_bool("ds_triggers", &mut cfg.ds_triggers);
        get_str("ds_trigger_strength", &mut cfg.ds_trigger_strength);
        get_bool("ds_haptics", &mut cfg.ds_haptics);
        get_str("ds_lightbar", &mut cfg.ds_lightbar);
        get_bool("ultimate_edition", &mut cfg.ultimate_edition);
        get_bool("bonus_content_pack", &mut cfg.bonus_content_pack);
        get_bool("antilag2", &mut cfg.antilag2);
        get_bool("even_pacing", &mut cfg.even_pacing);
        get_u32("pipeline_wait_ms", &mut cfg.pipeline_wait_ms);
        get_u32("pipeline_grace_frames", &mut cfg.pipeline_grace_frames);
        get_bool("keep_drawn_pipelines", &mut cfg.keep_drawn_pipelines);
        get_bool("keep_world_load", &mut cfg.keep_world_load);
        get_bool("audio_lock", &mut cfg.audio_lock);
        get_bool("texture_at_cache", &mut cfg.texture_at_cache);
        get_bool("copy_memo", &mut cfg.copy_memo);
        get_u32("wait_spin_us", &mut cfg.wait_spin_us);
        get_u32("dstorage_staging_mb", &mut cfg.dstorage_staging_mb);
        get_str("process_priority", &mut cfg.process_priority);
        get_str("texture_detail", &mut cfg.texture_detail);
        get_u32("stream_budget_mb", &mut cfg.stream_budget_mb);
        get_str("controls_mode", &mut cfg.controls_mode);
        get_str("left_stick_sensitivity", &mut cfg.left_stick_sensitivity);
        get_str("left_stick_curve", &mut cfg.left_stick_curve);
        get_str("right_stick_sensitivity", &mut cfg.right_stick_sensitivity);
        get_str("right_stick_curve", &mut cfg.right_stick_curve);
        get_bool("skip_intro", &mut cfg.skip_intro);
        get_str("extra_switches", &mut cfg.extra_switches);
        get_bool("auto_check_updates", &mut cfg.auto_check_updates);
        get_bool("auto_update", &mut cfg.auto_update);
        get_str("update_repo", &mut cfg.update_repo);
        get_bool("adaptive_city_cull", &mut cfg.adaptive_city_cull);
        if obj.get("adaptive_city_cull_mode").and_then(Value::as_str).is_some() {
            get_str("adaptive_city_cull_mode", &mut cfg.adaptive_city_cull_mode);
        } else if obj.get("adaptive_city_cull").and_then(Value::as_bool).is_some() {
            cfg.adaptive_city_cull_mode = if cfg.adaptive_city_cull {
                "balanced".to_string()
            } else {
                "off".to_string()
            };
        }
        get_str("tex_drain_budget_ms", &mut cfg.tex_drain_budget_ms);
        get_str("tex_drain_frame_budget_ms", &mut cfg.tex_drain_frame_budget_ms);
        get_str("amd_geom_fast_fp", &mut cfg.amd_geom_fast_fp);
        get_str("amd_safe_hw_fp", &mut cfg.amd_safe_hw_fp);
        get_str("rt_rehydrate_fast_trace", &mut cfg.rt_rehydrate_fast_trace);
        get_str("audio_async", &mut cfg.audio_async);
        get_u32("audio_buffer_ms", &mut cfg.audio_buffer_ms);
        get_str("custom_env", &mut cfg.custom_env);
        get_str("rage_rt_directional_shadows", &mut cfg.rage_rt_directional_shadows);
        get_str("rage_rt_local_shadows", &mut cfg.rage_rt_local_shadows);
        get_str("rage_rt_lod_light_shadows", &mut cfg.rage_rt_lod_light_shadows);
        get_str("rage_rt_dynamic_shadows", &mut cfg.rage_rt_dynamic_shadows);
        get_str("rage_bvh_quality", &mut cfg.rage_bvh_quality);
        get_str("rage_directional_shadow_quality", &mut cfg.rage_directional_shadow_quality);
        get_str("rage_local_shadow_quality", &mut cfg.rage_local_shadow_quality);
        get_str("rage_shadow_soft_shadows", &mut cfg.rage_shadow_soft_shadows);
        get_str("rage_shadow_grass_shadows", &mut cfg.rage_shadow_grass_shadows);
        get_str("rage_shadow_long_shadows", &mut cfg.rage_shadow_long_shadows);
        get_str("rage_shadow_particle_shadows", &mut cfg.rage_shadow_particle_shadows);
        get_str("rage_directional_screen_space_shadow_quality", &mut cfg.rage_directional_screen_space_shadow_quality);
        get_str("rage_global_illumination_quality", &mut cfg.rage_global_illumination_quality);
        get_str("rage_lighting_quality", &mut cfg.rage_lighting_quality);
        get_str("rage_reflection_quality", &mut cfg.rage_reflection_quality);
        get_str("rage_mirror_quality", &mut cfg.rage_mirror_quality);
        get_str("rage_volumetrics_quality", &mut cfg.rage_volumetrics_quality);
        get_str("rage_water_quality", &mut cfg.rage_water_quality);
        get_str("rage_water_reflection_ssr", &mut cfg.rage_water_reflection_ssr);
        get_str("rage_lod_scale", &mut cfg.rage_lod_scale);
        get_str("rage_grass_lod", &mut cfg.rage_grass_lod);
        get_str("rage_small_cull_threshold", &mut cfg.rage_small_cull_threshold);
        get_str("rage_tree_quality", &mut cfg.rage_tree_quality);
        get_str("rage_tessellation", &mut cfg.rage_tessellation);
        get_str("rage_particle_quality", &mut cfg.rage_particle_quality);
        get_str("rage_decal_quality", &mut cfg.rage_decal_quality);
        get_str("rage_hair_simulation_quality", &mut cfg.rage_hair_simulation_quality);
        get_str("rage_vrs_enabled", &mut cfg.rage_vrs_enabled);

        cfg.normalize(paths)
    }

    pub fn load(paths: &LeoniPaths) -> Self {
        let Ok(text) = fs::read_to_string(&paths.config_path) else {
            return Self::defaults(paths);
        };
        let Ok(raw) = serde_json::from_str::<Value>(&text) else {
            return Self::defaults(paths);
        };
        Self::from_json_value(&raw, paths)
    }

    pub fn load_or_optimize(paths: &LeoniPaths, hw: &HardwareProfile) -> Self {
        if paths.config_path.is_file() {
            if let Ok(text) = fs::read_to_string(&paths.config_path)
                && let Ok(raw) = serde_json::from_str::<Value>(&text)
            {
                let prior = raw
                    .get("schema_version")
                    .and_then(Value::as_u64)
                    .unwrap_or(1) as u32;
                let mut cfg = Self::from_json_value(&raw, paths);
                if prior < CONFIG_SCHEMA_VERSION {
                    // v6 migration: switch legacy hardcoded 8 subrender workers on <=8C
                    // CPUs to core-aware Auto (0) and clear NVIDIA-only flags on AMD/Intel.
                    if prior < 6 {
                        if cfg.subrender_workers == 8 && hw.cpu_physical_cores <= 8 {
                            cfg.subrender_workers = 0;
                        }
                        if hw.gpu_vendor != GpuVendor::Nvidia {
                            cfg.frame_warp = false;
                            cfg.ray_reconstruction = false;
                            cfg.neural_rendering = false;
                        }
                    }
                    // v7 migration (v3.3.1): restore sendprep + title_tail folding defaults
                    // so existing v3.3.0 configs automatically recover dense-city FPS and
                    // drop ANR Vulkan sync stalls without manual editing.
                    if prior < 7 {
                        cfg.submit_ahead = false;
                        cfg.defer_close = true;
                    }
                    // v8 migration (v3.5.5): reset legacy subrender_workers = 8 on <=16T
                    // CPUs to Auto (0) so v3.5.5 selects 6 subrender + 6 thin workers on
                    // 8C/16T instead of oversubscribing with 8.
                    if prior < 8
                        && cfg.subrender_workers == 8
                        && hw.cpu_logical_threads <= 16
                    {
                        cfg.subrender_workers = 0;
                    }
                    cfg = cfg.normalize(paths);
                    let _ = cfg.save(paths);
                }
                return cfg;
            }
            return Self::load(paths);
        }
        Self::defaults(paths).auto_optimize(hw, paths)
    }

    pub fn save(&self, paths: &LeoniPaths) -> std::io::Result<()> {
        let clean = self.clone().normalize(paths);
        if let Some(parent) = paths.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut json = serde_json::to_string_pretty(&clean)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        json.push('\n');
        fs::write(&paths.config_path, json)
    }

    /// Tunes engine routing, resolution, upscaler, VRAM caps, CPU threads, and
    /// anti-stutter budgets automatically for the detected PC hardware.
    pub fn auto_optimize(&self, hw: &HardwareProfile, paths: &LeoniPaths) -> Self {
        let mut c = self.clone();
        c.preset = "auto-recommended".to_string();
        c.engine_mode = "auto".to_string();

        // Match primary display bounds so DXGI borderless flip never becomes oversized.
        let tier = hw.device_tier();
        let fitted = if tier == DeviceTier::HandheldIgpu {
            "1280x720"
        } else {
            fit_resolution_to_monitor(hw.monitor_width, hw.monitor_height)
        };
        c.resolution = fitted.to_string();
        c.ultrawide = fitted == "3440x1440";

        let (res_w, _) = resolution_dimensions(fitted);
        let high_res = res_w >= 2560;
        let low_vram = tier <= DeviceTier::Entry;

        // Match monitor refresh rate to nearest supported cap.
        c.fps_cap = match hw.monitor_hz {
            0..=62 => 60,
            63..=100 => 90,
            101..=130 => 120,
            131..=180 => 144,
            _ => 240,
        };

        // 5-tier device classification: console target, texture detail, and stream budget.
        match tier {
            DeviceTier::HandheldIgpu => {
                c.console = "series-s".to_string();
                c.texture_detail = "2 levels down".to_string();
                c.stream_budget_mb = 4096;
                c.kept_mips_mb = 256;
                c.graphics_preset = "low".to_string();
            }
            DeviceTier::Entry => {
                c.console = "series-s".to_string();
                c.texture_detail = "1 level down".to_string();
                c.stream_budget_mb = 5632;
                c.kept_mips_mb = 512;
                c.graphics_preset = "medium".to_string();
            }
            DeviceTier::Mid => {
                c.console = "series-x".to_string();
                c.texture_detail = "full".to_string();
                c.stream_budget_mb = 0;
                c.kept_mips_mb = 1024;
                c.graphics_preset = "default".to_string();
            }
            DeviceTier::High | DeviceTier::Flagship => {
                c.console = "series-x".to_string();
                c.texture_detail = "full".to_string();
                c.stream_budget_mb = 0;
                c.kept_mips_mb = 0;
                c.graphics_preset = "default".to_string();
            }
        }

        // GPU-vendor-aware upscaler selection.
        c.scaling_mode = "1/1".to_string();
        c.sharpening = "0.2".to_string();
        match hw.gpu_vendor {
            GpuVendor::Nvidia => {
                if hw.supports_dlss_sr() {
                    c.upscaler = "dlss".to_string();
                    c.upscaler_mode = if high_res || low_vram {
                        "quality".to_string()
                    } else {
                        "ultra quality".to_string()
                    };
                } else {
                    c.upscaler = "fsr".to_string();
                    c.fsr_version = "3".to_string();
                    c.upscaler_mode = "quality".to_string();
                }
                c.async_compute = true;
            }
            GpuVendor::Amd => {
                c.upscaler = "fsr".to_string();
                c.fsr_version = if hw.supports_fsr4() {
                    "4".to_string()
                } else {
                    "3".to_string()
                };
                c.upscaler_mode = if high_res || low_vram {
                    "quality".to_string()
                } else {
                    "ultra quality".to_string()
                };
                c.async_compute = true;
            }
            GpuVendor::Intel => {
                c.upscaler = "xess".to_string();
                c.upscaler_mode = "quality".to_string();
                c.async_compute = true;
            }
            GpuVendor::Other => {
                c.upscaler = "fsr".to_string();
                c.fsr_version = "3".to_string();
                c.upscaler_mode = "quality".to_string();
                c.async_compute = true;
            }
        }

        // Clean low-latency baseline: Hardware RT On (required for stability), FG Off by default.
        c.rt_mode = "on".to_string();
        c.frame_gen_mode = "off".to_string();
        c.fg_multiplier = 2;
        c.anr_path = "auto".to_string();
        c.anr_scene_cut = true;
        c.antilag2 = false;
        c.tearing = true;
        c.vsync = false;
        c.perf_overlay = true;
        c.perf_overlay_mode = "full".to_string();
        c.frame_catch_up = false;
        c.pingpong_exchange = false;
        c.ray_reconstruction_opt_out = false;

        // CPU core count & system RAM tuning.
        // Auto (0) scales subrender workers safely in engine v3.5.5:
        // 6 on <=16T (up to 8C/16T), and full 8 on >16T CPUs.
        c.subrender_workers = 0;
        c.defer_lists = match hw.cpu_physical_cores {
            0..=6 => "0".to_string(),
            7..=10 => "auto".to_string(),
            _ => "1".to_string(),
        };
        c.dstorage_staging_mb = if hw.ram_total_mb >= 28_672 {
            256
        } else if hw.ram_total_mb >= 15_360 {
            128
        } else {
            64
        };
        c.dstorage_store_zlib = true;
        c.process_priority = "above_normal".to_string();

        // LEONI v3.5.5 stability & dense-city CPU defaults.
        c.submit_ahead = false;
        c.defer_close = true;
        c.copy_slab_reuse = true;
        c.lighting_split = true;
        c.p11_split = true;
        c.instance_list_guard = false;
        c.async_close = false;
        c.even_pacing = true;
        c.pipeline_wait_ms = 2;
        c.pipeline_grace_frames = 90;
        c.keep_drawn_pipelines = true;
        c.keep_world_load = true;
        c.audio_lock = true;
        c.texture_at_cache = true;
        c.copy_memo = true;
        c.wait_spin_us = 25;
        c.release_held = true;
        c.view_mirror = true;
        c.scoped_barriers = true;
        c.batch_detile = true;
        c.residency_priority = true;
        c.dedicated_present_queue = "auto".to_string();
        c.cpu_cores = "auto".to_string();
        if hw.gpu_vendor != GpuVendor::Nvidia {
            c.frame_warp = false;
            c.ray_reconstruction = false;
            c.neural_rendering = false;
            c.dlss_int8_fg = false;
        }

        c.normalize(paths)
    }

    pub fn apply_preset_for(
        &self,
        preset_key: &str,
        hw: &HardwareProfile,
        paths: &LeoniPaths,
    ) -> Self {
        if preset_key == "auto-recommended" {
            return self.auto_optimize(hw, paths);
        }
        let def = Self::defaults(paths);
        let mut c = self.clone();
        let best_upscaler = if hw.supports_dlss_sr() {
            "dlss"
        } else if hw.gpu_vendor == GpuVendor::Intel {
            "xess"
        } else {
            "fsr"
        };
        let best_fsr_ver = if hw.supports_fsr4() {
            "4"
        } else if hw.gpu_vendor == GpuVendor::Amd {
            "auto"
        } else {
            "3"
        };
        let best_fg = if hw.supports_dlss_fg() { "dlss" } else { "anr" };
        let reset_tuning = |c: &mut LeoniConfig| {
            c.anr_path = def.anr_path.clone();
            c.anr_scene_cut = def.anr_scene_cut;
            c.antilag2 = def.antilag2;
            c.submit_ahead = def.submit_ahead;
            c.defer_close = def.defer_close;
            c.copy_slab_reuse = def.copy_slab_reuse;
            c.lighting_split = def.lighting_split;
            c.p11_split = def.p11_split;
            c.instance_list_guard = def.instance_list_guard;
            c.async_close = def.async_close;
            c.even_pacing = def.even_pacing;
            c.pipeline_wait_ms = def.pipeline_wait_ms;
            c.pipeline_grace_frames = def.pipeline_grace_frames;
            c.keep_drawn_pipelines = def.keep_drawn_pipelines;
            c.keep_world_load = def.keep_world_load;
            c.audio_lock = def.audio_lock;
            c.texture_at_cache = def.texture_at_cache;
            c.copy_memo = def.copy_memo;
            c.wait_spin_us = def.wait_spin_us;
            c.dstorage_staging_mb = if hw.ram_total_mb >= 28_672 { 256 } else { 128 };
            c.dstorage_store_zlib = def.dstorage_store_zlib;
            c.subrender_workers = 0;
            c.defer_lists = match hw.cpu_physical_cores {
                0..=6 => "0".to_string(),
                7..=10 => "auto".to_string(),
                _ => "1".to_string(),
            };
            c.process_priority = def.process_priority.clone();
            c.texture_detail = def.texture_detail.clone();
            c.stream_budget_mb = def.stream_budget_mb;
            c.rt_mode = "on".to_string();
        };
        match preset_key {
            "series-x-1080-balanced" | "series-x-1080-rdna2-smooth" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "1920x1080".to_string();
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "ultra quality".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = "off".to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 120;
                c.pipeline_wait_ms = 2;
            }
            "series-x-1080-fluid-fg" | "series-x-1080-rdna2-anr2x" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "1920x1080".to_string();
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "ultra quality".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = best_fg.to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 120;
                c.pipeline_wait_ms = 2;
            }
            "series-x-1080-native" | "series-x-1080-native-fast" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "1920x1080".to_string();
                c.upscaler = "off".to_string();
                c.upscaler_mode = "native".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = if preset_key == "series-x-1080-native-fast" {
                    "cpu_boost".to_string()
                } else {
                    "default".to_string()
                };
                c.sharpening = "off".to_string();
                c.frame_gen_mode = "off".to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 60;
            }
            "series-x-1080-anr2x" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "1920x1080".to_string();
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "native".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = "anr".to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 120;
            }
            "ps5-pro-1080-sharp"
            | "ps5-pro-1080-fluid-fg"
            | "ps5-pro-1440-sharp"
            | "ps5-pro-1440-fluid-fg"
            | "ps5-pro-4k-upscaled" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "ps5-pro".to_string();
                c.ultrawide = false;
                c.upscaler = best_upscaler.to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.ray_reconstruction_opt_out = false;
                if hw.supports_dlss_sr() {
                    c.ray_reconstruction = true;
                    if c.reflex_mode == "default" {
                        c.reflex_mode = "boost".to_string();
                    }
                }
                match preset_key {
                    "ps5-pro-1080-sharp" => {
                        c.resolution = "1920x1080".to_string();
                        c.upscaler_mode = "ultra quality".to_string();
                        c.frame_gen_mode = "off".to_string();
                        c.fg_multiplier = 2;
                        c.fps_cap = 120;
                    }
                    "ps5-pro-1080-fluid-fg" => {
                        c.resolution = "1920x1080".to_string();
                        c.upscaler_mode = "ultra quality".to_string();
                        c.frame_gen_mode = best_fg.to_string();
                        c.fg_multiplier = 2;
                        c.fps_cap = 120;
                    }
                    "ps5-pro-1440-sharp" => {
                        c.resolution = "2560x1440".to_string();
                        c.upscaler_mode = "quality".to_string();
                        c.frame_gen_mode = "off".to_string();
                        c.fg_multiplier = 2;
                        c.fps_cap = 120;
                    }
                    "ps5-pro-1440-fluid-fg" => {
                        c.resolution = "2560x1440".to_string();
                        c.upscaler_mode = "quality".to_string();
                        c.frame_gen_mode = best_fg.to_string();
                        c.fg_multiplier = 2;
                        c.fps_cap = 120;
                    }
                    _ => {
                        c.resolution = "3840x2160".to_string();
                        c.upscaler_mode = "balanced".to_string();
                        c.frame_gen_mode = best_fg.to_string();
                        c.fg_multiplier = 2;
                        c.fps_cap = 120;
                    }
                }
            }
            "series-x-1080-anr3x" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "1920x1080".to_string();
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "native".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = "anr".to_string();
                c.fg_multiplier = 3;
                c.fps_cap = 120;
            }
            "series-x-1440-sharp" | "series-x-1080-fsr4-quality" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = if preset_key == "series-x-1440-sharp" {
                    "2560x1440".to_string()
                } else {
                    "1920x1080".to_string()
                };
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "quality".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = "off".to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 120;
            }
            "series-x-1440-fluid-fg" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "2560x1440".to_string();
                c.ultrawide = false;
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "quality".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = best_fg.to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 120;
            }
            "series-x-uw1440-sharp" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "3440x1440".to_string();
                c.ultrawide = true;
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "quality".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = "off".to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 120;
            }
            "series-s-720-handheld" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-s".to_string();
                c.resolution = "1280x720".to_string();
                c.ultrawide = false;
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "quality".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "low".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = "off".to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 60;
                c.texture_detail = "2 levels down".to_string();
                c.stream_budget_mb = 4096;
            }
            "series-x-1440-native" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "2560x1440".to_string();
                c.upscaler = "off".to_string();
                c.upscaler_mode = "native".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "off".to_string();
                c.frame_gen_mode = "off".to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 60;
            }
            "series-x-4k-upscaled" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-x".to_string();
                c.resolution = "3840x2160".to_string();
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "balanced".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "default".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = best_fg.to_string();
                c.fg_multiplier = 2;
                c.fps_cap = 120;
            }
            "series-s-1080-light" | "series-s-1080-anr2x" => {
                reset_tuning(&mut c);
                c.preset = preset_key.to_string();
                c.console = "series-s".to_string();
                c.resolution = "1920x1080".to_string();
                c.upscaler = best_upscaler.to_string();
                c.upscaler_mode = "quality".to_string();
                c.scaling_mode = "1/1".to_string();
                c.fsr_version = best_fsr_ver.to_string();
                c.graphics_preset = "medium".to_string();
                c.sharpening = "0.2".to_string();
                c.frame_gen_mode = if preset_key == "series-s-1080-anr2x" {
                    "anr".to_string()
                } else {
                    "off".to_string()
                };
                c.fg_multiplier = 2;
                c.fps_cap = 60;
                c.texture_detail = "1 level down".to_string();
                c.stream_budget_mb = 5632;
            }
            _ => return c,
        }
        c.normalize(paths)
    }

    pub fn effective_upscaler_for(&self, _engine: ActiveEngine) -> &'static str {
        match self.upscaler.as_str() {
            "dlss" => "dlss",
            "xess" => "xess",
            "fsr" => "fsr",
            _ if self.frame_gen_mode == "dlss" => "dlss",
            _ if self.frame_gen_mode == "xess" => "xess",
            _ if self.frame_gen_mode != "off" => "fsr",
            _ => "off",
        }
    }
}

fn closest_fps_cap(fps: u32) -> u32 {
    *FPS_CAPS
        .iter()
        .min_by_key(|&&c| c.abs_diff(fps))
        .unwrap_or(&60)
}

pub fn runtime_console_arg(console: &str) -> &'static str {
    if console == "series-s" {
        "series-s"
    } else {
        "series-x"
    }
}

pub fn normalize_resolution(res: &str) -> Option<&'static str> {
    let trimmed = res.trim();
    if trimmed.eq_ignore_ascii_case("auto") || trimmed.eq_ignore_ascii_case("default") {
        return Some("auto");
    }
    if trimmed.eq_ignore_ascii_case("1080") {
        return Some("1920x1080");
    }
    if trimmed.eq_ignore_ascii_case("1440") {
        return Some("2560x1440");
    }
    if trimmed.eq_ignore_ascii_case("4k") || trimmed.eq_ignore_ascii_case("2160") {
        return Some("3840x2160");
    }
    RESOLUTIONS
        .iter()
        .copied()
        .find(|cand| cand.eq_ignore_ascii_case(trimmed))
}

/// Returns `(width, height, emit_env_var)`. When `resolution == "auto"` with ultrawide active
/// and a valid monitor size (`640..=7680` x `360..=4320`), omits `LEONI_RESOLUTION` so the runtime
/// keeps native ultrawide and `uw-options.ini` intact.
pub fn effective_resolution(res: &str, ultrawide: bool, hw: &HardwareProfile) -> (u32, u32, bool) {
    let canonical = normalize_resolution(res).unwrap_or("1920x1080");
    if canonical == "auto" {
        if ultrawide
            && (640..=7680).contains(&hw.monitor_width)
            && (360..=4320).contains(&hw.monitor_height)
        {
            return (hw.monitor_width, hw.monitor_height, false);
        }
        let fitted = fit_resolution_to_monitor(hw.monitor_width, hw.monitor_height);
        let (w, h) = resolution_dimensions(fitted);
        return (w, h, true);
    }
    let (w, h) = resolution_dimensions(canonical);
    (w, h, true)
}

fn effective_ray_reconstruction(cfg: &LeoniConfig, hw: &HardwareProfile) -> bool {
    hw.gpu_vendor == GpuVendor::Nvidia
        && (cfg.ray_reconstruction
            || (cfg.console == "ps5-pro"
                && cfg.graphics_preset == "default"
                && hw.supports_dlss_sr()
                && !cfg.ray_reconstruction_opt_out))
}

fn effective_reflex_mode<'a>(cfg: &'a LeoniConfig, hw: &HardwareProfile) -> &'a str {
    if cfg.console == "ps5-pro"
        && cfg.graphics_preset == "default"
        && hw.supports_dlss_sr()
        && cfg.reflex_mode == "default"
    {
        "boost"
    } else {
        cfg.reflex_mode.as_str()
    }
}

fn overlay_theme_env_value(theme: &str) -> String {
    if theme == "leoni" {
        "leoni".to_string()
    } else {
        theme.to_string()
    }
}

fn normalize_gamma(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        return "default".to_string();
    }
    if let Ok(val) = trimmed.parse::<u32>()
        && val <= 30
    {
        return val.to_string();
    }
    "default".to_string()
}

fn normalize_first_person_fov(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        return "default".to_string();
    }
    if let Ok(deg) = trimmed.parse::<u32>()
        && (70..=120).contains(&deg)
    {
        return deg.to_string();
    }
    "default".to_string()
}

fn normalize_mip_bias(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("auto")
        || trimmed.eq_ignore_ascii_case("default")
    {
        return "auto".to_string();
    }
    if let Ok(val) = trimmed.parse::<f32>()
        && val.is_finite()
        && (-4.0..=4.0).contains(&val)
    {
        // Format cleanly without trailing noise (-0.5 -> "-0.5", 0.0 -> "0")
        let rounded = (val * 100.0).round() / 100.0;
        if rounded == 0.0 {
            return "0".to_string();
        }
        return format!("{rounded}");
    }
    "auto".to_string()
}

pub fn resolution_dimensions(res: &str) -> (u32, u32) {
    let canonical = normalize_resolution(res).unwrap_or("1920x1080");
    if let Some((w, h)) = canonical.split_once('x')
        && let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>())
    {
        return (w, h);
    }
    (1920, 1080)
}

#[allow(dead_code)]
pub fn upscaler_mode_scale(mode: &str) -> &'static str {
    match mode {
        "ultra quality" => "0.77",
        "quality" => "0.667",
        "balanced" => "0.58",
        "performance" => "0.5",
        _ => "1.0",
    }
}

#[allow(dead_code)]
pub fn texture_detail_drop(detail: &str) -> &'static str {
    match detail {
        "1 level down" => "1",
        "2 levels down" => "2",
        _ => "0",
    }
}

pub fn parse_extra_switches(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in text.split([';', '\r', '\n']) {
        let trimmed = part.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if !key.is_empty() {
                out.push((key.to_string(), val.to_string()));
            }
        }
    }
    out
}

pub fn parse_custom_env(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if !key.is_empty()
                && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && !key.as_bytes()[0].is_ascii_digit()
            {
                out.push((key.to_string(), val.to_string()));
            }
        }
    }
    out
}

pub fn build_env_vars(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
) -> Vec<(String, String)> {
    let c = cfg.clone().normalize(paths);
    let engine = resolve_engine(&c.engine_mode, hw);
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, String> = BTreeMap::new();

    let mut set = |k: &str, v: String| {
        if !map.contains_key(k) {
            order.push(k.to_string());
        }
        map.insert(k.to_string(), v);
    };

    // Pass installation paths and launch-only flags via LEONI_* env vars.
    // F10-editable display, scaling, frame-gen, camera, world, and HUD options sync
    // into settings.ini, menu_style.ini, and nr_fg.ini so F10 stays live and editable.
    let (res_w, res_h, emit_res) = effective_resolution(&c.resolution, c.ultrawide, hw);
    if emit_res {
        set("LEONI_RESOLUTION", format!("{res_w}x{res_h}"));
    }
    // Unified v4.0.3 and Fallback v3.7.1 (vodka v0.8.1) accept frame_rate = 120 directly in settings.ini;
    // only pass env for 90/144/240. Fallback v3.5.9 (v0.7.7) still needs LEONI_FRAME_RATE=120.
    let is_v08_engine = matches!(engine, ActiveEngine::Unified | ActiveEngine::Fallback);
    let emit_fps_env = if is_v08_engine {
        c.fps_cap > 60 && c.fps_cap != 120
    } else {
        c.fps_cap > 60
    };
    if emit_fps_env {
        set("LEONI_FRAME_RATE", c.fps_cap.to_string());
    }
    set(
        "LEONI_CACHE_DIR",
        paths.shader_cache_dir.to_string_lossy().into_owned(),
    );
    set(
        "LEONI_DATA_DIR",
        paths.data_dir.to_string_lossy().into_owned(),
    );
    set(
        "LEONI_SHADER_REPLACE",
        paths
            .shader_replace_dir_for(engine)
            .to_string_lossy()
            .into_owned(),
    );
    set("LEONI_FSR_PATH", c.fsr_dir.clone());
    set("LEONI_ANR_PATH", c.anr_dir.clone());
    if !c.dlss_dir.is_empty()
        && (c.upscaler == "dlss"
            || c.frame_gen_mode == "dlss"
            || matches!(
                engine,
                ActiveEngine::Unified | ActiveEngine::Fallback | ActiveEngine::Fallback359
            )
            || Path::new(&c.dlss_dir).is_dir())
    {
        set("LEONI_DLSS_PATH", c.dlss_dir.clone());
    }
    if c.process_priority != "normal" {
        set("LEONI_PROCESS_PRIORITY", c.process_priority.clone());
    }

    // Shared flags supported by LEONI Unified v4.0.0, Fallback v3.6.0, and Fallback v3.5.9
    if c.fsr_version != "auto" {
        set("LEONI_FSR_VERSION", c.fsr_version.clone());
    }
    if c.weather_fix {
        set("LEONI_WEATHER_FIX", "1".to_string());
    }
    if c.rain_fix {
        set("LEONI_RAIN_FIX", "1".to_string());
    }
    if c.subrender_workers > 0 {
        set("LEONI_SUBRENDER_WORKERS", c.subrender_workers.to_string());
    }
    if c.dstorage_workers > 0 {
        set("LEONI_DSTORAGE_WORKERS", c.dstorage_workers.to_string());
    }
    if c.submit_ahead {
        set("LEONI_SUBMIT_AHEAD", "1".to_string());
    }
    if !c.defer_close {
        set("LEONI_DEFER_CLOSE", "0".to_string());
    }
    if !c.lighting_split {
        set("LEONI_LIGHTING_SPLIT", "0".to_string());
    }
    if !c.p11_split {
        set("LEONI_P11_SPLIT", "0".to_string());
    }
    // v3.5+ runtime switches (supported by Unified v4.0.0, Fallback v3.6.0, and Fallback v3.5.9)
    if !c.copy_slab_reuse {
        set("LEONI_COPY_SLAB_REUSE", "0".to_string());
    }
    if c.instance_list_guard {
        set("LEONI_INSTANCE_LIST_GUARD", "1".to_string());
    }
    set(
        "LEONI_ASYNC_CLOSE",
        if c.async_close { "1" } else { "0" }.to_string(),
    );
    if !c.dstorage_store_zlib {
        set("LEONI_DSTORAGE_STORE_ZLIB", "0".to_string());
    }
    if is_v08_engine {
        if c.frame_catch_up {
            set("LEONI_FRAME_CATCH_UP", "1".to_string());
        }
        if c.pingpong_exchange {
            set("LEONI_PINGPONG_EXCHANGE", "1".to_string());
        }
    }
    if !c.release_held {
        set("LEONI_OPT_RELEASE_HELD", "0".to_string());
    }
    if !c.view_mirror {
        set("LEONI_OPT_VIEW_MIRROR", "0".to_string());
    }
    if !c.scoped_barriers {
        set("LEONI_SCOPED_BARRIERS", "0".to_string());
    }
    if !c.batch_detile {
        set("LEONI_BATCH_DETILE", "0".to_string());
    }
    if !c.residency_priority {
        set("LEONI_RESIDENCY_PRIORITY", "0".to_string());
    }
    match c.dedicated_present_queue.as_str() {
        "on" => set("LEONI_DEDICATED_PRESENT_QUEUE", "1".to_string()),
        "off" => set("LEONI_DEDICATED_PRESENT_QUEUE", "0".to_string()),
        _ => {}
    }
    if c.cpu_cores != "auto" {
        set("LEONI_CORES", c.cpu_cores.clone());
    }
    if c.audio_mmcss {
        set("LEONI_AUDIO_MMCSS", "1".to_string());
    }
    if c.adaptive_mip_limits {
        set("LEONI_ADAPTIVE_MIP_LIMITS", "1".to_string());
    }
    if hw.gpu_vendor == GpuVendor::Nvidia {
        if c.dlss_preset != "default" {
            set("LEONI_DLSS_PRESET", c.dlss_preset.clone());
        }
        if c.dlss_int8 != "off" {
            set("LEONI_DLSS_INT8", c.dlss_int8.clone());
            let int8_dir = paths.bin_dir.join("dlss-int8");
            if int8_dir.is_dir() {
                set("LEONI_DLSS_INT8_DIR", int8_dir.to_string_lossy().into_owned());
            }
        }
        if !c.frame_warp_with_fg {
            set("LEONI_FRAME_WARP_WITH_FG", "0".to_string());
        }
        if is_v08_engine {
            match c.sl_reflex_sleep.as_str() {
                "on" => set("LEONI_SL_REFLEX_SLEEP", "1".to_string()),
                "off" => set("LEONI_SL_REFLEX_SLEEP", "0".to_string()),
                _ => {}
            }
            match c.reflex_cpu_sleep.as_str() {
                "always" => set("LEONI_REFLEX_CPU_SLEEP", "always".to_string()),
                "never" => set("LEONI_REFLEX_CPU_SLEEP", "never".to_string()),
                _ => {}
            }
            match c.dlss_keep_sr.as_str() {
                "on" => set("LEONI_DLSS_KEEP_SR", "1".to_string()),
                "off" => set("LEONI_DLSS_KEEP_SR", "0".to_string()),
                _ => {}
            }
            if c.dlss_int8_fg {
                set("LEONI_DLSS_INT8_FG", "1".to_string());
            }
        }
        // Strictly suppress MFG Unlocker whenever DLSS INT8 FG is enabled to prevent NGX double-hook crashes.
        if c.use_mfg_unlocker && !c.dlss_int8_fg {
            let mfg_dll = paths.bin_dir.join("mfg").join("dlssg_to_fsr3_amd_is_better.dll");
            let alt_mfg = paths.bin_dir.join("dlss-mfg").join("nvngx_dlssg.dll");
            if mfg_dll.is_file() {
                set("LEONI_MFG_UNLOCKER", mfg_dll.to_string_lossy().into_owned());
            } else if alt_mfg.is_file() {
                set("LEONI_MFG_UNLOCKER", alt_mfg.to_string_lossy().into_owned());
            } else {
                set("LEONI_MFG_UNLOCKER", "1".to_string());
            }
        }
    }
    if c.kept_mips_mb > 0 {
        set("LEONI_KEPT_MIPS_MB", c.kept_mips_mb.to_string());
    }
    if c.dstorage_cache_gb > 0 {
        set("LEONI_DSTORAGE_CACHE_GB", c.dstorage_cache_gb.to_string());
    }
    let effective_staging_mb = c.dstorage_staging_mb.clamp(32, 1024);
    set("LEONI_DSTORAGE_STAGING_MB", effective_staging_mb.to_string());
    if c.even_pacing {
        set("LEONI_EVEN_PACING", "1".to_string());
    }
    if c.texture_at_cache {
        set("LEONI_TEXTURE_AT_CACHE", "1".to_string());
    }
    if c.gpu_crash_diagnostics {
        set("LEONI_D3D12_DRED", "1".to_string());
    }
    if c.disable_native_mods {
        set("LEONI_NO_MODS", "1".to_string());
    } else if !c.mods_dir.is_empty() {
        set("LEONI_MODS_DIR", c.mods_dir.clone());
    }
    if !c.ds_triggers {
        set("LEONI_DS_TRIGGERS", "0".to_string());
    }
    if c.ds_trigger_strength != "strong" {
        set("LEONI_DS_TRIGGER_STRENGTH", c.ds_trigger_strength.clone());
    }
    if !c.ds_haptics {
        set("LEONI_DS_HAPTICS", "0".to_string());
    }
    if c.ds_lightbar != "dynamic" {
        set("LEONI_DS_LIGHTBAR", c.ds_lightbar.clone());
    }
    let mut owned = Vec::new();
    if c.ultimate_edition {
        owned.push("9PN4LLBR8RCH");
    }
    if c.bonus_content_pack {
        owned.push("9PLVSSH8849X");
    }
    if !owned.is_empty() {
        set("LEONI_OWNED", owned.join(","));
    }

    // All 3 engines read PascalCase `bindings.ini` via `LEONI_MNK_BINDINGS`.
    let bin_bindings = paths.bin_dir.join("bindings.ini");
    let bindings_path = if bin_bindings.is_file() {
        bin_bindings
    } else {
        paths.data_dir.join("bindings.ini")
    };
    set(
        "LEONI_MNK_BINDINGS",
        bindings_path.to_string_lossy().into_owned(),
    );
    if !c.xess_dir.is_empty()
        && (c.upscaler == "xess"
            || c.frame_gen_mode == "xess"
            || Path::new(&c.xess_dir).is_dir())
    {
        set("LEONI_XESS_PATH", c.xess_dir.clone());
    }
    if c.frame_gen_mode == "xess" {
        set("LEONI_XESS_FG", c.fg_multiplier.clamp(2, 4).to_string());
    }
    set("LEONI_DEFER_LISTS", c.defer_lists.clone());
    if c.vsync {
        set("LEONI_VSYNC", "1".to_string());
    }
    if c.ultrawide {
        set("LEONI_ULTRAWIDE", "1".to_string());
    }
    set("LEONI_OVERLAY_THEME", overlay_theme_env_value(&c.overlay_theme));
    let console_label = match c.console.as_str() {
        "ps5-pro" => "PS5 PRO",
        "series-s" => "XSS",
        _ => "XSX",
    };
    set("LEONI_CONSOLE_LABEL", console_label.to_string());
    if c.controls_mode == "pad" {
        set("LEONI_MNK", "0".to_string());
    }
    let perf_overlay_env = match c.perf_overlay_mode.as_str() {
        "off" => "0",
        "compact" => "simple",
        _ => "1",
    };
    set("LEONI_PERF_OVERLAY", perf_overlay_env.to_string());
    if c.hide_pipeline_banner {
        set("LEONI_HIDE_PIPELINE_BANNER", "1".to_string());
    }
    if c.game_language != "auto" {
        set("LEONI_GAME_LANGUAGE", c.game_language.clone());
    }
    if !c.async_compute {
        set("LEONI_ASYNC_COMPUTE", "0".to_string());
    }
    if c.lazy_pipelines {
        set("LEONI_LAZY_PIPELINES", "1".to_string());
    }
    if c.mip_bias != "auto" {
        set("LEONI_MIP_BIAS", c.mip_bias.clone());
    }
    match c.ds_input.as_str() {
        "native" => {
            set("LEONI_DUALSENSE", "native".to_string());
            set("LEONI_DS_SDL", "0".to_string());
        }
        "sdl" => {
            set("LEONI_DUALSENSE", "auto".to_string());
            set("LEONI_DS_SDL", "1".to_string());
        }
        _ => {}
    }

    // v4.0.0 engine optimization & audio switches
    // Note: `adaptive_city_cull` syncs via settings.ini so F10 stays live & editable mid-game.
    if c.tex_drain_budget_ms != "auto" {
        set("LEONI_TEX_DRAIN_BUDGET_MS", c.tex_drain_budget_ms.clone());
    }
    if c.tex_drain_frame_budget_ms != "auto" {
        set(
            "LEONI_TEX_DRAIN_FRAME_BUDGET_MS",
            c.tex_drain_frame_budget_ms.clone(),
        );
    }
    match c.amd_geom_fast_fp.as_str() {
        "on" => set("LEONI_AMD_GEOM_FAST_FP", "1".to_string()),
        "off" => set("LEONI_AMD_GEOM_FAST_FP", "0".to_string()),
        _ => {}
    }
    match c.amd_safe_hw_fp.as_str() {
        "on" => set("LEONI_AMD_SAFE_HW_FP", "1".to_string()),
        "off" => set("LEONI_AMD_SAFE_HW_FP", "0".to_string()),
        _ => {}
    }
    match c.rt_rehydrate_fast_trace.as_str() {
        "on" => set("LEONI_RT_REHYDRATE_FAST_TRACE", "1".to_string()),
        "off" => set("LEONI_RT_REHYDRATE_FAST_TRACE", "0".to_string()),
        _ => {}
    }
    match c.audio_async.as_str() {
        "on" => set("LEONI_AUDIO_ASYNC", "1".to_string()),
        "off" => set("LEONI_AUDIO_ASYNC", "0".to_string()),
        _ => {}
    }
    if c.audio_buffer_ms > 0 {
        set("LEONI_AUDIO_BUFFER_MS", c.audio_buffer_ms.to_string());
    }

    for (k, v) in parse_extra_switches(&c.extra_switches) {
        set(&k, v);
    }
    for (k, v) in parse_custom_env(&c.custom_env) {
        set(&k, v);
    }

    order
        .into_iter()
        .filter_map(|k| map.remove(&k).map(|v| (k, v)))
        .collect()
}

pub fn build_command(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
) -> Vec<String> {
    let c = cfg.clone().normalize(paths);
    let engine = resolve_engine(&c.engine_mode, hw);
    let mut cmd = vec![
        paths
            .runtime_exe_for(engine)
            .to_string_lossy()
            .into_owned(),
        "run".to_string(),
        c.game_exe.clone(),
        "--execute".to_string(),
        "--console".to_string(),
        runtime_console_arg(&c.console).to_string(),
    ];
    if c.stream_budget_mb > 0 {
        cmd.push("--stream-budget".to_string());
        cmd.push(c.stream_budget_mb.to_string());
    }
    if c.card_budget_mb > 0 {
        cmd.push("--card-budget".to_string());
        cmd.push(c.card_budget_mb.to_string());
    }
    if c.skip_intro {
        cmd.push("--".to_string());
        cmd.push("-skipToIIS".to_string());
    }
    cmd
}

pub fn build_prewarm_command(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
) -> Vec<String> {
    let c = cfg.clone().normalize(paths);
    let engine = resolve_engine(&c.engine_mode, hw);
    let exe = paths
        .runtime_exe_for(engine)
        .to_string_lossy()
        .into_owned();
    let game_dir = Path::new(&c.game_exe)
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_string_lossy()
        .into_owned();
    let mut cmd = vec![exe, "prepare-shaders".to_string(), game_dir];
    // Fallback v3.5.9 core (v0.7.7) does not accept --console on prepare-shaders;
    // Unified v4.0.3 and Fallback v3.7.1 (v0.8.1) both accept --console.
    if matches!(engine, ActiveEngine::Unified | ActiveEngine::Fallback) {
        cmd.push("--console".to_string());
        cmd.push(runtime_console_arg(&c.console).to_string());
    }
    cmd.push("--prepare-mode".to_string());
    cmd.push(c.prepare_mode);
    cmd
}

pub fn format_command_preview(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
) -> String {
    let env_vars = build_env_vars(cfg, paths, hw);
    let cmd = build_command(cfg, paths, hw);
    let mut lines = Vec::with_capacity(env_vars.len() + 2);
    for (k, v) in env_vars {
        lines.push(format!("{k}={v}"));
    }
    lines.push(String::new());
    let joined = cmd
        .iter()
        .map(|arg| {
            if arg.contains(' ') {
                format!("\"{arg}\"")
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    lines.push(joined);
    lines.join("\n")
}

pub fn sync_nr_fg_ini(cfg: &LeoniConfig, paths: &LeoniPaths) -> std::io::Result<Option<PathBuf>> {
    let c = cfg.clone().normalize(paths);
    let ini_path = PathBuf::from(&c.anr_dir).join("nr_fg.ini");
    let Some(parent) = ini_path.parent() else {
        return Ok(None);
    };
    if !parent.is_dir() {
        return Ok(None);
    }
    let content = format!(
        "; ANR FG V.B20 (Apex Neural Rendering) - managed by PROJECT LEONI\n\
         build = user\n\
         path = {}\n\
         model_size = auto\n\
         model_note = ANR FG\n\
         nits_per_unit = 80\n\
         max_generated = 5\n\
         scene_cut = {}\n",
        c.anr_path,
        if c.anr_scene_cut { 1 } else { 0 }
    );
    fs::write(&ini_path, content)?;
    Ok(Some(ini_path))
}

const DEFAULT_LOD_UNTESTED: &[(&str, &str)] = &[
    // Console Default quality across shadows, RT, GI, reflections, water,
    // volumetrics, textures, tessellation, hair, decals, and BVH; trims ONLY
    // geometry, grass, small-prop, and distant vehicle LOD distances.
    ("lod_scale", "0.75"),
    ("small_cull_threshold", "2"),
    ("grass_lod", "0.75"),
    ("vehicle_hd_count", "2"),
    ("vehicle_lod_bias", "-0.5"),
];

const CPU_BOOST_UNTESTED: &[(&str, &str)] = &[
    ("lod_scale", "0.5"),
    ("small_cull_threshold", "2"),
    ("grass_lod", "0.5"),
    ("vehicle_hd_count", "2"),
    ("vehicle_lod_bias", "-0.5"),
    ("tree_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("tessellation", "low"),
    ("imposter_quality", "low"),
    ("damage_models_enabled", "off"),
    ("hair_simulation_quality", "low"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("particle_quality", "low"),
    ("bvh_quality", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("directional_shadow_quality", "medium"),
    ("local_shadow_quality", "low"),
    ("shadow_grass_shadows", "low"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
];

const UQ_SMOOTH_UNTESTED: &[(&str, &str)] = &[
    ("lod_scale", "0.5"),
    ("small_cull_threshold", "2"),
    ("grass_lod", "0.5"),
    ("vehicle_hd_count", "2"),
    ("vehicle_lod_bias", "-0.5"),
    ("tree_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("tessellation", "low"),
    ("imposter_quality", "low"),
    ("damage_models_enabled", "off"),
    ("hair_simulation_quality", "low"),
    ("hair_gpu_memory_budget", "low"),
    ("fur_display_quality", "low"),
    ("particle_quality", "low"),
    ("decal_quality", "medium"),
    ("deepsurface_quality", "low"),
    ("global_illumination_quality", "medium"),
    ("lighting_quality", "medium"),
    ("reflection_quality", "low"),
    ("mirror_quality", "low"),
    ("ssro_sample_count", "1"),
    ("subsurface_scatter_quality", "medium"),
    ("alpha_transmission", "medium"),
    ("pom_quality", "low"),
    ("timecycle_quality", "medium"),
    ("bvh_quality", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("directional_shadow_quality", "medium"),
    ("local_shadow_quality", "low"),
    ("shadow_soft_shadows", "low"),
    ("shadow_grass_shadows", "low"),
    ("shadow_alpha_shadow_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("directional_screen_space_shadow_quality", "0"),
    ("world_height_shadow_quality", "0"),
    ("water_quality", "medium"),
    ("water_lighting_quality", "medium"),
    ("water_reflection_res_x", "512"),
    ("water_reflection_res_y", "256"),
    ("water_reflection_ssr", "off"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("water_tessellation_quality", "low"),
    ("volumetrics_quality", "low"),
    ("volumetrics_lighting_quality", "low"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
];

const UQ_BALANCED_UNTESTED: &[(&str, &str)] = &[
    ("lod_scale", "0.75"),
    ("small_cull_threshold", "1"),
    ("grass_lod", "0.75"),
    ("vehicle_hd_count", "2"),
    ("vehicle_lod_bias", "0"),
    ("tree_quality", "medium"),
    ("tree_tessellation_enabled", "off"),
    ("tessellation", "medium"),
    ("imposter_quality", "medium"),
    ("damage_models_enabled", "on"),
    ("hair_simulation_quality", "medium"),
    ("hair_gpu_memory_budget", "medium"),
    ("fur_display_quality", "low"),
    ("particle_quality", "medium"),
    ("decal_quality", "medium"),
    ("deepsurface_quality", "low"),
    ("global_illumination_quality", "medium"),
    ("lighting_quality", "medium"),
    ("reflection_quality", "low"),
    ("mirror_quality", "medium"),
    ("ssro_sample_count", "2"),
    ("subsurface_scatter_quality", "medium"),
    ("alpha_transmission", "medium"),
    ("pom_quality", "medium"),
    ("timecycle_quality", "medium"),
    ("bvh_quality", "high"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "on"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "medium"),
    ("shadow_soft_shadows", "medium"),
    ("shadow_grass_shadows", "medium"),
    ("shadow_alpha_shadow_quality", "medium"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("directional_screen_space_shadow_quality", "0"),
    ("world_height_shadow_quality", "0"),
    ("water_quality", "medium"),
    ("water_lighting_quality", "medium"),
    ("water_reflection_res_x", "512"),
    ("water_reflection_res_y", "256"),
    ("water_reflection_ssr", "on"),
    ("water_simulation_quality", "medium"),
    ("water_surface_wave_sim_quality", "medium"),
    ("water_tessellation_quality", "low"),
    ("volumetrics_quality", "medium"),
    ("volumetrics_lighting_quality", "medium"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
];

const UQ_HIGH_UNTESTED: &[(&str, &str)] = &[
    // Calibrated directly against Xbox Series X console defaults (never enables
    // unshipped shadow passes like world_height_shadow/screen_space_shadow or pushes
    // GI/reflections/RT shadows above the console's own baseline; leaves console
    // Custom 4 water_quality and volumetrics_quality untouched).
    ("lod_scale", "0.75"),
    ("small_cull_threshold", "1"),
    ("grass_lod", "0.75"),
    ("vehicle_hd_count", "2"),
    ("vehicle_lod_bias", "0"),
    ("tree_quality", "medium"),
    ("tree_tessellation_enabled", "off"),
    ("tessellation", "medium"),
    ("imposter_quality", "medium"),
    ("damage_models_enabled", "on"),
    ("hair_simulation_quality", "medium"),
    ("hair_gpu_memory_budget", "medium"),
    ("fur_display_quality", "medium"),
    ("particle_quality", "medium"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "medium"),
    ("global_illumination_quality", "medium"),
    ("lighting_quality", "medium"),
    ("reflection_quality", "low"),
    ("mirror_quality", "high"),
    ("ssro_sample_count", "2"),
    ("subsurface_scatter_quality", "medium"),
    ("alpha_transmission", "high"),
    ("pom_quality", "medium"),
    ("timecycle_quality", "medium"),
    ("bvh_quality", "high"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "on"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("shadow_soft_shadows", "high"),
    ("shadow_grass_shadows", "medium"),
    ("shadow_alpha_shadow_quality", "medium"),
    ("shadow_alpha_tinted_shadows", "on"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("directional_screen_space_shadow_quality", "0"),
    ("world_height_shadow_quality", "0"),
    ("water_lighting_quality", "high"),
    ("water_reflection_res_x", "512"),
    ("water_reflection_res_y", "256"),
    ("water_reflection_ssr", "on"),
    ("water_simulation_quality", "medium"),
    ("water_surface_wave_sim_quality", "medium"),
    ("water_tessellation_quality", "low"),
    ("volumetrics_lighting_quality", "medium"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
];

const LOW_UNTESTED: &[(&str, &str)] = &[
    ("lod_scale", "0.5"),
    ("small_cull_threshold", "2"),
    ("grass_lod", "0.25"),
    ("vehicle_hd_count", "1"),
    ("vehicle_lod_bias", "-1"),
    ("tree_quality", "low"),
    ("tree_tessellation_enabled", "off"),
    ("tessellation", "low"),
    ("imposter_quality", "low"),
    ("damage_models_enabled", "off"),
    ("hair_simulation_quality", "low"),
    ("hair_gpu_memory_budget", "low"),
    ("fur_display_quality", "low"),
    ("particle_quality", "low"),
    ("decal_quality", "low"),
    ("deepsurface_quality", "low"),
    ("global_illumination_quality", "low"),
    ("lighting_quality", "low"),
    ("reflection_quality", "low"),
    ("mirror_quality", "low"),
    ("ssro_sample_count", "1"),
    ("subsurface_scatter_quality", "low"),
    ("alpha_transmission", "low"),
    ("pom_quality", "low"),
    ("timecycle_quality", "low"),
    ("bvh_quality", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("directional_shadow_quality", "low"),
    ("local_shadow_quality", "low"),
    ("shadow_soft_shadows", "low"),
    ("shadow_grass_shadows", "low"),
    ("shadow_alpha_shadow_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_long_shadows", "off"),
    ("shadow_particle_shadows", "off"),
    ("directional_screen_space_shadow_quality", "0"),
    ("world_height_shadow_quality", "0"),
    ("water_quality", "low"),
    ("water_lighting_quality", "low"),
    ("water_reflection_res_x", "256"),
    ("water_reflection_res_y", "128"),
    ("water_reflection_ssr", "off"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("water_tessellation_quality", "low"),
    ("volumetrics_quality", "low"),
    ("volumetrics_lighting_quality", "low"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
    ("texture_streaming_quality", "low"),
    ("max_tex_upgrades_per_frame", "2"),
    ("decoration_resolution_shift", "2"),
    ("ped_max_texture_quality", "low"),
    ("ped_prop_max_texture_quality", "low"),
    ("vehicle_max_texture_quality", "low"),
    ("weapon_max_texture_quality", "low"),
];

const MEDIUM_UNTESTED: &[(&str, &str)] = &[
    ("lod_scale", "0.75"),
    ("small_cull_threshold", "1"),
    ("grass_lod", "0.75"),
    ("vehicle_hd_count", "2"),
    ("vehicle_lod_bias", "0"),
    ("tree_quality", "medium"),
    ("tree_tessellation_enabled", "off"),
    ("tessellation", "medium"),
    ("imposter_quality", "medium"),
    ("damage_models_enabled", "on"),
    ("hair_simulation_quality", "medium"),
    ("hair_gpu_memory_budget", "medium"),
    ("fur_display_quality", "medium"),
    ("particle_quality", "medium"),
    ("decal_quality", "medium"),
    ("deepsurface_quality", "medium"),
    ("global_illumination_quality", "medium"),
    ("lighting_quality", "medium"),
    ("reflection_quality", "medium"),
    ("mirror_quality", "medium"),
    ("ssro_sample_count", "2"),
    ("subsurface_scatter_quality", "medium"),
    ("alpha_transmission", "medium"),
    ("pom_quality", "medium"),
    ("timecycle_quality", "medium"),
    ("bvh_quality", "medium"),
    ("rt_directional_shadows", "medium"),
    ("rt_local_shadows", "medium"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "on"),
    ("directional_shadow_quality", "medium"),
    ("local_shadow_quality", "medium"),
    ("shadow_soft_shadows", "medium"),
    ("shadow_grass_shadows", "medium"),
    ("shadow_alpha_shadow_quality", "medium"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_long_shadows", "on"),
    ("shadow_particle_shadows", "off"),
    ("directional_screen_space_shadow_quality", "1"),
    ("world_height_shadow_quality", "1"),
    ("water_quality", "medium"),
    ("water_lighting_quality", "medium"),
    ("water_reflection_res_x", "512"),
    ("water_reflection_res_y", "256"),
    ("water_reflection_ssr", "on"),
    ("water_simulation_quality", "medium"),
    ("water_surface_wave_sim_quality", "medium"),
    ("water_tessellation_quality", "medium"),
    ("volumetrics_quality", "medium"),
    ("volumetrics_lighting_quality", "medium"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
    ("texture_streaming_quality", "medium"),
    ("max_tex_upgrades_per_frame", "5"),
    ("decoration_resolution_shift", "1"),
    ("ped_max_texture_quality", "medium"),
    ("ped_prop_max_texture_quality", "medium"),
    ("vehicle_max_texture_quality", "medium"),
    ("weapon_max_texture_quality", "medium"),
];

const HIGH_UNTESTED: &[(&str, &str)] = &[
    ("lod_scale", "1"),
    ("small_cull_threshold", "1"),
    ("grass_lod", "1"),
    ("vehicle_hd_count", "4"),
    ("vehicle_lod_bias", "0"),
    ("tree_quality", "high"),
    ("tree_tessellation_enabled", "on"),
    ("tessellation", "high"),
    ("imposter_quality", "high"),
    ("damage_models_enabled", "on"),
    ("hair_simulation_quality", "high"),
    ("hair_gpu_memory_budget", "high"),
    ("fur_display_quality", "high"),
    ("particle_quality", "high"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "high"),
    ("global_illumination_quality", "high"),
    ("lighting_quality", "high"),
    ("reflection_quality", "high"),
    ("mirror_quality", "high"),
    ("ssro_sample_count", "4"),
    ("subsurface_scatter_quality", "high"),
    ("alpha_transmission", "high"),
    ("pom_quality", "high"),
    ("timecycle_quality", "high"),
    ("bvh_quality", "high"),
    ("rt_directional_shadows", "high"),
    ("rt_local_shadows", "high"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("shadow_soft_shadows", "high"),
    ("shadow_grass_shadows", "high"),
    ("shadow_alpha_shadow_quality", "high"),
    ("shadow_alpha_tinted_shadows", "on"),
    ("shadow_long_shadows", "on"),
    ("shadow_particle_shadows", "on"),
    ("directional_screen_space_shadow_quality", "2"),
    ("world_height_shadow_quality", "2"),
    ("water_quality", "high"),
    ("water_lighting_quality", "high"),
    ("water_reflection_res_x", "1024"),
    ("water_reflection_res_y", "512"),
    ("water_reflection_ssr", "on"),
    ("water_simulation_quality", "high"),
    ("water_surface_wave_sim_quality", "high"),
    ("water_tessellation_quality", "high"),
    ("volumetrics_quality", "high"),
    ("volumetrics_lighting_quality", "high"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
    ("texture_streaming_quality", "high"),
    ("max_tex_upgrades_per_frame", "10"),
    ("decoration_resolution_shift", "0"),
    ("ped_max_texture_quality", "high"),
    ("ped_prop_max_texture_quality", "high"),
    ("vehicle_max_texture_quality", "high"),
    ("weapon_max_texture_quality", "high"),
];

const ULTRA_UNTESTED: &[(&str, &str)] = &[
    ("lod_scale", "1"),
    ("small_cull_threshold", "1"),
    ("grass_lod", "1"),
    ("vehicle_hd_count", "4"),
    ("vehicle_lod_bias", "0"),
    ("tree_quality", "ultra"),
    ("tree_tessellation_enabled", "on"),
    ("tessellation", "ultra"),
    ("imposter_quality", "ultra"),
    ("damage_models_enabled", "on"),
    ("hair_simulation_quality", "ultra"),
    ("hair_gpu_memory_budget", "ultra"),
    ("fur_display_quality", "ultra"),
    ("particle_quality", "ultra"),
    ("decal_quality", "ultra"),
    ("deepsurface_quality", "ultra"),
    ("global_illumination_quality", "ultra"),
    ("lighting_quality", "ultra"),
    ("reflection_quality", "ultra"),
    ("mirror_quality", "ultra"),
    ("ssro_sample_count", "4"),
    ("subsurface_scatter_quality", "ultra"),
    ("alpha_transmission", "ultra"),
    ("pom_quality", "ultra"),
    ("timecycle_quality", "ultra"),
    ("bvh_quality", "ultra"),
    ("rt_directional_shadows", "ultra"),
    ("rt_local_shadows", "ultra"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("directional_shadow_quality", "ultra"),
    ("local_shadow_quality", "ultra"),
    ("shadow_soft_shadows", "ultra"),
    ("shadow_grass_shadows", "ultra"),
    ("shadow_alpha_shadow_quality", "ultra"),
    ("shadow_alpha_tinted_shadows", "on"),
    ("shadow_long_shadows", "on"),
    ("shadow_particle_shadows", "on"),
    ("directional_screen_space_shadow_quality", "3"),
    ("world_height_shadow_quality", "3"),
    ("water_quality", "ultra"),
    ("water_lighting_quality", "ultra"),
    ("water_reflection_res_x", "1024"),
    ("water_reflection_res_y", "512"),
    ("water_reflection_ssr", "on"),
    ("water_simulation_quality", "ultra"),
    ("water_surface_wave_sim_quality", "ultra"),
    ("water_tessellation_quality", "ultra"),
    ("volumetrics_quality", "ultra"),
    ("volumetrics_lighting_quality", "ultra"),
    ("volumetrics_raymarch_resolution_unclamped", "off"),
    ("texture_streaming_quality", "ultra"),
    ("max_tex_upgrades_per_frame", "10"),
    ("decoration_resolution_shift", "0"),
    ("ped_max_texture_quality", "ultra"),
    ("ped_prop_max_texture_quality", "ultra"),
    ("vehicle_max_texture_quality", "ultra"),
    ("weapon_max_texture_quality", "ultra"),
];

const PS5_PRO_UNTESTED: &[(&str, &str)] = &[
    ("bvh_quality", "ultra"),
    ("rt_directional_shadows", "low"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("global_illumination_quality", "high"),
    ("reflection_quality", "high"),
    ("mirror_quality", "high"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("shadow_soft_shadows", "high"),
    ("directional_screen_space_shadow_quality", "2"),
    ("lighting_quality", "high"),
    ("particle_quality", "high"),
    ("subsurface_scatter_quality", "high"),
    ("tessellation", "high"),
    ("texture_quality", "high"),
    ("volumetrics_quality", "medium"),
    ("water_quality", "high"),
    ("async_compute_enabled", "on"),
    ("damage_models_enabled", "on"),
    ("decal_quality", "high"),
    ("decoration_resolution_shift", "0"),
    ("deepsurface_quality", "high"),
    ("fur_display_quality", "high"),
    ("hair_gpu_memory_budget", "high"),
    ("hair_simulation_quality", "high"),
    ("texture_streaming_quality", "medium"),
    ("ped_max_texture_quality", "high"),
    ("ped_prop_max_texture_quality", "high"),
    ("pom_quality", "high"),
    ("shadow_alpha_shadow_quality", "high"),
    ("shadow_alpha_tinted_shadows", "on"),
    ("shadow_grass_shadows", "high"),
    ("shadow_long_shadows", "on"),
    ("shadow_particle_shadows", "on"),
    ("tree_tessellation_enabled", "off"),
    ("vehicle_max_texture_quality", "ultra"),
    ("vehicle_hd_count", "2"),
    ("volumetrics_lighting_quality", "medium"),
    ("volumetrics_raymarch_resolution_unclamped", "on"),
    ("water_lighting_quality", "high"),
    ("water_simulation_quality", "high"),
    ("water_surface_wave_sim_quality", "high"),
    ("weapon_max_texture_quality", "medium"),
    ("map_msaa", "on"),
    ("vrs_enabled", "on"),
    ("timecycle_quality", "medium"),
];

fn graphics_preset_untested(preset: &str) -> &'static [(&'static str, &'static str)] {
    match preset {
        "default_lod" => DEFAULT_LOD_UNTESTED,
        "cpu_boost" => CPU_BOOST_UNTESTED,
        "uq_smooth" => UQ_SMOOTH_UNTESTED,
        "uq_balanced" => UQ_BALANCED_UNTESTED,
        "uq_high" => UQ_HIGH_UNTESTED,
        "low" => LOW_UNTESTED,
        "medium" => MEDIUM_UNTESTED,
        "high" => HIGH_UNTESTED,
        "ultra" => ULTRA_UNTESTED,
        _ => &[],
    }
}

fn remove_ini_keys(lines: &mut Vec<String>, section: &str, keys: &[&str]) {
    let header = format!("[{section}]");
    let mut cur_section = String::new();
    lines.retain(|line| {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            cur_section = t.to_string();
            return true;
        }
        if cur_section.eq_ignore_ascii_case(&header)
            && !t.is_empty()
            && !t.starts_with([';', '#'])
            && let Some((k, _)) = t.split_once('=')
            && keys.contains(&k.trim())
        {
            return false;
        }
        true
    });
}

fn upsert_ini_key(lines: &mut Vec<String>, section: &str, key: &str, value: &str) {
    let target_line = format!("{key} = {value}");
    let header = format!("[{section}]");

    let mut cur_section = String::new();
    for line in lines.iter_mut() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            cur_section = t.to_string();
            continue;
        }
        if cur_section.eq_ignore_ascii_case(&header)
            && !t.is_empty()
            && !t.starts_with([';', '#'])
            && let Some((k, _)) = t.split_once('=')
            && k.trim() == key
        {
            *line = target_line;
            return;
        }
    }

    if let Some(sec_idx) = lines
        .iter()
        .position(|l| l.trim().eq_ignore_ascii_case(&header))
    {
        let end = lines[sec_idx + 1..]
            .iter()
            .position(|l| l.trim().starts_with('['))
            .map_or(lines.len(), |n| sec_idx + 1 + n);
        let insert_at = (sec_idx + 1..end)
            .rev()
            .find(|&i| {
                let t = lines[i].trim();
                !t.is_empty() && !t.starts_with([';', '#'])
            })
            .map_or(sec_idx + 1, |i| i + 1);
        lines.insert(insert_at, target_line);
    } else {
        if !lines.is_empty() && !lines.last().is_some_and(|l| l.is_empty()) {
            lines.push(String::new());
        }
        lines.push(header);
        lines.push(target_line);
    }
}

pub fn sync_settings_ini(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
    ini_override: Option<&Path>,
) -> std::io::Result<PathBuf> {
    let c = cfg.clone().normalize(paths);
    let engine = resolve_engine(&c.engine_mode, hw);
    let ini_path = ini_override
        .map(Path::to_path_buf)
        .unwrap_or_else(|| paths.settings_ini_path.clone());
    if let Some(parent) = ini_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let existing = fs::read_to_string(&ini_path).unwrap_or_default();
    let mut lines: Vec<String> = if existing.trim().is_empty() {
        vec![
            "; Managed by PROJECT LEONI Launcher (edits inside F10 menu also persist here)".to_string(),
            "[picture]".to_string(),
        ]
    } else {
        existing
            .trim_start_matches('\u{FEFF}')
            .lines()
            .map(str::to_owned)
            .collect()
    };

    let eff_upscaler = c.effective_upscaler_for(engine);
    let upscaler_mode = if c.upscaler == "off" {
        "native"
    } else {
        c.upscaler_mode.as_str()
    };
    let fg_val = if c.frame_gen_mode == "off" {
        "off".to_string()
    } else {
        let mult = match c.frame_gen_mode.as_str() {
            "fsr" => 2,
            "dlss" | "mvfg" | "xess" => c.fg_multiplier.clamp(2, 4),
            _ => c.fg_multiplier.clamp(2, 6),
        };
        format!("{mult}x")
    };

    let scaling_mode = if eff_upscaler == "off" {
        c.scaling_mode.as_str()
    } else {
        "default"
    };
    let fg_generator = if c.frame_gen_mode == "off" {
        "default"
    } else {
        c.frame_gen_mode.as_str()
    };
    let switch_str = |b: bool| if b { "on" } else { "off" };
    // `resolution` is launch-only (`LEONI_RESOLUTION`); remove any legacy key from settings.ini
    // so the engine never logs a spurious startup warning.
    remove_ini_keys(&mut lines, "picture", &["resolution", "sync_interval"]);
    // Unified v4.0.3 and Fallback v3.7.1 (v0.8.1) accept 20/30/40/60/120 directly in settings.ini;
    // Fallback v3.5.9 (v0.7.7) accepts 20/30/40/60 and takes 120 via LEONI_FRAME_RATE.
    let is_v08_engine = matches!(engine, ActiveEngine::Unified | ActiveEngine::Fallback);
    let ini_frame_rate = match c.fps_cap {
        20 => "20",
        30 => "30",
        40 => "40",
        60 => "60",
        120 if is_v08_engine => "120",
        _ => "default",
    };

    let ini_sharpener = if !is_v08_engine && c.upscaler_sharpener == "nis" {
        "rcas"
    } else {
        c.upscaler_sharpener.as_str()
    };

    upsert_ini_key(&mut lines, "picture", "hdr", switch_str(c.hdr));
    if c.hdr_peak_brightness == "default" {
        remove_ini_keys(&mut lines, "picture", &["hdr_peak_brightness"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "hdr_peak_brightness", &c.hdr_peak_brightness);
    }
    if c.hdr_black_level == "default" {
        remove_ini_keys(&mut lines, "picture", &["hdr_black_level"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "hdr_black_level", &c.hdr_black_level);
    }
    if c.hdr_brightness == "default" {
        remove_ini_keys(&mut lines, "picture", &["hdr_brightness"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "hdr_brightness", &c.hdr_brightness);
    }
    if c.hdr_paper_white == "default" {
        remove_ini_keys(&mut lines, "picture", &["hdr_paper_white"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "hdr_paper_white", &c.hdr_paper_white);
    }
    upsert_ini_key(&mut lines, "picture", "frame_rate", ini_frame_rate);
    upsert_ini_key(&mut lines, "picture", "upscaler", eff_upscaler);
    upsert_ini_key(&mut lines, "picture", "upscaler_mode", upscaler_mode);
    upsert_ini_key(&mut lines, "picture", "upscaler_sharpening", &c.sharpening);
    upsert_ini_key(&mut lines, "picture", "upscaler_sharpener", ini_sharpener);
    upsert_ini_key(&mut lines, "picture", "scaling_mode", scaling_mode);
    upsert_ini_key(&mut lines, "picture", "frame_generation", &fg_val);
    upsert_ini_key(&mut lines, "picture", "frame_generator", fg_generator);
    upsert_ini_key(
        &mut lines,
        "picture",
        "antilag2",
        if c.antilag2 && c.frame_gen_mode == "off" {
            "on"
        } else {
            "off"
        },
    );
    if hw.gpu_vendor == GpuVendor::Nvidia {
        upsert_ini_key(&mut lines, "picture", "reflex", effective_reflex_mode(&c, hw));
        upsert_ini_key(
            &mut lines,
            "picture",
            "ray_reconstruction",
            switch_str(effective_ray_reconstruction(&c, hw)),
        );
        upsert_ini_key(&mut lines, "picture", "neural_rendering", switch_str(c.neural_rendering));
        upsert_ini_key(&mut lines, "picture", "neural_rendering_scale", &c.neural_rendering_scale);
        upsert_ini_key(&mut lines, "picture", "frame_warp", switch_str(c.frame_warp));
        upsert_ini_key(&mut lines, "picture", "frame_warp_reach", &c.frame_warp_reach);
    } else {
        // Keep NVIDIA-only features explicitly off on AMD/Intel GPUs so stale settings
        // never surface `FRAME WARP: MISSING DLL` in F9/F10 overlays.
        upsert_ini_key(&mut lines, "picture", "ray_reconstruction", "off");
        upsert_ini_key(&mut lines, "picture", "neural_rendering", "off");
        upsert_ini_key(&mut lines, "picture", "frame_warp", "off");
        remove_ini_keys(&mut lines, "picture", &["reflex", "frame_warp_reach", "neural_rendering_scale"]);
    }
    upsert_ini_key(&mut lines, "picture", "perf_alerts", &c.perf_alerts);
    upsert_ini_key(&mut lines, "picture", "rain_fix", "default");
    // Unified v3.7.1 and Fallbacks v3.6.0 / v3.5.9 all support stick sensitivity & curve keys.
    upsert_ini_key(&mut lines, "picture", "left_stick_sensitivity", &c.left_stick_sensitivity);
    upsert_ini_key(&mut lines, "picture", "left_stick_curve", &c.left_stick_curve);
    upsert_ini_key(&mut lines, "picture", "right_stick_sensitivity", &c.right_stick_sensitivity);
    upsert_ini_key(&mut lines, "picture", "right_stick_curve", &c.right_stick_curve);
    upsert_ini_key(&mut lines, "picture", "texture_detail", &c.texture_detail);
    upsert_ini_key(&mut lines, "picture", "first_person", switch_str(c.first_person));
    upsert_ini_key(&mut lines, "picture", "vignette", switch_str(c.vignette));
    upsert_ini_key(&mut lines, "picture", "display_mode", &c.display_mode);
    upsert_ini_key(&mut lines, "picture", "panel_scale", &c.panel_scale);
    if is_v08_engine {
        upsert_ini_key(&mut lines, "picture", "panel_position", &c.panel_position);
        upsert_ini_key(&mut lines, "picture", "menu_scale", &c.menu_scale);
        upsert_ini_key(&mut lines, "picture", "overlay_opacity", &c.overlay_opacity);
    } else {
        // Fallback v3.5.9 predates v0.8.0 overlay panel settings.
        remove_ini_keys(
            &mut lines,
            "picture",
            &["panel_position", "menu_scale", "overlay_opacity"],
        );
    }
    if c.gamma == "default" {
        remove_ini_keys(&mut lines, "picture", &["gamma"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "gamma", &c.gamma);
    }
    if c.taa == "default" {
        remove_ini_keys(&mut lines, "picture", &["taa"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "taa", &c.taa);
    }
    if c.motion_blur == "default" {
        remove_ini_keys(&mut lines, "picture", &["motion_blur"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "motion_blur", &c.motion_blur);
    }
    if c.motion_blur_limit == "default" {
        remove_ini_keys(&mut lines, "picture", &["motion_blur_limit"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "motion_blur_limit", &c.motion_blur_limit);
    }
    if c.motion_blur_scale == "default" {
        remove_ini_keys(&mut lines, "picture", &["motion_blur_scale"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "motion_blur_scale", &c.motion_blur_scale);
    }
    if c.first_person_fov == "default" {
        remove_ini_keys(&mut lines, "picture", &["first_person_fov"]);
    } else {
        upsert_ini_key(&mut lines, "picture", "first_person_fov", &c.first_person_fov);
    }
    upsert_ini_key(&mut lines, "picture", "draw_scale", &c.draw_scale);
    if engine == ActiveEngine::Unified {
        upsert_ini_key(&mut lines, "picture", "adaptive_city_cull", &c.adaptive_city_cull_mode);
        upsert_ini_key(&mut lines, "picture", "rt_denoise", &c.rt_denoise);
    } else {
        remove_ini_keys(&mut lines, "picture", &["adaptive_city_cull", "rt_denoise"]);
    }
    upsert_ini_key(&mut lines, "picture", "crowd_density", &c.crowd_density);
    upsert_ini_key(&mut lines, "picture", "traffic_density", &c.traffic_density);
    upsert_ini_key(&mut lines, "picture", "depth_of_field", switch_str(c.depth_of_field));
    upsert_ini_key(&mut lines, "picture", "aim_vignette", switch_str(c.aim_vignette));
    upsert_ini_key(&mut lines, "picture", "dark_edges", switch_str(c.dark_edges));
    upsert_ini_key(&mut lines, "picture", "heat_haze", switch_str(c.heat_haze));

    // Clear all launcher-managed [untested] tier keys (union of every preset table
    // plus legacy aliases and stale desired_fps) so switching presets or returning
    // to "default" never leaves orphaned overrides behind.
    let mut managed_keys: Vec<&str> = Vec::new();
    for table in [
        DEFAULT_LOD_UNTESTED,
        CPU_BOOST_UNTESTED,
        UQ_SMOOTH_UNTESTED,
        UQ_BALANCED_UNTESTED,
        UQ_HIGH_UNTESTED,
        LOW_UNTESTED,
        MEDIUM_UNTESTED,
        HIGH_UNTESTED,
        ULTRA_UNTESTED,
        PS5_PRO_UNTESTED,
    ] {
        for &(k, _) in table {
            if !managed_keys.contains(&k) {
                managed_keys.push(k);
            }
        }
    }
    managed_keys.extend_from_slice(&[
        "desired_fps",
        "graphics_quality_preset",
        "object_detail_distance",
        "texture_upgrades_a_frame",
        "decoration_texture_shift",
        "people_texture_limit",
        "people_props_texture_limit",
        "vehicle_texture_limit",
        "weapon_texture_limit",
        "lod_scale",
        "max_tex_upgrades_per_frame",
        "decoration_resolution_shift",
        "ped_max_texture_quality",
        "ped_prop_max_texture_quality",
        "vehicle_max_texture_quality",
        "weapon_max_texture_quality",
        // Curated RAGE [untested] keys managed by World -> Advanced RAGE Overrides
        "rt_directional_shadows",
        "rt_local_shadows",
        "rt_lod_light_shadows",
        "rt_dynamic_shadows",
        "bvh_quality",
        "directional_shadow_quality",
        "local_shadow_quality",
        "shadow_soft_shadows",
        "shadow_grass_shadows",
        "shadow_long_shadows",
        "shadow_particle_shadows",
        "directional_screen_space_shadow_quality",
        "global_illumination_quality",
        "lighting_quality",
        "reflection_quality",
        "mirror_quality",
        "volumetrics_quality",
        "water_quality",
        "water_reflection_ssr",
        "grass_lod",
        "small_cull_threshold",
        "tree_quality",
        "tessellation",
        "particle_quality",
        "decal_quality",
        "hair_simulation_quality",
        "vrs_enabled",
    ]);
    remove_ini_keys(&mut lines, "untested", &managed_keys);
    let active_untested = if c.graphics_preset != "default" {
        graphics_preset_untested(&c.graphics_preset)
    } else if c.console == "ps5-pro" {
        PS5_PRO_UNTESTED
    } else {
        &[]
    };
    for &(k, v) in active_untested {
        upsert_ini_key(&mut lines, "untested", k, v);
    }

    // Apply per-knob RAGE [untested] overrides on top of the active preset when != "default".
    let rage_overrides: [(&str, &str); 28] = [
        ("rt_directional_shadows", &c.rage_rt_directional_shadows),
        ("rt_local_shadows", &c.rage_rt_local_shadows),
        ("rt_lod_light_shadows", &c.rage_rt_lod_light_shadows),
        ("rt_dynamic_shadows", &c.rage_rt_dynamic_shadows),
        ("bvh_quality", &c.rage_bvh_quality),
        ("directional_shadow_quality", &c.rage_directional_shadow_quality),
        ("local_shadow_quality", &c.rage_local_shadow_quality),
        ("shadow_soft_shadows", &c.rage_shadow_soft_shadows),
        ("shadow_grass_shadows", &c.rage_shadow_grass_shadows),
        ("shadow_long_shadows", &c.rage_shadow_long_shadows),
        ("shadow_particle_shadows", &c.rage_shadow_particle_shadows),
        (
            "directional_screen_space_shadow_quality",
            &c.rage_directional_screen_space_shadow_quality,
        ),
        ("global_illumination_quality", &c.rage_global_illumination_quality),
        ("lighting_quality", &c.rage_lighting_quality),
        ("reflection_quality", &c.rage_reflection_quality),
        ("mirror_quality", &c.rage_mirror_quality),
        ("volumetrics_quality", &c.rage_volumetrics_quality),
        ("water_quality", &c.rage_water_quality),
        ("water_reflection_ssr", &c.rage_water_reflection_ssr),
        ("lod_scale", &c.rage_lod_scale),
        ("grass_lod", &c.rage_grass_lod),
        ("small_cull_threshold", &c.rage_small_cull_threshold),
        ("tree_quality", &c.rage_tree_quality),
        ("tessellation", &c.rage_tessellation),
        ("particle_quality", &c.rage_particle_quality),
        ("decal_quality", &c.rage_decal_quality),
        ("hair_simulation_quality", &c.rage_hair_simulation_quality),
        ("vrs_enabled", &c.rage_vrs_enabled),
    ];
    for (k, v) in rage_overrides {
        if v != "default" {
            upsert_ini_key(&mut lines, "untested", k, v);
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(&ini_path, out)?;
    Ok(ini_path)
}

/// Syncs flat `key = value` launcher options into `menu_style.ini` so the runtime loads
/// every launcher choice cleanly at startup while keeping every F10 option unlocked.
/// Preserves F10-only visual settings (`panel_corner`, `panel_scale`, `panel_opacity`, etc.).
pub fn sync_menu_style_ini(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    ini_override: Option<&Path>,
) -> std::io::Result<PathBuf> {
    let c = cfg.clone().normalize(paths);
    let ini_path = ini_override
        .map(Path::to_path_buf)
        .unwrap_or_else(|| paths.menu_style_ini_path.clone());
    if let Some(parent) = ini_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut map: BTreeMap<String, String> = BTreeMap::new();
    if let Ok(existing) = fs::read_to_string(&ini_path) {
        for raw in existing.trim_start_matches('\u{FEFF}').lines() {
            let clean = raw.split([';', '#']).next().unwrap_or("").trim();
            if let Some((k, v)) = clean.split_once('=') {
                let key = k.trim();
                let val = v.trim();
                if !key.is_empty() && !val.is_empty() {
                    map.insert(key.to_string(), val.to_string());
                }
            }
        }
    }

    // Default F10 menu style to modern tabbed look if unset.
    map.entry("style".to_string()).or_insert_with(|| "new".to_string());

    let bool_str = |b: bool| if b { "1" } else { "0" }.to_string();
    map.insert(
        "console".to_string(),
        runtime_console_arg(&c.console).to_string(),
    );
    map.insert("display_mode".to_string(), c.display_mode.clone());
    map.insert("tearing".to_string(), bool_str(c.tearing));
    map.insert("skip_intro".to_string(), bool_str(c.skip_intro));
    map.insert(
        "perf_overlay".to_string(),
        if c.perf_overlay_mode == "off" { "0" } else { "1" }.to_string(),
    );
    map.insert("advisor".to_string(), "0".to_string());
    if c.fsr_version == "auto" {
        map.remove("fsr_version");
    } else {
        map.insert("fsr_version".to_string(), c.fsr_version.clone());
    }
    if c.rt_mode == "on" {
        map.remove("rt_mode");
    } else {
        map.insert("rt_mode".to_string(), c.rt_mode.clone());
    }
    // Clear stale F10 preset backup keys whenever the launcher owns the active preset
    // so F10 and launcher never fight over stale pre-preset snapshots.
    map.retain(|k, _| {
        !k.starts_with("graphics_preset_backup") && !k.starts_with("performance_preset_backup")
    });
    if c.graphics_preset == "default" {
        map.remove("graphics_preset_active");
    } else {
        map.insert("graphics_preset_active".to_string(), c.graphics_preset.clone());
    }
    if c.stream_budget_mb == 0 {
        map.remove("stream_budget");
    } else {
        map.insert("stream_budget".to_string(), c.stream_budget_mb.to_string());
    }
    if c.card_budget_mb == 0 {
        map.remove("card_budget");
    } else {
        map.insert("card_budget".to_string(), c.card_budget_mb.to_string());
    }
    // DualSense options are owned by launch env vars so Xbox pads never inherit forced PS5 flags.
    for stale_ds in ["ds_triggers", "ds_haptics", "ds_trigger_strength", "ds_lightbar"] {
        map.remove(stale_ds);
    }
    map.insert("anr_backend".to_string(), c.anr_path.clone());
    map.insert("anr_scene_cut".to_string(), bool_str(c.anr_scene_cut));
    map.insert("even_pacing".to_string(), bool_str(c.even_pacing));
    map.insert("pipeline_wait_ms".to_string(), c.pipeline_wait_ms.to_string());
    // `pipeline_grace_frames` is unused by both engines; remove any stale key.
    map.remove("pipeline_grace_frames");
    map.insert("keep_drawn_pipelines".to_string(), bool_str(c.keep_drawn_pipelines));
    map.insert("keep_world_load".to_string(), bool_str(c.keep_world_load));
    map.insert("audio_lock".to_string(), bool_str(c.audio_lock));
    map.insert("texture_at_cache".to_string(), bool_str(c.texture_at_cache));
    map.insert("copy_memo".to_string(), bool_str(c.copy_memo));
    map.insert("wait_spin_us".to_string(), c.wait_spin_us.to_string());
    map.insert("dstorage_staging_mb".to_string(), c.dstorage_staging_mb.to_string());
    map.insert("process_priority".to_string(), c.process_priority.clone());
    if c.controls_mode == "auto" {
        map.remove("controls");
    } else {
        map.insert("controls".to_string(), c.controls_mode.clone());
        // Drop conflicting prompt overrides from an earlier input mode.
        let conflicting = match (c.controls_mode.as_str(), map.get("prompts").map(String::as_str)) {
            ("pad", Some("keys")) => true,
            ("mnk", Some("xbox" | "playstation")) => true,
            _ => false,
        };
        if conflicting {
            map.remove("prompts");
        }
    }

    let text: String = map.iter().map(|(k, v)| format!("{k} = {v}\n")).collect();
    fs::write(&ini_path, text)?;
    Ok(ini_path)
}

pub fn save_and_sync_all(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
) -> Result<(), String> {
    cfg.save(paths)
        .map_err(|e| format!("Failed to save leoni-config.json: {e}"))?;
    sync_nr_fg_ini(cfg, paths).map_err(|e| format!("Failed to write nr_fg.ini: {e}"))?;
    sync_settings_ini(cfg, paths, hw, None)
        .map_err(|e| format!("Failed to write settings.ini: {e}"))?;
    sync_menu_style_ini(cfg, paths, None)
        .map_err(|e| format!("Failed to write menu_style.ini: {e}"))?;
    Ok(())
}

pub fn verify_environment(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
) -> Vec<HealthCheck> {
    let c = cfg.clone().normalize(paths);
    let engine = resolve_engine(&c.engine_mode, hw);
    let active_exe = paths.runtime_exe_for(engine);
    let active_sr_dir = paths.shader_replace_dir_for(engine);
    let game = PathBuf::from(&c.game_exe);
    let anr_dll = PathBuf::from(&c.anr_dir).join("nvngx_dlssg.dll");
    let d3d12_core = paths.d3d12_dir.join("D3D12Core.dll");
    let fsr_loader = PathBuf::from(&c.fsr_dir).join("amd_fidelityfx_loader_dx12.dll");
    let fsr_upscaler = PathBuf::from(&c.fsr_dir).join("amd_fidelityfx_upscaler_dx12.dll");
    let dlss_sr = PathBuf::from(&c.dlss_dir).join("nvngx_dlss.dll");
    let dlss_fg = PathBuf::from(&c.dlss_dir).join("nvngx_dlssg.dll");

    let count_dxil = |dir: &Path| -> usize {
        fs::read_dir(dir)
            .ok()
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().extension().is_some_and(|ext| ext == "dxil"))
                    .count()
            })
            .unwrap_or(0)
    };
    let active_sr_count = count_dxil(active_sr_dir);

    let pipelines_dir = paths.shader_cache_dir.join("pipelines");
    let drawn_file = pipelines_dir.join("drawn-pipelines.txt");
    let drawn_lines = fs::read_to_string(&drawn_file)
        .ok()
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0);
    let has_blob_dir = fs::read_dir(&pipelines_dir)
        .ok()
        .is_some_and(|rd| {
            rd.flatten().any(|e| {
                e.file_type().is_ok_and(|ft| ft.is_dir())
                    && e.file_name().to_string_lossy().starts_with("blobs-")
            })
        });
    let cache_ok = has_blob_dir || drawn_lines > 0;
    let cache_detail = if cache_ok {
        format!(
            "{} ({drawn_lines} drawn PSOs warm)",
            paths.shader_cache_dir.display()
        )
    } else {
        format!(
            "Cold cache at {} (run Pre-Warm Shaders)",
            paths.shader_cache_dir.display()
        )
    };

    let mut checks = vec![
        HealthCheck {
            name: format!("Active engine ({})", engine.display_name()),
            ok: active_exe.is_file(),
            detail: format!("{} ({})", active_exe.display(), engine.version_label()),
        },
        HealthCheck {
            name: "Runtime binaries (Unified v4.0.3 + Fallbacks v3.7.1 / v3.5.9)".to_string(),
            ok: paths.runtime_exe_for(ActiveEngine::Unified).is_file(),
            detail: format!(
                "Unified v4.0.3: {} ({}), Fallback v3.7.1: {}, Fallback v3.5.9: {}",
                if paths.runtime_exe_for(ActiveEngine::Unified).is_file() { "OK" } else { "Missing" },
                paths
                    .runtime_exe_for(ActiveEngine::Unified)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("leoni-unified.exe"),
                if paths.fallback_runtime_exe.is_file() { "OK" } else { "Not installed" },
                if paths.fallback_359_runtime_exe.is_file() { "OK" } else { "Not installed" },
            ),
        },
        HealthCheck {
            name: "Title executable".to_string(),
            ok: !c.game_exe.is_empty() && game.is_file(),
            detail: if c.game_exe.is_empty() {
                "Not set yet (click Browse in System tab to select your title executable)".to_string()
            } else {
                game.to_string_lossy().into_owned()
            },
        },
        HealthCheck {
            name: "DXR shader replacements".to_string(),
            ok: active_sr_count >= 20,
            detail: format!(
                "{} ({active_sr_count} .dxil files)",
                active_sr_dir.display()
            ),
        },
        HealthCheck {
            name: "D3D12 Agility SDK".to_string(),
            ok: d3d12_core.is_file(),
            detail: d3d12_core.to_string_lossy().into_owned(),
        },
        HealthCheck {
            name: "AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6)".to_string(),
            ok: fsr_loader.is_file() && fsr_upscaler.is_file(),
            detail: if fsr_loader.is_file() && fsr_upscaler.is_file() {
                format!("{} (loader + upscaler 4.1.2/3.1.6)", c.fsr_dir)
            } else {
                fsr_loader.to_string_lossy().into_owned()
            },
        },
        HealthCheck {
            name: "NVIDIA DLSS SDK (SR + FG)".to_string(),
            ok: dlss_sr.is_file() && dlss_fg.is_file(),
            detail: if dlss_sr.is_file() && dlss_fg.is_file() {
                format!("{} (nvngx_dlss + nvngx_dlssg ready)", c.dlss_dir)
            } else {
                format!("Missing nvngx_dlss.dll / nvngx_dlssg.dll in {}", c.dlss_dir)
            },
        },
        HealthCheck {
            name: "ANR V.B20 native DLL".to_string(),
            ok: anr_dll.is_file(),
            detail: anr_dll.to_string_lossy().into_owned(),
        },
        HealthCheck {
            name: "Warm shader cache".to_string(),
            ok: cache_ok,
            detail: cache_detail,
        },
    ];
    let xess_dll = PathBuf::from(&c.xess_dir).join("libxess.dll");
    let xess_fg_dll = PathBuf::from(&c.xess_dir).join("libxess_fg.dll");
    let xess_needed = c.upscaler == "xess" || c.frame_gen_mode == "xess";
    if xess_needed || xess_dll.is_file() || xess_fg_dll.is_file() {
        let ok = if c.frame_gen_mode == "xess" {
            xess_dll.is_file() && xess_fg_dll.is_file()
        } else {
            xess_dll.is_file() || xess_fg_dll.is_file()
        };
        checks.push(HealthCheck {
            name: "Intel XeSS SDK (3.0.2)".to_string(),
            ok,
            detail: if ok {
                format!("{} (libxess ready)", c.xess_dir)
            } else {
                format!("Missing libxess.dll / libxess_fg.dll in {}", c.xess_dir)
            },
        });
    }
    checks
}

pub fn describe_active_mode(
    cfg: &LeoniConfig,
    paths: &LeoniPaths,
    hw: &HardwareProfile,
) -> String {
    let c = cfg.clone().normalize(paths);
    let engine = resolve_engine(&c.engine_mode, hw);
    let console = match c.console.as_str() {
        "ps5-pro" => "PS5 Pro",
        "series-x" => "Xbox Series X",
        _ => "Xbox Series S",
    };
    let (w, h, _) = effective_resolution(&c.resolution, c.ultrawide, hw);
    let eff = c.effective_upscaler_for(engine);
    let up_tag = match eff {
        "dlss" => "DLSS",
        "xess" => "XeSS",
        _ if c.fsr_version == "3" => "FSR 3.1",
        _ if c.fsr_version == "4" || hw.supports_fsr4() => "FSR 4",
        _ => "FSR 3.1",
    };
    let rt_tag = match c.rt_mode.as_str() {
        "off" => "RT Off",
        _ => "Full RT",
    };
    let scale = if eff == "off" {
        format!("{} Native", c.scaling_mode)
    } else if c.upscaler == "off" || c.upscaler_mode == "native" {
        if eff == "dlss" {
            "DLAA (1.0x)".to_string()
        } else {
            format!("{up_tag} Native AA (1.0x)")
        }
    } else {
        match c.upscaler_mode.as_str() {
            "ultra quality" => format!("{up_tag} Ultra Quality (0.77x)"),
            "quality" => format!("{up_tag} Quality (0.67x)"),
            "balanced" => format!("{up_tag} Balanced (0.58x)"),
            "performance" => format!("{up_tag} Perf (0.50x)"),
            "ultra performance" => format!("{up_tag} Ultra Perf (0.33x)"),
            other => format!("{up_tag} {other}"),
        }
    };
    let gfx_tag = match c.graphics_preset.as_str() {
        "default_lod" => " | Default LOD",
        "cpu_boost" => " | CPU Boost",
        "uq_smooth" => " | UQ Smooth",
        "uq_balanced" => " | UQ Balanced",
        "uq_high" => " | UQ High",
        "low" => " | Low",
        "medium" => " | Medium",
        "high" => " | High",
        "ultra" => " | Ultra",
        _ => "",
    };
    let fg = match c.frame_gen_mode.as_str() {
        "anr" => format!("ANR V.B20 {}X", c.fg_multiplier),
        "dlss" => format!("DLSS FG {}X", c.fg_multiplier.clamp(2, 4)),
        "fsr" => "AMD FSR FG 2X".to_string(),
        "xess" => format!("Intel XeSS FG {}X", c.fg_multiplier.clamp(2, 4)),
        "mvfg" => format!("MVFG {}X", c.fg_multiplier),
        _ => "FG OFF".to_string(),
    };
    let mut extras = String::new();
    if c.hdr {
        extras.push_str(" | HDR10");
    }
    if c.ultrawide {
        extras.push_str(" | Ultrawide");
    }
    format!(
        "{} | {console} | {w}x{h} | {scale} | {rt_tag}{gfx_tag} | {fg}{extras}",
        engine.display_name()
    )
}

// Calibrated v0.8.1 integer-MiB VRAM model and validated vram-observed.json reader.

#[derive(Debug, Clone, Serialize)]
pub struct VramSegment {
    pub id: &'static str,
    pub label: &'static str,
    pub gb: f64,
    pub kind: &'static str, // "base" | "feature" | "experimental"
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawVramObserved {
    schema: u32,
    gpu: String,
    #[serde(default)]
    #[allow(dead_code)]
    driver_version: String,
    windows: u64,
    peak_used_mb: u32,
    median_used_mb: u32,
    median_budget_mb: u32,
    #[serde(default)]
    max_pressure_level: u32,
    #[serde(default)]
    over_target_samples: u64,
    #[serde(default)]
    total_samples: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ObservedVramSummary {
    pub gpu: String,
    pub windows: u64,
    pub peak_used_mb: u32,
    pub median_used_mb: u32,
    pub median_budget_mb: u32,
    pub peak_used_gb: f64,
    pub median_used_gb: f64,
    pub median_budget_gb: f64,
    pub pressure_seen: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct VramFitReport {
    pub verdict: &'static str, // "fits" | "tight" | "over"
    pub estimated_gb: f64,
    pub budget_gb: f64,
    pub total_vram_gb: f64,
    pub arch: String,
    pub segments: Vec<VramSegment>,
    pub reasons: Vec<String>,
    pub can_trim: bool,
    pub trim_summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed_vram: Option<ObservedVramSummary>,
}

pub fn load_vram_observed(data_dir: &Path, gpu_name: &str) -> Option<ObservedVramSummary> {
    use std::io::Read;
    const LIMIT: u64 = 64 * 1024;
    let file_path = data_dir.join("7952987A").join("vram-observed.json");
    let meta = fs::symlink_metadata(&file_path).ok()?;
    if !meta.is_file() || meta.len() > LIMIT {
        return None;
    }
    let file = fs::File::open(&file_path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > LIMIT {
        return None;
    }
    let stripped = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let raw: RawVramObserved = serde_json::from_slice(stripped).ok()?;
    let gpu_trimmed = raw.gpu.trim();
    let expected_gpu = gpu_name.trim();
    if raw.schema != 1
        || raw.windows < 3
        || raw.median_budget_mb == 0
        || raw.median_used_mb > raw.peak_used_mb
        || gpu_trimmed.is_empty()
        || expected_gpu.is_empty()
        || !gpu_trimmed.eq_ignore_ascii_case(expected_gpu)
    {
        return None;
    }
    if raw.total_samples > 0
        && (raw.total_samples < raw.windows || raw.over_target_samples > raw.total_samples)
    {
        return None;
    }
    let pressure_seen = raw.max_pressure_level > 1
        || (raw.total_samples > 0 && raw.over_target_samples.saturating_mul(100) > raw.total_samples);
    Some(ObservedVramSummary {
        gpu: gpu_trimmed.to_string(),
        windows: raw.windows,
        peak_used_mb: raw.peak_used_mb,
        median_used_mb: raw.median_used_mb,
        median_budget_mb: raw.median_budget_mb,
        peak_used_gb: f64::from(raw.peak_used_mb) / 1024.0,
        median_used_gb: f64::from(raw.median_used_mb) / 1024.0,
        median_budget_gb: f64::from(raw.median_budget_mb) / 1024.0,
        pressure_seen,
    })
}

fn vram_auto_stream_mib(dedicated_mib: i64, budget_mib: i64, is_x: bool) -> f64 {
    const SPLIT: f64 = 10_240.0;
    const STREAM_DIVISOR: f64 = 2.0;
    const STREAM_CAP_MIB: f64 = 3_600.0;
    const STREAM_X: f64 = 6_236.0;
    const STREAM_S: f64 = 3_977.0;

    let physical = if dedicated_mib == 0 {
        budget_mib as f64
    } else {
        dedicated_mib as f64
    };
    let available = physical.min(budget_mib as f64);
    if available <= 0.0 || physical >= SPLIT {
        return if is_x { STREAM_X } else { STREAM_S };
    }
    ((available * 16.0 / STREAM_DIVISOR).floor() / 16.0).min(STREAM_CAP_MIB)
}

pub fn evaluate_vram_fit(
    cfg: &LeoniConfig,
    hw: &HardwareProfile,
    paths: &LeoniPaths,
) -> VramFitReport {
    const RESERVE_PERCENT: i64 = 12;
    const RESERVE_MIN: i64 = 960;
    const RESERVE_MAX: i64 = 1_600;
    const SPLIT: i64 = 10_240;
    const SERIES_S: [i64; 2] = [5_650, 6_150];
    const SERIES_X: [i64; 2] = [6_100, 7_200];
    const PRO: [i64; 2] = [950, 1_100];
    const AMD_COST: [i64; 2] = [260, 120];
    const TEXTURE_ONE: [i64; 2] = [150, 320];
    const TEXTURE_TWO: [i64; 2] = [250, 560];
    const OUTPUT_PIXELS: f64 = 2_073_600.0;
    const INTERNAL_PIXELS: f64 = 921_600.0;
    const OUTPUT_RATE: f64 = 105.0;
    const OUTPUT_MIN: i64 = -120;
    const OUTPUT_MAX: i64 = 2_000;
    const INTERNAL_RATE: f64 = 260.0;
    const INTERNAL_MIN: i64 = -180;
    const INTERNAL_MAX: i64 = 3_000;
    const RR_COST: [i64; 2] = [310, 490];
    const INT8_DISCOUNT: i64 = 30;
    const FEATURE_RATE: f64 = 45.0;
    const FG_COST: [i64; 3] = [290, 340, 390];
    const ALTERNATE_GENERATOR: i64 = 45;
    const NEURAL_BASE: i64 = 260;
    const NEURAL_RATE: f64 = 160.0;
    const WARP_COST: i64 = 310;
    const WARP_WITH_FG: i64 = 90;
    const WARP_RATE: f64 = 25.0;
    const STREAM_PERCENT: f64 = 30.0;
    const STREAM_MIN: i64 = -500;
    const STREAM_MAX: i64 = 1_200;
    const KEPT_DIVISOR: i64 = 24;
    const KEPT_MIN: i64 = 128;
    const KEPT_MAX: i64 = 512;
    const KEPT_PERCENT: f64 = 85.0;
    const MARGIN_DIVISOR: i64 = 16;
    const MARGIN_MIN: i64 = 384;
    const OVER_MIB: i64 = 150;

    let c = cfg.clone().normalize(paths);
    let arch = hw.arch_str().to_string();
    let engine = resolve_engine(&c.engine_mode, hw);
    let is_pro = c.console == "ps5-pro" && c.graphics_preset == "default";
    let is_x = c.console != "series-s";
    let (w, h, _) = effective_resolution(&c.resolution, c.ultrawide, hw);
    let res_label = format!("{w}x{h}");
    let nvidia = hw.gpu_vendor == GpuVendor::Nvidia;
    let amd = hw.gpu_vendor == GpuVendor::Amd;
    let eff_up = c.effective_upscaler_for(engine);
    let enabled = eff_up != "off";
    let dlss = nvidia && eff_up == "dlss";

    let observed_vram = load_vram_observed(&paths.data_dir, &hw.gpu_name);
    let dedicated_mib = hw.gpu_vram_mb as i64;
    let reserve_mib = (dedicated_mib * RESERVE_PERCENT / 100).clamp(RESERVE_MIN, RESERVE_MAX);
    let observed_budget_mib = observed_vram
        .as_ref()
        .map_or(0, |o| i64::from(o.median_budget_mb));
    let available_mib = if observed_budget_mib > 0 {
        observed_budget_mib
    } else {
        (dedicated_mib - reserve_mib).max(0)
    };
    let budget_mib = if c.card_budget_mb > 0 {
        available_mib.min(i64::from(c.card_budget_mb))
    } else {
        available_mib
    };
    let tier = usize::from(budget_mib >= SPLIT);

    let native_allowed = is_x
        || (dlss
            && matches!(
                res_label.as_str(),
                "1280x720"
                    | "1280x800"
                    | "1664x936"
                    | "1680x1050"
                    | "1920x1080"
                    | "1920x1200"
                    | "2560x1440"
            ));
    let (scale_a, scale_b): (f64, f64) = if enabled {
        let mode = if c.upscaler == "off" {
            if native_allowed { "native" } else { "quality" }
        } else if c.upscaler_mode == "native" && !native_allowed {
            "quality"
        } else {
            c.upscaler_mode.as_str()
        };
        match mode {
            "ultra performance" => (1.0, 3.0),
            "performance" => (1.0, 2.0),
            "balanced" => (58.0, 100.0),
            "quality" => (2.0, 3.0),
            "ultra quality" => (77.0, 100.0),
            "native" => (1.0, 1.0),
            _ if is_x => (1.0, 2.0),
            _ => (2.0, 3.0),
        }
    } else {
        c.scaling_mode
            .split_once('/')
            .and_then(|(a, b)| {
                let a = a.parse::<f64>().ok()?;
                let b = b.parse::<f64>().ok()?;
                (a > 0.0 && b >= a).then_some((a, b))
            })
            .unwrap_or((1.0, 1.0))
    };
    let scale = scale_a / scale_b;

    let pixels = f64::from(w) * f64::from(h);
    let out_mp = pixels / 1e6;
    let delta = out_mp - OUTPUT_PIXELS / 1e6;
    let output_mib = ((delta * OUTPUT_RATE).round() as i64).clamp(OUTPUT_MIN, OUTPUT_MAX);
    let internal_mib = (((out_mp * scale * scale - INTERNAL_PIXELS / 1e6) * INTERNAL_RATE).round()
        as i64)
        .clamp(INTERNAL_MIN, INTERNAL_MAX);

    let mut base_mib = if is_x { SERIES_X[tier] } else { SERIES_S[tier] };
    base_mib += output_mib.min(0) + internal_mib.min(0);
    if amd {
        base_mib += AMD_COST[tier];
    }
    base_mib -= match c.texture_detail.as_str() {
        "1 level down" => TEXTURE_ONE[tier],
        "2 levels down" => TEXTURE_TWO[tier],
        _ => 0,
    };
    if c.stream_budget_mb > 0 {
        let auto = vram_auto_stream_mib(dedicated_mib, budget_mib, is_x);
        base_mib += (((f64::from(c.stream_budget_mb) - auto) * STREAM_PERCENT / 100.0).round()
            as i64)
            .clamp(STREAM_MIN, STREAM_MAX);
    }
    if c.kept_mips_mb > 0 {
        let auto = (budget_mib / KEPT_DIVISOR).clamp(KEPT_MIN, KEPT_MAX);
        base_mib += ((f64::from(c.kept_mips_mb) - auto as f64) * KEPT_PERCENT / 100.0).round()
            as i64;
    }
    base_mib = base_mib.max(0);

    let pro_mib = if is_pro { PRO[tier] } else { 0 };
    let extra_mib = (delta * FEATURE_RATE).round().max(0.0) as i64;

    let rr_active = dlss && effective_ray_reconstruction(&c, hw);
    let rr_mib = if rr_active {
        RR_COST[tier] + extra_mib - if c.dlss_int8 != "off" { INT8_DISCOUNT } else { 0 }
    } else {
        0
    };
    let rt_denoise_mib = if enabled && !rr_active && c.rt_denoise != "off" {
        164
    } else {
        0
    };

    let nr_active = nvidia && enabled && c.neural_rendering;
    let neural_mib = if nr_active {
        let nr = match c.neural_rendering_scale.as_str() {
            "25%" => 0.25,
            "50%" => 0.5,
            "75%" => 0.75,
            _ => 1.0,
        };
        NEURAL_BASE + (NEURAL_RATE * (out_mp / (OUTPUT_PIXELS / 1e6)) * nr * nr).round() as i64
    } else {
        0
    };

    let imported_dlss = !nvidia && c.frame_gen_mode == "dlss";
    let alternate_fg = imported_dlss
        || matches!(c.frame_gen_mode.as_str(), "fsr" | "xess" | "anr" | "mvfg");
    let fg_mib = if enabled && c.frame_gen_mode != "off" {
        let fg_idx = if imported_dlss || c.frame_gen_mode == "fsr" {
            0
        } else {
            match c.fg_multiplier {
                2 => 0,
                3 => 1,
                _ => 2,
            }
        };
        FG_COST[fg_idx] + extra_mib + if alternate_fg { ALTERNATE_GENERATOR } else { 0 }
    } else {
        0
    };

    let fw_active = nvidia && enabled && c.frame_warp && (fg_mib == 0 || !alternate_fg);
    let warp_mib = if fw_active {
        let base_warp = if fg_mib > 0 { WARP_WITH_FG } else { WARP_COST };
        base_warp + (delta * WARP_RATE).round().max(0.0) as i64
    } else {
        0
    };

    let mut segments: Vec<VramSegment> = Vec::new();
    let mut est_mib: i64 = 0;
    let mut add = |id: &'static str, label: &'static str, cost_mib: i64, kind: &'static str| {
        if cost_mib <= 0 {
            return;
        }
        est_mib += cost_mib;
        segments.push(VramSegment {
            id,
            label,
            gb: cost_mib as f64 / 1024.0,
            kind,
        });
    };

    let console_label = match c.console.as_str() {
        "ps5-pro" if pro_mib > 0 => "PS5 Pro Base",
        "ps5-pro" => "PS5 Pro",
        "series-x" => "Series X",
        _ => "Series S",
    };
    add("console", console_label, base_mib, "base");
    add("pro_detail", "PS5 Pro Detail", pro_mib, "pro");
    add("resolution", "Resolution", output_mib.max(0), "base");
    add("upscaler_mode", "Upscaler Scale", internal_mib.max(0), "feature");
    add("ray_reconstruction", "Ray Reconstruction", rr_mib, "experimental");
    add("rt_denoise", "RT Denoiser (Guided)", rt_denoise_mib, "feature");
    add("neural_rendering", "Neural Rendering (DLSS 5)", neural_mib, "experimental");
    add("frame_generation", "Frame Generation", fg_mib, "framegen");
    add("frame_warp", "Reflex 2 Frame Warp", warp_mib, "experimental");

    let margin_mib = (budget_mib / MARGIN_DIVISOR).max(MARGIN_MIN);
    let over = budget_mib > 0 && est_mib >= budget_mib + OVER_MIB;
    let tight = budget_mib > 0 && est_mib + margin_mib >= budget_mib;

    let mut reasons: Vec<String> = Vec::new();
    if over {
        reasons.push(format!(
            "Estimated VRAM use ({:.2} GB) exceeds your usable budget ({:.2} GB). Expect stutter or softer textures.",
            est_mib as f64 / 1024.0,
            budget_mib as f64 / 1024.0
        ));
    } else if tight {
        reasons.push(format!(
            "Tight VRAM headroom (within {:.2} GB of {:.2} GB usable budget). Distant textures may soften in busy areas.",
            margin_mib as f64 / 1024.0,
            budget_mib as f64 / 1024.0
        ));
    }

    if c.console == "ps5-pro" && hw.gpu_vram_mb > 0 && hw.gpu_vram_mb < 11_776 {
        reasons.push("PS5 Pro detail needs 12 GB VRAM for steady texture residency.".to_string());
    }

    let int8_preset = match c.dlss_int8.as_str() {
        "m-int8" | "m-perf" => Some("M"),
        "l-int8" | "l-perf" => Some("L"),
        _ => None,
    };
    let eff_preset = int8_preset.unwrap_or(c.dlss_preset.as_str());
    let compute_warn = budget_mib > 0
        && dlss
        && rr_mib == 0
        && matches!(arch.as_str(), "turing" | "ampere")
        && matches!(eff_preset, "M" | "L");
    if compute_warn {
        reasons.push(format!(
            "DLSS preset {eff_preset} is heavy on {} GPUs. Try preset K for steadier FPS.",
            arch.to_uppercase()
        ));
    }

    let mut trim_steps: Vec<&'static str> = Vec::new();
    if over || compute_warn {
        if nr_active {
            trim_steps.push("Neural Rendering Off");
        }
        if rr_active {
            trim_steps.push("Ray Reconstruction Off");
        }
        if fw_active {
            trim_steps.push("Frame Warp Off");
        }
        if compute_warn {
            trim_steps.push("DLSS Preset Default");
        }
        if over && c.texture_detail != "2 levels down" {
            trim_steps.push("Lower Texture Detail");
        }
        if over && fg_mib > 0 {
            trim_steps.push("Frame Gen Off");
        }
        if over && is_pro {
            trim_steps.push("Console Series X");
        } else if over && is_x {
            trim_steps.push("Console Series S");
        }
    }

    let verdict = if over {
        "over"
    } else if tight || compute_warn {
        "tight"
    } else {
        "fits"
    };

    VramFitReport {
        verdict,
        estimated_gb: est_mib as f64 / 1024.0,
        budget_gb: budget_mib as f64 / 1024.0,
        total_vram_gb: dedicated_mib as f64 / 1024.0,
        arch,
        segments,
        reasons,
        can_trim: !trim_steps.is_empty(),
        trim_summary: trim_steps.join(" · "),
        observed_vram,
    }
}

pub fn apply_vram_trim(
    cfg: &LeoniConfig,
    hw: &HardwareProfile,
    paths: &LeoniPaths,
) -> LeoniConfig {
    let mut c = cfg.clone().normalize(paths);
    let mut fit = evaluate_vram_fit(&c, hw, paths);
    if fit.verdict == "fits" {
        return c;
    }

    if c.neural_rendering {
        c.neural_rendering = false;
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict == "fits" {
            return c.normalize(paths);
        }
    }
    if effective_ray_reconstruction(&c, hw) {
        c.ray_reconstruction = false;
        if c.console == "ps5-pro" {
            c.ray_reconstruction_opt_out = true;
        }
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict == "fits" {
            return c.normalize(paths);
        }
    }
    if c.frame_warp {
        c.frame_warp = false;
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict == "fits" {
            return c.normalize(paths);
        }
    }
    if matches!(c.dlss_preset.as_str(), "M" | "L") || c.dlss_int8 != "off" {
        c.dlss_preset = "default".to_string();
        c.dlss_int8 = "off".to_string();
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict == "fits" {
            return c.normalize(paths);
        }
    }
    if fit.verdict == "over" && c.texture_detail == "full" {
        c.texture_detail = "1 level down".to_string();
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict != "over" {
            c.preset = "custom".to_string();
            return c.normalize(paths);
        }
    }
    if fit.verdict == "over" && c.texture_detail == "1 level down" {
        c.texture_detail = "2 levels down".to_string();
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict != "over" {
            c.preset = "custom".to_string();
            return c.normalize(paths);
        }
    }
    if fit.verdict == "over" && c.frame_gen_mode != "off" {
        c.frame_gen_mode = "off".to_string();
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict != "over" {
            c.preset = "custom".to_string();
            return c.normalize(paths);
        }
    }
    if fit.verdict == "over" && c.upscaler != "off" && c.upscaler_mode != "performance" && c.upscaler_mode != "ultra performance" {
        c.upscaler_mode = "performance".to_string();
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict != "over" {
            c.preset = "custom".to_string();
            return c.normalize(paths);
        }
    }
    if fit.verdict == "over" && c.console == "ps5-pro" {
        c.console = "series-x".to_string();
        c.ray_reconstruction_opt_out = false;
        fit = evaluate_vram_fit(&c, hw, paths);
        if fit.verdict != "over" {
            c.preset = "custom".to_string();
            return c.normalize(paths);
        }
    }
    if fit.verdict == "over" && c.console == "series-x" {
        c.console = "series-s".to_string();
    }
    c.preset = "custom".to_string();
    c.normalize(paths)
}

// ============================================================================
// Context-Aware Crash & GPU-Reset Analyzer
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct CrashFixAction {
    pub id: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrashAdvisory {
    pub id: String,
    pub code: String,
    pub title: String,
    pub summary: String,
    pub actions: Vec<CrashFixAction>,
}

fn dismissed_crash_file(paths: &LeoniPaths) -> PathBuf {
    paths.leoni_home.join("dismissed-crash.txt")
}

pub fn dismiss_crash(paths: &LeoniPaths, crash_id: &str) -> std::io::Result<()> {
    if let Some(parent) = dismissed_crash_file(paths).parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(dismissed_crash_file(paths), crash_id.trim())
}

pub fn analyze_last_crash(paths: &LeoniPaths, _hw: &HardwareProfile) -> Option<CrashAdvisory> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let logs_crash = paths.logs_dir().join("crashes.log");
    if logs_crash.is_file() {
        candidates.push(logs_crash);
    }
    if let Ok(rd) = fs::read_dir(&paths.data_dir) {
        for entry in rd.flatten() {
            let p = entry.path().join("crashes.log");
            if p.is_file() {
                candidates.push(p);
            }
        }
    }
    let crash_log = candidates
        .into_iter()
        .max_by_key(|p| {
            fs::metadata(p)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
        })?;
    let text = fs::read_to_string(&crash_log).ok()?;
    // Each crash record in `crashes.log` is a multi-line block separated by blank lines
    // (starting with `unix time <secs>, process <pid>`). Grab the last non-empty block.
    let mut block_lines: Vec<&str> = Vec::new();
    for raw in text.lines().rev() {
        let t = raw.trim();
        if t.is_empty() {
            if !block_lines.is_empty() {
                break;
            }
            continue;
        }
        block_lines.push(t);
        if block_lines.len() >= 12 {
            break;
        }
    }
    block_lines.reverse();
    if block_lines.is_empty() {
        return None;
    }
    let last_block = block_lines.join(" ");
    let crash_id = block_lines
        .first()
        .copied()
        .unwrap_or(&last_block)
        .chars()
        .take(120)
        .collect::<String>();
    if let Ok(dismissed) = fs::read_to_string(dismissed_crash_file(paths))
        && dismissed.trim() == crash_id.trim()
    {
        return None;
    }

    let upper = last_block.to_ascii_uppercase();
    let (code, title, summary, mut actions) = if upper.contains("887A0007")
        || upper.contains("DEVICE_RESET")
        || upper.contains("887A0005")
        || upper.contains("887A0006")
        || upper.contains("DEVICE_REMOVED")
        || upper.contains("DEVICE_HUNG")
    {
        let code = if upper.contains("887A0007") {
            "0x887A0007 (DXGI_ERROR_DEVICE_RESET)"
        } else if upper.contains("887A0006") {
            "0x887A0006 (DXGI_ERROR_DEVICE_HUNG)"
        } else {
            "0x887A0005 (DXGI_ERROR_DEVICE_REMOVED)"
        };
        let acts = vec![
            CrashFixAction {
                id: "open_system",
                label: "Check PC Setup (TDR / MPO / ULPS)",
            },
            CrashFixAction {
                id: "enable_dred",
                label: "Enable DRED Crash Diagnostics",
            },
        ];
        (
            code.to_string(),
            "Last session ended with a GPU driver reset".to_string(),
            "LEONI v4.0.3 (based on vodka v0.8.1) adds Saved Profiles management, Adaptive City Cull v2.1, extreme CPU draw/descriptor pipeline tuning, PS5 Pro detail, native 120 FPS INI pacing, calibrated VRAM budgeting, Windows DLL proxy isolation, race-free 3-way split lighting, dam-free texture streaming, and updated DLSS/Reflex/ANR safety switches. Make sure Windows MPO and AMD ULPS are disabled in System -> Windows PC Setup for steady driver stability.".to_string(),
            acts,
        )
    } else if upper.contains("C0000409") || upper.contains("80000003") {
        (
            if upper.contains("C0000409") {
                "0xC0000409 (FAST_FAIL / Watchdog)"
            } else {
                "0x80000003 (Runtime Abort)"
            }
            .to_string(),
            "Last session exited abnormally".to_string(),
            "A watchdog stall or memory commit limit interrupted the runtime. Check Virtual Memory (Pagefile) in System -> Windows PC Setup and trim VRAM/texture budget if needed.".to_string(),
            vec![
                CrashFixAction {
                    id: "open_system",
                    label: "Review System Setup",
                },
                CrashFixAction {
                    id: "open_logs",
                    label: "Open Logs Folder",
                },
            ],
        )
    } else {
        return None;
    };

    actions.push(CrashFixAction {
        id: "open_logs",
        label: "Open Logs",
    });
    // Avoid duplicate open_logs button
    let mut seen = Vec::new();
    actions.retain(|a| {
        if seen.contains(&a.id) {
            false
        } else {
            seen.push(a.id);
            true
        }
    });

    Some(CrashAdvisory {
        id: crash_id,
        code,
        title,
        summary,
        actions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(prefix: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!("leoni_v5_test_{prefix}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn mock_amd_hw() -> HardwareProfile {
        HardwareProfile {
            gpu_name: "AMD Radeon RX 6800".to_string(),
            gpu_vendor: GpuVendor::Amd,
            gpu_vendor_id: 0x1002,
            gpu_arch: "rdna2".to_string(),
            gpu_vram_mb: 16_384,
            gpu_tier: "high".to_string(),
            device_tier_label: "High-End (16 GB)".to_string(),
            all_gpus: vec!["AMD Radeon RX 6800".to_string()],
            cpu_name: "AMD Ryzen 7 5700X 8-Core Processor".to_string(),
            cpu_physical_cores: 8,
            cpu_logical_threads: 16,
            ram_total_mb: 32_768,
            monitor_width: 1920,
            monitor_height: 1080,
            monitor_hz: 144,
            recommended_engine: ActiveEngine::Unified,
            high_perf_gpu_registered: true,
        }
    }

    fn mock_nvidia_hw(name: &str, vram_mb: u64, cores: u32, ram_mb: u64, w: u32, h: u32, hz: u32) -> HardwareProfile {
        HardwareProfile {
            gpu_name: name.to_string(),
            gpu_vendor: GpuVendor::Nvidia,
            gpu_vendor_id: 0x10DE,
            gpu_arch: crate::hardware::detect_gpu_arch(GpuVendor::Nvidia, name).to_string(),
            gpu_vram_mb: vram_mb,
            gpu_tier: crate::hardware::classify_device_tier(name, vram_mb).as_str().to_string(),
            device_tier_label: crate::hardware::classify_device_tier(name, vram_mb).label().to_string(),
            all_gpus: vec![name.to_string()],
            cpu_name: "Test CPU".to_string(),
            cpu_physical_cores: cores,
            cpu_logical_threads: cores * 2,
            ram_total_mb: ram_mb,
            monitor_width: w,
            monitor_height: h,
            monitor_hz: hz,
            recommended_engine: ActiveEngine::Unified,
            high_perf_gpu_registered: true,
        }
    }

    fn env_map(cfg: &LeoniConfig, paths: &LeoniPaths, hw: &HardwareProfile) -> HashMap<String, String> {
        build_env_vars(cfg, paths, hw).into_iter().collect()
    }

    #[test]
    fn default_preset_is_console_exact_series_x_1080p_native_and_keeps_f10_unlocked() {
        let td = temp_dir("default_sync");
        let paths = LeoniPaths::from_root(td.clone());
        let hw = mock_amd_hw();
        let cfg = LeoniConfig::defaults(&paths);
        let env = env_map(&cfg, &paths, &hw);

        assert_eq!(cfg.preset, "series-x-1080-native");
        assert_eq!(cfg.engine_mode, "auto");
        assert!(env.contains_key("LEONI_CACHE_DIR"));
        assert!(env.contains_key("LEONI_DATA_DIR"));
        assert!(
            env.get("LEONI_SHADER_REPLACE")
                .is_some_and(|v| v.ends_with("shader-replace-unified"))
        );
        assert!(env.contains_key("LEONI_FSR_PATH"));
        assert!(env.contains_key("LEONI_ANR_PATH"));
        assert_eq!(env.get("LEONI_RESOLUTION").map(String::as_str), Some("1920x1080"));
        assert!(!env.contains_key("LEONI_UPSCALER"));
        assert!(!env.contains_key("LEONI_FRAME_GENERATION"));
        assert!(!env.contains_key("LEONI_FRAME_RATE"));
        assert!(!env.contains_key("LEONI_SUBRENDER_WORKERS"));
        assert_eq!(env.get("LEONI_EVEN_PACING").map(String::as_str), Some("1"));
        assert!(env.get("LEONI_MNK_BINDINGS").is_some_and(|v| v.ends_with("bindings.ini")));

        let settings_path = td.join("settings.ini");
        let menu_path = td.join("menu_style.ini");
        sync_settings_ini(&cfg, &paths, &hw, Some(&settings_path)).unwrap();
        sync_menu_style_ini(&cfg, &paths, Some(&menu_path)).unwrap();
        let settings_txt = fs::read_to_string(&settings_path).unwrap();
        let menu_txt = fs::read_to_string(&menu_path).unwrap();
        assert!(!settings_txt.contains("resolution ="));
        assert!(settings_txt.contains("frame_rate = 60"));
        assert!(settings_txt.contains("upscaler = off"));
        assert!(settings_txt.contains("scaling_mode = 1/1"));
        assert!(settings_txt.contains("frame_generation = off"));
        assert!(settings_txt.contains("antilag2 = off"));
        assert!(settings_txt.contains("frame_warp = off"));
        assert!(settings_txt.contains("texture_detail = full"));
        assert!(menu_txt.contains("even_pacing = 1"));
        assert!(menu_txt.contains("style = new"));
        assert!(menu_txt.contains("console = series-x"));
        assert!(!menu_txt.contains("fsr_version = 4"));
        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn auto_optimize_routes_amd_and_nvidia_and_tunes_cpu_vram_and_monitor() {
        let td = temp_dir("auto_opt");
        let paths = LeoniPaths::from_root(td.clone());

        // 1. AMD RX 6800 (RDNA 2) 16GB + 8C/16T + 32GB + 1080p 144Hz routes to Unified Engine v3.2.0
        // and uses FSR 4 (FP16/FP8) + Auto subrender workers (0).
        let amd_hw = mock_amd_hw();
        let amd_cfg = LeoniConfig::defaults(&paths).auto_optimize(&amd_hw, &paths);
        assert_eq!(resolve_engine(&amd_cfg.engine_mode, &amd_hw), ActiveEngine::Unified);
        assert_eq!(amd_cfg.console, "series-x");
        assert_eq!(amd_cfg.resolution, "1920x1080");
        assert_eq!(amd_cfg.fps_cap, 144);
        assert_eq!(amd_cfg.upscaler, "fsr");
        assert_eq!(amd_cfg.fsr_version, "4");
        assert_eq!(amd_cfg.upscaler_mode, "ultra quality");
        assert_eq!(amd_cfg.subrender_workers, 0);
        assert_eq!(amd_cfg.dstorage_staging_mb, 256);
        assert_eq!(amd_cfg.rt_mode, "on");
        let amd_env = env_map(&amd_cfg, &paths, &amd_hw);
        assert_eq!(amd_env.get("LEONI_FRAME_RATE").map(String::as_str), Some("144"));
        assert_eq!(amd_env.get("LEONI_RESOLUTION").map(String::as_str), Some("1920x1080"));
        assert!(!amd_env.contains_key("LEONI_SUBRENDER_WORKERS"));
        let amd_cmd = build_command(&amd_cfg, &paths, &amd_hw);
        assert!(amd_cmd[0].ends_with("leoni-unified.exe"));
        let amd_prewarm = build_prewarm_command(&amd_cfg, &paths, &amd_hw);
        assert_eq!(amd_prewarm[1], "prepare-shaders");

        // 2. NVIDIA RTX 4070 Ti 12GB + 12C/24T + 32GB + 1440p 165Hz routes to Unified Engine v3.2.0
        let nv_high = mock_nvidia_hw("NVIDIA GeForce RTX 4070 Ti", 12_288, 12, 32_768, 2560, 1440, 165);
        let nv_cfg = LeoniConfig::defaults(&paths).auto_optimize(&nv_high, &paths);
        assert_eq!(resolve_engine(&nv_cfg.engine_mode, &nv_high), ActiveEngine::Unified);
        assert_eq!(nv_cfg.console, "series-x");
        assert_eq!(nv_cfg.resolution, "2560x1440");
        assert_eq!(nv_cfg.fps_cap, 144);
        assert_eq!(nv_cfg.upscaler, "dlss");
        assert_eq!(nv_cfg.upscaler_mode, "quality");
        assert_eq!(nv_cfg.subrender_workers, 0);
        assert_eq!(nv_cfg.defer_lists, "1");
        let nv_cmd = build_command(&nv_cfg, &paths, &nv_high);
        assert!(nv_cmd[0].ends_with("leoni-unified.exe"));
        let nv_env = env_map(&nv_cfg, &paths, &nv_high);
        assert!(
            nv_env
                .get("LEONI_SHADER_REPLACE")
                .is_some_and(|v| v.ends_with("shader-replace-unified"))
        );
        assert_eq!(nv_env.get("LEONI_DEFER_LISTS").map(String::as_str), Some("1"));
        assert_eq!(nv_env.get("LEONI_EVEN_PACING").map(String::as_str), Some("1"));
        let nv_prewarm = build_prewarm_command(&nv_cfg, &paths, &nv_high);
        assert_eq!(nv_prewarm[1], "prepare-shaders");

        // 3. Entry-level 8 GB NVIDIA RTX 4060 + 6C/12T + 16GB + 1080p 60Hz
        let nv_entry = mock_nvidia_hw("NVIDIA GeForce RTX 4060", 8_192, 6, 16_384, 1920, 1080, 60);
        let entry_cfg = LeoniConfig::defaults(&paths).auto_optimize(&nv_entry, &paths);
        assert_eq!(entry_cfg.console, "series-s");
        assert_eq!(entry_cfg.texture_detail, "1 level down");
        assert_eq!(entry_cfg.stream_budget_mb, 5632);
        assert_eq!(entry_cfg.subrender_workers, 0);
        assert_eq!(entry_cfg.defer_lists, "0");
        assert_eq!(entry_cfg.dstorage_staging_mb, 128);
        assert_eq!(entry_cfg.upscaler, "dlss");
        assert_eq!(entry_cfg.upscaler_mode, "quality");

        // 4. Manual override routes to LEONI Fallback v3.7.1 and v3.5.9 when explicitly requested
        let mut forced = amd_cfg.clone();
        forced.engine_mode = "fallback".to_string();
        assert_eq!(resolve_engine(&forced.engine_mode, &amd_hw), ActiveEngine::Fallback);
        assert!(build_command(&forced, &paths, &amd_hw)[0].ends_with("leoni-fallback.exe"));
        let fallback_prewarm = build_prewarm_command(&forced, &paths, &amd_hw);
        assert_eq!(fallback_prewarm[1], "prepare-shaders");
        assert!(fallback_prewarm.contains(&"--prepare-mode".to_string()));
        assert!(fallback_prewarm.contains(&"--console".to_string()));
        for fallback_alias in [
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
            let norm = LeoniConfig::from_json_value(
                &serde_json::json!({ "schema_version": CONFIG_SCHEMA_VERSION, "engine_mode": fallback_alias }),
                &paths,
            );
            assert_eq!(norm.engine_mode, "fallback", "alias {fallback_alias} must normalize to fallback");
            assert_eq!(resolve_engine(&norm.engine_mode, &nv_high), ActiveEngine::Fallback);
            assert!(build_command(&norm, &paths, &nv_high)[0].ends_with("leoni-fallback.exe"));
        }

        for alias_359 in [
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
            let norm = LeoniConfig::from_json_value(
                &serde_json::json!({ "schema_version": CONFIG_SCHEMA_VERSION, "engine_mode": alias_359 }),
                &paths,
            );
            assert_eq!(norm.engine_mode, "fallback_359", "alias {alias_359} must normalize to fallback_359");
            assert_eq!(resolve_engine(&norm.engine_mode, &amd_hw), ActiveEngine::Fallback359);
            assert!(build_command(&norm, &paths, &amd_hw)[0].ends_with("leoni-fallback-359.exe"));
            let prewarm_359 = build_prewarm_command(&norm, &paths, &amd_hw);
            assert!(prewarm_359[0].ends_with("leoni-fallback-359.exe"));
            assert_eq!(prewarm_359[1], "prepare-shaders");
            assert!(!prewarm_359.contains(&"--console".to_string()));
        }

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn presets_adapt_upscaler_and_fg_to_gpu_vendor() {
        let td = temp_dir("presets_adapt");
        let paths = LeoniPaths::from_root(td.clone());
        let amd_hw = mock_amd_hw();
        let nv40_hw = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 2560, 1440, 144);

        let amd_fluid = LeoniConfig::defaults(&paths).apply_preset_for("series-x-1080-fluid-fg", &amd_hw, &paths);
        assert_eq!(amd_fluid.upscaler, "fsr");
        assert_eq!(amd_fluid.fsr_version, "4");
        assert_eq!(amd_fluid.frame_gen_mode, "anr");

        let nv_fluid = LeoniConfig::defaults(&paths).apply_preset_for("series-x-1080-fluid-fg", &nv40_hw, &paths);
        assert_eq!(nv_fluid.upscaler, "dlss");
        assert_eq!(nv_fluid.frame_gen_mode, "dlss");

        let s_nv = td.join("nv_settings.ini");
        sync_settings_ini(&nv_fluid, &paths, &nv40_hw, Some(&s_nv)).unwrap();
        let txt = fs::read_to_string(&s_nv).unwrap();
        assert!(txt.contains("upscaler = dlss"));
        assert!(txt.contains("frame_generator = dlss"));
        assert!(txt.contains("frame_generation = 2x"));

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn nr_fg_ini_sync_writes_expected_keys() {
        let td = temp_dir("anr_ini");
        let paths = LeoniPaths::from_root(td.clone());
        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.anr_dir = td.to_string_lossy().into_owned();
        cfg.anr_path = "packed".to_string();
        cfg.anr_scene_cut = true;

        let ini = sync_nr_fg_ini(&cfg, &paths).unwrap().unwrap();
        let text = fs::read_to_string(ini).unwrap();
        assert!(text.contains("path = packed"));
        assert!(text.contains("model_size = auto"));
        assert!(text.contains("scene_cut = 1"));
        assert!(text.contains("max_generated = 5"));

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn fallback_v353_and_v344_settings_ini_sync_expected_keys() {
        let td = temp_dir("fallback_v353_v344_ini");
        let paths = LeoniPaths::from_root(td.clone());
        let amd_hw = mock_amd_hw();
        let nv_hw = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 2560, 1440, 144);
        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.engine_mode = "fallback".to_string();
        cfg.fps_cap = 20;
        cfg.antilag2 = true;
        cfg.left_stick_sensitivity = "80%".to_string();
        cfg.left_stick_curve = "quadratic".to_string();
        cfg.right_stick_sensitivity = "120%".to_string();
        cfg.right_stick_curve = "quadratic".to_string();
        let settings_path = td.join("settings.ini");
        // Pre-seed stale sync_interval to verify Fallback v3.5.3 sync cleans it up while writing
        // full v3.5+ unified keys (including stick sensitivity/curve keys, antilag2, perf_alerts, rain_fix).
        fs::write(&settings_path, "[picture]\nsync_interval = 1\n").unwrap();

        sync_settings_ini(&cfg, &paths, &amd_hw, Some(&settings_path)).unwrap();
        let txt = fs::read_to_string(&settings_path).unwrap();
        assert!(txt.contains("frame_rate = 20"), "{txt}");
        assert!(!txt.contains("sync_interval ="), "{txt}");
        assert!(txt.contains("antilag2 = on"), "Fallback v3.5.3 supports antilag2:\n{txt}");
        assert!(txt.contains("perf_alerts = auto"), "Fallback v3.5.3 supports perf_alerts:\n{txt}");
        assert!(txt.contains("rain_fix = default"), "Fallback v3.5.3 supports rain_fix:\n{txt}");
        assert!(txt.contains("left_stick_sensitivity = 80%"), "Fallback v3.5.3 supports stick tuning:\n{txt}");
        assert!(txt.contains("left_stick_curve = quadratic"), "Fallback v3.5.3 supports stick tuning:\n{txt}");
        assert!(txt.contains("right_stick_sensitivity = 120%"), "Fallback v3.5.3 supports stick tuning:\n{txt}");
        assert!(txt.contains("right_stick_curve = quadratic"), "Fallback v3.5.3 supports stick tuning:\n{txt}");
        for shared_key in [
            "display_mode =",
            "panel_scale =",
            "draw_scale =",
            "crowd_density =",
            "traffic_density =",
            "depth_of_field =",
            "aim_vignette =",
            "dark_edges =",
            "heat_haze =",
        ] {
            assert!(txt.contains(shared_key), "Fallback v3.5.3 settings.ini should include {shared_key}:\n{txt}");
        }

        // Verify NVIDIA RTX keys and stick keys also sync on Fallback v3.5.3 (full v3.5+ unified engine)
        let nv_settings = td.join("nv_fallback_settings.ini");
        let mut nv_cfg = cfg.clone();
        nv_cfg.reflex_mode = "boost".to_string();
        nv_cfg.ray_reconstruction = true;
        nv_cfg.frame_warp = true;
        sync_settings_ini(&nv_cfg, &paths, &nv_hw, Some(&nv_settings)).unwrap();
        let nv_txt = fs::read_to_string(&nv_settings).unwrap();
        assert!(nv_txt.contains("reflex = boost"), "{nv_txt}");
        assert!(nv_txt.contains("ray_reconstruction = on"), "{nv_txt}");
        assert!(nv_txt.contains("frame_warp = on"), "{nv_txt}");
        assert!(nv_txt.contains("left_stick_sensitivity = 80%"), "{nv_txt}");
        assert!(nv_txt.contains("right_stick_curve = quadratic"), "{nv_txt}");

        // Switching to Fallback v3.5.9 preserves v3.5+ stick keys while stripping v0.8.0+ overlay panel keys.
        let mut cfg_359 = cfg.clone();
        cfg_359.engine_mode = "fallback_359".to_string();
        fs::write(&settings_path, "[picture]\npanel_position = bottom-right\nmenu_scale = 110%\noverlay_opacity = 65%\n").unwrap();
        sync_settings_ini(&cfg_359, &paths, &amd_hw, Some(&settings_path)).unwrap();
        let txt_359 = fs::read_to_string(&settings_path).unwrap();
        assert!(txt_359.contains("antilag2 = on"), "Fallback v3.5.9 supports antilag2:\n{txt_359}");
        assert!(txt_359.contains("perf_alerts = auto"), "Fallback v3.5.9 supports perf_alerts:\n{txt_359}");
        assert!(txt_359.contains("rain_fix = default"), "Fallback v3.5.9 supports rain_fix:\n{txt_359}");
        assert!(txt_359.contains("left_stick_sensitivity = 80%"), "{txt_359}");
        assert!(txt_359.contains("right_stick_curve = quadratic"), "{txt_359}");
        assert!(!txt_359.contains("panel_position ="), "{txt_359}");
        assert!(!txt_359.contains("menu_scale ="), "{txt_359}");
        assert!(!txt_359.contains("overlay_opacity ="), "{txt_359}");

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn v2_json_upgrades_to_v5_preserving_user_settings() {
        let paths = LeoniPaths::from_root(PathBuf::from("C:/PLAYGROUND/LEONI"));
        let v2 = serde_json::json!({
            "schema_version": 2,
            "engine_mode": "nvidia",
            "preset": "series-x-1440-native",
            "resolution": "1440",
            "fps_cap": 120
        });
        let cfg = LeoniConfig::from_json_value(&v2, &paths);
        assert_eq!(cfg.schema_version, CONFIG_SCHEMA_VERSION);
        assert_eq!(cfg.engine_mode, "unified");
        assert_eq!(cfg.resolution, "2560x1440");
        assert_eq!(cfg.fps_cap, 120);
        assert!(cfg.texture_at_cache);
        assert!(cfg.copy_memo);
        assert_eq!(cfg.wait_spin_us, 25);
        assert_eq!(cfg.prepare_mode, "full");
        assert!(cfg.async_compute);
        assert_eq!(cfg.subrender_workers, 0);
    }

    #[test]
    fn nvidia_engine_settings_sync_ini_env_and_cli_flags_cleanly() {
        let td = temp_dir("nv_engine");
        let paths = LeoniPaths::from_root(td.clone());
        let hw = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 3440, 1440, 144);
        let settings_path = td.join("settings.ini");
        let menu_path = td.join("menu_style.ini");

        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.resolution = "3440x1440".to_string();
        cfg.hdr = true;
        cfg.vsync = true;
        cfg.ultrawide = true;
        cfg.panel_scale = "125%".to_string();
        cfg.hide_pipeline_banner = true;
        cfg.game_language = "en-US".to_string();
        cfg.upscaler = "xess".to_string();
        cfg.upscaler_mode = "ultra performance".to_string();
        cfg.frame_gen_mode = "xess".to_string();
        cfg.fg_multiplier = 6;
        cfg.first_person = true;
        cfg.first_person_fov = "95".to_string();
        cfg.draw_scale = "80%".to_string();
        cfg.crowd_density = "75%".to_string();
        cfg.traffic_density = "65%".to_string();
        cfg.depth_of_field = false;
        cfg.vignette = false;
        cfg.aim_vignette = false;
        cfg.dark_edges = false;
        cfg.heat_haze = false;
        cfg.async_compute = false;
        cfg.weather_fix = true;
        cfg.subrender_workers = 6;
        cfg.defer_lists = "0".to_string();
        cfg.lazy_pipelines = true;
        cfg.prepare_mode = "balanced".to_string();
        cfg.mip_bias = "-0.5".to_string();
        cfg.kept_mips_mb = 512;
        cfg.card_budget_mb = 12288;
        cfg.dstorage_cache_gb = 8;
        cfg.gpu_crash_diagnostics = true;
        cfg.disable_native_mods = true;
        cfg.ds_input = "native".to_string();
        cfg.ds_triggers = false;
        cfg.ds_trigger_strength = "medium".to_string();
        cfg.ds_haptics = false;
        cfg.ds_lightbar = "magenta".to_string();
        cfg.ultimate_edition = true;
        cfg.bonus_content_pack = true;

        sync_settings_ini(&cfg, &paths, &hw, Some(&settings_path)).unwrap();
        sync_menu_style_ini(&cfg, &paths, Some(&menu_path)).unwrap();
        let st = fs::read_to_string(&settings_path).unwrap();
        let mt = fs::read_to_string(&menu_path).unwrap();
        let env = env_map(&cfg, &paths, &hw);
        let cmd = build_command(&cfg, &paths, &hw);

        assert!(!st.contains("resolution ="));
        assert_eq!(env.get("LEONI_RESOLUTION").map(String::as_str), Some("3440x1440"));
        assert!(st.contains("hdr = on"));
        assert!(st.contains("upscaler = xess"));
        assert!(st.contains("frame_generator = xess"));
        assert!(st.contains("frame_generation = 4x"));
        assert!(mt.contains("card_budget = 12288"));
        assert!(cmd.windows(2).any(|w| w == ["--card-budget", "12288"]));
        assert_eq!(env.get("LEONI_XESS_PATH").map(String::as_str), Some(cfg.xess_dir.as_str()));
        assert_eq!(env.get("LEONI_XESS_FG").map(String::as_str), Some("4"));
        assert_eq!(env.get("LEONI_DEFER_LISTS").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_VSYNC").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_ULTRAWIDE").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_ASYNC_COMPUTE").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_OWNED").map(String::as_str), Some("9PN4LLBR8RCH,9PLVSSH8849X"));

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn device_preset_recommendations_rank_by_gpu_tier_vram_and_monitor() {
        // Handheld 4 GB iGPU @ 1280x800 60Hz -> recommends 720p handheld, marks 1440p/4K heavy.
        let handheld = HardwareProfile {
            gpu_name: "AMD Radeon 780M Graphics".to_string(),
            gpu_vendor: GpuVendor::Amd,
            gpu_vendor_id: 0x1002,
            gpu_arch: "rdna3".to_string(),
            gpu_vram_mb: 4_096,
            gpu_tier: "handheld".to_string(),
            device_tier_label: "Handheld / iGPU (<=6 GB)".to_string(),
            all_gpus: vec!["AMD Radeon 780M Graphics".to_string()],
            cpu_name: "AMD Ryzen Z1 Extreme".to_string(),
            cpu_physical_cores: 8,
            cpu_logical_threads: 16,
            ram_total_mb: 16_384,
            monitor_width: 1920,
            monitor_height: 1080,
            monitor_hz: 120,
            recommended_engine: ActiveEngine::Unified,
            high_perf_gpu_registered: true,
        };
        let hh_presets = evaluate_presets_for_hardware(&handheld);
        assert_eq!(hh_presets[0].key, "auto-recommended");
        assert_eq!(hh_presets[1].key, "series-s-720-handheld");
        assert_eq!(hh_presets[1].fit, "recommended");
        let hh_4k = hh_presets.iter().find(|p| p.key == "series-x-4k-upscaled").unwrap();
        assert_eq!(hh_4k.fit, "heavy");

        // High-end 16 GB AMD RDNA 2 @ 1080p 144Hz -> recommends 1080p FSR 4 presets, marks 1440p/4K heavy (oversized).
        let amd_1080 = mock_amd_hw();
        let amd_presets = evaluate_presets_for_hardware(&amd_1080);
        assert_eq!(amd_presets[0].key, "auto-recommended");
        assert!(amd_presets.iter().any(|p| p.key == "series-x-1080-balanced" && p.fit == "recommended" && p.scale_tag.contains("FSR 4")));
        assert!(amd_presets.iter().any(|p| p.key == "series-x-1080-fluid-fg" && p.fit == "recommended" && p.fg_tag == "ANR 2X"));
        assert!(amd_presets.iter().any(|p| p.key == "series-x-1440-sharp" && p.fit == "heavy"));

        // Flagship 24 GB RTX 4090 @ 3840x2160 120Hz -> recommends 4K DLSS + DLSS FG 2X.
        let nv_4k = mock_nvidia_hw("NVIDIA GeForce RTX 4090", 24_576, 16, 65_536, 3840, 2160, 120);
        let nv_presets = evaluate_presets_for_hardware(&nv_4k);
        let p4k = nv_presets.iter().find(|p| p.key == "series-x-4k-upscaled").unwrap();
        assert_eq!(p4k.fit, "recommended");
        assert!(p4k.scale_tag.contains("DLSS"));
        assert_eq!(p4k.fg_tag, "DLSS FG 2X");

        // Ultrawide 3440x1440 RTX 4080 -> recommends Ultrawide 3440x1440 Sharp.
        let nv_uw = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 3440, 1440, 144);
        let uw_presets = evaluate_presets_for_hardware(&nv_uw);
        let puw = uw_presets.iter().find(|p| p.key == "series-x-uw1440-sharp").unwrap();
        assert_eq!(puw.fit, "recommended");
    }

    #[test]
    fn shared_env_wiring_and_intel_arc_xess_routing_work_cleanly() {
        let td = temp_dir("shared_env_arc");
        let paths = LeoniPaths::from_root(td.clone());
        fs::create_dir_all(&paths.bin_dir).unwrap();
        fs::write(&paths.controls_ini_path, "enabled = 1\n").unwrap();

        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.dstorage_cache_gb = 32;
        cfg.dstorage_staging_mb = 1024;
        cfg.ds_trigger_strength = "medium".to_string();
        cfg.ultimate_edition = true;
        cfg.fsr_version = "4".to_string();
        cfg.texture_at_cache = true;

        // LEONI Fallback v3.5.3 routes to shader-replace-fallback and shares the full v3.5+ unified
        // env surface (LEONI_MNK_BINDINGS, full 1024 MiB staging, DStorage cache, trigger strength,
        // owned, FSR version, texture_at_cache, and LEONI_EVEN_PACING), omitting legacy LEONI_CONTROLS_INI.
        let amd_hw = mock_amd_hw();
        let mut fallback_cfg = cfg.clone();
        fallback_cfg.engine_mode = "amd".to_string(); // backward-compat alias -> Fallback v3.5.3
        let fallback_env = env_map(&fallback_cfg, &paths, &amd_hw);
        assert!(
            fallback_env
                .get("LEONI_SHADER_REPLACE")
                .is_some_and(|v| v.ends_with("shader-replace-fallback"))
        );
        assert_eq!(fallback_env.get("LEONI_DSTORAGE_CACHE_GB").map(String::as_str), Some("32"));
        assert_eq!(fallback_env.get("LEONI_DS_TRIGGER_STRENGTH").map(String::as_str), Some("medium"));
        assert_eq!(fallback_env.get("LEONI_OWNED").map(String::as_str), Some("9PN4LLBR8RCH"));
        assert_eq!(fallback_env.get("LEONI_FSR_VERSION").map(String::as_str), Some("4"));
        assert_eq!(fallback_env.get("LEONI_TEXTURE_AT_CACHE").map(String::as_str), Some("1"));
        assert_eq!(fallback_env.get("LEONI_EVEN_PACING").map(String::as_str), Some("1"));
        assert_eq!(fallback_env.get("LEONI_DSTORAGE_STAGING_MB").map(String::as_str), Some("1024"));
        assert!(!fallback_env.contains_key("LEONI_CONTROLS_INI"));
        assert!(fallback_env.get("LEONI_MNK_BINDINGS").is_some_and(|v| v.ends_with("bindings.ini")));

        // Unified Engine (default for AMD, NVIDIA, and Intel) receives LEONI_MNK_BINDINGS
        // (not LEONI_CONTROLS_INI), full 1024 MiB staging, Even Pacing, FSR version pinning,
        // and texture_at_cache.
        let nv_hw = mock_nvidia_hw("NVIDIA GeForce RTX 4070", 12_288, 8, 32_768, 2560, 1440, 144);
        let nv_env = env_map(&cfg, &paths, &nv_hw);
        assert!(!nv_env.contains_key("LEONI_CONTROLS_INI"));
        assert!(nv_env.get("LEONI_MNK_BINDINGS").is_some_and(|v| v.ends_with("bindings.ini")));
        assert_eq!(nv_env.get("LEONI_DSTORAGE_STAGING_MB").map(String::as_str), Some("1024"));
        assert_eq!(nv_env.get("LEONI_FSR_VERSION").map(String::as_str), Some("4"));
        assert_eq!(nv_env.get("LEONI_TEXTURE_AT_CACHE").map(String::as_str), Some("1"));
        assert_eq!(nv_env.get("LEONI_EVEN_PACING").map(String::as_str), Some("1"));

        // Intel Arc routes to Unified Engine and auto-selects XeSS instead of downgrading to FSR.
        let arc_hw = HardwareProfile {
            gpu_name: "Intel(R) Arc(TM) B580 Graphics".to_string(),
            gpu_vendor: GpuVendor::Intel,
            gpu_vendor_id: 0x8086,
            gpu_arch: "arc".to_string(),
            gpu_vram_mb: 12_288,
            gpu_tier: "mid".to_string(),
            device_tier_label: "Mid-Range (10-12 GB)".to_string(),
            all_gpus: vec!["Intel(R) Arc(TM) B580 Graphics".to_string()],
            cpu_name: "Intel Core Ultra 7".to_string(),
            cpu_physical_cores: 12,
            cpu_logical_threads: 20,
            ram_total_mb: 32_768,
            monitor_width: 2560,
            monitor_height: 1440,
            monitor_hz: 144,
            recommended_engine: crate::hardware::recommended_engine_for_vendor(GpuVendor::Intel),
            high_perf_gpu_registered: true,
        };
        let arc_cfg = LeoniConfig::defaults(&paths).auto_optimize(&arc_hw, &paths);
        assert_eq!(resolve_engine(&arc_cfg.engine_mode, &arc_hw), ActiveEngine::Unified);
        assert_eq!(arc_cfg.upscaler, "xess");
        assert_eq!(arc_cfg.effective_upscaler_for(ActiveEngine::Unified), "xess");

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn uq_balanced_and_uq_high_match_console_safe_shadow_flags_and_keep_textures_default() {
        let td = temp_dir("uq_tiers");
        let paths = LeoniPaths::from_root(td.clone());
        let hw = mock_amd_hw();
        let settings_path = td.join("settings.ini");

        for (preset, expect_local_shadow, expect_water_quality_absent) in [
            ("uq_balanced", "local_shadow_quality = medium", false),
            ("uq_high", "local_shadow_quality = high", true),
        ] {
            let mut cfg = LeoniConfig::defaults(&paths);
            cfg.graphics_preset = preset.to_string();
            sync_settings_ini(&cfg, &paths, &hw, Some(&settings_path)).unwrap();
            let txt = fs::read_to_string(&settings_path).unwrap();

            assert!(txt.contains("directional_shadow_quality = high"), "{preset}:\n{txt}");
            assert!(txt.contains(expect_local_shadow), "{preset}:\n{txt}");
            assert!(txt.contains("directional_screen_space_shadow_quality = 0"), "{preset}:\n{txt}");
            assert!(txt.contains("world_height_shadow_quality = 0"), "{preset}:\n{txt}");
            assert!(txt.contains("shadow_long_shadows = off"), "{preset}:\n{txt}");
            assert!(txt.contains("rt_directional_shadows = low"), "{preset}:\n{txt}");
            assert!(txt.contains("rt_local_shadows = low"), "{preset}:\n{txt}");
            assert!(txt.contains("rt_dynamic_shadows = on"), "{preset}:\n{txt}");
            assert!(txt.contains("water_reflection_ssr = on"), "{preset}:\n{txt}");
            assert!(txt.contains("damage_models_enabled = on"), "{preset}:\n{txt}");
            assert!(txt.contains("ssro_sample_count = 2"), "{preset}:\n{txt}");
            assert!(txt.contains("bvh_quality = high"), "{preset}:\n{txt}");
            if expect_water_quality_absent {
                assert!(!txt.contains("water_quality ="), "{preset} should keep console Custom water_quality:\n{txt}");
                assert!(!txt.contains("volumetrics_quality ="), "{preset} should keep console Custom volumetrics_quality:\n{txt}");
            } else {
                assert!(txt.contains("water_quality = medium"), "{preset}:\n{txt}");
                assert!(txt.contains("volumetrics_quality = medium"), "{preset}:\n{txt}");
            }
            for tex_key in [
                "texture_streaming_quality =",
                "decoration_resolution_shift =",
                "ped_max_texture_quality =",
                "vehicle_max_texture_quality =",
                "weapon_max_texture_quality =",
            ] {
                assert!(!txt.contains(tex_key), "{preset} should leave {tex_key} at console default:\n{txt}");
            }
        }

        // Seed stale legacy key to verify sync_settings_ini strips it cleanly.
        fs::write(&settings_path, "[picture]\n\n[untested]\nobject_detail_distance = 0.5\n").unwrap();
        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.graphics_preset = "default_lod".to_string();
        sync_settings_ini(&cfg, &paths, &hw, Some(&settings_path)).unwrap();
        let lod_only = fs::read_to_string(&settings_path).unwrap();
        let untested_body = lod_only.split("[untested]").nth(1).unwrap_or("");
        let written_keys: Vec<&str> = untested_body
            .lines()
            .filter_map(|l| {
                let t = l.trim();
                if t.is_empty() || t.starts_with([';', '#']) {
                    return None;
                }
                t.split_once('=').map(|(k, _)| k.trim())
            })
            .collect();
        assert_eq!(
            written_keys,
            vec![
                "lod_scale",
                "small_cull_threshold",
                "grass_lod",
                "vehicle_hd_count",
                "vehicle_lod_bias",
            ],
            "default_lod must write ONLY the 5 canonical LOD keys:\n{lod_only}"
        );
        assert!(lod_only.contains("lod_scale = 0.75"), "{lod_only}");
        assert!(!lod_only.contains("object_detail_distance ="), "{lod_only}");
        assert!(lod_only.contains("small_cull_threshold = 2"), "{lod_only}");
        assert!(lod_only.contains("grass_lod = 0.75"), "{lod_only}");
        assert!(lod_only.contains("vehicle_hd_count = 2"), "{lod_only}");
        assert!(lod_only.contains("vehicle_lod_bias = -0.5"), "{lod_only}");

        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.graphics_preset = "default".to_string();
        sync_settings_ini(&cfg, &paths, &hw, Some(&settings_path)).unwrap();
        let cleaned = fs::read_to_string(&settings_path).unwrap();
        assert!(!cleaned.contains("directional_shadow_quality ="), "{cleaned}");
        assert!(!cleaned.contains("lod_scale ="), "{cleaned}");
        assert!(!cleaned.contains("object_detail_distance ="), "{cleaned}");
        assert!(!cleaned.contains("bvh_quality ="), "{cleaned}");

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn v32_hdr_postfx_vram_fit_and_crash_triage_work_cleanly() {
        let td = temp_dir("v32_features");
        let paths = LeoniPaths::from_root(td.clone());
        let amd_hw = mock_amd_hw();
        let nv_8g = mock_nvidia_hw("NVIDIA GeForce RTX 3070", 8_192, 8, 32_768, 2560, 1440, 144);

        // 1. Clean settings.ini removes stale resolution, handles fps_cap > 60 via env,
        // and clears NVIDIA-only frame_warp on AMD GPUs.
        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.fps_cap = 144;
        cfg.hdr = true;
        cfg.hdr_peak_brightness = "1000".to_string();
        cfg.hdr_paper_white = "203".to_string();
        cfg.gamma = "15".to_string();
        cfg.taa = "1".to_string();
        cfg.motion_blur = "off".to_string();
        cfg.perf_alerts = "always".to_string();
        cfg.rain_fix = true;
        cfg.frame_warp = true; // Should be forced off in AMD settings.ini!
        cfg.release_held = false;
        cfg.dedicated_present_queue = "off".to_string();
        cfg.cpu_cores = "ccd".to_string();
        cfg.audio_mmcss = true;
        cfg.adaptive_mip_limits = true;
        cfg.dstorage_workers = 4;

        let settings_path = td.join("settings.ini");
        fs::write(&settings_path, "[picture]\nresolution = 1920x1080\nframe_warp = on\n").unwrap();
        sync_settings_ini(&cfg, &paths, &amd_hw, Some(&settings_path)).unwrap();
        let txt = fs::read_to_string(&settings_path).unwrap();
        assert!(!txt.contains("resolution ="), "{txt}");
        assert!(txt.contains("frame_rate = default"), "{txt}");
        assert!(txt.contains("frame_warp = off"), "{txt}");
        assert!(txt.contains("hdr_peak_brightness = 1000"), "{txt}");
        assert!(txt.contains("hdr_paper_white = 203"), "{txt}");
        assert!(txt.contains("gamma = 15"), "{txt}");
        assert!(txt.contains("motion_blur = off"), "{txt}");
        assert!(txt.contains("perf_alerts = always"), "{txt}");

        let env = env_map(&cfg, &paths, &amd_hw);
        assert_eq!(env.get("LEONI_RESOLUTION").map(String::as_str), Some("1920x1080"));
        assert_eq!(env.get("LEONI_FRAME_RATE").map(String::as_str), Some("144"));
        assert_eq!(env.get("LEONI_RAIN_FIX").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_OPT_RELEASE_HELD").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_DEDICATED_PRESENT_QUEUE").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_CORES").map(String::as_str), Some("ccd"));
        assert_eq!(env.get("LEONI_AUDIO_MMCSS").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_ADAPTIVE_MIP_LIMITS").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_DSTORAGE_WORKERS").map(String::as_str), Some("4"));

        // 2. Live VRAM Fit detects over-budget 8 GB RTX 3070 at 1440p + RR + DLSS 5 + FG and trims it cleanly.
        let mut heavy = LeoniConfig::defaults(&paths);
        heavy.console = "series-x".to_string();
        heavy.resolution = "2560x1440".to_string();
        heavy.upscaler = "dlss".to_string();
        heavy.ray_reconstruction = true;
        heavy.neural_rendering = true;
        heavy.frame_gen_mode = "dlss".to_string();
        heavy.fg_multiplier = 2;
        let fit = evaluate_vram_fit(&heavy, &nv_8g, &paths);
        assert_eq!(fit.verdict, "over");
        assert!(fit.can_trim);
        let trimmed = apply_vram_trim(&heavy, &nv_8g, &paths);
        assert!(!trimmed.neural_rendering);
        assert!(!trimmed.ray_reconstruction);
        let after = evaluate_vram_fit(&trimmed, &nv_8g, &paths);
        assert_ne!(after.verdict, "over");

        // 3. Crash analyzer parses multi-line `data/<title_id>/crashes.log` blocks and honors dismiss
        // without touching the user's real %LOCALAPPDATA%\leoni directory.
        let mut isolated = paths.clone();
        isolated.leoni_home = td.join("leoni_home");
        isolated.data_dir = isolated.leoni_home.join("data");
        let title_dir = isolated.data_dir.join("7952987A");
        fs::create_dir_all(&title_dir).unwrap();
        fs::write(
            title_dir.join("crashes.log"),
            "unix time 1797414920, process 1612\nleoni: host GPU failure\nThe calling application should re-create the device. (0x887A0007)\n\n",
        )
        .unwrap();
        let adv = analyze_last_crash(&isolated, &amd_hw).expect("crash advisory");
        assert!(adv.code.contains("887A0007"));
        assert!(adv.actions.iter().any(|a| a.id == "open_system"));
        dismiss_crash(&isolated, &adv.id).unwrap();
        assert!(analyze_last_crash(&isolated, &amd_hw).is_none());

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn v33_submit_ahead_and_defer_close_env_defaults_and_overrides() {
        let td = temp_dir("v33_pipeline");
        let paths = LeoniPaths::from_root(td.clone());
        let amd_hw = mock_amd_hw();

        // Defaults: submit_ahead=false (engine default OFF -> sendprep active, no env needed),
        // defer_close=true (engine default ON -> title_tail folding active, no env needed).
        let def_cfg = LeoniConfig::defaults(&paths);
        assert!(!def_cfg.submit_ahead);
        assert!(def_cfg.defer_close);
        let def_env = env_map(&def_cfg, &paths, &amd_hw);
        assert!(!def_env.contains_key("LEONI_SUBMIT_AHEAD"));
        assert!(!def_env.contains_key("LEONI_DEFER_CLOSE"));

        // Explicit overrides: submit_ahead=true emits LEONI_SUBMIT_AHEAD=1;
        // defer_close=false emits LEONI_DEFER_CLOSE=0.
        let mut custom = def_cfg.clone();
        custom.submit_ahead = true;
        custom.defer_close = false;
        let custom_env = env_map(&custom, &paths, &amd_hw);
        assert_eq!(custom_env.get("LEONI_SUBMIT_AHEAD").map(String::as_str), Some("1"));
        assert_eq!(custom_env.get("LEONI_DEFER_CLOSE").map(String::as_str), Some("0"));

        // LEONI Fallback v3.5.3 IS a full unified engine and supports LEONI_SUBMIT_AHEAD / LEONI_DEFER_CLOSE.
        custom.engine_mode = "fallback".to_string();
        let fallback_env = env_map(&custom, &paths, &amd_hw);
        assert_eq!(fallback_env.get("LEONI_SUBMIT_AHEAD").map(String::as_str), Some("1"));
        assert_eq!(fallback_env.get("LEONI_DEFER_CLOSE").map(String::as_str), Some("0"));

        // Schema v6 -> v8 migration resets v3.3.0 submit_ahead/defer_close (v7) and
        // resets legacy subrender_workers = 8 to Auto (0) on <=16T CPUs (v8).
        let v6_json = serde_json::json!({
            "schema_version": 6,
            "subrender_workers": 8,
            "submit_ahead": true,
            "defer_close": false
        });
        fs::write(&paths.config_path, serde_json::to_string_pretty(&v6_json).unwrap()).unwrap();
        let migrated = LeoniConfig::load_or_optimize(&paths, &amd_hw);
        assert_eq!(migrated.schema_version, CONFIG_SCHEMA_VERSION);
        assert_eq!(migrated.subrender_workers, 0);
        assert!(!migrated.submit_ahead);
        assert!(migrated.defer_close);

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn v8_schema_migration_handles_subrender_workers_by_thread_count() {
        let td = temp_dir("v8_migration");
        let paths = LeoniPaths::from_root(td.clone());
        let hw_16t = mock_amd_hw();
        assert_eq!(hw_16t.cpu_logical_threads, 16);
        let hw_24t = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 12, 32_768, 2560, 1440, 165);
        assert_eq!(hw_24t.cpu_logical_threads, 24);

        // 1. schema_version == 7 with subrender_workers = 8 on <=16T migrates to 0 (Auto) and v8.
        let v7_eight = serde_json::json!({
            "schema_version": 7,
            "subrender_workers": 8
        });
        fs::write(&paths.config_path, serde_json::to_string_pretty(&v7_eight).unwrap()).unwrap();
        let migrated_16t = LeoniConfig::load_or_optimize(&paths, &hw_16t);
        assert_eq!(migrated_16t.schema_version, CONFIG_SCHEMA_VERSION);
        assert_eq!(migrated_16t.schema_version, 8);
        assert_eq!(migrated_16t.subrender_workers, 0);
        let saved_raw: Value =
            serde_json::from_str(&fs::read_to_string(&paths.config_path).unwrap()).unwrap();
        assert_eq!(saved_raw.get("schema_version").and_then(Value::as_u64), Some(8));
        assert_eq!(saved_raw.get("subrender_workers").and_then(Value::as_u64), Some(0));

        // 2. schema_version == 7 with subrender_workers = 8 on >16T (24T) preserves 8.
        fs::write(&paths.config_path, serde_json::to_string_pretty(&v7_eight).unwrap()).unwrap();
        let migrated_24t = LeoniConfig::load_or_optimize(&paths, &hw_24t);
        assert_eq!(migrated_24t.schema_version, 8);
        assert_eq!(migrated_24t.subrender_workers, 8);

        // 3. schema_version == 7 with explicit non-8 values (5, 6, 7) on <=16T preserves them.
        for workers in [5u32, 6, 7] {
            let v7_explicit = serde_json::json!({
                "schema_version": 7,
                "subrender_workers": workers
            });
            fs::write(&paths.config_path, serde_json::to_string_pretty(&v7_explicit).unwrap())
                .unwrap();
            let migrated_explicit = LeoniConfig::load_or_optimize(&paths, &hw_16t);
            assert_eq!(migrated_explicit.schema_version, 8);
            assert_eq!(migrated_explicit.subrender_workers, workers);
        }

        // 4. schema_version == 8 with explicit subrender_workers = 8 on 16T preserves 8.
        let v8_eight = serde_json::json!({
            "schema_version": 8,
            "subrender_workers": 8
        });
        fs::write(&paths.config_path, serde_json::to_string_pretty(&v8_eight).unwrap()).unwrap();
        let kept_v8 = LeoniConfig::load_or_optimize(&paths, &hw_16t);
        assert_eq!(kept_v8.schema_version, 8);
        assert_eq!(kept_v8.subrender_workers, 8);

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn v35_stick_tuning_and_v077_switches_sync_cleanly() {
        let td = temp_dir("v35_features");
        let paths = LeoniPaths::from_root(td.clone());
        let amd_hw = mock_amd_hw();
        let settings_path = td.join("settings.ini");

        let def_cfg = LeoniConfig::defaults(&paths);
        assert!(def_cfg.copy_slab_reuse);
        assert!(def_cfg.lighting_split);
        assert!(def_cfg.p11_split);
        assert!(!def_cfg.instance_list_guard);
        assert!(!def_cfg.async_close);
        assert!(def_cfg.dstorage_store_zlib);
        assert_eq!(def_cfg.left_stick_sensitivity, "100%");
        assert_eq!(def_cfg.left_stick_curve, "linear");
        assert_eq!(def_cfg.right_stick_sensitivity, "100%");
        assert_eq!(def_cfg.right_stick_curve, "linear");
        let def_env = env_map(&def_cfg, &paths, &amd_hw);
        assert!(!def_env.contains_key("LEONI_COPY_SLAB_REUSE"));
        assert!(!def_env.contains_key("LEONI_LIGHTING_SPLIT"));
        assert!(!def_env.contains_key("LEONI_P11_SPLIT"));
        assert!(!def_env.contains_key("LEONI_INSTANCE_LIST_GUARD"));
        assert_eq!(def_env.get("LEONI_ASYNC_CLOSE").map(String::as_str), Some("0"));
        assert!(!def_env.contains_key("LEONI_DSTORAGE_STORE_ZLIB"));

        let mut custom = def_cfg.clone();
        custom.copy_slab_reuse = false;
        custom.lighting_split = false;
        custom.p11_split = false;
        custom.instance_list_guard = true;
        custom.async_close = true;
        custom.dstorage_store_zlib = false;
        custom.left_stick_sensitivity = "80%".to_string();
        custom.left_stick_curve = "quadratic".to_string();
        custom.right_stick_sensitivity = "120%".to_string();
        custom.right_stick_curve = "quadratic".to_string();

        let env = env_map(&custom, &paths, &amd_hw);
        assert_eq!(env.get("LEONI_COPY_SLAB_REUSE").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_LIGHTING_SPLIT").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_P11_SPLIT").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_INSTANCE_LIST_GUARD").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_ASYNC_CLOSE").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_DSTORAGE_STORE_ZLIB").map(String::as_str), Some("0"));

        // Verify dstorage_store_zlib round-trips through JSON cleanly (default true when omitted, false when explicit)
        let parsed_default = LeoniConfig::from_json_value(&serde_json::json!({ "schema_version": CONFIG_SCHEMA_VERSION }), &paths);
        assert!(parsed_default.dstorage_store_zlib);
        let parsed_off = LeoniConfig::from_json_value(
            &serde_json::json!({ "schema_version": CONFIG_SCHEMA_VERSION, "dstorage_store_zlib": false }),
            &paths,
        );
        assert!(!parsed_off.dstorage_store_zlib);

        sync_settings_ini(&custom, &paths, &amd_hw, Some(&settings_path)).unwrap();
        let txt = fs::read_to_string(&settings_path).unwrap();
        assert!(txt.contains("left_stick_sensitivity = 80%"), "{txt}");
        assert!(txt.contains("left_stick_curve = quadratic"), "{txt}");
        assert!(txt.contains("right_stick_sensitivity = 120%"), "{txt}");
        assert!(txt.contains("right_stick_curve = quadratic"), "{txt}");

        // LEONI Fallback v3.5.3 supports the full v3.5+ env surface AND the 4 stick keys,
        // while LEONI Fallback v3.4.4 passes v3.4.x-compatible flags (lighting_split, p11_split,
        // submit_ahead, defer_close, even_pacing) and omits/strips ONLY v3.5+-only flags
        // (COPY_SLAB_REUSE, INSTANCE_LIST_GUARD, ASYNC_CLOSE, DSTORAGE_STORE_ZLIB) and the 4 stick keys.
        custom.submit_ahead = true;
        custom.defer_close = false;

        custom.engine_mode = "fallback".to_string();
        let fb353_cmd = build_command(&custom, &paths, &amd_hw);
        assert!(fb353_cmd[0].ends_with("leoni-fallback.exe"), "fallback: {:?}", fb353_cmd);
        let fb353_env = env_map(&custom, &paths, &amd_hw);
        assert!(
            fb353_env
                .get("LEONI_SHADER_REPLACE")
                .is_some_and(|v| v.ends_with("shader-replace-fallback")),
            "fallback: {:?}",
            fb353_env.get("LEONI_SHADER_REPLACE")
        );
        assert_eq!(fb353_env.get("LEONI_SUBMIT_AHEAD").map(String::as_str), Some("1"));
        assert_eq!(fb353_env.get("LEONI_DEFER_CLOSE").map(String::as_str), Some("0"));
        assert_eq!(fb353_env.get("LEONI_LIGHTING_SPLIT").map(String::as_str), Some("0"));
        assert_eq!(fb353_env.get("LEONI_P11_SPLIT").map(String::as_str), Some("0"));
        assert_eq!(fb353_env.get("LEONI_EVEN_PACING").map(String::as_str), Some("1"));
        assert_eq!(fb353_env.get("LEONI_COPY_SLAB_REUSE").map(String::as_str), Some("0"));
        assert_eq!(fb353_env.get("LEONI_INSTANCE_LIST_GUARD").map(String::as_str), Some("1"));
        assert_eq!(fb353_env.get("LEONI_ASYNC_CLOSE").map(String::as_str), Some("1"));
        assert_eq!(fb353_env.get("LEONI_DSTORAGE_STORE_ZLIB").map(String::as_str), Some("0"));
        sync_settings_ini(&custom, &paths, &amd_hw, Some(&settings_path)).unwrap();
        let fb353_txt = fs::read_to_string(&settings_path).unwrap();
        assert!(fb353_txt.contains("antilag2 ="), "fallback:\n{fb353_txt}");
        assert!(fb353_txt.contains("left_stick_sensitivity = 80%"), "fallback:\n{fb353_txt}");
        assert!(fb353_txt.contains("left_stick_curve = quadratic"), "fallback:\n{fb353_txt}");
        assert!(fb353_txt.contains("right_stick_sensitivity = 120%"), "fallback:\n{fb353_txt}");
        assert!(fb353_txt.contains("right_stick_curve = quadratic"), "fallback:\n{fb353_txt}");

        custom.engine_mode = "fallback_359".to_string();
        let fb359_cmd = build_command(&custom, &paths, &amd_hw);
        assert!(fb359_cmd[0].ends_with("leoni-fallback-359.exe"), "fallback_359: {:?}", fb359_cmd);
        let fb359_env = env_map(&custom, &paths, &amd_hw);
        assert!(
            fb359_env
                .get("LEONI_SHADER_REPLACE")
                .is_some_and(|v| v.ends_with("shader-replace-fallback-359")),
            "fallback_359: {:?}",
            fb359_env.get("LEONI_SHADER_REPLACE")
        );
        assert_eq!(fb359_env.get("LEONI_SUBMIT_AHEAD").map(String::as_str), Some("1"));
        assert_eq!(fb359_env.get("LEONI_DEFER_CLOSE").map(String::as_str), Some("0"));
        assert_eq!(fb359_env.get("LEONI_LIGHTING_SPLIT").map(String::as_str), Some("0"));
        assert_eq!(fb359_env.get("LEONI_P11_SPLIT").map(String::as_str), Some("0"));
        assert_eq!(fb359_env.get("LEONI_EVEN_PACING").map(String::as_str), Some("1"));
        assert_eq!(fb359_env.get("LEONI_COPY_SLAB_REUSE").map(String::as_str), Some("0"));
        assert_eq!(fb359_env.get("LEONI_INSTANCE_LIST_GUARD").map(String::as_str), Some("1"));
        assert_eq!(fb359_env.get("LEONI_ASYNC_CLOSE").map(String::as_str), Some("1"));
        assert_eq!(fb359_env.get("LEONI_DSTORAGE_STORE_ZLIB").map(String::as_str), Some("0"));
        sync_settings_ini(&custom, &paths, &amd_hw, Some(&settings_path)).unwrap();
        let fb359_txt = fs::read_to_string(&settings_path).unwrap();
        assert!(fb359_txt.contains("antilag2 ="), "fallback_359:\n{fb359_txt}");
        assert!(fb359_txt.contains("left_stick_sensitivity = 80%"), "fallback_359:\n{fb359_txt}");
        assert!(fb359_txt.contains("right_stick_curve = quadratic"), "fallback_359:\n{fb359_txt}");

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn ps5_pro_console_profile_syncs_pro_detail_and_console_cli_flags() {
        let td = temp_dir("ps5_pro");
        let paths = LeoniPaths::from_root(td.clone());
        let nv_rtx = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 2560, 1440, 144);
        let amd_hw = mock_amd_hw();
        let settings_path = td.join("settings.ini");
        let menu_path = td.join("menu_style.ini");

        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.console = "ps5-pro".to_string();

        // Runtime CLI maps ps5-pro -> --console series-x on build_command and Unified prewarm only.
        let cmd = build_command(&cfg, &paths, &nv_rtx);
        assert!(cmd.windows(2).any(|w| w == ["--console", "series-x"]), "{cmd:?}");
        let prewarm_unified = build_prewarm_command(&cfg, &paths, &nv_rtx);
        assert!(
            prewarm_unified.windows(2).any(|w| w == ["--console", "series-x"]),
            "{prewarm_unified:?}"
        );

        let mut fb_cfg = cfg.clone();
        fb_cfg.engine_mode = "fallback".to_string();
        let prewarm_fb = build_prewarm_command(&fb_cfg, &paths, &nv_rtx);
        assert!(
            prewarm_fb.windows(2).any(|w| w == ["--console", "series-x"]),
            "{prewarm_fb:?}"
        );
        fb_cfg.engine_mode = "fallback_359".to_string();
        let prewarm_fb359 = build_prewarm_command(&fb_cfg, &paths, &nv_rtx);
        assert!(!prewarm_fb359.contains(&"--console".to_string()), "{prewarm_fb359:?}");

        // NVIDIA RTX gets all 47 [untested] proDetail keys plus ray_reconstruction = on & reflex = boost.
        sync_settings_ini(&cfg, &paths, &nv_rtx, Some(&settings_path)).unwrap();
        sync_menu_style_ini(&cfg, &paths, Some(&menu_path)).unwrap();
        let nv_txt = fs::read_to_string(&settings_path).unwrap();
        assert_eq!(PS5_PRO_UNTESTED.len(), 47);
        for &(k, v) in PS5_PRO_UNTESTED {
            assert!(nv_txt.contains(&format!("{k} = {v}")), "missing {k} = {v} in:\n{nv_txt}");
        }
        assert!(nv_txt.contains("ray_reconstruction = on"), "{nv_txt}");
        assert!(nv_txt.contains("reflex = boost"), "{nv_txt}");
        let menu_txt = fs::read_to_string(&menu_path).unwrap();
        assert!(menu_txt.contains("console = series-x"), "{menu_txt}");

        // Explicit user overrides on NVIDIA RTX are respected.
        let mut custom_nv = cfg.clone();
        custom_nv.reflex_mode = "off".to_string();
        custom_nv.ray_reconstruction_opt_out = true;
        sync_settings_ini(&custom_nv, &paths, &nv_rtx, Some(&settings_path)).unwrap();
        let custom_nv_txt = fs::read_to_string(&settings_path).unwrap();
        assert!(custom_nv_txt.contains("reflex = off"), "{custom_nv_txt}");
        assert!(custom_nv_txt.contains("ray_reconstruction = off"), "{custom_nv_txt}");

        // AMD gets the 47 proDetail keys without enabling NVIDIA-only RR or Reflex.
        sync_settings_ini(&cfg, &paths, &amd_hw, Some(&settings_path)).unwrap();
        let amd_txt = fs::read_to_string(&settings_path).unwrap();
        assert!(amd_txt.contains("bvh_quality = ultra"), "{amd_txt}");
        assert!(amd_txt.contains("ray_reconstruction = off"), "{amd_txt}");
        assert!(!amd_txt.contains("reflex ="), "{amd_txt}");

        // Switching back to series-x clears all 47 proDetail keys cleanly.
        let mut sx = cfg.clone();
        sx.console = "series-x".to_string();
        sync_settings_ini(&sx, &paths, &nv_rtx, Some(&settings_path)).unwrap();
        let sx_txt = fs::read_to_string(&settings_path).unwrap();
        assert!(!sx_txt.contains("bvh_quality ="), "{sx_txt}");
        assert!(!sx_txt.contains("map_msaa ="), "{sx_txt}");
        assert!(!sx_txt.contains("vrs_enabled ="), "{sx_txt}");

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn ultrawide_auto_native_resolution_omits_env_and_feeds_vram_and_summary() {
        let td = temp_dir("uw_auto");
        let paths = LeoniPaths::from_root(td.clone());
        let uw_hw = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 3840, 1600, 144);

        let mut cfg = LeoniConfig::from_json_value(
            &serde_json::json!({
                "schema_version": CONFIG_SCHEMA_VERSION,
                "resolution": "default",
                "ultrawide": true
            }),
            &paths,
        );
        assert_eq!(cfg.resolution, "auto");
        let env = env_map(&cfg, &paths, &uw_hw);
        assert!(!env.contains_key("LEONI_RESOLUTION"), "auto + ultrawide must omit LEONI_RESOLUTION");
        assert_eq!(env.get("LEONI_ULTRAWIDE").map(String::as_str), Some("1"));
        let desc = describe_active_mode(&cfg, &paths, &uw_hw);
        assert!(desc.contains("3840x1600"), "{desc}");

        // VRAM estimation for auto + ultrawide matches native 3840x1600 pixels (> 2560x1440).
        let fit_uw = evaluate_vram_fit(&cfg, &uw_hw, &paths);
        cfg.ultrawide = false;
        let env_non_uw = env_map(&cfg, &paths, &uw_hw);
        assert!(env_non_uw.contains_key("LEONI_RESOLUTION"));
        assert_eq!(
            env_non_uw.get("LEONI_RESOLUTION").map(String::as_str),
            Some(fit_resolution_to_monitor(3840, 1600))
        );
        let fit_fitted = evaluate_vram_fit(&cfg, &uw_hw, &paths);
        assert!(fit_uw.estimated_gb > fit_fitted.estimated_gb);

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn v37_frame_rate_120_nis_overlay_and_v080_safety_switches() {
        let td = temp_dir("v37_switches");
        let paths = LeoniPaths::from_root(td.clone());
        let nv_hw = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 2560, 1440, 144);
        let settings_path = td.join("settings.ini");

        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.fps_cap = 120;
        cfg.upscaler = "fsr".to_string();
        cfg.upscaler_sharpener = "nis".to_string();
        cfg.panel_position = "bottom-right".to_string();
        cfg.menu_scale = "110%".to_string();
        cfg.overlay_opacity = "65%".to_string();
        cfg.overlay_theme = "ocean".to_string();
        cfg.perf_overlay_mode = "compact".to_string();
        cfg.frame_catch_up = true;
        cfg.sl_reflex_sleep = "off".to_string();
        cfg.reflex_cpu_sleep = "never".to_string();
        cfg.dlss_keep_sr = "on".to_string();
        cfg.dlss_int8_fg = true;
        cfg.use_mfg_unlocker = true; // Must be strictly suppressed!
        cfg.pingpong_exchange = true;

        sync_settings_ini(&cfg, &paths, &nv_hw, Some(&settings_path)).unwrap();
        let ini = fs::read_to_string(&settings_path).unwrap();
        assert!(ini.contains("frame_rate = 120"), "{ini}");
        assert!(ini.contains("upscaler_sharpener = nis"), "{ini}");
        assert!(ini.contains("panel_position = bottom-right"), "{ini}");
        assert!(ini.contains("menu_scale = 110%"), "{ini}");
        assert!(ini.contains("overlay_opacity = 65%"), "{ini}");

        let env = env_map(&cfg, &paths, &nv_hw);
        assert!(!env.contains_key("LEONI_FRAME_RATE"), "120 FPS uses settings.ini on Unified");
        assert_eq!(env.get("LEONI_OVERLAY_THEME").map(String::as_str), Some("ocean"));
        assert_eq!(env.get("LEONI_PERF_OVERLAY").map(String::as_str), Some("simple"));
        assert_eq!(env.get("LEONI_FRAME_CATCH_UP").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_SL_REFLEX_SLEEP").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_REFLEX_CPU_SLEEP").map(String::as_str), Some("never"));
        assert_eq!(env.get("LEONI_DLSS_KEEP_SR").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_DLSS_INT8_FG").map(String::as_str), Some("1"));
        assert!(
            !env.contains_key("LEONI_MFG_UNLOCKER"),
            "dlss_int8_fg must strictly suppress LEONI_MFG_UNLOCKER"
        );
        assert_eq!(env.get("LEONI_PINGPONG_EXCHANGE").map(String::as_str), Some("1"));

        // Turning off dlss_int8_fg restores LEONI_MFG_UNLOCKER when requested.
        let mut mfg_only = cfg.clone();
        mfg_only.dlss_int8_fg = false;
        let mfg_env = env_map(&mfg_only, &paths, &nv_hw);
        assert!(!mfg_env.contains_key("LEONI_DLSS_INT8_FG"));
        assert!(mfg_env.contains_key("LEONI_MFG_UNLOCKER"));

        // Verify perf_overlay_mode off/full and default leoni theme spec.
        let mut off_ov = LeoniConfig::defaults(&paths);
        off_ov.perf_overlay_mode = "off".to_string();
        let off_env = env_map(&off_ov, &paths, &nv_hw);
        assert_eq!(off_env.get("LEONI_PERF_OVERLAY").map(String::as_str), Some("0"));
        assert_eq!(
            off_env.get("LEONI_OVERLAY_THEME").map(String::as_str),
            Some("leoni")
        );
        assert_eq!(
            off_env.get("LEONI_CONSOLE_LABEL").map(String::as_str),
            Some("XSX")
        );

        let mut ps5_pad = LeoniConfig::defaults(&paths);
        ps5_pad.console = "ps5-pro".to_string();
        ps5_pad.controls_mode = "pad".to_string();
        let ps5_env = env_map(&ps5_pad, &paths, &nv_hw);
        assert_eq!(ps5_env.get("LEONI_CONSOLE_LABEL").map(String::as_str), Some("PS5 PRO"));
        assert_eq!(ps5_env.get("LEONI_MNK").map(String::as_str), Some("0"));

        let mut xss_cfg = LeoniConfig::defaults(&paths);
        xss_cfg.console = "series-s".to_string();
        let xss_env = env_map(&xss_cfg, &paths, &nv_hw);
        assert_eq!(xss_env.get("LEONI_CONSOLE_LABEL").map(String::as_str), Some("XSS"));
        assert!(!xss_env.contains_key("LEONI_MNK"));

        // On Fallback v3.5.9 (v0.7.7): 120 FPS emits LEONI_FRAME_RATE=120, NIS falls back to rcas,
        // and v0.8.0-only switches are omitted.
        let mut fb = cfg.clone();
        fb.engine_mode = "fallback_359".to_string();
        sync_settings_ini(&fb, &paths, &nv_hw, Some(&settings_path)).unwrap();
        let fb_ini = fs::read_to_string(&settings_path).unwrap();
        assert!(fb_ini.contains("frame_rate = default"), "{fb_ini}");
        assert!(fb_ini.contains("upscaler_sharpener = rcas"), "{fb_ini}");
        assert!(!fb_ini.contains("panel_position ="), "{fb_ini}");
        assert!(!fb_ini.contains("adaptive_city_cull ="), "{fb_ini}");
        let fb_env = env_map(&fb, &paths, &nv_hw);
        assert_eq!(fb_env.get("LEONI_FRAME_RATE").map(String::as_str), Some("120"));
        assert!(!fb_env.contains_key("LEONI_FRAME_CATCH_UP"));
        assert!(!fb_env.contains_key("LEONI_SL_REFLEX_SLEEP"));
        assert!(!fb_env.contains_key("LEONI_REFLEX_CPU_SLEEP"));
        assert!(!fb_env.contains_key("LEONI_DLSS_KEEP_SR"));
        assert!(!fb_env.contains_key("LEONI_DLSS_INT8_FG"));
        assert!(!fb_env.contains_key("LEONI_MFG_UNLOCKER"));
        assert!(!fb_env.contains_key("LEONI_PINGPONG_EXCHANGE"));

        // On Fallback v3.7.1 (v0.8.1): keeps 120 FPS INI, NIS, and v0.8.0 overlay keys, while omitting v4.0.x-only adaptive_city_cull.
        let mut fb371 = cfg.clone();
        fb371.engine_mode = "fallback".to_string();
        sync_settings_ini(&fb371, &paths, &nv_hw, Some(&settings_path)).unwrap();
        let fb371_ini = fs::read_to_string(&settings_path).unwrap();
        assert!(fb371_ini.contains("frame_rate = 120"), "{fb371_ini}");
        assert!(fb371_ini.contains("upscaler_sharpener = nis"), "{fb371_ini}");
        assert!(fb371_ini.contains("panel_position ="), "{fb371_ini}");
        assert!(!fb371_ini.contains("adaptive_city_cull ="), "{fb371_ini}");

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn calibrated_vram_fit_and_observed_vram_reader_validate_strictly() {
        let td = temp_dir("vram_obs");
        let mut paths = LeoniPaths::from_root(td.clone());
        paths.data_dir = td.join("data");
        let obs_path = paths.data_dir.join("7952987A").join("vram-observed.json");
        fs::create_dir_all(obs_path.parent().unwrap()).unwrap();

        let nv_16g = mock_nvidia_hw("NVIDIA GeForce RTX 4080", 16_384, 8, 32_768, 2560, 1440, 144);
        let amd_16g = mock_amd_hw();

        // Without vram-observed.json, observed_vram is None and reserve is clamped 1600 MiB for 16 GB.
        let mut cfg = LeoniConfig::defaults(&paths);
        cfg.resolution = "1920x1080".to_string();
        cfg.upscaler = "off".to_string();
        let fit_nv = evaluate_vram_fit(&cfg, &nv_16g, &paths);
        assert!(fit_nv.observed_vram.is_none());
        // 16384 - clamp(1966, 960, 1600) = 14784 MiB
        assert!((fit_nv.budget_gb - 14784.0 / 1024.0).abs() < 1e-6);

        // AMD adds calibrated AMD tier offset (+120 MiB at >=10 GiB tier).
        let fit_amd = evaluate_vram_fit(&cfg, &amd_16g, &paths);
        assert!(((fit_amd.estimated_gb - fit_nv.estimated_gb) * 1024.0 - 120.0).abs() < 1e-6);

        // PS5 Pro adds +1100 MiB pro detail at >=10 GiB tier and labels base accurately.
        let mut pro_cfg = cfg.clone();
        pro_cfg.console = "ps5-pro".to_string();
        let fit_pro = evaluate_vram_fit(&pro_cfg, &amd_16g, &paths);
        assert!(((fit_pro.estimated_gb - fit_amd.estimated_gb) * 1024.0 - 1100.0).abs() < 1e-6);
        assert!(fit_pro.segments.iter().any(|s| s.id == "console" && s.label == "PS5 Pro Base"));
        assert!(fit_pro.segments.iter().any(|s| s.id == "pro_detail" && s.label == "PS5 Pro Detail"));

        // PS5 Pro with a custom graphics preset (e.g. default_lod) still labels base as "PS5 Pro", never "Series X".
        let mut pro_lod_cfg = pro_cfg.clone();
        pro_lod_cfg.graphics_preset = "default_lod".to_string();
        let fit_pro_lod = evaluate_vram_fit(&pro_lod_cfg, &amd_16g, &paths);
        assert!(fit_pro_lod.segments.iter().any(|s| s.id == "console" && s.label == "PS5 Pro"));
        assert!(!fit_pro_lod.segments.iter().any(|s| s.label.contains("Series X")));

        // Valid BOM-prefixed vram-observed.json with case-insensitive GPU match is accepted.
        let valid_json = serde_json::json!({
            "schema": 1,
            "gpu": "nvidia geforce rtx 4080",
            "driverVersion": "572.16",
            "windows": 5,
            "peakUsedMb": 10240,
            "medianUsedMb": 9600,
            "medianBudgetMb": 14336,
            "maxPressureLevel": 1,
            "overTargetSamples": 0,
            "totalSamples": 500
        });
        fs::write(&obs_path, format!("\u{FEFF}{valid_json}")).unwrap();
        let fit_obs = evaluate_vram_fit(&cfg, &nv_16g, &paths);
        let obs = fit_obs.observed_vram.expect("validated observed_vram");
        assert_eq!(obs.peak_used_mb, 10240);
        assert_eq!(obs.median_budget_mb, 14336);
        assert!(!obs.pressure_seen);
        assert!((fit_obs.budget_gb - 14.0).abs() < 1e-6);

        // Invalid files are strictly rejected (observed_vram == None).
        let bad_cases = [
            // Wrong GPU name
            valid_json.to_string().replace("rtx 4080", "rtx 4090"),
            // Wrong schema
            valid_json.to_string().replace("\"schema\":1", "\"schema\":2"),
            // Too few windows (< 3)
            valid_json.to_string().replace("\"windows\":5", "\"windows\":2"),
            // medianBudgetMb == 0
            valid_json.to_string().replace("\"medianBudgetMb\":14336", "\"medianBudgetMb\":0"),
            // medianUsedMb > peakUsedMb
            valid_json.to_string().replace("\"medianUsedMb\":9600", "\"medianUsedMb\":11000"),
            // Oversized (> 64 KiB)
            format!("{valid_json}{}", " ".repeat(65 * 1024)),
            // Malformed JSON
            "{not valid json".to_string(),
        ];
        for (idx, bad) in bad_cases.iter().enumerate() {
            fs::write(&obs_path, bad).unwrap();
            assert!(
                load_vram_observed(&paths.data_dir, &nv_16g.gpu_name).is_none(),
                "invalid case #{idx} must be rejected"
            );
        }

        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn v400_engine_knobs_custom_env_and_rage_untested_overrides_work_cleanly() {
        let td = temp_dir("v400_knobs");
        let paths = LeoniPaths::from_root(td.clone());
        let hw = mock_amd_hw();

        let mut cfg = LeoniConfig::defaults(&paths);
        // Default state emits none of the opt-in v4.0.0 overrides.
        let def_env: BTreeMap<String, String> =
            build_env_vars(&cfg, &paths, &hw).into_iter().collect();
        assert!(!def_env.contains_key("LEONI_ADAPTIVE_CITY_CULL"));
        assert!(!def_env.contains_key("LEONI_TEX_DRAIN_BUDGET_MS"));
        assert!(!def_env.contains_key("LEONI_AMD_GEOM_FAST_FP"));
        assert!(!def_env.contains_key("LEONI_AUDIO_BUFFER_MS"));

        // Enable v4.0.0 knobs + multiline custom_env with comments and invalid keys filtered out.
        cfg.adaptive_city_cull = true;
        cfg.adaptive_city_cull_mode = "balanced".to_string();
        cfg.rt_denoise = "strong".to_string();
        cfg.tex_drain_budget_ms = "1.0".to_string();
        cfg.tex_drain_frame_budget_ms = "2.0".to_string();
        cfg.amd_geom_fast_fp = "off".to_string();
        cfg.amd_safe_hw_fp = "on".to_string();
        cfg.rt_rehydrate_fast_trace = "off".to_string();
        cfg.audio_async = "off".to_string();
        cfg.audio_buffer_ms = 120;
        cfg.custom_env = "# comment\nLARP_CUSTOM_TEST=42\n9BAD=ignore\nLEONI_CUSTOM_FLAG = yes\n".to_string();

        let env: BTreeMap<String, String> =
            build_env_vars(&cfg, &paths, &hw).into_iter().collect();
        // adaptive_city_cull syncs via settings.ini so F10 stays unlocked.
        assert!(!env.contains_key("LEONI_ADAPTIVE_CITY_CULL"));
        assert_eq!(env.get("LEONI_TEX_DRAIN_BUDGET_MS").map(String::as_str), Some("1.0"));
        assert_eq!(env.get("LEONI_TEX_DRAIN_FRAME_BUDGET_MS").map(String::as_str), Some("2.0"));
        assert_eq!(env.get("LEONI_AMD_GEOM_FAST_FP").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_AMD_SAFE_HW_FP").map(String::as_str), Some("1"));
        assert_eq!(env.get("LEONI_RT_REHYDRATE_FAST_TRACE").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_AUDIO_ASYNC").map(String::as_str), Some("0"));
        assert_eq!(env.get("LEONI_AUDIO_BUFFER_MS").map(String::as_str), Some("120"));
        assert_eq!(env.get("LARP_CUSTOM_TEST").map(String::as_str), Some("42"));
        assert_eq!(env.get("LEONI_CUSTOM_FLAG").map(String::as_str), Some("yes"));
        assert!(!env.contains_key("9BAD"));

        // Verify curated RAGE [untested] overrides compose on top of preset and clear when returned to default.
        let ini_path = td.join("settings.ini");

        cfg.graphics_preset = "default_lod".to_string();
        cfg.rage_lod_scale = "0.5".to_string();
        cfg.rage_bvh_quality = "medium".to_string();
        cfg.rage_vrs_enabled = "on".to_string();
        sync_settings_ini(&cfg, &paths, &hw, Some(&ini_path)).unwrap();
        let text = fs::read_to_string(&ini_path).unwrap();
        assert!(text.contains("adaptive_city_cull = balanced"), "missing adaptive_city_cull:\n{text}");
        assert!(text.contains("rt_denoise = strong"), "missing rt_denoise:\n{text}");
        assert!(!env.contains_key("LEONI_RT_DENOISE"));
        assert!(!env.contains_key("LARP_RT_DENOISE"));
        let mut bad_rtd = cfg.clone();
        bad_rtd.rt_denoise = "invalid".to_string();
        assert_eq!(bad_rtd.normalize(&paths).rt_denoise, "off");
        assert!(text.contains("lod_scale = 0.5"), "override must beat preset:\n{text}");
        assert!(text.contains("bvh_quality = medium"), "missing bvh_quality:\n{text}");
        assert!(text.contains("vrs_enabled = on"), "missing vrs_enabled:\n{text}");

        // Resetting back to default removes stale RAGE override keys cleanly.
        cfg.graphics_preset = "default".to_string();
        cfg.rage_lod_scale = "default".to_string();
        cfg.rage_bvh_quality = "default".to_string();
        cfg.rage_vrs_enabled = "default".to_string();
        sync_settings_ini(&cfg, &paths, &hw, Some(&ini_path)).unwrap();
        let clean = fs::read_to_string(&ini_path).unwrap();
        assert!(!clean.contains("bvh_quality ="), "stale key remained:\n{clean}");
        assert!(!clean.contains("vrs_enabled ="), "stale key remained:\n{clean}");

        // Verify PS5 Pro presets are evaluated and apply ps5-pro console cleanly.
        let presets = evaluate_presets_for_hardware(&hw);
        assert!(presets.iter().any(|p| p.key == "ps5-pro-1080-sharp" && p.console_tag == "PS5 Pro"));
        assert!(presets.iter().any(|p| p.key == "ps5-pro-1080-fluid-fg" && p.fit == "recommended"));
        let applied = cfg.apply_preset_for("ps5-pro-1080-fluid-fg", &hw, &paths);
        assert_eq!(applied.console, "ps5-pro");
        assert_eq!(applied.resolution, "1920x1080");
        assert_eq!(applied.frame_gen_mode, "anr");

        let _ = fs::remove_dir_all(&td);
    }
}
