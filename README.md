<p align="center">
  <img src="assets/leoni-logo.png" width="96" height="96" alt="PROJECT LEONI v3.7.0">
</p>

<h1 align="center">PROJECT LEONI v3.7.0</h1>

<p align="center">
  Native Windows desktop launcher and unified Xbox Series compatibility engine for PC.
</p>

PROJECT LEONI v3.7.0 detects your GPU vendor, architecture, VRAM tier, Resizable BAR / SAM status, CPU topology, RAM / XMP speed, and display refresh rate on startup, then configures the Unified Engine and preset recommendations for your PC.

## Unified Engine Architecture (v3.7.0)

Version 3.7.0 rebases **LEONI Unified Engine v3.7.0** (`bin/leoni-unified.exe`, built with 2-stage dual-path LLVM PGO, Fat LTO, and `x86-64-v3`) onto upstream `vodka v0.8.1` with every PROJECT LEONI CPU, streaming, memory, RT, and AMD/NVIDIA/Intel optimization ported intact, a redesigned modern F9 performance HUD, full `v0.8.1` launcher controls, and two verified fallback runtimes selectable in the **Engine** tab:

- **LEONI Unified v3.7.0 (`bin/leoni-unified.exe`)**: Primary unified engine combining upstream `vodka v0.8.1` improvements (deferred upload pipeline, improved shader translator, updated RT/memory handling, and 13 AMD-safe ray-query replacement shaders) with all LEONI optimizations (barrier-safe budgeted `prep_tex`, `<= 16T` anti-jitter adaptive deferred command lists, `WaitOnAddress` heap submission, live RT BLAS slab compaction, modern F9 overlay, F10 ANR up to 6x and Anti-Lag 2 controls, and 2-stage dual-path LLVM PGO). Uses `bin/shader-replace-unified/`.
- **LEONI Fallback v3.6.0 (`bin/leoni-fallback.exe`)**: Verified v3.6.0 unified PGO fallback engine for stability or A/B comparison. Uses `bin/shader-replace-fallback/`.
- **LEONI Fallback v3.5.9 (`bin/leoni-fallback-359.exe`)**: Verified v3.5.9 unified PGO fallback engine with Wave 6 CPU/streaming optimizations and lock-free card memory. Uses `bin/shader-replace-fallback-359/`.

`Auto` mode selects `LEONI Unified v3.7.0` on AMD Radeon, NVIDIA GeForce, and Intel Arc.

> **Shader Cache Note (v3.7.0):** Because v3.7.0 upgrades the base engine to `vodka v0.8.1` (updated shader translation and 13 newly guarded AMD-safe ray-query replacement shaders), the first launch rebuilds the shader cache once automatically (around 4 to 5 minutes, or faster with **Pre-Warm Shaders**). All subsequent launches reuse the warm cache with zero shader misses.

| GPU Vendor | Upscaler & Frame Gen | Runtime-Gated Capabilities |
| :--- | :--- | :--- |
| **AMD Radeon (RDNA 2/3/4 & iGPU)** | FSR 4.1.2 (FP16/FP8) / 3.1.6, FSR FG (2X), ANR V.B20 (2X to 6X) | AMD Radeon Anti-Lag 2 (direct graphics-queue presentation when FG is Off), strict IEEE FP lighting/shadow accuracy on RDNA 2/3, 13 `[branch] if (hit)` guarded ray-query replacement shaders plus verified sky/lighting/water DXIL stability, pixel-shader first-lane heap handle preservation, spec-valid async compute Enhanced Barriers, 13-SGPR root constant hoisting, Wave64 compute retry, and 4 MiB producer-segregated copy slabs. |
| **NVIDIA GeForce (RTX / GTX)** | DLSS SR & RR, DLSS 5 Neural Rendering, DLSS FG (2X to 4X), ANR V.B20 (2X to 6X) | Reflex / Reflex 2 Frame Warp, Streamline / NGX integration, DLSS model presets and INT8 acceleration (RTX 20/30), adaptive command-list deferral, and Blackwell `-Od` shadow sidecars. |
| **Intel Arc** | XeSS 3.0 SR, XeFG (2X to 4X), ANR V.B20 (2X to 6X) | Native XeSS 3.0 upscaling and multi-frame generation with automatic hardware detection. |

