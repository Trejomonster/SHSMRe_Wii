//! Las paginas del launcher. Se pintan enteras cada vez que algo cambia y, al hacerlo, apuntan donde
//! queda cada boton: con esa lista se atienden despues el raton y el teclado.

use crate::{
    actualizar::{Nueva, VERSION},
    canal::Canal,
    dibujo::*,
    frase,
    juego::Informe,
    pantalla::{self, Tamano, FORMAS},
    perfil::{Ajustes, Barra},
    salidas::Eleccion,
    sistema::Equipo,
    teclado::{self, FUNCIONES},
    textos::{t, Frase, IDIOMAS, T},
};
use std::{cell::{Cell, RefCell}, path::PathBuf, time::Instant};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pagina { Inicio, Video, Audio, Controles, Extras, Configuracion, Construir, Avanzado }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Menu { Idioma, Monitor, Forma, Resolucion, Salida, SalidaMando }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Accion {
    Ir(Pagina), Lateral, Abrir(Menu), Idioma(usize), ConfigJuego,
    Monitor(usize), Forma(usize),
    /// Sin tamano, la que encaje en el monitor.
    Resolucion(Option<Tamano>),
    /// Por su sitio en la lista; sin el, la de Windows. La segunda, para lo del mando de Wii.
    Salida(Option<usize>),
    SalidaMando(Option<usize>),
    Barra(Barra),
    /// La casilla donde se escribe el numero de esa barra.
    Numero(Barra),
    Imagen, Preparar, DesdeCero, Cancelar, Jugar, JugarInicio,
    Completa(bool), Vsync(bool), Filtro(bool), Suavizado(bool), Barras(bool), OcultarRaton(bool), OcultarMando(bool), RatonCamara(bool), Luz(bool), Nieve(bool), Consola(bool), Intro(usize, bool), Guardar, Restablecer,
    /// Esperar a que se pulse la tecla nueva de esa funcion.
    Tecla(usize), TeclasDeFabrica,
    Atajo, VerJuego, VerPartidas, VerRegistro,
    /// Buscar si hay version nueva o, si ya se sabe que la hay, enseñarla.
    Actualizaciones, ActualizarAhora, ActualizarLuego, ActualizarCancelar,
    /// Zona que no hace nada, pero tapa lo que tiene debajo.
    Nada,
}

#[derive(Clone, Copy)]
pub struct Zona { pub r: Rect, pub a: Accion, pub activa: bool }

pub enum Linea { Texto(Frase), Salida(String) }

#[derive(Clone)]
pub struct Escrito { pub b: Barra, pub texto: String, pub empezado: bool }

/// En que punto esta la actualizacion del launcher.
#[derive(Default)]
pub struct Actualiza {
    pub puede: bool,
    pub buscando: bool,
    pub nueva: Option<Nueva>,
    /// Su ventana, delante de todo lo demas.
    pub abierta: bool,
    pub bajando: Option<Canal>,
    pub tanto: f32,
    /// Lo bajado. Sin ello, se esta instalando.
    pub detalle: Option<String>,
    pub scroll: f32,
    /// Hasta donde se puede bajar por las novedades.
    pub tope: Cell<f32>,
}

/// Todo lo que se ve depende de esto y de nada mas.
pub struct Estado {
    pub idioma: usize,
    pub pagina: Pagina,
    pub plegado: bool,
    pub menu: Option<Menu>,
    pub ajustes: Ajustes,
    pub sucio: bool,
    /// La funcion que espera su tecla nueva.
    pub escucha: Option<usize>,
    /// La casilla en la que se escribe y lo que lleva. Sin empezar, lo primero que se escriba lo sustituye.
    pub escribe: Option<Escrito>,
    pub origen: Option<PathBuf>,
    pub copia: Option<Informe>,
    pub mirando: bool,
    /// Copia extraida y comprobada, y juego compilado para este PC.
    pub extraido: bool,
    pub construido: bool,
    /// Lo construido es de una version anterior.
    pub novedad: bool,
    pub obra: Option<Canal>,
    pub etapa: usize,
    pub tanto: f32,
    pub terminadas: usize,
    pub que: Option<Frase>,
    pub detalle: String,
    pub registro: Vec<Linea>,
    pub jugando: bool,
    pub aviso: Option<(Frase, bool, Instant)>,
    pub equipo: Equipo,
    pub sobre: Option<Accion>,
    pub foco: Option<Accion>,
    pub scroll: f32,
    pub scroll_registro: f32, // desde el final
    pub act: Actualiza,
}
impl Estado {
    pub fn listo(&self) -> bool { self.extraido && self.construido }
    /// Hay juego, pero esta version trae otro mas nuevo.
    pub fn por_actualizar(&self) -> bool { self.extraido && self.novedad && self.copia_buena() }
    pub fn copia_buena(&self) -> bool { self.copia.as_ref().is_some_and(|c| c.bien) }
    pub fn ocupado(&self) -> bool { self.obra.is_some() || self.jugando || self.act.bajando.is_some() }
}

const HIELO: Color = c(0x6fd3ff, 1.0);
const HIELO_CLARO: Color = c(0xb6ebff, 1.0);
const VERDE: Color = c(0x42e395, 1.0);
const AMBAR: Color = c(0xf5b942, 1.0);
const ROJO: Color = c(0xff5c6c, 1.0);
const BLANCO: Color = c(0xffffff, 1.0);
const TEXTO: Color = c(0xeaf3fa, 1.0);
const SUAVE: Color = c(0x93a7ba, 1.0);
const TENUE: Color = c(0x667b90, 1.0);
const BORDE: Color = c(0x8ac4e8, 0.14);
const BORDE_FUERTE: Color = c(0x70ceff, 0.34);
const TARJETA: Color = c(0x101824, 0.78);
const fn con(x: Color, a: f32) -> Color { Color { a, ..x } }

const I_CASA: &str = "M3 10.5L12 3l9 7.5V21a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z";
const I_AJUSTES: &str = "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12z M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12z";
const I_LLAVE: &str = "M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z";
const I_MONITOR: &str = "M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M8 21L16 21 M12 17L12 21";
const I_ALTAVOZ: &str = "M11 5L6 9H2v6h4l5 4z M15.54 8.46a5 5 0 0 1 0 7.07 M19.07 4.93a10 10 0 0 1 0 14.14";
const I_RUEDA: &str = "M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12z M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.79 1 1.44 1.07H21a2 2 0 1 1 0 4h-.09c-.65.07-1.18.47-1.51 1z";
const I_MANDO: &str = "M6 11L10 11 M8 9L8 13 M15 12L15.01 12 M18 10L18.01 10 M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5z";
const I_MAS: &str = "M12 4L12 20 M4 12L20 12";
const I_GLOBO: &str = "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12z M2 12L22 12 M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z";
const I_IZQ: &str = "M15 18L9 12L15 6";
const I_DER: &str = "M9 18L15 12L9 6";
const I_ABAJO: &str = "M6 9L12 15L18 9";
const I_BIEN: &str = "M5 12.5L10 17.5L19 7";
const I_MAL: &str = "M7 7L17 17 M17 7L7 17";
const I_RECARGA: &str = "M21 2L21 8L15 8 M3 12a9 9 0 0 1 15-6.7L21 8 M3 22L3 16L9 16 M21 12a9 9 0 0 1-15 6.7L3 16";
const I_BAJAR: &str = "M12 3L12 15 M7 10L12 15L17 10 M4 20L20 20";
const I_JUGAR: &str = "M6 4L20 12L6 20z";
const GRIETA_A: &str = "M0 14 L24 22 L42 15 L63 29 L86 24 M24 22 L19 41 L36 53 L28 76 M42 15 L52 0 M63 29 L74 48 L96 58 M19 41 L0 49 M36 53 L56 62";
const GRIETA_B: &str = "M12 0 L24 22 L48 36 L68 38 M36 53 L47 76 M74 48 L66 76";
const GRIETA_C: &str = "M320 56 L292 48 L272 58 L248 42 L222 49 M292 48 L298 25 L278 14 L288 0 M272 58 L260 76 M248 42 L236 22 L214 13 M298 25 L320 18 M278 14 L258 8";
const GRIETA_D: &str = "M306 76 L292 48 L264 34 L244 31 M278 14 L268 0 M236 22 L246 0";
const GRIETA_E: &str = "M128 0 L138 14 L152 19 M194 76 L183 61 L168 57";

#[derive(Clone, Copy, PartialEq)]
enum Estilo { Normal, Principal, Peligro }

pub struct Ui<'a> {
    p: Pintor<'a>,
    e: &'a Estado,
    cristales: RefCell<Vec<(Rect, f32)>>, // donde se ve el fondo desenfocado, y el radio de sus esquinas
    logo: Option<&'a ID2D1Bitmap>,
    ancho: f32,
    alto: f32,
    midiendo: Cell<bool>,
    corte: Cell<Rect>,
    zonas: RefCell<Vec<Zona>>,
    ancla: Cell<Rect>, // donde se despliega el menu abierto
    pub contenido: Cell<f32>, // alto total de la pagina, para el desplazamiento
}

/// Lo que ocupa el menu lateral.
pub fn lateral(e: &Estado) -> f32 { if e.plegado { 66.0 } else { 232.0 } }
pub const PIE: f32 = 72.0;
/// Radio del boton de las barras.
pub const POMO: f32 = 8.0;

impl<'a> Ui<'a> {
    pub fn nueva(p: &Pintor<'a>, e: &'a Estado, logo: Option<&'a ID2D1Bitmap>, ancho: f32, alto: f32) -> Self {
        Ui { p: p.clone(), e, cristales: Default::default(), logo, ancho, alto, midiendo: Cell::new(false), corte: Cell::new(rect(0.0, 0.0, ancho, alto)), zonas: Default::default(), ancla: Default::default(), contenido: Cell::new(0.0) }
    }

    pub fn pintar(self) -> (Vec<Zona>, f32, Vec<(Rect, f32)>) {
        if self.e.pagina == Pagina::Inicio {
            self.inicio();
        } else {
            self.pagina();
            self.pie();
        }
        self.barra();
        self.idiomas();
        self.menu();
        self.actualizacion();
        self.aviso();
        (self.zonas.take(), self.contenido.get(), self.cristales.take())
    }

    // --- Piezas ---

    fn t(&self, k: T) -> &'static str { t(self.e.idioma, k) }
    fn ve(&self) -> bool { !self.midiendo.get() }
    fn sobre(&self, a: Accion) -> bool { self.e.sobre == Some(a) }

