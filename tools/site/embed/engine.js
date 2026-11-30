// Adapter around the wasm engine (docs/play/pkg/polytabletop_web.js); same adapter as redesign A, shared by the inline player on every game page. It is the ONLY file that knows the raw wasm API,
// so a change of the pkg API (e.g. set_lang_data) only touches this file. The rest of the shell talks to `Game`.
const PKG = new URL('../../play/pkg/polytabletop_web.js', import.meta.url).href;
let W = null;
// the engine embeds no translations: titles/rules of a language are fetched from play/pkg/lang/<code>.{t,r}.tsv (en is the fallback)
const LD = {};
async function ensureLangImpl(W, base, lang) {
  if (!W || typeof W.set_lang_data !== 'function') return;
  for (const l of new Set(['en', lang])) for (const k of ['t', 'r']) {
    const key = l + '.' + k;
    if (l === 'ro') continue;
    LD[key] ??= fetch(new URL('pkg/lang/' + key + '.tsv', base)).then((r) => { if (!r.ok) throw new Error('lang ' + r.status); return r.text(); }).then((x) => { if (x) W.set_lang_data(x); }).catch(() => { delete LD[key]; });
    await LD[key];
  }
}
// recovery (retry with backoff, cache bypass, message + Retry button): play/engine_retry.js, loaded only after the first attempt failed
const RETRY = new URL('../../play/engine_retry.js', import.meta.url).href;
const recovery = () => import(RETRY).catch(() => import(RETRY + '?x=' + Date.now()));
export async function load() {
  try {
    W = await import(PKG);
    await W.default();
  } catch (e) {
    W = await (await recovery()).retryEngine(PKG, e);
  }
  return true;
}
/** fn() runs when the network / the tab comes back; it returns a promise, true stops the watching. */
/** {pg_eng_down, pg_retry} in `lang` (27 languages) */
export const strings = (lang) => recovery().then((m) => m.strings(lang));
export const onRecover = (fn) => recovery().then((m) => m.onRecover(fn));
export const ensureLang = (lang) => ensureLangImpl(W, new URL('../', PKG), lang);
export const ready = () => !!W;
export const has3d = () => !!(W && W.Match && W.Match.prototype.scene3d_json);
export const games = (lang) => JSON.parse(W.games_json(lang));
export const rules = (id, lang) => W.rules_text(id, lang);
export const setAi = (level, ms) => W.set_ai(level, ms);
const J = (s) => JSON.parse(s);
export class Game {
  constructor(id, mode, seed) { this.id = id; this.mode = mode; this.seed = seed; this.m = new W.Match(id, mode, seed); }
  free() { try { this.m.free && this.m.free(); } catch (e) { /* already freed */ } this.m = null; }
  render() { return this.m.render(); }
  moves() { return J(this.m.moves()); }
  play(mv) { const r = this.m.play(mv); return r.startsWith('!') ? { ok: false, err: r.slice(1) } : { ok: true, text: r }; }
  aiTurn() { return this.m.ai_turn(); }
  aiStep() { return this.m.ai_step(); }
  outcome() { return this.m.outcome(); }
  toMove() { return this.m.to_move(); }
  showMover() { this.m.show_mover && this.m.show_mover(); }
  scene(width, dark, title) { return J(this.m.scene_json(width, dark, title)); }
  click(i) { return J(this.m.scene_click(i)); }
  resetPick() { this.m.scene_reset(); }
  // the 3D stage (docs/play/scene3d.js) calls these names on the object returned by getMatch(): delegate them
  scene3d_json(...a) { return this.m.scene3d_json(...a); }
  scene3d_click(...a) { return this.m.scene3d_click(...a); }
  cam3_orbit(...a) { return this.m.cam3_orbit(...a); }
  cam3_zoom(...a) { return this.m.cam3_zoom(...a); }
  cam3_pan(...a) { return this.m.cam3_pan(...a); }
  cam3_reset() { return this.m.cam3_reset(); }
  cam3_preset(top) { return this.m.cam3_preset(top); }
  cam3_json() { return this.m.cam3_json(); }
  cam3_home(w, h) { return this.m.cam3_home(w, h); }
  cam3_fit(w, h) { return this.m.cam3_fit(w, h); }
}
export const newGame = (id, mode, seed) => new Game(id, mode, seed);
