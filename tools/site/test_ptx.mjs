// Browser test (headless Chrome) of the shared widgets of every page type (docs/ptx/): Auto zoom, Share, Accessibility panel.
//  1. auto-fit: 8 viewports, 2D board fills its box on open and after resize / rotation / language change; Auto toggle (on by default, off after a manual zoom, remembered, back on with the button);
//     /play (board + text view), redesign A/B/C and the landing page carry the same buttons
//  2. share: navigator.share stub (title / url / text of the game and language), copy link (+ toast), mail / WhatsApp / Telegram / X / Facebook / Reddit / LinkedIn intent links
//     (noopener noreferrer), QR code, "this exact position" deep link that the player restores (game page and /play), a bad / altered link falls back with its own message,
//     the native app's link forms (SHARE_LINKS.md: canonical fragment, query, older GUI query, compressed moves) restore the same position, end-of-game share
//  3. accessibility panel: focus trap, Esc, focus return, text size up to 200 %, high contrast, theme, dyslexia font, line spacing, reduce motion, colour-blind patterns, large pointer,
//     underline links, focus ring, read aloud (speechSynthesis stub), haptics, shortcuts help, skip link, keyboard play, persistence (localStorage), defaults from prefers-* media
//  4. axe-like checks: roles / accessible names / ids / lang, contrast >= 4.5 (widgets, and the whole page in high-contrast mode) on sample pages; 7 languages incl. yi (RTL)
// Engine: the stub test_redesign_stub_pkg.js (a 5x5 three-in-a-row board for every game, same JS API) unless PT_REAL_PKG=1 and docs/play/pkg exists (then dense boards are checked too).
// Run: node tools/site/test_ptx.mjs   (skips with exit 0 without Chrome/puppeteer)
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs'), req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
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
let bad = 0, n = 0; const fail = (m) => { bad++; console.log('FAIL', m); }; const ok = (m) => { n++; if (process.env.VERBOSE) console.log('ok  ', m); };
const check = (c, m) => (c ? ok(m) : fail(m));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const NOISE = /favicon|sw\.js|ServiceWorker|polytabletop_web_bg|pkg\/lang|Failed to load resource|speechSynthesis/i;
const L = await import(path.join(DOCS, 'ptx', 'ptl.js'));   // the codec of the share links (docs/ptx/ptl.js, built from tools/site/ptx/ptl.js)
const STR = (l) => JSON.parse(fs.readFileSync(path.join(DOCS, 'ptx', 'i18n', l + '.json'), 'utf8'));

// stubs installed before any page script: navigator.share, clipboard, speechSynthesis, vibrate; debug hook of the player
const STUBS = () => {
  window.__sh = []; window.__clip = []; window.__spoken = []; window.__vib = 0;
  Object.defineProperty(navigator, 'share', { value: (d) => { window.__sh.push(d); return Promise.resolve(); }, configurable: true });
  Object.defineProperty(navigator, 'clipboard', { value: { writeText: (t) => { window.__clip.push(t); return Promise.resolve(); } }, configurable: true });
  Object.defineProperty(navigator, 'vibrate', { value: () => { window.__vib++; return true; }, configurable: true });
  window.SpeechSynthesisUtterance = function (t) { this.text = t; };
  Object.defineProperty(window, 'speechSynthesis', { value: { cancel() {}, speak(u) { window.__spoken.push(u.text); } }, configurable: true });
  try { localStorage.setItem('ptt_debug', '1'); } catch (e) { /* ignore */ }
};
async function open(url, vp = [390, 844], o = {}) {
  const ctx = o.ctx || await browser.createBrowserContext(); const pg = await ctx.newPage(); const errs = [];
  pg.close = () => (o.ctx ? pg.constructor.prototype.close.call(pg) : ctx.close());
  const touch = vp[0] < 1000;
  await pg.setViewport({ width: vp[0], height: vp[1], deviceScaleFactor: 1, hasTouch: touch, isMobile: touch });
  if (o.media) await pg.emulateMediaFeatures(o.media);
  pg.on('pageerror', (e) => errs.push('pageerror: ' + e.message));
  pg.on('console', (m) => { const t = m.text(); if ((m.type() === 'error' || /Content Security Policy|Refused to/i.test(t)) && !NOISE.test(t)) errs.push('console: ' + t.slice(0, 200)); });
  await pg.evaluateOnNewDocument(STUBS);
  if (o.ls) await pg.evaluateOnNewDocument((kv) => { for (const k in kv) if (!sessionStorage.getItem('ptx_seeded')) localStorage.setItem(k, kv[k]); sessionStorage.setItem('ptx_seeded', '1'); }, o.ls);
  await pg.goto(base + url, { waitUntil: 'load' });
  if (o.player !== false && /\/jocuri\/[^/]+\.html/.test(url)) await pg.waitForFunction(() => document.querySelector('#gp-host')?.dataset.state === 'ready' && document.querySelector('#gp-cv') && window.__PTA?.game(), { timeout: 20000 });
  if (/^\/play\//.test(url)) await pg.waitForFunction(() => document.querySelector('#cv') && !document.querySelector('#play').hidden && document.querySelector('#status').textContent, { timeout: 20000 });
  await pg.waitForFunction(() => window.PTX && document.querySelector('.ptx-dock'), { timeout: 5000 });
  await sleep(o.settle ?? 400); pg.errs = errs; return pg;
}
const noErrs = (pg, tag) => check(!pg.errs.length, `${tag}: no page errors${pg.errs.length ? ' ' + pg.errs.join(' | ') : ''}`);
const lsGet = (pg) => pg.evaluate(() => { try { return JSON.parse(localStorage.getItem('ptx_v1') || '{}'); } catch (e) { return null; } });
const rect = (pg, sel) => pg.evaluate((s) => { const e = document.querySelector(s); if (!e) return null; const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, w: r.width, h: r.height, r: r.right, b: r.bottom }; }, sel);
const press = (pg, sel) => pg.evaluate((s) => document.querySelector(s).click(), sel);

