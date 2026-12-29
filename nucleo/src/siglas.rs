//! Siglas: cuáles se dicen letra a letra y cuáles se leen como una palabra.
//!
//! La forma de la palabra casi siempre lo dice («USB» no se puede leer,
//! «NASA» sí), pero hay siglas que no siguen esa regla: «IA» y «UE» se dicen
//! letra a letra aunque se puedan leer, y «JAWS» o «GIF» se leen en inglés
//! aunque acaben en consonantes. Aquí están esas excepciones. Las palabras
//! corrientes con forma de sigla («TREN», «DANS») están en `datos/cortas.tsv`,
//! que genera `pruebas/referencia/palabras_cortas.py`.

use std::collections::HashSet;
use std::sync::OnceLock;

/// ¿Es una palabra corriente de este idioma aunque tenga forma de sigla?
fn es_palabra(idioma: &str, min: &str) -> bool {
    static CORTAS: OnceLock<HashSet<(&str, &str)>> = OnceLock::new();
    let t = CORTAS.get_or_init(|| {
        let lineas = include_str!("../datos/cortas.tsv").lines().filter_map(|l| l.split_once('\t'));
        lineas.flat_map(|(l, w)| w.split(' ').map(move |w| (l, w))).collect()
    });
    t.contains(&(idioma, min))
}

/// Idiomas («*», todos), si se deletrean y las siglas, en minúsculas.
const EXCEPCIONES: &[(&str, bool, &str)] = &[
    ("*", true, "ai ia ue ui id uia sso ip"),
    ("*", false, "jaws"),
    ("es", true, "eu faq os"),
    ("es", false, "psoe elf"),
    ("ca", true, "eu faq"),
    ("gl", true, "eu faq"),
    ("eu", true, "faq"),
    ("en", true, "eu os faq"),
    (
        "en",
        false,
        "pac gif sim rom wan dos json yaml cad cam swat crud aria iso puk jpeg gui ascii nato raid sapi nas mime imap soap \
         dom ajax ansi elf eprom cat pet asio alsa pin bin zip led ram lan nasa bios midi",
    ),
    ("fr", true, "eu os api pib vih adn qi"),
    ("fr", false, "elf sim gif rom"),
    ("de", true, "eu os it ki ip api iso"),
    // «ID» se dice en alemán a la inglesa, como una palabra (véase `de::PROPIAS`).
    ("de", false, "elf id"),
    ("it", true, "eu os"),
    ("pt", true, "os"),
    ("fi", true, "eu os it ok tv ry ky ay oy ray yit"),
    ("fi", false, "aids etyj vip sim ruim esim puk com hid hims sip wap gif zip sap ueb flac wav"),
];

/// Siglas que también son palabras corrientes («os digo», «j'ai», «contact us»).
const TAMBIEN_PALABRAS: &[(&str, &str)] =
    &[("es", "os"), ("fr", "ai eu os"), ("it", "ai"), ("pt", "ia ai ui"), ("gl", "ia ai eu os"), ("ca", "os eu"), ("en", "us am"), ("de", "it")];

/// Siglas que se dicen con todas sus palabras.
const EXTENSAS: &[(&str, &str, &str)] = &[
    ("es", "eeuu", "estados unidos"),
    ("es", "eua", "estados unidos"),
    ("gl", "eeuu", "estados unidos"),
    ("ca", "eeuu", "estats units"),
    ("ca", "eua", "estats units"),
    ("eu", "aeb", "ameriketako estatu batuak"),
];

pub fn expande(idioma: &str, sigla: &str) -> Option<&'static str> {
    let l = idioma.split('-').next()?;
    EXTENSAS.iter().find(|e| e.0 == l && e.1 == sigla).map(|e| e.2)
}

/// Una sigla con lo que lleva pegado: «l'UE», «los PDFs», «NVDA's».
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Partes<'a> {
    pub prefijo: &'a [char],
    pub sigla: &'a [char],
    /// Suena una ese detrás de la última letra.
    pub plural: bool,
}

