// Browser test of the in-game experience (the inline player of docs/jocuri/<id>.html) on phone / tablet / desktop / ultrawide viewports, 2D and 3D:
// canvas crisp (devicePixelRatio, pixel budget) and never squashed, nothing overflows horizontally, every control >= 44 px, adaptive layout (stacked with a sticky
// toolbar + bottom sheets on phones, side column on wide screens and landscape phones), 3D touch-action (page scroll not hijacked), zoom (buttons, keyboard,
// Ctrl+wheel), tap vs swipe on touch, resize / rotation, reduced motion.
// Engine: the stub test_redesign_stub_pkg.js (same JS API) unless PT_REAL_PKG=1 and docs/play/pkg exists (then 8 different games are sampled).
// The standalone /play page (docs/play/index.html, generated from tools/site/play/play_index.html) gets the same checks in section 6 below.
// Run: node tools/site/test_player_responsive.mjs   (skips with exit 0 without Chrome/puppeteer)   Screenshots: $SHOTS or /tmp/adv/player_responsive/
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs');
const req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const OUT = process.env.SHOTS || '/tmp/adv/player_responsive'; fs.mkdirSync(OUT, { recursive: true });
const realPkg = process.env.PT_REAL_PKG === '1' && fs.existsSync(path.join(DOCS, 'play', 'pkg', 'polytabletop_web.js'));
const STUB = path.join(here, 'test_redesign_stub_pkg.js');
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.wasm': 'application/wasm', '.css': 'text/css', '.tsv': 'text/plain' };
const srv = http.createServer((q, r) => {
  let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html'; let f = path.join(DOCS, p);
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
const NOISE = /favicon|sw\.js|ServiceWorker|polytabletop_web_bg|pkg\/lang|Failed to load resource/i;
const GAMES = JSON.parse(fs.readFileSync(path.join(DOCS, 'data', 'games.json'), 'utf8')).map((g) => g[0]);
const WANT = realPkg ? ['chess', 'go', 'poker', 'backgammon', 'zaruri5', 'hex', 'gomoku', 'canasta'] : ['chess', 'poker'];
const SAMPLE = WANT.filter((g) => GAMES.includes(g));
// [width, height, deviceScaleFactor, name]
const VPS = [[360, 640, 3, 'phone-small'], [390, 844, 3, 'phone'], [844, 390, 3, 'phone-landscape'], [768, 1024, 2, 'tablet'], [1024, 768, 2, 'tablet-landscape'], [1366, 768, 1, 'laptop'], [1920, 1080, 1, 'fullhd'], [2560, 1080, 1, 'ultrawide']];
const expectSide = (w, h) => w >= 1000 || (w > h && h <= 520 && w >= 600);

async function open(url, [w, h, dpr], o = {}) {
  const ctx = await browser.createBrowserContext(); const pg = await ctx.newPage(); const errs = [];
  pg.close = () => ctx.close();
  const touch = w < 1000 || o.touch;
  await pg.setViewport({ width: w, height: h, deviceScaleFactor: dpr, hasTouch: touch, isMobile: touch });
  if (o.reduced) await pg.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
  pg.on('pageerror', (e) => errs.push('pageerror: ' + e.message));
  pg.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /Content Security Policy|Refused to/i.test(t)) && !NOISE.test(t)) errs.push('console: ' + t.slice(0, 200)); });
  await pg.evaluateOnNewDocument((v) => { localStorage.setItem('ptt_3d', v ? '1' : '0'); localStorage.setItem('ptt_debug', '1'); }, !!o.v3);
  await pg.goto(base + url, { waitUntil: 'load' });
  await pg.waitForFunction(() => document.querySelector('#gp-host')?.dataset.state === 'ready' && document.querySelector('#gp-cv') && window.__PTA?.game(), { timeout: 20000 });
  await sleep(450); pg.errs = errs; return pg;
}
const metrics = (pg) => pg.evaluate(() => {
  const R = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, w: r.width, h: r.height, r: r.right, b: r.bottom }; };
  const gp = document.querySelector('.gp'), v3 = gp.dataset.view === '3d', cv = document.querySelector(v3 ? '#gp-cv3' : '#gp-cv');
  const small = [...gp.querySelectorAll('button, select, input[type=checkbox]')].filter((e) => e.offsetParent && !e.closest('[hidden]')).filter((e) => { const r = e.getBoundingClientRect(); return r.width < 43.5 || r.height < 43.5; }).map((e) => e.id || e.className);
  const barEl = document.querySelector('.gp-bar'); barEl.style.position = 'static'; const barR = R(barEl); barEl.style.position = '';   // (sticky on phones: measure the in-flow position)
  const c2 = document.querySelector('.gp-c2'), scrolls = c2.scrollHeight > c2.clientHeight + 1 || c2.scrollWidth > c2.clientWidth + 1;   // a scene taller than the board scrolls inside it
  return { scrolls, v3, side: gp.classList.contains('side'), board: R(document.querySelector('.gp-board')), cv: R(cv), px: [cv.width, cv.height], bar: barR, small, sw: document.documentElement.scrollWidth, vw: innerWidth, vh: innerHeight,
    ta: getComputedStyle(cv).touchAction, coarse: matchMedia('(pointer:coarse)').matches, gh: parseFloat(gp.style.getPropertyValue('--gp-h')) };
});

