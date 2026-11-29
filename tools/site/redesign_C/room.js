// PolyTabletop "Table": the 3D game room. A lamp-lit table, one stack of boxes per category, a fan of game boxes per
// category page, a lid that opens into the live game. Everything is drawn with the op format of docs/play/scene3d.js
// (drawFrame: polygons, ellipses, text, shadows) from a tiny perspective projector; no WebGL, no images, no deps.
// Felt and wood are procedural (seeded noise, deterministic). The flat HTML list in app.js is the accessible twin.
import { drawFrame } from '../../play/scene3d.js';

const TAU = Math.PI * 2;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const lerp = (a, b, t) => a + (b - a) * t;
const ease = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
const angDiff = (a, b) => { let d = (b - a) % TAU; if (d > Math.PI) d -= TAU; if (d < -Math.PI) d += TAU; return d; };
const FONT = 'system-ui,-apple-system,"Segoe UI",Roboto,"Noto Sans","Noto Sans Hebrew","Noto Sans Armenian",sans-serif';
export function hash(s) { let h = 2166136261; for (let i = 0; i < s.length; i++) { h ^= s.charCodeAt(i); h = Math.imul(h, 16777619); } return h >>> 0; }
function rng(seed) { let s = (seed >>> 0) || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; }; }

export const CAT_COLORS = {
  abstract: [74, 132, 186], cards: [178, 50, 60], classic: [160, 116, 64], coop: [58, 152, 112], deduction: [116, 84, 156], dice: [222, 152, 42],
  family: [214, 112, 72], kids: [238, 172, 62], minis: [92, 104, 116], party: [204, 72, 134], rpg: [136, 62, 52], strategy: [48, 112, 154],
  tcg: [62, 84, 174], words: [104, 154, 62],
};
export const catColor = (c) => CAT_COLORS[c] || [120 + (hash(c) % 100), 100 + (hash(c + 'g') % 80), 90 + (hash(c + 'b') % 90)];
export const rgbCss = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;

/** Layout shared by the room and the minimap. Portrait phones get a table that is long on the screen's vertical axis. */
export function layoutFor(cats, portrait) {
  const rows = portrait ? [3, 3, 3, 3, 2] : [5, 4, 5];
  const sx = portrait ? 2.9 : 2.9, sz = portrait ? 2.6 : 2.7;
  const pos = []; let i = 0;
  rows.forEach((n, r) => { for (let c = 0; c < n && i < cats.length; c++, i++) pos.push({ x: (c - (n - 1) / 2) * sx, z: (r - (rows.length - 1) / 2) * sz }); });
  const hx = portrait ? 4.5 : 7.7, hz = portrait ? 6.8 : 4.7;
  const cols = portrait ? 3 : 6, nrows = portrait ? 7 : 4;
  const cw = (2 * hx - (portrait ? 1.2 : 1.6)) / cols, cd = (2 * hz - 1.3) / nrows;
  return { portrait, hx, hz, stacks: pos, cols, rows: nrows, per: cols * nrows, cw, cd, bw: cw - 0.34, bd: cd - 0.4 };
}
export function slotPos(L, i) {
  const c = i % L.cols, r = Math.floor(i / L.cols);
  return { x: (c - (L.cols - 1) / 2) * L.cw, z: (r - (L.rows - 1) / 2) * L.cd };
}

const PAL = {
  dark: { bg: [[[24, 14, 8, 255], [58, 36, 20, 255]], 0.34], felt: [30, 84, 62], wood: [92, 56, 30], ink: [255, 238, 206], chip: [18, 10, 4, 170], glow: 0.26, vig: 0.62 },
  light: { bg: [[[236, 222, 196, 255], [196, 170, 132, 255]], 0.62], felt: [86, 140, 108], wood: [150, 104, 62], ink: [48, 30, 14], chip: [255, 246, 226, 205], glow: 0.14, vig: 0.22 },
};

let texCache = {};
function feltPattern(ctx, dark) {
  const key = dark ? 'd' : 'l';
  if (texCache[key]) return texCache[key];
  const c = document.createElement('canvas'); c.width = c.height = 96;
  const g = c.getContext('2d'); const r = rng(7771);
  for (let i = 0; i < 900; i++) { const v = r(); g.fillStyle = v < 0.5 ? 'rgba(255,255,255,0.07)' : 'rgba(0,0,0,0.10)'; g.fillRect(Math.floor(r() * 96), Math.floor(r() * 96), 1 + (r() < 0.2 ? 1 : 0), 1); }
  g.strokeStyle = 'rgba(0,0,0,0.05)'; g.lineWidth = 1;
  for (let i = -96; i < 96; i += 4) { g.beginPath(); g.moveTo(i, 0); g.lineTo(i + 96, 96); g.stroke(); }
  return (texCache[key] = ctx.createPattern(c, 'repeat'));
}

