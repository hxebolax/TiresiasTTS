//! Inventario de fonemas y sus objetivos acústicos.
//!
//! Cada sonido se describe como lo hacen los sintetizadores de reglas
//! clásicos: unos objetivos de formantes que dependen de la vocal vecina,
//! una transición de duración fija hacia ellos y un patrón de fuentes
//! (voz, aspiración y fricación). Los valores parten de la literatura
//! fonética (Klatt 1980; Quilis; Martínez Celdrán; Delattre) y se han
//! afinado midiendo y comparando contra voces de referencia. Corresponden
//! a una voz masculina; cada voz los transforma después.

/// Clase articulatoria: decide duraciones, transiciones y coarticulación.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clase {
    Vocal,
    Deslizada,
    Liquida,
    Nasal,
    Fricativa,
    Aproximante,
    Oclusiva,
    Africada,
    Percusiva,
    Vibrante,
    Silencio,
}

/// Fonemas disponibles para todos los idiomas.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Fon {
    // Vocales cardinales (español, italiano, etc.).
    A,
    E,
    I,
    O,
    U,
    // Vocales abiertas y centrales.
    /// ɛ
    Ea,
    /// ɔ
    Oa,
    /// æ
    Ae,
    /// ɑ
    Aa,
    /// ʌ / ɐ
    Ah,
    /// ə
    Schwa,
    /// ɪ
    Ih,
    /// ʊ
    Uh,
    /// ɝ (vocal rótica inglesa)
    Er,
    /// ɨ (portugués europeo, e átona)
    Iu,
    // Vocales anteriores redondeadas.
    /// y
    Y,
    /// ø
    Oe,
    /// œ
    Oeo,
    /// Vocales nasales del francés: «an», «on», «in».
    An,
    On,
    En,
    // Deslizadas.
    J,
    W,
    /// ɥ
    Hw,
    // Oclusivas.
    P,
    B,
    T,
    D,
    K,
    G,
    // Aproximantes del español.
    /// β
    Bv,
    /// ð
    Dh,
    /// ɣ
    Gh,
    // Fricativas.
    F,
    V,
    /// θ
    Th,
    S,
    Z,
    /// ʃ
    Sh,
    /// ʒ
    Zh,
    /// x
    X,
    /// h
    H,
    /// ç
    Ch2,
    /// ʝ
    Jj,
    // Africadas.
    /// tʃ
    Ch,
    /// dʒ
    Jh,
    Ts,
    Dz,
    // Nasales.
    M,
    N,
    /// ɲ
    Ny,
    /// ŋ
    Ng,
    // Líquidas.
    L,
    /// ʎ
    Ly,
    /// ɫ (l velarizada)
    Lv,
    /// ɾ
    R,
    /// r múltiple
    Rr,
    /// ɹ inglesa
    Ra,
    /// ʁ uvular
    Ru,
    // Silencios.
    /// Pausa.
    Pau,
    /// Golpe de glotis o frontera breve.
    Glo,
    /// n̩: ene que hace de vocal de su sílaba (inglés «button», «certain»).
    Nn,
    /// ʔ por «t» (inglés «button»): un cierre de la garganta dentro de la
    /// palabra. No es un silencio como `Glo`, sino una oclusiva más.
    Tg,
}

/// Nudos de la vocal vecina, ordenados por su segundo formante:
/// «u», «o», «a», «e», «i». Los objetivos de una consonante se dan para
/// estas cinco vocales y se interpolan para cualquier otra.
pub const NUDOS_F2: [f32; 5] = [700.0, 900.0, 1375.0, 1750.0, 2050.0];

/// Interpola una tabla de cinco nudos según el F2 de la vocal vecina.
pub fn por_vocal(tabla: &[f32; 5], f2_vocal: f32) -> f32 {
    if f2_vocal <= NUDOS_F2[0] {
        return tabla[0];
    }
    for i in 1..5 {
        if f2_vocal <= NUDOS_F2[i] {
            let u = (f2_vocal - NUDOS_F2[i - 1]) / (NUDOS_F2[i] - NUDOS_F2[i - 1]);
            return tabla[i - 1] + (tabla[i] - tabla[i - 1]) * u;
        }
    }
    tabla[4]
}

