#!/usr/bin/env python3 -I
"""Generează paginile individuale docs/jocuri/<id>.html (N) + docs/jocuri/index.html, docs/sitemap.xml (index) + sitemap-pages.xml + sitemap-games-<n>.xml, docs/robots.txt și docs/sw.js.
Doar biblioteca standard. Rulare din rădăcina depozitului:  python3 -I tools/site/gen_pages.py [--docs DIR]
Media (docs/media/<id>/...) se decid după existența fișierelor la rulare: regenerați paginile după ce apar capturile."""
import re, json, glob, os, sys, struct, html as H
root = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
docs = f'{root}/docs'
if '--docs' in sys.argv:
    docs = os.path.abspath(sys.argv[sys.argv.index('--docs') + 1])
sys.path.insert(0, f'{root}/tools/site')
import ui_i18n, tutorial_data
from site_common import og_block, ld_site, LASTMOD, media_img, image_size, EMBED_PRELOAD
UI, LANGS = ui_i18n.UI, ui_i18n.LANGS
from site_common import SITE
GH = 'https://github.com/chiuta/PolyTabletop/blob/main/docs/reguli/'
esc = H.escape

# ---------- tutoriale „Explicat simplu” (ELI5/ELI10); tolerant: jocurile fără date nu primesc secțiunea
TUT, TUT_TR = tutorial_data.load(root)
_dims = {}
def svg_dims(gid, snap):
    """(width, height) din antetul docs/jocuri/img/<id>/s<snap>.svg sau None dacă lipsește."""
    k = (gid, snap)
    if k not in _dims:
        try:
            h = open(f'{docs}/jocuri/img/{gid}/s{snap}.svg', encoding='utf8').read(400)
            m = re.search(r'width="([\d.]+)" height="([\d.]+)"', h)
            _dims[k] = (int(float(m.group(1))), int(float(m.group(2)))) if m else (560, 420)
        except OSError:
            _dims[k] = None
    return _dims[k]

# ---------- date
src = open(f'{root}/polytabletop-games/src/lib.rs', encoding='utf8').read()
hot = set(re.findall(r'"([^"]+)"', re.search(r'pub const HOTSEAT_SAFE: &\[&str\] = &\[(.*?)\];', src, re.S).group(1)))
src = src[src.index('fn playable_base()'):] + ''.join(open(f'{root}/polytabletop-games/src/{r}.rs', encoding='utf8').read() for r in ('q6_reg', 'b1_reg'))
games = re.findall(r'id: "([^"]+)",\s*title: "([^"]*)",\s*category: "([^"]*)"', src)
assert len(games) >= 240, len(games)
au = open(f'{root}/polytabletop-games/tests/a1_viewer_audit.rs', encoding='utf8').read()
def arr(name):
    return set(re.findall(r'"([^"]+)"', re.search(r'const %s: &\[&str\] = &\[(.*?)\];' % name, au, re.S).group(1)))
god, nohid = arr('SOLO_GOD'), arr('NO_HIDDEN')
CATS = ['Abstract', 'Cărți', 'Strategie', 'Party', 'Zaruri', 'Clasic', 'Familie', 'Miniaturi', 'Cooperativ', 'TCG', 'Deducție', 'Cuvinte', 'Copii', 'Rol (RPG)']
CK = dict(zip(CATS, ['abstract', 'cards', 'strategy', 'party', 'dice', 'classic', 'family', 'minis', 'coop', 'tcg', 'deduction', 'words', 'kids', 'rpg']))
tsv = {}
for f in sorted(glob.glob(f'{root}/polytabletop-games/data/i18n/titles_*.tsv')):
    for l in open(f, encoding='utf8'):
        if l.startswith('#') or not l.strip():
            continue
        p = l.rstrip('\n').split('\t')
        if len(p) >= 4 and p[1] in LANGS:
            tsv[(p[0], p[1])] = (p[2], p[3])
en_t = dict(l.rstrip('\n').split('\t') for l in open(f'{root}/tools/site/en_titles.tsv', encoding='utf8') if l.strip())
rk = json.load(open(f'{root}/tools/site/data/rankings.json', encoding='utf8'))['lists']
LNAME = {lid: f'rk_t_{lid}' for lid in rk}
pos = {}
for lid, L in rk.items():
    for x in L:
        if x['g']:
            pos.setdefault(x['g'], []).append((lid, x['r'], x['n'], x['s']))
# topurile pe categorii: id „c-<categorie>”
for ck_, L in json.load(open(f'{root}/tools/site/data/rankings.json', encoding='utf8'))['cat_lists'].items():
    for x in L:
        if x['g']:
            pos.setdefault(x['g'], []).append(('c-' + ck_, x['r'], x['n'], x['s']))
G = {}
for gid, ro, cat in games:
    titles, rules = {}, {}
    for lg in LANGS:
        t, r = tsv.get((gid, lg), (None, None))
        if lg == 'ro': t = t or ro
        if lg == 'en': t = t or en_t.get(gid) or gid
        titles[lg] = t or en_t.get(gid) or gid
        rules[lg] = r or ''
    G[gid] = {'id': gid, 'cat': CK[cat], 'titles': titles, 'rules': rules}
def compact(d):
    o = {'en': d['en']}
    for lg in LANGS[1:]:
        if d[lg] and d[lg] != d['en']: o[lg] = d[lg]
    return o

def ai_info(gid):
    f = f'{root}/docs/reguli/{gid}.md'
    if not os.path.exists(f): return None
    m = re.search(r'^Stil AI în cod: (.*)$', open(f, encoding='utf8').read(), re.M)
    if not m: return None
    s = m.group(1)
    a = re.search(r'adâncire iterativă și buget de timp \((\d+) ms, adâncime maximă (\d+)\)', s)
    if a: return ('pg_ai_abt', {'ms': int(a.group(1)), 'd': int(a.group(2))})
    a = re.search(r'alpha-beta cu adâncime fixă (\d+)', s)
    if a: return ('pg_ai_ab', {'d': int(a.group(1))})
    if 'MCTS' in s: return ('pg_ai_mcts', {})
    return None

def load_json(p):
    try: return json.load(open(p, encoding='utf8'))
    except Exception: return {}
man_cli = load_json(f'{docs}/media/manifest.json')
man_gui = load_json(f'{docs}/media/gui_manifest.json')

def png_size(p):
    try:
        with open(p, 'rb') as f:
            h = f.read(24)
        if h[:8] == b'\x89PNG\r\n\x1a\n': return struct.unpack('>II', h[16:24])
    except Exception: pass
    return None

STYLE = re.search(r'<style>\n(.*?)</style>', open(f'{root}/tools/site/template.html', encoding='utf8').read(), re.S).group(1)
_DROP = ('.hero', '.sq1', '.pc-l', '.goboard', '.st-b', '.hx1', '.wood', '.die{', '.card{', '.hero-art', '@keyframes float', '@media (prefers-reduced-motion:no-preference){.hero-art', '.stats', '.tag{', '.lead{', '.cta{', '.bd', '.rk-', '.leg', '.cards{', '.card-b', '#glist', '.btn.', '.btn{', '.btn:', '@media(min-width:880px){.hero', '.two', '.demo', '.filters', '.chip', '.count')
STYLE = '\n'.join(l for l in STYLE.split('\n') if not l.startswith(_DROP) or l.startswith('.filters') or l.startswith('.chip') or l.startswith('.count'))
for _v in ('sq1', 'sq2', 'frame', 'pcl', 'pcd', 'pcs', 'go', 'goline', 'stb', 'stw', 'hx1', 'hx2', 'hx3', 'wood', 'pit', 's0', 's1', 's2', 'die', 'pip', 'card', 'ink', 'ink2', 'bd1b', 'bd1t', 'bd2b', 'bd2t', 'bd3b', 'bd3t', 'bd4b', 'bd4t', 'bd5b', 'bd5t'):
    STYLE = re.sub(r'(?<=[;{\n])--%s:[^;}\n]*;?' % _v, '', STYLE)
