#!/usr/bin/env python3 -I
"""Verificări pentru docs/: HTML parsabil, JSON-uri, chei i18n în 27 de limbi (8 inline + 19 în docs/i18n/*.js), pagini de aterizare per limbă, hreflang/sitemap, linkuri relative, 9x100 rânduri + 12 topuri pe categorii (exact 100 fiecare), o pagină pe joc jucabil.
Rulare din rădăcina depozitului: python3 -I tools/site/check_site.py"""
import os, re, json, sys, glob
from html.parser import HTMLParser
from urllib.parse import urlparse, unquote
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
docs = f'{root}/docs'
sys.path.insert(0, f'{root}/tools/site')
import ui_i18n, gen_landing
LANGS = ui_i18n.LANGS            # 27
OLD, NEW = ui_i18n.OLD, ui_i18n.NEW
assert len(LANGS) == 27 and len(set(LANGS)) == 27
err, media_missing = [], set()
class P(HTMLParser):
    def __init__(s): super().__init__(); s.noalt = []; s.refs = []; s.ids = set(); s.stack = []
    def handle_starttag(s, tag, a):
        a = dict(a)
        if tag == 'img' and not (a.get('alt') or '').strip() and a.get('role') != 'presentation':
            s.noalt.append(a.get('src', '?'))
        if tag == 'video' and not (a.get('aria-label') or a.get('aria-labelledby') or '').strip():
            s.noalt.append('video ' + a.get('poster', '?'))
        if 'id' in a: s.ids.add(a['id'])
        for k in ('href', 'src', 'poster'):
            if k in a and a[k]: s.refs.append((tag, k, a[k]))
pages = sorted(glob.glob(f'{docs}/*.html') + glob.glob(f'{docs}/jocuri/*.html') + [f'{docs}/{l}/index.html' for l in LANGS if os.path.exists(f'{docs}/{l}/index.html')])
ids = {}
for f in pages:
    t = open(f, encoding='utf8').read()
    p = P(); p.feed(t); p.close(); ids[f] = p.ids
    if p.noalt: err.append(f'{os.path.relpath(f, docs)}: {len(p.noalt)} <img>/<video> fără alt/aria-label (ex. {p.noalt[0]})')
    for tag, k, v in p.refs:
        if re.match(r'(https?:|mailto:|data:|#)', v) and not v.startswith('#'): continue
        path, _, frag = v.partition('#'); path = path.split('?')[0]
        tgt = f if not path else os.path.normpath(os.path.join(docs, unquote(path).lstrip('/')) if path.startswith('/') else os.path.join(os.path.dirname(f), unquote(path)))
        if '/media/' in tgt.replace('\\', '/'):
            if not os.path.exists(tgt): media_missing.add(os.path.relpath(tgt, docs))
            continue
        if '/play/pkg/' in tgt.replace('\\', '/'): continue   # the wasm engine is built by CI (pages.yml); the repository holds only an occasional snapshot of it, so links into it are not checked
        if os.path.isdir(tgt): tgt = os.path.join(tgt, 'index.html')
        if not os.path.exists(tgt): err.append(f'{os.path.relpath(f, docs)}: {k}={v} lipsește'); continue
for f in glob.glob(f'{docs}/**/*.json', recursive=True) + glob.glob(f'{root}/tools/site/data/*.json') + [f'{docs}/manifest.webmanifest']:
    try: json.load(open(f, encoding='utf8'))
    except Exception as e: err.append(f'JSON {f}: {e}')
# JSON-LD
for f in glob.glob(f'{docs}/jocuri/*.html'):
    m = re.search(r'<script type="application/ld\+json" id="ld">(.*?)</script>', open(f, encoding='utf8').read(), re.S)
    if m: json.loads(m.group(1))
