//! La cola con que se apaga la voz al acabar una cláusula.
//!
//! Desde que termina el último sonido hasta que la voz calla pasan unos
//! milisegundos, y cuántos son depende del idioma, de ese sonido y del signo
//! que cierra la cláusula. En francés la «i» final de frase se apaga en
//! 150 ms, y ante coma o en una pregunta en 60; tras «r» o «s» son 100. En
//! finés son 30 tras una vocal corta y 75 tras una larga.
//!
//! `nucleo/datos/colas.txt` lleva lo medido en la voz de referencia con
//! `pruebas/referencia/medir_colas.py`. Cada línea trae, separados por
//! tabuladores, el idioma, el número del fonema, si es largo, el signo (el
//! número de [`signo`]), los milisegundos a velocidad normal y, para quien lo
//! lea, el símbolo. Los milisegundos cuentan los 3 con que se cierra cada
//! cláusula. Donde no hay medida valen las reglas generales de `acustica`.
//!
//! Alguna cola depende además del sonido anterior: en inglés la «d» final
//! se suelta en 133 ms, pero en 43 si va tras «l» («field», «old»,
//! «called»). Esas líneas llevan dos columnas más, el número del fonema
//! anterior y su símbolo, y solo valen tras él.

use crate::acustica::Tonema;
use crate::fonemas::{Clase, Fon};
use std::sync::OnceLock;

/// Una medida de la tabla.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cola {
    fon: u8,
    largo: bool,
    signo: u8,
    ms: f32,
    /// El sonido anterior, si la medida solo vale tras él.
    tras: Option<u8>,
}

/// Menos medidas que estas no bastan para hablar de una clase de sonidos.
const MINIMO: usize = 3;

/// El número con que la tabla guarda la cola de las vocales nasales, que es la
/// misma para todas: «~» en la columna del fonema.
const NASAL: u8 = u8::MAX;

/// Lo que lleva en `tras` la medida que solo vale si lo que sigue empieza por
/// una palabra átona.
const ATONA: u8 = u8::MAX - 1;

/// El signo, punto o coma, al que se acude cuando falta la medida del propio
/// y las del idioma no dicen a cuál se parece: en casi todos solo los
/// suspensivos dejan la voz abierta como la coma.
const SUPLENTE: [u8; 7] = [0, 1, 0, 0, 0, 1, 0];

/// El número que lleva en la tabla el signo que cierra la cláusula; ninguno
/// si la frase sigue sin pausa. El punto y coma tiene el tonema de los dos
/// puntos, pero su cola es otra. La coma y los puntos suspensivos que cierran
/// el texto («Guardar como...», un renglón que acaba en coma) apagan la voz
/// como una pregunta: en español, inglés y alemán una vocal tarda entonces
/// 63 ms, y 32 si la frase sigue.
pub fn signo(t: Tonema, punto_y_coma: bool, ultima: bool) -> Option<u8> {
    match t {
        Tonema::Coma | Tonema::Suspensivos if ultima => Some(2),
        Tonema::Punto => Some(0),
        Tonema::Coma => Some(1),
        Tonema::Interrogacion | Tonema::InterrogacionParcial => Some(2),
        Tonema::Exclamacion => Some(3),
        Tonema::DosPuntos if punto_y_coma => Some(6),
        Tonema::DosPuntos => Some(4),
        Tonema::Suspensivos => Some(5),
        Tonema::Continua => None,
    }
}

fn leer(datos: &'static str) -> Vec<(&'static str, Vec<Cola>)> {
    let mut t: Vec<(&'static str, Vec<Cola>)> = Vec::new();
    for l in datos.lines().filter(|l| !l.starts_with('#')) {
        let mut c = l.split('\t');
        let (Some(idioma), Some(fon), Some(largo), Some(signo), Some(ms)) = (c.next(), c.next(), c.next(), c.next(), c.next()) else { continue };
        let fon = if fon == "~" { Ok(NASAL) } else { fon.parse::<u8>() };
        let (Ok(fon), Ok(signo), Ok(ms)) = (fon, signo.parse::<u8>(), ms.trim().parse::<f32>()) else { continue };
        // Tras el símbolo, el fonema anterior al que se ciñe la medida, o
        // «átona» si vale ante una palabra sin acento.
        let tras = c.nth(1).map(str::trim).and_then(|t| if t == "átona" { Some(ATONA) } else { t.parse::<u8>().ok() });
        let cola = Cola { fon, largo: largo == "1", signo, ms, tras };
        match t.iter_mut().find(|(i, _)| *i == idioma) {
            Some((_, v)) => v.push(cola),
            None => t.push((idioma, vec![cola])),
        }
    }
    t
}

fn tabla() -> &'static [(&'static str, Vec<Cola>)] {
    static T: OnceLock<Vec<(&'static str, Vec<Cola>)>> = OnceLock::new();
    T.get_or_init(|| leer(include_str!("../datos/colas.txt")))
}

/// Las colas medidas de un idioma; ninguna si la voz de referencia no lo habla.
pub fn de(idioma: &str) -> &'static [Cola] {
    tabla().iter().find(|(i, _)| *i == idioma).map(|(_, v)| v.as_slice()).unwrap_or(&[])
}

