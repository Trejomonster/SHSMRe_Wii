//! Los monitores que hay conectados y que resoluciones admite cada uno en cada forma de imagen.

use windows::{
    core::PCWSTR,
    Win32::{
        Devices::Display::*,
        Foundation::ERROR_SUCCESS,
        Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS},
    },
};

pub type Tamano = (u32, u32);

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Monitor {
    /// Con esto lo reconoce el motor, este en el puerto que este.
    pub id: String,
    pub nombre: String,
    /// La resolucion del escritorio y la mas alta suya: coinciden si no se ha bajado en Windows.
    pub escritorio: Tamano,
    pub maxima: Tamano,
    pub principal: bool,
}

fn texto(b: &[u16]) -> String { String::from_utf16_lossy(b.split(|c| *c == 0).next().unwrap_or(&[])).trim().to_string() }

/// Los monitores encendidos, el principal primero. Siempre hay al menos uno.
pub fn monitores() -> Vec<Monitor> {
    let mut l = unsafe { preguntar() }.unwrap_or_default();
    l.sort_by_key(|m| !m.principal);
    if l.is_empty() {
        let (w, h, _) = crate::sistema::monitor();
        l.push(Monitor { escritorio: (w, h), maxima: (w, h), principal: true, ..Default::default() });
    }
    l
}

unsafe fn preguntar() -> Option<Vec<Monitor>> {
    let (mut np, mut nm) = (0, 0);
    if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) != ERROR_SUCCESS { return None; }
    let (mut caminos, mut modos) = (vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize], vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize]);
    if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, caminos.as_mut_ptr(), &mut nm, modos.as_mut_ptr(), None) != ERROR_SUCCESS { return None; }
    let mut vistos: Vec<String> = vec![];
    let mut l = vec![];
    for c in &caminos[..np as usize] {
        let cabeza = |tipo, tam: usize, id| DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: tipo, size: tam as u32, adapterId: c.targetInfo.adapterId, id };
        let mut s = DISPLAYCONFIG_SOURCE_DEVICE_NAME { header: cabeza(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(), c.sourceInfo.id), ..Default::default() };
        s.header.adapterId = c.sourceInfo.adapterId;
        if DisplayConfigGetDeviceInfo(&mut s.header) != 0 { continue; }
        // Dos pantallas con la misma imagen son una sola para el juego.
        let salida = texto(&s.viewGdiDeviceName);
        if vistos.contains(&salida) { continue; }
        let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        if !EnumDisplaySettingsW(PCWSTR(s.viewGdiDeviceName.as_ptr()), ENUM_CURRENT_SETTINGS, &mut d).as_bool() { continue; }
        let mut t = DISPLAYCONFIG_TARGET_DEVICE_NAME { header: cabeza(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(), c.targetInfo.id), ..Default::default() };
        if DisplayConfigGetDeviceInfo(&mut t.header) != 0 { continue; }
        let mut m = DISPLAYCONFIG_TARGET_PREFERRED_MODE { header: cabeza(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_PREFERRED_MODE, size_of::<DISPLAYCONFIG_TARGET_PREFERRED_MODE>(), c.targetInfo.id), ..Default::default() };
        let suya = if DisplayConfigGetDeviceInfo(&mut m.header) == 0 { (m.width, m.height) } else { (0, 0) };
        let escritorio = (d.dmPelsWidth, d.dmPelsHeight);
        // La suya se da en horizontal; si el escritorio esta girado, no se puede comparar.
        let area = |t: Tamano| t.0 as u64 * t.1 as u64;
        let maxima = if escritorio.0 >= escritorio.1 && area(suya) > area(escritorio) { suya } else { escritorio };
        let posicion = d.Anonymous1.Anonymous2.dmPosition;
        l.push(Monitor { id: texto(&t.monitorDevicePath), nombre: texto(&t.monitorFriendlyDeviceName), escritorio, maxima, principal: posicion.x == 0 && posicion.y == 0 });
        vistos.push(salida);
    }
    Some(l)
}

