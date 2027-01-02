//! Español: castellano peninsular (con distinción s/z) y variantes con seseo
//! de Andalucía, Canarias y América.
//!
//! Todas las variantes comparten un único conjunto de reglas; lo que las
//! distingue está en la estructura [`Dialecto`] (seseo, aspiración de la
//! «s», jota aspirada, yeísmo rehilado, ene velar…).
//!
//! La ortografía española es casi fonémica, así que la pronunciación se
//! obtiene por reglas: silabeo, acento prosódico según las normas de
//! acentuación y alófonos (b/d/g aproximantes, nasales asimiladas, erre
//! simple y múltiple, diptongos e hiatos).

use super::{emojis_es, emojis_es_419, emojis_es_mx, Idioma, Palabras, TablaEmojis};
use crate::fonemas::{DatosFon, Fon, Seg, tonal};
use crate::plantillas::Juego;
use crate::tonos::{Clases, Tonos};

/// Rasgos dialectales: todas las variantes comparten las mismas reglas y
/// solo cambian estas banderas.
#[derive(Clone, Copy)]
pub struct Dialecto {
    /// «z» y «c» ante e, i suenan [s].
    pub seseo: bool,
    /// Aspiración de la «s» en coda → [h]: 0 no se aspira; 1 solo ante
    /// consonante (rioplatense); 2 ante consonante y ante pausa, pero se
    /// conserva ante vocal de la palabra siguiente (chileno, canario);
    /// 3 en toda coda (andaluz, caribeño).
    pub aspirar_s: u8,
    /// La «sh» de otras lenguas suena como una «s» («share» = «sare»). Solo en
    /// España y con el ajuste «extranjerismos» apagado.
    pub sh_como_s: bool,
    /// La jota es una aspiración suave [h] y no la velar [x].
    pub j_aspirada: bool,
    /// Yeísmo rehilado: «ll» e «y» consonante suenan [ʒ].
    pub rehilado: bool,
    /// La «n» final de palabra es velar [ŋ].
    pub n_velar: bool,
    /// Se pierde la «d» de «-ado» y la «d» final («cansao», «verdá»).
    pub perder_d: bool,
    /// Distingue «ll» [ʎ] de «y» [ʝ].
    pub distinguir_ll: bool,
    /// La «y» ante vocal es una semivocal [j] («mayo», «ya») y solo la «ll»
    /// suena [ʝ], como en la voz clásica mexicana.
    pub y_suave: bool,
    /// Usos americanos: «numeral», «primero de mayo», «me escuchas».
    pub americano: bool,
    /// Punto decimal y coma de millares.
    pub punto_decimal: bool,
    /// La barra se llama «diagonal».
    pub diagonal: bool,
    /// El signo «$» son pesos y no dólares.
    pub peso: bool,
    /// Tabla de emojis: 0 España, 1 Latinoamérica, 2 México.
    pub emojis: u8,
}

const CASTELLANO: Dialecto = Dialecto {
    seseo: false,
    aspirar_s: 0,
    sh_como_s: false,
    j_aspirada: false,
    rehilado: false,
    n_velar: false,
    perder_d: false,
    distinguir_ll: false,
    y_suave: false,
    americano: false,
    punto_decimal: false,
    diagonal: false,
    peso: false,
    emojis: 0,
};

/// Base de las variantes americanas: seseo, yeísmo y «s» firme.
const AMERICANO: Dialecto = Dialecto {
    seseo: true,
    americano: true,
    punto_decimal: true,
    emojis: 1,
    ..CASTELLANO
};

static PLANTILLAS_ES: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_es_ES.bin"));
static PLANTILLAS_MX: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_es_MX.bin"));
/// Melodía aprendida y clases de palabras (véase `tonos`).
pub(super) static TONOS_ES: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_es_ES.bin"));
pub(super) static CLASES_ES: Clases = Clases::nuevas(include_str!("../../datos/acentos_es_ES.txt"), None);
static TONOS_MX: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_es_MX.bin"));
static CLASES_MX: Clases = Clases::nuevas(include_str!("../../datos/acentos_es_MX.txt"), None);

pub struct Espanol {
    codigo: &'static str,
    nombre: [&'static str; 2],
    d: Dialecto,
}

pub static ES_ES: Espanol = Espanol { codigo: "es-ES", nombre: ["Español (España)", "Spanish (Spain)"], d: CASTELLANO };
/// El de España cuando no se quieren las palabras extranjeras a la inglesa.
static ES_ES_LITERAL: Espanol = Espanol { codigo: "es-ES", nombre: ES_ES.nombre, d: Dialecto { sh_como_s: true, ..CASTELLANO } };
pub static ES_AN: Espanol = Espanol {
    codigo: "es-ES-andaluz",
    nombre: ["Español (Andalucía)", "Spanish (Andalusia)"],
    d: Dialecto { seseo: true, aspirar_s: 3, j_aspirada: true, perder_d: true, ..CASTELLANO },
};
pub static ES_IC: Espanol = Espanol {
    codigo: "es-IC",
    nombre: ["Español (Canarias)", "Spanish (Canary Islands)"],
    d: Dialecto { seseo: true, aspirar_s: 2, j_aspirada: true, ..CASTELLANO },
};
pub static ES_MX: Espanol = Espanol {
    codigo: "es-MX",
    nombre: ["Español (México)", "Spanish (Mexico)"],
    d: Dialecto { y_suave: true, diagonal: true, peso: true, emojis: 2, ..AMERICANO },
};
pub static ES_US: Espanol = Espanol {
    codigo: "es-US",
    nombre: ["Español (Estados Unidos)", "Spanish (United States)"],
    d: Dialecto { y_suave: true, diagonal: true, ..AMERICANO },
};
pub static ES_AR: Espanol = Espanol {
    codigo: "es-AR",
    nombre: ["Español (Río de la Plata)", "Spanish (River Plate)"],
    d: Dialecto { aspirar_s: 1, rehilado: true, punto_decimal: false, peso: true, ..AMERICANO },
};
pub static ES_CO: Espanol = Espanol {
    codigo: "es-CO",
    nombre: ["Español (Colombia)", "Spanish (Colombia)"],
    d: Dialecto { j_aspirada: true, punto_decimal: false, peso: true, ..AMERICANO },
};
pub static ES_CU: Espanol = Espanol {
    codigo: "es-CU",
    nombre: ["Español (Caribe)", "Spanish (Caribbean)"],
    d: Dialecto { aspirar_s: 3, j_aspirada: true, n_velar: true, peso: true, ..AMERICANO },
};
pub static ES_CL: Espanol = Espanol {
    codigo: "es-CL",
    nombre: ["Español (Chile)", "Spanish (Chile)"],
    d: Dialecto { aspirar_s: 2, punto_decimal: false, peso: true, ..AMERICANO },
};
pub static ES_PE: Espanol = Espanol {
    codigo: "es-PE",
    nombre: ["Español (Perú y Andes)", "Spanish (Peru and Andes)"],
    d: Dialecto { distinguir_ll: true, ..AMERICANO },
};
pub static ES_419: Espanol =
    Espanol { codigo: "es-419", nombre: ["Español (Latinoamérica)", "Spanish (Latin America)"], d: Dialecto { y_suave: true, ..AMERICANO } };

/// Variante más cercana para un país o región («AR», «ve», «419»). Sirve
/// para cualquier código «es-XX»: lo desconocido se trata como español
/// latinoamericano neutro si no es de España.
pub fn variante_de_region(region: &str) -> &'static Espanol {
    match region.to_ascii_lowercase().as_str() {
        "es" | "ea" | "gq" | "ph" | "ad" | "150" | "001" => &ES_ES,
        "ic" => &ES_IC,
        // México y Centroamérica.
        "mx" | "gt" | "sv" | "hn" | "ni" | "cr" | "bz" | "013" => &ES_MX,
        "us" | "021" | "ca" => &ES_US,
        // Río de la Plata.
        "ar" | "uy" | "py" => &ES_AR,
        "co" => &ES_CO,
        // Caribe: Antillas, Venezuela y Panamá.
        "cu" | "do" | "pr" | "ve" | "pa" | "029" => &ES_CU,
        "cl" => &ES_CL,
        // Zona andina.
        "pe" | "bo" | "ec" => &ES_PE,
        _ => &ES_419,
    }
}

/// Variante de España a partir del subcódigo de variante («andaluz», «canarias»).
pub fn variante_de_espana(sub: &str) -> &'static Espanol {
    match sub.to_ascii_lowercase().as_str() {
        "andaluz" | "andalucia" | "an" => &ES_AN,
        "canario" | "canarias" | "ic" | "cn" => &ES_IC,
        _ => &ES_ES,
    }
}

const fn palabras(punto_decimal: bool, barra: &'static str, muestra: &'static str) -> Palabras {
    Palabras {
        menos: "menos",
        decimal_dicho: if punto_decimal { "punto" } else { "coma" },
        decimal: if punto_decimal { '.' } else { ',' },
        miles: if punto_decimal { ',' } else { '.' },
        punto: "punto",
        barra,
        dos_puntos: "dos puntos",
        guion: "guion",
        por_ciento: "por ciento",
        mayuscula: "mayúscula",
        espacio: "espacio",
        tabulador: "tabulador",
        nueva_linea: "nueva línea",
        simbolo: "símbolo",
        veces: "veces",
        muestra,
    }
}

const MUESTRA_ES: &str = "Hola, soy Tiresias, una voz pensada para lectores de pantalla. ¿Qué tal me oyes?";
const MUESTRA_AM: &str = "Hola, soy Tiresias, una voz pensada para lectores de pantalla. ¿Qué tal me escuchas?";

/// España: coma decimal y punto de millares.
static PALABRAS: Palabras = palabras(false, "barra", MUESTRA_ES);
/// México, Estados Unidos y Centroamérica: punto decimal y «diagonal».
static PALABRAS_MX: Palabras = palabras(true, "diagonal", MUESTRA_AM);
/// América con punto decimal (Caribe, Perú, español neutro).
static PALABRAS_AM_PUNTO: Palabras = palabras(true, "barra", MUESTRA_AM);
/// América con coma decimal (Cono Sur, Colombia).
static PALABRAS_AM_COMA: Palabras = palabras(false, "barra", MUESTRA_AM);

fn es_vocal_letra(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü' | 'à' | 'è' | 'ì' | 'ò' | 'ù' | 'â' | 'ê' | 'î' | 'ô' | 'û' | 'ä' | 'ë' | 'ï' | 'ö' | 'ã' | 'õ')
}

fn es_e_i(c: Option<char>) -> bool {
    matches!(c, Some('e' | 'i' | 'é' | 'í' | 'è' | 'ê' | 'ë' | 'î' | 'ï'))
}

/// Consonantes sonoras ante las que la «s» se sonoriza.
fn es_cons_sonora(f: Fon) -> bool {
    matches!(
        f,
        Fon::B | Fon::Bv | Fon::D | Fon::Dh | Fon::G | Fon::Gh | Fon::V | Fon::M | Fon::N | Fon::Ny | Fon::Ng | Fon::L
            | Fon::Ly | Fon::R | Fon::Rr | Fon::Jj | Fon::Zh | Fon::Jh
    )
}

/// Unidad intermedia del conversor: fonema más datos de la letra de origen.
#[derive(Clone, Copy)]
struct Uni {
    fon: Fon,
    /// 0 consonante, 1 vocal fuerte, 2 vocal débil.
    voc: u8,
    tilde: bool,
    /// Consonante reforzada («ll» en el español peninsular) o «s» que viene
    /// de «sh», que no se sonoriza («flashback»).
    fuerte: bool,
}

