//! Interfaz en C del motor (véase `nucleo/include/tiresias.h`).
//!
//! Reglas de la interfaz:
//! - Todas las cadenas son UTF-8 terminadas en cero.
//! - Las cadenas devueltas pertenecen a la biblioteca y viven hasta que el
//!   proceso termina; no hay que liberarlas.
//! - `trs_detener` y los cambios de configuración pueden llamarse desde
//!   cualquier hilo, también mientras otro hilo está en `trs_sintetizar`.
//! - Ninguna función propaga un fallo interno: si algo va mal devuelve un
//!   código de error.

use crate::idiomas;
use crate::motor::{sintetizar, Config, Evento, Fin};
use crate::sintetizador::Sintetizador;
use crate::voces::{PARAMETROS, VOCES};
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Tipo de aviso en la función de retorno.
pub const TRS_AUDIO: c_int = 0;
pub const TRS_MARCA: c_int = 1;
pub const TRS_FIN: c_int = 2;

/// Función de retorno: recibe el sonido y las marcas. Si devuelve un valor
/// distinto de cero, la síntesis se interrumpe.
pub type TrsRetorno =
    Option<unsafe extern "C" fn(usuario: *mut c_void, tipo: c_int, muestras: *const i16, cantidad: c_int, marca: c_int) -> c_int>;

/// Manejador opaco del motor.
pub struct TrsMotor {
    pub(crate) config: Mutex<Config>,
    pub(crate) sint: Mutex<Sintetizador>,
    pub(crate) parar: AtomicBool,
}

fn cadena(s: &str) -> *const c_char {
    static CACHE: OnceLock<Mutex<HashMap<String, &'static CStr>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut c = match cache.lock() {
        Ok(c) => c,
        Err(e) => e.into_inner(),
    };
    if let Some(v) = c.get(s) {
        return v.as_ptr();
    }
    let limpio: String = s.chars().filter(|&x| x != '\0').collect();
    let cs: &'static CStr = Box::leak(CString::new(limpio).unwrap_or_default().into_boxed_c_str());
    c.insert(s.to_string(), cs);
    cs.as_ptr()
}

unsafe fn texto<'a>(p: *const c_char) -> Option<std::borrow::Cow<'a, str>> {
    if p.is_null() {
        None
    } else {
        Some(CStr::from_ptr(p).to_string_lossy())
    }
}

fn con_config<R>(m: *mut TrsMotor, defecto: R, f: impl FnOnce(&mut Config) -> R) -> R {
    if m.is_null() {
        return defecto;
    }
    let resultado = catch_unwind(AssertUnwindSafe(|| {
        let m = unsafe { &*m };
        let mut c = match m.config.lock() {
            Ok(c) => c,
            Err(e) => e.into_inner(),
        };
        f(&mut c)
    }));
    resultado.unwrap_or(defecto)
}

/// Crea un motor con la configuración predeterminada.
#[no_mangle]
pub extern "C" fn trs_crear() -> *mut TrsMotor {
    catch_unwind(|| {
        let config = Config::default();
        let sint = Sintetizador::nuevo(config.frecuencia());
        Box::into_raw(Box::new(TrsMotor { config: Mutex::new(config), sint: Mutex::new(sint), parar: AtomicBool::new(false) }))
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Destruye un motor. No debe haber ninguna síntesis en curso.
///
/// # Safety
/// `m` debe proceder de `trs_crear` y no usarse después.
#[no_mangle]
pub unsafe extern "C" fn trs_destruir(m: *mut TrsMotor) {
    if !m.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(Box::from_raw(m))));
    }
}

/// Versión del motor, por ejemplo «1.0.0».
#[no_mangle]
pub extern "C" fn trs_version() -> *const c_char {
    cadena(crate::VERSION)
}

/// Fija un parámetro numérico. Devuelve 1 si existe, 0 si no.
#[no_mangle]
pub extern "C" fn trs_fijar_parametro(m: *mut TrsMotor, id: c_int, valor: c_int) -> c_int {
    con_config(m, 0, |c| c.ajustes.fijar(id, valor) as c_int)
}

/// Lee un parámetro numérico. Devuelve −1 si no existe.
#[no_mangle]
pub extern "C" fn trs_leer_parametro(m: *mut TrsMotor, id: c_int) -> c_int {
    con_config(m, -1, |c| c.ajustes.leer(id))
}

/// Número de parámetros configurables.
#[no_mangle]
pub extern "C" fn trs_num_parametros() -> c_int {
    PARAMETROS.len() as c_int
}

