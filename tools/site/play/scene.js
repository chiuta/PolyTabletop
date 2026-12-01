// PolyTabletop — randarea 2D (canvas) a scenei produse de polytabletop-scene.
// Aceleași primitive ca în backend-ul egui; fără dependențe. Modul ES.
// API: drawScene(ctx, scene, {scale, hover}) ; hitAt(scene, x, y) ; sceneSize(scene)

const TAU = Math.PI * 2;
// Stilul „plat” al vederii 2D (scena are `flat: true`, vezi polytabletop-scene/src/flat.rs): jetoane, cărți, zaruri, panouri fără
// umbre / gradiente, cu contur gros și indici mari. Vederea 3D e un alt randor (scene3d.js), deci cele două arată diferit.
let FLAT = false;
const FLAT_INK = '#231c12', FLAT_LINE = '#8a7a58';

function rr(c, x, y, w, h, r) {
  r = Math.max(0, Math.min(r, w / 2, h / 2));
  c.beginPath();
  c.moveTo(x + r, y);
  c.arcTo(x + w, y, x + w, y + h, r);
  c.arcTo(x + w, y + h, x, y + h, r);
  c.arcTo(x, y + h, x, y, r);
  c.arcTo(x, y, x + w, y, r);
  c.closePath();
}

function paint(c, p, x, y, w, h) {
  if (p == null) return null;
  if (typeof p === 'string') return p;
  const [k, a, b] = p;
  if (k === 'v') {
    const g = c.createLinearGradient(0, y, 0, y + h);
    g.addColorStop(0, a); g.addColorStop(1, b);
    return g;
  }
  const cx = x + w * 0.36, cy = y + h * 0.3;
  const g = c.createRadialGradient(cx, cy, 0, x + w / 2, y + h / 2, Math.max(w, h) * 0.75);
  g.addColorStop(0, a); g.addColorStop(1, b);
  return g;
}

function withShadow(c, sh, fn) {
  if (sh > 0) {
    c.save();
    c.shadowColor = 'rgba(0,0,0,0.30)';
    c.shadowBlur = sh * 1.8;
    c.shadowOffsetY = sh * 0.45;
    fn();
    c.restore();
  } else fn();
}

function fillStroke(c, fill, stroke, box, sh) {
  const f = paint(c, fill, box[0], box[1], box[2], box[3]);
  if (f) withShadow(c, sh, () => { c.fillStyle = f; c.fill(); });
  if (stroke) { c.strokeStyle = stroke[0]; c.lineWidth = stroke[1]; c.stroke(); }
}

// ───────────────────────── forme ─────────────────────────
function heart(c, x, y, s) {
  c.beginPath();
  c.moveTo(x, y + s * 0.9);
  c.bezierCurveTo(x - s * 1.25, y + s * 0.1, x - s * 0.8, y - s * 0.9, x, y - s * 0.35);
  c.bezierCurveTo(x + s * 0.8, y - s * 0.9, x + s * 1.25, y + s * 0.1, x, y + s * 0.9);
  c.closePath();
}
function diamond(c, x, y, s) {
  c.beginPath(); c.moveTo(x, y - s); c.lineTo(x + s * 0.72, y); c.lineTo(x, y + s); c.lineTo(x - s * 0.72, y); c.closePath();
}
function spade(c, x, y, s) {
  c.beginPath();
  c.moveTo(x, y - s);
  c.bezierCurveTo(x + s * 1.5, y - s * 0.1, x + s * 0.9, y + s * 0.85, x + s * 0.1, y + s * 0.5);
  c.quadraticCurveTo(x + s * 0.12, y + s * 0.85, x + s * 0.5, y + s);
  c.lineTo(x - s * 0.5, y + s);
  c.quadraticCurveTo(x - s * 0.12, y + s * 0.85, x - s * 0.1, y + s * 0.5);
  c.bezierCurveTo(x - s * 0.9, y + s * 0.85, x - s * 1.5, y - s * 0.1, x, y - s);
  c.closePath();
}
function club(c, x, y, s) {
  c.beginPath();
  c.arc(x, y - s * 0.45, s * 0.42, 0, TAU);
  c.arc(x - s * 0.45, y + s * 0.2, s * 0.42, 0, TAU);
  c.arc(x + s * 0.45, y + s * 0.2, s * 0.42, 0, TAU);
  c.moveTo(x, y); c.lineTo(x - s * 0.1, y + s); c.lineTo(x + s * 0.1, y + s); c.closePath();
}
function polyStar(c, x, y, r, n, inner) {
  c.beginPath();
  for (let i = 0; i < n * 2; i++) {
    const a = -Math.PI / 2 + i * Math.PI / n;
    const rad = i % 2 ? r * (inner || 0.45) : r;
    const px = x + Math.cos(a) * rad, py = y + Math.sin(a) * rad;
    i ? c.lineTo(px, py) : c.moveTo(px, py);
  }
  c.closePath();
}
function hexPath(c, x, y, r) {
  c.beginPath();
  for (let i = 0; i < 6; i++) {
    const a = Math.PI / 3 * i - Math.PI / 6;
    const px = x + Math.cos(a) * r, py = y + Math.sin(a) * r;
    i ? c.lineTo(px, py) : c.moveTo(px, py);
  }
  c.closePath();
}

const RED = '#b3261e', INK = '#1d1710', GOLD = '#c8832a', STEEL = '#3b4a5a', WOOD = '#7a4e1d';

