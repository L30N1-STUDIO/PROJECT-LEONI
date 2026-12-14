# PROJECT LEONI v3.0.0 - Unified Engine Release

PROJECT LEONI v3.0.0 consolidates the v2 dual-engine architecture into a single **LEONI Unified Engine** (`bin/leoni-unified.exe`) built for AMD Radeon, NVIDIA GeForce, and Intel Arc GPUs with runtime hardware gating.

## Highlights

### Unified Runtime Architecture
- **One Engine for All GPUs (`bin/leoni-unified.exe`)**: Serves as the `Auto` default across AMD Radeon, NVIDIA GeForce, and Intel Arc GPUs, compiled with `x86-64-v3` (AVX2/BMI2/FMA) and whole-program Fat LTO.
- **Bundled Legacy AMD Fallback (`bin/leoni-amd.exe` + `bin/shader-replace-amd/`)**: Included alongside `LEONI Unified` for manual selection in the **Engine** tab if needed for Radeon troubleshooting, while `Auto` always routes all GPUs (including AMD) to `LEONI Unified v3.0.0`.
- **Runtime Hardware Gating**: Vendor-specific shader, root-signature, and VRAM optimizations activate automatically based on the detected GPU without affecting other vendors.
- **Complete v3 Distribution**: Ships `LEONI Unified` (`bin/leoni-unified.exe` + `bin/shader-replace-unified/`), `LEONI Legacy AMD` fallback (`bin/leoni-amd.exe` + `bin/shader-replace-amd/`), ANR V.B20, DirectX 12 Agility SDK, AMD FidelityFX SDK, and NVIDIA DLSS SDK.

### GPU, Shader & Cache Improvements
- **Strict Windows Pipeline Cache Scoping**: Pipeline blobs are scoped per adapter, driver version, and PIX state to prevent stale driver-cache crashes after GPU driver updates, paired with bounded in-memory retention (`LEONI_PIPELINE_BLOBS_MEMORY_MB`) and parallel disk writers.
- **4-Tier WDDM Residency Priority**: Assigns `Critical`, `Elevated`, and `Low` residency priorities across render targets, heaps, and frame-generation buffers while keeping asynchronous texture paging active.
- **AMD RDNA Shader & Root Signature Optimizations**:
  - Compact `v_perm_b32` lowering and O(log N) select-tree indexed VGPR reads (`v_movrels_b32`) to reduce register pressure.
  - Empty-edge CFG cleanup, unified pixel discards, loop-exit folding, and Wave64 compute retry paths.
  - 13-SGPR root constant hoisting on AMD GPUs and automatic 256 KiB shared copy-heap packing for small buffers (`<= 192 KiB`) on Windows AMD cards with under 10 GB VRAM (`LEONI_PACK_COPIES`).
  - Guarded `getDimensions` handle handling, Wave64 scan loop safety fixes, and AMD DXIL optimizer guards that preserve `waveReadLaneFirst` heap scalarization (`LEONI_HEAP_FIRST_LANE`), dynamic `nonUniformIndex` flags, `LEONI_PLAIN_INTS` (no synthetic `Ubfe`/`Ibfe`), and per-branch dynamic descriptor handle placement (fixing black terrain surfaces on AMD RDNA 2/3/4).

### Frame Pacing, Latency, Audio & CPU
- **Even Frame Pacing (`LEONI_EVEN_PACING=1`)**: Enabled across all GPUs with 2 ms drift snapping to smooth out micro-stutter bursts.
- **AMD Radeon Anti-Lag 2**: Native DX12 integration controlled live from the launcher or in-game F10 menu, automatically yielding whenever Frame Generation is active.
- **Faster Audio Reverb DSP**: Upgraded to a 1024-point real-to-complex / complex-to-real (R2C/C2R) split FFT on dedicated audio worker threads, with an optional dry passthrough switch (`LEONI_DSP_REVERB=0`).
- **Lock-Free Buffer Index & Dual-CCD Placement**: Added cache-line-aligned seqlock range filtering (`ObjectsFast`) to cut read-lock contention on buffer lookups, plus `LEONI_CORES=ccd` support for multi-CCD CPUs.

### Upscaling & Frame Generation
- **Upscalers**: NVIDIA DLSS Super Resolution & Ray Reconstruction, AMD FSR 4.1.2 / 3.1.6, and Intel XeSS 3.0.
- **Frame Generation**: ANR V.B20 neural interpolation (2X to 6X on any GPU), NVIDIA DLSS FG (2X to 4X), AMD FSR FG (2X), and Intel XeSS FG (2X to 4X).

### Launcher, Overlay & Complete LEONI Branding
- **Launcher v3.0.0 (`LEONI.exe`)**: Routes `Auto` on all GPU vendors (including AMD) to LEONI Unified v3.0.0, unlocks Even Pacing, Anti-Lag 2, per-thread texture cache, DirectStorage cache cap, and DualSense trigger strength across the unified stack, and exposes the bundled `Legacy AMD` manual fallback in the **Engine** tab.
- **In-Game HUD, Compiling Banner & Quick Settings**: Updated F9 performance overlay (`V3.0.0 XSX` / `V3.0.0 XSS`), right-docked F10 Quick Settings drawer (`UNIFIED v3.0.0`), and the top-of-screen shader/pipeline compilation banner to PROJECT LEONI's obsidian-slate + emerald-to-cyan theme (`LEONI_OVERLAY_THEME`).
- **Consistent LEONI Paths & Environment**: Unified default storage under `%LOCALAPPDATA%\leoni\` (`cache`, `data`, `logs`, `bindings.ini`), `LEONI_*` environment variables, and clean LEONI runtime log output.

## System Requirements
- **OS**: Windows 10 or Windows 11 (64-bit)
- **CPU**: x86-64-v3 capable processor (AVX2, BMI2, FMA)
- **GPU**: DirectX 12 GPU with Enhanced Barriers and Hardware Ray Tracing Tier 1.1 support

## Upgrading from v2.0.2
1. Run `PROJECT-LEONI-v3.0.0-Setup.exe` (or replace your portable folder files). Your saves in `%LOCALAPPDATA%\leoni\data\` are preserved.
2. Existing `leoni-config.json` files migrate automatically (`auto` and `nvidia` route to `LEONI Unified v3.0.0`).
3. Click **Pre-Warm Shaders** once after updating to populate the v3.0.0 per-adapter shader and pipeline cache before launching.

## Release Artifacts & SHA-256 Checksums

| File | Size | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.0.0-Setup.exe` | 96.46 MB | `4E60268760F55B9B5195F91AD63F073E6E72703DD4880F74D08BFB30FCDFE701` |
| `LEONI.exe` | 1.80 MB | `A821A1864C324D21CFDD18974EF4335A49914B3F183331D07DAED04CD4E68BEA` |
| `bin/leoni-unified.exe` | 27.97 MB | `8DC16C54DBC6E7DDCD33D64F5F290A0733F93E5771583036096A1084AC69D720` |
| `bin/leoni-amd.exe` | 20.39 MB | `5D51D4DFAF1AD505471BD2AAB84C2BC2B015C7525BA0DBDD5241DE4FB9780CEF` |
