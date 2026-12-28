# PROJECT LEONI v4.0.1 Release Notes

**Changes since `v4.0.0`.**

PROJECT LEONI v4.0.1 introduces **Adaptive City Cull v2** (a closed-loop 4-mode dense-city LOD and population controller synced live across `LEONI.exe`, `settings.ini`, and in-game `F10`) and fixes **F9 Compact Overlay header truncation** so wide hardware badges such as `V4.0.1 PS5 PRO` render completely without ellipsis.

---

## Highlights (What's New Since v4.0.0)

### 1. Adaptive City Cull v2.1 (Engine, F10 & Launcher)
- **Closed-Loop Dual-EMA Controller (`larp-gpu` + `larp-hle`)**:
  - Adds lock-free QPC inter-present frame telemetry (`last_frame_telemetry`) paired with per-frame draw counts (`ema_ms` + `ema_draws`), hysteresis, sustained dwell guards, and a **550 ms Fast-React High-Draw Guard** (`draws >= 8,500` and `frame_us >= 32,000`) so dense city spikes are caught rapidly while interiors and cutscenes never false-trigger.
  - Uses `draw_scale`-aware effective baselines (`o.written()` or `scaled_default`) so **PS5 Pro**, **Series X**, **Series S**, and custom `draw_scale` settings (such as `60%`) always apply `small_cull_threshold`, `grass_lod`, and `lod_scale` reliably and restore to their exact baseline at Tier 0 outside dense downtown areas.
  - Adds an orthogonal lock-free adaptive spawn multiplier (`set_adaptive_multiplier`) that respects manual Crowd/Traffic density overrides (`< 85%`) without overriding user preferences.
- **Four Live Modes (`Off` / `Subtle` / `Balanced` / `Aggressive`)**:
  - **Off** *(Default)*: Fixed native/preset LOD and population at all times.
  - **Subtle** *(Tier 0-2)*: Triggers above `31 ms` + `5,800` draws with light distant small-object culling (`small_cull` up to `2.0`), slight `grass_lod` (`0.75`) and `lod_scale` (`0.88`). Never trims vehicles, crowd, or RT shadows.
  - **Balanced** *(Tier 0-3)*: Triggers above `28 ms` + `4,800` draws with progressive `small_cull` (`1.5 -> 3.5`), `grass_lod` (`0.80 -> 0.50`), `lod_scale` (`0.90 -> 0.68`), mild distant vehicle LOD/HD trimming, Tier 3 CPU trims (`shadow_long_shadows`, `particle_quality`, `decal_quality`), and light `0.90x -> 0.80x` downtown spawn throttling.
  - **Aggressive** *(Tier 0-4)*: Triggers above `25 ms` + `4,200` draws through Tier 4 (`small_cull` `4.0`, `grass_lod` `0.40`, `lod_scale` `0.58`), Tier 3-4 CPU trims (`shadow_long_shadows`, `shadow_particle_shadows`, `particle_quality`, `decal_quality`, `tree_quality`), disables distant `rt_lod_light_shadows` and `shadow_grass_shadows` under heavy downtown load, and trims downtown spawn density down to `0.60x` for steadier 1%/p10 frame pacing.
- **Full 3-Way Live Integration**:
  - Live in-game selector under **F10 -> World -> Detail -> Adaptive city cull**.
  - Persisted in `settings.ini` (`[picture] adaptive_city_cull`) with legacy `LEONI_ADAPTIVE_CITY_CULL` (`0`/`1`/`off`/`subtle`/`balanced`/`aggressive`) compatibility.
  - Replaced the binary checkbox in `LEONI.exe` with a 4-mode segmented control in **Engine** and a 4-mode live quick selector in **Play** Quick Controls.

