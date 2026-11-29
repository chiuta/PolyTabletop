// Catalogue (docs/redesign/B/data.json, generated from docs/data/games.json + docs/data/rank.json) and the search engine of the palette.
import { fold } from './util.js';
import { BASE, lang, t, titleOf, loadAllTitles } from './i18n.js';
export const D = { cats: [], origins: [], games: [], byId: new Map(), langs: [], native: {} };
export async function loadData() {
  const j = await (await fetch(BASE + 'data.json')).json();
  D.cats = j.c; D.origins = j.o; D.langs = j.l; D.native = j.n;
  D.games = j.g.map((r, i) => ({ id: r[0], ci: r[1], cat: j.c[r[1]], en: r[2], oi: r[3], rank: r[4], i }));
  for (const g of D.games) D.byId.set(g.id, g);
  return D;
}
export const originName = (g) => {
  if (g.oi < 0) return '';
  const o = D.origins[g.oi];
  const k = ['en', 'ro', 'fr', 'it', 'es', 'pt', 'de', 'hu'].indexOf(lang);
  return o[k >= 0 ? k : 0] || o[0];
};
export const catLabel = (c) => t('cat_' + c) || c;
// fold cache per language
let cache = null, cacheLang = '';
function index() {
  if (cache && cacheLang === lang) return cache;
  cache = D.games.map((g) => fold(titleOf(g) + ' ' + g.en + ' ' + g.id.replace(/_/g, ' ')));
  cacheLang = lang;
  return cache;
}
export const invalidate = () => { cache = null; };
// folded titles of the 27 languages joined per game (built once, on the first query of 2+ characters)
let allIdx = null;
async function allIndex() {
  if (allIdx) return allIdx;
  const all = await loadAllTitles();
  const m = new Map();
  for (const l in all) for (const id in all[l]) m.set(id, (m.get(id) || '') + ' ' + fold(all[l][id]).replace(/[(),\-]/g, ' '));
  return (allIdx = m);
}
/** score one needle token against a haystack: prefix of a word > substring > in-order subsequence. */
function score(tok, hay) {
  const i = hay.indexOf(tok);
  if (i >= 0) return (i === 0 || hay[i - 1] === ' ' ? 100 : 60) - Math.min(i, 30) * 0.2;
  if (tok.length < 3) return 0;
  let p = 0;
  for (const c of hay) { if (c === tok[p]) { p++; if (p === tok.length) return 20; } }
  return 0;
}
/**
 * Search over games. q: raw text; f: {cat, origin} filters. Matches (all tokens): title in the current language, English title, id,
 * category label, country of origin; and, once loaded, titles in all 27 languages.
 */
export async function search(q, f = {}) {
  const toks = fold(q).split(/\s+/).filter(Boolean);
  const idx = index();
  let allT = null;
  if (toks.join('').length >= 2) allT = await allIndex();
  const out = [];
  for (let n = 0; n < D.games.length; n++) {
    const g = D.games[n];
    if (f.cat && g.cat !== f.cat) continue;
    if (f.oi != null && g.oi !== f.oi) continue;
    let tot = 0, ok = true;
    for (const tk of toks) {
      let b = score(tk, idx[n]);
      if (b < 100) {
        const ex = fold(catLabel(g.cat) + ' ' + g.cat + ' ' + originName(g) + ' ' + (g.oi >= 0 ? D.origins[g.oi][0] : ''));
        const s2 = ex.includes(tk) ? 50 : 0;
        if (s2 > b) b = s2;
      }
      if (b < 100 && allT && tk.length >= 2 && allT.has(g.id) && (' ' + allT.get(g.id)).includes(' ' + tk)) b = Math.max(b, 70); // cross-language word-prefix
      if (!b) { ok = false; break; }
      tot += b;
    }
    if (ok) out.push([tot + (g.rank ? Math.max(0, 40 - g.rank / 3) : 0), n]);
  }
  out.sort((a, b) => b[0] - a[0] || a[1] - b[1]);
  return out.map((x) => D.games[x[1]]);
}
/** categories / origins whose label matches the query (shown as filter chips). */
export function matchFilters(q) {
  const tk = fold(q).trim();
  if (tk.length < 2) return [];
  const res = [];
  for (const c of D.cats) if (fold(catLabel(c) + ' ' + c).includes(tk)) res.push({ kind: 'cat', v: c, label: catLabel(c) });
  const seen = new Set();
  D.origins.forEach((o, oi) => {
    const k = ['en', 'ro', 'fr', 'it', 'es', 'pt', 'de', 'hu'].indexOf(lang);
    const name = o[k >= 0 ? k : 0] || o[0];
    if (!seen.has(name) && fold(o.join(' ')).includes(tk)) { seen.add(name); res.push({ kind: 'origin', v: oi, label: name }); }
  });
  return res.slice(0, 6);
}
