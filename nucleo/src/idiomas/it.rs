//! Italiano (it-IT).
//!
//! La ortografía italiana no marca dónde cae el acento (salvo en las agudas) ni
//! si la «e» y la «o» son abiertas o cerradas ni si la «s» y la «z» son sonoras.
//! La lectura la aprende el módulo `lectura` de una lista de palabras leídas;
//! aquí están el apóstrofo («l'amico», «dell'acqua»), las palabras que cambian
//! según la frase, los números, las fechas y las letras.

use super::{Arranque, Idioma, Palabras, Puesta, TablaEmojis};
use crate::acustica::Rasgos;
use crate::fonemas::{DatosFon, Fon, Seg};
use crate::fuerza::{self, Fuerza};
use crate::lectura::{self, Lectura, Papel};
use crate::plantillas::Juego;
use crate::tonos::{Clases, Tonos};

/// Plantillas acústicas (véase `plantillas`).
static PLANTILLAS: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_it_IT.bin"));
/// Melodía aprendida y clases de palabras (véase `tonos`).
static TONOS: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_it_IT.bin"));
static CLASES: Clases = Clases::nuevas(include_str!("../../datos/acentos_it_IT.txt"), None);

// ---------------------------------------------------------------------------
// Acústica propia del italiano
// ---------------------------------------------------------------------------

// Lugares de articulación: F2 y F3 de la consonante según la vocal vecina.
// Los cinco nudos son los de `por_vocal` (F2 de 700, 900, 1375, 1750 y
// 2050 Hz). Parten de los objetivos medidos en la voz de referencia junto a
// u, o, a, e, i y están retocados para que la desviación con palabras y
// frases reales sea mínima. El primer nudo de las labiales queda alto a
// propósito: de ahí arranca una labial tras pausa, y la referencia la tiene
// desde el principio en el lugar de la vocal que sigue.
const LAB2: [f32; 5] = [1235.0, 885.0, 1020.0, 900.0, 1740.0];
const LAB3: [f32; 5] = [2235.0, 2185.0, 2335.0, 2040.0, 2320.0];
const LBV3: [f32; 5] = [2715.0, 2185.0, 2335.0, 2040.0, 2320.0];
const LBV2: [f32; 5] = [825.0, 875.0, 1120.0, 940.0, 1840.0];
const DEN2: [f32; 5] = [1650.0, 1430.0, 1705.0, 1710.0, 1890.0];
const DEN3: [f32; 5] = [2420.0, 2580.0, 2665.0, 2540.0, 2620.0];
const VEL2: [f32; 5] = [905.0, 995.0, 1640.0, 1770.0, 1950.0];
const VEL3: [f32; 5] = [1690.0, 2110.0, 2260.0, 2020.0, 2700.0];
const PAL2: [f32; 5] = [1825.0, 1575.0, 1800.0, 1800.0, 1980.0];
const PAL3: [f32; 5] = [2095.0, 2405.0, 2365.0, 2640.0, 2400.0];
const NY2: [f32; 5] = [2130.0, 1870.0, 2140.0, 1820.0, 2300.0];
const NY3: [f32; 5] = [2315.0, 2485.0, 2620.0, 2860.0, 3100.0];
const LY2: [f32; 5] = [2025.0, 1775.0, 2025.0, 1805.0, 2225.0];
const LY3: [f32; 5] = [2315.0, 2485.0, 2620.0, 2860.0, 3100.0];
const ELE2: [f32; 5] = [1165.0, 1235.0, 1440.0, 1450.0, 1690.0];
const ROT2: [f32; 5] = [1090.0, 1210.0, 1360.0, 1050.0, 1700.0];
const ROT3: [f32; 5] = [1660.0, 1540.0, 2115.0, 1830.0, 2350.0];
const ELE3: [f32; 5] = [2500.0, 2500.0, 2500.0, 2500.0, 2500.0];

