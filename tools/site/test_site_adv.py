#!/usr/bin/env python3
"""Adversarial site checks (offline): link crawl, hreflang reciprocity, sitemap,
JSON validity, tutorial integrity, lang/dir, alt text, CSP meta, unsafe DOM sinks.
Usage: python3 -I tools/site/test_site_adv.py [docs_dir]   (exit 1 on any error)"""
import json, os, re, sys
from html.parser import HTMLParser
from urllib.parse import urlsplit, unquote
from xml.etree import ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DOCS = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else os.path.join(ROOT, "docs")
BASE = "https://polytabletop.chiuta.ro/"
ERR = []
def err(m):
    ERR.append(m)

SKIP_DIRS = {"media"}
html_files = []
for dp, dn, fn in os.walk(DOCS):
    for f in fn:
        if f.endswith(".html"): html_files.append(os.path.join(dp, f))
html_files.sort()
RTL = {"yi"}
LANGS = ["en","ro","fr","it","es","pt","de","hu","sq","hy","bg","hr","cs","el","yi","ru","mk","pl","rmy","sr","sk","tt","tr","uk","rue","eo","la"]

class P(HTMLParser):
    def __init__(s):
        super().__init__(); s.title = ""; s._t = False; s.idl = []; s.refs = []; s.links = []; s.hreflang = {}; s.imgs = []; s.meta = []; s.html = {}; s.ids = set(); s.scripts = []; s.videos = []
    def handle_data(s, d):
        if s._t: s.title += d
    def handle_endtag(s, t):
        if t == "title": s._t = False
    def handle_starttag(s, t, a):
        a = dict(a)
        if t == "title": s._t = True
        if "id" in a: s.ids.add(a["id"]); s.idl.append(a["id"])
        for k in ("aria-labelledby", "aria-controls", "aria-describedby"):
            if a.get(k): s.refs += [(k, x) for x in a[k].split()]
        if t == "html": s.html = a
        if t == "a" and a.get("href"): s.links.append(a["href"])
        if t == "link" and a.get("href"):
            if a.get("rel") == "alternate" and a.get("hreflang"): s.hreflang[a["hreflang"]] = a["href"]
            elif a.get("rel") in ("icon", "apple-touch-icon", "manifest", "stylesheet"): s.links.append(a["href"])
        if t in ("img", "source", "video", "audio") and a.get("src"):
            s.links.append(a["src"])
            if t == "img": s.imgs.append(a)
        if t == "video":
            s.videos.append(a)
            if a.get("poster"): s.links.append(a["poster"])
        if t == "script":
            if a.get("src"): s.links.append(a["src"])
        if t == "meta": s.meta.append(a)

def resolve(path, href):
    u = urlsplit(href)
    if u.scheme in ("http", "https"):
        if not (href.startswith(BASE.rstrip("/")) or href.startswith("https://chiuta.github.io/PolyTabletop")): return None
        p = u.path
        if href.startswith("https://chiuta.github.io/PolyTabletop"): p = p[len("/PolyTabletop"):]
        t = os.path.join(DOCS, unquote(p).lstrip("/"))
    elif u.scheme or href.startswith("//"): return None
    elif not u.path: return path
    elif u.path.startswith("/"): t = os.path.join(DOCS, unquote(u.path).lstrip("/"))
    else: t = os.path.join(os.path.dirname(path), unquote(u.path))
    t = os.path.normpath(t)
    if os.path.isdir(t): t = os.path.join(t, "index.html")
    return t

