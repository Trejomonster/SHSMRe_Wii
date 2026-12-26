"""Pasa profiles/module.profdata a profiles/launcher.profdata: las funciones internas llevan la ruta
de este PC en el nombre, y el launcher las compila con rutas relativas. Uso: python tools-win/launcher-profile.py"""
import glob, os, re, subprocess, sys
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
if not os.path.exists('profiles/module.profdata'):
    print('sin profiles/module.profdata: se queda el launcher.profdata que hay'); sys.exit(0)
g = re.search(r'GENERADO: &str = "([^"]+)"', open('launcher/src/traducir.rs', encoding='utf8').read()).group(1)
pd = glob.glob('build/mingw/llvm-mingw-*/bin/llvm-profdata.exe')[0]
t = 'build/perfil-launcher.txt'
subprocess.run([pd, 'merge', '-text', 'profiles/module.profdata', '-o', t], check=True)
b = open(t, 'rb').read()
b, n = re.subn(rb'(?m)^[A-Za-z]:/[^;\r\n]*/chunks/', g.encode() + b'/chunks/', b)
b, m = re.subn(rb'(?m)^[A-Za-z]:/[^;\r\n]*/dolphin/(GXRuntime|module-template)/', rb'../tools/template/\1/', b); n += m
open(t, 'wb').write(b)
subprocess.run([pd, 'merge', t, '-o', 'profiles/launcher.profdata'], check=True)
os.remove(t)
print(n, 'funciones con ruta relativa')
sys.exit(os.path.basename(os.path.expanduser('~')).encode() in open('profiles/launcher.profdata', 'rb').read())