const X_COMO_JOTA: &[&str] = &[
    "méxico", "mexico", "mexicano", "mexicana", "mexicanos", "mexicanas", "oaxaca", "oaxaqueño", "oaxaqueña", "texas",
    "texano", "texana", "texanos", "texanas", "ximena", "xavier", "mexiquense", "mexicali",
];

/// Prefijos tras los que la «r» abre sílaba y es múltiple: «subrayar».
const R_TRAS_PREFIJO: &[&str] = &["subray", "subrog", "subrein", "abrog", "postrom", "posrom"];

fn empieza(w: &[char], prefijo: &str) -> bool {
    let n = prefijo.chars().count();
    w.len() >= n && w[..n].iter().copied().eq(prefijo.chars())
}

fn termina(w: &[char], sufijo: &str) -> bool {
    let n = sufijo.chars().count();
    w.len() >= n && w[w.len() - n..].iter().copied().eq(sufijo.chars())
}

impl Espanol {
    /// Rasgos dialectales de la variante.
    pub fn dialecto(&self) -> &Dialecto {
        &self.d
    }

    /// Sonido de «y» consonante y de «ll» yeísta.
    fn palatal(&self) -> Fon {
        if self.d.rehilado {
            Fon::Zh
        } else {
            Fon::Jj
        }
    }

    fn unidades(&self, w: &[char]) -> Vec<Uni> {
        let n = w.len();
        let d = &self.d;
        let mut u: Vec<Uni> = Vec::with_capacity(n + 2);
        let cons = |f: Fon| Uni { fon: f, voc: 0, tilde: false, fuerte: false };
        let palabra: String = w.iter().collect();
        let x_jota = X_COMO_JOTA.contains(&palabra.as_str());
        let zeta = if d.seseo { Fon::S } else { Fon::Th };
        let jota = if d.j_aspirada { Fon::H } else { Fon::X };
        let nvoc = w.iter().filter(|&&c| es_vocal_letra(c)).count();
        // «-ado», «-ados» de participios y nombres de tres sílabas o más.
        let pierde_ado = d.perder_d && nvoc >= 3 && (termina(w, "ado") || termina(w, "ados"));
        let r_prefijo = R_TRAS_PREFIJO.iter().any(|p| empieza(w, p));
        let mut i = 0;
        while i < n {
            let c = w[i];
            let sig = w.get(i + 1).copied();
            let sig2 = w.get(i + 2).copied();
            let prev = if i > 0 { Some(w[i - 1]) } else { None };
            match c {
                'a' | 'à' | 'â' | 'ä' | 'ã' => u.push(Uni { fon: Fon::A, voc: 1, tilde: false, fuerte: false }),
                'á' => u.push(Uni { fon: Fon::A, voc: 1, tilde: true, fuerte: false }),
                'e' | 'è' | 'ê' | 'ë' => u.push(Uni { fon: Fon::E, voc: 1, tilde: false, fuerte: false }),
                'é' => u.push(Uni { fon: Fon::E, voc: 1, tilde: true, fuerte: false }),
                'o' | 'ò' | 'ô' | 'ö' | 'õ' => u.push(Uni { fon: Fon::O, voc: 1, tilde: false, fuerte: false }),
                'ó' => u.push(Uni { fon: Fon::O, voc: 1, tilde: true, fuerte: false }),
                'i' | 'ì' | 'î' | 'ï' => u.push(Uni { fon: Fon::I, voc: 2, tilde: false, fuerte: false }),
                'í' => u.push(Uni { fon: Fon::I, voc: 2, tilde: true, fuerte: false }),
                'u' | 'ù' | 'û' | 'ü' => u.push(Uni { fon: Fon::U, voc: 2, tilde: false, fuerte: false }),
                'ú' => u.push(Uni { fon: Fon::U, voc: 2, tilde: true, fuerte: false }),
                'y' => {
                    if sig.map(es_vocal_letra).unwrap_or(false) {
                        let mut y = cons(if d.y_suave { Fon::J } else { self.palatal() });
                        // «ya», «cónyuge»: al empezar sílaba tras pausa o consonante es
                        // tan firme como la «ll»; entre vocales («mayo»), no.
                        y.fuerte = !d.americano && y.fon == Fon::Jj && !prev.map(es_vocal_letra).unwrap_or(false);
                        u.push(y);
                    } else {
                        u.push(Uni { fon: Fon::I, voc: 2, tilde: false, fuerte: false });
                    }
                }
                'h' => {
                    // «hielo» en las hablas que rehílan: la «i» se hace consonante.
                    if d.rehilado && i == 0 && sig == Some('i') && matches!(sig2, Some('e' | 'é')) {
                        u.push(cons(self.palatal()));
                        i += 1;
                    }
                }
                'c' => {
                    if sig == Some('h') {
                        u.push(cons(Fon::Ch));
                        i += 1;
                    } else if sig == Some('k') || (sig == Some('c') && !es_e_i(sig2)) {
                        // «rock», «Rebecca»: una sola ka.
                    } else if es_e_i(sig) {
                        // Con seseo, «escena» y «excelente» llevan una sola ese.
                        let tras_s = u.last().map(|x| x.fon == Fon::S).unwrap_or(false);
                        if !(d.seseo && tras_s) {
                            u.push(cons(zeta));
                        }
                    } else {
                        u.push(cons(Fon::K));
                    }
                }
                'q' => {
                    u.push(cons(Fon::K));
                    if sig == Some('u') && sig2.map(es_vocal_letra).unwrap_or(false) {
                        i += 1;
                    }
                }
                'g' => {
                    let oclusiva = i == 0 || matches!(prev, Some('n' | 'm'));
                    let g = if oclusiva { Fon::G } else { Fon::Gh };
                    if sig == Some('g') {
                        // «blogger»: una sola ge.
                    } else if es_e_i(sig) {
                        u.push(cons(jota));
                    } else if sig == Some('u') && es_e_i(sig2) {
                        u.push(cons(g));
                        i += 1;
                    } else if i == 0 && sig == Some('n') {
                        // «gnomo»: la g no suena.
                    } else {
                        u.push(cons(g));
                    }
                }
                // «hobby», «teddy», «pizza»: las dobles de otras lenguas son una sola.
                'b' | 'd' | 'k' | 'z' if sig == Some(c) => {}
                'b' if d.americano && sig == Some('v') => {}
                'b' | 'v' => {
                    let oclusiva = i == 0 || matches!(prev, Some('n' | 'm'));
                    u.push(cons(if oclusiva { Fon::B } else { Fon::Bv }));
                }
                'd' => {
                    if pierde_ado && prev == Some('a') && sig == Some('o') && i + 3 >= n {
                        // «cansado» → «cansao».
                    } else if d.perder_d && i + 1 == n && i > 0 && nvoc >= 2 {
                        // «verdad» → «verdá».
                    } else {
                        let oclusiva = i == 0 || matches!(prev, Some('n' | 'l'));
                        u.push(cons(if oclusiva { Fon::D } else { Fon::Dh }));
                    }
                }
                'z' => u.push(cons(zeta)),
                'ç' => u.push(cons(Fon::S)),
                's' => {
                    if sig == Some('h') && i == 2 && empieza(w, "de") && sig2.map(es_vocal_letra).unwrap_or(false) {
                        // «deshacer», «deshielo»: prefijo «des-» y hache muda.
                        u.push(cons(Fon::S));
                        i += 1;
                    } else if sig == Some('h') {
                        // «share», «show»: con el sonido inglés, o con la ese
                        // de siempre si en España se apagan los extranjerismos.
                        u.push(if d.sh_como_s { Uni { fuerte: true, ..cons(Fon::S) } } else { cons(Fon::Sh) });
                        i += 1;
                    } else if sig == Some('s') {
                        // «ss» de préstamos: una sola ese.
                    } else {
                        u.push(cons(Fon::S));
                    }
                }
                'x' => {
                    if x_jota {
                        u.push(cons(jota));
                    } else if i == 0 {
                        u.push(cons(Fon::S));
                    } else if !d.americano && d.aspirar_s > 0 && sig.map(|c| c.is_alphabetic() && !"aeiouáéíóúüh".contains(c)).unwrap_or(false) {
                        // En las hablas que aspiran la ese, «x» ante consonante
                        // se queda en esa ese: «texto», «extra». En las demás
                        // suena «ks», como en la voz de referencia.
                        u.push(cons(Fon::S));
                    } else {
                        u.push(cons(Fon::K));
                        u.push(cons(Fon::S));
                    }
                }
                'j' => u.push(cons(jota)),
                'l' => {
                    if sig == Some('l') {
                        let mut ll = cons(if d.distinguir_ll { Fon::Ly } else { self.palatal() });
                        // En el español peninsular la «ll» suena más firme que la «y».
                        ll.fuerte = !d.americano && ll.fon == Fon::Jj;
                        u.push(ll);
                        i += 1;
                    } else {
                        u.push(cons(Fon::L));
                    }
                }
                'ñ' => u.push(cons(Fon::Ny)),
                'n' => {
                    let f = match sig {
                        // «camping», «ranking»: la ge del final no suena.
                        Some('g') if sig2.is_none() => {
                            i += 1;
                            if d.n_velar { Fon::Ng } else { Fon::N }
                        }
                        Some('b' | 'v' | 'p' | 'm') => Fon::M,
                        Some('g' | 'k' | 'q' | 'j') => Fon::Ng,
                        Some('c') if !es_e_i(sig2) && sig2 != Some('h') => Fon::Ng,
                        Some('n') => {
                            // «nn»: una sola ene larga.
                            i += 1;
                            Fon::N
                        }
                        // «pan», «camión» con ene velar (Caribe).
                        None if d.n_velar && i > 0 => Fon::Ng,
                        _ => Fon::N,
                    };
                    u.push(cons(f));
                }
                'm' => {
                    if i == 0 && sig == Some('n') {
                        // «mnemotecnia»: la m no suena.
                    } else {
                        if sig == Some('m') {
                            i += 1;
                        }
                        u.push(cons(Fon::M));
                    }
                }
                'r' => {
                    if sig == Some('r') {
                        u.push(cons(Fon::Rr));
                        i += 1;
                    } else if i == 0 || matches!(prev, Some('n' | 'l' | 's')) {
                        u.push(cons(Fon::Rr));
                    } else if r_prefijo && matches!(prev, Some('b' | 't' | 's' | 'd')) && i <= 4 {
                        u.push(cons(Fon::Rr));
                    } else {
                        u.push(cons(Fon::R));
                    }
                }
                'p' => {
                    if i == 0 && matches!(sig, Some('s' | 't' | 'n')) {
                        // «psicología», «pterodáctilo»: la p no suena.
                    } else if sig == Some('h') {
                        u.push(cons(Fon::F));
                        i += 1;
                    } else if sig == Some('p') {
                    } else {
                        u.push(cons(Fon::P));
                    }
                }
                't' => {
                    if sig == Some('t') || (sig == Some('c') && sig2 == Some('h')) {
                        // «Betty», «match».
                    } else {
                        u.push(cons(Fon::T));
                    }
                }
                'k' => u.push(cons(Fon::K)),
                'f' => {
                    if sig != Some('f') {
                        u.push(cons(Fon::F));
                    }
                }
                'w' => {
                    if sig.map(es_vocal_letra).unwrap_or(false) {
                        u.push(cons(Fon::W));
                    } else {
                        u.push(Uni { fon: Fon::U, voc: 2, tilde: false, fuerte: false });
                    }
                }
                _ => {}
            }
            i += 1;
        }
        self.alofonos(&mut u);
        u
    }

