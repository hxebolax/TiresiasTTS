//! Normalización del texto: de caracteres Unicode a cláusulas de fonemas.
//!
//! Aquí se decide cómo se lee cada cosa: palabras, siglas, números, fechas,
//! horas, monedas, direcciones de Internet, signos de puntuación, símbolos y
//! emojis. El analizador es total: cualquier entrada produce una salida y
//! nunca provoca un fallo, por extraña que sea la secuencia de caracteres.

use crate::abreviaturas;
use crate::acustica::{Clausula, Local, Tonema};
use crate::cantidades::{self, alfanumerico, cifras, es_cifra, es_moneda, espacio, valor, Escrito};
use crate::coletillas::{Clase, Cuando};
use crate::extranjerismos;
use crate::fonemas::{Fon, Seg};
use crate::fuerza::Entorno;
use crate::idiomas::{self, Arranque, Idioma, Puesta, Vecinas};
use crate::romanos;
use crate::siglas;
use crate::tildes;
use crate::tipografia;
use crate::unidades;
use crate::voces::{lectura, param, Ajustes};
use std::collections::HashMap;

/// Carácter que introduce una orden dentro del texto: ESC { clave = valor }.
pub const ESC: char = '\u{1b}';

/// Diccionario del usuario: palabra en minúsculas → texto que la sustituye.
pub type Diccionario = HashMap<String, String>;

const TLD: &[&str] = &[
    "com", "es", "org", "net", "edu", "gov", "gob", "io", "mx", "ar", "co", "cl", "pe", "uy", "ve", "ec", "uk", "us",
    "de", "fr", "it", "pt", "br", "cat", "gal", "eus", "eu", "info", "tv", "me", "app", "dev", "ai", "ca", "ch", "nl",
    "be", "at", "se", "no", "fi", "dk", "pl", "ru", "jp", "cn", "in", "au", "nz", "ie", "xyz", "online", "site",
];

/// Nivel de puntuación mínimo con el que se nombra un símbolo.
/// 0 = siempre, 1 = algunos, 2 = la mayoría, 3 = todos, 9 = nunca (invisible).
fn nivel(c: char) -> u8 {
    match c {
        '%' | '€' | '$' | '£' | '¥' | '¢' | '+' | '=' | '<' | '>' | '°' | '&' | '@' | '#' | '×' | '÷' | '±' | '©'
        | '®' | '™' | '§' | '½' | '¼' | '¾' | '²' | '³' | '¹' | 'µ' | '‰' | '−' | '√' | '∞' | '≠' | '≤' | '≥' | '≈'
        | 'π' | '¬' | '¶' | '†' | '‡' => 0,
        '/' | '\\' | '*' | '_' | '^' | '~' | '|' | '`' | '´' | '¨' | '¦' | '•' | '·' => 1,
        '"' | '(' | ')' | '[' | ']' | '{' | '}' | '-' | '\'' | '«' | '»' | '“' | '”' | '‘' | '’' | '…' | ':' | ';'
        | '—' | '–' => 2,
        '.' | ',' | '!' | '?' | '¿' | '¡' => 3,
        '\u{200d}' | '\u{fe0f}' | '\u{fe0e}' | '\u{200b}' | '\u{200c}' | '\u{2060}' | '\u{feff}' | '\u{ad}' => 9,
        c if (c as u32) < 0x20 || (0x7f..0xa0).contains(&(c as u32)) => 9,
        c if ('\u{300}'..='\u{36f}').contains(&c) => 9,
        _ => 0,
    }
}

/// ¿El carácter pertenece a los bloques de emojis y pictogramas?
fn es_emoji(c: char) -> bool {
    let u = c as u32;
    u >= 0x1F000
        || (0x2600..=0x27BF).contains(&u)
        || (0x2B00..=0x2BFF).contains(&u)
        || (0x2300..=0x23FF).contains(&u)
        || u == 0x20E3
        || u == 0x3030
        || u == 0x303D
        || (0x3297..=0x3299).contains(&u)
}

fn es_tono_piel(c: char) -> bool {
    ('\u{1F3FB}'..='\u{1F3FF}').contains(&c)
}

fn es_vocal_basica(c: char) -> bool {
    matches!(
        c.to_lowercase().next().unwrap_or(c),
        'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü' | 'à' | 'è' | 'ì' | 'ò' | 'ù' | 'â' | 'ê'
            | 'î' | 'ô' | 'û' | 'ä' | 'ë' | 'ï' | 'ö' | 'ã' | 'õ' | 'y' | 'œ' | 'æ' | 'å' | 'ø' | 'ÿ' | 'ý' | 'ą' | 'ę'
    )
}

/// Nombres tras los que una «a» suelta es la letra: «la tecla a», «vitamina a».
/// Van juntos los de todos los idiomas: no se estorban.
const ANTE_LETRA: &[&str] = &[
    // Letras y teclas.
    "letra", "lletra", "lettre", "lettera", "letter", "tecla", "touche", "tasto", "vocal", "vogal", "vocale", "voyelle",
    // Cosas que se distinguen con letras.
    "opción", "opció", "opção", "opzione", "option", "vitamina", "vitamine", "grupo", "grup", "gruppo", "groupe", "plan", "pla", "plano",
    "piano", "clase", "classe", "tipo", "tipus", "type", "columna", "coluna", "colonna", "colonne", "unidad", "unidade", "unitat", "unità",
    "unité", "sección", "secció", "seção", "secção", "sezione", "section", "anexo", "annex", "allegato", "annexe", "bloque", "bloc",
    "bloco", "blocco", "apartado", "apartat", "serie", "sèrie", "série",
];

/// Otras palabras tras las que una mayúscula suelta es la letra aunque también sea
/// una conjunción: «pulse Y», «el eje Y».
const ANTE_MAYUSCULA: &[&str] = &[
    "pulsa", "pulse", "pulsar", "pulsando", "presiona", "presione", "presionar", "teclea", "teclee", "escribe", "escriba", "prem", "premeu", "premi", "premere",
    "pressione", "preme", "prema", "digita", "digite", "eje", "ejes", "eix", "eixo", "asse", "generación", "generació", "generazione", "xeración", "geração",
    "coordenada", "coordinata", "cromosoma", "cromossomo", "hepatitis", "categoría", "nivel",
];

/// Teclas que se combinan con otra: «control más a».
const MODIFICADORAS: &[&str] = &[
    "control", "ctrl", "contrôle", "controllo", "controle", "alt", "altgr", "mayús", "mayúsculas", "majúscules", "maiúsculas", "maiusc", "maj",
    "shift", "windows", "nvda", "insert", "insertar", "inserir", "inser", "ins", "bloqmayús", "opción", "option", "comando", "cmd", "fn",
];

/// ¿La letra suelta `c[i]` es el nombre de la letra («la tecla a», «los grupos
/// A y B», «control+e») y no una palabra de una sola letra («va a casa»)?
fn es_nombre_de_letra(c: &[char], i: usize, idioma: &str) -> bool {
    let n = c.len();
    let min = |x: char| x.to_lowercase().next().unwrap_or(x);
    let letra = min(c[i]);
    let ant = i.checked_sub(1).map(|k| c[k]);
    let sig = c.get(i + 1).copied();
    // Atajos de teclado: «control+a», «a+b».
    if ant == Some('+') && i >= 2 && !c[i - 2].is_whitespace() || sig == Some('+') && c.get(i + 2).is_some_and(|x| x.is_alphanumeric()) {
        return true;
    }
    // Entre comillas, entre paréntesis o al empezar una enumeración: «a», (a), a).
    if sig == Some('.') && punto_de_inicial(c, i + 1) {
        return true;
    }
    let abre = |x: char| matches!(x, '«' | '"' | '“' | '‘' | '\'' | '(' | '[' | '{');
    let cierra = |x: char| matches!(x, '»' | '"' | '”' | '’' | '\'' | ')' | ']' | '}');
    if ant.is_some_and(abre) && sig.is_some_and(cierra) || ant.is_none_or(|x| x == '\n') && sig == Some(')') {
        return true;
    }
    // «A4», «e5», «O2»: la letra de un tamaño, una casilla o un modelo.
    if sig.is_some_and(|x| x.is_ascii_digit()) && ant.is_none_or(|x| x.is_whitespace() || abre(x)) {
        return true;
    }
    if ant.is_some_and(|x| !x.is_whitespace()) || sig.is_some_and(|x| x.is_alphanumeric() || matches!(x, '-' | '\'' | '’' | '/')) {
        return false;
    }
    if sig == Some('.') && c.get(i + 2).is_some_and(|x| x.is_alphanumeric()) {
        return false;
    }
    // Palabras de antes y de después, sin signos por medio.
    let palabra_antes = |mut k: usize| -> (String, usize) {
        while k > 0 && matches!(c[k - 1], ' ' | '\u{a0}') {
            k -= 1;
        }
        let fin = k;
        while k > 0 && c[k - 1].is_alphanumeric() {
            k -= 1;
        }
        (c[k..fin].iter().collect(), k)
    };
    let mut k = i + 1;
    while k < n && matches!(c[k], ' ' | '\u{a0}') {
        k += 1;
    }
    let cierre = c.get(k).copied();
    let despues: String = c[k..].iter().take_while(|x| x.is_alphanumeric()).collect();
    let (antes, desde) = palabra_antes(i);
    let suelta = |w: &str| w.chars().count() == 1;
    // «Pulsa A, y B»: es la conjunción.
    let conjuncion = matches!(
        (&idioma[..2], letra),
        ("es", 'y' | 'e' | 'o' | 'u') | ("ca", 'i' | 'o') | ("gl" | "it", 'e' | 'o') | ("pt", 'e')
    );
    let une = conjuncion && !despues.is_empty();
    // Enumeración: «a, e, i, o, u».
    if (cierre == Some(',') || antes.is_empty()) && !une {
        let mut m = desde;
        while m > 0 && c[m - 1].is_whitespace() {
            m -= 1;
        }
        let previa = if m > 0 && c[m - 1] == ',' { palabra_antes(m - 1).0 } else { String::new() };
        let mut m = k + 1;
        while m < n && c[m].is_whitespace() {
            m += 1;
        }
        let siguiente: String = c[m.min(n)..].iter().take_while(|x| x.is_alphanumeric()).collect();
        let acaba = c.get(m + siguiente.chars().count()).is_none_or(|x| !x.is_alphanumeric() && *x != ' ');
        if antes.is_empty() && (suelta(&previa) || cierre == Some(',') && suelta(&siguiente) && acaba) {
            return true;
        }
    }
    if antes.is_empty() {
        return false;
    }
    let nombre = antes.to_lowercase();
    // «Non è», «Quem é?», «Vai á escola»: son palabras aunque cierren la frase.
    // Solo son la letra tras «il tasto» o «la touche» y sin otra palabra
    // detrás: «l'opzione è attiva», «la touche à gauche», «a tecla é usada».
    if matches!((&idioma[..2], letra), ("pt" | "gl", 'é') | ("it", 'è') | ("pt" | "fr" | "ca", 'à') | ("gl", 'á' | 'ó')) {
        return despues.is_empty() && (ANTE_LETRA.contains(&nombre.as_str()) || MODIFICADORAS.contains(&nombre.as_str()));
    }
    let gritada = |w: &str| w.chars().count() > 1 && w.chars().all(|x| x.is_uppercase() || x.is_numeric());
    // «Punto Y así»: NVDA dice «punto» donde hay uno suelto, y lo que sigue es la
    // conjunción. La letra solo es si lo dice lo de al lado: «Pulse Y para seguir», «X Y Z».
    let anuncia = ANTE_LETRA.contains(&nombre.as_str()) || MODIFICADORAS.contains(&nombre.as_str()) || ANTE_MAYUSCULA.contains(&nombre.as_str());
    if c[i].is_uppercase() && (une && !anuncia && !suelta(&antes) && !suelta(&despues) || nombre == "dot" && !despues.is_empty()) {
        return false;
    }
    if c[i].is_uppercase() {
        // En mitad de la frase; «IR A INICIO» y «Make A Cake» no valen.
        return !(gritada(&antes) || despues.chars().next().is_some_and(|x| x.is_uppercase()) && !suelta(&despues));
    }
    // Al final no puede haber ni conjunción ni artículo; «a» sí («Enviar a»).
    let puntos = cierre == Some('…') || cierre == Some('.') && c.get(k + 1) == Some(&'.');
    let final_ = !puntos && cierre.is_none_or(|x| matches!(x, '.' | ';' | ':' | '!' | '?' | ')' | ']' | '\n' | '\r' | '»' | '"' | '”'));
    if matches!(nombre.as_str(), "más" | "mais" | "més" | "più" | "plus")
        && MODIFICADORAS.contains(&palabra_antes(desde).0.to_lowercase().as_str())
    {
        return true;
    }
    if final_ {
        // «Ir para o»: un artículo que se ha quedado sin su nombre.
        if matches!(letra, 'a' | 'o') && matches!(nombre.as_str(), "para" | "pra" | "con" | "com" | "sen" | "sem" | "por" | "de" | "en" | "em" | "que" | "e") {
            return false;
        }
        return letra != 'a' || ANTE_LETRA.contains(&nombre.as_str()) || MODIFICADORAS.contains(&nombre.as_str());
    }
    // «Pulse a para seguir»: ninguna «a» que no sea la letra va delante de «para».
    if letra == 'a' && (despues == "para" || despues == "to" && idioma.starts_with("en") || despues == "per" && idioma.starts_with("it")) {
        return true;
    }
    // «La tecla a mueve», pero «la tecla a pulsar».
    let infinitivo = ["r", "re"].iter().any(|x| despues.ends_with(x)) && !matches!(despues.as_str(), "por" | "per" | "sur" | "entre" | "sempre");
    letra == 'a' && ANTE_LETRA[..12].contains(&nombre.as_str()) && !despues.is_empty() && !infinitivo
}

/// Sigla escrita con puntos («U.S.A.», «D.N.I.», «Ph.D.», «a.m.») que empieza
/// en `i`: sus trozos y dónde acaba, con el último punto dentro.
fn sigla_con_puntos(c: &[char], i: usize) -> Option<(Vec<&[char]>, usize)> {
    let letra = |k: usize| c.get(k).is_some_and(|x| x.is_alphabetic() && !matches!(x, 'ª' | 'º'));
    let (mut trozos, mut k) = (Vec::new(), i);
    let con_punto = loop {
        let ini = k;
        while letra(k) {
            k += 1;
        }
        if !(1..=2).contains(&(k - ini)) {
            return None;
        }
        trozos.push(&c[ini..k]);
        if c.get(k) != Some(&'.') {
            break false;
        }
        k += 1;
        if !letra(k) {
            break true;
        }
    };
    // «a.b» puede ser cualquier cosa; «U.S» y «a.m.», no.
    let mayus = trozos.iter().all(|t| t[0].is_uppercase());
    let libre = c.get(k).is_none_or(|x| !x.is_alphanumeric() && !matches!(x, '/' | '\\' | '@' | '_' | 'ª' | 'º'));
    let vale = trozos.len() > 1 && trozos.iter().any(|t| t.len() == 1) && (con_punto || mayus || trozos.len() > 2);
    (vale && libre).then_some((trozos, k))
}

/// ¿Acaba la frase en el punto de una abreviatura que termina en `fin`? Solo
/// si sigue una palabra que empieza frase: «en EE. UU. La economía», pero
/// «U.S. Army».
fn cierra_frase(idioma: &dyn Idioma, c: &[char], fin: usize) -> bool {
    let mut k = fin;
    while c.get(k).is_some_and(|x| matches!(x, ' ' | '\u{a0}')) {
        k += 1;
    }
    let palabra: String = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect();
    let abre = palabra.chars().next().is_some_and(|x| x.is_uppercase()) && palabra.chars().skip(1).all(|x| x.is_lowercase());
    k > fin && abre && idioma.atona(&palabra.to_lowercase()) || abreviaturas::empieza_frase(&idioma.codigo()[..2], c, fin)
}

/// Palabras en minúscula tras las que puede ir el nombre de alguien.
const ANTE_NOMBRE: &[&str] = &[
    "a", "and", "avec", "by", "com", "con", "contra", "da", "dal", "de", "del", "di", "do", "don", "doña", "e", "eta", "entre", "et", "for",
    "from", "für", "gegen", "i", "ja", "mit", "o", "of", "or", "ou", "para", "par", "per", "por", "pour", "que", "según", "sir", "to", "u",
    "und", "van", "versus", "von", "vs", "with", "y", "à",
];

/// ¿El punto `c[i]` es el de una inicial («J. P. García», «George W. Bush»,
/// «J.-P. Sartre») y no el final de una frase («la opción A. Luego…»)?
fn punto_de_inicial(c: &[char], i: usize) -> bool {
    let mayuscula = |k: usize| c.get(k).is_some_and(|x| x.is_uppercase());
    let espacio = |x: char| matches!(x, ' ' | '\u{a0}');
    if i == 0 || !mayuscula(i - 1) || i > 1 && c[i - 2].is_alphanumeric() {
        return false;
    }
    let mut k = i + 1;
    if c.get(k) == Some(&'-') {
        return mayuscula(k + 1) && c.get(k + 2) == Some(&'.');
    }
    while c.get(k).copied().is_some_and(espacio) {
        k += 1;
    }
    if k == i + 1 || !c.get(k).is_some_and(|x| x.is_alphabetic()) {
        return false;
    }
    // Otra inicial, o una minúscula, que no empieza frase: «María G. y Ana».
    if !mayuscula(k) || c.get(k + 1) == Some(&'.') {
        return true;
    }
    let mut a = i - 1;
    while a > 0 && espacio(c[a - 1]) {
        a -= 1;
    }
    let fin = a;
    while a > 0 && c[a - 1].is_alphabetic() {
        a -= 1;
    }
    let antes: String = c[a..fin].iter().collect::<String>().to_lowercase();
    if antes.is_empty() {
        // Tras otra inicial es de un nombre. Al empezar, «A.» o «B.» suelen
        // ser los apartados de una lista.
        let otra = a > 1 && c[a - 1] == '.' && mayuscula(a - 2) && !(a > 2 && c[a - 3].is_alphanumeric());
        let empieza = c[..a].iter().rev().find(|x| !espacio(**x)).is_none_or(|x| matches!(x, '\n' | '\r' | '.' | ':' | ';' | '!' | '?'));
        return otra || !empieza || c[i - 1] > 'F';
    }
    if mayuscula(a) {
        !ANTE_LETRA.contains(&antes.as_str())
    } else {
        ANTE_NOMBRE.contains(&antes.as_str())
    }
}

/// ¿El punto que sigue a `min` puede ser de abreviatura? Algunas abreviaturas
/// son también palabras que cierran frases: «I said no.», «no n'hi ha cap.».
/// `inicial` es la primera letra tal como está escrita y `resto`, lo que hay
/// después del punto.
fn es_abreviatura(codigo: &str, min: &str, inicial: char, resto: &[char]) -> bool {
    let siguiente: Vec<char> = resto.iter().copied().skip_while(|x| matches!(x, ' ' | '\u{a0}')).take_while(|x| x.is_alphanumeric()).collect();
    let romano = !siguiente.is_empty() && siguiente.iter().all(|x| matches!(x, 'I' | 'V' | 'X' | 'L' | 'C'));
    let numero = romano || siguiente.first().is_some_and(|x| x.is_ascii_digit());
    match (codigo.get(..2).unwrap_or(""), min) {
        // «No. 5», «Art. 5», «cap. IV».
        ("en", "no") | ("de", "art") | ("pt", "num") | ("ca", "cap" | "vol" | "art") => numero,
        // «Sec. XX» es un siglo; «10 sec.», segundos.
        ("it", "sec") => romano,
        // «Hon. John Smith», pero «hi, hon.».
        ("en", "hon") => inicial.is_uppercase() && siguiente.first().is_some_and(|x| x.is_uppercase()),
        // «Wed.» es miércoles; «they wed.», no.
        ("en", "wed") => inicial.is_uppercase(),
        // Con mayúscula y sin número son nombres de persona.
        (_, "max") | ("en", "ed") | ("fr", "sam") => numero || inicial.is_lowercase(),
        _ => true,
    }
}

/// ¿Es un ordinal un número con el signo de grado: «5° piso», «1° de mayo», «il
/// 3° posto»? Mucha gente escribe así «5.º». Lo es si detrás viene lo que se
/// ordena; «20°», «5° bajo cero» o «90° a la derecha» son grados.
fn grado_de_orden(idioma: &dyn Idioma, c: &[char], fin: usize, v: Option<u64>) -> bool {
    let codigo = idioma.codigo();
    if !matches!(&codigo[..2], "es" | "gl" | "pt" | "it" | "ca") || !v.is_some_and(|v| (1..=100).contains(&v)) || c.get(fin + 1) != Some(&' ') {
        return false;
    }
    let palabra = |k: usize| c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect::<String>().to_lowercase();
    let w = palabra(fin + 2);
    if w == "de" && v == Some(1) {
        return cantidades::es_mes(idioma, &palabra(fin + 5));
    }
    w.chars().count() > 2 && !idioma.atona(&w) && !NO_ORDENA.contains(&w.as_str())
}

