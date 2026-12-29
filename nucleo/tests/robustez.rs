//! Pruebas de robustez: ninguna entrada puede colgar ni tumbar el motor.

use tiresias::idiomas;
use tiresias::motor::{Evento, Fin, Motor};
use tiresias::sintetizador::Azar;
use tiresias::voces::{param, PARAMETROS, VOCES};
use std::sync::atomic::Ordering;

const TROZOS: &[&str] = &[
    "a", "Z", "ñ", "ü", " ", "\n", "\t", ".", ",", "...", "?", "¿", "!", "-", "--", "_", "'", "’", "\"", "(", ")", "@",
    "#", "$", "€", "%", "0", "1", "9", "007", "1.234,56", "12/11/2026", "10:30", "25:99", ":", "/", "\\", "h'w", "h'v",
    "caesur", "😀", "👍🏽", "🇪🇸", "🇪", "\u{200d}", "\u{fe0f}", "\u{1f3fd}", "\u{20e3}", "\u{1b}", "\u{1b}{", "\u{1b}{i=",
    "\u{1b}{i=5}", "\u{1b}{l=en}", "\u{1b}{c=1}", "\u{1b}{v=99999}", "}", "{", "=", "\u{0}", "\u{7}", "\u{ffff}",
    "\u{10ffff}", "中文", "русский", "العربية", "ß", "œ", "http://", "www.", ".com", "a.b", "x@y.es", "º", "ª", "st",
    "²", "½", "km", "ABC", "aBcD", "zzzz", "rrrr", "aaaa", "ptk", "\u{301}", "\u{feff}", "１２３", "Ⅷ",
];

fn texto_aleatorio(azar: &mut Azar, n: usize) -> String {
    let mut s = String::new();
    for _ in 0..n {
        let k = azar.u32() as usize;
        if k % 7 == 0 {
            // Carácter Unicode cualquiera.
            if let Some(c) = char::from_u32(azar.u32() % 0x11_0000) {
                s.push(c);
            }
        } else {
            s.push_str(TROZOS[k % TROZOS.len()]);
        }
    }
    s
}

#[test]
fn texto_aleatorio_en_todos_los_idiomas() {
    let mut azar = Azar::nuevo(12345);
    let mut motor = Motor::nuevo();
    for ronda in 0..400 {
        let l = idiomas::lista()[ronda % idiomas::lista().len()];
        motor.config.idioma = l;
        motor.config.voz = VOCES[ronda % VOCES.len()];
        motor.config.modo_caracter = ronda % 11 == 0;
        motor.config.ajustes.fijar(param::PUNTUACION, (ronda % 4) as i32);
        motor.config.ajustes.fijar(param::NUMEROS, (ronda % 3) as i32);
        let t = texto_aleatorio(&mut azar, 1 + ronda % 25);
        let mut muestras = 0usize;
        let fin = motor.hablar(&t, |e| {
            if let Evento::Audio(a) = e {
                muestras += a.len();
            }
            // Límite de seguridad: nunca más de dos minutos de sonido.
            muestras < 22050 * 120
        });
        assert!(fin == Fin::Completo || muestras >= 22050 * 120, "ronda {ronda}: {t:?}");
    }
}

#[test]
fn parametros_extremos() {
    let mut motor = Motor::nuevo();
    let frase = "El veloz murciélago hindú comía feliz cardillo y kiwi, 123 veces.";
    for p in PARAMETROS {
        for v in [p.min, p.max, p.min - 1000, p.max + 1000, i32::MIN, i32::MAX] {
            let mut m = Motor::nuevo();
            m.config.ajustes.fijar(p.id, v);
            let leido = m.config.ajustes.leer(p.id);
            assert!((p.min..=p.max).contains(&leido), "{} fuera de rango", p.clave);
            let a = m.a_muestras(frase);
            assert!(!a.is_empty(), "sin sonido con {}={v}", p.clave);
        }
    }
    // Todos los parámetros al máximo y al mínimo a la vez.
    for extremo in [false, true] {
        for p in PARAMETROS {
            if p.id == param::FRECUENCIA_MUESTREO {
                continue;
            }
            motor.config.ajustes.fijar(p.id, if extremo { p.max } else { p.min });
        }
        for v in VOCES {
            motor.config.voz = *v;
            let _ = motor.a_muestras(frase);
        }
    }
    assert!(!motor.config.ajustes.fijar(999, 1));
    assert_eq!(motor.config.ajustes.leer(999), -1);
}

