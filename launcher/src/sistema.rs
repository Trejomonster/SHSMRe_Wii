//! Lo que se le pregunta o se le pide a Windows.

use crate::{canal::{Aviso, Canal}, frase, rutas::{Rutas, DLL}, textos::{t, Frase, T}};
use std::{ffi::c_void, fs::File, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Command, Stdio}, thread};
use windows::{
    core::{w, Interface, Result as Win, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Dxgi::*, Gdi::*},
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{Com::*, LibraryLoader::*, Power::*, Registry::*, SystemInformation::*, Threading::{CREATE_NEW_CONSOLE, CREATE_NO_WINDOW}},
        UI::{Shell::{Common::COMDLG_FILTERSPEC, *}, WindowsAndMessaging::{GetForegroundWindow, SW_SHOWNORMAL}},
    },
};

/// Memoria libre en GB.
pub fn memoria_libre() -> f64 {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { let _ = GlobalMemoryStatusEx(&mut m); }
    m.ullAvailPhys as f64 / (1u64 << 30) as f64
}

pub fn disco_libre(carpeta: &Path) -> Option<u64> {
    let mut libre = 0;
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(carpeta.as_os_str()), Some(&mut libre), None, None).ok()? };
    Some(libre)
}

/// Ancho, alto y Hz del monitor donde esta la ventana.
pub fn monitor() -> (u32, u32, u32) {
    unsafe {
        let m = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
        let mut i = MONITORINFOEXW::default();
        i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let _ = GetMonitorInfoW(m, &mut i as *mut _ as *mut MONITORINFO);
        let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        if EnumDisplaySettingsW(PCWSTR(i.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut d).as_bool() {
            return (d.dmPelsWidth, d.dmPelsHeight, d.dmDisplayFrequency);
        }
    }
    (1920, 1080, 60)
}

/// Hay una grafica con Vulkan. Lo mira otro proceso: cargar el controlador aqui gastaria memoria para nada.
pub fn hay_vulkan() -> bool {
    let Ok(exe) = std::env::current_exe() else { return true };
    let s = Command::new(exe).arg("--vulkan").creation_flags(CREATE_NO_WINDOW.0).status();
    // Ante la duda, que decida el juego.
    !s.is_ok_and(|s| s.code() == Some(SIN_VULKAN))
}
pub const SIN_VULKAN: i32 = 3;

/// Lo que hace ese otro proceso.
pub fn mirar_vulkan() -> i32 {
    #[repr(C)]
    struct Info { tipo: u32, sig: *const c_void, marcas: u32, app: *const c_void, capas: u32, pcapas: *const c_void, ext: u32, pext: *const c_void }
    type Crear = unsafe extern "system" fn(*const Info, *const c_void, *mut *mut c_void) -> i32;
    type Listar = unsafe extern "system" fn(*mut c_void, *mut u32, *mut *mut c_void) -> i32;
    type Datos = unsafe extern "system" fn(*mut c_void, *mut u32);
    unsafe {
        let Ok(d) = LoadLibraryExW(w!("vulkan-1.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return SIN_VULKAN };
        let (Some(crear), Some(listar), Some(datos)) = (
            GetProcAddress(d, windows::core::s!("vkCreateInstance")),
            GetProcAddress(d, windows::core::s!("vkEnumeratePhysicalDevices")),
            GetProcAddress(d, windows::core::s!("vkGetPhysicalDeviceProperties")),
        ) else { return SIN_VULKAN };
        let (crear, listar, datos): (Crear, Listar, Datos) = (std::mem::transmute(crear), std::mem::transmute(listar), std::mem::transmute(datos));
        let nada = std::ptr::null();
        let info = Info { tipo: 1, sig: nada, marcas: 0, app: nada, capas: 0, pcapas: nada, ext: 0, pext: nada };
        let mut vk = std::ptr::null_mut();
        if crear(&info, nada, &mut vk) != 0 { return SIN_VULKAN; }
        let (mut n, mut l) = (16u32, [std::ptr::null_mut(); 16]);
        if listar(vk, &mut n, l.as_mut_ptr()) < 0 { return SIN_VULKAN; }
        // El quinto dato es el tipo; 4 es una imitacion hecha con el procesador.
        let real = l[..n as usize].iter().any(|g| {
            let mut p = [0u32; 512];
            datos(*g, p.as_mut_ptr());
            p[4] != 4
        });
        if real { 0 } else { SIN_VULKAN }
    }
}

/// El Control inteligente de aplicaciones de Windows 11, que bloquea lo que no lleva firma. Solo se lee.
pub fn control_apps() -> bool {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, w!("SYSTEM\\CurrentControlSet\\Control\\CI\\Policy"), w!("VerifiedAndReputablePolicyState"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut c_void), Some(&mut n)).is_ok() && v == 1
    }
}

/// Mientras dura la obra, que el PC no se suspenda solo. Vale para el hilo que lo pide.
pub fn despierto(si: bool) {
    unsafe { SetThreadExecutionState(if si { ES_CONTINUOUS | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }); }
}

pub struct Equipo {
    /// Hasta que se comprueba, se supone que si.
    pub vulkan: bool,
    pub grafica: String,
    pub procesador: String,
    pub monitor: (u32, u32, u32),
    pub monitores: Vec<crate::pantalla::Monitor>,
    pub salidas: Vec<crate::salidas::Salida>,
}

pub fn equipo() -> Equipo {
    let corta = |s: &str| s.replace("(R)", "").replace("(TM)", "").replace("(r)", "").split_whitespace().collect::<Vec<_>>().join(" ");
    let grafica = unsafe {
        CreateDXGIFactory1::<IDXGIFactory1>().ok().and_then(|f| {
            // La de mas memoria es la que usa el juego.
            (0..8).map_while(|i| f.EnumAdapters1(i).ok()).filter_map(|a| a.GetDesc1().ok())
                .filter(|d| d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0)
                .max_by_key(|d| d.DedicatedVideoMemory)
        })
    }
    .map(|d| {
        let n = String::from_utf16_lossy(&d.Description);
        let gb = (d.DedicatedVideoMemory as f64 / (1u64 << 30) as f64).round();
        corta(n.trim_end_matches('\0')) + &if gb >= 1.0 { format!(" ({gb} GB)") } else { String::new() }
    })
    .unwrap_or("-".into());
    let mut b = [0u16; 128];
    let mut n = size_of_val(&b) as u32;
    unsafe {
        let _ = RegGetValueW(HKEY_LOCAL_MACHINE, w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"), w!("ProcessorNameString"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut c_void), Some(&mut n));
    }
    let nombre = String::from_utf16_lossy(&b);
    let nombre = corta(nombre.split('\0').next().unwrap_or(""));
    let nombre = nombre.split(" @ ").next().unwrap_or("").split(" with ").next().unwrap_or("").to_string();
    let procesador = if is_x86_feature_detected!("avx2") { nombre + " · AVX2" } else { nombre };
    Equipo { vulkan: true, grafica, procesador, monitor: monitor(), monitores: crate::pantalla::monitores(), salidas: crate::salidas::lista() }
}

/// Dialogo de Windows para elegir la imagen del disco o la carpeta.
pub fn elegir(ventana: HWND, carpeta: bool, idioma: usize) -> Option<PathBuf> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let op = d.GetOptions().ok()?;
        d.SetOptions(op | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | if carpeta { FOS_PICKFOLDERS } else { FILEOPENDIALOGOPTIONS(0) }).ok()?;
        d.SetTitle(&HSTRING::from(t(idioma, if carpeta { T::BotonCarpeta } else { T::BotonImagen }))).ok()?;
        let (a, b) = (HSTRING::from(t(idioma, T::FiltroImagen)), HSTRING::from(t(idioma, T::FiltroTodo)));
        if !carpeta {
            d.SetFileTypes(&[
                COMDLG_FILTERSPEC { pszName: PCWSTR(a.as_ptr()), pszSpec: w!("*.iso;*.wbfs;*.rvz;*.wia;*.ciso;*.gcz;*.gcm;*.nfs;*.wbf1") },
                COMDLG_FILTERSPEC { pszName: PCWSTR(b.as_ptr()), pszSpec: w!("*.*") },
            ]).ok()?;
        }
        d.Show(Some(ventana)).ok()?;
        ruta(d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?)
    }
}

