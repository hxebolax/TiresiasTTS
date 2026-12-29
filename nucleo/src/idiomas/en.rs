//! Inglés: de Estados Unidos (rótico) y del Reino Unido (no rótico).
//!
//! La ortografía inglesa es muy irregular: la lectura de cada palabra la
//! aprende el módulo `lectura` de una lista de palabras leídas, una por
//! variante. Aquí está lo que depende de la frase: las palabras con dos
//! lecturas («the record», «to record»), las formas débiles («to», «that») y los
//! enlaces, además de los números, las fechas y las letras.

use super::{emojis_en, Arranque, Idioma, Palabras, Puesta, TablaEmojis, Vecinas};
use crate::acustica::Rasgos;
use crate::fonemas::{DatosFon, Fon, Seg};
use crate::fuerza::{self, Fuerza};
use crate::lectura::{self, Lectura, Papel};
use crate::plantillas::{tipo, val, Juego, Plantilla, N_CTX};
use crate::tonos::{Clases, Tonos};

/// Plantillas acústicas de cada variante (véase `plantillas`).
static PLANTILLAS_US: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_en_US.bin"));
static PLANTILLAS_GB: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_en_GB.bin"));
/// Melodía aprendida y clases de palabras (véase `tonos`).
static TONOS_US: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_en_US.bin"));
static CLASES_US: Clases = Clases::nuevas(include_str!("../../datos/acentos_en_US.txt"), None);
static TONOS_GB: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_en_GB.bin"));
static CLASES_GB: Clases = Clases::nuevas(include_str!("../../datos/acentos_en_GB.txt"), None);

/// Plantillas del inglés, con tres detalles que la voz de referencia dice mal
/// y de los que se quejan quienes la usan a diario.
fn elegir(j: &Juego, fon: Fon, r: &[u8; N_CTX]) -> Option<Plantilla> {
    let es = |c: u8, f: Fon| c == f as u8;
    let mut r = *r;
    // «the law reads», «straw-yellow»: la vocal de «law» no es la de «or», y
    // sale 4 dB demasiado fuerte. Se dice como en «the law demands». (La
    // vocal larga británica usa el hueco de la nasal francesa.)
    let law = matches!(fon, Fon::Oa | Fon::On) && r[10] == 1 && (es(r[1], Fon::Ra) || es(r[1], Fon::J));
    if law {
        r[1] = Fon::D as u8;
        r[5] = tipo::OCL_SONORA;
        r[27] = 2;
    }
    let mut h = j.elegir(fon, &r)?;
    match fon {
        Fon::Oa | Fon::On if law => {
            for v in h[val::AV..val::AH].chunks_exact_mut(3) {
                v[1] = v[1].min(52);
                v[2] = v[2].min(51);
            }
        }
        // «Israeli», «misrate»: la «r» que viene detrás apaga la «s» y la «z».
        Fon::S | Fon::Z if es(r[1], Fon::Ra) => {
            for k in [val::FA, val::FB, val::F1M, val::F2M] {
                h[k + 3] = h[k + 3].max(4000);
            }
            h[val::F5] = h[val::F5].max(4300);
        }
        // «Iowa awaits»: dos vocales neutras seguidas junto a una «w» se
        // quedan con la resonancia de la «w». La segunda ya parte de donde
        // acaba la primera.
        Fon::Schwa if es(r[1], Fon::Schwa) && (es(r[0], Fon::W) || es(r[3], Fon::W)) => {
            h[val::FB + 1] = 1300;
            h[val::FB + 2] = 2450;
        }
        _ => {}
    }
    Some(h)
}

pub struct Ingles {
    codigo: &'static str,
    nombre: [&'static str; 2],
    /// Variante británica: no rótica, «lot» redondeada, «bath» con ɑː.
    gb: bool,
}

pub static EN_US: Ingles =
    Ingles { codigo: "en-US", nombre: ["Inglés (Estados Unidos)", "English (United States)"], gb: false };
pub static EN_GB: Ingles =
    Ingles { codigo: "en-GB", nombre: ["Inglés (Reino Unido)", "English (United Kingdom)"], gb: true };

static PALABRAS: Palabras = Palabras {
    menos: "minus",
    decimal_dicho: "point",
    decimal: '.',
    miles: ',',
    punto: "dot",
    barra: "slash",
    dos_puntos: "colon",
    guion: "dash",
    por_ciento: "percent",
    mayuscula: "cap",
    espacio: "space",
    tabulador: "tab",
    nueva_linea: "new line",
    simbolo: "symbol",
    veces: "times",
    muestra: "Hello, I am Tiresias, a voice designed for screen readers. How do I sound?",
};

// ------------------------------------------------------------------
// Letras
// ------------------------------------------------------------------

fn es_letra_vocal(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
}

/// Pasa a minúsculas ASCII: quita diacríticos y descarta lo que no sea letra
/// o apóstrofo.
fn normalizar(palabra: &str) -> String {
    let mut s = String::with_capacity(palabra.len());
    for c in palabra.chars() {
        let c = c.to_lowercase().next().unwrap_or(c);
        match c {
            'a'..='z' | '\'' => s.push(c),
            '’' => s.push('\''),
            'æ' => s.push_str("ae"),
            'œ' => s.push_str("oe"),
            'ß' => s.push_str("ss"),
            _ => {
                if let Some((base, _)) = super::diacritico(c) {
                    s.push(base);
                }
            }
        }
    }
    s
}

// ------------------------------------------------------------------
// Palabras función, números, fechas y horas
// ------------------------------------------------------------------

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "about", "after", "and", "at", "because", "before", "but", "by", "during", "for", "from", "in", "into", "of",
    "on", "or", "over", "since", "so", "then", "through", "to", "under", "until", "well", "with",
];

const INTERROGATIVAS: &[&str] = &[
    "who", "what", "when", "where", "why", "how", "which", "whose", "whom", "who's", "what's", "when's", "where's", "why's", "how's",
    "who're", "what're", "where're", "who'd", "what'd", "where'd", "why'd", "how'd", "who'll", "what'll", "where'll", "who've", "what've",
    "whatever", "whoever", "wherever",
];

/// Siglas frecuentes que coinciden con una palabra corriente o pronunciable.
const SIGLAS: &[&str] = &[
    "us", "am", "pm", "id", "pc", "tv", "uk", "eu", "ai", "ip", "ui", "usa", "usb", "url", "api", "ceo", "cpu", "gps",
    "dvd", "atm", "fbi", "cia", "sql", "ios", "css", "xml", "pdf", "html", "nvda", "sms", "vpn", "ssd", "lcd", "isp",
    "faq", "bbc", "nhs", "dna", "hiv", "ibm", "uri", "ocr", "tts", "http", "https", "utc", "gmt", "est",
    "pst", "cet", "ie", "eg", "os",
];

const UNIDADES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
];
const DECENAS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
const MESES: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];

fn hasta_99(n: u64, s: &mut String) {
    if n >= 100 {
        s.push_str(&cardinal_en(n, false));
    } else if n < 20 {
        s.push_str(UNIDADES[n as usize]);
    } else {
        s.push_str(DECENAS[(n / 10) as usize]);
        if n % 10 > 0 {
            s.push('-');
            s.push_str(UNIDADES[(n % 10) as usize]);
        }
    }
}

fn hasta_999(n: u64, gb: bool, s: &mut String) {
    let c = n / 100;
    let r = n % 100;
    if c > 0 {
        s.push_str(UNIDADES[c as usize]);
        s.push_str(" hundred");
        if r > 0 {
            s.push_str(if gb { " and " } else { " " });
        }
    }
    if r > 0 {
        hasta_99(r, s);
    }
}

fn cardinal_en(n: u64, gb: bool) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let mut s = String::new();
    let mut resto = n;
    const ESCALAS: [(u64, &str); 6] = [
        (1_000_000_000_000_000_000, "quintillion"),
        (1_000_000_000_000_000, "quadrillion"),
        (1_000_000_000_000, "trillion"),
        (1_000_000_000, "billion"),
        (1_000_000, "million"),
        (1_000, "thousand"),
    ];
    for (valor, nombre) in ESCALAS {
        let k = resto / valor;
        resto %= valor;
        if k == 0 {
            continue;
        }
        if !s.is_empty() {
            s.push(' ');
        }
        hasta_999(k, gb, &mut s);
        s.push(' ');
        s.push_str(nombre);
    }
    if resto > 0 {
        if !s.is_empty() {
            // Británico: «one thousand and five».
            s.push_str(if gb && resto < 100 { " and " } else { " " });
        }
        hasta_999(resto, gb, &mut s);
    }
    s
}

/// Convierte la última palabra de un cardinal en ordinal.
fn ordinal_en(n: u64, gb: bool) -> String {
    let card = cardinal_en(n, gb);
    let corte = card.rfind([' ', '-']).map(|p| p + 1).unwrap_or(0);
    let (cabeza, ultima) = card.split_at(corte);
    let ord = match ultima {
        "one" => "first".to_string(),
        "two" => "second".to_string(),
        "three" => "third".to_string(),
        "five" => "fifth".to_string(),
        "eight" => "eighth".to_string(),
        "nine" => "ninth".to_string(),
        "twelve" => "twelfth".to_string(),
        x if x.ends_with('y') => format!("{}ieth", &x[..x.len() - 1]),
        x => format!("{x}th"),
    };
    format!("{cabeza}{ord}")
}

/// Año leído de forma natural: «twenty twenty-six», «nineteen oh five».
fn anio_en(a: u32, gb: bool) -> String {
    if !(1000..10000).contains(&a) {
        return cardinal_en(a as u64, gb);
    }
    let (alto, bajo) = ((a / 100) as u64, (a % 100) as u64);
    let mut s = String::new();
    if a % 1000 == 0 {
        return cardinal_en(a as u64, gb);
    }
    if alto % 10 == 0 && bajo < 10 {
        // 2001–2009: «two thousand (and) one».
        return cardinal_en(a as u64, gb);
    }
    hasta_99(alto, &mut s);
    if bajo == 0 {
        s.push_str(" hundred");
    } else if bajo < 10 {
        s.push_str(" oh ");
        s.push_str(UNIDADES[bajo as usize]);
    } else {
        s.push(' ');
        hasta_99(bajo, &mut s);
    }
    s
}

