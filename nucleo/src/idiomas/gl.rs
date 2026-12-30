//! Gallego (normativa de la Real Academia Galega).
//!
//! El silabeo y la acentuación son casi los del español, con estas
//! diferencias: siete vocales tónicas (e y o abiertas o cerradas, que la
//! ortografía no distingue), «x» = [ʃ] salvo en cultismos con [ks], «nh» =
//! [ŋ] («unha»), ene final velar, «ll» como la «y» del castellano (la
//! pronunciación yeísta, que es la de casi todos los hablantes de hoy), diptongos decrecientes «iu» y
//! «ui» («partiu», «moito») y palabras agudas terminadas en diptongo sin
//! tilde («falou», «papeis»). La gheada y el seseo existen como opciones
//! ([`GHEADA`], [`SESEO`]) y están desactivadas: la voz usa el estándar.
//!
//! El timbre de «e» y «o» tónicas se aprende de los diccionarios y de la
//! gramática de los verbos (`timbre.rs` y `pruebas/referencia/pronuncia_gallego.py`),
//! con unas reglas (metafonía por la vocal final, terminaciones cultas,
//! esdrújulas) como punto de partida. Una lista corta da la lectura de los
//! préstamos con una «reescritura» que el mismo conversor entiende: `è ò` =
//! tónica abierta, `ê ô` = tónica cerrada, `X` = ks, `H` = hache aspirada. Un
//! espacio separa palabras.

use super::{Idioma, Palabras, TablaEmojis};
use crate::acustica::Rasgos;
use crate::fonemas::{Fon, Seg};
use crate::plantillas::Juego;
use crate::timbre::{self, Timbre};
use crate::tonos::Clases;

/// Timbre aprendido de la «e» y la «o» tónicas.
static TIMBRE: Timbre = Timbre::nuevo(include_bytes!("../../datos/timbre_gl_ES.bin"));

pub struct Gallego {
    codigo: &'static str,
    nombre: [&'static str; 2],
}

/// Plantillas acústicas, compuestas con sonidos de otras lenguas (véase `plantillas`
/// y `pruebas/referencia/donar_plantillas.py`).
static PLANTILLAS: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_gl_ES.bin"));

/// Qué papel hace cada palabra en la frase, para la melodía (véase `tonos`).
static CLASES: Clases = Clases::segun(include_str!("../../datos/acentos_gl_ES.txt"), &super::es::CLASES_ES);

pub static GL_ES: Gallego = Gallego { codigo: "gl-ES", nombre: ["Gallego", "Galician"] };

static PALABRAS: Palabras = Palabras {
    menos: "menos",
    decimal_dicho: "coma",
    decimal: ',',
    miles: '.',
    punto: "punto",
    barra: "barra",
    dos_puntos: "dous puntos",
    guion: "guión",
    por_ciento: "por cento",
    mayuscula: "maiúscula",
    espacio: "espazo",
    tabulador: "tabulador",
    nueva_linea: "nova liña",
    simbolo: "símbolo",
    veces: "veces",
    muestra: "Ola, son Tiresias, unha voz pensada para lectores de pantalla. Que tal me oes?",
};

/// Gheada: la «g» se aspira ([h]) salvo tras nasal («gato» → «hato»). Es un
/// rasgo dialectal del gallego occidental; el estándar no lo tiene.
const GHEADA: bool = false;

/// Seseo: «z» y «c» ante e, i suenan [s] («cinco» → «sinco»). Rasgo
/// dialectal de la costa occidental; el estándar distingue [θ] y [s].
const SESEO: bool = false;

/// Sonido de «z» y de «c» ante e, i.
const ZETA: Fon = if SESEO { Fon::S } else { Fon::Th };

fn es_vocal_letra(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü' | 'ï' | 'à' | 'è' | 'ì' | 'ò' | 'ù' | 'â'
            | 'ê' | 'î' | 'ô' | 'û' | 'ä' | 'ë' | 'ö' | 'ã' | 'õ'
    )
}

fn es_e_i(c: Option<char>) -> bool {
    matches!(c, Some('e' | 'i' | 'é' | 'í' | 'è' | 'ê' | 'ë' | 'î' | 'ï' | 'ì'))
}

/// Unidad intermedia del conversor: fonema más datos de la letra de origen.
#[derive(Clone, Copy)]
struct Uni {
    fon: Fon,
    /// 0 consonante, 1 vocal fuerte, 2 vocal débil, 3 deslizada.
    voc: u8,
    tilde: bool,
    /// Vocal débil con diéresis: no forma diptongo.
    hiato: bool,
    /// Letra base de la vocal.
    base: char,
    /// Timbre de «e» y «o»: 0 por decidir, 1 cerrada, 2 abierta.
    cal: u8,
    /// Posición de la letra en la palabra.
    pos: usize,
    /// Consonante reforzada: la «ll», como en el español de España.
    fuerte: bool,
}

fn cons(fon: Fon, pos: usize) -> Uni {
    Uni { fon, voc: 0, tilde: false, hiato: false, base: '\0', cal: 0, pos, fuerte: false }
}

fn vocal(fon: Fon, voc: u8, base: char, tilde: bool, cal: u8, pos: usize) -> Uni {
    Uni { fon, voc, tilde, hiato: false, base, cal, pos, fuerte: false }
}

/// Raíces cultas en las que la «x» suena [ks] y no [ʃ]. La «x» afectada es
/// la que queda dentro de la raíz encontrada («oxíxeno»: solo la primera).
const RAICES_KS: &[&str] = &[
    "^exam", "exact", "exist", "exót", "exot", "éxit", "exit", "exhib", "exhaust", "exhal", "exhort", "exub",
    "exult", "exalt", "exon", "éxod", "exil", "auxil", "máxim", "maxim", "maxil", "próxim", "proxim", "^sexo",
    "sexual", "sext", "^sexis", "^taxi", "^taxí", "taxist", "taxim", "taxon", "léxic", "lexic", "óxid", "oxid", "^oxí", "^oxix", "reflex", "conex", "anex",
    "complex", "flex", "galax", "axiom", "boxe", "saxo", "laxan", "relax", "tóxic", "toxi", "toxic", "asfix", "ortodox",
    "paradox", "nexo", "convex", "sintax", "praxe", "píxel", "pixel", "hexa", "prefix", "sufix", "fixac", "xilóf", "xilof",
    "plexo", "luxembur", "texan", "elixir", "text",
];

/// Marca qué «x» de la palabra suenan [ks] por pertenecer a una raíz culta.
fn equis_ks(w: &[char]) -> Vec<bool> {
    let mut m = vec![false; w.len()];
    if !w.contains(&'x') {
        return m;
    }
    for raiz in RAICES_KS {
        // «^» = solo al principio de la palabra: «sexo», pero no «desexo».
        let al_principio = raiz.starts_with('^');
        let r: Vec<char> = raiz.trim_start_matches('^').chars().collect();
        if r.len() > w.len() || (raiz == &"^taxi" && w.get(4) == Some(&'q')) {
            continue;
        }
        for ini in 0..=(if al_principio { 0 } else { w.len() - r.len() }) {
            if w[ini..ini + r.len()] == r[..] {
                for (k, &c) in r.iter().enumerate() {
                    if c == 'x' {
                        m[ini + k] = true;
                    }
                }
            }
        }
    }
    m
}