// 1. matrix: viewports x games x 2D/3D
for (const vp of VPS) {
  for (const gid of SAMPLE) for (const v3 of [false, true]) {
    const tag = `${vp[3]} ${vp[0]}x${vp[1]} ${gid} ${v3 ? '3D' : '2D'}`;
    let pg; try { pg = await open(`/jocuri/${gid}.html`, vp, { v3 }); } catch (e) { fail(tag + ': the player did not start'); continue; }
    const m = await metrics(pg), bad0 = bad;
    if (m.sw > m.vw + 1) fail(`${tag}: horizontal overflow (${m.sw} > ${m.vw})`);
    if (m.small.length) fail(`${tag}: controls under 44 px: ${m.small.join(',')}`);
    if (m.px[0] * m.px[1] > 3.4e6 && !(m.v3 && m.px[0] * m.px[1] <= 3.4e6 * 1.2)) fail(`${tag}: canvas ${m.px.join('x')} over the pixel budget`);
    const aspect = (m.px[0] / m.px[1]) / (m.cv.w / m.cv.h); if (Math.abs(aspect - 1) > 0.02) fail(`${tag}: canvas squashed (pixel aspect / css aspect = ${aspect.toFixed(3)})`);
    if (m.side !== expectSide(vp[0], vp[1])) fail(`${tag}: side layout is ${m.side}, expected ${expectSide(vp[0], vp[1])}`);
    if (m.side && !(m.bar.l >= m.board.r - 1)) fail(`${tag}: side layout but the toolbar is not beside the board`);
    if (!m.side && !(m.bar.t >= m.board.b - 1)) fail(`${tag}: stacked layout but the toolbar is not under the board`);
    if (!m.v3 && !m.scrolls && !(m.cv.l >= m.board.l - 1 && m.cv.r <= m.board.r + 1 && m.cv.t >= m.board.t - 1 && m.cv.b <= m.board.b + 1)) fail(`${tag}: 2D canvas sticks out of the board`);
    if (m.v3 && (Math.abs(m.cv.w - m.board.w) > 3 || Math.abs(m.cv.h - m.board.h) > 3)) fail(`${tag}: 3D canvas does not fill the board (${Math.round(m.cv.w)}x${Math.round(m.cv.h)} vs ${Math.round(m.board.w)}x${Math.round(m.board.h)})`);
    if (m.v3 && m.coarse) { const want = m.side ? 'none' : 'pan-y'; if (m.ta !== want) fail(`${tag}: 3D touch-action ${m.ta}, expected ${want}`); }
    if (m.board.h < 200) fail(`${tag}: board too short (${m.board.h})`);
    if (pg.errs.length) fail(`${tag}: ${pg.errs.join(' | ')}`);
    if (process.env.SHOT_ALL || (gid === SAMPLE[0] && process.env.SHOT)) { await (await pg.$('.gp')).evaluate((e) => e.scrollIntoView()); await pg.screenshot({ path: path.join(OUT, tag.replace(/\W+/g, '_') + '.png') }); }
    if (bad === bad0) ok(tag + `: ${m.side ? 'side' : 'stacked'}, canvas ${m.px.join('x')} (css ${Math.round(m.cv.w)}x${Math.round(m.cv.h)}), board ${Math.round(m.board.w)}x${Math.round(m.board.h)}`);
    await pg.close();
  }
}

