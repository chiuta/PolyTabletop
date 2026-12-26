#!/usr/bin/env python3 -I
"""Redesign prototype, variant A "Dock": generates docs/redesign/A/ (shell + one tiny page per game) from docs/data/games.json.

Everything is data-driven; there is no per-game hand work:
  * redesign_A/*.js, redesign_A/a.css       -> copied verbatim (plain ES modules + CSS, no build step, no framework, no CDN);
  * redesign_A/newstrings.psv               -> 20 new shell strings x 27 languages;
  * play strings, category names, tutorial UI -> merged per language from ui_i18n.py / docs/i18n / docs/play (existing sources);
  * docs/redesign/A/i18n/<lang>.json, meta.js -> generated;
  * docs/redesign/A/index.html (lobby) and g/<id>.html (1200 pages, ~1 KB each, CSP meta from gen_csp.py);
  * a row for this variant in docs/redesign/index.html (created if missing; only this row is touched if it exists).
Deterministic (no clock, sorted output).  Run:  python3 -I tools/site/gen_redesign_A.py [--docs DIR]
Design note: docs/redesign/README.md."""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
sys.path.insert(0, HERE)
import ui_i18n as U   # noqa: E402
import gen_csp        # noqa: E402
import gen_upd        # noqa: E402
import redesign_meta as RM  # noqa: E402

SRC = os.path.join(HERE, 'redesign_A')
V = 'A'
BASE = 'https://polytabletop.chiuta.ro/'
EN_LAND = {'tagline': 'Table games without borders.', 'nav_games': 'Games', 'lang_label': 'Language',
           'theme': 'Toggle light/dark theme', 'search_ph': 'e.g. chess, go, rummy…', 'cat_all': 'All'}
LAND_KEYS = list(EN_LAND)
PLAY_KEYS = ['search', 'all', 'mode', 'm0', 'm1', 'm2', 'level', 'lv0', 'lv1', 'lv2', 'lv3', 'restart', 'go', 'ph', 'rules', 'your', 'ai',
             'p', 'win', 'lose', 'wp', 'draw', 'load', 'err', 'pick', 'cnt', 'show', 'anim', 'hc', 'kbd', 'last', 'foc', 'sel', 'sc',
             'd3', 'd2', 'r3', 't3', 'k3', 'c3', 'cvl']
TU_KEYS = ['btn', 'close', 'none', 'eli5', 'eli10', 'tabs', 'alt', 'loading']