function suit(c, s, x, y, r) {
  c.save();
  switch (s) {
    case 'H': c.fillStyle = RED; heart(c, x, y, r); c.fill(); break;
    case 'D': c.fillStyle = RED; diamond(c, x, y, r); c.fill(); break;
    case 'S': c.fillStyle = INK; spade(c, x, y, r); c.fill(); break;
    case 'C': c.fillStyle = INK; club(c, x, y, r); c.fill(); break;
    case 'o': { // monede
      const g = c.createRadialGradient(x - r * 0.3, y - r * 0.3, 0, x, y, r);
      g.addColorStop(0, '#f0c25a'); g.addColorStop(1, '#a8651a');
      c.fillStyle = g; c.beginPath(); c.arc(x, y, r, 0, TAU); c.fill();
      c.strokeStyle = '#6b3d0c'; c.lineWidth = Math.max(1, r * 0.1); c.stroke();
      c.beginPath(); c.arc(x, y, r * 0.62, 0, TAU); c.stroke();
      c.fillStyle = '#6b3d0c'; polyStar(c, x, y, r * 0.38, 5); c.fill();
      break; }
    case 'u': { // cupe
      c.fillStyle = RED;
      c.beginPath(); c.moveTo(x - r * 0.9, y - r * 0.8); c.lineTo(x + r * 0.9, y - r * 0.8);
      c.quadraticCurveTo(x + r * 0.9, y + r * 0.2, x, y + r * 0.35); c.quadraticCurveTo(x - r * 0.9, y + r * 0.2, x - r * 0.9, y - r * 0.8);
      c.fill();
      c.fillRect(x - r * 0.1, y + r * 0.3, r * 0.2, r * 0.45);
      c.beginPath(); c.ellipse(x, y + r * 0.85, r * 0.55, r * 0.14, 0, 0, TAU); c.fill();
      break; }
    case 'e': { // săbii
      c.fillStyle = STEEL; c.strokeStyle = STEEL;
      c.beginPath(); c.moveTo(x, y - r); c.lineTo(x + r * 0.2, y + r * 0.35); c.lineTo(x - r * 0.2, y + r * 0.35); c.closePath(); c.fill();
      c.lineWidth = Math.max(2, r * 0.22); c.beginPath(); c.moveTo(x - r * 0.62, y + r * 0.38); c.lineTo(x + r * 0.62, y + r * 0.38); c.stroke();
      c.lineWidth = Math.max(2, r * 0.18); c.beginPath(); c.moveTo(x, y + r * 0.38); c.lineTo(x, y + r * 0.95); c.stroke();
      break; }
    case 'b': { // bastoane
      c.strokeStyle = WOOD; c.lineWidth = Math.max(3, r * 0.5); c.lineCap = 'round';
      c.beginPath(); c.moveTo(x - r * 0.45, y + r * 0.85); c.lineTo(x + r * 0.45, y - r * 0.85); c.stroke();
      c.strokeStyle = '#a97a3a'; c.lineWidth = Math.max(1, r * 0.12);
      c.beginPath(); c.moveTo(x - r * 0.45, y + r * 0.85); c.lineTo(x + r * 0.45, y - r * 0.85); c.stroke();
      break; }
    default: break;
  }
  c.restore();
}

const PIPS = {
  1: [[.5, .5]], 2: [[.5, .12], [.5, .88]], 3: [[.5, .12], [.5, .5], [.5, .88]],
  4: [[.25, .12], [.75, .12], [.25, .88], [.75, .88]],
  5: [[.25, .12], [.75, .12], [.5, .5], [.25, .88], [.75, .88]],
  6: [[.25, .12], [.75, .12], [.25, .5], [.75, .5], [.25, .88], [.75, .88]],
  7: [[.25, .12], [.75, .12], [.5, .31], [.25, .5], [.75, .5], [.25, .88], [.75, .88]],
  8: [[.25, .12], [.75, .12], [.5, .31], [.25, .5], [.75, .5], [.5, .69], [.25, .88], [.75, .88]],
  9: [[.25, .1], [.75, .1], [.25, .37], [.75, .37], [.5, .5], [.25, .63], [.75, .63], [.25, .9], [.75, .9]],
  10: [[.25, .1], [.75, .1], [.5, .24], [.25, .37], [.75, .37], [.25, .63], [.75, .63], [.5, .76], [.25, .9], [.75, .9]],
};

function stateRing(c, x, y, w, h, r, st, mk, lift) {
  if (st === 'h') { c.strokeStyle = mk[0]; c.lineWidth = 2.6; rr(c, x - 1.5, y - 1.5, w + 3, h + 3, r + 1.5); c.stroke(); }
  else if (st === 's') { c.strokeStyle = mk[1]; c.lineWidth = 3.4; rr(c, x - 2, y - 2, w + 4, h + 4, r + 2); c.stroke(); }
  else if (st === 'l') { c.strokeStyle = mk[2]; c.lineWidth = 2.6; rr(c, x - 1.5, y - 1.5, w + 3, h + 3, r + 1.5); c.stroke(); }
}