parsed = {}
for f in html_files:
    rel = os.path.relpath(f, DOCS)
    p = P()
    try: p.feed(open(f, encoding="utf-8").read())
    except Exception as e: err(f"{rel}: parse {e}"); continue
    parsed[f] = p
    if rel.startswith("media" + os.sep) and False: continue
    for h in p.links:
        t = resolve(f, h)
        if t is None: continue
        if not os.path.exists(t): err(f"{rel}: broken link {h}"); continue
        u = urlsplit(h)
        if u.fragment and t.endswith(".html") and t in parsed and u.fragment not in parsed[t].ids and t == f:
            err(f"{rel}: missing anchor #{u.fragment}")
    lang = p.html.get("lang")
    if not lang: err(f"{rel}: <html> without lang")
    elif lang.split("-")[0] not in LANGS: err(f"{rel}: bad lang {lang}")
    d = p.html.get("dir")
    if lang in RTL and d != "rtl": err(f"{rel}: lang={lang} without dir=rtl")
    if lang and lang not in RTL and d == "rtl": err(f"{rel}: dir=rtl on ltr language")
    for im in p.imgs:
        if not (im.get("alt") or "").strip(): err(f"{rel}: img without (non-empty) alt {im.get('src')}")
    for v in p.videos:
        if not (v.get("aria-label") or "").strip(): err(f"{rel}: video without aria-label")
    if not p.title.strip(): err(f"{rel}: empty <title>")
    dups = {i for i in p.idl if p.idl.count(i) > 1}
    if dups: err(f"{rel}: duplicate ids {sorted(dups)[:3]}")
    for k, x in p.refs:
        if x not in p.ids: err(f"{rel}: {k} -> missing id {x}")
    if not rel.startswith("media") and not any(m.get("name") == "description" and m.get("content", "").strip() for m in p.meta):
        err(f"{rel}: no meta description")
    mv = [m for m in p.meta if m.get("name") == "viewport"]
    if not mv: err(f"{rel}: no viewport")
    if not any(m.get("http-equiv", "").lower() == "content-security-policy" for m in p.meta):
        err(f"{rel}: no CSP meta")

# hreflang reciprocity: every page with alternates must be listed by each target (self + x-default included)
def key(h):
    u = urlsplit(h); return (u.path, u.query)
for f, p in parsed.items():
    rel = os.path.relpath(f, DOCS)
    for l, h in p.hreflang.items():
        if "?" in h: err(f"{rel}: hreflang {l} points to a non-canonical ?query URL {h}")
    if len(p.hreflang) < 2: continue
    langs = [l for l in p.hreflang if l != "x-default"]
    if sorted(langs) != sorted(LANGS): err(f"{rel}: hreflang set != 27 languages ({len(langs)})")
    if "x-default" not in p.hreflang: err(f"{rel}: no x-default")
    for l, h in p.hreflang.items():
        t = resolve(f, h)
        if t is None: continue
        if not os.path.exists(t): err(f"{rel}: hreflang {l} target missing {h}"); continue
        if t in parsed and t != f:
            back = parsed[t].hreflang
            if not back or not any(resolve(t, bh) == f for bh in back.values()):
                err(f"{rel}: hreflang {l} -> {h} not reciprocal")

