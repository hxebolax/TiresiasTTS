//! Catalán: central (estándar oriental), valenciano y balear.
//!
//! Las reglas son las del catalán central; las otras dos variantes cambian
//! unos pocos puntos (véase [`Variante`]): el valenciano no reduce las
//! vocales átonas, pronuncia la erre y las oclusivas finales («cantar»,
//! «pont», «camp») y tiene africadas donde el central tiene fricativas
//! («jove», «gent», «xiquet»); el balear reduce «a» y «e» pero conserva la
//! «o» átona y distingue la «v» labiodental.
//!
//! La ortografía catalana marca el acento y, cuando hay tilde, el timbre de
//! la vocal tónica (è/é, ò/ó). Lo demás se obtiene por reglas escritas a
//! partir de la fonética de la lengua: silabeo con hiatos (la «i» y la «u»
//! solo forman diptongo decreciente), reducción vocálica (a/e átonas → vocal
//! neutra, o átona → u), ensordecimiento final, consonantes finales mudas
//! («molt», «pont», «camp», «carrer») y dígrafos (ny, ll, l·l, ix, ig, tx,
//! tg, tj, tz). El timbre de «e» y «o» tónicas sin tilde sale de una tabla
//! aprendida para cada variante (véase [`crate::timbre`]), entrenada con las
//! marcas del Viccionari; si la tabla no conoce la vocal, deciden unas reglas.
//!
//! Las palabras extranjeras e irregulares van en una lista de excepciones con
//! una «reescritura» que el mismo conversor entiende:
//! las tildes fijan acento y timbre, y las mayúsculas fuerzan un sonido:
//! `R` = erre final que suena, `T` = te final que suena, `X` = ks,
//! `H` = hache aspirada, `A E O I U` = vocal átona que no se reduce,
//! `È Ò` = vocal abierta átona que no se reduce. Las marcas `ê ô Ô ẽ õ` cambian
//! con la variante (véase [`marca`]). Un espacio separa palabras.

use super::{Idioma, Palabras, TablaEmojis, Vecinas};
use crate::acustica::Rasgos;
use crate::fonemas::{Fon, Seg};
use crate::plantillas::Juego;
use crate::timbre::{self, Timbre};
use crate::tonos::Clases;

/// Variante dialectal: decide los pocos puntos en que difieren las reglas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variante {
    /// Catalán central: reducción vocálica completa, erre final muda.
    Central,
    /// Valenciano: sin reducción vocálica, erre y oclusivas finales
    /// pronunciadas, africadas [dʒ] y [tʃ].
    Valencia,
    /// Balear: «a» y «e» átonas neutras, «o» átona conservada y «v» labiodental.
    Balear,
}

pub struct Catalan {
    codigo: &'static str,
    nombre: [&'static str; 2],
    var: Variante,
}

/// Plantillas acústicas medidas en el catalán de la voz de referencia; lo que solo
/// tienen Valencia y Baleares viene de otras lenguas (véase `plantillas` y
/// `pruebas/referencia/donar_plantillas.py`).
static PLANTILLAS: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_ca_ES.bin"));

/// Melodía aprendida (véase `tonos`).
static TONOS: crate::tonos::Tonos = crate::tonos::Tonos::nuevo(include_bytes!("../../datos/tonos_ca_ES.bin"));
/// Qué papel hace cada palabra en la frase, para la melodía (véase `tonos`).
static CLASES: Clases = Clases::segun(include_str!("../../datos/acentos_ca_ES.txt"), &super::es::CLASES_ES);

pub static CA_ES: Catalan = Catalan { codigo: "ca-ES", nombre: ["Catalán", "Catalan"], var: Variante::Central };
pub static CA_VALENCIA: Catalan = Catalan {
    codigo: "ca-ES-valencia",
    nombre: ["Catalán (valenciano)", "Catalan (Valencian)"],
    var: Variante::Valencia,
};
pub static CA_BALEAR: Catalan =
    Catalan { codigo: "ca-ES-balear", nombre: ["Catalán (balear)", "Catalan (Balearic)"], var: Variante::Balear };

/// Variante que corresponde a una región o a un subcódigo («valencia», «balear»).
pub fn variante(region: &str, sub: &str) -> &'static Catalan {
    match sub.to_ascii_lowercase().as_str() {
        "valencia" | "valencià" | "valenciano" => return &CA_VALENCIA,
        "balear" | "baleares" | "mallorca" | "mallorqui" => return &CA_BALEAR,
        _ => {}
    }
    match region.to_ascii_lowercase().as_str() {
        "va" | "vc" => &CA_VALENCIA,
        "ib" => &CA_BALEAR,
        _ => &CA_ES,
    }
}

static PALABRAS: Palabras = Palabras {
    menos: "menys",
    decimal_dicho: "coma",
    decimal: ',',
    miles: '.',
    punto: "punt",
    barra: "barra",
    dos_puntos: "dos punts",
    guion: "guionet",
    por_ciento: "per cent",
    mayuscula: "majúscula",
    espacio: "espai",
    tabulador: "tabulador",
    nueva_linea: "línia nova",
    simbolo: "símbol",
    veces: "vegades",
    muestra: "Hola, soc Tiresias, una veu pensada per als lectors de pantalla. Com em sents?",
};

/// «banc», «cinc», «tinc», «sang» conservan la oclusiva final [ŋk]. El
/// catalán central la omite a menudo ante pausa o consonante ([baŋ]), pero
/// la mantiene ante vocal («cinc anys») y la norma admite las dos formas;
/// con ella el reconocedor identifica mejor estas palabras.
const NC_FINAL_CON_K: bool = true;

/// Ele velarizada en posición de coda («alt», «mal», «el»). Con el fonema
/// velar actual el artículo «el» se confundía con «o» en la prueba con el
/// reconocedor (40 % de error frente a 30 %), así que queda desactivada.
const ELE_VELAR_EN_CODA: bool = false;

/// Timbre aprendido de la «e» y la «o» tónicas, en el orden de [`Variante`].
static TIMBRES: [Timbre; 3] = [
    Timbre::nuevo(include_bytes!("../../datos/timbre_ca_ES.bin")),
    Timbre::nuevo(include_bytes!("../../datos/timbre_ca_ES_valencia.bin")),
    Timbre::nuevo(include_bytes!("../../datos/timbre_ca_ES_balear.bin")),
];

/// Vocal neutra. En el catalán central es bastante abierta, [ɐ]: con
/// `Fon::Ah` la prueba con el reconocedor mejora diez puntos respecto a
/// `Fon::Schwa`, que es más cerrada y mucho más breve.
const NEUTRA: Fon = Fon::Ah;

/// Marcas del diccionario que valen distinto en cada variante: `ê` es abierta
/// en central, cerrada en valenciano y neutra en balear; `ô`, abierta salvo en
/// valenciano; `ẽ` y `õ` son las de «ser» y «por», cerradas en central.
fn marca(c: char, var: Variante) -> char {
    let t: [char; 3] = match c {
        'ê' => ['è', 'é', 'ə'],
        'ô' => ['ò', 'ó', 'ò'],
        'Ô' => ['Ò', 'O', 'Ò'],
        'ẽ' => ['é', 'é', 'ə'],
        'õ' => ['ó', 'ò', 'ò'],
        _ => return c,
    };
    t[var as usize]
}

fn es_vocal_letra(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'à' | 'á' | 'è' | 'é' | 'í' | 'ï' | 'ò' | 'ó' | 'ú' | 'ü' | 'ì' | 'ù' | 'â'
            | 'ê' | 'î' | 'ô' | 'û' | 'ä' | 'ë' | 'ö' | 'ã' | 'õ' | 'ə' | 'A' | 'E' | 'I' | 'O' | 'U' | 'È' | 'Ò'
    )
}

fn es_e_i(c: Option<char>) -> bool {
    matches!(c, Some('e' | 'i' | 'è' | 'é' | 'í' | 'ï' | 'ê' | 'ë' | 'î' | 'ì' | 'ə' | 'E' | 'I' | 'È'))
}

fn tiene_tilde(c: char) -> bool {
    matches!(c, 'à' | 'á' | 'è' | 'é' | 'í' | 'ò' | 'ó' | 'ú' | 'ə')
}

/// Unidad intermedia del conversor: fonema más datos de la letra de origen.
#[derive(Clone, Copy)]
struct Uni {
    fon: Fon,
    /// 0 consonante, 1 vocal fuerte, 2 vocal débil, 3 deslizada.
    voc: u8,
    /// Lleva acento gráfico.
    tilde: bool,
    /// Vocal débil que no puede ser deslizada (diéresis, hiato forzado).
    hiato: bool,
    /// Timbre fijado por el diccionario: no se reduce.
    fijo: bool,
    /// Letra base de la vocal: 'a', 'e', 'i', 'o', 'u'.
    base: char,
    /// Timbre de «e» y «o»: 0 por decidir, 1 cerrada, 2 abierta, 3 neutra tónica.
    cal: u8,
    /// Posición de la letra en la palabra.
    pos: usize,
    largo: bool,
    /// Erre final cuya pronunciación se decide después de acentuar.
    r_final: bool,
}

fn cons(fon: Fon, pos: usize) -> Uni {
    Uni { fon, voc: 0, tilde: false, hiato: false, fijo: false, base: '\0', cal: 0, pos, largo: false, r_final: false }
}

fn vocal(fon: Fon, voc: u8, base: char, pos: usize) -> Uni {
    Uni { fon, voc, tilde: false, hiato: false, fijo: false, base, cal: 0, pos, largo: false, r_final: false }
}

fn termina(w: &[char], sufijo: &str) -> bool {
    let n = sufijo.chars().count();
    w.len() >= n && w[w.len() - n..].iter().copied().eq(sufijo.chars())
}

fn empieza(w: &[char], prefijo: &str) -> bool {
    let n = prefijo.chars().count();
    w.len() >= n && w[..n].iter().copied().eq(prefijo.chars())
}

/// «x» tras «i» que suena [ks] y no [ʃ]: «fix», «prefix», «mixt», «apèndix».
fn x_ks_tras_i(w: &[char], i: usize, con_tilde: bool) -> bool {
    const RAICES: [&str; 11] = ["fix", "prefix", "sufix", "afix", "infix", "crucifix", "mixt", "sixt", "prolix", "asfixi", "asfíxi"];
    if RAICES.iter().any(|r| empieza(w, r)) {
        return true;
    }
    let es_final = i + 1 == w.len() || (i + 2 == w.len() && w[w.len() - 1] == 's');
    // Esdrújulas y llanas cultas: «apèndix», «fènix», «hèlix».
    es_final && con_tilde && i >= 2 && !es_vocal_letra(w[i - 2])
}

/// ¿Suena sorda la ese entre vocales de la posición `i`? Lo es al empezar el
/// segundo elemento de un compuesto: «ecosistema», «contrasenya», «asexual».
fn ese_sorda(w: &[char], i: usize) -> bool {
    const PRIMEROS: [&str; 41] = [
        "aero", "anglo", "ante", "anti", "audio", "auto", "contra", "dino", "docu", "eco", "electro", "entre", "euro", "foto",
        "geo", "hetero", "hidro", "homo", "infra", "lipo", "macro", "mega", "metro", "micro", "mil·li", "mini", "mono", "moto",
        "multi", "nano", "neuro", "poli", "psico", "semi", "sobre", "socio", "tele", "termo", "tri", "ultra", "vice",
    ];
    const RAICES: [&str; 20] = [
        "aseps", "asept", "asèps", "asèpt", "asexu", "asimp", "asimè", "asime", "asinc", "asínc", "asoci", "bisec", "bisex", "bisetm",
        "cosec", "cosin", "disíl", "gira", "para", "kosov",
    ];
    // Detrás tiene que quedar algo más que una terminación: «neurosi».
    let resto = w.len() - i - 1;
    if resto >= 3 && !empieza(w, "polisíl") && PRIMEROS.iter().any(|p| p.chars().count() == i && empieza(w, p)) {
        return true;
    }
    RAICES.iter().any(|r| match *r {
        "gira" => empieza(w, "girasol"),
        "para" => empieza(w, "parasol") || empieza(w, "parasimp") || empieza(w, "parasínt"),
        r => empieza(w, r),
    }) && i < 5
}

/// ¿Suena [gz] la equis tras «e» de la posición `i`? «examen», «coexistir», «hexàgon».
fn equis_gz(w: &[char], i: usize) -> bool {
    let sig = w.get(i + 1).copied();
    let ante_vocal = match sig {
        Some('h') => w.get(i + 2).copied().map(es_vocal_letra).unwrap_or(false),
        Some(c) => es_vocal_letra(c),
        None => false,
    };
    ante_vocal
        && ((i >= 1 && matches!(w[i - 1], 'e' | 'è' | 'é') && ["", "h", "in", "co", "pre", "re", "auto"].iter().any(|p| p.chars().count() == i - 1 && empieza(w, p)))
            || empieza(w, "alexandr"))
}

/// Palabras agudas cuya erre final suena en catalán central, por orden. Suenan
/// también las acabadas en «-ur» («futur», «carbur»), salvo «segur» y «madur»,
/// y en «-ior». Los infinitivos que se escriben igual («dinar») la tienen muda.
const ERRE_SUENA: &[&str] = &[
    "acel·lular", "acer", "adar", "aerofar", "afer", "agar", "albir", "alcasser", "algutzir", "alleuger", "alveolar", "amor",
    "amper", "anular", "apar", "atzar", "auricular", "auriculoventricular", "auster", "autocar", "autogir", "auxiliar",
    "avar", "avatar", "bacil·lar", "baixkir", "balear", "berber", "billar", "bilocular", "binuclear", "bipolar", "caixmir",
    "calamar", "calicular", "capil·lar", "cardiovascular", "caviar", "celtiber", "cel·lular", "ciclomotor", "cigar",
    "circular", "clamor", "coclear", "consir", "consular", "crater", "curricular", "cursor", "decor", "desamor", "duumvir",
    "electromotor", "emir", "engir", "enter", "entir", "enyor", "epistolar", "error", "escolar", "espar", "espectacular",
    "esquer", "estel·lar", "estor", "exemplar", "facoquer", "factor", "familiar", "faquir", "favor", "fragor", "fulmar",
    "funicular", "furor", "gemel·lar", "hangar", "honor", "horror", "humor", "iber", "iftar", "incolor", "influencer",
    "inodor", "insular", "interventricular", "intramuscular", "irregular", "jaguar", "khimar", "kosher", "kosovar", "labor",
    "licor", "locomotor", "lumbar", "lunar", "luvar", "malabar", "mal·leolar", "medul·lar", "menhir", "menor", "meteor",
    "micel·lar", "miliar", "militar", "mil·liar", "minbar", "moher", "molecular", "monitor", "motor", "mular",
    "multicel·lular", "muscular", "navicular", "neuromuscular", "nuclear", "ocular", "papir", "paramilitar", "particular",
    "passamar", "peculiar", "pendular", "perpendicular", "petricor", "plenamar", "pluricel·lular", "polar", "poliamor",
    "popular", "pudor", "pulmonar", "pulvinar", "quadrangular", "quefir", "radar", "rectangular", "regular", "respir",
    "retir", "rigor", "rumor", "sabir", "sabor", "safir", "sector", "secular", "semicircular", "senar", "sensellar",
    "sensor", "sever", "similar", "singular", "sitar", "sobrecor", "solar", "sonor", "sopor", "sospir", "tapir", "temor",
    "tenor", "terror", "testicular", "titular", "tresor", "tricolor", "tubular", "tumor", "tutor", "ultramar",
    "unicel·lular", "valor", "vampir", "vapor", "vascular", "vector", "vestibular", "vigor", "visir", "vulgar", "xador",
    "xofar",
];

