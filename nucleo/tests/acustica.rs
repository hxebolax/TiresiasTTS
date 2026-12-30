//! Pruebas del modelo acústico: ningún fonema, voz ni velocidad puede
//! producir parámetros inválidos, y el sonido debe salir con nivel sensato.

use tiresias::acustica::{Clausula, Plan, Tonema};
use tiresias::fonemas::{Fon, Seg};
use tiresias::motor::Motor;
use tiresias::voces::{param, Ajustes, PARAMETROS, VOCES};

fn todos() -> Vec<Fon> {
    // Los números del enumerado son seguidos.
    (0..Fon::CUANTOS as u8).map(|x| unsafe { std::mem::transmute::<u8, Fon>(x) }).collect()
}

fn comprobar(cl: &Clausula, aj: &Ajustes) {
    for voz in VOCES {
        let mut plan = Plan::nuevo(cl, voz, aj);
        assert!(plan.duracion_ms.is_finite() && plan.duracion_ms >= 0.0 && plan.duracion_ms < 60_000.0);
        let mut t = 0.0;
        while t <= plan.duracion_ms + 5.0 {
            let c = plan.cuadro(t);
            for k in 0..5 {
                assert!(c.f[k].is_finite() && c.f[k] > 50.0 && c.f[k] < 6000.0, "formante {k} = {} en {:?}", c.f[k], cl.segs);
                // Una cabeza de niño no tiene quinto formante: ancho cero.
                let falta = k == 4 && voz.genero != 0 && voz.cabeza <= 35 && c.b[k] == 0.0;
                assert!(falta || c.b[k].is_finite() && c.b[k] > 10.0 && c.b[k] < 4000.0, "ancho {k} = {} en {}", c.b[k], voz.id);
                assert!(c.a[k].is_finite() && (0.0..=90.0).contains(&c.a[k]));
            }
            assert!(c.f0.is_finite() && c.f0 >= 30.0 && c.f0 <= 1500.0, "f0 = {}", c.f0);
            for (nombre, v) in [("av", c.av), ("ah", c.ah), ("af", c.af), ("ab", c.ab), ("tl", c.tl)] {
                assert!(v.is_finite() && (0.0..=90.0).contains(&v), "{nombre} = {v} en {:?}", cl.segs);
            }
            assert!(c.fnz.is_finite() && c.fnz >= 100.0 && c.fnz <= 1000.0);
            assert!(c.ganancia.is_finite() && c.ganancia >= 0.0);
            t += 2.5;
        }
    }
}

#[test]
fn todos_los_fonemas_en_todos_los_contextos() {
    let fonemas = todos();
    let vocales = [Fon::A, Fon::I, Fon::U];
    let mut ajustes = vec![Ajustes::default()];
    let mut rapido = Ajustes::default();
    rapido.fijar(param::VELOCIDAD, 100);
    rapido.fijar(param::ACELERAR, 1);
    ajustes.push(rapido);
    let mut lento = Ajustes::default();
    lento.fijar(param::VELOCIDAD, 0);
    ajustes.push(lento);
    for aj in &ajustes {
        for &f in &fonemas {
            // Solo, entre vocales, en grupo y al final.
            for &v in &vocales {
                for tonema in [Tonema::Punto, Tonema::Interrogacion, Tonema::Coma, Tonema::Continua] {
                    let mut cl = Clausula::nueva(tonema);
                    let mut s0 = Seg::tonica(v);
                    s0.ini_palabra = true;
                    cl.segs = vec![s0, Seg::nuevo(f), Seg::nuevo(v), Seg::nuevo(f)];
                    comprobar(&cl, aj);
                }
            }
            let mut cl = Clausula::nueva(Tonema::Punto);
            cl.segs = vec![Seg::nuevo(f)];
            comprobar(&cl, aj);
            for &g in &[Fon::P, Fon::S, Fon::R, Fon::N, Fon::L, Fon::Pau] {
                let mut cl = Clausula::nueva(Tonema::Exclamacion);
                cl.segs = vec![Seg::nuevo(g), Seg::nuevo(f), Seg::tonica(Fon::E), Seg::nuevo(f), Seg::nuevo(g)];
                comprobar(&cl, aj);
            }
        }
    }
    let vacia = Clausula::nueva(Tonema::Punto);
    comprobar(&vacia, &Ajustes::default());
}