# sitemap
sm = os.path.join(DOCS, "sitemap.xml")
locs = set()
if os.path.exists(sm):
    ns = {"s": "http://www.sitemaps.org/schemas/sitemap/0.9"}
    top = ET.parse(sm).getroot()
    if not top.tag.endswith("sitemapindex"): err("sitemap.xml is not a sitemap index")
    kids = [x.find("s:loc", ns).text.strip() for x in top.findall("s:sitemap", ns)]
    if len(kids) < 2: err("sitemap index: fewer than 2 children")
    roots = []
    for k in kids:
        t = resolve(os.path.join(DOCS, "x"), k)
        if not t or not os.path.exists(t): err(f"sitemap index: child 404 {k}"); continue
        if os.path.getsize(t) >= 5 * 1024 * 1024: err(f"{k}: >= 5 MB")
        r_ = ET.parse(t).getroot(); roots.append(r_)
        if len(r_.findall("s:url", ns)) >= 10000: err(f"{k}: >= 10000 urls")
    for root in roots:
        for u in root.findall("s:url", ns):
            loc = u.find("s:loc", ns).text.strip()
            if loc in locs: err(f"sitemap: duplicate {loc}")
            locs.add(loc)
            t = resolve(os.path.join(DOCS, "x"), loc)
            if t and not os.path.exists(t): err(f"sitemap: 404 {loc}")
        for im in root.iter("{http://www.google.com/schemas/sitemap-image/1.1}loc"):
            t = resolve(os.path.join(DOCS, "x"), im.text.strip())
            if t and not os.path.exists(t): err(f"sitemap: image 404 {im.text}")
    want = set()
    for f in html_files:
        rel = os.path.relpath(f, DOCS).replace(os.sep, "/")
        if rel.startswith("jocuri/") and rel.count("/") == 1: want.add(BASE + rel)
        if rel.startswith("jocuri/cat/"): want.add(BASE + rel)
    miss = [w for w in want if w not in locs and w[:-len("index.html")] not in locs] if want else []
    for w in sorted(miss)[:20]: err(f"sitemap: missing page {w}")
    # hreflang reciprocal inside the sitemap: every <url> lists the 27 languages + x-default
    XH = "{http://www.w3.org/1999/xhtml}link"
    for root in roots:
        for u in root.findall("s:url", ns):
            hl = sorted(a.get("hreflang") for a in u.findall(XH))
            lc = u.find('s:loc', ns).text
            landing = re.fullmatch(re.escape(BASE) + r"(\w+/)?", lc) is not None   # / and /<lang>/ carry the 27 + x-default alternates; JS-switched pages carry none
            if hl != (sorted(LANGS + ["x-default"]) if landing else []): err(f"sitemap: {lc} hreflang set"); break
            if any("?" in (a.get("href") or "") for a in u.findall(XH)): err(f"sitemap: {lc} non-canonical ?lang= alternate"); break
    rb = open(os.path.join(DOCS, "robots.txt"), encoding="utf-8").read()
    if "Sitemap: " + BASE + "sitemap.xml" not in rb or "Disallow: /\n" in rb: err("robots.txt: must point at the sitemap index and not block the site")
    # no stale sitemap files, none unreferenced
    on_disk = sorted(f for f in os.listdir(DOCS) if re.fullmatch(r"sitemap-.*\.xml", f))
    if on_disk != sorted(os.path.basename(k) for k in kids): err("sitemap: files on disk != index")
else: err("no sitemap.xml")

# JSON validity
for dp, dn, fn in os.walk(DOCS):
    for f in fn:
        if f.endswith(".json") or f.endswith(".webmanifest"):
            p = os.path.join(dp, f)
            try: json.load(open(p, encoding="utf-8"))
            except Exception as e: err(f"{os.path.relpath(p, DOCS)}: invalid JSON {e}")

# tutorials: all games x 27 languages
games = sorted(os.path.basename(f)[:-5] for f in html_files if os.path.dirname(f) == os.path.join(DOCS, "jocuri") and not f.endswith("index.html"))
tdir = os.path.join(DOCS, "play")
if os.path.exists(os.path.join(tdir, "tutorials.json")):
    meta = json.load(open(os.path.join(tdir, "tutorials.json"), encoding="utf-8"))
    for l in LANGS:
        pth = os.path.join(tdir, f"tut_{l}.json")
        if not os.path.exists(pth): err(f"missing tut_{l}.json"); continue
        d = json.load(open(pth, encoding="utf-8"))
        if l == "en":
            miss = [g for g in games if g not in d]
            if miss: err(f"tut_en.json: {len(miss)} games missing e.g. {miss[:3]}")
        for g, lv in d.items():
            for k in ("eli5", "eli10"):
                steps = lv.get(k, [])
                if l == "en" and not steps: err(f"tut_{l}[{g}].{k} empty")
                for i, s in enumerate(steps):
                    if not (isinstance(s, list) and len(s) == 2 and isinstance(s[1], str) and s[1].strip()):
                        err(f"tut_{l}[{g}].{k}[{i}] malformed"); break
                    if l == "en":
                        im = os.path.join(DOCS, "jocuri", "img", g, f"s{s[0]}.svg")
                        if not os.path.exists(im): err(f"tut image missing {g}/s{s[0]}.svg"); break
        if l != "en":
            en = json.load(open(os.path.join(tdir, "tut_en.json"), encoding="utf-8"))
            for g, lv in d.items():
                for k in ("eli5", "eli10"):
                    if k in lv and len(lv[k]) != len(en.get(g, {}).get(k, [])):
                        err(f"tut_{l}[{g}].{k}: step count differs from en"); break

