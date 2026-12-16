# PROJECT LEONI v3.2.0

Major stability, stutter-elimination, and launcher customization release for **PROJECT LEONI**. Fixes the root causes of 1 to 2 second relay freezes, `0x887A0007` (`DXGI_ERROR_DEVICE_RESET`) GPU crashes, and 60+ CPU city-driving hitches while adding full launcher support for all latest display, HDR10, upscaling, NVIDIA RTX, AMD Radeon, VRAM Fit, crash triage, and Windows PC Setup controls.

## Highlights

### 1. Relay Freeze & `0x887A0007` GPU Reset Fixes (Engine Core)
- **Serialized Host & Present Queue Synchronization**: Locks `self.submitted` across `Host::run_own` and dedicated `present_queue` cross-queue `Wait`/`Signal` boundaries so title submissions (`queues[GRAPHICS]` and `queues[COMPUTE]`) never race D3D12 command queues or form circular fence deadlocks. Retains presented scene and overlay textures behind `present_fence` until the copy completes.
- **FG-Only Default Dedicated Present Queue**: Defaults `LEONI_DEDICATED_PRESENT_QUEUE` to `Off` when Frame Generation is disabled at launch (eliminating unnecessary per-frame cross-queue ping-pong and restoring native AMD Radeon Anti-Lag 2 swap-chain queue tracking) and `On` automatically when ANR / FSR Frame Generation is enabled.
- **Safe WDDM Residency Priority**: Removes undocumented priority masks and stops tagging active upload/readback/shared buffer heaps with `D3D12_RESIDENCY_PRIORITY_LOW`, preventing WDDM VidMm evictions under RAM pressure that triggered 1,000 ms relay stalls and GPU resets.
- **AMD RDNA 2 Native FSR Auto-Routing**: Automatically selects native FSR `3.1.6` on RDNA 2 GPUs (`RX 6000`) when FSR Version is `Auto`, avoiding experimental FP8/INT8 FSR 4 compute-ring resets (`0x887A0007`) while still allowing explicit opt-in via `LEONI_FSR_VERSION=4`.
- **Clean AMD Frame Warp Gating**: Quietly keeps NVIDIA Reflex 2 Frame Warp inactive on AMD GPUs so stale `frame_warp = on` settings never trigger yellow `MISSING DLL` warnings in the F9 overlay.

### 2. CPU Hitch Elimination & Smooth 30+ FPS City Driving (Zero Visual Downgrade)
- **Async D3D12 Resource Reaper ON by Default (`LEONI_OPT_RELEASE_HELD`)**: Offloads tens of millions of D3D12 COM `Release()` calls off the render/relay critical path onto the background `leoni-reaper` thread (`BELOW_NORMAL`), cutting 25 to 42 ms `prep_ms` hitches.
- **Descriptor View Mirror ON by Default (`LEONI_OPT_VIEW_MIRROR`)**: Eliminates redundant write-combined PCIe descriptor writes and lowers buffer-set lock contention.
- **Core-Aware Thread & Submission Budgets**: Scales cleanly across every CPU tier (`6` subrender workers, `4` thin recording threads, `2` sendprep splits with `min_weight = 1024` on `<= 8C/16T` to eliminate core starvation; full `8` subrender workers, `8` thin threads, and `3` sendprep splits on `> 8C` / 10C / 12C / 16C+ CPUs).
- **Adaptive Deferral Exponential Hold Backoff**: Adds `loss_streak` hold backoff (`60s -> 300s -> 900s`, immediate `300s` on decisive losses) to stop `LEONI_DEFER_LISTS=auto` from causing periodic 60-second `thin_wait_ms` (35 to 591 ms) spikes on 8-core CPUs while keeping 12C/16C+ CPUs on full parallel recording.

### 3. Complete `LEONI.exe` Native Launcher Upgrade (v3.2.0)
- **Live VRAM Fit Meter & 1-Click Trim / Undo**: Real-time segmented VRAM budget bar on the **Play** tab (`Base`, `Resolution`, `Frame Gen`, `Upscaler`, `RR/DLSS 5/Warp`) with automatic architecture advisories and 1-click **Trim to Fit** + **Undo Trim**.
- **Context-Aware Crash & GPU-Reset Recovery Banner**: Reads `crashes.log` automatically and surfaces actionable 1-click recovery fixes for `0x887A0007/5/6` GPU resets and runtime aborts.
- **Windows PC Setup & Stability Diagnostics (System Tab)**: Detects GPU TDR timeout (`60s`), Windows Multi-Plane Overlay (**MPO**), **AMD Radeon ULPS**, Windows Pagefile, High-Performance GPU preference, and cache drive free space, with 1-click elevated UAC fixes for TDR, MPO, and ULPS.
- **Full Feature & Customization Parity**:
  - **Display**: HDR10 calibration (Peak Brightness, Black Level, Brightness, HUD Paper White), Gamma, TAA, DLSS Sharpener (`RCAS`/`CAS`), Auto Perf Alerts (`F11`), and GPU-gated NVIDIA RTX controls (Ray Reconstruction, DLSS 5 Neural Rendering + Scale, DLSS Model Preset, DLSS INT8 Acceleration).
  - **World**: Motion Blur (`Auto`/`On`/`Off`), Motion Blur Limit & Scale, and Free-roam Rain Fix (Build 1.0.2.1).
  - **Frame Gen & Latency**: NVIDIA Reflex (`Auto`/`Off`/`On`/`Boost`), NVIDIA Reflex 2 Frame Warp + Reach + FG toggle, DLSS FG Unlocker (RTX 20/30/40), and native AMD Anti-Lag 2.
  - **Engine**: Core-aware `Auto` Rendering Threads (`0`), CPU Core Placement (`LEONI_CORES`), Dedicated Present Queue policy, DirectStorage worker override, Async Resource Reaper, View Mirror, Scoped Barriers, Batched GPU Detile, Safe WDDM Residency Hints, Audio MMCSS, and Adaptive Mip Limits.
- **Config Sync Bug Fixes**: Passes `LEONI_RESOLUTION` via environment (removes stale `resolution` key from `settings.ini`), routes `> 60` FPS caps cleanly via `LEONI_FRAME_RATE` (zero `settings.ini` warnings), automatically migrates RDNA 2 configs from forced FSR 4 to `Auto` (FSR 3.1.6), and enforces 100% PROJECT LEONI branding.

## Upgrade Note
**0% Shader / PSO Cache Invalidation**: Upgrading from v3.1.0 to v3.2.0 keeps your entire existing warm shader and pipeline cache intact. Existing v3.1.0 configurations migrate automatically to schema v6 on first open.

## SHA-256 Verification Checksums

| File | SHA-256 |
| :--- | :--- |
| `LEONI.exe` | `8FF0620B49F2B07C8A09457A5B566A39DFE75215D5A61A33D5F89C8B27F805EC` |
| `bin/leoni-unified.exe` | `B8DFD938024FFBB47E700E865F3F36EC1ACB9D2C8AA7CA4E425691588433061E` |
| `bin/leoni-amd.exe` | `07362FCE55182E8F2A13F8539A10CB5E189F6E1F39BE32BA460A9728C0E27A04` |
