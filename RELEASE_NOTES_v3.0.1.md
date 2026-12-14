# PROJECT LEONI v3.0.1 - AMD RDNA Shader, Barrier & Performance Fix

PROJECT LEONI v3.0.1 resolves the AMD Radeon near-field black terrain rendering bug, restores and improves GPU frame-rate performance on Radeon RDNA 2/3/4 cards, and hardens async compute queue and hardware ray tracing synchronization across the **LEONI Unified Engine** (`bin/leoni-unified.exe`).

## What Changed in v3.0.1

### AMD Radeon Rendering & Barrier Fixes
- **Async Compute Queue Enhanced Barrier Enum Fix**: Corrected `D3D12_BARRIER_LAYOUT` translation for `DIRECT_QUEUE_*` (`18..=23` -> `24..=29`) and fixed the scrambled `COMPUTE_QUEUE_*` (`25..=29`) layout-to-access masks on compute command lists, preventing dropped UAV/SRV synchronization and DCC decompression failures on async compute workloads.
- **AMD-Safe Replacement Shader Gating**: Automatically skips 6 Wave32/float-bitpunned replacement shaders (`eae3498e6553afa8.compute`, `f0c91b4d2578f5bf.compute`, `0908c3a85098c08c.compute`, `a25ed0e3d4d521ba.compute`, `b1317a69b11072be.compute`, and `7c649c422f6208e4.pixel`) on AMD Radeon hosts so they use the clean translated path with AMD `R32_UINT` classifier buffers, `WaveReadLaneFirst` heap handles, and Wave64 compatibility. NVIDIA hosts keep all replacements unchanged.
- **Surgical AMD Pixel-Shader Heap Handle Preservation**: Replaced the over-broad v3.0.0 optimizer disables with targeted `keep_first_lane` (pixel shaders only) and `keep_non_uniform` preservation, plus a divergent-index uniformity guard in `createHandleFromHeap`, restoring full handle hoisting, loop-invariant motion, descriptor placement, and bitfield extraction optimizations without breaking AMD pixel descriptor addressing.
- **RDNA 2/3/4 Correctness & Ray Tracing Stability**:
  - Kept per-lane `split_join` descriptor joins non-uniform on AMD hosts to prevent shader compiler faults.
  - Masked `v_mbcnt_lo_u32_b32` / `v_mbcnt_hi_u32_b32` lane indices to `0..31` for Wave32 pixel shaders executing in 64-lane waves.
  - Added a saturating 4 GiB view guard for devices without `CreateByteOffsetViewsSupported` on native Windows (including RDNA 2), preventing `DXGI_ERROR_INVALID_CALL` device removals.
  - Restored global UAV barriers before ray-tracing index/position decoders, `InstanceWait::PriorWork`, and title-scratch AS builds, and deferred in-place TLAS hold swaps (`SwapShown`) to eliminate intermittent `0x887A0006` ray-tracing GPU page faults.

### AMD Performance Recovery & Boost
- **Performance Regression Reverted**: Restored full DXIL optimizer throughput across compute, vertex, and mesh shaders on AMD GPUs (recovering the ~20% FPS drop introduced by the earlier broad optimizer workaround).
- **Safe AMD Fast-FP (`0x19`)**: Enabled NaN/Inf-safe fast floating-point math (`UnsafeAlgebra | nsz | arcp`, stripping `nnan`/`ninf` and keeping legacy multiply exact) by default on Radeon GPUs outside the RX 9000 allowlist, unlocking hardware `FMax`/`FMin`/`Frac`/`FMad`/reciprocal codegen without spreading NaN/Inf shadow artifacts. Override with `LEONI_AMD_FAST_FP=0` (strict) or `LEONI_AMD_FAST_FP=1` (full fast math).

### Launcher, Fallback Engine, Overlay & Versioning
- **Pre-Unified AMD Edition Fallback (`bin/leoni-amd.exe`)**: Bundled the exact pre-unified optimized AMD engine (with `x86-64-v3` codegen, Fat LTO, non-uniform descriptor handle handling, Wave64 scan loop guard, LEONI obsidian emerald-cyan compiling banner, full LEONI rebrand + log sanitization, and `%LOCALAPPDATA%\leoni\` default paths) as an optional manual fallback in the **Engine** tab, while keeping `LEONI Unified v3.0.1` as the `Auto` default on all GPUs.
- **Shared Shader Pack & Launcher Feature Parity**: Both `leoni-unified.exe` and `leoni-amd.exe` now share `bin/shader-replace-unified/`, `prepare-shaders --prepare-mode`, `bindings.ini` (`LEONI_MNK_BINDINGS`), 1024 MiB DirectStorage staging, Ultrawide, XeSS 3.0, and full `[picture]` settings parity (while gating Unified-only `AMD Radeon Anti-Lag 2` and `Even frame pacing` cleanly to Unified mode and removing the obsolete `bin/shader-replace-amd/` folder).
- Bumped **LEONI Unified Engine** (`bin/leoni-unified.exe`), **LEONI AMD Edition** (`bin/leoni-amd.exe`), **Launcher** (`LEONI.exe`), F9 HUD (`V3.0.1 XSX` / `V3.0.1 XSS` / `AMD V3.0.1`), F10 Quick Settings drawer, and the Windows installer (`PROJECT-LEONI-v3.0.1-Setup.exe`) to **v3.0.1**.

## Upgrading from v3.0.0
1. Run `PROJECT-LEONI-v3.0.1-Setup.exe` (or replace `LEONI.exe`, `bin/leoni-unified.exe`, and `bin/leoni-amd.exe` in your portable folder). Your saves in `%LOCALAPPDATA%\leoni\data\` are preserved.
2. Click **Pre-Warm Shaders** once before launching so the v3.0.1 shader and pipeline cache rebuilds cleanly with the updated AMD translation and replacement manifest.

## Release Artifacts & SHA-256 Checksums

| File | Size | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.0.1-Setup.exe` | 88.69 MB | `86DD16EA07A75259A6F53629DE41345BD585E8E0CF2306AA4CC444F943FD4F26` |
| `LEONI.exe` | 1.79 MB | `C57A51D67CBCF222E783C4A4F4C445F1E9A9A7A9E1BF6925FE6D4662908BC617` |
| `bin/leoni-unified.exe` | 27.96 MB | `72C8B0E80EBC6FFF425A5BC4F018245826D5AF97992D8F94D30A929E628C0733` |
| `bin/leoni-amd.exe` | 27.83 MB | `07362FCE55182E8F2A13F8539A10CB5E189F6E1F39BE32BA460A9728C0E27A04` |
