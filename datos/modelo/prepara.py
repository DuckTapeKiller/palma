"""Pasa las frases estropeadas a números: los trozos de palabra que conoce el modelo y lo que hay que decir de cada palabra.
uso: python prepara.py <carpeta del modelo de partida> <frases.tsv> <salida.npz>"""
import sys, unicodedata
import numpy as np
from tokenizers import Tokenizer

base, entra, sale = sys.argv[1:4]
T = Tokenizer.from_file(f'{base}/tokenizer.json'); T.no_padding(); T.no_truncation()
V = set(open(f'{base}/vocab.txt', encoding='utf8').read().split('\n'))
EMPIEZA, ACABA = T.token_to_id('[CLS]'), T.token_to_id('[SEP]')
# Lo mismo que hace `crates/palma-modelo/src/trozos.rs`.
LLANAS = {'«': '"', '»': '"', '“': '"', '”': '"', '—': '-', '–': '-', '’': "'", '‘': "'", '´': "'", '…': '...', 'º': 'o', 'ª': 'a', '°': 'o', 'ü': 'u', 'Ü': 'U'}
hechas = {}


def llana(w):
    r = hechas.get(w)
    if r is None:
        r = ''.join(LLANAS.get(c, c) for c in w)
        r = ''.join(c if c in V else unicodedata.normalize('NFD', c)[0] for c in r)
        if len(hechas) < 2_000_000: hechas[w] = r
    return r


ids, et, fa, ini, espera = [], [], [], [0], []


def vuelca():
    for (_, a, b), e in zip(espera, T.encode_batch([x[0] for x in espera], is_pretokenized=True, add_special_tokens=False)):
        if not 2 <= len(e.ids) <= 94: continue
        ids.append(EMPIEZA); et.append(-100); fa.append(-100); p = -1
        for x, k in zip(e.ids, e.word_ids):
            # Solo cuenta el primer trozo de cada palabra.
            ids.append(x); et.append(a[k] if k != p else -100); fa.append(b[k] if k != p else -100); p = k
        ids.append(ACABA); et.append(-100); fa.append(-100); ini.append(len(ids))
    espera.clear()


for l in open(entra, encoding='utf8'):
    w, a, b = l.rstrip('\n').split('\t')
    espera.append(([llana(x) for x in w.split(' ')], [*map(int, a.split())], [*map(int, b.split())]))
    if len(espera) >= 20000: vuelca()
vuelca()
np.savez(sale, ids=np.array(ids, np.uint16), et=np.array(et, np.int16), fa=np.array(fa, np.int16), ini=np.array(ini, np.int64))
print(len(ini) - 1, 'frases,', len(ids), 'trozos')