#[test]
fn parametros_extremos_no_rompen_nada() {
    for extremo in [false, true] {
        let mut m = Motor::nuevo();
        for p in PARAMETROS {
            if p.id == param::FRECUENCIA_MUESTREO {
                continue;
            }
            m.config.ajustes.fijar(p.id, if extremo { p.max } else { p.min });
        }
        for voz in VOCES {
            m.config.voz = *voz;
            let pcm = m.a_muestras("Hola, ¿qué tal? Árbol, perro, niño, chaqueta.");
            if !extremo {
                // Con el volumen a cero debe haber silencio, sin fallos.
                assert!(pcm.iter().all(|&x| x == 0));
            }
        }
    }
}

#[test]
fn nivel_y_determinismo() {
    for fm in [8000, 11025, 16000, 22050, 44100, 48000] {
        let mut m = Motor::nuevo();
        m.config.ajustes.fijar(param::FRECUENCIA_MUESTREO, fm);
        let a = m.a_muestras("La casa roja es de mi hermano.");
        let b = m.a_muestras("La casa roja es de mi hermano.");
        assert_eq!(a, b, "la misma frase debe sonar siempre igual");
        let seg = a.len() as f32 / fm as f32;
        assert!(seg > 1.2 && seg < 3.5, "duración {seg} s a {fm} Hz");
        let pico = a.iter().map(|x| x.unsigned_abs()).max().unwrap();
        assert!(pico > 6000 && pico < 32000, "pico {pico} a {fm} Hz");
        // Sin silencio inicial apreciable: la voz empieza en los primeros 15 ms.
        let inicio = a.iter().position(|x| x.unsigned_abs() > 300).unwrap();
        assert!((inicio as f32) < fm as f32 * 0.015, "la voz tarda {inicio} muestras en empezar a {fm} Hz");
    }
}