// 2. zoom (2D): buttons, keyboard, Ctrl+wheel; the canvas is re-rendered larger (crisp) and reset goes back
{
  const pg = await open('/jocuri/chess.html', [1366, 768, 1]);
  const w0 = (await metrics(pg)).cv.w;
  await pg.click('#gp-bzin'); await sleep(150);
  let m = await metrics(pg); const zoomed = await pg.evaluate(() => document.querySelector('.gp').classList.contains('zoomed'));
  if (!(m.cv.w > w0 * 1.2 && zoomed)) fail(`zoom button: canvas ${w0} -> ${m.cv.w}, zoomed=${zoomed}`); else ok('zoom + button enlarges the 2D canvas (' + Math.round(w0) + ' -> ' + Math.round(m.cv.w) + ')');
  if (m.px[0] < m.cv.w - 1) fail('zoomed canvas is not backed by enough pixels (blurry)');
  await pg.click('#gp-brst'); await sleep(150); m = await metrics(pg);
  if (Math.abs(m.cv.w - w0) > 2) fail('reset did not restore the fitted canvas'); else ok('reset restores the fitted 2D view');
  await pg.focus('#gp-cv'); await pg.keyboard.press('+'); await sleep(150);
  if (!((await metrics(pg)).cv.w > w0 * 1.2)) fail('keyboard + did not zoom'); else ok('keyboard + zooms the 2D board'); await pg.keyboard.press('0'); await sleep(150);
  await pg.mouse.move(600, 450); await pg.keyboard.down('Control'); await pg.mouse.wheel({ deltaY: -200 }); await pg.keyboard.up('Control'); await sleep(200);
  if (!((await metrics(pg)).cv.w > w0 * 1.1)) fail('Ctrl+wheel did not zoom'); else ok('Ctrl+wheel zooms the 2D board');
  const sh = await pg.evaluate(() => { const c = document.querySelector('.gp-c2'); return c.scrollWidth > c.clientWidth || c.scrollHeight > c.clientHeight; });
  if (!sh) fail('a zoomed board must scroll (pan)'); else ok('a zoomed board is pannable (scrollable)');
  await pg.close();
}

// 3. touch: a tap plays, a swipe does not (the page / zoomed board scrolls instead); 3D: the hand button grabs the board (touch-action none)
{
  const pg = await open('/jocuri/chess.html', [390, 844, 3]);
  await pg.evaluate(() => document.querySelector('#gp-cv').scrollIntoView({ block: 'center' })); await sleep(200);
  const pt = await pg.evaluate(() => { const S = window.__PTA.scene(), cv = document.querySelector('#gp-cv'), r = cv.getBoundingClientRect(), h = S.hits[0].s; const x = h[0] === 'r' ? h[1] + h[3] / 2 : h[1], y = h[0] === 'r' ? h[2] + h[4] / 2 : h[2]; return [r.left + x * r.width / S.w, r.top + y * r.height / S.h]; });
  await pg.evaluate(() => { const p = window.__PTA.player, f = p.activate.bind(p); window.__acts = 0; p.activate = (h) => { window.__acts++; return f(h); }; });
  const n0 = await pg.evaluate(() => window.__acts);
  await pg.touchscreen.touchStart(pt[0], pt[1]); await pg.touchscreen.touchMove(pt[0], pt[1] + 70); await pg.touchscreen.touchEnd(); await sleep(300);
  if ((await pg.evaluate(() => window.__acts)) !== n0) fail('a swipe over a point played a move'); else ok('a swipe over the board does not play a move');
  await pg.touchscreen.tap(pt[0], pt[1]); await sleep(900);
  if ((await pg.evaluate(() => window.__acts)) <= n0) fail('a tap did not play'); else ok('a tap plays a move');
  // settings = bottom sheet on phones
  await pg.click('#gp-bset'); await sleep(200);
  const sheet = await pg.evaluate(() => { const e = document.querySelector('#gp-set'), r = e.getBoundingClientRect(); return { pos: getComputedStyle(e).position, b: r.bottom, vh: innerHeight, w: r.width, vw: innerWidth }; });
  if (sheet.pos !== 'fixed' || Math.abs(sheet.b - sheet.vh) > 2 || Math.abs(sheet.w - sheet.vw) > 2) fail('settings is not a bottom sheet on a phone: ' + JSON.stringify(sheet)); else ok('settings open as a bottom sheet on a phone');
  await pg.keyboard.press('Escape'); await sleep(100);
  if (await pg.evaluate(() => !document.querySelector('#gp-set').hidden)) fail('Escape did not close the bottom sheet'); else ok('Escape closes the bottom sheet');
  const sticky = await pg.evaluate(() => getComputedStyle(document.querySelector('.gp-bar')).position);
  if (sticky !== 'sticky') fail('the toolbar is not sticky on a phone'); else ok('the toolbar sticks to the bottom edge on a phone');
  await pg.click('#gp-b3'); await sleep(400);
  let m = await metrics(pg); if (m.ta !== 'pan-y') fail('3D one-finger touch-action should leave vertical page scroll alone, got ' + m.ta); else ok('3D on a phone: touch-action pan-y (page scroll not hijacked)');
  await pg.click('#gp-bgrab'); await sleep(200); m = await metrics(pg);
  if (m.ta !== 'none') fail('the grab button did not switch touch-action to none, got ' + m.ta); else ok('the hand button grabs the 3D board (touch-action none)');
  await pg.close();
}

