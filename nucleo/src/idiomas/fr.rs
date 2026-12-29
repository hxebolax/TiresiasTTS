//! Francés de Francia (fr-FR) y de Canadá (fr-CA).
//!
//! La lectura de cada palabra la aprende el módulo `lectura` de una lista de
//! palabras leídas. Aquí está lo que pasa entre palabras: el enlace («les
//! amis»), la elisión («l'ami») y la «e» final que cae, además de los números,
//! las fechas y las letras.
//!
//! Los números, las horas y las monedas se escriben con formas marcadas con
//! apóstrofo que dicen cómo suenan ante la palabra siguiente («six'c» = «six»
//! ante consonante, «deux'v» = «deux» ante vocal).
//!
//! El francés de Canadá comparte todas estas reglas y tiene su propia lectura:
//! «tu dis» suena «tsu dzi», y «vite», «lune» y «route» llevan la vocal relajada.

use super::{emojis_fr, Arranque, Idioma, Palabras, Puesta, TablaEmojis, Vecinas};
use crate::acustica::Rasgos;
use crate::fonemas::{DatosFon, Fon, Seg};
use crate::fuerza::{self, Fuerza};
use crate::lectura::{self, Lectura, Papel};
use crate::plantillas::Juego;
use crate::tonos::{Clases, Tonos};

/// Plantillas acústicas (véase `plantillas`).
static PLANTILLAS: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_fr_FR.bin"));
/// Melodía aprendida y clases de palabras (véase `tonos`).
static TONOS: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_fr_FR.bin"));
static CLASES: Clases = Clases::nuevas(include_str!("../../datos/acentos_fr_FR.txt"), None);
static PLANTILLAS_CA: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_fr_CA.bin"));
static TONOS_CA: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_fr_CA.bin"));
static CLASES_CA: Clases = Clases::nuevas(include_str!("../../datos/acentos_fr_CA.txt"), None);