STYLE = re.sub(r';\}', '}', STYLE)
STYLE = '\n'.join(l.strip() for l in STYLE.split('\n') if l.strip())
STYLE += """
.bc a{min-height:0;padding:0;display:inline;line-height:inherit}.bc{padding:1rem 0 .2rem;font-size:.95rem}.bc ol{list-style:none;display:flex;flex-wrap:wrap;gap:.2rem .5rem;margin:0;padding:0}
.bc li+li::before{content:"›";margin-right:.5rem;color:var(--mut)}
article{padding-bottom:2rem}article section{padding:1.6rem 0}article section:first-of-type{border-top:0}
.pg-h1{font-size:clamp(2rem,6vw,3rem);letter-spacing:-.02em;margin:.2rem 0 .6rem}
.rules{font-size:1.05rem;max-width:75ch}
.opts{display:grid;grid-template-columns:minmax(0,1fr);gap:.4rem;margin:.6rem 0}.opts dt{overflow-wrap:anywhere;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-weight:700}.opts dd{margin:0 0 .5rem;color:var(--mut)}
@media(min-width:700px){.opts{grid-template-columns:fit-content(24rem) minmax(0,1fr);gap:.3rem 1.2rem}.opts dd{margin:0}}
.gal{display:grid;gap:.8rem;grid-template-columns:repeat(auto-fit,minmax(min(100%,17rem),1fr));margin:.8rem 0;padding:0;list-style:none}
.gal img{width:100%;height:auto;display:block;border-radius:10px;border:1px solid var(--line);background:#111}
video{width:100%;max-width:960px;height:auto;display:block;border-radius:10px;background:#111;margin:.8rem 0}
.pn{display:flex;flex-wrap:wrap;gap:.8rem;justify-content:space-between;border-top:1px solid var(--line);padding-top:1.2rem}
.pn a{display:inline-flex;flex-direction:column;min-height:44px;padding:.5rem .9rem;border:1px solid var(--line);background:var(--surf);border-radius:10px;text-decoration:none}
.pn a:hover{border-color:var(--acc)}.pn small{color:var(--mut)}
.pg-tbl table{min-width:24rem}
"""
LAZY = ''
LAZY += '''
.tu-tabs{display:flex;flex-wrap:wrap;gap:.4rem;margin:.6rem 0}
.tu-tabs button{min-height:44px;padding:.4rem 1rem;border:1px solid var(--line);background:var(--surf);color:inherit;border-radius:10px;font:inherit;cursor:pointer}
.tu-tabs button[aria-selected=true]{border-color:var(--acc);box-shadow:inset 0 -3px 0 var(--acc);font-weight:650}
.tu-l{list-style:none;margin:.6rem 0;padding:0;display:grid;gap:1rem;grid-template-columns:repeat(auto-fill,minmax(min(100%,19rem),1fr))}
.tu-l li{background:var(--surf);border:1px solid var(--line);border-radius:12px;padding:.7rem;display:flex;flex-direction:column;gap:.5rem;break-inside:avoid}
.tu-l li::before{content:attr(data-n);align-self:flex-start;min-width:1.9rem;height:1.9rem;line-height:1.9rem;text-align:center;border-radius:50%;background:var(--acc);color:#fff;font-weight:700}
.tu-l img{width:100%;height:auto;max-height:24rem;object-fit:contain;border-radius:8px;border:1px solid var(--line);background:#fff}
.tu-l p{margin:0}
.tu.js .tu-ph{display:none}
@media print{.tu-tabs{display:none}.tu [role=tabpanel][hidden]{display:block}.tu.js .tu-ph{display:block}.tu-l{display:block}.tu-l li{margin:0 0 .8rem}}
'''
LAZY += '''
html.lb-open{overflow:hidden}
.lb-t{cursor:zoom-in;display:block}
dialog.lb{border:0;padding:0;margin:0;width:100vw;height:100vh;height:100dvh;max-width:none;max-height:none;background:rgba(5,8,12,.97);color:#fff;overflow:hidden}
dialog.lb::backdrop{background:#000}
.lb-st{display:flex;flex-direction:column;height:100%;background:#05080c}
.lb-top{display:flex;gap:.5rem;align-items:center;padding:.5rem .8rem;border-bottom:1px solid #2c3745}
.lb-info{flex:1;min-width:0}.lb-cnt{font-weight:700;font-variant-numeric:tabular-nums}.lb-cap{color:#c9d3df;font-size:.92rem;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.lb-b{display:inline-flex;align-items:center;justify-content:center;min-width:48px;min-height:48px;padding:0 .6rem;background:#1d2733;color:#fff;border:1px solid #7b8b9e;border-radius:10px;font-size:1.5rem;line-height:1;cursor:pointer;text-decoration:none}
.lb-b:hover{background:#2b3a4b}
.lb-b[hidden]{display:none}
.lb :focus-visible{outline:3px solid #fff;outline-offset:2px}
.lb-main{position:relative;flex:1;min-height:0;display:flex;align-items:center;justify-content:center;padding:.5rem}
.lb-main img{max-width:100%;max-height:100%;width:auto;height:auto;object-fit:contain;display:block;margin:auto}
.lb-nav{position:absolute;top:50%;transform:translateY(-50%);z-index:1;background:rgba(29,39,51,.88);min-width:52px;min-height:64px;font-size:2rem}
.lb-p{left:.5rem}.lb-n{right:.5rem}
@media(forced-colors:active){.lb-b{border-color:ButtonText}}
'''
LISTCSS = '''\n.lst{list-style:none;margin:0;padding:0;display:grid;gap:.6rem;grid-template-columns:repeat(auto-fill,minmax(16rem,1fr))}
.lst li{background:var(--surf);border:1px solid var(--line);border-radius:10px;padding:.65rem .8rem;display:flex;flex-direction:column;gap:.15rem}
.lst .n{font-weight:650;display:flex;align-items:center;min-height:44px}.lst .k{font-size:.82rem;color:var(--mut)}.lst code{font-size:.82rem;word-break:break-all}
.chk{display:flex;gap:.5rem;align-items:center;margin:.4rem 0;min-height:44px}.chk input{width:1.2rem;height:1.2rem}
.cs{padding:1.2rem 0;border-top:1px solid var(--line)}.cs h2{font-size:1.3rem;margin:0 0 .6rem}.cs p{margin:.6rem 0 0}\n'''
def mini(css):
    css = re.sub(r'/\*.*?\*/', '', css, flags=re.S)   # minificare CSS (paginile de joc trebuie să rămână mici)
    css = re.sub(r'\s*([{};,>])\s*', r'\1', css)
    return re.sub(r';\}', '}', css).replace('\n', ' ').strip()
STYLE = mini(STYLE)
LISTCSS = mini(LISTCSS)
# rules needed only after the first interaction (screenshot lightbox, the ELI5/ELI10 tutorial tabs, print): a cached file loaded by game.js, not repeated in 1200 pages
os.makedirs(f'{docs}/jocuri/embed', exist_ok=True)
open(f'{docs}/jocuri/embed/panels.css', 'w', encoding='utf8', newline='\n').write('/* generated by tools/site/gen_pages.py: lightbox + tutorial rules, loaded lazily by game.js */\n' + mini(LAZY) + '\n')
shell = open(f'{root}/tools/site/page_template.html', encoding='utf8').read()

def J(o):
    return json.dumps(o, ensure_ascii=False, separators=(',', ':')).replace('</', '<\\/')
def hreflang(path):
    """Paginile de joc/listă își schimbă limba cu JS la ACELAȘI URL (?lang= e doar o preferință; canonicalul rămâne fără parametru).
    hreflang trebuie să indice URL-uri canonice și indexabile, deci nu se emit alternative ?lang=xx (ne-canonice, ignorate de motoare);
    singurele alternative reale sunt paginile de aterizare /<cod>/ (gen_landing.py)."""
    return ''
def subset(html_text, extra=()):
    keys = set(re.findall(r'data-(?:i|ia|ialt|ialc)="(\w+)"', html_text)) | set(extra) | {'pg_copy', 'pg_copied'}
    for m in re.finditer(r'data-a=\'([^\']*)\'', html_text):
        for v in json.loads(H.unescape(m.group(1))).values():
            if isinstance(v, str) and v.startswith('cat_'): keys.add(v)
    return {k: [UI[l][k] for l in ui_i18n.OLD] for k in sorted(keys)}
