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
