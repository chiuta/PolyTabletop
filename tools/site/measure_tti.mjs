// Measurement tool (not a test): node tools/site/measure_tti.mjs <docs dir> </play/ | /redesign/A/ | /jocuri/chess.html ...> [runs]
// OV=<dir> env: files served in front of docs (a stand-in play/pkg/ with a 2.69 MB incompressible .wasm is needed: see PERF notes in tools/site/test_perf_hints.py).
//  Slow 3G (500kbps/400ms RTT) headless Chrome, wasm stand-in 2.69 MB incompressible
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import zlib from 'node:zlib'; import { createRequire } from 'node:module';
const req = createRequire(import.meta.url); const puppeteer = (() => { for (const m of ['puppeteer-core', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { return req(m); } catch (e) {} } throw new Error('puppeteer-core missing'); })();
const DOCS = process.argv[2], OV = process.env.OV || '/tmp/adv/r3/ov', P = process.argv[3], RUNS = +(process.argv[4] || 3);
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.wasm': 'application/wasm', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer((q, r) => {
  let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html';
  let f = path.join(OV, p); if (!fs.existsSync(f) || fs.statSync(f).isDirectory()) f = path.join(DOCS, p);
  if (!fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; }
  const ext = path.extname(f), h = { 'Content-Type': MIME[ext] || 'application/octet-stream', 'Cache-Control': 'max-age=600' };
  let b = fs.readFileSync(f);
  if (/\.(html|js|json|css|svg)$/.test(f) && /gzip/.test(q.headers['accept-encoding'] || '')) { b = zlib.gzipSync(b, { level: 6 }); h['Content-Encoding'] = 'gzip'; }
  h['Content-Length'] = b.length; r.writeHead(200, h); r.end(b);
});
await new Promise(ok => srv.listen(0, '127.0.0.1', ok)); const base = `http://127.0.0.1:${srv.address().port}`;
const br = await puppeteer.launch({ executablePath: '/usr/bin/google-chrome', headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
const res = [];
for (let i = 0; i < RUNS; i++) {
  const ctx = await br.createBrowserContext(); const pg = await ctx.newPage(); const c = await pg.createCDPSession();
  await c.send('Network.enable'); await c.send('Network.setCacheDisabled', { cacheDisabled: true });
  await c.send('Network.emulateNetworkConditions', { offline: false, latency: 400, downloadThroughput: 500 * 1024 / 8, uploadThroughput: 500 * 1024 / 8 });
  let bytes = 0, reqs = 0; c.on('Network.loadingFinished', e => { bytes += e.encodedDataLength; }); c.on('Network.requestWillBeSent', () => reqs++);
  await pg.setViewport({ width: 390, height: 844, deviceScaleFactor: 2, isMobile: true });
  await pg.evaluateOnNewDocument(() => {
    window.__m = { dom: 0, last: 0, list: 0 }; const t0 = () => performance.now();
    new MutationObserver(() => { window.__m.last = t0(); { const g = document.getElementById('gp-host'); if (g && g.dataset.state === 'ready' && !window.__m.ready) window.__m.ready = t0(); } if (!window.__m.list) { const n = document.querySelectorAll('li,a[href*="g/"],[data-id],button').length; if (n >= 40) window.__m.list = t0(); } })
      .observe(document, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['data-state'] });
  });
  const t = Date.now(); await pg.goto(base + P, { waitUntil: 'load', timeout: 180000 });
  const tLoad = Date.now() - t;
  // wait for 'interactive': play -> #welcome text changed from loading; else list rendered. Max 120 s
  const t1 = Date.now(); let ok = false;
  while (Date.now() - t < 150000) {
    ok = await pg.evaluate(() => { if (document.getElementById('gp-host')) return !!window.__m.ready; const w = document.getElementById('welcome'); return w ? !/…|\.\.\./.test(w.textContent) && window.__m.list > 0 : window.__m.list > 0; });
    if (ok) break; await new Promise(r => setTimeout(r, 250));
  }
  const tti = ok ? await pg.evaluate(() => window.__m.ready || window.__m.list) : -1;   // game page: the inline player is ready (data-state=ready on #gp-host)
  const perf = await pg.evaluate(() => { const o = {}; for (const e of performance.getEntriesByType('paint')) o[e.name] = Math.round(e.startTime); const n = performance.getEntriesByType('navigation')[0]; o.dcl = Math.round(n.domContentLoadedEventEnd); return o; });
  res.push({ fcp: perf['first-contentful-paint'], dcl: perf.dcl, load: tLoad, tti: Math.round(tti), kb: Math.round(bytes / 1024), reqs });
  await ctx.close();
}
const med = k => res.map(r => r[k]).sort((a, b) => a - b)[Math.floor(res.length / 2)];
console.log(P, JSON.stringify(res)); console.log('MEDIAN', P, 'FCP', med('fcp'), 'DCL', med('dcl'), 'load', med('load'), 'TTI', med('tti'), 'KB', med('kb'), 'reqs', med('reqs'));
await br.close(); srv.close();