fn unidades(w: &[char]) -> Vec<Uni> {
    let n = w.len();
    let mut u: Vec<Uni> = Vec::with_capacity(n + 2);
    let ks = equis_ks(w);
    let mut i = 0;
    while i < n {
        let c = w[i];
        let sig = w.get(i + 1).copied();
        let sig2 = w.get(i + 2).copied();
        let prev = if i > 0 { Some(w[i - 1]) } else { None };
        let sig_voc = sig.map(es_vocal_letra).unwrap_or(false);
        match c {
            'a' | 'à' | 'â' | 'ä' | 'ã' => u.push(vocal(Fon::A, 1, 'a', false, 0, i)),
            'á' => u.push(vocal(Fon::A, 1, 'a', true, 0, i)),
            'e' | 'ë' => u.push(vocal(Fon::E, 1, 'e', false, 0, i)),
            'é' => u.push(vocal(Fon::E, 1, 'e', true, 0, i)),
            'è' => u.push(vocal(Fon::E, 1, 'e', true, 2, i)),
            'ê' => u.push(vocal(Fon::E, 1, 'e', true, 1, i)),
            'o' | 'ö' | 'õ' => u.push(vocal(Fon::O, 1, 'o', false, 0, i)),
            'ó' => u.push(vocal(Fon::O, 1, 'o', true, 0, i)),
            'ò' => u.push(vocal(Fon::O, 1, 'o', true, 2, i)),
            'ô' => u.push(vocal(Fon::O, 1, 'o', true, 1, i)),
            'i' | 'ì' | 'î' => u.push(vocal(Fon::I, 2, 'i', false, 0, i)),
            'í' => u.push(vocal(Fon::I, 2, 'i', true, 0, i)),
            'ï' => {
                // «saïamos», «caïades».
                let mut x = vocal(Fon::I, 2, 'i', false, 0, i);
                x.hiato = true;
                u.push(x);
            }
            'u' | 'ù' | 'û' => u.push(vocal(Fon::U, 2, 'u', false, 0, i)),
            'ú' => u.push(vocal(Fon::U, 2, 'u', true, 0, i)),
            'ü' => {
                // «lingüística», «argüír»: la u suena.
                if sig_voc {
                    u.push(cons(Fon::W, i));
                } else {
                    u.push(vocal(Fon::U, 2, 'u', false, 0, i));
                }
            }
            'y' => {
                if sig_voc {
                    u.push(cons(Fon::Jj, i));
                } else {
                    u.push(vocal(Fon::I, 2, 'i', false, 0, i));
                }
            }
            'h' => {}
            'H' => u.push(cons(Fon::X, i)),
            'c' => {
                if sig == Some('h') {
                    u.push(cons(Fon::Ch, i));
                    i += 1;
                } else if es_e_i(sig) {
                    u.push(cons(ZETA, i));
                } else if sig == Some('k') || sig == Some('q') {
                } else {
                    u.push(cons(Fon::K, i));
                }
            }
            'q' => {
                u.push(cons(Fon::K, i));
                if sig == Some('u') && sig2.map(es_vocal_letra).unwrap_or(false) {
                    i += 1;
                }
            }
            'g' => {
                let tras_nasal = matches!(prev, Some('n' | 'm'));
                let oclusiva = i == 0 || tras_nasal;
                let g = if GHEADA && !tras_nasal {
                    Fon::H
                } else if oclusiva {
                    Fon::G
                } else {
                    Fon::Gh
                };
                if es_e_i(sig) {
                    // Solo en nombres y préstamos castellanos («Gerardo»).
                    u.push(cons(Fon::X, i));
                } else if sig == Some('u') && es_e_i(sig2) {
                    u.push(cons(g, i));
                    i += 1;
                } else if i == 0 && sig == Some('n') {
                    // «gnomo».
                } else if sig == Some('h') {
                    // Grafía «gh» de la gheada: se lee como g.
                    u.push(cons(g, i));
                    i += 1;
                } else {
                    u.push(cons(g, i));
                }
            }
            'b' | 'v' => {
                if sig == Some(c) {
                } else {
                    let oclusiva = i == 0 || matches!(prev, Some('n' | 'm'));
                    u.push(cons(if oclusiva { Fon::B } else { Fon::Bv }, i));
                }
            }
            'd' => {
                if sig != Some('d') {
                    let oclusiva = i == 0 || matches!(prev, Some('n' | 'l'));
                    u.push(cons(if oclusiva { Fon::D } else { Fon::Dh }, i));
                }
            }
            'z' => {
                if sig != Some('z') {
                    u.push(cons(ZETA, i));
                }
            }
            'ç' => u.push(cons(Fon::S, i)),
            's' => {
                if sig == Some('h') && i == 2 && w[..2] == ['d', 'e'] {
                    // «deshonra», «deshidratar»: prefixo «des-» e hache muda.
                    u.push(cons(Fon::S, i));
                    i += 1;
                } else if sig == Some('h') && (sig2.map(es_vocal_letra).unwrap_or(false) || i == 0 || i + 2 == n) {
                    // «show», «sushi», «Škoda» (que chega como «shkoda»), «flash».
                    u.push(cons(Fon::Sh, i));
                    i += 1;
                } else if sig == Some('s') {
                } else {
                    u.push(cons(Fon::S, i));
                }
            }
            'x' => {
                let es_ks = ks.get(i).copied().unwrap_or(false);
                let sig_cons = sig.map(|x| !es_vocal_letra(x) && x != 'h').unwrap_or(false);
                if i > 0 && (es_ks || i + 1 == n || sig_cons) {
                    // Cultismos, final de palabra y ante consonante:
                    // «exame», «taxi», «tórax», «explicar».
                    u.push(cons(Fon::K, i));
                    u.push(cons(Fon::S, i));
                } else {
                    // «xente», «caixa», «hoxe», «luxo».
                    u.push(cons(Fon::Sh, i));
                }
            }
            'X' => {
                u.push(cons(Fon::K, i));
                u.push(cons(Fon::S, i));
            }
            'j' => u.push(cons(Fon::X, i)),
            'l' => {
                if sig == Some('l') {
                    // «Elle», «millo», «allo»: igual que en castellano.
                    u.push(Uni { fuerte: true, ..cons(Fon::Jj, i) });
                    i += 1;
                } else {
                    u.push(cons(Fon::L, i));
                }
            }
            'ñ' => u.push(cons(Fon::Ny, i)),
            'n' => {
                if sig == Some('h') {
                    // «unha», «algunha», «ningunha».
                    u.push(cons(Fon::Ng, i));
                    i += 1;
                } else if i + 1 == n || (i + 2 == n && sig == Some('s')) {
                    // Ene final velar: «non», «tamén», «cancións».
                    u.push(cons(Fon::Ng, i));
                } else {
                    let f = match sig {
                        Some('b' | 'v' | 'p' | 'm') => Fon::M,
                        Some('g' | 'k' | 'q' | 'j') => Fon::Ng,
                        Some('c') if !es_e_i(sig2) && sig2 != Some('h') => Fon::Ng,
                        Some('n') => {
                            i += 1;
                            Fon::N
                        }
                        _ => Fon::N,
                    };
                    u.push(cons(f, i));
                }
            }
            'm' => {
                if sig == Some('m') {
                    i += 1;
                }
                u.push(cons(Fon::M, i));
            }
            'r' => {
                if sig == Some('r') {
                    u.push(cons(Fon::Rr, i));
                    i += 1;
                } else if i == 0 || matches!(prev, Some('n' | 'l' | 's')) {
                    u.push(cons(Fon::Rr, i));
                } else {
                    u.push(cons(Fon::R, i));
                }
            }
            'p' => {
                if i == 0 && sig == Some('s') {
                    // «psicoloxía».
                } else if sig == Some('h') {
                    u.push(cons(Fon::F, i));
                    i += 1;
                } else if sig == Some('p') {
                } else {
                    u.push(cons(Fon::P, i));
                }
            }
            't' => {
                if sig == Some('h') {
                    u.push(cons(Fon::T, i));
                    i += 1;
                } else if sig != Some('t') {
                    u.push(cons(Fon::T, i));
                }
            }
            'k' => u.push(cons(Fon::K, i)),
            'f' => {
                if sig != Some('f') {
                    u.push(cons(Fon::F, i));
                }
            }
            'w' => {
                if sig_voc {
                    u.push(cons(Fon::W, i));
                } else {
                    u.push(vocal(Fon::U, 2, 'u', false, 0, i));
                }
            }
            _ => {}
        }
        i += 1;
    }
    u
}

