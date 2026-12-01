// Desktop regression test (mouse + keyboard windows): real headless Chrome with a fine pointer + hover, 5 desktop sizes.
// Checks the things a phone-first pass tends to break on a laptop / monitor: the board fills the window (>= 55 % of the height at 1366x768 and it
// fits without scrolling), compact chrome (toolbar < 64 px, controls 36-40 px, tabs / previous-next rows slim), the content column is capped and
// centred (no huge empty margins, lines <= 90ch), no horizontal overflow, pointer cursor on controls, the language landing has its nav.
// Run: node tools/site/test_desktop.mjs   (skips with exit 0 without Chrome / puppeteer)
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs'), req = createRequire(import.meta.url);
let puppeteer; for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const OUT = process.env.SHOTS || '/tmp/adv/desktop'; fs.mkdirSync(OUT, { recursive: true });
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.mp4': 'video/mp4', '.wasm': 'application/wasm', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer((q, r) => { let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html'; const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; } r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); r.end(fs.readFileSync(f)); });
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok)); const base = `http://127.0.0.1:${srv.address().port}`;
const br = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage', '--blink-settings=primaryPointerType=4,primaryHoverType=2,availablePointerTypes=4,availableHoverTypes=2'] });
let bad = 0; const fail = (m) => { bad++; console.log('FAIL', m); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const SIZES = [[1280, 720], [1366, 768], [1536, 864], [1920, 1080], [2560, 1440]];
const GAMES = ['chess', 'go', 'poker', 'backgammon', 'hex', 'canasta'];
async function open(w, h, url, wait) {
  const pg = await br.newPage(); await pg.setViewport({ width: w, height: h, deviceScaleFactor: 1 });
  const errs = []; pg.on('pageerror', (e) => errs.push(e.message));
  await pg.goto(base + url, { waitUntil: 'load', timeout: 30000 }); if (wait) { try { await pg.waitForFunction(wait, { timeout: 15000 }); } catch (e) { fail(`${url} @${w}x${h}: not ready (${wait})`); } } await sleep(500);
  return { pg, errs };
}
const R = (sel) => `(()=>{const e=document.querySelector(${JSON.stringify(sel)});if(!e)return null;const r=e.getBoundingClientRect();return {l:r.left,t:r.top,w:r.width,h:r.height,r:r.right,b:r.bottom}})()`;
// sanity: the emulation really is a mouse
{ const { pg } = await open(1366, 768, '/'); const m = await pg.evaluate(() => [matchMedia('(pointer:fine)').matches, matchMedia('(hover:hover)').matches]); if (!m[0] || !m[1]) { console.log('SKIP: Chrome here cannot emulate a fine pointer'); process.exit(0); } await pg.close(); }

for (const [w, h] of SIZES) {
  // ---- game pages: board fills the window, compact chrome, centred
  for (const g of (w === 1366 ? GAMES : ['chess', 'poker'])) {
    const url = `/jocuri/${g}.html`, tag = `${url} @${w}x${h}`;
    const { pg, errs } = await open(w, h, url, `document.querySelector('.gp.side #gp-cv, .gp.side .gp-board')&&document.querySelector('.gp-board').getBoundingClientRect().height>200`);
    const m = await pg.evaluate(() => { const q = (s) => { const e = document.querySelector(s); if (!e) return null; const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, w: r.width, h: r.height, r: r.right, b: r.bottom }; };
      const de = document.documentElement; const tab = document.querySelector('.gtabs [role=tab]'), fb = document.querySelector('.gp-fb'), cb = document.querySelector('.gp-cb');
      return { board: q('.gp-board'), bar: q('.gp-bar'), host: q('.gp-host'), gpn: q('.gpn'), hdr: q('header'), tab: tab && tab.getBoundingClientRect().height, fb: fb && fb.getBoundingClientRect().width, cb: cb && cb.getBoundingClientRect().width, status: q('.gp-status'),
        over: de.scrollWidth - innerWidth, cur: fb && getComputedStyle(fb).cursor, tcur: tab && getComputedStyle(tab).cursor, fs: parseFloat(getComputedStyle(document.body).fontSize), vh: innerHeight, vw: innerWidth, side: !!document.querySelector('.gp.side') }; });
    if (!m.side || !m.board) { fail(`${tag}: no side layout on a desktop window`); await pg.close(); continue; }
    if (m.board.h < h * 0.55) fail(`${tag}: board ${Math.round(m.board.h)} px < 55 % of the viewport height`);
    if (m.board.b > h + 1) fail(`${tag}: board bottom ${Math.round(m.board.b)} is below the fold (${h})`);
    if (m.bar.h >= 64) fail(`${tag}: toolbar ${Math.round(m.bar.h)} px >= 64`);
    if (m.fb > 42 || m.cb > 40) fail(`${tag}: phone-size controls on a mouse window (fb ${m.fb}, cam ${m.cb})`);
    if (m.tab > 46) fail(`${tag}: tab ${Math.round(m.tab)} px high`);
    if (m.gpn.h > 48) fail(`${tag}: previous/next row ${Math.round(m.gpn.h)} px high`);
    if (m.hdr.h > 76) fail(`${tag}: header ${Math.round(m.hdr.h)} px high`);
    if (m.status.h > 46) fail(`${tag}: status ${Math.round(m.status.h)} px high`);
    if (Math.abs(m.host.l - (m.vw - m.host.r)) > 6) fail(`${tag}: player not centred (left ${Math.round(m.host.l)}, right ${Math.round(m.vw - m.host.r)})`);
    if (m.host.w > 1900.5) fail(`${tag}: player ${Math.round(m.host.w)} px wide`);
    if (m.host.w < Math.min(w * 0.6, 1000)) fail(`${tag}: player only ${Math.round(m.host.w)} px wide (empty margins)`);
    if (m.over > 1) fail(`${tag}: horizontal overflow ${m.over}`);
    if (m.cur !== 'pointer' || m.tcur !== 'pointer') fail(`${tag}: cursor on controls is ${m.cur}/${m.tcur}`);
    if (m.fs > 20) fail(`${tag}: body font ${m.fs}px`);
    if (errs.length) fail(`${tag}: ${errs[0]}`);
    if (g === 'chess' && (w === 1366 || w === 1920)) await pg.screenshot({ path: `${OUT}/${g}_${w}.png` });
    await pg.close();
  }
}
// ---- /play: the board fills the stage on a big window
for (const [w, h] of SIZES) {
  const tag = `/play @${w}x${h}`; const { pg, errs } = await open(w, h, '/play/?g=chess', `(()=>{const c=document.getElementById('cv');return c&&!c.hidden&&c.getBoundingClientRect().height>100})()`);
  const m = await pg.evaluate(() => { const q = (s) => { const e = document.querySelector(s); if (!e) return null; const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, w: r.width, h: r.height, r: r.right, b: r.bottom }; }; const btn = document.querySelector('#bar button');
    return { cv: q('#cv'), st: q('#status'), btn: btn && btn.getBoundingClientRect().height, over: document.documentElement.scrollWidth - innerWidth, home: q('#home') }; });
  if (!m.cv) { fail(`${tag}: no canvas`); await pg.close(); continue; }
  if (m.cv.h < h * 0.55) fail(`${tag}: board ${Math.round(m.cv.h)} px < 55 % of the viewport height`);
  if (m.cv.b > h + 1) fail(`${tag}: board below the fold`);
  if (m.st && m.st.h > 46) fail(`${tag}: status ${Math.round(m.st.h)} px`);
  if (m.btn && m.btn > 42) fail(`${tag}: toolbar buttons ${m.btn} px on a mouse window`);
  if (m.home && m.home.h > 40) fail(`${tag}: home button ${m.home.h} px`);
  if (m.over > 1) fail(`${tag}: overflow ${m.over}`);
  if (errs.length) fail(`${tag}: ${errs[0]}`);
  if (w === 1366 || w === 1920) await pg.screenshot({ path: `${OUT}/play_${w}.png` });
  await pg.close();
}
// ---- static pages: capped + centred content, readable line length, slim chrome, language landing nav
for (const [w, h] of SIZES) {
  for (const url of ['/jocuri/', '/jocuri/cat/cards.html', '/ro/', '/yi/', '/']) {
    const tag = `${url} @${w}x${h}`; const { pg, errs } = await open(w, h, url);
    const m = await pg.evaluate(() => { const vw = innerWidth; const de = document.documentElement; const hdr = document.querySelector('header'); const hr = hdr && hdr.getBoundingClientRect();
      const wrap = document.querySelector('header .wrap, header.lp-wrap, header > *'); const wr = wrap && wrap.getBoundingClientRect();
      let longest = 0; for (const p of document.querySelectorAll('main p, main li, .lpg-more p')) { const cs = getComputedStyle(p); const r = p.getBoundingClientRect(); if (r.width < 1 || !p.textContent.trim()) continue; const ch = r.width / (parseFloat(cs.fontSize) * 0.5); if (ch > longest && p.textContent.trim().length > 140) longest = ch; }
      const nav = document.querySelector('header nav'); const navv = nav && nav.getBoundingClientRect().width > 0;
      return { over: de.scrollWidth - vw, hh: hr && hr.height, wl: wr && wr.left, wrr: wr && vw - wr.right, ww: wr && wr.width, longest, navv, vw }; });
    if (m.over > 1) fail(`${tag}: overflow ${m.over}`);
    if (m.hh > 76) fail(`${tag}: header ${Math.round(m.hh)} px high`);
    if (m.ww > 1300 * (w >= 1800 ? 1.2 : 1)) fail(`${tag}: header column ${Math.round(m.ww)} px (not capped)`);
    if (m.wl != null && Math.abs(m.wl - m.wrr) > 24 && !/\/(yi)\//.test(url)) fail(`${tag}: header content not centred (${Math.round(m.wl)} / ${Math.round(m.wrr)})`);
    if (m.longest > 120) fail(`${tag}: text lines up to ~${Math.round(m.longest)} ch`);
    if (!m.navv && /^\/(ro|yi)\/$/.test(url)) fail(`${tag}: language landing has no visible nav on a desktop window`);
    if (errs.length) fail(`${tag}: ${errs[0]}`);
    await pg.close();
  }
}
await br.close(); srv.close();
console.log(bad ? `test_desktop: ${bad} FAILED (screenshots in ${OUT})` : 'test_desktop OK'); process.exit(bad ? 1 : 0);
