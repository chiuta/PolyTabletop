// PolyTabletop "Table" prototype: shared shell for the lobby (index.html) and every game page (g/<id>.html).
// One module: router (History API, real URLs), 27-language strings (lazy JSON), theme, search, flat accessible list,
// minimap, breadcrumbs, the 3D room (room.js) and the game stage (game.js). Plain ES modules, no build step, CSP 'self'.
import { createRoom, drawMini, miniPick, catColor, rgbCss } from './room.js';
import { loadEngine, onRecover } from './engine.js';

const LANGS = [["en","English","ltr"],["ro","Română","ltr"],["fr","Français","ltr"],["it","Italiano","ltr"],["es","Español","ltr"],["pt","Português","ltr"],["de","Deutsch","ltr"],["hu","Magyar","ltr"],["sq","Shqip","ltr"],["hy","Հայերեն","ltr"],["bg","Български","ltr"],["hr","Hrvatski","ltr"],["cs","Čeština","ltr"],["el","Ελληνικά","ltr"],["yi","ייִדיש","rtl"],["ru","Русский","ltr"],["mk","Македонски","ltr"],["pl","Polski","ltr"],["rmy","Romani čhib","ltr"],["sr","Српски","ltr"],["sk","Slovenčina","ltr"],["tt","Татарча","ltr"],["tr","Türkçe","ltr"],["uk","Українська","ltr"],["rue","Русиньскый","ltr"],["eo","Esperanto","ltr"],["la","Latina","ltr"]];
const BASE = new URL('./', import.meta.url);
const ROOT = new URL('../../', BASE);
const PLAY = new URL('play/', ROOT);
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
const LS = { get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } }, set(k, v) { try { localStorage.setItem(k, v); } catch (e) { /* blocked storage */ } } };
const fold = (s) => String(s).normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const qs = new URLSearchParams(location.search);
const A = { lang: 'en', theme: 'dark', T: {}, EN: {}, games: [], by: {}, cats: [], titles: {}, tut: null, room: null, game: null, gameId: null, view: 'room', level: { level: 'room' }, engineErr: false, token: 0 };
const t = (k) => A.T[k] || A.EN[k] || '';
const dirOf = (l) => (LANGS.find((x) => x[0] === l) || [])[2] || 'ltr';
const titleOf = (g) => A.titles[g.id] || g.en;
const catName = (c) => t('cat_' + c) || c;

// ---------- data
async function getJson(url) { const r = await fetch(url); if (!r.ok) throw new Error(url + ' ' + r.status); return r.json(); }
async function loadData() {
  const raw = await getJson(new URL('data/games.json', ROOT).href);
  A.games = raw.map(([id, cat, en]) => ({ id, cat, en }));
  A.by = {}; for (const g of A.games) (A.by[g.cat] ||= []).push(g);
  A.cats = Object.keys(A.by).sort();
  getJson(new URL('play/tutorials.json', ROOT).href).then((j) => { A.tut = j; if (A.game && A.gameId && j.n[A.gameId]) A.game.tutorialReady(); }).catch(() => {});
}
async function loadLang(l) {
  if (!LANGS.some((x) => x[0] === l)) l = 'en';
  if (!Object.keys(A.EN).length) A.EN = await getJson(new URL('i18n/en.json', BASE).href);
  A.T = l === 'en' ? A.EN : await getJson(new URL('i18n/' + l + '.json', BASE).href).catch(() => A.EN);
  A.titles = {};
  if (l !== 'en') A.titles = await getJson(new URL('i18n/titles_' + l + '.json', ROOT).href).catch(() => ({}));
  A.lang = l;
  for (const g of A.games) g.k = fold(titleOf(g) + ' ' + g.en + ' ' + g.id.replace(/_/g, ' '));
}
function pickLang() {
  const c = String(qs.get('lang') || LS.get('ptt_lang') || (navigator.language || 'en')).split(/[-_]/)[0].toLowerCase();
  return LANGS.some((x) => x[0] === c) ? c : 'en';
}

