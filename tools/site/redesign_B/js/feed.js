// Home: a vertically snapping, story-like feed of full-bleed game cards. Swipe up = next, tap = play, long-press = quick rules / ELI5.
import { $, el, icon, LS, reduced } from './util.js';
import { t, tf, onLang, titleOf, loadTitles, lang } from './i18n.js';
import { D, originName, catLabel } from './data.js';
import { gameUrl, openPalette, closeDlg, announce } from './shell.js';
import * as tut from './tutorial.js';

let list = [], feed, chips, sheet, cat = '';
const HOLD = 480;

export async function initFeed() {
  cat = new URLSearchParams(location.search).get('cat') || '';
  if (!D.cats.includes(cat)) cat = '';
  document.body.classList.add('home');
  chips = el('nav', { class: 'chips bar2', id: 'cats', 'aria-label': 'categories' });
  feed = el('main', { id: 'feed', class: 'feed', tabindex: '-1' });
  document.body.append(chips, feed);
  buildSheet();
  await loadTitles();
  build();
  onLang(async () => { await loadTitles(); build(); });
  feed.addEventListener('keydown', feedKeys);
  setTimeout(() => feed.focus({ preventScroll: true }), 0);
  hint();
}
function build() {
  chips.textContent = '';
  const mk = (c, label) => el('button', { type: 'button', class: 'chip' + (c === cat ? ' on' : ''), 'data-cat': c || null, 'aria-pressed': String(c === cat), onclick: () => { cat = c; try { history.replaceState(null, '', c ? '?cat=' + c : location.pathname); } catch (e) { /* */ } build(); feed.scrollTo(0, 0); } }, label);
  chips.append(mk('', t('all')), ...D.cats.map((c) => mk(c, catLabel(c))));
  list = cat ? D.games.filter((g) => g.cat === cat) : D.games;
  feed.textContent = '';
  const hero = el('section', { class: 'snap hero', 'aria-label': 'PolyTabletop' },
    el('div', { class: 'hbox' }, el('div', { class: 'hlogo', 'aria-hidden': 'true' }, '◆'), el('h1', {}, 'PolyTabletop'), el('p', { class: 'tag' }, t('tagline')),
      el('button', { class: 'big', type: 'button', id: 'hsearch' }, icon('search'), t('search')), el('p', { class: 'dim' }, tf('count', { n: list.length, t: D.games.length })), el('div', { class: 'swipe', 'aria-hidden': 'true' }, '⌃')));
  feed.append(hero);
  hero.querySelector('#hsearch').onclick = () => openPalette();
  const io = new IntersectionObserver((es) => { for (const e of es) if (e.isIntersecting) { fill(e.target); io.unobserve(e.target); } }, { root: feed, rootMargin: '150% 0px' });
  list.forEach((g, i) => { const s = el('section', { class: 'snap', 'data-i': i, 'data-cat': g.cat }); feed.append(s); io.observe(s); });
}
function fill(s) {
  const g = list[+s.dataset.i];
  const a = el('a', { class: 'card', href: gameUrl(g.id), 'data-cat': g.cat, 'aria-label': titleOf(g) + ' — ' + catLabel(g.cat) });
  const img = el('img', { src: new URL('../../../jocuri/img/' + g.id + '/s0.svg', import.meta.url).href, alt: '', loading: 'lazy', width: 420, height: 315 });
  img.addEventListener('error', () => { img.style.display = 'none'; });
  a.append(
    el('span', { class: 'cart', 'aria-hidden': 'true' }, img),
    el('span', { class: 'cmeta' }, el('span', { class: 'cbadge' }, catLabel(g.cat)), g.rank ? el('span', { class: 'crank' }, '#' + g.rank) : null),
    el('h2', {}, titleOf(g)),
    el('span', { class: 'corg' }, originName(g)),
    el('span', { class: 'cgo' }, icon('play'), t('go')),
    el('span', { class: 'cnum', 'aria-hidden': 'true' }, String(+s.dataset.i + 1).padStart(4, '0')));
  s.textContent = ''; s.append(a);
  // long-press = quick rules; suppress the click that follows a long press
  let tm = 0, sx = 0, sy = 0, fired = false;
  a.addEventListener('pointerdown', (e) => { fired = false; sx = e.clientX; sy = e.clientY; clearTimeout(tm); tm = setTimeout(() => { fired = true; navigator.vibrate?.(12); openSheet(g); }, HOLD); });
  const stop = () => clearTimeout(tm);
  a.addEventListener('pointermove', (e) => { if (Math.hypot(e.clientX - sx, e.clientY - sy) > 10) stop(); });
  a.addEventListener('pointerup', stop); a.addEventListener('pointercancel', stop); a.addEventListener('pointerleave', stop);
  a.addEventListener('click', (e) => { if (fired) { e.preventDefault(); fired = false; } });
  a.addEventListener('contextmenu', (e) => { e.preventDefault(); if (!sheet.hidden) return; openSheet(g); });
  a.addEventListener('keydown', (e) => { if (e.key === 'ArrowRight' && e.shiftKey || e.key === 'i') { openSheet(g); e.preventDefault(); } });
}
function feedKeys(e) {
  const secs = [...feed.children];
  const cur = Math.round(feed.scrollTop / feed.clientHeight);
  let to = -1;
  if (e.key === 'j' || e.key === 'ArrowDown' || e.key === 'PageDown') to = cur + 1;
  else if (e.key === 'k' || e.key === 'ArrowUp' || e.key === 'PageUp') to = cur - 1;
  else if (e.key === 'Home') to = 0; else if (e.key === 'End') to = secs.length - 1;
  else if (e.key === 'Enter' || e.key === ' ') { const a = secs[cur] && secs[cur].querySelector('a.card'); if (a) { a.click(); e.preventDefault(); } return; }
  if (to >= 0) { to = Math.max(0, Math.min(secs.length - 1, to)); feed.scrollTo({ top: to * feed.clientHeight, behavior: reduced() ? 'auto' : 'smooth' }); e.preventDefault(); }
}
function buildSheet() {
  sheet = el('div', { class: 'dlg sheetd', role: 'dialog', 'aria-modal': 'true', hidden: true, id: 'qs' },
    el('div', { class: 'dbox glass qbox' }, el("div", { class: "qgrab", "aria-hidden": "true" }), el('div', { class: 'dhead' }, el('h2', { id: 'qt' }), el('button', { class: 'ibtn', type: 'button', id: 'qc' }, icon('close'))),
      el('div', { class: 'seg', id: 'qseg' }, el('button', { type: 'button', id: 'q5', 'aria-pressed': 'true' }), el('button', { type: 'button', id: 'q10', 'aria-pressed': 'false' })),
      el('div', { id: 'qsteps', class: 'qsteps' }), el('a', { class: 'big', id: 'qgo', href: '#' }, icon('play'))));
  document.body.append(sheet);
  const close = () => { sheet.hidden = true; document.body.classList.remove('modal'); sheet.dataset.open = ''; };
  sheet.addEventListener('click', (e) => { if (e.target === sheet) close(); });
  sheet.addEventListener('keydown', (e) => { if (e.key === 'Escape') { close(); e.stopPropagation(); } });
  $('qc').onclick = close;
  // swipe down to dismiss
  let y0 = null; const box = sheet.firstChild;
  box.addEventListener('touchstart', (e) => { y0 = box.scrollTop <= 0 ? e.touches[0].clientY : null; }, { passive: true });
  box.addEventListener('touchend', (e) => { if (y0 != null && e.changedTouches[0].clientY - y0 > 90) close(); y0 = null; }, { passive: true });
  sheet._close = close;
}
let qg = null, ql = 'eli5';
async function openSheet(g) {
  qg = g; ql = 'eli5';
  $('qt').textContent = titleOf(g); sheet.dataset.cat = g.cat; $('qc').setAttribute('aria-label', t('close'));
  $('q5').textContent = t('eli5'); $('q10').textContent = t('eli10');
  $('qgo').lastChild && $('qgo').lastChild.nodeType === 3 && $('qgo').lastChild.remove(); $('qgo').append(t('go')); $('qgo').href = gameUrl(g.id);
  const paint = () => { $('q5').setAttribute('aria-pressed', String(ql === 'eli5')); $('q10').setAttribute('aria-pressed', String(ql === 'eli10')); tut.render($('qsteps'), g.id, ql, 4); };
  $('q5').onclick = () => { ql = 'eli5'; paint(); }; $('q10').onclick = () => { ql = 'eli10'; paint(); };
  sheet.hidden = false; document.body.classList.add('modal'); sheet.dataset.open = '1';
  paint(); $('qgo').focus();
}
function hint() {
  if (LS.get('ptb_hint')) return;
  const h = el('div', { class: 'hint glass', role: 'note' }, el('span', {}, '↑ ' + t('swipe')), el('span', {}, '✋ ' + t('hold')));
  document.body.append(h);
  const go = () => { h.remove(); LS.set('ptb_hint', '1'); feed.removeEventListener('scroll', go); };
  feed.addEventListener('scroll', go, { once: true }); setTimeout(go, 9000);
}
