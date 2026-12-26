#!/usr/bin/env python3 -I
"""Redesign prototype B "Palette" (search-first, gesture-driven): generates docs/redesign/B/ deterministically.

Source assets (hand-written, once): tools/site/redesign_B/{b.css,js/*.js}. Everything else is DATA-DRIVEN from the existing generators' inputs:
  docs/data/games.json + docs/data/rank.json  -> docs/redesign/B/data.json (catalogue, categories, origins, feed order)
  docs/i18n/<l>.js, tools/site/gen_landing + ui_i18n, docs/play/index.html (en), docs/play/tutorials.json -> docs/redesign/B/i18n/<l>.json (27 languages)
  one shared shell (js/app.js) + one tiny per-game page template -> docs/redesign/B/index.html and docs/redesign/B/g/<id>.html (all games)
No per-game hand work. Run standalone (python3 -I tools/site/gen_redesign_B.py); it does not touch any existing generated page.
The CSP meta of every page is produced by gen_csp.apply (same policy as the rest of the site; wasm-unsafe-eval for redesign/ and play/)."""
import html as H, json, os, re, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
sys.path.insert(0, HERE)
import ui_i18n, gen_landing, gen_csp, gen_upd
import redesign_meta as RM
DOCS = os.path.join(ROOT, 'docs')
OUT = os.path.join(DOCS, 'redesign', 'B')
SRC = os.path.join(HERE, 'redesign_B')
SITE = 'https://polytabletop.chiuta.ro'
LANGS = ui_i18n.LANGS
CATS = ['abstract', 'classic', 'strategy', 'cards', 'dice', 'family', 'party', 'coop', 'kids', 'minis', 'tcg', 'rpg', 'deduction', 'words']
OLD8 = ui_i18n.OLD

