"""Muestra palabras de main.dol alrededor de direcciones: dol_words.py main.dol ADDR..."""
import struct, sys
d = open(sys.argv[1], "rb").read()
off = struct.unpack(">18I", d[0:72]); adr = struct.unpack(">18I", d[72:144]); siz = struct.unpack(">18I", d[144:216])
for a in (int(x, 16) for x in sys.argv[2:]):
    for o, b, s in zip(off, adr, siz):
        if s and b <= a < b + s:
            words = []
            for x in range(max(b, a - 12), min(b + s, a + 16), 4):
                w = struct.unpack(">I", d[o + x - b:o + x - b + 4])[0]
                op, xo = w >> 26, (w >> 1) & 0x3ff
                n = {(31,982):"icbi",(31,86):"dcbf",(31,54):"dcbst",(31,470):"dcbi",(31,598):"sync",(19,150):"isync"}.get((op, xo), "")
                words.append(("*" if x == a else "") + f"{w:08X}" + (f"({n})" if n else ""))
            print(f"{a:08X}:", " ".join(words))