// ---------- chrome
function build() {
  document.body.innerHTML = `
<a class="skip" href="#flat" id="skip"></a>
<div class="app" id="app" data-view="room">
<header class="bar" id="bar">
  <a class="brand" id="brand" href="./"><svg viewBox="0 0 24 24" width="26" height="26" aria-hidden="true"><path d="M3 9l9-5 9 5-9 5-9-5z" fill="#ffb454"/><path d="M3 9v6l9 5v-6L3 9z" fill="#b8742a"/><path d="M21 9v6l-9 5v-6l9-5z" fill="#7a4a1a"/></svg><span>PolyTabletop</span></a>
  <nav class="crumbs" id="crumbs"><ol id="crumbl"></ol></nav>
  <form class="search" id="sform" role="search" autocomplete="off"><input type="search" id="q" role="combobox" aria-expanded="false" aria-controls="sugg" aria-autocomplete="list" enterkeyhint="search"><ul id="sugg" role="listbox" hidden></ul></form>
  <div class="seg" id="vseg0" role="group"><button type="button" id="vroom" aria-pressed="true"></button><button type="button" id="vlist" aria-pressed="false"></button></div>
  <select id="lang" aria-label="Language" autocomplete="off"></select>
  <button type="button" class="btn ico" id="theme"><span aria-hidden="true">◐</span></button>
</header>
<main id="main">
  <h1 class="sr" id="h1">PolyTabletop</h1>
  <section class="roomview" id="roomview" data-level="room" aria-label="">
    <canvas id="room" tabindex="0" role="application"></canvas>
    <div class="hud tl"><button type="button" class="btn big" id="hback" hidden></button></div>
    <div class="hud bl" id="pager" hidden><button type="button" class="btn ico" id="pp"></button><span id="pl" aria-live="polite"></span><button type="button" class="btn ico" id="pn"></button></div>
    <div class="hud br"><button type="button" class="btn ico" id="zout" aria-label="−">−</button><button type="button" class="btn ico" id="zin" aria-label="+">+</button><button type="button" class="btn ico" id="zrs">⟲</button></div>
    <div class="mini" id="miniw"><canvas id="mini" width="132" height="132"></canvas></div>
    <p class="hint" id="hint"></p><div class="tip" id="tip" hidden></div>
  </section>
  <section class="gameview" id="gameview" aria-label="">
    <aside class="rail" id="rail"><button type="button" class="btn big" id="rback"></button><div class="mini" id="rminiw"><canvas id="rmini" width="176" height="176"></canvas></div><p class="rcat" id="rcat"></p></aside>
    <div class="gwrap" id="gwrap"></div>
  </section>
  <section class="flat" id="flatw"><h2 id="flath"></h2><p id="flatc" class="muted"></p><nav id="flat" aria-label=""></nav></section>
</main>
<div id="live" class="sr" role="status" aria-live="polite"></div>
</div>`;
  $('lang').innerHTML = LANGS.map(([c, n, d]) => `<option value="${c}" lang="${c}" dir="${d}">${esc(n)}</option>`).join('');
}

function applyStrings() {
  const dir = dirOf(A.lang);
  document.documentElement.lang = A.lang; document.documentElement.dir = dir;
  $('lang').value = A.lang; $('lang').setAttribute('aria-label', t('pg_lang'));
  $('q').placeholder = t('pg_search'); $('q').setAttribute('aria-label', t('pg_search'));
  $('skip').textContent = t('pg_skip'); $('theme').setAttribute('aria-label', t('pg_theme')); $('theme').title = t('pg_theme');
  $('vroom').textContent = t('room'); $('room').setAttribute('aria-label', t('room')); $('vlist').textContent = t('list'); $('vseg0').setAttribute('aria-label', t('room') + ' / ' + t('list'));
  $('hback').textContent = '‹ ' + t('back_room'); $('rback').textContent = '‹ ' + t('back_room');
  $('pp').textContent = '‹'; $('pn').textContent = '›'; $('pp').setAttribute('aria-label', t('pg_prev')); $('pn').setAttribute('aria-label', t('pg_next'));
  $('zrs').setAttribute('aria-label', t('r3')); $('zrs').title = t('r3'); $('zin').title = '+'; $('zout').title = '−';
  $('hint').textContent = t('help_room'); $('roomview').setAttribute('aria-label', t('room') + ': ' + t('help_room'));
  $('crumbs').setAttribute('aria-label', t('pg_bc')); $('mini').setAttribute('aria-label', t('map')); $('gameview').setAttribute('aria-label', t('d3'));
  $('flath').textContent = t('pg_games'); $('flatc').textContent = (t('pg_count') || '').replace('{n}', A.games.length).replace('{t}', A.games.length);
  $('flat').setAttribute('aria-label', t('pg_cats_nav'));
  $('main').dataset.dir = dir;
  renderFlat(); renderCrumbs();
  if (A.room) { A.room.setCats(roomCats()); A.room.setGames(roomGames()); A.room.redraw(); }
  if (A.game) { const g = A.game; if (A.engine) A.engine.ensureLang(A.lang).then(() => { if (A.game === g) g.relabel(); }); g.relabel(); }
  drawMinis(); updateChrome(A.level);
  if (!A.gameId) document.title = 'PolyTabletop — ' + t('room');
}

