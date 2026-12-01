"""First-page / landing design shared by docs/index.html (gen_games.py, text switched by JS via data-i18n) and docs/<lang>/index.html (gen_landing.py,
static text). One markup, two uses: `top(t, lang, base, i18n)` = hero ... download, `bottom(...)` = FAQ + language grid.
Texts: keys lp_* of ui_i18n (27 languages). Assets: land/land.css, land/stage.js, land/land.js -> docs/assets/ (copied by gen_landing.py)."""
import html as H, json, os
import ui_i18n
from site_common import REPO
esc = H.escape
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
VERSION = open(f'{root}/VERSION', encoding='utf8').read().strip()
REL = f'{REPO}/releases/download/v{VERSION}/polytabletop-v{VERSION}-'
CATS = ['abstract', 'classic', 'family', 'strategy', 'party', 'coop', 'cards', 'rpg', 'minis', 'tcg', 'kids', 'dice']
HUE = {'abstract': 168, 'classic': 38, 'family': 14, 'strategy': 212, 'party': 322, 'coop': 150, 'cards': 352, 'rpg': 268, 'minis': 190, 'tcg': 28, 'kids': 96, 'dice': 244}
ICON = {
    'abstract': '<path d="M4 4h8v8H4zM12 12h8v8h-8z"/><circle cx="16" cy="8" r="3.5"/><path d="M4 20l4-7 4 7z"/>',
    'classic': '<circle cx="12" cy="6.5" r="3"/><path d="M9.5 21h5M8 18.5h8M10.2 18c.2-3 1-5 1-8M13.8 18c-.2-3-1-5-1-8M9.5 10h5"/>',
    'family': '<path d="M3 11l9-7 9 7M5.5 9.5V20h13V9.5"/><circle cx="12" cy="14" r="2.2"/>',
    'strategy': '<path d="M12 3l7.5 4.3v8.4L12 20 4.5 15.7V7.3zM12 3v17M4.5 7.3L12 12l7.5-4.7"/>',
    'party': '<path d="M12 3l2.6 5.6 6.1.7-4.5 4.2 1.2 6L12 16.4 6.6 19.5l1.2-6L3.3 9.3l6.1-.7z"/>',
    'coop': '<circle cx="8.5" cy="12" r="5"/><circle cx="15.5" cy="12" r="5"/>',
    'cards': '<rect x="4" y="5" width="11" height="15" rx="2" transform="rotate(-10 9.5 12.5)"/><rect x="9" y="4" width="11" height="15" rx="2" transform="rotate(8 14.5 11.5)"/>',
    'rpg': '<path d="M12 2.5l8.5 5v9L12 21.5l-8.5-5v-9zM12 2.5l4 10.5H8zM3.5 7.5L8 13M20.5 7.5L16 13M8 13l4 8.5 4-8.5"/>',
    'minis': '<circle cx="12" cy="6" r="2.6"/><path d="M8 21h8M9 19c0-4 .8-6.5 1.4-8.6h3.2c.6 2.1 1.4 4.6 1.4 8.6z"/>',
    'tcg': '<rect x="5" y="3.5" width="11" height="15" rx="2"/><path d="M8 21h9a2 2 0 002-2V8M8.5 8h4M8.5 11.5h4"/>',
    'kids': '<rect x="3.5" y="12" width="8" height="8" rx="1"/><rect x="12.5" y="12" width="8" height="8" rx="1"/><rect x="8" y="3.5" width="8" height="8" rx="1"/>',
    'dice': '<rect x="4" y="4" width="16" height="16" rx="3.5"/><circle cx="8.6" cy="8.6" r="1.1"/><circle cx="15.4" cy="8.6" r="1.1"/><circle cx="12" cy="12" r="1.1"/><circle cx="8.6" cy="15.4" r="1.1"/><circle cx="15.4" cy="15.4" r="1.1"/>',
}
ICO_PLAY = '<svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><path d="M7 4.5v15l13-7.5z" fill="currentColor"/></svg>'
ICO_DL = '<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 11l5 5 5-5M5 20h14"/></svg>'
ICO_DRAG = '<svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12a8 4 0 0016 0M4 12a8 4 0 0116 0M17 14l3 .2-.6-3"/></svg>'
POSTER = ('<svg class="lp-poster" viewBox="0 0 600 600" aria-hidden="true" focusable="false"><defs><radialGradient id="lpg" cx="50%" cy="46%" r="55%"><stop offset="0" stop-color="#1d8f7b"/><stop offset=".6" stop-color="#0f5b4f"/><stop offset="1" stop-color="#06241f"/></radialGradient></defs>'
          '<ellipse cx="300" cy="340" rx="290" ry="230" fill="#6e4a2a"/><ellipse cx="300" cy="330" rx="270" ry="212" fill="url(#lpg)"/>'
          '<g transform="translate(300 330) rotate(-8) scale(1 .62)"><g fill="#e9dfc8"><rect x="-120" y="-120" width="240" height="240" fill="#6f9a7c"/>'
          + ''.join(f'<rect x="{-120 + 30 * i}" y="{-120 + 30 * j}" width="30" height="30"/>' for i in range(8) for j in range(8) if (i + j) % 2 == 0) + '</g></g>'
          '<g fill="#e0a63a"><rect x="426" y="206" width="70" height="46" rx="4" transform="rotate(14 460 230)"/></g><g fill="#fbf8f0"><rect x="86" y="412" width="44" height="62" rx="5" transform="rotate(-18 108 443)"/><rect x="118" y="410" width="44" height="62" rx="5" transform="rotate(-4 140 441)"/></g></svg>')


