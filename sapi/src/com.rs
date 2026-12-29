//! Lo que hace falta de COM y de SAPI 5 (`sapiddk.h`), escrito a mano para no
//! depender de ninguna biblioteca. Los campos y las funciones van en el orden
//! exacto que fija la interfaz de Windows, se usen o no.

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);

pub const S_OK: i32 = 0;
pub const S_FALSE: i32 = 1;
pub const E_NOINTERFACE: i32 = 0x8000_4002u32 as i32;
pub const E_POINTER: i32 = 0x8000_4003u32 as i32;
pub const E_FAIL: i32 = 0x8000_4005u32 as i32;
pub const E_OUTOFMEMORY: i32 = 0x8007_000Eu32 as i32;
pub const CLASS_E_NOAGGREGATION: i32 = 0x8004_0110u32 as i32;
pub const CLASS_E_CLASSNOTAVAILABLE: i32 = 0x8004_0111u32 as i32;

/// Clase de la voz de Tiresias: {9AB5F0F2-6C1E-4B0C-9C55-7E2D5A1B3C40}.
pub const CLASE: Guid = Guid(0x9AB5_F0F2, 0x6C1E, 0x4B0C, [0x9C, 0x55, 0x7E, 0x2D, 0x5A, 0x1B, 0x3C, 0x40]);
pub const CLASE_TEXTO: &str = "{9AB5F0F2-6C1E-4B0C-9C55-7E2D5A1B3C40}";

