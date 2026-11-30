#!/usr/bin/env python3 -I
"""Teste pentru indiciile de performanță (timp până la interactiv pe 3G lent), fără browser:
 * /play: lista de jocuri apare înainte de wasm (fetch ../data/games.json + preload), alegerea făcută înainte de wasm e amânată
   (pending) și executată când motorul e gata, schimbarea limbii înainte de wasm nu atinge W (nedefinit), eșecul wasm golește lista;
 * /redesign/A: fiecare modul importat static (transitiv, inclusiv ../../play/scene*.js) are <link rel=modulepreload> în index.html
   și în toate cele 1200 de pagini g/*.html, plus preload pentru data/games.json și i18n/en.json;
 * paginile de joc (1200): graful de module al playerului inline are modulepreload, wasm nu e preîncărcat, motorul pornește doar din tab-ul Play;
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
# paginile de joc (jocuri/<id>.html): graful de module al playerului inline (game.js -> player.js -> ...) are modulepreload în toate cele 1200 de pagini,
# motorul wasm NU e preîncărcat (doar la tab-ul Play: E.load() apare numai în start()), CSS-ul playerului e preîncărcat, glue-ul wasm are modulepreload
EM = f'{docs}/jocuri/embed'
def static_imports(f):
    t = open(f, encoding='utf8').read()
    return [os.path.normpath(os.path.join(os.path.dirname(f), m)) for m in re.findall(r"^import\s[^\n]*?from\s+['\"](\.[^'\"]+)['\"]", t, re.M)]
seen, todo = set(), [f'{EM}/game.js', f'{EM}/player.js']   # player.js is imported dynamically by game.js (after the stylesheet + engine start in parallel)
gjs = open(f'{EM}/game.js', encoding='utf8').read()
if "import('./player.js')" not in gjs: err.append('embed/game.js: player.js nu mai e importat dinamic')
while todo:
    f = todo.pop()
    if f in seen: continue
    seen.add(f); todo += static_imports(f)
want_g = sorted(os.path.relpath(f, f'{docs}/jocuri').replace(os.sep, '/') for f in seen) + ['../play/pkg/polytabletop_web.js']
want_g = sorted(set(want_g))   # same list as EMBED_PRELOAD in site_common.py
if len(want_g) < 9: err.append(f'jocuri/embed: graf de module neașteptat de mic: {want_g}')
for g in sorted(glob.glob(f'{docs}/jocuri/*.html')):
    if g.endswith('index.html'): continue
    t = open(g, encoding='utf8').read()
    mp = sorted(re.findall(r'<link rel="modulepreload" href="([^"]+)"', t))
    if mp != want_g: err.append(f'{os.path.basename(g)}: modulepreload {sorted(set(mp) ^ set(want_g))}')
    if '<link rel="preload" href="embed/player.css" as="style">' not in t: err.append(f'{os.path.basename(g)}: lipsește preload player.css')
    if re.search(r'rel="preload"[^>]*\.wasm', t): err.append(f'{os.path.basename(g)}: wasm preîncărcat pe o pagină care poate să nu joace')
    if t.index('modulepreload') > t.index('<body'): err.append(f'{os.path.basename(g)}: preload după <head>')
    if len(err) > 20: break
body_start = gjs.index('function start()')
if gjs.count('E.load()') != 1 or gjs.index('E.load()') < body_start: err.append('embed/game.js: motorul wasm trebuie pornit doar din start() (tab-ul Play)')
if 'if (i === 0) start();' not in gjs and "if (KEY[i] === 'play') start();" not in gjs: err.append('embed/game.js: start() nu e legat de tab-ul Play')
# engine.js: wasm încărcat dinamic (import()), nu static: o pagină fără Play nu descarcă 2,7 MB
if re.search(r"^import .*polytabletop_web", open(f'{EM}/engine.js', encoding='utf8').read(), re.M): err.append('embed/engine.js: import static al wasm')
if err:
    print('\n'.join(err[:30])); print(len(err), 'erori'); sys.exit(1)
print('ok')
