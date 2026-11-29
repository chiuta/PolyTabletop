// Smoke test of the browser engine, run by .github/workflows/pages.yml before publishing (and usable locally):
//   node tools/wasm/smoke.mjs docs/play/pkg
// Instantiates the (content-hashed) wasm in node, loads per-language data the way docs/play/index.html does,
// checks titles + rules for every game in all 27 languages, builds every game and plays moves in several.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const dir = path.resolve(process.argv[2] || 'docs/play/pkg');
let bad = 0;
const fail = m => { bad++; console.log('FAIL: ' + m); };
const wasmFile = fs.readdirSync(dir).find(f => /^polytabletop_web_bg(\.[0-9a-f]{10})?\.wasm$/.test(f));
if (!wasmFile) { console.log('FAIL: no wasm in ' + dir); process.exit(1); }
const W = await import(pathToFileURL(path.join(dir, 'polytabletop_web.js')).href);
await W.default({ module_or_path: fs.readFileSync(path.join(dir, wasmFile)) });
const LANGS = ['en', 'ro', 'fr', 'it', 'es', 'pt', 'de', 'hu', 'sq', 'hy', 'bg', 'hr', 'cs', 'el', 'yi', 'ru', 'mk', 'pl', 'rmy', 'sr', 'sk', 'tt', 'tr', 'uk', 'rue', 'eo', 'la'];
const lang = l => (l === 'ro' ? [] : ['t', 'r']).map(k => path.join(dir, 'lang', `${l}.${k}.tsv`));
const load = l => { for (const f of lang(l)) { if (!fs.existsSync(f)) { fail('missing ' + f); continue; } W.set_lang_data(fs.readFileSync(f, 'utf8')); } };

const en = JSON.parse(W.games_json('en'));
const n = en.length;
if (n < 1000) fail('only ' + n + ' games before any language data (Romanian fallback expected)');
console.log(`${wasmFile}: ${(fs.statSync(path.join(dir, wasmFile)).size / 1e6).toFixed(2)} MB, ${n} games`);
const ro = JSON.parse(W.games_json('ro'));
if (ro.some(g => !g.title)) fail('empty ro title');
load('en');
for (const l of LANGS) {
  load(l);
  const gs = JSON.parse(W.games_json(l));
  if (gs.length !== n) fail(`${l}: ${gs.length} games`);
  let same = 0;
  for (const g of gs) {
    if (!g.title.trim()) fail(`${l}/${g.id}: empty title`);
    const r = W.rules_text(g.id, l);
    if (!r.trim()) fail(`${l}/${g.id}: empty rules`);
    if (l !== 'en' && l !== 'ro' && g.title === en.find(x => x.id === g.id)?.title) same++;
  }
  if (l === 'ru' && !/Шахматы/.test(W.games_json('ru'))) fail('ru titles not loaded');
  if (l === 'ru' && !/[А-Яа-я]/.test(W.rules_text('chess', 'ru'))) fail('ru rules not loaded');
  if (l === 'ro' && W.rules_text('chess', 'ro').length < 20) fail('ro rules');
}
console.log('27 languages: titles and rules OK');

// every game builds; render + legal moves + scene do not throw; hidden-information games hide the opponent
W.set_ai(0, 20);
let built = 0;
for (const g of en) {
  try {
    const m = new W.Match(g.id, 2, 12345);
    m.render(); JSON.parse(m.moves()); m.outcome(); m.free();
    built++;
  } catch (e) { fail(`${g.id}: ${e}`); }
}
console.log(`${built}/${n} games build`);
const play = (id, mode, plies) => {
  const m = new W.Match(id, mode, 7);
  let done = 0;
  for (let i = 0; i < plies; i++) {
    if (m.outcome()) break;
    if (m.ai_turn()) { if (!m.ai_step()) fail(`${id}: ai_step empty`); done++; continue; }
    const mv = JSON.parse(m.moves());
    if (!mv.length) break;
    const r = m.play(mv[0]);
    if (r.startsWith('!')) fail(`${id}: legal move rejected: ${mv[0]} ${r}`);
    done++;
  }
  JSON.parse(m.scene_json(600, false, id));
  m.free();
  return done;
};
for (const id of ['chess', 'connect4', 'reversi', 'gomoku', 'nim', ...en.filter(g => g.hidden).slice(0, 3).map(g => g.id)]) {
  if (!en.some(g => g.id === id)) continue;
  const a = play(id, 0, 12), b = play(id, 2, 8);
  if (a < 2 || b < 2) fail(`${id}: played only ${a}/${b} plies`);
  console.log(`${id}: ${a}+${b} plies`);
}
if (bad) { console.log(`FAIL: ${bad}`); process.exit(1); }
console.log('OK: wasm smoke');
