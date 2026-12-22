# PROJECT LEONI v3.7.1 Release Notes

**Cumulative release notes since `v3.5.9` (last public release).**

PROJECT LEONI v3.7.1 rebases **LEONI Unified Engine** onto upstream `vodka v0.8.1`, brings forward and hardens every PROJECT LEONI CPU, streaming, memory, ray-tracing, and GPU optimization from `v3.6.0` through `v3.7.1`, fixes lamp-lit water and surface flickering under split lighting, resolves ANR 2X doubling/ghosting artifacts, eliminates descriptor-heap exhaustion and texture-prep dam-burst spikes, introduces a redesigned modern F9 performance HUD and right-docked F10 Quick Settings drawer, overhauls `LEONI.exe` into a modern sidebar studio launcher, and bundles verified `v3.6.0` and `v3.5.9` fallback engines.

---

## Highlights (What's New Since v3.5.9)

### 1. Race-Free 3-Way Split Lighting (Flicker Fix)
- **Fixes Lamp-Lit Water & Surface Flickering**: Resolves the long-standing `lighting_split` flickering on water and surfaces illuminated by local lamps.
  - Adds a monotone `PAST_A1` synchronization gate at `0x15B5120` (with deadlock-proof exit safety nets on all worker paths) so split parts never read RTGI / RT-reflection globals (`0x876EAF0`, `0x876E9E8`, `0x876A0D0..830`) while Part A1 is still mutating them.
  - Defaults `lighting_split` to race-free **3-way** (`Part A = A1+A2`, `Part B`, `Part C`), removing extra list/sync overhead while keeping opt-in 4-way (`LEONI_LIGHTING_SPLIT_4WAY=1`) synchronized via `PAST_A1`.
  - Replays all missing Part A1 per-context lighting globals onto Part B and Part C worker contexts (`0x50CDCB0` RT reflections/GI binder, `0x0A95C30` 4,112-byte volumetric/clustered local-light CBV, `0x35D6320` buffers/SRV, and `0x33A2280` CBV/buffers) and forwards the 16-byte mirror CBV1 (`0x7658A00`) alongside the 48-byte mirror filter weights.
  - Protected by 14 additional retail byte-signature checks (fail-closed if any signature mismatches).

### 2. Upstream `vodka v0.8.1` Engine Rebase & Full LEONI Optimization Stack
- **Rebased on `skuza-oss/vodka` `v0.8.1`**: Brings upstream deferred upload plumbing, updated DXIL shader translation, improved ray-tracing and residency behavior, updated driver/overlay architecture, and 183 freshly compiled DXIL replacement shaders (including 13 `[branch] if (hit)` guarded AMD-safe ray-query shaders and Blackwell `-Od` shadow sidecars, with 18 retired stems removed).
- **Dam-Free Budgeted Texture & Mip Streaming (`prep_tex_ms` Spike Fix)**:
  - Enforces a strict `!ready()` SRV visibility gate, per-address selective mirror draining (`mirror_addrs`), aged-head forward progress, and end-to-end per-frame drain budgeting across `poolheap::send`, `mips_send`, `texture_drain`, `due_capped`, and `lingered_capped`.
  - Replaces choking ready-upload caps with smooth non-stalling caps (`96 / 64 / 32`) and bounds `backpressure_7_8` synchronous `CreatePlacedResource` creations to `6` (previously unbounded), preventing 45 to 97 ms dam-burst hitches during rapid area streaming while keeping `mips_send` flowing (`max_unmade = 0`, up to `32` ready ops per submission when budget is spent).
- **Zero Descriptor Exhaustion Over Long Sessions**:
  - Rebalances the descriptor heap inside the existing `LIST_SLOTS = 393,216` envelope to `SINGLES = 196,608` and `STAGED = 196,608` (zero shader-cache impact) and adds `DynamicSlots::tail_hint` (`take_one_tail`) for fast allocation. Verified over 2+ hours of continuous gameplay with **0 `no free run` warnings** and **0 dropped draws**.
- **Calibrated `<= 16T` Adaptive Deferred Command Lists (`list/thin.rs` + `adapt.rs`)**:
  - Eliminates CPU priority inversion on `<= 16T` CPUs (`PriorityMode::Demand`), calibrates 8C/16T thin pool sizing to **4 threads** (avoiding core oversubscription alongside 6 subrender workers, submission, and ANR), adds pooled `p95`/`p99`, pacing-jitter (`VETO_STEP_P95_MIN_MS = 13.5 ms`, `DELTA = 5.5 ms`), and contention quality-veto gates, plus a 2-tier live health watchdog and workload-shift re-trials for steady 1% lows and live-streaming CPU headroom.
- **Lower `prep_send_ms` Overhead & Live RT BLAS Compaction**:
  - Uses `WaitOnAddress` in `heapfeed/direct.rs`, keeps warm staging arenas resident, chunks `sparse.rs` unmaps, fixes the `relay_land -> lander()` `ListAccess` ordering race to unlock live RT BLAS compaction (~43% compacted BLAS VRAM reduction), and fixes multiple concurrency/D3D12 soundness edges verified by independent audit.
- **ANR V.B20 Frame Generation Stability**:
  - Updated `anr-vkloader.dll` and ANR runtime wiring to reduce lower-screen vehicle-shadow doubling/ghosting artifacts and keep scene-cut detection clean across 2X to 6X modes.