/// ¿El resto `r` es consonante(s) + «i» + vocal? («historia», «ciencia»).
fn terminacion_culta(r: &str) -> bool {
    let c: Vec<char> = r.chars().collect();
    let mut k = 0;
    while k < c.len() && !es_vocal_letra(c[k]) {
        k += 1;
    }
    if k == 0 || k > 2 || k + 1 >= c.len() {
        return false;
    }
    c[k] == 'i' && matches!(c[k + 1], 'a' | 'o' | 'e') && c.len() <= k + 3
}

/// Datos de la palabra que necesitan las heurísticas de timbre.
struct Contexto<'a> {
    /// Lo que sigue a la vocal en la escritura.
    r: &'a str,
    /// Lo que la precede.
    antes: &'a str,
    /// Número de sílabas.
    nsil: usize,
    /// La vocal lleva tilde en el texto original.
    tilde: bool,
    /// La tónica es la antepenúltima sílaba o anterior.
    esdrujula: bool,
    /// La «x» que sigue suena [ks].
    x_ks: bool,
    /// Última letra de la palabra, sin la «s» del plural.
    final_o: bool,
}

/// ¿Es abierta la vocal tónica `w[pos]`? Lo que dicen las reglas, corregido por
/// lo aprendido. `orden` es el número de su sílaba, contando desde el principio.
fn tonica_abierta(w: &[char], pos: usize, nsil: usize, orden: usize, tilde: bool) -> bool {
    let r: String = w.get(pos + 1..).unwrap_or(&[]).iter().collect();
    let antes: String = w.get(..pos).unwrap_or(&[]).iter().collect();
    let c = Contexto {
        r: &r,
        antes: &antes,
        nsil,
        tilde,
        esdrujula: nsil >= 3 && orden + 3 <= nsil,
        x_ks: equis_ks(w).get(pos + 1).copied().unwrap_or(false),
        final_o: r.strip_suffix('s').unwrap_or(&r).ends_with('o'),
    };
    let regla = if matches!(w.get(pos), Some('e' | 'é')) { e_abierta(&c) } else { o_abierta(&c) };
    TIMBRE.clase(w, pos, nsil, regla).map_or(regla, |k| k == timbre::ABIERTA)
}

/// «Infórmase» y «péchanse» suenan como «informa» y «pechan»: el verbo sin el
/// pronombre ni la tilde, y las sílabas que se quitan. Las palabras como
/// «hipótese» o «paréntese» no llevan pronombre.
fn sin_pronombre(w: &[char]) -> Option<(Vec<char>, usize)> {
    const PRONOMBRES: &[(&str, usize)] = &[
        ("selles", 2), ("selle", 2), ("seme", 2), ("lles", 1), ("llos", 1), ("llas", 1), ("lle", 1),
        ("llo", 1), ("lla", 1), ("che", 1), ("se", 1), ("me", 1), ("te", 1),
    ];
    let s: String = w.iter().collect();
    if s.ends_with("tese") {
        return None;
    }
    let (v, quita) = PRONOMBRES.iter().find_map(|&(p, n)| Some((s.strip_suffix(p)?, n)))?;
    let v: Vec<char> = v.chars().map(|c| match c { 'é' => 'e', 'ó' => 'o', c => c }).collect();
    let fin = if matches!(v.last(), Some('n' | 's')) { v.len() - 1 } else { v.len() };
    (fin >= 3 && matches!(v[fin - 1], 'a' | 'e')).then_some((v, quita))
}

/// ¿Es abierta la «e» tónica?
fn e_abierta(c: &Contexto) -> bool {
    let r = c.r;
    if c.tilde {
        // «médico», «época»; «café», «pé»; «tamén», «alguén». Pero «inglés».
        return c.esdrujula || r.is_empty() || r == "n";
    }
    if terminacion_culta(r) {
        // «serie», «materia», «ciencia», «colexio».
        return true;
    }
    if r.starts_with('i') || r.starts_with('u') {
        // «papeis», «hoteis» abiertos; «lei», «primeiro», «meu» cerrados.
        return r == "is" && c.nsil >= 2;
    }
    if r == "l" || matches!(r, "la" | "las" | "lo" | "los") {
        // «papel», «xanela», «castelo».
        return true;
    }
    if r.starts_with("rr") {
        return true;
    }
    if let Some(t) = r.strip_prefix('r') {
        // «certo», «inverno», «era», «pero»; el infinitivo «comer» es cerrado.
        return !t.is_empty();
    }
    if r.starts_with("ct") || r.starts_with("pt") || (r.starts_with('x') && c.x_ks) {
        // «directo», «concepto», «sexo».
        return true;
    }
    if r.starts_with("st") {
        // «festa», «fiestra», «resto».
        return true;
    }
    if r.starts_with("nt") {
        // «dente», «vento», «corenta»; pero «momento», «ferramenta».
        return !(c.antes.ends_with('m') && matches!(r, "nto" | "ntos" | "nta" | "ntas"));
    }
    if r.starts_with("nd") {
        // «tenda», «axenda»; el gerundio «comendo» es cerrado.
        return !matches!(r, "ndo");
    }
    if r.starts_with("nz") || r.starts_with("nc") || r.starts_with("ns") || r.starts_with("mp") {
        // «presenza», «prensa», «tempo», «sempre».
        return true;
    }
    if matches!(r, "ma" | "mas" | "ce" | "cen") {
        // «problema», «sistema»; «parece», «aparecen».
        return true;
    }
    false
}

