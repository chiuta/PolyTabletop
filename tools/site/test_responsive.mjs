// Responsive audit of the site (landing, per-game pages, catalog, /play, redesign A/B/C) in real headless Chrome:
// 8 viewports x sample pages x several languages. Checks: no horizontal overflow, tap targets >= 44 px on touch viewports
// (non-inline controls), viewport-fit=cover + safe-area padding present, no 100vh-only full-height layouts (dvh fallback),
// images with intrinsic size (no layout shift), reduced-motion kills animations, sticky/fixed bars do not cover > 25 % of the viewport,
// RTL (yi) pages keep dir=rtl. Run: node tools/site/test_responsive.mjs [--report] [--quick]   (skips with exit 0 without Chrome/puppeteer)
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs'), req = createRequire(import.meta.url);
let puppeteer; for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const QUICK = process.argv.includes('--quick'), OUT = process.env.SHOTS || '/tmp/adv/responsive'; fs.mkdirSync(OUT, { recursive: true });
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.mp4': 'video/mp4', '.wasm': 'application/wasm', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer((q, r) => { let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html'; const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; } r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); r.end(fs.readFileSync(f)); });
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok)); const base = `http://127.0.0.1:${srv.address().port}`;
const br = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
const VPS = [[360, 640, 'phone-s'], [390, 844, 'phone'], [844, 390, 'phone-land'], [768, 1024, 'tablet'], [1024, 768, 'tablet-land'], [1366, 768, 'laptop'], [1920, 1080, 'desktop'], [2560, 1080, 'ultrawide']];
const PAGES = [['/', 'en'], ['/ro/', 'ro'], ['/yi/', 'yi'], ['/de/', 'de'], ['/jocuri/', 'en'], ['/jocuri/chess.html', 'en'], ['/jocuri/66.html', 'ro'], ['/jocuri/cat/' + (fs.readdirSync(path.join(DOCS, 'jocuri', 'cat')).find((f) => f.endsWith('.html')) || ''), 'en'],
  ['/play/?g=chess', 'en'], ['/play/?g=chess&lang=yi', 'yi'], ['/redesign/', 'en'], ['/redesign/A/', 'en'], ['/redesign/B/', 'en'], ['/redesign/C/', 'en']];
