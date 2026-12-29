//! Abreviaturas que no se pueden leer por partes: «z. B.», «p. ex.», «Mme
//! Durand», «n.º 5», «c/ Mayor».
//!
//! Están en `datos/abreviaturas.txt`, que explica cómo se escribe cada una y
//! qué tiene que venir detrás para que valga. Las que son una palabra con su
//! punto («sr.», «pág.») las da además cada idioma en
//! [`Idioma::abreviatura`](crate::idiomas::Idioma::abreviatura).

use std::collections::HashMap;
use std::sync::OnceLock;

struct Entrada {
    escrita: Vec<char>,
    dicho: &'static str,
    /// Lo que tiene que venir detrás («n», «N», «m», «nN», «i» o «f») o delante
    /// («tn»).
    sigue: &'static str,
    /// El punto del final puede faltar.
    punto_libre: bool,
    /// Detrás puede acabar la frase: «etc. Luego…».
    cierra: bool,
    /// Solo en minúscula: «franz.» es francés; «Franz.», un nombre.
    exacta: bool,
}

/// Una abreviatura encontrada en el texto.
#[derive(Debug, PartialEq)]
pub struct Hallada {
    pub dicho: String,
    /// Dónde acaba.
    pub fin: usize,
    /// Su punto cierra también la frase.
    pub cierra: bool,
    /// Tiene más de una parte: «z. B.», «c/», «p.zza».
    pub partes: bool,
}

type Tabla = HashMap<(&'static str, char), Vec<Entrada>>;

/// La tabla, por idioma y primera letra, con las más largas delante.
fn tabla() -> &'static Tabla {
    static T: OnceLock<Tabla> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Tabla::new();
        let mut idioma = "";
        for l in include_str!("../datos/abreviaturas.txt").lines().map(str::trim) {
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            if let Some(x) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                idioma = x;
                continue;
            }
            let Some((a, dicho, cierra)) =
                l.split_once(" => ").map(|(a, d)| (a, d, true)).or_else(|| l.split_once(" = ").map(|(a, d)| (a, d, false)))
            else {
                continue;
            };
            let (a, exacta) = a.strip_prefix('=').map_or((a, false), |a| (a, true));
            let (a, sigue) = a.trim_end_matches('}').split_once(" {").unwrap_or((a, ""));
            let (a, punto_libre) = a.strip_suffix("(.)").map_or((a, false), |a| (a, true));
            let escrita: Vec<char> = a.chars().collect();
            let clave = (idioma, minuscula(escrita[0]));
            t.entry(clave).or_default().push(Entrada { escrita, dicho, sigue, punto_libre, cierra, exacta });
        }
        for v in t.values_mut() {
            v.sort_by_key(|e| std::cmp::Reverse((e.escrita.len(), !e.sigue.is_empty())));
        }
        t
    })
}

fn minuscula(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn blanco(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}')
}

/// Primer sitio desde `k` que no es un espacio.
fn tras_blancos(c: &[char], mut k: usize) -> usize {
    while c.get(k).is_some_and(|&x| blanco(x)) {
        k += 1;
    }
    k
}

