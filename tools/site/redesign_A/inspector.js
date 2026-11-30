// Inspector: Moves | Log | Learn (ELI5 / ELI10 tutorial) | Rules. Right column (desktop), drawer (tablet), bottom sheet (phone).
import { el, $$, toast } from './dom.js';
import { icon } from './icons.js';
import * as E from './engine.js';
import { t, getLang, applyI18n } from './i18n.js';
import { dragSheet } from './gesture.js';

const PLAY = new URL('../../play/', import.meta.url);
const IMG = new URL('../../jocuri/img/', import.meta.url);
const TABS = ['moves', 'log', 'learn', 'rules'];
const cache = {};
async function tj(f) {
  if (!cache[f]) { try { const r = await fetch(new URL(f, PLAY)); cache[f] = r.ok ? await r.json() : {}; } catch (e) { cache[f] = {}; } }
  return cache[f];
}

export class Inspector {
  constructor(app) {
    this.app = app; this.id = null; this.tab = 'moves'; this.lv = 'eli5'; this.open = false; this.onPlay = () => {};
    this.tabs = TABS.map((k) => el('button', { type: 'button', role: 'tab', id: 'tab-' + k, 'aria-controls': 'pn-' + k, 'data-i': k === 'learn' ? 'learn' : k === 'rules' ? 'rules' : k, onclick: () => this.show(k) }));
    this.tabs.forEach((b, i) => b.addEventListener('keydown', (e) => {
      const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0; if (!d) return;
      e.preventDefault(); const j = (i + d * (document.documentElement.dir === 'rtl' ? -1 : 1) + 4) % 4; this.show(TABS[j]); this.tabs[j].focus();
    }));
    this.movesBox = el('div', { class: 'mv' });
    this.mvInput = el('input', { type: 'text', id: 'mv', list: 'mvl', autocomplete: 'off', autocapitalize: 'off', spellcheck: 'false', 'data-ip': 'ph', 'data-ia': 'ph', onkeydown: (e) => { if (e.key === 'Enter') this.submit(); } });
    this.dl = el('datalist', { id: 'mvl' });
    this.go = el('button', { type: 'button', class: 'pri', 'data-i': 'go', onclick: () => this.submit() });
    this.logBox = el('ol', { class: 'log', reversed: '' });
    this.learnBox = el('div', { class: 'learn' });
    this.rulesBox = el('pre', { class: 'rules', tabindex: '0' });
    const pn = (k, ...c) => el('div', { class: 'pn', role: 'tabpanel', id: 'pn-' + k, 'aria-labelledby': 'tab-' + k, hidden: k !== 'moves' }, ...c);
    this.panels = { moves: pn('moves', this.movesBox, el('div', { class: 'mvin' }, this.mvInput, this.dl, this.go)), log: pn('log', this.logBox), learn: pn('learn', this.learnBox), rules: pn('rules', this.rulesBox) };
    this.closeBtn = el('button', { type: 'button', class: 'x', 'data-ia': 'close', onclick: () => this.setOpen(false) }, icon('close'));
    this.grab = el('button', { type: 'button', class: 'grab', 'data-ia': 'close', onclick: () => this.setOpen(false) }, el('span'));
    this.root = el('aside', { id: 'insp', class: 'insp', 'aria-label': '' },
      this.grab, el('div', { class: 'ihead' }, el('div', { role: 'tablist', class: 'tabs' }, ...this.tabs), this.closeBtn), ...Object.values(this.panels));
    dragSheet(this.root, this.grab, () => this.setOpen(false));
    this.root.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.open) { this.setOpen(false); this.app.focusStage(); } });
    this.show('moves');
  }
  setOpen(on) { this.open = on; this.root.classList.toggle('open', on); this.app.syncPanels(); }
  show(k) {
    this.tab = k;
    TABS.forEach((x, i) => { const on = x === k; this.tabs[i].setAttribute('aria-selected', String(on)); this.tabs[i].tabIndex = on ? 0 : -1; this.panels[x].hidden = !on; });
    if (k === 'learn') this.renderLearn();
  }
  openTab(k) { this.show(k); this.setOpen(true); setTimeout(() => this.tabs[TABS.indexOf(k)].focus({ preventScroll: true }), 80); }
  toggleTab(k) { if (this.open && this.tab === k) this.setOpen(false); else this.openTab(k); }
  setGame(id) {
    this.id = id; this.logBox.textContent = ''; this.movesBox.textContent = ''; this.rulesText();
    if (this.tab === 'learn') this.renderLearn();
  }
  rulesText() { const id = this.id, l = getLang(); const put = () => { if (id === this.id) this.rulesBox.textContent = id && E.ready() ? E.rules(id, l) || E.rules(id, 'en') : ''; }; put(); this.rulesBox.setAttribute('lang', l); if (id && E.ready()) E.ensureLang(l).then(put); }
  pushLog(s) { this.logBox.prepend(el('li', { text: s })); }
  setMoves(list, enabled) {
    this.movesBox.textContent = ''; this.dl.textContent = '';
    this.panels.moves.classList.toggle('off', !enabled);
    if (!enabled) return;
    for (const m of list) this.dl.append(el('option', { value: m }));
    if (list.length <= 80) for (const m of list) this.movesBox.append(el('button', { type: 'button', class: 'mb', text: m, onclick: () => this.onPlay(m) }));
  }
  submit() { const v = this.mvInput.value.trim(); if (v) { this.mvInput.value = ''; this.onPlay(v); } }
  async renderLearn() {
    const id = this.id, lv = this.lv, lg = getLang(), box = this.learnBox;
    box.textContent = '';
    const seg = el('div', { class: 'seg', role: 'group', 'aria-label': t('tu_tabs') },
      ...['eli5', 'eli10'].map((k) => el('button', { type: 'button', 'aria-pressed': String(k === lv), text: t('tu_' + k), onclick: () => { this.lv = k; this.renderLearn(); } })));
    const ol = el('ol', { class: 'steps' }, el('li', { class: 'ld', text: t('tu_loading') }));
    box.append(seg, ol);
    if (!id) return;
    // only the language file (+ English as the fallback when the game has no entry there): ~1.3 MB instead of 2.6 MB for non-English
    let steps = ((await tj('tut_' + lg + '.json'))[id] || {})[lv];
    let src = lg;
    if (!steps || !steps.length) { steps = ((await tj('tut_en.json'))[id] || {})[lv]; src = 'en'; }
    if (this.id !== id || this.lv !== lv || getLang() !== lg || this.tab !== 'learn') return;
    ol.textContent = '';
    if (!steps || !steps.length) { ol.append(el('li', { class: 'ld', text: t('tu_none') })); return; }
    steps.forEach((r, i) => {
      ol.append(el('li', { 'data-n': String(i + 1) },
        el('img', { src: new URL(id + '/s' + r[0] + '.svg', IMG).href, loading: 'lazy', decoding: 'async', width: '560', height: '420', alt: t('tu_alt', { n: i + 1 }) }),
        el('p', { text: r[1], lang: src })));
    });
  }
  relabel() { applyI18n(this.root); this.root.setAttribute('aria-label', t('learn') + ' / ' + t('rules')); this.rulesText(); if (this.tab === 'learn') this.renderLearn(); }
}
