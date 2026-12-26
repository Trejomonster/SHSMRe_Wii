//! El movil de Harry lleva pintados los botones del mando de Wii. Aqui se le ponen los de cada mando:
//! la textura se lee del disco de quien usa el launcher y encima van los dibujos propios.

use crate::{dibujo::{c, guardar_png, Color}, frase, perfil, rutas::Rutas, textos::Frase};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
use windows::{
    core::{Result as Win, HSTRING},
    Win32::{Foundation::GENERIC_READ, Graphics::Imaging::*, System::Com::*},
};

/// Nombre que da el motor a la textura, su lado y donde empieza dentro del archivo del juego.
const TEXTURAS: [(&str, usize, usize); 2] = [("tex1_256x256_m_0404fe5ada49e31e_14", 256, 0x2c84), ("tex1_128x128_m_e76869278882aaf9_14", 128, 0x174)];
/// Entrada de data.arc que las contiene.
const ENTRADA: u32 = 0xcb2fb783;
const LADO: usize = 512;
/// Los del teclado los pinta teclado.rs, segun las teclas de cada cual.
const MANDOS: [&str; 3] = ["ps", "xbox", "nintendo"];
/// El fondo de los botones en cada textura.
const FONDOS: [Color; 2] = [c(0x18181a, 1.0), c(0, 1.0)];

/// Los dibujos que van encima, uno por textura y mando.
pub fn capas() -> Vec<String> { TEXTURAS.iter().flat_map(|t| MANDOS.map(|m| format!("{}@{m}.png", t.0))).collect() }

pub fn instalar(r: &Rutas) -> Result<(), Frase> {
    for mando in MANDOS {
        let mut i = 0;
        poner(r, mando, |_| {
            i += 1;
            leer_capa(&r.a(r.perfil).join("phone").join(format!("{}@{mando}.png", TEXTURAS[i - 1].0)))
        })?;
    }
    Ok(())
}

/// Hace las dos texturas de un mando. `capa` da lo que va encima, en BGRA, segun el fondo de los botones.
pub fn poner(r: &Rutas, mando: &str, mut capa: impl FnMut(Color) -> Win<Vec<u8>>) -> Result<(), Frase> {
    let destino = perfil::texturas(r);
    let mal = |e: &dyn std::fmt::Display| frase!(NoLee, "data.arc", e);
    let mut f = File::open(r.a(r.juego).join("files/data.arc")).map_err(|e| mal(&e))?;
    let datos = entrada(&mut f).ok_or(mal(&"arc"))?;
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    for ((nombre, lado, inicio), fondo) in TEXTURAS.into_iter().zip(FONDOS) {
        let bytes = datos.get(inicio..inicio + lado * lado / 2).ok_or(mal(&"arc"))?;
        // El nombre lleva la huella de la textura: si no es esta, mejor no tocar nada.
        if !nombre.contains(&format!("{:016x}", xxh64(bytes))) {
            return Err(mal(&nombre));
        }
        let archivo = format!("{nombre}@{mando}.png");
        capa(fondo).and_then(|c| componer(&cmpr(bytes, lado), lado, &c, &destino.join(&archivo)))
            .map_err(|e| frase!(NoEscribe, archivo, e.message()))?;
    }
    Ok(())
}