/// ¿Está escrita en `i` la abreviatura `e`? Devuelve dónde acaba.
fn coincide(e: &Entrada, lengua: &str, c: &[char], i: usize) -> Option<usize> {
    let letras = e.escrita.iter().filter(|x| x.is_alphabetic()).count();
    let una = !e.escrita.iter().enumerate().any(|(n, x)| !x.is_alphabetic() && n + 1 < e.escrita.len());
    let resto_mayus = e.escrita[1..].iter().filter(|x| x.is_alphabetic()).all(|x| x.is_uppercase());
    // Lo que se admite además de lo escrito: la primera en mayúscula, si así no
    // parecen iniciales, y toda en mayúsculas si es una sola palabra.
    let barra = e.escrita.ends_with(&['/']);
    let primera = !e.exacta && e.escrita[0].is_lowercase() && (barra || letras > 1 && (una || !resto_mayus));
    let gritada = !e.exacta && una && letras > 2;
    let compara = |todo: bool| {
        let mut k = i;
        for (n, &x) in e.escrita.iter().enumerate() {
            if x == ' ' {
                k += c.get(k).is_some_and(|&y| blanco(y)) as usize;
                continue;
            }
            let y = *c.get(k)?;
            // Gritada va toda en mayúsculas: «ESIM.» sí; «eSIM» es otra cosa.
            let vale = if todo {
                y == x && !y.is_lowercase() || x == '\'' && y == '’' || y.is_uppercase() && minuscula(y) == minuscula(x)
            } else {
                y == x || x == '\'' && y == '’' || n == 0 && primera && y.is_uppercase() && minuscula(y) == x
            };
            if !vale {
                return None;
            }
            k += 1;
        }
        Some(k)
    };
    let mut k = compara(false).or_else(|| if gritada { compara(true) } else { None })?;
    if e.punto_libre && c.get(k) == Some(&'.') {
        k += 1;
    }
    let sigue = c.get(k).copied();
    let bien = match (e.escrita[e.escrita.len() - 1], c.get(k.wrapping_sub(1))) {
        // «c/ Mayor», «c/Mayor»; «a/b» y «/c/usr», no.
        ('/', _) => {
            let resto = c[k..].iter().take_while(|x| !x.is_whitespace()).collect::<Vec<_>>();
            resto.is_empty() || resto.len() > 2 && resto.iter().all(|x| x.is_alphabetic() || matches!(x, ',' | '.' | ';' | ')'))
        }
        ('-', _) => sigue.is_some_and(|x| x.is_alphabetic()),
        (_, Some('.')) => !sigue.is_some_and(|x| x.is_alphanumeric()),
        // Sin punto es una palabra entera: ni «Mme's» ni «dr.com».
        _ => {
            let pegado = matches!(sigue, Some('+' | '#')) || matches!(sigue, Some('\'' | '’' | '.' | '/' | '@' | '_')) && c.get(k + 1).is_some_and(|x| x.is_alphanumeric());
            !sigue.is_some_and(|x| x.is_alphanumeric()) && !pegado
        }
    };
    (bien && cumple(e.sigue, lengua, c, i, k)).then_some(k)
}

/// ¿Tiene la abreviatura `c[i..k]` detrás, o delante, lo que necesita?
fn cumple(sigue: &str, lengua: &str, c: &[char], i: usize, k: usize) -> bool {
    if sigue == "tn" {
        // «5e arr.», «S. 5 f.», «1.200 hab.».
        let previa = c[..i].iter().rev().skip_while(|x| blanco(**x)).take_while(|x| !x.is_whitespace());
        return previa.clone().last().is_some_and(|x| x.is_ascii_digit()) || previa.take(3).any(|x| x.is_ascii_digit());
    }
    let s = tras_blancos(c, k);
    let palabra: Vec<char> = c[s.min(c.len())..].iter().copied().take_while(|x| x.is_alphanumeric()).collect();
    let tras = c.get(s + palabra.len());
    let Some(&p) = palabra.first() else {
        return sigue.is_empty() || sigue == "f" || sigue == "i" && matches!(c.get(s), Some(',' | ';' | ':' | ')'));
    };
    let romano = palabra.iter().all(|x| matches!(x, 'I' | 'V' | 'X' | 'L' | 'C')) && !(palabra.len() == 1 && tras == Some(&'.'));
    let numero = p.is_ascii_digit() || romano;
    let nombre = p.is_uppercase() && !romano && (sigue == "f" || !empieza_frase(lengua, c, k));
    match sigue {
        "n" => numero,
        "N" => nombre,
        "nN" => numero || nombre,
        "m" => p.is_lowercase(),
        "i" => p.is_lowercase() || numero,
        // Cierra la frase, o le sigue un signo.
        "f" => c.get(k.wrapping_sub(1)) == Some(&'.') && s > k && nombre || c.get(s).is_some_and(|x| !x.is_alphanumeric()),
        _ => true,
    }
}

/// «N.º 5», «n° 5», «Nº5», «n.os 5 y 6»: la palabra «número» de cada idioma.
fn numero(lengua: &str, c: &[char], i: usize) -> Option<Hallada> {
    if !matches!(c.get(i), Some('n' | 'N')) {
        return None;
    }
    let mut k = i + 1 + (c.get(i + 1) == Some(&'.')) as usize;
    let plural = match c.get(k)? {
        'º' | '°' | '˚' => {
            k += 1;
            let s = c.get(k) == Some(&'s');
            k += s as usize;
            s
        }
        'o' if c.get(k - 1) == Some(&'.') && c.get(k + 1) == Some(&'s') => {
            k += 2;
            true
        }
        _ => return None,
    };
    // «N.º 5», pero no «n°bc».
    if c.get(k).is_some_and(|x| x.is_alphabetic()) {
        return None;
    }
    let (uno, varios) = match lengua {
        "es" | "gl" | "pt" | "ca" => ("número", "números"),
        "it" => ("numero", "numeri"),
        "fr" => ("numéro", "numéros"),
        "de" => ("Nummer", "Nummern"),
        "en" => ("number", "numbers"),
        "eu" => ("zenbakia", "zenbakiak"),
        "fi" => ("numero", "numerot"),
        _ => return None,
    };
    Some(Hallada { dicho: if plural { varios } else { uno }.to_string(), fin: k, cierra: false, partes: true })
}

