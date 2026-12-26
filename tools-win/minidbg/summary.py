# Resume un muestreo (build/rva.txt) con el mapa del enlazador: funciones de la DLL y del runtime.
import re,bisect,collections,sys
R=[l.split() for l in open('build/rva.txt')]
syms=[]
for l in open(sys.argv[1],errors='ignore'):
    m=re.match(r'\s*([0-9a-f]{8})\s+([0-9a-f]{8})\s+\d+\s+(\S.*)$',l)
    if m and 'obj' not in m.group(3) and not m.group(3).startswith('.'): syms.append((int(m.group(1),16),m.group(3).strip()))
syms.sort(); ks=[s[0] for s in syms]; c=collections.Counter()
for x in R:
    if x[0].startswith('gR5'): c[syms[bisect.bisect_right(ks,int(x[1],16))-1][1]]+=1
    else: c['['+x[0]+']']+=1
print('muestras',len(R))
for s,n in c.most_common(24): print(f'{100*n/len(R):5.1f}% {s}')