def render(main, page_js, title, desc, path, d, extra_keys=(), ld='', og_image='og.png', og_alts=True, og_alt=None, up='../', head='', css=''):
    T = subset(main + shell, extra_keys)
    out = shell.replace('@@UP@@', up).replace('@@JOC@@', '' if up == '../' else '../')
    page_js = '\n'.join(l.strip() for l in page_js.split('\n') if l.strip() and not l.strip().startswith('//'))
    page_js = re.sub(r'([;{,])\n', r'\1', page_js)
    for k, v in (('@@TITLE@@', esc(title)), ('@@DESC@@', esc(desc)), ('@@URL@@', f'{SITE}/{path}'), ('@@HREFLANG@@', hreflang(path)),
                 ('@@OG@@', og_block(title, desc, f'{SITE}/{path}', 'en', og_image, og_alts, og_alt or title)), ('@@LD@@', ld), ('@@HEAD@@', head), ('@@STYLE@@', STYLE + css), ('@@MAIN@@', main), ('@@T@@', J(T)), ('@@D@@', J(d)), ('@@PAGE_JS@@', page_js)):
        out = out.replace(k, v)
    # comprimare: fără linii noi între etichete în afara <script>/<style>/<pre>
    parts = re.split(r'(<script.*?</script>|<style.*?</style>|<pre.*?</pre>)', out, flags=re.S)
    # end tags that HTML lets us omit (a following <option> / <li> / <p> / <td> / <tr> or the end of the parent closes the element): 27 language <option>s, every <li>, <p>, table cells, ~0.7 KB per page (page-size budget in check_site.py)
    OMIT = [r'</(option|li)>(?=<(?:option|li|/select|/ul|/ol|/nav)\b)', r'</p>(?=<(?:p|ul|ol|div|h[1-6]|section|table|figure|nav|footer|dl|blockquote)\b|</(?:div|section|li|td|th|main|figure|details|article)>)', r'</(td|th)>(?=<t[dh]\b|</tr>)', r'</tr>(?=<tr\b|</t(?:body|head|able)>)']
    def shrink(x):
        x = re.sub(r'>\n+<', '><', x)
        for pat in OMIT: x = re.sub(pat, '', x)
        return x
    out = ''.join(x if x.startswith(('<script', '<style', '<pre')) else shrink(x) for x in parts)
    return out

LB_JS = open(f'{root}/tools/site/lightbox.js', encoding='utf8').read().replace('/*TEST_HOOK*/', os.environ.get('PT_LB_TEST', ''))
PAGE_JS = r'''
window.pageApply=function(l,t,u){
  const title=u.gt(D.id),cat=t["cat_"+D.cat];
  const $=u.$;
  document.title=u.fmt(t.pg_title,{title:title});
  const desc=u.fmt(t.pg_desc,{title:title,cat:cat});
  [["meta[name=description]"],["meta[property='og:description']"],["meta[name='twitter:description']"]].forEach(s=>{const e=$(s[0]);if(e)e.content=desc});
  const og=$("meta[property='og:title']");if(og)og.content=document.title;
  const tw=$("meta[name='twitter:title']");if(tw)tw.content=document.title;
  const ld=$("#ld");if(ld){const o=JSON.parse(ld.textContent);o.name=title;o.description=desc;o.inLanguage=l;ld.textContent=JSON.stringify(o)}
  dispatchEvent(new CustomEvent("ptlang",{detail:{l:l}}));
};
'''

LIST_JS = r'''
// index of the game pages: static category sections (crawlable); the full list (docs/jocuri/list/<lang>.json) is fetched only on use
let cat="all",tok=0;const LC={};
function loadList(l){return LC[l]||(LC[l]=fetch("list/"+l+".json").then(r=>r.ok?r.json():null).catch(()=>null))}
let ALLT=null;
function loadAll(){return ALLT||(ALLT=fetch("../i18n/titles_all.json").then(r=>r.ok?r.json():{}).catch(()=>({})))}
window.pageApply=function(l,t,u){
  document.title=t.ls_title;
  const desc=u.fmt(t.ls_p,{t:D.N});
  [["meta[name=description]"],["meta[property='og:description']"],["meta[name='twitter:description']"]].forEach(s=>{const e=u.$(s[0]);if(e)e.content=desc});
  [["meta[property='og:title']"],["meta[name='twitter:title']"]].forEach(s=>{const e=u.$(s[0]);if(e)e.content=t.ls_title});
  u.$("#ls-p").textContent=desc;
  const chips=u.$("#chips");chips.textContent="";
  [["all",t.pg_all_cats]].concat(D.CK.map(k=>[k,t["cat_"+k]])).forEach(([k,lab])=>{
    const b=document.createElement("button");b.type="button";b.className="chip";b.textContent=lab;b.setAttribute("aria-pressed",String(k===cat));
    b.addEventListener("click",()=>{cat=k;draw()});chips.appendChild(b);
  });
  if(l!=="en")loadList(l).then(L=>{if(L&&l===u.cur())relabel(L)});
  draw();
  function relabel(L){const m={};L.g.forEach(g=>m[g[0]]=g[3]);u.$$("#cats a[data-id]").forEach(a=>{if(m[a.dataset.id])a.textContent=m[a.dataset.id]})}
  async function draw(){
    const my=++tok,q=u.norm(u.$("#q").value.trim()),want=q||cat!=="all";
    [...chips.children].forEach((b,i)=>b.setAttribute("aria-pressed",String((i?D.CK[i-1]:"all")===cat)));
    u.$("#cats").hidden=!!want;u.$("#glist").hidden=!want;
    const cnt=u.$("#count");
    if(!want){cnt.textContent="";return}
    const L=await loadList(l);if(my!==tok)return;
    if(!L){u.$("#cats").hidden=false;u.$("#glist").hidden=true;return}
    const AT=q?await loadAll():null;if(my!==tok)return;
    const ul=u.$("#glist");ul.textContent="";let n=0;const fr=document.createDocumentFragment();
    for(const g of L.g){
      const ck=L.c[g[1]];
      if(cat!=="all"&&ck!==cat)continue;
      if(q){let hay=g[0]+" "+g[3];if(AT)for(const x of LANGS){const v=AT[x]&&AT[x][g[0]];if(v)hay+=" "+v}if(!u.norm(hay).includes(q))continue}
      n++;
      const li=document.createElement("li"),a=document.createElement("a");a.className="n";a.href=g[0]+".html?lang="+l;a.textContent=g[3];
      const k=document.createElement("span");k.className="k";k.textContent=t["cat_"+ck];
      const c=document.createElement("code");c.textContent="polytabletop play "+g[0];
      li.append(a,k,c);fr.appendChild(li);
    }
    if(!n){const li=document.createElement("li");li.textContent=t.pg_none;fr.appendChild(li)}
    ul.appendChild(fr);
    cnt.textContent=u.fmt(t.pg_count,{n:n,t:L.g.length});
  }
  window.__draw=draw;
};
'''

CAT_JS = r'''
// category page: the links are static (English titles); other languages relabel them from list/<lang>.json
window.pageApply=function(l,t,u){
  const cn=t["cat_"+D.cat],title=cn+" — "+t.ls_title,desc=cn+": "+u.fmt(t.pg_count,{n:D.n,t:D.N});
  document.title=title;
  [["meta[name=description]"],["meta[property='og:description']"],["meta[name='twitter:description']"]].forEach(s=>{const e=u.$(s[0]);if(e)e.content=desc});
  [["meta[property='og:title']"],["meta[name='twitter:title']"]].forEach(s=>{const e=u.$(s[0]);if(e)e.content=title});
  if(l==="en"){u.$$("#glist a[data-id]").forEach(a=>{a.textContent=a.dataset.en});return}
  fetch("../list/"+l+".json").then(r=>r.ok?r.json():null).catch(()=>null).then(L=>{
    if(!L||u.cur()!==l)return;const m={};L.g.forEach(g=>m[g[0]]=g[3]);
    u.$$("#glist a[data-id]").forEach(a=>{if(m[a.dataset.id])a.textContent=m[a.dataset.id]});
  });
};
'''