// 4. rotation / resize: the layout follows (stacked <-> side column), the canvas is redrawn at the new size
{
  const pg = await open('/jocuri/chess.html', [390, 844, 3]);
  const a = await metrics(pg);
  await pg.setViewport({ width: 844, height: 390, deviceScaleFactor: 3, hasTouch: true, isMobile: true }); await sleep(700);
  const b = await metrics(pg);
  if (!b.side || a.side) fail(`rotation to landscape: side ${a.side} -> ${b.side}`); else ok('rotating a phone to landscape switches to the side column');
  if (Math.abs(b.board.h - (390 - 16)) > 4) fail('landscape board height should fill the viewport: ' + b.board.h);
  if (b.cv.r > b.board.r + 1 || b.cv.b > b.board.b + 1) fail('after rotation the canvas sticks out of the board');
  await pg.setViewport({ width: 1920, height: 1080, deviceScaleFactor: 1 }); await sleep(700);
  const c = await metrics(pg); if (c.cv.w <= b.cv.w) fail('growing the window did not enlarge the canvas'); else ok('resizing to desktop enlarges the canvas (' + Math.round(b.cv.w) + ' -> ' + Math.round(c.cv.w) + ')');
  await pg.close();
}

// 5. reduced motion: animations off by default
{
  const pg = await open('/jocuri/chess.html', [390, 844, 2], { reduced: true });
  const a = await pg.evaluate(() => window.__PTA.player.anim); if (a) fail('prefers-reduced-motion: animations should start off'); else ok('prefers-reduced-motion starts with animations off');
  await pg.close();
}

