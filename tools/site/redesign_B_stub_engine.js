// TEST FIXTURE ONLY (not shipped in docs/): a tiny stand-in for docs/play/pkg/polytabletop_web.js with the same JS API,
// used by test_redesign_B.mjs when the real wasm has not been built (it is built by the pages workflow only).
// Game: 6x6 "four in a row" for every id; ids in HIDDEN report hidden:true. Scene/3D formats follow polytabletop-scene.
const HIDDEN = new Set(['duelul_cartilor']);
let GAMES = [];
export default async function init() {}
export function set_games(list) { GAMES = list; }
export function games_json() { return JSON.stringify(GAMES.map(([id, cat, title]) => ({ id, title, cat, hidden: HIDDEN.has(id) }))); }
export function rules_text(id) { return 'Rules of ' + id + ' (stub engine).\nPlace stones; four in a row wins.'; }
export function set_ai() {}
const N = 6, COLS = 'abcdef';
export class Match {
  constructor(id, mode, seed) { this.id = id; this.mode = mode; this.b = Array(N * N).fill(0); this.turn = 1; this.cam = { yaw: 0.4, pitch: 0.95, dist: 1, px: 0, py: 0 }; this.last = ''; this.scene = null; this.s = seed % 1000; }
  name(i) { return COLS[i % N] + (Math.floor(i / N) + 1); }
  render() { return (this.turn === 1 ? 'X' : 'O') + ' to move\n' + [...Array(N).keys()].map((r) => this.b.slice(r * N, r * N + N).map((v) => '.XO'[v]).join(' ')).join('\n'); }
  legal() { return this.outcome() ? [] : this.b.map((v, i) => (v ? -1 : i)).filter((i) => i >= 0); }
  moves() { return JSON.stringify(this.legal().map((i) => this.name(i))); }
  win(p) { const g = (r, c) => (r >= 0 && c >= 0 && r < N && c < N ? this.b[r * N + c] : 0); for (let r = 0; r < N; r++) for (let c = 0; c < N; c++) for (const [dr, dc] of [[0, 1], [1, 0], [1, 1], [1, -1]]) { let k = 0; while (k < 4 && g(r + dr * k, c + dc * k) === p) k++; if (k === 4) return true; } return false; }
  outcome() { if (this.win(1)) return '1'; if (this.win(2)) return '2'; return this.b.every((v) => v) ? 'd' : ''; }
  play(m) { const i = this.b.findIndex((_, k) => this.name(k) === m); if (i < 0 || this.b[i] || this.outcome()) return '!illegal move'; this.b[i] = this.turn; this.turn = 3 - this.turn; this.last = m; return m; }
  ai_turn() { if (this.outcome() || this.mode > 1) return false; return this.turn !== (this.mode === 0 ? 1 : 2); }
  ai_step() { if (!this.ai_turn()) return ''; const l = this.legal(); this.s = (this.s * 7 + 3) % 1013; return this.play(this.name(l[this.s % l.length])); }
  to_move() { return this.turn; }
  show_mover() {}
  scene_json(w, dark) {
    const c = Math.floor((w - 20) / N), x0 = 10, y0 = 10, items = [], hits = [];
    const legal = new Set(this.ai_turn() ? [] : this.legal());
    for (let i = 0; i < N * N; i++) {
      const x = x0 + (i % N) * c, y = y0 + Math.floor(i / N) * c;
      items.push(['rect', x + 2, y + 2, c - 4, c - 4, 6, (i + Math.floor(i / N)) % 2 ? '#c9a46a' : '#a9824a', null, 0]);
      if (this.b[i]) items.push(['circ', x + c / 2, y + c / 2, c * 0.36, this.b[i] === 1 ? '#222' : '#f4f4f4', '#000', 0]);
      if (legal.has(i)) hits.push({ s: ['r', x, y, c, c], l: this.name(i), tok: this.name(i), i });
    }
    this.hit = hits; this.scene = true;
    return JSON.stringify({ w: x0 * 2 + c * N, h: y0 * 2 + c * N, dark, bg: '#e9dcc3', mk: ['#ff0', '#0f0', '#f0f', '#000'], items, hits });
  }
  scene_click(idx) { const h = this.hit && this.hit[idx]; return JSON.stringify(h ? { a: 'play', m: h.tok } : { a: 'reset' }); }
  scene_reset() {}
  proj(i, w, h, v) { const { yaw, pitch, dist } = v; const cs = (Math.min(w, h) / (N + 2)) / dist; const gx = (i % N) - N / 2 + 0.5, gz = Math.floor(i / N) - N / 2 + 0.5; const rx = gx * Math.cos(yaw) - gz * Math.sin(yaw), rz = gx * Math.sin(yaw) + gz * Math.cos(yaw); return [w / 2 + rx * cs, h / 2 + rz * cs * Math.max(0.2, Math.sin(pitch)), cs]; }
  scene3d_json(w, h, yaw, pitch, dist, t, dark) {
    const v = { yaw, pitch, dist }, ops = [];
    for (let i = 0; i < N * N; i++) { const [x, y, s] = this.proj(i, w, h, v); const a = s * 0.46, b = a * Math.max(0.2, Math.sin(pitch)); ops.push(['p', [x - a, y, x, y - b, x + a, y, x, y + b], [(i + Math.floor(i / N)) % 2 ? 201 : 169, 164, 106, 255], [[0, 0, 0, 120], 1]]); if (this.b[i]) ops.push(['e', x, y - 4, a * 0.6, b * 0.6, 0, this.b[i] === 1 ? [30, 30, 30, 255] : [240, 240, 240, 255], [[0, 0, 0, 255], 1]]); }
    return JSON.stringify({ w, h, bg: [[40, 44, 70, 255], [14, 15, 30, 255]], ops });
  }
  scene3d_click(x, y, w, h, yaw, pitch, dist) { const v = { yaw, pitch, dist }; this.scene_json(w, false); let best = -1, bd = 1e9; for (let i = 0; i < N * N; i++) { const [px, py, s] = this.proj(i, w, h, v); const d = Math.hypot(px - x, (py - y) * 1.6); if (d < s * 0.5 && d < bd) { bd = d; best = i; } } const k = this.hit.findIndex((q) => q.i === best); return this.scene_click(k < 0 ? 1e9 : k); }
  cam3_json() { return JSON.stringify(this.cam); }
  cam3_orbit(dx, dy) { this.cam.yaw += dx * 0.01; this.cam.pitch = Math.max(0.05, Math.min(1.5, this.cam.pitch + dy * 0.01)); return this.cam3_json(); }
  cam3_zoom(f) { this.cam.dist = Math.max(0.3, Math.min(4, this.cam.dist * f)); return this.cam3_json(); }
  cam3_pan() { return this.cam3_json(); }
  cam3_reset() { this.cam = { yaw: 0.4, pitch: 0.95, dist: 1, px: 0, py: 0 }; return this.cam3_json(); }
  cam3_preset(top) { this.cam = { yaw: 0, pitch: top ? 1.5 : 0.05, dist: 1, px: 0, py: 0 }; return this.cam3_json(); }
}
