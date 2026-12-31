//! Capa fina sobre Direct2D y DirectWrite: rectangulos, degradados, textos e iconos con medidas en
//! pixeles de 96 ppp. No hay navegador ni nada parecido debajo: por eso gasta tan poco.

use std::{cell::RefCell, collections::HashMap};
use windows::{
    core::{Interface, Result as Win, HSTRING, PCWSTR},
    Win32::{
        Foundation::{GENERIC_WRITE, HWND},
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
            Imaging::*,
        },
        System::Com::{CoCreateInstance, IStream, CLSCTX_INPROC_SERVER},
    },
};
use windows_numerics::{Matrix3x2, Vector2};

pub type Color = D2D1_COLOR_F;
pub const fn c(rgb: u32, a: f32) -> Color {
    Color { r: (rgb >> 16 & 255) as f32 / 255.0, g: (rgb >> 8 & 255) as f32 / 255.0, b: (rgb & 255) as f32 / 255.0, a }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }
impl Rect {
    pub fn dentro(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
    pub fn crecer(&self, d: f32) -> Rect { rect(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d) }
    pub fn corte(&self, o: Rect) -> Option<Rect> {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let (w, h) = ((self.x + self.w).min(o.x + o.w) - x, (self.y + self.h).min(o.y + o.h) - y);
        (w > 0.0 && h > 0.0).then_some(rect(x, y, w, h))
    }
    pub fn d2d(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h } }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lado {
    Izquierda,
    Centro,
    Derecha,
}

/// Como se escribe un texto. Se parte de `letra(tamano, peso, color)` y se cambia lo que haga falta.
#[derive(Clone, Copy)]
pub struct Letra {
    pub tamano: f32,
    pub peso: i32,
    pub color: Color,
    pub espacio: f32,
    pub lado: Lado,
    pub lineas: bool, // puede ocupar varias
    pub fija: bool,   // Consolas
    pub familia: Option<&'static str>, // si no es la de la interfaz
    pub interlinea: f32,
}
pub fn letra(tamano: f32, peso: i32, color: Color) -> Letra {
    Letra { tamano, peso, color, espacio: 0.0, lado: Lado::Izquierda, lineas: false, fija: false, familia: None, interlinea: 0.0 }
}
impl Letra {
    pub fn espacio(mut self, e: f32) -> Self { self.espacio = e; self }
    pub fn lado(mut self, l: Lado) -> Self { self.lado = l; self }
    pub fn lineas(mut self) -> Self { self.lineas = true; self }
    pub fn interlinea(mut self, i: f32) -> Self { self.interlinea = i; self }
    pub fn fija(mut self) -> Self { self.fija = true; self }
    pub fn familia(mut self, f: &'static str) -> Self { self.familia = Some(f); self }
}

pub enum Relleno<'a> {
    Liso(Color),
    /// Angulo como en CSS (90 = hacia la derecha) y paradas.
    Lineal(f32, &'a [(f32, Color)]),
    /// Centro y radios como parte del rectangulo.
    Radial(f32, f32, f32, f32, &'a [(f32, Color)]),
}

const PIXEL: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };

pub struct Dibujo {
    pub fabrica: ID2D1Factory,
    letras: IDWriteFactory,
    wic: IWICImagingFactory,
    formatos: RefCell<HashMap<(u32, i32, bool, Option<&'static str>), IDWriteTextFormat>>,
    trazos: RefCell<HashMap<&'static str, ID2D1PathGeometry>>,
    redondo: ID2D1StrokeStyle,
    rayas: ID2D1StrokeStyle,
    variable: bool,
}

impl Dibujo {
    pub fn nuevo() -> Win<Self> {
        unsafe {
            let fabrica: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let letras: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let wic = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let mut p = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_FLAT,
                lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, dashStyle: D2D1_DASH_STYLE_SOLID, dashOffset: 0.0,
            };
            let redondo = fabrica.CreateStrokeStyle(&p, None)?;
            p.dashStyle = D2D1_DASH_STYLE_CUSTOM;
            p.startCap = D2D1_CAP_STYLE_FLAT;
            p.endCap = D2D1_CAP_STYLE_FLAT;
            let rayas = fabrica.CreateStrokeStyle(&p, Some(&[3.0, 2.0]))?;
            // Windows 11 trae la letra del launcher de PS2; en Windows 10 se usa Segoe UI.
            let mut coleccion = None;
            letras.GetSystemFontCollection(&mut coleccion, false)?;
            let (mut i, mut hay) = (0, windows::core::BOOL(0));
            if let Some(col) = coleccion {
                let _ = col.FindFamilyName(&HSTRING::from("Segoe UI Variable Text"), &mut i, &mut hay);
            }
            Ok(Dibujo { fabrica, letras, wic, formatos: Default::default(), trazos: Default::default(), redondo, rayas, variable: hay.as_bool() })
        }
    }

