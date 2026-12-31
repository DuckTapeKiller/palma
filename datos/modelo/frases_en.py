"""De los textos abiertos, párrafos limpios: uno por renglón. python frases_en.py <carpeta de lo bajado> <salida>"""
import gzip,json,re,sys,random
B,O=sys.argv[1:3]; random.seed(5)
RARO=re.compile(r'[\{\}\[\]<>|\\=_*#^~]|https?:|www\.|\.com|\.org|[^\x00-\x7f‘’“”–—…£€éèêëáàâäíìîïóòôöúùûüñçÉÁ½°]')
def frases(t):
    for p in t.split('\n'):
        p=re.sub(r'\s+',' ',p).strip()
        if len(p)<40 or len(p)>4000 or not re.search(r'[.!?]["”’)]?$',p): continue
        for f in re.split(r'(?<=[.!?]["”’)])\s+(?=["“‘(A-Z])|(?<=[.!?])\s+(?=["“‘(A-Z])',p):
            n=f.count(' ')+1
            if 4<=n<=48 and re.match(r'["“‘(A-Z]',f) and f[-1] in '.!?"”)’' and not RARO.search(f) and sum(c.isdigit() for c in f)<=len(f)*.12 and f.count('"')%2==0 and (f.count('(')==f.count(')')): yield f
def lee(f):
    try:
        for l in gzip.open(f,'rt',encoding='utf8'):
            yield json.loads(l)
    except (EOFError,json.JSONDecodeError): pass
def guarda(n,l,cuantas):
    l=list(dict.fromkeys(l)); random.shuffle(l)
    open(f'{O}/{n}.pr','w',encoding='utf8').write('\n'.join(l[:6000])+'\n'); l=l[6000:6000+cuantas]
    open(f'{O}/{n}.tr','w',encoding='utf8').write('\n'.join(l)+'\n'); print(n,len(l),sum(x.count(' ')+1 for x in l)//10**6,'M palabras',flush=True)
# Hansard: dos años de cada tres se quedan fuera; se quita el nombre de quien habla.
r=[]
for i,d in enumerate(lee(B+'/hans.gz')):
    if i%2: continue
    t=re.sub(r'(?m)^[A-Z][^:\n]{2,60}: ','',d['text']); f=list(frases(t)); r+=random.sample(f,min(len(f),900))
guarda('hans',r,900000)
r=[]
for d in lee(B+'/news.gz'):
    if d['source'][5:] in ('globalvoices','milwaukeenns','newcanadianmedia','360info','freedom','thepublicrecord','oxpeckers','minorityafrica','mekongeye'): r+=frases(d['text'])
guarda('news',r,600000)
r=[]
for d in lee(B+'/wiki.gz'):
    if d['metadata']['wiki']=='wikipedia.com' and d['metadata']['namespace']=='0': r+=frases(d['text'].split('\nReferences')[0])
guarda('wiki',r,600000)
r=[]
for l in open(B+'/eng_sentences_detailed.tsv',encoding='utf8'):
    c=l.rstrip('\n').split('\t')
    if c[3]=='\\N' or c[3]=='' or RARO.search(c[2]) or not re.search(r'[.!?]["”]?$',c[2]) or not 3<=c[2].count(' ')+1<=40: continue
    if re.search(r'\b(Tom|Mary)\b',c[2]) and random.random()<.8: continue
    r.append(c[2])
guarda('tato',r,700000)