# strings that exist only in this redesign (short; machine-translated like the rest of the site, not reviewed by native speakers)
NEWK = ['random', 'recent', 'back', 'swipe', 'hold', 'keys']
NEW = {
 'en': ['Random game', 'Recently played', 'Back', 'Swipe up for the next game', 'Hold for quick rules', 'Keyboard shortcuts'],
 'ro': ['Joc aleatoriu', 'Jucate recent', 'Înapoi', 'Trage în sus pentru jocul următor', 'Ține apăsat pentru reguli rapide', 'Scurtături de tastatură'],
 'fr': ['Jeu au hasard', 'Joués récemment', 'Retour', 'Balayez vers le haut pour le jeu suivant', 'Appui long pour les règles rapides', 'Raccourcis clavier'],
 'it': ['Gioco a caso', 'Giocati di recente', 'Indietro', 'Scorri in su per il gioco successivo', 'Tieni premuto per le regole rapide', 'Scorciatoie da tastiera'],
 'es': ['Juego al azar', 'Jugados recientemente', 'Atrás', 'Desliza hacia arriba para el siguiente juego', 'Mantén pulsado para ver reglas rápidas', 'Atajos de teclado'],
 'pt': ['Jogo aleatório', 'Jogados recentemente', 'Voltar', 'Deslize para cima para o próximo jogo', 'Mantenha premido para regras rápidas', 'Atalhos de teclado'],
 'de': ['Zufälliges Spiel', 'Zuletzt gespielt', 'Zurück', 'Nach oben wischen für das nächste Spiel', 'Gedrückt halten für Kurzregeln', 'Tastenkürzel'],
 'hu': ['Véletlen játék', 'Legutóbb játszott', 'Vissza', 'Húzd felfelé a következő játékhoz', 'Tartsd nyomva a gyors szabályokért', 'Billentyűparancsok'],
 'sq': ['Lojë e rastësishme', 'Luajtur së fundmi', 'Mbrapa', 'Rrëshqit lart për lojën tjetër', 'Mbaj shtypur për rregulla të shpejta', 'Shkurtore tastiere'],
 'hy': ['Պատահական խաղ', 'Վերջերս խաղացած', 'Հետ', 'Սահեցրեք վերև՝ հաջորդ խաղի համար', 'Պահեք՝ արագ կանոնների համար', 'Ստեղնաշարի դյուրանցումներ'],
 'bg': ['Случайна игра', 'Скоро играни', 'Назад', 'Плъзнете нагоре за следващата игра', 'Задръжте за бързи правила', 'Клавишни комбинации'],
 'hr': ['Nasumična igra', 'Nedavno igrano', 'Natrag', 'Povucite prema gore za sljedeću igru', 'Držite za brza pravila', 'Tipkovnički prečaci'],
 'cs': ['Náhodná hra', 'Nedávno hrané', 'Zpět', 'Přejeďte nahoru pro další hru', 'Podržte pro rychlá pravidla', 'Klávesové zkratky'],
 'el': ['Τυχαίο παιχνίδι', 'Παίχτηκαν πρόσφατα', 'Πίσω', 'Σύρετε προς τα πάνω για το επόμενο παιχνίδι', 'Πατήστε παρατεταμένα για γρήγορους κανόνες', 'Συντομεύσεις πληκτρολογίου'],
 'yi': ['צופֿעליק שפּיל', 'לעצטנס געשפּילט', 'צוריק', 'שלעפּט אַרויף פֿאַרן קומענדיקן שפּיל', 'האַלט געדריקט פֿאַר שנעלע כּללים', 'קלאַװיאַטור־שנעלװעגן'],
 'ru': ['Случайная игра', 'Недавно сыгранные', 'Назад', 'Проведите вверх для следующей игры', 'Удерживайте для кратких правил', 'Горячие клавиши'],
 'mk': ['Случајна игра', 'Неодамна играни', 'Назад', 'Повлечете нагоре за следната игра', 'Задржете за брзи правила', 'Кратенки на тастатурата'],
 'pl': ['Losowa gra', 'Ostatnio grane', 'Wstecz', 'Przesuń w górę, by zobaczyć następną grę', 'Przytrzymaj, by zobaczyć krótkie zasady', 'Skróty klawiszowe'],
 'rmy': ['Khelipen sar avel', 'Nevone kheldo', 'Palpale', 'Tran opre: aver khelipen', 'Ţin: lokho rindo', 'Tastatura: lokho drom'],
 'sr': ['Насумична игра', 'Недавно играно', 'Назад', 'Превуците нагоре за следећу игру', 'Држите за брза правила', 'Пречице на тастатури'],
 'sk': ['Náhodná hra', 'Nedávno hrané', 'Späť', 'Potiahnite nahor pre ďalšiu hru', 'Podržte pre rýchle pravidlá', 'Klávesové skratky'],
 'tt': ['Очраклы уен', 'Күптән түгел уйналган', 'Кире', 'Киләсе уен өчен өскә шудырыгыз', 'Тиз кагыйдәләр өчен басып торыгыз', 'Клавиатура кыска юллары'],
 'tr': ['Rastgele oyun', 'Son oynananlar', 'Geri', 'Sonraki oyun için yukarı kaydırın', 'Hızlı kurallar için basılı tutun', 'Klavye kısayolları'],
 'uk': ['Випадкова гра', 'Нещодавно зіграні', 'Назад', 'Проведіть угору для наступної гри', 'Утримуйте для коротких правил', 'Гарячі клавіші'],
 'rue': ['Припадкова гра', 'Недавно грані', 'Назад', 'Посуньте нагору про далшу гру', 'Придержте про скоры правила', 'Клавішовы скраткы'],
 'eo': ['Hazarda ludo', 'Lastatempe ludita', 'Reen', 'Ŝovu supren por la sekva ludo', 'Tenu premita por rapidaj reguloj', 'Klavaraj ŝparvojoj'],
 'la': ['Ludus fortuitus', 'Nuper lusi', 'Retro', 'Trahe sursum ad ludum proximum', 'Tene ad regulas breves', 'Compendia tabellae'],
}
PLAY_KEYS = ['search', 'all', 'mode', 'm0', 'm1', 'm2', 'level', 'lv0', 'lv1', 'lv2', 'lv3', 'restart', 'go', 'ph', 'rules', 'your', 'ai', 'p', 'win', 'lose', 'wp', 'draw', 'load', 'err', 'cnt', 'show', 'cvl', 'anim', 'hc', 'kbd', 'last', 'sel', 'sc', 'd3', 'd2', 'r3', 't3', 'k3', 'c3', 'txt']
LAND_KEYS = ['lang_label', 'theme', 'tagline', 'count', 'none'] + ['cat_' + c for c in CATS if c not in ('rpg', 'kids')]
TUT = {'btn': 'tbtn', 'close': 'close', 'eli5': 'eli5', 'eli10': 'eli10', 'tabs': 'ttabs', 'alt': 'talt', 'loading': 'tload', 'none': 'tnone'}

