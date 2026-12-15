# PROJECT LEONI v3.0.2 - ANR V.B20 Crash Fix & CPU Frame-Pacing Pack

PROJECT LEONI v3.0.2 fixes the recurring `0xc0000005` crash inside `nvngx_dlssg.dll` (ANR V.B20 Frame Generation) on systems running capture/overlay tools or ETW listeners, and packages the full lock-free CPU/GPU/RT/streaming performance improvements.

## What Changed in v3.0.2

### Critical Crash Fix (ANR V.B20 + D3D12 Agility SDK 1.620)
- **Root Cause**: Under D3D12 Agility SDK 1.620 (`D3D12Core.dll`), whenever an ETW listener with keyword `0x1000` is active (OBS Studio, Medal.tv, TikTok LIVE Studio, PresentMon, overlays), `D3D12Core.dll` clones a per-command-list `0x310`-byte heap vtable and frees it on command-list destruction. ANR V.B20 (`nvngx_dlssg.dll`) hooks `ID3D12GraphicsCommandList::Reset` and `ResourceBarrier` and caches every unseen heap vtable pointer in a permanent global `std::map` that its fallback matcher linearly scans and dereferences, causing `0xc0000005` use-after-free crashes (`nvngx_dlssg.dll+0x133f80` / `+0x134870`) plus thousands of warning writes and mutex stalls per minute.
- **Fix**: After `NVSDK_NGX_D3D12_CreateFeature`, `anrfg` restores `ID3D12GraphicsCommandList::Reset` (slot 10) and `ResourceBarrier` (slot 26) to their original D3D12 pointers while keeping `ID3D12CommandQueue::ExecuteCommandLists` hooked for ANR's Vulkan neural frame generation bridge. A fast `sanitize_command_list` guard in `allocators`, `host`, and `dlssfg` also cleans any command list created during the `CreateFeature` window.
- **Branding Hygiene**: Changed the crash reporter prefix from `larp:` to `leoni:` in `crates/larp-loader/src/crash.rs`, and updated `installer/leoni-setup.iss` to exclude `*.dmp` minidumps from installer packages.

### Bundled Engine & Launcher Improvements (since v3.0.1)
- **Lock-Free CPU & Host Subsystems**: Lock-free `HostHeap` bitset allocator (`#888`), non-target `TARGET_VIEW_EPOCH` filtering, collapsed `Host::submit` scans, `PriorityMode::Demand` translator priority, `WORKER_QUANTUM=1`, lock-free `List::state`, direct `thin::translate()`, 16-shard `LIST_COUNTERS`, stack-allocated `BARRIER_GROUPS`, Dynamic LPT subrender with 4-way Lighting/Phase 11 splits, lock-free `PageBits` watch table and `titleviews` seqlock, batched RT `publish_builds`, scoped UAV barriers, AVX2 XMA FFT, EcoQoS disabled, and Fat LTO (`codegen-units=1`).
- **Graphics Presets & Launcher**: Includes `UQ Balanced` and `UQ High` presets, responsive launcher UI, and full `v3.0.2` branding across `LEONI.exe`, `bin/leoni-unified.exe`, F9 overlay (`V3.0.2 XSX`/`XSS`), F10 Quick Settings (`UNIFIED v3.0.2`), and the Windows installer.

## Upgrade Instructions
1. Run `PROJECT-LEONI-v3.0.2-Setup.exe` (or replace `LEONI.exe` and `bin/leoni-unified.exe` in your portable `LEONI` folder).
2. Existing shader caches remain compatible (no cache invalidation required).

## SHA-256 Verification Checksums

| File | Size | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.0.2-Setup.exe` | 89.20 MB | `BEC94FB615E90C7C7EDD648AFE693B0C5264B81AB2F865BC5E64E7A41763D624` |
| `bin/leoni-unified.exe` | - | `54238CDA49B0ADB9329A9E041BF0DAFE81B40C7E8198AE6ED8B09DB0D406AC75` |
| `LEONI.exe` | - | `CC164E45FCC0F19C20458B2B90C863775BA7453DBEB1E6FC543F15E3039B69DE` |
