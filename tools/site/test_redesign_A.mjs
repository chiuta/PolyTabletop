// Browser test of the redesign prototype A "Dock" (docs/redesign/A): phone 390x844, tablet 820x1180, desktop 1440x900.
// For each of: lobby, chess (2D perfect information), mau_mau (hidden-information cards), hex (3D-heavy hex board) it checks:
// no console errors, no horizontal scroll, touch targets >= 44 px (also with the panels open), the REAL engine starts and one move is played
// by clicking the board (+ the AI answers), the 3D toggle works (orbit / zoom change the camera), language switcher (27, Yiddish = RTL).
// Engine: docs/play/pkg (real wasm, built by CI) if it exists; else the native bridge tools/site/bridge (cargo build --offline there;
// binary path in $PT_BRIDGE or /tmp/tgt_S/debug/polytabletop-bridge); else the engine part is skipped.
// Run: node tools/site/test_redesign_A.mjs   (skips with exit 0 without Chrome/puppeteer)   Screenshots: /tmp/adv/redesign_A/
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url'; import { spawn } from 'node:child_process';
const here = path.dirname(fileURLToPath(import.meta.url)), DOCS = path.join(here, '..', '..', 'docs');
const req = createRequire(import.meta.url);
let puppeteer;
for (const m of ['puppeteer-core', 'puppeteer', '/tmp/pp/node_modules/puppeteer-core', '/opt/npm-tools/node_modules/puppeteer-core']) { try { puppeteer = req(m); break; } catch (e) { /* next */ } }
const chrome = process.env.CHROME || ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => fs.existsSync(p));
if (!puppeteer || !chrome || !fs.existsSync(path.join(DOCS, 'redesign', 'A', 'index.html'))) { console.log('SKIP: no puppeteer/Chrome or docs/redesign/A'); process.exit(0); }
const OUT = process.env.SHOTS || '/tmp/adv/redesign_A'; fs.mkdirSync(OUT, { recursive: true });
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.webmanifest': 'application/manifest+json', '.css': 'text/css', '.wasm': 'application/wasm' };