fn letra_en(c: char) -> Option<String> {
    match c {
        // «a» sola es el artículo; como letra se escribe «ay».
        'a' => return Some("ay".to_string()),
        'b'..='z' => return Some(c.to_string()),
        'ñ' => return Some("n tilde".to_string()),
        'ç' => return Some("c cedilla".to_string()),
        'ß' => return Some("sharp s".to_string()),
        'æ' => return Some("ay e".to_string()),
        'œ' => return Some("o e".to_string()),
        'ø' => return Some("o slash".to_string()),
        'å' => return Some("ay ring".to_string()),
        _ => {}
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = letra_en(base)?;
    let m = match marca {
        1 => "acute",
        2 => "grave",
        3 => "circumflex",
        4 => "umlaut",
        5 => "tilde",
        6 => "cedilla",
        7 => "ring",
        8 => "caron",
        _ => crate::tipografia::nombre_marca("en", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

// ------------------------------------------------------------------
// Datos acústicos propios del inglés
// ------------------------------------------------------------------

// Lugares de articulación: F2 y F3 según la vocal vecina (u, o, a, e, i).
const LAB2: [f32; 5] = [920.0, 950.0, 1050.0, 1150.0, 1300.0];
const LAB3: [f32; 5] = [2150.0, 2200.0, 2250.0, 2250.0, 2400.0];
const ALV2: [f32; 5] = [1500.0, 1500.0, 1600.0, 1700.0, 1700.0];
const ALV3: [f32; 5] = [2550.0, 2550.0, 2600.0, 2650.0, 2650.0];
const VEL2: [f32; 5] = [1400.0, 1450.0, 1650.0, 1750.0, 1900.0];
const VEL3: [f32; 5] = [2200.0, 2250.0, 2300.0, 2300.0, 2400.0];
const PAL2: [f32; 5] = [1700.0, 1700.0, 1700.0, 1750.0, 1850.0];
const PAL3: [f32; 5] = [2400.0, 2400.0, 2400.0, 2450.0, 2600.0];
const DEN2: [f32; 5] = [1450.0, 1450.0, 1450.0, 1500.0, 1600.0];
const DEN3: [f32; 5] = [2600.0; 5];
/// Sin objetivo final: la vocal no se mueve.
const FIJA: [f32; 3] = [0.0; 3];

/// Pone objetivo tónico, átono y final, amplitud y duraciones de una vocal.
fn vocal(d: &mut DatosFon, f: [f32; 3], fa: [f32; 3], ff: [f32; 3], av: f32, dur: f32, min: f32) {
    d.f = f;
    d.fa = fa;
    d.ff = ff;
    d.av = av;
    d.dur = dur;
    d.min = min;
}

/// Pone el lugar de articulación de una consonante: F1 de llegada y de
/// salida, F2 y F3 según la vocal, arrastre y transiciones de entrada y salida.
fn lugar(d: &mut DatosFon, f1: f32, f2v: [f32; 5], f3v: [f32; 5], coart: f32, tr: f32, trs: f32) {
    d.f1 = [f1, f1];
    d.f2v = f2v;
    d.f3v = f3v;
    d.coart = coart;
    d.tr = tr;
    d.trs = trs;
}

/// Ajuste común a las dos variantes: consonantes y semivocales.
fn ajuste_comun(f: Fon, d: &mut DatosFon) {
    match f {
        // Semivocales: `fa` es el objetivo en ataque («yes», «wet») y `f`
        // el del segundo elemento de un diptongo («buy», «now»).
        Fon::J => {
            d.f = [400.0, 1900.0, 2400.0];
            d.fa = [300.0, 2030.0, 2750.0];
            d.f4 = 0.0;
            d.b = [0.0, 180.0, 350.0, 0.0];
            d.av = 51.0;
            d.dur = 55.0;
            d.min = 30.0;
        }
        Fon::W => {
            d.f = [500.0, 950.0, 2200.0];
            d.fa = [290.0, 725.0, 2200.0];
            d.f4 = 3300.0;
            d.b = [0.0, 80.0, 400.0, 0.0];
            d.av = 50.0;
            d.tr = 30.0;
            d.dur = 60.0;
            d.min = 30.0;
        }
        // Primer elemento de aɪ y aʊ.
        Fon::A => vocal(d, [750.0, 1250.0, 2430.0], [750.0, 1250.0, 2430.0], [735.0, 1330.0, 2420.0], 50.0, 90.0, 60.0),
        // ə átona; con acento solo aparece en el Reino Unido (ɜː).
        Fon::Schwa => vocal(d, [550.0, 1250.0, 2450.0], [450.0, 1350.0, 2500.0], FIJA, 53.0, 80.0, 35.0),
        // Oclusivas sordas: explosión y, si son finales, soplo.
        Fon::P => {
            lugar(d, 300.0, LAB2, LAB3, 0.25, 25.0, 30.0);
            d.af = 57.0;
            d.ab = 70.0;
            d.dur = 100.0;
            d.min = 80.0;
        }
        Fon::T => {
            lugar(d, 300.0, ALV2, ALV3, 0.1, 25.0, 35.0);
            d.f4 = 4000.0;
            d.af = 60.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 50.0];
            d.dur = 85.0;
            d.min = 78.0;
        }
        Fon::K => {
            lugar(d, 300.0, VEL2, VEL3, 0.1, 30.0, 35.0);
            d.af = 64.0;
            d.g = [0.0, 68.0, 60.0, 0.0, 0.0];
            d.dur = 100.0;
            d.min = 88.0;
        }
        // Oclusivas sonoras: cierre con muy poca voz y explosión.
        Fon::B => {
            lugar(d, 200.0, LAB2, LAB3, 0.25, 15.0, 25.0);
            d.av = 20.0;
            d.tl = 35.0;
            d.af = 56.0;
            d.ab = 70.0;
            d.dur = 80.0;
            d.min = 70.0;
        }
        Fon::D => {
            lugar(d, 200.0, ALV2, ALV3, 0.1, 25.0, 35.0);
            d.f4 = 4000.0;
            d.av = 20.0;
            d.tl = 35.0;
            d.af = 53.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 57.0];
            d.dur = 75.0;
            d.min = 62.0;
        }
        Fon::G => {
            lugar(d, 300.0, VEL2, VEL3, 0.1, 30.0, 40.0);
            d.av = 20.0;
            d.tl = 35.0;
            d.af = 58.0;
            d.g = [0.0, 68.0, 0.0, 0.0, 0.0];
            d.dur = 90.0;
            d.min = 75.0;
        }
        // Fricativas.
        Fon::F => {
            lugar(d, 400.0, LAB2, LAB3, 0.25, 25.0, 30.0);
            d.af = 57.0;
            d.g = [55.0, 55.0, 0.0, 0.0, 0.0];
            d.ab = 65.0;
            d.dur = 110.0;
            d.min = 72.0;
        }
        Fon::V => {
            lugar(d, 300.0, LAB2, LAB3, 0.25, 25.0, 40.0);
            d.av = 28.0;
            d.af = 60.0;
            d.ab = 60.0;
            d.dur = 80.0;
            d.min = 45.0;
        }
        Fon::Th => {
            lugar(d, 400.0, DEN2, DEN3, 0.1, 25.0, 40.0);
            d.f4 = 0.0;
            d.f5 = 0.0;
            d.af = 61.0;
            d.ab = 60.0;
            d.dur = 110.0;
            d.min = 60.0;
        }
        Fon::Dh => {
            lugar(d, 400.0, DEN2, DEN3, 0.1, 25.0, 30.0);
            d.f4 = 0.0;
            d.f5 = 0.0;
            d.av = 40.0;
            d.tl = 0.0;
            d.af = 50.0;
            d.ab = 70.0;
            d.dur = 50.0;
            d.min = 15.0;
        }
        Fon::S => {
            lugar(d, 300.0, ALV2, ALV3, 0.1, 25.0, 30.0);
            d.f4 = 4000.0;
            d.af = 67.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 50.0];
            d.ab = 0.0;
            d.dur = 110.0;
            d.min = 55.0;
        }
        Fon::Z => {
            lugar(d, 300.0, ALV2, ALV3, 0.1, 25.0, 40.0);
            d.f4 = 4000.0;
            // Voz débil: ante pausa la referencia la ensordece del todo.
            d.av = 20.0;
            d.af = 66.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.dur = 100.0;
            d.min = 50.0;
        }
        Fon::Sh => {
            lugar(d, 300.0, PAL2, PAL3, 0.1, 25.0, 40.0);
            d.af = 62.0;
            d.g = [0.0, 0.0, 62.0, 59.0, 0.0];
            d.dur = 140.0;
            d.min = 110.0;
        }
        Fon::Zh => {
            lugar(d, 300.0, PAL2, PAL3, 0.1, 25.0, 40.0);
            d.av = 42.0;
            d.af = 61.0;
            d.g = [0.0, 0.0, 62.0, 59.0, 0.0];
            d.dur = 105.0;
            d.min = 60.0;
        }
        Fon::H => {
            d.dur = 80.0;
            d.min = 70.0;
        }
        // Africadas: cierre y roce de ʃ.
        Fon::Ch => {
            lugar(d, 300.0, PAL2, PAL3, 0.1, 25.0, 40.0);
            d.af = 59.0;
            d.g = [0.0, 0.0, 62.0, 59.0, 0.0];
            d.dur = 150.0;
            d.min = 120.0;
        }
        Fon::Jh => {
            lugar(d, 300.0, PAL2, PAL3, 0.1, 30.0, 40.0);
            d.f1 = [200.0, 300.0];
            d.av = 0.0;
            d.tl = 0.0;
            d.af = 58.0;
            d.g = [0.0, 0.0, 62.0, 59.0, 0.0];
            d.dur = 120.0;
            d.min = 90.0;
        }
        // Nasales.
        Fon::M => {
            lugar(d, 300.0, LAB2, LAB3, 0.25, 20.0, 30.0);
            d.b = [0.0, 150.0, 105.0, 0.0];
            d.av = 50.0;
            d.dur = 100.0;
            d.min = 84.0;
        }
        Fon::N => {
            lugar(d, 200.0, ALV2, ALV3, 0.1, 25.0, 30.0);
            d.b = [0.0, 200.0, 90.0, 0.0];
            d.av = 48.0;
            d.dur = 68.0;
            d.min = 26.0;
        }
        Fon::Ng => {
            lugar(
                d,
                300.0,
                [1300.0, 1350.0, 1550.0, 1750.0, 1800.0],
                [2250.0, 2250.0, 2300.0, 2350.0, 2400.0],
                0.1,
                35.0,
                30.0,
            );
            d.b = [0.0, 150.0, 120.0, 0.0];
            d.av = 48.0;
            d.dur = 95.0;
            d.min = 51.0;
        }
        // Líquidas.
        Fon::L => {
            lugar(d, 300.0, [800.0, 800.0, 850.0, 925.0, 925.0], [3000.0; 5], 0.15, 45.0, 40.0);
            d.f4 = 0.0;
            d.b = [0.0; 4];
            d.av = 50.0;
            d.dur = 65.0;
            d.min = 40.0;
        }
        Fon::Lv => {
            lugar(d, 420.0, [800.0, 800.0, 800.0, 850.0, 850.0], [3000.0; 5], 0.3, 60.0, 40.0);
            d.f4 = 0.0;
            d.b = [0.0, 0.0, 400.0, 0.0];
            d.av = 50.0;
            d.dur = 66.0;
            d.min = 52.0;
        }
        Fon::Ra => {
            lugar(
                d,
                400.0,
                [1100.0, 1200.0, 1200.0, 1200.0, 1100.0],
                [1600.0, 1600.0, 1620.0, 1650.0, 1500.0],
                0.15,
                45.0,
                50.0,
            );
            d.f1 = [450.0, 450.0];
            d.f4 = 3300.0;
            d.f5 = 0.0;
            d.b = [0.0, 0.0, 250.0, 0.0];
            d.av = 51.0;
            d.dur = 70.0;
            d.min = 66.0;
        }
        _ => {}
    }
}

/// Ajuste del inglés de Estados Unidos.
fn ajuste_en_us(f: Fon, d: &mut DatosFon) {
    ajuste_comun(f, d);
    match f {
        Fon::I => vocal(d, [270.0, 2190.0, 2800.0], [270.0, 2120.0, 2800.0], FIJA, 55.0, 105.0, 50.0),
        Fon::Ih => vocal(d, [380.0, 1800.0, 2480.0], [400.0, 1700.0, 2500.0], [440.0, 1650.0, 2480.0], 57.0, 80.0, 40.0),
        Fon::Ea => vocal(d, [570.0, 1650.0, 2380.0], [570.0, 1650.0, 2430.0], [570.0, 1650.0, 2480.0], 54.0, 95.0, 45.0),
        Fon::Ae => vocal(d, [750.0, 1600.0, 2410.0], [750.0, 1620.0, 2410.0], [750.0, 1650.0, 2410.0], 49.0, 130.0, 60.0),
        Fon::Ah => vocal(d, [600.0, 1250.0, 2500.0], [600.0, 1300.0, 2500.0], [600.0, 1300.0, 2500.0], 54.0, 80.0, 40.0),
        Fon::Aa => vocal(d, [750.0, 1200.0, 2440.0], [750.0, 1200.0, 2440.0], FIJA, 50.0, 125.0, 60.0),
        Fon::Oa => vocal(d, [700.0, 1050.0, 2410.0], [700.0, 1050.0, 2410.0], FIJA, 52.0, 125.0, 60.0),
        Fon::U => vocal(d, [270.0, 1100.0, 2340.0], [270.0, 980.0, 2340.0], [270.0, 950.0, 2340.0], 59.0, 100.0, 50.0),
        Fon::Uh => vocal(d, [440.0, 950.0, 2300.0], [440.0, 1050.0, 2300.0], [440.0, 1150.0, 2300.0], 57.0, 70.0, 35.0),
        Fon::Er => vocal(d, [440.0, 1100.0, 1650.0], [440.0, 1250.0, 1650.0], [440.0, 1250.0, 1620.0], 54.0, 120.0, 60.0),
        Fon::E => vocal(d, [470.0, 1800.0, 2480.0], [410.0, 1900.0, 2480.0], [350.0, 2060.0, 2500.0], 55.0, 130.0, 55.0),
        Fon::O => vocal(d, [550.0, 1100.0, 2400.0], [475.0, 1000.0, 2400.0], [400.0, 850.0, 2400.0], 56.0, 125.0, 55.0),
        // Primer elemento de ɔɪ y vocal de «born».
        Fon::On => vocal(d, [465.0, 875.0, 2470.0], [465.0, 875.0, 2470.0], FIJA, 56.0, 103.0, 60.0),
        _ => {}
    }
}

/// Ajuste del inglés británico.
fn ajuste_en_gb(f: Fon, d: &mut DatosFon) {
    ajuste_comun(f, d);
    match f {
        Fon::I => vocal(d, [320.0, 2050.0, 2500.0], [320.0, 2150.0, 2500.0], [320.0, 2200.0, 2500.0], 55.0, 105.0, 50.0),
        Fon::Ih => vocal(d, [400.0, 1900.0, 2450.0], [370.0, 1800.0, 2500.0], FIJA, 57.0, 80.0, 40.0),
        Fon::Ea => vocal(d, [525.0, 1700.0, 2400.0], [525.0, 1700.0, 2400.0], FIJA, 54.0, 95.0, 45.0),
        Fon::Ae => vocal(d, [675.0, 1475.0, 2350.0], [675.0, 1475.0, 2350.0], FIJA, 50.0, 130.0, 60.0),
        Fon::Ah => vocal(d, [630.0, 1200.0, 2275.0], [630.0, 1200.0, 2275.0], FIJA, 54.0, 80.0, 40.0),
        // ɑː de «car» y «bath».
        Fon::Aa => vocal(d, [640.0, 1140.0, 2700.0], [640.0, 1110.0, 2700.0], [640.0, 1080.0, 2700.0], 52.0, 135.0, 60.0),
        // ɒ de «lot».
        Fon::Oa => vocal(d, [540.0, 1030.0, 2300.0], [560.0, 1000.0, 2300.0], [600.0, 970.0, 2300.0], 53.0, 85.0, 45.0),
        // ɔː de «law» y primer elemento de ɔɪ.
        Fon::On => vocal(d, [440.0, 750.0, 2600.0], [440.0, 750.0, 2600.0], FIJA, 52.0, 125.0, 60.0),
        Fon::U => vocal(d, [300.0, 1420.0, 2200.0], [300.0, 1360.0, 2200.0], [300.0, 1300.0, 2200.0], 57.0, 100.0, 50.0),
        Fon::Uh => vocal(d, [475.0, 1000.0, 2185.0], [475.0, 1000.0, 2185.0], FIJA, 57.0, 70.0, 35.0),
        // ɜː con acento, ə sin él.
        Fon::Schwa => vocal(d, [520.0, 1450.0, 2285.0], [450.0, 1350.0, 2500.0], FIJA, 54.0, 80.0, 35.0),
        Fon::E => vocal(d, [480.0, 1700.0, 2450.0], [410.0, 1850.0, 2450.0], [340.0, 2000.0, 2450.0], 55.0, 130.0, 55.0),
        Fon::O => vocal(d, [560.0, 1400.0, 2250.0], [455.0, 1340.0, 2175.0], [350.0, 1280.0, 2100.0], 55.0, 125.0, 55.0),
        Fon::A => vocal(d, [725.0, 1300.0, 2500.0], [725.0, 1300.0, 2500.0], FIJA, 52.0, 90.0, 60.0),
        Fon::J => {
            d.f = [410.0, 1780.0, 2250.0];
            d.fa = [300.0, 1860.0, 2400.0];
        }
        Fon::W => {
            d.f = [575.0, 1175.0, 2200.0];
        }
        // Ele clara ante vocal.
        Fon::L => {
            lugar(d, 270.0, [1300.0; 5], [2400.0; 5], 0.15, 20.0, 40.0);
        }
        Fon::Ra => {
            d.f1 = [250.0, 300.0];
            d.b = [0.0, 200.0, 120.0, 0.0];
        }
        _ => {}
    }
}

/// Nombres de las letras.
const LETRAS: [&str; 26] = [
    "e1", "b i1", "s i1", "d i1", "i1", "E1 f", "J i1", "e1 C", "Y1", "J e1", "k e1", "E1 l", "E1 m", "E1 n", "o1", "p i1",
    "k y u1", "a1 r", "E1 s", "t i1", "y u1", "v i1", "d H1 b x0 l y u2", "E1 k s", "w Y1", "z i1",
];

/// Letras que se llaman de otra manera en el Reino Unido.
fn letra_suelta(c: u8, gb: bool) -> &'static str {
    match c {
        b'r' if gb => "a1",
        b'z' if gb => "z E1 d",
        b'w' if gb => "d H1 b L0 y u2",
        _ => LETRAS[(c - b'a') as usize],
    }
}