# unsafe DOM sinks in the browser app: every innerHTML interpolation must go through esc()
pi = open(os.path.join(DOCS, "play", "index.html"), encoding="utf-8").read()
for m in re.finditer(r"innerHTML\s*=([^;\n]*)", pi):
    for v in re.findall(r"\$\{([^}]*)\}", m.group(1)):
        if not re.match(r"^(esc\(|i\b|l\b|String\(|\d)", v.strip()) and "esc(" not in v:
            err(f"play/index.html: unescaped ${{{v}}} in innerHTML")
if "try{" not in pi.split("const qs=")[1][:400]: pass

# ---- 404, security.txt, humans.txt
import subprocess, shutil
def _read(rel):
    try: return open(os.path.join(DOCS, rel), encoding="utf-8").read()
    except OSError: err(f"missing {rel}"); return ""
t404 = _read("404.html")
if t404:
    if 'name="robots" content="noindex' not in t404: err("404.html: not noindex")
    if re.search(r'(?:href|src|action)="(?!/|https?:|#)[^"]', t404): err("404.html: relative URL (must work from any depth)")
    for need in ('href="/"', 'href="/play/"', 'href="/jocuri/"', 'type="search"'):
        if need not in t404: err(f"404.html: missing {need}")
    m = re.search(r"<script>\n(.*?)\n</script>", t404, re.S)
    if not m: err("404.html: no script")
    elif shutil.which("node"):
        harness = ('const src=process.argv[1];let els={};const mk=()=>({textContent:"",href:"",addEventListener(){},value:""});'
                   'const document={documentElement:{},title:"",getElementById:i=>els[i]||(els[i]=mk())};'
                   'function run(langs,stored){els={};document.documentElement={};const navigator={languages:langs,language:langs[0]};'
                   'const localStorage={getItem:k=>stored&&k==="pt-lang"?stored:null};new Function("document","navigator","localStorage",src)(document,navigator,localStorage);'
                   'return [document.documentElement.lang,document.documentElement.dir,els.t.textContent,els.lp.href]}'
                   'const out={ro:run(["ro-RO","en"]),yi:run(["yi"]),pt:run(["xx","pt-BR"]),en:run(["xx","zz"]),la:run(["de"],"la"),all:[]};'
                   'console.log(JSON.stringify(out))')
        r = subprocess.run(["node", "-e", harness, m.group(1)], capture_output=True, text=True)
        if r.returncode: err("404.html script: " + r.stderr[:200])
        else:
            o = json.loads(r.stdout)
            if o["ro"][0] != "ro" or o["yi"][:2] != ["yi", "rtl"] or o["pt"][0] != "pt" or o["en"][0] != "en" or o["la"][0] != "la": err(f"404.html: language detection {o}")
            if o["ro"][3] != "/play/?lang=ro": err(f"404.html: play link {o['ro'][3]}")
            if len({v[2] for v in (o["ro"], o["yi"], o["pt"], o["en"], o["la"])}) != 5: err("404.html: titles not localized")
sec = _read(".well-known/security.txt")
for k in ("Contact: mailto:alexio@trom.tf", "Expires: ", "Canonical: " + BASE + ".well-known/security.txt", "Preferred-Languages:"):
    if sec and k not in sec: err(f"security.txt: missing {k}")
if sec and not re.search(r"^Expires: \d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$", sec, re.M): err("security.txt: Expires format")
hum = _read("humans.txt")
for k in ("alexio@trom.tf", "https://github.com/chiuta/PolyTabletop", BASE):
    if hum and k not in hum: err(f"humans.txt: missing {k}")

