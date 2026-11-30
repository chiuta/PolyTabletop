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

CSS = ('body{margin:0;font:1rem/1.65 system-ui,-apple-system,"Segoe UI",Roboto,"Noto Sans","Noto Sans Armenian","Noto Sans Hebrew",Sylfaen,"DejaVu Sans",Arial,sans-serif;background:#f5f3ee;color:#1b1f26}'
       '@media(prefers-color-scheme:dark){body{background:#10151c;color:#e6e9ee}a{color:#7dcdff}.card{background:#18202a;border-color:#2a3441}}'
       'html[dir=rtl] body{font-family:"Noto Sans Hebrew","Arial Hebrew",David,Arial,system-ui,sans-serif}'
       '.w{max-width:60rem;margin:0 auto;padding:0 1rem}a{color:#0b5cad}h1{font-size:clamp(2rem,6vw,3rem);margin:.4rem 0}h2{margin:2rem 0 .6rem}'
       '.eb{font-weight:700;letter-spacing:.06em;text-transform:uppercase;font-size:.85rem;margin:1.5rem 0 0}.tag{font-size:1.4rem;font-weight:650;margin:0 0 1rem}'
       '.cta a{display:inline-block;min-height:44px;line-height:44px;padding:0 1.2rem;margin:.2rem .4rem .2rem 0;border:2px solid currentColor;border-radius:10px;font-weight:700;text-decoration:none}'
       '.g{display:grid;gap:.8rem;grid-template-columns:repeat(auto-fit,minmax(15rem,1fr));padding:0;list-style:none}'
       '.card{background:#fff;border:1px solid #d9d5cb;border-radius:10px;padding:.7rem .9rem}.card b{display:block}'
       'nav ul{display:flex;flex-wrap:wrap;gap:.3rem .9rem;list-style:none;padding:0;margin:.8rem 0}nav a[aria-current]{font-weight:800;text-decoration:none}'
       'pre,code{direction:ltr;unicode-bidi:isolate}pre{overflow-x:auto;max-width:100%}footer{padding:2rem 0;opacity:.85}.skip{position:absolute;inset-inline-start:-9999px}.skip:focus{inset-inline-start:.5rem;top:.5rem;background:#fff;color:#000;padding:.6rem 1rem;z-index:20}')

def page(l, t, n_games):
    d = 'rtl' if l in ui_i18n.RTL else 'ltr'
    g = lambda k: esc(t.get(k) or '')
    alts = '\n'.join(f'<link rel="alternate" hreflang="{x}" href="{SITE}/{x}/">' for x in ui_i18n.LANGS)
    cur = lambda x: ' aria-current="page"' if x == l else ''
    switch = ''.join(f'<li><a href="../{x}/" hreflang="{x}" lang="{x}"{cur(x)}>{esc(ui_i18n.NATIVE[x])}</a></li>' for x in ui_i18n.LANGS)
    feats = ''.join(f'<li class="card"><b>{g(f"f{i}t")}</b>{g(f"f{i}d")}</li>' for i in range(1, 6))
    og = og_block(t.get('title') or '', t.get('desc') or '', f'{SITE}/{l}/', l)
    ld = ld_site(l, t.get('title') or '', t.get('desc') or '', f'{SITE}/{l}/', n_games, ui_i18n.LANGS)
    modes = ''.join(f'<li class="card"><b>{g(f"m{i}t")}</b>{g(f"m{i}d")}</li>' for i in range(1, 8))
    return f'''<!DOCTYPE html>
<html lang="{l}" dir="{d}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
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
<style>{CSS}</style>
</head>
<body>
<a class="skip" href="#main">{g("skip")}</a>
<header class="w"><nav aria-label="{g("lang_label")}"><ul>{switch}</ul></nav></header>
<main id="main" class="w">
<p class="eb">{g("eyebrow")}</p>
<h1>PolyTabletop</h1>
<p class="tag">{g("tagline")}</p>
<p>{g("lead")}</p>
<p class="cta"><a href="../index.html?lang={l}#install">{g("cta_install")}</a><a href="../index.html?lang={l}#games">{g("games_h")}</a><a href="https://github.com/chiuta/PolyTabletop" rel="noopener">{g("cta_gh")}</a></p>
<section><h2>{g("what_h")}</h2><p>{g("what_p1")}</p><p>{g("what_p2")}</p><ul class="g">{feats}</ul></section>
<section><h2>{g("modes_h")}</h2><ul class="g">{modes}</ul></section>
<section><h2>{g("inst_h")}</h2><p>{g("inst_p")}</p><pre><code>curl -fsSL https://raw.githubusercontent.com/chiuta/PolyTabletop/main/install.sh | bash
polytabletop --lang {l} play chess</code></pre></section>
<section><h2>{g("clean_h")}</h2><p>{g("clean_p1")}</p><p>{g("clean_p2")}</p></section>
<section><h2>{g("lic_h")}</h2><p>{g("lic_p")}</p><p>{g("free_p1")}</p><p>{g("free_p2")}</p></section>
</main>
<footer class="w">{g("foot")}</footer>
</body>
</html>
'''

def main():
    n = len(json.load(open(f'{root}/docs/data/games.json', encoding='utf8')))
    assert n >= 240, n
    T = land_texts(n)
    for l in ui_i18n.LANGS:
        os.makedirs(f'{root}/docs/{l}', exist_ok=True)
        open(f'{root}/docs/{l}/index.html', 'w', encoding='utf8', newline='\n').write(page(l, T[l], n))
    print('pagini de aterizare', len(ui_i18n.LANGS), 'jocuri', n)

if __name__ == '__main__':
    main()
