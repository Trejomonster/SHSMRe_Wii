//! Las salidas de sonido encendidas: altavoces, auriculares, monitores y el altavoz del DualSense, que
//! por cable USB es una mas. Lo enciende el motor.

use windows::{
    core::{Result as Win, GUID},
    Win32::{
        Foundation::PROPERTYKEY,
        Media::Audio::{eConsole, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE},
        System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER, STGM_READ},
    },
};

const NOMBRE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Salida {
    /// La misma que usa el motor.
    pub id: String,
    pub nombre: String,
}

/// La elegida, o la de Windows si no tiene id. Con el nombre se la encuentra aunque le cambie la id.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Eleccion { pub id: String, pub nombre: String }
impl Eleccion {
    /// Donde esta en la lista. El motor la busca igual.
    pub fn en(&self, l: &[Salida]) -> Option<usize> {
        l.iter().position(|s| s.id == self.id).or_else(|| l.iter().position(|s| !self.nombre.is_empty() && sin_numero(&s.nombre) == sin_numero(&self.nombre)))
    }
}

/// Las encendidas, con la que usa Windows primero.
pub fn lista() -> Vec<Salida> { unsafe { preguntar() }.unwrap_or_default() }

unsafe fn preguntar() -> Win<Vec<Salida>> {
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
    let suya = e.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|d| id(&d)).unwrap_or_default();
    let c = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    let mut l = vec![];
    for i in 0..c.GetCount()? {
        let d = c.Item(i)?;
        let (Ok(id), Ok(p)) = (id(&d), d.OpenPropertyStore(STGM_READ)) else { continue };
        let nombre = p.GetValue(&NOMBRE).map(|v| v.to_string()).ok().filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone());
        l.push(Salida { nombre, id });
    }
    l.sort_by_key(|s| s.id != suya);
    Ok(l)
}

unsafe fn id(d: &IMMDevice) -> Win<String> {
    let p = d.GetId()?;
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as _));
    Ok(s)
}

/// En otro puerto USB, Windows numera el aparato: "Altavoces (2- Nombre)".
fn sin_numero(n: &str) -> String {
    let Some((a, b)) = n.rsplit_once('(') else { return n.into() };
    let resto = b.trim_start_matches(|c: char| c.is_ascii_digit());
    match resto.strip_prefix("- ") { Some(r) if resto.len() < b.len() => format!("{a}({r}"), _ => n.into() }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn mismo_aparato() {
        for (a, b) in [("Altavoces (2- DualSense)", "Altavoces (DualSense)"), ("X (12- Y)", "X (Y)"), ("X (2 Y)", "X (2 Y)"), ("X (- Y)", "X (- Y)"), ("Solo", "Solo")] { assert_eq!(sin_numero(a), b); }
        let s = |id: &str, n: &str| Salida { id: id.into(), nombre: n.into() };
        let l = [s("a", "Altavoces (Uno)"), s("b", "Altavoces (3- Dos)")];
        let e = |id: &str, n: &str| Eleccion { id: id.into(), nombre: n.into() }.en(&l);
        assert_eq!([e("b", "Altavoces (Uno)"), e("z", "Altavoces (Dos)"), e("z", ""), e("", "")], [Some(1), Some(1), None, None]);
    }
}
