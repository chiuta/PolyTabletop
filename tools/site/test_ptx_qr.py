#!/usr/bin/env python3 -I
"""Tests for the tiny QR encoder of the Share dialog (tools/site/ptx/qr.js): the matrices of texts of many lengths (version 1 to 25, ASCII and UTF-8) are
dumped by node and checked here: size = 17 + 4 * version, finder patterns, timing patterns, the dark module, valid BCH format information (level M) and
version information (version >= 7), and, when OpenCV (cv2) is installed, decoded back to the exact text.  Run: python3 -I tools/site/test_ptx_qr.py"""
import json, os, subprocess, sys, tempfile
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
JS = """
import { qr } from "@@QR@@";
const out = [];
for (const L of [1, 10, 14, 30, 60, 90, 120, 180, 260, 340, 500, 700]) {
  let t = 'https://polytabletop.org/jocuri/chess.html?lang=ro#play&s=9007199254740991&mv='; let i = 0;
  while (t.length < L) t += 'abcdefghij%C3%A9e4,Ö'[i++ % 20]; t = t.slice(0, L);
  out.push([t, qr(t)]);
}
out.push(['ăîșț — テスト', qr('ăîșț — テスト')]); out.push(['too long', qr('x'.repeat(3000))]);
process.stdout.write(JSON.stringify(out));
""".replace('@@QR@@', 'file://' + root + '/tools/site/ptx/qr.js')
with tempfile.TemporaryDirectory() as td:
    open(os.path.join(td, 'dump.mjs'), 'w', encoding='utf8').write(JS)
    node = subprocess.run(['node', os.path.join(td, 'dump.mjs')], capture_output=True, text=True, cwd=td)
if node.returncode: print(node.stderr); sys.exit(1)
rows = json.loads(node.stdout)
err = []
def bch(v, poly, deg):
    r = v << deg
    for i in range(31, deg - 1, -1):
        if (r >> i) & 1: r ^= poly << (i - deg)
    return r
try:
    import cv2, numpy as np
except Exception:
    cv2 = None
for text, m in rows:
    if text == 'too long':
        if m is not None: err.append('3000 bytes must not fit')
        continue
    n = len(m); v = (n - 17) // 4
    if n != 17 + 4 * v or not 1 <= v <= 40: err.append(f'{text[:20]}: size {n}')
    for (x0, y0) in [(0, 0), (n - 7, 0), (0, n - 7)]:
        for y in range(7):
            for x in range(7):
                want = 1 if max(abs(x - 3), abs(y - 3)) != 2 else 0
                if m[y0 + y][x0 + x] != want: err.append(f'{len(text)}: finder at {x0},{y0}')
    for i in range(8, n - 8):
        if m[6][i] != (i + 1) % 2 or m[i][6] != (i + 1) % 2: err.append(f'{len(text)}: timing {i}')
    if m[n - 8][8] != 1: err.append(f'{len(text)}: dark module')
    f1 = [m[i][8] for i in range(6)] + [m[7][8], m[8][8], m[8][7]] + [m[8][14 - i] for i in range(9, 15)]   # bits 0..14 around the top-left finder
    val = sum(b << i for i, b in enumerate(f1)) ^ 0x5412
    if val >> 13 != 0 or ((val >> 10) << 10 | bch(val >> 10, 0x537, 10)) != val: err.append(f'{len(text)}: format information {val:015b}')
    if v >= 7:
        bits = [m[i // 3][n - 11 + i % 3] for i in range(18)]
        val = sum(b << i for i, b in enumerate(bits))
        if (val >> 12) != v or val != ((v << 12) | bch(v, 0x1f25, 12)): err.append(f'{len(text)}: version information')
    if cv2 is not None:
        sc = 6; img = np.full(((n + 8) * sc, (n + 8) * sc), 255, np.uint8)
        for y in range(n):
            for x in range(n):
                if m[y][x]: img[(y + 4) * sc:(y + 5) * sc, (x + 4) * sc:(x + 5) * sc] = 0
        got, _, _ = cv2.QRCodeDetector().detectAndDecode(img)
        if len(text) <= 500 and got != text: err.append(f'{len(text)}: OpenCV decoded {got[:30]!r}')
print('qr: %d matrices, versions %s, decoder: %s' % (len(rows), sorted({(len(m) - 17) // 4 for t, m in rows if m}), 'OpenCV' if cv2 else 'structure only (no cv2)'))
if err:
    print('\n'.join(err[:20])); sys.exit(1)
print('ok')
