"""Quita de la tabla de palabras las grafías antiguas o equivocadas que trae UniMorph y que tapaban faltas: *bolver*, *enbiar*, *govierno*.
uso: python3 -I limpia.py <lexico.tsv> <grafias_malas.txt> <salida.tsv>
Una forma que no está en los diccionarios ortográficos sale si suena como otra que sí está y es tan corriente o más, o si la lista la nombra."""
import re, sys, unicodedata
ENT, MALAS, SAL = sys.argv[1:4]
def suena(w):
    w = w.replace('ch', '#').replace('h', '').replace('#', 'ch').replace('v', 'b')
    w = re.sub(r'g(?=[eiéí])', 'j', w); w = re.sub(r'z(?=[eiéí])', 'c', w)
    w = re.sub(r'n(?=[bpm])', 'm', w)
    return re.sub(r'([bdfgmpstzn])\1', r'\1', w)
lista = [x for l in open(MALAS, encoding='utf8') for x in l.split('#')[0].split()]
patron = lambda x: re.compile(x.strip('+').replace('*', '.*') + '$')
malas, salvadas = [patron(x) for x in lista if x[0] != '+'], [patron(x) for x in lista if x[0] == '+']
llana = lambda w: unicodedata.normalize('NFC', ''.join(c for c in unicodedata.normalize('NFD', w) if c != '\u0301'))
CLITICOS = re.compile(r'(?<=[a-zñáéíóú]{3})(me|te|se|nos|os|le|les|lo|la|los|las)$')
filas = [l.rstrip('\n').split('\t') for l in open(ENT, encoding='utf8')]
buena = {}
for f in filas:
    if f[3] == 'd' and f[0].islower():
        k = suena(f[0]); buena[k] = max(buena.get(k, 0), int(f[2]))
todas = {f[0] for f in filas}
def sale(f):
    w, fr, og = f[0], int(f[2]), f[3]
    if not w.islower() or og not in 'uvx' or any(m.match(w) for m in salvadas): return False
    if any(m.match(w) for m in malas): return True
    if re.search('[bcdfghjklmnñprstvxz]ees$', w): return w[:-2] + 'ar' not in todas      # «tristees» no; «bajonees», de «bajonear», sí
    return fr <= 3 and buena.get(suena(w), -1) >= fr
def raices(w):                                               # enbiándoselo → enbiandose, enbiando
    while (m := CLITICOS.search(w)): w = w[:m.start()]; yield llana(w)
con = {f[0] for f in filas if 'CLIT' in f[1] or f[1].startswith(('VGER', 'VINF')) and not re.search('(ndo|r)$', f[0])}
malos = {f[0] for f in filas if f[0] not in con and sale(f)}
planos = {llana(w) for w in malos} - {llana(w) for w in todas - malos - con}
malos |= {f[0] for f in filas if f[0] in con and f[3] in 'uvx' and any(r in planos for r in raices(f[0]))}
fuera = []
with open(SAL, 'w', encoding='utf8') as o:
    for f in filas:
        if f[0] in malos: fuera.append(f[0] + (f[2] if f[2] != '0' else ''))
        else: o.write('\t'.join(f) + '\n')
print(len(filas), 'formas;', len(fuera), 'fuera')
print(' '.join(fuera[::max(1, len(fuera) // 260)]))
print('CON FRECUENCIA', ' '.join(x for x in fuera if x[-1].isdigit()))
