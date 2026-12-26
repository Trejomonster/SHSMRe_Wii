//! Pasa el programa del juego a C con DolRecomp, le aplica los cambios de esta version y prepara las
//! tablas con las que el motor sabe que codigo cubre la DLL.

use crate::{cambios, canal::Canal, frase, proceso, rutas::Rutas, textos::Frase};
use std::{collections::BTreeSet, fs, path::Path};

/// Carpeta (dentro de la obra) con el C del juego.
pub const GENERADO: &str = "generated/R5WEA4_generated";

/// Bucles en los que el juego solo espera. Deben ser los mismos de StaticRecompIdlePC en Dolphin.ini.

fn no_esperado(que: impl std::fmt::Display) -> Frase { frase!(CodigoRaro, que) }

pub fn traducir(r: &Rutas, hilos: usize, c: &Canal) -> Result<(), Frase> {
    let obra = r.a(r.obra);
    let escribe = |f: &str, b: &[u8]| fs::write(obra.join(f), b).map_err(|e| frase!(NoEscribe, f, e));
    let _ = fs::remove_dir_all(obra.join("generated"));
    fs::create_dir_all(obra.join("database")).map_err(|e| frase!(NoEscribe, r.obra, e))?;
    // DolRecomp busca aqui el nombre del titulo, y por el sabe que es un juego de Wii.
    escribe("database/titles.txt", format!("{} = {}\n", crate::huellas::DISCO, crate::huellas::TITULO).as_bytes())?;
    let dol = fs::read(r.a(r.juego).join("sys/main.dol")).map_err(|e| frase!(NoLee, "main.dol", e))?;
    escribe("main.dol", &dol)?;

    c.avance(2, 2.0, frase!(Traduciendo), String::new());
    let mut orden = proceso::orden(&r.a(r.traductor), &obra);
    orden.args([&format!("-j{hilos}"), "main.dol", "R5WEA4", "generated"]);
    orden.env("DOLRECOMP_C_PARTITION", "functions");
    orden.env("DOLRECOMP_YIELD_PCS", cambios::ESPERAS);
    orden.env("DOLRECOMP_C_CHUNK_INSTRUCTIONS", "2048");
    proceso::correr(orden, "dolrecomp", c, || {})?;

    let g = obra.join(GENERADO);
    c.avance(2, 60.0, frase!(Traduciendo), String::new());
    let trozos = ajustar(&g, c)?;
    // Despues de los ajustes, para que entren tambien: los registros de la consola pasan a variables de C.
    let mut orden = proceso::orden(&r.a(r.traductor), &obra);
    orden.args(["--locals", GENERADO, &format!("-j{hilos}")]);
    proceso::correr(orden, "dolrecomp", c, || {})?;
    let lee = |f: &str| fs::read_to_string(g.join(f)).map_err(|e| frase!(NoLee, f, e));
    let (cabecera, smc) = (lee("R5WEA4.h")?, lee("R5WEA4_smc.txt")?);
    // La plantilla del modulo espera este nombre fijo.
    fs::write(g.join("generated.h"), &cabecera).map_err(|e| frase!(NoEscribe, "generated.h", e))?;
    fs::write(g.join("module_tables.inc"), tablas(&cabecera, &smc, &dol)?).map_err(|e| frase!(NoEscribe, "module_tables.inc", e))?;
    c.linea(frase!(TraduccionBien, trozos, cambios::CONSTANTES.len() + cambios::CODIGO.len()));
    c.avance(2, 100.0, frase!(Traduciendo), String::new());
    Ok(())
}

/// Los mismos cambios que tools-win/game_patches.py. Devuelve cuantos archivos de C hay.
fn ajustar(g: &Path, c: &Canal) -> Result<usize, Frase> {
    let mut faltan: BTreeSet<u32> = cambios::CONSTANTES.iter().map(|x| x.0).chain(cambios::CODIGO.iter().map(|x| x.0)).collect();
    let mut archivos: Vec<_> = fs::read_dir(g.join("chunks"))
        .map_err(|e| frase!(NoLee, "chunks", e))?
        .filter_map(|x| x.ok().map(|x| x.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "c"))
        .collect();
    archivos.sort();
    for (i, f) in archivos.iter().enumerate() {
        c.seguir()?;
        let mut texto = fs::read_to_string(f).map_err(|e| frase!(NoLee, f.display(), e))?;
        let mut tocado = false;
        for pc in faltan.clone() {
            let (orden, cambio) = match cambios::CONSTANTES.iter().find(|x| x.0 == pc) {
                Some(x) => (x.1, (format!("val_b = (s32)({});", x.2), format!("val_b = (s32)({});", x.3))),
                None => {
                    let x = cambios::CODIGO.iter().find(|x| x.0 == pc).unwrap();
                    (x.1, (x.2.to_string(), x.3.to_string()))
                }
            };
            let Some(ini) = texto.find(&format!("// {pc:08X}: {orden}")) else { continue };
            let fin = ini + texto[ini..].find(&format!("// {:08X}:", pc + 4)).ok_or(no_esperado(format!("{pc:08X}")))?;
            if texto[ini..fin].matches(&cambio.0).count() != 1 {
                return Err(no_esperado(format!("{pc:08X}")));
            }
            let nuevo = texto[ini..fin].replace(&cambio.0, &cambio.1);
            texto.replace_range(ini..fin, &nuevo);
            faltan.remove(&pc);
            tocado = true;
        }
        if tocado {
            fs::write(f, texto).map_err(|e| frase!(NoEscribe, f.display(), e))?;
        }
        c.avance(2, 60.0 + 38.0 * i as f32 / archivos.len() as f32, frase!(Traduciendo), format!("{} / {}", i + 1, archivos.len()));
    }
    match faltan.first() {
        Some(pc) => Err(no_esperado(format!("{pc:08X}"))),
        None => Ok(archivos.len()),
    }
}

