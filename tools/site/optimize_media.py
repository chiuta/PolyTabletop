#!/usr/bin/env python3
"""Micșorează docs/media/<id>/ în loc, idempotent și reluabil (doar stdlib + PIL + ffmpeg).

Ce face, pe fiecare director de joc, pas cu pas, fără a ține două copii ale arborelui:
  * *.png (capturi)      -> *.webp LOSSLESS (efort 100, metoda 5). Capturile sunt deja cuantizate (64/96 culori),
                            deci lossless dă ~15-25% mai puțin decât PNG-ul, fără nicio pierdere (un WebP lossy
                            ar fi MAI MARE pe text subțire). Originalul se șterge abia după ce WebP-ul s-a scris,
                            s-a redeschis și are exact aceiași pixeli. Dacă WebP-ul nu e mai mic, PNG-ul rămâne.
  * poster.png / gui_poster.png -> sunt copii identice ale lui shot2 / gui_shot2: se șterg (posterul = shot2.webp).
  * *.mp4 (clipuri)      -> H.264 mai mic: CRF 34, -preset veryfast, +faststart, fără audio, yuv420p,
                            lățime maximă 960 (clip.mp4: 800 px cum e; gui_clip.mp4: 800 px, 12 fps).
                            Înlocuirea se face doar dacă rezultatul e mai mic, redă (ffprobe) și durata e aceeași
                            (±0,3 s). Fișierele deja procesate poartă eticheta `comment=ptmedia1` și se sar.
  * media/manifest.json  -> numele fișierelor (shots/poster) se pun la zi.
  * PNG-urile din manifestul PWA (chess/go gui_shot1.png, 960x600) rămân PNG.

Utilizare:  python3 -I tools/site/optimize_media.py [--only id,id] [--start N --limit M] [--dry-run] [--no-video]
Exit 0 dacă totul e ok. Rulat a doua oară nu mai schimbă nimic."""
import argparse, glob, json, os, shutil, subprocess, sys, tempfile
from PIL import Image, ImageChops

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
MEDIA = os.path.join(ROOT, 'docs', 'media')
KEEP_PNG = {('chess', 'gui_shot1.png'), ('go', 'gui_shot1.png')}   # referite de manifest.webmanifest (type image/png)
POSTERS = {'poster.png': 'shot2', 'gui_poster.png': 'gui_shot2'}
TAG = 'ptmedia1'
CRF = '34'
WIDTH = {'clip.mp4': 800, 'gui_clip.mp4': 800}
FPS = {'clip.mp4': None, 'gui_clip.mp4': '12'}


def ffbin(n):
    return shutil.which(n) or '/usr/local/bin/' + n


def same_pixels(a, b):
    ia, ib = Image.open(a), Image.open(b)
    mode = 'RGBA' if ('A' in ia.getbands() or 'transparency' in ia.info) else 'RGB'
    ia, ib = ia.convert(mode), ib.convert(mode)
    return ia.size == ib.size and ImageChops.difference(ia, ib).getbbox() is None


def png_to_webp(png, dry=False):
    """Returnează octeții economisiți (0 dacă nu s-a schimbat nimic)."""
    webp = png[:-4] + '.webp'
    if dry:
        import io
        im = Image.open(png); has_a = 'A' in im.getbands() or 'transparency' in im.info
        b = io.BytesIO(); im.convert('RGBA' if has_a else 'RGB').save(b, 'WEBP', lossless=True, quality=100, method=5)
        return max(0, os.path.getsize(png) - len(b.getvalue()))
    if os.path.exists(webp):                      # rulare întreruptă între scriere și ștergere
        try: ok = same_pixels(png, webp)
        except Exception: ok = False              # WebP trunchiat: se rescrie
        if ok:
            n = os.path.getsize(png) - os.path.getsize(webp)
            os.remove(png)
            return n
        os.remove(webp)
    im = Image.open(png)
    has_a = 'A' in im.getbands() or 'transparency' in im.info
    im = im.convert('RGBA' if has_a else 'RGB')
    tmp = webp + '.tmp'
    im.save(tmp, 'WEBP', lossless=True, quality=100, method=5, exact=has_a)
    old, new = os.path.getsize(png), os.path.getsize(tmp)
    if new >= old:
        os.remove(tmp); return 0
    os.replace(tmp, webp)
    if not same_pixels(png, webp):
        os.remove(webp); raise RuntimeError('WebP diferit de PNG: ' + png)
    os.remove(png)
    return old - new


def probe(path):
    r = subprocess.run([ffbin('ffprobe'), '-v', 'error', '-show_entries', 'format=duration:format_tags=comment:stream=codec_name,width,height',
                        '-of', 'json', path], capture_output=True, text=True)
    try:
        j = json.loads(r.stdout)
        v = j['streams'][0]
        return v['codec_name'], v['width'], v['height'], float(j['format']['duration']), j['format'].get('tags', {}).get('comment', '')
    except Exception:
        return None