// ---------- flat list (the accessible twin of the room: real links, crawlable, keyboard friendly)
function renderFlat(filter) {
  const f = filter ? fold(filter) : '';
  const parts = A.cats.map((c) => {
    const arr = (A.by[c] || []).filter((g) => !f || g.k.includes(f));
    if (!arr.length) return '';
    const items = arr.slice().sort((a, b) => titleOf(a).localeCompare(titleOf(b), A.lang)).map((g) => `<li><a href="${BASE.pathname}g/${encodeURIComponent(g.id)}.html" data-id="${esc(g.id)}">${esc(titleOf(g))}</a></li>`).join('');
    return `<details${f ? ' open' : ''}><summary><i style="background:${rgbCss(catColor(c))}"></i>${esc(catName(c))} <b>${arr.length}</b></summary><ul>${items}</ul></details>`;
  }).join('');
  $('flat').innerHTML = parts || `<p class="muted">${esc(t('pg_none'))}</p>`;
}
function roomCats() { return A.cats.map((c) => ({ id: c, name: catName(c), n: A.by[c].length })); }
function roomGames() { const o = {}; for (const c of A.cats) o[c] = A.by[c].map((g) => ({ id: g.id, t: titleOf(g), k: g.k })); return o; }

// ---------- URLs / routing
const gameUrl = (id) => BASE.pathname + 'g/' + encodeURIComponent(id) + '.html' + langQ();
const lobbyUrl = (cat, page) => BASE.pathname + (cat ? '?c=' + encodeURIComponent(cat) + (page ? '&p=' + (page + 1) : '') : '') + (cat ? langQ('&') : langQ());
function langQ(sep = '?') { return qs.get('lang') ? sep + 'lang=' + encodeURIComponent(A.lang) : ''; }
function readRoute() {
  const m = location.pathname.match(/\/g\/([^/]+)\.html$/);
  const p = new URLSearchParams(location.search);
  if (m) return { view: 'game', id: decodeURIComponent(m[1]) };
  return { view: 'lobby', cat: p.get('c'), page: Math.max(0, (+p.get('p') || 1) - 1) };
}
function push(url, replace) { try { history[replace ? 'replaceState' : 'pushState'](null, '', url); } catch (e) { /* sandbox */ } }
function say(s) { const l = $('live'); l.textContent = ''; setTimeout(() => { l.textContent = s; }, 30); }

function showView(v) { A.view = v; $('app').dataset.view = v; document.documentElement.dataset.view = v; }
const viewPref = () => {
  const q = qs.get('view'); if (q === 'room' || q === 'list') return q;
  const s = LS.get('ptC_view'); if (s === 'room' || s === 'list') return s;
  const lowPower = (navigator.connection && navigator.connection.saveData) || (navigator.deviceMemory && navigator.deviceMemory <= 1);
  const rm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let ctx2d = true; try { ctx2d = !!document.createElement('canvas').getContext('2d'); } catch (e) { ctx2d = false; }
  return rm || lowPower || !ctx2d ? 'list' : 'room';
};
function setLobbyMode(mode, save) {
  if (save) LS.set('ptC_view', mode);
  $('vroom').setAttribute('aria-pressed', String(mode === 'room')); $('vlist').setAttribute('aria-pressed', String(mode === 'list'));
  showView(mode === 'list' ? 'list' : 'room');
  if (mode === 'room') { ensureRoom(); if (A.room) A.room.resume(); } else if (A.room) A.room.pause();
}
const animOn = () => { const v = LS.get('ptt_anim'); return v === '1' ? true : v === '0' ? false : !matchMedia('(prefers-reduced-motion: reduce)').matches; };