    pub fn ventana(&self, h: HWND, ancho: u32, alto: u32, ppp: f32) -> Win<ID2D1HwndRenderTarget> {
        let p = D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: PIXEL, dpiX: ppp, dpiY: ppp, ..Default::default() };
        let v = D2D1_HWND_RENDER_TARGET_PROPERTIES { hwnd: h, pixelSize: D2D_SIZE_U { width: ancho, height: alto }, presentOptions: D2D1_PRESENT_OPTIONS_NONE };
        unsafe { self.fabrica.CreateHwndRenderTarget(&p, &v) }
    }

    /// Imagen incluida en el .exe, reducida a `ancho` si no es cero.
    pub fn imagen(&self, t: &ID2D1RenderTarget, datos: &[u8], ancho: u32) -> Win<ID2D1Bitmap> {
        unsafe {
            let flujo = self.wic.CreateStream()?;
            flujo.InitializeFromMemory(datos)?;
            let d = self.wic.CreateDecoderFromStream(&flujo, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
            let marco = d.GetFrame(0)?;
            let mut origen: IWICBitmapSource = marco.cast()?;
            if ancho > 0 {
                let (mut w, mut h) = (0, 0);
                marco.GetSize(&mut w, &mut h)?;
                let e = self.wic.CreateBitmapScaler()?;
                e.Initialize(&marco, ancho, ancho * h / w, WICBitmapInterpolationModeFant)?;
                origen = e.cast()?;
            }
            let conv = self.wic.CreateFormatConverter()?;
            conv.Initialize(&origen, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            t.CreateBitmapFromWicBitmap(&conv, None)
        }
    }

    fn formato(&self, l: &Letra) -> Win<IDWriteTextFormat> {
        let clave = ((l.tamano * 100.0) as u32, l.peso, l.fija, l.familia);
        if let Some(f) = self.formatos.borrow().get(&clave) {
            return Ok(f.clone());
        }
        let familia = l.familia.unwrap_or(match (l.fija, self.variable) {
            (true, _) => "Consolas",
            (_, false) => "Segoe UI",
            _ if l.tamano >= 20.0 => "Segoe UI Variable Display",
            _ if l.tamano >= 11.5 => "Segoe UI Variable Text",
            _ => "Segoe UI Variable Small",
        });
        let f = unsafe {
            self.letras.CreateTextFormat(&HSTRING::from(familia), None, DWRITE_FONT_WEIGHT(l.peso), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, l.tamano, PCWSTR(HSTRING::from("es").as_ptr()))?
        };
        self.formatos.borrow_mut().insert(clave, f.clone());
        Ok(f)
    }

    fn composicion(&self, s: &str, ancho: f32, l: &Letra) -> Win<(IDWriteTextLayout, f32, f32)> {
        unsafe {
            let u: Vec<u16> = s.encode_utf16().collect();
            let f = self.formato(l)?;
            let x = self.letras.CreateTextLayout(&u, &f, ancho.max(1.0), 10000.0)?;
            x.SetTextAlignment(match l.lado {
                Lado::Izquierda => DWRITE_TEXT_ALIGNMENT_LEADING,
                Lado::Centro => DWRITE_TEXT_ALIGNMENT_CENTER,
                Lado::Derecha => DWRITE_TEXT_ALIGNMENT_TRAILING,
            })?;
            if !l.lineas {
                x.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let puntos = self.letras.CreateEllipsisTrimmingSign(&f)?;
                x.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &puntos)?;
            } else {
                x.SetWordWrapping(DWRITE_WORD_WRAPPING_EMERGENCY_BREAK)?;
            }
            if l.interlinea > 0.0 {
                x.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, l.interlinea, l.interlinea * 0.78)?;
            }
            if l.espacio != 0.0 {
                x.cast::<IDWriteTextLayout1>()?.SetCharacterSpacing(0.0, l.espacio, 0.0, DWRITE_TEXT_RANGE { startPosition: 0, length: u.len() as u32 })?;
            }
            let mut m = DWRITE_TEXT_METRICS::default();
            x.GetMetrics(&mut m)?;
            Ok((x, m.widthIncludingTrailingWhitespace, m.height))
        }
    }