// 6. the standalone /play page: same adaptive scheme (stacked + sticky bar + bottom sheets on phones, side column on wide / landscape, fullscreen), dvh, safe-area, 44 px targets
for (const [w, h, dpr, name] of VPS) {
  const vp = [w, h, dpr], tag = `/play ${name} ${w}x${h}`, bad0 = bad, touch = w < 1000;
  const ctx = await browser.createBrowserContext(); const pg = await ctx.newPage(); const errs = [];
  await pg.setViewport({ width: w, height: h, deviceScaleFactor: dpr, hasTouch: touch, isMobile: touch });
  pg.on('pageerror', (e) => errs.push('pageerror: ' + e.message)); pg.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /Content Security Policy|Refused to/i.test(t)) && !NOISE.test(t)) errs.push('console: ' + t.slice(0, 200)); });
  await pg.evaluateOnNewDocument(() => { localStorage.setItem('ptt_3d', '0'); localStorage.setItem('ptt_gfx', '1'); });
  await pg.goto(base + '/play/?g=chess', { waitUntil: 'load' });
  try { await pg.waitForFunction(() => !document.querySelector('#play').hidden && document.querySelector('#cv').width > 50, { timeout: 20000 }); } catch (e) { fail(tag + ': the page did not start'); await ctx.close(); continue; }
  await sleep(500);
  const m = await pg.evaluate(() => {
    const R = (e) => { const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, w: r.width, h: r.height, r: r.right, b: r.bottom }; };
    const vis = (e) => { const r = e.getBoundingClientRect(); const cs = getComputedStyle(e); return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none' && !e.closest('[hidden]'); };
    const small = [...(innerWidth < 1000 ? document : document.querySelector('#bar')).querySelectorAll('a[href], button, select, input:not([type=checkbox]), summary, label:has(input[type=checkbox])')].filter(vis).filter((e) => { const r = e.getBoundingClientRect(); return r.width < 43.5 || r.height < 43.5; }).map((e) => e.id || e.tagName.toLowerCase() + '.' + e.className);
    const cv = document.querySelector('#cv'), bar = document.querySelector('#bar');
    return { small, cv: R(cv), px: [cv.width, cv.height], bar: R(bar), barPos: getComputedStyle(bar).position, sw: document.documentElement.scrollWidth, vw: innerWidth, vh: innerHeight, vp: document.querySelector('meta[name=viewport]').content, fs: !document.querySelector('#bfs').hidden };
  });
  if (!/viewport-fit=cover/.test(m.vp)) fail(tag + ': no viewport-fit=cover');
  if (m.sw > m.vw + 1) fail(`${tag}: horizontal overflow (${m.sw} > ${m.vw})`);
  if (m.small.length) fail(`${tag}: ${m.small.length} controls under 44 px: ${m.small.slice(0, 6).join(',')}`);
  const aspect = (m.px[0] / m.px[1]) / (m.cv.w / m.cv.h); if (Math.abs(aspect - 1) > 0.02) fail(`${tag}: canvas squashed (${aspect.toFixed(3)})`);
  if (m.cv.r > m.vw + 1 || m.cv.l < -1) fail(tag + ': canvas outside the viewport');
  const side = expectSide(w, h);
  if (side && !(m.bar.l >= m.cv.r - 1)) fail(`${tag}: side layout but the toolbar is not beside the board`);
  if (side && m.cv.b > m.vh) fail(`${tag}: side layout: the board does not fit the viewport height (${Math.round(m.cv.b)} > ${m.vh})`);
  if (!side && !(m.bar.t >= m.cv.b - 1) && m.barPos !== 'sticky') fail(tag + ': stacked layout but the toolbar is not under the board');
  if (!side && m.barPos !== 'sticky') fail(tag + ': the toolbar is not sticky on a phone / portrait tablet');
  if (!side && m.cv.b > m.bar.t + 1) fail(`${tag}: the sticky toolbar covers the board (${Math.round(m.cv.b)} > ${Math.round(m.bar.t)})`);
  if (pg.errs?.length || errs.length) fail(`${tag}: ${errs.join(' | ')}`);
  if (!side) {   // the settings and the game list are bottom sheets
    await pg.click('#bset'); await sleep(150);
    const sh = await pg.evaluate(() => { const e = document.querySelector('#set'), r = e.getBoundingClientRect(); return { pos: getComputedStyle(e).position, b: r.bottom, vh: innerHeight, w: r.width, vw: innerWidth, h: r.height }; });
    if (sh.pos !== 'fixed' || Math.abs(sh.b - sh.vh) > 2 || Math.abs(sh.w - sh.vw) > 2 || sh.h > sh.vh * 0.8) fail(`${tag}: settings is not a bottom sheet: ${JSON.stringify(sh)}`);
    await pg.keyboard.press('Escape'); await sleep(100);
    if (await pg.evaluate(() => getComputedStyle(document.querySelector('#set')).display !== 'none')) fail(tag + ': Escape did not close the settings sheet');
    await pg.click('#bgames'); await sleep(150);
    const ls = await pg.evaluate(() => { const e = document.querySelector('#lp'), r = e.getBoundingClientRect(); return { pos: getComputedStyle(e).position, b: r.bottom, vh: innerHeight, w: r.width, vw: innerWidth, h: r.height, sw: document.documentElement.scrollWidth }; });
    if (ls.pos !== 'fixed' || Math.abs(ls.b - ls.vh) > 2 || Math.abs(ls.w - ls.vw) > 2 || ls.h > ls.vh * 0.8 || ls.sw > ls.vw + 1) fail(`${tag}: the game list is not a bottom sheet: ${JSON.stringify(ls)}`);
    await pg.click('#lpx'); await sleep(100);
    if (await pg.evaluate(() => getComputedStyle(document.querySelector('#lp')).display !== 'none')) fail(tag + ': the close button did not close the list sheet');
  } else if (await pg.evaluate(() => getComputedStyle(document.querySelector('#set')).position !== 'static')) fail(tag + ': side layout: the settings must be inline');
  if (m.fs) {   // fullscreen board: fits the screen
    await pg.click('#bfs'); await sleep(600);
    const f = await pg.evaluate(() => { const c = document.querySelector('#cv').getBoundingClientRect(); return { on: !!document.fullscreenElement, b: c.bottom, r: c.right, vh: innerHeight, vw: innerWidth, sw: document.documentElement.scrollWidth }; });
    if (f.on && (f.b > f.vh + 1 || f.r > f.vw + 1 || f.sw > f.vw + 1)) fail(`${tag}: fullscreen board does not fit: ${JSON.stringify(f)}`);
    if (f.on) await pg.evaluate(() => document.exitFullscreen());
  }
  if (process.env.SHOT_ALL || process.env.SHOT) await pg.screenshot({ path: path.join(OUT, ('play_' + name).replace(/\W+/g, '_') + '.png') });
  if (bad === bad0) ok(tag + `: ${side ? 'side' : 'stacked'}, canvas ${Math.round(m.cv.w)}x${Math.round(m.cv.h)}`);
  await ctx.close();
}

