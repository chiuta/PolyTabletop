// Browser test of the redesign prototype B ("Palette"): loads the lobby + game pages in a real headless Chrome at phone / tablet / desktop,
// checks: no console/CSP errors, no 404s, no horizontal scroll, touch targets >= 44 px, the engine starts, a move is played by clicking the board,
// the AI answers, 2D/3D toggle + orbit + zoom, drawer (rules / ELI5), palette search (diacritics, cross-language), language switch (27, RTL yi), theme.
// Uses the real wasm engine when docs/play/pkg exists (built by the pages workflow); otherwise a tiny stub with the same JS API
// (tools/site/redesign_B_stub_engine.js). Screenshots go to /tmp/adv/redesign_B/ (or $SHOTS). Run: node tools/site/test_redesign_B.mjs
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs');
const SHOTS = process.env.SHOTS || '/tmp/adv/redesign_B'; fs.mkdirSync(SHOTS, { recursive: true });
const req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const REAL = process.env.PT_REAL_PKG === '1' && fs.existsSync(path.join(DOCS, 'play', 'pkg', 'polytabletop_web.js'));   // the committed snapshot of the engine (docs/play/pkg, see pages.yml) may be days older than the code under test: opt in only
const GAMES = JSON.parse(fs.readFileSync(path.join(DOCS, 'data', 'games.json'), 'utf8'));
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.webmanifest': 'application/manifest+json', '.css': 'text/css', '.wasm': 'application/wasm', '.md': 'text/plain' };
const srv = http.createServer((q, r) => {
  const p = decodeURIComponent(q.url.split('?')[0]);
  if (!REAL && p === '/play/pkg/polytabletop_web.js') {
    const src = fs.readFileSync(path.join(here, 'redesign_B_stub_engine.js'), 'utf8') + `\nset_games(${JSON.stringify(GAMES)});\n`;
    r.writeHead(200, { 'Content-Type': MIME['.js'] }); r.end(src); return;
  }
  let f = path.join(DOCS, p.endsWith('/') ? p + 'index.html' : p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; }
  r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); fs.createReadStream(f).pipe(r);
});
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${srv.address().port}`, B = base + '/redesign/B/';
// one browser per viewport: background tabs of a shared browser are throttled (no rAF / IntersectionObserver), so the viewports run in parallel browsers
const launch = () => puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage', '--enable-unsafe-swiftshader'] });
const browsers = {};
for (const k of ['phone', 'tablet', 'desktop']) browsers[k] = await launch();
let bad = 0, checks = 0; const fail = (m) => { bad++; console.log('FAIL', m); }; const ok = (c, m) => { checks++; if (!c) fail(m); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const VP = { phone: { width: 390, height: 844, deviceScaleFactor: 2, isMobile: true, hasTouch: true }, tablet: { width: 820, height: 1180, deviceScaleFactor: 2, isMobile: true, hasTouch: true }, desktop: { width: 1440, height: 900, deviceScaleFactor: 1 } };
const IGN = /favicon|sw\.js|ServiceWorker|apple-touch/i;
async function open(url, vp, init = {}, br = browsers[vp]) {
  const pg = await br.newPage(); await pg.setViewport(VP[vp]); const errs = [];
  pg.on('pageerror', (e) => errs.push('pageerror: ' + e.message));
  pg.on('console', (m) => { const t = m.text(); if (m.type() === 'error' || /Content Security Policy|Refused to/i.test(t)) errs.push('console: ' + t.slice(0, 200)); });
  pg.on('response', (r) => { if (r.status() >= 400 && !IGN.test(r.url())) errs.push(`HTTP ${r.status()} ${r.url()}`); });
  if (init.storage) await pg.evaluateOnNewDocument((s) => { for (const k in s) localStorage.setItem(k, s[k]); }, init.storage);
  await pg.goto(url, { waitUntil: 'domcontentloaded' });
  await pg.waitForFunction(() => document.body.dataset.ready, { timeout: 15000 });
  if (/\/g\//.test(url)) await pg.waitForFunction(() => document.body.dataset.engine, { timeout: 20000 });
  pg.errs = errs; return pg;
}
const noOverflow = (pg) => pg.evaluate(() => [document.documentElement.scrollWidth - innerWidth, document.body.scrollWidth - innerWidth, Math.max(...[...document.querySelectorAll('body *')].filter((e) => { const s = getComputedStyle(e); return s.position !== 'fixed' && e.offsetParent !== null; }).map((e) => 0))]);
async function targets(pg, label) {
  const small = await pg.evaluate(() => {
    const out = [];
    for (const e of document.querySelectorAll('button,a[href],input,select,summary,[role=tab],[tabindex="0"]')) {
      if (e.closest('.sr') || e.classList.contains('sr') || e.type === 'hidden') continue;
      let n = e; if (e.type === 'checkbox' || e.type === 'radio') n = e.closest('label') || e;
      const cs = getComputedStyle(n); if (cs.visibility === 'hidden' || cs.display === 'none') continue;
      let hid = false; for (let p = n; p; p = p.parentElement) { const c = getComputedStyle(p); if (c.visibility === 'hidden' || c.display === 'none' || c.opacity === '0') { hid = true; break; } }
      if (hid) continue;
      const r = n.getBoundingClientRect(); if (!r.width || !r.height) continue;
      if (e.tagName === 'CANVAS' || e.getAttribute('role') === 'application' || e.getAttribute('role') === 'tabpanel' || e.id === 'feed') continue;   // the board itself / scroll containers
      if (r.bottom < 0 || r.top > innerHeight || r.right < 0 || r.left > innerWidth) continue;
      if (Math.min(r.width, r.height) < 43.5) out.push((n.id || n.className || n.tagName) + ' ' + Math.round(r.width) + 'x' + Math.round(r.height));
    }
    return out;
  });
  ok(small.length === 0, `${label}: touch targets < 44px: ${small.slice(0, 6).join(', ')}`);
}
const shot = (pg, n) => pg.screenshot({ path: path.join(SHOTS, n + '.png') });
const px = (pg, sel) => pg.evaluate((s) => { const c = document.querySelector(s); const x = c.getContext('2d'); const d = x.getImageData(0, 0, c.width, c.height).data; let h = 0, nz = 0; for (let i = 0; i < d.length; i += 97) { h = (h * 31 + d[i]) | 0; if (d[i] !== d[0]) nz++; } return [h, nz]; }, sel);
async function tapAt(pg, vp, x, y) { if (VP[vp].hasTouch) await pg.touchscreen.tap(x, y); else await pg.mouse.click(x, y); }
// Real engine format: a hit zone is a SQUARE/CELL/BUTTON label; a move is the concatenation of the labels clicked in order ("e2e4" = e2 then e4;
// "fin" = one button). The zones of every square are present from the start, so the driver must click the legal moves' labels (read from the
// #mvl datalist the page fills from M.moves()), not hit zones in index order (that never completes a chess move on the real engine).
async function playMove2D(pg, vp) {
  const before = await pg.evaluate(() => +document.body.dataset.moves || 0);
  const centre = (label) => pg.evaluate((l) => { const c = document.getElementById('cv'); const S = c.__S; if (!S) return null; const h = S.hits.find((q) => (q.l || q.t) === l); if (!h) return null; const r = c.getBoundingClientRect(), k = r.width / S.w; const cx = h.s[0] === 'r' ? h.s[1] + h.s[3] / 2 : h.s[1], cy = h.s[0] === 'r' ? h.s[2] + h.s[4] / 2 : h.s[2]; return [r.left + cx * k, r.top + cy * k]; }, label);
  const seqOf = (m) => pg.evaluate((mv) => { const S = document.getElementById('cv').__S; if (!S) return null; const labels = S.hits.map((q) => q.l || q.t).filter(Boolean); const go = (rest) => { if (!rest) return []; for (const l of labels) if (rest.startsWith(l)) { const t = go(rest.slice(l.length)); if (t) return [l, ...t]; } return null; }; return go(mv); }, m);
  for (let attempt = 0; attempt < 12; attempt++) {
    const mvs = await pg.evaluate(() => [...document.querySelectorAll('#mvl option')].map((o) => o.value));
    let seq = null; for (let k = attempt; k < mvs.length && !seq; k++) seq = await seqOf(mvs[k]);
    if (!seq) { await sleep(150); continue; }
    for (const l of seq) { const pt = await centre(l); if (!pt) break; await tapAt(pg, vp, pt[0], pt[1]); await sleep(150); }
    if (await pg.evaluate(() => +document.body.dataset.moves || 0) > before) return true;
  }
  return false;
}
// ---------------------------------------------------------------- lobby
const GAMEPAGES = ['chess', 'duelul_cartilor', 'hex'];
const T0 = Date.now(); const lap = (m) => process.env.LAPS && console.log('lap', ((Date.now() - T0) / 1000).toFixed(1), m);
async function runVp(vp) {
  // home
  let pg = await open(B, vp, { storage: { ptb_hint: '1' } });
  ok(await pg.evaluate(() => document.querySelectorAll('#feed .snap').length) > 100, `${vp} home: feed sections`);
  ok(await pg.evaluate(() => !!document.querySelector('#feed .card')), `${vp} home: cards rendered lazily`);
  ok(await pg.evaluate(() => !!document.querySelector('link[rel=manifest]')), `${vp} home: manifest link`);
  const ov = await noOverflow(pg); ok(ov[0] <= 0 && ov[1] <= 0, `${vp} home: horizontal scroll ${ov}`);
  await targets(pg, `${vp} home`); await shot(pg, `home-${vp}`);
  // swipe-up = next game: scroll snap
  const t0 = await pg.evaluate(() => document.getElementById('feed').scrollTop);
  await pg.keyboard.press('j'); await pg.waitForFunction((a) => document.getElementById('feed').scrollTop > a, { timeout: 2000 }, t0).catch(() => {}); const t1 = await pg.evaluate(() => document.getElementById('feed').scrollTop);
  ok(t1 > t0, `${vp} home: j scrolls to the next card`);
  // palette: Ctrl+K, diacritic-insensitive + cross-language search
  await pg.keyboard.down('Control'); await pg.keyboard.press('k'); await pg.keyboard.up('Control');
  await pg.waitForSelector('#pal:not([hidden])', { timeout: 3000 }); await sleep(450);
  await targets(pg, `${vp} palette-empty`);
  await pg.type('#pq', 'schach');
  await pg.waitForFunction(() => [...document.querySelectorAll('#plist .rc')].some((l) => /chess/i.test(l.textContent)), { timeout: 8000 }).catch(async () => fail(`${vp}: cross-language search "schach" finds Chess; list=${await pg.evaluate(() => document.getElementById('pq').value + '|' + document.getElementById('plist').textContent.slice(0, 120))}`));
  await shot(pg, `palette-${vp}`); await targets(pg, `${vp} palette-results`);
  await pg.keyboard.press('Escape'); ok(await pg.evaluate(() => document.getElementById('pal').hidden), `${vp}: Esc closes the palette`);
  await pg.keyboard.press('/'); await pg.waitForSelector('#pal:not([hidden])'); await pg.evaluate(() => { document.getElementById('pq').value = ''; });
  await pg.type('#pq', 'ches'); await pg.waitForFunction(() => /ches/i.test(document.querySelector('#plist .rc')?.textContent || ''), { timeout: 4000 }).catch(() => {}); await pg.keyboard.press('Enter');
  await pg.waitForFunction(() => /\/g\/chess\.html/.test(location.pathname), { timeout: 8000 }).catch(() => fail(`${vp}: palette Enter does not open Chess`));
  ok(pg.errs.length === 0, `${vp} home/palette errors: ${pg.errs.join(' | ')}`);
  await pg.close();
  // palette filters: country / category chip (with Romanian diacritics typed without them)
  pg = await open(B + '?lang=ro', vp, { storage: { ptb_hint: '1' } });
  await pg.click('#sbtn'); await pg.waitForSelector('#pal:not([hidden])'); await pg.type('#pq', 'sah'); await pg.waitForFunction(() => /Șah/.test(document.querySelector('#plist .rc')?.textContent || ''), { timeout: 6000 }).catch(() => {});
  ok(await pg.evaluate(() => /Șah/.test(document.querySelector('#plist .rc')?.textContent || '')), `${vp}: "sah" finds "Șah" (diacritics folded)`);
  await pg.evaluate(() => { document.getElementById('pq').value = ''; }); await pg.type('#pq', 'ind'); await pg.waitForSelector('#pchips .chip', { timeout: 3000 }).catch(() => {});
  ok(await pg.evaluate(() => [...document.querySelectorAll('#pchips .chip')].length > 0), `${vp}: country/category chips for "ind"`);
  ok(pg.errs.length === 0, `${vp} ro palette errors: ${pg.errs.join(' | ')}`); await pg.close();
  lap(vp + ' lobby done');
  // ---------------------------------------------------------- game pages
  for (const id of GAMEPAGES) {
    const lbl = `${vp} ${id}`; lap(lbl);
    pg = await open(B + 'g/' + id + '.html', vp, { storage: { ptb_hint: '1', ptt_3d: '0', ptb_mode: '0', ptb_tab: 'rules' } });
    ok(await pg.evaluate(() => document.body.dataset.engine) === 'ready', `${lbl}: engine ready (${REAL ? 'real wasm' : 'stub'})`);
    const ov2 = await noOverflow(pg); ok(ov2[0] <= 0 && ov2[1] <= 0, `${lbl}: horizontal scroll ${ov2}`);
    ok(await pg.evaluate(() => { const c = document.getElementById('cv'); const r = c.getBoundingClientRect(); return !c.hidden && r.width > 150 && r.height > 150 && r.right <= innerWidth + 1 && r.bottom <= innerHeight + 1; }), `${lbl}: 2D canvas visible and inside the viewport`);
    await targets(pg, `${lbl} 2D`); await shot(pg, `${id}-${vp}`);
    ok(await playMove2D(pg, vp), `${lbl}: a move can be played by clicking the board`);
    await pg.waitForFunction(() => document.body.dataset.turn !== 'ai', { timeout: 15000 }).catch(() => fail(`${lbl}: AI never answered`));
    // every AI turn the page asked for ends in a logged "AI:" move (a game where the human keeps the turn after a move, e.g. a phase button, asks for none)
    const ai = await pg.evaluate(() => [+document.body.dataset.aiasked || 0, +document.body.dataset.aimoves || 0, document.getElementById('log').textContent.includes('AI:')]);
    ok(ai[0] === ai[1] && ai[2] === (ai[1] > 0) && (ai[0] > 0 || id !== 'chess'), `${lbl}: AI move logged (asked ${ai[0]}, played ${ai[1]}, in log ${ai[2]})`);
    // 3D
    await pg.click('#v3tgl'); await pg.waitForFunction(() => !document.getElementById('cv3').hidden && document.getElementById('cv3').width > 100, { timeout: 5000 }).catch(() => {}); await sleep(150);
    ok(await pg.evaluate(() => !document.getElementById('cv3').hidden && document.getElementById('cv').hidden && document.getElementById('v3tgl').getAttribute('aria-pressed') === 'true'), `${lbl}: 3D toggle`);
    const [h1, nz] = await px(pg, '#cv3'); ok(nz > 20, `${lbl}: 3D canvas is drawn`);
    const r3 = await pg.evaluate(() => { const r = document.getElementById('cv3').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2, r.width, r.height]; });
    ok(r3[2] > 150 && r3[3] > 150 && r3[2] <= VP[vp].width + 1, `${lbl}: 3D canvas size ${r3}`);
    if (id === 'chess') await shot(pg, `${id}-${vp}-3d`);
    // orbit by dragging, then wheel zoom (mouse) / pinch emulation is covered by scene3d tests
    await pg.mouse.move(r3[0], r3[1]); await pg.mouse.down(); await pg.mouse.move(r3[0] + 70, r3[1] + 10, { steps: 6 }); await pg.mouse.up(); await pg.waitForFunction((x) => { const c = document.getElementById('cv3'); const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; let h = 0; for (let i = 0; i < d.length; i += 97) h = (h * 31 + d[i]) | 0; return h !== x; }, { timeout: 2500 }, h1).catch(() => {});
    const [h2] = await px(pg, '#cv3'); ok(h2 !== h1, `${lbl}: orbit changes the 3D view`);
    await pg.mouse.wheel({ deltaY: -250 }); await sleep(200); const [h3] = await px(pg, '#cv3'); ok(h3 !== h2, `${lbl}: wheel zoom changes the 3D view`);
    await targets(pg, `${lbl} 3D`);
    await pg.click('#v3reset'); await sleep(250); await pg.click('#v3tgl'); await sleep(150);
    ok(await pg.evaluate(() => document.getElementById('cv3').hidden && !document.getElementById('cv').hidden), `${lbl}: back to 2D`);
    // drawer: rules + ELI5 + settings
    if (await pg.evaluate(() => document.getElementById('drawer').dataset.open) !== '1') await pg.click('#rbtn');   // open by default on wide desktops
    await sleep(450);
    ok(await pg.evaluate(() => document.getElementById('drawer').dataset.open) === '1', `${lbl}: drawer opens`);
    ok(await pg.evaluate(() => document.getElementById('rules').textContent.length > 20), `${lbl}: rules text`);
    await targets(pg, `${lbl} drawer-rules`); if (id === 'chess') await shot(pg, `${id}-${vp}-drawer`);
    await pg.click('#tab_eli5'); await pg.waitForSelector('#pn_eli5 .steps li', { timeout: 4000 }).catch(() => {}); await sleep(150);
    ok(await pg.evaluate(() => document.querySelectorAll('#pn_eli5 .steps li').length) > 0, `${lbl}: ELI5 steps`);
    await targets(pg, `${lbl} drawer-eli5`);
    await pg.click('#tab_play'); await sleep(100); await targets(pg, `${lbl} drawer-play`);
    await pg.click('#tab_set'); await sleep(100); await targets(pg, `${lbl} drawer-settings`);
    // keyboard shortcut v toggles 3D, ? opens help, language sheet
    await pg.keyboard.press('Escape'); await pg.focus('#cv').catch(() => {}); await pg.keyboard.press('v'); await sleep(300);
    ok(await pg.evaluate(() => !document.getElementById('cv3').hidden), `${lbl}: key V toggles 3D`);
    await pg.keyboard.press('v');
    await pg.click('#lbtn'); await pg.waitForSelector('#ldlg:not([hidden])'); await sleep(450); ok(await pg.evaluate(() => document.querySelectorAll('#lgrid .lopt').length) === 27, `${lbl}: 27 languages in the sheet`);
    await targets(pg, `${lbl} lang-sheet`); if (id === 'chess') await shot(pg, `${id}-${vp}-lang`);
    await pg.evaluate(() => document.querySelector('#lgrid [lang=yi]').click()); await pg.waitForFunction(() => document.documentElement.dir === 'rtl', { timeout: 4000 }).catch(() => {}); await sleep(150);
    ok(await pg.evaluate(() => document.documentElement.dir) === 'rtl' && await pg.evaluate(() => document.documentElement.lang) === 'yi', `${lbl}: Yiddish switches to RTL`);
    const ov3 = await noOverflow(pg); ok(ov3[0] <= 0 && ov3[1] <= 0, `${lbl} yi: horizontal scroll ${ov3}`);
    if (id === 'chess') await shot(pg, `${id}-${vp}-yi`);
    await pg.click('#tbtn'); ok(await pg.evaluate(() => !!document.documentElement.dataset.theme), `${lbl}: theme toggle`);
    ok(pg.errs.length === 0, `${lbl} errors: ${pg.errs.join(' | ')}`);
    await pg.close();
  }
  // hot-seat curtain on a hidden-information game
  pg = await open(B + 'g/duelul_cartilor.html', vp, { storage: { ptb_hint: '1', ptb_mode: '2', ptt_3d: '0' } });
  ok(await pg.evaluate(() => !document.getElementById('curtain').hidden), `${vp}: hot-seat curtain shown for a hidden-information game`);
  const [, nzc] = await px(pg, '#cv'); ok(nzc === 0, `${vp}: nothing painted behind the curtain`);
  ok(await pg.evaluate(() => document.getElementById('moves').children.length === 0 && document.getElementById('board').textContent === ''), `${vp}: no private text behind the curtain`);
  await pg.click('#cshow'); ok(await pg.evaluate(() => document.getElementById('curtain').hidden), `${vp}: curtain dismissed`);
  await pg.close();
}
await Promise.all((process.env.VPS ? process.env.VPS.split(',') : Object.keys(VP)).map(runVp));
lap('languages');
// ---------------------------------------------------------------- 27 languages x (home, game) at phone size
{
  const codes = JSON.parse(fs.readFileSync(path.join(DOCS, 'redesign', 'B', 'data.json'), 'utf8')).l;
  ok(codes.length === 27, '27 language codes');
  const one = async (l, br) => {
    const pg = await open(B + 'g/chess.html?lang=' + l, 'phone', { storage: { ptb_hint: '1' } }, br);
    const st = await pg.evaluate(() => ({ lang: document.documentElement.lang, dir: document.documentElement.dir, ph: document.getElementById('sph').textContent, rb: document.getElementById('rbtn').getAttribute('aria-label'), ov: document.documentElement.scrollWidth - innerWidth }));
    ok(st.lang === l && st.dir === (l === 'yi' ? 'rtl' : 'ltr'), `lang ${l}: lang/dir ${st.lang}/${st.dir}`);
    ok(st.ph && st.rb, `lang ${l}: UI strings present`); ok(st.ov <= 0, `lang ${l}: horizontal scroll ${st.ov}`);
    if (l === 'yi' || l === 'hy' || l === 'el') await shot(pg, `lang-${l}-phone`);
    ok(pg.errs.length === 0, `lang ${l} errors: ${pg.errs.join(' | ')}`); await pg.close();
  };
  const bs = Object.values(browsers), lanes = bs.map(() => []);
  codes.forEach((l, i) => lanes[i % bs.length].push(l));
  await Promise.all(lanes.map(async (ls, i) => { for (const l of ls) await one(l, bs[i]); }));
}
// edge swipe back (phone)
{
  const pg = await open(B, 'phone', { storage: { ptb_hint: '1' } });
  await pg.evaluate(() => document.querySelector('#feed .card')?.click()); await pg.waitForFunction(() => /\/g\//.test(location.pathname), { timeout: 8000 }).catch(() => {});
  await pg.waitForFunction(() => document.body.dataset.ready, { timeout: 10000 }).catch(() => {});
  if (pg.touchscreen.touchStart) {
    await pg.touchscreen.touchStart(4, 400); await pg.touchscreen.touchMove(70, 405); await pg.touchscreen.touchMove(150, 410); await pg.touchscreen.touchEnd();
    ok(await pg.waitForFunction(() => !/\/g\//.test(location.pathname), { timeout: 5000 }).then(() => true, () => false), 'edge swipe returns to the lobby');
  }
  await pg.close();
}
for (const b of Object.values(browsers)) await b.close();
srv.close();
console.log(bad ? `FAILED ${bad} of ${checks} checks` : `OK ${checks} checks (${REAL ? 'real wasm engine' : 'stub engine'})`);
process.exit(bad ? 1 : 0);
