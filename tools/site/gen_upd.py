#!/usr/bin/env python3 -I
"""Cheia de build a service worker-ului (actualizare automată v2): docs/sw.js primește numele de cache
`polytabletop-<hash al paginilor-cheie>.u<8 hex>`, unde `.u…` este SHA-256 peste toate paginile, scripturile, stilurile și datele
publicate. Orice republicare schimbă deci sw.js, browserul vede un worker nou, iar pagina arată bara „Update” (tools/site/ptx/ptx.js).

Nu intră în cheie: sw.js însuși, media/ (nu e pusă în cache), play/pkg/ (motorul îl construiește CI și are propriul hash în nume;
commit-ul „engine snapshot” nu rulează generatoarele) și imaginile.

Ultimul pas din gen_site.py (după gen_csp.py); gen_redesign_A/B/C.py și gen_tutorial_json.py îl apelează și ele, fiindcă scriu în docs/.
Rulare: python3 -I tools/site/gen_upd.py [--docs DIR]"""
import hashlib, os, re, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
SKIP_DIRS = {'media', 'play/pkg'}
EXT = ('.html', '.js', '.css', '.json', '.webmanifest')
CACHE = re.compile(r'(const CACHE = "polytabletop-[0-9a-f]{10})(?:\.u[0-9a-f]*)?(")')


def build_key(docs):
    h = hashlib.sha256()
    for dp, dn, fn in os.walk(docs):
        rel = os.path.relpath(dp, docs).replace(os.sep, '/')
        base = '' if rel == '.' else rel + '/'
        dn[:] = sorted(d for d in dn if base + d not in SKIP_DIRS)   # ordinea parcurgerii nu depinde de sistemul de fișiere
        for f in sorted(fn):
            if not f.endswith(EXT) or base + f == 'sw.js':
                continue
            with open(os.path.join(dp, f), 'rb') as fh:
                h.update((base + f).encode('utf8') + b'\0' + hashlib.sha256(fh.read()).digest())
    return h.hexdigest()[:8]


def stamp(docs):
    sw = os.path.join(docs, 'sw.js')
    if not os.path.exists(sw):
        return
    old = open(sw, encoding='utf8', newline='').read()
    if not CACHE.search(old):
        raise SystemExit('gen_upd: nu găsesc linia `const CACHE = "polytabletop-…"` în sw.js')
    key = build_key(docs)
    new = CACHE.sub(lambda m: m.group(1) + '.u' + key + m.group(2), old, count=1)
    if new != old:
        open(sw, 'w', encoding='utf8', newline='').write(new)
    print('sw.js: cheia de build', key)


if __name__ == '__main__':
    d = os.path.join(ROOT, 'docs')
    if '--docs' in sys.argv:
        d = os.path.abspath(sys.argv[sys.argv.index('--docs') + 1])
    stamp(d)