/// Datos acústicos de un fonema. Un cero significa «sin valor propio».
#[derive(Clone, Copy, Debug)]
pub struct DatosFon {
    pub clase: Clase,
    pub sonora: bool,
    /// Vocales: objetivo de F1, F2 y F3 en sílaba tónica.
    pub f: [f32; 3],
    /// Vocales: objetivo en sílaba átona (reducción ligera).
    pub fa: [f32; 3],
    /// Vocales: objetivo final si la vocal se mueve (diptongación ligera,
    /// como la «i» breve inglesa). Ceros = no se mueve.
    pub ff: [f32; 3],
    /// Consonantes: F1 al llegar y al salir (0 = lo pone la vocal siguiente).
    pub f1: [f32; 2],
    /// Consonantes: F2 y F3 según la vocal vecina (u, o, a, e, i).
    pub f2v: [f32; 5],
    pub f3v: [f32; 5],
    /// F4 y F5 (0 = los de reposo, 3600 y 3900).
    pub f4: f32,
    pub f5: f32,
    /// Anchos de banda B1..B4 (0 = los de reposo).
    pub b: [f32; 4],
    /// Duración de la transición de entrada, en ms.
    pub tr: f32,
    /// Duración de la transición con que arranca la vocal siguiente, en ms.
    pub trs: f32,
    /// Cuánto arrastra a la vocal vecina hacia su lugar de articulación.
    pub coart: f32,
    /// Amplitud de voz en dB (vocales: base; consonantes sonoras: nivel).
    pub av: f32,
    /// Inclinación espectral durante el sonido (dB).
    pub tl: f32,
    /// Amplitud de fricación o de la explosión, en dB.
    pub af: f32,
    /// Ganancias de la rama en paralelo A1..A5 y paso directo, en dB.
    pub g: [f32; 5],
    pub ab: f32,
    /// Nasales: altura del cero nasal y momento en que la alcanza (ms).
    pub fnz: f32,
    pub tnz: f32,
    /// Duración inherente y mínima, en ms.
    pub dur: f32,
    pub min: f32,
}

const NADA: DatosFon = DatosFon {
    clase: Clase::Silencio,
    sonora: false,
    f: [500.0, 1500.0, 2500.0],
    fa: [500.0, 1500.0, 2500.0],
    ff: [0.0; 3],
    f1: [0.0; 2],
    f2v: [0.0; 5],
    f3v: [0.0; 5],
    f4: 0.0,
    f5: 0.0,
    b: [0.0; 4],
    tr: 30.0,
    trs: 30.0,
    coart: 0.0,
    av: 0.0,
    tl: 0.0,
    af: 0.0,
    g: [0.0; 5],
    ab: 0.0,
    fnz: 0.0,
    tnz: 0.0,
    dur: 80.0,
    min: 40.0,
};

/// Vocal: objetivo tónico, objetivo átono, amplitud y duraciones.
const fn vocal(f: [f32; 3], fa: [f32; 3], av: f32, dur: f32, min: f32) -> DatosFon {
    DatosFon { clase: Clase::Vocal, sonora: true, f, fa, av, dur, min, ..NADA }
}

/// Semivocal: como una vocal breve con transición propia.
const fn deslizada(f: [f32; 3], f4: f32, b: [f32; 4], tr: f32, dur: f32, min: f32) -> DatosFon {
    DatosFon { clase: Clase::Deslizada, sonora: true, f, fa: f, f4, b, av: 51.0, tr, dur, min, ..NADA }
}

use Clase::*;

/// Ajustes de afinación leídos de la variable de entorno `TIRESIAS_AJUSTES`
/// («Gh.af=58,R.dur=24»). Solo sirven para desarrollar y afinar la voz sin
/// recompilar; en uso normal la tabla está vacía.
fn tabla_ajustes() -> &'static std::collections::HashMap<String, f32> {
    static T: std::sync::OnceLock<std::collections::HashMap<String, f32>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        if let Ok(v) = std::env::var("TIRESIAS_AJUSTES") {
            for par in v.split(',') {
                if let Some((k, x)) = par.split_once('=') {
                    if let Ok(x) = x.trim().parse::<f32>() {
                        m.insert(k.trim().to_string(), x);
                    }
                }
            }
        }
        m
    })
}

/// Valor de un ajuste de afinación con nombre, o `defecto` si no se ha dado.
pub fn ajuste(nombre: &str, defecto: f32) -> f32 {
    let t = tabla_ajustes();
    if t.is_empty() {
        defecto
    } else {
        t.get(nombre).copied().unwrap_or(defecto)
    }
}

/// Devuelve los datos acústicos del fonema.
pub fn datos(f: Fon) -> DatosFon {
    let mut d = datos_base(f);
    let t = tabla_ajustes();
    if !t.is_empty() {
        let n = format!("{f:?}.");
        let pon = |campo: &str, x: &mut f32| {
            if let Some(v) = t.get(&format!("{n}{campo}")) {
                *x = *v;
            }
        };
        pon("f1", &mut d.f[0]);
        pon("f2", &mut d.f[1]);
        pon("f3", &mut d.f[2]);
        pon("c1", &mut d.f1[0]);
        pon("av", &mut d.av);
        pon("af", &mut d.af);
        pon("ab", &mut d.ab);
        pon("a1", &mut d.g[0]);
        pon("a2", &mut d.g[1]);
        pon("a3", &mut d.g[2]);
        pon("a4", &mut d.g[3]);
        pon("a5", &mut d.g[4]);
        pon("tl", &mut d.tl);
        pon("tr", &mut d.tr);
        pon("trs", &mut d.trs);
        pon("coart", &mut d.coart);
        pon("dur", &mut d.dur);
        pon("min", &mut d.min);
        for k in 0..5 {
            pon(&format!("f2v{k}"), &mut d.f2v[k]);
            pon(&format!("f3v{k}"), &mut d.f3v[k]);
        }
    }
    d
}