/// ¿Es abierta la «o» tónica?
fn o_abierta(c: &Contexto) -> bool {
    let r = c.r;
    if c.tilde {
        // «código», «próximo»; «só»; «nós». Pero «canción».
        return c.esdrujula || r.is_empty() || r == "s";
    }
    if terminacion_culta(r) {
        // «historia», «propio», «Antonio», «negocio».
        return true;
    }
    let primera = r.chars().next();
    match primera {
        None => return true,
        Some('u') => return false,
        Some('i') => {
            // «apoio», «xoia» abiertos; «noite», «oito», «moito» cerrados.
            return r.chars().nth(1).map(es_vocal_letra).unwrap_or(false);
        }
        Some(v) if es_vocal_letra(v) => return false,
        Some('m' | 'n' | 'ñ') => return false,
        _ => {}
    }
    if r.starts_with("ll") || (r.starts_with('x') && !c.x_ks) {
        // «folla», «ollo»; «hoxe», «roxo».
        return false;
    }
    if r == "r" || r == "res" {
        // «amor», «calor», «flores».
        return false;
    }
    if matches!(r, "ra" | "ras") && c.nsil >= 3 && c.antes.ends_with(['d', 't', 's']) {
        // «impresora», «profesoras».
        return false;
    }
    if matches!(r, "sa" | "sas") && c.nsil >= 3 {
        // «famosa», «fermosas».
        return false;
    }
    if matches!(r, "to" | "tos") {
        // «foto», «voto», «remoto».
        return true;
    }
    // Metafonía: la -o final cierra la tónica («novo», «porto», «xogo»);
    // con -a, -e o consonante final es abierta («nova», «porta», «sol»).
    !c.final_o
}

/// Convierte una palabra (o su reescritura) en segmentos. Las palabras
/// átonas (`atona`) no llevan sílaba tónica y su «e» y su «o» son cerradas.
fn convertir(w: &[char], out: &mut Vec<Seg>) {
    convertir_con(w, false, out)
}

fn convertir_con(w: &[char], atona: bool, out: &mut Vec<Seg>) {
    let mut u = unidades(w);
    let n = u.len();
    if n == 0 {
        return;
    }
    // --- Diptongos ---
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
        // Vocal débil sin tilde.
        let sig_fuerte = i + 1 < n && (u[i + 1].voc == 1 || (u[i + 1].voc == 2 && u[i + 1].tilde));
        if prev_nucleo || sig_fuerte {
            // «aire», «falou», «partiu»; «terra», «lingua», «viúva».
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
    let mut tonica: Option<usize> = idx.iter().rev().find(|&&i| u[i].tilde).copied();
    if tonica.is_none() && nsil > 0 {
        let ult = idx[nsil - 1];
        // Agudas terminadas en diptongo: «falou», «papeis», «partiu».
        let diptongo_final = u.get(ult + 1).map(|x| x.voc == 3).unwrap_or(false)
            && u[ult + 2..].iter().all(|x| x.fon == Fon::S);
        let llana = !diptongo_final
            && matches!(
                w.last().copied(),
                Some('a' | 'e' | 'i' | 'o' | 'u' | 'n' | 's' | 'á' | 'é' | 'í' | 'ó' | 'ú')
            );
        tonica = Some(if llana && nsil >= 2 { idx[nsil - 2] } else { ult });
    }
    if atona {
        tonica = None;
    }

    // --- Timbre de la tónica ---
    if let Some(t) = tonica {
        let base = u[t].base;
        if base == 'e' || base == 'o' {
            let abierta = match u[t].cal {
                1 => false,
                2 => true,
                _ => {
                    let orden = idx.iter().position(|&i| i == t).unwrap_or(0);
                    match sin_pronombre(w).filter(|_| u[t].tilde) {
                        Some((v, quita)) if nsil >= orden + 2 + quita => tonica_abierta(&v, u[t].pos, nsil - quita, orden, false),
                        _ => tonica_abierta(w, u[t].pos, nsil, orden, u[t].tilde),
                    }
                }
            };
            u[t].fon = match (base, abierta) {
                ('e', true) => Fon::Ea,
                ('e', false) => Fon::E,
                ('o', true) => Fon::Oa,
                _ => Fon::O,
            };
        }
    }

    for (i, x) in u.iter().enumerate() {
        let mut s = Seg::nuevo(x.fon);
        s.largo = x.fuerte;
        if Some(i) == tonica {
            s.acento = 1;
        }
        out.push(s);
    }
}

// ---------------------------------------------------------------------------
// Diccionario de excepciones: palabra → reescritura (véase la cabecera).
// Ordenado por la clave para la búsqueda binaria.
// ---------------------------------------------------------------------------
static EXCEPCIONES: &[(&str, &str)] = &[
    // DIC-INI
    ("ao", "ò"),
    ("aos", "òs"),
    ("apple", "ápel"),
    ("backup", "bácap"),
    ("bluetooth", "blútuz"),
    ("byte", "báit"),
    ("chrome", "crôm"),
    ("contexto", "contèXto"),
    ("cookie", "cúki"),
    ("copyright", "copirráit"),
    ("email", "imêil"),
    ("excel", "eXcèl"),
    ("facebook", "fêisbuk"),
    ("fahrenheit", "fárenHait"),
    ("firefox", "fáiarfoX"),
    ("gigabyte", "guigabáit"),
    ("google", "gúguel"),
    ("hacker", "Háker"),
    ("hardware", "Hárdwer"),
    ("internet", "internèt"),
    ("iphone", "áifon"),
    ("jaws", "yòs"),
    ("kilobyte", "kilobáit"),
    ("linux", "línuX"),
    ("megabyte", "megabáit"),
    ("mouse", "máus"),
    ("nvda", "ene uve de a"),
    ("office", "òfis"),
    ("ok", "okêi"),
    ("online", "onláin"),
    ("outlook", "áutluk"),
    ("podcast", "pòdcast"),
    ("pretexto", "pretèXto"),
    ("próximo", "pròXimo"),
    ("router", "rúter"),
    ("selfie", "sèlfi"),
    ("smartphone", "esmártfon"),
    ("software", "sòftwer"),
    ("spam", "espám"),
    ("streaming", "estrímin"),
    ("terabyte", "terabáit"),
    ("texto", "tèXto"),
    ("twitter", "twíter"),
    ("url", "u erre ele"),
    ("usb", "u ese be"),
    ("web", "wèb"),
    ("whatsapp", "wásap"),
    ("windows", "wíndous"),
    ("word", "wòrd"),
    ("youtube", "iutúb"),
    ("éxito", "èXito"),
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
    if let Some(base) = s.strip_suffix('s') {
        // «homes», «teclas», «pontes».
        if let Some(r) = directo(base) {
            if !r.contains(' ') {
                return Some(format!("{r}s"));
            }
        }
        // «mulleres», «mellores».
        if let Some(raiz) = base.strip_suffix('e') {
            if let Some(r) = directo(raiz) {
                if !r.contains(' ') && !r.ends_with(|c: char| es_vocal_letra(c)) {
                    return Some(format!("{r}es"));
                }
            }
        }
    }
    None
}

const ATONAS: &[&str] = &[
    "o", "a", "os", "as", "un", "unha", "uns", "unhas", "de", "do", "da", "dos", "das", "dun", "dunha", "duns",
    "dunhas", "en", "no", "na", "nos", "nas", "nun", "nunha", "nuns", "nunhas", "por", "polo", "pola", "polos",
    "polas", "para", "con", "co", "coa", "cos", "coas", "cun", "cunha", "sen", "sobre", "ata", "desde", "entre",
    "ante", "tras", "e", "ou", "nin", "que", "se", "pero", "mais", "porque", "pois", "como", "cando", "onde", "ao",
    "aos", "á", "ás", "ó", "ós", "me", "te", "che", "lle", "lles", "vos", "lo", "la", "los", "las", "mo", "ma",
    "cho", "cha", "llo", "lla", "meu", "teu", "seu", "miña", "túa", "súa", "don", "dona", "san",
];

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "a", "ata", "ca", "con", "contra", "de", "dende", "desde", "e", "en", "entre", "entón", "o", "ou", "para",
    "pero", "por", "segundo", "sen", "sobre",
];

