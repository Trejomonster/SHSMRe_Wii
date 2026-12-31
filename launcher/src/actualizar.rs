//! Actualizaciones del launcher: mira las versiones publicadas en GitHub, baja la ultima, comprueba que
//! llego entera y la pone en lugar de la que hay. El juego construido, las partidas y los ajustes no se tocan.

use crate::{
    canal::{Aviso, Canal},
    frase, juego,
    proceso::{correr, orden},
    rutas::Rutas,
    textos::Frase,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Stdio,
    thread,
    time::Duration,
};
use windows::{
    core::{Result as Win, HSTRING},
    Data::Json::{JsonArray, JsonObject},
};

/// Va aparte de la de Cargo.toml, que no admite la cuarta cifra: la de los arreglos pequeños, como en 0.9.3.1.
const PUBLICADA: &str = "0.9.4";
// Las variables son solo para las pruebas: se fijan al compilar, y sin ellas no hay forma de cambiarlo.
pub const VERSION: &str = match option_env!("SHSMRE_TEST_VERSION") { Some(v) => v, None => PUBLICADA };
const LISTA: &str = match option_env!("SHSMRE_TEST_RELEASES") { Some(u) => u, None => "https://api.github.com/repos/Trejomonster/SHSMRe_Wii/releases?per_page=30" };
const DESCARGAS: &str = match option_env!("SHSMRE_TEST_DOWNLOADS") { Some(u) => u, None => "https://github.com/Trejomonster/SHSMRe_Wii/releases/download/" };
const PROTOCOLO: &str = if option_env!("SHSMRE_TEST_RELEASES").is_some() { "=http,https" } else { "=https" };
pub const PAGINA: &str = "https://github.com/Trejomonster/SHSMRe_Wii/releases/latest";

const ZIP: &str = "SHSMRe_Wii.zip";
const CARPETA_ZIP: &str = "SHSMRe_Wii";
const EXE: &str = "SHSMRe_Wii.exe";
/// Donde se trabaja, dentro de la carpeta del launcher.
const OBRA: &str = "update";
/// Ahi, un archivo vacio que dice que se cambio todo.
const HECHO: &str = "done";
/// Lo de quien juega. Una version nueva no puede traer nada con estos nombres.
const INTOCABLE: [&str; 8] = ["game", "module", "user", "build", "launcher.ini", "game.log", "recompdata", OBRA];

type Numero = [u32; 4];

/// Una version publicada y lo que cambia en ella.
#[derive(Clone, Debug, PartialEq)]
pub struct Version { pub nombre: String, pub cambios: Vec<String> }

/// Lo que hay por delante de esta version. Se baja solo la ultima, que las lleva todas.
#[derive(Clone, Debug, PartialEq)]
pub struct Nueva { pub versiones: Vec<Version>, pub url: String, pub sha256: String, pub bytes: u64 }
impl Nueva { pub fn nombre(&self) -> &str { &self.versiones[0].nombre } }

/// Si otro launcher se encarga de instalar esto, tambien se encarga de actualizarlo.
pub fn disponible(r: &Rutas) -> bool { r.datos.is_empty() && std::env::var_os("RECOMPLAUNCHER").is_none() }

fn numero(s: &str) -> Option<Numero> {
    let mut l = s.trim().trim_start_matches('v').split('.').map(|x| x.parse().ok());
    let n = [l.next()??, l.next()??, l.next().unwrap_or(Some(0))?, l.next().unwrap_or(Some(0))?];
    l.next().is_none().then_some(n)
}

/// La cuarta cifra solo se escribe si la hay.
fn nombre(n: Numero) -> String { n[..if n[3] > 0 { 4 } else { 3 }].iter().map(u32::to_string).collect::<Vec<_>>().join(".") }

fn sistema(programa: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32").join(programa)
}

/// Pregunta a GitHub. `None`: esta es la ultima.
pub fn buscar(idioma: &str) -> Result<Option<Nueva>, Frase> {
    let mut o = orden(&sistema("curl.exe"), Path::new("."));
    o.args(["--fail", "--location", "--silent", "--proto", PROTOCOLO, "--connect-timeout", "10", "--max-time", "25", "--header", "Accept: application/vnd.github+json", LISTA]);
    o.stderr(Stdio::null());
    let s = o.output().ok().filter(|s| s.status.success()).ok_or(frase!(ActSinRed))?;
    elegir(&String::from_utf8_lossy(&s.stdout), VERSION, idioma).map_err(|_| frase!(ActSinRed))
}

