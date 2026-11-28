#!/usr/bin/env python3
"""Builds polytabletop-games/data/i18n/titles_{rue,eo,la}.tsv from
work files: titles `id|rue|eo|la` (t*.txt) and rules `id<TAB>rue<TAB>eo<TAB>la` (r*.tsv).
Games without rules get an empty rules field (the loader then falls back to Romanian).
Usage: build_rue_eo_la.py WORKDIR"""
import glob, sys, os
w = sys.argv[1]
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..')
out = os.path.join(root, 'polytabletop-games/data/i18n')
src = [l.rstrip('\n').split('\t') for l in open(os.path.join(w, 'S_src.tsv'), encoding='utf8')]
ids = [s[0] for s in src]
titles = {}
for f in sorted(glob.glob(os.path.join(w, 't*.txt'))):
    for l in open(f, encoding='utf8'):
        l = l.rstrip('\n')
        if l:
            p = l.split('|')
            assert len(p) >= 4, l
            titles[p[0]] = [p[1], p[2], '|'.join(p[3:])]
rules = {}
for f in sorted(glob.glob(os.path.join(w, 'r*.tsv'))):
    for l in open(f, encoding='utf8'):
        l = l.rstrip('\n')
        if l:
            p = l.split('\t')
            assert len(p) == 4, l[:60]
            rules[p[0]] = p[1:]
for k, lang in enumerate(['rue', 'eo', 'la']):
    with open(os.path.join(out, f'titles_X_{lang}.tsv'), 'w', encoding='utf8') as o:
        o.write(f'# {lang}: titles and rules (id<TAB>lang<TAB>title<TAB>rules); move tokens kept verbatim; empty rules = Romanian fallback\n')
        for i in ids:
            r = rules.get(i, ['', '', ''])[k]
            o.write(f'{i}\t{lang}\t{titles[i][k]}\t{r}\n')
