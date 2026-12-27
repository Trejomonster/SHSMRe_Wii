//! Las cuatro etapas: verificar, extraer, traducir y compilar. Lo que ya esta hecho y vale, no se repite.

use crate::{
    canal::Canal,
    frase, juego, perfil,
    proceso::{correr, orden},
    rutas::{Rutas, DLL},
    textos::Frase,
    traducir,
};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        Mutex,
    },
    thread,
    time::Instant,
};

// LLVM 20.1.8, la misma version con la que se tomaron las notas de rendimiento (launcher.profdata).
const LLVM: &str = "20.1.8";
const LLVM_URL: &str = "https://github.com/mstorsjo/llvm-mingw/releases/download/20250709/llvm-mingw-20250709-ucrt-x86_64.zip";
const LLVM_CARPETA: &str = "llvm-mingw-20250709-ucrt-x86_64";
const LLVM_BYTES: u64 = 171_028_561;
const LLVM_SHA256: &str = "82babcd6aae4dc3606e8e0471d816989c384b4bf86a139f184a8b4a1b2c2758d";

/// Sube al cambiar algo de como se construye y que no este ya en un archivo de los que mira `receta`.
const VERSION: &str = "1";
const GX: [&str; 6] = ["cpu", "cpu_exception", "cpu_interpreter", "cpu_interpreter_table", "cpu_interpreter_float", "cpu_interpreter_integer"];

pub fn preparar(r: &Rutas, origen: &Path, desde_cero: bool, c: &Canal) -> Result<(), Frase> {
    crate::sistema::despierto(true);
    let fin = etapas(r, origen, desde_cero, c);
    crate::sistema::despierto(false);
    fin
}

fn etapas(r: &Rutas, origen: &Path, desde_cero: bool, c: &Canal) -> Result<(), Frase> {
    let reloj = Instant::now();
    c.avance(0, 0.0, frase!(Verificando), String::new());
    c.linea(frase!(Verificando));
    for f in [r.traductor, r.motor, &format!("{}/module-template/module_export.c", r.plantilla), &format!("{}/launcher.profdata", r.perfil)] {
        if !r.a(f).exists() {
            return Err(frase!(FaltaHerramienta, f));
        }
    }
    // Nada de esto impide construir, pero mejor saberlo antes que al pulsar Jugar.
    if !crate::sistema::hay_vulkan() { c.linea(frase!(SinVulkan)); }
    if crate::sistema::control_apps() { c.linea(frase!(ControlApps)); }
    let informe = juego::verificar(origen);
    for p in &informe.pruebas {
        c.mandar(crate::canal::Aviso::Linea(frase!(Prueba, if p.bien { "✓" } else { "✕" }, p.nombre.texto(crate::idioma()), p.detalle.texto(crate::idioma()))));
    }
    let resumen = informe.resumen.clone();
    let bien = informe.bien;
    c.mandar(crate::canal::Aviso::Copia(informe));
    if !bien {
        return Err(resumen);
    }
    c.linea(resumen);
    c.avance(0, 100.0, frase!(Verificando), String::new());

    let extraido = juego::extraido(r);
    espacio(r, extraido)?;
    c.avance(1, 0.0, frase!(EtExtraer), String::new());
    if extraido {
        c.linea(frase!(YaExtraido));
    } else {
        juego::extraer(origen, r, c)?;
        c.linea(frase!(ExtraccionBien, crate::huellas::ORIGINALES.len()));
    }
    c.avance(1, 100.0, frase!(EtExtraer), String::new());

    if construido(r) && !desde_cero {
        c.linea(frase!(YaConstruido));
        c.avance(2, 100.0, frase!(YaConstruido), String::new());
    } else {
        if novedad(r) { c.linea(frase!(HayNovedad)); }
        construir(r, desde_cero, c)?;
    }
    c.avance(3, 97.0, frase!(Instalando), String::new());
    c.linea(frase!(Instalando));
    perfil::instalar(r)?;
    c.avance(3, 100.0, frase!(TodoListo), String::new());
    let s = reloj.elapsed().as_secs();
    c.linea(frase!(Tardanza, s / 60, s % 60));
    c.linea(frase!(TodoListo));
    Ok(())
}

