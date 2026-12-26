"""Cambia en los .exe y .dll del paquete las rutas de la carpeta personal (mensajes de error del
compilador) por otras neutras del mismo largo. Uso: python tools-win/strip-paths.py carpeta"""
import os, re, sys
casa = os.path.expanduser('~'); neutra = ('C:\\shsm\\' + 'x' * len(casa))[:len(casa)]
def forma(s, barra): return s.replace('\\', barra)
mal = 0
for d, _, fs in os.walk(sys.argv[1]):
    for f in fs:
        p = os.path.join(d, f); b = open(p, 'rb').read(); n = 0
        if f.lower().endswith(('.exe', '.dll')):
            for barra in ('\\', '/', '\\\\'):
                if barra == '\\\\' and len(forma(casa, barra)) != len(forma(neutra, barra)): continue
                for cod in ('utf-8', 'utf-16-le'):
                    b, k = re.subn(re.escape(forma(casa, barra).encode(cod)), lambda m, x=forma(neutra, barra).encode(cod): x, b, flags=re.I); n += k
            if n: open(p, 'wb').write(b); print(f'{f}: {n} rutas neutras')
        if f == 'wiitdb-en.txt': continue  # lista publica de titulos: hay juegos que llevan ese nombre
        usuario = os.path.basename(casa)
        if any(re.search(re.escape(usuario.encode(c)), b, re.I) for c in ('utf-8', 'utf-16-le')): mal += 1; print('AVISO, sigue el nombre en', p)
sys.exit(mal > 0)
