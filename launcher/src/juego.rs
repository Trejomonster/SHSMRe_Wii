//! Reconoce la copia de quien usa el launcher y la extrae comprobando cada archivo.
//!
//! Sin una copia de R5WEA4 (Wii USA) no se construye ni se abre nada: se miran el identificador, la
//! revision y el titulo del disco, el SHA-256 del programa y del indice, y al extraer el de cada archivo.

use crate::{canal::Canal, frase, huellas::*, rutas::Rutas, textos::Frase};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

pub struct Prueba {
    pub nombre: Frase,
    pub detalle: Frase,
    pub bien: bool,
}

pub struct Informe {
    pub ruta: PathBuf,
    pub bien: bool,
    pub resumen: Frase,
    pub pruebas: Vec<Prueba>,
}

pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
pub fn sha256(b: &[u8]) -> String { hex(&Sha256::digest(b)) }

fn lee(ruta: &Path) -> Result<Vec<u8>, Frase> {
    fs::read(ruta).map_err(|e| frase!(NoLee, nombre(ruta), e))
}
fn nombre(ruta: &Path) -> String { ruta.file_name().unwrap_or_default().to_string_lossy().into_owned() }

/// El unico formato de imagen que se admite.
pub fn es_wbfs(ruta: &Path) -> bool {
    ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("wbfs")) && !ruta.is_dir()
}

/// Lo que hace falta saber de una copia, venga de una imagen o de una carpeta.
struct Copia {
    cabecera: Vec<u8>, // los primeros bytes de boot.bin
    dol: String,
    fst: String,
    tamanos: Vec<Option<u64>>, // en el orden de ORIGINALES
}

fn abrir(ruta: &Path) -> Result<Box<dyn nod::PartitionBase>, Frase> {
    let disco = nod::Disc::new(ruta).map_err(|_| frase!(NoLegible))?;
    if !disco.header().is_wii() {
        let id = disco.header().game_id_str().trim_end_matches('\0').to_string();
        return Err(if id.is_empty() { frase!(NoLegible) } else { frase!(OtroJuego, id) });
    }
    disco.open_partition_kind(nod::PartitionKind::Data).map_err(|_| frase!(NoLegible))
}

fn mirar(ruta: &Path) -> Result<Copia, Frase> {
    if !ruta.exists() {
        return Err(frase!(NoExiste, ruta.display()));
    }
    if ruta.is_dir() {
        for f in ["sys/boot.bin", "sys/bi2.bin", "sys/apploader.img", "sys/main.dol", "sys/fst.bin", "ticket.bin", "tmd.bin", "disc/header.bin", "disc/region.bin"] {
            if !ruta.join(f).is_file() {
                return Err(frase!(CarpetaMala, f));
            }
        }
        let tamanos = ORIGINALES.iter().map(|o| fs::metadata(ruta.join(o.ruta)).ok().map(|m| m.len())).collect();
        return Ok(Copia {
            cabecera: lee(&ruta.join("sys/boot.bin"))?,
            dol: sha256(&lee(&ruta.join("sys/main.dol"))?),
            fst: sha256(&lee(&ruta.join("sys/fst.bin"))?),
            tamanos,
        });
    }
    if !es_wbfs(ruta) {
        return Err(frase!(SoloWbfs));
    }
    let mut p = abrir(ruta)?;
    let meta = p.meta().map_err(|_| frase!(NoLegible))?;
    let fst = meta.fst().map_err(|_| frase!(NoLegible))?;
    let tamanos = ORIGINALES
        .iter()
        .map(|o| match o.ruta {
            "sys/main.dol" => Some(meta.raw_dol.len() as u64),
            "sys/fst.bin" => Some(meta.raw_fst.len() as u64),
            r => fst.find(r.trim_start_matches("files")).map(|(_, n)| n.length()),
        })
        .collect();
    Ok(Copia { cabecera: meta.raw_boot.to_vec(), dol: sha256(&meta.raw_dol), fst: sha256(&meta.raw_fst), tamanos })
}