/// «Hauptstr. 5», «in der Bahnhofstr. wohnt»: calles alemanas de una palabra.
fn calle_alemana(c: &[char], i: usize) -> Option<Hallada> {
    let largo = c[i..].iter().take_while(|x| x.is_alphabetic()).count();
    let base = largo.checked_sub(3).filter(|&n| n > 2 && c[i].is_uppercase() && c[i + n..i + largo] == ['s', 't', 'r'])?;
    let punto = c.get(i + largo) == Some(&'.');
    let fin = i + largo + punto as usize;
    let numero = c.get(fin) == Some(&' ') && c.get(fin + 1).is_some_and(|x| x.is_ascii_digit());
    if !punto && !numero || c.get(fin).is_some_and(|x| x.is_alphanumeric()) {
        return None;
    }
    let dicho = c[i..i + base].iter().collect::<String>() + "straße";
    Some(Hallada { dicho, fin, cierra: punto && empieza_frase("de", c, fin), partes: false })
}

/// «Au XIXe s.», «IIe s. av. J.-C.»: la «s.» que sigue a un siglo francés.
fn siglo_frances(c: &[char], i: usize) -> Option<Hallada> {
    if c.get(i..i + 2) != Some(&['s', '.'][..]) || i < 3 || !blanco(c[i - 1]) || c.get(i + 2).is_some_and(|x| x.is_alphanumeric()) {
        return None;
    }
    let previa: Vec<char> = c[..i - 1].iter().rev().copied().take_while(|x| x.is_alphanumeric()).collect();
    let previa: String = previa.into_iter().rev().collect();
    let n = ["ème", "er", "e", "è"].iter().find_map(|s| previa.strip_suffix(s))?;
    let vale = !n.is_empty() && (n.chars().all(|x| matches!(x, 'I' | 'V' | 'X')) || n.chars().all(|x| x.is_ascii_digit()));
    vale.then(|| Hallada { dicho: "siècle".to_string(), fin: i + 2, cierra: empieza_frase("fr", c, i + 2), partes: false })
}

/// Palabras que, con mayúscula, casi siempre empiezan frase. Hacen falta tras
/// un punto que puede ser solo de abreviatura: «in the U.S. The company…».
#[rustfmt::skip]
const ABREN: [(&str, &str); 10] = [
    ("ca", "aquest aquesta això així després llavors també però quan segons ara avui cada tot hi no si durant"),
    ("de", "der die das den dem des ein eine einer einem einen eines er sie es wir ihr ich du man und aber oder doch denn in im am an auf bei mit nach vor von zu zum \
            zur für als wenn weil da dann danach dort hier jetzt heute gestern morgen so auch nur noch schon nicht kein keine alle viele einige manche diese dieser \
            dieses jede jeder sein seine ihre unser mein wer was wo wie warum wann nun damit dabei dazu deshalb trotzdem außerdem zuerst später früher seit bis durch \
            gegen ohne um über unter zwischen während wegen obwohl vielleicht bitte leider natürlich insgesamt zusätzlich anschließend schließlich laut"),
    ("en", "the a an he she it we they you this that these those there but and in on at when if however then his her their its our my after before since while for as \
            with from by to some many most all not so what who where why how here now today it's he's she's they're we're"),
    ("es", "también luego después entonces según esta este estos estas esto ese esa eso su sus no ya así aunque cuando mientras además cada todo todos hay es fue ahora \
            hoy pero durante desde hasta para por si está"),
    ("eu", "eta baina hori hau gero orain gaur bere ere ez bai nola zer non noiz"),
    ("fi", "hän se he ne me te minä sinä tämä tuo nämä nyt sitten mutta ja kun jos myös niin siellä täällä kaikki moni monet ei on oli"),
    ("fr", "le la les l un une des il elle on nous vous ils elles je ce cet cette ces c'est mais et en dans au aux pour par sur avec sans quand si puis ensuite \
            après avant depuis pendant selon chaque tous toutes son sa ses leur leurs notre votre mon ma aujourd'hui ici là alors ainsi aussi"),
    ("gl", "tamén logo despois entón segundo esta este estes estas isto ese esa iso seu súa non xa así aínda cando mentres ademais cada todo hai é foi agora hoxe pero durante"),
    ("it", "il lo la i gli le un uno una è ma e ed in nel nella nei al alla di da con per su se quando poi dopo prima secondo questo questa questi queste quello quella \
            suo sua non anche ogni tutti oggi ora così però mentre durante si"),
    ("pt", "também depois então segundo esta este estes estas isto esse essa isso seu sua não já assim ainda quando enquanto além cada tudo todos há é foi agora hoje mas durante"),
];

