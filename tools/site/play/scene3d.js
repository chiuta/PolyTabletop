// Backend canvas 2D pentru cadrele 3D (`Match::scene3d_json`). Fără dependențe; modul ES, testabil în Node.
// Operații (vezi polytabletop-scene/README.md): ["p",pts,fill,stroke] ["e",cx,cy,rx,ry,rot,fill,stroke]
// ["t",x,y,text,size,color,bold,align,rot,skx,sx] ["s",pts,alpha,blur]; culori [r,g,b,a(0..255)].
const rgba = (c) => `rgba(${c[0]},${c[1]},${c[2]},${(c[3] / 255).toFixed(3)})`;
import { pixelRatio } from './scene.js';
const FONT = 'system-ui,-apple-system,"Segoe UI",Roboto,sans-serif';

function path(c, p) {
  c.beginPath();
  c.moveTo(p[0], p[1]);
  for (let i = 2; i + 1 < p.length; i += 2) c.lineTo(p[i], p[i + 1]);
  c.closePath();
}

function paint(c, fill, st) {
  c.fillStyle = rgba(fill);
  c.fill();
  if (st && st[0]) {
    c.strokeStyle = rgba(st[0]);
    c.lineWidth = st[1] || 1;
    c.lineJoin = 'round';
    c.stroke();
  }
}

/** Desenează un cadru (obiect parsat din `scene3d_json`) pe `c`. `dpr` = raport pixeli dispozitiv / CSS. */
export function drawFrame(c, f, dpr = 1) {
  c.setTransform(dpr, 0, 0, dpr, 0, 0);
  const g = c.createLinearGradient(0, 0, 0, f.h);
  g.addColorStop(0, rgba(f.bg[0]));
  g.addColorStop(1, rgba(f.bg[1]));
  c.fillStyle = g;
  c.fillRect(0, 0, f.w, f.h);
  let n = 0;
  for (const o of f.ops) {
    switch (o[0]) {
      case 'p':
        if (o[1].length < 6) break;
        path(c, o[1]);
        paint(c, o[2], o[3]);
        n++;
        break;
      case 'e': {
        const rx = Math.abs(o[3]), ry = Math.abs(o[4]);
        if (!(rx > 0 && ry > 0)) break;
        c.beginPath();
        c.ellipse(o[1], o[2], rx, ry, o[5], 0, Math.PI * 2);
        paint(c, o[6], o[7]);
        n++;
        break;
      }
      case 't': {
        c.save();
        c.setTransform(dpr, 0, 0, dpr, 0, 0);
        c.translate(o[1], o[2]);
        c.rotate(o[8]);
        c.transform(o[10], 0, o[9], 1, 0, 0);
        c.font = `${o[6] ? '700 ' : ''}${Math.max(1, o[4])}px ${FONT}`;
        c.textAlign = o[7] === 1 ? 'center' : o[7] === 2 ? 'right' : 'left';
        c.textBaseline = 'middle';
        c.fillStyle = rgba(o[5]);
        c.fillText(o[3], 0, 0);
        c.restore();
        n++;
        break;
      }
      case 's': {
        if (o[1].length < 6 || !(o[2] > 0)) break;
        // umbră estompată: poligonul se desenează în afara ecranului, umbra (shadowOffset nu e afectat de transformare) cade în loc
        const OFF = 20000;
        c.save();
        c.setTransform(1, 0, 0, 1, 0, 0);
        c.shadowColor = `rgba(0,0,0,${(o[2] / 255).toFixed(3)})`;
        c.shadowBlur = Math.max(0, o[3]) * dpr;
        c.shadowOffsetX = OFF * dpr;
        c.shadowOffsetY = 0;
        c.translate(-OFF * dpr, 0);
        c.scale(dpr, dpr);
        path(c, o[1]);
        c.fillStyle = '#000';
        c.fill();
        c.restore();
        n++;
        break;
      }
    }
  }
  return n;
}

