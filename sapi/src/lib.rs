//! Voz de Tiresias para SAPI 5, la interfaz de voz de Windows.
//!
//! - `com`: los tipos y las tablas de funciones de SAPI que hacen falta.
//! - `voz`: el objeto COM que habla.
//! - `registro`: da de alta y de baja las voces en el registro de Windows.
//!
//! Se compila para 64 y para 32 bits, porque un programa solo puede cargar una
//! DLL de los suyos. `TiresiasVoces.exe` (`main.rs`) registra las dos y tiene
//! los ajustes.
#![cfg(windows)]

pub mod com;
pub mod registro;
pub mod voz;

use com::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

/// Objetos vivos: mientras quede alguno, Windows no debe descargar la DLL.
pub(crate) static VIVOS: AtomicU32 = AtomicU32::new(0);

/// Fábrica de voces. No tiene estado: hay una sola, y no se destruye.
#[repr(C)]
struct Fabrica {
    tabla: &'static TablaFabrica,
}

static TABLA: TablaFabrica = TablaFabrica {
    base: TablaBase { consultar: consultar_fabrica, sumar: contar, restar: contar },
    crear,
    bloquear,
};
static FABRICA: Fabrica = Fabrica { tabla: &TABLA };

unsafe extern "system" fn consultar_fabrica(yo: *mut c_void, iid: *const Guid, salida: *mut *mut c_void) -> i32 {
    if salida.is_null() || iid.is_null() {
        return E_POINTER;
    }
    let vale = *iid == IID_UNKNOWN || *iid == IID_CLASS_FACTORY;
    *salida = if vale { yo } else { std::ptr::null_mut() };
    if vale { S_OK } else { E_NOINTERFACE }
}

unsafe extern "system" fn contar(_: *mut c_void) -> u32 {
    1
}

unsafe extern "system" fn crear(_: *mut c_void, exterior: *mut c_void, iid: *const Guid, salida: *mut *mut c_void) -> i32 {
    if salida.is_null() || iid.is_null() {
        return E_POINTER;
    }
    *salida = std::ptr::null_mut();
    if !exterior.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    voz::Voz::crear(iid, salida)
}

unsafe extern "system" fn bloquear(_: *mut c_void, si: i32) -> i32 {
    if si != 0 {
        VIVOS.fetch_add(1, Ordering::SeqCst);
    } else {
        VIVOS.fetch_sub(1, Ordering::SeqCst);
    }
    S_OK
}

/// Punto de entrada de COM: devuelve la fábrica de la clase pedida.
///
/// # Safety
/// La llama COM con punteros válidos.
#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(clase: *const Guid, iid: *const Guid, salida: *mut *mut c_void) -> i32 {
    if clase.is_null() || salida.is_null() {
        return E_POINTER;
    }
    if *clase != CLASE {
        *salida = std::ptr::null_mut();
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    // La fábrica no cambia nunca: el puntero mutable solo es lo que pide COM.
    let _ = FABRICA.tabla;
    consultar_fabrica(&raw const FABRICA as *mut c_void, iid, salida)
}

/// COM pregunta si puede descargar la DLL.
#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> i32 {
    if VIVOS.load(Ordering::SeqCst) == 0 { S_OK } else { S_FALSE }
}
