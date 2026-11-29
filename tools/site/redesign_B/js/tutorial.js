// ELI5 / ELI10 step-by-step tutorials: reuses docs/play/tutorials.json, tut_<lang>.json and the SVG step images of the site (lazy).
import { el } from './util.js';
import { ROOT, lang, t, tf } from './i18n.js';
const TD = {};
async function tj(f) { if (!TD[f]) { try { const r = await fetch(ROOT + 'play/' + f); TD[f] = r.ok ? await r.json() : {}; } catch (e) { TD[f] = {}; } } return TD[f]; }
export const has = async (id) => { const j = await tj('tutorials.json'); return !!(j.n && j.n[id]); };
/** Fill `box` with the numbered steps of game `id` at level 'eli5' | 'eli10' (in the current language, English where a step is missing). */
export async function render(box, id, level, max = 99) {
  const lg = lang;
  box.textContent = t('tload');
  const en = await tj('tut_en.json'), lo = lg === 'en' ? en : await tj('tut_' + lg + '.json');
  if (lg !== lang) return;
  const a = ((en[id] || {})[level] || []).slice(0, max), b = (lo[id] || {})[level] || [];
  box.textContent = '';
  if (!a.length) { box.textContent = t('tnone'); return; }
  const ol = el('ol', { class: 'steps' });
  a.forEach((r, i) => {
    const im = el('img', { src: ROOT + 'jocuri/img/' + id + '/s' + r[0] + '.svg', alt: tf('talt', { n: i + 1 }), loading: 'lazy', width: 280, height: 210 });
    const p = el('p', {}, (b[i] && b[i][1]) || r[1]); if (lg !== 'en' && b[i] && b[i][1]) p.lang = lg;
    ol.append(el('li', { 'data-n': i + 1 }, im, p));
  });
  box.append(ol);
}