### 2. F9 Compact Overlay Header Polish & Updated Bundled Fallback v3.7.1
- Fixed `PROJECT LEONI V4.0.0 PS5 PRO` clipping to `V4.0.0 PS...` in `280 px` **F9 Compact** mode (`crates/larp-overlay/src/perf/draw.rs`).
- Added adaptive header typography stepping (`select_header_styles`) so both `PROJECT LEONI` and wide console tags (`V4.0.1 PS5 PRO`, `XSX`, `XSS`) fit cleanly on one line with zero truncation while preserving exact Compact panel dimensions.
- Upgraded the primary bundled Fallback runtime (`bin/leoni-fallback.exe` + `bin/shader-replace-fallback/`) from `v3.6.0` to the verified pre-extreme **`v3.7.1`** (`vodka v0.8.1` base), with full `LEONI.exe` launcher integration (`Fallback 3.7.1`), while retaining **`v3.5.9`** (`bin/leoni-fallback-359.exe`).

---

## Upgrade & Shader Cache Notes

- **Upgrading from `v4.0.0`**:
  - **Zero Shader Recompilation**: `v4.0.1` keeps all shaders, compiler flags, and pipeline keys identical to `v4.0.0`, so existing warm shader caches reuse with 0 shader misses.
  - **Saves & Config Preserved**: Existing saves (`%LOCALAPPDATA%\leoni\`), `leoni-config.json`, `settings.ini`, and installed mods under `<install>\mods\` are preserved automatically.
- **Bundled Fallback Engines**: Bundles verified **LEONI Fallback v3.7.1** (`bin/leoni-fallback.exe`) and **LEONI Fallback v3.5.9** (`bin/leoni-fallback-359.exe`).

---

## Verification Summary

- **Engine & Overlay Unit Tests**:
  - `larp-overlay`: all tests passed, including new `compact_header_fits_ps5_pro_badge_without_truncation` regression test.
  - `larp-game`: `92/92` passed (`Target::AdaptiveCityCull` parsing, INI round-trip, defaults).
  - `larp-hle`: `571/571` passed (closed-loop dual-EMA controller, scene-cut dwell guards, PS5 Pro baseline restoration, F10 catalog).
  - `leoni-unified`: `cli_reports_leoni_unified_v4_0_1_branding` passed.
- **Launcher Unit Tests**: `31/31` passed in `leoni-launcher` (`v4.0.1`).
- **56.7-Minute Live Playtest (`Series X | 1080p | FSR 4 Native AA 1.0x | Full RT | ANR V.B20 2X | Adaptive City Cull v2.1 Aggressive`)**:
  - `0 ERROR`, `0` shader misses, `0` pipeline draw stalls over 56.7 minutes (`633` active gameplay windows); stable VRAM (`10.9-11.7 GB` steady, `12.1 GB` peak, pressure `level = 0`, zero leak).
  - `34.8` avg real FPS (`~69.6` ANR 2X), `p10 = 28.1` real FPS, `31.9` real FPS at `6k-7.5k` draws (`prep 5.52 ms`, `submit_ahead 7.66 ms`), with `70` smooth Adaptive City Cull transitions keeping `10k+` draw windows down to `1` across the entire hour.
- **43.6-Minute Live Playtest (`Series X | 1080p | FSR 4 Quality 0.67x | Full RT | ANR V.B20 2X | Adaptive City Cull v2.1 Aggressive`)**:
  - `0 ERROR`, `37.9` avg real FPS (`~75.9` ANR 2X), `p10 = 30.8`, `p01 = 26.2`, `0` windows at `10k+` draws (max `8,930`), `0.97` hitches/min.

---

## SHA-256 Verification Checksums

| File | Size (bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v4.0.1-Setup.exe` | 117,944,351 | `D94C7E05A5CF9507A8CE357064C9882ACD8D89EFCD6B076C86B8BC890E395651` |
| `LEONI.exe` (v4.0.1) | 2,405,376 | `8DDC29A2ABF60DF427DC746A3EBB7142B999A7A1E57093CC41EB1BE499979DF0` |
| `bin/leoni-unified.exe` (v4.0.1) | 36,930,560 | `3EE83CD182E22F8BA555857CBDA38A3CD70B5FD81C635C204C7ADFEF761148CC` |
| `bin/leoni-fallback.exe` (v3.7.1) | 36,493,824 | `F06E06AF325C6F562E40463EA8CE28F3826FB75132DD4E7F646C4352638F30C1` |
| `bin/leoni-fallback-359.exe` (v3.5.9 PGO) | 36,606,976 | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