def media_html(gid, t_title):
    """Returnează (html, chei) pentru secțiunea media sau ''. Decide după existența fișierelor."""
    md = f'{docs}/media/{gid}'
    ex = lambda n: os.path.isfile(f'{md}/{n}')
    def block(prefix, clip, poster_stem, head_key, cap_keys, shot_key, grp, clip_key):
        shots = [media_img(md, f'{prefix}{i}') for i in (1, 2, 3)]
        shots = [s for s in shots if s]
        # posterul = a doua captură (înainte era o copie identică poster.png; acum fără fișier separat)
        poster = media_img(md, poster_stem) or media_img(md, f'{prefix}2')
        has_clip = ex(clip)
        if not shots and not has_clip: return ''
        o = [f'<h3 data-i="{head_key}"></h3>']
        if has_clip:
            pst = f' poster="../media/{gid}/{poster}"' if poster else ''
            vl = esc(UI['en'][clip_key] + ': ' + t_title)
            o.append(f'<video controls muted loop preload="none" playsinline{pst} aria-label="{vl}" data-ialc="{clip_key}"><source src="../media/{gid}/{clip}" type="video/mp4"><span data-i="pg_novideo"></span></video>')
        if shots:
            o.append('<ul class="gal">')
            for i, s in enumerate(shots, 1):
                sz = image_size(f'{md}/{s}')
                wh = f' width="{sz[0]}" height="{sz[1]}"' if sz else ''
                a = json.dumps({'n': i, 't': len(shots), 'title': '@' + gid}, ensure_ascii=False)
                alt_en = esc(UI['en'][shot_key].format(n=i, t=len(shots), title=t_title))
                o.append(f'<li><a class="lb-t" data-g="{grp}" data-s="{i}" href="../media/{gid}/{s}" target="_blank" rel="noopener"><img src="../media/{gid}/{s}"{wh} loading="lazy" decoding="async" alt="{alt_en}" data-ialt="{shot_key}" data-a=\'{esc(a, quote=False)}\'></a></li>')
            o.append('</ul>')
        for ck in cap_keys:
            o.append(f'<p class="mut" data-i="{ck}"></p>')
        return '\n'.join(o)
    g = man_gui.get(gid, {}) if isinstance(man_gui, dict) else {}
    c = man_cli.get(gid, {}) if isinstance(man_cli, dict) else {}
    gcaps = ['pg_gui_cap']
    if g.get('graphical_board') is False: gcaps.append('pg_gui_text')
    if g.get('hidden_info_shown'): gcaps.append('pg_gui_hidden')
    if g.get('complete') is False: gcaps.append('pg_media_part')
    ccaps = ['pg_media_cap']
    if c.get('shows_hidden'): ccaps.append('pg_media_hidden')
    if c.get('complete') is False: ccaps.append('pg_media_part')
    gb = block('gui_shot', 'gui_clip.mp4', 'gui_shot2', 'pg_gui_h', gcaps, 'pg_gui_shot_alt', 'gui', 'pg_gui_clip')
    cb = block('shot', 'clip.mp4', 'shot2', 'pg_cli_h', ccaps, 'pg_shot_alt', 'cli', 'pg_clip')
    if not gb and not cb: return ''
    return '<section id="media" aria-labelledby="media-h">\n<h2 id="media-h" data-i="pg_media_h">Screenshots and clip</h2>\n' + gb + ('\n' if gb and cb else '') + cb + '\n</section>'

def tutorial_html(gid, T_en_t):
    """(html, json_per_joc|None, snaps) pentru secțiunea „Explained simply”; ('', None, []) dacă nu există date."""
    T = TUT.get(gid)
    if not T: return '', None, []
    levels = [lv for lv in tutorial_data.LEVELS if T.get(lv)]
    if not levels: return '', None, []
    tabs, panels, jd, snaps = [], [], {}, []
    for i, lv in enumerate(levels):
        tabs.append(f'<button type="button" role="tab" id="tu-t{i}" aria-controls="tu-p{i}" aria-selected="{"true" if i == 0 else "false"}" data-i="tu_{lv}">{esc(UI["en"]["tu_" + lv])}</button>')
        lis = []
        for n, snap, tx in T[lv]:
            dm = svg_dims(gid, snap)
            wh = f' width="{dm[0]}" height="{dm[1]}"' if dm else ' width="560" height="420"'
            if snap not in snaps: snaps.append(snap)
            lis.append(f'<li data-lv="{lv}" data-n="{n}"><img src="img/{gid}/s{snap}.svg"{wh} loading="lazy" decoding="async" alt="{esc(T_en_t + ': ' + UI["en"]["tu_alt"].format(n=n))}" data-ialt="tu_alt" data-a=\'{{"n":{n}}}\'><p>{esc(tx["en"])}</p></li>')
            tr = {lg: tutorial_data.text(gid, lv, n, tx, TUT_TR, lg) for lg in LANGS[1:]}
            tr = {lg: v for lg, v in tr.items() if v and v != tx['en']}
            if tr: jd.setdefault(lv, {})[str(n)] = tr
        panels.append(f'<div role="tabpanel" id="tu-p{i}" aria-labelledby="tu-t{i}"><h3 class="tu-ph" data-i="tu_{lv}">{esc(UI["en"]["tu_" + lv])}</h3><ol class="tu-l">{"".join(lis)}</ol></div>')
    html = ('<section id="tu" class="tu" aria-labelledby="tu-h">\n<h2 id="tu-h" data-i="tu_h">Explained simply</h2>\n'
            f'<div class="tu-tabs" role="tablist" data-ia="tu_tabs">{"".join(tabs)}</div>\n' + '\n'.join(panels) + '\n</section>')
    return html, jd, snaps

TUT_JS = r'''
(function(){
const tu=document.getElementById("tu");if(!tu)return;
tu.classList.add("js");
const tabs=[...tu.querySelectorAll("[role=tab]")],panels=[...tu.querySelectorAll("[role=tabpanel]")];
function sel(i,f){tabs.forEach((b,j)=>{b.setAttribute("aria-selected",String(i===j));b.tabIndex=i===j?0:-1;panels[j].hidden=i!==j});if(f)tabs[i].focus()}
tabs.forEach((b,i)=>{b.addEventListener("click",()=>sel(i));b.addEventListener("keydown",e=>{let n=i;const k=e.key;if(k==="ArrowRight")n=(i+1)%tabs.length;else if(k==="ArrowLeft")n=(i+tabs.length-1)%tabs.length;else if(k==="Home")n=0;else if(k==="End")n=tabs.length-1;else return;e.preventDefault();sel(n,true)})});
sel(0);
let cache=null,cur="en";
function fill(d,l){tu.querySelectorAll("li[data-lv]").forEach(li=>{const p=li.querySelector("p");if(p._en==null)p._en=p.textContent;const x=d&&d[li.dataset.lv]&&d[li.dataset.lv][li.dataset.n];const v=x&&x[l];p.textContent=v||p._en;if(l!=="en"&&v)p.lang=l;else p.removeAttribute("lang")})}
const prev=window.pageApply;
window.pageApply=function(l,t,u){
if(prev)prev(l,t,u);
cur=l;
if(l==="en"){fill(null,l);return}
if(cache){fill(cache,l);return}
fetch("tut/"+D.id+".json").then(r=>r.ok?r.json():{}).then(d=>{cache=d||{};if(cur===l)fill(cache,l)}).catch(()=>{});
};
})();
'''


