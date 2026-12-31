"""Palabras inglesas que más se escriben, para no proponer rarezas. uso: python3 -I corrientes.py <en.txt> <salida>
Los nombres propios quedan fuera: cuentan solo las veces que la palabra va en minúscula."""
import collections,re,sys
c=collections.Counter(w.replace('’',"'") for l in open(sys.argv[1],encoding='utf8') for w in re.findall(r"[^\W\d_]+(?:['’][^\W\d_]+)*",l) if w.islower())
o=sorted(w for w,n in c.items() if n>=4 and w.isascii() and len(w)>1)
open(sys.argv[2],'w').write('\n'.join(o)+'\n'); print(len(o))