// Lugares de articulación compartidos: F2 y F3 según la vocal (u, o, a, e, i).
const LAB2: [f32; 5] = [750.0, 850.0, 1050.0, 1200.0, 1250.0];
const LAB3: [f32; 5] = [2430.0, 2450.0, 2430.0, 2300.0, 2300.0];
const DEN2: [f32; 5] = [1350.0, 1300.0, 1600.0, 1600.0, 1850.0];
const DEN3: [f32; 5] = [2800.0, 3100.0, 3100.0, 3100.0, 3100.0];
const VEL2: [f32; 5] = [1000.0, 1000.0, 1500.0, 2000.0, 2000.0];
const VEL3: [f32; 5] = [2400.0, 2500.0, 2200.0, 2500.0, 2700.0];
const PAL2: [f32; 5] = [1800.0, 1700.0, 1700.0, 1850.0, 2050.0];
const PAL3: [f32; 5] = [2100.0, 2600.0, 2650.0, 2700.0, 2800.0];
const ROT2: [f32; 5] = [1150.0, 1220.0, 1250.0, 1420.0, 1700.0];
const ROT3: [f32; 5] = [1600.0, 1600.0, 2100.0, 2100.0, 2600.0];

fn datos_base(f: Fon) -> DatosFon {
    match f {
        // ---------------- Vocales ----------------
        Fon::A => vocal([660.0, 1400.0, 2450.0], [650.0, 1350.0, 2450.0], 53.0, 92.0, 30.0),
        Fon::E => vocal([480.0, 1800.0, 2650.0], [480.0, 1700.0, 2650.0], 55.0, 88.0, 28.0),
        Fon::I => vocal([280.0, 2100.0, 2800.0], [350.0, 1950.0, 2800.0], 56.0, 80.0, 26.0),
        Fon::O => vocal([480.0, 900.0, 2500.0], [480.0, 950.0, 2500.0], 55.0, 88.0, 28.0),
        Fon::U => vocal([300.0, 700.0, 2550.0], [300.0, 750.0, 2600.0], 56.0, 80.0, 26.0),
        Fon::Ea => vocal([580.0, 1750.0, 2550.0], [560.0, 1700.0, 2550.0], 54.0, 92.0, 38.0),
        Fon::Oa => vocal([580.0, 1000.0, 2500.0], [560.0, 1020.0, 2500.0], 54.0, 92.0, 38.0),
        Fon::Ae => vocal([750.0, 1650.0, 2410.0], [700.0, 1620.0, 2410.0], 50.0, 118.0, 46.0),
        Fon::Aa => vocal([750.0, 1200.0, 2440.0], [720.0, 1200.0, 2440.0], 50.0, 118.0, 46.0),
        Fon::Ah => vocal([600.0, 1250.0, 2500.0], [580.0, 1280.0, 2500.0], 54.0, 80.0, 32.0),
        Fon::Schwa => vocal([520.0, 1400.0, 2450.0], [500.0, 1420.0, 2450.0], 51.0, 58.0, 24.0),
        Fon::Ih => vocal([390.0, 1800.0, 2500.0], [420.0, 1700.0, 2480.0], 57.0, 74.0, 28.0),
        Fon::Uh => vocal([440.0, 1000.0, 2300.0], [440.0, 1100.0, 2300.0], 57.0, 72.0, 28.0),
        Fon::Er => vocal([440.0, 1150.0, 1620.0], [440.0, 1200.0, 1620.0], 54.0, 110.0, 40.0),
        Fon::Iu => vocal([340.0, 1500.0, 2400.0], [340.0, 1500.0, 2400.0], 53.0, 52.0, 22.0),
        Fon::Y => vocal([300.0, 1800.0, 2250.0], [310.0, 1750.0, 2250.0], 57.0, 84.0, 34.0),
        Fon::Oe => vocal([380.0, 1450.0, 2100.0], [390.0, 1430.0, 2100.0], 56.0, 90.0, 36.0),
        Fon::Oeo => vocal([550.0, 1400.0, 2200.0], [540.0, 1400.0, 2200.0], 54.0, 90.0, 36.0),
        Fon::An => vocal([700.0, 1025.0, 2900.0], [700.0, 1025.0, 2900.0], 52.0, 108.0, 42.0),
        Fon::On => vocal([425.0, 700.0, 2750.0], [425.0, 700.0, 2750.0], 55.0, 108.0, 42.0),
        Fon::En => vocal([600.0, 1375.0, 2750.0], [600.0, 1375.0, 2750.0], 54.0, 108.0, 42.0),

        // ---------------- Semivocales ----------------
        Fon::J => deslizada([300.0, 1950.0, 2600.0], 3400.0, [0.0; 4], 40.0, 50.0, 28.0),
        Fon::W => deslizada([380.0, 850.0, 2300.0], 0.0, [0.0, 80.0, 80.0, 0.0], 20.0, 42.0, 26.0),
        Fon::Hw => deslizada([250.0, 1800.0, 2200.0], 3300.0, [0.0; 4], 25.0, 45.0, 26.0),

        // ---------------- Oclusivas sordas ----------------
        Fon::P => DatosFon {
            clase: Oclusiva, f1: [225.0, 275.0], f2v: LAB2, f3v: LAB3, f4: 3300.0, f5: 3600.0,
            coart: 0.5, af: 55.0, ab: 60.0, dur: 90.0, min: 46.0, ..NADA
        },
        Fon::T => DatosFon {
            clase: Oclusiva, f1: [300.0, 300.0], f2v: DEN2, f3v: DEN3,
            coart: 0.5, af: 55.0, g: [0.0, 0.0, 55.0, 65.0, 60.0], dur: 90.0, min: 46.0, ..NADA
        },
        Fon::K => DatosFon {
            clase: Oclusiva, f1: [350.0, 300.0], f2v: VEL2, f3v: VEL3,
            coart: 0.4, af: 62.0, g: [0.0, 65.0, 0.0, 0.0, 0.0], dur: 108.0, min: 52.0, ..NADA
        },

        // ---------------- Oclusivas sonoras ----------------
        Fon::B => DatosFon {
            clase: Oclusiva, sonora: true, f1: [200.0, 200.0], f2v: LAB2, f3v: LAB3, f4: 3300.0, f5: 3600.0,
            coart: 0.5, av: 48.0, tl: 35.0, af: 60.0, ab: 60.0, dur: 70.0, min: 40.0, ..NADA
        },
        Fon::D => DatosFon {
            clase: Oclusiva, sonora: true, f1: [200.0, 200.0], f2v: DEN2,
            f3v: [2500.0, 2700.0, 2800.0, 2800.0, 2900.0],
            coart: 0.5, av: 48.0, tl: 35.0, af: 55.0, g: [0.0, 0.0, 60.0, 70.0, 60.0], dur: 68.0, min: 38.0, ..NADA
        },
        Fon::G => DatosFon {
            clase: Oclusiva, sonora: true, f1: [300.0, 400.0], f2v: VEL2, f3v: VEL3,
            coart: 0.4, av: 40.0, tl: 35.0, af: 50.0, g: [0.0, 50.0, 0.0, 0.0, 0.0], dur: 84.0, min: 42.0, ..NADA
        },

        // ---------------- Aproximantes del español ----------------
        Fon::Bv => DatosFon {
            clase: Aproximante, sonora: true, f1: [290.0, 290.0],
            f2v: [750.0, 850.0, 1050.0, 1100.0, 1150.0], f3v: [2380.0, 2400.0, 2380.0, 2250.0, 2250.0],
            f4: 3000.0, f5: 3600.0, b: [0.0, 200.0, 300.0, 0.0],
            coart: 0.5, av: 45.0, tl: 30.0, dur: 60.0, min: 32.0, ..NADA
        },
        Fon::Dh => DatosFon {
            clase: Aproximante, sonora: true, f1: [250.0, 250.0],
            f2v: [1350.0, 1000.0, 1400.0, 1675.0, 1700.0], f3v: [2350.0, 2400.0, 2400.0, 2550.0, 2550.0],
            f4: 3700.0, f5: 4000.0,
            coart: 0.4, av: 45.0, tl: 20.0, af: 47.0, ab: 60.0, dur: 65.0, min: 32.0, ..NADA
        },
        Fon::Gh => DatosFon {
            clase: Aproximante, sonora: true, f1: [0.0, 0.0],
            f2v: [800.0, 800.0, 1300.0, 1800.0, 1800.0], f3v: [2700.0, 2700.0, 2700.0, 2500.0, 2700.0],
            coart: 0.4, av: 42.0, af: 60.0, g: [0.0, 70.0, 0.0, 0.0, 0.0], dur: 75.0, min: 36.0, ..NADA
        },

        // ---------------- Fricativas ----------------
        Fon::F => DatosFon {
            clase: Fricativa, f1: [300.0, 300.0], f2v: LAB2, f3v: LAB3, f4: 3300.0, f5: 3600.0,
            coart: 0.5, af: 56.0, ab: 55.0, dur: 108.0, min: 54.0, ..NADA
        },
        Fon::V => DatosFon {
            clase: Fricativa, sonora: true, f1: [280.0, 280.0], f2v: LAB2, f3v: LAB3, f4: 3300.0, f5: 3600.0,
            coart: 0.5, av: 44.0, af: 58.0, ab: 58.0, dur: 72.0, min: 38.0, ..NADA
        },
        Fon::Th => DatosFon {
            clase: Fricativa, f1: [400.0, 400.0],
            f2v: [1150.0, 1000.0, 1400.0, 1700.0, 1850.0], f3v: [2300.0, 2400.0, 2400.0, 2550.0, 2700.0],
            f4: 3700.0, f5: 4000.0, coart: 0.4, af: 58.0, ab: 61.0, dur: 118.0, min: 56.0, ..NADA
        },
        Fon::S => DatosFon {
            clase: Fricativa, f1: [300.0, 300.0], f2v: DEN2, f3v: DEN3,
            coart: 0.5, af: 62.0, g: [0.0, 0.0, 55.0, 65.0, 60.0], ab: 60.0, dur: 100.0, min: 50.0, ..NADA
        },
        Fon::Z => DatosFon {
            clase: Fricativa, sonora: true, f1: [280.0, 280.0], f2v: DEN2, f3v: DEN3,
            coart: 0.5, av: 42.0, af: 62.0, g: [0.0, 0.0, 0.0, 52.0, 52.0], ab: 0.0,
            dur: 80.0, min: 40.0, ..NADA
        },
        Fon::Sh => DatosFon {
            clase: Fricativa, f1: [300.0, 300.0], f2v: PAL2, f3v: PAL3, f5: 4000.0,
            coart: 0.3, af: 60.0, g: [0.0, 0.0, 62.0, 59.0, 0.0], dur: 110.0, min: 52.0, ..NADA
        },
        Fon::Zh => DatosFon {
            clase: Fricativa, sonora: true, f1: [280.0, 280.0], f2v: PAL2, f3v: PAL3, f5: 4000.0,
            coart: 0.3, av: 44.0, af: 52.0, g: [0.0, 0.0, 60.0, 65.0, 0.0], dur: 76.0, min: 40.0, ..NADA
        },
        Fon::X => DatosFon {
            clase: Fricativa, f1: [0.0, 0.0],
            f2v: [800.0, 800.0, 1300.0, 1800.0, 1800.0], f3v: VEL3, f4: 3300.0,
            coart: 0.4, af: 65.0, g: [70.0, 70.0, 0.0, 0.0, 0.0], dur: 92.0, min: 50.0, ..NADA
        },
        Fon::H => DatosFon { clase: Fricativa, f1: [0.0, 0.0], dur: 70.0, min: 34.0, tr: 20.0, ..NADA },
        Fon::Ch2 => DatosFon {
            clase: Fricativa, f1: [280.0, 280.0],
            f2v: [2000.0, 2000.0, 2100.0, 2200.0, 2250.0], f3v: [2900.0, 2900.0, 3000.0, 3100.0, 3100.0],
            f4: 3400.0, f5: 4000.0, coart: 0.3, af: 57.0, g: [0.0, 48.0, 56.0, 0.0, 0.0], dur: 100.0, min: 48.0, ..NADA
        },
        Fon::Jj => DatosFon {
            clase: Aproximante, sonora: true, f1: [275.0, 0.0],
            f2v: [1950.0, 1800.0, 2000.0, 2000.0, 2100.0], f3v: [2375.0, 2400.0, 2650.0, 2650.0, 2850.0],
            f4: 3400.0, f5: 4000.0, b: [0.0, 250.0, 250.0, 0.0],
            coart: 0.35, av: 50.0, dur: 80.0, min: 40.0, ..NADA
        },

        // ---------------- Africadas ----------------
        Fon::Ch => DatosFon {
            clase: Africada, f1: [300.0, 300.0], f2v: PAL2, f3v: PAL3, f5: 4000.0,
            coart: 0.3, af: 58.0, g: [0.0, 60.0, 62.0, 62.0, 0.0], dur: 116.0, min: 66.0, ..NADA
        },
        Fon::Jh => DatosFon {
            clase: Africada, sonora: true, f1: [260.0, 260.0], f2v: PAL2, f3v: PAL3, f5: 4000.0,
            coart: 0.3, av: 45.0, tl: 30.0, af: 54.0, g: [0.0, 58.0, 60.0, 60.0, 0.0], dur: 96.0, min: 54.0, ..NADA
        },
        Fon::Ts => DatosFon {
            clase: Africada, f1: [300.0, 300.0], f2v: DEN2, f3v: DEN3,
            coart: 0.5, af: 66.0, g: [0.0, 0.0, 0.0, 0.0, 55.0], ab: 0.0, dur: 112.0, min: 64.0, ..NADA
        },
        Fon::Dz => DatosFon {
            clase: Africada, sonora: true, f1: [260.0, 260.0], f2v: DEN2, f3v: DEN3,
            coart: 0.5, av: 45.0, tl: 30.0, af: 56.0, g: [0.0, 0.0, 55.0, 65.0, 60.0], ab: 60.0,
            dur: 92.0, min: 52.0, ..NADA
        },

        // ---------------- Nasales ----------------
        Fon::M => DatosFon {
            clase: Nasal, sonora: true, f1: [300.0, 300.0], f2v: LAB2, f3v: LAB3, f4: 3300.0, f5: 3600.0,
            b: [120.0, 150.0, 105.0, 0.0], tr: 25.0, trs: 35.0,
            coart: 0.5, av: 50.0, fnz: 350.0, tnz: 50.0, dur: 75.0, min: 40.0, ..NADA
        },
        Fon::N => DatosFon {
            clase: Nasal, sonora: true, f1: [300.0, 300.0], f2v: DEN2,
            f3v: [2200.0, 2500.0, 2500.0, 2500.0, 2500.0],
            b: [120.0, 300.0, 90.0, 0.0], tr: 25.0, trs: 32.0,
            coart: 0.5, av: 50.0, fnz: 350.0, tnz: 45.0, dur: 65.0, min: 36.0, ..NADA
        },
        Fon::Ny => DatosFon {
            clase: Nasal, sonora: true, f1: [290.0, 290.0],
            f2v: [2050.0, 1900.0, 2100.0, 2100.0, 2200.0], f3v: [2475.0, 2500.0, 2750.0, 2750.0, 2950.0],
            f4: 3400.0, f5: 4000.0, b: [72.0, 0.0, 200.0, 0.0], tr: 45.0, trs: 55.0,
            coart: 0.2, av: 53.0, tl: 15.0, fnz: 450.0, tnz: 82.0, dur: 112.0, min: 56.0, ..NADA
        },
        Fon::Ng => DatosFon {
            clase: Nasal, sonora: true, f1: [400.0, 400.0],
            f2v: [1100.0, 1100.0, 1500.0, 1900.0, 2000.0], f3v: [2300.0, 2300.0, 2250.0, 2500.0, 2700.0],
            b: [108.0, 400.0, 120.0, 0.0],
            coart: 0.4, av: 42.0, fnz: 400.0, tnz: 75.0, dur: 80.0, min: 40.0, ..NADA
        },

        // ---------------- Líquidas ----------------
        Fon::L => DatosFon {
            clase: Liquida, sonora: true, f1: [330.0, 310.0],
            f2v: [1040.0, 1240.0, 1340.0, 1570.0, 1640.0], f3v: [2150.0, 2080.0, 2500.0, 2600.0, 2500.0],
            f4: 3000.0, b: [80.0, 150.0, 100.0, 200.0], tr: 15.0, trs: 20.0,
            coart: 0.5, av: 50.0, dur: 56.0, min: 32.0, ..NADA
        },
        Fon::Ly => DatosFon {
            clase: Liquida, sonora: true, f1: [290.0, 290.0],
            f2v: [1950.0, 1850.0, 2000.0, 2050.0, 2150.0], f3v: [2500.0, 2550.0, 2700.0, 2750.0, 2900.0],
            f4: 3400.0, f5: 4000.0, b: [80.0, 180.0, 180.0, 250.0], tr: 40.0, trs: 50.0,
            coart: 0.2, av: 50.0, dur: 88.0, min: 46.0, ..NADA
        },
        Fon::Lv => DatosFon {
            clase: Liquida, sonora: true, f1: [400.0, 330.0],
            f2v: [800.0, 850.0, 975.0, 1050.0, 1100.0], f3v: [2850.0, 2900.0, 2900.0, 2900.0, 2950.0],
            f4: 3000.0, b: [80.0, 150.0, 400.0, 200.0], tr: 50.0, trs: 30.0,
            coart: 0.4, av: 50.0, dur: 66.0, min: 34.0, ..NADA
        },
        Fon::R => DatosFon {
            clase: Percusiva, sonora: true, f1: [480.0, 500.0], f2v: ROT2, f3v: ROT3, f4: 2500.0, f5: 3600.0,
            b: [0.0, 0.0, 0.0, 100.0], tr: 28.0, trs: 45.0,
            coart: 0.25, av: 30.0, dur: 50.0, min: 34.0, ..NADA
        },
        Fon::Rr => DatosFon {
            clase: Vibrante, sonora: true, f1: [480.0, 450.0], f2v: ROT2, f3v: ROT3, f4: 2500.0, f5: 3600.0,
            b: [0.0, 0.0, 0.0, 100.0], tr: 28.0, trs: 45.0,
            coart: 0.25, av: 30.0, dur: 88.0, min: 62.0, ..NADA
        },
        Fon::Ra => DatosFon {
            clase: Liquida, sonora: true, f1: [500.0, 480.0],
            f2v: [1100.0, 1150.0, 1230.0, 1300.0, 1400.0], f3v: [1550.0, 1580.0, 1600.0, 1650.0, 1750.0],
            f4: 3300.0, f5: 3600.0, b: [0.0, 0.0, 250.0, 0.0], tr: 30.0, trs: 50.0,
            coart: 0.3, av: 51.0, dur: 62.0, min: 34.0, ..NADA
        },
        Fon::Ru => DatosFon {
            clase: Aproximante, sonora: true, f1: [480.0, 450.0],
            f2v: [1100.0, 1150.0, 1250.0, 1300.0, 1350.0], f3v: [2500.0, 2550.0, 2600.0, 2600.0, 2600.0],
            coart: 0.3, av: 42.0, af: 46.0, g: [0.0, 65.0, 0.0, 58.0, 0.0], dur: 66.0, min: 32.0, ..NADA
        },

        // ---------------- Silencios ----------------
        Fon::Pau => DatosFon { dur: 200.0, min: 20.0, ..NADA },
        Fon::Glo => DatosFon { dur: 22.0, min: 10.0, tr: 10.0, ..NADA },
        Fon::Nn => DatosFon { dur: 90.0, min: 45.0, ..datos_base(Fon::N) },
        Fon::Tg => DatosFon { af: 0.0, dur: 50.0, min: 20.0, ..datos_base(Fon::T) },
    }
}

