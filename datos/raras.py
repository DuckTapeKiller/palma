"""Deja en la lista de palabras raras solo las que no parecen erratas ni son grafías que la norma no admite.
uso: python3 -I raras.py <raras.tsv de «palma-datos raras»> <lexico.tsv sin limpiar> <lexico.tsv limpio> <coloquiales.txt> <salida> [<raras.tsv de textos de conversación>]
De los textos de conversación solo entran las que no se parecen a ninguna corriente: el resto son faltas casi siempre."""
import sys
R, ANTES, LUEGO, COL, SAL = sys.argv[1:6]; CONV = sys.argv[6:]
formas = lambda p: {l.split('\t', 1)[0] for l in open(p, encoding='utf8')}
# Vista solo dos o tres veces, una que se parezca a otra corriente es casi siempre una errata.
fuera = formas(ANTES) - formas(LUEGO); n = q = 0; ya = set()
with open(SAL, 'w', encoding='utf8') as o:
    for l in open(R, encoding='utf8'):
        c = l.rstrip('\n').split('\t'); n += 1
        if c[0].lower() in fuera or len(c) > 3 and float(c[2]) < (8 if int(c[1]) < 4 else 1): q += 1; continue
        o.write(f'{c[0]}\t{c[1]}\n'); ya.add(c[0])
    for p in CONV:
        for l in open(p, encoding='utf8'):
            c = l.rstrip('\n').split('\t')
            if (len(c) < 4 or not c[2]) and c[0] not in ya and c[0].lower() not in fuera: ya.add(c[0]); o.write(f'{c[0]}\t{c[1]}\n')
    for l in open(COL, encoding='utf8'):
        for w in l.split('#')[0].split():
            if w not in ya: ya.add(w); o.write(f'{w}\t1\n')
print(n, 'palabras;', q, 'quitadas;', len(ya), 'en la lista')
