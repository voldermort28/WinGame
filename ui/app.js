// WinGame Main Frontend Coordinator — Native macOS WKWebView + Rust Core IPC
(() => {
  let state = null;
  let selectedCard = null; // { game, from, cardIndex }
  let showFreeCellPicker = false;
  let showSpiderMenu = false;
  let freecellDealDraft = "11982";
  let autoStepTimer = null;
  let lastClick = null;
  let activeDragCleanup = null;
  let pendingDropFallback = null;
  let suppressNextFlip = false;
  let stageInteractionConfig = null;
  let pendingDrop = null; // { targetPileJson, toFoundation, cards: [{ key, left, top, scale, tilt, srcLeft, srcTop }] }
  const prevCardLayout = { route: null, map: new Map(), faceDown: new Map(), faceUp: new Set(), movedCount: -1 };
  let prevSpiderSnap = null; // { completedCount, remainingDeals, moves, colLengths, cols }
  let prevKlondikeSnap = null; // { stockLen, wasteLen, moves }
  const pendingSpiderFoundations = new Set();
  const pendingDealIds = new Set();
  let activeOverlayCleanups = [];
  let activeDealCleanups = [];

  function cancelActiveDeals() {
    while (activeDealCleanups.length) {
      const fn = activeDealCleanups.pop();
      fn();
    }
    pendingDealIds.clear();
  }

  function cancelActiveCardOverlays() {
    cancelActiveDeals();
    while (activeOverlayCleanups.length) {
      const fn = activeOverlayCleanups.pop();
      fn();
    }
    pendingSpiderFoundations.clear();
  }

  // Global lightweight Windows 11 Fluent Reveal pointer spotlight
  document.addEventListener("pointermove", (e) => {
    const el = e.target.closest?.(".fluent-reveal");
    if (!el) return;
    const r = el.getBoundingClientRect();
    el.style.setProperty("--mx", `${(e.clientX - r.left).toFixed(1)}px`);
    el.style.setProperty("--my", `${(e.clientY - r.top).toFixed(1)}px`);
  }, { passive: true });

  function send(action) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(action));
    } else {
      handleMockAction(action);
    }
  }

  window.__WINGAME_RECEIVE__ = function (nextState) {
    const prevRoute = state?.route;
    state = nextState;
    if (prevRoute !== state.route) {
      selectedCard = null;
      showSpiderMenu = false;
      prevCardLayout.route = null;
      prevCardLayout.map.clear();
      prevCardLayout.faceDown.clear();
      prevCardLayout.faceUp.clear();
      pendingDrop = null;
      prevSpiderSnap = null;
      prevKlondikeSnap = null;
      cancelActiveCardOverlays();
      if (activeDragCleanup) activeDragCleanup();
      const cardsRoot = document.getElementById("view-cards");
      if (cardsRoot) cardsRoot.dataset.shellKey = "";
      WinCards.stopCascade();
    }
    if (state.celebrateGame) {
      WinCards.startCascade(state.settings.four_color_deck);
    }
    manageAutoTimers();
    renderAll();
  };

  window.__WINGAME_TICK__ = function (tick) {
    if (!state || !tick) return;
    if (tick.route === "minesweeper") {
      state.minesweeper.elapsed_secs = tick.elapsedSecs;
      WinMinesweeper.updateTimer(tick.elapsedSecs);
    } else if (tick.route === "klondike") {
      state.klondike.elapsed_secs = tick.elapsedSecs;
      const el = document.getElementById("hud-timer");
      if (el) el.textContent = fmtTime(tick.elapsedSecs);
    } else if (tick.route === "spider") {
      state.spider.elapsed_secs = tick.elapsedSecs;
      const el = document.getElementById("hud-timer");
      if (el) el.textContent = fmtTime(tick.elapsedSecs);
    } else if (tick.route === "freecell") {
      state.freecell.elapsed_secs = tick.elapsedSecs;
      const el = document.getElementById("hud-timer");
      if (el) el.textContent = fmtTime(tick.elapsedSecs);
    }
  };

  function manageAutoTimers() {
    if (autoStepTimer) {
      clearInterval(autoStepTimer);
      autoStepTimer = null;
    }
    if (state?.autoCompleteKlondike) {
      autoStepTimer = setInterval(() => send({ type: "klondikeAutoCompleteStep" }), 75);
    } else if (state?.autoDrainFreecell) {
      autoStepTimer = setInterval(() => send({ type: "freecellAutoDrainStep" }), 95);
    }
  }

  // 1-second game timer driven cleanly when active
  setInterval(() => {
    if (!state) return;
    if (["minesweeper", "klondike", "spider", "freecell"].includes(state.route)) {
      send({ type: "tickSecond" });
    }
  }, 1000);

  // ---- Global Shell Wiring ----
  document.getElementById("btn-toggle-sidebar").addEventListener("click", () => {
    document.getElementById("sidebar").classList.toggle("collapsed");
    setTimeout(() => {
      suppressNextFlip = true;
      if (state) renderActiveView();
    }, 230);
  });

  document.querySelectorAll(".nav-item[data-route]").forEach((btn) => {
    btn.addEventListener("click", () => send({ type: "navigate", route: btn.dataset.route }));
  });

  document.getElementById("btn-compact-mode").addEventListener("click", () => send({ type: "toggleCompactMode" }));
  document.getElementById("btn-quick-sound").addEventListener("click", () => send({ type: "toggleSound" }));
  document.getElementById("btn-quick-theme").addEventListener("click", () => send({ type: "toggleTheme" }));
  document.getElementById("infobar-close").addEventListener("click", () => send({ type: "dismissNotice" }));

  // Native macOS Window Dragging on top bar
  document.querySelectorAll("[data-drag-window]").forEach((el) => {
    el.addEventListener("mousedown", (e) => {
      if (e.button === 0 && !e.target.closest("button")) {
        send({ type: "dragWindow" });
      }
    });
  });

  // Re-layout responsive card tables & minesweeper cleanly on window resize
  let resizeTimer = null;
  window.addEventListener("resize", () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      suppressNextFlip = true;
      if (state) renderActiveView();
    }, 50);
  });

  // macOS Keyboard Shortcuts
  window.addEventListener("keydown", (e) => {
    if (!state) return;
    const tag = document.activeElement?.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA") return;

    if (e.metaKey || e.ctrlKey) {
      const k = e.key.toLowerCase();
      if (k === "z") {
        e.preventDefault();
        if (state.route === "klondike") send({ type: "klondikeUndo" });
        else if (state.route === "spider") send({ type: "spiderUndo" });
        else if (state.route === "freecell") send({ type: "freecellUndo" });
      } else if (k === "n") {
        e.preventDefault();
        if (state.route === "minesweeper") send({ type: "mineNew", difficulty: state.minesweeper.difficulty });
        else if (state.route === "klondike") send({ type: "klondikeNew", mode: state.klondike.draw_mode });
        else if (state.route === "spider") send({ type: "spiderNew", difficulty: state.spider.difficulty });
        else if (state.route === "freecell") send({ type: "freecellRandom" });
      } else if (k === "b") {
        if (["minesweeper", "klondike", "spider", "freecell"].includes(state.route)) {
          e.preventDefault();
          send({ type: "toggleCompactMode" });
        }
      } else if (e.key === ",") {
        e.preventDefault();
        send({ type: "navigate", route: "settings" });
      }
      return;
    }

    const k = e.key.toLowerCase();
    if (k === "h") {
      if (state.route === "klondike") send({ type: "klondikeHint" });
      else if (state.route === "spider") send({ type: "spiderHint" });
      else if (state.route === "freecell") send({ type: "freecellHint" });
    } else if (k === "f" && state.route === "minesweeper") {
      if (!WinMinesweeper.flagHovered(send)) send({ type: "mineToggleFlagMode" });
    } else if (e.code === "Space") {
      if (state.route === "minesweeper") {
        e.preventDefault();
        WinMinesweeper.flagHovered(send);
      } else if (state.route === "klondike") {
        e.preventDefault();
        send({ type: "klondikeDraw" });
      } else if (state.route === "spider") {
        e.preventDefault();
        send({ type: "spiderDeal" });
      }
    }
  });

  // ---- Utilities ----
  function fmtTime(secs) {
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }

  function fmtPlaytime(total) {
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    if (h > 0) return `${h}h ${m}m`;
    if (m > 0) return `${m}m ${total % 60}s`;
    return `${total}s`;
  }

  function getStats(gameKey) {
    return (state.stats.games && state.stats.games[gameKey]) || {
      played: 0, won: 0, current_streak: 0, best_streak: 0, best_time_secs: null, best_score: 0, total_playtime_secs: 0,
    };
  }

  function winRate(gs) {
    return gs.played ? Math.round((gs.won / gs.played) * 100) : 0;
  }

  function isDailyDone(gameKey) {
    const map = { Minesweeper: "minesweeper", Klondike: "klondike", Spider: "spider", FreeCell: "freecell" };
    return (state.stats.daily_completed || []).includes(`${state.today}:${map[gameKey]}`);
  }

  function routeTitle(route) {
    return {
      hub: "",
      minesweeper: "Minesweeper",
      klondike: "Solitaire (Klondike)",
      spider: "Spider Solitaire",
      freecell: "FreeCell",
      stats: "Statistics",
      settings: "Settings",
    }[route] || "";
  }

  // ---- Master Render ----
  function renderAll() {
    if (!state) return;
    const isDark = state.settings.theme === "Dark";
    const isGameRoute = ["minesweeper", "klondike", "spider", "freecell"].includes(state.route);
    const isClassicCompact = state.route === "minesweeper" && state.settings.minesweeper_theme === "ClassicGray";
    const isGameCompact = !isClassicCompact && isGameRoute && !!state.compactMode;
    const prevCompact = document.body.classList.contains("game-compact-mode");
    if (prevCompact !== isGameCompact) suppressNextFlip = true;
    document.body.classList.toggle("classic-mine-compact", isClassicCompact);
    document.body.classList.toggle("game-compact-mode", isGameCompact);
    document.querySelector(".content-stage")?.classList.toggle("opaque-game", isGameRoute);
    document.documentElement.dataset.theme = isDark ? "dark" : "light";
    document.documentElement.dataset.accent = state.settings.accent;
    document.documentElement.dataset.felt = state.settings.table_felt;
    const meta = document.querySelector('meta[name="color-scheme"]');
    if (meta) meta.content = isDark ? "dark" : "light";

    // Compact / Full UI toggle button in top bar for all modern games
    const compactBtn = document.getElementById("btn-compact-mode");
    if (compactBtn) {
      if (isGameRoute && !isClassicCompact) {
        compactBtn.classList.remove("hidden");
        compactBtn.classList.toggle("active", isGameCompact);
        compactBtn.title = isGameCompact
          ? "Hiện lại thanh bên WinGame (⌘B)"
          : "Thu gọn giao diện — ẩn sidebar (⌘B)";
        compactBtn.innerHTML = isGameCompact
          ? `<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2.5"/><line x1="9" y1="4" x2="9" y2="20"/><polyline points="13 9 16 12 13 15"/></svg><span>Full UI</span>`
          : `<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2.5"/><line x1="9" y1="4" x2="9" y2="20"/><polyline points="15 9 12 12 15 15"/></svg><span>Compact</span>`;
      } else {
        compactBtn.classList.add("hidden");
      }
    }

    // Sidebar active pill
    document.querySelectorAll(".nav-item[data-route]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.route === state.route);
    });
    document.getElementById("chrome-title").textContent = routeTitle(state.route);

    // Quick Sound & Theme Icons
    document.getElementById("btn-quick-sound").innerHTML = state.settings.sound_enabled
      ? `<svg viewBox="0 0 24 24"><polygon points="11 5 6 9 2.5 9 2.5 15 6 15 11 19 11 5"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/><path d="M18.8 5.8a9 9 0 0 1 0 12.4"/></svg>`
      : `<svg viewBox="0 0 24 24"><polygon points="11 5 6 9 2.5 9 2.5 15 6 15 11 19 11 5"/><line x1="22" y1="9" x2="16" y2="15"/><line x1="16" y1="9" x2="22" y2="15"/></svg>`;
    document.getElementById("btn-quick-theme").innerHTML = isDark
      ? `<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><line x1="12" y1="2.5" x2="12" y2="5"/><line x1="12" y1="19" x2="12" y2="21.5"/><line x1="2.5" y1="12" x2="5" y2="12"/><line x1="19" y1="12" x2="21.5" y2="12"/><line x1="5.3" y1="5.3" x2="7.1" y2="7.1"/><line x1="16.9" y1="16.9" x2="18.7" y2="18.7"/><line x1="18.7" y1="5.3" x2="16.9" y2="7.1"/><line x1="7.1" y1="16.9" x2="5.3" y2="18.7"/></svg>`
      : `<svg viewBox="0 0 24 24"><path d="M20.2 14.4A8.5 8.5 0 1 1 9.6 3.8a7 7 0 0 0 10.6 10.6z"/></svg>`;

    // InfoBar
    const bar = document.getElementById("infobar");
    if (state.notice) {
      bar.classList.remove("hidden");
      bar.classList.toggle("error", !!state.notice.isError);
      document.getElementById("infobar-text").textContent = state.notice.text;
    } else {
      bar.classList.add("hidden");
    }

    // Active section toggle
    const routeToSection = {
      hub: "view-hub",
      minesweeper: "view-minesweeper",
      klondike: "view-cards",
      spider: "view-cards",
      freecell: "view-cards",
      stats: "view-stats",
      settings: "view-settings",
    };
    const activeId = routeToSection[state.route] || "view-hub";
    document.querySelectorAll(".view").forEach((v) => v.classList.toggle("active", v.id === activeId));

    renderActiveView();
  }

  function renderActiveView() {
    if (!state) return;
    if (state.route === "hub") renderHub();
    else if (state.route === "minesweeper") WinMinesweeper.render(document.getElementById("view-minesweeper"), state, send);
    else if (state.route === "klondike") renderKlondike();
    else if (state.route === "spider") renderSpider();
    else if (state.route === "freecell") renderFreeCell();
    else if (state.route === "stats") renderStats();
    else if (state.route === "settings") renderSettings();
  }

  // ==========================================================================
  // HUB HOME (Matches demo_hub_win11_light_1796365520501.jpg!)
  // ==========================================================================
  function hubArtHtml(id) {
    if (id === "Minesweeper") {
      return `<div style="width:94px;height:94px;border-radius:12px;background:#23283B;padding:7px;display:grid;grid-template-columns:repeat(3,1fr);gap:3.5px;box-shadow:0 6px 16px rgba(15,23,42,0.20)">
        ${Array.from({ length: 9 }).map((_, idx) => {
          if (idx === 8) {
            return `<div style="border-radius:4px;background:#DCE2EC;display:grid;place-items:center">
              <svg viewBox="0 0 24 24" width="18" height="18" fill="#1E293B"><circle cx="12" cy="12" r="5.5"/><line x1="12" y1="2" x2="12" y2="22" stroke="#1E293B" stroke-width="2.2"/><line x1="2" y1="12" x2="22" y2="12" stroke="#1E293B" stroke-width="2.2"/><line x1="5" y1="5" x2="19" y2="19" stroke="#1E293B" stroke-width="2"/><line x1="19" y1="5" x2="5" y2="19" stroke="#1E293B" stroke-width="2"/><circle cx="10" cy="10" r="1.5" fill="#FFF"/></svg>
            </div>`;
          }
          const flag = idx === 2
            ? `<svg viewBox="0 0 24 24" width="17" height="17"><line x1="8" y1="4" x2="8" y2="20" stroke="#1E293B" stroke-width="2.3"/><rect x="5" y="18.5" width="9" height="2.4" rx="1" fill="#1E293B"/><polygon points="8,4 20,8.8 8,13.6" fill="#E11D2E"/></svg>`
            : "";
          return `<div class="mine-tile-modern" style="border-radius:4px;cursor:default">${flag}</div>`;
        }).join("")}
      </div>`;
    }
    if (id === "Klondike") {
      return `<div style="position:relative;width:110px;height:96px">
        <div class="playing-card hub-fan-card hub-fan-left" style="left:4px;top:12px;width:54px;height:75px;transform:rotate(-11deg)">${WinCards.cardFaceSvg({ suit: "Clubs", rank: 1 }, false)}</div>
        <div class="playing-card hub-fan-card hub-fan-mid" style="left:26px;top:8px;width:54px;height:75px;transform:rotate(-2deg)">${WinCards.cardFaceSvg({ suit: "Spades", rank: 1 }, false)}</div>
        <div class="playing-card hub-fan-card hub-fan-right" style="left:48px;top:14px;width:56px;height:78px;transform:rotate(9deg)">${WinCards.cardFaceSvg({ suit: "Hearts", rank: 13 }, false)}</div>
      </div>`;
    }
    if (id === "Spider") {
      return `<div style="position:relative;width:110px;height:96px">
        <div class="playing-card dimmed hub-fan-card hub-fan-left" style="left:6px;top:12px;width:54px;height:75px;transform:rotate(-10deg)">${WinCards.cardFaceSvg({ suit: "Spades", rank: 13 }, false)}</div>
        <div class="playing-card hub-fan-card hub-fan-mid" style="left:28px;top:8px;width:54px;height:75px;transform:rotate(-1deg)">${WinCards.cardFaceSvg({ suit: "Spades", rank: 12 }, false)}</div>
        <div class="playing-card hub-fan-card hub-fan-right" style="left:48px;top:14px;width:56px;height:78px;transform:rotate(8deg)">${WinCards.cardFaceSvg({ suit: "Spades", rank: 1 }, false)}</div>
      </div>`;
    }
    return `<div style="display:grid;grid-template-columns:repeat(4,24px);gap:4px">
      ${["Spades", "Clubs", "Hearts", "Diamonds"].map((s) =>
        `<div class="playing-card" style="position:static;width:24px;height:34px;border-radius:4px">${WinCards.cardFaceSvg({ suit: s, rank: 1 }, false)}</div>`
      ).join("")}
      <div class="playing-card" style="position:static;width:24px;height:34px;border-radius:4px">${WinCards.cardFaceSvg({ suit: "Hearts", rank: 13 }, false)}</div>
      <div class="playing-card" style="position:static;width:24px;height:34px;border-radius:4px">${WinCards.cardFaceSvg({ suit: "Diamonds", rank: 12 }, false)}</div>
      <div style="width:24px;height:34px;border-radius:4px;background:rgba(148,163,184,0.22);border:1px solid rgba(100,116,139,0.35)"></div>
      <div style="width:24px;height:34px;border-radius:4px;background:rgba(148,163,184,0.22);border:1px solid rgba(100,116,139,0.35)"></div>
    </div>`;
  }

  function renderHub() {
    const games = [
      { id: "Minesweeper", route: "minesweeper", title: "Minesweeper", desc: "Modern Win11 & Classic XP • 9×9 to Expert" },
      { id: "Klondike", route: "klondike", title: "Solitaire (Klondike)", desc: "Draw 1 & Draw 3 • Auto-Complete" },
      { id: "Spider", route: "spider", title: "Spider Solitaire", desc: "1, 2, or 4 Suits • Classic Rules" },
      { id: "FreeCell", route: "freecell", title: "FreeCell", desc: "Classic MS Deals #1–32000 • Supermove" },
    ];
    const shortNames = { Minesweeper: "Minesweeper", Klondike: "Solitaire", Spider: "Spider Solitaire", FreeCell: "FreeCell" };
    const contTarget = state.continueGame || state.stats.last_played;
    const ctaText = contTarget ? `Continue ${shortNames[contTarget]}` : "Play Solitaire";
    const dailyTarget = contTarget || "Klondike";

    const totalWins = Object.values(state.stats.games || {}).reduce((acc, g) => acc + (g.won || 0), 0);
    const bestStreak = Object.values(state.stats.games || {}).reduce((acc, g) => Math.max(acc, g.current_streak || 0), 0);
    const totalPlay = Object.values(state.stats.games || {}).reduce((acc, g) => acc + (g.total_playtime_secs || 0), 0);

    const el = document.getElementById("view-hub");
    el.innerHTML = `
      <div class="hub-scroll">
        <div class="hero-banner">
          <h1 class="hero-title">Welcome back to WinGame</h1>
          <p class="hero-subtitle">Continue your last game or play today's Daily Challenge</p>
          <div class="hero-actions">
            <button class="btn-accent" id="hub-continue">${ctaText}</button>
            <button class="btn-acrylic" id="hub-daily">Daily Challenge</button>
          </div>
        </div>

        <div class="hub-grid">
          ${games.map((g) => {
            const gs = getStats(g.id);
            const meta = gs.played > 0
              ? `Best: ${gs.best_time_secs != null ? fmtTime(gs.best_time_secs) : "--:--"}  •  ${winRate(gs)}% Win`
              : g.desc;
            const done = isDailyDone(g.id);
            return `<div class="game-card fluent-reveal">
              <div class="game-card-art">${hubArtHtml(g.id)}</div>
              <div class="game-card-info">
                <h2 class="game-card-title">${g.title}</h2>
                <div class="game-card-meta">${meta}</div>
                <div class="game-card-buttons">
                  <button class="btn-accent" data-play-route="${g.route}">Play</button>
                  <button class="btn-standard" data-daily-game="${g.id}">${done ? "Daily ✓" : "Daily"}</button>
                </div>
              </div>
            </div>`;
          }).join("")}
        </div>

        <h3 class="quick-stats-heading">Quick Stats</h3>
        <div class="quick-stats-row">
          <div class="stat-tile fluent-reveal">Games Won: <strong>${totalWins}</strong></div>
          <div class="stat-tile fluent-reveal">Current Streak: <strong>${bestStreak} Wins</strong></div>
          <div class="stat-tile fluent-reveal">Total Playtime: <strong>${fmtPlaytime(totalPlay)}</strong></div>
        </div>
      </div>`;

    el.querySelector("#hub-continue").addEventListener("click", () => send({ type: "continueLastGame" }));
    el.querySelector("#hub-daily").addEventListener("click", () => send({ type: "startDaily", game: dailyTarget }));
    el.querySelectorAll("[data-play-route]").forEach((b) =>
      b.addEventListener("click", () => send({ type: "navigate", route: b.dataset.playRoute }))
    );
    el.querySelectorAll("[data-daily-game]").forEach((b) =>
      b.addEventListener("click", () => send({ type: "startDaily", game: b.dataset.dailyGame }))
    );
  }

  // ==========================================================================
  // ZERO-BLINK 120FPS GPU CARD DRAG + UNIFIED MAGNETIC SNAP & FLIP FLIGHT
  // ==========================================================================
  function isRedSuit(suit) {
    return suit === "Hearts" || suit === "Diamonds";
  }

  // Independent per-column adaptive spacing: short columns stay airy & untouched,
  // while long columns smoothly compress so the bottom card NEVER clips or hits the dock!
  function computeColumnSteps(col, availH, idealUp, idealDown) {
    const n = col.length;
    if (n <= 1) return { upDy: idealUp, downDy: idealDown };
    let nDown = 0;
    let nUp = 0;
    for (let r = 0; r < n - 1; r++) {
      if (col[r].face_up === false) nDown++;
      else nUp++;
    }
    const maxSpan = Math.max(40, availH);
    if (nDown * idealDown + nUp * idealUp <= maxSpan) {
      return { upDy: idealUp, downDy: idealDown };
    }
    let downDy = nDown > 0 ? Math.min(idealDown, Math.max(5.5, idealDown * 0.58)) : 0;
    const rem = Math.max(0, maxSpan - nDown * downDy);
    let upDy = nUp > 0 ? Math.min(idealUp, rem / nUp) : idealUp;
    if (nDown > 0 && nUp > 0 && upDy < 13) {
      downDy = Math.max(3, Math.min(downDy, (maxSpan * 0.14) / nDown));
      upDy = Math.max(6, (maxSpan - nDown * downDy) / nUp);
    } else if (nUp === 0 && nDown > 0) {
      downDy = Math.max(3, maxSpan / nDown);
    }
    return { upDy, downDy };
  }

  function clearPendingDropLayer() {
    if (pendingDropFallback) {
      clearTimeout(pendingDropFallback);
      pendingDropFallback = null;
    }
    const dragLayer = document.getElementById("drag-layer");
    if (dragLayer) dragLayer.innerHTML = "";
    activeDragCleanup = null;
  }

  function cardPos(el) {
    return {
      left: parseFloat(el.style.left) || el.offsetLeft,
      top: parseFloat(el.style.top) || el.offsetTop,
    };
  }

  function snapshotCardsBeforeRender(route, movesCount) {
    const map = new Map();
    const faceDown = new Map();
    const faceUp = new Set();
    if (suppressNextFlip || prevCardLayout.route !== route || movesCount === 0) {
      prevCardLayout.map = map;
      prevCardLayout.faceDown = faceDown;
      prevCardLayout.faceUp = faceUp;
      prevCardLayout.movedCount = movesCount;
      return;
    }
    const stage = document.getElementById("card-stage");
    if (!stage) {
      prevCardLayout.map = map;
      prevCardLayout.faceDown = faceDown;
      prevCardLayout.faceUp = faceUp;
      prevCardLayout.movedCount = movesCount;
      return;
    }
    stage.querySelectorAll(".playing-card[data-ck]").forEach((el) => {
      const key = el.dataset.ck;
      faceUp.add(key);
      const { left, top } = cardPos(el);
      const pos = { left, top, pile: el.dataset.pile || "" };
      if (!map.has(key)) map.set(key, []);
      map.get(key).push(pos);
    });
    stage.querySelectorAll(".playing-card[data-fd]").forEach((el) => {
      faceDown.set(el.dataset.fd, cardPos(el));
    });
    prevCardLayout.map = map;
    prevCardLayout.faceDown = faceDown;
    prevCardLayout.faceUp = faceUp;
    prevCardLayout.movedCount = movesCount;
  }

  function runFlipFlight(stageEl, route, movesCount) {
    // Atomic single-frame handoff: remove frozen drag clone right after new cards are in DOM!
    clearPendingDropLayer();

    const drop = pendingDrop;
    pendingDrop = null;

    const hadPrev = prevCardLayout.route === route && !suppressNextFlip && (prevCardLayout.map.size > 0 || prevCardLayout.faceDown.size > 0 || !!drop);
    const sameDeal = hadPrev && movesCount > 0;
    prevCardLayout.route = route;
    suppressNextFlip = false;
    if (!hadPrev) {
      return;
    }

    const flyers = [];
    const reflowers = [];
    const newlyFlipped = [];
    const matchedEls = new Set();

    function consumeClosestOldPos(key, refLeft, refTop) {
      const list = prevCardLayout.map.get(key);
      if (!list || list.length === 0) return null;
      let bestIdx = 0;
      let bestDist = Infinity;
      for (let i = 0; i < list.length; i++) {
        const d = (list[i].left - refLeft) ** 2 + (list[i].top - refTop) ** 2;
        if (d < bestDist) {
          bestDist = d;
          bestIdx = i;
        }
      }
      return { pos: list.splice(bestIdx, 1)[0], distSq: bestDist };
    }

    // Pass 1: Exact handoff for manually dragged & released cards (works even with duplicate cards in Spider!)
    if (drop && drop.cards.length > 0) {
      const destEls = Array.from(stageEl.querySelectorAll(`.playing-card[data-pile='${drop.targetPileJson}']`))
        .sort((a, b) => Number(a.dataset.index) - Number(b.dataset.index));
      const n = drop.cards.length;
      if (destEls.length >= n) {
        const tail = destEls.slice(destEls.length - n);
        let allMatch = true;
        for (let i = 0; i < n; i++) {
          if (tail[i].dataset.ck !== drop.cards[i].key) {
            allMatch = false;
            break;
          }
        }
        if (allMatch) {
          for (let i = 0; i < n; i++) {
            const el = tail[i];
            const rel = drop.cards[i];
            matchedEls.add(el);
            consumeClosestOldPos(rel.key, rel.srcLeft, rel.srcTop);
            const cur = cardPos(el);
            const dx = rel.left - cur.left;
            const dy = rel.top - cur.top;
            flyers.push({
              el,
              dx,
              dy,
              scale: rel.scale || 1.036,
              tilt: rel.tilt || 0,
              duration: 170,
              origZ: el.style.zIndex,
              toFoundation: drop.toFoundation,
            });
          }
        }
      }
    }

    // Pass 2: Same-pile matching FIRST (stationary cards + smooth accordion column compress/expand reflow!)
    // Preserves natural z-index, zero scale wobble, zero shadow flash — includes face-down cards too!
    const stillUnmatched = [];
    stageEl.querySelectorAll(".playing-card[data-ck]").forEach((el) => {
      if (matchedEls.has(el)) return;
      const key = el.dataset.ck;
      const pile = el.dataset.pile || "";
      const list = prevCardLayout.map.get(key);
      if (list && list.length > 0) {
        const { left: newLeft, top: newTop } = cardPos(el);
        let hitIdx = -1;
        let hitDist = Infinity;
        for (let i = 0; i < list.length; i++) {
          if (list[i].pile !== pile) continue;
          const d = (list[i].left - newLeft) ** 2 + (list[i].top - newTop) ** 2;
          if (d < hitDist) {
            hitDist = d;
            hitIdx = i;
          }
        }
        if (hitIdx !== -1) {
          const oldPos = list.splice(hitIdx, 1)[0];
          const dx = oldPos.left - newLeft;
          const dy = oldPos.top - newTop;
          if (Math.abs(dx) >= 0.5 || Math.abs(dy) >= 0.5) {
            reflowers.push({ el, dx, dy });
          }
          return;
        }
      }
      stillUnmatched.push(el);
    });

    // Smoothly reflow face-down tableau cards in lockstep with face-up cards when a column compresses/expands!
    stageEl.querySelectorAll(".playing-card[data-fd]").forEach((el) => {
      const oldPos = prevCardLayout.faceDown.get(el.dataset.fd);
      if (!oldPos) return;
      const cur = cardPos(el);
      const dx = oldPos.left - cur.left;
      const dy = oldPos.top - cur.top;
      if (Math.abs(dx) >= 0.5 || Math.abs(dy) >= 0.5) {
        reflowers.push({ el, dx, dy });
      }
    });

    // Pass 3: Cross-pile moves (click-to-move, double-click, undo, draw, auto-foundation) + 3D flip reveals
    stillUnmatched.forEach((el) => {
      const key = el.dataset.ck;
      const { left: newLeft, top: newTop } = cardPos(el);
      const hit = consumeClosestOldPos(key, newLeft, newTop);
      if (hit) {
        const dx = hit.pos.left - newLeft;
        const dy = hit.pos.top - newTop;
        if (dx * dx + dy * dy > 4) {
          const pileStr = el.dataset.pile || "";
          flyers.push({
            el,
            dx,
            dy,
            scale: 1.022,
            tilt: 0,
            duration: 210,
            origZ: el.style.zIndex,
            toFoundation: pileStr.includes("Foundation"),
          });
        }
      } else if (sameDeal && prevCardLayout.faceUp.size > 0 && !prevCardLayout.faceUp.has(key)) {
        if (!el.dataset.dealId || !pendingDealIds.has(el.dataset.dealId)) {
          newlyFlipped.push(el);
        }
      }
    });

    newlyFlipped.forEach((el) => {
      el.classList.add("card-just-flipped");
      setTimeout(() => el.classList.remove("card-just-flipped"), 240);
    });

    if (!flyers.length && !reflowers.length) return;

    // SYNCHRONOUS single-tick FLIP invert for BOTH reflowers & flyers before ONE layout flush!
    reflowers.forEach(({ el, dx, dy }) => {
      el.style.transition = "none";
      el.style.transform = `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0)`;
    });
    flyers.forEach(({ el, dx, dy, scale, tilt }, idx) => {
      el.classList.add("card-gliding");
      el.style.transition = "none";
      el.style.transform = `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0) scale(${scale}) rotate(${tilt.toFixed(2)}deg)`;
      el.style.zIndex = String(1600 + idx);
    });
    void stageEl.offsetHeight; // commit exact initial inverted frame cleanly before starting transitions

    // Play silky accordion column reflow (zero scale puff, zero shadow pop, exact z-order preserved!)
    reflowers.forEach(({ el }) => {
      el.style.transition = "transform 195ms cubic-bezier(0.22, 1, 0.36, 1)";
      el.style.transform = "translate3d(0px, 0px, 0)";
      let done = false;
      const cleanup = () => {
        if (done) return;
        done = true;
        el.style.transition = "";
        el.style.transform = "";
      };
      el.addEventListener("transitionend", (ev) => {
        if (ev.propertyName === "transform") cleanup();
      });
      setTimeout(cleanup, 230);
    });

    // Play elevated cross-pile card flight
    flyers.forEach(({ el, duration, origZ, toFoundation }) => {
      el.style.transition = `transform ${duration}ms cubic-bezier(0.2, 0.96, 0.3, 1), box-shadow ${duration}ms cubic-bezier(0.2, 0.96, 0.3, 1)`;
      el.style.transform = "translate3d(0px, 0px, 0) scale(1) rotate(0deg)";
      el.classList.remove("card-gliding");
      let done = false;
      const cleanup = () => {
        if (done) return;
        done = true;
        el.style.transition = "";
        el.style.transform = "";
        el.style.zIndex = origZ;
        if (toFoundation) {
          el.classList.add("foundation-sparkle");
          setTimeout(() => el.classList.remove("foundation-sparkle"), 460);
        }
      };
      el.addEventListener("transitionend", (ev) => {
        if (ev.propertyName === "transform") cleanup();
      });
      setTimeout(cleanup, duration + 35);
    });
  }

  function bindStageInteractionsOnce(stageEl) {
    if (stageEl.dataset.bound === "1") return;
    stageEl.dataset.bound = "1";
    const dragLayer = document.getElementById("drag-layer");

    stageEl.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      const config = stageInteractionConfig;
      if (!config || activeDragCleanup) return;
      const cardEl = e.target.closest(".playing-card[data-movable='1']");
      if (!cardEl) return;
      selectedCard = null;
      config.onAutoMove(JSON.parse(cardEl.dataset.pile), Number(cardEl.dataset.index));
    });

    stageEl.addEventListener("pointerdown", (e) => {
      const config = stageInteractionConfig;
      if (!config || e.button !== 0 || activeDragCleanup) return;

      // Stock click
      const stockHit = e.target.closest("[data-stock='1']");
      if (stockHit) {
        selectedCard = null;
        config.onStockClick();
        return;
      }

      const cardEl = e.target.closest(".playing-card[data-pile]");
      const slotEl = e.target.closest(".card-slot[data-pile]");
      const hitPile = cardEl ? JSON.parse(cardEl.dataset.pile) : slotEl ? JSON.parse(slotEl.dataset.pile) : null;

      // Click-to-move if a card is already selected and destination is LEGAL
      if (selectedCard && hitPile && JSON.stringify(selectedCard.from) !== JSON.stringify(hitPile)) {
        if (config.canDrop(selectedCard.from, selectedCard.cardIndex, hitPile)) {
          const from = selectedCard.from;
          const idx = selectedCard.cardIndex;
          selectedCard = null;
          lastClick = null;
          config.tryMove(from, idx, hitPile);
          return;
        }
      }

      if (!cardEl || cardEl.dataset.movable !== "1") {
        if (selectedCard) {
          selectedCard = null;
          suppressNextFlip = true;
          renderActiveView();
        }
        return;
      }

      const fromPile = JSON.parse(cardEl.dataset.pile);
      const cardIndex = Number(cardEl.dataset.index);
      const stackEls = config.getStackElements(stageEl, fromPile, cardIndex);
      if (!stackEls.length) return;

      const firstRect = stackEls[0].getBoundingClientRect();
      const stackOffsets = stackEls.map((s) => s.getBoundingClientRect().top - firstRect.top);
      const startX = e.clientX;
      const startY = e.clientY;
      let dragging = false;
      let stackWrap = null;
      let liftWrap = null;
      let cloneEls = [];
      let hoveredTarget = null;
      let curDx = 0;
      let curDy = 0;
      let prevDx = 0;
      let smoothVx = 0;
      let curTilt = 0;
      let rafId = null;

      // Pre-cache ALL LEGAL drop targets ONCE at drag start (zero layout thrash during drag!)
      const fromKey = JSON.stringify(fromPile);
      const validTargets = [];
      stageEl.querySelectorAll("[data-drop-pile]").forEach((el) => {
        if (el.dataset.dropPile === fromKey) return;
        const pile = JSON.parse(el.dataset.dropPile);
        if (!config.canDrop(fromPile, cardIndex, pile)) return;
        const r = el.getBoundingClientRect();
        const isCard = el.classList.contains("playing-card");
        const isTableau = typeof pile === "number" || (pile && pile.Tableau !== undefined);
        const colDy = typeof config.cascadeDy === "function" ? config.cascadeDy(pile) : config.cascadeDy;
        const snapY = r.top + (isCard && isTableau ? colDy : 0);
        let topBound = r.top - 14;
        if (isCard && isTableau) {
          const slot = stageEl.querySelector(`.card-slot[data-pile='${el.dataset.dropPile}']`);
          if (slot) topBound = Math.min(topBound, slot.getBoundingClientRect().top - 8);
        }
        validTargets.push({
          el,
          pile,
          snapCx: r.left + r.width / 2,
          snapCy: snapY + r.height / 2,
          hit: { left: r.left - 16, top: topBound, right: r.right + 16, bottom: r.bottom + 32 },
        });
      });

      const magnetRadiusSq = (firstRect.width * 0.96) ** 2;

      function pickMagneticTarget(dx, dy) {
        const left = firstRect.left + dx;
        const top = firstRect.top + dy;
        const right = left + firstRect.width;
        const bottom = top + firstRect.height;
        const cx = left + firstRect.width / 2;
        const cy = top + firstRect.height / 2;

        let bestOverlap = null;
        let bestNear = null;

        for (let i = 0; i < validTargets.length; i++) {
          const t = validTargets[i];
          const x1 = Math.max(left, t.hit.left);
          const y1 = Math.max(top, t.hit.top);
          const x2 = Math.min(right, t.hit.right);
          const y2 = Math.min(bottom, t.hit.bottom);
          if (x2 > x1 && y2 > y1) {
            const area = (x2 - x1) * (y2 - y1);
            const dist = (cx - t.snapCx) ** 2 + (cy - t.snapCy) ** 2;
            const score = area - dist * 0.035;
            if (!bestOverlap || score > bestOverlap.score) {
              bestOverlap = { target: t, score };
            }
          } else {
            const distSq = (cx - t.snapCx) ** 2 + (cy - t.snapCy) ** 2;
            if (distSq <= magnetRadiusSq && (!bestNear || distSq < bestNear.distSq)) {
              bestNear = { target: t, distSq };
            }
          }
        }
        return bestOverlap ? bestOverlap.target : bestNear ? bestNear.target : null;
      }

      function paintDragFrame() {
        rafId = null;
        if (!stackWrap || !liftWrap) return;
        const vx = curDx - prevDx;
        prevDx = curDx;
        smoothVx = smoothVx * 0.72 + vx * 0.28;
        const targetTilt = Math.max(-3.8, Math.min(3.8, smoothVx * 0.24));
        curTilt = curTilt * 0.72 + targetTilt * 0.28;
        if (Math.abs(curTilt) < 0.04 && Math.abs(smoothVx) < 0.04) {
          curTilt = 0;
          smoothVx = 0;
        }
        stackWrap.style.transform = `translate3d(${curDx.toFixed(1)}px, ${curDy.toFixed(1)}px, 0) rotate(${curTilt.toFixed(2)}deg)`;

        const best = pickMagneticTarget(curDx, curDy);
        const nextEl = best ? best.el : null;
        if (hoveredTarget !== nextEl) {
          hoveredTarget?.classList.remove("drop-hover");
          hoveredTarget = nextEl;
          hoveredTarget?.classList.add("drop-hover");
        }
        // Keep smoothly leveling tilt back to 0deg when pointer pauses mid-drag
        if (Math.abs(curTilt) > 0.04 || Math.abs(smoothVx) > 0.05) {
          rafId = requestAnimationFrame(paintDragFrame);
        }
      }

      function clearDragNow() {
        if (rafId) {
          cancelAnimationFrame(rafId);
          rafId = null;
        }
        if (pendingDropFallback) {
          clearTimeout(pendingDropFallback);
          pendingDropFallback = null;
        }
        hoveredTarget?.classList.remove("drop-hover");
        hoveredTarget = null;
        dragLayer.innerHTML = "";
        stackEls.forEach((s) => s.classList.remove("dragging-source"));
        stackWrap = null;
        liftWrap = null;
        cloneEls = [];
        activeDragCleanup = null;
      }

      function onMove(ev) {
        const dx = ev.clientX - startX;
        const dy = ev.clientY - startY;
        if (!dragging && dx * dx + dy * dy > 9) {
          dragging = true;
          activeDragCleanup = clearDragNow;
          dragLayer.innerHTML = "";
          cloneEls = [];

          stackWrap = document.createElement("div");
          stackWrap.className = "drag-stack";
          stackWrap.style.left = `${firstRect.left}px`;
          stackWrap.style.top = `${firstRect.top}px`;
          stackWrap.style.width = `${firstRect.width}px`;
          stackWrap.style.height = `${firstRect.height}px`;
          stackWrap.style.transform = `translate3d(${dx.toFixed(1)}px, ${dy.toFixed(1)}px, 0) rotate(0deg)`;

          liftWrap = document.createElement("div");
          liftWrap.className = "drag-stack-lift";

          stackEls.forEach((src, i) => {
            const clone = src.cloneNode(true);
            clone.classList.remove("selected", "hint-pulse", "drop-hover", "card-gliding");
            clone.style.position = "absolute";
            clone.style.left = "0px";
            clone.style.top = `${stackOffsets[i]}px`;
            clone.style.width = `${firstRect.width}px`;
            clone.style.height = `${firstRect.height}px`;
            clone.style.transform = "";
            clone.style.transition = "";
            liftWrap.appendChild(clone);
            cloneEls.push(clone);
            src.classList.add("dragging-source");
          });
          stackWrap.appendChild(liftWrap);
          dragLayer.appendChild(stackWrap);

          // Trigger smooth velvet lift & shadow bloom ONCE on next frame (zero jitter during drag!)
          requestAnimationFrame(() => liftWrap && liftWrap.classList.add("lifted"));
          prevDx = dx;
        }
        if (dragging) {
          curDx = dx;
          curDy = dy;
          if (!rafId) rafId = requestAnimationFrame(paintDragFrame);
        }
      }

      function onUp(ev) {
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
        window.removeEventListener("pointercancel", onUp);
        if (rafId) {
          cancelAnimationFrame(rafId);
          rafId = null;
        }

        if (dragging && stackWrap && liftWrap) {
          curDx = ev.clientX - startX;
          curDy = ev.clientY - startY;
          stackWrap.style.transform = `translate3d(${curDx.toFixed(1)}px, ${curDy.toFixed(1)}px, 0) rotate(${curTilt.toFixed(2)}deg)`;
          hoveredTarget?.classList.remove("drop-hover");
          hoveredTarget = null;
          selectedCard = null;
          lastClick = null;

          const best = pickMagneticTarget(curDx, curDy);
          if (best) {
            // ZERO-BLINK UNIFIED HANDOFF (0.0px sub-pixel continuous curve for single & multi-card stacks!)
            const stageRect = stageEl.getBoundingClientRect();
            const isToFoundation = !!(best.pile && best.pile.Foundation !== undefined);
            const cards = [];
            stackEls.forEach((s, i) => {
              if (!s.dataset.ck) return;
              const cloneRect = cloneEls[i] ? cloneEls[i].getBoundingClientRect() : null;
              const left = cloneRect
                ? (cloneRect.left + cloneRect.width / 2) - stageRect.left - firstRect.width / 2
                : firstRect.left + curDx - stageRect.left;
              const top = cloneRect
                ? (cloneRect.top + cloneRect.height / 2) - stageRect.top - firstRect.height / 2
                : firstRect.top + curDy + stackOffsets[i] - stageRect.top;
              cards.push({
                key: s.dataset.ck,
                left,
                top,
                scale: 1.036,
                tilt: curTilt,
                srcLeft: s.offsetLeft,
                srcTop: s.offsetTop,
              });
            });
            pendingDrop = {
              targetPileJson: JSON.stringify(best.pile),
              toFoundation: isToFoundation,
              cards,
            };
            pendingDropFallback = setTimeout(clearDragNow, 260);
            config.tryMove(fromPile, cardIndex, best.pile);
          } else {
            // Smooth elastic spring-back right to origin (scale, rotation & shadow lower together!)
            const wrap = stackWrap;
            liftWrap.classList.remove("lifted");
            wrap.classList.add("returning");
            wrap.style.transform = "translate3d(0px, 0px, 0) rotate(0deg)";
            let settled = false;
            const finishReturn = () => {
              if (settled) return;
              settled = true;
              clearDragNow();
            };
            wrap.addEventListener("transitionend", (tr) => {
              if (tr.propertyName === "transform") finishReturn();
            });
            setTimeout(finishReturn, 220);
          }
          return;
        }

        // Short click -> double-click auto-move or select toggle
        const now = performance.now();
        const isDouble = lastClick &&
          JSON.stringify(lastClick.from) === JSON.stringify(fromPile) &&
          lastClick.cardIndex === cardIndex &&
          now - lastClick.time < 420;
        if (isDouble) {
          lastClick = null;
          selectedCard = null;
          config.onAutoMove(fromPile, cardIndex);
          return;
        }
        lastClick = { from: fromPile, cardIndex, time: now };
        if (selectedCard && JSON.stringify(selectedCard.from) === JSON.stringify(fromPile) && selectedCard.cardIndex === cardIndex) {
          selectedCard = null;
        } else {
          selectedCard = { from: fromPile, cardIndex };
        }
        suppressNextFlip = true;
        renderActiveView();
      }

      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
      window.addEventListener("pointercancel", onUp);
    });
  }

  const ICON_CARDS = `<svg viewBox="0 0 24 24"><rect x="7" y="4" width="11" height="15" rx="2"/><path d="M5 8v10a2 2 0 0 0 2 2h8"/></svg>`;
  const ICON_DEAL = `<svg viewBox="0 0 24 24"><path d="M14 3h7v7"/><path d="M10 14L21 3"/><path d="M21 14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5"/></svg>`;
  const ICON_UNDO = `<svg viewBox="0 0 24 24"><path d="M9 14L4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/></svg>`;
  const ICON_HINT = `<svg viewBox="0 0 24 24"><path d="M9 18h6"/><path d="M10 21h4"/><path d="M12 2.5a6.5 6.5 0 0 0-3.8 11.8c.5.4.8 1 .8 1.7h6c0-.7.3-1.3.8-1.7A6.5 6.5 0 0 0 12 2.5z"/></svg>`;
  const ICON_HINT_RAYS = `<svg viewBox="0 0 24 24"><path d="M9.5 18h5"/><path d="M10.5 21h3"/><path d="M12 6a4.5 4.5 0 0 0-2.7 8.1c.4.3.7.8.7 1.4h4c0-.6.3-1.1.7-1.4A4.5 4.5 0 0 0 12 6z"/><line x1="12" y1="2" x2="12" y2="3.5"/><line x1="5.2" y1="5.2" x2="6.4" y2="6.4"/><line x1="18.8" y1="5.2" x2="17.6" y2="6.4"/><line x1="3.5" y1="11" x2="5" y2="11"/><line x1="19" y1="11" x2="20.5" y2="11"/></svg>`;

  // ==========================================================================
  // 120FPS GPU COREANIMATION WAAPI PARABOLIC ARC BUILDER (ZERO JS FRAMES DURING FLIGHT!)
  // ==========================================================================
  function buildArcKeyframes({ x0, y0, cx, cy, tx, ty, peakScale, peakTiltDeg, steps = 14, withOpacity = false }) {
    const frames = [];
    for (let s = 0; s <= steps; s++) {
      const u = s / steps;
      const smooth = u * u * (3 - 2 * u);
      const easeOut = 1 - (1 - u) ** 2.6;
      const t = 0.35 * smooth + 0.65 * easeOut;
      const inv = 1 - t;
      const x = inv * inv * x0 + 2 * inv * t * cx + t * t * tx;
      const y = inv * inv * y0 + 2 * inv * t * cy + t * t * ty;
      const arc = Math.sin(Math.PI * u);
      const scale = 1 + peakScale * arc;
      const rot = peakTiltDeg * arc;
      const kf = {
        offset: u,
        transform: `translate3d(${x.toFixed(1)}px, ${y.toFixed(1)}px, 0) scale(${scale.toFixed(3)}) rotate(${rot.toFixed(2)}deg)`,
      };
      if (withOpacity) kf.opacity = 1;
      frames.push(kf);
    }
    return frames;
  }

  // ==========================================================================
  // 120FPS GPU 3D PARABOLIC CARD DEALING ANIMATION (Spider 10-Card Deal & Klondike Stock Draw/Recycle!)
  // ==========================================================================
  function launchCardDeal3D({
    cards,
    cardW,
    cardH,
    backStyle,
    four,
    staggerMs = 34,
    flightDurMs = 285,
    flipToFace = true,
  }) {
    if (!cards || !cards.length) return;
    const layer = document.createElement("div");
    layer.className = "spider-sweep-layer";
    document.body.appendChild(layer);

    let finished = false;
    let startRaf = null;
    let safetyTimer = null;
    const runningAnims = [];
    const backMarkup = WinCards.cardBackSvg(backStyle);

    const items = cards.map((c, idx) => {
      const wrap = document.createElement("div");
      wrap.className = "deal-card-3d";
      wrap.style.width = `${cardW}px`;
      wrap.style.height = `${cardH}px`;
      wrap.style.zIndex = String(100 + idx);
      wrap.style.opacity = "0";
      wrap.style.transform = `translate3d(${c.x0.toFixed(1)}px, ${c.y0.toFixed(1)}px, 0)`;

      const inner = document.createElement("div");
      inner.className = "deal-card-inner";
      inner.style.transform = flipToFace ? "rotateY(180deg)" : "rotateY(0deg)";

      const front = document.createElement("div");
      front.className = "deal-face deal-face-front";
      if (flipToFace) {
        const realCard = c.dealId ? document.querySelector(`.playing-card[data-deal-id='${c.dealId}']`) : null;
        if (realCard && realCard.firstElementChild) {
          front.appendChild(realCard.firstElementChild.cloneNode(true));
        } else {
          front.innerHTML = WinCards.cardFaceSvg(c.card, four);
        }
      } else {
        front.innerHTML = backMarkup;
      }

      const back = document.createElement("div");
      back.className = "deal-face deal-face-back";
      back.innerHTML = backMarkup;

      inner.appendChild(front);
      inner.appendChild(back);
      wrap.appendChild(inner);
      layer.appendChild(wrap);

      const dir = c.tx >= c.x0 ? 1 : -1;
      const arcLift = c.arcLift ?? (48 + Math.min(46, Math.abs(c.tx - c.x0) * 0.065));
      const arcFrames = buildArcKeyframes({
        x0: c.x0,
        y0: c.y0,
        cx: (c.x0 + c.tx) * 0.5,
        cy: Math.min(c.y0, c.ty) - arcLift,
        tx: c.tx,
        ty: c.ty,
        peakScale: 0.065,
        peakTiltDeg: dir * 7.2,
        steps: 14,
        withOpacity: true,
      });
      return { wrap, inner, dealId: c.dealId || null, idx, arcFrames };
    });

    const revealRealCard = (dealId) => {
      if (!dealId) return;
      pendingDealIds.delete(dealId);
      const realEl = document.querySelector(`.playing-card[data-deal-id='${dealId}']`);
      if (realEl) realEl.style.opacity = "1";
    };

    const cleanup = () => {
      if (finished) return;
      finished = true;
      if (startRaf) cancelAnimationFrame(startRaf);
      if (safetyTimer) clearTimeout(safetyTimer);
      runningAnims.forEach((a) => { try { a.cancel(); } catch (_) {} });
      items.forEach((it) => revealRealCard(it.dealId));
      layer.remove();
      activeDealCleanups = activeDealCleanups.filter((fn) => fn !== cleanup);
    };
    activeDealCleanups.push(cleanup);

    // Launch all hardware CoreAnimation GPU timelines on Frame 1 (after stage DOM paint commits cleanly!)
    startRaf = requestAnimationFrame(() => {
      startRaf = null;
      if (finished) return;
      let remaining = items.length;
      const flipDur = Math.round(flightDurMs * 0.78);
      items.forEach((it) => {
        const delay = it.idx * staggerMs;
        const arcAnim = it.wrap.animate(it.arcFrames, {
          duration: flightDurMs,
          delay,
          easing: "linear",
          fill: "forwards",
        });
        runningAnims.push(arcAnim);
        if (flipToFace) {
          const flipAnim = it.inner.animate(
            [{ transform: "rotateY(180deg)" }, { transform: "rotateY(0deg)" }],
            {
              duration: flipDur,
              delay: delay + 20,
              easing: "cubic-bezier(0.24, 0.88, 0.32, 1)",
              fill: "forwards",
            }
          );
          runningAnims.push(flipAnim);
        }
        arcAnim.onfinish = () => {
          if (finished) return;
          revealRealCard(it.dealId);
          it.wrap.remove();
          remaining -= 1;
          if (remaining <= 0) cleanup();
        };
      });
      safetyTimer = setTimeout(cleanup, (items.length - 1) * staggerMs + flightDurMs + 240);
    });
  }

  // ==========================================================================
  // 1. KLONDIKE SOLITAIRE (Exact Match to Klondike Demo!)
  // ==========================================================================
  function renderKlondike() {
    const g = state.klondike;
    const klBefore = prevKlondikeSnap;
    if (g.moves === 0) cancelActiveCardOverlays();
    snapshotCardsBeforeRender("klondike", g.moves);
    const four = state.settings.four_color_deck;
    const back = state.settings.card_back;
    const root = document.getElementById("view-cards");
    const shellKey = `klondike_${g.won ? 1 : 0}_${g.canAutoComplete ? 1 : 0}`;

    if (root.dataset.shellKey !== shellKey) {
      root.dataset.shellKey = shellKey;
      root.innerHTML = `
        <div class="card-game-shell">
          <div class="felt-top-hud" style="display:flex;justify-content:space-between;align-items:center">
            <div class="felt-pill-group">
              <button class="felt-pill-seg ${g.draw_mode === "DrawOne" ? "active" : ""}" id="k-draw1">Draw 1</button>
              <span class="felt-pill-sep">|</span>
              <button class="felt-pill-seg ${g.draw_mode === "DrawThree" ? "active" : ""}" id="k-draw3">Draw 3</button>
            </div>
            <div class="felt-metrics" style="gap:54px">
              <div class="felt-metric"><span>SCORE</span><strong id="hud-score">${g.score}</strong></div>
              <div class="felt-metric"><span>TIME</span><strong id="hud-timer">${fmtTime(g.elapsed_secs)}</strong></div>
            </div>
            <div class="felt-metric"><span>MOVES</span><strong id="hud-moves">${g.moves}</strong></div>
          </div>
          <div class="felt-stage" id="card-stage"></div>
          <div class="felt-floating-bottom">
            <div class="card-bottom-dock">
              <button class="dock-btn" id="k-new">${ICON_CARDS}<span>New Game</span></button>
              <button class="dock-btn" id="k-undo" ${!g.canUndo ? "disabled" : ""}>${ICON_UNDO}<span>Undo</span></button>
              <button class="dock-btn" id="k-hint">${ICON_HINT}<span>Hint</span></button>
              ${g.canAutoComplete ? `<button class="dock-btn autocomplete" id="k-auto">Auto-Complete</button>` : ""}
            </div>
          </div>
          ${g.won ? `<div class="win-modal"><div class="win-card">
            <h2>Solitaire Complete!</h2>
            <p>Score ${g.score}  •  Time ${fmtTime(g.elapsed_secs)}  •  ${g.moves} Moves</p>
            <button class="btn-accent" id="k-win-new">Play New Deal</button>
          </div></div>` : ""}
        </div>`;

      root.querySelector("#k-draw1").onclick = () => send({ type: "klondikeNew", mode: "DrawOne" });
      root.querySelector("#k-draw3").onclick = () => send({ type: "klondikeNew", mode: "DrawThree" });
      root.querySelector("#k-new").onclick = () => send({ type: "klondikeNew", mode: state.klondike.draw_mode });
      root.querySelector("#k-undo").onclick = () => send({ type: "klondikeUndo" });
      root.querySelector("#k-hint").onclick = () => send({ type: "klondikeHint" });
      root.querySelector("#k-auto")?.addEventListener("click", () => send({ type: "klondikeAutoCompleteStart" }));
      root.querySelector("#k-win-new")?.addEventListener("click", () => send({ type: "klondikeNew", mode: state.klondike.draw_mode }));
    } else {
      root.querySelector("#k-draw1")?.classList.toggle("active", g.draw_mode === "DrawOne");
      root.querySelector("#k-draw3")?.classList.toggle("active", g.draw_mode === "DrawThree");
      const scoreEl = root.querySelector("#hud-score");
      const timerEl = root.querySelector("#hud-timer");
      const movesEl = root.querySelector("#hud-moves");
      const undoBtn = root.querySelector("#k-undo");
      if (scoreEl) scoreEl.textContent = String(g.score);
      if (timerEl) timerEl.textContent = fmtTime(g.elapsed_secs);
      if (movesEl) movesEl.textContent = String(g.moves);
      if (undoBtn) undoBtn.disabled = !g.canUndo;
    }

    const stage = root.querySelector("#card-stage");
    const rect = stage.getBoundingClientRect();
    const W = rect.width || 1000;
    const H = rect.height || 660;
    const padX = Math.max(18, Math.min(30, W * 0.026));
    const gap = Math.max(12, Math.min(20, W * 0.017));
    const cardW = Math.max(72, Math.min(126, (W - padX * 2 - gap * 6) / 7));
    const cardH = Math.round(cardW * 1.40);
    const startX = (W - (cardW * 7 + gap * 6)) / 2;
    const colX = Array.from({ length: 7 }, (_, i) => startX + i * (cardW + gap));
    const topY = 8;
    const tabY = topY + cardH + 20;

    const availH = Math.max(110, H - tabY - cardH - 64);
    const idealUpDy = Math.min(44, cardH * 0.285);
    const idealDownDy = Math.min(13, idealUpDy * 0.36);
    const colSteps = g.tableau.map((col) => computeColumnSteps(col, availH, idealUpDy, idealDownDy));

    const hint = g.hint;
    const samePile = (a, b) => JSON.stringify(a) === JSON.stringify(b);
    const stageRect = stage.getBoundingClientRect();
    let html = "";

    // Detect Klondike Stock draw (Draw 1 / Draw 3) or Waste-to-Stock recycle for 3D dealing!
    const klDrawnIndices = new Set();
    let klDealCards = [];
    let klRecycleAnim = false;
    let pulseStock = false;
    if (klBefore && !suppressNextFlip && g.moves > 0) {
      const stockDelta = klBefore.stockLen - g.stock.length;
      const wasteDelta = g.waste.length - klBefore.wasteLen;
      if (stockDelta > 0 && wasteDelta > 0 && wasteDelta <= 3) {
        cancelActiveDeals();
        pulseStock = true;
        const visible = g.draw_mode === "DrawThree" ? Math.min(3, g.waste.length) : 1;
        const start = g.waste.length - visible;
        const fanDx = Math.max(18, Math.min(27, cardW * 0.215));
        const drawnStart = Math.max(start, g.waste.length - wasteDelta);
        for (let idx = drawnStart; idx < g.waste.length; idx++) {
          const s = idx - start;
          const dealId = `kl_w_${idx}_${g.moves}`;
          klDrawnIndices.add(idx);
          pendingDealIds.add(dealId);
          klDealCards.push({
            dealId,
            card: g.waste[idx],
            x0: stageRect.left + colX[0],
            y0: stageRect.top + topY,
            tx: stageRect.left + colX[1] + s * fanDx,
            ty: stageRect.top + topY,
            arcLift: 46,
          });
        }
      } else if (g.stock.length > klBefore.stockLen && g.waste.length === 0 && klBefore.wasteLen > 0) {
        cancelActiveDeals();
        pulseStock = true;
        klRecycleAnim = true;
      }
    }

    // Stock
    const stockHint = hint && samePile(hint.from, "Stock");
    if (g.stock.length === 0) {
      html += `<div class="card-slot ${stockHint ? "hint-target" : ""}" data-stock="1" style="left:${colX[0]}px;top:${topY}px;width:${cardW}px;height:${cardH}px;cursor:pointer">${WinCards.slotMarkSvg("Recycle")}</div>`;
    } else {
      html += `<div class="playing-card face-down stock-clickable ${stockHint ? "hint-pulse" : ""} ${pulseStock ? "stock-deal-pulse" : ""}" data-stock="1" style="left:${colX[0]}px;top:${topY}px;width:${cardW}px;height:${cardH}px;z-index:5">${WinCards.cardBackSvg(back)}</div>`;
    }

    // Waste (snugly fanned up to 3 in DrawThree — matches Klondike demo!)
    if (g.waste.length > 0) {
      const visible = g.draw_mode === "DrawThree" ? Math.min(3, g.waste.length) : 1;
      const start = g.waste.length - visible;
      const fanDx = Math.max(18, Math.min(27, cardW * 0.215));
      for (let s = 0; s < visible; s++) {
        const idx = start + s;
        const isTop = idx === g.waste.length - 1;
        const sel = isTop && selectedCard && samePile(selectedCard.from, "Waste");
        const hinted = isTop && hint && samePile(hint.from, "Waste");
        const dealId = klDrawnIndices.has(idx) ? `kl_w_${idx}_${g.moves}` : "";
        html += `<div class="playing-card ${sel ? "selected" : ""} ${hinted ? "hint-pulse" : ""}"
          data-ck="${g.waste[idx].suit}_${g.waste[idx].rank}"
          ${dealId ? `data-deal-id="${dealId}"` : ""}
          data-pile='"Waste"' data-index="${idx}" data-movable="${isTop ? 1 : 0}"
          style="left:${colX[1] + s * fanDx}px;top:${topY}px;width:${cardW}px;height:${cardH}px;z-index:${10 + s};${dealId ? "opacity:0" : ""}">
          ${WinCards.cardFaceSvg(g.waste[idx], four)}
        </div>`;
      }
    }

    // 4 Foundations
    const emblems = ["Spades", "Hearts", "Diamonds", "Clubs"];
    for (let f = 0; f < 4; f++) {
      const pile = { Foundation: f };
      const pileJson = JSON.stringify(pile);
      const hintDst = hint && samePile(hint.to, pile);
      const isEmpty = g.foundations[f].length === 0;
      html += `<div class="card-slot ${hintDst && isEmpty ? "hint-target" : ""}" data-pile='${pileJson}' ${isEmpty ? `data-drop-pile='${pileJson}'` : ""} style="left:${colX[3 + f]}px;top:${topY}px;width:${cardW}px;height:${cardH}px">${WinCards.slotMarkSvg("Suit", emblems[f])}</div>`;
      if (!isEmpty) {
        const idx = g.foundations[f].length - 1;
        const top = g.foundations[f][idx];
        const sel = selectedCard && samePile(selectedCard.from, pile);
        html += `<div class="playing-card ${sel ? "selected" : ""} ${hintDst ? "hint-pulse" : ""}"
          data-ck="${top.suit}_${top.rank}"
          data-pile='${pileJson}' data-drop-pile='${pileJson}' data-index="${idx}" data-movable="1"
          style="left:${colX[3 + f]}px;top:${topY}px;width:${cardW}px;height:${cardH}px;z-index:12">
          ${WinCards.cardFaceSvg(top, four)}
        </div>`;
      }
    }

    // 7 Tableau Columns (independent per-column compression — zero dock overlap!)
    for (let t = 0; t < 7; t++) {
      const pile = { Tableau: t };
      const pileJson = JSON.stringify(pile);
      const col = g.tableau[t];
      const { upDy, downDy } = colSteps[t];
      const hintDst = hint && samePile(hint.to, pile);
      html += `<div class="card-slot ${hintDst && col.length === 0 ? "hint-target" : ""}" data-pile='${pileJson}' ${col.length === 0 ? `data-drop-pile='${pileJson}'` : ""} style="left:${colX[t]}px;top:${tabY}px;width:${cardW}px;height:${cardH}px"></div>`;
      let y = tabY;
      for (let r = 0; r < col.length; r++) {
        const card = col[r];
        const isLast = r === col.length - 1;
        const sel = selectedCard && samePile(selectedCard.from, pile) && r >= selectedCard.cardIndex;
        const isHintSrc = hint && samePile(hint.from, pile) && r >= hint.card_index;
        const isHintTop = hintDst && isLast;
        html += `<div class="playing-card ${card.face_up ? "" : "face-down"} ${sel ? "selected" : ""} ${isHintSrc || isHintTop ? "hint-pulse" : ""}"
          ${card.face_up ? `data-ck="${card.suit}_${card.rank}"` : `data-fd='${pileJson}:${r}'`}
          data-pile='${pileJson}' ${isLast ? `data-drop-pile='${pileJson}'` : ""} data-index="${r}" data-movable="${card.face_up ? 1 : 0}"
          style="left:${colX[t]}px;top:${y.toFixed(1)}px;width:${cardW}px;height:${cardH}px;z-index:${20 + r}">
          ${card.face_up ? WinCards.cardFaceSvg(card, four) : WinCards.cardBackSvg(back)}
        </div>`;
        y += card.face_up ? upDy : downDy;
      }
    }

    stage.innerHTML = html;
    runFlipFlight(stage, "klondike", g.moves);
    if (klDealCards.length) {
      launchCardDeal3D({
        cards: klDealCards,
        cardW,
        cardH,
        backStyle: back,
        four,
        staggerMs: 48,
        flightDurMs: 245,
        flipToFace: true,
      });
    } else if (klRecycleAnim) {
      const recycleCards = [0, 1, 2].map((i) => ({
        x0: stageRect.left + colX[1] + i * 10,
        y0: stageRect.top + topY,
        tx: stageRect.left + colX[0],
        ty: stageRect.top + topY,
        arcLift: 38,
      }));
      launchCardDeal3D({
        cards: recycleCards,
        cardW,
        cardH,
        backStyle: back,
        four,
        staggerMs: 28,
        flightDurMs: 215,
        flipToFace: false,
      });
    }
    prevKlondikeSnap = { stockLen: g.stock.length, wasteLen: g.waste.length, moves: g.moves };

    function canKlondikeDrop(from, idx, to) {
      if (samePile(from, to) || g.won) return false;
      let cards = [];
      if (from === "Waste") {
        if (!g.waste.length) return false;
        cards = [g.waste[g.waste.length - 1]];
      } else if (from.Foundation !== undefined) {
        const f = g.foundations[from.Foundation];
        if (!f || !f.length) return false;
        cards = [f[f.length - 1]];
      } else if (from.Tableau !== undefined) {
        const col = g.tableau[from.Tableau];
        if (!col || idx >= col.length || !col[idx].face_up) return false;
        cards = col.slice(idx);
      } else {
        return false;
      }
      const lead = cards[0];
      if (to.Foundation !== undefined) {
        if (cards.length !== 1) return false;
        const f = g.foundations[to.Foundation];
        if (!f.length) return lead.rank === 1;
        const top = f[f.length - 1];
        return top.suit === lead.suit && lead.rank === top.rank + 1;
      }
      if (to.Tableau !== undefined) {
        const col = g.tableau[to.Tableau];
        if (!col.length) return lead.rank === 13;
        const top = col[col.length - 1];
        return top.face_up && isRedSuit(top.suit) !== isRedSuit(lead.suit) && top.rank === lead.rank + 1;
      }
      return false;
    }

    stageInteractionConfig = {
      cascadeDy: (pile) => (pile && pile.Tableau !== undefined ? colSteps[pile.Tableau].upDy : idealUpDy),
      canDrop: canKlondikeDrop,
      onStockClick: () => send({ type: "klondikeDraw" }),
      onAutoMove: (from, cardIndex) => send({ type: "klondikeAutoMove", from, cardIndex }),
      tryMove: (from, cardIndex, to) => {
        send({ type: "klondikeMove", from, cardIndex, to });
        return true;
      },
      getStackElements: (el, from, idx) => {
        const key = JSON.stringify(from);
        return Array.from(el.querySelectorAll(`.playing-card[data-pile='${key}']`))
          .filter((n) => Number(n.dataset.index) >= idx)
          .sort((a, b) => Number(a.dataset.index) - Number(b.dataset.index));
      },
    };
    bindStageInteractionsOnce(stage);
  }

  // ==========================================================================
  // SPIDER K→A COMPLETED RUN SWEEP (Golden Shimmer Wave + 120fps Parabolic Arcs + King Burst & Sparkles!)
  // ==========================================================================
  function snapshotSpiderTableau(stageEl, g) {
    if (!stageEl || !g) return null;
    const sr = stageEl.getBoundingClientRect();
    const cols = Array.from({ length: 10 }, () => []);
    stageEl.querySelectorAll(".playing-card[data-ck]").forEach((el) => {
      const colIdx = Number(el.dataset.pile);
      if (!Number.isInteger(colIdx) || colIdx < 0 || colIdx > 9) return;
      const parts = el.dataset.ck.split("_");
      const pos = cardPos(el);
      cols[colIdx].push({
        suit: parts[0],
        rank: Number(parts[1]),
        index: Number(el.dataset.index),
        x: sr.left + pos.left,
        y: sr.top + pos.top,
        w: parseFloat(el.style.width) || el.offsetWidth,
        h: parseFloat(el.style.height) || el.offsetHeight,
      });
    });
    cols.forEach((col) => col.sort((a, b) => a.index - b.index));
    return {
      completedCount: g.completed.length,
      remainingDeals: g.remainingDeals,
      moves: g.moves,
      colLengths: g.tableau.map((c) => c.length),
      cols,
    };
  }

  function spawnGoldenSparkles(layer, tx, ty, cardW, cardH) {
    const cx = tx + cardW * 0.5;
    const cy = ty + cardH * 0.5;
    const colors = ["#FEF08A", "#FACC15", "#FDE047", "#FFFFFF", "#F59E0B"];
    const count = 16;
    for (let i = 0; i < count; i++) {
      const angle = (Math.PI * 2 * i) / count + (Math.random() - 0.5) * 0.28;
      const startR = (cardW * 0.32) + Math.random() * 14;
      const travel = 26 + Math.random() * 44;
      const sx = cx + Math.cos(angle) * startR;
      const sy = cy + Math.sin(angle) * (startR * 1.15);
      const ex = cx + Math.cos(angle) * (startR + travel);
      const ey = cy + Math.sin(angle) * (startR * 1.15 + travel);
      const size = i % 2 === 0 ? (9 + Math.random() * 5) : (5 + Math.random() * 3.5);
      const color = colors[i % colors.length];
      const dur = 460 + Math.round(Math.random() * 200);
      const rot = Math.round((Math.random() > 0.5 ? 1 : -1) * (80 + Math.random() * 110));

      const sp = document.createElement("div");
      sp.className = "spider-sparkle";
      sp.style.width = `${size.toFixed(1)}px`;
      sp.style.height = `${size.toFixed(1)}px`;
      sp.style.setProperty("--sx", `${(sx - size / 2).toFixed(1)}px`);
      sp.style.setProperty("--sy", `${(sy - size / 2).toFixed(1)}px`);
      sp.style.setProperty("--ex", `${(ex - size / 2).toFixed(1)}px`);
      sp.style.setProperty("--ey", `${(ey - size / 2).toFixed(1)}px`);
      sp.style.setProperty("--sp-dur", `${dur}ms`);
      sp.style.setProperty("--rot", `${rot}deg`);
      sp.innerHTML = i % 2 === 0
        ? `<svg viewBox="0 0 24 24" width="100%" height="100%"><path d="M12 1 L14.4 9.6 L23 12 L14.4 14.4 L12 23 L9.6 14.4 L1 12 L9.6 9.6 Z" fill="${color}"/></svg>`
        : `<svg viewBox="0 0 12 12" width="100%" height="100%"><circle cx="6" cy="6" r="5" fill="${color}"/></svg>`;
      layer.appendChild(sp);
    }
  }

  function launchSpiderRunSweep({ slotIdx, suit, cards13, targetX, targetY, cardW, cardH, four, delayOffsetMs = 0 }) {
    const layer = document.createElement("div");
    layer.className = "spider-sweep-layer";
    document.body.appendChild(layer);

    let startRaf = null;
    let cleanupTimer = null;
    let finished = false;
    const timers = [];
    const runningAnims = [];

    const staggerMs = 40;
    const flightDurMs = 370;

    // Build all 13 cards in K (0) -> A (12) stack order
    const items = cards13.map((c, idx) => {
      const el = document.createElement("div");
      el.className = "spider-sweep-card";
      el.style.width = `${cardW}px`;
      el.style.height = `${cardH}px`;
      el.style.zIndex = String(10 + idx);
      el.style.transform = `translate3d(${c.x.toFixed(1)}px, ${c.y.toFixed(1)}px, 0)`;
      el.innerHTML = WinCards.cardFaceSvg({ suit, rank: c.rank }, four);
      layer.appendChild(el);
      const launchIdx = 12 - idx; // A (idx 12) launches FIRST (0), K (idx 0) launches LAST (12)!
      const dir = targetX >= c.x ? 1 : -1;
      const arcFrames = buildArcKeyframes({
        x0: c.x,
        y0: c.y,
        cx: (c.x + targetX) * 0.5 - dir * 64,
        cy: Math.min(c.y, targetY) - 88,
        tx: targetX,
        ty: targetY,
        peakScale: 0.085,
        peakTiltDeg: dir * 9.5,
        steps: 15,
        withOpacity: false,
      });
      return { el, launchIdx, arcFrames };
    });

    const cleanup = () => {
      if (finished) return;
      finished = true;
      if (startRaf) cancelAnimationFrame(startRaf);
      if (cleanupTimer) clearTimeout(cleanupTimer);
      timers.forEach(clearTimeout);
      runningAnims.forEach((a) => { try { a.cancel(); } catch (_) {} });
      pendingSpiderFoundations.delete(slotIdx);
      const realKing = document.querySelector(`.playing-card[data-sp-found='${slotIdx}']`);
      if (realKing) realKing.style.opacity = "1";
      layer.remove();
      activeOverlayCleanups = activeOverlayCleanups.filter((fn) => fn !== cleanup);
    };
    activeOverlayCleanups.push(cleanup);

    let kingBurstTriggered = false;
    const triggerKingBurst = () => {
      if (finished || kingBurstTriggered) return;
      kingBurstTriggered = true;
      items.forEach((it) => it.el.remove());
      pendingSpiderFoundations.delete(slotIdx);
      const realKing = document.querySelector(`.playing-card[data-sp-found='${slotIdx}']`);
      if (realKing) {
        realKing.style.opacity = "1";
        realKing.classList.add("spider-king-burst");
        setTimeout(() => realKing.classList.remove("spider-king-burst"), 600);
      }
      spawnGoldenSparkles(layer, targetX, targetY, cardW, cardH);
      cleanupTimer = setTimeout(cleanup, 660);
    };

    // Launch GPU WAAPI timelines on Frame 1 after DOM commit
    startRaf = requestAnimationFrame(() => {
      startRaf = null;
      if (finished) return;
      items.forEach((it) => {
        // Phase 1: Golden shimmer wave A -> K
        timers.push(setTimeout(() => {
          if (!finished) it.el.classList.add("shimmer-flash");
        }, delayOffsetMs + it.launchIdx * 9));

        const launchDelay = delayOffsetMs + 135 + it.launchIdx * staggerMs;
        // Elevate z-index right as card lifts off so later cards arc cleanly over earlier ones
        timers.push(setTimeout(() => {
          if (finished) return;
          it.el.classList.remove("shimmer-flash");
          it.el.style.zIndex = String(100 + it.launchIdx);
        }, Math.max(0, launchDelay - 8)));

        // Phase 2: Pure GPU CoreAnimation parabolic Bézier arc
        const anim = it.el.animate(it.arcFrames, {
          duration: flightDurMs,
          delay: launchDelay,
          easing: "linear",
          fill: "forwards",
        });
        runningAnims.push(anim);
        anim.onfinish = () => {
          if (finished) return;
          if (it.launchIdx === 12) {
            triggerKingBurst();
          } else if (it.launchIdx > 0) {
            const prev = items.find((p) => p.launchIdx === it.launchIdx - 1);
            if (prev) prev.el.style.display = "none";
          }
        };
      });
      // Safety net in case window was backgrounded
      timers.push(setTimeout(triggerKingBurst, delayOffsetMs + 135 + 12 * staggerMs + flightDurMs + 180));
    });
  }

  // ==========================================================================
  // 2. SPIDER SOLITAIRE (Exact Match to Spider Demo!)
  // ==========================================================================
  function renderSpider() {
    const g = state.spider;
    const dropBefore = pendingDrop;
    const spiderBefore = prevSpiderSnap;
    if (g.moves === 0 || (spiderBefore && g.completed.length < spiderBefore.completedCount)) {
      cancelActiveCardOverlays();
    }
    snapshotCardsBeforeRender("spider", g.moves);
    const four = state.settings.four_color_deck;
    const back = state.settings.card_back;
    const root = document.getElementById("view-cards");
    const suitLabel = g.difficulty === "OneSuit" ? "1 SUIT" : g.difficulty === "FourSuits" ? "4 SUITS" : "2 SUITS";
    const shellKey = `spider_${g.won ? 1 : 0}_${showSpiderMenu ? 1 : 0}`;

    if (root.dataset.shellKey !== shellKey) {
      root.dataset.shellKey = shellKey;
      root.innerHTML = `
        <div class="card-game-shell">
          <div class="felt-top-hud">
            <div class="felt-hud-left">
              <button class="felt-mode-pill" id="sp-mode-btn" title="Change Spider Solitaire difficulty">${suitLabel}</button>
              ${showSpiderMenu ? `
                <div class="felt-popover" id="sp-mode-menu">
                  <button class="felt-popover-item ${g.difficulty === "OneSuit" ? "active" : ""}" data-sp-diff="OneSuit"><span>1 Suit</span><span style="opacity:0.65;font-size:11.5px">Easy</span></button>
                  <button class="felt-popover-item ${g.difficulty === "TwoSuits" ? "active" : ""}" data-sp-diff="TwoSuits"><span>2 Suits</span><span style="opacity:0.65;font-size:11.5px">Medium</span></button>
                  <button class="felt-popover-item ${g.difficulty === "FourSuits" ? "active" : ""}" data-sp-diff="FourSuits"><span>4 Suits</span><span style="opacity:0.65;font-size:11.5px">Hard</span></button>
                </div>` : ""}
            </div>
            <div class="felt-metrics">
              <div class="felt-metric"><span>SCORE</span><strong id="hud-score">${g.score}</strong></div>
              <div class="felt-metric"><span>TIME</span><strong id="hud-timer">${fmtTime(g.elapsed_secs)}</strong></div>
              <div class="felt-metric"><span>MOVES</span><strong id="hud-moves">${g.moves}</strong></div>
            </div>
            <div class="felt-hud-right"></div>
          </div>
          <div class="felt-stage" id="card-stage"></div>
          <div class="felt-floating-bottom">
            <div class="card-bottom-dock">
              <button class="dock-btn" id="sp-new">${ICON_CARDS}<span>New Game</span></button>
              <button class="dock-btn" id="sp-undo" ${!g.canUndo ? "disabled" : ""}>${ICON_UNDO}<span>Undo</span></button>
              <button class="dock-btn" id="sp-hint">${ICON_HINT}<span>Hint</span></button>
            </div>
          </div>
          ${g.won ? `<div class="win-modal"><div class="win-card">
            <h2>Spider Solitaire Complete!</h2>
            <p>Score ${g.score}  •  Time ${fmtTime(g.elapsed_secs)}  •  ${g.moves} Moves</p>
            <button class="btn-accent" id="sp-win-new">Play New Deal</button>
          </div></div>` : ""}
        </div>`;

      root.querySelector("#sp-mode-btn").onclick = (e) => {
        e.stopPropagation();
        showSpiderMenu = !showSpiderMenu;
        suppressNextFlip = true;
        renderSpider();
      };
      root.querySelectorAll("[data-sp-diff]").forEach((b) => {
        b.onclick = () => {
          showSpiderMenu = false;
          send({ type: "spiderNew", difficulty: b.dataset.spDiff });
        };
      });
      root.querySelector("#sp-new").onclick = () => send({ type: "spiderNew", difficulty: state.spider.difficulty });
      root.querySelector("#sp-undo").onclick = () => send({ type: "spiderUndo" });
      root.querySelector("#sp-hint").onclick = () => send({ type: "spiderHint" });
      root.querySelector("#sp-win-new")?.addEventListener("click", () => send({ type: "spiderNew", difficulty: state.spider.difficulty }));
      if (showSpiderMenu) {
        root.querySelector("#card-stage").addEventListener("pointerdown", () => {
          showSpiderMenu = false;
          suppressNextFlip = true;
          renderSpider();
        }, { once: true });
      }
    } else {
      const modeBtn = root.querySelector("#sp-mode-btn");
      const scoreEl = root.querySelector("#hud-score");
      const timerEl = root.querySelector("#hud-timer");
      const movesEl = root.querySelector("#hud-moves");
      const undoBtn = root.querySelector("#sp-undo");
      if (modeBtn) modeBtn.textContent = suitLabel;
      if (scoreEl) scoreEl.textContent = String(g.score);
      if (timerEl) timerEl.textContent = fmtTime(g.elapsed_secs);
      if (movesEl) movesEl.textContent = String(g.moves);
      if (undoBtn) undoBtn.disabled = !g.canUndo;
    }

    const stage = root.querySelector("#card-stage");
    const rect = stage.getBoundingClientRect();
    const W = rect.width || 1000;
    const H = rect.height || 660;
    const padX = Math.max(14, Math.min(24, W * 0.02));
    const gap = Math.max(7, Math.min(11, W * 0.009));
    const cardW = Math.max(58, Math.min(102, (W - padX * 2 - gap * 9) / 10));
    const cardH = Math.round(cardW * 1.40);
    const startX = (W - (cardW * 10 + gap * 9)) / 2;
    const colX = Array.from({ length: 10 }, (_, i) => startX + i * (cardW + gap));
    const topY = 8;
    const tabY = topY + cardH + 18;

    const availH = Math.max(110, H - tabY - cardH - 68);
    const idealUpDy = Math.min(37, cardH * 0.285);
    const idealDownDy = Math.min(11, idealUpDy * 0.34);
    const colSteps = g.tableau.map((col) => computeColumnSteps(col, availH, idealUpDy, idealDownDy));

    const hint = g.hint;
    const stageRect = stage.getBoundingClientRect();
    let html = "";

    // Detect Spider Stock Deal (10 cards dealt across columns 0..9!)
    const didSpiderDeal = !!(
      spiderBefore &&
      !suppressNextFlip &&
      g.moves > 0 &&
      g.remainingDeals < spiderBefore.remainingDeals
    );
    if (didSpiderDeal) cancelActiveDeals();
    const stockStep = Math.max(11, Math.min(16, cardW * 0.165));
    const dealOriginX = stageRect.left + colX[0] + Math.max(0, (spiderBefore?.remainingDeals || 1) - 1) * stockStep;
    const dealOriginY = stageRect.top + topY;

    // Detect newly completed Spider K->A runs BEFORE rendering foundations so real K waits for flying K!
    const sweepsToLaunch = [];
    const sweptColToSweep = new Map();
    if (
      spiderBefore &&
      !suppressNextFlip &&
      g.moves > 0 &&
      g.completed.length > spiderBefore.completedCount
    ) {
      const usedCols = new Set();
      const preferredCol = dropBefore ? Number(dropBefore.targetPileJson) : -1;
      for (let slotIdx = spiderBefore.completedCount; slotIdx < g.completed.length; slotIdx++) {
        const suit = g.completed[slotIdx];
        // Find which column held the King (rank 13) of this suit and shrunk by ~12-13 cards
        let srcCol = -1;
        const candidates = [];
        for (let c = 0; c < 10; c++) {
          if (usedCols.has(c)) continue;
          const prevCol = spiderBefore.cols[c] || [];
          const hasK = prevCol.some((card) => card.suit === suit && card.rank === 13);
          const shrunk = (spiderBefore.colLengths[c] || 0) - g.tableau[c].length;
          if (hasK && shrunk >= 1) {
            candidates.push({ c, shrunk, preferred: c === preferredCol });
          }
        }
        candidates.sort((a, b) => Number(b.preferred) - Number(a.preferred) || b.shrunk - a.shrunk);
        srcCol = candidates.length ? candidates[0].c : (preferredCol >= 0 && preferredCol <= 9 ? preferredCol : 0);
        usedCols.add(srcCol);

        // Reconstruct exact 13-card K(13) -> A(1) viewport coordinates
        const prevCol = spiderBefore.cols[srcCol] || [];
        let kPos = -1;
        for (let i = prevCol.length - 1; i >= 0; i--) {
          if (prevCol[i].suit === suit && prevCol[i].rank === 13) {
            kPos = i;
            break;
          }
        }
        const cards13 = [];
        const baseX = kPos >= 0 ? prevCol[kPos].x : stageRect.left + colX[srcCol];
        let lastY = kPos >= 0 ? prevCol[kPos].y : stageRect.top + tabY;
        const colDy = Math.max(14, Math.min(26, colSteps[srcCol]?.upDy || 24));
        const maxBottomY = stageRect.bottom - cardH - 58;

        for (let offset = 0; offset < 13; offset++) {
          const rank = 13 - offset;
          const existing = kPos >= 0 ? prevCol[kPos + offset] : null;
          if (existing && existing.suit === suit && existing.rank === rank) {
            cards13.push({ rank, x: existing.x, y: existing.y });
            lastY = existing.y;
          } else {
            const nextY = Math.min(maxBottomY, lastY + (offset === 0 ? 0 : colDy));
            cards13.push({ rank, x: baseX, y: nextY });
            lastY = nextY;
          }
        }

        pendingSpiderFoundations.add(slotIdx);
        const dealDelay = didSpiderDeal ? srcCol * 34 + 305 : 0;
        const sweepObj = {
          slotIdx,
          suit,
          cards13,
          targetX: stageRect.left + colX[2 + slotIdx],
          targetY: stageRect.top + topY,
          cardW,
          cardH,
          four,
          delayOffsetMs: dealDelay + (slotIdx - spiderBefore.completedCount) * 140,
        };
        sweepsToLaunch.push(sweepObj);
        sweptColToSweep.set(srcCol, sweepObj);
      }
    }

    // Staggered Stock Deals (Top-Left — tight crisp vertical edges like Spider demo!)
    if (g.remainingDeals === 0) {
      html += `<div class="card-slot" style="left:${colX[0]}px;top:${topY}px;width:${cardW}px;height:${cardH}px"></div>`;
    } else {
      for (let i = 0; i < g.remainingDeals; i++) {
        const isTopStock = i === g.remainingDeals - 1;
        html += `<div class="playing-card face-down stock-clickable ${didSpiderDeal && isTopStock ? "stock-deal-pulse" : ""}" data-stock="1"
          style="left:${colX[0] + i * stockStep}px;top:${topY}px;width:${cardW}px;height:${cardH}px;z-index:${4 + i}">
          ${WinCards.cardBackSvg(back)}
        </div>`;
      }
    }

    // 8 Spider Foundation Slots (Top-Right aligned over columns 2..9)
    for (let i = 0; i < 8; i++) {
      const x = colX[2 + i];
      html += `<div class="card-slot" style="left:${x}px;top:${topY}px;width:${cardW}px;height:${cardH}px">${WinCards.slotMarkSvg("Spider")}</div>`;
      if (g.completed[i]) {
        const hiddenForSweep = pendingSpiderFoundations.has(i);
        html += `<div class="playing-card" data-sp-found="${i}" style="left:${x}px;top:${topY}px;width:${cardW}px;height:${cardH}px;z-index:10;cursor:default;${hiddenForSweep ? "opacity:0" : ""}">${WinCards.cardFaceSvg({ suit: g.completed[i], rank: 13 }, four)}</div>`;
      }
    }

    // 10 Tableau Columns (independent per-column compression — even 30+ card columns never hit dock!)
    const spiderDealCards = [];
    for (let c = 0; c < 10; c++) {
      const col = g.tableau[c];
      const { upDy, downDy } = colSteps[c];
      const movableStart = g.movableStarts[c];
      const pileJson = JSON.stringify(c);
      const isHintDst = hint && hint.to_col === c;
      html += `<div class="card-slot ${isHintDst && col.length === 0 ? "hint-target" : ""}" data-pile='${pileJson}' ${col.length === 0 ? `data-drop-pile='${pileJson}'` : ""} style="left:${colX[c]}px;top:${tabY}px;width:${cardW}px;height:${cardH}px"></div>`;
      let y = tabY;
      for (let r = 0; r < col.length; r++) {
        const card = col[r];
        const isLast = r === col.length - 1;
        const movable = card.face_up && r >= movableStart;
        const dimmed = card.face_up && r < movableStart;
        const sel = selectedCard && selectedCard.from === c && r >= selectedCard.cardIndex;
        const isHintSrc = hint && hint.from_col === c && r >= hint.card_index;
        const isHintTop = isHintDst && isLast;
        const isNewlyDealt = didSpiderDeal && isLast && !sweptColToSweep.has(c);
        const dealId = isNewlyDealt ? `sp_d_${c}_${g.moves}` : "";
        if (isNewlyDealt) {
          pendingDealIds.add(dealId);
          spiderDealCards.push({
            dealId,
            card,
            x0: dealOriginX,
            y0: dealOriginY,
            tx: stageRect.left + colX[c],
            ty: stageRect.top + y,
            arcLift: 46 + c * 4,
          });
        }
        html += `<div class="playing-card ${card.face_up ? "" : "face-down"} ${dimmed ? "dimmed" : ""} ${sel ? "selected" : ""} ${isHintSrc || isHintTop ? "hint-pulse" : ""}"
          ${card.face_up ? `data-ck="${card.suit}_${card.rank}"` : `data-fd='${pileJson}:${r}'`}
          ${dealId ? `data-deal-id="${dealId}"` : ""}
          data-pile='${pileJson}' ${isLast ? `data-drop-pile='${pileJson}'` : ""} data-index="${r}" data-movable="${movable ? 1 : 0}"
          style="left:${colX[c]}px;top:${y.toFixed(1)}px;width:${cardW}px;height:${cardH}px;z-index:${20 + r};${dealId ? "opacity:0" : ""}">
          ${card.face_up ? WinCards.cardFaceSvg(card, four) : WinCards.cardBackSvg(back)}
        </div>`;
        y += card.face_up ? upDy : downDy;
      }
      // If dealing into column c immediately completed K->A, still deal the Ace cleanly before its sweep!
      if (didSpiderDeal && sweptColToSweep.has(c)) {
        const sw = sweptColToSweep.get(c);
        const aceCard = sw.cards13[12];
        spiderDealCards.push({
          dealId: null,
          card: { suit: sw.suit, rank: 1 },
          x0: dealOriginX,
          y0: dealOriginY,
          tx: aceCard.x,
          ty: aceCard.y,
          arcLift: 46 + c * 4,
        });
      }
    }

    stage.innerHTML = html;
    runFlipFlight(stage, "spider", g.moves);
    if (spiderDealCards.length) {
      launchCardDeal3D({
        cards: spiderDealCards,
        cardW,
        cardH,
        backStyle: back,
        four,
        staggerMs: 34,
        flightDurMs: 290,
        flipToFace: true,
      });
    }
    sweepsToLaunch.forEach((info) => launchSpiderRunSweep(info));
    prevSpiderSnap = snapshotSpiderTableau(stage, g);

    function canSpiderDrop(fromCol, idx, toCol) {
      if (fromCol === toCol || g.won) return false;
      const src = g.tableau[fromCol];
      const dst = g.tableau[toCol];
      if (!src || !dst || idx < g.movableStarts[fromCol] || idx >= src.length) return false;
      if (!dst.length) return true;
      const top = dst[dst.length - 1];
      return top.face_up && top.rank === src[idx].rank + 1;
    }

    stageInteractionConfig = {
      cascadeDy: (pile) => (typeof pile === "number" && colSteps[pile] ? colSteps[pile].upDy : idealUpDy),
      canDrop: canSpiderDrop,
      onStockClick: () => send({ type: "spiderDeal" }),
      onAutoMove: (fromCol, cardIndex) => send({ type: "spiderAutoMove", fromCol, cardIndex }),
      tryMove: (fromCol, cardIndex, toCol) => {
        send({ type: "spiderMove", fromCol, cardIndex, toCol });
        return true;
      },
      getStackElements: (el, col, idx) => {
        return Array.from(el.querySelectorAll(`.playing-card[data-pile='${col}']`))
          .filter((n) => Number(n.dataset.index) >= idx)
          .sort((a, b) => Number(a.dataset.index) - Number(b.dataset.index));
      },
    };
    bindStageInteractionsOnce(stage);
  }

  // ==========================================================================
  // 3. FREECELL (Unified Classic Cards + 3 Difficulty Levels + Floating Dock!)
  // ==========================================================================
  function renderFreeCell() {
    const g = state.freecell;
    snapshotCardsBeforeRender("freecell", g.moves);
    const diff = g.difficulty || "Medium";
    const four = state.settings.four_color_deck;
    const root = document.getElementById("view-cards");
    const shellKey = `freecell_${g.won ? 1 : 0}_${showFreeCellPicker ? 1 : 0}`;

    if (root.dataset.shellKey !== shellKey) {
      root.dataset.shellKey = shellKey;
      root.innerHTML = `
        <div class="card-game-shell">
          <div class="felt-top-hud">
            <div class="felt-hud-left">
              <div class="felt-pill-group" title="FreeCell Difficulty">
                <button class="felt-pill-seg ${diff === "Easy" ? "active" : ""}" data-fc-diff="Easy">Easy</button>
                <span class="felt-pill-sep">|</span>
                <button class="felt-pill-seg ${diff === "Medium" ? "active" : ""}" data-fc-diff="Medium">Medium</button>
                <span class="felt-pill-sep">|</span>
                <button class="felt-pill-seg ${diff === "Hard" ? "active" : ""}" data-fc-diff="Hard">Hard</button>
              </div>
              <button class="felt-mode-pill" id="fc-deal-badge" style="padding:5px 11px;font-size:12px" title="Select Microsoft FreeCell Deal #">#${g.deal_number}</button>
            </div>
            <div class="felt-metrics">
              <div class="felt-metric"><span>SCORE</span><strong id="hud-score">${g.score}</strong></div>
              <div class="felt-metric"><span>TIME</span><strong id="hud-timer">${fmtTime(g.elapsed_secs)}</strong></div>
              <div class="felt-metric"><span>MOVES</span><strong id="hud-moves">${g.moves}</strong></div>
            </div>
            <div class="felt-hud-right"></div>
          </div>
          ${showFreeCellPicker ? `
          <div class="felt-deal-picker">
            <span>Classic Microsoft FreeCell Deal # (1–32000):</span>
            <input id="fc-deal-input" value="${freecellDealDraft}" />
            <button class="felt-btn autocomplete" style="padding:5px 14px;font-size:12.5px" id="fc-deal-go">Play Deal</button>
            <button class="felt-btn" style="padding:5px 11px;font-size:12.5px" data-fc-preset="1">Deal #1</button>
            <button class="felt-btn" style="padding:5px 11px;font-size:12.5px" data-fc-preset="617">Deal #617</button>
            <button class="felt-btn" style="padding:5px 11px;font-size:12.5px" data-fc-preset="1941">Deal #1941</button>
          </div>` : ""}
          <div class="felt-stage" id="card-stage"></div>
          <div class="felt-floating-bottom">
            <div class="card-bottom-dock">
              <button class="dock-btn" id="fc-new">${ICON_CARDS}<span>New Game</span></button>
              <button class="dock-btn ${showFreeCellPicker ? "active" : ""}" id="fc-picker">${ICON_DEAL}<span>Select Deal</span></button>
              <button class="dock-btn" id="fc-undo" ${!g.canUndo ? "disabled" : ""}>${ICON_UNDO}<span>Undo</span></button>
              <button class="dock-btn" id="fc-hint">${ICON_HINT}<span>Hint</span></button>
            </div>
          </div>
          ${g.won ? `<div class="win-modal"><div class="win-card">
            <h2>FreeCell Complete!</h2>
            <p>${diff}  •  Deal #${g.deal_number}  •  Time ${fmtTime(g.elapsed_secs)}  •  ${g.moves} Moves</p>
            <button class="btn-accent" id="fc-win-next">Play Next Deal</button>
          </div></div>` : ""}
        </div>`;

      const togglePicker = () => {
        showFreeCellPicker = !showFreeCellPicker;
        freecellDealDraft = String(state.freecell.deal_number);
        suppressNextFlip = true;
        renderFreeCell();
      };
      root.querySelectorAll("[data-fc-diff]").forEach((btn) => {
        btn.onclick = () => {
          showFreeCellPicker = false;
          send({ type: "freecellRandom", difficulty: btn.dataset.fcDiff });
        };
      });
      root.querySelector("#fc-deal-badge").onclick = togglePicker;
      root.querySelector("#fc-new").onclick = () => send({ type: "freecellRandom", difficulty: state.freecell.difficulty || "Medium" });
      root.querySelector("#fc-picker").onclick = togglePicker;
      root.querySelector("#fc-undo").onclick = () => send({ type: "freecellUndo" });
      root.querySelector("#fc-hint").onclick = () => send({ type: "freecellHint" });
      root.querySelector("#fc-win-next")?.addEventListener("click", () => send({ type: "freecellRandom", difficulty: state.freecell.difficulty || "Medium" }));

      if (showFreeCellPicker) {
        const inp = root.querySelector("#fc-deal-input");
        inp.oninput = (e) => (freecellDealDraft = e.target.value);
        const submit = () => {
          const n = parseInt(freecellDealDraft, 10);
          if (n >= 1) {
            showFreeCellPicker = false;
            send({ type: "freecellNewDeal", deal: n });
          }
        };
        root.querySelector("#fc-deal-go").onclick = submit;
        inp.onkeydown = (e) => e.key === "Enter" && submit();
        root.querySelectorAll("[data-fc-preset]").forEach((b) => {
          b.onclick = () => {
            showFreeCellPicker = false;
            send({ type: "freecellNewDeal", deal: Number(b.dataset.fcPreset) });
          };
        });
      }
    } else {
      root.querySelectorAll("[data-fc-diff]").forEach((b) => b.classList.toggle("active", b.dataset.fcDiff === diff));
      const badge = root.querySelector("#fc-deal-badge");
      const scoreEl = root.querySelector("#hud-score");
      const timerEl = root.querySelector("#hud-timer");
      const movesEl = root.querySelector("#hud-moves");
      const undoBtn = root.querySelector("#fc-undo");
      if (badge) badge.textContent = `#${g.deal_number}`;
      if (scoreEl) scoreEl.textContent = String(g.score);
      if (timerEl) timerEl.textContent = fmtTime(g.elapsed_secs);
      if (movesEl) movesEl.textContent = String(g.moves);
      if (undoBtn) undoBtn.disabled = !g.canUndo;
    }

    const stage = root.querySelector("#card-stage");
    const rect = stage.getBoundingClientRect();
    const W = rect.width || 1000;
    const H = rect.height || 660;
    const padX = Math.max(16, Math.min(28, W * 0.024));
    const gap = Math.max(8, Math.min(14, W * 0.011));
    const centerGap = Math.max(48, Math.min(76, W * 0.058));
    const cardW = Math.max(66, Math.min(112, (W - padX * 2 - gap * 6 - centerGap) / 8));
    const cardH = Math.round(cardW * 1.40);

    const topTotal = cardW * 8 + gap * 6 + centerGap;
    const topStart = (W - topTotal) / 2;
    const freeX = Array.from({ length: 4 }, (_, i) => topStart + i * (cardW + gap));
    const foundStart = topStart + 4 * cardW + 3 * gap + centerGap;
    const foundX = Array.from({ length: 4 }, (_, i) => foundStart + i * (cardW + gap));
    const topY = 8;

    const tabGap = Math.max(10, Math.min(18, gap * 1.25));
    const tabStart = (W - (cardW * 8 + tabGap * 7)) / 2;
    const tabX = Array.from({ length: 8 }, (_, i) => tabStart + i * (cardW + tabGap));
    const tabY = topY + cardH + 20;

    const availH = Math.max(110, H - tabY - cardH - 68);
    const idealCardDy = Math.min(40, cardH * 0.28);
    const colSteps = g.tableau.map((col) => computeColumnSteps(col, availH, idealCardDy, 0));

    const hint = g.hint;
    const samePile = (a, b) => JSON.stringify(a) === JSON.stringify(b);
    let html = "";

    // 4 Free Cells
    for (let i = 0; i < 4; i++) {
      const pile = { FreeCell: i };
      const pileJson = JSON.stringify(pile);
      const isHintDst = hint && samePile(hint.to, pile);
      const card = g.free_cells[i];
      html += `<div class="card-slot ${isHintDst ? "hint-target" : ""}" data-pile='${pileJson}' ${!card ? `data-drop-pile='${pileJson}'` : ""} style="left:${freeX[i]}px;top:${topY}px;width:${cardW}px;height:${cardH}px"></div>`;
      if (card) {
        const sel = selectedCard && samePile(selectedCard.from, pile);
        const isHintSrc = hint && samePile(hint.from, pile);
        html += `<div class="playing-card ${sel ? "selected" : ""} ${isHintSrc ? "hint-pulse" : ""}"
          data-ck="${card.suit}_${card.rank}"
          data-pile='${pileJson}' data-index="0" data-movable="1"
          style="left:${freeX[i]}px;top:${topY}px;width:${cardW}px;height:${cardH}px;z-index:12">
          ${WinCards.cardFaceSvg(card, four)}
        </div>`;
      }
    }

    // Center Golden Crown Medallion (matches FreeCell demo!)
    const crownSize = Math.max(42, Math.min(54, centerGap * 0.78));
    const crownX = topStart + 4 * cardW + 3 * gap + (centerGap - crownSize) / 2;
    const crownY = topY + (cardH - crownSize) / 2;
    html += `<div class="freecell-crown-badge" style="left:${crownX}px;top:${crownY}px;width:${crownSize}px;height:${crownSize}px">${WinCards.crownSvg()}</div>`;

    // 4 Foundations
    const emblems = ["Spades", "Diamonds", "Hearts", "Clubs"];
    for (let f = 0; f < 4; f++) {
      const pile = { Foundation: f };
      const pileJson = JSON.stringify(pile);
      const isHintDst = hint && samePile(hint.to, pile);
      const isEmpty = g.foundations[f].length === 0;
      html += `<div class="card-slot ${isHintDst && isEmpty ? "hint-target" : ""}" data-pile='${pileJson}' ${isEmpty ? `data-drop-pile='${pileJson}'` : ""} style="left:${foundX[f]}px;top:${topY}px;width:${cardW}px;height:${cardH}px">${WinCards.slotMarkSvg("Suit", emblems[f])}</div>`;
      if (!isEmpty) {
        const top = g.foundations[f][g.foundations[f].length - 1];
        html += `<div class="playing-card ${isHintDst ? "hint-pulse" : ""}"
          data-ck="${top.suit}_${top.rank}"
          data-pile='${pileJson}' data-drop-pile='${pileJson}' data-index="${g.foundations[f].length - 1}" data-movable="0"
          style="left:${foundX[f]}px;top:${topY}px;width:${cardW}px;height:${cardH}px;z-index:12;cursor:default">
          ${WinCards.cardFaceSvg(top, four)}
        </div>`;
      }
    }

    // 8 Tableau Columns
    function isValidSeq(col, startIdx) {
      if (col.length - startIdx > g.maxSupermove) return false;
      for (let i = startIdx; i < col.length - 1; i++) {
        if (isRedSuit(col[i].suit) === isRedSuit(col[i + 1].suit) || col[i].rank !== col[i + 1].rank + 1) return false;
      }
      return true;
    }

    const emptyFreeCount = g.free_cells.filter((c) => !c).length;
    const emptyTabCount = g.tableau.filter((col) => col.length === 0).length;
    function freeCellCapacity(destEmpty) {
      const usableTab = destEmpty ? Math.max(0, emptyTabCount - 1) : emptyTabCount;
      return (1 + emptyFreeCount) * (1 << Math.min(6, usableTab));
    }

    function canFreeCellDrop(from, idx, to) {
      if (samePile(from, to) || g.won) return false;
      let cards = [];
      if (from.FreeCell !== undefined) {
        const c = g.free_cells[from.FreeCell];
        if (!c) return false;
        cards = [c];
      } else if (from.Tableau !== undefined) {
        const col = g.tableau[from.Tableau];
        if (!col || idx >= col.length || !isValidSeq(col, idx)) return false;
        cards = col.slice(idx);
      } else {
        return false;
      }
      const lead = cards[0];
      if (to.FreeCell !== undefined) {
        return cards.length === 1 && !g.free_cells[to.FreeCell];
      }
      if (to.Foundation !== undefined) {
        if (cards.length !== 1) return false;
        const f = g.foundations[to.Foundation];
        if (!f.length) return lead.rank === 1;
        const top = f[f.length - 1];
        return top.suit === lead.suit && lead.rank === top.rank + 1;
      }
      if (to.Tableau !== undefined) {
        const dst = g.tableau[to.Tableau];
        const destEmpty = dst.length === 0;
        if (cards.length > freeCellCapacity(destEmpty)) return false;
        if (destEmpty) return true;
        const top = dst[dst.length - 1];
        return isRedSuit(top.suit) !== isRedSuit(lead.suit) && top.rank === lead.rank + 1;
      }
      return false;
    }

    for (let c = 0; c < 8; c++) {
      const col = g.tableau[c];
      const { upDy: cardDy } = colSteps[c];
      const pile = { Tableau: c };
      const pileJson = JSON.stringify(pile);
      const isHintDst = hint && samePile(hint.to, pile);
      html += `<div class="card-slot ${isHintDst && col.length === 0 ? "hint-target" : ""}" data-pile='${pileJson}' ${col.length === 0 ? `data-drop-pile='${pileJson}'` : ""} style="left:${tabX[c]}px;top:${tabY}px;width:${cardW}px;height:${cardH}px"></div>`;
      for (let r = 0; r < col.length; r++) {
        const card = col[r];
        const isLast = r === col.length - 1;
        const movable = isValidSeq(col, r);
        const sel = selectedCard && samePile(selectedCard.from, pile) && r >= selectedCard.cardIndex;
        const isHintSrc = hint && samePile(hint.from, pile) && r >= hint.card_index;
        const isHintTop = isHintDst && isLast;
        html += `<div class="playing-card ${sel ? "selected" : ""} ${isHintSrc || isHintTop ? "hint-pulse" : ""}"
          data-ck="${card.suit}_${card.rank}"
          data-pile='${pileJson}' ${isLast ? `data-drop-pile='${pileJson}'` : ""} data-index="${r}" data-movable="${movable ? 1 : 0}"
          style="left:${tabX[c]}px;top:${(tabY + r * cardDy).toFixed(1)}px;width:${cardW}px;height:${cardH}px;z-index:${20 + r}">
          ${WinCards.cardFaceSvg(card, four)}
        </div>`;
      }
    }

    stage.innerHTML = html;
    runFlipFlight(stage, "freecell", g.moves);

    stageInteractionConfig = {
      cascadeDy: (pile) => (pile && pile.Tableau !== undefined && colSteps[pile.Tableau] ? colSteps[pile.Tableau].upDy : idealCardDy),
      canDrop: canFreeCellDrop,
      onStockClick: () => {},
      onAutoMove: (from, cardIndex) => send({ type: "freecellAutoMove", from, cardIndex }),
      tryMove: (from, cardIndex, to) => {
        send({ type: "freecellMove", from, cardIndex, to });
        return true;
      },
      getStackElements: (el, from, idx) => {
        const key = JSON.stringify(from);
        return Array.from(el.querySelectorAll(`.playing-card[data-pile='${key}']`))
          .filter((n) => Number(n.dataset.index) >= idx)
          .sort((a, b) => Number(a.dataset.index) - Number(b.dataset.index));
      },
    };
    bindStageInteractionsOnce(stage);
  }

  // ==========================================================================
  // STATISTICS & SETTINGS VIEWS
  // ==========================================================================
  function renderStats() {
    const games = [
      { id: "Minesweeper", title: "Minesweeper" },
      { id: "Klondike", title: "Solitaire (Klondike)" },
      { id: "Spider", title: "Spider Solitaire" },
      { id: "FreeCell", title: "FreeCell" },
    ];
    const all = games.map((g) => getStats(g.id));
    const totalPlayed = all.reduce((a, b) => a + b.played, 0);
    const totalWins = all.reduce((a, b) => a + b.won, 0);
    const rate = totalPlayed ? Math.round((totalWins / totalPlayed) * 100) : 0;
    const totalTime = all.reduce((a, b) => a + b.total_playtime_secs, 0);

    const el = document.getElementById("view-stats");
    el.innerHTML = `
      <div class="page-scroll">
        <div class="page-header">
          <div>
            <h1>Statistics</h1>
            <p>Track your personal records across all 4 classic Windows games</p>
          </div>
          <button class="btn-standard" id="btn-reset-stats">Reset Statistics</button>
        </div>
        <div class="kpi-grid">
          <div class="kpi-card fluent-reveal"><div class="kpi-label">Total Played</div><div class="kpi-value">${totalPlayed}</div></div>
          <div class="kpi-card fluent-reveal"><div class="kpi-label">Total Wins</div><div class="kpi-value">${totalWins}</div></div>
          <div class="kpi-card fluent-reveal"><div class="kpi-label">Win Rate</div><div class="kpi-value">${rate}%</div></div>
          <div class="kpi-card fluent-reveal"><div class="kpi-label">Total Playtime</div><div class="kpi-value">${fmtPlaytime(totalTime)}</div></div>
        </div>
        <div class="hub-grid">
          ${games.map((g) => {
            const gs = getStats(g.id);
            const r = winRate(gs);
            const done = isDailyDone(g.id);
            return `<div class="stat-detail-card fluent-reveal">
              <div class="stat-detail-head">
                <h3>${g.title}</h3>
                <span style="font-size:12px;font-weight:600;color:${done ? "#16A34A" : "var(--text-secondary)"}">${done ? "Daily Completed ✓" : "Daily Available"}</span>
              </div>
              <div class="progress-track"><div class="progress-fill" style="width:${r}%"></div></div>
              <div class="metric-kv"><span>Played / Won</span><strong>${gs.played} / ${gs.won}</strong></div>
              <div class="metric-kv"><span>Win Rate</span><strong>${r}%</strong></div>
              <div class="metric-kv"><span>Best Time</span><strong>${gs.best_time_secs != null ? fmtTime(gs.best_time_secs) : "--:--"}</strong></div>
              <div class="metric-kv"><span>Best Score</span><strong>${gs.best_score}</strong></div>
              <div class="metric-kv"><span>Current / Best Streak</span><strong>${gs.current_streak} / ${gs.best_streak}</strong></div>
              <div class="metric-kv"><span>Time Played</span><strong>${fmtPlaytime(gs.total_playtime_secs)}</strong></div>
            </div>`;
          }).join("")}
        </div>
      </div>`;

    el.querySelector("#btn-reset-stats").onclick = () => send({ type: "resetStats" });
  }

  function renderSettings() {
    const s = state.settings;
    const accents = [
      { id: "WindowsBlue", color: "#0067C0" },
      { id: "Iris", color: "#635FCE" },
      { id: "Emerald", color: "#008359" },
      { id: "Coral", color: "#C93237" },
      { id: "Amber", color: "#C65212" },
    ];
    const felts = [
      { id: "ClassicGreen", label: "Classic Green", color: "#1B7238" },
      { id: "DeepSlate", label: "Deep Slate", color: "#243447" },
      { id: "ClassicTeal", label: "Classic Teal", color: "#126368" },
      { id: "DarkVelvet", label: "Dark Velvet", color: "#2B213B" },
    ];
    const backs = [
      { id: "ClassicDiamond", label: "Classic Blue Diamond" },
      { id: "Win11Bloom", label: "Windows 11 Bloom" },
      { id: "CrimsonClassic", label: "Crimson Royal" },
    ];
    const mineThemes = [
      { id: "ModernBlue", label: "Modern (Win11)" },
      { id: "ClassicGray", label: "Classic (WinXP)" },
      { id: "DarkSlate", label: "Dark Slate" },
    ];

    const el = document.getElementById("view-settings");
    el.innerHTML = `
      <div class="page-scroll">
        <div class="page-header">
          <div>
            <h1>Settings</h1>
            <p>Customize Windows 11 appearance, classic game styles, and macOS controls</p>
          </div>
        </div>

        <div class="settings-section-title">Personalization</div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>App Theme</h4><p>Switch between Windows 11 Light and Dark Mica themes</p></div>
          <div class="choice-group">
            <button class="choice-pill ${s.theme === "Light" ? "active" : ""}" data-set-theme="Light">Light</button>
            <button class="choice-pill ${s.theme === "Dark" ? "active" : ""}" data-set-theme="Dark">Dark</button>
          </div>
        </div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>Accent Color</h4><p>Highlight color for sidebar indicator, buttons, and toggles</p></div>
          <div class="choice-group">
            ${accents.map((a) => `<button class="swatch-dot ${s.accent === a.id ? "active" : ""}" data-set-accent="${a.id}" style="background:${a.color}" title="${a.id}"></button>`).join("")}
          </div>
        </div>

        <div class="settings-section-title">Minesweeper</div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>Board Style</h4><p>Switch seamlessly between Microsoft Minesweeper (Win11) and Classic Windows 95/XP</p></div>
          <div class="choice-group">
            ${mineThemes.map((m) => `<button class="choice-pill ${s.minesweeper_theme === m.id ? "active" : ""}" data-set-mtheme="${m.id}">${m.label}</button>`).join("")}
          </div>
        </div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>Question Marks (?)</h4><p>Cycle Hidden → Flag → Question Mark → Hidden on right-click</p></div>
          <button class="win-toggle ${s.minesweeper_question_marks ? "on" : ""}" id="tog-qmark" aria-pressed="${s.minesweeper_question_marks}"></button>
        </div>

        <div class="settings-section-title">Card Games (Solitaire, Spider, FreeCell)</div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>Table Felt Color</h4><p>Classic Microsoft Solitaire green felt or modern dark finishes</p></div>
          <div class="choice-group">
            ${felts.map((f) => `<button class="choice-pill ${s.table_felt === f.id ? "active" : ""}" data-set-felt="${f.id}"><span class="felt-chip" style="background:${f.color}"></span>${f.label}</button>`).join("")}
          </div>
        </div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>Card Back Design</h4><p>Classic Windows blue diamond trellis or Windows 11 Bloom wave</p></div>
          <div class="choice-group">
            ${backs.map((b) => `<button class="choice-pill ${s.card_back === b.id ? "active" : ""}" data-set-back="${b.id}">${b.label}</button>`).join("")}
          </div>
        </div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>4-Color Deck</h4><p>Blue Diamonds and Green Clubs for instant scanning in Spider & FreeCell</p></div>
          <button class="win-toggle ${s.four_color_deck ? "on" : ""}" id="tog-4color" aria-pressed="${s.four_color_deck}"></button>
        </div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>Safe Auto-Foundation (FreeCell)</h4><p>Automatically send guaranteed-safe cards to Foundations</p></div>
          <button class="win-toggle ${s.auto_foundation ? "on" : ""}" id="tog-autofound" aria-pressed="${s.auto_foundation}"></button>
        </div>

        <div class="settings-section-title">Audio & Controls</div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>Sound Effects</h4><p>Subtle Windows 11 chimes, card snaps, and Minesweeper clicks</p></div>
          <button class="win-toggle ${s.sound_enabled ? "on" : ""}" id="tog-sound" aria-pressed="${s.sound_enabled}"></button>
        </div>
        <div class="setting-row fluent-reveal">
          <div class="setting-info"><h4>macOS Shortcuts</h4><p>Cmd+Z Undo  •  Cmd+N New Game  •  H Hint  •  F / Ctrl+Click Flag  •  Double-click Auto-Move</p></div>
          <span style="font-size:12.5px;color:var(--text-secondary)">Always active</span>
        </div>
      </div>`;

    el.querySelectorAll("[data-set-theme]").forEach((b) => b.onclick = () => send({ type: "setTheme", theme: b.dataset.setTheme }));
    el.querySelectorAll("[data-set-accent]").forEach((b) => b.onclick = () => send({ type: "setAccent", accent: b.dataset.setAccent }));
    el.querySelectorAll("[data-set-mtheme]").forEach((b) => b.onclick = () => send({ type: "setMinesweeperTheme", theme: b.dataset.setMtheme }));
    el.querySelectorAll("[data-set-felt]").forEach((b) => b.onclick = () => send({ type: "setTableFelt", felt: b.dataset.setFelt }));
    el.querySelectorAll("[data-set-back]").forEach((b) => b.onclick = () => send({ type: "setCardBack", back: b.dataset.setBack }));
    el.querySelector("#tog-qmark").onclick = () => send({ type: "setQuestionMarks", value: !s.minesweeper_question_marks });
    el.querySelector("#tog-4color").onclick = () => send({ type: "setFourColorDeck", value: !s.four_color_deck });
    el.querySelector("#tog-autofound").onclick = () => send({ type: "setAutoFoundation", value: !s.auto_foundation });
    el.querySelector("#tog-sound").onclick = () => send({ type: "setSound", value: !s.sound_enabled });
  }

  // ---- Standalone Browser Visual Inspection Harness (active ONLY when outside Rust WKWebView) ----
  function handleMockAction(action) {
    if (!state) return;
    if (action.type === "tickSecond") return;
    if (action.type === "navigate") state.route = action.route;
    else if (action.type === "toggleCompactMode") state.compactMode = !state.compactMode;
    else if (action.type === "mineReveal") {
      const m = state.minesweeper;
      const idx = action.y * m.width + action.x;
      if (m.cells[idx] && m.cells[idx].state === "Hidden") {
        m.cells[idx].state = "Revealed";
        m.status = "Playing";
      }
    } else if (action.type === "mineFlag") {
      const m = state.minesweeper;
      const idx = action.y * m.width + action.x;
      if (m.cells[idx] && m.cells[idx].state === "Hidden") {
        m.cells[idx].state = "Flagged";
        m.remainingMines -= 1;
      } else if (m.cells[idx] && m.cells[idx].state === "Flagged") {
        m.cells[idx].state = "Hidden";
        m.remainingMines += 1;
      }
    }
    else if (action.type === "setMinesweeperTheme") state.settings.minesweeper_theme = action.theme;
    else if (action.type === "toggleTheme") state.settings.theme = state.settings.theme === "Dark" ? "Light" : "Dark";
    else if (action.type === "setTheme") state.settings.theme = action.theme;
    else if (action.type === "setAccent") state.settings.accent = action.accent;
    else if (action.type === "setTableFelt") state.settings.table_felt = action.felt;
    else if (action.type === "setCardBack") state.settings.card_back = action.back;
    else if (action.type === "klondikeDraw") {
      const k = state.klondike;
      if (k.stock.length > 0) {
        const cnt = k.draw_mode === "DrawThree" ? Math.min(3, k.stock.length) : 1;
        for (let i = 0; i < cnt; i++) {
          const c = k.stock.pop();
          c.face_up = true;
          k.waste.push(c);
        }
        k.moves += 1;
      } else if (k.waste.length > 0) {
        while (k.waste.length) {
          const c = k.waste.pop();
          c.face_up = false;
          k.stock.push(c);
        }
        k.moves += 1;
      }
    } else if (action.type === "spiderDeal") {
      const sp = state.spider;
      if (sp.remainingDeals > 0) {
        sp.remainingDeals -= 1;
        const ranks = [9, 6, 11, 4, 12, 3, 7, 10, 5, 2];
        for (let c = 0; c < 10; c++) {
          sp.tableau[c].push({ suit: c % 2 === 0 ? "Spades" : "Hearts", rank: ranks[c], face_up: true });
          sp.movableStarts[c] = sp.tableau[c].length - 1;
        }
        sp.moves += 1;
      }
    } else if (action.type === "klondikeMove") {
      const k = state.klondike;
      let moved = [];
      if (action.from === "Waste" && k.waste.length) moved = [k.waste.pop()];
      else if (action.from?.Tableau !== undefined) {
        const src = k.tableau[action.from.Tableau];
        moved = src.splice(action.cardIndex);
        if (src.length && !src[src.length - 1].face_up) src[src.length - 1].face_up = true;
      }
      if (moved.length) {
        if (action.to?.Tableau !== undefined) k.tableau[action.to.Tableau].push(...moved);
        else if (action.to?.Foundation !== undefined) k.foundations[action.to.Foundation].push(...moved);
        k.moves += 1;
        k.score += 10;
      }
    } else if (action.type === "spiderMove") {
      const sp = state.spider;
      const moved = sp.tableau[action.fromCol].splice(action.cardIndex);
      const src = sp.tableau[action.fromCol];
      if (src.length && !src[src.length - 1].face_up) src[src.length - 1].face_up = true;
      sp.tableau[action.toCol].push(...moved);
      sp.moves += 1;
    } else if (action.type === "freecellMove") {
      const fc = state.freecell;
      let moved = [];
      if (action.from?.FreeCell !== undefined && fc.free_cells[action.from.FreeCell]) {
        moved = [fc.free_cells[action.from.FreeCell]];
        fc.free_cells[action.from.FreeCell] = null;
      } else if (action.from?.Tableau !== undefined) {
        moved = fc.tableau[action.from.Tableau].splice(action.cardIndex);
      }
      if (moved.length) {
        if (action.to?.FreeCell !== undefined) fc.free_cells[action.to.FreeCell] = moved[0];
        else if (action.to?.Foundation !== undefined) fc.foundations[action.to.Foundation].push(moved[0]);
        else if (action.to?.Tableau !== undefined) fc.tableau[action.to.Tableau].push(...moved);
        fc.moves += 1;
      }
    }
    window.__WINGAME_RECEIVE__(state);
  }

  function initPreviewMock() {
    const params = new URLSearchParams(location.search);
    const route = params.get("preview") || "hub";
    const mineTheme = params.get("mtheme") || "ModernBlue";
    const theme = params.get("theme") || "Light";
    // Mid-game Minesweeper 9x9 snapshot matching demo
    const cells = Array.from({ length: 81 }, (_, i) => {
      const x = i % 9, y = Math.floor(i / 9);
      if ((x === 2 && y === 1) || (x === 6 && y === 1) || (x === 1 && y === 2) || (x === 4 && y === 4))
        return { has_mine: true, adjacent: 0, state: "Flagged", triggered_mine: false };
      if (y >= 2 && y <= 6 && x >= 2 && x <= 7) {
        const adj = (x === 2 || x === 7 || y === 2 || y === 6) ? ((x + y) % 3) + 1 : 0;
        return { has_mine: false, adjacent: adj, state: "Revealed", triggered_mine: false };
      }
      return { has_mine: false, adjacent: 0, state: "Hidden", triggered_mine: false };
    });

    window.__WINGAME_RECEIVE__({
      route,
      today: "2026-12-05",
      settings: {
        theme, accent: "WindowsBlue", table_felt: "ClassicGreen",
        card_back: "ClassicDiamond", minesweeper_theme: mineTheme,
        four_color_deck: false, sound_enabled: true, minesweeper_question_marks: false, auto_foundation: true,
      },
      stats: {
        games: {
          Minesweeper: { played: 34, won: 25, current_streak: 4, best_streak: 7, best_time_secs: 42, best_score: 0, total_playtime_secs: 5200 },
          Klondike: { played: 50, won: 34, current_streak: 7, best_streak: 9, best_time_secs: 118, best_score: 740, total_playtime_secs: 14200 },
          Spider: { played: 24, won: 15, current_streak: 2, best_streak: 5, best_time_secs: 255, best_score: 1180, total_playtime_secs: 18400 },
          FreeCell: { played: 42, won: 34, current_streak: 5, best_streak: 11, best_time_secs: 130, best_score: 520, total_playtime_secs: 13800 },
        },
        last_played: "Klondike",
        daily_completed: ["2026-12-05:klondike"],
      },
      continueGame: "Klondike",
      compactMode: params.get("compact") === "1",
      notice: null,
      minesweeper: {
        width: 9, height: 9, mine_count: 10, difficulty: "Easy", is_daily: false,
        cells, status: "Playing", elapsed_secs: 42, flag_mode: false, remainingMines: 6,
      },
      klondike: {
        draw_mode: "DrawThree", is_daily: false, score: 640, moves: 38, elapsed_secs: 135, won: false, canUndo: true, canAutoComplete: true,
        stock: [
          { suit: "Spades", rank: 2, face_up: false },
          { suit: "Hearts", rank: 8, face_up: false },
          { suit: "Diamonds", rank: 6, face_up: false },
          { suit: "Clubs", rank: 3, face_up: false },
        ],
        waste: [
          { suit: "Clubs", rank: 4, face_up: true },
          { suit: "Spades", rank: 9, face_up: true },
          { suit: "Hearts", rank: 12, face_up: true },
        ],
        foundations: [
          [{ suit: "Spades", rank: 1, face_up: true }, { suit: "Spades", rank: 2, face_up: true }],
          [],
          [{ suit: "Diamonds", rank: 1, face_up: true }],
          [],
        ],
        tableau: [
          [{ suit: "Clubs", rank: 8, face_up: true }],
          [{ suit: "Spades", rank: 3, face_up: false }, { suit: "Hearts", rank: 10, face_up: true }, { suit: "Spades", rank: 9, face_up: true }],
          [{ suit: "Clubs", rank: 2, face_up: false }, { suit: "Hearts", rank: 13, face_up: true }, { suit: "Spades", rank: 12, face_up: true }, { suit: "Hearts", rank: 11, face_up: true }],
          [{ suit: "Spades", rank: 5, face_up: false }, { suit: "Diamonds", rank: 7, face_up: true }],
          [{ suit: "Hearts", rank: 2, face_up: false }, { suit: "Clubs", rank: 12, face_up: true }, { suit: "Diamonds", rank: 11, face_up: true }, { suit: "Clubs", rank: 10, face_up: true }],
          [{ suit: "Spades", rank: 4, face_up: false }, { suit: "Spades", rank: 6, face_up: true }, { suit: "Hearts", rank: 5, face_up: true }],
          [{ suit: "Diamonds", rank: 3, face_up: false }, { suit: "Spades", rank: 13, face_up: true }, { suit: "Hearts", rank: 12, face_up: true }, { suit: "Clubs", rank: 11, face_up: true }],
        ],
        hint: null,
      },
      spider: {
        difficulty: "TwoSuits", is_daily: false, score: 485, moves: 54, elapsed_secs: 252, won: false, canUndo: true,
        remainingDeals: 4, completed: ["Spades", "Hearts"],
        movableStarts: [2, 3, 2, 2, 1, 2, 2, 2, 2, 2],
        tableau: [
          [{ suit: "Spades", rank: 5, face_up: false }, { suit: "Spades", rank: 4, face_up: false }, { suit: "Spades", rank: 13, face_up: true }],
          [{ suit: "Spades", rank: 2, face_up: false }, { suit: "Hearts", rank: 12, face_up: true }, { suit: "Spades", rank: 10, face_up: true }, { suit: "Spades", rank: 9, face_up: true }, { suit: "Spades", rank: 8, face_up: true }, { suit: "Spades", rank: 7, face_up: true }],
          [{ suit: "Hearts", rank: 3, face_up: false }, { suit: "Hearts", rank: 4, face_up: true }, { suit: "Spades", rank: 11, face_up: true }, { suit: "Spades", rank: 10, face_up: true }],
          [{ suit: "Spades", rank: 6, face_up: false }, { suit: "Spades", rank: 9, face_up: true }, { suit: "Hearts", rank: 6, face_up: true }, { suit: "Hearts", rank: 5, face_up: true }],
          [{ suit: "Hearts", rank: 8, face_up: false }, { suit: "Hearts", rank: 1, face_up: true }],
          [{ suit: "Spades", rank: 7, face_up: false }, { suit: "Hearts", rank: 12, face_up: true }, { suit: "Hearts", rank: 11, face_up: true }, { suit: "Hearts", rank: 10, face_up: true }],
          [{ suit: "Hearts", rank: 9, face_up: false }, { suit: "Spades", rank: 8, face_up: true }, { suit: "Spades", rank: 6, face_up: true }, { suit: "Spades", rank: 5, face_up: true }],
          [{ suit: "Spades", rank: 4, face_up: false }, { suit: "Spades", rank: 3, face_up: true }, { suit: "Hearts", rank: 5, face_up: true }],
          [{ suit: "Hearts", rank: 6, face_up: false }, { suit: "Hearts", rank: 9, face_up: true }, { suit: "Spades", rank: 8, face_up: true }],
          [{ suit: "Spades", rank: 3, face_up: false }, { suit: "Hearts", rank: 2, face_up: true }, { suit: "Spades", rank: 4, face_up: true }, { suit: "Spades", rank: 3, face_up: true }],
        ],
        hint: null,
      },
      freecell: {
        deal_number: 617, difficulty: "Easy", is_daily: false, score: 120, moves: 27, elapsed_secs: 108, won: false, canUndo: true, maxSupermove: 4,
        free_cells: [{ suit: "Clubs", rank: 12, face_up: true }, { suit: "Hearts", rank: 5, face_up: true }, null, null],
        foundations: [
          [{ suit: "Spades", rank: 1, face_up: true }, { suit: "Spades", rank: 2, face_up: true }],
          [{ suit: "Diamonds", rank: 1, face_up: true }],
          [],
          [],
        ],
        tableau: [
          [{ suit: "Spades", rank: 10, face_up: true }, { suit: "Hearts", rank: 9, face_up: true }, { suit: "Clubs", rank: 8, face_up: true }],
          [{ suit: "Diamonds", rank: 11, face_up: true }, { suit: "Spades", rank: 10, face_up: true }, { suit: "Hearts", rank: 9, face_up: true }, { suit: "Clubs", rank: 8, face_up: true }],
          [{ suit: "Clubs", rank: 13, face_up: true }, { suit: "Diamonds", rank: 12, face_up: true }, { suit: "Spades", rank: 11, face_up: true }],
          [{ suit: "Spades", rank: 6, face_up: true }, { suit: "Hearts", rank: 5, face_up: true }, { suit: "Clubs", rank: 4, face_up: true }, { suit: "Diamonds", rank: 3, face_up: true }],
          [{ suit: "Hearts", rank: 13, face_up: true }, { suit: "Spades", rank: 12, face_up: true }, { suit: "Diamonds", rank: 11, face_up: true }, { suit: "Clubs", rank: 10, face_up: true }],
          [{ suit: "Diamonds", rank: 9, face_up: true }, { suit: "Clubs", rank: 8, face_up: true }, { suit: "Hearts", rank: 7, face_up: true }],
          [{ suit: "Clubs", rank: 7, face_up: true }, { suit: "Hearts", rank: 6, face_up: true }, { suit: "Spades", rank: 5, face_up: true }],
          [{ suit: "Hearts", rank: 8, face_up: true }, { suit: "Spades", rank: 7, face_up: true }, { suit: "Diamonds", rank: 6, face_up: true }],
        ],
        hint: null,
      },
      celebrateGame: null,
      autoCompleteKlondike: false,
      autoDrainFreecell: false,
    });
  }

  // Boot!
  if (window.ipc && typeof window.ipc.postMessage === "function") {
    send({ type: "init" });
  } else {
    initPreviewMock();
  }
})();