# chei i18n: fiecare data-i* din fiecare pagină există în T pentru toate limbile și nu e gol
for f in glob.glob(f'{docs}/jocuri/*.html') + [f'{docs}/index.html']:
    t = open(f, encoding='utf8').read()
    if f.endswith('index.html') and '/jocuri/' not in f:
        continue
    m = re.search(r'const TT=(\{.*?\});\nconst T=', t, re.S)
    TT = json.loads(m.group(1))
    T = {l: {k: v[i] for k, v in TT.items()} for i, l in enumerate(OLD)}
    keys = set(re.findall(r'data-(?:i|ia|ialt|ialc)="(\w+)"', t))
    for l in OLD:
        for k in keys:
            if not T.get(l, {}).get(k): err.append(f'{os.path.basename(f)}: cheia {k} lipsește în {l}')
    for k in keys:   # cele 19 limbi încărcate la cerere trebuie să aibă aceleași chei
        for l in NEW:
            if not ui_i18n.UI[l].get(k): err.append(f'{os.path.basename(f)}: cheia {k} lipsește în {l} (i18n_x)')
    if len(set(len(T[l]) for l in OLD)) != 1: err.append(f'{f}: număr de chei diferit între limbi')
# index: T + TX
t = open(f'{docs}/index.html', encoding='utf8').read()
rk = json.load(open(f'{root}/tools/site/data/rankings.json', encoding='utf8'))['lists']
rows = {k: len(v) for k, v in rk.items()}
print('rânduri clasamente', rows)
assert all(v == 100 for v in rows.values()) and len(rows) == 9
cl = json.load(open(f'{root}/tools/site/data/rankings.json', encoding='utf8'))['cat_lists']
cnt = {}
for m in re.finditer(r'category: "([^"]*)"', open(f'{root}/polytabletop-games/src/catalog.rs', encoding='utf8').read()):
    cnt[m.group(1)] = cnt.get(m.group(1), 0) + 1
print('topuri pe categorii', {k: len(v) for k, v in cl.items()})
allc = [x['n'] for v in cl.values() for x in v]
if len(cl) != 12 or sum(len(v) for v in cl.values()) != sum(cnt.values()) or any(len(v) != 100 for v in cl.values()):
    err.append('topurile pe categorii nu au exact 100 de intrări / nu acoperă catalogul')
if len(set(allc)) != len(allc) or set(cnt.values()) != {100}:
    err.append('dubluri între topurile pe categorii sau catalog cu categorii ≠ 100')
for k, v in cl.items():
    if [x['r'] for x in v] != list(range(1, 101)): err.append(f'rang neconsecutiv în topul {k}')
for k, v in cl.items():
    print('top', k, 'jucabile', sum(1 for x in v if x['s'] in ('play', 'var')), 'din', len(v))
