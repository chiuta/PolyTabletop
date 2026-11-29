#!/usr/bin/env python3 -I
"""Verifică ca docs/ să fie la zi și că generarea este deterministă: rulează gen_site.py și compară hash-urile fișierelor generate înainte/după.
Eșuează (cod 1) dacă un fișier se schimbă: fie docs/ nu a fost regenerat după o modificare a generatoarelor, fie generarea depinde de ordinea hash/ceas.
Rulare din rădăcină: python3 -I tools/site/check_determinism.py   (~10 s; rescrie docs/ doar dacă diferă)"""
import hashlib, os, subprocess, sys
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
docs = os.path.join(root, 'docs')
SKIP = ('media' + os.sep, 'play' + os.sep + 'pkg' + os.sep)
def snapshot():
    out = {}
    for dp, dn, fn in os.walk(docs):
        rel = os.path.relpath(dp, docs) + os.sep
        if rel.startswith(SKIP):
            dn[:] = []; continue
        for f in fn:
            p = os.path.join(dp, f)
            out[os.path.relpath(p, docs)] = hashlib.sha256(open(p, 'rb').read()).hexdigest()
    return out
a = snapshot()
subprocess.run([sys.executable, '-I', os.path.join(root, 'tools', 'site', 'gen_site.py')], check=True, stdout=subprocess.DEVNULL)
b = snapshot()
diff = sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))
if diff:
    print(f'FAIL: {len(diff)} fișiere diferă după regenerare (docs/ nu e la zi sau generarea nu e deterministă), ex.:', *diff[:10], sep='\n  ')
    sys.exit(1)
print(f'OK: docs/ la zi și determinist ({len(a)} fișiere)')