/** Creates the room on canvas `cv`. o: {getDark, getAnim, cats:[{id,name,n}], onTapStack(cat), onTapGame(id), onHover(hit|null,x,y), onChange(state), onFocus(text)} */
export function createRoom(cv, o) {
  let cats = o.cats || [], games = {}, catIdx = {};
  cats.forEach((x, i) => { catIdx[x.id] = i; });
  const S = { cam: { yaw: 0, pitch: 0.82, dist: 16, tx: 0, ty: 0.2, tz: 0 }, level: 'room', cat: null, page: 0, oth: 1, fan: 1, lid: 0, lidId: null, hover: null, focus: -1 };
  let force = false, L = null, W = 0, H = 0, dpr = 1, hits = [], order = [], anims = [], raf = 0, paused = false, filter = '', matches = null, drag = false, vel = [0, 0];
  const dark = () => (o.getDark ? !!o.getDark() : true);
  const animOn = () => (o.getAnim ? !!o.getAnim() : true);
  const ptrs = new Map();

  function setCats(c) { cats = c; catIdx = {}; cats.forEach((x, i) => { catIdx[x.id] = i; }); if (W) relayout(); wake(); }
  function setGames(g) { games = g; wake(); }
  const list = () => {
    const a = games[S.cat] || [];
    return matches ? a.filter((g) => matches.has(g.id)) : a;
  };
  const pages = () => Math.max(1, Math.ceil(list().length / (L ? L.per : 24)));
  const state = () => ({ level: S.level, cat: S.cat, page: S.page, pages: pages(), lidId: S.lidId });
  const notify = () => { if (o.onChange) o.onChange(state()); };

  // ---------- poses
  // Numeric fit: smallest distance at which the table corners and the stack tops (plus label room) project inside the margins.
  const fitPose = (pose, hx, hz, top) => {
    const pts = []; for (const sx of [-1, 1]) for (const sz of [-1, 1]) { pts.push([sx * hx, 0, sz * hz]); pts.push([sx * (hx - 0.9), top, sz * (hz - 0.9)]); }
    const mx = Math.min(24, W * 0.04), mt = 56 + (L.portrait ? 0 : 10), mb = H < 520 ? 60 : 78;
    const inside = (d) => { const P = projector({ ...pose, dist: d }); return pts.every((q) => { const r = P.p(q[0], q[1], q[2]); return r[2] > 0.5 && r[0] >= mx && r[0] <= W - mx && r[1] >= mt && r[1] <= H - mb; }); };
    let lo = 4, hi = 90; for (let i = 0; i < 22; i++) { const m = (lo + hi) / 2; if (inside(m)) hi = m; else lo = m; }
    return { ...pose, dist: hi };
  };
  const roomPose = () => fitPose({ yaw: 0, pitch: L.portrait ? 1.2 : 0.84, dist: 20, tx: 0, ty: 0.2, tz: 0 }, L.hx, L.hz, 1.9);
  const catPose = () => fitPose({ yaw: 0, pitch: L.portrait ? 1.3 : 0.95, dist: 20, tx: 0, ty: 0.2, tz: 0 }, L.hx, L.hz, 0.7);
  const stackPose = (i) => { const s = L.stacks[i] || { x: 0, z: 0 }; return { yaw: 0, pitch: 0.72, dist: L.portrait ? 7.5 : 6, tx: s.x, ty: 0.5, tz: s.z }; };
  const boxPose = (sl) => ({ yaw: 0, pitch: 1.2, dist: L.portrait ? 4.6 : 3.7, tx: sl.x, ty: 0.2, tz: sl.z });
  const basePose = () => (S.level === 'cat' ? catPose() : roomPose());

  function relayout() {
    const portrait = W / Math.max(1, H) < 0.95;
    const was = L && L.portrait;
    L = layoutFor(cats, portrait);
    if (was !== undefined && was !== portrait) { S.cam = basePose(); }
    if (S.page >= pages()) S.page = pages() - 1;
  }

  // ---------- animation
  const now = () => (typeof performance !== 'undefined' ? performance.now() : Date.now());
  function setKey(k, v) { if (k === 'cam') S.cam = { ...v }; else S[k] = v; }
  function animate(key, to, ms, delay = 0) {
    return new Promise((res) => {
      anims = anims.filter((a) => { if (a.key === key) { a.res(false); return false; } return true; });
      if (!animOn() || force || ms <= 0) { setKey(key, to); res(true); wake(); return; }
      anims.push({ key, from: key === 'cam' ? { ...S.cam } : S[key], to, t0: now() + delay, ms, res });
      wake();
    });
  }
  function stepAnims(t) {
    for (const a of anims.slice()) {
      if (t < a.t0) continue;
      const k = clamp((t - a.t0) / a.ms, 0, 1), e = ease(k);
      if (a.key === 'cam') {
        const f = a.from, g = a.to;
        S.cam = { yaw: f.yaw + angDiff(f.yaw, g.yaw) * e, pitch: lerp(f.pitch, g.pitch, e), dist: f.dist * Math.pow(g.dist / f.dist, e), tx: lerp(f.tx, g.tx, e), ty: lerp(f.ty, g.ty, e), tz: lerp(f.tz, g.tz, e) };
      } else S[a.key] = lerp(a.from, a.to, e);
      if (k >= 1) { anims.splice(anims.indexOf(a), 1); a.res(true); }
    }
  }

  // ---------- navigation (all promise based; every call is safe to interrupt)
  async function openCat(cat, opt = {}) {
    const i = catIdx[cat]; if (i == null || !L) return;
    if (S.level === 'cat' && S.cat === cat) { if (opt.page != null) await setPage(opt.page); return; }
    S.cat = cat; S.level = 'cat'; S.page = clamp(opt.page || 0, 0, pages() - 1); S.fan = 0; S.focus = -1; notify();
    if (opt.quick) { await Promise.all([animate('oth', 0, 260), animate('cam', catPose(), 380), animate('fan', 1, 420)]); return; }
    await animate('cam', stackPose(i), 380);
    await Promise.all([animate('oth', 0, 420), animate('fan', 1, 760, 60), animate('cam', catPose(), 820)]);
  }
  async function leaveCat() {
    if (S.level !== 'cat') return;
    if (S.lidId) await closeLid();
    await Promise.all([animate('fan', 0, 420), animate('oth', 1, 520, 120), animate('cam', roomPose(), 700)]);
    S.level = 'room'; S.cat = null; S.focus = -1; notify();
  }
  async function setPage(p) {
    p = clamp(p, 0, pages() - 1); if (p === S.page && S.fan >= 1) return;
    S.page = p; S.focus = -1; S.fan = 0; notify(); await animate('fan', 1, 520);
  }
  const catOf = (id) => { for (const c of Object.keys(games)) if (games[c].some((g) => g.id === id)) return c; return null; };
  async function openGame(id, opt = {}) {
    const c = catOf(id); if (!c || !L) return false;
    if (opt.instant) force = true;
    try {
      if (matches && !matches.has(id)) setFilter('');
      const idx = games[c].findIndex((g) => g.id === id), pg = Math.floor(idx / L.per);
      if (S.level !== 'cat' || S.cat !== c) { S.oth = 0; await openCat(c, { page: pg, quick: true }); } else if (pg !== S.page) await setPage(pg);
      S.fan = 1; S.oth = 0;
      const sl = slotPos(L, idx % L.per);
      S.lidId = id;
      await animate('cam', boxPose(sl), 520);
      await animate('lid', 1, 380);
    } finally { force = false; }
    notify();
    return true;
  }
  async function closeLid() { await animate('lid', 0, 300); S.lidId = null; if (S.level === 'cat') await animate('cam', catPose(), 460); notify(); }
  function setFilter(q) {
    filter = q || '';
    if (!filter) matches = null;
    else { const f = filter; matches = new Set(); for (const c of Object.keys(games)) for (const g of games[c]) if (g.k.includes(f)) matches.add(g.id); }
    S.page = 0; S.focus = -1; wake(); notify();
  }
  function resetView() { return animate('cam', basePose(), 450); }

  // ---------- projection
  function projector(cam) {
    const c = cam || S.cam, cp = Math.cos(c.pitch), sp = Math.sin(c.pitch);
    const ex = c.tx + c.dist * Math.sin(c.yaw) * cp, ey = c.ty + c.dist * sp, ez = c.tz + c.dist * Math.cos(c.yaw) * cp;
    let fx = c.tx - ex, fy = c.ty - ey, fz = c.tz - ez; const fl = Math.hypot(fx, fy, fz); fx /= fl; fy /= fl; fz /= fl;
    let rx = -fz, rz = fx; const rl = Math.hypot(rx, rz) || 1; rx /= rl; rz /= rl;
    const ux = -rz * fy, uy = rz * fx - rx * fz, uz = rx * fy;
    const fp = 0.95 * H;
    const p = (x, y, z) => { const vx = x - ex, vy = y - ey, vz = z - ez; const zc = vx * fx + vy * fy + vz * fz; const k = fp / Math.max(zc, 0.05); return [W / 2 + (vx * rx + vz * rz) * k, H / 2 - (vx * ux + vy * uy + vz * uz) * k, zc]; };
    return { p, eye: [ex, ey, ez], fp, right: [rx, rz], fwd: [fx, fz], sp };
  }

  // ---------- geometry
  function prism(poly, y0, y1, tf) {
    const n = poly.length; let cx = 0, cz = 0; for (const q of poly) { cx += q[0]; cz += q[1]; } cx /= n; cz /= n;
    const T = tf || ((p) => p), TN = tf ? tf.n : (v) => v, faces = [];
    for (let i = 0; i < n; i++) {
      const a = poly[i], b = poly[(i + 1) % n]; let nx = b[1] - a[1], nz = -(b[0] - a[0]); const l = Math.hypot(nx, nz) || 1; nx /= l; nz /= l;
      if (nx * ((a[0] + b[0]) / 2 - cx) + nz * ((a[1] + b[1]) / 2 - cz) < 0) { nx = -nx; nz = -nz; }
      faces.push({ p: [T([a[0], y0, a[1]]), T([b[0], y0, b[1]]), T([b[0], y1, b[1]]), T([a[0], y1, a[1]])], n: TN([nx, 0, nz]), k: 'w' });
    }
    faces.push({ p: poly.map((q) => T([q[0], y1, q[1]])), n: TN([0, 1, 0]), k: 't' });
    return faces;
  }
  const rect = (cx, cz, w, d, ang) => { const c = Math.cos(ang), s = Math.sin(ang); return [[-w / 2, -d / 2], [w / 2, -d / 2], [w / 2, d / 2], [-w / 2, d / 2]].map(([x, z]) => [cx + x * c - z * s, cz + x * s + z * c]); };
  const centroid = (pts) => { const c = [0, 0, 0]; for (const p of pts) { c[0] += p[0]; c[1] += p[1]; c[2] += p[2]; } return c.map((v) => v / pts.length); };

  function shade(base, n, pos, extra = 0) {
    const d = dark(), l = [-0.25, 0.9, 0.35], ll = Math.hypot(...l);
    const lam = Math.max(0, (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]) / ll);
    const dx = pos[0], dz = pos[2], pool = 1 / (1 + (dx * dx + dz * dz) / 70);
    const k = (d ? 0.34 : 0.62) + (d ? 0.78 : 0.42) * lam * (0.4 + 0.6 * pool) + extra;
    return [clamp(base[0] * k * 1.04, 0, 255) | 0, clamp(base[1] * k * 0.97, 0, 255) | 0, clamp(base[2] * k * 0.9, 0, 255) | 0, 255];
  }

  // ---------- frame
  function frame() {
    const P = projector(), pal = dark() ? PAL.dark : PAL.light, A = [], B = [];
    hits = []; order = [];
    const eye = P.eye;
    const emit = (ops, faces, base, mul = 1, alpha = 255, extra = 0, stroke = null, depthLimit = 0.3) => {
      const polys = [];
      for (const f of faces) {
        const c = centroid(f.p);
        if (f.n[0] * (eye[0] - c[0]) + f.n[1] * (eye[1] - c[1]) + f.n[2] * (eye[2] - c[2]) <= 0) continue;
        const pr = f.p.map((v) => P.p(v[0], v[1], v[2]));
        if (pr.some((q) => q[2] < depthLimit)) continue;
        const flat = []; for (const q of pr) flat.push(q[0], q[1]);
        const col = shade(base, f.n, c, extra); col[3] = alpha;
        ops.push(['p', flat, col, stroke]);
        polys.push(flat);
      }
      return polys;
    };
    // table: shadow on the floor, legs, wood slab, felt
    const hx = L.hx, hz = L.hz, ch = 1.2;
    const oct = (ix, iz) => [[-hx + ix + ch, -hz + iz], [hx - ix - ch, -hz + iz], [hx - ix, -hz + iz + ch], [hx - ix, hz - iz - ch], [hx - ix - ch, hz - iz], [-hx + ix + ch, hz - iz], [-hx + ix, hz - iz - ch], [-hx + ix, -hz + iz + ch]];
    const fl = -4.6, sh = [[-hx - 1, -hz - 1], [hx + 1, -hz - 1], [hx + 1, hz + 1], [-hx - 1, hz + 1]].map((q) => P.p(q[0] + 1.2, fl, q[1] + 0.6));
    if (sh.every((q) => q[2] > 0.3)) { const fp = []; sh.forEach((q) => fp.push(q[0], q[1])); A.push(['s', fp, 150, 38]); }
    for (const [lx, lz] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) emit(A, prism(rect(lx * (hx - 1.3), lz * (hz - 1), 0.7, 0.7, 0), fl, -0.4), pal.wood, 1, 255, -0.06);
    emit(A, prism(oct(0, 0), -0.4, 0, null), pal.wood, 1, 255, 0.04);
    const feltFaces = prism(oct(0.5, 0.5), 0, 0.04, null);
    emit(A, feltFaces.filter((f) => f.k === 'w'), pal.felt, 1, 255, -0.1);
    const topF = feltFaces.find((f) => f.k === 't'); const tp = topF.p.map((v) => P.p(v[0], v[1], v[2])); const tflat = []; tp.forEach((q) => tflat.push(q[0], q[1]));
    const tcol = shade(pal.felt, [0, 1, 0], [0, 0, 0], 0.08); A.push(['p', tflat, tcol, [[0, 0, 0, 90], 1.2]]);

    // drawables, painter sorted far to near
    const items = [];
    const dist2 = (x, y, z) => (x - eye[0]) ** 2 + (y - eye[1]) ** 2 + (z - eye[2]) ** 2;
    const lit = (id) => S.hover && S.hover.id === id;
    if (S.oth > 0.02) {
      cats.forEach((c, i) => {
        const s = L.stacks[i]; if (!s) return; const isSel = S.cat === c.id;
        const alpha = isSel && S.level === 'cat' ? S.oth : S.oth, r = rng(hash(c.id)), nb = clamp(2 + Math.round(c.n / 30), 2, 5), base = catColor(c.id);
        const objs = [];
        for (let b = 0; b < nb; b++) {
          const ang = (r() - 0.5) * 0.28, ox = (r() - 0.5) * 0.14, oz = (r() - 0.5) * 0.14, y0 = b * 0.34 - (1 - S.oth) * 0.8;
          const kk = 0.86 + r() * 0.26, col = [base[0] * kk, base[1] * kk, base[2] * kk];
          objs.push({ faces: prism(rect(s.x + ox, s.z + oz, 1.72, 1.2, ang), y0, y0 + 0.32), col, y: y0 + 0.16 });
        }
        const topY = (nb - 1) * 0.34 + 0.32 - (1 - S.oth) * 0.8;
        items.push({ kind: 'stack', id: c.id, d: dist2(s.x, topY / 2, s.z), objs, alpha: clamp(S.oth, 0, 1) * 255, topY, x: s.x, z: s.z, i, lift: lit(c.id) ? 0.1 : 0 });
        order.push({ kind: 'stack', id: c.id, label: c.name + ' (' + c.n + ')' });
      });
    }
    if (S.level === 'cat' && S.fan > 0.01) {
      const arr = list(), per = L.per, from = S.page * per, st = L.stacks[catIdx[S.cat]] || { x: 0, z: 0 }, base = catColor(S.cat);
      for (let i = 0; i < per && from + i < arr.length; i++) {
        const g = arr[from + i], sl = slotPos(L, i), e = ease(clamp(S.fan * 1.5 - (i / per) * 0.5, 0, 1));
        const x = lerp(st.x, sl.x, e), z = lerp(st.z, sl.z, e), y = Math.sin(Math.PI * e) * 1.3 + (g.id === S.lidId ? 0 : (lit(g.id) ? 0.14 : 0)), r = rng(hash(g.id));
        const hh = hash(g.id + 'k'), tint = 0.72 + (hh % 45) / 100, sh = ((hh >> 8) % 60) - 30, col = [clamp(base[0] * tint + sh * 0.6, 0, 255), clamp(base[1] * tint + sh * 0.2, 0, 255), clamp(base[2] * tint - sh * 0.5, 0, 255)];
        const ang = lerp((r() - 0.5) * 0.8, 0, e), dim = matches ? 1 : 1;
        const open = g.id === S.lidId ? S.lid : 0, hy = y + 0.26, hzp = sl.z - L.bd / 2;
        const ca = Math.cos(open * 1.95), sa = Math.sin(open * 1.95);
        const tfp = (p) => { const dy = p[1] - hy, dz = p[2] - (z - L.bd / 2); return [p[0], hy + dy * ca + dz * sa, (z - L.bd / 2) + dz * ca - dy * sa]; };
        tfp.n = (v) => [v[0], v[1] * ca + v[2] * sa, v[2] * ca - v[1] * sa];
        const poly = rect(x, z, L.bw, L.bd, ang);
        items.push({ kind: 'game', id: g.id, d: dist2(x, y, z), objs: [{ faces: prism(poly, y, y + 0.26), col, y }], lid: { faces: prism(poly, y + 0.26, y + 0.35, open > 0 ? tfp : null), col: [col[0] * 1.12, col[1] * 1.12, col[2] * 1.12] }, open, x, z, y, title: g.t, alpha: 255, lift: 0, i });
        order.push({ kind: 'game', id: g.id, label: g.t });
      }
    }
    items.sort((a, b) => b.d - a.d);
    for (const it of items) {
      const polys = [];
      const hl = (S.focus >= 0 && order[S.focus] && order[S.focus].id === it.id) || lit(it.id);
      for (const ob of it.objs) polys.push(...emit(B, ob.faces, ob.col, 1, it.alpha, hl ? 0.16 : 0, hl ? [[255, 220, 140, 230], 2] : null));
      if (it.kind === 'game') {
        if (it.open > 0.02) { // open box: dark inner tray + cream card
          const inner = rect(it.x, it.z, L.bw - 0.3, L.bd - 0.3, 0); const y = it.y + 0.265;
          const ip = inner.map((q) => P.p(q[0], y, q[1])); if (ip.every((q) => q[2] > 0.3)) { const fl2 = []; ip.forEach((q) => fl2.push(q[0], q[1])); B.push(['p', fl2, [28, 18, 10, 255], null]); }
        }
        polys.push(...emit(B, it.lid.faces, it.lid.col, 1, 255, hl ? 0.18 : 0.04, hl ? [[255, 220, 140, 230], 2] : null));
      }
      if (polys.length) hits.push({ kind: it.kind, id: it.id, polys, it });
    }
    // labels
    for (const it of items) {
      if (it.kind === 'stack') {
        if (S.oth < 0.4) continue;
        const a = P.p(it.x, it.topY + 0.05, it.z); if (a[2] < 0.5) continue;
        const u = P.fp / a[2], size = clamp(u * (L.portrait ? 0.34 : 0.4), 11, 22), c = cats[it.i], t1 = c.name, t2 = String(c.n);
        const w = Math.max(t1.length * size * 0.6, 3 * size) + size, h = size * 2.5, cx = a[0], cy = a[1] - u * 0.18 - h / 2;
        const rr = size * 0.5, pts = [cx - w / 2 + rr, cy - h / 2, cx + w / 2 - rr, cy - h / 2, cx + w / 2, cy - h / 2 + rr, cx + w / 2, cy + h / 2 - rr, cx + w / 2 - rr, cy + h / 2, cx - w / 2 + rr, cy + h / 2, cx - w / 2, cy + h / 2 - rr, cx - w / 2, cy - h / 2 + rr];
        const cc = pal.chip.slice(); cc[3] *= clamp(S.oth, 0, 1);
        B.push(['p', pts, cc, [[...catColor(c.id), 230 * clamp(S.oth, 0, 1)], 2]]);
        const ink = pal.ink.slice(); ink.push(255 * clamp(S.oth, 0, 1));
        B.push(['t', cx, cy - size * 0.55, t1, size, ink, true, 1, 0, 0, 1]); B.push(['t', cx, cy + size * 0.62, t2, size * 0.86, ink, false, 1, 0, 0, 1]);
        const bb = hits.find((x) => x.id === it.id && x.kind === 'stack'); if (bb) (bb.chip ||= []).push(pts);
      } else {
        const topP = [P.p(it.x - L.bw / 2, it.y + 0.36, it.z - L.bd / 2), P.p(it.x + L.bw / 2, it.y + 0.36, it.z - L.bd / 2), P.p(it.x + L.bw / 2, it.y + 0.36, it.z + L.bd / 2), P.p(it.x - L.bw / 2, it.y + 0.36, it.z + L.bd / 2)];
        if (it.open > 0.3 || topP.some((q) => q[2] < 0.5)) continue;
        const wpx = Math.abs(topP[1][0] - topP[0][0]); if (wpx < 38) continue;
        const cx = (topP[0][0] + topP[2][0]) / 2, cy = (topP[0][1] + topP[2][1]) / 2, u = P.fp / topP[0][2];
        const size = clamp(u * 0.2, 9, 17), per = Math.max(4, Math.floor((wpx * 0.9) / (size * 0.56)));
        const lines = wrap(it.title, per, 2), lum = it.lid.col[0] * 0.3 + it.lid.col[1] * 0.59 + it.lid.col[2] * 0.11;
        const ink = lum > 150 ? [30, 18, 8, 255] : [255, 246, 226, 255];
        lines.forEach((ln, i) => B.push(['t', cx, cy + (i - (lines.length - 1) / 2) * size * 1.22, ln, size, ink, true, 1, 0, 0, 1]));
      }
    }
    return { P, pal, A, B, tflat, tcol };
  }
  function wrap(s, per, maxLines) {
    const words = String(s).split(/\s+/), out = []; let cur = '';
    for (const w of words) { if ((cur + ' ' + w).trim().length <= per) cur = (cur + ' ' + w).trim(); else { if (cur) out.push(cur); cur = w; } }
    if (cur) out.push(cur);
    if (out.length > maxLines) { out.length = maxLines; out[maxLines - 1] = out[maxLines - 1].slice(0, Math.max(1, per - 1)) + '…'; }
    return out.map((x) => (x.length > per + 1 ? x.slice(0, per) + '…' : x));
  }

  function draw() {
    if (!W || !L) return;
    const ctx = cv.getContext('2d'); if (!ctx) return;
    const f = frame(), pal = f.pal;
    drawFrame(ctx, { w: W, h: H, bg: pal.bg[0], ops: f.A }, dpr);
    // procedural felt, then the lamp pool
    ctx.save(); ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.beginPath(); for (let i = 0; i < f.tflat.length; i += 2) i ? ctx.lineTo(f.tflat[i], f.tflat[i + 1]) : ctx.moveTo(f.tflat[i], f.tflat[i + 1]); ctx.closePath(); ctx.clip();
    const pat = feltPattern(ctx, dark()); if (pat) { ctx.fillStyle = pat; ctx.fillRect(0, 0, W, H); }
    const c0 = f.P.p(0, 0, 0), u = f.P.fp / Math.max(0.5, c0[2]);
    const g = ctx.createRadialGradient(c0[0], c0[1], 0, c0[0], c0[1], Math.max(80, u * 9.5));
    g.addColorStop(0, `rgba(255,205,130,${pal.glow})`); g.addColorStop(1, 'rgba(255,205,130,0)'); ctx.fillStyle = g; ctx.fillRect(0, 0, W, H);
    ctx.restore();
    drawFrame(ctx, { w: W, h: H, bg: [[0, 0, 0, 0], [0, 0, 0, 0]], ops: f.B }, dpr);
    ctx.save(); ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const v = ctx.createRadialGradient(W / 2, H * 0.52, Math.min(W, H) * 0.35, W / 2, H * 0.52, Math.max(W, H) * 0.85);
    v.addColorStop(0, 'rgba(8,3,0,0)'); v.addColorStop(1, `rgba(8,3,0,${pal.vig})`); ctx.fillStyle = v; ctx.fillRect(0, 0, W, H);
    ctx.restore();
    cv.dataset.draws = String((+cv.dataset.draws || 0) + 1);
  }

  // ---------- loop
  function wake() { if (!raf && !paused) raf = requestAnimationFrame(tick); }
  function tick(t) {
    raf = 0; if (paused) return;
    stepAnims(now());
    if (!drag && (vel[0] || vel[1])) {
      S.cam.yaw = clamp(S.cam.yaw + vel[0] * 0.006 * 16, -1.2, 1.2); S.cam.pitch = clamp(S.cam.pitch + vel[1] * 0.005 * 16, 0.28, 1.45);
      vel = [vel[0] * 0.9, vel[1] * 0.9]; if (Math.abs(vel[0]) + Math.abs(vel[1]) < 0.01) vel = [0, 0];
    }
    draw();
    if (anims.length || drag || vel[0] || vel[1]) raf = requestAnimationFrame(tick);
  }

  // ---------- input
  const local = (e) => { const r = cv.getBoundingClientRect(); return [(e.clientX - r.left) * (W / (r.width || W)), (e.clientY - r.top) * (H / (r.height || H))]; };
  function inPoly(p, x, y) { let c = false; for (let i = 0, j = p.length - 2; i < p.length; j = i, i += 2) { const xi = p[i], yi = p[i + 1], xj = p[j], yj = p[j + 1]; if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c; } return c; }
  function pick(x, y) {
    if (S.lidId) return null;
    for (let i = hits.length - 1; i >= 0; i--) { const h = hits[i]; if (matches && h.kind === 'game' && !matches.has(h.id)) continue; for (const p of h.polys) if (inPoly(p, x, y)) return h; if (h.chip) for (const p of h.chip) if (inPoly(p, x, y)) return h; }
    return null;
  }
  function pan(dx, dy) {
    const P = projector(), s = S.cam.dist / P.fp;
    S.cam.tx = clamp(S.cam.tx - P.right[0] * dx * s + P.fwd[0] * dy * s / Math.max(0.35, P.sp), -L.hx, L.hx);
    S.cam.tz = clamp(S.cam.tz - P.right[1] * dx * s + P.fwd[1] * dy * s / Math.max(0.35, P.sp), -L.hz, L.hz);
  }
  const zoom = (f) => { S.cam.dist = clamp(S.cam.dist * f, 3.2, 70); wake(); };
  const orbit = (dx, dy) => { S.cam.yaw = clamp(S.cam.yaw + dx * 0.006, -1.2, 1.2); S.cam.pitch = clamp(S.cam.pitch + dy * 0.005, 0.28, 1.45); wake(); };
  const cancelCam = () => { anims = anims.filter((a) => { if (a.key === 'cam') { a.res(false); return false; } return true; }); };
  let g2 = null;
  const two = () => { const a = [...ptrs.values()]; return { d: Math.hypot(a[0].x - a[1].x, a[0].y - a[1].y) || 1, cx: (a[0].x + a[1].x) / 2, cy: (a[0].y + a[1].y) / 2 }; };
  cv.addEventListener('pointerdown', (e) => {
    try { cv.setPointerCapture(e.pointerId); } catch (_) { /* ignored */ }
    ptrs.set(e.pointerId, { x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, moved: false, btn: e.button, shift: e.shiftKey, t: now() });
    vel = [0, 0]; if (ptrs.size === 2) g2 = two();
    if (!S.lidId) cancelCam();
    drag = true; wake();
  });
  cv.addEventListener('pointermove', (e) => {
    const p = ptrs.get(e.pointerId);
    if (!p) { if (e.pointerType === 'mouse') { const [x, y] = local(e); const h = pick(x, y); const id = h ? h.id : null; if ((S.hover && S.hover.id) !== id) { S.hover = h ? { id: h.id, kind: h.kind } : null; cv.style.cursor = h ? 'pointer' : 'grab'; if (o.onHover) o.onHover(S.hover, e.clientX, e.clientY); wake(); } } return; }
    const dx = e.clientX - p.x, dy = e.clientY - p.y; p.x = e.clientX; p.y = e.clientY;
    if (!p.moved && Math.hypot(e.clientX - p.sx, e.clientY - p.sy) > (e.pointerType === 'mouse' ? 4 : 9)) p.moved = true;
    if (!p.moved || S.lidId) return;
    if (ptrs.size >= 2) { const n = two(); if (g2) { zoom(g2.d / n.d); pan(n.cx - g2.cx, n.cy - g2.cy); } g2 = n; for (const q of ptrs.values()) q.moved = true; }
    else if (p.btn === 2 || p.shift) pan(dx, dy);
    else { orbit(dx, dy); vel = [vel[0] * 0.5 + dx * 0.05, vel[1] * 0.5 + dy * 0.05]; }
    wake();
  });
  const up = (e) => {
    const p = ptrs.get(e.pointerId); if (!p) return; ptrs.delete(e.pointerId); g2 = null;
    if (ptrs.size === 0) {
      drag = false;
      if (e.type === 'pointerup' && !p.moved && p.btn === 0) { vel = [0, 0]; const [x, y] = local(e); const h = pick(x, y); if (h) { if (h.kind === 'stack') o.onTapStack && o.onTapStack(h.id); else o.onTapGame && o.onTapGame(h.id); } }
      else if (now() - p.t > 400) vel = [0, 0];
    } else vel = [0, 0];
    wake();
  };
  cv.addEventListener('pointerup', up); cv.addEventListener('pointercancel', up);
  cv.addEventListener('lostpointercapture', (e) => { if (ptrs.has(e.pointerId)) up({ pointerId: e.pointerId, type: 'pointercancel' }); });
  cv.addEventListener('pointerleave', () => { if (S.hover) { S.hover = null; if (o.onHover) o.onHover(null); wake(); } });
  cv.addEventListener('contextmenu', (e) => e.preventDefault());
  cv.addEventListener('wheel', (e) => { e.preventDefault(); if (S.lidId) return; cancelCam(); const k = e.deltaMode === 1 ? 16 : 1; zoom(Math.exp(clamp(e.deltaY * k, -300, 300) * 0.0015)); }, { passive: false });
  cv.addEventListener('dblclick', (e) => { e.preventDefault(); if (!S.lidId) resetView(); });
  function focusMove(d) {
    if (!order.length) return; S.focus = (S.focus + d + order.length) % order.length; const it = order[S.focus]; if (o.onFocus) o.onFocus(it.label); wake();
  }
  cv.addEventListener('keydown', (e) => {
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    const k = e.key, st = e.shiftKey ? 10 : 30; let h = true;
    if (k === 'ArrowLeft') orbit(-st, 0); else if (k === 'ArrowRight') orbit(st, 0); else if (k === 'ArrowUp') orbit(0, -st); else if (k === 'ArrowDown') orbit(0, st);
    else if (k === '+' || k === '=') zoom(0.85); else if (k === '-' || k === '_') zoom(1 / 0.85); else if (k === '0') resetView();
    else if (k === 'n' || k === '.' || k === 'PageDown') focusMove(1); else if (k === 'p' || k === ',' || k === 'PageUp') focusMove(-1);
    else if (k === 'Home') { S.focus = -1; focusMove(1); } else if (k === 'End') { S.focus = 0; focusMove(-1); }
    else if (k === 'Enter' || k === ' ') { const it = order[S.focus]; if (it) { if (it.kind === 'stack') o.onTapStack && o.onTapStack(it.id); else o.onTapGame && o.onTapGame(it.id); } else h = false; }
    else h = false;
    if (h) e.preventDefault();
  });
  cv.addEventListener('focus', () => { if (S.focus < 0 && order.length) { S.focus = 0; wake(); } });
  cv.addEventListener('blur', () => { S.focus = -1; wake(); });

  // ---------- size
  function resize() {
    const r = cv.getBoundingClientRect(); const w = Math.max(200, Math.floor(r.width)), h = Math.max(200, Math.floor(r.height));
    const d = Math.max(1, Math.min(2, (typeof devicePixelRatio === 'number' && devicePixelRatio) || 1));
    if (w === W && h === H && d === dpr) return;
    const first = !W; W = w; H = h; dpr = d; cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr);
    relayout(); if (first) S.cam = basePose(); wake();
  }
  const ro = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(() => resize()) : null;
  if (ro) ro.observe(cv);
  resize();

  return {
    S, setCats, setGames, setFilter, openCat, leaveCat, openGame, closeLid, setPage, resetView, state, pages, catOf, resize,
    zoom: (f) => { cancelCam(); zoom(f); }, orbit, draw: () => { wake(); },
    pause() { paused = true; if (raf) { cancelAnimationFrame(raf); raf = 0; } },
    resume() { paused = false; resize(); wake(); },
    redraw() { wake(); },
    /** Screen centre (CSS px, canvas space) of an interactive item of the last frame; used by tests and by the minimap helpers. */
    centerOf(id) { const h = hits.find((x) => x.id === id); if (!h) return null; let best = null, ba = -1; for (const p of h.polys) { let a = 0, cx = 0, cy = 0; for (let i = 0; i < p.length; i += 2) { const j = (i + 2) % p.length; a += p[i] * p[j + 1] - p[j] * p[i + 1]; cx += p[i]; cy += p[i + 1]; } a = Math.abs(a); if (a > ba) { ba = a; best = [cx / (p.length / 2), cy / (p.length / 2)]; } } return best; },
    firstGame() { const h = hits.find((x) => x.kind === 'game'); return h ? h.id : null; },
    layout: () => L, camera: () => ({ ...S.cam }),
    pageOf: (id) => { const c = catOf(id); return c ? Math.floor(games[c].findIndex((g) => g.id === id) / (L ? L.per : 24)) : 0; },
    destroy() { if (ro) ro.disconnect(); paused = true; },
  };
}

