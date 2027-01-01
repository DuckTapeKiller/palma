"""Une Open English WordNet y Moby en los sinónimos ingleses de Palma, uno por palabra y clase.

WordNet pone los sentidos, con sus sinónimos y las palabras emparentadas; de estas solo entran las que Moby también da por sinónimas.

    python3 -I junta.py <carpeta de los json de WordNet> mthesaur.txt word-freq.txt quita.txt propios.txt sinonimos-en.txt

Cada línea: `palabra<TAB>clase<TAB>grupo<TAB>grupo…`, con las palabras de un grupo separadas por «|». Clases: n, v, a, r.
"""
import glob
import json
import math
import os
import re
import sys

BUENA = re.compile(r"[a-z]+(?:[- ][a-z]+){0,3}")
PARTICULAS = set("up down in out on off over away back through along apart around about after for forward together aside ahead".split())
# Lo que WordNet marca con estas etiquetas no se propone: insultos, groserías, palabras en desuso.
MARCAS = re.compile(r"slur|disparage|vulgar|obscen|offensive|dirty word|archaism|profan", re.I)
POR_GRUPO, GRUPOS, CERCA = 12, 8, 0.12


def main(wn, moby, frec, quita, propios, salida):
    s, entradas = {}, {}
    for f in sorted(glob.glob(os.path.join(wn, "*.json"))):
        n = os.path.basename(f)
        if n.startswith("entries"):
            entradas.update(json.load(open(f, encoding="utf-8")))
        elif re.match(r"(adj|adv|noun|verb)\.", n):
            s.update(json.load(open(f, encoding="utf-8")))
    malas = {k for k, x in s.items() if MARCAS.search(" ".join(x["members"]))}
    fuera = {k for k, x in s.items() if set(x.get("exemplifies", ())) & malas or any(MARCAS.search(d) for d in x["definition"][:1])}
    # «palabra» no se propone nunca; «palabra<TAB>otra», no se propone para esa otra.
    nunca, para = set(), set()
    for x in open(quita, encoding="utf-8").read().splitlines():
        if x and not x.startswith("#"):
            a, _, b = x.partition("\t")
            (para.add((b, a)) if b else nunca.add(a))
    # Los sentidos marcados solo en una de las palabras («exemplifies» del sentido).
    for w, cs in entradas.items():
        for c in cs.values():
            for x in c["sense"]:
                if any(t in malas or MARCAS.search(t) for t in x.get("exemplifies", ())):
                    para.add((x["synset"], w))
    rango = {}
    for i, w in enumerate(open(frec, encoding="utf-8").read().split()):
        rango.setdefault(w.lower(), i)
    m = {}
    for x in open(moby, encoding="utf-8"):
        c = x.strip().split(",")
        m.setdefault(c[0], set()).update(c[1:])
    hijos = {}
    for k, x in s.items():
        for h in x.get("hypernym", ()):
            hijos.setdefault(h, []).append(k)
    # Lo corriente que es una palabra: su puesto en la lista de frecuencias o, si no está, en cuántas listas de Moby sale.
    listas = {}
    for c in m.values():
        for y in c:
            listas[y] = listas.get(y, 0) + 1
    raro = len(rango)
    puesto = lambda p: rango.get(p, raro + 40000 // (1 + listas.get(p, 0)))
    mios = {}
    for x in open(propios, encoding="utf-8").read().splitlines():
        if x and not x.startswith("#"):
            w, c, *gs = x.split("\t")
            mios[w, c] = [g.split("|") for g in gs]
            entradas.setdefault(w, {}).setdefault(c, {"sense": []})
    nota = lambda w: max(puesto(p) for p in re.split("[- ]", w)) if " " in w or "-" in w else puesto(w)
    nada = frozenset()

    def parecido(a, b):
        """Cuánto coinciden sus listas de Moby, de 0 a 1."""
        x, y = m.get(a, nada), m.get(b, nada)
        return len(x & y) / math.sqrt(len(x) * len(y)) if x and y else 0.0

    miembros = lambda k: [w for w in s[k]["members"] if BUENA.fullmatch(w) and w not in nunca and (k, w) not in para] if k not in fuera else []
    o = []
    for w in sorted(entradas):
        trozos = w.split(" ")
        if not BUENA.fullmatch(w) or len(w) < 2 or len(trozos) > 1 and not (len(trozos) < 4 and "v" in entradas[w] and all(t in PARTICULAS for t in trozos[1:])):
            continue
        for c, clase in (("n", "n"), ("v", "v"), ("a", "a"), ("s", "a"), ("r", "r")):
            if c not in entradas[w] or len(trozos) > 1 and c != "v":
                continue
            grupos, sueltas = mios.get((w, clase), [])[:], []
            ya = {w, *(y for g in grupos for y in g)}
            vale = lambda y: y not in ya and (w, y) not in para and nota(y) < raro + 8000
            for i, x in enumerate(entradas[w][c]["sense"]):
                k = x["synset"]
                if k in fuera:
                    continue
                orden = lambda y: -parecido(w, y) + nota(y) / 60000
                suyas = sorted((y for y in miembros(k) if vale(y)), key=orden)
                cerca = {y for z in s[k].get("similar", []) + s[k].get("also", []) + s[k].get("hypernym", []) + hijos.get(k, []) if z in s for y in miembros(z)}
                otras = sorted((y for y in cerca if " " not in y and vale(y) and y not in suyas and nota(y) < raro + 600 and (y in m.get(w, ())) + (w in m.get(y, ())) > (parecido(w, y) < CERCA)), key=orden)
                g = (suyas + otras)[:POR_GRUPO]
                ya.update(g)
                if len(g) > 1:
                    grupos.append(g)
                elif suyas or i < 4:
                    sueltas += g
            grupos = grupos[:GRUPOS] + ([sueltas[:POR_GRUPO]] if sueltas else [])
            if grupos:
                o.append("\t".join([w, clase, *("|".join(g) for g in grupos)]))
    open(salida, "w", encoding="utf-8").write("\n".join(o) + "\n")
    print(len(o), "entradas,", len(fuera), "sentidos fuera")


main(*sys.argv[1:])
