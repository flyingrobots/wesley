const SDL_LINES = [
  { tokens: [{ t: 'scalar ', c: '#ff7a1a' }, { t: 'DateTime', c: '#7dd3fc' }] },
  { tokens: [] },
  {
    tokens: [
      { t: 'type ', c: '#ff7a1a' },
      { t: 'User ', c: '#f8fafc' },
      { t: '@wes_table', c: '#fbbf24' },
      { t: ' {', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '  id: ', c: '#cbd5e1' },
      { t: 'ID! ', c: '#7dd3fc' },
      { t: '@wes_pk', c: '#fbbf24' }
    ]
  },
  {
    tokens: [
      { t: '  email: ', c: '#cbd5e1' },
      { t: 'String! ', c: '#7dd3fc' },
      { t: '@wes_unique', c: '#fbbf24' }
    ]
  },
  {
    tokens: [
      { t: '  created_at: ', c: '#cbd5e1' },
      { t: 'DateTime!', c: '#7dd3fc' }
    ]
  },
  { tokens: [{ t: '}', c: '#94a3b8' }] },
  { tokens: [] },
  {
    tokens: [
      { t: 'type ', c: '#ff7a1a' },
      { t: 'Post ', c: '#f8fafc' },
      { t: '@wes_table', c: '#fbbf24' },
      { t: ' {', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '  id: ', c: '#cbd5e1' },
      { t: 'ID! ', c: '#7dd3fc' },
      { t: '@wes_pk', c: '#fbbf24' }
    ]
  },
  {
    tokens: [
      { t: '  user_id: ', c: '#cbd5e1' },
      { t: 'ID! ', c: '#7dd3fc' },
      { t: '@wes_fk', c: '#fbbf24' },
      { t: '(ref: ', c: '#94a3b8' },
      { t: '"User.id"', c: '#86efac' },
      { t: ')', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '  title: ', c: '#cbd5e1' },
      { t: 'String!', c: '#7dd3fc' }
    ]
  },
  {
    tokens: [
      { t: '  published: ', c: '#cbd5e1' },
      { t: 'Boolean!', c: '#7dd3fc' }
    ]
  },
  { tokens: [{ t: '}', c: '#94a3b8' }] }
];

const IR_LINES = [
  { tokens: [{ t: '{', c: '#94a3b8' }] },
  {
    tokens: [
      { t: '  "version"', c: '#7dd3fc' },
      { t: ': ', c: '#94a3b8' },
      { t: '"1.0.0"', c: '#fbbf24' },
      { t: ',', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '  "types"', c: '#7dd3fc' },
      { t: ': [', c: '#94a3b8' }
    ]
  },
  { tokens: [{ t: '    {', c: '#94a3b8' }] },
  {
    tokens: [
      { t: '      "name"', c: '#7dd3fc' },
      { t: ': ', c: '#94a3b8' },
      { t: '"Post"', c: '#86efac' },
      { t: ',', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '      "kind"', c: '#7dd3fc' },
      { t: ': ', c: '#94a3b8' },
      { t: '"OBJECT"', c: '#86efac' },
      { t: ',', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '      "directives"', c: '#7dd3fc' },
      { t: ': { ', c: '#94a3b8' },
      { t: '"wes_table"', c: '#fbbf24' },
      { t: ': ', c: '#94a3b8' },
      { t: 'true', c: '#ff7a1a' },
      { t: ' },', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '      "fields"', c: '#7dd3fc' },
      { t: ': [', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '        { ', c: '#94a3b8' },
      { t: '"name"', c: '#7dd3fc' },
      { t: ': ', c: '#94a3b8' },
      { t: '"id"', c: '#86efac' },
      { t: ', ', c: '#94a3b8' },
      { t: '"base"', c: '#7dd3fc' },
      { t: ': ', c: '#94a3b8' },
      { t: '"ID"', c: '#86efac' },
      { t: ' },', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '        { ', c: '#94a3b8' },
      { t: '"name"', c: '#7dd3fc' },
      { t: ': ', c: '#94a3b8' },
      { t: '"user_id"', c: '#86efac' },
      { t: ', ', c: '#94a3b8' },
      { t: '"fk"', c: '#7dd3fc' },
      { t: ': ', c: '#94a3b8' },
      { t: '"User.id"', c: '#fbbf24' },
      { t: ' }', c: '#94a3b8' }
    ]
  },
  { tokens: [{ t: '      ]', c: '#94a3b8' }] },
  { tokens: [{ t: '    }', c: '#94a3b8' }] },
  { tokens: [{ t: '  ]', c: '#94a3b8' }] },
  { tokens: [{ t: '}', c: '#94a3b8' }] }
];

const COLS = 24;
const ROWS = 16;
const TEX_W = 1024;
const TEX_H = 680;
const HIT_U = 0.56;
const HIT_V = 0.44;
const HUD_SDL_TEXT = 'Declare your shapes once, in GraphQL SDL.';
const HUD_IR_TEXT = 'WESLEY compiles your GraphQL SDL into JSON-IR.';

