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

### Launcher, Overlay & Versioning
- Bumped **LEONI Unified Engine** (`bin/leoni-unified.exe`), **Launcher** (`LEONI.exe`), F9 HUD (`V3.0.1 XSX` / `V3.0.1 XSS`), F10 Quick Settings drawer (`UNIFIED v3.0.1`), and the Windows installer (`PROJECT-LEONI-v3.0.1-Setup.exe`) to **v3.0.1**.

## Upgrading from v3.0.0
1. Run `PROJECT-LEONI-v3.0.1-Setup.exe` (or replace `LEONI.exe` and `bin/leoni-unified.exe` in your portable folder). Your saves in `%LOCALAPPDATA%\leoni\data\` are preserved.
2. Click **Pre-Warm Shaders** once before launching so the v3.0.1 shader and pipeline cache rebuilds cleanly with the updated AMD translation and replacement manifest.

## Release Artifacts & SHA-256 Checksums

| File | Size | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.0.1-Setup.exe` | 96.48 MB | `E5F4B2DD0A0456BFB57C265388AB1762F201FA3FA4DDE02BF369A1656A54DDA5` |
| `LEONI.exe` | 1.80 MB | `2BFC628D42136875B376D913A76DCD3C2C3173FED0A561C154D27C2D7875BC77` |
| `bin/leoni-unified.exe` | 27.96 MB | `72C8B0E80EBC6FFF425A5BC4F018245826D5AF97992D8F94D30A929E628C0733` |
| `bin/leoni-amd.exe` | 20.39 MB | `5D51D4DFAF1AD505471BD2AAB84C2BC2B015C7525BA0DBDD5241DE4FB9780CEF` |