/// Todos los fonemas, en el orden de la lista (su número es su puesto).
pub const TODOS: [Fon; 63] = [
    Fon::A, Fon::E, Fon::I, Fon::O, Fon::U, Fon::Ea, Fon::Oa, Fon::Ae, Fon::Aa, Fon::Ah, Fon::Schwa, Fon::Ih,
    Fon::Uh, Fon::Er, Fon::Iu, Fon::Y, Fon::Oe, Fon::Oeo, Fon::An, Fon::On, Fon::En, Fon::J, Fon::W, Fon::Hw,
    Fon::P, Fon::B, Fon::T, Fon::D, Fon::K, Fon::G, Fon::Bv, Fon::Dh, Fon::Gh, Fon::F, Fon::V, Fon::Th, Fon::S,
    Fon::Z, Fon::Sh, Fon::Zh, Fon::X, Fon::H, Fon::Ch2, Fon::Jj, Fon::Ch, Fon::Jh, Fon::Ts, Fon::Dz, Fon::M,
    Fon::N, Fon::Ny, Fon::Ng, Fon::L, Fon::Ly, Fon::Lv, Fon::R, Fon::Rr, Fon::Ra, Fon::Ru, Fon::Pau, Fon::Glo,
    Fon::Nn, Fon::Tg,
];