/// El elegido o, si no esta conectado, el principal.
pub fn elegido<'a>(l: &'a [Monitor], id: &str) -> &'a Monitor { l.iter().find(|m| !id.is_empty() && m.id.eq_ignore_ascii_case(id)).unwrap_or(&l[0]) }

// --- Formas de imagen ---

pub struct Forma { pub nombre: &'static str, proporcion: f64, tamanos: &'static [Tamano] }
/// Un monitor ultrawide no es 21:9 exacto: los hay de 2.33 a 2.4.
pub const FORMAS: [Forma; 4] = [
    Forma { nombre: "16:9", proporcion: 16.0 / 9.0, tamanos: &[(7680, 4320), (5120, 2880), (3840, 2160), (3200, 1800), (2880, 1620), (2560, 1440), (2048, 1152), (1920, 1080), (1600, 900), (1366, 768), (1280, 720)] },
    Forma { nombre: "16:10", proporcion: 1.6, tamanos: &[(7680, 4800), (3840, 2400), (3456, 2160), (3200, 2000), (3072, 1920), (2880, 1800), (2560, 1600), (1920, 1200), (1680, 1050), (1440, 900), (1280, 800)] },
    Forma { nombre: "21:9", proporcion: 64.0 / 27.0, tamanos: &[(5120, 2160), (3840, 1600), (3440, 1440), (2560, 1080), (1720, 720)] },
    Forma { nombre: "32:9", proporcion: 32.0 / 9.0, tamanos: &[(7680, 2160), (5120, 1440), (3840, 1080), (2560, 720), (1920, 540)] },
];

fn proporcion(t: Tamano) -> f64 { t.0 as f64 / t.1 as f64 }

/// La forma que mas se parece a la de ese tamano.
pub fn forma_de(t: Tamano) -> usize {
    let lejos = |f: &Forma| (proporcion(t) / f.proporcion).ln().abs();
    (0..FORMAS.len()).min_by(|&a, &b| lejos(&FORMAS[a]).total_cmp(&lejos(&FORMAS[b]))).unwrap()
}

/// Lo mas grande de esa forma que cabe en `t`. Si es la suya, la llena entera.
pub fn encajada(f: usize, t: Tamano) -> Tamano {
    let k = proporcion(t) / FORMAS[f].proporcion;
    if (0.97..=1.03).contains(&k) { return t; }
    let par = |x: f64| (x / 2.0).round() as u32 * 2;
    if k > 1.0 { (par(t.1 as f64 * FORMAS[f].proporcion), t.1) } else { (t.0, par(t.0 as f64 / FORMAS[f].proporcion)) }
}

/// La forma del monitor.
pub fn forma_auto(m: &Monitor) -> usize { forma_de(m.escritorio) }
/// Y la resolucion: la suya o, en otra forma, la que mejor lo llena.
pub fn auto(f: usize, m: &Monitor) -> Tamano { encajada(f, m.escritorio) }

/// Todas las resoluciones de esa forma, de mayor a menor, con las del monitor. Las que no le caben
/// tambien valen: el motor dibuja a ese tamano y lo reduce al mostrarlo.
pub fn resoluciones(f: usize, m: &Monitor) -> Vec<Tamano> {
    let mut l = FORMAS[f].tamanos.to_vec();
    l.extend([encajada(f, m.maxima), auto(f, m)]);
    l.sort_by(|a, b| b.cmp(a));
    l.dedup();
    l
}

/// Lo mas que se dibuja, en pixeles. El mismo que MAX_PICTURE en dolphin_runtime.cpp.
const DIBUJO_MAXIMO: f64 = 7680.0 * 4800.0;
/// A que tamano se dibuja esa imagen con esa escala.
pub fn dibujo(t: Tamano, escala: i32) -> Tamano {
    let k = (escala as f64 / 100.0).min((DIBUJO_MAXIMO / (t.0 as f64 * t.1 as f64)).sqrt());
    let k = |x: u32| (x as f64 * k).round() as u32;
    (k(t.0), k(t.1))
}

