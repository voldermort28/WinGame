// Minesweeper Renderer — Authentic Modern (Windows 11) + Authentic Classic (Windows 95/XP)
window.WinMinesweeper = (() => {
  let showCustom = false;
  let showClassicMenu = false;
  let customW = "16";
  let customH = "16";
  let customM = "40";
  let hoveredCell = null;
  let pressingBoard = false;
  let prevBoardSig = "";
  let prevRevealedSet = new Set();
  let prevFlaggedSet = new Set();
  let latestState = null;
  let latestSend = null;
  let tileEls = [];
  let lastRenderedStatus = "";
  let lastRenderedRemaining = null;
  let lastRenderedFlagMode = null;
  let lastRenderedDiffKey = "";
  let lastRenderedDaily = null;

  function formatShortTime(secs) {
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return `${m}:${String(s).padStart(2, "0")}`;
  }

  function modernSmileySvg(status, pressing) {
    let face = "";
    if (status === "Won") {
      face = `
        <rect x="21" y="36" width="26" height="17" rx="5" fill="#18181B" stroke="#09090B" stroke-width="2"/>
        <rect x="53" y="36" width="26" height="17" rx="5" fill="#18181B" stroke="#09090B" stroke-width="2"/>
        <line x1="47" y1="43" x2="53" y2="43" stroke="#18181B" stroke-width="3.5"/>
        <line x1="25" y1="41" x2="36" y2="41" stroke="#FFF" stroke-opacity="0.35" stroke-width="2" stroke-linecap="round"/>
        <line x1="57" y1="41" x2="68" y2="41" stroke="#FFF" stroke-opacity="0.35" stroke-width="2" stroke-linecap="round"/>
        <path d="M 27 59 Q 50 86 73 59 Z" fill="#FFFFFF" stroke="#5A3306" stroke-width="2.8" stroke-linejoin="round"/>`;
    } else if (status === "Lost") {
      face = `
        <g stroke="#5A3306" stroke-width="4.2" stroke-linecap="round">
          <line x1="27" y1="35" x2="41" y2="49"/><line x1="41" y1="35" x2="27" y2="49"/>
          <line x1="59" y1="35" x2="73" y2="49"/><line x1="73" y1="35" x2="59" y2="49"/>
        </g>
        <path d="M 32 72 Q 50 56 68 72" fill="none" stroke="#5A3306" stroke-width="4.2" stroke-linecap="round"/>`;
    } else if (pressing) {
      face = `
        <circle cx="35" cy="42" r="5" fill="#5A3306"/>
        <circle cx="65" cy="42" r="5" fill="#5A3306"/>
        <ellipse cx="50" cy="66" rx="9" ry="11" fill="#5A3306"/>`;
    } else {
      face = `
        <ellipse cx="25" cy="56" rx="7" ry="4.5" fill="#FF7B54" fill-opacity="0.35"/>
        <ellipse cx="75" cy="56" rx="7" ry="4.5" fill="#FF7B54" fill-opacity="0.35"/>
        <path d="M 27 45 Q 35 33 43 45" fill="none" stroke="#5A3306" stroke-width="4" stroke-linecap="round"/>
        <path d="M 57 45 Q 65 33 73 45" fill="none" stroke="#5A3306" stroke-width="4" stroke-linecap="round"/>
        <path d="M 27 57 Q 50 85 73 57 Z" fill="#FFFFFF" stroke="#5A3306" stroke-width="2.8" stroke-linejoin="round"/>`;
    }
    return `<svg viewBox="0 0 100 100" width="96" height="96">
      <defs>
        <radialGradient id="msSphere" cx="38%" cy="28%" r="68%" fx="36%" fy="25%">
          <stop offset="0%" stop-color="#FFF59D"/>
          <stop offset="45%" stop-color="#FFD13B"/>
          <stop offset="82%" stop-color="#F59E0B"/>
          <stop offset="100%" stop-color="#D97706"/>
        </radialGradient>
        <radialGradient id="msShine" cx="50%" cy="30%" r="48%">
          <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.62"/>
          <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0"/>
        </radialGradient>
      </defs>
      <circle cx="50" cy="50" r="45" fill="url(#msSphere)" stroke="#C26D04" stroke-width="2"/>
      <ellipse cx="50" cy="29" rx="28" ry="16" fill="url(#msShine)"/>
      ${face}
    </svg>`;
  }

  function classicSmileySvg(status, pressing) {
    let face = "";
    if (status === "Won") {
      face = `
        <rect x="6" y="10" width="8" height="5" fill="#000"/>
        <rect x="16" y="10" width="8" height="5" fill="#000"/>
        <line x1="4" y1="11" x2="26" y2="11" stroke="#000" stroke-width="1.6"/>
        <path d="M 9 19 Q 15 24 21 19" fill="none" stroke="#000" stroke-width="1.6"/>`;
    } else if (status === "Lost") {
      face = `
        <g stroke="#000" stroke-width="1.7">
          <line x1="8" y1="10" x2="12" y2="14"/><line x1="12" y1="10" x2="8" y2="14"/>
          <line x1="18" y1="10" x2="22" y2="14"/><line x1="22" y1="10" x2="18" y2="14"/>
        </g>
        <path d="M 9 22 Q 15 17 21 22" fill="none" stroke="#000" stroke-width="1.6"/>`;
    } else if (pressing) {
      face = `
        <circle cx="10.5" cy="11.5" r="1.8" fill="#000"/>
        <circle cx="19.5" cy="11.5" r="1.8" fill="#000"/>
        <circle cx="15" cy="20" r="3" fill="none" stroke="#000" stroke-width="1.6"/>`;
    } else {
      face = `
        <circle cx="10.5" cy="11.5" r="1.8" fill="#000"/>
        <circle cx="19.5" cy="11.5" r="1.8" fill="#000"/>
        <path d="M 9 18.5 Q 15 24.5 21 18.5" fill="none" stroke="#000" stroke-width="1.7" stroke-linecap="round"/>`;
    }
    return `<svg viewBox="0 0 30 30" width="22" height="22">
      <circle cx="15" cy="15" r="12.5" fill="#FFFF00" stroke="#000" stroke-width="1.6"/>
      ${face}
    </svg>`;
  }

  // Authentic glowing red 7-segment LED digits (matches Classic Win95/XP!)
  const SEG_MAP = {
    "0": [1, 1, 1, 0, 1, 1, 1],
    "1": [0, 0, 1, 0, 0, 1, 0],
    "2": [1, 0, 1, 1, 1, 0, 1],
    "3": [1, 0, 1, 1, 0, 1, 1],
    "4": [0, 1, 1, 1, 0, 1, 0],
    "5": [1, 1, 0, 1, 0, 1, 1],
    "6": [1, 1, 0, 1, 1, 1, 1],
    "7": [1, 0, 1, 0, 0, 1, 0],
    "8": [1, 1, 1, 1, 1, 1, 1],
    "9": [1, 1, 1, 1, 0, 1, 1],
    "-": [0, 0, 0, 1, 0, 0, 0],
  };

  function sevenSegDigitSvg(ch) {
    const m = SEG_MAP[ch] || [0, 0, 0, 0, 0, 0, 0];
    const col = (on) => (on ? "#FF0000" : "#420000");
    return `<svg viewBox="0 0 18 32" width="13" height="24">
      <polygon points="2,1 16,1 13.5,4.2 4.5,4.2" fill="${col(m[0])}"/>
      <polygon points="1,2 4.2,4.8 4.2,14 1,15.5" fill="${col(m[1])}"/>
      <polygon points="17,2 17,15.5 13.8,14 13.8,4.8" fill="${col(m[2])}"/>
      <polygon points="2,16 4.6,14.2 13.4,14.2 16,16 13.4,17.8 4.6,17.8" fill="${col(m[3])}"/>
      <polygon points="1,16.5 4.2,18 4.2,27.2 1,30" fill="${col(m[4])}"/>
      <polygon points="17,16.5 17,30 13.8,27.2 13.8,18" fill="${col(m[5])}"/>
      <polygon points="4.5,27.8 13.5,27.8 16,31 2,31" fill="${col(m[6])}"/>
    </svg>`;
  }

  const ICON_FLAG = `<svg class="mine-btn-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M5 21V4"/><path d="M5 5h12l-3 4.5L17 14H5"/></svg>`;
  const ICON_NEW = `<svg class="mine-btn-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/></svg>`;
  const ICON_CAL = `<svg class="mine-btn-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4.5" width="18" height="16.5" rx="2"/><line x1="16" y1="2.5" x2="16" y2="6.5"/><line x1="8" y1="2.5" x2="8" y2="6.5"/><line x1="3" y1="10" x2="21" y2="10"/></svg>`;

  function renderLedDigits(val) {
    const clamped = Math.max(-99, Math.min(999, val));
    const str = clamped < 0
      ? "-" + String(Math.abs(clamped)).padStart(2, "0")
      : String(clamped).padStart(3, "0");
    return str.split("").map(sevenSegDigitSvg).join("");
  }

  function renderLed(val, idAttr = "") {
    return `<div class="classic-led-box" ${idAttr ? `id="${idAttr}"` : ""}>${renderLedDigits(val)}</div>`;
  }

  function updateTimer(elapsedSecs) {
    const modernEl = document.getElementById("mine-modern-timer");
    if (modernEl) modernEl.textContent = formatShortTime(elapsedSecs);
    const classicEl = document.getElementById("mine-classic-timer");
    if (classicEl) {
      const clamped = Math.max(0, Math.min(999, elapsedSecs));
      classicEl.innerHTML = String(clamped).padStart(3, "0").split("").map(sevenSegDigitSvg).join("");
    }
  }

  function mineSvg(color = "#18181B", size = "62%") {
    return `<svg viewBox="0 0 32 32" width="${size}" height="${size}" fill="${color}">
      <line x1="16" y1="2" x2="16" y2="30" stroke="${color}" stroke-width="2.6" stroke-linecap="round"/>
      <line x1="2" y1="16" x2="30" y2="16" stroke="${color}" stroke-width="2.6" stroke-linecap="round"/>
      <line x1="6" y1="6" x2="26" y2="26" stroke="${color}" stroke-width="2.4" stroke-linecap="round"/>
      <line x1="26" y1="6" x2="6" y2="26" stroke="${color}" stroke-width="2.4" stroke-linecap="round"/>
      <circle cx="16" cy="16" r="8.5"/>
      <circle cx="13" cy="13" r="2.4" fill="#FFFFFF" fill-opacity="0.82"/>
    </svg>`;
  }

  function modernFlagSvg() {
    return `<svg viewBox="0 0 32 32" width="68%" height="68%">
      <rect x="7" y="24" width="14" height="3.2" rx="1.2" fill="#1E293B"/>
      <line x1="11.5" y1="6" x2="11.5" y2="25" stroke="#1E293B" stroke-width="2.6" stroke-linecap="round"/>
      <polygon points="11.5,5.5 26,11.8 11.5,18.2" fill="#E11D2E"/>
      <polygon points="12.5,7 22,11.4 12.5,12.2" fill="#FF8F97" fill-opacity="0.45"/>
    </svg>`;
  }

  function classicFlagSvg() {
    return `<svg viewBox="0 0 32 32" width="76%" height="76%">
      <rect x="6" y="23" width="20" height="3.8" fill="#000"/>
      <rect x="10" y="20" width="12" height="3.5" fill="#000"/>
      <rect x="15" y="6" width="2.6" height="15" fill="#000"/>
      <polygon points="17.5,5.5 6.5,11.2 17.5,17" fill="#FF0000"/>
    </svg>`;
  }

  function stopwatchSvg() {
    return `<svg viewBox="0 0 28 28" fill="none" stroke="#FFFFFF" stroke-width="2.2" stroke-linecap="round">
      <circle cx="14" cy="16" r="9.5"/>
      <line x1="11" y1="3.5" x2="17" y2="3.5"/>
      <line x1="14" y1="16" x2="14" y2="10.5"/>
      <line x1="14" y1="16" x2="18.5" y2="16"/>
    </svg>`;
  }

  function computeCellSize(game, containerW, containerH, isClassic) {
    if (isClassic) {
      const target = (game.width <= 12 && game.height <= 12) ? 26
        : (game.width <= 20 && game.height <= 18) ? 24
        : 22;
      const availW = Math.max(160, window.innerWidth - 28);
      const availH = Math.max(160, window.innerHeight - 140);
      return Math.floor(Math.max(16, Math.min(target, availW / game.width, availH / game.height)));
    }
    const gap = game.width >= 24 ? 1.8 : 2.5;
    const padX = 290;
    const padY = 115;
    const availW = Math.max(240, containerW - padX);
    const availH = Math.max(220, containerH - padY);
    const cw = (availW - gap * (game.width - 1)) / game.width;
    const ch = (availH - gap * (game.height - 1)) / game.height;
    return Math.floor(Math.max(18, Math.min(54, Math.min(cw, ch))));
  }

  function buildCellVisual(c, game, isClassic, isDarkSlate, cellPx, isNewReveal, isNewFlag) {
    const tileClass = isClassic ? "mine-tile-classic" : "mine-tile-modern";
    const numPrefix = isClassic ? "cnum-" : "mnum-";
    let cls = tileClass;
    let inner = "";
    let sig = "H";
    if (c.state === "Revealed") {
      cls += " revealed";
      if (isNewReveal) cls += " just-revealed";
      if (c.triggered_mine) cls += " exploded";
      if (c.has_mine) {
        sig = c.triggered_mine ? "RX" : "RM";
        inner = mineSvg(isClassic ? "#000000" : "#18181B", isClassic ? "72%" : "64%");
      } else if (c.adjacent > 0) {
        sig = `R${c.adjacent}`;
        cls += ` ${numPrefix}${c.adjacent}`;
        inner = String(c.adjacent);
      } else {
        sig = "R0";
      }
    } else if (c.state === "Flagged") {
      const wrongFlag = game.status === "Lost" && !c.has_mine;
      sig = wrongFlag ? "FX" : "F";
      cls += " flagged";
      if (isNewFlag) cls += " just-flagged";
      inner = (isClassic ? classicFlagSvg() : modernFlagSvg()) +
        (wrongFlag ? `<span style="position:absolute;color:#EF4444;font-size:${Math.round(cellPx * 0.72)}px;line-height:1;font-weight:900">✕</span>` : "");
    } else if (c.state === "Questioned") {
      sig = "Q";
      inner = `<span style="color:${isDarkSlate ? "#FFF" : "#0F2647"}">?</span>`;
    }
    return { sig, cls, inner };
  }

  function render(container, state, send) {
    latestState = state;
    latestSend = send;
    const game = state.minesweeper;
    const theme = state.settings.minesweeper_theme;
    const isClassic = theme === "ClassicGray";
    const isDarkSlate = theme === "DarkSlate";

    const diffKey = typeof game.difficulty === "string" ? game.difficulty : "Custom";
    const sidebarW = document.body.classList.contains("game-compact-mode") ? 0 : 224;
    const cellPx = computeCellSize(game, window.innerWidth - sidebarW, window.innerHeight - 40, isClassic);
    const fontPx = Math.round(cellPx * (isClassic ? 0.64 : 0.58));

    const boardSig = `${game.width}x${game.height}_${game.mine_count}_${theme}`;
    const sameBoard = boardSig === prevBoardSig && game.status !== "Ready";
    const sameSig = boardSig === prevBoardSig;
    const nextRevealedSet = new Set();
    const nextFlaggedSet = new Set();

    const endState = game.status === "Won" || game.status === "Lost" ? game.status : "Active";
    const shellKey = `${game.width}x${game.height}_${theme}_${cellPx}_${showCustom ? 1 : 0}_${showClassicMenu ? 1 : 0}_${endState}_${state.settings.minesweeper_question_marks ? 1 : 0}`;

    // FAST PATH: Incremental O(changed tiles) DOM patching — zero full-grid teardown or GPU stall!
    if (
      container.firstElementChild &&
      container.dataset.shellKey === shellKey &&
      tileEls.length === game.width * game.height
    ) {
      const total = game.width * game.height;
      for (let idx = 0; idx < total; idx++) {
        const c = game.cells[idx];
        const isRev = c.state === "Revealed";
        const isFlg = c.state === "Flagged";
        if (isRev) nextRevealedSet.add(idx);
        if (isFlg) nextFlaggedSet.add(idx);
        const vis = buildCellVisual(
          c, game, isClassic, isDarkSlate, cellPx,
          isRev && sameBoard && !prevRevealedSet.has(idx),
          isFlg && !isClassic && sameSig && !prevFlaggedSet.has(idx),
        );
        const tile = tileEls[idx];
        if (tile.dataset.sig !== vis.sig) {
          tile.dataset.sig = vis.sig;
          tile.className = vis.cls;
          tile.innerHTML = vis.inner;
        }
      }
      prevBoardSig = boardSig;
      prevRevealedSet = nextRevealedSet;
      prevFlaggedSet = nextFlaggedSet;

      if (game.remainingMines !== lastRenderedRemaining) {
        lastRenderedRemaining = game.remainingMines;
        if (isClassic) {
          const led = container.querySelector("#mine-classic-remaining");
          if (led) led.innerHTML = renderLedDigits(game.remainingMines);
        } else {
          const rem = container.querySelector("#mine-modern-remaining");
          if (rem) rem.textContent = String(game.remainingMines).padStart(2, "0");
        }
      }
      if (game.status !== lastRenderedStatus) {
        lastRenderedStatus = game.status;
        const smiley = container.querySelector("#mine-smiley");
        if (smiley) smiley.innerHTML = isClassic ? classicSmileySvg(game.status, false) : modernSmileySvg(game.status, false);
      }
      if (!isClassic) {
        if (game.flag_mode !== lastRenderedFlagMode) {
          lastRenderedFlagMode = game.flag_mode;
          const fb = container.querySelector("[data-m-flag-mode]");
          if (fb) {
            fb.classList.toggle("active", game.flag_mode);
            const sp = fb.querySelector("span");
            if (sp) sp.textContent = game.flag_mode ? "Flag: ON" : "Flag";
          }
        }
        if (diffKey !== lastRenderedDiffKey) {
          lastRenderedDiffKey = diffKey;
          container.querySelectorAll("[data-m-diff]").forEach((b) => {
            b.classList.toggle("active", b.dataset.mDiff === diffKey);
          });
        }
        if (game.is_daily !== lastRenderedDaily) {
          lastRenderedDaily = game.is_daily;
          container.querySelector("[data-m-daily]")?.classList.toggle("active", game.is_daily);
        }
      }
      updateTimer(game.elapsed_secs);
      return;
    }

    container.dataset.shellKey = shellKey;

    const toolbar = isClassic ? "" : `
      <div class="mine-toolbar">
        <div class="mine-toolbar-group">
          <button class="mine-pill ${diffKey === "Easy" ? "active" : ""}" data-m-diff="Easy">Easy 9×9</button>
          <button class="mine-pill ${diffKey === "Medium" ? "active" : ""}" data-m-diff="Medium">Medium 16×16</button>
          <button class="mine-pill ${diffKey === "Expert" ? "active" : ""}" data-m-diff="Expert">Expert 30×16</button>
          <button class="mine-pill ${diffKey === "Custom" || showCustom ? "active" : ""}" data-m-custom-toggle>Custom</button>
        </div>
        <div class="mine-toolbar-group">
          <div class="mine-segmented" title="Switch between Windows 11 Modern and Windows 95/XP Classic Minesweeper">
            <button class="mine-pill active" data-m-style="ModernBlue">Modern Win11</button>
            <button class="mine-pill" data-m-style="ClassicGray">Classic XP</button>
          </div>
          <button class="mine-pill ${game.flag_mode ? "active" : ""}" data-m-flag-mode>${ICON_FLAG}<span>${game.flag_mode ? "Flag: ON" : "Flag"}</span></button>
          <button class="mine-pill" data-m-new>${ICON_NEW}<span>New</span></button>
          <button class="mine-pill ${game.is_daily ? "active" : ""}" data-m-daily>${ICON_CAL}<span>Daily</span></button>
        </div>
      </div>
      ${showCustom ? `
      <div class="mine-custom-bar">
        <label>Width (5–30): <input id="mc-w" value="${customW}" /></label>
        <label>Height (5–24): <input id="mc-h" value="${customH}" /></label>
        <label>Mines: <input id="mc-m" value="${customM}" /></label>
        <button class="btn-accent" id="mc-apply" style="padding:5px 14px;font-size:12.5px">Apply & Play</button>
      </div>` : ""}
    `;

    let cellsHtml = "";
    for (let y = 0; y < game.height; y++) {
      for (let x = 0; x < game.width; x++) {
        const idx = y * game.width + x;
        const c = game.cells[idx];
        const isRev = c.state === "Revealed";
        const isFlg = c.state === "Flagged";
        if (isRev) nextRevealedSet.add(idx);
        if (isFlg) nextFlaggedSet.add(idx);
        const vis = buildCellVisual(
          c, game, isClassic, isDarkSlate, cellPx,
          isRev && sameBoard && !prevRevealedSet.has(idx),
          isFlg && !isClassic && sameSig && !prevFlaggedSet.has(idx),
        );
        cellsHtml += `<div class="${vis.cls}" data-sig="${vis.sig}" data-mx="${x}" data-my="${y}" style="width:${cellPx}px;height:${cellPx}px;font-size:${fontPx}px">${vis.inner}</div>`;
      }
    }
    prevBoardSig = boardSig;
    prevRevealedSet = nextRevealedSet;
    prevFlaggedSet = nextFlaggedSet;
    lastRenderedStatus = game.status;
    lastRenderedRemaining = game.remainingMines;
    lastRenderedFlagMode = game.flag_mode;
    lastRenderedDiffKey = diffKey;
    lastRenderedDaily = game.is_daily;

    let bodyHtml = "";
    if (isClassic) {
      const qMarks = !!state.settings.minesweeper_question_marks;
      bodyHtml = `
        <div class="mine-classic-stage">
          <div class="classic-menubar">
            <button class="classic-menu-btn ${showClassicMenu ? "open" : ""}" id="classic-menu-game" type="button">Game</button>
            <button class="classic-menu-btn" id="classic-menu-modern" type="button" title="Switch back to WinGame Modern UI">Modern UI</button>
            ${showClassicMenu ? `
              <div class="classic-menu-dropdown" id="classic-game-dropdown">
                <button class="classic-menu-item" data-m-new><span class="cm-check"></span><span>New</span><span class="cm-key">⌘N</span></button>
                <div class="classic-menu-sep"></div>
                <button class="classic-menu-item" data-m-diff="Easy"><span class="cm-check">${diffKey === "Easy" ? "✓" : ""}</span><span>Beginner (9×9)</span></button>
                <button class="classic-menu-item" data-m-diff="Medium"><span class="cm-check">${diffKey === "Medium" ? "✓" : ""}</span><span>Intermediate (16×16)</span></button>
                <button class="classic-menu-item" data-m-diff="Expert"><span class="cm-check">${diffKey === "Expert" ? "✓" : ""}</span><span>Expert (30×16)</span></button>
                <button class="classic-menu-item" data-m-custom-toggle><span class="cm-check">${diffKey === "Custom" ? "✓" : ""}</span><span>Custom…</span></button>
                <div class="classic-menu-sep"></div>
                <button class="classic-menu-item" id="classic-toggle-marks"><span class="cm-check">${qMarks ? "✓" : ""}</span><span>Marks (?)</span></button>
                <button class="classic-menu-item" data-m-flag-mode><span class="cm-check">${game.flag_mode ? "✓" : ""}</span><span>Flag Mode</span></button>
                <div class="classic-menu-sep"></div>
                <button class="classic-menu-item" data-m-daily><span class="cm-check">${game.is_daily ? "✓" : ""}</span><span>Daily Challenge</span></button>
              </div>` : ""}
          </div>
          <div class="classic-cabinet">
            <div class="classic-header">
              ${renderLed(game.remainingMines, "mine-classic-remaining")}
              <button class="classic-smiley-btn" id="mine-smiley" title="New Game">
                ${classicSmileySvg(game.status, pressingBoard)}
              </button>
              <div class="classic-led-box" id="mine-classic-timer">${String(Math.max(0, Math.min(999, game.elapsed_secs))).padStart(3, "0").split("").map(sevenSegDigitSvg).join("")}</div>
            </div>
            <div class="classic-grid-well">
              <div class="classic-grid" id="mine-grid" style="grid-template-columns:repeat(${game.width}, ${cellPx}px)">
                ${cellsHtml}
              </div>
            </div>
          </div>
          ${showCustom ? `
          <div class="classic-custom-overlay">
            <div class="classic-custom-dialog">
              <div class="classic-custom-title">Custom Field</div>
              <label><span>Height (5–24):</span><input id="mc-h" value="${customH}" /></label>
              <label><span>Width (5–30):</span><input id="mc-w" value="${customW}" /></label>
              <label><span>Mines:</span><input id="mc-m" value="${customM}" /></label>
              <div class="classic-custom-actions">
                <button class="classic-dialog-btn" id="mc-apply">OK</button>
                <button class="classic-dialog-btn" id="mc-cancel">Cancel</button>
              </div>
            </div>
          </div>` : ""}
        </div>`;
    } else {
      const resultBlock = game.status === "Won"
        ? `<div class="mine-result-card won">
             <strong style="color:#4ADE80;font-size:18px">You Won!</strong>
             <span style="color:#CBD5E1;font-size:12.5px">Cleared in ${formatShortTime(game.elapsed_secs)}</span>
             <button class="btn-accent" data-m-new style="margin-top:6px">Play Again</button>
           </div>`
        : game.status === "Lost"
        ? `<div class="mine-result-card lost">
             <strong style="color:#F87171;font-size:18px">Boom!</strong>
             <span style="color:#CBD5E1;font-size:12.5px">Hit a mine — try again</span>
             <button class="btn-accent" data-m-new style="margin-top:6px">Try Again</button>
           </div>`
        : `<div class="mine-hud-tips">Click: Reveal / Chord<br/>Right-click, Ctrl+Click, or F: Flag</div>`;

      bodyHtml = `
        <div class="mine-modern-body">
          <div class="mine-modern-stage ${isDarkSlate ? "dark-slate" : ""}">
            <div class="mine-modern-frame">
              <div class="mine-modern-grid" id="mine-grid" style="grid-template-columns:repeat(${game.width}, ${cellPx}px)">
                ${cellsHtml}
              </div>
            </div>
          </div>
          <aside class="mine-modern-hud">
            <button class="modern-smiley-btn" id="mine-smiley" title="New Game">
              ${modernSmileySvg(game.status, pressingBoard)}
            </button>
            <div class="modern-hud-stat">
              ${mineSvg("#FFFFFF", "28px")}
              <span id="mine-modern-remaining">${String(game.remainingMines).padStart(2, "0")}</span>
            </div>
            <div class="modern-hud-stat">
              ${stopwatchSvg()}
              <span id="mine-modern-timer">${formatShortTime(game.elapsed_secs)}</span>
            </div>
            ${resultBlock}
          </aside>
        </div>`;
    }

    container.innerHTML = `<div class="mine-shell">${toolbar}${bodyHtml}</div>`;
    const grid = container.querySelector("#mine-grid");
    tileEls = grid ? Array.from(grid.children) : [];

    // Wire classic XP menu bar ("Game" dropdown + "Modern UI" switch) using live state
    container.querySelector("#classic-menu-game")?.addEventListener("click", (e) => {
      e.stopPropagation();
      showClassicMenu = !showClassicMenu;
      render(container, latestState, latestSend);
    });
    container.querySelector("#classic-menu-modern")?.addEventListener("click", () => {
      showClassicMenu = false;
      showCustom = false;
      latestSend({ type: "setMinesweeperTheme", theme: "ModernBlue" });
    });
    container.querySelector("#classic-toggle-marks")?.addEventListener("click", () => {
      showClassicMenu = false;
      latestSend({ type: "setQuestionMarks", value: !latestState.settings.minesweeper_question_marks });
    });
    if (showClassicMenu) {
      container.querySelector(".classic-cabinet")?.addEventListener("mousedown", () => {
        showClassicMenu = false;
        render(container, latestState, latestSend);
      }, { once: true });
    }

    // Wire toolbar & menu controls (reading live latestState / latestSend)
    container.querySelectorAll("[data-m-diff]").forEach((el) => {
      el.addEventListener("click", () => {
        showClassicMenu = false;
        showCustom = false;
        latestSend({ type: "mineNew", difficulty: el.dataset.mDiff });
      });
    });
    container.querySelectorAll("[data-m-style]").forEach((el) => {
      el.addEventListener("click", () => {
        showClassicMenu = false;
        showCustom = false;
        latestSend({ type: "setMinesweeperTheme", theme: el.dataset.mStyle });
      });
    });
    container.querySelector("[data-m-custom-toggle]")?.addEventListener("click", () => {
      showClassicMenu = false;
      showCustom = !showCustom;
      render(container, latestState, latestSend);
    });
    container.querySelector("[data-m-flag-mode]")?.addEventListener("click", () => {
      showClassicMenu = false;
      latestSend({ type: "mineToggleFlagMode" });
    });
    container.querySelectorAll("[data-m-new]").forEach((el) => {
      el.addEventListener("click", () => {
        showClassicMenu = false;
        latestSend({ type: "mineNew", difficulty: latestState.minesweeper.difficulty });
      });
    });
    container.querySelector("[data-m-daily]")?.addEventListener("click", () => {
      showClassicMenu = false;
      latestSend({ type: "mineDaily" });
    });
    container.querySelector("#mine-smiley")?.addEventListener("click", () =>
      latestSend({ type: "mineNew", difficulty: latestState.minesweeper.difficulty })
    );

    if (showCustom) {
      const wIn = container.querySelector("#mc-w");
      const hIn = container.querySelector("#mc-h");
      const mIn = container.querySelector("#mc-m");
      wIn?.addEventListener("input", (e) => (customW = e.target.value));
      hIn?.addEventListener("input", (e) => (customH = e.target.value));
      mIn?.addEventListener("input", (e) => (customM = e.target.value));
      container.querySelector("#mc-cancel")?.addEventListener("click", () => {
        showCustom = false;
        render(container, latestState, latestSend);
      });
      container.querySelector("#mc-apply")?.addEventListener("click", () => {
        showCustom = false;
        latestSend({
          type: "mineNew",
          difficulty: {
            Custom: {
              width: parseInt(customW, 10) || 16,
              height: parseInt(customH, 10) || 16,
              mines: parseInt(customM, 10) || 40,
            },
          },
        });
      });
    }

    // Wire grid pointer events once per shell (zero per-click listener churn!)
    const smileyBtn = container.querySelector("#mine-smiley");
    if (grid) {
      grid.addEventListener("mouseover", (e) => {
        const tile = e.target.closest("[data-mx]");
        hoveredCell = tile ? [Number(tile.dataset.mx), Number(tile.dataset.my)] : null;
      });
      grid.addEventListener("mouseleave", () => {
        hoveredCell = null;
        if (pressingBoard) {
          pressingBoard = false;
          if (smileyBtn && latestState) {
            const st = latestState.minesweeper.status;
            smileyBtn.innerHTML = isClassic ? classicSmileySvg(st, false) : modernSmileySvg(st, false);
          }
        }
      });
      grid.addEventListener("mousedown", (e) => {
        const tile = e.target.closest("[data-mx]");
        if (!tile) return;
        if (e.button === 2) {
          e.preventDefault();
          latestSend({ type: "mineFlag", x: Number(tile.dataset.mx), y: Number(tile.dataset.my) });
          return;
        }
        if (e.button === 0 && !tile.classList.contains("revealed")) {
          pressingBoard = true;
          if (smileyBtn && latestState) {
            const st = latestState.minesweeper.status;
            smileyBtn.innerHTML = isClassic ? classicSmileySvg(st, true) : modernSmileySvg(st, true);
          }
        }
      });
      grid.addEventListener("mouseup", (e) => {
        if (e.button !== 0) return;
        if (pressingBoard) {
          pressingBoard = false;
          if (smileyBtn && latestState) {
            const st = latestState.minesweeper.status;
            smileyBtn.innerHTML = isClassic ? classicSmileySvg(st, false) : modernSmileySvg(st, false);
          }
        }
        const tile = e.target.closest("[data-mx]");
        if (!tile) return;
        const x = Number(tile.dataset.mx);
        const y = Number(tile.dataset.my);
        if (latestState.minesweeper.flag_mode || e.ctrlKey) {
          latestSend({ type: "mineFlag", x, y });
        } else {
          latestSend({ type: "mineReveal", x, y });
        }
      });
      grid.addEventListener("contextmenu", (e) => e.preventDefault());
    }
  }

  function flagHovered(send) {
    if (hoveredCell) {
      send({ type: "mineFlag", x: hoveredCell[0], y: hoveredCell[1] });
      return true;
    }
    return false;
  }

  return { render, flagHovered, updateTimer };
})();
