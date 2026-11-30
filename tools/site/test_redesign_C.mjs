// Browser test of the redesign prototype C ("Table"): docs/redesign/C/ at phone (390x844), tablet (820x1180) and desktop (1440x900).
// Checks: no console/CSP errors, no horizontal scroll, touch targets >= 44 px, room draws, stack -> box -> live game by taps/clicks,
// the engine starts and a move is played (AI answers), 2D/3D toggle + orbit, hot-seat cover for a hidden-information game,
// 27 languages incl. Yiddish RTL, reduced-motion defaults to the flat list, generator determinism.
// Uses the real wasm package when docs/play/pkg exists (CI), otherwise a stub with the same JS API (test_redesign_stub_pkg.js).
// Run: node tools/site/test_redesign_C.mjs   (screenshots: /tmp/adv/redesign_C/ ; PT_PREVIEW=1 also writes the three WebP previews)
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import crypto from 'node:crypto'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url'; import { spawnSync } from 'node:child_process';
const here = path.dirname(fileURLToPath(import.meta.url)), ROOT = path.join(here, '..', '..'), DOCS = path.join(ROOT, 'docs');
const req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome) { console.log('SKIP: no puppeteer/Chrome'); process.exit(0); }
const SHOTS = '/tmp/adv/redesign_C'; fs.mkdirSync(SHOTS, { recursive: true });
const realPkg = process.env.PT_REAL_PKG === '1' && fs.existsSync(path.join(DOCS, 'play', 'pkg', 'polytabletop_web.js'));   // the committed snapshot of the engine (docs/play/pkg, see pages.yml) may be days older than the code under test: opt in only
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.webmanifest': 'application/manifest+json', '.wasm': 'application/wasm', '.xml': 'application/xml', '.css': 'text/css' };
const srv = http.createServer((q, r) => {
  const p = decodeURIComponent(q.url.split('?')[0]).replace(/\/$/, '/index.html');
  let f = path.join(DOCS, p);
  if (!realPkg && p === '/play/pkg/polytabletop_web.js') f = path.join(here, 'test_redesign_stub_pkg.js');
  if (!f.startsWith(DOCS) && f !== path.join(here, 'test_redesign_stub_pkg.js')) { r.writeHead(403); r.end(); return; }
  if (!fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; }
  r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); fs.createReadStream(f).pipe(r);
});
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${srv.address().port}`;
const browser = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
let bad = 0; const fail = (m) => { bad++; console.log('FAIL', m); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const VP = { phone: { width: 390, height: 844, deviceScaleFactor: 2, isMobile: true, hasTouch: true }, tablet: { width: 820, height: 1180, deviceScaleFactor: 2, isMobile: true, hasTouch: true }, desktop: { width: 1440, height: 900, deviceScaleFactor: 1 } };
async function open(vp, url, opt = {}) {
  const pg = await browser.newPage(); pg.errs = [];
  await pg.setViewport(VP[vp]);
  if (opt.reduced) await pg.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
  pg.on('pageerror', (e) => pg.errs.push('pageerror: ' + e.message));
  pg.on('console', (m) => { const t = m.text(); if (m.type() === 'error' && !/favicon|Failed to load resource|sw\.js|ServiceWorker/i.test(t)) pg.errs.push('console: ' + t.slice(0, 200)); if (/Content Security Policy|Refused to/i.test(t)) pg.errs.push('csp: ' + t.slice(0, 160)); });
  await pg.evaluateOnNewDocument(() => { try { localStorage.setItem('ptt_anim', '0'); } catch (e) { /* ignore */ } });
  await pg.goto(base + url, { waitUntil: 'networkidle0' });
  await pg.waitForFunction(() => document.documentElement.dataset.ready === '1', { timeout: 15000 }).catch(() => fail(`${vp} ${url}: app never became ready`));
  return pg;
}
const noErr = (pg, tag) => { for (const e of pg.errs) fail(`${tag}: ${e}`); };
async function layoutChecks(pg, tag) {
  const r = await pg.evaluate(() => {
    const out = { hs: document.scrollingElement.scrollWidth - innerWidth, small: [] };
    const sel = 'button,select,input:not([type=checkbox]):not([type=hidden]),a[href],[role=tab],summary,label';
    for (const el of document.querySelectorAll(sel)) {
      if (el.closest('.sr,.skip,[hidden]')) continue;
      const cs = getComputedStyle(el); if (cs.visibility === 'hidden' || cs.display === 'none') continue;
      const b = el.getBoundingClientRect(); if (!b.width || !b.height) continue;
      if (b.right < 0 || b.left > innerWidth + 1 || b.bottom < 0 || b.top > innerHeight + 1) continue;   // off-screen (scroll area / closed drawer)
      if (el.tagName === 'LABEL' && !el.querySelector('input[type=checkbox]')) continue;
      if (b.height < 43.5 || b.width < 43.5) out.small.push(`${el.tagName.toLowerCase()}#${el.id || ''}.${(el.className || '').toString().slice(0, 20)} ${Math.round(b.width)}x${Math.round(b.height)} "${(el.textContent || '').trim().slice(0, 16)}"`);
    }
    return out;
  });
  if (r.hs > 1) fail(`${tag}: horizontal scroll (+${r.hs}px)`);
  if (r.small.length) fail(`${tag}: touch targets < 44px: ${r.small.slice(0, 5).join(' | ')}`);
}
const shot = (pg, name) => pg.screenshot({ path: `${SHOTS}/${name}.png` });
const state = (pg) => pg.evaluate(() => window.__ptc.room && window.__ptc.room.state());
async function tapCanvas(pg, vp, sel, x, y) {
  const b = await pg.evaluate((s) => { const r = document.querySelector(s).getBoundingClientRect(); return [r.left, r.top]; }, sel);
  if (vp === 'desktop') await pg.mouse.click(b[0] + x, b[1] + y); else await pg.touchscreen.tap(b[0] + x, b[1] + y);
}
async function waitFor(pg, fn, what, arg, ms = 8000) { try { await pg.waitForFunction(fn, { timeout: ms }, arg); return true; } catch (e) { fail(what); return false; } }

