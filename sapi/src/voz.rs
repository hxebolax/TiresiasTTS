//! El objeto COM que habla: `ISpTTSEngine` e `ISpObjectWithToken`.
//!
//! SAPI llama a cada objeto desde un solo hilo y espera a que `Speak` termine.
//! El sonido se entrega a medida que sale, y entre bloque y bloque se mira si
//! el programa quiere callar, saltar frases o cambiar la velocidad o el volumen.

use crate::com::*;
use crate::VIVOS;
use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::mem::offset_of;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU32, Ordering};
use tiresias::motor::{Evento, Motor};
use tiresias_comun::guion::{frases, Guion, Marca, Prosodia};
use tiresias_comun::preferencias::{carpeta, Preferencias};

/// Una voz creada por SAPI. Las dos primeras palabras son las tablas de las dos
/// interfaces: COM distingue una de otra por la dirección que se le da.
#[repr(C)]
pub struct Voz {
    motor: &'static TablaMotor,
    con_ficha: &'static TablaConFicha,
    cuenta: AtomicU32,
    dentro: UnsafeCell<Dentro>,
}

struct Dentro {
    ficha: *mut Ficha,
    motor: Motor,
    voz: String,
    idioma: String,
    /// La frecuencia que se dijo a SAPI: no cambia mientras viva el objeto.
    frecuencia: u32,
}

static MOTOR: TablaMotor = TablaMotor { base: TablaBase { consultar, sumar, restar }, hablar, formato };
static CON_FICHA: TablaConFicha =
    TablaConFicha { base: TablaBase { consultar: consultar2, sumar: sumar2, restar: restar2 }, fijar, leer };

impl Voz {
    pub(crate) unsafe fn crear(iid: *const Guid, salida: *mut *mut c_void) -> i32 {
        let hecha = catch_unwind(|| {
            let motor = Motor::nuevo();
            let frecuencia = motor.frecuencia();
            let dentro = Dentro { ficha: null_mut(), motor, voz: String::new(), idioma: String::new(), frecuencia };
            Box::into_raw(Box::new(Voz { motor: &MOTOR, con_ficha: &CON_FICHA, cuenta: AtomicU32::new(1), dentro: UnsafeCell::new(dentro) }))
        });
        let Ok(p) = hecha else { return E_OUTOFMEMORY };
        VIVOS.fetch_add(1, Ordering::SeqCst);
        let r = consultar(p.cast(), iid, salida);
        restar(p.cast());
        r
    }
}

/// Del puntero de la segunda interfaz al del objeto.
unsafe fn principal(p: *mut c_void) -> *mut c_void {
    p.cast::<u8>().sub(offset_of!(Voz, con_ficha)).cast()
}

unsafe extern "system" fn consultar(yo: *mut c_void, iid: *const Guid, salida: *mut *mut c_void) -> i32 {
    if iid.is_null() || salida.is_null() {
        return E_POINTER;
    }
    *salida = if *iid == IID_UNKNOWN || *iid == IID_TTS_ENGINE {
        yo
    } else if *iid == IID_OBJECT_WITH_TOKEN {
        yo.cast::<u8>().add(offset_of!(Voz, con_ficha)).cast()
    } else {
        *salida = null_mut();
        return E_NOINTERFACE;
    };
    sumar(yo);
    S_OK
}

unsafe extern "system" fn sumar(yo: *mut c_void) -> u32 {
    (*yo.cast::<Voz>()).cuenta.fetch_add(1, Ordering::SeqCst) + 1
}

unsafe extern "system" fn restar(yo: *mut c_void) -> u32 {
    let quedan = (*yo.cast::<Voz>()).cuenta.fetch_sub(1, Ordering::SeqCst) - 1;
    if quedan == 0 {
        let v = Box::from_raw(yo.cast::<Voz>());
        soltar((*v.dentro.get()).ficha);
        drop(v);
        VIVOS.fetch_sub(1, Ordering::SeqCst);
    }
    quedan
}

unsafe extern "system" fn consultar2(yo: *mut c_void, iid: *const Guid, salida: *mut *mut c_void) -> i32 {
    consultar(principal(yo), iid, salida)
}
unsafe extern "system" fn sumar2(yo: *mut c_void) -> u32 {
    sumar(principal(yo))
}
unsafe extern "system" fn restar2(yo: *mut c_void) -> u32 {
    restar(principal(yo))
}

