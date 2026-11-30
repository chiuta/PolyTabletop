// Game page: runs the real wasm engine inline, 2D or 3D, AI opponent, rules + ELI5/ELI10 drawer, hot-seat curtain for hidden information.
import { $, el, icon, LS, esc, reduced } from './util.js';
import { t, tf, lang, onLang, titleOf, loadTitles, ROOT } from './i18n.js';
import { D, catLabel, originName } from './data.js';
import { buildBar, onTheme, isDark, announce, globalKeys, edgeBack, pushRecent, gameUrl, homeUrl } from './shell.js';
import * as eng from './engine.js';
import { makeStage } from './stage.js';
import * as tut from './tutorial.js';

let G = null, gm = null, E = null, M = null, busy = false, stage = null, v3 = LS.get('ptt_3d') === '1', cur = null, tab = LS.get('ptb_tab') || 'rules', curtained = false;
let mode = +(LS.get('ptb_mode') || 0), level = +(LS.get('ptb_level') || 1);
if (![0, 1, 2].includes(mode)) mode = 0; if (![0, 1, 2, 3].includes(level)) level = 1;
const pref = (k, d) => { const v = LS.get(k); return v === '1' ? true : v === '0' ? false : d; };
let animOn = pref('ptt_anim', !reduced()), hcOn = pref('ptt_hc', matchMedia('(prefers-contrast: more)').matches);

export async function initGame(id) {
  gm = D.byId.get(id);
  document.body.classList.add('game');
  buildBar('game', '');
  edgeBack(() => { if (history.length > 1 && document.referrer.startsWith(location.origin)) history.back(); else location.href = homeUrl(); });
  if (!gm) { document.body.append(el('main', { class: 'nf' }, el('h1', {}, '404'), el('a', { class: 'big', href: homeUrl() }, t('back')))); return; }
  document.body.dataset.cat = gm.cat;
  await loadTitles();
  build();
  pushRecent(id);
  globalKeys(keys);
  texts(); onLang(async () => { await loadTitles(); texts(); loadRules(); if (!$('drawer').dataset.t || tab === 'eli5' || tab === 'eli10') showTab(tab); if (M) refresh(true); });
  onTheme(() => stage && stage.paint());
  matchMedia('(prefers-reduced-motion: reduce)').addEventListener?.('change', () => {});
  const q = new URLSearchParams(location.search).get('v'); if (q === '3') v3 = true; else if (q === '2') v3 = false;
  await bootEngine(id);
}
/** Starts the engine and the game; on failure a message with a Retry button (and a retry when the network / the tab comes back) instead of a dead end. */
async function bootEngine(id) {
  document.body.dataset.engine = 'loading';
  try { E = await eng.load(); } catch (e) { console.error(e); fail(id); return; }
  document.querySelectorAll('.pt-eng-down').forEach((n) => n.remove());
  await E.ensureLang(lang);
  const info = E.games(lang).find((g) => g.id === id); G = info || { id, title: titleOf(gm), cat: gm.cat, hidden: false };
  setV3(v3 && E.can3(), true);
  start();
  loadRules();
  document.body.dataset.engine = 'ready';
}
let watching = false;
async function fail(id) {
  $('status').textContent = t('err'); $('status').append(' ', el('a', { href: ROOT + 'jocuri/' + gm.id + '.html' }, '→')); document.body.dataset.engine = 'error';
  try {
    const R = await import(ROOT + 'play/engine_retry.js');
    if (!document.querySelector('.pt-eng-down')) R.notice($('status').parentNode, () => bootEngine(id), lang);
    if (!watching) { watching = true; eng.onRecover(async () => { if (document.body.dataset.engine === 'ready') return true; await bootEngine(id); return document.body.dataset.engine === 'ready'; }); }
  } catch (e) { /* the status line above is all there is */ }
}