def inline_play(l):
    """The 8 languages whose play-page strings are inline in docs/play/index.html (blocks T, X, Y; levels as lv:[...])."""
    src = open(f'{DOCS}/play/index.html', encoding='utf8').read()
    d = {}
    for blk in ('const T={', 'const X={', 'const Y={'):
        d.update(gen_landing.js_dict(src, blk, l))
    m = re.search(r'\n' + l + r':\{t:.*?lv:\[([^\]]*)\]', src, re.S)
    for i, v in enumerate(re.findall(r'"((?:[^"\\]|\\.)*)"', m.group(1))):
        d['lv%d' % i] = json.loads('"' + v + '"')
    return d

def strings():
    land = gen_landing.land_texts(1200)
    tut = json.load(open(f'{DOCS}/play/tutorials.json', encoding='utf8'))['ui']
    out = {}
    for l in LANGS:
        if l in OLD8:
            play, ld, site = inline_play(l), land[l], ui_i18n.UI[l]
        else:
            play, ld, site = ui_i18n.X[l]['play'], land[l], ui_i18n.X[l]['site']
        d = {k: play[k] for k in PLAY_KEYS if k in play}
        d.update({k: ld[k] for k in LAND_KEYS if k in ld})
        d['cat_rpg'] = site['cat_rpg']; d['cat_kids'] = site['cat_kids']
        for a, b in TUT.items():
            if a in tut.get(l, {}):
                d[b] = tut[l][a]
        d['count'] = d.get('count', '').replace('1200', '{t}')
        for k, v in zip(NEWK, NEW[l]):
            d[k] = v
        out[l] = d
    # English is the runtime fallback: every key of every language must exist in en
    miss = [k for l in out for k in out[l] if k not in out['en']]
    assert not miss, miss[:5]
    return out

def catalogue():
    games = json.load(open(f'{DOCS}/data/games.json', encoding='utf8'))
    rank = json.load(open(f'{DOCS}/data/rank.json', encoding='utf8'))
    org, rk = {}, {}
    for lst in ['world', 'europe', 'africa', 'asia', 'namerica', 'samerica', 'oceania', 'other', 'romania'] + ['c-' + c for c in CATS if 'c-' + c in rank['R']]:
        for row in rank['R'].get(lst, []):
            gid = row[5]
            org.setdefault(gid, row[3])
            if lst == 'world':
                rk[gid] = row[0]
    O = rank['O']
    origins, oidx = [], {}
    def oi(name):
        if name not in O:
            return -1
        if name not in oidx:
            oidx[name] = len(origins); origins.append(O[name])
        return oidx[name]
    byc = {c: [] for c in CATS}
    for gid, cat, en in games:
        byc[cat].append((gid, cat, en))
    ranked = sorted((g for g in games if g[0] in rk), key=lambda g: rk[g[0]])
    seen = {g[0] for g in ranked}
    rest, i = [], 0
    while any(byc[c] for c in CATS):                 # round-robin over the categories: neighbouring cards differ in colour
        for c in CATS:
            if byc[c]:
                g = byc[c].pop(0)
                if g[0] not in seen:
                    rest.append(g)
    order = ranked + rest
    assert len(order) == len(games) == 1200
    return {'c': CATS, 'o': None, 'g': [[g[0], CATS.index(g[1]), g[2], oi(org[g[0]]) if g[0] in org else -1, rk.get(g[0], 0)] for g in order]}, origins, order