function ensureRoom() {
  if (A.room || !A.cats.length) return A.room;
  try {
    A.room = createRoom($('room'), {
      cats: roomCats(), getDark: () => A.theme === 'dark', getAnim: animOn,
      onTapStack: (c) => goCat(c), onTapGame: (id) => goGame(id, true),
      onHover: (h, x, y) => hover(h, x, y), onChange: (s) => { A.level = s; $('tip').hidden = true; updateChrome(s); },
      onFocus: (txt) => say(txt),
    });
    A.room.setGames(roomGames());
  } catch (e) { console.error(e); A.room = null; setLobbyMode('list', false); }
  return A.room;
}
function hover(h, x, y) {
  const tip = $('tip');
  if (!h) { tip.hidden = true; return; }
  const g = h.kind === 'stack' ? null : A.games.find((q) => q.id === h.id);
  tip.textContent = h.kind === 'stack' ? catName(h.id) + ' (' + A.by[h.id].length + ')' : titleOf(g);
  const r = $('roomview').getBoundingClientRect(); tip.hidden = false;
  tip.style.insetInlineStart = Math.min(r.width - 220, Math.max(8, x - r.left + 14)) + 'px'; tip.style.top = Math.max(8, y - r.top + 18) + 'px';
}
async function goCat(cat) {
  push(lobbyUrl(cat)); setLobbyMode('room', false); const r = ensureRoom(); if (!r) return;
  r.setFilter(''); $('q').value = ''; await r.openCat(cat); say(catName(cat) + ' (' + A.by[cat].length + ')');
}
async function goRoom() {
  push(lobbyUrl(null)); if (A.view === 'game') { await showLobby({ view: 'lobby' }); return; }
  if (A.room) await A.room.leaveCat();
}
async function goGame(id, animate) {
  const g = A.games.find((q) => q.id === id); if (!g) return;
  if (animate && A.room && A.view === 'room') {
    await A.room.openGame(id);
    $('app').classList.add('leaving');
    push(gameUrl(id)); await showGame(id);
    setTimeout(() => $('app').classList.remove('leaving'), animOn() ? 420 : 0);
  } else { push(gameUrl(id)); await showGame(id); }
}
async function showLobby(r) {
  A.token++;
  if (A.game) { A.game.destroy(); A.game = null; A.gameId = null; }
  const pref = viewPref(); document.title = 'PolyTabletop — ' + t('room');
  $('h1').textContent = 'PolyTabletop';
  A.level = { level: 'room' };
  setLobbyMode(pref, false);
  if (pref === 'room' && A.room) {
    A.room.resume();
    if (r.cat && A.by[r.cat]) { const prevLid = r.back && A.room.catOf(r.back) ? r.back : null; if (prevLid) { await A.room.openGame(prevLid, { instant: true }); await A.room.closeLid(); } else await A.room.openCat(r.cat, { page: r.page || 0, quick: true }); }
    else if (A.room.state().level === 'cat') await A.room.leaveCat();
  }
  updateChrome(A.room ? A.room.state() : { level: 'room' }); drawMinis();
}
let engineWatch = false;
/** The engine did not load: message + Retry button (translated, play/engine_retry.js) and a new attempt when the network / the tab comes back. */
async function engineDown(wrap, id) {
  wrap.innerHTML = `<div class="g-wait err" role="alert"><span>${esc(t('err'))}</span><a class="btn" href="${BASE.pathname}">‹ ${esc(t('back_room'))}</a></div>`;
  try {
    const R = await import(new URL('engine_retry.js', PLAY).href);
    R.notice(wrap.firstChild, () => showGame(id), A.lang);
    if (!engineWatch) { engineWatch = true; onRecover(PLAY, async () => { if (A.engine) return true; if (A.view === 'game' && A.gameId === id) await showGame(id); return !!A.engine; }); }
  } catch (e) { /* the message above is all there is */ }
}
async function showGame(id) {
  const g = A.games.find((q) => q.id === id), tok = ++A.token;
  if (!g) { await showLobby({ view: 'lobby' }); return; }
  if (A.room) A.room.pause();
  if (A.game) { A.game.destroy(); A.game = null; }
  A.gameId = id; showView('game'); $('tip').hidden = true;
  const title = titleOf(g); document.title = title + ' — PolyTabletop'; $('h1').textContent = title;
  A.level = { level: 'game', cat: g.cat, id }; updateChrome(A.level); drawMinis();
  const wrap = $('gwrap'); wrap.innerHTML = `<div class="g-wait" role="status">${esc(t('load'))}</div>`;
  let engine;
  try { engine = await loadEngine(PLAY); A.engineErr = false; } catch (e) { console.error(e); A.engineErr = true; if (tok === A.token) engineDown(wrap, id); return; }
  if (tok !== A.token) return;
  A.engine = engine;
  await engine.ensureLang(A.lang); if (tok !== A.token) return;
  const meta = engine.list(A.lang).find((x) => x.id === id) || {};
  const { mountGame } = await import('./game.js'); if (tok !== A.token) return;
  wrap.textContent = '';
  const host = document.createElement('div'); host.className = 'game'; wrap.appendChild(host);
  host.dataset.open = matchMedia('(min-width:1100px)').matches ? '1' : '0';
  A.game = mountGame(host, {
    engine, id, title, hidden: !!meta.hidden, get lang() { return A.lang; }, t, playBase: PLAY, mediaBase: ROOT, isDark: () => A.theme === 'dark', hasTut: !!(A.tut && A.tut.n[id]),
    onNeighbor: (d) => neighbor(d), onBack: () => backToRoom(),
  });
  if (matchMedia('(min-width:1100px)').matches) A.game.openDrawer('rules');
  say(title);
}
function neighbor(d) {
  const g = A.games.find((q) => q.id === A.gameId); if (!g) return;
  const a = A.by[g.cat], i = a.findIndex((q) => q.id === g.id), n = a[(i + d + a.length) % a.length];
  goGame(n.id, false);
}
async function backToRoom() {
  const g = A.games.find((q) => q.id === A.gameId); const cat = g ? g.cat : null;
  push(lobbyUrl(cat, 0));
  if (A.game) { A.game.destroy(); A.game = null; }
  const id = A.gameId; A.gameId = null;
  await showLobby({ view: 'lobby', cat, back: id });
}

