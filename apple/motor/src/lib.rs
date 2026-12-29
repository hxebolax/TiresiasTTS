//! Funciones en C para la app y la extensión de voz de macOS, escritas en Swift.
//!
//! Las listas se devuelven en JSON, que Swift lee solo. Toda cadena devuelta se
//! libera con `tap_liberar`. La cabecera es `tiresias_apple.h`.
#![allow(clippy::missing_safety_doc)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::ptr::null;
use tiresias::idiomas;
use tiresias::motor::{Evento, Motor};
use tiresias::voces::VOCES;
use tiresias_comun::guion::Marca;
use tiresias::voces::param::FRECUENCIA_MUESTREO;
use tiresias_comun::opciones::{frase_de_prueba, Que, Valores, PESTANAS, VELOCIDAD_MAXIMA};
use tiresias_comun::preferencias::{Preferencias, AJUSTES};
use tiresias_comun::ssml;

unsafe fn cadena<'a>(p: *const c_char) -> &'a str {
    if p.is_null() { "" } else { CStr::from_ptr(p).to_str().unwrap_or("") }
}

/// Entrega una cadena a Swift.
fn sale(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

/// Texto entre comillas de JSON.
fn js(s: &str) -> String {
    let mut r = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => r.extend(['\\', c]),
            c if (c as u32) < 32 => _ = write!(r, "\\u{:04x}", c as u32),
            c => r.push(c),
        }
    }
    r + "\""
}

fn lista(v: impl Iterator<Item = String>) -> String {
    format!("[{}]", v.collect::<Vec<_>>().join(","))
}

#[no_mangle]
pub unsafe extern "C" fn tap_liberar(p: *mut c_char) {
    if !p.is_null() {
        drop(CString::from_raw(p));
    }
}

/// Todas las voces: una por personaje e idioma.
#[no_mangle]
pub extern "C" fn tap_voces(ingles: bool) -> *mut c_char {
    let v = idiomas::lista().iter().flat_map(|i| {
        VOCES.iter().map(move |v| {
            // macOS solo entiende códigos normales: un dialecto va con su lengua, y
            // el nombre de la voz lo distingue.
            let c = i.codigo();
            let sistema = match c {
                "es-IC" => "es-ES",
                c if c.matches('-').count() > 1 => &c[..5],
                c => c,
            };
            format!(
                "{{\"id\":{},\"nombre\":{},\"idioma\":{},\"sistema\":{},\"etiqueta\":{},\"genero\":{},\"dialecto\":{}}}",
                js(v.id), js(v.nombre), js(c), js(sistema), js(i.nombre()[ingles as usize]), v.genero, sistema != c
            )
        })
    });
    sale(lista(v))
}

/// Lo que en macOS decide el sistema: cuánto acelera la voz y la frecuencia del sonido.
fn del_sistema(q: &Que) -> bool {
    match q {
        Que::Numero { id, .. } => *id == VELOCIDAD_MAXIMA,
        Que::Lista(v) => v.iter().any(|x| x.1.iter().any(|y| y.0 == FRECUENCIA_MUESTREO)),
        _ => false,
    }
}

/// Las opciones, por pestañas, con sus valores guardados en `carpeta`. Las que en
/// macOS no tienen efecto llevan el tipo «oculta», para no mover el número de las demás.
#[no_mangle]
pub unsafe extern "C" fn tap_opciones(carpeta: *const c_char, ingles: bool) -> *mut c_char {
    let l = ingles as usize;
    let valores = Valores::de(&Preferencias::cargar(&[PathBuf::from(cadena(carpeta))]));
    let limpio = |t: &str| js(&t.replace('&', ""));
    sale(lista(PESTANAS.iter().map(|p| {
        let opciones = p.opciones.iter().map(|o| {
            let (tipo, min, max, elegir) = match &o.que {
                q if del_sistema(q) => ("oculta", 0, 0, String::from("[]")),
                Que::Barra(_) => ("barra", 0, 100, String::from("[]")),
                Que::Numero { min, max, .. } => ("numero", *min, *max, String::from("[]")),
                Que::Casilla(_) => ("casilla", 0, 1, String::from("[]")),
                Que::Lista(v) => ("lista", 0, v.len() as i32 - 1, lista(v.iter().map(|x| js(x.0[l])))),
            };
            format!(
                "{{\"nombre\":{},\"ayuda\":{},\"tipo\":\"{tipo}\",\"min\":{min},\"max\":{max},\"elegir\":{elegir},\"valor\":{}}}",
                limpio(o.nombre[l]), limpio(o.ayuda[l]), valores.ver(&o.que)
            )
        });
        format!("{{\"titulo\":{},\"opciones\":{}}}", js(p.titulo[l]), lista(opciones))
    })))
}