/// De la lista de GitHub, las versiones mas nuevas que `actual`, de la ultima a la primera.
fn elegir(json: &str, actual: &str, idioma: &str) -> Win<Option<Nueva>> {
    let texto = |o: &JsonObject, k: &str| o.GetNamedString(&HSTRING::from(k)).map(|s| s.to_string_lossy()).unwrap_or_default();
    let si = |o: &JsonObject, k: &str| o.GetNamedBoolean(&HSTRING::from(k)).unwrap_or(false);
    let actual = numero(actual).unwrap_or_default();
    let lista = JsonArray::Parse(&HSTRING::from(json))?;
    let mut l = vec![];
    for i in 0..lista.Size()? {
        let v = lista.GetObjectAt(i)?;
        if si(&v, "draft") || si(&v, "prerelease") { continue; }
        let Some(n) = numero(&texto(&v, "tag_name")).filter(|n| *n > actual) else { continue };
        // Mientras se esta publicando, puede que el archivo no este todavia.
        let archivos = v.GetNamedArray(&HSTRING::from("assets"))?;
        for j in 0..archivos.Size()? {
            let a = archivos.GetObjectAt(j)?;
            let (url, suma) = (texto(&a, "browser_download_url"), texto(&a, "digest"));
            let Some(suma) = suma.strip_prefix("sha256:").filter(|s| s.len() == 64) else { continue };
            if texto(&a, "name") != ZIP || !url.starts_with(DESCARGAS) { continue; }
            let bytes = a.GetNamedNumber(&HSTRING::from("size"))? as u64;
            l.push((n, texto(&v, "body"), url, suma.to_lowercase(), bytes));
        }
    }
    l.sort_by_key(|x| std::cmp::Reverse(x.0));
    let versiones = l.iter().map(|x| Version { nombre: nombre(x.0), cambios: cambios(&x.1, idioma) }).collect();
    Ok(l.into_iter().next().map(|(_, _, url, sha256, bytes)| Nueva { versiones, url, sha256, bytes }))
}

/// Las novedades de las notas de una version: su primera lista o, si la hay, la de ese idioma, que va
/// en un comentario que GitHub no enseña ("<!-- es", la lista y "-->").
fn cambios(notas: &str, idioma: &str) -> Vec<String> {
    let notas = notas.replace('\r', "");
    let (mut fuera, mut suyas) = (String::new(), None);
    let mut resto = notas.as_str();
    while let Some((antes, tras)) = resto.split_once("<!--") {
        let (dentro, sigue) = tras.split_once("-->").unwrap_or((tras, ""));
        fuera += antes;
        if let Some((i, lista)) = dentro.trim_start().split_once('\n') {
            if i.trim() == idioma { suyas = Some(lista); }
        }
        resto = sigue;
    }
    fuera += resto;
    let lista = |s: &str| -> Vec<String> {
        s.lines().map(str::trim).skip_while(|l| vineta(l).is_none()).take_while(|l| vineta(l).is_some()).filter_map(vineta).map(llano).collect()
    };
    suyas.map(lista).filter(|l| !l.is_empty()).unwrap_or_else(|| lista(&fuera))
}
fn vineta(l: &str) -> Option<&str> { l.strip_prefix("- ").or(l.strip_prefix("* ")) }

/// Sin las marcas de Markdown: de un enlace queda su texto.
fn llano(s: &str) -> String {
    let mut o = String::new();
    let mut resto = s;
    while let Some(i) = resto.find("](") {
        let (Some(a), Some(z)) = (resto[..i].rfind('['), resto[i..].find(')')) else { break };
        o += &resto[..a];
        o += &resto[a + 1..i];
        resto = &resto[i + z + 1..];
    }
    (o + resto).replace("**", "").replace('`', "").trim().to_string()
}

/// Baja la version nueva y la instala. Devuelve el .exe que hay que abrir.
pub fn actualizar(r: &Rutas, n: &Nueva, c: &Canal) -> Result<PathBuf, Frase> {
    let obra = r.raiz.join(OBRA);
    let r = bajar(r, &obra, n, c).and_then(|_| {
        c.seguir()?;
        c.mandar(Aviso::Bajada(100.0, None));
        poner(&r.raiz, &obra)
    });
    if r.is_err() { quitar(&obra); }
    r
}