/// Lo que sigue a unos grados de temperatura o de un ángulo.
const NO_ORDENA: &[&str] = &[
    "abaixo", "abans", "abaix", "aproximadamente", "arriba", "bajo", "baixo", "celsius", "centigradi", "centígrados", "centígrads", "circa", "con",
    "est", "este", "exactos", "fahrenheit", "giratorio", "gradi", "grados", "graos", "graus", "hacia", "hoy", "leste", "menos", "meno", "más", "mais",
    "min", "máx", "més", "nord", "norte", "oest", "oeste", "oggi", "ovest", "più", "positivi", "sobre", "sopra", "sota", "sotto", "sud", "sul", "sur", "verso",
];

/// Abreviaturas inglesas que se dicen de una manera u otra según lo que las
/// rodea: «St. Louis» y «Main St.», «Ft. Worth» y «ft. Drake», «sec. 5».
/// `antes` es lo que va delante de la palabra y `resto`, lo que sigue al punto.
fn segun_lo_de_al_lado(codigo: &str, min: &str, inicial: char, antes: &[char], resto: &[char]) -> Option<&'static str> {
    if !codigo.starts_with("en") {
        return None;
    }
    let blanco = |x: &&char| matches!(x, ' ' | '\u{a0}');
    let sig = resto.iter().find(|x| !blanco(x)).copied().unwrap_or(' ');
    // Un punto y luego mayúscula: la palabra siguiente es un nombre.
    let (numero, nombre) = (sig.is_ascii_digit(), sig.is_uppercase() && matches!(resto.first(), Some(' ' | '\u{a0}')));
    let mut a = antes.iter().rev().skip_while(blanco).take_while(|x| x.is_alphanumeric()).collect::<Vec<_>>();
    a.reverse();
    // «Maple Dr.», «5th St.»: detrás de un nombre propio o de un ordinal.
    let calle = a.first().is_some_and(|x| x.is_uppercase() || x.is_ascii_digit()) && !matches!(a.iter().copied().collect::<String>().as_str(), "The" | "And" | "To" | "In" | "Of");
    match min {
        "st" if nombre && !calle && inicial.is_uppercase() => Some("saint"),
        "dr" if calle && !nombre => Some("drive"),
        "ft" if nombre && inicial.is_uppercase() && !calle => Some("fort"),
        "ft" if nombre || sig == '@' => Some("featuring"),
        "mt" if nombre => Some("mount"),
        "sec" | "sect" if numero => Some("section"),
        "apt" if numero => Some("apartment"),
        "bldg" => Some("building"),
        "rm" if numero => Some("room"),
        _ => None,
    }
}

/// Estados de EE. UU. que, escritos con dos letras, parecen otra palabra.
const ESTADOS: &[&str] = &[
    "AL", "AR", "CA", "CO", "DE", "GA", "HI", "IA", "ID", "IN", "LA", "MA", "ME", "MI", "MO", "NE", "OH", "OK", "OR", "PA", "VA", "WA",
];

/// ¿Es `c[i..j]` un estado tras el nombre de una ciudad: «Boston, MA»?
fn es_estado(codigo: &str, c: &[char], i: usize, j: usize) -> bool {
    let s: String = c[i..j].iter().collect();
    if !codigo.starts_with("en") || !ESTADOS.contains(&s.as_str()) || i < 3 || c[i - 1] != ' ' || c[i - 2] != ',' {
        return false;
    }
    let ciudad: Vec<char> = c[..i - 2].iter().rev().take_while(|x| x.is_alphabetic()).copied().collect();
    ciudad.len() > 2 && ciudad.last().is_some_and(|x| x.is_uppercase()) && ciudad[0].is_lowercase()
}

/// Lo que va tras «Mac» cuando es un producto y no un apellido.
const TRAS_MAC: &[&str] = &["address", "air", "book", "mini", "os", "ports", "pro", "rumors", "studio", "talk", "vim", "world"];

/// ¿Se lee de una vez lo que hay antes y después de una mayúscula interior?
/// «McDonald», «MacArthur», «O'Brien».
fn apellido(antes: &str, despues: &str) -> bool {
    antes == "mc" || antes == "mac" && !TRAS_MAC.iter().any(|x| despues.starts_with(x))
}

/// Dónde empieza cada trozo de una palabra escrita con mayúsculas en medio.
///
/// - «JavaScript», «macOS»: la mayúscula tras una minúscula abre otro trozo.
/// - «HTMLElement», «QWidget»: la última mayúscula de una fila abre la
///   palabra que sigue, si son al menos tres letras. En «VMware» esa palabra
///   no podría empezar así («mw») y la mayúscula se queda con la sigla.
/// - «IPv»: una sola minúscula tras la sigla es otra letra.
fn partir_mixta(tok: &[char]) -> Vec<usize> {
    let n = tok.len();
    let min = |a: usize, b: usize| tok[a..b].iter().collect::<String>().to_lowercase();
    let mut cortes = vec![0];
    let mut k = 1;
    while k < n {
        let ini = cortes[cortes.len() - 1];
        let (antes, esta) = (tok[k - 1], tok[k]);
        if esta.is_uppercase() && antes.is_lowercase() {
            if !apellido(&min(ini, k), &min(k, n)) {
                cortes.push(k);
            }
        } else if esta.is_uppercase() && antes.is_uppercase() && k + 2 < n && tok[k + 1].is_lowercase() && tok[k + 2].is_lowercase() {
            let (a, b) = (tipografia::desnuda(min(k, k + 1).chars().next().unwrap_or(esta)), tipografia::desnuda(tok[k + 1]));
            let arranca = es_vocal_basica(a) || es_vocal_basica(b) || matches!(b, 'l' | 'r' | 'h') || a == 's' || matches!((a, b), ('p', 's') | ('k', 'n') | ('g', 'n') | ('t', 'w') | ('d', 'w') | ('q', 'u'));
            if arranca {
                cortes.push(k);
            } else if k + 3 < n {
                cortes.push(k + 1);
                k += 1;
            }
        } else if esta.is_lowercase() && antes.is_uppercase() && k + 1 == n && k - ini >= 2 && tok[ini..k].iter().all(|x| x.is_uppercase()) {
            cortes.push(k);
        }
        k += 1;
    }
    cortes
}

/// Símbolos de los elementos químicos.
const ELEMENTOS: &str = " H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd \
    Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U Np Pu Am \
    Cm Bk Cf Es Fm Md No Lr Rf Db Sg Bh Hs Mt Ds Rg Cn Nh Fl Mc Lv Ts Og ";

/// «H2O», «Fe2O3», «CH3COOH», «Y2K»: una fórmula o una clave que se dice
/// letra a letra. Son símbolos de elementos con cifras entre ellos, o con
/// alguna minúscula; no lo son «WIN10» ni «ISO9001», que llevan las cifras
/// al final de lo que también es una palabra.
fn es_formula(t: &[char]) -> bool {
    let (mut k, mut simbolos, mut dentro, mut minuscula, mut cifra) = (0, 0, false, false, false);
    while k < t.len() {
        if t[k].is_ascii_digit() {
            if k == 0 {
                return false;
            }
            cifra = true;
            k += 1;
            continue;
        }
        if !t[k].is_ascii_uppercase() {
            return false;
        }
        dentro |= k > 0 && t[k - 1].is_ascii_digit();
        let dos = t.get(k + 1).is_some_and(|x| x.is_ascii_lowercase());
        let simbolo: String = [' '].iter().chain(&t[k..k + 1 + dos as usize]).chain(&[' ']).collect();
        if !ELEMENTOS.contains(&simbolo) {
            return false;
        }
        minuscula |= dos;
        simbolos += 1;
        k += 1 + dos as usize;
    }
    cifra && simbolos >= 2 && (dentro || minuscula)
}

/// Palabras largas que siguen a un prefijo de una letra en los nombres de la
/// programación («IAccessible», «QWidget», «GObject») y que la tabla de
/// lecturas del inglés no trae porque se leen por las reglas.
const TRAS_PREFIJO: &[&str] = &[
    "accessible", "enumerable", "unknown", "dispatch", "application", "object", "widget", "string", "button", "action", "service", "array",
    "window", "dialog", "query", "comparable", "disposable", "collection", "dictionary", "element", "document", "provider", "pattern",
    "automation", "handler", "manager", "factory", "builder", "reader", "writer", "stream", "buffer", "thread", "layout", "scroll", "slider",
    "splitter", "toolbar", "status", "progress", "message", "pixmap", "painter", "variant", "vector", "process", "socket", "server", "client",
    "network", "session", "settings", "locale", "translator", "command", "option", "options", "keyboard", "clipboard", "shortcut", "cursor",
    "validator", "completer", "calendar", "pointer", "plugin", "library", "resource", "wizard", "graphics", "commerce", "learning", "banking",
    "sports", "ticket", "health", "office", "store", "cloud", "tunes", "timer", "color", "point", "style", "model", "index", "table", "error",
];

/// «HOla», «OBrigado», «THe»: dos mayúsculas al empezar una palabra suelen ser
/// un dedo que tardó en soltar la tecla. No lo son «QWidget» o «XBox», que no
/// podrían empezar así una palabra, ni «GObject», «IAccessible» o «EMail»:
/// una letra de las que hacen de prefijo y una palabra inglesa.
/// ¿Es una palabra alemana con la «I» interior que nombra a hombres y mujeres
/// («LehrerInnen», «StudentIn»)? Se lee como «Lehrerinnen».
fn con_i_interior(tok: &[char]) -> bool {
    let n = tok.len();
    let cola = if tok.ends_with(&['I', 'n', 'n', 'e', 'n']) { 5 } else if tok.ends_with(&['I', 'n']) { 2 } else { return false };
    n >= cola + 3 && tok[0].is_uppercase() && tok[1..n - cola].iter().all(|c| c.is_lowercase())
}

fn parece_errata(tok: &[char]) -> bool {
    if tok.len() < 4 || !tok[0].is_uppercase() || !tok[1].is_uppercase() || !tok[2..].iter().all(|x| x.is_lowercase()) {
        return false;
    }
    let min = |x: char| tipografia::desnuda(x.to_lowercase().next().unwrap_or(x));
    let (a, b) = (min(tok[0]), min(tok[1]));
    if !es_vocal_basica(a) && !es_vocal_basica(b) {
        // Grupos con que sí empiezan palabras: «THe», «CHico», «TRes», «STill».
        return matches!(b, 'h' | 'l' | 'r')
            || a == 's' && matches!(b, 'c' | 'k' | 'm' | 'n' | 'p' | 'q' | 't' | 'w' | 'z')
            || matches!((a, b), ('p', 's') | ('k', 'n') | ('g', 'n') | ('t', 'w') | ('d', 'w') | ('z', 'w') | ('p', 'f') | ('t', 's'));
    }
    if (a, b) == ('q', 'u') || !matches!(a, 'i' | 'e' | 'o' | 'u' | 'c' | 'd' | 'g' | 'j' | 'k' | 'n' | 'q' | 't' | 'x') {
        return true;
    }
    let resto: String = tok[1..].iter().collect::<String>().to_lowercase();
    let inglesa = resto.len() >= 4
        && resto.is_ascii()
        && (TRAS_PREFIJO.contains(&resto.as_str()) || crate::lectura::en_us().is_some_and(|l| l.corta(&resto) == Some(false) || l.es_excepcion(&resto)));
    !inglesa
}

/// Abreviaturas de una sola letra, que casi siempre es una inicial: solo valen
/// ante lo que las distingue («p. 5», «s. XV», «D. Juan»). `antes` es lo que
/// hay delante de la letra y `resto`, lo que sigue al punto.
fn de_una_letra(codigo: &str, letra: char, antes: &[char], resto: &[char]) -> Option<&'static str> {
    let siguiente: Vec<char> = resto.iter().copied().skip_while(|x| matches!(x, ' ' | '\u{a0}')).take_while(|x| x.is_alphanumeric()).collect();
    let numero = siguiente.first().is_some_and(|x| x.is_ascii_digit());
    // Ningún siglo pasa del XXI: «S.L.» y «S. C.» no lo son.
    let romano = !siguiente.is_empty() && siguiente.iter().all(|x| matches!(x, 'I' | 'V' | 'X')) && (siguiente.len() > 1 || resto.first() == Some(&' '));
    // «D. Juan», pero «J. D. Salinger» y «D. H. Lawrence» son iniciales.
    let espacio = matches!(resto.first(), Some(' ' | '\u{a0}'));
    let mut previo = antes.iter().rev().skip_while(|x| x.is_whitespace());
    let tras_inicial = previo.next() == Some(&'.') && previo.take_while(|x| x.is_alphabetic()).count() == 1;
    let nombre = espacio && !tras_inicial && siguiente.len() > 1 && siguiente[0].is_uppercase() && siguiente[1].is_lowercase();
    match (codigo.get(..2)?, letra) {
        ("es" | "pt", 'p') if numero => Some("página"),
        ("ca", 'p') if numero => Some("pàgina"),
        ("gl", 'p') if numero => Some("páxina"),
        ("it", 'p') if numero => Some("pagina"),
        ("fr" | "en", 'p') if numero => Some("page"),
        ("de", 'S') if numero => Some("Seite"),
        ("es", 's' | 'S') if romano => Some("siglo"),
        ("ca", 's' | 'S') if romano => Some("segle"),
        ("gl" | "pt", 's' | 'S') if romano => Some("século"),
        ("it", 's' | 'S') if romano => Some("secolo"),
        ("es" | "gl", 'D') if nombre => Some("don"),
        ("pt", 'D') if nombre => Some(if dona(&siguiente.iter().collect::<String>()) { "dona" } else { "dom" }),
        ("fr", 'M') if nombre => Some("monsieur"),
        ("it", 'n') if numero => Some("numero"),
        ("fi", 'n') if numero => Some("noin"),
        ("fi", 's') if numero => Some("sivu"),
        ("fi", 'v') if numero => Some("vuonna"),
        _ => None,
    }
}

/// ¿Es de mujer un nombre portugués? «D. Maria», pero «D. Pedro».
fn dona(nombre: &str) -> bool {
    const OTRAS: &[&str] = &["Alice", "Beatriz", "Carmen", "Conceição", "Ester", "Inês", "Isabel", "Leonor", "Lourdes", "Luz", "Matilde", "Mercês", "Raquel", "Rute"];
    nombre.ends_with('a') || OTRAS.contains(&nombre)
}

/// ¿Es impronunciable como palabra? Sirve para las minúsculas: «nvda», «html»,
/// «txt» o «pdf» se deletrean aunque no vayan en mayúsculas.
fn impronunciable(w: &[char]) -> bool {
    let n = w.len();
    if !(2..=6).contains(&n) || !w.iter().all(|c| c.is_alphabetic()) {
        return false;
    }
    // «Škoda» se mira como «skoda».
    let min: Vec<char> = w.iter().map(|c| tipografia::desnuda(c.to_lowercase().next().unwrap_or(*c))).collect();
    let voc: Vec<bool> = min.iter().map(|&c| es_vocal_basica(c)).collect();
    if !voc.iter().any(|&v| v) {
        return true;
    }
    if n <= 5 && !voc[0] && !voc[1] {
        // Dos consonantes iniciales que ningún idioma del motor admite.
        let (a, b) = (min[0], min[1]);
        let admitido = matches!(b, 'l' | 'r' | 'h')
            || a == 's'
            || a == b
            || matches!(
                (a, b),
                ('p', 's') | ('p', 'n') | ('g', 'n') | ('m', 'n') | ('k', 'n') | ('t', 's') | ('t', 'z') | ('t', 'x')
                    | ('d', 'z') | ('q', 'u') | ('g', 'u') | ('t', 'w') | ('d', 'w') | ('k', 'w') | ('z', 'w')
                    | ('p', 'f') | ('l', 'y') | ('n', 'y') | ('c', 'z') | ('g', 'w') | ('x', 'c') | ('c', 't')
                    | ('p', 't') | ('k', 'v') | ('z', 'v') | ('d', 'j') | ('n', 'g') | ('c', 'k') | ('g', 'm')
            );
        return !admitido;
    }
    false
}

/// ¿Conviene deletrear esta palabra escrita toda en mayúsculas?
fn parece_sigla(w: &[char]) -> bool {
    let n = w.len();
    if !(2..=5).contains(&n) {
        return false;
    }
    let voc: Vec<bool> = w.iter().map(|&c| es_vocal_basica(c) && c.to_ascii_lowercase() != 'y').collect();
    let nv = voc.iter().filter(|&&v| v).count();
    if nv == 0 {
        return true;
    }
    if n <= 4 {
        let ini_cc = !voc[0] && !voc[1];
        let fin_cc = !voc[n - 1] && !voc[n - 2];
        if ini_cc || fin_cc {
            return true;
        }
    }
    false
}

/// ¿Está la palabra `c[i..j]` junto a otra escrita toda en mayúsculas y que no
/// parece una sigla? Así se escriben los rótulos.
fn rodeada_de_mayusculas(idioma: &dyn Idioma, c: &[char], i: usize, j: usize) -> bool {
    let rotulo = |w: &[char]| {
        let min: String = w.iter().collect::<String>().to_lowercase();
        w.len() >= 2
            && w.iter().all(|x| x.is_uppercase())
            && (w.len() >= 4 && !parece_sigla(w) || siglas::de_rotulo(idioma.codigo(), &min, idioma.atona(&min)))
    };
    let separa = |x: &char| matches!(x, ' ' | ',' | '¿' | '¡');
    let a = c[..i].iter().rev().take_while(|x| separa(x)).count();
    let previa = &c[..i - a];
    let n = previa.iter().rev().take_while(|x| x.is_alphabetic()).count();
    let b = c[j..].iter().take_while(|x| separa(x)).count();
    let sigue = &c[j + b..];
    let m = sigue.iter().take_while(|x| x.is_alphabetic()).count();
    a > 0 && rotulo(&previa[previa.len() - n..]) || b > 0 && rotulo(&sigue[..m])
}

/// ¿El «&» de `c[i]` une dos palabras («Tom & Jerry») o dos siglas («R&D»)?
fn une_palabras(c: &[char], i: usize) -> bool {
    if i == 0 || i + 1 >= c.len() {
        return false;
    }
    let palabra = |x: char| x.is_alphanumeric() || matches!(x, '.' | ')' | '(' | '"' | '«' | '»');
    if c[i - 1] == ' ' && c[i + 1] == ' ' {
        return i > 1 && palabra(c[i - 2]) && c.get(i + 2).is_some_and(|&x| palabra(x));
    }
    c[i - 1].is_uppercase() && c[i + 1].is_uppercase()
}

/// «2023-12-05T10:15»: la «T» que separa la fecha de la hora no se dice.
fn tras_la_te(c: &[char], fin: usize) -> usize {
    fin + (c.get(fin) == Some(&'T') && es_cifra(c, fin + 1)) as usize
}

/// Un programa puede mandar SSML («<speak>…</speak>»): se dice el texto y no
/// las etiquetas. Cada una se cambia por espacios, para que las posiciones
/// sigan siendo las del texto original, y `<break/>` por una coma.
fn quitar_ssml(c: &mut [char]) {
    let abre: String = c.iter().skip_while(|x| x.is_whitespace()).take(6).collect::<String>().to_lowercase();
    if abre != "<speak" {
        return;
    }
    let mut k = 0;
    while k < c.len() {
        let largo = match c[k] {
            '<' => c[k..].iter().position(|&x| x == '>').map_or(c.len() - k, |p| p + 1),
            '&' => match c[k..].iter().take(10).position(|&x| x == ';') {
                Some(p) => p + 1,
                None => 1,
            },
            _ => {
                k += 1;
                continue;
            }
        };
        let t: String = c[k..k + largo].iter().collect::<String>().to_lowercase();
        let queda = match t.as_str() {
            "&lt;" => '<',
            "&gt;" => '>',
            "&quot;" => '"',
            "&apos;" => '\'',
            _ if t.starts_with('&') => '&',
            _ if t.starts_with("<break") || t.starts_with("</p>") || t.starts_with("</s>") => ',',
            _ => ' ',
        };
        c[k..k + largo].fill(' ');
        c[k] = queda;
        // La coma, pegada a la palabra anterior.
        if queda == ',' && k > 0 && c[k - 1].is_whitespace() {
            c.swap(k, k - 1);
        }
        k += largo;
    }
}

/// Una palabra de la cláusula en curso.
struct Dicha {
    palabra: String,
    /// Primero de sus sonidos.
    inicio: usize,
    /// Su clase para la melodía.
    clase: u8,
    /// 0 débil, 1 fuerte y 2 fuerte con la vocal entera.
    fuerza: u8,
    /// Va unida con guion a la palabra anterior: «parle-moi».
    guion: bool,
    /// Es otra parte de la palabra anterior: «Braille-Zeile».
    compuesta: bool,
    /// Lleva un guion colgando: «Vor- und Nachteile».
    colgante: bool,
    /// Es el nombre de una letra de una sigla: la «i» de «API» no es el
    /// pronombre «I» ni la «u» de «UE» una conjunción.
    letra: bool,
}

