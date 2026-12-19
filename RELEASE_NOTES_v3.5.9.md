# PROJECT LEONI v3.5.9

Cumulative public release of **PROJECT LEONI**, covering all engine, stability, performance, visual accuracy, and native launcher upgrades since **v3.0.2** (spanning v3.1.0 through v3.5.9).

---

## What's New in v3.5.9

Built on the **LEONI Unified Engine** with **2-stage LLVM PGO, Fat LTO, and `x86-64-v3`** targeting **zero shader changes** and **zero visual quality loss**:

- **Package A: Background Thread Pool De-Escalation & Upload Recycling**
  - Caps non-rendering background pools (`larp-mips-burst` to 2 workers at `NORMAL`, `larp-wide` to 2 workers at `NORMAL`, `larp-apu` to 2 workers at `HIGHEST`) on `<= 16T` CPUs so title subrender and `thin` recording threads stop losing core time during fast traversal, while keeping `> 16T` CPUs at full multi-core capacity.
  - Recycles zeroed command upload buffers via lock-free thread-local and shared pools (`UPLOAD_POOL` / `TLS_UPLOADS`) and caches `sample_shadow_ram` over a lock-free 500 ms window.
- **Package B: Faster Texture Streaming & Descriptor Maintenance (`prep_tex_ms`)**
  - Pre-records placed textures directly into the mip cache (`made_ahead`), lowers worker GPU detile threshold from 256 KiB to 64 KiB, and lowers `placeline` per-frame promotion bursts from 64 MiB to 8 MiB.
  - Adds a seqlock fast path (`FastGrowSnapshot`) to `cardmem::may_grow()`, batches descriptor copies (`CopyDescriptors` / `CopyDescriptorsSimple`) and descriptor lock acquisitions (`make_batch`, `unmake_shown_batch_slice`, `texevents::*_batch`), and smooths `slotfree` high-watermark retirement (`64 -> 256 -> 512` with an upper 7/8 safety valve).
- **Package C & D: Command Submission & Single-Copy WC Heap Streaming (`prep_send_ms` / `host.rs`)**
  - Replaces O(N^2) barrier ordering in `plan_card_order` with an O(log N + K) static max-end interval tree (`IntervalIndex`), batches command-list closes (`CLOSE_BATCH = 4` across 2 close workers on `>= 12T`), and deduplicates layout transitions (`dedup_layout_indices`) and heap refreshes (`defer_unique_heap_refreshes`) prior to GPU submission.
  - Defaults `LARP_CBV_SCRATCH_REUSE` and `LARP_UPLOAD_TAILS` to enabled (opt-out supported) and writes non-overlapping and full-snapshot heap blocks directly left-to-right to write-combined VRAM without double copying.
- **Verified PGO Proof vs v3.5.8 (AMD RX 6800 16 GB + 8C/16T, 1080p Default LOD, Full Hardware RT, FSR 4.1.2 Ultra Quality)**
  - **100% Warm Boot Reliability**: 4/4 consecutive warm boots passed with 0 errors, 0 shader misses, 0 dropped card memory, `39.3 to 39.8 FPS` average, and `30.5 to 33.3 FPS` 1% lows (`p99 = 30.0 to 32.8 ms`).
  - **Sustained Capture-Free Comparison**: `v3.5.9` PGO cut median frame-to-frame jitter (`chg_med`) by **22.3%** (`3.95 ms -> 3.07 ms`), lowered `chg_p95` (`11.76 ms -> 10.55 ms`), lowered `prep` (`7.52 ms -> 6.87 ms`) and `nonp` (`16.40 ms -> 15.74 ms`), raised sustained 1% lows (`30.10 -> 31.28 FPS`, `p99 = 31.97 ms`), and held `42.2 to 45.0 FPS` across matched 3.7k to 4.6k draw windows (plus `34.9 FPS` during a 7,306-draw dense window) with 0 hitches and 0 visual regressions.
- **Bundled Fallback Promotion**: Verified **v3.5.8 PGO** is now bundled as **Fallback v3.5.8** (`bin/leoni-fallback.exe`), alongside **Fallback v3.4.4** (`bin/leoni-fallback-344.exe`), selectable in the launcher **Engine** tab.

---

## Cumulative Changelog Since Last Public Release (v3.0.2 to v3.5.9)

