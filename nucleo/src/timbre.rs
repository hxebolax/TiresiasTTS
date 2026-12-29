//! Timbre de la «e» y la «o» tónicas donde la escritura no lo dice.
//!
//! En catalán, gallego y portugués «porta» lleva la o abierta y «boca», cerrada,
//! y nada en la palabra escrita lo indica. Lo decide un árbol que mira las letras
//! de alrededor, ajustado con palabras de un diccionario libre
//! (`pruebas/referencia/entrenar_timbre.py`), y una lista con las que el árbol
//! no acierta. El árbol tiene en cuenta lo que dicen las reglas del idioma.
//!
//! Formato del fichero: «TIMB», versión, cuántos rasgos y dos ceros; un entero
//! de 32 bits con el sitio de la lista; los nodos del árbol (cuatro bytes: rasgo,
//! valor y salto o clase, como en `plantillas`) y la lista, en texto y por orden:
//! una palabra por línea con su clase detrás.

pub const N_RASGOS: usize = 15;
/// Clases: vocal cerrada, abierta y neutra (la tónica [ə] de Mallorca).
pub const CERRADA: u8 = 0;
pub const ABIERTA: u8 = 1;
pub const NEUTRA: u8 = 2;

/// Número de una letra: 0 si no hay, 1–26 de la a la z y luego las demás.
fn letra(c: Option<&char>) -> u8 {
    match c {
        None => 0,
        Some(c @ 'a'..='z') => *c as u8 - b'a' + 1,
        Some('ç') => 27,
        Some('ñ') => 28,
        Some('·') => 29,
        Some('ï') => 30,
        Some('ü') => 31,
        Some('é') => 33,
        Some('ó') => 34,
        Some(_) => 32,
    }
}

/// Rasgos de la vocal `w[pos]`, en minúsculas, de una palabra de `nsil` sílabas.
/// `regla` es si las reglas del idioma la dan por abierta.
pub fn rasgos(w: &[char], pos: usize, nsil: usize, regla: bool) -> [u8; N_RASGOS] {
    let mut r = [0; N_RASGOS];
    r[0] = letra(w.get(pos));
    for k in 0..6 {
        r[1 + k] = letra(w.get(pos + 1 + k));
    }
    for k in 0..4 {
        r[7 + k] = letra(pos.checked_sub(1 + k).and_then(|i| w.get(i)));
    }
    r[11] = nsil.min(9) as u8;
    r[12] = (w.len() - pos - 1).min(15) as u8;
    r[13] = pos.min(15) as u8;
    r[14] = regla as u8;
    r
}

pub struct Timbre(&'static [u8]);

impl Timbre {
    /// Solo guarda los datos: si están rotos, `clase` no devuelve nada.
    pub const fn nuevo(b: &'static [u8]) -> Self {
        Timbre(b)
    }

    /// Clase de la vocal tónica de `w` si la palabra está en la lista.
    pub fn de_lista(&self, w: &[char]) -> Option<u8> {
        let b = self.0;
        let lista = u32::from_le_bytes(b.get(8..12)?.try_into().ok()?) as usize;
        buscar(std::str::from_utf8(b.get(lista..)?).ok()?, &w.iter().collect::<String>())
    }

    /// Clase de la vocal tónica `w[pos]`.
    pub fn clase(&self, w: &[char], pos: usize, nsil: usize, regla: bool) -> Option<u8> {
        let b = self.0;
        if b.get(..5)? != b"TIMB\x01" || b[5] as usize != N_RASGOS || pos >= w.len() {
            return None;
        }
        let lista = u32::from_le_bytes(b.get(8..12)?.try_into().ok()?) as usize;
        if let Some(c) = self.de_lista(w) {
            return Some(c);
        }
        let r = rasgos(w, pos, nsil, regla);
        let nodos = b.get(12..lista)?;
        let mut n = 0;
        // Un árbol sano siempre avanza; el tope evita dar vueltas con datos rotos.
        for _ in 0..64 {
            let x = nodos.get(4 * n..4 * n + 4)?;
            let salto = u16::from_le_bytes([x[2], x[3]]) as usize;
            if x[0] == 255 {
                return Some(salto.min(2) as u8);
            }
            let v = *r.get((x[0] & 63) as usize)?;
            let si = if x[0] < 64 { v > x[1] } else { v == x[1] };
            n = if si { salto } else { n + 1 };
        }
        None
    }
}

/// Busca una palabra en la lista ordenada; su clase es la última letra de la línea.
fn buscar(lista: &str, palabra: &str) -> Option<u8> {
    let b = lista.as_bytes();
    let (mut a, mut z) = (0, b.len());
    while a < z {
        let medio = (a + z) / 2;
        let ini = b[..medio].iter().rposition(|&x| x == b'\n').map_or(0, |k| k + 1);
        let fin = b[medio..].iter().position(|&x| x == b'\n').map_or(b.len(), |k| medio + k);
        let linea = b.get(ini..fin)?;
        let (clase, w) = linea.split_last()?;
        match w.cmp(palabra.as_bytes()) {
            std::cmp::Ordering::Equal => return Some(clase - b'0'),
            std::cmp::Ordering::Less => a = fin + 1,
            std::cmp::Ordering::Greater => z = ini,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lista_ordenada() {
        let l = "boca0\nporta1\nvespre1\n";
        for (w, c) in [("boca", Some(0)), ("porta", Some(1)), ("vespre", Some(1)), ("arbre", None), ("zona", None), ("port", None)] {
            assert_eq!(buscar(l, w), c, "{w}");
        }
        assert_eq!(buscar("", "a"), None);
    }

    #[test]
    fn datos_rotos() {
        let w: Vec<char> = "porta".chars().collect();
        assert_eq!(Timbre::nuevo(b"").clase(&w, 1, 2, true), None);
        assert_eq!(Timbre::nuevo(b"TIMB\x01\x0f\0\0\x0c\0\0\0").clase(&w, 1, 2, true), None);
    }
}
