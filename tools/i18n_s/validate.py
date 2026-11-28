#!/usr/bin/env python3
"""Validate polytabletop-games/data/i18n/titles_<lang>.tsv for sk tt tr uk.
Usage: validate.py [lang ...]   (default: sk tt tr uk)
Checks: 1200 ids == ids of the `en` rows, 4 columns, no tabs/newlines inside fields,
non-empty titles, title script, title length bounds, rules (when present) not
copied from en/ro and within the length bounds of the existing languages."""
import glob, os, re, sys
D = os.path.join(os.path.dirname(__file__), '..', '..', 'polytabletop-games', 'data', 'i18n')
langs = sys.argv[1:] or ['sk', 'tt', 'tr', 'uk']
ref = {}
for f in sorted(glob.glob(os.path.join(D, 'titles_*.tsv'))):
    if re.search(r'titles_[a-z]{2,3}\.tsv$', f): continue
    for l in open(f, encoding='utf8'):
        l = l.rstrip('\n')
        if not l or l[0] == '#': continue
        p = l.split('\t', 3)
        ref.setdefault(p[0], {})[p[1]] = p
ids = [i for i in ref if 'en' in ref[i]]
rl = [len(ref[i]['fr'][3]) for i in ids if 'fr' in ref[i]]
lo, hi = min(rl), max(rl) * 2
ok = True
for lg in langs:
    rows = {}
    for n, l in enumerate(open(os.path.join(D, f'titles_{lg}.tsv'), encoding='utf8'), 1):
        l = l.rstrip('\n')
        if not l or l[0] == '#': continue
        p = l.split('\t')
        if len(p) != 4 or p[1] != lg: print(lg, n, 'bad row'); ok = False; continue
        rows[p[0]] = p
    miss = set(ids) - set(rows); extra = set(rows) - set(ids)
    if miss or extra: print(lg, 'missing', len(miss), 'extra', len(extra)); ok = False
    cyr = lg in ('tt', 'uk'); nr = 0
    for i, p in rows.items():
        t, r = p[2], p[3]
        if not t.strip() or len(t) > 160: print(lg, i, 'title len'); ok = False
        if cyr and not re.search('[А-Яа-яЁёӘәӨөҮүҢңҖҗҺһІіЇїЄєҐґ]', t): print(lg, i, 'title not Cyrillic'); ok = False
        if r:
            nr += 1
            if r in (ref[i]['en'][3], ref[i]['ro'][3]) or not lo <= len(r) <= hi: print(lg, i, 'rules'); ok = False
    print(f'{lg}: {len(rows)} ids, rules translated {nr}/{len(rows)}')
sys.exit(0 if ok else 1)