// ───────────────────────── stil plat (2D de sus) ─────────────────────────
function lumOf(color) {
  const m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i.exec(color);
  return m ? (parseInt(m[1], 16) * 0.3 + parseInt(m[2], 16) * 0.59 + parseInt(m[3], 16) * 0.11) : 128;
}
function flatRing(c, x, y, r, st, mk) {
  if (st === 'h') { c.save(); c.fillStyle = mk[0]; c.globalAlpha *= 0.2; c.beginPath(); c.arc(x, y, r + 3, 0, TAU); c.fill(); c.restore(); c.strokeStyle = mk[0]; c.lineWidth = 3; c.beginPath(); c.arc(x, y, r + 3, 0, TAU); c.stroke(); }
  else if (st === 's') { c.strokeStyle = mk[1]; c.lineWidth = 4; c.beginPath(); c.arc(x, y, r + 4, 0, TAU); c.stroke(); }
  else if (st === 'l') { c.strokeStyle = mk[2]; c.lineWidth = 3; c.setLineDash([5, 3]); c.beginPath(); c.arc(x, y, r + 3, 0, TAU); c.stroke(); c.setLineDash([]); }
}
function flatBoxRing(c, x, y, w, h, r, st, mk) {
  if (st === 'h') { c.save(); c.fillStyle = mk[0]; c.globalAlpha *= 0.16; rr(c, x, y, w, h, r); c.fill(); c.restore(); c.strokeStyle = mk[0]; c.lineWidth = 3; rr(c, x - 2, y - 2, w + 4, h + 4, r + 2); c.stroke(); }
  else if (st === 's') { c.strokeStyle = mk[1]; c.lineWidth = 4; rr(c, x - 2.5, y - 2.5, w + 5, h + 5, r + 2.5); c.stroke(); }
  else if (st === 'l') { c.strokeStyle = mk[2]; c.lineWidth = 3; c.setLineDash([5, 3]); rr(c, x - 2, y - 2, w + 4, h + 4, r + 2); c.stroke(); c.setLineDash([]); }
}
function flatCard(c, it, mk) {
  const [, x, y, w, h, face, st] = it;
  const r = Math.min(w, h) * 0.08;
  c.save();
  if (st === 'd') c.globalAlpha = 0.5;
  if (face.k === 'back') {
    rr(c, x, y, w, h, r); c.fillStyle = '#7a2f27'; c.fill();
    c.strokeStyle = FLAT_INK; c.lineWidth = 1.6; c.stroke();
    c.strokeStyle = '#f0d9a8'; c.lineWidth = 1.4; rr(c, x + w * 0.1, y + w * 0.1, w * 0.8, h - w * 0.2, r); c.stroke();
    c.fillStyle = '#f0d9a8'; diamond(c, x + w / 2, y + h / 2, Math.min(w, h) * 0.22); c.fill();
    c.restore(); flatBoxRing(c, x, y, w, h, r, st, mk); return;
  }
  rr(c, x, y, w, h, r); c.fillStyle = '#fffdf8'; c.fill();
  c.strokeStyle = FLAT_INK; c.lineWidth = 1.6; c.stroke();
  if (face.k === 'gen') {
    const tint = ['#b3261e', '#1f6f5c', '#c8832a', '#3b5f9e', '#7a4a8c', '#8a6d1d', '#2a7f8f', '#8d4b3a'][face.i % 8];
    c.fillStyle = tint; rr(c, x + 3, y + 3, w - 6, Math.max(6, h * 0.16), r * 0.7); c.fill();
    c.fillStyle = FLAT_INK; c.font = `800 ${Math.min(w * 0.34, 22)}px system-ui,sans-serif`; c.textAlign = 'center'; c.textBaseline = 'middle';
    c.fillText(face.t, x + w / 2, y + h * 0.6, w * 0.88);
  } else {
    const col = (face.s === 'H' || face.s === 'D' || face.s === 'u') ? RED : INK;
    let lab = { A: 'A', J: 'J', Q: 'Q', K: 'K', C: 'C', X: 'Jk', E: 'Ex' }[face.r];
    if (face.r === 'N' || face.r === 'T') lab = String(face.n);
    if (face.d === 'it' && face.r === 'J') lab = 'F';
    if (face.d === 'it' && face.r === 'K') lab = 'R';
    if (face.d === 'es' && face.r === 'J') lab = '10';
    if (face.d === 'es' && face.r === 'K') lab = '12';
    if (face.d === 'es' && face.r === 'C') lab = '11';
    if (face.d === 'es' && face.r === 'A') lab = '1';
    if (face.d === 'ta' && face.r === 'J') lab = 'V';
    if (face.d === 'ta' && face.r === 'Q') lab = 'D';
    if (face.d === 'ta' && face.r === 'K') lab = 'R';
    if (face.d === 'ta' && face.r === 'A') lab = '1';
    c.fillStyle = face.r === 'T' || face.r === 'E' ? '#3b2a5e' : col;
    const fs = Math.max(11, w * 0.34);
    c.font = `800 ${fs}px system-ui,sans-serif`; c.textAlign = 'left'; c.textBaseline = 'top';
    c.fillText(lab, x + w * 0.09, y + h * 0.04, w * 0.8);
    if (face.s) suit(c, face.s, x + w * 0.5, y + h * 0.66, Math.min(w * 0.3, h * 0.22));
    else { c.textAlign = 'center'; c.textBaseline = 'middle'; c.font = `800 ${w * 0.4}px system-ui,sans-serif`; c.fillText(lab, x + w / 2, y + h * 0.62); }
  }
  c.restore();
  flatBoxRing(c, x, y, w, h, r, st, mk);
}
function flatDie(c, it, mk) {
  const [, x, y, s, v, st] = it;
  rr(c, x, y, s, s, s * 0.14); c.fillStyle = '#fffdf8'; c.fill();
  c.strokeStyle = FLAT_INK; c.lineWidth = 2; c.stroke();
  pipsAt(c, v, x, y, s, s * 0.09, FLAT_INK);
  flatBoxRing(c, x, y, s, s, s * 0.14, st, mk);
}
function flatDomino(c, it, mk) {
  const [, x, y, w, h, a, b, st] = it;
  rr(c, x, y, w, h, w * 0.14); c.fillStyle = '#fffdf8'; c.fill();
  c.strokeStyle = FLAT_INK; c.lineWidth = 1.8; c.stroke();
  c.beginPath(); c.moveTo(x + w * 0.1, y + h / 2); c.lineTo(x + w * 0.9, y + h / 2); c.stroke();
  const half = (n, hy) => {
    if (n <= 6) pipsAt(c, n, x + w * 0.06, hy + h * 0.02, Math.min(w * 0.88, h * 0.46), w * 0.075, FLAT_INK);
    else { c.fillStyle = FLAT_INK; c.font = `800 ${w * 0.5}px system-ui`; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(String(n), x + w / 2, hy + h * 0.25); }
  };
  half(a, y); half(b, y + h / 2);
  flatBoxRing(c, x, y, w, h, w * 0.14, st, mk);
}
function flatToken(c, it, mk, path) {
  const [, x, y, r, shape, color, glyph, st] = it;
  const light = lumOf(color) > 150;
  c.save();
  if (st === 'd') c.globalAlpha = 0.45;
  path(); c.fillStyle = color; c.fill();
  c.lineJoin = 'round';
  c.strokeStyle = light ? FLAT_INK : 'rgba(251,243,226,.9)'; c.lineWidth = Math.max(2, r * 0.14); path(); c.stroke();
  if (!light) { c.strokeStyle = FLAT_INK; c.lineWidth = Math.max(1, r * 0.05); path(); c.stroke(); }
  if (glyph) {
    c.fillStyle = light ? FLAT_INK : '#fbf3e2';
    c.font = `800 ${r * (glyph.length > 1 ? 0.95 : 1.2)}px system-ui,sans-serif`; c.textAlign = 'center'; c.textBaseline = 'middle';
    c.fillText(glyph, x, y + r * 0.04);
  }
  c.restore();
  flatRing(c, x, y, r, st, mk);
}

