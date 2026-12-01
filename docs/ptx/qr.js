// Tiny QR Code encoder (ISO/IEC 18004, byte mode, error correction M, versions 1-40, automatic mask); clean-room from the standard, no libraries.
// qr(text) -> array of rows of 0/1 (without the quiet zone), or null when the text does not fit (> 2331 bytes).
const ECC = [10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28];
const BLK = [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49];
const EXP = new Uint8Array(512), LOG = new Uint8Array(256);
for (let i = 0, x = 1; i < 255; i++) { EXP[i] = x; LOG[x] = i; x <<= 1; if (x > 255) x ^= 0x11d; }
for (let i = 255; i < 512; i++) EXP[i] = EXP[i - 255];
const mul = (a, b) => (a && b ? EXP[LOG[a] + LOG[b]] : 0);
const align = (v) => { if (v === 1) return []; const n = Math.floor(v / 7) + 2, s = v === 32 ? 26 : Math.ceil((v * 4 + 4) / (n * 2 - 2)) * 2, r = [6]; for (let p = v * 4 + 10, i = 0; i < n - 1; i++, p -= s) r.splice(1, 0, p); return r; };
const raw = (v) => { let r = (16 * v + 128) * v + 64; if (v >= 2) { const n = Math.floor(v / 7) + 2; r -= (25 * n - 10) * n - 55; if (v >= 7) r -= 36; } return r; };
function rs(data, n) {
  let g = [1];
  for (let i = 0; i < n; i++) { const h = new Array(g.length + 1).fill(0); for (let j = 0; j < g.length; j++) { h[j] ^= g[j]; h[j + 1] ^= mul(g[j], EXP[i]); } g = h; }
  const r = new Array(n).fill(0);
  for (const b of data) { const f = b ^ r.shift(); r.push(0); for (let i = 0; i < n; i++) r[i] ^= mul(g[i + 1], f); }
  return r;
}
function bch(v, poly, deg) { let r = v << deg; for (let i = 31; i >= deg; i--) if ((r >>> i) & 1) r ^= poly << (i - deg); return r; }
export function qr(text) {
  const bytes = [...new TextEncoder().encode(String(text))];
  let ver = 1;
  for (; ver <= 40; ver++) if (4 + (ver < 10 ? 8 : 16) + bytes.length * 8 <= ((raw(ver) >> 3) - ECC[ver - 1] * BLK[ver - 1]) * 8) break;
  if (ver > 40) return null;
  const nb = BLK[ver - 1], ne = ECC[ver - 1], rawCw = raw(ver) >> 3, dataCw = rawCw - ne * nb;
  const bits = []; const put = (v, n) => { for (let i = n - 1; i >= 0; i--) bits.push((v >>> i) & 1); };
  put(4, 4); put(bytes.length, ver < 10 ? 8 : 16); bytes.forEach((b) => put(b, 8));
  put(0, Math.min(4, dataCw * 8 - bits.length)); while (bits.length % 8) bits.push(0);
  const cw = []; for (let i = 0; i < bits.length; i += 8) cw.push(parseInt(bits.slice(i, i + 8).join(''), 2));
  for (let p = 0xec; cw.length < dataCw; p ^= 0xec ^ 0x11) cw.push(p);
  const nShort = nb - (rawCw % nb), sl = Math.floor(rawCw / nb) - ne, blocks = [];
  for (let i = 0, k = 0; i < nb; i++) { const d = cw.slice(k, k + sl + (i < nShort ? 0 : 1)); k += d.length; blocks.push({ d, e: rs(d, ne) }); }
  const out = [];
  for (let i = 0; i <= sl; i++) blocks.forEach((b, j) => { if (i < sl || j >= nShort) out.push(b.d[i]); });
  for (let i = 0; i < ne; i++) blocks.forEach((b) => out.push(b.e[i]));
  const n = ver * 4 + 17, M = Array.from({ length: n }, () => new Array(n).fill(0)), F = Array.from({ length: n }, () => new Array(n).fill(false));
  const set = (x, y, d) => { if (x >= 0 && y >= 0 && x < n && y < n) { M[y][x] = d ? 1 : 0; F[y][x] = true; } };
  for (let i = 0; i < n; i++) { set(6, i, i % 2 === 0); set(i, 6, i % 2 === 0); }
  for (const [cx, cy] of [[3, 3], [n - 4, 3], [3, n - 4]]) for (let dy = -4; dy <= 4; dy++) for (let dx = -4; dx <= 4; dx++) { const d = Math.max(Math.abs(dx), Math.abs(dy)); set(cx + dx, cy + dy, d !== 2 && d !== 4); }
  const al = align(ver);
  for (const y of al) for (const x of al) { if ((x === 6 && y === 6) || (x === 6 && y === n - 7) || (x === n - 7 && y === 6)) continue; for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) set(x + dx, y + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1); }
  const fmt = (mask) => {
    const d = (0 << 3) | mask, v = ((d << 10) | bch(d, 0x537, 10)) ^ 0x5412;   // level M = 00
    const g = (i) => (v >>> i) & 1;
    for (let i = 0; i <= 5; i++) set(8, i, g(i)); set(8, 7, g(6)); set(8, 8, g(7)); set(7, 8, g(8)); for (let i = 9; i < 15; i++) set(14 - i, 8, g(i));
    for (let i = 0; i < 8; i++) set(n - 1 - i, 8, g(i)); for (let i = 8; i < 15; i++) set(8, n - 15 + i, g(i)); set(8, n - 8, 1);
  };
  fmt(0);
  if (ver >= 7) { const v = (ver << 12) | bch(ver, 0x1f25, 12); for (let i = 0; i < 18; i++) { const b = (v >>> i) & 1, a = n - 11 + (i % 3), c = Math.floor(i / 3); set(a, c, b); set(c, a, b); } }
  // data in the zig-zag order
  const data = [];
  for (let x = n - 1; x >= 1; x -= 2) { if (x === 6) x = 5; for (let j = 0; j < n; j++) for (let c = 0; c < 2; c++) { const xx = x - c, y = ((x + 1) & 2) === 0 ? n - 1 - j : j; if (!F[y][xx]) data.push([xx, y]); } }
  const total = out.length * 8;
  const masks = [(x, y) => (x + y) % 2 === 0, (x, y) => y % 2 === 0, (x, y) => x % 3 === 0, (x, y) => (x + y) % 3 === 0, (x, y) => (Math.floor(y / 2) + Math.floor(x / 3)) % 2 === 0,
    (x, y) => ((x * y) % 2) + ((x * y) % 3) === 0, (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2 === 0, (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2 === 0];
  const base = M.map((r) => r.slice());
  data.forEach(([x, y], i) => { base[y][x] = i < total ? (out[i >> 3] >>> (7 - (i & 7))) & 1 : 0; });
  let best = null, bs = Infinity;
  for (let m = 0; m < 8; m++) {
    const T = base.map((r) => r.slice()); data.forEach(([x, y]) => { if (masks[m](x, y)) T[y][x] ^= 1; });
    const keepM = M.map((r) => r.slice()); for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) M[y][x] = T[y][x]; fmt(m);
    const R = M.map((r) => r.slice()); for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) M[y][x] = keepM[y][x];
    const s = penalty(R); if (s < bs) { bs = s; best = R; }
  }
  return best;
}
function penalty(R) {
  const n = R.length; let p = 0;
  const line = (get) => {
    for (let a = 0; a < n; a++) {
      let run = 1;
      for (let b = 1; b < n; b++) { if (get(a, b) === get(a, b - 1)) { run++; if (run === 5) p += 3; else if (run > 5) p++; } else run = 1; }
      for (let b = 0; b + 11 <= n; b++) { let s = ''; for (let i = 0; i < 11; i++) s += get(a, b + i); if (s === '10111010000' || s === '00001011101') p += 40; }
    }
  };
  line((a, b) => R[a][b]); line((a, b) => R[b][a]);
  let dark = 0;
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) { dark += R[y][x]; if (x && y && R[y][x] === R[y][x - 1] && R[y][x] === R[y - 1][x] && R[y][x] === R[y - 1][x - 1]) p += 3; }
  return p + Math.floor(Math.abs(dark * 20 - n * n * 10) / (n * n)) * 10;
}
/** The matrix as an SVG string (quiet zone 4 modules); `fg` / `bg` colours. */
export function qrSvg(text, fg = '#000', bg = '#fff') {
  const m = qr(text); if (!m) return '';
  const n = m.length + 8; let d = '';
  m.forEach((r, y) => { let x = 0; while (x < r.length) { if (r[x]) { let e = x; while (e < r.length && r[e]) e++; d += `M${x + 4} ${y + 4}h${e - x}v1h-${e - x}z`; x = e; } else x++; } });
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges"><rect width="${n}" height="${n}" fill="${bg}"/><path d="${d}" fill="${fg}"/></svg>`;
}