unsafe fn soltar(f: *mut Ficha) {
    if !f.is_null() {
        ((*(*f).tabla).base.restar)(f.cast());
    }
}

/// Lee una cadena de los datos de la voz en el registro.
unsafe fn cadena(f: *mut Ficha, nombre: &str) -> Option<String> {
    let mut p = null_mut();
    if ((*(*f).tabla).leer_cadena)(f, ancha(nombre).as_ptr(), &mut p) < 0 || p.is_null() {
        return None;
    }
    let largo = (0..1024).take_while(|&i| *p.add(i) != 0).count();
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, largo));
    CoTaskMemFree(p.cast());
    Some(s)
}

unsafe extern "system" fn fijar(yo: *mut c_void, ficha: *mut Ficha) -> i32 {
    if ficha.is_null() {
        return E_POINTER;
    }
    let d = &mut *(*principal(yo).cast::<Voz>()).dentro.get();
    ((*(*ficha).tabla).base.sumar)(ficha.cast());
    soltar(d.ficha);
    d.ficha = ficha;
    d.voz = cadena(ficha, "Voz").unwrap_or_default();
    d.idioma = cadena(ficha, "Idioma").unwrap_or_default();
    catch_unwind(AssertUnwindSafe(|| {
        d.motor.config = preferencias(d).config;
        d.frecuencia = d.motor.frecuencia();
        S_OK
    }))
    .unwrap_or(E_FAIL)
}

unsafe extern "system" fn leer(yo: *mut c_void, salida: *mut *mut Ficha) -> i32 {
    if salida.is_null() {
        return E_POINTER;
    }
    let d = &*(*principal(yo).cast::<Voz>()).dentro.get();
    *salida = d.ficha;
    if d.ficha.is_null() {
        return S_FALSE;
    }
    ((*(*d.ficha).tabla).base.sumar)(d.ficha.cast());
    S_OK
}

/// Los ajustes de la persona, con la voz y el idioma de esta voz de SAPI.
fn preferencias(d: &Dentro) -> Preferencias {
    let carpetas: Vec<_> = carpeta().into_iter().collect();
    let mut p = Preferencias::cargar(&carpetas);
    p.config.fijar_voz(&d.voz);
    p.config.fijar_idioma(&d.idioma);
    p
}

unsafe extern "system" fn formato(yo: *mut c_void, _: *const Guid, _: *const Onda, guid: *mut Guid, onda: *mut *mut Onda) -> i32 {
    if guid.is_null() || onda.is_null() {
        return E_POINTER;
    }
    let frecuencia = (*(*yo.cast::<Voz>()).dentro.get()).frecuencia;
    let p = CoTaskMemAlloc(size_of::<Onda>()).cast::<Onda>();
    if p.is_null() {
        return E_OUTOFMEMORY;
    }
    p.write(Onda { tipo: 1, canales: 1, frecuencia, por_segundo: frecuencia * 2, bloque: 2, bits: 16, extra: 0 });
    (*guid, *onda) = (FORMATO_ONDA, p);
    S_OK
}

unsafe extern "system" fn hablar(yo: *mut c_void, _: u32, _: *const Guid, _: *const Onda, texto: *const Fragmento, sitio: *mut Sitio) -> i32 {
    if texto.is_null() || sitio.is_null() {
        return E_POINTER;
    }
    let d = &mut *(*yo.cast::<Voz>()).dentro.get();
    catch_unwind(AssertUnwindSafe(|| decir(d, texto, sitio))).unwrap_or(E_FAIL)
}

/// Una frase del encargo: lo que se manda al motor de una vez.
struct Frase {
    texto: String,
    /// Sitio en el texto original; las marcas y las pausas sueltas no lo tienen.
    sitio: usize,
    largo: usize,
}

/// Un trozo del encargo de SAPI ya listo para añadir a un guion.
enum Trozo {
    Texto { frase: Frase, prosodia: Prosodia, idioma: String, deletrea: bool, abre: bool },
    Pausa(u32),
    Marca(String),
}

