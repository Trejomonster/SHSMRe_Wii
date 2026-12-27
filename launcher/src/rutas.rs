//! Donde esta cada cosa. Todo cuelga de la carpeta del launcher, tambien lo que se construye, y las
//! herramientas reciben rutas relativas: asi da igual que la carpeta lleve acentos o espacios.

use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Rutas {
    pub raiz: PathBuf,
    /// Dentro de `raiz`, la carpeta de todo lo que se escribe (--data). Vacia, `raiz` misma.
    pub datos: &'static str,
    /// Dentro del proyecto (con `lib/ModernGekko`) se usan sus carpetas, y con ellas las partidas de siempre.
    pub desarrollo: bool,
    /// dolrecomp.exe
    pub traductor: &'static str,
    /// moderngekko-run.exe, con su carpeta Sys al lado
    pub motor: &'static str,
    /// module-template/ y GXRuntime/
    pub plantilla: &'static str,
    /// La carpeta de StaticRecompABI.h
    pub abi: &'static str,
    /// Controles, iconos propios y notas de rendimiento
    pub perfil: &'static str,
    /// El disco extraido
    pub juego: &'static str,
    /// La DLL del juego
    pub modulo: &'static str,
    /// Lo que solo hace falta mientras se construye
    pub obra: &'static str,
    pub compilador: &'static str,
    /// Partidas y configuracion
    pub usuario: &'static str,
}

pub const DLL: &str = "gR5WEA4_recomp.dll";

impl Rutas {
    pub fn nuevas() -> Self {
        let exe = std::env::current_exe().unwrap_or_default();
        Self::en(exe.parent().unwrap_or(Path::new(".")))
    }

    pub fn en(raiz: &Path) -> Self {
        let raiz = raiz.to_path_buf();
        if raiz.join("lib/ModernGekko/build-release/moderngekko-run.exe").exists() {
            Rutas {
                raiz,
                datos: "",
                desarrollo: true,
                traductor: "lib/DolRecomp/build/dolrecomp.exe",
                motor: "lib/ModernGekko/build-release/moderngekko-run.exe",
                plantilla: "lib/ModernGekko/vendor/dolphin",
                abi: "lib/ModernGekko/vendor/dolphin/Source/Core/Core/PowerPC/StaticRecomp",
                perfil: "profiles",
                juego: "extracted/SHSM",
                modulo: "build/modules/R5WEA4",
                obra: "build/launcher-work",
                compilador: "extern/llvm-mingw",
                usuario: "user",
            }
        } else {
            Rutas {
                raiz,
                datos: "",
                desarrollo: false,
                traductor: "tools/dolrecomp.exe",
                motor: "tools/moderngekko-run.exe",
                plantilla: "tools/template",
                abi: "tools/template/StaticRecomp",
                perfil: "tools/profile",
                juego: "game",
                modulo: "module",
                obra: "build",
                compilador: "toolchain",
                usuario: "user",
            }
        }
    }

    /// Con todo lo que se escribe en `datos`, que tiene que estar dentro de la carpeta del launcher: las
    /// herramientas reciben rutas relativas.
    pub fn con_datos(self, datos: &Path) -> Option<Self> {
        let _ = std::fs::create_dir_all(datos);
        let (raiz, datos) = (self.raiz.canonicalize().ok()?, datos.canonicalize().ok()?);
        let d = datos.strip_prefix(&raiz).ok()?.to_str()?.replace('\\', "/");
        if d.is_empty() { return None; }
        let en = |f: &str| -> &'static str { Box::leak(format!("{d}/{f}").into_boxed_str()) };
        Some(Rutas { juego: en("game"), modulo: en("module"), obra: en("build"), usuario: en("user"), datos: Box::leak(d.clone().into_boxed_str()), desarrollo: false, ..self })
    }

    pub fn a(&self, relativa: &str) -> PathBuf { self.raiz.join(relativa) }
    pub fn dll(&self) -> PathBuf { self.a(self.modulo).join(DLL) }
    pub fn registro(&self) -> PathBuf {
        if self.datos.is_empty() { self.raiz.join("game.log") } else { self.a(self.datos).join("logs/game.log") }
    }
    pub fn ajustes(&self) -> PathBuf { self.a(self.datos).join("launcher.ini") }
    /// Donde deja el juego las fotos. Sin --data, en Imagenes.
    pub fn fotos(&self) -> Option<PathBuf> { (!self.datos.is_empty()).then(|| self.a(self.datos).join("photos")) }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn datos_aparte() {
        let raiz = std::env::temp_dir().join(format!("shsmre-rutas-{}", std::process::id()));
        std::fs::create_dir_all(&raiz).unwrap();
        let r = Rutas::en(&raiz);
        assert_eq!((r.registro(), r.ajustes(), r.fotos()), (raiz.join("game.log"), raiz.join("launcher.ini"), None));
        // Fuera de la carpeta del launcher, o ella misma, no vale.
        assert!(r.clone().con_datos(&std::env::temp_dir()).is_none() && r.clone().con_datos(&raiz).is_none());
        let d = r.con_datos(&raiz.join("recompdata")).unwrap();
        assert_eq!((d.juego, d.modulo, d.obra, d.usuario), ("recompdata/game", "recompdata/module", "recompdata/build", "recompdata/user"));
        assert_eq!((d.compilador, d.motor), ("toolchain", "tools/moderngekko-run.exe"));
        assert_eq!(d.ajustes(), raiz.join("recompdata").join("launcher.ini"));
        std::fs::remove_dir_all(&raiz).unwrap();
    }
}