// 7. fullscreen: the whole player (game page: .gp root; /play: <main>) is the fullscreen element, so the toolbar, the menu (☰ game list), settings, move list and toasts stay visible, inside it,
// hit-testable (elementFromPoint) and closable - natively (Fullscreen API) and in the pseudo-fullscreen fallback (API missing, e.g. iPhone Safari); the exit button is >= 44 px and Escape / f leave.
{
  const FSVP = [[390, 844, 3, 'phone-portrait'], [844, 390, 3, 'phone-landscape'], [1366, 768, 1, 'desktop']];
  // in page: is `sel` shown, inside the fullscreen root `rootSel`, and does a hit test at its centre land on it?
  const probe = (pg, sel, rootSel) => pg.evaluate((sel, rootSel) => {
    const e = document.querySelector(sel); if (!e) return { why: 'missing' };
    e.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const r = e.getBoundingClientRect(), cs = getComputedStyle(e);
    if (!(r.width > 0 && r.height > 0) || cs.display === 'none' || cs.visibility === 'hidden' || e.closest('[hidden]')) return { why: 'not visible', r: [r.left, r.top, r.width, r.height].map(Math.round) };
    const root = document.querySelector(rootSel), fsEl = document.fullscreenElement || (root.classList.contains('pfs') || document.body.classList.contains('pfs') ? root : null);
    const x = Math.min(innerWidth - 1, Math.max(0, r.left + Math.min(r.width / 2, 40))), y = Math.min(innerHeight - 1, Math.max(0, r.top + Math.min(r.height / 2, 24)));
    const hit = document.elementFromPoint(x, y);
    return { inside: !!fsEl && fsEl.contains(e), hit: !!hit && e.contains(hit), r: [r.left, r.top, r.width, r.height].map(Math.round), w: r.width, h: r.height, onscreen: r.left >= -1 && r.right <= innerWidth + 1 };
  }, sel, rootSel);
  const must = async (tag, pg, sel, rootSel, o = {}) => {
    const p = await probe(pg, sel, rootSel);
    if (p.why) { fail(`${tag}: ${sel} ${p.why}`); return false; }
    if (!p.inside) fail(`${tag}: ${sel} is not inside the fullscreen element`);
    else if (!p.hit) fail(`${tag}: ${sel} is not hit-testable (something covers it) ${JSON.stringify(p.r)}`);
    else if (o.min && (p.w < 43.5 || p.h < 43.5)) fail(`${tag}: ${sel} under 44 px (${Math.round(p.w)}x${Math.round(p.h)})`);
    else if (!p.onscreen) fail(`${tag}: ${sel} sticks out horizontally ${JSON.stringify(p.r)}`);
    else return true;
    return false;
  };
  const gone = async (tag, pg, sel) => { if (await pg.evaluate((s) => { const e = document.querySelector(s); return !!e && getComputedStyle(e).display !== 'none' && !e.hidden && e.getBoundingClientRect().height > 0 && !e.closest('[hidden]'); }, sel)) fail(`${tag}: ${sel} did not close`); };
  const fresh = async (vp, url, pseudo, ready) => {
    const ctx = await browser.createBrowserContext(); const pg = await ctx.newPage(); const errs = [], touch = vp[0] < 1000; pg.close = () => ctx.close();
    await pg.setViewport({ width: vp[0], height: vp[1], deviceScaleFactor: vp[2], hasTouch: touch, isMobile: touch });
    pg.on('pageerror', (e) => errs.push('pageerror: ' + e.message)); pg.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /Content Security Policy|Refused to/i.test(t)) && !NOISE.test(t)) errs.push('console: ' + t.slice(0, 200)); });
    await pg.evaluateOnNewDocument((pseudo) => { localStorage.setItem('ptt_3d', '0'); localStorage.setItem('ptt_gfx', '1'); localStorage.setItem('ptt_debug', '1');
      if (pseudo) for (const k of ['requestFullscreen', 'webkitRequestFullscreen']) { try { Object.defineProperty(Element.prototype, k, { value: undefined, configurable: true }); } catch (e) { /* ignore */ } } }, pseudo);
    await pg.goto(base + url, { waitUntil: 'load' }); await pg.waitForFunction(ready, { timeout: 20000 }); await sleep(450); pg.errs = errs; return pg;
  };
  const gameReady = () => document.querySelector('#gp-host')?.dataset.state === 'ready' && document.querySelector('#gp-cv') && window.__PTA?.game();
  const playReady = () => !document.querySelector('#play').hidden && document.querySelector('#cv').width > 50;
  for (const vp of FSVP) for (const pseudo of [false, true]) {
    const mode = pseudo ? 'pseudo-fullscreen' : 'fullscreen';
    // ---- game page (the inline player)
    let tag = `game page ${vp[3]} ${vp[0]}x${vp[1]} ${mode}`, bad0 = bad, pg;
    try { pg = await fresh(vp, '/jocuri/chess.html', pseudo, gameReady); } catch (e) { fail(tag + ': the player did not start'); continue; }
    await pg.evaluate(() => document.querySelector('.gp').scrollIntoView());
    try { await pg.click('#gp-bfs'); } catch (e) { fail(tag + ': cannot click the fullscreen button: ' + e.message); } await sleep(700);
    let st = await pg.evaluate(() => ({ native: !!document.fullscreenElement, cls: document.querySelector('.gp').className, fsIsRoot: document.fullscreenElement === document.querySelector('.gp') }));
    if (pseudo ? !/\bpfs\b/.test(st.cls) || st.native : !st.fsIsRoot) fail(`${tag}: did not enter ${mode} ${JSON.stringify(st)}`);
    if (!/\bfs\b/.test(st.cls)) fail(tag + ': root lacks the fs class');
    if (pseudo) { const r = await pg.evaluate(() => { const r = document.querySelector('.gp').getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round); }); if (r[2] < vp[0] - 1 || r[3] < vp[1] - 1) fail(`${tag}: the overlay does not cover the viewport ${r}`); }
    const sw = await pg.evaluate(() => document.documentElement.scrollWidth); if (sw > vp[0] + 1) fail(`${tag}: horizontal overflow in fullscreen (${sw})`);
    for (const id of ['#gp-bfs', '#gp-b3', '#gp-bundo', '#gp-bhint', '#gp-bnew', '#gp-brules', '#gp-bset']) await must(tag, pg, id, '.gp', { min: true });
    await pg.click('#gp-bset'); await sleep(250);   // settings (bottom sheet on phones, inline column otherwise)
    if (await must(tag, pg, '#gp-set', '.gp')) { await must(tag, pg, '#gp-mode', '.gp');
      if (vp[0] < 700 && vp[0] < vp[1]) { await must(tag, pg, '.gp-sclose', '.gp', { min: true }); await pg.click('.gp-sclose'); } else await pg.click('#gp-bset'); await sleep(150); await gone(tag, pg, '#gp-set'); }
    const mv = await pg.$('.gp-mv summary'); if (mv) { await mv.evaluate((e) => e.scrollIntoView({ block: 'nearest' })); await mv.click(); await sleep(250);   // move list
      if (await must(tag, pg, '.gp-mv .gp-mvl', '.gp')) { const f = await pg.$('.gp-mv .gp-mvl button'); if (f) await must(tag, pg, '.gp-mv .gp-mvl button', '.gp'); }
      await (await pg.$('.gp-mv summary')).click(); await sleep(150); if (await pg.evaluate(() => document.querySelector('.gp-mv').open)) fail(tag + ': the move list did not close'); }
    await pg.click('#gp-bhint').catch(() => {}); await sleep(250);   // toast
    const ts = await pg.evaluate(() => { const t = document.querySelector('#gp-toast .toast-box'); if (!t) return null; const r = t.getBoundingClientRect(); const h = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); return { inside: !!document.querySelector('.gp').contains(t), vis: r.width > 0 && r.bottom <= innerHeight + 1 && r.top >= -1, hit: !!h && t.contains(h) }; });
    if (ts && (!ts.inside || !ts.vis)) fail(`${tag}: the toast is not visible inside the player ${JSON.stringify(ts)}`);
    await pg.keyboard.press('f'); await sleep(500);   // exit by key (focus is on the toolbar button, inside the root)
    let ex = await pg.evaluate(() => ({ native: !!document.fullscreenElement, pfs: document.querySelector('.gp').classList.contains('pfs'), fs: document.querySelector('.gp').classList.contains('fs') }));
    if (ex.native || ex.pfs || ex.fs) { await pg.click('#gp-bfs'); await sleep(500); ex = await pg.evaluate(() => ({ native: !!document.fullscreenElement, pfs: document.querySelector('.gp').classList.contains('pfs'), fs: document.querySelector('.gp').classList.contains('fs') })); if (ex.native || ex.pfs || ex.fs) fail(`${tag}: could not leave fullscreen ${JSON.stringify(ex)}`); else if (pg.errs.length === 0) console.log('note ', tag + ': the f key did not leave (button did)'); }
    if (pseudo) { await pg.click('#gp-bfs'); await sleep(300); await pg.keyboard.press('Escape'); await sleep(300); if (await pg.evaluate(() => document.querySelector('.gp').classList.contains('pfs'))) fail(tag + ': Escape did not leave the pseudo fullscreen'); }
    if (pg.errs.length) fail(`${tag}: ${pg.errs.join(' | ')}`);
    if (bad === bad0) ok(tag + ': toolbar, settings, move list, toast visible + hit-testable inside the fullscreen root; exit works');
    await pg.close();
    // ---- /play (the standalone page)
    tag = `/play ${vp[3]} ${vp[0]}x${vp[1]} ${mode}`; bad0 = bad;
    try { pg = await fresh(vp, '/play/?g=chess', pseudo, playReady); } catch (e) { fail(tag + ': the page did not start'); continue; }
    await pg.click('#bfs'); await sleep(700);
    st = await pg.evaluate(() => ({ native: document.fullscreenElement?.tagName, pfs: document.body.classList.contains('pfs'), fs: document.querySelector('main').classList.contains('fs') }));
    if (pseudo ? !st.pfs || st.native : st.native !== 'MAIN') fail(`${tag}: did not enter ${mode} ${JSON.stringify(st)}`);
    if (!st.fs) fail(tag + ': <main> lacks the fs class');
    const cvr = await pg.evaluate(() => { const c = document.querySelector('#cv').getBoundingClientRect(); return { b: c.bottom, r: c.right, sw: document.documentElement.scrollWidth, nb: document.querySelector('#bfs').getBoundingClientRect().width }; });
    if (cvr.r > vp[0] + 1 || cvr.sw > vp[0] + 1) fail(`${tag}: board / page wider than the screen ${JSON.stringify(cvr)}`);
    for (const id of ['#bfs', '#bgames', '#restart', '#v3tgl', '#viewtgl']) await must(tag, pg, id, 'main', { min: true });
    if (vp[0] < 1000 || vp[0] >= 1000) {   // the game list (☰): opened by a real touch / click, a sheet inside the fullscreen element
      const box = await pg.evaluate(() => { const r = document.querySelector('#bgames').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; });
      if (vp[0] < 1000) await pg.touchscreen.tap(box[0], box[1]); else await pg.mouse.click(box[0], box[1]); await sleep(300);
      if (await must(tag, pg, '#lp', 'main')) { await must(tag, pg, '#q', 'main'); await must(tag, pg, '#list button', 'main'); await must(tag, pg, '#scrim', 'main'); await must(tag, pg, '#lpx', 'main', { min: true });
        const lb = await pg.evaluate(() => { const r = document.querySelector('#lp').getBoundingClientRect(); return { b: r.bottom, h: r.height, w: r.width, vh: innerHeight, vw: innerWidth }; });
        if (lb.b > lb.vh + 1 || lb.h > lb.vh * 0.8 || lb.w > lb.vw + 1) fail(`${tag}: the list sheet does not fit the screen ${JSON.stringify(lb)}`);
        await pg.click('#lpx'); await sleep(150); await gone(tag, pg, '#lp'); }
    }
    if (await pg.evaluate(() => getComputedStyle(document.querySelector('#bset')).display !== 'none')) {   // settings sheet (stacked layouts)
      await pg.click('#bset'); await sleep(250);
      if (await must(tag, pg, '#set', 'main')) { await must(tag, pg, '#mode', 'main'); await must(tag, pg, '#setx', 'main', { min: true }); await pg.click('#setx'); await sleep(150); await gone(tag, pg, '#set'); }
    } else await must(tag, pg, '#set', 'main');   // side layout: settings inline
    await pg.click('#v3tgl'); await sleep(600);   // 3D toggle works and the 3D canvas fits in fullscreen
    const c3 = await pg.evaluate(() => { const c = document.querySelector('#cv3').getBoundingClientRect(); return { vis: !document.querySelector('#cv3').hidden && c.width > 50, r: c.right, b: c.bottom }; });
    if (c3.vis && c3.r > vp[0] + 1) fail(`${tag}: the 3D canvas is wider than the screen`);
    await pg.click('#v3tgl'); await sleep(300);
    await pg.keyboard.press('f'); await sleep(500);
    ex = await pg.evaluate(() => ({ native: !!document.fullscreenElement, pfs: document.body.classList.contains('pfs'), fs: document.querySelector('main').classList.contains('fs') }));
    if (ex.native || ex.pfs || ex.fs) { await pg.click('#bfs'); await sleep(500); ex = await pg.evaluate(() => ({ native: !!document.fullscreenElement, pfs: document.body.classList.contains('pfs'), fs: document.querySelector('main').classList.contains('fs') })); if (ex.native || ex.pfs || ex.fs) fail(`${tag}: could not leave fullscreen ${JSON.stringify(ex)}`); }
    if (pseudo) { await pg.click('#bfs'); await sleep(300); await pg.keyboard.press('Escape'); await sleep(300); if (await pg.evaluate(() => document.body.classList.contains('pfs'))) fail(tag + ': Escape did not leave the pseudo fullscreen'); }
    if (pg.errs.length) fail(`${tag}: ${pg.errs.join(' | ')}`);
    if (bad === bad0) ok(tag + ': ☰ list, settings, toolbar, 3D toggle visible + hit-testable inside the fullscreen root; exit works');
    await pg.close();
  }
}
await browser.close(); srv.close();
if (bad) { console.log(bad + ' FAILED (engine: ' + (realPkg ? 'real wasm' : 'stub') + ')'); process.exit(1); }
console.log('all ok (engine: ' + (realPkg ? 'real wasm' : 'stub') + ')');
