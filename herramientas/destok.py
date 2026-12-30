"""Vuelve a juntar un texto partido en palabras y signos. uso: python3 -I destok.py <texto.tok> > <texto.txt>"""

import sys,re
for l in open(sys.argv[1],encoding='utf8'):
    s=l.rstrip('\n'); s=re.sub(r' ([,.;:?!)»”%])',r'\1',s); s=re.sub(r'([¿¡(«“]) ',r'\1',s); s=s.replace(' ... ','... ').replace(' ...','...'); print(s)