function drawCard(c, it, mk) {
  if (FLAT) return flatCard(c, it, mk);
  const [, x, y, w, h, face, st] = it;
  const r = Math.min(w, h) * 0.11;
  c.save();
  if (st === 'd') c.globalAlpha = 0.5;
  if (face.k === 'back') {
    withShadow(c, 4, () => { rr(c, x, y, w, h, r); c.fillStyle = '#2a2010'; c.fill(); });
    const g = c.createLinearGradient(x, y, x, y + h); g.addColorStop(0, '#6b2a22'); g.addColorStop(1, '#3a1612');
    rr(c, x + w * 0.07, y + w * 0.07, w * 0.86, h - w * 0.14, r * 0.7); c.fillStyle = g; c.fill();
    c.save(); rr(c, x + w * 0.07, y + w * 0.07, w * 0.86, h - w * 0.14, r * 0.7); c.clip();
    c.strokeStyle = 'rgba(240,200,120,.35)'; c.lineWidth = 1;
    const st2 = w * 0.22;
    for (let i = -h; i < w + h; i += st2) { c.beginPath(); c.moveTo(x + i, y); c.lineTo(x + i + h, y + h); c.stroke(); c.beginPath(); c.moveTo(x + i + h, y); c.lineTo(x + i, y + h); c.stroke(); }
    c.restore();
    c.strokeStyle = '#c8832a'; c.lineWidth = 1.4; rr(c, x + w * 0.07, y + w * 0.07, w * 0.86, h - w * 0.14, r * 0.7); c.stroke();
    c.fillStyle = '#e8b45a'; polyStar(c, x + w / 2, y + h / 2, w * 0.2, 4, 0.4); c.fill();
    c.restore();
    stateRing(c, x, y, w, h, r, st, mk);
    return;
  }
  withShadow(c, 4, () => { rr(c, x, y, w, h, r); const g = c.createLinearGradient(x, y, x, y + h); g.addColorStop(0, '#fffaf0'); g.addColorStop(1, '#f1e6d0'); c.fillStyle = g; c.fill(); });
  c.strokeStyle = '#b9a88a'; c.lineWidth = 1; rr(c, x, y, w, h, r); c.stroke();
  if (face.k === 'gen') {
    const tint = ['#b3261e', '#1f6f5c', '#c8832a', '#3b5f9e', '#7a4a8c', '#8a6d1d', '#2a7f8f', '#8d4b3a'][face.i % 8];
    c.fillStyle = tint; rr(c, x + w * 0.08, y + w * 0.08, w * 0.84, h * 0.22, r * 0.6); c.fill();
    c.fillStyle = INK; c.font = `700 ${Math.min(w * 0.36, 20)}px system-ui,sans-serif`; c.textAlign = 'center'; c.textBaseline = 'middle';
    c.fillText(face.t, x + w / 2, y + h * 0.62, w * 0.86);
  } else {
    const col = (face.s === 'H' || face.s === 'D' || face.s === 'u') ? RED : INK;
    let lab = { A: 'A', J: 'J', Q: 'Q', K: 'K', C: face.d === 'it' ? 'C' : face.d === 'es' ? '11' : 'C', X: 'Jk', E: 'Ex' }[face.r];
    if (face.r === 'N') lab = String(face.n);
    if (face.r === 'T') lab = String(face.n);
    if (face.d === 'it' && face.r === 'J') lab = 'F';
    if (face.d === 'it' && face.r === 'K') lab = 'R';
    if (face.d === 'es' && face.r === 'J') lab = '10';
    if (face.d === 'es' && face.r === 'K') lab = '12';
    if (face.d === 'es' && face.r === 'A') lab = '1';
    if (face.d === 'ta' && face.r === 'J') lab = 'V';
    if (face.d === 'ta' && face.r === 'Q') lab = 'D';
    if (face.d === 'ta' && face.r === 'K') lab = 'R';
    if (face.d === 'ta' && face.r === 'A') lab = '1';
    c.fillStyle = face.r === 'T' || face.r === 'E' ? '#3b2a5e' : col;
    const fs = Math.max(9, w * 0.25);
    c.font = `700 ${fs}px Georgia,serif`; c.textAlign = 'left'; c.textBaseline = 'top';
    c.fillText(lab, x + w * 0.08, y + h * 0.04);
    if (face.s) suit(c, face.s, x + w * 0.17, y + h * 0.04 + fs * 1.55, w * 0.1);
    c.save(); c.translate(x + w, y + h); c.rotate(Math.PI);
    c.font = `700 ${fs}px Georgia,serif`; c.fillText(lab, w * 0.08, h * 0.04);
    if (face.s) suit(c, face.s, w * 0.17, h * 0.04 + fs * 1.55, w * 0.1);
    c.restore();
    const ix = x + w * 0.2, iy = y + h * 0.2, iw = w * 0.6, ih = h * 0.6;
    const small = Math.min(w * 0.17, 14);
    if (face.r === 'N' && face.d !== 'ta' && PIPS[face.n] && face.s) {
      for (const [px, py] of PIPS[face.n]) suit(c, face.s, ix + px * iw, iy + py * ih, small);
    } else if (face.r === 'A' && face.s) {
      suit(c, face.s, x + w / 2, y + h / 2, w * 0.3);
    } else if (['J', 'Q', 'K', 'C'].includes(face.r)) {
      c.strokeStyle = col; c.lineWidth = 1.2; rr(c, ix, iy, iw, ih, 4); c.stroke();
      c.fillStyle = col; c.font = `700 ${w * 0.4}px Georgia,serif`; c.textAlign = 'center'; c.textBaseline = 'middle';
      c.fillText(lab, x + w / 2, y + h * 0.43);
      if (face.s) suit(c, face.s, x + w / 2, y + h * 0.7, w * 0.14);
      // coroană simplă deasupra reginei/regelui
      if (face.r === 'K' || face.r === 'Q') { c.fillStyle = GOLD; c.beginPath(); c.moveTo(x + w * .34, iy + 8); c.lineTo(x + w * .38, iy + 1); c.lineTo(x + w * .5, iy + 7); c.lineTo(x + w * .62, iy + 1); c.lineTo(x + w * .66, iy + 8); c.closePath(); c.fill(); }
    } else {
      c.fillStyle = face.r === 'X' ? RED : '#3b2a5e';
      c.font = `700 ${w * 0.4}px Georgia,serif`; c.textAlign = 'center'; c.textBaseline = 'middle';
      c.fillText(lab, x + w / 2, y + h / 2);
      c.fillStyle = GOLD; polyStar(c, x + w / 2, y + h * 0.28, w * 0.1, 5); c.fill();
    }
  }
  c.restore();
  stateRing(c, x, y, w, h, r, st, mk);
}