// ---------------------------------------------------------------- 1. auto-fit
const VPS = [[360, 640, 'phone-small'], [390, 844, 'phone'], [844, 390, 'phone-landscape'], [768, 1024, 'tablet'], [1024, 768, 'tablet-landscape'], [1366, 768, 'laptop'], [1920, 1080, 'fullhd'], [2560, 1080, 'ultrawide']];
const fitInfo = (pg) => pg.evaluate(() => { const c = document.querySelector('#gp-cv').getBoundingClientRect(), b = document.querySelector('.gp-c2').getBoundingClientRect(), gp = document.querySelector('.gp'); return { cw: c.width, ch: c.height, bw: b.width, bh: b.height, zoomed: gp.classList.contains('zoomed'), sw: document.documentElement.scrollWidth, vw: innerWidth, pressed: document.querySelector('#gp-bauto')?.getAttribute('aria-pressed') }; });
for (const [w, h, name] of VPS) {
  const pg = await open('/jocuri/chess.html', [w, h]); const tag = `auto-fit ${name} ${w}x${h}`;
  let f = await fitInfo(pg);
  check(f.pressed === 'true', `${tag}: Auto is on by default`);
  check(!f.zoomed && (f.cw >= f.bw * 0.8 || f.ch >= f.bh * 0.8) && f.cw <= f.bw + 1, `${tag}: board fills its box (${Math.round(f.cw)}x${Math.round(f.ch)} in ${Math.round(f.bw)}x${Math.round(f.bh)})`);
  check(f.sw <= f.vw + 1, `${tag}: no horizontal overflow`);
  const ctl = await pg.evaluate(() => ['#gp-bauto', '#ptx-share', '#ptx-a11y'].map((s) => { const e = document.querySelector(s); if (!e) return s + ' missing'; const r = e.getBoundingClientRect(); return r.width >= 43.5 && r.height >= 43.5 ? '' : s + ' ' + r.width + 'x' + r.height; }).filter(Boolean));
  check(!ctl.length, `${tag}: Auto / Share / Accessibility buttons are >= 44 px ${ctl.join(',')}`);
  // resize / rotation / fullscreen-like change: fits again, still Auto
  await pg.setViewport({ width: h > w ? w + 40 : Math.max(360, w - 120), height: h > w ? h - 100 : h + 80, deviceScaleFactor: 1, hasTouch: w < 1000, isMobile: w < 1000 }); await sleep(500);
  f = await fitInfo(pg);
  check(!f.zoomed && f.cw <= f.bw + 1 && (f.cw >= f.bw * 0.75 || f.ch >= f.bh * 0.75), `${tag}: refit after resize (${Math.round(f.cw)}x${Math.round(f.ch)} in ${Math.round(f.bw)}x${Math.round(f.bh)})`);
  noErrs(pg, tag); await pg.close();
}
{ // Auto toggle: off after a manual zoom, remembered, restored on the next visit, back on with the button / reset
  const ctx = await browser.createBrowserContext(); const pg = await open('/jocuri/chess.html', [1366, 768], { ctx }); const tag = 'auto toggle';
  const w0 = (await fitInfo(pg)).cw;
  await press(pg, '#gp-bzin'); await sleep(300);
  let f = await fitInfo(pg), s = await lsGet(pg);
  check(f.pressed === 'false' && f.cw > w0 * 1.1 && f.zoomed, `${tag}: zooming by hand turns Auto off and zooms (${Math.round(w0)} -> ${Math.round(f.cw)})`);
  check(s && s.auto === false && s.z > 1, `${tag}: the choice is remembered in localStorage (${JSON.stringify(s)})`);
  await pg.reload({ waitUntil: 'load' }); await pg.waitForFunction(() => document.querySelector('#gp-host')?.dataset.state === 'ready' && window.__PTA?.game()); await sleep(400);
  f = await fitInfo(pg); check(f.pressed === 'false' && f.cw > w0 * 1.1, `${tag}: next visit keeps Auto off and the zoom`);
  await press(pg, '#gp-bauto'); await sleep(400); f = await fitInfo(pg);
  check(f.pressed === 'true' && !f.zoomed && Math.abs(f.cw - w0) < 3, `${tag}: the Auto button fits the board again`);
  await press(pg, '#gp-bzin'); await sleep(200); await press(pg, '#gp-brst'); await sleep(400); f = await fitInfo(pg);
  check(f.pressed === 'true' && !f.zoomed, `${tag}: reset returns to Auto`);
  await pg.keyboard.press('Escape'); await pg.focus('#gp-cv'); await pg.keyboard.press('+'); await sleep(300); f = await fitInfo(pg); check(f.pressed === 'false', `${tag}: keyboard zoom turns Auto off`);
  await pg.keyboard.press('0'); await sleep(300); f = await fitInfo(pg); check(f.pressed === 'true' && !f.zoomed, `${tag}: key 0 returns to Auto`);
  // language change re-fits
  await pg.select('#lang', 'ro'); await sleep(900); f = await fitInfo(pg);
  check(f.pressed === 'true' && f.cw <= f.bw + 1 && (f.cw >= f.bw * 0.75 || f.ch >= f.bh * 0.75), `${tag}: language change keeps the fit`);
  const lab = await pg.evaluate(() => document.querySelector('#gp-bauto').getAttribute('aria-label')); check(lab === STR('ro').auto, `${tag}: Auto button label follows the language (${lab})`);
  noErrs(pg, tag); await ctx.close();
}
if (realPkg) {   // dense boards: the smallest target stays comfortable on phones (auto zoom factor)
  for (const [w, h, name] of VPS.slice(0, 2)) {
    const pg = await open('/jocuri/gomoku.html', [w, h]);
    const px = await pg.evaluate(() => { const S = window.__PTA.player.S, c = document.querySelector('#gp-cv').getBoundingClientRect(); const sz = S.hits.map((x) => (x.s[0] === 'r' ? Math.min(x.s[3], x.s[4]) : x.s[3] * 2)).sort((a, b) => a - b); return sz[sz.length >> 1] * c.width / S.w; });
    check(px >= 22, `auto-fit gomoku ${name}: median target ${px.toFixed(1)} px >= 22`); await pg.close();
  }
}
{ // /play: board + text view + dock Auto; landing; redesigns
  const pg = await open('/play/?g=chess', [390, 844]);
  const f = await pg.evaluate(() => { const c = document.querySelector('#cv').getBoundingClientRect(), b = document.querySelector('#cvw').getBoundingClientRect(); return { cw: c.width, bw: b.width, sw: document.documentElement.scrollWidth, vw: innerWidth, auto: document.querySelector('#ptx-auto')?.getAttribute('aria-pressed') }; });
  check(f.cw >= f.bw * 0.85 && f.cw <= f.bw + 1, `/play: board fills its box (${Math.round(f.cw)} / ${Math.round(f.bw)})`); check(f.sw <= f.vw + 1, '/play: no horizontal overflow'); check(f.auto === 'true', '/play: Auto in the dock, on');
  await press(pg, '#viewtgl'); await sleep(300);
  const t = await pg.evaluate(() => { const b = document.querySelector('#board'); return { hidden: b.hidden, fs: b.style.fontSize, over: b.scrollWidth > b.clientWidth + 1 }; });
  check(!t.hidden && /px$/.test(t.fs) && !t.over, `/play: the text view font is auto-fitted (${t.fs}, overflow ${t.over})`); noErrs(pg, '/play'); await pg.close();
  for (const url of ['/', '/en/', '/redesign/A/', '/redesign/B/', '/redesign/C/', '/jocuri/']) {
    const p2 = await open(url, [390, 844], { settle: 1200 });
    const d = await p2.evaluate(() => { const e = document.querySelector('.ptx-dock'); const r = e && e.getBoundingClientRect(); return { n: document.querySelectorAll('.ptx-dock .ptx-btn').length, inside: r && r.left >= -1 && r.right <= innerWidth + 1 && r.top >= -1 && r.bottom <= innerHeight + 1 && r.width > 40, sw: document.documentElement.scrollWidth, vw: innerWidth }; });
    check(d.n >= 2 && d.inside, `${url}: the dock is visible inside the viewport (${d.n} buttons)`); check(d.sw <= d.vw + 1, `${url}: no horizontal overflow`); noErrs(p2, url); await p2.close();
  }
}

