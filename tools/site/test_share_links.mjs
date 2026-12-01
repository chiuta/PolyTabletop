// Share links, JavaScript side: tools/site/ptx/ptl.js against the golden vectors of tools/share/vectors.json (the Rust twin is
// polytabletop-games/tests/share_links.rs, which reads the same file). Pure module: no browser needed.  Run: node tools/site/test_share_links.mjs
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import * as L from './ptx/ptl.js';
const V = JSON.parse(readFileSync(new URL('../share/vectors.json', import.meta.url), 'utf8'));
let n = 0; const ok = (c, m) => { assert.ok(c, m); n++; }; const eq = (a, b, m) => { assert.deepEqual(a, b, m); n++; };
eq(V.base, L.ORIGIN + '/play/', 'base');
const kinds = new Set();
for (const c of V.cases) {
  const p = { g: c.g, s: c.s, h: c.h, l: c.l, lang: c.lang, mv: c.mv };
  eq(L.urlPlain(p, V.base), c.plain, c.name + ': plain link');
  eq(L.urlPlain(p, L.ORIGIN + '/jocuri/' + c.g + '.html'), c.game_page, c.name + ': game page link');
  eq(L.check(c.g, c.s, c.h, c.mv), c.c, c.name + ': check value');
  const forms = [c.plain, c.plain.replace('#', '?'), c.game_page, c.plain + '\nrest of a pasted text', c.plain.replace('#play', '?g=other&x=1#play'), c.compressed_rust, c.compressed_js];
  for (const f of forms) {
    ok(typeof f === 'string' && f, c.name + ': form present');
    const r = await L.parseFull(f);
    ok(r.ok, c.name + ': ' + JSON.stringify(r) + ' for ' + String(f).slice(0, 80));
    eq([r.pos.g, r.pos.s, r.pos.h, r.pos.mv, r.pos.l, r.pos.lang, r.pos.source], [c.g, c.s, c.h, c.mv, c.l, c.lang, 'v1'], c.name + ': ' + String(f).slice(0, 60));
  }
  const b = await L.best(p, V.base);
  eq(b.kind, c.kind, c.name + ': kind of the handed-out link');
  if (b.kind !== 'long') ok(b.url.length <= L.SOFT_URL, c.name + ': length ' + b.url.length);
  if (b.kind === 'plain') eq(b.url.length, c.best_len, c.name + ': length of the handed-out link');   // compressed lengths differ by implementation (zlib vs miniz)
  eq((await L.parseFull(b.url)).pos.mv, c.mv, c.name + ': handed-out link restores the moves');
  kinds.add(b.kind);
}
ok(kinds.has('plain') && kinds.has('compressed') && kinds.has('long'), 'all three kinds are covered: ' + [...kinds]);
ok(Math.max(...V.cases.map((c) => c.mv.length)) >= 300, 'a long transcript is in the file');
for (const b of V.bad) { const r = await L.parseFull(b.link); ok(!r.ok && r.error === b.error, 'bad link ' + b.error + ': ' + b.link.slice(0, 90) + ' -> ' + JSON.stringify(r).slice(0, 80)); }
for (const l of V.legacy) {
  const r = L.parse(l.link); ok(r.ok, 'legacy ' + l.link);
  const g = r.pos.g || V.cases[0].g;   // an older web fragment names no game: the page knows it
  eq([g, r.pos.s, r.pos.h, r.pos.l, r.pos.mv, r.pos.source], [l.g, l.s, l.h, l.l, l.mv, l.source], 'legacy ' + l.link);
}
// things only the browser side checks
{
  const p = { g: 'chess', s: 42, h: '1', mv: ['e2e4'] }, u = L.urlPlain(p);
  ok(!(await L.parseFull(u.replace('&s=42', '&s=9007199254740993'))).ok, 'a seed beyond 2^53 - 1 is refused (the browser cannot restore the deal exactly)');
  eq(L.parse('https://polytabletop.chiuta.ro/play/?g=go&seed=18446744073709551615&h=1').ok, false, 'old GUI link with a 64-bit seed: refused gracefully');
  ok(L.parse('#play&s=5&m=0').ok && L.parse('#play&s=5&m=0').pos.g === '', 'old web fragment without a game id');
  eq([L.modeOf('1'), L.modeOf('2'), L.modeOf('b'), L.sideOf(0), L.sideOf(1), L.sideOf(2)], [0, 1, 2, '1', '2', 'b'], 'side <-> mode');
  eq((await L.parseFull(L.urlPlain({ ...p, h: 'b', mv: ['a b~c', 'ț', '日本'] }))).pos.mv, ['a b~c', 'ț', '日本'], 'odd characters');
  const bomb = L.urlPlain({ ...p, mv: [] }).replace('&c=', '&mz=' + L.b64enc(new Uint8Array(4)) + '&c=');
  ok(!(await L.parseFull(bomb)).ok, 'garbage mz is refused');
  ok(!(await L.parseFull('x'.repeat(L.MAX_IN + 1))).ok, 'oversized input');
  for (let i = 0; i < 300; i++) { const t = u.slice(0, 20 + (i * 7) % (u.length - 20)); const r = await L.parseFull(t); ok(!r.ok || r.pos.g === 'chess', 'truncated link never loads a wrong position'); }
}
console.log('share links (JS): ' + n + ' checks, ' + V.cases.length + ' golden cases, ' + V.bad.length + ' rejected links, ' + V.legacy.length + ' older links');