/// Mira una copia sin extraerla. Tarda menos de un segundo.
pub fn verificar(ruta: &Path) -> Informe {
    let copia = match mirar(ruta) {
        Ok(c) => c,
        Err(resumen) => return Informe { ruta: ruta.into(), bien: false, resumen, pruebas: vec![] },
    };
    let texto = |b: &[u8]| {
        let fin = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        b[..fin].iter().map(|&c| if (32..127).contains(&c) { c as char } else { '?' }).collect::<String>()
    };
    let id = texto(&copia.cabecera[..6]);
    let revision = copia.cabecera[7];
    let titulo = texto(&copia.cabecera[0x20..0x60]);
    let es_wii = copia.cabecera[0x18..0x1c] == nod::WII_MAGIC;
    let archivos = copia.tamanos[2..].iter().zip(&ORIGINALES[2..]).filter(|(t, o)| **t == Some(o.bytes)).count();
    let total = ORIGINALES.len() - 2;
    let programa = copia.dol == ORIGINALES[0].sha256 && copia.fst == ORIGINALES[1].sha256;

    let grupo = |nombre: &str, inicio: &str| {
        let (mut hay, mut son) = (0, 0);
        for (_, _) in copia.tamanos.iter().zip(ORIGINALES).filter(|(_, o)| o.ruta.starts_with(inicio)).inspect(|(t, o)| hay += (**t == Some(o.bytes)) as usize) {
            son += 1;
        }
        let detalle = if hay < son { frase!(VerArchivosN, hay, son) } else if son > 1 { frase!(VerVideos, son) } else { frase!(VerCompleto) };
        Prueba { nombre: frase!(Tal, nombre), detalle, bien: hay == son }
    };
    let pruebas = vec![
        Prueba { nombre: frase!(VerId), detalle: frase!(VerIdOk, id, revision), bien: es_wii && id == DISCO && revision == REVISION },
        Prueba { nombre: frase!(VerTitulo), detalle: frase!(Tal, titulo), bien: titulo == TITULO },
        Prueba { nombre: frase!(Tal, "MAIN.DOL"), detalle: if programa { frase!(VerCodigoOk) } else { frase!(VerCodigoMal) }, bien: programa },
        grupo("DATA.ARC", "files/data.arc"),
        grupo("IGC.ARC", "files/igc.arc"),
        grupo("MOVIES/*", "files/MOVIES/"),
    ];
    let bien = archivos == total && pruebas.iter().all(|p| p.bien);
    let resumen = if bien {
        frase!(ResumenBien)
    } else if id != DISCO || !es_wii || revision != REVISION {
        frase!(OtroJuego, format!("{id} r{revision}"))
    } else if !programa {
        frase!(CopiaModificada, "main.dol")
    } else if let Some((_, o)) = copia.tamanos.iter().zip(ORIGINALES).find(|(t, o)| **t != Some(o.bytes)) {
        frase!(CopiaModificada, o.ruta)
    } else {
        frase!(CopiaModificada, titulo)
    };
    Informe { ruta: ruta.into(), bien, resumen, pruebas }
}

// --- Lo ya extraido ---

const FICHA: &str = "verified.txt";

/// Tamano y fecha de cada archivo extraido. Si no han cambiado desde que se comprobaron, siguen bien.
fn estado(carpeta: &Path) -> Option<String> {
    let mut s = String::from("SHSM Wii R5WEA4 v1\n");
    for o in ORIGINALES {
        let m = fs::metadata(carpeta.join(o.ruta)).ok()?;
        if m.len() != o.bytes {
            return None;
        }
        let fecha = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis();
        s += &format!("{} {} {fecha}\n", o.ruta, o.bytes);
    }
    Some(s)
}

