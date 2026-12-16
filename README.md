<p align="center">
  <img src="assets/leoni-logo.png" width="96" height="96" alt="PROJECT LEONI v3.2.0">
</p>

<h1 align="center">PROJECT LEONI v3.2.0</h1>

<p align="center">
  Native Windows desktop launcher and unified Xbox Series compatibility engine for PC.
</p>

PROJECT LEONI v3.2.0 detects your GPU vendor, architecture, VRAM tier, CPU cores, RAM, and display refresh rate on startup, then tunes the Unified Engine and preset recommendations for your hardware.

## Unified Engine Architecture (v3.2.0)

Version 3.2.0 upgrades the **LEONI Unified Engine** (`bin/leoni-unified.exe`, compiled for `x86-64-v3` with Fat LTO) as the default runtime for all GPUs, alongside **LEONI AMD Edition** (`bin/leoni-amd.exe`, the pre-unified AMD runtime) as an optional manual fallback selectable in the **Engine** tab. `LEONI Unified v3.2.0` uses the promoted replacement shader pack (`bin/shader-replace-unified/`), while `LEONI AMD v3.2.0` retains its dedicated pre-promoted pack (`bin/shader-replace-amd/`). Both engines preserve your existing warm shader and PSO cache (0% cache invalidation from v3.1.0), and `Auto` mode always selects `LEONI Unified v3.2.0` across AMD Radeon, NVIDIA GeForce, and Intel Arc. Vendor-specific optimizations activate automatically at runtime without affecting other GPUs:

| GPU Vendor | Upscaler & Frame Gen | Runtime-Gated Capabilities |
| :--- | :--- | :--- |
| **AMD Radeon (RDNA 2/3/4 & iGPU)** | FSR Auto (3.1.6 on RDNA 2 / 4.1.2 on RDNA 4), FSR FG (2X), ANR V.B20 (2X to 6X) | AMD Radeon Anti-Lag 2 (direct graphics-queue presentation when FG is Off), RDNA 2 native FSR 3.1.6 auto-routing, strict IEEE FP lighting/shadow accuracy on RDNA 2/3 (opt-in `LEONI_AMD_FAST_FP`), pixel-shader first-lane heap handle preservation, AMD-safe replacement shader gating, spec-valid async compute queue Enhanced Barriers, 13-SGPR root constant hoisting, Wave64 compute retry, and automatic 256 KiB copy-heap packing on `< 10 GB` VRAM cards. |
| **NVIDIA GeForce (RTX / GTX)** | DLSS SR & RR, DLSS 5 Neural Rendering, DLSS FG (2X to 4X), ANR V.B20 (2X to 6X) | Reflex / Reflex 2 Frame Warp, Streamline / NGX integration, DLSS model presets and INT8 acceleration (RTX 20/30), adaptive command-list deferral, and Blackwell `-Od` shadow sidecars. |
| **Intel Arc** | XeSS 3.0 SR, XeFG (2X to 4X), ANR V.B20 (2X to 6X) | Native XeSS 3.0 upscaling and multi-frame generation with automatic hardware detection. |

### Shared v3.2.0 Core Features (All GPUs)
- **Relay Freeze & `0x887A0007` GPU Reset Elimination**: Serialized `queues[GRAPHICS]` / `queues[COMPUTE]` / `present_queue` submission locks (`self.submitted`), retained presented/overlay textures behind `present_fence`, defaulted dedicated present queue to FG-only (restoring native Anti-Lag 2 tracking and removing per-frame cross-queue ping-pong when FG is Off), removed `D3D12_RESIDENCY_PRIORITY_LOW` from active upload/readback/shared buffers, and automatically kept RDNA 2 GPUs on native FSR 3.1.6 unless FSR 4 is explicitly forced.
- **CPU Hitch Elimination & Smooth 30+ FPS City Pacing**: Enabled async D3D12 COM reaping (`LEONI_OPT_RELEASE_HELD`, default ON on `leoni-reaper` background thread) and descriptor view mirroring (`LEONI_OPT_VIEW_MIRROR`, default ON), added core-aware thread budgets (6 subrender / 4 thin / 2 sendprep splits on `<= 8C/16T`; full 8 subrender / 8 thin / 3 sendprep splits on `> 8C` CPUs), and added exponential hold backoff (`60s -> 300s -> 900s`) in adaptive deferred recording to stop periodic 60-second `thin_wait_ms` spikes.
- **Complete LEONI Launcher Customization & Diagnostics**: Live segmented VRAM Fit Meter with 1-click Trim-to-Fit and Undo, Context-Aware Crash/GPU-Reset Advisory Banner, Windows PC Setup & Stability checks with 1-click UAC fixes (TDR 60s, Disable Windows MPO, Disable AMD ULPS, Pagefile, Free Disk Space), plus full UI controls for HDR10 calibration, Gamma, TAA, Motion Blur, Rain Fix, Auto Perf Alerts (F11), NVIDIA RTX features (RR / DLSS 5 / Reflex 2 / DLSS Presets / INT8 / MFG Unlocker), and LEONI v3.2.0 engine switches.
- **Strict Windows Pipeline Cache Scoping**: Scopes cached PSO blobs per adapter, driver version, and PIX state with bounded in-memory retention and parallel disk writers (0% cache invalidation from v3.1.0).
- **Even Frame Pacing (`LEONI_EVEN_PACING=1`) & 1024-pt FFT Audio DSP**: Spaces frame presentation evenly alongside fast FFT reverb and optional Windows Pro Audio MMCSS scheduling (`LEONI_AUDIO_MMCSS=1`).

