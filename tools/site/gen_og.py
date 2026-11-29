#!/usr/bin/env python3 -I
"""Imaginile Open Graph / Twitter (1200x630, artă proprie desenată cu PIL, fără resurse externe): docs/og.png + docs/og/<categorie>.png (14).
NU face parte din gen_site.py (cere Pillow și fontul Inter); fișierele PNG sunt versionate. Rulare: python3 -I tools/site/gen_og.py
Ieșirea e deterministă (aceleași intrări => aceiași octeți)."""
import os, sys, math
from PIL import Image, ImageDraw, ImageFont
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
sys.path.insert(0, f'{root}/tools/site')
import ui_i18n
W, H, S = 1200, 630, 2        # dimensiunea finală și factorul de supraeșantionare (antialiasing)
FONTS = ['/usr/share/fonts/opentype/inter/Inter-Bold.otf', '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf']
FONTS_R = ['/usr/share/fonts/opentype/inter/Inter-Medium.otf', '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf']
def font(paths, size):
    for p in paths:
        if os.path.exists(p):
            return ImageFont.truetype(p, size * S)
    return ImageFont.load_default()
# categorie -> (motiv, culoare accent)
CATS = {'abstract': ('hex', '#5ee0c1'), 'cards': ('cards', '#ff8a7a'), 'strategy': ('go', '#e0b968'), 'party': ('dice', '#ff9bd2'),
        'dice': ('dice', '#ffd166'), 'classic': ('chess', '#9ad0ff'), 'family': ('hex', '#a8e6a1'), 'minis': ('go', '#c4a8ff'),
        'coop': ('hex', '#7dd3fc'), 'tcg': ('cards', '#fcd34d'), 'deduction': ('tiles', '#f0abfc'), 'words': ('tiles', '#86efac'),
        'kids': ('dice', '#fdba74'), 'rpg': ('dice', '#fca5a5')}

def hexcol(h):
    h = h.lstrip('#'); return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))
def mix(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))

def background(accent):
    im = Image.new('RGB', (W * S, H * S))
    c0, c1 = hexcol('#10151c'), mix(hexcol('#10151c'), hexcol(accent), 0.28)
    d = ImageDraw.Draw(im)
    for y in range(H * S):          # degrade vertical, desenat pe linii (rapid, determinist)
        d.line([(0, y), (W * S, y)], fill=mix(c0, c1, (y / (H * S)) ** 1.5))
    return im

def poly_hex(cx, cy, r):
    return [(cx + r * math.cos(math.radians(60 * k - 30)), cy + r * math.sin(math.radians(60 * k - 30))) for k in range(6)]

