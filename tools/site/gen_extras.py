#!/usr/bin/env python3 -I
"""Fișiere „de infrastructură” ale site-ului: docs/404.html (27 de limbi, limba din navigator.languages), docs/.well-known/security.txt (RFC 9116), docs/humans.txt.
Determinist (fără ceas): datele vin din site_common.py. Rulare din rădăcină: python3 -I tools/site/gen_extras.py   (apelat de gen_site.py)"""
import os, sys, json, glob, html as H
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
sys.path.insert(0, f'{root}/tools/site')
import ui_i18n
from site_common import SITE, REPO, CONTACT, SECURITY_EXPIRES, LASTMOD
docs = f'{root}/docs'
LANGS, UI = ui_i18n.LANGS, ui_i18n.UI

def load_404():
    out = {}
    for line in open(f'{root}/tools/site/data/i18n_404.tsv', encoding='utf8'):
        if line.startswith('#') or not line.strip():
            continue
        c, t, m = line.rstrip('\n').split('\t')
        out[c] = (t, m)
    assert set(out) == set(LANGS), sorted(set(LANGS) ^ set(out))
    return out

CSS = ('body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;font:1rem/1.6 system-ui,-apple-system,"Segoe UI",Roboto,"Noto Sans","Noto Sans Armenian","Noto Sans Hebrew",Sylfaen,"DejaVu Sans",Arial,sans-serif;background:#f5f3ee;color:#1b2230}'
       '@media(prefers-color-scheme:dark){body{background:#10151c;color:#e8edf3}a{color:#7dcdff}input{background:#19212b;color:#e8edf3;border-color:#2c3745}}'
       'main{max-width:34rem;padding:1.5rem;text-align:center}a{color:#0b57d0}h1{font-size:clamp(1.7rem,6vw,2.4rem);margin:.4rem 0}.c{font-size:4rem;font-weight:800;letter-spacing:.04em;margin:0;opacity:.35}'
       'ul{list-style:none;padding:0;margin:1.2rem 0;display:flex;flex-wrap:wrap;gap:.6rem;justify-content:center}'
       'ul a{display:inline-block;min-height:44px;line-height:44px;padding:0 1.1rem;border:2px solid currentColor;border-radius:10px;font-weight:700;text-decoration:none}'
       'form{display:flex;flex-direction:column;gap:.4rem;align-items:center;margin-top:1.4rem}label{font-weight:650}'
       'input[type=search]{width:100%;max-width:22rem;min-height:44px;box-sizing:border-box;padding:0 .8rem;font:inherit;border:2px solid #8a93a0;border-radius:10px}'
       'button{min-height:44px;padding:0 1.2rem;font:inherit;font-weight:700;border-radius:10px;border:2px solid currentColor;background:transparent;color:inherit;cursor:pointer}'
       'html[dir=rtl] body{font-family:"Noto Sans Hebrew","Arial Hebrew",David,Arial,system-ui,sans-serif}')

JS = r'''(function(){
var L=%LANGS%,N=%DATA%,s;
function pick(){try{s=localStorage.getItem("pt-lang")||localStorage.getItem("ptt_lang")}catch(e){s=null}
if(s&&N[s])return s;var a=navigator.languages||[navigator.language||""];
for(var i=0;i<a.length;i++){var c=String(a[i]).split(/[-_]/)[0].toLowerCase();if(N[c])return c}return "en"}
var l=pick(),d=N[l],$=function(i){return document.getElementById(i)};
document.documentElement.lang=l;document.documentElement.dir=l==="yi"?"rtl":"ltr";
document.title=d.t+" - PolyTabletop";
$("t").textContent=d.t;$("m").textContent=d.m;$("lh").textContent=d.h;$("lp").textContent=d.p;$("lg").textContent=d.g;$("ql").textContent=d.s;$("qb").textContent=d.s;
$("lh").href="/"+l+"/";$("lp").href="/play/?lang="+l;$("lg").href="/jocuri/?lang="+l;
$("sf").addEventListener("submit",function(e){e.preventDefault();var q=$("q").value.trim();location.href="/jocuri/?lang="+l+(q?"&q="+encodeURIComponent(q):"")});
})();'''

