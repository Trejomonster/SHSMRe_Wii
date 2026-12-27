//! Para que otro launcher (RecompLauncher) prepare y abra el juego sin pasar por la ventana. Nada de esto
//! actua sin sus argumentos: ver recomplauncher.json, en la raiz del proyecto.

use crate::{canal::*, construir, frase, idioma, juego, pantalla, perfil, poner_idioma, rutas::Rutas, sistema, textos::IDIOMAS};
use std::{io::Write, path::PathBuf, sync::mpsc, thread};

/// Codigos de salida de --play, explicados en recomplauncher.json. Los demas son los del juego.
const SIN_CONSTRUIR: i32 = 20;
const SIN_VULKAN: i32 = 21;
const NO_ABRE: i32 = 22;

/// Una linea cada vez, sin esperar a que se llene el buffer. Si ya no escucha nadie, da igual.
fn di(s: &str) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{s}").and_then(|_| o.flush());
}

/// Cuanto pesa cada etapa en el total: verificar, extraer, traducir y compilar.
fn total(etapa: usize, tanto: f32) -> f32 {
    const DESDE: [f32; 5] = [0.0, 0.01, 0.2, 0.3, 0.99];
    let e = etapa.min(3);
    DESDE[e] + (DESDE[e + 1] - DESDE[e]) * (tanto / 100.0).clamp(0.0, 1.0)
}

/// Construye el juego si hace falta. Sin copia, vale lo que se extrajo de ella la primera vez.
pub fn preparar(r: &Rutas, copia: Option<PathBuf>) -> i32 {
    let mal = |id: bool, f: &crate::textos::Frase| {
        let t = f.texto(idioma());
        di(&if id { format!("wrong-input game {t}") } else { t });
        1
    };
    if let Some(c) = &copia {
        let i = juego::verificar(c);
        if !i.bien { return mal(true, &i.resumen); }
    }
    let extraido = juego::extraido(r);
    if extraido && construir::construido(r) {
        if perfil::pendiente(r) {
            if let Err(f) = perfil::instalar(r) { return mal(false, &f); }
        }
        di("progress 1 Already built");
        return 0;
    }
    let origen = match copia {
        Some(c) => c,
        None if extraido => r.a(r.juego),
        None => return mal(false, &frase!(VerificaAntes)),
    };
    let (tx, rx) = mpsc::channel();
    let o = r.clone();
    thread::spawn(move || {
        let c = Canal::nuevo(tx, 0);
        let fin = construir::preparar(&o, &origen, false, &c);
        c.mandar(Aviso::FinObra(fin));
    });
    let mut antes = (0.0, String::new());
    for a in rx {
        match a {
            Aviso::Avance(e, p, f, d) => {
                let (n, que) = (total(e, p), f.texto(idioma()));
                if n - antes.0 >= 0.002 || que != antes.1 {
                    // Nunca hacia atras.
                    let n = n.max(antes.0);
                    di(format!("progress {n:.3} {que} {d}").trim_end());
                    antes = (n, que);
                }
            }
            Aviso::Salida(s) => di(&s),
            Aviso::FinObra(Ok(())) => {
                di(&format!("progress 1 {}", frase!(TodoListo).texto(idioma())));
                return 0;
            }
            Aviso::FinObra(Err(f)) => return mal(false, &f),
            _ => {}
        }
    }
    1
}

/// Abre el juego sin la ventana del launcher, espera a que se cierre y devuelve su codigo.
pub fn jugar(r: &Rutas) -> i32 {
    let mal = |codigo: i32, f: crate::textos::Frase| { di(&f.texto(idioma())); codigo };
    if !juego::extraido(r) || !construir::construido(r) { return mal(SIN_CONSTRUIR, frase!(VerificaAntes)); }
    if !sistema::hay_vulkan() { return mal(SIN_VULKAN, frase!(SinVulkan)); }
    if perfil::pendiente(r) {
        if let Err(f) = perfil::instalar(r) { return mal(NO_ABRE, f); }
    }
    // El idioma del juego puede haberse elegido fuera de aqui: guardar no debe cambiarlo.
    let config = perfil::leer(&r.a(r.usuario).join("config.ini"));
    if let Some(i) = perfil::valor(&config, "Video", "language").and_then(|v| IDIOMAS.iter().position(|x| x.0 == v)) { poner_idioma(i); }
    // Igual que el boton de jugar: la resolucion automatica sigue al monitor y a la relacion de aspecto.
    if let Err(f) = perfil::Ajustes::leer(r, &pantalla::monitores()).guardar(r) { return mal(NO_ABRE, f); }
    match sistema::arrancar(r, false) {
        Ok(mut h) => h.wait().ok().and_then(|s| s.code()).unwrap_or(0),
        Err(f) => mal(NO_ABRE, f),
    }
}

#[cfg(test)]
mod pruebas {
    use super::total;
    #[test]
    fn avance_creciente() {
        let l: Vec<f32> = (0..4).flat_map(|e| [0.0, 50.0, 100.0].map(|p| total(e, p))).collect();
        assert!(l.windows(2).all(|x| x[0] <= x[1]) && l[0] == 0.0 && l[11] < 1.0, "{l:?}");
    }
}