const fin = (v) => (Number.isFinite(v) ? v : 0);
const clamp = (v, a, b) => Math.min(b, Math.max(a, fin(v)));
// Orbitare: deplasarea unui singur eveniment e plafonată (un salt uriaș de pointer nu mai aruncă camera sub masă);
// aceeași limită și în Rust (`Camera::orbit`). Masa e un opritor: un eveniment nu trece de la deasupra la dedesubt.
export const MAX_ORBIT_STEP = 90;
export const HORIZON = 0.03;
const ease = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
const angDiff = (a, b) => { let d = (b - a) % (2 * Math.PI); if (d > Math.PI) d -= 2 * Math.PI; if (d < -Math.PI) d += 2 * Math.PI; return d; };

/**
 * Scena 3D interactivă. `o`: { getMatch():Match|null, getDark():bool, getAnim():bool, getHeight(w):number,
 * onResult(r), canClick():bool, onChange?() }. Match: scene3d_json, scene3d_click, cam3_orbit/zoom/pan/reset/preset/json.
 */
export function createStage3(cv, o) {
  const win = typeof window !== 'undefined' ? window : {};
  const raf = o.raf || ((f) => win.requestAnimationFrame(f));
  const caf = o.caf || ((i) => win.cancelAnimationFrame(i));
  const now = o.now || (() => (typeof performance !== 'undefined' ? performance.now() : Date.now()));
  // animation: the page's own switch AND not 'reduce motion' (system setting or the accessibility panel)
  const animOn = () => (o.getAnim ? !!o.getAnim() : false) && !(win.PTX && win.PTX.get && win.PTX.get('rm'));
  const ptrs = new Map();
  let g2 = null, g2used = false;
  const st = {
    cam: { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 }, view: null, frame: null,
    w: 0, h: 0, dpr: 1, loop: 0, hover: false, drag: false, vel: [0, 0], ease: null, t0: now(), pending: null,
    lastClick: null, draws: 0,
    // calitate adaptivă: media duratei unui desen; peste prag, rezoluția scade în trepte (telefoane slabe), niciodată sub 1 px/px
    q: 1, ms: 0, slow: 0,
    // încadrare automată: cât timp utilizatorul nu a orbitat / dat zoom / mutat vederea, camera de pornire se recalculează
    // la start de joc și la redimensionare (Match::cam3_home_pitch / cam3_fit: toată masa încape, înclinare după aspect)
    user: false, match: null, fits: 0,
  };
  const M = () => o.getMatch();
  const setCam = (j) => { if (j) { try { st.cam = typeof j === 'string' ? JSON.parse(j) : j; } catch (e) { /* păstrează */ } } };
  const cur = () => st.view || st.cam;
  const size = () => {
    const r = cv.getBoundingClientRect ? cv.getBoundingClientRect() : { width: 0 };
    const par = cv.parentElement;
    const w = clamp(Math.floor((par && par.clientWidth) || r.width || 600), 280, 4096);
    const h = clamp(Math.floor(o.getHeight ? o.getHeight(w) : w * 0.75), 240, 4096);
    return [w, h];
  };

  // Auto zoom (docs/ptx): on by default; turns off once the user zooms / pans by hand (the shared button turns it back on and refits)
  const autoOn = () => (o.autoOn ? o.autoOn() : !win.PTX || !win.PTX.get || !!win.PTX.get('auto'));
  const userMoved = () => { if (o.onUser) o.onUser(); else if (win.PTX && win.PTX.set) win.PTX.set('auto', false); };
  function autoFit(m, w, h) {
    const fresh = m !== st.match;
    if (fresh) { st.match = m; st.user = false; st.vel = [0, 0]; }
    if ((!fresh && !autoOn()) || st.user || st.drag || st.ease || typeof m.cam3_home !== 'function' || typeof m.cam3_fit !== 'function') return;
    let hm = null;
    try { hm = JSON.parse(m.cam3_home(w, h)); } catch (e) { return; }
    const c = st.cam, near = (a, b) => Math.abs((a || 0) - (b || 0)) < 0.004;
    if (hm && Number.isFinite(hm.pitch) && !(near(hm.pitch, c.pitch) && near(hm.dist, c.dist) && near(hm.px, c.px) && near(hm.py, c.py) && near(0, c.yaw))) {
      try { setCam(m.cam3_fit(w, h)); st.fits++; } catch (e) { console.error(e); }
    }
  }

  function draw() {
    const m = M();
    if (!m) return;
    const [w, h] = size();
    const dpr = Math.max(1, Math.min(3, pixelRatio(w, h, { q: st.q })));
    if (w !== st.w || h !== st.h || dpr !== st.dpr) {
      st.w = w; st.h = h; st.dpr = dpr;
      cv.width = Math.round(w * dpr); cv.height = Math.round(h * dpr);
      if (cv.style) { cv.style.width = w + 'px'; cv.style.height = h + 'px'; }
    }
    autoFit(m, w, h);
    const v = cur();
    const t = animOn() ? (now() - st.t0) / 1000 : 0;
    let f;
    try { f = JSON.parse(m.scene3d_json(w, h, v.yaw, v.pitch, v.dist, t, !!o.getDark())); } catch (e) { console.error(e); return; }
    st.frame = f;
    const t0 = now();
    drawFrame(cv.getContext('2d'), f, dpr);
    st.draws++;
    // durata desenului (fără parsarea JSON): EMA; 12 desene lente la rând (> 20 ms) => rezoluția × 0.75 (minim 0.5 din cea nativă)
    const dt = now() - t0;
    st.ms = st.ms ? st.ms * 0.8 + dt * 0.2 : dt;
    if (st.ms > 20 && (st.drag || st.ease)) { if (++st.slow >= 12 && st.q > 0.5) { st.q = Math.max(0.5, st.q * 0.75); st.slow = 0; st.ms = 0; } } else st.slow = 0;
  }

  function wantLoop() {
    return st.drag || st.ease || Math.abs(st.vel[0]) + Math.abs(st.vel[1]) > 0.02 ||
      (animOn() && (st.hover || st.focus));
  }
  let last = now();
  function tick() {
    st.loop = 0;
    const t = now(), dt = clamp(t - last, 0, 64); last = t;
    if (st.ease) {
      const k = clamp((t - st.ease.t0) / st.ease.ms, 0, 1), e = ease(k), a = st.ease.a, b = st.ease.b;
      st.view = { yaw: a.yaw + angDiff(a.yaw, b.yaw) * e, pitch: a.pitch + (b.pitch - a.pitch) * e, dist: a.dist * Math.pow(b.dist / a.dist, e), px: b.px, py: b.py };
      if (k >= 1) { st.view = null; st.ease = null; }
    } else if (!st.drag && (st.vel[0] || st.vel[1])) {
      const m = M();
      if (m) {
        // inerția nu trece camera sub masă: la orizont se oprește pe verticală (sub masă se ajunge doar prin drag)
        if (st.cam.pitch > 0 && st.cam.pitch <= HORIZON + 1e-3 && st.vel[1] < 0) st.vel[1] = 0;
        setCam(m.cam3_orbit(st.vel[0] * dt, st.vel[1] * dt));
        if (st.cam.pitch > 0 && st.cam.pitch <= HORIZON + 1e-3 && st.vel[1] < 0) st.vel[1] = 0;
      }
      const d = Math.pow(0.88, dt / 16);
      st.vel = [st.vel[0] * d, st.vel[1] * d];
      if (Math.abs(st.vel[0]) + Math.abs(st.vel[1]) < 0.02) st.vel = [0, 0];
    }
    draw();
    if (o.onChange) o.onChange(cur());
    if (wantLoop()) { last = t; st.loop = raf(tick); }
  }
  const render = () => { if (!st.loop) { last = now(); st.loop = raf(tick); } };
  // stop = lona se ascunde / jocul se schimbă: nimic din gesturile în curs nu mai are voie să acționeze
  // (un click amânat nu trebuie să joace o mutare după ce vederea 3D a fost ascunsă; degete „fantomă” nu rămân)
  const stop = () => {
    if (st.loop) { caf(st.loop); st.loop = 0; }
    clearTimeout(st.pending); st.pending = null; st.lastClick = null;
    ptrs.clear(); g2 = null; g2used = false; st.drag = false; st.vel = [0, 0]; st.ease = null; st.view = null;
  };

  function glide(fn) {
    const m = M();
    if (!m) return;
    const a = { ...cur() };
    st.vel = [0, 0];
    setCam(fn(m));
    const b = { ...st.cam };
    const still = Math.abs(a.yaw - b.yaw) + Math.abs(a.pitch - b.pitch) + Math.abs(a.dist - b.dist) < 1e-4;
    if (still || !animOn()) { st.view = null; st.ease = null; } else { st.view = a; st.ease = { a, b, t0: now(), ms: 450 }; }
    render();
  }
  const reset = () => { st.user = false; glide((m) => m.cam3_reset()); };
  const preset = (top) => { st.user = true; userMoved(); glide((m) => m.cam3_preset(top)); };
  const orbit = (dx, dy) => { st.user = true; dx = clamp(dx, -MAX_ORBIT_STEP, MAX_ORBIT_STEP); dy = clamp(dy, -MAX_ORBIT_STEP, MAX_ORBIT_STEP); const m = M(); if (m) { st.view = null; st.ease = null; setCam(m.cam3_orbit(dx, dy)); render(); } };
  const zoom = (f) => { if (!(Number.isFinite(f) && f > 0)) return; st.user = true; userMoved(); f = clamp(f, 0.01, 100); const m = M(); if (m) { st.view = null; st.ease = null; setCam(m.cam3_zoom(f)); render(); } };
  const pan = (dx, dy) => { st.user = true; userMoved(); dx = clamp(dx, -1e4, 1e4); dy = clamp(dy, -1e4, 1e4); const m = M(); if (m) { st.view = null; st.ease = null; setCam(m.cam3_pan(dx, dy, st.w, st.h)); render(); } };

  function fire(x, y) {
    const m = M();
    if (!m || (o.canClick && !o.canClick())) return;
    const v = cur();
    let r;
    try { r = JSON.parse(m.scene3d_click(x, y, st.w, st.h, v.yaw, v.pitch, v.dist)); } catch (e) { console.error(e); return; }
    o.onResult(r);
    render();
  }
  function local(e) {
    const r = cv.getBoundingClientRect();
    return [(e.clientX - r.left) * (st.w / (r.width || st.w || 1)), (e.clientY - r.top) * (st.h / (r.height || st.h || 1))];
  }
  function click(x, y, e) {
    const l = st.lastClick, t = now();
    if (l && t - l.t < 300 && Math.hypot(l.x - x, l.y - y) < 24) {
      clearTimeout(st.pending); st.pending = null; st.lastClick = null; reset(); return;
    }
    st.lastClick = { x, y, t };
    clearTimeout(st.pending);
    st.pending = setTimeout(() => { st.pending = null; fire(x, y); }, 220);
  }

  const two = () => { const a = [...ptrs.values()]; return { d: Math.hypot(a[0].x - a[1].x, a[0].y - a[1].y) || 1, cx: (a[0].x + a[1].x) / 2, cy: (a[0].y + a[1].y) / 2 }; };
  cv.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'mouse' && e.button !== 0 && e.button !== 2) return;
    if (!Number.isFinite(e.clientX) || !Number.isFinite(e.clientY)) return;
    try { cv.setPointerCapture(e.pointerId); } catch (_) { /* ignorat */ }
    ptrs.set(e.pointerId, { x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, btn: e.button, shift: e.shiftKey || e.ctrlKey || e.metaKey, moved: false, t: now() });
    st.vel = [0, 0]; st.ease = null; st.view = null;
    if (ptrs.size === 2) g2 = two();
    st.drag = true; render();
  });
  cv.addEventListener('pointermove', (e) => {
    const p = ptrs.get(e.pointerId);
    if (!p) return;
    if (!Number.isFinite(e.clientX) || !Number.isFinite(e.clientY)) return;
    const dx = e.clientX - p.x, dy = e.clientY - p.y;
    p.x = e.clientX; p.y = e.clientY;
    if (!p.moved && Math.hypot(e.clientX - p.sx, e.clientY - p.sy) > (e.pointerType === 'mouse' ? 4 : 8)) p.moved = true;
    if (!p.moved) return;
    if (ptrs.size >= 2) {
      const n = two();
      if (g2) { zoom(g2.d / n.d); pan(n.cx - g2.cx, n.cy - g2.cy); }
      g2 = n; g2used = true;
      for (const q of ptrs.values()) q.moved = true;
    } else if (p.btn === 2 || p.shift) pan(dx, dy);
    else {
      orbit(dx, dy);
      const ts = Number.isFinite(e.timeStamp) ? e.timeStamp : now();
      const dt = clamp(ts - (p.lt || ts - 16), 1, 1000);
      p.lt = ts; p.lm = now();
      st.vel = [clamp(st.vel[0] * 0.5 + (dx / dt) * 0.5, -0.6, 0.6), clamp(st.vel[1] * 0.5 + (dy / dt) * 0.5, -0.6, 0.6)];
    }
    e.preventDefault && e.preventDefault();
  });
  const up = (e) => {
    const p = ptrs.get(e.pointerId);
    if (!p) return;
    ptrs.delete(e.pointerId);
    g2 = null;
    if (ptrs.size === 1) { for (const q of ptrs.values()) q.moved = true; }
    if (ptrs.size === 0) {
      st.drag = false;
      const orbiting = p.moved && p.btn === 0 && !p.shift && !g2used;
      if (e.type === 'pointerup' && !p.moved && p.btn === 0 && !p.shift) { st.vel = [0, 0]; click(...local(e), e); }
      else if (!orbiting || e.type === 'pointercancel' || now() - (p.lm || 0) > 80 || !animOn()) st.vel = [0, 0];
      g2used = false;
    } else st.vel = [0, 0];
    render();
  };
  cv.addEventListener('pointerup', up);
  cv.addEventListener('pointercancel', up);
  // captura pierdută fără pointerup (alt-tab, element scos din DOM): ca o anulare, ca să nu rămână un deget „fantomă”
  cv.addEventListener('lostpointercapture', (e) => { if (ptrs.has(e.pointerId)) up({ pointerId: e.pointerId, type: 'pointercancel' }); });
  cv.addEventListener('contextmenu', (e) => e.preventDefault());
  cv.addEventListener('pointerenter', () => { st.hover = true; render(); });
  cv.addEventListener('pointerleave', () => { st.hover = false; render(); });
  cv.addEventListener('focus', () => { st.focus = true; render(); });
  cv.addEventListener('blur', () => { st.focus = false; render(); });
  cv.addEventListener('wheel', (e) => {
    e.preventDefault();
    const k = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 400 : 1;
    const dy = clamp(fin(e.deltaY) * k, -300, 300);
    if (dy) zoom(Math.exp(dy * (e.ctrlKey ? 0.01 : 0.0015)));   // ciupirea pe trackpad vine ca roată + ctrlKey, cu deplasări mici
  }, { passive: false });
  cv.addEventListener('dblclick', (e) => { e.preventDefault(); clearTimeout(st.pending); st.pending = null; st.lastClick = null; reset(); });
  cv.addEventListener('keydown', (e) => {
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    const k = e.key;
    const step = e.shiftKey ? 10 : 30;
    let h = true;
    if (k === 'ArrowLeft') orbit(-step, 0);
    else if (k === 'ArrowRight') orbit(step, 0);
    else if (k === 'ArrowUp') { if (!(st.cam.pitch > 0 && st.cam.pitch <= HORIZON + 0.02)) orbit(0, -step); } // tastele se opresc la masă; sub masă: tasta B
    else if (k === 'ArrowDown') orbit(0, step);
    else if (k === '+' || k === '=') zoom(0.85);
    else if (k === '-' || k === '_') zoom(1 / 0.85);
    else if (k === '0' || k === 'Home') reset();
    else if (k === 'PageUp') zoom(0.85);
    else if (k === 'PageDown') zoom(1 / 0.85);
    else if (k === 't' || k === 'T') preset(true);
    else if (k === 'b' || k === 'B') preset(false);
    else h = false;
    if (h) e.preventDefault();
  });

  /** Back to the automatic fit (the shared Auto button): the whole table fits the box again. */
  const refit = () => { st.user = false; st.ease = null; st.view = null; st.vel = [0, 0]; const m = M(); if (m) { const [w, h] = size(); autoFit(m, w, h); render(); } };
  if (win.PTX && win.PTX.stage) win.PTX.stage();
  if (win.addEventListener) win.addEventListener('ptx', (e) => { const d = e.detail || {}; if ((d.k === 'auto' && d.v) || d.k === '*') refit(); else if (st.match) render(); });
  return {
    st, render, stop, reset, preset, orbit, zoom, pan, draw, refit,
    top: () => preset(true), bottom: () => preset(false),
    sync() { const m = M(); if (m) setCam(m.cam3_json()); },
  };
}
