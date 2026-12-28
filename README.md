<p align="center">
  <img src="assets/leoni-logo.png" width="96" height="96" alt="PROJECT LEONI v4.0.3">
</p>

<h1 align="center">PROJECT LEONI v4.0.3</h1>

<p align="center">
  Native Windows desktop launcher, Saved Profiles manager, Mod Manager, GitHub Auto-Updater, Adaptive City Cull v2.1, and unified Xbox Series PC compatibility engine.
</p>

<p align="center">
  <a href="#unified-engine-architecture-v401">Engine Architecture</a> ·
  <a href="#adaptive-city-cull-v2">Adaptive City Cull v2</a> ·
  <a href="#desktop-launcher-guide-leoniexe-v401">Launcher Guide</a> ·
  <a href="#hardware-presets--ps5-pro-profiles">PS5 Pro &amp; Presets</a> ·
  <a href="#native-mod-manager-mods-tab">Mod Manager</a> ·
  <a href="#github-releases-check-update--auto-update">Auto-Update</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#troubleshooting--stability-guide">Troubleshooting</a>
</p>

PROJECT LEONI v4.0.3 combines a high-throughput DirectX 12 compatibility runtime (**LEONI Unified Engine v4.0.3**) with a dark minimalist native desktop launcher (`LEONI.exe`, built in Rust + WebView2). On startup, it inspects your GPU vendor, architecture, VRAM capacity, Resizable BAR / SAM state, CPU core/thread topology, system RAM / XMP speed, and monitor refresh rate via Win32 and DXGI APIs, then calibrates runtime routing, preset recommendations, VRAM budgets, and Windows stability checks for your machine.

---

## Table of Contents