fn bajar(r: &Rutas, obra: &Path, n: &Nueva, c: &Canal) -> Result<(), Frase> {
    const HACE_FALTA: u64 = 700_000_000;
    if crate::sistema::disco_libre(&r.raiz).is_some_and(|l| l < HACE_FALTA) { return Err(frase!(SinEspacio, format!("{:.1}", HACE_FALTA as f64 / 1e9))); }
    quitar(obra);
    fs::create_dir_all(obra.join("new")).map_err(|e| frase!(NoEscribe, OBRA, e))?;
    let zip = obra.join(ZIP);
    let mut o = orden(&sistema("curl.exe"), obra);
    o.args(["--fail", "--location", "--silent", "--retry", "3", "--connect-timeout", "20", "--speed-limit", "1000", "--speed-time", "30", "--proto", PROTOCOLO, "--output", ZIP, &n.url]);
    correr(o, "curl", c, || {
        let b = fs::metadata(&zip).map_or(0, |m| m.len());
        c.mandar(Aviso::Bajada((b as f64 / n.bytes.max(1) as f64 * 100.0).min(100.0) as f32, Some(juego::megas(b, n.bytes))));
    })
    .map_err(|e| if c.cancelado() { e } else { frase!(ActSinRed) })?;
    c.mandar(Aviso::Bajada(100.0, None));
    if fs::read(&zip).map(|b| juego::sha256(&b)).ok().as_ref() != Some(&n.sha256) { return Err(frase!(ActMala)); }
    let mut o = orden(&sistema("tar.exe"), obra);
    o.args(["-xf", ZIP, "-C", "new"]);
    correr(o, "tar", c, || {})
}

/// Windows tarda a veces en soltar un archivo recien hecho, por ejemplo mientras lo mira el antivirus.
fn mover(de: &Path, a: &Path) -> std::io::Result<()> {
    let mut n = 0;
    loop {
        match fs::rename(de, a) {
            Err(_) if n < 20 && de.exists() => { n += 1; thread::sleep(Duration::from_millis(200)); }
            x => return x,
        }
    }
}

/// Cambia cada cosa por la nueva y guarda la vieja en `old`. Si algo falla, todo vuelve a su sitio.
fn poner(raiz: &Path, obra: &Path) -> Result<PathBuf, Frase> {
    let (nuevo, viejo) = (obra.join("new").join(CARPETA_ZIP), obra.join("old"));
    if !nuevo.join(EXE).is_file() || !nuevo.join("tools").is_dir() { return Err(frase!(ActMala)); }
    // Si le cambiaron el nombre al launcher, lo conserva: habra accesos directos que lo usan.
    let mio = std::env::current_exe().ok().filter(|e| e.parent() == Some(raiz)).and_then(|e| Some(e.file_name()?.to_owned())).unwrap_or(EXE.into());
    let mal = |e: std::io::Error| frase!(ActNoPuesta, e);
    fs::create_dir_all(&viejo).map_err(mal)?;
    let mut l: Vec<_> = fs::read_dir(&nuevo).map_err(mal)?.flatten().map(|e| e.file_name()).filter(|n| !INTOCABLE.iter().any(|x| n.eq_ignore_ascii_case(x))).collect();
    // El .exe, al final: mientras no cambie, sigue siendo la version de antes.
    l.sort_by_key(|n| n == EXE);
    let mut hechas: Vec<(PathBuf, PathBuf, PathBuf, bool)> = vec![];
    for n in l {
        let destino = if n == EXE { mio.clone() } else { n.clone() };
        let (de, a, copia) = (nuevo.join(&n), raiz.join(&destino), viejo.join(&destino));
        let habia = a.exists();
        let r = if habia { mover(&a, &copia) } else { Ok(()) }.and_then(|_| mover(&de, &a).inspect_err(|_| if habia { let _ = mover(&copia, &a); }));
        if let Err(e) = r {
            for (de, a, copia, habia) in hechas.into_iter().rev() {
                let _ = mover(&a, &de);
                if habia { let _ = mover(&copia, &a); }
            }
            return Err(mal(e));
        }
        hechas.push((de, a, copia, habia));
    }
    let _ = fs::write(obra.join(HECHO), "");
    Ok(raiz.join(mio))
}

