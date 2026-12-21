# PROJECT LEONI v3.7.0 Release Notes

PROJECT LEONI v3.7.0 rebases **LEONI Unified Engine** onto upstream `vodka v0.8.1` (`da4549a`) while carrying forward every PROJECT LEONI CPU, streaming, memory, RT, and GPU optimization, introducing a redesigned modern F9 performance HUD, upgrading `LEONI.exe` with all `vodka v0.8.0`/`v0.8.1` launcher controls, promoting verified `v3.6.0` and `v3.5.9` fallbacks, and shipping a fresh 2-stage dual-path LLVM PGO + Fat LTO (`x86-64-v3`) unified binary.

---

## Highlights

### 1. Upstream `vodka v0.8.1` Engine Rebase + Complete LEONI Port
- **Rebased on `skuza-oss/vodka` `v0.8.1`**: Brings upstream deferred upload plumbing, updated DXIL shader translation, improved ray-tracing and residency behavior, and updated driver/overlay architecture.
- **All LEONI Optimizations Preserved**: Barrier-safe budgeted texture preparation (`prep_tex_ms` spike prevention and `!ready()` SRV barrier discipline), `<= 16T` anti-jitter adaptive deferred command lists with quality-veto gating and live health watchdog, `WaitOnAddress` heap submission, live RT BLAS slab compaction, promoted bindings, per-adapter PSO cache scoping, 4-tier WDDM residency, Even Pacing, AMD Anti-Lag 2, ANR V.B20 (up to 6X), and 1024-pt FFT audio DSP.
- **Independent Concurrency & D3D12 Soundness Audit Fixes**:
  - `texevents.rs`: Prevented potential `leoni-tex-watch` wait deadlock on unenqueued local `Late` uploads (`read_late_nowait`) and carried `head_aged` through `BudgetedPartition::NeedPass1` so aged uploads cannot starve mirrors or remakes.
  - `dlssfg.rs`: Cleared stale `OBSERVED` frame-generation status across `step_aside`, warmup, switches, and failed `Present` calls.
  - `rt.rs`: Kept `COPY_ACCESS` guards held across command-list replays until reset/release.
  - `descriptor/host.rs`: Enforced `revoke_write` ahead of `read_record::<3>` inside `HostHeap::make_batch`.
  - `vendor.rs`: Scoped uncompacted-pool fallback cleanly so explicit non-AMD architecture profiles are respected.
- **Fresh Clean DXIL Shader Pack (`bin/shader-replace-unified/`)**: Ships 183 freshly compiled DXIL files (including 13 AMD-safe `[branch] if (hit)` guarded ray-query replacement shaders and Blackwell `-Od` shadow sidecar) with all 18 retired shader stems excluded.
- **Full Test Suite Verified**: All 3,458 Rust workspace tests across all 14 engine crates and all 28 launcher unit tests pass with 0 failures.

### 2. Classic PROJECT LEONI Branding, Right-Docked F10 Drawer & Gamepad Cursor Fix
- **Restored Classic Emblem & Emerald-Cyan Accent Across All Overlays**: Embeds the original 48x48 PROJECT LEONI emblem with Obsidian-Slate (`#0B0F17`) panels, signature Emerald-to-Cyan (`#16D69C` -> `#48E0FF`) top gradient hairline, and Cyan `PROJECT LEONI` branding across F9, F10, and notices.
- **Modern F9 Telemetry HUD (`V3.7.0 PS5 PRO` / `V3.7.0 XSX` / `V3.7.0 XSS`)**: Displays the active profile badge (`PS5 PRO`, `XSX`, or `XSS`), hero FPS & frame-time display, `1% low / 0.1% low / Longest` tail strip, dynamic Limiter advisor card, aligned `Scene / Output / Upscaler / Frame Gen / Ray Tracing` rows, `GPU Busy` bar with `MB/f` throughput, `Pipelines`, multi-pool semantic `VRAM` bar + 2-column MB/GB legend, `Shared VRAM`, `Commit RAM`, `Game CPU`, `Busiest thread`, `System CPU`, `Free RAM`, and a recessed anti-aliased graph bay with non-overlapping peak axis labels and 3-channel micro-sparklines (`FPS`, `CPU`, `VRAM`).
- **Right-Docked F10 Quick-Access Drawer**: Restores the classic right-docked drawer layout (`660x960`, flush right edge) keeping the left ~62% of the game viewport and top-left F9 HUD unobstructed, with header telemetry/VRAM bar, horizontal tabs, scrollable controls, anchored inspector panel, and live wiring for **ANR Frame Generation (2X to 6X)** and **AMD Radeon Anti-Lag 2**.
- **Gamepad Cursor Auto-Hide Fix**: Enables pad cursor auto-hide by default (`LEONI_HIDE_PAD_CURSOR=1`), keeps the pointer hidden across mouse tremor during gamepad play (`controls_mode = pad` emits `LEONI_MNK=0`), displays the pointer cleanly when F10 opens, and re-hides it immediately on F10 close even while a thumbstick is moving (`F6` toggles manual cursor unlock).

