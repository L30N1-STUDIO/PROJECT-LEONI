(() => {
  "use strict";

  const state = {
    config: null,
    defaults: null,
    hardware: null,
    activeEngine: null,
    fallbackAvailable: false,
    fallback359Available: false,
    savedSnapshot: "",
    presets: [],
    profiles: [],
    confirmDeleteProfileId: "",
    health: [],
    vramFit: null,
    lastTrimUndo: null,
    pcSetup: [],
    lastCrash: null,
    commandPreview: "",
    activeTab: "play",
    presetFilter: "all",
    runnerState: "idle",
    logs: [],
    busy: false,
    lastActiveFgMode: "anr",
    lastActiveCullMode: "balanced",
    searchIndex: [],
    searchSelectedIdx: 0,
    appVersion: "4.0.3",
    updateInfo: null,
    updateBusy: false,
    updateDismissedTag: "",
    modsData: null,
  };

  const RAGE_FIELDS = [
    "rage_rt_directional_shadows",
    "rage_rt_local_shadows",
    "rage_rt_lod_light_shadows",
    "rage_rt_dynamic_shadows",
    "rage_bvh_quality",
    "rage_directional_shadow_quality",
    "rage_local_shadow_quality",
    "rage_shadow_soft_shadows",
    "rage_shadow_grass_shadows",
    "rage_shadow_long_shadows",
    "rage_shadow_particle_shadows",
    "rage_directional_screen_space_shadow_quality",
    "rage_global_illumination_quality",
    "rage_lighting_quality",
    "rage_reflection_quality",
    "rage_mirror_quality",
    "rage_volumetrics_quality",
    "rage_water_quality",
    "rage_water_reflection_ssr",
    "rage_lod_scale",
    "rage_grass_lod",
    "rage_small_cull_threshold",
    "rage_tree_quality",
    "rage_tessellation",
    "rage_particle_quality",
    "rage_decal_quality",
    "rage_hair_simulation_quality",
    "rage_vrs_enabled",
  ];

  const SECTION_RESET_FIELDS = {
    display: [
      "console",
      "resolution",
      "display_mode",
      "ultrawide",
      "fps_cap",
      "tearing",
      "vsync",
      "upscaler",
      "scaling_mode",
      "upscaler_mode",
      "fsr_version",
      "sharpening",
      "upscaler_sharpener",
      "taa",
      "rt_mode",
      "rt_denoise",
      "graphics_preset",
      "hdr",
      "hdr_peak_brightness",
      "hdr_black_level",
      "hdr_brightness",
      "hdr_paper_white",
      "gamma",
      "ray_reconstruction",
      "ray_reconstruction_opt_out",
      "neural_rendering",
      "neural_rendering_scale",
      "dlss_preset",
      "dlss_int8",
      "dlss_keep_sr",
      "perf_overlay",
      "perf_overlay_mode",
      "panel_scale",
      "panel_position",
      "menu_scale",
      "overlay_opacity",
      "overlay_theme",
      "perf_alerts",
      "hide_pipeline_banner",
      "skip_intro",
      "game_language",
    ],
    world: [
      "first_person",
      "first_person_fov",
      "draw_scale",
      "crowd_density",
      "traffic_density",
      "motion_blur",
      "motion_blur_limit",
      "motion_blur_scale",
      "depth_of_field",
      "vignette",
      "aim_vignette",
      "dark_edges",
      "heat_haze",
      "rain_fix",
      "ultimate_edition",
      "bonus_content_pack",
      ...RAGE_FIELDS,
    ],
    fg: [
      "frame_gen_mode",
      "fg_multiplier",
      "anr_path",
      "anr_scene_cut",
      "use_mfg_unlocker",
      "dlss_int8_fg",
      "antilag2",
      "reflex_mode",
      "sl_reflex_sleep",
      "reflex_cpu_sleep",
      "frame_warp",
      "frame_warp_reach",
      "frame_warp_with_fg",
      "even_pacing",
      "frame_catch_up",
    ],
    tuning: [
      "engine_mode",
      "adaptive_city_cull",
      "adaptive_city_cull_mode",
      "subrender_workers",
      "cpu_cores",
      "defer_lists",
      "submit_ahead",
      "async_close",
      "defer_close",
      "process_priority",
      "texture_detail",
      "mip_bias",
      "kept_mips_mb",
      "stream_budget_mb",
      "card_budget_mb",
      "dstorage_staging_mb",
      "dstorage_cache_gb",
      "dstorage_store_zlib",
      "dstorage_workers",
      "tex_drain_budget_ms",
      "tex_drain_frame_budget_ms",
      "audio_async",
      "audio_buffer_ms",
      "audio_mmcss",
      "audio_lock",
      "controls_mode",
      "left_stick_sensitivity",
      "left_stick_curve",
      "right_stick_sensitivity",
      "right_stick_curve",
      "ds_input",
      "ds_triggers",
      "ds_trigger_strength",
      "ds_haptics",
      "ds_lightbar",
      "amd_geom_fast_fp",
      "amd_safe_hw_fp",
      "rt_rehydrate_fast_trace",
      "prepare_mode",
      "async_compute",
      "lazy_pipelines",
      "pipeline_wait_ms",
      "keep_drawn_pipelines",
      "keep_world_load",
      "wait_spin_us",
      "copy_memo",
      "texture_at_cache",
      "dedicated_present_queue",
      "release_held",
      "view_mirror",
      "scoped_barriers",
      "batch_detile",
      "residency_priority",
      "adaptive_mip_limits",
      "copy_slab_reuse",
      "lighting_split",
      "p11_split",
      "instance_list_guard",
      "pingpong_exchange",
      "weather_fix",
      "disable_native_mods",
      "gpu_crash_diagnostics",
    ],
    paths: [
      "game_exe",
      "anr_dir",
      "fsr_dir",
      "dlss_dir",
      "xess_dir",
      "mods_dir",
      "custom_env",
      "extra_switches",
      "auto_check_updates",
      "auto_update",
      "update_repo",
    ],
  };

  function resolvedEngineId() {
    const mode = String((state.config && state.config.engine_mode) || "auto")
      .trim()
      .toLowerCase();
    if (
      [
        "fallback_359", "fallback-359", "fallback359", "v359", "v3.5.9", "3.5.9", "359",
        "fallback_358", "fallback-358", "fallback358", "v358", "v3.5.8", "3.5.8", "358",
        "fallback_353", "fallback-353", "fallback353", "v353", "v3.5.3", "3.5.3", "353",
        "fallback_345", "fallback-345", "fallback345", "v345", "v3.4.5", "3.4.5", "345",
        "fallback_344", "fallback-344", "fallback344", "v344", "v3.4.4", "3.4.4", "344",
      ].includes(mode)
    ) {
      return "fallback_359";
    }
    if (
      [
        "fallback", "fallback_371", "fallback-371", "fallback371", "v371", "v3.7.1",
        "3.7.1", "371", "fallback_360", "fallback-360", "fallback360", "v360", "v3.6.0",
        "3.6.0", "360", "amd", "legacy", "legacy-amd", "legacy_amd",
      ].includes(mode)
    ) {
      return "fallback";
    }
    if (mode === "unified" || mode === "nvidia") return "unified";
    if (state.hardware && state.hardware.recommended_engine) {
      if (state.hardware.recommended_engine === "fallback_359") return "fallback_359";
      return state.hardware.recommended_engine === "fallback" ? "fallback" : "unified";
    }
    if (state.activeEngine && state.activeEngine.id) {
      if (state.activeEngine.id === "fallback_359") return "fallback_359";
      return state.activeEngine.id === "fallback" ? "fallback" : "unified";
    }
    return "unified";
  }

  function engineMeta(id) {
    if (id === "fallback_359") {
      return {
        id: "fallback_359",
        name: "LEONI Fallback v3.5.9",
        version: "LEONI Fallback v3.5.9",
        binary: "leoni-fallback-359.exe",
      };
    }
    if (id === "fallback" || id === "amd") {
      return {
        id: "fallback",
        name: "LEONI Fallback v3.7.1",
        version: "LEONI Fallback v3.7.1",
        binary: "leoni-fallback.exe",
      };
    }
    return {
      id: "unified",
      name: "LEONI Unified",
      version: "LEONI Unified v4.0.3",
      binary: "leoni-unified.exe",
    };
  }

  let reqSeq = 1;
  const pendingIpc = new Map();

  function isNativeIpc() {
    return Boolean(window.ipc && typeof window.ipc.postMessage === "function");
  }

  function rpc(action, payload = {}) {
    if (isNativeIpc()) {
      return new Promise((resolve, reject) => {
        const id = reqSeq++;
        pendingIpc.set(id, { resolve, reject });
        window.ipc.postMessage(JSON.stringify({ id, action, payload }));
      });
    }
    return fetch(`/api/${encodeURIComponent(action)}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    }).then(async (res) => {
      const data = await res.json();
      if (!res.ok || data.error) {
        throw new Error(data.error || `Request failed (${res.status})`);
      }
      return data;
    });
  }

  window.__leoniReceiveResponse = (msg) => {
    const entry = pendingIpc.get(msg.id);
    if (!entry) return;
    pendingIpc.delete(msg.id);
    if (msg.error) {
      entry.reject(new Error(msg.error));
    } else {
      entry.resolve(msg.data);
    }
  };

  window.__leoniReceiveEvent = (evt) => {
    if (!evt || !evt.kind) return;
    if (evt.kind === "log" && typeof evt.line === "string") {
      appendLog(evt.line);
    } else if (evt.kind === "logs_batch" && Array.isArray(evt.lines)) {
      appendLogs(evt.lines);
    } else if (evt.kind === "runner_state") {
      setRunnerState(evt.state || "idle");
    } else if (evt.kind === "toast") {
      showToast(evt.message || "", evt.level || "info");
    }
  };

  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));

  function showToast(message, level = "info") {
    const region = $("#toast-region");
    if (!region || !message) return;
    const el = document.createElement("div");
    el.className = `toast ${level === "ok" ? "is-ok" : level === "err" ? "is-err" : ""}`;
    el.textContent = message;
    region.appendChild(el);
    setTimeout(() => el.remove(), 3200);
  }

  function appendLog(line) {
    state.logs.push(line);
    if (state.logs.length > 600) state.logs.splice(0, state.logs.length - 600);
    renderLogs();
  }

  function appendLogs(lines) {
    if (!lines || lines.length === 0) return;
    for (let i = 0; i < lines.length; i++) {
      if (typeof lines[i] === "string") state.logs.push(lines[i]);
    }
    if (state.logs.length > 600) state.logs.splice(0, state.logs.length - 600);
    renderLogs();
  }

  function renderLogs() {
    const emptyEl = $("#log-empty");
    const outEl = $("#log-output");
    const countEl = $("#console-line-count");
    const bodyEl = $("#console-body");
    if (countEl) {
      countEl.textContent = `${state.logs.length} ${state.logs.length === 1 ? "line" : "lines"}`;
    }
    if (!emptyEl || !outEl) return;
    if (state.logs.length === 0) {
      emptyEl.hidden = false;
      outEl.hidden = true;
      outEl.textContent = "";
      return;
    }
    emptyEl.hidden = true;
    outEl.hidden = false;
    outEl.textContent = state.logs.join("\n");
    if (bodyEl) bodyEl.scrollTop = bodyEl.scrollHeight;
  }

  function fitResolutionToMonitor(monW, monH) {
    const candidates = [
      ["3840x2400", 3840, 2400],
      ["3840x2160", 3840, 2160],
      ["3440x1440", 3440, 1440],
      ["2560x1600", 2560, 1600],
      ["2560x1440", 2560, 1440],
      ["1920x1200", 1920, 1200],
      ["1920x1080", 1920, 1080],
      ["1680x1050", 1680, 1050],
      ["1664x936", 1664, 936],
      ["1280x800", 1280, 800],
      ["1280x720", 1280, 720],
    ];
    for (const [label, w, h] of candidates) {
      if (w === monW && h === monH) return label;
    }
    const monAspect = monW / Math.max(1, monH);
    let best = null;
    for (const [label, w, h] of candidates) {
      if (w <= monW && h <= monH) {
        const diff = Math.abs(w / h - monAspect);
        const area = w * h;
        if (!best || (Math.abs(diff - best.diff) > 0.12 ? diff < best.diff : area > best.area)) {
          best = { label, diff, area };
        }
      }
    }
    return best ? best.label : "1920x1080";
  }

  function formatActiveMode(cfg) {
    const consoleLabel =
      cfg.console === "ps5-pro"
        ? "PS5 Pro"
        : cfg.console === "series-x"
          ? "Series X"
          : "Series S";
    const resMap = { "1080": "1920x1080", "1440": "2560x1440", "4k": "3840x2160" };
    let dims;
    if (cfg.resolution === "auto" || cfg.resolution === "default") {
      const hw = state.hardware;
      const monW = hw ? Number(hw.monitor_width) || 0 : 0;
      const monH = hw ? Number(hw.monitor_height) || 0 : 0;
      if (cfg.ultrawide && monW >= 640 && monW <= 7680 && monH >= 360 && monH <= 4320) {
        dims = `${monW}x${monH}`;
      } else if (monW > 0 && monH > 0) {
        dims = fitResolutionToMonitor(monW, monH);
      } else {
        dims = "Auto";
      }
    } else {
      dims = resMap[cfg.resolution] || cfg.resolution || "1920x1080";
    }
    let effUpscaler = "off";
    if (cfg.upscaler === "dlss") effUpscaler = "dlss";
    else if (cfg.upscaler === "xess") effUpscaler = "xess";
    else if (cfg.upscaler === "fsr") effUpscaler = "fsr";
    else if (cfg.frame_gen_mode === "dlss") effUpscaler = "dlss";
    else if (cfg.frame_gen_mode === "xess") effUpscaler = "xess";
    else if (cfg.frame_gen_mode !== "off") effUpscaler = "fsr";

    const hasFsr4 =
      state.hardware &&
      state.hardware.gpu_vendor === "amd" &&
      ["rdna2", "rdna3", "rdna4"].includes(state.hardware.gpu_arch);
    const upTag =
      effUpscaler === "dlss"
        ? "DLSS"
        : effUpscaler === "xess"
          ? "XeSS"
          : cfg.fsr_version === "3"
            ? "FSR 3.1"
            : cfg.fsr_version === "4" || hasFsr4
              ? "FSR 4"
              : "FSR 3.1";

    let scaleLabel;
    if (effUpscaler === "off") {
      scaleLabel = `${cfg.scaling_mode} Native`;
    } else if (cfg.upscaler === "off" || cfg.upscaler_mode === "native") {
      scaleLabel = effUpscaler === "dlss" ? "DLAA (1.0x)" : `${upTag} Native AA (1.0x)`;
    } else if (cfg.upscaler_mode === "ultra quality") {
      scaleLabel = `${upTag} Ultra Quality (0.77x)`;
    } else if (cfg.upscaler_mode === "quality") {
      scaleLabel = `${upTag} Quality (0.67x)`;
    } else if (cfg.upscaler_mode === "balanced") {
      scaleLabel = `${upTag} Balanced (0.58x)`;
    } else if (cfg.upscaler_mode === "ultra performance") {
      scaleLabel = `${upTag} Ultra Perf (0.33x)`;
    } else {
      scaleLabel = `${upTag} Perf (0.50x)`;
    }

    let rtLabel = cfg.rt_mode === "off" ? "RT Off" : "Full RT";
    const gfxLabels = {
      default_lod: "Default LOD",
      cpu_boost: "CPU Boost",
      uq_smooth: "UQ Smooth",
      uq_balanced: "UQ Balanced",
      uq_high: "UQ High",
      low: "Low",
      medium: "Medium",
      high: "High",
      ultra: "Ultra",
    };
    if (cfg.graphics_preset && gfxLabels[cfg.graphics_preset]) {
      rtLabel = `${rtLabel} · ${gfxLabels[cfg.graphics_preset]}`;
    }

    let fgLabel = "FG Off";
    if (cfg.frame_gen_mode === "anr") {
      fgLabel = `ANR V.B20 ${cfg.fg_multiplier}X`;
    } else if (cfg.frame_gen_mode === "dlss") {
      fgLabel = `DLSS FG ${Math.min(4, Math.max(2, Number(cfg.fg_multiplier) || 2))}X`;
    } else if (cfg.frame_gen_mode === "fsr") {
      fgLabel = "AMD FSR FG 2X";
    } else if (cfg.frame_gen_mode === "xess") {
      fgLabel = `XeSS FG ${Math.min(4, Math.max(2, Number(cfg.fg_multiplier) || 2))}X`;
    } else if (cfg.frame_gen_mode === "mvfg") {
      fgLabel = `MVFG ${Math.min(4, Math.max(2, Number(cfg.fg_multiplier) || 2))}X`;
    }

    const tags = [];
    if (cfg.hdr) tags.push("HDR10");
    if (cfg.ultrawide) tags.push("Ultrawide");
    const displayDims = tags.length > 0 ? `${dims} (${tags.join(", ")})` : dims;
    return { consoleLabel, dims: displayDims, scaleLabel, rtLabel, fgLabel };
  }

  function renderHardware() {
    const hw = state.hardware;
    const eng = engineMeta(resolvedEngineId());
    const dockEngine = $("#dock-engine-line");
    if (dockEngine) dockEngine.textContent = eng.version;

    const heroHw = $("#hero-hw-line");
    const routingNote = $("#engine-routing-note");
    if (!hw) return;

    const vramGb = Math.max(1, Math.round((hw.gpu_vram_mb || 0) / 1024));
    const ramGb = Math.max(1, Math.round((hw.ram_total_mb || 0) / 1024));
    const mode = state.config ? state.config.engine_mode : "auto";
    if (heroHw) {
      heroHw.textContent = `${hw.gpu_name} (${vramGb} GB) · ${hw.cpu_physical_cores}C/${hw.cpu_logical_threads}T · ${ramGb} GB RAM · ${hw.monitor_width}x${hw.monitor_height} @ ${hw.monitor_hz} Hz`;
    }
    if (routingNote) {
      if (mode === "auto") {
        routingNote.textContent = `Auto detected ${hw.gpu_name} -> ${eng.version} (${eng.binary}).`;
      } else {
        const rec = engineMeta(hw.recommended_engine || "unified").name;
        routingNote.textContent = `Manual override active: ${eng.version} (recommended: ${rec}).`;
      }
    }

    const setText = (sel, text) => {
      const el = $(sel);
      if (el) el.textContent = text;
    };
    setText("#hw-gpu-name", hw.gpu_name || "Unknown GPU");
    setText(
      "#hw-gpu-sub",
      hw.device_tier_label
        ? `${vramGb} GB VRAM · ${hw.device_tier_label}`
        : `${vramGb} GB VRAM (${hw.gpu_tier || "auto"} tier)`
    );
    setText("#hw-cpu-name", hw.cpu_name || "Unknown CPU");
    setText("#hw-cpu-sub", `${hw.cpu_physical_cores} cores / ${hw.cpu_logical_threads} threads`);
    setText("#hw-ram-display", `${ramGb} GB System RAM`);
    setText("#hw-display-sub", `${hw.monitor_width}x${hw.monitor_height} @ ${hw.monitor_hz} Hz`);
    setText("#hw-engine-name", eng.version);
    setText(
      "#hw-gpu-pref",
      hw.high_perf_gpu_registered
        ? "Windows GPU preference: High Performance"
        : "Windows GPU preference: Standard"
    );
  }

  function updateDirtyIndicator() {
    if (!state.config) return;
    const isDirty = JSON.stringify(state.config) !== state.savedSnapshot;
    const badge = $("#unsaved-indicator");
    const saveBtn = $("#btn-save");
    const label = $("#btn-save-label");
    if (badge) badge.hidden = !isDirty;
    if (saveBtn) saveBtn.classList.toggle("is-dirty", isDirty);
    if (label) label.textContent = isDirty ? "Save Changes" : "Save Config";
  }

  function renderReadout() {
    if (!state.config) return;
    const cfg = state.config;
    const { consoleLabel, dims, scaleLabel, rtLabel, fgLabel } = formatActiveMode(cfg);
    const activePreset = state.presets.find((p) => p.key === cfg.preset);
    const heroTitle = $("#hero-title");
    if (heroTitle) {
      heroTitle.textContent = activePreset
        ? `${consoleLabel} · ${activePreset.title}`
        : `${consoleLabel} · ${dims}`;
    }
    const summaryEl = $("#readout-summary");
    if (summaryEl) {
      if (activePreset) {
        summaryEl.hidden = false;
        summaryEl.textContent = activePreset.summary;
      } else {
        summaryEl.hidden = true;
        summaryEl.textContent = "";
      }
    }
    const setText = (sel, text) => {
      const el = $(sel);
      if (el) el.textContent = text;
    };
    setText("#spec-scale", scaleLabel);
    setText("#spec-rt", rtLabel);
    setText("#spec-fg", fgLabel);
    setText("#spec-fps", `${cfg.fps_cap} FPS`);

    // Sync the 4 Play Quick Controls
    const qRt = $("#quick-rt");
    const qRtSub = $("#quick-rt-sub");
    if (qRt) qRt.checked = cfg.rt_mode !== "off";
    if (qRtSub) qRtSub.textContent = cfg.rt_mode === "off" ? "Off (Experimental)" : "Full Hardware RT";

    const qFg = $("#quick-fg");
    const qFgSub = $("#quick-fg-sub");
    if (cfg.frame_gen_mode && cfg.frame_gen_mode !== "off") {
      state.lastActiveFgMode = cfg.frame_gen_mode;
    }
    if (qFg) qFg.checked = cfg.frame_gen_mode !== "off";
    if (qFgSub) qFgSub.textContent = fgLabel;

    const qCull = $("#quick-cull");
    const qCullSub = $("#quick-cull-sub");
    const cullMode = cfg.adaptive_city_cull_mode || (cfg.adaptive_city_cull ? "balanced" : "off");
    if (cullMode !== "off") state.lastActiveCullMode = cullMode;
    if (qCull) qCull.checked = cullMode !== "off";
    if (qCullSub) {
      const cullLabels = {
        off: "Off (Native fixed LOD)",
        subtle: "Subtle (Props & vehicle LOD)",
        balanced: "Balanced (Auto LOD + light density)",
        aggressive: "Aggressive (Max downtown CPU rescue)",
      };
      qCullSub.textContent = cullLabels[cullMode] || "Off (Native fixed LOD)";
    }

    const qOverlay = $("#quick-overlay");
    const qOverlaySub = $("#quick-overlay-sub");
    if (qOverlay) qOverlay.checked = cfg.perf_overlay_mode !== "off";
    if (qOverlaySub) {
      qOverlaySub.textContent =
        cfg.perf_overlay_mode === "off"
          ? "Hidden (F9 toggles in-game)"
          : cfg.perf_overlay_mode === "compact"
            ? "Compact FPS bar"
            : "Full F9 telemetry";
    }
  }

  function updateAccordionBadges() {
    if (!state.config) return;
    const rageCount = RAGE_FIELDS.filter(
      (k) => state.config[k] && state.config[k] !== "default"
    ).length;
    const rageBadge = $("#rage-active-badge");
    if (rageBadge) {
      rageBadge.hidden = rageCount === 0;
      rageBadge.textContent = `${rageCount} override${rageCount === 1 ? "" : "s"}`;
    }

    const customLines = String(state.config.custom_env || "")
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter((l) => l && !l.startsWith("#") && !l.startsWith(";") && l.includes("=")).length;
    const extraCount = String(state.config.extra_switches || "")
      .split(/[;\r\n]+/)
      .map((l) => l.trim())
      .filter((l) => l && !l.startsWith("#") && l.includes("=")).length;
    const totalEnv = customLines + extraCount;
    const envBadge = $("#custom-env-badge");
    if (envBadge) {
      envBadge.hidden = totalEnv === 0;
      envBadge.textContent = `${totalEnv} active`;
    }
  }

  function renderProfiles() {
    const container = $("#profile-list");
    const navBadge = $("#profiles-nav-count");
    const summaryLine = $("#profiles-summary-line");
    const currentLine = $("#profile-current-summary");

    if (navBadge) {
      if (state.profiles.length > 0) {
        navBadge.hidden = false;
        navBadge.textContent = String(state.profiles.length);
      } else {
        navBadge.hidden = true;
      }
    }

    if (currentLine && state.config) {
      const cfg = state.config;
      const con = cfg.console === "ps5-pro" ? "PS5 Pro" : cfg.console === "series-s" ? "Series S" : "Series X";
      const fg = cfg.frame_gen_mode === "off" ? "FG Off" : `${cfg.frame_gen_mode.toUpperCase()} ${cfg.fg_multiplier}X`;
      currentLine.textContent = `${con} · ${cfg.resolution} · ${cfg.upscaler.toUpperCase()} ${cfg.upscaler_mode} · ${fg}`;
    }

    if (summaryLine) {
      const activeProf = state.profiles.find((p) => p.active);
      summaryLine.textContent = activeProf
        ? `${state.profiles.length} saved · Active: ${activeProf.name}`
        : `${state.profiles.length} saved`;
    }

    if (!container) return;
    container.innerHTML = "";

    if (!Array.isArray(state.profiles) || state.profiles.length === 0) {
      const empty = document.createElement("div");
      empty.className = "state-placeholder";
      empty.textContent = "No saved profiles yet. Name your current settings above to switch in one click.";
      container.appendChild(empty);
      return;
    }

    state.profiles.forEach((prof) => {
      const row = document.createElement("div");
      row.className = `profile-item${prof.active ? " is-active" : ""}`;
      row.setAttribute("role", "listitem");

      const loadBtn = document.createElement("button");
      loadBtn.type = "button";
      loadBtn.className = "profile-load-btn";
      loadBtn.setAttribute("aria-label", `Load profile ${prof.name}`);

      const nameRow = document.createElement("div");
      nameRow.className = "profile-name-row";

      const nameEl = document.createElement("span");
      nameEl.className = "profile-name";
      nameEl.textContent = prof.name;
      nameRow.append(nameEl);

      if (prof.active) {
        const activeTag = document.createElement("span");
        activeTag.className = "preset-fit-badge is-recommended";
        activeTag.textContent = "Active";
        nameRow.append(activeTag);
      }

      if (prof.saved_at) {
        const tsEl = document.createElement("span");
        tsEl.className = "profile-saved-at";
        tsEl.textContent = prof.saved_at;
        nameRow.append(tsEl);
      }

      const summaryEl = document.createElement("span");
      summaryEl.className = "profile-summary";
      summaryEl.textContent = prof.summary;
      summaryEl.title = prof.summary;

      loadBtn.append(nameRow, summaryEl);
      loadBtn.addEventListener("click", () => loadProfile(prof.id));

      const actions = document.createElement("div");
      actions.className = "profile-actions";

      const overwriteBtn = document.createElement("button");
      overwriteBtn.type = "button";
      overwriteBtn.className = "btn-subtle btn-compact";
      overwriteBtn.textContent = "Update";
      overwriteBtn.title = `Overwrite "${prof.name}" with current settings`;
      overwriteBtn.addEventListener("click", () => saveProfile(prof.name));

      const isConfirm = state.confirmDeleteProfileId === prof.id;
      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = `btn-subtle btn-compact profile-del-btn${isConfirm ? " is-confirm" : ""}`;
      delBtn.textContent = isConfirm ? "Confirm" : "Delete";
      delBtn.title = isConfirm ? `Click again to delete "${prof.name}"` : `Delete "${prof.name}"`;
      delBtn.addEventListener("click", () => {
        if (state.confirmDeleteProfileId === prof.id) {
          state.confirmDeleteProfileId = "";
          deleteProfile(prof.id, prof.name);
        } else {
          state.confirmDeleteProfileId = prof.id;
          renderProfiles();
          setTimeout(() => {
            if (state.confirmDeleteProfileId === prof.id) {
              state.confirmDeleteProfileId = "";
              renderProfiles();
            }
          }, 3500);
        }
      });

      actions.append(overwriteBtn, delBtn);
      row.append(loadBtn, actions);
      container.appendChild(row);
    });
  }

  function renderPresets() {
    const container = $("#preset-list");
    if (!container) return;
    container.innerHTML = "";
    const filtered = state.presets.filter((p) => {
      if (state.presetFilter === "all") return true;
      if (state.presetFilter === "recommended") return p.fit === "recommended";
      if (state.presetFilter === "ps5-pro") return p.console_tag === "PS5 Pro";
      if (state.presetFilter === "series-x") return p.console_tag === "Series X";
      if (state.presetFilter === "series-s") return p.console_tag === "Series S";
      return true;
    });

    if (filtered.length === 0) {
      const empty = document.createElement("div");
      empty.className = "state-placeholder";
      empty.textContent = "No presets match this filter.";
      container.appendChild(empty);
      return;
    }

    filtered.forEach((p) => {
      const active = state.config && state.config.preset === p.key;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `preset-item${p.fit === "heavy" ? " is-heavy" : ""}`;
      btn.setAttribute("role", "radio");
      btn.setAttribute("aria-checked", active ? "true" : "false");
      btn.dataset.preset = p.key;

      const top = document.createElement("div");
      top.className = "preset-row-top";

      const titleWrap = document.createElement("div");
      titleWrap.className = "preset-title-wrap";

      const name = document.createElement("span");
      name.className = "preset-name";
      name.textContent = p.title;
      titleWrap.append(name);

      if (p.fit === "recommended" || p.fit === "heavy") {
        const badge = document.createElement("span");
        badge.className = `preset-fit-badge ${p.fit === "recommended" ? "is-recommended" : "is-heavy"}`;
        badge.textContent = p.fit_label || (p.fit === "recommended" ? "Recommended" : "Heavy");
        titleWrap.append(badge);
      }

      const meta = document.createElement("span");
      meta.className = "preset-meta-line";
      meta.textContent = `${p.console_tag} · ${p.scale_tag} · ${p.fg_tag}`;

      top.append(titleWrap, meta);

      const desc = document.createElement("span");
      desc.className = "preset-desc";
      desc.textContent = p.summary;

      btn.append(top, desc);

      if (p.reason) {
        const reason = document.createElement("span");
        reason.className = `preset-reason${p.fit === "recommended" ? " is-recommended" : p.fit === "heavy" ? " is-heavy" : ""}`;
        reason.textContent = p.reason;
        btn.append(reason);
      }

      btn.addEventListener("click", () => applyPreset(p.key));
      container.appendChild(btn);
    });
  }

  function renderHealth() {
    const list = $("#health-table");
    const pill = $("#health-summary-btn");
    const pillText = $("#health-summary-text");
    const tabCount = $("#paths-issue-count");
    const alertBox = $("#readiness-alert");
    const alertBody = $("#readiness-alert-body");

    if (!Array.isArray(state.health) || state.health.length === 0) {
      if (list) list.innerHTML = '<div class="state-placeholder">Unable to inspect environment files. Click Re-Check Files to retry.</div>';
      if (pill) pill.dataset.state = "warn";
      if (pillText) pillText.textContent = "Check unavailable";
      return;
    }

    const total = state.health.length;
    const missing = state.health.filter((h) => !h.ok);
    const okCount = total - missing.length;

    if (missing.length === 0) {
      if (pill) pill.dataset.state = "ok";
      if (pillText) pillText.textContent = `${okCount}/${total} OK`;
      if (tabCount) tabCount.hidden = true;
    } else {
      if (pill) pill.dataset.state = "warn";
      if (pillText) pillText.textContent = `${missing.length} issue${missing.length === 1 ? "" : "s"}`;
      if (tabCount) {
        tabCount.hidden = false;
        tabCount.textContent = String(missing.length);
      }
    }

    const critical = missing.filter(
      (m) =>
        m.name.startsWith("Active engine") ||
        m.name === "Title executable" ||
        m.name === "DXR shader replacements"
    );
    if (alertBox && alertBody) {
      if (critical.length > 0) {
        alertBox.hidden = false;
        alertBody.textContent = `Missing: ${critical.map((c) => c.name).join(", ")}.`;
      } else {
        alertBox.hidden = true;
      }
    }

    if (!list) return;
    list.innerHTML = "";
    state.health.forEach((h) => {
      const row = document.createElement("div");
      row.className = "health-row";

      const badge = document.createElement("span");
      badge.className = `health-badge ${h.ok ? "is-ok" : "is-bad"}`;
      badge.textContent = h.ok ? "OK" : "MISSING";

      const name = document.createElement("span");
      name.className = "health-name";
      name.textContent = h.name;

      const detail = document.createElement("span");
      detail.className = "health-detail";
      detail.textContent = h.detail;

      row.append(badge, name, detail);
      list.appendChild(row);
    });
  }

  function renderCommandPreview() {
    const el = $("#command-preview");
    if (el) el.textContent = state.commandPreview || "Command preview unavailable.";
  }

  function renderVramFit() {
    const card = $("#vram-fit-card");
    const fit = state.vramFit;
    if (!card) return;
    if (!fit || !fit.budget_gb) {
      card.hidden = true;
      return;
    }
    card.hidden = false;
    card.dataset.verdict = fit.verdict || "fits";

    const pill = $("#vram-fit-verdict");
    if (pill) {
      pill.textContent = fit.verdict === "over" ? "Over Budget" : fit.verdict === "tight" ? "Tight" : "Fits";
    }
    const obsPill = $("#vram-observed-pill");
    if (obsPill) {
      const obs = fit.observed_vram;
      if (obs && typeof obs.peak_used_gb === "number" && typeof obs.median_budget_gb === "number" && obs.median_budget_gb > 0) {
        obsPill.hidden = false;
        obsPill.dataset.pressure = obs.pressure_seen ? "warn" : "ok";
        obsPill.textContent = `Last Run: ${obs.peak_used_gb.toFixed(1)} / ${obs.median_budget_gb.toFixed(1)} GB`;
        obsPill.title = obs.pressure_seen
          ? `Observed on ${obs.gpu} (${obs.windows} windows, memory pressure seen)`
          : `Observed on ${obs.gpu} (${obs.windows} windows, steady residency)`;
      } else {
        obsPill.hidden = true;
      }
    }
    const usage = $("#vram-fit-usage");
    if (usage) {
      usage.textContent = `${fit.estimated_gb.toFixed(2)} / ${fit.budget_gb.toFixed(2)} GB usable (${fit.total_vram_gb.toFixed(0)} GB total)`;
    }

    const trimBtn = $("#btn-trim-vram");
    const undoBtn = $("#btn-undo-vram");
    if (trimBtn) {
      trimBtn.hidden = !fit.can_trim || Boolean(state.lastTrimUndo);
      trimBtn.title = fit.trim_summary || "";
    }
    if (undoBtn) undoBtn.hidden = !state.lastTrimUndo;

    const scale = Math.max(fit.estimated_gb || 1, fit.total_vram_gb || 1);
    const pct = (gb) => Math.max(0, Math.min(100, (100 * gb) / scale));
    const track = $("#vram-fit-track");
    if (track) {
      track.style.setProperty("--limit", `${pct(fit.budget_gb).toFixed(1)}%`);
      track.innerHTML = "";
      (fit.segments || []).forEach((seg) => {
        const el = document.createElement("span");
        el.className = `vram-seg kind-${seg.kind || "base"}`;
        el.style.width = `${pct(seg.gb).toFixed(2)}%`;
        el.title = `${seg.label}: ${seg.gb.toFixed(2)} GB`;
        track.appendChild(el);
      });
    }

    const legend = $("#vram-fit-legend");
    if (legend) {
      legend.innerHTML = "";
      (fit.segments || []).forEach((seg) => {
        const item = document.createElement("span");
        item.className = "vram-legend-item";
        const dot = document.createElement("span");
        dot.className = `vram-dot kind-${seg.kind || "base"}`;
        const txt = document.createElement("span");
        txt.textContent = `${seg.label} ${seg.gb.toFixed(2)} GB`;
        item.append(dot, txt);
        legend.appendChild(item);
      });
    }

    const reasons = $("#vram-fit-reasons");
    if (reasons) {
      reasons.innerHTML = "";
      (fit.reasons || []).forEach((msg) => {
        const div = document.createElement("div");
        div.className = "vram-fit-reason";
        div.textContent = msg;
        reasons.appendChild(div);
      });
    }
  }

  function renderCrashAdvisory() {
    const banner = $("#crash-advisory");
    if (!banner) return;
    const adv = state.lastCrash;
    if (!adv) {
      banner.hidden = true;
      return;
    }
    banner.hidden = false;
    $("#crash-advisory-title").textContent = adv.title || "Previous session crashed";
    $("#crash-advisory-code").textContent = adv.code || "";
    $("#crash-advisory-body").textContent = adv.summary || "";
    const actionsEl = $("#crash-advisory-actions");
    actionsEl.innerHTML = "";
    (adv.actions || []).forEach((act) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn-subtle btn-compact";
      btn.textContent = act.label;
      btn.addEventListener("click", () => handleCrashAction(act.id));
      actionsEl.appendChild(btn);
    });
  }

  async function dismissCrash() {
    const adv = state.lastCrash;
    state.lastCrash = null;
    renderCrashAdvisory();
    if (adv && adv.id) {
      try {
        await rpc("dismiss_crash", { crash_id: adv.id });
      } catch (_err) {
        // Ignore dismiss persistence error
      }
    }
  }

  async function handleCrashAction(actionId) {
    if (actionId === "open_system") {
      selectTab("paths", true);
    } else if (actionId === "open_logs") {
      rpc("open_logs").catch((e) => showToast(e.message, "err"));
    } else if (actionId === "safe_rdna2" && state.config) {
      state.config.fsr_version = "auto";
      state.config.dedicated_present_queue = "auto";
      state.config.residency_priority = true;
      state.config.submit_ahead = false;
      state.config.defer_close = true;
      state.config.copy_slab_reuse = true;
      state.config.lighting_split = false;
      state.config.p11_split = false;
      state.config.async_close = false;
      state.config.release_held = true;
      state.config.view_mirror = true;
      state.config.subrender_workers = 0;
      syncFormFromConfig();
      await saveConfig();
      await dismissCrash();
      showToast("Applied Safe RDNA 2 stability settings.", "ok");
    } else if (actionId === "enable_dred" && state.config) {
      state.config.gpu_crash_diagnostics = true;
      syncFormFromConfig();
      await saveConfig();
      showToast("Enabled GPU Crash Diagnostics (LEONI_D3D12_DRED=1).", "ok");
    }
  }

  function renderPcSetup() {
    const list = $("#pc-setup-table");
    if (!list) return;
    if (!Array.isArray(state.pcSetup) || state.pcSetup.length === 0) {
      list.innerHTML = '<div class="state-placeholder">No Windows PC Setup diagnostics available.</div>';
      return;
    }
    list.innerHTML = "";
    state.pcSetup.forEach((chk) => {
      const row = document.createElement("div");
      row.className = "pc-setup-row";

      const badge = document.createElement("span");
      const status = chk.status || "info";
      badge.className = `health-badge ${status === "ok" ? "is-ok" : status === "warn" ? "is-warn" : "is-info"}`;
      badge.textContent = status === "ok" ? "OK" : status === "warn" ? "ACTION" : "INFO";

      const name = document.createElement("span");
      name.className = "health-name";
      name.textContent = chk.title;

      const detail = document.createElement("span");
      detail.className = "health-detail";
      detail.textContent = chk.detail;

      row.append(badge, name, detail);

      if (chk.fix_label) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "btn-subtle btn-compact";
        btn.textContent = chk.fix_label;
        btn.addEventListener("click", () => applyPcSetupFix(chk.id, btn));
        row.appendChild(btn);
      }

      list.appendChild(row);
    });
  }

  async function recheckPcSetup() {
    const btn = $("#btn-recheck-pcsetup");
    if (btn) {
      btn.disabled = true;
      btn.textContent = "Checking...";
    }
    try {
      const res = await rpc("get_pc_setup");
      state.pcSetup = (res && res.pc_setup) || [];
      renderPcSetup();
      showToast("Windows PC Setup checks updated.", "ok");
    } catch (err) {
      showToast(err.message, "err");
    } finally {
      if (btn) {
        btn.disabled = false;
        btn.textContent = "Re-Check Setup";
      }
    }
  }

  async function applyPcSetupFix(fixId, btn) {
    if (btn) {
      btn.disabled = true;
      btn.textContent = "Applying...";
    }
    try {
      const res = await rpc("apply_pc_setup_fix", { fix_id: fixId });
      if (res && Array.isArray(res.pc_setup)) {
        state.pcSetup = res.pc_setup;
        renderPcSetup();
      }
      if (res && res.message) {
        appendLog(`PC Setup: ${res.message}`);
        showToast(res.message, "ok");
      }
    } catch (err) {
      showToast(err.message, "err");
      renderPcSetup();
    }
  }

  async function trimVramFit() {
    if (!state.config) return;
    try {
      commitPendingInputs();
      const snapshot = JSON.parse(JSON.stringify(state.config));
      const res = await rpc("trim_vram_fit", { config: state.config });
      state.lastTrimUndo = snapshot;
      state.config = res.config;
      state.profiles = res.profiles || state.profiles;
      state.savedSnapshot = JSON.stringify(res.config);
      state.vramFit = res.vram_fit || state.vramFit;
      state.health = res.health || state.health;
      state.commandPreview = res.command_preview || state.commandPreview;
      syncFormFromConfig();
      renderVramFit();
      renderHealth();
      renderCommandPreview();
      showToast("Trimmed settings to fit VRAM budget.", "ok");
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  async function undoVramTrim() {
    if (!state.lastTrimUndo) return;
    const prev = state.lastTrimUndo;
    state.lastTrimUndo = null;
    state.config = prev;
    syncFormFromConfig();
    await saveConfig();
    showToast("Restored settings from before VRAM trim.", "info");
  }

  function resetSection(sectionKey) {
    if (!state.config || !state.defaults) return;
    const fields = SECTION_RESET_FIELDS[sectionKey];
    if (!fields) return;
    let changed = 0;
    fields.forEach((f) => {
      if (Object.prototype.hasOwnProperty.call(state.defaults, f)) {
        if (state.config[f] !== state.defaults[f]) {
          state.config[f] = state.defaults[f];
          changed++;
        }
      }
    });
    if (changed === 0) {
      showToast("Section is already at defaults.", "info");
      return;
    }
    if (["display", "world", "fg"].includes(sectionKey)) {
      state.config.preset = "custom";
    }
    state.lastTrimUndo = null;
    syncFormFromConfig();
    scheduleCommandRefresh();
    const titles = {
      display: "Display",
      world: "World",
      fg: "Frame Gen",
      tuning: "Engine",
      paths: "System",
    };
    showToast(`Reset ${titles[sectionKey] || sectionKey} settings to defaults (${changed} changed). Save to apply.`, "ok");
  }

  function syncFormFromConfig() {
    const cfg = state.config;
    if (!cfg) return;

    $$(".seg-group[data-field]").forEach((group) => {
      const field = group.dataset.field;
      const val = String(cfg[field]);
      $$(".seg-btn", group).forEach((btn) => {
        btn.setAttribute("aria-checked", btn.dataset.value === val ? "true" : "false");
      });
    });

    $$(".switch-input[data-field]").forEach((input) => {
      input.checked = Boolean(cfg[input.dataset.field]);
    });

    const rtHint = $("#rt-mode-hint");
    if (rtHint) {
      rtHint.textContent =
        cfg.rt_mode === "off"
          ? "Experimental: disabling RT can cause crashes or missing interior lighting."
          : "Full console-exact Hardware RT (RTGI, reflections, and ray-traced shadows).";
    }

    const gfxHint = $("#graphics-preset-hint");
    if (gfxHint) {
      const hints = {
        default_lod: "Console default quality with trimmed LOD only (0.75x object/grass LOD, small cull 2).",
        cpu_boost: "Cuts heavy LODs, tessellation, water/hair simulation, BVH, and RT shadow cost.",
        uq_smooth: "Tuned for FSR 4 Ultra Quality (0.77x) + Full Textures with reduced volumetrics and shadows.",
        uq_balanced: "Balanced midpoint: Full textures, High sun shadows & BVH, Medium volumetrics and water.",
        uq_high: "Closest to console default with lighter CPU/GPU load on LOD, tessellation, and hair.",
        low: "Maximum GPU & CPU headroom across shadows, volumetrics, water, GI, and LOD.",
        medium: "Balanced visuals and performance: medium shadows, volumetrics, water, and 0.75x LOD.",
        high: "High fidelity within console limits: full LOD, high shadows, volumetrics, and water.",
        ultra: "Maximum internal quality tiers across shadows, GI, reflections, trees, and water.",
      };
      gfxHint.textContent =
        hints[cfg.graphics_preset] || "Console defaults (no overrides written to [untested]).";
    }

    $$("input[data-field]:not(.switch-input), select[data-field], textarea[data-field]").forEach((el) => {
      const val = cfg[el.dataset.field];
      if (val !== undefined && val !== null) {
        el.value = String(val);
      }
    });

    const dstorageRange = $("#range-dstorage-mb");
    if (dstorageRange) dstorageRange.value = String(cfg.dstorage_staging_mb);
    const dstorageCacheRange = $("#range-dstorage-cache-gb");
    if (dstorageCacheRange) dstorageCacheRange.value = String(cfg.dstorage_cache_gb || 0);

    const fpFovRange = $("#range-fp-fov");
    const fpFovBtn = $("#btn-fp-fov-default");
    const fpFovReadout = $("#fp-fov-readout");
    const isDefaultFov = !cfg.first_person_fov || cfg.first_person_fov === "default";
    if (fpFovRange && fpFovBtn && fpFovReadout) {
      fpFovBtn.setAttribute("aria-pressed", isDefaultFov ? "true" : "false");
      if (isDefaultFov) {
        fpFovRange.value = "90";
        fpFovReadout.textContent = "Default";
      } else {
        fpFovRange.value = String(cfg.first_person_fov);
        fpFovReadout.textContent = `${cfg.first_person_fov}°`;
      }
    }

    $$(".chip-btn[data-fps]").forEach((btn) => {
      btn.setAttribute("aria-pressed", Number(btn.dataset.fps) === Number(cfg.fps_cap) ? "true" : "false");
    });

    const resHint = $("#resolution-hint");
    if (resHint) resHint.hidden = cfg.console !== "series-s";

    const lowVramForPro = Boolean(
      state.hardware && state.hardware.gpu_vram_mb > 0 && state.hardware.gpu_vram_mb < 11776
    );
    const proBtn = $("#btn-console-ps5-pro");
    if (proBtn) {
      proBtn.title = lowVramForPro ? "Needs 12 GB VRAM" : "Series X + PS5 Pro detail overrides";
    }
    const proHint = $("#ps5-pro-vram-hint");
    if (proHint) proHint.hidden = !(lowVramForPro && cfg.console === "ps5-pro");

    const fgActive = cfg.frame_gen_mode !== "off";
    const upscalerFgHint = $("#upscaler-fg-hint");
    if (upscalerFgHint) upscalerFgHint.hidden = !(fgActive && cfg.upscaler === "off");

    const fsrSub = $("#fsr-subsettings");
    const upscalerActive = cfg.upscaler === "dlss" || cfg.upscaler === "fsr" || cfg.upscaler === "xess";
    if (fsrSub) {
      fsrSub.classList.toggle("is-sub-disabled", !upscalerActive);
      $$("button, select", fsrSub).forEach((el) => {
        el.disabled = !upscalerActive;
      });
    }
    const rowFsrVer = $("#row-fsr-version");
    if (rowFsrVer) {
      const fsrVerEnabled = cfg.upscaler === "fsr";
      rowFsrVer.classList.toggle("is-row-disabled", !fsrVerEnabled);
      $$("button", rowFsrVer).forEach((btn) => {
        btn.disabled = !fsrVerEnabled;
      });
    }

    const hdrSub = $("#hdr-subsettings");
    if (hdrSub) {
      hdrSub.classList.toggle("is-sub-disabled", !cfg.hdr);
      $$("select, input, button", hdrSub).forEach((el) => {
        el.disabled = !cfg.hdr;
      });
    }

    const isNvidia = Boolean(state.hardware && state.hardware.gpu_vendor === "nvidia");
    const nvNotice = $("#nvidia-rtx-notice");
    if (nvNotice) nvNotice.hidden = isNvidia;
    $$('[data-nvidia-only="true"]').forEach((row) => {
      const nrSubLock = row.id === "row-nr-scale" && !cfg.neural_rendering;
      const fwSubLock =
        (row.id === "row-frame-warp-reach" || Boolean(row.querySelector("#toggle-frame-warp-fg"))) &&
        !cfg.frame_warp;
      const locked = !isNvidia || nrSubLock || fwSubLock;
      row.classList.toggle("is-row-disabled", locked);
      $$("input, select, button", row).forEach((el) => {
        el.disabled = locked;
      });
    });

    const titleScaleDisabled = cfg.upscaler !== "off" || fgActive;
    $$("#group-scaling-mode .seg-btn").forEach((btn) => {
      btn.disabled = titleScaleDisabled;
    });

    $$("#group-fg-mult .seg-btn").forEach((btn) => {
      const m = Number(btn.dataset.value);
      btn.disabled =
        !fgActive ||
        (cfg.frame_gen_mode === "fsr" && m > 2) ||
        ((cfg.frame_gen_mode === "dlss" || cfg.frame_gen_mode === "mvfg" || cfg.frame_gen_mode === "xess") && m > 4);
    });

    const anrSub = $("#anr-subsettings");
    const anrActive = cfg.frame_gen_mode === "anr";
    if (anrSub) {
      anrSub.classList.toggle("is-sub-disabled", !anrActive);
      $$("select, input", anrSub).forEach((el) => {
        el.disabled = !anrActive;
      });
    }

    const dsIsSdl = cfg.ds_input === "sdl";
    const dsSdlHint = $("#ds-sdl-hint");
    if (dsSdlHint) dsSdlHint.hidden = !dsIsSdl;
    const dsTriggersToggle = $("#toggle-ds-triggers");
    const dsStrengthSel = $("#select-ds-strength");
    const dsLightbarSel = $("#select-ds-lightbar");
    if (dsTriggersToggle) dsTriggersToggle.disabled = dsIsSdl;
    if (dsStrengthSel) dsStrengthSel.disabled = dsIsSdl || !cfg.ds_triggers;
    if (dsLightbarSel) dsLightbarSel.disabled = dsIsSdl;
    const rowDsTriggers = $("#row-ds-triggers");
    const rowDsStrength = $("#row-ds-strength");
    const rowDsLightbar = $("#row-ds-lightbar");
    if (rowDsTriggers) rowDsTriggers.classList.toggle("is-row-disabled", dsIsSdl);
    if (rowDsStrength) rowDsStrength.classList.toggle("is-row-disabled", dsIsSdl || !cfg.ds_triggers);
    if (rowDsLightbar) rowDsLightbar.classList.toggle("is-row-disabled", dsIsSdl);

    const engineId = resolvedEngineId();
    $$(".setting-row[data-engine-only]").forEach((row) => {
      const allowed = String(row.dataset.engineOnly || "")
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      const locked = allowed.length > 0 && !allowed.includes(engineId);
      const nvLocked = row.dataset.nvidiaOnly === "true" && !isNvidia;
      const subLocked = Boolean(row.closest(".is-sub-disabled"));
      row.classList.toggle("is-engine-locked", locked);
      row.title = locked
        ? `Available when ${allowed.map((id) => engineMeta(id).name).join(" or ")} is selected`
        : "";
      $$("input, select, button", row).forEach((el) => {
        if (locked || nvLocked || subLocked) {
          el.disabled = true;
        } else if (!el.closest("#row-ds-strength") || (!dsIsSdl && cfg.ds_triggers)) {
          el.disabled = false;
        }
      });
    });

    const fallbackBtn = $("#btn-engine-fallback");
    if (fallbackBtn) fallbackBtn.hidden = !state.fallbackAvailable && engineId !== "fallback";
    const fallback359Btn = $("#btn-engine-fallback-359");
    if (fallback359Btn) fallback359Btn.hidden = !state.fallback359Available && engineId !== "fallback_359";

    const toggleModsMaster = $("#toggle-mods-master");
    if (toggleModsMaster) {
      toggleModsMaster.checked = !cfg.disable_native_mods;
    }

    renderHardware();
    renderReadout();
    renderProfiles();
    renderPresets();
    renderMods();
    updateAccordionBadges();
    updateDirtyIndicator();
  }

  function setRunnerState(nextState) {
    state.runnerState = nextState;
    const badge = $("#runtime-badge");
    const badgeText = $("#runtime-badge-text");
    const launchBtn = $("#btn-launch");
    const launchLabel = $("#btn-launch-label");
    const launchIcon = $("#launch-icon");
    const warmBtn = $("#btn-prewarm");
    const warmLabel = $("#btn-prewarm-label");

    if (badge) badge.dataset.state = nextState;

    if (nextState === "stopping") {
      if (badgeText) badgeText.textContent = "Stopping";
      launchBtn.classList.add("is-running");
      launchBtn.disabled = true;
      launchLabel.textContent = "Stopping...";
      launchIcon.innerHTML = '<rect x="4.5" y="4.5" width="11" height="11" rx="1" fill="currentColor" stroke="none"/>';
      warmBtn.disabled = true;
      warmLabel.textContent = "Pre-Warm Shaders";
    } else if (nextState === "running") {
      if (badgeText) badgeText.textContent = "Running";
      launchBtn.classList.add("is-running");
      launchBtn.disabled = state.busy;
      launchLabel.textContent = "Stop Runtime";
      launchIcon.innerHTML = '<rect x="4.5" y="4.5" width="11" height="11" rx="1" fill="currentColor" stroke="none"/>';
      warmBtn.disabled = true;
      warmLabel.textContent = "Pre-Warm Shaders";
    } else if (nextState === "warming") {
      if (badgeText) badgeText.textContent = "Pre-Warming";
      launchBtn.classList.add("is-running");
      launchBtn.disabled = state.busy;
      launchLabel.textContent = "Stop Pre-Warm";
      launchIcon.innerHTML = '<rect x="4.5" y="4.5" width="11" height="11" rx="1" fill="currentColor" stroke="none"/>';
      warmBtn.disabled = true;
      warmLabel.textContent = "Warming Shaders...";
    } else {
      if (badgeText) badgeText.textContent = "Ready";
      launchBtn.classList.remove("is-running");
      launchBtn.disabled = state.busy;
      launchLabel.textContent = "Play";
      launchIcon.innerHTML = '<polygon points="5,3.5 16.5,10 5,16.5" fill="currentColor" stroke="none"/>';
      warmBtn.disabled = state.busy;
      warmLabel.textContent = "Pre-Warm Shaders";
    }
  }

  function selectTab(tabKey, focusTab = false) {
    state.activeTab = tabKey;
    $$(".tab-btn").forEach((btn) => {
      const selected = btn.dataset.tab === tabKey;
      btn.setAttribute("aria-selected", selected ? "true" : "false");
      btn.tabIndex = selected ? 0 : -1;
      if (selected && focusTab) btn.focus();
    });
    $$(".tab-panel").forEach((panel) => {
      panel.hidden = panel.id !== `panel-${tabKey}`;
    });
    const stage = $("#main-stage");
    if (stage) stage.scrollTop = 0;
  }

  let previewTimer = null;
  function scheduleCommandRefresh() {
    clearTimeout(previewTimer);
    previewTimer = setTimeout(async () => {
      if (!state.config) return;
      try {
        const res = await rpc("preview_command", { config: state.config });
        if (res && typeof res.command_preview === "string") {
          state.commandPreview = res.command_preview;
          renderCommandPreview();
        }
        if (res && res.active_engine) {
          state.activeEngine = res.active_engine;
          renderHardware();
        }
        if (res && res.vram_fit) {
          state.vramFit = res.vram_fit;
          renderVramFit();
        }
        if (res && Array.isArray(res.health)) {
          state.health = res.health;
          renderHealth();
        }
      } catch (_err) {
        // Keep last preview on transient failure
      }
    }, 120);
  }

  const PRESET_NEUTRAL_FIELDS = new Set([
    "engine_mode", "game_exe", "anr_dir", "fsr_dir", "dlss_dir", "xess_dir",
    "display_mode", "tearing", "vsync", "hdr", "hdr_peak_brightness",
    "hdr_black_level", "hdr_brightness", "hdr_paper_white", "gamma",
    "perf_alerts", "taa", "upscaler_sharpener", "motion_blur",
    "motion_blur_limit", "motion_blur_scale", "rain_fix", "submit_ahead",
    "defer_close", "release_held", "view_mirror", "scoped_barriers",
    "batch_detile", "residency_priority", "copy_slab_reuse", "lighting_split",
    "p11_split", "instance_list_guard", "async_close", "dedicated_present_queue",
    "cpu_cores", "audio_mmcss", "audio_async", "audio_buffer_ms", "audio_lock",
    "adaptive_mip_limits", "adaptive_city_cull", "adaptive_city_cull_mode", "rt_denoise", "tex_drain_budget_ms",
    "tex_drain_frame_budget_ms", "amd_geom_fast_fp", "amd_safe_hw_fp",
    "rt_rehydrate_fast_trace", "pipeline_wait_ms", "keep_drawn_pipelines",
    "keep_world_load", "wait_spin_us", "copy_memo", "dstorage_workers",
    "dstorage_store_zlib", "reflex_mode", "sl_reflex_sleep", "reflex_cpu_sleep",
    "dlss_keep_sr", "dlss_int8_fg", "frame_catch_up", "pingpong_exchange",
    "ray_reconstruction_opt_out", "frame_warp_reach", "frame_warp_with_fg",
    "ultrawide", "perf_overlay", "perf_overlay_mode", "panel_scale",
    "panel_position", "menu_scale", "overlay_opacity", "overlay_theme",
    "hide_pipeline_banner", "game_language", "first_person", "first_person_fov",
    "depth_of_field", "vignette", "aim_vignette", "dark_edges", "heat_haze",
    "prepare_mode", "weather_fix", "gpu_crash_diagnostics", "disable_native_mods",
    "ds_input", "ds_triggers", "ds_trigger_strength", "ds_haptics", "ds_lightbar",
    "ultimate_edition", "bonus_content_pack", "skip_intro", "controls_mode",
    "left_stick_sensitivity", "left_stick_curve", "right_stick_sensitivity",
    "right_stick_curve", "extra_switches", "custom_env",
    "auto_check_updates", "auto_update", "update_repo", "mods_dir",
  ]);

  function mutateConfig(field, value) {
    if (!state.config) return;
    if (state.config[field] !== value && !PRESET_NEUTRAL_FIELDS.has(field)) {
      state.config.preset = "custom";
    }
    state.lastTrimUndo = null;
    state.config[field] = value;
    if (field === "perf_overlay_mode") {
      state.config.perf_overlay = value !== "off";
    } else if (field === "adaptive_city_cull_mode") {
      state.config.adaptive_city_cull = value !== "off";
      if (value !== "off") state.lastActiveCullMode = value;
    } else if (field === "dlss_int8_fg" && value === true) {
      state.config.use_mfg_unlocker = false;
    } else if (field === "use_mfg_unlocker" && value === true) {
      state.config.dlss_int8_fg = false;
    } else if (field === "ray_reconstruction" && state.config.console === "ps5-pro") {
      state.config.ray_reconstruction_opt_out = !value;
    } else if (field === "console") {
      state.config.ray_reconstruction_opt_out = false;
      const isRtx = Boolean(
        state.hardware &&
          state.hardware.gpu_vendor === "nvidia" &&
          /RTX/i.test(state.hardware.gpu_name || "")
      );
      if (value === "ps5-pro" && isRtx && state.config.graphics_preset === "default") {
        state.config.ray_reconstruction = true;
        if (state.config.reflex_mode === "default") {
          state.config.reflex_mode = "boost";
        }
      }
    }
    if (field === "frame_gen_mode" && value === "fsr") {
      state.config.fg_multiplier = 2;
    } else if (
      field === "frame_gen_mode" &&
      (value === "dlss" || value === "mvfg" || value === "xess") &&
      state.config.fg_multiplier > 4
    ) {
      state.config.fg_multiplier = 4;
    }
    syncFormFromConfig();
    scheduleCommandRefresh();
  }

  const numberBindings = [];

  function commitPendingInputs() {
    if (!state.config) return;
    numberBindings.forEach((commit) => commit(true));
    $$('input[type="text"][data-field], textarea[data-field]').forEach((input) => {
      const field = input.dataset.field;
      if (field && state.config[field] !== input.value) {
        state.config[field] = input.value;
      }
    });
  }

  async function autoOptimizePc() {
    if (!state.config) return;
    try {
      commitPendingInputs();
      const res = await rpc("auto_optimize", { config: state.config });
      state.config = res.config;
      state.lastTrimUndo = null;
      state.hardware = res.hardware || state.hardware;
      state.activeEngine = res.active_engine || state.activeEngine;
      state.presets = res.presets || state.presets;
      state.profiles = res.profiles || state.profiles;
      state.savedSnapshot = JSON.stringify(res.config);
      state.commandPreview = res.command_preview || state.commandPreview;
      state.health = res.health || state.health;
      state.vramFit = res.vram_fit || state.vramFit;
      syncFormFromConfig();
      renderVramFit();
      renderHealth();
      renderCommandPreview();
      appendLog(`Auto-optimized for this PC: ${res.summary || "done"}`);
      showToast("Optimized settings for your GPU, CPU, and display.", "ok");
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  async function applyPreset(presetKey) {
    if (!state.config) return;
    try {
      const res = await rpc("apply_preset", { config: state.config, preset: presetKey });
      state.config = res.config;
      state.lastTrimUndo = null;
      state.activeEngine = res.active_engine || state.activeEngine;
      state.presets = res.presets || state.presets;
      state.profiles = res.profiles || state.profiles;
      state.savedSnapshot = JSON.stringify(res.config);
      state.commandPreview = res.command_preview || state.commandPreview;
      state.health = res.health || state.health;
      state.vramFit = res.vram_fit || state.vramFit;
      syncFormFromConfig();
      renderVramFit();
      renderHealth();
      renderCommandPreview();
      appendLog(`Preset applied: ${res.preset_label || presetKey}`);
      showToast(`Preset applied: ${res.preset_title || presetKey}`, "ok");
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  async function saveConfig() {
    if (!state.config) return;
    commitPendingInputs();
    const saveBtn = $("#btn-save");
    if (saveBtn) saveBtn.disabled = true;
    try {
      const res = await rpc("save_config", { config: state.config });
      state.config = res.config;
      state.profiles = res.profiles || state.profiles;
      state.savedSnapshot = JSON.stringify(res.config);
      state.health = res.health || state.health;
      state.vramFit = res.vram_fit || state.vramFit;
      state.commandPreview = res.command_preview || state.commandPreview;
      syncFormFromConfig();
      renderVramFit();
      renderHealth();
      renderCommandPreview();
      appendLog("Configuration, nr_fg.ini, settings.ini, and menu_style.ini saved.");
      showToast("Configuration saved and synced.", "ok");
    } catch (err) {
      showToast(err.message, "err");
    } finally {
      if (saveBtn) saveBtn.disabled = false;
    }
  }

  async function saveProfile(explicitName) {
    if (!state.config) return;
    commitPendingInputs();
    const input = $("#profile-name-input");
    const rawName = typeof explicitName === "string" ? explicitName : input ? input.value : "";
    const name = rawName.trim();
    if (!name) {
      showToast("Enter a profile name first.", "warn");
      if (input) input.focus();
      return;
    }
    try {
      const res = await rpc("save_profile", { name, config: state.config });
      state.profiles = res.profiles || [];
      state.confirmDeleteProfileId = "";
      if (typeof explicitName !== "string" && input) input.value = "";
      renderProfiles();
      const savedName = (res.profile && res.profile.name) || name;
      appendLog(`Profile saved: ${savedName}`);
      showToast(`Profile saved: ${savedName}`, "ok");
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  async function loadProfile(id) {
    if (!state.config) return;
    try {
      const res = await rpc("load_profile", { id, config: state.config });
      state.config = res.config;
      state.lastTrimUndo = null;
      state.confirmDeleteProfileId = "";
      state.activeEngine = res.active_engine || state.activeEngine;
      state.presets = res.presets || state.presets;
      state.profiles = res.profiles || state.profiles;
      state.savedSnapshot = JSON.stringify(res.config);
      state.commandPreview = res.command_preview || state.commandPreview;
      state.health = res.health || state.health;
      state.vramFit = res.vram_fit || state.vramFit;
      syncFormFromConfig();
      renderVramFit();
      renderHealth();
      renderCommandPreview();
      const label = res.profile_name || id;
      appendLog(`Profile loaded: ${label}`);
      showToast(`Profile loaded: ${label}`, "ok");
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  async function deleteProfile(id, displayName) {
    if (!state.config) return;
    try {
      const res = await rpc("delete_profile", { id, config: state.config });
      state.profiles = res.profiles || [];
      renderProfiles();
      appendLog(`Profile deleted: ${displayName || id}`);
      showToast(`Profile deleted: ${displayName || id}`, "info");
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  async function refreshHealth() {
    const btn = $("#btn-recheck");
    if (btn) {
      btn.disabled = true;
      btn.textContent = "Checking...";
    }
    try {
      const res = await rpc("check_health", { config: state.config });
      state.health = res.health || [];
      if (Array.isArray(res.pc_setup)) {
        state.pcSetup = res.pc_setup;
        renderPcSetup();
      }
      if (typeof res.fallback_available === "boolean") state.fallbackAvailable = res.fallback_available;
      if (typeof res.fallback_359_available === "boolean") state.fallback359Available = res.fallback_359_available;
      syncFormFromConfig();
      renderHealth();
      showToast("Environment checks updated.", "ok");
    } catch (err) {
      showToast(err.message, "err");
    } finally {
      if (btn) {
        btn.disabled = false;
        btn.textContent = "Re-Check Files";
      }
    }
  }

  async function resyncRunnerState() {
    try {
      const res = await rpc("init");
      if (res && typeof res.runner_state === "string") {
        setRunnerState(res.runner_state);
        return;
      }
    } catch (_err) {
      // Fallback
    }
    setRunnerState(state.runnerState === "stopping" ? "idle" : state.runnerState);
  }

  async function toggleLaunch() {
    if (!state.config || state.busy || state.runnerState === "stopping") return;
    const wasActive = state.runnerState === "running" || state.runnerState === "warming";
    state.busy = true;
    setRunnerState(wasActive ? "stopping" : state.runnerState);
    try {
      if (wasActive) {
        const res = await rpc("stop_game");
        state.busy = false;
        setRunnerState((res && res.runner_state) || "idle");
      } else {
        commitPendingInputs();
        const res = await rpc("launch_game", { config: state.config });
        state.config = res.config || state.config;
        state.savedSnapshot = JSON.stringify(state.config);
        syncFormFromConfig();
        expandConsole(true);
        state.busy = false;
        setRunnerState((res && res.runner_state) || "idle");
      }
    } catch (err) {
      showToast(err.message, "err");
      if (!wasActive) {
        appendLog(`Launch blocked: ${err.message}`);
        expandConsole(true);
      }
      state.busy = false;
      await resyncRunnerState();
    } finally {
      if (state.busy) {
        state.busy = false;
        setRunnerState(state.runnerState);
      }
    }
  }

  async function runPrewarm() {
    if (!state.config || state.busy || state.runnerState !== "idle") return;
    commitPendingInputs();
    state.busy = true;
    setRunnerState(state.runnerState);
    try {
      const res = await rpc("prewarm", { config: state.config });
      expandConsole(true);
      state.busy = false;
      setRunnerState((res && res.runner_state) || "warming");
    } catch (err) {
      showToast(err.message, "err");
      appendLog(`Pre-warm error: ${err.message}`);
      state.busy = false;
      await resyncRunnerState();
    } finally {
      if (state.busy) {
        state.busy = false;
        setRunnerState(state.runnerState);
      }
    }
  }

  async function browsePath(field, kind) {
    try {
      const res = await rpc("browse_path", {
        kind,
        current: state.config ? state.config[field] : "",
      });
      if (res && res.path) {
        mutateConfig(field, res.path);
        if (field === "mods_dir") {
          await refreshMods(true);
        } else {
          await refreshHealth();
        }
      }
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  function expandConsole(forceOpen = null) {
    const dock = $("#console-dock");
    const btn = $("#btn-toggle-console");
    if (!dock) return;
    const next = forceOpen === null ? dock.dataset.expanded !== "true" : Boolean(forceOpen);
    dock.dataset.expanded = next ? "true" : "false";
    if (btn) btn.setAttribute("aria-expanded", next ? "true" : "false");
  }

  /* ==================== GitHub Updates ==================== */

  function formatBytes(bytes) {
    if (!bytes || bytes <= 0) return "";
    const mb = bytes / (1024 * 1024);
    return `${mb.toFixed(1)} MB`;
  }

  function renderUpdateStatus(errorMsg = null) {
    const info = state.updateInfo;
    const badge = $("#update-status-badge");
    const detail = $("#update-status-detail");
    const notesBox = $("#update-notes-box");
    const installBtn = $("#btn-install-update");
    const banner = $("#update-banner");
    const bannerTitle = $("#update-banner-title");
    const bannerTag = $("#update-banner-tag");
    const bannerBody = $("#update-banner-body");
    const bannerInstall = $("#btn-banner-install-update");
    const dockBtn = $("#dock-update-btn");

    if (errorMsg) {
      if (badge) {
        badge.textContent = "Check Failed";
        badge.className = "row-tag is-amd";
      }
      if (detail) detail.textContent = errorMsg;
      if (notesBox) notesBox.hidden = true;
      if (installBtn) installBtn.hidden = true;
      if (banner) banner.hidden = true;
      if (dockBtn) dockBtn.hidden = true;
      return;
    }

    if (!info) {
      if (badge) {
        badge.textContent = `v${state.appVersion}`;
        badge.className = "row-tag";
      }
      if (installBtn) installBtn.hidden = true;
      if (banner) banner.hidden = true;
      if (dockBtn) dockBtn.hidden = true;
      return;
    }

    const sizeTag = info.asset_size ? ` (${formatBytes(info.asset_size)})` : "";
    if (info.update_available) {
      if (badge) {
        badge.textContent = `${info.tag_name} available`;
        badge.className = "row-tag is-v4";
      }
      if (detail) {
        detail.textContent = info.download_url
          ? `Installed v${info.current_version} -> latest ${info.tag_name} on github.com/${info.repo}. Package: ${info.asset_name}${sizeTag}.`
          : `Installed v${info.current_version} -> latest ${info.tag_name} on github.com/${info.repo}. Open GitHub Releases to download.`;
      }
      if (notesBox) {
        notesBox.hidden = !info.release_notes;
        notesBox.textContent = info.release_notes || "";
      }
      if (installBtn) {
        installBtn.hidden = !info.download_url;
        installBtn.disabled = state.updateBusy;
        installBtn.textContent = state.updateBusy ? "Downloading..." : `Install ${info.tag_name}`;
      }
      if (dockBtn) {
        dockBtn.hidden = false;
        dockBtn.textContent = `Update ${info.tag_name} ready`;
      }
      if (banner) {
        banner.hidden = state.updateDismissedTag === info.tag_name;
        if (bannerTitle) bannerTitle.textContent = `PROJECT LEONI ${info.tag_name} available`;
        if (bannerTag) bannerTag.textContent = `v${info.current_version} -> ${info.tag_name}`;
        if (bannerBody) {
          const firstLine = (info.release_notes || "").split(/\r?\n/).find((l) => l.trim()) || `New release published on github.com/${info.repo}.`;
          bannerBody.textContent = firstLine.replace(/^#+\s*/, "");
        }
        if (bannerInstall) {
          bannerInstall.hidden = !info.download_url;
          bannerInstall.disabled = state.updateBusy;
          bannerInstall.textContent = state.updateBusy ? "Downloading..." : "Update Now";
        }
      }
    } else {
      if (badge) {
        badge.textContent = `Up to date (v${info.current_version})`;
        badge.className = "row-tag is-v4";
      }
      if (detail) {
        detail.textContent = `You are running v${info.current_version}. Latest published release on github.com/${info.repo} is ${info.tag_name}.`;
      }
      if (notesBox) notesBox.hidden = true;
      if (installBtn) installBtn.hidden = true;
      if (banner) banner.hidden = true;
      if (dockBtn) dockBtn.hidden = true;
    }
  }

  async function checkForUpdates(silent = false) {
    if (state.updateBusy) return;
    const btn = $("#btn-check-updates");
    if (btn) {
      btn.disabled = true;
      btn.textContent = "Checking...";
    }
    try {
      const repo = (state.config && state.config.update_repo) || "L30N1-STUDIO/PROJECT-LEONI";
      const info = await rpc("check_updates", { repo });
      state.updateInfo = info;
      renderUpdateStatus();
      if (info.update_available) {
        appendLog(`Updater: New release ${info.tag_name} found on github.com/${info.repo}.`);
        if (!silent) showToast(`Update available: ${info.tag_name}`, "ok");
        if (silent && state.config && state.config.auto_update && info.download_url) {
          appendLog(`Updater: Auto-Install is enabled; starting ${info.tag_name} download...`);
          await installUpdate();
        }
      } else if (!silent) {
        showToast(`PROJECT LEONI v${info.current_version} is up to date.`, "ok");
      }
    } catch (err) {
      renderUpdateStatus(err.message);
      if (!silent) showToast(err.message, "err");
    } finally {
      if (btn) {
        btn.disabled = false;
        btn.textContent = "Check for Updates";
      }
    }
  }

  async function installUpdate() {
    const info = state.updateInfo;
    if (!info || !info.download_url || state.updateBusy) return;
    state.updateBusy = true;
    renderUpdateStatus();
    expandConsole(true);
    try {
      const res = await rpc("install_update", {
        download_url: info.download_url,
        asset_name: info.asset_name,
        asset_size: info.asset_size,
      });
      showToast((res && res.message) || "Update installer launched.", "ok");
    } catch (err) {
      showToast(err.message, "err");
      appendLog(`Updater error: ${err.message}`);
    } finally {
      state.updateBusy = false;
      renderUpdateStatus();
    }
  }

  function openReleasesPage() {
    const repo = (state.config && state.config.update_repo) || "L30N1-STUDIO/PROJECT-LEONI";
    const url = (state.updateInfo && state.updateInfo.html_url) || `https://github.com/${repo}/releases`;
    rpc("open_url", { url }).catch((e) => showToast(e.message, "err"));
  }

  /* ==================== Native Mods Manager ==================== */

  function formatModSize(bytes) {
    if (!bytes || bytes <= 0) return "0 KB";
    if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  }

  function renderMods() {
    const list = $("#mods-list");
    const summary = $("#mods-summary-line");
    const navBadge = $("#mods-active-count");
    const data = state.modsData;
    const modsEnabled = state.config ? !state.config.disable_native_mods : true;

    if (!data) {
      if (navBadge) navBadge.hidden = true;
      return;
    }

    if (navBadge) {
      const showCount = modsEnabled && data.active_count > 0;
      navBadge.hidden = !showCount;
      navBadge.textContent = String(data.active_count);
    }

    if (summary) {
      if (!modsEnabled) {
        summary.textContent = `Paused (Native mods disabled) · ${data.total_count} installed`;
      } else if (data.has_asi_host) {
        summary.textContent = `${data.active_count} active / ${data.total_count} installed · ViceHook ASI host detected`;
      } else {
        summary.textContent = `${data.active_count} active / ${data.total_count} installed`;
      }
    }

    if (!list) return;
    list.innerHTML = "";
    const items = Array.isArray(data.mods) ? data.mods : [];
    if (items.length === 0) {
      const empty = document.createElement("div");
      empty.className = "state-placeholder";
      empty.textContent =
        "No .dll or .asi mods installed yet. Click Add Mod (.dll, .asi, or .zip) or place files into your mods directory.";
      list.appendChild(empty);
      return;
    }

    items.forEach((mod) => {
      const row = document.createElement("div");
      row.className = `mod-row${!mod.enabled || !modsEnabled ? " is-disabled" : ""}`;

      const info = document.createElement("div");
      info.className = "mod-info";

      const titleLine = document.createElement("div");
      titleLine.className = "mod-title-line";

      const nameEl = document.createElement("span");
      nameEl.className = "mod-name";
      nameEl.textContent = mod.name;
      titleLine.appendChild(nameEl);

      const kindTag = document.createElement("span");
      kindTag.className = `row-tag${mod.kind === "host" ? " is-v4" : ""}`;
      kindTag.textContent =
        mod.kind === "host" ? "ASI HOST" : mod.kind === "asi" ? "ASI" : "DLL";
      titleLine.appendChild(kindTag);

      if (mod.has_config) {
        const cfgTag = document.createElement("span");
        cfgTag.className = "row-tag";
        cfgTag.textContent = "CONFIG";
        titleLine.appendChild(cfgTag);
      }
      if (!mod.enabled) {
        const offTag = document.createElement("span");
        offTag.className = "row-tag";
        offTag.textContent = "DISABLED";
        titleLine.appendChild(offTag);
      }

      const meta = document.createElement("div");
      meta.className = "mod-meta";
      const parts = [mod.file_name, formatModSize(mod.size_bytes), mod.source];
      if (mod.managed_by_host && mod.enabled) {
        parts.push("loaded by ViceHook");
      }
      meta.textContent = parts.join(" · ");

      info.append(titleLine, meta);

      const actions = document.createElement("div");
      actions.className = "mod-actions";

      const swLabel = document.createElement("label");
      swLabel.className = "switch";
      const swInput = document.createElement("input");
      swInput.type = "checkbox";
      swInput.className = "switch-input";
      swInput.checked = Boolean(mod.enabled);
      swInput.setAttribute("aria-label", `Toggle ${mod.name}`);
      swInput.addEventListener("change", () => toggleModItem(mod.path, swInput.checked));
      const swTrack = document.createElement("span");
      swTrack.className = "switch-track";
      swTrack.setAttribute("aria-hidden", "true");
      swLabel.append(swInput, swTrack);

      const rmBtn = document.createElement("button");
      rmBtn.type = "button";
      rmBtn.className = "btn-subtle btn-compact btn-danger-subtle";
      rmBtn.textContent = "Remove";
      let confirmTimer = null;
      rmBtn.addEventListener("click", () => {
        if (rmBtn.dataset.armed === "true") {
          clearTimeout(confirmTimer);
          removeModItem(mod.path, mod.name);
        } else {
          rmBtn.dataset.armed = "true";
          rmBtn.classList.add("is-confirm");
          rmBtn.textContent = "Confirm?";
          confirmTimer = setTimeout(() => {
            rmBtn.dataset.armed = "false";
            rmBtn.classList.remove("is-confirm");
            rmBtn.textContent = "Remove";
          }, 3000);
        }
      });

      actions.append(swLabel, rmBtn);
      row.append(info, actions);
      list.appendChild(row);
    });
  }

  async function refreshMods(silent = false) {
    try {
      const res = await rpc("list_mods", { config: state.config });
      state.modsData = res;
      renderMods();
      if (!silent) showToast(`Scanned mods folder (${res.total_count} found).`, "ok");
    } catch (err) {
      if (!silent) showToast(err.message, "err");
    }
  }

  async function toggleModItem(modPath, enabled) {
    try {
      const res = await rpc("toggle_mod", {
        path: modPath,
        enabled,
        config: state.config,
      });
      state.modsData = res;
      renderMods();
      showToast(enabled ? "Mod enabled." : "Mod disabled.", "ok");
    } catch (err) {
      showToast(err.message, "err");
      await refreshMods(true);
    }
  }

  async function removeModItem(modPath, name) {
    try {
      const res = await rpc("remove_mod", {
        path: modPath,
        config: state.config,
      });
      state.modsData = res;
      renderMods();
      showToast(`Removed ${name}.`, "ok");
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  async function addModFiles() {
    try {
      const res = await rpc("add_mods", { config: state.config });
      if (res && res.mods) {
        state.modsData = res.mods;
        renderMods();
      }
      if (res && res.installed > 0) {
        showToast(`Installed ${res.installed} mod file${res.installed === 1 ? "" : "s"}.`, "ok");
      }
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  /* ==================== Command Search (Ctrl+K) ==================== */

  function buildSearchIndex() {
    const tabNames = {
      play: "Play",
      display: "Display",
      world: "World",
      fg: "Frame Gen",
      tuning: "Engine",
      mods: "Mods",
      paths: "System",
    };
    const items = [];
    $$(".tab-panel").forEach((panel) => {
      const tabKey = panel.id.replace(/^panel-/, "");
      const tabLabel = tabNames[tabKey] || tabKey;
      $$(".setting-row", panel).forEach((row) => {
        const labelEl = $(".row-label", row);
        const descEl = $(".row-desc", row);
        const title = labelEl ? labelEl.textContent.trim() : "";
        if (!title) return;
        const desc = descEl ? descEl.textContent.trim() : "";
        const control = row.querySelector("[data-field]");
        const field = control ? control.dataset.field : row.dataset.searchKey || "";
        const envKey = row.dataset.env || "";
        const haystack = `${title} ${desc} ${field} ${envKey} ${tabLabel}`.toLowerCase();
        items.push({ title, desc, field, envKey, tabKey, tabLabel, row, haystack });
      });
    });
    state.searchIndex = items;
  }

  function openCommandSearch() {
    const modal = $("#cmd-modal");
    const input = $("#cmd-input");
    if (!modal || !input) return;
    if (state.searchIndex.length === 0) buildSearchIndex();
    modal.hidden = false;
    input.value = "";
    state.searchSelectedIdx = 0;
    renderSearchResults("");
    requestAnimationFrame(() => input.focus());
  }

  function closeCommandSearch() {
    const modal = $("#cmd-modal");
    if (modal) modal.hidden = true;
  }

  function getFilteredSearch(query) {
    const q = query.trim().toLowerCase();
    if (!q) return state.searchIndex.slice(0, 24);
    const tokens = q.split(/\s+/).filter(Boolean);
    const matches = state.searchIndex
      .filter((item) => tokens.every((t) => item.haystack.includes(t)))
      .map((item) => {
        const titleLow = item.title.toLowerCase();
        const keyLow = `${item.field} ${item.envKey}`.toLowerCase();
        let rank = 3;
        if (titleLow.startsWith(q)) rank = 0;
        else if (tokens.every((t) => titleLow.includes(t))) rank = 1;
        else if (tokens.every((t) => keyLow.includes(t))) rank = 2;
        return { item, rank };
      })
      .sort((a, b) => a.rank - b.rank)
      .map((entry) => entry.item);
    return matches.slice(0, 32);
  }

  function renderSearchResults(query) {
    const container = $("#cmd-results");
    if (!container) return;
    const matches = getFilteredSearch(query);
    if (state.searchSelectedIdx >= matches.length) {
      state.searchSelectedIdx = Math.max(0, matches.length - 1);
    }
    container.innerHTML = "";
    if (matches.length === 0) {
      const empty = document.createElement("div");
      empty.className = "state-placeholder";
      empty.style.padding = "18px 12px";
      empty.textContent = "No matching settings found.";
      container.appendChild(empty);
      return;
    }
    matches.forEach((item, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `cmd-item${idx === state.searchSelectedIdx ? " is-selected" : ""}`;
      btn.innerHTML = `
        <div class="cmd-item-main">
          <div class="cmd-item-title"></div>
          <div class="cmd-item-desc"></div>
        </div>
        <div class="cmd-item-meta">
          <span class="cmd-item-tab"></span>
          <span class="cmd-item-key"></span>
        </div>
      `;
      $(".cmd-item-title", btn).textContent = item.title;
      $(".cmd-item-desc", btn).textContent = item.desc;
      $(".cmd-item-tab", btn).textContent = item.tabLabel;
      $(".cmd-item-key", btn).textContent = item.envKey || item.field;
      btn.addEventListener("mouseenter", () => {
        state.searchSelectedIdx = idx;
        $$(".cmd-item", container).forEach((el, i) =>
          el.classList.toggle("is-selected", i === idx)
        );
      });
      btn.addEventListener("click", () => jumpToSearchItem(item));
      container.appendChild(btn);
    });
  }

  function jumpToSearchItem(item) {
    closeCommandSearch();
    selectTab(item.tabKey);
    const parentDetails = item.row.closest("details");
    if (parentDetails) parentDetails.open = true;
    requestAnimationFrame(() => {
      item.row.scrollIntoView({ behavior: "smooth", block: "center" });
      $$(".is-search-highlight").forEach((el) => el.classList.remove("is-search-highlight"));
      item.row.classList.add("is-search-highlight");
      const focusable = item.row.querySelector("input, select, button, textarea");
      if (focusable && !focusable.disabled) focusable.focus({ preventScroll: true });
      setTimeout(() => item.row.classList.remove("is-search-highlight"), 1800);
    });
  }

  /* ==================== Event Bindings ==================== */

  function bindEvents() {
    const tabs = $$(".tab-btn");
    tabs.forEach((btn, idx) => {
      btn.addEventListener("click", () => selectTab(btn.dataset.tab));
      btn.addEventListener("keydown", (e) => {
        if (e.key === "ArrowRight" || e.key === "ArrowDown") {
          e.preventDefault();
          selectTab(tabs[(idx + 1) % tabs.length].dataset.tab, true);
        } else if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
          e.preventDefault();
          selectTab(tabs[(idx - 1 + tabs.length) % tabs.length].dataset.tab, true);
        } else if (e.key === "Home") {
          e.preventDefault();
          selectTab(tabs[0].dataset.tab, true);
        } else if (e.key === "End") {
          e.preventDefault();
          selectTab(tabs[tabs.length - 1].dataset.tab, true);
        }
      });
    });

    $$("[data-reset-section]").forEach((btn) => {
      btn.addEventListener("click", () => resetSection(btn.dataset.resetSection));
    });

    // Play 4 live Quick Controls
    const qRt = $("#quick-rt");
    if (qRt) {
      qRt.addEventListener("change", () => {
        mutateConfig("rt_mode", qRt.checked ? "on" : "off");
      });
    }
    const qFg = $("#quick-fg");
    if (qFg) {
      qFg.addEventListener("change", () => {
        if (qFg.checked) {
          const fallbackMode =
            state.hardware && state.hardware.gpu_vendor === "nvidia" ? "dlss" : "anr";
          mutateConfig("frame_gen_mode", state.lastActiveFgMode || fallbackMode);
        } else {
          mutateConfig("frame_gen_mode", "off");
        }
      });
    }
    const qCull = $("#quick-cull");
    if (qCull) {
      qCull.addEventListener("change", () => {
        mutateConfig("adaptive_city_cull_mode", qCull.checked ? (state.lastActiveCullMode || "balanced") : "off");
      });
    }
    const qOverlay = $("#quick-overlay");
    if (qOverlay) {
      qOverlay.addEventListener("change", () => {
        mutateConfig("perf_overlay_mode", qOverlay.checked ? "full" : "off");
      });
    }

    $$(".filter-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.presetFilter = btn.dataset.filter;
        $$(".filter-btn").forEach((b) =>
          b.setAttribute("aria-pressed", b === btn ? "true" : "false")
        );
        renderProfiles();
    renderPresets();
      });
    });

    $$(".seg-group[data-field]").forEach((group) => {
      const field = group.dataset.field;
      const isInt = group.dataset.type === "int";
      const btns = $$(".seg-btn", group);
      btns.forEach((btn, idx) => {
        btn.addEventListener("click", () => {
          if (btn.disabled) return;
          const val = isInt ? Number(btn.dataset.value) : btn.dataset.value;
          mutateConfig(field, val);
        });
        btn.addEventListener("keydown", (e) => {
          const step =
            e.key === "ArrowRight" || e.key === "ArrowDown"
              ? 1
              : e.key === "ArrowLeft" || e.key === "ArrowUp"
                ? -1
                : 0;
          if (!step) return;
          e.preventDefault();
          for (let offset = 1; offset <= btns.length; offset++) {
            const candidate = btns[(idx + step * offset + btns.length) % btns.length];
            if (!candidate.disabled) {
              candidate.focus();
              candidate.click();
              break;
            }
          }
        });
      });
    });

    $$(".switch-input[data-field]").forEach((input) => {
      input.addEventListener("change", () => {
        if (input.disabled) return;
        mutateConfig(input.dataset.field, input.checked);
      });
    });

    $$("select[data-field]").forEach((sel) => {
      sel.addEventListener("change", () => mutateConfig(sel.dataset.field, sel.value));
    });

    $$('input[type="text"][data-field], textarea[data-field]').forEach((input) => {
      input.addEventListener("input", () => mutateConfig(input.dataset.field, input.value));
    });

    const bindNumber = (inputId, rangeId, field, min, max) => {
      const num = $(inputId);
      if (!num) return;
      const range = rangeId ? $(rangeId) : null;
      const commit = (clampEmpty) => {
        if (!state.config) return;
        const text = num.value.trim();
        if (text === "" && !clampEmpty) return;
        const raw = Math.round(Number(text));
        if (!Number.isFinite(raw)) {
          if (!clampEmpty) return;
          num.value = String(min);
          if (range) range.value = String(min);
          if (state.config[field] !== min) mutateConfig(field, min);
          return;
        }
        const clamped = Math.max(min, Math.min(max, raw));
        if (clampEmpty) num.value = String(clamped);
        if (range) range.value = String(clamped);
        if (state.config[field] !== clamped) mutateConfig(field, clamped);
      };
      numberBindings.push(commit);
      num.addEventListener("input", () => commit(false));
      num.addEventListener("change", () => commit(true));
      if (range) {
        range.addEventListener("input", () => {
          const val = Number(range.value);
          num.value = String(val);
          mutateConfig(field, val);
        });
      }
    };

    bindNumber("#input-dstorage-mb", "#range-dstorage-mb", "dstorage_staging_mb", 32, 1024);
    bindNumber("#input-dstorage-cache-gb", "#range-dstorage-cache-gb", "dstorage_cache_gb", 0, 64);
    bindNumber("#input-dstorage-workers", null, "dstorage_workers", 0, 16);
    bindNumber("#input-kept-mips", null, "kept_mips_mb", 0, 8192);
    bindNumber("#input-stream-budget", null, "stream_budget_mb", 0, 14336);
    bindNumber("#input-card-budget", null, "card_budget_mb", 0, 24576);
    bindNumber("#input-audio-buffer-ms", null, "audio_buffer_ms", 0, 500);
    bindNumber("#input-pipeline-wait-ms", null, "pipeline_wait_ms", 0, 50);
    bindNumber("#input-wait-spin-us", null, "wait_spin_us", 0, 200);

    const trimBtn = $("#btn-trim-vram");
    if (trimBtn) trimBtn.addEventListener("click", trimVramFit);
    const undoBtn = $("#btn-undo-vram");
    if (undoBtn) undoBtn.addEventListener("click", undoVramTrim);
    const dismissCrashBtn = $("#btn-dismiss-crash");
    if (dismissCrashBtn) dismissCrashBtn.addEventListener("click", dismissCrash);
    const recheckPcBtn = $("#btn-recheck-pcsetup");
    if (recheckPcBtn) recheckPcBtn.addEventListener("click", recheckPcSetup);

    const fpFovRange = $("#range-fp-fov");
    const fpFovDefaultBtn = $("#btn-fp-fov-default");
    if (fpFovRange) {
      fpFovRange.addEventListener("input", () => {
        mutateConfig(
          "first_person_fov",
          String(Math.min(120, Math.max(70, Math.round(Number(fpFovRange.value)))))
        );
      });
    }
    if (fpFovDefaultBtn) {
      fpFovDefaultBtn.addEventListener("click", () => mutateConfig("first_person_fov", "default"));
    }

    $$(".chip-btn[data-fps]").forEach((btn) => {
      btn.addEventListener("click", () => mutateConfig("fps_cap", Number(btn.dataset.fps)));
    });

    $$("[data-browse]").forEach((btn) => {
      btn.addEventListener("click", () => browsePath(btn.dataset.browse, btn.dataset.kind));
    });

    $("#btn-launch").addEventListener("click", toggleLaunch);
    $("#btn-prewarm").addEventListener("click", runPrewarm);
    const autoOptBtn = $("#btn-auto-optimize");
    if (autoOptBtn) autoOptBtn.addEventListener("click", autoOptimizePc);
    const autoOptEngBtn = $("#btn-auto-optimize-engine");
    if (autoOptEngBtn) autoOptEngBtn.addEventListener("click", autoOptimizePc);
    $("#btn-save").addEventListener("click", saveConfig);
    $("#btn-recheck").addEventListener("click", refreshHealth);
    $("#health-summary-btn").addEventListener("click", () => selectTab("paths", true));
    $("#btn-fix-paths").addEventListener("click", () => selectTab("paths", true));
    $("#btn-open-logs").addEventListener("click", () =>
      rpc("open_logs").catch((e) => showToast(e.message, "err"))
    );
    $("#btn-open-saves").addEventListener("click", () =>
      rpc("open_saves").catch((e) => showToast(e.message, "err"))
    );

    const checkUpdBtn = $("#btn-check-updates");
    if (checkUpdBtn) checkUpdBtn.addEventListener("click", () => checkForUpdates(false));
    const installUpdBtn = $("#btn-install-update");
    if (installUpdBtn) installUpdBtn.addEventListener("click", installUpdate);
    const openRelBtn = $("#btn-open-releases");
    if (openRelBtn) openRelBtn.addEventListener("click", openReleasesPage);
    const bannerInstallBtn = $("#btn-banner-install-update");
    if (bannerInstallBtn) bannerInstallBtn.addEventListener("click", installUpdate);
    const bannerNotesBtn = $("#btn-banner-release-notes");
    if (bannerNotesBtn) bannerNotesBtn.addEventListener("click", openReleasesPage);
    const dismissUpdBtn = $("#btn-dismiss-update");
    if (dismissUpdBtn) {
      dismissUpdBtn.addEventListener("click", () => {
        if (state.updateInfo) state.updateDismissedTag = state.updateInfo.tag_name;
        renderUpdateStatus();
      });
    }
    const dockUpdBtn = $("#dock-update-btn");
    if (dockUpdBtn) {
      dockUpdBtn.addEventListener("click", () => {
        selectTab("paths", true);
        const sec = $("#section-updates");
        if (sec) sec.scrollIntoView({ behavior: "smooth", block: "start" });
      });
    }

    const toggleModsMaster = $("#toggle-mods-master");
    if (toggleModsMaster) {
      toggleModsMaster.addEventListener("change", () => {
        mutateConfig("disable_native_mods", !toggleModsMaster.checked);
      });
    }
    const btnSaveProfile = $("#btn-save-profile");
    if (btnSaveProfile) btnSaveProfile.addEventListener("click", () => saveProfile());
    const profileInput = $("#profile-name-input");
    if (profileInput) {
      profileInput.addEventListener("keydown", (e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          saveProfile();
        }
      });
    }
    const btnOpenProfiles = $("#btn-open-profiles");
    if (btnOpenProfiles) {
      btnOpenProfiles.addEventListener("click", () =>
        rpc("open_profiles").catch((e) => showToast(e.message, "err"))
      );
    }

    const btnAddMods = $("#btn-add-mods");
    if (btnAddMods) btnAddMods.addEventListener("click", addModFiles);
    const btnOpenMods = $("#btn-open-mods");
    if (btnOpenMods) {
      btnOpenMods.addEventListener("click", () =>
        rpc("open_mods", { config: state.config }).catch((e) => showToast(e.message, "err"))
      );
    }
    const btnRefreshMods = $("#btn-refresh-mods");
    if (btnRefreshMods) btnRefreshMods.addEventListener("click", () => refreshMods(false));

    $("#btn-copy-cmd").addEventListener("click", async () => {
      const text = $("#command-preview").textContent || "";
      try {
        await navigator.clipboard.writeText(text);
        showToast("Launch command copied.", "ok");
      } catch (_err) {
        showToast("Clipboard unavailable.", "err");
      }
    });

    $("#btn-toggle-console").addEventListener("click", () => expandConsole());
    $("#btn-close-console").addEventListener("click", () => expandConsole(false));
    $("#btn-clear-logs").addEventListener("click", () => {
      state.logs = [];
      renderLogs();
    });
    $("#btn-copy-logs").addEventListener("click", async () => {
      if (state.logs.length === 0) {
        showToast("No logs to copy yet.", "info");
        return;
      }
      try {
        await navigator.clipboard.writeText(state.logs.join("\n"));
        showToast("Runtime logs copied.", "ok");
      } catch (_err) {
        showToast("Clipboard unavailable.", "err");
      }
    });

    // Command Search bindings
    const openSearchBtn = $("#btn-open-search");
    if (openSearchBtn) openSearchBtn.addEventListener("click", openCommandSearch);
    const cmdModal = $("#cmd-modal");
    const cmdInput = $("#cmd-input");
    if (cmdModal) {
      cmdModal.addEventListener("click", (e) => {
        if (e.target === cmdModal) closeCommandSearch();
      });
    }
    if (cmdInput) {
      cmdInput.addEventListener("input", () => {
        state.searchSelectedIdx = 0;
        renderSearchResults(cmdInput.value);
      });
      cmdInput.addEventListener("keydown", (e) => {
        const matches = getFilteredSearch(cmdInput.value);
        if (e.key === "ArrowDown") {
          e.preventDefault();
          if (matches.length > 0) {
            state.searchSelectedIdx = (state.searchSelectedIdx + 1) % matches.length;
            renderSearchResults(cmdInput.value);
            const active = $("#cmd-results .is-selected");
            if (active) active.scrollIntoView({ block: "nearest" });
          }
        } else if (e.key === "ArrowUp") {
          e.preventDefault();
          if (matches.length > 0) {
            state.searchSelectedIdx = (state.searchSelectedIdx - 1 + matches.length) % matches.length;
            renderSearchResults(cmdInput.value);
            const active = $("#cmd-results .is-selected");
            if (active) active.scrollIntoView({ block: "nearest" });
          }
        } else if (e.key === "Enter") {
          e.preventDefault();
          const chosen = matches[state.searchSelectedIdx];
          if (chosen) jumpToSearchItem(chosen);
        } else if (e.key === "Escape") {
          e.preventDefault();
          closeCommandSearch();
        }
      });
    }

    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        const modal = $("#cmd-modal");
        if (modal && !modal.hidden) closeCommandSearch();
        else openCommandSearch();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        saveConfig();
      } else if (e.key === "Escape") {
        const modal = $("#cmd-modal");
        if (modal && !modal.hidden) {
          closeCommandSearch();
        } else if ($("#console-dock").dataset.expanded === "true") {
          expandConsole(false);
        }
      }
    });
  }

  async function init() {
    bindEvents();
    buildSearchIndex();
    try {
      const data = await rpc("init");
      state.appVersion = data.app_version || "4.0.3";
      state.config = data.config;
      state.defaults = data.defaults || null;
      state.hardware = data.hardware || null;
      state.activeEngine = data.active_engine || null;
      state.fallbackAvailable = Boolean(data.fallback_available);
      state.fallback359Available = Boolean(data.fallback_359_available);
      state.savedSnapshot = JSON.stringify(data.config);
      state.presets = data.presets || [];
      state.profiles = data.profiles || [];
      state.health = data.health || [];
      state.vramFit = data.vram_fit || null;
      state.pcSetup = data.pc_setup || [];
      state.lastCrash = data.last_crash || null;
      state.modsData = data.mods || null;
      state.commandPreview = data.command_preview || "";
      syncFormFromConfig();
      renderVramFit();
      renderCrashAdvisory();
      renderPcSetup();
      renderHealth();
      renderCommandPreview();
      renderUpdateStatus();
      setRunnerState(data.runner_state || "idle");
      if (state.config && state.config.auto_check_updates) {
        setTimeout(() => checkForUpdates(true), 600);
      }
    } catch (err) {
      const summaryEl = $("#readout-summary");
      if (summaryEl) {
        summaryEl.hidden = false;
        summaryEl.textContent = "Failed to load PROJECT LEONI configuration.";
      }
      const presetList = $("#preset-list");
      if (presetList) presetList.innerHTML = `<div class="state-placeholder">Error loading presets: ${err.message}</div>`;
      const healthTable = $("#health-table");
      if (healthTable) healthTable.innerHTML = `<div class="state-placeholder">Error verifying environment: ${err.message}</div>`;
      showToast(`Startup error: ${err.message}`, "err");
    }
  }

  document.addEventListener("DOMContentLoaded", init);
})();
