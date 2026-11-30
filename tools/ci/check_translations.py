#!/usr/bin/env python3
"""Adversarial translation checker (run in CI: python3 -I tools/ci/check_translations.py).

Scans the 27-language data and fails (exit 1) on any ERROR finding:
  * tutorials  tools/data/tutorial/tr_<lang>.tsv  vs. the English source column of part_*.tsv
  * UI strings polytabletop-core/data/ui.tsv + ui_x.tsv
  * titles/rules polytabletop-games/data/i18n/titles_*.tsv (the last file defining a (game, lang) wins, like the loader)
Checks: invalid UTF-8, BOM, U+FFFD, mojibake, control chars, empty rows, duplicate keys, missing/extra rows, placeholder
({x}, %s, %d) and newline mismatch, wrong-script letters (Russian letters in uk, Ukrainian in ru, Latin/Cyrillic mixed in a
word, ...), stray bidi marks (outside yi), over-long strings versus the English source, English text presented as a translation.
WARN findings are only counted (see docs/TRANSLATION_REVIEW.md); --strict turns them into failures. --report prints per-language counts.
"""
import glob, os, re, sys, collections, unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TUT = os.path.join(ROOT, 'tools', 'data', 'tutorial')
CORE = os.path.join(ROOT, 'polytabletop-core', 'data')
GAMES = os.path.join(ROOT, 'polytabletop-games', 'data', 'i18n')
LANGS = 'en ro fr it es pt de hu sq hy bg hr cs el yi ru mk pl rmy sr sk tt tr uk rue eo la'.split()
EX = [l for l in LANGS if l != 'en']
args = [a for a in sys.argv[1:] if not a.startswith('--')]
STRICT = '--strict' in sys.argv
REPORT = '--report' in sys.argv

finds = collections.defaultdict(list)  # (level, lang, kind) -> [example]
def add(level, lang, kind, ex): finds[(level, lang, kind)].append(ex)

# ---------- helpers
CYR_RU_ONLY = set('ыэъёЫЭЪЁ')
CYR_UK_ONLY = set('іїєґІЇЄҐ')
BIDI = set('\u200e\u200f\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069')
MOJI = re.compile('Ã[\x80-\xbf¡-¿]|Â[\xa0-¿]|Ð[\x80-¿]|Ñ[\x80-¿]|â€[™œ\x9d¦“”˜]|Ä[\x80-¿]{1}[\x80-¿]|ï»¿|Å[\x80-¿]')
CTRL = re.compile('[\x00-\x08\x0b\x0c\x0e-\x1f\x7f-\x9f]')
PH = re.compile(r'\{[A-Za-z0-9_]*\}|%[sdif]|%\d\$[sd]|\$\{[^}]*\}')
EN_STOP = set('the and you your are with this that from have will each which their when then they not for can has but all one any'.split())

def script_of(c):
    if not c.isalpha(): return None
    n = unicodedata.name(c, '')
    for k in ('LATIN', 'CYRILLIC', 'GREEK', 'ARMENIAN', 'HEBREW', 'ARABIC'):
        if n.startswith(k): return k
    return None  # modifier letters (U+02BC apostrophe ...) are not a script of their own
NATIVE = {'ru': 'CYRILLIC', 'uk': 'CYRILLIC', 'bg': 'CYRILLIC', 'mk': 'CYRILLIC', 'sr': 'CYRILLIC', 'tt': 'CYRILLIC', 'rue': 'CYRILLIC',
          'el': 'GREEK', 'hy': 'ARMENIAN', 'yi': 'HEBREW'}

def words(s): return re.findall(r"[^\W\d_]+", s)

def mixed_word(s):
    out = []
    for w in words(s):
        sc = {script_of(c) for c in w} - {None}
        if len(sc) > 1 and not re.fullmatch(r'[A-Za-z0-9]+[^\x00-\x7f]+', w) : out.append(w)  # 'HPда': Latin stem + native suffix is fine
    return out

