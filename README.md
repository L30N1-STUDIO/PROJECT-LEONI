<p align="center">
  <img src="assets/leoni-logo.png" width="96" height="96" alt="PROJECT LEONI v4.0.0">
</p>

<h1 align="center">PROJECT LEONI v4.0.0</h1>

<p align="center">
  Native Windows desktop launcher and unified Xbox Series compatibility engine for PC.
</p>

PROJECT LEONI v4.0.0 detects your GPU vendor, architecture, VRAM tier, Resizable BAR / SAM status, CPU topology, RAM / XMP speed, and display refresh rate on startup, then configures the Unified Engine, hardware presets (including **PS5 Pro**), native mods, and GitHub auto-updates for your PC.

## Unified Engine Architecture (v4.0.0)

Version 4.0.0 introduces a major **Extreme CPU & Memory Overhaul** in **LEONI Unified Engine v4.0.0**, a ground-up Dark Minimalist redesign of `LEONI.exe` with 168 configurable settings, **5 dedicated PS5 Pro presets**, a built-in **Native Mod Manager**, and **GitHub Releases Check Update & Auto-Update**, alongside two verified fallback runtimes selectable in the **Engine** tab:

- **LEONI Unified v4.0.0 (`bin/leoni-unified.exe`)**: Primary unified engine combining upstream `vodka v0.8.1` with LEONI's v4.0.0 CPU draw/descriptor/tablefill overhaul (`NonNull<Translated>`, `LastBind` + change-detecting `root_dirty`/`transient_bounds`, batched view publishes, hoisted `StagedMemo` & `FedTableSrvCache`, `Steady::StaticTexture` fast path for streamed `View::Placed` textures, `RETIRED_HOST_PIPELINES` epoch retirement, 4x `HostList` caches, 64B-aligned AVX2 WC peel in `safecopy.rs`, 32-shard `heapfeed.rs` dedup, `1.0 ms / 2.0 ms` texture event drain budgets), live RT BLAS compaction, race-free 3-way split lighting, opt-in Adaptive City Cull (`LEONI_ADAPTIVE_CITY_CULL`), RDNA 2 shader FP flags, async Opus/DSP audio controls, modern F9 telemetry HUD (`V4.0.0`), and right-docked F10 Quick Settings drawer. Uses `bin/shader-replace-unified/`.
- **LEONI Fallback v3.6.0 (`bin/leoni-fallback.exe`)**: Verified v3.6.0 unified PGO fallback engine for stability or A/B comparison. Uses `bin/shader-replace-fallback/`.
- **LEONI Fallback v3.5.9 (`bin/leoni-fallback-359.exe`)**: Verified v3.5.9 unified PGO fallback engine with Wave 6 CPU/streaming optimizations and lock-free card memory. Uses `bin/shader-replace-fallback-359/`.

`Auto` mode selects `LEONI Unified v4.0.0` on AMD Radeon, NVIDIA GeForce, and Intel Arc.

> **Shader Cache Note (v4.0.0):** Upgrading from `v3.7.x` preserves your existing warm pipeline manifests and caches, with only a short incremental refresh for updated replacement shaders or changed shader FP flags. Upgrading from `v3.5.9` or `v3.6.0` rebuilds the shader cache once automatically on first launch (or use **Pre-Warm Shaders** in the launcher).

| GPU Vendor | Upscaler & Frame Gen | Runtime-Gated Capabilities |
| :--- | :--- | :--- |
| **AMD Radeon (RDNA 2/3/4 & iGPU)** | FSR 4.1.2 (FP16/FP8) / 3.1.6, FSR FG (2X), ANR V.B20 (2X to 6X) | AMD Radeon Anti-Lag 2, geometry fast FP & safe HW FP shader flags (`LEONI_AMD_GEOM_FAST_FP`, `LEONI_AMD_SAFE_HW_FP`), 13 `[branch] if (hit)` guarded ray-query replacement shaders, spec-valid async compute Enhanced Barriers, 13-SGPR root constant hoisting, Wave64 compute retry, and 4 MiB producer-segregated copy slabs. |
| **NVIDIA GeForce (RTX / GTX)** | DLSS SR & RR, DLSS 5 Neural Rendering, DLSS FG (2X to 4X), ANR V.B20 (2X to 6X) | Reflex / Reflex 2 Frame Warp, Streamline / NGX integration, DLSS model presets and INT8 acceleration (RTX 20/30), adaptive command-list deferral, and Blackwell `-Od` shadow sidecars. |
| **Intel Arc** | XeSS 3.0 SR, XeFG (2X to 4X), ANR V.B20 (2X to 6X) | Native XeSS 3.0 upscaling and multi-frame generation with automatic hardware detection. |

