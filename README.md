<p align="center">
  <img src="assets/leoni-logo.png" width="96" height="96" alt="PROJECT LEONI v2.0.2">
</p>

<h1 align="center">PROJECT LEONI v2.0.2</h1>

<p align="center">
  Native Windows desktop launcher and dual-engine compatibility bundle for running Xbox Series builds on PC.
</p>

PROJECT LEONI v2.0.2 detects your GPU vendor, VRAM tier, CPU cores, RAM, and display refresh rate on startup, then selects and tunes the matching runtime engine and preset recommendations for your hardware.

## Dual-Engine Architecture (v2.0.2)

| GPU Vendor | Default Engine | Based On | Binary | Shader Set | Key Strengths |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **AMD Radeon / Intel / Other** | **LEONI-AMD v2.0.2** | **LARP CITY** | `bin/leoni-amd.exe` | `bin/shader-replace-amd/` | AMD root-signature fixes, FSR 4.1.2 / 3.1.6 version pinning, ANR V.B20 Frame Gen (2X to 6X), dedicated high-priority present queue, Anti-Lag 2, even frame pacing, and per-frame PSO wait budgets. |
| **NVIDIA GeForce (RTX / GTX)** | **LEONI-NVIDIA v2.0.2** | **VODKA** | `bin/leoni-nvidia.exe` | `bin/shader-replace-nvidia/` | NVIDIA-tuned runtime with DLSS Super Resolution & Frame Gen, adaptive `LARP_DEFER_LISTS` scaling, clean Ampere compute shaders, Blackwell sidecars, XeSS 3.0, and ultrawide patches. |

You can override automatic engine selection at any time from the **Engine** tab (`Auto`, `LEONI-AMD`, or `LEONI-NVIDIA`).

## Device-Aware Preset Recommendations & Auto-Optimization

On launch (and whenever you click **Auto-Optimize PC**), PROJECT LEONI classifies your hardware via Win32 / DXGI APIs into 5 tiers:

- **Handheld / iGPU (`<= 6 GB` VRAM)**: Prioritizes the Series S 720p Smooth profile (`-2` texture levels, 4 GB stream budget) for handheld PCs and integrated graphics.
- **Entry (`8 GB` VRAM)**: Prioritizes Series S 1080p Friendly (`-1` texture level, 5.5 GB stream budget) and flags 1440p/4K profiles as Heavy.
- **Mid-Range (`10 to 12 GB` VRAM)**: Prioritizes 1080p Sharp Balanced, 1080p Fluid 60+ FPS, or 1440p QHD Quality matching your monitor.
- **High-End (`16 GB` VRAM)**: Prioritizes uncapped Series X 1080p/1440p profiles with full textures and high-refresh Frame Generation.
- **Flagship (`20 GB+` VRAM)**: Unlocks top-ranked recommendations for 1440p Native Pure and 4K UHD + Frame Gen 2X on matching displays.

Every launch profile in the **Play** tab adapts its upscaler and Frame Gen tags to your GPU (**DLSS** on RTX, **FSR 4** on AMD RDNA 2/3/4, **FSR 3.1** on older AMD/Intel/GTX), ranks the best-fitting presets at the top with **Recommended** / **Heavy** badges and a 1-line hardware reason, and registers `LEONI.exe`, `leoni-amd.exe`, and `leoni-nvidia.exe` for Windows High Performance GPU preference (`GpuPreference=2`).

## Quick Start

### Option A: One-Click Windows Installer (Recommended)

1. Download `PROJECT-LEONI-v2.0.2-Setup.exe` from the [Releases](https://github.com/L30N1-STUDIO/LEONI/releases) page and run it.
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
- **F9**: Toggle the PROJECT LEONI performance overlay (`AMD V2.0.2` / `NV V2.0.2` with FPS, frame time, 1% lows, VRAM pools, CPU load, and live graphs).
- **F7**: Toggle first-person camera view.
- **Alt+Enter**: Switch between borderless fullscreen and windowed mode.

## Optional: GPU Hang Prevention (TDR 60s)

If Windows resets the GPU driver during heavy first-time shader compilation, double-click `fix_tdr_60s.reg` (Administrator prompt) and reboot to extend the Windows TDR timeout to 60 seconds.

## Folder Structure

```text
LEONI/
├── LEONI.exe                     # Native Rust + WebView2 universal launcher (v2.0.2)
├── fix_tdr_60s.reg               # Optional 60s Windows TDR timeout tweak
├── leoni-config.example.json     # Clean default configuration template
├── assets/                       # PROJECT LEONI emblem & hero art (SVG, PNG, ICO)
├── installer/                    # Inno Setup 6 installer script (leoni-setup.iss)
├── anr/                          # ANR V.B20 neural frame generation runtime
├── bin/
│   ├── leoni-amd.exe             # LEONI-AMD v2.0.2 engine (based on LARP CITY)
│   ├── leoni-nvidia.exe          # LEONI-NVIDIA v2.0.2 engine (based on VODKA)
│   ├── shader-replace-amd/       # DXR/compute shader replacements for LEONI-AMD
│   ├── shader-replace-nvidia/    # DXR/compute shader replacements for LEONI-NVIDIA
│   ├── D3D12/                    # DirectX 12 Agility SDK
│   ├── fsr/                      # AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG)
│   ├── dlss/                     # NVIDIA DLSS SDK (SR / RR / FG)
│   └── controls.ini              # Default keyboard & mouse bindings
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

PROJECT LEONI builds on top of the following engines and runtime technologies:

- **LARP CITY**: Upstream compatibility engine that **LEONI-AMD** (`bin/leoni-amd.exe`) is based on.
- **VODKA**: Upstream NVIDIA-focused compatibility engine that **LEONI-NVIDIA** (`bin/leoni-nvidia.exe`) is based on.
- **ANR**: Neural frame generation runtime (`anr/`, V.B20) powering multi-frame interpolation (2X to 6X) in **LEONI-AMD**.

## Disclaimer

This repository contains only the compatibility launcher and runtime configuration tools. No copyrighted game binaries or assets are included or distributed.