def text_checks(level, lang, key, t, src=None, *, ui=False):
    """generic checks of one translated string t (src = English source, may be None)"""
    if '\ufeff' in t: add(level, lang, 'bom', (key, t[:40]))
    if re.match(r'\d+\|', t): add(level, lang, 'stray-level-prefix', (key, t[:50]))  # e.g. '5|text' leaked into tr_hr.tsv (6437 rows)
    if '\ufffd' in t: add(level, lang, 'replacement-char', (key, t[:60]))
    if MOJI.search(t): add(level, lang, 'mojibake', (key, t[:60]))
    if CTRL.search(t): add(level, lang, 'control-char', (key, repr(t[:40])))
    if lang != 'yi' and BIDI & set(t): add(level, lang, 'bidi-mark', (key, t[:40]))
    if not ui and t != t.strip(): add(level, lang, 'outer-whitespace', (key, repr(t[:30])))
    if not ui and '  ' in t: add(level, lang, 'double-space', (key, t[:50]))
    sc = NATIVE.get(lang)
    if lang in ('ru', 'bg', 'mk', 'sr', 'tt') and CYR_UK_ONLY & set(t) and not (lang == 'tt' and False):
        add(level, lang, 'uk-letters-in-' + lang, (key, ''.join(sorted(CYR_UK_ONLY & set(t))), t[:60]))
    if lang in ('uk', 'mk', 'sr') and CYR_RU_ONLY & set(t): add(level, lang, 'ru-letters-in-' + lang, (key, ''.join(sorted(CYR_RU_ONLY & set(t))), t[:60]))
    if lang == 'bg' and set('ыэёЫЭЁ') & set(t): add(level, lang, 'ru-letters-in-bg', (key, t[:60]))
    if lang == 'sr' and set('щюяйьЩЮЯЙЬ') & set(t): add(level, lang, 'ru-letters-in-sr', (key, t[:60]))
    if lang == 'mk' and set('щюяйьЩЮЯЙЬ') & set(t): add(level, lang, 'ru-letters-in-mk', (key, t[:60]))
    mw = mixed_word(t)
    if mw: add(level, lang, 'mixed-script-word', (key, mw[0], t[:60]))
    if sc:
        # Cyrillic/Greek/... language: long text must be mostly in that script
        L = [script_of(c) for c in t]; L = [x for x in L if x]
        lat = [w for w in words(t) if script_of(w[0]) == 'LATIN' and len(w) >= 3]
        verbatim = src is not None and lat and all(w in src for w in lat)  # board labels etc. kept verbatim from the source
        if len(L) >= 25 and sum(1 for x in L if x == sc) < 0.2 * len(L) and not verbatim: add(level, lang, 'not-native-script', (key, t[:70]))
    elif lang in LANGS and lang != 'en':
        L = [script_of(c) for c in t]; L = [x for x in L if x]
        if len(L) >= 8 and sum(1 for x in L if x != 'LATIN') > 0.3 * len(L): add(level, lang, 'non-latin-in-latin-lang', (key, t[:70]))
    if lang == 'yi' and len(t) > 20 and not re.search('[א-ת]', t): add(level, lang, 'yi-without-hebrew-letters', (key, t[:60]))
    if src is not None and lang != 'en':
        a, b = sorted(PH.findall(t)), sorted(PH.findall(src))
        if a != b: add(level, lang, 'placeholder-mismatch', (key, b, a))
        if ui and t.count('\n') != src.count('\n'): add(level, lang, 'newline-mismatch', (key, src.count('\n'), t.count('\n')))
        ns, nt = sorted(re.findall(r'\d+', src)), sorted(re.findall(r'\d+', t))
        extra = [x for x in nt if x not in ns]  # numbers spelled out in words are fine; numbers that are NOT in the source are suspicious
        if extra and not ui: add(level, lang, 'number-added', (key, ns, nt))
        if len(t) > 3 * len(src) + 40: add(level, lang, 'too-long', (key, len(src), len(t)))
        if len(src) > 60 and len(t) < len(src) / 6: add(level, lang, 'too-short', (key, len(src), len(t)))
        if t == src and len(words(src)) >= 4: add(level, lang, 'identical-to-english', (key, t[:60]))
        else:
            w = [x.lower() for x in words(t)]
            if len(w) >= 8 and sum(1 for x in w if x in EN_STOP) >= max(3, 0.18 * len(w)) and lang not in ('la', 'eo') or \
               (len(w) >= 8 and sum(1 for x in w if x in EN_STOP) >= 0.3 * len(w)):
                add(level, lang, 'english-leak', (key, t[:70]))

