"""Junta dos archivos de datos: lo que está en los dos se toma del primero. uso: python3 -I une.py <base.dat> <otro.dat> <salida.dat>"""
import sys,struct
def lee(p):
    b=open(p,'rb').read()[6:]; i=0; o={}
    while i<len(b):
        n=b[i]; k=b[i+1:i+1+n]; i+=1+n; l,=struct.unpack('<I',b[i:i+4]); i+=4; o[k]=b[i:i+l]; i+=l
    return o
a,b=lee(sys.argv[1]),lee(sys.argv[2]); b.update(a)
with open(sys.argv[3],'wb') as f:
    f.write(b'PALMA1')
    for k,v in b.items(): f.write(bytes([len(k)])+k+struct.pack('<I',len(v))+v)