/// Huella de todo lo que decide como sale la DLL. Si cambia, hay que volver a construirla.
fn receta(r: &Rutas) -> String {
    let mut b = format!("{VERSION} {LLVM} {} {}\n", arquitectura(), crate::cambios::ESPERAS).into_bytes();
    b.extend(format!("{:?}{:?}", crate::cambios::CONSTANTES, crate::cambios::CODIGO).bytes());
    let mut archivos = vec![r.a(r.traductor), r.a(r.perfil).join("launcher.profdata"), r.a(r.perfil).join("module.res"), r.a(r.abi).join("StaticRecompABI.h")];
    archivos.push(r.a(r.plantilla).join("module-template/module_export.c"));
    // Las cabeceras tambien: casi todo el codigo base del juego esta en ellas.
    let mut base = vec![];
    for d in ["GXRuntime/include", "GXRuntime/src/core"] { archivos_de(&r.a(r.plantilla).join(d), &mut base); }
    base.sort();
    archivos.extend(base);
    for f in archivos {
        b.extend(juego::sha256(&fs::read(f).unwrap_or_default()).bytes());
    }
    juego::sha256(&b)
}

fn archivos_de(d: &Path, l: &mut Vec<PathBuf>) {
    for e in fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { archivos_de(&p, l) } else { l.push(p) }
    }
}

/// Hay un juego construido, pero con una version anterior del launcher.
pub fn novedad(r: &Rutas) -> bool { r.dll().is_file() && r.a(r.modulo).join("stamp.txt").is_file() && !construido(r) }

pub fn construido(r: &Rutas) -> bool {
    let sello = fs::read_to_string(r.a(r.modulo).join("stamp.txt"));
    match sello {
        _ if !r.dll().is_file() => false,
        Ok(s) => s.trim() == receta(r),
        // Una DLL hecha con tools-win, antes de haber launcher.
        Err(_) => r.desarrollo,
    }
}

fn arquitectura() -> &'static str {
    let v3 = is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2") && is_x86_feature_detected!("lzcnt") && is_x86_feature_detected!("movbe") && is_x86_feature_detected!("f16c");
    if v3 { "x86-64-v3" } else { "x86-64" }
}

/// Procesos a la vez segun el procesador y la memoria libre, dejando sitio al resto del PC.
fn hilos(gb: f64, por_proceso: f64) -> usize {
    let n = thread::available_parallelism().map_or(4, |n| n.get());
    let tope = if n > 4 { n - n / 6 } else { n };
    (((gb - 1.5) / por_proceso) as usize).clamp(1, tope)
}

fn espacio(r: &Rutas, extraido: bool) -> Result<(), Frase> {
    let mut hace_falta = 1_500_000_000u64;
    if !extraido {
        hace_falta += 3_800_000_000;
    }
    if !r.a(r.compilador).join("bin/clang.exe").exists() {
        hace_falta += 900_000_000;
    }
    match crate::sistema::disco_libre(&r.raiz) {
        Some(libre) if libre < hace_falta => Err(frase!(SinEspacio, format!("{:.1}", hace_falta as f64 / 1e9))),
        _ => Ok(()),
    }
}

fn construir(r: &Rutas, desde_cero: bool, c: &Canal) -> Result<(), Frase> {
    let obra = r.a(r.obra);
    let receta = receta(r);
    let sello = obra.join("stamp.txt");
    fs::create_dir_all(&obra).map_err(|e| frase!(NoEscribe, r.obra, e))?;
    // Si se cancelo a medias con la misma receta, se sigue por donde iba.
    let seguir = !desde_cero && fs::read_to_string(&sello).is_ok_and(|s| s == receta);
    let libre = crate::sistema::memoria_libre();
    if seguir {
        c.linea(frase!(YaTraducido));
    } else {
        limpiar(&obra);
        c.linea(frase!(Traduciendo));
        traducir::traducir(r, hilos(libre, 0.5), c)?;
        fs::write(&sello, &receta).map_err(|e| frase!(NoEscribe, "stamp.txt", e))?;
    }
    c.avance(2, 100.0, frase!(Traduciendo), String::new());

    c.avance(3, 0.0, frase!(Compilando), String::new());
    compilador(r, c)?;
    compilar(r, libre, c)?;

    // La DLL nueva no sustituye a la anterior hasta estar entera.
    let modulo = r.a(r.modulo);
    fs::create_dir_all(&modulo).map_err(|e| frase!(NoEscribe, r.modulo, e))?;
    let (nueva, vieja) = (obra.join(DLL), modulo.join(DLL));
    let _ = fs::remove_file(modulo.join("stamp.txt"));
    if vieja.exists() {
        let copia = modulo.join(format!("{DLL}.previous"));
        let _ = fs::remove_file(&copia);
        fs::rename(&vieja, copia).map_err(|e| frase!(NoEscribe, DLL, e))?;
    }
    fs::rename(&nueva, &vieja).map_err(|e| frase!(NoEscribe, DLL, e))?;
    fs::write(modulo.join("stamp.txt"), &receta).map_err(|e| frase!(NoEscribe, "stamp.txt", e))?;
    limpiar(&obra);
    Ok(())
}

