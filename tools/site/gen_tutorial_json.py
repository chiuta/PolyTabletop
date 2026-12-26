#!/usr/bin/env python3 -I
"""Generează datele tutorialelor pentru player-ul wasm (docs/play/):
  tutorials.json   {"ui": {lang: {btn, close, none, eli5, eli10, tabs, alt, loading}}, "n": {id: [pași_eli5, pași_eli10]}}
  tut_<lang>.json  {id: {"eli5": [[snap, text], ...], "eli10": [...]}}   pentru fiecare din cele 8 limbi de bază (celelalte 19 doar dacă au pași traduși)
tut_en și tut_ro sunt complete; celelalte limbi conțin doar jocurile cu cel puțin un pas tradus (tools/data/tutorial/tr_<lang>.tsv),
iar textul "" înseamnă „folosește engleza” (player-ul încarcă mereu și tut_en.json). Imaginile sunt ../jocuri/img/<id>/s<snap>.svg.
Rulare din rădăcina depozitului: python3 -I tools/site/gen_tutorial_json.py"""
import os, sys, json
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
sys.path.insert(0, f'{root}/tools/site')
import ui_i18n, tutorial_data, gen_upd
LANGS = ui_i18n.LANGS
out = f'{root}/docs/play'
steps, tr = tutorial_data.load(root)
dump = lambda o: json.dumps(o, ensure_ascii=False, separators=(',', ':'))
ui = {l: {k[3:]: ui_i18n.UI[l][k] for k in ('tu_btn', 'tu_close', 'tu_none', 'tu_eli5', 'tu_eli10', 'tu_tabs', 'tu_alt', 'tu_loading')} for l in LANGS}
n = {gid: [len(lv.get('eli5', [])), len(lv.get('eli10', []))] for gid, lv in steps.items()}
open(f'{out}/tutorials.json', 'w', encoding='utf8').write(dump({'ui': ui, 'n': n}))
tot = 0
for lg in LANGS:
    d = {}
    for gid, lv in steps.items():
        e, any_tr = {}, lg in ('en', 'ro')
        for level in tutorial_data.LEVELS:
            rows = []
            for st, snap, tx in lv.get(level, []):
                t = tutorial_data.text(gid, level, st, tx, tr, lg)
                if lg not in ('en', 'ro'):
                    if t == tx['en']: t = ''
                    else: any_tr = True
                rows.append([snap, t])
            if rows: e[level] = rows
        if e and any_tr: d[gid] = e
    if not d and lg not in ui_i18n.OLD:   # limbi fără pași traduși: nu se emite fișier (player-ul folosește engleza)
        if os.path.exists(f'{out}/tut_{lg}.json'): os.remove(f'{out}/tut_{lg}.json')
        continue
    s = dump(d)
    open(f'{out}/tut_{lg}.json', 'w', encoding='utf8').write(s)
    tot += len(s.encode('utf8'))
    print(lg, len(d), 'jocuri', len(s.encode('utf8')), 'B')
print('total tut_*.json', tot, 'B; tutorials.json', os.path.getsize(f'{out}/tutorials.json'), 'B')
gen_upd.stamp(f'{root}/docs')