pub struct Frances {
    codigo: &'static str,
    nombre: [&'static str; 2],
    lectura: fn() -> Option<&'static Lectura>,
    clases: &'static Clases,
    tonos: &'static Tonos,
    plantillas: &'static Juego,
}

pub static FR_FR: Frances =
    Frances { codigo: "fr-FR", nombre: ["Francés", "French"], lectura: lectura::fr, clases: &CLASES, tonos: &TONOS, plantillas: &PLANTILLAS };

pub static FR_CA: Frances = Frances {
    codigo: "fr-CA",
    nombre: ["Francés de Canadá", "Canadian French"],
    lectura: lectura::fr_ca,
    clases: &CLASES_CA,
    tonos: &TONOS_CA,
    plantillas: &PLANTILLAS_CA,
};

static PALABRAS: Palabras = Palabras {
    menos: "moins",
    decimal_dicho: "virgule",
    decimal: ',',
    miles: '.',
    punto: "point",
    barra: "barre oblique",
    dos_puntos: "deux points",
    guion: "tiret",
    por_ciento: "pour cent",
    mayuscula: "majuscule",
    espacio: "espace",
    tabulador: "tabulation",
    nueva_linea: "nouvelle ligne",
    simbolo: "symbole",
    veces: "fois",
    muestra: "Bonjour, je suis Tiresias, une voix conçue pour les lecteurs d'écran. Est-ce que vous m'entendez bien ?",
};

// ---------------------------------------------------------------------------
// Acústica propia del francés
// ---------------------------------------------------------------------------

/// Datos acústicos de los fonemas en francés: objetivos, transiciones,
/// amplitudes y duraciones medidos en la voz de referencia.
fn ajuste_fr(f: Fon, d: &mut DatosFon) {
    match f {
        // «a».
        Fon::A => {
            d.f = [720.0, 1380.0, 2350.0];
            d.fa = [680.0, 1440.0, 2390.0];
            d.ff = [720.0, 1300.0, 2375.0];
            d.av = 53.5;
            d.dur = 116.0;
            d.min = 44.0;
        }
        // «é».
        Fon::E => {
            d.f = [400.0, 2030.0, 2790.0];
            d.fa = [420.0, 1895.0, 2700.0];
            d.ff = [400.0, 1900.0, 2700.0];
            d.av = 55.0;
            d.dur = 92.0;
            d.min = 24.0;
        }
        // «è».
        Fon::Ea => {
            d.f = [550.0, 1790.0, 2600.0];
            d.fa = [550.0, 1840.0, 2600.0];
            d.ff = [550.0, 1850.0, 2600.0];
            d.av = 55.0;
            d.dur = 104.0;
            d.min = 29.0;
        }
        // «i».
        Fon::I => {
            d.f = [280.0, 2220.0, 2875.0];
            d.fa = [280.0, 2130.0, 2900.0];
            d.ff = [280.0, 2200.0, 2900.0];
            d.av = 57.0;
            d.dur = 99.0;
            d.min = 34.0;
        }
        // «o» cerrada («peau»).
        Fon::O => {
            d.f = [425.0, 785.0, 2550.0];
            d.fa = [425.0, 810.0, 2550.0];
            d.ff = [425.0, 825.0, 2550.0];
            d.av = 56.0;
            d.dur = 125.0;
            d.min = 59.0;
        }
        // «o» abierta («pomme»).
        Fon::Oa => {
            d.f = [550.0, 1040.0, 2375.0];
            d.fa = [550.0, 1090.0, 2375.0];
            d.ff = [550.0, 1040.0, 2400.0];
            d.av = 56.5;
            d.dur = 122.0;
            d.min = 36.0;
        }
        // «ou».
        Fon::U => {
            d.f = [280.0, 780.0, 2200.0];
            d.fa = [280.0, 950.0, 2200.0];
            d.ff = [280.0, 860.0, 2200.0];
            d.av = 59.0;
            d.dur = 111.0;
            d.min = 34.0;
        }
        // «u» («rue»).
        Fon::Y => {
            d.f = [320.0, 1750.0, 2200.0];
            d.fa = [320.0, 1750.0, 2175.0];
            d.ff = [320.0, 1750.0, 2200.0];
            d.av = 58.0;
            d.dur = 111.0;
            d.min = 29.0;
        }
        // «eu» cerrada («feu»).
        Fon::Oe => {
            d.f = [380.0, 1305.0, 2290.0];
            d.fa = [410.0, 1375.0, 2275.0];
            d.ff = [380.0, 1325.0, 2300.0];
            d.av = 56.0;
            d.dur = 128.0;
            d.min = 74.0;
        }
        // «eu» abierta («peur»).
        Fon::Oeo => {
            d.f = [560.0, 1450.0, 2275.0];
            d.fa = [520.0, 1450.0, 2250.0];
            d.ff = [600.0, 1470.0, 2275.0];
            d.av = 56.0;
            d.dur = 86.0;
            d.min = 9.0;
        }
        // «e» caduca («le», «petit»).
        Fon::Schwa => {
            d.f = [520.0, 1330.0, 2175.0];
            d.fa = [500.0, 1350.0, 2200.0];
            d.ff = [520.0, 1450.0, 2300.0];
            d.av = 59.0;
            d.dur = 76.0;
            d.min = 10.0;
        }
        // «an».
        Fon::An => {
            d.f = [660.0, 1005.0, 3040.0];
            d.fa = [660.0, 1025.0, 3000.0];
            d.ff = [250.0, 1025.0, 3000.0];
            d.av = 51.5;
            d.dur = 126.0;
            d.min = 49.0;
        }
        // «on».
        Fon::On => {
            d.f = [405.0, 700.0, 2810.0];
            d.fa = [385.0, 650.0, 2840.0];
            d.ff = [250.0, 850.0, 2800.0];
            d.av = 55.5;
            d.dur = 123.0;
            d.min = 56.0;
        }
        // «in» y «un».
        Fon::En => {
            d.f = [610.0, 1375.0, 2810.0];
            d.fa = [560.0, 1335.0, 2800.0];
            d.ff = [250.0, 1375.0, 2800.0];
            d.av = 53.5;
            d.dur = 123.0;
            d.min = 66.0;
        }
        // Yod.
        Fon::J => {
            d.f = [250.0, 2050.0, 2850.0];
            d.fa = [280.0, 2110.0, 2900.0];
            d.tr = 18.0;
            d.av = 53.0;
            d.dur = 45.0;
            d.min = 15.0;
        }
        // Semivocal de «oui».
        Fon::W => {
            d.f = [350.0, 850.0, 2300.0];
            d.fa = [350.0, 790.0, 2175.0];
            d.tr = 28.0;
            d.av = 51.5;
            d.dur = 57.0;
            d.min = 25.0;
        }
        // Semivocal de «lui».
        Fon::Hw => {
            d.f = [250.0, 1800.0, 2200.0];
            d.fa = [250.0, 1800.0, 2200.0];
            d.tr = 25.0;
            d.av = 56.5;
            d.dur = 83.0;
            d.min = 31.0;
        }
        Fon::P => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1010.0, 920.0, 1025.0, 1330.0, 1200.0];
            d.f3v = [2250.0, 2100.0, 2250.0, 2325.0, 2250.0];
            d.tr = 30.0;
            d.trs = 28.0;
            d.coart = 0.05;
            d.af = 57.5;
            d.g = [55.0, 55.0, 0.0, 0.0, 0.0];
            d.ab = 65.0;
            d.dur = 105.0;
            d.min = 38.0;
        }
        Fon::T => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1440.0, 1550.0, 1600.0, 1660.0, 1930.0];
            d.f3v = [2600.0, 2600.0, 2600.0, 2550.0, 2650.0];
            d.tr = 16.0;
            d.trs = 35.0;
            d.coart = 0.25;
            d.af = 50.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 50.0];
            d.ab = 0.0;
            d.dur = 91.0;
            d.min = 30.0;
        }
        Fon::K => {
            d.f1 = [300.0, 300.0];
            d.f2v = [960.0, 1040.0, 2050.0, 2090.0, 2200.0];
            d.f3v = [2100.0, 2125.0, 2475.0, 2475.0, 2600.0];
            d.tr = 16.0;
            d.trs = 39.0;
            d.coart = 0.2;
            d.af = 62.0;
            d.g = [0.0, 65.0, 0.0, 0.0, 0.0];
            d.ab = 0.0;
            d.dur = 107.0;
            d.min = 40.0;
        }
        Fon::B => {
            d.f1 = [200.0, 200.0];
            d.f2v = [800.0, 890.0, 1105.0, 1180.0, 1270.0];
            d.f3v = [2240.0, 2050.0, 2250.0, 2160.0, 2540.0];
            d.tr = 40.0;
            d.trs = 40.0;
            d.coart = 0.15;
            d.av = 40.0;
            d.af = 57.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 0.0];
            d.ab = 60.0;
            d.dur = 100.0;
            d.min = 50.0;
        }
        Fon::D => {
            d.f1 = [200.0, 200.0];
            d.f2v = [1520.0, 1390.0, 1600.0, 1600.0, 1930.0];
            d.f3v = [2600.0, 2640.0, 2510.0, 2550.0, 2650.0];
            d.tr = 16.0;
            d.trs = 38.0;
            d.coart = 0.15;
            d.av = 40.0;
            d.af = 50.5;
            d.g = [0.0, 0.0, 0.0, 0.0, 55.0];
            d.ab = 0.0;
            d.dur = 71.0;
            d.min = 36.0;
        }
        Fon::G => {
            d.f1 = [200.0, 200.0];
            d.f2v = [1000.0, 1030.0, 2100.0, 2010.0, 2200.0];
            d.f3v = [2200.0, 2075.0, 2490.0, 2450.0, 2575.0];
            d.tr = 33.0;
            d.trs = 50.0;
            d.coart = 0.25;
            d.av = 40.0;
            d.af = 55.0;
            d.g = [0.0, 65.0, 0.0, 0.0, 0.0];
            d.ab = 0.0;
            d.dur = 92.0;
            d.min = 65.0;
        }
        Fon::F => {
            d.f1 = [400.0, 400.0];
            d.f2v = [910.0, 1000.0, 1065.0, 1270.0, 1330.0];
            d.f3v = [2300.0, 2300.0, 2300.0, 2375.0, 2550.0];
            d.tr = 29.0;
            d.trs = 18.0;
            d.coart = 0.15;
            d.af = 57.0;
            d.g = [55.0, 55.0, 0.0, 0.0, 0.0];
            d.ab = 65.0;
            d.dur = 108.0;
            d.min = 76.0;
        }
        Fon::V => {
            d.f1 = [300.0, 300.0];
            d.f2v = [890.0, 810.0, 1105.0, 1330.0, 1240.0];
            d.f3v = [2150.0, 2000.0, 2250.0, 2300.0, 2350.0];
            d.tr = 38.0;
            d.trs = 16.0;
            d.coart = 0.1;
            d.av = 45.0;
            d.af = 60.0;
            d.g = [0.0, 0.0, 0.0, 0.0, 0.0];
            d.ab = 60.0;
            d.dur = 85.0;
            d.min = 42.0;
        }
        Fon::S => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1400.0, 1450.0, 1600.0, 1720.0, 1930.0];
            d.f3v = [2640.0, 2625.0, 2600.0, 2575.0, 2700.0];
            d.tr = 12.0;
            d.trs = 62.0;
            d.coart = 0.2;
            d.af = 63.0;
            d.g = [0.0, 0.0, 0.0, 30.0, 52.0];
            d.ab = 0.0;
            d.dur = 100.0;
            d.min = 25.0;
        }
        Fon::Z => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1500.0, 1370.0, 1580.0, 1820.0, 1775.0];
            d.f3v = [2400.0, 2475.0, 2600.0, 2450.0, 2810.0];
            d.tr = 30.0;
            d.trs = 30.0;
            d.coart = 0.15;
            d.av = 45.0;
            d.af = 67.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.ab = 0.0;
            d.dur = 91.0;
            d.min = 28.0;
        }
        Fon::Sh => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1445.0, 1200.0, 1550.0, 1580.0, 1955.0];
            d.f3v = [2250.0, 2250.0, 2425.0, 2400.0, 2610.0];
            d.tr = 18.0;
            d.trs = 32.0;
            d.coart = 0.0;
            d.af = 59.0;
            d.g = [0.0, 0.0, 60.0, 65.0, 0.0];
            d.ab = 0.0;
            d.dur = 115.0;
            d.min = 55.0;
        }
        Fon::Zh => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1265.0, 1230.0, 1550.0, 1580.0, 1855.0];
            d.f3v = [2150.0, 2250.0, 2425.0, 2350.0, 2650.0];
            d.tr = 16.0;
            d.trs = 25.0;
            d.coart = 0.15;
            d.av = 44.0;
            d.af = 54.0;
            d.g = [0.0, 0.0, 60.0, 65.0, 0.0];
            d.ab = 0.0;
            d.dur = 89.0;
            d.min = 65.0;
        }
        Fon::M => {
            d.f1 = [300.0, 300.0];
            d.f2v = [830.0, 880.0, 1105.0, 1290.0, 1310.0];
            d.f3v = [2250.0, 2225.0, 2250.0, 2250.0, 2500.0];
            d.tr = 20.0;
            d.trs = 82.0;
            d.coart = 0.15;
            d.av = 51.5;
            d.dur = 79.0;
            d.min = 10.0;
        }
        Fon::N => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1600.0, 1590.0, 1580.0, 1720.0, 1930.0];
            d.f3v = [2600.0, 2600.0, 2600.0, 2600.0, 2725.0];
            d.tr = 25.0;
            d.trs = 34.0;
            d.coart = 0.15;
            d.av = 47.5;
            d.dur = 71.0;
            d.min = 10.0;
        }
        Fon::Ny => {
            d.f1 = [300.0, 300.0];
            d.f2v = [2090.0, 2090.0, 2045.0, 2100.0, 2300.0];
            d.f3v = [2800.0, 2800.0, 2900.0, 2850.0, 2950.0];
            d.tr = 31.0;
            d.trs = 80.0;
            d.coart = 0.3;
            d.av = 54.5;
            d.dur = 102.0;
            d.min = 12.0;
        }
        Fon::Ng => {
            d.av = 48.0;
        }
        Fon::L => {
            d.f1 = [300.0, 300.0];
            d.f2v = [1240.0, 1300.0, 1450.0, 1550.0, 1640.0];
            d.f3v = [2375.0, 2340.0, 2500.0, 2525.0, 2700.0];
            d.tr = 26.0;
            d.trs = 28.0;
            d.coart = 0.1;
            d.av = 50.0;
            d.dur = 62.0;
            d.min = 35.0;
        }
        // Erre uvular sonora.
        Fon::Ru => {
            d.f1 = [550.0, 470.0];
            d.f2v = [1100.0, 1070.0, 1180.0, 1230.0, 1440.0];
            d.f3v = [2625.0, 2550.0, 2600.0, 2575.0, 2625.0];
            d.tr = 42.0;
            d.trs = 45.0;
            d.coart = 0.2;
            d.av = 40.5;
            d.af = 41.0;
            d.g = [0.0, 65.0, 0.0, 60.0, 0.0];
            d.ab = 0.0;
            d.dur = 88.0;
            d.min = 35.0;
        }
        // Erre tras oclusiva sorda o «f»: casi sin voz, con roce.
        Fon::Gh => {
            d.f1 = [450.0, 445.0];
            d.f2v = [790.0, 940.0, 1230.0, 1380.0, 1530.0];
            d.f3v = [2340.0, 2300.0, 2475.0, 2260.0, 2510.0];
            d.tr = 68.0;
            d.trs = 50.0;
            d.coart = 0.6;
            d.av = 8.5;
            d.af = 50.0;
            d.g = [0.0, 65.0, 30.0, 50.0, 0.0];
            d.ab = 0.0;
            d.dur = 114.0;
            d.min = 50.0;
        }
        // Erre final tras vocal: pierde la voz y queda el roce con soplo.
        Fon::Jj => {
            d.f1 = [510.0, 480.0];
            d.f2v = [1130.0, 1030.0, 1300.0, 1300.0, 1310.0];
            d.f3v = [2600.0, 2600.0, 2600.0, 2600.0, 2600.0];
            d.tr = 46.0;
            d.trs = 30.0;
            d.coart = 0.1;
            d.av = 0.0;
            d.af = 54.5;
            d.g = [0.0, 65.0, 50.0, 50.0, 0.0];
            d.ab = 0.0;
            d.dur = 120.0;
            d.min = 66.0;
        }
        // «z» final de grupo: casi sin voz.
        Fon::Th => {
            d.sonora = true;
            d.f1 = [300.0, 300.0];
            d.f2v = [1600.0, 1580.0, 1600.0, 1600.0, 1605.0];
            d.f3v = [2600.0, 2600.0, 2600.0, 2600.0, 2600.0];
            d.tr = 31.0;
            d.trs = 30.0;
            d.coart = 0.15;
            d.av = 16.5;
            d.af = 63.0;
            d.g = [0.0, 0.0, 0.0, 50.0, 50.0];
            d.ab = 0.0;
            d.dur = 133.0;
            d.min = 36.0;
        }
        // «j» final de grupo: casi sin voz.
        Fon::Ch2 => {
            d.sonora = true;
            d.f1 = [300.0, 300.0];
            d.f2v = [1395.0, 1340.0, 1550.0, 1580.0, 1895.0];
            d.f3v = [2300.0, 2425.0, 2400.0, 2375.0, 2700.0];
            d.tr = 21.0;
            d.trs = 30.0;
            d.coart = 1.05;
            d.av = 24.5;
            d.af = 61.5;
            d.g = [0.0, 0.0, 60.0, 65.0, 0.0];
            d.ab = 0.0;
            d.dur = 94.0;
            d.min = 65.0;
        }
        // Soltura vocálica tras grupo final de obstruyente y líquida o nasal.
        Fon::Ra => {
            d.f1 = [450.0, 450.0];
            d.f2v = [1295.0, 1335.0, 1375.0, 1195.0, 1335.0];
            d.f3v = [2300.0, 2300.0, 2300.0, 2250.0, 2300.0];
            d.f4 = 3600.0;
            d.f5 = 3900.0;
            d.b = [120.0, 100.0, 150.0, 330.0];
            d.tr = 8.0;
            d.trs = 15.0;
            d.coart = 0.1;
            d.av = 33.5;
            d.dur = 20.0;
            d.min = 8.0;
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Letras y normalización
// ---------------------------------------------------------------------------

fn voc(c: char) -> bool {
    matches!(
        c,
        'a' | 'à' | 'â' | 'e' | 'é' | 'è' | 'ê' | 'ë' | 'i' | 'î' | 'ï' | 'o' | 'ô' | 'u' | 'ù' | 'û' | 'ü' | 'y' | 'œ' | 'æ'
    )
}

/// Normaliza letras de otros idiomas a la más parecida del francés.
fn normalizar(c: char) -> char {
    match c {
        'á' | 'ä' | 'ã' | 'å' => 'a',
        'í' | 'ì' | 'ÿ' => 'i',
        'ó' | 'ò' | 'ö' | 'õ' | 'ø' => 'o',
        'ú' => 'u',
        'ß' => 's',
        _ => c,
    }
}

// ---------------------------------------------------------------------------
// Letras
// ---------------------------------------------------------------------------

fn letra_fr(c: char) -> Option<String> {
    let simple = match c {
        'a' => "a",
        'b' => "bé",
        'c' => "cé",
        'd' => "dé",
        'e' => "e",
        'f' => "èfe",
        'g' => "gé",
        'h' => "ache",
        'i' => "i",
        'j' => "ji",
        'k' => "ka",
        'l' => "elle",
        'm' => "ème",
        'n' => "ène",
        'o' => "o",
        'p' => "pé",
        'q' => "cu",
        'r' => "erre",
        's' => "esse",
        't' => "té",
        'u' => "u",
        'v' => "vé",
        'w' => "double vé",
        'x' => "ixe",
        'y' => "i grec",
        'z' => "zède",
        'ç' => "cé cédille",
        'œ' => "e dans l'o",
        'æ' => "e dans l'a",
        'ß' => "eszett",
        'ñ' => "ène tilde",
        'ø' => "o barré",
        'å' => "a rond en chef",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = letra_fr(base)?;
    let m = match marca {
        1 => "accent aigu",
        2 => "accent grave",
        3 => "accent circonflexe",
        4 => "tréma",
        5 => "tilde",
        6 => "cédille",
        8 => "caron",
        _ => crate::tipografia::nombre_marca("fr", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

// ---------------------------------------------------------------------------
// Palabras átonas e interrogativas
// ---------------------------------------------------------------------------

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "alors", "avec", "chez", "contre", "dans", "de", "depuis", "donc", "en", "et", "jusque", "mais", "ou", "par",
    "pour", "sans", "selon", "sous", "sur", "vers", "à",
];

const INTERROGATIVAS: &[&str] = &[
    "qui", "que", "quoi", "où", "quand", "comment", "pourquoi", "combien", "quel", "quelle", "quels", "quelles",
    "lequel", "laquelle", "lesquels", "lesquelles", "qu'est", "qu'est-ce", "qu'", "auquel", "duquel",
];

// ---------------------------------------------------------------------------
// Números
// ---------------------------------------------------------------------------

const UNIDADES: [&str; 17] = [
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze", "treize",
    "quatorze", "quinze", "seize",
];
const DECENAS: [&str; 7] = ["", "dix", "vingt", "trente", "quarante", "cinquante", "soixante"];

/// 0..=99 en forma canónica («vingt et un», «soixante-dix», «quatre-vingts»).
/// `final_s`: «quatre-vingts» lleva «s» solo si nada le sigue.
fn hasta_99(n: u64, fem: bool, final_s: bool, s: &mut String) {
    let n = n as usize;
    let uno = if fem { "une" } else { "un" };
    match n {
        1 => s.push_str(uno),
        0..=16 => s.push_str(UNIDADES[n]),
        17..=19 => {
            s.push_str("dix-");
            s.push_str(UNIDADES[n - 10]);
        }
        20..=69 => {
            s.push_str(DECENAS[n / 10]);
            match n % 10 {
                0 => {}
                1 => {
                    s.push_str(" et ");
                    s.push_str(uno);
                }
                u => {
                    s.push('-');
                    s.push_str(UNIDADES[u]);
                }
            }
        }
        70..=79 => {
            s.push_str("soixante");
            if n == 71 {
                s.push_str(" et onze");
            } else {
                s.push('-');
                hasta_99((n - 60) as u64, false, false, s);
            }
        }
        80 => s.push_str(if final_s { "quatre-vingts" } else { "quatre-vingt" }),
        _ => {
            s.push_str("quatre-vingt-");
            if n == 81 {
                s.push_str(uno);
            } else {
                hasta_99((n - 80) as u64, false, false, s);
            }
        }
    }
}

/// 1..=999. `final_s`: «cents» y «vingts» llevan «s» si cierran el número.
fn hasta_999(n: u64, fem: bool, final_s: bool, s: &mut String) {
    let c = n / 100;
    let r = n % 100;
    if c > 0 {
        if c > 1 {
            s.push_str(UNIDADES[c as usize]);
            s.push(' ');
        }
        s.push_str(if c > 1 && r == 0 && final_s { "cents" } else { "cent" });
        if r > 0 {
            s.push(' ');
        }
    }
    if r > 0 {
        hasta_99(r, fem, final_s, s);
    }
}

/// Cardinal en su forma escrita canónica.
fn cardinal_fr(n: u64, fem: bool) -> String {
    if n == 0 {
        return "zéro".to_string();
    }
    let mut s = String::new();
    let mut resto = n;
    const GRANDES: [(u64, &str); 4] = [
        (1_000_000_000_000_000_000, "trillion"),
        (1_000_000_000_000_000, "billiard"),
        (1_000_000_000_000, "billion"),
        (1_000_000_000, "milliard"),
    ];
    let grupo = |k: u64, nombre: &str, s: &mut String| {
        if k == 0 {
            return;
        }
        if !s.is_empty() {
            s.push(' ');
        }
        hasta_999(k, false, true, s);
        s.push(' ');
        s.push_str(nombre);
        if k > 1 {
            s.push('s');
        }
    };
    for (valor, nombre) in GRANDES {
        let k = resto / valor;
        resto %= valor;
        grupo(k, nombre, &mut s);
    }
    let k = resto / 1_000_000;
    resto %= 1_000_000;
    grupo(k, "million", &mut s);
    let miles = resto / 1000;
    let r = resto % 1000;
    if miles > 0 {
        if !s.is_empty() {
            s.push(' ');
        }
        if miles > 1 {
            // «quatre-vingt mille», «deux cent mille»: sin «s».
            hasta_999(miles, false, false, &mut s);
            s.push(' ');
        }
        s.push_str("mille");
    }
    if r > 0 {
        if !s.is_empty() {
            s.push(' ');
        }
        hasta_999(r, fem, true, &mut s);
    }
    s
}

/// Palabras con hache aspirada o inicio que impide el enlace.
const SIN_ENLACE: &[&str] = &[
    "onze", "onzième", "oui", "huit", "huitième", "yaourt", "yaourts", "yoga", "yacht", "haricot", "haricots", "héros", "haut",
    "haute", "hauts", "hautes", "hauteur", "hibou", "hiboux", "honte", "hasard", "hache", "haine", "hall", "hamburger",
    "hamburgers", "handicap", "handicapé", "handicapés", "hareng", "harpe", "hausse", "hêtre", "heurter", "hockey", "hollande",
    "hollandais", "homard", "hongrie", "hongrois", "hors", "housse", "hurler", "hâte", "haie", "halte", "hamac", "hamster",
    "hanche", "hangar", "harcèlement", "hardi", "harnais", "hérisson", "hernie", "héron", "hiérarchie", "hochet", "hublot",
    "huée", "hutte", "hot", "hip", "hall", "hacker", "hashtag", "ouistiti", "ouistitis",
];

/// ¿Admite `p` un enlace con la consonante final de la palabra anterior?
fn empieza_vocal_enlace(p: &str) -> bool {
    if SIN_ENLACE.contains(&p) {
        return false;
    }
    match p.chars().next() {
        Some('y') => matches!(p, "y" | "yeux"),
        Some('h') => true,
        Some(c) => voc(c),
        None => false,
    }
}

fn empieza_vocal(p: &str) -> bool {
    if matches!(p, "huit" | "huitième" | "onze" | "onzième" | "hertz" | "yen" | "yens") {
        return false;
    }
    if p.starts_with("heure") || p.starts_with("homme") || p.starts_with("hectare") {
        return true;
    }
    p.chars().next().map(|c| voc(c) && c != 'y').unwrap_or(false)
}

fn es_numeral(p: &str) -> bool {
    UNIDADES.contains(&p) || DECENAS.contains(&p) || matches!(p, "une" | "cent" | "cents" | "mille" | "et" | "vingts")
}

/// Junta con «·» lo que forma un solo número menor que cien («vingt·et·un»,
/// «quatre·vingt·dix·neuf», «dix·sept»): se dice como una palabra, con un único
/// acento al final. Véase [`leer_numero`].
fn agrupar(pal: &[&str]) -> Vec<String> {
    let mut g: Vec<String> = Vec::with_capacity(pal.len());
    let mut i = 0;
    let es = |k: usize, lista: &[&str]| pal.get(k).is_some_and(|p| lista.contains(p));
    let unidad = |k: usize| pal.get(k).is_some_and(|p| UNIDADES[1..17].contains(p) || ORDINALES_SUELTOS.contains(p));
    let dieci = |k: usize| es(k, &["dix"]) && es(k + 1, &["sept", "huit", "neuf", "septième", "huitième", "neuvième"]);
    while i < pal.len() {
        let mut j = i + 1;
        if es(i, &["quatre"]) && es(i + 1, &["vingt", "vingts", "vingtième"]) {
            j = i + 2;
            if pal[i + 1] == "vingt" && unidad(j) {
                j += 1 + dieci(j) as usize;
            }
        } else if es(i, &["vingt", "trente", "quarante", "cinquante", "soixante"]) {
            if es(j, &["et"]) && es(j + 1, &["un", "une", "onze", "unième", "onzième"]) {
                j += 2;
            } else if unidad(j) {
                j += 1 + dieci(j) as usize;
            }
        } else if dieci(i) {
            j = i + 2;
        }
        g.push(pal[i..j].join("·"));
        i = j;
    }
    g
}

/// Ordinales que cierran un número compuesto: «vingt-deuxième».
const ORDINALES_SUELTOS: [&str; 16] = [
    "unième", "deuxième", "troisième", "quatrième", "cinquième", "sixième", "septième", "huitième", "neuvième", "dixième", "onzième",
    "douzième", "treizième", "quatorzième", "quinzième", "seizième",
];

/// Adapta una expresión generada aquí a como se dice de corrido: enlaces
/// («deux‿euros», «vingt‿et un») y formas ante consonante («six cents»,
/// «huit mille», «cinq cents»). Devuelve palabras separadas por espacios,
/// algunas con una marca tras apóstrofo que resuelve el diccionario.
fn enlazar(texto: &str) -> String {
    let sueltas: Vec<&str> = texto.split([' ', '-']).filter(|p| !p.is_empty()).collect();
    let pal = agrupar(&sueltas);
    let mut s = String::with_capacity(texto.len() + 8);
    for (i, p) in pal.iter().enumerate() {
        let sig = pal.get(i + 1).map(|x| x.split('·').next().unwrap_or("")).unwrap_or("");
        let hay = !sig.is_empty();
        let vocal = hay && empieza_vocal(sig);
        let marca = match p.rsplit('·').next().unwrap_or(p) {
            "six" | "dix" if hay => {
                if vocal {
                    "'v"
                } else {
                    "'c"
                }
            }
            "huit" if hay && !vocal => "'c",
            "cinq" if matches!(sig, "cent" | "cents" | "mille") => "'c",
            "deux" | "trois" if vocal => "'v",
            "vingt" | "cent" | "cents" | "vingts" | "un" if vocal && !es_numeral(sig) => "'v",
            "neuf" if matches!(sig, "heures" | "ans") => "'v",
            "premier" if vocal => "'v",
            _ => "",
        };
        if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(p);
        s.push_str(marca);
    }
    s
}

/// Ordinal canónico («premier», «vingt et unième», «quatre-vingtième»).
fn ordinal_fr(n: u64, fem: bool) -> Option<String> {
    if n == 0 {
        return None;
    }
    if n == 1 {
        return Some(if fem { "première" } else { "premier" }.to_string());
    }
    let c = cardinal_fr(n, false);
    let corte = c.rfind([' ', '-']).map(|k| k + 1).unwrap_or(0);
    let (cabeza, ultima) = c.split_at(corte);
    let raiz = match ultima {
        "un" => "un".to_string(),
        "cinq" => "cinqu".to_string(),
        "neuf" => "neuv".to_string(),
        "cents" => "cent".to_string(),
        "vingts" => "vingt".to_string(),
        u if u.ends_with("ions") || u.ends_with("ards") => u[..u.len() - 1].to_string(),
        u => u.strip_suffix('e').unwrap_or(u).to_string(),
    };
    Some(format!("{cabeza}{raiz}ième"))
}

const MESES: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre",
    "décembre",
];

// ---------------------------------------------------------------------------
// El idioma
// ---------------------------------------------------------------------------

/// Nombres de las letras, con los signos de la lectura aprendida.
const LETRAS: [&str; 26] = [
    "a1", "b e1", "s e1", "d e1", "eu1", "E1 f", "Z e1", "a1 S", "i1", "Z i1", "k a1", "E1 l", "E1 m", "E1 n", "o1", "p e1",
    "k y1", "E1 r", "E1 s", "t e1", "y1", "v e1", "d u0 b l x0 v e1", "i1 k s", "i0 g r E1 k", "z E1 d",
];

/// Los mismos nombres en Canadá.
const LETRAS_CA: [&str; 26] = [
    "A1", "b e1", "s e1", "d e1", "eu:1", "E1 f", "Z e1", "a1 S", "i1", "Z i1", "k A1", "E1 l", "E1 m", "E1 n", "o:1", "p e1",
    "k y1", "E:1 r", "E1 s", "t e1", "y1", "v e1", "d U0 b l v e1", "I1 k s", "i0 g r E1 k", "z E1 d",
];

/// Lecturas propias, que mandan sobre lo aprendido.
const PROPIAS: &[(&str, &str)] = &[("azimut", "a2 z i0 m y1 t"), ("azimuts", "a2 z i0 m y1 t"), ("explorer", "E2 k s p l c0 r e1")];

/// Consonantes de una palabra elidida («l'», «jusqu'») en los signos de la lectura.
fn elision(pref: &str) -> Option<&'static str> {
    Some(match pref {
        "l" => "l",
        "d" => "d",
        "j" => "Z",
        "n" => "n",
        "s" | "c" | "ç" => "s",
        "m" => "m",
        "t" => "t",
        "qu" => "k",
        "jusqu" => "Z y0 s k",
        "lorsqu" => "l c0 r s k",
        "puisqu" => "p H i0 s k",
        "quoiqu" => "k w a0 k",
        "quelqu" => "k E0 l k",
        "presqu" => "p r E0 s k",
        "aujourd" => "o2 Z u0 r d",
        _ => return None,
    })
}

/// Lee un número compuesto («vingt·deux», «quatre·vingt·dix·neuf»): lo que va
/// delante se dice sin acento y se une con lo que sigue como en ningún otro
/// caso: «vingt-deux» [vɛ̃tœdø], «vingt-quatre» [vɛ̃nkatʁ], «quatre-vingt-un» [katʁœvɛ̃ɛ̃].
fn leer_numero(l: &Lectura, numero: &str, out: &mut Vec<Seg>) {
    let partes: Vec<&str> = numero.split('·').filter(|p| !p.is_empty()).collect();
    if canadiense(l) {
        leer_numero_ca(l, &partes, out);
        return;
    }
    let mut k = 0;
    while k + 1 < partes.len() {
        let sig = partes[k + 1];
        let (previo, nexo): (&str, &str) = match partes[k] {
            "quatre" => {
                l.segmentos(&l.escrito("k a2 t r oe0"), out);
                k += 1;
                continue;
            }
            "vingt" if k > 0 => ("v E~0", ""),
            "vingt" if sig.starts_with("quatr") => ("v E~0", "n"),
            "vingt" => ("v E~", "t"),
            "trente" => ("t r a~", "t"),
            "quarante" => ("k a2 r a~0", "t"),
            "cinquante" => ("s E~2 k a~0", "t"),
            "soixante" => ("s w a2 s a~0", "t"),
            "dix" => ("d i0", if sig.starts_with("sept") { "" } else { "z" }),
            _ => ("", ""),
        };
        // La decena lleva un acento débil si el número tiene tres sílabas o más.
        let mut puente = "";
        if nexo == "t" {
            if sig == "et" {
                puente = "e0";
                k += 1;
            } else if ["deux", "troi", "douz"].iter().any(|x| sig.starts_with(x)) {
                puente = "oe0";
            }
        }
        let previo = if previo.ends_with('~') { format!("{previo}{}", if puente.is_empty() { 0 } else { 2 }) } else { previo.to_string() };
        l.segmentos(&l.escrito(&format!("{previo} {nexo} {puente}")), out);
        k += 1;
    }
    if let Some(&u) = partes.get(k) {
        l.palabra(if u == "vingts" { "vingt" } else { u }, PROPIAS, out);
    }
    // «Vingt-quatre» [vɛ̃nkatʁ]: la «e» final de los compuestos no suena nunca.
    if partes.len() > 1 && out.last().is_some_and(|s| s.fon == Fon::Schwa) {
        out.pop();
    }
}

/// La lectura es la del francés de Canadá.
fn canadiense(l: &Lectura) -> bool {
    l.sonido("eu:", 1).is_some()
}

/// Números compuestos en Canadá: la nasal de la decena es larga y se pega a lo
/// que sigue con una «n» («vingt-deux» [vɛ̃ːndøː]), y «dix» suena [dzi].
fn leer_numero_ca(l: &Lectura, partes: &[&str], out: &mut Vec<Seg>) {
    let mut k = 0;
    while k + 1 < partes.len() {
        let sig = partes[k + 1];
        let decena = match partes[k] {
            "quatre" => "k a2 t r oe0",
            "vingt" if k > 0 => "v E~0",
            "vingt" => "v E~0",
            "trente" => "t r a~0",
            "quarante" => "k a2 r a~0",
            "cinquante" => "s E~2 k a~0",
            "soixante" => "s w a2 s a~0",
            "dix" => "dz i0",
            _ => "",
        };
        l.segmentos(&l.escrito(decena), out);
        // Ante otra decena («quatre-vingt-dix-neuf») la nasal queda breve.
        if decena.ends_with("~0") && k + 2 >= partes.len() || sig == "et" {
            if let Some(s) = out.last_mut() {
                s.largo = true;
            }
        }
        let nexo = match (partes[k], sig) {
            ("dix", "huit" | "neuf") => "z",
            ("dix" | "quatre", _) => "",
            ("vingt", _) if k > 0 => "",
            (_, "et") => {
                k += 1;
                "t e0"
            }
            (_, "huit") => "ts",
            (_, "neuf") => "",
            _ => "n",
        };
        l.segmentos(&l.escrito(nexo), out);
        k += 1;
    }
    if let Some(&u) = partes.get(k) {
        l.palabra(if u == "vingts" { "vingt" } else { u }, PROPIAS, out);
    }
}

/// Lee una palabra sin guiones, quizá con apóstrofo («l'école») o con la marca
/// de las expresiones ya enlazadas («six'v», «huit'c»; véase [`enlazar`]).
fn leer(l: &Lectura, trozo: &str, out: &mut Vec<Seg>) {
    if trozo.contains('·') && !trozo.contains('\'') {
        leer_numero(l, trozo, out);
        return;
    }
    if let Some((p, marca)) = trozo.rsplit_once('\'') {
        if marca == "m" {
            l.segmentos(&l.escrito("s E1 n t"), out);
            return;
        }
        if matches!(marca, "v" | "c") && !p.is_empty() {
            leer_numero(l, p, out);
            let p = p.rsplit('·').next().unwrap_or(p);
            if canadiense(l) && matches!(p, "six" | "dix" | "huit" | "cinq") {
                // [sɪs] pero [si] fichiers y [siz] heures; la «q» no se pierde.
                if p == "cinq" {
                    return;
                }
                if let Some(v) = out.iter_mut().rev().find(|s| s.fon.es_vocal()) {
                    v.fon = Fon::I;
                }
            }
            let Some(u) = out.last_mut() else { return };
            match (p, marca) {
                ("six" | "dix", "v") => u.fon = Fon::Z,
                ("neuf", "v") => u.fon = Fon::V,
                ("six" | "dix" | "huit" | "cinq", _) => {
                    out.pop();
                }
                ("deux" | "trois" | "cents" | "vingts", "v") => out.push(Seg::nuevo(Fon::Z)),
                ("vingt" | "cent", "v") => out.push(Seg::nuevo(Fon::T)),
                ("un", "v") => out.push(Seg::nuevo(Fon::N)),
                _ => {}
            }
            return;
        }
    }
    // «quil», «quelle» sin apóstrofo: la primera se escribe mucho así.
    let mut resto = match trozo.trim_matches('\'') {
        "quil" => "qu'il",
        "quils" => "qu'ils",
        t => t,
    };
    let mut jusqu = false;
    while let Some((pre, r)) = resto.split_once('\'') {
        // En Canadá «jusqu'» y «puisqu'» guardan la vocal relajada de
        // «jusque» y «puisque».
        let signos = match pre {
            "jusqu" if canadiense(l) => Some("Z Y0 s k"),
            "puisqu" if canadiense(l) => Some("p H I0 s k"),
            _ => elision(pre),
        };
        jusqu = pre == "jusqu";
        match signos {
            Some(s) => {
                l.segmentos(&l.escrito(s), out);
                // En Canadá, «aujourd'hui» lleva la «dz» de «dur», y «t'y»,
                // la «ts» de «tu».
                if let (true, Some(d)) = (canadiense(l), out.last_mut()) {
                    d.fon = match d.fon {
                        Fon::D if r.starts_with("hui") => Fon::Dz,
                        Fon::T if pre == "t" && r == "y" => Fon::Ts,
                        f => f,
                    };
                }
            }
            None => {
                let antes = out.len();
                l.palabra(pre, PROPIAS, out);
                for s in out[antes..].iter_mut() {
                    s.acento = 0;
                }
            }
        }
        resto = r;
    }
    let letras = resto.chars().filter(|c| c.is_alphabetic()).count();
    if letras == 1 && !matches!(resto, "a" | "à" | "y" | "ô" | "où") || letras > 1 && !resto.chars().any(voc) {
        // Una letra suelta o una palabra sin vocales: se deletrea.
        for (k, c) in resto.chars().enumerate() {
            let antes = out.len();
            let c = super::diacritico(c).map(|x| x.0).unwrap_or(c);
            let letras = if l.sonido("eu:", 1).is_some() { &LETRAS_CA } else { &LETRAS };
            if let Some(t) = letras.get((c as usize).wrapping_sub('a' as usize)) {
                l.segmentos(&l.escrito(t), out);
            }
            if let Some(s) = out.get_mut(antes) {
                s.ini_palabra = k > 0;
            }
        }
        return;
    }
    l.palabra(resto, PROPIAS, out);
    // «Jusqu'à demain»: en Canadá es la «a» de la preposición, no la de «là».
    if let (true, "à", true, Some(s)) = (jusqu, resto, canadiense(l), out.last_mut()) {
        s.fon = Fon::A;
    }
}

/// Adjetivos (y alguna palabra más) que ante un nombre que empieza por vocal
/// suenan con su consonante final: «petit homme», «premier appel», «bon ami».
const ENLAZAN: &[(&str, &str)] = &[
    ("ancien", "n"), ("bon", "n"), ("cent", "t"), ("certain", "n"), ("charmant", "t"), ("dernier", "r"), ("excellent", "t"),
    ("grand", "t"), ("gros", "z"), ("haut", "t"), ("heureux", "z"), ("joyeux", "z"), ("léger", "r"), ("long", "g"), ("mauvais", "z"), ("méchant", "t"),
    ("moyen", "n"), ("nombreux", "z"), ("petit", "t"), ("plein", "n"), ("premier", "r"), ("prochain", "n"), ("saint", "t"),
    ("second", "t"), ("tout", "t"), ("vieux", "z"), ("vilain", "n"), ("vingt", "t"),
];

/// Palabras con fuerza que no son nombres: tras un adjetivo no se enlazan.
const NO_SON_NOMBRES: &[&str] = &[
    "ailleurs", "ainsi", "alors", "après", "assez", "aujourd'hui", "aussi", "autant", "avant", "elle", "elles", "encore", "enfin",
    "ensemble", "ensuite", "hier", "ici", "il", "ils", "on", "ou", "où",
];

/// Palabras átonas ante las que «mais» y «puis» suenan con su «s».
const TRAS_MAIS: &[&str] = &["il", "ils", "elle", "elles", "on", "un", "une", "en", "au", "aux", "aucun", "aucune"];

/// Las que preguntan suenan fuertes al abrir la frase: «où est-il».
const FUERTES_AL_ABRIR: &[&str] = &["que", "qui", "quoi", "quand", "où", "soit"];

/// «Quel est le problème»: tras ellas «quel» lleva siempre su acento.
const SER: &[&str] = &["est", "sont", "était", "étaient", "sera", "seront", "serait", "seraient", "fut", "furent", "soit"];

/// Preposiciones ante «quel»: «à quelle heure», «dans quel dossier».
const ANTE_QUEL: &[&str] = &["à", "de", "dans", "sur", "sous", "pour", "par", "avec", "en", "vers", "chez", "depuis", "selon", "n'importe"];

/// Dos palabras unidas con guion. El verbo y su pronombre se enlazan siempre:
/// «faut-il» [fotil], «allez-y» [alezi], «est-ce» [ɛs], «puis-je» [pɥiʒ].
fn unir_con_guion(l: &Lectura, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> Option<usize> {
    let ult = v.anterior.rsplit(['\'', '·']).next()?;
    let (enlace, ini) = match (ult, v.actual) {
        (_, "il" | "ils" | "elle" | "elles" | "on") if ult.ends_with(['t', 'd']) => (Fon::T, unir(l, v, segs, inicio)),
        ("pot", "au") | ("pied" | "prêt", "à") | ("avant", "hier") | ("peut", "être") => (Fon::T, unir(l, v, segs, inicio)),
        (_, "y" | "en") if ult.ends_with(['s', 'z', 'x']) => (Fon::Z, inicio),
        ("est", "ce") | (_, "je") => {
            // Pierden la «e»: «est-ce que» [ɛs kœ].
            let a = lectura::principio(segs, inicio);
            let ca = canadiense(l);
            // «Quand est-ce que» [kɑ̃t ˈɛs kœ]: en Francia el acento pasa al verbo.
            let pregunta = matches!(v.previa, "quand" | "où" | "qui" | "comment" | "pourquoi" | "combien") && !ca || matches!(v.previa, "lequel" | "laquelle");
            if pregunta && v.anterior == "est" {
                segs[a..inicio].iter_mut().filter(|s| s.fon.es_vocal()).for_each(|s| s.acento = 1);
                if matches!(v.previa, "quand" | "où" | "qui") {
                    let b = lectura::principio(segs, a);
                    segs[b..a].iter_mut().for_each(|s| s.acento = 0);
                }
            } else if matches!(ult, "est" | "ai" | "suis") && (v.anterior != "qu'est" || ca) || ca && matches!(ult, "puis" | "dois" | "peux" | "vais" | "fais") {
                segs[a..inicio].iter_mut().for_each(|s| s.acento = 0);
            }
            if segs.len() > inicio + 1 && segs.last().is_some_and(|s| s.fon.es_vocal()) {
                segs.pop();
            }
            // Lo que queda se une a la palabra anterior.
            segs[inicio..].iter_mut().for_each(|s| s.ini_palabra = false);
            return Some(segs.len());
        }
        _ => return None,
    };
    let modelo = Seg { acento: 0, ini_palabra: false, largo: false, nasal: false, ..*segs[..ini].last()? };
    if modelo.fon == enlace || enlace == Fon::T && modelo.fon == Fon::Ts {
        return Some(ini);
    }
    // «Parles-en» [paʁləz ɑ̃].
    let mut k = ini;
    if enlace == Fon::Z && k > 1 && segs[k - 2..k].iter().all(|s| !s.fon.es_vocal()) {
        segs.insert(k, Seg { fon: Fon::Schwa, ..modelo });
        k += 1;
    }
    segs.insert(k, Seg { fon: enlace, ..modelo });
    Some(k + 1)
}

/// En Canadá la «t» del enlace silba ante «il»: «quand il» [kɑ̃tsɪl].
fn silbar(l: &Lectura, actual: &str, segs: &mut [Seg], inicio: usize) {
    if !canadiense(l) {
        return;
    }
    if matches!(actual, "il" | "ils") && inicio > 0 && segs[inicio - 1].fon == Fon::T {
        segs[inicio - 1].fon = Fon::Ts;
    }
    if matches!(actual, "t'il" | "t'ils") && segs[inicio].fon == Fon::T {
        segs[inicio].fon = Fon::Ts;
    }
}

// ---------------------------------------------------------------------------
// Palabras que se escriben igual y suenan distinto
// ---------------------------------------------------------------------------

/// Sustituye una palabra ya puesta (`segs[desde..hasta]`) por lo que suena
/// `otra`. Devuelve dónde empieza ahora la siguiente.
fn como(l: &Lectura, otra: &str, segs: &mut Vec<Seg>, desde: usize, hasta: usize) -> usize {
    let mut v = Vec::with_capacity(12);
    leer(l, otra, &mut v);
    if v.is_empty() || desde >= hasta {
        return hasta;
    }
    let (ini, lexica) = (segs[desde].ini_palabra, segs[hasta - 1].lexica);
    v.iter_mut().for_each(|s| s.lexica = lexica);
    v[0].ini_palabra = ini;
    let n = v.len();
    segs.splice(desde..hasta, v);
    desde + n
}

/// «Est», el punto cardinal, con la consonante que lleve delante: «l'est», «d'est».
fn punto_cardinal(l: &Lectura, delante: Option<Fon>, segs: &mut Vec<Seg>, desde: usize, hasta: usize) -> usize {
    let fin = como(l, "leste", segs, desde, hasta);
    match delante {
        Some(f) => segs[desde].fon = f,
        None => {
            let ini = segs.remove(desde).ini_palabra;
            segs[desde].ini_palabra = ini;
            return fin - 1;
        }
    }
    fin
}

/// «Je sens», «tu ne les lis pas»: lo que va delante pide un verbo en singular.
fn tras_yo_o_tu(v: &Vecinas) -> bool {
    let persona = |w: &str| matches!(w, "je" | "tu" | "ne" | "me" | "te") || ["j'", "n'", "m'", "t'"].iter().any(|p| w.starts_with(p));
    let clitico = matches!(v.anterior, "le" | "la" | "les" | "lui" | "leur" | "y" | "en" | "nous" | "vous");
    persona(v.anterior) || clitico && persona(v.previa)
}

/// «Ils président», «elles ne se content pas», «ceux qui ferment»: un verbo en plural.
fn tras_ellos(v: &Vecinas) -> bool {
    let ellos = |w: &str| matches!(w, "ils" | "elles" | "ne" | "qui");
    let clitico = matches!(v.anterior, "se" | "le" | "la" | "les" | "lui" | "leur" | "y" | "en" | "me" | "te" | "nous" | "vous" | "n'y" | "n'en" | "s'y" | "s'en");
    ellos(v.anterior) || clitico && ellos(v.previa)
}

/// ¿Es un número escrito con letras? «Deux plus deux».
fn numeral(w: &str) -> bool {
    const N: &[&str] = &[
        "zéro", "un", "une", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze", "treize", "quatorze",
        "quinze", "seize", "vingt", "vingts", "trente", "quarante", "cinquante", "soixante", "cent", "cents", "mille",
    ];
    w.split(['·', '-']).all(|p| N.contains(&p))
}

/// Verbos en «-mer» cuyo plural es también un nombre: los demás en «-ment» son adverbios.
const EN_MENT: &[&str] = &["ferment"];

/// La palabra que llega (`segs[inicio..]`) tiene otra lectura por lo que lleva delante.
fn releer_nueva(l: &Lectura, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) {
    let fin = segs.len();
    if inicio >= fin {
        return;
    }
    let determina = |w: &str| matches!(w, "les" | "des" | "ses" | "mes" | "tes" | "ces" | "nos" | "vos" | "leurs" | "aux" | "deux" | "trois" | "quelques");
    match v.actual {
        // El verbo: «je me sens», «tu lis», «je vis». El nombre: «le sens», «un lis», «la vis».
        "sens" if tras_yo_o_tu(v) => como(l, "sang", segs, inicio, fin),
        "lis" if tras_yo_o_tu(v) => como(l, "lit", segs, inicio, fin),
        "vis" if !v.guion && !tras_yo_o_tu(v) && v.anterior != "qui" => como(l, "visse", segs, inicio, fin),
        "os" if determina(v.anterior) => como(l, "eau", segs, inicio, fin),
        "as" if determina(v.anterior) || matches!(v.anterior, "un" | "le" | "de" | "quatre" | "mon" | "ton" | "son") => como(l, "asse", segs, inicio, fin),
        // «En fait», pero «il en fait trop».
        "fait" if matches!(v.anterior, "en" | "au" | "de") && !matches!(v.previa, "il" | "ils" | "elle" | "elles" | "on" | "qui" | "ça" | "cela" | "tu" | "ne" | "nous" | "vous") => {
            como(l, "faite", segs, inicio, fin)
        }
        "est" if matches!(v.anterior, "nord" | "sud") => punto_cardinal(l, None, segs, inicio, fin),
        "d'est" => punto_cardinal(l, Some(Fon::D), segs, inicio, fin),
        "l'est" if matches!(v.anterior, "à" | "de" | "vers" | "dans" | "par" | "sur" | "pour" | "depuis" | "entre") => {
            punto_cardinal(l, Some(Fon::L), segs, inicio, fin)
        }
        "jean" if matches!(v.anterior, "saint" | "st") => como(l, "gens", segs, inicio, fin),
        "supporter" if !canadiense(l) && !matches!(v.anterior, "le" | "un" | "ce" | "du" | "au" | "mon" | "ton" | "son" | "chaque" | "aucun") => {
            como(l, "supportez", segs, inicio, fin)
        }
        w => {
            let (pref, base) = w.split_at(w.rfind('\'').map_or(0, |k| k + 1));
            let nasal = segs.last().is_some_and(|s| s.fon == Fon::An);
            let ellos = tras_ellos(v) || matches!(pref, "n'" | "s'");
            let raiz = base.strip_suffix("ent").is_some_and(|r| r.len() > 1 && r.chars().any(voc));
            if nasal && ellos && raiz && (!base.ends_with("ment") || EN_MENT.contains(&base)) {
                // «Ils président» suena como «il préside».
                como(l, &w[..w.len() - 2], segs, inicio, fin)
            } else if base.ends_with("tions") && (v.anterior == "nous" || v.previa == "nous" && matches!(v.anterior, "ne" | "le" | "la" | "les" | "y" | "en")) {
                // «Nous portions», pero «les portions».
                if let Some(k) = (inicio + 1..fin - 1).rev().find(|&k| segs[k].fon == Fon::J && segs[k - 1].fon == Fon::S) {
                    segs[k - 1].fon = if canadiense(l) { Fon::Ts } else { Fon::T };
                }
                fin
            } else {
                fin
            }
        }
    };
}

/// La palabra anterior tiene otra lectura por lo que lleva detrás, o conserva
/// la suya y no se une. Devuelve dónde empieza ahora la que llega.
fn releer_anterior(l: &Lectura, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> Option<usize> {
    let a = lectura::principio(segs, inicio);
    let acaba = |f: Fon| segs[..inicio].last().is_some_and(|s| s.fon == f);
    match v.anterior {
        // «Lis ce texte», «vis-à-vis», «Jean-Pierre».
        "lis" if v.previa.is_empty() => Some(como(l, "lit", segs, a, inicio)),
        "vis" if v.guion && v.actual == "à" => {
            let k = como(l, "vie", segs, a, inicio);
            segs.insert(k, Seg { fon: Fon::Z, acento: 0, ini_palabra: false, largo: false, nasal: false, ..segs[k - 1] });
            Some(k + 1)
        }
        "jean" if v.guion => Some(como(l, "gens", segs, a, inicio)),
        // «Des fils électriques»: alambres y no hijos.
        "fils" if matches!(v.actual, "électriques" | "conducteurs" | "métalliques" | "dentaires" | "téléphoniques" | "rss") => Some(como(l, "file", segs, a, inicio)),
        // «Deux plus deux» y «plus que jamais», pero «il n'y a plus que».
        // «Voir plus en détail», «il travaille plus avec lui» [plys]; si niega ya no la lleva.
        "plus" if acaba(Fon::S) && (numeral(v.previa) && numeral(v.actual) || v.actual == "que" || v.actual.starts_with("qu'")) => Some(inicio),
        "plus" if acaba(Fon::S) && matches!(v.actual, "en" | "avec") && !v.abre => Some(inicio),
        "fait" if v.actual == "que" && v.previa == "le" => Some(como(l, "faite", segs, a, inicio)),
        "fait" if acaba(Fon::T) && matches!(v.previa, "en" | "au" | "de") => Some(inicio),
        "est" if v.guion && v.actual == "ouest" => Some(punto_cardinal(l, None, segs, a, inicio)),
        "est" | "l'est" | "d'est" if acaba(Fon::T) => Some(inicio),
        // «Ils sont tous là», «tous ont accepté» [tus]; «tous types de» [tu].
        "tous" if !canadiense(l) => {
            let verbo = ["ons", "ez", "ont", "ent"].iter().any(|f| v.previa.ends_with(f)) || matches!(v.previa, "sommes" | "êtes" | "nous" | "vous" | "eux" | "ils" | "y");
            let numero = numeral(v.actual);
            let determina = matches!(v.actual, "les" | "ces" | "mes" | "tes" | "ses" | "nos" | "vos" | "leurs" | "ceux");
            let plural = v.actual.ends_with(['s', 'x']) && !l.es_atona(v.actual) && !NO_SON_NOMBRES.contains(&v.actual);
            if determina || numero || plural && !verbo && !empieza_vocal_enlace(v.actual) {
                return None;
            }
            if plural && !verbo {
                let k = como(l, "tout", segs, a, inicio);
                segs.insert(k, Seg { fon: Fon::Z, acento: 0, ini_palabra: false, largo: false, nasal: false, ..segs[k - 1] });
                return Some(k + 1);
            }
            Some(inicio)
        }
        _ => None,
    }
}

/// Ante «et» llevan su acento y no se enlazan: «vous et moi», «mon et ton».
const PRONOMBRES: &[&str] = &[
    "je", "tu", "il", "elle", "on", "nous", "vous", "ils", "elles", "moi", "toi", "lui", "eux", "soi", "me", "te", "se", "un", "une", "mon", "ton",
    "son", "ma", "ta", "sa", "mes", "tes", "ses", "nos", "vos", "leur", "leurs",
];

/// Une dos palabras: formas débiles, enlaces («les amis») y caída de la «e»
/// final ante vocal («reste ici»).
fn unir(l: &Lectura, vecinas: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> usize {
    let (anterior, actual) = (vecinas.anterior, vecinas.actual);
    if anterior.ends_with("'v") || anterior.ends_with("'c") || anterior.ends_with("'m") {
        return inicio;
    }
    let a = lectura::principio(segs, inicio);
    match anterior {
        // «Est-ce que», «puis-je»: ya han perdido la «e».
        "ce" | "je" if vecinas.tras_guion => return inicio,
        "à" if canadiense(l) => {
            segs[a..inicio].iter_mut().for_each(|s| (s.fon, s.acento) = (Fon::A, 0));
            return inicio;
        }
        // «Jusqu'à demain»: la misma «a» de la preposición, no la de «là».
        "jusqu'à" | "jusqu’à" if canadiense(l) && inicio > a => {
            segs[a..inicio].iter_mut().for_each(|s| s.acento = 0);
            segs[inicio - 1].fon = Fon::A;
            return inicio;
        }
        "tous" if canadiense(l) && matches!(actual, "les" | "ces" | "mes" | "tes" | "ses" | "nos" | "vos" | "leurs" | "ceux") => {
            segs.drain(a + 2..inicio);
            segs[a + 1].fon = Fon::U;
            segs[a + 1].acento = 0;
            return a + 2;
        }
        _ => {}
    }
    // «d'un», «qu'est-ce», «vingt·six»: manda la última parte.
    let ult = anterior.rsplit(['\'', '-', '·']).next().unwrap_or(anterior);
    // «Il y a», «il n'y a pas».
    if ult == "y" {
        segs[a..inicio].iter_mut().for_each(|s| s.acento = 0);
        return inicio;
    }
    // «Le son distant» es un sonido y no «su».
    if ult == "son" && matches!(vecinas.previa, "un" | "le" | "du" | "ce" | "au" | "aucun" | "chaque" | "sans") {
        return inicio;
    }
    let compuesto = anterior.contains('·');
    let prefijo = match anterior.len() > ult.len() && (compuesto || anterior[..anterior.len() - ult.len()].ends_with('\'')) {
        true => {
            let mut v = Vec::new();
            leer(l, ult, &mut v);
            (inicio - a).saturating_sub(v.len())
        }
        false => 0,
    };
    // Los números compuestos no se debilitan («vingt-quatre fichiers» [vɛ̃nkatʁ])
    // ni las palabras que preguntan al abrir la frase («où est-il»).
    let cual = matches!(ult, "quel" | "quelle" | "quels" | "quelles");
    let pregunta = vecinas.abre && (FUERTES_AL_ABRIR.contains(&ult) || ult == "si" && canadiense(l));
    // «Quel est», «à quelle heure»; en Canadá, siempre que abre la frase. «Quel
    // que soit» no pregunta.
    let destaca = vecinas.abre && (canadiense(l) || SER.contains(&actual)) || !canadiense(l) && ANTE_QUEL.contains(&vecinas.previa);
    let fuerte = pregunta || cual && destaca && (canadiense(l) || !actual.starts_with("qu"));
    let debilitar = |vocal: bool, segs: &mut Vec<Seg>| match compuesto || fuerte {
        true => inicio,
        false => l.debilitar_ante(vocal, ult, segs, a + prefijo, inicio),
    };
    let sin_enlace = SIN_ENLACE.contains(&actual);
    // «Dans et hors» se enlaza; «pas et», «sont et», no.
    // Tampoco ante «ou»: «un ou deux», «trois ou quatre», «les uns ou les autres».
    let ante_et = actual == "et" && !matches!(ult, "vingt" | "en" | "dans" | "des" | "aux" | "sans" | "chez" | "sous" | "après" | "dès")
        || actual == "ou" && !matches!(ult, "en" | "dans" | "sans" | "chez" | "sous" | "après" | "dès");
    if ante_et && prefijo == 0 && PRONOMBRES.contains(&ult) {
        if let Some(s) = segs[a..inicio].iter_mut().rev().find(|s| s.fon.es_vocal()) {
            s.acento = 1;
        }
        return inicio;
    }
    // Ante el pronombre de otra oración solo se enlazan las que la abren:
    // «quand il arrive», pero «quand il est tard on ferme».
    let sujeto = !vecinas.guion && matches!(actual, "il" | "ils" | "on" | "elle" | "elles");
    // «Chez nous on mange tard», «sans elle», «ce n'est pas elle».
    let ante_ella = ult.ends_with('t') && l.es_atona(ult) || matches!(ult, "chez" | "sans" | "après" | "dans" | "sous" | "des" | "dès" | "pas" | "plus" | "suis");
    let enlaza = matches!(ult, "quand" | "dont" | "tant" | "mais" | "puis" | "nous" | "vous" | "plus") || matches!(actual, "elle" | "elles") && ante_ella;
    let suelta = ante_et || sujeto && !enlaza;
    if ult == "cinq" && matches!(actual, "cent" | "cents") && !canadiense(l) && segs[inicio - 1].fon == Fon::K {
        segs.remove(inicio - 1);
        return inicio - 1;
    }
    // «Il est où ?» no se enlaza.
    let vocal = segs.get(inicio).map(|s| s.fon.es_vocal() || matches!(s.fon, Fon::J | Fon::W | Fon::Hw)).unwrap_or(false)
        && empieza_vocal_enlace(actual)
        && !(ult == "est" && actual == "où");
    // «Quelqu'un à qui parler», «l'un avec l'autre»: solo se enlazan con su verbo.
    if vocal && matches!(anterior, "quelqu'un" | "l'un") && !matches!(actual, "est" | "a" | "était" | "avait" | "ont" | "sont" | "aura" | "sera") {
        return inicio;
    }
    // En Canadá: «neuf cents» [nœ sɑ̃] y «quatre mille» [katʁ mɪl].
    if canadiense(l) && inicio > a + 1 && matches!(actual, "cent" | "cents" | "mille") {
        if ult == "neuf" && actual != "mille" && segs[inicio - 1].fon == Fon::F {
            segs.remove(inicio - 1);
            segs[inicio - 2].largo = false;
            return inicio - 1;
        }
        if ult == "quatre" && segs[inicio - 1].fon == Fon::Schwa {
            segs.remove(inicio - 1);
            return inicio - 1;
        }
    }
    // Seis, diez y ocho: ante consonante pierden la última; ante vocal, [z].
    // La vocal, que en Canadá es relajada ante consonante, queda libre: [si].
    let abrir = |segs: &mut Vec<Seg>| {
        if let Some(v) = segs[a..inicio].iter_mut().rev().find(|s| s.fon.es_vocal()).filter(|v| v.fon == Fon::Ih) {
            v.fon = Fon::I;
        }
    };
    if matches!(ult, "six" | "dix") && segs[inicio - 1].fon == Fon::S {
        if vocal && !suelta {
            abrir(segs);
            segs[inicio - 1].fon = Fon::Z;
        } else if !l.es_atona(actual) {
            abrir(segs);
            segs.remove(inicio - 1);
            return inicio - 1;
        }
        return inicio;
    }
    if ult == "huit" && (ante_et || !vocal && l.es_atona(actual)) {
        return inicio;
    }
    if ult == "huit" && !vocal && !sin_enlace && !actual.starts_with('h') && segs[inicio - 1].fon == Fon::T && !l.es_atona(actual) {
        abrir(segs);
        segs.remove(inicio - 1);
        return inicio - 1;
    }
    if ult == "neuf" && matches!(actual, "ans" | "heures") && segs[inicio - 1].fon == Fon::F {
        segs[inicio - 1].fon = Fon::V;
        return inicio;
    }
    // El pronombre pospuesto no se enlaza («vont-ils arriver») y lleva el acento
    // del grupo si el verbo lo lleva («faut-il» [fotˈil], pero «est-il» [ɛtil]).
    if (vecinas.tras_guion || anterior.starts_with("t'")) && matches!(ult, "il" | "ils" | "elle" | "elles" | "on" | "nous" | "vous") {
        let verbo = segs[..a].iter().rev().find(|s| s.fon.es_vocal()).is_some_and(|s| s.acento > 0) && !canadiense(l);
        if anterior.starts_with("t'") || verbo && !matches!(ult, "nous" | "vous") {
            return inicio;
        }
        return debilitar(false, segs);
    }
    // «Quelles options» [kɛlz ɔpsjɔ̃], también con acento.
    if vocal && fuerte && cual && ult.ends_with('s') && !suelta {
        segs.insert(inicio, Seg { fon: Fon::Z, acento: 0, ini_palabra: false, largo: false, nasal: false, ..segs[inicio - 1] });
        return inicio + 1;
    }
    if vocal && !suelta {
        // «pas un lien», «quand il»: enlaces de palabras que no son átonas.
        let con = match ult {
            "pas" | "parfois" if !l.es_atona(actual) || matches!(actual, "un" | "une" | "être" | "elle" | "elles" | "eux") => Some(Fon::Z),
            "mais" if TRAS_MAIS.contains(&actual) || actual == "eux" => Some(Fon::Z),
            "puis" if TRAS_MAIS[..7].contains(&actual) => Some(Fon::Z),
            "mis" if actual == "à" => Some(Fon::Z),
            // Con el adverbio se enlazan al cerrar la frase, si sigue un infinitivo (`rematar`).
            "pouvez" if matches!(actual, "en" | "y") => Some(Fon::Z),
            "avons" => Some(Fon::Z),
            "sommes" if vecinas.previa == "nous" => Some(Fon::Z),
            // «Il avait un chien», «ils avaient échoué».
            "avait" | "avaient" => Some(Fon::T),
            "désormais" if !vecinas.abre && actual != "en" => Some(Fon::Z),
            // «Il vaut mieux attendre», «c'est mieux ainsi»; no «mieux adapté» ni «mieux y aller».
            "mieux" if !matches!(actual, "y" | "et" | "ou" | "à" | "en") && !participio(actual) => Some(Fon::Z),
            // «Quand il arrive», pero «quand arrive-t-il» y «quand ai-je dit».
            "quand" if (l.es_atona(actual) || NO_SON_NOMBRES.contains(&actual)) && !HABER_Y_SER.contains(&actual) => Some(Fon::T),
            "ont" => Some(Fon::T),
            "comment" if actual == "allez" => Some(Fon::T),
            "dont" | "tant" if TRAS_MAIS.contains(&actual) || matches!(actual, "y" | "aucune") => Some(Fon::T),
            "accent" if matches!(actual, "aigu" | "aigus") => Some(Fon::T),
            "haut" if actual == "en" && vecinas.previa == "de" => Some(Fon::T),
            "temps" if actual == "à" && vecinas.previa == "de" => Some(Fon::Z),
            // «Je n'ai rien entendu», «il ne voit rien ici»; suelta al abrir: «rien ici».
            "rien" if actual == "entendu" || !vecinas.abre && !l.es_atona(actual) && !matches!(vecinas.previa, "plus" | "pas") => Some(Fon::N),
            _ => None,
        };
        // «Non identifié» [nɔn idɑ̃tifje].
        if ult == "non" && prefijo == 0 && !l.es_atona(actual) && !NO_SON_NOMBRES.contains(&actual) {
            let mut v = Vec::new();
            l.segmentos(&l.escrito("n c0 n"), &mut v);
            v[0].ini_palabra = segs[a].ini_palabra;
            let n = v.len();
            segs.splice(a..inicio, v);
            return a + n;
        }
        // «Vingt et un ans» [vɛ̃teɛ̃nɑ̃].
        if compuesto && ult == "un" && !l.es_atona(actual) && !NO_SON_NOMBRES.contains(&actual) {
            segs.insert(inicio, Seg { fon: Fon::N, acento: 0, ini_palabra: false, largo: false, nasal: false, ..segs[inicio - 1] });
            return inicio + 1;
        }
        if let Some(&(_, c)) = ENLAZAN.iter().find(|x| x.0 == ult) {
            // «Tout ou rien», «le tout est», «pas du tout important», «dire tout en
            // utilisant» y «tout effacer»: es pronombre o nombre y va suelto.
            let suelto = matches!(actual, "ou" | "y" | "avec" | "ira" | "iront")
                || matches!(vecinas.previa, "le" | "du")
                || actual == "en" && infinitivo(vecinas.previa)
                || vecinas.abre && infinitivo(actual);
            if ult == "tout" && suelto {
                return debilitar(false, segs);
            }
            let nombre = !l.es_atona(actual) && !NO_SON_NOMBRES.contains(&actual);
            // «Tout à fait», «petit à petit», «de haut en bas».
            let hecha = con.is_some() || actual == "à" && (ult == "tout" || ult == "petit" && a == 0);
            if nombre || hecha {
                let ini = debilitar(vocal, segs);
                let ultimo = segs[ini - 1];
                let mut v = Vec::new();
                if c == "n" && ultimo.fon.es_vocal() {
                    // La vocal deja de ser nasal: «bon» [bɔ̃], «bon ami» [bɔn ami].
                    l.segmentos(&l.escrito(if ult == "bon" { "c1 n" } else { "E1 n" }), &mut v);
                    v[0] = Seg { fon: v[0].fon, nasal: false, ..ultimo };
                    segs.splice(ini - 1..ini, v);
                    return ini + 1;
                }
                l.segmentos(&l.escrito(c), &mut v);
                if v.first().map(|s| s.fon == ultimo.fon).unwrap_or(true) {
                    return ini;
                }
                segs.insert(ini, Seg { ini_palabra: false, contenido: ultimo.contenido, tonal: ultimo.tonal, lexica: ultimo.lexica, ..v[0] });
                return ini + 1;
            }
            return debilitar(vocal, segs);
        }
        // Un plural solo se enlaza con lo que lo acompaña, que también está en
        // plural: «extensions incompatibles», no «pages et liens» ni «enfants arrivent».
        if con.is_none() && plural_suelto(l, ult) {
            let plural = actual.ends_with(['s', 'x']) && !l.es_atona(actual) && !NO_SON_NOMBRES.contains(&actual);
            if !plural {
                if segs[inicio - 1].fon == Fon::Schwa {
                    segs.remove(inicio - 1);
                    return inicio - 1;
                }
                return inicio;
            }
            let modelo = Seg { acento: 0, ini_palabra: false, largo: false, nasal: false, ..segs[inicio - 1] };
            // «Les livres anciens» [livʁəz ɑ̃sjɛ̃]; en Canadá, sin la vocal ([liːvʁz]), salvo «autres».
            let mut k = inicio;
            let con_vocal = !canadiense(l) || ult == "autres";
            if k > a + 2 && matches!(segs[k - 1].fon, Fon::L | Fon::Ru) && es_obstruyente(segs[k - 2].fon) && con_vocal {
                segs.insert(k, Seg { fon: Fon::Schwa, ..modelo });
                k += 1;
            }
            segs.insert(k, Seg { fon: Fon::Z, ..modelo });
            return k + 1;
        }
        if let Some(f) = con {
            let ini = debilitar(vocal, segs);
            if segs[ini - 1].fon != f && segs[ini - 1].fon != Fon::Ts {
                segs.insert(ini, Seg::nuevo(f));
                return ini + 1;
            }
            return ini;
        }
    }
    // «En savoir plus ou…», «il n'apparaît plus en braille», «jamais à pied».
    let sin = match ult {
        "plus" => matches!(actual, "ou" | "et" | "en" | "avec"),
        "jamais" => matches!(actual, "à" | "avec" | "elle" | "elles" | "eux"),
        _ => false,
    };
    let ini = debilitar(vocal && !suelta && !sin, segs);
    // «Peut être activé»: en Francia, átona ante vocal.
    if vocal && ult == "être" && !canadiense(l) {
        segs[a..ini].iter_mut().for_each(|s| s.acento = 0);
    }
    // Ante hache aspirada («les héros») no hay enlace: se quita la consonante.
    let mut ini = ini;
    if segs.get(ini).map(|s| s.fon.es_vocal()).unwrap_or(false) {
        if !vocal && sin_enlace && ini > a + 1 && !segs[ini - 1].fon.es_vocal() && l.leer(ult).map(|s| s.len() + a + prefijo < ini).unwrap_or(false) {
            segs.remove(ini - 1);
            ini -= 1;
        } else if vocal && ini > a + 2 && segs[ini - 1].fon == Fon::Schwa {
            segs.remove(ini - 1);
            ini -= 1;
        }
    }
    // La «e» final se oye tras dos consonantes si sigue otra y una sílaba con
    // acento («porte bleue», pero «force majeure») y ante hache aspirada
    // («flèche haute»).
    let muda = ult.strip_suffix('s').or(ult.strip_suffix("nt")).unwrap_or(ult);
    let fuerte = segs[ini.min(segs.len())..].iter().find(|s| s.fon.es_nucleo()).map(|s| s.acento == 1).unwrap_or(false);
    let importa = anterior == "n'importe" && matches!(actual, "quel" | "quelle" | "quels" | "quelles");
    if !vocal && fuerte && muda.ends_with('e') && (importa || !l.es_atona(actual)) && !l.es_atona(ult) && ini > a + 1 {
        let cons = |k: usize| segs.get(k).map(|s| !s.fon.es_vocal() && !matches!(s.fon, Fon::J | Fon::W | Fon::Hw | Fon::Schwa)).unwrap_or(false);
        // En Canadá solo entre dos líquidas: «suivre la page», pero «texte grec» [tɛkst gʁɛk].
        // «Forme», «terme»: tras [ʁm] no se oye nunca.
        let erre_eme = ini > a + 1 && segs[ini - 1].fon == Fon::M && segs[ini - 2].fon == Fon::Ru;
        // Con guion también: «garde-robe», «couvre-feu».
        if cons(ini - 1) && (cons(ini - 2) || actual.starts_with('h')) && !erre_eme && (!canadiense(l) || vecinas.guion) {
            let s = Seg { fon: Fon::Schwa, acento: 0, nasal: false, largo: false, ini_palabra: false, ..segs[ini - 1] };
            segs.insert(ini, s);
            ini += 1;
        }
    }
    if !vocal && canadiense(l) && !vecinas.guion && muda.ends_with('e') && ini > a + 2 + (segs[ini - 1].fon == Fon::Schwa) as usize && ult != "quatre" {
        let liquida = |f: Fon| matches!(f, Fon::L | Fon::Ru);
        let tiene = segs[ini - 1].fon == Fon::Schwa;
        let k = ini - 1 - tiene as usize;
        // También tras «rl»: «il parle lentement».
        if liquida(segs[k].fon) && (es_obstruyente(segs[k - 1].fon) || segs[k - 1].fon == Fon::Ru) {
            let sigue = segs.get(ini).is_some_and(|s| liquida(s.fon));
            if sigue && !tiene {
                segs.insert(ini, Seg { fon: Fon::Schwa, acento: 0, nasal: false, largo: false, ini_palabra: false, ..segs[ini - 1] });
                ini += 1;
            } else if !sigue && tiene {
                segs.remove(ini - 1);
                ini -= 1;
                // «Votre» [vɔtʁ], «entre» [ɑ̃tʁ].
                if l.es_atona(ult) {
                    segs[a..ini].iter_mut().for_each(|s| s.acento = 0);
                }
            }
        }
    }
    // El verbo con su pronombre: «parle-moi» [paʁlə mwa], «cherche-le»,
    // «porte-la». Tras dos consonantes la «e» se oye siempre, en Francia y en
    // Canadá.
    if vecinas.guion && !vocal && muda.ends_with('e') && TRAS_VERBO.contains(&actual) && ini > a + 1 {
        let cons = |k: usize| segs.get(k).is_some_and(|s| !s.fon.es_vocal() && !matches!(s.fon, Fon::J | Fon::W | Fon::Hw | Fon::Schwa));
        if cons(ini - 1) && cons(ini - 2) {
            segs.insert(ini, Seg { fon: Fon::Schwa, acento: 0, nasal: false, largo: false, ini_palabra: false, ..segs[ini - 1] });
            ini += 1;
        }
    }
    ini
}

/// Pronombres que van tras el verbo unidos con guion: «donne-moi», «prends-le».
const TRAS_VERBO: &[&str] = &["moi", "toi", "le", "la", "les", "lui", "leur", "nous", "vous", "là"];

/// En Canadá tienen vocal larga, y la pierden cuando van sin acento de frase:
/// «pas encore» [ɑ̃ːkɔːʁ], «il est encore là» [ɑ̃kɔʁ]. La tabla de fuerza las
/// da con 2 cuando llevan ese acento y con 1 cuando no.
const SE_ACORTAN: &[&str] = &[
    "encore", "toujours", "seulement", "aussi", "beaucoup", "correctement", "également", "automatiquement", "directement", "allons",
    "avons", "l'avons", "devons", "voyons", "pouvons", "faisons", "voulons", "savons", "seront", "devront", "viendrai", "verrai",
];

/// Formas de «avoir» y «être» que piden el pronombre detrás: «quand ai-je».
const HABER_Y_SER: &[&str] = &["ai", "as", "a", "avons", "avez", "ont", "es", "sommes", "êtes", "sont", "suis"];

/// Participios que no acaban en «-é» y empiezan por vocal.
const PARTICIPIOS: &[&str] = &[
    "inclus", "incluse", "incluses", "ouvert", "ouverte", "ouverts", "ouvertes", "offert", "offerte", "offerts", "offertes", "entendu",
    "entendue", "entendus", "entendues", "attendu", "attendue", "attendus", "attendues", "obtenu", "obtenue", "obtenus", "obtenues",
    "apparu", "apparue", "apparus", "apparues", "appris", "apprise", "apprises", "acquis", "acquise", "acquises", "admis", "admise",
    "admises", "émis", "émise", "émises", "omis", "omise", "omises", "établi", "établie", "établis", "établies", "inattendu",
    "inattendue", "inattendus", "inattendues",
];

/// «Annoncé», «affichées», «inclus»: participio que puede seguir a su nombre.
fn participio(w: &str) -> bool {
    let raiz = w.strip_suffix('s').unwrap_or(w);
    let raiz = raiz.strip_suffix('e').unwrap_or(raiz);
    raiz.len() > 2 && raiz.ends_with('é') && !matches!(w, "été" | "côté" | "côtés" | "idée" | "idées" | "année" | "années" | "entrée" | "entrées" | "arrivée")
        || PARTICIPIOS.contains(&w)
}

/// Palabras en «-er», «-ir» y «-re» que no son infinitivos.
const NO_INFINITIVOS: &[&str] = &[
    "autre", "votre", "notre", "entre", "contre", "quatre", "encore", "hier", "premier", "dernier", "entier", "cher", "hiver", "mer",
    "pour", "sur", "leur", "par", "car", "or", "titre", "nombre", "ordre", "livre", "centre", "membre", "chiffre", "lettre", "fenêtre",
    "heure", "nature", "lecture", "ouverture", "fermeture", "barre", "mémoire", "histoire", "liste", "autour", "toujours", "ailleurs",
    "plusieurs", "particulier", "clavier", "fichier", "dossier", "papier", "premiers", "bouclier", "métier", "mètre", "paramètre",
    "caractère", "manière", "première", "dernière", "lumière", "arrière", "derrière", "genre", "libre", "propre", "faible", "simple",
];

/// «Venir», «être», «afficher»: lo parece por su final.
fn infinitivo(w: &str) -> bool {
    w.len() > 3 && (w.ends_with("er") || w.ends_with("ir") || w.ends_with("re")) && !NO_INFINITIVOS.contains(&w)
}

/// Adverbios que el verbo que rige un infinitivo lleva pegados: «peut aussi venir».
fn adverbio_medio(w: &str) -> bool {
    matches!(w, "aussi" | "également" | "encore" | "alors" | "ensuite" | "ainsi") || w.len() > 7 && w.ends_with("ment")
}

/// Formas sueltas de los verbos que rigen un infinitivo.
const RIGEN: &[&str] = &[
    "peux", "peut", "peuvent", "dois", "doit", "doivent", "veux", "veut", "veulent", "faut", "sais", "sait", "savent", "vais", "vas",
    "vont", "viens", "vient", "viennent", "fais", "fait", "font", "faites", "crois", "croit", "croient", "vois", "voit", "voient",
    "serez", "aurez",
];

/// Y sus raíces con final regular: «pouvez», «devrait», «voulaient», «laissent».
const RAICES_RIGEN: &[&str] = &[
    "pouv", "pourr", "dev", "devr", "voul", "voudr", "fall", "faudr", "sav", "saur", "all", "ven", "viendr", "fais", "fer", "croy",
    "voy", "verr", "laiss", "regard",
];

/// Consonante con que «peut», «pouvez» o «devraient» se enlazan con su adverbio
/// cuando detrás va el infinitivo: «il peut aussi venir» [pøt osi vəniʁ].
fn rige(w: &str) -> Option<Fon> {
    let regular = || {
        RAICES_RIGEN.iter().any(|r| w.strip_prefix(r).is_some_and(|f| matches!(f, "ons" | "ez" | "ais" | "ait" | "aient" | "ont" | "ent")))
    };
    match RIGEN.contains(&w) || regular() {
        true if w.ends_with(['t', 'd']) => Some(Fon::T),
        true => Some(Fon::Z),
        false => None,
    }
}

/// Pronombres a los que se pega «ne»: «je ne sais pas» [ʒœn sɛ pa].
const ANTE_NE: &[&str] =
    &["je", "tu", "nous", "vous", "lui", "eux", "cela", "ça", "ceci", "quoi", "moi", "toi", "soi", "ceux", "celui"];

/// De ellos, los que llevan su acento cuando se les pega «ne».
const FUERTES_ANTE_NE: &[&str] = &["ça", "cela", "ceci", "quoi", "ceux", "celui"];

/// Lo que se funde tras «tout»: «tout le monde» [tul mɔ̃d], «tout de suite».
const TRAS_TOUT: &[&str] = &["même", "monde", "suite", "temps"];

/// Palabras en «-ant» que no hacen de nombre ni de adjetivo.
const NO_NOMBRES_ANT: &[&str] =
    &["autant", "avant", "cependant", "concernant", "durant", "partant", "pendant", "pourtant", "quant", "suivant", "tant", "étant"];

/// Solo hacen de nombre tras «le»: «pas le pouvoir», «pas le suivant».
const NOMBRES_TRAS_LE: &[&str] = &["car", "envers", "partant", "pendant", "pouvoir", "suivant", "vouloir"];

/// Solo hacen de nombre tras «de»: «pas de fait», «pas de lundi».
const NOMBRES_TRAS_DE: &[&str] = &[
    "as", "est", "fait", "franco", "gratis", "gratos", "idem", "illico", "incognito", "jeudi", "lundi", "mardi", "mercredi",
    "mollo", "out", "piano", "primo", "quasi", "samedi", "vendredi", "vis",
];

/// Adverbios en «-ment» ante los que «pas de» y «pas le» no se funden; los
/// demás acabados así cuentan como nombres («pas de changement»).
const ADVERBIOS_MENT: &[&str] = &[
    "absolument", "actuellement", "affreusement", "apparemment", "approximativement", "assurément", "attentivement",
    "automatiquement", "autrement", "brièvement", "brusquement", "carrément", "certainement", "clairement",
    "comment", "complètement", "confortablement", "constamment", "contrairement", "correctement", "dangereusement",
    "difficilement", "différemment", "directement", "doucement", "durement", "décidément", "définitivement",
    "délibérément", "désespérément", "développement", "effectivement", "entièrement", "essentiellement",
    "evidemment", "exactement", "facilement", "finalement", "forcément", "fortement", "franchement", "généralement",
    "génétiquement", "habituellement", "heureusement", "immédiatement", "incroyablement", "instantanément",
    "intentionnellement", "justement", "largement", "lentement", "longuement", "légèrement", "malheureusement",
    "merveilleusement", "mutuellement", "naturellement", "nettement", "normalement", "notamment", "nécessairement",
    "officiellement", "parfaitement", "particulièrement", "personnellement", "physiquement", "pleinement",
    "politiquement", "potentiellement", "pratiquement", "principalement", "probablement", "profondément",
    "proprement", "prudemment", "précisément", "précédemment", "publiquement", "rapidement", "rarement",
    "relativement", "récemment", "réellement", "régulièrement", "sacrément", "seulement", "sexuellement",
    "simplement", "soigneusement", "spécialement", "spécifiquement", "subitement", "suffisamment", "séparément",
    "sérieusement", "sûrement", "techniquement", "tellement", "temporairement", "totalement", "tranquillement",
    "uniquement", "vachement", "violemment", "vivement", "volontairement", "vraiment", "véritablement", "également",
    "émotionnellement", "énormément", "éternellement", "étonnamment", "éventuellement", "évidemment",
];

/// ¿Hace de nombre o de adjetivo la palabra que sigue a «pas de», «pas le» o
/// «beaucoup de»? Ante ellos el artículo y la preposición pierden la vocal y
/// se pegan a la palabra anterior: «pas de chance» [pad ʃɑ̃s], «pas le temps»
/// [pal tɑ̃]; ante un verbo o un adverbio, no: «pas le faire», «pas de très».
fn nominal(w: &str, clitico: &str) -> bool {
    let propia = match clitico {
        "le" => NOMBRES_TRAS_LE,
        _ => NOMBRES_TRAS_DE,
    };
    // De «porte-clés» cuenta la primera parte.
    let w = w.split('-').next().unwrap_or(w);
    if propia.contains(&w) || w == "weekend" {
        return true;
    }
    // Las clases de palabra son las de la melodía; múltiplo de ocho, nombre o adjetivo.
    let resto = CLASES.de(w, false) % 8;
    if resto == 0 {
        return true;
    }
    if w.ends_with("ant") {
        return !NO_NOMBRES_ANT.contains(&w);
    }
    if resto == 6 && w.ends_with("ment") {
        return !ADVERBIOS_MENT.contains(&w);
    }
    w.ends_with("sses") && !matches!(w, "fasses" | "puisses" | "laisses")
}

/// ¿Se funde con la palabra anterior el clítico `k` («ne», «de», «le», «ce»)?
/// Pierde la vocal y su consonante cierra la sílaba de antes: «je ne sais pas»
/// [ʒœn sɛ pa], «pas de chance» [pad ʃɑ̃s], «tout le monde» [tul mɔ̃d], «c'est ce
/// que» [sɛs kœ]. No lo hace ante una forma con apóstrofo («je ne l'ai pas») ni
/// ante su misma consonante («je ne nie pas», «pas de doute», «c'est ce soir»).
fn se_funde(c: &[Puesta], segs: &[Vec<Seg>], k: usize) -> bool {
    let w = |i: usize| c.get(i).map_or("", |p| p.palabra);
    let clitico = w(k);
    if k == 0 || !matches!(clitico, "ne" | "de" | "le" | "ce") || segs[k].len() != 2 || !segs[k][1].fon.es_vocal() {
        return false;
    }
    // «Dis-je ne»: sin vocal delante no hay sílaba que cerrar.
    if !segs[k - 1].last().is_some_and(|s| s.fon.es_vocal()) {
        return false;
    }
    let entera = w(k - 1);
    let previa = entera.rsplit(['\'', '’']).next().unwrap_or(entera);
    let sig = w(k + 1);
    let Some(abre) = segs.get(k + 1).and_then(|v| v.first()).map(|s| s.fon) else { return false };
    if sig.contains(['\'', '’']) {
        return false;
    }
    match clitico {
        "ne" => abre != Fon::N && ANTE_NE.contains(&previa),
        "ce" => matches!(previa, "est" | "tout") && !matches!(abre, Fon::S | Fon::Z) || sig == "que" && matches!(entera, "jusqu'à" | "jusqu’à"),
        _ => {
            let choca = match clitico {
                "le" => abre == Fon::L,
                _ => matches!(abre, Fon::D | Fon::T),
            };
            // «Rendez-vous» es un nombre, aunque «rendez» solo sea verbo.
            let nombre = nominal(sig, clitico) || sig == "rendez" && w(k + 2) == "vous";
            !choca && (previa == "tout" && TRAS_TOUT.contains(&sig) || (previa == "pas" || previa == "beaucoup" && clitico == "de") && nombre)
        }
    }
}

/// Preposiciones que abren el complemento de un participio: «annoncé par»,
/// «affichés dans». Con ellas el participio es verbo y no adjetivo.
const PESADAS: &[&str] = &[
    "par", "pour", "dans", "sur", "avec", "sans", "entre", "depuis", "comme", "via", "sous", "vers", "chez", "contre", "pendant", "selon",
    "grâce",
];

/// Participios cortos tras su nombre: «le texte lu», «leur manifeste mis à jour».
const PARTICIPIOS_CORTOS: &[&str] = &[
    "lu", "lue", "lus", "lues", "mis", "mise", "mises", "lié", "liée", "liés", "liées", "vu", "vue", "vus", "vues", "pris", "prise",
    "prises", "fait", "faite", "faits", "faites", "dit", "dite", "dits", "dites",
];

/// Plural que solo se enlaza con el adjetivo que lo acompaña: «gestes», «appels»;
/// no los adverbios ni las palabras con enlace propio («pas», «plus», «mais»).
fn plural_suelto(l: &Lectura, w: &str) -> bool {
    let propio = matches!(
        w,
        "désormais" | "jamais" | "mieux" | "moins" | "plus" | "toujours" | "très" | "pas" | "parfois" | "mais" | "puis" | "mis" | "temps"
    );
    w.ends_with(['s', 'x']) && !propio && !l.es_atona(w) && (l.solo_enlaza(w) || !l.cambia(w))
}

/// Oclusivas y fricativas que forman grupo con «l» y «r».
fn es_obstruyente(f: Fon) -> bool {
    matches!(f, Fon::P | Fon::B | Fon::T | Fon::D | Fon::K | Fon::G | Fon::F | Fon::V)
}

impl Idioma for Frances {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    fn lectura_aprendida(&self) -> Option<&'static Lectura> {
        (self.lectura)()
    }
    fn fuerza(&self) -> Option<&'static Fuerza> {
        if self.codigo == "fr-CA" { fuerza::fr_ca() } else { fuerza::fr() }
    }
    fn clases(&self) -> Option<&'static Clases> {
        Some(self.clases)
    }

    fn rasgos(&self) -> Rasgos {
        // Sin aspiración, ritmo silábico y una melodía algo más amplia; las
        // duraciones y los datos de cada fonema, medidos en la referencia.
        Rasgos {
            aspirar: false,
            paso_ms: 1.0,
            ajuste: Some(ajuste_fr),
            proporcion: [0.95, 0.6, 0.33],
            final_tonica: [2.46, 1.86, 1.78],
            final_atona: 0.3,
            final_consonante: 1.24,
            soplo_final: 70.0,
            deslizada_final: 0.99,
            inicio_neutro: false,
            // Melodía y ritmo ajustados con medidas propias.
            tonos: Some(self.tonos),
            plantillas: Some(self.plantillas),
            colas: crate::colas::de(self.codigo),
            ..Rasgos::default()
        }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        emojis_fr()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        // Limpieza: minúsculas, apóstrofo recto, solo letras, «'» y «-».
        let limpia: String = palabra
            .chars()
            .flat_map(|c| c.to_lowercase())
            .map(|c| if c == '’' { '\'' } else { normalizar(c) })
            .filter(|&c| c.is_alphabetic() || matches!(c, '\'' | '-' | '·'))
            .collect();
        let Some(l) = (self.lectura)() else { return };
        for (k, trozo) in limpia.split('-').filter(|t| t.chars().any(|c| c.is_alphabetic())).enumerate() {
            let antes = out.len();
            leer(l, trozo, out);
            if let Some(s) = out.get_mut(antes) {
                s.ini_palabra = k > 0;
            }
        }
    }

    fn atona(&self, _palabra: &str) -> bool {
        // Las palabras se debilitan al recibir otra detrás (`unir`).
        false
    }

    fn fonemas_en(&self, palabra: &str, previa: &str, mayuscula: bool, out: &mut Vec<Seg>) {
        // El nombre propio y no los pantalones; «une vis», «des mentions».
        let suena = match palabra {
            "jean" if mayuscula || previa.is_empty() => "gens",
            "vis" if previa.is_empty() => "visse",
            "mentions" => "mention",
            _ => palabra,
        };
        if suena != palabra {
            return self.fonemas(suena, out);
        }
        // «se fier à lui» es verbo; «je suis fier», adjetivo.
        let papel = if matches!(previa, "se" | "me" | "te" | "nous" | "vous" | "y") { Papel::Verbo } else { Papel::Dudoso };
        if !(self.lectura)().map(|l| l.segun_papel(palabra, papel, out)).unwrap_or(false) {
            self.fonemas(palabra, out);
        }
    }

    fn releer(&self, previa: &str, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        // «Il n'y a plus» niega: la «s» no suena. «Rien de plus», sí.
        // «De temps en temps» [də tɑ̃zɑ̃ tɑ̃].
        if previa == "de" && anterior == "temps" && actual == "en" {
            segs.insert(inicio, Seg { fon: Fon::Z, acento: 0, ini_palabra: false, largo: false, nasal: false, ..segs[inicio - 1] });
            return inicio + 1;
        }
        let niega = |w: &str| w == "ne" || w.starts_with("n'");
        if actual == "plus" && (niega(previa) || niega(anterior) || anterior == "non") && segs.last().map(|s| s.fon == Fon::S).unwrap_or(false) {
            segs.pop();
            // La «u» relajada de Canadá queda libre.
            if let Some(s) = segs.last_mut().filter(|s| s.fon == Fon::Iu) {
                s.fon = Fon::Y;
            }
        }
        inicio
    }

    fn remata(&self) -> bool {
        true
    }

    /// Lo que depende de la palabra que viene detrás de la siguiente, o de
    /// cómo han quedado los acentos de la cláusula.
    fn rematar(&self, c: &[Puesta], segs: &mut [Vec<Seg>], _arranque: Arranque) -> Vec<usize> {
        let Some(l) = (self.lectura)() else { return Vec::new() };
        let mut cambiadas = Vec::new();
        let w = |k: usize| c.get(k).map_or("", |p| p.palabra);
        for k in 0..c.len().saturating_sub(1) {
            // «N'est», «l'un»: manda la última parte.
            let ult = w(k).rsplit(['\'', '’']).next().unwrap_or(w(k));
            let (sig, tras) = (w(k + 1), w(k + 2));
            let Some(&fin) = segs[k].last() else { continue };
            let Some(&abre) = segs[k + 1].first() else { continue };
            let vocal = (abre.fon.es_vocal() || matches!(abre.fon, Fon::J | Fon::W | Fon::Hw)) && empieza_vocal_enlace(sig);
            let n = segs[k].len();
            let suelta = Seg { acento: 0, ini_palabra: false, largo: false, nasal: false, ..fin };
            // El participio con su complemento es verbo: «annoncé par la commande».
            let verbal = participio(sig) && PESADAS.contains(&tras);
            let niega = c[..k].iter().any(|p| p.palabra == "ne" || p.palabra.starts_with("n'"));
            let antes = n;
            match ult {
                // «Il peut aussi venir» [pøt], «vous pouvez également choisir» [puvez].
                _ if vocal && adverbio_medio(sig) && infinitivo(tras) && rige(ult).is_some_and(|f| f != fin.fon || ult == "faites") => {
                    if let Some(f) = rige(ult) {
                        segs[k].push(Seg { fon: f, ..suelta });
                    }
                }
                // «Il n'y a rien à faire» [ʁjɛ̃n a fɛʁ].
                "rien" if sig == "à" && tras == "faire" && fin.fon != Fon::N => segs[k].push(Seg { fon: Fon::N, ..suelta }),
                // «N'est plus annoncé», «n'a plus envie»: sin enlace; «n'est plus
                // annoncé par la commande», con él.
                "plus" if vocal && niega && fin.fon == Fon::Z && n > 2 && (participio(sig) && !verbal || matches!(sig, "envie" | "y")) => {
                    segs[k].pop();
                }
                "désormais" | "parfois" if vocal && fin.fon == Fon::Z && participio(sig) && !verbal => {
                    segs[k].pop();
                }
                // «Les gestes effectués sur un bord»: el plural no se enlaza con
                // el participio que lleva complemento.
                _ if vocal && verbal && fin.fon == Fon::Z && n > 2 && plural_suelto(l, ult) => {
                    let mut sola = Vec::with_capacity(12);
                    self.fonemas(ult, &mut sola);
                    if sola.len() < n && sola.last().is_none_or(|s| s.fon != Fon::Z || segs[k][n - 2].fon == Fon::Z) {
                        segs[k].pop();
                    }
                }
                _ => {}
            }
            // La «e» que `unir` puso tras dos consonantes («texte grec») no se
            // oye si la siguiente ha quedado débil, ni tras un nombre que no va
            // con ella: «la liste vient», «le texte plus récent», «le texte lu».
            let n = segs[k].len();
            let muda = ult.strip_suffix('s').or(ult.strip_suffix("nt")).unwrap_or(ult);
            let puesta = n > 2
                && self.codigo != "fr-CA"
                && muda.ends_with('e')
                && segs[k][n - 1].fon == Fon::Schwa
                && !segs[k][n - 2].fon.es_vocal()
                && !segs[k][n - 3].fon.es_vocal()
                && !(matches!(segs[k][n - 2].fon, Fon::L | Fon::Ru) && es_obstruyente(segs[k][n - 3].fon));
            // «Lorsque», «presque» la llevan siempre.
            let propia = || {
                let mut sola = Vec::with_capacity(12);
                self.fonemas(ult, &mut sola);
                sola.last().is_some_and(|s| s.fon == Fon::Schwa)
            };
            // «Parle-moi»: con guion la lleva siempre.
            if puesta && !vocal && !c[k + 1].guion && !propia() {
                let ele_eme = segs[k][n - 2].fon == Fon::M && segs[k][n - 3].fon == Fon::L;
                let mas = c[k + 2..].iter().any(|p| p.fuerza > 0);
                let nombre = c[k].clase % 8 == 0;
                let aparte = mas && (c[k + 1].clase % 8 == 1 || matches!(sig, "plus" | "si" | "moins" | "très"));
                if c[k + 1].fuerza == 0 || !ele_eme && nombre && (aparte || PARTICIPIOS_CORTOS.contains(&sig)) {
                    segs[k].pop();
                }
            }
            if segs[k].len() != antes {
                cambiadas.push(k);
            }
        }
        // «Je ne sais pas» [ʒœn sɛ pa], «pas de chance» [pad ʃɑ̃s]: la palabrita
        // pierde la vocal y su consonante se va con la palabra anterior.
        for k in 1..c.len() {
            if !se_funde(c, segs, k) {
                continue;
            }
            // «Ça ne marche pas» [sˈan]: el demostrativo va con su acento; «je»,
            // «tu», «nous», «vous», «moi», «lui» siguen sin él.
            let previa = w(k - 1).rsplit(['\'', '’']).next().unwrap_or("");
            if w(k) == "ne" && FUERTES_ANTE_NE.contains(&previa) && segs[k - 1].iter().all(|s| s.acento != 1) {
                if let Some(i) = (0..segs[k - 1].len()).rev().find(|&i| segs[k - 1][i].fon.es_nucleo()) {
                    segs[k - 1][i].acento = 1;
                    segs[k - 1].iter_mut().for_each(|s| (s.contenido, s.tonal) = (true, 0));
                    if !cambiadas.contains(&(k - 1)) {
                        cambiadas.push(k - 1);
                    }
                }
            }
            let anterior = segs[k - 1][segs[k - 1].len() - 1];
            let cierre = Seg { acento: 0, ini_palabra: false, contenido: anterior.contenido, tonal: anterior.tonal, lexica: anterior.lexica, ..segs[k][0] };
            segs[k] = vec![cierre];
            if !cambiadas.contains(&k) {
                cambiadas.push(k);
            }
        }
        // En Canadá la palabra que va sin acento de frase pierde las vocales
        // largas: «il est encore là» [ɑ̃kɔʁ], «à peu près» [pø].
        if self.codigo == "fr-CA" {
            for k in 0..c.len() {
                let corta = match c[k].fuerza {
                    0 => w(k) != "faire",
                    1 => SE_ACORTAN.contains(&w(k)),
                    _ => false,
                };
                // Con ese acento la vocal es tan larga como en la palabra sola:
                // «l'un d'eux est parti» [dø:].
                if !corta && c[k].fuerza > 0 && segs[k].iter().any(|s| !s.largo && s.acento == 1) {
                    let mut sola = Vec::with_capacity(12);
                    self.fonemas(w(k), &mut sola);
                    let nucleos = |v: &[Seg]| (0..v.len()).filter(|&i| v[i].fon.es_nucleo()).collect::<Vec<_>>();
                    let (mios, suyos) = (nucleos(&segs[k]), nucleos(&sola));
                    let mut cambia = false;
                    if mios.len() == suyos.len() {
                        for (&i, &j) in mios.iter().zip(&suyos) {
                            if sola[j].largo && !segs[k][i].largo && sola[j].fon == segs[k][i].fon && sola[j].nasal == segs[k][i].nasal {
                                segs[k][i].largo = true;
                                cambia = true;
                            }
                        }
                    }
                    if cambia && !cambiadas.contains(&k) {
                        cambiadas.push(k);
                    }
                    continue;
                }
                if !corta || !segs[k].iter().any(|s| s.largo && s.fon.es_nucleo()) {
                    continue;
                }
                let n = segs[k].len();
                for i in 0..n {
                    if segs[k][i].largo && segs[k][i].fon.es_nucleo() {
                        segs[k][i].largo = false;
                        // «Toujours» [tuʒʊʁ]: la vocal corta ante erre final se relaja.
                        if segs[k][i].fon == Fon::U && i + 2 == n && segs[k][i + 1].fon == Fon::Ru {
                            segs[k][i].fon = Fon::Uh;
                        }
                    }
                }
                if !cambiadas.contains(&k) {
                    cambiadas.push(k);
                }
            }
        }
        cambiadas
    }

    fn enlazar_vecinas(&self, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        let Some(l) = (self.lectura)() else { return inicio };
        let mut inicio = inicio;
        // «Quand est-il parti»: ante el verbo con su pronombre no hay enlace.
        if v.guion && v.previa == "quand" && matches!(v.actual, "il" | "ils" | "elle" | "elles" | "on") {
            let a = lectura::principio(segs, inicio);
            if a > 1 && segs[a - 1].fon == Fon::T {
                segs.remove(a - 1);
                inicio -= 1;
            }
        }
        releer_nueva(l, v, segs, inicio);
        let releida = releer_anterior(l, v, segs, inicio);
        let con_guion = || if v.guion { unir_con_guion(l, v, segs, inicio) } else { None };
        let ini = match releida.or_else(con_guion) {
            Some(i) => i,
            None => unir(l, v, segs, inicio),
        };
        silbar(l, v.actual, segs, ini);
        ini
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        // «D'où», «jusqu'où», «qu'est-ce».
        let sola = palabra.rsplit(['\'', '’']).next().unwrap_or(palabra);
        INTERROGATIVAS.contains(&palabra) || INTERROGATIVAS.contains(&sola) || palabra.starts_with("qu'est")
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    fn cardinal(&self, n: u64, femenino: bool) -> String {
        enlazar(&cardinal_fr(n, femenino))
    }

    fn cardinal_ante(&self, n: u64, femenino: bool) -> String {
        enlazar(&cardinal_fr(n, femenino))
    }

    fn genero_tras_numero(&self, palabra: &str) -> Option<bool> {
        crate::genero::frances(palabra)
    }

    /// «Vingt-quatre», «quatre-vingt-dix-neuf», «deux-cent-vingt-et-un».
    fn unido(&self, c: &[char], i: usize) -> Option<(String, usize)> {
        // «A-t-il»: la «t» se pega al pronombre.
        if matches!(c[i], 't' | 'T') && i > 0 && c[i - 1] == '-' && c.get(i + 1) == Some(&'-') {
            let p: String = c[i + 2..].iter().take_while(|x| x.is_alphabetic()).flat_map(|x| x.to_lowercase()).collect();
            if matches!(p.as_str(), "il" | "ils" | "elle" | "elles" | "on") {
                return Some((format!("t'{p}"), i + 2 + p.chars().count()));
            }
        }
        const MENORES: [&str; 26] = [
            "un", "une", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze", "treize", "quatorze",
            "quinze", "seize", "vingt", "vingts", "trente", "quarante", "cinquante", "soixante", "septante", "huitante", "nonante",
        ];
        const MAYORES: [&str; 3] = ["cent", "cents", "mille"];
        let (mut t, mut k, mut n) = (String::new(), i, 0);
        let mut menor = false;
        loop {
            let largo = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
            let p: String = c[k..k + largo].iter().collect::<String>().to_lowercase();
            let ordinal = n > 0 && p.ends_with("ième");
            let es_menor = MENORES.contains(&p.as_str()) || ordinal || p == "et" && menor;
            if !es_menor && !MAYORES.contains(&p.as_str()) {
                return None;
            }
            if n > 0 {
                t.push(if menor && es_menor { '·' } else { ' ' });
            }
            t.push_str(&p);
            (menor, n, k) = (es_menor, n + 1, k + largo);
            if c.get(k) != Some(&'-') || !c.get(k + 1).is_some_and(|x| x.is_alphabetic()) {
                break;
            }
            k += 1;
        }
        // «Cent-un» no; «dix-un» tampoco es un número, pero nadie lo escribe.
        (n > 1 && !t.ends_with("et")).then(|| (enlazar(&t), k))
    }

    /// «Deux et demi», «trois et un quart».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        let parte = match (a, b) {
            (1, 2) => "demi",
            (1, 3) => "un tiers",
            (2, 3) => "deux tiers",
            (1, 4) => "un quart",
            (3, 4) => "trois quarts",
            _ => return None,
        };
        Some(enlazar(&format!("{} et {parte}", cardinal_fr(entero?, false))))
    }

    fn ordinal(&self, n: u64, femenino: bool) -> Option<String> {
        if n >= 1_000_000_000 {
            return None;
        }
        ordinal_fr(n, femenino).map(|o| enlazar(&o))
    }

    fn sufijo_ordinal(&self, resto: &[char]) -> Option<(usize, bool)> {
        // Del más largo al más corto: «1er», «1re», «1ère», «2e», «2ème», «2nd».
        const SUFIJOS: [(&str, bool); 16] = [
            ("ièmes", false),
            ("ième", false),
            ("èmes", false),
            ("emes", false),
            ("ères", true),
            ("ème", false),
            ("eme", false),
            ("ère", true),
            ("nde", true),
            ("ers", false),
            ("res", true),
            ("er", false),
            ("re", true),
            ("nd", false),
            ("es", false),
            ("e", false),
        ];
        match resto.first() {
            Some('º') => return Some((1, false)),
            Some('ª') => return Some((1, true)),
            _ => {}
        }
        for (suf, fem) in SUFIJOS {
            let n = suf.chars().count();
            if resto.len() >= n && suf.chars().zip(resto.iter()).all(|(a, &b)| a == b) {
                return Some((n, fem));
            }
        }
        None
    }

    fn letra(&self, c: char) -> Option<String> {
        letra_fr(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "point",
            ',' => "virgule",
            ';' => "point virgule",
            ':' => "deux points",
            '-' => "tiret",
            '_' => "tiret bas",
            '/' => "barre oblique",
            '\\' => "barre oblique inverse",
            '|' => "barre verticale",
            '(' => "parenthèse ouvrante",
            ')' => "parenthèse fermante",
            '[' => "crochet ouvrant",
            ']' => "crochet fermant",
            '{' => "accolade ouvrante",
            '}' => "accolade fermante",
            '<' => "inférieur à",
            '>' => "supérieur à",
            '=' => "égal",
            '+' => "pluss",
            '*' => "astérisque",
            '#' => "dièse",
            '%' => "pour cent",
            '‰' => "pour mille",
            '$' => "dollar",
            '€' => "euro",
            '£' => "livre",
            '¥' => "yen",
            '¢' => "cent",
            '&' => "et commercial",
            '@' => "arobase",
            '!' => "point d'exclamation",
            '¡' => "point d'exclamation inversé",
            '?' => "point d'interrogation",
            '¿' => "point d'interrogation inversé",
            '"' => "guillemet",
            '\'' => "apostrophe",
            '`' => "accent grave",
            '´' => "accent aigu",
            '^' => "accent circonflexe",
            '~' => "tilde",
            '¨' => "tréma",
            '°' => "degré",
            'º' => "ordinal masculin",
            'ª' => "ordinal féminin",
            '×' => "multiplié par",
            '÷' => "divisé par",
            '±' => "pluss ou moins",
            '−' => "moins",
            '½' => "un demi",
            '¼' => "un quart",
            '¾' => "trois quarts",
            '²' => "au carré",
            '³' => "au cube",
            '¹' => "exposant un",
            '…' => "points de suspension",
            '—' => "tiret cadratin",
            '–' => "tiret demi-cadratin",
            '•' => "puce",
            '·' => "point médian",
            '§' => "paragraphe",
            '¶' => "pied de mouche",
            '©' => "copyright",
            '®' => "marque déposée",
            '™' => "marque commerciale",
            'µ' => "micro",
            '«' => "guillemet ouvrant",
            '»' => "guillemet fermant",
            '“' => "guillemet anglais ouvrant",
            '”' => "guillemet anglais fermant",
            '‘' => "apostrophe ouvrante",
            '’' => "apostrophe fermante",
            '←' => "flèche gauche",
            '→' => "flèche droite",
            '↑' => "flèche haut",
            '↓' => "flèche bas",
            '↔' => "flèche gauche droite",
            '⇒' => "implique",
            '✓' | '✔' => "coche",
            '✗' | '✘' => "croix",
            '≠' => "différent de",
            '≤' => "inférieur ou égal à",
            '≥' => "supérieur ou égal à",
            '≈' => "environ égal à",
            '∞' => "infini",
            '√' => "racine carrée",
            'π' => "pi",
            '¬' => "négation",
            '¦' => "barre verticale brisée",
            '†' => "obèle",
            '‡' => "double obèle",
            '★' => "étoile noire",
            '☆' => "étoile blanche",
            '■' => "carré noir",
            '□' => "carré blanc",
            '●' => "cercle noir",
            '○' => "cercle blanc",
            '▲' => "triangle noir",
            '▼' => "triangle noir inversé",
            '♪' => "note de musique",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "mm" => "messieurs",
            "mme" => "madame",
            "mmes" => "mesdames",
            "mlle" => "mademoiselle",
            "mlles" => "mesdemoiselles",
            "dr" => "docteur",
            "pr" | "prof" => "professeur",
            "mgr" => "monseigneur",
            "st" => "saint",
            "ste" => "sainte",
            "etc" => "et cétéra",
            "ex" => "exemple",
            "cf" => "confère",
            "env" => "environ",
            "max" => "maximum",
            "tél" => "téléphone",
            "av" => "avenue",
            "bd" | "boul" => "boulevard",
            "pl" => "place",
            "rte" => "route",
            "appt" => "appartement",
            "dép" | "dépt" => "département",
            "cie" => "compagnie",
            "sté" => "société",
            "ets" => "établissements",
            "chap" => "chapitre",
            "fig" => "figure",
            "réf" => "référence",
            "éd" => "édition",
            "pp" => "pages",
            "vs" => "versus",
            "nb" => "nota béné",
            "ps" => "post scriptum",
            "svp" => "s'il vous plaît",
            "stp" => "s'il te plaît",
            "rdv" => "rendez-vous",
            "qqch" => "quelque chose",
            "qqn" => "quelqu'un",
            "bcp" => "beaucoup",
            "tjs" => "toujours",
            "janv" => "janvier",
            "févr" | "fév" => "février",
            "avr" => "avril",
            "juil" => "juillet",
            "oct" => "octobre",
            "nov" => "novembre",
            "déc" => "décembre",
            "lun" => "lundi",
            "ven" => "vendredi",
            "sam" => "samedi",
            "dim" => "dimanche",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let d = if dia == 1 { "premier".to_string() } else { cardinal_fr(dia as u64, false) };
        let mut s = format!("{} {}", d, MESES[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push(' ');
            s.push_str(&cardinal_fr(a as u64, false));
        }
        Some(enlazar(&s))
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        let mut t = match h {
            0 => "zéro heure".to_string(),
            1 => "une heure".to_string(),
            _ => format!("{} heures", cardinal_fr(h as u64, true)),
        };
        match s {
            None => {
                if m > 0 {
                    t.push(' ');
                    t.push_str(&cardinal_fr(m as u64, true));
                }
            }
            Some(sg) => {
                t.push(' ');
                t.push_str(&cardinal_fr(m as u64, true));
                t.push_str(if m == 1 { " minute et " } else { " minutes et " });
                t.push_str(&cardinal_fr(sg as u64, true));
                t.push_str(if sg <= 1 { " seconde" } else { " secondes" });
            }
        }
        enlazar(&t)
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (uno, varios, fem, cent, cents) = match simbolo {
            '€' => ("euro", "euros", false, "centime", "centimes"),
            // El «cent» del dólar suena como en inglés.
            '$' => ("dollar", "dollars", false, "cent'm", "cents'm"),
            '£' => ("livre sterling", "livres sterling", true, "penny", "pence"),
            '¥' => ("yen", "yens", false, "", ""),
            _ => return None,
        };
        let c = centimos.filter(|&c| c > 0 && !cent.is_empty());
        if let (0, Some(c)) = (entero, c) {
            return Some(enlazar(&format!("{} {}", cardinal_fr(c as u64, false), if c == 1 { cent } else { cents })));
        }
        let mut s = cardinal_fr(entero, fem);
        // «un million d'euros», «deux millions de dollars».
        if entero >= 1_000_000 && entero % 1_000_000 == 0 {
            s.push_str(if simbolo == '€' { " d'" } else { " de " });
        } else {
            s.push(' ');
        }
        s.push_str(if entero <= 1 { uno } else { varios });
        // «Cinq euros quatre-vingt-dix-neuf».
        if let Some(c) = c {
            s.push(' ');
            s.push_str(&cardinal_fr(c as u64, false));
        }
        Some(enlazar(&s))
    }

    /// Alfabeto de deletreo tradicional francés («A comme Anatole»).
    fn deletreo(&self, c: char) -> Option<&'static str> {
        Some(match c.to_ascii_lowercase() {
            'a' => "Anatole",
            'b' => "Berthe",
            'c' => "Célestin",
            'd' => "Désiré",
            'e' => "Eugène",
            'f' => "François",
            'g' => "Gaston",
            'h' => "Henri",
            'i' => "Irma",
            'j' => "Joseph",
            'k' => "Kléber",
            'l' => "Louis",
            'm' => "Marcel",
            'n' => "Nicolas",
            'o' => "Oscar",
            'p' => "Pierre",
            'q' => "Quintal",
            'r' => "Raoul",
            's' => "Suzanne",
            't' => "Thérèse",
            'u' => "Ursule",
            'v' => "Victor",
            'w' => "William",
            'x' => "Xavier",
            'y' => "Yvonne",
            'z' => "Zoé",
            _ => return None,
        })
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
    fn vocales_y_consonantes() {
        comprobar(&FR_FR, &[
            ("bonjour", "bɔ̃ʒˈuʁ"),
            ("beaucoup", "bokˈu"),
            ("chaud", "ʃˈo"),
            ("maison", "mɛzˈɔ̃"),
            ("deux", "dˈø"),
            ("heure", "ˈœʁ"),
            ("moi", "mwˈa"),
            ("nuit", "nɥˈi"),
            ("oui", "wˈi"),
            ("photo", "fɔtˈo"),
            ("montagne", "mɔ̃tˈaɲ"),
            ("quatre", "kˈatʁə"),
            ("garçon", "gaʁsˈɔ̃"),
            ("fille", "fˈij"),
            ("ville", "vˈil"),
            ("travail", "tʁavˈaj"),
            ("feuille", "fˈœj"),
            ("nation", "nasjˈɔ̃"),
            ("question", "kɛstjˈɔ̃"),
            ("femme", "fˈam"),
            ("monsieur", "mœsjˈø"),
        ]);
    }

    #[test]
    fn nasales_y_finales() {
        comprobar(&FR_FR, &[
            ("enfant", "ɑ̃fˈɑ̃"),
            ("vin", "vˈɛ̃"),
            ("lundi", "lɛ̃dˈi"),
            ("bon", "bˈɔ̃"),
            ("bonne", "bˈɔn"),
            ("une", "ˈyn"),
            ("bien", "bjˈɛ̃"),
            ("évidemment", "ˌevidamˈɑ̃"),
            ("fenêtre", "fœnˈɛtʁə"),
            ("petit", "pœtˈi"),
            ("parlent", "pˈaʁl"),
            ("premier", "pʁœmjˈe"),
            ("fier", "fjˈɛʁ"),
            ("cœur", "kˈœʁ"),
            ("vœu", "vˈø"),
            ("nœud", "nˈø"),
            ("bœuf", "bˈœf"),
            ("l'ami", "lamˈi"),
            ("lorsqu'il", "lɔʁskˈil"),
            ("aujourd'hui", "ˌoʒuʁdɥˈi"),
        ]);
    }

    #[test]
    fn letras() {
        let mut v = Vec::new();
        FR_FR.fonemas("pdf", &mut v);
        // pé dé èfe
        assert_eq!(v.iter().filter(|s| s.acento == 1).count(), 3);
        comprobar(&FR_FR, &[("s", "ˈɛs"), ("b", "bˈe")]);
        for c in "abcdefghijklmnopqrstuvwxyzéèêëàâîïôùûüçœæñ".chars() {
            for p in FR_FR.letra(c).unwrap_or_default().split(' ') {
                v.clear();
                FR_FR.fonemas(p, &mut v);
                assert!(!v.is_empty(), "letra {c} sin sonido");
            }
        }
        assert_eq!(FR_FR.letra('é').as_deref(), Some("e accent aigu"));
        assert_eq!(FR_FR.letra('ç').as_deref(), Some("cé cédille"));
    }

    #[test]
    fn cardinales() {
        let c = |n| cardinal_fr(n, false);
        assert_eq!(c(0), "zéro");
        assert_eq!(c(1), "un");
        assert_eq!(cardinal_fr(1, true), "une");
        assert_eq!(c(16), "seize");
        assert_eq!(c(17), "dix-sept");
        assert_eq!(c(21), "vingt et un");
        assert_eq!(cardinal_fr(21, true), "vingt et une");
        assert_eq!(c(22), "vingt-deux");
        assert_eq!(c(70), "soixante-dix");
        assert_eq!(c(71), "soixante et onze");
        assert_eq!(c(77), "soixante-dix-sept");
        assert_eq!(c(80), "quatre-vingts");
        assert_eq!(c(81), "quatre-vingt-un");
        assert_eq!(c(90), "quatre-vingt-dix");
        assert_eq!(c(99), "quatre-vingt-dix-neuf");
        assert_eq!(c(100), "cent");
        assert_eq!(c(101), "cent un");
        assert_eq!(c(200), "deux cents");
        assert_eq!(c(201), "deux cent un");
        assert_eq!(c(1000), "mille");
        assert_eq!(c(1234), "mille deux cent trente-quatre");
        assert_eq!(c(2026), "deux mille vingt-six");
        assert_eq!(c(80_000), "quatre-vingt mille");
        assert_eq!(c(200_000), "deux cent mille");
        assert_eq!(c(1_000_000), "un million");
        assert_eq!(c(2_000_000), "deux millions");
        assert_eq!(c(80_000_000), "quatre-vingts millions");
        assert_eq!(c(1_000_000_000), "un milliard");
        assert_eq!(c(3_000_000_001), "trois milliards un");
        assert_eq!(c(1_000_000_000_000), "un billion");
        assert_eq!(c(1_000_000_000_000_000_000), "un trillion");
        assert!(!c(u64::MAX).is_empty());
        // Formas de enlace para la voz.
        assert_eq!(FR_FR.cardinal(22, false), "vingt·deux");
        assert_eq!(FR_FR.cardinal(82, false), "quatre·vingt·deux");
        assert_eq!(FR_FR.cardinal(600, false), "six'c cents");
        assert_eq!(FR_FR.cardinal(18, false), "dix·huit");
        assert_eq!(FR_FR.cardinal(17, false), "dix·sept");
        assert_eq!(FR_FR.cardinal(6, false), "six");
        // Todas las palabras que generan los números tienen pronunciación.
        for n in (0..2000).chain([1_000_000, 2_000_000_000, 7_000_000_000_000, u64::MAX]) {
            for p in FR_FR.cardinal(n, n % 2 == 0).split(' ') {
                let mut segs = Vec::new();
                FR_FR.fonemas(p, &mut segs);
                assert!(segs.iter().any(|s| s.fon.es_vocal()), "{n}: {p}");
            }
        }
    }

    #[test]
    fn ordinales() {
        let o = |n, f| ordinal_fr(n, f).unwrap();
        assert_eq!(o(1, false), "premier");
        assert_eq!(o(1, true), "première");
        assert_eq!(o(2, false), "deuxième");
        assert_eq!(o(4, false), "quatrième");
        assert_eq!(o(5, false), "cinquième");
        assert_eq!(o(9, false), "neuvième");
        assert_eq!(o(11, false), "onzième");
        assert_eq!(o(21, false), "vingt et unième");
        assert_eq!(o(80, false), "quatre-vingtième");
        assert_eq!(o(100, false), "centième");
        assert_eq!(o(200, false), "deux centième");
        assert_eq!(o(1000, false), "millième");
        assert_eq!(o(3, false), "troisième");
        assert!(ordinal_fr(0, false).is_none());
        let s = |t: &str| FR_FR.sufijo_ordinal(&t.chars().collect::<Vec<_>>());
        assert_eq!(s("er"), Some((2, false)));
        assert_eq!(s("re"), Some((2, true)));
        assert_eq!(s("ère étage"), Some((3, true)));
        assert_eq!(s("e"), Some((1, false)));
        assert_eq!(s("ème"), Some((3, false)));
        assert_eq!(s("nd"), Some((2, false)));
        assert_eq!(s("nde"), Some((3, true)));
        assert_eq!(s(" km"), None);
        assert_eq!(s(""), None);
        comprobar(&FR_FR, &[
            ("deuxième", "døzjˈɛm"),
            ("troisième", "tʁwazjˈɛm"),
            ("neuvième", "nœvjˈɛm"),
            ("centième", "sɑ̃tjˈɛm"),
        ]);
    }

    #[test]
    fn fechas_horas_monedas() {
        assert_eq!(FR_FR.fecha(12, 11, Some(2026)).unwrap(), "douze novembre deux mille vingt·six");
        assert_eq!(FR_FR.fecha(1, 8, None).unwrap(), "premier'v août");
        assert_eq!(FR_FR.fecha(1, 5, None).unwrap(), "premier mai");
        assert_eq!(FR_FR.fecha(6, 3, None).unwrap(), "six'c mars");
        assert!(FR_FR.fecha(32, 1, None).is_none());
        assert!(FR_FR.fecha(1, 13, None).is_none());
        assert!(FR_FR.fecha(0, 0, None).is_none());
        assert_eq!(FR_FR.hora(10, 30, None), "dix'v heures trente");
        assert_eq!(FR_FR.hora(1, 0, None), "une heure");
        assert_eq!(FR_FR.hora(21, 1, None), "vingt·et·une heures une");
        assert_eq!(FR_FR.hora(12, 0, None), "douze heures");
        assert_eq!(FR_FR.hora(0, 15, None), "zéro heure quinze");
        assert_eq!(FR_FR.hora(8, 5, Some(1)), "huit heures cinq minutes et une seconde");
        assert_eq!(FR_FR.moneda('€', 15, Some(50)).unwrap(), "quinze euros cinquante");
        assert_eq!(FR_FR.moneda('€', 1, Some(0)).unwrap(), "un'v euro");
        assert_eq!(FR_FR.moneda('€', 2, None).unwrap(), "deux'v euros");
        assert_eq!(FR_FR.moneda('€', 1_000_000, None).unwrap(), "un million d'euros");
        assert_eq!(FR_FR.moneda('$', 3_000_000, None).unwrap(), "trois millions de dollars");
        assert_eq!(FR_FR.moneda('£', 1, Some(1)).unwrap(), "une livre sterling un");
        assert_eq!(FR_FR.moneda('¥', 500, Some(0)).unwrap(), "cinq'c cents yens");
        assert!(FR_FR.moneda('₿', 1, None).is_none());
        assert_eq!(crate::unidades::nombre("fr-FR", "km", true), Some(("kilomètres", false)));
        assert_eq!(crate::unidades::nombre("fr-FR", "h", false), Some(("heure", true)));
        assert!(crate::unidades::nombre("fr-FR", "zz", true).is_none());
        assert_eq!(FR_FR.abreviatura("mme"), Some("madame"));
        assert_eq!(FR_FR.simbolo('@'), Some("arobase"));
        assert!(FR_FR.interrogativa("pourquoi") && !FR_FR.interrogativa("maison"));
    }

    #[test]
    fn textos_propios_pronunciables() {
        // Nombres de letras, símbolos, unidades y abreviaturas: todo suena.
        let mut textos: Vec<String> = Vec::new();
        for c in ".,;:-_/\\|()[]{}<>=+*#%‰$€£¥¢&@!¡?¿\"'`´^~¨°ºª×÷±−½¼¾²³¹…—–•·§¶©®™µ«»“”‘’←→↑↓↔⇒✓✗≠≤≥≈∞√π¬¦†‡★☆■□●○▲▼♪".chars() {
            textos.push(FR_FR.simbolo(c).unwrap_or_else(|| panic!("símbolo {c}")).to_string());
        }
        for u in ["km", "m", "cm", "mm", "kg", "g", "mg", "l", "ml", "h", "min", "s", "ms", "gb", "mb", "kb", "tb", "hz", "khz", "mhz", "w", "kw", "v", "°c", "°f", "px"] {
            textos.push(crate::unidades::nombre("fr-FR", u, true).unwrap().0.to_string());
            textos.push(crate::unidades::nombre("fr-FR", u, false).unwrap().0.to_string());
        }
        for c in 'a'..='z' {
            textos.push(FR_FR.deletreo(c).unwrap().to_string());
        }
        let p = FR_FR.palabras();
        textos.extend([p.menos, p.decimal_dicho, p.punto, p.barra, p.dos_puntos, p.guion, p.por_ciento, p.mayuscula, p.espacio, p.tabulador, p.nueva_linea, p.simbolo, p.veces, p.muestra].map(String::from));
        for t in &textos {
            for w in t.split(|c: char| !(c.is_alphabetic() || c == '\'')).filter(|w| !w.is_empty()) {
                let mut v = Vec::new();
                FR_FR.fonemas(&w.to_lowercase(), &mut v);
                assert!(v.iter().any(|s| s.fon.es_vocal()), "«{w}» de «{t}» no suena");
            }
        }
    }

    #[test]
    fn entradas_raras_sin_fallo() {
        let raras = [
            "", "'", "''", "-", "--", "'-'", "l'", "'l", "l''", "qu'", "d'-", "-a-", "a'b'c'd", "x", "xx", "xxx", "q", "qu",
            "ç", "œ", "æ", "ÿ", "ñ", "ß", "e", "ee", "eee", "ent", "ment", "er", "ill", "il", "tion", "ti", "gu", "gue",
            "ge", "ng", "ing", "eau", "eaux", "oin", "ien", "ient", "y", "yy", "hhh", "h", "s", "ss", "es", "st", "ct",
            "pdf", "html", "étions", "ÉCOLE", "École", "naïveté", "中文", "привет", "ελληνικά", "a\u{301}", "🙂", "12",
            "l’homme", "aujourd’hui", "rock'n'roll", "x'y", "'''a'''", "tient", "vient", "emment", "ueil", "euil", "ouil",
            "oeu", "œu", "ay", "oy", "uy", "ey", "aï", "guë", "gü", "cq", "cqu", "sch", "sc", "ph", "th", "ch", "gn",
        ];
        for r in raras {
            let mut v = Vec::new();
            FR_FR.fonemas(r, &mut v);
            let _ = FR_FR.atona(r);
            let _ = FR_FR.interrogativa(r);
            let _ = FR_FR.abreviatura(r);
            let _ = FR_FR.sufijo_ordinal(&r.chars().collect::<Vec<_>>());
        }
        // Todas las combinaciones de tres letras de un alfabeto conflictivo.
        let alfabeto: Vec<char> = "aeiouyéèœnmlrstcgqhx'-".chars().collect();
        let mut v = Vec::new();
        for &a in &alfabeto {
            for &b in &alfabeto {
                for &c in &alfabeto {
                    for &d in &['e', 't', 's', 'n'] {
                        v.clear();
                        let p: String = [a, b, c, d].iter().collect();
                        FR_FR.fonemas(&p, &mut v);
                    }
                }
            }
        }
        for n in [0u64, 1, 99, 1000, u64::MAX] {
            let _ = FR_FR.cardinal(n, true);
            let _ = FR_FR.cardinal_ante(n, false);
            let _ = FR_FR.ordinal(n, true);
        }
        let _ = FR_FR.hora(99, 99, Some(99));
        let _ = FR_FR.moneda('€', u64::MAX, Some(u32::MAX));
        let _ = FR_FR.fecha(31, 12, Some(u32::MAX));
    }
}