function pipsAt(c, n, x, y, s, rad, col) {
  const L = { 1: [[.5, .5]], 2: [[.28, .28], [.72, .72]], 3: [[.25, .25], [.5, .5], [.75, .75]], 4: [[.27, .27], [.73, .27], [.27, .73], [.73, .73]], 5: [[.27, .27], [.73, .27], [.5, .5], [.27, .73], [.73, .73]], 6: [[.27, .25], [.73, .25], [.27, .5], [.73, .5], [.27, .75], [.73, .75]] };
  c.fillStyle = col;
  for (const [px, py] of (L[n] || [])) { c.beginPath(); c.arc(x + px * s, y + py * s, rad, 0, TAU); c.fill(); }
}

function drawDie(c, it, mk) {
  if (FLAT) return flatDie(c, it, mk);
  const [, x, y, s, v, st, tint] = it;
  withShadow(c, 5, () => { rr(c, x, y, s, s, s * 0.2); const g = c.createLinearGradient(x, y, x + s, y + s); g.addColorStop(0, '#ffffff'); g.addColorStop(1, tint); c.fillStyle = g; c.fill(); });
  c.strokeStyle = 'rgba(80,60,30,.55)'; c.lineWidth = 1.2; rr(c, x, y, s, s, s * 0.2); c.stroke();
  pipsAt(c, v, x, y, s, s * 0.085, '#231c12');
  stateRing(c, x, y, s, s, s * 0.2, st, mk);
}

function drawDomino(c, it, mk) {
  if (FLAT) return flatDomino(c, it, mk);
  const [, x, y, w, h, a, b, st] = it;
  withShadow(c, 4, () => { rr(c, x, y, w, h, w * 0.2); const g = c.createLinearGradient(x, y, x + w, y); g.addColorStop(0, '#fffaf0'); g.addColorStop(1, '#eadfc5'); c.fillStyle = g; c.fill(); });
  c.strokeStyle = '#8a7a58'; c.lineWidth = 1.1; rr(c, x, y, w, h, w * 0.2); c.stroke();
  c.strokeStyle = '#8a7a58'; c.beginPath(); c.moveTo(x + w * 0.12, y + h / 2); c.lineTo(x + w * 0.88, y + h / 2); c.stroke();
  const half = (n, hy) => {
    if (n <= 6) pipsAt(c, n, x + w * 0.06, hy + h * 0.02, Math.min(w * 0.88, h * 0.46), w * 0.07, '#231c12');
    else { c.fillStyle = '#231c12'; c.font = `700 ${w * 0.5}px system-ui`; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(String(n), x + w / 2, hy + h * 0.25); }
  };
  half(a, y); half(b, y + h / 2);
  stateRing(c, x, y, w, h, w * 0.2, st, mk);
}