impl Fon {
    /// Cuántos sonidos hay (los números del enumerado son seguidos).
    pub const CUANTOS: usize = Fon::Tg as usize + 1;

    /// Símbolo del Alfabeto Fonético Internacional (para diagnóstico).
    pub fn afi(self) -> &'static str {
        match self {
            Fon::A => "a", Fon::E => "e", Fon::I => "i", Fon::O => "o", Fon::U => "u",
            Fon::Ea => "ɛ", Fon::Oa => "ɔ", Fon::Ae => "æ", Fon::Aa => "ɑ", Fon::Ah => "ʌ",
            Fon::Schwa => "ə", Fon::Ih => "ɪ", Fon::Uh => "ʊ", Fon::Er => "ɝ", Fon::Iu => "ɨ",
            Fon::Y => "y", Fon::Oe => "ø", Fon::Oeo => "œ", Fon::An => "ɑ", Fon::On => "ɔ", Fon::En => "ɛ",
            Fon::J => "j", Fon::W => "w", Fon::Hw => "ɥ",
            Fon::P => "p", Fon::B => "b", Fon::T => "t", Fon::D => "d", Fon::K => "k", Fon::G => "g",
            Fon::Bv => "β", Fon::Dh => "ð", Fon::Gh => "ɣ", Fon::F => "f", Fon::V => "v", Fon::Th => "θ",
            Fon::S => "s", Fon::Z => "z", Fon::Sh => "ʃ", Fon::Zh => "ʒ", Fon::X => "x", Fon::H => "h",
            Fon::Ch2 => "ç", Fon::Jj => "ʝ", Fon::Ch => "tʃ", Fon::Jh => "dʒ", Fon::Ts => "ts", Fon::Dz => "dz",
            Fon::M => "m", Fon::N => "n", Fon::Ny => "ɲ", Fon::Ng => "ŋ", Fon::L => "l", Fon::Ly => "ʎ",
            Fon::Lv => "ɫ", Fon::R => "ɾ", Fon::Rr => "r", Fon::Ra => "ɹ", Fon::Ru => "ʁ",
            Fon::Pau => "|", Fon::Glo => "ʔ", Fon::Nn => "n\u{329}", Fon::Tg => "ʔ",
        }
    }
    #[inline]
    pub fn es_vocal(self) -> bool {
        (self as u8) <= (Fon::En as u8)
    }
    /// ¿Puede ser el centro de una sílaba? Las vocales y la «n» silábica.
    #[inline]
    pub fn es_nucleo(self) -> bool {
        self.es_vocal() || self == Fon::Nn
    }
    /// Fonema de un número (el orden de la lista).
    pub fn de_numero(n: u8) -> Option<Fon> {
        TODOS.get(n as usize).copied()
    }
    #[inline]
    pub fn es_silencio(self) -> bool {
        matches!(self, Fon::Pau | Fon::Glo)
    }
    #[inline]
    pub fn clase(self) -> Clase {
        datos(self).clase
    }
}

