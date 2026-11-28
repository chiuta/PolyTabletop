"""Încărcare comună a datelor tutorialelor „ELI5 / ELI10” (tools/data/tutorial/).

part_*.tsv : id<TAB>level(eli5|eli10)<TAB>step<TAB>snap(0..3)<TAB>ro<TAB>en
tr_<lang>.tsv : id<TAB>level<TAB>step<TAB>text   (lang din ro/fr/it/es/pt/de/hu; opțional)

load(root) -> (steps, tr)
  steps[id][level] = [(step, snap, {'en':…, 'ro':…}), …] ordonat după pas
  tr[lang][(id, level, step)] = text (doar limbile din tr_<lang>.tsv; ro vine din part_*.tsv)
text(steps_row, tr, lang) -> text în limba cerută sau engleza (rând/fișier lipsă => engleza).
Tolerant: rândurile greșite sunt ignorate; lipsa fișierelor nu produce eroare."""
import glob, os

LEVELS = ('eli5', 'eli10')


def load(root):
    d = f'{root}/tools/data/tutorial'
    steps = {}
    for f in sorted(glob.glob(f'{d}/part_*.tsv')):
        for l in open(f, encoding='utf8'):
            p = l.rstrip('\n').split('\t')
            if len(p) < 6 or p[1] not in LEVELS or not p[2].strip().isdigit() or not p[3].strip().isdigit():
                continue
            en, ro = p[5].strip(), p[4].strip()
            if not en and not ro:
                continue
            snap = min(3, max(0, int(p[3])))
            steps.setdefault(p[0], {}).setdefault(p[1], {})[int(p[2])] = (snap, {'en': en or ro, 'ro': ro or en})
    out = {}
    for gid, lv in steps.items():
        out[gid] = {k: [(n, s, t) for n, (s, t) in sorted(v.items())] for k, v in lv.items()}
    tr = {}
    for f in sorted(glob.glob(f'{d}/tr_*.tsv')):
        lg = os.path.basename(f)[3:-4]
        m = tr.setdefault(lg, {})
        for l in open(f, encoding='utf8'):
            p = l.rstrip('\n').split('\t')
            if len(p) < 4 or p[1] not in LEVELS or not p[2].strip().isdigit() or not p[3].strip():
                continue
            m[(p[0], p[1], int(p[2]))] = p[3].strip()
    return out, tr


def text(gid, level, step, texts, tr, lang):
    """Text pentru limba `lang`; fallback pe engleză."""
    if lang in ('en', 'ro'):
        return texts.get(lang) or texts['en']
    return tr.get(lang, {}).get((gid, level, step)) or texts['en']
