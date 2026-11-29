// Game catalogue (docs/data/games.json = [id, category, English title]) + localised titles + diacritic-insensitive fuzzy search.
import { CATS } from './meta.js';
import { LS } from './dom.js';
const ROOT = new URL('../../', import.meta.url);
export const D = { games: [], byId: new Map(), byCat: new Map(), titles: {}, hay: new Map() };
export async function init() {
  const r = await fetch(new URL('data/games.json', ROOT));
  if (!r.ok) throw new Error('games.json');
  D.games = (await r.json()).map(([id, cat, en]) => ({ id, cat, en }));
  for (const c of CATS) D.byCat.set(c, []);
  for (const g of D.games) { D.byId.set(g.id, g); (D.byCat.get(g.cat) || D.byCat.set(g.cat, []).get(g.cat)).push(g); }
}
export async function loadTitles(lang) {
  D.titles = {};
  if (lang !== 'en') {
    try { const r = await fetch(new URL('i18n/titles_' + lang + '.json', ROOT)); if (r.ok) D.titles = await r.json(); } catch (e) { /* English titles */ }
  }
  D.hay.clear();
}
export const title = (id) => D.titles[id] || (D.byId.get(id) || {}).en || id;
export const norm = (s) => String(s).normalize('NFD').replace(/\p{M}+/gu, '').toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim();
export function neighbor(id, dir) {
  const g = D.byId.get(id); if (!g) return null;
  const l = D.byCat.get(g.cat); const i = l.indexOf(g);
  return l[(i + dir + l.length) % l.length];
}
function score(h, q) {
  const i = h.indexOf(q);
  if (i >= 0) return 1000 - (i === 0 ? 0 : h[i - 1] === ' ' ? 10 : 50 + i);
  let j = 0, gaps = 0, last = -1;
  for (let k = 0; k < h.length && j < q.length; k++) if (h[k] === q[j]) { if (last >= 0 && k - last > 1) gaps += k - last - 1; last = k; j++; }
  return j === q.length ? 400 - gaps * 4 - h.length / 100 : -1;
}
export function search(query, pool = D.games) {
  const toks = norm(query).split(' ').filter(Boolean);
  if (!toks.length) return [];
  const out = [];
  for (const g of pool) {
    let h = D.hay.get(g.id);
    if (!h) { h = norm(title(g.id)) + ' ' + norm(g.en) + ' ' + g.id.replace(/_/g, ' '); D.hay.set(g.id, h); }
    let s = 0;
    for (const q of toks) { const x = score(h, q); if (x < 0) { s = -1; break; } s += x; }
    if (s >= 0) out.push([s, g]);
  }
  const loc = new Intl.Collator(undefined, { sensitivity: 'base' });
  out.sort((a, b) => b[0] - a[0] || loc.compare(title(a[1].id), title(b[1].id)));
  return out.map((x) => x[1]);
}
// recently played (shared by lobby "Continue" and the browser)
export const recent = () => { try { return JSON.parse(LS.get('ptt_a_recent') || '[]').filter((id) => D.byId.has(id)).slice(0, 8); } catch (e) { return []; } };
export function pushRecent(id) { const r = [id, ...recent().filter((x) => x !== id)].slice(0, 8); LS.set('ptt_a_recent', JSON.stringify(r)); }
