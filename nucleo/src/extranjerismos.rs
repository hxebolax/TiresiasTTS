//! Palabras inglesas y marcas que cada idioma dice a su manera.
//!
//! «YouTube», «software» u «online» no se leen letra por letra: cada idioma
//! tiene su costumbre («yutub» en español, «jutub» en italiano). La tabla
//! `datos/extranjerismos.tsv` trae una fila por palabra y una columna por
//! idioma. La española está reescrita con la ortografía del español, para que
//! la lean sus reglas; las demás van en el alfabeto fonético con que escribe
//! [`transcripcion`](crate::fonemas::transcripcion). Un hueco quiere decir que
//! la palabra se lee con las reglas del idioma.
//!
//! El catalán, el gallego y el euskera usan la columna española, adaptada a
//! sus sonidos, y el portugués de Portugal la brasileña. El ajuste
//! «extranjerismos» apaga todo esto para quien prefiera oír las letras.

use crate::fonemas::{de_transcripcion, Fon, Seg};
use crate::idiomas::Idioma;
use std::sync::OnceLock;

const TABLA: &str = include_str!("../datos/extranjerismos.tsv");

/// Filas de la tabla, en orden alfabético.
fn filas() -> &'static [(&'static str, &'static str)] {
    static F: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    F.get_or_init(|| {
        let mut v: Vec<_> = TABLA.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).collect();
        v.sort_unstable_by_key(|f| f.0);
        v
    })
}

/// Celda de una palabra en una columna; `None` si no está o está vacía.
fn celda(w: &str, columna: usize) -> Option<&'static str> {
    let f = filas();
    let k = f.binary_search_by_key(&w, |f| f.0).ok()?;
    f[k].1.split('\t').nth(columna).filter(|c| !c.is_empty())
}

/// Columna que le toca a cada idioma.
fn columna(codigo: &str) -> Option<usize> {
    match codigo.split('-').next()? {
        "es" | "ca" | "gl" | "eu" => Some(0),
        "de" => Some(1),
        "fr" => Some(2),
        "it" => Some(3),
        "pt" => Some(4),
        _ => None,
    }
}

/// Palabras del idioma que se escriben como otra inglesa: en catalán «home» es
/// hombre; «acer», acero, y «files», filas; en francés, «touches» son teclas.
const PROPIAS: &[(&str, &[&str])] = &[
    (
        "ca",
        &["acer", "capses", "closes", "enters", "files", "fires", "home", "homes", "macos", "mode", "pastes", "pixar", "primes", "rave", "raves", "robert"],
    ),
    ("gl", &["home", "homes"]),
    ("fr", &["sexes", "touches"]),
];

/// Celda de la palabra en su idioma o, si es un plural en «-s», la de su singular.
fn buscar(codigo: &str, w: &str) -> Option<(&'static str, bool)> {
    let col = columna(codigo)?;
    // «Ups» es una interjección en todas partes.
    if w == "ups" || PROPIAS.iter().any(|p| codigo.starts_with(p.0) && p.1.contains(&w)) {
        return None;
    }
    celda(w, col).map(|c| (c, false)).or_else(|| {
        let s = w.strip_suffix('s').filter(|s| s.len() > 2 && !s.ends_with(['s', 'x', 'z', 'h']))?;
        // «Browsers», «releases»; «switches», «crashes».
        let con_e = || s.strip_suffix('e').filter(|s| s.len() > 2 && s.ends_with(['s', 'x', 'z', 'h']));
        celda(s, col).or_else(|| celda(con_e()?, col)).map(|c| (c, true))
    })
}

/// ¿Está la palabra en la tabla? Aunque el idioma no tenga lectura propia,
/// «YouTube» y «Wi-Fi» son una sola palabra.
pub fn conoce(idioma: &dyn Idioma, w: &str) -> bool {
    columna(idioma.codigo()).is_some() && (filas().binary_search_by_key(&w, |f| f.0).is_ok() || tiene(idioma, w))
}

/// ¿Tiene el idioma una lectura propia de esta palabra?
pub fn tiene(idioma: &dyn Idioma, w: &str) -> bool {
    buscar(idioma.codigo(), w).is_some()
}

/// ¿Es la inglesa y no una propia que se escribe igual? «Internet Explorer»,
/// pero en francés «explorer le contenu».
pub fn cabe(idioma: &dyn Idioma, w: &str, previa: &str) -> bool {
    w != "explorer" || !idioma.codigo().starts_with("fr") || matches!(previa, "internet" | "windows" | "file" | "microsoft")
}