/// ¿Es muda la te de «Montblanc», «centcames», «santcrist»? Va entre ene y consonante.
fn te_muda(w: &[char], i: usize) -> bool {
    i >= 3
        && i + 2 < w.len()
        && w[i - 1] == 'n'
        && matches!(w[i + 1], 'b' | 'c' | 'd' | 'f' | 'g' | 'm' | 'n' | 'p' | 'q' | 's' | 'v')
        && (w[i + 1] == 'm' // «constantment»
            || ["mont", "cent", "sant", "front", "avant", "pont", "vint", "font"].iter().any(|p| p.len() == i + 1 && empieza(w, p)))
}

/// Timbre de una «e» o una «o» con tilde. La grave es abierta y la aguda,
/// cerrada; pero la «è» final de «anglès», «aprèn» y «què» es cerrada en
/// valenciano (allí se escribe «anglés») y neutra en balear. Lo que se sale de
/// eso («cafè», «conèixer», «època») va en la lista.
fn escrita(w: &[char], i: usize, var: Variante) -> u8 {
    if let Some(k) = TIMBRES[var as usize].de_lista(w) {
        return k + 1;
    }
    match (w[i], var) {
        ('é' | 'ó', _) => 1,
        ('è', Variante::Valencia) if matches!(&w[i + 1..], [] | ['s'] | ['n']) => 1,
        ('è', Variante::Balear) if matches!(&w[i + 1..], [] | ['s'] | ['n']) => 3,
        _ => 2,
    }
}

/// Convierte las letras en unidades (sin acento ni timbre todavía).
fn unidades(w: &[char], var: Variante) -> Vec<Uni> {
    let n = w.len();
    let val = var == Variante::Valencia;
    let mut u: Vec<Uni> = Vec::with_capacity(n + 2);
    let con_tilde = w.iter().any(|&c| tiene_tilde(c));
    // ¿La posición k es la última letra, sin contar una «s» de plural?
    let es_final = |k: usize| k + 1 == n || (k + 2 == n && w[n - 1] == 's');
    let mut hiato = false;
    let mut largo_sig = false;
    let mut i = 0;
    while i < n {
        let c = w[i];
        let sig = w.get(i + 1).copied();
        let sig2 = w.get(i + 2).copied();
        let prev = if i > 0 { Some(w[i - 1]) } else { None };
        let prev_voc = prev.map(es_vocal_letra).unwrap_or(false);
        let sig_voc = sig.map(es_vocal_letra).unwrap_or(false);
        let antes = u.len();
        let ult_vocal = u.last().map(|x| x.voc != 0).unwrap_or(false) && !hiato;
        match c {
            // ---------------- Vocales ----------------
            'a' | 'â' | 'ä' | 'ã' => u.push(vocal(Fon::A, 1, 'a', i)),
            'à' | 'á' => {
                let mut x = vocal(Fon::A, 1, 'a', i);
                x.tilde = true;
                u.push(x);
            }
            'A' => {
                let mut x = vocal(Fon::A, 1, 'a', i);
                x.fijo = true;
                u.push(x);
            }
            'e' | 'ê' | 'ë' => u.push(vocal(Fon::E, 1, 'e', i)),
            'è' | 'é' => {
                let mut x = vocal(Fon::E, 1, 'e', i);
                x.tilde = true;
                x.cal = escrita(w, i, var);
                u.push(x);
            }
            'ə' => {
                let mut x = vocal(Fon::E, 1, 'e', i);
                x.tilde = true;
                x.cal = 3;
                u.push(x);
            }
            'E' | 'È' => {
                let mut x = vocal(Fon::E, 1, 'e', i);
                x.fijo = true;
                x.cal = if c == 'È' { 2 } else { 1 };
                u.push(x);
            }
            'o' | 'ô' | 'ö' | 'õ' => u.push(vocal(Fon::O, 1, 'o', i)),
            'ò' | 'ó' => {
                let mut x = vocal(Fon::O, 1, 'o', i);
                x.tilde = true;
                x.cal = escrita(w, i, var);
                u.push(x);
            }
            'O' | 'Ò' => {
                let mut x = vocal(Fon::O, 1, 'o', i);
                x.fijo = true;
                x.cal = if c == 'Ò' { 2 } else { 1 };
                u.push(x);
            }
            'i' | 'ì' | 'î' => {
                let ig_final = sig == Some('g') && (es_final(i + 1) || (i == 2 && empieza(w, "puig") && !es_e_i(sig2)));
                if c == 'i' && ult_vocal && ((sig == Some('x') && !val) || ig_final) {
                    // «i» muda de «caixa», «peix», «maig», «roig».
                } else {
                    let mut x = vocal(Fon::I, 2, 'i', i);
                    // Hiatos sin diéresis: infinitivos y gerundios («conduir»,
                    // «traduint») y sufijos -isme, -ista («egoista»).
                    if ult_vocal {
                        let r = &w[i + 1..];
                        let es = |s: &str| r.iter().copied().eq(s.chars());
                        if es("r") || es("nt") || es("sme") || es("smes") || es("sta") || es("stes") {
                            x.hiato = true;
                        }
                    }
                    u.push(x);
                }
            }
            'í' => {
                let mut x = vocal(Fon::I, 2, 'i', i);
                x.tilde = true;
                u.push(x);
            }
            'ï' => {
                let mut x = vocal(Fon::I, 2, 'i', i);
                x.hiato = true;
                u.push(x);
            }
            'I' => {
                let mut x = vocal(Fon::I, 2, 'i', i);
                x.fijo = true;
                x.hiato = true;
                u.push(x);
            }
            'u' | 'ü' | 'ù' | 'û' => {
                let tras_gq = matches!(prev, Some('g' | 'q'));
                if tras_gq && es_e_i(sig) {
                    if c == 'ü' {
                        // «qüestió», «aigües»: la u suena.
                        u.push(cons(Fon::W, i));
                    }
                    // «que», «guia»: la u es muda.
                } else if tras_gq && sig_voc {
                    // «quatre», «aigua», «quota».
                    u.push(cons(Fon::W, i));
                } else {
                    let mut x = vocal(Fon::U, 2, 'u', i);
                    if c == 'ü' {
                        x.hiato = true;
                    }
                    u.push(x);
                }
            }
            'ú' => {
                let mut x = vocal(Fon::U, 2, 'u', i);
                x.tilde = true;
                u.push(x);
            }
            'U' => {
                let mut x = vocal(Fon::U, 2, 'u', i);
                x.fijo = true;
                x.hiato = true;
                u.push(x);
            }
            'y' => {
                if sig_voc {
                    u.push(cons(Fon::J, i));
                } else {
                    u.push(vocal(Fon::I, 2, 'i', i));
                }
            }
            // ---------------- Consonantes ----------------
            'h' => {
                // Muda; separa las vocales vecinas («ahir», «vehicle»).
                if !u.is_empty() {
                    hiato = true;
                }
                i += 1;
                continue;
            }
            'H' => u.push(cons(Fon::H, i)),
            'b' | 'v' => {
                if sig == Some(c) {
                    // Letra doble: una sola.
                } else if c == 'b' && prev == Some('m') && es_final(i) {
                    // «amb», «tomb», «rumb».
                } else if c == 'b' && matches!(sig, Some('t' | 's' | 'c' | 'ç' | 'x')) {
                    // «dissabte», «obtenir», «absent».
                    u.push(cons(Fon::P, i));
                } else if c == 'v' && es_final(i) && i > 0 {
                    // «Kíiv», «molotov».
                    u.push(cons(Fon::F, i));
                } else if c == 'v' && var != Variante::Central {
                    u.push(cons(Fon::V, i));
                } else {
                    u.push(cons(Fon::B, i));
                }
            }
            'c' => {
                if sig == Some('h') {
                    // «Bosch», «Llach» al final; «chat» en préstamos.
                    u.push(cons(if i + 2 >= n { Fon::K } else { Fon::Ch }, i));
                    i += 1;
                } else if es_e_i(sig) {
                    u.push(cons(Fon::S, i));
                } else if matches!(sig, Some('q' | 'k')) || (sig == Some('c') && !es_e_i(sig2)) {
                    // Letra doble.
                } else {
                    u.push(cons(Fon::K, i));
                }
            }
            'ç' => u.push(cons(Fon::S, i)),
            'd' => {
                if sig == Some('j') {
                    // «adjectiu».
                    u.push(cons(Fon::Jh, i));
                    i += 1;
                } else if sig == Some('d') {
                } else if matches!(prev, Some('n' | 'l')) && es_final(i) && var == Variante::Central {
                    // «profund», «segons»… la d final tras n o l no suena.
                } else {
                    u.push(cons(Fon::D, i));
                }
            }
            'f' => {
                if sig != Some('f') {
                    u.push(cons(Fon::F, i));
                }
            }
            'g' => {
                if (prev == Some('i') && es_final(i))
                    || (sig.is_some() && !sig_voc && ((i == 2 && empieza(w, "mig")) || (i == 3 && empieza(w, "puig"))))
                {
                    // «maig», «roig», «migdia», «Puigdemont» → [tʃ]; «càstig» → [k].
                    u.push(cons(if con_tilde { Fon::G } else { Fon::Jh }, i));
                } else if sig == Some('g') && es_e_i(sig2) {
                    // «suggerir».
                    u.push(cons(Fon::Jh, i));
                    i += 1;
                } else if es_e_i(sig) {
                    // «gent»: fricativa en central, africada en valenciano.
                    u.push(cons(if val { Fon::Jh } else { Fon::Zh }, i));
                } else if sig == Some('n') {
                    // «signe», «cognom» → [ŋn]; «gnom» → [n].
                    if i > 0 {
                        u.push(cons(Fon::Ng, i));
                    }
                } else if sig == Some('g') {
                } else {
                    u.push(cons(Fon::G, i));
                }
            }
            'j' => u.push(cons(if val { Fon::Jh } else { Fon::Zh }, i)),
            'k' => {
                if sig != Some('k') {
                    u.push(cons(Fon::K, i));
                }
            }
            'l' => {
                if sig == Some('·') && sig2 == Some('l') {
                    // «Col·legi»: doble en balear («al·lot»); en el habla
                    // corriente del resto, sencilla.
                    let mut x = cons(Fon::L, i);
                    x.largo = var == Variante::Balear;
                    u.push(x);
                    i += 2;
                } else if sig == Some('l') {
                    u.push(cons(Fon::Ly, i));
                    i += 1;
                } else {
                    u.push(cons(Fon::L, i));
                }
            }
            'm' => {
                if i == 0 && sig == Some('n') {
                    // «mnemotècnia».
                } else if sig == Some('m') {
                    let mut x = cons(Fon::M, i);
                    x.largo = true;
                    u.push(x);
                    i += 1;
                } else {
                    u.push(cons(Fon::M, i));
                }
            }
            'n' => {
                if sig == Some('y') {
                    u.push(cons(Fon::Ny, i));
                    i += 1;
                } else if sig == Some('n') {
                    let mut x = cons(Fon::N, i);
                    x.largo = true;
                    u.push(x);
                    i += 1;
                } else if matches!(sig, Some('c' | 'g')) && es_final(i + 1) {
                    // «banc», «cinc», «sang», «francs».
                    u.push(cons(Fon::Ng, i));
                    if NC_FINAL_CON_K {
                        u.push(cons(Fon::K, i + 1));
                    }
                    i += 1;
                } else {
                    // La te muda de «Montblanc» deja pasar la asimilación.
                    let (sig, sig2) = if sig == Some('t') && te_muda(w, i + 1) { (sig2, w.get(i + 3).copied()) } else { (sig, sig2) };
                    let f = match sig {
                        // «confirmar», «enfortir»: en contacto con la efe, labial.
                        Some('b' | 'v' | 'p' | 'm' | 'f') => Fon::M,
                        // «taronja», «àngel», «panxa», «conlloc»: palatal ante palatal.
                        Some('g') if es_e_i(sig2) => Fon::Ny,
                        Some('j' | 'x') => Fon::Ny,
                        Some('l') if sig2 == Some('l') => Fon::Ny,
                        Some('g' | 'k' | 'q') => Fon::Ng,
                        Some('c') if !es_e_i(sig2) && sig2 != Some('h') => Fon::Ng,
                        _ => Fon::N,
                    };
                    u.push(cons(f, i));
                }
            }
            'ñ' => u.push(cons(Fon::Ny, i)),
            'p' => {
                if i == 0 && matches!(sig, Some('s' | 'n')) {
                    // «psicologia», «pneumàtic».
                } else if sig == Some('h') {
                    u.push(cons(Fon::F, i));
                    i += 1;
                } else if sig == Some('p') {
                } else if prev == Some('m') && ((es_final(i) && var == Variante::Central) || matches!(sig, Some('t' | 's' | 'c' | 'ç'))) {
                    // «camp», «temps», «compte», «assumpte», «redempció».
                } else {
                    u.push(cons(Fon::P, i));
                }
            }
            'q' => u.push(cons(Fon::K, i)),
            'r' => {
                if sig == Some('r') {
                    u.push(cons(Fon::Rr, i));
                    i += 1;
                } else if i == 0 || matches!(prev, Some('n' | 'l' | 's')) {
                    u.push(cons(Fon::Rr, i));
                } else {
                    let mut x = cons(Fon::R, i);
                    x.r_final = es_final(i) && i > 0;
                    u.push(x);
                }
            }
            'R' => u.push(cons(Fon::R, i)),
            's' => {
                if sig == Some('s') {
                    u.push(cons(Fon::S, i));
                    i += 1;
                } else if sig == Some('h') && i == 2 && empieza(w, "des") {
                    // «deshonra», «deshidratar».
                    u.push(cons(Fon::Z, i));
                } else if sig == Some('h') && sig2.map(es_vocal_letra).unwrap_or(false) {
                    // «show», «sushi».
                    u.push(cons(Fon::Sh, i));
                    i += 1;
                } else if sig == Some('c') && es_e_i(sig2) {
                    // «escena», «piscina».
                    u.push(cons(Fon::S, i));
                    i += 1;
                } else if prev_voc && sig_voc {
                    // Ese sonora entre vocales: «casa», «rosa».
                    u.push(cons(if ese_sorda(w, i) { Fon::S } else { Fon::Z }, i));
                } else if i > 0 && (matches!(sig, Some('b' | 'd' | 'g' | 'v' | 'm' | 'n' | 'l' | 'r')) || (i == 4 && empieza(w, "endins") && sig_voc)) {
                    // Sonorización ante consonante sonora: «turisme», «esbrinar», «Israel».
                    u.push(cons(Fon::Z, i));
                } else if sig_voc && i >= 4 && empieza(w, "trans") && i == 4 {
                    // «transició», «transatlàntic».
                    u.push(cons(Fon::Z, i));
                } else {
                    u.push(cons(Fon::S, i));
                }
            }
            't' => {
                if sig == Some('x') {
                    u.push(cons(Fon::Ch, i));
                    i += 1;
                } else if sig == Some('j') || (sig == Some('g') && es_e_i(sig2)) {
                    // «platja», «metge», «formatge».
                    u.push(cons(Fon::Jh, i));
                    i += 1;
                } else if sig == Some('z') {
                    // «dotze», «realitzar»; en valenciano «realitzar» lleva [z].
                    u.push(cons(if val && prev == Some('i') { Fon::Z } else { Fon::Dz }, i));
                    i += 1;
                } else if matches!(sig, Some('l' | 'm' | 'n')) && i > 0 {
                    // «bitllet», «ametla», «setmana», «cotna»: se asimila y alarga.
                    largo_sig = true;
                    i += 1;
                    continue;
                } else if sig == Some('t') || te_muda(w, i) {
                } else if matches!(prev, Some('n' | 'l')) && es_final(i) && (var == Variante::Central || sig == Some('s')) {
                    // «molt», «pont», «cent», «punts».
                } else if prev == Some('r') && sig == Some('s') && i + 2 == n && !val {
                    // «dimarts», «forts».
                } else {
                    u.push(cons(Fon::T, i));
                }
            }
            'T' => u.push(cons(Fon::T, i)),
            'w' => {
                if sig_voc {
                    u.push(cons(Fon::W, i));
                } else {
                    u.push(vocal(Fon::U, 2, 'u', i));
                }
            }
            'x' => {
                if i == 0 {
                    // «xiquet», «xocolata»: africada en valenciano.
                    u.push(cons(if val { Fon::Ch } else { Fon::Sh }, i));
                } else if prev == Some('ï') || (prev == Some('u') && matches!(w.get(i.wrapping_sub(2)), Some('a' | 'i')) && !empieza(&w[i + 1..], "ili") && !empieza(&w[i + 1..], "íli")) {
                    // «reïx», «disbauxar», «xiuxiuejar», «Xauxa»; pero «auxili».
                    u.push(cons(if val { Fon::Ch } else { Fon::Sh }, i));
                } else if prev == Some('i') {
                    if x_ks_tras_i(w, i, con_tilde) {
                        u.push(cons(Fon::K, i));
                        u.push(cons(Fon::S, i));
                    } else {
                        u.push(cons(Fon::Sh, i));
                    }
                } else if !prev_voc && prev != Some('h') && !empieza(w, "marxis") && !empieza(w, "marxia") && !empieza(w, "esfinx") {
                    // «panxa», «xarxa», «marxa».
                    u.push(cons(if val { Fon::Ch } else { Fon::Sh }, i));
                } else if sig == Some('c') && es_e_i(sig2) {
                    // «excel·lent», «excepte»: la ese la pone la c.
                    u.push(cons(Fon::K, i));
                } else if equis_gz(w, i) {
                    // «exemple», «examen», «èxit», «inexacte» → [gz].
                    u.push(cons(Fon::G, i));
                    u.push(cons(Fon::Z, i));
                } else {
                    u.push(cons(Fon::K, i));
                    u.push(cons(Fon::S, i));
                }
            }
            'X' => {
                u.push(cons(Fon::K, i));
                u.push(cons(Fon::S, i));
            }
            'z' => {
                if sig != Some('z') {
                    u.push(cons(Fon::Z, i));
                }
            }
            _ => {}
        }
        if u.len() > antes {
            if hiato {
                if let Some(x) = u.get_mut(antes) {
                    if x.voc == 2 {
                        x.hiato = true;
                    }
                }
                hiato = false;
            }
            if largo_sig {
                if let Some(x) = u.get_mut(antes) {
                    if x.voc == 0 {
                        x.largo = true;
                    }
                }
                largo_sig = false;
            }
        }
        i += 1;
    }
    u
}