const INTERROGATIVAS: &[&str] = &[
    "que", "quen", "cal", "cales", "como", "cando", "onde", "canto", "canta", "cantos", "cantas", "qué", "cómo",
];

const UNIDADES: [&str; 20] = [
    "cero", "un", "dous", "tres", "catro", "cinco", "seis", "sete", "oito", "nove", "dez", "once", "doce", "trece",
    "catorce", "quince", "dezaseis", "dezasete", "dezaoito", "dezanove",
];
const DECENAS: [&str; 10] =
    ["", "", "vinte", "trinta", "corenta", "cincuenta", "sesenta", "setenta", "oitenta", "noventa"];
const CENTENAS: [&str; 10] = [
    "", "cento", "douscentos", "trescentos", "catrocentos", "cincocentos", "seiscentos", "setecentos",
    "oitocentos", "novecentos",
];

fn unidad(n: usize, fem: bool) -> &'static str {
    match (n, fem) {
        (1, true) => "unha",
        (2, true) => "dúas",
        _ => UNIDADES.get(n).copied().unwrap_or(""),
    }
}

fn hasta_999(n: u64, fem: bool, s: &mut String) {
    let c = (n / 100) as usize;
    let r = (n % 100) as usize;
    if n == 100 {
        s.push_str("cen");
        return;
    }
    if c > 0 {
        if fem && c == 2 {
            s.push_str("duascentas");
        } else if fem && c > 2 {
            let cen = CENTENAS[c];
            s.push_str(&cen[..cen.len() - 2]);
            s.push_str("as");
        } else {
            s.push_str(CENTENAS[c]);
        }
        if r > 0 {
            s.push(' ');
        }
    }
    if r == 0 {
        return;
    }
    if r < 20 {
        s.push_str(unidad(r, fem));
    } else {
        s.push_str(DECENAS[r / 10]);
        let u = r % 10;
        if u > 0 {
            s.push_str(" e ");
            s.push_str(unidad(u, fem));
        }
    }
}

fn hasta_millon(n: u64, fem: bool, s: &mut String) {
    let miles = n / 1000;
    let resto = n % 1000;
    if miles > 0 {
        if miles > 1 {
            hasta_999(miles, fem, s);
            s.push(' ');
        }
        s.push_str("mil");
        if resto > 0 {
            s.push(' ');
        }
    }
    if resto > 0 {
        hasta_999(resto, fem, s);
    }
}

fn cardinal_gl(n: u64, fem: bool) -> String {
    if n == 0 {
        return "cero".to_string();
    }
    let mut s = String::new();
    const MILLON: u64 = 1_000_000;
    const BILLON: u64 = 1_000_000_000_000;
    const TRILLON: u64 = 1_000_000_000_000_000_000;
    let mut resto = n;
    for (valor, uno, varios) in
        [(TRILLON, "un trillón", "trillóns"), (BILLON, "un billón", "billóns"), (MILLON, "un millón", "millóns")]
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
            hasta_millon(k, false, &mut s);
            s.push(' ');
            s.push_str(varios);
        }
    }
    if resto > 0 {
        if !s.is_empty() {
            s.push(' ');
        }
        hasta_millon(resto, fem, &mut s);
    }
    s
}

const ORD_UNI: [&str; 10] =
    ["", "primeiro", "segundo", "terceiro", "cuarto", "quinto", "sexto", "sétimo", "oitavo", "noveno"];
const ORD_DEC: [&str; 10] = [
    "", "décimo", "vixésimo", "trixésimo", "cuadraxésimo", "quincuaxésimo", "sesaxésimo", "septuaxésimo",
    "octoxésimo", "nonaxésimo",
];
const ORD_CEN: [&str; 10] = [
    "", "centésimo", "ducentésimo", "tricentésimo", "cuadrinxentésimo", "quinxentésimo", "sexcentésimo",
    "septinxentésimo", "octinxentésimo", "noninxentésimo",
];

const MESES: [&str; 12] = [
    "xaneiro", "febreiro", "marzo", "abril", "maio", "xuño", "xullo", "agosto", "setembro", "outubro", "novembro",
    "decembro",
];