# CSS of the game page (tabs, previous/next, skeleton); the player's own CSS is a separate cached file (embed/player.css)
_GC = """
.gtabs,.gp-skel,.gp-fail,.gp-down{display:none}
.gjs .gtabs{display:flex}
.gjs .gpanel:not(.on){display:none}
.gpn{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:.5rem;margin:.5rem 0}
.gpn-bot{margin:1rem 0 .5rem}
.gpn a{display:flex;align-items:center;gap:.5rem;min-height:48px;padding:.3rem .7rem;border:1px solid var(--line);background:var(--surf);border-radius:12px;text-decoration:none;color:var(--tx);min-width:0}
.gpn a+a{flex-direction:row-reverse;text-align:end}
.gpn a:hover{border-color:var(--acc)}
.gpn-t{min-width:0;flex:1}
.gpn small{display:block;color:var(--mut);font-size:.74rem;line-height:1.15}
.gpn b{display:block;font-size:.93rem;font-weight:650;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.gpn-ar{font-size:1.5rem;line-height:1;color:var(--acc);flex:none}
html[dir=rtl] .gpn-ar{transform:scaleX(-1)}
.ghead{display:flex;flex-wrap:wrap;align-items:baseline;gap:.1rem .8rem;margin:.2rem 0 .3rem}
.g-h1{font-size:clamp(1.35rem,5vw,2rem);margin:0}
.gcat{font-size:.88rem}
.gtabs{gap:.2rem;overflow-x:auto;scrollbar-width:none;overscroll-behavior-x:contain;margin:.2rem 0 .6rem;border-bottom:1px solid var(--line)}
.gtabs::-webkit-scrollbar{display:none}
.gtabs [role=tab]{flex:1 1 auto;min-height:48px;padding:.3rem .8rem;background:none;border:0;border-bottom:3px solid transparent;color:var(--mut);font:inherit;font-weight:600;cursor:pointer;white-space:nowrap}
.gtabs [role=tab]:hover{color:var(--tx)}
.gtabs [role=tab][aria-selected=true]{color:var(--tx);border-bottom-color:var(--acc)}
.gjs .gpanel section{padding:.6rem 0;border-top:0}
.gjs .gpanel.one>section>h2:first-child{position:absolute;width:1px;height:1px;margin:-1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap}
@media(pointer:fine) and (hover:hover) and (min-width:900px){.gpn a{min-height:36px;padding:.1rem .6rem}.gpn-t{display:flex;align-items:baseline;gap:.5rem}.gpn a+a .gpn-t{justify-content:flex-end}.gtabs [role=tab]{min-height:40px}}
.gp-host{--gp-h:clamp(300px,calc(100svh - 24rem),720px);position:relative}
@media(min-width:700px){.gp-host{--gp-h:clamp(340px,calc(100svh - 20rem),760px)}}
@media(orientation:landscape) and (max-height:520px){.gp-host{--gp-h:clamp(240px,calc(100svh - 5rem),520px)}.bar{padding:.1rem 0}.gpn small{display:none}.gpn{margin:.2rem 0}.gpn a{min-height:44px}.pg-h1{font-size:1.4rem;margin:.1rem 0}}
@media(max-width:699px){.bar{gap:0 .6rem;padding:.3rem 0}.bar>nav{order:3;width:100%;overflow-x:auto;overscroll-behavior-x:contain}.bar>nav ul{flex-wrap:nowrap;white-space:nowrap}.brand{order:1}.tools{order:2}}
.gjs .gp-host[data-state=loading] .gp-skel{display:grid}
.gp-skel{height:var(--gp-h);border:1px solid var(--line);border-radius:14px;background:var(--surf);place-items:center;align-content:center;gap:.8rem;overflow:hidden;color:var(--mut)}
.gp-skel i{display:block;width:min(72%,calc(var(--gp-h) - 80px));aspect-ratio:1;border-radius:10px;background:repeating-conic-gradient(var(--surf2) 0 25%,var(--line) 0 50%) 0 0/25% 25%;animation:gpp 1.2s ease-in-out infinite alternate}
@keyframes gpp{to{opacity:.5}}
@media(prefers-reduced-motion:reduce){.gp-skel i{animation:none}}
.gp-host[data-state=fail] .gp-fail{display:block;padding:1rem;border:1px solid var(--line);border-radius:12px;background:var(--surf)}
.gp-host[data-state=down] .gp-down{display:block;padding:1rem;border:1px solid var(--line);border-radius:12px;background:var(--surf)}
.gp-down p{margin:0 0 .7rem}.gp-retry{min-height:48px;min-width:48px;padding:.4rem 1.3rem;font:inherit;font-weight:650;color:var(--tx);background:var(--surf2);border:1px solid var(--acc);border-radius:10px;cursor:pointer}.gp-retry:disabled{opacity:.6;cursor:progress}
.gp-alt{margin:.5rem 0 0;font-size:.92rem}.gp-alt a{display:inline-flex;align-items:center;min-height:44px}
"""
GAME_CSS = re.sub(r'\s*([{};,>])\s*', r'\1', _GC).replace(';}', '}').replace('\n', ' ').strip()
GAME_HEAD = ''.join(f'<link rel="modulepreload" href="{u}">' for u in EMBED_PRELOAD) + '<link rel="preload" href="embed/player.css" as="style">'
ORDER = [gid for gid, _, _ in games]   # catalog order: previous / next game on every page (wraps around)
NGAMES = len(ORDER)
assert NGAMES == len(set(ORDER)) and NGAMES >= 240
by_cat = {}
for gid, _, cat in games:
    by_cat.setdefault(CK[cat], []).append(gid)
