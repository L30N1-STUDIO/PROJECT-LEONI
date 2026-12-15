# PROJECT LEONI v3.0.2 - ANR V.B20 Crash Fix, AMD Shader Accuracy & Major CPU/RT Performance Pack

PROJECT LEONI v3.0.2 eliminates the recurring `0xc0000005` crash when running **ANR V.B20 Frame Generation** alongside capture/overlay tools, fixes remaining AMD RDNA 2/3 shader lighting and derivative artifacts, and delivers a major zero-quality-loss CPU, Ray Tracing, DirectStorage, and host submission performance upgrade across **LEONI Unified Engine** (`bin/leoni-unified.exe`) and the **LEONI Launcher** (`LEONI.exe`).

## What Changed from v3.0.1 to v3.0.2

### Critical Crash Fix (ANR V.B20 Frame Generation)
- **Fixed `0xc0000005` Crash in `nvngx_dlssg.dll` (`+0x133f80` / `+0x134870`)**:
  - **Root Cause**: Under D3D12 Agility SDK 1.620 (`D3D12Core.dll`), whenever an active ETW D3D12 listener is running on Windows (OBS Studio, Medal.tv, TikTok LIVE Studio, PresentMon, or performance overlays), `D3D12Core.dll` allocates a per-command-list `0x310`-byte heap vtable and frees it when the command list is destroyed. ANR V.B20 hooks `ID3D12GraphicsCommandList::Reset` and `ResourceBarrier` and records every unseen heap vtable pointer into a permanent global `std::map` that its fallback matcher scans and dereferences, causing use-after-free `0xc0000005` crashes plus thousands of warning log writes and global mutex stalls per minute.
  - **Fix**: Immediately after `NVSDK_NGX_D3D12_CreateFeature`, `anrfg` restores `ID3D12GraphicsCommandList::Reset` (slot 10) and `ResourceBarrier` (slot 26) back to their original `D3D12Core.dll` pointers while keeping `ID3D12CommandQueue::ExecuteCommandLists` hooked so ANR's Vulkan neural frame generation bridge runs at full speed with zero vtable warnings.
  - **Race-Window Guard**: Added a zero-overhead `sanitize_command_list` fast-path guard across `allocators`, `host`, and `dlssfg` to clean any command list created during the `CreateFeature` initialization window.

### AMD Radeon Rendering & Visual Accuracy Fixes
- **AMD Plain Branch Lowering & RDNA 2 Quad Derivatives (`kills_go_on`)**: Fixed pixel-shader branch lowering and RDNA 2 `kills_go_on` quad derivative handling to eliminate shader artifacts on AMD hardware while keeping bit-exact RT, shadow, and post-process translations.
- **FSR Placed-Alias Barriers & Shadow/PostFX Accuracy**: Hardened FSR placed-alias resource barrier ordering, `R32_UINT` shadow tile list alignment, wave-agnostic volumetric cloud and post-process replacements, and strict IEEE FP defaults on non-RX 9000 AMD GPUs to prevent lighting and shadow flicker.

### Major CPU, Frame-Pacing, Ray Tracing & Streaming Performance Pack (Zero Quality Loss)
- **Lock-Free Descriptor & Host Submission Pipeline**:
  - Ported lock-free `HostHeap` bitset allocator (`#888`), eliminating heap lock contention during descriptor writes.
  - Added non-target `TARGET_VIEW_EPOCH` filtering so non-RTV/DSV resource retirements no longer invalidate cached render-target views.
  - Collapsed redundant `Host::submit` passes and moved `BARRIER_GROUPS` to stack allocation with coalesced `barriers::record_batches` and scoped `uav_barrier_for`.