// ---------- chrome state: breadcrumbs, HUD, pager, minimap
function renderCrumbs() {
  const l = A.level, items = [`<li><a href="${BASE.pathname}${langQ()}" data-go="room">${esc(t('room'))}</a></li>`];
  if (l.cat) items.push(`<li><a href="${lobbyUrl(l.cat)}" data-go="cat" data-cat="${esc(l.cat)}">${esc(catName(l.cat))}</a></li>`);
  if (l.id) { const g = A.games.find((q) => q.id === l.id); items.push(`<li><span aria-current="page">${esc(g ? titleOf(g) : l.id)}</span></li>`); }
  $('crumbl').innerHTML = items.join('');
}
function updateChrome(s) {
  A.level = s.level === 'game' ? s : { ...s };
  const inCat = s.level === 'cat', game = s.level === 'game';
  $('roomview').dataset.level = inCat ? 'cat' : 'room';
  $('hback').hidden = !(inCat && !game); $('pager').hidden = !(inCat && s.pages > 1);
  $('pl').textContent = inCat ? (s.page + 1) + ' / ' + s.pages : '';
  $('rback').textContent = '‹ ' + t('back_room');
  const g = game ? A.games.find((q) => q.id === s.id) : null; $('rcat').textContent = g ? catName(g.cat) : '';
  renderCrumbs(); $('hint').hidden = inCat; $('vseg0').hidden = game;
  if (inCat && A.view !== 'game') say(catName(s.cat) + ', ' + (s.page + 1) + '/' + s.pages);
  drawMinis();
}
function drawMinis() {
  if (!A.cats.length) return;
  const cats = roomCats(), dark = A.theme === 'dark', st = A.level;
  const portrait = A.room ? A.room.layout().portrait : (innerWidth / innerHeight < 0.95);
  const cur = st.cat ? { cat: st.cat } : null;
  let slot = null; if (st.id && st.cat) { const i = A.by[st.cat].findIndex((q) => q.id === st.id); const L = A.room ? A.room.layout() : null; slot = L ? i % L.per : null; }
  const opt = { dark, portrait, slot, cam: A.view === 'room' && A.room ? A.room.camera() : null };
  for (const id of ['mini', 'rmini']) { const c = $(id); if (c && c.offsetParent !== null) drawMini(c, cats, cur, opt); }
}
function pickMini(e, id) {
  const cv = $(id), r = cv.getBoundingClientRect(), x = (e.clientX - r.left) * (cv.width / r.width), y = (e.clientY - r.top) * (cv.height / r.height);
  const portrait = A.room ? A.room.layout().portrait : (innerWidth / innerHeight < 0.95);
  const c = miniPick(cv, roomCats(), portrait, x, y); if (c) goCat(c);
}

