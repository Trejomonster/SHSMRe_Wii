//! La ventana: recibe el raton, el teclado y los avisos de los hilos, y decide cuando hay que pintar.
//! Si nada cambia no se pinta nada; el fondo y la nieve solo se mueven con la ventana delante y sin el juego abierto.

use crate::{
    actualizar,
    canal::{Aviso, Canal, WM_AVISO},
    construir,
    dibujo::*,
    fondo::{velo, Fondo},
    frase,
    interfaz::{lateral, Accion, Actualiza, Escrito, Estado, Linea, Pagina, Ui, Zona, PIE, POMO},
    juego, pantalla, perfil,
    perfil::{Ajustes, Barra},
    rutas::Rutas,
    salidas::{self, Eleccion},
    sistema, teclado,
    textos::{Frase, IDIOMAS},
};
use std::{
    cell::RefCell,
    path::PathBuf,
    sync::mpsc::{channel, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::{w, Interface, Result as Win, BOOL, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Direct2D::*, Dwm::*, Gdi::*},
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};

const RELOJ: usize = 1;
const APARATOS: usize = 2;
const TAPADA: usize = 3;
const COPOS: usize = 85;

struct Capas {
    rt: ID2D1HwndRenderTarget,
    logo: ID2D1Bitmap,
    velos: Option<([ID2D1Bitmap; 2], ID2D1BitmapRenderTarget)>, // el de Inicio y el de las demas, y el lienzo del fondo desenfocado
    ui: Option<ID2D1Bitmap>,
}

struct Copo { x: f32, y: f32, r: f32, vx: f32, vy: f32, a: f32 }

struct Ventana {
    h: HWND,
    r: Rutas,
    d: Dibujo,
    capas: Option<Capas>,
    e: Estado,
    zonas: Vec<Zona>,
    contenido: f32,
    cristales: Vec<(Rect, f32)>,
    copos: Vec<Copo>,
    fondo: Fondo,
    dentro: f32, // 0 en Inicio y 1 en las demas paginas, con su paso intermedio
    lado: f32, // donde empieza el fondo: sigue al ancho del menu
    inicio: Instant,
    anterior: Instant,
    cambio: Instant, // de pagina, para que entre con suavidad
    reloj: bool,
    delante: bool,
    pulsada: Option<Accion>,
    arrastra: Option<(Barra, f32, f32)>, // la barra que se mueve, donde empieza y lo que mide
    y_jugar: bool, // se pidio "preparar y jugar"
    relanzar: Option<PathBuf>, // el launcher ya actualizado, que se abre al cerrar este
    tx: Sender<Aviso>,
    rx: Receiver<Aviso>,
}

thread_local!(static V: RefCell<Option<Ventana>> = const { RefCell::new(None) });

/// Mira la copia guardada en un hilo aparte.
fn mirar(c: &Canal, ruta: PathBuf) {
    let c = c.clone();
    thread::spawn(move || c.mandar(Aviso::Copia(juego::verificar(&ruta))));
}

pub fn abrir(r: Rutas, pagina: Pagina, foto: Option<usize>) -> Win<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let clase = w!("ShatteredMemoriesWiiLauncher");
        // Si esta carpeta ya tiene su launcher abierto, se trae delante en vez de abrir otro.
        let titulo = windows::core::HSTRING::from("SHSMRe | Wii");
        let marca = juego::sha256(r.raiz.to_string_lossy().to_lowercase().as_bytes());
        let nombre = windows::core::HSTRING::from(format!("Local\\SHSMWii-{}", &marca[..16]));
        let candado = windows::Win32::System::Threading::CreateMutexW(None, false, &nombre);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(h) = FindWindowW(clase, &titulo) {
                if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
                let _ = SetForegroundWindow(h);
            }
            return Ok(());
        }

        let modulo: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(mensajes),
            hInstance: modulo,
            hIcon: LoadIconW(Some(modulo), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: CreateSolidBrush(COLORREF(0x110b07)),
            lpszClassName: clase,
            ..Default::default()
        });
        let ppp = GetDpiForSystem() as i32;
        let area = { let mut a = RECT::default(); let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut a as *mut _ as _), Default::default()); a };
        let (w, h) = ((1240 * ppp / 96).min(area.right - area.left), (780 * ppp / 96).min(area.bottom - area.top));
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), clase, &titulo, WS_OVERLAPPEDWINDOW, area.left + (area.right - area.left - w) / 2, area.top + (area.bottom - area.top - h) / 2, w, h, None, None, Some(modulo), None)?;
        let oscuro = BOOL(1);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &oscuro as *const _ as _, 4);
        DragAcceptFiles(hwnd, true);

        let idioma = crate::idioma();
        let _ = perfil::idioma_al_juego(&r);
        let (tx, rx) = channel();
        let mut azar = 0x2545F491u32;
        let mut n = || { azar ^= azar << 13; azar ^= azar >> 17; azar ^= azar << 5; azar as f32 / u32::MAX as f32 };
        let copos = (0..COPOS).map(|_| Copo { x: n(), y: n(), r: 0.9 + n() * 2.2, vy: 0.0006 + n() * 0.0014, vx: -0.00025 + n() * 0.0005, a: 0.20 + n() * 0.55 }).collect();
        let equipo = sistema::equipo();
        let e = Estado {
            idioma, pagina, plegado: perfil::dato(&r, "sidebar_collapsed").as_deref() == Some("true"), menu: None,
            ajustes: Ajustes::leer(&r, &equipo.monitores), sucio: false, escucha: None, escribe: None, origen: perfil::dato(&r, "game_copy").map(PathBuf::from).filter(|c| juego::es_wbfs(c)), copia: None, mirando: false,
            extraido: false, construido: false, novedad: false, obra: None, etapa: 0, tanto: 0.0, terminadas: 0, que: None, detalle: String::new(), registro: vec![],
            jugando: false, aviso: None, equipo, sobre: None, foco: None, scroll: 0.0, scroll_registro: 0.0,
            act: Actualiza { puede: actualizar::disponible(&r), ..Default::default() },
        };
        let ya = Instant::now();
        let mut v = Ventana { h: hwnd, r, d: Dibujo::nuevo()?, capas: None, e, zonas: vec![], contenido: 0.0, cristales: vec![], copos, fondo: Fondo::nuevo(foto), dentro: (pagina != Pagina::Inicio) as u8 as f32, lado: 0.0, inicio: ya, anterior: ya, cambio: ya - Duration::from_secs(1), reloj: false, delante: true, pulsada: None, arrastra: None, y_jugar: false, relanzar: None, tx, rx };
        v.lado = lateral(&v.e);
        v.refrescar();
        if v.e.act.puede {
            if actualizar::acabar(&v.r) { v.avisar(frase!(ActHecha, actualizar::VERSION), true); }
            v.buscar(false);
        }
        let c = v.canal();
        thread::spawn(move || c.mandar(Aviso::Vulkan(sistema::hay_vulkan())));
        V.with(|x| *x.borrow_mut() = Some(v));

        let _ = ShowWindow(hwnd, SW_SHOWDEFAULT);
        let _ = UpdateWindow(hwnd);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        if let Some(exe) = V.with(|x| x.borrow_mut().take()).and_then(|v| v.relanzar) {
            // Sin soltarlo, el nuevo creeria que esta carpeta ya tiene su launcher abierto.
            if let Ok(c) = candado { let _ = CloseHandle(c); }
            let _ = std::process::Command::new(&exe).current_dir(exe.parent().unwrap_or(&exe)).spawn();
        }
    }
    Ok(())
}

