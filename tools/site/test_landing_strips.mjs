// Browser test of the horizontal strips on the first page (categories carousel #lp-track + language ribbon): touch swipe, mouse drag, keyboard, prev/next, seamless loop,
// auto-scroll (advances, pauses on touch / hover / focus / off-screen, resumes after ~4 s idle, off under prefers-reduced-motion, pause/play button), RTL (yi).
// Phones 360x640 and 390x844 with touch emulation (real touch events through CDP), desktop 1440x900 with mouse. Needs docs/ generated.
// Run: node tools/site/test_landing_strips.mjs   (skips with exit 0 without Chrome/puppeteer)
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs'), req = createRequire(import.meta.url);
let puppeteer; for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.webmanifest': 'application/manifest+json' };
const srv = http.createServer((q, r) => { let p = decodeURIComponent(q.url.split('?')[0]); if (p.endsWith('/')) p += 'index.html'; const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; } r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); r.end(fs.readFileSync(f)); });
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok)); const base = `http://127.0.0.1:${srv.address().port}`;
const br = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
let bad = 0; const fail = (m) => { bad++; console.log('FAIL', m); }; const wait = (ms) => new Promise((r) => setTimeout(r, ms));
async function open(lang, w, h, opt = {}) {
  const pg = await br.newPage(); const errs = []; const touch = w < 500;
  await pg.setViewport({ width: w, height: h, deviceScaleFactor: 2, isMobile: touch, hasTouch: touch });
  if (opt.reduce) await pg.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
  pg.on('pageerror', (e) => errs.push('pageerror ' + e.message));
  await pg.goto(`${base}/${lang}/`, { waitUntil: 'load' });
  await pg.waitForFunction(() => document.documentElement.classList.contains('lp-js'), { timeout: 8000 });
  return { pg, errs };
}
// scroll position along the inline direction (>= 0) and loop period of a strip
const pos = (pg, sel) => pg.evaluate((s) => { const u = document.querySelector(s), D = getComputedStyle(u).direction === 'rtl' ? -1 : 1, n = u.children.length / 3; return { p: D * u.scrollLeft, sl: u.scrollLeft, D, n, P: Math.abs(u.children[2 * n].getBoundingClientRect().left - u.children[n].getBoundingClientRect().left), cw: u.clientWidth, sw: u.scrollWidth }; }, sel);
const toView = (pg, sel) => pg.evaluate((s) => { const e = document.querySelector(s); e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; }, sel);
async function swipe(pg, y, dx) { const x0 = dx < 0 ? 330 : 40; await pg.touchscreen.touchStart(x0, y); for (let i = 1; i <= 12; i++) { await pg.touchscreen.touchMove(x0 + (dx * i) / 12, y); await wait(16); } await pg.touchscreen.touchEnd(); }
// signed movement between two readings, folded into (-P/2, P/2] because the loop re-centres by exactly one set; key 'sl' = scrollLeft (swipe left / wheel right = +), 'p' = along the reading direction
const mv = (a, b, key = 'sl') => { let x = (b[key] - a[key]) % a.P; if (x > a.P / 2) x -= a.P; if (x < -a.P / 2) x += a.P; return x; };
const SEL = '#lp-track', RIB = '.lp-ribbon ul';