/** Top-down minimap (plain 2D canvas). cur: {cat, id, page}. Returns the stack index under (x,y) via `miniPick`. */
export function drawMini(cv, cats, cur, opt) {
  const w = cv.width, h = cv.height, c = cv.getContext('2d'); if (!c) return;
  const portrait = !!opt.portrait, L = layoutFor(cats, portrait);
  const sc = Math.min((w - 8) / (2 * L.hx + 1), (h - 8) / (2 * L.hz + 1));
  c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, w, h);
  const X = (x) => w / 2 + x * sc, Z = (z) => h / 2 + z * sc;
  c.fillStyle = opt.dark ? 'rgba(20,12,6,0.7)' : 'rgba(255,246,226,0.8)'; c.fillRect(0, 0, w, h);
  c.fillStyle = opt.dark ? '#1e5440' : '#5a9a78'; c.strokeStyle = opt.dark ? '#7a4a24' : '#8a5a30'; c.lineWidth = 2;
  c.beginPath(); c.rect(X(-L.hx), Z(-L.hz), 2 * L.hx * sc, 2 * L.hz * sc); c.fill(); c.stroke();
  cats.forEach((k, i) => {
    const s = L.stacks[i]; if (!s) return; const col = catColor(k.id), sel = cur && cur.cat === k.id;
    c.fillStyle = rgbCss(col); c.globalAlpha = cur && cur.cat && !sel ? 0.35 : 1;
    c.fillRect(X(s.x) - 0.86 * sc, Z(s.z) - 0.6 * sc, 1.72 * sc, 1.2 * sc);
    c.globalAlpha = 1;
    if (sel) { c.strokeStyle = '#ffd27a'; c.lineWidth = 2.5; c.strokeRect(X(s.x) - 1.1 * sc, Z(s.z) - 0.85 * sc, 2.2 * sc, 1.7 * sc); }
  });
  if (cur && cur.cat && opt.slot != null) { const sl = slotPos(L, opt.slot); c.strokeStyle = '#fff'; c.lineWidth = 2; c.strokeRect(X(sl.x) - 0.5 * sc, Z(sl.z) - 0.4 * sc, sc, 0.8 * sc); }
  if (opt.cam) { const cm = opt.cam; c.fillStyle = '#ffd27a'; const ex = cm.tx + cm.dist * Math.sin(cm.yaw) * Math.cos(cm.pitch), ez = cm.tz + cm.dist * Math.cos(cm.yaw) * Math.cos(cm.pitch); c.beginPath(); c.arc(X(clamp(ex, -L.hx, L.hx)), Z(clamp(ez, -L.hz, L.hz)), 3.5, 0, TAU); c.fill(); }
  return L;
}
export function miniPick(cv, cats, portrait, px, py) {
  const w = cv.width, h = cv.height, L = layoutFor(cats, portrait), sc = Math.min((w - 8) / (2 * L.hx + 1), (h - 8) / (2 * L.hz + 1));
  const x = (px - w / 2) / sc, z = (py - h / 2) / sc;
  for (let i = 0; i < cats.length; i++) { const s = L.stacks[i]; if (s && Math.abs(x - s.x) < 1.25 && Math.abs(z - s.z) < 1.05) return cats[i].id; }
  return null;
}
