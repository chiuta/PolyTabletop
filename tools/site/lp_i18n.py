"""Strings of the first page / landing pages (27 languages). Source: data/lp_i18n.txt (## <code> + 50 lines each, KEYS order).
Merged into ui_i18n.UI / X[<code>]['site'] so the existing mechanism (inline English, other languages on demand from i18n/<code>.js) carries them."""
import os, re
KEYS = ['lp_kick', 'lp_h1', 'lp_sub', 'lp_play', 'lp_rand', 'lp_chess', 'lp_cont', 'lp_browse', 'lp_dl', 'lp_stage', 'lp_hint', 'lp_pause', 'lp_resume',
        'lp_c_games', 'lp_c_cats', 'lp_c_langs', 'lp_c_zero', 'lp_cat_h', 'lp_cat_p', 'lp_cat_n', 'lp_show_h', 'lp_show_p', 'lp_shot_alt', 'lp_rk_p', 'lp_rk_cta',
        'lp_how_h', 'lp_how1t', 'lp_how1d', 'lp_how2t', 'lp_how2d', 'lp_how3t', 'lp_how3d', 'lp_dl_h', 'lp_dl_p', 'lp_dl_rec', 'lp_dl_all',
        'lp_faq_h', 'lp_q1', 'lp_a1', 'lp_q2', 'lp_a2', 'lp_q3', 'lp_a3', 'lp_q4', 'lp_a4', 'lp_q5', 'lp_a5', 'lp_lang_h', 'lp_prev', 'lp_next']
VERSION = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'VERSION'), encoding='utf8').read().strip()
def load():
    t = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'data', 'lp_i18n.txt'), encoding='utf8').read()
    parts = re.split(r'^## (\w+)\n', t, flags=re.M)
    out = {}
    for i in range(1, len(parts), 2):
        lines = [l for l in parts[i + 1].split('\n') if l != '']
        assert len(lines) == len(KEYS), (parts[i], len(lines))
        out[parts[i]] = dict(zip(KEYS, (l.replace('v1.2.0', 'v' + VERSION) for l in lines)))
    return out
LP = load()
