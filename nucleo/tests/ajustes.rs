//! Todos los ajustes se pueden cambiar y se oyen: cada parámetro, llevado a
//! otro valor, cambia el sonido (o el texto leído) en la dirección esperada.

use tiresias::acustica::Plan;
use tiresias::motor::Motor;
use tiresias::voces::{param, PARAMETROS};

/// Texto en que el parámetro tiene algo que hacer.
fn texto(id: i32, idioma: &str) -> (&'static str, bool) {
    match id {
        param::PUNTUACION => ("uno (dos) tres; cuatro", false),
        param::EMOJIS => ("hola 😀 adiós", false),
        param::TONOS_PIEL => ("hola 👍🏽 adiós", false),
        param::NUMEROS => ("el 123456", false),
        param::ABREVIATURAS => ("son 15 km", false),
        param::CIFRAS_DESDE => ("el 1234567", false),
        param::PREGUNTAS if idioma == "en-US" => ("Where is the file?", false),
        param::PREGUNTAS => ("¿Dónde está el archivo?", false),
        param::SIGLAS => ("la UE", false),
        param::EXTRANJERISMOS => ("El software de YouTube.", false),
        param::REPETICIONES => ("fin ----- fin", false),
        param::MAYUSCULAS_TONO | param::DECIR_MAYUSCULA | param::DELETREO_FONETICO | param::VELOCIDAD_DELETREO => ("aB", true),
        _ => ("Hola, esta es una prueba sencilla. ¿Se oye bien?", false),
    }
}

fn decir(id: i32, valor: i32, idioma: &str) -> Vec<i16> {
    let mut m = Motor::nuevo();
    assert!(m.config.fijar_idioma(idioma));
    let (t, deletrear) = texto(id, idioma);
    m.config.modo_caracter = deletrear;
    if id == param::PUNTUACION || id == param::REPETICIONES {
        m.config.ajustes.fijar(param::PUNTUACION, 3);
    }
    assert!(m.config.ajustes.fijar(id, valor), "parámetro {id}");
    m.a_muestras(t)
}

#[test]
fn cada_parametro_cambia_el_sonido() {
    let mut mudos = Vec::new();
    for idioma in ["es-ES", "en-US"] {
        for p in PARAMETROS {
            // En inglés no hay palabras inglesas que adaptar.
            if p.id == param::EXTRANJERISMOS && idioma == "en-US" {
                continue;
            }
            // Los dos extremos del ajuste deben sonar distinto. En «cifras_desde»,
            // 0 lo apaga y el máximo solo vale para números larguísimos.
            // En español, «preguntas» en 2 es lo mismo que en 0.
            let max = if p.id == param::CIFRAS_DESDE { 4 } else if p.id == param::PREGUNTAS { 1 } else { p.max };
            let (a, b) = (decir(p.id, p.min, idioma), decir(p.id, max, idioma));
            if a == b {
                mudos.push(format!("{} ({idioma})", p.clave));
            }
        }
    }
    assert!(mudos.is_empty(), "no hacen nada: {mudos:?}");
}

#[test]
fn los_ajustes_continuos_responden_a_pasos_pequenos() {
    // Un paso de 5 en el deslizador ya cambia el sonido, arriba y abajo.
    for id in [
        param::VELOCIDAD, param::TONO, param::ENTONACION, param::VOLUMEN, param::CABEZA, param::BRILLO, param::TENSION,
        param::CLARIDAD, param::TEMBLOR, param::ENFASIS, param::PAUSAS, param::PAUSA_COMA, param::PAUSA_FRASE, param::GRAVES,
        param::AGUDOS_EXTENDIDOS,
    ] {
        let p = PARAMETROS.iter().find(|p| p.id == id).unwrap();
        for v in [p.defecto - 5, p.defecto + 5] {
            // La voz Tiresias no tiembla: por debajo de 50 no hay nada que quitar.
            // Los agudos extendidos parten de 0.
            if id == param::TEMBLOR && v < p.defecto || v < p.min {
                continue;
            }
            for idioma in ["es-ES", "en-US"] {
                assert!(decir(id, p.defecto, idioma) != decir(id, v, idioma), "{} {v} ({idioma})", p.clave);
            }
        }
    }
}

