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
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.mp4': 'video/mp4', '.webmanifest': 'application/manifest+json', '.xml': 'application/xml' };
let deploy = 0;   // > 0: sw.js as a later deploy would publish it (other bytes)
const srv = http.createServer((q, r) => {
  let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html';
  if (p === '/sw.js' && deploy) { r.writeHead(200, { 'Content-Type': MIME['.js'] }); r.end(fs.readFileSync(path.join(DOCS, 'sw.js'), 'utf8') + `// deploy ${deploy}\n`); return; }
  const f = path.join(DOCS, p);
  // this test drives the engine through fakes: the committed snapshot of the real engine (docs/play/pkg) is not served
  if (p.startsWith('/play/pkg/')) { r.writeHead(404); r.end('nf'); return; }
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) {   // like GitHub Pages: docs/404.html with status 404
    const nf = path.join(DOCS, '404.html');
    if (/\.(html?|\/)$/.test(q.url.split('?')[0]) && fs.existsSync(nf)) { r.writeHead(404, { 'Content-Type': MIME['.html'] }); fs.createReadStream(nf).pipe(r); return; }
    r.writeHead(404); r.end('nf'); return; }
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
  // the engine is retried with backoff first (engine_retry.js, ~11 s), then the message + a translated Retry button appear
  await pg.waitForSelector('.pt-eng-down button', { timeout: 40000 }).catch(() => {});
  const w = await pg.evaluate(() => document.getElementById('welcome').textContent);
  if (!/WebAssembly/.test(w)) fail('/play fără wasm: mesaj lipsă: ' + w);
  const rb = await pg.evaluate(() => { const b = document.querySelector('.pt-eng-down button'); return b && [b.textContent, b.getBoundingClientRect().height, document.querySelector('.pt-eng-down p').textContent.slice(0, 20)]; });
  if (!rb || rb[0] !== 'Reîncearcă' || rb[1] < 44) fail('/play fără wasm: butonul Reîncearcă lipsește / nu e tradus / e sub 44 px: ' + JSON.stringify(rb));
  if (await pg.evaluate(() => window.__x)) fail('XSS /play');
  await pg.close(); }
