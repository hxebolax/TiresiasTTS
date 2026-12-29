//! Portugués: de Brasil (pt-BR) y de Portugal (pt-PT).
//!
//! La lectura de Brasil la aprende el módulo `lectura` de una lista de palabras
//! leídas. La de Portugal se obtiene con reglas propias, escritas a partir de
//! la ortografía y la fonética del portugués:
//!
//! 1. Las letras se convierten en unidades (consonantes ya resueltas y
//!    vocales pendientes de timbre), con las vocales nasales, los dígrafos
//!    (lh, nh, ch, qu, gu, rr, ss) y los valores de la «x».
//! 2. Se deciden los diptongos (vocal + i/u átonas) y los hiatos.
//! 3. Se coloca el acento según las normas ortográficas: tilde, til o
//!    terminación de la palabra.
//! 4. Se da el timbre a cada vocal: abiertas y cerradas en sílaba tónica
//!    (tilde, heurísticas por terminación) y reducción de las átonas.
//!
//! Un diccionario de excepciones, escrito a mano, reescribe las palabras
//! que las reglas no resuelven con una ortografía «explícita» que el propio
//! conversor entiende: «é/ó» abiertas tónicas, «ê/ô» cerradas tónicas,
//! «à/è/ò» abiertas átonas.
//!
//! Decisiones tomadas en Portugal con la prueba de inteligibilidad
//! (reconocedor de voz):
//!
//! - Las vocales nasales acaban en un breve apoyo nasal, hecho donde la
//!   consonante que sigue: «campo» con eme, «mundo» con ene, «branco» con la
//!   nasal de la ca; sin él el reconocedor las oye orales.
//! - «b», «d» y «g» cierran del todo también entre vocales, como en Lisboa y
//!   el sur. Dichas flojas, como en el norte, se entienden bastante peor.
//! - «ei» y «-em» se dicen [ej] y [ẽj̃] (no los lisboetas [ɐj], [ɐ̃j̃]) y la erre
//!   fuerte es la vibrante alveolar (véase `ERRE_FUERTE`).
//!
//! Cada palabra se enlaza con la anterior de la misma cláusula (`unir`): la
//! «s» final se sonoriza ante vocal o consonante sonora («os amigos»
//! [uz ɐmiguʃ]) y la «e» de los clíticos portugueses se hace semiconsonante
//! ante vocal («que horas»).

use super::{Idioma, Palabras, TablaEmojis};
use crate::acustica::Rasgos;
use crate::fonemas::{DatosFon, Fon, Seg};
use crate::fuerza::{self, Fuerza};
use crate::lectura::{self, Lectura, Papel};
use crate::plantillas::Juego;
use crate::timbre::{self, Timbre};
use crate::tonos::{Clases, Tonos};

/// Plantillas acústicas del portugués de Brasil (véase `plantillas`).
static PLANTILLAS_BR: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_pt_BR.bin"));
/// Las de Portugal, compuestas con sonidos de Brasil y de otras lenguas
/// (`pruebas/referencia/donar_plantillas.py`).
static PLANTILLAS_PT: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_pt_PT.bin"));
/// Melodía aprendida y clases de palabras (véase `tonos`).
static TONOS_BR: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_pt_BR.bin"));
static CLASES_BR: Clases = Clases::nuevas(include_str!("../../datos/acentos_pt_BR.txt"), None);

// ---------------------------------------------------------------------------
// Acústica propia del portugués
// ---------------------------------------------------------------------------

// Lugares de articulación: F2 y F3 de la consonante según la vocal vecina.
// Los cinco nudos son los de `por_vocal` (F2 de 700, 900, 1375, 1750 y
// 2050 Hz). Parten de los objetivos medidos en la voz de referencia junto a
// u, o, a, e, i y están retocados para que la desviación con palabras y
// frases reales sea mínima.
const LAB2: [f32; 5] = [810.0, 775.0, 1095.0, 1340.0, 1400.0];
const LAB3: [f32; 5] = [2300.0, 2300.0, 2475.0, 2240.0, 2400.0];
const NAM2: [f32; 5] = [750.0, 835.0, 945.0, 1400.0, 1400.0];
const NAM3: [f32; 5] = [2120.0, 2520.0, 2330.0, 2320.0, 2400.0];
const DEN2: [f32; 5] = [1260.0, 1175.0, 1555.0, 1580.0, 1680.0];
const SIB2: [f32; 5] = [1320.0, 1175.0, 1675.0, 1580.0, 1680.0];
const DEN3: [f32; 5] = [1810.0, 2325.0, 2620.0, 2540.0, 2640.0];
const SIB3: [f32; 5] = [2290.0, 2485.0, 2620.0, 2600.0, 2600.0];
const VEL2: [f32; 5] = [720.0, 1150.0, 1625.0, 1650.0, 2050.0];
const VEL3: [f32; 5] = [1920.0, 2050.0, 2220.0, 2440.0, 2600.0];
const PAL2: [f32; 5] = [1175.0, 1225.0, 1460.0, 1700.0, 1800.0];
const PAL3: [f32; 5] = [2200.0, 2250.0, 2590.0, 2700.0, 2800.0];
const LY2: [f32; 5] = [1800.0, 1900.0, 1900.0, 2300.0, 2300.0];
const LY3: [f32; 5] = [2500.0, 2500.0, 2635.0, 2700.0, 2700.0];
const NY2: [f32; 5] = [2050.0, 2050.0, 2050.0, 2300.0, 2300.0];
const ELE2: [f32; 5] = [1175.0, 1175.0, 1210.0, 1430.0, 1500.0];
const ELE3: [f32; 5] = [2450.0, 2415.0, 3130.0, 3020.0, 3000.0];
const ROT2: [f32; 5] = [1100.0, 1150.0, 1500.0, 1560.0, 1720.0];
const ROT3: [f32; 5] = [2300.0, 2300.0, 2220.0, 2350.0, 2270.0];
const NY3: [f32; 5] = [2850.0, 2850.0, 2850.0, 2850.0, 2850.0];