// ---------- search
let sel = -1, sres = [];
function search(qv) {
  const f = fold(qv.trim()); if (A.room && A.room.state().level === 'cat') A.room.setFilter(f);
  renderFlat(f);
  const ul = $('sugg');
  if (!f) { ul.hidden = true; $('q').setAttribute('aria-expanded', 'false'); sres = []; return; }
  sres = A.games.filter((g) => g.k.includes(f)).sort((a, b) => (fold(titleOf(a)).startsWith(f) ? 0 : 1) - (fold(titleOf(b)).startsWith(f) ? 0 : 1)).slice(0, 8);
  sel = sres.length ? 0 : -1;
  ul.innerHTML = sres.length ? sres.map((g, i) => `<li role="option" id="sg${i}" aria-selected="${i === sel}"><a href="${gameUrl(g.id)}" data-id="${esc(g.id)}"><i style="background:${rgbCss(catColor(g.cat))}"></i>${esc(titleOf(g))}<small>${esc(catName(g.cat))}</small></a></li>`).join('') : `<li class="none">${esc(t('pg_none'))}</li>`;
  ul.hidden = false; $('q').setAttribute('aria-expanded', 'true');
}
function moveSel(d) { if (!sres.length) return; sel = (sel + d + sres.length) % sres.length; sres.forEach((_, i) => $('sg' + i).setAttribute('aria-selected', String(i === sel))); $('q').setAttribute('aria-activedescendant', 'sg' + sel); }
function closeSugg() { $('sugg').hidden = true; $('q').setAttribute('aria-expanded', 'false'); }

// ---------- theme
function setTheme(th, save) { A.theme = th; document.documentElement.dataset.theme = th; if (save) LS.set('ptC_theme', th); const m = document.querySelector('meta[name=theme-color]'); if (m) m.content = th === 'dark' ? '#1a110a' : '#f1e6d0'; if (A.room) A.room.redraw(); if (A.game) A.game.redraw(); drawMinis(); }

