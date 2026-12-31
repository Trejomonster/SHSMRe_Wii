//! Lo que el juego necesita en su carpeta de usuario (controles, iconos y ajustes) y las opciones que se
//! cambian desde el launcher. Nunca se reescribe un archivo entero: solo las claves de cada cosa.

use crate::{cambios, frase, juego::sha256, pantalla::{self, Monitor, Tamano, FORMAS}, rutas::Rutas, salidas::Eleccion, teclado::{self, Teclas}, telefono, textos::{Frase, IDIOMAS}};
use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};
use windows::Win32::Globalization::GetUserDefaultLocaleName;

pub fn texturas(r: &Rutas) -> PathBuf { r.a(r.usuario).join("Load/Textures/R5WEA4") }

/// Pone claves en una seccion de un .ini y respeta todo lo demas. Con `faltan`, solo las que no esten.
pub fn poner(texto: &str, seccion: &str, igual: &str, claves: &[(&str, &str)], faltan: bool) -> String {
    let mut l: Vec<String> = texto.lines().map(str::to_string).collect();
    let cab = format!("[{seccion}]");
    let ini = l.iter().position(|x| x.trim().eq_ignore_ascii_case(&cab)).unwrap_or_else(|| {
        l.push(cab);
        l.len() - 1
    });
    for (k, v) in claves {
        let fin = l[ini + 1..].iter().position(|x| x.trim_start().starts_with('[')).map_or(l.len(), |i| ini + 1 + i);
        let pos = (ini + 1..fin).find(|&i| l[i].split_once('=').is_some_and(|(a, _)| a.trim().eq_ignore_ascii_case(k)));
        match pos {
            Some(_) if faltan => {}
            Some(i) => l[i] = format!("{k}{igual}{v}"),
            None => {
                // Detras de la ultima linea con contenido de la seccion.
                let i = (ini..fin).rev().find(|&i| !l[i].trim().is_empty()).unwrap_or(ini);
                l.insert(i + 1, format!("{k}{igual}{v}"));
            }
        }
    }
    l.join("\n") + "\n"
}

