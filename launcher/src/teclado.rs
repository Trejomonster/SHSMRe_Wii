//! Las teclas del juego: que hace cada una, donde se guardan y sus dibujos. Cada cual puede cambiarlas,
//! asi que los iconos del teclado (los botones del juego, la pagina Pausa > Controles y el movil de
//! Harry) no vienen hechos: se pintan aqui con las teclas elegidas. Los de los mandos si vienen hechos.

use crate::{cambios, dibujo::*, frase, perfil, rutas::Rutas, telefono, textos::{t, Frase, T}};
use std::path::Path;
use windows::{core::Result as Win, Win32::UI::Input::KeyboardAndMouse::*};

/// Nombre en Keyboard.ini, tecla de fabrica y nombre a la vista. El motor tiene la misma lista: KEY_DEFAULTS
/// en Unified.cpp.
pub const FUNCIONES: [(&str, &str, T); 17] = [
    ("Forward", "W", T::FnAdelante), ("Backward", "S", T::FnAtras), ("Left", "A", T::FnIzquierda), ("Right", "D", T::FnDerecha),
    ("Run", "Shift", T::FnCorrer), ("WalkSlowly", "LCONTROL", T::FnLento), ("LookBack", "C", T::FnVoltear),
    ("Action", "E", T::FnAccionar), ("Flashlight", "Q", T::FnLinterna), ("Flare", "R", T::FnBengala), ("Zoom", "Click 1", T::FnZoom),
    ("Phone", "TAB", T::FnTelefono), ("Dial", "UP", T::FnMarcar), ("GPS", "LEFT", T::FnGps),
    ("Camera", "RIGHT", T::FnCamara), ("Pause", "ESCAPE", T::FnPausa),
    ("Stats", "F3", T::FnEstadisticas),
];
// Su sitio en la lista.
const ADELANTE: usize = 0; const ATRAS: usize = 1; const IZQUIERDA: usize = 2; const DERECHA: usize = 3;
const CORRER: usize = 4; const LENTO: usize = 5; const VOLTEAR: usize = 6; const ACCIONAR: usize = 7;
const LINTERNA: usize = 8; const BENGALA: usize = 9; const ZOOM: usize = 10; const TELEFONO: usize = 11;
const MARCAR: usize = 12; const GPS: usize = 13; const CAMARA: usize = 14;
pub const PAUSA: usize = 15;
pub const ESTADISTICAS: usize = 16;
/// Si cambian los dibujos, se suma uno para que se vuelvan a pintar en las carpetas que ya los tienen.
pub const DIBUJOS: u32 = 5;

/// Las teclas que se pueden usar, con el codigo que da el teclado (mas 0x80 las extendidas), que no depende de
/// su distribucion. Faltan las que usa la ventana del juego (F1, F5, F7, F9, F10, F11 y Alt) y las de Windows.
const TECLAS: &[(&str, u32)] = &[
    ("ESCAPE", 0x01), ("1", 0x02), ("2", 0x03), ("3", 0x04), ("4", 0x05), ("5", 0x06), ("6", 0x07), ("7", 0x08), ("8", 0x09), ("9", 0x0A), ("0", 0x0B),
    ("MINUS", 0x0C), ("EQUALS", 0x0D), ("BACK", 0x0E), ("TAB", 0x0F), ("Q", 0x10), ("W", 0x11), ("E", 0x12), ("R", 0x13), ("T", 0x14), ("Y", 0x15),
    ("U", 0x16), ("I", 0x17), ("O", 0x18), ("P", 0x19), ("LBRACKET", 0x1A), ("RBRACKET", 0x1B), ("RETURN", 0x1C), ("LCONTROL", 0x1D), ("A", 0x1E),
    ("S", 0x1F), ("D", 0x20), ("F", 0x21), ("G", 0x22), ("H", 0x23), ("J", 0x24), ("K", 0x25), ("L", 0x26), ("SEMICOLON", 0x27), ("APOSTROPHE", 0x28),
    ("GRAVE", 0x29), ("Shift", 0x2A), ("BACKSLASH", 0x2B), ("Z", 0x2C), ("X", 0x2D), ("C", 0x2E), ("V", 0x2F), ("B", 0x30), ("N", 0x31), ("M", 0x32),
    ("COMMA", 0x33), ("PERIOD", 0x34), ("SLASH", 0x35), ("Shift", 0x36), ("MULTIPLY", 0x37), ("SPACE", 0x39), ("CAPITAL", 0x3A), ("F2", 0x3C),
    ("F3", 0x3D), ("F4", 0x3E), ("F6", 0x40), ("F8", 0x42), ("NUMPAD7", 0x47), ("NUMPAD8", 0x48), ("NUMPAD9", 0x49),
    ("SUBTRACT", 0x4A), ("NUMPAD4", 0x4B), ("NUMPAD5", 0x4C), ("NUMPAD6", 0x4D), ("ADD", 0x4E), ("NUMPAD1", 0x4F), ("NUMPAD2", 0x50), ("NUMPAD3", 0x51),
    ("NUMPAD0", 0x52), ("DECIMAL", 0x53), ("OEM_102", 0x56), ("F12", 0x58), ("NUMPADENTER", 0x9C), ("RCONTROL", 0x9D), ("DIVIDE", 0xB5), ("HOME", 0xC7),
    ("UP", 0xC8), ("PRIOR", 0xC9), ("LEFT", 0xCB), ("RIGHT", 0xCD), ("END", 0xCF), ("DOWN", 0xD0), ("NEXT", 0xD1), ("INSERT", 0xD2), ("DELETE", 0xD3),
];
pub const RATON: [&str; 5] = ["Click 0", "Click 1", "Click 2", "Click 3", "Click 4"];