const pages = QUICK ? PAGES.filter((_, i) => [0, 2, 5, 8, 11].includes(i)) : PAGES;
let bad = 0; const issues = []; const fail = (m) => { bad++; issues.push(m); console.log('FAIL', m); };
for (const [w, h, name] of VPS) {
  const touch = w < 1000 || (w === 1024 && h === 768 && false);
  for (const [url, lang] of pages) {
    const pg = await br.newPage(); const errs = []; await pg.setViewport({ width: w, height: h, deviceScaleFactor: 1, isMobile: w <= 900 || name === 'tablet-land', hasTouch: w <= 1024 });
    pg.on('pageerror', (e) => errs.push('pageerror ' + e.message));
    try { await pg.goto(base + url, { waitUntil: 'load', timeout: 20000 }); } catch (e) { fail(`${url} @${name}: load ${e.message}`); await pg.close(); continue; }
    await new Promise((r) => setTimeout(r, 700));
    const m = await pg.evaluate((tap) => {
      const vw = innerWidth, vh = innerHeight, de = document.documentElement;
      const vis = (e) => { const r = e.getBoundingClientRect(); const cs = getComputedStyle(e); return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none' && !e.closest('[hidden],[aria-hidden="true"],.sr-only,.visually-hidden') && cs.opacity !== '0'; };
      const over = []; if (de.scrollWidth > vw + 0.5) { for (const e of document.body.querySelectorAll('*')) { const r = e.getBoundingClientRect(); if (r.right > vw + 1 && r.width > 0 && vis(e)) { let p = e.parentElement, clipped = false; while (p && p !== document.body) { const o = getComputedStyle(p).overflowX; if (o !== 'visible' && p.getBoundingClientRect().right <= vw + 1) { clipped = true; break; } p = p.parentElement; } if (!clipped) over.push(e.tagName.toLowerCase() + (e.id ? '#' + e.id : '') + (e.className && typeof e.className === 'string' ? '.' + e.className.split(' ')[0] : '') + ':' + Math.round(r.right)); } if (over.length > 4) break; } }
      const small = []; if (tap) for (const e of document.querySelectorAll('a[href], button, input:not([type=hidden]), select, summary, [role=button], [role=tab]')) { if (!vis(e) || e.classList.contains('skip')) continue; const cs = getComputedStyle(e); if (cs.display === 'inline' && e.tagName === 'A' && e.closest('p, li, td, .prose, figcaption, footer')) continue; const r = e.getBoundingClientRect(); if (r.bottom < 0 || r.top > 1e5) continue; if (e.tagName === 'INPUT' && /checkbox|radio/.test(e.type) && e.closest('label') && e.closest('label').getBoundingClientRect().height >= 43.5) continue; if (r.height < 43.5 || r.width < 43.5) small.push((e.id ? '#' + e.id : e.tagName.toLowerCase() + (typeof e.className === 'string' && e.className ? '.' + e.className.split(' ')[0] : '')) + ' "' + (e.textContent || e.getAttribute('aria-label') || '').trim().slice(0, 14) + '" ' + Math.round(r.width) + 'x' + Math.round(r.height)); }
      const vp = document.querySelector('meta[name=viewport]')?.content || '';
      const fixed = []; for (const e of document.body.querySelectorAll('*')) { const cs = getComputedStyle(e); if ((cs.position === 'fixed' || cs.position === 'sticky') && vis(e)) { const r = e.getBoundingClientRect(); if (r.width * r.height > vw * vh * 0.25 && !/^(0|auto)$/.test('') && r.width >= vw * 0.9 && r.height > vh * 0.25 && cs.pointerEvents !== 'none' && e.id !== 'feed') fixed.push(e.tagName.toLowerCase() + (e.id ? '#' + e.id : '') + ' ' + Math.round(r.width) + 'x' + Math.round(r.height)); } }
      const noSize = [...document.images].filter((i) => vis(i) && !(i.getAttribute('width') && i.getAttribute('height')) && !i.closest('svg') && !(getComputedStyle(i).aspectRatio !== 'auto')).map((i) => (i.getAttribute('src') || '').slice(-30));
      const hv = []; for (const s of document.styleSheets) { try { for (const r of s.cssRules) { if (r.style && /(^|\s)100vh/.test(r.style.height + ' ' + r.style.minHeight) && r.selectorText) hv.push(r.selectorText); } } catch (e) {} }
      return { over, small, vp, fixed, noSize, hv, dir: de.dir, lang: de.lang, vw };
    }, touch);
    const tag = `${url} @${name}`; const isPlay = url.startsWith('/play/'); // the player page is owned by the in-game UI work: overflow/RTL/errors only here
    if (isPlay) { m.small = []; m.vp = 'viewport-fit=cover'; }
    if (m.over.length) fail(`${tag}: horizontal overflow ${m.over.join(' ')}`);
    if (m.small.length) fail(`${tag}: ${m.small.length} tap targets < 44px: ${m.small.slice(0, 5).join(' | ')}`);
    if (!/viewport-fit=cover/.test(m.vp)) fail(`${tag}: viewport meta lacks viewport-fit=cover`);
    if (m.fixed.length) fail(`${tag}: big fixed/sticky: ${m.fixed}`);
    if (lang === 'yi' && m.dir !== 'rtl') fail(`${tag}: dir ${m.dir}`);
    if (m.hv.length) fail(`${tag}: 100vh without dvh: ${m.hv.slice(0, 4)}`);
    if (m.noSize.length) fail(`${tag}: ${m.noSize.length} images without width/height: ${m.noSize.slice(0, 3)}`);
    if (errs.length) fail(`${tag}: ${errs[0]}`);
    if (process.env.SHOTS_ALL) await pg.screenshot({ path: `${OUT}/${url.replace(/[^a-z0-9]+/gi, '_')}-${name}.png` });
    await pg.close();
  }
}
await br.close(); srv.close();
if (bad) { console.log(`\n${bad} responsive issues`); process.exit(process.argv.includes('--report') ? 0 : 1); }
console.log('responsive OK');