function drawToken(c, it, mk) {
  const [, x, y, r, shape, color, glyph, st] = it;
  const lighten = (hex, t) => hex; // culoarea vine ca CSS; folosim gradient prin overlay alb/negru
  const fillGrad = () => {
    const g = c.createRadialGradient(x - r * 0.35, y - r * 0.4, r * 0.1, x, y, r * 1.1);
    g.addColorStop(0, 'rgba(255,255,255,.55)'); g.addColorStop(0.35, 'rgba(255,255,255,0)'); g.addColorStop(1, 'rgba(0,0,0,.28)');
    return g;
  };
  const path = () => {
    switch (shape) {
      case 'cube': rr(c, x - r * 0.85, y - r * 0.85, r * 1.7, r * 1.7, r * 0.3); break;
      case 'hex': hexPath(c, x, y, r); break;
      case 'diamond': diamond(c, x, y, r); break;
      case 'tri': c.beginPath(); c.moveTo(x, y - r); c.lineTo(x + r * 0.95, y + r * 0.8); c.lineTo(x - r * 0.95, y + r * 0.8); c.closePath(); break;
      case 'meeple':
        c.beginPath(); c.arc(x, y - r * 0.55, r * 0.38, 0, TAU);
        c.moveTo(x - r * 0.25, y - r * 0.2); c.lineTo(x - r * 0.95, y + r * 0.05); c.lineTo(x - r * 0.6, y + r * 0.35); c.lineTo(x - r * 0.55, y + r * 0.9); c.lineTo(x - r * 0.05, y + r * 0.9);
        c.lineTo(x, y + r * 0.45); c.lineTo(x + r * 0.05, y + r * 0.9); c.lineTo(x + r * 0.55, y + r * 0.9); c.lineTo(x + r * 0.6, y + r * 0.35); c.lineTo(x + r * 0.95, y + r * 0.05); c.lineTo(x + r * 0.25, y - r * 0.2); c.closePath(); break;
      default:
        if (shape.startsWith('star')) polyStar(c, x, y, r, parseInt(shape.slice(4)) || 5);
        else { c.beginPath(); c.arc(x, y, r, 0, TAU); }
    }
  };
  if (FLAT) return flatToken(c, it, mk, path);
  c.save();
  if (st === 'd') c.globalAlpha = 0.45;
  // umbră
  c.save(); c.shadowColor = 'rgba(0,0,0,.35)'; c.shadowBlur = r * 0.5; c.shadowOffsetY = r * 0.18; path(); c.fillStyle = color; c.fill(); c.restore();
  path(); c.fillStyle = color; c.fill();
  path(); c.fillStyle = fillGrad(); c.fill();
  c.strokeStyle = 'rgba(0,0,0,.45)'; c.lineWidth = Math.max(1, r * 0.07); path(); c.stroke();
  if (shape === 'piece' || shape === 'disc') {
    c.strokeStyle = 'rgba(255,255,255,.35)'; c.lineWidth = Math.max(1, r * 0.06);
    c.beginPath(); c.arc(x, y, r * 0.78, 0, TAU); c.stroke();
  }
  if (glyph) {
    // contrast față de culoarea piesei
    const m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i.exec(color);
    const lum = m ? (parseInt(m[1], 16) * 0.3 + parseInt(m[2], 16) * 0.59 + parseInt(m[3], 16) * 0.11) : 128;
    c.fillStyle = lum > 150 ? '#231c12' : '#fbf3e2';
    c.font = `700 ${r * (glyph.length > 1 ? 0.95 : 1.15)}px Georgia,serif`; c.textAlign = 'center'; c.textBaseline = 'middle';
    c.fillText(glyph, x, y + r * 0.04);
  }
  c.restore();
  if (st === 'h') { c.strokeStyle = mk[0]; c.lineWidth = 2.6; c.beginPath(); c.arc(x, y, r + 3, 0, TAU); c.stroke(); }
  else if (st === 's') { c.strokeStyle = mk[1]; c.lineWidth = 3.4; c.beginPath(); c.arc(x, y, r + 3.5, 0, TAU); c.stroke(); }
  else if (st === 'l') { c.strokeStyle = mk[2]; c.lineWidth = 2.6; c.beginPath(); c.arc(x, y, r + 3, 0, TAU); c.stroke(); }
}

function drawGauge(c, it, mk) {
  const [, x, y, w, h, v, mx, color, label] = it;
  c.fillStyle = 'rgba(0,0,0,.14)'; rr(c, x, y, w, h, h / 2); c.fill();
  const f = mx > 0 ? Math.max(0, Math.min(1, v / mx)) : 0;
  if (f > 0) {
    const g = c.createLinearGradient(0, y, 0, y + h); g.addColorStop(0, color); g.addColorStop(1, color);
    c.fillStyle = g; rr(c, x, y, Math.max(h, w * f), h, h / 2); c.fill();
    if (!FLAT) { c.fillStyle = 'rgba(255,255,255,.28)'; rr(c, x + 1, y + 1, Math.max(h - 2, w * f - 2), h / 2 - 0.5, h / 4); c.fill(); }
    else { c.strokeStyle = FLAT_INK; c.lineWidth = 1.2; rr(c, x, y, Math.max(h, w * f), h, h / 2); c.stroke(); }
  }
  if (label) { c.fillStyle = mk[3]; c.font = `600 ${Math.max(9, h * 0.9)}px system-ui`; c.textAlign = 'left'; c.textBaseline = 'middle'; c.fillText(label, x + 4, y + h / 2); }
}


