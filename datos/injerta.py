"""Pone el modelo de contexto y la tabla de lenguas de un archivo de datos en otro. uso: python3 -I injerta.py <datos con las palabras> <datos con el modelo, la tabla o las dos> <salida>"""

import sys,struct
def sep(p):
    b=open(p,'rb').read(); assert b[:6]==b'PALMA1'; i=6; o={}
    while i<len(b):
        n=b[i]; k=b[i+1:i+1+n].decode(); i+=1+n; l,=struct.unpack('<I',b[i:i+4]); i+=4; o[k]=b[i:i+l]; i+=l
    return o
a,b=sep(sys.argv[1]),sep(sys.argv[2])
for k in ('modelo','idiomas'):
    if k in b: a[k]=b[k]
with open(sys.argv[3],'wb') as f:
    f.write(b'PALMA1')
    for k,v in a.items(): f.write(bytes([len(k)])+k.encode()+struct.pack('<I',len(v))+v)