    /// Ancho y alto que ocupa un texto.
    pub fn mide(&self, s: &str, ancho: f32, l: &Letra) -> (f32, f32) { self.composicion(s, ancho, l).map_or((0.0, 0.0), |x| (x.1, x.2)) }

    /// Donde queda la tinta de un texto de una linea respecto a donde se escribe.
    pub fn tinta(&self, s: &str, l: &Letra) -> Rect {
        let Ok((x, w, h)) = self.composicion(s, 4000.0, l) else { return Rect::default() };
        unsafe {
            let _ = (x.SetMaxWidth(w), x.SetMaxHeight(h));
            let o = x.GetOverhangMetrics().unwrap_or_default();
            rect(-o.left, -o.top, w + o.left + o.right, h + o.top + o.bottom)
        }
    }

    /// Pinta fuera de la pantalla, sin fondo. Devuelve BGRA con la transparencia sin multiplicar.
    pub fn lienzo(&self, w: u32, h: u32, pinta: impl FnOnce(&Pintor)) -> Win<Vec<u8>> {
        unsafe {
            let b = self.wic.CreateBitmap(w, h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
            let p = D2D1_RENDER_TARGET_PROPERTIES { pixelFormat: PIXEL, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
            let rt = self.fabrica.CreateWicBitmapRenderTarget(&b, &p)?;
            rt.BeginDraw();
            rt.Clear(Some(&c(0, 0.0)));
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            pinta(&Pintor { d: self, t: rt.clone() });
            rt.EndDraw(None, None)?;
            let conv = self.wic.CreateFormatConverter()?;
            conv.Initialize(&b, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let mut v = vec![0u8; (w * h * 4) as usize];
            conv.CopyPixels(std::ptr::null(), w * 4, &mut v)?;
            Ok(v)
        }
    }

    /// Guarda un PNG: BGRA o, si solo hay tres bytes por punto, BGR.
    pub fn guardar(&self, archivo: &std::path::Path, w: u32, h: u32, puntos: &[u8]) -> Win<()> { guardar_png(&self.wic, archivo, w, h, puntos) }

    /// Un trazo de SVG (M L H V C S A Z y sus minusculas), guardado para la proxima vez.
    fn trazo(&self, d: &'static str) -> Win<ID2D1PathGeometry> {
        if let Some(g) = self.trazos.borrow().get(d) {
            return Ok(g.clone());
        }
        let g = unsafe { self.fabrica.CreatePathGeometry()? };
        let s = unsafe { g.Open()? };
        let v = |x: f32, y: f32| Vector2 { x, y };
        let mut t = Lector { b: d.as_bytes(), i: 0 };
        let (mut x, mut y, mut x0, mut y0, mut cx, mut cy, mut abierta) = (0.0f32, 0.0f32, 0.0, 0.0, 0.0, 0.0, false);
        let mut orden = b'M';
        while let Some(o) = t.orden(orden) {
            orden = o;
            let rel = o.is_ascii_lowercase();
            let (bx, by) = if rel { (x, y) } else { (0.0, 0.0) };
            let mut curva = false;
            unsafe {
                match o.to_ascii_uppercase() {
                    b'M' => {
                        if abierta { s.EndFigure(D2D1_FIGURE_END_OPEN); }
                        (x, y) = (bx + t.n(), by + t.n());
                        (x0, y0, abierta) = (x, y, true);
                        s.BeginFigure(v(x, y), D2D1_FIGURE_BEGIN_FILLED);
                        orden = if rel { b'l' } else { b'L' };
                    }
                    b'Z' => {
                        s.EndFigure(D2D1_FIGURE_END_CLOSED);
                        (x, y, abierta) = (x0, y0, false);
                    }
                    letra => {
                        if !abierta {
                            s.BeginFigure(v(x, y), D2D1_FIGURE_BEGIN_FILLED);
                            abierta = true;
                        }
                        match letra {
                            b'H' => { x = bx + t.n(); s.AddLine(v(x, y)); }
                            b'V' => { y = by + t.n(); s.AddLine(v(x, y)); }
                            b'C' | b'S' => {
                                let (ax, ay) = if letra == b'C' { (bx + t.n(), by + t.n()) } else { (2.0 * x - cx, 2.0 * y - cy) };
                                (cx, cy) = (bx + t.n(), by + t.n());
                                (x, y) = (bx + t.n(), by + t.n());
                                curva = true;
                                s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(ax, ay), point2: v(cx, cy), point3: v(x, y) });
                            }
                            b'A' => {
                                let (rx, ry, giro) = (t.n(), t.n(), t.n());
                                let (grande, sentido) = (t.bandera(), t.bandera());
                                (x, y) = (bx + t.n(), by + t.n());
                                s.AddArc(&D2D1_ARC_SEGMENT {
                                    point: v(x, y),
                                    size: D2D_SIZE_F { width: rx, height: ry },
                                    rotationAngle: giro,
                                    sweepDirection: if sentido { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                                    arcSize: if grande { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                                });
                            }
                            _ => { (x, y) = (bx + t.n(), by + t.n()); s.AddLine(v(x, y)); }
                        }
                    }
                }
            }
            if !curva {
                (cx, cy) = (x, y);
            }
        }
        unsafe {
            if abierta { s.EndFigure(D2D1_FIGURE_END_OPEN); }
            s.Close()?;
        }
        self.trazos.borrow_mut().insert(d, g.clone());
        Ok(g)
    }
}

pub fn guardar_png(wic: &IWICImagingFactory, archivo: &std::path::Path, w: u32, h: u32, puntos: &[u8]) -> Win<()> {
    unsafe {
        let flujo = wic.CreateStream()?;
        flujo.InitializeFromFilename(&HSTRING::from(archivo.as_os_str()), GENERIC_WRITE.0)?;
        let png = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        png.Initialize(&flujo.cast::<IStream>()?, WICBitmapEncoderNoCache)?;
        let mut marco = None;
        png.CreateNewFrame(&mut marco, std::ptr::null_mut())?;
        let marco = marco.unwrap();
        marco.Initialize(None)?;
        marco.SetSize(w, h)?;
        let paso = puntos.len() as u32 / h;
        let mut formato = if paso == w * 4 { GUID_WICPixelFormat32bppBGRA } else { GUID_WICPixelFormat24bppBGR };
        marco.SetPixelFormat(&mut formato)?;
        marco.WritePixels(h, paso, puntos)?;
        marco.Commit()?;
        png.Commit()
    }
}

struct Lector<'a> {
    b: &'a [u8],
    i: usize,
}
impl Lector<'_> {
    fn salta(&mut self) {
        while self.b.get(self.i).is_some_and(|x| b" ,\n".contains(x)) { self.i += 1; }
    }
    fn orden(&mut self, anterior: u8) -> Option<u8> {
        self.salta();
        let x = *self.b.get(self.i)?;
        if x.is_ascii_alphabetic() {
            self.i += 1;
            return Some(x);
        }
        Some(anterior)
    }
    fn n(&mut self) -> f32 {
        self.salta();
        let ini = self.i;
        let mut punto = false;
        while let Some(&x) = self.b.get(self.i) {
            let vale = x.is_ascii_digit() || (x == b'-' && self.i == ini) || (x == b'.' && !punto);
            if !vale { break; }
            punto |= x == b'.';
            self.i += 1;
        }
        std::str::from_utf8(&self.b[ini..self.i]).ok().and_then(|s| s.parse().ok()).unwrap_or(0.0)
    }
    fn bandera(&mut self) -> bool {
        self.salta();
        self.i += 1;
        self.b.get(self.i - 1) == Some(&b'1')
    }
}

/// Una imagen fuera de la grafica, para prepararla en cualquier hilo. BGRA, sin transparencia.
pub struct Pixeles {
    pub ancho: u32,
    pub alto: u32,
    datos: Vec<u8>,
}
impl Pixeles {
    pub fn de(archivo: &[u8], ancho: u32) -> Win<Self> {
        unsafe {
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let flujo = wic.CreateStream()?;
            flujo.InitializeFromMemory(archivo)?;
            let marco = wic.CreateDecoderFromStream(&flujo, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
            Self::reducida(&wic, &marco.cast()?, ancho)
        }
    }

    fn reducida(wic: &IWICImagingFactory, de: &IWICBitmapSource, ancho: u32) -> Win<Self> {
        unsafe {
            let (mut w, mut h) = (0, 0);
            de.GetSize(&mut w, &mut h)?;
            let alto = (ancho * h + w / 2) / w;
            let e = wic.CreateBitmapScaler()?;
            e.Initialize(de, ancho, alto, WICBitmapInterpolationModeFant)?;
            let conv = wic.CreateFormatConverter()?;
            conv.Initialize(&e, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let mut datos = vec![0; (ancho * alto * 4) as usize];
            conv.CopyPixels(std::ptr::null(), ancho * 4, &mut datos)?;
            Ok(Pixeles { ancho, alto, datos })
        }
    }

    /// Pequena y muy desenfocada: al ampliarla no se le ve ningun borde.
    pub fn desenfocada(&self, ancho: u32) -> Win<Self> {
        let mut p = unsafe {
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let b = wic.CreateBitmapFromMemory(self.ancho, self.alto, &GUID_WICPixelFormat32bppPBGRA, self.ancho * 4, &self.datos)?;
            Self::reducida(&wic, &b.cast()?, ancho)?
        };
        const RADIO: i32 = 3;
        let (w, h) = (p.ancho as i32, p.alto as i32);
        // Tres medias seguidas de cada fila y de cada columna son casi una campana de Gauss.
        for (largo, filas, paso, salto) in [(w, h, 4, w * 4), (h, w, w * 4, 4)].into_iter().cycle().take(6) {
            let mut linea = vec![[0u32; 4]; largo as usize];
            for f in 0..filas {
                let en = |i: i32| (f * salto + i.clamp(0, largo - 1) * paso) as usize;
                for i in 0..largo {
                    for (k, s) in linea[i as usize].iter_mut().enumerate() {
                        *s = (i - RADIO..=i + RADIO).map(|j| p.datos[en(j) + k] as u32).sum::<u32>();
                    }
                }
                for i in 0..largo {
                    for k in 0..4 { p.datos[en(i) + k] = ((linea[i as usize][k] + RADIO as u32) / (2 * RADIO as u32 + 1)) as u8; }
                }
            }
        }
        Ok(p)
    }

    pub fn mapa(&self, t: &ID2D1RenderTarget) -> Win<ID2D1Bitmap> {
        let q = D2D1_BITMAP_PROPERTIES { pixelFormat: PIXEL, dpiX: 96.0, dpiY: 96.0 };
        unsafe { t.CreateBitmap(D2D_SIZE_U { width: self.ancho, height: self.alto }, Some(self.datos.as_ptr() as _), self.ancho * 4, &q) }
    }
}

/// Un lienzo donde se pinta: la ventana o una capa guardada.
#[derive(Clone)]
pub struct Pintor<'a> {
    pub d: &'a Dibujo,
    pub t: ID2D1RenderTarget,
}

impl<'a> Pintor<'a> {
    /// Capa del mismo tamano que el lienzo, para no volver a pintar lo que no cambia.
    pub fn capa(&self, pinta: impl FnOnce(&Pintor)) -> Win<ID2D1Bitmap> {
        unsafe {
            let b = self.t.CreateCompatibleRenderTarget(None, None, Some(&PIXEL), D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE)?;
            let p = Pintor { d: self.d, t: b.cast()? };
            b.BeginDraw();
            b.Clear(Some(&c(0, 0.0)));
            b.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            pinta(&p);
            b.EndDraw(None, None)?;
            b.GetBitmap()
        }
    }

