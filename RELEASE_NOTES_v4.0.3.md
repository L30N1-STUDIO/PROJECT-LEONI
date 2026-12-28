# PROJECT LEONI v4.0.3 Release Notes

**Changes since `v4.0.2`.**

PROJECT LEONI v4.0.3 introduces a dedicated **Profiles** tab on the left navigation sidebar of `LEONI.exe`, allowing you to save, switch, update, and manage unlimited custom launcher configurations in one click while keeping your machine-local paths intact.

---

## Highlights (What's New Since v4.0.2)

### 1. Dedicated `Profiles` Tab in `LEONI.exe` (1-Click Config Switching)
- **New Sidebar Navigation Tab**: Added a dedicated **Profiles** tab right below **Play** on the left sidebar with a live saved-profile count badge, keeping the **Play** screen uncluttered.
- **Persistent User Profile Storage (`native/src/profiles.rs`)**:
  - Saves named JSON configuration snapshots under `%LOCALAPPDATA%\leoni\profiles\`, so your custom profiles survive launcher updates and reinstalls.
  - Strictly validates profile identifiers (rejects empty names and path-traversal characters) and generates concise human-readable spec summaries (`Console · Resolution · Upscaler · RT · FG · Preset · ACC`) plus UTC timestamps.
- **Safe Machine-Path Preservation**:
  - Clicking any saved profile loads and immediately syncs all display, console, Ray Tracing, Frame Generation, Adaptive City Cull, engine, RAGE override, audio, and controller settings to `leoni-config.json`, `settings.ini`, `nr_fg.ini`, and `menu_style.ini`.
  - Local paths (`game_exe`, `anr_dir`, `fsr_dir`, `dlss_dir`, `xess_dir`, `mods_dir`) and auto-updater preferences are always preserved on load.
- **Full Inline Management**:
  - **Save Current Settings**: Live summary of your active config with inline name input (`Enter` to save).
  - **Active Profile Indicator**: Automatically highlights whichever saved profile matches your active configuration with a 2px emerald accent bar and `ACTIVE` badge.
  - **1-Click `Update` & Safe 2-Click `Delete -> Confirm`**: Overwrite existing profiles cleanly or remove old ones without modal popups, plus an **Open Folder** button to inspect or share `.json` profiles.

### 2. Version Alignment (`v4.0.3`)
- Bumped both `LEONI.exe` and `bin/leoni-unified.exe` (including F9 overlay badge `V4.0.3` and SemVer auto-updater check) to **`v4.0.3`**.
- Continues to bundle verified **ANR V.B20**, **AMD FSR 4.1.2 / 3.1.6 / FG**, **NVIDIA DLSS SR / RR / FG**, **DirectX 12 Agility SDK**, **LEONI Fallback v3.7.1**, and **LEONI Fallback v3.5.9**.

---

## Upgrade & Shader Cache Notes

- **Upgrading from `v4.0.0`, `v4.0.1`, or `v4.0.2`**:
  - **Zero Shader Recompilation**: `v4.0.3` keeps all Unified Engine shaders, compiler flags, and pipeline keys identical to `v4.0.0` through `v4.0.2` (`0` shader misses on existing warm caches).
  - **Saves, Profiles, Config & Mods Preserved**: Existing saves (`%LOCALAPPDATA%\leoni\data\`), saved profiles (`%LOCALAPPDATA%\leoni\profiles\`), `leoni-config.json`, `settings.ini`, and installed mods under `<install>\mods\` are preserved automatically.

---

## Verification Summary

- **Engine & Overlay Unit Tests**:
  - `larp-overlay`: `49/49` passed (including `compact_header_fits_ps5_pro_badge_without_truncation` with `V4.0.3 PS5 PRO`).
  - `leoni-unified`: `cli_reports_leoni_unified_v4_0_3_branding` passed (`leoni-unified 4.0.3`).
- **Launcher Unit Tests**: `33/33` passed in `leoni-launcher` (`v4.0.3`, including `slugify_and_validate_reject_traversal_and_empty`, `save_load_list_and_delete_preserve_local_paths`, and SemVer updater check `"4.0.2" -> "4.0.3"`).
- **UI Verification**: Verified dedicated **Profiles** tab live at `1280x900` with zero console/page errors, clean sidebar count badge, active profile highlight, and full save/load/update/delete flows.

---

## SHA-256 Verification Checksums

| File | Size (bytes) | SHA-256 |
| :--- | ---: | :--- |
| `PROJECT-LEONI-v4.0.3-Setup.exe` | 118,519,161 | `2AFDCF2B4451C26C369A9DCB79F60BEF465FAF62CC1E3D63FFA70582876CD1A8` |
| `LEONI.exe` (v4.0.3) | 4,148,736 | `529827CFAA9465951E3BC17208A36F2796C8FE0D661713B760CF80B2559D42B6` |
| `bin/leoni-unified.exe` (v4.0.3) | 37,330,944 | `5184004DC4A3DF9E7170CC5DEF593C08D3383705482F79810A0E01D4F9346D07` |
| `bin/leoni-fallback.exe` (v3.7.1) | 36,493,824 | `F06E06AF325C6F562E40463EA8CE28F3826FB75132DD4E7F646C4352638F30C1` |
| `bin/leoni-fallback-359.exe` (v3.5.9 PGO) | 36,606,976 | `6348EA17DF8E1A25FFE46FA3695A92516D63EE95296AD0905157274064D2A02D` |
