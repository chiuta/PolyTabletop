// Home / lobby: hero, continue + random, category cards (reusing docs/og/<category>.png), category view with game cards.
import { el } from './dom.js';
import { icon } from './icons.js';
import { CATS } from './meta.js';
import * as D from './data.js';
import { t } from './i18n.js';
import { gameUrl, homeUrl } from './browser.js';

const OG = new URL('../../og/', import.meta.url);
const hue = (c) => Math.round((CATS.indexOf(c) * 360) / CATS.length + 24) % 360;
const hash = (s) => { let h = 7; for (const ch of s) h = (h * 31 + ch.codePointAt(0)) >>> 0; return h; };
const initials = (s) => { const w = String(s).replace(/\(.*?\)/g, '').trim().split(/\s+/); return ((w[0] || '?')[0] + (w[1] ? w[1][0] : (w[0] || '')[1] || '')).toUpperCase(); };

export class Lobby {
  constructor(app) { this.app = app; this.root = el('div', { class: 'lobby', id: 'lobby' }); }
  card(g) {
    const h = hue(g.cat), r = hash(g.id) % 90;
    return el('a', { class: 'gcard', href: gameUrl(g.id), style: `--h:${h};--r:${r}deg`, 'data-id': g.id, onclick: (e) => { if (e.metaKey || e.ctrlKey || e.shiftKey || e.button) return; e.preventDefault(); this.app.go(g.id); } },
      el('span', { class: 'tile', 'aria-hidden': 'true', text: initials(D.title(g.id)) }), el('span', { class: 'gn', text: D.title(g.id) }));
  }
  render(cat) {
    const r = this.root; r.textContent = '';
    const rec = D.recent();
    const pick = D.D.games[(Math.floor(Date.now() / 864e5) * 7919) % D.D.games.length];
    const hero = el('header', { class: 'hero' },
      el('p', { class: 'eyebrow', text: D.D.games.length + ' ' + t('cnt') + ' · 27' }),
      el('h1', { class: 'display', text: 'PolyTabletop' }),
      el('p', { class: 'tag', text: t('land_tagline') }),
      el('div', { class: 'cta' },
        el('button', { type: 'button', class: 'pill search', onclick: () => this.app.openBrowser() }, icon('search'), el('span', { text: t('search') })),
        el('button', { type: 'button', class: 'pill', onclick: () => this.app.go(D.D.games[Math.floor(Math.random() * D.D.games.length)].id) }, icon('shuffle'), el('span', { text: t('random') })),
        rec.length ? el('a', { class: 'pill brass', href: gameUrl(rec[0]), onclick: (e) => { e.preventDefault(); this.app.go(rec[0]); } }, icon('play'), el('span', { text: t('continue') + ': ' + D.title(rec[0]) })) : null));
    r.append(hero);
    if (cat && D.D.byCat.has(cat)) {
      r.append(el('nav', { class: 'crumb', 'aria-label': 'breadcrumb' }, el('a', { href: homeUrl(), onclick: (e) => { e.preventDefault(); this.app.showLobby(null, true); } }, icon('prev', 'flip'), el('span', { text: t('home') }))),
        el('h2', { class: 'sec', text: t('cat_' + cat) }));
      r.append(el('div', { class: 'grid games' }, ...D.D.byCat.get(cat).map((g) => this.card(g))));
      return;
    }
    r.append(el('section', { 'aria-labelledby': 'h-pick' }, el('h2', { class: 'sec', id: 'h-pick', text: t('play') }), el('div', { class: 'grid games one' }, this.card(pick))));
    r.append(el('h2', { class: 'sec', text: t('land_nav_games') }));
    r.append(el('div', { class: 'grid cats' }, ...CATS.map((c) => el('a', { class: 'ccard', href: homeUrl(c), style: `--h:${hue(c)}`, onclick: (e) => { if (e.metaKey || e.ctrlKey || e.shiftKey || e.button) return; e.preventDefault(); this.app.showLobby(c, true); } },
      el('img', { src: new URL(c + '.png', OG).href, alt: '', width: '1200', height: '630', loading: 'lazy', decoding: 'async' }),
      el('span', { class: 'cl' }, el('b', { text: t('cat_' + c) }), el('i', { text: String(D.D.byCat.get(c).length) }))))));
  }
}