struct Analizador<'a> {
    aj: &'a Ajustes,
    dicc: &'a Diccionario,
    base: &'static dyn Idioma,
    idioma: &'static dyn Idioma,
    local: Local,
    modo_caracter: bool,
    /// Se ha pedido con `ESC{c=0}` que una letra sola se lea como palabra.
    por_palabras: bool,
    cl: Clausula,
    /// Palabras de la cláusula en curso.
    dichas: Vec<Dicha>,
    /// Palabra anterior de la misma cláusula, para los enlaces.
    previa: String,
    /// La que iba delante de `previa` en la misma frase, o nada.
    antepenultima: String,
    /// La palabra anterior se ha leído con la tabla de extranjerismos.
    extranjera: bool,
    /// Vocal tónica de la última palabra, aunque en la frase vaya sin acento.
    tonica: Option<usize>,
    /// ¿La palabra que se está leyendo lleva mayúscula inicial?
    mayuscula: bool,
    /// Lo que viene es otro elemento de una lista: véase `separar`.
    separada: bool,
    /// Un guion une lo que viene con la palabra anterior («faut-il»).
    guion: bool,
    /// Ese guion iba tras una cifra («5-Tage-Woche»).
    guion_tras_cifra: bool,
    /// La palabra que viene es parte de la anterior: «You» + «Tube».
    pegada: bool,
    /// La palabra anterior iba tras un guion.
    tras_guion: bool,
    /// La palabra anterior es la primera de la oración.
    abre: bool,
    salida: Vec<Clausula>,
    /// Con qué signo se cierra la cláusula en curso, cuando importa para las
    /// coletillas; lo pone quien va a llamar a `cerrar`.
    cierre: Cierre,
    /// Con cuál se cerró la última cláusula de `salida`.
    cierre_previo: Cierre,
    /// Si está presente, recoge las palabras dichas (para pruebas y diagnóstico).
    traza: Option<String>,
}

/// El signo que cierra una cláusula, para saber si lo que sigue puede ir
/// pegado a ella como una coletilla.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Cierre {
    /// Un punto, un guion, un paréntesis o cualquier otro.
    #[default]
    Otro,
    /// Una coma: «Abre la ventana, por favor.».
    Coma,
    /// Una raya, un guion suelto, un paréntesis o unos puntos suspensivos:
    /// «No lo sé —dijo.», «Abre... por favor.».
    Raya,
    /// Una interrogación o una exclamación tras las que sigue la oración:
    /// «¿Vienes? preguntó ella.».
    Interior,
}

/// Comillas con que puede acabar una cita.
fn cierra_cita(x: char) -> bool {
    matches!(x, '"' | '”' | '“' | '»' | '«' | '’' | '\'')
}

/// ¿Lo primero que hay desde ahí, sin contar blancos ni comillas, es un signo
/// de puntuación?
fn ante_un_signo(c: &[char], desde: usize) -> bool {
    let sig = c[desde.min(c.len())..].iter().find(|x| !(x.is_whitespace() || cierra_cita(**x)));
    sig.is_some_and(|x| matches!(x, '.' | ',' | ';' | ':' | '!' | '?' | '…'))
}

/// Tras una interrogación o una exclamación (`desde` es lo que hay detrás):
/// si la oración sigue, y entonces si justo ahí acaba una cita. La oración
/// sigue si hay una coma o si lo primero que viene es una minúscula: «¿Vienes?
/// preguntó ella.», «What? no way.», "Stop!" she said.
fn sigue_la_oracion(c: &[char], desde: usize) -> Option<bool> {
    let cita = c.get(desde).is_some_and(|x| cierra_cita(*x));
    let mut coma = false;
    let mut k = desde;
    while let Some(&x) = c.get(k) {
        // « Tu viens ? » demanda-t-elle. La comilla suelta, con un espacio a
        // cada lado, sí cierra la oración.
        let suelta = cierra_cita(x) && k > desde && c[k - 1].is_whitespace() && c.get(k + 1).is_none_or(|y| y.is_whitespace());
        if x == ',' {
            coma = true;
        } else if suelta || !(x.is_whitespace() || cierra_cita(x) || matches!(x, '(' | ')' | '[' | ']' | '.' | '…' | ';' | ':')) {
            break;
        }
        k += 1;
    }
    (coma || c.get(k).is_some_and(|x| x.is_lowercase())).then_some(cita)
}

impl<'a> Analizador<'a> {
    fn nueva_clausula(&self) -> Clausula {
        let mut c = Clausula::nueva(Tonema::Punto);
        c.local = self.local;
        c.rasgos = self.idioma.rasgos();
        c
    }

    /// Termina la cláusula en curso con el tonema y la pausa indicados.
    fn cerrar(&mut self, tonema: Tonema, pausa_ms: f32) {
        let cierre = match std::mem::take(&mut self.cierre) {
            Cierre::Otro if tonema == Tonema::Suspensivos => Cierre::Raya,
            c => c,
        };
        if self.cl.segs.is_empty() {
            // Sin sonido: las marcas pendientes pasan a la cláusula siguiente,
            // pero una pausa explícita sí se conserva.
            if pausa_ms > 0.0 && tonema == Tonema::Continua {
                let marcas = std::mem::take(&mut self.cl.marcas);
                let mut c = self.nueva_clausula();
                c.tonema = Tonema::Continua;
                c.pausa_ms = pausa_ms;
                c.marcas = marcas;
                self.salida.push(c);
            } else if let Some(u) = self.salida.last_mut() {
                // Varios signos seguidos: prevalece la pausa más larga. Pero
                // no tras una interrogación a la que la oración sigue, que ya
                // tiene la suya: "Stop!", she said. «¿Vienes?; no sé.».
                let interior = self.cierre_previo == Cierre::Interior;
                if u.pausa_ms < pausa_ms && self.cl.marcas.is_empty() && tonema != Tonema::Continua && !interior {
                    u.pausa_ms = pausa_ms;
                }
                // «(Seis), hän kertoi.»: lo que cuenta es la coma.
                if cierre == Cierre::Coma && self.cierre_previo != Cierre::Interior {
                    self.cierre_previo = Cierre::Coma;
                }
            }
            self.dichas.clear();
            return;
        }
        let mut tonema = tonema;
        if tonema == Tonema::Interrogacion {
            let modo = self.aj.leer(param::PREGUNTAS);
            // Donde la voz ya sabe subirlas todas, no hace falta forzarla.
            let suben = modo != 0 && self.idioma.preguntas_suben();
            let sube = modo == 1 && !suben;
            (self.cl.matiz.sube, self.cl.matiz.suben) = (sube, suben);
            let pregunta = |p: &Dicha| self.idioma.interrogativa(&p.palabra);
            let parcial = match &self.dichas[..] {
                [a, ..] if pregunta(a) => Some(0),
                [a, b, ..] if self.idioma.ante_interrogativa(&a.palabra) && pregunta(b) => Some(1),
                _ => None,
            };
            if let Some(k) = parcial {
                let (p, sitio) = (&self.dichas[k], self.sitio(k));
                if !sube && !suben {
                    tonema = Tonema::InterrogacionParcial;
                }
                let abre = sitio.start == 0;
                if let Some(segs) = self.cl.segs.get_mut(sitio.clone()) {
                    self.idioma.al_preguntar(&p.palabra, abre, segs);
                }
                // «Como estás?»: en gallego se escribe igual que la que no pregunta.
                let clase = self.idioma.clases().and_then(|t| t.pregunta(&p.palabra));
                if let (Some(clase), Some(segs)) = (clase, self.cl.segs.get_mut(sitio)) {
                    for s in segs.iter_mut() {
                        (s.lexica, s.tonal, s.contenido) = (clase, 0, true);
                    }
                    let nucleos: Vec<usize> = (0..segs.len()).filter(|&k| segs[k].fon.es_nucleo()).collect();
                    if let (false, Some(&k)) = (segs.iter().any(|s| s.acento == 1), nucleos.iter().rev().nth(1).or(nucleos.last())) {
                        segs[k].acento = 1;
                    }
                }
            }
        }
        self.repartir_fuerza(tonema);
        self.fundir_compuestos();
        if let Some(t) = self.traza.as_mut() {
            t.push_str(match tonema {
                Tonema::Punto => ".",
                Tonema::Coma => ",",
                Tonema::Interrogacion => "?",
                Tonema::InterrogacionParcial => "¿?",
                Tonema::Exclamacion => "!",
                Tonema::DosPuntos => ":",
                Tonema::Suspensivos => "...",
                Tonema::Continua => "",
            });
        }
        self.acentuar_final();
        self.pegar_coletilla(tonema, cierre);
        let mut siguiente = self.nueva_clausula();
        siguiente.matiz.sigue = tonema == Tonema::Coma;
        siguiente.matiz.tras_breve = matches!(tonema, Tonema::Coma | Tonema::Suspensivos);
        let mut c = std::mem::replace(&mut self.cl, siguiente);
        c.tonema = tonema;
        c.pausa_ms = pausa_ms;
        // «Stop, and go.»: si esta empieza por una palabra átona, la anterior
        // lo sabe.
        let primera = c.segs.iter().skip(1).position(|s| s.ini_palabra).map_or(c.segs.len(), |k| k + 1);
        let fuerte = self.dichas.first().is_some_and(|p| self.idioma.abre_con_fuerza(&p.palabra));
        if let Some(anterior) = self.salida.last_mut() {
            anterior.matiz.ante_atona = !fuerte && !c.segs[..primera].iter().any(|s| s.acento == 1);
        }
        self.salida.push(c);
        self.cierre_previo = cierre;
        self.dichas.clear();
    }

    /// «Abre la ventana, por favor.», «No lo sé, dijo Juan.», «¿Vienes?
    /// preguntó ella.»: ante una coletilla la pausa anterior se queda en la
    /// tercera parte de la de una coma.
    fn pegar_coletilla(&mut self, tonema: Tonema, cierre: Cierre) {
        let previo = self.cierre_previo;
        if previo == Cierre::Otro || self.dichas.is_empty() {
            return;
        }
        let coma = self.pausa(Tonema::Coma);
        let codigo = self.idioma.codigo();
        let palabras: Vec<&str> = self.dichas.iter().map(|p| p.palabra.as_str()).collect();
        let Some(c) = crate::coletillas::buscar(codigo, &palabras) else { return };
        // Con ella acaba la frase, y no solo una parte.
        let cierra = matches!(cierre, Cierre::Otro | Cierre::Raya) && matches!(tonema, Tonema::Punto | Tonema::Interrogacion | Tonema::InterrogacionParcial | Tonema::Exclamacion | Tonema::Suspensivos);
        let decir = c.clase == Clase::Decir;
        let tras = match previo {
            Cierre::Coma => true,
            // «¿Vienes? ella preguntó.», y no «¿Vienes? dijo.».
            Cierre::Interior => decir && palabras.len() >= 2 && crate::coletillas::tras_pregunta(codigo),
            Cierre::Raya => crate::coletillas::tras_raya(codigo),
            Cierre::Otro => false,
        };
        let vale = tras && (c.cuando == Cuando::Siempre || cierra);
        let Some(anterior) = self.salida.last_mut().filter(|u| vale && !u.segs.is_empty()) else { return };
        let queda = if c.clase == Clase::Vocativo { crate::coletillas::BREVE_VOCATIVO } else { crate::coletillas::BREVE };
        anterior.pausa_ms = anterior.pausa_ms.min(coma * queda);
        anterior.matiz.ante_coletilla = true;
        // En francés acaba entonces como ante un punto.
        anterior.matiz.como_punto = crate::coletillas::como_punto(codigo, c.clase);
        self.cl.matiz.coletilla = true;
    }

    /// Dónde están los sonidos de la palabra `k` de la cláusula.
    fn sitio(&self, k: usize) -> std::ops::Range<usize> {
        let fin = self.dichas.get(k + 1).map_or(self.cl.segs.len(), |p| p.inicio);
        self.dichas[k].inicio.min(fin)..fin
    }

    /// Deja fuertes o débiles las palabras pequeñas según las que tienen
    /// alrededor: «What is it?», «I know what it is».
    fn repartir_fuerza(&mut self, tonema: Tonema) {
        let Some(f) = self.idioma.fuerza() else { return };
        let acentuada = |a: &Self, k| a.cl.segs[a.sitio(k)].iter().any(|s| s.acento == 1);
        let mut vistas: Vec<_> = self.dichas.iter().enumerate().map(|(k, p)| f.vista(&p.palabra, p.clase, acentuada(self, k), p.guion)).collect();
        let entorno = Entorno { tonema, sigue: self.cl.matiz.sigue };
        for k in 0..vistas.len() {
            let es = acentuada(self, k);
            // «Vor- und Nachteile», «Nicht-Mitglieder»: es parte de una palabra
            // mayor y lleva su acento.
            let entera = self.dichas[k].letra
                || self.idioma.fuerte_con_guion() && (self.dichas[k].colgante || self.dichas.get(k + 1).is_some_and(|p| p.compuesta) && !self.dichas[k].compuesta);
            let al_final = k > 0 && k + 1 == vistas.len() && tonema != Tonema::Continua && self.idioma.fuerte_al_final(&self.dichas[k].palabra);
            let debe = f.decidir(&vistas, k, entorno).unwrap_or(es as u8).max((entera || al_final) as u8);
            if (debe > 0) != es {
                self.cambiar_fuerza(k, debe > 0);
            }
            vistas[k].fuerte = debe > 0;
            self.dichas[k].fuerza = debe;
        }
        // Con la cláusula entera ya se sabe cómo suena cada palabra pequeña.
        if self.idioma.remata() {
            let c: Vec<_> = self.dichas.iter().map(|p| Puesta { palabra: &p.palabra, fuerza: p.fuerza, clase: p.clase, guion: p.guion }).collect();
            let mut segs: Vec<_> = (0..c.len()).map(|k| self.cl.segs[self.sitio(k)].to_vec()).collect();
            let arranque = match self.cl.matiz {
                m if m.inciso => Arranque::Inciso,
                m if m.sigue => Arranque::Coma,
                _ => Arranque::Frase,
            };
            let cambiadas = self.idioma.rematar(&c, &mut segs, arranque);
            for k in cambiadas {
                self.cambiar_sonidos(k, std::mem::take(&mut segs[k]));
            }
        }
    }

    /// Pasa la palabra `k` a su forma fuerte o débil.
    fn cambiar_fuerza(&mut self, k: usize, fuerte: bool) {
        let sitio = self.sitio(k);
        let ante_vocal = self.cl.segs.get(sitio.end).is_some_and(|s| s.fon.es_vocal());
        let palabra = &self.dichas[k].palabra;
        let mut v = self.cl.segs[sitio.clone()].to_vec();
        let Some(primero) = v.first().copied() else { return };
        let nucleos = |v: &[Seg]| (0..v.len()).filter(|&i| v[i].fon.es_nucleo()).collect::<Vec<_>>();
        let lectura = self.idioma.lectura_aprendida();
        let formas = lectura.and_then(|l| l.forma(palabra, fuerte, ante_vocal).zip(l.forma(palabra, !fuerte, ante_vocal)));
        match formas {
            // Con las mismas consonantes solo cambia la vocal, y lo que hizo el
            // enlace con la palabra siguiente se queda como está.
            Some((n, o)) if n.len() == o.len() && nucleos(&n).len() == nucleos(&v).len() => {
                for (i, j) in nucleos(&v).into_iter().zip(nucleos(&n)) {
                    (v[i].fon, v[i].acento, v[i].largo, v[i].nasal) = (n[j].fon, n[j].acento, n[j].largo, n[j].nasal);
                }
            }
            Some((mut n, o)) => {
                // «for a», «what is»: la erre añadida y la «t» de golpe siguen ahí.
                let golpe = v.len() >= o.len() && !o.is_empty() && v[o.len() - 1].fon == Fon::R;
                if let (true, Some(s)) = (golpe, n.last_mut().filter(|s| matches!(s.fon, Fon::T | Fon::D))) {
                    s.fon = Fon::R;
                }
                n.extend(v.iter().skip(o.len()).filter(|s| matches!(s.fon, Fon::Ra | Fon::Glo)));
                // «Chez nous on mange» [nuz ɔ̃]: la forma fuerte no trae la
                // consonante del enlace, que ya estaba hecho.
                if let (true, Some(&enlace), Some(&vieja)) = (ante_vocal && fuerte && v.len() == o.len() && o.len() == n.len() + 1, v.last(), o.last()) {
                    if !enlace.fon.es_vocal() && enlace.fon == vieja.fon && n.last().is_some_and(|s| s.fon != enlace.fon) {
                        n.push(Seg { acento: 0, ini_palabra: false, ..enlace });
                    }
                }
                // «Where are» [wɛəɹ ɑ]: la forma débil la llevaba dentro.
                if let (Some(&erre), Some(s)) = (v.last().filter(|s| s.fon == Fon::Ra && ante_vocal), n.last()) {
                    if s.fon.es_vocal() {
                        n.push(erre);
                    }
                }
                v = n;
            }
            None => v.iter_mut().filter(|s| s.fon.es_nucleo()).for_each(|s| s.acento = 0),
        }
        // Sin forma propia, o con una que no dice dónde va el acento («mir»).
        if fuerte && v.iter().all(|s| s.acento != 1) {
            let mut sola = Vec::with_capacity(12);
            self.idioma.fonemas(palabra, &mut sola);
            let tonico = nucleos(&sola).iter().position(|&i| sola[i].acento == 1).unwrap_or(0);
            if let Some(&i) = nucleos(&v).get(tonico) {
                v[i].acento = 1;
            }
        }
        v[0].ini_palabra = primero.ini_palabra;
        for s in v.iter_mut() {
            (s.contenido, s.tonal, s.lexica) = (fuerte, 0, self.dichas[k].clase);
        }
        self.cambiar_sonidos(k, v);
    }

    /// Pone otros sonidos a la palabra `k`; lo que va detrás cambia de sitio.
    fn cambiar_sonidos(&mut self, k: usize, v: Vec<Seg>) {
        let sitio = self.sitio(k);
        let (antes, ahora) = (sitio.end, sitio.start + v.len());
        let mover = |i: usize| if i >= antes { i - antes + ahora } else { i.min(ahora) };
        self.tonica = match self.tonica {
            Some(t) if sitio.contains(&t) => v.iter().position(|s| s.acento == 1).map(|j| sitio.start + j),
            t => t.map(mover),
        };
        self.dichas[k + 1..].iter_mut().for_each(|p| p.inicio = mover(p.inicio));
        self.cl.marcas.iter_mut().for_each(|m| m.0 = mover(m.0));
        self.cl.segs.splice(sitio, v);
    }

    /// Una frase hecha solo de palabras átonas («para», «con los») acentúa la
    /// última: así suenan sueltas, por ejemplo al leer palabra por palabra.
    fn acentuar_final(&mut self) {
        let segs = &mut self.cl.segs;
        if segs.iter().any(|s| s.acento == 1) {
            return;
        }
        let ini = segs.iter().rposition(|s| s.ini_palabra).unwrap_or(0);
        let nucleos: Vec<usize> = (ini..segs.len()).filter(|&k| segs[k].fon.es_nucleo()).collect();
        let tonica = self.tonica.filter(|k| nucleos.contains(k)).or_else(|| nucleos.iter().rev().nth(1).or(nucleos.last()).copied());
        if let Some(k) = tonica {
            segs[k].acento = 1;
            for s in &mut segs[ini..] {
                s.contenido = true;
                s.tonal = 0;
                s.lexica = 0;
            }
        }
    }

    fn pausa(&self, tonema: Tonema) -> f32 {
        let frase = self.aj.n(param::PAUSA_FRASE) * 2.0;
        let coma = self.aj.n(param::PAUSA_COMA) * 2.0;
        let global = self.aj.n(param::PAUSAS) * 2.0;
        // Medidas de la voz de referencia a velocidad normal: 400 ms tras
        // punto, dos puntos, interrogación y exclamación; 250 tras punto y
        // coma; 150 tras coma y puntos suspensivos (3 ms van en la cola con
        // que se apaga la voz). Con la velocidad se acortan como el habla.
        let base = match tonema {
            Tonema::Punto => 397.0 * frase,
            Tonema::Interrogacion | Tonema::InterrogacionParcial | Tonema::Exclamacion => 397.0 * frase,
            Tonema::Suspensivos => 147.0 * coma,
            Tonema::DosPuntos => 247.0 * coma,
            Tonema::Coma => 147.0 * coma,
            Tonema::Continua => 0.0,
        };
        base * global
    }

    /// Pausa tras los dos puntos: tan larga como la del punto, aunque la
    /// entonación sea la del punto y coma.
    fn pausa_dos_puntos(&self) -> f32 {
        self.pausa(Tonema::DosPuntos) * (397.0 / 247.0)
    }

