# PROJECT LEONI v4.0.0 Release Notes

**Changes since `v3.7.1` (last public release).**

PROJECT LEONI v4.0.0 delivers a major engine CPU architecture overhaul in **LEONI Unified Engine v4.0.0**, a ground-up Dark Minimalist redesign of the **PROJECT LEONI Desktop Launcher (`LEONI.exe` v4.0.0)** with full feature exposure, **5 dedicated PS5 Pro hardware presets**, a built-in **Native Mod Manager** (`.dll` / `.asi` / `.zip` + ViceHook host support), and **GitHub Releases Check Update & Auto-Update**.

---

## Highlights (What's New Since v3.7.1)

### 1. Extreme Engine CPU & Memory Overhaul (`leoni-unified.exe` v4.0.0)
- **Draw, Descriptor & Tablefill Hot-Path Redesign**:
  - Replaces indirect descriptor lookups and per-draw stack `memcpy`/`memset`/`memcmp` (~2.8 KiB/draw) with direct `NonNull<Translated>` pointers, `LastBind` + change-detecting `root_dirty` / `transient_bounds` fast paths, batched dynamic view publishes, and sparse-clear `CompactStanding::restore_into`.
  - Hoists `&mut StagedMemo` (expanded to 1,024-set associativity) and `&mut FedTableSrvCache` out of inner loops, adds O(1) `Sent::const_idx` + `Stage::simple_user_data`, and introduces single-TLS `NoteState` with O(1) LIFO pops in `tablefill.rs`.
  - Fixes `View::Placed` streamed textures to take the `Steady::StaticTexture` fast path (`copy_dst_writes`), cutting `promoted_table_view_slot` CPU cost by ~38%, and replaces per-list COM `AddRef`/`Release` churn with `RETIRED_HOST_PIPELINES` epoch retirement.
  - Expands `HostList` caches 4x (`256 / 256 / 128`), adds 64-byte destination-aligned AVX2 write-combining copy peels in `safecopy.rs`, shards `heapfeed.rs` across 32 shards with recent-entry deduplication, and tightens texture event drain budgets (`1.0 ms` pass / `2.0 ms` frame, `48 / 24 / 8` caps) to prevent streaming hitches.
- **Memory, RT & Shader Architecture Upgrades**:
  - Adds poolheap tile batching, sparse fast paths, async heapfeed refill, RT BLAS compaction with LiveSlab ring management, and long-session memory leak fixes.
  - Adds opt-in Radeon shader floating-point tuning (`LEONI_AMD_GEOM_FAST_FP`, `LEONI_AMD_SAFE_HW_FP`), RT rehydration fast trace (`LEONI_RT_REHYDRATE_FAST_TRACE`), and dedicated async Opus/DSP audio threading controls (`LEONI_AUDIO_ASYNC`, `LEONI_AUDIO_BUFFER_MS`).
  - Improves weapon zoom scope stability when Frame Generation is active.
- **Opt-In Adaptive City Cull**:
  - Adaptive dense-city LOD stepping is now opt-in (`LEONI_ADAPTIVE_CITY_CULL=1`, default **Off**) so native fixed LOD stays untouched by default and can be toggled directly from the launcher Play screen.

### 2. Reworked Dark Minimalist Desktop Launcher (`LEONI.exe` v4.0.0)
- **Obsidian Minimalist Redesign**:
  - Matte obsidian surfaces (`#090B0E` / `#0C0F14` / `#11151C`), crisp 1px hairline rows (zero nested boxes), bundled `Plus Jakarta Sans` + `IBM Plex Mono` typography, classic PROJECT LEONI emblem, and restrained emerald-cyan (`#12D6A0`) focal accents matching the F9/F10 in-game overlay.
  - Clean Play home screen with active profile readout, hardware spec line, 1-line **VRAM Fit** bar (accurately showing `PS5 Pro`, `Series X`, or `Series S`), and **4 live Quick Controls** (**Ray Tracing**, **Frame Generation**, **Adaptive City Cull**, **Performance Overlay**).
- **Command Search (`Ctrl+K`) & Per-Section Reset**:
  - Press `Ctrl+K` (or click **Search settings** in the sidebar) to search across all tabs by label, description, config key, RAGE key, or `LEONI_*` variable with title-first ranking, instant tab jump, automatic accordion expansion, and row highlighting.
  - Every settings tab includes a dedicated **Reset** button that restores only that section to canonical defaults.
- **Full Feature Exposure (168 Configurable Settings)**:
  - Exposes all previously hidden runtime tuning fields (`pipeline_wait_ms`, `keep_drawn_pipelines`, `keep_world_load`, `wait_spin_us`, `copy_memo`, `audio_lock`) alongside all new v4.0.0 CPU, texture drain, shader FP, and audio controls.
  - Adds **Experimental: RAGE Graphics & RT Overrides** (28 fine-grained `[untested]` keys in **World** covering RT shadows, BVH, cascades, GI, reflections, water, LOD, grass, trees, tessellation, particles, decals, hair, and VRS) that write to `settings.ini` only when changed from `Default`.
  - Adds **Custom Environment Overrides** (multiline `KEY=VALUE` editor in **System**) for passing any raw `LEONI_*` or `LARP_*` variable.

### 3. Five Dedicated PS5 Pro Hardware Presets
- Adds a **PS5 Pro** filter alongside `All`, `Recommended`, `Series X`, and `Series S` on the Play tab with 5 curated presets:
  - **PS5 Pro 1080p Ultra Quality** (0.77x upscaling, Full RT, FG Off)
  - **PS5 Pro 1080p Fluid + FG 2X** (0.77x upscaling, Full RT, ANR 2X / DLSS FG 2X)
  - **PS5 Pro 1440p QHD Quality** (0.67x upscaling, Full RT, FG Off)
  - **PS5 Pro 1440p Fluid + FG 2X** (0.67x upscaling, Full RT, ANR 2X / DLSS FG 2X)
  - **PS5 Pro 4K UHD + FG 2X** (0.58x upscaling, Full RT, ANR 2X / DLSS FG 2X)