# ---- item 3: Open Graph / Twitter / JSON-LD / manifest
import struct
OGLOC = {"en": "en_US", "ro": "ro_RO", "fr": "fr_FR", "de": "de_DE", "yi": "yi_DE", "la": "la_VA"}
def meta_of(p, key):
    return [m.get("content", "") for m in p.meta if m.get("property") == key or m.get("name") == key]
def png_wh(path):
    try:
        with open(path, "rb") as fh: h = fh.read(24)
        return struct.unpack(">II", h[16:24]) if h[:8] == b"\x89PNG\r\n\x1a\n" else None
    except OSError: return None
for f, p in parsed.items():
    rel = os.path.relpath(f, DOCS).replace(os.sep, "/")
    if rel == "404.html" or rel.startswith("media/") or rel.startswith("play/"): continue
    for k in ("og:title", "og:description", "og:image", "og:locale", "twitter:title", "twitter:description", "twitter:image"):
        if not any(v.strip() for v in meta_of(p, k)): err(f"{rel}: missing {k}")
    if meta_of(p, "twitter:card") != ["summary_large_image"]: err(f"{rel}: twitter:card != summary_large_image")
    for im in meta_of(p, "og:image"):
        wh = png_wh(os.path.join(DOCS, im.replace(BASE, "")))
        if wh != (1200, 630): err(f"{rel}: og:image {im} is not a 1200x630 png ({wh})")
for l in LANGS:
    f = os.path.join(DOCS, l, "index.html")
    if f not in parsed: err(f"missing landing {l}"); continue
    p = parsed[f]
    title = p.title.strip()
    if meta_of(p, "og:title") != [title] or meta_of(p, "twitter:title") != [title]: err(f"{l}/: og/twitter title != <title>")
    desc = [m["content"] for m in p.meta if m.get("name") == "description"]
    if meta_of(p, "og:description") != desc or meta_of(p, "twitter:description") != desc: err(f"{l}/: og/twitter description != meta description")
    loc = meta_of(p, "og:locale")
    if len(loc) != 1 or not re.fullmatch(r"[a-z]{2,3}_[A-Z]{2}", loc[0]) or (l in OGLOC and loc[0] != OGLOC[l]): err(f"{l}/: og:locale {loc}")
    alt = [m["content"] for m in p.meta if m.get("property") == "og:locale:alternate"]
    if len(alt) != 26 or len(set(alt)) != 26 or (loc and loc[0] in alt): err(f"{l}/: og:locale:alternate ({len(alt)})")
    raw = open(f, encoding="utf-8").read()
    lds = re.findall(r'<script type="application/ld\+json">(.*?)</script>', raw, re.S)
    types = set()
    for x in lds:
        try: o = json.loads(x)
        except Exception as e: err(f"{l}/: bad JSON-LD {e}"); continue
        for n in o.get("@graph", [o]): types.add(n.get("@type"))
        for n in o.get("@graph", [o]):
            if n.get("@type") == "WebSite":
                tg = n.get("potentialAction", {}).get("target", {}).get("urlTemplate", "")
                if tg != BASE + "jocuri/?q={search_term_string}": err(f"{l}/: SearchAction target {tg}")
    if not {"WebSite", "SoftwareApplication", "Organization"} <= types: err(f"{l}/: JSON-LD types {types}")
mf = json.load(open(os.path.join(DOCS, "manifest.webmanifest"), encoding="utf-8"))
for k in ("lang", "id", "categories", "shortcuts", "screenshots", "icons", "name"):
    if not mf.get(k): err(f"manifest: missing {k}")
if "games" not in mf.get("categories", []): err("manifest: categories without games")
if len(mf.get("screenshots", [])) < 2: err("manifest: fewer than 2 screenshots")
for it in mf.get("screenshots", []) + [i for sc in mf.get("shortcuts", []) for i in sc.get("icons", [])] + mf.get("icons", []):
    if not os.path.isfile(os.path.join(DOCS, it["src"])): err(f"manifest: {it['src']} missing")