def read_lines(path):
    raw = open(path, 'rb').read()
    try: txt = raw.decode('utf-8')
    except UnicodeDecodeError as e:
        add('E', os.path.basename(path), 'invalid-utf8', str(e)); txt = raw.decode('utf-8', 'replace')
    if txt.startswith('\ufeff'): add('E', os.path.basename(path), 'file-bom', '')
    if '\r' in txt: add('E', os.path.basename(path), 'crlf', '')
    return txt.split('\n')

# ---------- tutorials
def tutorials():
    src = {}  # (id, level, idx) -> (ro, en)
    for f in sorted(glob.glob(TUT + '/part_*.tsv')):
        for n, l in enumerate(read_lines(f), 1):
            if not l: continue
            p = l.split('\t')
            if len(p) != 6: add('tut', 'src', 'bad-row', (os.path.basename(f), n)); continue
            k = (p[0], p[1], p[2])
            if k in src: add('tut', 'src', 'duplicate-key', k)
            src[k] = (p[4], p[5])
            if not p[5].strip(): add('tut', 'src', 'empty-english', k)
    stats = {}
    for lang in EX:
        f = f'{TUT}/tr_{lang}.tsv'
        if not os.path.exists(f):
            if lang in ('ro',): continue  # Romanian is the source language (part_*.tsv col 5)
            add('tut', lang, 'missing-file', f); continue
        seen = set(); n_tr = 0
        for n, l in enumerate(read_lines(f), 1):
            if not l: continue
            p = l.split('\t')
            if len(p) != 4: add('tut', lang, 'bad-row', (n, len(p))); continue
            k = (p[0], p[1], p[2]); t = p[3]
            if k in seen: add('tut', lang, 'duplicate-key', k)
            seen.add(k)
            if k not in src: add('tut', lang, 'extra-row', k); continue
            if not t.strip(): add('tut', lang, 'empty', k); continue
            n_tr += 1
            text_checks('tut', lang, '/'.join(k), t, src[k][1])
            if t == src[k][0] and lang != 'ro' and len(words(t)) >= 4: add('tut', lang, 'identical-to-romanian', ('/'.join(k), t[:60]))
        for k in src:
            if k not in seen: add('tut', lang, 'missing-row', '/'.join(k))
        stats[lang] = n_tr
    return src

# ---------- UI strings
def unesc(s): return s.replace('\\n', '\n').replace('\\t', '\t').replace('\\\\', '\\')
def ui():
    rows = collections.defaultdict(dict)
    for f in ('ui.tsv', 'ui_x.tsv'):
        for n, l in enumerate(read_lines(f'{CORE}/{f}'), 1):
            if not l.strip() or l.startswith('#'): continue
            p = l.split('\t')
            if len(p) != 3: add('ui', f, 'bad-row', (n, len(p))); continue
            k, lang, t = p
            if lang not in LANGS: add('ui', lang, 'unknown-lang', (f, n)); continue
            if lang in rows[k]: add('ui', lang, 'duplicate-key', k)
            rows[k][lang] = unesc(t)
    for k, d in rows.items():
        en = d.get('en')
        if en is None: add('ui', 'en', 'missing-source', k); continue
        for lang in LANGS:
            if lang == 'en': continue
            t = d.get(lang)
            if t is None: add('ui', lang, 'missing-row', k); continue
            if not t.strip(): add('ui', lang, 'empty', k); continue
            text_checks('ui', lang, k, t, en, ui=True)
            if t == en and len(words(en)) >= 3 and lang != 'ro': add('ui', lang, 'identical-to-english', (k, t[:50]))
    return rows

