// PolyTabletop — animații, accesibilitate și interacțiune pentru canvas-ul scenei.
// Modul ES independent; folosește scene.js. API: createStage(canvas, opts) → stage.
// Chei stabile derivate din conținut (aceeași logică ca în scene_fx.rs al backend-ului egui).

import { drawScene, hitAt, itemBox } from './scene.js';

const DUR = 300, PULSE = 1600;

/** Chei stabile: același jeton/carte în scene consecutive primește aceeași cheie. */
export function keys(s) {
  const seen = new Map();
  const nth = (sig) => { const n = (seen.get(sig) || 0) + 1; seen.set(sig, n); return sig + '#' + n; };
  return s.items.map((it) => {
    switch (it[0]) {
      case 'token': return nth(`t:${it[4]}:${it[5]}:${it[6]}`);
      case 'card': return nth('c:' + JSON.stringify(it[5]));
      case 'die': return nth('d:' + it[6]);
      case 'domino': return nth('m:' + Math.min(it[5], it[6]) + '-' + Math.max(it[5], it[6]));
      default: return null;
    }
  });
}

const ease = (t) => 1 - Math.pow(1 - Math.min(1, Math.max(0, t)), 3);
// the accessibility panel (docs/ptx) decides when it is loaded (its default is the system setting); otherwise the system setting
export const prefersReducedMotion = () => (window.PTX && window.PTX.get ? !!window.PTX.get('rm') : !!(window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches));

/** Toleranță tactilă în unități logice: `cssPx` pixeli CSS (≈ jumătate dintr-o țintă de 44 px) convertiți prin scara canvasului. */
export const touchTol = (S, cssWidth, cssPx = 22) => (cssWidth > 0 ? cssPx * (S.w / cssWidth) : cssPx);

/** Cea mai apropiată zonă clicabilă în raza `tol` (țintă tactilă generoasă), altfel -1. */
export function hitNear(s, x, y, tol) {
  const d = hitAt(s, x, y);
  if (d >= 0 || !tol) return d;
  let best = -1, bd = tol * tol;
  for (let i = 0; i < s.hits.length; i++) {
    const [k, a, b, c, h] = s.hits[i].s;
    const cx = k === 'r' ? a + c / 2 : a, cy = k === 'r' ? b + h / 2 : b;
    const dx = Math.max(Math.abs(x - cx) - (k === 'r' ? c / 2 : c), 0), dy = Math.max(Math.abs(y - cy) - (k === 'r' ? h / 2 : c), 0);
    const dd = dx * dx + dy * dy;
    if (dd <= bd) { bd = dd; best = i; }
  }
  return best;
}

function center(h) {
  const [k, a, b, c, d] = h.s;
  return k === 'r' ? [a + c / 2, b + d / 2] : [a, b];
}

/** Următoarea zonă în direcția (dx,dy) față de `from` (navigare cu săgeți). */
export function neighbor(s, from, dx, dy) {
  if (!s.hits.length) return -1;
  if (from < 0) return 0;
  const [fx, fy] = center(s.hits[from]);
  let best = -1, bs = Infinity;
  s.hits.forEach((h, i) => {
    if (i === from) return;
    const [x, y] = center(h);
    const vx = x - fx, vy = y - fy;
    const along = vx * dx + vy * dy;
    if (along <= 1) return;
    const across = Math.abs(vx * dy) + Math.abs(vy * dx);
    const sc = along + across * 2;
    if (sc < bs) { bs = sc; best = i; }
  });
  return best;
}

/**
 * opts: {getAnim():bool, getHc():bool, onActivate(i), onFocus(i, hit), announce(text)}
 * Metode: setScene(S, {instant}), render(), reset(), hover, pressed, focus.
 */
