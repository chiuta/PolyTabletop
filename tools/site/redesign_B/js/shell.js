// Shared shell: top bar with the search pill, language sheet, theme, shortcut help, live region, service worker, edge-swipe back.
import { $, el, icon, LS, esc, debounce, fold } from './util.js';
import { t, lang, onLang, langs, native, setLang, BASE, ROOT, titleOf, loadTitles } from './i18n.js';
import { D, search, matchFilters, originName, catLabel, invalidate } from './data.js';

export const gameUrl = (id) => BASE + 'g/' + id + '.html';
export const homeUrl = () => BASE;
export const recent = () => { try { const a = JSON.parse(LS.get('ptb_recent') || '[]'); return Array.isArray(a) ? a.filter((x) => D.byId.has(x)).slice(0, 8) : []; } catch (e) { return []; } };
export const pushRecent = (id) => LS.set('ptb_recent', JSON.stringify([id, ...recent().filter((x) => x !== id)].slice(0, 8)));
export function announce(s) { const l = $('live'); if (!l) return; l.textContent = ''; setTimeout(() => { l.textContent = s; }, 30); }
export function toast(s) { const n = el('div', { class: 'toast2 glass', role: 'status' }, s); document.body.append(n); setTimeout(() => n.remove(), 2600); }

// ---------- theme
export function applyTheme(m) { if (m === 'light' || m === 'dark') document.documentElement.dataset.theme = m; else delete document.documentElement.dataset.theme; }
export const isDark = () => document.documentElement.dataset.theme ? document.documentElement.dataset.theme === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
const themeChange = [];
export const onTheme = (f) => themeChange.push(f);
function toggleTheme() { const m = isDark() ? 'light' : 'dark'; LS.set('pt-theme', m); applyTheme(m); for (const f of themeChange) f(); }
export function initTheme() { const m = LS.get('pt-theme'); applyTheme(m === 'dark' || m === 'light' ? m : ''); matchMedia('(prefers-color-scheme: dark)').addEventListener?.('change', () => themeChange.forEach((f) => f())); }

// ---------- top bar
export function buildBar(kind, title) {
  const back = kind === 'game'
    ? el('a', { class: 'ibtn glass', id: 'back', href: homeUrl() }, icon('back'))
    : el('a', { class: 'brand', href: homeUrl(), 'aria-label': 'PolyTabletop' }, el('span', { class: 'logo', 'aria-hidden': 'true' }, '◆'), el('span', { class: 'bname' }, 'PolyTabletop'));
  const pill = el('button', { class: 'pill glass', id: 'sbtn', type: 'button', 'aria-haspopup': 'dialog', 'aria-keyshortcuts': 'Control+K Meta+K /' }, icon('search'), el('span', { id: 'sph' }), el('kbd', { 'aria-hidden': 'true' }, /Mac|iPhone|iPad/.test(navigator.platform || '') ? '⌘K' : 'Ctrl K'));
  const lb = el('button', { class: 'ibtn glass', id: 'lbtn', type: 'button', 'aria-haspopup': 'dialog' }, icon('globe'), el('b', { id: 'lcode' }));
  const tb = el('button', { class: 'ibtn glass', id: 'tbtn', type: 'button' }, icon('theme'));
  const kb = el('button', { class: 'ibtn glass hide-s', id: 'kbtn', type: 'button', 'aria-haspopup': 'dialog' }, icon('keys'));
  const h = el('header', { class: 'bar glass' }, back, kind === 'game' ? el('h1', { id: 'gtitle', class: 'gt' }, title || '') : null, pill, lb, tb, kb);
  document.body.prepend(h);
  document.body.append(el('div', { id: 'live', class: 'sr', 'aria-live': 'polite', role: 'status' }));
  pill.onclick = () => openPalette();
  lb.onclick = () => openLangs();
  tb.onclick = toggleTheme;
  kb.onclick = () => openKeys();
  const txt = () => { $('sph').textContent = t('search'); $('lcode').textContent = lang.toUpperCase(); lb.setAttribute('aria-label', t('lang_label')); tb.setAttribute('aria-label', t('theme')); kb.setAttribute('aria-label', t('keys')); if ($('back')) $('back').setAttribute('aria-label', t('back')); pill.setAttribute('aria-label', t('search')); };
  txt(); onLang(txt);
}

