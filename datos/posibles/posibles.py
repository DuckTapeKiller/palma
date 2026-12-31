"""Qué tríos de letras existen en español o en inglés: python3 posibles.py <es.tsv> <en.txt> <salida.bin>

`es.tsv`: palabra, frecuencia y origen de cada entrada de palma.dat (palma-datos palabras). `en.txt`: el diccionario de Harper
(cargo run -p palma-ingles --example palabras). La salida son 28³ bits: un trío vale si sale en bastantes palabras distintas.
"""
import sys
from collections import Counter

LETRAS = '|abcdefghijklmnopqrstuvwxyzñ'  # la primera es el borde de la palabra
QUITA = str.maketrans('áéíóúüàèìòùâêîôûäëïö', 'aeiouuaeiouaeiouaeio')


def trios(w):
    w = '|' + w + '|'
    return {w[i:i + 3] for i in range(len(w) - 2)}


def cuenta(palabras):
    c = Counter()
    for w in palabras:
        for p in w.lower().translate(QUITA).split('-'):
            if len(p) > 1 and all(x in LETRAS[1:] for x in p):
                c.update(trios(p))
    return c


es, en, salida = sys.argv[1:]
filas = [l.rstrip('\n').split('\t') for l in open(es, encoding='utf8')]
a = cuenta({f[0] for f in filas if f[2] != 'Nombre'})
# Las siglas y los nombres del diccionario inglés no dicen cómo se escribe la lengua.
b = cuenta({w.strip().split("'")[0] for w in open(en, encoding='utf8') if w[:1].islower()})
vale = {t for t, n in a.items() if n >= 2} | {t for t, n in b.items() if n >= 3}
n = len(LETRAS)
bits = bytearray((n ** 3 + 7) // 8)
for t in vale:
    i = 0
    for x in t:
        i = i * n + LETRAS.index(x)
    bits[i >> 3] |= 1 << (i & 7)
open(salida, 'wb').write(bits)
print(f'{len(vale)} tríos, {len(bits)} bytes')
