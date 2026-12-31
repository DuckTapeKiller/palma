"""Pasa las reglas inglesas de LanguageTool (XML) al formato que lee `palma-core/src/patrones.rs`.
uso: python3 -I convierte.py <carpeta con grammar.xml y disambiguation.xml> <reglas.txt> <ejemplos.tsv> [elegidas.txt]
Sin lista convierte todas las que se pueden leer; con ella, solo esas. En ejemplos.tsv quedan las frases con que LanguageTool prueba cada una.

El formato es el de `datos/languagetool/convierte.py`, con estos añadidos:
  D  regla que decide qué es cada palabra antes de mirar las demás: nombre, acción (filter, filterall, remove, add, replace), etiqueta
  W  lo que se pone o se quita en cada ficha: lema, etiqueta
  T  el texto puede ser `@<ficha>:<caja>:<cambio>`, lo mismo que otra ficha
  S  y M: `*<ficha>:<caja>:<etiqueta>␟<e|r>␟<lema>␟<cambio de la etiqueta>`, otra forma de esa palabra
Los grupos de palabras (`chunk`) no se leen: Palma no los calcula. Una regla que los usa se convierte sin esa condición, y son sus ejemplos y
los textos de medir los que dicen si sigue valiendo."""
import collections,html,re,sys
import xml.etree.ElementTree as ET
try: import re._parser as sre_parse, re._constants as K
except ImportError: import sre_parse,sre_constants as K
AQUI=__file__.rsplit('/',1)[0]
D,SAL,EJ=sys.argv[1:4]
SIN_TODO=len(sys.argv)>4 and sys.argv[4]=='-'
LISTA=[l.strip() for l in open(sys.argv[4],encoding='utf8') if l.strip() and not l.startswith('//')] if len(sys.argv)>4 and not SIN_TODO else None
ELE={l.rstrip('*') for l in LISTA} if LISTA else None
SIN={l[:-1] for l in LISTA if l.endswith('*')} if LISTA else set()
PRI={a:int(b) for a,b in (l.rstrip('\n').split('\t') for l in open(AQUI+'/prioridades.txt',encoding='utf8'))}
# LanguageTool las da por erratas; en Palma son palabras que se confunden.
CONFUNDE=r'(MODAL_OF|COULD_OF|HAD_OF|AFFECT|ACCEPT_|ADVICE_|ITS?_(IS|TO_IT_S|HAS|ARE)|LETS_|(COMPARISONS|OTHER|RATHER)_THEN|THEIR_|THERE_(THEIR|OWN)|WERE_(WE_RE|WHERE|WEAR)|WHOS|YOURE?(_|#|$)|LOOSE_|LOSE_|QUIET_|PASSED_)'
GRUPO={'TYPOS':'o','COMPOUNDING':'o','MULTITOKEN_SPELLING':'o','PROPER_NOUNS':'o','CONFUSED_WORDS':'c','PUNCTUATION':'s','TYPOGRAPHY':'s','CASING':'s'}
LU='A-ZÀ-ÖØ-Þ'; LL='a-zß-öø-ÿ'; PU=r'!-/:-@\[-`{-~¡¿«»“”‘’…—–·'
class No(Exception): pass

def carga(f):
    s=open(f,encoding='utf8').read()
    ent=dict(re.findall(r'<!ENTITY\s+([\w.-]+)\s+"([^"]*)"',s)); ent.update(re.findall(r"<!ENTITY\s+([\w.-]+)\s+'([^']*)'",s))
    s=re.sub(r'<\?xml-stylesheet[^>]*\?>','',s); s=re.sub(r'<!DOCTYPE.*?\]>','',s,flags=re.S)
    for _ in range(6): s=re.sub(r'&([\w.-]+);',lambda m: ent.get(m[1],m[0]) if m[1] not in('amp','lt','gt','quot','apos') else m[0],s)
    return ET.fromstring(s)

