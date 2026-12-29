//! Alta y baja de las voces en el registro de Windows.
//!
//! SAPI busca las voces en `HKEY_LOCAL_MACHINE`, así que hace falta permiso de
//! administrador. Hay dos registros separados, el de los programas de 64 bits y
//! el de los de 32, y en cada uno se da de alta la DLL que le toca.

use crate::com::{ancha, CLASE_TEXTO};
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};
use tiresias::idiomas;
use tiresias::voces::{Voz, VOCES};

type Clave = *mut c_void;

/// `HKEY_LOCAL_MACHINE` y `HKEY_CURRENT_USER`.
pub const EQUIPO: isize = 0x8000_0002u32 as i32 as isize;
pub const USUARIO: isize = 0x8000_0001u32 as i32 as isize;

const VISTA_64: u32 = 0x100;
const VISTA_32: u32 = 0x200;
const LEER: u32 = 0x2_0019;
const TODO: u32 = 0xF_003F;

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(k: Clave, sub: *const u16, r: u32, clase: *const u16, op: u32, acceso: u32, seg: *const c_void, sal: *mut Clave, disp: *mut u32) -> i32;
    fn RegOpenKeyExW(k: Clave, sub: *const u16, op: u32, acceso: u32, sal: *mut Clave) -> i32;
    fn RegSetValueExW(k: Clave, nombre: *const u16, r: u32, tipo: u32, datos: *const u8, n: u32) -> i32;
    fn RegQueryValueExW(k: Clave, nombre: *const u16, r: *mut u32, tipo: *mut u32, datos: *mut u8, n: *mut u32) -> i32;
    fn RegEnumKeyExW(k: Clave, i: u32, nombre: *mut u16, n: *mut u32, r: *mut u32, clase: *mut u16, nc: *mut u32, fecha: *mut u64) -> i32;
    fn RegDeleteTreeW(k: Clave, sub: *const u16) -> i32;
    fn RegCloseKey(k: Clave) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultLocaleName(p: *mut u16, n: i32) -> i32;
    fn GetUserDefaultUILanguage() -> u16;
}

/// Error de Windows, con su número.
pub type Resultado<T> = Result<T, std::io::Error>;

fn bien(r: i32) -> Resultado<()> {
    if r == 0 { Ok(()) } else { Err(std::io::Error::from_raw_os_error(r)) }
}

struct Abierta(Clave);

impl Drop for Abierta {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

impl Abierta {
    fn crear(raiz: isize, ruta: &str, vista: u32) -> Resultado<Abierta> {
        let mut k = null_mut();
        bien(unsafe { RegCreateKeyExW(raiz as Clave, ancha(ruta).as_ptr(), 0, null(), 0, TODO | vista, null(), &mut k, null_mut()) })?;
        Ok(Abierta(k))
    }
    fn abrir(raiz: isize, ruta: &str, acceso: u32) -> Option<Abierta> {
        let mut k = null_mut();
        bien(unsafe { RegOpenKeyExW(raiz as Clave, ancha(ruta).as_ptr(), 0, acceso, &mut k) }).ok()?;
        Some(Abierta(k))
    }
    /// Escribe una cadena; el nombre vacío es el valor predeterminado.
    fn poner(&self, nombre: &str, valor: &str) -> Resultado<()> {
        let v = ancha(valor);
        bien(unsafe { RegSetValueExW(self.0, ancha(nombre).as_ptr(), 0, 1, v.as_ptr().cast(), (v.len() * 2) as u32) })
    }
    fn leer(&self, nombre: &str) -> Option<String> {
        let mut b = vec![0u16; 4096];
        let (mut n, mut tipo) = ((b.len() * 2) as u32, 0);
        bien(unsafe { RegQueryValueExW(self.0, ancha(nombre).as_ptr(), null_mut(), &mut tipo, b.as_mut_ptr().cast(), &mut n) }).ok()?;
        b.truncate(n as usize / 2);
        (tipo == 1).then(|| String::from_utf16_lossy(&b).trim_end_matches('\0').to_string())
    }
    fn hijas(&self) -> Vec<String> {
        let mut v = Vec::new();
        loop {
            let (mut b, mut n) = ([0u16; 256], 256);
            if unsafe { RegEnumKeyExW(self.0, v.len() as u32, b.as_mut_ptr(), &mut n, null_mut(), null_mut(), null_mut(), null_mut()) } != 0 {
                return v;
            }
            v.push(String::from_utf16_lossy(&b[..n as usize]));
        }
    }
    fn borrar(&self, hija: &str) -> Resultado<()> {
        match unsafe { RegDeleteTreeW(self.0, ancha(hija).as_ptr()) } {
            2 => Ok(()), // no estaba
            r => bien(r),
        }
    }
}

/// Código de idioma de Windows de cada idioma del motor. Los dialectos sin código
/// propio llevan el de su lengua: el nombre de la voz los distingue.
const CODIGOS: [(&str, u16); 25] = [
    ("es-ES", 0x0C0A), ("es-MX", 0x080A), ("en-US", 0x0409), ("en-GB", 0x0809), ("pt-BR", 0x0416),
    ("pt-PT", 0x0816), ("fr-FR", 0x040C), ("it-IT", 0x0410), ("de-DE", 0x0407), ("ca-ES", 0x0403),
    ("gl-ES", 0x0456), ("es-ES-andaluz", 0x0C0A), ("es-IC", 0x0C0A), ("es-US", 0x540A), ("es-AR", 0x2C0A),
    ("es-CO", 0x240A), ("es-CU", 0x5C0A), ("es-CL", 0x340A), ("es-PE", 0x280A), ("es-419", 0x580A),
    ("ca-ES-valencia", 0x0803), ("ca-ES-balear", 0x0403), ("eu-ES", 0x042D), ("fr-CA", 0x0C0C), ("fi-FI", 0x040B),
];

pub fn codigo_de(idioma: &str) -> u16 {
    CODIGOS.iter().find(|c| c.0 == idioma).map_or(0x0C0A, |c| c.1)
}

/// Idioma del motor para un código de Windows: el mismo o, si no, uno de la misma
/// lengua. Vacío si el motor no la habla.
pub fn idioma_de(codigo: u16) -> &'static str {
    let igual = CODIGOS.iter().find(|c| c.1 == codigo);
    igual.or_else(|| CODIGOS.iter().find(|c| c.1 & 0x3FF == codigo & 0x3FF)).map_or("", |c| c.0)
}

