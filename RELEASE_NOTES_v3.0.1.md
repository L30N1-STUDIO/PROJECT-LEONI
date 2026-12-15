# PROJECT LEONI v3.0.1 - AMD RDNA Shader, Barrier & Performance Fix

PROJECT LEONI v3.0.1 resolves the AMD Radeon near-field black terrain rendering bug, restores and improves GPU frame-rate performance on Radeon RDNA 2/3/4 cards, and hardens async compute queue and hardware ray tracing synchronization across the **LEONI Unified Engine** (`bin/leoni-unified.exe`).

## What Changed in v3.0.1

### AMD Radeon Rendering & Barrier Fixes
- **Async Compute Queue Enhanced Barrier Enum Fix**: Corrected `D3D12_BARRIER_LAYOUT` translation for `DIRECT_QUEUE_*` (`18..=23` -> `24..=29`) and fixed the scrambled `COMPUTE_QUEUE_*` (`25..=29`) layout-to-access masks on compute command lists, preventing dropped UAV/SRV synchronization and DCC decompression failures on async compute workloads.
- **Sun-Shadow Tile List `R32_UINT` Alignment (`eae3498e6553afa8` + `b8f3f7979d6bbc50` + `191ecaed66eea3b1`)**: Replaced `eae3498e6553afa8.compute` (`CS_CalcRasterClassificationListCounts`) with a wave-size-independent `RWBuffer<uint>` tile counter and updated `b8f3f7979d6bbc50.compute` (`CS_WriteRasterClassificationResults`) from `RWBuffer<float4>` to `RWBuffer<uint>` so all three sun-shadow tile list stages and AMD's `R32_UINT` shadow classifiers read and write packed tile words identically without subnormal corruption or miscounted shadow classes.
- **Wave-Agnostic Volumetric Cloud & Post-Process Shaders + Narrowed AMD Gating**: Removed unnecessary `[WaveSize(32)]` pinning from `0908c3a85098c08c.compute` (`CS_CloudDensityField`) and `a25ed0e3d4d521ba.compute` (`CS_ProjectionIteration`), and scalarised `table_word()` with `WaveReadLaneFirst` in `7c649c422f6208e4.pixel` (fullscreen post-process) so all four fixed shaders run natively on AMD Radeon (fixing dark/black sky cloud patches while recovering major GPU FPS). Only the two float-bitpunned Ampere-only replacements (`f0c91b4d2578f5bf.compute` and `b1317a69b11072be.compute`) remain skipped on AMD.
- **FSR 4 Aliased-Resource Barrier Ordering & Tinted Car Glass Fix**: Resolved aliased host resources before recording `COMPUTE_READ` transitions in `fsr::dispatch` so aliased motion vectors and reactive masks synchronize cleanly before upscaling; left tinted car glass (`c5d4ff74b695d1f2`) at the kill by default on AMD to prevent flickering dark 2x2 quad artifacts.
- **Surgical AMD Pixel-Shader Heap Handle Preservation**: Replaced the over-broad v3.0.0 optimizer disables with targeted `keep_first_lane` (pixel shaders only) and `keep_non_uniform` preservation, plus a divergent-index uniformity guard in `createHandleFromHeap`, restoring full handle hoisting, loop-invariant motion, descriptor placement, and bitfield extraction optimizations without breaking AMD pixel descriptor addressing.
- **RDNA 2/3/4 Correctness & Ray Tracing Stability**:
  - Kept per-lane `split_join` descriptor joins non-uniform on AMD hosts to prevent shader compiler faults.
  - Masked `v_mbcnt_lo_u32_b32` / `v_mbcnt_hi_u32_b32` lane indices to `0..31` for Wave32 pixel shaders executing in 64-lane waves.
  - Added a saturating 4 GiB view guard for devices without `CreateByteOffsetViewsSupported` on native Windows (including RDNA 2), preventing `DXGI_ERROR_INVALID_CALL` device removals.
  - Restored global UAV barriers before ray-tracing index/position decoders, `InstanceWait::PriorWork`, and title-scratch AS builds, and deferred in-place TLAS hold swaps (`SwapShown`) to eliminate intermittent `0x887A0006` ray-tracing GPU page faults.

### AMD Performance Recovery & Lighting Stability
- **Performance Regression Reverted**: Restored full DXIL optimizer throughput across compute, vertex, and mesh shaders on AMD GPUs (recovering the ~20% FPS drop introduced by the earlier broad optimizer workaround) while keeping targeted pixel-shader `keep_first_lane` + `keep_non_uniform` protection.
- **Strict IEEE FP Default on RDNA 2/3**: Kept `FAST_FP` and `FAST_MUL_LEGACY` off by default on Radeon GPUs outside the RX 9000 allowlist so NaN/Inf guards, `v_med3_f32` NaN handling, and bit-exact `f16` conversions stay intact and prevent dark/bright indirect-lighting and shadow flashes. Optional manual overrides: `LEONI_AMD_FAST_FP=safe` (`0x19`) or `LEONI_AMD_FAST_FP=1` (full fast math).