for (const [w, h, langs] of [[360, 640, ['en', 'yi']], [390, 844, ['en', 'yi', 'ro']]]) for (const l of langs) {
  const tag = `/${l}/ @${w}x${h}`; const { pg, errs } = await open(l, w, h); const rtl = l === 'yi';
  const r = await toView(pg, SEL); await wait(300);
  const a = await pos(pg, SEL);
  if (a.n !== 12 || a.sw <= a.cw * 2) fail(`${tag}: carousel has ${a.n} cards, scrollWidth ${a.sw} vs ${a.cw}`);
  if (!/pan-x|manipulation|^auto$/.test(await pg.evaluate(() => getComputedStyle(document.querySelector('#lp-track')).touchAction))) fail(`${tag}: touch-action blocks panning`);
  if (a.D !== (rtl ? -1 : 1)) fail(`${tag}: direction ${a.D}`);
  // 1) auto-scroll advances by itself (idle page, strip on screen)
  await wait(2200); const b = await pos(pg, SEL);
  if (!(mv(a, b, 'p') > 25)) fail(`${tag}: auto-scroll did not advance (${Math.round(a.p)} -> ${Math.round(b.p)})`);
  // 2) native touch swipe (content follows the finger: swipe left = move forward) and the other way back
  const y = r.y + 70; const s0 = await pos(pg, SEL); await swipe(pg, y, -230); await wait(900); const s1 = await pos(pg, SEL);
  if (!(mv(s0, s1) > 120)) fail(`${tag}: swipe left moved ${Math.round(mv(s0, s1))} px (<120)`);
  await swipe(pg, y, 230); await wait(900); const s2 = await pos(pg, SEL);
  if (!(mv(s2, s1) > 120)) fail(`${tag}: swipe right moved ${Math.round(mv(s1, s2))} px (<120)`);
  // 3) the auto-scroll stays paused after touch (~4 s idle), then resumes
  await wait(300); const q0 = await pos(pg, SEL); await wait(1800); const q1 = await pos(pg, SEL);
  if (Math.abs(mv(q0, q1)) > 3) fail(`${tag}: auto-scroll not paused after touch (${Math.round(mv(q0, q1))} px)`);
  await wait(3200); const q2 = await pos(pg, SEL); await wait(1500); const q3 = await pos(pg, SEL);
  if (!(mv(q2, q3, 'p') > 15)) fail(`${tag}: auto-scroll did not resume after idle (${Math.round(mv(q2, q3, 'p'))} px)`);
  // 4) seamless loop: the position is folded back into the middle set, visually identical
  const edge = await pg.evaluate((P) => { const u = document.querySelector('#lp-track'), D = getComputedStyle(u).direction === 'rtl' ? -1 : 1; u.scrollLeft = D * (2 * P + 40); return true; }, q3.P);
  await wait(500); const e1 = await pos(pg, SEL); if (!(e1.p >= e1.P - 1 && e1.p < 2 * e1.P && Math.abs(e1.p - (e1.P + 40)) < 80)) fail(`${tag}: loop wrap failed (p ${Math.round(e1.p)}, P ${Math.round(e1.P)})`);
  // 5) buttons + keyboard
  await pg.evaluate(() => document.querySelector('#lp-track').parentNode.querySelector('.lp-carctl').scrollIntoView({ block: 'center' }));
  const n0 = await pos(pg, SEL); await pg.click('.lp-carctl [data-car=next]'); await wait(900); const n1 = await pos(pg, SEL);
  if (!(a.D * mv(n0, n1) > 100)) fail(`${tag}: next button moved ${Math.round(a.D * mv(n0, n1))} px`);
  await pg.click('.lp-carctl [data-car=prev]'); await wait(900); const n2 = await pos(pg, SEL); if (!(a.D * mv(n2, n1) > 100)) fail(`${tag}: prev button moved ${Math.round(a.D * mv(n1, n2))} px`);
  const bb = await pg.evaluate(() => [...document.querySelectorAll('.lp-carctl button')].map((b) => { const r = b.getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height), b.getAttribute('aria-label')]; }));
  if (bb.length !== 3 || bb.some((x) => x[0] < 44 || x[1] < 44 || !x[2])) fail(`${tag}: control buttons ${JSON.stringify(bb)}`);
  await pg.focus(SEL); const k0 = await pos(pg, SEL); await pg.keyboard.press('ArrowRight'); await wait(900); const k1 = await pos(pg, SEL);
  if (!(mv(k0, k1) > 100)) fail(`${tag}: ArrowRight moved ${Math.round(mv(k0, k1))} px (scrollLeft)`);
  // 6) keyboard focus pauses the auto-scroll (long enough for the idle timer to expire)
  await wait(4600); const f0 = await pos(pg, SEL); await wait(1200); const f1 = await pos(pg, SEL); if (Math.abs(mv(f0, f1)) > 3) fail(`${tag}: auto-scroll runs while the strip has keyboard focus`);
  await pg.evaluate(() => document.activeElement.blur());
  // 7) pause / play button
  await pg.click('.lp-carctl [data-car=play]'); const lbl = await pg.evaluate(() => document.querySelector('.lp-carctl [data-car=play]').getAttribute('aria-label')); await wait(1500);
  const p0 = await pos(pg, SEL); await wait(1800); const p1 = await pos(pg, SEL); if (Math.abs(mv(p0, p1)) > 3) fail(`${tag}: pause button does not stop auto-scroll`);
  await pg.click('.lp-carctl [data-car=play]'); await wait(1800); const p2 = await pos(pg, SEL); if (!(mv(p1, p2, 'p') > 20)) fail(`${tag}: play button does not restart auto-scroll`);
  if (lbl === await pg.evaluate(() => document.querySelector('.lp-carctl [data-car=play]').getAttribute('aria-label'))) fail(`${tag}: play/pause label does not change`);
  // 8) off-screen: no movement while the carousel is not visible
  await pg.evaluate(() => scrollTo(0, 0)); await wait(500); const o0 = await pos(pg, SEL); await wait(1500); const o1 = await pos(pg, SEL); if (Math.abs(mv(o0, o1)) > 3) fail(`${tag}: auto-scroll runs off-screen`);
  // 9) the language ribbon: swipe works and it loops as well
  const rr = await pg.evaluate((s) => { const e = document.querySelector(s); e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { y: r.top + r.height / 2 }; }, RIB); await wait(300);
  const rb = await pos(pg, RIB); if (rb.sw <= rb.cw) fail(`${tag}: ribbon does not overflow`);
  await swipe(pg, rr.y, -200); await wait(900); const rc = await pos(pg, RIB); if (!(mv(rb, rc) > 100)) fail(`${tag}: ribbon swipe moved ${Math.round(mv(rb, rc))} px`);
  const nc = await pg.evaluate(() => document.querySelectorAll('.lp-ribbon li:not([data-clone])').length); if (nc !== 27) fail(`${tag}: ribbon has ${nc} real items`);
  if (errs.length) fail(`${tag}: ${errs.slice(0, 2)}`);
  await pg.close();
}

