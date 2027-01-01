"""Saca del tesauro español de LibreOffice (`th_es_v2.dat`) los grupos de sinónimos que usa Palma, uno por línea.

El original repite cada grupo bajo todas sus palabras: aquí va una sola vez.

    python3 -I limpia.py th_es_v2.dat correcciones.tsv propios.txt sinonimos.txt
"""
import re
import sys

# Lo que el tesauro señala como ajeno al diccionario, poco usado, vulgar o contrario no se propone.
FUERA = re.compile(r"\((?:NoRAE|p\. ?us\.|vulg\.|Ant[^)]*nimo)\)", re.I)
BUENA = re.compile(r"[a-záéíóúüñ]+(?: [a-záéíóúüñ]+){0,3}")


def grupos(ruta):
    lineas = open(ruta, encoding="utf-8").read().splitlines()[1:]
    i = 0
    while i < len(lineas):
        palabra, _, n = lineas[i].rpartition("|")
        for x in lineas[i + 1 : i + 1 + int(n)]:
            yield [palabra, *x.split("|")[1:]]
        i += 1 + int(n)


def parte(gs):
    """Separa los grupos que mezclan dos sentidos («accidente, percance» y «azar, casualidad»): dos palabras van juntas si comparten otro grupo."""
    de = {}
    for i, g in enumerate(gs):
        for p in g:
            de.setdefault(p, set()).add(i)
    for g in gs:
        quedan, trozos = set(g), []
        while len(g) >= 8 and quedan:
            trozo, cola = set(), [quedan.pop()]
            while cola:
                p = cola.pop()
                trozo.add(p)
                juntas = {q for q in quedan if len(de[p] & de[q]) > 1}
                quedan -= juntas
                cola.extend(juntas)
            trozos.append(frozenset(trozo))
        grandes = [x for x in trozos if len(x) > 2]
        # Las sueltas no se sabe de cuál de los dos son; si no están en ningún otro grupo, el suyo se queda entero.
        if len(grandes) > 1 and all(len(de[p]) > 1 for x in trozos if len(x) < 3 for p in x):
            yield from grandes
        else:
            yield g


def main(tesauro, correcciones, propios, salida):
    cambia = {}
    # «mal<TAB>bien» en todas partes, «mal<TAB>» para quitarla, «mal<TAB>bien<TAB>compañera» solo en los grupos donde está esa otra.
    suelta = []
    for x in open(correcciones, encoding="utf-8"):
        x = x.rstrip("\n")
        if x and not x.startswith("#"):
            c = x.split("\t")
            if len(c) == 3:
                suelta.append(c)
            else:
                cambia[c[0]] = c[1]
    fuera = {re.sub(r" *\(.*", "", p) for g in grupos(tesauro) for p in g if FUERA.search(p)}
    vistos = set()
    for g in grupos(tesauro):
        ps = {re.sub(r" *\([^)]*\)", "", p).strip() for p in g if not FUERA.search(p)} - fuera
        for mal, bien, otra in suelta:
            if mal in ps and otra in ps:
                ps = ps - {mal} | {bien}
        ps = {cambia.get(p, p) for p in ps}
        ps = frozenset(p for p in ps if BUENA.fullmatch(p))
        if len(ps) > 1:
            vistos.add(ps)
    vistos = set(parte(sorted(vistos, key=sorted)))
    nuestros = [x.strip().split("|") for x in open(propios, encoding="utf-8") if x.strip() and not x.startswith("#")]
    vistos -= {frozenset(g) for g in nuestros}
    # Un grupo que cabe entero en otro no dice nada nuevo.
    con = {}
    for g in vistos:
        for p in g:
            con.setdefault(p, []).append(g)
    for g in nuestros:
        for p in g:
            con.setdefault(p, []).append(frozenset(g))
    quedan = [g for g in vistos if not any(g < h for h in con[min(g, key=lambda p: len(con[p]))])]
    with open(salida, "w", encoding="utf-8") as f:
        # Los de Palma empiezan por «|» y por la palabra para la que se hicieron, que es donde salen los primeros.
        f.writelines("|" + "|".join(g) + "\n" for g in nuestros)
        f.writelines(sorted("|".join(sorted(g)) + "\n" for g in quedan))
    print(len(nuestros) + len(quedan), "grupos,", len({p for g in [*nuestros, *quedan] for p in g}), "palabras")


main(*sys.argv[1:])
