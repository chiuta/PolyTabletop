// Dialogs of the shared widgets (loaded on first use by ptx.js): accessibility settings, share, keyboard shortcuts. Same-origin only, no libraries.
const P = window.PTX, D = document;
const h = (tag, props, ...kids) => {
  const e = D.createElement(tag);
  for (const k in props || {}) {
    const v = props[k];
    if (v == null || v === false) continue;
    if (k === 'class') e.className = v; else if (k === 'text') e.textContent = v; else if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else if (k === 'checked' || k === 'value' || k === 'disabled' || k === 'hidden') e[k] = v; else e.setAttribute(k, v === true ? '' : v);
  }
  e.append(...kids.flat().filter((x) => x != null && x !== false));
  return e;
};
const t = (k, o) => P.t(k, o);
let cur = null;   // { host, close, rebuild }
let toastT = 0;

export function toast(msg, ms = 3500) {
  let e = D.querySelector('.ptx-toast');
  if (!e) { e = h('div', { class: 'ptx-toast', role: 'status' }); D.body.appendChild(e); }
  e.textContent = ''; e.hidden = false; setTimeout(() => { e.textContent = msg; }, 20);
  clearTimeout(toastT); toastT = setTimeout(() => { e.hidden = true; e.textContent = ''; }, ms);
}
P.toast = toast;

const FOCUSABLE = 'a[href],button:not([disabled]),input:not([disabled]):not([type=hidden]),select:not([disabled]),textarea:not([disabled]),[tabindex]:not([tabindex="-1"])';
function modal(kind, titleKey, fill, opener) {
  if (cur) cur.close(true);
  const inerted = [];
  const host = h('div', { class: 'ptx-dlg-host' });
  const dlg = h('div', { class: 'ptx-dlg ptx-' + kind, role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'ptx-dlg-t' });
  const title = h('h2', { id: 'ptx-dlg-t', tabindex: '-1' });
  const x = h('button', { type: 'button', class: 'ptx-x', onclick: () => close() }, h('span', { 'aria-hidden': 'true', text: '×' }));
  const head = h('div', { class: 'ptx-dh' }, title, x);
  const body = h('div', { class: 'ptx-db' });
  dlg.append(head, body);
  host.append(h('div', { class: 'ptx-bd', onclick: () => close() }), dlg);
  const rebuild = () => {
    const had = D.activeElement && dlg.contains(D.activeElement) ? D.activeElement.id : '';
    title.textContent = t(titleKey); x.setAttribute('aria-label', t('close')); x.title = t('close');
    body.replaceChildren(); fill(body, dlg);
    if (had) { const f = D.getElementById(had); if (f) f.focus(); }
  };
  function close(silent) {
    if (!cur || cur.host !== host) return;
    cur = null; D.removeEventListener('keydown', keys, true); removeEventListener('ptxlang', rebuild);
    host.remove(); inerted.forEach(([e, v]) => { if (v) e.setAttribute('inert', ''); else e.removeAttribute('inert'); });
    if (!silent && opener && opener.isConnected) { try { opener.focus(); } catch (e) { /* gone */ } }
  }
  function keys(e) {
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); close(); return; }
    if (e.key !== 'Tab') return;
    const f = [...dlg.querySelectorAll(FOCUSABLE)].filter((n) => n.offsetParent !== null || n === D.activeElement);
    if (!f.length) { e.preventDefault(); return; }
    const first = f[0], last = f[f.length - 1], a = D.activeElement;
    if (!dlg.contains(a)) { e.preventDefault(); first.focus(); }
    else if (e.shiftKey && (a === first || a === title)) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && a === last) { e.preventDefault(); first.focus(); }
  }
  for (const c of [...D.body.children]) { if (c !== host) { inerted.push([c, c.hasAttribute('inert')]); c.setAttribute('inert', ''); } }
  D.body.appendChild(host);
  cur = { host, close, rebuild };
  rebuild();
  D.addEventListener('keydown', keys, true); addEventListener('ptxlang', rebuild);
  (dlg.querySelector('.ptx-db ' + FOCUSABLE.split(',').join(',.ptx-db ')) || title).focus({ preventScroll: true });
  return cur;
}