const FAKE = `export default async function(){}
export function set_ai(){}
export function games_json(){return JSON.stringify([{id:'a"b',title:'<img src=x onerror="window.__x=1">',cat:'<svg onload="window.__x=1">'},{id:"x'y",title:'Normal',cat:'abstract'}])}
export function rules_text(){return '<img src=x onerror="window.__x=1">'}
export class Match{constructor(){this.t=0} render(){return '<b>x</b>'} outcome(){return ''} moves(){return JSON.stringify(['"><img src=x onerror="window.__x=1">',"a'b"])} ai_turn(){return false} to_move(){return 1} play(m){return m} scene_json(){throw new Error('no scene')} scene_reset(){}}`;
// 3a. /play: the engine is 404 for a while (deploy in flight), then served: the Retry button starts it
{ const pg = await page({ noStorage: true }); await pg.setBypassServiceWorker(true); await pg.setRequestInterception(true);
  let served = false;
  pg.on('request', r => r.url().includes('/pkg/polytabletop_web.js') ? (served ? r.respond({ status: 200, contentType: 'text/javascript', body: FAKE }) : r.respond({ status: 404, contentType: 'text/html', body: 'nf' })) : r.continue());
  await pg.goto(base + '/play/?lang=en', { waitUntil: 'networkidle0' });
  await pg.waitForSelector('.pt-eng-down button', { timeout: 40000 }).catch(() => fail('/play 404: no Retry button'));
  served = true;
  await pg.click('.pt-eng-down button').catch(() => {});
  await pg.waitForFunction(() => document.querySelectorAll('#list button').length === 2 && !document.querySelector('.pt-eng-down'), { timeout: 20000 }).catch(() => fail('/play: Retry did not start the engine'));
  await pg.close(); }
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
// 3b. pagini mici + date la cerere: rankings/GAMES din data/*.json, lista /jocuri/ din jocuri/list/<lang>.json, pagini de categorie, 404
const sleep = ms => new Promise(r => setTimeout(r, ms));
for (const f of ['index.html', 'jocuri/index.html']) if (fs.statSync(path.join(DOCS, f)).size > 150000) fail(`${f} > 150 KB`);
{ const pg = await page(); const seen = []; pg.on('request', r => seen.push(r.url().replace(base, '')));
  await pg.goto(base + '/?lang=en', { waitUntil: 'networkidle0' });
  if (seen.some(u => u.includes('data/rank.json'))) fail('home: rank.json cerut înainte să fie nevoie');
  if (!seen.some(u => u.includes('data/games.json'))) fail('home: games.json necerut');
  await pg.click('#rankings-europe'); await sleep(700);
  const n = await pg.evaluate(() => [document.querySelectorAll('#rkp-europe tbody tr').length, document.querySelectorAll('#rkp-world tbody tr').length, document.getElementById('rkp-europe').hidden]);
  if (n[0] !== 100 || n[1] !== 100 || n[2]) fail('home: topurile nu s-au încărcat la click: ' + n);
  for (const e of rel(pg.errs)) fail('home lazy: ' + e);
  await pg.close(); }
{ const pg = await page(); await pg.goto(base + '/?lang=ro#rankings-romania', { waitUntil: 'networkidle0' }); await sleep(500);
  const n = await pg.evaluate(() => [document.querySelectorAll('#rkp-romania tbody tr').length, document.getElementById('rkp-romania').hidden, document.querySelector('#rk-tabs [aria-selected=true]').id, document.querySelector('#rk-h').textContent]);
  if (n[0] !== 100 || n[1] || n[2] !== 'rankings-romania') fail('home: #rankings-romania: ' + n);
  await pg.close(); }
{ const pg = await page(); const seen = []; pg.on('request', r => seen.push(r.url().replace(base, '')));
  await pg.goto(base + '/jocuri/', { waitUntil: 'networkidle0' });
  const st = await pg.evaluate(() => ({ cats: document.querySelectorAll('#cats section').length, links: document.querySelectorAll('#cats a[data-id]').length, hidden: document.getElementById('glist').hidden, h2: document.querySelectorAll('#cats h2').length }));
  if (st.cats !== 14 || st.h2 !== 14 || st.links < 100 || !st.hidden) fail('jocuri/: structura statică ' + JSON.stringify(st));
  if (seen.some(u => u.includes('/list/'))) fail('jocuri/: lista completă încărcată fără nevoie');
  await pg.type('#q', 'schach'); await sleep(900);
  const r = await pg.evaluate(() => ({ n: document.querySelectorAll('#glist li').length, t: [...document.querySelectorAll('#glist a.n')].map(a => a.textContent), cats: document.getElementById('cats').hidden, c: document.getElementById('count').textContent }));
  if (!seen.some(u => u.includes('/list/en.json'))) fail('jocuri/: list/en.json necerut la căutare');
  if (!r.cats || !r.t.includes('Chess')) fail('jocuri/: căutarea cross-language schach -> Chess: ' + JSON.stringify(r).slice(0, 200));
  await pg.evaluate(() => { document.getElementById('q').value = ''; document.getElementById('q').dispatchEvent(new Event('input')); }); await sleep(300);
  await pg.evaluate(() => [...document.querySelectorAll('#chips button')][5].click()); await sleep(500);
  const c2 = await pg.evaluate(() => [document.querySelectorAll('#glist li').length, document.getElementById('glist').hidden]);
  if (c2[1] || c2[0] < 10 || c2[0] > 150) fail('jocuri/: filtrarea pe categorie ' + c2);
  for (const e of rel(pg.errs)) fail('jocuri/: ' + e);
  await pg.close(); }
{ const pg = await page(); await pg.goto(base + '/jocuri/?q=chess&lang=de', { waitUntil: 'networkidle0' }); await sleep(600);
  const n = await pg.evaluate(() => [document.getElementById('q').value, document.querySelectorAll('#glist li').length, document.documentElement.lang]);
  if (n[0] !== 'chess' || n[1] < 1 || n[2] !== 'de') fail('jocuri/?q=: ' + n);
  await pg.close(); }
{ const pg = await page(); await pg.goto(base + '/jocuri/cat/dice.html?lang=ro', { waitUntil: 'networkidle0' }); await sleep(600);
  const n = await pg.evaluate(async () => { const L = await (await fetch('/jocuri/list/ro.json')).json(); const m = {}; L.g.forEach(g => m[g[0]] = g[3]); const as = [...document.querySelectorAll('#glist a[data-id]')]; return [as.length, as.filter(a => a.textContent === m[a.dataset.id]).length, document.title, document.querySelector('h1').textContent, document.querySelector('.bc a').href]; });
  if (n[0] < 50 || n[0] !== n[1]) fail('cat/dice: titluri ro nelocalizate ' + n);
  if (!n[2].includes('Zaruri') || n[3] !== 'Zaruri') fail('cat/dice: titlu/h1 ro ' + n);
  if (!n[4].endsWith('/index.html?lang=ro')) fail('cat/dice: link acasă ' + n[4]);
  for (const e of rel(pg.errs)) fail('cat/dice: ' + e);
  await pg.close(); }
{ const pg = await browser.newPage(); await pg.evaluateOnNewDocument(() => { Object.defineProperty(navigator, 'languages', { get: () => ['fr-CH', 'en'] }); });
  const r = await pg.goto(base + '/jocuri/nu/exista/deloc.html', { waitUntil: 'networkidle0' });
  if (!r || r.status() !== 404) fail('404: status ' + (r && r.status()));
  const h = await pg.evaluate(() => [document.getElementById('t').textContent, document.documentElement.lang, document.getElementById('lp').getAttribute('href')]);
  if (h[0] !== 'Page introuvable' || h[1] !== 'fr' || h[2] !== '/play/?lang=fr') fail('404: ' + h);
  await pg.type('#q', 'chess'); await pg.keyboard.press('Enter'); await pg.waitForFunction(() => location.pathname === '/jocuri/', { timeout: 5000 }).catch(() => {});
  await sleep(700);
  const u = await pg.evaluate(() => [location.pathname + location.search, document.querySelectorAll('#glist li').length]);
  if (u[0] !== '/jocuri/?lang=fr&q=chess' || u[1] < 1) fail('404: căutarea ' + u);
  await pg.close(); }
