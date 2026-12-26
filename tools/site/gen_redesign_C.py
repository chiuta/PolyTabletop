#!/usr/bin/env python3 -I
"""Variant C "Table" of the PolyTabletop redesign (prototype): generates docs/redesign/C/ from the existing site data.
One shared shell (app.js + room.js + game.js + engine.js + style.css, sources in tools/site/redesign_C/), one lobby page and one tiny
per-game page for EVERY game (g/<id>.html, produced from docs/data/games.json), plus 27 small string files (i18n/<lang>.json) assembled
from the existing translations (ui_i18n.py, data/i18n_x/*.tsv, docs/play/index.html) and six new keys translated here.
Deterministic (no clock, sorted iteration). Only ADDS files under docs/redesign/; it never touches the current pages.
Run from the repo root:  python3 -I tools/site/gen_redesign_C.py   (not part of gen_site.py on purpose: it is a prototype)"""
import html as H, json, os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..'))
sys.path.insert(0, here)
import ui_i18n, gen_landing, gen_csp, gen_upd
import redesign_meta as RM
from site_common import SITE

OUT = os.path.join(root, 'docs', 'redesign', 'C')
SRC = os.path.join(here, 'redesign_C')
esc = lambda s: H.escape(s, quote=True)

# six keys that do not exist in the current site strings (en first, then the 26 others)
NEWK = ['room', 'list', 'back_room', 'help_room', 'pass', 'map']
X = {
 'en': ['Room', 'List', 'Back to the room', 'Drag to look around · scroll or pinch to zoom · tap a stack', 'Pass the device to the next player, then tap to reveal their hand.', 'Map of the table'],
 'ro': ['Camera', 'Listă', 'Înapoi în cameră', 'Trage pentru a privi în jur · rotița sau ciupirea pentru zoom · atinge un teanc', 'Dă dispozitivul următorului jucător, apoi atinge pentru a-i arăta mâna.', 'Harta mesei'],
 'fr': ['Salle', 'Liste', 'Retour à la salle', 'Glisser pour regarder autour · molette ou pincement pour zoomer · toucher une pile', "Passez l'appareil au joueur suivant, puis touchez pour révéler sa main.", 'Plan de la table'],
 'it': ['Sala', 'Elenco', 'Torna alla sala', 'Trascina per guardarti intorno · rotella o pizzico per lo zoom · tocca una pila', 'Passa il dispositivo al giocatore successivo, poi tocca per mostrare la sua mano.', 'Mappa del tavolo'],
 'es': ['Sala', 'Lista', 'Volver a la sala', 'Arrastra para mirar alrededor · rueda o pellizco para el zoom · toca una pila', 'Pasa el dispositivo al siguiente jugador y toca para mostrar su mano.', 'Mapa de la mesa'],
 'pt': ['Sala', 'Lista', 'Voltar à sala', 'Arraste para olhar à volta · roda ou pinça para o zoom · toque numa pilha', 'Passe o dispositivo ao jogador seguinte e toque para mostrar a sua mão.', 'Mapa da mesa'],
 'de': ['Raum', 'Liste', 'Zurück zum Raum', 'Ziehen zum Umsehen · Mausrad oder Pinch zum Zoomen · Stapel antippen', 'Gib das Gerät an den nächsten Spieler weiter und tippe, um seine Hand zu zeigen.', 'Plan des Tisches'],
 'hu': ['Terem', 'Lista', 'Vissza a terembe', 'Húzással körülnézhetsz · görgővel vagy csippentéssel nagyíthatsz · érints meg egy kupacot', 'Add át az eszközt a következő játékosnak, majd koppints a keze felfedéséhez.', 'Az asztal térképe'],
 'sq': ['Salla', 'Lista', 'Kthehu te salla', 'Tërhiq për të parë përreth · rrotë ose kapje me gishta për zmadhim · prek një pirg', 'Jepja pajisjen lojtarit tjetër, pastaj prek për të shfaqur dorën e tij.', 'Harta e tryezës'],
 'hy': ['Սրահ', 'Ցանկ', 'Վերադառնալ սրահ', 'Քաշեք՝ շուրջը նայելու համար · անիվ կամ պինչ՝ խոշորացնելու համար · հպեք կույտին', 'Փոխանցեք սարքը հաջորդ խաղացողին, ապա հպեք՝ նրա ձեռքը բացելու համար։', 'Սեղանի քարտեզ'],
 'bg': ['Стая', 'Списък', 'Обратно към стаята', 'Влачете, за да се огледате · колелце или щипване за мащаб · докоснете купчина', 'Подайте устройството на следващия играч, после докоснете, за да покажете ръката му.', 'Карта на масата'],
 'hr': ['Soba', 'Popis', 'Natrag u sobu', 'Povuci za razgledavanje · kotačić ili štipanje za zumiranje · dodirni hrpu', 'Predaj uređaj sljedećem igraču, zatim dodirni za prikaz njegove ruke.', 'Karta stola'],
 'cs': ['Místnost', 'Seznam', 'Zpět do místnosti', 'Tažením se rozhlédněte · kolečkem nebo štípnutím přiblížíte · klepněte na hromádku', 'Předejte zařízení dalšímu hráči a klepnutím odkryjte jeho karty.', 'Mapa stolu'],
 'el': ['Δωμάτιο', 'Λίστα', 'Πίσω στο δωμάτιο', 'Σύρετε για να κοιτάξετε γύρω · τροχός ή τσίμπημα για ζουμ · πατήστε μια στοίβα', 'Δώστε τη συσκευή στον επόμενο παίκτη και πατήστε για να δείξετε το χέρι του.', 'Χάρτης του τραπεζιού'],
 'yi': ['צימער', 'ליסטע', 'צוריק צום צימער', 'שלעפּט צו קוקן אַרום · רעדל אָדער צוזאַמענקניִפּן צום זום · טשעפּט אָן אַ קופּע', 'גיט איבער דעם אַפּאַראַט צום קומענדיקן שפּילער, דערנאָך טשעפּט אָן צו ווײַזן זײַן האַנט.', 'מאַפּע פֿון טיש'],
 'ru': ['Комната', 'Список', 'Назад в комнату', 'Тяните, чтобы осмотреться · колесо или щипок для масштаба · коснитесь стопки', 'Передайте устройство следующему игроку, затем коснитесь, чтобы показать его карты.', 'Карта стола'],
 'mk': ['Соба', 'Список', 'Назад во собата', 'Повлечи за да погледнеш наоколу · тркалце или штипнување за зумирање · допри куп', 'Предајте го уредот на следниот играч, па допрете за да ги прикажете неговите карти.', 'Карта на масата'],
 'pl': ['Pokój', 'Lista', 'Wróć do pokoju', 'Przeciągnij, aby się rozejrzeć · kółko lub szczypanie, by powiększyć · dotknij stosu', 'Przekaż urządzenie następnemu graczowi, potem dotknij, aby odkryć jego karty.', 'Mapa stołu'],
 'rmy': ['Kamera', 'Lista', 'Palpale ando kamera', 'Ćhuv o angušt te dikhes pašal · te bareres: rota vaj duj angušta · pipin jek grămadă', 'Del o aparato o aver khelaresko, pale pipin te sikaves lesko vast.', 'Harta e astalesko'],
 'sr': ['Соба', 'Списак', 'Назад у собу', 'Превуците да се осмотрите · точкић или штипање за зум · додирните гомилу', 'Предајте уређај следећем играчу, па додирните да прикажете његове карте.', 'Мапа стола'],
 'sk': ['Miestnosť', 'Zoznam', 'Späť do miestnosti', 'Ťahaním sa rozhliadnite · kolieskom alebo štipnutím priblížite · ťuknite na kôpku', 'Odovzdajte zariadenie ďalšiemu hráčovi a ťuknutím odkryte jeho karty.', 'Mapa stola'],
 'tt': ['Бүлмә', 'Исемлек', 'Бүлмәгә кире', 'Әйләнә-тирәгә карау өчен сөйрәгез · зурайту өчен тәгәрмәч яки чеметү · өемгә басыгыз', 'Җайланманы киләсе уенчыга бирегез, аннары аның кулын күрсәтү өчен басыгыз.', 'Өстәл картасы'],
 'tr': ['Oda', 'Liste', 'Odaya dön', 'Etrafa bakmak için sürükleyin · yakınlaştırmak için tekerlek veya sıkıştırma · bir desteye dokunun', 'Cihazı sıradaki oyuncuya verin, sonra elini göstermek için dokunun.', 'Masa haritası'],
 'uk': ['Кімната', 'Список', 'Назад до кімнати', 'Потягніть, щоб роззирнутися · колесо або щипок для масштабу · торкніться стосу', 'Передайте пристрій наступному гравцеві, потім торкніться, щоб показати його карти.', 'Мапа столу'],
 'rue': ['Хыжа', 'Список', 'Назад до хыжы', 'Потагнуте, жебы сьте ся розглядли · колесо або щіпнутя про зоом · дотеркнуте ся стосу', 'Подайте приладь далшому гравцёві, потім дотеркнуте ся, жебы ся показали єго карты.', 'Мапа стола'],
 'eo': ['Ĉambro', 'Listo', 'Reen al la ĉambro', 'Treni por ĉirkaŭrigardi · rado aŭ pinĉo por zomi · tuŝu stakon', 'Transdonu la aparaton al la sekva ludanto, poste tuŝu por montri ĝian manon.', 'Mapo de la tablo'],
 'la': ['Cubiculum', 'Index', 'Redi ad cubiculum', 'Trahe ut circumspicias · rota vel pressio digitorum ad ampliandum · tange acervum', 'Machinam proximo lusori trade, deinde tange ut manus eius appareat.', 'Tabula mensae'],
}
SITE_KEYS = ['pg_home', 'pg_games', 'pg_prev', 'pg_next', 'pg_theme', 'pg_lang', 'pg_search', 'pg_count', 'pg_none', 'pg_skip', 'pg_bc', 'pg_cats_nav',
             'tu_eli5', 'tu_eli10', 'tu_tabs', 'tu_alt', 'tu_btn', 'tu_close', 'tu_none', 'tu_loading']
