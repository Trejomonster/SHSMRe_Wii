"""Lee los .arc del juego. arc.py archivo.arc lista | buscar TEXTO | extraer INDICE SALIDA"""
import struct, sys, zlib
def entradas(f):
    f.seek(0); mag, n, base, _ = struct.unpack('<4I', f.read(16))
    return [struct.unpack('<4I', f.read(16)) for _ in range(n)]   # hash, inicio, comprimido, real
def leer(f, e):
    f.seek(e[1]); d = f.read(e[2] or e[3])
    if e[3] and e[2]:
        try: return zlib.decompress(d)
        except zlib.error: pass
    return d
if __name__ == '__main__':
    f = open(sys.argv[1], 'rb'); es = entradas(f)
    if sys.argv[2] == 'lista':
        for i, e in enumerate(es[:int(sys.argv[3]) if len(sys.argv) > 3 else None]): print(i, *map(hex, e), leer(f, e)[:16].hex(' '))
    elif sys.argv[2] == 'buscar':
        pats = [(t, enc, t.encode(enc)) for t in sys.argv[3:] for enc in ('latin1', 'utf-16-be', 'utf-16-le')]
        for i, e in enumerate(es):
            d = leer(f, e)
            for t, enc, p in pats:
                if (c := d.count(p)): print(i, hex(e[0]), len(d), enc, t, c)
    else: open(sys.argv[4], 'wb').write(leer(f, es[int(sys.argv[3])]))
