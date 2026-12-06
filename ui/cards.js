// High-DPI Classic Engraved Playing Cards (Unified across Klondike, Spider & FreeCell)
window.WinCards = (() => {
  let uidCounter = 0;

  const RANK_LABELS = {
    1: "A", 2: "2", 3: "3", 4: "4", 5: "5", 6: "6", 7: "7",
    8: "8", 9: "9", 10: "10", 11: "J", 12: "Q", 13: "K",
  };

  function suitColor(suit, fourColor) {
    if (fourColor) {
      if (suit === "Hearts") return "#D41922";
      if (suit === "Diamonds") return "#0B62D6";
      if (suit === "Clubs") return "#137A37";
      return "#141821";
    }
    return suit === "Hearts" || suit === "Diamonds" ? "#D41922" : "#141821";
  }

  function suitPath(suit, cx, cy, size, color) {
    const s = (size / 24).toFixed(3);
    let inner = "";
    if (suit === "Diamonds") {
      inner = `<polygon points="0,-11.8 9.0,0 0,11.8 -9.0,0"/>`;
    } else if (suit === "Hearts") {
      inner = `<path d="M 0 11.2 C -13.6 2 -12.6 -11.4 0 -3.5 C 12.6 -11.4 13.6 2 0 11.2 Z"/>`;
    } else if (suit === "Spades") {
      inner = `<path d="M 0 -11.8 C 13 -1 12.2 8.4 0 4 C -12.2 8.4 -13 -1 0 -11.8 Z"/><path d="M 0 2.5 L 4.3 11.6 L -4.3 11.6 Z"/>`;
    } else {
      inner = `<circle cx="0" cy="-5.2" r="5.1"/><circle cx="-5.3" cy="1.6" r="5.1"/><circle cx="5.3" cy="1.6" r="5.1"/><circle cx="0" cy="0.5" r="3.4"/><path d="M 0 1.4 L 4.3 11.6 L -4.3 11.6 Z"/>`;
    }
    return `<g transform="translate(${cx.toFixed(1)},${cy.toFixed(1)}) scale(${s})" fill="${color}">${inner}</g>`;
  }

  function slotMarkSvg(type, suit) {
    if (type === "Suit") {
      return `<svg class="card-slot-mark" viewBox="0 0 64 64">${suitPath(suit, 32, 32, 48, "#FFFFFF")}</svg>`;
    }
    if (type === "Spider") {
      return `<svg class="card-slot-mark spider-mark" viewBox="0 0 64 64" fill="#0A3A1B" stroke="#0A3A1B" stroke-linecap="round" stroke-linejoin="round">
        <ellipse cx="32" cy="39" rx="7.5" ry="9" stroke="none"/>
        <circle cx="32" cy="25" r="4.6" stroke="none"/>
        <g fill="none" stroke-width="2.4">
          <path d="M27 27 L17 18 L12 10"/><path d="M37 27 L47 18 L52 10"/>
          <path d="M25 32 L13 28 L8 21"/><path d="M39 32 L51 28 L56 21"/>
          <path d="M25 38 L13 41 L9 49"/><path d="M39 38 L51 41 L55 49"/>
          <path d="M27 44 L19 51 L15 58"/><path d="M37 44 L45 51 L49 58"/>
        </g></svg>`;
    }
    if (type === "Recycle") {
      return `<svg class="card-slot-mark" viewBox="0 0 64 64" fill="none" stroke="#FFFFFF" stroke-width="4.5" stroke-linecap="round">
        <path d="M46 32 A14 14 0 1 1 40 20"/><polyline points="32,21 42,21 42,11"/>
      </svg>`;
    }
    return "";
  }

  function crownSvg() {
    const id = `fcCrown_${++uidCounter}`;
    return `<svg viewBox="0 0 64 64" width="66%" height="66%" aria-hidden="true">
      <defs>
        <linearGradient id="${id}" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#F7E382"/>
          <stop offset="52%" stop-color="#D7AF38"/>
          <stop offset="100%" stop-color="#A67E1E"/>
        </linearGradient>
      </defs>
      <circle cx="11" cy="21" r="2.8" fill="url(#${id})"/>
      <circle cx="32" cy="14" r="3.2" fill="url(#${id})"/>
      <circle cx="53" cy="21" r="2.8" fill="url(#${id})"/>
      <path d="M 14 44 L 11.5 25 L 23.5 34.5 L 32 18.5 L 40.5 34.5 L 52.5 25 L 50 44 Z" fill="url(#${id})"/>
      <rect x="14" y="46.5" width="36" height="4.8" rx="1.6" fill="url(#${id})"/>
    </svg>`;
  }

  function buildAceCenter(suit, ink) {
    if (suit === "Spades") {
      return `
        ${suitPath("Spades", 80, 112, 76, ink)}
        <path d="M 80 86 C 85 95 85 104 80 111 C 75 104 75 95 80 86 Z" fill="#FFFFFF" fill-opacity="0.16"/>`;
    }
    return suitPath(suit, 80, 112, 66, ink);
  }

  // Classic Standard French/Bicycle Pip Layouts — top pips rise cleanly to y=38 so cascades show bold pips!
  function buildPipGrid(suit, val, ink) {
    const pipSz = val <= 4 ? 32 : val <= 7 ? 30 : 27;
    const lx = 55, cx = 80, rx = 105;
    const layouts = {
      2: [[cx, 44, 0], [cx, 180, 1]],
      3: [[cx, 40, 0], [cx, 112, 0], [cx, 184, 1]],
      4: [[lx, 42, 0], [rx, 42, 0], [lx, 182, 1], [rx, 182, 1]],
      5: [[lx, 42, 0], [rx, 42, 0], [cx, 112, 0], [lx, 182, 1], [rx, 182, 1]],
      6: [[lx, 40, 0], [rx, 40, 0], [lx, 112, 0], [rx, 112, 0], [lx, 184, 1], [rx, 184, 1]],
      7: [[lx, 40, 0], [rx, 40, 0], [cx, 76, 0], [lx, 112, 0], [rx, 112, 0], [lx, 184, 1], [rx, 184, 1]],
      8: [[lx, 40, 0], [rx, 40, 0], [cx, 76, 0], [lx, 112, 0], [rx, 112, 0], [cx, 148, 1], [lx, 184, 1], [rx, 184, 1]],
      9: [[lx, 38, 0], [rx, 38, 0], [lx, 86, 0], [rx, 86, 0], [cx, 112, 0], [lx, 138, 1], [rx, 138, 1], [lx, 186, 1], [rx, 186, 1]],
      10: [[lx, 38, 0], [rx, 38, 0], [cx, 62, 0], [lx, 86, 0], [rx, 86, 0], [lx, 138, 1], [rx, 138, 1], [cx, 162, 1], [lx, 186, 1], [rx, 186, 1]],
    };
    return (layouts[val] || []).map(([px, py, inv]) => {
      const p = suitPath(suit, px, py, pipSz, ink);
      return inv ? `<g transform="rotate(180 ${px} ${py})">${p}</g>` : p;
    }).join("");
  }

  // Authentic High-DPI Engraved Classical Bicycle Court Panels (K, Q, J)
  function courtImageHref(suit, rank) {
    const tone = suit === "Hearts" || suit === "Diamonds" ? "red" : "black";
    const name = rank === 13 ? "king" : rank === 12 ? "queen" : "jack";
    return `assets/court_${name}_${tone}.jpg`;
  }

  function buildCourtArt(suit, rank, ink) {
    const href = courtImageHref(suit, rank);
    return `
      <image href="${href}" x="30" y="20" width="100" height="184" preserveAspectRatio="xMidYMid slice"/>
      <rect x="30" y="20" width="100" height="184" fill="none" stroke="#1A202C" stroke-width="1.35"/>
      <circle cx="42" cy="36" r="10.5" fill="#FFFFFF" fill-opacity="0.90"/>
      ${suitPath(suit, 42, 36, 16.5, ink)}
      <g transform="rotate(180 118 188)">
        <circle cx="118" cy="188" r="10.5" fill="#FFFFFF" fill-opacity="0.90"/>
        ${suitPath(suit, 118, 188, 16.5, ink)}
      </g>`;
  }

  // Unified Classic Playing Card Face — ONLY Top-Left & Inverted Bottom-Right Stacked Indices (EXACT Demo Match!)
  const faceTemplateCache = new Map();
  function cardFaceSvg(card, fourColor) {
    const key = `${card.suit}_${card.rank}_${fourColor ? 1 : 0}`;
    let tpl = faceTemplateCache.get(key);
    if (!tpl) {
      const ink = suitColor(card.suit, fourColor);
      const label = RANK_LABELS[card.rank] || "?";
      const isTen = card.rank === 10;
      const fontSize = isTen ? 22 : 26;

      let center = "";
      if (card.rank === 1) center = buildAceCenter(card.suit, ink);
      else if (card.rank >= 11) center = buildCourtArt(card.suit, card.rank, ink);
      else center = buildPipGrid(card.suit, card.rank, ink);

      const indexBlock = `
        <text x="15.5" y="30" text-anchor="middle" fill="${ink}" font-family="Segoe UI Variable, Segoe UI, SF Pro Display, Helvetica Neue, Arial, sans-serif" font-size="${fontSize}" font-weight="800" letter-spacing="${isTen ? "-1.8" : "0"}">${label}</text>
        ${suitPath(card.suit, 15.5, 45.5, 15, ink)}`;

      tpl = `<svg viewBox="0 0 160 224" xmlns="http://www.w3.org/2000/svg">
        <rect width="160" height="224" fill="#FFFFFF"/>
        ${center}
        ${indexBlock}
        <g transform="rotate(180 80 112)">${indexBlock}</g>
      </svg>`;
      faceTemplateCache.set(key, tpl);
    }
    return tpl;
  }

  // Ornate Classic Blue Diamond Filigree Back (EXACT Match to Klondike & Spider Demos!)
  const backTemplateCache = new Map();
  function cardBackSvg(style) {
    let tpl = backTemplateCache.get(style);
    if (!tpl) {
      let inner = "";
      if (style === "Win11Bloom") {
        inner = `
          <defs>
            <linearGradient id="__BG1__" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stop-color="#64CCFF"/>
              <stop offset="48%" stop-color="#1570D8"/>
              <stop offset="100%" stop-color="#072B73"/>
            </linearGradient>
            <radialGradient id="__BG2__" cx="50%" cy="46%" r="58%">
              <stop offset="0%" stop-color="#A6ECFF" stop-opacity="0.88"/>
              <stop offset="60%" stop-color="#197AE8" stop-opacity="0.32"/>
              <stop offset="100%" stop-color="#06225C" stop-opacity="0"/>
            </radialGradient>
            <clipPath id="__BCLIP__"><rect x="9" y="9" width="142" height="206" rx="5"/></clipPath>
          </defs>
          <rect x="9" y="9" width="142" height="206" rx="5" fill="url(#__BG1__)"/>
          <g clip-path="url(#__BCLIP__)">
            <circle cx="80" cy="108" r="78" fill="url(#__BG2__)"/>
            <path d="M 18 180 C 34 86 92 48 136 96 C 156 118 144 174 96 198 Z" fill="#0B53BE" fill-opacity="0.80"/>
            <path d="M 46 194 C 66 100 116 68 150 124 C 160 142 144 190 104 206 Z" fill="#52C8FF" fill-opacity="0.54"/>
            <path d="M 8 160 C 34 96 86 80 114 132 C 130 162 100 204 50 206 Z" fill="#062E82" fill-opacity="0.72"/>
          </g>
          <rect x="14" y="14" width="132" height="196" rx="3.5" fill="none" stroke="#FFFFFF" stroke-opacity="0.38" stroke-width="1.3"/>`;
      } else if (style === "CrimsonClassic") {
        inner = `
          <defs>
            <linearGradient id="__BG1__" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stop-color="#C81E2B"/>
              <stop offset="55%" stop-color="#991B1B"/>
              <stop offset="100%" stop-color="#5E1015"/>
            </linearGradient>
          </defs>
          <rect x="9" y="9" width="142" height="206" rx="5" fill="url(#__BG1__)"/>
          <rect x="15" y="15" width="130" height="194" rx="3.5" fill="none" stroke="#FCD34D" stroke-opacity="0.82" stroke-width="1.6"/>
          <polygon points="80,58 122,112 80,166 38,112" fill="#7F1D1D" stroke="#FDE68A" stroke-width="2"/>
          <polygon points="80,80 104,112 80,144 56,112" fill="#F59E0B" fill-opacity="0.40" stroke="#FCD34D" stroke-width="1.5"/>`;
      } else {
        // Classic Intricate Blue Diamond Lattice Back (Matches Klondike & Spider Demos!)
        let lattice = "";
        for (let step = -180; step <= 320; step += 11) {
          lattice += `<line x1="${step}" y1="10" x2="${step + 180}" y2="214" stroke="#6CC4FF" stroke-opacity="0.28" stroke-width="1"/>`;
          lattice += `<line x1="${step}" y1="214" x2="${step + 180}" y2="10" stroke="#6CC4FF" stroke-opacity="0.28" stroke-width="1"/>`;
        }
        inner = `
          <defs>
            <linearGradient id="__BG1__" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stop-color="#1E7BE0"/>
              <stop offset="50%" stop-color="#115CC0"/>
              <stop offset="100%" stop-color="#093E94"/>
            </linearGradient>
            <clipPath id="__BCLIP__"><rect x="13" y="13" width="134" height="198" rx="3"/></clipPath>
          </defs>
          <rect x="8" y="8" width="144" height="208" rx="5" fill="url(#__BG1__)"/>
          <rect x="12" y="12" width="136" height="200" rx="3.5" fill="none" stroke="#D8F0FF" stroke-opacity="0.88" stroke-width="1.5"/>
          <g clip-path="url(#__BCLIP__)">
            ${lattice}
            <polygon points="80,16 144,112 80,208 16,112" fill="none" stroke="#8AD0FF" stroke-opacity="0.42" stroke-width="1.4"/>
          </g>
          <rect x="16" y="16" width="128" height="192" rx="2.5" fill="none" stroke="#85CEFF" stroke-opacity="0.62" stroke-width="1.1"/>
          <polygon points="80,62 122,112 80,162 38,112" fill="#0B47A1" stroke="#BAE6FD" stroke-width="2"/>
          <polygon points="80,66 118,112 80,112 42,112" fill="#38BDF8" fill-opacity="0.58"/>
          <polygon points="80,112 118,112 80,158 42,112" fill="#1D7CE8" fill-opacity="0.72"/>
          <polygon points="80,66 80,158 118,112" fill="#0C4DA8" fill-opacity="0.45"/>
          <polygon points="80,62 122,112 80,162 38,112" fill="none" stroke="#B6E4FF" stroke-width="1.8"/>`;
      }
      tpl = `<svg viewBox="0 0 160 224" width="320" height="448" xmlns="http://www.w3.org/2000/svg"><rect width="160" height="224" fill="#FFFFFF"/>${inner}</svg>`
        .replaceAll("__BG1__", `bg1_${style}`)
        .replaceAll("__BG2__", `bg2_${style}`)
        .replaceAll("__BCLIP__", `bc_${style}`);
      const svgUri = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(tpl)}`;
      backTemplateCache.set(style, svgUri);

      // Warm a crisp 2x Retina PNG bitmap ONCE per card-back style so WebKit CoreAnimation
      // blits a single shared GPU texture for all 50+ face-down & 3D dealing cards at 120fps!
      if (typeof Image !== "undefined" && typeof document !== "undefined") {
        const img = new Image();
        img.onload = () => {
          try {
            const c = document.createElement("canvas");
            c.width = 320;
            c.height = 448;
            const cx = c.getContext("2d");
            if (cx) {
              cx.drawImage(img, 0, 0, 320, 448);
              backTemplateCache.set(style, c.toDataURL("image/png"));
            }
          } catch (_) {
            // Keep fast SVG data-URI fallback
          }
        };
        img.src = svgUri;
      }
    }
    return `<img class="card-back-img" src="${backTemplateCache.get(style)}" draggable="false" alt="" />`;
  }

  // ---- 60fps Classic Windows Solitaire Bouncing Card Victory Cascade ----
  let cascadeRaf = null;
  function stopCascade() {
    if (cascadeRaf) {
      cancelAnimationFrame(cascadeRaf);
      cascadeRaf = null;
    }
    const canvas = document.getElementById("victory-canvas");
    if (canvas) {
      canvas.classList.add("hidden");
      const ctx = canvas.getContext("2d");
      if (ctx) ctx.clearRect(0, 0, canvas.width, canvas.height);
    }
  }

  function startCascade(fourColor) {
    stopCascade();
    const canvas = document.getElementById("victory-canvas");
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    canvas.width = window.innerWidth * dpr;
    canvas.height = window.innerHeight * dpr;
    canvas.style.width = `${window.innerWidth}px`;
    canvas.style.height = `${window.innerHeight}px`;
    canvas.classList.remove("hidden");
    const ctx = canvas.getContext("2d");
    ctx.scale(dpr, dpr);

    const suits = ["Spades", "Hearts", "Diamonds", "Clubs"];
    const cardW = 86;
    const cardH = 120;
    const particles = [];
    let frame = 0;
    let rank = 13;
    let sIdx = 0;

    function drawMiniCard(p) {
      ctx.save();
      ctx.fillStyle = "rgba(0,0,0,0.22)";
      ctx.beginPath();
      ctx.roundRect(p.x + 2, p.y + 3, cardW, cardH, 7);
      ctx.fill();

      ctx.fillStyle = "#FFFFFF";
      ctx.strokeStyle = "#CBD5E1";
      ctx.lineWidth = 1.2;
      ctx.beginPath();
      ctx.roundRect(p.x, p.y, cardW, cardH, 7);
      ctx.fill();
      ctx.stroke();

      const col = suitColor(p.suit, fourColor);
      ctx.fillStyle = col;
      ctx.font = "800 17px 'Segoe UI', 'Helvetica Neue', sans-serif";
      ctx.fillText(RANK_LABELS[p.rank], p.x + 7, p.y + 20);
      const sym = { Spades: "♠", Hearts: "♥", Diamonds: "♦", Clubs: "♣" }[p.suit];
      ctx.font = "700 14px sans-serif";
      ctx.fillText(sym, p.x + 8, p.y + 34);
      ctx.font = "700 34px sans-serif";
      ctx.textAlign = "center";
      ctx.fillText(sym, p.x + cardW / 2, p.y + cardH / 2 + 12);
      ctx.restore();
    }

    function step() {
      frame += 1;
      if (frame % 12 === 1 && rank >= 1) {
        const suit = suits[sIdx];
        const dir = (sIdx + rank) % 2 === 0 ? -1 : 1;
        particles.push({
          suit,
          rank,
          x: window.innerWidth * (0.42 + sIdx * 0.13),
          y: 95,
          vx: dir * (3.2 + Math.random() * 4.5),
          vy: -(3.5 + Math.random() * 4.5),
        });
        sIdx += 1;
        if (sIdx >= 4) { sIdx = 0; rank -= 1; }
      }

      ctx.fillStyle = "rgba(0, 0, 0, 0.015)";
      ctx.globalCompositeOperation = "destination-out";
      ctx.fillRect(0, 0, window.innerWidth, window.innerHeight);
      ctx.globalCompositeOperation = "source-over";

      for (let i = particles.length - 1; i >= 0; i--) {
        const p = particles[i];
        p.x += p.vx;
        p.y += p.vy;
        p.vy += 0.42;
        if (p.y + cardH > window.innerHeight - 10) {
          p.y = window.innerHeight - 10 - cardH;
          p.vy = -Math.abs(p.vy) * 0.78;
        }
        drawMiniCard(p);
        if (p.x < -cardW - 40 || p.x > window.innerWidth + 40) {
          particles.splice(i, 1);
        }
      }

      if (rank >= 1 || particles.length > 0) {
        cascadeRaf = requestAnimationFrame(step);
      } else {
        cascadeRaf = null;
      }
    }

    cascadeRaf = requestAnimationFrame(step);
  }

  // Pre-warm default blue diamond card back into a 2x Retina GPU PNG texture right on boot
  if (typeof window !== "undefined") {
    cardBackSvg("ClassicDiamond");
  }

  return {
    cardFaceSvg,
    cardBackSvg,
    slotMarkSvg,
    crownSvg,
    startCascade,
    stopCascade,
  };
})();
