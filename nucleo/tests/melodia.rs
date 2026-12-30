//! Pruebas de la melodía (f0) del español: niveles de los tonos, efecto del
//! tono, la inflexión y la velocidad. Los valores esperados son los de la
//! escala clásica: tono 65 = 118,9 Hz; con inflexión 30 la ventana es de
//! 35,7 Hz y la base de 86,8 Hz.

use tiresias::acustica::Plan;
use tiresias::motor::Config;
use tiresias::texto::analizar;
use tiresias::voces::param;

/// f0 (Hz) de los cuadros con voz de la primera cláusula del texto, cada 5 ms.
fn f0(cfg: &Config, texto: &str) -> Vec<f32> {
    let cls = analizar(texto, &cfg.ajustes, cfg.idioma, &cfg.diccionario, cfg.modo_caracter);
    let mut plan = Plan::nuevo(&cls[0], &cfg.voz, &cfg.ajustes);
    let mut v = Vec::new();
    let mut t = 0.0;
    while t < plan.duracion_ms {
        let c = plan.cuadro(t);
        if c.av > 0.0 {
            v.push(c.f0);
        }
        t += 5.0;
    }
    v
}

fn maximo(v: &[f32]) -> f32 {
    v.iter().cloned().fold(0.0, f32::max)
}

fn cerca(a: f32, b: f32, margen: f32) -> bool {
    (a - b).abs() <= margen
}

#[test]
fn niveles_de_una_enunciativa() {
    let cfg = Config::default();
    let v = f0(&cfg, "La casa es bonita.");
    // Arranque en el nivel 50, pico del primer acento en 180 y final en −40.
    assert!(cerca(v[0], 104.7, 1.5), "arranque {}", v[0]);
    assert!(cerca(maximo(&v), 150.3, 2.0), "pico {}", maximo(&v));
    assert!(cerca(*v.last().unwrap(), 70.9, 1.5), "final {}", v.last().unwrap());
}

#[test]
fn finales_segun_el_signo() {
    let cfg = Config::default();
    let fin = |t: &str| *f0(&cfg, t).last().unwrap();
    // Pregunta total: nivel 190. Coma: 100. Exclamación: −50. Suspensivos: 30.
    assert!(cerca(fin("¿Vienes mañana a la fiesta?"), 153.3, 2.0), "{}", fin("¿Vienes mañana a la fiesta?"));
    assert!(cerca(fin("En la casa, podemos empezar."), 122.0, 2.5), "{}", fin("En la casa, podemos empezar."));
    assert!(cerca(fin("¡Cuidado con el perro!"), 68.0, 2.0), "{}", fin("¡Cuidado con el perro!"));
    assert!(cerca(fin("No sé qué decirte..."), 96.0, 2.5), "{}", fin("No sé qué decirte..."));
    // Una palabra sola: sube a 70 en la tónica y acaba como cualquier enunciativa.
    let v = f0(&cfg, "Aceptar");
    assert!(cerca(maximo(&v), 111.8, 1.5) && cerca(*v.last().unwrap(), 72.0, 1.5), "{:?}", v);
}

#[test]
fn inflexion_tono_y_velocidad() {
    // Sin inflexión la melodía es plana en el tono de la voz.
    let mut cfg = Config::default();
    cfg.ajustes.fijar(param::ENTONACION, 20);
    let v = f0(&cfg, "La casa es bonita.");
    assert!(v.iter().all(|&x| cerca(x, 118.9, 0.3)), "{:?}", v);
    // La inflexión estira la melodía en torno al mismo eje.
    let mut cfg = Config::default();
    cfg.ajustes.fijar(param::ENTONACION, 55);
    let v = f0(&cfg, "La casa es bonita.");
    assert!(cerca(maximo(&v), 155.7, 2.0) && cerca(*v.last().unwrap(), 63.2, 1.5), "{} {}", maximo(&v), v.last().unwrap());
    // La velocidad no cambia los niveles.
    let mut cfg = Config::default();
    cfg.ajustes.fijar(param::VELOCIDAD, 104);
    let v = f0(&cfg, "La casa es bonita.");
    assert!(cerca(maximo(&v), 150.3, 2.5) && cerca(*v.last().unwrap(), 70.9, 1.5), "{} {}", maximo(&v), v.last().unwrap());
    // El tono mueve toda la melodía en proporción.
    let mut cfg = Config::default();
    cfg.ajustes.fijar(param::TONO, 65);
    let v = f0(&cfg, "La casa es bonita.");
    assert!(cerca(maximo(&v), 249.0, 3.0) && cerca(*v.last().unwrap(), 118.4, 2.0), "{} {}", maximo(&v), v.last().unwrap());
}

/// «Los puritanos de todo y los»: que la frase acabe en «los» no da fuerza al
/// primer «Los», que subía el tono y dejaba «puritanos» sin su acento.
#[test]
fn el_articulo_repetido_al_final_no_acentua_al_primero() {
    for (idioma, frase, suelta) in [
        ("es-ES", "Los puritanos de todo y los", "Los puritanos de todo"),
        ("es-MX", "Las casas y las", "Las casas"),
    ] {
        let mut m = tiresias::motor::Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        let c = &m.config;
        let primero = |t: &str| {
            let cl = tiresias::texto::analizar(t, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter);
            cl[0].segs.iter().find(|s| s.fon.es_nucleo()).expect("vocal").acento
        };
        assert_eq!(primero(frase), 0, "{idioma} {frase}");
        assert_eq!(primero(suelta), 0, "{idioma} {suelta}");
        // El último sí lleva acento: «las casas y las», pero no «el perro y el».
        let ultimo = |t: &str| {
            let cl = tiresias::texto::analizar(t, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter);
            cl[0].segs.iter().rev().find(|s| s.fon.es_nucleo()).expect("vocal").acento
        };
        assert_eq!(ultimo("Las casas y las"), 1, "{idioma}");
        assert_eq!(ultimo("Vino a ver la"), 1, "{idioma}");
        assert_eq!(ultimo("El perro y el"), 0, "{idioma}");
    }
}