PAGE = ('<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">'
        '<title>{title}</title><meta name="description" content="{desc}"><meta name="robots" content="noindex,follow"><meta name="theme-color" content="#0d0e1b">'
        '<link rel="manifest" href="{root}manifest.webmanifest"><link rel="icon" href="{root}icon.svg" type="image/svg+xml"><link rel="apple-touch-icon" href="{root}icon-192.png">'
        '<link rel="stylesheet" href="{rel}b.css"><script src="{root}ptx/ptx.js"></script><link rel="canonical" href="{canon}">{social}'
        '</head><body data-page="{page}"{g}{cat}><noscript><p style="padding:1rem;color:#fff;font:16px system-ui">PolyTabletop needs JavaScript and WebAssembly. <a href="{static}" style="color:#ffd166">{label}</a></p></noscript>'
        '<script type="module" src="{rel}js/app.js"></script></body></html>\n')

def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', encoding='utf8', newline='') as f:
        f.write(text)

def main():
    # clean generated parts (never the folder README/preview images)
    for sub in ('g', 'js', 'i18n'):
        shutil.rmtree(os.path.join(OUT, sub), ignore_errors=True)
    for f in ('b.css', 'data.json', 'index.html'):
        if os.path.exists(os.path.join(OUT, f)):
            os.remove(os.path.join(OUT, f))
    # 1. static assets
    os.makedirs(OUT, exist_ok=True)
    shutil.copy(f'{SRC}/b.css', f'{OUT}/b.css')
    os.makedirs(f'{OUT}/js', exist_ok=True)
    for f in sorted(os.listdir(f'{SRC}/js')):
        shutil.copy(f'{SRC}/js/{f}', f'{OUT}/js/{f}')
    # 2. data + i18n
    cat, origins, order = catalogue()
    cat['o'] = origins
    cat['l'] = LANGS
    cat['n'] = {l: ui_i18n.NATIVE[l] for l in LANGS}
    write(f'{OUT}/data.json', json.dumps(cat, ensure_ascii=False, separators=(',', ':')))
    S = strings()
    for l in LANGS:
        write(f'{OUT}/i18n/{l}.json', json.dumps(S[l], ensure_ascii=False, separators=(',', ':'), sort_keys=True))
    # 3. pages: one lobby + one per game, from the same template
    def page(rel, root, title, canon, og, pg, gid='', c='', static='', label='', desc=''):
        t = PAGE.format(title=H.escape(title), desc=H.escape(desc, quote=True), social=RM.social(title, desc, og), root=root, rel=rel, canon=canon, og=og, page=pg, g=f' data-g="{gid}"' if gid else '', cat=f' data-cat="{c}"' if c else '', static=static, label=H.escape(label))
        return gen_csp.apply(t, 'redesign/B/' + ('g/x.html' if gid else 'index.html'))
    write(f'{OUT}/index.html', page('', '../../', 'PolyTabletop — 1200 table games, search-first', SITE + '/', SITE + '/og.png', 'home', static='../../',
                              desc='1200 table games that run in your browser, in 2D and 3D, in 27 languages. Redesign prototype, variant B: search-first.'))
    for gid, c, en in order:
        write(f'{OUT}/g/{gid}.html', page('../', '../../../', f'{en} · PolyTabletop', f'{SITE}/jocuri/{gid}.html', f'{SITE}/og/{c}.png', 'game', gid, c, f'../../../jocuri/{gid}.html', en,
                                   desc=f'Play {en} in your browser: 2D and 3D, against the AI or a friend, 27 languages. Redesign prototype, variant B.'))
    gen_upd.stamp(DOCS)
    print('redesign B: %d pages, %d languages' % (len(order) + 1, len(LANGS)))

if __name__ == '__main__':
    main()
