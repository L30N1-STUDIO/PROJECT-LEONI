# PROJECT LEONI v4.0.1 Release Notes

**Changes since `v4.0.0`.**

PROJECT LEONI v4.0.1 introduces **Adaptive City Cull v2** (a closed-loop 4-mode dense-city LOD and population controller synced live across `LEONI.exe`, `settings.ini`, and in-game `F10`) and fixes **F9 Compact Overlay header truncation** so wide hardware badges such as `V4.0.1 PS5 PRO` render completely without ellipsis.

---

## Highlights (What's New Since v4.0.0)

### 1. Adaptive City Cull v2 (Engine, F10 & Launcher)
- **Closed-Loop Dual-EMA Controller (`larp-gpu` + `larp-hle`)**:
  - Adds lock-free QPC inter-present frame telemetry (`last_frame_telemetry`) paired with per-frame draw counts (`ema_ms` + `ema_draws`), hysteresis, and sustained dwell guards so interiors and cutscenes never false-trigger tier steps.
  - Uses preset-aware baselines (`o.written().or(o.title)`) so **PS5 Pro**, **Series X**, **Series S**, and custom Graphics Presets automatically restore to their exact baseline at Tier 0 outside dense downtown areas.
  - Adds an orthogonal lock-free adaptive spawn multiplier (`set_adaptive_multiplier`) that respects manual Crowd/Traffic density overrides (`< 85%`) without overriding user preferences.
- **Four Live Modes (`Off` / `Subtle` / `Balanced` / `Aggressive`)**:
  - **Off** *(Default)*: Fixed native/preset LOD and population at all times.
  - **Subtle** *(Tier 0-2)*: Triggers above `31 ms` + `5,800` draws with light distant small-object culling (`small_cull` up to `2.0`), slight `grass_lod` (`0.75`) and `lod_scale` (`0.88`). Never trims vehicles, crowd, or RT shadows.
  - **Balanced** *(Tier 0-3)*: Triggers above `28 ms` + `4,800` draws with progressive `small_cull` (`1.5 -> 3.5`), `grass_lod` (`0.80 -> 0.50`), `lod_scale` (`0.90 -> 0.68`), mild distant vehicle LOD/HD trimming, and light `0.90x -> 0.80x` downtown spawn throttling.
  - **Aggressive** *(Tier 0-4)*: Triggers above `25 ms` + `4,200` draws through Tier 4 (`small_cull` `4.0`, `grass_lod` `0.40`, `lod_scale` `0.58`), disables distant `rt_lod_light_shadows` and `shadow_grass_shadows` under heavy downtown load, and trims downtown spawn density down to `0.60x` for steadier 1%/p10 frame pacing.
- **Full 3-Way Live Integration**:
  - Live in-game selector under **F10 -> World -> Detail -> Adaptive city cull**.
  - Persisted in `settings.ini` (`[picture] adaptive_city_cull`) with legacy `LEONI_ADAPTIVE_CITY_CULL` (`0`/`1`/`off`/`subtle`/`balanced`/`aggressive`) compatibility.
  - Replaced the binary checkbox in `LEONI.exe` with a 4-mode segmented control in **Engine** and a 4-mode live quick selector in **Play** Quick Controls.

### 2. F9 Compact Overlay Header Polish
- Fixed `PROJECT LEONI V4.0.0 PS5 PRO` clipping to `V4.0.0 PS...` in `280 px` **F9 Compact** mode (`crates/larp-overlay/src/perf/draw.rs`).
- Added adaptive header typography stepping (`select_header_styles`) so both `PROJECT LEONI` and wide console tags (`V4.0.1 PS5 PRO`, `XSX`, `XSS`) fit cleanly on one line with zero truncation while preserving exact Compact panel dimensions.

---

## Upgrade & Shader Cache Notes

- **Upgrading from `v4.0.0`**:
  - **Zero Shader Recompilation**: `v4.0.1` keeps all shaders, compiler flags, and pipeline keys identical to `v4.0.0`, so existing warm shader caches reuse with 0 shader misses.
  - **Saves & Config Preserved**: Existing saves (`%LOCALAPPDATA%\leoni\`), `leoni-config.json`, `settings.ini`, and installed mods under `<install>\mods\` are preserved automatically.
- **Bundled Fallback Engines**: Continues to bundle verified **LEONI Fallback v3.6.0** (`bin/leoni-fallback.exe`) and **LEONI Fallback v3.5.9** (`bin/leoni-fallback-359.exe`).

---

## Verification Summary

- **Engine & Overlay Unit Tests**:
  - `larp-overlay`: all tests passed, including new `compact_header_fits_ps5_pro_badge_without_truncation` regression test.
  - `larp-game`: `92/92` passed (`Target::AdaptiveCityCull` parsing, INI round-trip, defaults).
  - `larp-hle`: `571/571` passed (closed-loop dual-EMA controller, scene-cut dwell guards, PS5 Pro baseline restoration, F10 catalog).
  - `leoni-unified`: `cli_reports_leoni_unified_v4_0_1_branding` passed.
- **Launcher Unit Tests**: `31/31` passed in `leoni-launcher` (`v4.0.1`).
- **42.3-Minute Live Playtest (`PS5 Pro | 1080p | FSR 4 Ultra Quality 0.77x | Full RT | ANR V.B20 2X`)**:
  - `0 ERROR` over 42.3 minutes; stable VRAM (`8.7 GB` steady, `9.0 GB` peak, zero leak); `0` dropped draws from missing host pipelines.
  - `66` smooth Adaptive City Cull transitions across `balanced` (Tiers 0-3) and live-switched `aggressive` (Tier 4), keeping downtown dense scenes out of `10k+` draw stalls (`avg 33.3 real FPS / ~66.7 ANR 2X`, `aggressive Tier 4 p10 = 25.8 real FPS`) with hitch-free tier transitions.

---

## SHA-256 Verification Checksums

| File | Size (bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v4.0.1-Setup.exe` | 117,971,299 | `577C8A7FFAF54691471BA90A347754F30A497B3ADAB5D24D5A6DB718D964D739` |
| `LEONI.exe` (v4.0.1) | 2,404,864 | `7126E0B200A1C58C4507304511A61F2FD3E10D820DBFE6EDF2E7E49357043802` |
| `bin/leoni-unified.exe` (v4.0.1) | 36,930,048 | `E40F4107CAE7C056577A6C826D9679F0DE3727FD71EADB88E3399E510A8A0ECF` |
| `bin/leoni-fallback.exe` (v3.6.0 PGO) | 36,684,800 | `B21C9CF7C2B9C30DEFE5FAEB56720D9FE580CA3FBB77912D0B8AB87A9DB01FFA` |
| `bin/leoni-fallback-359.exe` (v3.5.9 PGO) | 36,606,976 | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