fn leer_capa(archivo: &Path) -> Win<Vec<u8>> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let d = wic.CreateDecoderFromFilename(&HSTRING::from(archivo.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let conv = wic.CreateFormatConverter()?;
        conv.Initialize(&d.GetFrame(0)?, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut dibujo = vec![0u8; LADO * LADO * 4];
        conv.CopyPixels(std::ptr::null(), LADO as u32 * 4, &mut dibujo)?;
        Ok(dibujo)
    }
}

/// Los .arc: cabecera (marca, cuantas entradas...) y por cada una huella, inicio, tamano comprimido y real.
fn entrada(f: &mut File) -> Option<Vec<u8>> {
    let mut c = [0u8; 16];
    f.read_exact(&mut c).ok()?;
    let u = |b: &[u8], i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
    let mut indice = vec![0u8; u(&c, 1) as usize * 16];
    f.read_exact(&mut indice).ok()?;
    let e = indice.chunks(16).find(|e| u(e, 0) == ENTRADA)?;
    f.seek(SeekFrom::Start(u(e, 1) as u64)).ok()?;
    let mut b = vec![0u8; u(e, 2) as usize];
    f.read_exact(&mut b).ok()?;
    miniz_oxide::inflate::decompress_to_vec_zlib(&b).ok()
}

/// CMPR, el DXT1 de GameCube y Wii: bloques de 8x8 hechos de cuatro de 4x4. Devuelve RGB.
fn cmpr(d: &[u8], lado: usize) -> Vec<u8> {
    let mut s = vec![0u8; lado * lado * 3];
    for (i, b) in d.chunks_exact(8).enumerate() {
        let (grande, chico) = (i / 4, i % 4);
        let x0 = grande % (lado / 8) * 8 + chico % 2 * 4;
        let y0 = grande / (lado / 8) * 8 + chico / 2 * 4;
        let (a, z) = (u16::from_be_bytes([b[0], b[1]]), u16::from_be_bytes([b[2], b[3]]));
        let rgb = |c: u16| {
            let (r, g, b) = (c as u32 >> 11, c as u32 >> 5 & 63, c as u32 & 31);
            [r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2]
        };
        let (p, q) = (rgb(a), rgb(z));
        let mezcla = |x: [u32; 3], y: [u32; 3], n: u32, m: u32, t: u32| [0, 1, 2].map(|k| (x[k] * n + y[k] * m) / t);
        let paleta = if a > z { [p, q, mezcla(p, q, 5, 3, 8), mezcla(p, q, 3, 5, 8)] } else { [p, q, mezcla(p, q, 1, 1, 2), mezcla(p, q, 1, 1, 2)] };
        for y in 0..4 {
            for x in 0..4 {
                let c = paleta[(b[4 + y] >> (6 - 2 * x) & 3) as usize];
                let o = ((y0 + y) * lado + x0 + x) * 3;
                for k in 0..3 {
                    s[o + k] = c[k] as u8;
                }
            }
        }
    }
    s
}

fn componer(base: &[u8], lado: usize, dibujo: &[u8], salida: &Path) -> Win<()> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let chica = wic.CreateBitmapFromMemory(lado as u32, lado as u32, &GUID_WICPixelFormat24bppRGB, lado as u32 * 3, base)?;
        let grande = wic.CreateBitmapScaler()?;
        grande.Initialize(&chica, LADO as u32, LADO as u32, WICBitmapInterpolationModeHighQualityCubic)?;
        let conv = wic.CreateFormatConverter()?;
        conv.Initialize(&grande, &GUID_WICPixelFormat24bppBGR, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut bgr = vec![0u8; LADO * LADO * 3];
        conv.CopyPixels(std::ptr::null(), LADO as u32 * 3, &mut bgr)?;
        for (p, c) in bgr.chunks_exact_mut(3).zip(dibujo.chunks_exact(4)) {
            let a = c[3] as u32;
            for k in 0..3 {
                p[k] = ((p[k] as u32 * (255 - a) + c[k] as u32 * a + 127) / 255) as u8;
            }
        }
        guardar_png(&wic, salida, LADO as u32, LADO as u32, &bgr)
    }
}

fn xxh64(d: &[u8]) -> u64 {
    const P: [u64; 5] = [0x9E3779B185EBCA87, 0xC2B2AE3D27D4EB4F, 0x165667B19E3779F9, 0x85EBCA77C2B2AE63, 0x27D4EB2F165667C5];
    let u = |b: &[u8]| u64::from_le_bytes(b[..8].try_into().unwrap());
    let ronda = |a: u64, x: u64| a.wrapping_add(x.wrapping_mul(P[1])).rotate_left(31).wrapping_mul(P[0]);
    let mut v = [P[0].wrapping_add(P[1]), P[1], 0, 0u64.wrapping_sub(P[0])];
    let bloques = d.chunks_exact(32);
    let mut resto = bloques.remainder();
    for b in bloques {
        for i in 0..4 {
            v[i] = ronda(v[i], u(&b[i * 8..]));
        }
    }
    let mut h = if d.len() >= 32 {
        let mut h = v[0].rotate_left(1).wrapping_add(v[1].rotate_left(7)).wrapping_add(v[2].rotate_left(12)).wrapping_add(v[3].rotate_left(18));
        for x in v {
            h = (h ^ ronda(0, x)).wrapping_mul(P[0]).wrapping_add(P[3]);
        }
        h
    } else {
        P[4]
    };
    h = h.wrapping_add(d.len() as u64);
    while resto.len() >= 8 {
        h = (h ^ ronda(0, u(resto))).rotate_left(27).wrapping_mul(P[0]).wrapping_add(P[3]);
        resto = &resto[8..];
    }
    // Las texturas miden siempre un multiplo de ocho: no queda nada mas.
    h = (h ^ h >> 33).wrapping_mul(P[1]);
    h = (h ^ h >> 29).wrapping_mul(P[2]);
    h ^ h >> 32
}