for it in mf.get("screenshots", []):
    if "x".join(map(str, png_wh(os.path.join(DOCS, it["src"])) or ())) != it["sizes"]: err(f"manifest: screenshot size {it['src']}")
for sc in mf.get("shortcuts", []):
    if not os.path.exists(os.path.join(DOCS, sc["url"])): err(f"manifest: shortcut {sc['url']}")
if not any(i.get("purpose") == "maskable" for i in mf.get("icons", [])): err("manifest: no maskable icon")
if {"play/", "jocuri/"} - {sc["url"] for sc in mf.get("shortcuts", [])}: err("manifest: shortcuts must be play/ and jocuri/")
for ck in "abstract cards strategy party dice classic family minis coop tcg deduction words kids rpg".split():
    if png_wh(os.path.join(DOCS, "og", ck + ".png")) != (1200, 630): err(f"og/{ck}.png missing/not 1200x630")

# ---- item 4: pagini mici, date la cerere, pagini de categorie crawlabile
for rel_ in ("index.html", "jocuri/index.html"):
    n_ = os.path.getsize(os.path.join(DOCS, rel_))
    if n_ >= 150000: err(f"{rel_}: {n_} B (>= 150 KB)")
CK14 = "classic abstract family strategy party coop cards minis tcg dice deduction words kids rpg".split()
gl = json.load(open(os.path.join(DOCS, "data", "games.json"), encoding="utf-8"))
if len(gl) != len(games) or sorted(g[0] for g in gl) != games: err(f"data/games.json != game pages ({len(gl)} vs {len(games)})")
rk_ = json.load(open(os.path.join(DOCS, "data", "rank.json"), encoding="utf-8"))
if len(rk_.get("R", {})) != 21 or any(len(v) != 100 for v in rk_.get("R", {}).values()): err("data/rank.json: 21 lists x 100 expected")
home_raw = _read("index.html")
if re.search(r"const (GAMES|RANK)=\[?\{?\[\{", home_raw) or len(home_raw) > 150000: err("index.html still embeds the big data")
bycat = {}
for lang_ in LANGS:
    try: L = json.load(open(os.path.join(DOCS, "jocuri", "list", lang_ + ".json"), encoding="utf-8"))
    except Exception as e: err(f"jocuri/list/{lang_}.json: {e}"); continue
    if lang_ == "en":
        for g in L["g"]: bycat.setdefault(L["c"][g[1]], []).append(g[0])
    if sorted(g[0] for g in L["g"]) != games or any(not isinstance(g[3], str) or not g[3].strip() or g[1] >= len(L["c"]) for g in L["g"]): err(f"jocuri/list/{lang_}.json: bad content")
    if os.path.getsize(os.path.join(DOCS, "jocuri", "list", lang_ + ".json")) > 100000: err(f"jocuri/list/{lang_}.json > 100 KB")
seen_ = []
for ck in CK14:
    f = os.path.join(DOCS, "jocuri", "cat", ck + ".html")
    raw = _read(f"jocuri/cat/{ck}.html")
    ids_ = re.findall(r'<a class="n" href="\.\./([^"]+)\.html" data-lk data-id="\1"', raw)
    seen_ += ids_
    if sorted(ids_) != sorted(bycat.get(ck, [])) or not ids_: err(f"jocuri/cat/{ck}.html: lists {len(ids_)} games, expected {len(bycat.get(ck, []))}")
    if f in parsed:
        p = parsed[f]
        for tag in ("<main", "<nav", "<header", "<footer"):
            if tag not in raw: err(f"jocuri/cat/{ck}.html: no {tag}")
        if raw.count("<h1") != 1: err(f"jocuri/cat/{ck}.html: h1 count")
        if "noindex" in raw: err(f"jocuri/cat/{ck}.html: noindex")
    else: err(f"jocuri/cat/{ck}.html not parsed")
    if f"{BASE}jocuri/cat/{ck}.html" not in locs: err(f"sitemap: missing cat page {ck}")
