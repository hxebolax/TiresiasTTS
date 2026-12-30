//! Euskera (batua, la lengua estándar).
//!
//! La ortografía vasca es muy regular: cada letra o dígrafo tiene un solo
//! sonido (tx, tz, ts, x, z, tt, dd), la hache es muda en la pronunciación
//! estándar peninsular y las vocales son las cinco del español. Los únicos
//! diptongos son los decrecientes (ai, ei, oi, ui, au, eu). Tras «i», la
//! ele y la ene ante vocal se palatalizan («mutila», «baina»).
//!
//! La «z» y la «tz» se dicen con la lengua plana y más adelante que la «s» y la
//! «ts»: «zu» no suena como «su». Medido en hablantes de `voces_libres`
//! (`pruebas/referencia/nativas.py`), el ruido de la «z» es unos 800 Hz más agudo que
//! el de la «s», y el de «tz», unos 2000 más que el de «ts».
//!
//! La negación «ez» ensordece la consonante del verbo («ez da» = «ezta») y se
//! funde con su «z» («ez zara» = «etzara»), como pide la norma 87 de
//! Euskaltzaindia sobre la pronunciación cuidada.
//!
//! El acento no se escribe y varía mucho entre dialectos. Aquí se usa la
//! regla más extendida para la lengua estándar, sencilla y estable: acento
//! en la segunda sílaba contando desde el principio, con un acento
//! secundario en la última en las palabras de cuatro sílabas o más; las
//! palabras de dos sílabas se acentúan en la primera.
//!
//! Los números siguen el sistema vigesimal (hogei, berrogei, hirurogei,
//! laurogei) y unen el último componente con «eta».

use super::{Idioma, Palabras, TablaEmojis};
use crate::acustica::Rasgos;
use crate::fonemas::{datos, DatosFon, Fon, Seg};
use crate::plantillas::Juego;
use crate::tonos::Clases;

/// «z»: ocupa el sitio de la «θ», que el euskera no tiene.
const LAMINAL: Fon = Fon::Th;
/// «tz»: ocupa el de la «dz».
const AFRICADA_LAMINAL: Fon = Fon::Dz;

/// Los sonidos propios del euskera, sobre la tabla común.
fn ajuste(f: Fon, d: &mut DatosFon) {
    match f {
        LAMINAL => *d = DatosFon { g: [0.0, 0.0, 0.0, 30.0, 52.0], ..datos(Fon::S) },
        AFRICADA_LAMINAL => *d = DatosFon { g: [0.0, 0.0, 0.0, 30.0, 52.0], ..datos(Fon::Ts) },
        _ => {}
    }
}

pub struct Euskera {
    codigo: &'static str,
    nombre: [&'static str; 2],
}

/// Plantillas acústicas, compuestas con sonidos de otras lenguas (véase `plantillas`
/// y `pruebas/referencia/donar_plantillas.py`).
static PLANTILLAS: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_eu_ES.bin"));

/// Qué papel hace cada palabra en la frase, para la melodía (véase `tonos`).
static CLASES: Clases = Clases::segun(include_str!("../../datos/acentos_eu_ES.txt"), &super::es::CLASES_ES);

pub static EU_ES: Euskera = Euskera { codigo: "eu-ES", nombre: ["Euskera", "Basque"] };

static PALABRAS: Palabras = Palabras {
    menos: "minus",
    decimal_dicho: "koma",
    decimal: ',',
    miles: '.',
    punto: "puntu",
    barra: "barra",
    dos_puntos: "bi puntu",
    guion: "marratxo",
    por_ciento: "ehuneko",
    mayuscula: "larria",
    espacio: "zuriune",
    tabulador: "tabuladore",
    nueva_linea: "lerro berria",
    simbolo: "ikur",
    veces: "aldiz",
    muestra: "Kaixo, Tiresias naiz, pantaila-irakurgailuentzat pentsatutako ahotsa. Ondo entzuten didazu?",
};

fn es_vocal_letra(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü' | 'à' | 'è' | 'ì' | 'ò' | 'ù' | 'â' | 'ê' | 'î'
            | 'ô' | 'û' | 'ä' | 'ë' | 'ï' | 'ö' | 'ã' | 'õ'
    )
}

/// Letra base de una vocal con diacrítico (o `None` si no es vocal).
fn vocal_base(c: char) -> Option<char> {
    Some(match c {
        'a' | 'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
        'e' | 'é' | 'è' | 'ê' | 'ë' => 'e',
        'i' | 'í' | 'ì' | 'î' | 'ï' => 'i',
        'o' | 'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
        'u' | 'ú' | 'ù' | 'û' | 'ü' => 'u',
        _ => return None,
    })
}

fn es_e_i(c: Option<char>) -> bool {
    matches!(c.and_then(vocal_base), Some('e' | 'i'))
}

/// Préstamos en los que «il» e «in» ante vocal no se palatalizan.
const SIN_PALATAL: &[&str] = &[
    "kilo", "minutu", "linea", "lineal", "final", "origin", "opinio", "termin", "dinami", "minimo", "klinik", "medikina",
    "feminis", "minera", "film", "ilusio", "mila", "milioi", "bilioi", "trilioi", "telefono", "bizikleta", "ziklo",
    "silaba", "animalia", "inaugura", "linux", "online", "lino", "txina", "txile", "ginea", "filipin", "palestin",
    "pirinio", "alumini", "chauvini", "trinitate", "ukrain", "ainara", "kafein", "adenin", "domina", "mandarin",
    "asimila", "ekilore", "lilian", "berilio", "familia",
];
/// Raíces y sufijos sin palatal en cualquier sitio de la palabra:
/// «administratu», «argazkilari», «abilidade».
const SIN_PALATAL_DENTRO: &[&str] = &["ministra", "ilari", "abili", "abilez", "militar", "filosof", "dinamik", "zilin"];

