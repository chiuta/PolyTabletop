// Adapter around the wasm engine (docs/play/pkg/polytabletop_web.js). The ONLY file that knows the wasm API: if the pkg changes
// (e.g. a set_lang_data(...) entry point once texts move out of the wasm) only this adapter needs an edit.
import { ROOT } from './i18n.js';
const NEW19 = ['sq', 'hy', 'bg', 'hr', 'cs', 'el', 'yi', 'ru', 'mk', 'pl', 'rmy', 'sr', 'sk', 'tt', 'tr', 'uk', 'rue', 'eo', 'la'];
let W = null;
// the engine embeds no translations: titles/rules of a language are fetched from play/pkg/lang/<code>.{t,r}.tsv (en is the fallback)
const LD = {};
async function ensureLang(W, base, lang) {
  if (!W || typeof W.set_lang_data !== 'function') return;
  for (const l of new Set(['en', lang])) for (const k of ['t', 'r']) {
    const key = l + '.' + k;
    if (l === 'ro') continue;
    LD[key] ??= fetch(new URL('pkg/lang/' + key + '.tsv', base)).then((r) => { if (!r.ok) throw new Error('lang ' + r.status); return r.text(); }).then((x) => { if (x) W.set_lang_data(x); }).catch(() => { delete LD[key]; });
    await LD[key];
  }
}
const rulesJson = {};
// recovery (retry with backoff, cache bypass): play/engine_retry.js, loaded only after the first attempt failed
const recovery = () => import(ROOT + 'play/engine_retry.js').catch(() => import(ROOT + 'play/engine_retry.js?x=' + Date.now()));
export async function load() {
  const url = ROOT + 'play/pkg/polytabletop_web.js';
  let m;
  try { m = await import(url); await m.default(); } catch (e) { m = await (await recovery()).retryEngine(new URL(url, location.href).href, e); }
  W = m;
  return api;
}
/** fn() runs when the network / the tab comes back (true stops the watching) */
export const onRecover = (fn) => recovery().then((r) => r.onRecover(fn));
class Game {
  constructor(id, mode, seed) { this.raw = new W.Match(id, mode, seed); this.mode = mode; }
  render() { return this.raw.render(); }
  outcome() { return this.raw.outcome(); }
  moves() { try { return JSON.parse(this.raw.moves()); } catch (e) { return []; } }
  play(m) { return this.raw.play(m); }
  aiTurn() { return this.raw.ai_turn(); }
  aiStep() { return this.raw.ai_step(); }
  toMove() { return this.raw.to_move(); }
  scene(w, dark, title) { return JSON.parse(this.raw.scene_json(w, dark, title)); }
  click(i) { return JSON.parse(this.raw.scene_click(i)); }
  reset() { this.raw.scene_reset(); }
  showMover() { if (this.raw.show_mover) this.raw.show_mover(); }
}
export const api = {
  ensureLang: (lang) => ensureLang(W, new URL(ROOT + 'play/', location.href), lang),
  can3: () => !!(W && W.Match && W.Match.prototype.scene3d_json),
  games(lang) { try { return JSON.parse(W.games_json(lang)); } catch (e) { return []; } },
  setAi(level, ms) { W.set_ai(level, ms); },
  newGame: (id, mode, seed) => new Game(id, mode, seed),
  async rules(id, lang) {
    if (NEW19.includes(lang)) {
      try {
        if (!rulesJson[lang]) { const r = await fetch(ROOT + 'i18n/rules_' + lang + '.json'); rulesJson[lang] = r.ok ? await r.json() : {}; }
        if (rulesJson[lang][id]) return rulesJson[lang][id];
      } catch (e) { /* fall through to the wasm text */ }
    }
    try { return W.rules_text(id, lang) || ''; } catch (e) { return ''; }
  },
};
