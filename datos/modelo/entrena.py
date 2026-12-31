"""Entrena el modelo pequeño que lee frases enteras al revisar a fondo.
uso: python entrena.py <es|en> <carpeta del modelo de partida> <carpeta con tr.npz y dv.npz> <pasos> <salida.pt> [ritmo] [modelo.pt del que seguir]
Español: BETO, 6 de sus 12 capas. Inglés: DistilBERT, que ya tiene 6. En un Mac con el chip M5 y 8600 pasos, unos ochenta minutos."""
import math, sys, time
import numpy as np, torch, torch.nn as nn, torch.nn.functional as F
from transformers import BertConfig, BertModel, DistilBertConfig, DistilBertModel

lengua, base, carpeta, pasos, sale = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
lr = float(sys.argv[6]) if len(sys.argv) > 6 else 5e-5
sigue = sys.argv[7] if len(sys.argv) > 7 else ''
# Cuántos cambios y cuántas palabras que faltan: los de cambios.rs. El relleno y la seguridad que se pide, de cada uno.
CAMBIOS, FALTAN, RELLENO, SEGURO = {'es': (93, 24, 1, .7), 'en': (131, 30, 0, .6)}[lengua]
torch.manual_seed(7); rng = np.random.default_rng(7); D = 'mps'


class Red(nn.Module):
    def __init__(s):
        super().__init__()
        if lengua == 'es':
            c = BertConfig.from_pretrained(base); c._attn_implementation = 'sdpa'
            s.b = BertModel.from_pretrained(base, config=c, add_pooling_layer=False)
            s.b.encoder.layer = s.b.encoder.layer[:6]; s.b.config.num_hidden_layers = 6
        else:
            c = DistilBertConfig.from_pretrained(base); c._attn_implementation = 'sdpa'
            s.b = DistilBertModel.from_pretrained(base, config=c)
        s.e = nn.Linear(768, CAMBIOS); s.f = nn.Linear(768, FALTAN)

    def forward(s, x):
        h = s.b(input_ids=x, attention_mask=x != RELLENO).last_hidden_state
        return s.e(h), s.f(h)


def carga(p):
    z = np.load(p)
    return z['ids'].astype(np.int64), z['et'].astype(np.int64), z['fa'].astype(np.int64), z['ini']


def lote(d, q):
    ids, et, fa, I = d
    n = (int((I[q + 1] - I[q]).max()) + 7) // 8 * 8
    x = np.full((len(q), n), RELLENO); a = np.full((len(q), n), -100); b = a.copy()
    for k, i in enumerate(q):
        s, t = I[i], I[i + 1]
        x[k, :t - s] = ids[s:t]; a[k, :t - s] = et[s:t]; b[k, :t - s] = fa[s:t]
    return [torch.from_numpy(v).to(D) for v in (x, a, b)]


def lotes(d, tope):
    """Frases de largo parecido juntas, hasta `tope` trozos por lote."""
    L = np.diff(d[3])
    while True:
        o = rng.permutation(len(L))
        for i in range(0, len(o), 40000):
            g = o[i:i + 40000]; g = g[np.argsort(L[g], kind='stable')]; r = []; j = 0
            while j < len(g):
                k = j + 1
                while k < len(g) and (k - j + 1) * ((L[g[k]] + 7) // 8 * 8) <= tope: k += 1
                r.append(g[j:k]); j = k
            rng.shuffle(r); yield from r


def mide(M, d, n=4000):
    M.eval(); L = np.diff(d[3]); c = np.zeros((2, 4))
    o = np.arange(len(L)) if len(L) <= n else np.sort(np.random.default_rng(1).choice(len(L), n, False))
    with torch.no_grad():
        for i in range(0, len(o), 64):
            x, a, b = lote(d, o[i:i + 64])
            with torch.autocast(D, torch.float16): u, v = M(x)
            for h, (p, t) in enumerate(((u, a), (v, b))):
                m = t >= 0; s, k = p.float().softmax(-1).max(-1); k = k[m]; t = t[m]; dice = (k > 0) & (s[m] > SEGURO)
                c[h] += [(dice & (k == t)).sum().item(), dice.sum().item(), (t > 0).sum().item(), (dice & (t == 0)).sum().item()]
    M.train()
    return ' '.join(f"{n}: acierta {r[0] / max(r[1], 1):.1%}, encuentra {r[0] / r[2]:.1%}, sobre bien {int(r[3])};" for n, r in zip(('palabra', 'falta'), c))


M = Red().to(D)
if sigue: M.load_state_dict(torch.load(sigue, map_location=D))
M.train(); T = carga(f'{carpeta}/tr.npz'); V = carga(f'{carpeta}/dv.npz')
g = [{'params': [p for n, p in M.named_parameters() if n.startswith('b.')], 'k': 1.0}, {'params': [p for n, p in M.named_parameters() if not n.startswith('b.')], 'k': 10.0}]
O = torch.optim.AdamW(g, lr=lr, weight_decay=0.01); it = lotes(T, 8192); t0 = time.time(); s = 0.; trozos = 0
for p in range(1, pasos + 1):
    f = min(1, p / 400) * (0.5 * (1 + math.cos(math.pi * p / pasos)) * 0.97 + 0.03)
    for q in O.param_groups: q['lr'] = lr * q['k'] * f
    x, a, b = lote(T, next(it)); trozos += x.numel()
    with torch.autocast(D, torch.float16): u, v = M(x)
    l = F.cross_entropy(u.float().flatten(0, 1), a.flatten(), ignore_index=-100) + F.cross_entropy(v.float().flatten(0, 1), b.flatten(), ignore_index=-100)
    O.zero_grad(set_to_none=True); l.backward(); nn.utils.clip_grad_norm_(M.parameters(), 1.0); O.step()
    if p % 20 == 0: s += l.item()
    if p % 200 == 0 or p == pasos: print(p, f"{s / 10:.4f} {trozos / (time.time() - t0) / 1000:.0f}k trozos/s {(time.time() - t0) / 60:.1f} min", flush=True); s = 0.
    if p % 1500 == 0 or p == pasos: print('   ', mide(M, V), flush=True); torch.save(M.state_dict(), sale)