#[test]
fn la_velocidad_acorta_y_la_claridad_alarga() {
    for idioma in ["es-ES", "en-US", "it-IT", "fr-FR", "de-DE", "pt-BR", "es-MX"] {
        let mut antes = usize::MAX;
        for v in [20, 50, 80, 110, 140, 170] {
            let n = decir(param::VELOCIDAD, v, idioma).len();
            assert!(n < antes, "velocidad {v} en {idioma}");
            antes = n;
        }
        let (menos, mas) = (decir(param::CLARIDAD, 0, idioma).len(), decir(param::CLARIDAD, 100, idioma).len());
        assert!(mas > menos, "claridad en {idioma}");
        let (menos, mas) = (decir(param::PAUSAS, 0, idioma).len(), decir(param::PAUSAS, 100, idioma).len());
        assert!(mas > menos, "pausas en {idioma}");
    }
}

#[test]
fn preguntas_y_cifras() {
    // Con «preguntas» en 1, la que empieza por una interrogativa también sube.
    let final_hz = |idioma: &str, t: &str, valor: i32| {
        let mut m = Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        m.config.ajustes.fijar(param::PREGUNTAS, valor);
        let c = &m.config;
        let cls = tiresias::texto::analizar(t, &c.ajustes, c.idioma, &c.diccionario, false);
        let mut plan = Plan::nuevo(cls.last().unwrap(), &c.voz, &c.ajustes);
        let cuadros: Vec<_> = (0..(plan.duracion_ms / 5.0) as usize).map(|k| plan.cuadro(k as f32 * 5.0)).collect();
        cuadros.iter().rev().find(|c| c.av > 0.0).unwrap().f0
    };
    for (idioma, t) in [("en-US", "Where is the file?"), ("fr-FR", "Où est le fichier ?"), ("de-DE", "Wo ist die Datei?"), ("pt-BR", "Onde está o arquivo?")] {
        let (natural, sube) = (final_hz(idioma, t, 0), final_hz(idioma, t, 1));
        assert!(sube > natural + 20.0, "{idioma}: {natural} {sube}");
        // En su valor inicial, solo suben todas en inglés y en alemán.
        let inicial = final_hz(idioma, t, 2);
        if matches!(idioma, "en-US" | "de-DE") {
            assert!(inicial > natural + 20.0, "{idioma}: {natural} {inicial}");
        } else {
            assert_eq!(inicial, natural, "{idioma}");
        }
    }
    // En 1 suben todas, también en las lenguas que nunca lo hacen y en las que dan a elegir.
    for (idioma, t) in [
        ("en-GB", "What is your name?"), ("en-GB", "Who is there?"), ("en-GB", "Tea or coffee?"), ("fi-FI", "Mitä kuuluu?"), ("fi-FI", "Kuka?"),
        ("fr-FR", "Thé ou café ?"), ("fr-CA", "Thé ou café ?"), ("es-ES", "¿Quién?"), ("it-IT", "Chi è?"), ("ca-ES", "Què vols?"), ("eu-ES", "Nor da?"),
    ] {
        let sube = final_hz(idioma, t, 1);
        assert!(sube > 110.0, "{idioma}: {t}: {sube}");
    }
    // «cifras_desde»: desde ese número de cifras, una a una.
    let leido = |valor: i32, t: &str| {
        let mut m = Motor::nuevo();
        m.config.ajustes.fijar(param::CIFRAS_DESDE, valor);
        let c = &m.config;
        tiresias::texto::normalizar(t, &c.ajustes, c.idioma, &c.diccionario, false)
    };
    assert_eq!(leido(5, "el 1234"), leido(0, "el 1234"));
    assert!(leido(5, "el 12345").contains("uno dos tres cuatro cinco"), "{}", leido(5, "el 12345"));
    assert_eq!(leido(5, "son 12.345 euros"), leido(0, "son 12.345 euros"));
}