pub fn extraido(r: &Rutas) -> bool {
    let carpeta = r.a(r.juego);
    match (estado(&carpeta), fs::read_to_string(carpeta.join(FICHA))) {
        (Some(a), Ok(b)) => a == b,
        // Una extraccion anterior al launcher: vale si pasa la misma revision que una copia elegida a mano.
        (Some(_), Err(_)) => r.desarrollo && verificar(&carpeta).bien,
        _ => false,
    }
}

/// Copia `de` en `a` calculando su SHA-256.
fn copiar(de: &mut dyn Read, a: &Path, o: &Original, hecho: &mut u64, total: u64, c: &Canal) -> Result<(), Frase> {
    let n = nombre(a);
    let mut salida = File::create(a).map_err(|e| frase!(NoEscribe, n, e))?;
    let _ = salida.set_len(o.bytes);
    let (mut suma, mut trozo, mut leidos) = (Sha256::new(), vec![0u8; 4 << 20], 0u64);
    loop {
        c.seguir()?;
        // Se llena el trozo entero: las lecturas del disco vienen de 32 en 32 KB.
        let mut k = 0;
        while k < trozo.len() {
            match de.read(&mut trozo[k..]).map_err(|e| frase!(NoLee, n, e))? {
                0 => break,
                m => k += m,
            }
        }
        if k == 0 {
            break;
        }
        suma.update(&trozo[..k]);
        salida.write_all(&trozo[..k]).map_err(|e| frase!(NoEscribe, n, e))?;
        leidos += k as u64;
        *hecho += k as u64;
        c.avance(1, (*hecho as f64 / total as f64 * 100.0) as f32, frase!(Extrayendo, n), megas(*hecho, total));
    }
    if leidos != o.bytes || hex(&suma.finalize()) != o.sha256 {
        return Err(frase!(CopiaModificada, o.ruta));
    }
    Ok(())
}

pub fn megas(a: u64, b: u64) -> String { format!("{} / {} MB", a / 1_000_000, b / 1_000_000) }

fn escribir(a: PathBuf, datos: &[u8]) -> Result<(), Frase> {
    fs::write(&a, datos).map_err(|e| frase!(NoEscribe, nombre(&a), e))
}

/// Deja el disco en la carpeta del juego. Solo la da por buena si todo coincide con el original.
pub fn extraer(origen: &Path, r: &Rutas, c: &Canal) -> Result<(), Frase> {
    let destino = r.a(r.juego);
    let igual = |a: &Path, b: &Path| matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y);
    if igual(origen, &destino) {
        return comprobar(&destino, c);
    }
    for d in ["sys", "disc", "files/MOVIES"] {
        fs::create_dir_all(destino.join(d)).map_err(|e| frase!(NoEscribe, d, e))?;
    }
    let _ = fs::remove_file(destino.join(FICHA));
    let total = ORIGINALES[2..].iter().map(|o| o.bytes).sum::<u64>();
    let mut hecho = 0;

    if origen.is_dir() {
        for f in ["sys/boot.bin", "sys/bi2.bin", "sys/apploader.img", "sys/main.dol", "sys/fst.bin", "ticket.bin", "tmd.bin", "cert.bin", "h3.bin", "disc/header.bin", "disc/region.bin"] {
            if let Ok(b) = fs::read(origen.join(f)) {
                escribir(destino.join(f), &b)?;
            }
        }
        for o in &ORIGINALES[2..] {
            let mut f = File::open(origen.join(o.ruta)).map_err(|e| frase!(NoLee, o.ruta, e))?;
            copiar(&mut f, &destino.join(o.ruta), o, &mut hecho, total, c)?;
        }
    } else {
        let disco = nod::Disc::new(origen).map_err(|_| frase!(NoLegible))?;
        let mut cabecera = disco.header().raw_o_cero();
        cabecera.resize(256, 0);
        escribir(destino.join("disc/header.bin"), &cabecera)?;
        escribir(destino.join("disc/region.bin"), disco.region().map_or(&[][..], |x| &x[..]))?;
        let mut p = abrir(origen)?;
        let meta = p.meta().map_err(|_| frase!(NoLegible))?;
        escribir(destino.join("sys/boot.bin"), &meta.raw_boot[..])?;
        escribir(destino.join("sys/bi2.bin"), &meta.raw_bi2[..])?;
        escribir(destino.join("sys/apploader.img"), &meta.raw_apploader)?;
        escribir(destino.join("sys/main.dol"), &meta.raw_dol)?;
        escribir(destino.join("sys/fst.bin"), &meta.raw_fst)?;
        for (f, b) in [("ticket.bin", &meta.raw_ticket), ("tmd.bin", &meta.raw_tmd), ("cert.bin", &meta.raw_cert_chain), ("h3.bin", &meta.raw_h3_table)] {
            if let Some(b) = b {
                escribir(destino.join(f), b)?;
            }
        }
        let fst = meta.fst().map_err(|_| frase!(NoLegible))?;
        for o in &ORIGINALES[2..] {
            let (_, nodo) = fst.find(o.ruta.trim_start_matches("files")).ok_or(frase!(CopiaModificada, o.ruta))?;
            let mut f = p.open_file(nodo).map_err(|e| frase!(NoLee, o.ruta, e))?;
            copiar(&mut f, &destino.join(o.ruta), o, &mut hecho, total, c)?;
        }
    }
    // Lo que se acaba de copiar de sys/ tambien se vuelve a mirar, ya en su sitio.
    let informe = verificar(&destino);
    if !informe.bien {
        return Err(informe.resumen);
    }
    sellar(&destino)
}