if sorted(seen_) != games: err("category pages do not partition the games exactly once")
jx = _read("jocuri/index.html")
if jx.count('class="cs"') != 14 or jx.count("<h1") != 1 or "<main" not in jx or "<nav" not in jx: err("jocuri/index.html: static category sections / landmarks")
for ck in CK14:
    if f'href="cat/{ck}.html"' not in jx: err(f"jocuri/index.html: no link to cat/{ck}.html")
for l in LANGS:   # numarul de jocuri din paginile de aterizare = numarul real (regresie: 0 cand index.html nu mai contine lista)
    raw = _read(f"{l}/index.html")
    if not re.search(r"(?<!\d)%d(?!\d)" % len(games), raw.split("</head>")[0]) : err(f"{l}/index.html: head does not mention {len(games)} games")
    if re.search(r"(?<![\d.])0 (?:playable|jeux|giochi|Spiele)", raw): err(f"{l}/index.html: '0 games'")

# n4 round 2: RTL-safe hidden elements (left:-9999px makes an RTL page scroll 10000 px sideways), mobile overflow guards, bounded SW cache
for f in html_files:
    rel = os.path.relpath(f, DOCS).replace(os.sep, "/")
    if rel.startswith("media/"): continue
    raw_ = open(f, encoding="utf-8").read()
    if "left:-9999px" in raw_: err(f"{rel}: left:-9999px (use inset-inline-start; RTL pages become 10000 px wide)")
gp = _read("jocuri/chess.html")
if "grid-template-columns:max-content" in gp or "grid-template-columns:minmax(0,1fr)" not in gp: err("game page: .opts grid can overflow narrow screens (long --lang list)")
if "pre{overflow-x:auto" not in _read("assets/land.css") or "assets/land.css" not in _read("de/index.html"): err("landing page: <pre> must scroll instead of widening the page")
_sw = _read("sw.js")
if "MAX_ENTRIES" not in _sw or "trim(c)" not in _sw: err("sw.js: runtime cache is unbounded")

# ---- game pages: the game first (Play tab + engine host), tabs, previous / next at the top AND at the bottom (catalog order, wrap), shared player files
cat_order = [g[0] for g in gl]            # docs/data/games.json = catalog order
NG_ = len(cat_order)
nxt_ = {}
EMB = os.path.join(DOCS, "jocuri", "embed")
for fn_ in ("game.js", "player.js", "engine.js", "dom.js", "icons.js", "lang.js", "player.css", "panels.css"):
    if not os.path.isfile(os.path.join(EMB, fn_)): err(f"jocuri/embed/{fn_} missing")
for l_ in LANGS:
    try: ej = json.load(open(os.path.join(EMB, "i18n", l_ + ".json"), encoding="utf-8"))
    except Exception as e: err(f"jocuri/embed/i18n/{l_}.json: {e}"); continue
    if any(not isinstance(v, str) or not v.strip() for v in ej.values()) or len(ej) < 40: err(f"jocuri/embed/i18n/{l_}.json: empty values / too few keys")
    if "{n}" not in ej.get("pass", ""): err(f"jocuri/embed/i18n/{l_}.json: 'pass' lost its {{n}}")
