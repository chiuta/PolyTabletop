#!/usr/bin/env python3
"""Pipeline for the mk/pl/rmy/sr game title+rules files (data/i18n/titles_X_<lang>.tsv).

  x.py prep               -> $W/w/NN.txt work units (40 games each), $W/dict.txt (repeated sentences)
  x.py build <lang>...    -> assembles titles_X_<lang>.tsv from translations (only complete games are written;
                             the rest falls back to Romanian at runtime)
  x.py validate <lang>... -> checks the written files (1200 ids, no empty fields, tokens kept, script, lengths)

Translation inputs (UTF-8, one `key ||| text` per line), in $W (default /tmp/i18n_x):
  d/*.<lang>   keys D<n>   repeated sentences listed in dict.txt
  u/*.<lang>   keys <id>.T (title) and <id>.<k> (sentence k of game <id>), as listed in w/NN.txt
  c/*.<lang>   full games, `id ||| title ||| rules` (override the sentence assembly)
Sentences starting with `Moves: ` without an English parenthesised gloss are translated automatically by
replacing the prefix (MOVES below); give them explicitly in u/ to override.
Sentences are joined with a single space.
"""
import sys,os,re,glob,collections,json
W=os.environ.get('W','/tmp/i18n_x')
REPO=os.path.abspath(os.path.join(os.path.dirname(__file__),'../..'))
D=REPO+'/polytabletop-games/data/i18n/'
MOVES={'mk':'Потези:','pl':'Posunięcia:','rmy':'Mutări:','sr':'Потези:','rue':'Ходы:','sk':'Ťahy:','tr':'Hamleler:','eo':'Movoj:','uk':'Ходи:','tt':'Ходлар:','la':'Motus:'}
def outf(lang): return D+(f'titles_{lang}.tsv' if lang in ('sk','tr','uk','tt') else f'titles_X_{lang}.tsv')
def load_src():
    en={};order=[]
    for f in sorted(glob.glob(D+'titles_[0-9A-Z]*.tsv')):
        for l in open(f,encoding='utf8'):
            l=l.rstrip('\n')
            if not l or l[0]=='#':continue
            p=l.split('\t',3)
            if p[1]=='en':
                if p[0] not in en: order.append(p[0])
                en[p[0]]=(p[2],p[3])
    return order,en
def split(t):
    p=re.split(r'(?<=[.;!?])\s+',t);out=[]
    for s in p:
        if out and (re.search(r'(e\.g\.|i\.e\.|vs\.|no\.)$',out[-1]) or out[-1].count('(')>out[-1].count(')') or out[-1].count('„')>out[-1].count('”') or out[-1].count('"')%2): out[-1]+=' '+s
        else: out.append(s)
    return out
auto=lambda s: s.startswith('Moves: ') and not re.search(r'\([A-Za-z][^)]*\)',s)
def games():
    order,en=load_src();g=[]
    for i in order:
        s=split(en[i][1]);assert ' '.join(s)==en[i][1],i
        g.append((i,en[i][0],s))
    return g
def dictionary(g):
    c=collections.Counter(x for _,_,s in g for x in s)
    rep=sorted([s for s,n in c.items() if n>=2 and not auto(s)],key=lambda s:-c[s])
    return rep
def prep():
    g=games();rep=dictionary(g);D_={s:k for k,s in enumerate(rep)}
    os.makedirs(W+'/w',exist_ok=True)
    open(W+'/dict.txt','w',encoding='utf8').write(''.join(f'D{k}: {s}\n' for k,s in enumerate(rep)))
    for n in range(0,len(g),40):
        with open(f'{W}/w/{n//40+1:02d}.txt','w',encoding='utf8') as o:
            for i,t,s in g[n:n+40]:
                o.write(f'{i}.T: {t}\n')
                for k,x in enumerate(s):
                    if x not in D_ and not auto(x): o.write(f'{i}.{k}: {x}\n')