/// Lecturas propias, que mandan sobre lo aprendido.
const PROPIAS: &[(&str, &str)] = &[
    ("asio", "e1 z i0 o0"),
    ("dos", "d a1 s"),
    ("gui", "g u1 i0"),
    ("imap", "Y1 m A2 p"),
    ("jpeg", "J e1 p E2 g"),
    ("json", "J e1 s x0 n"),
    ("nas", "n A1 s"),
    ("sapi", "s A1 p i0"),
    ("wasapi", "w A1 s x0 p i0"),
];

/// Tras estas palabras va un nombre o un adjetivo: «the use», «in use», «is live».
const ANTE_NOMBRE: &[&str] = &[
    "the", "a", "an", "this", "my", "your", "his", "her", "its", "our", "their", "no", "any", "some", "each", "every", "another", "other",
    "whose", "of", "in", "on", "at", "from", "with", "by", "about", "into", "onto", "per", "via", "as", "for", "is", "are", "was", "were",
    "be", "been", "being", "am", "it's", "isn't", "aren't", "wasn't", "very", "so", "too", "how", "more", "most", "less", "go", "going",
    "goes", "went", "get", "getting", "got", "stay", "new", "current", "last", "first", "next", "previous", "same", "out", "up", "one",
    "many", "few", "several", "both", "personal", "own", "single", "right", "good", "bad", "full", "daily",
];

/// Tras estas va un verbo: «to record», «you can project».
const ANTE_VERBO: &[&str] = &[
    "to", "you", "we", "i", "they", "he", "she", "it", "who", "will", "would", "can", "could", "should", "must", "may", "might", "shall",
    "cannot", "can't", "won't", "don't", "doesn't", "didn't", "couldn't", "wouldn't", "shouldn't", "do", "does", "did", "let's", "please",
    "i'll", "you'll", "we'll", "they'll", "it'll", "i'd", "you'd", "we'd", "always", "never", "automatically", "also", "either",
];

/// Lo que lleva detrás un verbo y no un nombre: «record the screen».
const TRAS_VERBO: &[&str] = &[
    "the", "a", "an", "these", "my", "your", "his", "its", "our", "their", "each", "every", "any", "it", "them", "yourself", "itself",
];

