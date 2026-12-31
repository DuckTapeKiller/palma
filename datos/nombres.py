"""Elige los nombres propios que Palma pone con mayúscula y las palabras que en mitad de frase no la llevan.
uso: python3 -I nombres.py <nombres.tsv de «palma-datos nombres»> <lexico.tsv> <corrientes.txt inglesas> <no_nombres.txt> <salida>   (junto a no_nombres.txt, gentilicios.txt)
Escribe <salida>/nombres.txt (una forma por línea), <salida>/bajas.txt y <salida>/dudosos.tsv, lo que conviene leer a mano."""
import sys, unicodedata
N, LEX, ING, NO, SAL = sys.argv[1:6]
st = lambda w: unicodedata.normalize('NFC', ''.join(c for c in unicodedata.normalize('NFD', w) if c != '\u0301'))
dic, vista = {}, set()                                      # palabras corrientes, sin tilde → frecuencia; y formas tal cual
for l in open(LEX, encoding='utf8'):
    w, cl, fr, og, *_ = l.rstrip('\n').split('\t')
    if w.islower() and og in 'dvu':
        dic[st(w)] = max(dic.get(st(w), 0), int(fr)); vista.add(w)
ing = {w.strip().lower() for w in open(ING, encoding='utf8')}
no = {l.split('#')[0].strip().lower() for l in open(NO, encoding='utf8')} - {''}
gen = {l.strip() for l in open(NO.replace('no_nombres', 'gentilicios'), encoding='utf8')}
sue = {}
for l in open(N + '.sueltas', encoding='utf8'):
    w, a, b, c = l.rstrip('\n').split('\t'); sue[w] = (int(a), int(b), int(c))
bj = {}                                                     # veces en minúscula de todas las formas que solo cambian en la tilde: «television» es «televisión»
for w, (a, *_) in sue.items(): bj[st(w)] = bj.get(st(w), 0) + a
baja = lambda k: bj.get(st(k), 0)
solos, varios, dud, comunes = {}, [], [], []
ROM = lambda x: x.strip('IVXLC') == ''
F = [l.rstrip('\n').split('\t') for l in open(N, encoding='utf8')]
for f, c, o in F:
    c, o, k = int(c), int(o), f.lower()
    if ' ' in f or k in no or st(k) in no: continue
    letras = sum(x.isalpha() for x in k)
    if letras < 3 or letras < 4 and c < 200 or not k.replace("'", '').replace('-', '').replace('’', '').isalpha() or any(ord(x) > 0x24f for x in k): continue
    b = baja(k)
    if o > .35 * (c + o) or b > .05 * c or k in ing and f[1:].islower() and (c < 300 or b > .005 * c): continue
    if st(k) in dic:
        # «Juan» y «roma» están en los diccionarios también en minúscula: hacen falta muchas más pruebas, y se leen a mano.
        if c < 300 or b > .003 * c: continue
        comunes.append((f, c, b))
    if f.isupper() and c < 300: continue
    if st(k) not in solos or solos[st(k)][1] < c: solos[st(k)] = (f, c)
cuantos = {f: int(c) for f, c, _ in F}
parte = {}                                                  # «Palmas de Gran» casi solo sale dentro de «Palmas de Gran Canaria»
for f, c in cuantos.items():
    p = f.split(' ')
    for q in (' '.join(p[1:]), ' '.join(p[:-1])):
        while q and q.split(' ')[0] in ('de', 'del', 'la', 'las', 'los', 'el', 'y', 'e', 'en'): q = ' '.join(q.split(' ')[1:])
        while q and q.split(' ')[-1] in ('de', 'del', 'la', 'las', 'los', 'el', 'y', 'e', 'en'): q = ' '.join(q.split(' ')[:-1])
        if q and q != f: parte[q] = max(parte.get(q, 0), c)
for f, c, o in F:
    c, o, p = int(c), int(o), f.split(' ')
    if len(p) < 2 or f.lower() in no or any(not x.replace("'", '').replace('-', '').replace('.', '').isalpha() or any(ord(y) > 0x24f for y in x) for x in p): continue
    if all(st(x.lower()) in solos or x[0].islower() for x in p) or f.isupper() or ROM(p[0]) or ROM(p[-1]) or parte.get(f, 0) > .6 * c: continue
    if set(p) & {'y', 'e'} and all(st(q.lower()) in solos for q in (p[0], p[-1])): continue
    com = all(st(x.lower()) in dic or x.lower() in ing for x in p)
    if o > (.004 if com else .02) * (c + o) or c < (60 if com else 15): continue
    (dud if com else varios).append((f, c, o))
open(SAL + '/dudosos.tsv', 'w', encoding='utf8').write(''.join(f'{f}\t{c}\t{o}\n' for f, c, o in comunes + dud))
nom = {f.lower() for f, _ in solos.values()}
baj = sorted(w for w, (a, b, c) in sue.items() if (a >= 60 and b <= .02 * a or w in gen) and w in vista and len(w) > 2 and w not in nom)
open(SAL + '/bajas.txt', 'w', encoding='utf8').write('\n'.join(baj) + '\n')
open(SAL + '/nombres.txt', 'w', encoding='utf8').write('\n'.join(sorted({f for f, _ in solos.values()} | {f for f, *_ in varios} | {f for f, *_ in dud})) + '\n')
print(len(solos), 'nombres de una palabra;', len(varios), 'de varias;', len(dud), 'de varias palabras corrientes y', len(comunes), 'de una, para leer;', len(baj), 'que no llevan mayúscula')