// ---- engine: real pkg | native bridge | none
const realPkg = process.env.PT_REAL_PKG === '1' && fs.existsSync(path.join(DOCS, 'play', 'pkg', 'polytabletop_web.js'));   // the committed snapshot of the engine (docs/play/pkg, see pages.yml) may be days older than the code under test: opt in only
let bridge = null, bridgePort = 0;
if (!realPkg) {
  const bin = process.env.PT_BRIDGE || '/tmp/tgt_S/debug/polytabletop-bridge';
  if (fs.existsSync(bin)) {
    bridge = spawn(bin, ['0'], { stdio: ['ignore', 'pipe', 'inherit'] });
    bridgePort = await new Promise((ok) => bridge.stdout.once('data', (d) => ok(+String(d).match(/PORT (\d+)/)[1])));
  }
}
const haveEngine = realPkg || !!bridge;
const SHIM = `const call=(f,...a)=>{const x=new XMLHttpRequest();x.open('GET','/__bridge?f='+f+a.map(v=>'&a='+encodeURIComponent(String(v))).join(''),false);x.send();if(x.status!==200)throw new Error(x.responseText);return x.responseText};
export default async function(){}
export const games_json=l=>call('games_json',l),rules_text=(i,l)=>call('rules_text',i,l),set_ai=(a,b)=>{call('set_ai',a,b)};
export class Match{constructor(id,m,s){this.h=call('new',id,m,s)}free(){if(this.h!=null){call('free',this.h);this.h=null}}
render(){return call('render',this.h)}moves(){return call('moves',this.h)}play(m){return call('play',this.h,m)}ai_turn(){return call('ai_turn',this.h)==='true'}ai_step(){return call('ai_step',this.h)}
scene_json(w,d,t){return call('scene_json',this.h,w,d,t)}scene3d_json(...a){return call('scene3d_json',this.h,...a)}scene3d_click(...a){return call('scene3d_click',this.h,...a)}
cam3_orbit(...a){return call('cam3_orbit',this.h,...a)}cam3_zoom(...a){return call('cam3_zoom',this.h,...a)}cam3_pan(...a){return call('cam3_pan',this.h,...a)}cam3_reset(){return call('cam3_reset',this.h)}cam3_preset(t){return call('cam3_preset',this.h,t)}cam3_json(){return call('cam3_json',this.h)}
scene_click(i){return call('scene_click',this.h,i)}scene_reset(){call('scene_reset',this.h)}to_move(){return +call('to_move',this.h)}outcome(){return call('outcome',this.h)}show_mover(){call('show_mover',this.h)}}
Match.prototype.scene3d_json=Match.prototype.scene3d_json;`;
const srv = http.createServer((q, r) => {
  const u = q.url.split('?')[0];
  if (u === '/__bridge' && bridge) { http.get({ host: '127.0.0.1', port: bridgePort, path: '/c?' + q.url.split('?')[1] }, (x) => { r.writeHead(x.statusCode, { 'Content-Type': 'text/plain; charset=utf-8' }); x.pipe(r); }).on('error', () => { r.writeHead(502); r.end('bridge'); }); return; }
  if (u === '/play/pkg/polytabletop_web.js' && bridge) { r.writeHead(200, { 'Content-Type': MIME['.js'] }); r.end(SHIM); return; }
  let p = decodeURIComponent(u); if (p.endsWith('/')) p += 'index.html';
  const f = path.join(DOCS, p);
  if (!f.startsWith(DOCS) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { r.writeHead(404); r.end('nf'); return; }
  r.writeHead(200, { 'Content-Type': MIME[path.extname(f)] || 'application/octet-stream' }); fs.createReadStream(f).pipe(r);
});
await new Promise((ok) => srv.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${srv.address().port}`;
const browser = await puppeteer.launch({ executablePath: chrome, headless: true, args: ['--no-sandbox', '--disable-gpu', '--disable-dev-shm-usage'] });
let bad = 0; const fail = (m) => { bad++; console.log('FAIL', m); }; const ok = (m) => console.log('ok  ', m);
const VPS = [['phone', 390, 844, true], ['tablet', 820, 1180, true], ['desktop', 1440, 900, false]];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function open(url, vp, lang, theme = 'dark') {
  const pg = await browser.newPage(); const errs = [];
  await pg.setViewport({ width: vp[1], height: vp[2], deviceScaleFactor: 1, hasTouch: vp[3], isMobile: vp[3] });
  pg.on('pageerror', (e) => errs.push('pageerror: ' + e.message));
  pg.on('console', (m) => { if (m.type() === 'error') errs.push('console: ' + m.text().slice(0, 200)); });
  pg.on('requestfailed', (r) => errs.push('requestfailed: ' + r.url()));
  pg.on('response', (r) => { if (r.status() >= 400) errs.push('http ' + r.status() + ': ' + r.url()); });
  await pg.evaluateOnNewDocument((l, th) => { try { localStorage.setItem('ptt_debug', '1'); localStorage.setItem('ptt_lang', l); localStorage.setItem('ptt_theme', th); localStorage.removeItem('ptt_3d'); } catch (e) { /* */ } }, lang || 'en', theme);
  await pg.goto(base + url, { waitUntil: 'load' });
  return { pg, errs };
}
const targets = (pg) => pg.evaluate(() => {
  const out = [];
  for (const n of document.querySelectorAll('button,a[href],input:not([type=hidden]),select,summary,[role=tab]')) {
    if (n.closest('[inert],[hidden]') || n.classList.contains('skip')) continue;
    const cs = getComputedStyle(n); if (cs.visibility === 'hidden' || cs.display === 'none') continue;
    const r = n.getBoundingClientRect(); if (r.width < 1 || r.height < 1) continue;
    if (r.right < 0 || r.left > innerWidth || r.bottom < 0 || r.top > innerHeight) continue;   // scrolled out / off-screen
    let w = r.width, h = r.height;
    if (n.type === 'checkbox') { const l = n.closest('label'); if (l) { const q = l.getBoundingClientRect(); w = q.width; h = q.height; } }
    if (w < 43.5 || h < 43.5) out.push(`${n.tagName.toLowerCase()}#${n.id || ''}.${String(n.className).slice(0, 30)} "${(n.getAttribute('aria-label') || n.textContent || '').trim().slice(0, 20)}" ${Math.round(w)}x${Math.round(h)}`);
  }
  return out;
});
const noScroll = (pg) => pg.evaluate(() => [document.documentElement.scrollWidth, document.body.scrollWidth, innerWidth]);
async function checkLayout(pg, tag) {
  const [a, b, w] = await noScroll(pg);
  if (a > w || b > w) fail(`${tag}: horizontal scroll ${a}/${b} > ${w}`);
  const t = await targets(pg); if (t.length) fail(`${tag}: touch targets < 44 px: ${t.slice(0, 5).join(' | ')}`);
}
const settle = async (pg) => { await pg.waitForFunction(() => document.querySelector('#status')?.textContent || document.querySelector('.lobby h1'), { timeout: 20000 }); await sleep(250); };
const hist = (pg) => pg.evaluate(() => window.__PTA?.hist().length ?? -1);
const bboxOf = async (pg, sel) => pg.evaluate((s) => { const r = document.querySelector(s).getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; }, sel);
async function waitAi(pg) { await pg.waitForFunction(() => { const g = window.__PTA?.game(); return g && !g.aiTurn() && !window.__PTA.player.busy; }, { timeout: 20000 }); }

