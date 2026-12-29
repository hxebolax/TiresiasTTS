//! Texto con órdenes para el motor y a qué corresponde cada marca.

use std::fmt::Write;

/// Lo que señala una marca del guion cuando la voz llega a ella.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Marca {
    /// Empieza a sonar el trozo del texto original que va de `inicio` a `fin`, en
    /// unidades UTF-16, que es como cuentan Windows y macOS.
    Palabra { inicio: usize, fin: usize },
    /// Empieza una frase.
    Frase { inicio: usize, fin: usize },
    /// Una marca puesta por el programa que pide la voz.
    Nombre(String),
}

/// Velocidad, tono y volumen respecto a los configurados: 1 es igual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prosodia {
    pub velocidad: f32,
    pub tono: f32,
    pub volumen: f32,
}

impl Default for Prosodia {
    fn default() -> Self {
        Prosodia { velocidad: 1.0, tono: 1.0, volumen: 1.0 }
    }
}

/// Un texto en construcción. Los caracteres de control del texto de fuera se
/// cambian por espacios: solo las funciones de aquí pueden dar órdenes al motor.
#[derive(Default, Debug)]
pub struct Guion {
    pub texto: String,
    pub marcas: Vec<Marca>,
    puesta: Prosodia,
    idioma: String,
    deletrea: bool,
}

const ESC: char = '\u{1b}';

fn limpio(c: char) -> char {
    match c {
        '\n' | '\r' => '\n',
        c if c.is_control() => ' ',
        c => c,
    }
}

impl Guion {
    fn orden(&mut self, clave: char, valor: &str) {
        let _ = write!(self.texto, "{ESC}{{{clave}={valor}}}");
    }

    /// Cambia la prosodia, si es distinta de la que había.
    pub fn prosodia(&mut self, p: Prosodia) {
        let cien = |x: f32| (x * 100.0).round() as i32;
        for (clave, nuevo, viejo) in [('v', p.velocidad, self.puesta.velocidad), ('t', p.tono, self.puesta.tono), ('g', p.volumen, self.puesta.volumen)] {
            if cien(nuevo) != cien(viejo) {
                self.orden(clave, &cien(nuevo).to_string());
            }
        }
        self.puesta = p;
    }

    /// Cambia de idioma. Vacío, o uno que el motor no tiene, es el de la voz.
    pub fn idioma(&mut self, codigo: &str) {
        let codigo = if tiresias::idiomas::buscar(codigo).is_some() { codigo } else { "" };
        if codigo != self.idioma {
            self.orden('l', codigo);
            self.idioma = codigo.to_string();
        }
    }

    pub fn deletrear(&mut self, si: bool) {
        if si != self.deletrea {
            self.orden('c', if si { "1" } else { "0" });
            self.deletrea = si;
        }
    }

    pub fn pausa(&mut self, ms: u32) {
        // El motor admite hasta diez segundos por orden; más de diez minutos es un error.
        let mut resto = ms.min(600_000);
        while resto > 0 {
            let n = resto.min(10_000);
            self.orden('p', &n.to_string());
            resto -= n;
        }
    }

    pub fn marca(&mut self, m: Marca) {
        self.orden('i', &self.marcas.len().to_string());
        self.marcas.push(m);
    }

    /// Añade texto de fuera, sin marcas.
    pub fn texto(&mut self, t: &str) {
        self.texto.extend(t.chars().map(limpio));
    }

    /// Añade texto con una marca en cada palabra donde se puede poner sin que el
    /// motor lea otra cosa. `desde` es dónde empieza `t` en el original, en
    /// unidades UTF-16.
    pub fn texto_con_palabras(&mut self, t: &str, desde: usize) {
        let mut anterior: Option<&str> = None;
        let (mut sitio, mut ultima) = (desde, None);
        let mut i = 0;
        while i < t.len() {
            let c = t[i..].chars().next().unwrap_or(' ');
            if c.is_whitespace() || c.is_control() {
                self.texto.push(limpio(c));
                (i, sitio) = (i + c.len_utf8(), sitio + c.len_utf16());
                continue;
            }
            let fin = t[i..].find(|c: char| c.is_whitespace() || c.is_control()).map_or(t.len(), |k| i + k);
            let w = &t[i..fin];
            let hasta = sitio + w.encode_utf16().count();
            if marcable(anterior, w) {
                ultima = Some(self.marcas.len());
                self.marca(Marca::Palabra { inicio: sitio, fin: hasta });
            } else if let Some(Marca::Palabra { fin, .. }) = ultima.and_then(|k: usize| self.marcas.get_mut(k)) {
                // Sin marca propia: la anterior llega hasta aquí.
                *fin = hasta;
            }
            self.texto.push_str(w);
            anterior = Some(w);
            (i, sitio) = (fin, hasta);
        }
    }
}