/// ¿Es abierta la «e» tónica sin tilde? `r` es lo que sigue a la vocal.
fn e_abierta(r: &str, nsil: usize) -> bool {
    // Sufijo -er, -ers: «primer», «carrer», «diners».
    if r == "r" || r == "rs" {
        return false;
    }
    // Sufijo -era, -eres: «manera», «carretera».
    if (r == "ra" || r == "res") && nsil >= 3 {
        return false;
    }
    // «moment», «gent», «centre», «entre».
    if r == "nt" || r == "nts" || r.starts_with("ntr") {
        return false;
    }
    // «llengua», «diumenge», «menja».
    if r.starts_with("ng") || r.starts_with("nj") {
        return false;
    }
    // «metge», «fetge», «segle», «regla», «regne».
    if r.starts_with("tg") || r.starts_with("tj") || r.starts_with("gl") || r.starts_with("gn") {
        return false;
    }
    if let Some(t) = r.strip_prefix('i') {
        if t.starts_with('x') {
            // Verbos incoativos («serveix», «afegeixen») abiertos; «peix», «queixa» cerrados.
            return (t == "x" && nsil >= 2) || (matches!(t, "xen" | "xes" | "xi" | "xin" | "xo") && nsil >= 3);
        }
        if t == "g" || t == "gs" {
            // «passeig», «veig».
            return true;
        }
        if t.is_empty() || t == "s" {
            // «servei», «remei» abiertos; «rei», «llei» cerrados.
            return nsil >= 2;
        }
        return false;
    }
    true
}

/// ¿Es abierta la «o» tónica sin tilde? `antes` es lo que precede a la vocal.
fn o_abierta(r: &str, antes: &str, nsil: usize) -> bool {
    // «nom», «cognom», «pronom».
    if (r == "m" || r == "ms") && antes.ends_with('n') {
        return true;
    }
    // Ante nasal: «persona», «zona», «nombre», «compte», «vergonya».
    if r.starts_with('m') || r.starts_with('n') {
        return false;
    }
    // «ampolla», «soroll».
    if r.starts_with("ll") {
        return false;
    }
    // «espanyols», «sols».
    if r == "ls" {
        return true;
    }
    // «molt», «escolta», «dolç», «golf».
    if r.starts_with('l') {
        if let Some(c2) = r.chars().nth(1) {
            if !es_vocal_letra(c2) && c2 != '·' && c2 != 'h' {
                return false;
            }
        }
    }
    // «forma», «forn», «torre».
    if r.starts_with("rm") || r.starts_with("rn") || r.starts_with("rr") {
        return false;
    }
    // Sufijo -or: «senyor», «color», «ordinadors».
    if (r == "r" || r == "rs") && nsil >= 2 {
        return false;
    }
    // Sufijo -dora, -sora, -tora: «impressora», «calculadores».
    if (r == "ra" || r == "res") && nsil >= 3 && antes.ends_with(['d', 't', 's']) {
        return false;
    }
    // Sufijo -osa, -oses, -osos: «famosa»; pero «proposa» es abierta.
    if matches!(r, "sa" | "ses" | "sos") && nsil >= 3 && !antes.ends_with('p') {
        return false;
    }
    // «bossa», «gossa»; «coix».
    if r.starts_with("ss") || r.starts_with("ix") {
        return false;
    }
    true
}

/// Opciones del conversor de una palabra.
#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Normal,
    /// Clítico: sin sílaba tónica, todas las vocales se reducen.
    Atona,
}

/// Convierte una palabra (o su reescritura) en segmentos.
fn convertir(w: &[char], modo: Modo, var: Variante, out: &mut Vec<Seg>) {
    let mut u = unidades(w, var);
    if u.is_empty() {
        return;
    }
    let con_tilde = w.iter().any(|&c| tiene_tilde(c));

    // --- Diptongos: la «i» y la «u» tras vocal o entre vocales son deslizadas.
    let n = u.len();
    let mut prev_nucleo = false;
    for i in 0..n {
        if u[i].voc == 0 {
            prev_nucleo = false;
            continue;
        }
        if u[i].voc == 1 || u[i].tilde || u[i].hiato {
            prev_nucleo = true;
            continue;
        }
        let sig_vocal = i + 1 < n && u[i + 1].voc != 0;
        if prev_nucleo || (i == 0 && sig_vocal && u[i].fon == Fon::I) {
            // «aire», «noia», «cauen»; «iode», «iogurt».
            u[i].fon = if u[i].fon == Fon::I { Fon::J } else { Fon::W };
            u[i].voc = 3;
            prev_nucleo = false;
        } else {
            prev_nucleo = true;
        }
    }
    let es_nucleo = |x: &Uni| x.voc == 1 || x.voc == 2;
    let idx: Vec<usize> = (0..n).filter(|&i| es_nucleo(&u[i])).collect();
    let nsil = idx.len();

    // --- Acento ---
    let mut tonica: Option<usize> = None;
    if modo == Modo::Normal && !idx.is_empty() {
        tonica = idx.iter().rev().find(|&&i| u[i].tilde).copied();
        if tonica.is_none() {
            let ult = idx[nsil - 1];
            let diptongo_final = u.get(ult + 1).map(|x| x.voc == 3).unwrap_or(false);
            // Lo que sigue en la escritura a la última vocal silábica.
            let cola: String =
                w.get(u[ult].pos + 1..).unwrap_or(&[]).iter().filter(|c| c.is_alphabetic()).flat_map(|c| c.to_lowercase()).collect();
            let llana = !diptongo_final
                && (cola.is_empty() || cola == "s" || (cola == "n" && matches!(u[ult].base, 'e' | 'i')));
            tonica = Some(if llana && nsil >= 2 { idx[nsil - 2] } else { ult });
        }
    }

    // --- Erre final: muda en infinitivos y en la mayoría de las agudas ---
    if let Some(k) = u.iter().position(|x| x.r_final) {
        let sin_s: &[char] = if w.last() == Some(&'s') { &w[..w.len() - 1] } else { w };
        let aguda = tonica.is_some() && tonica == idx.last().copied();
        // «curs», «univers», «dispers»: la ese es de la raíz, no de un plural.
        let de_raiz = w.last() == Some(&'s')
            && (termina(w, "curs")
                || ["vers", "univers", "divers", "advers", "invers", "convers", "revers", "envers", "anvers", "pervers", "travers", "transvers", "dispers", "immers", "submers"]
                    .iter()
                    .any(|r| w.iter().copied().eq(r.chars())));
        let muda = if tonica.is_none() || nsil <= 1 || de_raiz || var == Variante::Valencia {
            // El valenciano pronuncia siempre la erre final.
            false
        } else if aguda {
            // «anterior», «superior» sí suenan.
            !(termina(sin_s, "ior")
                || (termina(sin_s, "ur") && !termina(sin_s, "segur") && !termina(sin_s, "madur"))
                || ERRE_SUENA.binary_search(&sin_s.iter().collect::<String>().as_str()).is_ok())
        } else {
            // «córrer», «néixer», «témer», «vèncer», «plànyer».
            con_tilde
                && (termina(sin_s, "xer")
                    || termina(sin_s, "rrer")
                    || termina(sin_s, "mer")
                    || termina(sin_s, "cer")
                    || termina(sin_s, "nyer"))
        };
        if muda {
            u.remove(k);
        } else if tonica.is_some() {
            // La erre final que suena es vibrante: «mar», «cor», «amor»; en valenciano, simple.
            u[k].fon = if var == Variante::Valencia { Fon::R } else { Fon::Rr };
        }
    }
    // La erre final fijada por el diccionario («amoR») también es vibrante.
    if tonica.is_some() {
        let m = u.len();
        for k in 0..m {
            let final_abs = k + 1 == m || (k + 2 == m && u[m - 1].fon == Fon::S);
            if u[k].fon == Fon::R && final_abs && k > 0 && u[k - 1].voc != 0 {
                u[k].fon = Fon::Rr;
            }
        }
    }

    // --- Timbre de las tónicas y reducción de las átonas ---
    let n = u.len();
    for i in 0..n {
        if !es_nucleo(&u[i]) {
            continue;
        }
        let es_tonica = Some(i) == tonica;
        let base = u[i].base;
        if es_tonica || u[i].fijo || u[i].tilde {
            if base == 'e' || base == 'o' {
                let clase = match u[i].cal {
                    1 => timbre::CERRADA,
                    2 => timbre::ABIERTA,
                    3 => timbre::NEUTRA,
                    _ => {
                        let r: String = w.get(u[i].pos + 1..).unwrap_or(&[]).iter().collect();
                        let antes: String = w.get(..u[i].pos).unwrap_or(&[]).iter().collect();
                        let regla = if base == 'e' { e_abierta(&r, nsil) } else { o_abierta(&r, &antes, nsil) };
                        TIMBRES[var as usize].clase(w, u[i].pos, nsil, regla).unwrap_or(regla as u8)
                    }
                };
                u[i].fon = match (base, clase) {
                    // La neutra tónica de Mallorca: «seda», «ceba».
                    ('e', timbre::NEUTRA) => NEUTRA,
                    ('e', timbre::ABIERTA) => Fon::Ea,
                    ('e', _) => Fon::E,
                    (_, timbre::ABIERTA) => Fon::Oa,
                    _ => Fon::O,
                };
            }
            continue;
        }
        // Átona: reducción del catalán central. El valenciano no reduce y
        // el balear conserva la «o».
        if var == Variante::Valencia {
            continue;
        }
        let sig = u.get(i + 1).copied();
        match base {
            'a' => u[i].fon = NEUTRA,
            'e' => {
                // En hiato ante «a» u «o» se mantiene: «teatre», «àrea», «vídeo».
                let ante_a_o = sig.map(|s| (s.voc == 1 || s.voc == 2) && matches!(s.base, 'a' | 'o')).unwrap_or(false);
                u[i].fon = if ante_a_o { Fon::E } else { NEUTRA };
            }
            'o' => {
                // El diptongo átono «ou» conserva la o.
                let ante_w = sig.map(|s| s.voc == 3 && s.fon == Fon::W).unwrap_or(false);
                u[i].fon = if ante_w || var == Variante::Balear { Fon::O } else { Fon::U };
            }
            _ => {}
        }
    }

    // --- Ensordecimiento de las obstruyentes finales: «fred», «àrab», «mig» ---
    let mut k = n;
    while k > 0 {
        k -= 1;
        if u[k].voc != 0 {
            break;
        }
        u[k].fon = match u[k].fon {
            Fon::B => Fon::P,
            Fon::D => Fon::T,
            Fon::G => Fon::K,
            Fon::Z => Fon::S,
            Fon::Zh => Fon::Sh,
            Fon::Jh => Fon::Ch,
            Fon::Dz => Fon::Ts,
            Fon::V => Fon::F,
            otro => otro,
        };
    }

    // --- Oclusivas ante consonante sonora: «anècdota», «capgirar», «futbol», «tècnic» ---
    for i in 1..n.saturating_sub(1) {
        let nasal = matches!(u[i + 1].fon, Fon::M | Fon::N | Fon::Ny);
        if u[i - 1].voc == 0 || !(nasal || matches!(u[i + 1].fon, Fon::B | Fon::D | Fon::G | Fon::Z | Fon::Zh | Fon::Jh | Fon::V)) {
            continue;
        }
        u[i].fon = match u[i].fon {
            Fon::P => Fon::B,
            Fon::T => Fon::D,
            Fon::K if nasal => Fon::Ng,
            Fon::K => Fon::G,
            otro => otro,
        };
    }

    // --- Alófonos: b, d, g aproximantes; ele velarizada en coda ---
    for i in 0..n {
        if u[i].voc != 0 {
            continue;
        }
        let ant = if i > 0 { Some(u[i - 1]) } else { None };
        let sig = u.get(i + 1).copied();
        match u[i].fon {
            Fon::B | Fon::D | Fon::G => {
                let f = u[i].fon;
                let tras = match ant {
                    None => true,
                    Some(a) => {
                        matches!(
                            a.fon,
                            Fon::M | Fon::N | Fon::Ng | Fon::Ny | Fon::P | Fon::B | Fon::T | Fon::D | Fon::K | Fon::G
                                | Fon::Ch | Fon::Jh | Fon::Ts | Fon::Dz | Fon::F
                        ) || (f == Fon::D && matches!(a.fon, Fon::L | Fon::Lv | Fon::Ly))
                    }
                };
                // «poble», «possible», «regla», «segle»: oclusiva larga tras la tónica.
                let ante_l = f != Fon::D
                    && sig.map(|s| s.fon == Fon::L).unwrap_or(false)
                    && i > 0
                    && Some(i - 1) == tonica;
                // «exemple» [gz], «abdomen», «objecte»: oclusiva ante obstruyente.
                let ante_obstruyente = sig
                    .map(|s| {
                        s.voc == 0
                            && !matches!(
                                s.fon,
                                Fon::L | Fon::Lv | Fon::Ly | Fon::R | Fon::Rr | Fon::J | Fon::W | Fon::M | Fon::N | Fon::Ny
                            )
                    })
                    .unwrap_or(false);
                if ante_l && var != Variante::Valencia {
                    u[i].largo = true;
                }
                if !(tras || ante_l || ante_obstruyente) {
                    u[i].fon = match f {
                        Fon::B => Fon::Bv,
                        Fon::D => Fon::Dh,
                        _ => Fon::Gh,
                    };
                }
            }
            Fon::L if ELE_VELAR_EN_CODA && !u[i].largo => {
                let coda = match sig {
                    None => true,
                    Some(s) => s.voc == 0 && s.fon != Fon::L,
                };
                if coda && i > 0 {
                    u[i].fon = Fon::Lv;
                }
            }
            _ => {}
        }
    }

    for (i, x) in u.iter().enumerate() {
        let mut s = Seg::nuevo(x.fon);
        if Some(i) == tonica {
            s.acento = 1;
        }
        s.largo = x.largo;
        out.push(s);
    }
}