/// Lo que comparten las dos variantes: timbre de las vocales plenas, lugares
/// de articulación y fuentes de las consonantes, medidos sobre la voz de
/// referencia (que es brasileña).
fn ajuste_comun(f: Fon, d: &mut DatosFon) {
    match f {
        // Vocales plenas.
        Fon::A => {
            d.f = [650.0, 1250.0, 2350.0];
            d.fa = [650.0, 1250.0, 2340.0];
            d.av = 54.5;
        }
        Fon::E => {
            d.f = [350.0, 1900.0, 2600.0];
            d.fa = [350.0, 1820.0, 2540.0];
            d.av = 56.5;
        }
        Fon::Ea => {
            // La «é» se abre a lo largo de la vocal.
            d.f = [500.0, 1700.0, 2550.0];
            d.fa = [520.0, 1680.0, 2500.0];
            d.ff = [570.0, 1600.0, 2350.0];
            d.av = 54.5;
        }
        Fon::I => {
            d.f = [270.0, 2190.0, 2800.0];
            d.fa = [270.0, 2190.0, 2800.0];
            d.av = 57.0;
        }
        Fon::O => {
            d.f = [425.0, 850.0, 2550.0];
            d.fa = [425.0, 830.0, 2550.0];
            d.av = 56.5;
        }
        Fon::Oa => {
            d.f = [550.0, 1000.0, 2400.0];
            d.fa = [550.0, 1000.0, 2400.0];
            d.av = 54.5;
        }
        Fon::U => {
            d.f = [250.0, 800.0, 2300.0];
            d.fa = [250.0, 800.0, 2300.0];
            d.av = 56.5;
        }
        // Semivocales.
        Fon::J => {
            d.f = [280.0, 2120.0, 2650.0];
            d.fa = d.f;
            d.av = 55.0;
        }
        Fon::W => {
            d.f = [270.0, 800.0, 2300.0];
            d.fa = d.f;
            d.av = 55.0;
        }
        // Oclusivas.
        Fon::P => {
            d.f1 = [225.0, 275.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.af = 56.0;
            d.ab = 50.0;
        }
        Fon::B => {
            d.f1 = [200.0, 200.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.av = 35.0;
            d.tl = 35.0;
            d.af = 39.0;
            d.ab = 50.0;
            d.tr = 24.0;
        }
        Fon::T => {
            d.f1 = [300.0, 300.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 4200.0;
            d.af = 50.0;
            d.g = [0.0, 0.0, 0.0, 55.0, 0.0];
            d.coart = 0.0;
            d.tr = 6.0;
            d.trs = 38.0;
        }
        Fon::D => {
            d.f1 = [200.0, 200.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 4200.0;
            d.av = 35.0;
            d.tl = 35.0;
            d.af = 32.0;
            d.g = [0.0, 0.0, 0.0, 60.0, 0.0];
            d.coart = 0.10;
            d.trs = 38.0;
        }
        Fon::K => {
            d.f1 = [375.0, 325.0];
            d.f2v = VEL2;
            d.f3v = VEL3;
            d.f4 = 4000.0;
            d.af = 62.0;
            d.g = [0.0, 68.0, 0.0, 0.0, 0.0];
            d.coart = 0.0;
            d.tr = 6.0;
        }
        Fon::G => {
            d.f1 = [275.0, 275.0];
            d.f2v = VEL2;
            d.f3v = VEL3;
            d.f4 = 4000.0;
            d.av = 40.0;
            d.tl = 35.0;
            d.af = 37.0;
            d.g = [0.0, 70.0, 0.0, 0.0, 0.0];
            d.coart = 0.0;
        }
        // Fricativas.
        Fon::F => {
            d.f1 = [300.0, 300.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.af = 60.0;
            d.ab = 60.0;
            d.coart = 0.30;
        }
        Fon::V => {
            d.f1 = [250.0, 250.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.av = 44.0;
            d.af = 55.0;
            d.ab = 60.0;
            d.coart = 0.0;
        }
        Fon::S => {
            d.f1 = [300.0, 300.0];
            d.f2v = SIB2;
            d.f3v = SIB3;
            d.f4 = 4200.0;
            d.f5 = 4500.0;
            d.af = 64.0;
            d.g = [0.0, 10.0, 20.0, 55.0, 50.0];
            d.ab = 0.0;
            d.coart = 0.10;
            d.tr = 24.0;
            d.trs = 38.0;
        }
        Fon::Z => {
            d.f1 = [250.0, 250.0];
            d.f2v = SIB2;
            d.f3v = SIB3;
            d.f4 = 4200.0;
            d.f5 = 4500.0;
            d.av = 44.0;
            d.af = 57.0;
            d.g = [0.0, 10.0, 15.0, 55.0, 40.0];
            d.ab = 0.0;
            d.coart = 0.10;
        }
        Fon::Sh => {
            d.f1 = [300.0, 300.0];
            d.f2v = PAL2;
            d.f3v = PAL3;
            d.af = 62.0;
            d.g = [0.0, 0.0, 62.0, 59.0, 0.0];
        }
        Fon::Zh => {
            d.f1 = [270.0, 270.0];
            d.f2v = PAL2;
            d.f3v = PAL3;
            d.av = 44.5;
            d.af = 62.0;
            d.g = [0.0, 0.0, 65.0, 60.0, 0.0];
        }
        Fon::Ch => {
            d.f1 = [300.0, 300.0];
            d.f2v = PAL2;
            d.f3v = PAL3;
            d.af = 62.0;
            d.g = [0.0, 0.0, 62.0, 59.0, 0.0];
            d.tr = 6.0;
        }
        Fon::Jh => {
            d.f1 = [200.0, 250.0];
            d.f2v = PAL2;
            d.f3v = PAL3;
            d.av = 35.5;
            d.af = 52.0;
            d.g = [0.0, 0.0, 65.0, 60.0, 0.0];
        }
        // Nasales y líquidas.
        Fon::M => {
            d.f1 = [245.0, 245.0];
            d.f2v = NAM2;
            d.f3v = NAM3;
            d.av = 49.0;
            d.coart = 0.20;
            d.tr = 31.0;
        }
        Fon::N => {
            d.f1 = [300.0, 300.0];
            d.f2v = SIB2;
            d.f3v = SIB3;
            d.f4 = 3800.0;
            d.av = 48.5;
            d.tr = 43.0;
            d.coart = 0.20;
        }
        Fon::Ny => {
            d.f1 = [295.0, 295.0];
            d.f2v = NY2;
            d.f3v = NY3;
            d.b = [72.0, 0.0, 199.0, 0.0];
            d.av = 48.0;
            d.tl = 15.0;
            d.fnz = 350.0;
            d.tr = 45.0;
            d.trs = 70.0;
            d.coart = 0.30;
        }
        Fon::Ng => {
            d.f1 = [300.0, 300.0];
            d.av = 50.0;
            d.fnz = 350.0;
        }
        Fon::L => {
            d.f1 = [300.0, 270.0];
            d.f2v = ELE2;
            d.f3v = ELE3;
            d.f4 = 3500.0;
            d.b = [80.0, 150.0, 100.0, 0.0];
            d.av = 50.0;
            d.tr = 45.0;
            d.trs = 30.0;
            d.coart = 0.40;
        }
        Fon::Ly => {
            d.f1 = [300.0, 200.0];
            d.f2v = LY2;
            d.f3v = LY3;
            d.b = [80.0, 150.0, 100.0, 0.0];
            d.av = 43.0;
            d.tr = 45.0;
            d.trs = 70.0;
        }
        Fon::R => {
            d.f2v = ROT2;
            d.f3v = ROT3;
            d.coart = 0.75;
            d.tr = 40.0;
        }
        _ => {}
    }
}

/// Portugués de Brasil: además de lo común, las vocales reducidas y nasales
/// y las duraciones (ritmo silábico, oclusivas sordas largas).
fn ajuste_br(f: Fon, d: &mut DatosFon) {
    ajuste_comun(f, d);
    match f {
        Fon::A => {
            d.dur = 140.0;
            d.min = 35.0;
        }
        Fon::Ah => {
            // «ã» nasal (el motor le sube 40 Hz el F1) y «a» final átona.
            d.f = [525.0, 1335.0, 2380.0];
            d.fa = [550.0, 1320.0, 2300.0];
            d.av = 54.0;
            d.dur = 140.0;
            d.min = 35.0;
        }
        Fon::E | Fon::Ea | Fon::O | Fon::Oa => {
            d.dur = 135.0;
            d.min = 35.0;
        }
        Fon::I | Fon::U => {
            d.dur = 130.0;
            d.min = 30.0;
        }
        Fon::J | Fon::W => {
            d.dur = 50.0;
            d.min = 28.0;
        }
        Fon::P | Fon::T => {
            d.dur = 136.0;
            d.min = 20.0;
        }
        Fon::K => {
            d.dur = 146.0;
            d.min = 20.0;
        }
        Fon::B => {
            d.dur = 75.0;
            d.min = 40.0;
        }
        Fon::D => {
            d.dur = 80.0;
            d.min = 40.0;
        }
        Fon::G => {
            d.dur = 85.0;
            d.min = 40.0;
        }
        Fon::F => {
            d.dur = 110.0;
            d.min = 50.0;
        }
        Fon::V => {
            d.dur = 100.0;
            d.min = 50.0;
        }
        Fon::S | Fon::Sh => {
            d.dur = 140.0;
            d.min = 20.0;
        }
        Fon::Z => {
            d.dur = 105.0;
            d.min = 50.0;
        }
        Fon::Zh => {
            d.dur = 115.0;
            d.min = 50.0;
        }
        Fon::Ch | Fon::Jh => {
            d.dur = 146.0;
            d.min = 70.0;
        }
        Fon::M => {
            d.dur = 75.0;
            d.min = 30.0;
        }
        Fon::N => {
            d.dur = 70.0;
            d.min = 30.0;
        }
        Fon::Ng => {
            // Solo aparece como apoyo breve de una vocal nasal. En la
            // referencia la vocal nasal final se va cerrando («bom» acaba
            // en F2 745 y F3 2800, «sim» en 2500 y 2900): el apoyo lleva
            // esos objetivos y arrastra del todo a la vocal hacia ellos.
            d.f2v = [850.0, 745.0, 1330.0, 2100.0, 2500.0];
            d.f3v = [2700.0, 2800.0, 2400.0, 2650.0, 2900.0];
            d.coart = 1.0;
            d.dur = 44.0;
            d.min = 25.0;
        }
        Fon::Ny => {
            d.dur = 135.0;
            d.min = 60.0;
        }
        Fon::L => {
            d.dur = 75.0;
            d.min = 35.0;
        }
        Fon::Ly => {
            d.dur = 120.0;
            d.min = 55.0;
        }
        Fon::R => {
            d.dur = 55.0;
            d.min = 30.0;
        }
        Fon::H => {
            d.dur = 70.0;
            d.min = 40.0;
        }
        _ => {}
    }
}

/// Portugués europeo: solo lo común (no hay referencia de esta variante).
fn ajuste_pt(f: Fon, d: &mut DatosFon) {
    ajuste_comun(f, d);
}


pub struct Portugues {
    codigo: &'static str,
    nombre: [&'static str; 2],
    emojis: fn() -> &'static TablaEmojis,
    /// Variante brasileña (si no, europea).
    br: bool,
}

pub static PT_BR: Portugues = Portugues {
    codigo: "pt-BR",
    nombre: ["Portugués (Brasil)", "Portuguese (Brazil)"],
    emojis: super::emojis_pt,
    br: true,
};

pub static PT_PT: Portugues = Portugues {
    codigo: "pt-PT",
    nombre: ["Portugués (Portugal)", "Portuguese (Portugal)"],
    emojis: super::emojis_pt_pt,
    br: false,
};

static PALABRAS_BR: Palabras = Palabras {
    menos: "menos",
    decimal_dicho: "vírgula",
    decimal: ',',
    miles: '.',
    punto: "ponto",
    barra: "barra",
    dos_puntos: "dois pontos",
    guion: "hífen",
    por_ciento: "por cento",
    mayuscula: "maiúscula",
    espacio: "espaço",
    tabulador: "tabulação",
    nueva_linea: "nova linha",
    simbolo: "símbolo",
    veces: "vezes",
    muestra: "Olá, eu sou a Tiresias, uma voz pensada para leitores de tela. Você está me ouvindo bem?",
};

static PALABRAS_PT: Palabras = Palabras {
    menos: "menos",
    decimal_dicho: "vírgula",
    decimal: ',',
    miles: '.',
    punto: "ponto",
    barra: "barra",
    dos_puntos: "dois pontos",
    guion: "hífen",
    por_ciento: "por cento",
    mayuscula: "maiúscula",
    espacio: "espaço",
    tabulador: "tabulação",
    nueva_linea: "nova linha",
    simbolo: "símbolo",
    veces: "vezes",
    muestra: "Olá, eu sou a Tiresias, uma voz pensada para leitores de ecrã. Consegue ouvir-me bem?",
};

// ---------------------------------------------------------------------------
// Letras
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
enum Marca {
    No,
    /// á é í ó ú: tónica (y abierta en a, e, o).
    Aguda,
    /// â ê ô: tónica y cerrada.
    Circ,
    /// à è ò: abierta sin acento.
    Grave,
    /// ã õ: nasal; tónica si no hay otra tilde.
    Til,
}

/// Letra vocal → (vocal base, marca).
fn vocal_base(c: char) -> Option<(char, Marca)> {
    Some(match c {
        'a' | 'ä' => ('a', Marca::No),
        'á' => ('a', Marca::Aguda),
        'â' => ('a', Marca::Circ),
        'à' => ('a', Marca::Grave),
        'ã' => ('a', Marca::Til),
        'e' | 'ë' => ('e', Marca::No),
        'é' => ('e', Marca::Aguda),
        'ê' => ('e', Marca::Circ),
        'è' => ('e', Marca::Grave),
        'i' | 'ì' | 'î' | 'ï' => ('i', Marca::No),
        'í' => ('i', Marca::Aguda),
        'o' | 'ö' => ('o', Marca::No),
        'ó' => ('o', Marca::Aguda),
        'ô' => ('o', Marca::Circ),
        'ò' => ('o', Marca::Grave),
        'õ' => ('o', Marca::Til),
        'u' | 'ù' | 'û' => ('u', Marca::No),
        'ú' => ('u', Marca::Aguda),
        _ => return None,
    })
}

fn es_vocal_letra(c: char) -> bool {
    vocal_base(c).is_some() || c == 'ü'
}

fn es_e_i(c: Option<char>) -> bool {
    matches!(c, Some('e' | 'é' | 'ê' | 'è' | 'i' | 'í' | 'y'))
}

/// Consonantes sonoras: sonorizan la «s» o la «z» que las precede.
fn letra_sonora(c: char) -> bool {
    matches!(c, 'b' | 'd' | 'g' | 'v' | 'z' | 'j' | 'l' | 'm' | 'n' | 'r')
}

/// Erre fuerte (inicial, «rr», tras n/l/s). La variante más extendida hoy es la uvular
/// (`Fon::Ru`), pero con la acústica actual de ese fonema el reconocedor de
/// voz la pierde casi siempre al principio de palabra («rato» → «ato»,
/// «Rio» → «meio»). Se usa por eso la vibrante alveolar múltiple, que es la
/// variante tradicional y sigue viva en buena parte del país. Cuando
/// `Fon::Ru` gane cuerpo bastará con cambiar esta constante.
const ERRE_FUERTE: Fon = Fon::Rr;

// Tipos de unidad.
const CONS: u8 = 0;
const VOC: u8 = 1;
const DESL: u8 = 2;

/// Vocal que no se pronuncia («série» → «séri»).
const MUDA: u8 = 3;

/// Unidad intermedia del conversor.
#[derive(Clone, Copy)]
struct Uni {
    fon: Fon,
    tipo: u8,
    /// Vocales: letra base. Consonantes: letra de origen (para las codas).
    letra: char,
    marca: Marca,
    nasal: bool,
    /// Posición de la letra en la palabra.
    pos: usize,
}

// ---------------------------------------------------------------------------
// La «x» y la «u» de «qu/gu»
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
enum Equis {
    Sh,
    S,
    Z,
    Ks,
    /// Ante consonante: como una «s» en coda.
    Coda,
}

/// Raíces con «x» irregular: (patrón, posición de la x en el patrón, valor).
const X_RAICES: &[(&str, usize, Equis)] = &[
    ("próxim", 3, Equis::S),
    ("proxim", 3, Equis::S),
    ("máxim", 2, Equis::S),
    ("maxim", 2, Equis::S),
    ("auxíli", 2, Equis::S),
    ("auxili", 2, Equis::S),
    ("troux", 4, Equis::S),
    ("sintax", 5, Equis::S),
    ("fix", 2, Equis::Ks),
    ("nex", 2, Equis::Ks),
    ("flex", 3, Equis::Ks),
    ("plex", 3, Equis::Ks),
    ("sex", 2, Equis::Ks),
    ("tóxic", 2, Equis::Ks),
    ("toxic", 2, Equis::Ks),
    ("toxin", 2, Equis::Ks),
    ("oxig", 1, Equis::Ks),
    ("óxid", 1, Equis::Ks),
    ("oxid", 1, Equis::Ks),
    ("léxic", 2, Equis::Ks),
    ("lexic", 2, Equis::Ks),
    ("lexia", 2, Equis::Ks),
    ("axil", 1, Equis::Ks),
    ("axiom", 1, Equis::Ks),
    ("maxil", 2, Equis::Ks),
    ("saxo", 2, Equis::Ks),
    ("galáx", 4, Equis::Ks),
    ("box", 2, Equis::Ks),
    ("dox", 2, Equis::Ks),
    ("flux", 3, Equis::Ks),
    ("táxi", 2, Equis::Ks),
    ("taxi", 2, Equis::Ks),
    ("pixel", 2, Equis::Ks),
    ("píxel", 2, Equis::Ks),
    ("píxei", 2, Equis::Ks),
    ("mixa", 2, Equis::Ks),
    ("hexa", 2, Equis::Ks),
    ("asfixi", 5, Equis::Ks),
    ("texan", 2, Equis::Ks),
];

/// ¿La palabra contiene el patrón de modo que su letra `off` cae en `i`?
fn coincide(w: &[char], i: usize, patron: &str, off: usize) -> bool {
    if i < off {
        return false;
    }
    patron.chars().enumerate().all(|(k, c)| w.get(i - off + k) == Some(&c))
}

fn equis(w: &[char], i: usize) -> Equis {
    let n = w.len();
    if let Some(&c) = w.get(i + 1) {
        if !es_vocal_letra(c) && c != 'y' {
            return Equis::Coda;
        }
    }
    for &(patron, off, valor) in X_RAICES {
        if coincide(w, i, patron, off) {
            return valor;
        }
    }
    if i == 0 {
        return Equis::Sh;
    }
    if i + 1 == n {
        return Equis::Ks;
    }
    // «ex» + vocal al principio: exame, exemplo, inexato.
    if i <= 4 {
        let ini: String = w[..i].iter().collect();
        if matches!(ini.as_str(), "e" | "ê" | "é" | "ine" | "he" | "ree" | "coe" | "pree") {
            return Equis::Z;
        }
    }
    let prev = w[i - 1];
    if prev == 'e' && !(i == 2 && w[0] == 'm') {
        let resto: String = w[i + 1..].iter().take(4).collect();
        // sexo, anexo, complexa; conexão, reflexões.
        if matches!(resto.as_str(), "o" | "a" | "os" | "as") || resto.starts_with("ão") || resto.starts_with("õe") {
            return Equis::Ks;
        }
    }
    Equis::Sh
}

/// Palabras en las que la «u» de «qu/gu» ante e/i sí se pronuncia:
/// (patrón, posición de la q o la g).
const U_SONORA: &[(&str, usize)] = &[
    ("aguent", 1),
    ("linguiç", 3),
    ("linguíst", 3),
    ("linguist", 3),
    ("cinquent", 3),
    ("frequen", 3),
    ("frequên", 3),
    ("frequén", 3),
    ("tranquil", 4),
    ("consequ", 5),
    ("sequên", 2),
    ("sequén", 2),
    ("sequen", 2),
    ("sequestr", 2),
    ("sequela", 2),
    ("eloqu", 3),
    ("bilíngu", 5),
    ("bilingu", 5),
    ("pingui", 3),
    ("argui", 2),
    ("delinqu", 5),
    ("equestre", 1),
    ("ambigui", 4),
    ("sagui", 2),
    ("unguent", 2),
    ("quinquen", 4),
    ("quinquén", 4),
    ("quinquên", 4),
    ("averigu", 6),
    ("ubiqu", 3),
    ("equidist", 1),
    ("equilát", 1),
    ("língue", 3),
    ("lingueta", 3),
    ("equidade", 1),
    ("equitativ", 1),
    ("aquífer", 1),
    ("aquicultur", 1),
    ("iniquidade", 3),
    ("obliquidade", 4),
    ("propinqu", 6),
    ("exequí", 3),
    ("contigui", 5),
    ("exigui", 3),
    ("perpetui", 9),
    ("enxagu", 4),
    ("desagu", 4),
    ("quinquagen", 0),
    ("quinquagés", 0),
    ("quinquel", 0),
    ("quinquel", 4),
    ("quingent", 0),
    ("quiproquó", 0),
    ("ubíqu", 3),
    ("minguemos", 3),
];

/// Con la diéresis que el portugués perdió en 2009 («freqüente»): la lectura
/// aprendida la necesita para saber que la «u» suena.
fn con_dieresis(palabra: &str) -> Option<String> {
    if !palabra.contains("qu") && !palabra.contains("gu") {
        return None;
    }
    let mut w: Vec<char> = palabra.chars().collect();
    let mudas = (0..w.len().saturating_sub(2))
        .filter(|&i| matches!(w[i], 'q' | 'g') && w[i + 1] == 'u' && matches!(w[i + 2], 'e' | 'i' | 'é' | 'ê' | 'í') && u_sonora(&w, i))
        .collect::<Vec<_>>();
    if mudas.is_empty() {
        return None;
    }
    for i in mudas {
        w[i + 1] = 'ü';
    }
    Some(w.into_iter().collect())
}

fn u_sonora(w: &[char], i: usize) -> bool {
    U_SONORA.iter().any(|&(p, off)| coincide(w, i, p, off))
}

// ---------------------------------------------------------------------------
// Timbre de «e» y «o» tónicas sin tilde
// ---------------------------------------------------------------------------
/// Lo que sigue a la vocal tónica, sin la «s» del plural.
fn final_tras(w: &[char], p: usize) -> (String, bool) {
    let mut resto: String = w.get(p + 1..).unwrap_or(&[]).iter().collect();
    let plural = resto.len() > 1 && resto.ends_with('s') && !resto.ends_with("ss");
    if plural {
        resto.pop();
    }
    (resto, plural)
}

fn sin_vocal(s: &str) -> bool {
    !s.chars().any(es_vocal_letra)
}

/// Primeros elementos de compuestos cuya «e» y «o» son abiertas en Portugal
/// aunque no lleven el acento: «fotografia», «eletrónico», «televisão».
const ELEMENTOS: &[&str] = &[
    "aero", "auto", "bio", "cardio", "electro", "eletro", "foto", "geo", "hetero", "hidro", "hiper", "homo", "inter", "macro", "mega",
    "meta", "micro", "mono", "neuro", "orto", "proto", "psico", "radio", "retro", "super", "tele", "termo", "video",
];

/// ¿Es abierta la «a» átona de la posición `p`? Lo es donde se perdió una
/// consonante: «extração», «fator», «interativo»; no en «operação».
fn a_abierta(w: &[char], p: usize) -> bool {
    const RAICES: &[&str] = &[
        "tração", "trações", "fração", "frações", "reação", "reações", "ransação", "ransações", "redação", "redações", "interação",
        "interações", "fator", "fatur", "trator", "reativ", "interativ", "inativ", "exatam",
    ];
    RAICES.iter().any(|r| {
        let dentro = r.chars().position(|c| c == 'a').unwrap_or(0);
        p >= dentro && r.chars().enumerate().all(|(k, c)| w.get(p - dentro + k) == Some(&c))
    })
}

/// ¿Está la vocal de la posición `p` dentro de uno de esos elementos?
fn en_elemento(w: &[char], p: usize) -> bool {
    ELEMENTOS.iter().any(|e| {
        let n = e.chars().count();
        p < n && w.len() >= n + 4 && e.chars().zip(w).all(|(a, &b)| a == b)
    })
}

/// Timbre aprendido de la «e» y la «o» tónicas del portugués de Portugal.
static TIMBRE: Timbre = Timbre::nuevo(include_bytes!("../../datos/timbre_pt_PT.bin"));

/// ¿Es abierta (ɛ) la «e» tónica sin tilde de la posición `p`?
fn abierta_e(w: &[char], p: usize) -> bool {
    let (fin, plural) = final_tras(w, p);
    let fin = fin.as_str();
    let mut it = fin.chars();
    let c1 = it.next();
    let c2 = it.next();
    let prev = p.checked_sub(1).and_then(|q| w.get(q)).copied();
    match c1 {
        Some('m' | 'n') => return false,
        Some(c) if es_vocal_letra(c) => return false,
        _ => {}
    }
    if sin_vocal(fin) {
        // papel, hotel; internet. Cerrada en comer, vez.
        return !matches!(fin, "r" | "z" | "s" | "");
    }
    if fin.starts_with("lh") || fin.starts_with("ch") || fin.starts_with('j') || fin.starts_with("xt") {
        return false;
    }
    if c1 == Some('x') {
        return matches!(fin, "xo" | "xa");
    }
    if matches!(fin, "sa" | "za" | "ze" | "ça") {
        return false;
    }
    if plural && matches!(fin, "se" | "re") {
        // meses, portugueses, poderes.
        return false;
    }
    if fin == "ve" && prev == Some('t') {
        // teve, esteve, manteve.
        return false;
    }
    if c1 == Some('r') && c2.map(|c| !es_vocal_letra(c)).unwrap_or(false) {
        // terra, certo, inverno, verbo.
        return true;
    }
    if c1 == Some('l') && c2.map(|c| !es_vocal_letra(c)).unwrap_or(false) {
        return true;
    }
    if fin.starts_with("st") || fin.starts_with("ct") || fin.starts_with("pt") || fin.starts_with("cç") || fin.starts_with("pç") {
        return true;
    }
    if matches!(fin, "sso" | "to" | "co" | "ro" | "tro") {
        // sucesso, objeto, boneco, zero, metro.
        return true;
    }
    // Metafonía: cerrada ante «-o» final (medo, cabelo), abierta en el resto (ela, festa, sete).
    !fin.ends_with('o')
}

/// ¿Es abierta (ɔ) la «o» tónica sin tilde de la posición `p`?
fn abierta_o(w: &[char], p: usize) -> bool {
    let (fin, plural) = final_tras(w, p);
    let fin = fin.as_str();
    let mut it = fin.chars();
    let c1 = it.next();
    let c2 = it.next();
    let c3 = it.next();
    let prev = p.checked_sub(1).and_then(|q| w.get(q)).copied();
    match c1 {
        Some('m' | 'n') => return false,
        Some(c) if es_vocal_letra(c) => return false,
        _ => {}
    }
    if sin_vocal(fin) {
        // sol, voz, blog. Cerrada en amor, flor.
        return !matches!(fin, "r" | "s" | "");
    }
    if fin.starts_with("lh") || fin.starts_with('ç') || fin.starts_with('x') || fin.starts_with("sc") {
        return false;
    }
    if matches!(fin, "je" | "rra") {
        return false;
    }
    if fin == "ra" && matches!(prev, Some('d' | 't' | 's')) {
        // professora, editora, impressora.
        return false;
    }
    if plural && fin == "re" {
        // flores, cores, computadores.
        return false;
    }
    if plural {
        // Plurales metafónicos: novos, jogos, famosos, postos, portos, corpos.
        if matches!(fin, "so" | "vo" | "go" | "sto") {
            return true;
        }
        if c1 == Some('r') && matches!(c2, Some('t' | 'c' | 'p' | 'n' | 'ç' | 'v')) && c3 == Some('o') && fin.chars().count() == 3 {
            return true;
        }
    }
    !fin.ends_with('o')
}

// ---------------------------------------------------------------------------
// Diccionario de excepciones
// ---------------------------------------------------------------------------
/// (palabra, reescritura), en orden de bytes para la búsqueda binaria.
static DICCIONARIO: &[(&str, &str)] = &[
    // <dicc>
    ("acerto", "acêrto"),
    ("adora", "adóra"),
    ("adotar", "adòtar"),
    ("alfinete", "alfinête"),
    ("alt", "álte"),
    ("amarelo", "amarélo"),
    ("android", "andróide"),
    ("aperto", "apêrto"),
    ("apple", "épol"),
    ("aquele", "aquêle"),
    ("arroba", "arrôba"),
    ("arroz", "arrôz"),
    ("assembleia", "assembleia"),
    ("ativa", "àtiva"),
    ("ativada", "àtivada"),
    ("ativado", "àtivado"),
    ("ativar", "àtivar"),
    ("atividade", "àtividade"),
    ("ativo", "àtivo"),
    ("ator", "àtor"),
    ("atual", "àtual"),
    ("atualizar", "àtualizar"),
    ("atualização", "àtualização"),
    ("atualizações", "àtualizações"),
    ("avesso", "avêsso"),
    ("ação", "àção"),
    ("ações", "àções"),
    ("backspace", "bequispêice"),
    ("backup", "becápe"),
    ("banquete", "banquête"),
    ("beco", "bêco"),
    ("belo", "bélo"),
    ("berço", "bêrço"),
    ("besta", "bêsta"),
    ("bilhete", "bilhête"),
    ("bloco", "blóco"),
    ("blog", "blógue"),
    ("bluetooth", "blutúte"),
    ("boca", "bôca"),
    ("bolsa", "bôlsa"),
    ("borboleta", "borbolêta"),
    ("bordo", "bórdo"),
    ("boxe", "bócse"),
    ("braille", "bráile"),
    ("brecha", "brécha"),
    ("bug", "bâgue"),
    ("byte", "báite"),
    ("cafezinho", "cafèzinho"),
    ("camiseta", "camisêta"),
    ("caneta", "canêta"),
    ("canivete", "canivête"),
    ("capacete", "capacête"),
    ("caractere", "caractére"),
    ("caracteres", "caractéres"),
    ("caroços", "caróços"),
    ("carroça", "carróça"),
    ("castelo", "castélo"),
    ("catorze", "catôrze"),
    ("cebola", "cebôla"),
    ("cego", "cégo"),
    ("celsius", "célsius"),
    ("cera", "cêra"),
    ("cerca", "cêrca"),
    ("cesta", "cêsta"),
    ("cesto", "cêsto"),
    ("chat", "xáte"),
    ("chaveta", "chavêta"),
    ("check", "tchéque"),
    ("checkbox", "tchèquebócs"),
    ("chega", "chêga"),
    ("chinelo", "chinélo"),
    ("chupeta", "chupêta"),
    ("colcha", "côlcha"),
    ("colchete", "colchête"),
    ("colete", "colête"),
    ("colher", "colhér"),
    ("colheres", "colhéres"),
    ("colo", "cólo"),
    ("comboio", "combóio"),
    ("come", "cóme"),
    ("cometa", "comêta"),
    ("começa", "coméça"),
    ("concerto", "concêrto"),
    ("conserto", "consêrto"),
    ("controle", "contrôle"),
    ("cookie", "cúqui"),
    ("copo", "cópo"),
    ("copyright", "còpirráite"),
    ("corretor", "corrètor"),
    ("correção", "corrèção"),
    ("cpu", "cê pê u"),
    ("credo", "crédo"),
    ("crosta", "crôsta"),
    ("daquele", "daquêle"),
    ("dele", "dêle"),
    ("delete", "delíte"),
    ("desativada", "desàtivada"),
    ("desativado", "desàtivado"),
    ("desativar", "desàtivar"),
    ("desde", "dêsde"),
    ("design", "dizáine"),
    ("desktop", "dèsquetópe"),
    ("desse", "dêsse"),
    ("deste", "dêste"),
    ("dez", "déz"),
    ("diretor", "dirètor"),
    ("diretório", "dirètório"),
    ("direção", "dirèção"),
    ("doce", "dôce"),
    ("download", "dàunlôude"),
    ("doze", "dôze"),
    ("drive", "dráive"),
    ("duelo", "duélo"),
    ("ebook", "ibúque"),
    ("ecrã", "ècrã"),
    ("ecrãs", "ècrãs"),
    ("ele", "êle"),
    ("eletrónica", "elètrónica"),
    ("eletrónico", "elètrónico"),
    ("elo", "élo"),
    ("email", "imêil"),
    ("emails", "imêils"),
    ("emoji", "emóji"),
    ("enter", "ênter"),
    ("erro", "êrro"),
    ("escolhe", "escólhe"),
    ("escova", "escôva"),
    ("espesso", "espêsso"),
    ("esposa", "espôsa"),
    ("esqueleto", "esquelêto"),
    ("esquerda", "esquêrda"),
    ("esquerdo", "esquêrdo"),
    ("esse", "êsse"),
    ("este", "êste"),
    ("estreia", "estreia"),
    ("estrela", "estrêla"),
    ("etc", "ètecétera"),
    ("etiqueta", "etiquêta"),
    ("europeia", "europeia"),
    ("exagero", "exagêro"),
    ("excel", "ecsél"),
    ("facebook", "feicebúque"),
    ("fahrenheit", "farenáite"),
    ("fatura", "fàtura"),
    ("feedback", "fidebéque"),
    ("fi", "fai"),
    ("flecha", "flécha"),
    ("foco", "fóco"),
    ("fofa", "fôfa"),
    ("foguete", "foguête"),
    ("folheto", "folhêto"),
    ("fome", "fóme"),
    ("foram", "fôram"),
    ("forca", "fôrca"),
    ("forem", "fôrem"),
    ("força", "fôrça"),
    ("fosse", "fôsse"),
    ("foto", "fóto"),
    ("fresca", "frêsca"),
    ("gabinete", "gabinête"),
    ("game", "guêime"),
    ("garota", "garôta"),
    ("gaveta", "gavêta"),
    ("geleia", "geleia"),
    ("gesso", "gêsso"),
    ("gigabyte", "gigabáite"),
    ("gol", "gôl"),
    ("golfe", "gôlfe"),
    ("google", "gúgol"),
    ("gorda", "gôrda"),
    ("gorjeta", "gorjêta"),
    ("gostos", "gôstos"),
    ("gota", "gôta"),
    ("governo", "govêrno"),
    ("gpu", "gê pê u"),
    ("hardware", "rárduèr"),
    ("hashtag", "rèchetégue"),
    ("hertz", "érts"),
    ("home", "rôume"),
    ("homem", "hómem"),
    ("homens", "hómens"),
    ("id", "i dê"),
    ("ideia", "ideia"),
    ("ideias", "ideias"),
    ("insert", "insérte"),
    ("instagram", "instagrã"),
    ("interesse", "interêsse"),
    ("internet", "internéte"),
    ("inveja", "invéja"),
    ("ip", "i pê"),
    ("iphone", "aifóne"),
    ("jaws", "diós"),
    ("kilobyte", "quilobáite"),
    ("lagosta", "lagôsta"),
    ("laptop", "lèptópe"),
    ("laser", "lêizer"),
    ("layout", "leiáute"),
    ("lembrete", "lembrête"),
    ("letra", "lêtra"),
    ("link", "linque"),
    ("linux", "línucs"),
    ("live", "láive"),
    ("login", "lòguin"),
    ("logo", "lógo"),
    ("logout", "lògáute"),
    ("mac", "méque"),
    ("mail", "mêil"),
    ("maior", "maiór"),
    ("maiores", "maióres"),
    ("maleta", "malêta"),
    ("mariposa", "maripôsa"),
    ("marketing", "márquetin"),
    ("martelo", "martélo"),
    ("mecha", "mécha"),
    ("megabyte", "megabáite"),
    ("megahertz", "megaérts"),
    ("melhor", "melhór"),
    ("melhores", "melhóres"),
    ("menor", "menór"),
    ("menores", "menóres"),
    ("mesma", "mêsma"),
    ("microsoft", "maicrossófte"),
    ("miolos", "miólos"),
    ("modo", "módo"),
    ("molha", "mólha"),
    ("moto", "móto"),
    ("mouse", "mauze"),
    ("mulher", "mulhér"),
    ("mulheres", "mulhéres"),
    ("naquele", "naquêle"),
    ("negra", "nêgra"),
    ("nele", "nêle"),
    ("nesse", "nêsse"),
    ("neste", "nêste"),
    ("nosso", "nósso"),
    ("notebook", "noutebúque"),
    ("nvda", "éne vê dê á"),
    ("objetivo", "objètivo"),
    ("office", "ófice"),
    ("offline", "oflaine"),
    ("ok", "oquêi"),
    ("okay", "oquêi"),
    ("olha", "ólha"),
    ("olhe", "ólhe"),
    ("olhos", "ólhos"),
    ("online", "onlaine"),
    ("opção", "òpção"),
    ("opções", "òpções"),
    ("ortodoxo", "ortodócso"),
    ("ossos", "óssos"),
    ("outlook", "autelúque"),
    ("padaria", "pàdaria"),
    ("paradoxo", "paradócso"),
    ("paralelo", "paralélo"),
    ("parede", "parêde"),
    ("pela", "pêla"),
    ("pence", "pénce"),
    ("pendrive", "pendráive"),
    ("pera", "pêra"),
    ("perda", "pêrda"),
    ("peça", "péça"),
    ("peço", "péço"),
    ("phone", "fóne"),
    ("pior", "piór"),
    ("piores", "pióres"),
    ("pixel", "pícsel"),
    ("pixels", "pícsels"),
    ("pizza", "pítsa"),
    ("planeta", "planêta"),
    ("plateia", "plateia"),
    ("play", "plêi"),
    ("player", "plêier"),
    ("podcast", "pòdequéste"),
    ("polo", "pólo"),
    ("polpa", "pôlpa"),
    ("porque", "porquê"),
    ("posso", "pósso"),
    ("post", "pôste"),
    ("poços", "póços"),
    ("prego", "prégo"),
    ("preta", "prêta"),
    ("preto", "prêto"),
    ("proteção", "protèção"),
    ("protocolo", "protocólo"),
    ("píxeis", "pícseis"),
    ("píxel", "pícsel"),
    ("quaisquer", "quaisquér"),
    ("qualquer", "qualquér"),
    ("quatorze", "quatôrze"),
    ("quer", "quér"),
    ("quilobyte", "quilobáite"),
    ("quilohertz", "quiloérts"),
    ("quilowatt", "quilouóte"),
    ("ram", "rã"),
    ("raposa", "rapôsa"),
    ("rede", "rêde"),
    ("redor", "redór"),
    ("remoto", "remóto"),
    ("rostos", "rôstos"),
    ("roça", "róça"),
    ("sabonete", "sabonête"),
    ("scanner", "escâner"),
    ("script", "escrípte"),
    ("seca", "sêca"),
    ("seco", "sêco"),
    ("seda", "sêda"),
    ("sede", "sêde"),
    ("selecionada", "selècionada"),
    ("selecionado", "selècionado"),
    ("selecionar", "selècionar"),
    ("seleção", "selèção"),
    ("selfie", "sélfi"),
    ("sequer", "sequér"),
    ("setor", "sètor"),
    ("shift", "xífte"),
    ("shopping", "xópin"),
    ("show", "xôu"),
    ("site", "saite"),
    ("skype", "escáipe"),
    ("smart", "esmárte"),
    ("smartphone", "esmartefóne"),
    ("smartphones", "esmartefónes"),
    ("sobre", "sôbre"),
    ("software", "sóftuèr"),
    ("sogros", "sógros"),
    ("solo", "sólo"),
    ("solta", "sôlta"),
    ("somente", "sòmente"),
    ("sopa", "sôpa"),
    ("sorvete", "sorvête"),
    ("sozinha", "sòzinha"),
    ("sozinho", "sòzinho"),
    ("spam", "espã"),
    ("status", "estátus"),
    ("streaming", "estrímin"),
    ("suor", "suór"),
    ("tab", "tábe"),
    ("tablet", "táblete"),
    ("talher", "talhér"),
    ("talheres", "talhéres"),
    ("talkback", "tòquebéque"),
    ("tapete", "tapête"),
    ("teclado", "tèclado"),
    ("tempero", "tempêro"),
    ("terabyte", "terabáite"),
    ("termo", "têrmo"),
    ("terremoto", "terremóto"),
    ("terça", "têrça"),
    ("terço", "têrço"),
    ("teses", "téses"),
    ("tijolos", "tijólos"),
    ("toda", "tôda"),
    ("torre", "tôrre"),
    ("touch", "tâtche"),
    ("twitter", "tuíter"),
    ("upload", "aplôude"),
    ("url", "u érre éle"),
    ("usb", "u ésse bê"),
    ("velha", "vélha"),
    ("velho", "vélho"),
    ("verbete", "verbête"),
    ("verde", "vêrde"),
    ("versus", "vérsus"),
    ("vespa", "vêspa"),
    ("vetor", "vètor"),
    ("você", "vòcê"),
    ("voiceover", "vòissôuver"),
    ("volt", "vôlte"),
    ("vosso", "vósso"),
    ("voto", "vóto"),
    ("vs", "vérsus"),
    ("watt", "uóte"),
    ("web", "uébe"),
    ("whatsapp", "uòtsápe"),
    ("wi", "uai"),
    ("wifi", "uaifai"),
    ("windows", "uíndous"),
    ("word", "uórde"),
    ("youtube", "iutúbe"),
    ("zebra", "zêbra"),
    ("zoom", "zum"),
    // </dicc>
];

/// Busca la reescritura de una palabra.
fn buscar_dicc(palabra: &str) -> Option<&'static str> {
    DICCIONARIO.binary_search_by(|e| e.0.cmp(palabra)).ok().map(|k| DICCIONARIO[k].1)
}

// ---------------------------------------------------------------------------
// Palabras átonas e interrogativas
// ---------------------------------------------------------------------------
const ATONAS: &[&str] = &[
    "o", "a", "os", "as", "um", "uma", "uns", "umas", "de", "do", "da", "dos", "das", "dum", "duma", "em", "no", "na",
    "nos", "nas", "num", "numa", "por", "pelo", "pela", "pelos", "pelas", "para", "pra", "pro", "com", "sem", "sob",
    "sobre", "entre", "desde", "ao", "aos", "à", "às", "e", "ou", "mas", "nem", "que", "se", "porque", "me", "te",
    "lhe", "lhes", "vos", "lo", "la", "los", "las",
];

/// Átonas de varias sílabas que en Portugal no conservan ninguna vocal plena.
const SIN_ACENTO_PT: &[&str] = &["para", "pelo", "pela", "pelos", "pelas", "porque"];
/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "a", "até", "com", "contra", "da", "de", "desde", "do", "e", "em", "entre", "então", "mas", "na", "no", "o",
    "ou", "para", "por", "pra", "segundo", "sem", "sob", "sobre", "à",
];

const INTERROGATIVAS: &[&str] = &[
    "que", "quê", "quem", "qual", "quais", "quando", "onde", "aonde", "como", "quanto", "quanta", "quantos",
    "quantas", "porque", "porquê", "cadê",
];

// ---------------------------------------------------------------------------
// Conversor
// ---------------------------------------------------------------------------
impl Portugues {
    /// Fricativa de una «s», «z» o «x» en coda, según lo que sigue.
    fn coda(&self, sig: Option<char>) -> Fon {
        if sig.map(letra_sonora).unwrap_or(false) {
            Fon::Zh
        } else {
            Fon::Sh
        }
    }

    /// Paso 1: letras → unidades.
    fn unidades(&self, w: &[char]) -> Vec<Uni> {
        let n = w.len();
        let mut u: Vec<Uni> = Vec::with_capacity(n + 4);
        let mut hay_vocal = false;
        let mut i = 0;
        while i < n {
            let c = w[i];
            let sig = w.get(i + 1).copied();
            let sig2 = w.get(i + 2).copied();
            let prev = if i > 0 { Some(w[i - 1]) } else { None };
            let voc_sig = sig.map(es_vocal_letra).unwrap_or(false);
            let cons = move |f: Fon, letra: char| Uni { fon: f, tipo: CONS, letra, marca: Marca::No, nasal: false, pos: i };
            let desl = move |f: Fon, letra: char, nasal: bool| Uni { fon: f, tipo: DESL, letra, marca: Marca::No, nasal, pos: i };
            // ---------------- Vocales ----------------
            if let Some((letra, marca)) = vocal_base(c) {
                let fon = match letra {
                    'a' => Fon::A,
                    'e' => Fon::E,
                    'i' => Fon::I,
                    'o' => Fon::O,
                    _ => Fon::U,
                };
                let mut x = Uni { fon, tipo: VOC, letra, marca, nasal: marca == Marca::Til, pos: i };
                let habia_vocal = hay_vocal;
                hay_vocal = true;
                if marca == Marca::Til {
                    u.push(x);
                    // Diptongos nasales: ão, ãe, ãi, õe.
                    match (letra, sig) {
                        ('a', Some('o')) => {
                            u.push(desl(Fon::W, 'o', true));
                            i += 1;
                        }
                        (_, Some('e' | 'i')) => {
                            u.push(desl(Fon::J, 'e', true));
                            i += 1;
                            // «põem»: la m final solo marca la nasalidad.
                            if sig2 == Some('m') && i + 2 == n {
                                i += 1;
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                    continue;
                }
                if let Some(cn @ ('m' | 'n')) = sig {
                    let final_ = i + 2 == n;
                    let final_s = i + 3 == n && sig2 == Some('s');
                    let ante_cons = match sig2 {
                        Some(c2) => !es_vocal_letra(c2) && !matches!(c2, 'y' | 'h' | 'm' | 'n' | 'w'),
                        None => false,
                    };
                    if (final_ || final_s) && !(cn == 'n' && final_) {
                        // Nasal final: bom, fim, um, falam, homem, jardins.
                        x.nasal = true;
                        u.push(x);
                        if letra == 'e' {
                            // -em, -ens: diptongo nasal.
                            u.push(desl(Fon::J, 'e', true));
                        } else if letra == 'a' && cn == 'm' && final_ && marca == Marca::No && habia_vocal {
                            // -am átono: «falam».
                            u.push(desl(Fon::W, 'o', true));
                        }
                        i += 2;
                        continue;
                    }
                    if ante_cons && !final_s {
                        // Vocal nasal ante consonante: campo, canto, pensar.
                        x.nasal = true;
                        u.push(x);
                        i += 2;
                        continue;
                    }
                }
                u.push(x);
                i += 1;
                continue;
            }
            // ---------------- Consonantes ----------------
            match c {
                'ü' => u.push(desl(Fon::W, 'w', false)),
                'y' => {
                    if voc_sig {
                        u.push(desl(Fon::J, 'y', false));
                    } else {
                        u.push(Uni { fon: Fon::I, tipo: VOC, letra: 'i', marca: Marca::No, nasal: false, pos: i });
                        hay_vocal = true;
                    }
                }
                'w' => {
                    if voc_sig {
                        u.push(desl(Fon::W, 'w', false));
                    } else {
                        u.push(Uni { fon: Fon::U, tipo: VOC, letra: 'u', marca: Marca::No, nasal: false, pos: i });
                        hay_vocal = true;
                    }
                }
                'h' => {}
                'b' | 'd' | 'p' | 't' | 'k' => {
                    if c == 't' && sig == Some('c') && sig2 == Some('h') {
                        // «tchau».
                        u.push(cons(Fon::Ch, 'x'));
                        i += 3;
                        continue;
                    }
                    if c == 'p' && sig == Some('h') {
                        u.push(cons(Fon::F, 'f'));
                        i += 2;
                        continue;
                    }
                    if sig == Some(c) {
                        // Letra doble de un préstamo.
                        i += 1;
                        continue;
                    }
                    let f = match c {
                        'b' => Fon::B,
                        'd' => Fon::D,
                        'p' => Fon::P,
                        't' => Fon::T,
                        _ => Fon::K,
                    };
                    u.push(cons(f, c));
                    if c == 't' && sig == Some('h') {
                        i += 1;
                    }
                }
                'c' => {
                    if sig == Some('h') {
                        u.push(cons(Fon::Sh, 'x'));
                        i += 1;
                    } else if es_e_i(sig) {
                        u.push(cons(Fon::S, 'c'));
                    } else if matches!(sig, Some('k' | 'q')) || (sig == Some('c') && !es_e_i(sig2)) {
                        // «ck», «cq», «cc» ante a/o/u: una sola oclusiva.
                    } else {
                        u.push(cons(Fon::K, 'c'));
                    }
                }
                'ç' => u.push(cons(Fon::S, 'ç')),
                'q' | 'g' => {
                    let f = if c == 'q' { Fon::K } else { Fon::G };
                    if c == 'g' && es_e_i(sig) {
                        u.push(cons(Fon::Zh, 'j'));
                    } else if c == 'g' && sig == Some('g') {
                        // «gg».
                    } else if sig == Some('u') && sig2.map(es_vocal_letra).unwrap_or(false) {
                        u.push(cons(f, c));
                        if es_e_i(sig2) {
                            // que, qui, gue, gui: la u es muda salvo excepciones.
                            if u_sonora(w, i) {
                                u.push(desl(Fon::W, 'w', false));
                            }
                            i += 1;
                        } else if matches!(sig2.and_then(vocal_base), Some(('a' | 'o', _))) {
                            // qua, quo, gua, guo.
                            u.push(desl(Fon::W, 'w', false));
                            i += 1;
                        }
                    } else {
                        u.push(cons(f, c));
                    }
                }
                'f' | 'v' => {
                    if sig == Some(c) {
                        i += 1;
                        continue;
                    }
                    u.push(cons(if c == 'f' { Fon::F } else { Fon::V }, c));
                }
                'j' => u.push(cons(Fon::Zh, 'j')),
                'l' => {
                    if sig == Some('h') {
                        u.push(cons(Fon::Ly, 'ʎ'));
                        i += 1;
                    } else if sig == Some('l') {
                        // «ll» de un préstamo.
                    } else if voc_sig || sig == Some('y') {
                        u.push(cons(Fon::L, 'l'));
                    } else {
                        // En coda es velar.
                        u.push(cons(Fon::Lv, 'l'));
                    }
                }
                'm' => {
                    if sig != Some('m') {
                        u.push(cons(Fon::M, 'm'));
                    }
                }
                'n' => {
                    if sig == Some('h') {
                        u.push(cons(Fon::Ny, 'ñ'));
                        i += 1;
                    } else if sig != Some('n') {
                        u.push(cons(Fon::N, 'n'));
                    }
                }
                'ñ' => u.push(cons(Fon::Ny, 'ñ')),
                'r' => {
                    if sig == Some('r') {
                        u.push(cons(ERRE_FUERTE, 'R'));
                        i += 1;
                    } else if i == 0 || matches!(prev, Some('n' | 'l' | 's')) {
                        u.push(cons(ERRE_FUERTE, 'R'));
                    } else {
                        u.push(cons(Fon::R, 'r'));
                    }
                }
                's' => {
                    if sig == Some('s') {
                        u.push(cons(Fon::S, 'ç'));
                        i += 1;
                    } else if sig == Some('h') {
                        u.push(cons(Fon::Sh, 'x'));
                        i += 1;
                    } else if (sig == Some('c') && es_e_i(sig2)) || sig == Some('ç') {
                        // piscina, nascer: [ʃs].
                        u.push(cons(Fon::Sh, 'x'));
                    } else if sig.is_none() {
                        u.push(cons(self.coda(None), 's'));
                    } else if !voc_sig && sig != Some('y') {
                        u.push(cons(self.coda(sig), 's'));
                    } else if i == 0 {
                        u.push(cons(Fon::S, 's'));
                    } else {
                        let entre_vocales = prev.map(|p| es_vocal_letra(p) || p == 'y').unwrap_or(false);
                        // «trânsito», «transação».
                        let trans = i >= 4 && w[i - 1] == 'n' && matches!(w[i - 2], 'a' | 'â') && w[i - 3] == 'r' && w[i - 4] == 't';
                        u.push(cons(if entre_vocales || trans { Fon::Z } else { Fon::S }, 'ç'));
                    }
                }
                'x' => match equis(w, i) {
                    Equis::Sh => u.push(cons(Fon::Sh, 'x')),
                    Equis::S => u.push(cons(Fon::S, 'x')),
                    Equis::Z => u.push(cons(Fon::Z, 'x')),
                    Equis::Ks => {
                        u.push(cons(Fon::K, 'x'));
                        u.push(cons(Fon::S, 'x'));
                    }
                    Equis::Coda => {
                        if sig == Some('c') && es_e_i(sig2) {
                            // exceto, excelente.
                            u.push(cons(Fon::Sh, 'x'));
                        } else {
                            u.push(cons(self.coda(sig), 'x'));
                        }
                    }
                },
                'z' => {
                    if sig == Some('z') {
                        // «zz».
                    } else if sig.is_none() {
                        u.push(cons(self.coda(None), 'z'));
                    } else if !voc_sig && sig != Some('y') {
                        u.push(cons(self.coda(sig), 'z'));
                    } else {
                        u.push(cons(Fon::Z, 'z'));
                    }
                }
                _ => {}
            }
            i += 1;
        }
        u
    }

    /// ¿Es abierta la «e» u «o» tónica sin tilde de la posición `p`?
    fn abierta(&self, u: &[Uni], w: &[char], p: usize) -> bool {
        let regla = if w[p] == 'e' { abierta_e(w, p) } else { abierta_o(w, p) };
        if self.br {
            return regla;
        }
        let nsil = u.iter().filter(|x| x.tipo == VOC).count();
        TIMBRE.clase(w, p, nsil, regla).map_or(regla, |k| k == timbre::ABIERTA)
    }

    /// Timbre de una vocal ya situada respecto al acento.
    #[allow(clippy::too_many_arguments)]
    fn timbre(&self, u: &[Uni], k: usize, t: Option<usize>, w: &[char], ult: Option<usize>) -> Fon {
        let x = u[k];
        let tonica = Some(k) == t;
        let sig = u[k + 1..].iter().find(|y| y.tipo != MUDA).copied();
        let final_abierta =
            Some(k) == ult && u[k + 1..].iter().all(|y| y.tipo == MUDA || (y.tipo == CONS && y.letra == 's'));
        let inicial = k == 0;
        let sig_desl = sig.filter(|y| y.tipo == DESL);
        // Deslizada escrita con vocal (diptongo ortográfico), no la «l» vocalizada.
        let dipt_j = sig_desl.map(|y| y.fon == Fon::J && y.letra != 'y').unwrap_or(false);
        let dipt_w = sig_desl.map(|y| y.fon == Fon::W && matches!(y.letra, 'u' | 'o')).unwrap_or(false);
        let coda_l = sig.map(|y| y.letra == 'l' && (y.fon == Fon::Lv || y.tipo == DESL)).unwrap_or(false);
        let r_final = sig.map(|y| y.fon == Fon::R).unwrap_or(false) && k + 2 == u.len();
        let n_final = sig.map(|y| y.fon == Fon::N).unwrap_or(false) && k + 2 == u.len();
        let ante_nasal =
            sig.map(|y| y.tipo == CONS && matches!(y.fon, Fon::M | Fon::N | Fon::Ny)).unwrap_or(false);
        match x.letra {
            'a' => {
                if x.nasal {
                    return Fon::Ah;
                }
                if x.marca == Marca::Grave || x.marca == Marca::Aguda {
                    return Fon::A;
                }
                if tonica {
                    // «cama», «ano», «banho»: a cerrada ante nasal.
                    return if x.marca == Marca::Circ || ante_nasal { Fon::Ah } else { Fon::A };
                }
                if sig_desl.is_some() || coda_l || a_abierta(w, x.pos) || (r_final && Some(k) == ult && t.is_some()) {
                    Fon::A
                } else {
                    Fon::Ah
                }
            }
            'e' => {
                if w.len() == 1 {
                    // Conjunción «e».
                    return if x.marca == Marca::No { Fon::I } else if x.marca == Marca::Circ { Fon::E } else { Fon::Ea };
                }
                if x.nasal {
                    // «-em» se dice [ẽj̃] en las dos variantes (en Lisboa también [ɐ̃j̃]).
                    return Fon::E;
                }
                if tonica {
                    return match x.marca {
                        Marca::Aguda => Fon::Ea,
                        Marca::Circ => Fon::E,
                        _ => {
                            // «ei» es [ej] en las dos variantes: la forma lisboeta
                            // [ɐj] («leite», «tenho» con [ɐ]) se reconoce peor.
                            if dipt_j || dipt_w {
                                Fon::E
                            } else if self.abierta(u, w, x.pos) {
                                Fon::Ea
                            } else {
                                Fon::E
                            }
                        }
                    };
                }
                if x.marca == Marca::Grave {
                    return Fon::Ea;
                }
                if dipt_j || dipt_w {
                    return Fon::E;
                }
                if final_abierta {
                    Fon::Iu
                } else if en_elemento(w, x.pos) {
                    Fon::Ea
                } else if inicial {
                    // «escola», «explicar», «exame», «edição».
                    Fon::I
                } else if sig.map(|y| y.tipo == VOC).unwrap_or(false) {
                    // «teatro», «real».
                    Fon::I
                } else if sig.map(|y| y.fon == Fon::R).unwrap_or(false) && u.get(k + 2).map(|y| y.tipo == CONS).unwrap_or(false) {
                    // «terceiro», «perceber»: ante r en coda se conserva una e
                    // plena; con [ɨ] la sílaba entera se pierde.
                    Fon::E
                } else if coda_l || (Some(k) == ult && (r_final || n_final) && t.is_some()) {
                    // «móvel», «caráter», «hífen».
                    Fon::Ea
                } else {
                    Fon::Iu
                }
            }
            'i' => Fon::I,
            'o' => {
                if x.nasal {
                    return Fon::O;
                }
                if tonica {
                    return match x.marca {
                        Marca::Aguda => Fon::Oa,
                        Marca::Circ => Fon::O,
                        _ => {
                            if dipt_j {
                                // «joia», «heroico»: abiertas.
                                let resto: String = w.get(x.pos + 1..).unwrap_or(&[]).iter().take(5).collect();
                                if matches!(resto.as_str(), "ia" | "ias" | "ico" | "ica" | "icos" | "icas") {
                                    Fon::Oa
                                } else {
                                    Fon::O
                                }
                            } else if dipt_w {
                                Fon::O
                            } else if self.abierta(u, w, x.pos) {
                                Fon::Oa
                            } else {
                                Fon::O
                            }
                        }
                    };
                }
                if x.marca == Marca::Grave {
                    return Fon::Oa;
                }
                if dipt_j || dipt_w {
                    return Fon::O;
                }
                if final_abierta {
                    return Fon::U;
                }
                if t.is_none() {
                    Fon::U
                } else if inicial || en_elemento(w, x.pos) {
                    // «obrigado», «ovelha»; «fotografia».
                    Fon::Oa
                } else if coda_l || (Some(k) == ult && r_final) {
                    // «voltar», «júnior».
                    Fon::Oa
                } else {
                    Fon::U
                }
            }
            _ => Fon::U,
        }
    }

    /// Convierte una palabra (o una reescritura del diccionario) por reglas.
    /// Devuelve `false` si no tiene ninguna vocal.
    fn reglas(&self, w: &[char], atona: bool, sin_acento: bool, out: &mut Vec<Seg>) -> bool {
        let mut u = self.unidades(w);
        if !u.iter().any(|x| x.tipo == VOC) {
            return false;
        }
        deslizadas(&mut u, w);
        let nucleos = u.iter().filter(|x| x.tipo == VOC).count();
        let mut t = tonica(&u, w);
        if sin_acento || (atona && nucleos == 1) {
            t = None;
        }
        ajustar(&mut u, t);
        let ult = (0..u.len()).rev().find(|&k| u[k].tipo == VOC);
        for k in 0..u.len() {
            let x = u[k];
            match x.tipo {
                CONS => out.push(Seg::nuevo(x.fon)),
                VOC => {
                    let mut s = Seg::nuevo(self.timbre(&u, k, t, w, ult));
                    s.nasal = x.nasal;
                    if Some(k) == t {
                        s.acento = 1;
                    }
                    out.push(s);
                    if x.nasal {
                        out.extend(apoyo_nasal(u.get(k + 1)).map(Seg::nuevo));
                    }
                }
                DESL => {
                    // «ou» se reduce a [o].
                    if x.letra == 'u' && x.fon == Fon::W && !x.nasal && k > 0 && u[k - 1].tipo == VOC && u[k - 1].letra == 'o' && !u[k - 1].nasal {
                        continue;
                    }
                    let mut s = Seg::nuevo(x.fon);
                    s.nasal = x.nasal;
                    out.push(s);
                }
                _ => {}
            }
        }
        true
    }

    /// Deletrea una palabra sin vocales («pdf»).
    fn deletrear(&self, w: &[char], out: &mut Vec<Seg>) {
        let inicio = out.len();
        for &c in w {
            if let Some(nombre) = nombre_letra(c, false) {
                for parte in nombre.split(' ') {
                    let antes = out.len();
                    let l: Vec<char> = parte.chars().collect();
                    self.reglas(&l, false, false, out);
                    if antes > inicio {
                        if let Some(s) = out.get_mut(antes) {
                            s.ini_palabra = true;
                        }
                    }
                }
            }
        }
    }

    /// Convierte una palabra sin guiones.
    fn palabra(&self, p: &str, out: &mut Vec<Seg>) {
        let w: Vec<char> = p.chars().flat_map(|c| c.to_lowercase()).filter(|c| c.is_alphabetic()).collect();
        if w.is_empty() {
            return;
        }
        let limpia: String = w.iter().collect();
        // Una consonante suelta se dice por su nombre.
        if w.len() == 1 && vocal_base(w[0]).is_none() {
            self.deletrear(&w, out);
            return;
        }
        let atona = ATONAS.contains(&limpia.as_str());
        if SIN_ACENTO_PT.contains(&limpia.as_str()) {
            self.reglas(&w, true, true, out);
            return;
        }
        // Diccionario de excepciones (también el plural regular en -s).
        let mut reescrita: Option<String> = buscar_dicc(&limpia).map(|r| r.to_string());
        if reescrita.is_none() && w.len() > 2 && w[w.len() - 1] == 's' {
            let singular: String = w[..w.len() - 1].iter().collect();
            if let Some(r) = buscar_dicc(&singular) {
                reescrita = Some(format!("{r}s"));
            }
        }
        if let Some(r) = reescrita {
            let inicio = out.len();
            for parte in r.split(' ') {
                let antes = out.len();
                let l: Vec<char> = parte.chars().collect();
                self.reglas(&l, atona, false, out);
                if antes > inicio {
                    if let Some(s) = out.get_mut(antes) {
                        s.ini_palabra = true;
                    }
                }
            }
            return;
        }
        if !self.reglas(&w, atona, false, out) {
            self.deletrear(&w, out);
        }
    }
}

/// Paso 2: decide qué «i» y «u» son deslizadas de un diptongo decreciente.
fn deslizadas(u: &mut [Uni], w: &[char]) {
    let n = u.len();
    for k in 1..n {
        if u[k].tipo != VOC || !matches!(u[k].letra, 'i' | 'u') || u[k].marca != Marca::No {
            continue;
        }
        if u[k - 1].tipo != VOC {
            continue;
        }
        let sig = u.get(k + 1).copied();
        let sig2 = u.get(k + 2).copied();
        // «rainha», «moinho».
        let ante_nh = sig.map(|y| y.fon == Fon::Ny).unwrap_or(false);
        // «juiz», «sair», «Raul»: la consonante cierra la sílaba.
        let coda = sig.map(|y| y.tipo != VOC && matches!(y.letra, 'l' | 'r' | 'z')).unwrap_or(false)
            && sig2.map(|y| y.tipo == CONS).unwrap_or(true);
        // «caiu», «saiu».
        let iu_final = u[k].letra == 'i'
            && sig.map(|y| y.tipo == VOC && y.letra == 'u' && y.marca == Marca::No && !y.nasal).unwrap_or(false)
            && (k + 2 == n || (k + 3 == n && sig2.map(|y| y.letra == 's').unwrap_or(false)));
        // «Bahia», «baú» escrito con h intercalada.
        let tras_h = u[k].pos > 0 && w.get(u[k].pos - 1) == Some(&'h');
        // Prefijo «re-» ante i/u: «reunião», «reiniciar», «reutilizar».
        let prefijo = k == 2 && u[k].pos == 2 && {
            let ini: String = w.iter().take(6).collect();
            ["reun", "reuti", "reinic", "reiníc", "reimp", "reint", "reinst", "reinv", "reinc", "reuso", "reusa"].iter().any(|p| ini.starts_with(p))
        };
        // Tras una vocal con tilde la i/u no puede ser tónica: «fáceis», «imêil».
        let tras_tilde = u[k - 1].marca != Marca::No;
        let hiato = !tras_tilde && (u[k].nasal || u[k - 1].letra == u[k].letra || ante_nh || coda || iu_final || tras_h || prefijo);
        if !hiato {
            u[k].fon = if u[k].letra == 'i' { Fon::J } else { Fon::W };
            u[k].tipo = DESL;
        }
    }
    // «ao», «aos», «caos»: [aw].
    let ultima_vocal = (0..n).rev().find(|&k| u[k].tipo == VOC);
    if let Some(k) = ultima_vocal {
        let solo_s = u[k + 1..].iter().all(|y| y.tipo == CONS && y.letra == 's');
        if k > 0 && solo_s && u[k].letra == 'o' && u[k].marca == Marca::No && !u[k].nasal && u[k - 1].tipo == VOC && u[k - 1].letra == 'a' && !u[k - 1].nasal {
            u[k].fon = Fon::W;
            u[k].tipo = DESL;
        }
    }
    // «muito»: diptongo nasal.
    if w.len() >= 5 && w[0] == 'm' && w[1] == 'u' && w[2] == 'i' && w[3] == 't' && n >= 3 && u[1].letra == 'u' && u[2].tipo == DESL {
        u[1].nasal = true;
        u[2].nasal = true;
    }
}

/// Paso 3: posición de la vocal tónica.
fn tonica(u: &[Uni], w: &[char]) -> Option<usize> {
    let nuc: Vec<usize> = (0..u.len()).filter(|&k| u[k].tipo == VOC).collect();
    let ultimo = *nuc.last()?;
    if let Some(&k) = nuc.iter().rev().find(|&&k| matches!(u[k].marca, Marca::Aguda | Marca::Circ)) {
        return Some(k);
    }
    if let Some(&k) = nuc.iter().rev().find(|&&k| u[k].marca == Marca::Til) {
        return Some(k);
    }
    // Sin tilde: decide la terminación.
    let mut fin = w;
    let mut plural = false;
    if fin.len() >= 2 && fin[fin.len() - 1] == 's' && fin[fin.len() - 2] != 's' {
        fin = &fin[..fin.len() - 1];
        plural = true;
    }
    let ult = fin.last().copied();
    let pen = if fin.len() >= 2 { Some(fin[fin.len() - 2]) } else { None };
    let llana = match ult {
        Some('a' | 'e' | 'o') => true,
        Some('m') => matches!(pen, Some('a' | 'e')),
        Some('n') => plural && pen == Some('e'),
        _ => false,
    };
    if llana && nuc.len() >= 2 {
        Some(nuc[nuc.len() - 2])
    } else {
        Some(ultimo)
    }
}

/// Paso 4: diptongos crecientes («história», «água», «área») una vez
/// conocido el acento.
fn ajustar(u: &mut [Uni], t: Option<usize>) {
    let n = u.len();
    let ultimo = (0..n).rev().find(|&k| u[k].tipo == VOC);
    // «rio», «frio», «navio», «recuo»: la o final forma diptongo [iw].
    if let (Some(k), Some(t)) = (ultimo, t) {
        let solo_s = u[k + 1..].iter().all(|y| y.tipo == CONS && y.letra == 's');
        if k == t + 1 && solo_s && u[k].letra == 'o' && u[k].marca == Marca::No && !u[k].nasal && matches!(u[t].letra, 'i' | 'u') && !u[t].nasal {
            u[k].fon = Fon::W;
            u[k].tipo = DESL;
        }
    }
    let ultimo = (0..n).rev().find(|&k| u[k].tipo == VOC);
    for k in 0..n.saturating_sub(1) {
        if u[k].tipo != VOC || Some(k) == t || u[k].nasal || u[k].marca != Marca::No {
            continue;
        }
        let sig = u[k + 1];
        if sig.tipo != VOC {
            continue;
        }
        let postonica = t.map(|t| k > t).unwrap_or(false);
        match u[k].letra {
            'i' | 'u' => {
                if matches!(sig.letra, 'i' | 'u') {
                    // «ruído», «viúva», «juiz».
                    continue;
                }
                // «criança», «cliente»: tras grupo con líquida se conserva la vocal.
                if !postonica && k >= 2 && u[k - 1].tipo == CONS && matches!(u[k - 1].fon, Fon::R | Fon::L) && u[k - 2].tipo == CONS {
                    continue;
                }
                let solo_s = u[k + 2..].iter().all(|y| y.tipo == CONS && y.letra == 's');
                if u[k].letra == 'i' && sig.letra == 'e' && !sig.nasal && sig.marca == Marca::No && Some(k + 1) == ultimo && postonica && solo_s {
                    // «série», «espécie»: la e final se funde con la i.
                    u[k + 1].tipo = MUDA;
                    continue;
                }
                u[k].fon = if u[k].letra == 'i' { Fon::J } else { Fon::W };
                u[k].tipo = DESL;
                // Marca de semiconsonante: no forma diptongo decreciente con lo anterior.
                u[k].letra = 'y';
            }
            'e' => {
                if postonica && matches!(sig.letra, 'a' | 'o') && Some(k + 1) == ultimo && Some(k + 1) != t {
                    // «área», «óleo», «vídeo».
                    u[k].fon = Fon::J;
                    u[k].tipo = DESL;
                    u[k].letra = 'y';
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Números
// ---------------------------------------------------------------------------
const UNIDADES: [&str; 20] = [
    "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze", "treze",
    "catorze", "quinze", "dezesseis", "dezessete", "dezoito", "dezenove",
];

const DECENAS: [&str; 10] =
    ["", "", "vinte", "trinta", "quarenta", "cinquenta", "sessenta", "setenta", "oitenta", "noventa"];
const CENTENAS: [&str; 10] = [
    "", "cento", "duzentos", "trezentos", "quatrocentos", "quinhentos", "seiscentos", "setecentos", "oitocentos",
    "novecentos",
];

fn unidad_pt(r: usize, fem: bool, br: bool) -> &'static str {
    match (r, fem, br) {
        (1, true, _) => "uma",
        (2, true, _) => "duas",
        (16, _, false) => "dezasseis",
        (17, _, false) => "dezassete",
        (19, _, false) => "dezanove",
        _ => UNIDADES.get(r).copied().unwrap_or(""),
    }
}

fn hasta_999(n: u64, fem: bool, br: bool, s: &mut String) {
    let n = n % 1000;
    let c = (n / 100) as usize;
    let r = (n % 100) as usize;
    if n == 100 {
        s.push_str("cem");
        return;
    }
    if c > 0 {
        let cen = CENTENAS[c];
        if fem && c > 1 {
            s.push_str(&cen[..cen.len() - 2]);
            s.push_str("as");
        } else {
            s.push_str(cen);
        }
        if r > 0 {
            s.push_str(" e ");
        }
    }
    if r == 0 {
        return;
    }
    if r < 20 {
        s.push_str(unidad_pt(r, fem, br));
    } else {
        s.push_str(DECENAS[r / 10]);
        if r % 10 > 0 {
            s.push_str(" e ");
            s.push_str(unidad_pt(r % 10, fem, br));
        }
    }
}

/// Une los grupos: «e» ante el último si es menor que cien o centena exacta
/// («mil e um», «mil e duzentos», pero «mil duzentos e trinta»).
fn unir(partes: &[(String, u64)]) -> String {
    let mut s = String::new();
    for (k, (texto, grupo)) in partes.iter().enumerate() {
        if k > 0 {
            let ultimo = k + 1 == partes.len();
            if ultimo && (*grupo < 100 || *grupo % 100 == 0) {
                s.push_str(" e ");
            } else {
                s.push(' ');
            }
        }
        s.push_str(texto);
    }
    s
}

/// Añade los grupos de millares y unidades de un número menor que un millón.
fn grupos_millon(n: u64, fem: bool, br: bool, partes: &mut Vec<(String, u64)>) {
    let miles = (n / 1000) % 1000;
    let resto = n % 1000;
    if miles > 0 {
        let mut t = String::new();
        if miles > 1 {
            hasta_999(miles, fem, br, &mut t);
            t.push(' ');
        }
        t.push_str("mil");
        partes.push((t, miles));
    }
    if resto > 0 {
        let mut t = String::new();
        hasta_999(resto, fem, br, &mut t);
        partes.push((t, resto));
    }
}

fn cardinal_pt(n: u64, fem: bool, br: bool) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let mut partes: Vec<(String, u64)> = Vec::new();
    let mut resto = n;
    if br {
        // Escala corta: milhão, bilhão, trilhão…
        const ESCALAS: [(u64, &str, &str); 5] = [
            (1_000_000_000_000_000_000, "quintilhão", "quintilhões"),
            (1_000_000_000_000_000, "quatrilhão", "quatrilhões"),
            (1_000_000_000_000, "trilhão", "trilhões"),
            (1_000_000_000, "bilhão", "bilhões"),
            (1_000_000, "milhão", "milhões"),
        ];
        for (valor, uno, varios) in ESCALAS {
            let k = resto / valor;
            resto %= valor;
            if k == 0 {
                continue;
            }
            let mut t = String::new();
            hasta_999(k, false, br, &mut t);
            t.push(' ');
            t.push_str(if k == 1 { uno } else { varios });
            partes.push((t, k));
        }
    } else {
        // Escala larga: milhão, mil milhões, bilião, mil biliões, trilião.
        const ESCALAS: [(u64, &str, &str); 3] = [
            (1_000_000_000_000_000_000, "trilião", "triliões"),
            (1_000_000_000_000, "bilião", "biliões"),
            (1_000_000, "milhão", "milhões"),
        ];
        for (valor, uno, varios) in ESCALAS {
            let k = resto / valor;
            resto %= valor;
            if k == 0 {
                continue;
            }
            let mut sub: Vec<(String, u64)> = Vec::new();
            grupos_millon(k, false, br, &mut sub);
            let mut t = unir(&sub);
            t.push(' ');
            t.push_str(if k == 1 { uno } else { varios });
            partes.push((t, if k % 1000 != 0 { k % 1000 } else { k / 1000 }));
        }
    }
    grupos_millon(resto, fem, br, &mut partes);
    unir(&partes)
}

const ORD_UNI: [&str; 10] =
    ["", "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono"];
const ORD_DEC: [&str; 10] = [
    "", "décimo", "vigésimo", "trigésimo", "quadragésimo", "quinquagésimo", "sexagésimo", "septuagésimo",
    "octogésimo", "nonagésimo",
];

const ORD_CEN: [&str; 10] = [
    "", "centésimo", "ducentésimo", "trecentésimo", "quadringentésimo", "quingentésimo", "sexcentésimo",
    "septingentésimo", "octingentésimo", "nongentésimo",
];

const MESES: [&str; 12] = [
    "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro",
    "dezembro",
];

/// Nombre de una letra, escrito de modo que el conversor lo pronuncie bien.
fn nombre_letra(c: char, br: bool) -> Option<String> {
    let simple = match c {
        'a' => "á",
        'b' => "bê",
        'c' => "cê",
        'd' => "dê",
        'e' => "é",
        'f' => "éfe",
        'g' => "gê",
        'h' => "agá",
        'i' => "i",
        'j' => "jóta",
        'k' => {
            if br {
                "cá"
            } else {
                "capa"
            }
        }
        'l' => "éle",
        'm' => {
            if br {
                "ême"
            } else {
                "éme"
            }
        }
        'n' => {
            if br {
                "êne"
            } else {
                "éne"
            }
        }
        'o' => "ó",
        'p' => "pê",
        'q' => "quê",
        'r' => "érre",
        's' => "ésse",
        't' => "tê",
        'u' => "u",
        'v' => "vê",
        'w' => "dáblio",
        'x' => "xis",
        'y' => "ípsilon",
        'z' => "zê",
        'ç' => "cê cedilha",
        'ß' => "eszét",
        'æ' => "á é",
        'œ' => "ó é",
        'ø' => "ó cortado",
        'å' => "á com anel",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = nombre_letra(base, br)?;
    let m = match marca {
        1 => "com acento agudo",
        2 => "com acento grave",
        3 => "com acento circunflexo",
        4 => "com trema",
        5 => "com til",
        6 => "com cedilha",
        8 => "com caron",
        9 => "com barra",
        _ => crate::tipografia::nombre_marca("pt", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

/// Nombres de las letras en Brasil, con los signos de la lectura aprendida.
const LETRAS: [&str; 26] = [
    "a1", "b e1", "s e1", "d e1", "e1", "E1 f i0", "Z e1", "a0 g a1", "i1", "Z c1 t a0", "k a1", "E1 l i0", "e1 m i0", "e1 n i0",
    "o1", "p e1", "k e1", "E1 R i0", "E1 s i0", "t e1", "u1", "v e1", "d a1 b l i0 w", "S i1 s", "i0 p i0 s i0 l o~1", "z e1",
];

/// Lecturas propias, que mandan sobre lo aprendido.
const PROPIAS: &[(&str, &str)] = &[("doze", "d o1 z i0"), ("dezenove", "d e0 z e0 n c1 v i0"), ("acesse", "a0 s E1 s i0")];

impl Portugues {
    /// Lectura aprendida; en Portugal se leen las palabras con reglas.
    fn lectura(&self) -> Option<&'static Lectura> {
        if self.br {
            lectura::pt_br()
        } else {
            None
        }
    }

    /// Enlace con la palabra anterior de la misma cláusula: la «s» final se
    /// sonoriza ante vocal («os amigos» → [uz a-]) y ante consonante sonora.
    fn unir(&self, out: &mut [Seg], inicio: usize) {
        if inicio >= 2 && out.len() > inicio {
            let anterior = out[inicio - 1].fon;
            let primero = out[inicio].fon;
            // «que horas», «de água» en Portugal: la e del clítico se hace
            // semiconsonante ante vocal ([kjɔɾɐʃ]).
            if anterior == Fon::Iu && out[inicio - 2].ini_palabra && !out[inicio - 2].fon.es_vocal() && primero.es_vocal() {
                out[inicio - 1].fon = Fon::J;
            }
            // «horas são»: [ʃ] + [s] se funden en una ese.
            if anterior == Fon::Sh && matches!(primero, Fon::S | Fon::Sh) {
                out[inicio - 1].fon = primero;
            }
            // En Brasil no hay eses finales palatales: esa [ʃ] es de una palabra de fuera («flash»).
            if (anterior == Fon::S || !self.br && anterior == Fon::Sh) && out[inicio - 2].fon != Fon::K {
                if primero.es_vocal() || matches!(primero, Fon::J | Fon::W) {
                    out[inicio - 1].fon = Fon::Z;
                } else if !primero.es_silencio() && crate::fonemas::datos(primero).sonora {
                    out[inicio - 1].fon = if self.br { Fon::Z } else { Fon::Zh };
                }
            }
        }
    }
}

/// La nasal breve en que acaba una vocal nasal, según lo que la sigue: ninguna
/// si es otra vocal o la semivocal de un diptongo («mão»).
fn apoyo_nasal(sig: Option<&Uni>) -> Option<Fon> {
    match sig {
        None => Some(Fon::Ng),
        Some(x) if x.tipo != CONS => None,
        Some(x) => Some(match x.fon {
            Fon::P | Fon::B => Fon::M,
            Fon::K | Fon::G => Fon::Ng,
            _ => Fon::N,
        }),
    }
}

/// Tras estas palabras va un verbo («eu jogo»)…
const ANTE_VERBO: &[&str] = &[
    "eu", "você", "vocês", "ele", "ela", "eles", "elas", "nós", "que", "não", "se", "me", "te", "lhe", "lhes", "quem", "quando", "onde",
    "já", "nunca", "também", "sempre", "nada", "mim", "isso", "ainda", "enquanto", "dele", "dela", "só",
];

/// … y tras estas, un nombre («o jogo», «meu gosto»).
const ANTE_NOMBRE: &[&str] = &[
    "o", "a", "os", "as", "um", "uma", "do", "da", "no", "na", "ao", "de", "em", "com", "por", "sem", "pelo", "pela", "meu", "minha",
    "seu", "sua", "teu", "tua", "nosso", "nossa", "este", "esse", "aquele", "bom", "mau", "mesmo", "qualquer", "cada", "outro", "novo",
    "muito", "pouco", "algum", "nenhum", "primeiro", "último", "grande", "num", "numa", "deste", "desse", "neste", "nesse",
];

/// Tras estas palabras, y ante las de `SEDE_DE`, «sede» es la casa de una empresa, con la
/// «e» abierta; la de beber la tiene cerrada: «tenho sede».
const LA_SEDE: &[&str] = &[
    "a", "à", "na", "da", "pela", "uma", "nova", "antiga", "atual", "sua", "nossa", "esta", "essa", "cada", "própria", "as", "duas",
];
const SEDE_DE: &[&str] = &[
    "da", "do", "das", "dos", "social", "central", "principal", "própria", "em", "na", "no", "administrativa", "regional", "nacional",
    "mundial", "provisória", "oficial", "fiscal", "europeia",
];
const SED_DE_AGUA: &[&str] = &["com", "tenho", "tem", "tens", "tinha", "ter", "muita", "sinto", "sente", "dá", "sem", "de", "tanta", "que", "matar"];

/// «A sede da empresa»: abre la vocal tónica.
fn abrir(segs: &mut [Seg]) {
    if let Some(s) = segs.iter_mut().find(|s| s.acento == 1) {
        s.fon = match s.fon {
            Fon::E => Fon::Ea,
            Fon::O => Fon::Oa,
            f => f,
        };
    }
}

/// Lee una palabra con la lectura aprendida.
fn leer(l: &Lectura, palabra: &str, out: &mut Vec<Seg>) {
    let limpia: String = palabra.chars().flat_map(|c| c.to_lowercase()).filter(|c| c.is_alphabetic()).collect();
    let letras = limpia.chars().count();
    let vocales = limpia.chars().any(es_vocal_letra);
    if letras == 1 && !limpia.is_ascii() || letras > 1 && vocales || matches!(limpia.as_str(), "a" | "e" | "o") {
        let antes = out.len();
        l.palabra(con_dieresis(&limpia).as_deref().unwrap_or(&limpia), PROPIAS, out);
        // «Match», «matcha», «Modritch»: la referencia dice [tʃiʃ] y [tʃiʃa]; aquí,
        // «mátchi» y «mátcha», como en Brasil.
        if limpia.contains("tch") {
            let mut k = antes;
            while k + 2 < out.len() {
                if out[k].fon == Fon::Ch && out[k + 1].fon == Fon::I && out[k + 1].acento == 0 && out[k + 2].fon == Fon::Sh {
                    let final_ = k + 3 == out.len();
                    out.drain(k + 1 + final_ as usize..k + 3);
                }
                k += 1;
            }
        }
        return;
    }
    // Una letra suelta o una palabra sin vocales: se deletrea.
    for (k, c) in limpia.chars().enumerate() {
        let antes = out.len();
        let c = super::diacritico(c).map(|x| x.0).unwrap_or(c);
        if let Some(t) = LETRAS.get((c as usize).wrapping_sub('a' as usize)) {
            l.segmentos(&l.escrito(t), out);
        }
        if let Some(s) = out.get_mut(antes) {
            s.ini_palabra = k > 0;
        }
    }
}

impl Idioma for Portugues {
    fn codigo(&self) -> &'static str {
        self.codigo
    }

    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }

    fn lectura_aprendida(&self) -> Option<&'static Lectura> {
        self.lectura()
    }
    fn fuerza(&self) -> Option<&'static Fuerza> {
        if self.lectura().is_some() { fuerza::pt_br() } else { None }
    }
    fn clases(&self) -> Option<&'static Clases> {
        Some(&CLASES_BR)
    }

    fn rasgos(&self) -> Rasgos {
        // Portugal: ritmo acentual, con átonas muy reducidas. Brasil: silábico.
        if self.br {
            Rasgos {
                aspirar: false,
                ajuste: Some(ajuste_br),
                final_tonica: [1.3, 1.6, 1.1],
                final_atona: 0.6,
                proporcion: [1.0, 0.6, 0.2],
                final_consonante: 0.6,
                escala_dur: [1.0, 1.0],
                deslizada_final: 3.0,
                paso_ms: 1.0,
                // Melodía y ritmo ajustados con medidas propias.
                tonos: Some(&TONOS_BR),
                plantillas: Some(&PLANTILLAS_BR),
                colas: crate::colas::de("pt-BR"),
                ..Rasgos::default()
            }
        } else {
            Rasgos {
                aspirar: false,
                ajuste: Some(ajuste_pt),
                paso_ms: 1.0,
                // La melodía de Brasil, con menos palabras destacadas por frase.
                tonos: Some(&TONOS_BR),
                colas: crate::colas::de("pt-BR"),
                sin_acentuar: 7,
                plantillas: Some(&PLANTILLAS_PT),
                ..Rasgos::default()
            }
        }
    }

    fn palabras(&self) -> &'static Palabras {
        if self.br {
            &PALABRAS_BR
        } else {
            &PALABRAS_PT
        }
    }

    fn emojis(&self) -> &'static TablaEmojis {
        (self.emojis)()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        let inicio = out.len();
        // «guarda-chuva» son dos palabras; el apóstrofo de «d'água» se ignora.
        for parte in palabra.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '’')) {
            if parte.is_empty() {
                continue;
            }
            let antes = out.len();
            match self.lectura() {
                Some(l) => leer(l, parte, out),
                None => self.palabra(parte, out),
            }
            if antes > inicio {
                if let Some(s) = out.get_mut(antes) {
                    s.ini_palabra = true;
                }
            }
        }
        self.unir(out, inicio);
    }

    fn fonemas_en(&self, palabra: &str, previa: &str, _mayuscula: bool, out: &mut Vec<Seg>) {
        // «o jogo» y «eu jogo»: el verbo abre la vocal que el nombre cierra.
        let papel = if ANTE_VERBO.contains(&previa) {
            Papel::Verbo
        } else if ANTE_NOMBRE.contains(&previa) {
            Papel::Nombre
        } else {
            Papel::Dudoso
        };
        let inicio = out.len();
        if !self.lectura().map(|l| l.segun_papel(palabra, papel, out)).unwrap_or(false) {
            self.fonemas(palabra, out);
        } else {
            self.unir(out, inicio);
        }
        if palabra == "sede" && LA_SEDE.contains(&previa) {
            abrir(&mut out[inicio..]);
        }
        // En Portugal cambian las mismas palabras que en Brasil: «eu gosto», «o gosto».
        if let (true, false, Some(l)) = (self.lectura().is_none(), papel == Papel::Dudoso, lectura::pt_br()) {
            if l.otra(palabra).is_some() {
                let mut alla = Vec::new();
                if !l.segun_papel(palabra, papel, &mut alla) {
                    l.palabra(palabra, PROPIAS, &mut alla);
                }
                let suya = alla.iter().find(|s| s.acento == 1).map(|s| s.fon);
                if let (Some(suya), Some(s)) = (suya, out[inicio..].iter_mut().find(|s| s.acento == 1)) {
                    let pareja = |f: Fon| matches!(f, Fon::E | Fon::Ea) as u8 + 2 * matches!(f, Fon::O | Fon::Oa) as u8;
                    if pareja(suya) != 0 && pareja(suya) == pareja(s.fon) {
                        s.fon = suya;
                    }
                }
            }
        }
    }

    fn releer(&self, previa: &str, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        // «Sede social», «sede em Lisboa».
        if anterior == "sede" && SEDE_DE.contains(&actual) && !SED_DE_AGUA.contains(&previa) {
            let a = lectura::principio(segs, inicio);
            abrir(&mut segs[a..inicio]);
        }
        inicio
    }

    fn enlace(&self, anterior: &str, _actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        match self.lectura() {
            Some(l) => {
                let ini = l.debilitar(anterior, segs, lectura::principio(segs, inicio), inicio);
                // «as sugestões»: la «s» solo suena [z] ante vocal o consonante sonora.
                let sorda = segs.get(ini).map(|s| !crate::fonemas::datos(s.fon).sonora).unwrap_or(false);
                if ini > 0 && ini < segs.len() && segs[ini - 1].fon == Fon::Z && sorda {
                    segs[ini - 1].fon = Fon::S;
                }
                // «Outros apps», «dispositivos Bluetooth»: la palabra de fuera
                // no pasa por la lectura propia, que es la que enlaza.
                self.unir(segs, ini);
                ini
            }
            None => {
                self.unir(segs, inicio);
                inicio
            }
        }
    }

    fn atona(&self, palabra: &str) -> bool {
        self.lectura().is_none() && ATONAS.contains(&palabra)
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        INTERROGATIVAS.contains(&palabra)
    }

    fn al_preguntar(&self, palabra: &str, _abre: bool, segs: &mut [Seg]) {
        // «O que é isso?», «Que horas são?», «Qual é?»: van con su acento y, en
        // Brasil, «que» con la «e» de «quê».
        if self.lectura().is_some() && matches!(palabra, "que" | "quem" | "qual" | "quais") && segs.iter().all(|s| s.acento != 1) {
            if let Some(s) = segs.iter_mut().find(|s| s.fon.es_nucleo()) {
                if palabra == "que" && s.fon == Fon::I {
                    s.fon = Fon::E;
                }
                s.acento = 1;
            }
        }
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    fn genero_tras_numero(&self, palabra: &str) -> Option<bool> {
        crate::genero::portugues(palabra)
    }

    /// «Dois e meio», «três e um quarto».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        let parte = match (a, b) {
            (1, 2) => "meio",
            (1, 3) => "um terço",
            (2, 3) => "dois terços",
            (1, 4) => "um quarto",
            (3, 4) => "três quartos",
            _ => return None,
        };
        Some(format!("{} e {parte}", cardinal_pt(entero?, false, self.br)))
    }

    fn cardinal(&self, n: u64, femenino: bool) -> String {
        cardinal_pt(n, femenino, self.br)
    }

    fn ordinal(&self, n: u64, femenino: bool) -> Option<String> {
        if n == 0 || n > 1000 {
            return None;
        }
        let mut partes: Vec<String> = Vec::new();
        if n == 1000 {
            partes.push("milésimo".to_string());
        } else {
            let c = (n / 100) as usize;
            let d = ((n / 10) % 10) as usize;
            let u = (n % 10) as usize;
            if c > 0 {
                partes.push(ORD_CEN[c].to_string());
            }
            if d > 0 {
                partes.push(ORD_DEC[d].to_string());
            }
            if u > 0 {
                partes.push(ORD_UNI[u].to_string());
            }
        }
        if femenino {
            for p in partes.iter_mut() {
                if p.ends_with('o') {
                    p.pop();
                    p.push('a');
                }
            }
        }
        Some(partes.join(" "))
    }

    fn sufijo_ordinal(&self, resto: &[char]) -> Option<(usize, bool)> {
        match resto {
            ['º', ..] => Some((1, false)),
            ['ª', ..] => Some((1, true)),
            ['.', 'º', ..] => Some((2, false)),
            ['.', 'ª', ..] => Some((2, true)),
            _ => None,
        }
    }

    fn letra(&self, c: char) -> Option<String> {
        nombre_letra(c, self.br)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        let br = self.br;
        Some(match c {
            '.' => "ponto",
            ',' => "vírgula",
            ';' => "ponto e vírgula",
            ':' => "dois pontos",
            '-' => "hífen",
            '_' => "sublinhado",
            '/' => "barra",
            '\\' => "barra invertida",
            '|' => "barra vertical",
            '(' => "abre parênteses",
            ')' => "fecha parênteses",
            '[' => {
                if br {
                    "abre colchetes"
                } else {
                    "abre parênteses retos"
                }
            }
            ']' => {
                if br {
                    "fecha colchetes"
                } else {
                    "fecha parênteses retos"
                }
            }
            '{' => {
                if br {
                    "abre chaves"
                } else {
                    "abre chavetas"
                }
            }
            '}' => {
                if br {
                    "fecha chaves"
                } else {
                    "fecha chavetas"
                }
            }
            '<' => "menor que",
            '>' => "maior que",
            '=' => "igual",
            '+' => "mais",
            '*' => "asterisco",
            '#' => {
                if br {
                    "cerquilha"
                } else {
                    "cardinal"
                }
            }
            '%' => "por cento",
            '‰' => "por mil",
            '$' => {
                if br {
                    "cifrão"
                } else {
                    "dólar"
                }
            }
            '€' => "euro",
            '£' => "libra",
            '¥' => "iene",
            '¢' => {
                if br {
                    "centavo"
                } else {
                    "cêntimo"
                }
            }
            '&' => "e comercial",
            '@' => "arroba",
            '!' => "exclamação",
            '¡' => "exclamação invertida",
            '?' => "interrogação",
            '¿' => "interrogação invertida",
            '"' => "aspas",
            '\'' => "apóstrofo",
            '`' => "acento grave",
            '´' => "acento agudo",
            '^' => "circunflexo",
            '~' => "til",
            '¨' => "trema",
            '°' => "graus",
            'º' => "ordinal masculino",
            'ª' => "ordinal feminino",
            '×' => "vezes",
            '÷' => "dividido por",
            '±' => "mais ou menos",
            '−' => "menos",
            '½' => "meio",
            '¼' => "um quarto",
            '¾' => "três quartos",
            '²' => "ao quadrado",
            '³' => "ao cubo",
            '¹' => "sobrescrito um",
            '…' => "reticências",
            '—' => "travessão",
            '–' => "traço",
            '•' => "marcador",
            '·' => "ponto mediano",
            '§' => {
                if br {
                    "seção"
                } else {
                    "secção"
                }
            }
            '¶' => "parágrafo",
            '©' => "copyright",
            '®' => {
                if br {
                    "marca registrada"
                } else {
                    "marca registada"
                }
            }
            '™' => "marca comercial",
            'µ' => "micro",
            '«' => "abre aspas angulares",
            '»' => "fecha aspas angulares",
            '“' => "abre aspas",
            '”' => "fecha aspas",
            '‘' => "abre aspa simples",
            '’' => "fecha aspa simples",
            '←' => "seta para a esquerda",
            '→' => "seta para a direita",
            '↑' => "seta para cima",
            '↓' => "seta para baixo",
            '↔' => "seta para a esquerda e para a direita",
            '⇒' => "implica",
            '✓' | '✔' => "marca de verificação",
            '✗' | '✘' => "xis de marcação",
            '≠' => "diferente de",
            '≤' => "menor ou igual a",
            '≥' => "maior ou igual a",
            '≈' => "aproximadamente igual a",
            '∞' => "infinito",
            '√' => "raiz quadrada",
            'π' => "pi",
            '¬' => "negação",
            '¦' => "barra quebrada",
            '†' => "cruz",
            '‡' => "cruz dupla",
            '★' => "estrela preta",
            '☆' => "estrela branca",
            '■' => "quadrado preto",
            '□' => "quadrado branco",
            '●' => "círculo preto",
            '○' => "círculo branco",
            '▲' => "triângulo preto",
            '▼' => "triângulo preto invertido",
            '♪' => "nota musical",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        let br = self.br;
        Some(match a {
            "sr" => "senhor",
            "sra" => "senhora",
            "srta" => "senhorita",
            "srs" => "senhores",
            "sras" => "senhoras",
            "dr" => "doutor",
            "dra" => "doutora",
            "drs" => "doutores",
            "prof" => "professor",
            "profa" => "professora",
            "eng" => "engenheiro",
            "av" => "avenida",
            "etc" => "etcétera",
            "pág" | "pag" => "página",
            "págs" | "pags" | "pp" => "páginas",
            "núm" | "num" => "número",
            "tel" | "telef" => "telefone",
            "ex" => "exemplo",
            "aprox" => "aproximadamente",
            "máx" => "máximo",
            "mín" => "mínimo",
            "art" => "artigo",
            "cap" => "capítulo",
            "vol" => "volume",
            "dep" | "depto" | "dept" => "departamento",
            "ltda" | "lda" => "limitada",
            "cia" => "companhia",
            "obs" => "observação",
            "ref" => "referência",
            "fig" => "figura",
            "séc" => "século",
            "jr" => "júnior",
            "apto" | "apt" => "apartamento",
            "esq" => {
                if br {
                    "esquerda"
                } else {
                    "esquerdo"
                }
            }
            "dto" => "direito",
            "dir" => "direita",
            "exmo" => "excelentíssimo",
            "exma" => "excelentíssima",
            "sto" => "santo",
            "sta" => "santa",
            "gen" => "general",
            "cel" => "coronel",
            "pe" => "padre",
            "vs" => "versus",
            "p.ex" => "por exemplo",
            "a.c" => "antes de Cristo",
            "d.c" => "depois de Cristo",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        // En Brasil el día 1 se dice «primeiro».
        let d = if dia == 1 && self.br { "primeiro".to_string() } else { cardinal_pt(dia as u64, false, self.br) };
        let mut s = format!("{} de {}", d, MESES[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push_str(" de ");
            s.push_str(&cardinal_pt(a as u64, false, self.br));
        }
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        let mut t = cardinal_pt(h as u64, true, self.br);
        if m == 0 {
            t.push_str(if h == 1 { " hora" } else { " horas" });
        } else if m == 30 && s.is_none() {
            t.push_str(" e meia");
        } else if m == 1 {
            t.push_str(" e um minuto");
        } else {
            t.push_str(" e ");
            t.push_str(&cardinal_pt(m as u64, false, self.br));
        }
        if let Some(sg) = s {
            t.push_str(" e ");
            t.push_str(&cardinal_pt(sg as u64, false, self.br));
            t.push_str(if sg == 1 { " segundo" } else { " segundos" });
        }
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (cent, cents) = if self.br { ("centavo", "centavos") } else { ("cêntimo", "cêntimos") };
        let (uno, varios, fem, cent, cents) = match simbolo {
            '€' => ("euro", "euros", false, cent, cents),
            '$' => ("dólar", "dólares", false, cent, cents),
            '£' => ("libra", "libras", true, "péni", "pence"),
            '¥' => ("iene", "ienes", false, "", ""),
            _ => return None,
        };
        let centimos = centimos.filter(|&c| c > 0 && !cent.is_empty());
        if let (0, Some(c)) = (entero, centimos) {
            return Some(format!("{} {}", cardinal_pt(c as u64, false, self.br), if c == 1 { cent } else { cents }));
        }
        let mut s = cardinal_pt(entero, fem, self.br);
        // «um milhão de euros».
        if entero >= 1_000_000 && entero % 1_000_000 == 0 {
            s.push_str(" de");
        }
        s.push(' ');
        s.push_str(if entero == 1 { uno } else { varios });
        if let Some(c) = centimos {
            s.push_str(" e ");
            s.push_str(&cardinal_pt(c as u64, false, self.br));
            s.push(' ');
            s.push_str(if c == 1 { cent } else { cents });
        }
        Some(s)
    }
}

#[cfg(test)]
mod pruebas {
    use super::super::comprobar;
    use super::*;

    #[test]
    fn diccionario_ordenado() {
        for par in DICCIONARIO.windows(2) {
            assert!(par[0].0 < par[1].0, "diccionario desordenado o repetido: {} / {}", par[0].0, par[1].0);
        }
        for &(palabra, lectura) in DICCIONARIO {
            assert!(!palabra.is_empty() && palabra.chars().all(|c| c.is_alphabetic() && !c.is_uppercase()), "{palabra}");
            assert!(!lectura.is_empty(), "{palabra}: entrada vacía");
            let mut v = Vec::new();
            PT_PT.fonemas(palabra, &mut v);
            // Como mucho un acento principal por cada palabra de la reescritura.
            let palabras = v.iter().filter(|s| s.ini_palabra).count().max(1) + 1;
            assert!(!v.is_empty() && v.iter().filter(|s| s.acento == 1).count() <= palabras, "{palabra}");
        }
        assert!(buscar_dicc("mulher").is_some());
        assert!(buscar_dicc("nada").is_none());
    }

    #[test]
    fn brasil() {
        comprobar(&PT_BR, &[
            ("casa", "kˈaza"),
            ("falar", "falˈaɾ"),
            ("café", "kafˈɛ"),
            ("você", "vosˈe"),
            ("história", "istˈɔɾia"),
            ("dia", "dʒˈia"),
            ("saiu", "saˈiw"),
            ("juiz", "ʒwˈis"),
            ("rainha", "haˈiɲa"),
            ("país", "paˈis"),
            ("pais", "pˈajs"),
            ("jardim", "ʒaɾdʒˈĩ"),
            ("falam", "fˈalɑ̃ˌw"),
            ("homem", "ˈɔmɛ̃"),
            ("água", "ˈagwa"),
            ("quente", "kˈɛ̃tʃi"),
            ("guerra", "gˈɛha"),
            ("não", "nˈɑ̃ˌw"),
            ("mãe", "mˈɑ̃ˌj"),
            ("põe", "pˈɔ̃ˌj"),
            ("ações", "asˈɔ̃ˌjs"),
            ("irmã", "iɾmˈɑ̃"),
            ("bom", "bˈɔ̃"),
            ("muito", "mˈũˌjtu"),
            ("também", "tɑ̃bˈɛ̃"),
            ("rio", "hˈiu"),
            ("campo", "kˈɑ̃pu"),
            ("ainda", "aˈĩda"),
            ("filho", "fˈiʎu"),
            ("ninho", "nˈiɲu"),
            ("chave", "ʃˈavi"),
            ("gente", "ʒˈɛ̃tʃi"),
            ("rosa", "hˈɔza"),
            ("carro", "kˈahu"),
            ("caro", "kˈaɾu"),
            ("mesmo", "mˈezmu"),
            ("tia", "tʃˈia"),
            ("advogado", "adʒivogˈadu"),
            ("internet", "ĩteɾnˈetʃi"),
            ("xícara", "ʃˈikaɾa"),
            ("exame", "ezˈami"),
            ("texto", "tˈestu"),
            ("táxi", "tˈakisi"),
            ("próximo", "pɾˈɔsimu"),
            ("lixo", "lˈiʃu"),
            ("ela", "ˈɛla"),
            ("ele", "ˈeli"),
            ("novos", "nˈɔvus"),
            ("porta", "pˈɔɾta"),
            ("papel", "papˈɛw"),
            ("mulher", "muʎˈɛɾ"),
            ("leite", "lˈejtʃi"),
            ("série", "sˈɛɾii"),
            ("área", "ˈaɾea"),
            ("s", "ˈɛsi"),
        ]);
    }

    #[test]
    fn portugal() {
        comprobar(&PT_PT, &[
            ("casa", "kˈazʌ"),
            ("falar", "fʌlˈaɾ"),
            ("café", "kʌfˈɛ"),
            ("você", "vɔsˈe"),
            ("história", "iʃtˈɔɾjʌ"),
            ("também", "tʌ̃mbˈẽj̃"),
            ("reunião", "riunjˈʌ̃w̃"),
            ("carro", "kˈaru"),
            ("caro", "kˈaɾu"),
            ("brasil", "bɾʌzˈiɫ"),
            ("mesmo", "mˈeʒmu"),
            ("portas", "pˈɔɾtʌʃ"),
            ("tia", "tˈiʌ"),
            ("de", "dɨ"),
            ("texto", "tˈeʃtu"),
            ("exceto", "iʃsˈɛtu"),
            ("piscina", "piʃsˈinʌ"),
            ("leite", "lˈejtɨ"),
            ("pequeno", "pɨkˈenu"),
            ("amigo", "ʌmˈigu"),
            ("bonito", "bunˈitu"),
            ("ação", "asˈʌ̃w̃"),
            ("para", "pʌɾʌ"),
            ("escola", "iʃkˈɔlʌ"),
            ("real", "riˈaɫ"),
            ("caráter", "kʌɾˈatɛɾ"),
            ("voltar", "vɔɫtˈaɾ"),
            ("junho", "ʒˈuɲu"),
            ("mãe", "mˈʌ̃j̃"),
            ("não", "nˈʌ̃w̃"),
            ("bom", "bˈõŋ"),
            ("campo", "kˈʌ̃mpu"),
            ("onde", "ˈõndɨ"),
            ("irmã", "iɾmˈʌ̃ŋ"),
            ("cidade", "sidˈadɨ"),
            ("muito", "mˈũj̃tu"),
            ("gente", "ʒˈẽntɨ"),
            ("filho", "fˈiʎu"),
            ("ninho", "nˈiɲu"),
            ("chave", "ʃˈavɨ"),
            ("pessoa", "pɨsˈoʌ"),
            ("ouro", "ˈoɾu"),
            ("mal", "mˈaɫ"),
        ]);
    }

    #[test]
    fn enlace_entre_palabras() {
        // La «s» final se sonoriza ante la vocal o la consonante sonora siguiente.
        let frase = |idioma: &Portugues, palabras: [&str; 2]| {
            let mut v = Vec::new();
            idioma.fonemas_en(palabras[0], "", false, &mut v);
            let antes = v.len();
            idioma.fonemas_en(palabras[1], palabras[0], false, &mut v);
            v[antes].ini_palabra = true;
            idioma.enlace(palabras[0], palabras[1], &mut v, antes);
            v.iter().map(|s| s.fon.afi()).collect::<String>()
        };
        assert_eq!(frase(&PT_BR, ["os", "amigos"]), "uzamigus");
        assert_eq!(frase(&PT_PT, ["os", "amigos"]), "uzʌmiguʃ");
        assert_eq!(frase(&PT_BR, ["os", "dedos"]), "uzdedus");
        assert_eq!(frase(&PT_PT, ["os", "dedos"]), "uʒdeduʃ");
        assert_eq!(frase(&PT_BR, ["os", "patos"]), "uspatus");
        assert_eq!(frase(&PT_PT, ["os", "patos"]), "uʃpatuʃ");
        // El verbo abre la vocal que el nombre cierra, y también se enlaza.
        assert_eq!(frase(&PT_BR, ["o", "jogo"]), "uʒogu");
        assert_eq!(frase(&PT_BR, ["eu", "jogo"]), "ewʒɔgu");
        assert_eq!(frase(&PT_BR, ["os", "jogos"]), "uzʒɔgus");
    }

    #[test]
    fn letras_y_siglas() {
        assert_eq!(PT_BR.letra('á').as_deref(), Some("á com acento agudo"));
        assert_eq!(PT_PT.letra('k').as_deref(), Some("capa"));
        assert_eq!(PT_BR.letra('ç').as_deref(), Some("cê cedilha"));
        for c in "abcdefghijklmnopqrstuvwxyzçáàâãéêíóôõúü".chars() {
            let n = PT_BR.letra(c).unwrap_or_default();
            assert!(!n.is_empty(), "letra sin nombre: {c}");
            let mut v = Vec::new();
            PT_BR.fonemas(&n, &mut v);
            assert!(!v.is_empty());
        }
    }

    #[test]
    fn cardinales() {
        let b = |n| PT_BR.cardinal(n, false);
        let p = |n| PT_PT.cardinal(n, false);
        assert_eq!(b(0), "zero");
        assert_eq!(b(1), "um");
        assert_eq!(PT_BR.cardinal(1, true), "uma");
        assert_eq!(PT_BR.cardinal(2, true), "duas");
        assert_eq!(b(16), "dezesseis");
        assert_eq!(p(16), "dezasseis");
        assert_eq!(b(19), "dezenove");
        assert_eq!(p(19), "dezanove");
        assert_eq!(b(21), "vinte e um");
        assert_eq!(b(100), "cem");
        assert_eq!(b(101), "cento e um");
        assert_eq!(b(200), "duzentos");
        assert_eq!(PT_BR.cardinal(222, true), "duzentas e vinte e duas");
        assert_eq!(b(1000), "mil");
        assert_eq!(b(1001), "mil e um");
        assert_eq!(b(1100), "mil e cem");
        assert_eq!(b(1234), "mil duzentos e trinta e quatro");
        assert_eq!(b(2026), "dois mil e vinte e seis");
        assert_eq!(PT_BR.cardinal(2000, true), "duas mil");
        assert_eq!(b(100_000), "cem mil");
        assert_eq!(b(1_000_000), "um milhão");
        assert_eq!(b(2_500_000), "dois milhões e quinhentos mil");
        assert_eq!(b(1_000_000_000), "um bilhão");
        assert_eq!(p(1_000_000_000), "mil milhões");
        assert_eq!(p(2_000_000_000), "dois mil milhões");
        assert_eq!(b(1_000_000_000_000), "um trilhão");
        assert_eq!(p(1_000_000_000_000), "um bilião");
        assert_eq!(b(1_000_000_000_000_000_000), "um quintilhão");
        assert_eq!(p(1_000_000_000_000_000_000), "um trilião");
        assert!(!b(u64::MAX).is_empty());
        assert!(!p(u64::MAX).is_empty());
        assert_eq!(PT_BR.cardinal_ante(1, true), "uma");
    }

    #[test]
    fn ordinales() {
        assert_eq!(PT_BR.ordinal(1, false).as_deref(), Some("primeiro"));
        assert_eq!(PT_BR.ordinal(1, true).as_deref(), Some("primeira"));
        assert_eq!(PT_BR.ordinal(3, true).as_deref(), Some("terceira"));
        assert_eq!(PT_BR.ordinal(12, false).as_deref(), Some("décimo segundo"));
        assert_eq!(PT_BR.ordinal(21, true).as_deref(), Some("vigésima primeira"));
        assert_eq!(PT_BR.ordinal(100, false).as_deref(), Some("centésimo"));
        assert_eq!(PT_BR.ordinal(1000, false).as_deref(), Some("milésimo"));
        assert_eq!(PT_BR.ordinal(0, false), None);
        assert_eq!(PT_BR.ordinal(1001, false), None);
        assert_eq!(PT_BR.sufijo_ordinal(&['º', ' ']), Some((1, false)));
        assert_eq!(PT_BR.sufijo_ordinal(&['.', 'ª']), Some((2, true)));
        assert_eq!(PT_BR.sufijo_ordinal(&['x']), None);
    }

    #[test]
    fn fechas_horas_monedas() {
        assert_eq!(PT_BR.fecha(12, 11, Some(2026)).as_deref(), Some("doze de novembro de dois mil e vinte e seis"));
        assert_eq!(PT_BR.fecha(1, 5, None).as_deref(), Some("primeiro de maio"));
        assert_eq!(PT_PT.fecha(1, 5, None).as_deref(), Some("um de maio"));
        assert_eq!(PT_BR.fecha(32, 1, None), None);
        assert_eq!(PT_BR.fecha(1, 13, None), None);
        assert_eq!(PT_BR.hora(10, 30, None), "dez e meia");
        assert_eq!(PT_BR.hora(10, 35, None), "dez e trinta e cinco");
        assert_eq!(PT_BR.hora(10, 0, None), "dez horas");
        assert_eq!(PT_BR.hora(1, 0, None), "uma hora");
        assert_eq!(PT_BR.hora(21, 15, Some(1)), "vinte e uma e quinze e um segundo");
        assert_eq!(PT_PT.moneda('€', 15, Some(50)).as_deref(), Some("quinze euros e cinquenta cêntimos"));
        assert_eq!(PT_BR.moneda('€', 15, Some(50)).as_deref(), Some("quinze euros e cinquenta centavos"));
        assert_eq!(PT_BR.moneda('$', 1, Some(1)).as_deref(), Some("um dólar e um centavo"));
        assert_eq!(PT_BR.moneda('£', 2, None).as_deref(), Some("duas libras"));
        assert_eq!(PT_BR.moneda('¥', 300, Some(0)).as_deref(), Some("trezentos ienes"));
        assert_eq!(PT_BR.moneda('€', 1_000_000, None).as_deref(), Some("um milhão de euros"));
        assert_eq!(PT_BR.moneda('?', 1, None), None);
        assert_eq!(crate::unidades::nombre("pt-BR", "km", true), Some(("quilômetros", false)));
        assert_eq!(crate::unidades::nombre("pt-PT", "km", false), Some(("quilómetro", false)));
        assert_eq!(crate::unidades::nombre("pt-BR", "h", true), Some(("horas", true)));
        assert_eq!(crate::unidades::nombre("pt-BR", "zz", true), None);
    }

    #[test]
    fn listas() {
        assert!(PT_PT.atona("de") && PT_PT.atona("que") && !PT_PT.atona("casa"));
        assert!(PT_BR.interrogativa("quem") && !PT_BR.interrogativa("casa"));
        assert_eq!(PT_BR.simbolo('#'), Some("cerquilha"));
        assert_eq!(PT_PT.simbolo('#'), Some("cardinal"));
        assert_eq!(PT_BR.abreviatura("dra"), Some("doutora"));
        assert_eq!(PT_BR.palabras().decimal, ',');
    }

    #[test]
    fn nada_provoca_panico() {
        let raras = [
            "", "'", "-", "--", "x", "xx", "q", "qu", "gu", "güe", "ão", "õ", "ãã", "nh", "lh", "ch", "rr", "ss", "m",
            "n", "mn", "nm", "ç", "h", "hh", "y", "w", "wy", "àà", "éé", "áéíóú", "iiii", "uuuu", "aeiou", "ieieie",
            "quququ", "xxxxx", "exex", "kkk", "bcdfg", "d'água", "guarda-chuva", "a-", "-a", "ñ", "ß", "æ", "ж",
            "日本", "é-", "muit", "muito", "ex", "tch", "tc", "ph", "th", "sc", "xc", "sç", "aos", "ao", "iu", "ui",
            "em", "ens", "am", "ns", "um", "ms", "trans", "transe", "s's", "ı", "İ", "ǆ",
        ];
        for idioma in [&PT_BR, &PT_PT] {
            for r in raras {
                let mut v = Vec::new();
                idioma.fonemas(r, &mut v);
            }
            // Todas las parejas y tríos de un alfabeto reducido.
            let alfabeto: Vec<char> = "aeiouãõáêmnsrlxqgchtdz".chars().collect();
            for &a in &alfabeto {
                for &b in &alfabeto {
                    for &c in &alfabeto {
                        let s: String = [a, b, c].iter().collect();
                        let mut v = Vec::new();
                        idioma.fonemas(&s, &mut v);
                        let s4: String = [a, b, c, a].iter().collect();
                        idioma.fonemas(&s4, &mut v);
                    }
                }
            }
            // Palabras muy largas.
            for base in ["a", "x", "qu", "ão", "nh", "tra", "b", "iu", "em"] {
                let larga = base.repeat(20_000);
                let mut v = Vec::new();
                idioma.fonemas(&larga, &mut v);
            }
            for n in [0u64, 1, 999, 1000, 1_000_000, u64::MAX] {
                let _ = idioma.cardinal(n, true);
                let _ = idioma.ordinal(n, true);
                let _ = idioma.moneda('€', n, Some(99));
            }
            let _ = idioma.hora(99, 99, Some(99));
            let _ = idioma.fecha(0, 0, Some(0));
        }
    }
}