/// A cuál se parece ese signo en estas medidas, al punto o a la coma. Lo
/// dicen los sonidos que se midieron con los tres y cuya cola no es la misma
/// ante punto que ante coma: en francés la pregunta y el punto y coma apagan
/// la «i» como la coma; en inglés y en español, como el punto.
fn suplente(colas: &[Cola], signo: u8) -> u8 {
    if signo < 2 {
        return signo;
    }
    let de = |c: &Cola, s: u8| colas.iter().find(|x| x.tras.is_none() && x.fon == c.fon && x.largo == c.largo && x.signo == s).map(|x| x.ms);
    let (mut punto, mut coma) = (0, 0);
    for c in colas.iter().filter(|c| c.tras.is_none() && c.signo == signo) {
        if let (Some(p), Some(k)) = (de(c, 0), de(c, 1)) {
            if (p - k).abs() > 10.0 {
                match (c.ms - p).abs() < (c.ms - k).abs() {
                    true => punto += 1,
                    false => coma += 1,
                }
            }
        }
    }
    match punto.cmp(&coma) {
        std::cmp::Ordering::Greater => 0,
        std::cmp::Ordering::Less => 1,
        std::cmp::Ordering::Equal => SUPLENTE.get(signo as usize).copied().unwrap_or(0),
    }
}

/// Lo que dura la cola tras ese sonido ante ese signo, en ms a velocidad
/// normal y sin los 3 del cierre. Si no se midió con ese signo vale la del
/// signo al que se parece, punto o coma; si tampoco, la del punto si es una
/// consonante, y si no la mediana de los sonidos de su clase; un sonido largo
/// toma antes la de los largos de su clase si es la misma ante todos los
/// signos. `previo` es el sonido anterior: la medida que se ciñe a él pasa por
/// delante de la general.
pub fn buscar(colas: &[Cola], fon: Fon, largo: bool, signo: u8, previo: Option<Fon>, clase: impl Fn(Fon) -> Clase) -> Option<f32> {
    let suplente = suplente(colas, signo);
    let tras = previo.map(|f| f as u8);
    let con = |s: u8, t: Option<u8>| colas.iter().find(|c| c.fon == fon as u8 && c.largo == largo && c.signo == s && c.tras == t).map(|c| c.ms);
    let suya = |s: u8| tras.and_then(|t| con(s, Some(t))).or_else(|| con(s, None));
    let de_su_clase = |s: u8, con_largo: bool| {
        let igual = clase(fon);
        let mut v: Vec<f32> = colas
            .iter()
            .filter(|c| c.tras.is_none() && c.signo == s && (!con_largo || c.largo == largo) && Fon::de_numero(c.fon).is_some_and(|f| clase(f) == igual))
            .map(|c| c.ms)
            .collect();
        v.sort_by(f32::total_cmp);
        (v.len() >= MINIMO).then(|| v[v.len() / 2])
    };
    // La «n» o las vocales largas del finés: sin medida ante coma, pero con
    // la misma ante todos los demás signos.
    let en_los_demas = || {
        let v: Vec<f32> = colas.iter().filter(|c| c.tras.is_none() && c.fon == fon as u8 && c.largo == largo).map(|c| c.ms).collect();
        let (min, max) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
        (v.len() >= 2 && max - min <= 3.0).then(|| v[0])
    };
    // Las vocales largas del finés se apagan todas en 76 ms ante cualquier
    // signo: también la «oo» de «Joo, kiitos», que no se midió.
    let en_su_clase = || {
        let igual = clase(fon);
        let v: Vec<f32> = colas.iter().filter(|c| c.tras.is_none() && c.largo == largo && Fon::de_numero(c.fon).is_some_and(|f| clase(f) == igual)).map(|c| c.ms).collect();
        let (min, max) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
        (largo && v.len() >= MINIMO && max - min <= 3.0).then(|| v[0])
    };
    // La cola de una consonante no depende del signo (de 536 medidas, una
    // sola se aparta más de 6 ms de la del punto): la «p» final del francés,
    // medida solo ante punto, vale ante una coma lo mismo, y no lo que las
    // otras oclusivas.
    let ante_punto = || (clase(fon) != Clase::Vocal).then(|| suya(0)).flatten();
    let ms = suya(signo)
        .or_else(|| (suplente != signo).then(|| suya(suplente)).flatten())
        .or_else(ante_punto)
        .or_else(|| de_su_clase(signo, true))
        .or_else(en_los_demas)
        .or_else(|| (suplente != signo).then(|| de_su_clase(suplente, true)).flatten())
        .or_else(en_su_clase)
        // La «eu» larga del francés de Canadá, medida solo ante punto: ante
        // una coma vale lo que las demás vocales, largas o no.
        .or_else(|| de_su_clase(signo, false))
        .or_else(|| (suplente != signo).then(|| de_su_clase(suplente, false)).flatten())?;
    Some((ms - 3.0).max(0.0))
}

