(() => {
  "use strict";

  const state = {
    config: null,
    hardware: null,
    activeEngine: null,
    fallbackAvailable: false,
    fallback359Available: false,
    savedSnapshot: "",
    presets: [],
    health: [],
    vramFit: null,
    lastTrimUndo: null,
    pcSetup: [],
    lastCrash: null,
    commandPreview: "",
    activeTab: "play",
    presetFilter: "all",
    runnerState: "idle", // idle | running | warming | stopping
    logs: [],
    busy: false,
  };

  function resolvedEngineId() {
    const mode = String((state.config && state.config.engine_mode) || "auto")
      .trim()
      .toLowerCase();
    if (
      [
        "fallback_359",
        "fallback-359",
        "fallback359",
        "v359",
        "v3.5.9",
        "3.5.9",
        "359",
        "fallback_358",
        "fallback-358",
        "fallback358",
        "v358",
        "v3.5.8",
        "3.5.8",
        "358",
        "fallback_353",
        "fallback-353",
        "fallback353",
        "v353",
        "v3.5.3",
        "3.5.3",
        "353",
        "fallback_345",
        "fallback-345",
        "fallback345",
        "v345",
        "v3.4.5",
        "3.4.5",
        "345",
        "fallback_344",
        "fallback-344",
        "fallback344",
        "v344",
        "v3.4.4",
        "3.4.4",
        "344",
      ].includes(mode)
    ) {
      return "fallback_359";
    }
    if (
      [
        "fallback",
        "fallback_360",
        "fallback-360",
        "fallback360",
        "v360",
        "v3.6.0",
        "3.6.0",
        "360",
        "amd",
        "legacy",
        "legacy-amd",
        "legacy_amd",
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
        name: "LEONI Fallback v3.6.0",
        version: "LEONI Fallback v3.6.0",
        binary: "leoni-fallback.exe",
      };
    }
    return {
      id: "unified",
      name: "LEONI Unified",
      version: "LEONI Unified v3.7.1",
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
    setTimeout(() => {
      el.remove();
    }, 3200);
  }

  function appendLog(line) {
    state.logs.push(line);
    if (state.logs.length > 600) {
      state.logs.splice(0, state.logs.length - 600);
    }
    renderLogs();
  }

  function appendLogs(lines) {
    if (!lines || lines.length === 0) return;
    for (let i = 0; i < lines.length; i++) {
      if (typeof lines[i] === "string") state.logs.push(lines[i]);
    }
    if (state.logs.length > 600) {
      state.logs.splice(0, state.logs.length - 600);
    }
    renderLogs();
  }

  function renderLogs() {
    const emptyEl = $("#log-empty");
    const outEl = $("#log-output");
    const countEl = $("#console-line-count");
    const bodyEl = $("#console-body");
    countEl.textContent = `${state.logs.length} ${state.logs.length === 1 ? "line" : "lines"}`;
    if (state.logs.length === 0) {
      emptyEl.hidden = false;
      outEl.hidden = true;
      outEl.textContent = "";
      return;
    }
    emptyEl.hidden = true;
    outEl.hidden = false;
    outEl.textContent = state.logs.join("\n");
    bodyEl.scrollTop = bodyEl.scrollHeight;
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
        if (
          !best ||
          (Math.abs(diff - best.diff) > 0.12 ? diff < best.diff : area > best.area)
        ) {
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
    if (cfg.upscaler === "dlss") {
      effUpscaler = "dlss";
    } else if (cfg.upscaler === "xess") {
      effUpscaler = "xess";
    } else if (cfg.upscaler === "fsr") {
      effUpscaler = "fsr";
    } else if (cfg.frame_gen_mode === "dlss") {
      effUpscaler = "dlss";
    } else if (cfg.frame_gen_mode === "xess") {
      effUpscaler = "xess";
    } else if (cfg.frame_gen_mode !== "off") {
      effUpscaler = "fsr";
    }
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

    let rtLabel = "Full RT";
    if (cfg.rt_mode === "off") {
      rtLabel = "RT Off";
    }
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
    const badge = $("#engine-badge");
    const badgeText = $("#engine-badge-text");
    if (badge && badgeText) {
      badge.dataset.engine = eng.id;
      badgeText.textContent = eng.version;
    }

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
        routingNote.textContent = `Auto detected ${hw.gpu_name} -> running ${eng.version} (${eng.binary}).`;
      } else {
        const rec = engineMeta(hw.recommended_engine || "unified").name;
        routingNote.textContent = `Manual override active: ${eng.version} (recommended for your GPU: ${rec}).`;
      }
    }

    const gpuNameEl = $("#hw-gpu-name");
    const gpuSubEl = $("#hw-gpu-sub");
    const cpuNameEl = $("#hw-cpu-name");
    const cpuSubEl = $("#hw-cpu-sub");
    const ramDispEl = $("#hw-ram-display");
    const dispSubEl = $("#hw-display-sub");
    const engNameEl = $("#hw-engine-name");
    const gpuPrefEl = $("#hw-gpu-pref");
    if (gpuNameEl) gpuNameEl.textContent = hw.gpu_name || "Unknown GPU";
    if (gpuSubEl) {
      gpuSubEl.textContent = hw.device_tier_label
        ? `${vramGb} GB VRAM · ${hw.device_tier_label}`
        : `${vramGb} GB VRAM (${hw.gpu_tier || "auto"} tier)`;
    }
    if (cpuNameEl) cpuNameEl.textContent = hw.cpu_name || "Unknown CPU";
    if (cpuSubEl) cpuSubEl.textContent = `${hw.cpu_physical_cores} cores / ${hw.cpu_logical_threads} threads`;
    if (ramDispEl) ramDispEl.textContent = `${ramGb} GB System RAM`;
    if (dispSubEl) dispSubEl.textContent = `${hw.monitor_width}x${hw.monitor_height} @ ${hw.monitor_hz} Hz`;
    if (engNameEl) engNameEl.textContent = eng.version;
    if (gpuPrefEl) {
      gpuPrefEl.textContent = hw.high_perf_gpu_registered
        ? "Windows GPU: High Performance (auto-set)"
        : "Windows GPU: Standard";
    }

    const playGpu = $("#play-hw-gpu");
    const playCpu = $("#play-hw-cpu");
    const playRam = $("#play-hw-ram");
    const playDisp = $("#play-hw-display");
    if (playGpu) {
      const text = `${hw.gpu_name || "Unknown GPU"} (${vramGb} GB)`;
      playGpu.textContent = text;
      playGpu.title = text;
    }
    if (playCpu) {
      const cpuClean = (hw.cpu_name || "Unknown CPU").replace(/\s+Processor$/i, "");
      const text = `${cpuClean} (${hw.cpu_physical_cores}C/${hw.cpu_logical_threads}T)`;
      playCpu.textContent = text;
      playCpu.title = text;
    }
    if (playRam) {
      const text = `${ramGb} GB RAM`;
      playRam.textContent = text;
      playRam.title = text;
    }
    if (playDisp) {
      const text = `${hw.monitor_width}x${hw.monitor_height} @ ${hw.monitor_hz} Hz`;
      playDisp.textContent = text;
      playDisp.title = text;
    }
  }

  function updateDirtyIndicator() {
    if (!state.config) return;
    const isDirty = JSON.stringify(state.config) !== state.savedSnapshot;
    const badge = $("#unsaved-indicator");
    const saveBtn = $("#btn-save");
    badge.hidden = !isDirty;
    saveBtn.classList.toggle("is-dirty", isDirty);
    $("#btn-save-label").textContent = isDirty ? "Save Changes" : "Save Config";
  }

  function renderReadout() {
    if (!state.config) return;
    const cfg = state.config;
    const { consoleLabel, dims, scaleLabel, rtLabel, fgLabel } = formatActiveMode(cfg);
    $("#readout-console").textContent = consoleLabel;
    $("#readout-res").textContent = dims;
    const activePreset = state.presets.find((p) => p.key === cfg.preset);
    const heroTitle = $("#hero-title");
    if (heroTitle) {
      heroTitle.textContent = activePreset ? activePreset.title : `${consoleLabel} · ${dims}`;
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
    $("#spec-scale").textContent = scaleLabel;
    const specRt = $("#spec-rt");
    if (specRt) specRt.textContent = rtLabel;
    $("#spec-fg").textContent = fgLabel;
    $("#spec-fps").textContent = `${cfg.fps_cap} FPS`;
  }

  function renderPresets() {
    const container = $("#preset-list");
    container.innerHTML = "";
    const filtered = state.presets.filter((p) => {
      if (state.presetFilter === "all") return true;
      if (state.presetFilter === "recommended") return p.fit === "recommended";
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
      btn.dataset.fit = p.fit || "good";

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
      btn.addEventListener("keydown", (e) => {
        const items = $$(".preset-item", container);
        const curIdx = items.indexOf(btn);
        if (e.key === "ArrowDown" || e.key === "ArrowRight") {
          e.preventDefault();
          const next = items[(curIdx + 1) % items.length];
          if (next) {
            next.focus();
            next.click();
          }
        } else if (e.key === "ArrowUp" || e.key === "ArrowLeft") {
          e.preventDefault();
          const prev = items[(curIdx - 1 + items.length) % items.length];
          if (prev) {
            prev.focus();
            prev.click();
          }
        }
      });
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
      list.innerHTML = '<div class="state-placeholder">Unable to inspect environment files. Click Re-Check Files to retry.</div>';
      pill.dataset.state = "warn";
      pillText.textContent = "Check unavailable";
      return;
    }

    const total = state.health.length;
    const missing = state.health.filter((h) => !h.ok);
    const okCount = total - missing.length;

    if (missing.length === 0) {
      pill.dataset.state = "ok";
      pillText.textContent = `${okCount}/${total} checks ready`;
      tabCount.hidden = true;
    } else {
      pill.dataset.state = "warn";
      pillText.textContent = `${missing.length} ${missing.length === 1 ? "issue" : "issues"} found`;
      tabCount.hidden = false;
      tabCount.textContent = String(missing.length);
    }

    const critical = missing.filter(
      (m) =>
        m.name.startsWith("Active engine") ||
        m.name === "Title executable" ||
        m.name === "DXR shader replacements"
    );
    if (critical.length > 0) {
      alertBox.hidden = false;
      alertBody.textContent = `Missing: ${critical.map((c) => c.name).join(", ")}.`;
    } else {
      alertBox.hidden = true;
    }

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
    el.textContent = state.commandPreview || "Command preview unavailable.";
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
      if (
        obs &&
        typeof obs.peak_used_gb === "number" &&
        typeof obs.median_budget_gb === "number" &&
        obs.median_budget_gb > 0
      ) {
        obsPill.hidden = false;
        obsPill.dataset.pressure = obs.pressure_seen ? "warn" : "ok";
        obsPill.textContent = `Last Run: ${obs.peak_used_gb.toFixed(1)} / ${obs.median_budget_gb.toFixed(1)} GB peak`;
        obsPill.title = obs.pressure_seen
          ? `Observed on ${obs.gpu} (${obs.windows} windows, memory pressure seen)`
          : `Observed on ${obs.gpu} (${obs.windows} windows, no memory pressure)`;
      } else {
        obsPill.hidden = true;
        obsPill.textContent = "";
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
    if (undoBtn) {
      undoBtn.hidden = !state.lastTrimUndo;
    }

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
        const wrap = document.createElement("div");
        wrap.className = "pc-fix-wrap";
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "btn-subtle btn-compact";
        btn.textContent = chk.fix_label;
        btn.addEventListener("click", () => applyPcSetupFix(chk.id, btn));
        wrap.appendChild(btn);
        row.appendChild(wrap);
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
        btn.textContent = "Re-Check PC Setup";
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

    const engineId = resolvedEngineId();
    const rtHint = $("#rt-mode-hint");
    if (rtHint) {
      if (cfg.rt_mode === "off") {
        rtHint.textContent = "Experimental: disabling RT can cause crashes or missing interior lighting. Use Full RT for stable play.";
      } else {
        rtHint.textContent = "Full console-exact Hardware RT (RTGI, reflections, and ray-traced shadows).";
      }
    }

    const gfxHint = $("#graphics-preset-hint");
    if (gfxHint) {
      if (cfg.graphics_preset === "default_lod") {
        gfxHint.textContent = "Console Default quality with trimmed LOD only: keeps all shadows, RT, water, volumetrics, textures, and BVH untouched while lowering object/grass LOD (0.75x), small object culling (2), and distant vehicle LOD.";
      } else if (cfg.graphics_preset === "cpu_boost") {
        gfxHint.textContent = "Cuts heavy LODs, tessellation, water/hair simulation, BVH, and RT shadow cost while keeping textures and core lighting sharp.";
      } else if (cfg.graphics_preset === "uq_smooth") {
        gfxHint.textContent = "Tuned for FSR 4 Ultra Quality (0.77x) + Full Textures: cuts volumetrics, soft/screen-space shadows, SSRO, water reflections, and CPU LOD/BVH work.";
      } else if (cfg.graphics_preset === "uq_balanced") {
        gfxHint.textContent = "Midpoint between UQ Smooth and UQ High: Full textures, High sun shadows & BVH, water SSR, damage models, SSRO 2, and 0.75x LOD with Medium local/soft shadows, volumetrics, and water.";
      } else if (cfg.graphics_preset === "uq_high") {
        gfxHint.textContent = "Closest to Series X Default with lighter CPU and GPU load: keeps Full textures, High BVH, console Custom water and volumetrics, High shadows, mirrors, decals, and SSR while trimming LOD (0.75x), tessellation, hair, and water simulation.";
      } else if (cfg.graphics_preset === "low") {
        gfxHint.textContent = "Maximum GPU & CPU headroom: lowers shadows, volumetrics, water reflections (256x128), GI, and LOD distances.";
      } else if (cfg.graphics_preset === "medium") {
        gfxHint.textContent = "Balanced visuals and performance: medium shadows, volumetrics, water (512x256), and 0.75x LOD scale.";
      } else if (cfg.graphics_preset === "high") {
        gfxHint.textContent = "High fidelity within console limits: full LOD scale, high shadows, volumetrics, and 1024x512 water reflections.";
      } else if (cfg.graphics_preset === "ultra") {
        gfxHint.textContent = "Maximum internal quality tiers across shadows, GI, reflections, trees, and water.";
      } else {
        gfxHint.textContent = "Console defaults (no overrides written to [untested]).";
      }
    }

    $$("input[data-field]:not(.switch-input), select[data-field]").forEach((el) => {
      const val = cfg[el.dataset.field];
      if (val !== undefined && val !== null) {
        el.value = String(val);
      }
    });

    const dstorageRange = $("#range-dstorage-mb");
    if (dstorageRange) dstorageRange.value = String(cfg.dstorage_staging_mb);
    const dstorageCacheRange = $("#range-dstorage-cache-gb");
    if (dstorageCacheRange) dstorageCacheRange.value = String(cfg.dstorage_cache_gb || 0);

    // First-person FOV slider + Game Default reset button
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

    const isSeriesS = cfg.console === "series-s";
    $("#resolution-hint").hidden = !isSeriesS;

    const lowVramForPro = Boolean(
      state.hardware && state.hardware.gpu_vram_mb > 0 && state.hardware.gpu_vram_mb < 11776
    );
    const proBtn = $("#btn-console-ps5-pro");
    if (proBtn) {
      proBtn.title = lowVramForPro ? "Needs 12 GB VRAM" : "Series X + PS5 Pro detail overrides";
    }
    const proHint = $("#ps5-pro-vram-hint");
    if (proHint) {
      proHint.hidden = !(lowVramForPro && cfg.console === "ps5-pro");
    }

    const fgActive = cfg.frame_gen_mode !== "off";
    const upscalerFgHint = $("#upscaler-fg-hint");
    if (upscalerFgHint) {
      upscalerFgHint.hidden = !(fgActive && cfg.upscaler === "off");
    }
    const fsrSub = $("#fsr-subsettings");
    const upscalerActive = cfg.upscaler === "dlss" || cfg.upscaler === "fsr" || cfg.upscaler === "xess";
    fsrSub.classList.toggle("is-sub-disabled", !upscalerActive);
    $$("button, select", fsrSub).forEach((el) => {
      el.disabled = !upscalerActive;
    });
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

    // Gate NVIDIA RTX-only controls cleanly on AMD/Intel GPUs.
    const isNvidia = Boolean(state.hardware && state.hardware.gpu_vendor === "nvidia");
    const nvNotice = $("#nvidia-rtx-notice");
    if (nvNotice) nvNotice.hidden = isNvidia;
    $$('[data-nvidia-only="true"]').forEach((row) => {
      const nrSubLock = row.id === "row-nr-scale" && !cfg.neural_rendering;
      const fwSubLock =
        (row.id === "row-frame-warp-reach" || row.querySelector("#toggle-frame-warp-fg")) &&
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

    const multBtns = $$("#group-fg-mult .seg-btn");
    multBtns.forEach((btn) => {
      const m = Number(btn.dataset.value);
      btn.disabled =
        !fgActive ||
        (cfg.frame_gen_mode === "fsr" && m > 2) ||
        ((cfg.frame_gen_mode === "dlss" || cfg.frame_gen_mode === "mvfg" || cfg.frame_gen_mode === "xess") && m > 4);
    });

    const anrSub = $("#anr-subsettings");
    const anrActive = cfg.frame_gen_mode === "anr";
    anrSub.classList.toggle("is-sub-disabled", !anrActive);
    $$("select, input", anrSub).forEach((el) => {
      el.disabled = !anrActive;
    });

    // DualSense native controls disabled when SDL backend is selected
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

    // Dynamically enable/disable rows and buttons gated to specific engines without overriding
    // NVIDIA-only or parent sub-section locks.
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
    $$(".seg-btn[data-engine-only]").forEach((btn) => {
      const allowed = String(btn.dataset.engineOnly || "")
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      const locked = allowed.length > 0 && !allowed.includes(engineId);
      const parentLocked = Boolean(
        btn.closest(".is-sub-disabled") ||
          btn.closest(".is-row-disabled") ||
          btn.closest(".is-engine-locked")
      );
      btn.disabled = locked || parentLocked;
      btn.title = locked
        ? `Available when ${allowed.map((id) => engineMeta(id).name).join(" or ")} is selected`
        : "";
    });

    // Show Fallback v3.6.0 / v3.5.9 buttons whenever their binaries are present (or currently selected)
    const fallbackBtn = $("#btn-engine-fallback");
    if (fallbackBtn) {
      fallbackBtn.hidden = !state.fallbackAvailable && engineId !== "fallback";
    }
    const fallback359Btn = $("#btn-engine-fallback-359");
    if (fallback359Btn) {
      fallback359Btn.hidden = !state.fallback359Available && engineId !== "fallback_359";
    }

    renderHardware();
    renderReadout();
    renderPresets();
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

    badge.dataset.state = nextState;

    if (nextState === "stopping") {
      badgeText.textContent = "Stopping";
      launchBtn.classList.add("is-running");
      launchBtn.disabled = true;
      launchLabel.textContent = "Stopping...";
      launchIcon.innerHTML = '<rect x="4.5" y="4.5" width="11" height="11" rx="1" fill="currentColor" stroke="none"/>';
      warmBtn.disabled = true;
      warmLabel.textContent = "Pre-Warm Shaders";
    } else if (nextState === "running") {
      badgeText.textContent = "Running";
      launchBtn.classList.add("is-running");
      launchBtn.disabled = state.busy;
      launchLabel.textContent = "Stop Runtime";
      launchIcon.innerHTML = '<rect x="4.5" y="4.5" width="11" height="11" rx="1" fill="currentColor" stroke="none"/>';
      warmBtn.disabled = true;
      warmLabel.textContent = "Pre-Warm Shaders";
    } else if (nextState === "warming") {
      badgeText.textContent = "Pre-Warming";
      launchBtn.classList.add("is-running");
      launchBtn.disabled = state.busy;
      launchLabel.textContent = "Stop Pre-Warm";
      launchIcon.innerHTML = '<rect x="4.5" y="4.5" width="11" height="11" rx="1" fill="currentColor" stroke="none"/>';
      warmBtn.disabled = true;
      warmLabel.textContent = "Warming Shaders...";
    } else {
      badgeText.textContent = "Ready";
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
          const engineId = resolvedEngineId();
          const fallbackBtn = $("#btn-engine-fallback");
          if (fallbackBtn) {
            fallbackBtn.hidden = !state.fallbackAvailable && engineId !== "fallback";
          }
          const fallback359Btn = $("#btn-engine-fallback-359");
          if (fallback359Btn) {
            fallback359Btn.hidden = !state.fallback359Available && engineId !== "fallback_359";
          }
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
    "engine_mode",
    "game_exe",
    "anr_dir",
    "fsr_dir",
    "dlss_dir",
    "xess_dir",
    "display_mode",
    "tearing",
    "vsync",
    "hdr",
    "hdr_peak_brightness",
    "hdr_black_level",
    "hdr_brightness",
    "hdr_paper_white",
    "gamma",
    "perf_alerts",
    "taa",
    "upscaler_sharpener",
    "motion_blur",
    "motion_blur_limit",
    "motion_blur_scale",
    "rain_fix",
    "submit_ahead",
    "defer_close",
    "release_held",
    "view_mirror",
    "scoped_barriers",
    "batch_detile",
    "residency_priority",
    "copy_slab_reuse",
    "lighting_split",
    "p11_split",
    "instance_list_guard",
    "async_close",
    "dedicated_present_queue",
    "cpu_cores",
    "audio_mmcss",
    "adaptive_mip_limits",
    "dstorage_workers",
    "dstorage_store_zlib",
    "reflex_mode",
    "sl_reflex_sleep",
    "reflex_cpu_sleep",
    "dlss_keep_sr",
    "dlss_int8_fg",
    "frame_catch_up",
    "pingpong_exchange",
    "ray_reconstruction_opt_out",
    "frame_warp_reach",
    "frame_warp_with_fg",
    "ultrawide",
    "perf_overlay",
    "perf_overlay_mode",
    "panel_scale",
    "panel_position",
    "menu_scale",
    "overlay_opacity",
    "overlay_theme",
    "hide_pipeline_banner",
    "game_language",
    "first_person",
    "first_person_fov",
    "depth_of_field",
    "vignette",
    "aim_vignette",
    "dark_edges",
    "heat_haze",
    "prepare_mode",
    "weather_fix",
    "gpu_crash_diagnostics",
    "disable_native_mods",
    "ds_input",
    "ds_triggers",
    "ds_trigger_strength",
    "ds_haptics",
    "ds_lightbar",
    "ultimate_edition",
    "bonus_content_pack",
    "skip_intro",
    "controls_mode",
    "left_stick_sensitivity",
    "left_stick_curve",
    "right_stick_sensitivity",
    "right_stick_curve",
    "extra_switches",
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
    $$('input[type="text"][data-field]').forEach((input) => {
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
    saveBtn.disabled = true;
    try {
      const res = await rpc("save_config", { config: state.config });
      state.config = res.config;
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
      saveBtn.disabled = false;
    }
  }

  async function refreshHealth() {
    const btn = $("#btn-recheck");
    btn.disabled = true;
    btn.textContent = "Checking...";
    try {
      const res = await rpc("check_health", { config: state.config });
      state.health = res.health || [];
      if (Array.isArray(res.pc_setup)) {
        state.pcSetup = res.pc_setup;
        renderPcSetup();
      }
      let engineAvailChanged = false;
      if (typeof res.fallback_available === "boolean") {
        state.fallbackAvailable = res.fallback_available;
        engineAvailChanged = true;
      }
      if (typeof res.fallback_359_available === "boolean") {
        state.fallback359Available = res.fallback_359_available;
        engineAvailChanged = true;
      }
      if (engineAvailChanged) {
        syncFormFromConfig();
      }
      renderHealth();
      showToast("Environment checks updated.", "ok");
    } catch (err) {
      showToast(err.message, "err");
    } finally {
      btn.disabled = false;
      btn.textContent = "Re-Check Files";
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
      // Fall through to safe state refresh below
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
        await refreshHealth();
      }
    } catch (err) {
      showToast(err.message, "err");
    }
  }

  function expandConsole(forceOpen = null) {
    const dock = $("#console-dock");
    const btn = $("#btn-toggle-console");
    const body = $("#console-body");
    const next = forceOpen === null ? dock.dataset.expanded !== "true" : Boolean(forceOpen);
    dock.dataset.expanded = next ? "true" : "false";
    btn.setAttribute("aria-expanded", next ? "true" : "false");
    if (body) body.hidden = !next;
  }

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

    $$(".filter-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.presetFilter = btn.dataset.filter;
        $$(".filter-btn").forEach((b) => b.setAttribute("aria-pressed", b === btn ? "true" : "false"));
        renderPresets();
      });
    });

    $$('[data-upscaler-picker="true"]').forEach((group) => {
      const btns = $$(".seg-btn", group);
      btns.forEach((btn, idx) => {
        btn.addEventListener("click", () => {
          if (btn.disabled || btn.dataset.locked === "true" || !state.config) return;
          const choice = btn.dataset.upscalerChoice;
          state.config.preset = "custom";
          if (choice === "off") {
            state.config.upscaler = "off";
          } else if (choice === "dlss") {
            state.config.upscaler = "dlss";
          } else if (choice === "xess") {
            state.config.upscaler = "xess";
          } else if (choice === "fsr3") {
            state.config.upscaler = "fsr";
            state.config.fsr_version = "3";
          } else {
            state.config.upscaler = "fsr";
            state.config.fsr_version = "4";
          }
          syncFormFromConfig();
          scheduleCommandRefresh();
        });
        btn.addEventListener("keydown", (e) => {
          if (e.key === "ArrowRight" || e.key === "ArrowDown") {
            e.preventDefault();
            const next = btns[(idx + 1) % btns.length];
            if (!next.disabled) {
              next.focus();
              next.click();
            }
          } else if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
            e.preventDefault();
            const prev = btns[(idx - 1 + btns.length) % btns.length];
            if (!prev.disabled) {
              prev.focus();
              prev.click();
            }
          }
        });
      });
    });

    $$(".seg-group[data-field]").forEach((group) => {
      const field = group.dataset.field;
      const isInt = group.dataset.type === "int";
      const btns = $$(".seg-btn", group);
      btns.forEach((btn, idx) => {
        btn.addEventListener("click", () => {
          if (btn.disabled || btn.dataset.locked === "true") return;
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
            if (!candidate.disabled && candidate.dataset.locked !== "true") {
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
        if (input.disabled || input.dataset.locked === "true") return;
        mutateConfig(input.dataset.field, input.checked);
      });
    });

    $$("select[data-field]").forEach((sel) => {
      sel.addEventListener("change", () => {
        mutateConfig(sel.dataset.field, sel.value);
      });
    });

    $$('input[type="text"][data-field]').forEach((input) => {
      input.addEventListener("input", () => {
        mutateConfig(input.dataset.field, input.value);
      });
    });

    const bindNumber = (inputId, rangeId, field, min, max) => {
      const num = $(inputId);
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
        if (clampEmpty) {
          num.value = String(clamped);
        }
        if (range) range.value = String(clamped);
        if (state.config[field] !== clamped) {
          mutateConfig(field, clamped);
        }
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
        mutateConfig("first_person_fov", String(Math.min(120, Math.max(70, Math.round(Number(fpFovRange.value))))));
      });
    }
    if (fpFovDefaultBtn) {
      fpFovDefaultBtn.addEventListener("click", () => {
        mutateConfig("first_person_fov", "default");
      });
    }

    $$(".chip-btn[data-fps]").forEach((btn) => {
      btn.addEventListener("click", () => {
        mutateConfig("fps_cap", Number(btn.dataset.fps));
      });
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
    const openSettingsBtn = $("#btn-open-settings");
    if (openSettingsBtn) {
      openSettingsBtn.addEventListener("click", () => selectTab("display", true));
    }
    $("#btn-save").addEventListener("click", saveConfig);
    $("#btn-recheck").addEventListener("click", refreshHealth);
    $("#health-summary-btn").addEventListener("click", () => selectTab("paths", true));
    $("#btn-fix-paths").addEventListener("click", () => selectTab("paths", true));
    $("#btn-open-logs").addEventListener("click", () => rpc("open_logs").catch((e) => showToast(e.message, "err")));
    $("#btn-open-saves").addEventListener("click", () => rpc("open_saves").catch((e) => showToast(e.message, "err")));

    $("#btn-copy-cmd").addEventListener("click", async () => {
      const text = $("#command-preview").textContent || "";
      try {
        await navigator.clipboard.writeText(text);
        showToast("Launch command copied.", "ok");
      } catch (_err) {
        showToast("Clipboard unavailable in this context.", "err");
      }
    });

    $("#btn-toggle-console").addEventListener("click", () => expandConsole());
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
        showToast("Clipboard unavailable in this context.", "err");
      }
    });

    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        saveConfig();
      } else if (e.key === "Escape") {
        if ($("#console-dock").dataset.expanded === "true") {
          expandConsole(false);
        }
      }
    });
  }

  async function init() {
    bindEvents();
    try {
      const data = await rpc("init");
      state.config = data.config;
      state.hardware = data.hardware || null;
      state.activeEngine = data.active_engine || null;
      state.fallbackAvailable = Boolean(data.fallback_available);
      state.fallback359Available = Boolean(data.fallback_359_available);
      state.savedSnapshot = JSON.stringify(data.config);
      state.presets = data.presets || [];
      state.health = data.health || [];
      state.vramFit = data.vram_fit || null;
      state.pcSetup = data.pc_setup || [];
      state.lastCrash = data.last_crash || null;
      state.commandPreview = data.command_preview || "";
      syncFormFromConfig();
      renderVramFit();
      renderCrashAdvisory();
      renderPcSetup();
      renderHealth();
      renderCommandPreview();
      setRunnerState(data.runner_state || "idle");
    } catch (err) {
      const summaryEl = $("#readout-summary");
      if (summaryEl) {
        summaryEl.hidden = false;
        summaryEl.textContent = "Failed to load PROJECT LEONI configuration.";
      }
      ["#play-hw-gpu", "#play-hw-cpu", "#play-hw-ram", "#play-hw-display"].forEach((sel) => {
        const el = $(sel);
        if (el) el.textContent = "Unavailable";
      });
      $("#preset-list").innerHTML = `<div class="state-placeholder">Error loading presets: ${err.message}</div>`;
      $("#health-table").innerHTML = `<div class="state-placeholder">Error verifying environment: ${err.message}</div>`;
      showToast(`Startup error: ${err.message}`, "err");
    }
  }

  document.addEventListener("DOMContentLoaded", init);
})();
