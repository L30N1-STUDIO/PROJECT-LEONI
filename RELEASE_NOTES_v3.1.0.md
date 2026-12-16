# PROJECT LEONI v3.1.0

Major stability, GPU pipeline, and frame-pacing engine upgrade for **PROJECT LEONI**, unifying the latest upstream compatibility architecture with all PROJECT LEONI optimizations and fixing long-session GPU hangs and device resets.

## Highlights

### 1. Long-Session Crash & GPU Hang Fixes
- **Guide-Texture Layout Transitions Before Frame Generation**: Ensures depth and motion-vector inputs transition cleanly through Enhanced Barriers with pending barrier flushes before ANR / Frame Generation dispatch.
- **Decoupled AMD Present Queue & Bounded CPU Pacer Wait**: Runs the AMD dedicated present queue at `NORMAL` priority (preventing WDDM high-priority ring preemption stalls under Vulkan interop) and replaces cross-queue GPU fence waits with bounded 120 ms CPU waits to eliminate 30-second card-wait deadlocks and `0x887A0007` device resets.
- **ANR V.B20 D3D12 Command-List Vtable Unwind**: Restores hooked `Reset` and `ResourceBarrier` vtable entries cleanly before command-list reuse, preventing `0xc0000005` use-after-free crashes (verified live on AMD Radeon RX 6800 with D3D12 Debug Layer enabled).
- **Promoted Bindings, Descriptor Hardening & Scoped Enhanced Barriers**: Pools descriptor heap VRAM via promoted bindings, hardens placeholder caches, replaces global `SYNC_ALL/ACCESS_COMMON` card-copy transitions with scoped buffer barriers, and synchronizes padded SRV/CBV card copies.
- **Driving Texture Streaming & Memory Guards**: Eliminates driving texture streaming stalls and hardens GPU memory allocator retirement.

### 2. CPU Prep, Frame Pacing & Audio Overhaul
- **PIX-Driven CPU Prep & Scheduling (W1-W4)**: Demand translator worker priority, `WORKER_QUANTUM = 1`, lock-free descriptor heap bitsets, non-target view epoch filtering, 3-way subrender Lighting/Phase 11 splits, and async non-blocking log flushing.
- **Hardened SMT / Hybrid Audio & EcoQoS Opt-Out**: Eliminates 8C/16T audio crackling and `prep_ms` priority inversion with thread placement and opt-in MMCSS.
- **All PROJECT LEONI Core Optimizations Preserved**:
  - Strict Windows PSO blob scoping per adapter, driver version, and PIX state.
  - 4-tier WDDM residency priority alongside asynchronous texture paging.
  - AMD 13-SGPR root constants hoisting, AMD VGPR/CFG passes (`LEONI_LOOP_EXIT`, `LEONI_JOIN_EDGES`), `v_perm_b32` / `v_movrels_b32` lowering optimization (`perm.rs`), native Wave64 compute retry, and 256 KiB copy-heap packing on `< 10 GB` VRAM cards.
  - 8C/16T DirectStorage streaming worker balance (4 primary + 2 overflow burst workers on 8C/16T non-hybrid CPUs, keeping >8-core CPUs and hybrid E-core systems at full native capacity).
  - Even Frame Pacing (`LEONI_EVEN_PACING=1`), AMD Radeon Anti-Lag 2, `LEONI_CORES=ccd` thread placement alias, 1024-pt R2C/C2R FFT audio reverb, and lock-free `ObjectsFast` buffer lookups.
  - FSR 4.1.2 / 3.1.6 version pinning and placed-alias barrier ordering.
  - PROJECT LEONI painted F9 HUD (`V3.1.0`), obsidian emerald-cyan shader-compilation banner, and 5-tab right-docked F10 Quick Settings drawer.

### 3. New In-Game F10 Features & Launcher Upgrades
- **HDR Calibration**: Live HDR peak brightness, black level, brightness, and HUD paper-white sliders in F10 `Display`.
- **Rain Fix & Auto Perf Alerts (F11)**: Live opt-in Rain Fix in F10 `World` and live CPU/GPU/VRAM bottleneck alerts in F10 `System` (toggleable/dismissible with `F11`).
- **Reflex 2 Frame Warp & Neural Rendering Controls**: Live F10 toggles and reach/scale controls in F10 `Upscale`.
- **Separated Replacement Shader Packs**: `LEONI Unified v3.1.0` loads the promoted 196-file pack (`bin/shader-replace-unified/`, 95 usable replacements, 0 refused), while the bundled pre-unified `LEONI AMD` fallback keeps its dedicated pack (`bin/shader-replace-amd/`).

## Upgrade Note
Because v3.1.0 upgrades the Unified Engine to promoted shader bindings, shaders and pipelines will warm once on first launch (or via **Pre-Warm Shaders** in the launcher). Saves and user configuration (`leoni-config.json`, `settings.ini`) are preserved intact.

## SHA-256 Verification Checksums

| File | SHA-256 |
| :--- | :--- |
| `LEONI.exe` | `FF0BB6B434ADC0A68B337A1D7F7A2C238AB447FBACA1CCDF136B3702A065C119` |
| `bin/leoni-unified.exe` | `B4DA288C16C4E45A8A60F2A81574FBCFB1A6E8D1C20A2D23E320CA202A97F2F0` |
| `bin/leoni-amd.exe` | `07362FCE55182E8F2A13F8539A10CB5E189F6E1F39BE32BA460A9728C0E27A04` |