/// Añade a `out` los sonidos de la palabra si el idioma la dice a su manera.
pub fn leer(idioma: &dyn Idioma, w: &str, out: &mut Vec<Seg>) -> bool {
    let codigo = idioma.codigo();
    let Some(col) = columna(codigo) else { return false };
    let Some((t, plural)) = buscar(codigo, w) else { return codigo == "de-DE" && compuesta(idioma, w, out) };
    let desde = out.len();
    if col == 0 {
        let castellano = crate::idiomas::buscar("es-ES").filter(|_| !codigo.starts_with("es"));
        let lector: &dyn Idioma = castellano.map(|c| c as &dyn Idioma).unwrap_or(idioma);
        for p in t.split(' ') {
            let aqui = out.len();
            lector.fonemas(p, out);
            if let Some(s) = out.get_mut(aqui).filter(|_| aqui > desde) {
                s.ini_palabra = true;
            }
        }
    } else {
        for s in de_transcripcion(t).unwrap_or_default() {
            // Solo el alemán y el italiano tienen «ts» y «dz» como un único sonido.
            let partes = match s.fon {
                Fon::Ts if !matches!(&codigo[..2], "de" | "it") => [Fon::T, Fon::S],
                Fon::Dz if !matches!(&codigo[..2], "de" | "it") => [Fon::D, Fon::Z],
                _ => {
                    out.push(s);
                    continue;
                }
            };
            out.extend(partes.map(|fon| Seg { fon, ..s }));
        }
    }
    if plural && !codigo.starts_with("fr") {
        // «Releases», «crashes»: entre dos silbantes hace falta una vocal.
        if out.last().is_some_and(|s| matches!(s.fon, Fon::S | Fon::Z | Fon::Sh | Fon::Zh | Fon::Ch | Fon::Jh | Fon::Th)) {
            out.push(Seg::nuevo(match &codigo[..2] {
                "de" => Fon::Schwa,
                "ca" => Fon::Ah,
                "pt" => Fon::I,
                _ => Fon::E,
            }));
        }
        out.push(Seg::nuevo(Fon::S));
    }
    match codigo {
        "ca-ES" | "eu-ES" => al_catalan_o_euskera(codigo, w, &mut out[desde..]),
        "pt-PT" => al_portugues(w, out, desde),
        "pt-BR" => {
            for s in out[desde..].iter_mut() {
                match s.fon {
                    Fon::Iu => s.fon = Fon::I,
                    Fon::Lv => s.fon = Fon::W,
                    _ => {}
                }
            }
        }
        _ => {}
    }
    out.len() > desde
}

/// Inglesas que el alemán lee bien sueltas, pero no dentro de un compuesto.
const EN_COMPUESTOS: &[&str] = &[
    "browser", "chat", "download", "feedback", "game", "layout", "live", "mail", "offline", "online", "router", "scanner", "server", "spam",
    "update", "zoom",
];

/// Raíces alemanas: «Operation», «Accessoire», «insertieren», «Tabletten».
const NO_COMPONEN: &[&str] = &["access", "admin", "excel", "insert", "install", "opera", "steven"];

/// En alemán se escribe junto: «Downloadordner», «Browserfenster».
fn compuesta(idioma: &dyn Idioma, w: &str, out: &mut Vec<Seg>) -> bool {
    if w.len() < 9 || ["tablette", "mailänd", "videothek"].iter().any(|p| w.starts_with(p)) {
        return false;
    }
    for (corte, _) in w.char_indices().rev().filter(|&(k, _)| k >= 4 && w.len() - k >= 4) {
        let (a, b) = w.split_at(corte);
        let propia = celda(a, 1).is_some() && !NO_COMPONEN.contains(&a);
        if propia && a.len() > 4 || EN_COMPUESTOS.contains(&a) {
            let desde = out.len();
            if !propia || !leer(idioma, a, out) {
                idioma.fonemas(a, out);
            }
            let medio = out.len();
            if !leer(idioma, b, out) {
                // «Touchdowns»: el plural de una inglesa que ya se lee bien.
                match b.strip_suffix('s').filter(|s| filas().binary_search_by_key(s, |f| f.0).is_ok()) {
                    Some(s) => {
                        idioma.fonemas(s, out);
                        out.push(Seg::nuevo(Fon::S));
                    }
                    None => idioma.fonemas(b, out),
                }
            }
            for s in out[medio..].iter_mut().filter(|s| s.acento == 1) {
                s.acento = 2;
            }
            return medio > desde && out.len() > medio;
        }
    }
    false
}

/// El catalán y el euskera no tienen la «z» castellana, y la «y» de «YouTube»
/// es una semivocal. En catalán, la «j» y la «g» inglesas suenan como en «jeans».
fn al_catalan_o_euskera(codigo: &str, w: &str, segs: &mut [Seg]) {
    let catalan = codigo == "ca-ES";
    let semivocal = !catalan || w.contains('y') || w.starts_with('u');
    for s in segs {
        match s.fon {
            Fon::Th => s.fon = Fon::S,
            Fon::X if catalan => s.fon = Fon::H,
            Fon::Jj => {
                s.fon = if semivocal { Fon::J } else { Fon::Jh };
                s.largo = false;
            }
            _ => {}
        }
    }
}

