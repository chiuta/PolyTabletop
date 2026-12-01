#!/usr/bin/env python3 -I
"""Generează pagini de aterizare statice per limbă: docs/<cod>/index.html (27 limbi), fără JavaScript.
Textele vin din dicționarul `land` al lui template.html (primele 8 limbi) și din data/i18n_x/<cod>.tsv (celelalte 19).
Rulare din rădăcina depozitului: python3 -I tools/site/gen_landing.py   (apelat și de gen_site.py)"""
import re, json, os, sys, html as H
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
sys.path.insert(0, f'{root}/tools/site')
import ui_i18n
from site_common import SITE, og_block, ld_site
esc = H.escape

def js_dict(src, name_start, lang):
    """{cheie: text} pentru dicționarul `lang:{...}` din blocul JS care începe la name_start."""
    i = src.index(name_start)
    m = re.compile(r'(?:^|\n)' + lang + r':\{').search(src, i)
    st = m.end(); depth = 1; j = st; instr = False
    while depth:
        c = src[j]
        if instr:
            if c == '\\': j += 1
            elif c == '"': instr = False
        else:
            if c == '"': instr = True
            elif c == '{': depth += 1
            elif c == '}': depth -= 1
        j += 1
    d = {}
    for mm in re.finditer(r'(\w+):"((?:[^"\\]|\\.)*)"', src[st:j - 1]):
        d[mm.group(1)] = json.loads('"' + mm.group(2) + '"')
    return d

def land_texts(n_games):
    tpl = open(f'{root}/tools/site/template.html', encoding='utf8').read()
    out = {l: js_dict(tpl, 'const T={', l) for l in ui_i18n.OLD}
    for c in ui_i18n.NEW:
        out[c] = dict(ui_i18n.X[c]['land'])
    return {l: {k: v.replace('__N__', str(n_games)) for k, v in d.items()} for l, d in out.items()}

def asset_head(base):
    return f'<link rel="stylesheet" href="{base}assets/land.css">'

def page(l, t, n_games):
    import landing_ui as LU
    d = 'rtl' if l in ui_i18n.RTL else 'ltr'
    g = lambda k: esc(t.get(k) or '')
    alts = '\n'.join(f'<link rel="alternate" hreflang="{x}" href="{SITE}/{x}/">' for x in ui_i18n.LANGS)
    feats = ''.join(f'<li class="card"><b>{g(f"f{i}t")}</b>{g(f"f{i}d")}</li>' for i in range(1, 6))
    og = og_block(t.get('title') or '', t.get('desc') or '', f'{SITE}/{l}/', l)
    ld = ld_site(l, t.get('title') or '', t.get('desc') or '', f'{SITE}/{l}/', n_games, ui_i18n.LANGS) + '\n' + LU.faq_ld(t)
    modes = ''.join(f'<li class="card"><b>{g(f"m{i}t")}</b>{g(f"m{i}d")}</li>' for i in range(1, 8))
    top, bottom = LU.top(t, l, '../'), LU.bottom(t, l, '../')
    return f'''<!DOCTYPE html>
<html lang="{l}" dir="{d}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{g("title")}</title>
<meta name="description" content="{g("desc")}">
<meta name="color-scheme" content="light dark">
<link rel="canonical" href="{SITE}/{l}/">
<link rel="icon" href="../icon.svg" type="image/svg+xml">
<link rel="manifest" href="../manifest.webmanifest">
<link rel="alternate" hreflang="x-default" href="{SITE}/">
{alts}
{og}
{ld}
{asset_head("../")}
<script src="../ptx/ptx.js"></script>
</head>
<body class="lpg">
<a class="skip" href="#main">{g("skip")}</a>
<header class="lp-wrap lpg-top"><a class="lpg-brand" href="../{l}/" aria-label="PolyTabletop">Poly<span>Tabletop</span></a>
<nav class="lpg-nav" aria-label="{g("nav_aria")}"><a href="../jocuri/?lang={l}">{g("nav_games")}</a><a href="../play/?lang={l}">{g("nav_modes")}</a><a href="#lp-download">{g("nav_install")}</a></nav><span class="ptx-slot" data-ptx-slot></span></header>
<main id="main">
{top}
<div class="lpg-more">
<section><h2>{g("what_h")}</h2><p>{g("what_p1")}</p><p>{g("what_p2")}</p><ul class="g">{feats}</ul></section>
<section><h2>{g("modes_h")}</h2><ul class="g">{modes}</ul></section>
<section><h2>{g("inst_h")}</h2><p>{g("inst_p")}</p><pre><code>curl -fsSL https://raw.githubusercontent.com/chiuta/PolyTabletop/main/install.sh | bash
polytabletop --lang {l} play chess</code></pre></section>
<section><h2>{g("clean_h")}</h2><p>{g("clean_p1")}</p><p>{g("clean_p2")}</p></section>
<section><h2>{g("lic_h")}</h2><p>{g("lic_p")}</p><p>{g("free_p1")}</p><p>{g("free_p2")}</p></section>
</div>
{bottom}
</main>
<footer>{g("foot")}</footer>
<script src="../assets/land.js" defer></script>
</body>
</html>
'''

def write_assets():
    os.makedirs(f'{root}/docs/assets', exist_ok=True)
    for f in ('land.css', 'stage.js', 'land.js'):
        s = open(f'{root}/tools/site/land/{f}', encoding='utf8').read()
        open(f'{root}/docs/assets/{f}', 'w', encoding='utf8', newline='\n').write(s)

def main():
    n = len(json.load(open(f'{root}/docs/data/games.json', encoding='utf8')))
    assert n >= 240, n
    T = land_texts(n)
    for l in T: T[l].update({k: v for k, v in ui_i18n.UI[l].items() if k.startswith('lp_') or k in ('cat_rpg', 'cat_kids')})
    write_assets()
    for l in ui_i18n.LANGS:
        os.makedirs(f'{root}/docs/{l}', exist_ok=True)
        open(f'{root}/docs/{l}/index.html', 'w', encoding='utf8', newline='\n').write(page(l, T[l], n))
    print('pagini de aterizare', len(ui_i18n.LANGS), 'jocuri', n)

if __name__ == '__main__':
    main()