### 3. Classic PROJECT LEONI Branding, Modern F9 HUD, Right-Docked F10 & Gamepad Cursor Fix
- **Classic Emblem & Emerald-Cyan Accent**: Restores the original PROJECT LEONI emblem with Obsidian-Slate (`#0B0F17`) panels, Emerald-to-Cyan (`#16D69C -> #48E0FF`) hairline, and Cyan `PROJECT LEONI` branding across F9, F10, and notices.
- **Modern F9 Telemetry HUD (`V3.7.1 PS5 PRO` / `V3.7.1 XSX` / `V3.7.1 XSS`)**: Displays the active console profile tag, hero FPS and frame time, `1% low / 0.1% low / Longest` tail strip, dynamic Limiter advisor card, aligned `Scene / Output / Upscaler / Frame Gen / Ray Tracing` rows, `GPU Busy` bar with `MB/f` throughput, `Pipelines`, multi-pool semantic `VRAM` bar + 2-column MB/GB legend, `Shared VRAM`, `Commit RAM`, `Game CPU`, `Busiest thread`, `System CPU`, `Free RAM`, and an anti-aliased graph bay with 3-channel micro-sparklines (`FPS`, `CPU`, `VRAM`).
- **Right-Docked F10 Quick Settings Drawer**: Docks cleanly along the right edge (`660x960`) so the main viewport and top-left F9 HUD stay unobstructed, with live wiring for **ANR Frame Generation (2X to 6X)** and **AMD Radeon Anti-Lag 2**.
- **Gamepad Cursor Auto-Hide**: Auto-hides the mouse cursor during gamepad play (`LEONI_HIDE_PAD_CURSOR=1`), shows it when F10 opens, and re-hides it immediately when F10 closes even while a stick is moving (`F6` toggles manual cursor unlock).

### 4. Reworked Desktop Studio Launcher (`LEONI.exe` v3.7.1) & Dual Verified Fallbacks
- **Modern Sidebar Studio UI**: 224px left navigation sidebar (collapsing to a compact topbar below 880px), unified Obsidian-Slate & Emerald-Cyan design, framed profile hero, calibrated `VRAM Fit` meter with accurate `PS5 Pro` / `XSX` / `XSS` labeling and 1-click Trim / Undo, full `vodka v0.8.0`/`v0.8.1` launcher controls, and canonical `vodka v0.8.1` keys across all 9 graphics presets (including **Default LOD** with `lod_scale = 0.75`, preserving visual quality while lifting CPU/draw headroom).
- **Dual Verified Fallbacks (`Engine` Tab)**:
  - Primary: **LEONI Unified v3.7.1** (`bin/leoni-unified.exe`, Fat LTO `x86-64-v3`).
  - Fallback 1: **LEONI Fallback v3.6.0** (`bin/leoni-fallback.exe`, verified PGO build).
  - Fallback 2: **LEONI Fallback v3.5.9** (`bin/leoni-fallback-359.exe`, verified PGO build).

---

## Upgrade & Shader Cache Notes

- **Upgrading from `v3.7.0`**: **0% shader or PSO cache invalidation.** Existing `v3.7.0` warm shader caches carry over immediately with zero rebuild.
- **Upgrading from `v3.5.9` or `v3.6.0`**: Because `v3.7.x` rebases the engine onto `vodka v0.8.1` (updated DXIL translator and 13 newly guarded AMD-safe ray-query shaders), the first launch performs a **one-time automatic cache rebuild** (about 4 to 5 minutes, or use **Pre-Warm Shaders** in the launcher). All subsequent launches reuse the warm cache with 0 shader misses.
- **Saves & Settings Preserved**: Your existing saves (`%LOCALAPPDATA%\leoni\`) and configuration (`leoni-config.json`) are preserved automatically.

---

## Verification Summary

- **Engine Unit Tests**: Targeted `larp-gpu` suites (`list::thin` 119 tests, `texevents::`, `mips::loaded_tests`, `descriptor::` 99 tests, `pipeline::manifest` 26 tests), `larp-overlay` `perf::tests` (4/4), CLI branding tests, and `subrender::tests` (42/42) all passed with **0 failures**.
- **Launcher Unit Tests**: `28/28` tests in `leoni-launcher` passed with **0 failures**.
- **Independent Concurrency, ABI & D3D12 Audit**: Passed with zero deadlock, barrier, or shader-cache regressions.
- **Long-Session VRAM Check**: Verified across a 2-hour 6-minute continuous playtest (337 samples) confirming stable VRAM (`10,899 MB` start to `11,015 MB` end, no monotonic VRAM leak) and zero descriptor exhaustion warnings.

---

## Credits

- **Upstream Engine**: Built on `skuza-oss/vodka` (`v0.8.1`), with PROJECT LEONI runtime optimizations, split-lighting fixes, modern F9 HUD, launcher, and installer packaging.
- **Runtime SDKs**: DirectX 12 Agility SDK, AMD FidelityFX SDK (FSR 4.1.2 / 3.1.6 / FG / Anti-Lag 2), NVIDIA DLSS SDK (SR / RR / FG / Reflex), Intel XeSS SDK (XeSS 3.0 / XeFG), and ANR V.B20 neural frame generation runtime.

---

## SHA-256 Verification Checksums

| File | Size (bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v3.7.1-Setup.exe` | 117,558,634 | `6602FB4027069EECB7BCD4B4E3CC2272975EA2CFF05F806677CE92225C7ECA6B` |
| `LEONI.exe` | 2,167,296 | `75AE3F00DC85DE2B6B23F961D765159ABA65FAE6E42808180BE93986D04968BD` |
| `bin/leoni-unified.exe` (v3.7.1) | 36,493,824 | `F06E06AF325C6F562E40463EA8CE28F3826FB75132DD4E7F646C4352638F30C1` |
| `bin/leoni-fallback.exe` (v3.6.0 PGO) | 36,684,800 | `B21C9CF7C2B9C30DEFE5FAEB56720D9FE580CA3FBB77912D0B8AB87A9DB01FFA` |
| `bin/leoni-fallback-359.exe` (v3.5.9 PGO) | 36,606,976 | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