// play one human move on the 2D board by really clicking hit targets: a single hit whose token is a legal move (cards, cells),
// or two hits whose tokens concatenate to a legal move (chess: "e2" then "e4")
async function playOne2D(pg, tag) {
  const before = await hist(pg);
  const seqs = await pg.evaluate(() => {
    const P = window.__PTA, S = P.scene(), mv = P.game().moves(), set = new Set(mv), H = S.hits, out = [];
    H.forEach((h, i) => { if (mv.some((m) => m === h.t || m.split(/\s+/).includes(h.t))) out.push([i]); });
    if (!out.length) H.forEach((h, i) => { if (!h.t && mv.length === 1) out.push([i]); });   // a forced draw: the stock pile has no move token
    if (!out.length) H.forEach((a, i) => H.forEach((b, j) => { if (i !== j && set.has(a.t + b.t)) out.push([i, j]); }));
    return out.slice(0, 3);
  });
  for (const seq of seqs) {
    for (const k of seq) {
      const c = await pg.evaluate((k) => {
        const S = window.__PTA.scene(); const h = S.hits[k].s; const cv = document.querySelector('#cv').getBoundingClientRect();
        const cx = h[0] === 'r' ? h[1] + h[3] / 2 : h[1], cy = h[0] === 'r' ? h[2] + h[4] / 2 : h[2];
        return { x: cv.left + cx * (cv.width / S.w), y: cv.top + cy * (cv.height / S.h) };
      }, k);
      await pg.mouse.click(c.x, c.y); await sleep(200);
    }
    if ((await hist(pg)) > before) return true;
    await pg.keyboard.press('Escape'); await sleep(100);
  }
  fail(`${tag}: could not play a move by clicking the 2D board (${JSON.stringify(seqs)})`); return false;
}
// 3D: probe the engine for a screen position that plays, then really click there
async function playOne3D(pg, tag) {
  const before = await hist(pg);
  const pos = await pg.evaluate(() => {
    const P = window.__PTA, G = P.game(), st = P.stage3().st, v = st.cam, cv = document.querySelector('#cv3').getBoundingClientRect();
    G.scene3d_json(st.w, st.h, v.yaw, v.pitch, v.dist, 0, true);
    for (let y = 40; y < st.h - 60; y += 16) for (let x = 10; x < st.w - 10; x += 16) {
      const r = JSON.parse(G.scene3d_click(x, y, st.w, st.h, v.yaw, v.pitch, v.dist)); G.resetPick();
      if (r.a === 'play') return { x: cv.left + x, y: cv.top + y, m: r.m };
    }
    return null;
  });
  if (!pos) { fail(`${tag}: no clickable cell found in 3D`); return false; }
  await pg.mouse.click(pos.x, pos.y); await sleep(500);
  if ((await hist(pg)) > before) return true;
  fail(`${tag}: 3D click did not play (${pos.m})`); return false;
}

