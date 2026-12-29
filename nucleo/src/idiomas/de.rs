//! Alemán (de-DE).
//!
//! La ortografía alemana es regular, pero lo largo de las vocales, el acento y
//! el ensordecimiento final dependen de cómo está formada la palabra (prefijos,
//! raíces y compuestos). La lectura la aprende el módulo `lectura` de una lista
//! de palabras leídas; aquí está lo que depende de la frase (nombres y verbos
//! que se escriben igual, verbos auxiliares del final) y los números, las
//! fechas y las letras.

use super::{emojis_de, Idioma, Palabras, TablaEmojis};
use crate::acustica::Rasgos;
use crate::fonemas::{Clase, DatosFon, Fon, Seg};
use crate::fuerza::{self, Fuerza};
use crate::lectura::{self, Lectura};
use crate::plantillas::Juego;
use crate::tonos::{Clases, Tonos};

/// Plantillas acústicas (véase `plantillas`).
static PLANTILLAS: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_de_DE.bin"));
/// Melodía aprendida y clases de palabras (véase `tonos`).
static TONOS: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_de_DE.bin"));
static CLASES: Clases = Clases::nuevas(include_str!("../../datos/acentos_de_DE.txt"), Some(0));

pub struct Aleman {
    codigo: &'static str,
    nombre: [&'static str; 2],
}

pub static DE_DE: Aleman = Aleman { codigo: "de-DE", nombre: ["Alemán", "German"] };

static PALABRAS: Palabras = Palabras {
    menos: "minus",
    decimal_dicho: "Komma",
    decimal: ',',
    miles: '.',
    punto: "Punkt",
    barra: "Schrägstrich",
    dos_puntos: "Doppelpunkt",
    guion: "Bindestrich",
    por_ciento: "Prozent",
    mayuscula: "groß",
    espacio: "Leerzeichen",
    tabulador: "Tabulator",
    nueva_linea: "neue Zeile",
    simbolo: "Symbol",
    veces: "mal",
    muestra: "Hallo, ich bin Tiresias, eine Stimme für Bildschirmleser. Wie gut verstehst du mich?",
};

// ---------------------------------------------------------------------------
// Letras
// ---------------------------------------------------------------------------

fn es_vocal(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'é' | 'i' | 'o' | 'u' | 'ä' | 'ö' | 'ü' | 'y')
}

/// Deja solo letras alemanas en minúscula y la «é» de los préstamos («Café»).
fn limpiar(palabra: &str) -> Vec<char> {
    let mut w: Vec<char> = Vec::with_capacity(palabra.len());
    for c0 in palabra.chars() {
        for c in c0.to_lowercase() {
            match c {
                'a'..='z' | 'ä' | 'ö' | 'ü' | 'ß' | 'é' | '·' => w.push(c),
                'á' | 'à' | 'â' | 'ã' | 'å' => w.push('a'),
                'è' | 'ê' | 'ë' => w.push('e'),
                'í' | 'ì' | 'î' | 'ï' => w.push('i'),
                'ó' | 'ò' | 'ô' | 'õ' => w.push('o'),
                'ú' | 'ù' | 'û' => w.push('u'),
                'ø' | 'œ' => w.push('ö'),
                'æ' => w.push('ä'),
                'ç' => w.push('ß'),
                'ñ' => {
                    w.push('n');
                    w.push('j');
                }
                'š' | 'ž' => {
                    w.push('s');
                    w.push('c');
                    w.push('h');
                }
                'č' => {
                    w.push('t');
                    w.push('s');
                    w.push('c');
                    w.push('h');
                }
                'ł' => w.push('l'),
                'ý' | 'ÿ' => w.push('y'),
                _ => {}
            }
        }
    }
    w
}

// ---------------------------------------------------------------------------
// Afinación acústica del alemán
// ---------------------------------------------------------------------------

/// Pone los datos de una vocal: formantes (los mismos en tónica y átona),
/// amplitud y duraciones inherente y mínima.
fn vocal_de(d: &mut DatosFon, f: [f32; 3], av: f32, dur: f32, min: f32) {
    d.f = f;
    d.fa = f;
    d.ff = [0.0; 3];
    d.av = av;
    d.dur = dur;
    d.min = min;
}