// ---------- dialogs (shared focus handling)
let lastFocus = null, openDlg = null;
function showDlg(d) { lastFocus = document.activeElement; d.hidden = false; openDlg = d; document.body.classList.add('modal'); }
export function closeDlg() { if (!openDlg) return; openDlg.hidden = true; openDlg = null; document.body.classList.remove('modal'); lastFocus && lastFocus.focus && lastFocus.focus(); }
function trap(d) { d.addEventListener('keydown', (e) => { if (e.key === 'Tab') { const f = [...d.querySelectorAll('button:not([hidden]),input,a[href],[tabindex="0"]')].filter((x) => x.offsetParent !== null); if (!f.length) return; const a = f[0], z = f[f.length - 1]; if (e.shiftKey && document.activeElement === a) { z.focus(); e.preventDefault(); } else if (!e.shiftKey && document.activeElement === z) { a.focus(); e.preventDefault(); } } else if (e.key === 'Escape') { e.stopPropagation(); closeDlg(); } }); }

// ---------- language sheet (all 27, native names, RTL-aware)
let langDlg = null;
export function openLangs() {
  if (!langDlg) {
    langDlg = el('div', { class: 'dlg', id: 'ldlg', role: 'dialog', 'aria-modal': 'true', hidden: true }, el('div', { class: 'dbox glass' }, el('div', { class: 'dhead' }, el('h2', { id: 'lh' }), el('button', { class: 'ibtn', type: 'button', id: 'lclose' }, icon('close'))), el('div', { class: 'lgrid', id: 'lgrid' })));
    document.body.append(langDlg); trap(langDlg);
    langDlg.addEventListener('click', (e) => { if (e.target === langDlg) closeDlg(); });
    $('lclose').onclick = closeDlg;
  }
  $('lh').textContent = t('lang_label'); $('lclose').setAttribute('aria-label', t('close'));
  const g = $('lgrid'); g.textContent = '';
  for (const l of langs()) {
    const b = el('button', { type: 'button', class: 'lopt' + (l === lang ? ' on' : ''), lang: l, dir: l === 'yi' ? 'rtl' : 'ltr', 'aria-pressed': String(l === lang) }, el('b', {}, native(l)), el('small', {}, l.toUpperCase()));
    b.onclick = async () => { await setLang(l); invalidate(); await loadTitles(); closeDlg(); };
    g.append(b);
  }
  showDlg(langDlg); g.querySelector('.on')?.focus();
}

// ---------- keyboard help
let keyDlg = null;
export function openKeys() {
  if (!keyDlg) { keyDlg = el('div', { class: 'dlg', role: 'dialog', 'aria-modal': 'true', hidden: true }, el('div', { class: 'dbox glass' }, el('div', { class: 'dhead' }, el('h2', { id: 'kh' }), el('button', { class: 'ibtn', type: 'button', id: 'kclose' }, icon('close'))), el('dl', { class: 'kl', id: 'kl' }))); document.body.append(keyDlg); trap(keyDlg); keyDlg.addEventListener('click', (e) => { if (e.target === keyDlg) closeDlg(); }); $('kclose').onclick = closeDlg; }
  $('kh').textContent = t('keys'); $('kclose').setAttribute('aria-label', t('close'));
  const rows = [['Ctrl/⌘ K  /', t('search')], ['V', t('d3') + ' / ' + t('d2')], ['R', t('rules')], ['N', t('restart')], ['M', t('ph')], ['T  0', t('t3') + ' / ' + t('r3')], ['L', t('lang_label')], ['D', t('theme')], ['J  K', t('swipe')], ['?', t('keys')]];
  const kl = $('kl'); kl.textContent = '';
  for (const [k, d] of rows) kl.append(el('dt', {}, ...k.split('  ').map((x) => el('kbd', {}, x))), el('dd', {}, d));
  kl.append(el('dd', { class: 'k3' }, t('k3')));
  showDlg(keyDlg); $('kclose').focus();
}