def expresion(p,cs):
    """La expresión de Java como la entiende regex-lite."""
    if '(?-i)' in p: cs=True
    if '(?i)' in p or '(?iu)' in p: cs=False
    p=re.sub(r'\(\?-?[iu]+\)','',p).replace('’',"'")
    if '(?=' in p or '(?!' in p or '(?<' in p: raise No('mira adelante o atrás')
    lu,ll=(LU,LL) if cs else (LL,LL)
    cl={r'\p{Lu}':lu,r'\p{Ll}':ll,r'\p{L}':LU+LL if cs else LL,r'\p{IsAlphabetic}':LU+LL,r'\p{P}':PU,r'\p{Punct}':PU,r'\p{Pd}':'–—-',r'\p{N}':'0-9',r'\p{Sc}':'$€£¥'}
    o='';i=0;d=False
    while i<len(p):
        k=next((k for k in cl if p.startswith(k,i)),None)
        if k: o+=cl[k] if d else '['+cl[k]+']'; i+=len(k); continue
        c=p[i]
        if c=='\\':
            if p[i+1:i+2] in "'’\"`´-,;:/&%#@!<>=~_ " and not (d and p[i+1:i+2]=='-'): o+=p[i+1:i+2]; i+=2; continue
            o+=p[i:i+2]; i+=2; continue
        if c=='[' and not d: d=True
        elif c==']' and d and p[i-1]!='[': d=False
        elif c=='[' and d: c='\\['
        elif c=='&' and d and p[i:i+2]=='&&': raise No('conjunto de Java')
        o+=c if cs else c.lower(); i+=1
    if '\\p' in o or '\\P' in o: raise No('clase desconocida')
    o=re.sub(r'(?<!\\)([*+?}])\+',r'\1',o)
    re.compile(o)
    return o,cs

def cadenas(p,tope=8000):
    """Todas las cadenas que admite, o None si son infinitas o demasiadas."""
    def seq(t):
        o={''}
        for op,a in t:
            x=uno(op,a)
            if x is None: return None
            if len(o)*len(x)>tope*4: return None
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
def texto(t,regexp,cs):
    if not t: return '',False
    t=t.replace('’',"'")
    if regexp:
        p,cs=expresion(t,cs); c=cadenas(p)
        if c is None or any(' ' in x for x in c): return '~'+p,cs
        c-={''}
        if not c: raise No('conjunto vacío')
        if len(c)>1: return '#'+str(CON.setdefault(' '.join(sorted(c)),len(CON))),cs
        return '='+c.pop(),cs
    return '='+(t if cs else t.lower()),cs

si=lambda e,k: e.get(k)=='yes'
CAJA={None:'.','preserve':'p','startupper':'U','startlower':'L','allupper':'M','alllower':'m','firstupper':'U','notashkeel':'.'}
ETIQUETAS=set()
def etiqueta(e):
    p=e.get('postag')
    if not p: return ''
    if p=='UNKNOWN': return 'UNKNOWN'
    if not si(e,'postag_regexp'): ETIQUETAS.add(p); return re.escape(p)
    if '(?!' in p or '(?<' in p or '(?=' in p: raise No('etiqueta que mira adelante')
    p=p.replace('\\p{P}','[^A-Za-z]'); re.compile(p); return p
def ficha(e,cs0,o,letra,usa,marcada=False):
    if e.tag in('and','or'):
        o.append(f"{'&' if e.tag=='and' else '|'}\t{len(e)}"+('\tm' if marcada else ''))
        for c in e: ficha(c,cs0,o,'T',usa)
        return
    if e.tag not in('token','exception'): raise No('<'+e.tag+'>')
    cs=si(e,'case_sensitive') if 'case_sensitive' in e.attrib else cs0
    t=(e.text or '').strip(); r=e.find('match')
    for x in e: t+=(x.tail or '').strip() if x.tag=='match' else ''
    if r is not None:
        a=set(r.attrib)-{'no','case_conversion','regexp_match','regexp_replace'}
        if a or t: raise No('cita con '+str(sorted(a) or 'texto'))
        c=''
        if r.get('regexp_match'): c=expresion(r.get('regexp_match'),True)[0]+'\x1f'+re.sub(r'\$(\d)',r'${\1}',r.get('regexp_replace') or '')
        t2=f"@{r.get('no')}:{CAJA[r.get('case_conversion')]}:{c}"
    else: t2,cs=texto(t,si(e,'regexp'),cs)
    ch=e.get('chunk') or e.get('chunk_re')
    if ch: usa.add('chunk')
    et=etiqueta(e)
    # Sin la condición del grupo, una excepción que solo tenía esa valdría siempre: se quita.
    if ch and letra=='X' and not t2 and not et: return
    m=''.join(k for v,k in((cs,'c'),(si(e,'inflected'),'i'),(si(e,'negate') and bool(t2),'n'),(si(e,'negate_pos'),'N'),(marcada,'m'),(e.get('spacebefore')=='yes','s'),(e.get('spacebefore')=='no','S')) if v)
    n=lambda k,x:99 if int(e.get(k,x))<0 else int(e.get(k,x))
    if letra=='X': o.append('\t'.join(['X',{'current':'0','previous':'-','next':'+'}[e.get('scope','current')]+m,t2,et])); return
    o.append('\t'.join(['T',m,str(n('min',1)),str(n('max',1)),str(n('skip',0)),t2,et]))
    for x in e.findall('exception'): ficha(x,cs,o,'X',usa)
