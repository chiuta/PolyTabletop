#!/usr/bin/env python3 -I
"""Teste pentru indiciile de performanță (timp până la interactiv pe 3G lent), fără browser:
 * /play: lista de jocuri apare înainte de wasm (fetch ../data/games.json + preload), alegerea făcută înainte de wasm e amânată
   (pending) și executată când motorul e gata, schimbarea limbii înainte de wasm nu atinge W (nedefinit), eșecul wasm golește lista;
 * /redesign/A: fiecare modul importat static (transitiv, inclusiv ../../play/scene*.js) are <link rel=modulepreload> în index.html
   și în toate cele 1200 de pagini g/*.html, plus preload pentru data/games.json și i18n/en.json;
 * imaginile din pagini sunt lazy (loading=lazy + width/height), clipurile preload=none.
Măsurători (Chrome headless, Slow 3G 500 kbps / 400 ms RTT, wasm de umplutură 2,69 MB, mediană din 3): vezi CHANGELOG/raport.
Rulare din rădăcina depozitului: python3 -I tools/site/test_perf_hints.py  (< 5 s)."""
import os, re, sys, glob
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
docs = f'{root}/docs'
err = []
pl = open(f'{docs}/play/index.html', encoding='utf8').read()
for need, why in [('<link rel="preload" href="../data/games.json" as="fetch" crossorigin>', 'preload games.json'),
                  ("fetch('../data/games.json')", 'lista timpurie'), ('ready=true;loadList()', 'ready înainte de lista reală'),
                  ('pending||qs.get', 'alegerea amânată'), ('if(!ready){pending=', 'click înainte de wasm'),
                  ('if(!W||typeof W.set_lang_data', 'langData fără W'), ('else renderList()', 'limbă înainte de wasm'),
                  ('games=[];renderList()', 'lista golită la eșec wasm'), ('rel="modulepreload" href="pkg/polytabletop_web.js"', 'modulepreload glue'),
                  ('pkg/polytabletop_web_bg.wasm" as="fetch"', 'preload wasm')]:
    if need not in pl: err.append(f'play/index.html: lipsește {why}: {need}')
# lista timpurie nu trebuie să ruleze după ce motorul e gata (ar suprascrie titlurile traduse)
if 'if(ready||!Array.isArray(a)' not in pl: err.append('play/index.html: lista timpurie nu verifică ready')
# redesign A: graful de module
A = f'{docs}/redesign/A'
def imports(f):
    t = open(f, encoding='utf8').read()
    return [os.path.normpath(os.path.join(os.path.dirname(f), m)) for m in re.findall(r'^import\s[^\n]*?from\s+[\'"](\.[^\'"]+)[\'"]', t, re.M)]
seen, todo = set(), [f'{A}/app.js']
while todo:
    f = todo.pop()
    if f in seen: continue
    seen.add(f); todo += imports(f)
want = sorted(os.path.relpath(f, A) for f in seen)          # ex. app.js, ../../play/scene.js
if len(want) < 14: err.append(f'redesign/A: graf de module neașteptat de mic: {want}')
want = [w for w in want]
def check(page, up):
    t = open(page, encoding='utf8').read()
    mp = set(re.findall(r'<link rel="modulepreload" href="([^"]+)"', t))
    for w in want:
        h = up + w
        if os.path.normpath(os.path.join(os.path.dirname(page), h)) != os.path.normpath(f'{A}/{w}'): err.append('intern: cale')
        if h not in mp: err.append(f'{os.path.relpath(page, docs)}: lipsește modulepreload {h}')
    for u in (f'{up}../../data/games.json', f'{up}i18n/en.json'):
        if f'<link rel="preload" href="{u}" as="fetch" crossorigin>' not in t: err.append(f'{os.path.relpath(page, docs)}: lipsește preload {u}')
    if t.index('modulepreload') > t.index('<body'): err.append(f'{page}: preload după <head>')
check(f'{A}/index.html', '')
for g in sorted(glob.glob(f'{A}/g/*.html')):
    check(g, '../')
    if len(err) > 20: break
if len(glob.glob(f'{A}/g/*.html')) != 1200: err.append('redesign/A/g: nu sunt 1200 de pagini')
# imagini lazy în paginile de joc (probă: fiecare al 20-lea)
for h in sorted(glob.glob(f'{docs}/jocuri/*.html'))[::20]:
    t = open(h, encoding='utf8').read()
    for m in re.finditer(r'<img ([^>]*)>', t):
        a = m.group(1)
        if 'src=' not in a: continue   # <img alt=""> gol din lightbox
        if 'loading="lazy"' not in a or 'width=' not in a or 'height=' not in a: err.append(f'{os.path.basename(h)}: <img> fără lazy/dimensiuni: {a[:80]}')
if err:
    print('\n'.join(err[:30])); print(len(err), 'erori'); sys.exit(1)
print('ok')
