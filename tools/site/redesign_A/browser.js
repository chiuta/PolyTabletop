// Game browser: one element, three presentations (CSS): sidebar (desktop), flyout (tablet), bottom "game sheet" (phone).
import { el, $$ } from './dom.js';
import { icon } from './icons.js';
import { CATS } from './meta.js';
import * as D from './data.js';
import { t, applyI18n } from './i18n.js';
import { dragSheet } from './gesture.js';

const ROOT = new URL('./', import.meta.url);
export const gameUrl = (id) => new URL('g/' + id + '.html', ROOT).href;
export const homeUrl = (c) => new URL('./', ROOT).href + (c ? '?c=' + encodeURIComponent(c) : '');
const MAX = 60;

export class Browser {
  constructor(app) {
    this.app = app; this.cur = null; this.open = false;
    this.q = el('input', { type: 'search', id: 'q', autocomplete: 'off', autocapitalize: 'off', spellcheck: 'false', enterkeyhint: 'search', 'data-ip': 'search', 'data-ia': 'search', oninput: () => this.render(), onkeydown: (e) => this.keys(e) });
    this.count = el('p', { class: 'count', 'aria-live': 'polite' });
    this.body = el('div', { class: 'bbody' });
    this.grab = el('button', { type: 'button', class: 'grab', 'data-ia': 'close', onclick: () => this.setOpen(false) }, el('span'));
    this.root = el('section', { id: 'browser', class: 'browser', 'aria-label': '' , 'data-ia': 'land_nav_games' },
      this.grab,
      el('div', { class: 'bhead' }, el('label', { class: 'sbox' }, icon('search'), this.q), this.count),
      this.body);
    this.root.removeAttribute('title');
    dragSheet(this.root, this.grab, () => this.setOpen(false));
    this.root.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.open && !this.app.isDesktop()) { this.setOpen(false); this.app.focusStage(); } });
  }
  setOpen(on) {
    this.open = on;
    this.root.classList.toggle('open', on);
    this.app.syncPanels();
    if (on) setTimeout(() => this.q.focus({ preventScroll: true }), 80);
  }
  keys(e) {
    const items = $$('.gi', this.body);
    if (e.key === 'ArrowDown' && items[0]) { e.preventDefault(); items[0].focus(); }
    else if (e.key === 'Enter' && this.q.value.trim() && items[0]) { e.preventDefault(); this.app.go(items[0].dataset.id); }
    else if (e.key === 'Escape' && this.q.value) { this.q.value = ''; this.render(); e.stopPropagation(); }
  }
  item(g, showCat) {
    const a = el('a', { class: 'gi', href: gameUrl(g.id), 'data-id': g.id, hreflang: undefined,
      onclick: (e) => { if (e.metaKey || e.ctrlKey || e.shiftKey || e.button) return; e.preventDefault(); this.app.go(g.id); },
      onkeydown: (e) => {
        const all = $$('.gi', this.body), i = all.indexOf(a);
        if (e.key === 'ArrowDown' && all[i + 1]) { e.preventDefault(); all[i + 1].focus(); }
        else if (e.key === 'ArrowUp') { e.preventDefault(); (all[i - 1] || this.q).focus(); }
      } }, el('span', { class: 'gt', text: D.title(g.id) }));
    if (showCat) a.append(el('span', { class: 'gc', text: t('cat_' + g.cat) }));
    if (g.id === this.cur) a.setAttribute('aria-current', 'page');
    return a;
  }
  fill(ul, c) {
    ul.textContent = '';
    for (const g of D.D.byCat.get(c)) ul.append(el('li', null, this.item(g)));
    ul.dataset.filled = '1';
  }
  render() {
    const q = this.q.value.trim();
    this.body.textContent = '';
    if (q) {
      const r = D.search(q);
      this.count.textContent = r.length + ' ' + t('cnt');
      const ul = el('ul', { class: 'gl flat' });
      for (const g of r.slice(0, MAX)) ul.append(el('li', null, this.item(g, true)));
      if (r.length > MAX) { const more = el('button', { type: 'button', class: 'more', text: '+' + (r.length - MAX), onclick: () => { for (const g of r.slice(MAX)) ul.append(el('li', null, this.item(g, true))); more.remove(); } }); this.body.append(ul, more); } else this.body.append(ul);
      if (!r.length) this.body.append(el('p', { class: 'none', text: '—' }));
      return;
    }
    this.count.textContent = D.D.games.length + ' ' + t('cnt');
    const rec = D.recent();
    if (rec.length) {
      const ul = el('ul', { class: 'gl recent' });
      for (const id of rec) ul.append(el('li', null, this.item(D.D.byId.get(id))));
      this.body.append(el('h2', { class: 'bh', text: t('continue') }), ul);
    }
    const tree = el('ul', { class: 'tree' });
    CATS.forEach((c, i) => {
      const ul = el('ul', { class: 'gl' });
      const det = el('details', { class: 'cat', style: `--h:${Math.round((i * 360) / CATS.length + 24) % 360}`, dataset: { c } },
        el('summary', null, el('span', { class: 'dot' }), el('span', { class: 'cn', text: t('cat_' + c) }), el('span', { class: 'n', text: String(D.D.byCat.get(c).length) }), icon('chev', 'chev')), ul);
      det.addEventListener('toggle', () => { if (det.open && !ul.dataset.filled) this.fill(ul, c); });
      if (this.cur && D.D.byId.get(this.cur) && D.D.byId.get(this.cur).cat === c) { this.fill(ul, c); det.open = true; }
      tree.append(el('li', null, det));
    });
    this.body.append(tree);
  }
  setCurrent(id) {
    this.cur = id;
    if (this.q.value.trim()) { for (const a of $$('.gi', this.body)) a.toggleAttribute('aria-current', a.dataset.id === id); return; }
    const g = D.D.byId.get(id);
    const det = g && this.body.querySelector(`details[data-c="${g.cat}"]`);
    if (det) { if (!det.open) det.open = true; }
    for (const a of $$('.gi', this.body)) { if (a.dataset.id === id) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current'); }
  }
  relabel() { applyI18n(this.root); this.render(); }
  scrollToCurrent() { const a = this.body.querySelector('[aria-current]'); if (a && a.scrollIntoView) a.scrollIntoView({ block: 'center' }); }
}