### Key v3.7.0 Highlights (All GPUs)
- **Upstream `vodka v0.8.1` Base + Full LEONI Optimization Port**: Brings `v0.8.1` deferred resource/upload plumbing, updated DXIL shader translation, and improved RT/driver handling together with every LEONI optimization (`prep_tex` barrier-safe budgeting, `<= 16T` quality-veto adaptive deferred command lists, `WaitOnAddress` heap feed, live RT BLAS compaction, and 5 concurrency/D3D12 soundness fixes verified by independent audit).
- **Measurable Performance Gain Over v3.6.0 PGO**: In clean capture-free A/B testing (`Auto` mode, ~4,050 draws), v3.7.0 PGO improves average frame rate (`43.41` vs `42.83 FPS`), lifts minimum frame rate by `+3.7 FPS` (`41.0` vs `37.3 FPS`), raises `1% low` to `38.18 FPS` (`+1.31 FPS`), and trims `p99` frame time to `26.19 ms` (`-0.93 ms`) with `0` hitches and `0` errors.
- **Redesigned Modern F9 Performance Overlay**: Modern dark translucent card with emerald top hairline, LEONI monogram, hero FPS & frame time header, `1% low / 0.1% low / Longest` tail strip, dynamic Limiter advisor banner, full pipeline/scene/upscaler/FG/RT telemetry, `GPU Busy` bar + MB/f readout, semantic multi-pool VRAM bar & 2-column MB/GB legend, `Shared VRAM`, `Commit RAM`, `Game CPU`, `System CPU`, `Free RAM`, and a recessed anti-aliased graph bay with `Frame time` trace plus 3-channel micro-sparklines (`FPS`, `CPU`, `VRAM`). Every telemetry field from previous LEONI versions is preserved.
- **Upgraded `LEONI.exe` Native Launcher (v3.7.0)**: Adds all `vodka v0.8.0`/`v0.8.1` launcher controls (including F9 overlay preset/scale/opacity/graph options, display & pacing controls, and expanded hardware diagnostics), dual verified fallbacks (`v3.6.0` + `v3.5.9`), live VRAM Fit Meter with 1-click Trim / Undo, **Default LOD** graphics preset, Audio MMCSS toggle, Deferred Command Lists & Wait Spin tuning, ReBAR / SAM & SMBIOS RAM speed checks, Windows PC Setup 1-click fixes, and stick sensitivity & response curve tuning.
- **Fresh Clean DXIL Shader Pack**: Ships 183 freshly compiled DXIL shaders (including Blackwell `-Od` shadow sidecar) with all 18 retired stems excluded.

See [RELEASE_NOTES_v3.7.0.md](RELEASE_NOTES_v3.7.0.md) for the complete v3.7.0 changelog, A/B benchmark tables, and SHA-256 verification checksums.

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

Every launch profile in the **Play** tab adapts its upscaler and Frame Gen tags to your GPU (**DLSS** on RTX, **FSR 4** on AMD RDNA 2/3/4 FP16/FP8, **FSR 3.1** on older AMD/GTX, **XeSS 3.0** on Intel Arc), ranks the best-fitting presets at the top with **Recommended** / **Heavy** badges, displays a live **VRAM Fit** bar with 1-click **Trim to Fit**, and registers `LEONI.exe` and `leoni-unified.exe` for Windows High Performance GPU preference (`GpuPreference=2`).

## Quick Start

### Option A: One-Click Windows Installer (Recommended)

1. Download `PROJECT-LEONI-v3.7.0-Setup.exe` from the Releases page and run it.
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
  - **5 Focused Tabs**: `Display`, `Upscale` (including ANR up to 6x and AMD Anti-Lag 2), `World`, `Controls` (including live Keyboard & Mouse key rebinding plus stick sensitivity and curve tuning), and `System` (F9 overlay theme/scale/opacity tuning, memory budgets, and profile tools).
  - **Live Telemetry Strip & Inspector**: Shows real-time resolution, active upscaler, and active Frame Gen state at the top, plus instant/restart status badges and live engine readouts at the bottom.
  - **Full Input Parity**: Instant toggles, inline slider bars, and `< >` steppers supporting Mouse (hover, click, slider drag, scroll wheel), Keyboard, and Gamepad with automatic cursor hiding when navigating by controller.