/// Borra lo que esta hecho a medias. Solo toca lo que crea el propio launcher.
fn limpiar(obra: &Path) {
    for d in ["generated", "objects", "cache", "database"] {
        let _ = fs::remove_dir_all(obra.join(d));
    }
    for f in ["stamp.txt", "main.dol", "objects.rsp", DLL] {
        let _ = fs::remove_file(obra.join(f));
    }
}

/// Baja el compilador la primera vez y comprueba que es exactamente el esperado.
fn compilador(r: &Rutas, c: &Canal) -> Result<(), Frase> {
    let destino = r.a(r.compilador);
    if destino.join("bin/clang.exe").exists() && destino.join("bin/ld.lld.exe").exists() {
        return Ok(());
    }
    // Viene en el paquete. Descargarlo es solo para quien use el launcher por su cuenta con una copia sin el.
    if std::env::var_os("RECOMPLAUNCHER").is_some() { return Err(frase!(FaltaHerramienta, r.compilador)); }
    let obra = r.a(r.obra);
    let zip = obra.join("toolchain.zip");
    let correcto = || {
        let mut f = fs::File::open(&zip).ok()?;
        let (mut suma, mut b) = (<sha2::Sha256 as sha2::Digest>::new(), vec![0u8; 1 << 20]);
        loop {
            match f.read(&mut b).ok()? {
                0 => break,
                k => sha2::Digest::update(&mut suma, &b[..k]),
            }
        }
        (juego::hex(&sha2::Digest::finalize(suma)) == LLVM_SHA256).then_some(())
    };
    let sistema = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32");
    if correcto().is_none() {
        c.linea(frase!(Descargando));
        // Si se corto a medias, sigue por donde iba.
        if fs::metadata(&zip).is_ok_and(|m| m.len() >= LLVM_BYTES) { let _ = fs::remove_file(&zip); }
        let mut o = orden(&sistema.join("curl.exe"), &obra);
        o.args(["--fail", "--location", "--silent", "--show-error", "--retry", "5", "--retry-connrefused", "--connect-timeout", "20", "--speed-limit", "1000", "--speed-time", "60", "--continue-at", "-", "--proto", "=https", "--output", "toolchain.zip", LLVM_URL]);
        correr(o, "curl", c, || {
            let b = fs::metadata(&zip).map_or(0, |m| m.len());
            c.avance(3, (b as f64 / LLVM_BYTES as f64 * 10.0) as f32, frase!(Descargando), juego::megas(b, LLVM_BYTES));
        })
        .map_err(|e| if c.cancelado() { e } else { frase!(SinDescarga) })?;
        if correcto().is_none() {
            let _ = fs::remove_file(&zip);
            return Err(frase!(DescargaMala));
        }
    }
    c.avance(3, 10.0, frase!(Descomprimiendo), String::new());
    c.linea(frase!(Descomprimiendo));
    let _ = fs::remove_dir_all(obra.join(LLVM_CARPETA));
    let mut o = orden(&sistema.join("tar.exe"), &obra);
    // Lo de otros procesadores, el depurador y Python no hacen falta.
    for x in ["aarch64-w64-mingw32", "armv7-w64-mingw32", "i686-w64-mingw32", "python", "share", "bin/*lldb*", "bin/libpython*"] {
        o.args(["--exclude", &format!("{LLVM_CARPETA}/{x}")]);
    }
    o.args(["-xf", "toolchain.zip"]);
    correr(o, "tar", c, || {})?;
    let _ = fs::remove_dir_all(&destino);
    if let Some(p) = destino.parent() {
        let _ = fs::create_dir_all(p);
    }
    fs::rename(obra.join(LLVM_CARPETA), &destino).map_err(|e| frase!(NoEscribe, r.compilador, e))?;
    let _ = fs::remove_file(&zip);
    c.linea(frase!(CompiladorBien, LLVM));
    Ok(())
}