/// Raíces cultas en que la equis suena [ks] y no [ʃ].
const EQUIS_KS: &[&str] = &[
    "sexual", "sexis", "exist", "exam", "exot", "exil", "oxi", "luxenb", "taxi", "texas", "maxim", "boxe", "lexik",
    "klaxon", "saxo", "konplex", "konex", "reflex", "flexib", "ortodox", "paradox", "galaxi", "toxik", "axiom", "mixt",
    "text", "linux", "unix", "firefox", "xerox", "hexa", "proxim", "sintax", "prefix", "sufix", "anexio", "fax",
];

/// Unidad intermedia: fonema y si es núcleo de sílaba.
#[derive(Clone, Copy)]
struct Uni {
    fon: Fon,
    nucleo: bool,
}

fn empieza(w: &[char], prefijo: &str) -> bool {
    let n = prefijo.chars().count();
    w.len() >= n && w[..n].iter().copied().eq(prefijo.chars())
}

/// Convierte las letras de una palabra en unidades.
fn unidades(w: &[char]) -> Vec<Uni> {
    let n = w.len();
    let mut u: Vec<Uni> = Vec::with_capacity(n + 2);
    let cons = |f: Fon| Uni { fon: f, nucleo: false };
    let voc = |f: Fon| Uni { fon: f, nucleo: true };
    let contiene = |p: &str| (0..w.len()).any(|k| empieza(&w[k..], p));
    let palataliza = !SIN_PALATAL.iter().any(|p| empieza(w, p)) && !SIN_PALATAL_DENTRO.iter().any(|p| contiene(p));
    let culta = w.contains(&'x') && EQUIS_KS.iter().any(|p| contiene(p));
    let es_voc = |c: Option<char>| c.map(es_vocal_letra).unwrap_or(false);
    let mut i = 0;
    while i < n {
        let c = w[i];
        let sig = w.get(i + 1).copied();
        let sig2 = w.get(i + 2).copied();
        let prev = if i > 0 { Some(w[i - 1]) } else { None };
        let prev_base = prev.and_then(vocal_base);
        if let Some(b) = vocal_base(c) {
            match b {
                'a' => u.push(voc(Fon::A)),
                'e' => u.push(voc(Fon::E)),
                'o' => u.push(voc(Fon::O)),
                'i' => {
                    let tras_vocal = matches!(prev_base, Some('a' | 'e' | 'o' | 'u'));
                    // «baina», «maila»: la «i» se funde con la palatal.
                    let fundida = tras_vocal
                        && palataliza
                        && matches!(sig, Some('l' | 'n'))
                        && es_voc(sig2)
                        && !(sig == Some('l') && sig2 == Some('l'));
                    if fundida {
                        // Nada: la palatal siguiente lleva el timbre.
                    } else if tras_vocal && c == 'i' {
                        // Diptongo decreciente o «i» entre vocales: «aita», «gaia».
                        u.push(cons(Fon::J));
                    } else {
                        u.push(voc(Fon::I));
                    }
                }
                _ => {
                    if matches!(prev_base, Some('a' | 'e')) && c == 'u' {
                        // «gau», «euskara», «gaua».
                        u.push(cons(Fon::W));
                    } else if matches!(prev, Some('q')) && es_e_i(sig) {
                        // «que» de préstamos: u muda.
                    } else {
                        u.push(voc(Fon::U));
                    }
                }
            }
            i += 1;
            continue;
        }
        match c {
            'h' => {}
            'b' | 'v' => {
                if sig != Some(c) {
                    u.push(cons(Fon::B));
                }
            }
            'c' => {
                if sig == Some('h') {
                    u.push(cons(Fon::Ch));
                    i += 1;
                } else if es_e_i(sig) {
                    u.push(cons(LAMINAL));
                } else if sig != Some('c') && sig != Some('k') {
                    u.push(cons(Fon::K));
                }
            }
            'ç' => u.push(cons(LAMINAL)),
            'd' => {
                if sig == Some('d') {
                    // «onddo»: oclusiva palatal sonora.
                    u.push(cons(Fon::D));
                    if !es_e_i(sig2) || matches!(sig2.and_then(vocal_base), Some('e')) {
                        u.push(cons(Fon::J));
                    }
                    i += 1;
                } else {
                    u.push(cons(Fon::D));
                }
            }
            'f' => {
                if sig != Some('f') {
                    u.push(cons(Fon::F));
                }
            }
            'g' => {
                if sig != Some('g') {
                    u.push(cons(Fon::G));
                }
            }
            'j' => u.push(cons(Fon::Jj)),
            'k' | 'q' => {
                if sig != Some('k') {
                    u.push(cons(Fon::K));
                }
            }
            'l' => {
                if sig == Some('l') {
                    u.push(cons(Fon::Ly));
                    i += 1;
                } else if palataliza && prev_base == Some('i') && es_voc(sig) {
                    // «mutila», «botila».
                    u.push(cons(Fon::Ly));
                } else {
                    u.push(cons(Fon::L));
                }
            }
            'm' => {
                if sig != Some('m') {
                    u.push(cons(Fon::M));
                }
            }
            'n' => {
                if sig == Some('n') {
                    // Doble: una sola.
                } else if palataliza && prev_base == Some('i') && es_voc(sig) {
                    // «baina», «egina».
                    u.push(cons(Fon::Ny));
                } else {
                    let f = match sig {
                        Some('b' | 'v' | 'p' | 'm') => Fon::M,
                        Some('g' | 'k' | 'q') => Fon::Ng,
                        Some('c') if !es_e_i(sig2) && sig2 != Some('h') => Fon::Ng,
                        _ => Fon::N,
                    };
                    u.push(cons(f));
                }
            }
            'ñ' => u.push(cons(Fon::Ny)),
            'p' => {
                if sig == Some('h') {
                    u.push(cons(Fon::F));
                    i += 1;
                } else if sig != Some('p') {
                    u.push(cons(Fon::P));
                }
            }
            'r' => {
                if sig == Some('r') {
                    u.push(cons(Fon::Rr));
                    i += 1;
                } else if i == 0 || i + 1 == n || matches!(prev, Some('n' | 'l' | 's' | 'z')) {
                    // Inicial, final («ur», «eder») o tras n, l, s: vibrante múltiple.
                    u.push(cons(Fon::Rr));
                } else {
                    u.push(cons(Fon::R));
                }
            }
            's' => {
                if sig == Some('h') && es_voc(sig2) {
                    u.push(cons(Fon::Sh));
                    i += 1;
                } else if sig != Some('s') {
                    u.push(cons(Fon::S));
                }
            }
            't' => match sig {
                Some('x') => {
                    u.push(cons(Fon::Ch));
                    i += 1;
                }
                Some('z') => {
                    u.push(cons(AFRICADA_LAMINAL));
                    i += 1;
                }
                Some('s') => {
                    u.push(cons(Fon::Ts));
                    i += 1;
                }
                Some('t') => {
                    // «ttipi», «pottoka»: oclusiva palatal sorda.
                    u.push(cons(Fon::T));
                    if !matches!(sig2.and_then(vocal_base), Some('i')) && es_voc(sig2) {
                        u.push(cons(Fon::J));
                    }
                    i += 1;
                }
                _ => u.push(cons(Fon::T)),
            },
            'w' => {
                if es_voc(sig) {
                    u.push(cons(Fon::W));
                } else {
                    u.push(voc(Fon::U));
                }
            }
            'x' if culta && i > 0 => {
                u.push(cons(Fon::K));
                u.push(cons(Fon::S));
            }
            'x' => u.push(cons(Fon::Sh)),
            'y' => {
                if es_voc(sig) {
                    u.push(cons(Fon::Jj));
                } else if prev_base.is_some() {
                    u.push(cons(Fon::J));
                } else {
                    u.push(voc(Fon::I));
                }
            }
            'z' => {
                if sig == Some('z') {
                    // «pizza».
                    u.push(cons(AFRICADA_LAMINAL));
                    i += 1;
                } else {
                    u.push(cons(LAMINAL));
                }
            }
            'ß' => u.push(cons(Fon::S)),
            _ => {}
        }
        i += 1;
    }
    // «b, d, g» son oclusivas al principio y tras nasal (la «d» también
    // tras ele); en el resto de posiciones, aproximantes.
    for k in 1..u.len() {
        let ant = u[k - 1].fon;
        let tras_nasal = matches!(ant, Fon::M | Fon::N | Fon::Ng | Fon::Ny);
        u[k].fon = match u[k].fon {
            Fon::B if !tras_nasal => Fon::Bv,
            Fon::D if !tras_nasal && !matches!(ant, Fon::L | Fon::Ly) => Fon::Dh,
            Fon::G if !tras_nasal => Fon::Gh,
            otro => otro,
        };
    }
    u
}