// 3c. new deploy: the worker waits, the bar offers "Update", nothing reloads before the click; "Later" lasts until a newer version
{ const ctx = await (browser.createBrowserContext || browser.createIncognitoBrowserContext).call(browser), pg = await ctx.newPage();
  const bar = () => pg.evaluate(() => { const b = document.querySelector('#fff-upd-bar'); return b && [b.lang, ...[...b.querySelectorAll('button')].map(x => x.textContent)].join('|'); });
  const newDeploy = async () => { deploy++; await pg.evaluate(async () => { await (await navigator.serviceWorker.ready).update(); }); };
  await pg.goto(base + '/?lang=ro', { waitUntil: 'networkidle0' }); await pg.evaluate(() => navigator.serviceWorker.ready);
  await pg.reload({ waitUntil: 'networkidle0' });
  if (await bar()) fail('update: bara apare fără versiune nouă');
  await newDeploy(); await pg.waitForSelector('#fff-upd-bar', { timeout: 10000 }).catch(() => {});
  if (await bar() !== 'ro|Actualizează|Mai târziu') fail('update: bara: ' + await bar());
  await pg.click('#fff-upd-bar button:nth-of-type(2)');
  await pg.goto(base + '/jocuri/chess.html?lang=yi', { waitUntil: 'networkidle0' }); await sleep(500);
  if (await bar()) fail('update: „Later” nu ține la pagina următoare');
  await newDeploy(); await pg.waitForSelector('#fff-upd-bar', { timeout: 10000 }).catch(() => {});
  if (!/^yi\|/.test(await bar() || '')) fail('update: bara în yi: ' + await bar());
  await pg.evaluate(() => { window.__old = 1; }); await sleep(500);
  if (!await pg.evaluate(() => window.__old === 1)) fail('update: pagina s-a reîncărcat fără clic');
  await Promise.all([pg.waitForNavigation({ timeout: 10000 }).catch(() => null), pg.click('#fff-upd-bar button')]); await sleep(700);
  const st = await pg.evaluate(async () => { const r = await navigator.serviceWorker.ready; return [window.__old === 1, !!r.waiting, !!document.querySelector('#fff-upd-bar')]; });
  if (st.join() !== 'false,false,false') fail('update: după clic [pagina veche, worker în așteptare, bară] = ' + st);
  deploy = 0; await ctx.close(); }
// 4. service worker: cache versionat, offline = pagina din cache / fallback, fără HTML în loc de JSON
{ const pg = await page(); await pg.goto(base + '/', { waitUntil: 'networkidle0' });
  await pg.evaluate(() => navigator.serviceWorker.ready); await pg.goto(base + '/jocuri/chess.html', { waitUntil: 'networkidle0' });
  await new Promise(r => setTimeout(r, 500));
  const keys = await pg.evaluate(() => caches.keys());
  if (keys.length !== 1 || !/^polytabletop-[0-9a-f]{10}\.u[0-9a-f]{8}$/.test(keys[0])) fail('nume cache: ' + keys);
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