### Key v4.0.0 Highlights (Since v3.7.1)
- **Extreme Engine CPU & Memory Overhaul**: Cuts host CPU and driver overhead across draw recording, descriptor translation, tablefill, safecopy, heapfeed, and texture drains while keeping native fixed LOD intact (Adaptive City Cull is now opt-in).
- **Dark Minimalist Desktop Launcher (`LEONI.exe` v4.0.0)**: Ground-up Obsidian matte UI with 1px hairline setting rows, classic LEONI emblem & emerald-cyan focal accent, **4 live Quick Controls** on Play, **Command Search (`Ctrl+K`)** across all tabs, per-section **Reset** buttons, **28 curated RAGE `[untested]` Graphics & RT overrides**, and **Custom Environment Overrides**.
- **5 Dedicated PS5 Pro Presets**: New `PS5 Pro` filter on Play covering `1080p Ultra Quality`, `1080p Fluid + FG 2X`, `1440p QHD Quality`, `1440p Fluid + FG 2X`, and `4K UHD + FG 2X` with VRAM tier checks and automatic RTX Ray Reconstruction + Reflex Boost support.
- **Native Mod Manager (`Mods` Tab)**: Install `.dll`, `.asi`, or `.zip` plugin bundles into `LEONI\mods` (`LEONI_MODS_DIR`), toggle individual mods on/off non-destructively (`.disabled`), detect `ViceHook.dll` ASI hosts and companion config files, or pause all mods with a 1-click master switch (`LEONI_NO_MODS`).
- **GitHub Releases Check Update & Auto-Update**: Checks `L30N1-STUDIO/PROJECT-LEONI` Releases on startup or on demand, displays release notes, and supports 1-click or automatic unattended installer updates that preserve your saves, caches, and `leoni-config.json`.

See [RELEASE_NOTES_v4.0.0.md](RELEASE_NOTES_v4.0.0.md) for the complete changelog since `v3.7.1` and SHA-256 verification checksums.

## System Requirements
- **OS**: Windows 10 or Windows 11 (64-bit)
- **CPU**: `x86-64-v3` capable processor (AVX2, BMI2, FMA)
- **GPU**: DirectX 12 GPU with Enhanced Barriers and Hardware Ray Tracing Tier 1.1 support

## Device-Aware Preset Recommendations & Auto-Optimization

On launch (and whenever you click **Auto-Optimize PC**), PROJECT LEONI classifies your hardware via Win32 / DXGI APIs into 5 tiers:

- **Handheld / iGPU (`<= 6 GB` VRAM)**: Prioritizes the Series S 720p Smooth profile (`-2` texture levels, 4 GB stream budget) for handheld PCs and integrated graphics.
- **Entry (`8 GB` VRAM)**: Prioritizes Series S 1080p Friendly (`-1` texture level, 5.5 GB stream budget) and flags 1440p/4K/PS5 Pro profiles as Heavy.
- **Mid-Range (`10 to 12 GB` VRAM)**: Prioritizes 1080p Sharp Balanced, 1080p Fluid 60+ FPS, PS5 Pro 1080p (12 GB+), or 1440p QHD Quality matching your monitor.
- **High-End (`16 GB` VRAM)**: Prioritizes uncapped PS5 Pro & Series X 1080p/1440p profiles with full textures and high-refresh Frame Generation.
- **Flagship (`20 GB+` VRAM)**: Unlocks top-ranked recommendations for 1440p Native Pure and PS5 Pro / Series X 4K UHD + Frame Gen 2X on matching displays.

Every launch profile in the **Play** tab adapts its upscaler and Frame Gen tags to your GPU (**DLSS** on RTX, **FSR 4** on AMD RDNA 2/3/4 FP16/FP8, **FSR 3.1** on older AMD/GTX, **XeSS 3.0** on Intel Arc), ranks the best-fitting presets at the top with **Recommended** / **Heavy** badges, displays a live **VRAM Fit** bar with 1-click **Trim to Fit**, and registers `LEONI.exe` and `leoni-unified.exe` for Windows High Performance GPU preference (`GpuPreference=2`).

## Quick Start

### Option A: One-Click Windows Installer (Recommended)

1. Download `PROJECT-LEONI-v4.0.0-Setup.exe` from the Releases page and run it.
   - If Windows SmartScreen warns about an unsigned binary, click **More info -> Run anyway**.
   - Installs per-user into `%LOCALAPPDATA%\Programs\PROJECT LEONI` (no administrator rights required) with Start Menu / Desktop shortcuts, a pre-created `mods` folder, and a clean Windows uninstaller that keeps your saves intact.
2. Launch **PROJECT LEONI** from the Start Menu or Desktop shortcut.
3. Open the **System** tab, click **Browse** for **Title Executable**, and select your own legally obtained Xbox Series build executable.
4. Return to **Play**, pick any **Recommended** profile (or click **Auto-Optimize PC**), optionally run **Pre-Warm Shaders** once, then click **Play**.

### Option B: Portable Folder

1. Clone or extract the **LEONI** folder anywhere on an SSD (keep the folder structure intact) and double-click `LEONI.exe`.
2. Follow steps 3 and 4 above.