/// De la lectura brasileña a la de Portugal: sin las «i» de apoyo («feisbuk»,
/// «stop»), sin «ch» por «t», con «s» de «sh» ante consonante y sin hache.
fn al_portugues(w: &str, out: &mut Vec<Seg>, desde: usize) {
    // «Touch» y «page» sí llevan ese sonido; «hit» y «feed», no.
    let (ch, ge) = (w.ends_with("ch") || w.contains("chs") || w.contains("chp") || w.contains("chm"), w.contains("ge"));
    // La aspirada brasileña es una «r» («router») salvo si se escribe «h» («github»).
    let hache = w.char_indices().any(|(k, c)| c == 'h' && !w[..k].ends_with(['c', 'g', 'p', 's', 't', 'w'])) || w == "github";
    let mut k = desde;
    while k < out.len() {
        let sigue = out.get(k + 1).map(|s| s.fon);
        match out[k].fon {
            Fon::Iu => {
                out.remove(k);
                continue;
            }
            Fon::Ch if sigue == Some(Fon::Iu) && !ch || sigue == Some(Fon::I) && !w.contains("ch") => out[k].fon = Fon::T,
            Fon::Jh if sigue == Some(Fon::Iu) && !ge || sigue == Some(Fon::I) && w.contains('d') => out[k].fon = Fon::D,
            Fon::H if !(w.starts_with('h') && k == desde) && !hache => out[k].fon = Fon::Ru,
            Fon::H => {
                out.remove(k);
                continue;
            }
            _ => {}
        }
        k += 1;
    }
    // «Beta», «Alexa», «about»: la «a» sin acento es oscura.
    for k in desde..out.len() {
        if out[k].fon == Fon::A && out[k].acento == 0 && !matches!(out.get(k + 1).map(|s| s.fon), Some(Fon::J | Fon::W)) {
            out[k].fon = Fon::Ah;
        }
    }
    for k in desde..out.len() {
        if out[k].fon == Fon::S && out.get(k + 1).map(|s| !s.fon.es_vocal() && s.fon != Fon::W).unwrap_or(true) {
            out[k].fon = Fon::Sh;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::fonemas::transcripcion;
    use crate::idiomas;

    fn lee(codigo: &str, w: &str) -> String {
        let mut v = Vec::new();
        assert!(leer(idiomas::buscar(codigo).unwrap(), w, &mut v), "{codigo}: {w}");
        transcripcion(&v)
    }

    #[test]
    fn la_tabla_esta_bien_escrita() {
        let f = filas();
        assert!(f.len() > 600);
        for p in f.windows(2) {
            assert!(p[0].0 < p[1].0, "repetida: {}", p[1].0);
        }
        for (w, c) in f {
            let c: Vec<&str> = c.split('\t').collect();
            assert_eq!(c.len(), 5, "{w}");
            for t in c[1..].iter().filter(|t| !t.is_empty()) {
                let v = de_transcripcion(t).unwrap_or_else(|| panic!("no se lee {w}: {t}"));
                assert_eq!(&transcripcion(&v), t, "{w}");
                assert_eq!(v.iter().filter(|s| s.acento == 1).count(), 1, "{w}: {t}");
            }
        }
    }

    #[test]
    fn cada_idioma_a_su_manera() {
        for (codigo, w, s) in [
            ("es-ES", "facebook", "fˈejzβuk"),
            ("es-ES", "files", "fˈajls"),
            ("de-DE", "youtube", "jˈutjup"),
            ("fr-FR", "laptops", "laptˈɔp"),
            ("it-IT", "smartphones", "zmaɾtfˈons"),
            ("pt-BR", "facebook", "fejsbˈuki"),
            ("pt-PT", "facebook", "fejʃbˈuk"),
            ("pt-PT", "script", "ʃkɾˈipt"),
            ("pt-PT", "wikipedia", "wˌikipˈɛdiʌ"),
            ("de-DE", "downloadordner", "dˈaˌwnlowtˌɔʁdnʌ"),
            ("ca-ES", "jeans", "dʒˈins"),
            ("ca-ES", "youtube", "jutˈuβ"),
        ] {
            assert_eq!(lee(codigo, w), s, "{codigo}: {w}");
        }
        let mut v = Vec::new();
        assert!(!leer(idiomas::buscar("es-ES").unwrap(), "casa", &mut v));
        assert!(!leer(idiomas::buscar("en-US").unwrap(), "youtube", &mut v));
        assert!(v.is_empty());
    }
}