def _t(i18n, key, text, tag='span', cls='', extra=''):
    a = f' data-i18n="{key}"' if i18n else ''
    c = f' class="{cls}"' if cls else ''
    return f'<{tag}{c}{a}{extra}>{esc(text)}</{tag}>'


ICO_CHEV = '<svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.5 5.5 8 12l6.5 6.5"/></svg>'
ICO_PAUSE = '<svg class="i-pause" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true" focusable="false" fill="currentColor"><rect x="6" y="5" width="4" height="14" rx="1.2"/><rect x="14" y="5" width="4" height="14" rx="1.2"/></svg>'
ICO_PLAYI = '<svg class="i-play" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true" focusable="false" fill="currentColor"><path d="M8 5.2v13.6a1 1 0 0 0 1.5.9l11-6.8a1 1 0 0 0 0-1.8l-11-6.8A1 1 0 0 0 8 5.2z"/></svg>'


def top(t, lang, base, i18n=False):
    """Hero + counters + categories + screenshots + rankings teaser + 3D how-it-works + download. `base`: '' (docs/) or '../' (docs/<lang>/)."""
    g = lambda k: t[k]
    def a18(k, attr='data-i18n'):
        return f' {attr}="{k}"' if i18n else ''
    play = f'{base}play/?g=chess&amp;lang={lang}'
    cats = ''.join(
        f'<li><a class="lp-cat" style="--h:{HUE[k]}" href="{base}jocuri/cat/{k}.html"><svg viewBox="0 0 24 24" width="38" height="38" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">{ICON[k]}</svg>'
        f'<b{a18("cat_" + k)}>{esc(t["cat_" + k])}</b><span{a18("lp_cat_n")}>{esc(g("lp_cat_n"))}</span></a></li>' for k in CATS)
    shots = ''.join(
        f'<li><figure class="lp-shot"><img src="{base}media/{gid}/gui_shot2.webp" width="960" height="600" loading="lazy" decoding="async" alt="{esc(g("lp_shot_alt"))}"{a18("lp_shot_alt", "data-i18n-alt")}></figure></li>' for gid in ('chess', 'go', 'backgammon'))
    steps = ''.join(f'<li><b{a18(f"lp_how{i}t")}>{esc(g(f"lp_how{i}t"))}</b><span{a18(f"lp_how{i}d")}>{esc(g(f"lp_how{i}d"))}</span></li>' for i in (1, 2, 3))
    def osc(key, name, ext, files):
        main = files[0]
        alts = ' '.join(f'<a href="{REL}{f[0]}">{f[1]}</a>' for f in files[1:])
        return (f'<article class="lp-os" data-os="{key}"><h3>{name}</h3><p class="lp-badge" hidden{a18("lp_dl_rec")}>{esc(g("lp_dl_rec"))}</p>'
                f'<a class="lp-btn lp-pri" href="{REL}{main[0]}" rel="noopener">{ICO_DL}<span{a18("lp_dl")}>{esc(g("lp_dl"))}</span></a>'
                f'<p class="lp-arch"><span>{main[1]}</span> <i>{ext}</i>{(" · " + alts) if alts else ""}</p></article>')
    oss = (osc('win', 'Windows', '.zip', [(f'windows-x86_64.zip', 'x86-64')])
           + osc('mac', 'macOS', '.app.zip', [('macos-arm64.app.zip', 'Apple silicon'), ('macos-x86_64.app.zip', 'Intel')])
           + osc('linux', 'Linux', '.tar.gz', [('linux-x86_64.tar.gz', 'x86-64'), ('linux-aarch64.tar.gz', 'ARM64')]))
    ribbon = ''.join(f'<li><a href="{base if lang == x else base}{x}/" lang="{x}" hreflang="{x}" data-lp-lang="{x}"{" aria-current=\"true\"" if x == lang else ""}>{esc(ui_i18n.NATIVE[x])}</a></li>' for x in ui_i18n.LANGS)
    d = 'rtl' if lang in ui_i18n.RTL else 'ltr'
    h1 = _t(i18n, 'lp_h1', g('lp_h1'), cls='lp-h1t')
    return f'''<section class="lp lp-hero" id="top" aria-labelledby="lp-h1" data-play="{base}play/" data-games="{base}data/games.json" data-lang="{lang}">
<div class="lp-bg" aria-hidden="true"><i class="lp-orb o1"></i><i class="lp-orb o2"></i><i class="lp-orb o3"></i></div>
<div class="lp-wrap lp-hero-grid">
<div class="lp-stagewrap"><div class="lp-glow" aria-hidden="true"></div>
<div class="lp-stage" id="lp-stage" role="group" tabindex="0" aria-label="{esc(g("lp_stage"))}"{a18("lp_stage", "data-i18n-aria")}>{POSTER}<canvas id="lp-canvas" width="600" height="600" aria-hidden="true"></canvas>
<p class="lp-hint" aria-hidden="true">{ICO_DRAG}{_t(i18n, "lp_hint", g("lp_hint"))}</p></div>
<button type="button" class="lp-mot" id="lp-mot" aria-pressed="false" data-off="{esc(g("lp_pause"))}" data-on="{esc(g("lp_resume"))}" hidden><span class="lp-mot-i" aria-hidden="true"></span><span class="lp-mot-t"{a18("lp_pause")}>{esc(g("lp_pause"))}</span></button></div>
<div class="lp-copy">
<p class="lp-kick"><i class="lp-dot" aria-hidden="true"></i>{_t(i18n, "lp_kick", g("lp_kick"))}</p>
<h1 id="lp-h1"><span class="lp-brand">PolyTabletop</span> {h1}</h1>
<p class="lp-sub"{a18("lp_sub")}>{esc(g("lp_sub"))}</p>
<div class="lp-cta"><a class="lp-btn lp-pri lp-big" id="lp-play" href="{play}">{ICO_PLAY}<span{a18("lp_play")}>{esc(g("lp_play"))}</span></a>
<a class="lp-btn lp-glass" id="lp-rand" href="{play}" role="button"{a18("lp_rand")}>{esc(g("lp_rand"))}</a>
<a class="lp-btn lp-glass" id="lp-chess" href="{play}"{a18("lp_chess")}>{esc(g("lp_chess"))}</a>
<a class="lp-btn lp-glass" id="lp-cont" href="{play}" hidden{a18("lp_cont")}>{esc(g("lp_cont"))}</a></div>
<ul class="lp-links"><li><a href="{base}jocuri/"{a18("lp_browse")}>{esc(g("lp_browse"))}</a></li><li><a href="#lp-download" id="lp-dl"{a18("lp_dl")}>{esc(g("lp_dl"))}</a></li><li><a href="{REPO}" rel="noopener"{a18("cta_gh")}>{esc(t["cta_gh"])}</a></li></ul>
</div></div>
<nav class="lp-ribbon" aria-label="{esc(g("lp_lang_h"))}"{a18("lp_lang_h", "data-i18n-aria")}><ul>{ribbon}</ul></nav>
</section>
<section class="lp lp-stats" aria-label="PolyTabletop"><ul class="lp-wrap">
<li><b data-n="1200">1200</b>{_t(i18n, "lp_c_games", g("lp_c_games"))}</li><li><b data-n="12">12</b>{_t(i18n, "lp_c_cats", g("lp_c_cats"))}</li><li><b data-n="27">27</b>{_t(i18n, "lp_c_langs", g("lp_c_langs"))}</li><li><b data-n="0">0</b>{_t(i18n, "lp_c_zero", g("lp_c_zero"))}</li></ul></section>
<section class="lp lp-sec" id="lp-cats" aria-labelledby="lp-cats-h"><div class="lp-wrap"><h2 id="lp-cats-h"{a18("lp_cat_h")}>{esc(g("lp_cat_h"))}</h2><p class="lp-lead"{a18("lp_cat_p")}>{esc(g("lp_cat_p"))}</p></div>
<div class="lp-car"><ul class="lp-track" id="lp-track" tabindex="0" role="list" aria-label="{esc(g("lp_cat_h"))}"{a18("lp_cat_h", "data-i18n-aria")}>{cats}</ul>
<div class="lp-wrap lp-carctl" role="group" aria-label="{esc(g("lp_cat_h"))}"{a18("lp_cat_h", "data-i18n-aria")}>
<button type="button" data-car="prev" aria-label="{esc(g("lp_prev"))}"{a18("lp_prev", "data-i18n-aria")}>{ICO_CHEV}</button>
<button type="button" data-car="play" aria-label="{esc(g("lp_pause"))}" data-off="{esc(g("lp_pause"))}" data-on="{esc(g("lp_resume"))}">{ICO_PAUSE}{ICO_PLAYI}</button>
<button type="button" data-car="next" aria-label="{esc(g("lp_next"))}"{a18("lp_next", "data-i18n-aria")}>{ICO_CHEV}</button></div></div></section>
<section class="lp lp-sec" id="lp-show" aria-labelledby="lp-show-h"><div class="lp-wrap"><h2 id="lp-show-h"{a18("lp_show_h")}>{esc(g("lp_show_h"))}</h2><p class="lp-lead"{a18("lp_show_p")}>{esc(g("lp_show_p"))}</p>
<ul class="lp-shots">{shots}</ul></div></section>
<section class="lp lp-sec lp-how" id="lp-how" aria-labelledby="lp-how-h"><div class="lp-wrap lp-how-grid"><div><h2 id="lp-how-h"{a18("lp_how_h")}>{esc(g("lp_how_h"))}</h2><ol class="lp-steps">{steps}</ol></div>
<div class="lp-demo"><div class="lp-stage lp-stage2" id="lp-stage2" role="group" tabindex="0" aria-label="{esc(g("lp_stage"))}"{a18("lp_stage", "data-i18n-aria")}><canvas id="lp-canvas2" width="600" height="420" aria-hidden="true"></canvas></div>
<div class="lp-seg" role="group" aria-label="2D / 3D"><button type="button" id="lp-2d" aria-pressed="false">2D</button><button type="button" id="lp-3d" aria-pressed="true">3D</button></div></div></div></section>
<section class="lp lp-sec lp-rk"><div class="lp-wrap lp-rk-in"><p{a18("lp_rk_p")}>{esc(g("lp_rk_p"))}</p><a class="lp-btn lp-glass" href="{base}index.html#rankings{"" if base else ""}"{a18("lp_rk_cta")}>{esc(g("lp_rk_cta"))}</a></div></section>
<section class="lp lp-sec" id="lp-download" aria-labelledby="lp-dl-h"><div class="lp-wrap"><h2 id="lp-dl-h"{a18("lp_dl_h")}>{esc(g("lp_dl_h"))}</h2><p class="lp-lead"{a18("lp_dl_p")}>{esc(g("lp_dl_p"))}</p>
<div class="lp-os-grid">{oss}</div><p class="lp-all"><a href="{REPO}/releases/tag/v{VERSION}" rel="noopener"{a18("lp_dl_all")}>{esc(g("lp_dl_all"))}</a></p></div></section>'''