// ---------------------------------------------------------------- 2. share
{
  const pg = await open('/jocuri/chess.html?lang=ro', [390, 844], { ls: { 'pt-lang': 'ro' } }); const tag = 'share';
  await press(pg, '#ptx-share'); await pg.waitForSelector('.ptx-dlg.ptx-share'); await sleep(400);
  const d = await pg.evaluate(() => ({ role: document.querySelector('.ptx-dlg').getAttribute('role'), modal: document.querySelector('.ptx-dlg').getAttribute('aria-modal'), title: document.querySelector('#ptx-dlg-t').textContent, url: document.querySelector('#ptx-url').value }));
  check(d.role === 'dialog' && d.modal === 'true', `${tag}: dialog role + aria-modal`); check(d.title === STR('ro').share_t, `${tag}: Romanian title (${d.title})`);
  check(/\/jocuri\/chess\.html\?lang=ro#play&v=1&g=chess&lang=ro&s=\d+&h=[12b](&l=\d)?(&mv=[^&]+)?&c=[0-9a-f]{16}$/.test(d.url), `${tag}: link has the game page, the language and the position, in the canonical format (${d.url.slice(-60)})`);
  await press(pg, '#ptx-native'); await sleep(100); const sh = await pg.evaluate(() => window.__sh[0]);
  check(sh && sh.title === 'Șah' && /Șah/.test(sh.text) && /Joac/.test(sh.text) && /\/jocuri\/chess\.html/.test(sh.url) && /lang=ro/.test(sh.url), `${tag}: navigator.share gets title / text / url of the game and language (${JSON.stringify(sh)})`);
  await press(pg, '#ptx-copy'); await sleep(300);
  const cp = await pg.evaluate(() => ({ clip: window.__clip[0], st: document.querySelector('#ptx-st').textContent, toast: document.querySelector('.ptx-toast')?.textContent, url: document.querySelector('#ptx-url').value }));
  check(cp.clip === cp.url && cp.st === STR('ro').n_copied && cp.toast === STR('ro').n_copied, `${tag}: copy link + status + toast (${cp.st})`);
  const links = await pg.evaluate(() => [...document.querySelectorAll('.ptx-nets a')].map((a) => ({ id: a.id, href: a.href, rel: a.rel, target: a.target })));
  const want = { 'ptx-n-whatsapp': 'wa.me', 'ptx-n-telegram': 't.me', 'ptx-n-x': 'twitter.com', 'ptx-n-facebook': 'facebook.com', 'ptx-n-reddit': 'reddit.com', 'ptx-n-linkedin': 'linkedin.com', 'ptx-mail': 'mailto:' };
  for (const [id, host] of Object.entries(want)) { const a = links.find((x) => x.id === id); check(!!a && a.href.includes(host) && (id === 'ptx-mail' || (/noopener/.test(a.rel) && /noreferrer/.test(a.rel) && a.target === '_blank')) && decodeURIComponent(a.href).includes('/jocuri/chess.html'), `${tag}: ${id} intent link (${a ? a.href.slice(0, 60) : 'missing'})`); }
  const qr = await pg.evaluate(() => { const s = document.querySelector('#ptx-qr svg'); if (!s) return null; const vb = s.viewBox.baseVal; return { n: vb.width, d: s.querySelector('path').getAttribute('d').length, w: s.getBoundingClientRect().width }; });
  check(qr && qr.n >= 37 && qr.d > 200 && qr.w > 100, `${tag}: QR code renders locally (${qr && qr.n} modules wide)`);
  const third = await pg.evaluate(() => performance.getEntriesByType('resource').map((r) => r.name).filter((u) => !u.startsWith(location.origin)));
  check(!third.length, `${tag}: no third-party request (${third.join(',')})`);
  // unchecking the position removes the fragment part
  await pg.evaluate(() => document.querySelector('#ptx-pos').click()); await sleep(300);
  check(await pg.evaluate(() => !/&s=/.test(document.querySelector('#ptx-url').value)), `${tag}: "this exact position" unchecked -> plain link`);
  await pg.keyboard.press('Escape'); await sleep(100); noErrs(pg, tag); await pg.close();
}
{ // deep link of a position: hot-seat game, two moves, share, open the link in a new browser context
  const ctx1 = await browser.createBrowserContext(); const pg = await open('/jocuri/chess.html', [1366, 768], { ctx: ctx1, ls: { ptt_a_mode: '2' } }); const tag = 'deep link';
  for (let i = 0; i < 3; i++) { await pg.evaluate(() => document.querySelector('.gp-mb')?.click()); await sleep(150); }
  const board0 = await pg.evaluate(() => window.__PTA.game().render()); const moves0 = await pg.evaluate(() => window.__PTA.hist().length);
  await press(pg, '#ptx-share'); await pg.waitForSelector('#ptx-url'); await sleep(300); const url = await pg.evaluate(() => document.querySelector('#ptx-url').value);
  check(/&mv=[^&~]+~[^&~]+~[^&~]+&c=[0-9a-f]{16}$/.test(url) && /&h=b&/.test(url) && /&v=1&g=chess&/.test(url), `${tag}: link carries game, seed, side and three moves with a check value (${url.slice(-50)})`);
  await pg.keyboard.press('Escape');
  const ctx2 = await browser.createBrowserContext(); const p2 = await open(url.replace(/^https?:\/\/[^/]+/, ''), [1366, 768], { ctx: ctx2 });
  const board1 = await p2.evaluate(() => window.__PTA.game().render()), moves1 = await p2.evaluate(() => window.__PTA.hist().length);
  check(board1 === board0 && moves1 === moves0, `${tag}: the player restores the same position (${moves1} entries)`);
  const toast = await p2.evaluate(() => document.querySelector('.ptx-toast')?.textContent || ''); check(toast === STR('en').n_restored, `${tag}: "position restored" announced (${toast})`);
  const act = await p2.evaluate(() => document.querySelector('.gtabs [aria-selected=true]')?.dataset.k); check(act === 'play', `${tag}: Play tab is the open tab`);
  noErrs(p2, tag); await ctx2.close();
  const rel = (u) => u.replace(/^https?:\/\/[^/]+/, '');
  const pos0 = L.parse(url).pos;
  { // a well-formed link whose moves the engine rejects, and a link whose check value does not match: both fall back to a new game, with different messages
    const ctx3 = await browser.createBrowserContext(); const p3 = await open(rel(L.urlPlain({ ...pos0, mv: ['zz', 'qq'] }, new URL(url).origin + new URL(url).pathname + new URL(url).search)), [1366, 768], { ctx: ctx3 });
    const bad3 = await p3.evaluate(() => ({ t: document.querySelector('.ptx-toast')?.textContent || '', n: window.__PTA.hist().length })); check(bad3.t === STR('en').n_bad && bad3.n === 1, `${tag}: a link the engine rejects falls back to a new game with a message (${bad3.t})`); noErrs(p3, tag + ' bad'); await ctx3.close();
    const ctx5 = await browser.createBrowserContext(); const p5 = await open(rel(url.replace(/&c=[0-9a-f]{16}$/, '&c=0000000000000000')), [1366, 768], { ctx: ctx5 });
    const bad5 = await p5.evaluate(() => ({ t: document.querySelector('.ptx-toast')?.textContent || '', n: window.__PTA.hist().length })); check(bad5.t === STR('en').n_tamper && bad5.n === 1, `${tag}: an altered link is refused with its own message (${bad5.t})`); noErrs(p5, tag + ' tampered'); await ctx5.close();
  }
  { // the native app's links (SHARE_LINKS.md): canonical fragment on /play/, the same in the query, the older query form with a state check, compressed moves; all restore the same position
    const origin = new URL(url).origin, g = { g: 'chess', s: pos0.s, h: 'b', l: 1, lang: 'ro', mv: pos0.mv };
    const forms = { canonical: L.urlPlain(g, origin + '/jocuri/chess.html'), 'canonical query': L.urlPlain(g, origin + '/jocuri/chess.html').replace('#play&', '?'), 'older GUI query': `${origin}/jocuri/chess.html?g=chess&lang=ro&seed=${g.s}&h=b&mv=${g.mv.map(L.enc).join('~')}&c=0123456789abcdef`, compressed: await L.urlCompressed(g, origin + '/jocuri/chess.html') };
    for (const [name, u] of Object.entries(forms)) {
      const cx = await browser.createBrowserContext(); const pp = await open(rel(u), [1366, 768], { ctx: cx });
      const r = await pp.evaluate(() => ({ b: window.__PTA.game().render(), n: window.__PTA.hist().length, t: document.querySelector('.ptx-toast')?.textContent || '' }));
      check(r.b === board0 && r.n === moves0 && [STR('en').n_restored, STR('ro').n_restored].includes(r.t), `${tag}: ${name} link restores the position (${r.n} entries, ${r.t})`); noErrs(pp, tag + ' ' + name); await cx.close();
    }
    const cx = await browser.createBrowserContext(); const pp = await open(rel(L.urlPlain({ ...g, g: 'go' }, origin + '/jocuri/chess.html')), [1366, 768], { ctx: cx });
    check(await pp.evaluate(() => window.__PTA.hist().length === 1 && /./.test(document.querySelector('.ptx-toast')?.textContent || '')), `${tag}: a link of another game is not applied`); await cx.close();
  }
  // end of game: three in a row in the stub (hot-seat: X a1 a2 a3, O b1 b2) on a fresh page
  if (!realPkg) {
    const ctx4 = await browser.createBrowserContext(); const p4 = await open('/jocuri/chess.html', [1366, 768], { ctx: ctx4, ls: { ptt_a_mode: '2' } });
    for (const m of ['a1', 'b1', 'a2', 'b2', 'a3']) { await p4.evaluate((mm) => { const i = document.querySelector('#gp-mv'); i.value = mm; document.querySelector('.gp-mvin .pri').click(); }, m); await sleep(150); }
    await sleep(300); const end = await p4.evaluate(() => { const e = document.querySelector('.gp-end'); return e && !e.hidden && e.querySelector('button') ? getComputedStyle(e).display : null; });
    check(end === 'flex', `${tag}: end of game shows a Share button next to the result`);
    await press(p4, '.gp-end button'); await p4.waitForSelector('.ptx-dlg.ptx-share'); check(true, `${tag}: end-of-game Share opens the dialog`); await ctx4.close();
  }
  await ctx1.close();
}
{ // a long game (hundreds of moves): compressed link when it fits 2000 characters, otherwise the long link as text / file and the page link for chat apps, mail and QR
  const pg = await open('/jocuri/chess.html', [1366, 768], { ctx: await browser.createBrowserContext() }); const tag = 'long link';
  const mk = (n, mode) => pg.evaluate((n, mode) => { let x = 7; const mv = []; for (let i = 0; i < n; i++) { x = (x * 1103515245 + 12345) & 0x7fffffff; mv.push('m' + (x % 4000).toString(36) + (i % 7)); } window.PTX.provide(() => ({ title: 'Chess', game: 'Chess', pos: { g: 'chess', s: 123, m: mode, l: 1, mv } })); }, n, mode);
  const open1 = async () => { await press(pg, '#ptx-share'); await pg.waitForSelector('#ptx-url'); await sleep(500); return pg.evaluate(() => ({ url: document.querySelector('#ptx-url').value, note: document.querySelector('#ptx-long').textContent, file: !!document.querySelector('#ptx-file'), mail: document.querySelector('#ptx-mail').href, wa: document.querySelector('#ptx-n-whatsapp').href })); };
  await mk(400, 0); let d = await open1();
  check(/&mz=[A-Za-z0-9_-]+&c=[0-9a-f]{16}$/.test(d.url) && d.url.length <= 2000 && !d.note && !d.file, `${tag}: 400 moves -> a compressed link of ${d.url.length} characters, no warning ${JSON.stringify([d.note, d.file, d.url.slice(-40)])}`);
  const r = await L.parseFull(d.url); check(r.ok && r.pos.mv.length === 400, `${tag}: the compressed link reads back`);
  await pg.keyboard.press('Escape'); await sleep(200);
  await mk(2500, 2); d = await open1();
  check(d.url.length > 2000 && !!d.note && d.note.includes(String(d.url.length)) && d.file, `${tag}: 2500 moves -> a long link (${d.url.length}) with a warning and a text-file button (${d.note.slice(0, 50)})`);
  check(!decodeURIComponent(d.mail).includes('&c=') && !decodeURIComponent(d.wa).includes('&mz=') && !decodeURIComponent(d.wa).includes('&mv='), `${tag}: mail and chat links get the page link, not the long link`);
  const d2 = await pg.evaluate(() => { document.querySelector('#ptx-file').click(); return 1; }); check(d2 === 1, `${tag}: the text-file button works`);
  noErrs(pg, tag); await pg.close();
}
{ // /play: share + restore
  const pg = await open('/play/?g=chess', [1366, 768], { ls: { ptt_a_mode: '2' } });
  await pg.evaluate(() => { document.querySelector('#mode').value = '2'; document.querySelector('#mode').dispatchEvent(new Event('change')); }); await sleep(400);
  for (let i = 0; i < 2; i++) { await pg.evaluate(() => document.querySelector('#moves button')?.click()); await sleep(150); }
  const b0 = await pg.evaluate(() => document.querySelector('#board').textContent);
  await press(pg, '#ptx-share'); await pg.waitForSelector('#ptx-url'); await sleep(300); const url = await pg.evaluate(() => document.querySelector('#ptx-url').value);
  check(/\/play\/\?g=chess&lang=\w+#play&v=1&g=chess&lang=\w+&s=\d+&h=b(&l=\d)?&mv=[^~&]+~[^~&]+&c=[0-9a-f]{16}$/.test(url), `/play share: link has game, language, seed, side, moves, check (${url.replace(/^https?:\/\/[^/]+/, '')})`);
  const ctx2 = await browser.createBrowserContext(); const p2 = await open(url.replace(/^https?:\/\/[^/]+/, ''), [1366, 768], { ctx: ctx2 });
  const b1 = await p2.evaluate(() => document.querySelector('#board').textContent); check(b0 === b1, '/play: the shared position is restored'); noErrs(p2, '/play restore'); await ctx2.close();
  { // the native app's link forms on /play/ (no ?g= needed: the game comes from the link)
    const pos = L.parse(url).pos, origin = new URL(url).origin;
    const forms = { 'GUI canonical': L.urlPlain(pos, origin + '/play/'), 'GUI canonical query': L.urlPlain(pos, origin + '/play/').replace('#play&', '?'), 'older GUI query': `${origin}/play/?g=chess&lang=ro&seed=${pos.s}&h=b&mv=${pos.mv.map(L.enc).join('~')}&c=0123456789abcdef`, compressed: await L.urlCompressed(pos, origin + '/play/') };
    for (const [name, u] of Object.entries(forms)) {
      const cx = await browser.createBrowserContext(); const pp = await open(u.replace(/^https?:\/\/[^/]+/, ''), [1366, 768], { ctx: cx }); await sleep(300);
      const r = await pp.evaluate(() => ({ b: document.querySelector('#board').textContent, t: document.querySelector('.ptx-toast')?.textContent || '', g: document.querySelector('#gtitle')?.textContent || '' }));
      check(r.b === b0 && [STR('en').n_restored, STR('ro').n_restored].includes(r.t), `/play: ${name} link restores the position (${r.t})`); noErrs(pp, '/play ' + name); await cx.close();
    }
    const cx = await browser.createBrowserContext(); const pp = await open(url.replace(/&c=[0-9a-f]{16}$/, '&c=ffffffffffffffff').replace(/^https?:\/\/[^/]+/, ''), [1366, 768], { ctx: cx }); await sleep(300);
    check(await pp.evaluate((m) => (document.querySelector('.ptx-toast')?.textContent || '') === m, STR('en').n_tamper), '/play: an altered link is refused with its own message'); await cx.close();
  }
  await pg.close();
}

// ---------------------------------------------------------------- 3. accessibility panel
{
  const ctx = await browser.createBrowserContext(); const pg = await open('/jocuri/chess.html', [1366, 768], { ctx }); const tag = 'a11y';
  await pg.focus('#ptx-a11y'); await pg.keyboard.press('Enter'); await pg.waitForSelector('.ptx-dlg.ptx-a11y'); await sleep(300);
  check(await pg.evaluate(() => document.querySelector('.ptx-dlg').contains(document.activeElement)), `${tag}: focus moves into the dialog`);
  let inside = true; for (let i = 0; i < 30; i++) { await pg.keyboard.press('Tab'); inside &&= await pg.evaluate(() => document.querySelector('.ptx-dlg').contains(document.activeElement)); }
  for (let i = 0; i < 6; i++) { await pg.keyboard.down('Shift'); await pg.keyboard.press('Tab'); await pg.keyboard.up('Shift'); inside &&= await pg.evaluate(() => document.querySelector('.ptx-dlg').contains(document.activeElement)); }
  check(inside, `${tag}: focus is trapped in the dialog (Tab and Shift+Tab)`);
  check(await pg.evaluate(() => [...document.body.children].filter((c) => !c.classList.contains('ptx-dlg-host')).every((c) => c.hasAttribute('inert'))), `${tag}: the page behind is inert`);
  await pg.keyboard.press('Escape'); await sleep(200);
  check(await pg.evaluate(() => !document.querySelector('.ptx-dlg') && document.activeElement.id === 'ptx-a11y'), `${tag}: Esc closes and returns focus to the button`);
  check(await pg.evaluate(() => [...document.body.children].every((c) => !c.hasAttribute('inert'))), `${tag}: inert removed on close`);
  await press(pg, '#ptx-a11y'); await pg.waitForSelector('.ptx-dlg'); await pg.mouse.click(5, 5); await sleep(200); check(await pg.evaluate(() => !document.querySelector('.ptx-dlg')), `${tag}: a click on the backdrop closes`);
  // text size up to 200 %
  await press(pg, '#ptx-a11y'); await pg.waitForSelector('#ptx-sz-p'); for (let i = 0; i < 12; i++) await press(pg, '#ptx-sz-p'); await sleep(300);
  let st = await pg.evaluate(() => ({ fs: getComputedStyle(document.documentElement).fontSize, v: document.querySelector('#ptx-sz-v').textContent, dis: document.querySelector('#ptx-sz-p').disabled }));
  check(st.fs === '32px' && st.v === '200%' && st.dis, `${tag}: A+ stops at 200 % (${st.fs}, ${st.v})`);
  await press(pg, '#ptx-sz-m'); check((await lsGet(pg)).size === 190, `${tag}: A- steps back`); await press(pg, '#ptx-sz-p');
  // toggles
  const toggle = async (k) => { await pg.evaluate((id) => document.getElementById(id).click(), 'ptx-o-' + k); await sleep(120); };
  await toggle('hc'); await toggle('dys'); await toggle('rm'); await toggle('ptr'); await toggle('ul'); await toggle('fo'); await toggle('al');
  await pg.select('#ptx-theme', 'dark'); await pg.select('#ptx-ls', '2'); await pg.select('#ptx-cb', '1'); await sleep(300);
  let s = await lsGet(pg); check(s.hc && s.dys && s.rm && s.ptr && s.ul && s.fo && s.al && s.theme === 'dark' && s.ls === 2 && s.cb === 1 && s.size === 200, `${tag}: every setting is stored (${JSON.stringify(s)})`);
  const cls = await pg.evaluate(() => ({ c: document.documentElement.className, th: document.documentElement.dataset.theme, ptSt: localStorage.getItem('pt-theme'), cb: document.documentElement.dataset.ptxCb, ls: document.documentElement.dataset.ptxLs }));
  check(['ptx-hc', 'ptx-dys', 'ptx-rm', 'ptx-ptr', 'ptx-ul', 'ptx-fo'].every((c) => cls.c.includes(c)) && cls.th === 'dark' && cls.ptSt === 'dark' && cls.cb === '1' && cls.ls === '2', `${tag}: html classes / attributes applied (${cls.c})`);
  await pg.keyboard.press('Escape');
  const eff = await pg.evaluate(() => { const link = document.querySelector('main a[href], nav a'); const p = document.querySelector('main p, main li') || document.body; const cs = getComputedStyle(document.body);
    return { bg: cs.backgroundColor, fg: cs.color, ff: cs.fontFamily, ul: getComputedStyle(link).textDecorationLine, cur: getComputedStyle(document.body).cursor, lh: parseFloat(getComputedStyle(p).lineHeight) / parseFloat(getComputedStyle(p).fontSize) }; });
  check(eff.bg === 'rgb(0, 0, 0)' && eff.fg === 'rgb(255, 255, 255)', `${tag}: high contrast (dark): white on black (${eff.bg} / ${eff.fg})`);
  check(/Verdana|Dyslexic|Atkinson|Lexend/.test(eff.ff), `${tag}: dyslexia-friendly font (${eff.ff.slice(0, 50)})`); check(eff.ul.includes('underline'), `${tag}: links underlined`);
  check(/url\(/.test(eff.cur), `${tag}: large pointer`); check(eff.lh >= 2, `${tag}: line spacing 2.1 (${eff.lh.toFixed(2)})`);
  const rmv = await pg.evaluate(async () => { const m = await import('/play/scene_fx.js'); return m.prefersReducedMotion(); }); check(rmv === true, `${tag}: reduce motion switches off the board animation`);
  const anim = await pg.evaluate(() => { const d = document.createElement('div'); d.style.cssText = 'transition:opacity 5s'; document.body.append(d); const r = getComputedStyle(d).transitionDuration; d.remove(); return r; }); check(parseFloat(anim) < 0.01, `${tag}: CSS transitions are cut (${anim})`);
  await pg.keyboard.press('Tab'); const fo = await pg.evaluate(() => { const e = document.activeElement, cs = getComputedStyle(e); return cs.outlineWidth + ' ' + cs.outlineStyle + ' ' + e.tagName + '#' + e.id + '.' + e.className + (e.matches(':focus-visible') ? ' fv' : ' not-fv'); }); check(/^4px solid/.test(fo), `${tag}: stronger focus ring (${fo})`);
  // persistence
  await pg.reload({ waitUntil: 'load' }); await pg.waitForFunction(() => window.PTX && document.documentElement.classList.contains('ptx-hc')); s = await lsGet(pg);
  check(await pg.evaluate(() => getComputedStyle(document.documentElement).fontSize === '32px' && document.documentElement.dataset.theme === 'dark'), `${tag}: settings are applied again after a reload`);
  // reset
  await pg.waitForFunction(() => document.querySelector('#ptx-a11y')); await press(pg, '#ptx-a11y'); await pg.waitForSelector('#ptx-reset'); await press(pg, '#ptx-reset'); await sleep(300);
  check(await pg.evaluate(() => !document.documentElement.classList.contains('ptx-hc') && getComputedStyle(document.documentElement).fontSize === '16px' && !localStorage.getItem('ptx_v1') && !document.documentElement.dataset.theme), `${tag}: Reset all settings`);
  await ctx.close();
}
{ // defaults from prefers-* media; the panel's explicit choice wins
  const pg = await open('/jocuri/chess.html', [1366, 768], { media: [{ name: 'prefers-reduced-motion', value: 'reduce' }, { name: 'prefers-contrast', value: 'more' }, { name: 'prefers-color-scheme', value: 'dark' }] });
  const r = await pg.evaluate(() => ({ hc: document.documentElement.classList.contains('ptx-hc'), rm: document.documentElement.classList.contains('ptx-rm'), dark: document.documentElement.dataset.ptxDark, saved: localStorage.getItem('ptx_v1') }));
  check(r.hc && r.rm && r.dark === '1' && !r.saved, `defaults follow prefers-contrast / reduced-motion / color-scheme without saving anything (${JSON.stringify(r)})`);
  await pg.evaluate(() => PTX.set('hc', false)); check(await pg.evaluate(() => !document.documentElement.classList.contains('ptx-hc')), 'an explicit choice overrides the system default'); await pg.close();
}
{ // colour-blind patterns on a board (the shared 2D renderer): patterns appear for the confusable hues only
  const pg = await open('/jocuri/chess.html', [1024, 768]);
  const res = await pg.evaluate(async () => {
    const { drawScene } = await import('/play/scene.js');
    const draw = (color, cb) => { const c = document.createElement('canvas'); c.width = c.height = 120; const x = c.getContext('2d'); const s = { w: 120, h: 120, bg: '#f0e8d8', mk: ['#ffb454', '#7dcdff', '#7be0a0', '#222'], items: [['token', 60, 60, 40, 'disc', color, '', 'n']], hits: [], flat: true };
      drawScene(x, s, { scale: 1, cb }); const d = x.getImageData(0, 0, 120, 120).data; let h = 0; for (let i = 0; i < d.length; i += 4) h = (h * 31 + d[i] + d[i + 1] * 3 + d[i + 2] * 7) | 0; return h; };
    const out = {}; for (const col of ['#cc2222', '#22aa44', '#2244cc', '#ddcc22', '#eeeeee']) out[col] = [0, 1, 2, 3].map((m) => draw(col, m)); return out; });
  const diff = (a, b) => a !== b;
  check(diff(res['#cc2222'][1], res['#cc2222'][0]) && diff(res['#cc2222'][2], res['#cc2222'][0]), 'patterns: red gets hatching in deuteranopia and protanopia');
  check(diff(res['#22aa44'][1], res['#22aa44'][0]) && diff(res['#22aa44'][3], res['#22aa44'][0]), 'patterns: green gets dots in deuteranopia and tritanopia');
  check(diff(res['#2244cc'][3], res['#2244cc'][0]) && !diff(res['#2244cc'][1], res['#2244cc'][0]), 'patterns: blue is marked only for tritanopia');
  check(diff(res['#ddcc22'][1], res['#ddcc22'][0]) && diff(res['#ddcc22'][3], res['#ddcc22'][0]) && res['#ddcc22'][1] !== res['#ddcc22'][3], 'patterns: yellow has a different pattern per mode');
  check([1, 2, 3].every((m) => !diff(res['#eeeeee'][m], res['#eeeeee'][0])), 'patterns: white / grey pieces stay unmarked');
  // the setting reaches the player's own canvas
  await pg.evaluate(() => PTX.set('cb', 2)); await sleep(200); check(await pg.evaluate(() => document.documentElement.dataset.ptxCb === '2'), 'patterns: html[data-ptx-cb] follows the setting'); await pg.close();
}
{ // read aloud, haptics, shortcuts help, keyboard play, skip link
  const pg = await open('/jocuri/chess.html', [1366, 768], { ls: { ptt_a_mode: '2' } }); const tag = 'a11y-io';
  await pg.evaluate(() => PTX.set('al', true)); await sleep(100);
  await pg.evaluate(() => document.querySelector('.gp-mb')?.click()); await sleep(500);
  const sp = await pg.evaluate(() => window.__spoken.slice()); check(sp.length > 0, `${tag}: live-region updates are spoken (${JSON.stringify(sp).slice(0, 80)})`);
  const v1 = await pg.evaluate(() => window.__vib); check(v1 > 0, `${tag}: haptic pulse on a move (${v1})`);
  await pg.evaluate(() => PTX.set('hap', false)); await pg.evaluate(() => document.querySelector('.gp-mb')?.click()); await sleep(300); check(await pg.evaluate(() => window.__vib) === v1, `${tag}: haptics can be switched off`);
  await pg.evaluate(() => { window.__spoken.length = 0; }); await pg.keyboard.press('r'); await sleep(100); check((await pg.evaluate(() => window.__spoken.length)) === 1, `${tag}: R reads the status aloud`);
  await pg.keyboard.press('?'); await pg.waitForSelector('.ptx-dlg.ptx-keys'); check((await pg.evaluate(() => document.querySelectorAll('.ptx-keys li').length)) === 10, `${tag}: ? opens the shortcuts list (10 shortcuts)`); await pg.keyboard.press('Escape');
  const live0 = await pg.evaluate(() => { const l = document.querySelector('#gp-live'); return l ? l.textContent : ''; });
  await pg.focus('#gp-cv'); await pg.keyboard.press('ArrowRight'); await sleep(300); await pg.keyboard.press('Enter'); await sleep(300);
  const live1 = await pg.evaluate(() => document.querySelector('#gp-live').textContent + '|' + document.querySelector('#gp-cv').getAttribute('role') + '|' + document.querySelector('#gp-cv').getAttribute('aria-label'));
  check(/\|application\|.+/.test(live1) && live1.split('|')[0] !== live0, `${tag}: keyboard-only play: arrows move between cells, labels are announced (${live1.slice(0, 60)})`);
  const skip = await pg.evaluate(() => { const a = document.querySelector('.ptx-skip'); if (!a) return null; a.click(); return document.activeElement.id; }); check(skip === 'gp-cv', `${tag}: "skip to the board" link focuses the board (${skip})`);
  noErrs(pg, tag); await pg.close();
}
{ // reduce motion on the landing page stops the auto-scrolling carousels / idle spin
  const pg = await open('/', [1366, 768], { settle: 900 });
  await pg.evaluate(() => PTX.set('rm', true)); await sleep(400);
  const r = await pg.evaluate(() => ({ nomo: document.documentElement.classList.contains('lp-nomo'), pressed: document.querySelector('.lp-mot')?.getAttribute('aria-pressed') }));
  check(r.nomo && r.pressed !== 'false', `landing: Reduce motion stops the carousels / hero motion (${JSON.stringify(r)})`);
  await pg.evaluate(() => PTX.set('rm', false)); await sleep(300); check(await pg.evaluate(() => !document.documentElement.classList.contains('lp-nomo')), 'landing: ... and back'); await pg.close();
}

// ---------------------------------------------------------------- 4. axe-like checks
const AUDIT = () => {
  const out = []; const vis = (e) => { const r = e.getBoundingClientRect(), cs = getComputedStyle(e); return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none' && !e.closest('[hidden],[inert],[aria-hidden=true]') ; };
  const name = (e) => { const a = (k) => (e.getAttribute(k) || '').trim(); if (a('aria-label')) return a('aria-label'); const lb = a('aria-labelledby'); if (lb) { const t = lb.split(/\s+/).map((i) => (document.getElementById(i) || {}).textContent || '').join(' ').trim(); if (t) return t; }
    if (e.labels && e.labels.length) { const t = [...e.labels].map((l) => l.textContent).join(' ').trim(); if (t) return t; } if (a('title')) return a('title'); if (a('alt')) return a('alt'); if (e.tagName === 'INPUT' && /^(button|submit)$/.test(e.type) && e.value) return e.value; return (e.textContent || '').trim(); };
  for (const e of document.querySelectorAll('button, a[href], input:not([type=hidden]), select, textarea, [role=button], [role=tab], [role=checkbox], summary, canvas[role=application]')) { if (!vis(e) && !/^canvas/i.test(e.tagName)) continue; if (e.closest('[hidden]')) continue; if (!name(e)) out.push('no accessible name: ' + e.tagName.toLowerCase() + (e.id ? '#' + e.id : '') + (typeof e.className === 'string' ? '.' + e.className.split(' ')[0] : '')); }
  for (const d of document.querySelectorAll('[role=dialog]')) { if (d.getAttribute('aria-modal') !== 'true') out.push('dialog without aria-modal'); const l = d.getAttribute('aria-labelledby'); if (!l || !document.getElementById(l) || !document.getElementById(l).textContent.trim()) out.push('dialog without a label'); }
  const ids = {}; for (const e of document.querySelectorAll('[id]')) { ids[e.id] = (ids[e.id] || 0) + 1; } for (const k in ids) if (ids[k] > 1) out.push('duplicate id ' + k);
  if (!document.documentElement.lang) out.push('html without lang'); for (const i of document.images) if (i.getAttribute('alt') === null) out.push('img without alt ' + (i.getAttribute('src') || '').slice(-30));
  for (const e of document.querySelectorAll('[role=tab]')) if (!e.closest('[role=tablist]')) out.push('tab outside a tablist');
  return out;
};
const CONTRAST = (scope) => {
  const parse = (c) => { const m = /rgba?\(([\d.]+)[, ]+([\d.]+)[, ]+([\d.]+)(?:[, /]+([\d.]+))?/.exec(c); return m ? [+m[1], +m[2], +m[3], m[4] === undefined ? 1 : +m[4]] : null; };
  const lum = ([r, g, b]) => { const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
  const bgOf = (e) => { let layers = []; for (let p = e; p; p = p.parentElement) { const cs = getComputedStyle(p); if (cs.backgroundImage !== 'none' && !/^url/.test(cs.backgroundImage) ) return null; if (cs.backgroundImage !== 'none') return null; const c = parse(cs.backgroundColor); if (c && c[3] > 0) { layers.push(c); if (c[3] >= 0.99) break; } }
    let base = [255, 255, 255]; if (!layers.length || layers[layers.length - 1][3] < 0.99) base = getComputedStyle(document.documentElement).colorScheme.includes('dark') && !layers.length ? [18, 18, 18] : [255, 255, 255];
    for (let i = layers.length - 1; i >= 0; i--) { const [r, g, b, a] = layers[i]; base = [r * a + base[0] * (1 - a), g * a + base[1] * (1 - a), b * a + base[2] * (1 - a)]; } return base; };
  const out = []; const root = scope ? document.querySelector(scope) : document.body; if (!root) return ['no scope ' + scope];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT); let tn;
  while ((tn = walker.nextNode())) {
    const t = tn.textContent.trim(); const e = tn.parentElement; if (!t || !e || /^(SCRIPT|STYLE|NOSCRIPT|OPTION)$/.test(e.tagName)) continue;
    const r = e.getBoundingClientRect(), cs = getComputedStyle(e); if (r.width < 1 || r.height < 1 || cs.visibility === 'hidden' || cs.display === 'none' || e.closest('[hidden],[aria-hidden=true],.sr,.gp-sr,.sr-only,canvas')) continue;
    if (e.closest('[disabled],[aria-disabled=true]') || (e.closest('label') && e.closest('label').querySelector(':disabled'))) continue;
    let op = 1; for (let p = e; p; p = p.parentElement) op *= parseFloat(getComputedStyle(p).opacity); if (op < 0.05) continue;
    const bg = bgOf(e); if (!bg) continue; const fg = parse(cs.color); if (!fg) continue;
    const mixed = [fg[0] * fg[3] * op + bg[0] * (1 - fg[3] * op), fg[1] * fg[3] * op + bg[1] * (1 - fg[3] * op), fg[2] * fg[3] * op + bg[2] * (1 - fg[3] * op)];
    const L1 = lum(mixed), L2 = lum(bg), ratio = (Math.max(L1, L2) + 0.05) / (Math.min(L1, L2) + 0.05);
    const size = parseFloat(cs.fontSize), large = size >= 24 || (size >= 18.66 && parseInt(cs.fontWeight) >= 700);
    if (ratio < (large ? 3 : 4.5)) out.push(ratio.toFixed(2) + ' ' + t.slice(0, 24) + ' (' + e.tagName.toLowerCase() + (e.id ? '#' + e.id : '') + ')');
  }
  return out;
};
for (const [url, vp] of [['/', [1280, 800]], ['/jocuri/chess.html', [1280, 800]], ['/jocuri/chess.html', [390, 844]], ['/play/?g=chess', [390, 844]], ['/ro/', [390, 844]], ['/yi/', [390, 844]]]) {
  const pg = await open(url, vp, { settle: 700 }); const tag = `axe ${url} ${vp[0]}`;
  const a0 = await pg.evaluate(AUDIT); check(!a0.length, `${tag}: roles / names / ids / lang ${a0.slice(0, 4).join('; ')}`);
  // widgets in both dialogs (normal + dark + high contrast)
  for (const [btn, label] of [['#ptx-a11y', 'a11y'], ['#ptx-share', 'share']]) {
    await press(pg, btn); await pg.waitForSelector('.ptx-dlg'); await sleep(250);
    const a1 = await pg.evaluate(AUDIT); check(!a1.length, `${tag}: ${label} dialog roles / names ${a1.slice(0, 4).join('; ')}`);
    for (const mode of ['light', 'dark', 'hc-light', 'hc-dark']) {
      await pg.evaluate((m) => { PTX.set('theme', /dark/.test(m) ? 'dark' : 'light', true); PTX.set('hc', /hc/.test(m), true); }, mode); await sleep(200);
      const c = await pg.evaluate(CONTRAST, '.ptx-dlg'); check(!c.length, `${tag}: ${label} dialog contrast >= 4.5 in ${mode} ${c.slice(0, 3).join('; ')}`);
    }
    await pg.evaluate(() => { PTX.reset(); }); await pg.keyboard.press('Escape'); await sleep(150);
  }
  await pg.evaluate(() => { PTX.set('theme', 'light', true); PTX.set('hc', true, true); }); await sleep(300);
  let c = await pg.evaluate(CONTRAST); check(!c.length, `${tag}: the whole page has contrast >= 4.5 in high-contrast mode (light) ${c.slice(0, 5).join('; ')}`);
  await pg.evaluate(() => { PTX.set('theme', 'dark', true); }); await sleep(300); c = await pg.evaluate(CONTRAST); check(!c.length, `${tag}: ... and in dark ${c.slice(0, 5).join('; ')}`);
  const hov = await pg.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1); check(hov, `${tag}: no horizontal overflow in high contrast`);
  noErrs(pg, tag); await pg.close();
}
for (const l of ['en', 'ro', 'de', 'fr', 'tr', 'ru', 'yi']) {   // 7 languages incl. yi (RTL)
  const S = STR(l), E = STR('en'); const pg = await open('/jocuri/chess.html?lang=' + l, [390, 844], { ls: { 'pt-lang': l } }); const tag = `i18n ${l}`;
  await pg.waitForFunction((x) => document.documentElement.lang === x, {}, l);
  await pg.evaluate(() => PTX.load()); await sleep(500);
  const lab = await pg.evaluate(() => [document.querySelector('#ptx-share').getAttribute('aria-label'), document.querySelector('#ptx-a11y').getAttribute('aria-label'), document.querySelector('#gp-bauto').getAttribute('aria-label')]);
  check(lab[0] === S.share && lab[1] === S.a11y && lab[2] === S.auto, `${tag}: dock labels are translated (${lab.join(' / ')})`);
  await press(pg, '#ptx-a11y'); await pg.waitForSelector('.ptx-dlg'); await sleep(300);
  const d = await pg.evaluate(() => { const dlg = document.querySelector('.ptx-dlg'), r = dlg.getBoundingClientRect(); return { title: document.querySelector('#ptx-dlg-t').textContent, dir: getComputedStyle(dlg).direction, over: dlg.scrollWidth > dlg.clientWidth + 1, inV: r.left >= -1 && r.right <= innerWidth + 1, labels: [...dlg.querySelectorAll('label, button, option')].map((e) => e.textContent.trim()).filter((t) => !t), raw: [...dlg.querySelectorAll('label, button, h2')].map((e) => e.textContent.trim()).filter((t) => /^[a-z]_[a-z0-9]+$/.test(t)) }; });
  check(d.title === S.a11y_t, `${tag}: panel title (${d.title})`); check(d.dir === (l === 'yi' ? 'rtl' : 'ltr'), `${tag}: direction ${d.dir}`); check(!d.over && d.inV, `${tag}: the panel fits a phone without sideways scrolling`); check(!d.labels.length && !d.raw.length, `${tag}: no empty / untranslated labels`);
  if (l !== 'en') { const same = Object.keys(E).filter((k) => S[k] === E[k] && !['t_auto', 'n_mail', 'n_link', 'ls0', 'cb1', 'cb2', 'cb3', 'k_undo', 'k_hint', 'k_fs', 'k_say', 'k_help', 'auto_h', 'cb0', 't_ls'].includes(k) && E[k].length > 6); check(same.length < 8, `${tag}: strings are translated (${same.length} equal to English: ${same.slice(0, 5).join(',')})`); }
  await pg.keyboard.press('Escape'); await press(pg, '#ptx-share'); await pg.waitForSelector('#ptx-copy'); await sleep(300);
  const sh = await pg.evaluate(() => ({ t: document.querySelector('#ptx-dlg-t').textContent, c: document.querySelector('#ptx-copy').textContent, lang: /lang=(\w+)/.exec(document.querySelector('#ptx-url').value)?.[1] }));
  check(sh.t === S.share_t && sh.c === S.n_copy && sh.lang === l, `${tag}: share dialog (${sh.t}, ${sh.c}, lang=${sh.lang})`);
  noErrs(pg, tag); await pg.close();
}
await browser.close(); srv.close();
console.log(bad ? `FAIL: ${bad} problem(s), ${n} checks passed` : `OK: test_ptx (${n} checks)`);
process.exit(bad ? 1 : 0);
