"""Pasa al launcher los cambios de game_patches.py, los ajustes de game_settings.py y la lista de iconos.
Uso: export-patches.py   (escribe launcher/src/cambios.rs)"""
import os, re, sys
import game_settings as ajustes
import silhouettes
aqui = os.path.dirname(os.path.abspath(__file__))
fuente = open(f'{aqui}/game_patches.py', encoding='utf8').read().split('pendientes = ')[0]
d = {}; exec(fuente, d)
s = ['//! Cambios al propio juego. Lo escribe tools-win/export-patches.py a partir de game_patches.py,', '//! game_settings.py y profiles/textures.', '',
     '/// Direccion, instruccion original, constante y constante nueva.',
     'pub const CONSTANTES: &[(u32, &str, i32, i32)] = &[']
s += [f'    (0x{p:08X}, "{o}", {de}, {a}),' for p, o, de, a in d['AJUSTES']]
s += ['];', '', '/// Direccion, instruccion original, C original y C nuevo.', 'pub const CODIGO: &[(u32, &str, &str, &str)] = &[']
s += [f'    (0x{p:08X}, "{o}", r#"{de}"#, r#"{a}"#),' for p, o, de, a in d['CAMBIOS']]
s += ['];', '', '/// Bucles en los que el juego solo espera.', f'pub const ESPERAS: &str = "{ajustes.ESPERAS}";', '',
      '/// Archivo, seccion y claves.', 'type Ini = &\'static [(&\'static str, &\'static str, &\'static [(&\'static str, &\'static str)])];']
for nombre, lista in ('SIEMPRE', ajustes.SIEMPRE), ('SI_FALTAN', ajustes.SI_FALTAN):
    s += [f'pub const {nombre}: Ini = &[']
    s += [f'    ("{f}", "{sec}", &[' + ', '.join(f'("{k}", "{v}")' for k, v in claves.items()) + ']),' for f, sec, claves in lista]
    s += ['];']
# Las del movil las hace el launcher con el disco de cada cual.
iconos = [f for f in sorted(os.listdir(f'{aqui}/../profiles/textures/R5WEA4')) if f.endswith('.png') and not re.search('0404fe5ada49e31e|e76869278882aaf9', f)]
s += ['', '/// Iconos por mando que usa esta version.', 'pub const ICONOS: &[&str] = &['] + [f'    "{f}",' for f in iconos] + ['];']
rotulos = silhouettes.ROTULOS
s += ['', '/// Rotulos de Pausa > Controles en ingles, espanol y frances, que lleva tambien la pagina del teclado.', "pub const ROTULOS: &[[&str; 3]] = &["]
s += [f'    ["{k}", "{rotulos["es"].get(k, k)}", "{rotulos["fr"].get(k, k)}"],' for k in rotulos['es']] + ['];']
open(f'{aqui}/../launcher/src/cambios.rs', 'w', encoding='utf8', newline='\n').write('\n'.join(s) + '\n')
print(len(d['AJUSTES']) + len(d['CAMBIOS']), 'cambios,', len(iconos), 'iconos')
