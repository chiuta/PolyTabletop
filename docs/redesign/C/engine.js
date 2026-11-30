// PolyTabletop "Table" prototype: the ONLY module that talks to the wasm package (docs/play/pkg).
// If the package API changes (e.g. set_lang_data), only this adapter changes. Plain ES module, no dependencies.
// Used API (same as docs/play/index.html): default(), games_json(lang), rules_text(id, lang), set_ai(level, ms),
// new Match(id, mode, seed) with render/moves/play/ai_turn/ai_step/scene_json/scene_click/scene_reset/scene3d_json/
// scene3d_click/cam3_*/to_move/outcome/show_mover.
let cached = null;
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

const recovery = (playBase) => { const u = new URL('engine_retry.js', playBase).href; return import(u).catch(() => import(u + '?x=' + Date.now())); };
/** fn() runs when the network / the tab comes back (true stops the watching) */
export const onRecover = (playBase, fn) => recovery(playBase).then((r) => r.onRecover(fn));

/** Loads the engine once. Resolves to a facade; rejects if the wasm package is missing or cannot start. */
export function loadEngine(playBase) {
  if (!cached) {
    cached = (async () => {
      const url = new URL('pkg/polytabletop_web.js', playBase).href;
      let W;
      try { W = await import(url); await W.default(); } catch (e) { W = await (await recovery(playBase)).retryEngine(url, e); }
      return facade(W, playBase);
    })();
    cached.catch(() => { cached = null; });
  }
  return cached;
}

function facade(W, base) {
  const safe = (f, d) => { try { return f(); } catch (e) { return d; } };
  return {
    raw: W,
    ensureLang: (lang) => ensureLang(W, base, lang),
    can3: () => !!(W.Match && W.Match.prototype.scene3d_json),
    /** [{id,title,cat,hidden}] ; `hidden` = the game has hidden information (HOTSEAT_SAFE list). */
    list: (lang) => safe(() => JSON.parse(W.games_json(lang)), []),
    rules: (id, lang) => safe(() => W.rules_text(id, lang) || W.rules_text(id, 'en') || '', ''),
    setAi: (level, ms) => W.set_ai(level, ms),
    match: (id, mode, seed) => new W.Match(id, mode, seed),
  };
}