    /// Alófonos que dependen de los sonidos vecinos dentro de la palabra:
    /// «s» sonora o aspirada.
    fn alofonos(&self, u: &mut Vec<Uni>) {
        let d = &self.d;
        let mut k = 0;
        while k < u.len() {
            let sig = u.get(k + 1).copied();
            let ant = if k > 0 { Some(u[k - 1]) } else { None };
            match u[k].fon {
                Fon::S if u[k].voc == 0 => {
                    let ante_cons = sig.map(|s| s.voc == 0).unwrap_or(false);
                    let es_final = sig.is_none() && k > 0;
                    if (ante_cons && d.aspirar_s >= 1) || (es_final && d.aspirar_s >= 3) || (es_final && d.aspirar_s == 2) {
                        u[k].fon = Fon::H;
                        // «extra» → «ehtra»: la «k» de la equis desaparece.
                        if ante_cons && k >= 2 && ant.map(|a| a.fon == Fon::K).unwrap_or(false) {
                            u.remove(k - 1);
                            continue;
                        }
                    } else if !u[k].fuerte && sig.map(|s| s.voc == 0 && es_cons_sonora(s.fon)).unwrap_or(false) {
                        // «mismo», «desde», «isla».
                        u[k].fon = Fon::Z;
                    }
                }
                _ => {}
            }
            k += 1;
        }
    }
}

/// Palabras acabadas en «-mente» que no son adverbios.
const NO_ADVERBIOS: &[&str] = &[
    "clemente", "inclemente", "vehemente", "implemente", "complemente", "suplemente", "incremente", "fundamente",
    "reglamente", "parlamente", "atormente", "ornamente", "fermente", "medicamente", "juramente", "sacramente",
    "tormente", "testamente",
];

/// Si la palabra es un adverbio en «-mente», devuelve dónde empieza «mente».
fn corte_mente(w: &[char]) -> Option<usize> {
    if w.len() < 9 || !termina(w, "mente") {
        return None;
    }
    let corte = w.len() - 5;
    // El adjetivo termina en «a», «e» o consonante: «rápida», «alegre», «fácil».
    if !matches!(w[corte - 1], 'a' | 'e' | 'l' | 'r' | 'z' | 's' | 'n') {
        return None;
    }
    if w[..corte].iter().filter(|&&c| es_vocal_letra(c)).count() < 2 {
        return None;
    }
    let palabra: String = w.iter().collect();
    if NO_ADVERBIOS.contains(&palabra.as_str()) {
        return None;
    }
    Some(corte)
}

/// Convierte las unidades en segmentos resolviendo diptongos y acento.
/// `letras` es la palabra escrita (decide el acento cuando no hay tilde) y
/// `acento` el valor que recibe la sílaba tónica (1 principal, 2 secundario).
fn silabear(mut u: Vec<Uni>, letras: &[char], acento: u8, out: &mut Vec<Seg>) {
    // «Sarah», «Noah», «Deborah»: la hache muda del final no cuenta para el acento.
    let letras = match letras {
        [antes @ .., 'h'] if antes.last().is_some_and(|&c| es_vocal_letra(c)) => antes,
        // «Camping», «marketing»: la ge que no suena tampoco.
        [antes @ .., 'g'] if antes.last() == Some(&'n') => antes,
        _ => letras,
    };
    let ultima_letra = letras.last().copied();
    let n = u.len();
    // nucleo[i] = la unidad i es núcleo silábico.
    let mut nucleo = vec![false; n];
    let mut prev_nucleo = false;
    for i in 0..n {
        if u[i].voc == 0 {
            prev_nucleo = false;
            continue;
        }
        if u[i].voc == 1 || u[i].tilde {
            nucleo[i] = true;
            prev_nucleo = true;
            continue;
        }
        // Vocal débil sin tilde.
        let sig_vocal = i + 1 < n && u[i + 1].voc != 0;
        if prev_nucleo {
            // Semivocal de un diptongo decreciente: «aire», «hoy».
            u[i].fon = if u[i].fon == Fon::I { Fon::J } else { Fon::W };
            prev_nucleo = false;
        } else if sig_vocal {
            // Semiconsonante de un diptongo creciente: «tierra», «cuida».
            u[i].fon = if u[i].fon == Fon::I { Fon::J } else { Fon::W };
            prev_nucleo = false;
        } else {
            nucleo[i] = true;
            prev_nucleo = true;
        }
    }
    let idx: Vec<usize> = (0..n).filter(|&i| nucleo[i]).collect();
    let mut tonica: Option<usize> = idx.iter().rev().find(|&&i| u[i].tilde).copied();
    if tonica.is_none() && !idx.is_empty() {
        let mut llana = matches!(ultima_letra, Some('a' | 'e' | 'i' | 'o' | 'u' | 'n' | 's' | 'á' | 'é' | 'í' | 'ó' | 'ú'));
        // «hobby», «derby»: la «y» tras consonante es una i sin acento.
        if ultima_letra == Some('y') && letras.len() >= 2 && !es_vocal_letra(letras[letras.len() - 2]) {
            llana = true;
        }
        // Consonante más «s»: aguda («robots», «tictacs»).
        if ultima_letra == Some('s') && letras.len() >= 2 {
            let penultima = letras[letras.len() - 2];
            if !es_vocal_letra(penultima) && penultima != 'y' {
                llana = false;
            }
        }
        // «Samurai», «Dubai», «Tolstoi»: agudas, como si acabaran en «y».
        if ultima_letra == Some('i') && letras.len() >= 2 && matches!(letras[letras.len() - 2], 'a' | 'e' | 'o') {
            llana = false;
        }
        tonica = Some(if llana && idx.len() >= 2 { idx[idx.len() - 2] } else { idx[idx.len() - 1] });
    }
    for (i, x) in u.iter().enumerate() {
        let mut s = Seg::nuevo(x.fon);
        s.largo = x.fuerte && x.fon != Fon::S;
        if Some(i) == tonica {
            s.acento = acento;
        }
        out.push(s);
    }
}

const ATONAS: &[&str] = &[
    "el", "la", "los", "las", "lo", "un", "una", "unos", "unas", "de", "del", "a", "al", "en", "con", "por", "para", "sin",
    "sobre", "tras", "desde", "hasta", "entre", "hacia", "ante", "bajo", "y", "e", "o", "u", "que", "si", "pero", "mas",
    "sino", "aunque", "porque", "conque", "como", "cuando", "donde", "mientras", "quien", "quienes", "cual", "cuales",
    "tal", "cuyo", "cuya", "cuyos", "cuyas", "cuanto", "cuanta", "cuantos", "cuantas", "mi", "tu", "su", "mis", "tus",
    "sus", "nuestro", "nuestra", "nuestros", "nuestras", "vuestro", "vuestra", "vuestros", "vuestras", "me", "te", "se",
    "nos", "os", "le", "les", "aun", "don", "doña", "san", "fray", "sor",
];

/// Palabras que dentro de la frase se dicen sin acento tonal aunque tengan
/// sílaba fuerte propia («cerca de casa», «según él», «solo uno»).
const TONAL_ATONAS: &[&str] = &["uno", "muy", "según", "cerca", "lejos", "dentro", "detrás", "frente"];

/// Palabras con acento léxico que no llevan acento tonal dentro de la frase:
/// formas de «haber», demostrativos y algunos adverbios y pronombres.
const SIN_ACENTO_TONAL: &[&str] = &[
    "ha", "han", "has", "he", "hemos", "habéis", "haber", "habrá", "habrán", "habrás", "habré", "habremos", "había",
    "habían", "habías", "habíamos", "habría", "habrías", "habrían", "habríamos", "haya", "hayas", "hayan", "hayamos", "hubo",
    "hubiera", "hubieras", "hubieran", "hubiéramos", "este", "esta", "estos", "estas", "ese", "esa", "esos", "esas",
    "aquel", "aquella", "aquellos", "aquellas", "mismo", "misma", "mismos", "mismas", "algo", "tan", "tanto", "contra",
    "fuera", "ir", "mí", "ti", "ningún",
];

/// Formas de «ser» y «estar»: solo llevan acento tonal cuando abren la frase.
const COPULATIVOS: &[&str] = &[
    "es", "son", "era", "eran", "eres", "eras", "éramos", "soy", "somos", "sois", "ser", "sea", "seas", "sean", "seamos",
    "será", "serán", "serás", "seré", "seremos", "sería", "serías", "serían", "está", "están", "estás", "estoy", "estamos",
    "estáis", "estaba", "estabas", "estaban", "estábamos", "estuvo", "estuve", "estuviste", "estuvimos", "estuvieron",
    "estuviera", "estuvieras", "estuvieran", "estará", "estarán", "estarás", "estaré", "estaremos", "estaría", "estarías",
    "estarían", "estaríamos", "esté", "estén", "estés", "estemos", "estar", "cada", "nunca",
];

/// Numerales que pierden el acento tonal ante otro numeral.
const NUMERALES: &[&str] = &[
    "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce",
    "quince", "veinte", "cien", "ciento", "quinientos", "quinientas", "mil", "millón", "millones",
];

const DECENAS_TONALES: &[&str] = &["treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];

/// Conjunciones ante las que la coma no hace subir el tono.
const CONJUNCIONES_DEBILES: &[&str] = &["y", "e", "o", "u", "pero", "mas", "sino", "aunque", "porque", "si"];

/// Palabras ante las que el «no» que abre la frase no se marca.
const SIN_FUERZA_TRAS_NO: &[&str] = &[
    "ya", "siempre", "todo", "toda", "todos", "todas", "yo", "tú", "él", "ella", "ellos", "ellas", "usted", "ustedes", "nosotros", "aquí",
    "así", "ahora", "bien", "más", "menos", "solo", "sólo", "también", "tampoco", "ni", "muy", "según", "uno",
];

pub(super) fn clase_tonal_es(palabra: &str) -> u8 {
    if TONAL_ATONAS.contains(&palabra) {
        tonal::ATONA
    } else if matches!(palabra, "señor" | "señora" | "señorita" | "amigo" | "amiga" | "hijo" | "hija" | "favor") {
        tonal::APELATIVO
    } else if palabra == "no" {
        tonal::NEGACION
    } else if SIN_ACENTO_TONAL.contains(&palabra) {
        tonal::NUNCA
    } else if COPULATIVOS.contains(&palabra) {
        tonal::VERBO
    } else if DECENAS_TONALES.contains(&palabra) {
        tonal::DECENA
    } else if NUMERALES.contains(&palabra)
        || palabra.starts_with("dieci")
        || palabra.starts_with("veinti")
        || palabra.ends_with("cientos")
        || palabra.ends_with("cientas")
    {
        tonal::NUMERAL
    } else {
        tonal::NORMAL
    }
}

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "a", "ante", "bajo", "bueno", "con", "contra", "de", "desde", "e", "en", "entonces", "entre", "hacia", "hasta",
    "o", "para", "pero", "por", "pues", "según", "sin", "sobre", "tras", "u", "y",
];

const INTERROGATIVAS: &[&str] = &[
    "qué", "quién", "quiénes", "cuál", "cuáles", "cómo", "cuándo", "cuánto", "cuánta", "cuántos", "cuántas", "dónde",
    "adónde",
];

const UNIDADES: [&str; 30] = [
    "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece",
    "catorce", "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve", "veinte", "veintiuno", "veintidós",
    "veintitrés", "veinticuatro", "veinticinco", "veintiséis", "veintisiete", "veintiocho", "veintinueve",
];
const DECENAS: [&str; 10] = ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
const CENTENAS: [&str; 10] = [
    "", "ciento", "doscientos", "trescientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos",
    "ochocientos", "novecientos",
];

#[derive(Clone, Copy, PartialEq)]
enum Genero {
    /// «uno», «veintiuno».
    Pleno,
    /// «un», «veintiún» (ante sustantivo masculino, «mil» o «millones»).
    Apocope,
    /// «una», «veintiuna», «doscientas».
    Femenino,
}