// ───────────────────────── modele pentru daltonism (setarea de accesibilitate „Colour-blind patterns”) ─────────────────────────
// Jetoanele colorate primesc, peste culoare, un model (hașuri / puncte / linii) ales după nuanță, ca să se deosebească fără culoare.
// Moduri: 1 = deuteranopie, 2 = protanopie (roșu / verde / portocaliu / violet), 3 = tritanopie (albastru / verde / galben).
let CB = 0;
export const CB_PATTERN = { 1: { red: '/', green: '.', yellow: '-', purple: '\\' }, 2: { red: '/', green: '.', yellow: '-', purple: '\\' }, 3: { blue: '|', green: '.', yellow: '+', purple: '\\' } };
export function hueClass(color) {
  const q = String(color || ''), x = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i.exec(q), y = /^rgba?\(\s*([\d.]+)[ ,]+([\d.]+)[ ,]+([\d.]+)/i.exec(q);
  if (!x && !y) return null;
  const r = (x ? parseInt(x[1], 16) : +y[1]) / 255, g = (x ? parseInt(x[2], 16) : +y[2]) / 255, b = (x ? parseInt(x[3], 16) : +y[3]) / 255;
  const mx = Math.max(r, g, b), mn = Math.min(r, g, b), d = mx - mn, l = (mx + mn) / 2;
  if (d < 0.14 || l > 0.93 || l < 0.08) return null;   // gri / alb / negru: se deosebesc prin luminozitate
  let h = mx === r ? ((g - b) / d) % 6 : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
  h = (h * 60 + 360) % 360;
  return h < 18 || h >= 335 ? 'red' : h < 75 ? 'yellow' : h < 170 ? 'green' : h < 265 ? 'blue' : 'purple';
}
/** Pattern over a coloured shape: `color` decides the pattern, (cx, cy) is the centre, `e` the half size, `clip()` builds the shape's path. */
function cbPaint(c, color, cx, cy, e, clip) {
  const pat = (CB_PATTERN[CB] || {})[hueClass(color)];
  if (!pat || !(e > 1)) return;
  const light = lumOf(color) > 150, k = Math.max(2, e * 0.2);
  c.save();
  clip(); c.clip();
  c.strokeStyle = c.fillStyle = light ? 'rgba(20,20,20,.62)' : 'rgba(255,255,255,.7)'; c.lineWidth = Math.max(1.3, e * 0.12); c.lineCap = 'butt';
  const a = e * 1.05;
  if (pat === '.') { for (let i = -3; i <= 3; i++) for (let j = -3; j <= 3; j++) { if ((i + j) % 2) continue; c.beginPath(); c.arc(cx + i * k * 1.5, cy + j * k * 1.5, k * 0.45, 0, TAU); c.fill(); } }
  else {
    c.beginPath();
    for (let i = -5; i <= 5; i++) {
      const o = i * k * 1.35;
      if (pat === '/' || pat === '+') { c.moveTo(cx + o - a, cy + a); c.lineTo(cx + o + a, cy - a); }
      if (pat === '\\' || pat === '+') { c.moveTo(cx + o - a, cy - a); c.lineTo(cx + o + a, cy + a); }
      if (pat === '-') { c.moveTo(cx - a, cy + o); c.lineTo(cx + a, cy + o); }
      if (pat === '|') { c.moveTo(cx + o, cy - a); c.lineTo(cx + o, cy + a); }
    }
    c.stroke();
  }
  c.restore();
}
let SW = 0;   // scene width (logical): pieces are small next to it, board areas are not
const cbColor = (f) => (typeof f === 'string' ? f : Array.isArray(f) ? f[2] : null);   // gradient [kind, from, to]: the base colour is the last stop
function cbMark(c, it) { cbPaint(c, it[5], it[1], it[2], it[3] * 0.8, () => { c.beginPath(); c.arc(it[1], it[2], it[3] * 0.8, 0, TAU); }); }
function drawItem(c, it, mk) {
  switch (it[0]) {
    case 'rect': {
      const [, x, y, w, h, r, fill, stroke, sh] = it;
      rr(c, x, y, w, h, r); fillStroke(c, fill, stroke, [x, y, w, h], sh); break; }
    case 'circ': {
      const [, x, y, r, fill, stroke, sh] = it;
      c.beginPath(); c.arc(x, y, r, 0, TAU); fillStroke(c, fill, stroke, [x - r, y - r, 2 * r, 2 * r], sh);
      if (CB && r <= SW * 0.06) cbPaint(c, cbColor(fill), x, y, r * 0.85, () => { c.beginPath(); c.arc(x, y, r * 0.85, 0, TAU); }); break; }
    case 'line': {
      const [, x1, y1, x2, y2, w, col, dash] = it;
      c.strokeStyle = col; c.lineWidth = w; c.lineCap = 'round'; c.setLineDash(dash ? [w * 2, w * 2] : []);
      c.beginPath(); c.moveTo(x1, y1); c.lineTo(x2, y2); c.stroke(); c.setLineDash([]); break; }
    case 'poly': {
      const [, pts, fill, stroke, sh] = it;
      c.beginPath(); for (let i = 0; i < pts.length; i += 2) i ? c.lineTo(pts[i], pts[i + 1]) : c.moveTo(pts[i], pts[i + 1]); c.closePath();
      let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
      for (let i = 0; i < pts.length; i += 2) { x0 = Math.min(x0, pts[i]); x1 = Math.max(x1, pts[i]); y0 = Math.min(y0, pts[i + 1]); y1 = Math.max(y1, pts[i + 1]); }
      fillStroke(c, fill, stroke, [x0, y0, x1 - x0, y1 - y0], sh);
      if (CB && x1 - x0 <= SW * 0.1 && y1 - y0 <= SW * 0.1 && x1 - x0 > 4) cbPaint(c, cbColor(fill), (x0 + x1) / 2, (y0 + y1) / 2, Math.max(x1 - x0, y1 - y0) / 2, () => { c.beginPath(); for (let i = 0; i < pts.length; i += 2) i ? c.lineTo(pts[i], pts[i + 1]) : c.moveTo(pts[i], pts[i + 1]); c.closePath(); }); break; }
    case 'text': {
      const [, x, y, s, size, col, al, bold, mono] = it;
      c.fillStyle = col; c.textAlign = al === 'l' ? 'left' : al === 'r' ? 'right' : 'center'; c.textBaseline = 'middle';
      c.font = `${bold ? 700 : 400} ${size}px ${mono ? 'ui-monospace,Menlo,Consolas,monospace' : 'system-ui,-apple-system,Segoe UI,sans-serif'}`;
      c.fillText(s, x, y); break; }
    case 'card': drawCard(c, it, mk); break;
    case 'die': drawDie(c, it, mk); break;
    case 'domino': drawDomino(c, it, mk); break;
    case 'token': drawToken(c, it, mk); if (CB) cbMark(c, it); break;
    case 'gauge': drawGauge(c, it, mk); break;
    case 'panel': {
      const [, x, y, w, h, title, fill] = it;
      if (FLAT) { rr(c, x, y, w, h, 6); fillStroke(c, fill, [FLAT_LINE, 1.4], [x, y, w, h], 0); }
      else { rr(c, x, y, w, h, 12); fillStroke(c, fill, ['rgba(0,0,0,.2)', 1], [x, y, w, h], 4); }
      if (title) { c.fillStyle = mk[3]; c.font = '700 13px system-ui'; c.textAlign = 'left'; c.textBaseline = 'middle'; c.fillText(title, x + 12, y + 16); }
      break; }
  }
}

/** Caseta (x,y,w,h) a unui obiect mobil sau null (jeton / carte / zar / domino). */
export function itemBox(it) {
  switch (it[0]) {
    case 'token': return [it[1] - it[3], it[2] - it[3], it[3] * 2, it[3] * 2];
    case 'card': case 'domino': return [it[1], it[2], it[3], it[4]];
    case 'die': return [it[1], it[2], it[3], it[3]];
    default: return null;
  }
}

/** Desenează un obiect cu efecte opționale: {a: opacitate, sx: scară pe x, rot: radiani, item: înlocuitor}. */
function drawItemFx(c, it, mk, fx) {
  if (!fx) return drawItem(c, it, mk);
  const b = itemBox(it);
  c.save();
  if (fx.a != null) c.globalAlpha *= fx.a;
  if (b && (fx.sx != null || fx.rot)) {
    c.translate(b[0] + b[2] / 2, b[1] + b[3] / 2);
    if (fx.rot) c.rotate(fx.rot);
    c.scale(fx.sx == null ? 1 : fx.sx, 1);
    c.translate(-(b[0] + b[2] / 2), -(b[1] + b[3] / 2));
  }
  drawItem(c, fx.item || it, mk);
  c.restore();
}

export function sceneSize(s) { return [s.w, s.h]; }

/** Pixeli de canvas per pixel CSS: devicePixelRatio plafonat (max `cap`, implicit 2.5) și limitat de un buget de pixeli (implicit 3,2 Mpx; telefoanele
 *  slabe nu desenează 12 Mpx la 60 fps), minim 1. `q` (0..1) = factor de calitate adaptiv al randorului 3D. */
export function pixelRatio(w, h, o = {}) {
  const dpr = (typeof window !== 'undefined' && window.devicePixelRatio) || 1;
  const cap = o.cap || 2.5, budget = o.budget || 3.2e6, q = o.q == null ? 1 : o.q;
  const area = Math.max(1, w * h);
  const r = Math.min(dpr, cap, Math.sqrt(budget / area)) * q;
  return Math.max(1, Math.round(r * 100) / 100);
}

/** Desenează scena; `scale` = pixeli canvas per unitate logică (includ DPR). */
export function drawScene(c, s, opts = {}) {
  const k = opts.scale || 1;
  FLAT = !!s.flat; SW = s.w || 0;
  const dom = typeof document !== 'undefined' && document.documentElement;
  CB = opts.cb != null ? opts.cb | 0 : dom ? +dom.getAttribute('data-ptx-cb') || 0 : 0;
  const hcOn = !!opts.hc || !!(dom && dom.classList && dom.classList.contains('ptx-hc'));
  c.save();
  c.setTransform(k, 0, 0, k, 0, 0);
  const bg = paint(c, s.bg, 0, 0, s.w, s.h);
  c.fillStyle = bg || '#f3ecde'; c.fillRect(0, 0, s.w, s.h);
  if (hcOn) c.filter = 'contrast(1.3) saturate(1.15)';
  for (let i = 0; i < s.items.length; i++) drawItemFx(c, s.items[i], s.mk, opts.fx && opts.fx[i]);
  if (hcOn) c.filter = 'none';
  if (opts.hover != null && s.hits[opts.hover]) {
    const sh = s.hits[opts.hover].s;
    c.fillStyle = 'rgba(255,255,255,.16)'; c.strokeStyle = s.mk[0]; c.lineWidth = 2;
    if (sh[0] === 'r') { rr(c, sh[1], sh[2], sh[3], sh[4], 8); c.fill(); c.stroke(); }
    else { c.beginPath(); c.arc(sh[1], sh[2], sh[3], 0, TAU); c.fill(); c.stroke(); }
  }
  c.restore();
}

/** Indicele zonei clicabile de la (x, y) în coordonate logice (ultima are prioritate). */
export function hitAt(s, x, y) {
  for (let i = s.hits.length - 1; i >= 0; i--) {
    const sh = s.hits[i].s;
    if (sh[0] === 'r') { if (x >= sh[1] && x <= sh[1] + sh[3] && y >= sh[2] && y <= sh[2] + sh[4]) return i; }
    else if ((x - sh[1]) ** 2 + (y - sh[2]) ** 2 <= sh[3] ** 2) return i;
  }
  return -1;
}