/// Un segmento fonético dentro de una frase.
#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub fon: Fon,
    /// 0 = átona, 1 = acento principal, 2 = acento secundario.
    pub acento: u8,
    /// Vocal nasalizada (francés, portugués).
    pub nasal: bool,
    /// Sonido largo (geminadas italianas, vocales largas alemanas).
    pub largo: bool,
    /// Primer segmento de una palabra.
    pub ini_palabra: bool,
    /// La palabra lleva énfasis (palabra de contenido, no clítico).
    pub contenido: bool,
    /// Clase de la palabra para la melodía (véase [`tonal`]): dice si su
    /// acento léxico se convierte en acento tonal de la frase.
    pub tonal: u8,
    /// Clase de la palabra en los idiomas con melodía aprendida
    /// (véase `tonos::Clases`).
    pub lexica: u8,
}

/// Clases de palabra para la melodía de la frase.
pub mod tonal {
    /// Lleva acento tonal si tiene acento léxico.
    pub const NORMAL: u8 = 0;
    /// Conserva su acento léxico pero no destaca en la melodía («ha», «este», «muy»).
    pub const NUNCA: u8 = 1;
    /// Verbo copulativo: solo destaca si abre una frase que no es pregunta («Es tarde»).
    pub const VERBO: u8 = 2;
    /// Negación: solo destaca si abre la frase ante una palabra acentuada («No hay»).
    /// Dentro de la frase o ante una palabra átona es [`NO_DEBIL`].
    pub const NEGACION: u8 = 3;
    /// Numeral: no destaca ante otro numeral («dos mil», «ciento veinte»).
    pub const NUMERAL: u8 = 4;
    /// Decena: numeral que tampoco destaca ante «y» y otro numeral («treinta y dos»).
    pub const DECENA: u8 = 5;
    /// Se comporta como átona en la melodía: ni destaca ni lleva el acento
    /// final si hay otra palabra acentuada («nivel uno»).
    pub const ATONA: u8 = 6;
    /// Apelativo o fórmula de cortesía: tras una coma, al final de la
    /// oración, va en un registro bajo («…, señor.», «…, por favor.»).
    pub const APELATIVO: u8 = 7;
    /// Negación que no destaca y se dice deprisa («No se puede», «ya no hay»).
    pub const NO_DEBIL: u8 = 8;
}

