// TEST-ONLY stand-in for docs/play/pkg/polytabletop_web.js (the real wasm package is built by CI and is git-ignored).
// Same JS API as the real engine (see redesign_C/engine.js), but every game is a tiny 5x5 "get three in a row" board.
// tools/site/test_redesign_C.mjs serves this file at /play/pkg/polytabletop_web.js ONLY when the real package is absent.
let LIST = [];
const HIDDEN = new Set(['poker', 'durak', 'whist', 'bridge', 'bid_whist', 'crazy_eights', 'batak', 'daifugo']);
export default async function init() { LIST = (await (await fetch('/data/games.json')).json()).map(([id, cat, title]) => ({ id, title, cat, hidden: HIDDEN.has(id) })); }
export function games_json() { return JSON.stringify(LIST); }
export function rules_text(id) { return 'Stub rules for ' + id + '.\nPlace marks; three in a row wins.'; }
export function set_ai() {}
const N = 5, nm = (i) => 'abcde'[i % N] + (Math.floor(i / N) + 1);
const LINES = []; for (let r = 0; r < N; r++) for (let c = 0; c < N; c++) for (const [dr, dc] of [[0, 1], [1, 0], [1, 1], [1, -1]]) { const l = []; for (let k = 0; k < 3; k++) { const rr = r + dr * k, cc = c + dc * k; if (rr < N && cc >= 0 && cc < N) l.push(rr * N + cc); } if (l.length === 3) LINES.push(l); }
export class Match {
  constructor(id, mode) { if (!LIST.some((g) => g.id === id)) throw new Error('unknown'); this.b = Array(N * N).fill(0); this.mode = mode; this.turn = 1; this.cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 }; this.polys = []; this.sel = null; }
  render() { return 'stub board (' + this.turn + ' to move)\n' + this.b.map((v, i) => '.XO'[v] + (i % N === N - 1 ? '\n' : '')).join(''); }
  moves() { return JSON.stringify(this.outcome() ? [] : this.b.map((v, i) => (v ? null : nm(i))).filter(Boolean)); }
  play(m) { const i = this.b.findIndex((_, k) => nm(k) === m); if (i < 0 || this.b[i]) return '!illegal move'; this.b[i] = this.turn; this.turn = 3 - this.turn; return m; }
  ai_turn() { if (this.outcome() || this.mode > 1) return false; return this.turn !== (this.mode === 0 ? 1 : 2); }
  ai_step() { if (!this.ai_turn()) return ''; const i = this.b.findIndex((v) => !v); return this.play(nm(i)); }
  outcome() { for (const l of LINES) { const v = this.b[l[0]]; if (v && l.every((i) => this.b[i] === v)) return String(v); } return this.b.every(Boolean) ? 'd' : ''; }
  to_move() { return this.turn; }
  show_mover() {}
  scene_json(w) {
    const cell = w / N, items = [], hits = [];
    this.b.forEach((v, i) => { const x = (i % N) * cell, y = Math.floor(i / N) * cell; items.push(['rect', x + 3, y + 3, cell - 6, cell - 6, 8, '#f6ecd6', null, 0]); if (v) items.push(['text', x + cell / 2, y + cell / 2, '.XO'[v], cell * 0.5, v === 1 ? '#b32' : '#235', 'c', true, false]); hits.push({ s: ['r', x + 3, y + 3, cell - 6, cell - 6], tok: nm(i), l: nm(i) }); });
    return JSON.stringify({ w, h: w, bg: '#e9dcc3', mk: ['#ffb454', '#7dcdff', '#7be0a0', '#222'], items, hits, dark: false });
  }
  scene_click(i) { const m = nm(i); return this.b[i] ? '{"a":"reset"}' : JSON.stringify({ a: 'play', m }); }
  scene_reset() {}
  scene3d_json(w, h, yaw, pitch, dist) {
    const cp = Math.cos(pitch), sp = Math.sin(pitch), ops = [], k = Math.min(w, h) * 0.9 / (dist * 7), polys = [];
    const P = (x, y, z) => { const X = x * Math.cos(yaw) - z * Math.sin(yaw), Z = x * Math.sin(yaw) + z * Math.cos(yaw); return [w / 2 + X * k, h / 2 + (Z * sp - y * cp) * k]; };
    for (let i = 0; i < N * N; i++) { const x = (i % N) - 2, z = Math.floor(i / N) - 2, c = [P(x - .45, 0, z - .45), P(x + .45, 0, z - .45), P(x + .45, 0, z + .45), P(x - .45, 0, z + .45)], flat = c.flat(); polys.push(flat); ops.push(['p', flat, this.b[i] === 1 ? [200, 60, 50, 255] : this.b[i] === 2 ? [50, 90, 190, 255] : [220, 200, 160, 255], [[0, 0, 0, 90], 1]]); }
    this.polys = polys;
    return JSON.stringify({ w, h, bg: [[40, 30, 20, 255], [20, 14, 8, 255]], ops });
  }
  scene3d_click(x, y) { const inP = (p) => { let c = false; for (let i = 0, j = p.length - 2; i < p.length; j = i, i += 2) { if ((p[i + 1] > y) !== (p[j + 1] > y) && x < ((p[j] - p[i]) * (y - p[i + 1])) / (p[j + 1] - p[i + 1]) + p[i]) c = !c; } return c; }; const i = this.polys.findIndex(inP); return i < 0 ? '{"a":"reset"}' : this.scene_click(i); }
  cam3_orbit(dx, dy) { this.cam.yaw += dx * 0.01; this.cam.pitch = Math.min(1.5, Math.max(0.1, this.cam.pitch + dy * 0.01)); return this.cam3_json(); }
  cam3_zoom(f) { this.cam.dist *= f; return this.cam3_json(); }
  cam3_pan() { return this.cam3_json(); }
  cam3_reset() { this.cam = { yaw: 0, pitch: 0.95, dist: 1, px: 0, py: 0 }; return this.cam3_json(); }
  cam3_preset(top) { this.cam.pitch = top ? 1.5 : 0.95; return this.cam3_json(); }
  cam3_json() { return JSON.stringify(this.cam); }
}