    /// Añade una palabra ya en minúsculas.
    fn palabra(&mut self, w: &str) {
        if w.is_empty() {
            return;
        }
        if self.cl.segs.len() > 600 {
            // Texto sin puntuación: se corta para no acumular memoria ni retraso.
            self.cerrar(Tonema::Continua, 0.0);
        }
        let mut antes = self.cl.segs.len();
        let mut fundida = false;
        // Lo anterior solo cuenta si está en la misma frase y sin corte por medio.
        let seguida = antes > 0 && !self.previa.is_empty() && self.cl.segs[antes - 1].fon != Fon::Glo;
        let guion = std::mem::take(&mut self.guion) && seguida;
        let tras_cifra = std::mem::take(&mut self.guion_tras_cifra);
        let pegada = std::mem::take(&mut self.pegada);
        let extranjera = self.aj.si(param::EXTRANJERISMOS)
            && extranjerismos::cabe(self.idioma, w, &self.previa)
            && extranjerismos::leer(self.idioma, w, &mut self.cl.segs);
        if !extranjera {
            let propia = tipografia::africada(self.idioma.codigo(), w);
            let literal = if self.aj.si(param::EXTRANJERISMOS) { None } else { self.idioma.sin_extranjerismos() };
            literal.unwrap_or(self.idioma).fonemas_en(propia.as_deref().unwrap_or(w), if seguida { &self.previa } else { "" }, self.mayuscula, &mut self.cl.segs);
        }
        if self.cl.segs.len() == antes {
            return;
        }
        if std::mem::take(&mut self.separada) && antes > 0 && self.cl.segs[antes].fon.es_vocal() && self.cl.segs[antes - 1].fon == self.cl.segs[antes].fon {
            self.cl.segs.insert(antes, Seg::nuevo(Fon::Glo));
            antes += 1;
        }
        if antes == 0 && self.cl.matiz.sigue && self.idioma.conjuncion_debil(w) {
            // «, y», «, pero»: la coma anterior no hace subir el tono.
            if let Some(u) = self.salida.last_mut() {
                u.matiz.coma_debil = u.tonema == Tonema::Coma;
            }
        }
        if seguida {
            antes = self.idioma.releer(&self.antepenultima, &self.previa, w, &mut self.cl.segs, antes);
            // El enlace del francés se guía por la ortografía de la palabra anterior.
            if !(self.extranjera && self.idioma.codigo().starts_with("fr")) {
                let v = Vecinas {
                    previa: &self.antepenultima,
                    anterior: &self.previa,
                    actual: w,
                    guion,
                    tras_guion: self.tras_guion,
                    abre: self.abre,
                };
                let ahora = self.idioma.enlazar_vecinas(&v, &mut self.cl.segs, antes);
                // «Vint-i-una»: las dos son una palabra y ya lleva su acento.
                fundida = ahora < antes && self.cl.segs[ahora..].iter().any(|s| s.acento == 1);
                antes = ahora;
            }
            std::mem::swap(&mut self.antepenultima, &mut self.previa);
        } else {
            self.antepenultima.clear();
        }
        self.extranjera = extranjera;
        self.tras_guion = guion;
        self.abre = antes == 0 && !matches!(self.salida.last(), Some(u) if matches!(u.tonema, Tonema::Coma | Tonema::Continua));
        self.previa.clear();
        self.previa.push_str(w);
        if let Some(t) = self.traza.as_mut() {
            if !t.is_empty() && !t.ends_with(' ') {
                t.push(' ');
            }
            t.push_str(w);
        }
        // «Braille-Zeile»: en alemán es una sola palabra. Se funden al cerrar
        // la cláusula, cuando cada parte ya está leída y con su fuerza.
        let compuesta = (guion && !tras_cifra && self.idioma.une_los_compuestos() || pegada) && antes > 0 && antes < self.cl.segs.len() && !self.dichas.is_empty();
        // Una palabra puede fundirse con la anterior: «est-ce» [ɛs].
        if let Some(s) = self.cl.segs.get_mut(antes) {
            s.ini_palabra = true;
        }
        if antes < self.cl.segs.len() {
            self.tonica = self.cl.segs[antes..].iter().position(|s| s.acento == 1).map(|k| antes + k);
        }
        if self.idioma.atona(w) && !fundida {
            for s in self.cl.segs[antes..].iter_mut() {
                s.acento = 0;
                s.contenido = false;
            }
        } else {
            let clase = self.idioma.clase_tonal(w);
            if clase != 0 {
                for s in self.cl.segs[antes..].iter_mut() {
                    s.tonal = clase;
                }
            }
        }
        let mut clase = 0;
        if let Some(clases) = self.idioma.clases() {
            // La mayúscula que abre la frase no dice nada de la palabra.
            let mayuscula = self.mayuscula && antes > 0;
            // Lo que va antes del apóstrofo («l'option») es otra palabra.
            let elide = !self.idioma.codigo().starts_with("en") && !self.idioma.codigo().starts_with("de");
            let (prefijo, base) = match w.find('\'') {
                Some(k) if elide && k + 1 < w.len() => w.split_at(k + 1),
                _ => ("", w),
            };
            clase = clases.de(base, mayuscula);
            self.cl.segs[antes..].iter_mut().for_each(|s| s.lexica = clase);
            if let (false, Some(s)) = (prefijo.is_empty(), self.cl.segs.get_mut(antes)) {
                s.lexica = clases.de(prefijo, false);
            }
        }
        self.dichas.push(Dicha { palabra: w.to_string(), inicio: antes, clase, fuerza: 0, guion, compuesta, colgante: false, letra: false });
    }

    /// Dice los trozos de una palabra escrita con mayúsculas en medio: las
    /// siglas, como siglas («HTML» + «element»), y las palabras, como palabras.
    fn decir_mixta(&mut self, tok: &[char], trozos: &[usize]) {
        let codigo = self.idioma.codigo();
        let fin = |n: usize| trozos.get(n + 1).copied().unwrap_or(tok.len());
        let nombre = |a: usize, b: usize| b - a >= 2 && tok[a].is_uppercase() && tok[a + 1..b].iter().all(|x| x.is_lowercase());
        // «YouTube», «iPhone»: dos partes que son una sola palabra.
        let una = trozos.len() == 2
            && self.idioma.une_las_jorobas()
            && nombre(trozos[1], tok.len())
            && (nombre(0, trozos[1]) || trozos[1] == 1 && tok[0].is_lowercase());
        let mut deletreada = false;
        for (n, &a) in trozos.iter().enumerate() {
            let parte = &tok[a..fin(n)];
            let w: String = parte.iter().collect::<String>().to_lowercase().replace('’', "'");
            let mayusculas = parte.iter().all(|x| x.is_uppercase());
            let sigla = mayusculas && (parte.len() == 1 || siglas::decide(codigo, &w, false).unwrap_or_else(|| self.idioma.sigla(parte)));
            // «My» y «Py» se leen: aquí la «y» hace de vocal.
            let muda = parte.len() >= 2 && impronunciable(parte) && !w.contains('y') && self.dicc.get(&w).is_none();
            let deletrea = self.aj.si(param::SIGLAS) && (sigla || muda);
            if n > 0 && (deletrea || deletreada) {
                self.separar();
            }
            if deletrea {
                self.deletrear_palabra(parte);
            } else {
                self.pegada = una && n == 1;
                self.palabra(&w);
            }
            deletreada = deletrea;
        }
    }

    /// «Braille-Zeile», «Schritt-für-Schritt-Anleitung»: lo que va tras el
    /// guion es parte de la palabra anterior. El acento principal se queda en la
    /// primera parte; las demás lo llevan secundario, y ninguno las palabras
    /// pequeñas de dentro («für», «zu»).
    fn fundir_compuestos(&mut self) {
        for k in 1..self.dichas.len() {
            if !self.dichas[k].compuesta {
                continue;
            }
            let sitio = self.sitio(k);
            if sitio.is_empty() || sitio.start == 0 {
                continue;
            }
            let anterior = self.cl.segs[sitio.start - 1];
            let debil = self.idioma.atona_en_compuesto(&self.dichas[k].palabra);
            let mut v = self.cl.segs[sitio.clone()].to_vec();
            // «Baden-Württemberg», «rot-grün»: el acento principal va en la segunda.
            let al_final = !self.dichas[k - 1].compuesta
                && !self.dichas.get(k + 1).is_some_and(|p| p.compuesta)
                && self.idioma.compuesto_agudo(&self.dichas[k - 1].palabra, &self.dichas[k].palabra);
            if al_final {
                let primera = self.sitio(k - 1);
                self.cl.segs[primera].iter_mut().filter(|s| s.acento == 1).for_each(|s| s.acento = 2);
            }
            // La parte de en medio que ya lleva un acento secundario se queda
            // solo con ese: «Ein-Buchstaben-Navigation».
            let en_medio = self.dichas.get(k + 1).is_some_and(|p| p.compuesta) && v.iter().any(|s| s.acento == 2);
            for s in v.iter_mut() {
                s.acento = match s.acento {
                    _ if debil => 0,
                    1 if al_final => 1,
                    1 if en_medio => 0,
                    1 => 2,
                    a => a,
                };
                (s.ini_palabra, s.contenido, s.tonal, s.lexica) = (false, anterior.contenido, anterior.tonal, anterior.lexica);
            }
            // «PIN-Nummern» [pɪnːʊmɐn]: dos consonantes iguales se dicen como una larga.
            if !anterior.fon.es_vocal() && v[0].fon == anterior.fon && v.len() > 1 {
                v.remove(0);
                self.cl.segs[sitio.start - 1].largo = true;
            }
            self.cambiar_sonidos(k, v);
        }
    }