/// ¿Se puede poner una marca entre estas dos palabras sin estorbar al motor? Tras
/// un número («5 km») o una abreviatura con punto («p. ej.»), el motor mira la
/// palabra siguiente, y una marca en medio cambiaría la lectura.
fn marcable(anterior: Option<&str>, palabra: &str) -> bool {
    let mut c = palabra.chars();
    let empieza = match c.next() {
        Some(x) if x.is_alphabetic() => true,
        Some('¿' | '¡' | '(' | '«' | '"' | '“') => c.next().is_some_and(char::is_alphabetic),
        _ => false,
    };
    let Some(a) = anterior else { return empieza };
    empieza
        && !a.chars().any(|x| x.is_numeric())
        && match a.chars().last() {
            Some('.') => a.chars().filter(|x| x.is_alphabetic()).count() >= 4,
            Some(x) => x.is_alphabetic() || ",;:!?)»\"”".contains(x),
            None => true,
        }
}

/// Dónde empieza cada frase de un texto, en bytes. Sirve para saltar de frase en
/// frase y para seguir desde una de ellas al cambiar la velocidad.
pub fn frases(t: &str) -> Vec<usize> {
    let mut v = Vec::new();
    let mut nueva = true;
    let mut cierre = false;
    for (i, c) in t.char_indices() {
        if c == '\n' {
            nueva = true;
        } else if c.is_whitespace() {
            nueva |= cierre;
        } else if nueva && !c.is_control() {
            v.push(i);
            nueva = false;
        }
        cierre = matches!(c, '.' | '!' | '?' | '…') || cierre && matches!(c, ')' | '»' | '"' | '”' | '’');
    }
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use tiresias::motor::{Evento, Motor};

    #[test]
    fn el_texto_de_fuera_no_da_ordenes() {
        let mut g = Guion::default();
        g.texto("a\u{1b}{v=600}b\u{7}c");
        assert_eq!(g.texto, "a {v=600}b c");
    }

    #[test]
    fn solo_se_escribe_lo_que_cambia() {
        let mut g = Guion::default();
        g.prosodia(Prosodia::default());
        g.idioma("");
        g.idioma("xx-YY");
        g.deletrear(false);
        assert_eq!(g.texto, "");
        g.prosodia(Prosodia { velocidad: 2.0, ..Prosodia::default() });
        g.prosodia(Prosodia { velocidad: 2.0, ..Prosodia::default() });
        g.pausa(12_000);
        assert_eq!(g.texto, "\u{1b}{v=200}\u{1b}{p=10000}\u{1b}{p=2000}");
    }

    #[test]
    fn las_palabras_se_situan_en_utf16() {
        let mut g = Guion::default();
        g.texto_con_palabras("Sí😀, pesa 5 km, niño", 3);
        // El emoji ocupa dos unidades. «5 km» se queda con «pesa».
        let tramos = [(3, 8), (9, 19), (20, 24)];
        assert_eq!(g.marcas, tramos.map(|(inicio, fin)| Marca::Palabra { inicio, fin }));
    }

    #[test]
    fn las_marcas_no_cambian_lo_que_se_oye() {
        let textos = [
            ("es-ES", "Son las 10:30 y pesa 5 km con 15,50 euros. El Dr. García vive en la Avda. del Puerto, 25, 3.º B."),
            ("es-ES", "¿Qué es eso? Tengo 1 234 567 cosas, el 12 de marzo de 2024 y un 50 % de IVA; está ahí el agua."),
            ("en-US", "What is it? I read the book on March 3rd, 2024. She will read 10 GB for you."),
            ("fr-FR", "Les amis sont arrivés, mais nous avons eu un petit enfant. Vont-ils venir ?"),
            ("de-DE", "Das ist am 3. Oktober nicht gut. Er geht mit mir."),
            ("ca-ES", "Els amics han arribat amb un home."),
            ("pt-BR", "Eu jogo o jogo com os amigos."),
        ];
        for (idioma, t) in textos {
            let mut m = Motor::nuevo();
            m.config.fijar_idioma(idioma);
            let sin = m.a_muestras(t);
            let mut g = Guion::default();
            g.texto_con_palabras(t, 0);
            let (mut con, mut vistas) = (Vec::new(), Vec::new());
            m.hablar(&g.texto, |e| {
                match e {
                    Evento::Audio(a) => con.extend_from_slice(a),
                    Evento::Marca(n) => vistas.push(n),
                }
                true
            });
            assert!(sin == con, "{idioma}: las marcas cambian «{t}»");
            assert_eq!(vistas, (0..g.marcas.len() as i32).collect::<Vec<_>>(), "{idioma}");
        }
    }

    #[test]
    fn frases_de_un_texto() {
        let t = "Hola. ¿Qué tal? «Bien.» Pesa 5.3 kg\ny ya";
        assert_eq!(frases(t).iter().map(|&i| t[i..].chars().take(4).collect::<String>()).collect::<Vec<_>>(), ["Hola", "¿Qué", "«Bie", "Pesa", "y ya"]);
        assert!(frases(" \n ").is_empty());
    }
}