/// Pone el acento y añade los segmentos a la salida.
fn acentuar(u: &[Uni], out: &mut Vec<Seg>) {
    let nucleos: Vec<usize> = (0..u.len()).filter(|&i| u[i].nucleo).collect();
    let (principal, secundario) = match nucleos.len() {
        0 => (None, None),
        1 | 2 => (Some(nucleos[0]), None),
        3 => (Some(nucleos[1]), None),
        k => (Some(nucleos[1]), Some(nucleos[k - 1])),
    };
    for (i, x) in u.iter().enumerate() {
        let mut s = Seg::nuevo(x.fon);
        if Some(i) == principal {
            s.acento = 1;
        } else if Some(i) == secundario {
            s.acento = 2;
        }
        out.push(s);
    }
}

const ATONAS: &[&str] = &[
    "eta", "edo", "ala", "baina", "ez", "bat", "ere", "ba", "al", "da", "du", "dut", "duzu", "dugu", "dute", "dira",
    "naiz", "zara", "gara", "zen", "zuen", "ziren", "den", "dela", "omen", "ote", "bait",
    // Los demás auxiliares, que se apoyan en el verbo: «jan ditu», «eman dio».
    "ditu", "ditut", "dituzu", "ditugu", "dituzte", "nuen", "zenuen", "genuen", "zuten", "zituen", "nituen", "zituzten",
    "nintzen", "zinen", "ginen", "dit", "dizu", "dio", "digu", "die", "diot", "diogu", "diote", "zion", "zait", "zaizu", "zaio",
    "zaigu", "zaie", "zitzaion", "duen", "dituen", "duela", "dituela", "direla", "diren", "dezake", "daiteke", "dezakezu",
    "dezakegu", "dezakete", "daitezke", "luke", "nuke", "lukete", "litzateke",
    // Sufijos que el normalizador separa de una cifra: «2026ko», «13an», «5ean».
    "ko", "eko", "an", "ean", "etan", "ra", "tik", "ek", "ak",
];

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "bada", "baina", "edo", "eta",
];

const INTERROGATIVAS: &[&str] = &[
    "zer", "zerk", "nor", "nork", "nori", "noren", "norekin", "non", "nondik", "nora", "noiz", "nola", "nolako", "zein",
    "zeinek", "zenbat", "zergatik", "zertarako", "zertan",
];

const UNITATEAK: [&str; 20] = [
    "zero", "bat", "bi", "hiru", "lau", "bost", "sei", "zazpi", "zortzi", "bederatzi", "hamar", "hamaika", "hamabi",
    "hamahiru", "hamalau", "hamabost", "hamasei", "hamazazpi", "hemezortzi", "hemeretzi",
];
const HOGEIKOAK: [&str; 5] = ["", "hogei", "berrogei", "hirurogei", "laurogei"];
const EHUNEKOAK: [&str; 10] = [
    "", "ehun", "berrehun", "hirurehun", "laurehun", "bostehun", "seiehun", "zazpiehun", "zortziehun", "bederatziehun",
];

/// 1..=99 en letras (sistema vigesimal).
fn hasta_99(n: u64) -> String {
    let n = n as usize;
    if n < 20 {
        return UNITATEAK[n].to_string();
    }
    let base = HOGEIKOAK[n / 20];
    let r = n % 20;
    if r == 0 {
        base.to_string()
    } else {
        format!("{base}ta {}", UNITATEAK[r])
    }
}

/// Une los componentes de un número: «eta» va delante del último.
fn unir(c: &[String]) -> String {
    match c.len() {
        0 => String::new(),
        1 => c[0].clone(),
        k => format!("{} eta {}", c[..k - 1].join(" "), c[k - 1]),
    }
}