/// La cola de una vocal nasal, si el idioma la tiene medida aparte: en
/// francés tarda 20 ms más en callar que una oral («Non.», «Très bien,»), y en
/// portugués 40 menos («Sim.», «Também,»).
pub fn nasal(colas: &[Cola], signo: u8) -> Option<f32> {
    let con = |s: u8| colas.iter().find(|c| c.fon == NASAL && c.signo == s).map(|c| c.ms);
    let ms = con(signo).or_else(|| con(suplente(colas, signo))).or_else(|| con(0))?;
    Some((ms - 3.0).max(0.0))
}

/// La cola ante una cláusula que empieza por una palabra átona, si el idioma
/// la tiene medida aparte: en el inglés británico la «p», la «t» y la «k» se
/// apagan entonces antes («Stop, and go» frente a «Stop, John»).
pub fn ante_atona(colas: &[Cola], fon: Fon, largo: bool, signo: u8) -> Option<f32> {
    let c = colas.iter().find(|c| c.tras == Some(ATONA) && c.fon == fon as u8 && c.largo == largo && c.signo == signo)?;
    Some((c.ms - 3.0).max(0.0))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::fonemas::datos;

    #[test]
    fn la_tabla_entera_se_lee() {
        let lineas = include_str!("../datos/colas.txt").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).count();
        let leidas: usize = tabla().iter().map(|(_, v)| v.len()).sum();
        assert_eq!(lineas, leidas);
        for (idioma, v) in tabla() {
            for c in v {
                assert!(c.fon == NASAL || Fon::de_numero(c.fon).is_some(), "{idioma}: fonema {} desconocido", c.fon);
                assert!((0.0..400.0).contains(&c.ms), "{idioma}: {} ms", c.ms);
                assert!((c.signo as usize) < SUPLENTE.len(), "{idioma}: signo {}", c.signo);
            }
        }
    }

    /// «Non.», «Très bien,»: la vocal nasal del francés tarda 20 ms más en
    /// callar que una oral; la del portugués («Sim.»), 40 menos.
    #[test]
    fn las_vocales_nasales_tienen_su_cola() {
        for idioma in ["fr-FR", "fr-CA"] {
            for signo in 0..7 {
                let ms = nasal(de(idioma), signo).unwrap();
                assert!((79.0..=83.0).contains(&ms), "{idioma} {signo}: {ms}");
            }
        }
        // En portugués se midió ante punto, coma y pregunta: los demás signos
        // toman la del que se les parece.
        for signo in 0..7 {
            let ms = nasal(de("pt-BR"), signo).unwrap();
            assert!((17.0..=21.0).contains(&ms), "pt-BR {signo}: {ms}");
        }
        assert_eq!(nasal(de("es-ES"), 0), None);
    }

    /// Ante una coma la «p», la «t» y la «k» del inglés británico se apagan
    /// antes si sigue una palabra átona: «Stop, and go.».
    #[test]
    fn las_oclusivas_britanicas_ante_coma() {
        let clase = |f: Fon| datos(f).clase;
        for f in [Fon::P, Fon::T, Fon::K] {
            assert_eq!(ante_atona(de("en-GB"), f, false, 1), Some(30.0));
            assert_eq!(ante_atona(de("en-GB"), f, false, 5), Some(30.0));
            // Ante punto y coma o dos puntos no cambia, ni en otro inglés.
            assert_eq!(ante_atona(de("en-GB"), f, false, 6), None);
            assert_eq!(ante_atona(de("en-US"), f, false, 1), None);
            assert!(buscar(de("en-GB"), f, false, 1, None, clase).unwrap() >= 50.0);
        }
    }

    /// «Joo, kiitos», «Syy, seuraus»: en finés una vocal larga se apaga en
    /// 76 ms ante cualquier signo, también las que no se midieron ante coma.
    #[test]
    fn las_vocales_largas_del_fines_ante_coma() {
        let clase = |f: Fon| datos(f).clase;
        for f in [Fon::O, Fon::U, Fon::I, Fon::Y, Fon::A, Fon::E] {
            for signo in [1, 5] {
                let ms = buscar(de("fi-FI"), f, true, signo, None, clase).unwrap();
                assert!((70.0..=74.0).contains(&ms), "{} {signo}: {ms}", f.afi());
            }
            // La corta sigue con la suya.
            assert!(buscar(de("fi-FI"), f, false, 1, None, clase).unwrap() < 40.0);
        }
    }

    #[test]
    fn sin_medida_ante_un_signo_vale_la_que_no_cambia_con_los_demas() {
        let t = leer("xx\t3\t0\t0\t26\to\nxx\t3\t0\t2\t27\to\nxx\t2\t0\t0\t153\ti\nxx\t2\t0\t2\t62\ti\n");
        let colas = &t[0].1;
        let clase = |f: Fon| datos(f).clase;
        // La «o» dura lo mismo ante punto y en pregunta: también ante coma.
        assert_eq!(buscar(colas, Fon::O, false, 1, None, clase), Some(23.0));
        assert_eq!(buscar(colas, Fon::O, false, 5, None, clase), Some(23.0));
        // La «i» cambia con el signo: ante coma no se sabe.
        assert_eq!(buscar(colas, Fon::de_numero(2).unwrap(), false, 1, None, clase), None);
    }

    #[test]
    fn la_medida_que_se_ciñe_al_sonido_anterior_pasa_por_delante() {
        let t = leer("xx\t27\t0\t0\t133\td\nxx\t27\t0\t0\t43\td\t52\tl\nxx\t27\t0\t1\t132\td\n");
        let colas = &t[0].1;
        let clase = |f: Fon| datos(f).clase;
        let (d, l, n) = (Fon::de_numero(27).unwrap(), Fon::de_numero(52).unwrap(), Fon::de_numero(49).unwrap());
        assert_eq!(buscar(colas, d, false, 0, Some(l), clase), Some(40.0));
        assert_eq!(buscar(colas, d, false, 0, Some(n), clase), Some(130.0));
        assert_eq!(buscar(colas, d, false, 0, None, clase), Some(130.0));
        // Ante coma no hay medida tras «l»: vale la general de la coma.
        assert_eq!(buscar(colas, d, false, 1, Some(l), clase), Some(129.0));
        // En inglés, «field», «old» o «called» ante cualquier signo.
        for idioma in ["en-US", "en-GB"] {
            for signo in 0..7 {
                assert_eq!(buscar(de(idioma), d, false, signo, Some(l), clase), Some(40.0), "{idioma} {signo}");
                assert!(buscar(de(idioma), d, false, signo, Some(n), clase).unwrap() > 120.0, "{idioma} {signo}");
            }
        }
    }

    #[test]
    fn la_coma_y_los_suspensivos_que_cierran_el_texto() {
        // Dentro del texto tienen su cola; al final, la de una pregunta.
        assert_eq!(signo(Tonema::Coma, false, false), Some(1));
        assert_eq!(signo(Tonema::Suspensivos, false, false), Some(5));
        assert_eq!(signo(Tonema::Coma, false, true), Some(2));
        assert_eq!(signo(Tonema::Suspensivos, false, true), Some(2));
        // A los demás signos no les cambia nada ser los últimos.
        assert_eq!(signo(Tonema::Punto, false, true), Some(0));
        assert_eq!(signo(Tonema::DosPuntos, true, true), Some(6));
        assert_eq!(signo(Tonema::DosPuntos, false, true), Some(4));
        assert_eq!(signo(Tonema::Continua, false, true), None);
    }

    #[test]
    fn sin_medida_vale_la_del_suplente_o_la_de_su_clase() {
        let t = leer("xx\t0\t0\t0\t63\ta\nxx\t1\t0\t0\t65\te\nxx\t2\t0\t0\t153\ti\nxx\t2\t0\t2\t62\ti\n");
        let colas = &t[0].1;
        let clase = |f: Fon| datos(f).clase;
        let (a, i) = (Fon::de_numero(0).unwrap(), Fon::de_numero(2).unwrap());
        assert_eq!(buscar(colas, i, false, 0, None, clase), Some(150.0));
        // La «i» de la pregunta tiene su medida; la «a» toma la del punto.
        assert_eq!(buscar(colas, i, false, 2, None, clase), Some(59.0));
        assert_eq!(buscar(colas, a, false, 2, None, clase), Some(60.0));
        assert_eq!(buscar(colas, a, false, 3, None, clase), Some(60.0));
        // La «o» no está: la mediana de las vocales.
        assert_eq!(buscar(colas, Fon::O, false, 0, None, clase), Some(62.0));
        // Ante coma no hay ninguna, ni la coma tiene otro signo al que acudir.
        assert_eq!(buscar(colas, Fon::O, false, 1, None, clase), None);
        assert_eq!(buscar(colas, Fon::O, false, 5, None, clase), None);
        // Sin medidas ante coma que digan otra cosa, tras dos puntos y tras
        // punto y coma vale lo del punto; tras los suspensivos, lo de la coma.
        assert_eq!(buscar(colas, i, false, 4, None, clase), Some(150.0));
        assert_eq!(buscar(colas, i, false, 6, None, clase), Some(150.0));
        assert_eq!(buscar(colas, i, false, 5, None, clase), None);
        assert_eq!(de("no-hay"), &[]);
    }

    #[test]
    fn el_signo_sin_medida_sigue_al_que_se_parece_en_su_idioma() {
        let clase = |f: Fon| datos(f).clase;
        let u = Fon::de_numero(4).unwrap();
        // Como en francés: la «i» del punto y coma se apaga como la de la coma.
        let t = leer("xx\t2\t0\t0\t153\ti\nxx\t2\t0\t1\t62\ti\nxx\t2\t0\t4\t152\ti\nxx\t2\t0\t6\t62\ti\nxx\t4\t0\t0\t151\tu\nxx\t4\t0\t1\t61\tu\n");
        assert_eq!(buscar(&t[0].1, u, false, 6, None, clase), Some(58.0));
        assert_eq!(buscar(&t[0].1, u, false, 4, None, clase), Some(148.0));
        // Como en inglés: la del punto y coma, como la del punto.
        let t = leer("xx\t2\t0\t0\t63\ti\nxx\t2\t0\t1\t32\ti\nxx\t2\t0\t6\t62\ti\nxx\t4\t0\t0\t64\tu\nxx\t4\t0\t1\t33\tu\n");
        assert_eq!(buscar(&t[0].1, u, false, 6, None, clase), Some(61.0));
        assert_eq!(buscar(&t[0].1, u, false, 5, None, clase), Some(30.0));
    }

    #[test]
    fn la_i_final_del_frances_se_apaga_segun_el_signo() {
        let clase = |f: Fon| datos(f).clase;
        for idioma in ["fr-FR", "fr-CA"] {
            let colas = de(idioma);
            let cola = |f: Fon, signo: u8| buscar(colas, f, false, signo, None, clase).unwrap_or_else(|| panic!("{idioma}: sin cola"));
            for f in [Fon::I, Fon::Y, Fon::U] {
                // Ante punto y ante dos puntos, larga; ante coma, en la pregunta y tras punto y coma, corta.
                assert!(cola(f, 0) > 140.0 && cola(f, 4) > 140.0, "{idioma} {f:?}: {} y {}", cola(f, 0), cola(f, 4));
                assert!(cola(f, 1) < 70.0 && cola(f, 2) < 70.0 && cola(f, 6) < 70.0, "{idioma} {f:?}: {} {} {}", cola(f, 1), cola(f, 2), cola(f, 6));
            }
        }
        // En inglés y en español el punto y coma apaga la vocal como el punto.
        for idioma in ["en-US", "es-ES"] {
            let colas = de(idioma);
            let (punto, coma, pyc) = (buscar(colas, Fon::I, false, 0, None, clase).unwrap(), buscar(colas, Fon::I, false, 1, None, clase).unwrap(), buscar(colas, Fon::I, false, 6, None, clase).unwrap());
            assert!(punto > coma + 20.0 && (pyc - punto).abs() < 6.0, "{idioma}: {punto} {coma} {pyc}");
        }
    }

    #[test]
    fn cada_signo_tiene_su_numero() {
        assert_eq!(signo(Tonema::Punto, false, false), Some(0));
        assert_eq!(signo(Tonema::InterrogacionParcial, false, false), signo(Tonema::Interrogacion, false, false));
        assert_ne!(signo(Tonema::DosPuntos, true, false), signo(Tonema::DosPuntos, false, false));
        assert_eq!(signo(Tonema::Continua, false, false), None);
    }
}