const GAMES = [['chess', 'g/chess.html', false], ['mau_mau', 'g/mau_mau.html', false], ['hex', 'g/hex.html', true]];
for (const vp of VPS) {
  const V = vp[0];
  // ---- lobby
  { const { pg, errs } = await open('/redesign/A/index.html', vp); await settle(pg); await checkLayout(pg, `lobby/${V}`);
    const n = await pg.evaluate(() => document.querySelectorAll('.ccard').length); if (n !== 14) fail(`lobby/${V}: ${n} category cards`);
    await pg.screenshot({ path: `${OUT}/lobby_${V}.png` });
    // language switcher: all 27, Yiddish flips to RTL, no overflow
    await pg.click('#nv-lang'); await sleep(700); await checkLayout(pg, `lobby-lang/${V}`);
    const nl = await pg.evaluate(() => document.querySelectorAll('.lb').length); if (nl !== 27) fail(`lobby/${V}: ${nl} languages`);
    await pg.screenshot({ path: `${OUT}/lang_${V}.png` });
    for (const l of ['yi', 'hy', 'ro']) {
      await pg.evaluate((l) => document.querySelector(`.lb[data-l="${l}"]`).click(), l);
      await pg.waitForFunction((l) => document.documentElement.lang === l && document.querySelector('.tag').textContent !== 'Table games without borders.', { timeout: 8000 }, l).catch(() => {}); await sleep(200);
      const d = await pg.evaluate(() => [document.documentElement.lang, document.documentElement.dir, document.querySelector('.display').textContent, document.querySelector('.tag').textContent]);
      if (d[0] !== l || d[1] !== (l === 'yi' ? 'rtl' : 'ltr') || !d[3] || d[3] === 'Table games without borders.') fail(`lobby/${V}: language ${l} -> ${JSON.stringify(d)}`);
      if (l === 'yi') { await checkLayout(pg, `lobby-yi/${V}`); await pg.screenshot({ path: `${OUT}/lobby_yi_${V}.png` }); }
      await pg.click('#nv-lang').catch(() => {}); await sleep(400);
    }
    if (errs.length) fail(`lobby/${V}: ${errs.slice(0, 3).join(' ; ')}`); else ok(`lobby/${V}`);
    await pg.close(); }
  // ---- games
  for (const [id, url, heavy3] of GAMES) {
    const tag = `${id}/${V}`;
    const { pg, errs } = await open('/redesign/A/' + url, vp);
    if (!haveEngine) { await sleep(1500); await checkLayout(pg, tag + ' (no engine)'); await pg.close(); continue; }
    await settle(pg); await pg.waitForFunction(() => window.__PTA && window.__PTA.game(), { timeout: 20000 });
    await checkLayout(pg, tag);
    const st0 = await pg.evaluate(() => document.querySelector('#status').textContent); if (!st0) fail(`${tag}: empty status`);
    // open every panel and re-check layout/targets
    await pg.evaluate(() => document.querySelector('#bset').click()); await sleep(500); await checkLayout(pg, tag + ' settings'); await pg.evaluate(() => document.querySelector('#bset').click());
    if (vp[1] < 1100) { await pg.evaluate(() => document.querySelector('#nv-games').click()); await sleep(800); await checkLayout(pg, tag + ' browser'); await pg.keyboard.press('Escape'); await sleep(700); }
    await pg.evaluate(() => document.querySelector('#nv-learn').click()); await sleep(900); await checkLayout(pg, tag + ' learn');
    const steps = await pg.evaluate(() => document.querySelectorAll('.steps li').length); if (id === 'chess' && !steps) fail(`${tag}: no tutorial steps`);
    await pg.evaluate(() => document.querySelector('#tab-rules').click()); await sleep(300);
    const rl = await pg.evaluate(() => document.querySelector('.rules').textContent.length); if (rl < 40) fail(`${tag}: rules text empty`);
    await pg.evaluate(() => document.querySelector('#tab-moves').click()); await sleep(200);
    if (vp[1] < 1100) { await pg.keyboard.press('Escape'); await sleep(700); }
    // 2D move + AI answer
    if (!heavy3) {
      if (await playOne2D(pg, tag)) { await waitAi(pg); const h = await hist(pg); if (h < 3 && !(await pg.evaluate(() => window.__PTA.game().outcome() || window.__PTA.game().toMove() === 1))) fail(`${tag}: AI did not answer (hist ${h})`); else ok(`${tag}: move played + AI answered`); }
      await pg.screenshot({ path: `${OUT}/${id}_${V}_2d.png` });
    }
    // 3D toggle, orbit, zoom
    await pg.evaluate(() => document.querySelector('#b3').click()); await sleep(700);
    const v3 = await pg.evaluate(() => ({ vis: !document.querySelector('.c3').hidden, w: document.querySelector('#cv3').width, draws: window.__PTA.stage3().st.draws, y: window.__PTA.stage3().st.cam.yaw }));
    if (!v3.vis || v3.w < 100 || !(v3.draws > 0)) fail(`${tag}: 3D view did not start ${JSON.stringify(v3)}`);
    const bb = await bboxOf(pg, '#cv3'); const cx = bb.x + bb.w / 2, cy = bb.y + bb.h / 2;
    await pg.mouse.move(cx, cy); await pg.mouse.down(); await pg.mouse.move(cx + 90, cy + 20, { steps: 6 }); await pg.mouse.up(); await sleep(300);
    await pg.mouse.wheel({ deltaY: -240 }); await sleep(300);
    const v3b = await pg.evaluate(() => ({ y: window.__PTA.stage3().st.cam.yaw, d: window.__PTA.stage3().st.cam.dist }));
    if (Math.abs(v3b.y - v3.y) < 0.01) fail(`${tag}: orbit did not change the camera`); else if (v3b.d >= 1) fail(`${tag}: zoom did not change the camera`);
    await checkLayout(pg, tag + ' 3d');
    if (heavy3) { if (await playOne3D(pg, tag)) { await waitAi(pg); ok(`${tag}: 3D move played + AI answered`); } }
    await pg.screenshot({ path: `${OUT}/${id}_${V}_3d.png` });
    await pg.evaluate(() => document.querySelector('#b3').click()); await sleep(400);
    // undo (only when a human move was recorded) and hint
    if (!heavy3) {
      const h1 = await hist(pg); const replay = await pg.evaluate(() => window.__PTA.player.replay);
      await pg.evaluate(() => document.querySelector('#bundo').click()); await sleep(300); const h2 = await hist(pg);
      if (!replay) fail(`${tag}: the engine deal is not replayable (Match seed ignored), so undo/hint are disabled`);
      else if (h2 < h1) { const mine = await pg.evaluate(() => { const G = window.__PTA.game(); return !G.outcome() && !G.aiTurn() && G.toMove() === 1 && !window.__PTA.player.busy; }); if (mine) ok(`${tag}: undo ${h1}->${h2}, my turn again`); else fail(`${tag}: undo ${h1}->${h2} but it is not my turn`); }
      else fail(`${tag}: undo did nothing (${h1} -> ${h2})`);
      if (replay) { await pg.evaluate(() => document.querySelector('#bhint').click()); await sleep(1500);
        const ts = await pg.evaluate(() => document.querySelector('#toast').textContent); if (!ts) fail(`${tag}: hint gave no toast`); else ok(`${tag}: hint "${ts}"`); }
    }
    // next game by keyboard
    const g0 = await pg.evaluate(() => document.body.dataset.g); await pg.keyboard.press(']'); await sleep(1500);
    const g1 = await pg.evaluate(() => [document.body.dataset.g, location.pathname, document.querySelector('#status').textContent]);
    if (g1[0] === g0 || !g1[1].endsWith(g1[0] + '.html') || !g1[2]) fail(`${tag}: next game via ] failed ${JSON.stringify(g1)}`);
    const ee = errs.filter((e) => !/favicon/.test(e)); if (ee.length) fail(`${tag}: ${ee.slice(0, 3).join(' ; ')}`);
    await pg.close();
  }
}
// phone gestures: swipe up on the dock opens the game sheet, swipe down on its handle closes it; sideways swipe in the title zone changes game
if (haveEngine) {
  const { pg, errs } = await open('/redesign/A/g/chess.html', VPS[0], 'ro'); await settle(pg); await pg.waitForFunction(() => window.__PTA && window.__PTA.game());
  const swipe = async (x0, y0, x1, y1) => { await pg.touchscreen.touchStart(x0, y0); for (let i = 1; i <= 6; i++) { await pg.touchscreen.touchMove(x0 + ((x1 - x0) * i) / 6, y0 + ((y1 - y0) * i) / 6); await sleep(16); } await pg.touchscreen.touchEnd(); await sleep(700); };
  await swipe(60, 810, 60, 560);
  if (!(await pg.evaluate(() => document.querySelector('#browser').classList.contains('open')))) fail('gesture: swipe up on the dock did not open the game sheet'); else ok('gesture: swipe up opens the game sheet');
  const gb = await bboxOf(pg, '#browser .grab');
  await swipe(gb.x + gb.w / 2, gb.y + 20, gb.x + gb.w / 2, gb.y + 420);
  if (await pg.evaluate(() => document.querySelector('#browser').classList.contains('open'))) fail('gesture: swipe down on the handle did not close the sheet'); else ok('gesture: swipe down closes the game sheet');
  const g0 = await pg.evaluate(() => document.body.dataset.g);
  await swipe(270, 40, 40, 44); const g1 = await pg.evaluate(() => document.body.dataset.g);
  await swipe(110, 40, 340, 44); const g2 = await pg.evaluate(() => document.body.dataset.g);
  if (g1 === g0 || g2 !== g0) fail(`gesture: sideways swipe ${g0} -> ${g1} -> ${g2}`); else ok(`gesture: swipe left/right ${g0} -> ${g1} -> ${g0}`);
  // search in the sheet is diacritic-insensitive and works in another language
  await pg.evaluate(() => document.querySelector('#nv-games').click()); await sleep(700);
  await pg.type('#q', 'sah'); await sleep(300);
  const r1 = await pg.evaluate(() => [...document.querySelectorAll('#browser .gi')].map((a) => a.dataset.id));
  if (!r1.includes('chess')) fail('search "sah" does not find chess (Romanian title Șah)'); else ok('search: "sah" -> chess');
  if (errs.filter((e) => !/favicon/.test(e)).length) fail('gestures: ' + errs[0]); await pg.close();
}
// hot-seat cover for a hidden-information game
if (haveEngine) {
  const { pg, errs } = await open('/redesign/A/g/mau_mau.html', VPS[0]); await settle(pg);
  await pg.evaluate(() => { const s = document.querySelector('#mode'); s.value = '2'; s.dispatchEvent(new Event('change')); }); await sleep(600);
  const cov = await pg.evaluate(() => !document.querySelector('.cover').hidden);
  if (!cov) fail('hot-seat: cover not shown for a hidden-information game'); else { await pg.click('.cover button'); await sleep(300); if (await pg.evaluate(() => !document.querySelector('.cover').hidden)) fail('hot-seat: cover did not open'); else ok('hot-seat cover'); }
  if (errs.length) fail('hot-seat: ' + errs[0]); await pg.close();
}
{ const { pg } = await open('/redesign/A/index.html', VPS[2], 'en', 'light'); await settle(pg); await checkLayout(pg, 'lobby-light/desktop'); await pg.screenshot({ path: `${OUT}/lobby_light_desktop.png` }); await pg.close(); }
await browser.close(); srv.close(); if (bridge) bridge.kill();
console.log(bad ? `FAILED: ${bad}` : 'redesign A: all checks passed' + (haveEngine ? (realPkg ? ' (real wasm)' : ' (native bridge)') : ' (engine part skipped)'));
process.exit(bad ? 1 : 0);