/// Datos acústicos del italiano: vocales, lugares de articulación, fuentes y
/// duraciones medidos sobre la voz de referencia.
fn ajuste_it(f: Fon, d: &mut DatosFon) {
    match f {
        // Vocales: la «a» es muy abierta y algo más débil; «e» y «o»
        // cerradas quedan lejos de las abiertas.
        Fon::A => {
            d.f = [850.0, 1480.0, 2560.0];
            d.fa = [800.0, 1440.0, 2500.0];
            d.av = 48.5;
            d.dur = 120.0;
            d.min = 20.0;
        }
        Fon::E => {
            d.f = [450.0, 1910.0, 2540.0];
            d.fa = [450.0, 1950.0, 2700.0];
            d.av = 56.5;
            d.dur = 112.0;
            d.min = 20.0;
            d.ff = [450.0, 2075.0, 2700.0];
        }
        Fon::Ea => {
            d.f = [550.0, 1930.0, 2600.0];
            d.fa = [550.0, 1850.0, 2600.0];
            d.av = 55.5;
            d.dur = 105.0;
            d.min = 20.0;
        }
        Fon::I => {
            d.f = [270.0, 2170.0, 2810.0];
            d.fa = [270.0, 2120.0, 2750.0];
            d.av = 58.0;
            d.dur = 100.0;
            d.min = 20.0;
            d.ff = [270.0, 2200.0, 2820.0];
        }
        Fon::O => {
            d.f = [470.0, 950.0, 2500.0];
            d.fa = [485.0, 950.0, 2500.0];
            d.av = 56.5;
            d.dur = 115.0;
            d.min = 20.0;
        }
        Fon::Oa => {
            d.f = [600.0, 985.0, 2450.0];
            d.fa = [600.0, 1025.0, 2450.0];
            d.av = 53.5;
            d.dur = 110.0;
            d.min = 20.0;
        }
        Fon::U => {
            d.f = [280.0, 800.0, 2400.0];
            d.fa = [280.0, 800.0, 2400.0];
            d.av = 57.0;
            d.dur = 100.0;
            d.min = 20.0;
        }
        // Semivocales.
        Fon::J => {
            d.f = [250.0, 2050.0, 2650.0];
            d.fa = d.f;
            d.av = 53.0;
            d.dur = 45.0;
            d.min = 25.0;
        }
        Fon::W => {
            d.f = [350.0, 860.0, 2150.0];
            d.fa = d.f;
            d.av = 49.0;
            d.dur = 29.0;
            d.min = 0.0;
        }
        // Oclusivas.
        Fon::P => {
            d.f1 = [300.0, 300.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.af = 60.0;
            d.ab = 60.0;
            d.tr = 20.0;
            d.dur = 78.0;
            d.min = 0.0;
            d.coart = 0.40;
        }
        Fon::B => {
            d.f1 = [200.0, 200.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.av = 47.0;
            d.tl = 30.0;
            d.af = 60.0;
            d.ab = 60.0;
            d.tr = 20.0;
            d.dur = 78.0;
            d.min = 0.0;
            d.coart = 0.30;
        }
        Fon::T => {
            d.f1 = [300.0, 300.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 3800.0;
            d.af = 55.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 50.0];
            d.tr = 24.0;
            d.dur = 90.0;
            d.min = 0.0;
            d.coart = 0.20;
        }
        Fon::D => {
            d.f1 = [200.0, 200.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 3800.0;
            d.av = 47.0;
            d.tl = 30.0;
            d.af = 50.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 55.0];
            d.tr = 30.0;
            d.dur = 70.0;
            d.min = 0.0;
            d.coart = 0.20;
        }
        Fon::K => {
            d.f1 = [300.0, 300.0];
            d.f2v = VEL2;
            d.f3v = VEL3;
            d.f4 = 3700.0;
            d.af = 63.0;
            d.g = [0.0, 60.0, 0.0, 0.0, 0.0];
            d.tr = 14.0;
            d.dur = 92.0;
            d.min = 0.0;
        }
        Fon::G => {
            d.f1 = [300.0, 300.0];
            d.f2v = VEL2;
            d.f3v = VEL3;
            d.f4 = 3700.0;
            d.av = 47.0;
            d.tl = 30.0;
            d.af = 60.0;
            d.g = [0.0, 65.0, 0.0, 0.0, 0.0];
            d.tr = 20.0;
            d.dur = 90.0;
            d.min = 0.0;
        }
        // Fricativas.
        Fon::F => {
            d.f1 = [300.0, 300.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.af = 56.0;
            d.ab = 60.0;
            d.tr = 20.0;
            d.dur = 112.0;
            d.min = 40.0;
            d.coart = 0.30;
        }
        Fon::V => {
            d.f1 = [300.0, 300.0];
            d.f2v = LBV2;
            d.f3v = LBV3;
            d.b = [0.0, 95.0, 125.0, 0.0];
            d.av = 42.0;
            d.af = 56.0;
            d.ab = 60.0;
            d.tr = 26.0;
            d.dur = 80.0;
            d.min = 30.0;
        }
        Fon::S => {
            d.f1 = [300.0, 300.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 3800.0;
            d.af = 63.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.ab = 0.0;
            d.tr = 24.0;
            d.dur = 100.0;
            d.min = 40.0;
            d.coart = 0.20;
        }
        Fon::Z => {
            d.f1 = [300.0, 300.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 3800.0;
            d.av = 46.0;
            d.af = 65.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.ab = 0.0;
            d.tr = 30.0;
            d.dur = 100.0;
            d.min = 40.0;
        }
        Fon::Sh => {
            d.f1 = [300.0, 300.0];
            d.f2v = PAL2;
            d.f3v = PAL3;
            d.af = 58.0;
            d.g = [0.0, 56.0, 62.0, 62.0, 0.0];
            d.tr = 30.0;
            d.dur = 75.0;
            d.min = 40.0;
        }
        // Africadas.
        Fon::Ch => {
            d.f1 = [300.0, 300.0];
            d.f2v = PAL2;
            d.f3v = PAL3;
            d.af = 59.0;
            d.g = [0.0, 56.0, 62.0, 62.0, 0.0];
            d.tr = 25.0;
            d.dur = 160.0;
            d.min = 60.0;
            d.coart = 0.20;
        }
        Fon::Jh => {
            d.f1 = [200.0, 300.0];
            d.f2v = PAL2;
            d.f3v = PAL3;
            d.av = 47.0;
            d.tl = 30.0;
            d.af = 57.0;
            d.g = [0.0, 0.0, 62.0, 59.0, 0.0];
            d.tr = 25.0;
            d.dur = 131.0;
            d.min = 50.0;
            d.coart = 0.10;
        }
        Fon::Ts => {
            d.f1 = [300.0, 300.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 3800.0;
            d.af = 63.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.tr = 30.0;
            d.dur = 160.0;
            d.min = 60.0;
        }
        Fon::Dz => {
            d.f1 = [200.0, 300.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 3800.0;
            d.av = 47.0;
            d.tl = 30.0;
            d.af = 60.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.ab = 0.0;
            d.tr = 20.0;
            d.dur = 130.0;
            d.min = 50.0;
        }
        // Nasales y líquidas.
        Fon::M => {
            d.f1 = [300.0, 300.0];
            d.f2v = LAB2;
            d.f3v = LAB3;
            d.b = [120.0, 150.0, 105.0, 0.0];
            d.av = 53.0;
            d.tr = 25.0;
            d.dur = 75.0;
            d.min = 40.0;
            d.coart = 0.30;
        }
        Fon::N => {
            d.f1 = [300.0, 300.0];
            d.f2v = DEN2;
            d.f3v = DEN3;
            d.f4 = 3800.0;
            d.b = [99.0, 200.0, 82.0, 0.0];
            d.av = 48.5;
            d.tr = 25.0;
            d.dur = 55.0;
            d.min = 45.0;
            d.coart = 0.20;
        }
        Fon::Ng => {
            d.f1 = [250.0, 250.0];
            d.f2v = VEL2;
            d.f3v = VEL3;
            d.av = 47.0;
        }
        Fon::Ny => {
            d.f1 = [300.0, 300.0];
            d.f2v = NY2;
            d.f3v = NY3;
            d.b = [72.0, 0.0, 195.0, 0.0];
            d.av = 53.0;
            d.tl = 15.0;
            d.fnz = 450.0;
            d.tr = 45.0;
            d.dur = 60.0;
            d.min = 30.0;
        }
        Fon::L => {
            d.f1 = [320.0, 300.0];
            d.f2v = ELE2;
            d.f3v = ELE3;
            d.b = [79.0, 150.0, 99.0, 0.0];
            d.av = 53.0;
            d.tr = 15.0;
            d.trs = 25.0;
            d.dur = 45.0;
            d.min = 40.0;
            d.coart = 0.0;
        }
        Fon::Ly => {
            d.f1 = [300.0, 250.0];
            d.f2v = LY2;
            d.f3v = LY3;
            d.b = [79.0, 0.0, 0.0, 0.0];
            d.av = 51.0;
            d.tr = 45.0;
            d.trs = 30.0;
            d.dur = 80.0;
            d.min = 40.0;
        }
        Fon::R => {
            d.f2v = ROT2;
            d.f3v = ROT3;
            d.tr = 35.0;
            d.trs = 45.0;
            d.dur = 62.0;
            d.min = 30.0;
        }
        Fon::Rr => {
            d.f2v = ROT2;
            d.f3v = ROT3;
            d.tr = 35.0;
            d.trs = 45.0;
            d.dur = 100.0;
            d.min = 50.0;
        }
        _ => {}
    }
}


pub struct Italiano {
    codigo: &'static str,
    nombre: [&'static str; 2],
}

pub static IT_IT: Italiano = Italiano { codigo: "it-IT", nombre: ["Italiano", "Italian"] };

static PALABRAS: Palabras = Palabras {
    menos: "meno",
    decimal_dicho: "virgola",
    decimal: ',',
    miles: '.',
    punto: "punto",
    barra: "barra",
    dos_puntos: "due punti",
    guion: "trattino",
    por_ciento: "percento",
    mayuscula: "maiuscola",
    espacio: "spazio",
    tabulador: "tabulazione",
    nueva_linea: "nuova riga",
    simbolo: "simbolo",
    veces: "volte",
    muestra: "Ciao, sono Tiresias, una voce pensata per i lettori di schermo. Come mi senti?",
};

// ---------------------------------------------------------------------------
// Letras
// ---------------------------------------------------------------------------

/// Quita el acento gráfico de una vocal.
fn base(c: char) -> char {
    match c {
        'à' => 'a',
        'è' | 'é' => 'e',
        'ì' => 'i',
        'ò' | 'ó' => 'o',
        'ù' => 'u',
        _ => c,
    }
}

fn es_vocal(c: char) -> bool {
    matches!(base(c), 'a' | 'e' | 'i' | 'o' | 'u')
}

// ---------------------------------------------------------------------------
// Nombres de las letras
// ---------------------------------------------------------------------------

fn letra_it(c: char) -> Option<String> {
    let simple = match c {
        'a' => "a",
        'b' => "bi",
        'c' => "ci",
        'd' => "di",
        'e' => "e",
        'f' => "effe",
        'g' => "gi",
        'h' => "acca",
        'i' => "i",
        'j' => "i lunga",
        'k' => "cappa",
        'l' => "elle",
        'm' => "emme",
        'n' => "enne",
        'o' => "o",
        'p' => "pi",
        'q' => "cu",
        'r' => "erre",
        's' => "esse",
        't' => "ti",
        'u' => "u",
        'v' => "vu",
        'w' => "doppia vu",
        'x' => "ics",
        'y' => "ipsilon",
        'z' => "zeta",
        'ç' => "ci con cediglia",
        'ß' => "esse doppia tedesca",
        'æ' => "a e",
        'œ' => "o e",
        'ø' => "o barrata",
        'å' => "a con anello",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (b, marca) = super::diacritico(c)?;
    let nombre = letra_it(b)?;
    let m = match marca {
        1 => "con accento acuto",
        2 => "con accento grave",
        3 => "con accento circonflesso",
        4 => "con dieresi",
        5 => "con tilde",
        6 => "con cediglia",
        8 => "con pipetta",
        _ => crate::tipografia::nombre_marca("it", marca),
    };
    Some(format!("{nombre} {m}"))
}

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "a", "al", "allora", "con", "contro", "da", "dal", "del", "di", "e", "ed", "fino", "fra", "in", "ma", "nel", "o",
    "per", "secondo", "senza", "sopra", "sotto", "su", "sul", "tra", "verso",
];

const INTERROGATIVAS: &[&str] = &[
    "chi", "che", "cosa", "come", "quando", "dove", "perché", "perchè", "perche", "quale", "quali", "qual", "quanto",
    "quanta", "quanti", "quante", "dov'è", "com'è", "cos'è", "qual'è", "dov'era", "com'era", "cos'era", "cos'ha",
];

// ---------------------------------------------------------------------------
// Números
// ---------------------------------------------------------------------------

const UNI: [&str; 20] = [
    "zero", "uno", "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove", "dieci", "undici", "dodici",
    "tredici", "quattordici", "quindici", "sedici", "diciassette", "diciotto", "diciannove",
];
const DEC: [&str; 10] = ["", "", "venti", "trenta", "quaranta", "cinquanta", "sessanta", "settanta", "ottanta", "novanta"];

/// 1..99 en una sola palabra, con las elisiones: «ventuno», «ventotto», «ventitré».
fn hasta_99(n: usize, s: &mut String) {
    if n < 20 {
        s.push_str(UNI[n]);
        return;
    }
    let d = DEC[(n / 10).min(9)];
    let u = n % 10;
    match u {
        0 => s.push_str(d),
        1 | 8 => {
            s.push_str(&d[..d.len() - 1]);
            s.push_str(UNI[u]);
        }
        3 => {
            s.push_str(d);
            s.push_str("tré");
        }
        _ => {
            s.push_str(d);
            s.push_str(UNI[u]);
        }
    }
}

/// 1..999: «duecento·trentuno», una sola palabra con el acento al final; del
/// diez al diecinueve van aparte («cento undici»).
fn hasta_999(n: u64, s: &mut String) {
    let c = ((n / 100) % 10) as usize;
    let r = (n % 100) as usize;
    if c > 0 {
        if c > 1 {
            s.push_str(UNI[c]);
        }
        s.push_str("cento");
        if r > 0 {
            s.push(if (10..20).contains(&r) { ' ' } else { '·' });
        }
    }
    if r > 0 {
        hasta_99(r, s);
    }
}

/// 1..999 999: «mille», «duemila», «ventitremila duecento».
fn hasta_millon(n: u64, s: &mut String) {
    let miles = n / 1000;
    let resto = n % 1000;
    if miles == 1 {
        s.push_str("mille");
    } else if miles > 1 {
        let mut t = String::new();
        hasta_999(miles, &mut t);
        s.push_str(&t.replace('é', "e"));
        s.push_str("mila");
    }
    if resto > 0 {
        if miles > 0 {
            s.push(' ');
        }
        hasta_999(resto, s);
    }
}

fn cardinal_it(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let mut s = String::new();
    let mut resto = n;
    const GRANDES: [(u64, &str, &str); 5] = [
        (1_000_000_000_000_000_000, "trilione", "trilioni"),
        (1_000_000_000_000_000, "biliardo", "biliardi"),
        (1_000_000_000_000, "bilione", "bilioni"),
        (1_000_000_000, "miliardo", "miliardi"),
        (1_000_000, "milione", "milioni"),
    ];
    for (valor, uno, varios) in GRANDES {
        let k = resto / valor;
        resto %= valor;
        if k == 0 {
            continue;
        }
        // «Un milione e duecentomila», «due miliardi e tre milioni».
        if !s.is_empty() {
            s.push_str(" e ");
        }
        if k == 1 {
            s.push_str("un ");
            s.push_str(uno);
        } else {
            hasta_999(k, &mut s);
            s.push(' ');
            s.push_str(varios);
        }
    }
    if resto > 0 {
        if !s.is_empty() {
            s.push_str(" e ");
        }
        hasta_millon(resto, &mut s);
    }
    s
}

const ORD: [&str; 11] =
    ["", "primo", "secondo", "terzo", "quarto", "quinto", "sesto", "settimo", "ottavo", "nono", "decimo"];

const MESES: [&str; 12] = [
    "gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre",
    "novembre", "dicembre",
];

/// Nombres de las letras, con los signos de la lectura aprendida.
const LETRAS: [&str; 26] = [
    "a1", "b i1", "C i1", "d i1", "e1", "E1 f f e0", "J i1", "a1 k k a0", "i1", "i0 l u1 n g a0", "k a1 p p a0", "E1 l l e0",
    "e1 m m e0", "E1 n n e0", "o1", "p i1", "k u1", "E1 R e0", "e1 s s e0", "t i1", "u1", "v u1", "d o1 p p y a0 v u1",
    "i1 k s", "i1 p s i0 l o0 n", "D E1 t a0",
];

/// Lecturas propias, que mandan sobre lo aprendido.
const PROPIAS: &[(&str, &str)] = &[
    ("ipsilon", "i1 p s i0 l o0 n"),
    // La moneda y el circuito son llanos; «accetta» es casi siempre el verbo.
    ("canton", "k a0 n t o1 n"),
    ("valuta", "v a0 l u1 t a0"),
    ("circuito", "C i0 r k u1 i0 t o0"),
    ("circuiti", "C i0 r k u1 i0 t i0"),
    ("accetta", "a0 C C E1 t t a0"),
    ("corregge", "k o0 R E1 J J e0"),
];

/// Tras estas palabras va un nombre: «la legge», «il mio collega».
const ANTE_NOMBRE: &[&str] = &[
    "il", "la", "lo", "un", "una", "uno", "del", "della", "al", "alla", "dal", "dalla", "nel", "nella", "sul", "sulla", "di", "per", "con",
    "mio", "mia", "tuo", "tua", "suo", "sua", "nostro", "nostra", "vostro", "vostra", "loro", "questo", "questa", "quel", "quella", "ogni",
    "nuovo", "nuova", "altro", "altra", "caro", "cara", "stesso", "stessa", "ex",
];

/// Tras estas, «seguito» es participio: «ha seguito», «viene seguito».
const TRAS_PARTICIPIO: &[&str] = &[
    "ho", "hai", "ha", "abbiamo", "avete", "hanno", "aveva", "avevo", "avevano", "aver", "avere", "è", "sono", "era", "essere", "stato",
    "viene", "va", "verrà", "sarà", "non", "più", "ben", "poco",
];

/// Palabras en «-an» y «-on» que de verdad son agudas, aunque parezcan inglesas.
const AGUDAS_EN_N: &[&str] = &[
    "taiwan", "kazakistan", "kirghizistan", "azerbaigian", "bhutan", "gabon", "biberon", "tagikistan", "turkmenistan", "uzbekistan",
    "ragion", "coupon", "papillon", "carillon", "futon", "pardon", "mignon", "maison", "ramadan", "gaston", "chaperon", "premaman",
    "elan", "manon", "pignon", "saigon", "kazan", "lisbon", "baton", "canton", "benetton", "sanson", "besson", "lyon", "dijon", "garçon",
    "joan", "ivan", "johan", "vuitton", "macron", "afghanistan", "pakistan", "daghestan", "kurdistan", "teheran", "sedan", "divan",
];

/// Nombres de fuera sin letras ni finales que los delaten.
const NOMBRES_EN_N: &[&str] = &[
    "sullivan", "donovan", "allan", "alan", "aidan", "ian", "adrian", "aaron", "brendan", "brendon", "bannon", "cameron", "christian", "cristian", "damian", "damon",
    "declan", "dorian", "dylan", "duncan", "eamon", "evan", "fabian", "florian", "gideon", "gordon", "julian", "landon", "leon", "lebron",
    "lennon", "lillian", "lilian", "marian", "marion", "marlon", "milan", "napoleon", "nolan", "norman", "oregon", "roman", "ronan",
    "sebastian", "shannon", "sheldon", "simon", "simeon", "stefan", "susan", "tristan", "vernon", "wimbledon", "avalon", "armageddon",
    "amazon", "poseidon", "satan", "sauron", "solomon", "titan", "demon", "dragon", "emoticon", "ocean", "indian", "european", "american",
    "cosmopolitan", "metropolitan", "urban", "human", "common", "salmon", "cartoon", "spartan", "pelican", "season", "person", "prison",
    "horizon", "million", "champion", "scorpion", "dungeon", "reunion", "vision", "mission", "television", "division", "extension",
    "mansion", "passion", "fashion", "version", "iron", "lemon", "melon", "silicon", "neon", "ultron", "tron", "electron",
];

/// Deja una palabra sin acento, y con él se van las vocales abiertas.
fn cerrar(segs: &mut [Seg]) {
    for s in segs.iter_mut() {
        s.acento = 0;
        s.fon = match s.fon {
            Fon::Ea => Fon::E,
            Fon::Oa => Fon::O,
            f => f,
        };
    }
}

/// «Johnson», «Anderson», «Manhattan»: los nombres ingleses en «-an» y «-on» se
/// acentúan al principio, con la vocal abierta. Cambia el acento final si lo hay.
fn nombre_ingles(palabra: &str, segs: &mut [Seg]) {
    let delator = |s: &&str| palabra.ends_with(*s);
    // La «h» de «Schiavon» es italiana.
    let hache = palabra.match_indices('h').any(|(k, _)| !(palabra[..k].ends_with(['c', 'g']) && palabra[k + 1..].starts_with(['i', 'e'])));
    let ingles = hache
        || palabra.contains(['k', 'w', 'y', 'j', 'x'])
        || ["son", "ton", "man", "gan", "tion"].iter().any(|s| delator(&s))
        || NOMBRES_EN_N.contains(&palabra);
    if !(palabra.ends_with("an") || palabra.ends_with("on")) || !ingles || palabra.len() < 4 || AGUDAS_EN_N.contains(&palabra) {
        return;
    }
    let nucleos: Vec<usize> = (0..segs.len()).filter(|&k| segs[k].fon.es_nucleo()).collect();
    let n = nucleos.len();
    if n < 2 || segs[nucleos[n - 1]].acento != 1 {
        return;
    }
    // «Hamilton», «Sullivan», «Jonathan»: esdrújulos.
    let esdrujulo = n == 3
        && (["son", "ton", "man", "gan", "van", "than", "eron"].iter().any(|s| delator(&s)) || matches!(palabra, "oregon" | "solomon" | "simeon"))
        && !matches!(palabra, "manhattan" | "johansson" | "southampton" | "macpherson");
    let k = if esdrujulo { nucleos[0] } else { nucleos[n - 2] };
    cerrar(segs);
    segs[k].acento = 1;
    segs[k].fon = match segs[k].fon {
        Fon::E => Fon::Ea,
        Fon::O => Fon::Oa,
        f => f,
    };
}

/// «Saprei», «verrei», «metterei»: el condicional acaba siempre en [ˈɛi].
fn condicional(palabra: &str, segs: &mut [Seg]) {
    if palabra.len() < 4 || !palabra.ends_with("rei") || NO_CONDICIONALES.contains(&palabra) {
        return;
    }
    let n = segs.len();
    if n > 2 && matches!(segs[n - 2].fon, Fon::E | Fon::Ea) && matches!(segs[n - 1].fon, Fon::I | Fon::J) {
        cerrar(segs);
        segs[n - 2].acento = 1;
        segs[n - 2].fon = Fon::Ea;
    }
}

/// Adjetivos y nombres en «-rei»; los demás son condicionales: «saprei», «verrei».
const NO_CONDICIONALES: &[&str] = &[
    "aerei", "cerei", "corporei", "incorporei", "epicurei", "eritrei", "nasorei", "nazarei", "nazorei", "parei", "portaerei", "procrei",
    "ricrei", "scultorei", "venerei", "marmorei", "arborei", "eterei", "funerei", "purpurei", "sulfurei", "terrei",
];

/// Demostrativos e indefinidos que hacen de pronombre ante una preposición o
/// una conjunción, y entonces llevan acento: «quello di ieri», «questo e quello».
const PRONOMBRES: &[&str] = &[
    "questo", "questa", "questi", "queste", "quello", "quella", "quelli", "quelle", "altro", "altra", "altri", "altre", "alcuni", "alcune",
    "una", "uno", "cui", "colui", "colei", "coloro", "ciò",
];
const TRAS_PRONOMBRE: &[&str] = &[
    "di", "del", "dello", "della", "dei", "degli", "delle", "a", "al", "allo", "alla", "ai", "agli", "alle", "da", "dal", "dallo", "dalla",
    "dai", "dagli", "dalle", "in", "nel", "nello", "nella", "nei", "negli", "nelle", "con", "su", "sul", "sullo", "sulla", "sui", "sugli",
    "sulle", "per", "tra", "fra", "e", "ed", "o", "od", "oppure", "ma", "se", "perché",
];

/// Lo que puede seguir a «legge» cuando es el verbo que abre la frase.
const LO_LEIDO: &[&str] = &[
    "il", "lo", "la", "i", "gli", "le", "un", "uno", "una", "ad", "ogni", "solo", "sempre", "tutto", "tutta", "tutti", "tutte", "questo",
    "questa", "bene", "male", "e", "molto", "poco", "più", "anche", "da", "dal", "dalla", "a",
];

/// Dónde está el acento escrito que no va al final («àncora», «prìncipi»,
/// «dèi») y la palabra sin él. Con más de una letra acentuada no es italiano.
fn tilde_interior(palabra: &str) -> Option<(usize, String)> {
    let mut marcadas = palabra.chars().enumerate().filter(|&(_, c)| es_vocal(c) && !c.is_ascii());
    let (k, _) = marcadas.next()?;
    if marcadas.next().is_some() || k + 1 == palabra.chars().count() {
        return None;
    }
    Some((k, palabra.chars().map(|c| if es_vocal(c) { base(c) } else { c }).collect()))
}

/// Lleva el acento de la palabra a la letra `k`, y con él su timbre: «pèsca»
/// (el melocotón) y «pésca». Devuelve `false` si esa letra no suena como vocal
/// al leerla sin acento («lampeggìo»).
fn acentuar_donde_dice(palabra: &str, k: usize, segs: &mut [Seg]) -> bool {
    let letras: Vec<char> = palabra.chars().collect();
    let suena = |c: char, f: Fon| match c {
        'a' => f == Fon::A,
        'e' => matches!(f, Fon::E | Fon::Ea),
        'i' => matches!(f, Fon::I | Fon::J),
        'o' => matches!(f, Fon::O | Fon::Oa),
        _ => matches!(f, Fon::U | Fon::W),
    };
    let mut fin = segs.len();
    for c in letras[k..].iter().rev().filter(|c| es_vocal(**c)).map(|c| base(*c)) {
        let Some(j) = segs[..fin].iter().rposition(|s| s.fon.es_vocal() || matches!(s.fon, Fon::J | Fon::W)) else { return false };
        if suena(c, segs[j].fon) {
            fin = j;
        } else if c != 'i' {
            // La «i» de «ciao» no suena; cualquier otra diferencia es que no casan.
            return false;
        }
    }
    if fin == segs.len() || !segs[fin].fon.es_vocal() || !suena(base(letras[k]), segs[fin].fon) {
        return false;
    }
    cerrar(segs);
    segs[fin].acento = 1;
    segs[fin].fon = match letras[k] {
        'è' => Fon::Ea,
        'ò' => Fon::Oa,
        _ => segs[fin].fon,
    };
    true
}

/// ¿Queda sin acento ante otra palabra esa forma con apóstrofo? Las del verbo
/// auxiliar que tampoco lo llevan solas («ho», «hai», «ha», «era») y «altro»,
/// con lo que lleven pegado; «s'è», pero no «c'è» ni «cos'è»; y no
/// «quand'era», que es esdrújula. Medidas una a una en la voz de referencia.
fn sin_acento(palabra: &str, ante_fuerte: bool) -> bool {
    let limpia = palabra.replace('’', "'");
    match limpia.rsplit_once('\'') {
        Some(("quand", _)) => false,
        Some((_, "ho" | "hai" | "ha" | "era")) => true,
        // «Dell'altro giorno», «un'altra cosa»: sin acento ante la palabra a
        // la que acompaña. «L'una dall'altra per sempre», «un'altra di
        // queste»: con él, porque lo que sigue es una palabra átona. Y con él
        // siempre tras más de una sílaba: «nessun'altra cosa», «qualcos'altro».
        Some((pre, "altro" | "altra" | "altri" | "altre")) => {
            let silabas = pre.chars().zip(pre.chars().skip(1).chain(['x'])).filter(|(a, b)| es_vocal(*a) && !es_vocal(*b)).count();
            silabas <= 1 && (ante_fuerte || matches!(pre, "tutt" | "senz"))
        }
        Some(("s", "è")) => true,
        _ => false,
    }
}

fn leer(l: &Lectura, palabra: &str, out: &mut Vec<Seg>) {
    let limpia: String = palabra.chars().flat_map(|c| c.to_lowercase()).map(|c| if c == '’' { '\'' } else { c }).collect();
    if limpia.contains('·') {
        // «Novecento·novantanove»: solo lleva acento la última parte y en las
        // demás no hay vocales abiertas.
        let partes: Vec<&str> = limpia.split('·').filter(|p| !p.is_empty()).collect();
        for (k, parte) in partes.iter().enumerate() {
            let antes = out.len();
            l.palabra(parte, PROPIAS, out);
            if let Some(s) = out.get_mut(antes) {
                s.ini_palabra = false;
            }
            if k + 1 < partes.len() {
                for s in out[antes..].iter_mut() {
                    s.acento = 0;
                    s.fon = match s.fon {
                        Fon::Ea => Fon::E,
                        Fon::Oa => Fon::O,
                        f => f,
                    };
                }
            }
        }
        return;
    }
    for (k, parte) in limpia.split('-').filter(|p| !p.is_empty()).enumerate() {
        let antes = out.len();
        if parte.chars().any(es_vocal) && parte.chars().count() > 1 {
            // «l'amico», «dell'acqua»: el artículo y la palabra, de corrido.
            let inicio_parte = out.len();
            let (pre, resto) = match parte.rfind('\'') {
                Some(i) if i + 1 < parte.len() => (&parte[..i], &parte[i + 1..]),
                _ => ("", parte.trim_matches('\'')),
            };
            if !pre.is_empty() {
                let mut v = Vec::new();
                match pre {
                    "l" | "d" | "m" | "t" | "s" | "v" | "n" => l.segmentos(&l.escrito(pre), &mut v),
                    "c" => l.segmentos(&l.escrito(if resto.starts_with(['e', 'è', 'i', 'é']) { "C" } else { "k" }), &mut v),
                    // «dell'»: como «della» sin la última vocal.
                    _ if pre.ends_with("ll") => {
                        l.palabra(&format!("{pre}a"), PROPIAS, &mut v);
                        v.pop();
                    }
                    _ => {
                        l.palabra(pre, PROPIAS, &mut v);
                        // «Cos'è» [kozˈɛ]: esa «s» queda entre vocales, como en «cosa».
                        let n = v.len();
                        let ante_vocal = resto.starts_with(|c: char| es_vocal(c) || c == 'h');
                        // No en «qualcos'altro» [kwalkosˈaltɾo].
                        if n > 1 && ante_vocal && v[n - 1].fon == Fon::S && v[n - 2].fon.es_vocal() && !pre.ends_with("ss") && pre != "qualcos" {
                            v[n - 1].fon = Fon::Z;
                        }
                    }
                }
                // Sin acento no hay vocales abiertas: «mezz'ora» [medːzˈoɾa],
                // «che cos'hai?» [kozˈai]. Si todo queda átono («cos'hai
                // fatto?»), la de «cos'» la devuelve `sin_acento`.
                for s in v.iter_mut() {
                    s.acento = 0;
                    s.fon = match s.fon {
                        Fon::Ea => Fon::E,
                        Fon::Oa => Fon::O,
                        f => f,
                    };
                }
                out.extend(v);
            }
            // «Modritch», «matcha»: esa «tch» de otros idiomas es la «cci» de «ricci».
            if let Some(i) = resto.find("tch") {
                let (ini, fin) = resto.split_at(i + 3);
                if fin.starts_with(es_vocal) {
                    let c = if fin.starts_with(['e', 'i', 'è', 'é', 'ì']) { "cc" } else { "cci" };
                    l.palabra(&format!("{}{c}{fin}", &resto[..i]), PROPIAS, out);
                } else {
                    // «Patch», «watchdog».
                    l.palabra(&format!("{}cci", &ini[..i]), PROPIAS, out);
                    if out.last().is_some_and(|s| s.fon == Fon::I) {
                        out.pop();
                    }
                    let k = out.len();
                    if fin.contains(es_vocal) {
                        l.palabra(fin, PROPIAS, out);
                    } else if !fin.is_empty() {
                        l.segmentos(&l.escrito(fin), out);
                    }
                    if let Some(s) = out.get_mut(k) {
                        s.ini_palabra = false;
                    }
                }
            } else {
                let antes = out.len();
                let hecha = tilde_interior(resto).is_some_and(|(k, llana)| {
                    l.palabra(&llana, PROPIAS, out);
                    acentuar_donde_dice(resto, k, &mut out[antes..])
                });
                if !hecha {
                    out.truncate(antes);
                    l.palabra(resto, PROPIAS, out);
                    nombre_ingles(resto, &mut out[antes..]);
                    condicional(resto, &mut out[antes..]);
                }
                // «Dov'eri», «com'ero», «quand'era»: el acento va a la
                // antepenúltima, y sin él no quedan vocales abiertas.
                if !pre.is_empty() && (matches!(resto, "eri" | "ero") || pre == "quand" && resto == "era") {
                    let todo = &mut out[inicio_parte..];
                    let nucleos: Vec<usize> = (0..todo.len()).filter(|&j| todo[j].fon.es_nucleo()).collect();
                    for s in todo.iter_mut() {
                        s.acento = 0;
                        s.fon = match s.fon {
                            Fon::Ea => Fon::E,
                            Fon::Oa => Fon::O,
                            f => f,
                        };
                    }
                    if let Some(&j) = nucleos.iter().rev().nth(2).or(nucleos.first()) {
                        todo[j].acento = 1;
                    }
                }
            }
        } else {
            // Una letra suelta o una palabra sin vocales: se deletrea.
            let una = parte.chars().count() == 1;
            for (j, c) in parte.chars().filter(|c| c.is_alphabetic()).enumerate() {
                let aqui = out.len();
                if una && !c.is_ascii() {
                    l.palabra(parte, PROPIAS, out);
                } else if let Some(t) = LETRAS.get((base(c) as usize).wrapping_sub('a' as usize)) {
                    l.segmentos(&l.escrito(t), out);
                }
                if let Some(s) = out.get_mut(aqui) {
                    s.ini_palabra = j > 0;
                }
            }
        }
        if let Some(s) = out.get_mut(antes) {
            s.ini_palabra = k > 0;
        }
    }
}

impl Idioma for Italiano {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    fn lectura_aprendida(&self) -> Option<&'static Lectura> {
        lectura::it()
    }
    fn fuerza(&self) -> Option<&'static Fuerza> {
        fuerza::it()
    }
    fn clases(&self) -> Option<&'static Clases> {
        Some(&CLASES)
    }

    fn rasgos(&self) -> Rasgos {
        // Sin aspiración, ritmo silábico y una melodía algo más amplia.
        Rasgos {
            aspirar: false,
            paso_ms: 1.0,
            ajuste: Some(ajuste_it),
            final_tonica: [1.4, 1.55, 1.1],
            final_atona: 0.8,
            proporcion: [1.0, 0.6, 0.2],
            final_consonante: 1.2,
            escala_dur: [1.0, 1.0],
            deslizada_final: 2.75,
            inicio_neutro: false,
            cola_final: 30.0,
            // Melodía y ritmo ajustados con medidas propias.
            tonos: Some(&TONOS),
            plantillas: Some(&PLANTILLAS),
            colas: crate::colas::de("it-IT"),
            ..Rasgos::default()
        }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        super::emojis_it()
    }

    fn cortada(&self, palabra: &str) -> Option<&'static str> {
        Some(match palabra {
            "di" => "dì",
            "da" => "dà",
            "fa" => "fà",
            "va" => "và",
            "sta" => "stà",
            _ => return None,
        })
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        if let Some(l) = lectura::it() {
            leer(l, palabra, out);
        }
    }

    fn fonemas_en(&self, palabra: &str, previa: &str, _mayuscula: bool, out: &mut Vec<Seg>) {
        // «la legge» y «NVDA legge», «il mio collega» y «collega il cavo».
        let papel = match (palabra, previa) {
            // «Legge di bilancio» (si luego viene «il testo», lo arregla `releer`).
            ("legge", "") => Papel::Nombre,
            ("perdono", "si" | "ne") => Papel::Verbo,
            ("seguito", p) if TRAS_PARTICIPIO.contains(&p) => Papel::Verbo,
            (_, p) if ANTE_NOMBRE.contains(&p) => Papel::Nombre,
            _ => Papel::Dudoso,
        };
        if !lectura::it().map(|l| l.segun_papel(palabra, papel, out)).unwrap_or(false) {
            self.fonemas(palabra, out);
        }
    }

    fn releer(&self, previa: &str, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        match lectura::it() {
            // «Legge il testo»: aquí es el verbo.
            Some(l) if anterior == "legge" && previa.is_empty() && LO_LEIDO.contains(&actual) => {
                let verbo = l.leer("legge");
                verbo.map_or(inicio, |v| l.cambiar(&v, segs, lectura::principio(segs, inicio), inicio))
            }
            _ => inicio,
        }
    }

    fn al_preguntar(&self, palabra: &str, abre: bool, segs: &mut [Seg]) {
        // «Quando parti?» va con su acento; «Dove vai?» y «Da quando lavori?», no.
        if palabra == "quando" && abre && segs.iter().all(|s| s.acento == 0) {
            if let Some(s) = segs.iter_mut().find(|s| s.fon == Fon::A) {
                s.acento = 1;
            }
        }
    }

    fn enlace(&self, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        if PRONOMBRES.contains(&anterior) && TRAS_PRONOMBRE.contains(&actual) {
            return inicio;
        }
        match lectura::it() {
            Some(l) => l.debilitar(anterior, segs, lectura::principio(segs, inicio), inicio),
            None => inicio,
        }
    }

    fn atona(&self, _palabra: &str) -> bool {
        // Las palabras se debilitan al recibir otra detrás (`enlace`).
        false
    }

    fn remata(&self) -> bool {
        true
    }

    /// «L'ho visto», «cos'hai fatto?», «c'era una volta», «dell'altro giorno»:
    /// ante otra palabra el verbo auxiliar no lleva acento, y tampoco con lo
    /// que lleva pegado delante. Las vocales quedan como en «cosa» y «era».
    fn rematar(&self, c: &[Puesta], segs: &mut [Vec<Seg>], _arranque: Arranque) -> Vec<usize> {
        let mut cambiadas = Vec::new();
        for k in 0..c.len().saturating_sub(1) {
            if !sin_acento(c[k].palabra, c[k + 1].fuerza > 0) {
                continue;
            }
            // Sin acento, «cos'» y «senz'» guardan la vocal abierta de «cosa» y «senza».
            let vocal = match c[k].palabra {
                p if p.starts_with("cos") => Some(Fon::Oa),
                p if p.starts_with("senz") => Some(Fon::Ea),
                _ => None,
            };
            let abierta = vocal.and_then(|_| segs[k].iter().position(|s| s.fon.es_nucleo()));
            let ya = segs[k].iter().all(|s| s.acento == 0) && abierta.zip(vocal).is_none_or(|(j, f)| segs[k][j].fon == f);
            if ya {
                continue;
            }
            for s in segs[k].iter_mut() {
                s.acento = 0;
                s.contenido = false;
            }
            if let Some((j, f)) = abierta.zip(vocal) {
                segs[k][j].fon = f;
            }
            cambiadas.push(k);
        }
        cambiadas
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        INTERROGATIVAS.contains(&palabra)
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    fn cardinal(&self, n: u64, femenino: bool) -> String {
        if n == 1 && femenino {
            return "una".to_string();
        }
        cardinal_it(n)
    }

    fn cardinal_ante(&self, n: u64, femenino: bool) -> String {
        if n == 1 {
            return if femenino { "una" } else { "un" }.to_string();
        }
        cardinal_it(n)
    }

    /// «Uno studente», «uno zaino», pero «un amico».
    fn cardinal_con(&self, n: u64, femenino: bool, nombre: &str, _previa: &str) -> String {
        let mut c = nombre.chars();
        let (a, b) = (c.next().unwrap_or(' '), c.next().unwrap_or(' '));
        let uno = matches!(a, 'z' | 'x' | 'y') || a == 's' && !es_vocal(b) || matches!((a, b), ('p', 's' | 'n') | ('g', 'n'));
        if n == 1 && !femenino && uno {
            return "uno".to_string();
        }
        self.cardinal_ante(n, femenino)
    }

    /// «Due e mezzo», «tre e un quarto».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        let parte = match (a, b) {
            (1, 2) => "mezzo",
            (1, 3) => "un terzo",
            (2, 3) => "due terzi",
            (1, 4) => "un quarto",
            (3, 4) => "tre quarti",
            _ => return None,
        };
        Some(format!("{} e {parte}", cardinal_it(entero?)))
    }

    fn genero_tras_numero(&self, palabra: &str) -> Option<bool> {
        crate::genero::italiano(palabra)
    }

    fn ordinal(&self, n: u64, femenino: bool) -> Option<String> {
        if n == 0 || n > 999_999 {
            return None;
        }
        let mut s = if n <= 10 {
            ORD[n as usize].to_string()
        } else {
            // Cardinal en una palabra, sin la vocal final, más «-esimo».
            let mut c = cardinal_it(n).replace(' ', "·").replace('é', "e");
            if c.ends_with("ouno") {
                c = format!("{}uno", &c[..c.len() - 4]);
            }
            if c.ends_with("mila") {
                c.truncate(c.len() - 4);
                c.push_str("millesimo");
            } else if c.ends_with("tre") || c.ends_with("sei") {
                c.push_str("esimo");
            } else {
                c.pop();
                c.push_str("esimo");
            }
            c
        };
        if femenino {
            s.pop();
            s.push('a');
        }
        Some(s)
    }

    fn sufijo_ordinal(&self, resto: &[char]) -> Option<(usize, bool)> {
        match resto {
            ['º' | '°', ..] => Some((1, false)),
            ['ª', ..] => Some((1, true)),
            ['.', 'º' | '°', ..] => Some((2, false)),
            ['.', 'ª', ..] => Some((2, true)),
            _ => None,
        }
    }

    fn letra(&self, c: char) -> Option<String> {
        letra_it(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "punto",
            ',' => "virgola",
            ';' => "punto e virgola",
            ':' => "due punti",
            '-' => "trattino",
            '_' => "trattino basso",
            '/' => "barra",
            '\\' => "barra rovesciata",
            '|' => "barra verticale",
            '(' => "parentesi aperta",
            ')' => "parentesi chiusa",
            '[' => "parentesi quadra aperta",
            ']' => "parentesi quadra chiusa",
            '{' => "parentesi graffa aperta",
            '}' => "parentesi graffa chiusa",
            '<' => "minore",
            '>' => "maggiore",
            '=' => "uguale",
            '+' => "più",
            '*' => "asterisco",
            '#' => "cancelletto",
            '%' => "percento",
            '‰' => "per mille",
            '$' => "dollaro",
            '€' => "euro",
            '£' => "sterlina",
            '¥' => "yen",
            '¢' => "centesimo",
            '&' => "e commerciale",
            '@' => "chiocciola",
            '!' => "punto esclamativo",
            '¡' => "punto esclamativo rovesciato",
            '?' => "punto interrogativo",
            '¿' => "punto interrogativo rovesciato",
            '"' => "virgolette",
            '\'' => "apostrofo",
            '`' => "accento grave",
            '´' => "accento acuto",
            '^' => "accento circonflesso",
            '~' => "tilde",
            '¨' => "dieresi",
            '°' => "gradi",
            'º' => "ordinale maschile",
            'ª' => "ordinale femminile",
            '×' => "per",
            '÷' => "diviso",
            '±' => "più o meno",
            '−' => "meno",
            '½' => "un mezzo",
            '¼' => "un quarto",
            '¾' => "tre quarti",
            '²' => "al quadrato",
            '³' => "al cubo",
            '¹' => "apice uno",
            '…' => "puntini di sospensione",
            '—' => "lineetta",
            '–' => "trattino lungo",
            '•' => "punto elenco",
            '·' => "punto mediano",
            '§' => "paragrafo",
            '¶' => "segno di paragrafo",
            '©' => "copyright",
            '®' => "marchio registrato",
            '™' => "marchio",
            'µ' => "micro",
            '«' => "virgolette basse aperte",
            '»' => "virgolette basse chiuse",
            '“' => "virgolette aperte",
            '”' => "virgolette chiuse",
            '‘' => "virgoletta singola aperta",
            '’' => "virgoletta singola chiusa",
            '←' => "freccia sinistra",
            '→' => "freccia destra",
            '↑' => "freccia su",
            '↓' => "freccia giù",
            '↔' => "freccia sinistra e destra",
            '⇒' => "implica",
            '✓' | '✔' => "segno di spunta",
            '✗' | '✘' => "segno di croce",
            '≠' => "diverso da",
            '≤' => "minore o uguale",
            '≥' => "maggiore o uguale",
            '≈' => "circa uguale",
            '∞' => "infinito",
            '√' => "radice quadrata",
            'π' => "pi greco",
            '¬' => "negazione",
            '¦' => "barra spezzata",
            '†' => "croce",
            '‡' => "doppia croce",
            '★' => "stella nera",
            '☆' => "stella bianca",
            '■' => "quadrato nero",
            '□' => "quadrato bianco",
            '●' => "cerchio nero",
            '○' => "cerchio bianco",
            '▲' => "triangolo nero",
            '▼' => "triangolo nero rovesciato",
            '♪' => "nota musicale",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "sig" => "signor",
            "sigg" => "signori",
            "sigra" | "sra" => "signora",
            "signa" => "signorina",
            "dott" | "dr" => "dottor",
            "dottssa" => "dottoressa",
            "prof" => "professor",
            "profssa" => "professoressa",
            "ing" => "ingegner",
            "avv" => "avvocato",
            "arch" => "architetto",
            "geom" => "geometra",
            "rag" => "ragioniere",
            "mons" => "monsignor",
            "spett" => "spettabile",
            "egr" => "egregio",
            "gent" => "gentile",
            "ecc" | "etc" => "eccetera",
            "pag" => "pagina",
            "sec" => "secolo",
            "pagg" | "pp" => "pagine",
            "tel" => "telefono",
            "nr" | "num" => "numero",
            "es" => "esempio",
            "art" => "articolo",
            "cap" => "capitolo",
            "vol" => "volume",
            "fig" => "figura",
            "tab" => "tabella",
            "all" => "allegato",
            "cfr" => "confronta",
            "seg" => "seguente",
            "segg" => "seguenti",
            "mitt" => "mittente",
            "dest" => "destinatario",
            "max" => "massimo",
            "ca" => "circa",
            "vs" => "versus",
            "gen" => "gennaio",
            "feb" => "febbraio",
            "apr" => "aprile",
            "lug" => "luglio",
            "sett" => "settembre",
            "ott" => "ottobre",
            "nov" => "novembre",
            "dic" => "dicembre",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let d = if dia == 1 { "primo".to_string() } else { cardinal_it(dia as u64) };
        let mut s = format!("{} {}", d, MESES[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push(' ');
            s.push_str(&cardinal_it(a as u64));
        }
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        let mut t = if h == 1 { "una".to_string() } else { cardinal_it(h as u64) };
        if m == 0 {
            t.push_str(" in punto");
        } else {
            t.push_str(" e ");
            t.push_str(&cardinal_it(m as u64));
        }
        if let Some(sg) = s {
            t.push_str(" e ");
            if sg == 1 {
                t.push_str("un secondo");
            } else {
                t.push_str(&cardinal_it(sg as u64));
                t.push_str(" secondi");
            }
        }
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (uno, varios, fem, cent, cents) = match simbolo {
            '€' => ("euro", "euro", false, "centesimo", "centesimi"),
            '$' => ("dollaro", "dollari", false, "centesimo", "centesimi"),
            '£' => ("sterlina", "sterline", true, "penny", "pence"),
            '¥' => ("yen", "yen", false, "", ""),
            _ => return None,
        };
        let c = centimos.filter(|&c| c > 0 && !cent.is_empty());
        if let (0, Some(c)) = (entero, c) {
            return Some(format!("{} {}", self.cardinal_ante(c as u64, false), if c == 1 { cent } else { cents }));
        }
        let mut s = self.cardinal_ante(entero, fem);
        // «un milione di euro».
        if entero >= 1_000_000 && entero % 1_000_000 == 0 {
            s.push_str(" di");
        }
        s.push(' ');
        s.push_str(if entero == 1 { uno } else { varios });
        if let Some(c) = c {
            s.push_str(&format!(" e {} {}", self.cardinal_ante(c as u64, false), if c == 1 { cent } else { cents }));
        }
        Some(s)
    }
}

// ---------------------------------------------------------------------------
// Pruebas
// ---------------------------------------------------------------------------

#[cfg(test)]
mod pruebas {
    use super::super::comprobar;
    use super::*;

    #[test]
    fn consonantes() {
        comprobar(&IT_IT, &[
            ("cena", "tʃˈena"),
            ("casa", "kˈaza"),
            ("chiesa", "kjˈɛza"),
            ("ciao", "tʃˈao"),
            ("giorno", "dʒˈoɾno"),
            ("ghiaccio", "gjˈatʃːo"),
            ("pesce", "pˈeʃe"),
            ("scienza", "ʃˈɛntsa"),
            ("scuola", "skwˈɔla"),
            ("bagno", "bˈaɲo"),
            ("gnomo", "ɲˈɔmo"),
            ("famiglia", "famˈiʎa"),
            ("acqua", "ˈakːwa"),
            ("quando", "kwˈando"),
            ("hanno", "ˈanːo"),
            ("banca", "bˈanka"),
            ("sbaglio", "zbˈaʎo"),
            ("rosso", "ɾˈɔsːo"),
            ("terra", "tˈɛra"),
        ]);
    }

    #[test]
    fn dobles_y_zeta() {
        comprobar(&IT_IT, &[
            ("fatto", "fˈatːo"),
            ("fato", "fˈato"),
            ("palla", "pˈalːa"),
            ("nonno", "nˈɔnːo"),
            ("oggi", "ˈɔdʒːi"),
            ("pubblico", "pˈubːliko"),
            ("zero", "dzˈɛɾo"),
            ("stazione", "statsjˈone"),
            ("opzione", "optsjˈone"),
            ("pizza", "pˈitsːa"),
            ("mezzo", "mˈɛdzːo"),
            ("ragazzo", "ɾagˈatsːo"),
            ("senza", "sˈɛntsa"),
            ("organizzare", "oɾganidzːˈaɾe"),
        ]);
    }

    #[test]
    fn acento() {
        comprobar(&IT_IT, &[
            ("città", "tʃitːˈa"),
            ("perché", "peɾkˈe"),
            ("caffè", "kafːˈɛ"),
            ("telefono", "telˈefono"),
            ("sabato", "sˈabato"),
            ("domenica", "domˈenika"),
            ("possibile", "posːˈibile"),
            ("parlano", "pˈaɾlano"),
            ("telefonano", "telˈefonano"),
            ("italiano", "italjˈano"),
            ("prendere", "pɾˈɛndeɾe"),
            ("vedere", "vedˈeɾe"),
            ("tavoli", "tˈavoli"),
            ("amiche", "amˈike"),
            ("tecnologia", "teknolodʒˈia"),
            ("farmacia", "faɾmatʃˈia"),
            ("euro", "ˈɛwɾo"),
            ("sciopero", "ʃˈɔpeɾo"),
            ("più", "pjˈu"),
            ("vorrei", "vorˈɛi"),
            ("computer", "kompjˈuteɾ"),
        ]);
    }

    #[test]
    fn apostrofos_y_letras() {
        comprobar(&IT_IT, &[
            ("l'amico", "lamˈiko"),
            ("un'ora", "unˈoɾa"),
            ("dell'anno", "delːˈanːo"),
            ("c'è", "tʃˈɛ"),
            ("s", "ˈesːe"),
            ("y", "ˈipsilon"),
            ("pdf", "pˈi dˈi ˈɛfːe"),
        ]);
    }

    #[test]
    fn nombres_de_las_letras() {
        for c in "abcdefghijklmnopqrstuvwxyzàèéìòùçñ".chars() {
            assert!(IT_IT.letra(c).is_some(), "falta el nombre de {c}");
        }
    }

    #[test]
    fn numeros() {
        let c = |n| IT_IT.cardinal(n, false);
        assert_eq!(c(0), "zero");
        assert_eq!(c(1), "uno");
        assert_eq!(IT_IT.cardinal(1, true), "una");
        assert_eq!(IT_IT.cardinal_ante(1, false), "un");
        assert_eq!(c(17), "diciassette");
        assert_eq!(c(21), "ventuno");
        assert_eq!(c(23), "ventitré");
        assert_eq!(c(28), "ventotto");
        assert_eq!(c(31), "trentuno");
        assert_eq!(c(99), "novantanove");
        assert_eq!(c(100), "cento");
        assert_eq!(c(120), "cento·venti");
        assert_eq!(c(112), "cento dodici");
        assert_eq!(c(999), "novecento·novantanove");
        assert_eq!(c(200), "duecento");
        assert_eq!(c(1000), "mille");
        assert_eq!(c(2000), "duemila");
        assert_eq!(c(2026), "duemila ventisei");
        assert_eq!(c(23_000), "ventitremila");
        assert_eq!(c(1_000_000), "un milione");
        assert_eq!(c(2_500_000), "due milioni e cinquecentomila");
        assert_eq!(c(1_000_000_000), "un miliardo");
        assert_eq!(c(3_000_000_000), "tre miliardi");
        assert_eq!(c(1_000_000_000_000_000_000), "un trilione");
        assert!(!c(u64::MAX).is_empty());
    }

    #[test]
    fn ordinales() {
        let o = |n, f| IT_IT.ordinal(n, f).unwrap_or_default();
        assert_eq!(o(1, false), "primo");
        assert_eq!(o(1, true), "prima");
        assert_eq!(o(3, true), "terza");
        assert_eq!(o(11, false), "undicesimo");
        assert_eq!(o(20, false), "ventesimo");
        assert_eq!(o(23, false), "ventitreesimo");
        assert_eq!(o(26, true), "ventiseiesima");
        assert_eq!(o(100, false), "centesimo");
        assert_eq!(o(1000, false), "millesimo");
        assert_eq!(o(2000, false), "duemillesimo");
        assert_eq!(IT_IT.ordinal(0, false), None);
        assert_eq!(IT_IT.sufijo_ordinal(&['º']), Some((1, false)));
        assert_eq!(IT_IT.sufijo_ordinal(&['ª', ' ']), Some((1, true)));
        assert_eq!(IT_IT.sufijo_ordinal(&['°']), Some((1, false)));
        assert_eq!(IT_IT.sufijo_ordinal(&['x']), None);
    }

    #[test]
    fn fechas_horas_monedas() {
        assert_eq!(IT_IT.fecha(12, 11, Some(2026)).as_deref(), Some("dodici novembre duemila ventisei"));
        assert_eq!(IT_IT.fecha(1, 5, None).as_deref(), Some("primo maggio"));
        assert_eq!(IT_IT.fecha(32, 1, None), None);
        assert_eq!(IT_IT.fecha(1, 13, None), None);
        assert_eq!(IT_IT.hora(10, 30, None), "dieci e trenta");
        assert_eq!(IT_IT.hora(10, 0, None), "dieci in punto");
        assert_eq!(IT_IT.hora(1, 15, Some(1)), "una e quindici e un secondo");
        assert_eq!(IT_IT.moneda('€', 15, Some(50)).as_deref(), Some("quindici euro e cinquanta centesimi"));
        assert_eq!(IT_IT.moneda('€', 1, Some(1)).as_deref(), Some("un euro e un centesimo"));
        assert_eq!(IT_IT.moneda('$', 2, None).as_deref(), Some("due dollari"));
        assert_eq!(IT_IT.moneda('£', 1, None).as_deref(), Some("una sterlina"));
        assert_eq!(IT_IT.moneda('¥', 100, Some(0)).as_deref(), Some("cento yen"));
        assert_eq!(IT_IT.moneda('€', 1_000_000, None).as_deref(), Some("un milione di euro"));
        assert_eq!(IT_IT.moneda('x', 1, None), None);
        assert_eq!(crate::unidades::nombre("it-IT", "km", true), Some(("chilometri", false)));
        assert_eq!(crate::unidades::nombre("it-IT", "h", false), Some(("ora", true)));
        assert_eq!(crate::unidades::nombre("it-IT", "zz", false), None);
    }

    #[test]
    fn listas() {
        assert!(IT_IT.interrogativa("perché") && IT_IT.interrogativa("dove"));
        assert_eq!(IT_IT.abreviatura("dott"), Some("dottor"));
        assert_eq!(IT_IT.abreviatura("ecc"), Some("eccetera"));
        assert_eq!(IT_IT.abreviatura("via"), None);
        assert_eq!(IT_IT.simbolo('@'), Some("chiocciola"));
        assert_eq!(IT_IT.simbolo('#'), Some("cancelletto"));
        assert_eq!(IT_IT.codigo(), "it-IT");
        assert_eq!(IT_IT.palabras().decimal, ',');
        assert!(!IT_IT.emojis().is_empty());
    }

    #[test]
    fn sin_fallos_con_entradas_raras() {
        let largo_a = "a".repeat(5000);
        let largo_z = "zgl".repeat(3000);
        let largo_mix = "glisciaqquzzie'".repeat(800);
        let raras: Vec<&str> = vec![
            "", "'", "''", "’", "-", "a", "i", "u", "h", "hh", "q", "qu", "gl", "gli", "gn", "sc", "sci", "zz", "z", "cq",
            "ìa", "ia", "io", "iu", "ui", "uu", "ii", "iii", "ùù", "l'", "'l", "l''a", "d'", "un'", "àèéìòù", "ç", "ñ",
            "ß", "œ", "æ", "ø", "x", "xx", "w", "ww", "yy", "j", "jj", "k", "ere", "ano", "ono", "erlo", "ersi", "ico",
            "olo", "imo", "mente", "esimo", "zione", "giia", "ciie", "sciie", "gliii", "ggi", "cci", "ssc", "ééé",
            "日本語", "привет", "ελληνικά", "ـعربي", "a-b", "a'b'c'd", "1", "a1b", "\u{301}", "e\u{301}", "ǆ", "İ",
            &largo_a, &largo_z, &largo_mix,
        ];
        for p in raras {
            let mut v = Vec::new();
            IT_IT.fonemas(p, &mut v);
            let _ = IT_IT.atona(p);
            let _ = IT_IT.interrogativa(p);
            let _ = IT_IT.abreviatura(p);
        }
        // Todas las parejas y tríos de un alfabeto reducido.
        let letras: Vec<char> = "aeioucgslnzhqrtìè'".chars().collect();
        for &a in &letras {
            for &b in &letras {
                for &c in &letras {
                    for &d in &letras {
                        let p: String = [a, b, c, d].iter().collect();
                        let mut v = Vec::new();
                        IT_IT.fonemas(&p, &mut v);
                    }
                }
            }
        }
        for n in [0u64, 1, 9, 10, 11, 19, 20, 21, 99, 100, 101, 999, 1000, 1001, 999_999, 1_000_000, u64::MAX] {
            assert!(!IT_IT.cardinal(n, false).is_empty());
            assert!(!IT_IT.cardinal(n, true).is_empty());
            let _ = IT_IT.ordinal(n, true);
        }
        for h in 0..24 {
            for m in [0, 1, 30, 59] {
                assert!(!IT_IT.hora(h, m, Some(m)).is_empty());
            }
        }
        for c in ['\0', ' ', 'a', 'ß', '€', '\u{10FFFF}'] {
            let _ = IT_IT.letra(c);
            let _ = IT_IT.simbolo(c);
            let _ = IT_IT.moneda(c, u64::MAX, Some(99));
        }
    }
}
