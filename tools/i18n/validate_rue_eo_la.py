#!/usr/bin/env python3
"""Validates titles_{rue,eo,la}.tsv: 1200 ids, 4 fields, no stray tabs, non-empty titles,
script check, rules not left in en/ro, length bounds. Reports games without rules."""
import glob, os, re, sys, collections
d = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../polytabletop-games/data/i18n')
en, ro, ids = {}, {}, None
for f in glob.glob(d + '/titles_*.tsv'):
    if os.path.basename(f)[9:-4] in ('rue', 'eo', 'la'):
        continue
    for l in open(f, encoding='utf8'):
        if l.startswith('#') or not l.strip():
            continue
        p = l.rstrip('\n').split('\t')
        if len(p) >= 4 and p[1] in ('en', 'ro'):
            (en if p[1] == 'en' else ro)[p[0]] = p
ids = list(en)
cyr = re.compile(r'[Ѐ-ӿ]')
bad = 0
for lang in ('rue', 'eo', 'la'):
    rows = [l.rstrip('\n').split('\t') for l in open(f'{d}/titles_X_{lang}.tsv', encoding='utf8') if not l.startswith('#') and l.strip()]
    seen = collections.Counter(r[0] for r in rows)
    miss = set(ids) - set(seen)
    if miss or len(rows) != len(ids) or any(v > 1 for v in seen.values()):
        print(lang, 'ids mismatch', len(rows), list(miss)[:5]); bad += 1
    norules = 0
    for r in rows:
        if len(r) != 4 or r[1] != lang:
            print(lang, 'bad row', r[:2]); bad += 1; continue
        t, ru = r[2], r[3]
        if not t.strip():
            print(lang, r[0], 'empty title'); bad += 1
        if lang == 'rue' and not cyr.search(t) and not re.fullmatch(r'[\W\d\sA-Za-z]+', t):
            print(lang, r[0], 'title script?', t); bad += 1
        if not ru:
            norules += 1; continue
        if lang == 'rue' and not cyr.search(ru):
            print(lang, r[0], 'rules not cyrillic'); bad += 1
        if ru == en[r[0]][3] or ru == ro[r[0]][3]:
            print(lang, r[0], 'rules left in en/ro'); bad += 1
        if not (20 <= len(ru) <= 2200):
            print(lang, r[0], 'rules length', len(ru)); bad += 1
    print(lang, len(rows), 'rows;', norules, 'without rules (ro fallback)')
sys.exit(1 if bad else 0)