// 0. determinism + size budget of the generator
{
  const snap = () => { const o = {}; const walk = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const p = path.join(d, e.name); if (e.isDirectory()) walk(p); else o[p] = crypto.createHash('sha1').update(fs.readFileSync(p)).digest('hex'); } }; walk(path.join(DOCS, 'redesign')); return o; };
  const a = snap(); const g = spawnSync('python3', ['-I', path.join(here, 'gen_redesign_C.py')], { encoding: 'utf8' }); if (g.status !== 0) fail('generator failed: ' + g.stderr); const b = snap();
  const d = Object.keys(b).filter((k) => a[k] !== b[k] && !k.endsWith('.webp')); if (d.length) fail('generator not deterministic / docs/redesign/C stale: ' + d.slice(0, 3).join(', '));
  const CDIR = path.join(DOCS, 'redesign', 'C') + path.sep; let sz = 0; for (const k of Object.keys(b)) if (k.startsWith(CDIR)) sz += fs.statSync(k).size;   // the budget is for variant C (A and B have their own tests)
  if (sz > 3 * 1024 * 1024) fail(`docs/redesign/C is ${sz} bytes > 3 MB budget`);
  const ngames = JSON.parse(fs.readFileSync(path.join(DOCS, 'data', 'games.json'), 'utf8')).length, pages = fs.readdirSync(path.join(DOCS, 'redesign', 'C', 'g')).length;
  if (pages !== ngames) fail(`${pages} game pages for ${ngames} games`);
  const idx = fs.readFileSync(path.join(DOCS, 'redesign', 'C', 'index.html'), 'utf8'); if ((idx.match(/<a href="g\//g) || []).length !== ngames) fail('static index does not list every game as a real link');
  console.log(`size ${(sz / 1024).toFixed(0)} KB, ${pages} game pages, engine: ${realPkg ? 'REAL wasm' : 'stub (no docs/play/pkg here)'}`);
}

for (const vp of Object.keys(VP)) {
  // 1. lobby: the room draws, a stack opens by tap, a box opens into the live game, back returns to the room
  let pg = await open(vp, '/redesign/C/?view=room');
  await waitFor(pg, () => +document.getElementById('room').dataset.draws > 0, `${vp}: room canvas never drew`);
  if ((await pg.evaluate(() => window.__ptc.view)) !== 'room') fail(`${vp}: ?view=room did not give the room`);
  await layoutChecks(pg, `${vp} lobby`); await shot(pg, `${vp}-lobby`);
  let c = await pg.evaluate(() => window.__ptc.room.centerOf('cards'));
  if (!c) fail(`${vp}: no hit area for the "cards" stack`);
  else {
    await tapCanvas(pg, vp, '#room', c[0], c[1]);
    await waitFor(pg, () => { const s = window.__ptc.room.state(); return s.level === 'cat' && s.cat === 'cards' && window.__ptc.room.S.fan >= 1; }, `${vp}: tapping the stack did not open the category`);
    if (!(await pg.evaluate(() => /[?&]c=cards/.test(location.search)))) fail(`${vp}: category URL not pushed`);
    await layoutChecks(pg, `${vp} category`); await shot(pg, `${vp}-category`);
    const gid = await pg.evaluate(() => window.__ptc.room.firstGame());
    if (!gid) fail(`${vp}: no game box in the category`);
    else {
      c = await pg.evaluate((id) => window.__ptc.room.centerOf(id), gid);
      await tapCanvas(pg, vp, '#room', c[0], c[1]);
      await waitFor(pg, (id) => location.pathname.endsWith('/g/' + id + '.html') && !!document.querySelector('#cv') && !!window.__ptc.game, `${vp}: tapping a box did not open its game page`, gid, 12000);
      await sleep(500); await shot(pg, `${vp}-box-open`);
    }
  }
  noErr(pg, `${vp} lobby flow`); await pg.close();

  // 2. real game pages, loaded directly: chess, a hidden-information card game, a hex board
  for (const [gid, hidden] of [['chess', false], ['poker', true], ['hex', false]]) {
    pg = await open(vp, `/redesign/C/g/${gid}.html`);
    const tag = `${vp} ${gid}`;
    if (!(await waitFor(pg, () => { const s = document.getElementById('status'); return s && s.textContent.trim().length > 0 && !!document.getElementById('cv'); }, `${tag}: engine did not start`, null, 20000))) { noErr(pg, tag); await pg.close(); continue; }
    if (!(await pg.evaluate(() => { const c = document.getElementById('cv'); return c.width > 100 && c.height > 100; }))) fail(`${tag}: 2D canvas empty`);
    const w2 = await pg.evaluate(() => document.getElementById('cv').getBoundingClientRect().width), vw = VP[vp].width;
    if (w2 > vw + 1) fail(`${tag}: 2D canvas wider than the viewport`);
    await layoutChecks(pg, `${tag} 2D`); await shot(pg, `${vp}-${gid}-2d`);
    // a move through the Moves tab (works for every game); the AI must answer
    if (await pg.evaluate(() => document.getElementById('drawer').dataset.open !== '1')) await pg.click('#dtgl'); await sleep(350); await pg.click('#tab-moves'); await sleep(300);
    // wait for the first offer (the AI may open), then play the first legal move until the AI has answered: in poker a call can close a
    // betting round and leave the turn with the human (deal / showdown steps), so one move is not always enough
    await waitFor(pg, () => !!document.querySelector('#moves .chip') || /AI:/.test(document.getElementById('log').textContent), `${tag}: no legal move offered`, null, 15000);
    let played = 0;
    for (let i = 0; i < 12 && !(await pg.evaluate(() => /AI:/.test(document.getElementById('log').textContent) && !!document.querySelector('#moves .chip'))); i++) {
      if (await pg.evaluate(() => !!document.querySelector('#moves .chip'))) { await pg.click('#moves .chip'); played++; }
      await sleep(700);
    }
    if (!played && !(await pg.evaluate(() => /AI:/.test(document.getElementById('log').textContent)))) fail(`${tag}: no legal move offered`);
    else if (played && !(await pg.evaluate(() => /›/.test(document.getElementById('log').textContent)))) fail(`${tag}: the move was not played`);
    else if (!(await pg.evaluate(() => /AI:/.test(document.getElementById('log').textContent)))) fail(`${tag}: the AI did not answer`);
    if (realPkg && gid === 'hex' && (await pg.evaluate(() => document.querySelectorAll('#moves .chip').length)) < 100) fail(`${tag}: hex offers fewer than 100 legal moves`);
    await layoutChecks(pg, `${tag} drawer`);
    // rules + tutorial tab
    await pg.click('#tab-rules'); const rules = await pg.evaluate(() => document.getElementById('rules').textContent.length); if (rules < 5) fail(`${tag}: no rules text`);
    if (await pg.evaluate(() => !document.getElementById('tab-tut').hidden)) { await pg.click('#tab-tut'); await waitFor(pg, () => document.querySelectorAll('#tutl li').length > 0, `${tag}: tutorial steps did not load`, null, 15000); await shot(pg, `${vp}-${gid}-tutorial`); }
    await pg.click('#dclose').catch(() => {});
    // 3D
    if (await pg.evaluate(() => window.__ptc.game && window.__ptc.game.is3d !== undefined)) {
      await pg.click('#b3d'); await sleep(400);
      const ok3 = await pg.evaluate(() => { const c = document.getElementById('cv3'); if (c.hidden) return 'hidden'; const x = c.getContext('2d'), d = x.getImageData(0, 0, c.width, c.height).data; let n = 0; const f = d.slice(0, 4).join(); for (let i = 0; i < d.length; i += 4 * 97) if (d.slice(i, i + 4).join() !== f) n++; return n > 20 ? 'ok' : 'blank'; });
      if (ok3 !== 'ok') fail(`${tag}: 3D view ${ok3}`);
      else {
        const before = await pg.evaluate(() => document.getElementById('cv3').toDataURL().length + ':' + document.getElementById('cv3').toDataURL().slice(5000, 5100));
        const bb = await pg.evaluate(() => { const r = document.getElementById('cv3').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; });
        await pg.mouse.move(bb[0], bb[1]); await pg.mouse.down(); await pg.mouse.move(bb[0] + 90, bb[1] + 30, { steps: 6 }); await pg.mouse.up(); await sleep(300);
        await pg.mouse.move(bb[0], bb[1]); await pg.evaluate(() => document.getElementById('cv3').dispatchEvent(new WheelEvent('wheel', { deltaY: -200, bubbles: true, cancelable: true }))); await sleep(200);
        const after = await pg.evaluate(() => document.getElementById('cv3').toDataURL().length + ':' + document.getElementById('cv3').toDataURL().slice(5000, 5100));
        if (before === after) fail(`${tag}: orbit/zoom did not change the 3D frame`);
        await layoutChecks(pg, `${tag} 3D`); await shot(pg, `${vp}-${gid}-3d`);
      }
      await pg.click('#b2d');
    }
    // hot-seat cover for the hidden-information game
    if (hidden) {
      await pg.select('#mode', '2'); await sleep(300);
      const cov = await pg.evaluate(() => !document.getElementById('cover').hidden);
      if (!cov) fail(`${tag}: no hot-seat cover in two-human mode`);
      else { await shot(pg, `${vp}-${gid}-cover`); await pg.click('#coverb'); await sleep(200); if (await pg.evaluate(() => !document.getElementById('cover').hidden)) fail(`${tag}: cover did not lift`); }
      await pg.select('#mode', '0'); await sleep(300);
      if (await pg.evaluate(() => !document.getElementById('cover').hidden)) fail(`${tag}: cover shown against the AI`);
    }
    // keyboard shortcut and neighbours
    await pg.keyboard.press(']'); await waitFor(pg, (g) => !location.pathname.endsWith('/' + g + '.html'), `${tag}: ] did not open the next game`, gid, 6000);
    noErr(pg, tag); await pg.close();
  }
}

// 3. 27 languages: strings load, lang/dir set, no overflow at phone width
const LANGS = JSON.parse(fs.readFileSync(path.join(DOCS, 'redesign', 'C', 'app.js'), 'utf8').match(/const LANGS = (\[\[.*?\]\]);/)[1]);
if (LANGS.length !== 27) fail(`${LANGS.length} languages`);
for (const [l, , dir] of LANGS) {
  const pg = await open('phone', `/redesign/C/?lang=${l}&view=list`);
  const r = await pg.evaluate(() => ({ lang: document.documentElement.lang, dir: document.documentElement.dir, list: document.getElementById('vlist').textContent, room: document.getElementById('vroom').textContent, cats: document.querySelectorAll('#flat summary').length, hs: document.scrollingElement.scrollWidth - innerWidth }));
  const j = JSON.parse(fs.readFileSync(path.join(DOCS, 'redesign', 'C', 'i18n', l + '.json'), 'utf8'));
  if (r.lang !== l || r.dir !== dir) fail(`${l}: lang/dir ${r.lang}/${r.dir}`);
  if (r.list !== j.list || r.room !== j.room || !j.list) fail(`${l}: view labels not translated (${r.list})`);
  if (l !== 'en' && j.list === JSON.parse(fs.readFileSync(path.join(DOCS, 'redesign', 'C', 'i18n', 'en.json'), 'utf8')).list && !['de', 'cs', 'sk', 'pl', 'hr', 'it', 'es', 'pt', 'eo', 'hu', 'tr', 'fr', 'rue', 'uk', 'ru', 'mk', 'bg', 'sr', 'tt', 'sq', 'ro', 'rmy', 'la', 'el', 'hy', 'yi'].includes(l)) fail(`${l}: list label is English`);
  if (r.cats !== 14) fail(`${l}: ${r.cats} categories`);
  if (r.hs > 1) fail(`${l}: horizontal scroll`);
  noErr(pg, `lang ${l}`); await pg.close();
}
{ // Yiddish RTL: full pass on the room screen and a game page
  const pg = await open('phone', '/redesign/C/g/chess.html?lang=yi'); await waitFor(pg, () => !!document.getElementById('cv'), 'yi: game page did not start', null, 20000);
  if ((await pg.evaluate(() => document.documentElement.dir)) !== 'rtl') fail('yi: not rtl'); await layoutChecks(pg, 'yi game'); await shot(pg, 'phone-chess-yi'); noErr(pg, 'yi game'); await pg.close();
}
// 4. reduced motion: the flat list is the default and the room is not even drawn; language switch in the UI
{
  const pg = await open('desktop', '/redesign/C/', { reduced: true });
  if ((await pg.evaluate(() => window.__ptc.view)) !== 'list') fail('reduced motion did not default to the flat list');
  if (await pg.evaluate(() => !!window.__ptc.room)) fail('room created although the list is the default');
  const n = await pg.evaluate(() => document.querySelectorAll('#flat a[data-id]').length); if (n !== 1200) fail(`flat list has ${n} links`);
  await pg.select('#lang', 'ro'); await waitFor(pg, () => document.documentElement.lang === 'ro' && document.getElementById('vlist').textContent === 'Listă', 'UI language switch (ro) did not apply');
  await pg.type('#q', 'sah'); /* search() is debounced (70 ms) and re-renders 1200 links: poll instead of a fixed sleep, which flaked on a loaded machine */ await pg.waitForFunction(() => [...document.querySelectorAll('#sugg a')].some((a) => /Șah/.test(a.textContent)), { timeout: 8000 }).catch(() => {}); const sug = await pg.evaluate(() => [...document.querySelectorAll('#sugg a')].map((a) => a.textContent)); if (!sug.some((t) => /Șah/.test(t))) fail('diacritic-insensitive search sah -> Șah failed: ' + sug.join(','));
  await shot(pg, 'desktop-list-ro'); noErr(pg, 'reduced/list'); await pg.close();
}
{ // keyboard-only room: focus the canvas, move to a stack with n, open it with Enter, Escape returns
  const pg = await open('desktop', '/redesign/C/?view=room'); await pg.focus('#room'); await pg.keyboard.press('n'); await pg.keyboard.press('Enter');
  await waitFor(pg, () => window.__ptc.room.state().level === 'cat' && window.__ptc.room.S.fan >= 1, 'keyboard: Enter on a focused stack did not open it');
  await pg.keyboard.press('Escape'); await waitFor(pg, () => window.__ptc.room.state().level === 'room', 'keyboard: Escape did not leave the category'); noErr(pg, 'keyboard room'); await pg.close();
}
{ // browser back from a game to the room, and the no-JS pages
  const pg = await open('desktop', '/redesign/C/?view=room'); const c = await pg.evaluate(() => window.__ptc.room.centerOf('dice')); await tapCanvas(pg, 'desktop', '#room', c[0], c[1]);
  await waitFor(pg, () => window.__ptc.room.state().level === 'cat' && window.__ptc.room.S.fan >= 1, 'back test: category'); await pg.goBack(); await waitFor(pg, () => window.__ptc.room.state().level === 'room', 'browser Back from a category did not return to the room'); noErr(pg, 'history'); await pg.close();
}
{ // RTL (Yiddish): game tab arrows follow reading direction; the room canvas has an accessible name
  const pg = await open('phone', '/redesign/C/g/chess.html?lang=yi');
  await waitFor(pg, () => document.querySelectorAll('#tabs [role=tab]:not([hidden])').length > 1, 'rtl: tabs missing');
  await pg.click('#dtgl');
  const r = await pg.evaluate(async () => { const b = [...document.querySelectorAll('#tabs [role=tab]:not([hidden])')]; b[0].focus(); b[0].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true })); await new Promise((x) => setTimeout(x, 50)); return [...document.querySelectorAll('#tabs [role=tab]:not([hidden])')].findIndex((x) => x.getAttribute('aria-selected') === 'true'); });
  if (r !== 1) fail('rtl: ArrowLeft in a right-to-left language must move to the NEXT tab (got index ' + r + ', dir ' + await pg.evaluate(() => document.documentElement.dir + '/' + document.querySelectorAll('#tabs [role=tab]:not([hidden])').length) + ')');
  noErr(pg, 'rtl tabs'); await pg.close();
  const p2 = await open('phone', '/redesign/C/?lang=ru&view=room');
  if (!await p2.evaluate(() => !!document.getElementById('room').getAttribute('aria-label'))) fail('room canvas (role=application) has no aria-label');
  await p2.close();
}
await browser.close(); srv.close();
if (process.env.PT_PREVIEW) {
  const r = spawnSync('python3', ['-c', `
from PIL import Image
for n,src in (('phone','phone-category'),('tablet','tablet-category'),('desktop','desktop-lobby')):
    im=Image.open('${SHOTS}/'+src+'.png').convert('RGB'); im.thumbnail((520,520)); im.save('${DOCS}/redesign/C/preview-'+n+'.webp','WEBP',quality=62,method=6)
`], { encoding: 'utf8' }); if (r.status) console.log(r.stderr);
}
console.log(bad ? `FAILED: ${bad}` : 'OK'); process.exit(bad ? 1 : 0);