/// Componentes de un número menor que un millón: millares, centenas y resto.
fn componentes(n: u64, c: &mut Vec<String>) {
    let miles = n / 1000;
    let cen = (n / 100) % 10;
    let resto = n % 100;
    if miles == 1 {
        c.push("mila".to_string());
    } else if miles > 1 {
        let mut m = Vec::new();
        componentes(miles, &mut m);
        c.push(format!("{} mila", unir(&m)));
    }
    if cen > 0 {
        c.push(EHUNEKOAK[cen as usize].to_string());
    }
    if resto > 0 {
        c.push(hasta_99(resto));
    }
}

fn cardinal_eu(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    const MILIOI: u64 = 1_000_000;
    let mut c: Vec<String> = Vec::new();
    let mut resto = n;
    for (valor, nombre) in [(MILIOI * MILIOI * MILIOI, "trilioi"), (MILIOI * MILIOI, "bilioi"), (MILIOI, "milioi")] {
        let k = resto / valor;
        resto %= valor;
        if k == 0 {
            continue;
        }
        if k == 1 {
            // «milioi bat».
            c.push(format!("{nombre} bat"));
        } else {
            let mut m = Vec::new();
            componentes(k, &mut m);
            c.push(format!("{} {nombre}", unir(&m)));
        }
    }
    componentes(resto, &mut c);
    unir(&c)
}

/// Ordinal: cardinal más «-garren» («bigarren», «bosgarren»); 1 → «lehen».
fn ordinal_eu(n: u64) -> Option<String> {
    if n == 0 {
        return None;
    }
    if n == 1 {
        return Some("lehen".to_string());
    }
    let mut s = cardinal_eu(n);
    // «bost» pierde la «t»: «bosgarren», «hamabosgarren».
    if s.ends_with("bost") {
        s.pop();
    }
    s.push_str("garren");
    Some(s)
}

/// Añade el artículo singular «-a» a un número: «hirua», «hamarra», «hamaika».
fn con_articulo(mut s: String) -> String {
    if s.ends_with('a') {
        return s;
    }
    if s.ends_with('r') {
        s.push('r');
    }
    s.push('a');
    s
}

/// Añade el sufijo «-ko» a un año: «seiko», «bateko», «hamarreko».
fn con_ko(mut s: String) -> String {
    match s.chars().last() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => s.push_str("ko"),
        Some('r') => s.push_str("reko"),
        _ => s.push_str("eko"),
    }
    s
}

/// Hora en punto con artículo plural: «ordu bata», «ordu biak», «hirurak», «hamarrak».
fn hora_en_punto(h: u32) -> String {
    match h {
        1 => "ordu bata".to_string(),
        2 => "ordu biak".to_string(),
        3 => "hirurak".to_string(),
        4 => "laurak".to_string(),
        _ => {
            let mut s = con_articulo(cardinal_eu(h as u64));
            s.push('k');
            s
        }
    }
}

const HILABETEAK: [&str; 12] = [
    "urtarril", "otsail", "martxo", "apiril", "maiatz", "ekain", "uztail", "abuztu", "irail", "urri", "azaro", "abendu",
];

