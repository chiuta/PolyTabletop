#!/usr/bin/env python3
"""Validates titles_{cs,el,yi,ru}.tsv: 1200 ids, no empty titles, script checks,
rules (when present) not left in English/Romanian, length bounds.
Usage: validate_cs_el_yi_ru.py [--strict]   (--strict: rules must be non-empty)"""
import glob, os, re, sys
d = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
base = {}
for f in sorted(glob.glob(d + '/titles_*.tsv')):
    b = os.path.basename(f)
    if b[7:-4] in ('cs', 'el', 'yi', 'ru') or b.startswith('titles_X_'):
        continue
    for l in open(f, encoding='utf8'):
        if l[0] == '#' or not l.strip():
            continue
        p = l.rstrip('\n').split('\t')
        if len(p) >= 4 and p[1] == 'ro':
            base[p[0]] = p[3]
ids = list(base)
rng = {'cs': r'[A-Za-zÀ-žČčŘřŠšŽžĚěŮůŤťŇňĎď]', 'el': r'[Ͱ-Ͽἀ-῿]',
       'yi': r'[֐-׿]', 'ru': r'[Ѐ-ӿ]'}
strict = '--strict' in sys.argv
maxlen = max(len(v) for v in base.values())
bad = 0
for lg in ('cs', 'el', 'yi', 'ru'):
    rows = {}
    for l in open(f'{d}/titles_{lg}.tsv', encoding='utf8'):
        if l[0] == '#' or not l.strip():
            continue
        p = l.rstrip('\n').split('\t')
        if len(p) != 4 or p[1] != lg:
            print(lg, 'bad row', l[:60]); bad += 1; continue
        rows[p[0]] = p
    miss = [i for i in ids if i not in rows]
    if miss or len(rows) != len(ids):
        print(lg, 'ids', len(rows), 'missing', miss[:5]); bad += 1
    nr = 0
    for i, (_, _, t, r) in rows.items():
        if not t.strip():
            print(lg, i, 'empty title'); bad += 1
        if not r.strip():
            nr += 1
            if strict: print(lg, i, 'empty rules'); bad += 1
            continue
        if r == base.get(i):
            print(lg, i, 'rules equal Romanian'); bad += 1
        if len(r) > maxlen * 1.6 or len(r) < 20:
            print(lg, i, 'rules length', len(r)); bad += 1
        # script: most letters must be in the target script (tokens like e2e4 / Latin are allowed)
        if lg != 'cs':
            letters = re.findall(r'[^\W\d_]', r)
            native = re.findall(rng[lg], r)
            if len(native) < 0.5 * len(letters):
                print(lg, i, 'rules not in script'); bad += 1
    if lg != 'cs':
        for i, (_, _, t, r) in rows.items():
            if not re.search(rng[lg], t) and not re.search(r'\d', t):
                if not re.search(r'[A-Za-z]', t) or True:
                    print(lg, i, 'title without native letters:', t); bad += 1
    print(lg, len(rows), 'rows;', len(rows) - nr, 'with rules,', nr, 'rules empty (fall back to Romanian)')
sys.exit(1 if bad else 0)