/// La jota tras ene entra de golpe: si crece poco a poco, «Ángel» suena «Anquel».
#[test]
fn el_roce_tras_nasal_entra_de_golpe() {
    for idioma in ["es-ES", "es-MX", "gl-ES"] {
        for texto in ["Ángel", "monja", "en general"] {
            let mut m = Motor::nuevo();
            assert!(m.config.fijar_idioma(idioma));
            let c = &m.config;
            let cl = &tiresias::texto::analizar(texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
            let mut plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
            let cuadros: Vec<_> = (0..plan.duracion_ms as usize).map(|t| plan.cuadro(t as f32)).collect();
            let entra = cuadros.iter().position(|q| q.af > 20.0).expect("sin roce");
            let q = &cuadros[entra + 15];
            let nivel = q.a.iter().fold(q.ab, |x, &y| x.max(y));
            assert!(nivel > 50.0, "{idioma} «{texto}»: {nivel} dB a los 15 ms");
        }
    }
}

/// «robot», «init»: al soltarse la «t» final queda un soplo flojo, sin apenas
/// chasquido, como en la voz de referencia.
#[test]
fn la_te_final_se_suelta_con_un_soplo_flojo() {
    for idioma in ["es-ES", "es-MX", "gl-ES", "eu-ES", "ca-ES"] {
        let mut m = Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        let c = &m.config;
        let cl = &tiresias::texto::analizar("robot", &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
        let mut plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
        let cuadros: Vec<_> = (0..plan.duracion_ms as usize).map(|t| plan.cuadro(t as f32)).collect();
        let sorda = cuadros.iter().rposition(|q| q.av > 5.0).unwrap();
        let soplo: Vec<_> = cuadros[sorda + 1..].iter().filter(|q| q.ah > 1.0).collect();
        assert!(!soplo.is_empty(), "{idioma}");
        for q in &soplo {
            assert!(q.ah <= 40.5 && q.a.iter().all(|&a| a <= 47.5), "{idioma}: {} y {:?}", q.ah, q.a);
        }
    }
}

/// «build», «stand»: la «d» final tras «l» o «n» se apaga como la de
/// «verdad», sin la explosión con aire que la hacía sonar a «p».
#[test]
fn la_de_final_tras_consonante_no_explota() {
    for idioma in ["es-ES", "es-MX", "gl-ES"] {
        for palabra in ["build", "gold", "stand", "verdad"] {
            let mut m = Motor::nuevo();
            assert!(m.config.fijar_idioma(idioma));
            let c = &m.config;
            let cl = &tiresias::texto::analizar(palabra, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
            let mut plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
            let fin = plan.duracion_ms as usize;
            for t in fin.saturating_sub(50)..fin {
                let q = plan.cuadro(t as f32);
                assert!(q.ah < 1.0 && q.av < 25.0, "{idioma} {palabra} a {t} ms: voz {} y soplo {}", q.av, q.ah);
            }
        }
    }
}

/// La vocal de una palabra de una sílaba dicha sola dura lo que en la voz de
/// referencia, y lo aprendido sigue valiendo dentro de una frase.
#[test]
fn la_vocal_de_un_monosilabo_suelto() {
    let vocal = |idioma: &str, texto: &str| -> f32 {
        let mut m = Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        let c = &m.config;
        let cl = &tiresias::texto::analizar(texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
        let i = cl.segs.iter().position(|s| s.acento == 1).unwrap();
        let plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
        plan.inicios[i + 1] - plan.inicios[i]
    };
    let casos: [(&str, &[(&str, f32)]); 2] = [
        ("es-ES", &[("build", 117.0), ("field", 130.0), ("gold", 139.0), ("web", 123.0), ("red", 133.0), ("test", 95.0), ("box", 71.0), ("plan", 110.0), ("club", 87.0), ("build?", 128.0)]),
        ("es-MX", &[("build", 124.0), ("gold", 139.0), ("web", 138.0), ("red", 184.0), ("test", 77.0), ("plan", 170.0), ("tren", 199.0)]),
    ];
    for (idioma, lista) in casos {
        for (palabra, ms) in lista {
            let v = vocal(idioma, palabra);
            assert!((v - ms).abs() <= 6.0, "{idioma} {palabra}: {v} ms y no {ms}");
        }
    }
    assert!(vocal("es-ES", "el build nuevo") < 90.0);
}

/// Por mucha velocidad que haya, la «p», la «t» y la «k» que abren la voz
/// conservan su explosión: sin ella «tiene» suena a «iene» y la letra «t», a «e».
#[test]
fn la_explosion_no_se_pierde_a_gran_velocidad() {
    for idioma in ["es-ES", "es-MX", "gl-ES", "eu-ES", "ca-ES"] {
        for velocidad in [50, 90, 110, 130, 160, 200, 250] {
            for palabra in ["tiene", "te", "pe", "casa", "patata"] {
                let mut m = Motor::nuevo();
                assert!(m.config.fijar_idioma(idioma));
                m.config.ajustes.fijar(tiresias::voces::param::VELOCIDAD, velocidad);
                let c = &m.config;
                let cl = &tiresias::texto::analizar(palabra, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
                let mut plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
                let fin = plan.inicios[1];
                // Se mira cada cinco milisegundos, como los renueva la voz de España.
                let ruido = (0..).map(|k| k as f32 * 5.0).take_while(|&t| t < fin).filter(|&t| plan.cuadro(t).af > 30.0).count();
                assert!(ruido > 0, "{idioma} {palabra} a {velocidad}: la explosión no se oye");
            }
        }
    }
}

/// «e», «te», «ya»: una sílaba suelta sube y baja como en la voz de referencia.
#[test]
fn la_melodia_de_una_silaba_suelta() {
    // Hz al empezar, en el pico y al acabar.
    let casos = [
        ("es-ES", "e", [111.7, 111.7, 72.5]),
        ("es-ES", "te", [104.6, 111.7, 72.5]),
        ("es-MX", "e", [126.0, 126.0, 72.5]),
        ("es-MX", "te", [104.6, 126.0, 72.5]),
        ("es-MX", "ya", [104.6, 126.0, 72.5]),
        ("es-MX", "¡oh!", [104.6, 147.4, 68.9]),
    ];
    for (idioma, palabra, hz) in casos {
        let mut m = Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        let c = &m.config;
        let cl = &tiresias::texto::analizar(palabra, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
        let mut plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
        let fin = *plan.inicios.last().unwrap();
        let tonos: Vec<f32> = (0..=fin as usize).map(|t| plan.cuadro(t as f32).f0).collect();
        let pico = tonos.iter().copied().fold(0.0, f32::max);
        for (v, r) in [tonos[0], pico, *tonos.last().unwrap()].into_iter().zip(hz) {
            assert!((v - r).abs() < 2.0, "{idioma} {palabra}: {v} Hz y no {r}");
        }
    }
}

/// «Alcántar», «Héctor», «túnel»: la última vocal, átona y ante «r» o «l», dura
/// lo que en la voz de referencia, con la frase cerrada y en el aire.
#[test]
fn la_ultima_vocal_ante_erre_o_ele() {
    let casos: [(&str, &[(&str, f32)]); 2] = [
        ("es-ES", &[("Alcántar", 61.0), ("Alcántar,", 90.0), ("el señor Alcántar.", 61.0), ("Héctor", 40.0), ("almíbar", 70.0), ("almíbar,", 121.0), ("Óscar", 56.0), ("Júpiter,", 36.0), ("túnel", 79.0), ("túnel,", 110.0)]),
        ("es-MX", &[("Alcántar", 65.0), ("Alcántar,", 95.0), ("dólar", 65.0), ("Óscar", 60.0), ("túnel", 62.0), ("túnel,", 88.0)]),
    ];
    for (idioma, lista) in casos {
        for (texto, ms) in lista {
            let mut m = Motor::nuevo();
            assert!(m.config.fijar_idioma(idioma));
            let c = &m.config;
            let cl = &tiresias::texto::analizar(texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
            let plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
            let i = cl.segs.iter().rposition(|s| s.fon.es_vocal()).unwrap();
            let v = plan.inicios[i + 1] - plan.inicios[i];
            assert!((v - ms).abs() <= 1.0, "{idioma} {texto}: {v} ms y no {ms}");
        }
    }
}

/// «fácil», «azúcar», «realmente»: el tono de una palabra suelta sube en la
/// vocal tónica, y en los adverbios en «-mente», dos veces, como en la voz de
/// referencia.
#[test]
fn la_melodia_de_una_palabra_suelta() {
    // Milisegundos y hercios de algunos puntos de la curva.
    let casos: [(&str, &str, &[(f32, f32)]); 7] = [
        ("es-ES", "fácil", &[(0.0, 104.6), (160.0, 111.6), (300.0, 94.0)]),
        ("es-ES", "azúcar", &[(0.0, 104.6), (200.0, 111.3), (300.0, 98.0)]),
        ("es-ES", "corriente", &[(0.0, 104.6), (205.0, 111.3), (360.0, 86.3)]),
        ("es-ES", "realmente", &[(0.0, 111.7), (215.0, 150.0), (360.0, 111.2), (525.0, 86.0)]),
        ("es-ES", "perfectamente", &[(0.0, 111.7), (265.0, 150.0), (392.0, 104.4), (540.0, 111.2)]),
        ("es-MX", "mandó", &[(0.0, 104.6), (250.0, 125.7), (295.0, 86.0)]),
        ("es-MX", "realmente", &[(0.0, 111.7), (187.0, 142.5), (250.0, 115.5), (400.0, 125.3)]),
    ];
    for (idioma, palabra, puntos) in casos {
        let mut m = Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        let c = &m.config;
        let cl = &tiresias::texto::analizar(palabra, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)[0];
        let mut plan = Plan::nuevo(cl, &c.voz, &c.ajustes);
        for &(t, hz) in puntos {
            let v = plan.cuadro(t).f0;
            assert!((v - hz).abs() < 4.0, "{idioma} {palabra} a los {t} ms: {v} Hz y no {hz}");
        }
    }
}