#[test]
fn salida_determinista() {
    let mut a = Motor::nuevo();
    let mut b = Motor::nuevo();
    let t = "La misma frase debe sonar siempre exactamente igual.";
    let x = a.a_muestras(t);
    let _ = b.a_muestras("Otra frase distinta antes.");
    let y = b.a_muestras(t);
    assert_eq!(x, y);
}

#[test]
fn sin_silencio_inicial_ni_final() {
    let mut m = Motor::nuevo();
    let fm = m.frecuencia() as usize;
    let a = m.a_muestras("Hola.");
    assert!(a.len() > fm / 10);
    // El sonido empieza en los primeros 15 ms.
    let ini = a.iter().position(|&s| s.unsigned_abs() > 300).unwrap_or(usize::MAX);
    assert!(ini < fm * 15 / 1000, "silencio inicial de {ini} muestras");
    // Y no queda más de 40 ms de silencio detrás.
    let fin = a.iter().rposition(|&s| s.unsigned_abs() > 100).unwrap_or(0);
    assert!(a.len() - fin < fm * 40 / 1000, "silencio final de {} muestras", a.len() - fin);
}

#[test]
fn letra_suelta_completa() {
    let mut m = Motor::nuevo();
    let fm = m.frecuencia() as usize;
    for letra in ["a", "b", "s", "1", "."] {
        let a = m.a_muestras(letra);
        assert!(a.len() > fm * 60 / 1000, "«{letra}» demasiado corta: {} muestras", a.len());
        assert!(a.iter().any(|&s| s.unsigned_abs() > 2000), "«{letra}» sin volumen");
    }
}

#[test]
fn cancelacion_inmediata() {
    let mut m = Motor::nuevo();
    let largo = "palabra ".repeat(2000);
    let parada = m.parada();
    let mut bloques = 0;
    let fin = m.hablar(&largo, |_| {
        bloques += 1;
        if bloques == 3 {
            parada.store(true, Ordering::SeqCst);
        }
        true
    });
    assert_eq!(fin, Fin::Cancelado);
    assert!(bloques <= 5, "siguió hablando {bloques} bloques tras pedir la parada");
    // Tras cancelar, el motor sigue funcionando.
    assert!(!m.a_muestras("Sigo aquí.").is_empty());
}

#[test]
fn marcas_en_orden_y_completas() {
    let mut m = Motor::nuevo();
    let mut vistas = Vec::new();
    m.hablar("\u{1b}{i=1}uno \u{1b}{i=2}dos, \u{1b}{i=3}tres.\u{1b}{i=4}", |e| {
        if let Evento::Marca(i) = e {
            vistas.push(i);
        }
        true
    });
    assert_eq!(vistas, vec![1, 2, 3, 4]);
    // La marca que sigue a un punto se avisa antes de la pausa de la frase.
    let mut orden: Vec<usize> = Vec::new();
    let mut muestras = 0usize;
    m.hablar("Hola mundo.\u{1b}{i=5} Adiós.", |e| {
        match e {
            Evento::Audio(a) => muestras += a.len(),
            Evento::Marca(_) => orden.push(muestras),
        }
        true
    });
    let hablado = Motor::nuevo().a_muestras("Hola mundo").len();
    assert_eq!(orden.len(), 1);
    assert!(orden[0] < hablado + 22050 / 20, "la marca llegó tras la pausa: {} frente a {hablado}", orden[0]);
    // Solo marcas, sin texto.
    vistas.clear();
    m.hablar("\u{1b}{i=9}", |e| {
        if let Evento::Marca(i) = e {
            vistas.push(i);
        }
        true
    });
    assert_eq!(vistas, vec![9]);
}

#[test]
fn frecuencias_de_muestreo() {
    for f in tiresias::motor::FRECUENCIAS {
        let mut m = Motor::nuevo();
        m.config.ajustes.fijar(param::FRECUENCIA_MUESTREO, f as i32);
        assert_eq!(m.frecuencia(), f);
        let a = m.a_muestras("Prueba de sonido.");
        assert!(a.len() > f as usize / 4);
        let pico = a.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(pico > 3000 && pico < 32700, "pico {pico} a {f} Hz");
    }
}

