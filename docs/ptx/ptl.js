// Canonical share links of PolyTabletop (specification: SHARE_LINKS.md; Rust twin: polytabletop-core/src/link.rs; golden vectors: tools/share/vectors.json).
//   https://polytabletop.chiuta.ro/play/#play&v=1&g=<id>&lang=<xx>&s=<seed>&h=<1|2|b>[&l=<0-9>]&mv=<m1~m2~..>&c=<hex16>
// Pure ES module (no DOM): loaded by the pages on demand (ptx.js -> PTX.readLink / PTX.link) and by the Node tests.
// The older web fragment (#play&s=&m=&l=&mv=a,b) and the older GUI query (?g=&seed=&h=&mv=a~b&c=<state hash>) still load.
export const VERSION = 1, ORIGIN = 'https://polytabletop.chiuta.ro', MAX_SEED = 9007199254740991, MAX_MOVES = 5000, MAX_MOVE_BYTES = 256, MAX_IN = 200000, SOFT_URL = 2000, LONG_URL = 100000, INFLATE_LIMIT = 1 << 20;
export const SIDES = { 1: 'One', 2: 'Two', b: 'Both' };
const te = new TextEncoder(), td = new TextDecoder('utf-8', { fatal: true });

/** strict percent-encoding: everything but A-Za-z0-9-_. (so ~ & = ? # , + and space never occur raw) */
export const enc = (s) => encodeURIComponent(s).replace(/[!'()*~]/g, (c) => '%' + c.charCodeAt(0).toString(16).toUpperCase());
/** inverse; '+' reads as a space, an invalid escape or invalid UTF-8 gives null */
export const dec = (s) => { try { if (/%(?![0-9a-fA-F]{2})/.test(s)) return null; return decodeURIComponent(s.replace(/\+/g, ' ')); } catch (e) { return null; } };

export function fnv64(bytes) {
  let h = 0xcbf29ce484222325n; const P = 0x100000001b3n, M = (1n << 64n) - 1n;
  for (const b of bytes) { h ^= BigInt(b); h = (h * P) & M; }
  return h;
}
/** check value of a v1 link: FNV-1a 64 over "PTL1\n" id "\n" seed "\n" side "\n" move1 "\n" move2 ... (16 lowercase hex digits) */
export const check = (g, s, h, mv) => fnv64(te.encode('PTL1\n' + g + '\n' + s + '\n' + h + '\n' + mv.join('\n'))).toString(16).padStart(16, '0');

const B64 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
export function b64enc(d) {
  let o = '';
  for (let i = 0; i < d.length; i += 3) {
    const n = (d[i] << 16) | ((d[i + 1] || 0) << 8) | (d[i + 2] || 0);
    o += B64[(n >> 18) & 63] + B64[(n >> 12) & 63] + (i + 1 < d.length ? B64[(n >> 6) & 63] : '') + (i + 2 < d.length ? B64[n & 63] : '');
  }
  return o;
}
export function b64dec(s) {
  if (s.length % 4 === 1) return null;
  const o = []; let acc = 0, bits = 0;
  for (const ch of s) {
    const v = B64.indexOf(ch); if (v < 0) return null;
    acc = (acc << 6) | v; bits += 6;
    if (bits >= 8) { bits -= 8; o.push((acc >> bits) & 255); acc &= (1 << bits) - 1; }
  }
  return acc === 0 ? Uint8Array.from(o) : null;
}

export const validId = (id) => /^[A-Za-z0-9_-]{1,64}$/.test(id);
const validLang = (l) => /^[a-z]{2,3}$/.test(l);
export const validMove = (m) => m.length > 0 && te.encode(m).length <= MAX_MOVE_BYTES && !/[\u0000-\u001f\u007f-\u009f]/.test(m);

// ---- compression (raw deflate, base64url): the browser's CompressionStream, Node 18+ has it too
async function pump(stream, data, limit) {
  const w = stream.writable.getWriter(); w.write(data).catch(() => {}); w.close().catch(() => {});
  const r = stream.readable.getReader(), parts = []; let n = 0;
  for (;;) { const { done, value } = await r.read(); if (done) break; n += value.length; if (limit && n > limit) { try { await r.cancel(); } catch (e) { /* gone */ } throw new Error('too big'); } parts.push(value); }
  const out = new Uint8Array(n); let o = 0; for (const p of parts) { out.set(p, o); o += p.length; }
  return out;
}
export const canCompress = () => typeof CompressionStream === 'function' && typeof DecompressionStream === 'function';
const deflate = (bytes) => pump(new CompressionStream('deflate-raw'), bytes, 0);
const inflate = (bytes) => pump(new DecompressionStream('deflate-raw'), bytes, INFLATE_LIMIT);

// ---- building
/** the link of the game page (no position) */
export const gameLink = (id, origin = ORIGIN) => origin + '/jocuri/' + enc(id) + '.html';
function paramsOf(p, mv, z) {
  let s = 'v=' + VERSION + '&g=' + enc(p.g);
  if (p.lang && validLang(p.lang)) s += '&lang=' + p.lang;
  s += '&s=' + p.s + '&h=' + p.h;
  if ((p.l == null ? 1 : p.l) !== 1) s += '&l=' + Math.min(9, p.l);
  if (p.mv.length) s += z ? '&mz=' + z : '&mv=' + mv;
  return s + '&c=' + check(p.g, p.s, p.h, p.mv);
}
/** `p` = { g, s (seed), h: '1'|'2'|'b', l?, lang?, mv: [moves] }; the link with every move spelled out */
export const urlPlain = (p, base = ORIGIN + '/play/') => base + '#play&' + paramsOf(p, p.mv.map(enc).join('~'), '');
/** same with the moves as mz= (resolves to the plain link when the browser cannot compress) */
export async function urlCompressed(p, base = ORIGIN + '/play/') {
  if (!canCompress() || !p.mv.length) return urlPlain(p, base);
  return base + '#play&' + paramsOf(p, '', b64enc(await deflate(te.encode(p.mv.join('\n')))));
}
/** the link to hand out: plain if <= 2000 characters, else compressed if that fits, else the shorter of the two as `long` (offer it as text / file), else the seed alone */
export async function best(p, base = ORIGIN + '/play/') {
  const plain = urlPlain(p, base);
  if (plain.length <= SOFT_URL) return { url: plain, kind: 'plain' };
  const z = await urlCompressed(p, base);
  if (z.length <= SOFT_URL) return { url: z, kind: 'compressed' };
  const s = z.length < plain.length ? z : plain;
  if (s.length <= LONG_URL && p.mv.length <= MAX_MOVES) return { url: s, kind: 'long' };
  return { url: urlPlain({ ...p, mv: [] }, base), kind: 'seed' };
}

// ---- parsing
const looksLikeLink = (t) => t.includes('g=') && (t.includes('s=') || t.includes('seed='));
/** Reads a link out of pasted text. Returns { ok: true, pos } (pos.mv null while only `mz` is known: await resolve(pos)) or { ok: false, error: 'bad' | 'tamper' | 'version' }.
 *  pos = { g, s, h, l, lang, mv, mz, c, source: 'v1' | 'web' | 'gui' }. `g` may be '' for an older web fragment (the page knows its game). */
export function parse(text) {
  const bad = (error = 'bad') => ({ ok: false, error });
  const t = String(text == null ? '' : text).trim();
  if (!t || t.length > MAX_IN) return bad();
  let tok = t;
  if (/\s/.test(t)) { tok = t.split(/\s+/).find(looksLikeLink); if (!tok) return bad(); }
  const hi = tok.indexOf('#'), before = hi < 0 ? tok : tok.slice(0, hi), frag = hi < 0 ? '' : tok.slice(hi + 1);
  const qi = before.indexOf('?'), query = qi >= 0 ? before.slice(qi + 1) : before.includes('/') ? '' : before;
  const map = new Map();   // query first, then the fragment: a key given twice inside one part is an error, the fragment wins over the query
  for (const set of [query, frag]) {
    const here = new Set();
    for (const part of set.split('&')) {
      const i = part.indexOf('=');
      if (i < 1) continue;
      const k = part.slice(0, i); if (here.has(k)) return bad();
      here.add(k); map.set(k, part.slice(i + 1));
    }
  }
  if (!map.size) return bad();
  const get = (k) => (map.has(k) ? map.get(k) : null);
  const v = get('v');
  let source;
  if (v === null) source = get('m') !== null ? 'web' : 'gui';
  else if (v === '1') source = 'v1';
  else return /^\d+$/.test(v) ? bad('version') : bad();
  let g;
  if (get('g') === null) { if (source !== 'web') return bad(); g = ''; }   // an older web fragment has no id: the page knows its game
  else { g = dec(get('g')); if (g === null || !validId(g)) return bad(); }
  if (get('s') !== null && get('seed') !== null) return bad();
  const ss = get('s') !== null ? get('s') : source === 'v1' ? null : get('seed');
  if (ss === null || !/^\d{1,20}$/.test(ss)) return bad();
  const s = Number(ss);
  if (!Number.isSafeInteger(s) || String(s) !== ss.replace(/^0+(?=\d)/, '')) return bad();   // beyond 2^53 - 1 the browser cannot restore the deal exactly
  let h;
  if (source === 'web') { h = { 0: '1', 1: '2', 2: 'b' }[get('m')]; if (!h) return bad(); }
  else if (source === 'gui') h = get('h') === null ? '1' : SIDES[get('h')] ? get('h') : null;
  else h = SIDES[get('h')] ? get('h') : null;
  if (!h) return bad();
  let l = 1;
  if (get('l') !== null) { if (!/^\d$/.test(get('l'))) return bad(); l = +get('l'); }
  const lang = get('lang') === null ? null : (dec(get('lang')) || '');
  const pos = { g, s, h, l, lang: lang && validLang(lang) ? lang : null, mv: [], mz: null, c: null, source };
  const mv = get('mv'), mz = get('mz');
  if (mv !== null && mz !== null) return bad();
  if (mv) {
    for (const part of mv.split(source === 'web' ? ',' : '~')) {
      if (pos.mv.length >= MAX_MOVES) return bad();
      const m = dec(part); if (m === null || !validMove(m)) return bad();
      pos.mv.push(m);
    }
  } else if (mz !== null) {
    if (source !== 'v1' || !mz) return bad();
    if (!/^[A-Za-z0-9_-]+$/.test(mz)) return bad();
    pos.mv = null; pos.mz = mz;
  }
  const c = get('c');
  if (source === 'v1') {
    if (c === null || !/^[0-9a-fA-F]{16}$/.test(c)) return bad();
    pos.c = c.toLowerCase();
    if (pos.mv && pos.c !== check(g, s, h, pos.mv)) return bad('tamper');
  } else if (source === 'gui' && c !== null) {
    if (!/^[0-9a-fA-F]{1,16}$/.test(c)) return bad();
    pos.c = c.toLowerCase();   // a hash of the rendered state of the native app: only that app can verify it
  }
  return { ok: true, pos };
}
/** inflates `mz` (and verifies the check value); returns { ok, pos } like parse */
export async function resolve(r) {
  if (!r.ok || !r.pos.mz) return r;
  const pos = { ...r.pos };
  try {
    const raw = b64dec(pos.mz); if (!raw) return { ok: false, error: 'bad' };
    const text = td.decode(await inflate(raw)), mv = text.split('\n');
    if (mv.length > MAX_MOVES || !mv.every(validMove)) return { ok: false, error: 'bad' };
    pos.mv = mv;
  } catch (e) { return { ok: false, error: 'bad' }; }
  if (pos.c !== check(pos.g, pos.s, pos.h, pos.mv)) return { ok: false, error: 'tamper' };
  return { ok: true, pos };
}
export const parseFull = async (text) => resolve(parse(text));
/** the web player's names: mode 0 = human is player 1, 1 = player 2, 2 = both (hot-seat) */
export const modeOf = (h) => ({ 1: 0, 2: 1, b: 2 })[h];
export const sideOf = (m) => ['1', '2', 'b'][m | 0];
