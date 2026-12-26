//! Donde esta cada cosa. Todo cuelga de la carpeta del launcher, tambien lo que se construye, y las
//! herramientas reciben rutas relativas: asi da igual que la carpeta lleve acentos o espacios.

use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Rutas {
    pub raiz: PathBuf,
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

    pub fn a(&self, relativa: &str) -> PathBuf { self.raiz.join(relativa) }
    pub fn dll(&self) -> PathBuf { self.a(self.modulo).join(DLL) }
    pub fn registro(&self) -> PathBuf { self.raiz.join("game.log") }
    pub fn ajustes(&self) -> PathBuf { self.raiz.join("launcher.ini") }
}
