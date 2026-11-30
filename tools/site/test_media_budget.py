#!/usr/bin/env python3 -I
"""Buget pentru docs/media (limita GitHub Pages este ~1 GB pentru tot situl): dimensiune totală, maxim pe fișier
(imagini 600 KB, clipuri 1,5 MB), formate (capturi = WebP, PNG doar chess/go gui_shot1 pentru manifestul PWA, fără poster.*
duplicate, fără fișiere .tmp), clipuri H.264 yuv420p <= 800 px fără audio, referințele din pagini există.
Rulare din rădăcina depozitului: python3 -I tools/site/test_media_budget.py   (ia câteva secunde)."""
import os, re, glob, sys, json, subprocess
from PIL import Image
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
media, docs = f'{root}/docs/media', f'{root}/docs'
TOTAL_BUDGET = 250 * 1000 * 1000      # octeți (aparent). Măsurat: 226,6 MB = ~131 MB WebP (capturi GUI cu paletă de 24 culori) + ~96 MB clipuri (H.264 CRF 36, 720 px) + JSON;
                                      # înainte: 343 MB. Marja de ~23 MB e pentru jocuri noi (~190 KB/joc); peste buget se rulează tools/site/optimize_media.py, nu se ridică limita.
IMG_MAX, CLIP_MAX = 200 * 1000, 400 * 1000   # măsurat: cel mai mare WebP 47 KB, cel mai mare clip 110 KB (limitele vechi, 600 KB / 1,5 MB, nu mai prindeau nimic)
PWA_PNG = {('chess', 'gui_shot1.png'), ('go', 'gui_shot1.png')}
err = []
def boxes(p):
    """Tipurile cutiilor MP4 de nivel superior, în ordine."""
    import struct
    out = []
    with open(p, 'rb') as fh:
        while True:
            h = fh.read(8)
            if len(h) < 8: break
            n, t = struct.unpack('>I4s', h); out.append(t)
            if n == 1: n = struct.unpack('>Q', fh.read(8))[0]; fh.seek(n - 16, 1)
            elif n == 0: break
            else: fh.seek(n - 8, 1)
    return out
total, n_img, n_clip = 0, 0, 0
games = sorted(d for d in os.listdir(media) if os.path.isdir(f'{media}/{d}'))
for g in games:
    for f in sorted(os.listdir(f'{media}/{g}')):
        p = f'{media}/{g}/{f}'; sz = os.path.getsize(p); total += sz
        if f.endswith(('.tmp', '.tmp.mp4')): err.append(f'fișier temporar rămas: {g}/{f}')
        elif f.endswith('.webp'):
            n_img += 1
            if sz > IMG_MAX: err.append(f'{g}/{f}: {sz} B > {IMG_MAX}')
        elif f.endswith('.png'):
            n_img += 1
            if (g, f) not in PWA_PNG: err.append(f'{g}/{f}: PNG rămas (ar trebui WebP; doar {sorted(PWA_PNG)} rămân PNG)')
            if sz > IMG_MAX: err.append(f'{g}/{f}: {sz} B > {IMG_MAX}')
        elif f.endswith('.mp4'):
            n_clip += 1
            if sz > CLIP_MAX: err.append(f'{g}/{f}: {sz} B > {CLIP_MAX}')
        else: err.append(f'{g}/{f}: tip neașteptat')
    if os.path.exists(f'{media}/{g}/poster.png') or os.path.exists(f'{media}/{g}/gui_poster.png'):
        err.append(f'{g}: poster.png/gui_poster.png duplicat (posterul este shot2/gui_shot2)')
for f in glob.glob(f'{media}/*.json'): total += os.path.getsize(f)
print(f'docs/media: {total/1e6:.1f} MB aparent, {len(games)} jocuri, {n_img} imagini, {n_clip} clipuri (buget {TOTAL_BUDGET/1e6:.0f} MB)')
if total > TOTAL_BUDGET: err.append(f'docs/media {total} B > buget {TOTAL_BUDGET} B')
# capturile GUI WebP au paleta redusă (<= 24 culori; excepție: cele la care reducerea nu mai micșora fișierul), probă: fiecare al 10-lea joc
for g in games[::10]:
    for f in ('gui_shot1.webp', 'gui_shot2.webp', 'gui_shot3.webp'):
        p = f'{media}/{g}/{f}'
        if os.path.exists(p):
            with Image.open(p) as im:
                if im.convert('RGB').getcolors(maxcolors=25) is None and os.path.getsize(p) > 60000: err.append(f'{g}/{f}: paletă nereductă ({os.path.getsize(p)} B)')
# imagini: se deschid (antet) și au dimensiunile așteptate; clipuri: probă (fiecare al 25-lea joc) cu ffprobe
for g in games:
    for f in os.listdir(f'{media}/{g}'):
        if f.endswith(('.webp', '.png')):
            try:
                with Image.open(f'{media}/{g}/{f}') as im:
                    if im.size not in {(800, 450), (960, 600)}: err.append(f'{g}/{f}: dimensiune {im.size}')
            except Exception as e: err.append(f'{g}/{f}: ilizibil ({e})')
import shutil
ffp = shutil.which('ffprobe') or '/usr/local/bin/ffprobe'
for g in games[::25]:
    for f in ('clip.mp4', 'gui_clip.mp4'):
        p = f'{media}/{g}/{f}'
        if not os.path.exists(p): continue
        r = subprocess.run([ffp, '-v', 'error', '-show_entries', 'stream=codec_type,codec_name,width,height,pix_fmt', '-of', 'json', p], capture_output=True, text=True)
        try: st = json.loads(r.stdout)['streams']
        except Exception: err.append(f'{g}/{f}: ffprobe a eșuat'); continue
        if [s['codec_type'] for s in st] != ['video']: err.append(f'{g}/{f}: are și alte fluxuri decât video (audio?)')
        v = st[0]
        if v['codec_name'] != 'h264' or v['pix_fmt'] != 'yuv420p' or v['width'] > 800: err.append(f'{g}/{f}: {v}')
        if boxes(p)[:2] != [b'ftyp', b'moov']: err.append(f'{g}/{f}: lipsește +faststart (moov după mdat): {boxes(p)[:3]}')
# fiecare fișier media referit de paginile de joc există (și posterul), iar <video> are poster, muted, loop, preload=none, playsinline
bad = 0
for h in glob.glob(f'{docs}/jocuri/*.html'):
    t = open(h, encoding='utf8').read()
    for m in re.finditer(r'<video ([^>]*)>', t):
        a = m.group(1)
        for need in ('muted', 'loop', 'playsinline', 'preload="none"', 'poster="'):
            if need not in a: err.append(f'{os.path.basename(h)}: <video> fără {need}'); bad += 1
    for u in re.findall(r'(?:src|href|poster)="\.\./media/([^"]+)"', t):
        if not os.path.exists(f'{media}/{u}'): err.append(f'{os.path.basename(h)}: lipsește media/{u}'); bad += 1
    if bad > 20: break
    if re.search(r'media/[^"]*(?:poster\.png|\.png)"', t) and 'gui_shot1.png' not in t and 'chess' not in h and '/go.html' not in h:
        err.append(f'{os.path.basename(h)}: referință .png în media')
if err:
    print('\n'.join(err[:40])); print(len(err), 'erori'); sys.exit(1)
print('ok')