See [RELEASE_NOTES_v3.2.0.md](RELEASE_NOTES_v3.2.0.md) for the full v3.2.0 changelog and SHA-256 verification checksums.

## System Requirements
- **OS**: Windows 10 or Windows 11 (64-bit)
- **CPU**: `x86-64-v3` capable processor (AVX2, BMI2, FMA)
- **GPU**: DirectX 12 GPU with Enhanced Barriers and Hardware Ray Tracing Tier 1.1 support

## Device-Aware Preset Recommendations & Auto-Optimization

On launch (and whenever you click **Auto-Optimize PC**), PROJECT LEONI classifies your hardware via Win32 / DXGI APIs into 5 tiers:

- **Handheld / iGPU (`<= 6 GB` VRAM)**: Prioritizes the Series S 720p Smooth profile (`-2` texture levels, 4 GB stream budget) for handheld PCs and integrated graphics.
- **Entry (`8 GB` VRAM)**: Prioritizes Series S 1080p Friendly (`-1` texture level, 5.5 GB stream budget) and flags 1440p/4K profiles as Heavy.
- **Mid-Range (`10 to 12 GB` VRAM)**: Prioritizes 1080p Sharp Balanced, 1080p Fluid 60+ FPS, or 1440p QHD Quality matching your monitor.
- **High-End (`16 GB` VRAM)**: Prioritizes uncapped Series X 1080p/1440p profiles with full textures and high-refresh Frame Generation.
- **Flagship (`20 GB+` VRAM)**: Unlocks top-ranked recommendations for 1440p Native Pure and 4K UHD + Frame Gen 2X on matching displays.

Every launch profile in the **Play** tab adapts its upscaler and Frame Gen tags to your GPU (**DLSS** on RTX, **FSR 4** on AMD RDNA 4, **FSR 3.1** on AMD RDNA 2/3 & older GPUs, **XeSS 3.0** on Intel Arc), ranks the best-fitting presets at the top with **Recommended** / **Heavy** badges and a 1-line hardware reason, displays a live **VRAM Fit** bar with 1-click **Trim to Fit**, and registers `LEONI.exe` and `leoni-unified.exe` for Windows High Performance GPU preference (`GpuPreference=2`).

## Quick Start

### Option A: One-Click Windows Installer (Recommended)