1. [Unified Engine Architecture (v4.0.3)](#unified-engine-architecture-v403)
2. [Adaptive City Cull v2](#adaptive-city-cull-v2)
3. [GPU Vendor Capability Matrix](#gpu-vendor-capability-matrix)
4. [System Requirements](#system-requirements)
5. [Quick Start](#quick-start)
6. [Desktop Launcher Guide (`LEONI.exe` v4.0.3)](#desktop-launcher-guide-leoniexe-v403)
7. [Hardware Presets & PS5 Pro Profiles](#hardware-presets--ps5-pro-profiles)
8. [Native Mod Manager (`Mods` Tab)](#native-mod-manager-mods-tab)
9. [GitHub Releases Check Update & Auto-Update](#github-releases-check-update--auto-update)
10. [In-Game Hotkeys & Quick Settings (`F10` / `F9`)](#in-game-hotkeys--quick-settings-f10--f9)
11. [Configuration Files, CLI & Environment Reference](#configuration-files-cli--environment-reference)
12. [Troubleshooting & Stability Guide](#troubleshooting--stability-guide)
13. [Folder Structure](#folder-structure)
14. [Building From Source](#building-from-source)
15. [Credits & Disclaimer](#credits--disclaimer)

---

## Unified Engine Architecture (v4.0.3)

Version 4.0.3 builds on the v4.0.x **Extreme Engine CPU & Memory Overhaul** (`vodka v0.8.1` unified engine base) with a dedicated **Saved Profiles** sidebar tab in `LEONI.exe` (1-click profile save/load/update/delete persisted under `%LOCALAPPDATA%\leoni\profiles\`), **Adaptive City Cull v2.1** (closed-loop 4-mode dense-city LOD/population controller with `draw_scale`-aware baselines, 550 ms Fast-React High-Draw Guard, and Tier 3-4 CPU trims synced live across `LEONI.exe`, `settings.ini`, and in-game `F10`), and an adaptive **F9 Compact Header** layout so badges such as `V4.0.3 PS5 PRO` never truncate, paired with two verified fallback runtimes selectable at any time in the **Engine** tab:

| Runtime | Binary | Shader Replacement Pack | Purpose |
| :--- | :--- | :--- | :--- |
| **LEONI Unified v4.0.3** *(Auto default)* | `bin/leoni-unified.exe` | `bin/shader-replace-unified/` | Primary Fat LTO `x86-64-v3` runtime for AMD Radeon, NVIDIA GeForce, and Intel Arc with the full v4.0.x CPU, memory, RT, Adaptive City Cull v2.1, audio, and overlay stack. |
| **LEONI Fallback v3.7.1** | `bin/leoni-fallback.exe` | `bin/shader-replace-fallback/` | Verified pre-extreme v3.7.1 (`vodka v0.8.1` base) fallback engine for stability troubleshooting or A/B benchmarking. |
| **LEONI Fallback v3.5.9** | `bin/leoni-fallback-359.exe` | `bin/shader-replace-fallback-359/` | Verified v3.5.9 PGO fallback engine with Wave 6 CPU/streaming optimizations and lock-free card memory. |

### Core Engine Engineering Upgrades (v4.0.0 - v4.0.3)

- **Draw, Descriptor & Tablefill Hot-Path Redesign**:
  - Direct `NonNull<Translated>` lookups and `LastBind` + change-detecting `root_dirty` / `transient_bounds` fast paths eliminate redundant descriptor validation and ~2.8 KiB/draw stack `memcpy`/`memset`/`memcmp` work.
  - Batched dynamic view publishes, hoisted `&mut StagedMemo` (expanded to 1,024-set associativity), hoisted `&mut FedTableSrvCache`, sparse-clear `CompactStanding::restore_into`, O(1) `Sent::const_idx` + `Stage::simple_user_data`, and single-TLS `NoteState` with O(1) LIFO pops in `tablefill.rs`.
  - Streamed `View::Placed` textures now hit the `Steady::StaticTexture` fast path (`copy_dst_writes`), cutting `promoted_table_view_slot` CPU time by ~38%.
  - Replaces per-list COM `AddRef`/`Release` churn with `RETIRED_HOST_PIPELINES` epoch retirement and expands `HostList` caches 4x (`256 / 256 / 128`).
  - Adds 64-byte destination-aligned AVX2 write-combining copy peels in `safecopy.rs` and 32-shard recent-entry deduplication in `heapfeed.rs`.
- **Dam-Free Budgeted Texture & Mip Streaming**:
  - Tightens default texture event drain budgets to `1.0 ms` per pass and `2.0 ms` per frame (`48 / 24 / 8` caps), configurable directly in the launcher via `LEONI_TEX_DRAIN_BUDGET_MS` and `LEONI_TEX_DRAIN_FRAME_BUDGET_MS`, preventing streaming hitches during fast city traversal.
  - Adds poolheap tile batching, sparse fast paths, and async heapfeed refills.
- **Race-Free 3-Way Split Lighting**:
  - Uses monotone `PAST_A1` synchronization and full Part A1 per-context global replay onto Part B and Part C workers (`Part A = A1+A2`, `Part B`, `Part C`), fixing lamp-lit water and surface flickering while keeping opt-in 4-way (`LEONI_LIGHTING_SPLIT_4WAY=1`) available.
- **Ray Tracing, VRAM & Shader Optimizations**:
  - Live RT BLAS compaction with LiveSlab ring management and long-session memory leak fixes.
  - Descriptor heap balanced at `196,608` singles / `196,608` staged slots with `tail_hint` fast allocation (zero descriptor exhaustion across multi-hour sessions).
  - Radeon shader FP switches (`LEONI_AMD_GEOM_FAST_FP`, `LEONI_AMD_SAFE_HW_FP`) and RT rehydration fast trace (`LEONI_RT_REHYDRATE_FAST_TRACE`).
  - Improved weapon zoom scope behavior when Frame Generation is active.
- **Adaptive City Cull v2 (Live 4-Mode Closed-Loop Controller)**:
  - Upgraded from a single binary env flag into a 4-mode closed-loop controller (`Off`, `Subtle`, `Balanced`, `Aggressive`) selectable live in-game via **F10 -> World -> Detail -> Adaptive city cull**, in `settings.ini` (`adaptive_city_cull`), or in the launcher **Play** Quick Controls and **Engine** tab. See [Adaptive City Cull v2](#adaptive-city-cull-v2) below for full tier details.
- **Adaptive F9 Compact Header Sizing**:
  - Automatically steps down header typography cleanly on `280 px` Compact overlays so wide console tags such as `V4.0.3 PS5 PRO` render completely without ellipsis (`PS...`).
- **Dedicated Async Audio Pipeline**:
  - Runs Opus decode and DSP convolution on background threads (`LEONI_AUDIO_ASYNC`, default On) with tunable ring buffer lead time (`LEONI_AUDIO_BUFFER_MS`, default 60 ms) and optional Windows MMCSS priority (`LEONI_AUDIO_MMCSS`).

> **Shader Cache Compatibility Note:**
> - **Upgrading from `v4.0.0`, `v4.0.1`, or `v4.0.2`**: Zero shader recompilation required (`v4.0.3` keeps all shaders and pipeline keys identical to `v4.0.0` through `v4.0.2`).
> - **Upgrading from `v3.7.x`**: Your warm pipeline manifests and caches are preserved; only shaders touched by updated replacement DXIL files or changed shader FP flags perform a brief incremental refresh.
> - **Upgrading from `v3.5.9`, `v3.6.0`, or `v3.7.1`**: First launch performs a one-time cache rebuild (or run **Pre-Warm Shaders** from Play). Subsequent launches reuse the warm cache with zero shader misses.

---

## Adaptive City Cull v2

Dense downtown city scenes can push over 8,000 to 11,000 draw calls per frame, bottlenecking the title's own CPU submission thread even when your GPU has headroom. **Adaptive City Cull v2** runs a lock-free closed-loop controller driven by QPC inter-present frame timing (`ema_ms`) and per-frame draw counts (`ema_draws`) with hysteresis and sustained dwell guards so cutscenes and interiors never false-trigger:

- **Zero Effect Outside Dense Cities**: When draw calls or frame times stay healthy (Tier 0), all graphics and population settings automatically restore to your exact preset or `draw_scale`-adjusted console baseline (`o.written()` or `scaled_default`), including **PS5 Pro** baselines and custom `draw_scale` values (such as `60%`).
- **Hitch-Free Tier Stepping & Fast-React Guard**: Smooth 1-tier step-up and step-down transitions with cooldowns, a **550 ms Fast-React High-Draw Guard** when frames spike above `8,500` draws and `32 ms`, and orthogonal population throttling (if you already lowered manual Crowd/Traffic density below `85%`, the adaptive population multiplier stays out of your way).
- **Live Controls Everywhere**: Switch freely between `Off`, `Subtle`, `Balanced`, and `Aggressive` from the launcher (**Play** Quick Controls or **Engine** tab), in `settings.ini` (`[picture] adaptive_city_cull`), or live in-game under **F10 -> World -> Detail -> Adaptive city cull**.

| Mode | Max Tier | Trigger Threshold (Frame Time + Draws) | What It Adjusts in Dense City | Recommended Use |
| :--- | :---: | :--- | :--- | :--- |
| **Off** *(Default)* | 0 | Disabled | Fixed native/preset LOD and population at all times. | Pure visual fidelity or native engine benchmarking. |
| **Subtle** | Tier 2 | `> 31 ms` + `> 5,800` draws | Gentle distant small-object culling (`small_cull` up to `2.0`), slight `grass_lod` (`0.75`) and `lod_scale` (`0.88`). Never trims vehicles, crowd, or RT shadows. | Almost invisible visual change; smooths mild city dips. |
| **Balanced** | Tier 3 | `> 28 ms` + `> 4,800` draws | Progressive `small_cull` (`1.5 -> 3.5`), `grass_lod` (`0.80 -> 0.50`), `lod_scale` (`0.90 -> 0.68`), mild distant vehicle LOD/HD trim, Tier 3 CPU trims (`shadow_long_shadows`, `particle_quality`, `decal_quality`), and light `0.90x -> 0.80x` spawn throttling in heavy downtown traffic. | Best daily-driver balance of FPS stability and visual fidelity. |
| **Aggressive** | Tier 4 | `> 25 ms` + `> 4,200` draws | Faster step-up through Tier 4 (`small_cull` `4.0`, `grass_lod` `0.40`, `lod_scale` `0.58`), Tier 3-4 CPU trims (`shadow_long_shadows`, `shadow_particle_shadows`, `particle_quality`, `decal_quality`, `tree_quality`), disables distant `rt_lod_light_shadows` and `shadow_grass_shadows` under heavy load, and trims downtown spawn density down to `0.60x`. | Maximum 1%/p10 stability in dense downtown or with Frame Generation 2X. |

---

## GPU Vendor Capability Matrix

| GPU Vendor | Upscalers & Frame Generation | Runtime-Gated Hardware Optimizations |
| :--- | :--- | :--- |
| **AMD Radeon (RDNA 2/3/4 & iGPU)** | **FSR 4.1.2** (ML FP16/FP8 on RDNA 2/3/4), **FSR 3.1.6**, **AMD FSR FG (2X)**, **ANR V.B20 (2X to 6X)** | AMD Radeon Anti-Lag 2 (auto-pauses during FG), `LEONI_AMD_GEOM_FAST_FP` & `LEONI_AMD_SAFE_HW_FP`, 13 `[branch] if (hit)` guarded ray-query replacement shaders, spec-valid async compute Enhanced Barriers, 13-SGPR root constant hoisting, Wave64 compute retry, and 4 MiB producer-segregated copy slabs. |
| **NVIDIA GeForce (RTX 20/30/40/50 & GTX)** | **DLSS Super Resolution**, **DLSS Ray Reconstruction**, **DLSS 5 Neural Rendering**, **DLSS FG (2X to 4X)**, **ANR V.B20 (2X to 6X)** | NVIDIA Reflex / Reflex Boost, Streamline sleep policies, **Reflex 2 Frame Warp** (with adjustable degree reach), DLSS preset letters (`A` to `M`), INT8 DLSS SR & FG paths, DLSS FG Unlocker (RTX 20/30/40, safely mutexed with INT8 FG), and Blackwell `-Od` shadow sidecars. |
| **Intel Arc (A / B Series)** | **XeSS 3.0 SR**, **XeSS Frame Generation (2X to 4X)**, **ANR V.B20 (2X to 6X)** | Native XeSS 3.0 upscaling and multi-frame generation with automatic hardware routing. |

---

## System Requirements

- **Operating System**: Windows 10 (21H2+) or Windows 11 (64-bit)
- **Processor**: `x86-64-v3` capable CPU (AVX2, BMI1, BMI2, F16C, FMA); 6C/12T or 8C/16T+ recommended
- **Graphics**: DirectX 12 GPU supporting Enhanced Barriers and Hardware Ray Tracing Tier 1.1 (8 GB VRAM minimum for Series S profiles; 12 GB+ VRAM recommended for Series X and PS5 Pro profiles)
- **Memory**: 16 GB RAM minimum (32 GB RAM recommended for higher DirectStorage staging pools)
- **Storage**: NVMe SSD strongly recommended for DirectStorage asset streaming and warm shader caches

---

## Quick Start

### Option A: Windows Installer (Recommended)

1. Download **`PROJECT-LEONI-v4.0.3-Setup.exe`** from [GitHub Releases](https://github.com/L30N1-STUDIO/PROJECT-LEONI/releases) and run it.
   - If Windows SmartScreen warns about an unsigned binary, click **More info -> Run anyway**.
   - Installs per-user into `%LOCALAPPDATA%\Programs\PROJECT LEONI` (no administrator rights needed), creates the `mods` directory, adds Start Menu / Desktop shortcuts, and preserves saves and configs on upgrades or uninstall.
2. Open **PROJECT LEONI** from the Start Menu or Desktop.
3. Navigate to **System -> Executable & SDK Paths**, click **Browse** on **Title Executable**, and select your legally obtained Xbox Series title executable.
4. Open **Play**, pick any **Recommended** preset (or click **Auto-Optimize PC**), optionally run **Pre-Warm Shaders** once, and click **Play**.

### Option B: Portable Folder

1. Clone or extract the `LEONI` folder onto an SSD (keeping `bin/`, `anr/`, `assets/`, and `mods/` intact) and run `LEONI.exe`.
2. Set **Title Executable** in **System**, save (`Ctrl+S`), and launch from **Play**.

All user saves, shader caches, session logs, and WebView2 profiles live under `%LOCALAPPDATA%\leoni\`, keeping the `LEONI` folder completely portable.

---

## Desktop Launcher Guide (`LEONI.exe` v4.0.3)

`LEONI.exe` v4.0.3 features a Dark Minimalist Obsidian interface (`#090B0E` canvas, `#0C0F14` rail, `#11151C` surface, 1px hairline dividers, `#12D6A0` emerald-cyan focal accents) organized into **8 dedicated sections** plus a global **Command Search (`Ctrl+K`)** palette and collapsible **Runtime Console** dock.

### Launcher Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + K` | Open or close **Command Search** to jump to any of the 168 settings across all tabs (auto-expands accordions and highlights the target row). |
| `Ctrl + S` | Save configuration and sync `leoni-config.json`, `settings.ini`, `menu_style.ini`, and `nr_fg.ini`. |
| `Esc` | Close Command Search modal or collapse the Runtime Console drawer. |
| `Arrow Keys` / `Home` / `End` | Navigate sidebar tabs, segmented controls, and Command Search results. |

### Tab-by-Tab Feature Breakdown

#### 1. `Play`
- **Minimalist Active Profile Hero**: Displays active console profile, resolution, upscaler, RT mode, Frame Gen state, FPS cap, and detected hardware spec line.
- **Primary Actions**: **Play** (toggles to **Stop Runtime** with graceful `WM_CLOSE` cache flush), **Pre-Warm Shaders**, and **Auto-Optimize PC**.
- **Calibrated VRAM Fit Strip**: Estimates base console + PS5 Pro detail + output resolution + upscaler + Frame Gen + RTX feature VRAM usage against usable DXGI budget, displays **Last Run** observed peak VRAM (from `vram-observed.json`), and offers 1-click **Trim to Fit** and **Undo Trim** when tight or over budget.
- **4 Live Quick Controls** (synced 2-way with full settings):
  - **Ray Tracing** (`Full Hardware RT` / `Off`)
  - **Frame Generation** (remembers your preferred generator and toggles On/Off)
  - **Adaptive City Cull** (`Off` / `Subtle` / `Balanced` / `Aggressive`, synced live with `settings.ini` and `F10`)
  - **Performance Overlay** (`F9` HUD On/Off)
- **Hardware Presets**: Filterable across `All`, `Recommended`, `PS5 Pro`, `Series X`, and `Series S`.
- **Automatic Update & Crash Advisories**: Only shown when a newer GitHub release is available or when the previous session ended abnormally (e.g. DXGI device reset with 1-click PC Setup / DRED triage).

#### 2. `Profiles` *(Saved Configuration Profiles)*
- **1-Click Profile Switching**: Save unlimited named configurations (such as *Series X Clean*, *60 FPS Native Test*, or *PS5 Pro Showcase*) under `%LOCALAPPDATA%\leoni\profiles\`, with live active detection (`ACTIVE` badge + sidebar count pill) and automatic specs summaries.
- **Safe Machine Path Preservation**: Loading any profile instantly applies and syncs all display, console, RT, Frame Gen, Adaptive City Cull, engine, audio, and controller settings to `leoni-config.json`, `settings.ini`, `nr_fg.ini`, and `menu_style.ini`, while preserving your machine-local `game_exe`, SDK directories, `mods_dir`, and updater preferences.
- **Inline Update & Safe Delete**: Overwrite any existing profile with current settings in 1 click (`Update`), delete safely with two-click inline confirmation (`Delete -> Confirm`), or click `Open Folder` to inspect/share `.json` profile files.

#### 3. `Display` *(with Reset Display)*
- **Profile & Output**: Console Profile (`Series X`, `Series S`, `PS5 Pro`), Output Resolution (`Auto` plus 11 exact 16:9 / 16:10 / 21:9 sizes from `1280x720` to `3840x2400`), Display Mode (`Borderless` / `Windowed`), Ultrawide Aspect Patch, Frame-Rate Cap (`20`, `30`, `40`, `60`, `90`, `120`, `144`, `240`), Allow Tearing (VRR), V-Sync.
- **Upscaling & Anti-Aliasing**: Upscaler (`Title TAAU`, `AMD FSR`, `NVIDIA DLSS`, `Intel XeSS`), Title Render Scale (`1/1` to `2/3`), Quality Mode (`Native AA` / `Ultra Quality 0.77x` / `Quality 0.67x` / `Balanced 0.58x` / `Performance 0.50x` / `Ultra Performance 0.33x`), FSR Generation (`Auto`, `FSR 4`, `FSR 3.1`), Sharpening (`Off` to `1.0`), Sharpening Filter (`RCAS`, `NIS`, `CAS`), Title TAA (`Default`, `0`, `1`, `2`), Ray Tracing Mode, Graphics Quality Preset (`Console Default`, `Default LOD`, `CPU Boost`, `UQ Smooth`, `UQ Balanced`, `UQ High`, `Low`, `Medium`, `High`, `Ultra`).
- **HDR & Tone Mapping**: HDR10 toggle, Peak Brightness (`400` to `4000` nits), Black Level (`0` to `100`), HDR Brightness (`0` to `100`), HDR HUD Paper White (`80` to `500` nits), SDR Gamma (`0` to `30`).
- **NVIDIA RTX Features** *(automatically gated on non-NVIDIA GPUs)*: DLSS Ray Reconstruction, Neural Rendering (DLSS 5) + Scale, DLSS Model Preset (`A` to `M`), DLSS INT8 Quantization, DLSS Keep Super Resolution.
- **Overlay & Interface**: F9 Performance Overlay mode (`Full`, `Compact`, `Off`), Overlay Size (`75%` to `200%`), Corner anchor, F10 Menu Scale (`75%` to `115%`), Overlay Opacity (`40%` to `100%`), Accent Theme (`LEONI Classic`, `Obsidian`, `Ember`, `Vice`, `Ocean`, `Leonida`, `Paper`), Perf Alerts (`F11`), Hide Pipeline Compile Banner, Skip Intro Logos (`-skipToIIS`), Game Language (14 locales).

#### 4. `World` *(with Reset World)*
- **Camera & World Density**: First-Person View (`F7`), First-Person FOV slider (`70°` to `120°` + Default reset), Draw Distance Scale (`20%` to `150%`), Crowd Density (`0%` to `150%`), Traffic Density (`0%` to `150%`).
- **Post-Processing & Atmosphere**: Motion Blur (mode, limit, scale), Depth of Field, Corner Vignette, Aim & Speed Vignette, Dark Screen Edges, Heat Haze, Rain Fix.
- **Content Entitlements**: Ultimate Edition & Bonus Content Pack (`LEONI_OWNED`).
- **Experimental: RAGE Graphics & RT Overrides** *(collapsible accordion with live active-override badge)*: 28 individual `[untested]` keys that compose cleanly on top of your chosen Graphics Preset and are omitted from `settings.ini` when left on `Default (Preset)`:
  - *Ray Tracing & BVH (5)*: `rt_directional_shadows`, `rt_local_shadows`, `rt_lod_light_shadows`, `rt_dynamic_shadows`, `bvh_quality`.
  - *Shadows (7)*: `directional_shadow_quality`, `local_shadow_quality`, `shadow_soft_shadows`, `shadow_grass_shadows`, `shadow_long_shadows`, `shadow_particle_shadows`, `directional_screen_space_shadow_quality`.
  - *Lighting, Reflections & Water (7)*: `global_illumination_quality`, `lighting_quality`, `reflection_quality`, `mirror_quality`, `volumetrics_quality`, `water_quality`, `water_reflection_ssr`.
  - *Geometry, LOD & Shading (9)*: `lod_scale`, `grass_lod`, `small_cull_threshold`, `tree_quality`, `tessellation`, `particle_quality`, `decal_quality`, `hair_simulation_quality`, `vrs_enabled`.

#### 5. `Frame Gen` *(with Reset Frame Gen)*
- **Frame Generator**: Mode (`Off`, `ANR V.B20`, `AMD FSR`, `DLSS FG`, `XeSS FG`) and Frame Multiplier (`2X` to `6X`, constrained automatically per backend).
- **ANR V.B20 Sub-Settings**: Kernel Path (`Auto`, `Packed fp16`, `DP4A Int8`, `Portable SPIR-V`, `Cooperative Matrix`) and Scene-Cut Protection (`scene_cut=1` in `nr_fg.ini`).
- **NVIDIA Frame Gen** *(RTX-gated)*: DLSS FG Unlocker (RTX 20/30/40) and DLSS INT8 FG (strictly mutually exclusive to prevent NGX double-hooks).
- **Latency & Frame Pacing**: AMD Anti-Lag 2, NVIDIA Reflex (`Default`, `Off`, `On`, `Boost`), Streamline Reflex Sleep, Reflex CPU Sleep Policy, Reflex 2 Frame Warp + Reach (`1.0°` to `4.0°`) + With FG, Even Frame Pacing, Frame Catch-Up.

#### 6. `Engine` *(with Auto-Optimize & Reset Engine)*
- **Runtime & CPU Scheduling**: Runtime Engine selector (`Auto`, `Unified v4.0.3`, `Fallback 3.7.1`, `Fallback 3.5.9`), Adaptive City Cull (`Off`, `Subtle`, `Balanced`, `Aggressive`), Subrender Workers (`Auto`, `5` to `8`), CPU Core Affinity (`Auto`, `Fast`, `Single CCD`, `Primary`, `Title`, `Unrestricted`), Deferred Command Lists (`Auto`, `0`, `1`), Submit Ahead, Async Command List Close, Deferred Close Folding, Process Priority.
- **Memory, Textures & DirectStorage**: Texture Detail (`Full`, `-1 Level`, `-2 Levels`), Texture Mip Bias (`Auto`, `-2.0` to `+1.0`), Kept Mips Cache (`MB`), Streaming Budget (`--stream-budget`), Card VRAM Budget Override (`--card-budget`), DirectStorage Staging Pool (`32` to `1024 MB`), DirectStorage RAM Cache (`0` to `64 GB`), DirectStorage Zlib Store, DirectStorage Workers (`0` to `16`), Texture Drain Pass Budget (`LEONI_TEX_DRAIN_BUDGET_MS`), Texture Drain Frame Budget (`LEONI_TEX_DRAIN_FRAME_BUDGET_MS`).
- **Audio Engine**: Async Audio Decode & DSP (`LEONI_AUDIO_ASYNC`), Audio Lead Buffer (`LEONI_AUDIO_BUFFER_MS`), Audio MMCSS Priority, Audio Thread Lock.
- **Controller & DualSense**: Controls Mode (`Auto`, `Mouse & KB`, `Gamepad Only`), Left/Right Stick Sensitivity (`25%` to `200%`) & Curve (`Linear`, `Quadratic`), DualSense Backend (`Auto`, `Native HID`, `SDL`), Adaptive Triggers + Strength, Haptics, Lightbar color.
- **Advanced Pipeline & Driver Internals** *(collapsible accordion)*: AMD Geometry Fast FP, AMD Safe HW FP, RT Rehydrate Fast Trace, Offline Pre-Warm Mode (`Full`, `Balanced`, `Fast`), Async Compute Queue, Lazy Pipeline Compilation, Pipeline Wait Budget (`0` to `50 ms`), Keep Drawn Pipelines, Keep World Load Pipelines, Sync Wait Spin (`0` to `200 us`), Copy Memoization, Texture Address Cache, Dedicated Present Queue, Release Held Resources, Descriptor View Mirror, Scoped Resource Barriers, Batched Texture Detiling, Residency Priority, Adaptive Mip Limits, Copy Slab Reuse, Split Lighting Pass, Phase 11 Split, Instance List Guard, Ping-Pong Buffer Exchange, Weather Fix, Disable Native Mods, GPU Crash Diagnostics (`DRED`).

#### 7. `Mods`
See [Native Mod Manager (`Mods` Tab)](#native-mod-manager-mods-tab) below.

#### 8. `System` *(with Reset System)*
- **Detected Hardware**: Live 2x2 readout of GPU + VRAM tier, CPU cores/threads, System RAM + display mode/Hz, and active runtime + Windows GPU preference.
- **Software Updates (GitHub)**: Live release status, **Check for Updates**, **Download & Install**, **GitHub Releases** shortcut, **Check for Updates on Startup**, **Auto-Install Updates**, and editable **GitHub Repository** slug.
- **Executable & SDK Paths**: File/folder pickers for Title Executable, ANR V.B20, AMD FidelityFX SDK, NVIDIA DLSS SDK, and Intel XeSS SDK.
- **Custom Environment Overrides** *(collapsible accordion with active count badge)*: Multiline `KEY=VALUE` editor (`#` comments ignored, applied last so overrides always win) plus legacy semicolon-separated `extra_switches`.
- **Environment Verification**: Live checks for active runtime binary, bundled fallbacks, title executable, DXR shader replacement count, D3D12 Agility SDK, FSR/DLSS/XeSS SDKs, ANR runtime, and warm shader cache state.
- **Windows PC Setup**: Diagnostic table with 1-click fixes for Windows MPO, AMD ULPS, TDR 60s timeout, Resizable BAR / SAM, Virtual Memory (Pagefile), RAM XMP speed, and Windows GPU High Performance preference.
- **Launch Command Preview**: Exact live command line and environment variables with 1-click **Copy Command**.

---

## Hardware Presets & PS5 Pro Profiles

PROJECT LEONI evaluates your GPU tier (`Handheld <=6 GB`, `Entry 8 GB`, `Mid 10-12 GB`, `High 16 GB`, `Flagship 20 GB+`), CPU cores, and native monitor resolution to rank presets as **Recommended**, **Good Fit**, or **Heavy**:

| Category | Preset | Target | Scaling / Upscaler | Frame Gen | Recommended Hardware |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Auto** | `Recommended for This PC` | Auto | Auto-calibrated per vendor | Auto | Any supported PC |
| **PS5 Pro** | `PS5 Pro 1080p Ultra Quality` | `1920x1080` | `0.77x` FSR 4 / DLSS / XeSS | Off | 12 GB+ / 16 GB VRAM |
| **PS5 Pro** | `PS5 Pro 1080p Fluid + FG 2X` | `1920x1080` | `0.77x` FSR 4 / DLSS / XeSS | ANR 2X / DLSS FG 2X | 12 GB+ / 16 GB VRAM, 120 Hz+ |
| **PS5 Pro** | `PS5 Pro 1440p QHD Quality` | `2560x1440` | `0.67x` FSR 4 / DLSS / XeSS | Off | 16 GB+ VRAM |
| **PS5 Pro** | `PS5 Pro 1440p Fluid + FG 2X` | `2560x1440` | `0.67x` FSR 4 / DLSS / XeSS | ANR 2X / DLSS FG 2X | 16 GB+ / Flagship VRAM |
| **PS5 Pro** | `PS5 Pro 4K UHD + FG 2X` | `3840x2160` | `0.58x` FSR 4 / DLSS / XeSS | ANR 2X / DLSS FG 2X | 16 GB+ / Flagship VRAM |
| **Series X** | `1080p Sharp Balanced` | `1920x1080` | `0.77x` Ultra Quality | Off | 10-16 GB VRAM |
| **Series X** | `1080p Fluid 60+ FPS` | `1920x1080` | `0.77x` Ultra Quality | 2X FG | 10-16 GB VRAM, 120 Hz+ |
| **Series X** | `1080p Native Pure` | `1920x1080` | `1/1` Native | Off | 12-16 GB+ VRAM |
| **Series X** | `1080p Native AA + ANR 2X / 3X` | `1920x1080` | `1.0x` Native AA | ANR 2X / 3X | 16 GB+ VRAM, 120-165 Hz+ |
| **Series X** | `1440p QHD Quality / Fluid / Native` | `2560x1440` | `0.67x` or `1/1` | Off / 2X FG | 12-20 GB+ VRAM |
| **Series X** | `Ultrawide 3440x1440 Sharp` | `3440x1440` | `0.67x` + 21:9 Patch | Off | 21:9 Display, 12-16 GB+ |
| **Series X** | `4K UHD + Frame Gen 2X` | `3840x2160` | `0.58x` Balanced | 2X FG | Flagship 16-24 GB VRAM |
| **Series S** | `1080p Friendly (8 GB VRAM)` | `1920x1080` | `0.67x` Quality, `-1` Tex | Off | 8 GB VRAM / 6C CPUs |
| **Series S** | `720p Handheld / iGPU Smooth` | `1280x720` | `0.67x` Quality, `-2` Tex | Off | Handheld / <=6 GB VRAM |

---

## Native Mod Manager (`Mods` Tab)

PROJECT LEONI v4.0.0 natively loads `.dll` and `.asi` plugins before the title starts (`apps/larp/src/mods.rs`), and the launcher **Mods** tab lets you manage them without manual file juggling:

- **Search Order**: Scans your configured **Mods Directory** (`LEONI_MODS_DIR`, defaulting to `<install>\mods`) first, then `bin\mods` beside the engine executable (duplicate filenames in `bin\mods` are skipped cleanly).
- **Installing Mods**: Click **Add Mod** to select one or more `.dll`, `.asi`, or `.zip` files. For `.zip` archives, the launcher safely extracts `.dll` and `.asi` binaries along with companion `.ini`, `.json`, `.toml`, and `.cfg` configuration files into your mods directory.
- **ViceHook ASI Host Support**: If `ViceHook.dll` is present and enabled in a mods folder, the launcher badges it `ASI HOST` and the engine leaves sibling `.asi` files for ViceHook to load once initialized (falling back to direct loading only if the host fails).
- **Lossless Per-Mod Toggle**: Turning a mod's switch off renames `MyMod.asi` to `MyMod.asi.disabled` (or `.dll.disabled`), preventing both the engine and ViceHook from loading it without deleting any files or companion `.ini` settings.
- **Master Kill Switch**: Toggle **Enable Native Mods** off to pass `LEONI_NO_MODS=1` and boot a clean vanilla session for troubleshooting.
- **Safe Removal**: Clicking **Remove** arms a 3-second `Confirm?` prompt before deleting the plugin file from disk.

---

## GitHub Releases Check Update & Auto-Update

The built-in updater (`native/src/updater.rs`) integrates with GitHub Releases on `L30N1-STUDIO/PROJECT-LEONI`:

1. **Background Check on Startup** (`auto_check_updates`, enabled by default): Queries `https://api.github.com/repos/L30N1-STUDIO/PROJECT-LEONI/releases/latest` over Windows TLS 1.2/1.3 using strict SemVer comparison (`v4.0.3` vs latest published tag).
2. **Play Banner & Dock Notification**: When a newer version is published, a compact banner appears at the top of **Play** (and a shortcut appears in the sidebar dock) with **Update Now**, **Release Notes**, and **Dismiss**.
3. **1-Click or Automatic Unattended Upgrade**:
   - Downloads the official `PROJECT-LEONI-v*-Setup.exe` asset strictly from `github.com` / `githubusercontent.com` into `%TEMP%\PROJECT-LEONI-Updates\`.
   - Verifies non-zero file integrity and exact byte size against GitHub API metadata before executing.
   - Blocks updates while the game or shader pre-warm is running so active gameplay is never interrupted.
   - Launches Inno Setup in unattended mode (`/SILENT /CLOSEAPPLICATIONS /RESTARTAPPLICATIONS /NORESTART /DIR="<current install>"`) and exits `LEONI.exe` cleanly so files replace without locks and the updated launcher relaunches automatically.
   - Toggle **Auto-Install Updates** in **System -> Software Updates (GitHub)** if you want startup checks to download and apply new releases automatically.

---

## In-Game Hotkeys & Quick Settings (`F10` / `F9`)

| Hotkey | Function |
| :--- | :--- |
| **F10** *(or Gamepad View + Menu)* | Toggle the right-docked **PROJECT LEONI Quick Settings** drawer (`Display`, `Upscale`, `World`, `Controls`, `System`) with live Mouse, Keyboard, and Gamepad navigation. |
| **F9** | Toggle the modern **PROJECT LEONI Performance Overlay** (`V4.0.3 PS5 PRO` / `XSX` / `XSS` with adaptive non-truncating Compact header, FPS, frame time, `1% / 0.1% / Longest` lows, dynamic Limiter advisor, VRAM pool bar, CPU & Free RAM telemetry, and 3-channel sparklines). |
| **F11** | Dismiss or re-show live Performance Alerts. |
| **F7** | Toggle First-Person camera view on foot and in vehicles. |
| **F6** | Manually toggle mouse cursor unlock during gamepad play. |
| **Alt + Enter** | Toggle Borderless Fullscreen and Windowed mode. |

---

## Configuration Files, CLI & Environment Reference

### Configuration Sync Architecture

Saving (`Ctrl+S`) or launching automatically syncs all runtime files while keeping every `F10` option editable in-game:

| File | Location | Owned Settings |
| :--- | :--- | :--- |
| `leoni-config.json` | `<LEONI>\leoni-config.json` | Master launcher configuration (174 schema fields, preserved across upgrades; gitignored). |
| `settings.ini` | `%LOCALAPPDATA%\leoni\data\7952987A\settings.ini` | `[picture]` display/upscaler/FG/HDR/camera/world/stick/`adaptive_city_cull` keys + `[untested]` preset and 28 curated RAGE overrides. |
| `menu_style.ini` | `%LOCALAPPDATA%\leoni\data\7952987A\menu_style.ini` | Console target, display/tearing, F9/F10 overlay styling, ANR backend, pipeline wait/keep flags, copy memo, audio lock, and input mode. |
| `nr_fg.ini` | `<anr_dir>\nr_fg.ini` | ANR V.B20 compute kernel path (`packed`, `dp4a`, `portable`, `coopmat`, `auto`) and `scene_cut`. |
| `vram-observed.json` | `%LOCALAPPDATA%\leoni\data\7952987A\vram-observed.json` | Validated real-session peak/median VRAM telemetry displayed in the launcher VRAM Fit bar. |
| `leoni-play-*.log` | `%LOCALAPPDATA%\leoni\logs\` | Rolling 10 most recent runtime session logs (used by automatic crash triage). |

### Launcher CLI Flags

```powershell
LEONI.exe                              # Open native desktop launcher
LEONI.exe --launch <preset-key>        # Sync config, apply preset, and launch directly
LEONI.exe --preview-server <port>      # Serve launcher UI locally on 127.0.0.1:<port>
LEONI.exe --preview-server <p> --dry-run # Local UI preview without spawning runtime or installers
LEONI.exe --help                       # Print CLI usage
```

### Selected v4.0.x Environment Variables

All `LEONI_*` variables are aliased to `LARP_*` at engine startup and can also be overridden in **System -> Custom Environment Overrides**:

| Variable | Values | Effect |
| :--- | :--- | :--- |
| `LEONI_ADAPTIVE_CITY_CULL` | `off` / `0` *(default)*, `subtle`, `balanced` / `1`, `aggressive` | Startup override for Adaptive City Cull v2 (also saved as `adaptive_city_cull` in `settings.ini` and live-editable in `F10 -> World -> Detail`). |
| `LEONI_TEX_DRAIN_BUDGET_MS` | `auto` (`1.0`), `0` (unbounded), `0.5`..`4.0` | Per-pass CPU time budget for texture event drains. |
| `LEONI_TEX_DRAIN_FRAME_BUDGET_MS` | `auto` (`2.0`), `0` (unbounded), `1.0`..`8.0` | Cumulative per-frame CPU cap for texture event drains. |
| `LEONI_AMD_GEOM_FAST_FP` | `auto` (`1`), `1`, `0` | Fast floating-point math on non-lighting geometry stages on AMD Radeon. |
| `LEONI_AMD_SAFE_HW_FP` | `auto` (`1`), `1`, `0` | Keeps safe hardware FP intrinsics enabled on AMD Radeon shaders. |
| `LEONI_RT_REHYDRATE_FAST_TRACE` | `auto`, `1`, `0` | Uses fast-trace flags during RT acceleration structure rehydration. |
| `LEONI_AUDIO_ASYNC` | `auto` (`1`), `1`, `0` | Runs Opus audio decoding and DSP convolution on dedicated worker threads. |
| `LEONI_AUDIO_BUFFER_MS` | `60`..`500` | Audio ring buffer lead time in milliseconds. |
| `LEONI_MODS_DIR` | `<path>` | Primary directory scanned for `.dll` and `.asi` native mods before `bin\mods`. |
| `LEONI_NO_MODS` | `0` *(default)* / `1` | Disables all native `.dll` and `.asi` mod loading for clean vanilla runs. |
| `LEONI_SUBMIT_AHEAD` | `0` / `1` | Overlaps next-frame command recording with GPU execution. |
| `LEONI_ASYNC_CLOSE` | `0` / `1` | Offloads D3D12 command-list closing onto background worker threads. |
| `LEONI_LIGHTING_SPLIT` | `1` *(default)* / `0` | Enables race-free 3-way split lighting (turn off if testing lighting regressions). |
| `LEONI_D3D12_DRED` | `0` / `1` | Enables D3D12 Device Removed Extended Data breadcrumbs for GPU crash triage. |

---

## Troubleshooting & Stability Guide

- **GPU Driver Reset (`0x887A0005` / `0x887A0006` / `0x887A0007`)**:
  - Open **System -> Windows PC Setup** and apply the 1-click fixes for **Windows MPO (Disable)**, **AMD ULPS (Disable)**, and **TDR 60s Timeout** (or double-click `fix_tdr_60s.reg` as Administrator), then reboot.
  - Enable **GPU Crash Diagnostics (DRED)** in **Engine -> Advanced** to capture detailed GPU breadcrumbs in the session log.
- **VRAM Tight / Soft Distant Textures**:
  - Click **Trim to Fit** inside the **VRAM Fit** bar on **Play** (reversible via **Undo Trim**), or lower **Texture Detail** to `-1 Level` in **Engine**.
- **Mod Conflict or Startup Crash After Adding a Plugin**:
  - Open **Mods**, toggle **Enable Native Mods** off to confirm the base runtime boots cleanly, then toggle individual `.dll`/`.asi` plugins back on one by one.
- **A/B Stability Comparison**:
  - Switch **Runtime Engine** in **Engine** to **Fallback 3.7.1** or **Fallback 3.5.9** without losing your settings or saves.
- **Restoring Defaults**:
  - Use the per-tab **Reset** button (`Reset Display`, `Reset World`, `Reset Frame Gen`, `Reset Engine`, `Reset System`) to reset a single category without wiping your other preferences.

---

## Folder Structure

```text
LEONI/
├── LEONI.exe                         # Native Rust + WebView2 desktop launcher (v4.0.3)
├── README.md                         # Project documentation (this file)
├── RELEASE_NOTES_v4.0.3.md           # v4.0.3 changelog (Saved Profiles sidebar tab)
├── RELEASE_NOTES_v4.0.2.md           # v4.0.2 changelog (Adaptive City Cull v2.1 & Fallback v3.7.1)
├── RELEASE_NOTES_v4.0.1.md           # v4.0.1 changelog (Adaptive City Cull v2 & F9 fix)
├── RELEASE_NOTES_v4.0.0.md           # v4.0.0 changelog since v3.7.1 & SHA-256 checksums
├── LICENSE.txt                       # License notice
├── fix_tdr_60s.reg                   # Optional 60s Windows TDR timeout registry tweak
├── leoni-config.example.json         # Clean default configuration template
├── mods/                             # Default native .dll / .asi mods folder (LEONI_MODS_DIR)
├── assets/                           # PROJECT LEONI emblem & icons (SVG, PNG, ICO)
├── installer/
│   └── leoni-setup.iss               # Inno Setup 6 single-file installer script (v4.0.3)
├── anr/                              # ANR V.B20 neural frame generation runtime & programs
├── bin/
│   ├── leoni-unified.exe             # LEONI Unified v4.0.3 engine (Auto default: all GPUs)
│   ├── leoni-fallback.exe            # LEONI Fallback v3.7.1 engine (pre-extreme v0.8.1 base)
│   ├── leoni-fallback-359.exe        # LEONI Fallback v3.5.9 PGO engine
│   ├── shader-replace-unified/       # DXIL replacement pack (Unified v4.0.3)
│   ├── shader-replace-fallback/      # DXIL replacements (Fallback v3.7.1)
│   ├── shader-replace-fallback-359/  # DXIL replacements (Fallback v3.5.9)
│   ├── D3D12/                        # DirectX 12 Agility SDK
│   ├── fsr/                          # AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG)
│   ├── dlss/                         # NVIDIA DLSS SDK (SR / RR / FG)
│   └── controls.ini                  # Default keyboard & mouse reference bindings
└── native/                           # Rust source code for LEONI.exe
    ├── Cargo.toml
    ├── build.rs
    ├── src/
    │   ├── main.rs                   # Window, dark titlebar, WebView2 IPC & CLI entry
    │   ├── core.rs                   # LeoniConfig (174 fields), presets, VRAM fit, INI/env sync
    │   ├── hardware.rs               # DXGI/Win32 GPU, CPU, RAM/XMP & PC Setup diagnostics
    │   ├── mods.rs                   # Native .dll/.asi/.zip Mod Manager & ViceHook detector
    │   ├── updater.rs                # GitHub Releases SemVer checker & unattended updater
    │   ├── preview.rs                # RPC dispatcher & local HTTP preview server
    │   └── runner.rs                 # Process manager, Job Object cleanup & log streaming
    └── ui/                           # Embedded Dark Minimalist frontend (HTML, CSS, JS, fonts)
```

---

## Building From Source

Requires Rust (2024 edition) and the MSVC Windows toolchain:

```powershell
# Run full launcher unit test suite (31 tests)
cargo test --manifest-path native/Cargo.toml

# Build optimized release launcher binary
cargo build --release --manifest-path native/Cargo.toml
Copy-Item native/target/release/leoni-launcher.exe LEONI.exe -Force
```

To package `PROJECT-LEONI-v4.0.3-Setup.exe` with **Inno Setup 6**:

```powershell
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" installer\leoni-setup.iss
```

---

## Credits & Disclaimer

### Credits
- **LEONI Unified Engine (`bin/leoni-unified.exe`)**: Unified Xbox Series PC runtime built on the upstream `skuza-oss/vodka` (`v0.8.1`) compatibility engine, extended with PROJECT LEONI v4.0.0 extreme CPU draw/descriptor/tablefill optimizations, live RT BLAS compaction, race-free 3-way split lighting, Fat LTO, runtime-gated AMD/NVIDIA/Intel optimizations, modern F9 HUD, right-docked F10 Quick Settings, and async Opus/DSP audio.
- **Bundled Fallbacks (`bin/leoni-fallback.exe` v3.7.1 & `bin/leoni-fallback-359.exe` v3.5.9)**: Verified fallback runtimes selectable in the **Engine** tab for stability or A/B comparison.
- **ANR V.B20 (`anr/`)**: Neural frame generation runtime powering multi-frame interpolation (2X to 6X).
- **DirectX 12 Agility SDK, AMD FidelityFX SDK, NVIDIA DLSS SDK, and Intel XeSS SDK**: Hardware rendering, upscaling, and frame generation backends.

### Disclaimer
This repository contains only the compatibility launcher, runtime configuration tools, and packaging scripts. No copyrighted game binaries or assets are included or distributed.
