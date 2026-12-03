const SDL_LINES = [
  {
    tokens: [
      { t: 'scalar ', c: '#ff7a1a' },
      { t: 'DateTime', c: '#7dd3fc' }
    ]
  },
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

const PG_LINES = [
  {
    tokens: [
      { t: 'CREATE TABLE ', c: '#ff7a1a' },
      { t: '"Post"', c: '#7dd3fc' },
      { t: ' (', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '  id ', c: '#e2e8f0' },
      { t: 'UUID ', c: '#fbbf24' },
      { t: 'PRIMARY KEY,', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  user_id ', c: '#e2e8f0' },
      { t: 'UUID ', c: '#fbbf24' },
      { t: 'NOT NULL', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '    REFERENCES ', c: '#ff7a1a' },
      { t: '"User"(id),', c: '#7dd3fc' }
    ]
  },
  {
    tokens: [
      { t: '  title ', c: '#e2e8f0' },
      { t: 'TEXT ', c: '#fbbf24' },
      { t: 'NOT NULL,', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  published ', c: '#e2e8f0' },
      { t: 'BOOLEAN ', c: '#fbbf24' },
      { t: 'NOT NULL', c: '#86efac' }
    ]
  },
  { tokens: [{ t: ');', c: '#94a3b8' }] }
];

const TS_LINES = [
  {
    tokens: [
      { t: 'export interface ', c: '#ff7a1a' },
      { t: 'Post ', c: '#7dd3fc' },
      { t: '{', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '  readonly ', c: '#fbbf24' },
      { t: 'id: ', c: '#e2e8f0' },
      { t: 'string;', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  readonly ', c: '#fbbf24' },
      { t: 'user_id: ', c: '#e2e8f0' },
      { t: 'string;', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  readonly ', c: '#fbbf24' },
      { t: 'title: ', c: '#e2e8f0' },
      { t: 'string;', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  readonly ', c: '#fbbf24' },
      { t: 'published: ', c: '#e2e8f0' },
      { t: 'boolean;', c: '#86efac' }
    ]
  },
  { tokens: [{ t: '}', c: '#94a3b8' }] }
];

const RS_LINES = [
  { tokens: [{ t: '#[derive(Debug, Clone)]', c: '#fbbf24' }] },
  {
    tokens: [
      { t: 'pub struct ', c: '#ff7a1a' },
      { t: 'Post ', c: '#7dd3fc' },
      { t: '{', c: '#94a3b8' }
    ]
  },
  {
    tokens: [
      { t: '  pub ', c: '#ff7a1a' },
      { t: 'id: ', c: '#e2e8f0' },
      { t: 'String,', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  pub ', c: '#ff7a1a' },
      { t: 'user_id: ', c: '#e2e8f0' },
      { t: 'String,', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  pub ', c: '#ff7a1a' },
      { t: 'title: ', c: '#e2e8f0' },
      { t: 'String,', c: '#86efac' }
    ]
  },
  {
    tokens: [
      { t: '  pub ', c: '#ff7a1a' },
      { t: 'published: ', c: '#e2e8f0' },
      { t: 'bool,', c: '#86efac' }
    ]
  },
  { tokens: [{ t: '}', c: '#94a3b8' }] }
];

const COLS = 24;
const ROWS = 16;
const TEX_W = 1024;
const TEX_H = 680;
const OUT_TEX_W = 540;
const OUT_TEX_H = 380;
const HIT_U = 0.56;
const HIT_V = 0.44;
const HUD_RGB = '241, 245, 249';
const HUD_SDL_TEXT = 'Declare your shapes once, in GraphQL SDL.';
const HUD_IR_TEXT = 'WESLEY compiles your GraphQL SDL into JSON-IR.';
const HUD_EXT_TEXT = 'Wesley extensions lower the JSON IR into anything.';
const COMPILE_TARGETS = [
  { word: 'Postgres', hold: 0.62, flip: 0.18 },
  { word: 'Rust', hold: 0.52, flip: 0.16 },
  { word: 'TypeScript', hold: 0.44, flip: 0.14 },
  { word: 'Python', hold: 0.36, flip: 0.12 },
  { word: 'JSON Schema', hold: 0.28, flip: 0.1 },
  { word: 'pgTAP', hold: 0.2, flip: 0.085 },
  { word: 'Protobuf', hold: 0.14, flip: 0.07 },
  { word: 'Prisma Schema', hold: 0.09, flip: 0.055 },
  { word: 'OpenAPI', hold: 0.06, flip: 0.045 },
  { word: 'Go', hold: 0.045, flip: 0.038 },
  { word: 'SQLite', hold: 0.035, flip: 0.032 },
  { word: 'Zod', hold: 0.025, flip: 0.026 }
];

const PACKAGES = [
  {
    name: 'Postgres',
    badge: 'SQL',
    xOffset: -230,
    accent: 'rgba(125, 211, 252, 0.85)',
    trailRgb: '125, 211, 252'
  },
  {
    name: 'TypeScript',
    badge: 'TS',
    xOffset: 0,
    accent: 'rgba(255, 138, 36, 0.88)',
    trailRgb: '255, 138, 36'
  },
  {
    name: 'Rust',
    badge: 'RS',
    xOffset: 230,
    accent: 'rgba(134, 239, 172, 0.85)',
    trailRgb: '134, 239, 172'
  }
];

function clamp(v, min, max) {
  return v < min ? min : v > max ? max : v;
}

function lerp(a, b, t) {
  return a + (b - a) * t;
}

function createCodeTexture(
  title,
  badge,
  lines,
  accentColor,
  w = TEX_W,
  h = TEX_H,
  fontPx = 24,
  lineH = 38
) {
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');

  const bg = ctx.createLinearGradient(0, 0, w, h);
  bg.addColorStop(0, 'rgba(11, 15, 25, 0.96)');
  bg.addColorStop(1, 'rgba(6, 9, 15, 0.98)');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, w, h);

  ctx.strokeStyle = 'rgba(255, 255, 255, 0.04)';
  ctx.lineWidth = 1;
  for (let x = 0; x <= w; x += w / COLS) {
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, h);
    ctx.stroke();
  }
  for (let y = 0; y <= h; y += h / ROWS) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(w, y);
    ctx.stroke();
  }

  ctx.strokeStyle = accentColor;
  ctx.lineWidth = 4;
  ctx.strokeRect(2, 2, w - 4, h - 4);

  const barH = Math.round(h * 0.085);
  ctx.fillStyle = 'rgba(255, 255, 255, 0.04)';
  ctx.fillRect(0, 0, w, barH);

  ctx.font = `600 ${Math.round(fontPx * 0.75)}px "JetBrains Mono", "SF Mono", ui-monospace, monospace`;
  ctx.fillStyle = '#94a3b8';
  ctx.textBaseline = 'middle';
  ctx.fillText(title, 26, barH * 0.52);

  ctx.font = `600 ${Math.round(fontPx * 0.65)}px "JetBrains Mono", "SF Mono", ui-monospace, monospace`;
  ctx.fillStyle = accentColor;
  const badgeW = ctx.measureText(badge).width;
  ctx.fillText(badge, w - badgeW - 26, barH * 0.52);

  ctx.font = `500 ${fontPx}px "JetBrains Mono", "SF Mono", ui-monospace, monospace`;
  ctx.textBaseline = 'top';
  const startY = barH + 24;

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    let x = 28;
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

function planePoint(u, v, planeW, planeH, centerY, centerZ, pitch, centerX = 0) {
  const lx = (u - 0.5) * planeW;
  const ly = (v - 0.5) * planeH;
  const cosP = Math.cos(pitch);
  const sinP = Math.sin(pitch);
  return {
    x: centerX + lx,
    y: centerY + ly * cosP,
    z: centerZ - ly * sinP
  };
}

function drawHorizontalStrip(
  ctx,
  img,
  sx,
  sy,
  sw,
  sh,
  pLeftTop,
  pRightTop,
  pRightBot,
  pLeftBot,
  alpha
) {
  const h = Math.max(1, pLeftBot.y - pLeftTop.y);
  const stripSteps = Math.max(1, Math.min(48, Math.ceil(h / 2)));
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
  const launchGate = document.getElementById('launch-gate');
  const launchBtn = document.getElementById('launch-btn');
  const overlay = document.getElementById('hero-overlay');
  const targetEl = document.getElementById('compile-target');
  const soundBtn = document.getElementById('sound-btn');
  const skipBtn = document.getElementById('skip-btn');
  const replayBtn = document.getElementById('replay-btn');
  if (
    !canvas ||
    !launchGate ||
    !launchBtn ||
    !overlay ||
    !targetEl ||
    !soundBtn ||
    !skipBtn ||
    !replayBtn
  )
    return;

  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const sdlTex = createCodeTexture(
    'schema.graphql',
    'GRAPHQL SDL',
    SDL_LINES,
    'rgba(125, 211, 252, 0.6)'
  );
  const irTex = createCodeTexture(
    'wesley.ir.json',
    'L1 IR v1.0.0',
    IR_LINES,
    'rgba(255, 122, 26, 0.82)'
  );
  const outTextures = [
    createCodeTexture(
      'schema.sql',
      'POSTGRES',
      PG_LINES,
      'rgba(125, 211, 252, 0.78)',
      OUT_TEX_W,
      OUT_TEX_H,
      20,
      34
    ),
    createCodeTexture(
      'types.ts',
      'TYPESCRIPT',
      TS_LINES,
      'rgba(255, 138, 36, 0.82)',
      OUT_TEX_W,
      OUT_TEX_H,
      20,
      34
    ),
    createCodeTexture(
      'models.rs',
      'RUST',
      RS_LINES,
      'rgba(134, 239, 172, 0.78)',
      OUT_TEX_W,
      OUT_TEX_H,
      20,
      34
    )
  ];

  const stars = createStars(125);
  const cells = createCells();
  const sparks = [];
  const wesleySmoke = [];
  const irRain = [];
  const slabTrails = [[], [], []];

  let width = 0;
  let height = 0;
  let dpr = 1;
  let overlayShown = false;
  let carouselTl = null;
  let audioCtx = null;
  let soundEnabled = true;

  function ensureAudio() {
    if (!soundEnabled) return null;
    if (!audioCtx) {
      const AudioCtor = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtor) return null;
      audioCtx = new AudioCtor();
    }
    if (audioCtx.state === 'suspended') {
      audioCtx.resume().catch(() => {});
    }
    if (audioCtx.state === 'running') {
      soundBtn.setAttribute('aria-pressed', 'true');
      soundBtn.textContent = 'Sound: On';
    }
    return audioCtx;
  }

  function playEagleScreech(gainScale = 1) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;

    const now = ac.currentTime;
    const master = ac.createGain();
    master.gain.setValueAtTime(0.28 * gainScale, now);
    master.connect(ac.destination);

    // Canyon echo feedback loop
    const delay = ac.createDelay(1.0);
    delay.delayTime.setValueAtTime(0.27, now);
    const fb = ac.createGain();
    fb.gain.setValueAtTime(0.46, now);
    const echoFilter = ac.createBiquadFilter();
    echoFilter.type = 'lowpass';
    echoFilter.frequency.setValueAtTime(2200, now);

    delay.connect(echoFilter);
    echoFilter.connect(fb);
    fb.connect(delay);
    delay.connect(master);

    // Eagle cry: high-pitched piercing sweep down with harsh FM rasp
    const osc = ac.createOscillator();
    osc.type = 'sawtooth';
    osc.frequency.setValueAtTime(2150, now);
    osc.frequency.exponentialRampToValueAtTime(2950, now + 0.08);
    osc.frequency.exponentialRampToValueAtTime(1420, now + 0.65);
    osc.frequency.exponentialRampToValueAtTime(980, now + 0.92);

    const rasp = ac.createOscillator();
    rasp.type = 'triangle';
    rasp.frequency.setValueAtTime(48, now);
    const raspGain = ac.createGain();
    raspGain.gain.setValueAtTime(110, now);
    rasp.connect(raspGain);
    raspGain.connect(osc.frequency);

    const bandpass = ac.createBiquadFilter();
    bandpass.type = 'bandpass';
    bandpass.frequency.setValueAtTime(2200, now);
    bandpass.Q.setValueAtTime(2.6, now);

    const env = ac.createGain();
    env.gain.setValueAtTime(0.001, now);
    env.gain.linearRampToValueAtTime(0.95, now + 0.05);
    env.gain.setValueAtTime(0.85, now + 0.25);
    env.gain.exponentialRampToValueAtTime(0.001, now + 0.95);

    osc.connect(bandpass);
    bandpass.connect(env);
    env.connect(master);
    env.connect(delay);

    osc.start(now);
    rasp.start(now);
    osc.stop(now + 0.98);
    rasp.stop(now + 0.98);
  }

  function playStarChime(freq = 2093) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const now = ac.currentTime;
    const osc = ac.createOscillator();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(freq, now);
    const g = ac.createGain();
    g.gain.setValueAtTime(0.001, now);
    g.gain.linearRampToValueAtTime(0.04, now + 0.02);
    g.gain.exponentialRampToValueAtTime(0.0005, now + 0.65);
    osc.connect(g);
    g.connect(ac.destination);
    osc.start(now);
    osc.stop(now + 0.7);
  }

  function playWhoosh(duration = 1.1, lowFreq = 140, highFreq = 950, gainVal = 0.22) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const now = ac.currentTime;
    const len = Math.floor(ac.sampleRate * duration);
    const buf = ac.createBuffer(1, len, ac.sampleRate);
    const data = buf.getChannelData(0);
    for (let i = 0; i < len; i += 1) {
      data[i] = Math.random() * 2 - 1;
    }
    const src = ac.createBufferSource();
    src.buffer = buf;

    const filter = ac.createBiquadFilter();
    filter.type = 'bandpass';
    filter.Q.setValueAtTime(1.8, now);
    filter.frequency.setValueAtTime(lowFreq, now);
    filter.frequency.exponentialRampToValueAtTime(highFreq, now + duration * 0.45);
    filter.frequency.exponentialRampToValueAtTime(lowFreq * 0.8, now + duration);

    const g = ac.createGain();
    g.gain.setValueAtTime(0.001, now);
    g.gain.linearRampToValueAtTime(gainVal, now + duration * 0.35);
    g.gain.exponentialRampToValueAtTime(0.001, now + duration);

    src.connect(filter);
    filter.connect(g);
    g.connect(ac.destination);
    src.start(now);
    src.stop(now + duration + 0.02);
  }

  function playStereoShipWhoosh(duration = 1.35) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const now = ac.currentTime;
    const channels = [
      { panStart: -0.15, panEnd: -0.95, freqStart: 340, freqPeak: 1150, freqEnd: 220 },
      { panStart: 0.0, panEnd: 0.0, freqStart: 420, freqPeak: 1450, freqEnd: 520 },
      { panStart: 0.15, panEnd: 0.95, freqStart: 320, freqPeak: 1080, freqEnd: 210 }
    ];

    for (let i = 0; i < channels.length; i += 1) {
      const ch = channels[i];
      const len = Math.floor(ac.sampleRate * duration);
      const buf = ac.createBuffer(1, len, ac.sampleRate);
      const data = buf.getChannelData(0);
      for (let s = 0; s < len; s += 1) {
        data[s] = Math.random() * 2 - 1;
      }
      const src = ac.createBufferSource();
      src.buffer = buf;

      const filter = ac.createBiquadFilter();
      filter.type = 'bandpass';
      filter.Q.setValueAtTime(2.4, now);
      filter.frequency.setValueAtTime(ch.freqStart, now);
      filter.frequency.exponentialRampToValueAtTime(ch.freqPeak, now + duration * 0.42);
      filter.frequency.exponentialRampToValueAtTime(ch.freqEnd, now + duration);

      const g = ac.createGain();
      g.gain.setValueAtTime(0.001, now);
      g.gain.linearRampToValueAtTime(0.14, now + duration * 0.35);
      g.gain.exponentialRampToValueAtTime(0.001, now + duration);

      if (typeof ac.createStereoPanner === 'function') {
        const panner = ac.createStereoPanner();
        panner.pan.setValueAtTime(ch.panStart, now);
        panner.pan.linearRampToValueAtTime(ch.panEnd, now + duration);
        src.connect(filter);
        filter.connect(g);
        g.connect(panner);
        panner.connect(ac.destination);
      } else {
        src.connect(filter);
        filter.connect(g);
        g.connect(ac.destination);
      }

      src.start(now);
      src.stop(now + duration + 0.02);
    }
  }

  function playHudChirp(open = true) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const now = ac.currentTime;
    const osc = ac.createOscillator();
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(open ? 780 : 1240, now);
    osc.frequency.exponentialRampToValueAtTime(open ? 1320 : 540, now + 0.08);
    const g = ac.createGain();
    g.gain.setValueAtTime(0.001, now);
    g.gain.linearRampToValueAtTime(0.08, now + 0.01);
    g.gain.exponentialRampToValueAtTime(0.001, now + 0.12);
    osc.connect(g);
    g.connect(ac.destination);
    osc.start(now);
    osc.stop(now + 0.14);
  }

  function playTypeBurst(duration = 1.35) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const count = Math.floor(duration / 0.075);
    for (let i = 0; i < count; i += 1) {
      const t = ac.currentTime + i * 0.075;
      const osc = ac.createOscillator();
      osc.type = 'square';
      osc.frequency.setValueAtTime(1750 + (i % 5) * 140, t);
      const g = ac.createGain();
      g.gain.setValueAtTime(0.018, t);
      g.gain.exponentialRampToValueAtTime(0.0005, t + 0.018);
      osc.connect(g);
      g.connect(ac.destination);
      osc.start(t);
      osc.stop(t + 0.022);
    }
  }

  function playBeamLaser(duration = 2.9) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const now = ac.currentTime;

    // Low robotic vocoder voice: "WEEEEZZZZZ LEEEEEEE"
    const master = ac.createGain();
    master.gain.setValueAtTime(0.001, now);
    master.gain.linearRampToValueAtTime(0.32, now + 0.12);
    master.gain.setValueAtTime(0.3, now + duration - 0.5);
    master.gain.exponentialRampToValueAtTime(0.001, now + duration);
    master.connect(ac.destination);

    // Canyon echo for the robotic voice
    const delay = ac.createDelay(0.6);
    delay.delayTime.setValueAtTime(0.22, now);
    const fb = ac.createGain();
    fb.gain.setValueAtTime(0.32, now);
    delay.connect(fb);
    fb.connect(delay);
    delay.connect(master);

    // Deep robotic chordal carrier (C2 + G2)
    const osc1 = ac.createOscillator();
    osc1.type = 'sawtooth';
    osc1.frequency.setValueAtTime(68, now);
    osc1.frequency.linearRampToValueAtTime(64, now + 1.5);
    osc1.frequency.linearRampToValueAtTime(55, now + duration);

    const osc2 = ac.createOscillator();
    osc2.type = 'sawtooth';
    osc2.frequency.setValueAtTime(102, now);
    osc2.frequency.linearRampToValueAtTime(96, now + 1.5);
    osc2.frequency.linearRampToValueAtTime(82.5, now + duration);

    // Formant 1 ("W" -> "EE" -> "Z" -> "L" -> "EE")
    const f1 = ac.createBiquadFilter();
    f1.type = 'bandpass';
    f1.Q.setValueAtTime(5.5, now);
    f1.frequency.setValueAtTime(260, now);
    f1.frequency.exponentialRampToValueAtTime(320, now + 0.35);
    f1.frequency.setValueAtTime(320, now + 1.45);
    f1.frequency.exponentialRampToValueAtTime(380, now + 1.65);
    f1.frequency.exponentialRampToValueAtTime(290, now + 2.1);

    // Formant 2
    const f2 = ac.createBiquadFilter();
    f2.type = 'bandpass';
    f2.Q.setValueAtTime(6.5, now);
    f2.frequency.setValueAtTime(650, now);
    f2.frequency.exponentialRampToValueAtTime(2150, now + 0.38);
    f2.frequency.exponentialRampToValueAtTime(1750, now + 1.45);
    f2.frequency.exponentialRampToValueAtTime(1150, now + 1.62);
    f2.frequency.exponentialRampToValueAtTime(2250, now + 2.05);

    const f1Gain = ac.createGain();
    f1Gain.gain.setValueAtTime(0.85, now);
    const f2Gain = ac.createGain();
    f2Gain.gain.setValueAtTime(0.55, now);

    osc1.connect(f1);
    osc2.connect(f1);
    osc1.connect(f2);
    osc2.connect(f2);
    f1.connect(f1Gain);
    f2.connect(f2Gain);
    f1Gain.connect(master);
    f2Gain.connect(master);
    f1Gain.connect(delay);
    f2Gain.connect(delay);

    // Voiced "ZZZZZ" sibilance during middle syllable (0.55s -> 1.55s)
    const zLen = Math.floor(ac.sampleRate * 1.1);
    const zBuf = ac.createBuffer(1, zLen, ac.sampleRate);
    const zData = zBuf.getChannelData(0);
    for (let i = 0; i < zLen; i += 1) {
      zData[i] = Math.random() * 2 - 1;
    }
    const zSrc = ac.createBufferSource();
    zSrc.buffer = zBuf;
    const zFilter = ac.createBiquadFilter();
    zFilter.type = 'bandpass';
    zFilter.frequency.setValueAtTime(3600, now + 0.55);
    zFilter.Q.setValueAtTime(3.2, now + 0.55);
    const zGain = ac.createGain();
    zGain.gain.setValueAtTime(0.001, now + 0.55);
    zGain.gain.linearRampToValueAtTime(0.14, now + 0.72);
    zGain.gain.setValueAtTime(0.13, now + 1.35);
    zGain.gain.exponentialRampToValueAtTime(0.001, now + 1.6);
    zSrc.connect(zFilter);
    zFilter.connect(zGain);
    zGain.connect(master);

    osc1.start(now);
    osc2.start(now);
    zSrc.start(now + 0.55);
    osc1.stop(now + duration + 0.05);
    osc2.stop(now + duration + 0.05);
    zSrc.stop(now + 1.65);

    // Crystalline compilation sparkles along the wavefront
    for (let i = 0; i < 16; i += 1) {
      const t = now + 0.22 + i * 0.16;
      const chime = ac.createOscillator();
      chime.type = 'sine';
      chime.frequency.setValueAtTime(880 + (i % 6) * 220, t);
      const cg = ac.createGain();
      cg.gain.setValueAtTime(0.001, t);
      cg.gain.linearRampToValueAtTime(0.04, t + 0.01);
      cg.gain.exponentialRampToValueAtTime(0.0005, t + 0.18);
      chime.connect(cg);
      cg.connect(ac.destination);
      chime.start(t);
      chime.stop(t + 0.2);
    }
  }

  function playCratesMaterialize() {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const notes = [523.25, 659.25, 783.99];
    for (let i = 0; i < notes.length; i += 1) {
      const t = ac.currentTime + i * 0.16;
      const osc = ac.createOscillator();
      osc.type = 'triangle';
      osc.frequency.setValueAtTime(notes[i], t);
      const g = ac.createGain();
      g.gain.setValueAtTime(0.001, t);
      g.gain.linearRampToValueAtTime(0.08, t + 0.015);
      g.gain.exponentialRampToValueAtTime(0.001, t + 0.32);
      osc.connect(g);
      g.connect(ac.destination);
      osc.start(t);
      osc.stop(t + 0.35);
    }
  }

  function playCratePopAndRain() {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    for (let i = 0; i < 3; i += 1) {
      const t = ac.currentTime + i * 0.065;
      const osc = ac.createOscillator();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(160 + i * 30, t);
      osc.frequency.exponentialRampToValueAtTime(48, t + 0.18);
      const g = ac.createGain();
      g.gain.setValueAtTime(0.24, t);
      g.gain.exponentialRampToValueAtTime(0.001, t + 0.22);
      osc.connect(g);
      g.connect(ac.destination);
      osc.start(t);
      osc.stop(t + 0.24);
    }
  }

  function playWesleyDrop() {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const now = ac.currentTime;
    const sub = ac.createOscillator();
    sub.type = 'sine';
    sub.frequency.setValueAtTime(98, now);
    sub.frequency.exponentialRampToValueAtTime(36, now + 0.9);
    const sg = ac.createGain();
    sg.gain.setValueAtTime(0.001, now);
    sg.gain.linearRampToValueAtTime(0.32, now + 0.08);
    sg.gain.exponentialRampToValueAtTime(0.001, now + 1.8);
    sub.connect(sg);
    sg.connect(ac.destination);
    sub.start(now);
    sub.stop(now + 1.85);
  }

  function playTick(pitchHz) {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    const now = ac.currentTime;
    const osc = ac.createOscillator();
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(pitchHz, now);
    const g = ac.createGain();
    g.gain.setValueAtTime(0.045, now);
    g.gain.exponentialRampToValueAtTime(0.001, now + 0.04);
    osc.connect(g);
    g.connect(ac.destination);
    osc.start(now);
    osc.stop(now + 0.045);
  }

  function playExplosion() {
    const ac = ensureAudio();
    if (!ac || ac.state !== 'running') return;
    playWhoosh(0.7, 90, 1400, 0.28);
    const now = ac.currentTime;
    const chord = [261.63, 392.0, 523.25, 659.25];
    for (let i = 0; i < chord.length; i += 1) {
      const osc = ac.createOscillator();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(chord[i], now);
      const g = ac.createGain();
      g.gain.setValueAtTime(0.001, now);
      g.gain.linearRampToValueAtTime(0.06, now + 0.02);
      g.gain.exponentialRampToValueAtTime(0.0005, now + 1.1);
      osc.connect(g);
      g.connect(ac.destination);
      osc.start(now);
      osc.stop(now + 1.15);
    }
  }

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
    irDissolve: 0,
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
    // Part II: 3 packages + HUD 3 + peel + pop + output slabs
    cratePixelIn: 0,
    crateAlpha: 0,
    hud3Line: 0,
    hud3Expand: 0,
    hud3Arm: 0,
    hud3Type: 0,
    peelProgress: 0,
    crateRumble: 0,
    popProgress: 0,
    outSlabRise: 0,
    outSlabFlight: 0,
    outSlabAlpha: 0,
    // Final wordmark
    wordmarkAlpha: 0,
    wordmarkZ: 70,
    wordmarkSettle: 0,
    wordmarkSheen: -0.3,
    replayFlare: 0,
    camShake: 0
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

  function spawnIrRain() {
    if (irRain.length > 0) return;
    const cx = width * 0.5;
    const cy = height * 0.48;
    const focal = Math.min(width, height) * 0.9;
    const planeW = Math.min(width * 0.86, 680);
    const planeH = planeW * (TEX_H / TEX_W);

    for (let i = 0; i < cells.length; i += 1) {
      const cell = cells[i];
      const u = (cell.u0 + cell.u1) * 0.5;
      const v = (cell.v0 + cell.v1) * 0.5;
      const p3d = planePoint(u, v, planeW, planeH, state.planeY, state.planeZ, state.planePitch);
      const pt = projectPoint(p3d.x, p3d.y, p3d.z, cx, cy, focal);
      if (!pt) continue;

      const burstX = (u - 0.5) * 140 + (Math.random() - 0.5) * 60;
      const burstY = -40 - Math.random() * 90;
      irRain.push({
        x: pt.x,
        y: pt.y,
        vx: burstX,
        vy: burstY,
        size: 3 + Math.random() * 4.5,
        color: cell.jitter > 0.55 ? '#ff8a24' : cell.jitter > 0.25 ? '#ffd280' : '#7dd3fc',
        life: 0,
        maxLife: 0.95 + Math.random() * 0.75
      });
    }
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

  function renderHudBox(lineP, expandP, armP, typeP, text, targets, boxCyRatio = 0.19) {
    const targetList = Array.isArray(targets) ? targets : targets ? [targets] : [];
    if (lineP <= 0.01 || targetList.length === 0) return;

    const cx = width * 0.5;
    const boxW = clamp(width * 0.46, 280, 520);
    const boxH = 72;
    const boxCx = cx;
    const boxCy = clamp(height * boxCyRatio, 68, height - 140);

    const curW = boxW * lineP;
    const curH = Math.max(2, boxH * expandP);
    const left = boxCx - curW * 0.5;
    const top = boxCy - curH * 0.5;

    ctx.save();

    if (armP > 0.01) {
      const startX = boxCx;
      const startY = boxCy + curH * 0.5;
      const primary = targetList[Math.floor(targetList.length / 2)];
      const elbowY = lerp(startY, primary.y, 0.36);

      const trunkLen = Math.max(1, Math.abs(elbowY - startY));
      const maxBranchLen = targetList.reduce(
        (acc, pt) => Math.max(acc, Math.hypot(pt.x - startX, pt.y - elbowY)),
        1
      );
      const totalLen = trunkLen + maxBranchLen;
      const drawLen = totalLen * armP;

      ctx.strokeStyle = `rgba(${HUD_RGB}, 0.88)`;
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.moveTo(startX, startY);
      if (drawLen <= trunkLen) {
        ctx.lineTo(startX, startY + drawLen);
        ctx.stroke();
      } else {
        ctx.lineTo(startX, elbowY);
        ctx.stroke();
        const branchFrac = clamp((drawLen - trunkLen) / maxBranchLen, 0, 1);
        for (let t = 0; t < targetList.length; t += 1) {
          const pt = targetList[t];
          ctx.beginPath();
          ctx.moveTo(startX, elbowY);
          ctx.lineTo(lerp(startX, pt.x, branchFrac), lerp(elbowY, pt.y, branchFrac));
          ctx.stroke();
        }
      }

      if (armP > 0.92) {
        const dotAlpha = (armP - 0.92) / 0.08;
        for (let t = 0; t < targetList.length; t += 1) {
          const pt = targetList[t];
          ctx.fillStyle = `rgba(${HUD_RGB}, ${dotAlpha})`;
          ctx.beginPath();
          ctx.arc(pt.x, pt.y, 3.8, 0, Math.PI * 2);
          ctx.fill();

          ctx.strokeStyle = `rgba(${HUD_RGB}, ${0.45 * dotAlpha})`;
          ctx.lineWidth = 1.2;
          ctx.beginPath();
          ctx.arc(pt.x, pt.y, 8.5, 0, Math.PI * 2);
          ctx.stroke();
        }
      }
    }

    if (expandP > 0.03) {
      ctx.fillStyle = `rgba(8, 12, 20, ${0.9 * expandP})`;
      ctx.fillRect(left, top, curW, curH);

      ctx.strokeStyle = `rgba(${HUD_RGB}, ${0.55 * expandP})`;
      ctx.lineWidth = 1.2;
      ctx.strokeRect(left, top, curW, curH);

      const br = 8;
      ctx.strokeStyle = `rgba(${HUD_RGB}, ${expandP})`;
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
      ctx.strokeStyle = `rgba(${HUD_RGB}, 0.95)`;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(left, boxCy);
      ctx.lineTo(left + curW, boxCy);
      ctx.stroke();
    }

    if (expandP > 0.75 && typeP > 0.01) {
      const visibleChars = Math.floor(text.length * typeP);
      const shown = text.slice(0, visibleChars);
      const cursorOn = typeP < 1 || Math.floor(state.starTime * 3.5) % 2 === 0;
      const fontSize = width < 600 ? 11.5 : 13.5;
      ctx.font = `500 ${fontSize}px "JetBrains Mono", "SF Mono", ui-monospace, monospace`;
      ctx.fillStyle = '#f8fafc';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(cursorOn ? `${shown}_` : shown, boxCx, boxCy);
    }

    ctx.restore();
  }

  function getCratePositions() {
    const cx = width * 0.5;
    const spread = clamp(width * 0.21, 125, 250);
    const crateW = clamp(width * 0.13, 96, 152);
    const crateH = Math.round(crateW * 0.68);
    const crateY = height * 0.69;
    return PACKAGES.map((pkg, idx) => ({
      ...pkg,
      x: cx + (idx - 1) * spread,
      y: crateY,
      w: crateW,
      h: crateH
    }));
  }

  function renderCrateLogo(index, bx, by, accent) {
    ctx.save();
    ctx.translate(bx, by + 4);
    if (index === 0) {
      // Postgres elephant silhouette
      ctx.strokeStyle = accent;
      ctx.fillStyle = 'rgba(125, 211, 252, 0.16)';
      ctx.lineWidth = 1.8;
      ctx.beginPath();
      ctx.arc(-4, -3, 12, Math.PI * 0.85, Math.PI * 2.15);
      ctx.quadraticCurveTo(13, 0, 11, 10);
      ctx.quadraticCurveTo(10, 15, 14, 15);
      ctx.lineTo(7, 15);
      ctx.quadraticCurveTo(5, 11, 5, 6);
      ctx.lineTo(-1, 6);
      ctx.lineTo(-1, 14);
      ctx.lineTo(-6, 14);
      ctx.lineTo(-6, 7);
      ctx.quadraticCurveTo(-15, 7, -15, -2);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
      ctx.fillStyle = '#f8fafc';
      ctx.beginPath();
      ctx.arc(2, -5, 1.8, 0, Math.PI * 2);
      ctx.fill();
    } else if (index === 1) {
      // TypeScript rounded square badge
      ctx.fillStyle = 'rgba(49, 120, 198, 0.28)';
      ctx.strokeStyle = '#60a5fa';
      ctx.lineWidth = 1.8;
      ctx.beginPath();
      ctx.roundRect(-16, -16, 32, 32, 5);
      ctx.fill();
      ctx.stroke();
      ctx.font = '800 15px "Inter", system-ui, sans-serif';
      ctx.fillStyle = '#f8fafc';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('TS', 2, 2);
    } else {
      // Rust cog + R emblem
      ctx.strokeStyle = accent;
      ctx.lineWidth = 1.7;
      const teeth = 10;
      ctx.beginPath();
      for (let t = 0; t < teeth * 2; t += 1) {
        const a = (t * Math.PI) / teeth;
        const r = t % 2 === 0 ? 17 : 13.5;
        const px = Math.cos(a) * r;
        const py = Math.sin(a) * r;
        if (t === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.closePath();
      ctx.stroke();
      ctx.font = '800 14px "Inter", system-ui, sans-serif';
      ctx.fillStyle = '#f8fafc';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('R', 0, 1);
    }
    ctx.restore();
  }

  function renderCrates() {
    if (state.crateAlpha <= 0.01 && state.cratePixelIn <= 0.01) return;

    const crates = getCratePositions();
    const pixelIn = state.cratePixelIn;

    for (let i = 0; i < crates.length; i += 1) {
      const cr = crates[i];
      const rumbleX = state.crateRumble * Math.sin(state.starTime * 68 + i * 2.1) * 5;
      const rumbleY = state.crateRumble * Math.cos(state.starTime * 74 + i * 1.7) * 4;
      const bx = cr.x + rumbleX;
      const by = cr.y + rumbleY;
      const left = bx - cr.w * 0.5;
      const top = by - cr.h * 0.5;

      ctx.save();
      ctx.globalAlpha = state.crateAlpha;

      // Pixelate-in effect
      if (pixelIn < 0.99) {
        const gridCols = 8;
        const gridRows = 5;
        const cw = cr.w / gridCols;
        const ch = cr.h / gridRows;
        for (let r = 0; r < gridRows; r += 1) {
          for (let c = 0; c < gridCols; c += 1) {
            const thresh =
              (((Math.sin((c + i * 7) * 12.9898 + r * 78.233) * 43758.5453) % 1) + 1) % 1;
            if (pixelIn > thresh * 0.85) {
              ctx.fillStyle =
                pixelIn - thresh < 0.18 ? 'rgba(255, 138, 36, 0.85)' : 'rgba(13, 18, 29, 0.94)';
              ctx.fillRect(left + c * cw, top + r * ch, cw + 0.5, ch + 0.5);
            }
          }
        }
      } else {
        // Solid crate body
        ctx.fillStyle = 'rgba(11, 15, 25, 0.95)';
        ctx.fillRect(left, top, cr.w, cr.h);

        ctx.strokeStyle = 'rgba(148, 163, 184, 0.55)';
        ctx.lineWidth = 1.6;
        ctx.strokeRect(left, top, cr.w, cr.h);

        // Lid (pops off upward when popProgress > 0)
        const lidLift = state.popProgress * 34;
        const lidTilt = state.popProgress * (i === 0 ? -0.22 : i === 2 ? 0.22 : 0.08);
        const lidAlpha = 1 - clamp((state.popProgress - 0.55) / 0.45, 0, 1);
        ctx.save();
        ctx.translate(bx, top + 8 - lidLift);
        ctx.rotate(lidTilt);
        ctx.globalAlpha *= lidAlpha;
        ctx.fillStyle = 'rgba(22, 29, 44, 0.98)';
        ctx.fillRect(-cr.w * 0.52, -7, cr.w * 1.04, 14);
        ctx.strokeStyle = cr.accent;
        ctx.lineWidth = 1.6;
        ctx.strokeRect(-cr.w * 0.52, -7, cr.w * 1.04, 14);
        ctx.restore();

        // Crate logo
        renderCrateLogo(i, bx, by, cr.accent);
      }

      // Orange pop flash at crate top
      if (state.popProgress > 0.01 && state.popProgress < 0.75) {
        const flashP = Math.sin((state.popProgress / 0.75) * Math.PI);
        const flashR = 54 * flashP;
        ctx.save();
        ctx.globalCompositeOperation = 'lighter';
        const grad = ctx.createRadialGradient(bx, top, 0, bx, top, flashR * 1.8);
        grad.addColorStop(0, `rgba(255, 245, 220, ${0.95 * flashP})`);
        grad.addColorStop(0.35, `rgba(255, 130, 28, ${0.75 * flashP})`);
        grad.addColorStop(1, 'rgba(255, 78, 0, 0)');
        ctx.fillStyle = grad;
        ctx.beginPath();
        ctx.arc(bx, top, flashR * 1.8, 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      }

      ctx.restore();
    }
  }

  function renderPeeledCopies(cx, cy, focal, planeW, planeH) {
    if (state.peelProgress <= 0.01 || state.peelProgress >= 0.99) return;
    const crates = getCratePositions();
    const src3d = planePoint(
      0.5,
      0.5,
      planeW,
      planeH,
      state.planeY,
      state.planeZ,
      state.planePitch
    );
    const srcPt = projectPoint(src3d.x, src3d.y, src3d.z, cx, cy, focal);
    if (!srcPt) return;

    for (let i = 0; i < crates.length; i += 1) {
      const cr = crates[i];
      const t = clamp((state.peelProgress - i * 0.08) / 0.84, 0, 1);
      if (t <= 0 || t >= 1) continue;

      const easeT = t * t * (3 - 2 * t);
      const px = lerp(srcPt.x, cr.x, easeT);
      const py = lerp(srcPt.y, cr.y - cr.h * 0.4, easeT) - Math.sin(t * Math.PI) * 35;
      const scale = lerp(0.34, 0.04, easeT);
      const rot = t * (Math.PI * 2.5) * (i === 0 ? -1 : 1);
      const w = OUT_TEX_W * scale;
      const h = OUT_TEX_H * scale;

      ctx.save();
      ctx.translate(px, py);
      ctx.rotate(rot);
      ctx.globalAlpha = 1 - Math.pow(t, 3);
      ctx.drawImage(irTex, -w * 0.5, -h * 0.5, w, h);
      ctx.restore();
    }
  }

  function renderOutputSlabs(cx, cy, focal, dt) {
    // Draw existing trails even after slabs leave
    for (let i = 0; i < 3; i += 1) {
      const trail = slabTrails[i];
      for (let t = trail.length - 1; t >= 0; t -= 1) {
        trail[t].age += dt;
        if (trail[t].age > 0.85) {
          trail.splice(t, 1);
        }
      }
      if (trail.length >= 2) {
        ctx.save();
        ctx.globalCompositeOperation = 'lighter';
        ctx.lineCap = 'round';
        for (let t = 1; t < trail.length; t += 1) {
          const prev = trail[t - 1];
          const curr = trail[t];
          const lifeAlpha = (1 - curr.age / 0.85) * 0.72;
          if (lifeAlpha <= 0.01) continue;
          ctx.strokeStyle = `rgba(${PACKAGES[i].trailRgb}, ${lifeAlpha.toFixed(3)})`;
          ctx.lineWidth = Math.max(1.2, (1 - curr.age / 0.85) * 7);
          ctx.beginPath();
          ctx.moveTo(prev.x, prev.y);
          ctx.lineTo(curr.x, curr.y);
          ctx.stroke();
        }
        ctx.restore();
      }
    }

    if (state.outSlabAlpha <= 0.01 || state.outSlabRise <= 0.01) return;

    const crates = getCratePositions();
    const slabW = clamp(width * 0.22, 160, 265);
    const slabH = slabW * (OUT_TEX_H / OUT_TEX_W);
    const spreadX = clamp(width * 0.27, 175, 320);
    const flight = state.outSlabFlight;

    for (let i = 0; i < 3; i += 1) {
      const cr = crates[i];
      const baseX = (i - 1) * spreadX;
      const startY = cr.y - cy - 10;
      const baseY = 34;

      let curX = lerp(cr.x - cx, baseX, state.outSlabRise);
      let curY = lerp(startY, baseY, state.outSlabRise);
      let curZ = 680;
      let bankRoll = 0;
      let slabAlpha = state.outSlabAlpha;

      if (flight > 0.001) {
        const intoHorizon = clamp(flight / 0.48, 0, 1);
        const turn = clamp((flight - 0.42) / 0.58, 0, 1);
        const turnEase = turn * turn;

        if (i === 1) {
          // Center one shoots straight into the vanishing point and twinkles out
          curX = lerp(baseX, 0, flight);
          curY = lerp(baseY, -12, flight);
          curZ = 680 + Math.pow(flight, 1.5) * 3200;
          slabAlpha *= 1 - clamp((flight - 0.7) / 0.28, 0, 1);
        } else {
          // Left and right fly into horizon, then bank sharply off-screen
          const dir = i === 0 ? -1 : 1;
          curZ = 680 + intoHorizon * 820 + turnEase * 520;
          curX = baseX + dir * (intoHorizon * 90 + turnEase * width * 1.45);
          curY = lerp(baseY, -18, intoHorizon) + turnEase * 30;
          bankRoll = dir * Math.sin(turn * Math.PI * 0.85) * 0.48;
          slabAlpha *= 1 - clamp((flight - 0.82) / 0.18, 0, 1);
        }
      }

      const pitch = lerp(0.15, 0.72, state.outSlabRise);
      const p0_3d = planePoint(0, 0, slabW, slabH, curY, curZ, pitch, curX);
      const p1_3d = planePoint(1, 0, slabW, slabH, curY, curZ, pitch, curX);
      const p2_3d = planePoint(1, 1, slabW, slabH, curY, curZ, pitch, curX);
      const p3_3d = planePoint(0, 1, slabW, slabH, curY, curZ, pitch, curX);

      const p0 = projectPoint(p0_3d.x, p0_3d.y, p0_3d.z, cx, cy, focal);
      const p1 = projectPoint(p1_3d.x, p1_3d.y, p1_3d.z, cx, cy, focal);
      const p2 = projectPoint(p2_3d.x, p2_3d.y, p2_3d.z, cx, cy, focal);
      const p3 = projectPoint(p3_3d.x, p3_3d.y, p3_3d.z, cx, cy, focal);
      if (!p0 || !p1 || !p2 || !p3) continue;

      const centerPt = projectPoint(curX, curY, curZ, cx, cy, focal);
      if (flight > 0.02 && centerPt && slabAlpha > 0.05) {
        slabTrails[i].push({ x: centerPt.x, y: centerPt.y, age: 0 });
      }

      if (Math.abs(bankRoll) > 0.01 && centerPt) {
        ctx.save();
        ctx.translate(centerPt.x, centerPt.y);
        ctx.rotate(bankRoll);
        ctx.translate(-centerPt.x, -centerPt.y);
        drawHorizontalStrip(
          ctx,
          outTextures[i],
          0,
          0,
          OUT_TEX_W,
          OUT_TEX_H,
          p0,
          p1,
          p2,
          p3,
          slabAlpha
        );
        ctx.restore();
      } else {
        drawHorizontalStrip(
          ctx,
          outTextures[i],
          0,
          0,
          OUT_TEX_W,
          OUT_TEX_H,
          p0,
          p1,
          p2,
          p3,
          slabAlpha
        );
      }

      // Center slab twinkle as it vanishes into the distance
      if (i === 1 && flight > 0.68 && flight < 0.98 && centerPt) {
        const tw = Math.sin(((flight - 0.68) / 0.3) * Math.PI);
        const arm = 18 * tw;
        ctx.save();
        ctx.globalCompositeOperation = 'lighter';
        ctx.strokeStyle = `rgba(255, 224, 178, ${tw.toFixed(3)})`;
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        ctx.moveTo(centerPt.x - arm, centerPt.y);
        ctx.lineTo(centerPt.x + arm, centerPt.y);
        ctx.moveTo(centerPt.x, centerPt.y - arm);
        ctx.lineTo(centerPt.x, centerPt.y + arm);
        ctx.stroke();
        ctx.fillStyle = `rgba(255, 248, 230, ${tw.toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(centerPt.x, centerPt.y, 3.2 * tw, 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      }
    }
  }

  function renderCodePlane(dt) {
    const cx = width * 0.5;
    const cy = height * 0.48;
    const focal = Math.min(width, height) * 0.9;
    const planeW = Math.min(width * 0.86, 680);
    const planeH = planeW * (TEX_H / TEX_W);

    if (state.planeAlpha > 0.01 && state.irDissolve < 0.99) {
      const dissolve = state.irDissolve;
      const jitterAmp = dissolve > 0.01 ? dissolve * 10 : 0;

      for (let i = 0; i < cells.length; i += 1) {
        const cell = cells[i];
        if (dissolve > 0.01 && dissolve > cell.jitter * 0.9 + 0.08) {
          continue;
        }

        const delta = state.waveRadius - cell.dist - cell.jitter * 0.055;
        let zOffset = 0;
        if (delta > 0 && delta < 0.24) {
          const pulse = Math.sin((delta / 0.24) * Math.PI);
          zOffset = -26 * pulse * (0.4 + cell.jitter * 0.8);
        }

        const jx = jitterAmp ? Math.sin(state.starTime * 60 + cell.col * 3.1) * jitterAmp : 0;
        const jy = jitterAmp ? Math.cos(state.starTime * 55 + cell.row * 2.7) * jitterAmp : 0;

        const p0_3d = planePoint(
          cell.u0,
          cell.v0,
          planeW,
          planeH,
          state.planeY + jy,
          state.planeZ + zOffset,
          state.planePitch,
          jx
        );
        const p1_3d = planePoint(
          cell.u1,
          cell.v0,
          planeW,
          planeH,
          state.planeY + jy,
          state.planeZ + zOffset,
          state.planePitch,
          jx
        );
        const p2_3d = planePoint(
          cell.u1,
          cell.v1,
          planeW,
          planeH,
          state.planeY + jy,
          state.planeZ + zOffset,
          state.planePitch,
          jx
        );
        const p3_3d = planePoint(
          cell.u0,
          cell.v1,
          planeW,
          planeH,
          state.planeY + jy,
          state.planeZ + zOffset,
          state.planePitch,
          jx
        );

        const p0 = projectPoint(p0_3d.x, p0_3d.y, p0_3d.z, cx, cy, focal);
        const p1 = projectPoint(p1_3d.x, p1_3d.y, p1_3d.z, cx, cy, focal);
        const p2 = projectPoint(p2_3d.x, p2_3d.y, p2_3d.z, cx, cy, focal);
        const p3 = projectPoint(p3_3d.x, p3_3d.y, p3_3d.z, cx, cy, focal);
        if (!p0 || !p1 || !p2 || !p3) continue;

        const sx = cell.u0 * TEX_W;
        const sy = cell.v0 * TEX_H;
        const sw = (cell.u1 - cell.u0) * TEX_W;
        const sh = (cell.v1 - cell.v0) * TEX_H;

        if (dissolve > 0.01 && dissolve > cell.jitter * 0.9 - 0.1) {
          ctx.globalAlpha = state.planeAlpha * (1 - dissolve * 0.5);
          drawFilledQuad(
            ctx,
            p0,
            p1,
            p2,
            p3,
            cell.jitter > 0.5 ? 'rgba(255, 138, 36, 0.9)' : 'rgba(18, 24, 38, 0.92)'
          );
          ctx.globalAlpha = 1;
        } else if (delta <= 0) {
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
                Math.abs(
                  Math.sin((cell.col * 2 + px) * 12.9898 + (cell.row * 2 + py) * 78.233) *
                    43758.5453
                ) % 1;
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
    }

    if (state.waveRadius > 0.08 && state.waveRadius < 1.18 && state.beamPower > 0.15) {
      if (Math.random() < 0.65) {
        spawnWesleySmoke(cx, cy, focal, planeW, planeH);
      }
    }

    if (state.beamPower > 0.01) {
      const hit3d = planePoint(
        HIT_U,
        HIT_V,
        planeW,
        planeH,
        state.planeY,
        state.planeZ,
        state.planePitch
      );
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

    renderCrates();
    renderPeeledCopies(cx, cy, focal, planeW, planeH);
    renderOutputSlabs(cx, cy, focal, dt);

    if (irRain.length > 0) {
      ctx.save();
      for (let i = irRain.length - 1; i >= 0; i -= 1) {
        const p = irRain[i];
        p.life += dt;
        if (p.life >= p.maxLife) {
          irRain.splice(i, 1);
          continue;
        }
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.vy += 340 * dt;
        p.vx *= 0.985;
        const a = 1 - p.life / p.maxLife;
        ctx.globalAlpha = a * a;
        ctx.fillStyle = p.color;
        ctx.fillRect(p.x, p.y, p.size, p.size);
      }
      ctx.restore();
    }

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

    // HUD 1 & HUD 2 target points on the slab
    const hud1Pt3d = planePoint(
      0.34,
      0.36,
      planeW,
      planeH,
      state.planeY,
      state.planeZ,
      state.planePitch
    );
    const hud1Pt = projectPoint(hud1Pt3d.x, hud1Pt3d.y, hud1Pt3d.z, cx, cy, focal);
    renderHudBox(
      state.hud1Line,
      state.hud1Expand,
      state.hud1Arm,
      state.hud1Type,
      HUD_SDL_TEXT,
      hud1Pt,
      0.19
    );

    const hud2Pt3d = planePoint(
      0.52,
      0.42,
      planeW,
      planeH,
      state.planeY,
      state.planeZ,
      state.planePitch
    );
    const hud2Pt = projectPoint(hud2Pt3d.x, hud2Pt3d.y, hud2Pt3d.z, cx, cy, focal);
    renderHudBox(
      state.hud2Line,
      state.hud2Expand,
      state.hud2Arm,
      state.hud2Type,
      HUD_IR_TEXT,
      hud2Pt,
      0.19
    );

    // HUD 3 sits in the gap below the JSON-IR slab and branches to all 3 crates
    const crates = getCratePositions();
    const hud3Targets = crates.map((cr) => ({ x: cr.x, y: cr.y - cr.h * 0.5 + 4 }));
    renderHudBox(
      state.hud3Line,
      state.hud3Expand,
      state.hud3Arm,
      state.hud3Type,
      HUD_EXT_TEXT,
      hud3Targets,
      0.48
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

      // Subtle anamorphic horizontal flare bar behind WESLEY
      const barW = clamp(width * 0.62, 320, 820) * state.wordmarkSettle;
      const barGrad = ctx.createLinearGradient(-barW * 0.5, 0, barW * 0.5, 0);
      barGrad.addColorStop(0, 'rgba(255, 138, 36, 0)');
      barGrad.addColorStop(0.5, `rgba(255, 196, 120, ${0.32 * state.wordmarkSettle})`);
      barGrad.addColorStop(1, 'rgba(255, 138, 36, 0)');
      ctx.fillStyle = barGrad;
      ctx.fillRect(-barW * 0.5, -1, barW, 2);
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

    // Specular metallic sheen sweep across WESLEY after "ANYTHING."
    if (state.wordmarkSheen > -0.25 && state.wordmarkSheen < 1.25) {
      const textW = ctx.measureText('WESLEY').width;
      const sx = lerp(-textW * 0.65, textW * 0.65, state.wordmarkSheen);
      const sheenGrad = ctx.createLinearGradient(sx - 65, -fontSize * 0.5, sx + 65, fontSize * 0.5);
      sheenGrad.addColorStop(0, 'rgba(255, 255, 255, 0)');
      sheenGrad.addColorStop(0.35, 'rgba(255, 232, 190, 0.35)');
      sheenGrad.addColorStop(0.5, 'rgba(255, 255, 255, 0.95)');
      sheenGrad.addColorStop(0.65, 'rgba(255, 170, 80, 0.4)');
      sheenGrad.addColorStop(1, 'rgba(255, 255, 255, 0)');
      ctx.fillStyle = sheenGrad;
      ctx.shadowBlur = 0;
      ctx.fillText('WESLEY', 0, 0);
    }
    ctx.restore();
  }

  function renderReplayFlare() {
    if (state.replayFlare <= 0.005) return;
    const f = state.replayFlare;
    const fx = width * 0.62;
    const fy = height * 0.24;

    ctx.save();
    // Anamorphic star flare
    const maxR = Math.hypot(width, height) * 0.95;
    const r = lerp(12, maxR, f);
    const grad = ctx.createRadialGradient(fx, fy, 0, fx, fy, r);
    grad.addColorStop(0, `rgba(255, 255, 255, ${clamp(f * 1.4, 0, 1)})`);
    grad.addColorStop(0.25, `rgba(255, 224, 178, ${clamp(f * 1.15, 0, 0.96)})`);
    grad.addColorStop(0.6, `rgba(255, 140, 40, ${clamp(f * 0.7, 0, 0.7)})`);
    grad.addColorStop(1, 'rgba(255, 255, 255, 0)');
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, width, height);

    // Full-screen whiteout wash at peak
    if (f > 0.35) {
      const wash = clamp((f - 0.35) / 0.65, 0, 1);
      ctx.fillStyle = `rgba(255, 250, 242, ${wash * 0.94})`;
      ctx.fillRect(0, 0, width, height);
    }
    ctx.restore();
  }

  function triggerShake(amount = 6) {
    state.camShake = amount;
    gsap.to(state, { camShake: 0, duration: 0.32, ease: 'power3.out', overwrite: 'auto' });
  }

  function render(dt) {
    if (!width || !height) return;
    ctx.clearRect(0, 0, width, height);
    ctx.save();
    if (state.camShake > 0.05) {
      const sx = (Math.random() - 0.5) * 2 * state.camShake;
      const sy = (Math.random() - 0.5) * 2 * state.camShake;
      ctx.translate(sx, sy);
    }
    renderStars(state.starTime);
    renderCodePlane(dt);
    renderWordmark();
    renderReplayFlare();
    ctx.restore();
  }

  function startCompileCarousel(instantFinal = false) {
    if (carouselTl) {
      carouselTl.kill();
      carouselTl = null;
    }
    if (instantFinal) {
      targetEl.textContent = 'ANYTHING.';
      targetEl.dataset.anything = 'true';
      gsap.set(targetEl, { clearProps: 'transform,opacity' });
      return;
    }

    targetEl.textContent = COMPILE_TARGETS[0].word;
    targetEl.dataset.anything = 'false';
    gsap.set(targetEl, { rotationX: 0, scale: 1, opacity: 1 });

    carouselTl = gsap.timeline();
    let cursor = 0.55;

    for (let i = 1; i < COMPILE_TARGETS.length; i += 1) {
      const step = COMPILE_TARGETS[i];
      carouselTl
        .to(
          targetEl,
          { rotationX: 90, opacity: 0.25, duration: step.flip, ease: 'power2.in' },
          cursor
        )
        .call(() => {
          targetEl.textContent = step.word;
          playTick(440 + i * 55);
          gsap.set(targetEl, { rotationX: -90 });
        })
        .to(targetEl, { rotationX: 0, opacity: 1, duration: step.flip, ease: 'power2.out' });
      cursor += step.flip * 2 + step.hold;
    }

    // Explode & reveal "ANYTHING."
    carouselTl
      .to(targetEl, { scale: 1.28, opacity: 0, duration: 0.08, ease: 'power2.in' }, cursor)
      .call(() => {
        const rect = targetEl.getBoundingClientRect();
        const ex = rect.left + rect.width * 0.45;
        const ey = rect.top + rect.height * 0.5;
        spawnSparks(ex, ey, 46);
        playExplosion();
        triggerShake(5.5);
        targetEl.textContent = 'ANYTHING.';
        targetEl.dataset.anything = 'true';
        gsap.set(targetEl, { rotationX: 0, scale: 0.55, opacity: 0 });
      })
      .to(targetEl, { scale: 1, opacity: 1, duration: 0.45, ease: 'back.out(2.2)' })
      .fromTo(
        state,
        { wordmarkSheen: -0.25 },
        { wordmarkSheen: 1.25, duration: 0.95, ease: 'power2.inOut' },
        '+=0.15'
      );
  }

  function showOverlay(instantFinal = false) {
    if (overlayShown) return;
    overlayShown = true;
    overlay.dataset.visible = 'true';
    skipBtn.hidden = true;
    startCompileCarousel(instantFinal);
  }

  function hideOverlay() {
    overlayShown = false;
    overlay.dataset.visible = 'false';
    skipBtn.hidden = false;
    if (carouselTl) {
      carouselTl.kill();
      carouselTl = null;
    }
    targetEl.textContent = COMPILE_TARGETS[0].word;
    targetEl.dataset.anything = 'false';
    gsap.set(targetEl, { clearProps: 'transform,opacity' });
  }

  // Master GSAP Timeline
  const tl = gsap.timeline({ paused: true });

  // 1. Twinkle in empty dark space (0.0s -> 1.4s)
  tl.addLabel('stars', 0)
    .call(() => playStarChime(1760), [], 0.25)
    .call(() => playStarChime(2349), [], 0.78);

  // 2. GraphQL slab emerges from behind and tilts forward (1.4s -> 3.5s)
  tl.addLabel('graphql-enter', 1.4);
  tl.call(() => playWhoosh(1.4, 110, 680, 0.24), [], 'graphql-enter')
    .to(state, { planeAlpha: 1, duration: 0.45, ease: 'power2.out' }, 'graphql-enter')
    .to(
      state,
      { planeZ: 460, planeY: 58, planePitch: 0.92, duration: 2.1, ease: 'power3.out' },
      'graphql-enter'
    );

  // 3. FIRST PAUSE — GraphQL SDL HUD (3.5s -> 7.2s)
  tl.addLabel('hud-sdl', 3.5);
  tl.call(() => playHudChirp(true), [], 'hud-sdl')
    .to(state, { hud1Line: 1, duration: 0.24, ease: 'power2.out' }, 'hud-sdl')
    .to(state, { hud1Expand: 1, duration: 0.28, ease: 'power2.out' }, 'hud-sdl+=0.2')
    .to(state, { hud1Arm: 1, duration: 0.34, ease: 'power2.out' }, 'hud-sdl+=0.36')
    .call(() => playTypeBurst(1.3), [], 'hud-sdl+=0.55')
    .to(state, { hud1Type: 1, duration: 1.35, ease: 'none' }, 'hud-sdl+=0.55')
    .call(() => playHudChirp(false), [], 'hud-sdl+=2.95')
    .to(state, { hud1Arm: 0, duration: 0.26, ease: 'power2.in' }, 'hud-sdl+=2.95')
    .to(state, { hud1Type: 0, duration: 0.12, ease: 'none' }, 'hud-sdl+=2.95')
    .to(state, { hud1Expand: 0, duration: 0.24, ease: 'power2.in' }, 'hud-sdl+=3.18')
    .to(state, { hud1Line: 0, duration: 0.22, ease: 'power2.in' }, 'hud-sdl+=3.42');

  // 4. UNPAUSE — Slides into the distance while orange beam shoots in & compiles (7.25s -> 10.55s)
  tl.addLabel('beam-hit', 7.25);
  tl.call(() => playBeamLaser(3.0), [], 'beam-hit')
    .to(state, { planeZ: 710, planeY: 42, duration: 3.3, ease: 'none' }, 'beam-hit')
    .to(state, { beamIn: 1, beamPower: 1, duration: 0.22, ease: 'power2.out' }, 'beam-hit')
    .to(state, { waveRadius: 1.25, duration: 2.85, ease: 'power1.inOut' }, 'beam-hit+=0.15')
    .to(state, { beamPower: 0, duration: 0.35, ease: 'power2.in' }, 'beam-hit+=2.95');

  // 5. SECOND PAUSE — JSON-IR HUD (10.55s -> 14.35s)
  tl.addLabel('hud-ir', 10.55);
  tl.call(() => playHudChirp(true), [], 'hud-ir')
    .to(state, { hud2Line: 1, duration: 0.24, ease: 'power2.out' }, 'hud-ir')
    .to(state, { hud2Expand: 1, duration: 0.28, ease: 'power2.out' }, 'hud-ir+=0.2')
    .to(state, { hud2Arm: 1, duration: 0.34, ease: 'power2.out' }, 'hud-ir+=0.36')
    .call(() => playTypeBurst(1.4), [], 'hud-ir+=0.55')
    .to(state, { hud2Type: 1, duration: 1.45, ease: 'none' }, 'hud-ir+=0.55')
    .call(() => playHudChirp(false), [], 'hud-ir+=3.05')
    .to(state, { hud2Arm: 0, duration: 0.26, ease: 'power2.in' }, 'hud-ir+=3.05')
    .to(state, { hud2Type: 0, duration: 0.12, ease: 'none' }, 'hud-ir+=3.05')
    .to(state, { hud2Expand: 0, duration: 0.24, ease: 'power2.in' }, 'hud-ir+=3.28')
    .to(state, { hud2Line: 0, duration: 0.22, ease: 'power2.in' }, 'hud-ir+=3.52');

  // 6. PART II PAUSE — JSON-IR slides up, 3 crates pixelate in, HUD 3 explains extensions (14.4s -> 19.8s)
  tl.addLabel('extensions-pause', 14.4);
  tl.to(
    state,
    { planeY: -175, planeZ: 920, duration: 0.9, ease: 'power2.inOut' },
    'extensions-pause'
  )
    .call(() => playCratesMaterialize(), [], 'extensions-pause+=0.5')
    .to(
      state,
      { crateAlpha: 1, cratePixelIn: 1, duration: 1.0, ease: 'power2.out' },
      'extensions-pause+=0.45'
    )
    .call(() => playHudChirp(true), [], 'extensions-pause+=1.5')
    .to(state, { hud3Line: 1, duration: 0.24, ease: 'power2.out' }, 'extensions-pause+=1.5')
    .to(state, { hud3Expand: 1, duration: 0.28, ease: 'power2.out' }, 'extensions-pause+=1.7')
    .to(state, { hud3Arm: 1, duration: 0.34, ease: 'power2.out' }, 'extensions-pause+=1.86')
    .call(() => playTypeBurst(1.4), [], 'extensions-pause+=2.05')
    .to(state, { hud3Type: 1, duration: 1.45, ease: 'none' }, 'extensions-pause+=2.05')
    .call(() => playHudChirp(false), [], 'extensions-pause+=4.55')
    .to(state, { hud3Arm: 0, duration: 0.24, ease: 'power2.in' }, 'extensions-pause+=4.55')
    .to(state, { hud3Type: 0, duration: 0.12, ease: 'none' }, 'extensions-pause+=4.55')
    .to(state, { hud3Expand: 0, duration: 0.24, ease: 'power2.in' }, 'extensions-pause+=4.78')
    .to(state, { hud3Line: 0, duration: 0.22, ease: 'power2.in' }, 'extensions-pause+=5.02');

  // 7. UNPAUSE — Copies peel off into crates, main JSON-IR explodes into raining pixels, crates rumble & pop, 3 slabs fly & bank into horizon (19.8s -> 24.4s)
  tl.addLabel('lower-burst', 19.8);
  tl.call(() => playWhoosh(0.85, 520, 160, 0.18), [], 'lower-burst')
    .to(state, { peelProgress: 1, duration: 1.15, ease: 'power2.inOut' }, 'lower-burst')
    .call(spawnIrRain, [], 'lower-burst+=0.22')
    .to(state, { irDissolve: 1, planeAlpha: 0, duration: 0.08, ease: 'none' }, 'lower-burst+=0.22')
    .to(state, { crateRumble: 1, duration: 0.25, ease: 'power2.in' }, 'lower-burst+=0.85')
    .to(state, { crateRumble: 0, duration: 0.2, ease: 'power2.out' }, 'lower-burst+=1.15')
    .call(
      () => {
        playCratePopAndRain();
        triggerShake(6.5);
      },
      [],
      'lower-burst+=1.1'
    )
    .to(state, { popProgress: 1, duration: 0.7, ease: 'power2.out' }, 'lower-burst+=1.1')
    .to(
      state,
      { outSlabAlpha: 1, outSlabRise: 1, duration: 0.9, ease: 'power3.out' },
      'lower-burst+=1.2'
    )
    .to(state, { crateAlpha: 0, duration: 0.5, ease: 'power2.in' }, 'lower-burst+=2.2')
    // Fly into horizon: left banks left, center twinkles into vanishing point, right banks right
    .call(() => playStereoShipWhoosh(1.45), [], 'lower-burst+=2.85')
    .to(state, { outSlabFlight: 1, duration: 1.55, ease: 'power2.in' }, 'lower-burst+=2.75');

  // 8. "WESLEY" emerges from behind, moving toward vanishing point, and stops centered (24.1s -> 26.9s)
  tl.addLabel('wesley-enter', 24.1);
  tl.call(() => playWhoosh(1.3, 95, 520, 0.26), [], 'wesley-enter')
    .to(state, { wordmarkAlpha: 1, duration: 0.55, ease: 'power2.out' }, 'wesley-enter')
    .call(
      () => {
        playWesleyDrop();
        playEagleScreech(1.1);
        triggerShake(7.5);
      },
      [],
      'wesley-enter+=0.25'
    )
    .to(state, { wordmarkZ: 420, duration: 2.8, ease: 'power4.out' }, 'wesley-enter')
    .to(state, { wordmarkSettle: 1, duration: 0.9, ease: 'power2.out' }, 'wesley-enter+=1.9')
    .call(showOverlay, [], 'wesley-enter+=2.55');

  gsap.ticker.add((_time, deltaMs) => {
    const dt = Math.min(deltaMs / 1000, 0.05);
    if (seekTime === null) {
      state.starTime += dt;
    }
    render(dt);
  });

  let replaying = false;
  function replay() {
    if (replaying) return;
    replaying = true;
    playStarChime(2637);
    const flareTl = gsap.timeline({
      onComplete: () => {
        replaying = false;
      }
    });
    flareTl
      .to(state, { replayFlare: 1, duration: 0.48, ease: 'power2.in' })
      .call(() => {
        sparks.length = 0;
        wesleySmoke.length = 0;
        irRain.length = 0;
        slabTrails[0].length = 0;
        slabTrails[1].length = 0;
        slabTrails[2].length = 0;
        state.wordmarkSheen = -0.3;
        hideOverlay();
        tl.pause(0);
      })
      .to(state, { replayFlare: 0, duration: 0.52, ease: 'power2.out' })
      .call(() => {
        tl.play(0);
      });
  }

  function skip() {
    sparks.length = 0;
    wesleySmoke.length = 0;
    irRain.length = 0;
    slabTrails[0].length = 0;
    slabTrails[1].length = 0;
    slabTrails[2].length = 0;
    tl.progress(1);
    showOverlay(reducedMotion);
    render(0.016);
  }

  function toggleSound() {
    soundEnabled = !soundEnabled;
    if (soundEnabled) {
      ensureAudio();
      soundBtn.setAttribute('aria-pressed', 'true');
      soundBtn.textContent = 'Sound: On';
    } else {
      soundBtn.setAttribute('aria-pressed', 'false');
      soundBtn.textContent = 'Sound: Off';
    }
  }

  let started = false;
  function startShow() {
    if (started) return;
    started = true;
    launchGate.dataset.hidden = 'true';
    ensureAudio();
    tl.play(0);
  }

  window.addEventListener('resize', resize);
  launchBtn.addEventListener('click', startShow);
  soundBtn.addEventListener('click', toggleSound);
  skipBtn.addEventListener('click', () => {
    started = true;
    launchGate.dataset.hidden = 'true';
    skip();
  });
  replayBtn.addEventListener('click', () => {
    started = true;
    launchGate.dataset.hidden = 'true';
    ensureAudio();
    replay();
  });
  window.addEventListener('keydown', (event) => {
    if (!started && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      startShow();
      return;
    }
    if (event.key === 'r' || event.key === 'R') {
      started = true;
      launchGate.dataset.hidden = 'true';
      ensureAudio();
      replay();
    } else if (event.key === 'm' || event.key === 'M') {
      toggleSound();
    } else if (event.key === 'Escape' && !overlayShown) {
      started = true;
      launchGate.dataset.hidden = 'true';
      skip();
    }
  });

  resize();

  if (reducedMotion) {
    started = true;
    launchGate.dataset.hidden = 'true';
    skip();
  } else if (seekTime !== null) {
    started = true;
    launchGate.dataset.hidden = 'true';
    state.starTime = seekTime;
    tl.seek(seekTime);
    if (seekTime >= 26.65) {
      showOverlay(true);
    }
    render(0.016);
  }
}

initHero();