function clamp(v, min, max) {
  return v < min ? min : v > max ? max : v;
}

function lerp(a, b, t) {
  return a + (b - a) * t;
}

function createCodeTexture(title, badge, lines, accentColor) {
  const canvas = document.createElement('canvas');
  canvas.width = TEX_W;
  canvas.height = TEX_H;
  const ctx = canvas.getContext('2d');

  const bg = ctx.createLinearGradient(0, 0, TEX_W, TEX_H);
  bg.addColorStop(0, 'rgba(11, 15, 25, 0.96)');
  bg.addColorStop(1, 'rgba(6, 9, 15, 0.98)');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, TEX_W, TEX_H);

  ctx.strokeStyle = 'rgba(255, 255, 255, 0.04)';
  ctx.lineWidth = 1;
  for (let x = 0; x <= TEX_W; x += TEX_W / COLS) {
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, TEX_H);
    ctx.stroke();
  }
  for (let y = 0; y <= TEX_H; y += TEX_H / ROWS) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(TEX_W, y);
    ctx.stroke();
  }

  ctx.strokeStyle = accentColor;
  ctx.lineWidth = 4;
  ctx.strokeRect(2, 2, TEX_W - 4, TEX_H - 4);

  ctx.fillStyle = 'rgba(255, 255, 255, 0.035)';
  ctx.fillRect(0, 0, TEX_W, 56);

  ctx.font = '600 18px "JetBrains Mono", "SF Mono", ui-monospace, monospace';
  ctx.fillStyle = '#94a3b8';
  ctx.textBaseline = 'middle';
  ctx.fillText(title, 32, 29);

  ctx.font = '600 15px "JetBrains Mono", "SF Mono", ui-monospace, monospace';
  ctx.fillStyle = accentColor;
  const badgeW = ctx.measureText(badge).width;
  ctx.fillText(badge, TEX_W - badgeW - 32, 29);

  ctx.font = '500 24px "JetBrains Mono", "SF Mono", ui-monospace, monospace';
  ctx.textBaseline = 'top';
  const startY = 84;
  const lineH = 38;

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    let x = 40;
    const y = startY + i * lineH;
    for (let j = 0; j < line.tokens.length; j += 1) {
      const tok = line.tokens[j];
      ctx.fillStyle = tok.c;
      ctx.fillText(tok.t, x, y);
      x += ctx.measureText(tok.t).width;
    }
  }

  return canvas;
}

function createStars(count) {
  const stars = [];
  for (let i = 0; i < count; i += 1) {
    const palette = i % 9 === 0 ? '#ffad66' : i % 5 === 0 ? '#bae6fd' : '#f8fafc';
    stars.push({
      x: (Math.random() - 0.5) * 2.2,
      y: (Math.random() - 0.5) * 2.0,
      z: 0.3 + Math.random() * 1.4,
      size: 0.7 + Math.random() * 1.5,
      phase: Math.random() * Math.PI * 2,
      speed: 1.4 + Math.random() * 2.4,
      color: palette,
      twinkle: i < 28
    });
  }
  return stars;
}

function createCells() {
  const cells = [];
  for (let row = 0; row < ROWS; row += 1) {
    for (let col = 0; col < COLS; col += 1) {
      const u = (col + 0.5) / COLS;
      const v = (row + 0.5) / ROWS;
      const dx = (u - HIT_U) * 1.25;
      const dy = v - HIT_V;
      const dist = Math.hypot(dx, dy);
      const jitter = (((Math.sin(col * 12.9898 + row * 78.233) * 43758.5453) % 1) + 1) % 1;
      cells.push({
        col,
        row,
        u0: col / COLS,
        v0: row / ROWS,
        u1: (col + 1) / COLS,
        v1: (row + 1) / ROWS,
        dist,
        jitter
      });
    }
  }
  return cells;
}

function projectPoint(px, py, pz, cx, cy, focal) {
  if (pz <= 24) return null;
  const scale = focal / pz;
  return {
    x: cx + px * scale,
    y: cy + py * scale,
    scale,
    z: pz
  };
}

function planePoint(u, v, planeW, planeH, centerY, centerZ, pitch) {
  const lx = (u - 0.5) * planeW;
  const ly = (v - 0.5) * planeH;
  const cosP = Math.cos(pitch);
  const sinP = Math.sin(pitch);
  return {
    x: lx,
    y: centerY + ly * cosP,
    z: centerZ - ly * sinP
  };
}

