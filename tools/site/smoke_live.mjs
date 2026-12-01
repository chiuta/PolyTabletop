// Post-deploy smoke test of the LIVE site: is everything that only exists after the CI deploy step (the wasm engine docs/play/pkg: glue, hashed wasm, per-language
// files) really being served, and are the pages that depend on it (game page, /play, redesign A/B/C), the service worker, sitemaps, language files and media there?
//   node tools/site/smoke_live.mjs [BASE_URL] [--docs DIR] [--wait SECONDS] [--sample N]
// BASE_URL default https://polytabletop.chiuta.ro (CNAME). Every check is retried until --wait seconds (default 0; the workflows use 150) have passed, to absorb
// CDN propagation. --docs DIR (fallback when git is not available): the sample of N (default 60) files, taken with a fixed stride from the tracked docs/ tree (git ls-tree HEAD), is
// requested with HEAD too (a file that exists in the repository but not on the site = the site is incomplete). Exit 0 = all good; 1 = something is missing
// (the line "MISSING-ENGINE" is printed when the engine itself is, which is what the watchdog re-deploys for). Dependencies: none (node >= 18).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const here = path.dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i < 0 ? d : args[i + 1]; };
const BASE = (args.find((a) => /^https?:\/\//.test(a)) || 'https://polytabletop.chiuta.ro').replace(/\/+$/, '');
const DOCS = path.resolve(opt('--docs', path.join(here, '..', '..', 'docs')));
const WAIT = +opt('--wait', 0) * 1000, SAMPLE = +opt('--sample', 60);
const CI = !!process.env.GITHUB_ACTIONS;

const get = async (p, method = 'GET') => {
  const r = await fetch(BASE + p, { method, redirect: 'follow', headers: { 'cache-control': 'no-cache', pragma: 'no-cache', 'user-agent': 'polytabletop-smoke/1' }, signal: AbortSignal.timeout(30000) });
  return r;
};
const text = (min = 1, must = []) => async (r) => { const t = await r.text(); if (t.length < min) throw new Error('only ' + t.length + ' bytes'); for (const m of must) if (!t.includes(m)) throw new Error('does not contain ' + JSON.stringify(m)); return t; };
const ctype = (r, re) => { const c = r.headers.get('content-type') || ''; if (!re.test(c)) throw new Error('content-type ' + c); };

let wasmName = '';
const CHECKS = [
  // ---- the engine: the one thing only the CI deploy produces
  { n: 'engine glue', p: '/play/pkg/polytabletop_web.js', engine: true, f: async (r) => { ctype(r, /javascript/i); const t = await text(20000)(r); const m = /polytabletop_web_bg\.[0-9a-f]{10}\.wasm/.exec(t); if (!m) throw new Error('no hashed wasm name in the glue'); wasmName = m[0]; } },
  { n: 'engine wasm', p: () => '/play/pkg/' + (wasmName || 'polytabletop_web_bg.wasm'), engine: true, f: async (r) => { const b = new Uint8Array(await r.arrayBuffer()); if (b.length < 1e6) throw new Error('only ' + b.length + ' bytes'); if (b[0] !== 0 || b[1] !== 0x61 || b[2] !== 0x73 || b[3] !== 0x6d) throw new Error('not a wasm file'); } },
  ...['en.t', 'en.r', 'de.t', 'de.r'].map((k) => ({ n: 'engine lang ' + k, p: `/play/pkg/lang/${k}.tsv`, engine: true, f: text(200) })),
  // ---- pages that run the engine, and what they load
  { n: 'game page', p: '/jocuri/hanafuda.html', f: text(20000, ['gp-host', 'embed/game.js']) },
  { n: 'game page 2', p: '/jocuri/go.html', f: text(20000, ['gp-host']) },
  { n: 'player module game.js', p: '/jocuri/embed/game.js', f: text(1000, ['engine.js']) },
  { n: 'player module engine.js', p: '/jocuri/embed/engine.js', f: text(500, ['polytabletop_web']) },
  { n: 'player strings ro', p: '/jocuri/embed/i18n/ro.json', f: text(200) },
  { n: 'shared widgets ptx.js', p: '/ptx/ptx.js', f: text(3000, ['PTX']) },
  { n: 'shared widgets dialogs', p: '/ptx/ptx-ui.js', f: text(3000, ['ptx-dlg']) },
  { n: 'shared widgets strings yi', p: '/ptx/i18n/yi.json', f: text(500, ['a11y_t']) },
  { n: 'engine recovery module', p: '/play/engine_retry.js', f: text(1000, ['retryEngine']) },
  { n: '/play', p: '/play/', f: text(20000, ['pkg/polytabletop_web.js']) },
  { n: '/play tutorials', p: '/play/tutorials.json', f: text(200) },
  { n: 'game tutorial json', p: '/jocuri/tut/hanafuda.json', f: text(50) },
  { n: 'game list json', p: '/jocuri/list/en.json', f: text(1000) },
  { n: 'redesign A', p: '/redesign/A/', f: text(500) },
  { n: 'redesign A game', p: '/redesign/A/g/hanafuda.html', f: text(500) },
  { n: 'redesign B', p: '/redesign/B/', f: text(500) },
  { n: 'redesign C', p: '/redesign/C/', f: text(500) },
  { n: 'redesign C engine.js', p: '/redesign/C/engine.js', f: text(300, ['polytabletop_web']) },
  // ---- the rest of the site
  { n: 'home', p: '/', f: text(5000) },
  { n: 'landing ro', p: '/ro/', f: text(5000) },
  { n: 'games list page', p: '/jocuri/', f: text(5000) },
  { n: 'language file', p: '/i18n/ro.js', f: text(200) },
  { n: 'titles json', p: '/data/games.json', f: text(1000) },
  { n: 'service worker', p: '/sw.js', f: text(1000, ['polytabletop-']) },
  { n: 'sitemap index', p: '/sitemap.xml', f: text(200, ['<sitemapindex']) },
  { n: 'sitemap games 1', p: '/sitemap-games-1.xml', f: text(1000, ['<urlset']) },
  { n: 'sitemap pages', p: '/sitemap-pages.xml', f: text(500, ['<urlset']) },
  { n: 'robots', p: '/robots.txt', f: text(10, ['Sitemap:']) },
  { n: 'manifest', p: '/manifest.webmanifest', f: text(50) },
  { n: 'og image', p: '/og.png', f: async (r) => { ctype(r, /image\/png/); if ((await r.arrayBuffer()).byteLength < 2000) throw new Error('tiny'); } },
  { n: 'game screenshot', p: '/media/hanafuda/shot1.webp', f: async (r) => { ctype(r, /image\//); if ((await r.arrayBuffer()).byteLength < 1000) throw new Error('tiny'); } },
  { n: '404 page', p: '/this-page-does-not-exist-smoke', status: 404, f: text(200) },
];

// a deterministic sample of the tracked docs/ files (not the engine: it is not in the repository): each must be served
function sample() {
  const REPO = path.join(here, '..', '..');
  let all = [];
  try {   // the file list from git (a sparse / treeless checkout has no docs/ on disk)
    all = execFileSync('git', ['-C', REPO, 'ls-tree', '-r', '--name-only', 'HEAD', 'docs/'], { encoding: 'utf8', maxBuffer: 1 << 28 }).split('\n').filter(Boolean).map((f) => f.slice(4)).sort();
  } catch (e) {
    const walk = (d, rel) => { if (!fs.existsSync(d)) return; for (const e of fs.readdirSync(d, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) { const r = rel + '/' + e.name; if (e.isDirectory()) walk(path.join(d, e.name), r); else all.push(r.slice(1)); } };
    walk(DOCS, '');
  }
  const files = all.map((f) => '/' + f).filter((f) => !f.startsWith('/play/pkg/') && !/\.(md|txt)$/.test(f) && !f.includes('/.') && f !== '/CNAME');
  const step = Math.max(1, Math.floor(files.length / SAMPLE));
  return files.filter((_, i) => i % step === 0).slice(0, SAMPLE);
}
for (const f of sample()) CHECKS.push({ n: 'sample ' + f, p: encodeURI(f), method: 'HEAD', f: async () => {} });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function run(c) {
  const t0 = Date.now();
  for (let i = 0; ; i++) {
    try {
      const p = typeof c.p === 'function' ? c.p() : c.p;
      const r = await get(p, c.method || 'GET');
      const want = c.status || 200;
      if (r.status !== want) throw new Error('HTTP ' + r.status);
      await c.f(r);
      return null;
    } catch (e) {
      if (Date.now() - t0 + 15000 > WAIT) return String(e && e.message || e);
      await sleep(15000);
    }
  }
}

const bad = [];
let engineBad = false;
for (const c of CHECKS) {
  const err = await run(c);
  const p = typeof c.p === 'function' ? c.p() : c.p;
  if (err && c.optional) { console.log('skip  ' + c.n + ' (' + err + ')'); continue; }
  console.log((err ? 'FAIL  ' : 'ok    ') + c.n + '  ' + p + (err ? '  -> ' + err : ''));
  if (err) { bad.push(c.n + ': ' + err); if (c.engine) engineBad = true; if (CI) console.log(`::error title=live site: ${c.n}::${p} ${err}`); }
}
// the deployed commit is the one in this checkout? (information only: a newer push may be on its way)
try {
  const live = await (await get('/sw.js')).text(), mine = (() => { try { return execFileSync('git', ['-C', path.join(here, '..', '..'), 'show', 'HEAD:docs/sw.js'], { encoding: 'utf8', maxBuffer: 1 << 26 }); } catch (e) { return fs.readFileSync(path.join(DOCS, 'sw.js'), 'utf8'); } })();
  const cn = (t) => (/polytabletop-([0-9a-f]{10})/.exec(t) || [])[1];
  if (cn(live) && cn(mine) && cn(live) !== cn(mine)) console.log(`::warning::the live service worker (${cn(live)}) is not the one of this checkout (${cn(mine)}): a newer deploy is pending or this checkout is newer`);
} catch (e) { /* docs/ not here */ }
if (engineBad) console.log('MISSING-ENGINE');
console.log(bad.length ? `\n${bad.length} of ${CHECKS.length} checks FAILED on ${BASE}` : `\nall ${CHECKS.length} checks passed on ${BASE}`);
process.exit(bad.length ? 1 : 0);