/// Lee un numero como 0x80004000 al principio de `s`.
fn numero(s: &str) -> Option<(u32, &str)> {
    let s = s.trim_start().strip_prefix("0x")?;
    let fin = s.find(|x: char| !x.is_ascii_hexdigit()).unwrap_or(s.len());
    Some((u32::from_str_radix(&s[..fin], 16).ok()?, &s[fin..]))
}

/// Hace lo mismo que gen_module_tables.py: que direcciones cubre la DLL, donde puede reescribirse el
/// codigo y la huella de cada trozo, para que el motor compruebe que en memoria sigue el original.
fn tablas(cabecera: &str, smc: &str, dol: &[u8]) -> Result<String, Frase> {
    let mut zonas = BTreeSet::new();
    for (i, _) in cabecera.match_indices("address >= 0x") {
        let r = (|| {
            let (a, resto) = numero(&cabecera[i + 11..])?;
            let (b, resto) = numero(resto.strip_prefix("u && address < ")?)?;
            resto.starts_with('u').then_some((a, b))
        })();
        zonas.extend(r);
    }
    for (i, _) in cabecera.match_indices("offset = address - 0x") {
        let r = (|| {
            let (a, resto) = numero(&cabecera[i + 19..])?;
            let resto = resto.strip_prefix("u;")?.trim_start().strip_prefix("if (offset <")?;
            Some((a, a + numero(resto)?.0))
        })();
        zonas.extend(r);
    }
    let zonas: Vec<(u32, u32)> = zonas.into_iter().collect();

    let mut funciones: Vec<u32> = cabecera
        .match_indices("void func_")
        .filter(|(i, _)| cabecera[i + 18..].starts_with("(CPUState* ctx);"))
        .filter_map(|(i, _)| u32::from_str_radix(&cabecera[i + 10..i + 18], 16).ok())
        .collect();
    funciones.sort();
    if zonas.is_empty() || funciones.is_empty() {
        return Err(no_esperado("R5WEA4.h"));
    }
    let mut trozos = vec![];
    for (i, &f) in funciones.iter().enumerate() {
        let z = zonas.iter().find(|z| z.0 <= f && f < z.1).ok_or(no_esperado(format!("{f:08X}")))?;
        trozos.push((f, funciones.get(i + 1).filter(|s| z.0 <= **s && **s < z.1).copied().unwrap_or(z.1)));
    }
    let mut cambiables: Vec<(u32, u32)> = smc
        .lines()
        .filter_map(|l| {
            let (a, resto) = numero(l)?;
            Some((a, numero(resto.strip_prefix('-')?)?.0 + 4))
        })
        .collect();
    cambiables.sort();

    let u32be = |o: usize| u32::from_be_bytes(dol[o..o + 4].try_into().unwrap());
    let secciones: Vec<(u32, u32, u32)> = (0..18).map(|i| (u32be(0x48 + i * 4), u32be(0x90 + i * 4), u32be(i * 4))).filter(|s| s.0 != 0 && s.1 != 0 && s.2 != 0).collect();
    let huella = |a: u32, b: u32| {
        let s = secciones.iter().find(|s| s.0 <= a && b <= s.0 + s.1)?;
        let ini = (s.2 + a - s.0) as usize;
        let bytes = dol.get(ini..ini + (b - a) as usize)?;
        Some(bytes.iter().fold(0xCBF29CE484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001B3)))
    };

    let mut s = String::from("// Generado por el launcher.\n");
    let mut tabla = |nombre: &str, cuenta: &str, v: &[(u32, u32)]| {
        s += &format!("static const StaticRecompRange {nombre}[] = {{\n");
        for (a, b) in v {
            s += &format!("    {{0x{a:08X}u, 0x{b:08X}u}},\n");
        }
        if v.is_empty() {
            s += "    {0u, 0u},\n";
        }
        s += &format!("}};\n#define {cuenta} {}u\n", v.len());
    };
    tabla("s_code_ranges", "MODULE_CODE_RANGE_COUNT", &zonas);
    tabla("s_smc_ranges", "MODULE_SMC_RANGE_COUNT", &cambiables);
    tabla("s_chunk_ranges", "MODULE_CHUNK_RANGE_COUNT", &trozos);
    s += "static const u64 s_chunk_hashes[] = {\n";
    for (a, b) in trozos {
        s += &format!("    0x{:016X}u,\n", huella(a, b).ok_or(no_esperado(format!("{a:08X}")))?);
    }
    s += "};\n";
    Ok(s)
}
