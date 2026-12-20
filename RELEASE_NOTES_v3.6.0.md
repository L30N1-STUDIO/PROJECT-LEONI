# PROJECT LEONI v3.6.0

Public release of **PROJECT LEONI v3.6.0**, targeting frame-pacing stability, 1% lows, live-streaming CPU headroom on `<= 16T` CPUs, texture preparation spike elimination, and ray-tracing BLAS memory compaction with **zero shader changes** and **0% shader cache rebuild** from v3.5.x.

---

## What's New in v3.6.0

Built on the **LEONI Unified Engine** with **2-stage dual-path LLVM PGO, Fat LTO, and `x86-64-v3`** while keeping full visual fidelity:

- **Packet 1: Barrier-Safe Budgeted Texture Prep (`prep_tex_ms` Spike Elimination)**
  - Adds a strict `!ready()` visibility gate so newly promoted textures cannot leak into shader-resource views while still in `COPY_DEST` layout.
  - Drains already-ready texture events first under bounded per-submission caps (`due_capped(256)`, `lingered_capped(finished, 128)`, `linger_batch`) and atomically bounded mip queues (`mips::take_bounded`) that never split a single texture's upload-to-show sequence across submissions.
  - Paces descriptor heap compaction, offloads retired D3D12 resource releases onto `leoni-reaper` in a single lock acquisition (`retire_resources`), and skips uncommitted `detile_gpu` virtual ranges in O(1) via `VirtualQuery`.

- **Packet 2: 8C/16T & Live-Stream Anti-Jitter Scheduling (`list/thin.rs` + `adapt.rs`)**
  - Eliminates CPU priority inversion on `<= 16T` processors (`PriorityMode::Demand` on `<= 16T`, `AboveNormal` on `> 16T`), gates worker priority boosts on active submission state, tunes `LARGE_CHUNK=512` and `BG_GIANT_BOOST_CAP=1` for `<= 16T`, and guarantees exact `handoff()` wakeups when queued work crosses the threshold.
  - Adds pooled `p95` / `p99` and calibrated sawtooth frame-to-frame jitter quality-veto gates (`quality_veto`) plus a 2-tier live health watchdog during 60s / 300s / 900s adaptive holds so `LEONI_DEFER_LISTS=auto` automatically protects frame pacing and 1% lows on saturated 8C/16T CPUs (including while live-streaming) without false-vetoing healthy `> 16T` parallel wins.

- **Packet 3: Lower `prep_send_ms` Overhead & Fixed RT BLAS Slab Compaction**
  - Replaces busy-wait spin loops in `heapfeed/direct.rs` with OS-friendly `WaitOnAddress`, caps `heapfeed.rs` yield loops to 24 iterations, keeps warm staging arenas resident (`MIN_WARM_ARENAS`), chunks `sparse.rs` dead/high-pressure unmaps (`32` chunks per submit), and pre-populates 3 `CardWork::check` slots.
  - Fixes the `relay_land -> lander()` `ListAccess` ordering race (`Deferred::on_land` releases `ListAccess` before `Late::Write` / `Late::Signal`), unlocking live title ray-tracing BLAS compaction (**258 to 288 title BLASes compacted in 60s**, reducing compacted BLAS VRAM from ~30 MB to ~17 MB, ~43% savings, with `title_compacted` telemetry).

