#!/usr/bin/env python3 -I
"""Pune în fiecare docs/**/*.html un <meta http-equiv="Content-Security-Policy"> cu hash-urile (sha256) scripturilor inline.
Idempotent: înlocuiește meta-ul existent. Se rulează după toate generatoarele de pagini (gen_site.py o face, urmat doar de gen_upd.py): orice modificare a unui script inline schimbă hash-ul.
Politica: doar resurse de pe același origin, fără eval, fără handlere inline, fără obiecte/iframe-uri; `wasm-unsafe-eval` doar pentru /play/, /redesign/ și paginile de joc /jocuri/<id>.html (pornesc motorul wasm).
(frame-ancestors / X-Frame-Options nu merg prin <meta>; GitHub Pages nu permite anteturi proprii.)
Rulare: python3 -I tools/site/gen_csp.py [DOCS_DIR]"""
import base64, hashlib, os, re, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
SCRIPT = re.compile(r'<script(?P<a>[^>]*)>(?P<b>.*?)</script>', re.S | re.I)
META = re.compile(r'<meta http-equiv="Content-Security-Policy"[^>]*>', re.I)
CHARSET = re.compile(r'<meta charset="?utf-8"?\s*/?>', re.I)

def inline_hashes(text):
    out = []
    for m in SCRIPT.finditer(META.sub('', text)):
        a = m.group('a')
        if re.search(r'\bsrc\s*=', a):
            continue
        if re.search(r'type\s*=\s*["\']?(application/(ld\+)?json|application/importmap)', a, re.I) and 'importmap' not in a:
            continue   # date, nu se execută
        h = base64.b64encode(hashlib.sha256(m.group('b').encode('utf8')).digest()).decode()
        if f"'sha256-{h}'" not in out:
            out.append(f"'sha256-{h}'")
    return out

def policy(text, rel):
    scripts = ["'self'"] + inline_hashes(text)
    # the game pages (jocuri/<id>.html, not the list/category pages) run the wasm engine inline (embed/player.js)
    if rel.startswith(('play/', 'redesign/')) or (rel.startswith('jocuri/') and rel.count('/') == 1 and rel != 'jocuri/index.html'):
        scripts.append("'wasm-unsafe-eval'")
    return ("default-src 'self'; script-src " + ' '.join(scripts) +
            "; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self'; font-src 'self'; connect-src 'self'; "
            "worker-src 'self'; manifest-src 'self'; object-src 'none'; frame-src 'none'; base-uri 'none'; form-action 'none'")

def apply(text, rel):
    text = META.sub('', text)
    meta = f'<meta http-equiv="Content-Security-Policy" content="{policy(text, rel)}">'
    m = CHARSET.search(text)
    if not m:
        raise SystemExit(f'{rel}: no <meta charset>')
    return text[:m.end()] + meta + text[m.end():]

def main(docs):
    n = 0
    for dp, dn, fn in os.walk(docs):
        for f in fn:
            if not f.endswith('.html'):
                continue
            p = os.path.join(dp, f)
            rel = os.path.relpath(p, docs).replace(os.sep, '/')
            old = open(p, encoding='utf8', newline='').read()
            new = apply(old, rel)
            if new != old:
                open(p, 'w', encoding='utf8', newline='').write(new)
                n += 1
    print('CSP meta: pagini actualizate', n)

if __name__ == '__main__':
    main(os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else os.path.join(ROOT, 'docs'))