### 1. Upstream Engine Upgrades & VRAM Architecture (v3.1.0, v3.5.0)
- Upgraded the unified engine core across upstream `vodka v0.7.6` and `vodka v0.7.7` foundations while preserving all PROJECT LEONI customizations and branding (`LEONI_*` env switches, F9 HUD, F10 drawer).
- Adopted promoted shader bindings (`bin/shader-replace-unified/`), water DXIL shader replacements, 4 MiB producer-segregated copy slabs with GPU zero-fill, isolated 16 MiB geometry tile heaps and 32 MiB small card heaps, elastic pager shrinking, 0.5 s over-budget sparse unmap, and strict per-adapter / per-driver / per-PIX Windows PSO cache scoping.
- Enabled ZLIB DirectStorage store caching (`dstorage_store_zlib`, toggleable in the launcher) and bounded pager refusal spins for 8 GB to 16 GB VRAM stability.

### 2. Crash, GPU Reset (`0x887A0005/6/7`), & Visual Coherence Fixes (v3.1.0 to v3.5.8)
- **Relay Deadlock & GPU Reset Elimination**: Serialized `queues[GRAPHICS]`, `queues[COMPUTE]`, and `present_queue` submission locks (`self.submitted`), retained presented scene and overlay textures behind `present_fence`, defaulted the dedicated present queue to Frame Gen ON only (2-buffer direct graphics queue when FG is OFF for zero relay stalls and clean Anti-Lag 2 tracking; paced 3-buffer swapchain + dedicated present queue when FG is ON), and removed `D3D12_RESIDENCY_PRIORITY_LOW` from active upload/readback/shared heaps.
- **ANR V.B20 Frame Gen Stability**: Fixed D3D12 command-list vtable unwind (`Reset` / `ResourceBarrier`) preventing `0xc0000005` crashes, added guide-texture Enhanced Barrier transitions before FG dispatch, and resolved live ANR switching `0x887A002B` errors.
- **Safe Adaptive Deferred Recording & Full DRED Diagnostics**: Hardened `LEONI_DEFER_LISTS=auto` with direct bypass through boot/menus/Wave-1, added RT TLAS version guards (`rt::Versions::for_list_up_to`), fixed Wave 4 resource lifecycle locks, and added automatic full DRED breadcrumb dumps in `finish_failure` on device removal.
- **AMD RDNA 2 / 3 Visual Accuracy**: Fixed sky/lighting flickering and shadow/GI shading regressions on RDNA 2/3 (strict IEEE FP lighting accuracy by default), preserved pixel-shader first-lane heap handles, enforced spec-valid async compute Enhanced Barriers, kept Auto FSR 4.1.2 (FP16/FP8) clean without false warnings, and gated NVIDIA Reflex 2 Frame Warp cleanly on non-NVIDIA GPUs.

### 3. Dense-City CPU, Streaming & Tail-Latency Optimization Waves (v3.1.0 to v3.5.9)
- **v3.1.0 to v3.3.2**: Added AMD 13-SGPR root constant hoisting, VGPR/CFG passes (`LEONI_LOOP_EXIT`, `LEONI_JOIN_EDGES`), `v_perm_b32` / `v_movrels_b32` lowering, Wave64 compute retry, lock-free descriptor heap bitsets, 3-way Lighting / Phase 11 subrender splits, async D3D12 COM resource reaping (`LEONI_OPT_RELEASE_HELD`, default ON), descriptor view mirror (`LEONI_OPT_VIEW_MIRROR`, default ON), Even Frame Pacing (`LEONI_EVEN_PACING`), 1024-pt FFT audio DSP + optional MMCSS, and adaptive deferral hold backoff.
- **v3.4.0 to v3.5.5**: Refined core-aware scheduling across all CPU tiers (6 subrender + 6 thin workers on `<= 16T` CPUs to prevent thread preemption; full 8 subrender + 8 thin workers on `> 16T` CPUs), added submit-coordinated boost, ring card readback, early async command-list closing, CPU-bound sendprep gating, and schema v8 automatic migration of legacy `subrender_workers = 8` configs on `<= 16T` CPUs.
- **v3.5.6 to v3.5.9 (Waves 3 to 6)**: Added `CardWork` ring buffer, `prep_tex_ms` & `prep_send_ms` coalescing, unlocked D3D12MA 4K pooling, zero-priority-inversion streaming, background pool de-escalation, recycled `UPLOAD_POOL`, `made_ahead` mip pre-recording, 64 KiB GPU detile, lock-free `cardmem::may_grow()`, batched `CopyDescriptors`, O(log N + K) `IntervalIndex`, single-copy WC heap streaming, and 2-stage LLVM PGO + Fat LTO + `x86-64-v3`.

