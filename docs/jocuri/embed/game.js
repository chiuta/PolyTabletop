// Entry module of every game page (docs/jocuri/<id>.html): the tabs (Play | Rules | Learn | Media | Info) and the lazy inline player.
// Everything else on the page (previous/next links, rules, tutorial, media, rankings) is plain HTML and works without this file.
// Tabs: WAI-ARIA tablist, arrow keys (RTL-aware), Home/End, #hash deep links. The wasm engine starts only while the Play tab is shown.
import { setLang } from './lang.js';
import * as E from './engine.js';

const $ = (s, r = document) => r.querySelector(s);
const root = document.documentElement;
const tabs = [...document.querySelectorAll('.gtabs [role=tab]')];
const panels = tabs.map((b) => document.getElementById(b.getAttribute('aria-controls')));
// legacy anchors of the old single-column page and of the new tabs -> tab key (data-k)
const ALIAS = { play: 'play', rules: 'rules', ru: 'rules', tu: 'learn', tutorial: 'learn', learn: 'learn', media: 'media', info: 'info', table: 'info', rank: 'info', rankings: 'info', cli: 'info' };
const KEY = tabs.map((b) => b.dataset.k);
let player = null, starting = null, failed = false, cur = -1;

function sel(i, focus, push) {
  if (i === cur) { if (focus) tabs[i].focus(); return; }
  cur = i;
  tabs.forEach((b, j) => { b.setAttribute('aria-selected', String(i === j)); b.tabIndex = i === j ? 0 : -1; panels[j].hidden = i !== j; panels[j].classList.toggle('on', i === j); });
  if (focus) tabs[i].focus();
  if (push) { try { history.replaceState(null, '', location.pathname + location.search + '#' + tabs[i].dataset.k); } catch (e) { /* sandboxed */ } }
  if (i === 0) start();
  if (KEY[i] === 'learn' || KEY[i] === 'media') lazy();
}
tabs.forEach((b, i) => {
  b.addEventListener('click', () => sel(i, false, true));
  b.addEventListener('keydown', (e) => {
    const rtl = root.dir === 'rtl'; let n = i;
    if (e.key === 'ArrowRight') n = (i + (rtl ? -1 : 1) + tabs.length) % tabs.length;
    else if (e.key === 'ArrowLeft') n = (i + (rtl ? 1 : -1) + tabs.length) % tabs.length;
    else if (e.key === 'Home') n = 0; else if (e.key === 'End') n = tabs.length - 1; else return;
    e.preventDefault(); sel(n, true, true);
  });
});
function fromHash() {
  let h = ''; try { h = decodeURIComponent(location.hash.slice(1).split('&')[0]).toLowerCase(); } catch (e) { /* malformed escape */ }   // #play&v=1&g=..&s=..&h=..&mv=..&c=..: a shared position (window.PTX.readPos, SHARE_LINKS.md)
  const i = KEY.indexOf(ALIAS[h] || h);
  return i < 0 ? 0 : i;
}
addEventListener('hashchange', () => { if (location.hash) sel(fromHash(), false, false); });

const dark = () => (root.dataset.theme ? root.dataset.theme === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches);
// state "fail": no WebAssembly in this browser (permanent). state "down": the engine file did not load (network, or the site is being updated): a translated
// message with a Retry button; the start is also retried by itself when the network or the tab comes back (engine.js -> play/engine_retry.js).
let watching = false;
function fail(e) {
  failed = true; if (e) console.warn('player unavailable', e && e.message);
  const h = $('#gp-host'); if (!h) return;
  h.dataset.state = typeof WebAssembly === 'object' ? 'down' : 'fail';
  if (h.dataset.state === 'down') label();
  if (h.dataset.state === 'down' && !watching) { watching = true; E.onRecover(async () => { if (!failed) return true; await retry(); return !failed; }).catch(() => { watching = false; }); }
}
/** the message and the button come in English with the page; the language of the page is applied from play/engine_retry.js */
function label(l) {
  E.strings(l || root.lang || 'en').then((s) => { const p = $('.gp-down p'), b = $('.gp-retry'); if (p) p.textContent = s.pg_eng_down; if (b) b.textContent = s.pg_retry; }).catch(() => {});
}
function retry() {
  if (!failed) return Promise.resolve();
  failed = false; starting = null;
  const h = $('#gp-host'); if (h) h.dataset.state = 'loading';
  start();
  return starting || Promise.resolve();
}
const rb = $('.gp-retry'); if (rb) rb.addEventListener('click', () => { rb.disabled = true; retry().finally(() => { rb.disabled = false; }); });
function css(name = 'player') {
  return new Promise((ok) => {
    if ($(`link[data-gp=${name}]`)) return ok();
    const l = document.createElement('link'); l.rel = 'stylesheet'; l.href = new URL(`./${name}.css`, import.meta.url).href; l.dataset.gp = name;
    l.onload = l.onerror = () => ok(); document.head.appendChild(l);
  });
}
// lightbox + tutorial rules (panels.css) are needed only for the Learn / Media tabs: load them when one opens, or when the page is idle
const lazy = () => css('panels');
/** Starts the engine and the first game; idempotent. Called when the Play tab is (or becomes) visible. */
function start() {
  if (player) { player.repaint(); return; }
  if (starting || failed) return;
  const host = $('#gp-host'), id = host.dataset.g;
  // the wasm engine starts loading right now, in parallel with the stylesheet and the player module
  const eng = E.load().then(() => true, (e) => { fail(e); return false; });
  starting = Promise.all([import('./player.js'), css(), setLang(root.lang || 'en'), eng]).then(async ([m, , , ok]) => {
    if (!ok) return;
    const p = new m.Player({ dark, onRules: () => sel(Math.max(0, KEY.indexOf('rules')), true, true) });
    p.relabel();
    host.append(p.root);
    host.dataset.state = 'ready';
    let pos = null; try { pos = window.PTX && window.PTX.readPos ? await window.PTX.readPos() : null; } catch (e) { pos = { error: 'bad' }; }   // SHARE_LINKS.md: fragment or query, any of the three formats
    if (pos && !pos.error && pos.g && pos.g !== id) pos = { error: 'bad' };   // a link of another game
    if (!(await p.open(id, pos))) { p.destroy(); p.root.remove(); fail(); return; }
    player = p;
    keepOffline();
    new MutationObserver(() => p.repaint()).observe(root, { attributes: true, attributeFilter: ['data-theme'] });
  }).catch((e) => fail(e));
}
/** Offline after the first visit: tell the service worker which files this page used (it stores them; see sw.js "message"). */
function keepOffline() {
  if (!('serviceWorker' in navigator) || !/^https?:$/.test(location.protocol)) return;
  const urls = performance.getEntriesByType('resource').map((r) => r.name).filter((n) => { try { const u = new URL(n); return u.origin === location.origin && /\.(wasm|js|css|json|tsv)$/.test(u.pathname); } catch (e) { return false; } });
  navigator.serviceWorker.ready.then((r) => r.active && r.active.postMessage({ keep: [location.pathname, ...new Set(urls)].slice(0, 60) })).catch(() => {});
}
// the page announces its language (window.pageApply in the page script): the player strings follow it
addEventListener('ptlang', async (e) => {
  await setLang(e.detail.l);
  if (player) player.relabel();
  if (failed && $('#gp-host').dataset.state === 'down') label(e.detail.l);
});
sel(fromHash(), false, false);
(window.requestIdleCallback || setTimeout)(() => setTimeout(lazy, 1500));