/// «live region», «live stream»: aquí es adjetivo.
const TRAS_LIVE: &[&str] = &[
    "region", "regions", "stream", "streams", "streaming", "chat", "chats", "tv", "broadcast", "broadcasts", "video", "videos", "audio",
    "caption", "captions", "captioning", "update", "updates", "music", "event", "events", "wallpaper", "wallpapers", "preview", "session",
    "sessions", "view", "photo", "photos", "search", "transcription", "transcribe", "text", "score", "scores", "news", "show", "shows",
    "radio", "map", "maps", "support", "feed", "feeds", "help", "activities", "activity", "translate", "translation", "location",
];

/// Tras estas palabras «read» es presente o infinitivo; si no, es participio
/// o pasado («was read», «mark as read», «3 messages read»).
const READ_PRESENTE: &[&str] = &[
    "and", "or", "the", "a", "not", "then", "only", "just", "now", "but", "cursor", "nvda", "that", "people", "users", "readers", "say",
];

/// Tras un sujeto, «read» es pasado: «he read», «I read it yesterday»...
const SUJETOS: &[&str] = &["i", "you", "we", "they", "he", "she", "it", "who"];

/// ...salvo que delante haya un auxiliar («did you read it?») o una
/// conjunción de las que llevan presente («if you read this»).
const AUXILIARES: &[&str] = &[
    "do", "does", "did", "can", "could", "will", "would", "should", "shall", "must", "may", "might", "let", "don't", "doesn't", "didn't",
    "can't", "won't", "couldn't", "wouldn't", "shouldn't",
];
const ANTE_PRESENTE: &[&str] = &["if", "when", "while", "as", "before", "until", "unless", "once", "how", "whenever", "whatever", "what", "that"];

/// «Lead pipes», «lead paint»: el metal.
const PLOMO: &[&str] = &[
    "pipe", "pipes", "paint", "paints", "poisoning", "acid", "pencil", "pencils", "weight", "weights", "shot", "solder", "crystal", "oxide",
    "levels", "exposure", "content",
];

/// Palabras de dos lecturas que se distinguen por la que llevan detrás.
fn por_la_siguiente(previa: &str, palabra: &str, actual: &str) -> Option<&'static str> {
    let tras_nombre = papel(previa) == Papel::Nombre;
    let de_alguien = matches!(actual, "my" | "your" | "his" | "her" | "our" | "their");
    Some(match palabra {
        "lead" if PLOMO.contains(&actual) && previa != "to" => "l E1 d",
        "bow" if !tras_nombre && (de_alguien || matches!(actual, "down" | "before" | "out" | "to")) => "b W1",
        "wound" if !tras_nombre && matches!(actual, "up" | "around" | "down" | "through" | "it" | "the" | "tightly") => "w W1 n d",
        "minute" if matches!(actual, "detail" | "details" | "amount" | "amounts" | "difference" | "differences" | "quantities" | "particles" | "changes" | "traces") => "m Y2 n u1 t",
        "content" if matches!(actual, "with" | "to") && matches!(previa, "is" | "are" | "was" | "were" | "not") => "k X0 n t E1 n t",
        // «Polish the shoes»; en otro caso, con mayúscula es el idioma.
        "polish" if de_alguien || matches!(actual, "the" | "it" | "and") && previa.is_empty() => "p a1 l X0 S",
        _ => return None,
    })
}

/// Y las que se distinguen por la que llevan delante.
fn por_la_anterior(previa: &str, palabra: &str, mayuscula: bool) -> Option<&'static str> {
    Some(match (palabra, previa) {
        ("polish", p) if mayuscula && !matches!(p, "nail" | "shoe" | "floor" | "furniture") => "p o1 l X0 S",
        ("resume", "my" | "your" | "his" | "her" | "our" | "their") => "r E1 z x0 m e2",
        ("content", "am" | "i'm" | "you're" | "we're" | "they're" | "he's" | "she's" | "be" | "feel" | "feels" | "felt" | "quite" | "perfectly" | "seem" | "seems") => {
            "k X0 n t E1 n t"
        }
        _ => return None,
    })
}

fn papel(previa: &str) -> Papel {
    if ANTE_VERBO.contains(&previa) {
        Papel::Verbo
    } else if ANTE_NOMBRE.contains(&previa) || previa.ends_with("'s") {
        Papel::Nombre
    } else {
        Papel::Dudoso
    }
}

/// ¿Se queda en un golpe breve la «t» o «d» que va detrás? «Right arrow», «start it», «didn't he».
fn da_golpe(f: Fon) -> bool {
    f.es_nucleo() || matches!(f, Fon::J | Fon::W | Fon::Ra)
}

/// ¿Puede ser un infinitivo lo que va tras «to»? Lo es todo lo que no es claramente otra cosa.
fn es_verbo(w: &str) -> bool {
    !(w.is_empty()
        || TRAS_THAT.contains(&w)
        || w.ends_with("ing")
        || TRAS_TO.contains(&w))
}

const TRAS_TO: &[&str] = &["them", "him", "me", "us", "such", "some", "any", "all", "being", "having", "each", "every", "no"];

/// Palabras ante las que «that» es conjunción.
const TRAS_THAT: &[&str] = &[
    "the", "a", "an", "this", "these", "those", "that", "it", "its", "he", "she", "we", "you", "they", "i", "his", "her", "my", "your",
    "our", "their", "yours", "hers", "ours", "theirs", "it's", "he's", "she's", "you're", "we're", "they're", "i'm", "i've", "you've",
    "we've", "they've", "i'll", "you'll", "he'll", "she'll", "we'll", "they'll", "myself", "yourself", "himself", "herself", "itself",
    "ourselves", "themselves", "anything", "anybody", "anyone", "everything", "everybody", "everyone", "nothing", "nobody", "not",
];

/// Participios que no acaban en «ed»; delante de ellos «have» es auxiliar.
const PARTICIPIOS: &[&str] = &[
    "been", "begun", "bent", "bitten", "bled", "blown", "born", "bought", "bred", "broken", "brought", "built", "caught",
    "chosen", "clung", "crept", "dealt", "done", "drawn", "dreamt", "driven", "drunk", "dug", "eaten", "fallen", "fed", "felt",
    "fled", "flown", "forgiven", "forgotten", "fought", "found", "frozen", "given", "gone", "got", "gotten", "grown", "had",
    "heard", "held", "hidden", "hung", "kept", "known", "laid", "lain", "leant", "leapt", "learnt", "led", "left", "lent",
    "lit", "lost", "made", "meant", "met", "mistaken", "outgrown", "overtaken", "paid", "proven", "rebuilt", "redone",
    "rewritten", "ridden", "risen", "run", "rung", "said", "seen", "sent", "sewn", "shaken", "shed", "shone", "shot", "shown",
    "shrunk", "shut", "slain", "slept", "slid", "spat", "sped", "spelt", "spent", "spilt", "spoken", "sprung", "spun", "stolen",
    "stood", "struck", "stuck", "stung", "stunk", "sung", "sunk", "swept", "swollen", "sworn", "swum", "swung", "taken",
    "taught", "thought", "thrown", "told", "torn", "understood", "undone", "wept", "withdrawn", "withstood", "woken", "won",
    "worn", "woven", "written",
];
/// Adverbios que caben entre el auxiliar y el participio.
const ENTRE_MEDIAS: &[&str] = &[
    "all", "already", "also", "always", "both", "even", "ever", "just", "never", "not", "now", "often", "only", "since", "so",
    "still", "then", "yet",
];
const SER: &[&str] = &["am", "are", "be", "been", "being", "is", "was", "were", "i'm", "he's", "she's", "it's", "we're", "you're", "they're", "that's"];

impl Ingles {
    fn lectura(&self) -> Option<&'static Lectura> {
        if self.gb {
            lectura::en_gb()
        } else {
            lectura::en_us()
        }
    }

    /// La palabra sin acento pero con la vocal que tiene cuando lo lleva: «look [æt] it».
    fn plena(&self, palabra: &str, v: &mut Vec<Seg>) {
        let Some(mut n) = self.lectura().and_then(|l| l.forma(palabra, true, true)) else { return };
        let (Some(&primero), Some(&ultimo)) = (v.first(), v.last()) else { return };
        match (ultimo.fon, n.last_mut()) {
            (Fon::R, Some(s)) => s.fon = Fon::R,
            (Fon::Ra, Some(s)) if s.fon != Fon::Ra => n.push(ultimo),
            _ => {}
        }
        for s in n.iter_mut() {
            (s.acento, s.contenido, s.tonal, s.lexica) = (0, primero.contenido, primero.tonal, primero.lexica);
        }
        n[0].ini_palabra = primero.ini_palabra;
        *v = n;
    }
}

/// Verbos ante los que el relativo «that» va débil en EE. UU.
const TRAS_RELATIVO: &[&str] =
    &["is", "are", "was", "were", "should", "have", "does", "do", "may", "might", "can", "cannot", "could", "would", "must", "will"];
/// Lo que sigue a «there» cuando no señala un sitio: «there is», «there are».
const HAY: &[&str] = &[
    "is", "are", "was", "were", "isn't", "aren't", "wasn't", "weren't", "will", "won't", "would", "has", "have", "had", "may", "might",
    "must", "should", "could", "can", "can't", "cannot",
];
/// Ante estas «from» no pierde la vocal.
const TRAS_FROM: &[&str] = &[
    "under", "over", "within", "without", "between", "among", "across", "around", "before", "after", "beyond", "beneath", "beside",
    "near", "up", "down", "in", "on", "at", "off", "out", "abroad", "then", "away", "about", "against", "along", "during", "since",
    "until", "through", "toward", "towards", "underneath", "now", "anywhere", "everywhere", "somewhere", "nowhere", "above", "below",
    "behind",
];

/// Clase de las palabras que pueden ser nombre o verbo («book», «text»), la
/// misma en las dos tablas.
const AMBIGUA: u8 = 1;
/// Estas suenan con acento, pero en la frase cuentan como débiles.
const BAJAS: &[&str] = &["didn't", "hadn't", "hasn't", "haven't", "isn't", "wasn't"];

/// ¿Es auxiliar el «have» que hay en `k`? Lo es ante un participio, quizá con
/// adverbios por medio, ante «not» y detrás de una palabra que pregunta.
fn es_auxiliar(c: &[Puesta], k: usize) -> bool {
    let sigue = c[k + 1..].iter().map(|p| p.palabra);
    let pregunta = k > 0 && matches!(c[k - 1].palabra, "who" | "what" | "where" | "when" | "why" | "how");
    let detras = sigue.clone().find(|w| !(ENTRE_MEDIAS.contains(w) || w.ends_with("ly")));
    pregunta || sigue.clone().next() == Some("not") || detras.is_some_and(|w| w.ends_with("ed") && w != "need" || PARTICIPIOS.contains(&w))
}