// ---------- events
function wire() {
  document.addEventListener('click', (e) => {
    const a = e.target.closest('a[href]'); if (!a || e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    if (a.dataset.id) { e.preventDefault(); closeSugg(); goGame(a.dataset.id, A.view === 'room' && !!A.room && false); return; }
    const go = a.dataset.go; if (go === 'room') { e.preventDefault(); goRoom(); } else if (go === 'cat') { e.preventDefault(); goCat(a.dataset.cat); }
    else if (a.id === 'brand') { e.preventDefault(); goRoom(); }
  });
  window.addEventListener('popstate', () => handle(readRoute(), true));
  $('lang').onchange = async (e) => { const l = e.target.value; await loadLang(l); LS.set('ptt_lang', l); if (qs.get('lang')) { qs.set('lang', l); try { history.replaceState(null, '', location.pathname + '?' + qs.toString()); } catch (x) { /* ignore */ } } applyStrings(); if (A.view === 'game' && A.game) { /* strings relabelled in applyStrings */ } };
  $('theme').onclick = () => setTheme(A.theme === 'dark' ? 'light' : 'dark', true);
  $('vroom').onclick = () => { setLobbyMode('room', true); updateChrome(A.room ? A.room.state() : { level: 'room' }); };
  $('vlist').onclick = () => { setLobbyMode('list', true); };
  $('hback').onclick = () => goRoom(); $('rback').onclick = () => backToRoom();
  $('rback').addEventListener('click', () => {}, { once: false });
  $('pp').onclick = () => { if (A.room) { A.room.setPage(A.room.state().page - 1); } }; $('pn').onclick = () => { if (A.room) { A.room.setPage(A.room.state().page + 1); } };
  $('zin').onclick = () => A.room && A.room.zoom(0.8); $('zout').onclick = () => A.room && A.room.zoom(1.25); $('zrs').onclick = () => A.room && A.room.resetView();
  $('mini').onclick = (e) => pickMini(e, 'mini'); $('rmini').onclick = (e) => { const cv = $('rmini'); const r = cv.getBoundingClientRect(); const portrait = innerWidth / innerHeight < 0.95; const c = miniPick(cv, roomCats(), portrait, (e.clientX - r.left) * (cv.width / r.width), (e.clientY - r.top) * (cv.height / r.height)); if (c) { push(lobbyUrl(c)); if (A.game) { A.game.destroy(); A.game = null; } A.gameId = null; showLobby({ view: 'lobby', cat: c, page: 0 }); } };
  let st = 0; $('q').addEventListener('input', () => { clearTimeout(st); st = setTimeout(() => search($('q').value), 70); });
  $('q').addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown') { moveSel(1); e.preventDefault(); } else if (e.key === 'ArrowUp') { moveSel(-1); e.preventDefault(); }
    else if (e.key === 'Enter') { e.preventDefault(); const g = sres[sel]; if (g) { closeSugg(); $('q').blur(); goGame(g.id, A.view === 'room' && !!A.room); } }
    else if (e.key === 'Escape') { if (!$('sugg').hidden) closeSugg(); else { $('q').value = ''; search(''); } }
  });
  $('sform').addEventListener('submit', (e) => e.preventDefault());
  document.addEventListener('pointerdown', (e) => { if (!e.target.closest('#sform')) closeSugg(); });
  document.addEventListener('keydown', (e) => {
    const tag = (e.target && e.target.tagName) || ''; if (/^(INPUT|SELECT|TEXTAREA)$/.test(tag) || e.altKey || e.ctrlKey || e.metaKey) return;
    if (e.key === '/') { e.preventDefault(); $('q').focus(); }
    else if ((e.key === 'l' || e.key === 'L') && A.view !== 'game') { setLobbyMode(A.view === 'list' ? 'room' : 'list', true); }
    else if (e.key === 'Escape' && A.view === 'room' && A.room && e.target.id !== 'room') { if (A.room.state().level === 'cat') goRoom(); }
  });
  $('room').addEventListener('keydown', (e) => { if (e.key === 'Escape' || e.key === 'Backspace') { if (A.room.state().level === 'cat') { e.preventDefault(); goRoom(); } } });
  new ResizeObserver(() => drawMinis()).observe(document.documentElement);
}

async function handle(r, pop) {
  if (r.view === 'game') {
    if (!A.view || A.view !== 'game') { /* arrived from the lobby */ }
    await showGame(r.id);
  } else {
    setTheme(A.theme, false);
    await showLobby(pop && A.view === 'game' ? { ...r, back: A.gameId } : r);
  }
}

async function main() {
  build();
  setTheme(LS.get('ptC_theme') === 'light' ? 'light' : 'dark', false);   // the lamp-lit room is designed dark; light is an explicit choice
  await loadData(); await loadLang(pickLang()); wire(); applyStrings();
  try { if ('serviceWorker' in navigator && location.protocol.startsWith('http')) navigator.serviceWorker.register(new URL('sw.js', ROOT).href).catch(() => {}); } catch (e) { /* ignore */ }
  window.__ptc = A;
  await handle(readRoute(), false);
  document.documentElement.dataset.ready = '1';
}
main().catch((e) => { console.error(e); const m = document.createElement('p'); m.textContent = String(e && e.message || e); m.style.cssText = 'padding:1rem'; document.body.appendChild(m); });
