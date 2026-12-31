"""Pasa las reglas de LanguageTool (rules.jsonl) al formato que lee `palma-core/src/patrones.rs`.
uso: python3 -I convierte.py <carpeta del paquete> <salida.txt> [elegidas.txt ejemplos.tsv]
Sin lista convierte todas las de nivel 1 y 2; con ella, además, deja en ejemplos.tsv las frases con que LanguageTool prueba las elegidas.

Una línea por pieza, con los campos separados por tabuladores:
  L  etiquetas gramaticales del diccionario, separadas por espacios
  C  un conjunto de palabras (se citan por su número de orden)
  R  regla: nombre, grupo (t tildes, c confusiones, g gramática, o ortografía), prioridad
  M  mensaje        S  propuesta: trozos `=texto` o `<ficha>:<caja>:<expresión>␟<cambio>`
  P  patrón         A  contexto que anula la regla (c: distingue mayúsculas)
  T  condición de una ficha: marcas, mínimo, máximo, salto, texto, etiqueta
  X  excepción de la ficha anterior, con su sitio (0 la misma, - la de antes, + la de después)
  & |  las n condiciones siguientes, todas o alguna"""
import json,re,sys
import sre_parse,sre_constants as K
D,SAL=sys.argv[1:3]
ELE={l.split('#')[0].strip() for l in open(sys.argv[3],encoding='utf8')}-{''} if len(sys.argv)>3 else None
LU='A-ZÁÉÍÓÚÜÑÀÈÌÒÙÂÊÎÔÛÇ'; LL='a-záéíóúüñàèìòùâêîôûç'; PU=r'!-/:-@\[-`{-~¡¿«»“”‘’…—–·'
GRUPO={'DIACRITICS':'t','CONFUSIONS':'c','CONFUSIONS2':'c','CONTEXT':'c','INCORRECT_EXPRESSIONS':'c','MISSPELLING':'o','CAMBIOS_NORMA':'o','PROPER_NOUNS':'o','CASING':'o'}
class No(Exception): pass

def expresion(p,cs):
    """La expresión de Java como la entiende regex-lite."""
    if '(?-i)' in p: cs=True
    p=re.sub(r'\(\?-?[iu]+\)','',p)
    if '(?=' in p or '(?!' in p or '(?<' in p: raise No('mira adelante o atrás')
    lu,ll=(LU,LL) if cs else (LL,LL)
    cl={r'\p{Lu}':lu,r'\p{Ll}':ll,r'\p{L}':LU+LL if cs else LL,r'\p{P}':PU,r'\p{N}':'0-9'}
    o='';i=0;d=False
    while i<len(p):
        k=next((k for k in cl if p.startswith(k,i)),None)
        if k: o+=cl[k] if d else '['+cl[k]+']'; i+=len(k); continue
        c=p[i]
        if c=='\\': o+=p[i:i+2]; i+=2; continue
        if c=='[' and not d: d=True
        elif c==']' and d and p[i-1]!='[': d=False
        elif c=='[' and d: c='\\['
        o+=c if cs else c.lower(); i+=1
    if '\\p' in o or '\\P' in o: raise No('clase desconocida')
    re.compile(o)
    return o,cs

def cadenas(p,tope=6000):
    """Todas las cadenas que admite, o None si son infinitas o demasiadas."""
    def seq(t):
        o={''}
        for op,a in t:
            x=uno(op,a)
            if x is None: return None
            o={i+j for i in o for j in x}
            if len(o)>tope: return None
        return o
    def uno(op,a):
        if op==K.LITERAL: return {chr(a)}
        if op==K.IN:
            r=set()
            for q,v in a:
                if q==K.LITERAL: r.add(chr(v))
                elif q==K.RANGE and v[1]-v[0]<12: r|={chr(c) for c in range(v[0],v[1]+1)}
                else: return None
            return r
        if op==K.BRANCH:
            r=set()
            for y in a[1]:
                z=seq(y)
                if z is None: return None
                r|=z
            return r
        if op==K.SUBPATTERN: return seq(a[-1])
        if op in(K.MAX_REPEAT,K.MIN_REPEAT):
            lo,hi,s=a
            z=seq(s) if hi<=4 else None
            if z is None: return None
            o=set();c={''}
            for i in range(hi+1):
                if i>=lo: o|=c
                c={x+y for x in c for y in z}
                if len(c)>tope: return None
            return o
        if op==K.AT: return {''}
        return None
    return seq(sre_parse.parse(p))

CON={}
def texto(d,cs0):
    t=d.get('text') or ''
    cs=d['case_sensitive']=='yes' if 'case_sensitive' in d else cs0
    if not t: return '',False
    if d.get('regexp')=='yes':
        p,cs=expresion(t,cs); c=cadenas(p)
        if c is None: return '~'+p,cs
        c-={''}
        if not c: raise No('conjunto vacío')
        if len(c)>1: return '#'+str(CON.setdefault(' '.join(sorted(c)),len(CON))),cs
        return '='+c.pop(),cs
    return '='+(t if cs else t.lower()),cs

