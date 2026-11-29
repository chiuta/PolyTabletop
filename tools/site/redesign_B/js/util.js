// Small shared helpers (no dependencies).
export const $ = (id) => document.getElementById(id);
export const LS = {
  get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* private mode / blocked */ } },
};
export const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
const MAP = { 'ß': 'ss', 'ł': 'l', 'đ': 'd', 'ð': 'd', 'ı': 'i', 'ø': 'o', 'æ': 'ae', 'œ': 'oe', 'þ': 'th', 'ё': 'е', 'й': 'и', 'ғ': 'г', 'ү': 'у', 'ң': 'н', 'ә': 'а', 'ө': 'о', 'һ': 'х' };
/** Diacritic-insensitive fold: NFKD, strip combining marks (also Hebrew niqqud / Armenian / Greek tonos), lower-case, a few letter maps. */
export function fold(s) {
  let r = String(s).normalize('NFKD').replace(/\p{M}+/gu, '').toLowerCase();
  let o = '';
  for (const c of r) o += MAP[c] || c;
  return o;
}
export const debounce = (f, ms) => { let t = 0; return (...a) => { clearTimeout(t); t = setTimeout(() => f(...a), ms); }; };
export const reduced = () => !!(window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches);
export function el(tag, attrs = {}, ...kids) {
  const n = document.createElement(tag);
  for (const k in attrs) {
    const v = attrs[k];
    if (v === false || v == null) continue;
    if (k === 'class') n.className = v;
    else if (k === 'text') n.textContent = v;
    else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
    else n.setAttribute(k, v === true ? '' : v);
  }
  for (const c of kids) if (c != null) n.append(c.nodeType ? c : document.createTextNode(c));
  return n;
}
// Inline icon sprite: 24x24 stroke icons, no external assets.
const P = {
  search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zm9 16-4-4',
  back: 'M15 5l-7 7 7 7',
  close: 'M6 6l12 12M18 6 6 18',
  cube: 'M12 3 4 7.5v9L12 21l8-4.5v-9L12 3zm0 9 8-4.5M12 12 4 7.5M12 12v9',
  square: 'M5 5h14v14H5zM5 12h14M12 5v14',
  reset: 'M4 12a8 8 0 1 0 3-6.2M4 4v4h4',
  top: 'M12 4v16M5 11l7-7 7 7',
  book: 'M5 4h10a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3V4zM5 17a3 3 0 0 1 3-3h10',
  again: 'M20 12a8 8 0 1 1-2.3-5.7M20 4v5h-5',
  gear: 'M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1',
  globe: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18',
  theme: 'M12 3a9 9 0 1 0 0 18V3zm0 0a9 9 0 0 1 0 18',
  play: 'M8 5v14l11-7z',
  dice: 'M5 5h14v14H5zM9 9h.01M15 9h.01M12 12h.01M9 15h.01M15 15h.01',
  list: 'M5 7h14M5 12h14M5 17h14',
  next: 'M9 5l7 7-7 7',
  keys: 'M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8',
};
export function icon(name, cls = '') {
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('aria-hidden', 'true'); s.setAttribute('class', 'ic ' + cls);
  const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  p.setAttribute('d', P[name] || '');
  if (name === 'play') p.setAttribute('fill', 'currentColor');
  s.append(p);
  return s;
}