def readkv(pat):
    m={}
    for f in sorted(glob.glob(pat)):
        for l in open(f,encoding='utf8'):
            l=l.strip()
            if ' ||| ' in l:
                k,v=l.split(' ||| ',1);m[k.strip()]=v.strip()
    return m
def build(lang):
    g=games();rep=dictionary(g);D_={s:k for k,s in enumerate(rep)}
    dd=readkv(f'{W}/d/*.{lang}');uu=readkv(f'{W}/u/*.{lang}')
    old={}
    if os.path.exists(f'{W}/titles_orig.{lang}'):
        for l in open(f'{W}/titles_orig.{lang}',encoding='utf8'):
            q=l.rstrip('\n').split('\t')
            if len(q)>=3 and q[0] and q[0][0]!='#': old[q[0]]=q[2]
    full={}
    for f in sorted(glob.glob(f'{W}/c/*.{lang}')):
        for l in open(f,encoding='utf8'):
            p=[x.strip() for x in l.strip().split(' ||| ')]
            if len(p)==3: full[p[0]]=(p[1],p[2])
    rows=[];old={}
    fn=outf(lang)
    if os.path.exists(fn):  # keep existing rows (titles, earlier rules); only games completed now are replaced
        for l in open(fn,encoding='utf8'):
            p=l.rstrip('\n').split('\t')
            if len(p)==4 and p[1]==lang: old[p[0]]=(p[2],p[3])
    for i,t,s in g:
        if i in full: rows.append((i,)+full[i]);continue
        tt=old.get(i,('',''))[0] or uu.get(f'{i}.T');parts=[]
        for k,x in enumerate(s):
            v=uu.get(f'{i}.{k}')
            if v is None and x in D_: v=dd.get(f'D{D_[x]}')
            if v is None and auto(x): v=MOVES[lang]+' '+x[len('Moves: '):]
            parts.append(v)
        if tt is None or any(p is None for p in parts):
            if i in old: rows.append((i,)+old[i])
            continue
        rows.append((i,tt,' '.join(parts)))
    with open(outf(lang),'w',encoding='utf8') as o:
        o.write(f'# {lang}: titles and rules ({lang}), id<TAB>lang<TAB>title<TAB>rules\n')
        for i,t,r in rows: o.write(f'{i}\t{lang}\t{t}\t{r}\n')
    print(lang,'games written',len(rows),'/',len(g))
def validate(lang):
    order,en=load_src();rows={};bad=0;sus=0
    for l in open(outf(lang),encoding='utf8'):
        l=l.rstrip('\n')
        if not l or l[0]=='#':continue
        p=l.split('\t')
        if len(p)!=4 or p[1]!=lang or not p[2].strip() or (not p[3].strip() and lang!='rue') or '\\' in l: print('BAD',l[:80]);bad+=1;continue
        rows[p[0]]=p
    miss=[i for i in order if i not in rows]
    for i,p in rows.items():
        if i not in en: print('EXTRA',i);sus+=1;continue
        e=en[i][1]
        if lang=='rue' and not p[3]: continue
        if p[3]==e or len(p[3])>1700 or len(p[3])<0.4*len(e)-10: print('LEN',i,len(p[3]),len(e));sus+=1
        if lang in('mk','sr','uk','tt') and not re.search('[А-Яа-я]',p[3]): print('NOCYR',i);sus+=1
        for t in set(re.findall(r'\b[a-h][1-8][a-h][1-8]\b',e)):
            if t not in p[3]: print('TOK',i,t);sus+=1
    print(lang,'rows',len(rows),'missing',len(miss),'bad',bad,'suspicious',sus)
    return not miss and not bad and not sus
if __name__=='__main__':
    c=sys.argv[1]
    if c=='prep': prep()
    elif c=='build': [build(l) for l in sys.argv[2:]]
    elif c=='validate': sys.exit(0 if all([validate(l) for l in sys.argv[2:]]) else 1)