    /// Dice un texto formado solo por palabras separadas por espacios.
    fn decir(&mut self, texto: &str) {
        for w in texto.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '·')).filter(|w| !w.is_empty()) {
            let min = w.to_lowercase();
            self.palabra(&min);
        }
    }

    /// Pequeño corte entre elementos que no deben fundirse.
    fn corte(&mut self) {
        if !self.cl.segs.is_empty() && self.cl.segs.last().map(|s| s.fon) != Some(Fon::Glo) {
            self.cl.segs.push(Seg::nuevo(Fon::Glo));
        }
    }

    /// Lo que sigue es otro elemento de una lista (cifras, letras, símbolos): va
    /// de corrido, pero no se enlaza ni se debilita con lo anterior. Solo hay
    /// corte si se juntan dos vocales iguales («a a»).
    fn separar(&mut self) {
        if !self.previa.is_empty() && !self.previa.ends_with('.') {
            self.previa.push('.');
        }
        self.separada = true;
    }

    fn digitos(&mut self, d: &[char]) {
        for (k, &c) in d.iter().enumerate() {
            if let Some(v) = c.to_digit(10) {
                if k > 0 {
                    self.separar();
                }
                let t = self.idioma.cardinal(v as u64, false);
                self.decir(&t);
            }
        }
    }

    /// Dice un entero escrito con cifras, según el modo de lectura de números.
    fn entero(&mut self, d: &[char], ante_nombre: Option<bool>) {
        if d.is_empty() {
            return;
        }
        let modo = self.aj.leer(param::NUMEROS);
        if modo == 1 {
            self.digitos(d);
            return;
        }
        if modo == 2 && d.len() > 2 {
            let mut k = 0;
            if d.len() % 2 == 1 {
                self.digitos(&d[..1]);
                k = 1;
            }
            while k < d.len() {
                self.separar();
                let par = &d[k..k + 2];
                if par[0] == '0' {
                    self.digitos(par);
                } else {
                    let v = par[0].to_digit(10).unwrap_or(0) * 10 + par[1].to_digit(10).unwrap_or(0);
                    let t = self.idioma.cardinal(v as u64, false);
                    self.decir(&t);
                }
                k += 2;
            }
            return;
        }
        // «007», «0123»: con ceros delante es una clave y se dice cifra a cifra.
        if d.len() > 1 && d[0] == '0' {
            self.digitos(d);
            return;
        }
        let Some(v) = valor(d) else {
            self.digitos(d);
            return;
        };
        let t = match ante_nombre {
            Some(fem) => self.idioma.cardinal_ante(v, fem),
            None => self.idioma.cardinal(v, false),
        };
        self.decir(&t);
    }

    fn nombre_simbolo(&self, c: char) -> Option<String> {
        if let Some(n) = self.idioma.simbolo(c) {
            return Some(n.to_string());
        }
        let mut b = [0u8; 4];
        if let Some(n) = self.idioma.emojis().buscar(c.encode_utf8(&mut b)) {
            return Some(n.to_string());
        }
        if !std::ptr::eq(self.idioma as *const dyn Idioma as *const u8, self.base as *const dyn Idioma as *const u8) {
            if let Some(n) = self.base.emojis().buscar(c.encode_utf8(&mut b)) {
                return Some(n.to_string());
            }
        }
        None
    }

    /// Lo dicho desde `desde` son nombres de letras: no se debilitan en la frase.
    fn son_letras(&mut self, desde: usize) {
        let desde = desde.min(self.dichas.len());
        self.dichas[desde..].iter_mut().for_each(|p| p.letra = true);
    }

    /// Deletrea una palabra letra a letra con los nombres del idioma.
    fn deletrear_palabra(&mut self, tok: &[char]) {
        let dichas = self.dichas.len();
        self.letra_a_letra(tok);
        // Una sola letra puede ser también una palabra («la tecla a»).
        if tok.len() > 1 {
            self.son_letras(dichas);
        }
    }

    fn letra_a_letra(&mut self, tok: &[char]) {
        for (k, &x) in tok.iter().enumerate() {
            if k > 0 {
                self.separar();
            }
            let min = x.to_lowercase().next().unwrap_or(x);
            let nombre = self.idioma.letra(min);
            match nombre {
                // «DFÜ» es «de ef ü»; suelta, la letra se dice «u Umlaut».
                Some(_) if matches!(min, 'ä' | 'ö' | 'ü') && self.idioma.codigo().starts_with("de") => self.palabra(&min.to_string()),
                Some(t) => self.nombrar(&t),
                None => self.letra_ajena(min),
            }
        }
    }

    /// Dice una palabra con letras que el idioma no tiene, escrita con las
    /// suyas, o las letras griegas de una fórmula. Devuelve si lo era.
    fn ajena(&mut self, tok: &[char], min: &str) -> bool {
        let codigo = self.idioma.codigo();
        if tok.iter().any(|&x| tipografia::letra_griega(codigo, x).is_some()) && !tipografia::palabra_griega(tok) {
            // «Δt» son dos letras, y «μTorrent», una letra y una palabra.
            let mut k = 0;
            while k < tok.len() {
                let resto = tok[k..].iter().take_while(|&&x| tipografia::letra_griega(codigo, x).is_none()).count();
                if k > 0 {
                    self.separar();
                }
                if resto > 1 {
                    self.palabra(&tok[k..k + resto].iter().collect::<String>().to_lowercase());
                } else {
                    self.deletrear_palabra(&tok[k..k + 1]);
                }
                k += resto.max(1);
            }
            return true;
        }
        if self.aj.si(param::EXTRANJERISMOS) && extranjerismos::conoce(self.idioma, min) {
            return false;
        }
        let Some(t) = tipografia::adaptar(codigo, tok) else { return false };
        // «СССР», «ČSSR»: sin vocales, letra a letra.
        if self.aj.si(param::SIGLAS) && tok.len() > 1 && !t.chars().any(es_vocal_basica) {
            let base: Vec<char> = tok.iter().map(|&x| tipografia::desnuda(x)).collect();
            self.deletrear_palabra(&base);
        } else if tok.len() == 1 && tok[0].is_uppercase() {
            self.deletrear(tok[0]);
        } else {
            self.mayuscula = tok[0].is_uppercase();
            self.palabra(&t);
            self.mayuscula = false;
        }
        true
    }

    /// Dice una sigla letra a letra, con lo que lleve delante y detrás.
    fn deletrear_sigla(&mut self, p: siglas::Partes) {
        let primera = p.sigla[0].to_lowercase().next().unwrap_or(p.sigla[0]);
        match self.idioma.letra(primera) {
            Some(nombre) if !p.prefijo.is_empty() => {
                // «l'UE»: el nombre de la primera letra se une a la elisión.
                let elidida: String = p.prefijo.iter().collect::<String>().to_lowercase();
                self.nombrar(&(elidida + &nombre));
                self.separar();
                self.deletrear_palabra(&p.sigla[1..]);
            }
            _ => self.deletrear_palabra(p.sigla),
        }
        if p.plural {
            self.plural();
        }
    }

    /// Añade la ese del plural a lo último dicho: «PDFs», «MP3s». En inglés
    /// suena [z] tras un sonido sonoro y [ɨz] tras otra ese.
    fn plural(&mut self) {
        let Some(ultimo) = self.cl.segs.last().copied() else { return };
        let sonoro = ultimo.fon.es_nucleo() || self.cl.dato(ultimo.fon).sonora;
        let ingles = self.idioma.codigo().starts_with("en");
        if ingles && matches!(ultimo.fon, Fon::S | Fon::Z | Fon::Sh | Fon::Ch) {
            self.cl.segs.push(Seg { fon: Fon::Iu, acento: 0, largo: false, nasal: false, ini_palabra: false, ..ultimo });
        }
        let fon = if ingles && (sonoro || self.cl.segs.last().is_some_and(|s| s.fon == Fon::Iu)) { Fon::Z } else { Fon::S };
        self.cl.segs.push(Seg { fon, acento: 0, largo: false, nasal: false, ini_palabra: false, ..ultimo });
    }

    /// Dice una sigla escrita con puntos, de la que recibe los trozos: entera si
    /// está en la lista de abreviaturas, y si no, igual que sin los puntos.
    fn con_puntos(&mut self, trozos: &[&[char]]) {
        let junta: Vec<char> = trozos.concat();
        let min: String = junta.iter().collect::<String>().to_lowercase();
        let codigo = self.idioma.codigo();
        if self.aj.si(param::ABREVIATURAS) {
            let clave = trozos.iter().map(|t| t.iter().collect::<String>()).collect::<Vec<_>>().join(".").to_lowercase();
            let corta = || if trozos.len() == 2 { self.idioma.abreviatura(&min) } else { None };
            if let Some(t) = self.idioma.abreviatura(&clave).or_else(corta).or_else(|| siglas::expande(codigo, &min)) {
                self.decir(t);
                return;
            }
        }
        let sigla = trozos.len() > 2 && trozos.iter().all(|t| t.len() == 1 && t[0].is_uppercase());
        if sigla && !siglas::decide(codigo, &min, false).unwrap_or_else(|| self.idioma.sigla(&junta)) {
            self.palabra(&min);
        } else {
            self.deletrear_palabra(&junta);
        }
    }

    /// Dice el nombre de una letra. Muchos se escriben igual que una palabra
    /// átona («de», «te», «a»), pero siempre llevan su acento.
    fn nombrar(&mut self, nombre: &str) {
        let antes = self.cl.segs.len();
        self.decir(nombre);
        // `palabra` puede haber cerrado una cláusula muy larga.
        let antes = if antes > self.cl.segs.len() { 0 } else { antes };
        let mut segs = &mut self.cl.segs[antes..];
        while !segs.is_empty() {
            let fin = segs.iter().skip(1).position(|s| s.ini_palabra).map_or(segs.len(), |k| k + 1);
            let (una, resto) = segs.split_at_mut(fin);
            if una.iter().all(|s| s.acento != 1) {
                if let Some(v) = una.iter_mut().rev().find(|s| s.fon.es_nucleo()) {
                    v.acento = 1;
                }
                for s in una {
                    s.contenido = true;
                    s.tonal = 0;
                    s.lexica = 0;
                }
            }
            segs = resto;
        }
        // Así no se confunde con ninguna palabra: lo que venga detrás no la
        // relee ni la debilita.
        self.previa.push('.');
    }

    /// Dice el nombre de un carácter suelto (deletreo).
    fn deletrear(&mut self, c: char) {
        let p = self.idioma.palabras();
        if c.is_alphabetic() {
            let min = c.to_lowercase().next().unwrap_or(c);
            let mayus = c.is_uppercase();
            let subida = self.aj.leer(param::MAYUSCULAS_TONO);
            let tono_previo = self.local.tono;
            if mayus && subida > 0 {
                self.cerrar(Tonema::Continua, 0.0);
                self.local.tono = tono_previo * (1.0 + subida as f32 / 100.0);
                self.cl.local = self.local;
            }
            if mayus && self.aj.si(param::DECIR_MAYUSCULA) {
                self.decir(p.mayuscula);
            }
            let fonetico = if self.aj.si(param::DELETREO_FONETICO) { self.idioma.deletreo(min) } else { None };
            match fonetico {
                Some(t) => self.decir(t),
                None => match self.idioma.letra(min) {
                    Some(t) => self.nombrar(&t),
                    None => self.letra_ajena(min),
                },
            }
            if mayus && subida > 0 {
                self.cerrar(Tonema::Continua, 0.0);
                self.local.tono = tono_previo;
                self.cl.local = self.local;
            }
            return;
        }
        if let Some(v) = c.to_digit(10) {
            let t = self.idioma.cardinal(v as u64, false);
            self.decir(&t);
            return;
        }
        match c {
            ' ' | '\u{a0}' => self.decir(p.espacio),
            '\t' => self.decir(p.tabulador),
            '\n' | '\r' => self.decir(p.nueva_linea),
            _ => {
                if nivel(c) == 9 {
                    return;
                }
                match self.nombre_simbolo(c) {
                    Some(t) => self.decir(&t),
                    None => self.letra_ajena(c),
                }
            }
        }
    }

    /// Nombra una letra o un signo que el idioma no tiene: «ﬁ», «Ж», «日», «⁶».
    fn letra_ajena(&mut self, c: char) {
        match tipografia::nombre(self.idioma, c) {
            Some(t) => self.nombrar(&t),
            None => self.decir(self.idioma.palabras().simbolo),
        }
    }

    /// Intenta reconocer un emoji o símbolo compuesto en `c[i..]`.
    /// Devuelve (caracteres consumidos, nombre).
    fn buscar_secuencia(&self, c: &[char], i: usize) -> Option<(usize, String)> {
        let max = (c.len() - i).min(16);
        let quitar_tono = !self.aj.si(param::TONOS_PIEL);
        let mut largo = max;
        while largo >= 1 {
            let trozo = &c[i..i + largo];
            // Una secuencia no puede terminar en un unidor.
            if largo > 1 && trozo[largo - 1] == '\u{200d}' {
                largo -= 1;
                continue;
            }
            let clave: String =
                trozo.iter().filter(|&&x| x != '\u{fe0f}' && !(quitar_tono && es_tono_piel(x))).collect();
            if !clave.is_empty() {
                let r = self.idioma.emojis().buscar(&clave).or_else(|| self.base.emojis().buscar(&clave));
                if let Some(n) = r {
                    // Absorbe selectores de variación y, si procede, el tono de piel.
                    let mut fin = i + largo;
                    while fin < c.len() && (c[fin] == '\u{fe0f}' || (quitar_tono && es_tono_piel(c[fin]))) {
                        fin += 1;
                    }
                    return Some((fin - i, n.to_string()));
                }
            }
            largo -= 1;
        }
        None
    }

    fn orden(&mut self, clave: &str, valor: &str) {
        let num: i32 = valor.trim().parse().unwrap_or(0);
        match clave.trim() {
            "i" => self.cl.marcas.push((self.cl.segs.len(), num)),
            "t" => {
                self.cerrar(Tonema::Continua, 0.0);
                self.local.tono = (num as f32 / 100.0).clamp(0.25, 4.0);
                self.cl.local = self.local;
            }
            "v" => {
                self.cerrar(Tonema::Continua, 0.0);
                self.local.tempo = (num as f32 / 100.0).clamp(0.2, 6.0);
                self.cl.local = self.local;
            }
            "g" => {
                self.cerrar(Tonema::Continua, 0.0);
                self.local.volumen = (num as f32 / 100.0).clamp(0.0, 1.5);
                self.cl.local = self.local;
            }
            "l" => {
                self.cerrar(Tonema::Continua, 0.0);
                self.idioma = idiomas::buscar(valor).unwrap_or(self.base);
                self.cl.rasgos = self.idioma.rasgos();
            }
            "p" => {
                let ms = num.clamp(0, 10_000) as f32;
                self.cerrar(Tonema::Continua, ms);
            }
            "c" => {
                self.cerrar(Tonema::Continua, 0.0);
                self.modo_caracter = num != 0;
                self.por_palabras = !self.modo_caracter;
            }
            _ => {}
        }
    }

    /// ¿El trozo `c[i..fin]` (sin espacios) es una dirección de Internet o de correo?
    fn es_direccion(c: &[char], i: usize, fin: usize) -> bool {
        let t: String = c[i..fin].iter().collect::<String>().to_lowercase();
        if t.contains("://") || t.starts_with("www.") {
            return true;
        }
        let dominio = |d: &str| -> bool {
            let d = d.split(['/', '?', '#', ':']).next().unwrap_or("");
            let partes: Vec<&str> = d.split('.').collect();
            partes.len() >= 2
                && partes.iter().all(|p| !p.is_empty() && p.chars().all(|x| x.is_alphanumeric() || x == '-'))
                && TLD.contains(partes.last().unwrap())
        };
        if let Some((usuario, d)) = t.split_once('@') {
            return !usuario.is_empty() && dominio(d);
        }
        dominio(&t)
    }

    /// Lee una dirección nombrando todos sus signos.
    fn direccion(&mut self, c: &[char], i: usize, fin: usize) {
        let mut k = i;
        while k < fin {
            let x = c[k];
            if x.is_alphabetic() {
                let mut j = k;
                while j < fin && c[j].is_alphabetic() {
                    j += 1;
                }
                let w: String = c[k..j].iter().collect::<String>().to_lowercase();
                match w.as_str() {
                    "http" | "https" | "ftp" | "www" => {
                        for (n, ch) in w.chars().enumerate() {
                            if n > 0 {
                                self.separar();
                            }
                            self.deletrear(ch);
                        }
                    }
                    _ if impronunciable(&c[k..j]) => self.deletrear_palabra(&c[k..j]),
                    _ => self.palabra(&w),
                }
                k = j;
            } else if x.is_ascii_digit() {
                let mut j = k;
                while j < fin && c[j].is_ascii_digit() {
                    j += 1;
                }
                self.separar();
                self.entero(&c[k..j], None);
                k = j;
            } else {
                // «://»: dos puntos, barra, barra.
                self.separar();
                self.deletrear(x);
                self.separar();
                k += 1;
            }
        }
    }

    /// ¿Se nombra este signo con el nivel de puntuación del usuario?
    fn se_nombra(&self, c: char) -> bool {
        nivel(c) <= self.aj.leer(param::PUNTUACION).clamp(0, 3) as u8
    }

    /// Dice el número que empieza en `c[i]` (una cifra, o el signo de la moneda
    /// que lleva delante) y los que tenga unidos: «10-20» (diez a veinte),
    /// «1920x1080». Devuelve la nueva posición.
    fn numero(&mut self, c: &[char], i: usize) -> usize {
        let mut ini = i;
        let mut fin = self.un_numero(c, i);
        // «MP3-4»: las cifras son parte de un nombre.
        if i > 0 && c[i - 1].is_alphabetic() {
            return fin;
        }
        while let Some((nexo, j)) = cantidades::entre_numeros(self.idioma, c, ini, fin, self.se_nombra('-')) {
            self.decir(nexo);
            ini = j;
            fin = self.un_numero(c, j);
        }
        fin
    }

    /// Un teléfono, cifra a cifra y con una pausa mínima entre grupos.
    fn telefono(&mut self, c: &[char], grupos: &[(usize, usize)]) {
        let ingles = self.idioma.codigo().starts_with("en");
        for (k, &(a, b)) in grupos.iter().enumerate() {
            if k > 0 {
                let signos: Vec<char> = c[grupos[k - 1].1..a].iter().copied().filter(|&x| x != ' ' && self.se_nombra(x)).collect();
                if signos.is_empty() {
                    // 25 ms a velocidad normal, como en la voz de referencia.
                    let p = self.pausa(Tonema::Coma) * (25.0 / 147.0);
                    self.cerrar(Tonema::Coma, p);
                }
                for s in signos {
                    self.separar();
                    self.deletrear(s);
                    self.separar();
                }
            }
            // «1-800» es «one, eight hundred».
            if ingles && b - a == 3 && c[a] != '0' && c[a + 1..b] == ['0', '0'] {
                self.entero(&c[a..b], None);
            } else {
                self.digitos(&c[a..b]);
            }
        }
    }

    /// Hora que empieza en `c[i]`: «10:30», «00:20:48.526», «10h30». La dice y
    /// devuelve dónde sigue el texto.
    fn hora(&mut self, c: &[char], i: usize) -> Option<usize> {
        let lengua = &self.idioma.codigo()[..2];
        let dos = |k: usize| if cifras(c, k) == 2 { valor(&c[k..k + 2]).map(|v| v as u32) } else { None };
        let a = i + cifras(c, i);
        if a - i > 2 {
            return None;
        }
        let h = valor(&c[i..a])? as u32;
        let (mut seg, mut decimas) = (None, None);
        let (m, mut fin) = match c.get(a)? {
            ':' => {
                let m = dos(a + 1)?;
                let mut fin = a + 3;
                if let (Some(':'), Some(s)) = (c.get(fin), dos(fin + 1)) {
                    seg = Some(s);
                    fin += 3;
                    let d = cifras(c, fin + 1);
                    if matches!(c.get(fin), Some('.' | ',')) && d > 0 && !alfanumerico(c, fin + 1 + d) {
                        decimas = Some(&c[fin + 1..fin + 1 + d]);
                        fin += 1 + d;
                    }
                }
                if c.get(fin) == Some(&':') && es_cifra(c, fin + 1) {
                    return None;
                }
                (m, fin)
            }
            // «10h30»; «10h30min» es una duración y se lee con sus unidades.
            'h' | 'H' if !alfanumerico(c, a + 3) => (dos(a + 1)?, a + 3),
            ' ' | '\u{a0}' if matches!(lengua, "fr" | "ca") && c.get(a + 1) == Some(&'h') && espacio(c, a + 2) => {
                let m = dos(a + 3)?;
                let minutos = c.get(a + 5 + espacio(c, a + 5) as usize) == Some(&'m');
                if alfanumerico(c, a + 5) || minutos {
                    return None;
                }
                (m, a + 5)
            }
            _ => return None,
        };
        if h > 24 || h == 24 && (m, seg.unwrap_or(0)) != (0, 0) || m > 59 || seg.is_some_and(|s| s > 59) {
            return None;
        }
        // «10:30ean», «8:00etan»: en euskera el caso va pegado y lo lleva el
        // último número que se dice («hamar eta hogeita hamarrean», «zortzietan»).
        if lengua == "eu" && seg.is_none() && c[a] == ':' {
            let ultimo = if m == 0 { h } else { m } as u64;
            if let Some((dicho, sigue)) = romanos::declinado(self.idioma, c, i, fin, ultimo) {
                let t = if m == 0 { dicho } else { format!("{} eta {dicho}", self.idioma.cardinal(h as u64, false)) };
                self.decir(&t);
                return Some(sigue);
            }
        }
        let mut t = self.idioma.hora(h, m, seg);
        // «00:20:48.526», «1:02.5 minutes».
        if seg.is_none() && c[a] == ':' && matches!(c.get(fin), Some('.' | ',')) {
            let n = cifras(c, fin + 1);
            if (1..=3).contains(&n) && !alfanumerico(c, fin + 1 + n) {
                let resto = &c[fin + 1..fin + 1 + n];
                if let Some(t) = cantidades::duracion(self.idioma, 0, h, m, resto) {
                    self.decir(&t);
                    let k = fin + 1 + n;
                    let largo = if espacio(c, k) { c[k + 1..].iter().take_while(|x| x.is_alphabetic()).count() } else { 0 };
                    let mide = c[(k + 1).min(c.len())..].iter().take(3).collect::<String>().to_lowercase() == "min";
                    return Some(if mide { k + 1 + largo } else { k });
                }
            }
        }
        if let Some(larga) = seg.zip(decimas).and_then(|(s, d)| cantidades::duracion(self.idioma, h, m, s, d)) {
            t = larga;
        }
        let previa = cantidades::anterior(c, i);
        if let Some((articulo, resto)) = t.split_once(' ') {
            // «A las 10:30»: el artículo ya está.
            let sobra = match lengua {
                "es" => matches!(articulo, "la" | "las") && matches!(previa.as_str(), "la" | "las"),
                "ca" => matches!(articulo, "la" | "les") && matches!(previa.as_str(), "la" | "les"),
                "gl" => {
                    matches!(articulo, "a" | "as")
                        && (matches!(previa.as_str(), "as" | "á" | "ás" | "da" | "das" | "na" | "nas" | "pola" | "polas") || previa == "a" && h == 1)
                }
                _ => false,
            };
            if sobra {
                t = resto.to_string();
            }
        }
        // Lo que viene detrás y ya está dicho: «10:30 h», «10:30 Uhr», «5:00 PM».
        let k = fin + espacio(c, fin) as usize;
        let tras: String = c[k..].iter().take(8).take_while(|x| x.is_alphabetic() || matches!(x, '.' | '\'' | '’')).collect::<String>().to_lowercase();
        let libre = |n: usize| !alfanumerico(c, k + n);
        match (lengua, tras.trim_end_matches('.')) {
            ("en", "am" | "pm" | "a.m" | "p.m") => t = t.trim_end_matches(" o'clock").to_string(),
            ("en", "o'clock" | "o’clock") if t.ends_with("o'clock") => fin = k + 7,
            ("de", "uhr") if t.contains(" Uhr") => fin = k + 3,
            (_, "h" | "hs" | "hrs") if seg.is_none() && libre(tras.trim_end_matches('.').len()) => {
                fin = k + tras.trim_end_matches('.').len();
                // El punto de «h.» no cierra la frase si sigue en minúscula.
                if c.get(fin) == Some(&'.') && espacio(c, fin + 1) && c.get(fin + 2).is_some_and(|x| x.is_lowercase()) {
                    fin += 1;
                }
            }
            _ => {}
        }
        self.decir(&t);
        Some(fin)
    }

    /// Fecha escrita solo con cifras: 12/11/2026, 12-11-2026, 12.11.2026,
    /// 2026-11-12. Devuelve cómo se dice y dónde acaba.
    fn fecha(&self, c: &[char], i: usize) -> Option<(String, usize)> {
        let a = i + cifras(c, i);
        let sep = *c.get(a)?;
        let b = a + 1 + cifras(c, a + 1);
        let d = b + 1 + cifras(c, b + 1);
        let (l1, l2, l3) = (a - i, b - a - 1, d - b - 1);
        if !matches!(sep, '/' | '-' | '.') || l2 == 0 || l3 == 0 || c.get(b) != Some(&sep) || c.get(d) == Some(&sep) && es_cifra(c, d + 1) {
            return None;
        }
        let num = |x: usize, y: usize| valor(&c[x..y]).unwrap_or(0) as u32;
        let (v1, v2, v3) = (num(i, a), num(a + 1, b), num(b + 1, d));
        let t = if l1 == 4 && l2 <= 2 && l3 <= 2 && sep != '.' {
            self.idioma.fecha(v3, v2, Some(v1))?
        } else if l1 <= 2 && l2 <= 2 && (l3 == 4 || l3 == 2 && sep != '.') {
            let anio = if l3 == 4 {
                v3
            } else if v3 < 50 {
                2000 + v3
            } else {
                1900 + v3
            };
            let (dia, mes) = if self.idioma.mes_primero() && v1 <= 12 { (v2, v1) } else { (v1, v2) };
            self.idioma.fecha(dia, mes, Some(anio))?
        } else {
            return None;
        };
        Some((romanos::declinar_fecha(self.idioma, t, v1, c, i), d))
    }

    /// ¿Se desarrolla todo, también las siglas técnicas («GB», «USD», «Ctrl»)?
    fn completa(&self) -> bool {
        self.aj.leer(param::ABREVIATURAS) >= lectura::COMPLETA
    }

    /// Unidad de medida que sigue a un número que acaba en `fin`: su nombre, si
    /// es femenino y dónde acaba.
    fn unidad(&self, c: &[char], fin: usize, uno: bool) -> Option<(String, bool, usize)> {
        let codigo = self.idioma.codigo();
        let k = fin + espacio(c, fin) as usize;
        // El finés declina también el tanto por ciento: «12,5 prosenttia».
        if c.get(k) == Some(&'%') && codigo.starts_with("fi") && !alfanumerico(c, k + 1) {
            return Some((if uno { "prosentti" } else { "prosenttia" }.into(), false, k + 1));
        }
        // «50 v. Chr.» no son voltios.
        if !self.aj.si(param::ABREVIATURAS) || abreviaturas::de_varias(codigo, c, k) || !self.completa() && unidades::tecnica(codigo, c, k) {
            return None;
        }
        // «5 in.» son pulgadas; «5 in», no.
        if c.get(k..k + 3) == Some(&['i', 'n', '.'][..]) && !alfanumerico(c, k + 3) {
            let interno = espacio(c, k + 3) && c.get(k + 4).is_some_and(|x| x.is_lowercase() || x.is_ascii_digit());
            if interno || k + 3 >= c.len() {
                return unidades::pulgadas(codigo, uno).map(|t| (t.to_string(), false, k + 2 + interno as usize));
            }
        }
        // «1,5 A», «cable de 5 A», «110 CV»: es seguro que se mide algo.
        let ini = c[..fin].iter().rposition(|x| !(x.is_ascii_digit() || matches!(x, '.' | ',' | '/' | '½' | '¼' | '¾' | ' ' | '\u{a0}'))).map_or(0, |x| x + 1);
        let decimales = c[ini..fin].iter().any(|x| matches!(x, '.' | ',' | '/'));
        let tras_de = matches!(cantidades::anterior(c, ini.min(c.len())).as_str(), "de" | "di" | "da" | "of" | "von" | "mit" | "with" | "con" | "amb" | "com" | "avec");
        let caballos = matches!(c.get(k..k + 2), Some(['C', 'V'] | ['c', 'v'])) && c[ini..fin].iter().filter(|x| x.is_ascii_digit()).count() >= 2;
        let m = unidades::leer(codigo, c, k, decimales || tras_de || caballos)?;
        // El punto de «5 kg. de arroz» no cierra la frase.
        let interno = c.get(m.fin) == Some(&'.') && espacio(c, m.fin + 1) && c.get(m.fin + 2).is_some_and(|x| x.is_lowercase() || x.is_ascii_digit());
        Some((if uno { m.uno } else { m.varios }, m.femenino, m.fin + interno as usize))
    }

    /// La abreviatura de la lista que empieza en `c[i]`. En la lectura clásica,
    /// las siglas sin puntos («RRHH», «JJOO») se dejan como están.
    fn en_corto(&self, c: &[char], i: usize) -> Option<abreviaturas::Hallada> {
        let a = abreviaturas::leer(self.idioma.codigo(), c, i)?;
        let sigla = a.fin - i > 1 && c[i..a.fin].iter().all(|x| x.is_uppercase());
        (self.completa() || !sigla).then_some(a)
    }

    /// Dice una letra o un signo suelto a la velocidad de deletreo.
    fn suelta(&mut self, ch: char, tonema: Tonema, pausa: f32) {
        let antes = self.local;
        let ritmo = self.aj.leer(param::VELOCIDAD_DELETREO) as f32 / 100.0;
        if ritmo != 1.0 {
            self.cerrar(Tonema::Continua, 0.0);
            self.local.tempo *= ritmo;
            self.cl.local = self.local;
        }
        self.deletrear(ch);
        self.cerrar(tonema, pausa);
        self.local = antes;
        self.cl.local = antes;
    }

    /// Dice una abreviatura y cierra la frase si acaba en ella. Devuelve dónde
    /// sigue el texto.
    fn abreviada(&mut self, a: &abreviaturas::Hallada, c: &[char]) -> usize {
        self.decir(&a.dicho);
        // «En el 300 a. C. El imperio…».
        if a.cierra || a.partes && c[a.fin - 1] == '.' && cierra_frase(self.idioma, c, a.fin) {
            let p = self.pausa(Tonema::Punto);
            self.cerrar(Tonema::Punto, p);
        }
        a.fin
    }

    /// Lo que va tras un precio: «5 €/kg», «1.200 €/mes». Devuelve dónde acaba.
    fn por(&mut self, c: &[char], fin: usize) -> usize {
        if !self.completa() && (!self.aj.si(param::ABREVIATURAS) || c.get(fin) == Some(&'/') && !c.get(fin + 1).is_some_and(|x| x.is_ascii_digit()) && unidades::por(self.idioma.codigo(), c, fin, false).is_some() && unidades::tecnica(self.idioma.codigo(), c, fin + 1)) {
            return fin;
        }
        match unidades::por(self.idioma.codigo(), c, fin, true) {
            Some((t, j)) => {
                self.decir(&t);
                j
            }
            None => fin,
        }
    }

    /// El nombre que cuenta un número que acaba en `fin`, y si es femenino:
    /// «21 casas», «1 studente», «1 Datei».
    fn contado(&self, c: &[char], fin: usize) -> Option<(String, bool)> {
        // «1 %» es «ein Prozent»: en alemán, el signo cuenta como un nombre.
        if matches!(c.get(fin + espacio(c, fin) as usize), Some('%' | '‰')) && self.idioma.codigo().starts_with("de") {
            return Some(("prozent".to_string(), false));
        }
        let k = fin + 1;
        let largo = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
        if !espacio(c, fin) || largo == 0 || matches!(c.get(k + largo), Some('\'' | '’')) {
            return None;
        }
        let mayuscula = c[k].is_uppercase();
        if mayuscula && !self.idioma.codigo().starts_with("de") {
            return None;
        }
        let palabra: String = c[k..k + largo].iter().collect();
        // Preposiciones, artículos, conjunciones, pronombres y adverbios no se cuentan.
        let clase = self.idioma.clases().map_or(0, |t| t.de(&palabra.to_lowercase(), mayuscula) % 8);
        if (2..=6).contains(&clase) {
            return None;
        }
        self.idioma.genero_tras_numero(&palabra).map(|fem| (palabra, fem))
    }

    /// Fracciones: «2 1/2» (dos y medio), «3½», «1/2 taza», «3/4 de hora».
    /// Devuelve cómo se dicen y dónde acaban.
    fn fraccion(&self, c: &[char], i: usize, e: &Escrito) -> Option<(String, usize)> {
        let v = valor(&e.entera)?;
        let pegada = cantidades::quebrado(c, e.fin).filter(|_| !es_cifra(c, e.fin));
        if let Some((a, b, fin)) = pegada.or_else(|| cantidades::quebrado(c, e.fin + 1).filter(|q| espacio(c, e.fin) && q.0 < q.1)) {
            return self.idioma.fraccion(Some(v), a, b).map(|t| (t, fin));
        }
        if e.millares {
            return None;
        }
        self.quebrado(c, i)
    }

    /// Una fracción sin entero delante: «1/2 taza», «¾ de hora».
    fn quebrado(&self, c: &[char], i: usize) -> Option<(String, usize)> {
        let (a, b, fin) = cantidades::quebrado(c, i)?;
        // «Abierto 24/7».
        if (a, b) == (24, 7) && !self.idioma.codigo().starts_with("en") {
            let nexo = match &self.idioma.codigo()[..2] {
                "fr" => "sur ",
                "it" => "su ",
                "pt" => "por ",
                _ => "",
            };
            return Some((format!("{} {nexo}{}", self.idioma.cardinal(a, false), self.idioma.cardinal(b, false)), fin));
        }
        if let Some(t) = self.idioma.fraccion(None, a, b) {
            return Some((t, fin));
        }
        // Solo si detrás viene lo que mide: «página 1/2» es otra cosa.
        let (sigue, fem) = match self.unidad(c, fin, true) {
            Some((nombre, fem, _)) => (nombre.split(' ').next()?.to_string(), fem),
            None => match self.contado(c, fin) {
                Some(x) => x,
                None => {
                    let k = fin + 1;
                    let largo = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
                    let p: String = c[k.min(c.len())..(k + largo).min(c.len())].iter().collect();
                    if !espacio(c, fin) || !matches!(p.as_str(), "de" | "di" | "del" | "della" | "du" | "d" | "do" | "da") {
                        return None;
                    }
                    (p, false)
                }
            },
        };
        cantidades::quebrado_de(self.idioma.codigo(), a, b, &sigue, fem).map(|t| (t, fin))
    }

    /// Dice el número que empieza en `c[i]`, con lo que lleve detrás (moneda,
    /// unidad, ordinal). Devuelve la nueva posición.
    fn un_numero(&mut self, c: &[char], i: usize) -> usize {
        let abrevia = self.aj.si(param::ABREVIATURAS);
        // «RICHEDIT50W», «MP3»: cifras que son parte de un nombre.
        let pegado = i > 0 && c[i - 1].is_alphabetic();
        // «IMG_20231205_123456.jpg»: la fecha y la hora de una foto.
        if self.aj.leer(param::NUMEROS) == 0 {
            if let Some(t) = cantidades::fecha_pegada(c, i).and_then(|(d, m, a)| self.idioma.fecha(d, m, Some(a))) {
                self.decir(&t);
                return tras_la_te(c, i + 8);
            }
            if let Some((h, m, s, fin)) = cantidades::hora_pegada(c, i) {
                let t = self.idioma.hora(h, m, s);
                self.decir(&t);
                return fin;
            }
        }
        if !pegado {
            if let Some((grupos, fin)) = cantidades::telefono(self.idioma.codigo(), c, i) {
                self.telefono(c, &grupos);
                return fin;
            }
            if let Some((t, fin)) = cantidades::dinero(self.idioma, c, i, abrevia, self.completa()) {
                self.decir(&t);
                return self.por(c, fin);
            }
        }
        if !abrevia && !pegado {
            let hora = || {
                let mut k = i + cifras(c, i);
                let ini = k;
                while c.get(k) == Some(&':') && cifras(c, k + 1) == 2 {
                    k += 3;
                }
                (ini - i <= 2 && k > ini).then_some(k)
            };
            if let Some(fin) = self.fecha(c, i).map(|x| x.1).or_else(hora) {
                return self.numeros_sueltos(c, i, fin);
            }
        }
        // El signo de la moneda, si va delante: «$ 5».
        let delante = Some(c[i]).filter(|&x| es_moneda(x));
        let i = if delante.is_some() { i + 1 + espacio(c, i + 1) as usize } else { i };
        if delante.is_none() {
            // «9:00-14:00»: de las nueve a las catorce.
            if abrevia && !pegado && !self.se_nombra('-') {
                if let Some((t, fin)) = cantidades::tramo_de_horas(self.idioma, c, i) {
                    self.decir(&t);
                    return fin;
                }
            }
            if let Some(fin) = self.hora(c, i) {
                return fin;
            }
            let fecha = self.fecha(c, i).or_else(|| if pegado { None } else { cantidades::fecha(self.idioma, c, i, abrevia) });
            if let Some((t, fin)) = fecha {
                self.decir(&t);
                return tras_la_te(c, fin);
            }
            if let Some((h, m, fin)) = romanos::hora_con_punto(self.idioma, c, i) {
                let t = self.idioma.hora(h, m, None);
                self.decir(&t);
                return fin;
            }
            if let Some((dia, mes, fin)) = romanos::fecha_corta(self.idioma, c, i) {
                if let Some(t) = self.idioma.fecha(dia, mes, None) {
                    self.decir(&romanos::declinar_fecha(self.idioma, t, dia, c, i));
                    return fin;
                }
            }
        }

        let e = cantidades::escrito(c, i, self.idioma.palabras());
        let fin = e.fin;
        if e.partes {
            // Direcciones IP, versiones: 192.168.1.1
            for (k, g) in e.grupos.iter().enumerate() {
                if k > 0 {
                    self.separar();
                    self.deletrear(e.signos[k - 1]);
                    self.separar();
                }
                self.entero(g, None);
            }
            return fin;
        }
        let v = valor(&e.entera);

        // --- Lo que sigue al número: moneda, ordinal, fracción, unidad ---
        if e.decimal.is_none() && !pegado && delante.is_none() {
            if let Some((t, sigue)) = v.and_then(|v| romanos::medida_declinada(self.idioma, c, fin, v)) {
                self.decir(&t);
                return sigue;
            }
        }
        if !pegado && self.aj.si(param::ABREVIATURAS) {
            // «40° 26′ 46″ N».
            if let Some((t, sigue)) = cantidades::coordenada(self.idioma, c, i) {
                self.decir(&t);
                return sigue;
            }
            // «20º C», «20° C»: grados con un espacio de más. «3º C» es una puerta.
            let bajo_cero = i > 0 && matches!(c[i - 1], '-' | '−');
            let seguro = c.get(fin) == Some(&'°') || c.get(fin) == Some(&'º') && (e.decimal.is_some() || bajo_cero || v.is_some_and(|v| v > 12));
            let letra = c.get(fin + 2).copied().filter(|x| seguro && matches!(x, 'C' | 'F') && espacio(c, fin + 1));
            if let Some(x) = letra.filter(|_| !c.get(fin + 3).is_some_and(|y| y.is_alphanumeric() || matches!(y, '+' | '#' | '\'' | '’' | '&'))) {
                let uno = e.decimal.is_none() && v == Some(1);
                if let Some((nombre, fem)) = unidades::nombre(self.idioma.codigo(), if x == 'C' { "°c" } else { "°f" }, !uno) {
                    self.cantidad(c, i, &e, Some((nombre, fem)));
                    self.decir(nombre);
                    return fin + 3;
                }
            }
        }
        let k = fin + espacio(c, fin) as usize;
        // «3 $20»: la moneda es del número siguiente.
        let detras = c.get(k).copied().filter(|&x| es_moneda(x) && delante.is_none() && !(k > fin && es_cifra(c, k + 1)));
        if let Some(m) = delante.or(detras) {
            let pos = if detras.is_some() { k + 1 } else { fin };
            let cent = match e.decimal {
                Some((d, _)) if d.len() <= 2 => valor(d).map(|x| if d.len() == 1 { x as u32 * 10 } else { x as u32 }),
                Some(_) => None,
                None => Some(0),
            };
            if let Some(t) = v.zip(cent).and_then(|(v, x)| self.idioma.moneda(m, v, Some(x))) {
                self.decir(&t);
                return self.por(c, pos);
            }
            // «1,0850 €»: el número entero y luego la moneda.
            self.cantidad(c, i, &e, None);
            match cantidades::nombre_moneda(self.idioma, m) {
                Some(t) => self.decir(&t),
                None => self.deletrear(m),
            }
            return self.por(c, pos);
        }
        if e.decimal.is_none() && !pegado {
            // «1. Januar», «20. mendea».
            let leido = v.and_then(|v| romanos::con_punto(self.idioma, c, i, fin, v).or_else(|| romanos::declinado(self.idioma, c, i, fin, v)));
            if let Some((t, sigue)) = leido {
                self.decir(&t);
                return sigue;
            }
            // «Los 1990s», «die 80er».
            if let Some((t, largo)) = self.idioma.con_sufijo(&e.entera, &c[fin..], &c[..i]) {
                self.decir(&t);
                return fin + largo;
            }
        }
        if e.decimal.is_none() {
            let sufijo = match c.get(fin) {
                Some('°') => grado_de_orden(self.idioma, c, fin, v).then_some((1, false)),
                _ => self.idioma.sufijo_ordinal(&c[fin..]),
            };
            if let Some((largo, fem)) = sufijo {
                if !c.get(fin + largo).is_some_and(|x| x.is_alphabetic()) {
                    if let Some(t) = v.and_then(|v| self.idioma.ordinal(v, fem)) {
                        self.decir(&t);
                        return fin + largo;
                    }
                }
            }
        }
        if pegado {
            self.cantidad(c, i, &e, None);
            // «MP3s», «PS5s»: el plural de un nombre que acaba en cifra.
            if e.decimal.is_none() && self.idioma.codigo().starts_with("en") && c.get(fin) == Some(&'s') && !c.get(fin + 1).is_some_and(|x| x.is_alphanumeric()) {
                self.plural();
                return fin + 1;
            }
            return fin;
        }
        let fraccion = if e.decimal.is_none() { self.fraccion(c, i, &e) } else { None };
        let fin = fraccion.as_ref().map_or(fin, |x| x.1);
        let uno = e.decimal.is_none() && v == Some(1) && fraccion.is_none();
        let unidad = self.unidad(c, fin, uno);
        // En euskera el tanto por ciento se dice delante, se escriba «% 50» o «50 %»:
        // «ehuneko berrogeita hamar».
        let signo = fin + espacio(c, fin) as usize;
        if unidad.is_none() && fraccion.is_none() && self.idioma.codigo().starts_with("eu") && c.get(signo) == Some(&'%') && !alfanumerico(c, signo + 1) {
            self.decir("ehuneko");
            self.cantidad(c, i, &e, None);
            return signo + 1;
        }
        if let (true, "eu", Some((nombre, _, j))) = (uno && !pegado, &self.idioma.codigo()[..2], &unidad) {
            // En euskera, «bat» va detrás: «kilometro bat», «kilometro bat orduko».
            let t = match nombre.rsplit_once(' ') {
                Some((a, b)) if b.ends_with("ko") => format!("{a} bat {b}"),
                _ => format!("{nombre} bat"),
            };
            self.decir(&t);
            return *j;
        }
        // «1013 hPa» es una cantidad y no un año: «one thousand thirteen».
        let mut e = e;
        let desde = self.aj.leer(param::CIFRAS_DESDE);
        e.millares |= unidad.is_some() && e.entera.len() == 4 && v.is_some_and(|v| v % 100 != 0) && (desde == 0 || desde > 4);
        match fraccion {
            Some((t, _)) => self.decir(&t),
            None => {
                let nombre = match &unidad {
                    Some((nombre, fem, _)) => Some((nombre.clone(), *fem)),
                    None if e.decimal.is_none() => self.contado(c, fin),
                    None => None,
                };
                self.cantidad(c, i, &e, nombre.as_ref().map(|x| (x.0.as_str(), x.1)));
                // «Un millón de kilómetros», «deux millions d'habitants».
                let redondo = e.decimal.is_none() && v.is_some_and(|v| v >= 1_000_000 && v % 1_000_000 == 0);
                if let (true, Some((nombre, _))) = (redondo, &nombre) {
                    let con = cantidades::nexos(self.idioma.codigo()).de(nombre);
                    if let Some(de) = con.strip_suffix(nombre.as_str()).filter(|x| !x.is_empty()) {
                        // «D'habitants» va unido y se dice de una vez.
                        if de.ends_with('\'') {
                            self.decir(&con);
                            return unidad.as_ref().map_or(fin + 1 + nombre.chars().count(), |u| u.2);
                        }
                        self.decir(de);
                    }
                }
            }
        }
        if let Some((nombre, _, j)) = unidad {
            self.decir(&nombre);
            return j;
        }
        fin
    }

    /// Dice una fecha tal como está escrita: «12/11/2026» son tres números.
    fn numeros_sueltos(&mut self, c: &[char], i: usize, fin: usize) -> usize {
        let mut k = i;
        while k < fin {
            let j = k + cifras(c, k);
            if j > k {
                self.separar();
                self.entero(&c[k..j], None);
                k = j;
            } else {
                if self.se_nombra(c[k]) {
                    self.separar();
                    self.deletrear(c[k]);
                }
                k += 1;
            }
        }
        fin
    }

    /// Dice un número con sus decimales. `nombre` es lo que cuenta, si se sabe,
    /// y si es femenino.
    fn cantidad(&mut self, c: &[char], i: usize, e: &Escrito, nombre: Option<(&str, bool)>) {
        let desde = self.aj.leer(param::CIFRAS_DESDE) as usize;
        let largo = desde > 0 && e.entera.len() >= desde && !e.millares;
        let por_valor = self.aj.leer(param::NUMEROS) == 0 && !largo && (e.entera.len() == 1 || e.entera[0] != '0');
        if let Some((d, dicho)) = e.decimal {
            if largo {
                self.digitos(&e.entera);
            } else {
                self.entero(&e.entera, None);
            }
            self.decir(dicho);
            if let (true, Some(t)) = (self.aj.leer(param::NUMEROS) == 0, self.idioma.decimales(d)) {
                self.decir(&t);
                return;
            }
            let ceros = d.iter().take_while(|&&x| x == '0').count();
            if d.len() - ceros <= 3 && d.len() <= 6 {
                self.digitos(&d[..ceros]);
                if ceros > 0 {
                    self.separar();
                }
                self.entero(&d[ceros..], None);
            } else {
                self.digitos(d);
            }
            return;
        }
        let (true, Some(v)) = (por_valor, valor(&e.entera)) else {
            if largo {
                self.digitos(&e.entera);
            } else {
                self.entero(&e.entera, nombre.map(|x| x.1));
            }
            return;
        };
        let junto = if e.entera.len() == 4 && !e.millares { self.idioma.cardinal_junto(v, nombre.map(|x| x.1)) } else { None };
        let t = junto.unwrap_or_else(|| match nombre {
            Some((n, fem)) => self.idioma.cardinal_con(v, fem, n, &cantidades::anterior(c, i)),
            None => self.idioma.cardinal(v, false),
        });
        self.decir(&t);
    }

    fn analizar(&mut self, texto: &str) {
        let mut c: Vec<char> = texto.chars().collect();
        quitar_ssml(&mut c);
        // Un carácter suelto se nombra tal cual; en un texto, «ﬁnal», «H₂O» y
        // «𝐇𝐨𝐥𝐚» se leen como si estuvieran escritos con las letras de siempre.
        let suelto = self.modo_caracter || c.iter().filter(|x| !x.is_whitespace()).count() == 1;
        let c = if suelto { c } else { tipografia::llano(c, self.idioma.codigo()) };
        let n = c.len();

        // Un único carácter: siempre se nombra (lectura por caracteres).
        let visibles: Vec<char> = c.iter().copied().filter(|&x| x != ESC && nivel(x) != 9 || x == '\n' || x == '\t').collect();
        if n >= 1 && !c.contains(&ESC) {
            let solo = if n == 1 {
                Some(c[0])
            } else {
                let t: Vec<char> = c.iter().copied().filter(|x| !x.is_whitespace()).collect();
                if t.len() == 1 && visibles.len() <= 3 {
                    Some(t[0])
                } else {
                    None
                }
            };
            if let Some(x) = solo {
                if !(x.is_alphanumeric()) || n == 1 || self.modo_caracter {
                    // Un emoji con selector de variación también cuenta como uno.
                    self.suelta(x, Tonema::Punto, 0.0);
                    return;
                }
            }
        }

        // Lo mismo cuando el carácter llega acompañado de órdenes (velocidad,
        // tono de mayúsculas...): las órdenes se obedecen y el carácter se nombra.
        let mut solo_pendiente: Option<char> = None;
        if c.contains(&ESC) {
            let mut fuera: Vec<char> = Vec::new();
            let mut k = 0;
            while k < n {
                if c[k] == ESC && k + 1 < n && c[k + 1] == '{' {
                    while k < n && c[k] != '}' {
                        k += 1;
                    }
                    k += 1;
                    continue;
                }
                fuera.push(c[k]);
                k += 1;
            }
            let t: Vec<char> = fuera.iter().copied().filter(|x| !x.is_whitespace()).collect();
            if t.len() == 1 && fuera.len() <= 3 {
                solo_pendiente = Some(t[0]);
            }
        }

        let nivel_usuario = self.aj.leer(param::PUNTUACION).clamp(0, 3) as u8;
        let mut i = 0;
        while i < n {
            let ch = c[i];
            if solo_pendiente == Some(ch) && !(self.por_palabras && palabra_de_una_letra(self.idioma.codigo(), ch)) {
                // No le sigue nada: baja como al final de una frase.
                self.suelta(ch, Tonema::Punto, 0.0);
                solo_pendiente = None;
                i += 1;
                continue;
            }

            // --- Órdenes incrustadas ---
            if ch == ESC {
                if i + 1 < n && c[i + 1] == '{' {
                    if let Some(rel) = c[i + 2..].iter().take(40).position(|&x| x == '}') {
                        let cuerpo: String = c[i + 2..i + 2 + rel].iter().collect();
                        if let Some((k, v)) = cuerpo.split_once('=') {
                            self.orden(k, v);
                        }
                        i += rel + 3;
                        continue;
                    }
                }
                i += 1;
                continue;
            }

            if self.modo_caracter {
                let salto = matches!(ch, '\n' | '\t') || ch == '\r' && c.get(i + 1) != Some(&'\n');
                if nivel(ch) != 9 || salto {
                    self.suelta(ch, Tonema::Continua, 45.0);
                }
                i += 1;
                continue;
            }

            if ch == '\n' || ch == '\r' {
                let mut j = i;
                let mut saltos = 0;
                while j < n && c[j].is_whitespace() {
                    if c[j] == '\n' {
                        saltos += 1;
                    }
                    j += 1;
                }
                let pausa = if saltos >= 2 { self.pausa(Tonema::Punto) * 1.3 } else { self.pausa(Tonema::Punto) * 0.7 };
                self.cerrar(Tonema::Punto, pausa);
                i = j;
                continue;
            }
            if ch.is_whitespace() {
                i += 1;
                continue;
            }

            // --- Grafías propias del idioma: «c/», «n.º»... ---
            if i == 0 || c[i - 1].is_whitespace() {
                let mut fin_tok = i;
                while fin_tok < n && fin_tok - i < 6 && !c[fin_tok].is_whitespace() && c[fin_tok] != ESC {
                    fin_tok += 1;
                }
                if fin_tok > i + 1 && (fin_tok >= n || c[fin_tok].is_whitespace()) {
                    let tok: String = c[i..fin_tok].iter().collect::<String>().to_lowercase();
                    // «Avda.» y «s/n» son letras; «n.º» y «1.er» no se pueden leer de otro modo.
                    let signo = tok.contains(['º', 'ª', '°']) || tok.starts_with(|x: char| x.is_ascii_digit());
                    if let Some(dicho) = self.idioma.grafia(&tok).filter(|_| signo || self.aj.si(param::ABREVIATURAS)) {
                        self.decir(dicho);
                        i = fin_tok;
                        continue;
                    }
                }
            }

            // --- Emoticonos de texto: «:-)», «;)», «<3»... ---
            if self.aj.si(param::EMOJIS) && !ch.is_alphanumeric() || matches!(ch, 'x' | 'X' | 'o' | 'O' | 'B' | 'D') {
                let libre_antes = i == 0 || c[i - 1].is_whitespace();
                if libre_antes && self.aj.si(param::EMOJIS) {
                    let mut fin_tok = i;
                    while fin_tok < n && fin_tok - i < 6 && !c[fin_tok].is_whitespace() && c[fin_tok] != ESC {
                        fin_tok += 1;
                    }
                    let libre_despues = fin_tok >= n || c[fin_tok].is_whitespace();
                    if libre_despues && fin_tok - i >= 2 {
                        let tok: String = c[i..fin_tok].iter().collect();
                        if let Some(emoji) = emoticono(&tok) {
                            let nombre = self
                                .idioma
                                .emojis()
                                .buscar(emoji)
                                .or_else(|| self.base.emojis().buscar(emoji))
                                .map(|x| x.to_string());
                            if let Some(nombre) = nombre {
                                self.corte();
                                self.decir(&nombre);
                                self.corte();
                                i = fin_tok;
                                continue;
                            }
                        }
                    }
                }
            }

            // --- Números ---
            if ch.is_ascii_digit() {
                i = self.numero(&c, i);
                continue;
            }
            let prev_libre = i == 0 || c[i - 1].is_whitespace() || matches!(c[i - 1], '(' | '[' | '=' | ':' | '«' | '"');
            // «-5», «+34», «-$5».
            let con_signo = es_cifra(&c, i + 1) || c.get(i + 1).is_some_and(|&x| es_moneda(x)) && es_cifra(&c, i + 2);
            if matches!(ch, '-' | '−' | '+') && con_signo && prev_libre {
                if ch != '+' {
                    self.decir(self.idioma.palabras().menos);
                } else {
                    self.deletrear('+');
                }
                i = self.numero(&c, i + 1);
                continue;
            }
            if es_moneda(ch) && es_cifra(&c, i + 1 + espacio(&c, i + 1) as usize) {
                i = self.numero(&c, i);
                continue;
            }
            // «(555) 555-5555».
            if ch == '(' && !self.se_nombra('(') {
                if let Some((grupos, fin)) = cantidades::telefono(self.idioma.codigo(), &c, i) {
                    self.telefono(&c, &grupos);
                    i = fin;
                    continue;
                }
            }
            if let Some((t, fin)) = if es_cifra(&c, i) { None } else { self.quebrado(&c, i) } {
                // «½ taza».
                self.decir(&t);
                i = match self.unidad(&c, fin, true) {
                    Some((nombre, _, j)) => {
                        self.decir(&nombre);
                        j
                    }
                    None => fin,
                };
                continue;
            }

            // --- Palabras ---
            // «日本語»: el motor no lee esa escritura, pero dice que está.
            if let Some((t, fin)) = tipografia::otra_escritura(self.idioma.codigo(), &c, i) {
                self.decir(&t);
                i = fin;
                continue;
            }
            // «El m²», «en km/h».
            if ch.is_alphabetic()
                && self.aj.si(param::ABREVIATURAS)
                && !alfanumerico(&c, i.wrapping_sub(1))
                && (self.completa() || !unidades::tecnica(self.idioma.codigo(), &c, i))
            {
                if let Some((t, fin)) = unidades::sin_numero(self.idioma.codigo(), &c, i) {
                    self.decir(&t);
                    i = fin;
                    continue;
                }
            }
            if ch.is_alphabetic() {
                // «P.es.» no es una dirección de España.
                if self.aj.si(param::ABREVIATURAS) {
                    if let Some(a) = self.en_corto(&c, i).filter(|a| a.partes) {
                        i = self.abreviada(&a, &c);
                        continue;
                    }
                }
                // ¿Dirección de Internet o de correo?
                let mut fin_tok = i;
                while fin_tok < n && !c[fin_tok].is_whitespace() && c[fin_tok] != ESC {
                    fin_tok += 1;
                }
                let mut fin_dir = fin_tok;
                while fin_dir > i && matches!(c[fin_dir - 1], '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '"' | '»' | '\'') {
                    fin_dir -= 1;
                }
                if fin_dir - i >= 4 && c[i..fin_dir].iter().any(|&x| x == '.' || x == '@') && Self::es_direccion(&c, i, fin_dir) {
                    self.direccion(&c, i, fin_dir);
                    i = fin_dir;
                    continue;
                }

                let mut j = i;
                while j < n
                    && (c[j].is_alphabetic()
                        || (matches!(c[j], '\'' | '’') && j + 1 < n && c[j + 1].is_alphabetic() && j > i)
                        // Punto volado catalán: «col·legi».
                        || (c[j] == '·' && j > i && j + 1 < n && matches!(c[j - 1], 'l' | 'L') && matches!(c[j + 1], 'l' | 'L')))
                {
                    j += 1;
                }
                let tok = &c[i..j];
                let original: String = tok.iter().map(|&x| if x == '’' { '\'' } else { x }).collect();
                let min = original.to_lowercase();

                // Diccionario del usuario.
                if let Some(r) = self.dicc.get(&min) {
                    let r = r.clone();
                    self.decir(&r);
                    i = j;
                    continue;
                }
                // «Čapek», «Привет», «λόγος», «Δt».
                if !min.is_ascii() && self.ajena(tok, &min) {
                    i = j;
                    continue;
                }
                // «Di' la verità», pero no «la parola 'di'».
                if matches!(c.get(j), Some('\'' | '’')) && !matches!(i.checked_sub(1).map(|k| c[k]), Some('\'' | '‘' | '’')) {
                    if let Some(t) = self.idioma.cortada(&min) {
                        self.palabra(t);
                        i = j + 1;
                        continue;
                    }
                }
                // «Vingt-quatre».
                if c.get(j) == Some(&'-') {
                    if let Some((t, fin)) = self.idioma.unido(&c, i) {
                        self.decir(&t);
                        i = fin;
                        continue;
                    }
                }
                // «US$ 20», «EUR 5», «dic 2024», «May 5».
                let abrevia = self.aj.si(param::ABREVIATURAS);
                let importe = if ch.is_ascii_uppercase() { cantidades::dinero(self.idioma, &c, i, abrevia, self.completa()) } else { None };
                if let Some((t, fin)) = importe {
                    self.decir(&t);
                    i = self.por(&c, fin);
                    continue;
                }
                if let Some((t, fin)) = cantidades::fecha(self.idioma, &c, i, abrevia) {
                    self.decir(&t);
                    i = fin;
                    continue;
                }
                // «9am», «at 9 am»: la hora, y no el verbo «am».
                if min == "am" && self.idioma.codigo().starts_with("en") && es_cifra(&c, i.wrapping_sub(1 + (i > 1 && espacio(&c, i - 1)) as usize)) {
                    self.deletrear_palabra(tok);
                    i = j;
                    continue;
                }
                // «Lun-vie», «Mo. bis Fr.», «Sat & Sun», «L-V 9:00-14:00».
                if let Some((t, fin)) = cantidades::dias_juntos(self.idioma, &c, i).filter(|_| abrevia && (tok.len() > 1 || self.completa())) {
                    self.decir(&t);
                    i = fin;
                    continue;
                }
                // «a. C.», «c.-à-d.», «Mme Durand», «n.º 5».
                if self.aj.si(param::ABREVIATURAS) {
                    if let Some(a) = self.en_corto(&c, i) {
                        i = self.abreviada(&a, &c);
                        continue;
                    }
                }
                // «U.S.A.», «D.N.I.», «a.m.».
                if j < n && c[j] == '.' && nivel('.') > nivel_usuario {
                    if let Some((trozos, fin)) = sigla_con_puntos(&c, i) {
                        self.con_puntos(&trozos);
                        if c[fin - 1] == '.' && cierra_frase(self.idioma, &c, fin) {
                            let p = self.pausa(Tonema::Punto);
                            self.cerrar(Tonema::Punto, p);
                        }
                        i = fin;
                        continue;
                    }
                }
                // «H2O», «Fe2O3»: una fórmula. «CO2», «AM4», «MI5»: dos
                // mayúsculas ante una cifra son dos letras, no una palabra.
                if self.aj.si(param::SIGLAS) && tok.len() <= 8 && (ch.is_ascii_uppercase() || min == "co") {
                    let (mut a, mut b) = (i, j);
                    while a > 0 && c[a - 1].is_ascii_alphanumeric() {
                        a -= 1;
                    }
                    while b < n && c[b].is_ascii_alphanumeric() {
                        b += 1;
                    }
                    let ante_cifra = c.get(j).is_some_and(|x| x.is_ascii_digit());
                    let par = tok.len() == 2 && tok[1].is_ascii_uppercase() && ante_cifra && (a == i || c[i - 1].is_ascii_digit());
                    let gas = min == "co" && a == i && b == j + 1 && c[j] == '2' && tok[1].is_lowercase() == tok[0].is_lowercase();
                    if ch.is_ascii_uppercase() && (par || es_formula(&c[a..b])) || gas {
                        let desde = self.dichas.len();
                        self.letra_a_letra(tok);
                        self.son_letras(desde);
                        i = j;
                        continue;
                    }
                }
                // «Siglo XX», «Felipe VI».
                if self.aj.si(param::ABREVIATURAS) && matches!(ch, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M') {
                    if let Some((t, sigue)) = romanos::leer(self.idioma, &c, i, j) {
                        self.decir(&t);
                        if sigue == j && romanos::sigue_tramo(&c, i, j) {
                            self.decir(cantidades::nexos(self.idioma.codigo()).hasta);
                        }
                        i = sigue;
                        continue;
                    }
                }
                // «Ver p. 5», «s. XV».
                if tok.len() == 1 && j < n && c[j] == '.' && self.aj.si(param::ABREVIATURAS) {
                    if let Some(t) = de_una_letra(self.idioma.codigo(), ch, &c[..i], &c[j + 1..]) {
                        self.decir(t);
                        i = j + 1;
                        continue;
                    }
                }
                // En la lectura literal, «s. XV» es «ese equis uve» y «Sr. Pérez» no se parte en dos.
                if !self.aj.si(param::ABREVIATURAS) {
                    // «EE. UU.», «D. N. I.»: sus letras, sin que los puntos corten la frase.
                    let siglas = abreviaturas::leer(self.idioma.codigo(), &c, i).filter(|a| a.partes && c[i..a.fin].iter().all(|x| x.is_uppercase() || matches!(x, '.' | ' ' | '\u{a0}')));
                    if let Some(a) = siglas {
                        let letras: Vec<char> = c[i..a.fin].iter().copied().filter(|x| x.is_alphabetic()).collect();
                        self.deletrear_palabra(&letras);
                        i = a.fin;
                        continue;
                    }
                    let romano = matches!(ch, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M') && romanos::leer(self.idioma, &c, i, j).is_some();
                    let punto = c.get(j) == Some(&'.')
                        && (tok.len() == 1 && de_una_letra(self.idioma.codigo(), ch, &c[..i], &c[j + 1..]).is_some()
                            || tok.len() > 1 && es_abreviatura(self.idioma.codigo(), &min, ch, &c[j + 1..]) && self.idioma.abreviatura(&min).is_some());
                    if romano || punto {
                        if romano || tok.len() == 1 || impronunciable(tok) {
                            self.deletrear_palabra(tok);
                        } else {
                            self.palabra(&min);
                        }
                        i = if punto { j + 1 } else { j };
                        continue;
                    }
                }
                // «Km/h», «°C»: tras una barra o un grado, una letra sola es su nombre.
                // «5 W», «40 m²»: tras un número, también.
                let tras_numero = i > 0 && es_cifra(&c, i - 1 - (i > 1 && espacio(&c, i - 1)) as usize) && !es_vocal_basica(ch.to_ascii_lowercase()) && !matches!(ch, 'y' | 'Y');
                let de_medida = !self.completa() && i > 0 && (tras_numero || matches!(c[i - 1], '°' | 'º') || c[i - 1] == '/' && i > 1 && c[i - 2].is_alphabetic());
                if tok.len() == 1 && (de_medida || es_nombre_de_letra(&c, i, self.idioma.codigo())) {
                    if let Some(t) = self.idioma.letra(min.chars().next().unwrap_or(ch)) {
                        let desde = self.dichas.len();
                        self.nombrar(&t);
                        // «I5», «i7»: la letra de un modelo no se dice como el pronombre.
                        if c.get(j).is_some_and(|x| x.is_ascii_digit()) {
                            self.son_letras(desde);
                        }
                        i = j;
                        continue;
                    }
                }
                // «Ctrl», «Strg», «Supr»: lo que pone en el teclado.
                if self.completa() {
                    if let Some(t) = self.idioma.tecla(&min) {
                        self.decir(t);
                        i = j;
                        continue;
                    }
                }
                // «YouTube», «Wi-Fi», «e-mail»: palabras de fuera, escritas de varias maneras.
                if self.aj.si(param::EXTRANJERISMOS) {
                    let mut m = j + 1;
                    while m < n && c[j] == '-' && c[m].is_alphabetic() {
                        m += 1;
                    }
                    let resto: String = c[(j + 1).min(n)..m.min(n)].iter().collect();
                    let junta = format!("{min}{}", resto.to_lowercase());
                    if m > j + 1 && extranjerismos::conoce(self.idioma, &junta) {
                        self.palabra(&junta);
                        i = m;
                        continue;
                    }
                    if extranjerismos::tiene(self.idioma, &min) {
                        self.palabra(&min);
                        i = j;
                        continue;
                    }
                }
                // Abreviaturas de dos partes: «p. ej.», «z. B.», «sig.ra».
                if j < n && c[j] == '.' && self.aj.si(param::ABREVIATURAS) {
                    let pegada = j + 1 < n && c[j + 1].is_alphabetic();
                    let mut k = j + 1;
                    if k < n && c[k] == ' ' {
                        k += 1;
                    }
                    let mut m = k;
                    while m < n && m - k < 7 && c[m].is_alphabetic() {
                        m += 1;
                    }
                    let acaba_en_punto = m < n && c[m] == '.';
                    let libre = m >= n || !c[m].is_alphanumeric();
                    if m > k && libre && (pegada || acaba_en_punto) {
                        let segunda: String = c[k..m].iter().collect::<String>().to_lowercase();
                        let mut claves = vec![format!("{min}.{segunda}")];
                        if pegada {
                            claves.push(format!("{min}{segunda}"));
                        }
                        let hallada = claves.iter().find_map(|cl| self.idioma.abreviatura(cl));
                        if let Some(exp) = hallada {
                            self.decir(exp);
                            i = if acaba_en_punto { m + 1 } else { m };
                            continue;
                        }
                    }
                }
                // «St. Louis», «Ft. Worth».
                if j < n && c[j] == '.' && self.aj.si(param::ABREVIATURAS) {
                    if let Some(t) = segun_lo_de_al_lado(self.idioma.codigo(), &min, ch, &c[..i], &c[j + 1..]) {
                        self.decir(t);
                        i = j + 1;
                        continue;
                    }
                }
                // Abreviaturas con punto.
                if tok.len() > 1 && j < n && c[j] == '.' && self.aj.si(param::ABREVIATURAS) && es_abreviatura(self.idioma.codigo(), &min, ch, &c[j + 1..]) {
                    if let Some(exp) = self.idioma.abreviatura(&min) {
                        self.decir(exp);
                        i = j + 1;
                        continue;
                    }
                }
                let mayus = tok.iter().filter(|x| x.is_uppercase()).count();
                let todo_mayus = mayus == tok.len();
                if self.completa() {
                    if let Some(t) = siglas::expande(self.idioma.codigo(), &min) {
                        self.decir(t);
                        i = j;
                        continue;
                    }
                }
                // Con lo que lleve pegado: «l'UE», «los PDFs», «NVDA's».
                let partes = siglas::partes(self.idioma.codigo(), tok);
                let rotulo = rodeada_de_mayusculas(self.idioma, &c, i, j);
                let decidido = partes.and_then(|p| siglas::decide(self.idioma.codigo(), &p.sigla.iter().collect::<String>().to_lowercase(), rotulo));
                if let (Some(p), true) = (partes, self.aj.si(param::SIGLAS)) {
                    if es_estado(self.idioma.codigo(), &c, i, j) || decidido.unwrap_or_else(|| self.idioma.sigla(p.sigla)) {
                        // Finés: «EU:n», «PDF:ssä».
                        if let Some((ultima, fin)) = romanos::sigla_declinada(self.idioma, p.sigla, &c, j) {
                            self.deletrear_palabra(&p.sigla[..p.sigla.len() - 1]);
                            self.separar();
                            self.nombrar(&ultima);
                            i = fin;
                            continue;
                        }
                        self.deletrear_sigla(p);
                        i = j;
                        continue;
                    }
                }
                // «LaTeX» se dice con «k»; en alemán, con el sonido de «ich».
                let propia: Option<&[&str]> = match (tok.iter().collect::<String>().as_str(), &self.idioma.codigo()[..2]) {
                    ("LaTeX", "en") => Some(&["laytek"]),
                    ("LaTeX", "de") => Some(&["latech"]),
                    ("LaTeX", "es" | "ca" | "gl" | "eu") => Some(&["látek"]),
                    ("LaTeX", _) => Some(&["latek"]),
                    ("BibTeX", "de") => Some(&["bib", "tech"]),
                    ("BibTeX", _) => Some(&["bib", "tek"]),
                    ("WinRAR", _) => Some(&["win", "rar"]),
                    // En alemán «ID» se dice a la inglesa, como en la voz de referencia.
                    ("ID", "de") => Some(&["aidi"]),
                    ("IDs", "de") => Some(&["aidis"]),
                    _ => None,
                };
                if let Some(partes) = propia {
                    for (n, p) in partes.iter().enumerate() {
                        self.pegada = n > 0;
                        self.palabra(p);
                    }
                    i = j;
                    continue;
                }
                // Palabras escritas con mayúsculas en medio: «JavaScript»,
                // «HTMLElement», «macOS», «IPv4».
                let una = self.aj.si(param::EXTRANJERISMOS) && extranjerismos::conoce(self.idioma, &min);
                // «IPv4»; «HEi», con dos mayúsculas por error, es una palabra.
                let corta = tok.len() == 3 && tok[0].is_uppercase() && tok[1].is_uppercase() && tok[2].is_lowercase() && c.get(j).is_some_and(|x| x.is_ascii_digit());
                // «LehrerInnen», «StudentIn»: la «I» interior del alemán no parte la palabra.
                let binnen = self.idioma.codigo().starts_with("de") && con_i_interior(tok);
                // «Los PINs», «las APIs», y en finés «WASAPIn», «ARIAlle»: una
                // sigla que se dice como palabra forma una sola con su plural
                // o con su caso.
                let cabeza = tok.iter().take_while(|x| x.is_uppercase()).count();
                let cola = &tok[cabeza..];
                let finlandes = self.idioma.codigo().starts_with("fi");
                let con_cola = cabeza >= 2
                    && !cola.is_empty()
                    && cola.iter().all(|x| x.is_lowercase())
                    && !c.get(j).is_some_and(|x| x.is_ascii_digit())
                    && if finlandes { cola.len() <= 4 } else { cola == ['s'] }
                    && !(self.aj.si(param::SIGLAS) && {
                        let w: String = tok[..cabeza].iter().collect::<String>().to_lowercase();
                        siglas::decide(self.idioma.codigo(), &w, false).unwrap_or_else(|| self.idioma.sigla(&tok[..cabeza]))
                    });
                if mayus >= 1 && !todo_mayus && (tok.len() >= 4 || corta) && !una && !binnen && !con_cola && !self.idioma.conocida(&min) && !parece_errata(tok) {
                    let trozos = partir_mixta(tok);
                    if trozos.len() > 1 {
                        self.mayuscula = tok[0].is_uppercase();
                        self.decir_mixta(tok, &trozos);
                        self.mayuscula = false;
                        i = j;
                        continue;
                    }
                }
                if self.aj.si(param::SIGLAS) && decidido.is_none() && impronunciable(tok) && self.dicc.get(&min).is_none() {
                    self.deletrear_palabra(tok);
                    i = j;
                    continue;
                }
                // «Ein- und ausschalten»: el trozo cortado lleva su acento.
                if c.get(j) == Some(&'-') && !c.get(j + 1).is_some_and(|x| x.is_alphanumeric()) && self.idioma.codigo().starts_with("de") {
                    self.nombrar(&min);
                    if let Some(p) = self.dichas.last_mut() {
                        p.colgante = true;
                    }
                    i = j + 1;
                    continue;
                }
                self.mayuscula = tok[0].is_uppercase() && (!todo_mayus || tok.len() == 1);
                // «Angel», «ULTIMO», «l'Etat»: la tilde que se omite en las mayúsculas.
                let con_mayuscula = tok.iter().rposition(|x| matches!(x, '\'' | '’')).map_or(tok[0], |k| *tok.get(k + 1).unwrap_or(&tok[0])).is_uppercase();
                let con_tilde = tildes::devolver(self.idioma.codigo(), &min, con_mayuscula);
                self.palabra(con_tilde.as_deref().unwrap_or(&min));
                self.mayuscula = false;
                i = j;
                continue;
            }

            // --- Signos, símbolos y emojis ---
            let mut rep = 1;
            while i + rep < n && c[i + rep] == ch {
                rep += 1;
            }
            let hablar = nivel(ch) <= nivel_usuario;
            let prev_alnum = i > 0 && c[i - 1].is_alphanumeric();
            let sig = c.get(i + rep).copied();
            let sig_alnum = sig.map(|x| x.is_alphanumeric()).unwrap_or(false);
            let sig_espacio = sig.map(|x| x.is_whitespace()).unwrap_or(true);

            // Emojis y secuencias de varios caracteres.
            if es_emoji(ch) || ('\u{1F1E6}'..='\u{1F1FF}').contains(&ch) || (i + 1 < n && c[i + 1] == '\u{20e3}') {
                if let Some((largo, nombre)) = self.buscar_secuencia(&c, i) {
                    let mut veces = 1;
                    let mut j = i + largo;
                    while j + largo <= n && c[i..i + largo] == c[j..j + largo] {
                        veces += 1;
                        j += largo;
                    }
                    if self.aj.si(param::EMOJIS) {
                        self.corte();
                        self.decir(&nombre);
                        if veces > 1 {
                            if self.aj.si(param::REPETICIONES) {
                                let t = self.idioma.cardinal(veces as u64, true);
                                self.decir(&t);
                                self.decir(self.idioma.palabras().veces);
                            } else {
                                for _ in 1..veces {
                                    self.corte();
                                    self.decir(&nombre);
                                }
                            }
                        }
                        self.corte();
                    }
                    i = j;
                    continue;
                }
                if es_emoji(ch) {
                    i += 1;
                    continue;
                }
            }

            // Repeticiones largas: «-----», «=====».
            if rep >= 4 || (rep == 3 && ch != '.') {
                if hablar && nivel(ch) != 9 {
                    if self.aj.si(param::REPETICIONES) {
                        self.corte();
                        self.deletrear(ch);
                        let t = self.idioma.cardinal(rep as u64, true);
                        self.decir(&t);
                        self.decir(self.idioma.palabras().veces);
                    } else {
                        for _ in 0..rep {
                            self.corte();
                            self.deletrear(ch);
                        }
                    }
                }
                if ch == '.' {
                    let p = self.pausa(Tonema::Suspensivos);
                    self.cerrar(Tonema::Suspensivos, p);
                } else if matches!(ch, '!' | '?') {
                    let t = if ch == '!' { Tonema::Exclamacion } else { Tonema::Interrogacion };
                    let p = self.pausa(t);
                    self.cerrar(t, p);
                } else {
                    let p = self.pausa(Tonema::Coma);
                    self.cerrar(Tonema::Coma, p);
                }
                i += rep;
                continue;
            }

            match ch {
                '.' => {
                    if rep == 3 || (rep == 2) {
                        if hablar {
                            self.deletrear('…');
                        }
                        let p = self.pausa(Tonema::Suspensivos);
                        self.cerrar(Tonema::Suspensivos, p);
                        i += rep;
                        continue;
                    }
                    if prev_alnum && sig_alnum {
                        // «archivo.txt», «v2.0»: el punto se nombra.
                        self.separar();
                        self.deletrear('.');
                        self.separar();
                    } else {
                        if hablar {
                            self.deletrear('.');
                        }
                        if !punto_de_inicial(&c, i) {
                            let p = self.pausa(Tonema::Punto);
                            self.cerrar(Tonema::Punto, p);
                        }
                    }
                }
                '…' => {
                    if hablar {
                        self.deletrear('…');
                    }
                    let p = self.pausa(Tonema::Suspensivos);
                    self.cerrar(Tonema::Suspensivos, p);
                }
                ',' => {
                    if hablar {
                        self.deletrear(',');
                    }
                    let mut p = self.pausa(Tonema::Coma);
                    // «No lo sé», me contó. "I don't know," she told me. La
                    // coma que cierra una cita apenas separa.
                    let cita = crate::coletillas::comillas(self.idioma.codigo());
                    let fuera = cita.fuera && i >= 2 && cierra_cita(c[i - 1]) && c[i - 1] != '\'' && !c[i - 2].is_whitespace();
                    let dentro = cita.dentro && c.get(i + 1).is_some_and(|x| cierra_cita(*x)) && c.get(i + 2).is_none_or(|x| x.is_whitespace());
                    if !hablar && (fuera || dentro) {
                        p *= crate::coletillas::BREVE;
                    }
                    self.cierre = Cierre::Coma;
                    self.cerrar(Tonema::Coma, p);
                }
                ';' => {
                    if hablar {
                        self.deletrear(';');
                    }
                    let p = self.pausa(Tonema::DosPuntos);
                    self.cl.matiz.punto_y_coma = true;
                    self.cerrar(Tonema::DosPuntos, p);
                    self.cl.matiz.punto_y_coma = false;
                }
                ':' => {
                    if prev_alnum && !sig_espacio {
                        self.separar();
                        self.deletrear(':');
                        self.separar();
                    } else {
                        if hablar {
                            self.deletrear(':');
                        }
                        let p = self.pausa_dos_puntos();
                        self.cerrar(Tonema::DosPuntos, p);
                    }
                }
                '!' | '?' => {
                    // «?!» y «!?» cuentan como un solo cierre.
                    let mut j = i + rep;
                    while j < n && matches!(c[j], '!' | '?') {
                        j += 1;
                    }
                    if hablar {
                        self.deletrear(ch);
                    }
                    let t = if ch == '?' { Tonema::Interrogacion } else { Tonema::Exclamacion };
                    let mut p = self.pausa(t);
                    // «¿Vienes? preguntó ella.», «What? no way.»: la oración
                    // sigue, y la pausa es la de una coma; si ahí acaba una
                    // cita ("Stop!" she said), la de una coletilla.
                    if let (false, Some(cita)) = (hablar, sigue_la_oracion(&c, j)) {
                        p = self.pausa(Tonema::Coma);
                        // En francés el signo va suelto («Tu viens ?»), y
                        // entonces la cita no cuenta.
                        let pegado = i > 0 && !c[i - 1].is_whitespace();
                        if cita && pegado && crate::coletillas::comillas(self.idioma.codigo()).pregunta {
                            p *= crate::coletillas::BREVE;
                        }
                        self.cierre = Cierre::Interior;
                        self.cl.matiz.interior = true;
                    }
                    self.cerrar(t, p);
                    i = j;
                    continue;
                }
                '¿' | '¡' => {
                    if !self.cl.segs.is_empty() {
                        // «Entonces ¿vienes?»: la pausa de una coma, como en la referencia.
                        let p = self.pausa(Tonema::Coma);
                        self.cerrar(Tonema::Coma, p);
                    }
                    if hablar {
                        self.deletrear(ch);
                    }
                }
                // «9 AM-5 PM», «9:00 a.m. – 5:00 p.m.».
                '-' | '–' if rep == 1 && !hablar && self.idioma.codigo().starts_with("en") && cantidades::tras_am_pm(&c, i) => {
                    self.separar();
                    self.decir("to");
                }
                // «Lo dijo (creo).», «¿Vienes (hoy)?»: tras lo que se cierra
                // viene el signo, y es él quien acaba la cláusula.
                ')' | ']' | '}' | '—' | '–' if !hablar && ante_un_signo(&c, i + rep) => {}
                '(' | ')' | '[' | ']' | '{' | '}' | '—' | '–' => {
                    if hablar {
                        self.separar();
                        self.deletrear(ch);
                        self.separar();
                    } else if !self.cl.segs.is_empty() {
                        // La misma pausa que una coma, como en la voz de referencia.
                        let p = self.pausa(Tonema::Coma);
                        self.cierre = Cierre::Raya;
                        self.cerrar(Tonema::Coma, p);
                    }
                    // Lo que va entre paréntesis es un inciso.
                    self.cl.matiz.inciso = ch == '(' && !hablar;
                }
                '-' => {
                    if hablar {
                        self.separar();
                        self.deletrear(ch);
                        self.separar();
                    } else if rep == 1 && prev_alnum && !sig_espacio {
                        self.guion = true;
                        // «5-Tage-Woche»: el número va aparte.
                        self.guion_tras_cifra = c[i - 1].is_numeric();
                    } else if self.cl.segs.is_empty() {
                    } else if !prev_alnum && sig_espacio || self.idioma.raya_con_guion() && (!prev_alnum && sig.is_some_and(|x| x.is_alphabetic()) || prev_alnum && matches!(sig, Some(' ' | '\t'))) {
                        // Guion suelto entre espacios: la pausa de una coma. En
                        // español también el que va pegado a una sola palabra
                        // («-el nuevo-», «pre- y postoperatorio»).
                        let p = self.pausa(Tonema::Coma);
                        self.cierre = Cierre::Raya;
                        self.cerrar(Tonema::Coma, p);
                    } else if let (true, Some(p)) = (prev_alnum && matches!(sig, Some(' ' | '\t')), self.dichas.last_mut()) {
                        // «Vor- und Nachteile», «in- and output»: es media
                        // palabra y va con su acento.
                        p.colgante = true;
                    }
                }
                // «Tom & Jerry», «R&D». Con toda la puntuación se nombra el signo.
                '&' if rep == 1 && nivel_usuario < 3 && une_palabras(&c, i) && !cantidades::nexos(self.idioma.codigo()).y.is_empty() => {
                    let y = cantidades::nexos(self.idioma.codigo()).y;
                    let k = i + 1 + espacio(&c, i + 1) as usize;
                    let en_i = matches!((c.get(k), c.get(k + 1)), (Some('i' | 'I' | 'í' | 'Í'), Some(x)) if x.is_lowercase())
                        || matches!((c.get(k), c.get(k + 1), c.get(k + 2)), (Some('h' | 'H'), Some('i' | 'í'), Some(x)) if x.is_lowercase() && *x != 'e' && *x != 'a');
                    self.decir(if en_i && self.idioma.codigo().starts_with("es") { "e" } else { y });
                }
                // «#1» es «number one», aunque el signo se llame de otra manera.
                '#' if rep == 1 && es_cifra(&c, i + 1) && !prev_alnum && matches!(&self.idioma.codigo()[..2], "en" | "pt") => {
                    self.decir(if self.idioma.codigo().starts_with("en") { "number" } else { "número" });
                }
                _ => {
                    let nv = nivel(ch);
                    if nv != 9 && nv <= nivel_usuario {
                        // Símbolos compuestos de CLDR (por ejemplo, «#️⃣») o simples.
                        let mut consumidos = rep;
                        let mut nombre = self.idioma.simbolo(ch).map(|s| s.to_string());
                        if nombre.is_none() {
                            if let Some((largo, nom)) = self.buscar_secuencia(&c, i) {
                                nombre = Some(nom);
                                consumidos = if rep > 1 { rep } else { largo };
                            }
                        }
                        if let Some(nom) = nombre {
                            for _ in 0..rep.min(3) {
                                self.separar();
                                self.decir(&nom);
                            }
                            self.separar();
                        }
                        i += consumidos.max(1);
                        continue;
                    }
                }
            }
            i += rep.max(1);
        }
        // Fin del texto: la última cláusula cae como una enunciativa y no
        // deja silencio detrás, para que el lector de pantalla responda ya.
        if !self.cl.segs.is_empty() || !self.cl.marcas.is_empty() {
            let marcas = self.cl.marcas.clone();
            if self.cl.segs.is_empty() {
                let mut cfin = self.nueva_clausula();
                cfin.tonema = Tonema::Continua;
                cfin.marcas = marcas;
                self.salida.push(cfin);
                self.cl.marcas.clear();
            } else {
                self.cerrar(Tonema::Punto, 0.0);
            }
        }
        // La última cláusula con sonido no deja silencio detrás, aunque la
        // sigan cláusulas vacías que solo llevan marcas.
        let ultima_vacia = self.salida.last().map(|u| u.segs.is_empty() && u.pausa_ms == 0.0).unwrap_or(false);
        if ultima_vacia {
            if let Some(u) = self.salida.iter_mut().rev().find(|u| !u.segs.is_empty()) {
                u.pausa_ms = 0.0;
            }
        }
        if let Some(u) = self.salida.last_mut() {
            u.pausa_ms = if u.segs.is_empty() { u.pausa_ms } else { 0.0 };
            let fin_real = texto.trim_end().chars().last();
            if u.tonema == Tonema::Coma && !u.segs.is_empty() && !matches!(fin_real, Some(',')) {
                u.tonema = Tonema::Punto;
                if let Some(t) = self.traza.as_mut() {
                    if t.ends_with(',') {
                        t.pop();
                        t.push('.');
                    }
                }
            }
        }
    }
}