/// ¿Está Windows en español? Decide el idioma de los nombres y del programa.
pub fn en_espanol() -> bool {
    unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x0A }
}

/// Las voces que se ofrecen a los programas: todas las combinaciones de estos
/// idiomas y estos personajes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Seleccion {
    pub idiomas: Vec<String>,
    pub voces: Vec<String>,
}

impl Default for Seleccion {
    /// Todos los personajes en el idioma de Windows y en inglés.
    fn default() -> Self {
        let mut b = [0u16; 85];
        let n = unsafe { GetUserDefaultLocaleName(b.as_mut_ptr(), 85) }.max(1) as usize;
        let nombre = String::from_utf16_lossy(&b[..n - 1]);
        let mut idiomas: Vec<String> = idiomas::buscar(&nombre).map(|i| i.codigo().to_string()).into_iter().collect();
        if !idiomas.iter().any(|i| i == "en-US") {
            idiomas.push("en-US".into());
        }
        Seleccion { idiomas, voces: VOCES.iter().map(|v| v.id.to_string()).collect() }
    }
}

impl Seleccion {
    /// De dos listas separadas por comas. Lo que el motor no conoce se quita; si no
    /// queda nada, no hay selección.
    pub fn de_listas(idiomas: &str, voces: &str) -> Option<Seleccion> {
        let lista = |t: &str| t.split(',').map(|x| x.trim().to_string()).collect::<Vec<_>>();
        let (pi, pv) = (lista(idiomas), lista(voces));
        let s = Seleccion {
            idiomas: idiomas::lista().iter().map(|i| i.codigo().to_string()).filter(|c| pi.contains(c)).collect(),
            voces: VOCES.iter().map(|v| v.id.to_string()).filter(|c| pv.contains(c)).collect(),
        };
        (!s.idiomas.is_empty() && !s.voces.is_empty()).then_some(s)
    }
}

/// Dónde se escribe. Las pruebas usan una rama del usuario, sin permisos especiales.
pub struct Destino {
    pub raiz: isize,
    pub voces: &'static str,
    pub programa: &'static str,
}

pub const SISTEMA: Destino = Destino { raiz: EQUIPO, voces: r"SOFTWARE\Microsoft\Speech\Voices\Tokens", programa: r"SOFTWARE\TiresiasTTS" };

const CLASES: &str = r"SOFTWARE\Classes\CLSID";
const PREFIJO: &str = "TiresiasTTS_";

impl Destino {
    /// La selección guardada, o la de fábrica si no hay ninguna.
    pub fn seleccion(&self) -> Seleccion {
        Abierta::abrir(self.raiz, self.programa, LEER | VISTA_64)
            .and_then(|k| Seleccion::de_listas(&k.leer("Idiomas")?, &k.leer("Voces")?))
            .unwrap_or_default()
    }

