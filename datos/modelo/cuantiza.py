"""Pasa el modelo entrenado (PyTorch) al archivo que lee Palma, con los pesos en 8 bits.
uso: python cuantiza.py <modelo.pt> <vocab.txt> <palma-modelo.bin>"""
import struct, sys
import numpy as np, torch

pt, vocab, sale = sys.argv[1:4]
d = {k: v.float().numpy() for k, v in torch.load(pt, map_location='cpu').items()}
# Los nombres de DistilBERT, pasados a los de BERT.
for de, por in (('b.transformer.', 'b.encoder.'), ('.attention.q_lin.', '.attention.self.query.'), ('.attention.k_lin.', '.attention.self.key.'), ('.attention.v_lin.', '.attention.self.value.'), ('.attention.out_lin.', '.attention.output.dense.'), ('.sa_layer_norm.', '.attention.output.LayerNorm.'), ('.ffn.lin1.', '.intermediate.dense.'), ('.ffn.lin2.', '.output.dense.'), ('.output_layer_norm.', '.output.LayerNorm.')):
    d = {k.replace(de, por): v for k, v in d.items()}
capas = 1 + max(int(k.split('.')[3]) for k in d if k.startswith('b.encoder.layer.'))
ancho, medio = d['e.weight'].shape[1], d['b.encoder.layer.0.intermediate.dense.weight'].shape[0]
voc = open(vocab, encoding='utf8').read().rstrip('\n').encode()
E = d['b.embeddings.word_embeddings.weight']
SITIOS = 128
o = open(sale, 'wb')
o.write(b'PLM1' + struct.pack('<9I', capas, ancho, 12, medio, len(E), SITIOS, len(d['e.weight']), len(d['f.weight']), len(voc)) + voc)
f = lambda a: o.write(np.ascontiguousarray(a, '<f4').tobytes())


def filas(m):
    """Cada fila con su escala: la mayor vale 127."""
    s = np.maximum(np.abs(m).max(1), 1e-9) / 127
    return s, np.rint(m / s[:, None]).astype(np.int8)


def lineal(k):
    s, q = filas(d[k + '.weight'])
    f(s); f(d[k + '.bias']); o.write(q.tobytes())


def norma(k):
    f(d[k + '.weight']); f(d[k + '.bias'])


s, q = filas(E)
f(s); o.write(q.tobytes())
f(d['b.embeddings.position_embeddings.weight'][:SITIOS] + d.get('b.embeddings.token_type_embeddings.weight', np.zeros((1, ancho)))[0])
norma('b.embeddings.LayerNorm')
for i in range(capas):
    c = f'b.encoder.layer.{i}.'
    for k in ('attention.self.query', 'attention.self.key', 'attention.self.value', 'attention.output.dense'): lineal(c + k)
    norma(c + 'attention.output.LayerNorm')
    lineal(c + 'intermediate.dense'); lineal(c + 'output.dense')
    norma(c + 'output.LayerNorm')
lineal('e'); lineal('f')
print(o.tell(), 'bytes')