/// Convierte un texto en cláusulas de fonemas listas para sintetizar.
/// Emoticonos de texto más habituales y el emoji al que equivalen; así se
/// leen con el mismo nombre, y en el mismo idioma, que el emoji.
fn emoticono(tok: &str) -> Option<&'static str> {
    const TABLA: &[(&str, &str)] = &[
        (":)", "🙂"), (":-)", "🙂"), ("(:", "🙂"), ("=)", "🙂"), (":]", "🙂"),
        (":D", "😃"), (":-D", "😃"), ("=D", "😃"), ("xD", "😆"), ("XD", "😆"),
        (";)", "😉"), (";-)", "😉"), (";D", "😉"),
        (":(", "🙁"), (":-(", "🙁"), ("=(", "🙁"), (":[", "🙁"),
        (":'(", "😢"), (":'-(", "😢"), (":,(", "😢"), (":'D", "😂"),
        (":P", "😛"), (":-P", "😛"), (":p", "😛"), (":-p", "😛"), (";P", "😜"), (";-P", "😜"),
        (":O", "😮"), (":-O", "😮"), (":o", "😮"), (":-o", "😮"),
        (":*", "😘"), (":-*", "😘"),
        (":|", "😐"), (":-|", "😐"),
        (":/", "😕"), (":-/", "😕"), (":\\", "😕"), (":-\\", "😕"),
        (":S", "😖"), (":-S", "😖"), (":s", "😖"),
        (":$", "😳"), (":-$", "😳"), ("o_O", "😳"), ("O_o", "😳"), ("O_O", "😳"),
        ("B)", "😎"), ("B-)", "😎"), ("8)", "😎"), ("8-)", "😎"),
        (">:(", "😠"), (">:-(", "😠"), (":@", "😠"),
        ("^_^", "😊"), ("^^", "😊"), ("^-^", "😊"),
        ("-_-", "😑"), ("T_T", "😭"), ("T.T", "😭"), (";_;", "😭"),
        ("<3", "❤"), ("</3", "💔"), (":3", "😺"), (":x", "🤐"), (":X", "🤐"),
        (r"\o/", "🙌"), ("o/", "👋"), (r"\o", "👋"), (":+1:", "👍"), (":-1:", "👎"),
    ];
    TABLA.iter().find(|(t, _)| *t == tok).map(|(_, e)| *e)
}

