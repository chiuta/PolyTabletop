// "Nothing repeats" audit in real headless Chrome: language ribbon shows every language exactly once at every width (clones exist only while the ribbon is a one-row looping scroller),
// categories carousel the same, no duplicate ids, no visually repeated items inside one list / nav, no repeated adjacent headings, no duplicate hreflang / sitemap entries.
// 5 widths (360, 768, 1366, 1676, 2560) x sample pages in several languages (en, ro, yi (RTL), de, ja-less set). Needs docs/ generated.
// Run: node tools/site/test_no_dupes.mjs [--report]   (skips with exit 0 without Chrome/puppeteer)
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs'), req = createRequire(import.meta.url);
let puppeteer; for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
let bad = 0; const fail = (m) => { bad++; console.log('FAIL', m); };
// ---- static: sitemap / hreflang / ids in the generated HTML (no browser needed)
const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]);
const locs = []; for (const f of fs.readdirSync(DOCS).filter((x) => /^sitemap.*\.xml$/.test(x))) { const t = fs.readFileSync(path.join(DOCS, f), 'utf8'); for (const m of t.matchAll(/<url>[\s\S]*?<\/url>/g)) { const loc = /<loc>([^<]*)/.exec(m[0])[1]; locs.push(loc); const al = [...m[0].matchAll(/hreflang="([^"]+)"/g)].map((x) => x[1]); if (new Set(al).size !== al.length) fail(`${f}: duplicate hreflang in ${loc}`); } }
if (new Set(locs).size !== locs.length) fail(`sitemap: ${locs.length - new Set(locs).size} duplicate <loc>`);
let nh = 0; for (const f of walk(DOCS).filter((x) => x.endsWith('.html'))) { const t = fs.readFileSync(f, 'utf8'), rel = path.relative(DOCS, f); nh++;
  const ids = [...t.matchAll(/\sid="([^"]+)"/g)].map((x) => x[1]); const di = ids.filter((x, i) => ids.indexOf(x) !== i); if (di.length) fail(`${rel}: duplicate id ${[...new Set(di)].slice(0, 4)}`);
  const hl = [...t.matchAll(/<link[^>]*\brel="alternate"[^>]*\bhreflang="([^"]+)"/g)].map((x) => x[1]); const dh = hl.filter((x, i) => hl.indexOf(x) !== i); if (dh.length) fail(`${rel}: duplicate hreflang ${[...new Set(dh)]}`);
  const h1 = (t.match(/<h1[\s>]/g) || []).length; if (h1 > 1) fail(`${rel}: ${h1} <h1>`); }
console.log(`static: ${nh} html, ${locs.length} sitemap urls checked`);
if (!puppeteer || !chrome) { console.log('SKIP browser part: no puppeteer/Chrome'); process.exit(bad ? 1 : 0); }
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer((q, r) => { let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html'; const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; } r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); r.end(fs.readFileSync(f)); });
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok)); const base = `http://127.0.0.1:${srv.address().port}`;
const br = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const WIDTHS = [[360, 740], [768, 1024], [1366, 768], [1676, 900], [2560, 1200]];
const cat1 = fs.readdirSync(path.join(DOCS, 'jocuri', 'cat'))[0];
const PAGES = [['/', 'en'], ['/en/', 'en'], ['/ro/', 'ro'], ['/yi/', 'yi'], ['/de/', 'de'], ['/jocuri/', 'en'], ['/jocuri/chess.html', 'en'], ['/jocuri/66.html', 'ro'], ['/jocuri/cat/' + cat1, 'en'], ['/play/?g=chess', 'en'], ['/play/?g=chess&lang=yi', 'yi'], ['/redesign/', 'en'], ['/redesign/A/', 'en'], ['/redesign/B/', 'en'], ['/redesign/C/', 'en']];
const norm = (s) => s.replace(/\s+/g, ' ').trim();
// runs in the page: everything that is *visible* (laid out, not hidden, not an aria-hidden clone, not clipped out of its scroll container) is checked for repetition
const audit = () => {
  const out = []; const nrm = (s) => s.replace(/\s+/g, ' ').trim();
  const shown = (e) => { for (let x = e; x && x !== document.documentElement; x = x.parentElement) { const cs = getComputedStyle(x); if (cs.display === 'none' || cs.visibility === 'hidden' || x.hidden || x.getAttribute('aria-hidden') === 'true' && x.hasAttribute('data-clone') || x.inert || cs.contentVisibility === 'hidden') return false; } const r = e.getBoundingClientRect(); if (r.width <= 0 || r.height <= 0) return false;
    for (let p = e.parentElement; p && p !== document.documentElement; p = p.parentElement) { const cs = getComputedStyle(p); if (/(auto|scroll|hidden|clip)/.test(cs.overflowX + cs.overflowY)) { const pr = p.getBoundingClientRect(); if (r.right <= pr.left + 1 || r.left >= pr.right - 1 || r.bottom <= pr.top + 1 || r.top >= pr.bottom - 1) return false; } }
    return true; };
  // 1) duplicate ids
  const ids = [...document.querySelectorAll('[id]')].map((e) => e.id), dup = [...new Set(ids.filter((x, i) => ids.indexOf(x) !== i))]; if (dup.length) out.push('duplicate ids: ' + dup.slice(0, 6).join(','));
  // 2) language ribbon (landing): each language once among visible items; clones only in a one-row overflowing scroller
  const ul = document.querySelector('.lp-ribbon ul');
  if (ul) { const lis = [...ul.children], clones = lis.filter((l) => l.hasAttribute('data-clone')), real = lis.filter((l) => !l.hasAttribute('data-clone'));
    if (real.length !== 27) out.push(`ribbon: ${real.length} real items (want 27)`);
    const vis = lis.filter(shown), tx = vis.map((l) => nrm(l.textContent)), dt = tx.filter((x, i) => tx.indexOf(x) !== i); if (dt.length) out.push('ribbon: visible repeats ' + [...new Set(dt)].slice(0, 6).join(','));
    const cur = vis.filter((l) => l.querySelector('[aria-current]')); if (cur.length > 1) out.push(`ribbon: ${cur.length} highlighted (aria-current) items`);
    const aria = real.filter((l) => l.querySelector('[aria-current]')).length; if (aria > 1) out.push(`ribbon: ${aria} aria-current items in DOM`);
    if (clones.length) { const tops = new Set(lis.map((l) => Math.round(l.getBoundingClientRect().top))); if (ul.scrollWidth <= ul.clientWidth + 1 || tops.size > 1) out.push(`ribbon: ${clones.length} clones although the strip is not a one-row scroller (sw ${ul.scrollWidth} cw ${ul.clientWidth}, rows ${tops.size})`); }
    if (real.some((l) => !shown(l)) && !clones.length) { /* real items scrolled out are fine in a scroller */ }
    if (!clones.length && ul.scrollWidth <= ul.clientWidth + 1 && vis.length !== 27) out.push(`ribbon: strip fits but only ${vis.length}/27 languages are visible`); }
  // 3) categories carousel: same rule
  const tr = document.querySelector('#lp-track');
  if (tr) { const lis = [...tr.children], clones = lis.filter((l) => l.hasAttribute('data-clone')); const vis = lis.filter(shown), tx = vis.map((l) => nrm(l.textContent)), dt = tx.filter((x, i) => tx.indexOf(x) !== i); if (dt.length) out.push('carousel: visible repeats ' + [...new Set(dt)].slice(0, 6).join(','));
    if (clones.length && tr.scrollWidth <= tr.clientWidth + 1) out.push(`carousel: ${clones.length} clones although everything fits`); if (!clones.length && tr.scrollWidth <= tr.clientWidth + 1 && vis.length !== lis.length) out.push('carousel: fits but not all cards visible'); }
  // 4) visually repeated items inside one list / nav / group: same text AND same href (or same text, no href) among visible siblings
  for (const L of document.querySelectorAll('ul,ol,nav,[role=list],[role=tablist],[role=group],.chips,.tabs,select')) { if (L.closest('.lp-ribbon, #lp-track')) continue;
    const items = L.tagName === 'SELECT' ? [...L.options] : [...L.children]; if (items.length < 2) continue; const seen = new Map();
    for (const it of items) { if (L.tagName !== 'SELECT' && !shown(it)) continue; const t = nrm(it.textContent || it.value || ''); if (!t || t.length < 2) continue; const a = it.matches('a') ? it : it.querySelector('a'); const key = t + '|' + (a ? a.getAttribute('href') : '');
      if (seen.has(key)) out.push(`repeated item "${t.slice(0, 40)}" in <${L.tagName.toLowerCase()}${L.id ? '#' + L.id : L.className ? '.' + String(L.className).split(' ')[0] : ''}>`); seen.set(key, 1); } }
  // 5) the same link target twice inside one list (different text) and repeated links in one block of the main content
  for (const L of document.querySelectorAll('ul,ol')) { if (L.closest('.lp-ribbon, #lp-track')) continue; const hs = [...L.querySelectorAll(':scope > li a[href]')].filter(shown).map((a) => a.getAttribute('href')).filter((h) => h && !h.startsWith('#') && !/^javascript/.test(h)); const d = hs.filter((h, i) => hs.indexOf(h) !== i); if (d.length) out.push(`duplicate href ${[...new Set(d)][0]} in one list`); }
  // 6) adjacent duplicate headings / paragraphs / buttons (same text twice in a row)
  const blocks = [...document.querySelectorAll('h1,h2,h3,h4,p,button,summary,label')].filter(shown); for (let i = 1; i < blocks.length; i++) { const a = nrm(blocks[i - 1].textContent), b = nrm(blocks[i].textContent); if (a && a === b && a.length > 3 && blocks[i - 1].parentElement === blocks[i].parentElement) out.push(`adjacent repeat <${blocks[i].tagName.toLowerCase()}> "${a.slice(0, 50)}"`); }
  const hh = [...document.querySelectorAll('h1,h2')].filter(shown).map((h) => nrm(h.textContent)).filter(Boolean), dh = hh.filter((x, i) => hh.indexOf(x) !== i); if (dh.length) out.push('same h1/h2 text twice: ' + [...new Set(dh)].slice(0, 3).join(' | '));
  // 7) the same text twice inside one element (e.g. "Chess Chess" from two i18n strings)
  for (const e of document.querySelectorAll('h1,h2,h3,a,button,li,figcaption,summary')) { if (e.children.length > 6 || !shown(e)) continue; const t = nrm(e.textContent); const m = /^(.{3,}?)[\s·|:]+\1$/.exec(t); if (m) out.push(`text twice in <${e.tagName.toLowerCase()}> "${t.slice(0, 50)}"`); }
  return [...new Set(out)];
};
let nChecks = 0;
for (const [w, h] of WIDTHS) for (const [url, lang] of PAGES) {
  const pg = await br.newPage(); const touch = w < 800; await pg.setViewport({ width: w, height: h, deviceScaleFactor: 1, isMobile: touch, hasTouch: touch });
  try { await pg.goto(base + url, { waitUntil: 'load', timeout: 20000 }); } catch (e) { fail(`${url} @${w}: load ${e.message}`); await pg.close(); continue; }
  await wait(url === '/' || /^\/[a-z]{2,3}\/$/.test(url) ? 900 : 500); const tag = `${url} @${w}`;
  for (const m of await pg.evaluate(audit)) fail(`${tag}: ${m}`);
  if (/^\/([a-z]{2,3}\/)?$/.test(url)) { // resize on the same page: clones appear / disappear, never visible twice (also after switching language)
    for (const [w2] of [[w < 900 ? 1700 : 400], [w]]) { await pg.setViewport({ width: w2, height: h, deviceScaleFactor: 1, isMobile: w2 < 800, hasTouch: w2 < 800 }); await wait(500); for (const m of await pg.evaluate(audit)) fail(`${tag} -> resized ${w2}: ${m}`); }
    await pg.evaluate(() => { const a = document.querySelector('.lp-ribbon li:not([data-clone]):nth-child(3) a'); if (a) a.click(); }); await wait(700); for (const m of await pg.evaluate(audit)) fail(`${tag} after language click: ${m}`);
  }
  nChecks++; await pg.close();
}
await br.close(); srv.close(); console.log(`browser: ${nChecks} page/width combinations audited`);
if (bad) { console.log(`${bad} problem(s)`); process.exit(1); } console.log('OK: no visible repetition');