fn sellar(carpeta: &Path) -> Result<(), Frase> {
    let e = estado(carpeta).ok_or(frase!(CopiaModificada, "files"))?;
    escribir(carpeta.join(FICHA), e.as_bytes())
}

/// Lo mismo que extraer, cuando la carpeta elegida ya es la del juego: solo se comprueba.
fn comprobar(carpeta: &Path, c: &Canal) -> Result<(), Frase> {
    let total = ORIGINALES.iter().map(|o| o.bytes).sum::<u64>();
    let (mut hecho, mut trozo) = (0u64, vec![0u8; 4 << 20]);
    for o in ORIGINALES {
        let mut f = File::open(carpeta.join(o.ruta)).map_err(|e| frase!(NoLee, o.ruta, e))?;
        let mut suma = Sha256::new();
        loop {
            c.seguir()?;
            let k = f.read(&mut trozo).map_err(|e| frase!(NoLee, o.ruta, e))?;
            if k == 0 {
                break;
            }
            suma.update(&trozo[..k]);
            hecho += k as u64;
            c.avance(1, (hecho as f64 / total as f64 * 100.0) as f32, frase!(Comprobando, o.ruta), megas(hecho, total));
        }
        if hex(&suma.finalize()) != o.sha256 {
            return Err(frase!(CopiaModificada, o.ruta));
        }
    }
    sellar(carpeta)
}

trait Cabecera {
    fn raw_o_cero(&self) -> Vec<u8>;
}
impl Cabecera for nod::DiscHeader {
    /// Los campos que usa el juego, en el formato del disco.
    fn raw_o_cero(&self) -> Vec<u8> {
        let mut b = vec![0u8; 256];
        b[..6].copy_from_slice(&self.game_id);
        b[6] = self.disc_num;
        b[7] = self.disc_version;
        b[8] = self.audio_streaming;
        b[9] = self.audio_stream_buf_size;
        b[0x18..0x1c].copy_from_slice(&self.wii_magic);
        b[0x1c..0x20].copy_from_slice(&self.gcn_magic);
        b[0x20..0x60].copy_from_slice(&self.game_title);
        b[0x60] = self.no_partition_hashes;
        b[0x61] = self.no_partition_encryption;
        b
    }
}