    /// Da de alta las voces elegidas, con la DLL de 64 bits y la de 32, y quita
    /// las que hubiera de antes.
    pub fn registrar(&self, s: &Seleccion, dll_64: &Path, dll_32: &Path) -> Resultado<()> {
        let k = Abierta::crear(self.raiz, self.programa, VISTA_64)?;
        k.poner("Idiomas", &s.idiomas.join(","))?;
        k.poner("Voces", &s.voces.join(","))?;
        for (vista, dll) in [(VISTA_64, dll_64), (VISTA_32, dll_32)] {
            let clase = Abierta::crear(self.raiz, &format!(r"{CLASES}\{CLASE_TEXTO}"), vista)?;
            clase.poner("", "Tiresias TTS")?;
            drop(clase);
            let servidor = Abierta::crear(self.raiz, &format!(r"{CLASES}\{CLASE_TEXTO}\InprocServer32"), vista)?;
            servidor.poner("", &dll.to_string_lossy())?;
            servidor.poner("ThreadingModel", "Both")?;
            self.quitar_voces(vista)?;
            for i in &s.idiomas {
                for v in VOCES.iter().filter(|v| s.voces.iter().any(|x| x == v.id)) {
                    self.voz(vista, i, v)?;
                }
            }
        }
        Ok(())
    }

    fn voz(&self, vista: u32, idioma: &str, v: &Voz) -> Resultado<()> {
        let Some(i) = idiomas::buscar(idioma) else { return Ok(()) };
        let ruta = format!(r"{}\{PREFIJO}{idioma}_{}", self.voces, v.id);
        let nombre = |ingles: bool| format!("Tiresias TTS {} - {}", v.nombre, i.nombre()[ingles as usize]);
        let k = Abierta::crear(self.raiz, &ruta, vista)?;
        k.poner("", &nombre(!en_espanol()))?;
        // SAPI prefiere el nombre guardado con el idioma del programa.
        k.poner("409", &nombre(true))?;
        k.poner("C0A", &nombre(false))?;
        k.poner("CLSID", CLASE_TEXTO)?;
        k.poner("Voz", v.id)?;
        k.poner("Idioma", idioma)?;
        let a = Abierta::crear(self.raiz, &format!(r"{ruta}\Attributes"), vista)?;
        a.poner("Name", &nombre(!en_espanol()))?;
        a.poner("Vendor", "Tiresias TTS")?;
        a.poner("Language", &format!("{:X}", codigo_de(idioma)))?;
        a.poner("Gender", if v.genero == 1 { "Female" } else { "Male" })?;
        a.poner("Age", match v.id {
            "icaro" => "Child",
            "hecuba" | "nestor" => "Senior",
            _ => "Adult",
        })
    }

    fn quitar_voces(&self, vista: u32) -> Resultado<()> {
        let Some(k) = Abierta::abrir(self.raiz, self.voces, TODO | vista) else { return Ok(()) };
        k.hijas().iter().filter(|h| h.starts_with(PREFIJO)).try_for_each(|h| k.borrar(h))
    }

    /// Quita todo lo que `registrar` haya puesto.
    pub fn quitar(&self) -> Resultado<()> {
        for vista in [VISTA_64, VISTA_32] {
            self.quitar_voces(vista)?;
            if let Some(k) = Abierta::abrir(self.raiz, CLASES, TODO | vista) {
                k.borrar(CLASE_TEXTO)?;
            }
        }
        let (padre, hija) = self.programa.rsplit_once('\\').unwrap_or(("", self.programa));
        Abierta::abrir(self.raiz, padre, TODO | VISTA_64).map_or(Ok(()), |k| k.borrar(hija))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todos_los_idiomas_tienen_codigo() {
        for i in idiomas::lista() {
            assert!(CODIGOS.iter().any(|c| c.0 == i.codigo()), "{}", i.codigo());
        }
        assert_eq!((idioma_de(0x0409), idioma_de(0x0C09), idioma_de(0x0411)), ("en-US", "en-US", ""));
    }

    #[test]
    fn la_seleccion_solo_admite_lo_que_hay() {
        let s = Seleccion::de_listas("xx, en-US,es-ES", "manto,nadie").unwrap();
        assert_eq!((s.idiomas, s.voces), (vec!["es-ES".to_string(), "en-US".into()], vec!["manto".to_string()]));
        assert!(Seleccion::de_listas("xx", "manto").is_none());
        let d = Seleccion::default();
        assert!(d.idiomas.iter().any(|i| i == "en-US") && d.voces.len() == VOCES.len());
    }
}
