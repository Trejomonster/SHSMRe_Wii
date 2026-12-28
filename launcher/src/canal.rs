//! Avisos que los hilos de trabajo mandan a la ventana (o a la consola).

use crate::textos::Frase;
use std::sync::{
    atomic::{AtomicBool, AtomicIsize, Ordering},
    mpsc::Sender,
    Arc, Mutex,
};
use std::time::{Duration, Instant};
use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::{PostMessageW, WM_APP},
};

pub const WM_AVISO: u32 = WM_APP + 1;

pub enum Aviso {
    /// Si la grafica ofrece Vulkan.
    Vulkan(bool),
    /// Lo elegido en el dialogo de Windows.
    Elegida(Option<std::path::PathBuf>),
    /// Resultado de mirar una copia elegida por quien usa el launcher.
    Copia(crate::juego::Informe),
    /// Etapa (0 a 3), porcentaje dentro de ella, que se hace y detalle.
    Avance(usize, f32, Frase, String),
    Linea(Frase),
    /// Texto tal cual de una herramienta.
    Salida(String),
    FinObra(Result<(), Frase>),
    FinJuego(Result<(), Frase>),
    /// Lo que hay en GitHub, y si se busco con el boton.
    Actualizacion(Result<Option<crate::actualizar::Nueva>, Frase>, bool),
    /// Porcentaje de la actualizacion bajada y cuanto es. Sin lo segundo, se esta instalando.
    Bajada(f32, Option<String>),
    /// El launcher nuevo, listo para abrirse.
    FinBajada(Result<std::path::PathBuf, Frase>),
}

#[derive(Clone)]
pub struct Canal {
    tx: Sender<Aviso>,
    ventana: Arc<AtomicIsize>,
    cancelar: Arc<AtomicBool>,
    ultimo: Arc<Mutex<Option<(usize, Frase, Instant)>>>,
}

impl Canal {
    pub fn nuevo(tx: Sender<Aviso>, ventana: isize) -> Self {
        Canal { tx, ventana: Arc::new(AtomicIsize::new(ventana)), cancelar: Default::default(), ultimo: Default::default() }
    }

    pub fn mandar(&self, a: Aviso) {
        let _ = self.tx.send(a);
        let v = self.ventana.load(Ordering::Relaxed);
        if v != 0 {
            unsafe { let _ = PostMessageW(Some(HWND(v as _)), WM_AVISO, WPARAM(0), LPARAM(0)); }
        }
    }

    /// Diez avisos por segundo bastan: cada uno repinta la ventana.
    pub fn avance(&self, etapa: usize, tanto: f32, que: Frase, detalle: String) {
        {
            let mut u = self.ultimo.lock().unwrap();
            if let Some((e, q, cuando)) = &*u {
                if *e == etapa && *q == que && tanto < 100.0 && cuando.elapsed() < Duration::from_millis(100) {
                    return;
                }
            }
            *u = Some((etapa, que.clone(), Instant::now()));
        }
        self.mandar(Aviso::Avance(etapa, tanto, que, detalle));
    }

    pub fn linea(&self, f: Frase) { self.mandar(Aviso::Linea(f)) }
    pub fn cancelar(&self) { self.cancelar.store(true, Ordering::SeqCst) }
    pub fn cancelado(&self) -> bool { self.cancelar.load(Ordering::Relaxed) }

    pub fn seguir(&self) -> Result<(), Frase> {
        if self.cancelado() { Err(crate::frase!(Cancelado)) } else { Ok(()) }
    }
}
