//! La tilde que se omite al escribir con mayúscula: «Angel», «ULTIMO», «Etude».
//!
//! Mucha gente no pone tilde a las mayúsculas, y leer «Angel» como «angél» suena
//! raro. La voz clásica lo corrige en español, y aquí se hace lo mismo en los idiomas
//! con palabras que empiezan por vocal con tilde. `datos/tildes.txt`, que escribe
//! `pruebas/referencia/tildes_mayusculas.py`, trae solo palabras que sin la tilde no
//! son otra: «Este» o «Tomas» se quedan como están. En minúscula solo se tocan las
//! pocas de las listas «-min».

use std::collections::HashMap;
use std::sync::OnceLock;

const TABLA: &str = include_str!("../datos/tildes.txt");

/// La palabra sin sus tildes. La eñe y la ce cedilla son otras letras y se quedan.
fn pelada(w: &str) -> String {
    w.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            _ => c,
        })
        .collect()
}

type Lista = HashMap<String, &'static str>;

fn listas() -> &'static HashMap<&'static str, Lista> {
    static L: OnceLock<HashMap<&'static str, Lista>> = OnceLock::new();
    L.get_or_init(|| {
        TABLA
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .map(|(lengua, palabras)| (lengua, palabras.split(' ').map(|w| (pelada(w), w)).collect()))
            .collect()
    })
}

/// La palabra con la tilde que le falta, o `None` si está bien como está. `min` es la
/// palabra en minúsculas y `mayuscula` dice si empezaba con mayúscula.
pub fn devolver(codigo: &str, min: &str, mayuscula: bool) -> Option<String> {
    let lengua = codigo.get(..2)?;
    // «L'Etat», «d'Etudes»: la elisión no cuenta.
    let corte = min.rfind(['\'', '’']).map_or(0, |k| k + min[k..].chars().next().map_or(1, char::len_utf8));
    let (prefijo, base) = min.split_at(corte);
    let primera = base.chars().next()?;
    let lista = if mayuscula { listas().get(lengua)? } else { listas().get(format!("{lengua}-min").as_str())? };
    let con = *lista.get(&pelada(base))?;
    // Lo que ya lleva alguna tilde tiene que ser la misma palabra: «Elève», no «elevé».
    let encaja = primera.is_ascii() && base.chars().zip(con.chars()).all(|(a, b)| a == b || a.is_ascii());
    // En minúscula, «ecoute» es «écoute» y no «écouté»: la «é» del final tiene que estar.
    let participio = |w: &str| w.trim_end_matches('s').trim_end_matches('e').ends_with('é');
    let encaja = encaja && (mayuscula || !participio(con) || participio(base));
    (encaja && base != con).then(|| format!("{prefijo}{con}"))
}

#[cfg(test)]
mod pruebas {
    use super::devolver;

    #[test]
    fn devuelve_la_tilde_de_las_mayusculas() {
        for (codigo, min, con) in [
            ("es-MX", "angel", "ángel"), ("es-ES", "ultimo", "último"), ("es-ES", "martinez", "martínez"), ("gl-ES", "africa", "áfrica"),
            ("ca-ES", "epoca", "època"), ("pt-BR", "agua", "água"), ("fr-FR", "etude", "étude"), ("fr-CA", "eléments", "éléments"),
            ("fr-FR", "l'etat", "l'état"), ("fr-FR", "d’etudes", "d’études"), ("fr-FR", "elements", "éléments"),
        ] {
            assert_eq!(devolver(codigo, min, true).as_deref(), Some(con), "{codigo} {min}");
        }
    }

    #[test]
    fn no_toca_lo_que_es_otra_palabra() {
        for (codigo, min) in [("es-ES", "este"), ("es-ES", "tomas"), ("es-ES", "duran"), ("es-ES", "el"), ("es-ES", "ángel"), ("es-ES", "ánimo"), ("en-US", "angel"), ("fr-FR", "elle"), ("fr-FR", "est"), ("ca-ES", "es")] {
            assert_eq!(devolver(codigo, min, true), None, "{codigo} {min}");
        }
        // En minúscula, «ultima» puede ser el verbo.
        assert_eq!(devolver("es-ES", "ultima", false), None);
        assert_eq!(devolver("es-ES", "angel", false).as_deref(), Some("ángel"));
        for w in ["ecoute", "ecoutes", "equipe"] {
            assert_eq!(devolver("fr-FR", w, false), None, "{w}");
        }
        assert_eq!(devolver("fr-FR", "ecoutée", false).as_deref(), Some("écoutée"));
        assert_eq!(devolver("fr-FR", "elève", false).as_deref(), Some("élève"));
    }
}