/// Datos del parámetro número `indice` (0 a `trs_num_parametros()` − 1).
/// Cualquier puntero de salida puede ser nulo. Devuelve 1 si existe.
///
/// # Safety
/// Los punteros no nulos deben ser válidos para escritura.
#[no_mangle]
pub unsafe extern "C" fn trs_info_parametro(
    indice: c_int,
    id: *mut c_int,
    minimo: *mut c_int,
    maximo: *mut c_int,
    defecto: *mut c_int,
    clave: *mut *const c_char,
) -> c_int {
    let Some(p) = usize::try_from(indice).ok().and_then(|i| PARAMETROS.get(i)) else {
        return 0;
    };
    if !id.is_null() {
        *id = p.id;
    }
    if !minimo.is_null() {
        *minimo = p.min;
    }
    if !maximo.is_null() {
        *maximo = p.max;
    }
    if !defecto.is_null() {
        *defecto = p.defecto;
    }
    if !clave.is_null() {
        *clave = cadena(p.clave);
    }
    1
}

/// Número de voces incluidas.
#[no_mangle]
pub extern "C" fn trs_num_voces() -> c_int {
    VOCES.len() as c_int
}

/// Identificador de la voz número `indice`, o nulo.
#[no_mangle]
pub extern "C" fn trs_voz_id(indice: c_int) -> *const c_char {
    usize::try_from(indice).ok().and_then(|i| VOCES.get(i)).map(|v| cadena(v.id)).unwrap_or(std::ptr::null())
}

/// Nombre visible de la voz número `indice`, o nulo.
#[no_mangle]
pub extern "C" fn trs_voz_nombre(indice: c_int) -> *const c_char {
    usize::try_from(indice).ok().and_then(|i| VOCES.get(i)).map(|v| cadena(v.nombre)).unwrap_or(std::ptr::null())
}

/// Descripción de la voz (`ingles` = 0 en español, 1 en inglés), o nulo.
#[no_mangle]
pub extern "C" fn trs_voz_descripcion(indice: c_int, ingles: c_int) -> *const c_char {
    usize::try_from(indice)
        .ok()
        .and_then(|i| VOCES.get(i))
        .map(|v| cadena(v.descripcion[(ingles != 0) as usize]))
        .unwrap_or(std::ptr::null())
}

/// Rasgo numérico de una voz, en la escala de 0 a 100 de los ajustes:
/// 0 género (0 hombre, 1 mujer, 2 niño), 1 tamaño de cabeza, 2 tono,
/// 3 inflexión, 4 rugosidad, 5 soplo. Devuelve -1 si no existe.
#[no_mangle]
pub extern "C" fn trs_voz_rasgo(indice: c_int, rasgo: c_int) -> c_int {
    let Some(v) = usize::try_from(indice).ok().and_then(|i| VOCES.get(i)) else { return -1 };
    match rasgo {
        0 => v.genero as c_int,
        1 => v.cabeza,
        2 => v.tono,
        3 => v.inflexion,
        4 => v.rugosidad,
        5 => v.soplo,
        _ => -1,
    }
}

/// Elige la voz por su identificador. Devuelve 1 si existe.
///
/// # Safety
/// `id` debe ser una cadena válida terminada en cero o nulo.
#[no_mangle]
pub unsafe extern "C" fn trs_fijar_voz(m: *mut TrsMotor, id: *const c_char) -> c_int {
    let Some(id) = texto(id) else { return 0 };
    con_config(m, 0, |c| c.fijar_voz(&id) as c_int)
}

/// Identificador de la voz actual.
#[no_mangle]
pub extern "C" fn trs_voz_actual(m: *mut TrsMotor) -> *const c_char {
    con_config(m, std::ptr::null(), |c| cadena(c.voz.id))
}

/// Número de idiomas incluidos.
#[no_mangle]
pub extern "C" fn trs_num_idiomas() -> c_int {
    idiomas::lista().len() as c_int
}

/// Código BCP 47 del idioma número `indice` («es-ES»), o nulo.
#[no_mangle]
pub extern "C" fn trs_idioma_codigo(indice: c_int) -> *const c_char {
    usize::try_from(indice).ok().and_then(|i| idiomas::lista().get(i)).map(|l| cadena(l.codigo())).unwrap_or(std::ptr::null())
}

/// Nombre del idioma (`ingles` = 0 en español, 1 en inglés), o nulo.
#[no_mangle]
pub extern "C" fn trs_idioma_nombre(indice: c_int, ingles: c_int) -> *const c_char {
    usize::try_from(indice)
        .ok()
        .and_then(|i| idiomas::lista().get(i))
        .map(|l| cadena(l.nombre()[(ingles != 0) as usize]))
        .unwrap_or(std::ptr::null())
}

/// Elige el idioma («es», «es_MX», «en-GB»…). Devuelve 1 si se reconoce.
///
/// # Safety
/// `codigo` debe ser una cadena válida terminada en cero o nulo.
#[no_mangle]
pub unsafe extern "C" fn trs_fijar_idioma(m: *mut TrsMotor, codigo: *const c_char) -> c_int {
    let Some(codigo) = texto(codigo) else { return 0 };
    con_config(m, 0, |c| c.fijar_idioma(&codigo) as c_int)
}

/// Código del idioma actual.
#[no_mangle]
pub extern "C" fn trs_idioma_actual(m: *mut TrsMotor) -> *const c_char {
    con_config(m, std::ptr::null(), |c| cadena(c.idioma.codigo()))
}

