// End-to-end check of docs/play with the REAL engine in headless Chrome (run in CI after tools/wasm/build.sh):
//   node tools/wasm/browser_e2e.mjs   (needs puppeteer-core and Chrome; exits 0 with SKIP if either is missing)
// Checks: all games listed, titles/rules arrive per language, the wasm is downloaded once (preload reused),
// only the needed language files are fetched, switching language works, a move can be played, no console errors.
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const DOCS = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'docs');
const req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch {} }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find(p => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
if (!fs.existsSync(path.join(DOCS, 'play', 'pkg'))) { console.log('FAIL: docs/play/pkg missing (run tools/wasm/build.sh first)'); process.exit(1); }
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.wasm': 'application/wasm', '.tsv': 'text/tab-separated-values; charset=utf-8', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer((q, r) => {
  let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html';
  const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; }
  r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); fs.createReadStream(f).pipe(r);
});
await new Promise(ok => srv.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${srv.address().port}`;
let bad = 0; const fail = m => { bad++; console.log('FAIL: ' + m); };
const browser = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox'] });
const pg = await browser.newPage(); const errs = [], reqs = [];
pg.on('pageerror', e => errs.push('pageerror: ' + e.message));
pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
pg.on('request', r => reqs.push(new URL(r.url()).pathname));
await pg.setBypassServiceWorker(true);
await pg.goto(base + '/play/?g=chess&lang=ru', { waitUntil: 'networkidle0', timeout: 120000 });
await pg.waitForFunction(() => document.querySelectorAll('#list button').length > 1000, { timeout: 60000 }).catch(() => {});
const info = () => pg.evaluate(() => ({ n: document.querySelectorAll('#list button').length, title: document.getElementById('gtitle').textContent, rules: document.getElementById('rules').textContent, welcome: document.getElementById('welcome').textContent }));
let i = await info();
if (i.n < 1000) fail('list: ' + i.n + ' ' + i.welcome);
if (!/Шахматы/.test(i.title)) fail('ru title: ' + i.title);
if (!/[А-Яа-я]{5}/.test(i.rules)) fail('ru rules not loaded: ' + i.rules.slice(0, 80));
const wasms = reqs.filter(p => p.endsWith('.wasm'));
if (wasms.length !== 1) fail('wasm requests: ' + wasms.join(','));
if (!reqs.includes('/play/pkg/lang/ru.t.tsv') || !reqs.includes('/play/pkg/lang/ru.r.tsv') || !reqs.includes('/play/pkg/lang/en.t.tsv')) fail('lang files not requested: ' + reqs.filter(p => p.includes('/lang/')));
if (reqs.some(p => /\/lang\/(de|fr)\./.test(p))) fail('unneeded language fetched');
await pg.select('#lang', 'de');
await pg.waitForFunction(() => /Schach/.test(document.getElementById('gtitle').textContent) || /Schach/.test(document.getElementById('list').textContent), { timeout: 30000 }).catch(() => fail('de titles not shown'));
await new Promise(r => setTimeout(r, 800));
i = await info();
if (!/Schach|Schach/.test(i.title)) fail('de title: ' + i.title);
if (!/[a-z]{4}/.test(i.rules) || /[А-Яа-я]{5}/.test(i.rules)) fail('de rules: ' + i.rules.slice(0, 80));
// play a move through the text box
await pg.type('#mv', 'e2e4'); await pg.click('#go'); await new Promise(r => setTimeout(r, 1500));
const log = await pg.evaluate(() => document.getElementById('log').textContent);
if (!/e2e4/i.test(log)) fail('move not logged: ' + log.slice(0, 120));
for (const e of errs.filter(e => !/favicon|404|sw\.js/i.test(e))) fail('console: ' + e);
await browser.close(); srv.close();
if (bad) { console.log(`FAIL: ${bad}`); process.exit(1); }
console.log('OK: browser_e2e (' + wasms[0] + ')');