// ---------- command palette
let pal = null, st = { q: '', f: {}, res: [], act: 0, shown: 0 };
const PAGE = 30;
function preview(g) { const i = el('img', { src: ROOT + 'jocuri/img/' + g.id + '/s0.svg', alt: '', loading: 'lazy', width: 56, height: 56, decoding: 'async' }); i.addEventListener('error', () => { i.style.visibility = 'hidden'; }); return i; }
export function gameCard(g, id, role = 'option') {
  const li = el('li', { class: 'rc', role, id, 'data-cat': g.cat, 'aria-selected': 'false' },
    el('a', { href: gameUrl(g.id), class: 'rca', tabindex: '-1' },
      el('span', { class: 'rpv' }, preview(g)),
      el('span', { class: 'rtx' }, el('b', {}, titleOf(g)), el('small', {}, catLabel(g.cat) + (originName(g) ? ' · ' + originName(g) : '') + (g.rank ? ' · #' + g.rank : '')))));
  return li;
}
function buildPalette() {
  pal = el('div', { id: 'pal', class: 'dlg pal', role: 'dialog', 'aria-modal': 'true', hidden: true },
    el('div', { class: 'dbox glass' },
      el('div', { class: 'pin' }, icon('search'), el('div', { id: 'pfil', class: 'pfil' }),
        el('input', { id: 'pq', type: 'search', role: 'combobox', 'aria-expanded': 'true', 'aria-controls': 'plist', 'aria-autocomplete': 'list', autocomplete: 'off', autocapitalize: 'off', spellcheck: 'false', enterkeyhint: 'go' }),
        el('button', { class: 'ibtn', type: 'button', id: 'pclose' }, icon('close'))),
      el('div', { id: 'pchips', class: 'chips pc' }),
      el('ul', { id: 'plist', class: 'plist', role: 'listbox' }),
      el('p', { id: 'pnone', class: 'dim', hidden: true })));
  document.body.append(pal); trap(pal);
  pal.addEventListener('click', (e) => { if (e.target === pal) closeDlg(); });
  $('pclose').onclick = closeDlg;
  $('pq').addEventListener('input', debounce(() => run($('pq').value), 70));
  $('pq').addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown') { move(1); e.preventDefault(); }
    else if (e.key === 'ArrowUp') { move(-1); e.preventDefault(); }
    else if (e.key === 'PageDown') { move(5); e.preventDefault(); }
    else if (e.key === 'PageUp') { move(-5); e.preventDefault(); }
    else if (e.key === 'Enter') { const a = $('plist').querySelector('[aria-selected=true] a'); if (a) { a.click(); } e.preventDefault(); }
    else if (e.key === 'Backspace' && !$('pq').value && (st.f.cat || st.f.oi != null)) { st.f = {}; run(''); }
  });
  $('plist').addEventListener('scroll', () => { const l = $('plist'); if (l.scrollTop + l.clientHeight > l.scrollHeight - 200 && st.shown < st.res.length) more(); }, { passive: true });
  onLang(() => { if (!pal.hidden) { setTexts(); run($('pq').value); } });
}
const setTexts = () => { $('pq').placeholder = t('search'); $('pq').setAttribute('aria-label', t('search')); $('pclose').setAttribute('aria-label', t('close')); };
function move(d) {
  const items = [...$('plist').querySelectorAll('[role=option]')]; if (!items.length) return;
  st.act = Math.max(0, Math.min(items.length - 1, st.act + d));
  items.forEach((n, i) => n.setAttribute('aria-selected', String(i === st.act)));
  const n = items[st.act]; $('pq').setAttribute('aria-activedescendant', n.id); n.scrollIntoView({ block: 'nearest' });
  if (st.act > items.length - 6) more();
}
function more() { const l = $('plist'); const from = l.querySelectorAll('[role=option]').length; st.res.slice(from, from + PAGE).forEach((g, i) => l.append(gameCard(g, 'po' + (from + i)))); }
function filterChips() {
  const b = $('pfil'); b.textContent = '';
  if (st.f.cat) b.append(el('button', { type: 'button', class: 'chip on', 'data-cat': st.f.cat, onclick: () => { st.f = {}; run($('pq').value); } }, catLabel(st.f.cat), ' ✕'));
  if (st.f.oi != null) b.append(el('button', { type: 'button', class: 'chip on', onclick: () => { st.f = {}; run($('pq').value); } }, originName({ oi: st.f.oi }), ' ✕'));
}
async function run(q) {
  st.q = q; const my = ++run.n;
  const sug = $('pchips'); sug.textContent = '';
  filterChips();
  const hasF = st.f.cat || st.f.oi != null;
  if (!q.trim() && !hasF) {
    for (const c of D.cats) sug.append(el('button', { type: 'button', class: 'chip', 'data-cat': c, onclick: () => { st.f = { cat: c }; $('pq').value = ''; run(''); $('pq').focus(); } }, catLabel(c)));
    sug.append(el('button', { type: 'button', class: 'chip rnd', id: 'prnd', onclick: () => { const g = D.games[Math.floor(Math.random() * D.games.length)]; location.href = gameUrl(g.id); } }, icon('dice'), t('random')));
    const r = recent().map((id) => D.byId.get(id));
    st.res = r; $('plist').textContent = ''; $('pnone').hidden = true;
    if (r.length) { const h = el('li', { class: 'rh', role: 'presentation' }, t('recent')); $('plist').append(h); r.forEach((g, i) => $('plist').append(gameCard(g, 'po' + i))); }
    st.act = r.length ? 0 : -1;
    if (r.length) { $('plist').querySelector('[role=option]').setAttribute('aria-selected', 'true'); $('pq').setAttribute('aria-activedescendant', 'po0'); }
    return;
  }
  if (q.trim() && !hasF) for (const m of matchFilters(q)) sug.append(el('button', { type: 'button', class: 'chip', 'data-cat': m.kind === 'cat' ? m.v : null, onclick: () => { st.f = m.kind === 'cat' ? { cat: m.v } : { oi: m.v }; $('pq').value = ''; run(''); $('pq').focus(); } }, (m.kind === 'cat' ? '▦ ' : '⚑ ') + m.label));
  const res = await search(q, st.f);
  if (my !== run.n) return;
  st.res = res; const l = $('plist'); l.textContent = '';
  res.slice(0, PAGE).forEach((g, i) => l.append(gameCard(g, 'po' + i)));
  $('pnone').hidden = res.length > 0; $('pnone').textContent = t('none');
  st.act = res.length ? 0 : -1;
  if (res.length) { l.children[0].setAttribute('aria-selected', 'true'); $('pq').setAttribute('aria-activedescendant', 'po0'); }
  announce(res.length + ' ' + t('cnt'));
}
run.n = 0;
export async function openPalette(init = '') {
  if (!pal) buildPalette();
  setTexts(); showDlg(pal); st.f = {};
  const q = $('pq'); q.value = init; q.focus(); await loadTitles(); invalidate(); run(q.value);   // q.value: the user may already be typing
}