### 3. Reworked Desktop Studio Launcher (`LEONI.exe` v3.7.0) & Dual Verified Fallbacks
- **Modern Sidebar Studio `LEONI.exe` (v3.7.0)**: Architectural desktop rework with a 224px left navigation sidebar (collapsing to a compact topbar below 880px), unified Obsidian-Slate & Emerald-Cyan design language, framed atmospheric profile hero (removing generic runtime banners), asymmetric `VRAM Fit` + `Your PC` row with accurate `PS5 Pro` / `PS5 Pro Base` / `PS5 Pro Detail` VRAM labeling across custom graphics presets, canonical `vodka v0.8.1` keys across all 9 graphics presets (`lod_scale`, `max_tex_upgrades_per_frame`, `decoration_resolution_shift`, `ped_max_texture_quality`, `ped_prop_max_texture_quality`, `vehicle_max_texture_quality`, `weapon_max_texture_quality` plus legacy alias compatibility and automatic stale-key cleanup), warm manifest reuse across launcher runtime toggles, streamlined `Launch Profiles`, slim collapsible `Runtime Output`, and all `vodka v0.8.0`/`v0.8.1` launcher controls.
- **Dual Verified Fallbacks (`Engine` Tab)**:
  - Primary: **LEONI Unified v3.7.0** (`bin/leoni-unified.exe`, PGO + Fat LTO).
  - Fallback 1: **LEONI Fallback v3.6.0** (`bin/leoni-fallback.exe`, verified PGO build).
  - Fallback 2: **LEONI Fallback v3.5.9** (`bin/leoni-fallback-359.exe`, verified PGO build).
  - Obsolete `v3.4.4` fallback binary and shader pack have been removed to reduce install footprint.

---

## Shader Cache Impact

Because v3.7.0 upgrades the base engine to `vodka v0.8.1` (updated DXIL shader translator and 13 newly guarded AMD-safe ray-query replacement shaders), the shader cache key invalidates old v3.6.0 entries cleanly and performs a **one-time automatic cache rebuild on first launch** (around 4 to 5 minutes, or use **Pre-Warm Shaders** in the launcher). After warm-up completes, subsequent launches reuse the warm cache with **0 shader misses** (~105,420 manifest entries verified).

---

## Verified Benchmark & Visual Proof

All scored runs below were executed **capture-free** on identical hardware (8C/16T CPU, 32 GB DDR4-3200, 16 GB RDNA 2 GPU, 1080p FSR 4.1.2 Ultra Quality, Hardware RT, isolated warm cache). Visual proof was captured separately on the exact deployed PGO-use binary (`0` errors, `0` shader misses, spotless lighting/reflections/foliage and crisp modern F9 overlay).