fn compilar(r: &Rutas, libre: f64, c: &Canal) -> Result<(), Frase> {
    let obra = r.a(r.obra);
    // Desde la carpeta de la obra hasta la del launcher.
    let sube = "../".repeat(Path::new(r.obra).components().count());
    let g = traducir::GENERADO;
    let clang = r.a(r.compilador).join("bin/clang.exe");
    fs::create_dir_all(obra.join("objects")).map_err(|e| frase!(NoEscribe, "objects", e))?;

    let comunes: Vec<String> = [
        &format!("-march={}", arquitectura()),
        &format!("-fprofile-use={sube}{}/launcher.profdata", r.perfil),
        "-w",
        "-DNDEBUG",
        "-std=gnu11",
        "-O2",
        "-flto=thin",
        "-ffp-contract=off",
        "-fno-fast-math",
        "-fvisibility=hidden",
        "-DMODULE_GAME_ID=\"R5WEA4\"",
        "-DDOLRECOMP_CPU_HEADER=\"core/cpu.h\"",
        "-DPPC_FLAT_MEMORY=1",
        &format!("-I{g}"),
        &format!("-I{sube}{}/GXRuntime/include", r.plantilla),
        &format!("-I{sube}{}", r.abi),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    let mut fuentes: Vec<String> = vec![format!("{sube}{}/module-template/module_export.c", r.plantilla)];
    fuentes.extend(GX.iter().map(|f| format!("{sube}{}/GXRuntime/src/core/{f}.c", r.plantilla)));
    let mut trozos: Vec<String> = fs::read_dir(obra.join(g).join("chunks"))
        .map_err(|e| frase!(NoLee, "chunks", e))?
        .filter_map(|x| x.ok().map(|x| x.file_name().to_string_lossy().into_owned()))
        .filter(|f| f.ends_with(".c"))
        .map(|f| format!("{g}/chunks/{f}"))
        .collect();
    trozos.sort();
    fuentes.extend(trozos);
    let mut fuentes: Vec<(String, u64)> = fuentes.into_iter().map(|f| { let n = fs::metadata(obra.join(&f)).map_or(1, |m| m.len()); (f, n) }).collect();
    let total: u64 = fuentes.iter().map(|f| f.1).sum();
    let objeto = |f: &str| format!("objects/{}.o", Path::new(f).file_stem().unwrap().to_string_lossy());
    let objetos: Vec<String> = fuentes.iter().map(|f| objeto(&f.0)).collect();
    // Primero los grandes: asi todos los hilos acaban a la vez.
    fuentes.sort_by_key(|f| std::cmp::Reverse(f.1));

    let n = hilos(libre, 0.6);
    c.linea(frase!(Recursos, n, format!("{libre:.0}")));
    c.linea(frase!(Compilando));
    let (siguiente, hecho, cuantos) = (AtomicUsize::new(0), AtomicU64::new(0), AtomicUsize::new(0));
    let fallo: Mutex<Option<Frase>> = Mutex::new(None);
    thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| loop {
                let i = siguiente.fetch_add(1, Ordering::Relaxed);
                let Some((f, bytes)) = fuentes.get(i) else { break };
                if fallo.lock().unwrap().is_some() {
                    break;
                }
                let o = objeto(f);
                if !obra.join(&o).exists() {
                    let mut x = orden(&clang, &obra);
                    // Con otro nombre hasta terminar: un objeto a medias no se da por bueno.
                    x.args(&comunes).args(["-c", f, "-o", &format!("{o}.tmp")]);
                    let r = correr(x, "clang", c, || {}).and_then(|_| fs::rename(obra.join(format!("{o}.tmp")), obra.join(&o)).map_err(|e| frase!(NoEscribe, o, e)));
                    if let Err(e) = r {
                        fallo.lock().unwrap().get_or_insert(e);
                        break;
                    }
                }
                let h = hecho.fetch_add(*bytes, Ordering::Relaxed) + bytes;
                let k = cuantos.fetch_add(1, Ordering::Relaxed) + 1;
                c.avance(3, 12.0 + 40.0 * (h as f64 / total as f64) as f32, frase!(Compilando), format!("{k} / {}", fuentes.len()));
            });
        }
    });
    if let Some(e) = fallo.into_inner().unwrap() {
        return Err(e);
    }

    c.linea(frase!(Enlazando));
    fs::write(obra.join("objects.rsp"), objetos.join("\n")).map_err(|e| frase!(NoEscribe, "objects.rsp", e))?;
    // El enlazador guarda en la cache cada trozo ya optimizado: contandolos se sabe cuanto falta.
    let _ = fs::remove_dir_all(obra.join("cache"));
    let mut x = orden(&clang, &obra);
    x.args(["-shared", "-flto=thin", "-O2", "-fuse-ld=lld", "-Wl,--thinlto-cache-dir=cache", "-Wl,-s"]);
    x.args([&format!("-Wl,--thinlto-jobs={}", hilos(libre, 0.5)), "-o", DLL, "@objects.rsp", &format!("{sube}{}/module.res", r.perfil)]);
    correr(x, "lld", c, || {
        let k = fs::read_dir(obra.join("cache")).map_or(0, |d| d.filter(|e| e.as_ref().is_ok_and(|e| e.file_name().to_string_lossy().starts_with("llvmcache-"))).count());
        c.avance(3, 52.0 + 44.0 * k as f32 / objetos.len() as f32, frase!(Enlazando), format!("{k} / {}", objetos.len()));
    })
}
