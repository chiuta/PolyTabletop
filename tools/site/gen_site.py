#!/usr/bin/env python3 -I
"""Rulează în ordine generatoarele site-ului: gen_games.py (index.html), gen_pages.py (jocuri/*, sitemap, robots, sw.js), gen_embed.py (jocuri/embed/*: playerul inline al paginilor de joc), gen_ptx.py (ptx/*: butoanele de partajare / accesibilitate / zoom automat, comune tuturor paginilor), gen_landing.py (docs/<cod>/index.html, 27 limbi), gen_extras.py (404.html, security.txt, humans.txt), gen_csp.py (meta CSP cu hash-urile scripturilor inline), gen_upd.py (cheia de build din sw.js, peste tot ce s-a publicat, ULTIMUL).
capture.py (capturile, alt agent) se rulează ÎNAINTE. Extragerea topurilor (extract_rankings.py, cere openpyxl) e separată."""
import subprocess, sys, os
here = os.path.dirname(os.path.abspath(__file__))
for s in ('gen_games.py', 'gen_pages.py', 'gen_embed.py', 'gen_ptx.py', 'gen_landing.py', 'gen_extras.py', 'gen_csp.py', 'gen_upd.py'):
    extra = sys.argv[1:] if s in ('gen_pages.py', 'gen_upd.py') else []
    subprocess.run([sys.executable, '-I', os.path.join(here, s)] + extra, check=True)
