#!/usr/bin/env python3 -I
"""Generates docs/ptx/: the shared share / accessibility / auto-zoom widgets used by every page type (landing, game pages, /play, redesign A/B/C).

  * tools/site/ptx/{ptx.js, ptx-ui.js, ptl.js, qr.js, ptx.css} -> copied verbatim (plain ES, no build step); ptx.js is a small classic script loaded by every page,
    the rest (dialogs, QR encoder, styles of the modes) is fetched only when a mode is on or a button is used;
  * tools/site/ptx/ptx_strings.psv -> docs/ptx/i18n/<lang>.json (27 languages, English fallback built into ptx.js for the three dock labels).
Deterministic.  Run:  python3 -I tools/site/gen_ptx.py [--docs DIR]   (gen_site.py runs it before gen_csp.py)"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
SRC = os.path.join(HERE, 'ptx')
LANGS = ['en', 'ro', 'fr', 'it', 'es', 'pt', 'de', 'hu', 'sq', 'hy', 'bg', 'hr', 'cs', 'el', 'yi', 'ru', 'mk', 'pl', 'rmy', 'sr', 'sk', 'tt', 'tr', 'uk', 'rue', 'eo', 'la']
FILES = ['ptx.js', 'ptx-ui.js', 'ptl.js', 'qr.js', 'ptx.css']


def strings():
    out = {l: {} for l in LANGS}
    for n, line in enumerate(open(os.path.join(SRC, 'ptx_strings.psv'), encoding='utf8'), 1):
        line = line.rstrip('\n')
        if not line or line.startswith('#'):
            continue
        f = line.split('|')
        assert len(f) == 1 + len(LANGS), (n, len(f), f[0])
        for l, v in zip(LANGS, f[1:]):
            assert v.strip(), (n, f[0], l)
            out[l][f[0]] = v
    return out


def main(docs):
    out = os.path.join(docs, 'ptx')
    os.makedirs(os.path.join(out, 'i18n'), exist_ok=True)
    for f in FILES:
        with open(os.path.join(out, f), 'w', encoding='utf8', newline='') as o:
            o.write(open(os.path.join(SRC, f), encoding='utf8', newline='').read())
    S = strings()
    for l in LANGS:
        with open(os.path.join(out, 'i18n', l + '.json'), 'w', encoding='utf8', newline='') as o:
            o.write(json.dumps(S[l], ensure_ascii=False, sort_keys=True, separators=(',', ':')) + '\n')
    print('ptx: %d files, %d languages, %d strings' % (len(FILES), len(LANGS), len(S['en'])))


if __name__ == '__main__':
    d = os.path.join(ROOT, 'docs')
    if '--docs' in sys.argv:
        d = os.path.abspath(sys.argv[sys.argv.index('--docs') + 1])
    main(d)