    fn pincel(&self, r: Rect, f: &Relleno) -> Win<ID2D1Brush> {
        unsafe {
            let paradas = |p: &[(f32, Color)]| {
                let v: Vec<_> = p.iter().map(|x| D2D1_GRADIENT_STOP { position: x.0, color: x.1 }).collect();
                self.t.CreateGradientStopCollection(&v, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            };
            match f {
                Relleno::Liso(x) => self.t.CreateSolidColorBrush(x, None)?.cast(),
                Relleno::Lineal(grados, p) => {
                    let (s, co) = grados.to_radians().sin_cos();
                    let (mx, my) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
                    let l = ((r.w * s).abs() + (r.h * co).abs()) / 2.0;
                    let q = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { x: mx - s * l, y: my + co * l }, endPoint: Vector2 { x: mx + s * l, y: my - co * l } };
                    self.t.CreateLinearGradientBrush(&q, None, &paradas(p)?)?.cast()
                }
                Relleno::Radial(x, y, rx, ry, p) => {
                    let q = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { x: r.x + r.w * x, y: r.y + r.h * y }, gradientOriginOffset: Vector2::default(), radiusX: r.w * rx, radiusY: r.h * ry };
                    self.t.CreateRadialGradientBrush(&q, None, &paradas(p)?)?.cast()
                }
            }
        }
    }