1. Download `PROJECT-LEONI-v3.2.0-Setup.exe` from the [Releases](https://github.com/L30N1-STUDIO/LEONI-PROJECT/releases) page and run it.
   - If Windows SmartScreen warns about an unsigned binary, click **More info -> Run anyway**.
   - Installs per-user into `%LOCALAPPDATA%\Programs\PROJECT LEONI` (no administrator rights required) with Start Menu / Desktop shortcuts and a clean Windows uninstaller that keeps your saves intact.
2. Launch **PROJECT LEONI** from the Start Menu or Desktop shortcut.
3. Open the **System** tab, click **Browse** for **Title executable (.exe)**, and select your own legally obtained Xbox Series build executable.
4. Return to **Play**, pick any **Recommended** profile (or click **Auto-Optimize PC**), optionally run **Pre-Warm Shaders** once, then click **Play**.

### Option B: Portable Folder

1. Clone or extract the **LEONI** folder anywhere on an SSD (keep the folder structure intact) and double-click `LEONI.exe`.
2. Follow steps 3 and 4 above.

All user saves, shader caches, logs, and WebView2 state are stored under `%LOCALAPPDATA%\leoni\` so the `LEONI` folder stays portable.

## In-Game Hotkeys & Quick Settings (F10)

- **F10** (or **View + Menu** on gamepad): Open the **PROJECT LEONI Quick Settings** panel.
  - **Right-Docked Quick-Access Drawer**: Docks along the right ~38% of the screen in the LEONI Dusk Obsidian theme, leaving the left/center viewport and top-left **F9** HUD unobstructed so graphics, upscaler, FOV, and frame-generation tweaks are visible live.
  - **5 Focused Tabs**: `Display`, `Upscale`, `World`, `Controls` (including live Keyboard & Mouse key rebinding), and `System` (F9 overlay tuning, memory budgets, and profile tools).
  - **Live Telemetry Strip & Inspector**: Shows real-time resolution, active upscaler, and active Frame Gen state at the top, plus instant/restart status badges and live engine readouts at the bottom.
  - **Full Input Parity**: Instant toggles, inline slider bars, and `< >` steppers supporting Mouse (hover, click, slider drag, scroll wheel), Keyboard, and Gamepad with automatic cursor hiding when navigating by controller.
- **F9**: Toggle the PROJECT LEONI performance overlay (`V3.2.0 XSX` / `V3.2.0 XSS` with FPS, frame time, 1% lows, VRAM pools, CPU load, and live graphs).
- **F11**: Dismiss or re-show live Auto Perf Alerts.
- **F7**: Toggle first-person camera view.
- **Alt+Enter**: Switch between borderless fullscreen and windowed mode.

## Optional: GPU Hang Prevention (TDR 60s)

If Windows resets the GPU driver during heavy first-time shader compilation, double-click `fix_tdr_60s.reg` (Administrator prompt) and reboot to extend the Windows TDR timeout to 60 seconds.

## Folder Structure

```text
LEONI/
├── LEONI.exe                     # Native Rust + WebView2 universal launcher (v3.2.0)
├── RELEASE_NOTES_v3.2.0.md       # Full v3.2.0 changelog and SHA-256 checksums
├── fix_tdr_60s.reg               # Optional 60s Windows TDR timeout tweak
├── leoni-config.example.json     # Clean default configuration template
├── assets/                       # PROJECT LEONI emblem & hero art (SVG, PNG, ICO)
├── installer/                    # Inno Setup 6 installer script (leoni-setup.iss)
├── anr/                          # ANR V.B20 neural frame generation runtime
├── bin/
│   ├── leoni-unified.exe         # LEONI Unified v3.2.0 engine (Auto default: AMD, NVIDIA, Intel)
│   ├── leoni-amd.exe             # LEONI AMD v3.2.0 pre-unified fallback engine (Engine tab)
│   ├── shader-replace-unified/   # Promoted DXR/compute shader replacements (Unified Engine)
│   ├── shader-replace-amd/       # Pre-promoted shader replacements (AMD fallback Edition)
│   ├── D3D12/                    # DirectX 12 Agility SDK
│   ├── fsr/                      # AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG)
│   ├── dlss/                     # NVIDIA DLSS SDK (SR / RR / FG)
│   └── controls.ini              # Default keyboard & mouse reference bindings
└── native/                       # Rust source code for LEONI.exe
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

PROJECT LEONI v3.2.0 integrates the following runtime technologies and SDKs:

- **LEONI Unified Engine (`bin/leoni-unified.exe`)**: Unified Xbox Series PC runtime (selected by `Auto` on all GPUs) with runtime-gated AMD, NVIDIA, and Intel optimizations, promoted bindings, per-adapter PSO cache scoping, 4-tier WDDM residency, Even Pacing, Anti-Lag 2, and 1024-pt FFT audio DSP.
- **LEONI AMD Edition (`bin/leoni-amd.exe`)**: Bundled pre-unified AMD fallback engine selectable in the **Engine** tab for Radeon stability or A/B comparison, using `bin/shader-replace-amd/`, `prepare-shaders`, FSR 4.1.2/3.1.6, ANR V.B20, and the LEONI F9/F10 UI.
- **ANR V.B20 (`anr/`)**: Neural frame generation runtime powering multi-frame interpolation (2X to 6X).
- **DirectX 12 Agility SDK, AMD FidelityFX SDK, NVIDIA DLSS SDK, and Intel XeSS SDK**: Hardware rendering, upscaling, and frame generation backends.

## Disclaimer

This repository contains only the compatibility launcher and runtime configuration tools. No copyrighted game binaries or assets are included or distributed.