// ---------------------------------------------------------------------------
// Diccionario de excepciones: palabra → reescritura (véase la cabecera).
// Ordenado por la clave para la búsqueda binaria.
// ---------------------------------------------------------------------------
static EXCEPCIONES: &[(&str, &str)] = &[
    // DIC-INI
    ("antisocial", "antissocial"),
    ("apple", "àpEl"),
    ("aprendre", "apêndre"),
    ("aquest", "aquêt"),
    ("aquests", "aquêts"),
    ("arbre", "àbre"),
    ("backup", "bàcap"),
    ("bluetooth", "blútut"),
    ("bueno", "bwéno"),
    ("byte", "bàit"),
    ("celsius", "cèlsius"),
    ("chrome", "cróm"),
    ("clar", "clà"),
    ("comprendre", "compêndre"),
    ("contrasenya", "cÔntrassênya"),
    ("cookie", "cúqui"),
    ("copyright", "copiràit"),
    ("càncer", "cànceR"),
    ("dir", "dí"),
    ("dur", "dú"),
    ("email", "iméil"),
    ("facebook", "féisbuc"),
    ("fahrenheit", "fàrenAit"),
    ("fer", "fé"),
    ("firefox", "fàiafOX"),
    ("flor", "flò"),
    ("gigabyte", "gigabàit"),
    ("google", "gúguEl"),
    ("hacker", "HàkeR"),
    ("hardware", "HàrdwÈR"),
    ("hertz", "èrts"),
    ("ions", "ïóns"),
    ("iphone", "àifOn"),
    ("ió", "ïó"),
    ("jaws", "tjòs"),
    ("kilobyte", "quilobàit"),
    ("kilohertz", "quiloèrts"),
    ("linux", "línuX"),
    ("megabyte", "megabàit"),
    ("megahertz", "megaèrts"),
    ("mouse", "màus"),
    ("nvda", "éna vé dé à"),
    ("o", "Ô"),
    ("office", "òfis"),
    ("ok", "Okéi"),
    ("online", "Onlàin"),
    ("outlook", "àutluc"),
    ("parasol", "parassòl"),
    ("podcast", "pòdcast"),
    ("por", "põ"),
    ("prendre", "pêndre"),
    ("quilobyte", "quilobàit"),
    ("quilohertz", "quiloèrts"),
    ("quilowatt", "quilovàt"),
    ("router", "rúteR"),
    ("selfie", "sèlfi"),
    ("ser", "sẽ"),
    ("simplement", "símplemént"),
    ("smartphone", "esmàrtfOn"),
    ("software", "sòftwer"),
    ("spam", "espàm"),
    ("streaming", "estrímin"),
    ("terabyte", "terabàit"),
    ("tothom", "totòm"),
    ("twitter", "twíteR"),
    ("url", "ú érra éla"),
    ("usb", "ú éssa bé"),
    ("vinti", "vínti"),
    ("volt", "vòlT"),
    ("volts", "vòlTs"),
    ("watt", "vàt"),
    ("web", "wèb"),
    ("whatsapp", "wàtsap"),
    ("wifi", "wífi"),
    ("windows", "wíndOws"),
    ("word", "wòrd"),
    ("youtube", "iutúb"),
    ("ésser", "ésse"),
    // DIC-FIN
];

/// Busca una palabra en el diccionario; prueba también el singular.
fn buscar_excepcion(w: &[char]) -> Option<String> {
    let s: String = w.iter().collect();
    let directo = |clave: &str| -> Option<&'static str> {
        EXCEPCIONES.binary_search_by(|(k, _)| (*k).cmp(clave)).ok().map(|i| EXCEPCIONES[i].1)
    };
    if let Some(r) = directo(&s) {
        return Some(r.to_string());
    }
    if s.chars().count() < 4 {
        return None;
    }
    // Plural en -s: «homes», «errors», «eines».
    if let Some(base) = s.strip_suffix('s') {
        if let Some(r) = directo(base) {
            if !r.contains(' ') {
                return Some(format!("{r}s"));
            }
        }
        // Plural en -es de un femenino en -a: «dones», «lletres».
        if let Some(raiz) = base.strip_suffix('e') {
            if let Some(r) = directo(&format!("{raiz}a")) {
                if let Some(sin_a) = r.strip_suffix('a') {
                    return Some(format!("{sin_a}es"));
                }
            }
        }
    }
    None
}

/// Adverbios en -ment: la base conserva su timbre con acento secundario.
fn es_adverbio_ment(w: &[char]) -> bool {
    let n = w.len();
    if n < 8 || !termina(w, "ment") {
        return false;
    }
    let base = &w[..n - 4];
    if base.iter().any(|&c| tiene_tilde(c)) {
        return true;
    }
    ["al", "il", "ar", "or", "ent", "ant", "ble"].iter().any(|s| termina(base, s))
}

const ATONAS: &[&str] = &[
    "el", "la", "els", "les", "lo", "los", "un", "una", "uns", "unes", "de", "del", "dels", "a", "al", "als", "en",
    "amb", "per", "pel", "pels", "i", "o", "ni", "que", "si", "em", "et", "es", "ens", "us", "li", "hi", "ho", "me",
    "te", "se", "ne", "des",
];

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "a", "amb", "contra", "de", "des", "doncs", "en", "entre", "fins", "i", "o", "per", "però", "segons", "sense",
    "sobre",
];

const INTERROGATIVAS: &[&str] = &[
    "què", "qui", "com", "quan", "on", "quin", "quina", "quins", "quines", "quant", "quanta", "quants", "quantes",
];

const UNITATS: [&str; 20] = [
    "zero", "u", "dos", "tres", "quatre", "cinc", "sis", "set", "vuit", "nou", "deu", "onze", "dotze", "tretze",
    "catorze", "quinze", "setze", "disset", "divuit", "dinou",
];
const DESENES: [&str; 10] =
    ["", "", "vint", "trenta", "quaranta", "cinquanta", "seixanta", "setanta", "vuitanta", "noranta"];

#[derive(Clone, Copy, PartialEq)]
enum Genero {
    /// «u», «vint-i-u»: el número dicho solo.
    Pleno,
    /// «un», «vint-i-un»: ante un nombre masculino, «mil» o «milions».
    Apocope,
    /// «una», «dues», «dues-centes».
    Femenino,
}

fn unidad(n: usize, g: Genero) -> &'static str {
    match (n, g) {
        (1, Genero::Apocope) => "un",
        (1, Genero::Femenino) => "una",
        (2, Genero::Femenino) => "dues",
        _ => UNITATS.get(n).copied().unwrap_or(""),
    }
}

fn hasta_99(n: usize, g: Genero, s: &mut String) {
    if n < 20 {
        s.push_str(unidad(n, g));
        return;
    }
    let d = n / 10;
    let r = n % 10;
    if d == 2 {
        if r == 0 {
            s.push_str("vint");
        } else {
            // Se escribe «vint-i-u», pero la t enlaza con la «i»: [ˌbintiˈu].
            // Por eso se entrega la forma hablada «vinti», que el diccionario
            // acentúa en la primera sílaba. El punto alto dice que todo es una
            // palabra (véase `Catalan::fonemas`).
            s.push_str("vinti·");
            s.push_str(unidad(r, g));
        }
        return;
    }
    s.push_str(DESENES[d]);
    if r > 0 {
        s.push('·');
        s.push_str(unidad(r, g));
    }
}