all_gt = {gid: compact(G[gid]['titles']) for gid in G}
os.makedirs(f'{docs}/jocuri', exist_ok=True)
sizes, nmedia, ntut, TU_SNAPS = [], 0, 0, {}
for gid, _, cat in games:
    g = G[gid]; ck = g['cat']; T_en = g['titles']['en']
    cmd = f'polytabletop play {gid}'
    ex = f'polytabletop --lang ro play {gid} --you both --level hard --seed 1'
    # AI
    ai = ai_info(gid)
    ai_li = ''
    if ai:
        ai_li = f'<li data-i="{ai[0]}" data-a=\'{esc(json.dumps(ai[1]), quote=False)}\'></li>\n'
    state = 'pg_hot_safe' if gid in hot else 'pg_hot_god' if gid in god else 'pg_hot_open' if gid in nohid else 'pg_hot_unk'
    # clasamente
    P = pos.get(gid, [])
    if P:
        rows = ''.join(f'<tr><td><a href="../index.html#rankings-{lid}" data-lk' + (f' data-i="{LNAME[lid]}"></a>' if lid in LNAME else f'><span data-i="cat_l"></span>: <span data-i="cat_{lid[2:]}"></span></a>') + f'</td><td class=r>{r}</td><td>{esc(n)}</td></tr>' for lid, r, n, s in P)
        kinds = {s for *_, s in P}
        kind = ('<p class="mut" data-i="pg_kind_play"></p>' if 'play' in kinds else '') + ('<p class="mut" data-i="pg_kind_var"></p>' if 'var' in kinds else '')
        rank = f'<p data-i="pg_rank_p"></p>\n<div class="tbl-wrap pg-tbl" role="region" tabindex="0" data-ia="pg_rank_cap"><table><caption data-i="pg_rank_cap"></caption><thead><tr><th scope="col" data-i="pg_rank_list"></th><th scope="col" data-i="pg_rank_place"></th><th scope="col" data-i="pg_rank_entry"></th></tr></thead><tbody>{rows}</tbody></table></div>\n{kind}'
    else:
        rank = '<p data-i="pg_rank_none"></p>'
    # previous / next game: catalog order (the order of the games list = docs/data/games.json), wrapping around (first <-> last)
    pv, nx = ORDER[(ORDER.index(gid) - 1) % NGAMES], ORDER[(ORDER.index(gid) + 1) % NGAMES]
    def pn_nav(pos):
        return (f'<nav class="gpn gpn-{pos}" aria-label="Previous and next game" data-ia="pg_pn_nav">'
                f'<a rel="prev" href="{pv}.html" data-lk><span class="gpn-ar" aria-hidden="true">‹</span><span class="gpn-t"><small data-i="pg_gprev">{UI["en"]["pg_gprev"]}</small><b data-gt="{pv}">{esc(G[pv]["titles"]["en"])}</b></span></a>'
                f'<a rel="next" href="{nx}.html" data-lk><span class="gpn-ar" aria-hidden="true">›</span><span class="gpn-t"><small data-i="pg_gnext">{UI["en"]["pg_gnext"]}</small><b data-gt="{nx}">{esc(G[nx]["titles"]["en"])}</b></span></a></nav>')
    media = media_html(gid, T_en)
    tu_html, tu_json, tu_snaps = tutorial_html(gid, T_en)
    TU_SNAPS[gid] = tu_snaps
    if tu_html:
        ntut += 1
        os.makedirs(f'{docs}/jocuri/tut', exist_ok=True)
        if tu_json: open(f'{docs}/jocuri/tut/{gid}.json', 'w', encoding='utf8').write(J(tu_json))
        elif os.path.exists(f'{docs}/jocuri/tut/{gid}.json'): os.remove(f'{docs}/jocuri/tut/{gid}.json')
    if media: nmedia += 1
    # tabs: Play | Rules | Learn | Media | Info; every panel is plain HTML (all visible without JavaScript); game.js shows one at a time
    TABS = [('play', 'pg_tab_play')] + [('rules', 'pg_tab_rules')] + ([('learn', 'pg_tab_tut')] if tu_html else []) + ([('media', 'pg_tab_media')] if media else []) + [('info', 'pg_tab_info')]
    tabs_html = ''.join(f'<button type="button" role="tab" id="tb-{k}" data-k="{k}" aria-controls="pn-{k}" aria-selected="{"true" if k == "play" else "false"}" tabindex="{0 if k == "play" else -1}" data-i="{ik}">{esc(UI["en"][ik])}</button>' for k, ik in TABS)
    def panel(k, body, one=True):
        return f'<div class="gpanel{" one" if one else ""}{" on" if k == "play" else ""}" id="pn-{k}" role="tabpanel" aria-labelledby="tb-{k}">{body}</div>'
    play_panel = (f'<div class="gp-host" id="gp-host" data-g="{gid}" data-state="loading">'
                  f'<div class="gp-skel" aria-hidden="true"><i></i><span data-i="pg_load">{esc(UI["en"]["pg_load"])}</span></div>'
                  f'<p class="gp-fail" role="alert" data-i="pg_eng_err">{esc(UI["en"]["pg_eng_err"])}</p>'
                  f'<div class="gp-down" role="alert"><p>{esc(UI["en"]["pg_eng_down"])}</p><button type="button" class="gp-retry">{esc(UI["en"]["pg_retry"])}</button></div></div>'   # English here; translated by game.js from play/engine_retry.js (27 languages, loaded only on failure)
                  f'<p class="gp-alt"><a href="../play/?g={gid}" data-lk data-i="pg_play_web">▶ Play in your browser</a></p>')
    rules_panel = f'''<section id="rules" aria-labelledby="rules-h">
<h2 id="rules-h" data-i="pg_rules_h">Rules in short</h2>
<p class="rules" data-ru>{esc(g['rules']['en'])}</p>
<p><a href="{GH}{gid}.md" rel="noopener" data-i="pg_rules_full">Full rules page (in Romanian, on GitHub)</a></p>
<p class="mut" data-i="pg_rules_note"></p>
</section>'''
    info_panel = f'''<section id="table" aria-labelledby="table-h">
<h2 id="table-h" data-i="pg_table_h">At the table</h2>
<p data-i="{state}"></p>
<h3 data-i="pg_ai_h">Computer opponent</h3>
<ul>
{ai_li}<li data-i="pg_ai_nocheat"></li>
</ul>
</section>
<section id="rank" aria-labelledby="rank-h">
<h2 id="rank-h" data-i="pg_rank_h">Place in the rankings</h2>
{rank}
</section>
<section id="cli" aria-labelledby="cli-h">
<h2 id="cli-h" data-i="pg_play_h">Play it</h2>
<p data-i="pg_play_p"></p>
<div class="codebox"><pre><code>{cmd}</code></pre><button type="button" class="cp" data-i="pg_copy">Copy</button></div>
<h3 data-i="pg_opts">Options</h3>
<dl class="opts">
<dt>--you one|two|both|none</dt><dd data-i="pg_o_you"></dd>
<dt>--level easy|normal|hard|expert</dt><dd data-i="pg_o_level"></dd>
<dt>--lang {'|'.join(LANGS)}</dt><dd data-i="pg_o_lang"></dd>
<dt>--seed N</dt><dd data-i="pg_o_seed"></dd>
</dl>
<div class="codebox"><pre><code>{ex}</code></pre><button type="button" class="cp" data-i="pg_copy">Copy</button></div>
</section>'''
    main = f'''{pn_nav('top')}
<article>
<header class="ghead">
<h1 class="pg-h1 g-h1" data-gt="{gid}">{esc(T_en)}</h1>
<span class="gcat mut"><span data-i="pg_cat">Category</span>: <span data-i="cat_{ck}"></span></span>
</header>
<div class="gtabs" role="tablist" aria-label="Game sections" data-ia="pg_tabs">{tabs_html}</div>
{panel('play', play_panel, False)}
{panel('rules', rules_panel)}
{panel('learn', tu_html) if tu_html else ''}
{panel('media', media) if media else ''}
{panel('info', info_panel, False)}
</article>
{pn_nav('bot')}
<nav class="bc" aria-label="Breadcrumb" data-ia="pg_bc"><ol>
<li><a href="../index.html" data-lk data-i="pg_home">Home</a></li>
<li><a href="index.html" data-lk data-i="pg_games">Games</a></li>
<li aria-current="page" data-gt="{gid}">{esc(T_en)}</li>
</ol></nav>
<p style="margin:.5rem 0 2rem"><a href="../index.html#games" data-lk data-i="pg_back">Back to the games on the home page</a> · <a href="index.html" data-lk data-i="pg_all">All game pages</a></p>
<script type="module" src="embed/game.js"></script>'''
    ld = {'@context': 'https://schema.org', '@type': 'VideoGame', 'name': T_en, 'url': f'{SITE}/jocuri/{gid}.html', 'genre': ck,
          'applicationCategory': 'Game', 'operatingSystem': 'Linux, macOS, Windows', 'inLanguage': 'en', 'isAccessibleForFree': True,
          'description': UI['en']['pg_desc'].format(title=T_en, cat=UI['en']['cat_' + ck]),
          'author': {'@type': 'Person', 'name': 'Alexio'}, 'isPartOf': {'@type': 'WebSite', 'name': 'PolyTabletop', 'url': SITE + '/'}}
    d = {'id': gid, 'cat': ck, 'GT': {k: all_gt[k] for k in sorted({gid, pv, nx})}, 'RU': {k: v for k, v in g['rules'].items() if k in ui_i18n.OLD and v and (k == 'en' or v != g['rules']['en'])}}
    has_lb = 'class="lb-t"' in main
    pjs = PAGE_JS + (LB_JS if has_lb else '') + (TUT_JS if tu_html else '')
    lbk = ('pg_gui_h', 'pg_cli_h', 'lb_dialog', 'lb_close', 'lb_prev', 'lb_next', 'lb_full', 'lb_orig', 'lb_s1', 'lb_s2', 'lb_s3') if has_lb else ()
    html = render(main, pjs, UI['en']['pg_title'].format(title=T_en), ld['description'], f'jocuri/{gid}.html', d,
                  extra_keys=('pg_title', 'pg_desc', 'cat_' + ck) + lbk + (('tu_h', 'tu_eli5', 'tu_eli10', 'tu_tabs', 'tu_alt') if tu_html else ()), ld=f'<script type="application/ld+json" id="ld">{J(ld)}</script>', og_image=f'og/{ck}.png', og_alts=False, og_alt=f'{T_en} - PolyTabletop',
                  head=f'<link rel="prev" href="{pv}.html"><link rel="next" href="{nx}.html"><script>document.documentElement.classList.add("gjs")</script>' + GAME_HEAD, css=GAME_CSS)
    open(f'{docs}/jocuri/{gid}.html', 'w', encoding='utf8').write(html)
    sizes.append(len(html.encode('utf8')))

# regulile în cele 19 limbi adăugate: un fișier pe limbă, încărcat la cerere (docs/i18n/rules_<cod>.json), ca paginile să rămână sub 80 KB
os.makedirs(f'{docs}/i18n', exist_ok=True)
for lg in ui_i18n.NEW:
    rj = {gid: G[gid]['rules'][lg] for gid in G if G[gid]['rules'][lg] and G[gid]['rules'][lg] != G[gid]['rules']['en']}
    fp = f'{docs}/i18n/rules_{lg}.json'
    if rj:
        open(fp, 'w', encoding='utf8', newline='\n').write(J(rj))
    elif os.path.exists(fp):
        os.remove(fp)

# ---------- liste compacte per limbă (docs/jocuri/list/<cod>.json, la cerere) + pagina listă (secțiuni pe categorii, randate static) + pagini de categorie
inrank = {g for g in pos}
CKORD = ['classic', 'abstract', 'family', 'strategy', 'party', 'coop', 'cards', 'minis', 'tcg', 'dice', 'deduction', 'words', 'kids', 'rpg']
assert set(CKORD) == set(CK.values())
os.makedirs(f'{docs}/jocuri/list', exist_ok=True)
for lg in LANGS:
    open(f'{docs}/jocuri/list/{lg}.json', 'w', encoding='utf8', newline='\n').write(J({'c': CKORD, 'g': [[gid, CKORD.index(CK[c]), 1 if gid in inrank else 0, G[gid]['titles'][lg]] for gid, _, c in games]}))