/// Al abrir: quita lo que dejo la actualizacion anterior. Dice si se acaba de actualizar.
pub fn acabar(r: &Rutas) -> bool {
    let obra = r.raiz.join(OBRA);
    if !obra.join(HECHO).exists() {
        // Se apago el PC a medio cambiar: vuelve lo de antes.
        for e in fs::read_dir(obra.join("old")).into_iter().flatten().flatten() {
            let a = r.raiz.join(e.file_name());
            if a.is_dir() { let _ = fs::remove_dir_all(&a); } else { let _ = fs::remove_file(&a); }
            let _ = fs::rename(e.path(), a);
        }
        quitar(&obra);
        return false;
    }
    // El launcher de antes puede tardar un momento en cerrarse del todo.
    thread::spawn(move || for _ in 0..40 {
        quitar(&obra);
        if !obra.exists() { break; }
        thread::sleep(Duration::from_millis(250));
    });
    true
}

/// Solo lo que se crea aqui: si alguien guarda algo suyo en esa carpeta, se queda.
fn quitar(obra: &Path) {
    let _ = fs::remove_file(obra.join(ZIP));
    for d in ["new", "old"] { let _ = fs::remove_dir_all(obra.join(d)); }
    if !obra.join("old").exists() { let _ = fs::remove_file(obra.join(HECHO)); }
    let _ = fs::remove_dir(obra);
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn version(tag: &str, notas: &str, mas: &str) -> String {
        format!(r#"{{"tag_name":"{tag}","body":{notas:?},"draft":false,"prerelease":false,"assets":[{{"name":"SHSMRe_Wii.zip","size":10,"digest":"sha256:{}","browser_download_url":"{DESCARGAS}{tag}/SHSMRe_Wii.zip"}}]{mas}}}"#, "a".repeat(64))
    }

    #[test]
    fn solo_las_mas_nuevas() {
        let j = format!("[{},{},{},{}]", version("v0.9.2", "- dos", ""), version("v0.10.0", "x\n\n- diez\n- once\n\n1. no", ""), version("v0.9.1", "- uno", ""), version("raro", "- no", ""));
        let n = elegir(&j, "0.9.1", "es").unwrap().unwrap();
        assert_eq!(n.versiones.iter().map(|v| v.nombre.as_str()).collect::<Vec<_>>(), ["0.10.0", "0.9.2"]);
        assert_eq!(n.versiones[0].cambios, ["diez", "once"]);
        assert!(n.url.ends_with("v0.10.0/SHSMRe_Wii.zip") && n.bytes == 10);
        assert!(elegir(&j, "0.10.0", "es").unwrap().is_none());
        assert!(elegir("{\"message\":\"rate limit\"}", "0.9.1", "es").is_err());
    }

    #[test]
    fn cuatro_cifras() {
        assert!(PUBLICADA == env!("CARGO_PKG_VERSION") || PUBLICADA.starts_with(concat!(env!("CARGO_PKG_VERSION"), ".")));
        let j = format!("[{},{},{},{}]", version("v0.9.3", "- tres", ""), version("v0.9.3.1", "- uno", ""), version("v0.9.3.10", "- diez", ""), version("v0.9.3.1.1", "- no", ""));
        let hay = |actual| elegir(&j, actual, "es").unwrap().map_or(vec![], |n| n.versiones.into_iter().map(|v| v.nombre).collect());
        assert_eq!(hay("0.9.2"), ["0.9.3.10", "0.9.3.1", "0.9.3"]);
        assert_eq!(hay("0.9.3"), ["0.9.3.10", "0.9.3.1"]);
        assert_eq!(hay("0.9.3.1"), ["0.9.3.10"]);
        assert!(hay("0.9.3.10").is_empty() && hay("0.9.4").is_empty());
    }

    #[test]
    fn no_valen() {
        let bien = version("v1.0.0", "", "");
        for mala in [bien.replace("\"draft\":false", "\"draft\":true"), bien.replace("\"prerelease\":false", "\"prerelease\":true"), bien.replace("sha256:", "md5:"), bien.replace(DESCARGAS, "https://example.com/"), bien.replace("SHSMRe_Wii.zip\",\"size", "otro.zip\",\"size")] {
            assert!(mala != bien && elegir(&format!("[{mala}]"), "0.9.1", "es").unwrap().is_none(), "{mala}");
        }
    }

    #[test]
    fn novedades_en_su_idioma() {
        let n = "What's new:\r\n\r\n- Support for [Rec](https://a.b/c): **ok** `x`.\r\n- Two\r\n\r\n- Later\r\n<!-- es\r\n- Uno\r\n- Dos\r\n-->\r\n<!-- fr\n\n-->";
        assert_eq!(cambios(n, "es"), ["Uno", "Dos"]);
        assert_eq!(cambios(n, "de"), ["Support for Rec: ok x.", "Two"]);
        assert_eq!(cambios(n, "fr"), cambios(n, "de"));
        assert!(cambios("First release.\n\n1. Download", "es").is_empty());
    }

    /// Una carpeta como la de quien juega, con otra version ya extraida en `update`.
    fn carpeta(nombre: &str) -> (PathBuf, PathBuf) {
        let raiz = std::env::temp_dir().join(format!("shsmre-act-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let obra = raiz.join(OBRA);
        for (f, t) in [("SHSMRe_Wii.exe", "viejo"), ("tools/a.txt", "viejo"), ("tools/sobra.txt", "viejo"), ("user/partida", "mia"), ("launcher.ini", "mio")] { escribe(&raiz.join(f), t); }
        for (f, t) in [("SHSMRe_Wii.exe", "nuevo"), ("tools/a.txt", "nuevo"), ("LEEME.txt", "nuevo"), ("user/partida", "ajena"), ("launcher.ini", "ajeno")] { escribe(&obra.join("new").join(CARPETA_ZIP).join(f), t); }
        (raiz, obra)
    }
    fn escribe(f: &Path, t: &str) { fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(f, t).unwrap(); }
    fn lee(raiz: &Path, f: &str) -> String { fs::read_to_string(raiz.join(f)).unwrap_or("-".into()) }

    #[test]
    fn cambia_lo_suyo_y_nada_mas() {
        let (raiz, obra) = carpeta("bien");
        assert_eq!(poner(&raiz, &obra).unwrap(), raiz.join(EXE));
        assert_eq!(["SHSMRe_Wii.exe", "tools/a.txt", "tools/sobra.txt", "LEEME.txt", "user/partida", "launcher.ini"].map(|f| lee(&raiz, f)), ["nuevo", "nuevo", "-", "nuevo", "mia", "mio"]);
        escribe(&obra.join("mio.txt"), "mio");
        assert!(acabar(&Rutas::en(&raiz)));
        for _ in 0..50 { if !obra.join("old").exists() { break; } thread::sleep(Duration::from_millis(50)); }
        assert!(!obra.join("old").exists() && !obra.join("new").exists() && obra.join("mio.txt").exists());
        assert!(!acabar(&Rutas::en(&raiz)));
        fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn si_falla_no_cambia_nada() {
        let (raiz, obra) = carpeta("mal");
        // Un archivo en uso que no deja que lo muevan.
        use std::os::windows::fs::OpenOptionsExt;
        let f = fs::OpenOptions::new().read(true).share_mode(1).open(raiz.join(EXE)).unwrap();
        assert!(poner(&raiz, &obra).is_err());
        drop(f);
        assert_eq!(["SHSMRe_Wii.exe", "tools/a.txt", "tools/sobra.txt", "LEEME.txt"].map(|f| lee(&raiz, f)), ["viejo", "viejo", "viejo", "-"]);
        fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn si_se_apago_a_medias_se_recupera() {
        let (raiz, obra) = carpeta("corte");
        fs::create_dir_all(obra.join("old")).unwrap();
        fs::rename(raiz.join("tools"), obra.join("old/tools")).unwrap();
        escribe(&raiz.join("tools/a.txt"), "nuevo");
        assert!(!acabar(&Rutas::en(&raiz)) && !obra.exists());
        assert_eq!(["tools/a.txt", "tools/sobra.txt", "SHSMRe_Wii.exe"].map(|f| lee(&raiz, f)), ["viejo"; 3]);
        fs::remove_dir_all(&raiz).unwrap();
    }
}
