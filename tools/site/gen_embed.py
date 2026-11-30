#!/usr/bin/env python3 -I
"""Generates docs/jocuri/embed/: the shared, cacheable code of the inline player on every game page (docs/jocuri/<id>.html).

  * tools/site/embed/*.js, player.css  -> copied verbatim (plain ES modules, no build step; the player is redesign A's, made standalone);
  * docs/jocuri/embed/i18n/<lang>.json -> the player's own strings (status line, toolbar, settings, hot-seat cover...) in all 27 languages,
    taken from the same sources as redesign A (gen_redesign_A.build_strings: docs/play inline strings + newstrings.psv), English fallback.
Everything else on the page (tabs, previous/next, rules, tutorial, media) is translated by the page's own i18n (ui_i18n.py).
Deterministic.  Run:  python3 -I tools/site/gen_embed.py [--docs DIR]   (gen_site.py runs it after gen_pages.py)"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
sys.path.insert(0, HERE)
import gen_redesign_A as A   # noqa: E402

SRC = os.path.join(HERE, 'embed')
KEYS = ['mode', 'm0', 'm1', 'm2', 'level', 'lv0', 'lv1', 'lv2', 'lv3', 'restart', 'go', 'rules', 'your', 'ai', 'p', 'win', 'lose', 'wp', 'draw', 'load', 'err',
        'show', 'anim', 'hc', 'kbd', 'last', 'sel', 'sc', 'd3', 'd2', 'r3', 't3', 'k3', 'c3', 'cvl', 'hint', 'undo', 'nohint', 'noundo', 'pass', 'moves',
        'settings', 'ph', 'close']


def main(docs):
    out = os.path.join(docs, 'jocuri', 'embed')
    cats = json.load(open(os.path.join(docs, 'jocuri', 'list', 'en.json'), encoding='utf8'))['c']
    S = A.build_strings(docs, cats)
    for f in sorted(os.listdir(SRC)):
        if f.endswith(('.js', '.css')):
            A.w(os.path.join(out, f), open(os.path.join(SRC, f), encoding='utf8', newline='').read())
    for l, d in sorted(S.items()):
        miss = [k for k in KEYS if k not in d]
        assert not miss, (l, miss)
        A.w(os.path.join(out, 'i18n', l + '.json'), json.dumps({k: d[k] for k in KEYS}, ensure_ascii=False, sort_keys=True, separators=(',', ':')) + '\n')
    print('embed: %d modules, %d languages' % (len([f for f in os.listdir(SRC)]), len(S)))


if __name__ == '__main__':
    d = os.path.join(ROOT, 'docs')
    if '--docs' in sys.argv:
        d = os.path.abspath(sys.argv[sys.argv.index('--docs') + 1])
    main(d)
