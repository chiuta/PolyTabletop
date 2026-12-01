// Browser test of the first page (docs/index.html) and the 27 landings (docs/<lang>/index.html): phone 390, tablet 820, desktop 1440.
// Checks: no console/page errors, no horizontal overflow, the 3D stage canvas paints (data-ready), 44 px targets in the hero/download/language grid,
// download card of the detected OS is highlighted, reduced-motion = no auto orbit (canvas hash stable) and no running animations, Yiddish is RTL,
// the 3D demo toggle works, language ribbon has 27 entries, text does not leak English (non-en pages differ from en in h1 / sub / FAQ).
// Run: node tools/site/test_landing.mjs   (skips with exit 0 without Chrome/puppeteer)   Screenshots: $SHOTS or /tmp/adv/landing
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs'), req = createRequire(import.meta.url);
let puppeteer; for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const OUT = process.env.SHOTS || '/tmp/adv/landing'; fs.mkdirSync(OUT, { recursive: true });
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer((q, r) => { let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html'; const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; } r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); r.end(fs.readFileSync(f)); });
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok)); const base = `http://127.0.0.1:${srv.address().port}`;
const br = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
const LANGS = 'en ro fr it es pt de hu sq hy bg hr cs el yi ru mk pl rmy sr sk tt tr uk rue eo la'.split(' ');
let bad = 0; const fail = (m) => { bad++; console.log('FAIL', m); };
async function open(url, w, h, opt = {}) {
  const pg = await br.newPage(); const errs = []; await pg.setViewport({ width: w, height: h, deviceScaleFactor: 1, isMobile: w < 500, hasTouch: w < 500 });
  if (opt.reduce) await pg.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
  if (opt.dark) await pg.emulateMediaFeatures([{ name: 'prefers-color-scheme', value: 'dark' }]);
  pg.on('pageerror', (e) => errs.push('pageerror ' + e.message)); pg.on('console', (m) => { if (m.type() === 'error' && !/404|favicon|sw\.js/.test(m.text())) errs.push('console ' + m.text()); });
  await pg.goto(base + url, { waitUntil: 'load' }); await pg.waitForFunction(() => document.querySelector('#lp-canvas')?.dataset.ready === '1', { timeout: 8000 }).catch(() => errs.push('canvas never painted'));
  return { pg, errs };
}
const metrics = (pg) => pg.evaluate(() => {
  const small = [...document.querySelectorAll('.lp-hero a, .lp-hero button, .lp-os a.lp-btn, .lp-langs a, .lp-ribbon a, .lp-q summary')].filter((e) => { const r = e.getBoundingClientRect(); return r.width && r.height && (r.height < 43.5 || r.width < 43.5) && getComputedStyle(e).display !== 'inline'; }).map((e) => e.textContent.trim().slice(0, 20) + ':' + Math.round(e.getBoundingClientRect().width) + 'x' + Math.round(e.getBoundingClientRect().height));
  return { over: document.documentElement.scrollWidth - innerWidth, small, h1: document.querySelectorAll('h1').length, rib: document.querySelectorAll('.lp-ribbon li:not([data-clone])').length, dir: document.documentElement.dir, sub: document.querySelector('.lp-sub')?.textContent, h1t: document.querySelector('.lp-h1t')?.textContent, q: document.querySelector('.lp-q summary')?.textContent };
});
const en = {};
for (const [w, h] of [[390, 844], [820, 1180], [1440, 900]]) {
  for (const l of (w === 390 ? LANGS : ['en', 'de', 'yi', 'hu', 'el'])) {
    const { pg, errs } = await open(`/${l}/`, w, h, { dark: l === 'yi' || l === 'ru' });
    const m = await metrics(pg);
    if (l === 'en') en[w] = m;
    if (m.over > 0) fail(`/${l}/ @${w}: horizontal overflow ${m.over}px`);
    if (m.small.length) fail(`/${l}/ @${w}: targets < 44 px: ${m.small.slice(0, 3)}`);
    if (m.h1 !== 1 || m.rib !== 27) fail(`/${l}/ @${w}: h1 ${m.h1} ribbon ${m.rib}`);
    if (m.dir !== (l === 'yi' ? 'rtl' : 'ltr')) fail(`/${l}/: dir ${m.dir}`);
    if (l !== 'en' && w === 390 && (m.sub === en[390]?.sub || m.h1t === en[390]?.h1t || m.q === en[390]?.q)) fail(`/${l}/: English leak in hero/FAQ`);
    if (errs.length) fail(`/${l}/ @${w}: ${errs.slice(0, 2)}`);
    if (['en', 'yi', 'de'].includes(l)) { await pg.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += 600) { scrollTo(0, y); await new Promise((r) => setTimeout(r, 60)); } scrollTo(0, 0); }); await pg.screenshot({ path: `${OUT}/${l}-${w}.png`, fullPage: true }); }
    await pg.close();
  }
}
{ // the app page: hero present, language ribbon switches in place, overflow, OS highlight
  const { pg, errs } = await open('/', 390, 844); const m = await metrics(pg);
  if (m.over > 0) fail(`/ @390: overflow ${m.over}`);
  await pg.click('.lp-ribbon a[data-lp-lang="de"]'); await new Promise((r) => setTimeout(r, 900));
  const s = await pg.evaluate(() => [document.documentElement.lang, document.querySelector('.lp-sub').textContent, document.querySelector('#lp-play').href]);
  if (s[0] !== 'de' || !/Tischspiele/.test(s[1]) || !/lang=de/.test(s[2])) fail('/: in-place language switch ' + s);
  await pg.click('.lp-ribbon a[data-lp-lang="yi"]'); await new Promise((r) => setTimeout(r, 900));
  if (await pg.evaluate(() => document.documentElement.dir) !== 'rtl') fail('/: yi not rtl');
  if (errs.length) fail('/: ' + errs.slice(0, 2)); await pg.close();
}
{ // OS highlight + random game + continue + 2D/3D toggle + motion button
  const pg = await br.newPage(); await pg.setUserAgent('Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120 Safari/537.36'); await pg.setViewport({ width: 1440, height: 900 });
  await pg.evaluateOnNewDocument(() => { try { localStorage.setItem('ptt_last', 'go'); } catch (e) {} });
  await pg.goto(base + '/fr/', { waitUntil: 'load' }); await new Promise((r) => setTimeout(r, 600));
  const r = await pg.evaluate(() => [document.querySelector('.lp-os.is-rec')?.dataset.os, document.querySelector('#lp-cont').hidden, document.querySelector('#lp-play').getAttribute('href'), document.querySelector('.lp-os[data-os=win] a').href]);
  if (r[0] !== 'win' || r[1] || !/g=go&lang=fr/.test(r[2]) || !/releases\/download\/v\d+\.\d+\.\d+\/polytabletop-v[\d.]+-windows-x86_64\.zip$/.test(r[3])) fail('OS/continue/download links ' + r);
  await pg.click('#lp-mot'); const calm = await pg.evaluate(() => [document.documentElement.classList.contains('lp-nomo'), document.querySelector('#lp-mot').getAttribute('aria-pressed')]);
  if (!calm[0] || calm[1] !== 'true') fail('motion toggle ' + calm);
  await pg.evaluate(() => document.querySelector('#lp-canvas2').scrollIntoView()); await new Promise((r) => setTimeout(r, 800));
  await pg.click('#lp-2d'); await new Promise((r) => setTimeout(r, 1200)); if (await pg.evaluate(() => document.querySelector('#lp-2d').getAttribute('aria-pressed')) !== 'true') fail('2D toggle');
  await pg.close();
}
{ // reduced motion: the canvas stays identical (no auto orbit) and the page-level animations are off
  const { pg } = await open('/en/', 1440, 900, { reduce: true }); const hash = () => pg.evaluate(() => { const c = document.querySelector('#lp-canvas'); return c.toDataURL().length + ':' + c.toDataURL().slice(-200); });
  await new Promise((r) => setTimeout(r, 1500)); const a = await hash(); await new Promise((r) => setTimeout(r, 1500)); const b = await hash(); if (a !== b) fail('reduced motion: canvas keeps changing');   // first wait lets late ResizeObserver redraws settle
  const an = await pg.evaluate(() => getComputedStyle(document.querySelector('.lp-orb')).animationName); if (an !== 'none') fail('reduced motion: orb animation ' + an); await pg.close();
}
await br.close(); srv.close(); if (bad) { console.log('FAIL: ' + bad); process.exit(1); } console.log('OK: test_landing');