/// Datos acústicos propios del alemán, medidos sobre la voz de referencia
/// (objetivos de formantes, amplitudes y duraciones) y retocados después
/// para acercar la salida a la suya. Las duraciones están pensadas junto con
/// los `Rasgos` de más abajo: una vocal átona dura `min + 0,3·(dur − min)`,
/// una larga tónica `min + 1,7·(dur − min)`, y las finales se alargan según
/// `final_*`. Las consonantes no arrastran el objetivo de la vocal vecina
/// (`coart` = 0): en la referencia la vocal alcanza siempre su timbre.
fn ajuste_de(f: Fon, d: &mut DatosFon) {
    match f {
        // ---------------- Vocales ----------------
        // «a» breve
        Fon::A => vocal_de(d, [790.0, 1210.0, 2500.0], 51.0, 55.0, 34.0),
        // «a» larga
        Fon::Aa => vocal_de(d, [800.0, 1230.0, 2500.0], 51.0, 137.0, 115.0),
        // «e» cerrada («zehn»)
        Fon::E => vocal_de(d, [370.0, 2150.0, 2700.0], 52.0, 87.0, 28.0),
        // «e» abierta breve («Bett»)
        Fon::Ea => vocal_de(d, [550.0, 1750.0, 2600.0], 53.0, 70.0, 20.0),
        // «ä» larga («spät»)
        Fon::Ae => vocal_de(d, [500.0, 2000.0, 2600.0], 52.0, 99.0, 40.0),
        // «i» cerrada («wie»)
        Fon::I => vocal_de(d, [265.0, 2150.0, 2900.0], 54.0, 79.0, 38.0),
        // «i» breve («ich»)
        Fon::Ih => vocal_de(d, [380.0, 2000.0, 2800.0], 54.0, 57.0, 40.0),
        // «o» cerrada («rot»)
        Fon::O => vocal_de(d, [390.0, 740.0, 2400.0], 55.0, 82.0, 43.0),
        // «o» abierta («Gott»)
        Fon::Oa => vocal_de(d, [570.0, 900.0, 2500.0], 54.0, 52.0, 35.0),
        // «u» cerrada («gut»)
        Fon::U => vocal_de(d, [250.0, 750.0, 2400.0], 56.0, 68.0, 22.0),
        // «u» breve («und»)
        Fon::Uh => vocal_de(d, [420.0, 900.0, 2400.0], 54.0, 42.0, 33.0),
        // «ü» larga («müde»)
        Fon::Y => vocal_de(d, [300.0, 1820.0, 2300.0], 58.0, 95.0, 59.0),
        // «ü» breve («Hütte»)
        Fon::Iu => vocal_de(d, [400.0, 1480.0, 2100.0], 58.0, 59.0, 40.0),
        // «ö» larga («böse»)
        Fon::Oe => {
            vocal_de(d, [380.0, 1480.0, 2010.0], 58.0, 98.0, 29.0);
            // La «ö» larga se centraliza a lo largo de la vocal.
            d.ff = [380.0, 1370.0, 2010.0];
        }
        // «ö» breve («können»)
        Fon::Oeo => vocal_de(d, [540.0, 1350.0, 2140.0], 54.0, 57.0, 40.0),
        // «e» átona («bitte»)
        Fon::Schwa => vocal_de(d, [450.0, 1540.0, 2500.0], 53.0, 76.0, 31.0),
        // «-er» («Mutter»)
        Fon::Ah => vocal_de(d, [600.0, 1350.0, 2300.0], 49.0, 89.0, 36.0),
        // «r» vocalizada tras vocal posterior o «a» («Uhr», «Jahr»)
        Fon::Er => vocal_de(d, [560.0, 1100.0, 2200.0], 56.0, 62.0, 52.0),
        // «r» vocalizada tras vocal anterior («wir», «mehr»)
        Fon::En => vocal_de(d, [600.0, 1530.0, 2400.0], 55.0, 62.0, 52.0),

        // ---------------- Semivocales ----------------
        // Segundo elemento de «ei»/«eu» y de «au»: no llega a «i» ni a «u».
        Fon::J => {
            d.f = [420.0, 1900.0, 2450.0];
            d.fa = d.f;
            d.av = 48.0;
            d.dur = 45.0;
            d.min = 20.0;
        }
        Fon::W => {
            d.f = [400.0, 950.0, 2260.0];
            d.fa = d.f;
            d.av = 50.0;
            d.dur = 45.0;
            d.min = 20.0;
        }

        // ---------------- Oclusivas ----------------
        Fon::P => {
            d.f1 = [300.0, 300.0];
            d.f2v = [600.0, 700.0, 1000.0, 1240.0, 1500.0];
            d.f3v = [2500.0; 5];
            d.f4 = 3600.0;
            d.f5 = 4000.0;
            d.ab = 64.0;
            d.tr = 22.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 58.0;
            d.dur = 86.0;
            d.min = 45.0;
        }
        Fon::B => {
            // Cierre casi mudo: barra de voz muy débil.
            d.f1 = [200.0, 200.0];
            d.f2v = [660.0, 820.0, 940.0, 1300.0, 1500.0];
            d.f3v = [2500.0; 5];
            d.f4 = 3600.0;
            d.f5 = 4000.0;
            d.tl = 35.0;
            d.ab = 64.0;
            d.tr = 22.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.av = 20.0;
            d.af = 56.0;
            d.dur = 92.0;
            d.min = 50.0;
        }
        Fon::T => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1360.0, 1590.0, 1600.0, 1620.0, 1720.0];
            d.f3v = [2260.0, 2420.0, 2500.0, 2520.0, 2620.0];
            d.f4 = 3500.0;
            d.f5 = 4200.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 57.0];
            d.tr = 22.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 55.0;
            d.dur = 82.0;
            d.min = 43.0;
        }
        Fon::D => {
            d.f1 = [200.0, 200.0];
            d.f2v = [1300.0, 1300.0, 1600.0, 1650.0, 1700.0];
            d.f3v = [2600.0, 2600.0, 2600.0, 2600.0, 2680.0];
            d.f4 = 4000.0;
            d.f5 = 4300.0;
            d.tl = 35.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 55.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.av = 20.0;
            d.af = 52.0;
            d.dur = 64.0;
            d.min = 40.0;
        }
        Fon::K => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1000.0, 1340.0, 1650.0, 1900.0, 1960.0];
            d.f3v = [2100.0, 2320.0, 2230.0, 2300.0, 2400.0];
            d.g = [0.0, 70.0, 0.0, 0.0, 0.0];
            d.tr = 22.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 64.0;
            d.dur = 95.0;
            d.min = 64.0;
        }
        Fon::G => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1000.0, 1100.0, 1650.0, 1900.0, 2200.0];
            d.f3v = [2000.0, 2000.0, 2000.0, 2300.0, 2460.0];
            d.tl = 35.0;
            d.g = [0.0, 70.0, 0.0, 0.0, 0.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.av = 20.0;
            d.af = 60.0;
            d.dur = 110.0;
            d.min = 60.0;
        }

        // «p» y «t» sin aspirar: como las sordas, pero por la rama de las
        // sonoras (que no aspira) y sin barra de voz.
        Fon::Bv | Fon::Gh => {
            let base = if f == Fon::Bv { Fon::P } else { Fon::T };
            *d = crate::fonemas::datos(base);
            ajuste_de(base, d);
            d.sonora = true;
            d.av = 0.0;
            d.tl = 0.0;
        }

        // ---------------- Fricativas ----------------
        Fon::F => {
            d.f1 = [400.0, 400.0];
            d.f2v = [740.0, 900.0, 950.0, 1300.0, 1400.0];
            d.f3v = [2300.0, 2300.0, 2300.0, 2420.0, 2500.0];
            d.f4 = 3600.0;
            d.f5 = 3900.0;
            d.ab = 60.0;
            d.tr = 22.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 58.0;
            d.dur = 115.0;
            d.min = 75.0;
        }
        Fon::V => {
            d.f1 = [300.0, 300.0];
            d.f2v = [800.0, 800.0, 800.0, 1000.0, 1500.0];
            d.f3v = [2300.0, 2300.0, 2300.0, 2300.0, 2500.0];
            d.f4 = 3600.0;
            d.f5 = 3900.0;
            d.ab = 60.0;
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.av = 39.0;
            d.af = 60.0;
            d.dur = 80.0;
            d.min = 45.0;
        }
        Fon::S => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1500.0; 5];
            d.f3v = [2600.0; 5];
            d.f4 = 3400.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 50.0];
            d.ab = 0.0;
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 67.0;
            d.dur = 125.0;
            d.min = 75.0;
        }
        Fon::Z => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1500.0; 5];
            d.f3v = [2600.0; 5];
            d.f4 = 3700.0;
            d.tl = 35.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.av = 38.0;
            d.af = 69.0;
            d.dur = 93.0;
            d.min = 50.0;
        }
        Fon::Sh => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1400.0, 1400.0, 1740.0, 1740.0, 1740.0];
            d.f3v = [2200.0, 2200.0, 2400.0, 2400.0, 2400.0];
            d.g = [0.0, 56.0, 62.0, 62.0, 0.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 59.0;
            d.dur = 100.0;
            d.min = 60.0;
        }
        Fon::Ch2 => {
            d.f1 = [300.0, 300.0];
            d.f2v = [2150.0, 2150.0, 2140.0, 2200.0, 2200.0];
            d.f3v = [2900.0, 2900.0, 2920.0, 2940.0, 3100.0];
            d.f4 = 3500.0;
            d.g = [0.0, 50.0, 56.0, 0.0, 0.0];
            d.tr = 22.0;
            d.trs = 22.0;
            d.coart = 0.0;
            d.af = 63.0;
            d.dur = 110.0;
            d.min = 64.0;
        }
        Fon::X => {
            d.f1 = [300.0, 300.0];
            d.f2v = [850.0, 950.0, 1160.0, 1200.0, 1200.0];
            d.f3v = [2400.0, 2480.0, 2500.0, 2500.0, 2500.0];
            d.f4 = 3600.0;
            d.g = [0.0, 70.0, 0.0, 55.0, 0.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 56.0;
            d.dur = 110.0;
            d.min = 64.0;
        }
        Fon::H => {
            d.dur = 80.0;
            d.min = 60.0;
        }

        // ---------------- Africadas ----------------
        Fon::Ts => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1550.0; 5];
            d.f3v = [2550.0; 5];
            d.f4 = 3450.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 53.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.af = 66.0;
            d.dur = 175.0;
            d.min = 120.0;
        }

        // ---------------- Nasales ----------------
        Fon::M => {
            d.f1 = [310.0, 280.0];
            d.f2v = [700.0, 800.0, 1000.0, 1300.0, 1300.0];
            d.f3v = [2300.0, 2300.0, 2500.0, 2500.0, 2500.0];
            d.f4 = 3600.0;
            d.f5 = 3900.0;
            d.tr = 25.0;
            d.trs = 19.0;
            d.coart = 0.0;
            d.av = 51.0;
            d.dur = 95.0;
            d.min = 57.0;
        }
        Fon::N => {
            d.f1 = [200.0, 200.0];
            d.f2v = [1410.0, 1410.0, 1700.0, 1700.0, 1680.0];
            d.f3v = [2550.0, 2470.0, 2600.0, 2600.0, 2600.0];
            d.f4 = 3350.0;
            d.f5 = 3800.0;
            d.b = [120.0, 200.0, 80.0, 0.0];
            d.tr = 25.0;
            d.trs = 24.0;
            d.coart = 0.0;
            d.av = 46.0;
            d.dur = 72.0;
            d.min = 20.0;
        }
        Fon::Ng => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1100.0, 860.0, 1500.0, 1900.0, 2000.0];
            d.f3v = [2300.0, 2140.0, 2300.0, 2400.0, 2450.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.0;
            d.av = 47.0;
            d.dur = 100.0;
            d.min = 50.0;
        }

        // ---------------- Líquidas ----------------
        Fon::L => {
            d.f1 = [350.0, 350.0];
            d.f2v = [1450.0, 1450.0, 1510.0, 1560.0, 1550.0];
            d.f3v = [2900.0, 2900.0, 2820.0, 2900.0, 2900.0];
            d.f4 = 3450.0;
            d.tr = 38.0;
            d.trs = 20.0;
            d.coart = 0.0;
            d.av = 46.0;
            d.dur = 85.0;
            d.min = 50.0;
        }
        Fon::Ru => {
            // La «r» uvular de la referencia es casi toda soplo, con muy poca voz.
            // Como líquida conserva el soplo de la vocal y, tras «p», «t», «k», se
            // ensordece con la aspiración, que es lo que se mide.
            d.clase = Clase::Liquida;
            d.f1 = [400.0, 400.0];
            d.f2v = [1250.0, 1000.0, 1380.0, 1320.0, 1320.0];
            d.f3v = [2000.0, 2000.0, 2100.0, 2100.0, 2100.0];
            d.af = 0.0;
            d.g = [0.0; 5];
            d.tr = 40.0;
            d.trs = 15.0;
            d.coart = 0.0;
            d.av = 27.0;
            d.dur = 95.0;
            d.min = 45.0;
        }
        // «r» tras oclusiva sonora: roce sordo en el lugar de la «r».
        Fon::Th => {
            *d = crate::fonemas::datos(Fon::Ru);
            ajuste_de(Fon::Ru, d);
            d.clase = Clase::Fricativa;
            d.sonora = false;
            d.av = 0.0;
            d.af = 48.0;
            d.g = [0.0, 50.0, 0.0, 0.0, 0.0];
            d.ab = 0.0;
            d.dur = 78.0;
        }
        // Africadas y fricativa de los préstamos: sin arrastre sobre la vocal,
        // como el resto de las consonantes alemanas.
        Fon::Ch | Fon::Jh | Fon::Zh => d.coart = 0.0,
        _ => {}
    }
}