unsafe fn ruta(p: PWSTR) -> Option<PathBuf> {
    let s = p.to_hstring().to_os_string();
    CoTaskMemFree(Some(p.0 as *const c_void));
    Some(s.into())
}

pub fn abrir(que: &Path) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(que.as_os_str()), None, None, SW_SHOWNORMAL); }
}

/// Acceso directo al launcher en el Escritorio.
pub fn atajo() -> Win<()> {
    unsafe {
        let exe = std::env::current_exe().unwrap_or_default();
        let e: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        e.SetPath(&HSTRING::from(exe.as_os_str()))?;
        e.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(Path::new("")).as_os_str()))?;
        e.SetDescription(w!("Silent Hill: Shattered Memories (Wii)"))?;
        let escritorio = ruta(SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None)?).unwrap_or_default();
        e.cast::<IPersistFile>()?.Save(&HSTRING::from(escritorio.join("SHSMRe_Wii.lnk").as_os_str()), true)
    }
}

/// Abre el juego y avisa cuando se cierra. Vive por su cuenta: cerrar el launcher no lo cierra.
pub fn jugar(r: &Rutas, consola: bool, c: &Canal) -> Result<(), Frase> {
    let mut o = Command::new(r.a(r.motor));
    o.current_dir(&r.raiz);
    o.args(["--game", r.juego, "--module", &format!("{}/{DLL}", r.modulo), "--user-dir", r.usuario, "--graphics", "Vulkan"]);
    // Si se cambian las teclas dentro del juego, es este programa quien las dibuja (game_settings.cpp).
    if let Ok(yo) = std::env::current_exe() { o.env("SHSMRE_LAUNCHER", yo); }
    if consola {
        o.creation_flags(CREATE_NEW_CONSOLE.0);
    } else {
        o.creation_flags(CREATE_NO_WINDOW.0).stdin(Stdio::null());
        if let Ok(f) = File::create(r.registro()) {
            if let Ok(g) = f.try_clone() {
                o.stdout(g).stderr(f);
            }
        }
    }
    let mut h = o.spawn().map_err(|e| frase!(NoArranca, e))?;
    let c = c.clone();
    thread::spawn(move || {
        let codigo = h.wait().ok().and_then(|s| s.code()).unwrap_or(0);
        c.mandar(Aviso::FinJuego(if codigo == 0 { Ok(()) } else if control_apps() { Err(frase!(ControlApps)) } else { Err(frase!(CierreMalo, format!("{:#x}", codigo as u32))) }));
    });
    Ok(())
}