unsafe fn trozos(mut f: *const Fragmento, p: &Preferencias, base: u16) -> Vec<Trozo> {
    let mut v = Vec::new();
    // ¿El texto de antes ha dejado una frase a medias?
    let mut a_medias = false;
    while let Some(fr) = f.as_ref() {
        f = fr.siguiente;
        let e = &fr.estado;
        let u16s = if fr.texto.is_null() { &[][..] } else { std::slice::from_raw_parts(fr.texto, fr.largo as usize) };
        match e.accion {
            CALLAR => v.push(Trozo::Pausa(e.silencio)),
            MARCAR => v.push(Trozo::Marca(String::from_utf16_lossy(u16s))),
            HABLAR | PRONUNCIAR | DELETREAR => {
                let texto = String::from_utf16_lossy(u16s);
                let prosodia = Prosodia {
                    velocidad: p.ritmo(e.velocidad as f32 / 10.0),
                    // 24 pasos son una octava: 10 suben el tono un tercio.
                    tono: 2f32.powf(e.tono as f32 / 24.0),
                    volumen: e.volumen.min(100) as f32 / 100.0,
                };
                // Solo si el programa cambia de idioma dentro del texto.
                let idioma = if e.idioma & 0x3FF == base & 0x3FF { String::new() } else { crate::registro::idioma_de(e.idioma).to_string() };
                let cortes = frases(&texto);
                let (mut desde, mut sitio) = (0, fr.sitio as usize);
                for k in 0..cortes.len().max(1) {
                    // Los espacios de delante van con la primera frase.
                    let hasta = cortes.get(k + 1).copied().unwrap_or(texto.len());
                    let t = &texto[desde..hasta];
                    let largo = t.encode_utf16().count();
                    v.push(Trozo::Texto {
                        frase: Frase { texto: t.to_string(), sitio, largo },
                        prosodia,
                        idioma: idioma.clone(),
                        deletrea: e.accion == DELETREAR,
                        abre: k > 0 || !a_medias,
                    });
                    (desde, sitio) = (hasta, sitio + largo);
                }
                if let Some(c) = texto.trim_end().chars().last() {
                    a_medias = !matches!(c, '.' | '!' | '?' | '…');
                }
            }
            _ => {}
        }
    }
    v
}

/// Por qué se ha dejado de hablar antes de terminar.
enum Corte {
    /// Seguir desde esta frase con la velocidad nueva o tras un salto.
    Seguir(usize),
    Callar,
    Fallo(i32),
}