def page_404():
    T = load_404()
    data = {}
    for l in LANGS:
        u = UI[l]
        data[l] = {'t': T[l][0], 'm': T[l][1], 'h': u['pg_home'], 'p': u['pg_play_web'].lstrip('▶ ').strip(), 'g': u['nav_pages'], 's': u['pg_search']}
    en = data['en']
    js = JS.replace('%LANGS%', json.dumps(LANGS)).replace('%DATA%', json.dumps(data, ensure_ascii=False, separators=(',', ':')).replace('</', '<\\/'))
    return f'''<!DOCTYPE html>
<html lang="en" dir="ltr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{H.escape(en["t"])} - PolyTabletop</title>
<meta name="description" content="{H.escape(en["m"])}">
<meta name="robots" content="noindex, follow">
<meta name="color-scheme" content="light dark">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<link rel="icon" href="/icon-192.png" sizes="192x192" type="image/png">
<style>{CSS}</style>
</head>
<body>
<main id="main">
<p class="c" aria-hidden="true">404</p>
<h1 id="t">{H.escape(en["t"])}</h1>
<p id="m">{H.escape(en["m"])}</p>
<nav aria-label="PolyTabletop"><ul>
<li><a id="lh" href="/">{H.escape(en["h"])}</a></li>
<li><a id="lp" href="/play/">{H.escape(en["p"])}</a></li>
<li><a id="lg" href="/jocuri/">{H.escape(en["g"])}</a></li>
</ul></nav>
<form id="sf" role="search">
<label id="ql" for="q">{H.escape(en["s"])}</label>
<input type="search" id="q" name="q" autocomplete="off">
<button type="submit" id="qb">{H.escape(en["s"])}</button>
</form>
</main>
<script>
{js}
</script>
</body>
</html>
'''

SECURITY = f'''# PolyTabletop: how to report a security problem (RFC 9116)
Contact: mailto:{CONTACT}
Expires: {SECURITY_EXPIRES}
Preferred-Languages: en, ro, fr
Canonical: {SITE}/.well-known/security.txt
'''

HUMANS = f'''/* TEAM */
Author: Alexio
Contact: {CONTACT}
Site: {SITE}/
Source: {REPO}

/* SITE */
Name: PolyTabletop
Canonical URL: {SITE}/
Repository: {REPO}
Preferred languages: en, ro, fr (the site itself is available in {len(LANGS)} languages)
Last update: {LASTMOD}
Standards: HTML5, CSS3, vanilla JavaScript, WebAssembly (Rust), no trackers, no ads, trade-free
Licence: MIT OR Apache-2.0
'''

def manifest():
    n = len([f for f in glob.glob(f'{docs}/jocuri/*.html') if not f.endswith('index.html')])
    shots = []
    for gid, label in (('chess', 'Chess in the graphical interface'), ('go', 'Go in the graphical interface')):
        p = f'media/{gid}/gui_shot1.png'
        if os.path.isfile(f'{docs}/{p}'):
            shots.append({'src': p, 'sizes': '960x600', 'type': 'image/png', 'form_factor': 'wide', 'label': label})
    m = {'id': 'polytabletop', 'name': 'PolyTabletop', 'short_name': 'PolyTabletop', 'lang': 'en', 'dir': 'auto',
         'description': f'{n} playable table games, clean-room, in Rust, in {len(LANGS)} languages. Table games without borders.',
         'start_url': './', 'scope': './', 'display': 'standalone', 'orientation': 'any', 'background_color': '#10151c', 'theme_color': '#10151c',
         'categories': ['games', 'entertainment'],
         'icons': [{'src': 'icon-192.png', 'sizes': '192x192', 'type': 'image/png'}, {'src': 'icon-512.png', 'sizes': '512x512', 'type': 'image/png'},
                   {'src': 'icon-maskable-512.png', 'sizes': '512x512', 'type': 'image/png', 'purpose': 'maskable'}, {'src': 'icon.svg', 'sizes': 'any', 'type': 'image/svg+xml'}],
         'shortcuts': [{'name': 'Play in the browser', 'short_name': 'Play', 'description': 'Open the game player', 'url': 'play/',
                        'icons': [{'src': 'icon-192.png', 'sizes': '192x192', 'type': 'image/png'}]},
                       {'name': 'All games', 'short_name': 'Games', 'description': f'Browse and search all {n} games', 'url': 'jocuri/',
                        'icons': [{'src': 'icon-192.png', 'sizes': '192x192', 'type': 'image/png'}]}]}
    if shots:
        m['screenshots'] = shots
    return json.dumps(m, ensure_ascii=False, indent=2) + '\n'

def main():
    open(f'{docs}/manifest.webmanifest', 'w', encoding='utf8', newline='\n').write(manifest())
    open(f'{docs}/404.html', 'w', encoding='utf8', newline='\n').write(page_404())
    os.makedirs(f'{docs}/.well-known', exist_ok=True)
    open(f'{docs}/.well-known/security.txt', 'w', encoding='utf8', newline='\n').write(SECURITY)
    open(f'{docs}/humans.txt', 'w', encoding='utf8', newline='\n').write(HUMANS)
    print('404.html, security.txt, humans.txt')

if __name__ == '__main__':
    main()