    pub fn caja(&self, r: Rect, radio: f32, f: Relleno) {
        if let Ok(b) = self.pincel(r, &f) {
            unsafe { self.t.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: radio, radiusY: radio }, &b) }
        }
    }

    /// Borde por dentro del rectangulo, como en CSS.
    pub fn borde(&self, r: Rect, radio: f32, grosor: f32, color: Color, a_rayas: bool) {
        if let Ok(b) = self.pincel(r, &Relleno::Liso(color)) {
            let r = r.crecer(-grosor / 2.0);
            let estilo = a_rayas.then_some(&self.d.rayas);
            unsafe { self.t.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: radio - grosor / 2.0, radiusY: radio - grosor / 2.0 }, &b, grosor, estilo) }
        }
    }

    /// Resplandor o sombra alrededor de una caja.
    pub fn halo(&self, r: Rect, radio: f32, ancho: f32, color: Color) {
        const N: usize = 14;
        for i in 0..N {
            let k = (i as f32 + 0.5) / N as f32;
            let a = color.a * 0.55 * (1.0 - k) * (1.0 - k);
            let paso = ancho / N as f32;
            self.borde(r.crecer(k * ancho + paso / 2.0), radio + k * ancho + paso / 2.0, paso + 0.6, Color { a, ..color }, false);
        }
    }

    pub fn circulo(&self, x: f32, y: f32, radio: f32, color: Color) {
        if let Ok(b) = self.pincel(Rect::default(), &Relleno::Liso(color)) {
            unsafe { self.t.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { x, y }, radiusX: radio, radiusY: radio }, &b) }
        }
    }

    pub fn linea(&self, x0: f32, y0: f32, x1: f32, y1: f32, grosor: f32, color: Color) {
        if let Ok(b) = self.pincel(Rect::default(), &Relleno::Liso(color)) {
            unsafe { self.t.DrawLine(Vector2 { x: x0, y: y0 }, Vector2 { x: x1, y: y1 }, &b, grosor, None) }
        }
    }

    /// Dibuja un texto dentro de `ancho` y devuelve su alto.
    pub fn texto(&self, s: &str, x: f32, y: f32, ancho: f32, l: Letra) -> f32 {
        let Ok((t, _, alto)) = self.d.composicion(s, ancho, &l) else { return 0.0 };
        if let Ok(b) = self.pincel(Rect::default(), &Relleno::Liso(l.color)) {
            unsafe { self.t.DrawTextLayout(Vector2 { x, y }, &t, &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT) }
        }
        alto
    }

    /// Texto centrado en vertical dentro de una caja.
    pub fn rotulo(&self, s: &str, r: Rect, l: Letra) {
        let (_, h) = self.d.mide(s, r.w, &l);
        self.texto(s, r.x, r.y + (r.h - h) / 2.0, r.w, l);
    }

    /// Icono: trazos sobre una cuadricula de 24.
    pub fn icono(&self, d: &'static str, x: f32, y: f32, lado: f32, grosor: f32, color: Color) {
        self.trazo(d, x, y, lado / 24.0, lado / 24.0, Some(grosor), color)
    }

    pub fn trazo(&self, d: &'static str, x: f32, y: f32, ex: f32, ey: f32, grosor: Option<f32>, color: Color) {
        let (Ok(g), Ok(b)) = (self.d.trazo(d), self.pincel(Rect::default(), &Relleno::Liso(color))) else { return };
        unsafe {
            let mut antes = Matrix3x2::default();
            self.t.GetTransform(&mut antes);
            self.t.SetTransform(&(Matrix3x2 { m11: ex, m12: 0.0, m21: 0.0, m22: ey, m31: x, m32: y } * antes));
            match grosor {
                Some(n) => self.t.DrawGeometry(&g, &b, n, Some(&self.d.redondo)),
                None => self.t.FillGeometry(&g, &b, None),
            }
            self.t.SetTransform(&antes);
        }
    }

    pub fn poligono(&self, v: &[(f32, f32)], color: Color) {
        let Ok(b) = self.pincel(Rect::default(), &Relleno::Liso(color)) else { return };
        let v: Vec<Vector2> = v.iter().map(|&(x, y)| Vector2 { x, y }).collect();
        unsafe {
            let hecho = self.d.fabrica.CreatePathGeometry().and_then(|g| {
                let s = g.Open()?;
                s.BeginFigure(v[0], D2D1_FIGURE_BEGIN_FILLED);
                s.AddLines(&v[1..]);
                s.EndFigure(D2D1_FIGURE_END_CLOSED);
                s.Close()?;
                Ok(g)
            });
            if let Ok(g) = hecho { self.t.FillGeometry(&g, &b, None); }
        }
    }

    /// Pinta con otra matriz (m11, m12, m21, m22 y desplazamiento) encima de la que haya.
    pub fn colocado(&self, m: [f32; 6], f: impl FnOnce()) {
        unsafe {
            let mut antes = Matrix3x2::default();
            self.t.GetTransform(&mut antes);
            self.t.SetTransform(&(Matrix3x2 { m11: m[0], m12: m[1], m21: m[2], m22: m[3], m31: m[4], m32: m[5] } * antes));
            f();
            self.t.SetTransform(&antes);
        }
    }

    pub fn mapa(&self, b: &ID2D1Bitmap, a: Rect, de: Option<Rect>, opacidad: f32) {
        let de = de.map(|r| r.d2d());
        unsafe { self.t.DrawBitmap(b, Some(&a.d2d()), opacidad, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, de.as_ref().map(|r| r as *const _)) }
    }

    /// Rellena cajas redondeadas, cada una con su opacidad, con el trozo de `b` que les toca detras.
    pub fn cristales(&self, b: &ID2D1Bitmap, cajas: impl Iterator<Item = (Rect, f32, f32)>) {
        unsafe {
            let q = D2D1_BITMAP_BRUSH_PROPERTIES { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
            let Ok(p) = self.t.CreateBitmapBrush(b, Some(&q), None) else { return };
            for (r, radio, opacidad) in cajas {
                p.SetOpacity(opacidad);
                self.t.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: radio, radiusY: radio }, &p);
            }
        }
    }

    /// Borra lo pintado en una caja redondeada, para que se vea lo que hay detras de la capa.
    pub fn hueco(&self, r: Rect, radio: f32) {
        let Ok(t) = self.t.cast::<ID2D1DeviceContext>() else { return };
        unsafe {
            t.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
            self.caja(r, radio, Relleno::Liso(c(0, 0.0)));
            t.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
        }
    }

    /// Lienzo aparte que ocupa lo mismo, pero con muchos menos pixeles. Es para lo desenfocado.
    pub fn pequeno(&self, w: f32, h: f32, entre: f32) -> Win<ID2D1BitmapRenderTarget> {
        let n = |x: f32| (x / entre).ceil().max(1.0) as u32;
        unsafe { self.t.CreateCompatibleRenderTarget(Some(&D2D_SIZE_F { width: w, height: h }), Some(&D2D_SIZE_U { width: n(w), height: n(h) }), Some(&PIXEL), D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE) }
    }

    pub fn recortado(&self, r: Rect, f: impl FnOnce()) {
        unsafe {
            self.t.PushAxisAlignedClip(&r.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            f();
            self.t.PopAxisAlignedClip();
        }
    }
}