def bottom(t, lang, base, i18n=False):
    g = lambda k: t[k]
    a18 = lambda k: f' data-i18n="{k}"' if i18n else ''
    faq = ''.join(f'<details class="lp-q"><summary{a18(f"lp_q{i}")}>{esc(g(f"lp_q{i}"))}</summary><p{a18(f"lp_a{i}")}>{esc(g(f"lp_a{i}"))}</p></details>' for i in range(1, 6))
    grid = ''.join(f'<li><a href="{base}{x}/" lang="{x}" hreflang="{x}" data-lp-lang="{x}"{" aria-current=\"true\"" if x == lang else ""}>{esc(ui_i18n.NATIVE[x])}</a></li>' for x in ui_i18n.LANGS)
    return f'''<section class="lp lp-sec" id="lp-faq" aria-labelledby="lp-faq-h"><div class="lp-wrap lp-narrow"><h2 id="lp-faq-h"{a18("lp_faq_h")}>{esc(g("lp_faq_h"))}</h2>{faq}</div></section>
<section class="lp lp-sec" id="lp-lang" aria-labelledby="lp-lang-h"><div class="lp-wrap"><h2 id="lp-lang-h"{a18("lp_lang_h")}>{esc(g("lp_lang_h"))}</h2><ul class="lp-langs">{grid}</ul></div></section>'''


def faq_ld(t):
    from site_common import ld_json
    return ld_json({'@context': 'https://schema.org', '@type': 'FAQPage', 'mainEntity': [
        {'@type': 'Question', 'name': t[f'lp_q{i}'], 'acceptedAnswer': {'@type': 'Answer', 'text': t[f'lp_a{i}']}} for i in range(1, 6)]})


def texts(lang):
    """lp_* + the cat_* / cta_gh texts the markup needs, for one language."""
    u = ui_i18n.UI[lang]
    return {k: u[k] for k in u if k.startswith('lp_') or k.startswith('cat_')}