fn hasta_999(n: u64, g: Genero, s: &mut String) {
    let c = (n / 100) as usize;
    let r = (n % 100) as usize;
    if n == 100 {
        s.push_str("cien");
        return;
    }
    if c > 0 {
        let cen = CENTENAS[c];
        if g == Genero::Femenino && c > 1 {
            s.push_str(&cen[..cen.len() - 2]);
            s.push_str("as");
        } else {
            s.push_str(cen);
        }
        if r > 0 {
            s.push(' ');
        }
    }
    if r == 0 {
        return;
    }
    if r < 30 {
        match (r, g) {
            (1, Genero::Apocope) => s.push_str("un"),
            (1, Genero::Femenino) => s.push_str("una"),
            (21, Genero::Apocope) => s.push_str("veintiún"),
            (21, Genero::Femenino) => s.push_str("veintiuna"),
            _ => s.push_str(UNIDADES[r]),
        }
    } else {
        s.push_str(DECENAS[r / 10]);
        let u = r % 10;
        if u > 0 {
            s.push_str(" y ");
            match (u, g) {
                (1, Genero::Apocope) => s.push_str("un"),
                (1, Genero::Femenino) => s.push_str("una"),
                _ => s.push_str(UNIDADES[u]),
            }
        }
    }
}

fn hasta_millon(n: u64, g: Genero, s: &mut String) {
    let miles = n / 1000;
    let resto = n % 1000;
    if miles > 0 {
        if miles > 1 {
            hasta_999(miles, if g == Genero::Femenino { Genero::Femenino } else { Genero::Apocope }, s);
            s.push(' ');
        }
        s.push_str("mil");
        if resto > 0 {
            s.push(' ');
        }
    }
    if resto > 0 {
        hasta_999(resto, g, s);
    }
}

fn cardinal_es(n: u64, g: Genero) -> String {
    if n == 0 {
        return "cero".to_string();
    }
    let mut s = String::new();
    const MILLON: u64 = 1_000_000;
    const BILLON: u64 = 1_000_000_000_000;
    const TRILLON: u64 = 1_000_000_000_000_000_000;
    let mut resto = n;
    for (valor, uno, varios) in [(TRILLON, "un trillón", "trillones"), (BILLON, "un billón", "billones"), (MILLON, "un millón", "millones")] {
        let k = resto / valor;
        resto %= valor;
        if k == 0 {
            continue;
        }
        if !s.is_empty() {
            s.push(' ');
        }
        if k == 1 {
            s.push_str(uno);
        } else {
            hasta_millon(k, Genero::Apocope, &mut s);
            s.push(' ');
            s.push_str(varios);
        }
    }
    if resto > 0 {
        if !s.is_empty() {
            s.push(' ');
        }
        hasta_millon(resto, g, &mut s);
    }
    s
}

const ORD_UNI: [&str; 10] =
    ["", "primero", "segundo", "tercero", "cuarto", "quinto", "sexto", "séptimo", "octavo", "noveno"];
const ORD_DEC: [&str; 10] = [
    "", "décimo", "vigésimo", "trigésimo", "cuadragésimo", "quincuagésimo", "sexagésimo", "septuagésimo", "octogésimo",
    "nonagésimo",
];
const ORD_CEN: [&str; 10] = [
    "", "centésimo", "ducentésimo", "tricentésimo", "cuadringentésimo", "quingentésimo", "sexcentésimo",
    "septingentésimo", "octingentésimo", "noningentésimo",
];

const MESES: [&str; 12] = [
    "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre",
    "diciembre",
];