#[test]
fn sin_chasquidos_al_callar() {
    // Al acabar y en cada pausa la voz llega a cero sola, sin cortes, y dura lo mismo a cualquier frecuencia.
    for (idioma, frase) in [("es-ES", "Hola, ¿qué tal? Seis casas, dos voces."), ("en-US", "Yes, this is fine. Is it?"), ("ca-ES", "Bon dia, com va?")] {
        let mut ms = Vec::new();
        for f in tiresias::motor::FRECUENCIAS {
            let mut m = Motor::nuevo();
            m.config.fijar_idioma(idioma);
            m.config.ajustes.fijar(param::FRECUENCIA_MUESTREO, f as i32);
            let x = m.a_muestras(frase);
            ms.push(x.len() as f32 * 1000.0 / f as f32);
            assert_eq!(x[x.len() - 1], 0, "{idioma} a {f} Hz");
            // La última muestra antes de cada silencio exacto de 40 ms o más es casi cero.
            let (mut k, mut pausas) = (0, 0);
            while k < x.len() {
                let fin = x[k..].iter().position(|&v| v != 0).map(|n| k + n).unwrap_or(x.len());
                if (fin - k) as f32 >= f as f32 * 0.04 && k > 0 {
                    pausas += 1;
                    assert!(x[k - 1].unsigned_abs() <= 12, "{idioma} a {f} Hz: corta en {} (muestra {k})", x[k - 1]);
                }
                k = fin.max(k + 1);
            }
            assert!(pausas > 0, "{idioma} a {f} Hz: ninguna pausa en silencio");
        }
        let (menos, mas) = ms.iter().fold((f32::MAX, 0f32), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(mas - menos < 15.0, "{idioma}: dura de {menos} a {mas} ms según la frecuencia");
    }
}

#[test]
fn velocidad_cambia_la_duracion() {
    let frase = "Esta frase sirve para medir la velocidad de lectura del sintetizador.";
    let mut dur = Vec::new();
    for v in [0, 25, 50, 75, 100] {
        let mut m = Motor::nuevo();
        m.config.ajustes.fijar(param::VELOCIDAD, v);
        dur.push(m.a_muestras(frase).len());
    }
    for k in 1..dur.len() {
        assert!(dur[k] < dur[k - 1], "la velocidad no acorta: {dur:?}");
    }
    let mut m = Motor::nuevo();
    m.config.ajustes.fijar(param::VELOCIDAD, 100);
    m.config.ajustes.fijar(param::ACELERAR, 1);
    assert!(m.a_muestras(frase).len() < dur[4]);
}

#[test]
fn interfaz_c() {
    use tiresias::capi::*;
    use std::ffi::{c_int, c_void, CStr, CString};
    unsafe extern "C" fn retorno(usuario: *mut c_void, tipo: c_int, _m: *const i16, n: c_int, marca: c_int) -> c_int {
        let v = &mut *(usuario as *mut Vec<(c_int, c_int)>);
        v.push((tipo, if tipo == TRS_MARCA { marca } else { n }));
        0
    }
    unsafe {
        let m = trs_crear();
        assert!(!m.is_null());
        assert_eq!(CStr::from_ptr(trs_version()).to_str().unwrap(), tiresias::VERSION);
        assert!(trs_num_voces() >= 8 && trs_num_idiomas() >= 8 && trs_num_parametros() > 20);
        assert_eq!(trs_fijar_parametro(m, 1, 60), 1);
        assert_eq!(trs_leer_parametro(m, 1), 60);
        assert_eq!(trs_fijar_parametro(m, 999, 1), 0);
        let voz = CString::new("manto").unwrap();
        assert_eq!(trs_fijar_voz(m, voz.as_ptr()), 1);
        assert_eq!(CStr::from_ptr(trs_voz_actual(m)).to_str().unwrap(), "manto");
        assert_eq!(trs_fijar_voz(m, std::ptr::null()), 0);
        assert!(trs_voz_id(-1).is_null() && trs_voz_id(9999).is_null());
        let mut eventos: Vec<(c_int, c_int)> = Vec::new();
        let t = CString::new("Hola \u{1b}{i=3}mundo").unwrap();
        let r = trs_sintetizar(m, t.as_ptr(), Some(retorno), &mut eventos as *mut _ as *mut c_void);
        assert_eq!(r, 0);
        assert!(eventos.iter().any(|e| e.0 == TRS_AUDIO && e.1 > 0));
        assert!(eventos.contains(&(TRS_MARCA, 3)));
        assert_eq!(eventos.last().unwrap().0, TRS_FIN);
        assert_eq!(trs_sintetizar(m, std::ptr::null(), Some(retorno), std::ptr::null_mut()), -1);
        assert_eq!(trs_sintetizar(std::ptr::null_mut(), t.as_ptr(), Some(retorno), std::ptr::null_mut()), -1);
        trs_detener(std::ptr::null_mut());
        trs_destruir(m);
        trs_destruir(std::ptr::null_mut());
    }
}
