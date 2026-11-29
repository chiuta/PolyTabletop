// PolyTabletop redesign A "Dock": one shared shell, driven by data. Home and every game page boot the same module.
import { LANGS } from './meta.js';
import { el, $, LS, toast, announce } from './dom.js';
import { icon } from './icons.js';
import * as I from './i18n.js';
import * as D from './data.js';
import { Browser, gameUrl, homeUrl } from './browser.js';
import { Inspector } from './inspector.js';
import { Player } from './player.js';
import { Lobby } from './lobby.js';
import { dragSheet, swipeSides, swipeUp } from './gesture.js';

const DESK = matchMedia('(min-width:1100px)');
const body = document.body;

class App {
  constructor() { this.gid = null; this.theme = LS.get('ptt_theme'); }
  isDesktop() { return DESK.matches; }
  dark() { return document.documentElement.dataset.theme === 'dark'; }
  padTop() { return 68; }
  padBottom() { return 128; }
  applyTheme() {
    const th = this.theme || (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark');
    document.documentElement.dataset.theme = th;
    const m = $('meta[name=theme-color]'); if (m) m.setAttribute('content', th === 'dark' ? '#0f0e0c' : '#f4eddf');
  }
  toggleTheme() { this.theme = this.dark() ? 'light' : 'dark'; LS.set('ptt_theme', this.theme); this.applyTheme(); if (this.player) this.player.repaint(); this.relabelTheme(); }
  relabelTheme() { if (this.themeBtn) { const k = this.dark() ? 'light' : 'dark'; this.themeBtn.replaceChildren(icon(this.dark() ? 'sun' : 'moon'), el('span', { text: I.t(k) })); } }

  build() {
    const host = $('#app'); host.textContent = '';
    this.browser = new Browser(this); this.insp = new Inspector(this); this.player = new Player(this, this.insp); this.lobby = new Lobby(this);
    const nv = (name, key, fn, id) => el('button', { type: 'button', class: 'nv', id, 'data-ia': key, onclick: fn }, icon(name), el('span', { 'data-i': key }));
    this.nHome = el('a', { class: 'nv', id: 'nv-home', href: homeUrl(), 'data-ia': 'home', onclick: (e) => { if (e.metaKey || e.ctrlKey || e.shiftKey || e.button) return; e.preventDefault(); this.closeAll(); this.showLobby(null, true); } }, icon('home'), el('span', { 'data-i': 'home' }));
    this.nGames = nv('games', 'land_nav_games', () => this.toggleBrowser(), 'nv-games');
    this.nPlay = nv('play', 'play', () => this.playNow(), 'nv-play'); this.nPlay.classList.add('main');
    this.nLearn = nv('learn', 'learn', () => this.learnNow(), 'nv-learn');
    this.nLang = nv('globe', 'land_lang_label', () => this.toggleLang(), 'nv-lang');
    this.navbar = el('nav', { id: 'navbar', class: 'navbar', 'aria-label': 'PolyTabletop' }, this.nHome, this.nGames, this.nPlay, this.nLearn, this.nLang);
    this.main = el('main', { id: 'main', tabindex: '-1' });
    this.scrim = el('div', { id: 'scrim', class: 'scrim', onclick: () => this.closeAll() });
    this.buildLang(); this.buildKeys();
    this.edge = el('div', { class: 'edge', 'aria-hidden': 'true' }, el('span'));
    this.player.root.append(this.edge);
    host.append(el('a', { class: 'skip', href: '#main', 'data-i': 'play' }), this.navbar, this.browser.root, this.main, this.insp.root, this.scrim, this.langp, this.keysp,
      el('div', { id: 'toast', class: 'toast', role: 'status' }), el('div', { id: 'live', class: 'sr', 'aria-live': 'polite' }));
    swipeUp(this.navbar, () => this.openBrowser()); swipeUp(this.edge, () => this.openBrowser());
    swipeSides(this.main, (e) => !!this.gid && this.player.acceptSwipe(e), (d) => this.step(d));
    document.addEventListener('keydown', (e) => this.keys(e));
    DESK.addEventListener('change', () => { this.insp.open = DESK.matches && !!this.gid; this.insp.root.classList.toggle('open', this.insp.open); this.syncPanels(); });
    addEventListener('popstate', () => this.route(false));
    this.applyTheme(); matchMedia('(prefers-color-scheme: light)').addEventListener?.('change', () => { if (!this.theme) { this.applyTheme(); this.player.repaint(); } });
  }
  buildLang() {
    const lb = LANGS.map(([c, n]) => el('button', { type: 'button', class: 'lb', lang: c, dir: c === 'yi' ? 'rtl' : 'ltr', 'data-l': c, text: n, onclick: () => this.setLang(c) }));
    this.themeBtn = el('button', { type: 'button', class: 'pill', onclick: () => this.toggleTheme() });
    this.langp = el('div', { id: 'langp', class: 'langp glass', role: 'dialog', 'aria-labelledby': 'langh', inert: true },
      el('div', { class: 'lh' }, el('h2', { id: 'langh', 'data-i': 'land_lang_label' }), el('button', { type: 'button', class: 'x', 'data-ia': 'close', onclick: () => this.toggleLang(false) }, icon('close'))),
      el('div', { class: 'lgrid' }, ...lb),
      el('div', { class: 'lfoot' }, this.themeBtn, el('button', { type: 'button', class: 'pill', onclick: () => { this.toggleLang(false); this.showKeys(); } }, icon('kbd'), el('span', { 'data-i': 'shortcuts' }))));
  }
  buildKeys() {
    const rows = [['/ · Ctrl K', 'search'], ['[ · ]', 'prev'], ['3', 'd3'], ['U', 'undo'], ['H', 'hint'], ['N', 'restart'], ['R', 'rules'], ['L', 'learn'], ['I', 'moves'], ['T · 0', 'r3'], ['D', 'dark'], ['G', 'land_nav_games'], ['Esc', 'close']];
    this.keysp = el('div', { id: 'keysp', class: 'langp glass keys', role: 'dialog', 'aria-labelledby': 'keysh', inert: true },
      el('div', { class: 'lh' }, el('h2', { id: 'keysh', 'data-i': 'shortcuts' }), el('button', { type: 'button', class: 'x', 'data-ia': 'close', onclick: () => this.showKeys(false) }, icon('close'))),
      el('dl', null, ...rows.flatMap(([k, i]) => [el('dt', null, el('kbd', { text: k })), el('dd', { 'data-i': i })])));
  }
  relabel() {
    const l = I.getLang();
    for (const r of [this.navbar, this.langp, this.keysp, this.player.root, document]) I.applyI18n(r);
    this.browser.relabel(); this.insp.relabel(); this.player.relabel(); this.relabelTheme();
    for (const b of this.langp.querySelectorAll('.lb')) b.toggleAttribute('aria-current', b.dataset.l === l);
    this.title();
    if (!this.gid) this.lobby.render(this.cat);
  }
  title() {
    document.title = (this.gid ? D.title(this.gid) + ' — ' : '') + 'PolyTabletop';
    if (this.gid) this.player.relabel();
  }
  async setLang(l) {
    this.toggleLang(false);
    await I.setLang(l); await D.loadTitles(l);
    this.relabel(); announce(I.t('land_lang_label') + ': ' + LANGS.find((a) => a[0] === l)[1]);
  }

  // ---- panels
  syncPanels() {
    const d = this.isDesktop(), ing = !!this.gid;
    this.browser.root.inert = !d && !this.browser.open;
    this.insp.root.inert = !this.insp.open || !ing;
    body.classList.toggle('i-open', this.insp.open && ing);
    const sheet = !d && (this.browser.open || (this.insp.open && ing));
    body.classList.toggle('dim', sheet || !this.langp.inert);
    body.dataset.panel = this.browser.open && !d ? 'browser' : this.insp.open && ing && !d ? 'insp' : '';
  }
  openBrowser() { if (this.isDesktop()) { this.browser.q.focus(); this.browser.q.select(); } else { this.insp.setOpen(false); this.browser.setOpen(true); this.browser.scrollToCurrent(); } }
  toggleBrowser() { if (this.isDesktop()) this.openBrowser(); else if (this.browser.open) this.browser.setOpen(false); else this.openBrowser(); }
  toggleLang(on) { const open = on ?? this.langp.inert; this.langp.inert = !open; this.langp.classList.toggle('open', open); this.nLang.setAttribute('aria-expanded', String(open)); if (open) { this.keysp.inert = true; this.keysp.classList.remove('open'); setTimeout(() => (this.langp.querySelector('[aria-current]') || this.langp.querySelector('.lb')).focus({ preventScroll: true }), 80); } this.syncPanels(); }
  showKeys(on) { const open = on ?? this.keysp.inert; this.keysp.inert = !open; this.keysp.classList.toggle('open', open); if (open) { this.toggleLang(false); setTimeout(() => this.keysp.querySelector('.x').focus({ preventScroll: true }), 80); } this.syncPanels(); }
  closeAll() {
    if (!this.isDesktop()) { this.browser.setOpen(false); this.insp.setOpen(false); }
    this.langp.inert = true; this.langp.classList.remove('open'); this.keysp.inert = true; this.keysp.classList.remove('open'); this.player.toggleSettings(false); this.syncPanels();
  }
  anyOpen() { return !this.langp.inert || !this.keysp.inert || (!this.isDesktop() && (this.browser.open || this.insp.open)) || !this.player.settings.hidden; }
  focusStage() { if (this.gid) this.player.focusStage(); else this.main.focus({ preventScroll: true }); }

  // ---- navigation (history API; every game also exists as its own static page)
  route(first) {
    const m = location.pathname.match(/\/g\/([^/]+)\.html$/);
    const qs = new URLSearchParams(location.search);
    if (m && D.D.byId.has(m[1])) return this.showGame(m[1]);
    return this.showLobby(qs.get('c'), false, first);
  }
  async go(id) {
    if (!D.D.byId.has(id)) return;
    this.closeAll();
    try { history.pushState({ g: id }, '', gameUrl(id)); } catch (e) { /* sandbox */ }
    await this.showGame(id);
  }
  step(dir) {
    if (!this.gid) return;
    const n = D.neighbor(this.gid, dir); if (!n) return;
    this.go(n.id); toast(D.title(n.id));
  }
  showLobby(cat, push) {
    this.cat = cat && D.D.byCat.has(cat) ? cat : null; this.gid = null;
    if (push) { try { history.pushState({}, '', homeUrl(this.cat)); } catch (e) { /* sandbox */ } }
    body.classList.remove('ingame'); body.classList.add('lobby');
    this.player.dispose(); this.insp.setOpen(false);
    this.main.replaceChildren(this.lobby.root); this.lobby.render(this.cat);
    document.title = (this.cat ? I.t('cat_' + this.cat) + ' — ' : '') + 'PolyTabletop';
    this.nPlay.classList.remove('on'); this.nHome.setAttribute('aria-current', 'page');
    this.syncPanels(); this.main.scrollTop = 0;
  }
  async showGame(id) {
    this.gid = id; this.cat = null;
    body.classList.add('ingame'); body.classList.remove('lobby'); body.dataset.g = id;
    if (this.main.firstChild !== this.player.root) this.main.replaceChildren(this.player.root);
    this.nHome.removeAttribute('aria-current');
    D.pushRecent(id); this.browser.setCurrent(id);
    this.player.h1.textContent = D.title(id); this.player.sub.textContent = I.t('cat_' + D.D.byId.get(id).cat);
    document.title = D.title(id) + ' — PolyTabletop';
    if (this.isDesktop() && !this.insp.open) { this.insp.open = true; this.insp.root.classList.add('open'); }
    this.syncPanels();
    announce(D.title(id));
    await this.player.open(id);
    if (this.wantLearn) { this.wantLearn = false; this.insp.openTab('learn'); }
  }
  playNow() {
    this.closeAll();
    if (this.gid) return this.focusStage();
    const r = D.recent(); this.go(r[0] || D.D.games[Math.floor(Math.random() * D.D.games.length)].id);
  }
  learnNow() {
    if (this.gid) return this.insp.toggleTab('learn');
    this.wantLearn = true; const r = D.recent(); this.go(r[0] || 'chess');
  }

  // ---- keyboard
  keys(e) {
    if (e.defaultPrevented) return;
    const tg = e.target, typing = tg && (tg.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(tg.tagName));
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); this.openBrowser(); return; }
    if (e.key === 'Escape' && this.anyOpen()) { e.preventDefault(); this.closeAll(); this.focusStage(); return; }
    if (typing || e.ctrlKey || e.metaKey) return;
    if (e.altKey && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) { e.preventDefault(); this.step(e.key === 'ArrowRight' ? 1 : -1); return; }
    if (e.altKey) return;
    const k = e.key.length === 1 ? e.key.toLowerCase() : e.key, P = this.player, g = !!this.gid;
    const run = (f) => { e.preventDefault(); f(); };
    if (k === '/') run(() => this.openBrowser());
    else if (k === 'g') run(() => this.toggleBrowser());
    else if (k === '?') run(() => this.showKeys());
    else if (k === 'd') run(() => this.toggleTheme());
    else if (g && k === '[') run(() => this.step(-1));
    else if (g && k === ']') run(() => this.step(1));
    else if (g && (k === '3' || k === 'v')) run(() => P.setView(!P.v3));
    else if (g && k === 'u') run(() => P.undo());
    else if (g && k === 'h') run(() => P.hint());
    else if (g && k === 'n') run(() => P.restart());
    else if (g && k === 'r') run(() => this.insp.toggleTab('rules'));
    else if (g && k === 'l') run(() => this.insp.toggleTab('learn'));
    else if (g && k === 'i') run(() => this.insp.toggleTab('moves'));
    else if (g && P.v3 && k === 't') run(() => P.stage3.top());
    else if (g && P.v3 && k === '0') run(() => P.stage3.reset());
  }
}

async function boot() {
  const app = new App();
  try {
    const lang = I.detect();
    await Promise.all([I.setLang(lang), D.init()]);
    await D.loadTitles(lang);
  } catch (e) {
    console.error(e); $('#app').textContent = 'PolyTabletop: could not load the game list.'; return;
  }
  app.build(); app.relabel(); app.route(true);
  if ('serviceWorker' in navigator && location.protocol.startsWith('http') && !navigator.webdriver) navigator.serviceWorker.register(new URL('../../sw.js', import.meta.url).href).catch(() => {});
}
boot();