// ---------------------------------------------------------------- accessibility
function a11y(body) {
  const row = (id, key, control) => h('div', { class: 'ptx-row' }, h('label', { for: id, text: t(key) }), control);
  const sw = (key, k) => { const id = 'ptx-o-' + k; return h('label', { class: 'ptx-sw', for: id }, h('input', { type: 'checkbox', id, checked: !!P.get(k), onchange: (e) => P.set(k, e.target.checked) }), h('span', { text: t(key) })); };
  const sel = (id, k, keys, valueOf = (i) => i) => h('select', { id, onchange: (e) => P.set(k, typeof P.get(k) === 'number' ? +e.target.value : e.target.value) }, ...keys.map((kk, i) => h('option', { value: String(valueOf(i)), text: t(kk), selected: String(P.get(k)) === String(valueOf(i)) })));
  const size = P.get('size');
  const out = h('output', { id: 'ptx-sz-v', class: 'ptx-v', 'aria-live': 'polite', text: size + '%' });
  const step = (d) => () => { const v = Math.max(100, Math.min(200, P.get('size') + d)); P.set('size', v); out.textContent = v + '%'; minus.disabled = v <= 100; plus.disabled = v >= 200; if (D.activeElement && D.activeElement.disabled) (d < 0 ? plus : minus).focus(); };
  const minus = h('button', { type: 'button', class: 'ptx-sb', id: 'ptx-sz-m', 'aria-label': t('t_less'), title: t('t_less'), disabled: size <= 100, onclick: step(-10) }, h('span', { 'aria-hidden': 'true', text: 'A−' }));
  const plus = h('button', { type: 'button', class: 'ptx-sb', id: 'ptx-sz-p', 'aria-label': t('t_more'), title: t('t_more'), disabled: size >= 200, onclick: step(10) }, h('span', { 'aria-hidden': 'true', text: 'A+' }));
  body.append(
    h('div', { class: 'ptx-row', role: 'group', 'aria-label': t('t_size') }, h('span', { class: 'ptx-l', text: t('t_size') }), h('span', { class: 'ptx-sz' }, minus, out, plus)),
    row('ptx-theme', 't_theme', sel('ptx-theme', 'theme', ['t_auto', 't_light', 't_dark'], (i) => ['auto', 'light', 'dark'][i])),
    row('ptx-ls', 't_ls', sel('ptx-ls', 'ls', ['ls0', 'ls1', 'ls2'])),
    row('ptx-cb', 't_cb', sel('ptx-cb', 'cb', ['cb0', 'cb1', 'cb2', 'cb3'])),
    h('div', { class: 'ptx-sws' }, sw('t_hc', 'hc'), sw('t_dys', 'dys'), sw('t_rm', 'rm'), sw('t_ptr', 'ptr'), sw('t_ul', 'ul'), sw('t_fo', 'fo'), sw('t_al', 'al'), sw('t_hap', 'hap')),
    h('div', { class: 'ptx-acts' },
      h('button', { type: 'button', class: 'ptx-bt', id: 'ptx-say', text: t('t_say'), onclick: () => P.say(P.status() || D.title) }),
      h('button', { type: 'button', class: 'ptx-bt', id: 'ptx-kb', text: t('t_keys'), onclick: () => open('keys', D.getElementById('ptx-kb')) }),
      h('button', { type: 'button', class: 'ptx-bt', id: 'ptx-reset', text: t('t_reset'), onclick: () => { P.reset(); cur && cur.rebuild(); } })));
}

// ---------------------------------------------------------------- keyboard shortcuts
function keysHelp(body) {
  body.append(h('ul', { class: 'ptx-keys' }, ...['k_nav', 'k_sel', 'k_esc', 'k_zoom', 'k_view', 'k_undo', 'k_hint', 'k_fs', 'k_say', 'k_help'].map((k) => h('li', { text: t(k) }))));
}

// ---------------------------------------------------------------- share
const NETS = [
  ['WhatsApp', (u, x, s) => 'https://wa.me/?text=' + encodeURIComponent(x + ' ' + u)],
  ['Telegram', (u, x) => 'https://t.me/share/url?url=' + encodeURIComponent(u) + '&text=' + encodeURIComponent(x)],
  ['X', (u, x) => 'https://twitter.com/intent/tweet?text=' + encodeURIComponent(x) + '&url=' + encodeURIComponent(u)],
  ['Facebook', (u) => 'https://www.facebook.com/sharer/sharer.php?u=' + encodeURIComponent(u)],
  ['Reddit', (u, x, s) => 'https://www.reddit.com/submit?url=' + encodeURIComponent(u) + '&title=' + encodeURIComponent(s)],
  ['LinkedIn', (u) => 'https://www.linkedin.com/sharing/share-offsite/?url=' + encodeURIComponent(u)],
];
/** The data of the current page / game / position: { title, text, url, pos, base }. `L` = ptl.js (needed for a position link); the position link is
 *  <page>?lang=xx#play&v=1&g=..&s=..&h=..&mv=..&c=.. (SHARE_LINKS.md). */