def motif(d, kind, accent):
    a, ink = hexcol(accent), hexcol('#e8edf3')
    ox, oy = 700 * S, 70 * S        # zona din dreapta
    if kind == 'chess':
        n, s = 6, 78 * S
        for r in range(n):
            for c in range(n):
                col = mix(hexcol('#10151c'), a, 0.85) if (r + c) % 2 == 0 else mix(hexcol('#10151c'), ink, 0.12)
                d.rectangle([ox + c * s, oy + r * s, ox + (c + 1) * s - 1, oy + (r + 1) * s - 1], fill=col)
        for (r, c, light) in [(1, 1, 1), (2, 4, 0), (4, 2, 0), (3, 3, 1), (5, 5, 1), (0, 4, 0)]:
            x, y = ox + c * s + s // 2, oy + r * s + s // 2
            d.ellipse([x - 24 * S, y - 24 * S, x + 24 * S, y + 24 * S], fill=ink if light else hexcol('#0b0f14'), outline=a, width=3 * S)
    elif kind == 'go':
        n, s = 7, 72 * S
        x0, y0 = ox + 30 * S, oy + 30 * S
        for i in range(n):
            d.line([(x0 + i * s, y0), (x0 + i * s, y0 + (n - 1) * s)], fill=mix(hexcol('#10151c'), a, 0.8), width=3 * S)
            d.line([(x0, y0 + i * s), (x0 + (n - 1) * s, y0 + i * s)], fill=mix(hexcol('#10151c'), a, 0.8), width=3 * S)
        for (c, r, light) in [(1, 1, 0), (2, 1, 1), (2, 2, 0), (3, 2, 1), (4, 3, 0), (3, 4, 1), (2, 4, 0), (5, 5, 1), (4, 5, 0), (1, 5, 1), (5, 2, 0), (0, 3, 1)]:
            x, y = x0 + c * s, y0 + r * s
            d.ellipse([x - 28 * S, y - 28 * S, x + 28 * S, y + 28 * S], fill=ink if light else hexcol('#05080c'), outline=a if not light else None, width=2 * S)
    elif kind == 'hex':
        R = 52 * S
        w = math.sqrt(3) * R
        cols = [a, mix(hexcol('#10151c'), a, 0.5), mix(hexcol('#10151c'), ink, 0.18), mix(a, ink, 0.45)]
        k = 0
        for r in range(5):
            for c in range(4):
                cx = ox + 40 * S + c * w + (w / 2 if r % 2 else 0)
                cy = oy + 60 * S + r * R * 1.5
                d.polygon(poly_hex(cx, cy, R - 4 * S), fill=cols[(r * 3 + c * 2 + k) % 4])
                k += 1
    elif kind == 'dice':
        pos = {1: [(0, 0)], 2: [(-1, -1), (1, 1)], 3: [(-1, -1), (0, 0), (1, 1)], 4: [(-1, -1), (1, -1), (-1, 1), (1, 1)], 5: [(-1, -1), (1, -1), (0, 0), (-1, 1), (1, 1)], 6: [(-1, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (1, 1)]}
        for (cx, cy, sz, pips, col) in [(840, 215, 170, 5, ink), (1040, 330, 150, 3, a), (900, 455, 140, 6, mix(ink, a, 0.4))]:
            cx, cy, sz = cx * S, cy * S, sz * S
            d.rounded_rectangle([cx - sz // 2, cy - sz // 2, cx + sz // 2, cy + sz // 2], radius=sz // 6, fill=col)
            for (px_, py_) in pos[pips]:
                x, y = cx + px_ * sz // 4, cy + py_ * sz // 4
                d.ellipse([x - sz // 14, y - sz // 14, x + sz // 14, y + sz // 14], fill=hexcol('#10151c'))
    elif kind == 'cards':
        for i, (dx, rot) in enumerate([(-100, -14), (0, 0), (100, 14)]):
            cw, ch = 165, 235
            card = Image.new('RGBA', (cw * S, ch * S), (0, 0, 0, 0))
            cd = ImageDraw.Draw(card)
            cd.rounded_rectangle([0, 0, cw * S - 1, ch * S - 1], radius=18 * S, fill=ink if i != 1 else mix(ink, a, 0.35), outline=a, width=4 * S)
            sx, sy = cw * S // 2, ch * S // 2
            if i == 0: cd.polygon([(sx, sy - 60 * S), (sx + 42 * S, sy), (sx, sy + 60 * S), (sx - 42 * S, sy)], fill=hexcol('#d9503f'))
            if i == 1: cd.ellipse([sx - 48 * S, sy - 48 * S, sx + 48 * S, sy + 48 * S], fill=hexcol('#10151c'))
            if i == 2: cd.polygon([(sx, sy - 56 * S), (sx + 52 * S, sy + 44 * S), (sx - 52 * S, sy + 44 * S)], fill=hexcol('#0a6a57'))
            card = card.rotate(-rot, expand=True, resample=Image.BICUBIC)
            d._image.paste(card, (int((955 + dx) * S - card.width / 2), int(330 * S - card.height / 2)), card)
    elif kind == 'tiles':
        f = font(FONTS, 70)
        letters = list('POLYTABLETOP')
        s = 100 * S
        for idx, chr_ in enumerate(letters):
            r, c = divmod(idx, 3)
            x, y = ox + 40 * S + c * (s + 14 * S), oy + 30 * S + r * (s + 14 * S) * 0.97
            d.rounded_rectangle([x, y, x + s, y + s], radius=14 * S, fill=ink if (r + c) % 2 else mix(ink, a, 0.55))
            d.text((x + s / 2, y + s / 2), chr_, font=f, fill=hexcol('#10151c'), anchor='mm')

def make(path, label, tagline, kind, accent):
    im = background(accent)
    d = ImageDraw.Draw(im)
    motif(d, kind, accent)
    a = hexcol(accent)
    d.rounded_rectangle([70 * S, 150 * S, 82 * S, 330 * S], radius=6 * S, fill=a)
    d.text((110 * S, 200 * S), 'PolyTabletop', font=font(FONTS, 92), fill=hexcol('#e8edf3'), anchor='lm')
    d.text((110 * S, 300 * S), tagline, font=font(FONTS_R, 38), fill=a, anchor='lm')
    if label:
        lf = font(FONTS, 30)
        tw = d.textlength(label, font=lf)
        d.rounded_rectangle([110 * S, 400 * S, 110 * S + tw + 30 * S, 462 * S], radius=31 * S, outline=a, width=3 * S)
        d.text((125 * S, 431 * S), label, font=lf, fill=hexcol('#e8edf3'), anchor='lm')
    d.text((110 * S, 560 * S), 'polytabletop.chiuta.ro', font=font(FONTS_R, 30), fill=mix(hexcol('#e8edf3'), hexcol('#10151c'), 0.25), anchor='lm')
    im = im.resize((W, H), Image.LANCZOS)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save(path, 'PNG', optimize=True)

def main():
    docs = f'{root}/docs'
    make(f'{docs}/og.png', '', 'Table games without borders', 'go', '#5ee0c1')
    for ck, (kind, col) in CATS.items():
        make(f'{docs}/og/{ck}.png', ui_i18n.UI['en']['cat_' + ck], 'Table games without borders', kind, col)
    print('og.png + og/*.png', len(CATS))

if __name__ == '__main__':
    main()