### Runtime Optimizations & Frame-Time Stability
- **Default-ON Non-Blocking COM Reaper & Descriptor View Mirror**: Enabled `LEONI_OPT_RELEASE_HELD` (non-blocking `release_held` + bounded background D3D12 resource reaper thread) and `LEONI_OPT_VIEW_MIRROR` (lock-free stride/buffer mirror avoiding write-combined memory reads on descriptor updates) by default (opt-out via `=0`).
- **O(log N) DirectStorage Active Destination Index**: Replaced linear scanning of pending DirectStorage requests during streaming allocator reuse checks with a size-classed `BTreeMap` range index (`dstorage/destinations.rs`), cutting scheduler lock contention during streaming bursts.
- **Off-Lock Slab Heap Release**: Moved replaced 16 MiB `ownedslab` `ID3D12Heap` drops outside the slab mutex so heap release never stalls concurrent buffer placements.
- **Warm Pipeline Manifest Sync**: Included effective `loop_exit`, `join_edges`, and `defer_pixel_discards` settings in the warm pipeline manifest key while keeping runtime-only optimization knobs out of PSO invalidation.

### Launcher, Graphics Presets, Fallback Engine & Overlay
- **Console-Calibrated UQ Graphics Tiers (`UQ Smooth`, `UQ Balanced`, `UQ High`)**: Added **`UQ Balanced`** (exact midpoint between `UQ Smooth` and `UQ High`) and calibrated **`UQ High`** directly against Xbox Series X console defaults (keeping Full textures, `High` BVH to prevent faceted RT shadow-terminator triangles on curved vehicle panels, console Custom water & volumetrics in `UQ High`, and safe shadow flags `world_height_shadow_quality=0`, `directional_screen_space_shadow_quality=0`, `shadow_long_shadows=off`, `rt_directional_shadows=low`, `rt_local_shadows=low`).
- **Pre-Unified AMD Edition Fallback (`bin/leoni-amd.exe`)**: Bundled the exact pre-unified optimized AMD engine (with `x86-64-v3` codegen, Fat LTO, non-uniform descriptor handle handling, Wave64 scan loop guard, LEONI obsidian emerald-cyan compiling banner, full LEONI rebrand + log sanitization, and `%LOCALAPPDATA%\leoni\` default paths) as an optional manual fallback in the **Engine** tab, while keeping `LEONI Unified v3.0.1` as the `Auto` default on all GPUs.
- **Shared Shader Pack & Launcher Feature Parity**: Both `leoni-unified.exe` and `leoni-amd.exe` now share `bin/shader-replace-unified/`, `prepare-shaders --prepare-mode`, `bindings.ini` (`LEONI_MNK_BINDINGS`), 1024 MiB DirectStorage staging, Ultrawide, XeSS 3.0, and full `[picture]` settings parity (while gating Unified-only `AMD Radeon Anti-Lag 2` and `Even frame pacing` cleanly to Unified mode and removing the obsolete `bin/shader-replace-amd/` folder).
- Bumped **LEONI Unified Engine** (`bin/leoni-unified.exe`), **LEONI AMD Edition** (`bin/leoni-amd.exe`), **Launcher** (`LEONI.exe`), F9 HUD (`V3.0.1 XSX` / `V3.0.1 XSS` / `AMD V3.0.1`), F10 Quick Settings drawer, and the Windows installer (`PROJECT-LEONI-v3.0.1-Setup.exe`) to **v3.0.1**.

## Upgrading from v3.0.0
1. Run `PROJECT-LEONI-v3.0.1-Setup.exe` (or replace `LEONI.exe`, `bin/leoni-unified.exe`, and `bin/leoni-amd.exe` in your portable folder). Your saves in `%LOCALAPPDATA%\leoni\data\` are preserved.
2. Click **Pre-Warm Shaders** once before launching so the v3.0.1 shader and pipeline cache rebuilds cleanly with the updated AMD translation and replacement manifest.

## Release Artifacts & SHA-256 Checksums

| File | Size | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.0.1-Setup.exe` | 88.72 MB | `90946376E0744DDB707938EA810BF1D2A4BDCCB9119EE31D9D160BC2A7A3B269` |
| `LEONI.exe` | 1.79 MB | `1B8D9D03237238210EFD21FD2DA003A26B4D8B4600806F9BE74203F806FD6EED` |
| `bin/leoni-unified.exe` | 27.97 MB | `CFFED8066DC0EB679207385A53D98E94FBE93363E3285D56042718D58D56BA10` |
| `bin/leoni-amd.exe` | 27.83 MB | `07362FCE55182E8F2A13F8539A10CB5E189F6E1F39BE32BA460A9728C0E27A04` |