SABE={'el','text','regexp','postag','postag_regexp','marked','min','max','skip','inflected','spacebefore','case_sensitive','exceptions','scope','negate','negate_pos','children'}
def ficha(d,cs0,o,letra='T'):
    if d.get('el') in('and','or'):
        o.append('&|'[d['el']=='or']+'\t%d'%len(d['children'])+('\tm' if d.get('marked') else ''))
        for c in d['children']: ficha(c,cs0,o)
        return
    malo=set(d)-SABE
    if malo or d.get('el','token') not in('token','exception'): raise No(f"{d.get('el')} {malo}")
    t,cs=texto(d,cs0); m=''
    for si,k in(('c',cs),('i',d.get('inflected')=='yes'),('n',d.get('negate')=='yes'),('N',d.get('negate_pos')=='yes'),('m',d.get('marked')),('s',d.get('spacebefore')=='yes'),('S',d.get('spacebefore')=='no')):
        if k: m+=si
    pt=d.get('postag') or ''
    if pt: pt=pt if d.get('postag_regexp')=='yes' else re.escape(pt); re.compile(pt)
    n=lambda k,x:99 if int(d.get(k,x))<0 else int(d.get(k,x))
    if letra=='X': o.append('\t'.join(['X',{'current':'0','previous':'-','next':'+'}[d.get('scope','current')]+m,t,pt]))
    else: o.append('\t'.join(['T',m,str(n('min',1)),str(n('max',1)),str(n('skip',0)),t,pt]))
    for e in d.get('exceptions',[]): ficha(e,cs,o,'X')

CAJA={'':'.','preserve':'p','startupper':'U','startlower':'L','allupper':'M','alllower':'m','firstupper':'U'}
def plantilla(t):
    """Parte la plantilla en texto fijo y referencias a las fichas."""
    s=[]
    for x in re.split(r'(<match[^>]*/>|<match[^>]*>.*?</match>|\\\d+)',t):
        if not x: continue
        if x[0]=='\\': s.append(f'{x[1:]}:.:'); continue
        if x.startswith('<match'):
            a=dict(re.findall(r'([\w]+)="([^"]*)"',x))
            if set(a)-{'no','regexp_match','regexp_replace','case_conversion'}: raise No('referencia '+str(set(a)))
            r=''
            if 'regexp_match' in a:
                p=a['regexp_match']; ci='(?i)' if re.match(r'\(\?[iu]*i',p) else ''
                p,_=expresion(p,True); r=ci+p+'\x1f'+re.sub(r'\$(\d)',r'${\1}',a['regexp_replace'])
            s.append(f"{a['no']}:{CAJA[a.get('case_conversion','')]}:{r}"); continue
        s.append('='+x)
    return s
def mensaje(r):
    t=r['message_template'] or r['message']
    t=re.sub(r'\s*\n\s*',' ',t); t=re.sub(r'</?suggestion>','"',t)
    # Las comillas y las abreviaturas, como en los demás mensajes de Palma.
    t=re.sub(r"(?<![\w])'([^']+)'",r'"\1"',t)
    p=re.split(r'(<match[^>]*/>)',t); k=0
    for i in range(0,len(p),2):
        q=''
        for c in p[i]:
            if c=='"': q+='«»'[k%2]; k+=1
            else: q+=c
        p[i]=q
    t=''.join(p)
    return t.replace('del v. ','del verbo ').replace('un v. ','un verbo ').replace('con tile','con tilde').replace('con acento:','con tilde:').replace('(v. ','(verbo ').replace('El v. ','El verbo ').replace('decir«','decir «').replace('O revise','O revisa').replace('Quería decir','Querías decir')

etq=set(open(__file__.replace('convierte.py','etiquetas.txt'),encoding='utf8').read().split())
o=[];fuera={};n=0
for r in map(json.loads,open(D+'/rules.jsonl',encoding='utf8')):
    if not r['enabled'] or r['level']>2 or ELE is not None and r['id'] not in ELE: continue
    try:
        if not r['pattern'] or r.get('min_prev_matches') or r.get('distance_tokens') or not r['suggestions']: raise No('sin patrón o sin propuesta')
        q=['\t'.join(['R',r['id'],GRUPO.get(r['category'],'g'),str(r['priority'])]),'\t'.join(['M']+plantilla(mensaje(r)))]
        for g in r['suggestions']: q.append('\t'.join(['S']+plantilla(g['template'])))
        for letra,p in [('P',r['pattern'])]+[('A',a) for a in r.get('antipatterns') or []]:
            cs=p.get('case_sensitive')=='yes'; q.append(letra+('\tc' if cs else ''))
            for d in p['tokens']: ficha(d,cs,q)
        o+=q;n+=1
    except (No,re.error) as e: fuera[r['id']]=str(e)
with open(SAL,'w',encoding='utf8') as f:
    f.write('L\t'+' '.join(sorted(etq))+'\n')
    for c in CON: f.write('C\t'+c+'\n')
    f.write('\n'.join(o)+'\n')
print(n,'reglas;',len(CON),'conjuntos; fuera',len(fuera))
if ELE:
    with open(sys.argv[4],'w',encoding='utf8') as f:
        f.write('# regla, bien o mal, frase. De LanguageTool.\n')
        for t in map(json.loads,open(D+'/tests.jsonl',encoding='utf8')):
            if t['verified'] and t['rule'] in ELE and t['type'] in('wrong','correct'): f.write(f"{t['rule']}\t{'mal' if t['type']=='wrong' else 'bien'}\t{re.sub(chr(92)+'s+',' ',t['text'])}\n")
    for k in sorted(set(ELE)&set(fuera)): print('  no se puede leer:',k,fuera[k])
elif fuera:
    import collections; print(collections.Counter(fuera.values()).most_common(20))