pub fn valor(texto: &str, seccion: &str, clave: &str) -> Option<String> {
    let mut dentro = false;
    for l in texto.lines().map(str::trim) {
        if l.starts_with('[') {
            dentro = l.trim_matches(['[', ']']).eq_ignore_ascii_case(seccion);
        } else if let (true, Some((k, v))) = (dentro, l.split_once('=')) {
            if k.trim().eq_ignore_ascii_case(clave) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

pub fn leer(f: &Path) -> String { fs::read_to_string(f).unwrap_or_default() }
pub fn escribir(f: &Path, texto: &[u8]) -> Result<(), Frase> {
    let mal = |e: std::io::Error| frase!(NoEscribe, f.display(), e);
    if let Some(p) = f.parent() {
        fs::create_dir_all(p).map_err(mal)?;
    }
    fs::write(f, texto).map_err(mal)
}

/// Que version de controles, iconos y ajustes hay puesta: la huella de todo y la de los controles.
fn huellas(r: &Rutas) -> (String, String) {
    let p = r.a(r.perfil);
    let mandos = sha256(&fs::read(p.join("WiimoteNew.ini")).unwrap_or_default());
    let mut b = format!("{mandos}{:?}{:?}{}", cambios::SIEMPRE, cambios::SI_FALTAN, teclado::DIBUJOS);
    for f in cambios::ICONOS {
        b += &format!("{f}{}", sha256(&fs::read(p.join("textures/R5WEA4").join(f)).unwrap_or_default()));
    }
    for f in telefono::capas() {
        b += &sha256(&fs::read(p.join("phone").join(f)).unwrap_or_default());
    }
    (sha256(b.as_bytes()), mandos)
}
fn sello(r: &Rutas) -> PathBuf { r.a(r.usuario).join("launcher-profile.txt") }

/// Esta version trae controles, iconos o ajustes que aun no se han puesto.
pub fn pendiente(r: &Rutas) -> bool { leer(&sello(r)).lines().next() != Some(&huellas(r).0) }

/// Controles, iconos por mando y ajustes que necesita el juego. Las partidas no se tocan.
pub fn instalar(r: &Rutas) -> Result<(), Frase> {
    let config = r.a(r.usuario).join("Config");
    let (todo, huella_mandos) = huellas(r);
    let mandos = fs::read_to_string(r.a(r.perfil).join("WiimoteNew.ini")).map_err(|e| frase!(NoLee, "WiimoteNew.ini", e))?;
    let mut nuevos: Vec<(&str, String)> = vec![];
    // Si los controles son los mismos que se pusieron la ultima vez, se respeta lo que se haya cambiado.
    if leer(&sello(r)).lines().nth(1) != Some(&huella_mandos) || !config.join("WiimoteNew.ini").exists() {
        nuevos.push(("WiimoteNew.ini", mandos));
    }
    for (lista, faltan) in [(cambios::SIEMPRE, false), (cambios::SI_FALTAN, true)] {
        for (archivo, seccion, claves) in lista {
            let i = nuevos.iter().position(|n| n.0 == *archivo).unwrap_or_else(|| {
                nuevos.push((archivo, leer(&config.join(archivo))));
                nuevos.len() - 1
            });
            nuevos[i].1 = poner(&nuevos[i].1, seccion, " = ", claves, faltan);
        }
    }

    let hora = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let copia = r.a(r.usuario).join(format!("Backup/launcher-{hora}"));
    for (nombre, nuevo) in nuevos {
        let f = config.join(nombre);
        let viejo = fs::read(&f).ok();
        if viejo.as_ref().is_some_and(|v| String::from_utf8_lossy(v).lines().eq(nuevo.lines())) {
            continue;
        }
        if let Some(v) = viejo {
            escribir(&copia.join(nombre), &v)?;
        }
        escribir(&f, nuevo.as_bytes())?;
    }

    let destino = texturas(r);
    fs::create_dir_all(&destino).map_err(|e| frase!(NoEscribe, destino.display(), e))?;
    // Los iconos que puso una version anterior y ya no se usan taparian a los nuevos. Los ajenos se dejan.
    for f in leer(&sello(r)).lines().skip(2).filter(|f| f.starts_with("tex1_") && f.ends_with(".png") && !f.contains(['/', '\\', ':'])) {
        if !cambios::ICONOS.contains(&f) {
            let _ = fs::remove_file(destino.join(f));
        }
    }
    let origen = r.a(r.perfil).join("textures/R5WEA4");
    for f in cambios::ICONOS {
        fs::copy(origen.join(f), destino.join(f)).map_err(|e| frase!(NoEscribe, f, e))?;
    }
    telefono::instalar(r)?;
    // Las teclas que ya se hubieran elegido se quedan.
    teclado::instalar(r, &Teclas::leer(r))?;
    if !r.a(r.usuario).join("config.ini").exists() {
        Ajustes::nuevos(&pantalla::monitores()).guardar(r)?;
    }
    escribir(&sello(r), format!("{todo}\n{huella_mandos}\n{}\n", cambios::ICONOS.join("\n")).as_bytes())
}

// --- Opciones ---

/// Las intros del juego, con su clave en config.ini: en false, el motor se la salta.
const INTROS: [&str; 3] = ["intro_nintendo", "intro_warnings", "intro_developers"];

/// Los ajustes que van en una barra, con su clave en config.ini o, los volumenes, en Dolphin.ini.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Barra { Escala, Fps, Fov, Estatica, Volumen, VolumenMando, GananciaMando, Sensibilidad }
impl Barra {
    /// Minimo, maximo, paso y valor de fabrica.
    pub const fn limites(self) -> (i32, i32, i32, i32) {
        match self { Barra::Escala => (50, 200, 5, 100), Barra::Fps => (60, 240, 1, 60), Barra::Fov => (-20, 40, 1, 0), Barra::Estatica | Barra::Volumen | Barra::VolumenMando => (0, 100, 1, 100), Barra::GananciaMando => (0, 800, 25, 0), Barra::Sensibilidad => (1, 10, 1, 5) }
    }
    const fn clave(self) -> &'static str { match self { Barra::Escala => "render_scale", Barra::Fps => "fps_limit", Barra::Fov => "fov", Barra::Estatica => "static", Barra::Volumen => "Volume", Barra::VolumenMando => "WiimoteVolume", Barra::Sensibilidad => "mouse_sensitivity", Barra::GananciaMando => "WiimoteGain" } }
    /// El valor permitido mas cercano.
    pub fn encajar(self, v: f32) -> i32 {
        let (a, b, paso, _) = self.limites();
        ((v / paso as f32).round() as i32 * paso).clamp(a, b)
    }
}

#[derive(Clone, PartialEq)]
pub struct Ajustes {
    /// Vacio, el principal.
    pub monitor: String,
    /// Indice en FORMAS.
    pub forma: usize,
    /// Sin elegir, la mayor que quepa en el monitor.
    pub resolucion: Option<Tamano>,
    pub escala: i32,
    /// Lo mas que puede dar el juego, que mide el tiempo y no se acelera.
    pub fps: i32,
    pub fov: i32,
    pub estatica: i32,
    pub completa: bool,
    pub vsync: bool,
    /// Anisotropico 16x: las texturas vistas de lado no se emborronan.
    pub filtro: bool,
    /// MSAA 4x. El motor lo ignora si la grafica no lo admite.
    pub suavizado: bool,
    /// Las barras negras de arriba y abajo de las escenas.
    pub barras: bool,
    /// El circulo con Harry (y el ojo en primera persona): con teclado y raton, y con mando.
    pub ocultar_raton: bool,
    pub ocultar_mando: bool,
    /// La linterna con el raton: con el puntero, como el mando de Wii, o girando la camara, y a que velocidad.
    pub raton_camara: bool,
    pub sensibilidad: i32,
    /// La luz del DualSense segun lo que pasa en el juego.
    pub luz: bool,
    /// Por donde suena el juego. Sin id, por la de Windows.
    pub salida: Eleccion,
    /// Y lo que en la consola sonaba por el mando de Wii.
    pub salida_mando: Eleccion,
    pub volumen: i32,
    pub volumen_mando: i32,
    /// Cuanto se suben esos audios, que el juego manda muy bajos.
    pub ganancia_mando: i32,
    pub nieve: bool,
    pub consola: bool,
    pub intros: [bool; 3],
    pub teclas: Teclas,
}

impl Ajustes {
    /// Como viene de fabrica, con la forma del monitor principal.
    pub fn nuevos(l: &[Monitor]) -> Self {
        let forma = pantalla::forma_auto(pantalla::elegido(l, ""));
        Ajustes { monitor: String::new(), forma, resolucion: None, escala: 100, fps: 60, fov: 0, estatica: 100, completa: false, vsync: false, filtro: true, suavizado: false, barras: true, ocultar_raton: false, ocultar_mando: true, raton_camara: false, sensibilidad: 5, luz: false, salida: Eleccion::default(), salida_mando: Eleccion::default(), volumen: 100, volumen_mando: 100, ganancia_mando: 0, nieve: true, consola: false, intros: [true; 3], teclas: Teclas::default() }
    }

    pub fn barra(&self, b: Barra) -> i32 { match b { Barra::Escala => self.escala, Barra::Fps => self.fps, Barra::Fov => self.fov, Barra::Estatica => self.estatica, Barra::Volumen => self.volumen, Barra::VolumenMando => self.volumen_mando, Barra::GananciaMando => self.ganancia_mando, Barra::Sensibilidad => self.sensibilidad } }
    pub fn poner_barra(&mut self, b: Barra, v: i32) { *match b { Barra::Escala => &mut self.escala, Barra::Fps => &mut self.fps, Barra::Fov => &mut self.fov, Barra::Estatica => &mut self.estatica, Barra::Volumen => &mut self.volumen, Barra::VolumenMando => &mut self.volumen_mando, Barra::GananciaMando => &mut self.ganancia_mando, Barra::Sensibilidad => &mut self.sensibilidad } = v; }

    /// La resolucion que tendra el juego.
    pub fn imagen(&self, l: &[Monitor]) -> Tamano { self.resolucion.unwrap_or_else(|| pantalla::auto(self.forma, pantalla::elegido(l, &self.monitor))) }
    /// Y a la que se dibuja, contando la escala.
    pub fn dibujo(&self, l: &[Monitor]) -> Tamano { pantalla::dibujo(self.imagen(l), self.escala) }

    /// Otro monitor: la imagen toma su forma y su resolucion.
    pub fn poner_monitor(&mut self, l: &[Monitor], i: usize) {
        self.monitor = l[i].id.clone();
        (self.forma, self.resolucion) = (pantalla::forma_auto(&l[i]), None);
    }
    pub fn poner_forma(&mut self, l: &[Monitor], f: usize) {
        self.forma = f;
        self.resolucion = self.resolucion.filter(|t| pantalla::resoluciones(f, pantalla::elegido(l, &self.monitor)).contains(t));
    }

    pub fn leer(r: &Rutas, l: &[Monitor]) -> Self {
        let u = r.a(r.usuario);
        Self::de_textos(&leer(&u.join("config.ini")), &leer(&u.join("Config/GFX.ini")), &leer(&u.join("Config/Dolphin.ini")), &leer(&r.ajustes()), l, Teclas::leer(r))
    }

    fn de_textos(c: &str, g: &str, s: &str, propio: &str, l: &[Monitor], teclas: Teclas) -> Self {
        let si = |v: Option<String>, normal: bool| v.map_or(normal, |v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes" | "on"));
        let v = |clave| valor(c, "Video", clave);
        let d = Ajustes::nuevos(l);
        let monitor = v("monitor").unwrap_or_default();
        let suyo = pantalla::elegido(l, &monitor);
        let tamano = v("resolution").and_then(|v| { let (w, h) = v.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).filter(|t: &Tamano| t.0 > 0 && t.1 > 0);
        let forma = v("aspect").and_then(|a| FORMAS.iter().position(|f| f.nombre == a));
        let numero = |b: Barra| v(b.clave()).and_then(|v| v.parse::<f32>().ok()).map_or(b.limites().3, |v| b.encajar(v));
        let sonido = |clave| valor(s, "DSP", clave);
        let volumen = |b: Barra| sonido(b.clave()).and_then(|v| v.parse::<f32>().ok()).map_or(b.limites().3, |v| b.encajar(v));
        let eleccion = |id, nombre| Eleccion { id: sonido(id).unwrap_or_default(), nombre: sonido(nombre).unwrap_or_default() };
        let mut escala = numero(Barra::Escala);
        // La que se elige en las opciones del juego manda sobre la automatica de aqui (game_settings.cpp).
        let del_juego = si(v("resolution_from_game"), false);
        let mut resolucion = tamano.filter(|_| del_juego || !si(valor(propio, "Launcher", "auto_resolution"), false));
        if let (None, Some(t)) = (forma, resolucion) {
            // De una version anterior, cuando la resolucion era solo la del dibujo: se respeta con la escala.
            if t.0 > suyo.maxima.0 || t.1 > suyo.maxima.1 || !pantalla::resoluciones(0, suyo).contains(&t) {
                resolucion = None;
                escala = pantalla::escala_para(t.1, pantalla::encajada(0, suyo.escritorio).1);
            }
        }
        let forma = forma.unwrap_or(if tamano.is_some() { 0 } else { d.forma });
        // La del monitor es siempre la automatica, aunque una version anterior la guardara como elegida.
        resolucion = resolucion.filter(|t| *t != pantalla::auto(forma, suyo));
        Ajustes {
            forma,
            monitor, resolucion, escala,
            fps: numero(Barra::Fps),
            fov: numero(Barra::Fov),
            estatica: numero(Barra::Estatica),
            barras: si(v("black_bars"), d.barras),
            completa: si(v("fullscreen"), d.completa),
            vsync: si(valor(g, "Hardware", "VSync"), d.vsync),
            filtro: valor(g, "Enhancements", "MaxAnisotropy").and_then(|v| v.parse::<i32>().ok()).map_or(d.filtro, |v| v > 0),
            suavizado: valor(g, "Settings", "MSAA").and_then(|v| v.parse::<u32>().ok()).map_or(d.suavizado, |v| v > 1),
            ocultar_raton: si(v("hide_cursor_keyboard"), d.ocultar_raton),
            ocultar_mando: si(v("hide_cursor_gamepad"), d.ocultar_mando),
            raton_camara: si(valor(c, "Input", "mouse_camera"), d.raton_camara),
            sensibilidad: valor(c, "Input", Barra::Sensibilidad.clave()).and_then(|v| v.parse::<f32>().ok()).map_or(d.sensibilidad, |v| Barra::Sensibilidad.encajar(v)),
            luz: si(valor(c, "Input", "lightbar"), d.luz),
            salida: eleccion("OutputDevice", "OutputDeviceName"),
            salida_mando: eleccion("WiimoteDevice", "WiimoteDeviceName"),
            volumen: volumen(Barra::Volumen),
            volumen_mando: volumen(Barra::VolumenMando),
            ganancia_mando: volumen(Barra::GananciaMando),
            nieve: si(valor(propio, "Launcher", "snow"), d.nieve),
            consola: si(valor(propio, "Launcher", "console"), d.consola),
            intros: INTROS.map(|k| si(v(k), true)),
            teclas,
        }
    }

    /// Lo que va a config.ini.
    fn a_texto(&self, viejo: &str, l: &[Monitor]) -> String {
        let texto = |b: bool| if b { "true" } else { "false" };
        let (w, h) = self.imagen(l);
        let mut c = poner(viejo, "Video", "=", &[("resolution", &format!("{w}x{h}")), ("backend", "Vulkan"), ("fullscreen", texto(self.completa)), ("aspect", FORMAS[self.forma].nombre), ("monitor", &self.monitor), ("resolution_from_game", "false")], false);
        for b in [Barra::Escala, Barra::Fps, Barra::Fov, Barra::Estatica] { c = poner(&c, "Video", "=", &[(b.clave(), &self.barra(b).to_string())], false); }
        c = poner(&c, "Video", "=", &[("black_bars", texto(self.barras)), ("hide_cursor_keyboard", texto(self.ocultar_raton)), ("hide_cursor_gamepad", texto(self.ocultar_mando))], false);
        c = poner(&c, "Input", "=", &[("mouse_camera", texto(self.raton_camara)), (Barra::Sensibilidad.clave(), &self.sensibilidad.to_string()), ("lightbar", texto(self.luz))], false);
        for (k, v) in INTROS.iter().zip(self.intros) { c = poner(&c, "Video", "=", &[(k, texto(v))], false); }
        poner(&c, "Video", "=", &[("show_fps_in_title", "true")], true)
    }

    /// Lo que va a GFX.ini.
    fn a_graficos(&self, viejo: &str) -> String {
        let c = poner(viejo, "Hardware", " = ", &[("VSync", if self.vsync { "True" } else { "False" })], false);
        // Con -1 manda lo que pida el juego.
        let c = poner(&c, "Enhancements", " = ", &[("MaxAnisotropy", if self.filtro { "4" } else { "-1" })], false);
        poner(&c, "Settings", " = ", &[("MSAA", if self.suavizado { "4" } else { "1" })], false)
    }

    /// Lo que va a Dolphin.ini.
    fn a_sonido(&self, viejo: &str) -> String {
        let (v, m, g) = (self.volumen.to_string(), self.volumen_mando.to_string(), self.ganancia_mando.to_string());
        poner(viejo, "DSP", " = ", &[("OutputDevice", &self.salida.id), ("OutputDeviceName", &self.salida.nombre), ("Volume", &v), ("WiimoteDevice", &self.salida_mando.id), ("WiimoteDeviceName", &self.salida_mando.nombre), ("WiimoteVolume", &m), ("WiimoteGain", &g)], false)
    }

    pub fn guardar(&self, r: &Rutas) -> Result<(), Frase> {
        let u = r.a(r.usuario);
        let texto = |b: bool| if b { "true" } else { "false" };
        let f = u.join("config.ini");
        let c = poner(&self.a_texto(&leer(&f), &pantalla::monitores()), "Video", "=", &[("language", idioma_del_juego(crate::idioma()))], false);
        escribir(&f, c.as_bytes())?;
        let f = u.join("Config/GFX.ini");
        escribir(&f, self.a_graficos(&leer(&f)).as_bytes())?;
        let f = u.join("Config/Dolphin.ini");
        escribir(&f, self.a_sonido(&leer(&f)).as_bytes())?;
        teclado::guardar(r, &self.teclas)?;
        propio(r, &[("snow", texto(self.nieve)), ("console", texto(self.consola)), ("auto_resolution", texto(self.resolucion.is_none()))])
    }
}

/// El juego esta en ingles, espanol y frances. Con el launcher en otro idioma, va en ingles.
pub fn idioma_del_juego(i: usize) -> &'static str {
    match IDIOMAS[i].0 { i @ ("es" | "fr") => i, _ => "en" }
}

/// Pone el juego en el idioma del launcher. Si aun no hay config.ini, lo hara `instalar`.
pub fn idioma_al_juego(r: &Rutas) -> Result<(), Frase> {
    let f = r.a(r.usuario).join("config.ini");
    let (c, i) = (leer(&f), idioma_del_juego(crate::idioma()));
    if c.is_empty() || valor(&c, "Video", "language").as_deref() == Some(i) { return Ok(()); }
    escribir(&f, poner(&c, "Video", "=", &[("language", i)], false).as_bytes())?;
    // Las teclas dibujadas llevan su nombre en ese idioma.
    teclado::instalar(r, &Teclas::leer(r))
}

/// El idioma guardado del launcher o, la primera vez, el de Windows.
pub fn idioma_elegido(r: &Rutas) -> usize {
    let i = dato(r, "language").unwrap_or_else(|| {
        let mut b = [0u16; 85];
        unsafe { GetUserDefaultLocaleName(&mut b); }
        String::from_utf16_lossy(&b[..2])
    });
    IDIOMAS.iter().position(|x| x.0 == i).unwrap_or(1)
}

/// Lo que solo le importa al launcher: idioma, copia elegida, menu lateral...
pub fn propio(r: &Rutas, claves: &[(&str, &str)]) -> Result<(), Frase> {
    let f = r.ajustes();
    escribir(&f, poner(&leer(&f), "Launcher", "=", claves, false).as_bytes())
}
pub fn dato(r: &Rutas, clave: &str) -> Option<String> { valor(&leer(&r.ajustes()), "Launcher", clave) }

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn idiomas() {
        let l: Vec<_> = (0..IDIOMAS.len()).map(|i| (IDIOMAS[i].0, idioma_del_juego(i))).collect();
        assert_eq!(l, [("es", "es"), ("en", "en"), ("pt", "en"), ("fr", "fr"), ("de", "en"), ("ja", "en")]);
    }
    #[test]
    fn ini() {
        let t = "[A]\nx = 1\ny=2\n\n[B]\nx = 3\n";
        let n = poner(t, "A", " = ", &[("X", "9"), ("z", "4")], false);
        assert_eq!(n, "[A]\nX = 9\ny=2\nz = 4\n\n[B]\nx = 3\n");
        assert_eq!(poner(t, "B", "=", &[("x", "7")], true), t);
        assert_eq!(poner("", "C", "=", &[("k", "v")], false), "[C]\nk=v\n");
        assert_eq!(valor(&n, "b", "X").as_deref(), Some("3"));
    }
    fn de(w: u32, h: u32) -> Monitor { Monitor { id: format!("m{w}"), escritorio: (w, h), maxima: (w, h), ..Default::default() } }
    fn leido(c: &str, propio: &str, l: &[Monitor]) -> Ajustes { Ajustes::de_textos(c, "", "", propio, l, Teclas::default()) }
    #[test]
    fn imagen_ida_y_vuelta() {
        let l = [de(1920, 1080), de(3440, 1440)];
        let mut a = Ajustes::nuevos(&l);
        assert_eq!((a.imagen(&l), a.dibujo(&l), a.forma), ((1920, 1080), (1920, 1080), 0));
        a.poner_monitor(&l, 1);
        assert_eq!((a.imagen(&l), a.forma), ((3440, 1440), 2));
        a.resolucion = Some((2560, 1080));
        assert_eq!((a.barras, a.ocultar_raton, a.ocultar_mando), (true, false, true));
        (a.escala, a.fov, a.estatica, a.completa, a.barras, a.ocultar_raton, a.ocultar_mando) = (200, -7, 35, true, false, true, false);
        assert_eq!((a.raton_camara, a.sensibilidad, a.luz), (false, 5, false));
        (a.raton_camara, a.sensibilidad, a.luz) = (true, 8, true);
        assert_eq!(a.dibujo(&l), (5120, 2160));
        let t = a.a_texto("[Video]\nlanguage=es\n", &l);
        for x in ["resolution=2560x1080", "aspect=21:9", "monitor=m3440", "render_scale=200", "fov=-7", "static=35", "black_bars=false", "hide_cursor_keyboard=true", "hide_cursor_gamepad=false", "mouse_camera=true", "mouse_sensitivity=8", "lightbar=true", "fullscreen=true", "language=es"] { assert!(t.lines().any(|y| y == x), "{x} en {t}"); }
        assert!(leido(&t, "", &l) == a);
        // Una resolucion que la forma nueva no tiene vuelve a la automatica.
        a.poner_forma(&l, 0);
        assert_eq!((a.resolucion, a.imagen(&l)), (None, (2560, 1440)));
        // Una mayor que el monitor vale, y se recuerda.
        let mut b = a.clone();
        b.resolucion = Some((3840, 2160));
        assert!(leido(&b.a_texto("", &l), "", &l) == b);
        // La del monitor es la automatica, y otro monitor trae la suya.
        assert_eq!(leido("[Video]\nresolution=3440x1440\naspect=21:9\nmonitor=m3440\n", "", &l).resolucion, None);
        b.poner_monitor(&l, 0);
        assert_eq!((b.forma, b.imagen(&l)), (0, (1920, 1080)));
        // Y con el monitor desconectado se usa el principal, sin olvidar cual era.
        let solo = &l[..1];
        assert_eq!((a.imagen(solo), a.monitor.as_str()), ((1920, 1080), "m3440"));
    }
    #[test]
    fn graficos_ida_y_vuelta() {
        let l = [de(1920, 1080)];
        let leido = |g: &str| { let a = Ajustes::de_textos("", g, "", "", &l, Teclas::default()); (a.vsync, a.filtro, a.suavizado) };
        // Sin las claves, como en una version anterior: con filtro y sin suavizado.
        assert_eq!(leido("[Settings]\nHiresTextures = True\n"), (false, true, false));
        for c in [(false, false, false), (true, false, true), (false, true, true), (true, true, false)] {
            let mut a = Ajustes::nuevos(&l);
            (a.vsync, a.filtro, a.suavizado) = c;
            let t = a.a_graficos("[Settings]\nHiresTextures = True\n[Hardware]\nVSync = True\n");
            assert!(t.contains("HiresTextures = True"));
            assert_eq!(leido(&t), c, "{t}");
            assert_eq!(a.a_graficos(&t), t);
        }
    }
    #[test]
    fn sonido_ida_y_vuelta() {
        let l = [de(1920, 1080)];
        let leido = |s: &str| Ajustes::de_textos("", "", s, "", &l, Teclas::default());
        // Sin las claves, como en una version anterior.
        assert!(leido("[DSP]\nBackend = Cubeb\n") == Ajustes::nuevos(&l));
        let mut a = Ajustes::nuevos(&l);
        a.salida = Eleccion { id: "{0.0.0.00000000}.{a-b}".into(), nombre: "Altavoces (A = B)".into() };
        a.salida_mando = Eleccion { id: "{0.0.0.00000000}.{c}".into(), nombre: "Altavoces (DualSense)".into() };
        (a.volumen, a.volumen_mando, a.ganancia_mando) = (0, 37, 450);
        let t = a.a_sonido("[Core]\nCPUThread = True\n[DSP]\nBackend = Cubeb\nVolume = 80\n");
        assert!(t.contains("CPUThread = True") && t.contains("Backend = Cubeb") && t.contains("Volume = 0\n"), "{t}");
        assert!(leido(&t) == a, "{t}");
        assert_eq!(a.a_sonido(&t), t);
        // De vuelta a las de fabrica.
        assert!(leido(&Ajustes::nuevos(&l).a_sonido(&t)) == Ajustes::nuevos(&l));
    }
    #[test]
    fn versiones_anteriores() {
        let l = [de(1920, 1080)];
        let v = |r: &str, p: &str| { let a = leido(&format!("[Video]\nresolution={r}\n"), p, &l); (a.resolucion, a.escala, a.forma, a.fov, a.estatica) };
        assert_eq!(v("1920x1080", ""), (None, 100, 0, 0, 100));
        assert_eq!(v("1280x720", ""), (Some((1280, 720)), 100, 0, 0, 100));
        assert_eq!(v("3840x2160", ""), (None, 200, 0, 0, 100));
        assert_eq!(v("2560x1440", ""), (None, 135, 0, 0, 100));
        assert_eq!(v("640x528", ""), (None, 50, 0, 0, 100));
        assert_eq!(v("1920x1080", "[Launcher]\nauto_resolution=true\n"), (None, 100, 0, 0, 100));
        assert_eq!(v("nada", ""), (None, 100, 0, 0, 100));
    }
    #[test]
    fn elegida_en_el_juego() {
        let l = [de(1920, 1080)];
        let automatica = "[Launcher]\nauto_resolution=true\n";
        let c = |r: &str, f: &str| format!("[Video]\nresolution={r}\naspect={f}\nresolution_from_game=true\n");
        let a = leido(&c("1280x720", "16:9"), automatica, &l);
        assert_eq!((a.resolucion, a.forma), (Some((1280, 720)), 0));
        // La mayor de cada forma es la automatica.
        let a = leido(&c("1920x810", "21:9"), automatica, &l);
        assert_eq!((a.forma, a.imagen(&l)), (2, pantalla::auto(2, &l[0])));
        // Al guardar aqui vuelve a mandar el launcher.
        let t = a.a_texto(&c("1920x810", "21:9"), &l);
        assert!(t.contains("resolution_from_game=false"), "{t}");
    }
    #[test]
    fn barras() {
        assert_eq!([48.0, 52.4, 52.6, 199.0, 900.0].map(|v| Barra::Escala.encajar(v)), [50, 50, 55, 200, 200]);
        assert_eq!([3.0, 143.7, 999.0].map(|v| Barra::Fps.encajar(v)), [60, 144, 240]);
        assert_eq!([-90.0, -0.4, 12.6].map(|v| Barra::Fov.encajar(v)), [-20, 0, 13]);
        assert_eq!([-3.0, 49.6, 101.0].map(|v| Barra::Estatica.encajar(v)), [0, 50, 100]);
    }
}