/// Lee una palabra en minúsculas, quizá con apóstrofo, con la lectura aprendida.
fn leer(l: &Lectura, w: &str, gb: bool, out: &mut Vec<Seg>) {
    let b = w.as_bytes();
    if !b.iter().any(|&c| es_letra_vocal(c)) || b.len() == 1 {
        // Una letra suelta o una palabra sin vocales («pdf», «html»): se deletrea.
        for (k, &c) in b.iter().filter(|c| c.is_ascii_lowercase()).enumerate() {
            let antes = out.len();
            l.segmentos(&l.escrito(letra_suelta(c, gb)), out);
            if k > 0 && antes < out.len() {
                out[antes].ini_palabra = true;
            }
        }
        return;
    }
    // «John's», «boss's»: la palabra y su «s», salvo las que se leen enteras («it's»).
    if let Some(base) = w.strip_suffix("'s") {
        if !base.is_empty() && !l.es_excepcion(w) {
            leer(l, base, gb, out);
            let s = match out.last().map(|s| s.fon) {
                Some(Fon::S | Fon::Z | Fon::Sh | Fon::Zh | Fon::Ch | Fon::Jh) => "X0 z",
                Some(Fon::P | Fon::T | Fon::K | Fon::F | Fon::Th | Fon::Tg) => "s",
                _ => "z",
            };
            l.segmentos(&l.escrito(s), out);
            return;
        }
    }
    l.palabra(w, PROPIAS, out);
}

