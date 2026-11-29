#!/usr/bin/env python3 -I
"""Prints the section sizes of a .wasm file and the largest data segments: python3 -I tools/wasm/sections.py FILE.wasm"""
import sys

def leb(b, i):
    r = s = 0
    while True:
        x = b[i]; i += 1
        r |= (x & 0x7f) << s; s += 7
        if not x & 0x80: return r, i

def rd_name(b, i):
    n, i = leb(b, i)
    return b[i:i + n].decode('utf8', 'replace'), i + n

b = open(sys.argv[1], 'rb').read()
i = 8
names = {0: 'custom', 1: 'type', 2: 'import', 3: 'function', 4: 'table', 5: 'memory', 6: 'global', 7: 'export', 8: 'start', 9: 'element', 10: 'code', 11: 'data', 12: 'datacount'}
segs = []
nimp = 0
bodies = []
fnames = {}
while i < len(b):
    sid = b[i]; n, j = leb(b, i + 1)
    print(f'{names.get(sid, sid):10} {n:>10}')
    if sid == 2:
        cnt, k = leb(b, j)
        for _ in range(cnt):
            _, k = rd_name(b, k); _, k = rd_name(b, k)
            kind = b[k]; k += 1
            if kind == 0:
                _, k = leb(b, k); nimp += 1
            elif kind == 1:
                k += 1; fl, k = leb(b, k); _, k = leb(b, k)
                if fl & 1: _, k = leb(b, k)
            elif kind == 2:
                fl, k = leb(b, k); _, k = leb(b, k)
                if fl & 1: _, k = leb(b, k)
            else:
                k += 2
    if sid == 10:
        cnt, k = leb(b, j)
        for _ in range(cnt):
            sz, k = leb(b, k); bodies.append(sz); k += sz
    if sid == 0:
        nm, k = rd_name(b, j)
        if nm == 'name':
            end = j + n
            while k < end:
                sub = b[k]; ln, k2 = leb(b, k + 1)
                if sub == 1:
                    cnt, q = leb(b, k2)
                    for _ in range(cnt):
                        idx, q = leb(b, q); nme, q = rd_name(b, q); fnames[idx] = nme
                k = k2 + ln
    if sid == 11:
        cnt, k = leb(b, j)
        for _ in range(cnt):
            flag, k = leb(b, k)
            if flag == 0:
                assert b[k] == 0x41
                _, k = leb(b, k + 1); k += 1
            elif flag == 2:
                _, k = leb(b, k); assert b[k] == 0x41; _, k = leb(b, k + 1); k += 1
            sz, k = leb(b, k)
            segs.append((sz, b[k:k + 60])); k += sz
    i = j + n
segs.sort(key=lambda x: -x[0])
print('data segments', len(segs), 'total', sum(s[0] for s in segs))
for sz, head in segs[:12]:
    print(f'{sz:>9}  {head[:50]!r}')

if fnames and bodies:
    import re
    agg = {}
    for i, sz in enumerate(bodies):
        nm = fnames.get(nimp + i, '?')
        m = re.match(r'^<?([A-Za-z0-9_]+)', nm)
        key = m.group(1) if m else nm[:20]
        if key in ('polytabletop_games', 'polytabletop_scene'):
            mm = re.search(r'\]::([a-z0-9_]+)::', nm)
            key += '::' + (mm.group(1) if mm else '?')
        agg[key] = agg.get(key, 0) + sz
    print('code bytes by crate / module (top 40):')
    for k, v in sorted(agg.items(), key=lambda x: -x[1])[:40]:
        print(f'{v:>9}  {k}')
    tot = {}
    for k, v in agg.items():
        c = k.split('::')[0]; tot[c] = tot.get(c, 0) + v
    print('by crate:', sorted(tot.items(), key=lambda x: -x[1])[:12])
