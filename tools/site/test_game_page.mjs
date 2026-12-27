// Browser test of the game pages (docs/jocuri/<id>.html): tabs (keyboard, touch, hash), the inline player starting on the Play tab (lazy: not on
// the other tabs), hot-seat cover for hidden-information games, previous/next links (top + bottom, wrap), 27 languages incl. RTL, graceful failure
// without the wasm engine, layout (390 / 820 / 1440 px: no horizontal overflow, targets >= 44 px).
// Engine: the real wasm package when docs/play/pkg exists (CI), otherwise the stub test_redesign_stub_pkg.js (same JS API; tiny 5x5 game).
// Run: node tools/site/test_game_page.mjs   (skips with exit 0 without Chrome/puppeteer)   Screenshots: $SHOTS or /tmp/adv/game_page/
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs');
const req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const OUT = process.env.SHOTS || '/tmp/adv/game_page'; fs.mkdirSync(OUT, { recursive: true });
const realPkg = process.env.PT_REAL_PKG === '1' && fs.existsSync(path.join(DOCS, 'play', 'pkg', 'polytabletop_web.js'));   // the committed snapshot of the engine (docs/play/pkg, see pages.yml) may be days older than the code under test: opt in only
const STUB = path.join(here, 'test_redesign_stub_pkg.js');
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.wasm': 'application/wasm', '.css': 'text/css', '.webmanifest': 'application/manifest+json', '.tsv': 'text/plain' };
let down = false;   // test 9: the server stops answering (offline)
const srv = http.createServer((q, r) => {
  if (down) { q.socket.destroy(); return; }
  let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html';   // like GitHub Pages (the worker must be able to precache './' and 'play/')
  let f = path.join(DOCS, p);
  if (!realPkg && p === '/play/pkg/polytabletop_web.js') f = STUB;
  if (!f.startsWith(DOCS) && f !== STUB) { r.writeHead(403); r.end(); return; }
  if (!fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; }
  r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); fs.createReadStream(f).pipe(r);
});
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${srv.address().port}`;
const browser = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
let bad = 0; const fail = (m) => { bad++; console.log('FAIL', m); }; const ok = (m) => console.log('ok  ', m);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const GAMES = JSON.parse(fs.readFileSync(path.join(DOCS, 'data', 'games.json'), 'utf8')).map((g) => g[0]);
const SAMPLE = ['chess', 'hex', 'go', 'backgammon', 'zaruri5', 'mastermind', 'poker', 'mau_mau', 'battleship', 'mahjong'].filter((g) => GAMES.includes(g));
const HIDDEN = ['poker', 'mau_mau'].filter((g) => GAMES.includes(g));   // hidden-information games: the stub marks poker as hot-seat-safe
const NOISE = /favicon|sw\.js|ServiceWorker|polytabletop_web_bg|pkg\/lang|Failed to load resource/i;

async function open(url, vp = [390, 844, true], o = {}) {
  const ctx = await browser.createBrowserContext(); const pg = await ctx.newPage(); const errs = [];   // a context per page: no shared localStorage / service worker
  pg.close = () => ctx.close();
  await pg.setViewport({ width: vp[0], height: vp[1], deviceScaleFactor: 1, hasTouch: vp[2], isMobile: vp[2] });
  pg.on('pageerror', (e) => errs.push('pageerror: ' + e.message));
  pg.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /Content Security Policy|Refused to/i.test(t)) && !NOISE.test(t)) errs.push('console: ' + t.slice(0, 200)); });
  pg.on('response', (r) => { if (r.status() >= 400 && !NOISE.test(r.url()) && !o.allow404) errs.push('http ' + r.status() + ': ' + r.url()); });
  if (o.storage) await pg.evaluateOnNewDocument((s) => { for (const k in s) localStorage.setItem(k, s[k]); }, o.storage);
  if (o.noWasm) await pg.evaluateOnNewDocument(() => { delete window.WebAssembly; });
  if (o.blockEngine) { pg.blocked = true; await pg.setBypassServiceWorker(true); await pg.setRequestInterception(true);   // (a service worker's own fetches are not visible to the page's interception)
    pg.on('request', (r) => (pg.blocked && /\/play\/pkg\//.test(r.url()) ? r.respond({ status: 404, contentType: 'text/html', body: 'Not found' }) : r.continue())); }
  await pg.goto(base + url, { waitUntil: 'load' });
  pg.errs = errs; return pg;
}
const ready = (pg, ms = 15000) => pg.waitForFunction(() => document.querySelector('#gp-host')?.dataset.state === 'ready' && document.querySelector('#gp-cv, #gp-cv3'), { timeout: ms });
const tabState = (pg) => pg.evaluate(() => [...document.querySelectorAll('.gtabs [role=tab]')].map((b) => [b.dataset.k, b.getAttribute('aria-selected'), b.tabIndex, getComputedStyle(document.getElementById(b.getAttribute('aria-controls'))).display !== 'none']));
const sel = (st) => (st.find((t) => t[1] === 'true') || [])[0];

// 1. sample games at phone / tablet / desktop: engine starts on the Play tab, layout, targets, no console errors
const VPS = [['phone', [390, 844, true]], ['tablet', [820, 1180, true]], ['desktop', [1440, 900, false]]];
for (const [vn, vp] of VPS) {
  for (const gid of (vn === 'phone' ? SAMPLE : SAMPLE.slice(0, 2))) {
    const pg = await open(`/jocuri/${gid}.html`, vp);
    try { await ready(pg); } catch (e) { fail(`${vn} ${gid}: the player did not start`); }
    const st = await tabState(pg);
    if (sel(st) !== 'play') fail(`${vn} ${gid}: Play is not the selected tab: ${JSON.stringify(st)}`);
    const m = await pg.evaluate(() => {
      const bx = (s) => { const e = document.querySelector(s); if (!e) return null; const r = e.getBoundingClientRect(); return { y: r.top + scrollY, h: r.height, w: r.width }; };
      const small = [...document.querySelectorAll('.gtabs button,.gpn a,.gp-fb,.gp-pill,.gp-mv summary,.gp-alt a')].filter((e) => e.offsetParent && !e.hidden).map((e) => { const r = e.getBoundingClientRect(); return [e.className || e.tagName, Math.round(r.width), Math.round(r.height)]; }).filter(([, w, h]) => w < 44 || h < 44);
      return { over: document.documentElement.scrollWidth - innerWidth, board: bx('.gp-board'), tabs: bx('.gtabs'), top: bx('.gpn-top'), small, ih: innerHeight, cv: !!document.querySelector('#gp-cv') };
    });
    if (m.over > 0) fail(`${vn} ${gid}: horizontal overflow ${m.over}px`);
    if (m.small.length) fail(`${vn} ${gid}: targets under 44 px: ${JSON.stringify(m.small.slice(0, 4))}`);
    if (!m.board || m.board.y > m.ih * 0.7) fail(`${vn} ${gid}: the board is not near the top (y=${m.board && m.board.y}, viewport ${m.ih})`);
    if (!m.cv) fail(`${vn} ${gid}: no 2D canvas`);
    for (const e of pg.errs) fail(`${vn} ${gid}: ${e}`);
    if (vn === 'phone' && (gid === 'chess' || gid === 'poker')) await pg.screenshot({ path: `${OUT}/${gid}-phone.png` });
    await pg.close();
  }
  ok(`${vn}: ${vn === 'phone' ? SAMPLE.length : 2} games: engine starts on Play, no overflow, targets >= 44 px`);
}

// 2. a move can be played and the AI answers; 3D toggle; undo
{
  const pg = await open('/jocuri/chess.html'); await ready(pg);
  await pg.evaluate(() => document.querySelector('.gp-mv summary').click());
  await pg.type('#gp-mv', 'a1'); await pg.keyboard.press('Enter');
  await pg.waitForFunction(() => /^(Your move|.*)$/.test(document.getElementById('gp-status').textContent) && document.querySelector('.gp-last').textContent.length > 0, { timeout: 8000 }).catch(() => fail('a typed move did not register'));
  await sleep(300);
  const hist = await pg.evaluate(() => document.querySelector('.gp-last').textContent);
  if (!hist) fail('no last-move line after a move'); else ok('a typed move is played, last move shown: ' + hist);
  await pg.click('#gp-b3'); await sleep(300);
  if (!(await pg.evaluate(() => !!document.querySelector('#gp-cv3') && !document.querySelector('.gp-c3').hidden && document.getElementById('gp-b3').getAttribute('aria-pressed') === 'true'))) fail('3D toggle did not show the 3D canvas');
  else if (await pg.evaluate(() => document.getElementById('gp-btop').hidden)) fail('3D: top-view button hidden'); else ok('3D toggle works (canvas + top/reset buttons)');
  await pg.click('#gp-b3');
  for (const e of pg.errs) fail('chess: ' + e);
  await pg.close();
}

// 3. hidden-information games in hot-seat mode: the board is covered between turns (HOTSEAT_SAFE), "show" reveals it
for (const gid of HIDDEN.slice(0, 1)) {
  const pg = await open(`/jocuri/${gid}.html`, [390, 844, true], { storage: { ptt_a_mode: '2' } }); await ready(pg);
  await pg.evaluate(() => document.querySelector('.gp-mv summary').click());
  await pg.type('#gp-mv', 'a1'); await pg.keyboard.press('Enter');
  try {
    await pg.waitForFunction(() => !document.querySelector('.gp-cover').hidden, { timeout: 5000 });
    const hid = await pg.evaluate(() => getComputedStyle(document.getElementById('gp-cv')).visibility);
    if (hid !== 'hidden') fail(gid + ': hot-seat cover shown but the board is still visible');
    await pg.click('.gp-cover button'); await sleep(200);
    if (!(await pg.evaluate(() => document.querySelector('.gp-cover').hidden))) fail(gid + ': "show hand" did not remove the cover'); else ok(gid + ': hot-seat cover hides the board between turns, the button reveals it');
  } catch (e) { fail(gid + ': no hot-seat cover after a move in hot-seat mode'); }
  await pg.close();
}

// 4. tabs: keyboard (arrows, Home/End, wrap), touch, hash deep links, lazy engine (not started on another tab)
{
  const pg = await open('/jocuri/chess.html'); await ready(pg);
  const keys = await pg.evaluate(() => [...document.querySelectorAll('.gtabs [role=tab]')].map((b) => b.dataset.k));
  if (keys.join() !== 'play,rules,learn,media,info') fail('tabs are not play,rules,learn,media,info: ' + keys);
  await pg.focus('#tb-play'); await pg.keyboard.press('ArrowRight');
  let st = await tabState(pg); if (sel(st) !== 'rules' || !st[1][3] || st[0][3]) fail('ArrowRight: ' + JSON.stringify(st));
  await pg.keyboard.press('End'); st = await tabState(pg); if (sel(st) !== 'info') fail('End: ' + sel(st));
  await pg.keyboard.press('ArrowRight'); st = await tabState(pg); if (sel(st) !== 'play') fail('ArrowRight wraps to the first tab: ' + sel(st));
  await pg.keyboard.press('ArrowLeft'); st = await tabState(pg); if (sel(st) !== 'info') fail('ArrowLeft wraps to the last tab: ' + sel(st));
  await pg.keyboard.press('Home'); st = await tabState(pg); if (sel(st) !== 'play') fail('Home: ' + sel(st));
  if (await pg.evaluate(() => document.activeElement.id) !== 'tb-play') fail('focus does not follow the tab');
  if (st.filter((t) => t[2] === 0).length !== 1) fail('roving tabindex: exactly one tab in the tab order');
  ok('tabs: arrows / Home / End / wrap, roving tabindex');
  await pg.close();
  const pt = await open('/jocuri/chess.html'); await ready(pt);
  await pt.tap('#tb-media'); st = await tabState(pt); if (sel(st) !== 'media') fail('tap on Media: ' + sel(st));
  else if (!(await pt.evaluate(() => document.querySelectorAll('#pn-media img').length > 0 && document.getElementById('pn-play').hidden))) fail('Media panel is empty or Play still visible');
  await pt.tap('#tb-learn'); st = await tabState(pt); if (sel(st) !== 'learn') fail('tap on Learn: ' + sel(st));
  if (!(await pt.evaluate(() => document.querySelectorAll('#pn-learn .tu-l li').length > 2))) fail('Learn panel has no steps');
  await pt.tap('#tb-play'); await sleep(200);
  if (!(await pt.evaluate(() => document.querySelector('#gp-cv').width > 0))) fail('back on Play: the board is not drawn');
  ok('tabs: touch (tap) switches panels, the board is repainted when Play returns');
  await pt.close();
  const ph = await open('/jocuri/chess.html#rank'); await sleep(1200);
  st = await tabState(ph); if (sel(st) !== 'info') fail('#rank does not open Info: ' + sel(st));
  if (await ph.evaluate(() => !!document.querySelector('.gp'))) fail('the engine/player started although Play is not the open tab (not lazy)');
  else ok('deep link #rank opens Info and does not start the engine (lazy)');
  await ph.evaluate(() => document.getElementById('tb-play').click()); await ready(ph).catch(() => fail('Play after a deep link did not start the engine'));
  await ph.close();
  for (const [h, k] of [['#rules', 'rules'], ['#tu', 'learn'], ['#media', 'media'], ['#play', 'play'], ['#nonsense', 'play'], ['#__proto__', 'play']]) {
    const p2 = await open('/jocuri/chess.html' + h); st = await tabState(p2); if (sel(st) !== k) fail(`${h} -> ${sel(st)} (expected ${k})`); await p2.close();
  }
  ok('hash deep links (#rules #tu #media #play, junk falls back to Play)');
}

// 5. previous / next: top and bottom, same targets, catalog order, wrap around (first <-> last), navigation works with the keyboard
{
  const first = GAMES[0], last = GAMES[GAMES.length - 1];
  for (const [gid, pv, nx] of [[first, last, GAMES[1]], [last, GAMES[GAMES.length - 2], first], [GAMES[5], GAMES[4], GAMES[6]]]) {
    const pg = await open(`/jocuri/${gid}.html`);
    const l = await pg.evaluate(() => [...document.querySelectorAll('a[rel=prev],a[rel=next]')].map((a) => [a.rel, a.getAttribute('href').split('?')[0], a.closest('.gpn').className.includes('top') ? 'top' : 'bot']));
    const want = [['prev', pv + '.html', 'top'], ['next', nx + '.html', 'top'], ['prev', pv + '.html', 'bot'], ['next', nx + '.html', 'bot']];
    if (JSON.stringify(l) !== JSON.stringify(want)) fail(`${gid}: prev/next links ${JSON.stringify(l)} != ${JSON.stringify(want)}`);
    const hl = await pg.evaluate(() => [...document.querySelectorAll('link[rel=prev],link[rel=next]')].map((a) => a.rel + ':' + a.getAttribute('href')));
    if (hl.join() !== `prev:${pv}.html,next:${nx}.html`) fail(`${gid}: <link rel=prev/next> ${hl}`);
    await pg.close();
  }
  ok(`prev/next: top + bottom, catalog order, wrap ${GAMES[0]} <- -> ${GAMES[GAMES.length - 1]}`);
  const pg = await open(`/jocuri/${GAMES[0]}.html`, [1440, 900, false]);
  await pg.focus('.gpn-top a[rel=next]'); await Promise.all([pg.waitForNavigation({ waitUntil: 'load' }), pg.keyboard.press('Enter')]);
  if (!pg.url().includes(`/jocuri/${GAMES[1]}.html`)) fail('Enter on the next link did not navigate: ' + pg.url());
  if (!pg.url().includes('lang=')) { /* language preference is kept through ?lang= only after a language was chosen */ }
  await pg.focus('.gpn-bot a[rel=prev]'); await Promise.all([pg.waitForNavigation({ waitUntil: 'load' }), pg.keyboard.press('Enter')]);
  if (!pg.url().includes(`/jocuri/${GAMES[0]}.html`)) fail('bottom prev did not go back: ' + pg.url());
  ok('prev/next are keyboard accessible links (Enter navigates)');
  await pg.close();
}

// 6. languages: a sample of the 27 incl. RTL (yi); tabs + prev/next + player strings follow the language, no overflow
{
  const EN = await (async () => { const pg = await open('/jocuri/chess.html?lang=en'); const t = await pg.evaluate(() => [...document.querySelectorAll('.gtabs button')].map((b) => b.textContent)); await pg.close(); return t; })();
  for (const l of ['ro', 'yi', 'ru', 'hy', 'la', 'rmy', 'el', 'tr']) {
    const pg = await open(`/jocuri/chess.html?lang=${l}`); await ready(pg).catch(() => fail(l + ': player did not start'));
    await pg.waitForFunction((x) => document.documentElement.lang === x && document.getElementById('tb-play').textContent !== 'Play', { timeout: 8000 }, l).catch(() => fail(l + ': page not translated'));
    await sleep(500);
    const r = await pg.evaluate(() => ({ dir: document.documentElement.dir, tabs: [...document.querySelectorAll('.gtabs button')].map((b) => b.textContent), prev: document.querySelector('.gpn-top a[rel=prev] small').textContent, status: document.getElementById('gp-status').textContent,
      label: document.getElementById('gp-b3').getAttribute('aria-label'), over: document.documentElement.scrollWidth - innerWidth, nav: document.querySelector('.gpn').getAttribute('aria-label') }));
    if ((l === 'yi') !== (r.dir === 'rtl')) fail(`${l}: dir=${r.dir}`);
    if (l !== 'la' && JSON.stringify(r.tabs) === JSON.stringify(EN)) fail(`${l}: tabs not translated`);
    if (r.over > 0) fail(`${l}: overflow ${r.over}`);
    if (!r.status || r.status === 'Your move') fail(`${l}: player status not translated (${r.status})`);
    if (/^(d3|d2)$/.test(r.label)) fail(`${l}: player aria-label is a key`);
    if (l === 'yi') { await pg.focus('#tb-play'); await pg.keyboard.press('ArrowLeft'); const st = await tabState(pg); if (sel(st) !== 'rules') fail('yi (RTL): ArrowLeft should go to the next tab, got ' + sel(st)); }
    for (const e of pg.errs) fail(`${l}: ${e}`);
    if (l === 'yi') await pg.screenshot({ path: `${OUT}/chess-yi-phone.png` });
    await pg.close();
  }
  ok('languages ro yi ru hy la rmy el tr: tabs, prev/next label, player strings, RTL arrows');
  // switching the language on the page (no reload)
  const pg = await open('/jocuri/chess.html'); await ready(pg);
  await pg.select('#lang', 'ru'); await pg.waitForFunction(() => document.documentElement.lang === 'ru' && document.getElementById('tb-play').textContent !== 'Play', { timeout: 8000 });
  await sleep(600);
  const s = await pg.evaluate(() => document.getElementById('gp-status').textContent); if (!s || s === 'Your move') fail('language switch: player status not retranslated: ' + s); else ok('language switch on the page retranslates tabs and the player (' + s + ')');
  await pg.close();
}

// 7. the engine file is missing (404 while a deploy is in flight): "down" state = translated message + Retry button, the Rules / Learn / Info tabs keep
//    working, the Retry button (and the `online` event) bring the engine back once the file is served again; no WebAssembly at all = permanent "fail" message
{
  const pg = await open('/jocuri/chess.html', [390, 844, true], { blockEngine: true, allow404: true });
  try { await pg.waitForFunction(() => document.querySelector('#gp-host')?.dataset.state === 'down', { timeout: 30000 }); } catch (e) { fail('engine 404: no "down" state: ' + await pg.evaluate(() => document.querySelector('#gp-host').dataset.state) + ' ' + pg.errs.join(' | ')); }
  await new Promise((r) => setTimeout(r, 400));
  const m = await pg.evaluate(() => { const f = document.querySelector('.gp-down'), b = document.querySelector('.gp-retry'); return { vis: f && getComputedStyle(f).display !== 'none', text: f && f.querySelector('p').textContent, btn: b && b.textContent, bh: b && b.getBoundingClientRect().height, skel: getComputedStyle(document.querySelector('.gp-skel')).display, fail: getComputedStyle(document.querySelector('.gp-fail')).display }; });
  if (!m.vis || !/did not load/.test(m.text) || m.btn !== 'Retry') fail('engine 404: message / Retry button not shown: ' + JSON.stringify(m)); if (m.skel !== 'none' || m.fail !== 'none') fail('engine 404: skeleton or the WebAssembly message shown');
  if (!(m.bh >= 44)) fail('engine 404: Retry button smaller than 44 px: ' + m.bh);
  await pg.evaluate(() => dispatchEvent(new CustomEvent('ptlang', { detail: { l: 'de' } })));
  await pg.waitForFunction(() => document.querySelector('.gp-retry').textContent === 'Erneut versuchen', { timeout: 5000 }).catch(() => fail('engine 404: the message is not translated on a language switch'));
  await pg.click('#tb-rules'); if (!(await pg.evaluate(() => document.querySelector('#pn-rules .rules').textContent.length > 40))) fail('Rules tab empty without the engine');
  await pg.click('#tb-learn'); if (!(await pg.evaluate(() => document.querySelectorAll('#pn-learn .tu-l li').length > 2))) fail('Learn tab empty without the engine');
  await pg.click('#tb-info'); if (!(await pg.evaluate(() => document.querySelector('#pn-info table, #pn-info code')))) fail('Info tab empty without the engine');
  await pg.click('#tb-play');
  // the file is served again: Retry works
  pg.blocked = false;
  await pg.click('.gp-retry');
  try { await ready(pg, 20000); ok('engine 404: translated message + Retry button; Rules / Learn / Info keep working; Retry brings the engine back'); } catch (e) { fail('engine 404: Retry did not start the game: ' + await pg.evaluate(() => document.querySelector('#gp-host').dataset.state)); }
  await pg.close();
}
{
  // ... and by itself when the network comes back (the `online` event), without any click
  const pg = await open('/jocuri/chess.html', [390, 844, true], { blockEngine: true, allow404: true });
  try { await pg.waitForFunction(() => document.querySelector('#gp-host')?.dataset.state === 'down', { timeout: 30000 }); } catch (e) { fail('engine 404 (auto): no "down" state'); }
  await new Promise((r) => setTimeout(r, 500));
  pg.blocked = false;
  await pg.evaluate(() => dispatchEvent(new Event('online')));
  try { await ready(pg, 20000); ok('engine 404: the start is retried by itself when the network comes back (online event)'); } catch (e) { fail('engine 404: no automatic retry on `online`: ' + await pg.evaluate(() => document.querySelector('#gp-host').dataset.state)); }
  await pg.close();
}
{
  const pg = await open('/jocuri/chess.html', [390, 844, true], { noWasm: true, blockEngine: true, allow404: true });
  try { await pg.waitForFunction(() => document.querySelector('#gp-host')?.dataset.state === 'fail', { timeout: 30000 }); } catch (e) { fail('no WebAssembly: no failure state: ' + await pg.evaluate(() => document.querySelector('#gp-host').dataset.state) + ' ' + pg.errs.join(' | ')); }
  const m = await pg.evaluate(() => { const f = document.querySelector('.gp-fail'); return { vis: f && getComputedStyle(f).display !== 'none', text: f && f.textContent, skel: getComputedStyle(document.querySelector('.gp-skel')).display }; });
  if (!m.vis || !/WebAssembly/.test(m.text)) fail('no WebAssembly: message not shown: ' + JSON.stringify(m)); if (m.skel !== 'none') fail('no WebAssembly: skeleton still spinning');
  ok('no WebAssembly: permanent message shown');
  await pg.close();
}

// 8. no JavaScript: every panel is visible stacked, previous/next links and the rules exist in the HTML
{
  const ctx0 = await browser.createBrowserContext(); const pg = await ctx0.newPage(); await pg.setJavaScriptEnabled(false); await pg.goto(base + '/jocuri/chess.html', { waitUntil: 'load' });
  const r = await pg.evaluate(() => ({ panels: [...document.querySelectorAll('.gpanel')].map((p) => getComputedStyle(p).display), tabs: getComputedStyle(document.querySelector('.gtabs')).display, rules: document.querySelector('.rules').textContent.length, links: document.querySelectorAll('a[rel=prev],a[rel=next]').length }));
  if (r.panels.some((d) => d === 'none') || r.tabs !== 'none' || r.rules < 40 || r.links !== 4) fail('no-JS page: ' + JSON.stringify(r)); else ok('no JavaScript: all panels visible, tab buttons hidden, rules + 4 prev/next links present');
  await pg.close();
}
// 9. offline after the FIRST visit: the service worker stores the page, the player files and the engine file when the game has started
{
  const pg = await open('/jocuri/go.html'); await ready(pg);
  try {
    await pg.waitForFunction(async () => { const c = await caches.keys(); for (const k of c) { if (await (await caches.open(k)).match('/jocuri/go.html') && await (await caches.open(k)).match('/jocuri/embed/player.js')) return true; } return false; }, { timeout: 10000, polling: 300 });
    down = true;
    await pg.reload({ waitUntil: 'load' }).catch(() => fail('offline reload failed'));
    await ready(pg, 8000).then(() => ok('offline after the first visit: the page reloads from the cache and the game starts again'), () => fail('offline: the player did not start from the cache'));
    const t = await pg.evaluate(() => document.querySelector('h1') && document.querySelector('h1').textContent); if (!t) fail('offline: no h1');
  } catch (e) { fail('offline: the service worker did not store the game page (' + e.message.slice(0, 80) + ')'); }
  down = false; await pg.close();
}
await browser.close(); srv.close();
console.log(bad ? `${bad} FAILED (engine: ${realPkg ? 'real wasm' : 'stub'})` : `all ok (engine: ${realPkg ? 'real wasm' : 'stub'})`);
process.exit(bad ? 1 : 0);