thread_local! {
    /// Palabras que faltan por decir de la última hora, más una. Sirve para
    /// no repetir «Uhr» en «10:30 Uhr» («zehn Uhr dreißig», no «… Uhr»).
    static TRAS_HORA: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// Nombres de las letras, con los signos de la lectura aprendida.
const LETRAS: [&str; 26] = [
    "a1", "b e1", "T e1", "d e1", "e1", "E1 f", "g e1", "h a1", "i1", "j O1 t", "k a1", "E1 l", "E1 m", "E1 n", "o1", "p e1",
    "k u1", "E1 r", "E1 s", "t e1", "u1", "f aw1", "v e1", "I1 k s", "Y1 p s i0 l O0 n", "T E1 t",
];

/// Lecturas propias, que mandan sobre lo aprendido.
const PROPIAS: &[(&str, &str)] = &[
    ("ypsilon", "Y1 p s i0 l O0 n"),
    // Con la vocal larga de «Handys», como en la voz de referencia.
    ("handy", "h E:1 n d i0"),
    // «ID», en mayúsculas, a la inglesa (lo pide `texto.rs`); «Id» es la palabra corriente.
    ("aidi", "aj2 d i1"),
    ("aidis", "aj2 d i1 s"),
];

/// Verbos que van al final de la frase tras otro verbo.
const AUXILIARES: &[&str] = &[
    "ist", "sind", "sein", "war", "waren", "wird", "werden", "wurde", "wurden", "worden", "hat", "haben", "hatte", "hatten",
    "kann", "können", "soll", "sollen", "muss", "müssen", "darf", "dürfen", "will", "wollen",
];

fn fonemas_de(palabra: &str, out: &mut Vec<Seg>) {
    let w = limpiar(palabra);
    if w.is_empty() {
        return;
    }
    let pendientes = TRAS_HORA.with(|c| {
        let k = c.get();
        c.set(k.saturating_sub(1));
        k
    });
    if pendientes == 1 && w == ['u', 'h', 'r'] {
        return;
    }
    let Some(l) = lectura::de() else { return };
    // «Braillezeile», «Brailleeingabe»: el apellido entero y detrás la otra palabra.
    // Las reglas no lo ven y partirían «Brail-le-zeile».
    if w.len() > 9 && w.starts_with(&['b', 'r', 'a', 'i', 'l', 'l', 'e']) && w[7..].iter().any(|&c| es_vocal(c)) && !w.contains(&'·') {
        let resto: String = w[7..].iter().collect();
        return fonemas_de(&format!("braille·{resto}"), out);
    }
    if w.contains(&'·') {
        // «Vier·und·dreißig», «zwei·tausend»: acento principal en la primera
        // parte y secundario en la última.
        let partes: Vec<&[char]> = w.split(|&c| c == '·').filter(|p| !p.is_empty()).collect();
        for (k, parte) in partes.iter().enumerate() {
            let antes = out.len();
            l.palabra(&parte.iter().collect::<String>(), PROPIAS, out);
            let acento = if k == 0 { 1 } else { 2 * (k + 1 == partes.len()) as u8 };
            for s in out[antes..].iter_mut().filter(|s| s.acento == 1) {
                s.acento = acento;
            }
            if let Some(s) = out.get_mut(antes) {
                s.ini_palabra = false;
            }
        }
        return;
    }
    if w.len() > 1 && !w.iter().any(|&c| es_vocal(c)) {
        // Sin vocales («pdf», «www»): letra a letra.
        for (k, &c) in w.iter().take(64).enumerate() {
            let antes = out.len();
            if let Some(t) = LETRAS.get((c as usize).wrapping_sub('a' as usize)) {
                l.segmentos(&l.escrito(t), out);
            }
            if let Some(s) = out.get_mut(antes) {
                s.ini_palabra = k > 0;
            }
        }
        return;
    }
    if w.len() == 1 && w[0].is_ascii_lowercase() {
        l.segmentos(&l.escrito(LETRAS[w[0] as usize - 'a' as usize]), out);
        return;
    }
    let limpia: String = w.iter().collect();
    if let Some((a, b)) = con_datei(&limpia) {
        l.palabra(a, PROPIAS, out);
        let medio = out.len();
        l.palabra(b, PROPIAS, out);
        for s in out[medio..].iter_mut() {
            s.ini_palabra = false;
            if s.acento == 1 {
                s.acento = 2;
            }
        }
        return;
    }
    l.palabra(&limpia, PROPIAS, out);
}

/// «Dateiformat», «Bilddateien»: en un lector de pantalla salen a todas horas,
/// y se leen por partes porque hay muchas que no están en ninguna lista.
fn con_datei(w: &str) -> Option<(&str, &str)> {
    let corte = if w.starts_with("datei") {
        5
    } else {
        w.len() - ["datei", "dateien"].iter().find(|f| w.ends_with(*f))?.len()
    };
    let (a, b) = (w.get(..corte)?, w.get(corte..)?);
    (a.chars().count() > 2 && b.chars().count() > 3).then_some((a, b))
}

// ---------------------------------------------------------------------------
// Números, fechas y demás
// ---------------------------------------------------------------------------

/// Lo que puede ir delante de una interrogativa.
/// Palabras pequeñas que dentro de un compuesto con guion van sin acento:
/// «Schritt-für-Schritt-Anleitung», «Kopf-an-Kopf-Rennen», «Ende-zu-Ende».
const EN_COMPUESTO: &[&str] = &[
    "zu", "zur", "zum", "für", "an", "am", "in", "im", "und", "oder", "auf", "von", "vom", "mit", "bei", "nach", "pro", "bis", "um",
];

/// Pares con guion que llevan el acento principal en la segunda parte; de la
/// segunda basta el comienzo («rot-grüne», «rot-grünes»).
const AGUDOS: &[(&str, &str)] =
    &[("baden", "württemberg"), ("schleswig", "holstein"), ("sachsen", "anhalt"), ("mecklenburg", "vorpommern"), ("rot", "grün")];

const ANTE_INTERROGATIVA: &[&str] = &[
    "ab", "aber", "also", "an", "auf", "aus", "bei", "bis", "dann", "durch", "für", "gegen", "in", "mit", "nach",
    "neben", "oder", "ohne", "seit", "um", "und", "unter", "von", "vor", "zu", "zwischen", "über",
];

const INTERROGATIVAS: &[&str] = &[
    "wer", "was", "wann", "wo", "warum", "wie", "welche", "welcher", "welches", "welchen", "welchem", "wohin",
    "woher", "wieso", "weshalb", "wessen", "wem", "wen", "wieviel", "wofür", "womit", "woran", "worauf", "wovon",
    "wozu", "worüber",
];

const UNIDADES: [&str; 20] = [
    "null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn", "elf", "zwölf",
    "dreizehn", "vierzehn", "fünfzehn", "sechzehn", "siebzehn", "achtzehn", "neunzehn",
];
const DECENAS: [&str; 10] =
    ["", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig"];

/// Forma del «uno» al final del número.
#[derive(Clone, Copy, PartialEq)]
enum Uno {
    /// «eins».
    Pleno,
    /// «ein» (ante nombre masculino o neutro, «Uhr», «hundert»).
    Ein,
    /// «eine».
    Eine,
}

/// Números hasta 999: «drei·hundert fünf·und·vierzig». El punto alto une las
/// partes de una misma palabra, que lleva un solo acento principal, el primero.
fn hasta_999(n: u64, uno: Uno, s: &mut Vec<String>) {
    let c = (n / 100) as usize;
    let r = (n % 100) as usize;
    if c > 0 {
        s.push(format!("{}·hundert", if c == 1 { "ein" } else { UNIDADES[c] }));
    }
    match r {
        0 => {}
        1 => s.push(
            match uno {
                Uno::Pleno => "eins",
                Uno::Ein => "ein",
                Uno::Eine => "eine",
            }
            .to_string(),
        ),
        2..=19 => s.push(UNIDADES[r].to_string()),
        _ => s.push(match r % 10 {
            0 => DECENAS[r / 10].to_string(),
            u => format!("{}·und·{}", if u == 1 { "ein" } else { UNIDADES[u] }, DECENAS[r / 10]),
        }),
    }
}

fn hasta_millon(n: u64, uno: Uno, s: &mut Vec<String>) {
    let miles = n / 1000;
    if miles > 0 {
        hasta_999(miles, Uno::Ein, s);
        // «Zwei·tausend», pero «ein·hundert tausend».
        match s.last_mut() {
            Some(u) if miles % 100 > 0 => u.push_str("·tausend"),
            _ => s.push("tausend".to_string()),
        }
    }
    if n % 1000 > 0 {
        hasta_999(n % 1000, uno, s);
    }
}

fn cardinal_de(n: u64, uno: Uno) -> String {
    if n == 0 {
        return "null".to_string();
    }
    let mut s: Vec<String> = Vec::new();
    let mut resto = n;
    for (valor, sing, plur) in [
        (1_000_000_000_000_000_000u64, "Trillion", "Trillionen"),
        (1_000_000_000_000_000, "Billiarde", "Billiarden"),
        (1_000_000_000_000, "Billion", "Billionen"),
        (1_000_000_000, "Milliarde", "Milliarden"),
        (1_000_000, "Million", "Millionen"),
    ] {
        let k = resto / valor;
        resto %= valor;
        if k == 0 {
            continue;
        }
        if k == 1 {
            s.push("eine".to_string());
            s.push(sing.to_string());
        } else {
            hasta_millon(k, Uno::Ein, &mut s);
            s.push(plur.to_string());
        }
    }
    if resto > 0 {
        hasta_millon(resto, uno, &mut s);
    }
    s.join(" ")
}

/// Ordinal con la terminación pedida («e», «er», «en»).
pub(crate) fn ordinal_de(n: u64, term: &str) -> Option<String> {
    if n == 0 || n > 999_999_999 {
        return None;
    }
    let r = n % 100;
    let mut s = String::new();
    if n - r > 0 {
        s.push_str(&cardinal_de(n - r, Uno::Ein));
    }
    let base: String = if r == 0 {
        // hundertste, tausendste, millionste.
        let ult = s.rsplit(' ').next().unwrap_or("").to_string();
        let corte = s.len() - ult.len();
        s.truncate(corte);
        let ult = match ult.as_str() {
            "Millionen" | "Million" => "million".to_string(),
            "Milliarden" | "Milliarde" => "milliard".to_string(),
            x => x.to_string(),
        };
        format!("{ult}st")
    } else {
        if !s.is_empty() {
            s.push(' ');
        }
        match r {
            1 => "erst".to_string(),
            3 => "dritt".to_string(),
            7 => "siebt".to_string(),
            8 => "acht".to_string(),
            2..=19 => format!("{}t", UNIDADES[r as usize]),
            _ => {
                let mut partes: Vec<String> = Vec::new();
                hasta_999(r, Uno::Ein, &mut partes);
                format!("{}st", partes.join(" "))
            }
        }
    };
    s.push_str(&base);
    s.push_str(term);
    Some(s)
}

const MESES: [&str; 12] = [
    "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November",
    "Dezember",
];

/// Año: «neunzehn·hundert vier·und·achtzig», «zwei·tausend sechs·und·zwanzig».
fn anio_de(a: u32, uno: Uno) -> String {
    if !(1100..2000).contains(&a) {
        return cardinal_de(a as u64, uno);
    }
    let mut s = vec![format!("{}·hundert", UNIDADES[(a / 100) as usize])];
    hasta_999((a % 100) as u64, uno, &mut s);
    s.join(" ")
}

fn letra_de(c: char) -> Option<String> {
    let simple = match c {
        'a'..='x' | 'z' => return Some(c.to_string()),
        'y' => "Ypsilon",
        'ä' => "a Umlaut",
        'ö' => "o Umlaut",
        'ü' => "u Umlaut",
        'ß' => "Eszett",
        'æ' => "a e",
        'œ' => "o e",
        'ø' => "o mit Schrägstrich",
        'å' => "a mit Ring",
        'ñ' => "n mit Tilde",
        'ç' => "c mit Cedille",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = letra_de(base)?;
    let m = match marca {
        1 => "mit Akut",
        2 => "mit Gravis",
        3 => "mit Zirkumflex",
        4 => "mit Trema",
        5 => "mit Tilde",
        6 => "mit Cedille",
        7 => "mit Ring",
        8 => "mit Hatschek",
        _ => crate::tipografia::nombre_marca("de", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

impl Idioma for Aleman {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    fn preguntas_suben(&self) -> bool {
        true
    }
    fn lectura_aprendida(&self) -> Option<&'static Lectura> {
        lectura::de()
    }
    fn fuerza(&self) -> Option<&'static Fuerza> {
        fuerza::de()
    }
    fn clases(&self) -> Option<&'static Clases> {
        Some(&CLASES)
    }

    fn rasgos(&self) -> Rasgos {
        Rasgos {
            aspirar: true,
            paso_ms: 1.0,
            ajuste: Some(ajuste_de),
            // Aspiración larga ante tónica y breve ante átona.
            vot: [50.0, 28.0],
            // La tónica final se alarga sobre todo en sílaba abierta («See», «wo»).
            final_tonica: [2.2, 1.6, 1.5],
            // «-e» y «-er» finales duran el doble que dentro de la palabra.
            final_atona: 1.1,
            // Las átonas no se reducen tanto como en español: su duración la
            // fijan sobre todo los datos de cada vocal.
            proporcion: [1.0, 0.8, 0.3],
            // Consonantes finales muy largas («ich», «Haus», «gehen»).
            final_consonante: 1.875,
            // «p», «t», «k» finales se sueltan con un soplo de unos 60 ms.
            soplo_final: 60.0,
            // Segundo elemento de «ei», «au», «eu»: casi todo él es transición.
            deslizada_final: 3.0,
            // Melodía y ritmo ajustados con medidas propias.
            tonos: Some(&TONOS),
            plantillas: Some(&PLANTILLAS),
            colas: crate::colas::de("de-DE"),
            ..Rasgos::default()
        }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        emojis_de()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        fonemas_de(palabra, out)
    }

    fn fonemas_en(&self, palabra: &str, previa: &str, mayuscula: bool, out: &mut Vec<Seg>) {
        // «der Weg» y «weg», «die Sucht» y «er sucht»; «Davon weiß…» y «… nichts davon».
        if let Some((tipo, s)) = lectura::de().and_then(|l| l.otra(palabra)) {
            let toca = match tipo {
                1 => mayuscula && (!previa.is_empty() || palabra == "weg"),
                _ => !previa.is_empty(),
            };
            if let (true, Some(l)) = (toca, lectura::de()) {
                l.segmentos(s, out);
                return;
            }
        }
        self.fonemas(palabra, out)
    }

    fn enlace(&self, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        let Some(l) = lectura::de() else { return inicio };
        let a = lectura::principio(segs, inicio);
        // «Kein Dokument»: abre la frase con su acento.
        let ini = if a == 0 && matches!(anterior, "kein" | "keine") { inicio } else { l.debilitar(anterior, segs, a, inicio) };
        // El verbo auxiliar que cierra la frase se dice sin acento: «… bewegt wird».
        if AUXILIARES.contains(&actual) && !l.es_atona(anterior) {
            let monosilabo = segs[ini..].iter().filter(|s| s.fon.es_nucleo()).count() == 1;
            for s in segs[ini..].iter_mut() {
                s.contenido = false;
                if monosilabo && s.acento == 1 {
                    s.acento = 0;
                }
            }
        }
        ini
    }

    fn une_los_compuestos(&self) -> bool {
        true
    }

    fn une_las_jorobas(&self) -> bool {
        true
    }

    fn atona_en_compuesto(&self, parte: &str) -> bool {
        EN_COMPUESTO.contains(&parte)
    }

    fn compuesto_agudo(&self, primera: &str, segunda: &str) -> bool {
        AGUDOS.iter().any(|&(a, b)| a == primera && segunda.starts_with(b))
    }

    fn atona(&self, _palabra: &str) -> bool {
        // Las palabras se debilitan al recibir otra detrás (`enlace`).
        false
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        INTERROGATIVAS.contains(&palabra)
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    fn cardinal(&self, n: u64, femenino: bool) -> String {
        cardinal_de(n, if femenino { Uno::Eine } else { Uno::Pleno })
    }

    fn cardinal_ante(&self, n: u64, femenino: bool) -> String {
        cardinal_de(n, if femenino { Uno::Eine } else { Uno::Ein })
    }

    /// «1995» es «neunzehnhundertfünfundneunzig»; «1.995», «eintausendneunhundert…».
    fn cardinal_junto(&self, n: u64, ante: Option<bool>) -> Option<String> {
        let uno = match ante {
            None => Uno::Pleno,
            Some(false) => Uno::Ein,
            Some(true) => Uno::Eine,
        };
        (1100..2000).contains(&n).then(|| anio_de(n as u32, uno))
    }

    fn genero_tras_numero(&self, palabra: &str) -> Option<bool> {
        crate::genero::aleman(palabra)
    }

    /// «Die 80er Jahre», «die 1990er», «eine 100er-Packung».
    fn con_sufijo(&self, cifras: &[char], resto: &[char], _antes: &[char]) -> Option<(String, usize)> {
        let largo = match resto {
            ['e', 'r', 'n', ..] => 3,
            ['e', 'r', ..] => 2,
            _ => return None,
        };
        if resto.get(largo).is_some_and(|c| c.is_alphanumeric()) || cifras.is_empty() || cifras.len() > 4 {
            return None;
        }
        let n: u32 = cifras.iter().collect::<String>().parse().ok()?;
        let fin = if largo == 3 { "ern" } else { "er" };
        let mut s = if cifras.len() == 4 { anio_de(n, Uno::Pleno) } else { cardinal_de(n as u64, Uno::Pleno) };
        if s.ends_with("eins") {
            s.pop();
        }
        s.push_str(fin);
        Some((s, largo))
    }

    /// «Mit einem Klick», «nach einer Stunde».
    fn cardinal_con(&self, n: u64, femenino: bool, _nombre: &str, previa: &str) -> String {
        let dativo = matches!(previa, "mit" | "nach" | "von" | "bei" | "aus" | "seit" | "zu" | "ab" | "in" | "vor" | "unter" | "binnen" | "außer");
        match (n, dativo, femenino) {
            (1, true, true) => "einer".to_string(),
            (1, true, false) => "einem".to_string(),
            _ => self.cardinal_ante(n, femenino),
        }
    }

    /// «Einhalb», «dreiviertel», «zweieinhalb».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        if a == 0 || a >= b {
            return None;
        }
        let parte = match (a, b) {
            (1, 2) => "halb",
            (_, 3) => "drittel",
            (_, 4) => "viertel",
            (_, 8) => "achtel",
            _ => return None,
        };
        let numero = |n: u64| if n == 1 { "ein" } else { UNIDADES[n as usize] };
        Some(match entero {
            Some(e) if b == 2 && e < 20 => format!("{}·ein·halb", if e == 1 { "ein" } else { UNIDADES[e as usize] }),
            Some(e) => format!("{} {}·{parte}", cardinal_de(e, Uno::Pleno), numero(a)),
            None => format!("{}·{parte}", numero(a)),
        })
    }

    fn sigla(&self, palabra: &[char]) -> bool {
        if crate::texto::sigla_generica(palabra) {
            return true;
        }
        let s: String = palabra.iter().collect::<String>().to_lowercase();
        matches!(
            s.as_str(),
            "eu" | "usa" | "uk" | "un" | "ag" | "it" | "ki" | "ai" | "id" | "ip" | "os" | "ui" | "ec" | "eg" | "ice"
                | "ic" | "adac" | "api" | "ceo" | "aok" | "op" | "uv" | "iq" | "em" | "hiv" | "ebv" | "iso"
                | "ohg" | "ev" | "ekg" | "udssr" | "ddr" | "brd" | "afd" | "cdu" | "csu" | "spd" | "fdp"
        )
    }

    fn ordinal(&self, n: u64, _femenino: bool) -> Option<String> {
        ordinal_de(n, "e")
    }

    /// Sufijos explícitos («5te», «20ste»). Del punto ordinal («1. Januar») se
    /// ocupa `romanos::con_punto`, que mira las palabras vecinas.
    fn sufijo_ordinal(&self, resto: &[char]) -> Option<(usize, bool)> {
        match resto {
            ['s', 't', 'e', ..] => Some((3, false)),
            ['t', 'e', ..] => Some((2, false)),
            _ => None,
        }
    }

    fn letra(&self, c: char) -> Option<String> {
        letra_de(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "Punkt",
            ',' => "Komma",
            ';' => "Semikolon",
            ':' => "Doppelpunkt",
            '-' => "Bindestrich",
            '_' => "Unterstrich",
            '/' => "Schrägstrich",
            '\\' => "umgekehrter Schrägstrich",
            '|' => "senkrechter Strich",
            '(' => "Klammer auf",
            ')' => "Klammer zu",
            '[' => "eckige Klammer auf",
            ']' => "eckige Klammer zu",
            '{' => "geschweifte Klammer auf",
            '}' => "geschweifte Klammer zu",
            '<' => "kleiner als",
            '>' => "größer als",
            '=' => "gleich",
            '+' => "plus",
            '*' => "Stern",
            '#' => "Raute",
            '%' => "Prozent",
            '‰' => "Promille",
            '$' => "Dollar",
            '€' => "Euro",
            '£' => "Pfund",
            '¥' => "Yen",
            '¢' => "Cent",
            '&' => "und Zeichen",
            '@' => "At Zeichen",
            '!' => "Ausrufezeichen",
            '¡' => "umgekehrtes Ausrufezeichen",
            '?' => "Fragezeichen",
            '¿' => "umgekehrtes Fragezeichen",
            '"' => "Anführungszeichen",
            '\'' => "Apostroph",
            '`' => "Gravis",
            '´' => "Akut",
            '^' => "Zirkumflex",
            '~' => "Tilde",
            '¨' => "Trema",
            '°' => "Grad",
            'º' => "männliches Ordnungszeichen",
            'ª' => "weibliches Ordnungszeichen",
            '×' => "mal",
            '÷' => "geteilt durch",
            '±' => "plus minus",
            '−' => "minus",
            '½' => "ein halb",
            '¼' => "ein Viertel",
            '¾' => "drei Viertel",
            '²' => "hoch zwei",
            '³' => "hoch drei",
            '¹' => "hoch eins",
            '…' => "Auslassungspunkte",
            '—' => "Gedankenstrich",
            '–' => "Halbgeviertstrich",
            '•' => "Aufzählungspunkt",
            '·' => "Mittelpunkt",
            '§' => "Paragraph",
            '¶' => "Absatzzeichen",
            '©' => "Copyright",
            '®' => "eingetragene Marke",
            '™' => "Markenzeichen",
            'µ' => "Mikro",
            '«' => "Anführungszeichen auf",
            '»' => "Anführungszeichen zu",
            '“' | '„' => "Anführungszeichen auf",
            '”' => "Anführungszeichen zu",
            '‘' | '‚' => "einfaches Anführungszeichen auf",
            '’' => "einfaches Anführungszeichen zu",
            '←' => "Pfeil nach links",
            '→' => "Pfeil nach rechts",
            '↑' => "Pfeil nach oben",
            '↓' => "Pfeil nach unten",
            '↔' => "Pfeil nach links und rechts",
            '⇒' => "daraus folgt",
            '✓' | '✔' => "Häkchen",
            '✗' | '✘' => "Kreuzchen",
            '≠' => "ungleich",
            '≤' => "kleiner oder gleich",
            '≥' => "größer oder gleich",
            '≈' => "ungefähr gleich",
            '∞' => "unendlich",
            '√' => "Wurzel",
            'π' => "Pi",
            '¬' => "Negation",
            '¦' => "unterbrochener Strich",
            '†' => "Kreuz",
            '‡' => "Doppelkreuz",
            '★' => "schwarzer Stern",
            '☆' => "weißer Stern",
            '■' => "schwarzes Quadrat",
            '□' => "weißes Quadrat",
            '●' => "schwarzer Kreis",
            '○' => "weißer Kreis",
            '▲' => "schwarzes Dreieck",
            '▼' => "schwarzes Dreieck nach unten",
            '♪' => "Note",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "dr" => "Doktor",
            "prof" => "Professor",
            "hr" => "Herr",
            "fr" => "Frau",
            "nr" => "Nummer",
            "str" => "Straße",
            "usw" => "und so weiter",
            "usf" => "und so fort",
            "zb" => "zum Beispiel",
            "bspw" => "beispielsweise",
            "bzw" => "beziehungsweise",
            "ca" => "circa",
            "etc" => "et cetera",
            "tel" => "Telefon",
            "inkl" => "inklusive",
            "exkl" => "exklusive",
            "ggf" => "gegebenenfalls",
            "evtl" => "eventuell",
            "vgl" => "vergleiche",
            "dh" => "das heißt",
            "max" => "maximal",
            "mind" => "mindestens",
            "abb" => "Abbildung",
            "kap" => "Kapitel",
            "bd" => "Band",
            "hrsg" => "Herausgeber",
            "jh" => "Jahrhundert",
            "mio" => "Millionen",
            "mrd" => "Milliarden",
            "tsd" => "Tausend",
            "geb" => "geboren",
            "gest" => "gestorben",
            "sog" => "sogenannt",
            "zzgl" => "zuzüglich",
            "einschl" => "einschließlich",
            "allg" => "allgemein",
            "dipl" => "Diplom",
            "ing" => "Ingenieur",
            "gegr" => "gegründet",
            "urspr" => "ursprünglich",
            "wg" => "wegen",
            "vs" => "versus",
            "tägl" => "täglich",
            "stk" | "stck" => "Stück",
            "std" => "Stunden",
            "sek" => "Sekunden",
            "feb" => "Februar",
            "apr" => "April",
            "aug" => "August",
            "sept" | "sep" => "September",
            "okt" => "Oktober",
            "nov" => "November",
            "dez" => "Dezember",
            "abs" => "Absatz",
            "art" => "Artikel",
            "bes" => "besonders",
            "betr" => "betrifft",
            "bzgl" => "bezüglich",
            "ehem" => "ehemalig",
            "entspr" => "entsprechend",
            "erg" => "ergänzend",
            "gem" => "gemäß",
            "ges" => "gesetzlich",
            "nachm" => "nachmittags",
            "vorm" => "vormittags",
            "od" => "oder",
            "rd" => "rund",
            "tlw" => "teilweise",
            "ugs" => "umgangssprachlich",
            "verh" => "verheiratet",
            "zz" => "zurzeit",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let mut s = ordinal_de(dia as u64, "er")?;
        s.push(' ');
        s.push_str(MESES[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push(' ');
            s.push_str(&anio_de(a, Uno::Pleno));
        }
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        let mut t = cardinal_de(h as u64, Uno::Ein);
        t.push_str(" Uhr");
        if m > 0 {
            t.push(' ');
            t.push_str(&cardinal_de(m as u64, Uno::Pleno));
        }
        if let Some(sg) = s {
            t.push_str(" und ");
            t.push_str(&cardinal_de(sg as u64, Uno::Eine));
            t.push_str(if sg == 1 { " Sekunde" } else { " Sekunden" });
        }
        let palabras = t.split(' ').count().min(200) as u8;
        TRAS_HORA.with(|c| c.set(palabras + 1));
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (nombre, cent, cents) = match simbolo {
            '€' => ("Euro", "Cent", "Cent"),
            '$' => ("Dollar", "Cent", "Cent"),
            '£' => ("Pfund", "Penny", "Pence"),
            '¥' => ("Yen", "", ""),
            _ => return None,
        };
        Some(match centimos.filter(|&c| c > 0 && !cent.is_empty()) {
            Some(c) if entero == 0 => format!("{} {}", cardinal_de(c as u64, Uno::Ein), if c == 1 { cent } else { cents }),
            // «Fünf Euro neunundneunzig».
            Some(c) => format!("{} {nombre} {}", cardinal_de(entero, Uno::Ein), cardinal_de(c as u64, Uno::Pleno)),
            None => format!("{} {nombre}", cardinal_de(entero, Uno::Ein)),
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::super::comprobar;
    use super::*;

    #[test]
    fn vocales_largas_y_cortas() {
        comprobar(&DE_DE, &[
            ("tag", "tˈɑk"),
            ("bett", "bˈɛt"),
            ("sohn", "zˈon"),
            ("liebe", "lˈibə"),
            ("straße", "ʃtʁˈɑsə"),
            ("müssen", "mˈɨsən"),
            ("schön", "ʃˈøn"),
            ("können", "kˈœnən"),
            ("buch", "bˈux"),
            ("bücher", "bˈyçʌ"),
            ("küche", "kˈɨçə"),
            ("café", "kafˈe"),
        ]);
    }

    #[test]
    fn consonantes() {
        comprobar(&DE_DE, &[
            ("ich", "ɪç"),
            ("nacht", "nˈaxt"),
            ("schule", "ʃˈulə"),
            ("sprache", "ʃpʁˈɑxə"),
            ("stein", "ʃtˈaˌjn"),
            ("zeit", "tsˈaˌjt"),
            ("pferd", "pfˈeʁt"),
            ("quelle", "kvˈɛlə"),
            ("vater", "fˈɑtʌ"),
            ("wasser", "vˈasʌ"),
            ("könig", "kˈønɪç"),
            ("hund", "hˈʊnt"),
            ("nation", "natsjˈon"),
            ("deutsch", "dˈɔˌjtʃ"),
            ("häuser", "hˈɔˌjzʌ"),
        ]);
    }

    #[test]
    fn prefijos_y_compuestos() {
        comprobar(&DE_DE, &[
            ("verstehen", "fɛʁʃtˈeən"),
            ("bekommen", "bəkˈɔmən"),
            ("ankommen", "ˈankˌɔmən"),
            ("abendessen", "ˈɑbəntˌɛsən"),
            ("möglich", "mˈøklɪç"),
            ("zeitung", "tsˈaˌjtʊŋ"),
            ("haustür", "hˈaˌwstˌyʁ"),
            ("bildschirm", "bˈɪltʃˌɪʁm"),
            ("schaltfläche", "ʃˈaltflˌɛçə"),
            ("probieren", "pʁobˈiʁən"),
            ("universität", "ˌunivɛʁzitˈæt"),
            ("musik", "muzˈik"),
            ("überschrift", "ˈybʌʃʁˌɪft"),
            ("untertitel", "ˈʊntʌtˌitəl"),
        ]);
    }

    #[test]
    fn letras() {
        comprobar(&DE_DE, &[("b", "bˈe"), ("y", "ˈɨpsilɔn"), ("ypsilon", "ˈɨpsilɔn")]);
        assert_eq!(DE_DE.letra('ä').as_deref(), Some("a Umlaut"));
        assert_eq!(DE_DE.letra('ß').as_deref(), Some("Eszett"));
        assert_eq!(DE_DE.letra('é').as_deref(), Some("e mit Akut"));
    }

    #[test]
    fn numeros() {
        assert_eq!(DE_DE.cardinal(0, false), "null");
        assert_eq!(DE_DE.cardinal(1, false), "eins");
        assert_eq!(DE_DE.cardinal_ante(1, false), "ein");
        assert_eq!(DE_DE.cardinal_ante(1, true), "eine");
        assert_eq!(DE_DE.cardinal(21, false), "ein·und·zwanzig");
        assert_eq!(DE_DE.cardinal(345, false), "drei·hundert fünf·und·vierzig");
        assert_eq!(DE_DE.cardinal(101, false), "ein·hundert eins");
        assert_eq!(DE_DE.cardinal(1000, false), "ein·tausend");
        assert_eq!(DE_DE.cardinal(2026, false), "zwei·tausend sechs·und·zwanzig");
        assert_eq!(DE_DE.cardinal(1_000_000, false), "eine Million");
        assert_eq!(DE_DE.cardinal(2_500_000, false), "zwei Millionen fünf·hundert tausend");
        assert_eq!(DE_DE.cardinal(1_000_000_000, false), "eine Milliarde");
        assert_eq!(DE_DE.cardinal(3_000_000_000_000, false), "drei Billionen");
        assert_eq!(DE_DE.cardinal(1_000_000_000_000_000_000, false), "eine Trillion");
        assert!(!DE_DE.cardinal(u64::MAX, false).is_empty());
    }

    #[test]
    fn ordinales_fechas_horas_monedas() {
        assert_eq!(DE_DE.ordinal(1, false).as_deref(), Some("erste"));
        assert_eq!(DE_DE.ordinal(3, false).as_deref(), Some("dritte"));
        assert_eq!(DE_DE.ordinal(7, false).as_deref(), Some("siebte"));
        assert_eq!(DE_DE.ordinal(8, false).as_deref(), Some("achte"));
        assert_eq!(DE_DE.ordinal(12, false).as_deref(), Some("zwölfte"));
        assert_eq!(DE_DE.ordinal(20, false).as_deref(), Some("zwanzigste"));
        assert_eq!(DE_DE.ordinal(21, false).as_deref(), Some("ein·und·zwanzigste"));
        assert_eq!(DE_DE.ordinal(100, false).as_deref(), Some("ein·hundertste"));
        assert_eq!(DE_DE.ordinal(101, false).as_deref(), Some("ein·hundert erste"));
        assert_eq!(DE_DE.ordinal(0, false), None);
        assert_eq!(
            DE_DE.fecha(12, 11, Some(2026)).as_deref(),
            Some("zwölfter November zwei·tausend sechs·und·zwanzig")
        );
        assert_eq!(DE_DE.fecha(3, 10, Some(1990)).as_deref(), Some("dritter Oktober neunzehn·hundert neunzig"));
        assert_eq!(DE_DE.fecha(32, 1, None), None);
        assert_eq!(DE_DE.hora(10, 30, None), "zehn Uhr dreißig");
        assert_eq!(DE_DE.hora(1, 0, None), "ein Uhr");
        // «10:30 Uhr»: la palabra «Uhr» que sigue a la hora no se repite.
        let mut segs = Vec::new();
        for p in DE_DE.hora(10, 30, None).to_lowercase().split(' ') {
            DE_DE.fonemas(p, &mut segs);
        }
        let antes = segs.len();
        DE_DE.fonemas("uhr", &mut segs);
        assert_eq!(segs.len(), antes);
        DE_DE.fonemas("uhr", &mut segs);
        assert!(segs.len() > antes);
        assert_eq!(DE_DE.moneda('€', 12, Some(50)).as_deref(), Some("zwölf Euro fünfzig"));
        assert_eq!(DE_DE.moneda('€', 1, Some(0)).as_deref(), Some("ein Euro"));
        assert_eq!(DE_DE.moneda('$', 0, Some(99)).as_deref(), Some("neun·und·neunzig Cent"));
        assert_eq!(DE_DE.moneda('£', 3, None).as_deref(), Some("drei Pfund"));
        assert_eq!(DE_DE.moneda('¥', 500, None).as_deref(), Some("fünf·hundert Yen"));
        assert_eq!(DE_DE.moneda('₿', 1, None), None);
        assert_eq!(crate::unidades::nombre("de-DE", "km", true), Some(("Kilometer", false)));
        assert_eq!(crate::unidades::nombre("de-DE", "h", false), Some(("Stunde", true)));
        assert_eq!(DE_DE.sufijo_ordinal(&['t', 'e']), Some((2, false)));
        assert_eq!(DE_DE.sufijo_ordinal(&['.', ' ']), None);
    }

    #[test]
    fn listas_y_rasgos() {
        assert!(DE_DE.interrogativa("warum") && !DE_DE.interrogativa("der"));
        assert!(DE_DE.rasgos().aspirar);
        assert_eq!(DE_DE.codigo(), "de-DE");
        assert_eq!(DE_DE.abreviatura("usw"), Some("und so weiter"));
        assert_eq!(DE_DE.simbolo('@'), Some("At Zeichen"));
    }

    #[test]
    fn todo_lo_que_se_dice_tiene_fonemas() {
        // Nombres de símbolos, unidades y números: ninguna palabra queda muda.
        let mut textos: Vec<String> = Vec::new();
        for c in "\u{21}\u{22}#$%&'()*+,-./:;<=>?@[\\]^_`{|}~€£¥§°±×÷…—–•©®™µ«»←→↑↓≠≤≥≈∞√π".chars() {
            if let Some(n) = DE_DE.simbolo(c) {
                textos.push(n.to_string());
            }
        }
        for n in [0u64, 1, 7, 11, 16, 17, 21, 30, 66, 100, 1984, 2026, 1_000_000, 123_456_789_012] {
            textos.push(DE_DE.cardinal(n, false));
        }
        for t in &textos {
            for p in t.split(' ') {
                let mut segs = Vec::new();
                DE_DE.fonemas(&p.to_lowercase(), &mut segs);
                assert!(segs.iter().any(|s| s.fon.es_vocal()), "sin fonemas: {p}");
                assert!(segs.iter().filter(|s| s.acento == 1).count() <= 1, "acento de {p}");
            }
        }
    }

    #[test]
    fn entradas_raras_no_fallan() {
        let largas = "a".repeat(5000);
        let cons = "xq".repeat(3000);
        let mezcla = "straßenbahnhaltestellenverzeichnis".repeat(40);
        for p in [
            "", "'", "-", "''", "ß", "ßßß", "y", "yy", "q", "qu", "ie", "ien", "tion", "chs", "sch", "ng", "é", "ñ",
            "日本", "aé", "e'e", "h", "hh", "ah", "ig", "ung", "be", "ge", "bege", "unun", "erer", "ierier", "eur",
            "eum", "ti", "tia", "ii", "iii", "uuu", "äöü", "x", "xx", "c", "cc", "cch", "st", "sp", "tsch", "dsch",
            "ph", "th", "rh", "pf", "ck", "tz", "dt", "nk", "age", "ik", "or", "isch", largas.as_str(), cons.as_str(),
            mezcla.as_str(),
        ] {
            let mut segs = Vec::new();
            DE_DE.fonemas(p, &mut segs);
            assert!(segs.iter().filter(|s| s.acento == 1).count() <= 64);
        }
        // Todas las combinaciones de tres letras de un alfabeto reducido.
        let letras: Vec<char> = "aeiuäyhsctgnrßqx".chars().collect();
        for &a in &letras {
            for &b in &letras {
                for &c in &letras {
                    for cola in ["", "e", "en", "ung", "isch", "ieren"] {
                        let p: String = [a, b, c].iter().collect::<String>() + cola;
                        let mut segs = Vec::new();
                        DE_DE.fonemas(&p, &mut segs);
                    }
                }
            }
        }
    }
}
