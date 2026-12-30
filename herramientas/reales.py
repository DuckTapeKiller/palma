# Mide los avisos del motor contra los mensajes anotados. uso: python3 -I reales.py <mensajes_reales.tsv> <mensajes_anotados.txt> <avisos.tsv>
import sys,re,collections
real,anot,av=sys.argv[1:4]
ids=[l.split('\t')[0] for l in open(real,encoding='utf8')]; ln={i:str(k+1) for k,i in enumerate(ids)}
gold=collections.defaultdict(list)
for l in open(anot,encoding='utf8'):
    if l[0]=='#' or not l.strip(): continue
    i,*r=l.split()
    for x in r:
        d='?' in x; x=x.replace('?','').replace('!',''); a,b=x.split('>'); b=b.split('#')[0]; gold[ln[i]].append([a,b,d,False])
ok=mal=0; M=[]
for l in open(av,encoding='utf8'):
    n,r,c,ctx,msg=l.rstrip('\n').split('\t')[:5]; e,p=c.split(' → ',1); p1=p.split(' / ')[0].lstrip('¿¡')
    g=[x for x in gold[n] if x[0].lower()==e.lower() and not x[3]]
    if r in('apertura','espacios','signo-doble','mayuscula'): continue
    if g:
        x=g[0]; x[3]=True
        if x[2]: continue
        if x[1].lower()==p1.lower(): ok+=1
        else: M.append(('OTRA FORMA',n,c,ctx))
    else: M.append((r,n,c,ctx))
tot=sum(1 for v in gold.values() for x in v if not x[2])
print(f'anotados {tot}, hallados {ok} ({100*ok/tot:.0f}%), otros avisos {len(M)}')
for m in M: print(*m,sep=' | ')
print('PERDIDOS',' ; '.join(f'{n}:{x[0]}>{x[1]}' for n,v in gold.items() for x in v if not x[3] and not x[2]))