/// Letras que en su idioma son también una palabra y se dicen de otra manera que
/// su nombre: la «y» de «pan y vino», la «è» italiana. Quien sabe que se ha
/// escrito una palabra lo pide con `ESC{c=0}`.
fn palabra_de_una_letra(codigo: &str, letra: char) -> bool {
    let l = letra.to_lowercase().next().unwrap_or(letra);
    match &codigo[..2] {
        "es" => l == 'y',
        "ca" => matches!(l, 'a' | 'i' | 'o'),
        "gl" => matches!(l, 'a' | 'e' | 'o' | 'á' | 'é' | 'ó'),
        "it" => matches!(l, 'a' | 'e' | 'i' | 'o' | 'à' | 'è' | 'é' | 'ì' | 'ò' | 'ù'),
        "pt" => matches!(l, 'a' | 'e' | 'o' | 'à' | 'é' | 'ó'),
        _ => false,
    }
}

pub fn analizar(texto: &str, aj: &Ajustes, idioma: &'static dyn Idioma, dicc: &Diccionario, modo_caracter: bool) -> Vec<Clausula> {
    let mut a = Analizador {
        aj,
        dicc,
        base: idioma,
        idioma,
        local: Local::default(),
        modo_caracter,
        por_palabras: false,
        cl: Clausula::nueva(Tonema::Punto),
        dichas: Vec::new(),
        previa: String::new(),
        antepenultima: String::new(),
        extranjera: false,
        tonica: None,
        mayuscula: false,
        separada: false,
        guion: false,
        guion_tras_cifra: false,
        pegada: false,
        tras_guion: false,
        abre: false,
        salida: Vec::new(),
        cierre: Cierre::Otro,
        cierre_previo: Cierre::Otro,
        traza: None,
    };
    a.cl = a.nueva_clausula();
    a.analizar(texto);
    // Tras la última cláusula con sonido no viene nada.
    if let Some(u) = a.salida.iter_mut().rev().find(|c| !c.segs.is_empty()) {
        u.matiz.ultima = true;
    }
    a.salida
}