- **Command-List Translation & 8-Core/16-Thread CPU Scheduling**:
  - Ported `PriorityMode::Demand` translator priority, `WORKER_QUANTUM=1`, lock-free `List::state`, direct `thin::translate()`, and 16-shard `LIST_COUNTERS`.
  - Fixed 8C/16T city CPU oversubscription by tuning DirectStorage workers (`12 -> 4`) with `early_priority` + `largest_first`, capping `thin` translators (`6`), and adding 8C/16T pool guardrails (`mips`, `texevents`, `pager`, `sendprep`).
  - Fixed `adapt.rs` inconclusive-trial regression (`HOLD_STRONG=120s`), increased back-list pool headroom (`BACKS_MOST=48x2`), and added `CardConstPool` (32 MiB cap, `SPARE_MOST=64 MiB`).
- **Dynamic Subrender, Lock-Free Memory Watch & Ray Tracing**:
  - Ported Dynamic LPT `subrender` scheduler with 4-way Lighting and Phase 11 splits, `ABOVE_NORMAL` worker boost, and 4,096-slot `track_cell`.
  - Replaced memory-watch and view lookups with a lock-free 3-level `PageBits` radix table (`watch.rs`), lock-free `titleviews` seqlock, dirty fast-path `replay.rs`, and `safecopy.rs` release elision.
  - Sharded `heaps.rs` `POOLS` with async reaper, single-pass batched RT `publish_builds`, scoped RT UAV barriers (`#6757`), off-lock RT heap release (`#1644`), TLS scratch in `bvh.rs`, 128-spin/64-yield `descriptor.rs`, and `detile_gpu.rs` `record_wave`.
- **Audio, Runtime & Compiler Optimizations**:
  - Ported AVX2 XMA FFT (`xma.rs`), 32-shard `xmem.rs`, disabled Windows EcoQoS throttling (`runtime.rs`), and compiled `leoni-unified.exe` with Fat LTO + `codegen-units = 1`.

### Launcher, Graphics Presets, Branding & Installer Updates
- **New `UQ High` & `UQ Balanced` Graphics Presets**: Added `UQ High` (closest to Xbox Series X Default with Full textures, console Custom water/volumetrics, High shadows/mirrors/decals/SSR, and trimmed LOD/BVH/tessellation/hair/water sim) and `UQ Balanced` (midpoint between `UQ Smooth` and `UQ High`).
- **Launcher UI Layout Fix**: Fixed the responsive layout of the 9-option Graphics Quality Preset control so descriptions and preset buttons wrap cleanly without overlap.
- **Installer & Log Hygiene**:
  - Updated crash reporter log prefix from `larp:` to `leoni:`.
  - Updated `installer/leoni-setup.iss` to exclude `*.dmp` minidump files from installer builds and clean them on uninstall.
  - Bumped **LEONI Unified Engine** (`bin/leoni-unified.exe`), **Launcher** (`LEONI.exe`), F9 overlay (`V3.0.2 XSX` / `V3.0.2 XSS`), F10 Quick Settings (`UNIFIED v3.0.2`), [README.md](README.md), and the Windows installer (`PROJECT-LEONI-v3.0.2-Setup.exe`) to **v3.0.2**.

## Upgrading from v3.0.1
1. Run `PROJECT-LEONI-v3.0.2-Setup.exe` (or replace `LEONI.exe` and `bin/leoni-unified.exe` in your portable `LEONI` folder). Your saves and settings in `%LOCALAPPDATA%\leoni\data\` are preserved.
2. If you are upgrading from an early v3.0.1 build before the AMD shader accuracy fixes, click **Pre-Warm Shaders** once so the shader cache refreshes cleanly.

## Release Artifacts & SHA-256 Checksums

| File | Size | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.0.2-Setup.exe` | 89.20 MB | `BEC94FB615E90C7C7EDD648AFE693B0C5264B81AB2F865BC5E64E7A41763D624` |
| `bin/leoni-unified.exe` | 27.58 MB | `54238CDA49B0ADB9329A9E041BF0DAFE81B40C7E8198AE6ED8B09DB0D406AC75` |
| `LEONI.exe` | 1.79 MB | `CC164E45FCC0F19C20458B2B90C863775BA7453DBEB1E6FC543F15E3039B69DE` |