All user saves, shader caches, logs, and WebView2 state are stored under `%LOCALAPPDATA%\leoni\` so the `LEONI` folder stays portable.

## In-Game Hotkeys & Quick Settings (F10)

- **F10** (or **View + Menu** on gamepad): Open the **PROJECT LEONI Quick Settings** panel.
  - **Right-Docked Quick-Access Drawer**: Docks along the right ~38% of the screen in the LEONI Dusk Obsidian theme, leaving the left/center viewport and top-left **F9** HUD unobstructed so graphics, upscaler, FOV, and frame-generation tweaks are visible live.
  - **5 Focused Tabs**: `Display`, `Upscale` (including ANR up to 6x and AMD Anti-Lag 2), `World`, `Controls` (including live Keyboard & Mouse key rebinding plus stick sensitivity and curve tuning), and `System` (F9 overlay theme/scale/opacity tuning, memory budgets, and profile tools).
  - **Full Input Parity**: Instant toggles, inline slider bars, and `< >` steppers supporting Mouse, Keyboard, and Gamepad with automatic cursor hiding when navigating by controller.
- **F9**: Toggle the modern PROJECT LEONI performance overlay (`V4.0.0 PS5 PRO` / `V4.0.0 XSX` / `V4.0.0 XSS` with FPS, frame time, 1% / 0.1% lows, Longest, Limiter advisor, VRAM pools, CPU load, Free RAM, and live multi-channel sparklines).
- **F11**: Dismiss or re-show live Auto Perf Alerts.
- **F7**: Toggle first-person camera view.
- **Alt+Enter**: Switch between borderless fullscreen and windowed mode.

## Optional: GPU Hang Prevention (TDR 60s)

If Windows resets the GPU driver during heavy first-time shader compilation, run the 1-click **Windows PC Setup** fix in the **System** tab (or double-click `fix_tdr_60s.reg` as Administrator) and reboot to extend the Windows TDR timeout to 60 seconds.

## Folder Structure

```text
LEONI/
├── LEONI.exe                         # Native Rust + WebView2 desktop launcher (v4.0.0)
├── RELEASE_NOTES_v4.0.0.md           # Changelog since v3.7.1 & SHA-256 checksums
├── fix_tdr_60s.reg                   # Optional 60s Windows TDR timeout tweak
├── leoni-config.example.json         # Clean default configuration template
├── mods/                             # User-installed .dll and .asi native mods (LEONI_MODS_DIR)
├── assets/                           # PROJECT LEONI emblem & icons (SVG, PNG, ICO)
├── installer/                        # Inno Setup 6 installer script (leoni-setup.iss)
├── anr/                              # ANR V.B20 neural frame generation runtime
├── bin/
│   ├── leoni-unified.exe             # LEONI Unified v4.0.0 engine (Auto default: all GPUs)
│   ├── leoni-fallback.exe            # LEONI Fallback v3.6.0 PGO engine (Engine tab)
│   ├── leoni-fallback-359.exe        # LEONI Fallback v3.5.9 PGO engine (Engine tab)
│   ├── shader-replace-unified/       # DXIL replacement pack (Unified v4.0.0)
│   ├── shader-replace-fallback/      # Promoted DXIL replacements (Fallback v3.6.0)
│   ├── shader-replace-fallback-359/  # Promoted DXIL replacements (Fallback v3.5.9)
│   ├── D3D12/                        # DirectX 12 Agility SDK
│   ├── fsr/                          # AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG)
│   ├── dlss/                         # NVIDIA DLSS SDK (SR / RR / FG)
│   └── controls.ini                  # Default keyboard & mouse reference bindings
└── native/                           # Rust source code for LEONI.exe (launcher, mods, updater)
```

## Building the Launcher & Installer From Source

Requires Rust (2024 edition) and the MSVC Windows toolchain:

```powershell
cargo test --manifest-path native/Cargo.toml
cargo build --release --manifest-path native/Cargo.toml
Copy-Item native/target/release/leoni-launcher.exe LEONI.exe -Force
```

To package a single-file Windows installer with **Inno Setup 6**:

```powershell
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" installer\leoni-setup.iss
```

## Credits

PROJECT LEONI v4.0.0 integrates the following runtime technologies and SDKs:

- **LEONI Unified Engine (`bin/leoni-unified.exe`)**: Unified Xbox Series PC runtime built on the upstream `skuza-oss/vodka` (`v0.8.1`) compatibility engine (selected by `Auto` on all GPUs) with extreme CPU draw/descriptor/tablefill optimizations, Fat LTO, runtime-gated AMD, NVIDIA, and Intel optimizations, promoted bindings, per-adapter PSO cache scoping, 4-tier WDDM residency, Even Pacing, Anti-Lag 2, modern F9 HUD, and async Opus/DSP audio.
- **Bundled Fallbacks (`bin/leoni-fallback.exe` v3.6.0 & `bin/leoni-fallback-359.exe` v3.5.9)**: Verified fallback runtimes selectable in the **Engine** tab for stability or A/B comparison across all GPUs.
- **ANR V.B20 (`anr/`)**: Neural frame generation runtime powering multi-frame interpolation (2X to 6X).
- **DirectX 12 Agility SDK, AMD FidelityFX SDK, NVIDIA DLSS SDK, and Intel XeSS SDK**: Hardware rendering, upscaling, and frame generation backends.

## Disclaimer

This repository contains only the compatibility launcher and runtime configuration tools. No copyrighted game binaries or assets are included or distributed.