/// Devuelve el texto tal como se va a decir: palabras en minúsculas y, tras
/// cada grupo, el signo que marca su entonación. Sirve para pruebas.
pub fn normalizar(texto: &str, aj: &Ajustes, idioma: &'static dyn Idioma, dicc: &Diccionario, modo_caracter: bool) -> String {
    let mut a = Analizador {
        aj,
        dicc,
        base: idioma,
        idioma,
        local: Local::default(),
        modo_caracter,
        por_palabras: false,
        cl: Clausula::nueva(Tonema::Punto),
        dichas: Vec::new(),
        previa: String::new(),
        antepenultima: String::new(),
        extranjera: false,
        tonica: None,
        mayuscula: false,
        separada: false,
        guion: false,
        guion_tras_cifra: false,
        pegada: false,
        tras_guion: false,
        abre: false,
        salida: Vec::new(),
        cierre: Cierre::Otro,
        cierre_previo: Cierre::Otro,
        traza: Some(String::new()),
    };
    a.cl = a.nueva_clausula();
    a.analizar(texto);
    a.traza.unwrap_or_default()
}

/// Regla general para decidir si una palabra en mayúsculas se deletrea.
pub fn sigla_generica(w: &[char]) -> bool {
    parece_sigla(w)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn trozos(w: &str) -> Vec<String> {
        let tok: Vec<char> = w.chars().collect();
        let cortes = partir_mixta(&tok);
        cortes.iter().enumerate().map(|(n, &a)| tok[a..cortes.get(n + 1).copied().unwrap_or(tok.len())].iter().collect()).collect()
    }

    #[test]
    fn cortes_de_una_palabra_con_mayusculas_en_medio() {
        assert_eq!(trozos("JavaScript"), ["Java", "Script"]);
        assert_eq!(trozos("macOS"), ["mac", "OS"]);
        assert_eq!(trozos("HTMLElement"), ["HTML", "Element"]);
        assert_eq!(trozos("NVDAObject"), ["NVDA", "Object"]);
        assert_eq!(trozos("QWidget"), ["Q", "Widget"]);
        // «ht» tampoco: «XMLH», «ttp» (que se deletrea) y la palabra.
        assert_eq!(trozos("XMLHttpRequest"), ["XMLH", "ttp", "Request"]);
        // «mw» no abre palabra: la «M» es de la sigla.
        assert_eq!(trozos("VMware"), ["VM", "ware"]);
        // Una minúscula suelta tras la sigla es otra letra.
        assert_eq!(trozos("IPv"), ["IP", "v"]);
        assert_eq!(trozos("Hola"), ["Hola"]);
    }

    #[test]
    fn dos_mayusculas_por_error() {
        let errata = |w: &str| parece_errata(&w.chars().collect::<Vec<_>>());
        for w in ["HOla", "ESto", "OBrigado", "WHen", "CHico", "BOnjour", "KAnn", "PEro", "QUeso", "STop"] {
            assert!(errata(w), "{w}");
        }
        // Un prefijo de una letra y su palabra, o un arranque imposible.
        for w in ["QWidget", "XBox", "GObject", "IAccessible", "EMail", "IUnknown", "DBus", "TForm", "KMail", "JUnit", "Hola", "HOLA", "HTMLElement", "IPv"] {
            assert!(!errata(w), "{w}");
        }
    }

    #[test]
    fn formulas() {
        let formula = |w: &str| es_formula(&w.chars().collect::<Vec<_>>());
        for w in ["H2O", "H2SO4", "Fe2O3", "CaCO3", "CH3COOH", "C6H12O6", "Na2CO3", "Y2K", "B2B"] {
            assert!(formula(w), "{w}");
        }
        // Una palabra con sus cifras al final, un solo símbolo o letras que no son de ninguno.
        for w in ["WIN10", "ISO9001", "Win10", "Note10", "FIFA23", "COVID19", "CO2", "A4", "I5", "MP3", "NaCl", "2H2O", "Casa"] {
            assert!(!formula(w), "{w}");
        }
    }
}
