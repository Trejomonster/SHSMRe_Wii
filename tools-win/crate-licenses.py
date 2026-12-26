"""Junta las licencias de las bibliotecas de Rust que lleva el launcher en launcher/LICENSES-RUST.txt.
Uso: python tools-win/crate-licenses.py   (al cambiar launcher/Cargo.lock)"""
import glob, json, os, shutil, subprocess
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'launcher'))
cargo = shutil.which('cargo') or os.path.expanduser('~/.cargo/bin/cargo.exe')
d = json.loads(subprocess.run([cargo, 'metadata', '--format-version', '1', '--filter-platform', 'x86_64-pc-windows-msvc'], capture_output=True, check=True).stdout)
textos, faltan = {}, []
for p in sorted(d['packages'], key=lambda p: p['name']):
    if not p['source']: continue
    c = os.path.dirname(p['manifest_path'])
    fs = sorted(f for f in glob.glob(c + '/*') if os.path.isfile(f) and os.path.basename(f).upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE')))
    if not fs: faltan.append(p['name'])
    quien = f"{p['name']} {p['version']} ({p['license']}) {p['repository'] or ''}".strip()
    for t in {' \n'.join(open(f, encoding='utf8', errors='replace').read().split('\n')).replace(' \n', '\n').strip() for f in fs} or {''}: textos.setdefault(t, []).append(quien)
with open('LICENSES-RUST.txt', 'w', encoding='utf8', newline='\n') as s:
    s.write('Rust libraries in SHSMRe_Wii.exe and their licenses.\n')
    for t, q in sorted(textos.items(), key=lambda x: x[1]): s.write('\n' + '=' * 80 + '\n' + '\n'.join(sorted(q)) + '\n' + '-' * 80 + '\n' + t + '\n')
print(sum(map(len, textos.values())), 'textos; sin archivo de licencia:', faltan)