export function shareData(withPos, L) {
  const i = P.info(), u = new URL(i.url || location.href);
  const lang = (P.lang || D.documentElement.lang || 'en').toLowerCase().split('-')[0];
  u.searchParams.set('lang', lang);
  const tab = (location.hash.replace(/^#/, '').split('&')[0]) || i.tab || '';
  u.hash = '';
  const base = u.href, title = i.title || D.title, desc = (D.querySelector('meta[name=description]') || {}).content || title;
  let pos = null;
  if (i.pos && i.pos.s != null) {
    const g = i.pos.g || (location.pathname.match(/\/jocuri\/([\w-]+)\.html$/) || [])[1] || new URLSearchParams(location.search).get('g') || '';
    if (g) pos = { g, s: i.pos.s, h: ['1', '2', 'b'][i.pos.m | 0], l: i.pos.l, lang, mv: i.pos.mv || [] };
  }
  const url = withPos && pos && L ? L.urlPlain(pos, base) : base + (tab ? '#' + tab : '');
  return { title, text: i.game ? t('n_text', { g: i.game }) : desc, url, hasPos: !!pos, pos, base, kind: 'plain', tab };
}
async function copy(text, input) {
  try { await navigator.clipboard.writeText(text); return true; } catch (e) { /* fall back */ }
  try { input.focus(); input.select(); return D.execCommand('copy'); } catch (e) { return false; }
}
function save(name, text) {
  const a = h('a', { href: URL.createObjectURL(new Blob([text], { type: 'text/plain;charset=utf-8' })), download: name });
  D.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(a.href), 2000);
}
function share(body) {
  const d0 = shareData(false), withPos = h('input', { type: 'checkbox', id: 'ptx-pos', checked: d0.hasPos && P.posDefault !== false, onchange: () => refresh() });
  const input = h('input', { type: 'text', id: 'ptx-url', readonly: true, class: 'ptx-url', 'aria-label': t('n_link'), onfocus: (e) => e.target.select() });
  const status = h('p', { class: 'ptx-st', role: 'status', id: 'ptx-st' });
  const longNote = h('p', { class: 'ptx-st', role: 'status', id: 'ptx-long' });
  const nets = h('div', { class: 'ptx-nets' });
  const qr = h('div', { class: 'ptx-qrw' });
  const main = [];
  const refresh = async () => {
    let L = null; if (withPos.checked) { try { L = await P.ptl(); } catch (e) { L = null; } }
    const d = shareData(withPos.checked, L);
    if (withPos.checked && L && d.pos) { const b = await L.best(d.pos, d.base); d.url = b.url; d.kind = b.kind; }
    // a link above ~2000 characters: copied as it is, but chat apps / mailers / QR codes get the page link, and a text file is offered
    const long = d.kind === 'long' || d.kind === 'seed', plain = long ? shareData(false) : d, x = d.text;
    input.value = d.url; nets.replaceChildren(); longNote.textContent = long ? t('n_long', { n: d.url.length }) : '';
    const btn = (label, fn, extra) => h('button', { type: 'button', class: 'ptx-bt', text: label, onclick: fn, ...extra });
    if (navigator.share && !long) nets.append(btn(t('n_share'), () => navigator.share({ title: d.title, text: x, url: d.url }).catch(() => {}), { id: 'ptx-native' }));
    nets.append(btn(t('n_copy'), async () => { status.textContent = ''; const ok = await copy(d.url, input); setTimeout(() => { status.textContent = ok ? t('n_copied') : t('n_copyfail'); }, 20); if (ok) toast(t('n_copied')); }, { id: 'ptx-copy' }));
    if (long) nets.append(btn(t('n_file'), () => save('polytabletop-' + d.pos.g + '.txt', d.title + '\n\n' + d.url + '\n'), { id: 'ptx-file' }));
    nets.append(h('a', { class: 'ptx-bt', id: 'ptx-mail', href: 'mailto:?subject=' + encodeURIComponent(d.title) + '&body=' + encodeURIComponent(x + '\n' + plain.url), text: t('n_mail') }));
    for (const [name, f] of NETS) nets.append(h('a', { class: 'ptx-bt', id: 'ptx-n-' + name.toLowerCase(), href: f(plain.url, x, d.title), target: '_blank', rel: 'noopener noreferrer', text: name }));
    let svg = ''; try { const m = await import('./qr.js'); svg = m.qrSvg(d.url); if (!svg) svg = m.qrSvg(shareData(false).url); } catch (e) { svg = ''; }
    qr.replaceChildren(svg ? h('div', { class: 'ptx-qr', role: 'img', 'aria-label': t('n_qr'), id: 'ptx-qr' }) : '', h('p', { class: 'ptx-qh', text: svg ? t('n_qrh') : '' }));
    if (svg) qr.firstChild.innerHTML = svg;   // our own SVG (numbers and path data only)
  };
  main.push(h('p', { class: 'ptx-gt', text: d0.title }), h('label', { class: 'ptx-lbl', for: 'ptx-url', text: t('n_link') }), input);
  if (d0.hasPos) main.push(h('label', { class: 'ptx-sw', for: 'ptx-pos' }, withPos, h('span', { text: t('n_pos') })));
  body.append(...main, longNote, nets, status, h('h3', { class: 'ptx-h3', text: t('n_qr') }), qr);
  refresh();
}

export function open(what, opener) {
  if (what === 'a11y') return modal('a11y', 'a11y_t', a11y, opener);
  if (what === 'share') return modal('share', 'share_t', share, opener);
  if (what === 'keys') return modal('keys', 't_keys', keysHelp, opener);
}