    fn zona(&self, r: Rect, a: Accion, activa: bool) {
        if self.midiendo.get() { return; }
        if let Some(v) = r.corte(self.corte.get()) {
            self.zonas.borrow_mut().push(Zona { r: v, a, activa });
            if activa && self.e.foco == Some(a) {
                self.p.borde(r.crecer(3.0), 11.0, 1.5, HIELO, false);
            }
        }
    }

    fn texto(&self, s: &str, x: f32, y: f32, w: f32, l: Letra) -> f32 {
        if self.ve() { self.p.texto(s, x, y, w, l) } else { self.p.d.mide(s, w, &l).1 }
    }
    fn ancho_de(&self, s: &str, l: &Letra) -> f32 { self.p.d.mide(s, 4000.0, l).0.ceil() }

    fn mide(&self, f: impl Fn() -> f32) -> f32 {
        let antes = self.midiendo.replace(true);
        let h = f();
        self.midiendo.set(antes);
        h
    }

    /// Deja ver el fondo desenfocado, que se mueve: esta capa solo lleva lo que va encima.
    fn desenfoque(&self, r: Rect, radio: f32) {
        self.p.hueco(r, radio);
        self.cristales.borrow_mut().push((r, radio));
    }

    fn cristal(&self, r: Rect, radio: f32, color: Color, borde: Color) {
        if self.ve() {
            self.desenfoque(r, radio);
            self.p.caja(r, radio, Relleno::Liso(color));
            self.p.borde(r, radio, 1.0, borde, false);
        }
    }

    /// Tarjeta tan alta como lo que lleva dentro.
    fn tarjeta(&self, x: f32, y: f32, w: f32, minimo: f32, f: impl Fn(f32, f32, f32) -> f32) -> f32 {
        let h = (self.mide(|| f(x + 21.0, y + 19.0, w - 42.0)) + 38.0).max(minimo);
        self.cristal(rect(x, y, w, h), 12.0, TARJETA, BORDE);
        if self.ve() { f(x + 21.0, y + 19.0, w - 42.0); }
        h
    }

    fn boton_ancho(&self, s: &str) -> f32 { self.ancho_de(s, &letra(12.5, 600, BLANCO)) + 30.0 }

    fn boton(&self, s: &str, r: Rect, a: Accion, estilo: Estilo, activo: bool) {
        if !self.ve() { return; }
        let encima = activo && self.sobre(a);
        let k = if activo { 1.0 } else { 0.45 };
        let f = |x: Color| con(x, x.a * k);
        match estilo {
            Estilo::Normal => {
                self.p.caja(r, 8.0, Relleno::Liso(f(if encima { c(0x22324a, 0.95) } else { c(0x182334, 0.85) })));
                self.p.borde(r, 8.0, 1.0, f(if encima { BORDE_FUERTE } else { BORDE }), false);
                self.p.rotulo(s, r, letra(12.5, 600, f(BLANCO)).lado(Lado::Centro));
            }
            Estilo::Principal => {
                if encima { self.p.halo(r, 8.0, 22.0, con(HIELO, 0.28)); }
                let (d, h) = if encima { (0x54d9ff, 0x2896db) } else { (0x4cc5f7, 0x2488c7) };
                self.p.caja(r, 8.0, Relleno::Lineal(135.0, &[(0.0, f(c(d, 1.0))), (1.0, f(c(h, 1.0)))]));
                self.p.borde(r, 8.0, 1.0, f(con(HIELO_CLARO, 0.5)), false);
                let l = if r.h > 40.0 { letra(14.0, 800, f(c(0x04101a, 1.0))).espacio(0.8) } else { letra(12.5, 800, f(c(0x04101a, 1.0))) };
                self.p.rotulo(s, r, l.lado(Lado::Centro));
            }
            Estilo::Peligro => {
                self.p.caja(r, 8.0, Relleno::Liso(f(con(ROJO, if encima { 0.26 } else { 0.16 }))));
                self.p.borde(r, 8.0, 1.0, f(con(ROJO, 0.4)), false);
                self.p.rotulo(s, r, letra(12.5, 600, f(c(0xff98a3, 1.0))).lado(Lado::Centro));
            }
        }
        self.zona(r, a, activo);
    }

    /// Botones uno detras de otro; si no caben, siguen en otra linea. Devuelve el alto.
    fn botones(&self, x: f32, y: f32, w: f32, derecha: bool, lista: &[(T, Accion, Estilo, bool)]) -> f32 {
        let mut filas: Vec<Vec<(usize, f32)>> = vec![vec![]];
        let mut usado = 0.0;
        for (i, b) in lista.iter().enumerate() {
            let n = self.boton_ancho(self.t(b.0));
            if usado > 0.0 && usado + n > w {
                filas.push(vec![]);
                usado = 0.0;
            }
            filas.last_mut().unwrap().push((i, n));
            usado += n + 9.0;
        }
        for (k, fila) in filas.iter().enumerate() {
            let total: f32 = fila.iter().map(|b| b.1 + 9.0).sum::<f32>() - 9.0;
            let mut bx = if derecha { x + w - total } else { x };
            for &(i, n) in fila {
                let b = &lista[i];
                self.boton(self.t(b.0), rect(bx, y + k as f32 * 43.0, n, 34.0), b.1, b.2, b.3);
                bx += n + 9.0;
            }
        }
        filas.len() as f32 * 43.0 - 9.0
    }

    /// Interruptor de dos posiciones. Devuelve su ancho; se alinea a la derecha.
    fn doble(&self, der: f32, cy: f32, a: (&str, Accion), b: (&str, Accion), segunda: bool) -> f32 {
        let l = letra(12.0, 600, SUAVE);
        let (wa, wb) = (self.ancho_de(a.0, &l) + 24.0, self.ancho_de(b.0, &l) + 24.0);
        let w = wa + wb + 11.0;
        if self.ve() {
            let r = rect(der - w, cy - 17.0, w, 34.0);
            self.p.caja(r, 8.0, Relleno::Liso(c(0x070b11, 0.78)));
            self.p.borde(r, 8.0, 1.0, BORDE, false);
            for (s, acc, x, n, activo) in [(a.0, a.1, r.x + 4.0, wa, !segunda), (b.0, b.1, r.x + 7.0 + wa, wb, segunda)] {
                let q = rect(x, r.y + 4.0, n, 26.0);
                if activo { self.p.caja(q, 6.0, Relleno::Liso(HIELO)); }
                let color = if activo { c(0x06101a, 1.0) } else if self.sobre(acc) { TEXTO } else { SUAVE };
                self.p.rotulo(s, q, Letra { color, ..l }.lado(Lado::Centro));
                self.zona(q, acc, true);
            }
        }
        w
    }

    /// Fila con nombre, ayuda y, a la derecha, el control que pinte `control(derecha, centro)`.
    fn ajuste(&self, x: f32, y: f32, w: f32, nombre: &str, ayuda: &str, ultima: bool, ancho_control: f32, control: impl Fn(f32, f32) -> f32) -> f32 {
        let l = letra(13.0, 600, c(0xf1f7fc, 1.0)).lineas();
        let wt = w - ancho_control - 16.0;
        // Si el nombre no cabe al lado sin partir una palabra, el control baja a su propia linea.
        let debajo = wt < 90.0 || nombre.split_whitespace().any(|p| self.ancho_de(p, &l) > wt);
        let wt = if debajo { w } else { wt };
        let alto = |y: f32| {
            let mut h = self.texto(nombre, x, y, wt, l);
            if !ayuda.is_empty() {
                h += 2.0 + self.texto(ayuda, x, y + h + 2.0, wt, letra(11.5, 400, SUAVE).lineas());
            }
            h
        };
        let ht = self.mide(|| alto(y));
        let hc = self.mide(|| control(x + w, y)).max(34.0);
        let (h, yt, yc) = if debajo { (ht + 8.0 + hc + 22.0, 11.0, 11.0 + ht + 8.0 + hc / 2.0) } else {
            let h = ht.max(hc) + 22.0;
            (h, (h - ht) / 2.0, h / 2.0)
        };
        alto(y + yt);
        if self.ve() {
            control(x + w, y + yc);
            if !ultima { self.p.linea(x, y + h - 0.5, x + w, y + h - 0.5, 1.0, c(0x8ac4e8, 0.08)); }
        }
        h
    }

    fn desplegable(&self, r: Rect, s: &str, m: Menu) {
        if !self.ve() { return; }
        let activo = self.e.menu == Some(m) || self.sobre(Accion::Abrir(m));
        self.p.caja(r, 7.0, Relleno::Liso(c(0x080d15, 0.9)));
        self.p.borde(r, 7.0, 1.0, if activo { HIELO } else { BORDE }, false);
        self.p.rotulo(s, rect(r.x + 12.0, r.y, r.w - 36.0, r.h), letra(12.5, 400, BLANCO));
        self.p.icono(I_ABAJO, r.x + r.w - 21.0, r.y + r.h / 2.0 - 6.5, 13.0, 3.0, BLANCO);
        self.zona(r, Accion::Abrir(m), true);
        if self.e.menu == Some(m) { self.ancla.set(r); }
    }

    // --- Marco ---