/// Cambia una opción y la guarda. Con `pestana` negativa, vuelven todas a los
/// valores de fábrica. Devuelve si se ha podido guardar.
#[no_mangle]
pub unsafe extern "C" fn tap_poner(carpeta: *const c_char, pestana: i32, opcion: i32, valor: i32) -> bool {
    let carpeta = PathBuf::from(cadena(carpeta));
    let mut p = Preferencias::cargar(std::slice::from_ref(&carpeta));
    if pestana < 0 {
        Valores::de(&Preferencias::default()).a(&mut p);
    } else {
        let Some(o) = PESTANAS.get(pestana as usize).and_then(|x| x.opciones.get(opcion as usize)) else { return false };
        let mut v = Valores::de(&p);
        v.poner(&o.que, valor);
        v.a(&mut p);
    }
    let nuevo = carpeta.join("ajustes.nuevo");
    std::fs::create_dir_all(&carpeta).and_then(|_| std::fs::write(&nuevo, p.a_texto())).and_then(|_| std::fs::rename(&nuevo, carpeta.join(AJUSTES))).is_ok()
}

#[no_mangle]
pub unsafe extern "C" fn tap_frase(idioma: *const c_char) -> *mut c_char {
    sale(frase_de_prueba(cadena(idioma)).to_string())
}

/// Recibe el sonido (`n` muestras) o, si `n` es 0, el nombre de una marca.
/// Devuelve `false` para callar.
pub type Recibe = unsafe extern "C" fn(*mut c_void, *const i16, usize, *const c_char) -> bool;

/// Frecuencia del sonido que entrega `tap_hablar`: la extensión la declara fija.
const HZ: i32 = 22050;

/// Dice un texto o un documento SSML con la voz y el idioma dados, y los ajustes de
/// `carpeta`. Vuelve cuando termina. Devuelve si ha llegado al final.
#[no_mangle]
pub unsafe extern "C" fn tap_hablar(texto: *const c_char, voz: *const c_char, idioma: *const c_char, carpeta: *const c_char, recibe: Recibe, dato: *mut c_void) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        let mut m = Motor::nuevo();
        m.config = Preferencias::cargar(&[PathBuf::from(cadena(carpeta))]).config;
        m.config.fijar_voz(cadena(voz));
        m.config.fijar_idioma(cadena(idioma));
        m.config.ajustes.fijar(FRECUENCIA_MUESTREO, HZ);
        let g = ssml::a_guion(cadena(texto));
        let fin = m.hablar(&g.texto, |e| match e {
            Evento::Audio(a) => a.is_empty() || recibe(dato, a.as_ptr(), a.len(), null()),
            Evento::Marca(n) => match g.marcas.get(n as usize) {
                Some(Marca::Nombre(n)) => CString::new(n.as_str()).map_or(true, |n| recibe(dato, null(), 0, n.as_ptr())),
                _ => true,
            },
        });
        fin == tiresias::motor::Fin::Completo
    }))
    .unwrap_or(false)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    unsafe fn lee(p: *mut c_char) -> String {
        let s = cadena(p).to_string();
        tap_liberar(p);
        s
    }

    #[test]
    fn listas_y_ajustes() {
        let dir = std::env::temp_dir().join(format!("tiresias-apple-{}", std::process::id()));
        let c = CString::new(dir.to_str().unwrap()).unwrap();
        unsafe {
            let v = lee(tap_voces(false));
            assert_eq!(v.matches("\"id\"").count(), idiomas::lista().len() * VOCES.len());
            assert!(v.contains("\"idioma\":\"ca-ES-valencia\",\"sistema\":\"ca-ES\""));
            let antes = lee(tap_opciones(c.as_ptr(), false));
            assert!(antes.contains("«Como Eloquence»") && !antes.contains('&'));
            assert_eq!(antes.matches("\"oculta\"").count(), 2);
            assert!(tap_poner(c.as_ptr(), 0, 2, 81));
            assert!(!tap_poner(c.as_ptr(), 0, 99, 1));
            assert_eq!(std::fs::read_to_string(dir.join(AJUSTES)).unwrap().lines().last(), Some("tono=81"));
            assert!(tap_poner(c.as_ptr(), -1, 0, 0));
            assert_eq!(lee(tap_opciones(c.as_ptr(), false)), antes);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn habla_y_calla() {
        #[derive(Default)]
        struct Oido {
            muestras: usize,
            marcas: Vec<String>,
            tope: usize,
        }
        unsafe extern "C" fn oye(d: *mut c_void, _: *const i16, n: usize, marca: *const c_char) -> bool {
            let o = &mut *d.cast::<Oido>();
            o.muestras += n;
            if n == 0 {
                o.marcas.push(cadena(marca).to_string());
            }
            o.muestras < o.tope
        }
        let di = |tope| {
            let mut o = Oido { tope, ..Oido::default() };
            let fin = unsafe {
                tap_hablar(c"<speak>Hola <mark name='uno'/>mundo.</speak>".as_ptr(), c"manto".as_ptr(), c"es-ES".as_ptr(), c"".as_ptr(), oye, (&raw mut o).cast())
            };
            (o, fin)
        };
        let (o, fin) = di(usize::MAX);
        assert!(fin && o.muestras > 10_000 && o.marcas == ["uno"]);
        let (o, fin) = di(1000);
        assert!(!fin && o.muestras < 2000);
    }
}