- Automatically evaluates 12 GB+ VRAM requirements and configures Ray Reconstruction + Reflex Boost on compatible NVIDIA RTX GPUs.

### 4. Built-In Native Mod Manager (`Mods` Tab)
- Dedicated **Mods** tab integrated with the engine's native plugin loader (`LEONI_MODS_DIR`, defaulting to `<install>\mods`, while also scanning `bin\mods`).
- **Add Mod**: Install `.dll`, `.asi`, or `.zip` mod bundles directly via file dialog (automatically extracts companion `.ini`, `.json`, `.toml`, `.cfg` config files).
- **Per-Mod Enable / Disable**: Non-destructively toggles individual mods on or off by renaming `.asi`/`.dll` to `.disabled` (ignored by both the engine and `ViceHook.dll`).
- **ASI Host & Companion Config Detection**: Automatically flags `ViceHook.dll` as `ASI HOST`, notes `.asi` plugins delegated to ViceHook, marks mods with companion configs (`CONFIG`), includes a 1-click **Enable Native Mods** master switch (`LEONI_NO_MODS`), and uses 2-step confirmation for safe removal.

### 5. GitHub Releases Check Update & Auto-Update
- Connects directly to `L30N1-STUDIO/PROJECT-LEONI` GitHub Releases (configurable in **System -> Software Updates (GitHub)**).
- Supports automatic background update checks on startup, a clean Play-screen notification banner when a newer release is published, manual **Check for Updates**, and 1-click **Update Now** / opt-in **Auto-Install Updates** that downloads the official installer over TLS, verifies file size, and runs an unattended Inno Setup upgrade into the current installation folder while preserving saves, caches, and `leoni-config.json`.

---

## Upgrade & Shader Cache Notes

- **Upgrading from `v3.7.x`**:
  - **Shader Cache**: Updated shader compiler flags (`AMD_GEOM_FAST_FP`) and 4 updated DXIL replacement shaders may trigger a short incremental pipeline refresh on first launch for affected shaders; existing drawn pipeline manifests and caches remain compatible.
  - **Saves & Settings Preserved**: Your existing saves (`%LOCALAPPDATA%\leoni\`), shader caches, and `leoni-config.json` are preserved automatically across the v4.0.0 schema upgrade.
- **Bundled Fallback Engines**: Continues to bundle verified **LEONI Fallback v3.6.0** (`bin/leoni-fallback.exe`) and **LEONI Fallback v3.5.9** (`bin/leoni-fallback-359.exe`) selectable from the **Engine** tab.

---

## Verification Summary

- **Launcher Unit Tests**: `31/31` tests passed in `leoni-launcher` (`v4.0.0`), covering v4.0.0 engine switches, custom environment parsing, 28 RAGE `[untested]` overrides, PS5 Pro presets, SemVer/GitHub updater validation, and the native Mod Manager scanner/toggle/ViceHook logic.
- **Engine & Overlay Unit Tests**: `258/258` tests passed (`larp` 210 + `larp-overlay` 48) plus targeted `larp-gpu` draw, descriptor, tablefill, safecopy, heapfeed, and texevents suites.
- **Live Gameplay Profiling**: Verified on `leoni-unified.exe` v4.0.0 with 0 runtime errors, 0 gameplay hitches after world entry, lower host CPU usage (`18.3% -> 16.1%`), and lower driver overhead (`4.0% -> 3.3%`).
- **Browser UI Verification**: Verified all 7 tabs (`Play`, `Display`, `World`, `Frame Gen`, `Engine`, `Mods`, `System`), `Ctrl+K` command search, PS5 Pro preset filter, live GitHub Releases check, and `LEONI_MODS_DIR` preview with 0 console errors and 0 layout overflows.

---

## Credits

- **Upstream Engine**: Built on `skuza-oss/vodka` (`v0.8.1`), extended with PROJECT LEONI v4.0.0 CPU/GPU runtime optimizations, modern F9/F10 overlays, native desktop launcher, Mod Manager, GitHub updater, and installer packaging.
- **Runtime SDKs**: DirectX 12 Agility SDK, AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG / Anti-Lag 2), NVIDIA DLSS SDK (SR / RR / FG / Reflex), Intel XeSS SDK (XeSS 3.0 / XeFG), and ANR V.B20 neural frame generation runtime.

---

## SHA-256 Verification Checksums

| File | Size (bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v4.0.0-Setup.exe` | 117,960,580 | `980B02A2CC6FF06844C7662F70E887FC90F0D06EDE72A39AEC76531B6B248D5D` |
| `LEONI.exe` (v4.0.0) | 2,400,768 | `D31C65510DAE1FA6A4F715B8EE7E5C97DCCB6EDA0C7723025DA2277C4320001B` |
| `bin/leoni-unified.exe` (v4.0.0) | 36,921,344 | `3564C5D7D502922A0F146AFE7992EE0DDA716F3E4D6AC3C8EEF76A615DA0D190` |
| `bin/leoni-fallback.exe` (v3.6.0 PGO) | 36,684,800 | `B21C9CF7C2B9C30DEFE5FAEB56720D9FE580CA3FBB77912D0B8AB87A9DB01FFA` |
| `bin/leoni-fallback-359.exe` (v3.5.9 PGO) | 36,606,976 | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