/// La tecla que hay detras de un WM_KEYDOWN, si se puede usar.
pub fn tecla_de(lp: isize) -> Option<&'static str> {
    let codigo = (lp >> 16 & 0x7f) as u32 | if lp >> 24 & 1 == 1 { 0x80 } else { 0 };
    // El Mayus derecho no lleva la marca de extendida, pero algunos teclados se la ponen.
    TECLAS.iter().find(|x| x.1 == codigo || codigo == 0xB6 && x.1 == 0x36).map(|x| x.0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Teclas(pub [&'static str; 17]);

impl Default for Teclas {
    fn default() -> Self { Teclas(FUNCIONES.map(|f| f.1)) }
}

impl Teclas {
    pub fn leer(r: &Rutas) -> Self {
        let texto = perfil::leer(&archivo(r));
        Teclas(FUNCIONES.map(|(nombre, normal, _)| {
            let v = perfil::valor(&texto, "Keyboard", nombre).unwrap_or_default();
            TECLAS.iter().map(|x| x.0).chain(RATON).find(|x| *x == v).unwrap_or(normal)
        }))
    }

    /// Pone una tecla. Si ya hacia otra cosa, las dos se cambian, y se devuelve la otra.
    pub fn poner(&mut self, funcion: usize, tecla: &'static str) -> Option<usize> {
        let otra = (0..FUNCIONES.len()).find(|&i| i != funcion && self.0[i] == tecla);
        if let Some(o) = otra { self.0[o] = self.0[funcion]; }
        self.0[funcion] = tecla;
        otra
    }

    /// La flecha sigue sirviendo para moverse por el movil mientras no haga otra cosa.
    fn flecha_vale(&self, flecha: &str, funcion: usize) -> bool { self.0.iter().position(|t| *t == flecha).is_none_or(|i| i == funcion) }
}

fn archivo(r: &Rutas) -> std::path::PathBuf { r.a(r.usuario).join("Config/Keyboard.ini") }

/// Guarda las teclas y, si hace falta, vuelve a pintar sus iconos.
pub fn guardar(r: &Rutas, teclas: &Teclas) -> Result<(), Frase> {
    if archivo(r).exists() && Teclas::leer(r) == *teclas { return Ok(()); }
    instalar(r, teclas)
}

pub fn instalar(r: &Rutas, teclas: &Teclas) -> Result<(), Frase> {
    let claves: Vec<_> = FUNCIONES.iter().zip(teclas.0).map(|(f, t)| (f.0, t)).collect();
    perfil::escribir(&archivo(r), perfil::poner("", "Keyboard", " = ", &claves, false).as_bytes())?;
    pintar(r, teclas)
}

// --- Nombres ---

/// Lo que escribe esa tecla en la distribucion de este PC.
fn escrito(tecla: &str) -> Option<String> {
    let codigo = TECLAS.iter().find(|x| x.0 == tecla)?.1;
    // Las del teclado numerico y las que tienen nombre no van por lo que escriben.
    if !(0x02..=0x0D).contains(&codigo) && !(0x10..=0x1B).contains(&codigo) && !(0x1E..=0x29).contains(&codigo) && !(0x2B..=0x35).contains(&codigo) && codigo != 0x56 {
        return None;
    }
    let c = unsafe {
        let d = GetKeyboardLayout(0);
        MapVirtualKeyExW(MapVirtualKeyExW(codigo, MAPVK_VSC_TO_VK, Some(d)), MAPVK_VK_TO_CHAR, Some(d)) & 0x7fff_ffff
    };
    char::from_u32(c).filter(|c| !c.is_control() && !c.is_whitespace()).map(|c| c.to_uppercase().collect())
}

/// Nombre completo, en el idioma del launcher.
pub fn nombre(tecla: &str, idioma: usize) -> String {
    if let Some(s) = escrito(tecla) { return s; }
    let t = |k| t(idioma, k).to_string();
    match tecla {
        "ESCAPE" => "Esc".into(), "TAB" => "Tab".into(), "Shift" => "Shift".into(),
        "SPACE" => t(T::TeclaEspacio), "RETURN" => t(T::TeclaIntro), "BACK" => t(T::TeclaRetroceso), "DELETE" => t(T::TeclaSupr),
        "INSERT" => t(T::TeclaInsert), "HOME" => t(T::TeclaInicio), "END" => t(T::TeclaFin), "PRIOR" => t(T::TeclaRePag), "NEXT" => t(T::TeclaAvPag),
        "CAPITAL" => t(T::TeclaBloq), "LCONTROL" => t(T::TeclaCtrlIzq), "RCONTROL" => t(T::TeclaCtrlDer),
        "UP" => t(T::TeclaArriba), "DOWN" => t(T::TeclaAbajo), "LEFT" => t(T::TeclaIzq), "RIGHT" => t(T::TeclaDer),
        "Click 0" => t(T::ClicIzq), "Click 1" => t(T::ClicDer), "Click 2" => t(T::ClicCentro),
        "Click 3" => format!("{} 4", t(T::BotonRaton)), "Click 4" => format!("{} 5", t(T::BotonRaton)),
        "NUMPADENTER" => format!("Num {}", t(T::TeclaIntro)),
        x => numerico(x).unwrap_or_else(|| x.to_string()),
    }
}
fn numerico(tecla: &str) -> Option<String> {
    Some(format!("Num {}", match tecla { "ADD" => "+", "SUBTRACT" => "\u{2212}", "MULTIPLY" => "*", "DIVIDE" => "/", "DECIMAL" => ".", x => x.strip_prefix("NUMPAD")? }))
}

/// Los idiomas del juego, con el nombre de su variante de la pagina de controles.
const IDIOMAS_JUEGO: [(&str, &str); 3] = [("en", ""), ("es", "-es"), ("fr", "-fr")];

/// Lo corto que cabe en una tecla dibujada.
fn corto(tecla: &str, idioma: usize) -> String {
    let de = |x: [&str; 3]| x[idioma].to_string();
    match tecla {
        "ESCAPE" => "ESC".into(), "LCONTROL" => "CTRL".into(),
        "SPACE" => de(["SPACE", "ESPACIO", "ESPACE"]), "BACK" => de(["BACK", "RETR", "RETOUR"]), "DELETE" => de(["DEL", "SUPR", "SUPPR"]),
        "INSERT" => "INS".into(), "HOME" => de(["HOME", "INICIO", "DÉBUT"]), "END" => de(["END", "FIN", "FIN"]),
        "PRIOR" => de(["PG UP", "RE PÁG", "PG PRÉC"]), "NEXT" => de(["PG DN", "AV PÁG", "PG SUIV"]), "CAPITAL" => de(["CAPS", "BLOQ", "VERR"]),
        "RCONTROL" => de(["R CTRL", "CTRL D", "CTRL D"]), "Shift" => "SHIFT".into(),
        x => escrito(x).or_else(|| numerico(x)).unwrap_or_else(|| x.to_string()).to_uppercase(),
    }
}

// --- Dibujos ---

const BORDE: Color = c(0x1c1c1e, 1.0);
const CARA: Color = c(0xd6d8dc, 1.0);
const TINTA: Color = c(0x34363c, 1.0);
const CLARO: Color = c(0xf0f1f4, 1.0);
const AZUL: Color = c(0x083692, 1.0);
const CIAN: Color = c(0x00c8dc, 1.0);
/// El trazo de los botones del movil.
const MOVIL: Color = c(0x14beeb, 1.0);

/// Los botones del juego. Cada casilla conserva su sitio, porque el juego recorta la imagen por coordenadas fijas.
const BOTONES: &str = "tex1_256x64_07e1b7f4228d7eee_$_9";
const LAMINA: &str = "tex1_64x256_5913e6d094694c4e_$_9";
/// El aviso de nadar: la tecla de avanzar, suelta y pulsada. El motor las turna.
const NADAR: [&str; 2] = ["tex1_128x128_c094252068283846_$_8", "tex1_128x128_b70bdb5479490501_$_8"];

fn letrero(tamano: f32, color: Color) -> Letra { letra(tamano, 600, color).familia("Segoe UI") }

/// Texto centrado por lo que se ve de el, mas pequeno si no cabe.
fn centrado(p: &Pintor, r: Rect, s: &str, alto: f32, cabe: f32, color: Color) {
    let mut l = letrero(r.h * alto, color);
    let mut q = p.d.tinta(s, &l);
    if q.w > r.w * cabe {
        l.tamano *= r.w * cabe / q.w;
        q = p.d.tinta(s, &l);
    }
    p.texto(s, r.x + (r.w - q.w) / 2.0 - q.x, r.y + (r.h - q.h) / 2.0 - q.y, 4000.0, l);
}

fn triangulo(p: &Pintor, x: f32, y: f32, q: f32, flecha: &str, color: Color) {
    let v = match flecha { "UP" => [(0.0, -q), (q, q), (-q, q)], "DOWN" => [(0.0, q), (q, -q), (-q, -q)], "LEFT" => [(-q, 0.0), (q, -q), (q, q)], _ => [(q, 0.0), (-q, -q), (-q, q)] };
    p.poligono(&v.map(|(a, b)| (x + a, y + b)), color);
}

fn es_flecha(tecla: &str) -> bool { ["UP", "DOWN", "LEFT", "RIGHT"].contains(&tecla) }

/// Una tecla o un boton del raton.
fn simbolo(p: &Pintor, r: Rect, tecla: &str, idioma: usize, azul: bool) {
    if let Some(b) = RATON.iter().position(|x| *x == tecla) { return raton(p, r, Some(b)); }
    let (cara, tinta) = if azul { (AZUL, CLARO) } else { (CARA, TINTA) };
    let g = r.h * 0.06;
    p.caja(r, r.h * 0.2, Relleno::Liso(BORDE));
    p.caja(rect(r.x + g, r.y + g, r.w - 2.0 * g, r.h - 3.4 * g), r.h * 0.16, Relleno::Liso(cara));
    let (cx, cy) = (r.x + r.w / 2.0, r.y + (r.h - 1.6 * g) / 2.0);
    if es_flecha(tecla) {
        triangulo(p, cx, cy, r.h.min(r.w) * 0.2, tecla, tinta);
    } else if tecla == "RETURN" {
        let k = r.w.min(r.h * 1.3);
        let (x, y) = (cx - k / 2.0, |n: f32| r.y + r.h * n);
        for (a, b, c, d) in [(0.7, 0.24, 0.7, 0.54), (0.7, 0.54, 0.4, 0.54)] { p.linea(x + k * a, y(b), x + k * c, y(d), r.h * 0.09, tinta); }
        p.circulo(x + k * 0.7, y(0.54), r.h * 0.045, tinta);
        p.poligono(&[(x + k * 0.22, y(0.54)), (x + k * 0.44, y(0.37)), (x + k * 0.44, y(0.71))], tinta);
    } else {
        centrado(p, rect(r.x, r.y, r.w, r.h - 1.6 * g), &corto(tecla, idioma), 0.62, 0.84, tinta);
    }
}

/// El raton, con el boton que hay que pulsar en color.
fn raton(p: &Pintor, r: Rect, boton: Option<usize>) {
    let h = r.h;
    let w = (h * 0.74).min(r.w);
    let (cx, g) = (r.x + r.w / 2.0, h * 0.06);
    let (a, b, corte) = (cx - w / 2.0, cx + w / 2.0, r.y + h * 0.46);
    p.caja(rect(a, r.y, w, h), w * 0.48, Relleno::Liso(BORDE));
    p.caja(rect(a + g, r.y + g, w - 2.0 * g, h - 2.0 * g), w * 0.48 - g, Relleno::Liso(CARA));
    if let Some(lado @ (0 | 1)) = boton {
        let s = if lado == 0 { -1.0 } else { 1.0 };
        let radio = w * 0.48 - g;
        let borde = w / 2.0 - g;
        let mut v = vec![(cx, corte), (cx, r.y + g)];
        for i in 0..=24 {
            let (sen, cos) = (i as f32 / 24.0 * std::f32::consts::FRAC_PI_2).sin_cos();
            v.push((cx + s * (borde - radio + radio * sen), r.y + g + radio - radio * cos));
        }
        v.push((cx + s * borde, corte));
        p.poligono(&v, CIAN);
    }
    let t = h * 0.05;
    p.linea(a + g, corte, b - g, corte, t, BORDE);
    p.linea(cx, r.y + g, cx, corte, t, BORDE);
    if boton == Some(2) {
        let q = rect(cx - w * 0.13, r.y + h * 0.13, w * 0.26, h * 0.26);
        p.caja(q.crecer(t * 0.8), w * 0.13 + t * 0.8, Relleno::Liso(BORDE));
        p.caja(q, w * 0.13, Relleno::Liso(CIAN));
    }
    if let Some(n @ 3..) = boton {
        centrado(p, rect(a, corte, w, h * 0.46), &format!("{}", n + 1), 0.8, 0.8, TINTA);
    }
}

/// El raton que se mueve hacia cualquier lado, sin pulsar nada.
fn raton_libre(p: &Pintor, r: Rect) {
    let (cx, cy, q) = (r.x + r.w / 2.0, r.y + r.h / 2.0, r.h * 0.1);
    let h = r.h * 0.5;
    raton(p, rect(cx - h / 2.0, cy - h / 2.0, h, h), None);
    for (f, x, y) in [("UP", cx, r.y + q), ("DOWN", cx, r.y + r.h - q), ("LEFT", cx - r.h * 0.42, cy), ("RIGHT", cx + r.h * 0.42, cy)] { triangulo(p, x, y, q, f, CIAN); }
}

/// Una tecla mientras se pulsa: mas abajo, sin canto y en color. Un boton del raton se queda como esta.
fn pulsada(p: &Pintor, r: Rect, tecla: &str, idioma: usize) {
    if RATON.contains(&tecla) { return raton(p, rect(r.x + r.w * 0.08, r.y + r.h * 0.14, r.w * 0.84, r.h * 0.84), RATON.iter().position(|x| *x == tecla)); }
    let g = r.h * 0.06;
    let r = rect(r.x, r.y + 2.4 * g, r.w, r.h - 2.4 * g);
    p.caja(r, r.h * 0.2, Relleno::Liso(BORDE));
    p.caja(rect(r.x + g, r.y + g, r.w - 2.0 * g, r.h - 2.0 * g), r.h * 0.16, Relleno::Liso(CIAN));
    if es_flecha(tecla) { triangulo(p, r.x + r.w / 2.0, r.y + r.h / 2.0, r.h.min(r.w) * 0.2, tecla, TINTA) } else { centrado(p, r, &corto(tecla, idioma), 0.66, 0.84, TINTA) }
}

/// Las cuatro de moverse, colocadas como en el teclado.
fn moverse(p: &Pintor, r: Rect, k: &Teclas, idioma: usize) {
    let (m, n) = (r.w / 3.0, r.h / 2.0);
    for (f, i, j) in [(ADELANTE, 1.0, 0.0), (IZQUIERDA, 0.0, 1.0), (ATRAS, 1.0, 1.0), (DERECHA, 2.0, 1.0)] {
        simbolo(p, rect(r.x + i * m, r.y + j * n, m * 0.97, n * 0.97), k.0[f], idioma, false);
    }
}

/// Las cuatro flechas, con unas en color.
fn flechas(p: &Pintor, r: Rect, vivas: &[&str]) {
    let (m, n) = (r.w / 3.0, r.h / 2.0);
    for (f, i, j) in [("UP", 1.0, 0.0), ("LEFT", 0.0, 1.0), ("DOWN", 1.0, 1.0), ("RIGHT", 2.0, 1.0)] {
        let q = rect(r.x + i * m + 0.3, r.y + n * (0.25 + j * 0.85), m - 0.6, n * 0.85 - 0.5);
        p.caja(q, 1.2, Relleno::Liso(BORDE));
        p.caja(q.crecer(-0.7), 1.0, Relleno::Liso(if vivas.contains(&f) { CIAN } else { CARA }));
        triangulo(p, q.x + q.w / 2.0, q.y + q.h / 2.0, m * 0.17, f, TINTA);
    }
}

/// Las casillas de los botones, en puntos de la imagen original de 256x64.
fn botones(p: &Pintor, k: &Teclas, idioma: usize, accion: &str, volver: &str) {
    let q = |a: f32, b: f32, c: f32, d: f32| rect(a + 0.6, b + 0.6, c - a - 1.2, d - b - 1.2);
    let uno = |r: Rect, t: &str| simbolo(p, r, t, idioma, false);
    raton_libre(p, q(0.0, 0.0, 36.0, 24.0));

    let lados = |r: Rect, izq: &str, der: &str| {
        let m = r.w / 2.0;
        let alto = |x| rect(x, r.y + r.h * 0.12, m * 0.96, r.h * 0.82);
        uno(alto(r.x), izq);
        uno(alto(r.x + r.w - m * 0.96), der);
    };
    lados(q(39.0, 1.0, 75.0, 24.0), k.0[IZQUIERDA], k.0[DERECHA]);
    let arriba = q(78.0, 1.0, 101.0, 29.0);
    uno(rect(arriba.x, arriba.y + arriba.h - arriba.w, arriba.w, arriba.w), k.0[ADELANTE]);

    // La cruceta: las flechas, o lo que se haya puesto en su lugar.
    flechas(p, q(128.0, 0.0, 151.0, 24.0), &[]);
    for (r, f, funcion) in [(q(102.0, 0.0, 126.0, 24.0), "DOWN", VOLTEAR), (q(153.0, 0.0, 176.0, 24.0), "UP", MARCAR)] {
        if k.flecha_vale(f, funcion) { flechas(p, r, &[f]) } else { uno(r.crecer(-1.0), k.0[funcion]) }
    }
    let r = q(178.0, 0.0, 201.0, 24.0);
    if k.flecha_vale("LEFT", GPS) && k.flecha_vale("RIGHT", CAMARA) { flechas(p, r, &["LEFT", "RIGHT"]) } else { lados(rect(r.x, r.y + 5.0, r.w, 13.0), k.0[GPS], k.0[CAMARA]) }

    uno(q(202.0, 0.0, 230.0, 20.0), k.0[BENGALA]);
    uno(q(231.0, 0.0, 253.0, 22.0), accion);
    uno(q(38.0, 25.0, 65.0, 43.0), k.0[ZOOM]);
    simbolo(p, q(66.0, 30.0, 85.0, 49.0), accion, idioma, true);
    uno(q(102.0, 25.0, 124.0, 47.0), k.0[PAUSA]);
    uno(q(125.0, 25.0, 145.0, 45.0), k.0[LINTERNA]);
    uno(q(146.0, 25.0, 166.0, 45.0), volver);
    simbolo(p, q(167.0, 25.0, 186.0, 44.0), volver, idioma, true);
    uno(q(202.0, 21.0, 229.0, 41.0), k.0[CORRER]);
    uno(q(230.0, 23.0, 252.0, 45.0), "DELETE");
    simbolo(p, q(187.0, 42.0, 206.0, 61.0), "DELETE", idioma, true);
    uno(q(0.0, 43.0, 21.0, 64.0), "RETURN");
    uno(q(88.0, 48.0, 114.0, 64.0), k.0[VOLTEAR]);
    // La mano: coger y girar lo cogido, que no dependen de las teclas elegidas (`TURN_LEFT` en Unified.cpp).
    uno(q(208.0, 42.0, 230.0, 64.0), "Click 0");
    lados(q(116.0, 48.0, 152.0, 64.0), "Q", "E");
    // Las que se pulsan una y otra vez para trepar mas rapido, sueltas y hundidas (`Prompts` en el motor).
    for (suelta, hundida, tecla) in [(q(85.0, 30.0, 102.0, 48.0), q(231.0, 46.0, 248.0, 64.0), accion), (q(152.0, 46.0, 187.0, 64.0), q(0.0, 25.0, 36.0, 43.0), "SPACE")] {
        uno(suelta, tecla);
        pulsada(p, hundida, tecla, idioma);
    }
}

/// Filas de la pagina que no son una funcion de la lista.
const RATON_MIRA: usize = 100;

/// La pagina Pausa > Controles, de 570x290.
fn lamina(p: &Pintor, k: &Teclas, idioma: usize) {
    let caja = |x: f32, y: f32, w: f32, h: f32| rect(x - w / 2.0, y - h / 2.0, w, h);
    let izq = [(ADELANTE, "Move"), (CORRER, "Run"), (LENTO, "Walk Slowly"), (BENGALA, "Flare"), (MARCAR, "Dial"), (GPS, "GPS"), (CAMARA, "Camera")];
    let der = [(RATON_MIRA, "Look / Throw Off"), (ACCIONAR, "Action"), (ZOOM, "Zoom"), (VOLTEAR, "Glance Back"), (TELEFONO, "Cell Phone"), (LINTERNA, "Flashlight"), (PAUSA, "Pause")];
    for (x, columna) in [(95.0, &izq[..]), (365.0, &der[..])] {
        for (i, &(f, rotulo)) in columna.iter().enumerate() {
            let y = 24.0 + i as f32 * 34.0;
            let tecla = k.0.get(f).copied().unwrap_or_default();
            if f == ADELANTE {
                moverse(p, caja(x, y, 42.0, 29.0), k, idioma);
            } else if f == RATON_MIRA {
                raton(p, caja(x, y, 26.0, 29.0), None);
                for s in [-1.0, 1.0] { p.poligono(&[(x + s * 22.0, y), (x + s * 17.0, y - 5.0), (x + s * 17.0, y + 5.0)], CIAN); }
            } else if es_flecha(tecla) {
                flechas(p, caja(x, y, 42.0, 29.0), &[tecla]);
            } else if RATON.contains(&tecla) {
                raton(p, caja(x, y, 26.0, 29.0), RATON.iter().position(|b| *b == tecla));
            } else {
                let largo = tecla != "RETURN" && corto(tecla, idioma).chars().count() > 1;
                simbolo(p, caja(x, y, if largo { 48.0 } else { 25.0 }, 24.0), tecla, idioma, false);
            }
            let s = cambios::ROTULOS.iter().find(|r| r[0] == rotulo).map_or(rotulo, |r| r[idioma]);
            let mut l = letra(14.5, 600, c(0xffffff, 1.0)).familia("Bahnschrift").espacio(0.7);
            while p.d.mide(s, 4000.0, &l).0 > 168.0 { l.tamano -= 0.25; }
            // Alineados por las mayusculas.
            let q = p.d.tinta("H", &l);
            p.texto(s, x + 34.0, y - q.y - q.h / 2.0, 4000.0, l);
        }
    }
}

/// La tecla con la que se nada, de 256x256. Las que llevan una palabra son mas anchas.
fn nadar(p: &Pintor, tecla: &str, idioma: usize, pulsar: bool) {
    let ancha = !RATON.contains(&tecla) && !es_flecha(tecla) && corto(tecla, idioma).chars().count() > 2;
    let (w, h) = if ancha { (240.0, 124.0) } else { (156.0, 156.0) };
    let r = rect(128.0 - w / 2.0, 128.0 - h / 2.0, w, h);
    if pulsar { pulsada(p, r, tecla, idioma) } else { simbolo(p, r, tecla, idioma, false) }
}

/// Un boton del movil de Harry, de 512x512, sobre su fondo.
fn boton_movil(p: &Pintor, tecla: &str, idioma: usize, fondo: Color) {
    let r = rect(0.0, 0.0, 512.0, 512.0);
    p.circulo(256.0, 256.0, 248.0, fondo);
    p.borde(r.crecer(-14.0), 242.0, 26.0, MOVIL, false);
    if let Some(b) = RATON.iter().position(|x| *x == tecla) {
        p.borde(rect(166.0, 110.0, 180.0, 292.0), 88.0, 22.0, MOVIL, false);
        if b < 2 {
            let s = if b == 0 { -1.0 } else { 1.0 };
            let mut v = vec![(256.0, 236.0), (256.0, 114.0)];
            for i in 0..=16 {
                let (sen, cos) = (i as f32 / 16.0 * std::f32::consts::FRAC_PI_2).sin_cos();
                v.push((256.0 + s * 86.0 * sen, 200.0 - 86.0 * cos));
            }
            v.push((256.0 + s * 86.0, 236.0));
            p.poligono(&v, MOVIL);
        }
        p.linea(256.0, 114.0, 256.0, 236.0, 18.0, MOVIL);
        p.linea(176.0, 236.0, 336.0, 236.0, 18.0, MOVIL);
        if b == 2 { p.caja(rect(236.0, 146.0, 40.0, 66.0), 20.0, Relleno::Liso(MOVIL)); }
        if b > 2 { centrado(p, rect(166.0, 246.0, 180.0, 130.0), &format!("{}", b + 1), 0.9, 0.9, MOVIL); }
    } else if es_flecha(tecla) {
        triangulo(p, 256.0, 256.0, 100.0, tecla, MOVIL);
    } else if tecla == "RETURN" {
        for (a, b, c, d) in [(350.0, 150.0, 350.0, 280.0), (350.0, 280.0, 230.0, 280.0)] { p.linea(a, b, c, d, 32.0, MOVIL); }
        p.circulo(350.0, 280.0, 16.0, MOVIL);
        p.poligono(&[(140.0, 280.0), (236.0, 206.0), (236.0, 354.0)], MOVIL);
    } else {
        let s = corto(tecla, idioma);
        centrado(p, r, &s, if s.chars().count() > 1 { 0.332 } else { 0.645 }, 0.68, MOVIL);
    }
}

/// Lo que va encima de la textura del movil, de 512x512: los botones van tumbados.
fn movil(p: &Pintor, k: &Teclas, idioma: usize, fondo: Color) {
    for (f, y) in [(ACCIONAR, 159.5), (TELEFONO, 436.5)] {
        let (w, h) = (72.0 / 512.0, 65.0 / 512.0);
        // Un cuarto de vuelta a la derecha y a su tamano.
        p.colocado([0.0, h, -w, 0.0, 261.0 + 36.0, y - 32.5], || boton_movil(p, k.0[f], idioma, fondo));
    }
}

fn pintar(r: &Rutas, k: &Teclas) -> Result<(), Frase> {
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
    let destino = perfil::texturas(r);
    std::fs::create_dir_all(&destino).map_err(|e| frase!(NoEscribe, destino.display(), e))?;
    let mal = |e: windows::core::Error| frase!(NoEscribe, destino.display(), e.message());
    let d = Dibujo::nuevo().map_err(mal)?;
    iconos(&d, &destino, k, juego_en(crate::idioma())).map_err(mal)?;
    // Sin el disco extraido aun no hay movil: lo hara `instalar` cuando lo haya.
    if !r.a(r.juego).join("files/data.arc").exists() { return Ok(()); }
    let idioma = juego_en(crate::idioma());
    telefono::poner(r, "teclado", |fondo| d.lienzo(512, 512, |p| movil(p, k, idioma, fondo)))
}

fn juego_en(idioma: usize) -> usize { IDIOMAS_JUEGO.iter().position(|x| x.0 == perfil::idioma_del_juego(idioma)).unwrap_or(0) }

fn iconos(d: &Dibujo, destino: &Path, k: &Teclas, idioma: usize) -> Win<()> {
    // En los menus las teclas son siempre las mismas: el raton o, desde que se tocan, las flechas.
    for (variante, accion, volver) in [("teclado", k.0[ACCIONAR], k.0[TELEFONO]), ("teclado-menu", "Click 0", "ESCAPE"), ("teclado-flechas", "RETURN", "ESCAPE")] {
        let im = d.lienzo(1024, 256, |p| p.colocado([4.0, 0.0, 0.0, 4.0, 0.0, 0.0], || botones(p, k, idioma, accion, volver)))?;
        d.guardar(&destino.join(format!("{BOTONES}@{variante}.png")), 1024, 256, &im)?;
    }
    for (i, (_, variante)) in IDIOMAS_JUEGO.iter().enumerate() {
        let im = d.lienzo(2048, 1024, |p| p.colocado([2048.0 / 570.0, 0.0, 0.0, 1024.0 / 290.0, 0.0, 0.0], || lamina(p, k, i)))?;
        d.guardar(&destino.join(format!("{LAMINA}@teclado{variante}.png")), 2048, 1024, &im)?;
    }
    for (i, nombre) in NADAR.iter().enumerate() {
        let im = d.lienzo(256, 256, |p| nadar(p, k.0[ADELANTE], idioma, i == 1))?;
        d.guardar(&destino.join(format!("{nombre}@teclado.png")), 256, 256, &im)?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// El motor y el launcher tienen que estar de acuerdo.
    #[test]
    fn mismas_que_el_motor() {
        let f = concat!(env!("CARGO_MANIFEST_DIR"), "/../lib/ModernGekko/vendor/dolphin/Source/Core/InputCommon/ControllerInterface/Unified/Unified.cpp");
        let s = std::fs::read_to_string(f).unwrap();
        let s = s.split("KEY_DEFAULTS = {{").nth(1).unwrap().split("}};").next().unwrap();
        let v: Vec<&str> = s.split('"').skip(1).step_by(2).collect();
        assert_eq!(v, FUNCIONES.iter().flat_map(|f| [f.0, f.1]).collect::<Vec<_>>());
    }

    #[test]
    fn las_teclas_existen_en_el_motor() {
        let f = concat!(env!("CARGO_MANIFEST_DIR"), "/../lib/ModernGekko/vendor/dolphin/Source/Core/InputCommon/ControllerInterface/DInput/NamedKeys.h");
        let s = std::fs::read_to_string(f).unwrap();
        for (n, _) in TECLAS { assert!(*n == "Shift" || s.contains(&format!("\"{n}\"")), "{n}"); }
    }

    #[test]
    fn cambiar() {
        let mut k = Teclas::default();
        assert_eq!(k.poner(ACCIONAR, "F"), None);
        assert_eq!(k.poner(LINTERNA, "F"), Some(ACCIONAR));
        assert_eq!((k.0[LINTERNA], k.0[ACCIONAR]), ("F", "Q"));
        assert_eq!(k.poner(LINTERNA, "F"), None);
        let mut v = k.0.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), FUNCIONES.len());
        assert_eq!(tecla_de(0x001D_0001), Some("LCONTROL"));
        assert_eq!(tecla_de(0x0148_0001), Some("UP"));
        assert_eq!(tecla_de(0x0048_0001), Some("NUMPAD8"));
        assert_eq!(tecla_de(0x0038_0001), None);
    }
}