def patron(p,o,letra,usa):
    if p.get('raw_pos'): raise No('raw_pos')
    cs=si(p,'case_sensitive'); o.append(letra+('\tc' if cs else ''))
    for e in p:
        if e.tag=='example': continue
        if e.tag=='marker':
            for x in e: ficha(x,cs,o,'T',usa,True)
        else: ficha(e,cs,o,'T',usa)

def plantilla(e,ortografia=False):
    """Parte un mensaje o una propuesta en texto fijo y citas de las fichas."""
    s=[]
    def fijo(t):
        t=re.sub(r'\s+',' ',t or '').replace('’',"'") if ortografia else re.sub(r'\s+',' ',t or '')
        for x in re.split(r'(\\\d+)',t):
            if not x: continue
            if re.fullmatch(r'\\\d+',x): s.append(f'{x[1:]}:.:')
            elif s and s[-1][0]=='=': s[-1]+=x
            else: s.append('='+x)
    fijo(e.text)
    for x in e:
        if x.tag=='suggestion':
            fijo('“'); [s.append(y) if y[0]!='=' else fijo(y[1:]) for y in plantilla(x)]; fijo('”')
        elif x.tag=='match':
            a=set(x.attrib)-{'no','case_conversion','regexp_match','regexp_replace','postag','postag_regexp','postag_replace','suppress_misspelled'}
            if a: raise No('referencia '+str(sorted(a)))
            ca=CAJA[x.get('case_conversion')]
            if x.get('postag'):
                if x.get('regexp_match'): raise No('forma y cambio a la vez')
                s.append(f"*{x.get('no')}:{ca}:{x.get('postag')}\x1f{'r' if si(x,'postag_regexp') else 'e'}\x1f{(x.text or '').strip()}\x1f{re.sub(chr(92)+'$('+chr(92)+'d)',r'${'+chr(92)+'1}',x.get('postag_replace') or '')}")
            else:
                r=''
                if x.get('regexp_match'):
                    p=x.get('regexp_match'); ci='(?i)' if re.match(r'\(\?[iu]*i',p) else ''
                    r=ci+expresion(p,True)[0]+'\x1f'+re.sub(r'\$(\d)',r'${\1}',(x.get('regexp_replace') or '').replace('\\',''))
                s.append(f"{x.get('no')}:{ca}:{r}")
        else: raise No('<'+x.tag+'> en el mensaje')
        fijo(x.tail)
    return s
def recorta(s):
    if s and s[0][0]=='=': s[0]='='+s[0][1:].lstrip()
    if s and s[-1][0]=='=': s[-1]=s[-1].rstrip()
    return [x for x in s if x!='=']