extern "system" fn mensajes(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let hecho = V.with(|x| {
        // Windows puede volver a llamar mientras se atiende otro mensaje: ese se deja en sus manos.
        let mut x = x.try_borrow_mut().ok()?;
        x.as_mut()?.mensaje(m, wp, lp)
    });
    match (hecho, m) {
        (Some(r), _) => r,
        (_, WM_DESTROY) => unsafe { PostQuitMessage(0); LRESULT(0) },
        _ => unsafe { DefWindowProcW(h, m, wp, lp) },
    }
}

impl Ventana {
    fn mensaje(&mut self, m: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let cero = Some(LRESULT(0));
        let raton = || { let k = self.escala(); ((lp.0 & 0xffff) as i16 as f32 / k, (lp.0 >> 16 & 0xffff) as i16 as f32 / k) };
        match m {
            WM_PAINT => {
                unsafe {
                    let mut p = PAINTSTRUCT::default();
                    BeginPaint(self.h, &mut p);
                    let _ = EndPaint(self.h, &p);
                }
                self.pintar();
                cero
            }
            WM_ERASEBKGND => Some(LRESULT(1)),
            WM_SIZE => {
                if wp.0 as u32 != SIZE_MINIMIZED {
                    let (w, h) = ((lp.0 & 0xffff) as u32, (lp.0 >> 16 & 0xffff) as u32);
                    if let Some(c) = &mut self.capas {
                        if unsafe { c.rt.Resize(&windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_U { width: w.max(1), height: h.max(1) }) }.is_err() { self.soltar(); } else { c.velos = None; }
                    }
                }
                self.cambiar();
                cero
            }
            WM_DPICHANGED => {
                let a = unsafe { &*(lp.0 as *const RECT) };
                self.soltar();
                let h = self.h;
                // Cambiar de tamano vuelve a llamar aqui: se deja para cuando esto termine.
                unsafe { let _ = SetWindowPos(h, None, a.left, a.top, a.right - a.left, a.bottom - a.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); }
                self.cambiar();
                cero
            }
            WM_GETMINMAXINFO => {
                let i = unsafe { &mut *(lp.0 as *mut MINMAXINFO) };
                let k = self.escala();
                i.ptMinTrackSize = POINT { x: (980.0 * k) as i32, y: (640.0 * k) as i32 };
                cero
            }
            WM_ACTIVATE => {
                self.delante = wp.0 & 0xffff != 0;
                if self.delante { self.refrescar(); } else { self.e.escucha = None; self.escrito(true); self.cambiar(); }
                self.poner_reloj();
                None
            }
            // Se ha conectado o quitado algo. La salida de sonido tarda un poco mas en aparecer.
            WM_DEVICECHANGE => { unsafe { SetTimer(Some(self.h), APARATOS, 800, None); } None }
            WM_TIMER if wp.0 == APARATOS => {
                unsafe { let _ = KillTimer(Some(self.h), APARATOS); }
                self.oir();
                cero
            }
            WM_TIMER if wp.0 == TAPADA => {
                unsafe { let _ = KillTimer(Some(self.h), TAPADA); let _ = InvalidateRect(Some(self.h), None, false); }
                cero
            }
            WM_TIMER => { self.paso(); cero }
            WM_MOUSEMOVE => {
                let (x, y) = raton();
                if let Some(b) = self.arrastra { self.deslizar(b, x); return cero; }
                unsafe { let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.h, dwHoverTime: 0 }); }
                let s = self.en(x, y);
                self.senalar(s);
                cero
            }
            WM_MOUSELEAVE => { self.senalar(None); cero }
            WM_CAPTURECHANGED => { self.arrastra = None; None }
            WM_DISPLAYCHANGE => { self.refrescar(); None }
            WM_SETCURSOR if lp.0 & 0xffff == HTCLIENT as isize => {
                unsafe { SetCursor(LoadCursorW(None, if self.e.sobre.is_some() { IDC_HAND } else { IDC_ARROW }).ok()); }
                Some(LRESULT(1))
            }
            WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN if self.e.escucha.is_some() => {
                self.elegida_tecla(Some(match m { WM_RBUTTONDOWN => "Click 1", WM_MBUTTONDOWN => "Click 2", _ if wp.0 >> 16 & 0xffff == 1 => "Click 3", _ => "Click 4" }));
                Some(LRESULT((m == WM_XBUTTONDOWN) as isize))
            }
            WM_LBUTTONDOWN => {
                let (x, y) = raton();
                // Encima de la que espera, el clic es la tecla nueva; en otro sitio, se deja como estaba.
                if let Some(f) = self.e.escucha {
                    if self.en(x, y) == Some(Accion::Tecla(f)) { self.elegida_tecla(Some("Click 0")); return cero; }
                    self.e.escucha = None;
                }
                self.escrito(true);
                self.pulsada = self.en(x, y);
                self.e.foco = None;
                unsafe { SetCapture(self.h); }
                if self.e.menu.is_some() && !self.zonas.iter().any(|z| z.r.dentro(x, y)) {
                    self.e.menu = None;
                    self.pulsada = None;
                }
                if let Some(Accion::Barra(b)) = self.pulsada {
                    if let Some(z) = self.zonas.iter().find(|z| z.a == Accion::Barra(b)) {
                        let q = (b, z.r.x, z.r.w);
                        self.arrastra = Some(q);
                        self.deslizar(q, x);
                    }
                }
                self.cambiar();
                cero
            }
            WM_LBUTTONUP => {
                let (x, y) = raton();
                self.arrastra = None;
                unsafe { let _ = ReleaseCapture(); }
                if let Some(a) = self.pulsada.take() {
                    if self.en(x, y) == Some(a) { self.hacer(a); }
                }
                cero
            }
            WM_MOUSEWHEEL => {
                let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: (lp.0 >> 16 & 0xffff) as i16 as i32 };
                unsafe { let _ = ScreenToClient(self.h, &mut p); }
                let k = self.escala();
                let d = (wp.0 >> 16) as i16 as f32 / 120.0 * 60.0;
                self.rueda(p.x as f32 / k, p.y as f32 / k, d);
                cero
            }
            WM_KEYDOWN | WM_SYSKEYDOWN if self.e.escucha.is_some() => {
                // La que se tenia pulsada de antes no cuenta, ni el Ctrl que manda Windows con AltGr.
                let altgr = wp.0 == VK_CONTROL.0 as usize && unsafe {
                    let mut s = MSG::default();
                    PeekMessageW(&mut s, Some(self.h), WM_KEYFIRST, WM_KEYLAST, PM_NOREMOVE).as_bool() && s.wParam.0 == VK_MENU.0 as usize && s.lParam.0 >> 24 & 1 == 1
                };
                if lp.0 >> 30 & 1 == 0 && !altgr { self.elegida_tecla(teclado::tecla_de(lp.0)); }
                cero
            }
            WM_KEYDOWN => { self.tecla(VIRTUAL_KEY(wp.0 as u16)); cero }
            WM_DROPFILES => {
                let d = HDROP(wp.0 as _);
                let mut b = vec![0u16; 1024];
                let n = unsafe { DragQueryFileW(d, 0, Some(&mut b)) } as usize;
                unsafe { DragFinish(d) };
                if n > 0 && !self.e.ocupado() && !self.e.act.abierta { self.elegida(PathBuf::from(String::from_utf16_lossy(&b[..n]))); }
                cero
            }
            WM_AVISO => {
                while let Ok(a) = self.rx.try_recv() { self.atender(a); }
                self.cambiar();
                cero
            }
            WM_CLOSE => {
                for o in [&self.e.obra, &self.e.act.bajando].into_iter().flatten() { o.cancelar(); }
                None
            }
            _ => None,
        }
    }

    fn escala(&self) -> f32 { unsafe { GetDpiForWindow(self.h) as f32 / 96.0 } }
    fn tamano(&self) -> (f32, f32) {
        let mut r = RECT::default();
        unsafe { let _ = GetClientRect(self.h, &mut r); }
        (r.right as f32 / self.escala(), r.bottom as f32 / self.escala())
    }

    /// La zona de encima manda, aunque no se pueda pulsar.
    fn en(&self, x: f32, y: f32) -> Option<Accion> {
        self.zonas.iter().rev().find(|z| z.r.dentro(x, y)).filter(|z| z.activa && z.a != Accion::Nada).map(|z| z.a)
    }

    fn senalar(&mut self, s: Option<Accion>) {
        if s != self.e.sobre { self.e.sobre = s; self.cambiar(); }
    }

    /// Algo se ve distinto: se rehace la capa de la interfaz.
    fn cambiar(&mut self) {
        if let Some(c) = &mut self.capas { c.ui = None; }
        self.poner_reloj();
        unsafe { let _ = InvalidateRect(Some(self.h), None, false); }
    }

    // --- Reloj ---

    fn entrando(&self) -> bool { self.cambio.elapsed() < Duration::from_millis(180) }

    fn se_mueve(&self) -> bool { self.e.ajustes.nieve && self.delante && !self.e.ocupado() }

    fn destino(&self) -> f32 { (self.e.pagina != Pagina::Inicio) as u8 as f32 }

    fn poner_reloj(&mut self) {
        let visible = unsafe { !IsIconic(self.h).as_bool() };
        let hace_falta = visible && (self.se_mueve() || self.entrando() || self.dentro != self.destino() || self.lado != lateral(&self.e)) || self.e.aviso.is_some();
        if hace_falta != self.reloj {
            self.reloj = hace_falta;
            self.anterior = Instant::now();
            unsafe { if hace_falta { SetTimer(Some(self.h), RELOJ, 31, None); } else { let _ = KillTimer(Some(self.h), RELOJ); } }
        }
    }

    fn paso(&mut self) {
        if self.e.aviso.as_ref().is_some_and(|a| a.2.elapsed() > Duration::from_millis(if a.1 { 3200 } else { 6500 })) {
            self.e.aviso = None;
            self.cambiar();
        }
        // La velocidad de la nieve no depende de cuantas veces se pinte.
        let segundos = self.anterior.elapsed().as_secs_f32().min(0.1);
        let k = segundos * 60.0;
        self.anterior = Instant::now();
        let falta = self.destino() - self.dentro;
        self.dentro += falta.clamp(-segundos / 0.45, segundos / 0.45);
        let falta = lateral(&self.e) - self.lado;
        self.lado = if falta.abs() < 0.3 { lateral(&self.e) } else { self.lado + falta * (segundos * 9.0).min(1.0) };
        if self.se_mueve() {
            self.fondo.paso(segundos);
            for f in &mut self.copos {
                f.x += f.vx * k;
                f.y += f.vy * k;
                if f.y > 1.0 { f.y = -0.02; f.x = (f.x * 7.31 + 0.137).fract(); }
                if f.x < 0.0 { f.x = 1.0 } else if f.x > 1.0 { f.x = 0.0 }
            }
        }
        self.poner_reloj();
        unsafe { let _ = InvalidateRect(Some(self.h), None, false); }
    }

    // --- Pintar ---

    /// Lo que esta en la grafica ya no vale.
    fn soltar(&mut self) {
        self.capas = None;
        self.fondo.soltar();
    }

    fn pintar(&mut self) {
        if unsafe { IsIconic(self.h).as_bool() } { return; }
        // Si la grafica se reinicia, se vuelve a crear todo.
        if self.cuadro().is_err() {
            self.soltar();
            unsafe { let _ = InvalidateRect(Some(self.h), None, false); }
        }
    }

    fn cuadro(&mut self) -> Win<()> {
        let (w, h) = self.tamano();
        if self.capas.is_none() {
            let mut r = RECT::default();
            unsafe { GetClientRect(self.h, &mut r)?; }
            let rt = self.d.ventana(self.h, r.right.max(1) as u32, r.bottom.max(1) as u32, self.escala() * 96.0)?;
            self.capas = Some(Capas {
                logo: self.d.imagen(&rt, include_bytes!("../assets/game_logo.png"), 0)?,
                velos: None, ui: None, rt,
            });
        }
        let c = self.capas.as_mut().unwrap();
        let p = Pintor { d: &self.d, t: c.rt.cast()? };
        let inicio = self.e.pagina == Pagina::Inicio;
        let k = unsafe { let mut x = 0.0; let mut y = 0.0; c.rt.GetDpi(&mut x, &mut y); x / 96.0 };
        self.fondo.cargar(&p.t, (w - self.lado) * k, h * k)?;
        if c.velos.is_none() {
            c.velos = Some(([p.capa(|p| velo(p, w, h, true))?, p.capa(|p| velo(p, w, h, false))?], p.pequeno(w, h, 5.0)?));
        }
        if c.ui.is_none() {
            let (mut zonas, mut alto) = (vec![], 0.0);
            c.ui = Some(p.capa(|p| (zonas, alto, self.cristales) = Ui::nueva(p, &self.e, Some(&c.logo), w, h).pintar())?);
            self.zonas = zonas;
            self.contenido = alto;
            // Si la pagina ya no es tan larga, no puede quedar desplazada de mas.
            let tope = (alto - (h - PIE)).max(0.0);
            if !inicio && self.e.scroll > tope {
                self.e.scroll = tope;
                c.ui = Some(p.capa(|p| (self.zonas, self.contenido, self.cristales) = Ui::nueva(p, &self.e, None, w, h).pintar())?);
            }
        }
        let (velos, vaho) = c.velos.as_ref().unwrap();
        let todo = rect(0.0, 0.0, w, h);
        let d = self.dentro * self.dentro * (3.0 - 2.0 * self.dentro);
        let escena = |p: &Pintor, borrosa| {
            self.fondo.pintar(p, self.lado, w, h, borrosa);
            for (v, a) in velos.iter().zip([1.0 - d, d]) { if a > 0.0 { p.mapa(v, todo, None, a); } }
        };
        // Lo que se ve detras de los cristales, y fuera de Inicio un poco en todo lo demas.
        let vaho = unsafe {
            vaho.BeginDraw();
            escena(&Pintor { d: &self.d, t: vaho.cast()? }, true);
            vaho.EndDraw(None, None)?;
            vaho.GetBitmap()?
        };
        unsafe { c.rt.BeginDraw(); }
        escena(&p, false);
        if d > 0.0 { p.mapa(&vaho, todo, None, 0.6 * d); }
        if self.e.ajustes.nieve {
            for f in &self.copos { p.circulo(f.x * w, f.y * h, f.r, c_nieve(f.a)); }
        }
        let ui = c.ui.as_ref().unwrap();
        // El boton grande va encima de todo, menos de la ventana de actualizar.
        let tapado = self.e.act.abierta;
        if inicio && tapado { Ui::boton_inicio(&p, &self.e, w, h, 0.0); }
        let t = self.cambio.elapsed().as_secs_f32() / 0.18;
        let entra = t < 1.0 && !tapado;
        let lado = lateral(&self.e);
        p.cristales(&vaho, self.cristales.iter().map(|&(r, radio)| (r, radio, if entra && r.x >= lado && (inicio || r.y < h - PIE) { t } else { 1.0 })));
        if entra {
            // El centro entra con un fundido corto; el marco no se mueve.
            let x = lado;
            let centro = rect(x, 0.0, w - x, if inicio { h } else { h - PIE });
            p.mapa(ui, rect(centro.x, 4.0 * (1.0 - t), centro.w, centro.h), Some(centro), t);
            let barra = rect(0.0, 0.0, x, h);
            p.mapa(ui, barra, Some(barra), 1.0);
            if !inicio { let pie = rect(x, h - PIE, w - x, PIE); p.mapa(ui, pie, Some(pie), 1.0); }
        } else {
            p.mapa(ui, rect(0.0, 0.0, w, h), None, 1.0);
        }
        if inicio && !tapado { Ui::boton_inicio(&p, &self.e, w, h, self.inicio.elapsed().as_secs_f32()); }
        unsafe {
            c.rt.EndDraw(None, None)?;
            // Detras de otra ventana, lo pintado se pierde: se repite hasta que se vea.
            if c.rt.CheckWindowState().contains(D2D1_WINDOW_STATE_OCCLUDED) { SetTimer(Some(self.h), TAPADA, 300, None); }
        }
        Ok(())
    }

    // --- Acciones ---

    fn canal(&self) -> Canal { Canal::nuevo(self.tx.clone(), self.h.0 as isize) }

    /// Vuelve a mirar por donde se puede oir. Un menu abierto apunta a la lista vieja.
    fn oir(&mut self) {
        let l = salidas::lista();
        if l == self.e.equipo.salidas { return; }
        self.e.equipo.salidas = l;
        if self.e.pagina == Pagina::Audio { self.e.menu = None; }
        self.cambiar();
    }

    /// Vuelve a mirar en que punto esta todo: los archivos pueden haber cambiado fuera.
    fn refrescar(&mut self) {
        if self.e.obra.is_some() { return; }
        self.e.extraido = juego::extraido(&self.r);
        self.e.construido = construir::construido(&self.r);
        self.e.novedad = construir::novedad(&self.r);
        self.e.equipo.monitor = sistema::monitor();
        self.e.equipo.monitores = pantalla::monitores();
        self.oir();
        if !self.e.sucio { self.e.ajustes = Ajustes::leer(&self.r, &self.e.equipo.monitores); }
        if !self.e.listo() && self.e.origen.as_ref().is_some_and(|o| !o.exists()) {
            self.e.origen = None;
            self.e.copia = None;
        }
        if self.e.copia.is_none() && !self.e.mirando {
            if let Some(f) = self.fuente() {
                self.e.mirando = true;
                mirar(&self.canal(), f);
            }
        }
        self.cambiar();
    }

    /// La copia con la que se trabaja: la elegida o, si ya no esta, la que se extrajo de ella.
    fn fuente(&self) -> Option<PathBuf> {
        self.e.origen.clone().filter(|o| juego::es_wbfs(o) && o.exists()).or_else(|| self.e.extraido.then(|| self.r.a(self.r.juego)))
    }

    fn avisar(&mut self, f: Frase, bien: bool) {
        self.e.aviso = Some((f, bien, Instant::now()));
        self.cambiar();
    }
    fn resultado(&mut self, r: Result<(), Frase>, bien: Option<Frase>) {
        match (r, bien) {
            (Err(f), _) => self.avisar(f, false),
            (Ok(()), Some(f)) => self.avisar(f, true),
            _ => {}
        }
    }

    fn ir(&mut self, p: Pagina) {
        if self.e.pagina != p {
            self.e.pagina = p;
            self.e.escucha = None;
            self.e.scroll = 0.0;
            self.cambio = Instant::now();
        }
        self.cambiar();
    }

    /// Llega la tecla nueva de la funcion que la esperaba. Esc la deja como estaba, salvo en Pausa.
    fn elegida_tecla(&mut self, tecla: Option<&'static str>) {
        let Some(f) = self.e.escucha else { return };
        let Some(tecla) = tecla else { return self.avisar(frase!(TeclaNo), false) };
        self.e.escucha = None;
        if tecla == "ESCAPE" && f != teclado::PAUSA { return self.cambiar(); }
        let antes = self.e.ajustes.teclas;
        if let Some(otra) = self.e.ajustes.teclas.poner(f, tecla) {
            let (i, suya) = (self.e.idioma, self.e.ajustes.teclas.0[otra]);
            let cual = crate::textos::t(i, teclado::FUNCIONES[otra].2);
            if suya == "ESCAPE" {
                // Esc solo puede ser de Pausa.
                self.e.ajustes.teclas = antes;
                return self.avisar(frase!(TeclaPausa, cual), false);
            }
            self.avisar(frase!(TeclaCambiada, cual, teclado::nombre(suya, i)), true);
        }
        if self.e.ajustes.teclas != antes { self.e.sucio = true; }
        self.cambiar();
    }

    fn elegida(&mut self, ruta: PathBuf) {
        if self.e.pagina == Pagina::Inicio { self.ir(Pagina::Configuracion); }
        self.e.mirando = juego::es_wbfs(&ruta);
        self.e.origen = self.e.mirando.then(|| ruta.clone());
        if self.e.mirando {
            self.e.copia = None;
            mirar(&self.canal(), ruta);
        } else {
            self.e.copia = Some(juego::Informe { ruta, bien: false, resumen: frase!(SoloWbfs), pruebas: vec![] });
        }
        self.cambiar();
    }

    fn atender(&mut self, a: Aviso) {
        match a {
            Aviso::Elegida(Some(r)) => self.elegida(r),
            Aviso::Elegida(None) => {}
            Aviso::Vulkan(si) => { self.e.equipo.vulkan = si; self.cambiar(); }
            Aviso::Copia(i) => {
                // Si entretanto se eligio otra, este resultado ya no interesa.
                if self.e.origen.as_ref().is_some_and(|o| *o != i.ruta && o.exists()) { return; }
                let nueva = self.e.origen.as_ref() == Some(&i.ruta);
                self.e.mirando = false;
                if nueva && i.bien { let _ = perfil::propio(&self.r, &[("game_copy", &i.ruta.to_string_lossy())]); }
                if nueva && self.e.obra.is_none() && self.inicio.elapsed() > Duration::from_secs(2) {
                    if i.bien { self.avisar(frase!(VerificadoBien), true) } else { self.avisar(i.resumen.clone(), false) }
                }
                self.e.copia = Some(i);
            }
            Aviso::Avance(etapa, tanto, que, detalle) => {
                self.e.terminadas = if tanto >= 100.0 { etapa + 1 } else { etapa };
                (self.e.etapa, self.e.tanto, self.e.que, self.e.detalle) = (etapa, tanto, Some(que), detalle);
            }
            Aviso::Linea(f) => self.linea(Linea::Texto(f)),
            Aviso::Salida(s) => self.linea(Linea::Salida(s)),
            Aviso::FinObra(r) => {
                self.e.obra = None;
                self.e.detalle.clear();
                let f = match &r { Ok(()) => frase!(TodoListo), Err(f) => f.clone() };
                if r.is_err() { self.linea(Linea::Texto(f.clone())); self.e.tanto = 0.0; }
                self.e.que = Some(f.clone());
                self.refrescar();
                self.avisar(f, r.is_ok());
                let jugar = std::mem::take(&mut self.y_jugar) && r.is_ok();
                if jugar && self.delante && self.e.listo() {
                    self.jugar();
                } else if !self.delante {
                    // La obra dura unos minutos: si se esta en otra cosa, parpadea en la barra de tareas.
                    let i = FLASHWINFO { cbSize: size_of::<FLASHWINFO>() as u32, hwnd: self.h, dwFlags: FLASHW_TRAY | FLASHW_TIMERNOFG, uCount: 3, dwTimeout: 0 };
                    unsafe { let _ = FlashWindowEx(&i); }
                }
            }
            Aviso::FinJuego(r) => {
                self.e.jugando = false;
                self.refrescar();
                self.resultado(r, None);
            }
            Aviso::Actualizacion(r, pedida) => {
                self.e.act.buscando = false;
                match r {
                    Ok(Some(n)) => {
                        self.e.act.nueva = Some(n);
                        // La busqueda del principio no interrumpe si ya se esta con otra cosa.
                        if !self.e.ocupado() && self.e.escucha.is_none() && self.e.escribe.is_none() { self.ver_actualizacion(); }
                    }
                    Ok(None) => {
                        self.e.act.nueva = None;
                        if pedida { self.avisar(frase!(ActUltima, actualizar::VERSION), true); }
                    }
                    Err(f) => if pedida { self.avisar(f, false); },
                }
            }
            Aviso::Bajada(tanto, detalle) => (self.e.act.tanto, self.e.act.detalle) = (tanto, detalle),
            Aviso::FinBajada(r) => {
                self.e.act.bajando = None;
                match r {
                    Ok(exe) => {
                        if self.e.sucio { let _ = self.e.ajustes.guardar(&self.r); }
                        self.relanzar = Some(exe);
                        unsafe { let _ = PostMessageW(Some(self.h), WM_CLOSE, WPARAM(0), LPARAM(0)); }
                    }
                    Err(f) => self.avisar(f, false),
                }
            }
        }
    }

    // --- Actualizaciones del launcher ---

    fn buscar(&mut self, pedida: bool) {
        if self.e.act.buscando { return; }
        self.e.act.buscando = true;
        let (c, i) = (self.canal(), IDIOMAS[self.e.idioma].0);
        thread::spawn(move || c.mandar(Aviso::Actualizacion(actualizar::buscar(i), pedida)));
    }

    fn ver_actualizacion(&mut self) {
        (self.e.menu, self.e.foco, self.e.sobre, self.pulsada, self.arrastra) = (None, None, None, None, None);
        (self.e.act.abierta, self.e.act.scroll, self.e.aviso) = (true, 0.0, None);
    }

    fn actualizar(&mut self) {
        let Some(n) = self.e.act.nueva.clone().filter(|_| !self.e.ocupado()) else { return };
        // En la carpeta del proyecto no hay paquete que cambiar.
        if self.r.desarrollo { return sistema::abrir(actualizar::PAGINA.as_ref()); }
        let (c, r) = (self.canal(), self.r.clone());
        (self.e.act.tanto, self.e.act.detalle, self.e.aviso) = (0.0, Some(String::new()), None);
        self.e.act.bajando = Some(c.clone());
        thread::spawn(move || { let fin = actualizar::actualizar(&r, &n, &c); c.mandar(Aviso::FinBajada(fin)); });
    }

    fn linea(&mut self, l: Linea) {
        if self.e.registro.len() >= 400 { self.e.registro.remove(0); }
        self.e.registro.push(l);
        self.e.scroll_registro = 0.0;
    }

    fn preparar(&mut self, desde_cero: bool) {
        if self.e.ocupado() { return; }
        let Some(f) = self.fuente() else {
            self.avisar(frase!(VerificaAntes), false);
            return self.ir(Pagina::Configuracion);
        };
        let c = self.canal();
        self.y_jugar = false;
        self.e.registro.clear();
        (self.e.etapa, self.e.tanto, self.e.terminadas) = (0, 0.0, 0);
        self.e.obra = Some(c.clone());
        self.ir(Pagina::Construir);
        let r = self.r.clone();
        thread::spawn(move || {
            let fin = construir::preparar(&r, &f, desde_cero, &c);
            c.mandar(Aviso::FinObra(fin));
        });
    }

    fn jugar(&mut self) {
        if self.e.ocupado() { return; }
        // Se vuelve a comprobar justo antes: sin la copia y lo construido con ella, no se abre.
        self.refrescar();
        if !self.e.listo() {
            if self.e.copia_buena() { self.preparar(false); self.y_jugar = true; return; }
            self.avisar(frase!(VerificaAntes), false);
            return self.ir(Pagina::Configuracion);
        }
        if !self.e.equipo.vulkan {
            // Puede que ya hayan instalado el controlador.
            self.e.equipo.vulkan = sistema::hay_vulkan();
            if !self.e.equipo.vulkan { return self.avisar(frase!(SinVulkan), false); }
        }
        // Una version nueva puede traer solo controles, iconos o ajustes: se ponen aqui, sin recompilar.
        if perfil::pendiente(&self.r) {
            if let Err(f) = perfil::instalar(&self.r) { return self.avisar(f, false); }
        }
        if let Err(f) = self.e.ajustes.guardar(&self.r) { return self.avisar(f, false); }
        self.e.sucio = false;
        match sistema::jugar(&self.r, self.e.ajustes.consola, &self.canal()) {
            Ok(()) => self.e.jugando = true,
            Err(f) => self.avisar(f, false),
        }
        self.cambiar();
    }

    fn elegir(&self) {
        // En su propio hilo: mientras se elige, esta ventana sigue pintandose.
        let (h, i, c) = (self.h.0 as isize, self.e.idioma, self.canal());
        thread::spawn(move || {
            unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
            c.mandar(Aviso::Elegida(sistema::elegir(HWND(h as _), i)));
        });
    }

    fn hacer(&mut self, a: Accion) {
        let antes = self.e.ajustes.clone();
        if !matches!(a, Accion::Abrir(_)) { self.e.menu = None; }
        self.e.escucha = None;
        match a {
            Accion::Nada => {}
            Accion::Ir(p) => self.ir(p),
            Accion::ConfigJuego => self.ir(Pagina::Configuracion),
            Accion::Lateral => {
                self.e.plegado = !self.e.plegado;
                let _ = perfil::propio(&self.r, &[("sidebar_collapsed", if self.e.plegado { "true" } else { "false" })]);
            }
            Accion::Abrir(m) => self.e.menu = if self.e.menu == Some(m) { None } else { Some(m) },
            Accion::Idioma(i) => {
                self.e.idioma = i;
                crate::poner_idioma(i);
                let r = perfil::propio(&self.r, &[("language", IDIOMAS[i].0)]).and_then(|_| perfil::idioma_al_juego(&self.r));
                self.resultado(r, None);
            }
            Accion::Monitor(i) => self.e.ajustes.poner_monitor(&self.e.equipo.monitores, i),
            Accion::Forma(f) => self.e.ajustes.poner_forma(&self.e.equipo.monitores, f),
            Accion::Resolucion(t) => self.e.ajustes.resolucion = t,
            Accion::Salida(i) => self.e.ajustes.salida = self.elegida_salida(i),
            Accion::SalidaMando(i) => self.e.ajustes.salida_mando = self.elegida_salida(i),
            Accion::Barra(_) => {}
            Accion::Numero(b) => {
                self.e.foco = Some(a);
                self.e.escribe = Some(Escrito { b, texto: self.e.ajustes.barra(b).to_string(), empezado: false });
            }
            Accion::Completa(b) => self.e.ajustes.completa = b,
            Accion::Vsync(b) => self.e.ajustes.vsync = b,
            Accion::Filtro(b) => self.e.ajustes.filtro = b,
            Accion::Suavizado(b) => self.e.ajustes.suavizado = b,
            Accion::Barras(b) => self.e.ajustes.barras = b,
            Accion::OcultarRaton(b) => self.e.ajustes.ocultar_raton = b,
            Accion::OcultarMando(b) => self.e.ajustes.ocultar_mando = b,
            Accion::RatonCamara(b) => self.e.ajustes.raton_camara = b,
            Accion::Luz(b) => self.e.ajustes.luz = b,
            Accion::Nieve(b) => self.e.ajustes.nieve = b,
            Accion::Consola(b) => self.e.ajustes.consola = b,
            Accion::Intro(i, b) => self.e.ajustes.intros[i] = b,
            Accion::Tecla(f) => (self.e.escucha, self.e.aviso) = (Some(f), None),
            Accion::TeclasDeFabrica => (self.e.ajustes.teclas, self.e.aviso) = (Default::default(), None),
            Accion::Guardar | Accion::Restablecer => {
                if a == Accion::Restablecer { self.e.ajustes = Ajustes::nuevos(&self.e.equipo.monitores); }
                let r = self.e.ajustes.guardar(&self.r);
                self.e.sucio = r.is_err();
                self.resultado(r, Some(if a == Accion::Guardar { frase!(Guardados) } else { frase!(Restablecidos) }));
                return self.cambiar();
            }
            Accion::Imagen => self.elegir(),
            Accion::Preparar => self.preparar(false),
            Accion::DesdeCero => self.preparar(true),
            Accion::Cancelar => if let Some(o) = &self.e.obra { o.cancelar(); },
            Accion::Jugar | Accion::JugarInicio => self.jugar(),
            Accion::Atajo => match sistema::atajo() {
                Ok(()) => self.avisar(frase!(AtajoBien), true),
                Err(_) => self.avisar(frase!(AtajoMal), false),
            },
            Accion::VerJuego => self.ver(self.r.a(self.r.modulo)),
            Accion::VerPartidas => self.ver(self.r.a(self.r.usuario)),
            Accion::VerRegistro => self.ver(self.r.registro()),
            // Se vuelve a preguntar siempre: puede haber salido otra desde entonces.
            Accion::Actualizaciones => self.buscar(true),
            Accion::ActualizarAhora => self.actualizar(),
            Accion::ActualizarLuego => self.e.act.abierta = false,
            Accion::ActualizarCancelar => if let Some(c) = &self.e.act.bajando { c.cancelar(); },
        }
        if self.e.ajustes != antes && !self.e.jugando { self.e.sucio = true; }
        self.cambiar();
    }

    fn elegida_salida(&self, i: Option<usize>) -> Eleccion {
        i.map_or(Eleccion::default(), |i| { let s = &self.e.equipo.salidas[i]; Eleccion { id: s.id.clone(), nombre: s.nombre.clone() } })
    }

    /// Lleva la barra a donde esta el raton.
    fn deslizar(&mut self, (b, x0, w): (Barra, f32, f32), x: f32) {
        let (a, z, ..) = b.limites();
        let k = ((x - x0 - POMO) / (w - 2.0 * POMO)).clamp(0.0, 1.0);
        self.poner_barra(b, b.encajar(a as f32 + k * (z - a) as f32));
    }
    fn poner_barra(&mut self, b: Barra, v: i32) {
        if self.e.ajustes.barra(b) == v { return; }
        self.e.ajustes.poner_barra(b, v);
        if !self.e.jugando { self.e.sucio = true; }
        self.cambiar();
    }

    /// Acaba de escribirse un numero: se queda el permitido mas cercano, o el que habia.
    fn escrito(&mut self, vale: bool) {
        let Some(q) = self.e.escribe.take() else { return };
        if let (true, Ok(v)) = (vale, q.texto.parse::<f32>()) { self.poner_barra(q.b, q.b.encajar(v)); }
        self.cambiar();
    }

    /// Las teclas de la casilla en la que se escribe. Las demas siguen su camino.
    fn escribir_numero(&mut self, k: VIRTUAL_KEY) -> bool {
        let digito = match k.0 { v @ 0x30..=0x39 => Some(v - 0x30), v @ 0x60..=0x69 => Some(v - 0x60), _ => None };
        if let (Some(_), None, Some(Accion::Numero(b))) = (digito, &self.e.escribe, self.e.foco) {
            self.e.escribe = Some(Escrito { b, texto: String::new(), empezado: true });
        }
        let Some(q) = &mut self.e.escribe else { return false };
        match (digito, k) {
            (Some(d), _) => {
                if !q.empezado { q.texto.clear(); }
                if q.texto.len() < 3 { q.texto.push((b'0' + d as u8) as char); }
                q.empezado = true;
            }
            (_, VK_BACK | VK_DELETE) => {
                if q.empezado && k == VK_BACK { q.texto.pop(); } else { q.texto.clear(); }
                q.empezado = true;
            }
            (_, VK_RETURN) => self.escrito(true),
            (_, VK_ESCAPE) => self.escrito(false),
            (_, VK_LEFT | VK_RIGHT) => q.empezado = true,
            _ => { self.escrito(true); return false; }
        }
        self.cambiar();
        true
    }

    fn ver(&mut self, que: PathBuf) {
        if que.exists() { sistema::abrir(&que) } else { self.avisar(frase!(AunNo), false) }
    }

    fn rueda(&mut self, x: f32, y: f32, d: f32) {
        if self.e.act.abierta {
            self.e.act.scroll = (self.e.act.scroll - d).clamp(0.0, self.e.act.tope.get());
            return self.cambiar();
        }
        if self.e.menu.is_some() || self.e.pagina == Pagina::Inicio { return; }
        let (_, h) = self.tamano();
        // Sobre el registro se desplaza el registro.
        let registro = self.e.pagina == Pagina::Construir && !self.e.registro.is_empty()
            && self.zonas.iter().any(|z| z.a == Accion::Nada && z.r.h <= 185.5 && z.r.w > 300.0 && z.r.y < h - PIE && z.r.dentro(x, y));
        if registro {
            self.e.scroll_registro = (self.e.scroll_registro + d).clamp(0.0, 20_000.0);
        } else {
            self.e.scroll = (self.e.scroll - d).clamp(0.0, (self.contenido - (h - PIE)).max(0.0));
        }
        self.cambiar();
    }

    fn tecla(&mut self, k: VIRTUAL_KEY) {
        if self.escribir_numero(k) { return; }
        let activas: Vec<Accion> = self.zonas.iter().filter(|z| z.activa).map(|z| z.a).collect();
        let atras = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        let mover = |foco: Option<Accion>, atras: bool| {
            if activas.is_empty() { return None; }
            let n = activas.len();
            let i = foco.and_then(|f| activas.iter().position(|a| *a == f));
            Some(activas[match (i, atras) { (None, false) => 0, (None, true) => n - 1, (Some(i), false) => (i + 1) % n, (Some(i), true) => (i + n - 1) % n }])
        };
        match k {
            VK_LEFT | VK_RIGHT => {
                let Some(Accion::Barra(b)) = self.e.foco.filter(|f| activas.contains(f)) else { return };
                let paso = b.limites().2 * if k == VK_LEFT { -1 } else { 1 };
                return self.poner_barra(b, b.encajar((self.e.ajustes.barra(b) + paso) as f32));
            }
            VK_TAB => self.e.foco = mover(self.e.foco, atras),
            VK_DOWN | VK_UP if self.e.menu.is_some() => self.e.foco = mover(self.e.foco, k == VK_UP),
            VK_RETURN | VK_SPACE => if let Some(f) = self.e.foco.filter(|f| activas.contains(f)) { self.hacer(f) },
            VK_ESCAPE if self.e.act.abierta => if self.e.act.bajando.is_none() { self.e.act.abierta = false; self.e.foco = None; },
            VK_ESCAPE => { self.e.menu = None; self.e.foco = None; }
            VK_NEXT | VK_DOWN => self.rueda(-1.0, -1.0, if k == VK_NEXT { -400.0 } else { -60.0 }),
            VK_PRIOR | VK_UP => self.rueda(-1.0, -1.0, if k == VK_PRIOR { 400.0 } else { 60.0 }),
            _ => return,
        }
        self.cambiar();
    }
}

const fn c_nieve(a: f32) -> Color { Color { r: 0.843, g: 0.941, b: 1.0, a } }