CATS = ['abstract', 'cards', 'classic', 'coop', 'deduction', 'dice', 'family', 'kids', 'minis', 'party', 'rpg', 'strategy', 'tcg', 'words']
PLAY_KEYS = ['t', 'search', 'all', 'mode', 'm0', 'm1', 'm2', 'level', 'lv0', 'lv1', 'lv2', 'lv3', 'restart', 'go', 'ph', 'rules', 'your', 'ai', 'p', 'win', 'lose', 'wp', 'draw',
             'load', 'err', 'cnt', 'show', 'cvl', 'anim', 'hc', 'kbd', 'last', 'foc', 'sel', 'sc', 'd3', 'd2', 'r3', 't3', 'k3', 'c3']

def rd(*p):
    with open(os.path.join(*p), encoding='utf8', newline='') as f:
        return f.read()

def wr(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.exists(path) and rd(path) == text:
        return
    with open(path, 'w', encoding='utf8', newline='') as f:
        f.write(text)

def strings(lang, play_html):
    """{key: text} for one language: site keys + play keys + the six new keys (flat, the client merges them over English)."""
    if lang in ui_i18n.OLD:
        i = ui_i18n.OLD.index(lang)
        site = {k: v[i] for k, v in ui_i18n._S.items()}
        play = {}
        for nm in ('const T={', 'const X={', 'const Y={'):
            play.update(gen_landing.js_dict(play_html, nm, lang))
        m = re.search(r'(?:^|\n)' + lang + r':\{t:"[^\n]*?lv:\[([^\]]*)\]', play_html)
        lv = json.loads('[' + m.group(1) + ']')
        for j, v in enumerate(lv):
            play[f'lv{j}'] = v
    else:
        x = ui_i18n.X[lang]
        site, play = x['site'], x['play']
    out = {k: site[k] for k in SITE_KEYS}
    for c in CATS:
        out['cat_' + c] = site['cat_' + c]
    out.update({k: play[k] for k in PLAY_KEYS})
    out.update(dict(zip(NEWK, X[lang])))
    return out

def page(title, desc, cat, depth, extra_body='', game=None):
    up = '../' * depth
    root_up = '../' * (depth + 2)
    img = f'{SITE}/og/{cat}.png' if cat else f'{SITE}/og.png'
    body_attr = f' data-game="{esc(game)}" data-cat="{esc(cat)}"' if game else ''
    return f'''<!DOCTYPE html>
<html lang="en" dir="ltr">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>{esc(title)}</title>
<meta name="description" content="{esc(desc)}">
<meta name="robots" content="noindex">
<meta name="theme-color" content="#1a110a">{RM.social(title, desc, img)}
<link rel="manifest" href="{root_up}manifest.webmanifest"><link rel="icon" href="{root_up}icon.svg" type="image/svg+xml">
<link rel="stylesheet" href="{up}style.css">
<script src="{root_up}ptx/ptx.js"></script>
</head>
<body{body_attr}>
{extra_body}<script type="module" src="{up}app.js"></script>
</body>
</html>
'''

def main():
    games = json.load(open(os.path.join(root, 'docs', 'data', 'games.json'), encoding='utf8'))
    play_html = rd(root, 'docs', 'play', 'index.html')
    # 1. shared code (app.js gets the language table)
    langs = [[l, ui_i18n.NATIVE[l], 'rtl' if l in ui_i18n.RTL else 'ltr'] for l in ui_i18n.LANGS]
    for f in ('engine.js', 'room.js', 'game.js', 'style.css'):
        wr(os.path.join(OUT, f), rd(SRC, f))
    wr(os.path.join(OUT, 'app.js'), rd(SRC, 'app.js').replace('__LANGS__', json.dumps(langs, ensure_ascii=False, separators=(',', ':'))))
    # 2. 27 string files
    for l in ui_i18n.LANGS:
        wr(os.path.join(OUT, 'i18n', l + '.json'), json.dumps(strings(l, play_html), ensure_ascii=False, sort_keys=True, separators=(',', ':')) + '\n')
    en = strings('en', play_html)
    # 3. lobby page: static English list (crawlers, no-JS), replaced by the app when JS runs
    by = {}
    for gid, cat, title in games:
        by.setdefault(cat, []).append((gid, title))
    lis = []
    for c in sorted(by):
        lis.append(f'<h2>{esc(en["cat_" + c])} ({len(by[c])})</h2><ul>' + ''.join(f'<li><a href="g/{esc(g)}.html">{esc(t)}</a></li>' for g, t in sorted(by[c], key=lambda x: x[1].lower())) + '</ul>')
    static = f'<div class="static"><h1>PolyTabletop · Table</h1><p>{len(games)} games. Prototype of the 3D game-room navigation; needs JavaScript for the room, the list below always works.</p>' + ''.join(lis) + '</div>\n'
    wr(os.path.join(OUT, 'index.html'), gen_csp.apply(page('PolyTabletop — Table (prototype)', f'{len(games)} table games in a lamp-lit 3D room: fly into a stack, open a box, play in 2D or 3D.', None, 0, static), 'redesign/C/index.html'))
    # 4. one page per game
    for gid, cat, title in games:
        desc = f'Play {title} in your browser: 2D and 3D, AI opponent, rules, tutorial.'
        nos = f'<noscript><p style="padding:1rem">{esc(title)}: JavaScript and WebAssembly are needed to play. <a href="../../../jocuri/{esc(gid)}.html">Rules and info</a> · <a href="../">PolyTabletop Table</a></p></noscript>\n'
        wr(os.path.join(OUT, 'g', gid + '.html'), gen_csp.apply(page(f'{title} — PolyTabletop Table', desc, cat, 1, nos, gid), f'redesign/C/g/{gid}.html'))
    hub()
    gen_upd.stamp(os.path.join(root, 'docs'))
    print(f'redesign C: {len(games)} game pages, {len(ui_i18n.LANGS)} languages')

HUB_ROW = '<li><a href="C/"><b>C · Table</b></a> — a lamp-lit 3D game room: fly into a stack, open a box, play in 2D or 3D on the same table (flat accessible list always available).</li>'
def hub():
    p = os.path.join(root, 'docs', 'redesign', 'index.html')
    if os.path.exists(p):
        t = rd(p)
        if 'href="C/"' in t:
            return
        if '</ul>' in t:
            wr(p, t.replace('</ul>', HUB_ROW + '\n</ul>', 1)); return
        return
    t = f'''<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><title>PolyTabletop — redesign prototypes</title><meta name="description" content="Live prototypes of the whole-site redesign; each variant runs the real engine inline on every game page."><meta name="robots" content="noindex">{RM.social('PolyTabletop — redesign prototypes', 'Live prototypes of the whole-site redesign; each variant runs the real engine inline on every game page.', RM.og_for(None))}<style>body{{font:16px/1.5 system-ui,sans-serif;max-width:48rem;margin:2rem auto;padding:0 1rem;background:#14161c;color:#e2e6ee}}a{{color:#7dcdff}}li{{margin:.6rem 0}}</style></head>
<body><h1>PolyTabletop redesign prototypes</h1><p>Live prototypes of the whole-site redesign; each variant runs the real engine inline on every game page. See <a href="README.md">README.md</a>.</p>
<ul>
{HUB_ROW}
</ul></body></html>
'''
    wr(p, gen_csp.apply(t, 'redesign/index.html'))

if __name__ == '__main__':
    main()
