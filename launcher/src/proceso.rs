//! Lanza las herramientas sin ventana, con prioridad baja y dentro de un "job": si se cancela o se
//! cierra el launcher, no queda ninguna trabajando por detras.

use crate::{canal::Canal, frase, textos::Frase};
use std::{
    ffi::c_void,
    io::Read,
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::Path,
    process::{Child, Command, Stdio},
    sync::OnceLock,
    thread,
    time::Duration,
};
use windows::Win32::{
    Foundation::HANDLE,
    System::JobObjects::*,
    System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW},
};

fn job() -> HANDLE {
    static JOB: OnceLock<isize> = OnceLock::new();
    HANDLE(*JOB.get_or_init(|| unsafe {
        let Ok(j) = CreateJobObjectW(None, None) else { return 0 };
        let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        l.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let _ = SetInformationJobObject(j, JobObjectExtendedLimitInformation, &l as *const _ as *const c_void, size_of_val(&l) as u32);
        j.0 as isize
    }) as *mut c_void)
}

pub fn orden(programa: &Path, carpeta: &Path) -> Command {
    let mut o = Command::new(programa);
    o.current_dir(carpeta).creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0);
    o.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    o
}

pub fn lanzar(mut o: Command, nombre: &str) -> Result<Child, Frase> {
    let h = o.spawn().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { frase!(FaltaHerramienta, nombre) } else { frase!(OrdenMala, nombre, e) })?;
    unsafe { let _ = AssignProcessToJobObject(job(), HANDLE(h.as_raw_handle())); }
    Ok(h)
}

/// Corre una herramienta hasta el final. `cada` se llama unas diez veces por segundo.
pub fn correr(o: Command, nombre: &str, c: &Canal, mut cada: impl FnMut()) -> Result<(), Frase> {
    c.seguir()?;
    let mut h = lanzar(o, nombre)?;
    let lector = |mut f: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut b = vec![];
            let _ = f.read_to_end(&mut b);
            String::from_utf8_lossy(&b).into_owned()
        })
    };
    let salida = h.stdout.take().map(|f| lector(Box::new(f)));
    let errores = h.stderr.take().map(|f| lector(Box::new(f)));
    let codigo = loop {
        if c.cancelado() {
            let _ = h.kill();
            let _ = h.wait();
            return Err(frase!(Cancelado));
        }
        match h.try_wait() {
            Ok(Some(s)) => break s.code().unwrap_or(-1),
            Ok(None) => thread::sleep(Duration::from_millis(if nombre == "clang" { 20 } else { 100 })),
            Err(e) => return Err(frase!(OrdenMala, nombre, e)),
        }
        cada();
    };
    let mut texto = errores.and_then(|x| x.join().ok()).unwrap_or_default();
    texto += &salida.and_then(|x| x.join().ok()).unwrap_or_default();
    if codigo == 0 {
        return Ok(());
    }
    // Solo si algo falla interesa lo que dijo la herramienta.
    for l in texto.lines().filter(|l| !l.trim().is_empty()).take(25) {
        c.mandar(crate::canal::Aviso::Salida(l.to_string()));
    }
    Err(frase!(OrdenMala, nombre, codigo as u32 as i64))
}