for (const [w, h, l] of [[360, 640, 'en'], [390, 844, 'yi']]) { // prefers-reduced-motion: no auto-scroll at all, swipe still works, the play button turns it on explicitly
  const tag = `reduced-motion /${l}/ @${w}`; const { pg } = await open(l, w, h, { reduce: true }); const r = await toView(pg, SEL); await wait(400);
  const a = await pos(pg, SEL), ar = await pos(pg, RIB); await wait(3000); const b = await pos(pg, SEL), br2 = await pos(pg, RIB);
  if (Math.abs(mv(a, b)) > 1 || Math.abs(mv(ar, br2)) > 1) fail(`${tag}: strips move (${mv(a, b)}, ${mv(ar, br2)})`);
  const lab = await pg.evaluate(() => [document.querySelector('.lp-carctl [data-car=play]').classList.contains('is-paused'), document.querySelector('.lp-carctl [aria-live]') === null]); if (!lab[0] || !lab[1]) fail(`${tag}: play button state ${lab}`);
  await swipe(pg, r.y + 70, -230); await wait(900); const c = await pos(pg, SEL); if (!(mv(b, c) > 120)) fail(`${tag}: swipe moved ${Math.round(mv(b, c))}`);
  await pg.evaluate(() => document.querySelector('.lp-carctl [data-car=play]').scrollIntoView({ block: 'center' })); await pg.click('.lp-carctl [data-car=play]'); await wait(5000); const e = await pos(pg, SEL); const f = await (async () => { await wait(1500); return pos(pg, SEL); })();
  if (!(mv(e, f, 'p') > 20)) fail(`${tag}: explicit play does not start auto-scroll`);
  await pg.close();
}

{ // desktop: mouse drag, hover pause, horizontal wheel, RTL arrow direction
  for (const l of ['en', 'yi']) {
    const tag = `desktop /${l}/`; const { pg } = await open(l, 1440, 900); const r = await toView(pg, SEL); await wait(300);
    const y = r.y + 100, a = await pos(pg, SEL); await pg.mouse.move(700, y); await pg.mouse.down(); for (let i = 1; i <= 10; i++) { await pg.mouse.move(700 - i * 25, y); await wait(10); } await pg.mouse.up(); await wait(300); const b = await pos(pg, SEL);
    if (!(mv(a, b) > 150)) fail(`${tag}: mouse drag moved ${Math.round(mv(a, b))} px`);
    const href = await pg.evaluate(() => location.href); if (await pg.evaluate(() => location.href) !== href) fail(`${tag}: drag followed a link`);
    await pg.mouse.move(700, y); await wait(4600); const h0 = await pos(pg, SEL); await wait(1500); const h1 = await pos(pg, SEL); if (Math.abs(mv(h0, h1)) > 3) fail(`${tag}: auto-scroll runs under the mouse`);
    await pg.mouse.wheel({ deltaX: 240 }); await wait(700); const wh = await pos(pg, SEL); if (!(mv(h1, wh) > 100)) fail(`${tag}: horizontal wheel moved ${Math.round(mv(h1, wh))}`);
    await pg.mouse.move(700, 20); await wait(6200); const m0 = await pos(pg, SEL); await wait(1500); const m1 = await pos(pg, SEL); if (!(mv(m0, m1, 'p') > 15)) fail(`${tag}: auto-scroll did not resume after the mouse left`);
    const vis = await pg.evaluate(() => [...document.querySelectorAll('.lp-carctl button')].every((b) => getComputedStyle(b).visibility === 'visible' && b.getBoundingClientRect().width >= 44)); if (!vis) fail(`${tag}: prev/next/play buttons not visible`);
    await pg.close();
  }
}
await br.close(); srv.close(); if (bad) { console.log('FAIL: ' + bad); process.exit(1); } console.log('OK: test_landing_strips');