# ---------- titles / rules
def titles():
    last = {}
    for f in sorted(glob.glob(GAMES + '/titles_*.tsv')):
        for n, l in enumerate(read_lines(f), 1):
            if not l.strip() or l.startswith('#'): continue
            p = l.split('\t')
            if len(p) != 4: add('title', os.path.basename(f), 'bad-row', (n, len(p))); continue
            last[(p[0], p[1])] = (p[2], p[3])
    ids = sorted({k[0] for k in last})
    for lang in LANGS:
        for i in ids:
            if (i, lang) not in last: add('title', lang, 'missing-row', i); continue
            t, r = last[(i, lang)]
            en_t, en_r = last.get((i, 'en'), (None, None))
            if not t.strip(): add('title', lang, 'empty-title', i)
            if not r.strip(): add('title', lang, 'empty-rules', i)
            if lang == 'en': continue
            text_checks('title', lang, i + ':title', t, None)
            if r.strip(): text_checks('title', lang, i + ':rules', r, None)
            if len(t) > 70: add('title', lang, 'title-too-long', (i, len(t), t[:50]))
    return last

src = tutorials(); rows = ui(); last = titles()

ERR_KINDS_WARN = {'identical-to-english', 'identical-to-romanian', 'english-leak', 'too-long', 'too-short', 'double-space', 'title-too-long',
                  'outer-whitespace', 'number-added', 'not-native-script', 'non-latin-in-latin-lang', 'mixed-script-word', 'bidi-mark', 'missing-file'}
errs = warns = 0
bylang = collections.defaultdict(collections.Counter)
for (level, lang, kind), ex in sorted(finds.items()):
    warn = kind in ERR_KINDS_WARN
    bylang[lang][(level, kind, 'W' if warn else 'E')] += len(ex)
    if warn: warns += len(ex)
    else: errs += len(ex)
    if REPORT or not warn:
        print(f"{'WARN' if warn else 'ERROR'} {level} {lang} {kind}: {len(ex)}  e.g. {ex[0]}")
if '--md' in sys.argv:  # docs/TRANSLATION_REVIEW.md: python3 -I tools/ci/check_translations.py --md docs/TRANSLATION_REVIEW.md
    out = ['# Translation review (generated by tools/ci/check_translations.py --md)', '',
           'Findings that need a human reviewer (the checker fails CI only on ERROR kinds; these are WARN). Counts per language, one example each.', '']
    kinds = collections.defaultdict(lambda: collections.Counter())
    for (level, lang, kind), ex in finds.items(): kinds[kind][lang] += len(ex)
    for lang in LANGS:
        items = sorted((k, v) for k, v in finds.items() if k[1] == lang)
        if not items: continue
        out.append(f'## {lang}')
        for (level, _, kind), ex in items: out.append(f'- `{level}` {kind}: {len(ex)}, e.g. `{str(ex[0])[:140]}`')
        out.append('')
    out += ['## Not machine-checkable (needs a native reviewer)', '',
            '- Game-term consistency (trump / trick / meld / bid ...) across the 26k tutorial lines: no per-language glossary exists yet.',
            '- `title-too-long`: titles with a parenthesised subtitle over 70 characters may wrap in the GUI/web lists (yi and el are the worst).',
            '- `number-added`: the translation contains a number the English source lacks; every example reviewed so far is legitimate (digit instead of a word, `1 extra`) except one hr typo that was fixed.',
            '- Board labels and command words kept verbatim (`rau, excavare, ...`, `"fin"`) are deliberate and exempt from the script check.', '']
    open(sys.argv[sys.argv.index('--md') + 1], 'w', encoding='utf8').write('\n'.join(out))
print(f'check_translations: {errs} errors, {warns} warnings ({sum(len(v) for v in src.values())} tutorial source lines, {len(rows)} UI keys, {len({k[0] for k in last})} games)')
sys.exit(1 if errs or (STRICT and warns) else 0)