/// Cuanto hay que escalar para dibujar a esa altura en una imagen de esta otra.
pub fn escala_para(alto: u32, imagen: u32) -> i32 { ((alto as f64 * 100.0 / imagen as f64 / 5.0).round() as i32 * 5).clamp(50, 200) }

#[cfg(test)]
mod pruebas {
    use super::*;
    fn de(w: u32, h: u32) -> Monitor { Monitor { id: format!("{w}"), escritorio: (w, h), maxima: (w, h), ..Default::default() } }
    #[test]
    fn formas() {
        for (t, f) in [((1920, 1080), 0), ((1366, 768), 0), ((1920, 1200), 1), ((1680, 1050), 1), ((2560, 1080), 2), ((3440, 1440), 2), ((3840, 1600), 2), ((5120, 1440), 3), ((3840, 1080), 3), ((1280, 1024), 1)] {
            assert_eq!(forma_de(t), f, "{t:?}");
        }
    }
    #[test]
    fn listas() {
        // De un monitor a otro solo cambia cual es la automatica; las comerciales salen todas.
        let bajado = Monitor { maxima: (3840, 2160), ..de(1920, 1080) };
        for m in [de(1920, 1080), de(1366, 768), de(2560, 1440), de(2560, 1600), de(3440, 1440), de(3840, 1600), de(5120, 1440), de(1280, 1024), de(1080, 1920), bajado] {
            for f in 0..FORMAS.len() {
                let l = resoluciones(f, &m);
                assert!(FORMAS[f].tamanos.iter().all(|t| l.contains(t)) && l.contains(&auto(f, &m)), "{l:?}");
                assert!(l.windows(2).all(|p| p[0] > p[1]), "{l:?}");
                assert!(l.iter().all(|t| (proporcion(*t) / FORMAS[f].proporcion - 1.0).abs() < 0.03), "{l:?}");
            }
        }
    }
    #[test]
    fn automaticas() {
        for (t, f) in [((1920, 1080), 0), ((2560, 1440), 0), ((3840, 2160), 0), ((2560, 1600), 1), ((2560, 1080), 2), ((3440, 1440), 2), ((3840, 1600), 2), ((5120, 1440), 3)] {
            let m = de(t.0, t.1);
            assert_eq!((forma_auto(&m), auto(f, &m)), (f, t));
        }
        // En otra forma, la que llena el monitor.
        let full = de(1920, 1080);
        assert_eq!([1, 2, 3].map(|f| auto(f, &full)), [(1728, 1080), (1920, 810), (1920, 540)]);
        assert_eq!(auto(0, &de(3440, 1440)), (2560, 1440));
    }
    #[test]
    fn tope() {
        assert_eq!(dibujo((1920, 1080), 200), (3840, 2160));
        assert_eq!(dibujo((7680, 4320), 100), (7680, 4320));
        assert_eq!(dibujo((7680, 4800), 200), (7680, 4800));
        assert_eq!(dibujo((3840, 2160), 200), (7680, 4320));
        for f in FORMAS { for t in f.tamanos { let (w, h) = dibujo(*t, 200); assert!(w <= 16384 && w as f64 * h as f64 <= DIBUJO_MAXIMO * 1.001); } }
    }
    #[test]
    fn monitor_ausente() {
        let l = [de(1920, 1080), de(3440, 1440)];
        assert_eq!(elegido(&l, "3440").escritorio, (3440, 1440));
        assert_eq!(elegido(&l, "otro"), &l[0]);
        assert_eq!(elegido(&l, ""), &l[0]);
    }
    #[test]
    fn escala() {
        assert_eq!(escala_para(2160, 1080), 200);
        assert_eq!(escala_para(4320, 1080), 200);
        assert_eq!(escala_para(1440, 1080), 135);
        assert_eq!(escala_para(480, 1080), 50);
    }
}
