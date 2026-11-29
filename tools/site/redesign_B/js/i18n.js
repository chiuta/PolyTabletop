// 27 languages: per-language UI strings come from ../i18n/<code>.json (small, lazy); English is the fallback.
// Titles come from the site's existing lazy files ../../../i18n/titles_<code>.json (+ titles_all.json for cross-language search).
import { LS } from './util.js';
export const ROOT = new URL('../../../', import.meta.url).href;      // docs/
export const BASE = new URL('../', import.meta.url).href;           // docs/redesign/B/
export const RTL = ['yi'];
let ALL = [];
let NAT = {};
let S = {}, EN = {};
export let lang = 'en';
const listeners = [];
export const onLang = (f) => listeners.push(f);
export const langs = () => ALL;
export const native = (l) => NAT[l] || l;
export const t = (k) => (S[k] != null && S[k] !== '' ? S[k] : EN[k] != null ? EN[k] : '');
export const tf = (k, o) => t(k).replace(/\{(\w+)\}/g, (m, n) => (o[n] != null ? o[n] : m));
async function getJSON(u) { const r = await fetch(u); if (!r.ok) throw new Error(u + ' ' + r.status); return r.json(); }
export function initLangs(codes, nat) { ALL = codes; NAT = nat; }
export function pickLang() {
  const q = new URLSearchParams(location.search).get('lang');
  const c = String(q || LS.get('pt-lang') || LS.get('ptt_lang') || navigator.language || 'en').split(/[-_]/)[0].toLowerCase();
  return ALL.includes(c) ? c : 'en';
}
export async function setLang(l, persist = true) {
  if (!ALL.includes(l)) l = 'en';
  if (!Object.keys(EN).length) EN = await getJSON(BASE + 'i18n/en.json');
  S = l === 'en' ? EN : await getJSON(BASE + 'i18n/' + l + '.json').catch(() => EN);
  lang = l;
  if (persist) { LS.set('pt-lang', l); LS.set('ptt_lang', l); }
  document.documentElement.lang = l;
  document.documentElement.dir = RTL.includes(l) ? 'rtl' : 'ltr';
  titles = null;
  for (const f of listeners) f(l);
}
// ---- titles
let titles = null, titlesFor = '';
export async function loadTitles() {
  if (lang === 'en') return {};
  if (titles && titlesFor === lang) return titles;
  const l = lang;
  try { titles = await getJSON(ROOT + 'i18n/titles_' + l + '.json'); } catch (e) { titles = {}; }
  titlesFor = l;
  return titles;
}
export const titleOf = (g) => (titles && titlesFor === lang && titles[g.id]) || g.en;
let all = null;
export async function loadAllTitles() {
  if (all) return all;
  try { all = await getJSON(ROOT + 'i18n/titles_all.json'); } catch (e) { all = {}; }
  return all;
}
