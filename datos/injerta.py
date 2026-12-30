"""Pone el modelo de contexto de un archivo de datos en otro. uso: python3 -I injerta.py <datos con las palabras> <datos con el modelo> <salida>"""

import sys,struct
def sep(p):
    b=open(p,'rb').read(); assert b[:6]==b'LUCIO1'; i=6; o={}
    while i<len(b):
        n=b[i]; k=b[i+1:i+1+n].decode(); i+=1+n; l,=struct.unpack('<I',b[i:i+4]); i+=4; o[k]=b[i:i+l]; i+=l
    return o
a=sep(sys.argv[1]); a['modelo']=sep(sys.argv[2])['modelo']
with open(sys.argv[3],'wb') as f:
    f.write(b'LUCIO1')
    for k,v in a.items(): f.write(bytes([len(k)])+k.encode()+struct.pack('<I',len(v))+v)
