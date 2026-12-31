//! El fondo: capturas del juego que se mueven despacio de lado y se funden unas con otras, en un orden al azar.
//! Cada una se prepara en un hilo aparte, a la medida de la ventana, y solo hay dos cargadas a la vez.

use crate::dibujo::*;
use std::{
    sync::mpsc::{channel, Receiver, TryRecvError},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
use windows::{
    core::Result as Win,
    Win32::{
        Graphics::Direct2D::{ID2D1Bitmap, ID2D1RenderTarget},
        System::Com::{CoInitializeEx, COINIT_MULTITHREADED},
    },
};

struct Foto {
    jpg: &'static [u8],
    foco: f32, // que parte se ve cuando sobra ancho: 0, la izquierda; 1, la derecha
}
macro_rules! foto {
    ($n:literal, $foco:expr) => { Foto { jpg: include_bytes!(concat!("../assets/backgrounds/", $n, ".jpg")), foco: $foco } };
}
// Las hace tools-win/launcher-backgrounds.py.
static FOTOS: [Foto; 22] = [
    foto!("office", 0.2), foto!("diner_sign", 0.55), foto!("cybil", 0.9), foto!("patrol_car", 0.6), foto!("night_club", 0.5),
    foto!("bar", 0.3), foto!("frozen_corridor", 0.5), foto!("frozen_hospital", 0.6), foto!("frozen_street", 0.5), foto!("theater", 0.5),
    foto!("frozen_pool", 0.95), foto!("television", 0.75), foto!("dahlia", 0.3), foto!("diner", 0.95),
    foto!("electronics_store", 0.55), foto!("raw_shocks", 0.7), foto!("apartment", 0.25), foto!("car", 0.9), foto!("singer", 0.75),
    foto!("planetarium", 0.65), foto!("frozen_room", 0.8), foto!("frozen_lake", 0.55),
];
const FORMA: f32 = 16.0 / 9.0;
/// Lo que se amplian, para que siempre sobre algo a los lados.
const MARGEN: f32 = 1.09;
/// Lo que se mueve cada una mientras se ve, como parte del ancho de la ventana.
const CAMINO: f32 = 0.05;
/// Segundos que pasan de una a la siguiente, y los que tardan en fundirse.
const CADA: f32 = 10.0;
const FUNDIDO: f32 = 2.0;
/// La siguiente se prepara con esta antelacion, para que el cambio no espere por ella.
const ANTES: f32 = 2.0;

struct Vista {
    cual: usize,
    nitida: ID2D1Bitmap,
    borrosa: ID2D1Bitmap,
    nace: f32,
    sentido: f32,
}

struct Llega { cual: usize, ancho: u32, nitida: Pixeles, borrosa: Pixeles }

fn preparar(cual: usize, ancho: u32) -> Win<Llega> {
    // En el hilo de la ventana ya esta hecho y no cambia nada.
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let nitida = Pixeles::de(FOTOS[cual].jpg, ancho)?;
    let borrosa = nitida.desenfocada(160)?;
    Ok(Llega { cual, ancho, nitida, borrosa })
}

pub struct Fondo {
    reloj: f32,
    azar: u32,
    orden: Vec<usize>, // las que faltan por salir en esta vuelta, la siguiente al final
    ahora: Option<Vista>,
    luego: Option<Vista>,
    pide: Option<Receiver<Llega>>,
    cambia: bool, // lo que se ha pedido es la siguiente, y no la misma a otro tamano
    ancho: u32, // el de las que hay cargadas, en pixeles
    fija: bool,
}

impl Fondo {
    /// Con `cual`, siempre la misma: es para las capturas de prueba.
    pub fn nuevo(cual: Option<usize>) -> Self {
        let azar = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32) | 1;
        let mut f = Fondo { reloj: 0.0, azar, orden: vec![], ahora: None, luego: None, pide: None, cambia: false, ancho: 0, fija: cual.is_some() };
        f.orden.extend(cual.filter(|&c| c < FOTOS.len()));
        f
    }

    fn suerte(&mut self) -> f32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        self.azar as f32 / u32::MAX as f32
    }

    /// Salen todas antes de repetir ninguna, y la primera de una vuelta no es la ultima de la anterior.
    fn siguiente(&mut self) -> usize {
        if self.orden.is_empty() {
            self.orden = (0..FOTOS.len()).collect();
            for i in (1..self.orden.len()).rev() {
                let j = (self.suerte() * (i + 1) as f32) as usize;
                self.orden.swap(i, j.min(i));
            }
            if self.ahora.as_ref().is_some_and(|v| Some(&v.cual) == self.orden.last()) { self.orden.rotate_right(1); }
        }
        self.orden.pop().unwrap()
    }

    fn vista(&mut self, t: &ID2D1RenderTarget, l: &Llega) -> Win<Vista> {
        let sentido = if self.suerte() < 0.5 { -1.0 } else { 1.0 };
        Ok(Vista { cual: l.cual, nitida: l.nitida.mapa(t)?, borrosa: l.borrosa.mapa(t)?, nace: self.reloj, sentido })
    }

    /// La grafica se ha reiniciado: hay que volver a cargarlas.
    pub fn soltar(&mut self) {
        if let Some(v) = self.luego.take().or(self.ahora.take()) { self.orden.push(v.cual); }
        self.ahora = None;
        self.pide = None;
    }

    fn pedir(&mut self, cual: usize, ancho: u32) {
        let (tx, rx) = channel();
        self.pide = Some(rx);
        self.cambia = self.ahora.as_ref().is_some_and(|v| v.cual != cual);
        thread::spawn(move || { if let Ok(l) = preparar(cual, ancho) { let _ = tx.send(l); } });
    }

    /// Deja lista la imagen que toca. `alto` y `ancho` son los de lo que se ve, en pixeles.
    pub fn cargar(&mut self, t: &ID2D1RenderTarget, ancho: f32, alto: f32) -> Win<()> {
        let pide = (Self::medida(ancho, alto).0.ceil() as u32).min(2560);
        if self.ahora.is_none() {
            let cual = self.siguiente();
            let l = preparar(cual, pide)?;
            self.ancho = pide;
            self.ahora = Some(self.vista(t, &l)?);
        }
        let lleva = self.reloj - self.ahora.as_ref().unwrap().nace;
        match self.pide.as_ref().filter(|_| !self.cambia || lleva >= CADA).map(Receiver::try_recv) {
            Some(Ok(l)) => {
                self.pide = None;
                self.ancho = l.ancho;
                let mapas = (l.nitida.mapa(t)?, l.borrosa.mapa(t)?);
                match self.ahora.as_mut().filter(|v| v.cual == l.cual) {
                    Some(v) => (v.nitida, v.borrosa) = mapas,
                    None => self.luego = Some(self.vista(t, &l)?),
                }
            }
            Some(Err(TryRecvError::Disconnected)) => self.pide = None,
            _ => {}
        }
        if self.pide.is_none() && self.luego.is_none() {
            let v = self.ahora.as_ref().unwrap();
            if lleva > CADA - ANTES && !self.fija {
                let cual = self.siguiente();
                self.pedir(cual, pide);
            } else if pide.abs_diff(self.ancho) > self.ancho / 8 {
                // La ventana ha cambiado de tamano.
                let cual = v.cual;
                self.pedir(cual, pide);
            }
        }
        Ok(())
    }

    /// Pasa el tiempo.
    pub fn paso(&mut self, segundos: f32) {
        self.reloj += segundos;
        if self.luego.as_ref().is_some_and(|v| self.reloj - v.nace >= FUNDIDO) { self.ahora = self.luego.take(); }
    }

    /// Lo que mide la imagen para llenar un hueco.
    fn medida(w: f32, h: f32) -> (f32, f32) {
        let a = w.max(h * FORMA) * MARGEN;
        (a, a / FORMA)
    }

    /// Llena la ventana desde `izq`, donde acaba el menu. Detras de el solo se ve la desenfocada, que sigue en espejo.
    pub fn pintar(&self, p: &Pintor, izq: f32, w: f32, h: f32, borrosa: bool) {
        let w = w - izq;
        for (v, primera) in self.ahora.iter().map(|v| (v, true)).chain(self.luego.iter().map(|v| (v, false))) {
            let pasado = self.reloj - v.nace;
            let k = (pasado / FUNDIDO).clamp(0.0, 1.0);
            let opacidad = if primera { 1.0 } else { k * k * (3.0 - 2.0 * k) };
            let (a, b) = Self::medida(w, h);
            let (sobra, medio) = (a - w, CAMINO * w / 2.0);
            // Siempre a la misma velocidad, tambien mientras se funde.
            let lado = (v.sentido * (pasado / (CADA + FUNDIDO) * 2.0 - 1.0)).clamp(-1.0, 1.0) * medio;
            let x = (sobra * FOTOS[v.cual].foco).clamp(medio, sobra - medio) + lado;
            let r = rect(izq - x, (h - b) / 2.0, a, b);
            p.mapa(if borrosa { &v.borrosa } else { &v.nitida }, r, None, opacidad);
            if borrosa && r.x > 0.0 { p.colocado([-1.0, 0.0, 0.0, 1.0, 2.0 * r.x, 0.0], || p.mapa(&v.borrosa, r, None, opacidad)); }
        }
    }
}