NG = len(games)
PREVIEW = 8
secs = []
for ck_ in sorted(CKORD, key=lambda k: UI['en']['cat_' + k]):
    ids = by_cat[ck_]
    lis_ = ''.join(f'<li><a class="n" href="{gid}.html" data-lk data-id="{gid}">{esc(G[gid]["titles"]["en"])}</a></li>' for gid in ids[:PREVIEW])
    secs.append(f'<section class="cs" aria-labelledby="c-{ck_}"><h2 id="c-{ck_}" data-i="cat_{ck_}">{esc(UI["en"]["cat_" + ck_])}</h2>'
                f'<ul class="lst">{lis_}</ul>'
                f'<p><a href="cat/{ck_}.html" data-lk data-i="pg_count" data-a=\'{{"n":{len(ids)},"t":{NG}}}\'>{UI["en"]["pg_count"].format(n=len(ids), t=NG)}</a></p></section>')
main = f'''<nav class="bc" aria-label="Breadcrumb" data-ia="pg_bc"><ol>
<li><a href="../index.html" data-lk data-i="pg_home">Home</a></li>
<li aria-current="page" data-i="pg_games">Games</li>
</ol></nav>
<section class="pg-top" style="border-top:0">
<h1 class="pg-h1" data-i="ls_h">All game pages</h1>
<p id="ls-p">{UI['en']['ls_p'].format(t=NG)}</p>
<div class="filters"><label for="q" data-i="pg_search">Search games</label><input type="search" id="q" autocomplete="off"></div>
<div class="chips" id="chips" role="group" aria-label="Category" data-ia="pg_cats_nav"></div>
<p class="count" id="count" role="status" aria-live="polite"></p>
<ul class="lst" id="glist" hidden></ul>
<div id="cats">{''.join(secs)}</div>
</section>
<p style="margin:1rem 0 2rem"><a href="../index.html#rankings-world" data-lk data-i="nav_rank">Rankings</a></p>'''
dl = {'N': NG, 'CK': CKORD}
LJS = LIST_JS + '''
document.querySelector("#q").addEventListener("input",()=>{if(window.__draw)window.__draw()});
{const p=new URLSearchParams(location.search).get("q");if(p)document.querySelector("#q").value=p.slice(0,100)}
'''
html = render(main, LJS, UI['en']['ls_title'], UI['en']['ls_p'].format(t=NG), 'jocuri/index.html', dl, extra_keys=[f'cat_{k}' for k in CKORD] + ['ls_title', 'ls_p', 'pg_all_cats', 'pg_none', 'pg_count'],
              ld=ld_site('en', UI['en']['ls_title'], UI['en']['ls_p'].format(t=NG), f'{SITE}/jocuri/', NG, LANGS), css=LISTCSS)
open(f'{docs}/jocuri/index.html', 'w', encoding='utf8').write(html)
LIST_BYTES = len(html.encode('utf8'))
os.makedirs(f'{docs}/jocuri/cat', exist_ok=True)
for ck_ in CKORD:
    ids = by_cat[ck_]; cn = UI['en']['cat_' + ck_]
    lis_ = ''.join(f'<li><a class="n" href="../{gid}.html" data-lk data-id="{gid}" data-en="{esc(G[gid]["titles"]["en"])}">{esc(G[gid]["titles"]["en"])}</a><code>polytabletop play {gid}</code></li>' for gid in ids)
    cmain = f'''<nav class="bc" aria-label="Breadcrumb" data-ia="pg_bc"><ol>
<li><a href="../../index.html" data-lk data-i="pg_home">Home</a></li>
<li><a href="../index.html" data-lk data-i="pg_games">Games</a></li>
<li aria-current="page" data-i="cat_{ck_}">{esc(cn)}</li>
</ol></nav>
<section class="pg-top" style="border-top:0">
<h1 class="pg-h1" data-i="cat_{ck_}">{esc(cn)}</h1>
<p class="mut" data-i="pg_count" data-a='{{"n":{len(ids)},"t":{NG}}}'>{UI['en']['pg_count'].format(n=len(ids), t=NG)}</p>
<ul class="lst" id="glist">{lis_}</ul>
</section>
<p style="margin:1rem 0 2rem"><a href="../index.html" data-lk data-i="nav_pages">All game pages</a></p>'''
    ctitle = f'{cn} — {UI["en"]["ls_title"]}'
    cdesc = f'{cn}: ' + UI['en']['pg_count'].format(n=len(ids), t=NG)
    chtml = render(cmain, CAT_JS, ctitle, cdesc, f'jocuri/cat/{ck_}.html', {'cat': ck_, 'n': len(ids), 'N': NG},
                   extra_keys=['cat_' + ck_, 'ls_title', 'pg_count', 'nav_pages'], og_image=f'og/{ck_}.png', up='../../', css=LISTCSS)
    open(f'{docs}/jocuri/cat/{ck_}.html', 'w', encoding='utf8').write(chtml)

# ---------- sitemap
lm = LASTMOD
def url(path, imgs=()):
    loc = f'{SITE}/{path}'
    alt = ''   # fără alternative ?lang= (vezi hreflang())
    if path == '' or path.endswith('/'):   # pagini de aterizare per limbă (gen_landing.py): alternative = celelalte pagini de aterizare
        loc = f'{SITE}/{path}'
        alt = '\n'.join(f'    <xhtml:link rel="alternate" hreflang="{l}" href="{SITE}/{l}/"/>' for l in LANGS) + f'\n    <xhtml:link rel="alternate" hreflang="x-default" href="{SITE}/"/>'
    im = ''.join(f'\n    <image:image><image:loc>{SITE}/{i}</image:loc></image:image>' for i in imgs)
    return f'  <url>\n    <loc>{loc}</loc>\n    <lastmod>{lm}</lastmod>' + (f'\n{alt}' if alt else '') + f'{im}\n  </url>'
IMGS = {f'jocuri/{gid}.html': [f'jocuri/img/{gid}/s{n}.svg' for n in TU_SNAPS.get(gid, [])] for gid, _, _ in games}
# index de sitemap (sitemap.xml) -> sitemap-pages.xml + sitemap-games-<n>.xml (câte SM_CHUNK jocuri; fiecare fișier < 5 MB și < 10000 de URL-uri)
SM_CHUNK = 400
NS = 'xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1"'
page_paths = ['', 'jocuri/index.html'] + [f'jocuri/cat/{k}.html' for k in CKORD] + [f'{l}/' for l in LANGS]
game_paths = [f'jocuri/{gid}.html' for gid, _, _ in games]
parts = [('sitemap-pages.xml', page_paths)] + [(f'sitemap-games-{i // SM_CHUNK + 1}.xml', game_paths[i:i + SM_CHUNK]) for i in range(0, len(game_paths), SM_CHUNK)]
for _old in glob.glob(f'{docs}/sitemap-*.xml'):
    os.remove(_old)
