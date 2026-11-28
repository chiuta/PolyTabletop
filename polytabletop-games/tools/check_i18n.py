#!/usr/bin/env python3
"""Validates data/i18n/titles_<lang>.tsv for new languages (sq hy bg hr ...).
Usage: check_i18n.py [--strict] lang...   (--strict: rules must be filled too)"""
import glob, re, sys, os
D = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'data', 'i18n')
SCRIPT = {'hy': r'[԰-֏]', 'bg': r'[Ѐ-ӿ]'}
args = [a for a in sys.argv[1:] if not a.startswith('--')]
strict = '--strict' in sys.argv
ids = []
for f in sorted(glob.glob(D + '/titles_*.tsv')):
    for l in open(f, encoding='utf8'):
        p = l.rstrip('\n').split('\t')
        if len(p) >= 4 and p[1] == 'en' and p[0] not in ids:
            ids.append(p[0])
bad = 0
for lang in args:
    seen = {}; nrules = 0
    for n, l in enumerate(open(f'{D}/titles_{lang}.tsv', encoding='utf8'), 1):
        if l.startswith('#') or not l.strip(): continue
        p = l.rstrip('\n').split('\t')
        if len(p) != 4 or p[1] != lang: print(lang, n, 'bad row'); bad += 1; continue
        i, _, t, r = p
        seen[i] = 1
        if not t.strip(): print(lang, i, 'empty title'); bad += 1
        if lang in SCRIPT:
            if not re.search(SCRIPT[lang], t): print(lang, i, 'wrong script', t); bad += 1
            for w in re.findall(r'\w+', re.sub(r'\([^)]*\)', '', t)):
                if re.search(SCRIPT[lang], w) and re.search(r'[A-Za-z]', w): print(lang, i, 'mixed script', w); bad += 1
        if r.strip(): nrules += 1
        elif strict: print(lang, i, 'empty rules'); bad += 1
        if len(r) > 1500: print(lang, i, 'rules too long'); bad += 1
    if set(seen) != set(ids): print(lang, 'id mismatch', len(seen), len(ids)); bad += 1
    print(f'{lang}: {len(seen)} ids, rules filled {nrules}')
sys.exit(1 if bad else 0)