fn letra_gl(c: char) -> Option<String> {
    let simple = match c {
        'a' => "a",
        'b' => "be",
        'c' => "ce",
        'd' => "de",
        'e' => "e",
        'f' => "efe",
        'g' => "gue",
        'h' => "hache",
        'i' => "i",
        'j' => "iota",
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
        'w' => "uve dobre",
        'x' => "xe",
        'y' => "i grego",
        'z' => "zeta",
        'ç' => "ce cedilla",
        'ß' => "eszet",
        'æ' => "a e",
        'œ' => "o e",
        'ø' => "o barrado",
        'å' => "a con anel",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (base, marca) = super::diacritico(c)?;
    let nombre_base = letra_gl(base)?;
    let m = match marca {
        1 => "con acento",
        2 => "con acento grave",
        3 => "con circunflexo",
        4 => "con diérese",
        5 => "con til",
        6 => "con cedilla",
        7 => "con anel",
        8 => "con carón",
        _ => crate::tipografia::nombre_marca("gl", marca),
    };
    Some(format!("{nombre_base} {m}"))
}

impl Gallego {
    /// Dice una palabra por los nombres de sus letras.
    fn deletrear(&self, w: &[char], out: &mut Vec<Seg>) {
        for &c in w {
            if let Some(nombre) = letra_gl(c) {
                for parte in nombre.split(' ') {
                    let antes = out.len();
                    let p: Vec<char> = parte.chars().collect();
                    convertir(&p, out);
                    if antes > 0 {
                        if let Some(s) = out.get_mut(antes) {
                            s.ini_palabra = true;
                        }
                    }
                }
            }
        }
    }

    /// Palabra sin guiones.
    fn base(&self, w: &[char], out: &mut Vec<Seg>) {
        if w.is_empty() {
            return;
        }
        let hay_vocal = w.iter().any(|&c| es_vocal_letra(c) || c == 'y');
        if !hay_vocal {
            // Una consonante suelta se dice por su nombre; las siglas en
            // minúscula («pdf», «html») se deletrean.
            if w.iter().any(|&c| letra_gl(c).is_some()) {
                self.deletrear(w, out);
            }
            return;
        }
        if let Some(r) = buscar_excepcion(w) {
            for (k, parte) in r.split(' ').enumerate() {
                let antes = out.len();
                let p: Vec<char> = parte.chars().collect();
                convertir(&p, out);
                if k > 0 {
                    if let Some(s) = out.get_mut(antes) {
                        s.ini_palabra = true;
                    }
                }
            }
            return;
        }
        let palabra: String = w.iter().collect();
        convertir_con(w, ATONAS.contains(&palabra.as_str()), out);
    }
}

impl Idioma for Gallego {
    fn codigo(&self) -> &'static str {
        self.codigo
    }
    fn nombre(&self) -> [&'static str; 2] {
        self.nombre
    }
    fn rasgos(&self) -> Rasgos {
        // Sin aspiración y con ritmo silábico.
        Rasgos { tonos: Some(&super::es::TONOS_ES), adelanto: 0.8, valle: 60.0, plantillas: Some(&PLANTILLAS), colas: crate::colas::de("es-ES"), soplo_final: 50.0, soplo_suave: true, explosion_minima: 5.0, ..Rasgos::default() }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        super::emojis_gl()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        let w: Vec<char> = palabra
            .chars()
            .flat_map(|c| c.to_lowercase())
            .filter(|&c| c.is_alphabetic() || c == '-')
            .collect();
        if w.is_empty() {
            return;
        }
        // Guiones interiores: pronombres enclíticos y segunda forma del
        // artículo («come-lo caldo», «díxo-mo»). Cada parte es una palabra.
        if w.contains(&'-') {
            let inicio = out.len();
            for parte in w.split(|&c| c == '-').filter(|p| !p.is_empty()) {
                let antes = out.len();
                self.base(parte, out);
                if antes > inicio {
                    if let Some(s) = out.get_mut(antes) {
                        s.ini_palabra = true;
                    }
                }
                let p: String = parte.iter().collect();
                if ATONAS.contains(&p.as_str()) {
                    for s in out[antes..].iter_mut() {
                        s.acento = 0;
                        s.contenido = false;
                    }
                }
            }
            return;
        }
        self.base(&w, out);
    }

    /// Enlaces dentro del grupo fónico, como en el interior de palabra: «b,
    /// d, g» iniciales son aproximantes salvo tras nasal (y «d» tras ele) y
    /// la ene final se hace labial ante «p, b, m».
    fn enlace(&self, _anterior: &str, _actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        if inicio == 0 || inicio >= segs.len() {
            return inicio;
        }
        let ant = segs[inicio - 1].fon;
        let pri = segs[inicio].fon;
        if ant.es_silencio() || pri.es_silencio() {
            return inicio;
        }
        let tras_nasal = matches!(ant, Fon::M | Fon::N | Fon::Ng | Fon::Ny);
        match pri {
            Fon::B if !tras_nasal => segs[inicio].fon = Fon::Bv,
            Fon::D if !tras_nasal && ant != Fon::L => segs[inicio].fon = Fon::Dh,
            Fon::G if !tras_nasal => segs[inicio].fon = Fon::Gh,
            _ => {}
        }
        if matches!(ant, Fon::N | Fon::Ng) && matches!(pri, Fon::P | Fon::B | Fon::M) {
            segs[inicio - 1].fon = Fon::M;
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

    fn cardinal(&self, n: u64, femenino: bool) -> String {
        cardinal_gl(n, femenino)
    }

    fn genero_tras_numero(&self, palabra: &str) -> Option<bool> {
        crate::genero::gallego(palabra)
    }

    /// «Dous e medio», «tres e un cuarto».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        let parte = match (a, b) {
            (1, 2) => "medio",
            (1, 3) => "un terzo",
            (2, 3) => "dous terzos",
            (1, 4) => "un cuarto",
            (3, 4) => "tres cuartos",
            _ => return None,
        };
        Some(format!("{} e {parte}", cardinal_gl(entero?, false)))
    }

    fn cardinal_ante(&self, n: u64, femenino: bool) -> String {
        // En gallego el cardinal no se apocopa: «un», «vinte e un».
        cardinal_gl(n, femenino)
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
        letra_gl(c)
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "punto",
            ',' => "coma",
            ';' => "punto e coma",
            ':' => "dous puntos",
            '-' => "guión",
            '_' => "guión baixo",
            '/' => "barra",
            '\\' => "barra invertida",
            '|' => "barra vertical",
            '(' => "abrir paréntese",
            ')' => "pechar paréntese",
            '[' => "abrir corchete",
            ']' => "pechar corchete",
            '{' => "abrir chave",
            '}' => "pechar chave",
            '<' => "menor que",
            '>' => "maior que",
            '=' => "igual",
            '+' => "máis",
            '*' => "asterisco",
            '#' => "cancelo",
            '%' => "por cento",
            '‰' => "por mil",
            '$' => "dólar",
            '€' => "euro",
            '£' => "libra",
            '¥' => "ien",
            '¢' => "centavo",
            '&' => "e comercial",
            '@' => "arroba",
            '!' => "exclamación",
            '¡' => "abrir exclamación",
            '?' => "interrogación",
            '¿' => "abrir interrogación",
            '"' => "comiñas",
            '\'' => "apóstrofo",
            '`' => "acento grave",
            '´' => "acento agudo",
            '^' => "circunflexo",
            '~' => "til",
            '¨' => "diérese",
            '°' => "graos",
            'º' => "ordinal masculino",
            'ª' => "ordinal feminino",
            '×' => "por",
            '÷' => "dividido entre",
            '±' => "máis menos",
            '−' => "menos",
            '½' => "un medio",
            '¼' => "un cuarto",
            '¾' => "tres cuartos",
            '²' => "ao cadrado",
            '³' => "ao cubo",
            '¹' => "superíndice un",
            '…' => "puntos suspensivos",
            '—' => "raia",
            '–' => "guión longo",
            '•' => "viñeta",
            '·' => "punto medio",
            '§' => "sección",
            '¶' => "parágrafo",
            '©' => "copyright",
            '®' => "rexistrado",
            '™' => "marca comercial",
            'µ' => "micro",
            '«' => "abrir comiñas angulares",
            '»' => "pechar comiñas angulares",
            '“' => "abrir comiñas",
            '”' => "pechar comiñas",
            '‘' => "abrir comiña simple",
            '’' => "pechar comiña simple",
            '←' => "frecha esquerda",
            '→' => "frecha dereita",
            '↑' => "frecha arriba",
            '↓' => "frecha abaixo",
            '↔' => "frecha esquerda e dereita",
            '⇒' => "implica",
            '✓' | '✔' => "marca de verificación",
            '✗' | '✘' => "marca de cruz",
            '≠' => "distinto de",
            '≤' => "menor ou igual que",
            '≥' => "maior ou igual que",
            '≈' => "aproximadamente igual a",
            '∞' => "infinito",
            '√' => "raíz cadrada",
            'π' => "pi",
            '¬' => "negación",
            '¦' => "barra partida",
            '†' => "cruz",
            '‡' => "cruz dobre",
            '★' => "estrela negra",
            '☆' => "estrela branca",
            '■' => "cadrado negro",
            '□' => "cadrado branco",
            '●' => "círculo negro",
            '○' => "círculo branco",
            '▲' => "triángulo negro",
            '▼' => "triángulo negro invertido",
            '♪' => "nota musical",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "sr" => "señor",
            "sra" => "señora",
            "srta" => "señorita",
            "sres" => "señores",
            "dr" => "doutor",
            "dra" => "doutora",
            "dna" => "dona",
            "vde" => "vostede",
            "vdes" => "vostedes",
            "etc" => "etcétera",
            "páx" | "pax" => "páxina",
            "páxs" | "paxs" | "pp" => "páxinas",
            "núm" | "num" => "número",
            "tel" | "teléf" | "tfno" => "teléfono",
            "av" | "avda" => "avenida",
            "pza" => "praza",
            "ex" => "exemplo",
            "aprox" => "aproximadamente",
            "máx" => "máximo",
            "mín" => "mínimo",
            "prof" => "profesor",
            "profa" => "profesora",
            "lic" => "licenciado",
            "enx" => "enxeñeiro",
            "art" => "artigo",
            "cap" => "capítulo",
            "vol" => "volume",
            "dpto" | "depto" => "departamento",
            "esq" => "esquerda",
            "dta" => "dereita",
            "admón" => "administración",
            "cía" => "compañía",
            "ref" => "referencia",
            "apdo" => "apartado",
            "estr" => "estrada",
            "xral" => "xeral",
            "sta" => "santa",
            "sto" => "santo",
            "fig" => "figura",
            "ed" => "edición",
            "vs" => "versus",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let mut s = format!("{} de {}", cardinal_gl(dia as u64, false), MESES[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push_str(" de ");
            s.push_str(&cardinal_gl(a as u64, false));
        }
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        // «As dez e trinta», «a unha»: el artículo sobra si ya está escrito.
        let mut t = format!("{} {}", if h == 1 { "a" } else { "as" }, cardinal_gl(h as u64, true));
        if m == 1 {
            t.push_str(" e un minuto");
        } else if m > 0 {
            t.push_str(" e ");
            t.push_str(&cardinal_gl(m as u64, false));
        }
        if let Some(sg) = s {
            t.push_str(" e ");
            t.push_str(&cardinal_gl(sg as u64, false));
            t.push_str(if sg == 1 { " segundo" } else { " segundos" });
        }
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (uno, varios, fem, cent, cents) = match simbolo {
            '€' => ("euro", "euros", false, "céntimo", "céntimos"),
            '$' => ("dólar", "dólares", false, "centavo", "centavos"),
            '£' => ("libra", "libras", true, "penique", "peniques"),
            '¥' => ("ien", "iens", false, "", ""),
            _ => return None,
        };
        let centimos = centimos.filter(|&c| c > 0 && !cent.is_empty());
        if let (0, Some(c)) = (entero, centimos) {
            return Some(format!("{} {}", cardinal_gl(c as u64, false), if c == 1 { cent } else { cents }));
        }
        let mut s = cardinal_gl(entero, fem);
        // «un millón de euros».
        if entero >= 1_000_000 && entero % 1_000_000 == 0 {
            s.push_str(" de");
        }
        s.push(' ');
        s.push_str(if entero == 1 { uno } else { varios });
        if let Some(c) = centimos {
            s.push_str(" con ");
            s.push_str(&cardinal_gl(c as u64, false));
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
        GL_ES.fonemas(palabra, &mut segs);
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
                Fon::Th => "T",
                Fon::S => "s",
                Fon::Sh => "S",
                Fon::X => "x",
                Fon::Jj => "y",
                Fon::Ch => "tS",
                Fon::M => "m",
                Fon::N => "n",
                Fon::Ny => "J",
                Fon::Ng => "N",
                Fon::L => "l",
                Fon::Ly => "L",
                Fon::R => "r",
                Fon::Rr => "R",
                _ => "?",
            });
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
            GL_ES.fonemas(k, &mut segs);
            assert!(segs.iter().any(|s| s.fon.es_vocal()), "sin vocal: {k}");
        }
    }

    #[test]
    fn consonantes() {
        assert_eq!(tr("xente"), "S'ente");
        assert_eq!(tr("caixa"), "k'ajSa");
        assert_eq!(tr("hoxe"), "'oSe");
        assert_eq!(tr("preto"), "pr'Eto");
        assert_eq!(tr("exame"), "eks'ame");
        assert_eq!(tr("taxi"), "t'aksi");
        assert_eq!(tr("texto"), "t'Eksto");
        assert_eq!(tr("deshumano"), "desum'ano");
        assert_eq!(tr("show"), "S'ow");
        assert_eq!(tr("oxíxeno"), "oks'iSeno");
        assert_eq!(tr("unha"), "uNa");
        assert_eq!(tr("algunha"), "alG'uNa");
        assert_eq!(tr("non"), "n'oN");
        assert_eq!(tr("cancións"), "kanTj'oNs");
        assert_eq!(tr("cidade"), "TiD'aDe");
        assert_eq!(tr("zapato"), "Tap'ato");
        assert_eq!(tr("moito"), "m'ojto");
        assert_eq!(tr("filla"), "f'iya");
        assert_eq!(tr("España"), "esp'aJa");
        assert_eq!(tr("guerra"), "g'ERa");
        assert_eq!(tr("lingua"), "l'iNgwa");
        assert_eq!(tr("queixo"), "k'ejSo");
        assert_eq!(tr("chuvia"), "tS'uBja");
    }

    #[test]
    fn acento_y_diptongos() {
        assert_eq!(tr("falou"), "fal'ow");
        assert_eq!(tr("papeis"), "pap'Ejs");
        assert_eq!(tr("partiu"), "part'iw");
        assert_eq!(tr("animais"), "anim'ajs");
        assert_eq!(tr("historia"), "ist'Orja");
        assert_eq!(tr("auga"), "'awGa");
        assert_eq!(tr("día"), "d'ia");
        assert_eq!(tr("saír"), "sa'ir");
        assert_eq!(tr("ordenador"), "orDenaD'or");
        assert_eq!(tr("xoves"), "S'OBes");
        assert_eq!(tr("falan"), "f'alaN");
    }

    #[test]
    fn timbre_de_las_tonicas() {
        assert_eq!(tr("terra"), "t'ERa");
        assert_eq!(tr("festa"), "f'Esta");
        assert_eq!(tr("porta"), "p'Orta");
        assert_eq!(tr("porto"), "p'orto");
        assert_eq!(tr("nova"), "n'OBa");
        assert_eq!(tr("novo"), "n'OBo");
        assert_eq!(tr("home"), "'Ome");
        assert_eq!(tr("homes"), "'Omes");
        assert_eq!(tr("nome"), "n'ome");
        assert_eq!(tr("café"), "kaf'E");
        assert_eq!(tr("tamén"), "tam'EN");
        assert_eq!(tr("inglés"), "iNgl'es");
        assert_eq!(tr("canción"), "kanTj'oN");
        assert_eq!(tr("avó"), "aB'o");
        assert_eq!(tr("médico"), "m'EDiko");
        assert_eq!(tr("xanela"), "San'Ela");
        assert_eq!(tr("sol"), "s'ol");
        assert_eq!(tr("amor"), "am'or");
        assert_eq!(tr("dez"), "d'ET");
        assert_eq!(tr("sete"), "s'Ete");
        assert_eq!(tr("oito"), "'ojto");
        assert_eq!(tr("primeiro"), "prim'ejro");
        assert_eq!(tr("mulleres"), "muy'Eres");
    }

    #[test]
    fn verbo_con_pronombre() {
        for (con, sin) in [("infórmase", "informa"), ("péchase", "pecha"), ("móstrase", "mostra"), ("escóllese", "escolle"), ("pódeselle", "pode"), ("débese", "debe")] {
            assert!(tr(con).starts_with(&tr(sin)), "{con}: {} y {sin}: {}", tr(con), tr(sin));
        }
        // Estas no llevan pronombre: la vocal de una esdrújula es abierta.
        assert_eq!(tr("hipótese"), "ip'Otese");
    }

    #[test]
    fn atonas_y_guiones() {
        assert!(GL_ES.atona("polo"));
        assert!(GL_ES.atona("dunha"));
        assert!(GL_ES.atona("che"));
        assert!(!GL_ES.atona("casa"));
        assert!(GL_ES.interrogativa("quen"));
        assert_eq!(tr("come-lo"), "k'Omelo");
        assert_eq!(tr("o"), "o");
        assert_eq!(tr("polo"), "polo");
        assert_eq!(tr("pdf"), "p'ed'e'Efe");
        assert_eq!(tr("x"), "S'e");
    }

    #[test]
    fn numeros() {
        let c = |n| GL_ES.cardinal(n, false);
        assert_eq!(c(0), "cero");
        assert_eq!(c(1), "un");
        assert_eq!(GL_ES.cardinal(1, true), "unha");
        assert_eq!(c(2), "dous");
        assert_eq!(GL_ES.cardinal(2, true), "dúas");
        assert_eq!(c(16), "dezaseis");
        assert_eq!(c(19), "dezanove");
        assert_eq!(c(21), "vinte e un");
        assert_eq!(GL_ES.cardinal_ante(21, true), "vinte e unha");
        assert_eq!(c(100), "cen");
        assert_eq!(c(101), "cento un");
        assert_eq!(c(200), "douscentos");
        assert_eq!(GL_ES.cardinal(200, true), "duascentas");
        assert_eq!(GL_ES.cardinal(300, true), "trescentas");
        assert_eq!(c(1000), "mil");
        assert_eq!(c(2026), "dous mil vinte e seis");
        assert_eq!(c(1_000_000), "un millón");
        assert_eq!(c(2_500_000), "dous millóns cincocentos mil");
        assert_eq!(c(1_000_000_000), "mil millóns");
        assert_eq!(c(1_000_000_000_000), "un billón");
        assert_eq!(c(1_000_000_000_000_000_000), "un trillón");
        assert!(!c(u64::MAX).is_empty());
    }

    #[test]
    fn ordinales_fechas_horas_y_monedas() {
        assert_eq!(GL_ES.ordinal(1, false).unwrap(), "primeiro");
        assert_eq!(GL_ES.ordinal(1, true).unwrap(), "primeira");
        assert_eq!(GL_ES.ordinal(3, false).unwrap(), "terceiro");
        assert_eq!(GL_ES.ordinal(12, false).unwrap(), "duodécimo");
        assert_eq!(GL_ES.ordinal(23, true).unwrap(), "vixésima terceira");
        assert!(GL_ES.ordinal(0, false).is_none());
        assert_eq!(GL_ES.sufijo_ordinal(&['º']), Some((1, false)));
        assert_eq!(GL_ES.sufijo_ordinal(&['ª', ' ']), Some((1, true)));
        assert_eq!(GL_ES.fecha(12, 11, Some(2026)).unwrap(), "doce de novembro de dous mil vinte e seis");
        assert_eq!(GL_ES.fecha(1, 1, None).unwrap(), "un de xaneiro");
        assert!(GL_ES.fecha(32, 1, None).is_none());
        assert_eq!(GL_ES.hora(10, 30, None), "as dez e trinta");
        assert_eq!(GL_ES.hora(1, 0, None), "a unha");
        assert_eq!(GL_ES.hora(22, 15, Some(1)), "as vinte e dúas e quince e un segundo");
        assert_eq!(GL_ES.moneda('€', 15, Some(50)).unwrap(), "quince euros con cincuenta céntimos");
        assert_eq!(GL_ES.moneda('€', 1, Some(0)).unwrap(), "un euro");
        assert_eq!(GL_ES.moneda('£', 2, None).unwrap(), "dúas libras");
        assert_eq!(GL_ES.moneda('$', 1_000_000, None).unwrap(), "un millón de dólares");
        assert_eq!(GL_ES.moneda('¥', 300, Some(0)).unwrap(), "trescentos iens");
        assert!(GL_ES.moneda('₿', 1, None).is_none());
    }

    #[test]
    fn letras_simbolos_y_unidades() {
        for c in "abcdefghijklmnñopqrstuvwxyzáéíóúüï".chars() {
            assert!(GL_ES.letra(c).is_some(), "falta la letra {c}");
        }
        assert_eq!(GL_ES.simbolo('@'), Some("arroba"));
        assert_eq!(GL_ES.simbolo('#'), Some("cancelo"));
        assert_eq!(GL_ES.abreviatura("sra"), Some("señora"));
        assert_eq!(crate::unidades::nombre("gl-ES", "km", true), Some(("quilómetros", false)));
        assert_eq!(crate::unidades::nombre("gl-ES", "h", false), Some(("hora", true)));
        assert!(crate::unidades::nombre("gl-ES", "zz", true).is_none());
    }

    #[test]
    fn enlaces_y_opciones_dialectales() {
        let frase = |texto: &str| -> String {
            let mut v: Vec<Seg> = Vec::new();
            for w in texto.split(' ') {
                let antes = v.len();
                GL_ES.fonemas(w, &mut v);
                if antes > 0 && v.len() > antes {
                    let k = GL_ES.enlace("", w, &mut v, antes);
                    assert!(k <= v.len());
                }
            }
            v.iter().map(|s| s.fon.afi()).collect()
        };
        assert_eq!(frase("a boca"), "aβoka");
        assert_eq!(frase("un bo día"), "umboðia");
        assert_eq!(frase("o gato"), "oɣato");
        assert_eq!(frase("non dou"), "noŋdow");
        // La gheada y el seseo existen como opciones y están desactivadas.
        assert!(!GHEADA && !SESEO);
        assert_eq!(tr("gato"), "g'ato");
        assert_eq!(tr("cinco"), if SESEO { "s'iNko" } else { "T'iNko" });
    }

    #[test]
    fn nunca_falla() {
        let raras = [
            "", "'", "-", "--", "x", "ç", "qu", "gü", "nh", "n", "h", "hh", "rr", "ñ", "ß", "æ", "δοκιμή", "привет",
            "日本語", "-a-", "a--b", "xxxxxxxx", "qqqq", "uuuu", "iiii", "üüü", "ïïï", "áááá", "\u{301}",
            "e\u{301}", "A", "ÁÉÍ", "UNHA", "exexexex", "oxíxenooxíxeno",
        ];
        for r in raras {
            let mut segs = Vec::new();
            GL_ES.fonemas(r, &mut segs);
            let _ = GL_ES.atona(r);
            let _ = GL_ES.interrogativa(r);
            let _ = GL_ES.abreviatura(r);
        }
        let larga = "paralelepípedo".repeat(400);
        let mut segs = Vec::new();
        GL_ES.fonemas(&larga, &mut segs);
        assert!(!segs.is_empty());
        let larga = "x".repeat(5000);
        GL_ES.fonemas(&larga, &mut segs);
        for c in ['\0', 'a', '€', '·', '\u{10FFFF}', '😀'] {
            let _ = GL_ES.letra(c);
            let _ = GL_ES.simbolo(c);
            let _ = GL_ES.sufijo_ordinal(&[c]);
        }
        let _ = GL_ES.sufijo_ordinal(&[]);
        let _ = GL_ES.hora(99, 99, Some(99));
        let _ = GL_ES.moneda('€', u64::MAX, Some(u32::MAX));
        let _ = GL_ES.fecha(0, 0, Some(0));
        let _ = GL_ES.ordinal(u64::MAX, true);
        let _ = crate::unidades::nombre("gl-ES", "", true);
    }

    /// Ayuda de desarrollo: `TIRESIAS_PALABRAS="casa xente" cargo test volcar_gl -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn volcar_gl() {
        let texto = std::env::var("TIRESIAS_PALABRAS").unwrap_or_default();
        for p in texto.split_whitespace() {
            println!("{p}\t{}", tr(p));
        }
    }
}
