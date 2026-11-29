// Language handling: 27 languages, one small JSON per language (generated), English as the fallback, RTL for Yiddish.
import { LANGS, RTL } from './meta.js';
import { LS } from './dom.js';
const BASE = new URL('./i18n/', import.meta.url).href;
const state = { lang: 'en', S: {}, EN: {} };
export const getLang = () => state.lang;
export const isRtl = (l = state.lang) => RTL.includes(l);
async function json(u) { const r = await fetch(u); if (!r.ok) throw new Error(u); return r.json(); }
export function detect() {
  const qs = new URLSearchParams(location.search);
  for (const x of [qs.get('lang'), LS.get('ptt_lang'), ...(navigator.languages || [navigator.language])]) {
    const l = String(x || '').split(/[-_]/)[0].toLowerCase();
    if (LANGS.some((a) => a[0] === l)) return l;
  }
  return 'en';
}
export async function setLang(l, persist = true) {
  if (!LANGS.some((a) => a[0] === l)) l = 'en';
  if (!state.EN.home) state.EN = await json(BASE + 'en.json');
  state.S = l === 'en' ? state.EN : await json(BASE + l + '.json').catch(() => state.EN);
  state.lang = l;
  document.documentElement.lang = l;
  document.documentElement.dir = isRtl(l) ? 'rtl' : 'ltr';
  if (persist) LS.set('ptt_lang', l);
  return l;
}
export function t(k, v) {
  let s = state.S[k] ?? state.EN[k] ?? k;
  if (v) for (const x in v) s = s.split('{' + x + '}').join(v[x]);
  return s;
}
/** Fill every [data-i] (text), [data-ia] (aria-label + title) and [data-ip] (placeholder) under root from the current language. */
export function applyI18n(root = document) {
  for (const n of root.querySelectorAll('[data-i]')) n.textContent = t(n.dataset.i);
  for (const n of root.querySelectorAll('[data-ia]')) { const s = t(n.dataset.ia); n.setAttribute('aria-label', s); if (/^(BUTTON|A|INPUT)$/.test(n.tagName)) n.setAttribute('title', s); }
  for (const n of root.querySelectorAll('[data-ip]')) n.setAttribute('placeholder', t(n.dataset.ip));
}