export function createStage(cv, opts = {}) {
  const st = { S: null, hover: -1, pressed: -1, focus: -1, prevPos: new Map(), prevDie: new Map(), prevBacks: [], t0: 0, raf: 0, anim: false };
  const on = () => (opts.getAnim ? opts.getAnim() : true) && !prefersReducedMotion();
  if (window.PTX && window.PTX.stage) { window.PTX.stage(); window.addEventListener('ptx', () => st.render()); }   // colour-blind patterns / high contrast / reduced motion change: repaint

  st.setScene = (S, o = {}) => {
    const old = st.S;
    const ks = keys(S);
    const sig = ks.join('|') + S.items.map((it) => (it[0] === 'token' || it[0] === 'card' || it[0] === 'die' || it[0] === 'domino' ? it[1] + ',' + it[2] : '')).join(';');
    if (old && !o.instant && sig === st.sig && old.w === S.w) { st.S = S; st.keys = ks; st.render(); return; }
    st.sig = sig;
    const keep = old && !o.instant && old.w === S.w && old.dark === S.dark && on();
    st.prevPos = new Map(); st.prevDie = new Map(); st.prevBacks = [];
    if (old && keep) {
      const ok = keys(old);
      old.items.forEach((it, i) => {
        if (ok[i]) { st.prevPos.set(ok[i], [it[1], it[2]]); if (it[0] === 'die') st.prevDie.set(ok[i], it[4]); }
        if (it[0] === 'card' && it[5].k === 'back') st.prevBacks.push(it);
      });
    }
    st.S = S; st.keys = ks; st.t0 = performance.now(); st.anim = keep;
    if (st.focus >= S.hits.length) st.focus = -1;
    st.render();
  };
  st.reset = () => { st.anim = false; st.focus = -1; st.S = null; };

  function frame(now) {
    const S = st.S, el = now - st.t0;
    const p = st.anim ? Math.min(1, el / DUR) : 1, e = ease(p);
    const fx = {};
    let items = S.items;
    if (st.anim && (p < 1)) {
      items = S.items.slice();
      S.items.forEach((it, i) => {
        const k = st.keys[i];
        if (!k) return;
        const pp = st.prevPos.get(k);
        if (pp) {
          const dx = (pp[0] - it[1]) * (1 - e), dy = (pp[1] - it[2]) * (1 - e) - (Math.abs(pp[0] - it[1]) + Math.abs(pp[1] - it[2]) > 1 ? Math.sin(Math.PI * e) * 4 : 0);
          if (dx || dy) { const c = it.slice(); c[1] += dx; c[2] += dy; items[i] = c; }
        } else if (it[0] === 'card' && it[5].k !== 'back' && st.prevBacks.some((b) => Math.abs(b[1] - it[1]) < it[3] * 0.6 && Math.abs(b[2] - it[2]) < it[4] * 0.6)) {
          // întoarcere de carte: spatele se strânge, apoi fața se deschide
          const sx = Math.abs(Math.cos(Math.PI * e));
          fx[i] = e < 0.5 ? { sx, item: st.prevBacks[0] && ['card', it[1], it[2], it[3], it[4], { k: 'back' }, 'n'] } : { sx };
        } else {
          fx[i] = { a: e };
        }
        if (it[0] === 'die') {
          const was = st.prevDie.get(k);
          if (was !== it[4]) {
            const c = items[i] === it ? it.slice() : items[i];
            c[4] = 1 + (Math.floor(now / 45) * 7 + i) % 6;
            c[1] += Math.sin(now / 25) * it[3] * 0.08 * (1 - e);
            items[i] = c;
            fx[i] = { rot: (1 - e) * Math.PI * 2 * (i % 2 ? 1 : -1) };
          }
        }
      });
    }
    return { items, fx, p, el };
  }

  st.render = () => {
    const S = st.S; if (!S) return;
    cancelAnimationFrame(st.raf);
    const ctx = cv.getContext('2d'), k = (S.w > 0 && cv.width > 0) ? cv.width / S.w : (window.devicePixelRatio || 1);   // scara = pixelii canvasului alocați de apelant / unități logice
    const now = performance.now();
    const f = frame(now);
    const scene = f.items === S.items ? S : Object.assign({}, S, { items: f.items });
    drawScene(ctx, scene, { scale: k, hover: st.hover >= 0 ? st.hover : null, fx: f.fx, hc: opts.getHc && opts.getHc() });
    ctx.save(); ctx.setTransform(k, 0, 0, k, 0, 0);
    const el = now - st.t0;
    if (st.anim && el < PULSE) {
      const t = el / PULSE;
      for (const it of S.items) {
        if (!['token', 'card', 'die', 'domino'].includes(it[0]) || it[it[0] === 'token' ? 7 : it[0] === 'card' ? 6 : it[0] === 'die' ? 5 : 7] !== 'l') continue;
        const b = itemBox(it);
        ctx.strokeStyle = S.mk[2]; ctx.globalAlpha = 0.6 * (1 - t); ctx.lineWidth = 2.4;
        const ex = 2 + t * 9;
        ctx.beginPath(); ctx.roundRect ? ctx.roundRect(b[0] - ex, b[1] - ex, b[2] + 2 * ex, b[3] + 2 * ex, 8 + t * 6) : ctx.rect(b[0] - ex, b[1] - ex, b[2] + 2 * ex, b[3] + 2 * ex);
        ctx.stroke();
      }
      ctx.globalAlpha = 1;
    }
    if (st.pressed >= 0 && S.hits[st.pressed]) shapePath(ctx, S.hits[st.pressed].s, 'rgba(0,0,0,.18)');
    if (st.focus >= 0 && S.hits[st.focus] && document.activeElement === cv) {
      const hc = (opts.getHc && opts.getHc()) || document.documentElement.classList.contains('ptx-hc');
      ctx.lineWidth = hc ? 5 : 3.5; ctx.setLineDash([]);
      shapePath(ctx, S.hits[st.focus].s, null, '#ffffff', ctx.lineWidth + 3);
      shapePath(ctx, S.hits[st.focus].s, null, hc ? '#000000' : '#1b6fe0', ctx.lineWidth);
    }
    ctx.restore();
    if (st.anim && (f.p < 1 || el < PULSE)) st.raf = requestAnimationFrame(st.render);
  };

  function shapePath(ctx, sh, fill, stroke, lw) {
    ctx.beginPath();
    if (sh[0] === 'r') { const [, x, y, w, h] = sh; ctx.roundRect ? ctx.roundRect(x - 2, y - 2, w + 4, h + 4, 9) : ctx.rect(x - 2, y - 2, w + 4, h + 4); }
    else ctx.arc(sh[1], sh[2], sh[3] + 2, 0, Math.PI * 2);
    if (fill) { ctx.fillStyle = fill; ctx.fill(); }
    if (stroke) { ctx.strokeStyle = stroke; ctx.lineWidth = lw; ctx.stroke(); }
  }

  const setFocus = (i) => {
    st.focus = i;
    if (i >= 0 && opts.onFocus) opts.onFocus(i, st.S.hits[i]);
    st.render();
  };
  cv.addEventListener('keydown', (e) => {
    const S = st.S; if (!S) return;
    const dir = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[e.key];
    if (dir) { e.preventDefault(); const n = neighbor(S, st.focus, dir[0], dir[1]); if (n >= 0) setFocus(n); else if (st.focus < 0 && S.hits.length) setFocus(0); }
    else if (e.key === 'Home') { e.preventDefault(); if (S.hits.length) setFocus(0); }
    else if (e.key === 'End') { e.preventDefault(); if (S.hits.length) setFocus(S.hits.length - 1); }
    else if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); if (st.focus >= 0 && opts.onActivate) opts.onActivate(st.focus); }
    else if (e.key === 'Escape') { if (opts.onActivate) opts.onActivate(-1); }
  });
  cv.addEventListener('focus', () => { const S = st.S; if (S && st.focus < 0 && S.hits.length && cv.matches(':focus-visible')) setFocus(0); else st.render(); });
  cv.addEventListener('blur', () => st.render());
  return st;
}