/// ¿Empieza una frase la palabra que sigue a `fin`? Mira solo si es de las que
/// en mitad de la frase irían en minúscula.
pub fn empieza_frase(lengua: &str, c: &[char], fin: usize) -> bool {
    let k = tras_blancos(c, fin);
    let palabra: String = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic() || matches!(x, '\'' | '’')).map(|&x| if x == '’' { '\'' } else { x }).collect();
    let mut letras = palabra.chars();
    if k == fin || !letras.next().is_some_and(|x| x.is_uppercase()) || letras.any(|x| x.is_uppercase()) {
        return false;
    }
    let w = palabra.to_lowercase();
    let w = if lengua == "fr" && w.starts_with("l'") { "l" } else { w.as_str() };
    ABREN.iter().find(|x| x.0 == lengua).is_some_and(|x| x.1.split_ascii_whitespace().any(|y| y == w))
}

/// La abreviatura que empieza en `i`, si hay alguna.
pub fn leer(codigo: &str, c: &[char], i: usize) -> Option<Hallada> {
    let lengua = codigo.get(..2)?;
    if i > 0 && (c[i - 1].is_alphanumeric() || matches!(c[i - 1], '/' | '\\' | '@' | '_' | '.')) {
        return None;
    }
    if let Some(h) = numero(lengua, c, i) {
        return Some(h);
    }
    let suelta = match lengua {
        "de" => calle_alemana(c, i),
        "fr" => siglo_frances(c, i),
        _ => None,
    };
    if suelta.is_some() {
        return suelta;
    }
    // La clave de la tabla solo usa el nombre del idioma mientras busca.
    let t = tabla();
    let lista = LENGUAS.iter().find(|x| **x == lengua).and_then(|l| t.get(&(*l, minuscula(*c.get(i)?))))?;
    let (e, fin) = lista.iter().find_map(|e| coincide(e, lengua, c, i).map(|fin| (e, fin)))?;
    let s = tras_blancos(c, fin);
    let mayuscula = s > fin && c.get(s).is_some_and(|x| x.is_uppercase());
    let partes = e.escrita.iter().enumerate().any(|(n, x)| !x.is_alphabetic() && (n + 1 < e.escrita.len() || *x != '.'));
    // En alemán también van con mayúscula los nombres: «usw. Danach…», pero
    // «50 v. Chr. Rom…».
    let punto = c[fin - 1] == '.' && (e.cierra || e.escrita.iter().filter(|x| **x == '.').count() > 1);
    let cierra = punto && (e.cierra && lengua != "de" && mayuscula || empieza_frase(lengua, c, fin));
    let mut dicho = e.dicho.to_string();
    if lengua == "de" && mayuscula && (dicho.ends_with("isch") || dicho.ends_with("lich")) {
        dicho.push_str(adjetivo_aleman(c, i));
    }
    Some(Hallada { dicho, fin, cierra, partes })
}

/// Terminación de un adjetivo alemán abreviado ante su nombre: «die franz.
/// Küche» (französische), «im engl. Text» (englischen).
fn adjetivo_aleman(c: &[char], i: usize) -> &'static str {
    let previa: Vec<char> = c[..i].iter().rev().copied().skip_while(|x| blanco(*x)).take_while(|x| x.is_alphabetic()).collect();
    let previa: String = previa.into_iter().rev().collect::<String>().to_lowercase();
    match previa.as_str() {
        "dem" | "den" | "des" | "im" | "am" | "vom" | "zum" | "zur" | "beim" | "ins" | "einem" | "einen" | "einer" | "eines" | "seinem" | "ihrem" | "keinem" => "en",
        "ein" | "kein" | "sein" | "ihr" => "er",
        _ => "e",
    }
}