    fn barra(&self) {
        let e = self.e;
        let w = lateral(e);
        self.p.recortado(rect(0.0, 0.0, w, self.alto), || {
            self.desenfoque(rect(0.0, 0.0, w, self.alto), 0.0);
            self.p.caja(rect(0.0, 0.0, w, self.alto), 0.0, Relleno::Liso(c(0x080c13, 0.84)));
        });
        self.p.linea(w - 0.5, 0.0, w - 0.5, self.alto, 1.0, BORDE);
        self.zona(rect(0.0, 0.0, w, self.alto), Accion::Nada, false);

        let (tx, raya) = if e.plegado { ((w - 1.0 - 30.0) / 2.0, 72.0) } else { (w - 49.0, 92.0) };
        if !e.plegado {
            self.p.texto("PC RECOMP · VULKAN", 20.0, 22.0, 190.0, letra(9.5, 700, HIELO).espacio(2.0));
            self.p.texto("Shattered Memories", 20.0, 38.0, 165.0, letra(16.0, 700, BLANCO).espacio(0.2));
            self.p.texto(self.t(T::MarcaSub), 20.0, 61.0, 165.0, letra(11.0, 400, SUAVE));
        }
        let b = rect(tx, 22.0, 30.0, 30.0);
        let s = self.sobre(Accion::Lateral);
        self.p.caja(b, 8.0, Relleno::Liso(if s { con(HIELO, 0.14) } else { c(0x141f2e, 0.72) }));
        self.p.borde(b, 8.0, 1.0, if s { BORDE_FUERTE } else { BORDE }, false);
        self.p.icono(if e.plegado { I_DER } else { I_IZQ }, b.x + 7.0, b.y + 7.0, 16.0, 2.0, if s { BLANCO } else { SUAVE });
        self.zona(b, Accion::Lateral, true);
        self.p.linea(12.0, raya + 0.5, w - 13.0, raya + 0.5, 1.0, BORDE);

        let mut y = raya + 14.0;
        for (pag, icono, nombre) in [(Pagina::Inicio, I_CASA, T::NavInicio), (Pagina::Video, I_MONITOR, T::NavVideo), (Pagina::Audio, I_ALTAVOZ, T::NavAudio), (Pagina::Controles, I_MANDO, T::NavControles), (Pagina::Extras, I_MAS, T::NavExtras), (Pagina::Configuracion, I_AJUSTES, T::NavConfig), (Pagina::Construir, I_LLAVE, T::NavConstruir), (Pagina::Avanzado, I_RUEDA, T::NavAvanzado)] {
            let r = rect(12.0, y, w - 25.0, 40.0);
            let (activa, s) = (e.pagina == pag, self.sobre(Accion::Ir(pag)));
            if activa {
                self.p.halo(r, 9.0, 18.0, con(HIELO, 0.10));
                self.p.caja(r, 9.0, Relleno::Lineal(90.0, &[(0.0, con(HIELO, 0.18)), (1.0, con(HIELO, 0.05))]));
                self.p.borde(r, 9.0, 1.0, BORDE_FUERTE, false);
            } else if s {
                self.p.caja(r, 9.0, Relleno::Liso(con(HIELO, 0.08)));
            }
            let ix = if e.plegado { r.x + (r.w - 17.0) / 2.0 } else { r.x + 13.0 };
            let color = if activa { BLANCO } else if s { TEXTO } else { SUAVE };
            self.p.icono(icono, ix, y + 11.5, 17.0, 2.0, if activa { HIELO } else { con(color, 0.86) });
            if !e.plegado { self.p.rotulo(self.t(nombre), rect(r.x + 41.0, y, r.w - 50.0, 40.0), letra(13.5, 500, color)); }
            self.zona(r, Accion::Ir(pag), true);
            y += 45.0;
        }
        if !e.plegado {
            let y = self.alto - if e.act.puede { 102.5 } else { 60.5 };
            self.p.linea(12.0, y, w - 13.0, y, 1.0, BORDE);
            self.p.texto(self.t(T::PieCopia), 20.0, y + 12.0, 200.0, letra(11.0, 600, SUAVE));
            self.p.texto("R5WEA4 (Wii USA)", 20.0, y + 28.0, 200.0, letra(11.0, 400, TENUE));
        }
        if e.act.puede { self.boton_actualizar(rect(12.0, self.alto - 46.0, w - 25.0, 34.0)); }
    }

    /// Busca versiones nuevas; cuando la hay, lo dice y abre su ventana. Con el menu plegado, solo el icono.
    fn boton_actualizar(&self, r: Rect) {
        let act = &self.e.act;
        let activo = !act.buscando && !self.e.ocupado();
        let s = activo && self.sobre(Accion::Actualizaciones);
        let hay = act.nueva.is_some();
        let k = if activo { 1.0 } else { 0.55 };
        self.p.caja(r, 8.0, Relleno::Liso(if hay { con(HIELO, if s { 0.30 } else { 0.18 }) } else if s { con(HIELO, 0.14) } else { c(0x141f2e, 0.72) }));
        self.p.borde(r, 8.0, 1.0, if hay { con(HIELO, 0.7) } else if s { BORDE_FUERTE } else { BORDE }, false);
        let color = if hay || s { BLANCO } else { SUAVE };
        let icono = if hay { I_BAJAR } else { I_RECARGA };
        let y = r.y + (r.h - 14.0) / 2.0;
        if self.e.plegado {
            self.p.icono(icono, r.x + (r.w - 14.0) / 2.0, y, 14.0, 2.0, con(if hay { HIELO } else { color }, k));
        } else {
            let texto = match &act.nueva {
                _ if act.buscando => self.t(T::ActBuscando).to_string(),
                Some(n) => frase!(ActHay, n.nombre()).texto(self.e.idioma),
                None => self.t(T::ActBuscar).to_string(),
            };
            let l = letra(12.0, 600, con(color, k));
            let n = self.ancho_de(&texto, &l).min(r.w - 38.0);
            let x = r.x + (r.w - n - 23.0) / 2.0;
            self.p.icono(icono, x, y, 14.0, 2.0, con(if hay { HIELO } else { color }, k));
            self.p.rotulo(&texto, rect(x + 23.0, r.y, n + 4.0, r.h), l);
        }
        self.zona(r, Accion::Actualizaciones, activo);
    }

    /// La ventana de la version nueva: que trae y el boton de instalarla.
    fn actualizacion(&self) {
        let act = &self.e.act;
        let Some(n) = act.nueva.as_ref().filter(|_| act.abierta) else { return };
        let i = self.e.idioma;
        // Mientras esta abierta, lo de detras no se puede pulsar.
        self.zonas.borrow_mut().clear();
        let todo = rect(0.0, 0.0, self.ancho, self.alto);
        self.p.caja(todo, 0.0, Relleno::Liso(c(0x04070c, 0.72)));
        self.zona(todo, Accion::Nada, false);

        let w = 580f32.min(self.ancho - 48.0);
        let (x, dentro) = ((self.ancho - w) / 2.0, w - 56.0);
        let lt = letra(20.0, 700, BLANCO).lineas();
        let ls = letra(12.5, 400, SUAVE).lineas();
        let titulo = self.t(T::ActTitulo);
        let sub = frase!(ActSub, VERSION, n.nombre(), n.bytes.div_ceil(1_000_000)).texto(i);
        let mide = |s: &str, l: &Letra| self.p.d.mide(s, dentro, l).1;
        let (ht, hs) = (mide(titulo, &lt), mide(&sub, &ls));
        let (nota, ln) = match &self.e.aviso {
            Some((f, bien, _)) => (f.texto(i), letra(12.5, 600, if *bien { VERDE } else { c(0xff98a3, 1.0) }).lineas()),
            None => (self.t(T::ActConserva).to_string(), ls),
        };
        let hc = mide(self.t(T::ActConserva), &ls).max(38.0).max(mide(&nota, &ln));

        let novedades = |y0: f32| {
            let mut y = y0;
            for v in &n.versiones {
                y += self.texto(&frase!(ActNovedades, &v.nombre).texto(i), x + 44.0, y, dentro - 32.0, letra(13.0, 700, HIELO_CLARO).lineas()) + 8.0;
                let sin = [self.t(T::ActSinNotas).to_string()];
                for s in if v.cambios.is_empty() { &sin[..] } else { &v.cambios[..] } {
                    if self.ve() { self.p.circulo(x + 49.0, y + 9.5, 2.2, HIELO); }
                    y += self.texto(s, x + 62.0, y, dentro - 50.0, letra(12.5, 400, TEXTO).lineas()) + 7.0;
                }
                y += 9.0;
            }
            y - y0 - 16.0
        };
        let largo = self.mide(|| novedades(0.0));
        let fijo = 26.0 + ht + 6.0 + hs + 18.0 + 18.0 + hc + 18.0 + 38.0 + 24.0;
        let hn = (largo + 30.0).min(self.alto - 48.0 - fijo).max(70.0);
        let h = fijo + hn;
        let r = rect(x, (self.alto - h) / 2.0, w, h);
        self.p.halo(r, 14.0, 34.0, c(0, 0.7));
        self.p.caja(r, 14.0, Relleno::Liso(c(0x0c1420, 1.0)));
        self.p.borde(r, 14.0, 1.0, BORDE_FUERTE, false);
        self.p.texto(titulo, x + 28.0, r.y + 26.0, dentro, lt);
        self.p.texto(&sub, x + 28.0, r.y + 26.0 + ht + 6.0, dentro, ls);

        let q = rect(x + 28.0, r.y + 26.0 + ht + 6.0 + hs + 18.0, dentro, hn);
        self.p.caja(q, 9.0, Relleno::Liso(c(0x070b11, 0.9)));
        self.p.borde(q, 9.0, 1.0, BORDE, false);
        let tope = (largo + 30.0 - hn).max(0.0);
        act.tope.set(tope);
        let baja = act.scroll.clamp(0.0, tope);
        self.p.recortado(rect(q.x, q.y + 1.0, q.w, q.h - 2.0), || { novedades(q.y + 15.0 - baja); });
        if tope > 0.5 {
            let alto = (hn - 12.0) * hn / (largo + 30.0);
            self.p.caja(rect(q.x + q.w - 9.0, q.y + 6.0 + (hn - 12.0 - alto) * baja / tope, 4.0, alto), 2.0, Relleno::Liso(con(HIELO, 0.4)));
        }

        let y = q.y + q.h + 18.0;
        let by = r.y + r.h - 24.0 - 38.0;
        if act.bajando.is_some() {
            let que = self.t(if act.detalle.is_some() { T::ActBajando } else { T::ActInstalando });
            self.p.rotulo(que, rect(x + 28.0, y, dentro - 130.0, 20.0), letra(12.5, 600, TEXTO));
            if let Some(d) = &act.detalle { self.p.rotulo(d, rect(x + 28.0 + dentro - 130.0, y, 130.0, 20.0), letra(12.0, 400, SUAVE).lado(Lado::Derecha)); }
            let b = rect(x + 28.0, y + 28.0, dentro, 8.0);
            self.p.caja(b, 4.0, Relleno::Liso(c(0x1a2636, 1.0)));
            let lleno = b.w * act.tanto / 100.0;
            if lleno >= 1.0 { self.p.caja(rect(b.x, b.y, lleno.max(8.0), b.h), 4.0, Relleno::Lineal(90.0, &[(0.0, c(0x2896db, 1.0)), (1.0, HIELO)])); }
            let a = self.boton_ancho(self.t(T::Cancelar));
            self.boton(self.t(T::Cancelar), rect(x + 28.0 + dentro - a, by, a, 38.0), Accion::ActualizarCancelar, Estilo::Normal, act.detalle.is_some());
        } else {
            self.p.texto(&nota, x + 28.0, y, dentro, ln);
            let a = self.boton_ancho(self.t(T::ActAhora)) + 14.0;
            let l = self.boton_ancho(self.t(T::ActLuego));
            let der = x + 28.0 + dentro;
            self.boton(self.t(T::ActLuego), rect(der - a - 10.0 - l, by, l, 38.0), Accion::ActualizarLuego, Estilo::Normal, true);
            self.boton(self.t(T::ActAhora), rect(der - a, by, a, 38.0), Accion::ActualizarAhora, Estilo::Principal, !self.e.ocupado());
        }
    }