for i_, gid in enumerate(cat_order):
    raw = _read(f"jocuri/{gid}.html"); w_ = f"jocuri/{gid}.html"
    pv_, nx_ = cat_order[(i_ - 1) % NG_], cat_order[(i_ + 1) % NG_]
    nxt_[gid] = nx_
    ln = re.findall(r'<a rel="(prev|next)" href="([^"]+)\.html" data-lk>', raw)
    if ln != [("prev", pv_), ("next", nx_)] * 2: err(f"{w_}: prev/next links {ln[:4]} != top+bottom {pv_}/{nx_}")
    if raw.count('class="gpn gpn-top"') != 1 or raw.count('class="gpn gpn-bot"') != 1: err(f"{w_}: prev/next nav not once at the top and once at the bottom")
    if raw.find('class="gpn gpn-top"') > raw.find('id="gp-host"') or raw.find('id="gp-host"') > raw.find('class="gpn gpn-bot"'): err(f"{w_}: order is not nav-top, game, nav-bottom")
    if re.findall(r'<link rel="(prev|next)" href="([^"]+)\.html">', raw) != [("prev", pv_), ("next", nx_)]: err(f"{w_}: <link rel=prev/next>")
    if f'data-gt="{pv_}"' not in raw or f'data-gt="{nx_}"' not in raw: err(f"{w_}: neighbour titles not translatable")
    tabs_ = re.findall(r'<button type="button" role="tab" id="tb-(\w+)" data-k="\1" aria-controls="pn-\1" aria-selected="(true|false)" tabindex="(0|-1)"', raw)
    ks_ = [t[0] for t in tabs_]
    if ks_[:2] != ["play", "rules"] or ks_[-1] != "info" or len(set(ks_)) != len(ks_) or not 3 <= len(ks_) <= 5: err(f"{w_}: tabs {ks_}")
    if [t[0] for t in tabs_ if t[1] == "true"] != ["play"] or [t[0] for t in tabs_ if t[2] == "0"] != ["play"]: err(f"{w_}: Play must be the only selected / tabbable tab")
    for k_ in ks_:
        if not re.search(r'<div class="gpanel[^"]*" id="pn-%s" role="tabpanel" aria-labelledby="tb-%s">' % (k_, k_), raw): err(f"{w_}: panel pn-{k_}")
    if raw.count('class="gtabs" role="tablist"') != 1 or raw.count("<h1") != 1: err(f"{w_}: tablist / h1 count")
    if not re.search(r'<div class="gp-host" id="gp-host" data-g="%s" data-state="loading">' % re.escape(gid), raw): err(f"{w_}: engine host")
    if raw.count('<script type="module" src="embed/game.js"></script>') != 1: err(f"{w_}: game.js script")
    if "'wasm-unsafe-eval'" not in raw: err(f"{w_}: CSP without wasm-unsafe-eval (the engine runs on this page)")
    for need in ('id="rules"', 'id="tu"', 'id="media"', 'id="rank"', 'id="cli"'):
        if raw.find(need) < raw.find('id="gp-host"') and need in raw: err(f"{w_}: {need} before the game")
    if i_ % 50 == 0:
        for u_ in re.findall(r'<link rel="modulepreload" href="([^"]+)"', raw):
            if "play/pkg/" in u_: continue
            if not os.path.isfile(os.path.normpath(os.path.join(DOCS, "jocuri", u_))): err(f"{w_}: modulepreload {u_} missing")
cur_, seen_c = cat_order[0], set()
while cur_ not in seen_c: seen_c.add(cur_); cur_ = nxt_[cur_]
if len(seen_c) != NG_ or cur_ != cat_order[0]: err(f"next links are not one cycle through all {NG_} games ({len(seen_c)})")
# the lists / categories keep the old behaviour and no wasm-unsafe-eval
if "'wasm-unsafe-eval'" in _read("jocuri/index.html") or "'wasm-unsafe-eval'" in _read("jocuri/cat/chess.html" if os.path.exists(os.path.join(DOCS, "jocuri/cat/chess.html")) else "jocuri/cat/abstract.html"): err("list/category pages must not allow wasm-unsafe-eval")

if ERR:
    import collections
    kinds = collections.Counter(re.sub(r"^\S+?: ", "", re.sub(r"[0-9]+", "N", e))[:60] for e in ERR)
    print("\n".join(ERR[:60])); print("--- by kind:"); [print(f"{n:6d} {k}") for k, n in kinds.most_common(25)]
    print(f"FAIL: {len(ERR)} errors"); sys.exit(1)
print(f"OK: {len(html_files)} html pages, {len(locs)} sitemap urls, {len(games)} games")