/// Lo que oscurece la imagen para que se lea lo que va encima, sin que se note donde empieza.
pub fn velo(p: &Pintor, w: f32, h: f32, inicio: bool) {
    let todo = rect(0.0, 0.0, w, h);
    let n = |a: f32| c(0x05080d, a);
    if inicio {
        // Abajo van el logo y los botones; arriba, el idioma.
        p.caja(todo, 0.0, Relleno::Lineal(180.0, &[(0.0, n(0.42)), (0.22, n(0.10)), (0.50, n(0.06)), (0.74, n(0.46)), (1.0, n(0.90))]));
        p.caja(todo, 0.0, Relleno::Radial(0.58, 0.40, 0.80, 0.86, &[(0.0, n(0.0)), (0.55, n(0.05)), (1.0, n(0.55))]));
        p.caja(todo, 0.0, Relleno::Radial(0.40, 0.90, 0.34, 0.30, &[(0.0, n(0.52)), (0.45, n(0.34)), (1.0, n(0.0))]));
    } else {
        // Los titulos van arriba a la izquierda, sin tarjeta detras.
        p.caja(todo, 0.0, Relleno::Liso(n(0.36)));
        p.caja(todo, 0.0, Relleno::Lineal(180.0, &[(0.0, n(0.56)), (0.22, n(0.36)), (0.55, n(0.08)), (1.0, n(0.52))]));
        p.caja(todo, 0.0, Relleno::Lineal(90.0, &[(0.0, n(0.52)), (0.45, n(0.26)), (1.0, n(0.0))]));
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn salen_todas_y_no_se_repiten_seguidas() {
        let mut f = Fondo::nuevo(None);
        let mut antes = usize::MAX;
        for _ in 0..50 {
            let mut vuelta: Vec<usize> = (0..FOTOS.len()).map(|_| f.siguiente()).collect();
            assert!(vuelta[0] != antes || f.ahora.is_none());
            antes = *vuelta.last().unwrap();
            vuelta.sort();
            assert!(vuelta.iter().copied().eq(0..FOTOS.len()));
        }
    }

    #[test]
    fn la_imagen_siempre_llena_la_ventana() {
        for (w, h) in [(980.0, 640.0), (1240.0, 780.0), (1920.0, 1080.0), (3440.0, 1400.0), (1000.0, 1900.0)] {
            let (a, b) = Fondo::medida(w, h);
            assert!(b >= h && a - w >= CAMINO * w, "{w}x{h}: {a}x{b}");
        }
    }

    #[test]
    fn todas_se_abren() {
        for i in 0..FOTOS.len() {
            let l = preparar(i, 640).unwrap();
            assert_eq!((l.nitida.ancho, l.nitida.alto, l.borrosa.ancho), (640, 360, 160));
        }
    }
}
