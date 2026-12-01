/* PolyTabletop landing: tiny software-3D table scene on a 2D canvas (no WebGL, no wasm, ~9 KB).
   PTStage.create(canvas, {kind:'hero'|'board', reduced:bool}) -> {render, setView, go2d, go3d, pause, resume, destroy, setReduced}.
   Painter's algorithm: layer 0 (felt, boards, shadows) in fixed order, layer 1 (pieces, dice, cards, tiles) sorted by depth. */
(function () {
'use strict';
var TAU = Math.PI * 2, cos = Math.cos, sin = Math.sin, sqrt = Math.sqrt;
function norm(v) { var l = Math.hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; }
var LIGHT = norm([-0.45, 0.85, 0.5]);
function eul(rx, ry, rz) {   // rotation matrix (row-major 3x3): Ry * Rx * Rz
  var a = cos(rx), b = sin(rx), c = cos(ry), d = sin(ry), e = cos(rz), f = sin(rz);
  // Rz
  var z = [e, -f, 0, f, e, 0, 0, 0, 1], x = [1, 0, 0, 0, a, -b, 0, b, a], y = [c, 0, d, 0, 1, 0, -d, 0, c];
  return mul(y, mul(x, z));
}
function mul(p, q) { var r = [], i, j; for (i = 0; i < 3; i++) for (j = 0; j < 3; j++) r.push(p[i * 3] * q[j] + p[i * 3 + 1] * q[3 + j] + p[i * 3 + 2] * q[6 + j]); return r; }
function xf(m, t) { return { m: m, t: t }; }
function pv(x, p) { var m = x.m; return [m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + x.t[0], m[3] * p[0] + m[4] * p[1] + m[5] * p[2] + x.t[1], m[6] * p[0] + m[7] * p[1] + m[8] * p[2] + x.t[2]]; }
function pn(x, n) { var m = x.m; return [m[0] * n[0] + m[1] * n[1] + m[2] * n[2], m[3] * n[0] + m[4] * n[1] + m[5] * n[2], m[6] * n[0] + m[7] * n[1] + m[8] * n[2]]; }
function place(fs, x) { return fs.map(function (f) { var g = {}; for (var k in f) g[k] = f[k]; g.v = f.v.map(function (p) { return pv(x, p); }); g.n = pn(x, f.n); return g; }); }
function F(v, c, n, o) { var f = { v: v, c: c, n: n }; if (o) for (var k in o) f[k] = o[k]; return f; }
function ngon(cx, y, cz, r, k, ph) { var o = [], i; for (i = 0; i < k; i++) o.push([cx + r * cos(ph + i / k * TAU), y, cz + r * sin(ph + i / k * TAU)]); return o; }

function lathe(prof, col, seg, s) {
  var out = [], i, j;
  for (i = 0; i + 1 < prof.length; i++) {
    var a = prof[i], b = prof[i + 1], nr = b[1] - a[1], ny = -(b[0] - a[0]);
    for (j = 0; j < seg; j++) {
      var t0 = j / seg * TAU, t1 = (j + 1) / seg * TAU, tm = (t0 + t1) / 2, nn = norm([nr * cos(tm), ny, nr * sin(tm)]);
      out.push(F([[a[0] * s * cos(t0), a[1] * s, a[0] * s * sin(t0)], [a[0] * s * cos(t1), a[1] * s, a[0] * s * sin(t1)], [b[0] * s * cos(t1), b[1] * s, b[0] * s * sin(t1)], [b[0] * s * cos(t0), b[1] * s, b[0] * s * sin(t0)]], col, nn));
    }
  }
  return out;
}
function box(sx, sy, sz, col, y0) {   // 5 faces (no bottom), centred in x/z, base at y0
  var x = sx / 2, z = sz / 2, y = y0 || 0, h = y + sy;
  return [F([[-x, h, -z], [x, h, -z], [x, h, z], [-x, h, z]], col, [0, 1, 0]), F([[-x, y, z], [x, y, z], [x, h, z], [-x, h, z]], col, [0, 0, 1]), F([[x, y, -z], [-x, y, -z], [-x, h, -z], [x, h, -z]], col, [0, 0, -1]),
    F([[x, y, z], [x, y, -z], [x, h, -z], [x, h, z]], col, [1, 0, 0]), F([[-x, y, -z], [-x, y, z], [-x, h, z], [-x, h, -z]], col, [-1, 0, 0])];
}
var PROF = {
  pawn: [[.42, 0], [.42, .08], [.3, .14], [.2, .24], [.14, .5], [.26, .56], [.15, .62], [.2, .7], [.24, .84], [.2, .97], [.1, 1.04], [0, 1.06]],
  rook: [[.44, 0], [.44, .1], [.33, .17], [.29, .72], [.4, .8], [.4, 1.04], [0, 1.04]],
  bishop: [[.44, 0], [.44, .1], [.3, .17], [.2, .3], [.13, .75], [.26, .84], [.15, .9], [.24, 1.05], [.19, 1.24], [.08, 1.34], [0, 1.36]],
  queen: [[.46, 0], [.46, .1], [.32, .17], [.2, .3], [.14, .86], [.3, 1.0], [.36, 1.16], [.22, 1.2], [.2, 1.3], [.1, 1.42], [0, 1.44]],
  king: [[.46, 0], [.46, .1], [.32, .17], [.2, .3], [.14, .86], [.3, 1.0], [.34, 1.2], [.22, 1.26], [.12, 1.3], [0, 1.3]]
};
var COL = { w: [236, 224, 200], b: [58, 66, 86], wood: [120, 80, 44], felt: [14, 78, 68], gold: [226, 168, 58], red: [217, 69, 61], ink: [27, 34, 48], paper: [251, 248, 240], sq1: [233, 223, 200], sq2: [112, 150, 124] };

function chessScene(L0, L1, x0, z0, u, ry, full) {
  var X = xf(eul(0, ry, 0), [x0, 0, z0]), top = 0.1, sz = 8 * u, i, j;
  var base = place(box(sz + 0.34, top, sz + 0.34, [70, 44, 26], 0).slice(1), X); base.forEach(function (f) { L1.push(f); });
  var sq = [];
  for (i = 0; i < 8; i++) for (j = 0; j < 8; j++) {
    var cx = (i - 3.5) * u, cz = (j - 3.5) * u, h = u / 2;
    sq.push(F([[cx - h, top, cz - h], [cx + h, top, cz - h], [cx + h, top, cz + h], [cx - h, top, cz + h]], (i + j) % 2 ? COL.sq2 : COL.sq1, [0, 1, 0], { flat: 1 }));
  }
  place(sq, X).forEach(function (f) { L0.push(f); });
  // [col,row,type,color] : a Scotch-game middlegame
  var P = [[4, 0, 'king', 'w'], [3, 0, 'queen', 'w'], [0, 0, 'rook', 'w'], [7, 0, 'rook', 'w'], [2, 3, 'bishop', 'w'], [0, 1, 'pawn', 'w'], [1, 1, 'pawn', 'w'], [5, 1, 'pawn', 'w'], [6, 1, 'pawn', 'w'], [3, 3, 'pawn', 'w'], [4, 3, 'pawn', 'w'],
    [4, 7, 'king', 'b'], [3, 7, 'queen', 'b'], [0, 7, 'rook', 'b'], [7, 7, 'rook', 'b'], [5, 7, 'bishop', 'b'], [0, 6, 'pawn', 'b'], [1, 6, 'pawn', 'b'], [2, 5, 'pawn', 'b'], [5, 6, 'pawn', 'b'], [6, 6, 'pawn', 'b'], [7, 6, 'pawn', 'b'], [4, 4, 'pawn', 'b']];
  if (!full) P = P.filter(function (p, k) { return k % 3 !== 2; });
  P.forEach(function (p) {
    var lx = (p[0] - 3.5) * u, lz = (p[1] - 3.5) * u, col = p[3] === 'w' ? COL.w : COL.b, s = u * 1.12, fs = lathe(PROF[p[2]], col, full ? 12 : 10, s);
    if (p[2] === 'king') { fs = fs.concat(place(box(s * 0.12, s * 0.5, s * 0.12, col, s * 1.3), xf(eul(0, 0, 0), [0, 0, 0])), place(box(s * 0.36, s * 0.11, s * 0.11, col, s * 1.52), xf(eul(0, 0, 0), [0, 0, 0]))); }
    var Pp = xf(eul(0, p[3] === 'w' ? 0.3 : 2.6, 0), [lx, top, lz]);
    place(fs, xf(mul(X.m, Pp.m), pv(X, Pp.t))).forEach(function (f) { L1.push(f); });
    var sh = ngon(0, 0, 0, s * 0.42, 9, 0), c = pv(X, [lx + 0.05, top + 0.004, lz + 0.04]);
    L0.push(F(sh.map(function (q) { return [q[0] + c[0], c[1], q[2] + c[2]]; }), [0, 0, 0], [0, 1, 0], { a: 0.32, flat: 1, sh: 1 }));
  });
}

function goScene(L0, L1, x0, z0, ry) {
  var X = xf(eul(0, ry, 0), [x0, 0, z0]), top = 0.12, sp = 0.27, n = 9, sz = (n - 1) * sp + 0.46, i;
  place(box(sz, top, sz, [214, 164, 86], 0).slice(1), X).forEach(function (f) { L1.push(f); });
  place([F([[-sz / 2, top, -sz / 2], [sz / 2, top, -sz / 2], [sz / 2, top, sz / 2], [-sz / 2, top, sz / 2]], [214, 164, 86], [0, 1, 0], { flat: 1 })], X).forEach(function (f) { L0.push(f); });
  var lines = [], h = (n - 1) * sp / 2, w = 0.011;
  for (i = 0; i < n; i++) {
    var p = -h + i * sp;
    lines.push(F([[-h, top + 0.002, p - w], [h, top + 0.002, p - w], [h, top + 0.002, p + w], [-h, top + 0.002, p + w]], [60, 38, 16], [0, 1, 0], { flat: 1 }));
    lines.push(F([[p - w, top + 0.002, -h], [p + w, top + 0.002, -h], [p + w, top + 0.002, h], [p - w, top + 0.002, h]], [60, 38, 16], [0, 1, 0], { flat: 1 }));
  }
  place(lines, X).forEach(function (f) { L0.push(f); });
  var st = [[2, 2, 1], [3, 2, 0], [4, 3, 1], [3, 4, 0], [2, 4, 1], [5, 4, 0], [4, 5, 1], [5, 2, 0], [6, 5, 1], [4, 4, 0], [3, 3, 1], [6, 3, 0]], prof = [[1, 0], [.96, .16], [.78, .3], [.4, .38], [0, .4]];
  st.forEach(function (s) {
    var lx = -h + s[0] * sp, lz = -h + s[1] * sp, fs = lathe(prof, s[2] ? [30, 34, 44] : [240, 236, 226], 10, 0.115);
    place(fs, xf(eul(0, 0, 0), [lx, top, lz])).forEach(function (f) { f.v = f.v.map(function (q) { return pv(X, q); }); f.n = pn(X, f.n); L1.push(f); });
    var c = pv(X, [lx + 0.04, top + 0.004, lz + 0.03]);
    L0.push(F(ngon(c[0], c[1], c[2], 0.12, 8, 0), [0, 0, 0], [0, 1, 0], { a: 0.3, flat: 1, sh: 1 }));
  });
}

function hexScene(L0, L1, x0, z0) {
  var cells = [[0, 0, 0, .22], [1, 0, 1, .14], [-1, 0, 2, .14], [0, 1, 3, .18], [-1, 1, 1, .14], [0, -1, 2, .2], [1, -1, 0, .14]], cols = [[31, 181, 154], [226, 166, 58], [74, 120, 200], [217, 91, 71]], s = 0.5, k = 0.48;
  cells.forEach(function (c, ci) {
    var cx = x0 + s * sqrt(3) * (c[0] + c[1] / 2), cz = z0 + s * 1.5 * c[1], h = c[3], col = cols[c[2]], i, ring = [];
    for (i = 0; i < 6; i++) ring.push([cx + k * cos(i / 6 * TAU + 0.5236), cz + k * sin(i / 6 * TAU + 0.5236)]);
    L1.push(F(ring.map(function (q) { return [q[0], h, q[1]]; }), col, [0, 1, 0]));
    for (i = 0; i < 6; i++) { var a = ring[i], b = ring[(i + 1) % 6], mx = (a[0] + b[0]) / 2 - cx, mz = (a[1] + b[1]) / 2 - cz; L1.push(F([[a[0], 0, a[1]], [b[0], 0, b[1]], [b[0], h, b[1]], [a[0], h, a[1]]], col, norm([mx, 0, mz]))); }
    if (ci === 0 || ci === 3) place(lathe(PROF.pawn, ci ? [74, 120, 200] : COL.red, 8, 0.2), xf(eul(0, 0, 0), [cx, h, cz])).forEach(function (f) { L1.push(f); });
  });
}

var PIPS = [[], [[0, 0]], [[-1, -1], [1, 1]], [[-1, -1], [0, 0], [1, 1]], [[-1, -1], [1, -1], [-1, 1], [1, 1]], [[-1, -1], [1, -1], [0, 0], [-1, 1], [1, 1]], [[-1, -1], [-1, 0], [-1, 1], [1, -1], [1, 0], [1, 1]]];
function die(X, s) {
  var out = [], faces = [[[0, 1, 0], [1, 0, 0], [0, 0, 1], 1], [[0, -1, 0], [1, 0, 0], [0, 0, -1], 6], [[0, 0, 1], [1, 0, 0], [0, 1, 0], 2], [[0, 0, -1], [-1, 0, 0], [0, 1, 0], 5], [[1, 0, 0], [0, 0, -1], [0, 1, 0], 3], [[-1, 0, 0], [0, 0, 1], [0, 1, 0], 4]], h = s / 2;
  faces.forEach(function (d) {
    var n = d[0], u = d[1], w = d[2], cen = [n[0] * h, n[1] * h, n[2] * h], q = [];
    [[-1, -1], [1, -1], [1, 1], [-1, 1]].forEach(function (k) { q.push([cen[0] + u[0] * h * k[0] + w[0] * h * k[1], cen[1] + u[1] * h * k[0] + w[1] * h * k[1], cen[2] + u[2] * h * k[0] + w[2] * h * k[1]]); });
    out.push(F(q, [246, 241, 230], n));
    PIPS[d[3]].forEach(function (pp) {
      var c = [cen[0] * 1.004 + u[0] * pp[0] * h * 0.5 + w[0] * pp[1] * h * 0.5, cen[1] * 1.004 + u[1] * pp[0] * h * 0.5 + w[1] * pp[1] * h * 0.5, cen[2] * 1.004 + u[2] * pp[0] * h * 0.5 + w[2] * pp[1] * h * 0.5], r = h * 0.15, poly = [], i;
      for (i = 0; i < 8; i++) { var a = i / 8 * TAU; poly.push([c[0] + (u[0] * cos(a) + w[0] * sin(a)) * r, c[1] + (u[1] * cos(a) + w[1] * sin(a)) * r, c[2] + (u[2] * cos(a) + w[2] * sin(a)) * r]); }
      out.push(F(poly, d[3] === 1 ? COL.red : COL.ink, n, { em: 0.55, bias: 0.02 }));
    });
  });
  return place(out, X);
}
function card(X, kind) {
  var w = 0.36, l = 0.52, o = [], suit = kind % 2 ? COL.red : COL.ink;
  o.push(F([[-w, 0.004, -l], [w, 0.004, -l], [w, 0.004, l], [-w, 0.004, l]], COL.paper, [0, 1, 0]));
  o.push(F([[-w, -0.004, l], [w, -0.004, l], [w, -0.004, -l], [-w, -0.004, -l]], [38, 70, 140], [0, -1, 0]));
  o.push(F([[-w * .8, -0.006, l * .8], [w * .8, -0.006, l * .8], [w * .8, -0.006, -l * .8], [-w * .8, -0.006, -l * .8]], [74, 120, 200], [0, -1, 0], { bias: 0.01 }));
  var mark = function (cx, cz, r) { return F(kind < 2 ? [[cx, 0.006, cz - r], [cx + r * .7, 0.006, cz], [cx, 0.006, cz + r], [cx - r * .7, 0.006, cz]] : ngon(cx, 0.006, cz, r * .75, 8, 0), suit, [0, 1, 0], { bias: 0.01, em: 0.5 }); };
  o.push(mark(0, 0, 0.17), mark(-w + 0.08, -l + 0.1, 0.05), mark(w - 0.08, l - 0.1, 0.05));
  return place(o, X);
}

function build(kind) {
  var L0 = [], L1 = [], i;
  if (kind === 'board') { chessScene(L0, L1, 0, 0, 0.62, 0, true); return { L0: L0, L1: L1, rim: [], moving: null, R: 3.6, tgt: [0, 0.3, 0] }; }
  // table: felt (one polygon) + wooden rim (annulus quads, sorted with layer 0 by depth)
  var R = 6.1, felt = F(ngon(0, 0, 0, R, 56, 0), COL.felt, [0, 1, 0], { flat: 1, felt: 1 }), rim = [], seg = 40;
  for (i = 0; i < seg; i++) {
    var a = i / seg * TAU, b = (i + 1) / seg * TAU, m = (a + b) / 2, c0 = cos(a), s0 = sin(a), c1 = cos(b), s1 = sin(b), R2 = R + 0.5;
    rim.push(F([[R * c0, 0.0, R * s0], [R * c1, 0.0, R * s1], [R2 * c1, 0.0, R2 * s1], [R2 * c0, 0.0, R2 * s0]], [110, 74, 42], [0, 1, 0], { flat: 0 }));
    rim.push(F([[R2 * c0, -0.5, R2 * s0], [R2 * c1, -0.5, R2 * s1], [R2 * c1, 0.0, R2 * s1], [R2 * c0, 0.0, R2 * s0]], [84, 54, 30], [cos(m), 0, sin(m)]));
  }
  L0.push(felt);
  chessScene(L0, L1, -0.9, -0.1, 0.52, -0.1, false);
  goScene(L0, L1, 3.2, -2.1, 0.25);
  hexScene(L0, L1, 3.0, 1.55);
  [[-3.6, 3.0, -0.5], [-3.45, 3.0, -0.22], [-3.3, 3.0, 0.06], [-3.2, 3.0, 0.34], [-3.15, 3.0, 0.62]].forEach(function (c, k) {
    place(card(xf(eul(0, c[2], 0), [c[0] + 0.5 * sin(c[2]), 0.02 + k * 0.014, c[1] - 0.5 * cos(c[2]) + 0.5]), k), xf(eul(0, 0, 0), [0, 0, 0])).forEach(function (f) { L1.push(f); });
  });
  place(die(xf(eul(0, 0.5, 0), [0.3, 0.26, 3.25]), 0.5), xf(eul(0, 0, 0), [0, 0, 0])).forEach(function (f) { L1.push(f); });
  place(die(xf(eul(0, 1.3, 0), [1.05, 0.26, 2.85]), 0.5), xf(eul(0, 0, 0), [0, 0, 0])).forEach(function (f) { L1.push(f); });
  [[0.3, 3.25], [1.05, 2.85]].forEach(function (p) { L0.push(F(ngon(p[0] + 0.15, 0.004, p[1] + 0.12, 0.38, 8, 0.4), [0, 0, 0], [0, 1, 0], { a: 0.3, flat: 1, sh: 1 })); });
  return { L0: L0, L1: L1, rim: rim, R: 6.0, tgt: [0.2, 0.3, 0.4], moving: function (t) {
    var o = [], bob = 0.12 * sin(t * 1.3);
    die(xf(eul(t * 0.7, t * 0.9 + 0.6, 0.3 * sin(t * 0.5)), [0.9, 2.2 + bob, -3.3]), 0.8).forEach(function (f) { o.push(f); });
    card(xf(eul(0.4 * sin(t * 0.8), t * 0.6, 0.5 * cos(t * 0.7)), [-4.0, 2.0 - bob, -1.6]), 1).forEach(function (f) { o.push(f); });
    card(xf(eul(0.3 * cos(t * 0.6), -t * 0.5 + 1, 0.4 * sin(t * 0.9)), [3.7, 2.4 + bob, 0.7]), 0).forEach(function (f) { o.push(f); });
    return o;
  } };
}

function create(canvas, opt) {
  opt = opt || {};
  var kind = opt.kind || 'hero', S = build(kind), ctx = canvas.getContext('2d', { alpha: true }), W = 0, H = 0, dpr = 1, raf = 0, running = false, visible = true, dead = false;
  var reduced = !!opt.reduced, paused = false, t0 = performance.now(), tAcc = 0, last = t0;
  var yaw = kind === 'board' ? 0.5 : -0.35, pitch = kind === 'board' ? 0.95 : 0.9, vyaw = 0, vpit = 0, dragging = false, lastX = 0, lastY = 0, idle = 0, px = 0, py = 0, pxT = 0, pyT = 0;
  var goalPitch = null, goalYaw = null, zoom = 1, needs = true;
  function size() {
    var r = canvas.getBoundingClientRect(); W = Math.max(1, Math.round(r.width)); H = Math.max(1, Math.round(r.height));
    dpr = Math.min(window.devicePixelRatio || 1, W < 500 ? 1.75 : 2); canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr); needs = true;
  }
  function draw(time) {
    var cy = cos(yaw + px), sy = sin(yaw + px), p = pitch + py, cp = cos(p), sp = sin(p), D = 15, f = Math.min(W, H * 1.15) * 0.5 * D / (S.R + (kind === 'board' ? 0.4 : 1.5)) * zoom, tg = S.tgt, hx = W / 2, hy = H * (kind === 'board' ? 0.52 : 0.5);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0); ctx.clearRect(0, 0, W, H);
    // world -> view -> screen
    function pr(q) {
      var x = q[0] - tg[0], y = q[1] - tg[1], z = q[2] - tg[2], x1 = cy * x - sy * z, z1 = sy * x + cy * z, y2 = cp * y - sp * z1, z2 = sp * y + cp * z1, dz = D - z2, k = f / dz;
      return [hx + x1 * k, hy - y2 * k, dz, x1, y2, z2];
    }
    function vn(n) { var x1 = cy * n[0] - sy * n[2], z1 = sy * n[0] + cy * n[2]; return [x1, cp * n[1] - sp * z1, sp * n[1] + cp * z1]; }
    var list = [], faces, i, j, k, fc, pts, nv, cc, dep, lit;
    function shade(fc, n) {
      var l = LIGHT[0] * n[0] + LIGHT[1] * n[1] + LIGHT[2] * n[2], v = fc.em !== undefined ? fc.em : 1, g = 0.34 + 0.2 * n[1] + 0.78 * (l > 0 ? l : 0), c = fc.c;
      if (fc.em) g = 1 - fc.em + fc.em * g * 0.9;
      var r = c[0] * g, gg = c[1] * g, b = c[2] * g; return 'rgb(' + (r > 255 ? 255 : r | 0) + ',' + (gg > 255 ? 255 : gg | 0) + ',' + (b > 255 ? 255 : b | 0) + ')';
    }
    function prep(arr, sort, out) {
      for (i = 0; i < arr.length; i++) {
        fc = arr[i]; nv = vn(fc.n); pts = []; dep = 0;
        for (j = 0; j < fc.v.length; j++) { var q = pr(fc.v[j]); pts.push(q); dep += q[2]; }
        dep = dep / pts.length + (fc.bias ? -fc.bias : 0);
        if (!fc.flat) { cc = [0, 0, 0]; for (j = 0; j < pts.length; j++) { cc[0] += pts[j][3]; cc[1] += pts[j][4]; cc[2] += pts[j][5]; } var fx = cc[0] / pts.length, fy = cc[1] / pts.length, fz = cc[2] / pts.length; if (nv[0] * (0 - fx) + nv[1] * (0 - fy) + nv[2] * (D - fz) <= 0) continue; }
        else if (nv[2] <= 0) continue;
        out.push({ f: fc, p: pts, d: dep, n: nv });
      }
      if (sort) out.sort(function (a, b) { return b.d - a.d; });
      return out;
    }
    function paint(it) {
      var fc = it.f, pts = it.p, n = fc.n;
      ctx.beginPath(); ctx.moveTo(pts[0][0], pts[0][1]); for (var m = 1; m < pts.length; m++) ctx.lineTo(pts[m][0], pts[m][1]); ctx.closePath();
      if (fc.sh) { ctx.fillStyle = 'rgba(0,0,0,' + fc.a + ')'; ctx.fill(); return; }
      if (fc.felt) {
        var c = pr([0, 0, 0]), g = ctx.createRadialGradient(c[0], c[1], 4, c[0], c[1], f * S.R / D * 1.25);
        g.addColorStop(0, '#1d8f7b'); g.addColorStop(0.55, '#0f5b4f'); g.addColorStop(1, '#06241f'); ctx.fillStyle = g; ctx.fill(); return;
      }
      var col = shade(fc, n); ctx.fillStyle = col; ctx.fill(); ctx.strokeStyle = col; ctx.lineWidth = 0.7; ctx.stroke();
    }
    // layer 0
    var a0 = [], felts = [], rims = [], shadows = [];
    prep(S.L0, false, a0);
    prep(S.rim, true, rims);
    for (i = 0; i < a0.length; i++) if (a0[i].f.felt) felts.push(a0[i]); else if (a0[i].f.sh) shadows.push(a0[i]);
    felts.forEach(paint);
    // soft table shadow under the whole rim for depth
    rims.forEach(paint);
    for (i = 0; i < a0.length; i++) if (!a0[i].f.felt && !a0[i].f.sh) paint(a0[i]);
    shadows.forEach(paint);
    var l1 = S.L1; if (S.moving && !reduced) l1 = l1.concat(S.moving(tAcc)); else if (S.moving) l1 = l1.concat(S.moving(1.2));
    var items = prep(l1, true, []);
    for (i = 0; i < items.length; i++) paint(items[i]);
  }
  function frame(now) {
    raf = 0; if (dead) return;
    var dt = Math.min(0.05, (now - last) / 1000); last = now;
    var anim = !reduced && !paused;
    if (anim) tAcc += dt;
    if (goalPitch !== null) { pitch += (goalPitch - pitch) * Math.min(1, dt * 4.5); yaw += (goalYaw - yaw) * Math.min(1, dt * 4.5); if (Math.abs(goalPitch - pitch) < 0.002 && Math.abs(goalYaw - yaw) < 0.002) { pitch = goalPitch; yaw = goalYaw; goalPitch = null; goalYaw = null; } needs = true; }
    else if (dragging) { needs = true; }
    else {
      if (Math.abs(vyaw) > 0.0004 || Math.abs(vpit) > 0.0004) { yaw += vyaw; pitch = Math.max(0.28, Math.min(1.5, pitch + vpit)); vyaw *= 0.93; vpit *= 0.93; needs = true; }
      idle += dt; if (anim && idle > 1.2 && kind === 'hero') { yaw += dt * 0.14; needs = true; }
      else if (anim && idle > 1.2 && kind === 'board') { yaw += dt * 0.2; needs = true; }
    }
    var tpx = pxT, tpy = pyT; px += (tpx - px) * Math.min(1, dt * 4); py += (tpy - py) * Math.min(1, dt * 4); if (Math.abs(tpx - px) > 0.0005 || Math.abs(tpy - py) > 0.0005) needs = true;
    if (anim && S.moving) needs = true;
    if (needs && visible) { draw(); needs = false; if (!canvas.dataset.ready) { canvas.dataset.ready = '1'; canvas.dispatchEvent(new Event('ptready')); } }
    schedule();
  }
  function schedule() { if (dead || raf) return; if (!visible || document.hidden) return; if (needs || (!reduced && !paused) || dragging || goalPitch !== null || Math.abs(vyaw) > 0.0004 || Math.abs(px - pxT) > 0.0005) raf = requestAnimationFrame(frame); }
  function wake() { needs = true; last = performance.now(); schedule(); }
  // pointer interaction: drag orbits (mouse: both axes; touch: horizontal only so the page still scrolls), hover = parallax
  canvas.style.touchAction = 'pan-y';
  canvas.addEventListener('pointerdown', function (e) { dragging = true; lastX = e.clientX; lastY = e.clientY; vyaw = vpit = 0; goalPitch = goalYaw = null; try { canvas.setPointerCapture(e.pointerId); } catch (x) {} canvas.classList.add('drag'); wake(); });
  canvas.addEventListener('pointermove', function (e) {
    var r = canvas.getBoundingClientRect();
    if (dragging) { var dx = e.clientX - lastX, dy = e.clientY - lastY; lastX = e.clientX; lastY = e.clientY; vyaw = dx * 0.008; yaw += vyaw; if (e.pointerType !== 'touch') { vpit = -dy * 0.005; pitch = Math.max(0.28, Math.min(1.5, pitch + vpit)); } idle = -1.5; needs = true; wake(); }
    else if (e.pointerType === 'mouse') { pxT = ((e.clientX - r.left) / r.width - 0.5) * 0.3; pyT = ((e.clientY - r.top) / r.height - 0.5) * -0.12; wake(); }
  });
  function up(e) { if (!dragging) return; dragging = false; canvas.classList.remove('drag'); idle = -1.5; try { canvas.releasePointerCapture(e.pointerId); } catch (x) {} wake(); }
  canvas.addEventListener('pointerup', up); canvas.addEventListener('pointercancel', up);
  canvas.addEventListener('pointerleave', function () { pxT = pyT = 0; wake(); });
  canvas.addEventListener('keydown', function (e) {
    var k = e.key, h = true;
    if (k === 'ArrowLeft') yaw -= 0.15; else if (k === 'ArrowRight') yaw += 0.15; else if (k === 'ArrowUp') pitch = Math.min(1.5, pitch + 0.08); else if (k === 'ArrowDown') pitch = Math.max(0.28, pitch - 0.08);
    else if (k === '+' || k === '=') { zoom = Math.min(1.8, zoom * 1.1); if (window.PTX) window.PTX.set('auto', false); } else if (k === '-') { zoom = Math.max(0.7, zoom / 1.1); if (window.PTX) window.PTX.set('auto', false); } else if (k === 'Home' || k === '0') { goalPitch = 0.9; goalYaw = Math.round(yaw / TAU) * TAU - 0.35; zoom = 1; if (window.PTX) window.PTX.set('auto', true); } else h = false;
    if (h) { e.preventDefault(); idle = -1.5; wake(); }
  });
  if (window.PTX && window.PTX.stage) window.PTX.stage();
  addEventListener('ptx', function (e) { var d = e.detail || {}; if ((d.k === 'auto' && d.v) || d.k === '*') { zoom = 1; needs = true; wake(); } });   // the shared Auto button: back to the fitted view
  var ro = typeof ResizeObserver === 'function' ? new ResizeObserver(function () { size(); wake(); }) : null; if (ro) ro.observe(canvas); else addEventListener('resize', function () { size(); wake(); });
  var io = typeof IntersectionObserver === 'function' ? new IntersectionObserver(function (es) { visible = es[0].isIntersecting; if (visible) wake(); }) : null; if (io) io.observe(canvas);
  document.addEventListener('visibilitychange', function () { if (!document.hidden) wake(); });
  size(); wake();
  return {
    pause: function () { paused = true; wake(); }, resume: function () { paused = false; wake(); }, setReduced: function (r) { reduced = !!r; wake(); },
    go2d: function () { goalPitch = 1.5; goalYaw = Math.round(yaw / TAU) * TAU; wake(); }, go3d: function () { goalPitch = 0.9; goalYaw = Math.round(yaw / TAU) * TAU + 0.5; wake(); },
    render: function () { needs = true; wake(); }, destroy: function () { dead = true; if (ro) ro.disconnect(); if (io) io.disconnect(); }
  };
}
window.PTStage = { create: create };
})();