fn letra_es(c: char) -> Option<String> {
    let simple = match c {
        'a' => "a",
        'b' => "be",
        'c' => "ce",
        'd' => "de",
        'e' => "e",
        'f' => "efe",
        'g' => "ge",
        'h' => "hache",
        'i' => "i",
        'j' => "jota",
        'k' => "ka",
        'l' => "ele",
        'm' => "eme",
        'n' => "ene",
        'ñ' => "eñe",
        'o' => "o",
        'p' => "pe",
        'q' => "cu",
        'r' => "erre",
        's' => "ese",
        't' => "te",
        'u' => "u",
        'v' => "uve",
        'w' => "uve doble",
        'x' => "equis",
        'y' => "i griega",
        'z' => "zeta",
        'ç' => "ce cedilla",
        'ß' => "eszet",
        'æ' => "a e",
        'œ' => "o e",
        'ø' => "o barrada",
        'å' => "a con anillo",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = letra_es(base)?;
    let m = match marca {
        1 => "con acento",
        2 => "con acento grave",
        3 => "con circunflejo",
        4 => "con diéresis",
        5 => "con tilde",
        8 => "con carón",
        _ => crate::tipografia::nombre_marca("es", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

/// La «y» rioplatense («yo», «calle») no está en la voz de referencia: se le da
/// la duración de una fricativa entre vocales.
fn ajuste_americano(f: Fon, d: &mut DatosFon) {
    if f == Fon::Zh {
        d.dur = 105.0;
    }
}

/// Vocal de una palabra de una sílaba dicha sola, en ms, según la consonante
/// que la cierra: «a», «e», «i», «o» y «u» tras una consonante sonora
/// («bal», «bel»...), en la voz de referencia. `racimo`: le sigue otra
/// consonante («build», «test»).
fn cierre_suelto(americano: bool, cierre: Fon, racimo: Option<Fon>) -> Option<[f32; 5]> {
    // Ante otra consonante, en América cuenta si esa es sonora.
    let sonora = matches!(racimo, Some(Fon::D | Fon::Dh | Fon::B | Fon::Bv | Fon::G | Fon::Gh | Fon::M | Fon::N | Fon::L));
    Some(match (americano, cierre, racimo.is_some()) {
        (false, Fon::L, false) => [162.0, 148.0, 133.0, 148.0, 133.0],
        (false, Fon::N, false) => [157.0, 141.0, 126.0, 131.0, 116.0],
        (false, Fon::M, false) => [162.0, 146.0, 131.0, 146.0, 131.0],
        (false, Fon::S | Fon::Sh, false) => [112.0, 100.0, 88.0, 100.0, 88.0],
        (false, Fon::Th | Fon::K | Fon::T, false) => [112.0, 100.0, 88.0, 90.0, 78.0],
        (false, Fon::P, false) => [112.0, 90.0, 78.0, 105.0, 93.0],
        (false, Fon::F, false) => [112.0, 105.0, 93.0, 105.0, 93.0],
        (false, Fon::R, false) => [179.0, 137.0, 120.0, 137.0, 120.0],
        (false, Fon::Dh | Fon::Gh, false) => [147.0, 133.0, 118.0, 123.0, 108.0],
        (false, Fon::Bv, false) => [147.0, 123.0, 108.0, 138.0, 123.0],
        (false, Fon::Jj | Fon::Ly, false) => [97.0, 95.0, 83.0, 85.0, 73.0],
        (false, Fon::L, true) => [153.0, 139.0, 125.0, 139.0, 125.0],
        (false, Fon::N | Fon::M, true) => [143.0, 113.0, 101.0, 129.0, 115.0],
        (false, Fon::Ng, true) => [138.0, 108.0, 96.0, 114.0, 100.0],
        (false, Fon::R, true) => [149.0, 109.0, 95.0, 109.0, 95.0],
        (false, Fon::S, true) => [91.0, 81.0, 71.0, 81.0, 71.0],
        (false, Fon::K | Fon::T, true) => [91.0, 81.0, 71.0, 71.0, 61.0],
        (false, Fon::P, true) => [91.0, 71.0, 61.0, 86.0, 76.0],
        (false, Fon::F, true) => [91.0, 86.0, 76.0, 86.0, 76.0],
        (true, Fon::L, false) => [148.0, 140.0, 133.0, 140.0, 133.0],
        (true, Fon::N, false) => [193.0, 182.0, 172.0, 172.0, 162.0],
        (true, Fon::M, false) => [198.0, 187.0, 177.0, 187.0, 177.0],
        (true, Fon::S, false) => [116.0, 110.0, 103.0, 110.0, 103.0],
        (true, Fon::K | Fon::T | Fon::Sh, false) => [116.0, 110.0, 103.0, 100.0, 93.0],
        (true, Fon::P, false) => [116.0, 100.0, 93.0, 115.0, 108.0],
        (true, Fon::F, false) => [116.0, 115.0, 108.0, 115.0, 108.0],
        (true, Fon::R, false) => [170.0, 136.0, 127.0, 136.0, 127.0],
        (true, Fon::Dh | Fon::Gh, false) => [157.0, 148.0, 140.0, 138.0, 130.0],
        (true, Fon::Bv, false) => [157.0, 138.0, 130.0, 153.0, 145.0],
        (true, Fon::Jj | Fon::Ly, false) => [101.0, 105.0, 98.0, 95.0, 88.0],
        (true, Fon::L, true) if sonora => [147.0, 139.0, 132.0, 139.0, 132.0],
        (true, Fon::L, true) => [139.0, 132.0, 125.0, 132.0, 125.0],
        (true, Fon::N | Fon::M, true) => [175.0, 166.0, 157.0, 166.0, 157.0],
        (true, Fon::Ng, true) => [170.0, 161.0, 152.0, 151.0, 142.0],
        (true, Fon::R, true) if sonora => [141.0, 109.0, 101.0, 109.0, 101.0],
        (true, Fon::R, true) => [113.0, 82.0, 76.0, 82.0, 76.0],
        (true, Fon::S, true) => [95.0, 89.0, 83.0, 89.0, 83.0],
        (true, Fon::K | Fon::T, true) => [95.0, 89.0, 83.0, 79.0, 73.0],
        (true, Fon::P, true) => [95.0, 79.0, 73.0, 94.0, 88.0],
        (true, Fon::F, true) => [95.0, 94.0, 88.0, 94.0, 88.0],
        _ => return None,
    })
}

/// Duración en ms de la vocal de una palabra trabada de una sílaba dicha sola
/// («web», «red», «build»). La voz de referencia la saca de dos cosas: la
/// consonante que la cierra y cómo empieza la palabra.
fn vocal_suelta(americano: bool, segs: &[Seg], i: usize) -> Option<f32> {
    let v = match segs[i].fon {
        Fon::A => 0,
        Fon::E => 1,
        Fon::I => 2,
        Fon::O => 3,
        Fon::U => 4,
        _ => return None,
    };
    let cierre = match segs.get(i + 1)?.fon {
        Fon::Rr => Fon::R,
        f => f,
    };
    let racimo = segs.get(i + 2).map(|s| s.fon);
    let ms = cierre_suelto(americano, cierre, racimo)?[v];
    let sorda = |f: Fon| matches!(f, Fon::P | Fon::T | Fon::K | Fon::F | Fon::Th | Fon::S | Fon::Sh | Fon::Ch | Fon::X | Fon::H);
    // La «ll» final («bell») se comporta como una sorda.
    let breve = sorda(cierre) || matches!(cierre, Fon::Jj | Fon::Ly);
    let nasal = matches!(cierre, Fon::N | Fon::M) && racimo.is_none();
    if i == 0 {
        // «al», «es», «ex»: sin consonante delante.
        return Some(ms * match cierre {
            _ if americano && nasal => 1.0,
            _ if americano => 1.06,
            Fon::R => 0.78,
            _ if nasal => 0.88,
            _ if breve => 1.24,
            _ => 0.94,
        });
    }
    let previa = segs[i - 1].fon;
    let ms = match previa {
        _ if !americano && racimo.is_some() && sorda(cierre) && (sorda(previa) || previa == Fon::Jj) => ms + 14.0,
        _ if americano && breve && sorda(previa) => ms - 13.0,
        Fon::R | Fon::Rr if americano => ms * if matches!(cierre, Fon::L | Fon::N | Fon::M | Fon::Ng) { 1.21 } else { 1.25 },
        _ => ms,
    };
    // «flan», «tren», «bien», o tres consonantes al final: algo más breve.
    let largo = i > 1 || segs.len() > i + 3;
    let ms = if !largo { ms } else if nasal { ms * 0.883 } else { ms * 0.935 };
    // «plan», «club», «clip»: en el español de España, todavía más.
    let tras_pl = !americano && previa == Fon::L && i > 1 && matches!(segs[i - 2].fon, Fon::P | Fon::K);
    Some(if !tras_pl { ms } else if breve { ms - 22.0 } else { ms - 28.0 })
}

/// Duración en ms de la vocal átona que cierra la frase ante «r» o «l» finales
/// («Alcántar», «Héctor», «túnel»). En la voz de referencia depende de lo que
/// lleva delante, de si la palabra es llana y de si la frase queda en el aire
/// (`larga`): una coma alarga «azúcar», pero no «Júpiter».
fn vocal_final(americano: bool, segs: &[Seg], i: usize, larga: bool) -> Option<f32> {
    let v = match segs[i].fon {
        Fon::A => 0,
        Fon::E => 1,
        Fon::I => 2,
        Fon::O => 3,
        Fon::U => 4,
        _ => return None,
    };
    let erre = match segs.get(i + 1)?.fon {
        Fon::R | Fon::Rr => true,
        Fon::L => false,
        _ => return None,
    };
    if i + 2 != segs.len() {
        return None;
    }
    let inicio = segs[..=i].iter().rposition(|s| s.ini_palabra)?;
    let tonica = inicio + segs[inicio..i].iter().position(|s| s.acento == 1)?;
    if tonica + 1 >= i {
        return None; // Vocales en hiato: «sentíos».
    }
    let llana = !segs[tonica + 1..i].iter().any(|s| s.fon.es_nucleo());
    let previa = segs[i - 1].fon;
    // La consonante de delante de la previa, si forman grupo.
    let antes = (i - 2 > tonica).then(|| segs[i - 2].fon);
    let oclusiva = |f: Fon| matches!(f, Fon::P | Fon::T | Fon::K | Fon::B | Fon::Bv | Fon::D | Fon::Dh | Fon::G | Fon::Gh | Fon::F);
    let vibrante = matches!(previa, Fon::R | Fon::Rr);
    // 0: tras consonante sonora (en América, solo tras erre); 1: tras las
    // demás; 2: tras «ch», semivocal o un grupo («Óscar»); 3: tras «tr», «br»...
    let caso = match antes {
        _ if matches!(previa, Fon::Ch | Fon::J | Fon::W) => 2,
        Some(a) if oclusiva(a) && vibrante => if llana || americano { 3 } else { 2 },
        Some(a) if oclusiva(a) && previa == Fon::L => 2,
        Some(Fon::S) if oclusiva(previa) => 2,
        _ if vibrante && (llana || americano) => 0,
        _ if americano || !llana => 1,
        _ if matches!(previa, Fon::B | Fon::Bv | Fon::D | Fon::Dh | Fon::G | Fon::Gh | Fon::M | Fon::N | Fon::Ny) => 0,
        _ => 1,
    };
    let larga = larga && llana;
    let ms = FINALES[americano as usize][!erre as usize][caso][larga as usize][v];
    // Ante «r», la lengua que viene de los dientes tarda más en llegar a la
    // «o» y a la «u», y los labios de la «f», a la «i».
    Some(ms + match (previa, v) {
        _ if !erre || larga => 0.0,
        (Fon::S | Fon::Th, 3 | 4) => 7.0,
        (Fon::T, 3) => 4.0,
        (Fon::F, 2) => 7.0,
        _ => 0.0,
    })
}

/// Medidas de [`vocal_final`] en la voz de referencia: España y América; «r» y
/// «l»; los cuatro casos de lo que va delante; frase cerrada y en el aire; y
/// «a», «e», «i», «o» y «u».
const FINALES: [[[[[f32; 5]; 2]; 4]; 2]; 2] = [
    [
        [
            [[70.0, 45.0, 45.0, 45.0, 45.0], [121.0, 94.0, 89.0, 94.0, 89.0]],
            [[61.0, 36.0, 41.0, 36.0, 41.0], [90.0, 65.0, 72.0, 65.0, 72.0]],
            [[56.0, 31.0, 36.0, 31.0, 36.0], [84.0, 59.0, 65.0, 59.0, 65.0]],
            [[65.0, 45.0, 45.0, 45.0, 45.0], [114.0, 86.0, 82.0, 86.0, 82.0]],
        ],
        [
            [[80.0, 79.0, 76.0, 79.0, 76.0], [112.0, 110.0, 106.0, 110.0, 106.0]],
            [[60.0, 60.0, 64.0, 60.0, 64.0], [85.0, 85.0, 91.0, 85.0, 91.0]],
            [[56.0, 56.0, 60.0, 56.0, 60.0], [80.0, 80.0, 85.0, 80.0, 85.0]],
            [[75.0, 74.0, 71.0, 74.0, 71.0], [105.0, 103.0, 100.0, 103.0, 100.0]],
        ],
    ],
    [
        [
            [[70.0, 48.0, 48.0, 48.0, 48.0], [119.0, 99.0, 92.0, 99.0, 92.0]],
            [[65.0, 43.0, 38.0, 43.0, 38.0], [95.0, 74.0, 68.0, 74.0, 68.0]],
            [[60.0, 38.0, 34.0, 38.0, 34.0], [89.0, 67.0, 62.0, 67.0, 62.0]],
            [[65.0, 45.0, 45.0, 45.0, 45.0], [111.0, 91.0, 84.0, 91.0, 84.0]],
        ],
        [
            [[75.0, 78.0, 73.0, 78.0, 73.0], [105.0, 109.0, 103.0, 109.0, 103.0]],
            [[60.0, 62.0, 59.0, 62.0, 59.0], [85.0, 88.0, 83.0, 88.0, 83.0]],
            [[56.0, 58.0, 55.0, 58.0, 55.0], [80.0, 83.0, 78.0, 83.0, 78.0]],
            [[70.0, 73.0, 69.0, 73.0, 69.0], [99.0, 102.0, 97.0, 102.0, 97.0]],
        ],
    ],
];

impl Idioma for Espanol {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    fn clases(&self) -> Option<&'static Clases> {
        Some(if self.d.americano { &CLASES_MX } else { &CLASES_ES })
    }
    /// «No», «muy», «uno», «dentro»... van con acento o sin él según la frase.
    /// «Compra las», o un renglón que acaba en «la»: el artículo lleva acento si
    /// no le sigue nada. «El» y «un» no.
    fn fuerte_al_final(&self, palabra: &str) -> bool {
        matches!(palabra, "la" | "las" | "una" | "unos" | "unas")
    }

    fn fuerza(&self) -> Option<&'static crate::fuerza::Fuerza> {
        if self.d.americano { crate::fuerza::es_mx() } else { crate::fuerza::es() }
    }

    fn rasgos(&self) -> crate::acustica::Rasgos {
        // «robot», «clic»: la «t» y la «k» finales se sueltan con un soplo breve.
        const SOPLO_FINAL: f32 = 50.0;
        if self.d.americano {
            // Español de América: melodía y ritmo medidos en el de México.
            return crate::acustica::Rasgos {
                tonos: Some(&TONOS_MX),
                plantillas: Some(&PLANTILLAS_MX),
                colas: crate::colas::de("es-MX"),
                soplo_final: SOPLO_FINAL,
                soplo_suave: true,
                ajuste: Some(ajuste_americano),
                vocal_suelta: Some(|s, i| vocal_suelta(true, s, i)),
                vocal_final: Some(|s, i, larga| vocal_final(true, s, i, larga)),
                explosion_minima: 5.0,
                pico_suelto: 109.9,
                // La voz de referencia renueva los valores cada milisegundo
                // en el español de América y cada cinco en el de España.
                paso_ms: 1.0,
                ..Default::default()
            };
        }
        crate::acustica::Rasgos {
            tonos: Some(&TONOS_ES),
            plantillas: Some(&PLANTILLAS_ES),
            colas: crate::colas::de("es-ES"),
            vocal_suelta: Some(|s, i| vocal_suelta(false, s, i)),
            vocal_final: Some(|s, i, larga| vocal_final(false, s, i, larga)),
            explosion_minima: 5.0,
            pico_suelto: 69.7,
            soplo_final: SOPLO_FINAL,
            soplo_suave: true,
            ..Default::default()
        }
    }
    fn palabras(&self) -> &'static Palabras {
        match (self.d.americano, self.d.punto_decimal, self.d.diagonal) {
            (false, _, _) => &PALABRAS,
            (true, true, true) => &PALABRAS_MX,
            (true, true, false) => &PALABRAS_AM_PUNTO,
            (true, false, _) => &PALABRAS_AM_COMA,
        }
    }
    fn emojis(&self) -> &'static TablaEmojis {
        match self.d.emojis {
            0 => emojis_es(),
            2 => emojis_es_mx(),
            _ => emojis_es_419(),
        }
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        let w: Vec<char> = palabra.chars().filter(|c| c.is_alphabetic()).collect();
        if w.is_empty() {
            return;
        }
        // «muy»: el acento va en la «u» y la «y» es la semivocal.
        if w.len() == 3 && w[0] == 'm' && w[1] == 'u' && w[2] == 'y' {
            out.push(Seg::nuevo(Fon::M));
            out.push(Seg::tonica(Fon::U));
            out.push(Seg::nuevo(Fon::J));
            return;
        }
        // Una consonante suelta se dice por su nombre («s» → «ese»).
        if w.len() == 1 && !es_vocal_letra(w[0]) && w[0] != 'y' {
            if let Some(nombre) = letra_es(w[0]) {
                for (k, parte) in nombre.split(' ').enumerate() {
                    let antes = out.len();
                    self.fonemas(parte, out);
                    if k > 0 {
                        if let Some(s) = out.get_mut(antes) {
                            s.ini_palabra = true;
                        }
                    }
                }
                return;
            }
        }
        // Adverbios en «-mente»: dos acentos, el del adjetivo y el de «mente»
        // («rápidamente», «fácilmente»).
        if let Some(corte) = corte_mente(&w) {
            let adjetivo = &w[..corte];
            silabear(self.unidades(adjetivo), adjetivo, 1, out);
            let mente = &w[corte..];
            silabear(self.unidades(mente), mente, 1, out);
            return;
        }
        let u = self.unidades(&w);
        if u.iter().all(|x| x.voc == 0) && w.len() > 1 {
            // Sin vocales (siglas en minúscula, «pdf»): se deletrea.
            for (k, &c) in w.iter().enumerate() {
                if let Some(nombre) = letra_es(c) {
                    for parte in nombre.split(' ') {
                        let antes = out.len();
                        self.fonemas(parte, out);
                        if k > 0 || antes > 0 {
                            if let Some(s) = out.get_mut(antes) {
                                s.ini_palabra = true;
                            }
                        }
                    }
                }
            }
            return;
        }
        // «English», «British»: donde la «sh» es una «s», cuenta como tal para el acento.
        let letras = if self.d.sh_como_s && w.ends_with(&['s', 'h']) { &w[..w.len() - 1] } else { &w[..] };
        silabear(u, letras, 1, out);
    }

    /// Alófonos entre palabras del mismo grupo fónico: «b, d, g» aproximantes
    /// salvo tras nasal (y «d» tras ele), nasal asimilada a la consonante
    /// siguiente («un beso» → [um b]) y «s» sonora o aspirada ante consonante.
    fn enlace(&self, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        if inicio == 0 || inicio >= segs.len() {
            return inicio;
        }
        // «No hay red» empieza con un «no» bien marcado; en «No se puede» o
        // «Todavía no hay red» el «no» se dice deprisa.
        if anterior == "no" {
            let a = segs[..inicio].iter().rposition(|s| s.ini_palabra).unwrap_or(0);
            if a > 0 || SIN_FUERZA_TRAS_NO.contains(&actual) || clase_tonal_es(actual) == tonal::NUNCA || self.atona(actual) {
                segs[a..inicio].iter_mut().for_each(|s| s.tonal = tonal::NO_DEBIL);
            }
        }
        let d = &self.d;
        let ant = segs[inicio - 1].fon;
        let pri = segs[inicio].fon;
        if ant.es_silencio() || pri.es_silencio() {
            return inicio;
        }
        let tras_nasal = matches!(ant, Fon::M | Fon::N | Fon::Ng | Fon::Ny);
        // --- Comienzo de la palabra actual ---
        match pri {
            Fon::B if !tras_nasal => segs[inicio].fon = Fon::Bv,
            Fon::D if !tras_nasal && ant != Fon::L => segs[inicio].fon = Fon::Dh,
            Fon::G if !tras_nasal => segs[inicio].fon = Fon::Gh,
            _ => {}
        }
        let pri = segs[inicio].fon;
        let pri_vocal = pri.es_vocal();
        // «Una yegua», «puedo ya», «y yo»: tras vocal la «y» inicial es suave;
        // sigue fuerte tras consonante y tras la «y» de «voy» o «hay».
        if pri == Fon::Jj && segs[inicio].largo && actual.starts_with('y') && ant.es_vocal() && (anterior == "y" || !anterior.ends_with('y')) {
            segs[inicio].largo = false;
        }
        // --- Final de la palabra anterior ---
        let final_s = anterior.ends_with('s') || anterior.ends_with('z') || anterior.ends_with('x');
        match ant {
            Fon::N | Fon::Ng if matches!(pri, Fon::P | Fon::B | Fon::M) => segs[inicio - 1].fon = Fon::M,
            Fon::N if matches!(pri, Fon::K | Fon::G | Fon::X) => segs[inicio - 1].fon = Fon::Ng,
            Fon::S if !pri_vocal && d.aspirar_s >= 1 => segs[inicio - 1].fon = Fon::H,
            Fon::S if es_cons_sonora(pri) && !anterior.ends_with("sh") => segs[inicio - 1].fon = Fon::Z,
            // «los amigos»: la ese aspirada ante pausa se conserva ante vocal.
            Fon::H if d.aspirar_s == 2 && final_s && pri_vocal => segs[inicio - 1].fon = Fon::S,
            _ => {}
        }
        inicio
    }

    fn sin_extranjerismos(&self) -> Option<&'static dyn Idioma> {
        (self.codigo == "es-ES").then_some(&ES_ES_LITERAL as &dyn Idioma)
    }

    fn atona(&self, palabra: &str) -> bool {
        ATONAS.contains(&palabra)
    }

    fn clase_tonal(&self, palabra: &str) -> u8 {
        clase_tonal_es(palabra)
    }

    fn conjuncion_debil(&self, palabra: &str) -> bool {
        CONJUNCIONES_DEBILES.contains(&palabra)
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        INTERROGATIVAS.contains(&palabra)
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    fn cardinal(&self, n: u64, femenino: bool) -> String {
        cardinal_es(n, if femenino { Genero::Femenino } else { Genero::Pleno })
    }

    fn ordinal(&self, n: u64, femenino: bool) -> Option<String> {
        if n == 0 || n >= 1000 {
            return None;
        }
        let mut partes: Vec<String> = Vec::new();
        let c = (n / 100) as usize;
        let d = ((n / 10) % 10) as usize;
        let u = (n % 10) as usize;
        if c > 0 {
            partes.push(ORD_CEN[c].to_string());
        }
        if d == 1 && u == 1 {
            partes.push("undécimo".to_string());
        } else if d == 1 && u == 2 {
            partes.push("duodécimo".to_string());
        } else {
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
        // En América casi nadie dice «uve doble».
        if self.d.americano && c == 'w' {
            return Some("doble uve".to_string());
        }
        letra_es(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "punto",
            ',' => "coma",
            ';' => "punto y coma",
            ':' => "dos puntos",
            '-' => "guion",
            '_' => "guion subrayado",
            '/' => {
                if self.d.diagonal {
                    "diagonal"
                } else {
                    "barra"
                }
            }
            '\\' => {
                if self.d.diagonal {
                    "diagonal invertida"
                } else {
                    "barra invertida"
                }
            }
            '|' => "barra vertical",
            '(' => "abrir paréntesis",
            ')' => "cerrar paréntesis",
            '[' => "abrir corchete",
            ']' => "cerrar corchete",
            '{' => "abrir llave",
            '}' => "cerrar llave",
            '<' => "menor que",
            '>' => "mayor que",
            '=' => "igual",
            '+' => "más",
            '*' => "asterisco",
            '#' => {
                if self.d.americano {
                    "numeral"
                } else {
                    "almohadilla"
                }
            }
            '%' => "por ciento",
            '‰' => "por mil",
            '$' => {
                if self.d.peso {
                    "peso"
                } else {
                    "dólar"
                }
            }
            '€' => "euro",
            '£' => "libra",
            '¥' => "yen",
            '¢' => "centavo",
            '&' => "y comercial",
            '@' => "arroba",
            '!' => "exclamación",
            '¡' => "abrir exclamación",
            '?' => "interrogación",
            '¿' => "abrir interrogación",
            '"' => "comillas",
            '\'' => "apóstrofo",
            '`' => "acento grave",
            '´' => "acento agudo",
            '^' => "circunflejo",
            '~' => "tilde",
            '¨' => "diéresis",
            '°' => "grados",
            'º' => "ordinal masculino",
            'ª' => "ordinal femenino",
            '×' => "por",
            '÷' => "dividido entre",
            '±' => "más menos",
            '−' => "menos",
            '½' => "un medio",
            '¼' => "un cuarto",
            '¾' => "tres cuartos",
            '²' => "al cuadrado",
            '³' => "al cubo",
            '¹' => "superíndice uno",
            '…' => "puntos suspensivos",
            '—' => "raya",
            '–' => "guion largo",
            '•' => "viñeta",
            '·' => "punto medio",
            '§' => "sección",
            '¶' => "párrafo",
            '©' => "copyright",
            '®' => "registrado",
            '™' => "marca comercial",
            'µ' => "micro",
            '«' => "abrir comillas angulares",
            '»' => "cerrar comillas angulares",
            '“' => "abrir comillas",
            '”' => "cerrar comillas",
            '‘' => "abrir comilla simple",
            '’' => "cerrar comilla simple",
            '←' => "flecha izquierda",
            '→' => "flecha derecha",
            '↑' => "flecha arriba",
            '↓' => "flecha abajo",
            '↔' => "flecha izquierda y derecha",
            '⇒' => "implica",
            '✓' | '✔' => "marca de verificación",
            '✗' | '✘' => "equis de marca",
            '≠' => "distinto de",
            '≤' => "menor o igual que",
            '≥' => "mayor o igual que",
            '≈' => "aproximadamente igual a",
            '∞' => "infinito",
            '√' => "raíz cuadrada",
            'π' => "pi",
            '¬' => "negación",
            '¦' => "barra partida",
            '†' => "cruz",
            '‡' => "cruz doble",
            '★' => "estrella negra",
            '☆' => "estrella blanca",
            '■' => "cuadrado negro",
            '□' => "cuadrado blanco",
            '●' => "círculo negro",
            '○' => "círculo blanco",
            '▲' => "triángulo negro",
            '▼' => "triángulo negro invertido",
            '♪' => "nota musical",
            _ => return None,
        })
    }

    fn genero_tras_numero(&self, palabra: &str) -> Option<bool> {
        crate::genero::espanol(palabra)
    }

    /// «Un aula», «un área», pero «dos aulas», «veintiuna aulas».
    fn cardinal_con(&self, n: u64, femenino: bool, nombre: &str, _previa: &str) -> String {
        self.cardinal_ante(n, femenino && !(n == 1 && crate::genero::a_tonica(nombre)))
    }

    /// «Dos y medio», «tres y un cuarto». Sola, «1/2» puede ser «página 1 de 2».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        let parte = match (a, b) {
            (1, 2) => "medio",
            (1, 3) => "un tercio",
            (2, 3) => "dos tercios",
            (1, 4) => "un cuarto",
            (3, 4) => "tres cuartos",
            _ => return None,
        };
        Some(format!("{} y {parte}", cardinal_es(entero?, Genero::Pleno)))
    }

    fn grafia(&self, token: &str) -> Option<&'static str> {
        Some(match token {
            "n.º" | "nº" | "n°" | "n.°" | "núm." => "número",
            "n.os" | "núms." => "números",
            "avda." | "av." => "avenida",
            "p.º" => "paseo",
            "pza." | "plza." => "plaza",
            "s/n" => "sin número",
            "c/c" => "cuenta corriente",
            "d.ª" | "dª" => "doña",
            "m.ª" | "mª" => "maría",
            "1.er" | "1er" => "primer",
            "3.er" | "3er" => "tercer",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "sr" => "señor",
            "sra" => "señora",
            "srta" => "señorita",
            "sres" => "señores",
            "dr" => "doctor",
            "dra" => "doctora",
            "dña" => "doña",
            "ud" | "vd" => "usted",
            "uds" | "vds" => "ustedes",
            "etc" => "etcétera",
            "pág" | "pag" => "página",
            "págs" | "pags" | "pp" => "páginas",
            "núm" | "num" => "número",
            "tel" | "teléf" | "tfno" => "teléfono",
            "av" | "avda" => "avenida",
            "ej" => "ejemplo",
            "aprox" => "aproximadamente",
            "máx" => "máximo",
            "mín" => "mínimo",
            "prof" => "profesor",
            "profa" => "profesora",
            "lic" => "licenciado",
            "ing" => "ingeniero",
            "art" => "artículo",
            "cap" => "capítulo",
            "vol" => "volumen",
            "depto" | "dpto" => "departamento",
            "izq" | "izqda" => "izquierda",
            "dcha" => "derecha",
            "admón" => "administración",
            "cía" => "compañía",
            "atte" => "atentamente",
            "ref" => "referencia",
            "apdo" => "apartado",
            "pza" => "plaza",
            "ctra" => "carretera",
            "gral" => "general",
            "sta" => "santa",
            "sto" => "santo",
            "fig" => "figura",
            "vs" => "versus",
            "p.ej" => "por ejemplo",
            "ee.uu" => "Estados Unidos",
            "a.m" => "a eme",
            "p.m" => "pe eme",
            "s.a" => "sociedad anónima",
            "s.l" => "sociedad limitada",
            "a.c" => "antes de Cristo",
            "d.c" => "después de Cristo",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let d = if dia == 1 && self.d.americano { "primero".to_string() } else { cardinal_es(dia as u64, Genero::Pleno) };
        let mut s = format!("{} de {}", d, MESES[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push_str(" de ");
            s.push_str(&cardinal_es(a as u64, Genero::Pleno));
        }
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        // «Las diez y treinta», «la una»: el artículo sobra si ya está escrito.
        let mut t = format!("{} {}", if h == 1 { "la" } else { "las" }, cardinal_es(h as u64, Genero::Femenino));
        if m == 1 {
            t.push_str(" y un minuto");
        } else if m > 0 {
            t.push_str(" y ");
            t.push_str(&cardinal_es(m as u64, Genero::Pleno));
        }
        if let Some(sg) = s {
            t.push_str(" y ");
            t.push_str(&cardinal_es(sg as u64, Genero::Apocope));
            t.push_str(if sg == 1 { " segundo" } else { " segundos" });
        }
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (uno, varios, fem, cent, cents) = match simbolo {
            '€' => ("euro", "euros", false, "céntimo", "céntimos"),
            '$' if self.d.peso => ("peso", "pesos", false, "centavo", "centavos"),
            '$' => ("dólar", "dólares", false, "centavo", "centavos"),
            '£' => ("libra", "libras", true, "penique", "peniques"),
            '¥' => ("yen", "yenes", false, "", ""),
            _ => return None,
        };
        let g = if fem { Genero::Femenino } else { Genero::Apocope };
        let centimos = centimos.filter(|&c| c > 0 && !cent.is_empty());
        if let (0, Some(c)) = (entero, centimos) {
            return Some(format!("{} {}", cardinal_es(c as u64, Genero::Apocope), if c == 1 { cent } else { cents }));
        }
        let mut s = cardinal_es(entero, g);
        // «un millón de euros».
        if entero >= 1_000_000 && entero % 1_000_000 == 0 {
            s.push_str(" de");
        }
        s.push(' ');
        s.push_str(if entero == 1 { uno } else { varios });
        if let Some(c) = centimos {
            s.push_str(" con ");
            s.push_str(&cardinal_es(c as u64, Genero::Apocope));
            s.push(' ');
            s.push_str(if c == 1 { cent } else { cents });
        }
        Some(s)
    }

    fn cardinal_ante(&self, n: u64, femenino: bool) -> String {
        cardinal_es(n, if femenino { Genero::Femenino } else { Genero::Apocope })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::idiomas::{buscar, lista};

    /// Transcripción AFI de una palabra con el acento marcado (ˈ principal, ˌ secundario).
    fn tr(l: &Espanol, palabra: &str) -> String {
        let mut v: Vec<Seg> = Vec::new();
        l.fonemas(palabra, &mut v);
        v.iter()
            .map(|s| {
                format!(
                    "{}{}",
                    match s.acento {
                        1 => "ˈ",
                        2 => "ˌ",
                        _ => "",
                    },
                    s.fon.afi()
                )
            })
            .collect()
    }

    /// Transcripción de una frase aplicando los enlaces entre palabras.
    fn frase(l: &Espanol, texto: &str) -> String {
        let mut v: Vec<Seg> = Vec::new();
        let mut cortes: Vec<usize> = Vec::new();
        let mut previa = String::new();
        for w in texto.split(' ') {
            let mut antes = v.len();
            l.fonemas(w, &mut v);
            if antes > 0 && v.len() > antes {
                antes = l.enlace(&previa, w, &mut v, antes);
            }
            cortes.push(antes);
            previa = w.to_string();
        }
        let mut s = String::new();
        for (i, x) in v.iter().enumerate() {
            if i > 0 && cortes.contains(&i) {
                s.push(' ');
            }
            s.push_str(x.fon.afi());
        }
        s
    }

    #[test]
    fn castellano() {
        let l = &ES_ES;
        // Distinción s/θ y dígrafos.
        assert_eq!(tr(l, "zapato"), "θapˈato");
        assert_eq!(tr(l, "cielo"), "θjˈelo");
        assert_eq!(tr(l, "acción"), "akθjˈon");
        assert_eq!(tr(l, "escena"), "esθˈena");
        assert_eq!(tr(l, "chico"), "tʃˈiko");
        assert_eq!(tr(l, "queso"), "kˈeso");
        assert_eq!(tr(l, "guerra"), "gˈera");
        assert_eq!(tr(l, "pingüino"), "piŋgwˈino");
        assert_eq!(tr(l, "lluvia"), "ʝˈuβja");
        // b, d, g: oclusivas tras pausa y nasal (d también tras l).
        assert_eq!(tr(l, "bebe"), "bˈeβe");
        assert_eq!(tr(l, "dedo"), "dˈeðo");
        assert_eq!(tr(l, "gago"), "gˈaɣo");
        assert_eq!(tr(l, "ambos"), "ˈambos");
        assert_eq!(tr(l, "andar"), "andˈaɾ");
        assert_eq!(tr(l, "caldo"), "kˈaldo");
        assert_eq!(tr(l, "tengo"), "tˈeŋgo");
        assert_eq!(tr(l, "alba"), "ˈalβa");
        assert_eq!(tr(l, "verdad"), "beɾðˈað");
        // Nasales asimiladas.
        assert_eq!(tr(l, "invierno"), "imbjˈeɾno");
        assert_eq!(tr(l, "banco"), "bˈaŋko");
        assert_eq!(tr(l, "ángel"), "ˈaŋxel");
        // Ese sonora ante consonante sonora.
        assert_eq!(tr(l, "mismo"), "mˈizmo");
        assert_eq!(tr(l, "desde"), "dˈezðe");
        assert_eq!(tr(l, "isla"), "ˈizla");
        assert_eq!(tr(l, "israel"), "izraˈel");
        assert_eq!(tr(l, "pasta"), "pˈasta");
        // Erres.
        assert_eq!(tr(l, "pero"), "pˈeɾo");
        assert_eq!(tr(l, "perro"), "pˈero");
        assert_eq!(tr(l, "rosa"), "rˈosa");
        assert_eq!(tr(l, "enredo"), "enrˈeðo");
        assert_eq!(tr(l, "alrededor"), "alreðeðˈoɾ");
        assert_eq!(tr(l, "subrayar"), "suβraʝˈaɾ");
        assert_eq!(tr(l, "sobre"), "sˈoβɾe");
        // Equis, hache y grupos cultos.
        assert_eq!(tr(l, "examen"), "eksˈamen");
        assert_eq!(tr(l, "xilófono"), "silˈofono");
        assert_eq!(tr(l, "méxico"), "mˈexiko");
        assert_eq!(tr(l, "hola"), "ˈola");
        assert_eq!(tr(l, "hielo"), "jˈelo");
        assert_eq!(tr(l, "deshielo"), "desjˈelo");
        assert_eq!(tr(l, "deshacer"), "desaθˈeɾ");
        // La «sh» suena como en inglés.
        assert_eq!(tr(l, "sushi"), "sˈuʃi");
        assert_eq!(tr(l, "share"), "ʃˈaɾe");
        // Sin extranjerismos, en España es una ese, también para el acento, y no se sonoriza.
        let literal = &ES_ES_LITERAL;
        assert_eq!(tr(literal, "sushi"), "sˈusi");
        assert_eq!(tr(literal, "share"), "sˈaɾe");
        assert_eq!(tr(literal, "english"), "ˈeŋglis");
        assert_eq!(tr(literal, "flashback"), "flasβˈak");
        assert_eq!(tr(&ES_MX, "share"), "ʃˈaɾe");
        // La ge del final de «-ng» no suena ni cuenta para el acento.
        assert_eq!(tr(l, "camping"), "kˈampin");
        assert_eq!(tr(l, "marketing"), "maɾkˈetin");
        assert_eq!(tr(l, "samurai"), "samuɾˈaj");
        // Dobles y grupos de otras lenguas.
        assert_eq!(tr(l, "rock"), "rˈok");
        assert_eq!(tr(l, "match"), "mˈatʃ");
        assert_eq!(tr(l, "pizza"), "pˈiθa");
        assert_eq!(tr(l, "hobby"), "ˈoβi");
        assert_eq!(tr(l, "hueso"), "wˈeso");
        assert_eq!(tr(l, "prohibir"), "pɾojβˈiɾ");
        assert_eq!(tr(l, "psicología"), "sikoloxˈia");
        assert_eq!(tr(l, "gnomo"), "nˈomo");
        assert_eq!(tr(l, "mnemotecnia"), "nemotˈeknja");
        assert_eq!(tr(l, "pterodáctilo"), "teɾoðˈaktilo");
        assert_eq!(tr(l, "atlas"), "ˈatlas");
        assert_eq!(tr(l, "cónyuge"), "kˈonʝuxe");
        // «y» final, diptongos, hiatos y acento.
        assert_eq!(tr(l, "rey"), "rˈej");
        assert_eq!(tr(l, "estoy"), "estˈoj");
        assert_eq!(tr(l, "muy"), "mˈuj");
        assert_eq!(tr(l, "y"), "ˈi");
        assert_eq!(tr(l, "país"), "paˈis");
        assert_eq!(tr(l, "río"), "rˈio");
        assert_eq!(tr(l, "ciudad"), "θjuðˈað");
        assert_eq!(tr(l, "cuida"), "kwˈiða");
        assert_eq!(tr(l, "buey"), "bwˈej");
        assert_eq!(tr(l, "canción"), "kanθjˈon");
        assert_eq!(tr(l, "cantan"), "kˈantan");
        assert_eq!(tr(l, "reloj"), "relˈox");
        assert_eq!(tr(l, "robots"), "roβˈots");
        assert_eq!(tr(l, "dámelo"), "dˈamelo");
        // Adverbios en -mente: dos acentos.
        assert_eq!(tr(l, "rápidamente"), "rˈapiðamˈente");
        assert_eq!(tr(l, "fácilmente"), "fˈaθilmˈente");
        assert_eq!(tr(l, "claramente"), "klˈaɾamˈente");
        assert_eq!(tr(l, "clemente"), "klemˈente");
        assert_eq!(tr(l, "complemente"), "komplemˈente");
        // Letras sueltas y siglas sin vocales.
        assert_eq!(tr(l, "s"), "ˈese");
        assert_eq!(tr(l, "pdf"), "pˈedˈeˈefe");
    }

    #[test]
    fn atonas_y_tilde_diacritica() {
        let l = &ES_ES;
        for w in ["el", "la", "de", "que", "mi", "tu", "se", "si", "mas", "como", "nuestro", "cual", "mientras"] {
            assert!(l.atona(w), "{w}");
        }
        for w in ["él", "tú", "mí", "sé", "sí", "más", "qué", "cómo", "dé", "té", "según", "casa"] {
            assert!(!l.atona(w), "{w}");
        }
        assert!(l.interrogativa("qué") && !l.interrogativa("que"));
    }

    #[test]
    fn enlaces_entre_palabras() {
        let l = &ES_ES;
        assert_eq!(frase(l, "la boca"), "la βoka");
        assert_eq!(frase(l, "un beso"), "um beso");
        assert_eq!(frase(l, "un dedo"), "un deðo");
        assert_eq!(frase(l, "el dedo"), "el deðo");
        assert_eq!(frase(l, "la gata"), "la ɣata");
        assert_eq!(frase(l, "con gusto"), "koŋ gusto");
        assert_eq!(frase(l, "en casa"), "eŋ kasa");
        assert_eq!(frase(l, "los dedos"), "loz ðeðos");
        assert_eq!(frase(l, "los amigos"), "los amiɣos");
        assert_eq!(frase(l, "las manos"), "laz manos");
        assert_eq!(frase(l, "pan y agua"), "pan i aɣwa");
        assert_eq!(frase(l, "un yate"), "un ʝate");
        // Con seseo, la zeta también se sonoriza.
        assert_eq!(frase(&ES_MX, "luz verde"), "luz βeɾðe");
    }

    #[test]
    fn andaluz_y_canario() {
        let l = &ES_AN;
        assert_eq!(tr(l, "zapato"), "sapˈato");
        assert_eq!(tr(l, "pasta"), "pˈahta");
        assert_eq!(tr(l, "mismo"), "mˈihmo");
        assert_eq!(tr(l, "casas"), "kˈasah");
        assert_eq!(tr(l, "luz"), "lˈuh");
        assert_eq!(tr(l, "caja"), "kˈaha");
        assert_eq!(tr(l, "gente"), "hˈente");
        assert_eq!(tr(l, "cansado"), "kansˈao");
        assert_eq!(tr(l, "cansados"), "kansˈaoh");
        assert_eq!(tr(l, "lado"), "lˈaðo");
        assert_eq!(tr(l, "verdad"), "beɾðˈa");
        assert_eq!(tr(l, "lluvia"), "ʝˈuβja");
        assert_eq!(tr(l, "extra"), "ˈehtɾa");
        assert_eq!(frase(l, "los amigos"), "loh amiɣoh");
        let c = &ES_IC;
        assert_eq!(tr(c, "cielo"), "sjˈelo");
        assert_eq!(tr(c, "pasta"), "pˈahta");
        assert_eq!(tr(c, "jamón"), "hamˈon");
        assert_eq!(tr(c, "cansado"), "kansˈaðo");
        // Ante vocal la ese se conserva; ante consonante y pausa se aspira.
        assert_eq!(frase(c, "los amigos"), "los amiɣoh");
        assert_eq!(frase(c, "los perros"), "loh peroh");
        assert_eq!(tr(c, "atlas"), "ˈatlah");
    }

    #[test]
    fn variantes_americanas() {
        // México: seseo, ese firme, equis de «México» y «tl» en la misma sílaba.
        let mx = &ES_MX;
        assert_eq!(tr(mx, "zapato"), "sapˈato");
        assert_eq!(tr(mx, "cielo"), "sjˈelo");
        assert_eq!(tr(mx, "escena"), "esˈena");
        assert_eq!(tr(mx, "excelente"), "ekselˈente");
        assert_eq!(tr(mx, "pasta"), "pˈasta");
        assert_eq!(tr(mx, "méxico"), "mˈexiko");
        assert_eq!(tr(mx, "oaxaca"), "oaxˈaka");
        assert_eq!(tr(mx, "texas"), "tˈexas");
        assert_eq!(tr(mx, "atlas"), "ˈatlas");
        assert_eq!(tr(mx, "caja"), "kˈaxa");
        assert_eq!(tr(&ES_US, "zapato"), tr(mx, "zapato"));
        // Río de la Plata: rehilado y aspiración solo ante consonante.
        let ar = &ES_AR;
        assert_eq!(tr(ar, "lluvia"), "ʒˈuβja");
        assert_eq!(tr(ar, "yo"), "ʒˈo");
        assert_eq!(tr(ar, "calle"), "kˈaʒe");
        assert_eq!(tr(ar, "pasta"), "pˈahta");
        assert_eq!(tr(ar, "casas"), "kˈasas");
        assert_eq!(tr(ar, "hoy"), "ˈoj");
        assert_eq!(frase(ar, "los perros"), "loh peros");
        assert_eq!(frase(ar, "los amigos"), "los amiɣos");
        // Colombia: ese firme y jota aspirada.
        let co = &ES_CO;
        assert_eq!(tr(co, "caja"), "kˈaha");
        assert_eq!(tr(co, "gente"), "hˈente");
        assert_eq!(tr(co, "pasta"), "pˈasta");
        assert_eq!(tr(co, "méxico"), "mˈehiko");
        // Caribe: aspiración, jota aspirada y ene final velar.
        let cu = &ES_CU;
        assert_eq!(tr(cu, "pan"), "pˈaŋ");
        assert_eq!(tr(cu, "camión"), "kamjˈoŋ");
        assert_eq!(tr(cu, "canto"), "kˈanto");
        assert_eq!(tr(cu, "casas"), "kˈasah");
        assert_eq!(tr(cu, "jamón"), "hamˈoŋ");
        assert_eq!(frase(cu, "un beso"), "um beso");
        // Chile: aspiración en coda y «ch» normal.
        let cl = &ES_CL;
        assert_eq!(tr(cl, "chile"), "tʃˈile");
        assert_eq!(tr(cl, "mosca"), "mˈohka");
        assert_eq!(tr(cl, "caja"), "kˈaxa");
        // Perú y Andes: ese firme y distinción de «ll».
        let pe = &ES_PE;
        assert_eq!(tr(pe, "calle"), "kˈaʎe");
        assert_eq!(tr(pe, "yo"), "ʝˈo");
        assert_eq!(tr(pe, "pasta"), "pˈasta");
        // Latinoamericano neutro.
        let n = &ES_419;
        assert_eq!(tr(n, "zapato"), "sapˈato");
        assert_eq!(tr(n, "calle"), "kˈaʝe");
        assert_eq!(tr(n, "pasta"), "pˈasta");
        assert_eq!(tr(n, "caja"), "kˈaxa");
    }

    #[test]
    fn numeros_fechas_y_monedas_por_variante() {
        assert_eq!(ES_ES.palabras().decimal, ',');
        assert_eq!(ES_ES.palabras().miles, '.');
        assert_eq!(ES_AN.palabras().decimal, ',');
        for l in [&ES_MX, &ES_US, &ES_CU, &ES_PE, &ES_419] {
            assert_eq!(l.palabras().decimal, '.', "{}", l.codigo());
            assert_eq!(l.palabras().miles, ',', "{}", l.codigo());
            assert_eq!(l.palabras().decimal_dicho, "punto");
        }
        for l in [&ES_AR, &ES_CO, &ES_CL] {
            assert_eq!(l.palabras().decimal, ',', "{}", l.codigo());
            assert_eq!(l.palabras().decimal_dicho, "coma");
        }
        assert_eq!(ES_MX.palabras().barra, "diagonal");
        assert_eq!(ES_AR.palabras().barra, "barra");
        assert_eq!(ES_ES.moneda('$', 5, None).as_deref(), Some("cinco dólares"));
        assert_eq!(ES_US.moneda('$', 5, None).as_deref(), Some("cinco dólares"));
        assert_eq!(ES_419.moneda('$', 1, None).as_deref(), Some("un dólar"));
        for l in [&ES_MX, &ES_AR, &ES_CO, &ES_CU, &ES_CL] {
            assert_eq!(l.moneda('$', 5, Some(50)).as_deref(), Some("cinco pesos con cincuenta centavos"), "{}", l.codigo());
            assert_eq!(l.moneda('$', 1, None).as_deref(), Some("un peso"));
            assert_eq!(l.moneda('€', 2, None).as_deref(), Some("dos euros"));
        }
        assert_eq!(ES_ES.fecha(1, 5, Some(2026)).as_deref(), Some("uno de mayo de dos mil veintiséis"));
        assert_eq!(ES_AR.fecha(1, 5, Some(2026)).as_deref(), Some("primero de mayo de dos mil veintiséis"));
        assert_eq!(ES_ES.simbolo('#'), Some("almohadilla"));
        assert_eq!(ES_CL.simbolo('#'), Some("numeral"));
        assert_eq!(ES_ES.cardinal(1_000_021, false), "un millón veintiuno");
        assert_eq!(ES_ES.cardinal_ante(21, false), "veintiún");
        assert_eq!(ES_ES.ordinal(12, true).as_deref(), Some("duodécima"));
    }

    #[test]
    fn emojis_por_variante() {
        assert!(ES_ES.emojis().buscar("😀").is_some());
        for l in [&ES_MX, &ES_US, &ES_AR, &ES_CO, &ES_CU, &ES_CL, &ES_PE, &ES_419, &ES_AN, &ES_IC] {
            assert!(l.emojis().buscar("😀").is_some(), "{}", l.codigo());
            assert!(l.emojis().buscar("👍").is_some(), "{}", l.codigo());
        }
        // Las tablas regionales se apoyan en la general y añaden sus diferencias.
        assert!(ES_MX.emojis().len() > ES_419.emojis().len());
        assert!(ES_419.emojis().len() > ES_ES.emojis().len());
    }

    #[test]
    fn buscar_variantes() {
        let cod = |c: &str| buscar(c).map(|l| l.codigo()).unwrap_or("-");
        for c in [
            "es-ES", "es-ES-andaluz", "es-IC", "es-MX", "es-US", "es-AR", "es-CO", "es-CU", "es-CL", "es-PE", "es-419",
        ] {
            assert_eq!(cod(c), c);
            assert!(lista().iter().any(|l| l.codigo() == c), "{c} no está en la lista");
        }
        assert_eq!(cod("es"), "es-ES");
        assert_eq!(cod("es_mx"), "es-MX");
        assert_eq!(cod("ES-es-ANDALUZ"), "es-ES-andaluz");
        assert_eq!(cod("es-ES-canarias"), "es-IC");
        assert_eq!(cod("es-ES-otra"), "es-ES");
        assert_eq!(cod("es-Latn-AR"), "es-AR");
        // Tabla país → variante más cercana.
        for (pais, variante) in [
            ("GT", "es-MX"),
            ("SV", "es-MX"),
            ("HN", "es-MX"),
            ("NI", "es-MX"),
            ("CR", "es-MX"),
            ("UY", "es-AR"),
            ("PY", "es-AR"),
            ("VE", "es-CU"),
            ("PA", "es-CU"),
            ("DO", "es-CU"),
            ("PR", "es-CU"),
            ("BO", "es-PE"),
            ("EC", "es-PE"),
            ("GQ", "es-ES"),
            ("EA", "es-ES"),
        ] {
            assert_eq!(cod(&format!("es-{pais}")), variante, "{pais}");
        }
        // Cualquier otro código de región cae en el latinoamericano neutro.
        for c in ["es-XX", "es-ZZ", "es-005", "es-QQ-x-raro", "es-"] {
            assert!(buscar(c).is_some(), "{c}");
        }
        assert_eq!(cod("es-XX"), "es-419");
        assert_eq!(cod("es-"), "es-ES");
    }

    #[test]
    fn nunca_falla() {
        let raras = [
            "", "a", "y", "h", "x", "ñ", "ü", "'", "-", "--", "l'", "'s", "d'", "hh", "hhh", "rr", "ll", "qu", "gü",
            "ADIÓS", "MAYÚSCULAS", "o'donnell", "bien-estar", "-mente", "mente", "amente", "aaaaaaaaaaaaaaaamente",
            "привет", "日本語", "ελληνικά", "שלום", "مرحبا", "𝒜𝓁𝓅𝒽𝒶", "ǆ", "ß", "æœ", "à̧̈", "e\u{301}", "\u{200d}",
            "sssss", "xxxx", "yyyy", "wwww", "hie", "hi", "ado", "ados", "d", "s", "ns", "ts", "zz", "tl", "nyn",
            "qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        ];
        for l in [&ES_ES, &ES_AN, &ES_IC, &ES_MX, &ES_US, &ES_AR, &ES_CO, &ES_CU, &ES_CL, &ES_PE, &ES_419] {
            let mut previa = String::new();
            let mut v: Vec<Seg> = Vec::new();
            for w in raras {
                let antes = v.len();
                l.fonemas(w, &mut v);
                if antes > 0 && v.len() > antes {
                    let k = l.enlace(&previa, w, &mut v, antes);
                    assert!(k <= v.len());
                }
                previa = w.to_string();
                let _ = l.atona(w);
                let _ = l.interrogativa(w);
                let _ = l.abreviatura(w);
                for c in w.chars() {
                    let _ = l.letra(c);
                    let _ = l.simbolo(c);
                }
            }
            for n in [0u64, 1, 21, 100, 101, 999, 1000, 1_000_000, 999_999_999_999, u64::MAX] {
                assert!(!l.cardinal(n, false).is_empty());
                assert!(!l.cardinal_ante(n, true).is_empty());
                let _ = l.ordinal(n, false);
                let _ = l.moneda('$', n, Some(99));
            }
            assert!(l.fecha(0, 1, None).is_none() && l.fecha(31, 13, Some(2026)).is_none());
            let _ = l.hora(99, 99, Some(99));
        }
    }
}