fn letra_eu(c: char) -> Option<String> {
    let simple = match c {
        'a' => "a",
        'b' => "be",
        'c' => "ze",
        'd' => "de",
        'e' => "e",
        'f' => "efe",
        'g' => "ge",
        'h' => "hatxe",
        'i' => "i",
        'j' => "jota",
        'k' => "ka",
        'l' => "ele",
        'm' => "eme",
        'n' => "ene",
        'ñ' => "eñe",
        'o' => "o",
        'p' => "pe",
        'q' => "ku",
        'r' => "erre",
        's' => "ese",
        't' => "te",
        'u' => "u",
        'v' => "uve",
        'w' => "uve bikoitz",
        'x' => "ixa",
        'y' => "i greko",
        'z' => "zeta",
        'ç' => "ze hautsi",
        'ß' => "eszet",
        'æ' => "a e",
        'œ' => "o e",
        'ø' => "o marraduna",
        'å' => "a eraztunduna",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = letra_eu(base)?;
    let m = match marca {
        1 => "azentuduna",
        2 => "azentu kamutsarekin",
        3 => "zirkunflexuarekin",
        4 => "dieresiarekin",
        5 => "tiletarekin",
        8 => "txapelarekin",
        _ => crate::tipografia::nombre_marca("eu", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

impl Euskera {
    /// Dice una palabra por los nombres de sus letras.
    fn deletrear(&self, w: &[char], out: &mut Vec<Seg>) {
        for &c in w {
            if let Some(nombre) = letra_eu(c) {
                for parte in nombre.split(' ') {
                    let antes = out.len();
                    let p: Vec<char> = parte.chars().collect();
                    acentuar(&unidades(&p), out);
                    if antes > 0 {
                        if let Some(s) = out.get_mut(antes) {
                            s.ini_palabra = true;
                        }
                    }
                }
            }
        }
    }

    /// Palabra sin guiones ni apóstrofos.
    fn base(&self, w: &[char], out: &mut Vec<Seg>) {
        if w.is_empty() {
            return;
        }
        let u = unidades(w);
        if !u.iter().any(|x| x.nucleo) {
            // Consonante suelta o sigla en minúsculas («pdf»): se deletrea.
            self.deletrear(w, out);
            return;
        }
        acentuar(&u, out);
    }
}

impl Idioma for Euskera {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    fn rasgos(&self) -> Rasgos {
        Rasgos { ajuste: Some(ajuste), tonos: Some(&super::es::TONOS_ES), adelanto: 0.4, valle: 60.0, plantillas: Some(&PLANTILLAS), colas: crate::colas::de("es-ES"), soplo_final: 50.0, soplo_suave: true, explosion_minima: 5.0, signos: &[("θ", "s̻"), ("dz", "ts̻")], ..Rasgos::default() }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        super::emojis_eu()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        let w: Vec<char> =
            palabra.chars().flat_map(|c| c.to_lowercase()).filter(|&c| c.is_alphabetic() || c == '-').collect();
        let inicio = out.len();
        // Guiones interiores: cada parte es una palabra («pantaila-irakurgailu»).
        for parte in w.split(|&c| c == '-').filter(|p| !p.is_empty()) {
            let antes = out.len();
            self.base(parte, out);
            if antes > inicio {
                if let Some(s) = out.get_mut(antes) {
                    s.ini_palabra = true;
                }
            }
        }
    }

    /// Entre palabras del mismo grupo: «b, d, g» aproximantes salvo tras
    /// nasal (y «d» tras ele) y nasal asimilada a la consonante siguiente.
    fn enlace(&self, anterior: &str, _actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        if inicio == 0 || inicio >= segs.len() {
            return inicio;
        }
        let ant = segs[inicio - 1].fon;
        let pri = segs[inicio].fon;
        if ant.es_silencio() || pri.es_silencio() {
            return inicio;
        }
        // La negación se pega al verbo: «ez da» [esta], «ez gara» [eskara], «ez bada»
        // [espada], «ez zara» [etsara] (Euskaltzaindia, norma 87, reglas X y XI).
        if anterior == "ez" && ant == LAMINAL {
            segs[inicio].fon = match pri {
                Fon::B | Fon::Bv => Fon::P,
                Fon::D | Fon::Dh => Fon::T,
                Fon::G | Fon::Gh => Fon::K,
                LAMINAL => {
                    segs[inicio].fon = AFRICADA_LAMINAL;
                    segs.remove(inicio - 1);
                    return inicio - 1;
                }
                otro => otro,
            };
            return inicio;
        }
        let tras_nasal = matches!(ant, Fon::M | Fon::N | Fon::Ng | Fon::Ny);
        match pri {
            Fon::B if !tras_nasal => segs[inicio].fon = Fon::Bv,
            Fon::D if !tras_nasal && ant != Fon::L => segs[inicio].fon = Fon::Dh,
            Fon::G if !tras_nasal => segs[inicio].fon = Fon::Gh,
            _ => {}
        }
        if ant == Fon::N {
            if matches!(pri, Fon::P | Fon::B | Fon::M) {
                segs[inicio - 1].fon = Fon::M;
            } else if matches!(pri, Fon::K | Fon::G) {
                segs[inicio - 1].fon = Fon::Ng;
            }
        }
        inicio
    }

    fn clases(&self) -> Option<&'static Clases> {
        Some(&CLASES)
    }

    fn clase_tonal(&self, palabra: &str) -> u8 {
        CLASES.equivale(palabra).map_or(0, super::es::clase_tonal_es)
    }

    fn atona(&self, palabra: &str) -> bool {
        ATONAS.contains(&palabra)
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        INTERROGATIVAS.contains(&palabra)
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    /// «Bi eta erdi», «hiru eta hiru laurden».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        let parte = match (a, b) {
            (1, 2) => "erdi",
            (1, 3) => "heren bat",
            (2, 3) => "bi heren",
            (1, 4) => "laurden bat",
            (3, 4) => "hiru laurden",
            _ => return None,
        };
        Some(format!("{} eta {parte}", cardinal_eu(entero?)))
    }

    fn cardinal(&self, n: u64, _femenino: bool) -> String {
        cardinal_eu(n)
    }

    fn ordinal(&self, n: u64, _femenino: bool) -> Option<String> {
        ordinal_eu(n)
    }

    fn sufijo_ordinal(&self, resto: &[char]) -> Option<(usize, bool)> {
        match resto {
            ['º', ..] | ['ª', ..] => Some((1, false)),
            ['.', 'º', ..] | ['.', 'ª', ..] => Some((2, false)),
            // «3garren», «3.garren».
            ['g', 'a', 'r', 'r', 'e', 'n', ..] => Some((6, false)),
            ['.', 'g', 'a', 'r', 'r', 'e', 'n', ..] => Some((7, false)),
            _ => None,
        }
    }

    fn letra(&self, c: char) -> Option<String> {
        letra_eu(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "puntu",
            ',' => "koma",
            ';' => "puntu eta koma",
            ':' => "bi puntu",
            '-' => "marratxo",
            '_' => "azpimarra",
            '/' => "barra",
            '\\' => "alderantzizko barra",
            '|' => "barra bertikal",
            '(' => "parentesia ireki",
            ')' => "parentesia itxi",
            '[' => "kortxetea ireki",
            ']' => "kortxetea itxi",
            '{' => "giltza ireki",
            '}' => "giltza itxi",
            '<' => "txikiago",
            '>' => "handiago",
            '=' => "berdin",
            '+' => "gehi",
            '*' => "izartxo",
            '#' => "traola",
            '%' => "ehuneko",
            '‰' => "milako",
            '$' => "dolar",
            '€' => "euro",
            '£' => "libera",
            '¥' => "yen",
            '¢' => "zentimo",
            '&' => "eta",
            '@' => "a bildua",
            '!' => "harridura",
            '¡' => "harridura ireki",
            '?' => "galdera",
            '¿' => "galdera ireki",
            '"' => "komatxoak",
            '\'' => "apostrofo",
            '`' => "azentu kamuts",
            '´' => "azentu zorrotz",
            '^' => "zirkunflexu",
            '~' => "tileta",
            '¨' => "dieresi",
            '°' => "gradu",
            'º' => "ordinal maskulino",
            'ª' => "ordinal femenino",
            '×' => "bider",
            '÷' => "zati",
            '±' => "gehi ken",
            '−' => "minus",
            '½' => "erdi bat",
            '¼' => "laurden bat",
            '¾' => "hiru laurden",
            '²' => "ber bi",
            '³' => "ber hiru",
            '¹' => "goi-indize bat",
            '…' => "eten puntuak",
            '—' => "marra luze",
            '–' => "marra",
            '•' => "bolatxo",
            '·' => "erdiko puntu",
            '§' => "atal",
            '¶' => "paragrafo",
            '©' => "copyright",
            '®' => "erregistratua",
            '™' => "marka komertziala",
            'µ' => "mikro",
            '«' => "komatxo angeluarrak ireki",
            '»' => "komatxo angeluarrak itxi",
            '“' => "komatxoak ireki",
            '”' => "komatxoak itxi",
            '‘' => "komatxo bakuna ireki",
            '’' => "komatxo bakuna itxi",
            '←' => "ezkerrerako gezia",
            '→' => "eskuinerako gezia",
            '↑' => "gorako gezia",
            '↓' => "beherako gezia",
            '↔' => "ezker-eskuin gezia",
            '⇒' => "ondorioz",
            '✓' | '✔' => "egiaztapen marka",
            '✗' | '✘' => "gurutze marka",
            '≠' => "desberdin",
            '≤' => "txikiago edo berdin",
            '≥' => "handiago edo berdin",
            '≈' => "gutxi gorabehera berdin",
            '∞' => "infinitu",
            '√' => "erro karratu",
            'π' => "pi",
            '¬' => "ukapen",
            '¦' => "barra hautsi",
            '†' => "gurutze",
            '‡' => "gurutze bikoitz",
            '★' => "izar beltz",
            '☆' => "izar zuri",
            '■' => "lauki beltz",
            '□' => "lauki zuri",
            '●' => "zirkulu beltz",
            '○' => "zirkulu zuri",
            '▲' => "triangelu beltz",
            '▼' => "triangelu beltz alderantzikatu",
            '♪' => "musika nota",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "jn" => "jauna",
            "and" => "andrea",
            "dr" => "doktore",
            "dra" => "doktore",
            "etab" => "eta abar",
            "e.a" => "eta abar",
            "or" => "orrialdea",
            "orr" => "orrialdeak",
            "zk" | "zenb" => "zenbakia",
            "tel" => "telefonoa",
            "adib" => "adibidez",
            "h.d" => "hau da",
            "k.a" => "Kristo aurretik",
            "k.o" => "Kristo ondoren",
            "irak" => "irakaslea",
            "kap" => "kapitulua",
            "art" => "artikulua",
            "bol" => "bolumena",
            "ir" => "irudia",
            "etorb" => "etorbidea",
            "k" | "kal" => "kalea",
            "pl" => "plaza",
            "gutx" => "gutxi gorabehera",
            "erref" => "erreferentzia",
            "vs" => "versus",
            _ => return None,
        })
    }

    /// «2026ko azaroaren 13a» → «bi mila eta hogeita seiko azaroaren hamahirua».
    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let mut s = String::new();
        if let Some(a) = anio {
            s.push_str(&con_ko(cardinal_eu(a as u64)));
            s.push(' ');
        }
        s.push_str(HILABETEAK[(mes - 1) as usize]);
        s.push_str("aren ");
        s.push_str(&con_articulo(cardinal_eu(dia as u64)));
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        let mut t = if m == 0 {
            let mut x = hora_en_punto(h);
            if s.is_none() {
                x.push_str(" puntuan");
            }
            x
        } else {
            format!("{} eta {}", cardinal_eu(h as u64), cardinal_eu(m as u64))
        };
        if let Some(sg) = s {
            t.push_str(" eta ");
            t.push_str(&cardinal_eu(sg as u64));
            t.push_str(" segundo");
        }
        t
    }

    /// «euro bat», «bi euro», «hiru euro eta berrogeita hamar zentimo».
    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (nombre, cent) = match simbolo {
            '€' => ("euro", "zentimo"),
            '$' => ("dolar", "zentimo"),
            '£' => ("libera", "penny"),
            '¥' => ("yen", ""),
            _ => return None,
        };
        // El número precede al nombre, salvo «bat», que lo sigue.
        let contar = |n: u64, nombre: &str| {
            if n == 1 {
                format!("{nombre} bat")
            } else {
                format!("{} {nombre}", cardinal_eu(n))
            }
        };
        if let (0, Some(c)) = (entero, centimos.filter(|&c| c > 0 && !cent.is_empty())) {
            return Some(contar(c as u64, cent));
        }
        let mut s = contar(entero, nombre);
        if let Some(c) = centimos {
            if c > 0 && !cent.is_empty() {
                s.push_str(" eta ");
                s.push_str(&contar(c as u64, cent));
            }
        }
        Some(s)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::idiomas::{buscar, lista};

    /// Transcripción AFI con el acento marcado (ˈ principal, ˌ secundario).
    fn tr(palabra: &str) -> String {
        let mut v: Vec<Seg> = Vec::new();
        EU_ES.fonemas(palabra, &mut v);
        for s in v.iter_mut() {
            s.ini_palabra = false;
        }
        EU_ES.rasgos().transcripcion(&v)
    }

    #[test]
    fn letras_y_digrafos() {
        assert_eq!(tr("etxe"), "ˈetʃe");
        assert_eq!(tr("txakur"), "tʃˈakur");
        assert_eq!(tr("hotz"), "ˈots̻");
        assert_eq!(tr("zortzi"), "s̻ˈoɾts̻i");
        assert_eq!(tr("atso"), "ˈatso");
        assert_eq!(tr("xagu"), "ʃˈaɣu");
        assert_eq!(tr("kaixo"), "kˈajʃo");
        assert_eq!(tr("zu"), "s̻ˈu");
        assert_eq!(tr("su"), "sˈu");
        assert_eq!(tr("jan"), "ʝˈan");
        assert_eq!(tr("hemen"), "ˈemen");
        assert_eq!(tr("ttipi"), "tˈipi");
        assert_eq!(tr("pottoka"), "potjˈoka");
        assert_eq!(tr("onddo"), "ˈondjo");
        assert_eq!(tr("andereño"), "andˈeɾeɲˌo");
        assert_eq!(tr("gero"), "gˈeɾo");
        assert_eq!(tr("gizon"), "gˈis̻on");
        assert_eq!(tr("pizza"), "pˈits̻a");
    }

    #[test]
    fn erres_y_alofonos() {
        assert_eq!(tr("ur"), "ˈur");
        assert_eq!(tr("eder"), "ˈeðer");
        assert_eq!(tr("berri"), "bˈeri");
        assert_eq!(tr("bero"), "bˈeɾo");
        assert_eq!(tr("erdi"), "ˈeɾði");
        assert_eq!(tr("zenbat"), "s̻ˈembat");
        assert_eq!(tr("hango"), "ˈaŋgo");
        assert_eq!(tr("aldi"), "ˈaldi");
        assert_eq!(tr("egun"), "ˈeɣun");
        assert_eq!(tr("abar"), "ˈaβar");
        assert_eq!(tr("arrain"), "ˈarajn");
    }

    #[test]
    fn diptongos_y_palatales() {
        assert_eq!(tr("aita"), "ˈajta");
        assert_eq!(tr("gau"), "gˈaw");
        assert_eq!(tr("euskara"), "ewskˈaɾa");
        assert_eq!(tr("sei"), "sˈej");
        assert_eq!(tr("goi"), "gˈoj");
        assert_eq!(tr("mutila"), "mutˈiʎa");
        assert_eq!(tr("mutil"), "mˈutil");
        assert_eq!(tr("baina"), "bˈaɲa");
        assert_eq!(tr("maila"), "mˈaʎa");
        assert_eq!(tr("egina"), "eɣˈiɲa");
        assert_eq!(tr("llabur"), "ʎˈaβur");
        assert_eq!(tr("kilometro"), "kilˈometɾˌo");
        assert_eq!(tr("biar"), "bˈiar");
        assert_eq!(tr("ahizpa"), "aˈis̻pa");
    }

    #[test]
    fn acento() {
        // Monosílabos y bisílabos: primera sílaba.
        assert_eq!(tr("bat"), "bˈat");
        assert_eq!(tr("mendi"), "mˈendi");
        // Tres sílabas o más: la segunda; desde cuatro, secundario en la última.
        assert_eq!(tr("gizona"), "gis̻ˈona");
        assert_eq!(tr("emakume"), "emˈakumˌe");
        assert_eq!(tr("ordenagailu"), "oɾðˈenaɣaʎˌu");
        assert_eq!(tr("pantaila-irakurgailu"), "pantˈaʎaiɾˈakuɾɣaʎˌu");
        for w in ["eta", "edo", "baina", "da", "du", "ez", "bat"] {
            assert!(EU_ES.atona(w), "{w}");
        }
        assert!(!EU_ES.atona("etxe"));
        assert!(EU_ES.interrogativa("zer") && EU_ES.interrogativa("nola") && !EU_ES.interrogativa("eta"));
        // Letras sueltas y siglas sin vocales.
        assert_eq!(tr("k"), "kˈa");
        assert_eq!(tr("pdf"), "pˈedˈeˈefe");
    }

    #[test]
    fn enlaces() {
        let frase = |texto: &str| -> String {
            let mut v: Vec<Seg> = Vec::new();
            let mut previa = String::new();
            for w in texto.split(' ') {
                let antes = v.len();
                EU_ES.fonemas(w, &mut v);
                if antes > 0 && v.len() > antes {
                    EU_ES.enlace(&previa, w, &mut v, antes);
                }
                previa = w.to_string();
            }
            v.iter().map(|s| s.fon.afi()).collect()
        };
        assert_eq!(frase("etxe berria"), "etʃeβeria");
        assert_eq!(frase("gizon bat"), "giθombat");
        assert_eq!(frase("egun on"), "eɣunon");
        assert_eq!(frase("hemen gaude"), "emeŋgawðe");
        // La negación («θ» y «dz» hacen aquí de «z» y «tz»).
        assert_eq!(frase("ez da"), "eθta");
        assert_eq!(frase("ez gara"), "eθkaɾa");
        assert_eq!(frase("ez bada"), "eθpaða");
        assert_eq!(frase("ez zara"), "edzaɾa");
        assert_eq!(frase("ez naiz"), "eθnajθ");
        assert_eq!(frase("ez etorri"), "eθetori");
    }

    #[test]
    fn numeros() {
        let c = |n: u64| EU_ES.cardinal(n, false);
        assert_eq!(c(0), "zero");
        assert_eq!(c(1), "bat");
        assert_eq!(c(11), "hamaika");
        assert_eq!(c(18), "hemezortzi");
        assert_eq!(c(19), "hemeretzi");
        assert_eq!(c(20), "hogei");
        assert_eq!(c(21), "hogeita bat");
        assert_eq!(c(30), "hogeita hamar");
        assert_eq!(c(40), "berrogei");
        assert_eq!(c(55), "berrogeita hamabost");
        assert_eq!(c(60), "hirurogei");
        assert_eq!(c(77), "hirurogeita hamazazpi");
        assert_eq!(c(80), "laurogei");
        assert_eq!(c(99), "laurogeita hemeretzi");
        assert_eq!(c(100), "ehun");
        assert_eq!(c(101), "ehun eta bat");
        assert_eq!(c(121), "ehun eta hogeita bat");
        assert_eq!(c(200), "berrehun");
        assert_eq!(c(999), "bederatziehun eta laurogeita hemeretzi");
        assert_eq!(c(1000), "mila");
        assert_eq!(c(1001), "mila eta bat");
        assert_eq!(c(1200), "mila eta berrehun");
        assert_eq!(c(1234), "mila berrehun eta hogeita hamalau");
        assert_eq!(c(2000), "bi mila");
        assert_eq!(c(2026), "bi mila eta hogeita sei");
        assert_eq!(c(21_000), "hogeita bat mila");
        assert_eq!(c(100_000), "ehun mila");
        assert_eq!(c(1_000_000), "milioi bat");
        assert_eq!(c(2_000_000), "bi milioi");
        assert_eq!(c(1_500_000), "milioi bat eta bostehun mila");
        assert_eq!(c(1_000_000_000), "mila milioi");
        assert_eq!(c(3_000_000_000), "hiru mila milioi");
        assert_eq!(c(1_000_000_000_000), "bilioi bat");
        assert!(!c(u64::MAX).is_empty());
        assert_eq!(EU_ES.ordinal(1, false).as_deref(), Some("lehen"));
        assert_eq!(EU_ES.ordinal(2, false).as_deref(), Some("bigarren"));
        assert_eq!(EU_ES.ordinal(5, false).as_deref(), Some("bosgarren"));
        assert_eq!(EU_ES.ordinal(20, false).as_deref(), Some("hogeigarren"));
        assert_eq!(EU_ES.ordinal(21, false).as_deref(), Some("hogeita batgarren"));
        assert_eq!(EU_ES.ordinal(0, false), None);
        assert_eq!(EU_ES.sufijo_ordinal(&['g', 'a', 'r', 'r', 'e', 'n']), Some((6, false)));
    }

    #[test]
    fn fechas_horas_y_monedas() {
        assert_eq!(EU_ES.fecha(13, 11, Some(2026)).as_deref(), Some("bi mila eta hogeita seiko azaroaren hamahirua"));
        assert_eq!(EU_ES.fecha(1, 1, Some(2021)).as_deref(), Some("bi mila eta hogeita bateko urtarrilaren bata"));
        assert_eq!(EU_ES.fecha(10, 5, Some(2010)).as_deref(), Some("bi mila eta hamarreko maiatzaren hamarra"));
        assert_eq!(EU_ES.fecha(11, 3, None).as_deref(), Some("martxoaren hamaika"));
        assert_eq!(EU_ES.fecha(32, 1, None), None);
        assert_eq!(EU_ES.fecha(1, 13, None), None);
        assert_eq!(EU_ES.hora(14, 30, None), "hamalau eta hogeita hamar");
        assert_eq!(EU_ES.hora(10, 0, None), "hamarrak puntuan");
        assert_eq!(EU_ES.hora(3, 0, None), "hirurak puntuan");
        assert_eq!(EU_ES.hora(8, 5, Some(9)), "zortzi eta bost eta bederatzi segundo");
        assert_eq!(EU_ES.moneda('€', 1, None).as_deref(), Some("euro bat"));
        assert_eq!(EU_ES.moneda('€', 2, Some(50)).as_deref(), Some("bi euro eta berrogeita hamar zentimo"));
        assert_eq!(EU_ES.moneda('$', 100, None).as_deref(), Some("ehun dolar"));
        assert_eq!(EU_ES.moneda('£', 3, Some(1)).as_deref(), Some("hiru libera eta penny bat"));
        assert_eq!(EU_ES.moneda('¥', 500, Some(0)).as_deref(), Some("bostehun yen"));
        assert_eq!(EU_ES.moneda('x', 1, None), None);
    }

    #[test]
    fn letras_simbolos_unidades_y_emojis() {
        for c in "abcdefghijklmnñopqrstuvwxyzç".chars() {
            assert!(EU_ES.letra(c).is_some(), "{c}");
        }
        assert_eq!(EU_ES.letra('h').as_deref(), Some("hatxe"));
        assert_eq!(EU_ES.letra('x').as_deref(), Some("ixa"));
        assert_eq!(EU_ES.letra('á').as_deref(), Some("a azentuduna"));
        assert_eq!(EU_ES.simbolo(','), Some("koma"));
        assert_eq!(EU_ES.simbolo('.'), Some("puntu"));
        assert_eq!(EU_ES.simbolo('/'), Some("barra"));
        assert_eq!(EU_ES.simbolo('@'), Some("a bildua"));
        assert_eq!(crate::unidades::nombre("eu-ES", "km", true), Some(("kilometro", false)));
        assert_eq!(crate::unidades::nombre("eu-ES", "zz", true), None);
        assert_eq!(EU_ES.abreviatura("etab"), Some("eta abar"));
        assert_eq!(EU_ES.palabras().decimal, ',');
        assert_eq!(EU_ES.emojis().buscar("👍"), Some("erpurua gora"));
        assert!(EU_ES.emojis().len() > 3000);
    }

    #[test]
    fn registrado() {
        assert!(lista().iter().any(|l| l.codigo() == "eu-ES"));
        for c in ["eu-ES", "eu", "eu_ES", "EU-FR", "eus", "baq"] {
            assert_eq!(buscar(c).map(|l| l.codigo()), Some("eu-ES"), "{c}");
        }
    }

    #[test]
    fn nunca_falla() {
        let raras = [
            "", "a", "h", "x", "ñ", "ü", "'", "-", "--", "-a-", "l'", "'s", "hh", "hhh", "rr", "ll", "tt", "dd", "tx",
            "tz", "ts", "t", "d", "in", "il", "ina", "ila", "iii", "uuu", "aiai", "auau", "KAIXO", "LARRIAK",
            "o'donnell", "pantaila-irakurgailu", "привет", "日本語", "ελληνικά", "שלום", "مرحبا", "𝒜𝓁𝓅𝒽𝒶", "ǆ", "ß",
            "æœ", "à̧̈", "e\u{301}", "\u{200d}", "sssss", "xxxx", "yyyy", "wwww", "qu", "que", "ç", "zz", "nyn",
            "tttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttttt",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ];
        let mut previa = String::new();
        let mut v: Vec<Seg> = Vec::new();
        for w in raras {
            let antes = v.len();
            EU_ES.fonemas(w, &mut v);
            if antes > 0 && v.len() > antes {
                let k = EU_ES.enlace(&previa, w, &mut v, antes);
                assert!(k <= v.len());
            }
            previa = w.to_string();
            let _ = EU_ES.atona(w);
            let _ = EU_ES.interrogativa(w);
            let _ = EU_ES.abreviatura(w);
            let c: Vec<char> = w.chars().collect();
            let _ = EU_ES.sufijo_ordinal(&c);
            let _ = EU_ES.sigla(&c);
            for x in c {
                let _ = EU_ES.letra(x);
                let _ = EU_ES.simbolo(x);
                let _ = EU_ES.deletreo(x);
            }
        }
        for n in [0u64, 1, 19, 20, 99, 100, 1000, 1_000_000, 999_999_999_999, u64::MAX] {
            assert!(!EU_ES.cardinal(n, false).is_empty());
            assert!(!EU_ES.cardinal_ante(n, true).is_empty());
            let _ = EU_ES.ordinal(n, true);
            let _ = EU_ES.moneda('€', n, Some(99));
        }
        assert!(EU_ES.fecha(0, 0, None).is_none());
        let _ = EU_ES.fecha(31, 12, Some(u32::MAX));
        let _ = EU_ES.hora(99, 99, Some(99));
        let _ = EU_ES.hora(0, 0, None);
    }
}