fuera=collections.Counter(); o=[]; ej=[]; n=0; con_chunk=0
apaga=lambda e: e.get('default') in('off','temp_off')
nivel=lambda e: 'picky' in (e.get('tags') or '')
PROPIAS=carga(AQUI+'/propias.xml')
for cat in list(PROPIAS.iter('category'))+list(carga(D+'/grammar.xml').iter('category')):
    propia=cat.get('name')=='Palma'
    if apaga(cat): continue
    vistas=collections.Counter()
    for g in cat:
        if g.tag not in('rule','rulegroup') or apaga(g): continue
        rs=[g] if g.tag=='rule' else g.findall('rule'); comun=[] if g.tag=='rule' else g.findall('antipattern')
        for i,r in enumerate(rs,1):
            idd=r.get('id') or g.get('id'); nom=idd if g.tag=='rule' else f"{g.get('id')}#{i}"
            if propia: vistas[idd]+=1; nom=f'{idd}#{vistas[idd]}'
            if apaga(r) and r.get('default'): continue
            if ELE is not None and nom not in ELE and not propia: continue
            if nivel(r) or nivel(g) or nivel(cat): fuera['exigente']+=1; continue
            try:
                if r.find('filter') is not None: raise No('filtro en Java')
                if r.find('pattern') is None: raise No('sin patrón')
                if r.get('min_prev_matches') or g.get('min_prev_matches') or r.get('distance_tokens'): raise No('cuenta repeticiones')
                ms=r.find('message'); pr=[x for x in (list(ms) if ms is not None else []) if x.tag=='suggestion']+r.findall('suggestion')
                if not pr: raise No('sin propuesta')
                usa=set(); prio=int(r.get('prio') or g.get('prio') or cat.get('prio') or PRI.get(g.get('id'),PRI.get(cat.get('id'),0)))
                q=['\t'.join(['R',nom,'c' if re.match(CONFUNDE,nom) else GRUPO.get(cat.get('id'),'g'),str(prio)]),'\t'.join(['M']+recorta(plantilla(ms)))]
                for x in pr:
                    p=plantilla(x,True)
                    if p: q.append('\t'.join(['S']+p))
                if not any(l[0]=='S' for l in q): raise No('sin propuesta')
                patron(r.find('pattern'),q,'P',usa)
                for a in comun+r.findall('antipattern'):
                    # Lo que anula y no se sabe leer puede dejar pasar un aviso falso: fuera la regla entera.
                    # Lo que anula por un grupo de palabras, sin esa condición, anula de más: las reglas marcadas con «*» en la lista van sin ello.
                    u=set(); z=[]; patron(a,z,'A',u)
                    if not(u and (nom in SIN or SIN_TODO)): q+=z
                    usa|=u
                o+=q; n+=1; con_chunk+='chunk' in usa
                for e in r.findall('example'):
                    t=''.join(e.itertext()); t=re.sub(r'\s+',' ',t); c=e.get('correction')
                    if e.get('type') in('triggers_error',): continue
                    if c is None: ej.append(f'{nom}\tbien\t{t}\t'); continue
                    mk=e.find('marker'); ini=len(re.sub(r'\s+',' ',e.text or '')) if mk is not None else 0
                    ej.append(f"{nom}\tmal\t{t}\t{c}\t{ini}\t{len(''.join(mk.itertext())) if mk is not None else 0}")
            except (No,re.error,KeyError,ValueError) as e: fuera[str(e)[:60]]+=1

d=[]; nd=0; fd=collections.Counter()
for g in carga(D+'/disambiguation.xml'):
    if g.tag not in('rule','rulegroup'): continue
    rs=[g] if g.tag=='rule' else g.findall('rule'); comun=[] if g.tag=='rule' else g.findall('antipattern')
    for i,r in enumerate(rs,1):
        try:
            x=r.find('disambig'); ac=x.get('action') or 'replace'; usa=set()
            if ac in('ignore_spelling','immunize','unify','addchunk'): continue
            if r.find('filter') is not None: raise No('filtro')
            wd=x.findall('wd'); mt=x.find('match'); pt=x.get('postag') or ''
            if mt is not None:
                if mt.get('postag') is None: raise No('match sin etiqueta')
                ac,pt='filter',mt.get('postag') if si(mt,'postag_regexp') else re.escape(mt.get('postag'))
            if ac=='replace' and pt: ETIQUETAS.add(pt)
            q=['\t'.join(['D',f"{g.get('id')}#{i}",ac,pt])]
            for w in wd:
                if w.get('pos'): ETIQUETAS.add(w.get('pos'))
                q.append('\t'.join(['W',w.get('lemma') or '',w.get('pos') or '']))
            patron(r.find('pattern'),q,'P',usa)
            for a in comun+r.findall('antipattern'): patron(a,q,'A',usa)
            if 'chunk' in usa: raise No('grupos de palabras')
            d+=q; nd+=1
        except (No,re.error,KeyError,ValueError) as e: fd[str(e)[:60]]+=1
mw=[l.rstrip('\n').split('\t') for l in open(D+'/multiwords.txt',encoding='utf8') if l.strip() and l[0]!='#']
mw=[(a.replace('’',"'"),b.split('#')[0].strip()) for a,b,*_ in mw if ' ' in a and ' ' not in b.split('#')[0].strip()]
ETIQUETAS|={b for _,b in mw}|set(open(D+'/english_tags.txt').read().split())
with open(SAL,'w',encoding='utf8') as f:
    f.write('L\t'+' '.join(sorted(ETIQUETAS-{'SENT_START','SENT_END','UNKNOWN',''}))+'\n')
    for c in CON: f.write('C\t'+c+'\n')
    f.write('\n'.join(d+o)+'\n')
    for a,b in mw: f.write(f'F\t{a}\t{b}\n')
open(EJ,'w',encoding='utf8').write('\n'.join(ej)+'\n')
print(n,'reglas,',con_chunk,'sin su condición de grupo;',nd,'para decidir;',len(CON),'conjuntos;',len(mw),'expresiones;',len(ej),'ejemplos')
print('fuera:',fuera.most_common(25)); print('de decidir, fuera:',fd.most_common(12))