/// Indica si un código de idioma está disponible (1) o no (0).
///
/// # Safety
/// `codigo` debe ser una cadena válida terminada en cero o nulo.
#[no_mangle]
pub unsafe extern "C" fn trs_idioma_disponible(codigo: *const c_char) -> c_int {
    match texto(codigo) {
        Some(c) => idiomas::buscar(&c).is_some() as c_int,
        None => 0,
    }
}

/// Texto de muestra en el idioma actual.
#[no_mangle]
pub extern "C" fn trs_muestra(m: *mut TrsMotor) -> *const c_char {
    con_config(m, std::ptr::null(), |c| cadena(c.idioma.palabras().muestra))
}

/// Frecuencia de muestreo, en Hz, del sonido que se entregará.
#[no_mangle]
pub extern "C" fn trs_frecuencia(m: *mut TrsMotor) -> c_int {
    con_config(m, 22050, |c| c.frecuencia() as c_int)
}

/// Activa (1) o desactiva (0) el deletreo de todo el texto.
#[no_mangle]
pub extern "C" fn trs_modo_caracter(m: *mut TrsMotor, activo: c_int) -> c_int {
    con_config(m, 0, |c| {
        c.modo_caracter = activo != 0;
        1
    })
}

/// Sustituye el diccionario del usuario. Una entrada por línea:
/// «palabra=texto que se dirá». Devuelve el número de entradas cargadas.
///
/// # Safety
/// `contenido` debe ser una cadena válida terminada en cero o nulo.
#[no_mangle]
pub unsafe extern "C" fn trs_diccionario(m: *mut TrsMotor, contenido: *const c_char) -> c_int {
    let contenido = texto(contenido).unwrap_or_default();
    con_config(m, 0, |c| c.cargar_diccionario(&contenido) as c_int)
}

/// Pide que la síntesis en curso se detenga cuanto antes. Puede llamarse
/// desde cualquier hilo. La siguiente llamada a `trs_sintetizar` borra la
/// petición.
#[no_mangle]
pub extern "C" fn trs_detener(m: *mut TrsMotor) {
    if !m.is_null() {
        unsafe { &*m }.parar.store(true, Ordering::SeqCst);
    }
}

/// Sintetiza un texto. La función no vuelve hasta terminar o ser cancelada;
/// el sonido se entrega por `retorno` en bloques de unos 50 ms.
///
/// Devuelve 0 si terminó, 1 si se canceló y un número negativo si hubo error.
///
/// # Safety
/// `utf8` debe ser una cadena válida terminada en cero; `retorno`, una función
/// válida que no guarde el puntero de muestras tras volver.
#[no_mangle]
pub unsafe extern "C" fn trs_sintetizar(m: *mut TrsMotor, utf8: *const c_char, retorno: TrsRetorno, usuario: *mut c_void) -> c_int {
    if m.is_null() {
        return -1;
    }
    let Some(texto) = texto(utf8) else { return -1 };
    let Some(retorno) = retorno else { return -1 };
    let resultado = catch_unwind(AssertUnwindSafe(|| {
        let m = &*m;
        m.parar.store(false, Ordering::SeqCst);
        // Copia de la configuración: los cambios hechos mientras se habla
        // se aplican a la frase siguiente sin bloquear a quien los hace.
        let cfg = match m.config.lock() {
            Ok(c) => c.clone(),
            Err(e) => e.into_inner().clone(),
        };
        let mut sint = match m.sint.lock() {
            Ok(s) => s,
            Err(e) => e.into_inner(),
        };
        if sint.frecuencia_muestreo() != cfg.frecuencia() {
            *sint = Sintetizador::nuevo(cfg.frecuencia());
        }
        // Quien llama suele tardar más en atender un aviso que el motor en
        // calcular 50 ms de voz: con bloques pequeños, en un equipo cargado, el
        // altavoz se queda sin sonido a mitad de palabra y se oye un chasquido.
        let lote = cfg.frecuencia() as usize / 20;
        let mut junto: Vec<i16> = Vec::with_capacity(lote * 2);
        let entregar = |v: &mut Vec<i16>| {
            let sigue = v.is_empty() || retorno(usuario, TRS_AUDIO, v.as_ptr(), v.len() as c_int, 0) == 0;
            v.clear();
            sigue
        };
        let fin = sintetizar(&mut sint, &cfg, &m.parar, &texto, |e| match e {
            Evento::Audio(a) => {
                junto.extend_from_slice(a);
                junto.len() < lote || entregar(&mut junto)
            }
            Evento::Marca(i) => entregar(&mut junto) && retorno(usuario, TRS_MARCA, std::ptr::null(), 0, i) == 0,
        });
        match fin {
            Fin::Completo if !entregar(&mut junto) => 1,
            Fin::Completo => {
                retorno(usuario, TRS_FIN, std::ptr::null(), 0, 0);
                0
            }
            Fin::Cancelado => 1,
        }
    }));
    resultado.unwrap_or(-2)
}