n_pages = len(glob.glob(f'{docs}/jocuri/*.html')) - 1
print('pagini de joc', n_pages)
import re as _re
_n_play = len(_re.findall(r'id: "[^"]+",\s*title:', open(f'{root}/polytabletop-games/src/lib.rs', encoding='utf8').read().split('fn playable_base()', 1)[1] + ''.join(open(f'{root}/polytabletop-games/src/{r}.rs', encoding='utf8').read() for r in ('q6_reg', 'b1_reg'))))
if n_pages != _n_play or n_pages < 240: err.append(f'pagini {n_pages} != jocuri jucabile {_n_play}')
sizes = [os.path.getsize(f) for f in glob.glob(f'{docs}/jocuri/*.html') if not f.endswith('index.html')]
print('dimensiune index', os.path.getsize(f'{docs}/index.html'), 'pagini max', max(sizes))
# limita a fost 64000, apoi 80000 pentru secțiunea „Explained simply” (pași + <img> per pas), apoi 84000 pentru textele alt statice (titlul jocului în fiecare <img>)
# apoi 86000 pentru pagina cu jocul sus (taburi, butoane precedent/următor sus + jos, schelet, 11 șiruri noi în 8 limbi inline); CSS-ul lightbox/tutorial și tot codul playerului sunt în fișiere comune (jocuri/embed/)
# apoi 87000: capul compact pentru desktop (mouse + fereastră lată) al paginii de joc
if max(sizes) > 87000: err.append('pagină > 87 KB')
import gzip
_gz = [len(gzip.compress(open(f, 'rb').read(), 6)) for f in glob.glob(f'{docs}/jocuri/*.html') if not f.endswith('index.html')]
print('pagini de joc gzip: medie', sum(_gz) // len(_gz), 'max', max(_gz))
if sum(_gz) / len(_gz) > 26000 or max(_gz) > 31000: err.append(f'pagini de joc prea grele după gzip (medie {sum(_gz) // len(_gz)}, max {max(_gz)}; limite 26000 / 31000)')
print('lipsă media (încă negenerată):', len(media_missing))
# imagini tutorial (docs/jocuri/img/<id>/sN.svg): trebuie să existe (lipsă = eroare), SVG valid, <= 128 KB (ținta 45 KB)
def read_sitemaps():
    """Conținutul concatenat al tuturor sitemap-urilor copil (sitemap.xml este un index) + verificarea indexului (fiecare copil < 5 MB, < 10000 URL-uri)."""
    idx = open(f'{docs}/sitemap.xml', encoding='utf8').read()
    if '<sitemapindex' not in idx: err.append('sitemap.xml nu este un index de sitemap'); return idx
    kids = re.findall(r'<loc>https://polytabletop\.chiuta\.ro/(sitemap-[^<]+\.xml)</loc>', idx)
    if not kids: err.append('sitemap.xml: niciun sitemap copil')
    out = []
    for k in kids:
        fp = f'{docs}/{k}'
        if not os.path.isfile(fp): err.append(f'sitemap index: {k} lipsește'); continue
        t_ = open(fp, encoding='utf8').read(); out.append(t_)
        if os.path.getsize(fp) >= 5 * 1024 * 1024: err.append(f'{k}: ≥ 5 MB')
        if t_.count('<url>') >= 10000: err.append(f'{k}: ≥ 10000 URL-uri')
    on_disk = sorted(os.path.basename(x) for x in glob.glob(f'{docs}/sitemap-*.xml'))
    if on_disk != sorted(kids): err.append(f'sitemap: fișiere pe disc {on_disk} ≠ index {sorted(kids)}')
    if 'Sitemap: https://polytabletop.chiuta.ro/sitemap.xml' not in open(f'{docs}/robots.txt', encoding='utf8').read(): err.append('robots.txt nu trimite la sitemap.xml')
    return '\n'.join(out)
sm = read_sitemaps()
simg = re.findall(r'<image:loc>https://polytabletop\.chiuta\.ro/([^<]+)</image:loc>', sm)
for rel in simg:
    if not os.path.isfile(f'{docs}/{rel}'): err.append(f'sitemap: imaginea {rel} lipsește')
big = 0
for f in glob.glob(f'{docs}/jocuri/img/*/s[0-3].svg'):
    n = os.path.getsize(f)
    if n > 45 * 1024: big += 1
    if n > 128 * 1024: err.append(f'{os.path.relpath(f, docs)}: {n} B > 128 KB')
    if not open(f, encoding='utf8').read(200).lstrip().startswith('<svg'): err.append(f'{f}: nu e SVG')
n_tu = sum(1 for f in glob.glob(f'{docs}/jocuri/*.html') if not f.endswith('index.html') and 'id="tu"' in open(f, encoding='utf8').read())
print('imagini în sitemap', len(simg), '| SVG-uri peste 45 KB', big, '| pagini cu „Explained simply”', n_tu)
if n_tu and len(simg) < 2 * n_tu: err.append('sitemap: prea puține imagini față de paginile cu tutorial')
# ---------- 27 de limbi: cheile complete, substituțiile, scripturile, fișierele docs/i18n/*.js, paginile de aterizare, hreflang, sitemap
ph = lambda t: sorted(re.findall(r'\{\w+\}', t))
tpl = open(f'{root}/tools/site/template.html', encoding='utf8').read()
land_en = gen_landing.js_dict(tpl, 'const T={', 'en')
pl = open(f'{docs}/play/index.html', encoding='utf8').read()
play_en = {}
for nm in ('const T={', 'const X={', 'const Y={'):
    play_en.update(gen_landing.js_dict(pl, nm, 'en'))
play_en.update({f'lv{i}': '' for i in range(4)})
want = {'site': set(ui_i18n._S), 'land': set(land_en), 'play': set(play_en)}
ref = {'site': {k: v[0] for k, v in ui_i18n._S.items()}, 'land': land_en, 'play': play_en}
CYR, HEB, LAT = re.compile('[\u0400-\u04FF]'), re.compile('[\u0590-\u05FF]'), re.compile('[A-Za-z]')
for c in NEW:
    X = ui_i18n.load_x(c)
    for ns in ('site', 'land', 'play'):
        miss, extra = want[ns] - set(X[ns]), set(X[ns]) - want[ns]
        if miss or extra: err.append(f'i18n_x/{c}.tsv [{ns}]: lipsă {sorted(miss)[:5]} în plus {sorted(extra)[:5]}')
        for k, v in X[ns].items():
            if not v.strip(): err.append(f'i18n_x/{c}.tsv: {ns}.{k} gol')
            elif k in ref[ns] and ref[ns][k] and ph(v) != ph(ref[ns][k]): err.append(f'i18n_x/{c}.tsv: {ns}.{k} substituții diferite {ph(v)} vs {ph(ref[ns][k])}')
    blob = ' '.join(X['site'].values())
    if c in ('sr', 'tt', 'rue', 'ru', 'uk', 'bg', 'mk') and not CYR.search(blob): err.append(f'{c}: fără chirilică')
    if c == 'yi' and not HEB.search(blob): err.append('yi: fără litere ebraice')
    if c in ('sr', 'tt', 'rue', 'rmy', 'yi', 'el', 'hy') and False: pass
    if c not in ('yi',) and HEB.search(blob): err.append(f'{c}: litere ebraice în limbă ne-ebraică')
    if c in ('rmy', 'sq', 'hr', 'cs', 'pl', 'sk', 'tr', 'eo', 'la') and CYR.search(blob): err.append(f'{c}: chirilică într-o limbă cu alfabet latin')
    f = f'{docs}/i18n/{c}.js'
    if not os.path.isfile(f): err.append(f'lipsește docs/i18n/{c}.js'); continue
    js = open(f, encoding='utf8').read()
    m = re.fullmatch(r'window\.PT_I18N=window\.PT_I18N\|\|\{\};PT_I18N\["%s"\]=(\{.*\});\n' % c, js, re.S)
    if not m: err.append(f'docs/i18n/{c}.js: format'); continue
    o = json.loads(m.group(1))
    if set(o['site']) != want['site'] or set(o['land']) != want['land'] or set(o['play']) != want['play']: err.append(f'docs/i18n/{c}.js: chei diferite')
    if any('__N__' in v for v in o['land'].values()): err.append(f'docs/i18n/{c}.js: __N__ rămas')
# index: 27 opțiuni, 27 hreflang + x-default, <b>27</b>
idx = open(f'{docs}/index.html', encoding='utf8').read()
for pth, txt in (('index.html', idx), ('jocuri/index.html', open(f'{docs}/jocuri/index.html', encoding='utf8').read())):
    sel = re.search(r'<select id="lang"[^>]*>(.*?)</select>', txt, re.S).group(1)
    if re.findall(r'value="(\w+)"', sel) != LANGS: err.append(f'{pth}: selectorul de limbă ≠ cele 27 de limbi')
    hl_ = re.findall(r'<link rel="alternate" hreflang="([\w-]+)" href="([^"]*)"', txt)
    if any('?' in h for _, h in hl_): err.append(f'{pth}: hreflang spre URL cu ?lang= (ne-canonic)')
    if pth == 'index.html' and sorted(x for x, _ in hl_) != sorted(LANGS + ['x-default']): err.append(f'{pth}: hreflang ≠ 27 + x-default')
    if pth != 'index.html' and hl_: err.append(f'{pth}: pagina își schimbă limba la același URL, nu are alternative hreflang')
    if '"yi"' not in txt or 'dir=RTL' in txt: pass
    if 'RTL=["yi"]' not in txt: err.append(f'{pth}: lipsește RTL pentru idiș')
if '<b data-n="27">27</b>' not in idx: err.append('index.html: numărul de limbi nu e 27')
if not re.search(r'const LANGS=\[%s\]' % ','.join('"%s"' % l for l in LANGS), idx): err.append('index.html: LANGS ≠ 27')
if re.findall(r'value="(\w+)"', re.search(r'const ALL=(\[.*?\])', pl).group(1).replace('"', 'value="', 1)) is None: pass
if json.loads(re.search(r'const ALL=(\[.*?\])', pl).group(1)) != LANGS: err.append('play/index.html: ALL ≠ 27 de limbi')
# pagini de aterizare
for l in LANGS:
    f = f'{docs}/{l}/index.html'
    if not os.path.isfile(f): err.append(f'lipsește pagina de aterizare {l}/'); continue
    t = open(f, encoding='utf8').read()
    want_dir = 'rtl' if l == 'yi' else 'ltr'
    if f'<html lang="{l}" dir="{want_dir}">' not in t: err.append(f'{l}/index.html: <html lang/dir>')
    if f'<link rel="canonical" href="https://polytabletop.chiuta.ro/{l}/">' not in t: err.append(f'{l}/index.html: canonical')
    if sorted(re.findall(r'<link rel="alternate" hreflang="([\w-]+)"', t)) != sorted(LANGS + ['x-default']): err.append(f'{l}/index.html: hreflang')
    if len(re.findall(r'<li><a href="\.\./(\w+)/" lang="\1" hreflang="\1" data-lp-lang', t)) != 54: err.append(f'{l}/index.html: selector de limbi (27 in the ribbon + 27 in the grid)')
    if '__N__' in t or '{t}' in t: err.append(f'{l}/index.html: substituție nerezolvată')
sm27 = sm
for l in LANGS:
    if f'<loc>https://polytabletop.chiuta.ro/{l}/</loc>' not in sm27: err.append(f'sitemap: lipsește {l}/')
for blk in re.findall(r'<url>.*?</url>', sm27, re.S):
    n_ = len(re.findall(r'hreflang="', blk)); landing_ = re.search(r'<loc>https://polytabletop\.chiuta\.ro/(\w*/)?</loc>', blk) is not None
    if n_ != (28 if landing_ else 0): err.append('sitemap: alternative hreflang doar la pagini de aterizare (27 + x-default), niciuna la restul'); break
    if '?lang=' in blk: err.append('sitemap: alternativă ?lang= (ne-canonică)'); break
# README.<cod>.md: toate cele 27, cu numărul de jocuri și categoriile din README.md
rm = open(f'{root}/README.md', encoding='utf8').read()
n_games = re.search(r'(\d+) playable games', rm).group(1)
for l in LANGS:
    f = f'{root}/README.md' if l == 'en' else f'{root}/README.{l}.md'
    if not os.path.isfile(f): err.append(f'lipsește README.{l}.md'); continue
    t = open(f, encoding='utf8').read()
    if t.split('\n')[0].count('](README') != 26 or f'**{ui_i18n.NATIVE[l]}**' not in t.split('\n')[0]: err.append(f'README.{l}.md: lista de limbi din prima linie')
    if l in NEW and (n_games not in t or t.count('| 100 |') != 12 or '**1200**' not in t.replace(f'**{n_games}**', '**1200**')): err.append(f'README.{l}.md: număr de jocuri/categorii')
print('ERORI:' if err else 'OK: nicio eroare', *err[:40], sep='\n')
sys.exit(1 if err else 0)
