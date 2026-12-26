import struct, collections
a = open('build/paired-test/a.bin', 'rb').read(); b = open('build/paired-test/b.bin', 'rb').read()
n = len(a) // 32; c = collections.Counter(); ej = []
print('casos', n, 'IGUALES' if a == b else 'DISTINTOS')
if a != b:
    for i in range(n):
        x = a[i*32:i*32+32]; y = b[i*32:i*32+32]
        if x != y:
            u = struct.unpack('<II3Q', x); c[u[0]] += 1
            if len(ej) < 8: ej.append((u[0], [hex(q) for q in u[1:]], [hex(q) for q in struct.unpack('<II3Q', y)[1:]]))
    print(c)
    for e in ej: print(e)