function drawHorizontalStrip(ctx, img, sx, sy, sw, sh, pLeftTop, pRightTop, pRightBot, pLeftBot, alpha) {
  const h = Math.max(1, pLeftBot.y - pLeftTop.y);
  const stripSteps = Math.max(1, Math.min(8, Math.ceil(h / 4)));
  ctx.save();
  ctx.globalAlpha *= alpha;
  for (let s = 0; s < stripSteps; s += 1) {
    const t0 = s / stripSteps;
    const t1 = (s + 1) / stripSteps;
    const y0 = lerp(pLeftTop.y, pLeftBot.y, t0);
    const y1 = lerp(pLeftTop.y, pLeftBot.y, t1);
    const xL = lerp(pLeftTop.x, pLeftBot.x, (t0 + t1) * 0.5);
    const xR = lerp(pRightTop.x, pRightBot.x, (t0 + t1) * 0.5);
    const srcY = sy + sh * t0;
    const srcH = Math.max(0.5, sh * (t1 - t0));
    const dstW = Math.max(0.5, xR - xL);
    const dstH = Math.max(0.5, y1 - y0 + 0.6);
    ctx.drawImage(img, sx, srcY, sw, srcH, xL, y0, dstW, dstH);
  }
  ctx.restore();
}

function drawFilledQuad(ctx, p0, p1, p2, p3, fillStyle) {
  ctx.fillStyle = fillStyle;
  ctx.beginPath();
  ctx.moveTo(p0.x, p0.y);
  ctx.lineTo(p1.x, p1.y);
  ctx.lineTo(p2.x, p2.y);
  ctx.lineTo(p3.x, p3.y);
  ctx.closePath();
  ctx.fill();
}