impl Idioma for Ingles {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    /// En la británica, la voz de referencia solo sube las de sí o no.
    fn preguntas_suben(&self) -> bool {
        !self.gb
    }
    fn lectura_aprendida(&self) -> Option<&'static Lectura> {
        self.lectura()
    }
    fn abre_con_fuerza(&self, palabra: &str) -> bool {
        // Medidas una a una en la voz de referencia, entre 84 palabras átonas.
        matches!(palabra, "in" | "to" | "of" | "for" | "till" | "nor" | "some" | "can" | "there" | "that's")
    }

    fn fuerza(&self) -> Option<&'static Fuerza> {
        if self.gb { fuerza::en_gb() } else { fuerza::en_us() }
    }
    fn clases(&self) -> Option<&'static Clases> {
        Some(if self.gb { &CLASES_GB } else { &CLASES_US })
    }

    fn une_las_jorobas(&self) -> bool {
        true
    }

    fn rasgos(&self) -> Rasgos {
        Rasgos {
            aspirar: true,
            paso_ms: 1.0,
            ajuste: Some(if self.gb { ajuste_en_gb } else { ajuste_en_us }),
            // Aspiración: unos 50–70 ms ante tónica; ante átona, unos 20 en
            // EE. UU. y casi lo mismo que ante tónica en el Reino Unido.
            vot: [60.0, if self.gb { 50.0 } else { 20.0 }],
            final_tonica: [2.7, 2.3, 2.0],
            final_atona: 1.1,
            proporcion: [1.0, 0.6, 0.3],
            final_consonante: 1.8,
            // La oclusiva sorda final se suelta con un soplo largo.
            soplo_final: if self.gb { 50.0 } else { 80.0 },
            deslizada_final: 2.0,
            // «dog»: tras la explosión queda voz y soplo; «is»: la z final se ensordece;
            // «big» dura más que «bit»; solo la «s» sube y baja de nivel.
            soplo_final_sonora: 130.0,
            ensordecer_final: true,
            ante_sonora: 1.4,
            arco_sibilantes: false,
            caida_final_fricativa: 3.0,
            // Melodía y ritmo ajustados con medidas propias de cada variante.
            tonos: Some(if self.gb { &TONOS_GB } else { &TONOS_US }),
            plantillas: Some(if self.gb { &PLANTILLAS_GB } else { &PLANTILLAS_US }),
            colas: crate::colas::de(if self.gb { "en-GB" } else { "en-US" }),
            elegir,
            ..Rasgos::default()
        }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        emojis_en()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        let w = normalizar(palabra);
        // Los guiones interiores separan palabras.
        let mut primera = true;
        for parte in w.split(|c: char| !(c.is_ascii_lowercase() || c == '\'')) {
            let parte = parte.trim_matches('\'');
            if parte.is_empty() {
                continue;
            }
            let antes = out.len();
            if let Some(l) = self.lectura() {
                leer(l, parte, self.gb, out);
            }
            if !primera {
                if let Some(s) = out.get_mut(antes) {
                    s.ini_palabra = true;
                }
            }
            primera = false;
        }
    }

    fn fonemas_en(&self, palabra: &str, previa: &str, mayuscula: bool, out: &mut Vec<Seg>) {
        let Some(l) = self.lectura() else { return self.fonemas(palabra, out) };
        if let Some(s) = por_la_anterior(previa, palabra, mayuscula) {
            return l.segmentos(&l.escrito(s), out);
        }
        let papel = match (palabra, previa) {
            // Aquí la segunda lectura es la del participio y el pasado.
            ("read", "") => Papel::Verbo,
            ("read", p) if SUJETOS.contains(&p) => Papel::Nombre,
            ("read", p) if ANTE_VERBO.contains(&p) || READ_PRESENTE.contains(&p) => Papel::Verbo,
            ("read", _) => Papel::Nombre,
            _ => papel(previa),
        };
        if !l.segun_papel(palabra, papel, out) {
            self.fonemas(palabra, out);
        }
    }

    fn releer(&self, previa: &str, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        let Some(l) = self.lectura() else { return inicio };
        if let Some(s) = por_la_siguiente(previa, anterior, actual) {
            return l.cambiar(&l.escrito(s), segs, lectura::principio(segs, inicio), inicio);
        }
        let Some((tipo, otra)) = l.otra(anterior) else { return inicio };
        if papel(previa) != Papel::Dudoso {
            return inicio;
        }
        let cambia = match tipo {
            0 => TRAS_VERBO.contains(&actual),
            _ => match anterior {
                // «The use is limited», «lives of saints».
                "use" | "uses" | "lives" => matches!(actual, "of" | "is" | "are" | "was" | "were"),
                "close" => matches!(actual, "to" | "enough" | "by") && previa.is_empty(),
                "live" => TRAS_LIVE.contains(&actual),
                _ => false,
            },
        };
        if cambia {
            l.cambiar(otra, segs, lectura::principio(segs, inicio), inicio)
        } else {
            inicio
        }
    }

    fn enlazar_vecinas(&self, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        // «Did you read it?», «if you read this»: presente. «Take a bow».
        let otra = match v.actual {
            "read" if SUJETOS.contains(&v.anterior) => {
                let tercera = matches!(v.anterior, "he" | "she" | "it" | "who");
                (AUXILIARES.contains(&v.previa) || !tercera && ANTE_PRESENTE.contains(&v.previa)).then_some("r i1 d")
            }
            "bow" if v.anterior == "a" && matches!(v.previa, "take" | "took" | "takes" | "taking" | "with") => Some("b W1"),
            _ => None,
        };
        if let (Some(s), Some(l)) = (otra, self.lectura()) {
            let fin = segs.len();
            l.cambiar(&l.escrito(s), segs, inicio, fin);
        }
        self.enlace(v.anterior, v.actual, segs, inicio)
    }

    fn enlace(&self, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        let Some(l) = self.lectura() else { return inicio };
        let a = lectura::principio(segs, inicio);
        // «this» al abrir la frase y «on and off», «in and out» van con su acento.
        let fuerte = (a == 0 && !self.gb && anterior == "this")
            || (matches!(anterior, "on" | "in" | "off" | "up") && matches!(actual, "and" | "or"));
        let ini = if fuerte { inicio } else { l.debilitar(anterior, segs, a, inicio) };
        let Some(sig) = segs.get(ini).map(|s| s.fon) else { return ini };
        let vocal_de = |segs: &mut Vec<Seg>, f: Fon| {
            if let Some(s) = segs[a..ini].iter_mut().find(|s| s.fon.es_vocal()) {
                s.fon = f;
            }
        };
        match anterior {
            // Al abrir la frase conservan su vocal.
            "as" | "at" if a == 0 => vocal_de(segs, Fon::Ae),
            // «do not», «there is»: pierden el acento.
            "do" | "does" | "did" | "can" | "should" | "would" | "could" if actual == "not" => {
                segs[a..ini].iter_mut().for_each(|s| s.acento = if s.acento == 1 { 0 } else { s.acento });
            }
            "there" if matches!(actual, "is" | "are" | "was" | "were" | "will" | "has" | "have" | "isn't" | "aren't") => {
                segs[a..ini].iter_mut().for_each(|s| s.acento = 0);
                // En el Reino Unido, además, sin diptongo: «there are» [ðɛɹ ɑ].
                if let (true, Some(k)) = (self.gb, segs[a..ini].iter().position(|s| s.fon == Fon::Schwa)) {
                    segs.remove(a + k);
                    return ini - 1;
                }
            }
            _ => {}
        }
        // «to»: la vocal débil depende de la consonante que viene; ante otra
        // vocal débil («to a», «to enable») se queda en «u».
        if matches!(anterior, "to" | "into" | "onto") {
            let v = match sig {
                Fon::Schwa | Fon::Iu => Fon::U,
                // Estas aún no han perdido su acento: «to a friend» [tu ə].
                _ if matches!(actual, "a" | "an" | "us" | "our" | "as" | "at") => Fon::U,
                // En el Reino Unido, [tu] ante cualquier vocal: «to add».
                _ if self.gb => if sig.es_vocal() { Fon::U } else { Fon::Schwa },
                Fon::K | Fon::G | Fon::S | Fon::Z | Fon::T | Fon::D | Fon::J | Fon::N | Fon::Sh | Fon::Ch | Fon::Jh => Fon::Schwa,
                _ => Fon::Iu,
            };
            if let Some(s) = segs[..ini].last_mut() {
                s.fon = v;
            }
        }
        // En el Reino Unido la erre final escrita suena ante vocal, «error in»,
        // y también se mete tras «a» y «o» largas y la neutra: «law and order»,
        // «the idea of it», «the camera is on».
        let ultimo = segs[ini - 1].fon;
        let erre = anterior.ends_with('r') || anterior.ends_with("re");
        let metida = matches!(ultimo, Fon::On | Fon::Aa | Fon::Schwa) && !matches!(anterior, "the" | "a" | "to" | "into" | "onto" | "do" | "you" | "of" | "so");
        if self.gb && sig.es_vocal() && (erre && ultimo.es_vocal() || metida) {
            segs.insert(ini, Seg::nuevo(Fon::Ra));
            return ini + 1;
        }
        // En EE. UU. la «t» y la «d» finales tras vocal son un golpe breve
        // ante la vocal de la palabra siguiente: «right arrow», «mode on».
        if !self.gb && sig.es_vocal() && ini >= 2 && matches!(segs[ini - 1].fon, Fon::T | Fon::D) {
            let previo = segs[ini - 2].fon;
            if da_golpe(previo) {
                segs[ini - 1].fon = Fon::R;
            }
        }
        ini
    }

    fn remata(&self) -> bool {
        true
    }

    fn rematar(&self, c: &[Puesta], segs: &mut [Vec<Seg>], arranque: Arranque) -> Vec<usize> {
        let mut cambiadas = Vec::new();
        let w = |k: usize| c.get(k).map_or("", |p| p.palabra);
        for (k, p) in c.iter().enumerate() {
            let (antes, resto) = segs.split_at_mut(k);
            let sigue = resto.get(1).and_then(|v| v.first().copied());
            let (previa, v) = (antes.last_mut(), &mut resto[0]);
            if v.is_empty() {
                continue;
            }
            let viejos: Vec<(Fon, u8)> = v.iter().map(|s| (s.fon, s.acento)).collect();
            let n = v.len();
            let nucleo = v.iter().position(|s| s.fon.es_nucleo());
            let debil = p.fuerza == 0;
            match p.palabra {
                "have" | "has" | "had" => {
                    if let (true, Some(i)) = (debil, nucleo) {
                        v[i].fon = if es_auxiliar(c, k) { Fon::Schwa } else { Fon::Ae };
                    }
                    // «have to» [hæf tə].
                    if p.palabra == "have" && w(k + 1) == "to" && v[n - 1].fon == Fon::V {
                        v[n - 1].fon = Fon::F;
                    }
                }
                // «used to» [jˈust]; en «it is used to open files» es el verbo.
                "used" if w(k + 1) == "to" && n > 2 && !(k > 0 && SER.contains(&w(k - 1)) && es_verbo(w(k + 2))) => {
                    (v[n - 2].fon, v[n - 1].fon) = (Fon::S, Fon::T);
                }
                "supposed" if w(k + 1) == "to" && n > 2 && k > 0 && SER.contains(&w(k - 1)) && k + 2 < c.len() => {
                    (v[n - 2].fon, v[n - 1].fon) = (Fon::S, Fon::T);
                }
                // Entre dos débiles («I'm in the car») y ante el «it» del final
                // («look at it») estas no pierden la vocal.
                "in" | "at" | "for" if debil => {
                    let ante_it = w(k + 1) == "it" && k + 2 == c.len() && c[k + 1].fuerza < 2;
                    let entre = k > 0 && (c[k - 1].fuerza == 0 || BAJAS.contains(&w(k - 1))) && c.get(k + 1).is_some_and(|s| s.fuerza == 0);
                    let abre = k == 0 && c.len() > 2;
                    if ante_it || p.palabra != "for" && entre || p.palabra == "at" && abre {
                        self.plena(p.palabra, v);
                    } else if let (true, Some(i)) = (p.palabra != "for", nucleo) {
                        v[i].fon = if p.palabra == "in" { Fon::Iu } else { Fon::Schwa };
                    }
                }
                // «So can I», «neither was he».
                "am" | "can" | "was" | "will" if debil && k > 0 && matches!(w(k - 1), "so" | "neither" | "nor") => self.plena(p.palabra, v),
                // «I asked how old he was»: tras un pronombre fuerte, la vocal débil.
                "was" if !debil && k + 1 == c.len() && k > 0 && c[k - 1].fuerza > 0 && SUJETOS.contains(&w(k - 1)) => {
                    if let Some(i) = nucleo {
                        v[i].fon = Fon::Schwa;
                    }
                }
                // En el Reino Unido, «than we were» [wˈə] y «yes, they were» [wˈɜː].
                "were" if self.gb && p.fuerza == 1 => {
                    if let Some(i) = nucleo {
                        (v[i].fon, v[i].largo) = (Fon::Schwa, false);
                    }
                }
                // «That» conjunción («I think that you…») o relativo («the file
                // that was opened») es más débil que el demostrativo («is that right?»).
                "that" if debil => {
                    let nombre = |p: &Puesta| p.clase % 8 == 0 || p.clase == AMBIGUA;
                    // «The text that is shown»: así solo en EE. UU., y con estos verbos.
                    let relativo = !self.gb && k > 0 && nombre(&c[k - 1]) && TRAS_RELATIVO.contains(&w(k + 1));
                    // «He says that there is one», pero «is that there?».
                    let hay = w(k + 1) == "there" && HAY.contains(&w(k + 2));
                    if let Some(i) = nucleo {
                        v[i].fon = if TRAS_THAT.contains(&w(k + 1)) || relativo || hay { Fon::Schwa } else { Fon::Ae };
                    }
                }
                // Al abrir la oración, «And then…» [ænd]. Tras una coma, en EE. UU.
                // pierde la «d» y en el Reino Unido sigue débil.
                "and" if debil && k == 0 && c.len() > 1 && !(self.gb && arranque == Arranque::Coma) => {
                    if let Some(i) = nucleo {
                        v[i].fon = Fon::Ae;
                    }
                    if arranque != Arranque::Frase && n > 2 && v[n - 1].fon == Fon::D {
                        v.pop();
                    }
                }
                // «Or delete it» [ɔɹ]: al abrir la cláusula, con su vocal.
                "or" if debil && k == 0 && c.len() > 1 && !self.gb => self.plena(p.palabra, v),
                // «It works, as you can see»: en el Reino Unido, débil tras la coma.
                "as" if debil && k == 0 && self.gb && arranque == Arranque::Coma => {
                    if let Some(i) = nucleo {
                        v[i].fon = Fon::Schwa;
                    }
                }
                // «From anywhere», «from above»: ante un adverbio o una preposición.
                "from" if debil && k > 0 && TRAS_FROM.contains(&w(k + 1)) => self.plena(p.palabra, v),
                "it's" => {
                    if let Some(i) = nucleo {
                        v[i].fon = Fon::Ih;
                    }
                }
                // En el Reino Unido, débiles van sin diptongo: «we're here» [wɪ hɪə].
                "there" | "there's" | "they're" | "we're" | "where's" if self.gb && debil => {
                    if let Some(i) = v.iter().skip(2).position(|s| s.fon == Fon::Schwa) {
                        v.remove(i + 2);
                    }
                }
                // «To us» [tɨ ʌs], pero «to a friend» [tu ə].
                "to" if !self.gb && debil && k + 1 < c.len() => {
                    let al_it = w(k + 1) == "it" && k + 2 == c.len();
                    if let (Some(i), Some(s)) = (nucleo, sigue) {
                        if s.fon.es_vocal() {
                            let breve = c[k + 1].fuerza == 0 || matches!(s.fon, Fon::Schwa | Fon::Iu);
                            v[i].fon = if breve && !al_it { Fon::U } else { Fon::Iu };
                        }
                    }
                }
                // «It's for him»: con el acento de la frase, la vocal entera.
                "it" | "him" | "them" | "an" if p.fuerza == 2 => {
                    if let Some(i) = nucleo {
                        v[i].fon = match p.palabra {
                            "them" => Fon::Ea,
                            "an" => Fon::Ae,
                            _ => Fon::Ih,
                        };
                    }
                }
                _ => {}
            }
            if let (false, Some(previa)) = (self.gb, previa) {
                // En EE. UU. estas pierden la hache detrás de una «t» o «d» de
                // golpe: «did he» [dɪɾ i], «get him», «would have».
                let cae = match p.palabra {
                    "he" | "him" | "her" => p.fuerza < 2,
                    "his" => debil,
                    "have" | "has" | "had" => debil && v.get(1).is_some_and(|s| s.fon == Fon::Schwa),
                    _ => false,
                };
                let final_td = matches!(previa[..], [.., a, b] if matches!(b.fon, Fon::T | Fon::D) && da_golpe(a.fon));
                if cae && final_td && v[0].fon == Fon::H && v.len() > 1 {
                    let ini = v.remove(0).ini_palabra;
                    v[0].ini_palabra = ini;
                    if let Some(s) = previa.last_mut() {
                        s.fon = Fon::R;
                    }
                    cambiadas.push(k - 1);
                }
                // «Try to», «the way to go»: la «t» también es de golpe.
                if p.palabra == "to" && debil && v[0].fon == Fon::T {
                    let ultima = previa.iter().rev().find(|s| s.fon != Fon::J);
                    if ultima.is_some_and(|s| s.fon.es_vocal() && s.acento == 1) && v.get(1).is_some_and(|s| s.fon != Fon::U) {
                        v[0].fon = Fon::R;
                    }
                }
            }
            if v.len() != viejos.len() || v.iter().zip(&viejos).any(|(s, v)| (s.fon, s.acento) != *v) {
                cambiadas.push(k);
            }
        }
        cambiadas.sort_unstable();
        cambiadas.dedup();
        cambiadas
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

    fn cardinal(&self, n: u64, _femenino: bool) -> String {
        cardinal_en(n, self.gb)
    }

    /// «1995» es «nineteen ninety-five» y «1,995», «one thousand nine hundred…».
    fn cardinal_junto(&self, n: u64, _ante: Option<bool>) -> Option<String> {
        (1000..10_000).contains(&n).then(|| anio_en(n as u32, self.gb))
    }

    /// «Three point one four»; el cero es «oh» en EE. UU. y «zero» en el Reino Unido.
    fn decimales(&self, cifras: &[char]) -> Option<String> {
        let una = |c: &char| match c.to_digit(10)? {
            0 if !self.gb => Some("oh"),
            d => Some(UNIDADES[d as usize]),
        };
        cifras.iter().map(una).collect::<Option<Vec<_>>>().map(|v| v.join(" "))
    }

    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        if entero.is_none() && (a, b) == (24, 7) {
            return Some("twenty-four seven".to_string());
        }
        let nombre = match b {
            2 if a == 1 => "half",
            3 => "third",
            4 if self.gb => "quarter",
            4 => "fourth",
            8 => "eighth",
            16 => "sixteenth",
            _ => return None,
        };
        if a == 0 || a >= b {
            return None;
        }
        let uno = if b == 2 || entero.is_some() && !matches!(b, 8) || b == 4 && self.gb { "a" } else { "one" };
        let parte = if a == 1 { format!("{uno} {nombre}") } else { format!("{} {nombre}s", cardinal_en(a, self.gb)) };
        Some(match entero {
            Some(e) => format!("{} and {parte}", cardinal_en(e, self.gb)),
            None => parte,
        })
    }

    /// «The 1990s», «the 80s»: nineteen nineties, eighties. «The 737s», «two
    /// 5s», «404s»: el plural del número. Sin nada que lo indique, «60s» son
    /// segundos.
    fn con_sufijo(&self, cifras: &[char], resto: &[char], antes: &[char]) -> Option<(String, usize)> {
        let largo = match resto {
            ['s', ..] => 1,
            ['\'' | '’', 's', ..] => 2,
            _ => return None,
        };
        if resto.get(largo).is_some_and(|c| c.is_alphanumeric()) {
            return None;
        }
        let n: u32 = cifras.iter().collect::<String>().parse().ok()?;
        let previa: String = antes.iter().rev().skip_while(|c| **c == ' ' || **c == '-').take_while(|c| c.is_alphabetic()).collect();
        let previa: String = previa.chars().rev().collect::<String>().to_lowercase();
        let decada = match cifras.len() {
            4 => (1100..=2090).contains(&n),
            2 => n >= 20 && (matches!(antes.last(), Some('\'' | '’' | '‘')) || matches!(previa.as_str(), "the" | "early" | "late" | "mid" | "their" | "his" | "her" | "my" | "your")),
            _ => false,
        };
        let en_plural = |base: String| match base.chars().last() {
            Some('y') => format!("{}ies", &base[..base.len() - 1]),
            Some('x') => format!("{base}es"),
            _ => format!("{base}s"),
        };
        if n % 10 == 0 && decada {
            return Some((en_plural(if cifras.len() == 4 { anio_en(n, self.gb) } else { cardinal_en(n as u64, self.gb) }), largo));
        }
        // Tras una coma o un punto de decimales, o tras una palabra que habla
        // de tiempo («wait 300s», «every 5s»), son segundos.
        let decimal = matches!(antes, [.., d, '.' | ',' | ':'] if d.is_ascii_digit());
        let de_tiempo = matches!(
            previa.as_str(),
            "in" | "for" | "after" | "every" | "within" | "took" | "takes" | "take" | "wait" | "waited" | "sleep" | "timeout" | "than"
                | "about" | "around" | "over" | "under" | "last" | "lasts" | "lasted" | "per" | "by"
        );
        if decimal || de_tiempo {
            return None;
        }
        // Es un plural tras un determinante o una cantidad, ante un verbo en
        // plural, pegado a una letra («A320s») o con tres cifras o más.
        let cuenta = matches!(
            previa.as_str(),
            "the" | "these" | "those" | "some" | "many" | "several" | "few" | "all" | "both" | "no" | "more" | "two" | "three" | "four"
                | "five" | "six" | "seven" | "eight" | "nine" | "ten" | "and" | "or" | "boeing" | "airbus"
        );
        let sigue: String = resto[largo..].iter().skip_while(|c| **c == ' ').take_while(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
        let verbo = matches!(sigue.as_str(), "are" | "were" | "have");
        let pegado = matches!(antes, [.., l] | [.., l, '-'] if l.is_alphabetic());
        (cuenta || verbo || pegado || cifras.len() >= 3).then(|| (en_plural(cardinal_en(n as u64, self.gb)), largo))
    }

    fn ordinal(&self, n: u64, _femenino: bool) -> Option<String> {
        if n == 0 {
            return None;
        }
        Some(ordinal_en(n, self.gb))
    }

    fn sufijo_ordinal(&self, resto: &[char]) -> Option<(usize, bool)> {
        match resto {
            ['s' | 'S', 't' | 'T', ..] | ['n' | 'N', 'd' | 'D', ..] | ['r' | 'R', 'd' | 'D', ..] | ['t' | 'T', 'h' | 'H', ..] => {
                Some((2, false))
            }
            _ => None,
        }
    }

    fn sigla(&self, palabra: &[char]) -> bool {
        let n = palabra.len();
        if n < 2 || !palabra.iter().all(|c| c.is_ascii_alphabetic()) {
            return crate::texto::sigla_generica(palabra);
        }
        let min: String = palabra.iter().map(|c| c.to_ascii_lowercase()).collect();
        if SIGLAS.contains(&min.as_str()) {
            return true;
        }
        match self.lectura().and_then(|l| l.corta(&min)) {
            Some(deletreada) => deletreada,
            None => n <= 3 || crate::texto::sigla_generica(palabra),
        }
    }

    fn letra(&self, c: char) -> Option<String> {
        letra_en(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "dot",
            ',' => "comma",
            ';' => "semicolon",
            ':' => "colon",
            '-' => "dash",
            '_' => "underscore",
            '/' => "slash",
            '\\' => "backslash",
            '|' => "vertical bar",
            '(' => "left paren",
            ')' => "right paren",
            '[' => "left bracket",
            ']' => "right bracket",
            '{' => "left brace",
            '}' => "right brace",
            '<' => "less than",
            '>' => "greater than",
            '=' => "equals",
            '+' => "plus",
            '*' => "star",
            '#' => {
                if self.gb {
                    "hash"
                } else {
                    "number"
                }
            }
            '%' => "percent",
            '‰' => "per mille",
            '$' => "dollar",
            '€' => "euro",
            '£' => "pound",
            '¥' => "yen",
            '¢' => "cent",
            '&' => "and",
            '@' => "at",
            '!' => {
                if self.gb {
                    "exclamation mark"
                } else {
                    "exclamation point"
                }
            }
            '¡' => "inverted exclamation mark",
            '?' => "question mark",
            '¿' => "inverted question mark",
            '"' => "quote",
            '\'' => "apostrophe",
            '`' => "backtick",
            '´' => "acute accent",
            '^' => "caret",
            '~' => "tilde",
            '¨' => "diaeresis",
            '°' => "degrees",
            'º' => "masculine ordinal",
            'ª' => "feminine ordinal",
            '×' => "times",
            '÷' => "divided by",
            '±' => "plus or minus",
            '−' => "minus",
            '½' => "one half",
            '¼' => "one quarter",
            '¾' => "three quarters",
            '²' => "squared",
            '³' => "cubed",
            '¹' => "superscript one",
            '…' => "ellipsis",
            '—' => "em dash",
            '–' => "en dash",
            '•' => "bullet",
            '·' => "middle dot",
            '§' => "section",
            '¶' => "paragraph",
            '©' => "copyright",
            '®' => "registered",
            '™' => "trademark",
            'µ' => "micro",
            '«' => "left angle quote",
            '»' => "right angle quote",
            '“' => "left quote",
            '”' => "right quote",
            '‘' => "left single quote",
            '’' => "right single quote",
            '←' => "left arrow",
            '→' => "right arrow",
            '↑' => "up arrow",
            '↓' => "down arrow",
            '↔' => "left right arrow",
            '⇒' => "implies",
            '✓' | '✔' => "check mark",
            '✗' | '✘' => "cross mark",
            '≠' => "not equal to",
            '≤' => "less than or equal to",
            '≥' => "greater than or equal to",
            '≈' => "approximately equal to",
            '∞' => "infinity",
            '√' => "square root",
            'π' => "pi",
            '¬' => "not sign",
            '¦' => "broken bar",
            '†' => "dagger",
            '‡' => "double dagger",
            '★' => "black star",
            '☆' => "white star",
            '■' => "black square",
            '□' => "white square",
            '●' => "black circle",
            '○' => "white circle",
            '▲' => "black triangle",
            '▼' => "black down triangle",
            '♪' => "musical note",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "mr" => "mister",
            "mrs" => "missis",
            "ms" => "miz",
            "dr" => "doctor",
            "prof" => "professor",
            "st" => "street",
            "ave" => "avenue",
            "rd" => "road",
            "blvd" => "boulevard",
            "etc" => "et cetera",
            "vs" => "versus",
            "e.g" | "eg" => "for example",
            "i.e" | "ie" => "that is",
            "inc" => "incorporated",
            "ltd" => "limited",
            "co" => "company",
            "corp" => "corporation",
            "no" => "number",
            "nos" => "numbers",
            "approx" => "approximately",
            "jr" => "junior",
            "sr" => "senior",
            "gen" => "general",
            "col" => "colonel",
            "capt" => "captain",
            "lt" => "lieutenant",
            "sgt" => "sergeant",
            "rev" => "reverend",
            "hon" => "honorable",
            "gov" => "governor",
            "pres" => "president",
            "dept" => "department",
            "est" => "established",
            "fig" => "figure",
            "vol" => "volume",
            "ch" => "chapter",
            "pp" => "pages",
            "ed" => "edition",
            "ref" => "reference",
            "tel" => "telephone",
            "ext" => "extension",
            "min" => "minimum",
            "max" => "maximum",
            "misc" => "miscellaneous",
            "jan" => "January",
            "feb" => "February",
            "mar" => "March",
            "apr" => "April",
            "jun" => "June",
            "jul" => "July",
            "aug" => "August",
            "sep" | "sept" => "September",
            "oct" => "October",
            "nov" => "November",
            "dec" => "December",
            "mon" => "Monday",
            "tue" | "tues" => "Tuesday",
            "wed" => "Wednesday",
            "thu" | "thur" | "thurs" => "Thursday",
            "fri" => "Friday",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let d = ordinal_en(dia as u64, self.gb);
        let m = MESES[(mes - 1) as usize];
        let mut s = if self.gb { format!("the {d} of {m}") } else { format!("{m} {d}") };
        if let Some(a) = anio {
            s.push(' ');
            s.push_str(&anio_en(a, self.gb));
        }
        Some(s)
    }

    fn mes_primero(&self) -> bool {
        !self.gb
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        let mut t = cardinal_en(h as u64, self.gb);
        if m == 0 {
            t.push_str(if h == 0 || h > 12 { " hundred hours" } else { " o'clock" });
        } else if m < 10 {
            t.push_str(" oh ");
            t.push_str(UNIDADES[m as usize]);
        } else {
            t.push(' ');
            hasta_99(m as u64, &mut t);
        }
        if let Some(sg) = s {
            t.push_str(" and ");
            t.push_str(&cardinal_en(sg as u64, self.gb));
            t.push_str(if sg == 1 { " second" } else { " seconds" });
        }
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (uno, varios, cent, cents) = match simbolo {
            '$' => ("dollar", "dollars", "cent", "cents"),
            '€' => ("euro", "euros", "cent", "cents"),
            '£' => ("pound", "pounds", "penny", "pence"),
            '¥' => ("yen", "yen", "", ""),
            _ => return None,
        };
        let c = centimos.unwrap_or(0);
        let con_cent = c > 0 && !cent.is_empty();
        let mut s = String::new();
        if entero > 0 || !con_cent {
            s.push_str(&cardinal_en(entero, self.gb));
            s.push(' ');
            s.push_str(if entero == 1 { uno } else { varios });
        }
        if con_cent {
            if !s.is_empty() {
                s.push_str(" and ");
            }
            s.push_str(&cardinal_en(c as u64, self.gb));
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
    fn palabras() {
        comprobar(&EN_US, &[
            ("the", "ðˈʌ"),
            ("button", "bˈʌʔn̩"),
            ("buttons", "bˈʌʔn̩z"),
            ("checked", "tʃˈɛkt"),
            ("boxes", "bˈɑksɨz"),
            ("making", "mˈekɪŋ"),
            ("stopped", "stˈɑpt"),
            ("user's", "jˈuzɝz"),
            ("hadn't", "hˈædn̩t"),
            ("checkboxes", "tʃˈɛkbˌɑksɨz"),
            ("unread", "ˌʌnɹˈɛd"),
            ("cat", "kˈæt"),
            ("night", "nˈaˌjt"),
            ("ship", "ʃˈɪp"),
            ("phone", "fˈon"),
            ("knot", "nˈɑt"),
            ("station", "stˈeʃɨn"),
            ("vision", "vˈɪʒən"),
            ("picture", "pˈɪktʃɝ"),
            ("ability", "əbˈɪlɨɾi"),
            ("information", "ˌɪnfɝmˈeʃɨn"),
            ("computer", "kəmpjˈuɾɝ"),
            ("keyboard", "kˈibˌɔɹd"),
            ("accessibility", "əksˌɛsɨbˈɪlɨɾi"),
            ("notebook", "nˈotbˌʊk"),
            ("desktop", "dˈɛsktˌɑp"),
        ]);
    }

    #[test]
    fn variantes() {
        comprobar(&EN_US, &[
            ("car", "kˈɑɹ"),
            ("water", "wˈɔɾɝ"),
            ("bath", "bˈæθ"),
            ("lot", "lˈɑt"),
            ("very", "vˈeɹi"),
            ("b", "bˈi"),
            ("r", "ˈɑɹ"),
            ("z", "zˈi"),
        ]);
        comprobar(&EN_GB, &[
            ("car", "kˈɑ"),
            ("water", "wˈɔtə"),
            ("bath", "bˈɑθ"),
            ("lot", "lˈɔt"),
            ("very", "vˈɛɹi"),
            ("schedule", "ʃˈɛdʒjˌul"),
            ("r", "ˈɑ"),
            ("z", "zˈɛd"),
            ("w", "dˈʌbəɫjˌu"),
        ]);
        // Una sola sílaba fuerte por palabra, y las palabras sin vocales, letra a letra.
        let seg = |w: &str| {
            let mut v = Vec::new();
            EN_US.fonemas(w, &mut v);
            v
        };
        for w in ["information", "computer", "keyboard", "accessibility", "unbelievable"] {
            assert_eq!(seg(w).iter().filter(|s| s.acento == 1).count(), 1, "{w}");
        }
        assert!(seg("pdf").iter().filter(|s| s.ini_palabra).count() == 2);
        assert_eq!(EN_US.letra('a').unwrap(), "ay");
        assert_eq!(EN_US.letra('é').unwrap(), "e acute");
        assert!(EN_US.interrogativa("what") && !EN_US.interrogativa("that"));
        assert!(EN_US.sigla(&['U', 'S', 'B']) && EN_US.sigla(&['U', 'S']) && !EN_US.sigla(&['A', 'N', 'D']));
        assert_eq!(EN_US.simbolo('#'), Some("number"));
        assert_eq!(EN_GB.simbolo('#'), Some("hash"));
        assert_eq!(EN_US.abreviatura("dr"), Some("doctor"));
        assert_eq!(crate::unidades::nombre("en-US", "km", true).unwrap().0, "kilometers");
    }

    #[test]
    fn cardinales() {
        assert_eq!(EN_US.cardinal(0, false), "zero");
        assert_eq!(EN_US.cardinal(21, false), "twenty-one");
        assert_eq!(EN_US.cardinal(123, false), "one hundred twenty-three");
        assert_eq!(EN_GB.cardinal(123, false), "one hundred and twenty-three");
        assert_eq!(EN_GB.cardinal(1005, false), "one thousand and five");
        assert_eq!(EN_US.cardinal(1_000_000, false), "one million");
        assert_eq!(EN_US.cardinal(2_500_300, false), "two million five hundred thousand three hundred");
        assert_eq!(EN_US.cardinal(1_000_000_000_000_000_000, false), "one quintillion");
        assert!(!EN_US.cardinal(u64::MAX, false).is_empty());
    }

    #[test]
    fn ordinales() {
        assert_eq!(EN_US.ordinal(1, false).unwrap(), "first");
        assert_eq!(EN_US.ordinal(2, false).unwrap(), "second");
        assert_eq!(EN_US.ordinal(3, false).unwrap(), "third");
        assert_eq!(EN_US.ordinal(12, false).unwrap(), "twelfth");
        assert_eq!(EN_US.ordinal(20, false).unwrap(), "twentieth");
        assert_eq!(EN_US.ordinal(21, false).unwrap(), "twenty-first");
        assert_eq!(EN_US.ordinal(100, false).unwrap(), "one hundredth");
        assert_eq!(EN_GB.ordinal(101, false).unwrap(), "one hundred and first");
        assert_eq!(EN_US.sufijo_ordinal(&['s', 't']), Some((2, false)));
        assert_eq!(EN_US.sufijo_ordinal(&['t', 'h', ' ']), Some((2, false)));
        assert_eq!(EN_US.sufijo_ordinal(&['x']), None);
    }

    #[test]
    fn fechas_horas_monedas() {
        assert_eq!(EN_US.fecha(12, 11, Some(2026)).unwrap(), "November twelfth twenty twenty-six");
        assert_eq!(EN_GB.fecha(12, 11, Some(2026)).unwrap(), "the twelfth of November twenty twenty-six");
        assert_eq!(EN_US.fecha(4, 7, Some(1999)).unwrap(), "July fourth nineteen ninety-nine");
        assert_eq!(EN_US.fecha(1, 1, Some(2000)).unwrap(), "January first two thousand");
        assert_eq!(EN_US.fecha(1, 1, Some(2005)).unwrap(), "January first two thousand five");
        assert_eq!(EN_US.fecha(1, 1, Some(1905)).unwrap(), "January first nineteen oh five");
        assert_eq!(EN_US.fecha(1, 1, Some(1900)).unwrap(), "January first nineteen hundred");
        assert!(EN_US.fecha(32, 1, None).is_none());
        assert!(EN_US.fecha(1, 13, None).is_none());
        assert!(EN_US.mes_primero() && !EN_GB.mes_primero());
        assert_eq!(EN_US.hora(10, 30, None), "ten thirty");
        assert_eq!(EN_US.hora(10, 0, None), "ten o'clock");
        assert_eq!(EN_US.hora(10, 5, None), "ten oh five");
        assert_eq!(EN_US.hora(10, 5, Some(1)), "ten oh five and one second");
        assert_eq!(EN_US.moneda('$', 5, Some(50)).unwrap(), "five dollars and fifty cents");
        assert_eq!(EN_US.moneda('$', 1, None).unwrap(), "one dollar");
        assert_eq!(EN_GB.moneda('£', 3, Some(1)).unwrap(), "three pounds and one penny");
        assert_eq!(EN_GB.moneda('£', 0, Some(99)).unwrap(), "ninety-nine pence");
        assert_eq!(EN_US.moneda('¥', 500, Some(0)).unwrap(), "five hundred yen");
        assert_eq!(EN_US.moneda('€', 2, Some(0)).unwrap(), "two euros");
        assert!(EN_US.moneda('x', 1, None).is_none());
    }

    #[test]
    fn nada_provoca_fallos() {
        let raras = [
            "", "'", "''", "-", "--", "a-", "-a", "'s", "s'", "o'", "'em", "rock'n'roll", "x", "q", "qq", "zzz", "y",
            "yy", "é", "ñandú", "naïve", "café", "straße", "ÆØÅ", "日本語", "e", "ee", "eee", "ue", "gh", "ough", "tion",
            "sion", "ture", "ed", "es", "ing", "ly", "er", "ary", "ory", "ity", "ify", "ic", "le", "re", "fer", "wh",
            "ng", "nge", "gue", "que", "qu", "ssion", "ssure", "ious", "ion", "ique", "ible", "able", "ive", "ine",
            "ice", "age", "igh", "ign", "ind", "ier", "iety", "ous", "our", "oo", "ow", "oll", "ost", "os", "ur", "ure",
            "uy", "ua", "ula", "mother-in-law", "don't", "isn't", "n't", "'t", "t'", "i'd've", "aaaaaaaaaaaaaaaaaaaa",
            "bcdfghjklmnpqrstvwxz", "supercalifragilisticexpialidocious", "a'b'c'd", "x-ray", "e-mail", "'''a'''",
        ];
        for idioma in [&EN_US, &EN_GB] {
            for w in raras {
                let mut v = Vec::new();
                idioma.fonemas(w, &mut v);
                let _ = idioma.atona(w);
                let c: Vec<char> = w.chars().collect();
                let _ = idioma.sigla(&c);
                let _ = idioma.sufijo_ordinal(&c);
                let _ = idioma.abreviatura(w);
                let _ = crate::unidades::nombre(idioma.codigo(), w, true);
            }
            // Todas las combinaciones de tres letras de un alfabeto reducido.
            let letras = b"aeiouyrstnglhwcqx'";
            for &a in letras {
                for &b in letras {
                    for &c in letras {
                        for cola in ["", "e", "ed", "ing", "s", "er", "ion", "y"] {
                            let w = format!("{}{}{}{}", a as char, b as char, c as char, cola);
                            let mut v = Vec::new();
                            idioma.fonemas(&w, &mut v);
                        }
                    }
                }
            }
            for n in [0u32, 1, 9, 10, 59, 99, 1000, u32::MAX] {
                let _ = idioma.hora(n, n, Some(n));
                let _ = idioma.fecha(n, n, Some(n));
                let _ = idioma.moneda('$', n as u64, Some(n));
                let _ = idioma.ordinal(n as u64, false);
            }
            for c in ['a', 'z', 'ñ', 'é', 'ø', '日', ' ', '\0'] {
                let _ = idioma.letra(c);
                let _ = idioma.simbolo(c);
            }
        }
    }

}