- **Verified Dual-Path PGO Proof vs v3.5.9 (AMD RX 6800 16 GB + 8C/16T, 1080p Default LOD, Full Hardware RT, FSR 4.1.2 Ultra Quality)**
  - **100% Reliability & Visual Integrity**: 4/4 consecutive warm boots + sustained runs + 3/3 visual frame inspections passed with **0 errors**, **0 cardwaits**, **0 cardmem drops**, **0 shader misses** (`105,420` warm manifest entries), and spotless hardware ray-tracing visuals.
  - **Clean 3-Way A/B at Matched Dense Load (~7,330 draws)**:
    - `v3.5.9` PGO (`DEFER_LISTS=auto`): `30.78 FPS` avg, `64.3%` windows >= 30 FPS, `p95 = 41.55 ms`, `p99 = 44.21 ms`, `1% low = 22.62 FPS`, `chg_med = 6.59 ms`, `chg_p95 = 17.02 ms`, `prep = 7.47 ms`, `rt_comp = 0`.
    - `v3.6.0` PGO (`DEFER_LISTS=auto`, quality-veto protecting pacing): **`p95 = 40.59 ms`** (`-0.96 ms`), **`p99 = 43.04 ms`** (`-1.17 ms`), **`1% low = 23.23 FPS`** (`+0.61 FPS`), **`chg_med = 1.37 ms`** (**-79.2%** smoother), **`chg_p95 = 5.91 ms`** (**-65.3%** smoother), **`prep = 5.86 ms`** (**-21.6%** faster), **`rt_comp = 258`** (`avg = 27.36 FPS`).
    - `v3.6.0` PGO (`DEFER_LISTS=1`, explicit parallel override): `30.71 FPS` avg (at `7,351 draws`), **`85.7%` windows >= 30 FPS** (**+21.4 percentage points** vs v3.5.9), **`p50 = 32.47 ms`** (`-0.67 ms`), **`chg_med = 5.87 ms`** (`-10.9%`), **`prep = 7.27 ms`**, **`rt_comp = 278`**.

- **Bundled Fallback Promotion & Launcher v3.6.0**
  - Verified **v3.5.9 PGO** is now bundled as **Fallback v3.5.9** (`bin/leoni-fallback.exe`), alongside **Fallback v3.4.4** (`bin/leoni-fallback-344.exe`), selectable in the launcher **Engine** tab (with full backward-compatible config aliases for `v3.5.9`, `v3.5.8`, `v3.5.3`, `v3.4.5`, and `v3.4.4`).
  - Updated `LEONI.exe` native launcher to v3.6.0 (`22/22` unit tests passing) and rebuilt `PROJECT-LEONI-v3.6.0-Setup.exe`.

---

## Upgrade & Cache Notes

- **Upgrading from v3.5.x**: **0% shader or PSO cache invalidation**. Zero shader files changed in v3.6.0, so your existing warm shader and pipeline cache carries over immediately.
- **Upgrading from v3.0.2**: Pipelines warm once on first launch (or via **Pre-Warm Shaders** in the launcher). Your existing saves (`%LOCALAPPDATA%\leoni\`) and settings (`leoni-config.json`) are preserved automatically.
- **Deferred Command Lists Tip (`8C/16T`)**: Leave `LEONI_DEFER_LISTS=auto` for the smoothest frame pacing, higher 1% lows, and clean live-streaming CPU headroom. If playing offline without stream capture and maximizing average FPS is your priority, you can switch Deferred Command Lists to **On** (`1`).
- **Credits**: Powered by the upstream `vodka` compatibility engine (`skuza-oss/vodka`), DirectX 12 Agility SDK, AMD FidelityFX SDK, NVIDIA DLSS SDK, Intel XeSS SDK, and ANR V.B20.

---

## SHA-256 Verification Checksums

| File | Size (Bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.6.0-Setup.exe` | `115,491,334` | `EE51FA009B14193DC6C465B51A490F9172F737F8FA92925C1D3AEAA3267C09CD` |
| `LEONI.exe` | `2,074,624` | `9B09C61BFE5AD7FE3CC09AC131E6E60F7E3BF2E6B408BE0822F135333E175F41` |
| `bin/leoni-unified.exe` (v3.6.0 PGO) | `36,684,800` | `B21C9CF7C2B9C30DEFE5FAEB56720D9FE580CA3FBB77912D0B8AB87A9DB01FFA` |
| `bin/leoni-fallback.exe` (v3.5.9 PGO) | `36,606,976` | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
| `bin/leoni-fallback-344.exe` (v3.4.4) | `30,992,896` | `7FFC0F34B70258E7F48E71A751986310B4C24A71D7453936CBE3C5A21AEEADE8` |