def w(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', encoding='utf8', newline='') as f:
        f.write(text)


def js_literal(src):
    """JS object literal (unquoted keys, trailing commas, double-quoted strings) -> Python object."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if c == '"':
            j = i + 1
            while src[j] != '"':
                j += 2 if src[j] == '\\' else 1
            out.append(src[i:j + 1]); i = j + 1
        elif c in '}]':
            while out and out[-1].strip() in (',', ''):
                out.pop()
            out.append(c); i += 1
        elif c.isalpha() or c == '_':
            j = i
            while j < n and (src[j].isalnum() or src[j] == '_'):
                j += 1
            word = src[i:j]
            k = j
            while k < n and src[k] == ' ':
                k += 1
            out.append('"%s"' % word if k < n and src[k] == ':' else word); i = j
        else:
            out.append(c); i += 1
    return json.loads(''.join(out))


def inline_play(docs):
    """Play strings of the 8 inline languages from docs/play/index.html (hand-written there: T + X + Y)."""
    s = open(os.path.join(docs, 'play', 'index.html'), encoding='utf8').read()
    res = {l: {} for l in U.OLD}
    for name, nxt in (('T', '\nconst X={'), ('X', '\nfor(const l in X)'), ('Y', '\nfor(const l in Y)')):
        a = s.index('const %s={' % name) + len('const %s=' % name)
        b = s.index(nxt, a) if name != 'Y' else s.index('\nfor(const l in Y)', a)
        body = s[a:b].strip()
        if name == 'T':
            body = body[:body.rindex('}') + 1]
        else:
            body = body.rstrip(';')
        for l, d in js_literal(body).items():
            if l in res:
                res[l].update(d)
    for l, d in res.items():
        for i, v in enumerate(d.pop('lv', [])):
            d['lv%d' % i] = v
    return res


def i18n_js(docs, l):
    s = open(os.path.join(docs, 'i18n', l + '.js'), encoding='utf8').read()
    return json.loads(s[s.index('"]=', s.index('PT_I18N["')) + 3:].strip().rstrip(';'))


def build_strings(docs, cats):
    inl = inline_play(docs)
    tut = json.load(open(os.path.join(docs, 'play', 'tutorials.json'), encoding='utf8'))['ui']
    new = {}
    for line in open(os.path.join(SRC, 'newstrings.psv'), encoding='utf8'):
        if line.startswith('#') or not line.strip():
            continue
        p = line.rstrip('\n').split('|')
        assert len(p) == 28, p[0]
        for l, v in zip(U.LANGS, p[1:]):
            new.setdefault(l, {})[p[0]] = v
    out = {}
    for l in U.LANGS:
        d = {}
        play = inl[l] if l in inl else U.X[l]['play']
        for k in PLAY_KEYS:
            if play.get(k):
                d[k] = play[k]
        land = EN_LAND if l == 'en' else i18n_js(docs, l)['land']
        for k in LAND_KEYS:
            if land.get(k):
                d['land_' + k] = land[k]
        for c in cats:
            d['cat_' + c] = U.UI[l]['cat_' + c]
        d['cat_l'] = U.UI[l]['cat_l']
        for k in TU_KEYS:
            v = (tut.get(l) or tut['en']).get(k)
            if v:
                d['tu_' + k] = v
        d.update(new[l])
        out[l] = d
    en = out['en']
    for l, d in out.items():          # every key exists in every language (fallback = English), so the shell never shows a key name
        for k, v in en.items():
            d.setdefault(k, v)
    return out


# The module graph is 3 levels deep (index -> app.js -> browser/player/... -> dom/icons/...) and the first data fetches only start after
# it has run: on a 400 ms-RTT connection that is ~5 sequential round trips. modulepreload of the whole graph + preload of the two JSON
# files every page needs turns it into one parallel wave (measured with tools/site/measure_tti.mjs).
GRAPH = ['app.js', 'meta.js', 'dom.js', 'icons.js', 'i18n.js', 'data.js', 'browser.js', 'inspector.js', 'player.js', 'lobby.js', 'gesture.js', 'engine.js']
PLAY_JS = ['scene.js', 'scene_fx.js', 'scene3d.js']


def preloads(rel):
    up = '../' * rel.count('/')
    h = ''.join(f'<link rel="modulepreload" href="{up}{f}">' for f in GRAPH)
    h += ''.join(f'<link rel="modulepreload" href="{up}../../play/{f}">' for f in PLAY_JS)
    h += f'<link rel="preload" href="{up}../../data/games.json" as="fetch" crossorigin><link rel="preload" href="{up}i18n/en.json" as="fetch" crossorigin>\n'
    return h


def page(rel, title, desc, gid, cat, noscript):
    social = RM.social(title, desc, RM.og_for(cat))
    html = f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>{title}</title>
<meta name="description" content="{desc}">
<meta name="robots" content="noindex">
{social}
<meta name="theme-color" content="#0f0e0c">
<link rel="manifest" href="{'../' * (rel.count('/') + 2)}manifest.webmanifest">
<link rel="icon" href="{'../' * (rel.count('/') + 2)}icon.svg" type="image/svg+xml">
<link rel="stylesheet" href="{'../' * rel.count('/')}a.css">
{preloads(rel)}<script src="{'../' * (rel.count('/') + 2)}ptx/ptx.js"></script></head>
<body class="a" data-g="{gid}" data-c="{cat}">
<div id="app"></div>
<noscript>{noscript}</noscript>
<script type="module" src="{'../' * rel.count('/')}app.js"></script>
</body>
</html>
'''
    return gen_csp.apply(html, 'redesign/' + V + '/' + rel)


def esc(s):
    return s.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;').replace('"', '&quot;')


def row_html():
    return (f'<li data-v="{V}"><a href="{V}/"><b>{V} · Dock</b></a> — quiet, premium, content-first: bottom dock + swipe-up game sheet on phones, '
            'rail + drawer on tablets, sidebar + inspector on desktop; floating glass controls, spring motion, brass on dark wood.</li>')


def update_index(docs):
    p = os.path.join(docs, 'redesign', 'index.html')
    row = row_html()
    if os.path.exists(p):
        t = open(p, encoding='utf8', newline='').read()
        if f'<li data-v="{V}">' in t:
            t = re.sub(r'<li data-v="%s">.*?</li>' % V, lambda m: row, t, flags=re.S)
        else:
            t = t.replace('<ul>\n', '<ul>\n' + row + '\n', 1)
        if 'og:title' not in t:   # hub created by an older generator run: add the description + social block the site test requires
            ht = 'PolyTabletop — site redesign prototypes'
            hd = 'Live prototypes for a redesign of the PolyTabletop site: every game runs inline, in 2D and 3D, in 27 languages.'
            meta = ('' if 'name="description"' in t else f'<meta name="description" content="{hd}">') + RM.social(ht, hd, RM.og_for(None))
            t = t.replace('<meta name="robots" content="noindex">', '<meta name="robots" content="noindex">' + meta, 1)
            assert 'og:title' in t
        t = t.replace('content="width=device-width,initial-scale=1">', 'content="width=device-width,initial-scale=1,viewport-fit=cover">')
        w(p, gen_csp.apply(t, 'redesign/index.html'))
        return
    html = f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>PolyTabletop — site redesign prototypes</title>
<meta name="description" content="Live prototypes for a redesign of the PolyTabletop site: every game runs inline, in 2D and 3D, in 27 languages.">
<meta name="robots" content="noindex">
{RM.social("PolyTabletop — site redesign prototypes", "Live prototypes for a redesign of the PolyTabletop site: every game runs inline, in 2D and 3D, in 27 languages.", RM.og_for(None))}
<meta name="color-scheme" content="light dark">
<style>body{{font:16px/1.5 system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem}}li{{margin:.6rem 0}}a{{padding:.4rem 0;display:inline-block;min-height:44px}}</style>
</head>
<body>
<h1>Redesign prototypes</h1>
<p>Each variant is generated from <code>docs/data/games.json</code> by <code>tools/site/gen_redesign_&lt;V&gt;.py</code>. Design notes: <a href="README.md">README.md</a>.</p>
<ul>
{row}
</ul>
</body>
</html>
'''
    w(p, gen_csp.apply(html, 'redesign/index.html'))


def main(docs):
    out = os.path.join(docs, 'redesign', V)
    games = json.load(open(os.path.join(docs, 'data', 'games.json'), encoding='utf8'))
    cats = json.load(open(os.path.join(docs, 'jocuri', 'list', 'en.json'), encoding='utf8'))['c']
    assert sorted(cats) == sorted({g[1] for g in games}), 'category list != games.json'
    # static assets (sorted, byte copy)
    for f in sorted(os.listdir(SRC)):
        if f.endswith(('.js', '.css')):
            w(os.path.join(out, f), open(os.path.join(SRC, f), encoding='utf8', newline='').read())
    # meta.js + i18n
    langs = [[l, U.NATIVE[l]] for l in U.LANGS]
    w(os.path.join(out, 'meta.js'), '// generated by tools/site/gen_redesign_A.py; do not edit\n'
      'export const LANGS=%s;\nexport const RTL=%s;\nexport const CATS=%s;\n' % (
          json.dumps(langs, ensure_ascii=False, separators=(',', ':')), json.dumps(sorted(U.RTL)), json.dumps(cats)))
    for l, d in sorted(build_strings(docs, cats).items()):
        w(os.path.join(out, 'i18n', l + '.json'), json.dumps(d, ensure_ascii=False, sort_keys=True, separators=(',', ':')) + '\n')
    # pages
    ns_home = ''.join(f'<a href="../../jocuri/cat/{c}.html">{c}</a> ' for c in cats)
    w(os.path.join(out, 'index.html'), page('index.html', 'PolyTabletop — table games without borders (redesign A)',
                                            '1200 table games that run in your browser, in 2D and 3D, in 27 languages. Redesign prototype, variant A.',
                                            '', '', 'PolyTabletop needs JavaScript and WebAssembly to run the games. Classic pages: <a href="../../">PolyTabletop</a> ' + ns_home))
    for gid, cat, en in games:
        t = esc(en)
        w(os.path.join(out, 'g', gid + '.html'), page(
            'g/' + gid + '.html', f'{t} — PolyTabletop',
            f'Play {t} in your browser: 2D and 3D, against the AI or a friend, offline, 27 languages.', gid, cat,
            f'This game needs JavaScript and WebAssembly. <a href="../../../jocuri/{gid}.html">{t}</a>'))
    update_index(docs)
    gen_upd.stamp(docs)
    print('redesign A: %d game pages, 27 languages' % len(games))


if __name__ == '__main__':
    d = os.path.join(ROOT, 'docs')
    if '--docs' in sys.argv:
        d = os.path.abspath(sys.argv[sys.argv.index('--docs') + 1])
    main(d)