// ---------- global keys
export function globalKeys(extra) {
  document.addEventListener('keydown', (e) => {
    const tag = (e.target.tagName || '').toLowerCase();
    const typing = tag === 'input' || tag === 'textarea' || tag === 'select' || e.target.isContentEditable;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); openPalette(); return; }
    if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || typing || openDlg) return;
    const k = e.key;
    if (k === '/') { e.preventDefault(); openPalette(); }
    else if (k === '?') openKeys();
    else if (k === 'l' || k === 'L') openLangs();
    else if (k === 'd' || k === 'D') toggleTheme();
    else if (extra && extra(e)) e.preventDefault();
  });
}

// ---------- edge swipe = back (touch, from the leading edge)
export function edgeBack(go) {
  let s = null;
  const rtl = () => document.documentElement.dir === 'rtl';
  addEventListener('touchstart', (e) => { const p = e.touches[0]; const edge = rtl() ? innerWidth - p.clientX : p.clientX; s = e.touches.length === 1 && edge < 22 ? { x: p.clientX, y: p.clientY } : null; }, { passive: true });
  addEventListener('touchend', (e) => { if (!s) return; const p = e.changedTouches[0]; const dx = (p.clientX - s.x) * (rtl() ? -1 : 1), dy = Math.abs(p.clientY - s.y); s = null; if (dx > 80 && dx > dy * 1.6) go(); }, { passive: true });
}

// ---------- PWA: the site's service worker (scope = whole site) + manifest link are in the page head
export function registerSW() { if ('serviceWorker' in navigator && location.protocol.startsWith('http')) addEventListener('load', () => navigator.serviceWorker.register(ROOT + 'sw.js').catch(() => {})); }
