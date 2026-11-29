// Test în browser headless real (Chrome + puppeteer-core), fără rețea externă: CSP, XSS, localStorage invalid/blocat, wasm lipsă, titluri lazy.
// Rulare: node tools/site/test_browser.mjs   (sare cu cod 0 dacă nu există Chrome sau puppeteer)
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs');
const req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer']) { try { puppeteer = req(m); break; } catch (e) {} }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find(p => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: fără puppeteer/Chrome'); process.exit(0); }
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webmanifest': 'application/manifest+json', '.xml': 'application/xml' };
const srv = http.createServer((q, r) => {
  let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html';
  const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; }
  r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); fs.createReadStream(f).pipe(r);
});
await new Promise(ok => srv.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${srv.address().port}`;
const browser = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
let bad = 0; const fail = m => { bad++; console.log('FAIL', m); };
const XSS = [`<img src=x onerror="window.__x=1">`, `"'><svg onload="window.__x=1">`, `</script><script>window.__x=1</script>`, `javascript:window.__x=1`];
async function page(opts = {}) {
  const pg = await browser.newPage(); const errs = [];
  pg.on('pageerror', e => errs.push('pageerror: ' + e.message));
  pg.on('console', m => { const t = m.text(); if (/Content Security Policy|Refused to/i.test(t)) errs.push('csp: ' + t.slice(0, 160)); });
  if (opts.noStorage) await pg.evaluateOnNewDocument(() => { Object.defineProperty(window, 'localStorage', { get() { throw new DOMException('denied', 'SecurityError'); } }); });
  if (opts.storage) await pg.evaluateOnNewDocument(s => { for (const k in s) localStorage.setItem(k, s[k]); }, opts.storage);
  pg.errs = errs; return pg;
}
const rel = (e, name) => e.filter(x => !/favicon|404|Failed to load resource|sw\.js|ServiceWorker/i.test(x));

// 1. pagina principală: 27 limbi, URL-uri ostile, localStorage blocat/invalid
for (const url of ['/', '/?lang=ro', '/?lang=<img src=x onerror=window.__x=1>', '/?lang=%22%27%3E%3Csvg%20onload%3Dwindow.__x%3D1%3E', '/?lang=yi', '/?lang=xx#rankings-<img src=x onerror=window.__x=1>']) {
  for (const o of [{}, { noStorage: true }, { storage: { 'pt-lang': XSS[0], 'pt-theme': XSS[1] } }]) {
    const pg = await page(o); await pg.goto(base + url, { waitUntil: 'networkidle0' });
    if (await pg.evaluate(() => window.__x)) fail(`XSS executat pe ${url}`);
    const n = await pg.evaluate(() => document.querySelectorAll('#glist li').length);
    if (n < 100) fail(`${url} ${JSON.stringify(o)}: lista are ${n} jocuri`);
    for (const e of rel(pg.errs)) fail(`${url} ${JSON.stringify(o)}: ${e}`);
    await pg.close();
  }
}
{ // titluri lazy: ro apare după fetch; căutarea în altă limbă încarcă titles_all
  const pg = await page(); await pg.goto(base + '/?lang=ro', { waitUntil: 'networkidle0' });
  const t = await pg.evaluate(() => [...document.querySelectorAll('#glist a.n')].map(a => a.textContent));
  if (!t.includes('Șah')) fail('titlurile ro nu s-au încărcat lazy');
  await pg.type('#q', 'Schach'); await new Promise(r => setTimeout(r, 800));
  const k = await pg.evaluate(() => [...document.querySelectorAll('#glist a.n')].map(a => a.textContent));
  if (!k.includes('Șah')) fail('căutarea cross-language (Schach -> Șah) nu merge');
  await pg.close();
}
{ const pg = await page(); await pg.goto(base + '/?lang=yi', { waitUntil: 'networkidle0' });
  if (await pg.evaluate(() => document.documentElement.dir) !== 'rtl') fail('yi fără dir=rtl'); await pg.close(); }
// 2. pagini de joc: lang ostil
for (const url of ['/jocuri/chess.html', '/jocuri/chess.html?lang=<img src=x onerror=window.__x=1>', '/jocuri/chess.html?lang=la', '/jocuri/chess.html?lang=yi']) {
  const pg = await page({ noStorage: url.includes('la') }); await pg.goto(base + url, { waitUntil: 'networkidle0' });
  if (await pg.evaluate(() => window.__x)) fail('XSS ' + url);
  for (const e of rel(pg.errs)) fail(`${url}: ${e}`);
  await pg.close();
}
// 3. /play: wasm lipsește -> mesaj, fără excepții; apoi wasm fals cu titluri/categorii/id-uri ostile
{ const pg = await page({ noStorage: true }); await pg.goto(base + '/play/?g=<img src=x onerror=window.__x=1>&lang=ro', { waitUntil: 'networkidle0' });
  const w = await pg.evaluate(() => document.getElementById('welcome').textContent);
  if (!/WebAssembly/.test(w)) fail('/play fără wasm: mesaj lipsă: ' + w);
  if (await pg.evaluate(() => window.__x)) fail('XSS /play');
  await pg.close(); }
const FAKE = `export default async function(){}
export function set_ai(){}
export function games_json(){return JSON.stringify([{id:'a"b',title:'<img src=x onerror="window.__x=1">',cat:'<svg onload="window.__x=1">'},{id:"x'y",title:'Normal',cat:'abstract'}])}
export function rules_text(){return '<img src=x onerror="window.__x=1">'}
export class Match{constructor(){this.t=0} render(){return '<b>x</b>'} outcome(){return ''} moves(){return JSON.stringify(['"><img src=x onerror="window.__x=1">',"a'b"])} ai_turn(){return false} to_move(){return 1} play(m){return m} scene_json(){throw new Error('no scene')} scene_reset(){}}`;
for (const o of [{}, { noStorage: true }, { storage: { ptt_3d: XSS[0], ptt_lang: XSS[1], ptt_gfx: 'zzz', ptt_anim: '{}', ptt_hc: '[' } }]) {
  const pg = await page(o); await pg.setBypassServiceWorker(true); await pg.setRequestInterception(true);
  pg.on('request', r => r.url().includes('/pkg/polytabletop_web.js') ? r.respond({ status: 200, contentType: 'text/javascript', body: FAKE }) : r.continue());
  await pg.goto(base + '/play/?g=' + encodeURIComponent('a"b') + '&lang=en', { waitUntil: 'networkidle0' });
  await new Promise(r => setTimeout(r, 300));
  const info = await pg.evaluate(() => ({ x: window.__x, list: document.querySelectorAll('#list button').length, imgs: document.querySelectorAll('#list img,#moves img,#log img,#list svg').length, title: document.getElementById('gtitle').textContent }));
  if (info.x) fail('XSS /play cu wasm fals ' + JSON.stringify(o));
  if (info.list !== 2 || info.imgs) fail('/play lista: ' + JSON.stringify(info) + ' ' + JSON.stringify(pg.errs));
  for (const e of rel(pg.errs)) fail('/play ' + JSON.stringify(o) + ': ' + e);
  await pg.close();
}
// 4. service worker: cache versionat, offline = pagina din cache / fallback, fără HTML în loc de JSON
{ const pg = await page(); await pg.goto(base + '/', { waitUntil: 'networkidle0' });
  await pg.evaluate(() => navigator.serviceWorker.ready); await pg.goto(base + '/jocuri/chess.html', { waitUntil: 'networkidle0' });
  await new Promise(r => setTimeout(r, 500));
  const keys = await pg.evaluate(() => caches.keys());
  if (keys.length !== 1 || !/^polytabletop-[0-9a-f]{10}$/.test(keys[0])) fail('nume cache: ' + keys);
  srv.closeAllConnections(); await new Promise(r => srv.close(r));   // serverul dispare: SW-ul trebuie să răspundă din cache (setOfflineMode nu afectează fetch-urile SW)
  const r1 = await pg.goto(base + '/jocuri/chess.html', { waitUntil: 'domcontentloaded' });
  if (!r1 || r1.status() !== 200 || !/chess|Chess|Șah/i.test(await pg.title())) fail('offline: pagina vizitată nu vine din cache');
  const r2 = await pg.goto(base + '/jocuri/nu-exista.html', { waitUntil: 'domcontentloaded' });
  if (!r2 || r2.status() !== 200) fail('offline: pagina necunoscută nu are fallback: ' + (r2 && r2.status()));
  const j = await pg.evaluate(async () => { try { const r = await fetch('/play/tut_nu.json'); return r.ok ? await r.text() : 'status ' + r.status; } catch (e) { return 'error'; } });
  if (/<html|<!doctype/i.test(j)) fail('offline: JSON înlocuit cu HTML');
  await pg.close(); }
await browser.close(); srv.closeAllConnections?.(); srv.close();
if (bad) { console.log(`FAIL: ${bad}`); process.exit(1); }
console.log('OK: test_browser');