- **F9**: Toggle the modern PROJECT LEONI performance overlay (`V3.7.0 XSX` / `V3.7.0 XSS` with FPS, frame time, 1% / 0.1% lows, Longest, Limiter advisor, VRAM pools, CPU load, Free RAM, and live multi-channel sparklines).
- **F11**: Dismiss or re-show live Auto Perf Alerts.
- **F7**: Toggle first-person camera view.
- **Alt+Enter**: Switch between borderless fullscreen and windowed mode.

## Optional: GPU Hang Prevention (TDR 60s)

If Windows resets the GPU driver during heavy first-time shader compilation, run the 1-click **Windows PC Setup** fix in the **System** tab (or double-click `fix_tdr_60s.reg` as Administrator) and reboot to extend the Windows TDR timeout to 60 seconds.

## Folder Structure

```text
LEONI/
├── LEONI.exe                         # Native Rust + WebView2 universal launcher (v3.7.0)
├── RELEASE_NOTES_v3.7.0.md           # v3.7.0 changelog, benchmarks & SHA-256 checksums
├── fix_tdr_60s.reg                   # Optional 60s Windows TDR timeout tweak
├── leoni-config.example.json         # Clean default configuration template
├── assets/                           # PROJECT LEONI emblem & hero art (SVG, PNG, ICO)
├── installer/                        # Inno Setup 6 installer script (leoni-setup.iss)
├── anr/                              # ANR V.B20 neural frame generation runtime
├── bin/
│   ├── leoni-unified.exe             # LEONI Unified v3.7.0 PGO engine (Auto default: all GPUs)
│   ├── leoni-fallback.exe            # LEONI Fallback v3.6.0 PGO engine (Engine tab)
│   ├── leoni-fallback-359.exe        # LEONI Fallback v3.5.9 PGO engine (Engine tab)
│   ├── shader-replace-unified/       # Fresh DXIL replacement pack (Unified v3.7.0, 183 files)
│   ├── shader-replace-fallback/      # Promoted DXIL replacements (Fallback v3.6.0)
│   ├── shader-replace-fallback-359/  # Promoted DXIL replacements (Fallback v3.5.9)
│   ├── D3D12/                        # DirectX 12 Agility SDK
│   ├── fsr/                          # AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG)
│   ├── dlss/                         # NVIDIA DLSS SDK (SR / RR / FG)
│   └── controls.ini                  # Default keyboard & mouse reference bindings
└── native/                           # Rust source code for LEONI.exe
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

PROJECT LEONI v3.7.0 integrates the following runtime technologies and SDKs:

- **LEONI Unified Engine (`bin/leoni-unified.exe`)**: Unified Xbox Series PC runtime built on the upstream `skuza-oss/vodka` (`v0.8.1`) compatibility engine (selected by `Auto` on all GPUs) with 2-stage LLVM PGO, Fat LTO, runtime-gated AMD, NVIDIA, and Intel optimizations, promoted bindings, per-adapter PSO cache scoping, 4-tier WDDM residency, Even Pacing, Anti-Lag 2, modern F9 HUD, and 1024-pt FFT audio DSP.
- **Bundled Fallbacks (`bin/leoni-fallback.exe` v3.6.0 & `bin/leoni-fallback-359.exe` v3.5.9)**: Verified fallback runtimes selectable in the **Engine** tab for stability or A/B comparison across all GPUs.
- **ANR V.B20 (`anr/`)**: Neural frame generation runtime powering multi-frame interpolation (2X to 6X).
- **DirectX 12 Agility SDK, AMD FidelityFX SDK, NVIDIA DLSS SDK, and Intel XeSS SDK**: Hardware rendering, upscaling, and frame generation backends.

## Disclaimer

This repository contains only the compatibility launcher and runtime configuration tools. No copyrighted game binaries or assets are included or distributed.