/// ¿Empieza en `i` una abreviatura de varias palabras, como «v. Chr.»?
pub fn de_varias(codigo: &str, c: &[char], i: usize) -> bool {
    leer(codigo, c, i).is_some_and(|h| c[i..h.fin].iter().filter(|x| **x == '.').count() > 1)
}

const LENGUAS: [&str; 10] = ["ca", "de", "en", "es", "eu", "fi", "fr", "gl", "it", "pt"];

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tabla_bien_escrita() {
        let mut idioma = "";
        for l in include_str!("../datos/abreviaturas.txt").lines().map(str::trim) {
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            if let Some(x) = l.strip_prefix('[') {
                idioma = x.trim_end_matches(']');
                assert!(LENGUAS.contains(&idioma), "{l}");
                continue;
            }
            assert!(l.contains(" = ") || l.contains(" => "), "{idioma}: {l}");
            if let Some((_, r)) = l.split_once('{') {
                assert!(["n} =", "N} =", "m} =", "nN} =", "i} =", "f} =", "tn} ="].iter().any(|x| r.starts_with(x)), "{idioma}: {l}");
            }
        }
        assert!(tabla().len() > 150);
    }

    #[test]
    fn encuentra() {
        fn l(id: &str, t: &str) -> Option<(&'static str, usize, bool)> {
            leer(id, &t.chars().collect::<Vec<_>>(), 0).map(|h| (&*h.dicho.leak(), h.fin, h.cierra))
        }
        assert_eq!(l("de-DE", "z. B. so"), Some(("zum Beispiel", 5, false)));
        assert_eq!(l("de-DE", "z.B. so"), Some(("zum Beispiel", 4, false)));
        assert_eq!(l("de-DE", "D. h. so"), Some(("das heißt", 5, false)));
        assert_eq!(l("de-DE", "D. H. Lawrence"), None);
        assert_eq!(l("fr-FR", "Mme Durand"), Some(("madame", 3, false)));
        assert_eq!(l("fr-FR", "MME DURAND"), Some(("madame", 3, false)));
        assert_eq!(l("fr-FR", "Dr Dupont"), Some(("docteur", 2, false)));
        assert_eq!(l("fr-FR", "Dr J. Dupont"), Some(("docteur", 2, false)));
        assert_eq!(l("fr-FR", "St-Jean"), Some(("Saint", 3, false)));
        assert_eq!(l("fr-FR", "n° 5"), Some(("numéro", 2, false)));
        assert_eq!(l("es-ES", "N.º5"), Some(("número", 3, false)));
        assert_eq!(l("es-ES", "n.os 5 y 6"), Some(("números", 4, false)));
        assert_eq!(l("es-ES", "nos 5"), None);
        assert_eq!(l("es-ES", "etc. Luego"), Some(("etcétera", 4, true)));
        assert_eq!(l("es-ES", "etc. y"), Some(("etcétera", 4, false)));
        assert_eq!(l("es-ES", "C/ Mayor"), Some(("calle", 2, false)));
        assert_eq!(l("es-ES", "c/Mayor"), Some(("calle", 2, false)));
        assert_eq!(l("es-ES", "C/Mayor, 5"), Some(("calle", 2, false)));
        assert_eq!(l("de-DE", "Hauptstr. 5"), Some(("Hauptstraße", 9, false)));
        assert_eq!(l("de-DE", "Hauptstr. Dort"), Some(("Hauptstraße", 9, true)));
        assert_eq!(l("de-DE", "v. Chr. Rom"), Some(("vor Christus", 7, false)));
        assert_eq!(l("de-DE", "v. Chr. Die"), Some(("vor Christus", 7, true)));
        assert_eq!(l("es-ES", "c/c++"), None);
        assert_eq!(l("pt-BR", "c/ leite"), Some(("com", 2, false)));
        assert_eq!(l("it-IT", "cap. IV"), None);
        assert_eq!(l("de-DE", "franz. Küche"), Some(("französische", 6, false)));
        assert_eq!(l("de-DE", "Franz. Dann"), None);
        assert_eq!(l("fr-FR", "vol. 5"), Some(("volume", 4, false)));
        assert_eq!(l("fr-FR", "vol. Il"), None);
        assert_eq!(l("fr-FR", "max. autorisé"), Some(("maximum", 4, false)));
        assert_eq!(l("fr-FR", "max."), None);
        assert_eq!(l("it-IT", "cap. Rossi"), Some(("capitano", 4, false)));
    }
}