pub const IID_UNKNOWN: Guid = Guid(0, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
pub const IID_CLASS_FACTORY: Guid = Guid(1, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
pub const IID_TTS_ENGINE: Guid = Guid(0xA74D_7C8E, 0x4CC5, 0x4F2F, [0xA6, 0xEB, 0x80, 0x4D, 0xEE, 0x18, 0x50, 0x0E]);
pub const IID_OBJECT_WITH_TOKEN: Guid = Guid(0x5B55_9F40, 0xE952, 0x11D2, [0xBB, 0x91, 0x00, 0xC0, 0x4F, 0x8E, 0xE6, 0xC0]);
/// `SPDFID_WaveFormatEx`: el formato va en una estructura `WAVEFORMATEX`.
pub const FORMATO_ONDA: Guid = Guid(0xC31A_DBAE, 0x527F, 0x4FF5, [0xA2, 0x30, 0xF6, 0x2B, 0xB6, 0x1F, 0xF7, 0x0C]);

type Consultar = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
type Contar = unsafe extern "system" fn(*mut c_void) -> u32;

#[repr(C)]
pub struct TablaBase {
    pub consultar: Consultar,
    pub sumar: Contar,
    pub restar: Contar,
}

#[repr(C)]
pub struct TablaFabrica {
    pub base: TablaBase,
    pub crear: unsafe extern "system" fn(*mut c_void, *mut c_void, *const Guid, *mut *mut c_void) -> i32,
    pub bloquear: unsafe extern "system" fn(*mut c_void, i32) -> i32,
}

/// `ISpTTSEngine`.
#[repr(C)]
pub struct TablaMotor {
    pub base: TablaBase,
    pub hablar: unsafe extern "system" fn(*mut c_void, u32, *const Guid, *const Onda, *const Fragmento, *mut Sitio) -> i32,
    pub formato: unsafe extern "system" fn(*mut c_void, *const Guid, *const Onda, *mut Guid, *mut *mut Onda) -> i32,
}

/// `ISpObjectWithToken`.
#[repr(C)]
pub struct TablaConFicha {
    pub base: TablaBase,
    pub fijar: unsafe extern "system" fn(*mut c_void, *mut Ficha) -> i32,
    pub leer: unsafe extern "system" fn(*mut c_void, *mut *mut Ficha) -> i32,
}

/// `ISpObjectToken`: los datos de una voz en el registro. Solo la parte de
/// `ISpDataKey` hasta la función que se usa.
#[repr(C)]
pub struct Ficha {
    pub tabla: *const TablaFicha,
}

#[repr(C)]
pub struct TablaFicha {
    pub base: TablaBase,
    pub fijar_datos: usize,
    pub leer_datos: usize,
    pub fijar_cadena: usize,
    pub leer_cadena: unsafe extern "system" fn(*mut Ficha, *const u16, *mut *mut u16) -> i32,
}

/// `ISpTTSEngineSite`: a quién se entregan el sonido y los avisos.
#[repr(C)]
pub struct Sitio {
    pub tabla: *const TablaSitio,
}

#[repr(C)]
pub struct TablaSitio {
    pub base: TablaBase,
    pub avisar: unsafe extern "system" fn(*mut Sitio, *const Aviso, u32) -> i32,
    pub interes: unsafe extern "system" fn(*mut Sitio, *mut u64) -> i32,
    pub acciones: unsafe extern "system" fn(*mut Sitio) -> u32,
    pub escribir: unsafe extern "system" fn(*mut Sitio, *const c_void, u32, *mut u32) -> i32,
    pub velocidad: unsafe extern "system" fn(*mut Sitio, *mut i32) -> i32,
    pub volumen: unsafe extern "system" fn(*mut Sitio, *mut u16) -> i32,
    pub salto: unsafe extern "system" fn(*mut Sitio, *mut i32, *mut i32) -> i32,
    pub saltado: unsafe extern "system" fn(*mut Sitio, i32) -> i32,
}

/// Lo que puede pedir el sitio mientras se habla (`SPVESACTIONS`).
pub const ABORTAR: u32 = 1;
pub const SALTAR: u32 = 2;
pub const VELOCIDAD: u32 = 4;
pub const VOLUMEN: u32 = 8;

/// `SPEVENT`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Aviso {
    pub clase: u16,
    /// Qué hay en `segundo`: 0, un número; 4, una cadena.
    pub contenido: u16,
    pub flujo: u32,
    pub sitio: u64,
    pub primero: usize,
    pub segundo: isize,
}

pub const AVISO_MARCA: u16 = 4;
pub const AVISO_PALABRA: u16 = 5;
pub const AVISO_FRASE: u16 = 7;
pub const ES_CADENA: u16 = 4;

/// `WAVEFORMATEX`.
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Onda {
    pub tipo: u16,
    pub canales: u16,
    pub frecuencia: u32,
    pub por_segundo: u32,
    pub bloque: u16,
    pub bits: u16,
    pub extra: u16,
}

/// `SPVTEXTFRAG`: un trozo de texto con su estado.
#[repr(C)]
pub struct Fragmento {
    pub siguiente: *const Fragmento,
    pub estado: Estado,
    pub texto: *const u16,
    pub largo: u32,
    /// Dónde empieza en el texto original, en unidades UTF-16.
    pub sitio: u32,
}

/// `SPVSTATE`.
#[repr(C)]
pub struct Estado {
    pub accion: i32,
    pub idioma: u16,
    pub reservado: u16,
    pub enfasis: i32,
    pub velocidad: i32,
    pub volumen: u32,
    pub tono: i32,
    pub registro: i32,
    pub silencio: u32,
    pub fonemas: *const u16,
    pub categoria: i32,
    pub contexto: [*const u16; 3],
}

/// Acciones de un fragmento (`SPVACTIONS`).
pub const HABLAR: i32 = 0;
pub const CALLAR: i32 = 1;
pub const PRONUNCIAR: i32 = 2;
pub const MARCAR: i32 = 3;
pub const DELETREAR: i32 = 4;

#[link(name = "ole32")]
extern "system" {
    pub fn CoTaskMemAlloc(n: usize) -> *mut c_void;
    pub fn CoTaskMemFree(p: *mut c_void);
}

/// Cadena de Windows terminada en cero.
pub fn ancha(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