| Build & Mode | Avg Draws | Avg FPS | Min FPS | 1% Low | p50 (ms) | p95 (ms) | p99 (ms) | `nonp` (ms) | Hitches | `>= 30 FPS` |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **v3.6.0 PGO (`Auto`)** | 4,036 | 42.83 | 37.3 | 36.87 | 23.21 | 25.78 | 27.12 | 19.42 | 0 | 100.0% |
| **v3.7.0 PGO (`Auto`)** | 4,059 | **43.41** | **41.0** | **38.18** | **22.97** | **25.03** | **26.19** | **18.71** | **0** | **100.0%** |
| **v3.7.0 PGO (`DEFER_LISTS=1`)** | 4,158 | 43.05 | 40.4 | 37.62 | 23.13 | 25.51 | 26.58 | 18.85 | 0 | 100.0% |

**Delta (`v3.7.0 PGO Auto` vs `v3.6.0 PGO Auto`):**
- **Average FPS**: `+0.58 FPS` (`+1.4%`) at slightly higher average draw count.
- **Minimum FPS**: **`+3.7 FPS`** (`+9.9%` higher frame-rate floor).
- **1% Low FPS**: **`+1.31 FPS`** (`+3.6%`), with `p99` frame time improved by **`-0.93 ms`** and `nonp` reduced by **`-0.71 ms`**.
- **Adaptive Deferred Lists**: `12/12` steady windows in `Auto` with `157` live RT BLAS compactions, `0` hitches, `0` errors, and `0` shader misses.
- **PS5 Pro Profile Verification (Full Ultra BVH, 100% Draw Scale / Crowd / Traffic, Native Render without FG)**: `6,741.8` avg draws, `28.95 FPS` avg (`29.2 FPS` median, `25.41 FPS` 1% low, `p99 = 39.35 ms`, `prep = 4.85 ms`), `1,070` live RT BLAS compactions, `0` hitches (`0.0/min`), `0` errors, and `0` shader misses; separate visual verification confirmed `V3.7.0 PS5 PRO` F9 HUD, Right-Docked F10 Quick-Access Drawer, and instant post-F10 gamepad cursor auto-hide.
- **PS5 Pro + `Default LOD` (`lod_scale = 0.75`) + `Auto` Deferred Lists Verification (Native Render without FG)**: `2,458.6` avg draws, **`43.42 FPS` avg** (`40.3 FPS` min, **`35.87 FPS` 1% low**, `p95 = 24.99 ms`, `p99 = 27.88 ms`, `prep = 3.72 ms`, `100.0% >= 30 FPS`), `0` hitches, `0` unknown setting keys, `0` errors, `0` shader misses, and **`82,977` warm manifest entries reused in `45 ms`** across runtime switch toggles.

---

## Credits

- **Upstream Engine**: Built on `skuza-oss/vodka` (`v0.8.1`), with PROJECT LEONI runtime optimizations, modern F9 HUD, launcher, and packaging.
- **Runtime SDKs**: DirectX 12 Agility SDK, AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG / Anti-Lag 2), NVIDIA DLSS SDK (SR / RR / FG / Reflex), Intel XeSS SDK (XeSS 3.0 / XeFG), and ANR V.B20 neural frame generation runtime.

---

## SHA-256 Verification Checksums

| File | Size (bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.7.0-Setup.exe` | 118,318,958 | `0D3546F660C257033E2DF1FB004EE0EAC6A14354AB238206F3981082DB74E8C5` |
| `LEONI.exe` | 2,167,808 | `2B3BD7BC81CD899B7685E212EB05968B9AD9AE4AE5C5B28AE5CAD7B9D73B03D7` |
| `bin/leoni-unified.exe` (v3.7.0 PGO) | 38,447,104 | `12A5A7F2C73A7654FF5161CEF343BEEAFF41ED7D9DD05C53BDA2C683EFBAAE75` |
| `bin/leoni-fallback.exe` (v3.6.0 PGO) | 36,684,800 | `B21C9CF7C2B9C30DEFE5FAEB56720D9FE580CA3FBB77912D0B8AB87A9DB01FFA` |
| `bin/leoni-fallback-359.exe` (v3.5.9 PGO) | 36,606,976 | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