/// Separa una sigla de lo que lleva pegado; `None` si no es una sigla.
pub fn partes<'a>(idioma: &str, tok: &'a [char]) -> Option<Partes<'a>> {
    let l = idioma.split('-').next().unwrap_or("");
    let (mut a, mut b) = (0, tok.len());
    if matches!(l, "fr" | "it" | "ca" | "pt") {
        a = tok.iter().position(|&x| x == '\'').map_or(0, |k| k + 1);
    }
    let mut plural = false;
    if tok.last() == Some(&'s') {
        b -= 1;
        plural = !matches!(l, "fr" | "it" | "eu" | "fi");
        if l == "en" && b > 0 && tok[b - 1] == '\'' {
            b -= 1;
        }
    }
    let sigla = tok.get(a..b)?;
    // «J'AI», «N'AI», «S'IL»: ahí no hay ninguna sigla.
    let verbo = l == "fr" && sigla.len() == 2 && a > 0 && !matches!(tok[0].to_ascii_lowercase(), 'l' | 'd');
    (sigla.len() >= 2 && a <= 6 && !verbo && sigla.iter().all(|x| x.is_uppercase())).then_some(Partes { prefijo: &tok[..a], sigla, plural })
}

/// ¿Se deletrea esta sigla, escrita en minúsculas? `None`: que lo diga su forma.
/// `rotulo` es que las palabras de al lado también van en mayúsculas: ahí «OS» o
/// «AI» son palabras corrientes.
pub fn decide(idioma: &str, sigla: &str, rotulo: bool) -> Option<bool> {
    let suyo = |l: &str| idioma.split('-').next() == Some(l);
    if rotulo && TAMBIEN_PALABRAS.iter().any(|e| suyo(e.0) && e.1.split(' ').any(|s| s == sigla)) {
        return Some(false);
    }
    // Lo propio de un idioma manda sobre lo de todos.
    let r = |propias: bool| {
        EXCEPCIONES.iter().filter(|e| if propias { suyo(e.0) } else { e.0 == "*" }).find(|e| e.2.split_whitespace().any(|s| s == sigla)).map(|e| e.1)
    };
    let corriente = || es_palabra(idioma.split('-').next().unwrap_or(""), sigla).then_some(false);
    r(true).or_else(|| r(false)).or_else(corriente)
}

/// ¿Parece esta palabra, toda en mayúsculas, parte de un rótulo y no otra sigla?
pub fn de_rotulo(idioma: &str, min: &str, atona: bool) -> bool {
    atona || es_palabra(idioma.split('-').next().unwrap_or(""), min)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn excepciones() {
        assert_eq!(decide("es-ES", "ia", false), Some(true));
        assert_eq!(decide("es-ES", "os", true), Some(false));
        assert_eq!(decide("en-GB", "jaws", false), Some(false));
        assert_eq!(decide("pt-BR", "eu", false), None);
        assert_eq!(decide("it-IT", "usb", false), None);
        assert_eq!(decide("fr-FR", "dans", false), Some(false));
        assert_eq!(decide("es-ES", "tren", false), Some(false));
    }

    #[test]
    fn lo_que_lleva_pegado() {
        let c = |t: &str| t.chars().collect::<Vec<char>>();
        let ver = |l: &str, t: &str| partes(l, &c(t)).map(|p| (p.prefijo.iter().collect::<String>(), p.sigla.iter().collect::<String>(), p.plural));
        assert_eq!(ver("fr-FR", "l'UE"), Some(("l'".into(), "UE".into(), false)));
        assert_eq!(ver("es-ES", "PDFs"), Some(("".into(), "PDF".into(), true)));
        assert_eq!(ver("en-US", "NVDA's"), Some(("".into(), "NVDA".into(), true)));
        assert_eq!(ver("fr-FR", "J'AI"), None);
        assert_eq!(ver("es-ES", "Los"), None);
        assert_eq!(ver("en-US", "As"), None);
        assert_eq!(ver("en-US", "it's"), None);
    }
}