unsafe fn decir(d: &mut Dentro, texto: *const Fragmento, sitio: *mut Sitio) -> i32 {
    let s = &*(*sitio).tabla;
    let mut interes = 0u64;
    (s.interes)(sitio, &mut interes);
    let quiere = |aviso: u16| interes >> aviso & 1 != 0;
    let p = preferencias(d);
    let partes = trozos(texto, &p, crate::registro::codigo_de(p.config.idioma.codigo()));
    // Las frases del encargo: por qué trozo empieza cada una.
    let mut inicios: Vec<usize> = partes.iter().enumerate().filter(|(_, t)| matches!(t, Trozo::Texto { abre: true, .. })).map(|x| x.0).collect();
    if inicios.first() != Some(&0) {
        inicios.insert(0, 0);
    }
    let mut volumen = 100u16;
    (s.volumen)(sitio, &mut volumen);
    // Bytes entregados: los avisos se sitúan con ellos.
    let mut escrito = 0u64;
    let mut primera = 0;
    // Tras cambiar la velocidad entre dos frases hay que poner la pausa que las separa.
    let mut separar = false;
    while primera < inicios.len() {
        let mut velocidad = 0;
        (s.velocidad)(sitio, &mut velocidad);
        let mut ahora = p.clone();
        ahora.acelerar(p.ritmo(velocidad as f32 / 10.0));
        ahora.config.ajustes.fijar(tiresias::voces::param::FRECUENCIA_MUESTREO, d.frecuencia as i32);
        d.motor.config = ahora.config;
        // Todo lo que queda va en un solo guion: así las pausas y la melodía
        // entre frases son las del motor.
        let mut g = Guion::default();
        if std::mem::take(&mut separar) {
            g.pausa((397.0 / d.motor.config.ajustes.tempo()) as u32);
        }
        let mut cuales = Vec::new();
        for (k, t) in partes.iter().enumerate().skip(inicios[primera]) {
            match t {
                Trozo::Pausa(ms) => g.pausa(*ms),
                Trozo::Marca(n) => g.marca(Marca::Nombre(n.clone())),
                Trozo::Texto { frase, prosodia, idioma, deletrea, .. } => {
                    g.idioma(idioma);
                    g.prosodia(*prosodia);
                    g.deletrear(*deletrea);
                    if let Ok(n) = inicios.binary_search(&k) {
                        cuales.push((g.marcas.len(), n));
                        g.marca(Marca::Frase { inicio: frase.sitio, fin: frase.sitio + frase.largo });
                    }
                    if quiere(AVISO_PALABRA) && !deletrea {
                        g.texto_con_palabras(&frase.texto, frase.sitio);
                    } else {
                        g.texto(&frase.texto);
                    }
                }
            }
        }
        let mut corte = None;
        let mut frase = primera;
        let mut copia: Vec<i16> = Vec::new();
        d.motor.hablar(&g.texto, |ev| {
            let r = match ev {
                Evento::Audio(a) => {
                    let mut a = a;
                    if volumen < 100 {
                        copia.clear();
                        copia.extend(a.iter().map(|&x| (x as i32 * volumen as i32 / 100) as i16));
                        a = &copia;
                    }
                    let r = (s.escribir)(sitio, a.as_ptr().cast(), (a.len() * 2) as u32, null_mut());
                    escrito += (a.len() * 2) as u64;
                    r
                }
                Evento::Marca(n) => {
                    let n = n as usize;
                    if let Ok(k) = cuales.binary_search_by_key(&n, |c| c.0) {
                        frase = cuales[k].1;
                        if matches!(corte, Some(Corte::Seguir(sig)) if sig == frase) {
                            separar = true;
                            return false;
                        }
                    }
                    g.marcas.get(n).map_or(S_OK, |m| avisar(s, sitio, m, escrito, &quiere))
                }
            };
            if r < 0 {
                corte = Some(Corte::Fallo(r));
                return false;
            }
            let acciones = (s.acciones)(sitio);
            if acciones == 0 {
                return true;
            }
            if acciones & ABORTAR != 0 {
                corte = Some(Corte::Callar);
                return false;
            }
            if acciones & VOLUMEN != 0 {
                (s.volumen)(sitio, &mut volumen);
            }
            if acciones & SALTAR != 0 {
                let (mut que, mut cuantas) = (0, 0);
                (s.salto)(sitio, &mut que, &mut cuantas);
                let destino = (frase as i64 + cuantas as i64).clamp(0, inicios.len() as i64);
                (s.saltado)(sitio, (destino - frase as i64) as i32);
                corte = Some(Corte::Seguir(destino as usize));
                return false;
            }
            if acciones & VELOCIDAD != 0 {
                let mut nueva = 0;
                (s.velocidad)(sitio, &mut nueva);
                // Se aplica en la frase siguiente. En la última ya no hay dónde.
                if nueva != velocidad {
                    velocidad = nueva;
                    corte = Some(Corte::Seguir(frase + 1));
                }
            }
            true
        });
        match corte {
            Some(Corte::Fallo(r)) => return r,
            Some(Corte::Seguir(n)) => primera = n,
            Some(Corte::Callar) | None => break,
        }
    }
    S_OK
}

