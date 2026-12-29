//! Puente JNI para Android. Corresponde a la clase Kotlin
//! `es.tiresias.tts.motor.Nativo`.

use crate::capi::TrsMotor;
use crate::idiomas;
use crate::motor::{sintetizar, Config, Evento, Fin};
use crate::sintetizador::Sintetizador;
use crate::voces::{PARAMETROS, VOCES};
use jni::objects::{JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jint, jlong, jstring};
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::Ordering;

fn cadena_java(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s).map(|j| j.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn cadena_rust(env: &mut JNIEnv, s: &JString) -> Option<String> {
    if s.is_null() {
        return None;
    }
    env.get_string(s).ok().map(|x| x.into())
}

fn motor<'a>(h: jlong) -> Option<&'a TrsMotor> {
    if h == 0 {
        None
    } else {
        Some(unsafe { &*(h as *const TrsMotor) })
    }
}

fn con_config<R>(h: jlong, defecto: R, f: impl FnOnce(&mut Config) -> R) -> R {
    let Some(m) = motor(h) else { return defecto };
    catch_unwind(AssertUnwindSafe(|| {
        let mut c = match m.config.lock() {
            Ok(c) => c,
            Err(e) => e.into_inner(),
        };
        f(&mut c)
    }))
    .unwrap_or(defecto)
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_crear(_env: JNIEnv, _c: JClass) -> jlong {
    crate::capi::trs_crear() as jlong
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_destruir(_env: JNIEnv, _c: JClass, h: jlong) {
    unsafe { crate::capi::trs_destruir(h as *mut TrsMotor) }
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_version(mut env: JNIEnv, _c: JClass) -> jstring {
    cadena_java(&mut env, crate::VERSION)
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_fijarParametro(_env: JNIEnv, _c: JClass, h: jlong, id: jint, valor: jint) -> jboolean {
    con_config(h, false, |c| c.ajustes.fijar(id, valor)) as jboolean
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_leerParametro(_env: JNIEnv, _c: JClass, h: jlong, id: jint) -> jint {
    con_config(h, -1, |c| c.ajustes.leer(id))
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_fijarVoz(mut env: JNIEnv, _c: JClass, h: jlong, id: JString) -> jboolean {
    let Some(id) = cadena_rust(&mut env, &id) else { return 0 };
    con_config(h, false, |c| c.fijar_voz(&id)) as jboolean
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_fijarIdioma(mut env: JNIEnv, _c: JClass, h: jlong, codigo: JString) -> jboolean {
    let Some(codigo) = cadena_rust(&mut env, &codigo) else { return 0 };
    con_config(h, false, |c| c.fijar_idioma(&codigo)) as jboolean
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_idiomaDisponible(mut env: JNIEnv, _c: JClass, codigo: JString) -> jboolean {
    let Some(codigo) = cadena_rust(&mut env, &codigo) else { return 0 };
    idiomas::buscar(&codigo).is_some() as jboolean
}

/// Código del idioma del motor que atendería lo pedido («es-VE» → el español
/// más cercano que tenga el motor), o `null` si no hay ninguno. La app lo usa
/// para responder a Android sin repetir en Kotlin la tabla de variantes.
#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_resolverIdioma(mut env: JNIEnv, _c: JClass, codigo: JString) -> jstring {
    let Some(codigo) = cadena_rust(&mut env, &codigo) else { return std::ptr::null_mut() };
    match catch_unwind(|| idiomas::buscar(&codigo).map(|i| i.codigo())) {
        Ok(Some(c)) => cadena_java(&mut env, c),
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_frecuencia(_env: JNIEnv, _c: JClass, h: jlong) -> jint {
    con_config(h, 22050, |c| c.frecuencia() as jint)
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_modoCaracter(_env: JNIEnv, _c: JClass, h: jlong, activo: jboolean) {
    con_config(h, (), |c| c.modo_caracter = activo != 0)
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_diccionario(mut env: JNIEnv, _c: JClass, h: jlong, contenido: JString) -> jint {
    let contenido = cadena_rust(&mut env, &contenido).unwrap_or_default();
    con_config(h, 0, |c| c.cargar_diccionario(&contenido) as jint)
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_muestra(mut env: JNIEnv, _c: JClass, h: jlong) -> jstring {
    let t = con_config(h, "", |c| c.idioma.palabras().muestra);
    cadena_java(&mut env, t)
}

/// Rasgo propio de la voz número `indice` (el orden de `voces`): 0 género,
/// 1 tamaño de cabeza, 2 tono, 3 inflexión, 4 rugosidad, 5 soplo. Devuelve -1
/// si no existe. Equivale a `trs_voz_rasgo`.
#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_vozRasgo(_env: JNIEnv, _c: JClass, indice: jint, rasgo: jint) -> jint {
    crate::capi::trs_voz_rasgo(indice, rasgo)
}

/// Voces: una por línea, «id TAB nombre TAB descripción en español TAB en inglés».
#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_voces(mut env: JNIEnv, _c: JClass) -> jstring {
    let t: Vec<String> =
        VOCES.iter().map(|v| format!("{}\t{}\t{}\t{}", v.id, v.nombre, v.descripcion[0], v.descripcion[1])).collect();
    cadena_java(&mut env, &t.join("\n"))
}

/// Idiomas: uno por línea, «código TAB nombre en español TAB nombre en inglés».
#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_idiomas(mut env: JNIEnv, _c: JClass) -> jstring {
    let t: Vec<String> =
        idiomas::lista().iter().map(|l| format!("{}\t{}\t{}", l.codigo(), l.nombre()[0], l.nombre()[1])).collect();
    cadena_java(&mut env, &t.join("\n"))
}

/// Parámetros: uno por línea, «id TAB clave TAB mínimo TAB máximo TAB inicial».
#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_parametros(mut env: JNIEnv, _c: JClass) -> jstring {
    let t: Vec<String> =
        PARAMETROS.iter().map(|p| format!("{}\t{}\t{}\t{}\t{}", p.id, p.clave, p.min, p.max, p.defecto)).collect();
    cadena_java(&mut env, &t.join("\n"))
}

#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_detener(_env: JNIEnv, _c: JClass, h: jlong) {
    if let Some(m) = motor(h) {
        m.parar.store(true, Ordering::SeqCst);
    }
}

/// Sintetiza y entrega el sonido al objeto `receptor`, que debe tener los
/// métodos `audio(byte[], int): boolean` (devuelve `false` para abortar) y
/// `marca(int)`. Devuelve 0 si terminó, 1 si se canceló, negativo si falló.
#[no_mangle]
pub extern "system" fn Java_es_tiresias_tts_motor_Nativo_sintetizar(
    mut env: JNIEnv,
    _c: JClass,
    h: jlong,
    texto: JString,
    receptor: JObject,
) -> jint {
    let Some(m) = motor(h) else { return -1 };
    let Some(texto) = cadena_rust(&mut env, &texto) else { return -1 };
    const TAM: usize = 4096;
    let Ok(matriz) = env.new_byte_array(TAM as i32) else { return -2 };
    let r = catch_unwind(AssertUnwindSafe(|| {
        m.parar.store(false, Ordering::SeqCst);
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
        let mut octetos: Vec<i8> = Vec::with_capacity(TAM);
        let mut fallo = false;
        let fin = sintetizar(&mut sint, &cfg, &m.parar, &texto, |e| match e {
            Evento::Audio(a) => {
                for trozo in a.chunks(TAM / 2) {
                    octetos.clear();
                    for s in trozo {
                        let b = s.to_le_bytes();
                        octetos.push(b[0] as i8);
                        octetos.push(b[1] as i8);
                    }
                    if env.set_byte_array_region(&matriz, 0, &octetos).is_err() {
                        fallo = true;
                        return false;
                    }
                    let r = env.call_method(
                        &receptor,
                        "audio",
                        "([BI)Z",
                        &[JValue::Object(&matriz), JValue::Int(octetos.len() as jint)],
                    );
                    match r.and_then(|v| v.z()) {
                        Ok(true) => {}
                        Ok(false) => return false,
                        Err(_) => {
                            let _ = env.exception_clear();
                            fallo = true;
                            return false;
                        }
                    }
                }
                true
            }
            Evento::Marca(i) => {
                if env.call_method(&receptor, "marca", "(I)V", &[JValue::Int(i)]).is_err() {
                    let _ = env.exception_clear();
                }
                true
            }
        });
        if fallo {
            -3
        } else if fin == Fin::Completo {
            0
        } else {
            1
        }
    }));
    r.unwrap_or(-2)
}