fn hasta_999(n: u64, g: Genero, s: &mut String) {
    let c = (n / 100) as usize;
    let r = (n % 100) as usize;
    if c == 1 {
        s.push_str("cent");
    } else if c > 1 {
        if g == Genero::Femenino {
            s.push_str(unidad(c, Genero::Femenino));
            s.push_str("·centes");
        } else {
            s.push_str(unidad(c, Genero::Pleno));
            s.push_str("·cents");
        }
    }
    if r > 0 {
        if c > 0 {
            s.push(' ');
        }
        hasta_99(r, g, s);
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

fn cardinal_ca(n: u64, g: Genero) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let mut s = String::new();
    const MILIO: u64 = 1_000_000;
    const BILIO: u64 = 1_000_000_000_000;
    const TRILIO: u64 = 1_000_000_000_000_000_000;
    let mut resto = n;
    for (valor, uno, varios) in
        [(TRILIO, "un trilió", "trilions"), (BILIO, "un bilió", "bilions"), (MILIO, "un milió", "milions")]
    {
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

fn ordinal_ca(n: u64, femenino: bool) -> Option<String> {
    if n == 0 || n > 999_999 {
        return None;
    }
    let simple = match (n, femenino) {
        (1, false) => "primer",
        (1, true) => "primera",
        (2, false) => "segon",
        (2, true) => "segona",
        (3, false) => "tercer",
        (3, true) => "tercera",
        (4, false) => "quart",
        (4, true) => "quarta",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    // Del cinco en adelante: cardinal + -è / -ena («cinquè», «vint-i-unè»).
    let c = cardinal_ca(n, Genero::Pleno);
    let corte = c.char_indices().rfind(|(_, x)| matches!(x, ' ' | '·')).map_or(0, |(k, x)| k + x.len_utf8());
    let (cabeza, ultima) = c.split_at(corte);
    let raiz: String = match ultima {
        "u" => "un".to_string(),
        "quatre" => "quatr".to_string(),
        "cinc" => "cinqu".to_string(),
        "nou" => "nov".to_string(),
        "deu" => "des".to_string(),
        "dinou" => "dinov".to_string(),
        "cents" => "cent".to_string(),
        "milió" | "milions" => "milion".to_string(),
        x if x.ends_with('e') || x.ends_with('a') => x[..x.len() - 1].to_string(),
        x => x.to_string(),
    };
    Some(format!("{cabeza}{raiz}{}", if femenino { "ena" } else { "è" }))
}

const MESOS: [&str; 12] = [
    "de gener", "de febrer", "de març", "d'abril", "de maig", "de juny", "de juliol", "d'agost", "de setembre",
    "d'octubre", "de novembre", "de desembre",
];

fn letra_ca(c: char) -> Option<String> {
    // Las vocales llevan tilde para que no se confundan con las palabras
    // átonas «a», «i», «o» y conserven su timbre pleno.
    let simple = match c {
        'a' => "à",
        'b' => "bé",
        'c' => "cé",
        'd' => "dé",
        'e' => "é",
        'f' => "èfa",
        'g' => "gé",
        'h' => "hac",
        'i' => "í",
        'j' => "jòta",
        'k' => "cà",
        'l' => "èla",
        'm' => "èma",
        'n' => "èna",
        'ñ' => "ènya",
        'o' => "ó",
        'p' => "pé",
        'q' => "cú",
        'r' => "èrra",
        's' => "èssa",
        't' => "té",
        'u' => "ú",
        'v' => "vé bàixa",
        'w' => "vé dóble",
        'x' => "ics",
        'y' => "í grèga",
        'z' => "zèta",
        'ç' => "cé trencada",
        'ß' => "èssa alemanya",
        'æ' => "à é",
        'œ' => "ó é",
        'ø' => "ó barrada",
        'å' => "à amb anell",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = letra_ca(base)?;
    let m = match marca {
        1 => "amb accent tancat",
        2 => "amb accent obert",
        3 => "amb circumflex",
        4 => "amb dièresi",
        5 => "amb titlla",
        6 => "trencada",
        7 => "amb anell",
        8 => "amb caron",
        _ => crate::tipografia::nombre_marca("ca", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

/// Formas valencianas de los numerales: «huit», «dèsset», «díhuit», «dènou».
fn numeral_valenciano(s: &str) -> String {
    s.replace("divuit", "díhuit").replace("vuit", "huit").replace("disset", "dèsset").replace("dinou", "dènou")
}

/// El acento de estos sonidos pasa a secundario.
fn debilitar(segs: &mut [Seg]) {
    for s in segs.iter_mut().filter(|s| s.acento == 1) {
        s.acento = 2;
    }
}

/// Une las dos partes de un numeral compuesto: [`ini`, `corte`) y lo que sigue.
/// «Trenta-quatre» [ˌtɾɛntəˈkwatɾə], «dos-cents» [ˌdoˈsens], «cinc-cents» [ˌsiŋˈsens].
fn unir_numeral(var: Variante, segs: &mut Vec<Seg>, ini: usize, mut corte: usize) {
    debilitar(&mut segs[ini..corte]);
    segs[corte].ini_palabra = false;
    // «Vint-i-una»: aquí «una» no es un artículo, lleva el acento.
    if !segs[corte..].iter().any(|s| s.acento == 1) {
        if let Some(s) = segs[corte..].iter_mut().find(|s| s.fon.es_vocal()) {
            s.acento = 1;
        }
    }
    if segs[corte].fon == Fon::S && corte > ini + 1 {
        let ng = segs[corte - 2].fon == Fon::Ng;
        if segs[corte - 1].fon == Fon::S || segs[corte - 1].fon == Fon::K && ng {
            segs.remove(corte - 1);
            corte -= 1;
        }
    }
    consonantes_en_contacto(var, "", segs, corte);
}

/// ¿Es una vocal neutra sin acento?
fn neutra_atona(s: &Seg) -> bool {
    s.fon == NEUTRA && s.acento == 0
}

/// Vocales en contacto entre dos palabras; `ini` es donde empieza la anterior.
/// Devuelve dónde empieza ahora la actual: el final si se ha fundido con la otra.
fn vocales_en_contacto(v: &Vecinas, segs: &mut Vec<Seg>, ini: usize, inicio: usize) -> usize {
    let (ant, pri) = (segs[inicio - 1], segs[inicio]);
    let (debil, sola) = (matches!(v.actual, "i" | "hi" | "ho" | "us") && pri.acento == 0, v.actual.chars().count() < 2);
    let glide = |f: Fon| if f == Fon::I { Fon::J } else { Fon::W };
    // «Hi ha» [ja], «n'hi ha» [nja]: una sola sílaba.
    if (v.anterior == "hi" || v.anterior.ends_with("'hi")) && ant.fon == Fon::I && pri.fon.es_vocal() {
        let haver = ["ha", "he", "hi"].iter().any(|p| v.actual.starts_with(p));
        if haver || ini + 1 == inicio && (ini == 0 || segs[ini - 1].fon.es_silencio()) {
            segs[inicio - 1].fon = Fon::J;
            return ini;
        }
    }
    // «I ara» [ˈjaɾə], «ho era» [ˈweɾə]: al empezar la frase, ante vocal.
    if matches!(v.anterior, "i" | "ho") && ini == 0 && inicio == 1 && matches!(ant.fon, Fon::I | Fon::U) && ant.acento == 0 && pri.fon.es_vocal() && pri.fon != ant.fon {
        segs[0].fon = glide(ant.fon);
        return 0;
    }
    if !ant.fon.es_vocal() || !pri.fon.es_vocal() {
        return inicio;
    }
    // «Lluna i» [ˈʎunəj], «no ho» [now], «que us» [kəws]: se apoya en la vocal anterior.
    if debil && ant.fon != if pri.fon == Fon::O { Fon::U } else { pri.fon } {
        segs[inicio].fon = glide(pri.fon);
        for s in &mut segs[inicio..] {
            s.ini_palabra = false;
        }
        return segs.len();
    }
    // Neutras: «que ara» [ˈkaɾə], «una altra» [uˈnaltɾə], «ja està» [ʒaˈsta].
    if neutra_atona(&ant) && matches!(pri.fon, Fon::A | NEUTRA) && !sola && inicio > ini + 1 {
        segs.remove(inicio - 1);
        return inicio - 1;
    }
    let pronombre = matches!(v.anterior, "no" | "si" | "jo" | "tu" | "qui" | "què") && matches!(v.actual, "em" | "et" | "es" | "ens" | "el" | "els");
    if neutra_atona(&pri) && (ant.fon == Fon::A || pronombre) && !sola {
        segs.remove(inicio);
        // «No em» [nom], «ja el» [ʒal]: sin vocal propia, es parte de la anterior.
        if !segs[inicio..].iter().any(|s| s.fon.es_nucleo()) {
            return segs.len();
        }
    }
    inicio
}

/// Consonantes en contacto entre la palabra anterior y la que empieza en `inicio`.
/// Las sibilantes finales se hacen sonoras ante vocal y ante consonante sonora
/// («els amics», «mateix any»); las oclusivas, solo ante consonante («cap de
/// setmana»); la ene toma el lugar de lo que sigue y «b, d, g» se aflojan.
/// Con `anterior` vacía son partes de una misma palabra.
fn consonantes_en_contacto(var: Variante, anterior: &str, segs: &mut Vec<Seg>, mut inicio: usize) -> usize {
    let (ant, pri) = (segs[inicio - 1].fon, segs[inicio].fon);
    let vocal = pri.es_vocal() || matches!(pri, Fon::J | Fon::W);
    let sonora = matches!(
        pri,
        Fon::B | Fon::Bv | Fon::D | Fon::Dh | Fon::G | Fon::Gh | Fon::V | Fon::Z | Fon::Zh | Fon::Jh | Fon::Dz | Fon::M | Fon::N
            | Fon::Ny | Fon::L | Fon::Ly | Fon::R | Fon::Rr
    );
    let sibilante = match ant {
        Fon::S => anterior.is_empty() || anterior.ends_with(['s', 'ç', 'z', 'x']),
        Fon::Sh => anterior.ends_with('x'),
        Fon::Ch => anterior.ends_with(['g', 'x']),
        _ => false,
    };
    if sibilante {
        // «Dos sistemes», «els xiquets», «els joves»: queda la segunda.
        if ant == Fon::S && matches!(pri, Fon::S | Fon::Z | Fon::Sh | Fon::Zh) && inicio > 1 {
            segs.remove(inicio - 1);
            if sonora {
                let f = segs[inicio - 2].fon;
                segs[inicio - 2].fon = sonorizar(f);
            }
            return inicio - 1;
        }
        if vocal || sonora {
            segs[inicio - 1].fon = match ant {
                Fon::S => Fon::Z,
                Fon::Sh => Fon::Zh,
                _ => Fon::Jh,
            };
            // «Tots els» [ˈtodzəls], «caps a» [ˈkabzə].
            if ant == Fon::S && inicio > 1 {
                let f = segs[inicio - 2].fon;
                segs[inicio - 2].fon = sonorizar(f);
            }
        }
    }
    match ant {
        // «Tinc por», «cinc dies»: la ca solo se oye ante vocal o pausa.
        Fon::K if !vocal && var != Variante::Valencia && inicio > 2 && segs[inicio - 2].fon == Fon::Ng => {
            segs.remove(inicio - 1);
            inicio -= 1;
        }
        Fon::P | Fon::T | Fon::K if sonora => segs[inicio - 1].fon = sonorizar(ant),
        Fon::N => {
            segs[inicio - 1].fon = match pri {
                Fon::P | Fon::B | Fon::M | Fon::F | Fon::V => Fon::M,
                Fon::K | Fon::G => Fon::Ng,
                Fon::Ly | Fon::Ny | Fon::Sh | Fon::Zh | Fon::Ch | Fon::Jh => Fon::Ny,
                _ => Fon::N,
            }
        }
        // La erre que suena es vibrante ante pausa y consonante, simple ante vocal: «mar enllà».
        Fon::Rr if vocal && anterior.ends_with('r') => segs[inicio - 1].fon = Fon::R,
        _ => {}
    }
    // Dos oclusivas iguales son una larga: «set dies», «cap pare».
    if segs[inicio - 1].fon == pri && matches!(pri, Fon::P | Fon::T | Fon::K | Fon::B | Fon::D | Fon::G) && inicio > 1 {
        segs.remove(inicio - 1);
        inicio -= 1;
        segs[inicio].largo = true;
        return inicio;
    }
    let ant = segs[inicio - 1].fon;
    let suave = ant.es_vocal() || matches!(ant, Fon::J | Fon::W | Fon::R | Fon::Rr | Fon::S | Fon::Z | Fon::Sh | Fon::Zh);
    match pri {
        Fon::B if suave || ant == Fon::L => segs[inicio].fon = Fon::Bv,
        Fon::D if suave => segs[inicio].fon = Fon::Dh,
        Fon::G if suave || ant == Fon::L => segs[inicio].fon = Fon::Gh,
        _ => {}
    }
    inicio
}

fn sonorizar(f: Fon) -> Fon {
    match f {
        Fon::P => Fon::B,
        Fon::T => Fon::D,
        Fon::K => Fon::G,
        otro => otro,
    }
}

impl Catalan {
    /// Variante dialectal.
    pub fn variante(&self) -> Variante {
        self.var
    }

    /// Cardinal en la forma propia de la variante.
    fn card(&self, n: u64, g: Genero) -> String {
        let s = cardinal_ca(n, g);
        if self.var == Variante::Valencia {
            numeral_valenciano(&s)
        } else {
            s
        }
    }

    /// Nombre de una letra: en valenciano «efe», «ele», «erre», «esse».
    fn nombre_letra(&self, c: char) -> Option<String> {
        let mut s = letra_ca(c)?;
        if self.var == Variante::Valencia && s.starts_with('è') && s.ends_with('a') && !s.contains(' ') {
            s.pop();
            s.push('e');
        }
        Some(s)
    }

    /// Reescritura del diccionario adaptada a la variante. El diccionario
    /// recoge la pronunciación central; en valenciano se repone la erre
    /// final muda («calor» → «calóR») y no valen las formas que pierden
    /// consonantes («aquest», «arbre»).
    fn excepcion(&self, w: &[char]) -> Option<String> {
        let r: String = buscar_excepcion(w)?.chars().map(|c| marca(c, self.var)).collect();
        if self.var != Variante::Valencia {
            return Some(r);
        }
        let palabra: String = w.iter().collect();
        match palabra.as_str() {
            "aquest" => return Some("aquést".to_string()),
            "aquests" => return Some("aquésts".to_string()),
            "arbre" | "arbres" => return None,
            _ => {}
        }
        if r.contains(' ') {
            return Some(r);
        }
        let (clave, plural) = match palabra.strip_suffix('s') {
            Some(c) if c.ends_with('r') => (c, true),
            _ => (palabra.as_str(), false),
        };
        if clave.ends_with('r') {
            let cuerpo = if plural { r.strip_suffix('s').unwrap_or(&r) } else { r.as_str() };
            if !cuerpo.ends_with(['r', 'R']) {
                return Some(format!("{cuerpo}R{}", if plural { "s" } else { "" }));
            }
        }
        Some(r)
    }

    /// Dice una palabra por los nombres de sus letras.
    fn deletrear(&self, w: &[char], out: &mut Vec<Seg>) {
        for &c in w {
            if let Some(nombre) = self.nombre_letra(c) {
                for parte in nombre.split(' ') {
                    let antes = out.len();
                    let p: Vec<char> = parte.chars().collect();
                    self.base(&p, out);
                    if antes > 0 {
                        if let Some(s) = out.get_mut(antes) {
                            s.ini_palabra = true;
                        }
                    }
                }
            }
        }
    }

    /// Palabra sin apóstrofos ni guiones.
    fn base(&self, w: &[char], out: &mut Vec<Seg>) {
        if w.is_empty() {
            return;
        }
        let hay_vocal = w.iter().any(|&c| es_vocal_letra(c) || c == 'y');
        if !hay_vocal {
            // Una consonante suelta se dice por su nombre; las siglas en
            // minúscula («pdf», «html») se deletrean.
            if w.iter().any(|&c| letra_ca(c).is_some()) {
                self.deletrear(w, out);
            }
            return;
        }
        if let Some(r) = self.excepcion(w) {
            for (k, parte) in r.split(' ').enumerate() {
                let antes = out.len();
                let p: Vec<char> = parte.chars().collect();
                convertir(&p, Modo::Normal, self.var, out);
                if k > 0 {
                    if let Some(s) = out.get_mut(antes) {
                        s.ini_palabra = true;
                    }
                }
            }
            return;
        }
        let palabra: String = w.iter().collect();
        if ATONAS.contains(&palabra.as_str()) {
            convertir(w, Modo::Atona, self.var, out);
            return;
        }
        if es_adverbio_ment(w) {
            let antes = out.len();
            self.base(&w[..w.len() - 4], out);
            for s in out[antes..].iter_mut() {
                if s.acento == 1 {
                    s.acento = 2;
                }
            }
            let ment: Vec<char> = "ment".chars().collect();
            convertir(&ment, Modo::Normal, self.var, out);
            return;
        }
        convertir(w, Modo::Normal, self.var, out);
    }

    /// Pronombre unido con guion a un verbo: «fer-ho» [ˈfeɾu], «dir-li» [ˈdirli],
    /// «fent-ho» [ˈfentu], «porta-hi» [ˈpɔrtəj]. Es parte de la misma palabra.
    fn pronombre(&self, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        for s in &mut segs[inicio..] {
            s.acento = 0;
        }
        let (ant, pri) = (segs[inicio - 1].fon, segs[inicio].fon);
        // Ante el pronombre reaparecen la erre del infinitivo y la te del gerundio.
        let vuelve = if v.anterior.ends_with('r') && !matches!(ant, Fon::R | Fon::Rr) {
            Some(if pri.es_vocal() { Fon::R } else { Fon::Rr })
        } else if v.anterior.ends_with("nt") && ant == Fon::N && pri.es_vocal() {
            Some(Fon::T)
        } else {
            None
        };
        if let Some(f) = vuelve {
            segs.insert(inicio, Seg::nuevo(f));
        } else if ant.es_vocal() && ant != if pri == Fon::O { Fon::U } else { pri } && matches!(v.actual, "hi" | "ho" | "us") {
            segs[inicio].fon = if pri == Fon::I { Fon::J } else { Fon::W };
        } else {
            consonantes_en_contacto(self.var, v.anterior, segs, inicio);
        }
        segs.len()
    }

    /// ¿Es un clítico o una combinación de clíticos con apóstrofo?
    fn es_atona(palabra: &str) -> bool {
        if ATONAS.contains(&palabra) {
            return true;
        }
        if !palabra.contains('\'') {
            return false;
        }
        palabra
            .split('\'')
            .filter(|p| !p.is_empty())
            .all(|p| ATONAS.contains(&p) || matches!(p, "l" | "d" | "s" | "n" | "m" | "t" | "ls" | "ns"))
    }
}

impl Idioma for Catalan {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    fn rasgos(&self) -> Rasgos {
        // Sin aspiración y con ritmo silábico; la reducción vocálica ya la
        // hacen las reglas, no el ritmo.
        // La «t», la «c» y la «p» finales («dit», «sac») se sueltan con un soplo breve.
        Rasgos { tonos: Some(&TONOS), plantillas: Some(&PLANTILLAS), colas: crate::colas::de("ca-ES"), soplo_final: 50.0, soplo_suave: true, explosion_minima: 5.0, ..Rasgos::default() }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        super::emojis_ca()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        let w: Vec<char> = palabra
            .chars()
            .flat_map(|c| c.to_lowercase())
            .map(|c| if c == '’' || c == 'ʼ' { '\'' } else { c })
            .filter(|&c| c.is_alphabetic() || c == '\'' || c == '·' || c == '-')
            .collect();
        if w.is_empty() {
            return;
        }
        // «Trenta·quatre», «dos·cents»: numerales de una sola palabra.
        let corta = |k: usize| w[k] == '·' && !(k > 0 && w[k - 1] == 'l' && w.get(k + 1) == Some(&'l'));
        if let Some(k) = (0..w.len()).rev().find(|&k| corta(k)) {
            let ini = out.len();
            self.fonemas(&w[..k].iter().collect::<String>(), out);
            let corte = out.len();
            self.fonemas(&w[k + 1..].iter().collect::<String>(), out);
            if ini < corte && corte < out.len() {
                unir_numeral(self.var, out, ini, corte);
            }
            return;
        }
        // Guiones interiores: cada parte es una palabra («dona-me-la»).
        if w.contains(&'-') {
            let inicio = out.len();
            for parte in w.split(|&c| c == '-').filter(|p| !p.is_empty()) {
                let antes = out.len();
                let p: String = parte.iter().collect();
                self.fonemas(&p, out);
                if antes > inicio {
                    if let Some(s) = out.get_mut(antes) {
                        s.ini_palabra = true;
                    }
                }
                if Self::es_atona(&p) {
                    for s in out[antes..].iter_mut() {
                        s.acento = 0;
                        s.contenido = false;
                    }
                }
            }
            return;
        }
        // Apóstrofos: «l'home», «d'aigua», «porta'l», «n'hi».
        let partes: Vec<&[char]> = w.split(|&c| c == '\'').filter(|p| !p.is_empty()).collect();
        if partes.is_empty() {
            return;
        }
        let mut ini = 0;
        let mut fin = partes.len();
        let mut procliticos: Vec<Fon> = Vec::new();
        while ini + 1 < fin && partes[ini].len() == 1 {
            let f = match partes[ini][0] {
                'l' => Fon::L,
                'd' => Fon::D,
                's' => Fon::S,
                'n' => Fon::N,
                'm' => Fon::M,
                't' => Fon::T,
                _ => break,
            };
            procliticos.push(f);
            ini += 1;
        }
        let mut encliticos: &[Fon] = &[];
        if fin - ini >= 2 {
            let ult: String = partes[fin - 1].iter().collect();
            let e: &[Fon] = match ult.as_str() {
                "l" => &[Fon::L],
                "n" => &[Fon::N],
                "s" => &[Fon::S],
                "m" => &[Fon::M],
                "t" => &[Fon::T],
                "ns" => &[Fon::N, Fon::S],
                "ls" => &[Fon::L, Fon::S],
                _ => &[],
            };
            if !e.is_empty() {
                encliticos = e;
                fin -= 1;
            }
        }
        let nucleo: Vec<char> = partes[ini..fin].concat();
        for f in procliticos {
            out.push(Seg::nuevo(f));
        }
        self.base(&nucleo, out);
        for &f in encliticos {
            out.push(Seg::nuevo(f));
        }
    }

    fn enlace(&self, anterior: &str, actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        let v = Vecinas { previa: "", anterior, actual, guion: false, tras_guion: false, abre: false };
        self.enlazar_vecinas(&v, segs, inicio)
    }

    /// Enlaces entre las palabras de una frase. Primero los numerales y los
    /// pronombres unidos con guion («vint-i-dos», «fer-ho»), luego las vocales en
    /// contacto y al final las consonantes.
    fn enlazar_vecinas(&self, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        // Un punto detrás: es otro elemento de una lista de letras o cifras.
        if inicio == 0 || inicio >= segs.len() || v.anterior.ends_with('.') || segs[inicio - 1].fon.es_silencio() || segs[inicio].fon.es_silencio() {
            return inicio;
        }
        let ini = segs[..inicio].iter().rposition(|s| s.ini_palabra).unwrap_or(0);
        if v.guion {
            if v.anterior == "vint" && v.actual == "i" {
                if segs[inicio - 1].fon == Fon::N {
                    segs.insert(inicio, Seg::nuevo(Fon::T));
                }
                debilitar(&mut segs[ini..]);
                return segs.len();
            }
            let numeral = (v.previa == "vint" && v.anterior == "i")
                || DESENES[3..].contains(&v.anterior)
                || (v.actual.starts_with("cent") && (v.anterior == "dues" || v.anterior == "huit" || UNITATS.contains(&v.anterior)));
            if numeral {
                unir_numeral(self.var, segs, ini, inicio);
                return ini;
            }
            if Self::es_atona(v.actual) || matches!(v.actual, "nos" | "vos") {
                return self.pronombre(v, segs, inicio);
            }
        }
        match v.anterior {
            // «Sant Andreu», «cent anys»: la te suena ante vocal, y «sant» se apoya en el nombre.
            "sant" => {
                debilitar(&mut segs[ini..inicio]);
                if segs[inicio].fon.es_vocal() && segs[inicio - 1].fon == Fon::N {
                    segs.insert(inicio, Seg::nuevo(Fon::T));
                    return inicio + 1;
                }
            }
            "cent" | "vint" if matches!(v.actual, "anys" | "homes" | "hores") && segs[inicio - 1].fon == Fon::N => {
                segs.insert(inicio, Seg::nuevo(Fon::T));
                return inicio + 1;
            }
            "amb" if segs[inicio - 1].fon == Fon::M && segs[inicio].fon.es_vocal() => {
                let mut b = Seg::nuevo(Fon::B);
                b.contenido = false;
                segs.insert(inicio, b);
                return inicio + 1;
            }
            _ => {}
        }
        let inicio = vocales_en_contacto(v, segs, ini, inicio);
        if inicio == 0 || inicio >= segs.len() {
            return inicio;
        }
        consonantes_en_contacto(self.var, v.anterior, segs, inicio)
    }

    fn clases(&self) -> Option<&'static Clases> {
        Some(&CLASES)
    }

    fn clase_tonal(&self, palabra: &str) -> u8 {
        CLASES.equivale(palabra).map_or(0, super::es::clase_tonal_es)
    }

    fn atona(&self, palabra: &str) -> bool {
        Self::es_atona(palabra)
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        // «Que vens?»: también baja, menos en valenciano, donde no se dice así.
        INTERROGATIVAS.contains(&palabra) || palabra == "que" && self.var != Variante::Valencia
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    fn cardinal(&self, n: u64, femenino: bool) -> String {
        self.card(n, if femenino { Genero::Femenino } else { Genero::Pleno })
    }

    fn genero_tras_numero(&self, palabra: &str) -> Option<bool> {
        crate::genero::catalan(palabra)
    }

    /// «Dos i mig», «tres i un quart».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        let parte = match (a, b) {
            (1, 2) => "mig",
            (1, 3) => "un terç",
            (2, 3) => "dos terços",
            (1, 4) => "un quart",
            (3, 4) => "tres quarts",
            _ => return None,
        };
        Some(format!("{} i {parte}", self.card(entero?, Genero::Pleno)))
    }

    fn cardinal_ante(&self, n: u64, femenino: bool) -> String {
        self.card(n, if femenino { Genero::Femenino } else { Genero::Apocope })
    }

    fn ordinal(&self, n: u64, femenino: bool) -> Option<String> {
        let o = ordinal_ca(n, femenino)?;
        if self.var == Variante::Valencia {
            // «huité», «cinqué»: con «é» cerrada.
            let o = numeral_valenciano(&o);
            return Some(match o.strip_suffix('è') {
                Some(raiz) => format!("{raiz}é"),
                None => o,
            });
        }
        Some(o)
    }

    fn sufijo_ordinal(&self, resto: &[char]) -> Option<(usize, bool)> {
        match resto {
            ['º', ..] => Some((1, false)),
            ['ª', ..] => Some((1, true)),
            ['.', 'º', ..] => Some((2, false)),
            ['.', 'ª', ..] => Some((2, true)),
            // «1rs», «2ns», «4ts», «1er», «2on».
            ['r' | 'n' | 't', 's', ..] | ['e', 'r', ..] | ['o', 'n', ..] => Some((2, false)),
            // «1es», «5ena».
            ['e', 's', ..] => Some((2, true)),
            ['e', 'n', 'a', ..] => Some((3, true)),
            // «1r», «2n», «3r», «4t», «5è».
            ['r' | 'n' | 't' | 'è' | 'é', ..] => Some((1, false)),
            // «1a», «2a».
            ['a', ..] => Some((1, true)),
            _ => None,
        }
    }

    fn letra(&self, c: char) -> Option<String> {
        self.nombre_letra(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "punt",
            ',' => "coma",
            ';' => "punt i coma",
            ':' => "dos punts",
            '-' => "guionet",
            '_' => "guió baix",
            '/' => "barra",
            '\\' => "barra inversa",
            '|' => "barra vertical",
            '(' => "obre parèntesi",
            ')' => "tanca parèntesi",
            '[' => "obre claudàtor",
            ']' => "tanca claudàtor",
            '{' => "obre clau",
            '}' => "tanca clau",
            '<' => "menor que",
            '>' => "major que",
            '=' => "igual",
            '+' => "més",
            '*' => "asterisc",
            '#' => "coixinet",
            '%' => "per cent",
            '‰' => "per mil",
            '$' => "dòlar",
            '€' => "euro",
            '£' => "lliura",
            '¥' => "ien",
            '¢' => "centau",
            '&' => "i comercial",
            '@' => "arrova",
            '!' => "exclamació",
            '¡' => "obre exclamació",
            '?' => "interrogació",
            '¿' => "obre interrogació",
            '"' => "cometes",
            '\'' => "apòstrof",
            '`' => "accent obert",
            '´' => "accent tancat",
            '^' => "circumflex",
            '~' => "titlla",
            '¨' => "dièresi",
            '°' => "graus",
            'º' => "ordinal masculí",
            'ª' => "ordinal femení",
            '×' => "per",
            '÷' => "dividit per",
            '±' => "més menys",
            '−' => "menys",
            '½' => "un mig",
            '¼' => "un quart",
            '¾' => "tres quarts",
            '²' => "al quadrat",
            '³' => "al cub",
            '¹' => "superíndex u",
            '…' => "punts suspensius",
            '—' => "guió llarg",
            '–' => "guió mitjà",
            '•' => "pic",
            // El punt volat de «col·legi» llega aquí porque el normalizador
            // común parte la palabra por él. Se devuelve un nombre vacío para
            // que «col·legi» no se lea «col, punt volat, legi». Si el
            // normalizador llega a aceptar «·» dentro de las palabras, aquí
            // debe ponerse «punt volat».
            '·' => "punt volat",
            '§' => "secció",
            '¶' => "paràgraf",
            '©' => "copyright",
            '®' => "registrat",
            '™' => "marca comercial",
            'µ' => "micro",
            '«' => "obre cometes baixes",
            '»' => "tanca cometes baixes",
            '“' => "obre cometes",
            '”' => "tanca cometes",
            '‘' => "obre cometa simple",
            '’' => "tanca cometa simple",
            '←' => "fletxa esquerra",
            '→' => "fletxa dreta",
            '↑' => "fletxa amunt",
            '↓' => "fletxa avall",
            '↔' => "fletxa esquerra i dreta",
            '⇒' => "implica",
            '✓' | '✔' => "marca de verificació",
            '✗' | '✘' => "marca de creu",
            '≠' => "diferent de",
            '≤' => "menor o igual que",
            '≥' => "major o igual que",
            '≈' => "aproximadament igual a",
            '∞' => "infinit",
            '√' => "arrel quadrada",
            'π' => "pi",
            '¬' => "negació",
            '¦' => "barra partida",
            '†' => "creu",
            '‡' => "creu doble",
            '★' => "estrella negra",
            '☆' => "estrella blanca",
            '■' => "quadrat negre",
            '□' => "quadrat blanc",
            '●' => "cercle negre",
            '○' => "cercle blanc",
            '▲' => "triangle negre",
            '▼' => "triangle negre invertit",
            '♪' => "nota musical",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "sr" => "senyor",
            "sra" => "senyora",
            "srta" => "senyoreta",
            "srs" => "senyors",
            "sres" => "senyores",
            "dr" => "doctor",
            "dra" => "doctora",
            "vè" => "vostè",
            "etc" => "etcètera",
            "pàg" | "pag" => "pàgina",
            "pàgs" | "pags" | "pp" => "pàgines",
            "núm" | "num" => "número",
            "tel" | "telèf" => "telèfon",
            "av" | "avda" => "avinguda",
            "pl" => "plaça",
            "pg" => "passeig",
            "ctra" => "carretera",
            "ex" => "exemple",
            "aprox" => "aproximadament",
            "màx" => "màxim",
            "mín" => "mínim",
            "prof" => "professor",
            "profa" => "professora",
            "art" => "article",
            "cap" => "capítol",
            "vol" => "volum",
            "dept" => "departament",
            "esq" => "esquerra",
            "dta" => "dreta",
            "admin" => "administració",
            "cia" => "companyia",
            "ref" => "referència",
            "apt" => "apartat",
            "gral" => "general",
            "st" => "sant",
            "sta" => "santa",
            "fig" => "figura",
            "ed" => "edició",
            "vs" => "versus",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let mut s = format!("{} {}", self.card(dia as u64, Genero::Pleno), MESOS[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push_str(" de ");
            s.push_str(&self.card(a as u64, Genero::Pleno));
        }
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        // Sistema simple: «les deu i trenta», «la una». El artículo sobra si ya
        // está escrito.
        let mut t = format!("{} {}", if h == 1 { "la" } else { "les" }, self.card(h as u64, Genero::Femenino));
        if m == 1 {
            t.push_str(" i un minut");
        } else if m > 0 {
            t.push_str(" i ");
            t.push_str(&self.card(m as u64, Genero::Pleno));
        }
        if let Some(sg) = s {
            t.push_str(" i ");
            t.push_str(&self.card(sg as u64, Genero::Apocope));
            t.push_str(if sg == 1 { " segon" } else { " segons" });
        }
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (uno, varios, fem, cent, cents) = match simbolo {
            '€' => ("euro", "euros", false, "cèntim", "cèntims"),
            '$' => ("dòlar", "dòlars", false, "centau", "centaus"),
            '£' => ("lliura", "lliures", true, "penic", "penics"),
            '¥' => ("ien", "iens", false, "", ""),
            _ => return None,
        };
        let g = if fem { Genero::Femenino } else { Genero::Apocope };
        let centimos = centimos.filter(|&c| c > 0 && !cent.is_empty());
        if let (0, Some(c)) = (entero, centimos) {
            return Some(format!("{} {}", self.card(c as u64, Genero::Apocope), if c == 1 { cent } else { cents }));
        }
        let mut s = self.card(entero, g);
        let nombre = if entero == 1 { uno } else { varios };
        // «un milió d'euros», «dos milions de dòlars».
        if entero >= 1_000_000 && entero % 1_000_000 == 0 {
            s.push_str(if simbolo == '€' { " d'" } else { " de " });
        } else {
            s.push(' ');
        }
        s.push_str(nombre);
        if let Some(c) = centimos {
            s.push_str(" amb ");
            s.push_str(&self.card(c as u64, Genero::Apocope));
            s.push(' ');
            s.push_str(if c == 1 { cent } else { cents });
        }
        Some(s)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Transcripción legible de una palabra, para las pruebas.
    fn tr(palabra: &str) -> String {
        let mut segs = Vec::new();
        CA_ES.fonemas(palabra, &mut segs);
        let mut s = String::new();
        for x in &segs {
            if x.acento == 1 {
                s.push('\'');
            }
            s.push_str(match x.fon {
                Fon::A => "a",
                Fon::E => "e",
                Fon::Ea => "E",
                Fon::I => "i",
                Fon::O => "o",
                Fon::Oa => "O",
                Fon::U => "u",
                Fon::Schwa | Fon::Ah => "@",
                Fon::J => "j",
                Fon::W => "w",
                Fon::P => "p",
                Fon::B => "b",
                Fon::T => "t",
                Fon::D => "d",
                Fon::K => "k",
                Fon::G => "g",
                Fon::Bv => "B",
                Fon::Dh => "D",
                Fon::Gh => "G",
                Fon::F => "f",
                Fon::S => "s",
                Fon::Z => "z",
                Fon::Sh => "S",
                Fon::Zh => "Z",
                Fon::H => "h",
                Fon::Ch => "tS",
                Fon::Jh => "dZ",
                Fon::Ts => "ts",
                Fon::Dz => "dz",
                Fon::M => "m",
                Fon::N => "n",
                Fon::Ny => "J",
                Fon::Ng => "N",
                Fon::L => "l",
                Fon::Lv => "L",
                Fon::Ly => "Y",
                Fon::R => "r",
                Fon::Rr => "R",
                _ => "?",
            });
            if x.largo {
                s.push(':');
            }
        }
        s
    }

    #[test]
    fn diccionario_ordenado_y_valido() {
        for par in EXCEPCIONES.windows(2) {
            assert!(par[0].0 < par[1].0, "desordenado o repetido: {} / {}", par[0].0, par[1].0);
        }
        for (k, v) in EXCEPCIONES {
            assert!(!k.is_empty() && !v.is_empty());
            assert_eq!(k.to_lowercase(), *k, "la clave debe ir en minúsculas: {k}");
            let mut segs = Vec::new();
            CA_ES.fonemas(k, &mut segs);
            assert!(!segs.is_empty(), "sin fonemas: {k}");
            assert!(segs.iter().any(|s| s.fon.es_vocal()), "sin vocal: {k}");
        }
    }

    #[test]
    fn vocales_y_reduccion() {
        assert_eq!(tr("casa"), "k'az@");
        assert_eq!(tr("pare"), "p'ar@");
        assert_eq!(tr("ferro"), "f'ERu");
        assert_eq!(tr("català"), "k@t@l'a");
        assert_eq!(tr("cafè"), "k@f'E");
        assert_eq!(tr("també"), "t@mb'e");
        assert_eq!(tr("això"), "@S'O");
        assert_eq!(tr("cançó"), "k@ns'o");
        assert_eq!(tr("teatre"), "te'atr@");
        assert_eq!(tr("porta"), "p'Ort@");
        assert_eq!(tr("persona"), "p@rs'on@");
        assert_eq!(tr("dona"), "d'On@");
        assert_eq!(tr("dones"), "d'On@s");
    }

    /// Palabras muy usadas que las reglas solas leerían con la otra vocal.
    #[test]
    fn timbre_de_las_tonicas() {
        for w in "festa vell bell sistema espera novembre teu ordre primera sempre temps molt tot és text error boca dos".split(' ') {
            let t = tr(w);
            assert!(t.contains("'e") || t.contains("'o"), "{w}: {t}");
        }
        for w in "terra cel mel obert consell llegeix creu cafè porta dona cosa nou bo hora resposta problema aquell".split(' ') {
            let t = tr(w);
            assert!(t.contains("'E") || t.contains("'O"), "{w}: {t}");
        }
    }

    #[test]
    fn erres_por_orden() {
        assert!(ERRE_SUENA.windows(2).all(|p| p[0] < p[1]));
    }

    #[test]
    fn diptongos_e_hiatos() {
        assert_eq!(tr("aigua"), "'ajGw@");
        assert_eq!(tr("avui"), "@B'uj");
        assert_eq!(tr("història"), "ist'Ori@");
        assert_eq!(tr("dia"), "d'i@");
        assert_eq!(tr("noia"), "n'Oj@");
        assert_eq!(tr("veïna"), "b@'in@");
        assert_eq!(tr("conduir"), "kundu'i");
        assert_eq!(tr("qüestió"), "kw@sti'o");
        assert_eq!(tr("quatre"), "kw'atr@");
        assert_eq!(tr("ahir"), "@'i");
        assert_eq!(tr("ciutat"), "siwt'at");
    }

    #[test]
    fn consonantes() {
        assert_eq!(tr("any"), "'aJ");
        assert_eq!(tr("lluna"), "Y'un@");
        assert_eq!(tr("col·legi"), "kul'EZi");
        assert_eq!(tr("maig"), "m'atS");
        assert_eq!(tr("roig"), "R'OtS");
        assert_eq!(tr("mig"), "m'itS");
        assert_eq!(tr("cotxe"), "k'otS@");
        assert_eq!(tr("metge"), "m'edZ@");
        assert_eq!(tr("platja"), "pl'adZ@");
        assert_eq!(tr("xarxa"), "S'arS@");
        assert_eq!(tr("caixa"), "k'aS@");
        assert_eq!(tr("peix"), "p'eS");
        assert_eq!(tr("taxi"), "t'aksi");
        assert_eq!(tr("exemple"), "@gz'empl@");
        assert_eq!(tr("gent"), "Z'en");
        assert_eq!(tr("jove"), "Z'oB@");
        assert_eq!(tr("rosa"), "R'Oz@");
        assert_eq!(tr("passar"), "p@s'a");
        assert_eq!(tr("plaça"), "pl'as@");
        assert_eq!(tr("dotze"), "d'odz@");
        assert_eq!(tr("zero"), "z'Eru");
        assert_eq!(tr("setmana"), "s@m:'an@");
        assert_eq!(tr("guerra"), "g'ER@");
        assert_eq!(tr("signe"), "s'iNn@");
    }

    #[test]
    fn finales() {
        assert_eq!(tr("fred"), "fr'Et");
        assert_eq!(tr("àrab"), "'ar@p");
        assert_eq!(tr("llarg"), "Y'ark");
        assert_eq!(tr("molt"), "m'ol");
        assert_eq!(tr("pont"), "p'On");
        assert_eq!(tr("camp"), "k'am");
        assert_eq!(tr("amb"), "@m");
        assert_eq!(tr("cinc"), "s'iNk");
        assert_eq!(tr("cantar"), "k@nt'a");
        assert_eq!(tr("carrer"), "k@R'e");
        assert_eq!(tr("carrers"), "k@R'es");
        assert_eq!(tr("mar"), "m'aR");
        assert_eq!(tr("cor"), "k'OR");
        assert_eq!(tr("amor"), "@m'oR");
        assert_eq!(tr("córrer"), "k'oR@");
        assert_eq!(tr("dimarts"), "dim'aRs");
    }

    #[test]
    fn cliticos_y_apostrofos() {
        assert_eq!(tr("l'home"), "l'Om@");
        assert_eq!(tr("d'aigua"), "d'ajGw@");
        assert_eq!(tr("porta'l"), "p'Ort@l");
        assert_eq!(tr("el"), "@l");
        assert_eq!(tr("que"), "k@");
        assert_eq!(tr("per"), "p@r");
        assert_eq!(tr("d'un"), "dun");
        assert!(CA_ES.atona("d'un"));
        assert!(CA_ES.atona("n'hi"));
        assert!(!CA_ES.atona("l'home"));
        assert_eq!(tr("dona-me-la"), "d'On@m@l@");
        assert!(CA_ES.interrogativa("què"));
        assert!(CA_ES.interrogativa("que") && !CA_VALENCIA.interrogativa("que"));
    }

    #[test]
    fn adverbios_y_siglas() {
        assert_eq!(tr("ràpidament"), "R'apiD@m'en".replacen('\'', "", 1));
        assert_eq!(tr("pdf"), "p'ed'e'Ef@");
        assert_eq!(tr("s"), "'Es@");
    }

    #[test]
    fn numeros() {
        let c = |n| CA_ES.cardinal(n, false);
        assert_eq!(c(0), "zero");
        assert_eq!(c(1), "u");
        assert_eq!(c(2), "dos");
        assert_eq!(CA_ES.cardinal(2, true), "dues");
        assert_eq!(c(16), "setze");
        assert_eq!(c(21), "vinti·u");
        assert_eq!(CA_ES.cardinal_ante(21, false), "vinti·un");
        assert_eq!(CA_ES.cardinal_ante(21, true), "vinti·una");
        assert_eq!(c(22), "vinti·dos");
        assert_eq!(c(31), "trenta·u");
        assert_eq!(c(99), "noranta·nou");
        assert_eq!(c(100), "cent");
        assert_eq!(c(101), "cent u");
        assert_eq!(c(200), "dos·cents");
        assert_eq!(CA_ES.cardinal(200, true), "dues·centes");
        assert_eq!(c(1000), "mil");
        assert_eq!(c(2026), "dos mil vinti·sis");
        assert_eq!(c(21_000), "vinti·un mil");
        assert_eq!(c(1_000_000), "un milió");
        assert_eq!(c(2_500_000), "dos milions cinc·cents mil");
        assert_eq!(c(1_000_000_000), "mil milions");
        assert_eq!(c(1_000_000_000_000), "un bilió");
        assert_eq!(c(1_000_000_000_000_000_000), "un trilió");
        assert!(!c(u64::MAX).is_empty());
    }

    #[test]
    fn ordinales() {
        let o = |n, f| CA_ES.ordinal(n, f).unwrap();
        assert_eq!(o(1, false), "primer");
        assert_eq!(o(1, true), "primera");
        assert_eq!(o(2, false), "segon");
        assert_eq!(o(3, true), "tercera");
        assert_eq!(o(4, false), "quart");
        assert_eq!(o(5, false), "cinquè");
        assert_eq!(o(5, true), "cinquena");
        assert_eq!(o(9, false), "novè");
        assert_eq!(o(10, false), "desè");
        assert_eq!(o(11, false), "onzè");
        assert_eq!(o(20, false), "vintè");
        assert_eq!(o(21, false), "vinti·unè");
        assert_eq!(o(30, true), "trentena");
        assert_eq!(o(100, false), "centè");
        assert_eq!(o(1000, false), "milè");
        assert!(CA_ES.ordinal(0, false).is_none());
        assert_eq!(CA_ES.sufijo_ordinal(&['r']), Some((1, false)));
        assert_eq!(CA_ES.sufijo_ordinal(&['è', ' ']), Some((1, false)));
        assert_eq!(CA_ES.sufijo_ordinal(&['a']), Some((1, true)));
        assert_eq!(CA_ES.sufijo_ordinal(&['n', 's']), Some((2, false)));
        assert_eq!(CA_ES.sufijo_ordinal(&['x']), None);
    }

    #[test]
    fn fechas_horas_y_monedas() {
        assert_eq!(CA_ES.fecha(12, 11, Some(2026)).unwrap(), "dotze de novembre de dos mil vinti·sis");
        assert_eq!(CA_ES.fecha(1, 4, None).unwrap(), "u d'abril");
        assert!(CA_ES.fecha(32, 1, None).is_none());
        assert!(CA_ES.fecha(1, 13, None).is_none());
        assert_eq!(CA_ES.hora(10, 30, None), "les deu i trenta");
        assert_eq!(CA_ES.hora(1, 0, None), "la una");
        assert_eq!(CA_ES.hora(22, 15, Some(1)), "les vinti·dues i quinze i un segon");
        assert_eq!(CA_ES.moneda('€', 15, Some(50)).unwrap(), "quinze euros amb cinquanta cèntims");
        assert_eq!(CA_ES.moneda('€', 1, Some(0)).unwrap(), "un euro");
        assert_eq!(CA_ES.moneda('£', 2, None).unwrap(), "dues lliures");
        assert_eq!(CA_ES.moneda('$', 1_000_000, None).unwrap(), "un milió de dòlars");
        assert_eq!(CA_ES.moneda('€', 2_000_000, None).unwrap(), "dos milions d'euros");
        assert_eq!(CA_ES.moneda('¥', 300, Some(0)).unwrap(), "tres·cents iens");
        assert!(CA_ES.moneda('₿', 1, None).is_none());
    }

    #[test]
    fn letras_simbolos_y_unidades() {
        for c in "abcdefghijklmnopqrstuvwxyzçàèéíïòóúü".chars() {
            assert!(CA_ES.letra(c).is_some(), "falta la letra {c}");
        }
        assert_eq!(CA_ES.simbolo('@'), Some("arrova"));
        assert_eq!(CA_ES.simbolo('#'), Some("coixinet"));
        assert_eq!(CA_ES.abreviatura("sra"), Some("senyora"));
        assert_eq!(crate::unidades::nombre("ca-ES", "km", true), Some(("quilòmetres", false)));
        assert_eq!(crate::unidades::nombre("ca-ES", "h", false), Some(("hora", true)));
        assert!(crate::unidades::nombre("ca-ES", "zz", true).is_none());
    }

    #[test]
    fn nunca_falla() {
        let raras = [
            "", "'", "''", "-", "--", "l'", "'l", "l''l", "·", "l·", "·l", "l·l", "x", "ç", "qu", "gü", "ny", "ig",
            "ix", "tx", "h", "hh", "rr", "ŀl", "ñ", "ß", "æ", "δοκιμή", "привет", "日本語", "a'b'c'd", "-a-", "a--b",
            "d'", "n'hi", "ment", "amentment", "xxxxxxxx", "qqqq", "uuuu", "iiii", "üüü", "ïïï", "àààà", "tll", "tm",
            "ig's", "\u{301}", "e\u{301}", "A", "ÀÉÍ", "L'HOME",
        ];
        for r in raras {
            let mut segs = Vec::new();
            CA_ES.fonemas(r, &mut segs);
            let _ = CA_ES.atona(r);
            let _ = CA_ES.interrogativa(r);
            let _ = CA_ES.abreviatura(r);
        }
        let larga = "paral·lelepípede".repeat(400);
        let mut segs = Vec::new();
        CA_ES.fonemas(&larga, &mut segs);
        assert!(!segs.is_empty());
        let larga = "x".repeat(5000);
        CA_ES.fonemas(&larga, &mut segs);
        for c in ['\0', 'a', '€', '·', '\u{10FFFF}', '😀'] {
            let _ = CA_ES.letra(c);
            let _ = CA_ES.simbolo(c);
            let _ = CA_ES.sufijo_ordinal(&[c]);
        }
        let _ = CA_ES.sufijo_ordinal(&[]);
        let _ = CA_ES.hora(99, 99, Some(99));
        let _ = CA_ES.moneda('€', u64::MAX, Some(u32::MAX));
        let _ = CA_ES.fecha(0, 0, Some(0));
        let _ = CA_ES.ordinal(u64::MAX, true);
        let _ = crate::unidades::nombre("ca-ES", "", true);
    }

    /// Ayuda de desarrollo: `TIRESIAS_PALABRAS="casa peix" cargo test volcar_ca -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn volcar_ca() {
        let texto = std::env::var("TIRESIAS_PALABRAS").unwrap_or_default();
        for p in texto.split_whitespace() {
            println!("{p}\t{}", tr(p));
        }
    }
}

#[cfg(test)]
mod pruebas_variantes {
    use super::*;
    use crate::idiomas::{buscar, lista, Idioma};

    fn tr(l: &Catalan, palabra: &str) -> String {
        let mut v: Vec<Seg> = Vec::new();
        l.fonemas(palabra, &mut v);
        v.iter().map(|s| format!("{}{}", if s.acento == 1 { "ˈ" } else { "" }, s.fon.afi())).collect()
    }

    #[test]
    fn valenciano() {
        let v = &CA_VALENCIA;
        // Sin reducción de las vocales átonas.
        assert_eq!(tr(v, "casa"), "kˈaza");
        assert_eq!(tr(v, "pare"), "pˈaɾe");
        assert_eq!(tr(v, "ferro"), "fˈɛro");
        assert_eq!(tr(v, "persona"), "peɾsˈona");
        assert_eq!(tr(v, "el"), "el");
        assert_eq!(tr(v, "que"), "ke");
        // El central sí reduce.
        assert_eq!(tr(&CA_ES, "casa"), "kˈazʌ");
        assert_eq!(tr(&CA_ES, "ferro"), "fˈɛru");
        // Erre y oclusivas finales pronunciadas.
        assert_eq!(tr(v, "cantar"), "kantˈar");
        assert_eq!(tr(v, "carrer"), "karˈer");
        assert_eq!(tr(v, "calor"), "kalˈor");
        assert_eq!(tr(v, "primers"), "pɾimˈers");
        assert_eq!(tr(v, "pont"), "pˈɔnt");
        assert_eq!(tr(v, "molt"), "mˈolt");
        assert_eq!(tr(v, "camp"), "kˈamp");
        assert_eq!(tr(&CA_ES, "cantar"), "kʌntˈa");
        assert_eq!(tr(&CA_ES, "pont"), "pˈɔn");
        // Africadas.
        assert_eq!(tr(v, "jove"), "dʒˈove");
        assert_eq!(tr(v, "gent"), "dʒˈent");
        assert_eq!(tr(v, "xiquet"), "tʃikˈet");
        assert_eq!(tr(v, "panxa"), "pˈaɲtʃa");
        assert_eq!(tr(v, "cotxe"), "kˈotʃe");
        assert_eq!(tr(v, "platja"), "plˈadʒa");
        assert_eq!(tr(v, "caixa"), "kˈajʃa");
        assert_eq!(tr(&CA_ES, "jove"), "ʒˈoβʌ");
        assert_eq!(tr(&CA_ES, "caixa"), "kˈaʃʌ");
        // «è» final cerrada y formas propias.
        assert_eq!(tr(v, "cafè"), "kafˈe");
        assert_eq!(tr(v, "anglès"), "aŋglˈes");
        assert_eq!(tr(v, "aquest"), "akˈest");
        assert_eq!(v.cardinal(8, false), "huit");
        assert_eq!(v.cardinal(18, false), "díhuit");
        assert_eq!(v.cardinal(19, false), "dènou");
        assert_eq!(v.cardinal(17, false), "dèsset");
        assert_eq!(CA_ES.cardinal(18, false), "divuit");
        assert_eq!(v.ordinal(8, false).as_deref(), Some("huité"));
        assert_eq!(v.ordinal(5, true).as_deref(), Some("cinquena"));
        assert_eq!(v.letra('s').as_deref(), Some("èsse"));
        assert_eq!(CA_ES.letra('s').as_deref(), Some("èssa"));
    }

    /// Palabras de una frase tal como las une el análisis de texto; un guion las junta.
    fn frase(l: &Catalan, texto: &str) -> String {
        let mut v: Vec<Seg> = Vec::new();
        let (mut previa, mut anterior, mut guion, mut tras_guion) = (String::new(), String::new(), false, false);
        for w in texto.split_inclusive([' ', '-']) {
            let (w, sigue) = (w.trim_end_matches([' ', '-']), w.ends_with('-'));
            let antes = v.len();
            l.fonemas(w, &mut v);
            let mut k = antes;
            if antes > 0 {
                let vecinas = Vecinas { previa: &previa, anterior: &anterior, actual: w, guion, tras_guion, abre: false };
                k = l.enlazar_vecinas(&vecinas, &mut v, antes);
                assert!(k <= v.len());
            }
            if let Some(s) = v.get_mut(k) {
                s.ini_palabra = true;
            }
            (previa, anterior, tras_guion, guion) = (anterior, w.to_string(), guion, sigue);
        }
        v.iter().map(|s| format!("{}{}{}", ["", "ˈ", "ˌ"][s.acento as usize], s.fon.afi(), if s.largo { "ː" } else { "" })).collect()
    }

    #[test]
    fn enlaces_de_consonantes() {
        for (texto, va) in [
            ("els amics", "ʌlzʌmˈiks"),
            ("els nens", "ʌlznˈɛns"),
            ("els pares", "ʌlspˈaɾʌs"),
            ("amb els", "ʌmbʌls"),
            ("amb tu", "ʌmtˈu"),
            ("la boca", "lʌβˈokʌ"),
            ("un bon dia", "umbˈɔndˈiʌ"),
            // Las sibilantes finales, sonoras ante vocal; una sola si se juntan dos.
            ("tots els", "tˈodzʌls"),
            ("mateix any", "mʌtˈeʒˈaɲ"),
            ("vaig anar", "bˈadʒʌnˈa"),
            ("dos sistemes", "dˈosistˈemʌs"),
            ("els joves", "ʌlʒˈoβʌs"),
            // Las oclusivas finales, solo ante consonante sonora.
            ("cap amic", "kˈapʌmˈik"),
            ("cap dona", "kˈabdˈɔnʌ"),
            ("set dies", "sˈɛdːˈiʌs"),
            ("tinc por", "tˈiŋpˈo"),
            ("tinc una", "tˈiŋkunʌ"),
            ("mar endins", "mˈaɾʌndˈins"),
            ("sant andreu", "sˌantʌndɾˈew"),
            ("sant jordi", "sˌaɲʒˈɔɾði"),
            ("vint anys", "bˈintˈaɲs"),
        ] {
            assert_eq!(frase(&CA_ES, texto), va, "{texto}");
        }
        assert_eq!(frase(&CA_VALENCIA, "les dones"), "lezðˈɔnes");
        // «taronges»: la ene se hace palatal ante «g».
        assert_eq!(tr(&CA_ES, "taronges"), "tʌɾˈɔɲʒʌs");
        assert_eq!(tr(&CA_ES, "sang"), "sˈaŋk");
        assert_eq!(tr(&CA_ES, "fes"), "fˈes");
    }

    #[test]
    fn enlaces_de_vocales() {
        for (texto, va) in [
            ("que ara", "kˈaɾʌ"),
            ("una altra", "unˈaltɾʌ"),
            ("ja està", "ʒˈastˈa"),
            ("aquí estem", "ʌkˈiʌstˈɛm"),
            ("torna a la", "tˈoɾnʌʌlʌ"),
            ("lluna i la", "ʎˈunʌjlʌ"),
            ("nois i noies", "nˈɔjzinˈɔjʌs"),
            ("i ara", "jˈaɾʌ"),
            ("hi ha", "jˈa"),
            ("n'hi ha", "njˈa"),
            ("no hi ha", "nˈojˈa"),
            ("no ho sé", "nˈowsˈe"),
            ("que us", "kʌws"),
            ("no em", "nˈom"),
            ("si el", "sil"),
        ] {
            assert_eq!(frase(&CA_ES, texto), va, "{texto}");
        }
        assert_eq!(frase(&CA_VALENCIA, "no ho sé"), "nˈowsˈe");
        assert_eq!(frase(&CA_VALENCIA, "no em"), "nˈoem");
        // Los elementos de una lista de letras no se enlazan.
        assert_eq!(frase(&CA_ES, "à. à"), "ˈaˈa");
    }

    #[test]
    fn palabras_con_guion() {
        for (texto, va) in [
            ("vint-i-una persones", "bˌintiˈunʌpʌɾsˈonʌs"),
            ("trenta-quatre", "tɾˌɛntʌkwˈatɾʌ"),
            ("dos-cents", "dˌosˈens"),
            ("cinc-cents", "sˌiŋsˈens"),
            ("fer-ho", "fˈeɾu"),
            ("anar-hi", "ʌnˈaɾi"),
            ("dir-li", "dˈirli"),
            ("fent-ho", "fˈentu"),
            ("porta-hi", "pˈɔɾtʌj"),
            ("dona-me-la", "dˈɔnʌmʌlʌ"),
        ] {
            assert_eq!(frase(&CA_ES, texto), va, "{texto}");
        }
        // Los mismos numerales, dichos por el motor.
        for (n, va) in [(21, "bˌintiˈu"), (34, "tɾˌɛntʌkwˈatɾʌ"), (200, "dˌosˈens"), (500, "sˌiŋsˈens"), (300, "tɾˌɛsˈens")] {
            assert_eq!(frase(&CA_ES, &CA_ES.cardinal(n, false)), va, "{n}");
        }
        assert_eq!(frase(&CA_ES, &CA_ES.cardinal(51, true)), "siŋkwˌantʌˈunʌ");
    }

    #[test]
    fn balear() {
        let b = &CA_BALEAR;
        // «a» y «e» átonas neutras, «o» átona conservada y «v» labiodental.
        assert_eq!(tr(b, "casa"), "kˈazʌ");
        assert_eq!(tr(b, "ferro"), "fˈɛro");
        assert_eq!(tr(b, "vi"), "vˈi");
        assert_eq!(tr(b, "cantar"), "kʌntˈa");
        assert_eq!(tr(&CA_ES, "vi"), "bˈi");
        // Neutra tónica, y ele geminada.
        for (w, va) in [("ceba", "sˈʌβʌ"), ("què", "kˈʌ"), ("anglès", "ʌŋglˈʌs"), ("cafè", "kʌfˈɛ"), ("aprendre", "ʌpˈʌndɾʌ"), ("al·lot", "ʌlˈɔt")] {
            assert_eq!(tr(b, w), va, "{w}");
        }
    }

    #[test]
    fn registradas() {
        let cod = |c: &str| buscar(c).map(|l| l.codigo()).unwrap_or("-");
        for c in ["ca-ES", "ca-ES-valencia", "ca-ES-balear"] {
            assert_eq!(cod(c), c);
            assert!(lista().iter().any(|l| l.codigo() == c), "{c}");
        }
        assert_eq!(cod("ca"), "ca-ES");
        assert_eq!(cod("ca-valencia"), "ca-ES-valencia");
        assert_eq!(cod("ca_ES_VALENCIA"), "ca-ES-valencia");
        assert_eq!(cod("ca-AD"), "ca-ES");
        assert_eq!(cod("ca-FR"), "ca-ES");
        assert_eq!(cod("ca-ES-otra"), "ca-ES");
        assert_eq!(cod("ca-balear"), "ca-ES-balear");
    }

    #[test]
    fn nunca_fallan() {
        let raras = [
            "", "a", "h", "x", "ç", "l·l", "·", "'", "-", "--", "l'", "'l", "d'", "n'hi", "ig", "ix", "tx", "tj", "ny",
            "MAJÚSCULES", "o'donnell", "dona-me-la", "привет", "日本語", "ελληνικά", "שלום", "مرحبا", "𝒜𝓁𝓅𝒽𝒶", "ß",
            "æœ", "e\u{301}", "\u{200d}", "rrrr", "xxxx", "è", "ès", "èn", "r", "rs", "ment", "aament", "vuit",
            "qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        ];
        for l in [&CA_VALENCIA, &CA_BALEAR] {
            let mut v: Vec<Seg> = Vec::new();
            for w in raras {
                l.fonemas(w, &mut v);
                let _ = l.atona(w);
                let _ = l.abreviatura(w);
                for c in w.chars() {
                    let _ = l.letra(c);
                    let _ = l.simbolo(c);
                }
            }
            for n in [0u64, 1, 8, 18, 19, 88, 800, 1_000_000, u64::MAX] {
                assert!(!l.cardinal(n, false).is_empty());
                assert!(!l.cardinal_ante(n, true).is_empty());
                let _ = l.ordinal(n, true);
                let _ = l.moneda('€', n, Some(88));
            }
            let _ = l.fecha(18, 8, Some(2018));
            let _ = l.hora(18, 8, Some(8));
        }
    }
}
