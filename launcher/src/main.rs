//! Launcher de la recompilacion de Silent Hill: Shattered Memories (Wii) para PC.
//!
//! No trae nada del juego: reconoce la copia de quien lo usa, la extrae, la traduce a C, la compila en
//! ese mismo PC y la abre. Sin argumentos abre la ventana; con ellos sirve desde una consola:
//!   --verificar RUTA            dice si es la copia correcta
//!   --construir RUTA [--desde-cero]   hace todo el proceso
//!   --teclas USUARIO            pone las teclas y sus iconos en esa carpeta de usuario
//!   --carpeta CARPETA           trabaja en otra carpeta que la del .exe
//! Para otros launchers (externo.rs):
//!   --prepare [--game=RUTA]     construye el juego si hace falta, con lineas "progress 0.4 Texto"
//!   --play                      abre el juego sin esta ventana y espera a que se cierre
//!   --data CARPETA              guarda ahi todo lo que se escribe; por defecto, RECOMPLAUNCHER_DATA
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actualizar;
mod cambios;
mod canal;
mod construir;
mod dibujo;
mod externo;
mod fondo;
mod huellas;
mod interfaz;
mod juego;
mod pantalla;
mod perfil;
mod proceso;
mod rutas;
mod salidas;
mod sistema;
mod teclado;
mod telefono;
mod textos;
mod traducir;
mod ventana;

use std::{path::PathBuf, sync::atomic::{AtomicUsize, Ordering}};

static IDIOMA: AtomicUsize = AtomicUsize::new(0);
pub fn idioma() -> usize { IDIOMA.load(Ordering::Relaxed) }
pub fn poner_idioma(i: usize) { IDIOMA.store(i, Ordering::Relaxed) }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tras = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let hay = |n: &str| args.iter().any(|a| a == n);
    let r = match tras("--carpeta") {
        Some(c) => rutas::Rutas::en(&std::fs::canonicalize(&c).map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").into()).unwrap_or(PathBuf::from(c))),
        None => rutas::Rutas::nuevas(),
    };
    let mut r = r;
    if let Some(d) = tras("--data") {
        match r.con_datos(d.as_ref()) {
            Some(x) => r = x,
            None => {
                println!("--data must be a folder inside the one of this program: {d}");
                std::process::exit(2);
            }
        }
    } else if let Some(x) = std::env::var_os("RECOMPLAUNCHER_DATA").and_then(|d| r.clone().con_datos(d.as_ref())) {
        r = x;
    }
    poner_idioma(perfil::idioma_elegido(&r));
    let codigo = if hay("--vulkan") {
        sistema::mirar_vulkan()
    } else if let Some(u) = tras("--teclas") {
        // Para las carpetas de prueba y las del proyecto. Las teclas que ya tengan se quedan.
        r.usuario = Box::leak(std::path::absolute(&u).map_or(u, |p| p.to_string_lossy().into_owned()).into_boxed_str());
        if let Some(i) = tras("--idioma").and_then(|i| textos::IDIOMAS.iter().position(|x| x.0 == i)) { poner_idioma(i); }
        teclado::instalar(&r, &teclado::Teclas::leer(&r)).map_or_else(|f| consola::error(&f), |_| 0)
    } else if hay("--prepare") {
        let junto = args.iter().find_map(|a| a.strip_prefix("--game=")).map(str::to_string);
        externo::preparar(&r, junto.or(tras("--game")).map(PathBuf::from))
    } else if hay("--play") {
        externo::jugar(&r)
    } else if let Some(c) = tras("--verificar") {
        consola::verificar(c.as_ref())
    } else if let Some(c) = tras("--construir") {
        consola::construir(&r, c.as_ref(), hay("--desde-cero"))
    } else {
        // --pagina y --foto sirven para las capturas de prueba.
        let p = match tras("--pagina").as_deref() {
            Some("configuracion") => interfaz::Pagina::Configuracion,
            Some("construir") => interfaz::Pagina::Construir,
            Some("video") => interfaz::Pagina::Video,
            Some("audio") => interfaz::Pagina::Audio,
            Some("controles") => interfaz::Pagina::Controles,
            Some("extras") => interfaz::Pagina::Extras,
            Some("avanzado") => interfaz::Pagina::Avanzado,
            _ => interfaz::Pagina::Inicio,
        };
        ventana::abrir(r, p, tras("--foto").and_then(|n| n.parse().ok())).is_err() as i32
    };
    std::process::exit(codigo);
}

mod consola {
    use crate::{canal::*, construir, idioma, juego, rutas::Rutas};
    use std::{path::Path, sync::mpsc, thread};
    use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};

    pub fn error(f: &crate::textos::Frase) -> i32 {
        unsafe { let _ = AttachConsole(ATTACH_PARENT_PROCESS); }
        println!("ERROR: {}", f.texto(idioma()));
        1
    }

    pub fn verificar(ruta: &Path) -> i32 {
        unsafe { let _ = AttachConsole(ATTACH_PARENT_PROCESS); }
        let i = juego::verificar(ruta);
        for p in &i.pruebas {
            println!("{} {}: {}", if p.bien { "OK " } else { "MAL" }, p.nombre.texto(idioma()), p.detalle.texto(idioma()));
        }
        println!("{}", i.resumen.texto(idioma()));
        !i.bien as i32
    }

    pub fn construir(r: &Rutas, ruta: &Path, desde_cero: bool) -> i32 {
        unsafe { let _ = AttachConsole(ATTACH_PARENT_PROCESS); }
        let (tx, rx) = mpsc::channel();
        let (r, ruta) = (r.clone(), ruta.to_path_buf());
        thread::spawn(move || {
            let c = Canal::nuevo(tx, 0);
            let fin = construir::preparar(&r, &ruta, desde_cero, &c);
            c.mandar(Aviso::FinObra(fin));
        });
        let mut antes = (9, -10.0);
        for a in rx {
            match a {
                Aviso::Linea(f) => println!("{}", f.texto(idioma())),
                Aviso::Salida(s) => println!("    {s}"),
                Aviso::Avance(e, p, f, d) if e != antes.0 || p - antes.1 >= 10.0 => {
                    antes = (e, p);
                    println!("  [{}] {p:3.0}% {} {d}", e + 1, f.texto(idioma()));
                }
                Aviso::FinObra(Ok(())) => return 0,
                Aviso::FinObra(Err(f)) => {
                    println!("ERROR: {}", f.texto(idioma()));
                    return 1;
                }
                _ => {}
            }
        }
        2
    }
}