function initHero() {
  const canvas = document.getElementById('hero-canvas');
  const overlay = document.getElementById('hero-overlay');
  const skipBtn = document.getElementById('skip-btn');
  const replayBtn = document.getElementById('replay-btn');
  if (!canvas || !overlay || !skipBtn || !replayBtn) return;

  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const sdlTex = createCodeTexture('schema.graphql', 'GRAPHQL SDL', SDL_LINES, 'rgba(125, 211, 252, 0.6)');
  const irTex = createCodeTexture('wesley.ir.json', 'L1 IR v1.0.0', IR_LINES, 'rgba(255, 122, 26, 0.82)');

  const stars = createStars(125);
  const cells = createCells();
  const sparks = [];
  const wesleySmoke = [];

  let width = 0;
  let height = 0;
  let dpr = 1;
  let overlayShown = false;

  const tParam = Number.parseFloat(new URLSearchParams(window.location.search).get('t') || '');
  const seekTime = Number.isFinite(tParam) ? Math.max(0, tParam) : null;
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  const state = {
    starTime: 0,
    planeAlpha: 0,
    planeZ: 120,
    planeY: 280,
    planePitch: -0.22,
    beamIn: 0,
    beamPower: 0,
    waveRadius: 0,
    // HUD 1 (GraphQL SDL)
    hud1Line: 0,
    hud1Expand: 0,
    hud1Arm: 0,
    hud1Type: 0,
    // HUD 2 (JSON-IR)
    hud2Line: 0,
    hud2Expand: 0,
    hud2Arm: 0,
    hud2Type: 0,
    // Final wordmark
    wordmarkAlpha: 0,
    wordmarkZ: 70,
    wordmarkSettle: 0
  };

  function resize() {
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    width = window.innerWidth;
    height = window.innerHeight;
    canvas.width = Math.floor(width * dpr);
    canvas.height = Math.floor(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    render(0.016);
  }

  function spawnSparks(hx, hy, count) {
    for (let i = 0; i < count; i += 1) {
      const angle = Math.random() * Math.PI * 2;
      const speed = 70 + Math.random() * 260;
      sparks.push({
        x: hx,
        y: hy,
        vx: Math.cos(angle) * speed,
        vy: Math.sin(angle) * speed - 40,
        life: 0,
        maxLife: 0.25 + Math.random() * 0.45,
        size: 1.4 + Math.random() * 2.2
      });
    }
  }

  function spawnWesleySmoke(cx, cy, focal, planeW, planeH) {
    if (wesleySmoke.length > 48) return;
    const angle = Math.random() * Math.PI * 2;
    const r = state.waveRadius;
    const u = HIT_U + (Math.cos(angle) * r) / 1.25;
    const v = HIT_V + Math.sin(angle) * r;
    if (u < 0.02 || u > 0.98 || v < 0.02 || v > 0.98) return;

    const p3d = planePoint(u, v, planeW, planeH, state.planeY, state.planeZ, state.planePitch);
    const pt = projectPoint(p3d.x, p3d.y, p3d.z, cx, cy, focal);
    if (!pt) return;

    const outSpeed = 28 + Math.random() * 68;
    wesleySmoke.push({
      x: pt.x,
      y: pt.y,
      vx: Math.cos(angle) * outSpeed + (Math.random() - 0.5) * 24,
      vy: Math.sin(angle) * outSpeed * 0.65 - (22 + Math.random() * 38),
      rot: (Math.random() - 0.5) * 0.8,
      spin: (Math.random() < 0.5 ? -1 : 1) * (1.2 + Math.random() * 2.4),
      scale: 0.65 + Math.random() * 0.55,
      life: 0,
      maxLife: 0.85 + Math.random() * 0.75
    });
  }

  function renderStars(t) {
    const cx = width * 0.5;
    const cy = height * 0.45;
    for (let i = 0; i < stars.length; i += 1) {
      const s = stars[i];
      const sx = cx + (s.x * width * 0.55) / s.z;
      const sy = cy + (s.y * height * 0.55) / s.z;
      if (sx < -10 || sx > width + 10 || sy < -10 || sy > height + 10) continue;

      let alpha = 0.22 + 0.16 / s.z;
      let r = s.size;
      if (s.twinkle) {
        const wave = 0.5 + 0.5 * Math.sin(t * s.speed + s.phase);
        const glint = Math.pow(wave, 5);
        alpha = 0.18 + glint * 0.82;
        r = s.size * (0.85 + glint * 0.9);
      }

      ctx.globalAlpha = clamp(alpha, 0, 1);
      ctx.fillStyle = s.color;
      ctx.beginPath();
      ctx.arc(sx, sy, r, 0, Math.PI * 2);
      ctx.fill();

      if (s.twinkle && alpha > 0.72) {
        ctx.strokeStyle = s.color;
        ctx.lineWidth = 0.7;
        ctx.globalAlpha = (alpha - 0.72) * 2.2;
        const arm = r * 4.2;
        ctx.beginPath();
        ctx.moveTo(sx - arm, sy);
        ctx.lineTo(sx + arm, sy);
        ctx.moveTo(sx, sy - arm);
        ctx.lineTo(sx, sy + arm);
        ctx.stroke();
      }
    }
    ctx.globalAlpha = 1;
  }

  function renderHudBox(lineP, expandP, armP, typeP, text, accentRgb, targetU, targetV, planeW, planeH) {
    if (lineP <= 0.01) return;

    const cx = width * 0.5;
    const cy = height * 0.48;
    const focal = Math.min(width, height) * 0.9;
    const target3d = planePoint(targetU, targetV, planeW, planeH, state.planeY, state.planeZ, state.planePitch);
    const targetPt = projectPoint(target3d.x, target3d.y, target3d.z, cx, cy, focal);
    if (!targetPt) return;

    const boxW = clamp(width * 0.44, 280, 500);
    const boxH = 74;
    const boxCx = cx;
    const boxCy = clamp(height * 0.19, 76, 175);

    const curW = boxW * lineP;
    const curH = Math.max(2, boxH * expandP);
    const left = boxCx - curW * 0.5;
    const top = boxCy - curH * 0.5;

    ctx.save();

    // Leader arm from bottom edge of HUD box down to the plane surface
    if (armP > 0.01) {
      const startX = boxCx;
      const startY = boxCy + curH * 0.5;
      const elbowY = lerp(startY, targetPt.y, 0.42);
      const endX = targetPt.x;
      const endY = targetPt.y;

      const totalLen = Math.abs(elbowY - startY) + Math.hypot(endX - startX, endY - elbowY);
      const drawLen = totalLen * armP;
      const seg1Len = Math.abs(elbowY - startY);

      ctx.strokeStyle = `rgba(${accentRgb}, 0.88)`;
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.moveTo(startX, startY);
      if (drawLen <= seg1Len) {
        ctx.lineTo(startX, startY + drawLen);
      } else {
        ctx.lineTo(startX, elbowY);
        const seg2Frac = clamp((drawLen - seg1Len) / Math.max(1, totalLen - seg1Len), 0, 1);
        ctx.lineTo(lerp(startX, endX, seg2Frac), lerp(elbowY, endY, seg2Frac));
      }
      ctx.stroke();

      if (armP > 0.92) {
        const dotAlpha = (armP - 0.92) / 0.08;
        ctx.fillStyle = `rgba(${accentRgb}, ${dotAlpha})`;
        ctx.beginPath();
        ctx.arc(endX, endY, 4, 0, Math.PI * 2);
        ctx.fill();

        ctx.strokeStyle = `rgba(${accentRgb}, ${0.45 * dotAlpha})`;
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.arc(endX, endY, 9, 0, Math.PI * 2);
        ctx.stroke();
      }
    }

    // HUD box (collapses cleanly to a horizontal line when expandP == 0)
    if (expandP > 0.03) {
      ctx.fillStyle = `rgba(8, 12, 20, ${0.88 * expandP})`;
      ctx.fillRect(left, top, curW, curH);

      ctx.strokeStyle = `rgba(${accentRgb}, ${0.72 * expandP})`;
      ctx.lineWidth = 1.4;
      ctx.strokeRect(left, top, curW, curH);

      // Corner brackets
      const br = 8;
      ctx.strokeStyle = `rgba(${accentRgb}, ${expandP})`;
      ctx.lineWidth = 2.2;
      ctx.beginPath();
      ctx.moveTo(left, top + br);
      ctx.lineTo(left, top);
      ctx.lineTo(left + br, top);
      ctx.moveTo(left + curW - br, top);
      ctx.lineTo(left + curW, top);
      ctx.lineTo(left + curW, top + br);
      ctx.moveTo(left, top + curH - br);
      ctx.lineTo(left, top + curH);
      ctx.lineTo(left + br, top + curH);
      ctx.moveTo(left + curW - br, top + curH);
      ctx.lineTo(left + curW, top + curH);
      ctx.lineTo(left + curW, top + curH - br);
      ctx.stroke();
    } else {
      ctx.strokeStyle = `rgba(${accentRgb}, 0.95)`;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(left, boxCy);
      ctx.lineTo(left + curW, boxCy);
      ctx.stroke();
    }

    // Typewriter text
    if (expandP > 0.75 && typeP > 0.01) {
      const visibleChars = Math.floor(text.length * typeP);
      const shown = text.slice(0, visibleChars);
      const cursorOn = typeP < 1 || Math.floor(state.starTime * 3.5) % 2 === 0;
      const fontSize = width < 600 ? 12 : 14;
      ctx.font = `500 ${fontSize}px "JetBrains Mono", "SF Mono", ui-monospace, monospace`;
      ctx.fillStyle = '#f1f5f9';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(cursorOn ? `${shown}_` : shown, boxCx, boxCy);
    }

    ctx.restore();
  }

  function renderCodePlane(dt) {
    if (state.planeAlpha <= 0.01) return;

    const cx = width * 0.5;
    const cy = height * 0.48;
    const focal = Math.min(width, height) * 0.9;
    const planeW = Math.min(width * 0.86, 680);
    const planeH = planeW * (TEX_H / TEX_W);

    for (let i = 0; i < cells.length; i += 1) {
      const cell = cells[i];
      const delta = state.waveRadius - cell.dist - cell.jitter * 0.055;

      let zOffset = 0;
      if (delta > 0 && delta < 0.24) {
        const pulse = Math.sin((delta / 0.24) * Math.PI);
        zOffset = -26 * pulse * (0.4 + cell.jitter * 0.8);
      }

      const p0_3d = planePoint(cell.u0, cell.v0, planeW, planeH, state.planeY, state.planeZ + zOffset, state.planePitch);
      const p1_3d = planePoint(cell.u1, cell.v0, planeW, planeH, state.planeY, state.planeZ + zOffset, state.planePitch);
      const p2_3d = planePoint(cell.u1, cell.v1, planeW, planeH, state.planeY, state.planeZ + zOffset, state.planePitch);
      const p3_3d = planePoint(cell.u0, cell.v1, planeW, planeH, state.planeY, state.planeZ + zOffset, state.planePitch);

      const p0 = projectPoint(p0_3d.x, p0_3d.y, p0_3d.z, cx, cy, focal);
      const p1 = projectPoint(p1_3d.x, p1_3d.y, p1_3d.z, cx, cy, focal);
      const p2 = projectPoint(p2_3d.x, p2_3d.y, p2_3d.z, cx, cy, focal);
      const p3 = projectPoint(p3_3d.x, p3_3d.y, p3_3d.z, cx, cy, focal);
      if (!p0 || !p1 || !p2 || !p3) continue;

      const sx = cell.u0 * TEX_W;
      const sy = cell.v0 * TEX_H;
      const sw = (cell.u1 - cell.u0) * TEX_W;
      const sh = (cell.v1 - cell.v0) * TEX_H;

      if (delta <= 0) {
        drawHorizontalStrip(ctx, sdlTex, sx, sy, sw, sh, p0, p1, p2, p3, state.planeAlpha);
      } else if (delta < 0.14) {
        const sub = 2;
        for (let py = 0; py < sub; py += 1) {
          for (let px = 0; px < sub; px += 1) {
            const tx = px / sub;
            const ty = py / sub;
            const tx1 = (px + 1) / sub;
            const ty1 = (py + 1) / sub;
            const q0 = {
              x: lerp(lerp(p0.x, p1.x, tx), lerp(p3.x, p2.x, tx), ty),
              y: lerp(lerp(p0.y, p1.y, tx), lerp(p3.y, p2.y, tx), ty)
            };
            const q1 = {
              x: lerp(lerp(p0.x, p1.x, tx1), lerp(p3.x, p2.x, tx1), ty),
              y: lerp(lerp(p0.y, p1.y, tx1), lerp(p3.y, p2.y, tx1), ty)
            };
            const q2 = {
              x: lerp(lerp(p0.x, p1.x, tx1), lerp(p3.x, p2.x, tx1), ty1),
              y: lerp(lerp(p0.y, p1.y, tx1), lerp(p3.y, p2.y, tx1), ty1)
            };
            const q3 = {
              x: lerp(lerp(p0.x, p1.x, tx), lerp(p3.x, p2.x, tx), ty1),
              y: lerp(lerp(p0.y, p1.y, tx), lerp(p3.y, p2.y, tx), ty1)
            };
            const hash =
              Math.abs(Math.sin((cell.col * 2 + px) * 12.9898 + (cell.row * 2 + py) * 78.233) * 43758.5453) % 1;
            ctx.globalAlpha = state.planeAlpha * 0.94;
            const voxelColor =
              hash > 0.62
                ? 'rgba(255, 132, 36, 0.95)'
                : hash > 0.36
                  ? 'rgba(255, 196, 107, 0.85)'
                  : 'rgba(14, 20, 34, 0.95)';
            drawFilledQuad(ctx, q0, q1, q2, q3, voxelColor);
          }
        }
        ctx.globalAlpha = 1;
      } else if (delta < 0.28) {
        drawHorizontalStrip(ctx, irTex, sx, sy, sw, sh, p0, p1, p2, p3, state.planeAlpha);
        const crystalFlash = 1 - (delta - 0.14) / 0.14;
        ctx.globalAlpha = state.planeAlpha * crystalFlash * 0.72;
        drawFilledQuad(ctx, p0, p1, p2, p3, 'rgba(255, 224, 178, 0.88)');
        ctx.globalAlpha = 1;
      } else {
        drawHorizontalStrip(ctx, irTex, sx, sy, sw, sh, p0, p1, p2, p3, state.planeAlpha);
      }
    }

    // Spawn "WESLEY" smoke particles along outer circumference of expanding pixelation wave
    if (state.waveRadius > 0.08 && state.waveRadius < 1.18 && state.beamPower > 0.15) {
      if (Math.random() < 0.65) {
        spawnWesleySmoke(cx, cy, focal, planeW, planeH);
      }
    }

    if (state.beamPower > 0.01) {
      const hit3d = planePoint(HIT_U, HIT_V, planeW, planeH, state.planeY, state.planeZ, state.planePitch);
      const hit = projectPoint(hit3d.x, hit3d.y, hit3d.z, cx, cy, focal);
      if (hit) {
        const srcX = width * 1.06;
        const srcY = -height * 0.08;
        const curX = lerp(srcX, hit.x, state.beamIn);
        const curY = lerp(srcY, hit.y, state.beamIn);

        ctx.save();
        ctx.globalCompositeOperation = 'lighter';

        const layers = [
          { w: 30 * state.beamPower, color: 'rgba(255, 86, 0, 0.24)' },
          { w: 13 * state.beamPower, color: 'rgba(255, 138, 36, 0.58)' },
          { w: 4.5 * state.beamPower, color: 'rgba(255, 214, 140, 0.92)' },
          { w: 1.8 * state.beamPower, color: 'rgba(255, 250, 240, 1)' }
        ];
        for (let l = 0; l < layers.length; l += 1) {
          ctx.strokeStyle = layers[l].color;
          ctx.lineWidth = Math.max(0.5, layers[l].w);
          ctx.lineCap = 'round';
          ctx.beginPath();
          ctx.moveTo(srcX, srcY);
          ctx.lineTo(curX, curY);
          ctx.stroke();
        }

        if (state.beamIn > 0.85) {
          const flareR = (28 + Math.sin(state.starTime * 28) * 6) * state.beamPower;
          const grad = ctx.createRadialGradient(hit.x, hit.y, 0, hit.x, hit.y, flareR * 2.5);
          grad.addColorStop(0, 'rgba(255, 248, 230, 0.96)');
          grad.addColorStop(0.25, 'rgba(255, 140, 36, 0.8)');
          grad.addColorStop(0.65, 'rgba(255, 78, 0, 0.24)');
          grad.addColorStop(1, 'rgba(255, 78, 0, 0)');
          ctx.fillStyle = grad;
          ctx.beginPath();
          ctx.arc(hit.x, hit.y, flareR * 2.5, 0, Math.PI * 2);
          ctx.fill();

          if (Math.random() < 0.75 && state.beamPower > 0.25) {
            spawnSparks(hit.x, hit.y, 2);
          }
        }
        ctx.restore();
      }
    }

    // Update & render "WESLEY" smoke particles
    if (wesleySmoke.length > 0) {
      ctx.save();
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      for (let i = wesleySmoke.length - 1; i >= 0; i -= 1) {
        const ws = wesleySmoke[i];
        ws.life += dt;
        if (ws.life >= ws.maxLife) {
          wesleySmoke.splice(i, 1);
          continue;
        }
        const p = ws.life / ws.maxLife;
        ws.x += ws.vx * dt;
        ws.y += ws.vy * dt;
        ws.vx *= 0.985;
        ws.vy -= 14 * dt;
        ws.rot += ws.spin * dt;
        const alpha = (1 - p) * (1 - p) * 0.78;
        const size = (11 + p * 8) * ws.scale;

        ctx.save();
        ctx.translate(ws.x, ws.y);
        ctx.rotate(ws.rot);
        ctx.globalAlpha = alpha;
        ctx.font = `700 ${size.toFixed(1)}px "Inter", system-ui, sans-serif`;
        ctx.fillStyle = p < 0.35 ? '#ffd280' : '#ff8a24';
        ctx.shadowColor = 'rgba(255, 122, 26, 0.5)';
        ctx.shadowBlur = 10;
        ctx.fillText('WESLEY', 0, 0);
        ctx.restore();
      }
      ctx.restore();
    }

    if (sparks.length > 0) {
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      for (let i = sparks.length - 1; i >= 0; i -= 1) {
        const sp = sparks[i];
        sp.life += dt;
        if (sp.life >= sp.maxLife) {
          sparks.splice(i, 1);
          continue;
        }
        sp.x += sp.vx * dt;
        sp.y += sp.vy * dt;
        sp.vy += 180 * dt;
        const a = 1 - sp.life / sp.maxLife;
        ctx.globalAlpha = a;
        ctx.fillStyle = a > 0.5 ? '#ffd280' : '#ff6a00';
        ctx.beginPath();
        ctx.arc(sp.x, sp.y, sp.size * a, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }

    // HUD 1 (GraphQL SDL pause) & HUD 2 (JSON-IR pause)
    renderHudBox(
      state.hud1Line,
      state.hud1Expand,
      state.hud1Arm,
      state.hud1Type,
      HUD_SDL_TEXT,
      '125, 211, 252',
      0.34,
      0.36,
      planeW,
      planeH
    );
    renderHudBox(
      state.hud2Line,
      state.hud2Expand,
      state.hud2Arm,
      state.hud2Type,
      HUD_IR_TEXT,
      '255, 138, 36',
      0.52,
      0.42,
      planeW,
      planeH
    );
  }

  function renderWordmark() {
    if (state.wordmarkAlpha <= 0.01 || state.wordmarkZ <= 16) return;

    const focal = 420;
    const scale = focal / state.wordmarkZ;
    const cx = width * 0.5;
    const cy = height * 0.44;
    const baseSize = clamp(width * 0.115, 52, 132);
    const fontSize = baseSize * scale;

    ctx.save();
    ctx.translate(cx, cy);

    if (state.wordmarkSettle > 0.01) {
      const pulse = 0.88 + 0.12 * Math.sin(state.starTime * 1.5);
      const haloR = baseSize * 3.1 * pulse;
      const halo = ctx.createRadialGradient(0, 0, 0, 0, 0, haloR);
      halo.addColorStop(0, `rgba(255, 122, 26, ${0.15 * state.wordmarkSettle})`);
      halo.addColorStop(0.5, `rgba(255, 122, 26, ${0.045 * state.wordmarkSettle})`);
      halo.addColorStop(1, 'rgba(255, 122, 26, 0)');
      ctx.fillStyle = halo;
      ctx.beginPath();
      ctx.arc(0, 0, haloR, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.font = `800 ${fontSize.toFixed(2)}px "Inter", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';

    const depthSteps = 6;
    for (let d = depthSteps; d >= 1; d -= 1) {
      ctx.globalAlpha = state.wordmarkAlpha * (0.08 + (depthSteps - d) * 0.02);
      ctx.fillStyle = d === depthSteps ? '#ff7a1a' : '#1e293b';
      ctx.fillText('WESLEY', 0, d * 1.4 * scale);
    }

    ctx.globalAlpha = state.wordmarkAlpha;
    const faceGrad = ctx.createLinearGradient(0, -fontSize * 0.5, 0, fontSize * 0.5);
    faceGrad.addColorStop(0, '#ffffff');
    faceGrad.addColorStop(0.65, '#e2e8f0');
    faceGrad.addColorStop(1, '#94a3b8');
    ctx.fillStyle = faceGrad;
    ctx.shadowColor = 'rgba(255, 122, 26, 0.36)';
    ctx.shadowBlur = 24 * state.wordmarkSettle;
    ctx.fillText('WESLEY', 0, 0);
    ctx.restore();
  }

  function render(dt) {
    if (!width || !height) return;
    ctx.clearRect(0, 0, width, height);
    renderStars(state.starTime);
    renderCodePlane(dt);
    renderWordmark();
  }

  function showOverlay() {
    if (overlayShown) return;
    overlayShown = true;
    overlay.dataset.visible = 'true';
    skipBtn.hidden = true;
  }

  function hideOverlay() {
    overlayShown = false;
    overlay.dataset.visible = 'false';
    skipBtn.hidden = false;
  }

  // Master GSAP Timeline with HUD pauses
  const tl = gsap.timeline({ paused: true });

  // 1. Twinkle in empty dark space (0.0s -> 1.4s)
  tl.addLabel('stars', 0);

  // 2. GraphQL slab emerges from behind and tilts forward (1.4s -> 3.5s)
  tl.addLabel('graphql-enter', 1.4);
  tl.to(state, { planeAlpha: 1, duration: 0.45, ease: 'power2.out' }, 'graphql-enter')
    .to(
      state,
      {
        planeZ: 460,
        planeY: 58,
        planePitch: 0.92,
        duration: 2.1,
        ease: 'power3.out'
      },
      'graphql-enter'
    );

  // 3. FIRST PAUSE — GraphQL SDL HUD (3.5s -> 7.2s)
  tl.addLabel('hud-sdl', 3.5);
  tl.to(state, { hud1Line: 1, duration: 0.24, ease: 'power2.out' }, 'hud-sdl')
    .to(state, { hud1Expand: 1, duration: 0.28, ease: 'power2.out' }, 'hud-sdl+=0.2')
    .to(state, { hud1Arm: 1, duration: 0.34, ease: 'power2.out' }, 'hud-sdl+=0.36')
    .to(state, { hud1Type: 1, duration: 1.35, ease: 'none' }, 'hud-sdl+=0.55')
    .to(state, { hud1Arm: 0, duration: 0.26, ease: 'power2.in' }, 'hud-sdl+=2.95')
    .to(state, { hud1Type: 0, duration: 0.12, ease: 'none' }, 'hud-sdl+=2.95')
    .to(state, { hud1Expand: 0, duration: 0.24, ease: 'power2.in' }, 'hud-sdl+=3.18')
    .to(state, { hud1Line: 0, duration: 0.22, ease: 'power2.in' }, 'hud-sdl+=3.42');

  // 4. UNPAUSE — Slides into the distance while orange beam shoots in & compiles (7.25s -> 10.55s)
  tl.addLabel('beam-hit', 7.25);
  tl.to(
    state,
    {
      planeZ: 710,
      planeY: 42,
      duration: 3.3,
      ease: 'none'
    },
    'beam-hit'
  )
    .to(state, { beamIn: 1, beamPower: 1, duration: 0.22, ease: 'power2.out' }, 'beam-hit')
    .to(state, { waveRadius: 1.25, duration: 2.85, ease: 'power1.inOut' }, 'beam-hit+=0.15')
    .to(state, { beamPower: 0, duration: 0.35, ease: 'power2.in' }, 'beam-hit+=2.95');

  // 5. SECOND PAUSE — JSON-IR HUD (10.55s -> 14.35s)
  tl.addLabel('hud-ir', 10.55);
  tl.to(state, { hud2Line: 1, duration: 0.24, ease: 'power2.out' }, 'hud-ir')
    .to(state, { hud2Expand: 1, duration: 0.28, ease: 'power2.out' }, 'hud-ir+=0.2')
    .to(state, { hud2Arm: 1, duration: 0.34, ease: 'power2.out' }, 'hud-ir+=0.36')
    .to(state, { hud2Type: 1, duration: 1.45, ease: 'none' }, 'hud-ir+=0.55')
    .to(state, { hud2Arm: 0, duration: 0.26, ease: 'power2.in' }, 'hud-ir+=3.05')
    .to(state, { hud2Type: 0, duration: 0.12, ease: 'none' }, 'hud-ir+=3.05')
    .to(state, { hud2Expand: 0, duration: 0.24, ease: 'power2.in' }, 'hud-ir+=3.28')
    .to(state, { hud2Line: 0, duration: 0.22, ease: 'power2.in' }, 'hud-ir+=3.52');

  // 6. UNPAUSE — Crystallized JSON-IR slides into the vanishing point (14.4s -> 16.1s)
  tl.addLabel('vanish', 14.4);
  tl.to(
    state,
    {
      planeZ: 2800,
      planeY: -10,
      planeAlpha: 0,
      duration: 1.7,
      ease: 'power2.in'
    },
    'vanish'
  );

  // 7. "WESLEY" emerges from behind, moving toward vanishing point, and stops centered (15.8s -> 18.6s)
  tl.addLabel('wesley-enter', 15.8);
  tl.to(state, { wordmarkAlpha: 1, duration: 0.55, ease: 'power2.out' }, 'wesley-enter')
    .to(
      state,
      {
        wordmarkZ: 420,
        duration: 2.8,
        ease: 'power4.out'
      },
      'wesley-enter'
    )
    .to(state, { wordmarkSettle: 1, duration: 0.9, ease: 'power2.out' }, 'wesley-enter+=1.9')
    .call(showOverlay, [], 'wesley-enter+=2.55');

  gsap.ticker.add((_time, deltaMs) => {
    const dt = Math.min(deltaMs / 1000, 0.05);
    if (seekTime === null) {
      state.starTime += dt;
    }
    render(dt);
  });

  function replay() {
    sparks.length = 0;
    wesleySmoke.length = 0;
    hideOverlay();
    tl.restart();
  }

  function skip() {
    sparks.length = 0;
    wesleySmoke.length = 0;
    tl.progress(1);
    showOverlay();
    render(0.016);
  }

  window.addEventListener('resize', resize);
  skipBtn.addEventListener('click', skip);
  replayBtn.addEventListener('click', replay);
  window.addEventListener('keydown', (event) => {
    if (event.key === 'r' || event.key === 'R') {
      replay();
    } else if (event.key === 'Escape' && !overlayShown) {
      skip();
    }
  });

  resize();

  if (reducedMotion) {
    skip();
  } else if (seekTime !== null) {
    state.starTime = seekTime;
    tl.seek(seekTime);
    if (seekTime >= 18.35) {
      showOverlay();
    }
    render(0.016);
  } else {
    tl.play(0);
  }
}

initHero();