    fn idiomas(&self) {
        let r = rect(self.ancho - 24.0 - 141.0, 16.0, 141.0, 34.0);
        let s = self.sobre(Accion::Abrir(Menu::Idioma)) || self.e.menu == Some(Menu::Idioma);
        self.cristal(r, 9.0, if s { c(0x0e1826, 0.88) } else { c(0x090f18, 0.74) }, if s { BORDE_FUERTE } else { c(0x8ac4e8, 0.24) });
        self.p.icono(I_GLOBO, r.x + 12.0, r.y + 9.5, 15.0, 2.0, HIELO);
        self.p.rotulo(IDIOMAS[self.e.idioma].1, rect(r.x + 38.0, r.y, 76.0, r.h), letra(12.0, 600, c(0xeaf5ff, 1.0)));
        self.p.icono(I_ABAJO, r.x + r.w - 26.0, r.y + 11.0, 13.0, 3.0, c(0xeaf5ff, 1.0));
        self.zona(r, Accion::Abrir(Menu::Idioma), true);
        if self.e.menu == Some(Menu::Idioma) { self.ancla.set(r); }
    }

    fn menu(&self) {
        let Some(m) = self.e.menu else { return };
        let opciones: Vec<(String, Accion, bool)> = match m {
            Menu::Idioma => IDIOMAS.iter().enumerate().map(|(i, x)| (x.1.to_string(), Accion::Idioma(i), i == self.e.idioma)).collect(),
            Menu::Monitor => { let l = &self.e.equipo.monitores; let ya = pantalla::elegido(l, &self.e.ajustes.monitor); l.iter().enumerate().map(|(i, m)| (self.monitor(i), Accion::Monitor(i), std::ptr::eq(m, ya))).collect() }
            Menu::Forma => (0..FORMAS.len()).map(|i| (self.forma(i), Accion::Forma(i), i == self.e.ajustes.forma)).collect(),
            Menu::Resolucion => {
                let a = &self.e.ajustes;
                let auto = pantalla::auto(a.forma, self.suyo());
                pantalla::resoluciones(a.forma, self.suyo()).into_iter().map(|t| Some(t).filter(|t| *t != auto)).map(|t| (self.resolucion(t), Accion::Resolucion(t), t == a.resolucion)).collect()
            }
            Menu::Salida | Menu::SalidaMando => {
                let (l, a) = (&self.e.equipo.salidas, &self.e.ajustes);
                let (suya, elegir): (_, fn(Option<usize>) -> Accion) = if m == Menu::Salida { (&a.salida, Accion::Salida) } else { (&a.salida_mando, Accion::SalidaMando) };
                let ya = suya.en(l);
                std::iter::once((self.t(T::SalidaWindows).to_string(), elegir(None), suya.id.is_empty()))
                    .chain(l.iter().enumerate().map(|(i, s)| (s.nombre.clone(), elegir(Some(i)), ya == Some(i)))).collect()
            }
        };
        let a = self.ancla.get();
        if a.w == 0.0 { return; }
        let h = opciones.len() as f32 * 28.0 + 10.0;
        // Hacia abajo, hacia arriba si no cabe o, si tampoco, donde quepa.
        let y = if a.y + a.h + 4.0 + h <= self.alto { a.y + a.h + 4.0 } else if a.y - 4.0 - h >= 0.0 { a.y - 4.0 - h } else { self.alto - h - 4.0 };
        let r = rect(a.x, y, a.w, h);
        // Pulsar fuera lo cierra: mientras esta abierto no hay nada mas que pulsar.
        self.zonas.borrow_mut().clear();
        self.p.halo(r, 9.0, 22.0, c(0, 0.6));
        self.p.caja(r, 9.0, Relleno::Liso(c(0x0c1420, 1.0)));
        self.p.borde(r, 9.0, 1.0, BORDE_FUERTE, false);
        self.zona(r, Accion::Nada, false);
        for (i, (s, acc, elegida)) in opciones.iter().enumerate() {
            let q = rect(r.x + 5.0, r.y + 5.0 + i as f32 * 28.0, r.w - 10.0, 28.0);
            if self.sobre(*acc) || self.e.foco == Some(*acc) { self.p.caja(q, 6.0, Relleno::Liso(con(HIELO, 0.16))); }
            self.p.rotulo(s, rect(q.x + 9.0, q.y, q.w - 12.0, q.h), letra(12.0, if *elegida { 700 } else { 500 }, if *elegida { HIELO } else { TEXTO }));
            self.zonas.borrow_mut().push(Zona { r: q, a: *acc, activa: true });
        }
    }

    fn aviso(&self) {
        // La ventana de actualizar lo enseña dentro.
        let Some((f, bien, _)) = self.e.aviso.as_ref().filter(|_| !self.e.act.abierta) else { return };
        let s = f.texto(self.e.idioma);
        let l = letra(12.5, 600, BLANCO).lineas();
        let (w, h) = self.p.d.mide(&s, 460.0, &l);
        let abajo = if self.e.pagina == Pagina::Inicio { 192.0 } else { 88.0 };
        let r = rect(self.ancho - 26.0 - w.ceil() - 34.0, self.alto - abajo - h - 22.0, w.ceil() + 34.0, h + 22.0);
        self.p.halo(r, 9.0, 24.0, c(0, 0.45));
        self.p.caja(r, 9.0, Relleno::Liso(c(0x0c131e, 0.96)));
        self.p.borde(r, 9.0, 1.0, con(if *bien { VERDE } else { ROJO }, 0.55), false);
        self.p.texto(&s, r.x + 17.0, r.y + 11.0, w.ceil() + 2.0, l);
    }

    fn pie(&self) {
        let e = self.e;
        let x = lateral(e);
        let r = rect(x, self.alto - PIE, self.ancho - x, PIE);
        self.desenfoque(r, 0.0);
        self.p.caja(r, 0.0, Relleno::Liso(c(0x080c13, 0.90)));
        self.p.linea(r.x, r.y + 0.5, r.x + r.w, r.y + 0.5, 1.0, BORDE);
        self.zona(r, Accion::Nada, false);
        let s = if e.jugando { self.t(T::EstadoJugando) } else if e.obra.is_some() { self.t(T::Procesando) } else { self.t(T::EstadoListo) };
        let l = letra(12.5, 400, SUAVE);
        self.p.rotulo(s, rect(r.x + 32.0, r.y, 220.0, r.h), l);
        if e.sucio {
            let s = self.t(T::SinGuardar);
            let lb = letra(11.5, 700, AMBAR);
            let q = rect(r.x + 44.0 + self.ancho_de(self.t(T::EstadoListo), &l).max(30.0), r.y + 24.0, self.ancho_de(s, &lb) + 22.0, 25.0);
            self.p.caja(q, 12.5, Relleno::Liso(con(AMBAR, 0.14)));
            self.p.borde(q, 12.5, 1.0, con(AMBAR, 0.4), false);
            self.p.rotulo(s, q, lb.lado(Lado::Centro));
        }
        let (texto, activo) = self.jugar();
        let w = self.ancho_de(texto, &letra(14.0, 800, BLANCO).espacio(0.8)) + 58.0;
        let b = rect(self.ancho - 32.0 - w, r.y + 14.5, w, 43.0);
        self.boton(texto, b, Accion::Jugar, Estilo::Principal, activo);
        let g = self.boton_ancho(self.t(T::Guardar));
        self.boton(self.t(T::Guardar), rect(b.x - 12.0 - g, r.y + 19.0, g, 34.0), Accion::Guardar, Estilo::Normal, true);
    }

    /// Texto del boton de jugar y si se puede pulsar.
    fn jugar(&self) -> (&'static str, bool) {
        let e = self.e;
        if e.jugando { (self.t(T::Jugando), false) }
        else if e.obra.is_some() { (self.t(T::Procesando), false) }
        else if e.listo() { (self.t(T::Jugar), true) }
        else if e.copia_buena() { (self.t(if e.novedad { T::ActualizarJugar } else { T::PrepararJugar }), true) }
        else { (self.t(T::Jugar), false) }
    }

    // --- Inicio ---

    /// Sitio del boton grande de jugar. Se pinta aparte porque respira.
    fn sitio_jugar(ancho: f32, alto: f32) -> Rect { rect(ancho - 48.0 - 320.0, alto - 46.0 - 76.0, 320.0, 76.0) }

    fn inicio(&self) {
        let e = self.e;
        let x = lateral(e) + 48.0;
        if let Some(logo) = self.logo {
            let w = 460f32.min((self.ancho - x - 48.0) * 0.52);
            self.p.mapa(logo, rect(x, self.alto - 46.0 - w * 0.3, w, w * 0.3), None, 1.0);
        }
        let j = Self::sitio_jugar(self.ancho, self.alto);
        self.zona(j, Accion::JugarInicio, (e.listo() || e.por_actualizar()) && !e.ocupado());

        let b = rect(j.x, j.y - 12.0 - 44.0, 320.0, 44.0);
        let s = self.sobre(Accion::ConfigJuego);
        self.cristal(b, 10.0, if s { c(0x142132, 0.88) } else { c(0x0b121c, 0.72) }, if s { HIELO } else { c(0x8ac4e8, 0.28) });
        let color = if s { BLANCO } else { HIELO_CLARO };
        self.p.icono(I_AJUSTES, b.x + 19.0, b.y + 14.0, 16.0, 2.0, con(color, 0.9));
        self.p.rotulo(self.t(T::ConfigJuego), rect(b.x + 45.0, b.y, 230.0, b.h), letra(13.0, 600, color).espacio(0.4));
        let punto = if e.listo() { VERDE } else if e.copia_buena() { AMBAR } else { ROJO };
        for i in 0..4 { self.p.circulo(b.x + 297.5, b.y + 22.0, 3.5 + i as f32 * 1.6, con(punto, 0.12)); }
        self.p.circulo(b.x + 297.5, b.y + 22.0, 3.5, punto);
        self.zona(b, Accion::ConfigJuego, true);
    }

