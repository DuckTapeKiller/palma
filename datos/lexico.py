"""Reúne en una tabla lo que Palma sabe de cada palabra.
uso: python3 -I lexico.py <formas.tsv> <cuenta.tsv> <lex.tsv> <salida.tsv> <spa de UniMorph> <genero.tsv> [lista de rechazadas]
Entra: las formas de los diccionarios (palma-datos formas), las veces que sale cada palabra en Wikipedia (palma-datos cuenta) y
las categorías de AnCora, GSD y UniMorph (preparar.py de la primera prueba de tildes).
Sale: palabra, clase gramatical, frecuencia (log2), origen y, si los textos no dejan duda, género (m, f) y número (s, p). Origen: d diccionario, v solo con «vos», u de UniMorph, x vista en Wikipedia, n nombre propio."""
import sys,unicodedata,math
F,C,L,S=sys.argv[1:5]; U=sys.argv[5]; GE=sys.argv[6]; RE=open(sys.argv[7],'w',encoding='utf8') if len(sys.argv)>7 else None
st=lambda w:unicodedata.normalize('NFC',''.join(c for c in unicodedata.normalize('NFD',w) if c!='\u0301'))
VOS=1<<31
# formas que los diccionarios admiten y la norma no, o que solo son letras sueltas
FUERA=set('dí íd ó fé á é ú í aún_ ierra ierras ierran ierre ierres ierren ierro'.split())
# palabras corrientes que los diccionarios no traen, comprobadas a mano una a una en el diccionario académico o de uso general
def lista(n): return {w for l in open(__file__.replace('lexico.py',n),encoding='utf8') for w in l.split('#')[0].split()}
MAS=lista('palabras_propias.txt'); NO=lista('palabras_malas.txt'); FUERA|=NO
def coarse(t):
    p=t.split('.')
    if p[0]=='V' and len(p)>=4 and p[1]!='PTC': return f'V{p[1][:1]}{p[2][:2]}{p[3]}'
    if p[0]=='PRON': return 'P'+(p[1] if len(p)>1 else '')+(p[2] if len(p)>2 else '')
    return t.replace('.','')
dic={}
for l in open(F,encoding='utf8'):
    w,b=l.rstrip('\n').split('\t'); w=unicodedata.normalize('NFC',w)
    if w not in FUERA and w.replace('-','').isalpha(): dic[w]='v' if int(b)==VOS else 'd'
for w in MAS: dic.setdefault(w,'d')
for l in open(U,encoding='utf8'):
    c=l.rstrip('\n').split('\t')
    if len(c)>2:
        for w in (c[0],c[1]):
            w=unicodedata.normalize('NFC',w)
            if w not in dic and w not in FUERA and w.replace('-','').isalpha() and w.islower() and len(w)>1: dic[w]='u'
cta={}
for l in open(C,encoding='utf8'):
    w,a,b=l.rstrip('\n').split('\t'); cta[w]=(int(a),int(b))
# UniMorph recoge también erratas sin tilde (dia, comics): si la forma con ella es mucho más corriente, fuera
bien={}
for w,o in dic.items():
    if o=='d' and st(w)!=w: bien[st(w)]=max(bien.get(st(w),0),cta.get(w,(0,0))[0])
for w in [w for w,o in dic.items() if o=='u' and st(w)==w and bien.get(w,0)>=20*(cta.get(w,(0,0))[0]+1)]: del dic[w]
cla={}
for l in open(L,encoding='utf8'):
    w,ts=l.rstrip('\n').split('\t'); m={}
    for x in ts.split(' '):
        if x: t,p=x.rsplit(':',1); t=coarse(t); m[t]=m.get(t,0)+float(p)
    cla[w]='/'.join(sorted(t for t,p in m.items() if p>=.15)[:4])
sin={}
for w in dic: sin.setdefault(st(w.lower()),[]).append(w)
AB='abcdefghijklmnñopqrstuvwxyzáéíóúü'
def vecinas(w):
    for i in range(len(w)+1):
        a,b=w[:i],w[i:]
        if b: yield a+b[1:]
        if len(b)>1: yield a+b[1]+b[0]+b[2:]
        for c in AB:
            yield a+c+b
            if b: yield a+c+b[1:]
ex=nom=re_=0
for w,(a,b) in cta.items():
    if w in dic or w in FUERA or not w.replace('-','').isalpha() or len(w)<2: continue
    if w.islower():
        if a<12: continue
        k=st(w)
        if k in sin: 
            if RE: RE.write(f'{w}\t{a}\ttilde\t{sin[k][0]}\n')
            re_+=1; continue                                   # solo cambia la tilde: es la errata más corriente
        if len(w)>4:
            m=max(((cta.get(v,(0,0))[0],v) for v in vecinas(w) if v in dic),default=(0,''))
            if m[0]>=a*25:
                if RE: RE.write(f'{w}\t{a}\t{m[0]}\t{m[1]}\n')
                re_+=1; continue
        dic[w]='x'; ex+=1
    elif w[0].isupper() and w[1:].islower() and b>=6 and b>4*a:
        # nombre propio. Si le falta la tilde de otro mucho más corriente, no entra (Mexico, Garcia)
        dic[w]='n'; nom+=1
n2=0
por={}
for w,o in dic.items():
    if w in cta and w[0].isupper() and w[1:].islower(): por.setdefault(st(w),[]).append(w)
for k,v in por.items():
    if len(v)>1:
        t=max(v,key=lambda x:cta[x][1])
        for x in v:
            if dic[x]=='n' and cta[t][1]>=30*cta[x][1]: del dic[x]; n2+=1
gen={}
for l in open(GE,encoding='utf8'):
    w,*c=l.rstrip('\n').split('\t'); ms,fs,mp,fp=map(int,c); n=ms+fs+mp+fp
    # el artículo masculino delante de a- tónica (el agua) no dice nada del género
    a=st(w).lstrip('h').startswith('a'); g=''
    if n>=12:
        if ms+mp>=.985*n and not a or a and mp>=12 and mp>=.985*(mp+fp) and fs==0: g+='m'
        elif fs+fp>=.985*n: g+='f'
        if ms+fs>=.985*n: g+='s'
        elif mp+fp>=.985*n: g+='p'
    if g: gen[w]=g
with open(S,'w',encoding='utf8') as f:
    for w in sorted(dic,key=lambda x:x.encode()):
        a,b=cta.get(w,(0,0)); n=b if dic[w]=='n' or not w.islower() else a; f.write(f"{w}\t{cla.get(w,'')}\t{int(math.log2(n+1))}\t{dic[w]}\t{gen.get(w,'')}\n")
print('palabras',len(dic),'vistas en Wikipedia',ex,'nombres',nom-n2,'rechazadas',re_,'clases',len(set(cla.values())))
