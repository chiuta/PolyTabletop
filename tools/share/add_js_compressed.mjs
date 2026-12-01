// Adds the compressed links made by the JavaScript implementation (tools/site/ptx/ptl.js, CompressionStream) to tools/share/vectors.json:
// the Rust implementation compresses with miniz_oxide, the browser with zlib, so the bytes differ and each side must read the other's.
// Run after `PTL_REGEN=1 cargo test -p polytabletop-games --test share_links` (see SHARE_LINKS.md, section 9).
import { readFileSync, writeFileSync } from 'node:fs';
import { urlCompressed } from '../site/ptx/ptl.js';
const file = new URL('./vectors.json', import.meta.url);
const v = JSON.parse(readFileSync(file, 'utf8'));
for (const c of v.cases) c.compressed_js = await urlCompressed({ g: c.g, s: c.s, h: c.h, l: c.l, lang: c.lang, mv: c.mv }, v.base);
const lines = v.cases.map((c) => '  ' + JSON.stringify(c));
const bad = v.bad.map((b) => '  ' + JSON.stringify(b)), legacy = v.legacy.map((b) => '  ' + JSON.stringify(b));
writeFileSync(file, '{\n"version":' + v.version + ',\n"base":' + JSON.stringify(v.base) + ',\n"note":' + JSON.stringify(v.note) + ',\n"cases":[\n' + lines.join(',\n') + '\n],\n"bad":[\n' + bad.join(',\n') + '\n],\n"legacy":[\n' + legacy.join(',\n') + '\n]\n}\n');
console.log('compressed_js added to', v.cases.length, 'cases');