function seg(id, ic, label, on) { return el('button', { type: 'button', id, class: 'dk', 'aria-label': label }, icon(ic), el('span', { class: 'lb' })); }
function build() {
  const cv = el('canvas', { id: 'cv', role: 'application', tabindex: '0', 'aria-describedby': 'kbdhint' });
  const cv3 = el('canvas', { id: 'cv3', role: 'application', tabindex: '0', hidden: true, 'aria-describedby': 'kbdhint3' });
  const curtain = el('div', { id: 'curtain', class: 'curtain', hidden: true }, el('p', { id: 'ctext' }), el('button', { type: 'button', class: 'big', id: 'cshow' }));
  const host = el('div', { class: 'stage', id: 'stage' }, cv, cv3, curtain);
  const dock = el('div', { class: 'dock glass', role: 'toolbar', id: 'dock' },
    el('button', { type: 'button', id: 'v3tgl', class: 'dk', 'aria-pressed': 'false' }, icon('cube'), el('span', { class: 'lb' })),
    el('button', { type: 'button', id: 'v3reset', class: 'dk', hidden: true }, icon('reset'), el('span', { class: 'lb' })),
    el('button', { type: 'button', id: 'v3top', class: 'dk', hidden: true }, icon('top'), el('span', { class: 'lb' })),
    el('button', { type: 'button', id: 'rbtn', class: 'dk', 'aria-expanded': 'false', 'aria-controls': 'drawer' }, icon('book'), el('span', { class: 'lb' })),
    el('button', { type: 'button', id: 'again', class: 'dk' }, icon('again'), el('span', { class: 'lb' })));
  const status = el('div', { id: 'status', class: 'status glass', role: 'status' });
  const main = el('main', { class: 'gmain' }, host, status, dock, el('span', { id: 'kbdhint', class: 'sr' }), el('span', { id: 'kbdhint3', class: 'sr' }));
  const tabs = ['rules', 'eli5', 'eli10', 'play', 'set'].map((k) => el('button', { type: 'button', role: 'tab', id: 'tab_' + k, 'data-t': k, 'aria-selected': 'false', 'aria-controls': 'pn_' + k }));
  const drawer = el('aside', { id: 'drawer', class: 'drawer glass', 'data-open': '0', 'aria-label': 'drawer' },
    el('button', { type: 'button', class: 'grab', id: 'grab' }),
    el('div', { class: 'tabs', role: 'tablist', id: 'tabs' }, ...tabs),
    el('div', { class: 'pnl', id: 'pn_rules', role: 'tabpanel', tabindex: '0' }, el('pre', { id: 'rules' })),
    el('div', { class: 'pnl', id: 'pn_eli5', role: 'tabpanel', tabindex: '0', hidden: true }),
    el('div', { class: 'pnl', id: 'pn_eli10', role: 'tabpanel', tabindex: '0', hidden: true }),
    el('div', { class: 'pnl', id: 'pn_play', role: 'tabpanel', hidden: true },
      el('div', { id: 'choose', class: 'choose', hidden: true }), el('div', { id: 'moves', class: 'mvs' }),
      el('div', { class: 'row' }, el('input', { id: 'mv', list: 'mvl', autocomplete: 'off', autocapitalize: 'off', spellcheck: 'false', enterkeyhint: 'go' }), el('datalist', { id: 'mvl' }), el('button', { type: 'button', id: 'go', class: 'btn' })),
      el('details', {}, el('summary', { id: 'btxt' }), el('pre', { id: 'board' })), el('div', { id: 'log', class: 'log' })),
    el('div', { class: 'pnl', id: 'pn_set', role: 'tabpanel', hidden: true },
      el('label', { class: 'f' }, el('span', { id: 'l_mode' }), el('select', { id: 'mode' })), el('label', { class: 'f' }, el('span', { id: 'l_level' }), el('select', { id: 'level' })),
      el('label', { class: 'f ck' }, el('input', { type: 'checkbox', id: 'o_anim' }), el('span', { id: 'l_anim' })), el('label', { class: 'f ck' }, el('input', { type: 'checkbox', id: 'o_hc' }), el('span', { id: 'l_hc' })),
      el('a', { id: 'oldp', class: 'btn', href: ROOT + 'play/?g=' + gm.id }, '↗ play/')));
  const app = el('div', { class: 'gapp' }, main, drawer);
  document.body.append(app);
  stage = makeStage(host, cv, cv3, {
    getGame: () => M, curtained: () => curtained, getDark: isDark, getAnim: () => animOn, getHc: () => hcOn, busy: () => busy || curtained, title: () => titleOf(gm),
    label2: () => t('cvl') + (curtained ? '' : ': ' + (M ? M.render().split('\n')[0] : '')), label3: () => t('c3') + (curtained ? '' : ': ' + (M ? M.render().split('\n')[0] : '')),
    onFocus: (s) => announce(s), onResult: (r, h) => result(r, h), onClear: () => { $('choose').hidden = true; },
    onReset: () => announce(t('r3')), onFail: () => fail(),
  });
  // controls
  $('v3tgl').onclick = () => setV3(!v3);
  $('v3reset').onclick = () => stage.reset3(); $('v3top').onclick = () => stage.top3();
  $('again').onclick = () => start();
  $('rbtn').onclick = () => toggleDrawer();
  $('grab').onclick = () => toggleDrawer();
  $('tabs').onclick = (e) => { const b = e.target.closest('[role=tab]'); if (b) showTab(b.dataset.t); };
  $('tabs').onkeydown = (e) => { const ts = [...$('tabs').children]; const i = ts.indexOf(document.activeElement); if (i < 0) return; const rtl = document.documentElement.dir === 'rtl'; let n = -1; if (e.key === (rtl ? 'ArrowLeft' : 'ArrowRight')) n = (i + 1) % ts.length; else if (e.key === (rtl ? 'ArrowRight' : 'ArrowLeft')) n = (i + ts.length - 1) % ts.length; if (n >= 0) { ts[n].focus(); showTab(ts[n].dataset.t); e.preventDefault(); } };
  $('mode').onchange = () => { mode = +$('mode').value; LS.set('ptb_mode', mode); start(); };
  $('level').onchange = () => { level = +$('level').value; LS.set('ptb_level', level); start(); };
  $('o_anim').checked = animOn; $('o_hc').checked = hcOn; document.body.classList.toggle('hc', hcOn);
  $('o_anim').onchange = (e) => { animOn = e.target.checked; LS.set('ptt_anim', animOn ? '1' : '0'); };
  $('o_hc').onchange = (e) => { hcOn = e.target.checked; LS.set('ptt_hc', hcOn ? '1' : '0'); document.body.classList.toggle('hc', hcOn); stage.paint(); };
  $('moves').onclick = (e) => { const b = e.target.closest('button'); if (b) doMove(b.dataset.m); };
  $('choose').onclick = (e) => { const b = e.target.closest('button'); if (b) { M.reset(); $('choose').hidden = true; doMove(b.dataset.m); } };
  $('go').onclick = () => doMove($('mv').value); $('mv').onkeydown = (e) => { if (e.key === 'Enter') doMove($('mv').value); };
  $('cshow').onclick = () => { curtained = false; $('curtain').hidden = true; M && M.showMover(); stage.paint(); refreshLists(); stage.focus(); };
  // bottom sheet drag (phone)
  let y0 = null, dy = 0; const dr = $('drawer');
  dr.addEventListener('touchstart', (e) => { if (e.target.closest('.pnl') && e.target.closest('.pnl').scrollTop > 0) { y0 = null; return; } y0 = e.touches[0].clientY; dy = 0; }, { passive: true });
  dr.addEventListener('touchmove', (e) => { if (y0 != null) dy = e.touches[0].clientY - y0; }, { passive: true });
  dr.addEventListener('touchend', () => { if (y0 != null && matchMedia('(max-width: 699px)').matches) { if (dy > 70) setDrawer(false); else if (dy < -70) setDrawer(true); } y0 = null; dy = 0; }, { passive: true });
  matchMedia('(min-width: 1100px)').matches && setDrawer(true, true);
  showTab(['rules', 'eli5', 'eli10', 'play', 'set'].includes(tab) ? tab : 'rules');
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && $('drawer').dataset.open === '1' && !matchMedia('(min-width: 1100px)').matches && !document.body.classList.contains('modal')) setDrawer(false); });
}
function setDrawer(on, quiet) { $('drawer').dataset.open = on ? '1' : '0'; $('rbtn').setAttribute('aria-expanded', String(on)); document.body.classList.toggle('dopen', on); if (!quiet) setTimeout(() => stage && stage.paint(), 260); }
function toggleDrawer() { setDrawer($('drawer').dataset.open !== '1'); }
function showTab(k) {
  tab = k; LS.set('ptb_tab', k); $('drawer').dataset.t = k;
  for (const b of $('tabs').children) { const on = b.dataset.t === k; b.setAttribute('aria-selected', String(on)); b.tabIndex = on ? 0 : -1; $('pn_' + b.dataset.t).hidden = !on; }
  if (k === 'eli5' || k === 'eli10') tut.render($('pn_' + k), gm.id, k);
}
function texts() {
  document.title = titleOf(gm) + ' · PolyTabletop';
  $('gtitle').textContent = titleOf(gm);
  $('back').href = homeUrl() + (document.body.dataset.cat ? '' : '');
  const L = { v3tgl: t(v3 ? 'd2' : 'd3'), v3reset: t('r3'), v3top: t('t3'), rbtn: t('rules'), again: t('restart') };
  for (const k in L) { const b = $(k); b.setAttribute('aria-label', L[k]); b.querySelector('.lb').textContent = L[k]; b.title = L[k]; }
  const TT = { rules: t('rules'), eli5: t('eli5'), eli10: t('eli10'), play: t('ph').replace(/[….]+$/, ''), set: t('mode') + ' · ' + t('level') };
  for (const b of $('tabs').children) b.textContent = TT[b.dataset.t];
  $('l_mode').textContent = t('mode'); $('l_level').textContent = t('level'); $('l_anim').textContent = t('anim'); $('l_hc').textContent = t('hc'); $('go').textContent = t('go'); $('mv').placeholder = t('ph'); $('btxt').textContent = t('txt');
  $('mode').innerHTML = [0, 1, 2].map((i) => `<option value="${i}"${i === mode ? ' selected' : ''}>${esc(t('m' + i))}</option>`).join('');
  $('level').innerHTML = [0, 1, 2, 3].map((i) => `<option value="${i}"${i === level ? ' selected' : ''}>${esc(t('lv' + i))}</option>`).join('');
  $('kbdhint').textContent = t('kbd'); $('kbdhint3').textContent = t('k3'); $('grab').setAttribute('aria-label', t('rules')); $('drawer').setAttribute('aria-label', t('rules'));
  $('cshow').textContent = t('show');
}
async function loadRules() { if (!E) return; const my = lang; const r = await E.rules(gm.id, lang); if (my === lang) $('rules').textContent = r || t('tnone'); }