def shrink_mp4(path, dry=False):
    name = os.path.basename(path)
    p = probe(path)
    if p is None: raise RuntimeError('clip ilizibil: ' + path)
    if p[4] == TAG: return 0
    w = min(p[1], WIDTH.get(name, 960))
    w -= w % 2
    vf = f'scale={w}:-2:flags=lanczos' if w != p[1] else 'null'
    cmd = [ffbin('ffmpeg'), '-v', 'error', '-y', '-i', path, '-an', '-vf', vf]
    if FPS.get(name): cmd += ['-r', FPS[name]]
    tmp = path + '.tmp.mp4'
    cmd += ['-c:v', 'libx264', '-preset', 'veryfast', '-crf', CRF, '-pix_fmt', 'yuv420p', '-threads', '1',
            '-movflags', '+faststart', '-metadata', 'comment=' + TAG, tmp]
    if dry: return 0
    subprocess.run(cmd, check=True)
    q = probe(tmp)
    old, new = os.path.getsize(path), os.path.getsize(tmp)
    if q is None or q[0] != 'h264' or abs(q[3] - p[3]) > 0.3 or q[1] > 960 or new >= old:
        # nu e mai mic / nu se poate reda: păstrăm originalul
        os.remove(tmp)
        return 0
    os.replace(tmp, path)
    return old - new


def fix_manifest():
    mp = os.path.join(MEDIA, 'manifest.json')
    if not os.path.isfile(mp): return False
    man = json.load(open(mp, encoding='utf8'))
    ch = False
    for gid, e in man.items():
        d = os.path.join(MEDIA, gid)
        sh = [f'shot{i}.webp' if os.path.exists(f'{d}/shot{i}.webp') else f'shot{i}.png' for i in (1, 2, 3)]
        po = 'shot2.webp' if os.path.exists(f'{d}/shot2.webp') else e.get('poster', 'shot2.png')
        if e.get('shots') != sh and os.path.isdir(d): e['shots'] = sh; ch = True
        if e.get('poster') != po and os.path.isdir(d):
            e['poster'] = 'shot2.webp' if po.endswith('.webp') else 'shot2.png'; ch = True
    if ch:
        tmp = mp + '.tmp'
        with open(tmp, 'w', encoding='utf8') as f: json.dump(man, f, ensure_ascii=False, indent=1)
        os.replace(tmp, mp)
    return ch


def process_game(gid, dry, video, images=True):
    d = os.path.join(MEDIA, gid)
    saved = {'img': 0, 'vid': 0}
    for f in sorted(os.listdir(d)):
        if f.endswith('.tmp') or f.endswith('.tmp.mp4'):
            os.remove(os.path.join(d, f)); continue
    for f in sorted(os.listdir(d)):
        p = os.path.join(d, f)
        if not images and not f.endswith('.mp4'): continue
        if f in POSTERS:
            twins = [os.path.join(d, POSTERS[f] + e) for e in ('.png', '.webp')]
            if any(os.path.exists(t) and same_pixels(p, t) for t in twins):
                saved['img'] += os.path.getsize(p)
                if not dry: os.remove(p)
                continue
        if f.endswith('.png') and (gid, f) not in KEEP_PNG:
            saved['img'] += png_to_webp(p, dry)
        elif f.endswith('.mp4') and video:
            saved['vid'] += shrink_mp4(p, dry)
    return saved


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--only', default='')
    ap.add_argument('--start', type=int, default=0)
    ap.add_argument('--limit', type=int, default=0)
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--no-video', action='store_true')
    ap.add_argument('--videos-only', action='store_true', help='sare peste imagini')
    ap.add_argument('--biggest-first', action='store_true', help='jocurile cu cele mai mari clipuri primele')
    a = ap.parse_args()
    games = sorted(g for g in os.listdir(MEDIA) if os.path.isdir(os.path.join(MEDIA, g)))
    if a.only: games = [g for g in games if g in a.only.split(',')]
    if a.biggest_first:
        games.sort(key=lambda g: -sum(os.path.getsize(os.path.join(MEDIA, g, f)) for f in os.listdir(os.path.join(MEDIA, g)) if f.endswith('.mp4')))
    games = games[a.start:a.start + a.limit if a.limit else None]
    tot = {'img': 0, 'vid': 0}
    for i, g in enumerate(games, a.start):
        s = process_game(g, a.dry_run, not a.no_video, not a.videos_only)
        tot['img'] += s['img']; tot['vid'] += s['vid']
        if i % 25 == 0: print(f'[{i}] {g}  img -{tot["img"]/1e6:.1f} MB  vid -{tot["vid"]/1e6:.1f} MB', flush=True)
    if not a.dry_run: fix_manifest()
    print(f'gata: {len(games)} jocuri, imagini -{tot["img"]/1e6:.1f} MB, clipuri -{tot["vid"]/1e6:.1f} MB')
    return 0


if __name__ == '__main__':
    sys.exit(main())