unsafe fn avisar(s: &TablaSitio, sitio: *mut Sitio, m: &Marca, escrito: u64, quiere: &dyn Fn(u16) -> bool) -> i32 {
    let aviso = |clase, contenido, primero, segundo| Aviso { clase, contenido, flujo: 0, sitio: escrito, primero, segundo };
    let manda = |a: Aviso| if quiere(a.clase) { (s.avisar)(sitio, &a, 1) } else { S_OK };
    match m {
        Marca::Palabra { inicio, fin } => manda(aviso(AVISO_PALABRA, 0, fin - inicio, *inicio as isize)),
        Marca::Frase { inicio, fin } => manda(aviso(AVISO_FRASE, 0, fin - inicio, *inicio as isize)),
        Marca::Nombre(n) => {
            // El número con que empieza el nombre, como pide SAPI.
            let numero: String = n.trim_start().chars().take_while(char::is_ascii_digit).collect();
            let texto = ancha(n);
            manda(aviso(AVISO_MARCA, ES_CADENA, numero.parse().unwrap_or(0), texto.as_ptr() as isize))
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::ptr::null;

    /// Un programa simulado: apunta lo que recibe y pide cosas a mitad.
    #[repr(C)]
    struct Programa {
        sitio: Sitio,
        interes: u64,
        bytes: usize,
        avisos: Vec<(u16, usize, isize, u64, String)>,
        /// Cuándo pedir algo (en avisos de frase), qué, y con qué valor.
        pedir: Option<(usize, u32, i32)>,
        velocidad: i32,
        salto: i32,
        saltado: Option<i32>,
    }

    unsafe extern "system" fn nada(_: *mut c_void, _: *const Guid, _: *mut *mut c_void) -> i32 {
        E_NOINTERFACE
    }
    unsafe extern "system" fn uno(_: *mut c_void) -> u32 {
        1
    }
    unsafe extern "system" fn avisar(s: *mut Sitio, a: *const Aviso, _: u32) -> i32 {
        let p = &mut *s.cast::<Programa>();
        let a = &*a;
        let nombre = if a.contenido == ES_CADENA {
            let c = a.segundo as *const u16;
            String::from_utf16_lossy(std::slice::from_raw_parts(c, (0..).take_while(|&i| *c.add(i) != 0).count()))
        } else {
            String::new()
        };
        assert_eq!(a.sitio, p.bytes as u64, "el aviso no está donde el sonido");
        p.avisos.push((a.clase, a.primero, a.segundo, a.sitio, nombre));
        S_OK
    }
    unsafe extern "system" fn interes(s: *mut Sitio, i: *mut u64) -> i32 {
        *i = (*s.cast::<Programa>()).interes;
        S_OK
    }
    unsafe extern "system" fn acciones(s: *mut Sitio) -> u32 {
        let p = &mut *s.cast::<Programa>();
        let frases = p.avisos.iter().filter(|a| a.0 == AVISO_FRASE).count();
        match p.pedir {
            Some((n, que, valor)) if frases >= n => {
                p.pedir = None;
                (p.salto, p.velocidad) = if que == VELOCIDAD { (0, valor) } else { (valor, p.velocidad) };
                que
            }
            _ => 0,
        }
    }
    unsafe extern "system" fn escribir(s: *mut Sitio, _: *const c_void, n: u32, _: *mut u32) -> i32 {
        (*s.cast::<Programa>()).bytes += n as usize;
        S_OK
    }
    unsafe extern "system" fn velocidad(s: *mut Sitio, v: *mut i32) -> i32 {
        *v = (*s.cast::<Programa>()).velocidad;
        S_OK
    }
    unsafe extern "system" fn volumen(_: *mut Sitio, v: *mut u16) -> i32 {
        *v = 100;
        S_OK
    }
    unsafe extern "system" fn salto(s: *mut Sitio, que: *mut i32, n: *mut i32) -> i32 {
        (*que, *n) = (1, (*s.cast::<Programa>()).salto);
        S_OK
    }
    unsafe extern "system" fn saltado(s: *mut Sitio, n: i32) -> i32 {
        (*s.cast::<Programa>()).saltado = Some(n);
        S_OK
    }
    static SITIO: TablaSitio = TablaSitio {
        base: TablaBase { consultar: nada, sumar: uno, restar: uno },
        avisar, interes, acciones, escribir, velocidad, volumen, salto, saltado,
    };

    /// Dice unos fragmentos (acción, texto, sitio) y devuelve lo que ha recibido el programa.
    fn di(partes: &[(i32, &str, u32)], pedir: Option<(usize, u32, i32)>) -> Programa {
        let textos: Vec<Vec<u16>> = partes.iter().map(|p| p.1.encode_utf16().collect()).collect();
        let mut fr: Vec<Fragmento> = partes
            .iter()
            .zip(&textos)
            .map(|(p, t)| Fragmento {
                siguiente: null(),
                estado: Estado { accion: p.0, idioma: 0x0C0A, reservado: 0, enfasis: 0, velocidad: 0, volumen: 100, tono: 0, registro: 0, silencio: 500, fonemas: null(), categoria: 0, contexto: [null(); 3] },
                texto: t.as_ptr(),
                largo: t.len() as u32,
                sitio: p.2,
            })
            .collect();
        for i in 1..fr.len() {
            fr[i - 1].siguiente = &fr[i];
        }
        let mut p = Programa { sitio: Sitio { tabla: &SITIO }, interes: !0, bytes: 0, avisos: Vec::new(), pedir, velocidad: 0, salto: 0, saltado: None };
        unsafe {
            let mut v = null_mut();
            assert_eq!(Voz::crear(&IID_TTS_ENGINE, &mut v), S_OK);
            assert_eq!(hablar(v, 0, null(), null(), &fr[0], (&raw mut p).cast()), S_OK);
            assert_eq!(restar(v), 0);
        }
        p
    }

    const TRES: &[(i32, &str, u32)] = &[(HABLAR, "Primera frase. Segunda frase larga. Tercera.", 0)];
    fn frases_dichas(p: &Programa) -> Vec<isize> {
        p.avisos.iter().filter(|a| a.0 == AVISO_FRASE).map(|a| a.2).collect()
    }

    #[test]
    fn avisa_de_frases_palabras_y_marcas() {
        let p = di(&[(HABLAR, "Hola, niño ", 7), (MARCAR, "12 aquí", 0), (HABLAR, "bueno. Adiós", 40)], None);
        let ve = |c| p.avisos.iter().filter(|a| a.0 == c).map(|a| (a.1, a.2)).collect::<Vec<_>>();
        assert_eq!(ve(AVISO_PALABRA), [(5, 7), (4, 13), (6, 40), (5, 47)]);
        // La frase sigue al otro lado de la marca: solo hay dos.
        assert_eq!(ve(AVISO_FRASE), [(11, 7), (5, 47)]);
        let m = p.avisos.iter().find(|a| a.0 == AVISO_MARCA).unwrap();
        assert_eq!((m.1, m.4.as_str()), (12, "12 aquí"));
    }

    #[test]
    fn calla_salta_y_cambia_de_velocidad() {
        let entera = di(TRES, None);
        assert_eq!(frases_dichas(&entera), [0, 15, 36]);
        let callada = di(TRES, Some((2, ABORTAR, 0)));
        assert_eq!(frases_dichas(&callada), [0, 15]);
        let adelante = di(TRES, Some((1, SALTAR, 2)));
        assert_eq!((frases_dichas(&adelante), adelante.saltado), (vec![0, 36], Some(2)));
        let atras = di(TRES, Some((2, SALTAR, -1)));
        assert_eq!((frases_dichas(&atras), atras.saltado), (vec![0, 15, 0, 15, 36], Some(-1)));
        let fin = di(TRES, Some((3, SALTAR, 5)));
        assert_eq!((frases_dichas(&fin), fin.saltado), (vec![0, 15, 36], Some(1)));
        let rapida = di(TRES, Some((1, VELOCIDAD, 10)));
        assert_eq!(frases_dichas(&rapida), [0, 15, 36]);
        let hasta = |p: &Programa| p.avisos.iter().find(|a| a.0 == AVISO_FRASE && a.2 == 15).unwrap().3;
        // La primera frase y su pausa duran lo mismo; el resto, mucho menos.
        assert!(hasta(&rapida).abs_diff(hasta(&entera)) < 4000, "{} {}", hasta(&rapida), hasta(&entera));
        assert!((rapida.bytes as u64 - hasta(&rapida)) * 4 < entera.bytes as u64 - hasta(&entera));
    }

    #[test]
    fn dos_interfaces_de_un_mismo_objeto() {
        unsafe {
            let (mut a, mut b, mut c) = (null_mut(), null_mut(), null_mut());
            assert_eq!(crate::DllGetClassObject(&CLASE, &IID_CLASS_FACTORY, &mut c), S_OK);
            assert_eq!(((*(*c.cast::<*const TablaFabrica>())).crear)(c, null_mut(), &IID_TTS_ENGINE, &mut a), S_OK);
            assert_eq!(consultar(a, &IID_OBJECT_WITH_TOKEN, &mut b), S_OK);
            assert_eq!(consultar2(b, &IID_UNKNOWN, &mut c), S_OK);
            assert_eq!(a, c);
            assert_eq!((restar2(b), restar(a), restar(a)), (2, 1, 0));
        }
    }
}