function setV3(on, init) {
  if (on && (!E || !E.can3())) on = false;
  v3 = on; LS.set('ptt_3d', on ? '1' : '0');
  const b = $('v3tgl'); b.setAttribute('aria-pressed', String(on)); b.replaceChildren(icon(on ? 'square' : 'cube'), el('span', { class: 'lb' }, t(on ? 'd2' : 'd3'))); b.setAttribute('aria-label', t(on ? 'd2' : 'd3')); b.title = t(on ? 'd2' : 'd3');
  $('v3reset').hidden = $('v3top').hidden = !on;
  document.body.classList.toggle('is3d', on);
  stage.set3(on);
  if (!init) announce(t(on ? 'd3' : 'd2'));
}
function start() {
  stage.reset(); busy = false; curtained = false; $('curtain').hidden = true;
  E.setAi(level, 400);
  try { M = E.newGame(gm.id, mode, Math.floor(Math.random() * 9007199254740991)); } catch (e) { console.error(e); fail(); return; }
  $('log').textContent = '';
  refresh();
}
function log(s) { $('log').innerHTML = esc(s) + '<br>' + $('log').innerHTML; announce(s.startsWith('AI: ') ? t('last') + ' ' + s : s.replace('› ', t('last') + ' ')); }
function refreshLists() {
  const hide = curtained;
  const out = M.outcome(); const mv = hide ? [] : M.moves();
  $('mvl').innerHTML = mv.map((m) => `<option value="${esc(m)}">`).join('');
  $('moves').innerHTML = out || M.aiTurn() || hide ? '' : mv.length <= 80 ? mv.map((m) => `<button type="button" data-m="${esc(m)}">${esc(m)}</button>`).join('') : '';
  $('board').textContent = hide ? '' : M.render();
}
function refresh(keep) {
  const out = M.outcome();
  // hot-seat with hidden information: a pass-the-device curtain hides the private view until the next player taps it
  if (!keep) curtained = !!(mode === 2 && G && G.hidden && !out);
  $('curtain').hidden = !curtained;
  if (curtained) $('ctext').textContent = t('p') + ' ' + M.toMove();
  refreshLists(); $('choose').hidden = true;
  stage.paint();
  if (curtained) $('cshow').focus();
  const st = $('status'); st.className = 'status glass'; st.removeAttribute('data-r');
  document.body.dataset.turn = out ? 'end' : M.aiTurn() ? 'ai' : 'you';
  if (out) {
    if (out === 'd') st.textContent = t('draw'); else if (mode === 2) st.textContent = t('wp') + ' ' + out;
    else { const me = mode === 0 ? '1' : '2'; st.textContent = out === me ? t('win') : t('lose'); st.dataset.r = out === me ? 'win' : 'lose'; }
    return;
  }
  if (M.aiTurn()) { st.textContent = t('ai'); busy = true; if (!keep) { document.body.dataset.aiasked = String((+document.body.dataset.aiasked || 0) + 1); setTimeout(aiStep, 40); } return; }
  st.textContent = mode === 2 ? t('p') + ' ' + M.toMove() : t('your');
}
let aiIdle = 0;
function aiStep() {
  const m = M.aiStep();
  if (m) { log('AI: ' + m); aiIdle = 0; document.body.dataset.aimoves = String((+document.body.dataset.aimoves || 0) + 1); }
  busy = false;
  // the engine can report "AI to move" yet have no move to give (empty string): do not spin on a 40 ms timer forever, hand the turn back
  if (!m && M.aiTurn() && ++aiIdle >= 3) { aiIdle = 0; document.body.dataset.turn = 'you'; $('status').textContent = t('your'); refreshLists(); stage.paint(); return; }
  refresh();
}
function result(r, h) {
  $('choose').hidden = true;
  if (r.a === 'play') doMove(r.m);
  else if (r.a === 'choose') { $('choose').innerHTML = r.c.map((m) => `<button type="button" data-m="${esc(m)}">${esc(m)}</button>`).join(''); $('choose').hidden = false; showTab('play'); setDrawer(true); announce(t('sel') + ' ' + r.c.join(', ')); stage.paint(); }
  else { const S = stage.scene(); announce(t('sc') + (S && S.hits[h] ? ' ' + (S.hits[h].l || '') : '')); stage.paint(); }
}
function doMove(m) {
  if (busy || !M || curtained) return;
  const r = M.play(m);
  if (r.startsWith('!')) { $('status').textContent = r.slice(1); return; }
  log('› ' + r); $('mv').value = ''; document.body.dataset.moves = String((+document.body.dataset.moves || 0) + 1);
  refresh();
}
function keys(e) {
  const k = e.key.toLowerCase();
  if (k === 'v') { setV3(!v3); return true; }
  if (k === 'r') { toggleDrawer(); return true; }
  if (k === 'n') { start(); return true; }
  if (k === 'm') { showTab('play'); setDrawer(true); setTimeout(() => $('mv').focus(), 50); return true; }
  if (k === '3' || k === '2') { setV3(k === '3'); return true; }
  if ((k === '[' || k === ']') && !e.shiftKey) { const L = D.games.filter((g) => g.cat === gm.cat); const i = L.indexOf(gm); const n = L[(i + (k === ']' ? 1 : L.length - 1)) % L.length]; location.href = gameUrl(n.id); return true; }
  if (v3 && k === 't') { stage.top3(); return true; }
  if (v3 && k === '0') { stage.reset3(); return true; }
  return false;
}
