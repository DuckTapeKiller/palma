"""Hace la tabla con la que Palma reconoce la lengua de una frase.
uso: python3 -I entrena.py <carpeta de textos> <salida.dat> [cuántos rasgos]

La carpeta tiene un archivo por lengua, <lengua>.txt, con una frase por línea. Cada rasgo es una palabra entera («=que») o de una a
cuatro letras seguidas, con «_» en los bordes de la palabra. Se guardan los que más separan las lenguas y más salen, con lo que
restan a cada una. Después: python3 -I ../injerta.py ../palma.dat <salida.dat> <palma.dat nuevo>"""
import re,math,collections,unicodedata,sys,struct
L=['es','en','fr','pt','it','ca','de','nl','gl']
W=re.compile(r"[^\W\d_]+(?:['’][^\W\d_]+)*")
def sin(t): return unicodedata.normalize('NFC',''.join(c for c in unicodedata.normalize('NFD',t) if c not in '\u0300\u0301\u0302\u0308'))
def rasgos(w):
    w=w.lower().replace('’',"'"); p='_'+w+'_'
    return ['='+w]+list(w)+[p[i:i+n] for n in (2,3,4) for i in range(len(p)-n+1)]
tam=lambda r:'w' if r[0]=='=' and len(r)>1 else len(r)
D,SAL,TOPE=sys.argv[1],sys.argv[2],int(sys.argv[3]) if len(sys.argv)>3 else 8000
C={}
for l in L:
    c=C[l]=collections.Counter()
    for t in open(f'{D}/{l}.txt',encoding='utf8'):
        ws=W.findall(t)
        for i,w in enumerate(ws):
            if w[0].isupper() and i: continue   # los nombres propios no dicen la lengua
            c.update(rasgos(w))
            # Mucha gente escribe el español sin tildes: cada palabra con tilde cuenta también sin ella.
            if l=='es' and sin(w)!=w: c.update(rasgos(sin(w)))
N={l:collections.Counter() for l in L}
for l in L:
    for r,k in C[l].items(): N[l][tam(r)]+=k
todos=sorted(set().union(*[{r for r,k in C[l].items() if k>4} for l in L]))
V=collections.Counter(map(tam,todos)); P={}
for r in todos:
    t=tam(r); v=[math.log((C[l][r]+.3)/(N[l][t]+.3*V[t])) for l in L]
    f=[C[l][r]/N[l][t] for l in L]
    P[r]=(v,(max(f[:2])+.3*max(f))*(max(v)-min(v)))
el=sorted(sorted(todos,key=lambda r:-P[r][1])[:TOPE])
o=(' '.join(L)+'\n').encode()
for r in el:
    v,b=P[r][0],r.encode(); o+=bytes([len(b)])+b+bytes(min(120,round((max(v)-x)*10)) for x in v)
with open(SAL,'wb') as f: f.write(b'PALMA1'+bytes([7])+b'idiomas'+struct.pack('<I',len(o))+o)
print(f'{len(el)} rasgos de {len(todos)}, {len(o)//1000} kB')
