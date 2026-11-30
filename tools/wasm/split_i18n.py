#!/usr/bin/env python3 -I
"""Splits the embedded game titles/rules (polytabletop-games/data/i18n/titles_*.tsv) into one small file per
language for the WebAssembly build, which does not embed them (see the `embed-i18n` feature of polytabletop-games).

Output in OUT_DIR (default docs/play/pkg/lang): <code>.t.tsv (titles, fetched at start) and <code>.r.tsv
(rules, fetched when a game is opened), same line format as the sources: id<TAB>lang<TAB>title<TAB>rules.
Romanian is not written: it equals the catalog compiled into the engine.
The merge order is the order of the `include_str!` list in polytabletop-games/src/i18n.rs (later files override
earlier ones, like the native loader). Usage: python3 -I tools/wasm/split_i18n.py [OUT_DIR]"""
import os, re, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
DATA = os.path.join(ROOT, 'polytabletop-games', 'data', 'i18n')


def merged():
    src = open(os.path.join(ROOT, 'polytabletop-games', 'src', 'i18n.rs'), encoding='utf8').read()
    files = re.findall(r'include_str!\("\.\./data/i18n/(titles_[A-Za-z0-9_]+\.tsv)"\)', src)
    if not files:
        sys.exit('split_i18n: no include_str! list found in i18n.rs')
    m = {}
    for f in files:
        for line in open(os.path.join(DATA, f), encoding='utf8', newline='').read().split('\n'):
            line = line[:-1] if line.endswith('\r') else line
            if not line or line.startswith('#'):
                continue
            p = line.split('\t', 3)
            if len(p) < 3:
                continue
            m.setdefault(p[1], {})[p[0]] = (p[2], p[3] if len(p) > 3 else '')
    return m


def main(out):
    os.makedirs(out, exist_ok=True)
    m = merged()
    n = 0
    for lang, es in sorted(m.items()):
        if lang == 'ro':
            continue
        t = [f'{i}\t{lang}\t{e[0]}\t' for i, e in sorted(es.items()) if e[0]]
        r = [f'{i}\t{lang}\t\t{e[1]}' for i, e in sorted(es.items()) if e[1]]
        open(os.path.join(out, f'{lang}.t.tsv'), 'w', encoding='utf8', newline='\n').write('\n'.join(t) + '\n')
        open(os.path.join(out, f'{lang}.r.tsv'), 'w', encoding='utf8', newline='\n').write('\n'.join(r) + '\n')
        n += 1
    print(f'split_i18n: {n} languages -> {out}')


if __name__ == '__main__':
    main(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, 'docs', 'play', 'pkg', 'lang'))
