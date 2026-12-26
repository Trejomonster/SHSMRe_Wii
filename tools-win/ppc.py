"""Desensambla rangos o busca usos de una direccion. ppc.py dis INICIO [FIN] | refs DIR..."""
import glob, re, sys, os
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def codigo():
    d = {}
    for f in glob.glob(R + '/build/inspect/R5WEA4_generated/chunks/*.c'):
        for l in open(f, errors='ignore'):
            m = re.match(r'\s*// ([0-9A-F]{8}): (.*)', l)
            if m: d[int(m[1], 16)] = m[2].strip()
    return d
import pickle
c = R + '/build/ppc.pickle'
D = pickle.load(open(c, 'rb')) if os.path.exists(c) else None
if D is None: D = codigo(); pickle.dump(D, open(c, 'wb'))
if sys.argv[1] == 'dis':
    a = int(sys.argv[2], 16); b = int(sys.argv[3], 16) if len(sys.argv) > 3 else None
    while a in D and (b is None or a < b):
        print(f'{a:08x} {D[a]}')
        if b is None and D[a] == 'blr': break
        a += 4
else:
    ts = {int(x, 16) for x in sys.argv[2:]}
    reg = {}
    for a in sorted(D):
        i = D[a]
        if i == 'blr': reg = {}; continue
        m = re.match(r'lis\s+(r\d+), ?(-?\w+)', i)
        if m: reg[m[1]] = (int(m[2], 0) & 0xffff) << 16; continue
        m = re.match(r'addi\s+(r\d+), ?(r\d+), ?(-?\w+)', i)
        v = None
        if m and m[2] in reg: v = (reg[m[2]] + int(m[3], 0)) & 0xffffffff
        m2 = re.match(r'(l\w+|st\w+)\s+\w+, ?(-?\w+)\((r\d+)\)', i)
        if m2 and m2[3] in reg: v = (reg[m2[3]] + int(m2[2], 0)) & 0xffffffff
        if v in ts: print(f'{a:08x} {i} -> {v:08x}')
        m3 = re.match(r'(?:bl|b)\s+(?:0x)?([0-9A-Fa-f]{8})$', i)
        if m3 and int(m3[1], 16) in ts: print(f'{a:08x} {i}')