/// Transcripción fonética de unos segmentos: palabras separadas por espacios y
/// el acento («ˈ» principal, «ˌ» secundario) justo ante la vocal que lo lleva.
pub fn transcripcion(segs: &[Seg]) -> String {
    let mut t = String::new();
    for s in segs {
        if s.ini_palabra && !t.is_empty() {
            t.push(' ');
        }
        match s.acento {
            1 => t.push('ˈ'),
            2 => t.push('ˌ'),
            _ => {}
        }
        t.push_str(s.fon.afi());
        if s.nasal {
            t.push('\u{303}');
        }
        if s.largo {
            t.push('ː');
        }
    }
    t
}

/// Lee lo que escribe [`transcripcion`] para una palabra; `None` si hay algún
/// signo desconocido. Las nasales «ɑ̃, ɔ̃, ɛ̃» son fonemas propios.
pub fn de_transcripcion(t: &str) -> Option<Vec<Seg>> {
    let mut v: Vec<Seg> = Vec::new();
    let mut resto = t;
    let mut acento = 0;
    while !resto.is_empty() {
        if let Some(r) = resto.strip_prefix('ˈ') {
            (acento, resto) = (1, r);
            continue;
        }
        if let Some(r) = resto.strip_prefix('ˌ') {
            (acento, resto) = (2, r);
            continue;
        }
        let fon = TODOS.iter().copied().filter(|f| resto.starts_with(f.afi())).max_by_key(|f| (f.afi().len(), std::cmp::Reverse(*f as u8)))?;
        resto = &resto[fon.afi().len()..];
        let mut s = Seg { acento, ..Seg::nuevo(fon) };
        acento = 0;
        if let Some(r) = resto.strip_prefix('\u{303}') {
            resto = r;
            s.nasal = true;
            s.fon = match fon {
                Fon::Aa => Fon::An,
                Fon::Oa => Fon::On,
                Fon::Ea => Fon::En,
                f => f,
            };
        }
        if let Some(r) = resto.strip_prefix('ː') {
            resto = r;
            s.largo = true;
        }
        v.push(s);
    }
    (acento == 0).then_some(v)
}

impl Seg {
    pub const fn nuevo(fon: Fon) -> Seg {
        Seg { fon, acento: 0, nasal: false, largo: false, ini_palabra: false, contenido: true, tonal: 0, lexica: 0 }
    }
    pub const fn tonica(fon: Fon) -> Seg {
        Seg { fon, acento: 1, nasal: false, largo: false, ini_palabra: false, contenido: true, tonal: 0, lexica: 0 }
    }
}