for name, ps in parts:
    open(f'{docs}/{name}', 'w', encoding='utf8', newline='\n').write(f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset {NS}>\n' + '\n'.join(url(p, IMGS.get(p, ())) for p in ps) + '\n</urlset>\n')
open(f'{docs}/sitemap.xml', 'w', encoding='utf8', newline='\n').write('<?xml version="1.0" encoding="UTF-8"?>\n<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' + '\n'.join(f'  <sitemap>\n    <loc>{SITE}/{n}</loc>\n    <lastmod>{LASTMOD}</lastmod>\n  </sitemap>' for n, _ in parts) + '\n</sitemapindex>\n')
open(f'{docs}/robots.txt', 'w', encoding='utf8', newline='\n').write('User-agent: *\nAllow: /\n\n# Paginile jocurilor: /jocuri/<id>.html; capturile și clipurile sunt în /media/<id>/ (nu sunt puse în cache de service worker).\n# sitemap.xml este un index: sitemap-pages.xml + sitemap-games-<n>.xml.\nSitemap: https://polytabletop.chiuta.ro/sitemap.xml\n')
# ---------- engine recovery module (docs/play/engine_retry.js): strings of ui_i18n in 27 languages + tools/site/engine_retry.js; loaded only when the engine failed to start
_ER = {l: {k: UI[l][k] for k in ('pg_eng_down', 'pg_retry')} for l in LANGS}
os.makedirs(f'{docs}/play', exist_ok=True)
open(f'{docs}/play/engine_retry.js', 'w', encoding='utf8', newline='\n').write(open(f'{root}/tools/site/engine_retry.js', encoding='utf8').read().replace('/*@@STRINGS@@*/ {}', json.dumps(_ER, ensure_ascii=False, sort_keys=True, indent=0, separators=(',', ':'))))
# ---------- docs/play/index.html: the in-browser player page, written by hand in tools/site/play/play_index.html (edit the source, never the output); gen_csp.py adds the CSP meta afterwards
_pi = open(f'{root}/tools/site/play/play_index.html', encoding='utf8', newline='').read()
assert _pi.startswith('<!doctype html>\n')
open(f'{docs}/play/index.html', 'w', encoding='utf8', newline='').write('<!doctype html>\n<!-- generated by tools/site/gen_pages.py from tools/site/play/play_index.html: edit the source, not this file -->\n' + _pi[len('<!doctype html>\n'):])
# ---------- service worker (generat integral; numele cache-ului depinde de conținutul paginilor-cheie, deci fiecare deploy invalidează cache-ul vechi)
import hashlib
_h = hashlib.sha1()
for _f in ('index.html', 'jocuri/index.html', 'play/index.html', 'sitemap.xml', 'sitemap-pages.xml'):
    if os.path.exists(f'{docs}/{_f}'):
        _h.update(re.sub(rb'<meta http-equiv="Content-Security-Policy"[^>]*>', b'', open(f'{docs}/{_f}', 'rb').read()))   # fără meta CSP: hash-ul nu depinde de ordinea generatoarelor
SW = r"""// PolyTabletop service worker (generat de tools/site/gen_pages.py; nu editați manual).
// Cache-ul e versionat după conținut (@@VER@@ + sufixul .u… pus de gen_upd.py): la deploy se creează unul nou, cele vechi se șterg la activare.
// Worker-ul nou NU se activează singur: așteaptă „Update” din bara paginii (ptx/ptx.js) sau închiderea tuturor filelor.
const CACHE = "polytabletop-@@VER@@";
/*fff-upd*/self.addEventListener("message", e => { if (e.data && (e.data === "SKIP_WAITING" || e.data.type === "SKIP_WAITING")) self.skipWaiting(); });
const FILES = ["./", "index.html", "jocuri/index.html", "ptx/ptx.js", "ptx/ptx-ui.js", "ptx/ptl.js", "ptx/ptx.css", "ptx/qr.js", "play/", "play/scene.js", "play/scene3d.js", "play/scene_fx.js", "play/pkg/polytabletop_web.js", "jocuri/embed/game.js", "jocuri/embed/player.js", "jocuri/embed/engine.js", "jocuri/embed/dom.js", "jocuri/embed/icons.js", "jocuri/embed/lang.js", "jocuri/embed/player.css", "jocuri/embed/panels.css", "jocuri/embed/i18n/en.json", "manifest.webmanifest", "icon.svg", "icon-192.png", "icon-512.png", "icon-maskable-512.png"];
const MAX_ENTRIES = 250;   // a visitor browsing 1200 game pages must not fill the quota: oldest non-core entries are evicted (FIFO)
const CORE = new Set(FILES.map(f => new URL(f, self.registration.scope).pathname));
async function trim(c) {
  const ks = await c.keys();
  for (const k of ks.slice(0, Math.max(0, ks.length - MAX_ENTRIES))) if (!CORE.has(new URL(k.url).pathname)) await c.delete(k);
}
// The engine (play/pkg) is deployed by CI: while it is missing the server answers 404 (never cached: only complete 200 responses are stored) and a host
// could answer 200 with an HTML page for it; that must never replace a good cached engine, so a pkg/ response that is HTML is not stored either.
const soft404 = res => /\/play\/pkg\//.test(new URL(res.url).pathname) && /text\/html/i.test(res.headers.get("content-type") || "");
const OFFLINE = '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><title>PolyTabletop</title><body style="font:16px system-ui;margin:2rem"><h1>PolyTabletop</h1><p>Offline. Reconnect and reload.</p>';
self.addEventListener("install", e => {
  // cache: "reload" = direct de pe server, nu din cache-ul HTTP al browserului (altfel worker-ul nou ar putea reține fișierele vechi)
  // Paginile, scripturile și stilurile sunt esențiale: dacă una nu se descarcă, instalarea eșuează și rămân worker-ul și cache-ul vechi.
  // Opționale: motorul (play/pkg îl publică CI și poate lipsi o vreme), manifestul și iconițele.
  const req = f => new Request(f, { cache: "reload" }), optional = f => /^(play\/pkg\/|manifest|icon)/.test(f);
  e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.filter(f => !optional(f)).map(req)).then(() => Promise.all(FILES.filter(optional).map(f => c.add(req(f)).catch(() => {}))))));
});
self.addEventListener("activate", e => {
  e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== CACHE && !k.startsWith("polytabletop-wasm")).map(k => caches.delete(k)))).then(() => self.clients.claim()));
});
// A game page tells the worker what it has just loaded (itself, the player modules, the engine file, the language files): they are stored now, so the page
// and the game work offline after the FIRST visit (requests made before the worker took control are not seen by the fetch handler).
self.addEventListener("message", e => {
  const d = e.data;
  if (!d || !Array.isArray(d.keep)) return;
  e.waitUntil((async () => {
    const scope = new URL(self.registration.scope).pathname;
    for (const u of d.keep.slice(0, 60)) {
      let url; try { url = new URL(String(u), self.registration.scope); } catch (x) { continue; }
      if (url.origin !== location.origin || !url.pathname.startsWith(scope) || url.pathname.includes("/media/")) continue;
      const key = url.pathname, wasm = /\/play\/pkg\/polytabletop_web_bg\.[0-9a-f]{10}\.wasm$/.test(key);
      if (!wasm && !/\.(html|js|css|json|tsv)$/.test(key) && !key.endsWith("/")) continue;
      try {
        const c = await caches.open(wasm ? "polytabletop-wasm" : CACHE);
        if (await c.match(key)) continue;
        const res = await fetch(key);
        if (res.status !== 200 || res.type !== "basic" || res.redirected || soft404(res)) continue;
        if (wasm) await Promise.all((await c.keys()).map(k => c.delete(k)));
        await c.put(key, res);
        if (!wasm) await trim(c);
      } catch (x) { /* offline or blocked: skip */ }
    }
  })());
});
self.addEventListener("fetch", e => {
  const r = e.request;
  if (r.method !== "GET" || r.headers.has("range")) return;
  const url = new URL(r.url);
  if (url.origin !== location.origin) return;
  const key = url.pathname;
  // capturile (WebP lossless) și clipurile (H.264) din docs/media nu se pun în cache: browserul le cere direct (cache HTTP normal)
  if (key.includes("/media/")) return;
  // the engine: its file name carries a content hash (pages.yml), so a cached copy is never stale: cache first, repeat visits do not download it again
  if (/\/play\/pkg\/polytabletop_web_bg\.[0-9a-f]{10}\.wasm$/.test(key)) {
    e.respondWith(caches.open("polytabletop-wasm").then(async c => {
      const hit = await c.match(key);
      if (hit) return hit;
      const res = await fetch(r);
      if (res.status === 200 && res.type === "basic" && !res.redirected && !soft404(res)) {
        const copy = res.clone();
        e.waitUntil(c.keys().then(ks => Promise.all(ks.map(k => c.delete(k)))).then(() => c.put(key, copy)).catch(() => {}));
      }
      return res;
    }));
    return;
  }
  // network first (updates arrive), cache as the offline fallback; ?lang=xx / ?g=id share the page entry.
  // Only complete, same-origin, non-redirected 200 responses are stored (no error pages, no partial content).
  e.respondWith(fetch(r).then(res => {
    if (res.status === 200 && res.type === "basic" && !res.redirected && !soft404(res)) {
      const copy = res.clone();
      e.waitUntil(caches.open(CACHE).then(c => c.put(key, copy).then(() => trim(c))).catch(() => {}));
    }
    return res;
  }).catch(async () => (await caches.match(key)) || (r.mode === "navigate" && key.includes("/jocuri/") ? await caches.match("jocuri/index.html") : null) || (r.mode === "navigate" ? await caches.match("index.html") : null) || (r.mode === "navigate" ? new Response(OFFLINE, { status: 503, headers: { "Content-Type": "text/html; charset=utf-8" } }) : Response.error())));
});
""".replace('@@VER@@', _h.hexdigest()[:10])
open(f'{docs}/sw.js', 'w', encoding='utf8').write(SW)
print('pagini', len(sizes), 'max', max(sizes), 'medie', sum(sizes) // len(sizes), 'cu media', nmedia, 'cu tutorial', ntut, 'lista', LIST_BYTES)
