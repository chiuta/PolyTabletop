#!/usr/bin/env python3 -I
"""Generează README.<cod>.md (19 limbi adăugate) și actualizează prima linie (lista de limbi) din README.md și README.<cod>.md ale celor 8 limbi de bază.
Textele: tools/site/data/readme_x.tsv; numerele (jocuri, versiune, dată, categorii) se citesc din README.md.
Rulare din rădăcina depozitului: python3 -I tools/site/gen_readmes.py"""
import os, re, sys
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
sys.path.insert(0, f'{root}/tools/site')
import ui_i18n
LANGS, NEW, OLD = ui_i18n.LANGS, ui_i18n.NEW, ui_i18n.OLD
# rândurile tabelului din README.md (engleză) -> cheia categoriei din gui_x.tsv
CATKEY = {'Abstract': 'cat.Abstract', 'Classic': 'cat.Clasic', 'Family': 'cat.Familie', 'Strategy': 'cat.Strategie', 'Party': 'cat.Party',
          'Cooperative': 'cat.Cooperativ', 'Cards': 'cat.Cărți', 'Role-playing': 'cat.Rol (RPG)', 'Miniatures': 'cat.Miniaturi',
          'Collectible cards': 'cat.TCG', 'Children': 'cat.Copii', 'Dice': 'cat.Zaruri'}

def fname(l):
    return 'README.md' if l == 'en' else f'README.{l}.md'

def lang_line(cur):
    return ' · '.join(f'**{ui_i18n.NATIVE[l]}**' if l == cur else f'[{ui_i18n.NATIVE[l]}]({fname(l)})' for l in LANGS)

def read_tsv(path, nfields):
    d = {}
    for line in open(path, encoding='utf8'):
        if line.startswith('#') or not line.strip():
            continue
        p = line.rstrip('\n').split('\t', nfields - 1)
        d.setdefault(p[0], {})[p[1]] = p[2]
    return d

def facts():
    t = open(f'{root}/README.md', encoding='utf8').read()
    n = re.search(r'(\d+) playable games', t).group(1)
    m = re.search(r'Version: ([\w.\-]+) · Last updated: ([\d-]+)', t)
    rows = [(a.strip(), b.strip()) for a, b in re.findall(r'^\| ([^|]+) \| (\d+) \|', t, re.M) if a.strip() in CATKEY]
    total = re.search(r'\| \*\*Total\*\* \| \*\*(\d+)\*\*', t).group(1)
    assert m and len(rows) == 12, (m, rows)
    return n, m.group(1), m.group(2), rows, total

def build(l, tx, cats, f):
    n, ver, date, rows, total = f
    s = lambda k: tx[k].replace('{n}', n)
    table = '\n'.join(f'| {cats[CATKEY[c]][l]} | {v} |' for c, v in rows)
    codes = ', '.join(LANGS)
    names = ', '.join(ui_i18n.NATIVE[x] for x in LANGS)
    body = f'''# **PolyTabletop**

{tx['ver']}: {ver} · {tx['upd']}: {date}

## {tx['what_h']}

{s('what_p')}

## {tx['use_h']}

- {tx['use_build']}
- {tx['use_lang'].replace('{codes}', codes)}
- {tx['use_gui']}
- {tx['use_upd']}

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang {l} play go --you two
```

## {tx['games_h']}

{s('games_p')}

| {tx['cat_h']} | {tx['col_games']} |
|---|---|
{table}
| **{tx['total']}** | **{total}** |

## {tx['lang_h']}

{tx['lang_p'].replace('{names}', names)}

## {tx['clean_h']}

{tx['clean_p']}

## {tx['lic_h']}

{tx['lic_p']}

## {tx['cred_h']}

{tx['cred_p']}

{tx['full']}
'''
    if l in ui_i18n.RTL:
        body = '<div dir="rtl">\n\n' + body + '\n</div>\n'
    return lang_line(l) + '\n\n' + body

def main():
    f = facts()
    X = read_tsv(f'{root}/tools/site/data/readme_x.tsv', 3)
    gx = read_tsv(f'{root}/polytabletop-gui/data/gui_x.tsv', 3)   # key -> lang -> text
    cats = {k: v for k, v in gx.items() if k.startswith('cat.')}
    for l in NEW:
        assert set(X[l]) == set(X['sq']), l
        open(f'{root}/{fname(l)}', 'w', encoding='utf8', newline='\n').write(build(l, X[l], cats, f))
    for l in OLD:   # lista de limbi în prima linie
        p = f'{root}/{fname(l)}'
        t = open(p, encoding='utf8').read().split('\n')
        assert t[0].startswith(('[English]', '**English**')), p
        t[0] = lang_line(l)
        open(p, 'w', encoding='utf8', newline='\n').write('\n'.join(t))
    print('README-uri', len(NEW), 'noi;', len(OLD), 'actualizate; jocuri', f[0])

if __name__ == '__main__':
    main()
