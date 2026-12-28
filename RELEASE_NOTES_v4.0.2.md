# PROJECT LEONI v4.0.2 Release Notes

**Changes since `v4.0.1`.**

PROJECT LEONI v4.0.2 upgrades **Adaptive City Cull** to **v2.1** (fixing `draw_scale` baseline skipping, adding a 550 ms Fast-React High-Draw Guard, and adding Tier 3-4 live CPU trims) and upgrades the primary bundled fallback runtime from `v3.6.0` to the verified pre-extreme **`v3.7.1`** (`vodka v0.8.1` base).

---

## Highlights (What's New Since v4.0.1)

### 1. Adaptive City Cull v2.1 (1% Low & Draw-Spike Overhaul)
- **Fixed `draw_scale` Baseline Skipping (`crates/larp-hle/src/settings.rs`)**:
  - Previously, lowering `draw_scale` below `100%` (for example `60%`) could cause `small_cull_threshold`, `grass_lod`, and `lod_scale` to be skipped during dense-city tier transitions.
  - The controller now resolves effective baselines from `o.written()` or `scaled_default`, ensuring all LOD and small-object cull adjustments engage reliably across every `draw_scale` and preset, then restore to the exact baseline at Tier 0.
- **Fast-React High-Draw Guard (`550 ms`)**:
  - Added a fast step-up dwell path (`550 ms`) when dense downtown frames spike above `8,500` draws and `32 ms`, catching sudden draw-call surges before 1% lows drop.
- **Tier 3-4 Live CPU Trims**:
  - **Balanced (Tier 3)**: Trims `shadow_long_shadows`, `particle_quality`, and `decal_quality` under heavy downtown CPU load.
  - **Aggressive (Tier 3-4)**: Adds `shadow_particle_shadows` and `tree_quality` trims alongside existing Tier 4 RT/grass shadow and spawn throttling for steadier 1%/p10 frame pacing.

### 2. Primary Bundled Fallback Upgraded to `v3.7.1`
- Replaced `bin/leoni-fallback.exe` and `bin/shader-replace-fallback/` (previously `v3.6.0`) with the verified pre-extreme **`PROJECT LEONI v3.7.1`** (`vodka v0.8.1` base, with all 183 matching DXIL/views replacement files).
- Updated `LEONI.exe` (`Fallback 3.7.1` label, `v0.8.1` console profile flags, pre-warm arguments, and `settings.ini` sync) while keeping **`Fallback 3.5.9`** (`bin/leoni-fallback-359.exe`) intact.

---

## Upgrade & Shader Cache Notes

- **Upgrading from `v4.0.0` or `v4.0.1` (Unified Engine)**:
  - **Zero Shader Recompilation**: All Unified Engine shaders, compiler flags, and pipeline keys remain identical to `v4.0.0` and `v4.0.1` (`0` shader misses on existing warm caches).
  - **Saves, Config & Mods Preserved**: Existing saves (`%LOCALAPPDATA%\leoni\`), `leoni-config.json`, `settings.ini`, and installed plugins under `<install>\mods\` are preserved automatically.
- **Switching to `Fallback 3.7.1`**: First boot into `Fallback 3.7.1` performs a one-time pipeline warm-up for its `v3.7.1` shader set (or run **Pre-Warm Shaders** from Play).

---

## Verification Summary

- **Unit Tests**:
  - `larp-overlay`: `49/49` passed (including `compact_header_fits_ps5_pro_badge_without_truncation` with `V4.0.2 PS5 PRO`).
  - `larp-hle` settings: `90/90` passed (Adaptive City Cull v2.1 `draw_scale` baseline resolution, fast-react guard, Tier 3-4 trims).
  - `leoni-unified`: `cli_reports_leoni_unified_v4_0_2_branding` passed.
  - `leoni-launcher`: `31/31` passed (`v4.0.2`, `Fallback 3.7.1`, SemVer updater check `"4.0.1" -> "4.0.2"`).
- **43.6-Minute Live Playtest (`Series X | 1080p | FSR 4 Quality 0.67x | Full RT | ANR V.B20 2X | ACC v2.1 Aggressive`)**:
  - Compared against `v4.0.1` (ACC v2.0): `< 26 FPS` windows dropped **90%** (`40 -> 4`), `10k+` draw windows dropped **`20 -> 0`** (max `8,930`), `p10` rose **`25.2 -> 30.8` real FPS**, `p01` rose **`20.8 -> 26.2` real FPS**, and `p90_of_p99` improved **`50.2 ms -> 40.0 ms`** (`avg 37.9` real FPS / `~75.9` ANR 2X, `0.97` hitches/min, `0` errors).
- **56.7-Minute Live Playtest (`Series X | 1080p | FSR 4 Native AA 1.0x | Full RT | ANR V.B20 2X | ACC v2.1 Aggressive`)**:
  - `0` errors, `0` shader misses, `0` pipeline draw stalls across 56.7 minutes (`633` gameplay windows), stable VRAM (`10.9-11.7 GB` steady, `12.1 GB` peak, zero leak), `avg 34.8` real FPS (`~69.6` ANR 2X), `31.9` real FPS at `6k-7.5k` draws (`prep 5.52 ms`, `submit_ahead 7.66 ms`), and `70` smooth Adaptive City Cull transitions.

---

## SHA-256 Verification Checksums

| File | Size (bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v4.0.2-Setup.exe` | 118,057,649 | `1A531E6EBE6969CF50FF38EC33A84A62470C70C16FEC741FA65BCB305A749FFD` |
| `LEONI.exe` (v4.0.2) | 2,405,376 | `5F63CB465AB4F9B7D64129069AD7EAD2713EB249F9B08E7A20C45742C7A8BA1B` |
| `bin/leoni-unified.exe` (v4.0.2) | 37,330,944 | `D8B44AE8679B68CDF6B33A224EF936F9837983868A5B4D507FA556B71B5D11C7` |
| `bin/leoni-fallback.exe` (v3.7.1) | 36,493,824 | `F06E06AF325C6F562E40463EA8CE28F3826FB75132DD4E7F646C4352638F30C1` |
| `bin/leoni-fallback-359.exe` (v3.5.9 PGO) | 36,606,976 | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