### 4. Native `LEONI.exe` Launcher & In-Game F9/F10 Upgrades (v3.1.0 to v3.5.9)
- **Hardware & System Diagnostics**: Added Live Segmented **VRAM Fit Meter** with 1-click **Trim to Fit / Undo**, **Context-Aware Crash & GPU-Reset Advisory Banner** (auto-parses `crashes.log`), native **Resizable BAR / SAM** and **SMBIOS RAM / XMP speed** diagnostics, and **Windows PC Setup & Stability** checks with 1-click UAC fixes for TDR 60s, Windows MPO, AMD ULPS, Pagefile, High-Performance GPU preference, and cache drive free space.
- **Graphics & World Controls**: Added **Default LOD** graphics preset (lighter CPU draw count while preserving full lighting, shadow, ray tracing, and texture quality), HDR10 calibration (Peak Brightness, Black Level, Brightness, HUD Paper White), Gamma, TAA, RCAS/CAS sharpening, Motion Blur controls, Free-roam Rain Fix, Auto Perf Alerts (`F11`), and ZLIB DirectStorage cache toggle.
- **GPU-Specific & Latency Controls**: Full UI parity for NVIDIA RTX (Ray Reconstruction, DLSS 5 Neural Rendering + Scale, DLSS Model Presets, INT8 acceleration, Reflex / Reflex 2 Frame Warp + Reach, DLSS FG Unlocker), AMD Radeon (FSR 4.1.2 FP16/FP8 / 3.1.6 pinning, FSR FG, native Anti-Lag 2), Intel Arc (XeSS 3.0 / XeFG), and ANR V.B20 (2X to 6X).
- **Controller, Engine Routing & UI Polish**: Added Left/Right analog stick sensitivity and response curve tuning (`linear` / `quadratic`), multi-engine selector (`Auto`, `Unified v3.5.9`, `Fallback v3.5.8`, `Fallback v3.4.4`) with backward-compatible config aliases, and fixed launcher toggle auto-scroll and root overflow bugs below the log dock.

---

## Upgrade & Cache Notes

- **Upgrading from v3.0.2**: Because v3.1.0 and v3.5.0 upgraded the engine to promoted shader bindings and `vodka v0.7.7`, pipelines will warm once on first launch (or via **Pre-Warm Shaders** in the launcher). Your existing saves (`%LOCALAPPDATA%\leoni\`) and settings (`leoni-config.json`) are preserved and automatically migrated to schema v8.
- **Upgrading from v3.5.x**: **0% shader or PSO cache invalidation**. Zero shader files changed in v3.5.9, so your existing warm shader and pipeline cache carries over immediately.
- **Credits**: Powered by the upstream `vodka` compatibility engine (`skuza-oss/vodka`), DirectX 12 Agility SDK, AMD FidelityFX SDK, NVIDIA DLSS SDK, Intel XeSS SDK, and ANR V.B20.

---

## SHA-256 Verification Checksums

| File | Size (Bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.5.9-Setup.exe` | `115,263,094` | `E6A5164FFD08495BCC0DC9CB765B2A1512AA2AD457C4527D3454F73231424070` |
| `LEONI.exe` | `2,074,112` | `D3DB94D267D52727D1C8107EE26301DADEDDB311CDC92814D8605795C1786BCC` |
| `bin/leoni-unified.exe` (v3.5.9 PGO) | `36,606,976` | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
| `bin/leoni-fallback.exe` (v3.5.8 PGO) | `36,520,448` | `B1D68F17F3494C4DFB14F588EEC69BBBACB8DB9A387B7044DFF605F11F679A66` |
| `bin/leoni-fallback-344.exe` (v3.4.4) | `30,992,896` | `7FFC0F34B70258E7F48E71A751986310B4C24A71D7453936CBE3C5A21AEEADE8` |