    /// El boton de JUGAR con su hielo. `seg` es el tiempo, para el brillo lento.
    pub fn boton_inicio(p: &Pintor, e: &Estado, ancho: f32, alto: f32, seg: f32) {
        let r = Self::sitio_jugar(ancho, alto);
        let (texto, listo) = if e.jugando { (T::Jugando, false) } else if e.obra.is_some() { (T::Procesando, false) } else if e.por_actualizar() { (T::ActualizarJugar, true) } else { (T::Jugar, e.listo()) };
        let s = t(e.idioma, texto);
        // Los textos largos se encogen hasta caber en una linea.
        let (l, w) = [20.0, 17.0, 15.0, 13.0].map(|n| letra(n, 900, c(0xb4c2d0, 0.42)).espacio(n * 0.12)).into_iter()
            .map(|l| (l, p.d.mide(s, 4000.0, &l).0)).find(|x| x.1 <= 250.0 || x.0.tamano <= 13.0).unwrap();
        let x = r.x + (r.w - w - 32.0) / 2.0;
        let rotulo = |l: Letra, dy: f32, icono: Color| {
            p.trazo(I_JUGAR, x, r.y + 28.0 + dy, 20.0 / 24.0, 20.0 / 24.0, None, icono);
            p.rotulo(s, rect(x + 32.0, r.y + dy, w + 8.0, r.h), l);
        };
        if !listo {
            p.caja(r, 12.0, Relleno::Liso(c(0x1c242e, 0.74)));
            p.borde(r, 12.0, 1.0, c(0xa5b4c3, 0.18), false);
            return rotulo(l, 0.0, l.color);
        }
        let encima = e.sobre == Some(Accion::JugarInicio);
        let onda = 0.5 - 0.5 * (seg / 4.2 * std::f32::consts::TAU).cos();
        p.halo(r, 12.0, 30.0, c(0x020a14, 0.8));
        p.halo(r, 12.0, if encima { 28.0 } else { 14.0 + 12.0 * onda }, if encima { c(0x37a2e1, 0.6) } else { c(0x60c6f8, 0.22 + 0.2 * onda) });
        p.caja(r, 12.0, Relleno::Lineal(155.0, &if encima { [(0.0, c(0x0e2c48, 1.0)), (0.45, c(0x091d32, 1.0)), (0.82, c(0x11385a, 1.0)), (1.0, c(0x071728, 1.0))] } else { [(0.0, c(0x0b2238, 1.0)), (0.45, c(0x071728, 1.0)), (0.82, c(0x0c2a44, 1.0)), (1.0, c(0x061321, 1.0))] }));
        let k = if encima { 0.30 } else { 0.23 };
        p.caja(r, 12.0, Relleno::Radial(0.16, 0.18, 1.19, 1.16, &[(0.0, c(0x56b2e6, k)), (0.48, c(0x56b2e6, 0.0))]));
        p.caja(r, 12.0, Relleno::Radial(0.86, 0.84, 1.22, 1.19, &[(0.0, c(0x388cc6, k)), (0.52, c(0x388cc6, 0.0))]));
        let g = if encima { 1.0 } else { 0.58 + 0.30 * onda };
        p.recortado(r.crecer(-1.0), || {
            for (d, grosor, color) in [(GRIETA_A, 1.15, c(0xaae8ff, 0.68)), (GRIETA_B, 0.8, c(0x78cef8, 0.38)), (GRIETA_C, 1.15, c(0xaae8ff, 0.68)), (GRIETA_D, 0.8, c(0x78cef8, 0.38)), (GRIETA_E, 0.85, c(0x9be0ff, 0.34))] {
                p.trazo(d, r.x, r.y, 1.0, 1.0, Some(grosor + 2.6), con(color, color.a * g * 0.16));
                p.trazo(d, r.x, r.y, 1.0, 1.0, Some(grosor), con(color, color.a * g));
            }
            // Un reflejo que cruza de vez en cuando.
            let f = (seg % 5.6) / 5.6;
            if f > 0.6 {
                let f = (f - 0.6) / 0.4;
                let cx = r.x - 90.0 + (r.w + 180.0) * (1.0 - (1.0 - f).powi(2));
                p.caja(rect(cx - 70.0, r.y - 40.0, 140.0, 156.0), 0.0, Relleno::Lineal(118.0, &[(0.30, c(0xb4ecff, 0.0)), (0.5, c(0xb4ecff, 0.22)), (0.70, c(0xb4ecff, 0.0))]));
            }
        });
        p.borde(r, 12.0, 1.5, if encima { c(0xa5e2ff, 0.86) } else { c(0x76c6f0, 0.52) }, false);
        let claro = if encima { c(0xf0faff, 1.0) } else { c(0xd9f2ff, 1.0) };
        rotulo(Letra { color: c(0, 0.75), ..l }, 2.0, c(0, 0.6));
        for d in [1.2f32, 2.4] {
            for (dx, dy) in [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)] {
                p.rotulo(s, rect(x + 32.0 + dx, r.y + dy, w + 8.0, r.h), Letra { color: c(0x64cdff, if encima { 0.16 } else { 0.10 }), ..l });
            }
        }
        rotulo(Letra { color: claro, ..l }, 0.0, claro);
    }

    // --- Paginas interiores ---

    fn pagina(&self) {
        let x0 = lateral(self.e);
        let hueco = rect(x0, 0.0, self.ancho - x0, self.alto - PIE);
        let (x, w) = (x0 + 32.0, self.ancho - x0 - 64.0);
        self.corte.set(hueco);
        self.p.recortado(hueco, || {
            let y = 46.0 - self.e.scroll;
            let fin = match self.e.pagina {
                Pagina::Configuracion => self.configuracion(x, y, w),
                Pagina::Construir => self.construir(x, y, w),
                Pagina::Video => self.video(x, y, w),
                Pagina::Audio => self.audio(x, y, w),
                Pagina::Controles => self.controles(x, y, w),
                Pagina::Extras => self.extras(x, y, w),
                _ => self.avanzado(x, y, w),
            };
            let total = fin + self.e.scroll + 24.0;
            self.contenido.set(total);
            if total > hueco.h + 1.0 {
                let h = hueco.h * hueco.h / total;
                let ry = (hueco.h - h) * self.e.scroll / (total - hueco.h);
                self.p.caja(rect(self.ancho - 7.0, ry, 7.0, h), 3.5, Relleno::Liso(c(0x8ac4e8, 0.22)));
            }
        });
        self.corte.set(rect(0.0, 0.0, self.ancho, self.alto));
    }

    fn titulo(&self, x: f32, y: f32, w: f32, sobre: T, titulo: T, texto: Option<T>) -> f32 {
        let mut h = self.texto(&self.t(sobre).to_uppercase(), x, y, w, letra(11.0, 700, HIELO).espacio(1.6)) + 6.0;
        for (d, a) in [(2.0, 0.35), (4.0, 0.15)] { self.texto(self.t(titulo), x, y + h + d, w, letra(28.0, 800, c(0, a)).espacio(0.4)); }
        h += self.texto(self.t(titulo), x, y + h, w, letra(28.0, 800, BLANCO).espacio(0.4));
        if let Some(d) = texto { h += 5.0 + self.texto(self.t(d), x, y + h + 5.0, w.min(640.0), letra(13.0, 400, SUAVE).lineas()); }
        h
    }

    fn cabeza(&self, x: f32, y: f32, w: f32, titulo: &str, texto: &str) -> f32 {
        let h = self.texto(titulo, x, y, w, letra(14.0, 700, BLANCO)) + 4.0;
        h + self.texto(texto, x, y + h, w, letra(12.0, 400, SUAVE).lineas().interlinea(16.8)) + 14.0
    }

    fn resolucion(&self, t: Option<Tamano>) -> String {
        let (w, h) = t.unwrap_or_else(|| pantalla::auto(self.e.ajustes.forma, self.suyo()));
        format!("{w}x{h}p{}", if t.is_none() { " (AUTO)" } else { "" })
    }
    fn forma(&self, f: usize) -> String { format!("{}{}", FORMAS[f].nombre, if f == pantalla::forma_auto(self.suyo()) { " (AUTO)" } else { "" }) }
    /// El monitor elegido.
    fn suyo(&self) -> &pantalla::Monitor { pantalla::elegido(&self.e.equipo.monitores, &self.e.ajustes.monitor) }
    /// Con su numero, que puede haber dos iguales.
    fn monitor(&self, i: usize) -> String {
        let m = &self.e.equipo.monitores[i];
        let nombre = if m.nombre.is_empty() { self.t(T::HwMonitor) } else { &m.nombre };
        format!("{}. {nombre} ({} × {})", i + 1, m.escritorio.0, m.escritorio.1)
    }

    /// Fila con una lista desplegable.
    fn eleccion(&self, x: f32, y: f32, w: f32, nombre: T, ayuda: T, ultima: bool, valor: &str, m: Menu) -> f32 {
        // Los nombres de las salidas son largos, y esa pagina va a todo lo ancho.
        let ws = if matches!(m, Menu::Salida | Menu::SalidaMando) { 400f32.min(w * 0.5) } else if w < 290.0 { w } else { 215f32.min(w * 0.55) };
        self.ajuste(x, y, w, self.t(nombre), self.t(ayuda), ultima, ws, |d, cy| { self.desplegable(rect(d - ws, cy - 17.0, ws, 34.0), valor, m); 34.0 })
    }
    fn resolucion_y(&self, x: f32, y: f32, w: f32) -> f32 { self.eleccion(x, y, w, T::Resolucion, T::ResolucionAyuda, false, &self.resolucion(self.e.ajustes.resolucion), Menu::Resolucion) }
    fn modo(&self, x: f32, y: f32, w: f32) -> f32 {
        let (v, f) = (self.t(T::Ventana), self.t(T::Completa));
        let l = letra(12.0, 600, SUAVE);
        let wd = self.ancho_de(v, &l) + self.ancho_de(f, &l) + 59.0;
        self.ajuste(x, y, w, self.t(T::Pantalla), self.t(T::PantallaAyuda), false, wd, |d, cy| { self.doble(d, cy, (v, Accion::Completa(false)), (f, Accion::Completa(true)), self.e.ajustes.completa); 34.0 })
    }
    fn vsync(&self, x: f32, y: f32, w: f32) -> f32 {
        self.ajuste(x, y, w, "V-Sync", self.t(T::VsyncAyuda), true, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Vsync(false)), ("ON", Accion::Vsync(true)), self.e.ajustes.vsync); 34.0 })
    }

    /// Fila con una barra: nombre y valor arriba, y la barra debajo a todo lo ancho.
    fn deslizador(&self, x: f32, y: f32, w: f32, nombre: T, ayuda: &str, ultima: bool, b: Barra, valor: &str) -> f32 {
        let lv = letra(13.0, 700, HIELO_CLARO).lado(Lado::Derecha);
        let mut h = 11.0;
        // Con casilla, el valor va en ella, junto a la barra.
        let casilla = b == Barra::Fps;
        if !casilla { self.texto(valor, x + w - 90.0, y + h, 90.0, lv); }
        h += self.texto(self.t(nombre), x, y + h, w - 100.0, letra(13.0, 600, c(0xf1f7fc, 1.0))) + 2.0;
        h += self.texto(ayuda, x, y + h, w, letra(11.5, 400, SUAVE).lineas()) + 5.0;
        if self.ve() {
            const CASILLA: f32 = 62.0;
            if casilla { self.casilla(rect(x + w - CASILLA, y + h - 2.0, CASILLA, 30.0), b, valor); }
            let r = rect(x, y + h, if casilla { w - CASILLA - 14.0 } else { w }, 26.0);
            let (min, max, _, normal) = b.limites();
            let en = |v: i32| r.x + POMO + (r.w - 2.0 * POMO) * (v - min) as f32 / (max - min) as f32;
            let (cy, ahora, fabrica) = (r.y + 13.0, en(self.e.ajustes.barra(b)), en(normal));
            let activa = self.sobre(Accion::Barra(b));
            // Lo encendido va desde el cero, si lo hay por el medio.
            let cero = en(0.clamp(min, max));
            self.p.caja(rect(r.x + POMO - 3.0, cy - 3.0, r.w - 2.0 * POMO + 6.0, 6.0), 3.0, Relleno::Liso(c(0x070b11, 0.9)));
            self.p.borde(rect(r.x + POMO - 3.0, cy - 3.0, r.w - 2.0 * POMO + 6.0, 6.0), 3.0, 1.0, BORDE, false);
            let (a, z) = (ahora.min(cero), ahora.max(cero));
            if z - a > 1.0 { self.p.caja(rect(a, cy - 2.0, z - a, 4.0), 2.0, Relleno::Lineal(90.0, &[(0.0, c(0x37a4e0, 1.0)), (1.0, c(0x8de2ff, 1.0))])); }
            // Una marca en el valor de fabrica.
            self.p.linea(fabrica, cy + 6.5, fabrica, cy + 11.0, 1.5, con(HIELO, 0.6));
            if activa { self.p.circulo(ahora, cy, POMO + 4.0, con(HIELO, 0.18)); }
            self.p.circulo(ahora, cy, POMO, HIELO);
            self.p.circulo(ahora, cy, POMO - 3.0, c(0x0a1420, 1.0));
            self.zona(r, Accion::Barra(b), true);
        }
        h += 26.0 + 9.0;
        if !ultima && self.ve() { self.p.linea(x, y + h - 0.5, x + w, y + h - 0.5, 1.0, c(0x8ac4e8, 0.08)); }
        h
    }

    /// El numero de una barra, que se puede escribir.
    fn casilla(&self, r: Rect, b: Barra, valor: &str) {
        let a = Accion::Numero(b);
        let escrito = self.e.escribe.as_ref().filter(|q| q.b == b);
        let l = letra(13.0, 700, HIELO_CLARO).lado(Lado::Centro);
        let s = escrito.map_or(valor, |q| &q.texto);
        self.p.caja(r, 8.0, Relleno::Liso(c(0x070b11, 0.9)));
        self.p.borde(r, 8.0, 1.0, if escrito.is_some() { HIELO } else if self.sobre(a) { con(HIELO, 0.6) } else { BORDE }, false);
        let (cx, cy, m) = (r.x + r.w / 2.0, r.y + r.h / 2.0, self.ancho_de(s, &l) / 2.0);
        match escrito {
            Some(q) if q.empezado => self.p.linea(cx + m + 2.0, cy - 8.0, cx + m + 2.0, cy + 8.0, 1.5, HIELO),
            Some(_) => self.p.caja(rect(cx - m - 3.0, cy - 9.0, 2.0 * m + 6.0, 18.0), 3.0, Relleno::Liso(con(HIELO, 0.3))),
            None => {}
        }
        self.p.rotulo(s, r, l);
        self.zona(r, a, true);
    }

    fn configuracion(&self, x: f32, y: f32, w: f32) -> f32 {
        let e = self.e;
        let (pildora, color) = if e.listo() { (T::PildoraOk, VERDE) } else if e.copia_buena() { (if e.novedad { T::PildoraNovedad } else { T::PildoraLista }, AMBAR) } else { (T::PildoraFalta, ROJO) };
        let l = letra(12.0, 700, color).espacio(0.5);
        let wp = self.ancho_de(self.t(pildora), &l) + 46.0;
        let h = self.titulo(x, y, w - wp - 18.0, T::ConfAntetitulo, T::ConfTitulo, Some(T::ConfTexto));
        let p = rect(x + w - wp, y + h - 34.0, wp, 34.0);
        self.p.caja(p, 17.0, Relleno::Liso(con(color, 0.14)));
        self.p.borde(p, 17.0, 1.0, con(color, 0.45), false);
        for i in 0..4 { self.p.circulo(p.x + 19.0, p.y + 17.0, 4.0 + i as f32 * 1.8, con(color, 0.12)); }
        self.p.circulo(p.x + 19.0, p.y + 17.0, 4.0, color);
        self.p.rotulo(self.t(pildora), rect(p.x + 31.0, p.y, wp - 34.0, 34.0), l);
        let y = y + h + 22.0;

        let w1 = (w - 18.0) * 1.25 / 2.25;
        let (x2, w2) = (x + w1 + 18.0, w - 18.0 - w1);
        let a = |x, y, w| self.copia(x, y, w);
        let b = |x, y, w| self.rapidos(x, y, w);
        let alto = self.mide(|| self.tarjeta(x, y, w1, 0.0, a).max(self.tarjeta(x2, y, w2, 0.0, b)));
        self.tarjeta(x, y, w1, alto, a);
        self.tarjeta(x2, y, w2, alto, b);
        let y = y + alto + 22.0;

        // Lo del equipo: cada caja al menos tan ancha como su texto, y el resto se reparte. Si no caben, de dos en dos.
        let (mw, mh, hz) = e.equipo.monitor;
        let datos = [(T::HwGpu, e.equipo.grafica.clone()), (T::HwCpu, e.equipo.procesador.clone()), (T::HwMonitor, format!("{mw} × {mh} · {hz} Hz")), (T::HwEjecutable, self.t(if !e.equipo.vulkan { T::HwSinVulkan } else if e.construido { T::HwListo } else { T::HwPendiente }).to_string())];
        let lv = letra(12.5, 700, BLANCO);
        let pide: Vec<f32> = datos.iter().map(|d| self.ancho_de(&d.1, &lv) + 29.0).collect();
        let dos = pide.iter().sum::<f32>() > w - 36.0;
        let mut anchos = [0.0f32; 4];
        let (mut libre, mut quedan) = (w - 36.0, vec![0, 1, 2, 3]);
        while let Some(i) = quedan.iter().position(|&i| pide[i] > libre / quedan.len() as f32) {
            let k = quedan.remove(i);
            anchos[k] = pide[k].min((w - 36.0) * 0.4);
            libre -= anchos[k];
        }
        for &k in &quedan { anchos[k] = libre / quedan.len() as f32; }
        if dos { anchos = [(w - 12.0) / 2.0; 4]; }
        let (mut bx, mut y) = (x, y);
        for (i, (d, n)) in datos.iter().zip(anchos).enumerate() {
            if dos && i == 2 { (bx, y) = (x, y + 71.0); }
            let r = rect(bx, y, n, 59.0);
            self.cristal(r, 10.0, TARJETA, BORDE);
            self.texto(&self.t(d.0).to_uppercase(), bx + 14.0, y + 12.0, n - 26.0, letra(10.5, 700, TENUE).espacio(1.0));
            self.texto(&d.1, bx + 14.0, y + 30.0, n - 26.0, lv);
            bx += n + 12.0;
        }
        y + 59.0
    }

    /// Tarjeta 1: sin una copia buena no se pasa de aqui.
    fn copia(&self, x: f32, y: f32, w: f32) -> f32 {
        let e = self.e;
        let marca = self.t(T::VerCodigoOk);
        let lm = letra(11.0, 700, HIELO).lado(Lado::Derecha);
        let wm = if e.copia_buena() { self.ancho_de(marca, &lm) + 10.0 } else { 0.0 };
        if wm > 0.0 { self.texto(marca, x + w - wm, y + 2.0, wm, lm); }
        let mut h = self.texto(self.t(T::CopiaTitulo), x, y, w - wm, letra(14.0, 700, BLANCO).lineas()) + 4.0;
        h += self.texto(self.t(T::CopiaTexto), x, y + h, w, letra(12.0, 400, SUAVE).lineas().interlinea(16.8)) + 14.0;

        let dentro = |y: f32| {
            let (x, w) = (x + 17.5, w - 35.0);
            let resumen = if e.mirando { self.t(T::Verificando).to_string() } else { e.copia.as_ref().map_or(self.t(T::CopiaNinguna).to_string(), |c| c.resumen.texto(e.idioma)) };
            let mut h = 17.5 + self.texto(&resumen, x, y + 17.5, w, letra(12.0, 400, SUAVE).lineas()) + 10.0;
            let ruta = e.origen.as_ref().or(e.copia.as_ref().map(|c| &c.ruta)).map_or(self.t(T::CopiaArrastra).to_string(), |o| o.display().to_string().replace('/', "\\"));
            let lr = letra(12.0, 400, HIELO_CLARO).fija().lineas();
            let hr = self.p.d.mide(&ruta, w - 24.0, &lr).1 + 18.0;
            if self.ve() {
                let r = rect(x, y + h, w, hr);
                self.p.caja(r, 7.0, Relleno::Liso(c(0x060a10, 0.72)));
                self.p.borde(r, 7.0, 1.0, BORDE, false);
                self.p.texto(&ruta, x + 12.0, y + h + 9.0, w - 24.0, lr);
            }
            h += hr + 12.0;
            let mut b = vec![(T::BotonImagen, Accion::Imagen, Estilo::Normal, !e.ocupado())];
            if e.copia_buena() && !e.listo() { b.push((T::BotonPreparar, Accion::Preparar, Estilo::Principal, !e.ocupado())); }
            h += self.botones(x, y + h, w, false, &b);
            if let Some(co) = e.copia.as_ref().filter(|c| !c.pruebas.is_empty()) {
                h += 14.0;
                let n = (w - 8.0) / 2.0;
                let item = |i: usize, y: f32| {
                    let pr = &co.pruebas[i];
                    let xi = x + (i % 2) as f32 * (n + 8.0) + 37.0;
                    let a = self.texto(&pr.nombre.texto(e.idioma), xi, y + 9.0, n - 47.0, letra(12.0, 700, BLANCO).lineas());
                    a + 1.0 + self.texto(&pr.detalle.texto(e.idioma), xi, y + 10.0 + a, n - 47.0, letra(11.0, 400, SUAVE).lineas()) + 18.0
                };
                for fila in (0..co.pruebas.len()).step_by(2) {
                    let par: Vec<usize> = (fila..(fila + 2).min(co.pruebas.len())).collect();
                    let alto = self.mide(|| par.iter().map(|&i| item(i, y)).fold(0.0, f32::max));
                    for &i in &par {
                        if self.ve() {
                            let r = rect(x + (i % 2) as f32 * (n + 8.0), y + h, n, alto);
                            self.p.caja(r, 8.0, Relleno::Liso(c(0x070b11, 0.55)));
                            self.p.borde(r, 8.0, 1.0, BORDE, false);
                            let bien = co.pruebas[i].bien;
                            let color = if bien { VERDE } else { ROJO };
                            self.p.circulo(r.x + 20.0, r.y + 19.0, 9.0, con(color, 0.14));
                            self.p.icono(if bien { I_BIEN } else { I_MAL }, r.x + 14.5, r.y + 13.5, 11.0, 3.4, color);
                            item(i, y + h);
                        }
                    }
                    h += alto + 8.0;
                }
                h -= 8.0;
            }
            h + 17.5
        };
        let hd = self.mide(|| dentro(y + h));
        if self.ve() {
            let r = rect(x, y + h, w, hd);
            let (color, rayas) = match &e.copia {
                Some(c) if c.bien => (con(VERDE, 0.42), false),
                Some(_) => (con(ROJO, 0.5), false),
                None => (con(HIELO, 0.36), true),
            };
            self.p.caja(r, 10.0, Relleno::Liso(con(color, 0.05)));
            self.p.borde(r, 10.0, 1.5, color, rayas);
            dentro(y + h);
        }
        h + hd
    }

    fn rapidos(&self, x: f32, y: f32, w: f32) -> f32 {
        let mut h = self.cabeza(x, y, w, self.t(T::RapidoTitulo), self.t(T::RapidoTexto));
        h += self.resolucion_y(x, y + h, w);
        h += self.modo(x, y + h, w);
        h + self.vsync(x, y + h, w)
    }

    fn pantalla(&self, x: f32, y: f32, w: f32) -> f32 {
        let (a, l) = (&self.e.ajustes, &self.e.equipo.monitores);
        let suyo = l.iter().position(|m| std::ptr::eq(m, pantalla::elegido(l, &a.monitor))).unwrap_or(0);
        let mut h = self.cabeza(x, y, w, self.t(T::PantallaTitulo), self.t(T::PantallaTexto)) - 5.0;
        h += self.eleccion(x, y + h, w, T::HwMonitor, T::MonitorAyuda, false, &self.monitor(suyo), Menu::Monitor);
        h += self.eleccion(x, y + h, w, T::Forma, T::FormaAyuda, false, &self.forma(a.forma), Menu::Forma);
        h += self.modo(x, y + h, w);
        h += self.resolucion_y(x, y + h, w);
        h + self.vsync(x, y + h, w) - 5.0
    }

    fn graficos(&self, x: f32, y: f32, w: f32) -> f32 {
        let a = &self.e.ajustes;
        let (dw, dh) = a.dibujo(&self.e.equipo.monitores);
        let mut h = self.cabeza(x, y, w, self.t(T::GraficosTitulo), self.t(T::GraficosTexto)) - 5.0;
        h += self.deslizador(x, y + h, w, T::Escala, &Frase(T::EscalaAyuda, vec![dw.to_string(), dh.to_string()]).texto(self.e.idioma), false, Barra::Escala, &format!("{}%", a.escala));
        h += self.ajuste(x, y + h, w, self.t(T::Filtro), self.t(T::FiltroAyuda), false, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Filtro(false)), ("ON", Accion::Filtro(true)), a.filtro); 34.0 });
        h += self.ajuste(x, y + h, w, self.t(T::Suavizado), self.t(T::SuavizadoAyuda), false, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Suavizado(false)), ("ON", Accion::Suavizado(true)), a.suavizado); 34.0 });
        h += self.deslizador(x, y + h, w, T::Fps, self.t(T::FpsAyuda), false, Barra::Fps, &a.fps.to_string());
        h += self.deslizador(x, y + h, w, T::Fov, self.t(T::FovAyuda), false, Barra::Fov, &if a.fov > 0 { format!("+{}", a.fov) } else { a.fov.to_string() });
        h += self.deslizador(x, y + h, w, T::Estatica, self.t(T::EstaticaAyuda), false, Barra::Estatica, &format!("{}%", a.estatica));
        h += self.ajuste(x, y + h, w, self.t(T::BarrasNegras), self.t(T::BarrasNegrasAyuda), false, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Barras(false)), ("ON", Accion::Barras(true)), a.barras); 34.0 });
        h += self.ajuste(x, y + h, w, self.t(T::OcultarRaton), self.t(T::OcultarRatonAyuda), false, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::OcultarRaton(false)), ("ON", Accion::OcultarRaton(true)), a.ocultar_raton); 34.0 });
        h + self.ajuste(x, y + h, w, self.t(T::OcultarMando), self.t(T::OcultarMandoAyuda), true, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::OcultarMando(false)), ("ON", Accion::OcultarMando(true)), a.ocultar_mando); 34.0 }) - 5.0
    }

    fn construir(&self, x: f32, y: f32, w: f32) -> f32 {
        let e = self.e;
        let y = y + self.titulo(x, y, w - 170.0, T::ConsAntetitulo, T::ConsTitulo, None) + 22.0;
        y + self.tarjeta(x, y, w, 0.0, |x, y, w| {
            let mut h = self.cabeza(x, y, w, self.t(T::ConsTarjeta), self.t(T::ConsTexto));
            // Con todo ya hecho de otra vez, las cuatro salen completadas.
            let terminadas = if e.que.is_none() && e.listo() { 4 } else { e.terminadas };
            if self.ve() {
                let n = (w - 30.0) / 4.0;
                for (i, (paso, nombre)) in [(T::Paso1, T::EtVerificar), (T::Paso2, T::EtExtraer), (T::Paso3, T::EtTraducir), (T::Paso4, T::EtCompilar)].into_iter().enumerate() {
                    let r = rect(x + i as f32 * (n + 10.0), y + h, n, 73.0);
                    let hecha = i < terminadas;
                    let activa = !hecha && i == e.etapa && e.obra.is_some();
                    let (fondo, borde) = if hecha { (con(VERDE, 0.08), con(VERDE, 0.45)) } else if activa { (con(HIELO, 0.09), HIELO) } else { (c(0x070b11, 0.65), BORDE) };
                    self.p.caja(r, 9.0, Relleno::Liso(fondo));
                    self.p.borde(r, 9.0, 1.0, borde, false);
                    self.p.texto(&self.t(paso).to_uppercase(), r.x + 13.0, r.y + 11.0, n - 24.0, letra(10.5, 700, TENUE));
                    self.p.texto(self.t(nombre), r.x + 13.0, r.y + 27.0, n - 24.0, letra(12.5, 700, BLANCO));
                    let s = if hecha { self.t(T::Completado).to_string() } else if activa { format!("{:.0}%", e.tanto) } else { self.t(T::EnEspera).to_string() };
                    self.p.texto(&s, r.x + 13.0, r.y + 47.0, n - 24.0, letra(11.0, 400, SUAVE));
                }
            }
            h += 73.0 + 14.0;
            let que = e.que.as_ref().map_or(self.t(if e.listo() { T::TodoListo } else { T::ListoPreparar }).to_string(), |f| f.texto(e.idioma));
            h += self.texto(&que, x, y + h, w - 170.0, letra(12.0, 700, BLANCO).lineas()).max({
                self.texto(&e.detalle, x + w - 160.0, y + h, 160.0, letra(12.0, 400, HIELO).lado(Lado::Derecha))
            }) + 10.0;
            if self.ve() {
                let r = rect(x, y + h, w, 9.0);
                self.p.caja(r, 4.5, Relleno::Liso(con(BLANCO, 0.08)));
                let k = if terminadas == 4 { 1.0 } else { e.tanto / 100.0 };
                if k > 0.0 { self.p.caja(rect(x, r.y, (w * k).max(9.0), 9.0), 4.5, Relleno::Lineal(90.0, &[(0.0, c(0x37a4e0, 1.0)), (1.0, c(0x8de2ff, 1.0))])); }
            }
            h += 9.0 + 8.0 + 12.0;
            let libre = !e.ocupado();
            let mut b = vec![(T::CambiarImagen, Accion::Imagen, Estilo::Normal, libre), (T::PrepararJuego, Accion::Preparar, Estilo::Principal, libre), (T::DesdeCero, Accion::DesdeCero, Estilo::Normal, libre)];
            if e.obra.is_some() { b.push((T::Cancelar, Accion::Cancelar, Estilo::Peligro, true)); }
            h += self.botones(x, y + h, w, false, &b) + 12.0;
            if self.ve() { self.registro(rect(x, y + h, w, 185.0)); }
            h + 185.0
        })
    }

    fn registro(&self, r: Rect) {
        let e = self.e;
        self.p.caja(r, 8.0, Relleno::Liso(c(0x05080d, 0.88)));
        self.p.borde(r, 8.0, 1.0, BORDE, false);
        let s = if e.registro.is_empty() {
            self.t(T::EsperandoInicio).to_string()
        } else {
            e.registro.iter().map(|l| match l { Linea::Texto(f) => f.texto(e.idioma), Linea::Salida(s) => format!("    {s}") }).collect::<Vec<_>>().join("\n")
        };
        let l = letra(11.5, 400, c(0xbdd3e6, 1.0)).fija().lineas().interlinea(16.7);
        let w = r.w - 34.0;
        let h = self.p.d.mide(&s, w, &l).1;
        let sobra = (h - (r.h - 22.0)).max(0.0);
        let sube = (sobra - e.scroll_registro.min(sobra)).max(0.0);
        self.p.recortado(r.crecer(-4.0), || {
            self.p.texto(&s, r.x + 13.0, r.y + 11.0 - sube, w, l);
            if sobra > 0.0 {
                let hb = (r.h - 8.0) * (r.h - 22.0) / h;
                self.p.caja(rect(r.x + r.w - 10.0, r.y + 4.0 + (r.h - 8.0 - hb) * sube / sobra, 6.0, hb), 3.0, Relleno::Liso(c(0x8ac4e8, 0.22)));
            }
        });
        self.zona(r, Accion::Nada, false);
    }

    fn video(&self, x: f32, y: f32, w: f32) -> f32 {
        let mut y = y + self.titulo(x, y, w - 170.0, T::VideoAntetitulo, T::NavVideo, None) + 22.0;
        let p = |x, y, w| self.pantalla(x, y, w);
        let g = |x, y, w| self.graficos(x, y, w);
        if w >= 860.0 {
            // Una al lado de la otra, igual de altas.
            let n = (w - 18.0) / 2.0;
            let alto = self.mide(|| self.tarjeta(x, y, n, 0.0, p).max(self.tarjeta(x + n + 18.0, y, n, 0.0, g)));
            self.tarjeta(x, y, n, alto, p);
            self.tarjeta(x + n + 18.0, y, n, alto, g);
            y += alto + 18.0;
        } else {
            y += self.tarjeta(x, y, w, 0.0, p) + 18.0;
            y += self.tarjeta(x, y, w, 0.0, g) + 18.0;
        }
        y + self.tarjeta(x, y, w, 0.0, |x, y, w| {
            let mut h = self.cabeza(x, y, w, self.t(T::IntrosTitulo), self.t(T::IntrosTexto)) - 5.0;
            // Aqui ON es omitirla; el ajuste guarda si se ve.
            for (i, (nombre, ayuda)) in [(T::IntroNintendo, T::IntroNintendoAyuda), (T::IntroAdvertencia, T::IntroAdvertenciaAyuda), (T::IntroEstudios, T::IntroEstudiosAyuda)].into_iter().enumerate() {
                h += self.ajuste(x, y + h, w, self.t(nombre), self.t(ayuda), i == 2, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Intro(i, true)), ("ON", Accion::Intro(i, false)), !self.e.ajustes.intros[i]); 34.0 });
            }
            h - 5.0
        })
    }

    /// El nombre de la elegida, este o no conectada.
    fn salida(&self, s: &Eleccion) -> String {
        match s.id.as_str() {
            "" => self.t(T::SalidaWindows).into(),
            _ => match s.en(&self.e.equipo.salidas) {
                Some(i) => self.e.equipo.salidas[i].nombre.clone(),
                None => Frase(T::SalidaFuera, vec![s.nombre.clone()]).texto(self.e.idioma),
            },
        }
    }

    fn audio(&self, x: f32, y: f32, w: f32) -> f32 {
        let a = &self.e.ajustes;
        let y = y + self.titulo(x, y, w - 170.0, T::AudioAntetitulo, T::NavAudio, None) + 22.0;
        y + self.tarjeta(x, y, w, 0.0, |x, y, w| {
            let mut h = self.cabeza(x, y, w, self.t(T::AudioTitulo), self.t(T::AudioTexto)) - 5.0;
            h += self.eleccion(x, y + h, w, T::Salida, T::SalidaAyuda, false, &self.salida(&a.salida), Menu::Salida);
            h += self.deslizador(x, y + h, w, T::Volumen, self.t(T::VolumenAyuda), false, Barra::Volumen, &format!("{}%", a.volumen));
            h += self.eleccion(x, y + h, w, T::SalidaMando, T::SalidaMandoAyuda, false, &self.salida(&a.salida_mando), Menu::SalidaMando);
            h += self.deslizador(x, y + h, w, T::VolumenMando, self.t(T::VolumenMandoAyuda), false, Barra::VolumenMando, &format!("{}%", a.volumen_mando));
            h + self.deslizador(x, y + h, w, T::GananciaMando, self.t(T::GananciaMandoAyuda), true, Barra::GananciaMando, &format!("{}%", a.ganancia_mando)) - 5.0
        })
    }

    fn controles(&self, x: f32, y: f32, w: f32) -> f32 {
        let e = self.e;
        let s = self.t(T::TeclasFabrica);
        let wb = self.boton_ancho(s);
        let h = self.titulo(x, y, w - wb - 18.0, T::ControlesAntetitulo, T::NavControles, Some(T::ControlesTexto));
        self.boton(s, rect(x + w - wb, y + h - 34.0, wb, 34.0), Accion::TeclasDeFabrica, Estilo::Normal, e.ajustes.teclas != Default::default());
        let y = y + h + 22.0;
        let n = (w - 18.0) / 2.0;
        let grupo = |titulo: T, quienes: std::ops::Range<usize>, tambien: &'static [usize]| move |x: f32, y: f32, w: f32| {
            let mut h = self.texto(self.t(titulo), x, y, w, letra(14.0, 700, BLANCO)) + 8.0;
            let lista: Vec<usize> = quienes.clone().chain(tambien.iter().copied()).collect();
            for (i, &f) in lista.iter().enumerate() {
                self.tecla(x, y + h, w, f);
                h += 41.0;
                if self.ve() && i + 1 < lista.len() { self.p.linea(x, y + h - 0.5, x + w, y + h - 0.5, 1.0, c(0x8ac4e8, 0.08)); }
            }
            h - 6.0
        };
        let raton = |x: f32, y: f32, w: f32| {
            let a = &e.ajustes;
            let mut h = self.texto(self.t(T::GrupoRaton), x, y, w, letra(14.0, 700, BLANCO)) + 3.0;
            let (p, k) = (self.t(T::Puntero), self.t(T::Camara));
            let l = letra(12.0, 600, SUAVE);
            let wd = self.ancho_de(p, &l) + self.ancho_de(k, &l) + 59.0;
            h += self.ajuste(x, y + h, w, self.t(T::LinternaRaton), self.t(T::LinternaRatonAyuda), false, wd, |d, cy| { self.doble(d, cy, (p, Accion::RatonCamara(false)), (k, Accion::RatonCamara(true)), a.raton_camara); 34.0 });
            h + self.deslizador(x, y + h, w, T::Sensibilidad, self.t(T::SensibilidadAyuda), true, Barra::Sensibilidad, &a.sensibilidad.to_string()) - 5.0
        };
        // Moverse a un lado y lo demas al otro; debajo, el movil y el raton.
        let fila = |y: f32, a: &dyn Fn(f32, f32, f32) -> f32, b: &dyn Fn(f32, f32, f32) -> f32| {
            let alto = self.mide(|| self.tarjeta(x, y, n, 0.0, a).max(self.tarjeta(x + n + 18.0, y, n, 0.0, b)));
            self.tarjeta(x, y, n, alto, a);
            self.tarjeta(x + n + 18.0, y, n, alto, b);
            y + alto + 18.0
        };
        let y = fila(y, &grupo(T::GrupoMoverse, 0..7, &[]), &grupo(T::GrupoAcciones, 7..11, &[teclado::PAUSA, teclado::ESTADISTICAS]));
        fila(y, &grupo(T::GrupoTelefono, 11..15, &[]), &raton) - 18.0
    }

    fn extras(&self, x: f32, y: f32, w: f32) -> f32 {
        let a = &self.e.ajustes;
        let y = y + self.titulo(x, y, w - 170.0, T::ExtrasAntetitulo, T::NavExtras, None) + 22.0;
        y + self.tarjeta(x, y, w, 0.0, |x, y, w| self.ajuste(x, y - 5.0, w, "Lightbar Dualsense", self.t(T::LuzAyuda), true, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Luz(false)), ("ON", Accion::Luz(true)), a.luz); 34.0 }) - 10.0)
    }

    /// Una funcion con su tecla, que se pulsa para cambiarla.
    fn tecla(&self, x: f32, y: f32, w: f32, f: usize) {
        if !self.ve() { return; }
        let e = self.e;
        let a = Accion::Tecla(f);
        let (espera, encima) = (e.escucha == Some(f), self.sobre(a));
        let wt = 150f32.min(w * 0.5);
        self.p.rotulo(self.t(FUNCIONES[f].2), rect(x, y, w - wt - 12.0, 40.0), letra(13.0, 600, c(0xf1f7fc, 1.0)).lineas());
        let r = rect(x + w - wt, y + 5.0, wt, 30.0);
        let suya = e.ajustes.teclas.0[f];
        if espera { self.p.halo(r, 7.0, 14.0, con(HIELO, 0.30)); }
        self.p.caja(r, 7.0, Relleno::Liso(if espera { con(HIELO, 0.16) } else if encima { c(0x22324a, 0.95) } else { c(0x080d15, 0.9) }));
        self.p.borde(r, 7.0, 1.0, if espera { HIELO } else if encima { BORDE_FUERTE } else { BORDE }, false);
        let color = if espera || suya != FUNCIONES[f].1 { HIELO_CLARO } else { BLANCO };
        let s = if espera { self.t(T::PulsaTecla).to_string() } else { teclado::nombre(suya, e.idioma) };
        self.p.rotulo(&s, rect(r.x + 8.0, r.y, r.w - 16.0, r.h), letra(12.5, if espera { 500 } else { 700 }, color).lado(Lado::Centro));
        self.zona(r, a, true);
    }

    fn avanzado(&self, x: f32, y: f32, w: f32) -> f32 {
        let a = &self.e.ajustes;
        let y = y + self.titulo(x, y, w - 170.0, T::AvAntetitulo, T::AvTitulo, None) + 22.0;
        let y = y + self.tarjeta(x, y, w, 0.0, |x, y, w| {
            let y = y - 5.0;
            let mut h = self.ajuste(x, y, w, self.t(T::Nieve), self.t(T::NieveAyuda), false, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Nieve(false)), ("ON", Accion::Nieve(true)), a.nieve); 34.0 });
            h += self.ajuste(x, y + h, w, self.t(T::Consola), self.t(T::ConsolaAyuda), false, 100.0, |d, cy| { self.doble(d, cy, ("OFF", Accion::Consola(false)), ("ON", Accion::Consola(true)), a.consola); 34.0 });
            let b = [(T::Atajo, Accion::Atajo, Estilo::Normal, true), (T::AbrirCarpeta, Accion::VerJuego, Estilo::Normal, true), (T::AbrirPartidas, Accion::VerPartidas, Estilo::Normal, true), (T::AbrirRegistro, Accion::VerRegistro, Estilo::Normal, true), (T::Restablecer, Accion::Restablecer, Estilo::Peligro, true)];
            let wb = (w - 170.0).max(300.0);
            h += self.ajuste(x, y + h, w, self.t(T::Archivos), "", true, wb, |d, cy| {
                let alto = self.mide(|| self.botones(d - wb, 0.0, wb, true, &b));
                self.botones(d - wb, cy - alto / 2.0, wb, true, &b)
            });
            h - 10.0
        }) + 16.0;
        y + self.tarjeta(x, y, w, 0.0, |x, y, w| self.cabeza(x, y, w, self.t(T::LegalTitulo), self.t(T::LegalTexto)) - 14.0)
    }
}
