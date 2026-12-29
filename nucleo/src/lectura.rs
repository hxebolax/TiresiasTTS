//! Lectura aprendida: de letras a sonidos.
//!
//! En las lenguas de ortografía irregular no hay reglas escritas a mano que
//! acierten con todo. Aquí, para cada letra, un árbol de decisión dice qué
//! sonidos le tocan según las letras vecinas y lo que ya se ha decidido a su
//! derecha; las palabras se leen de atrás adelante porque las terminaciones
//! mandan en el acento («photograph», «photographic»). Las palabras usuales
//! que los árboles no aciertan están en una lista de excepciones, donde se
//! mira antes.
//!
//! Los datos los prepara `pruebas/referencia/entrenar_lectura.py` a partir de
//! cómo lee la voz de referencia unas cien mil palabras de cada idioma, y van
//! dentro del programa (`nucleo/datos/lectura_*.bin`).
//!
//! Formato (enteros en orden de menor a mayor peso):
//!
//! - `TLEC` y un 2.
//! - Letras: cuántas (u8) y, de cada una, su código (u32) y si es vocal (u8).
//! - Signos: cuántos (u8) y, de cada uno, su nombre (u8 de largo y texto) y
//!   sus fonemas: cuántos (u8) y, de cada uno, número de `Fon` y marcas (1
//!   largo, 2 nasal, 4 lleva el acento de la sílaba, 8 acento secundario).
//! - Trozos (lo que puede sonar una letra): cuántos (u16) y, de cada uno,
//!   cuántos sonidos (u8) y los sonidos. Un *sonido* es un byte: número de
//!   signo · 4 + acento + 1 (acento −1 en las consonantes, si no 0, 1 o 2).
//! - Un árbol por letra: cuántos nodos (u16) y los nodos, de cuatro bytes:
//!   prueba, valor y nodo de la derecha (u16). Prueba menor que 64: a la
//!   derecha si el rasgo es mayor que el valor; de 64 a 127: a la derecha si
//!   es igual; 255: hoja, y el tercer campo es el trozo.
//! - Cuatro listas de palabras: excepciones (dato: sus sonidos), palabras que
//!   cambian dentro de la frase (dato: nivel, 0 átona, 1 baja o 2 normal; cuántos
//!   sonidos tiene ante consonante y ante vocal; y los sonidos ante consonante,
//!   ante vocal y al final), palabras cortas conocidas (dato: vacío, o un 1
//!   si es una sigla que se deletrea) y palabras con dos lecturas (dato: tipo y
//!   sonidos de la otra; véase [`Lectura::otra`]).
//!
//! Lista de palabras: cuántas (u32) y largo del cuerpo (u32); por cada bloque
//! de 16, dónde empieza (u32); y el cuerpo, con las palabras ordenadas: letras
//! que comparte con la anterior del bloque (u8), letras propias (u8 de largo y
//! números de letra) y dato (u8 de largo y bytes).

use crate::fonemas::{tonal, Fon, Seg};
use std::sync::OnceLock;

/// Datos de un idioma, ya situados.
pub struct Lectura {
    letras: Vec<(char, bool)>,
    signos: Vec<(&'static str, Vec<(Fon, u8)>)>,
    trozos: Vec<&'static [u8]>,
    arboles: Vec<&'static [u8]>,
    excepciones: Lista,
    en_frase: Lista,
    cortas: Lista,
    otras: Lista,
}

/// Qué hace una palabra en la frase, según la que lleva delante.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Papel {
    Nombre,
    Verbo,
    Dudoso,
}

/// Palabras ordenadas, cada una con unos bytes de dato.
struct Lista {
    n: usize,
    indice: &'static [u8],
    cuerpo: &'static [u8],
}

/// Lectura en curso de los datos: cada paso comprueba que no se sale.
struct Cursor {
    d: &'static [u8],
    i: usize,
}

impl Cursor {
    fn trozo(&mut self, n: usize) -> Option<&'static [u8]> {
        let t = self.d.get(self.i..self.i.checked_add(n)?)?;
        self.i += n;
        Some(t)
    }
    fn u8(&mut self) -> Option<usize> {
        Some(self.trozo(1)?[0] as usize)
    }
    fn u16(&mut self) -> Option<usize> {
        let t = self.trozo(2)?;
        Some(u16::from_le_bytes([t[0], t[1]]) as usize)
    }
    fn u32(&mut self) -> Option<usize> {
        let t = self.trozo(4)?;
        Some(u32::from_le_bytes([t[0], t[1], t[2], t[3]]) as usize)
    }
}

impl Lista {
    fn nueva(c: &mut Cursor) -> Option<Lista> {
        let n = c.u32()?;
        let largo = c.u32()?;
        Some(Lista { n, indice: c.trozo(n.div_ceil(16).checked_mul(4)?)?, cuerpo: c.trozo(largo)? })
    }

    /// Dato de una palabra (en números de letra).
    fn buscar(&self, w: &[u8]) -> Option<&'static [u8]> {
        let inicio = |b: usize| -> Option<usize> {
            let t = self.indice.get(b * 4..b * 4 + 4)?;
            Some(u32::from_le_bytes([t[0], t[1], t[2], t[3]]) as usize)
        };
        // Primera palabra de cada bloque: no comparte letras con nadie.
        let primera = |b: usize| -> Option<&'static [u8]> {
            let mut c = Cursor { d: self.cuerpo, i: inicio(b)? + 1 };
            let k = c.u8()?;
            c.trozo(k)
        };
        let (mut a, mut z) = (0usize, self.n.div_ceil(16));
        while a < z {
            let m = (a + z) / 2;
            if primera(m)? <= w {
                a = m + 1;
            } else {
                z = m;
            }
        }
        let b = a.checked_sub(1)?;
        let mut c = Cursor { d: self.cuerpo, i: inicio(b)? };
        let mut act: Vec<u8> = Vec::with_capacity(24);
        for _ in 0..16.min(self.n - b * 16) {
            let comun = c.u8()?;
            let k = c.u8()?;
            act.truncate(comun);
            act.extend_from_slice(c.trozo(k)?);
            let k = c.u8()?;
            let s = c.trozo(k)?;
            if act == w {
                return Some(s);
            }
        }
        None
    }
}

/// Rasgos que ve el árbol de una letra (los mismos de `entrenar_lectura.py`).
const N_RASGOS: usize = 18;

impl Lectura {
    pub fn nueva(datos: &'static [u8]) -> Option<Lectura> {
        let mut c = Cursor { d: datos, i: 0 };
        if c.trozo(5)? != b"TLEC\x02" {
            return None;
        }
        let n = c.u8()?;
        let mut letras = vec![('\0', false)];
        for _ in 0..n {
            letras.push((char::from_u32(c.u32()? as u32)?, c.u8()? != 0));
        }
        let n = c.u8()?;
        let mut signos = vec![("", Vec::new())];
        for _ in 0..n {
            let largo = c.u8()?;
            let nombre = std::str::from_utf8(c.trozo(largo)?).ok()?;
            let k = c.u8()?;
            let mut v = Vec::with_capacity(k);
            for _ in 0..k {
                v.push((Fon::de_numero(c.u8()? as u8)?, c.u8()? as u8));
            }
            signos.push((nombre, v));
        }
        let n = c.u16()?;
        let mut trozos = Vec::with_capacity(n);
        for _ in 0..n {
            let k = c.u8()?;
            trozos.push(c.trozo(k)?);
        }
        let mut arboles: Vec<&'static [u8]> = vec![&[]];
        for _ in 1..letras.len() {
            let k = c.u16()?;
            arboles.push(c.trozo(k * 4)?);
        }
        let excepciones = Lista::nueva(&mut c)?;
        let en_frase = Lista::nueva(&mut c)?;
        let cortas = Lista::nueva(&mut c)?;
        let otras = Lista::nueva(&mut c)?;
        Some(Lectura { letras, signos, trozos, arboles, excepciones, en_frase, cortas, otras })
    }

    /// Letras de la palabra como números, o `None` si alguna no es del idioma
    /// ni tiene una letra base que lo sea.
    fn numerar(&self, palabra: &str) -> Option<Vec<u8>> {
        let num = |c: char| self.letras.iter().position(|&(l, _)| l == c && l != '\0').map(|k| k as u8);
        let mut v = Vec::with_capacity(palabra.len());
        for c in palabra.chars().flat_map(|c| c.to_lowercase()) {
            let k = num(c).or_else(|| crate::idiomas::diacritico(c).and_then(|(b, _)| num(b)))?;
            v.push(k);
        }
        if v.is_empty() || v.len() > 60 {
            None
        } else {
            Some(v)
        }
    }

    /// Sonidos de una palabra. `None` si tiene letras de otro alfabeto.
    pub fn leer(&self, palabra: &str) -> Option<Vec<u8>> {
        let w = self.numerar(palabra)?;
        // Una palabra que se debilita en la frase, si no lo hace es que va al final.
        if let Some((_, [_, _, fin])) = self.en_frase.buscar(&w).and_then(Self::formas) {
            return Some(fin.to_vec());
        }
        if let Some(s) = self.excepciones.buscar(&w) {
            return Some(s.to_vec());
        }
        let n = w.len();
        // Grupos de vocales escritas a la izquierda de cada letra.
        let mut grupos = vec![0u8; n];
        let vocal = |k: usize| self.letras[w[k] as usize].1;
        for k in 1..n {
            grupos[k] = grupos[k - 1] + (vocal(k - 1) && (k < 2 || !vocal(k - 2))) as u8;
        }
        // Se escribe al revés: el último sonido, el primero.
        let mut al_reves: Vec<u8> = Vec::with_capacity(n + 4);
        for i in (0..n).rev() {
            let letra = |d: isize| -> u8 {
                let k = i as isize + d;
                if k >= 0 && (k as usize) < n {
                    w[k as usize]
                } else {
                    0
                }
            };
            let mut r = [0u8; N_RASGOS];
            for k in 0..5 {
                r[k] = letra(k as isize - 5);
                r[k + 5] = letra(k as isize + 1);
            }
            let m = al_reves.len();
            r[10] = if m > 0 { al_reves[m - 1] >> 2 } else { 0 };
            r[11] = if m > 1 { al_reves[m - 2] >> 2 } else { 0 };
            let mut nucleos = 0u8;
            for &s in al_reves.iter().rev() {
                if s & 3 > 0 {
                    if nucleos == 0 {
                        r[17] = s & 3;
                    }
                    nucleos += 1;
                    if s & 3 == 2 {
                        r[12] = 1;
                    }
                }
            }
            r[13] = nucleos.min(7);
            r[14] = grupos[i].min(7);
            r[15] = i.min(15) as u8;
            r[16] = (n - 1 - i).min(15) as u8;
            if let Some(t) = self.caer(w[i] as usize, &r) {
                al_reves.extend(t.iter().rev());
            }
        }
        al_reves.reverse();
        Some(al_reves)
    }

    /// Trozo al que lleva el árbol de una letra.
    fn caer(&self, letra: usize, r: &[u8; N_RASGOS]) -> Option<&'static [u8]> {
        let a = self.arboles.get(letra)?;
        let mut i = 0usize;
        // Cada paso avanza en la lista: no puede haber bucles.
        loop {
            let q = a.get(i * 4..i * 4 + 4)?;
            let d = u16::from_le_bytes([q[2], q[3]]) as usize;
            if q[0] == 255 {
                return self.trozos.get(d).copied();
            }
            let x = *r.get((q[0] & 63) as usize)?;
            let derecha = if q[0] < 64 { x > q[1] } else { x == q[1] };
            i = if derecha { d.max(i + 1) } else { i + 1 };
        }
    }

    /// ¿Está la palabra en la lista de excepciones?
    pub fn es_excepcion(&self, palabra: &str) -> bool {
        self.numerar(palabra).and_then(|w| self.excepciones.buscar(&w)).is_some()
    }

    /// Palabra corta (hasta cinco letras) conocida: `Some(true)` si es una
    /// sigla que se deletrea, `Some(false)` si se lee.
    pub fn corta(&self, palabra: &str) -> Option<bool> {
        self.numerar(palabra).and_then(|w| self.cortas.buscar(&w)).map(|d| !d.is_empty())
    }

    /// La segunda lectura de una palabra que se escribe igual y no siempre
    /// suena igual («o jogo» y «eu jogo»), con su tipo: 0, la de costumbre es
    /// la del nombre y esta es la del verbo; 1, al revés; 2, esta es la que
    /// toma cuando no abre la frase.
    pub fn otra(&self, palabra: &str) -> Option<(u8, &'static [u8])> {
        let d = self.numerar(palabra).and_then(|w| self.otras.buscar(&w))?;
        Some((*d.first()?, d.get(1..)?))
    }

    /// Añade la segunda lectura de la palabra si es la que pide su papel.
    /// Devuelve si lo ha hecho.
    pub fn segun_papel(&self, palabra: &str, papel: Papel, out: &mut Vec<Seg>) -> bool {
        match (self.otra(palabra), papel) {
            (Some((0, s)), Papel::Verbo) | (Some((1, s)), Papel::Nombre) => {
                self.segmentos(s, out);
                true
            }
            _ => false,
        }
    }

    /// Cambia la lectura de una palabra ya puesta (`segs[desde..inicio]`).
    /// Devuelve dónde empieza ahora la siguiente.
    pub fn cambiar(&self, sonidos: &[u8], segs: &mut Vec<Seg>, desde: usize, inicio: usize) -> usize {
        if desde >= inicio || inicio > segs.len() {
            return inicio;
        }
        let mut v = Vec::with_capacity(12);
        self.segmentos(sonidos, &mut v);
        let n = v.len();
        if let Some(s) = v.first_mut() {
            s.ini_palabra = segs[desde].ini_palabra;
        }
        v.iter_mut().for_each(|s| s.lexica = segs[inicio - 1].lexica);
        segs.splice(desde..inicio, v);
        desde + n
    }

    /// Nivel y formas (ante consonante, ante vocal y al final) de una palabra
    /// de las que cambian dentro de la frase.
    fn formas(d: &'static [u8]) -> Option<(u8, [&'static [u8]; 3])> {
        let (n, a, b) = (*d.first()?, *d.get(1)? as usize, *d.get(2)? as usize);
        Some((n, [d.get(3..3 + a)?, d.get(3 + a..3 + a + b)?, d.get(3 + a + b..)?]))
    }

    /// ¿Es una palabra que solo cambia para enlazar («petits amis»)?
    pub fn solo_enlaza(&self, palabra: &str) -> bool {
        self.numerar(palabra).and_then(|w| self.en_frase.buscar(&w)).map(|d| d.first() == Some(&2)).unwrap_or(false)
    }

    /// ¿Cambia esta palabra dentro de la frase?
    pub fn cambia(&self, palabra: &str) -> bool {
        self.numerar(palabra).and_then(|w| self.en_frase.buscar(&w)).is_some()
    }

    /// ¿Es una palabra átona dentro de la frase?
    pub fn es_atona(&self, palabra: &str) -> bool {
        self.numerar(palabra).and_then(|w| self.en_frase.buscar(&w)).map(|d| d.first() == Some(&0)).unwrap_or(false)
    }

    /// Una palabra (`segs[desde..inicio]`) acaba de recibir otra detrás: si es
    /// de las que cambian dentro de la frase, toma la forma que le toca.
    /// Devuelve dónde empieza ahora la palabra siguiente.
    pub fn debilitar(&self, palabra: &str, segs: &mut Vec<Seg>, desde: usize, inicio: usize) -> usize {
        let vocal = segs.get(inicio).map(|s| s.fon.es_vocal()).unwrap_or(false);
        self.debilitar_ante(vocal, palabra, segs, desde, inicio)
    }

    /// Como `debilitar`, diciendo si la palabra siguiente cuenta como que
    /// empieza por vocal (en francés, «les héros» no enlaza).
    pub fn debilitar_ante(&self, vocal: bool, palabra: &str, segs: &mut Vec<Seg>, desde: usize, inicio: usize) -> usize {
        let Some(d) = self.numerar(palabra).and_then(|w| self.en_frase.buscar(&w)) else { return inicio };
        let Some((nivel, [cons, voc, _])) = Self::formas(d) else { return inicio };
        if desde >= inicio || inicio > segs.len() {
            return inicio;
        }
        let mut v = Vec::with_capacity(8);
        self.segmentos(if vocal { voc } else { cons }, &mut v);
        let primero = segs[desde].ini_palabra;
        let lexica = segs[inicio - 1].lexica;
        // Una átona de una sola sílaba no lleva acento ninguno.
        let monosilaba = nivel == 0 && v.iter().filter(|s| s.fon.es_nucleo()).count() == 1;
        for s in v.iter_mut() {
            s.contenido = nivel != 0;
            s.lexica = lexica;
            s.tonal = if nivel == 1 { tonal::NUNCA } else { tonal::NORMAL };
            if monosilaba && s.fon.es_nucleo() {
                s.acento = 0;
            }
        }
        if let Some(s) = v.first_mut() {
            s.ini_palabra = primero;
        }
        let n = v.len();
        segs.splice(desde..inicio, v);
        desde + n
    }

    /// Cómo suena dentro de la frase, fuerte o débil, una palabra de las que
    /// cambian. `None` si no lo es.
    pub fn forma(&self, palabra: &str, fuerte: bool, ante_vocal: bool) -> Option<Vec<Seg>> {
        let (nivel, [cons, voc, fin]) = self.numerar(palabra).and_then(|w| self.en_frase.buscar(&w)).and_then(Self::formas)?;
        let en_medio = if ante_vocal { voc } else { cons };
        let mut v = Vec::with_capacity(8);
        self.segmentos(if fuerte && nivel == 0 { fin } else { en_medio }, &mut v);
        if !fuerte {
            v.iter_mut().filter(|s| s.fon.es_nucleo()).for_each(|s| s.acento = 0);
        } else if v.iter().all(|s| s.acento != 1) {
            // «Mir» no lleva acento en medio de la frase, pero sí al final.
            v.clear();
            self.segmentos(fin, &mut v);
        }
        Some(v)
    }

    /// Nombre del signo de un sonido.
    pub fn nombre(&self, sonido: u8) -> &'static str {
        self.signos.get((sonido >> 2) as usize).map(|s| s.0).unwrap_or("")
    }

    /// Sonido de un signo; `acento` es −1 en las consonantes.
    pub fn sonido(&self, nombre: &str, acento: i8) -> Option<u8> {
        let k = self.signos.iter().position(|s| s.0 == nombre && !nombre.is_empty())?;
        Some((k as u8) << 2 | (acento + 1) as u8)
    }

    /// Lee una palabra y añade sus segmentos. `propias` son lecturas nuestras
    /// que mandan sobre lo aprendido: palabra y sonidos con los nombres de los
    /// signos. Devuelve si ha podido.
    pub fn palabra(&self, w: &str, propias: &[(&str, &str)], out: &mut Vec<Seg>) -> bool {
        let sonidos = match propias.iter().find(|(p, _)| *p == w) {
            Some((_, s)) => self.escrito(s),
            None => match self.leer(w) {
                Some(s) => s,
                None => return false,
            },
        };
        self.segmentos(&sonidos, out);
        true
    }

    /// Sonidos escritos con los nombres de los signos: «b H1 ? N0».
    pub fn escrito(&self, texto: &str) -> Vec<u8> {
        texto
            .split(' ')
            .filter_map(|t| {
                self.sonido(t, -1).or_else(|| {
                    let (a, b) = t.split_at(t.len().checked_sub(1)?);
                    self.sonido(a, b.parse::<i8>().ok()?)
                })
            })
            .collect()
    }

    /// Convierte los sonidos en segmentos y los añade a `out`. Una consonante
    /// doble («notte», «unknown») es un solo segmento largo.
    pub fn segmentos(&self, sonidos: &[u8], out: &mut Vec<Seg>) {
        let inicio = out.len();
        for &x in sonidos {
            let Some((_, fonemas)) = self.signos.get((x >> 2) as usize) else { continue };
            let acento = (x & 3).saturating_sub(1);
            for &(fon, m) in fonemas {
                if out.len() > inicio && !fon.es_nucleo() && m & 8 == 0 {
                    if let Some(u) = out.last_mut().filter(|u| u.fon == fon && !u.largo && u.acento == 0) {
                        u.largo = true;
                        continue;
                    }
                }
                let mut s = Seg::nuevo(fon);
                s.largo = m & 1 != 0;
                s.nasal = m & 2 != 0;
                if m & 4 != 0 {
                    s.acento = acento;
                } else if m & 8 != 0 {
                    s.acento = 2;
                }
                out.push(s);
            }
        }
    }
}

/// Dónde empieza la palabra que acaba en `inicio`.
pub fn principio(segs: &[Seg], inicio: usize) -> usize {
    segs[..inicio].iter().rposition(|s| s.ini_palabra).unwrap_or(0)
}

macro_rules! datos {
    ($nombre:ident, $fichero:literal) => {
        pub fn $nombre() -> Option<&'static Lectura> {
            static T: OnceLock<Option<Lectura>> = OnceLock::new();
            T.get_or_init(|| Lectura::nueva(include_bytes!(concat!("../datos/", $fichero)))).as_ref()
        }
    };
}

datos!(en_us, "lectura_en_US.bin");
datos!(en_gb, "lectura_en_GB.bin");
datos!(de, "lectura_de_DE.bin");

/// En Francia «un» y «brun» se dicen hoy con la vocal de «vin» [ɛ̃]; la redondeada
/// [œ̃] queda en Canadá. Los datos distinguen las dos: se juntan al cargarlos, y
/// así vale también para las formas que toman dentro de la frase.
pub fn fr() -> Option<&'static Lectura> {
    static T: OnceLock<Option<Lectura>> = OnceLock::new();
    T.get_or_init(|| {
        let mut l = Lectura::nueva(include_bytes!("../datos/lectura_fr_FR.bin"))?;
        for (f, m) in l.signos.iter_mut().flat_map(|(_, v)| v.iter_mut()) {
            if *f == Fon::Oeo && *m & 2 != 0 {
                *f = Fon::En;
            }
        }
        Some(l)
    })
    .as_ref()
}

datos!(it, "lectura_it_IT.bin");
datos!(pt_br, "lectura_pt_BR.bin");
datos!(fr_ca, "lectura_fr_CA.bin");
datos!(fi, "lectura_fi_FI.bin");

#[cfg(test)]
mod pruebas {
    use super::*;

    fn todas() -> Vec<(&'static str, &'static Lectura)> {
        [("en-US", en_us()), ("en-GB", en_gb()), ("de", de()), ("fr", fr()), ("it", it()), ("pt-BR", pt_br()), ("fr-CA", fr_ca()), ("fi", fi())]
            .into_iter()
            .map(|(n, l)| (n, l.unwrap_or_else(|| panic!("datos de {n}"))))
            .collect()
    }

    #[test]
    fn datos_enteros_y_en_orden() {
        for (idioma, l) in todas() {
            // Todos los nodos llevan más adelante o a un trozo que existe.
            for (k, a) in l.arboles.iter().enumerate().skip(1) {
                let n = a.len() / 4;
                for (i, q) in a.chunks(4).enumerate() {
                    let d = u16::from_le_bytes([q[2], q[3]]) as usize;
                    if q[0] == 255 {
                        assert!(d < l.trozos.len(), "{idioma} árbol {k} nodo {i}");
                    } else {
                        assert!((q[0] & 63) < N_RASGOS as u8 && d > i + 1 && d < n, "{idioma} árbol {k} nodo {i}");
                    }
                }
            }
            for t in &l.trozos {
                assert!(t.iter().all(|&s| ((s >> 2) as usize) < l.signos.len()), "{idioma}");
            }
            // Listas: ordenadas y con todas sus palabras encontrables.
            for lista in [&l.excepciones, &l.en_frase, &l.cortas] {
                let mut c = Cursor { d: lista.cuerpo, i: 0 };
                let (mut act, mut antes): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
                for k in 0..lista.n {
                    if k % 16 == 0 {
                        act.clear();
                    }
                    let comun = c.u8().unwrap();
                    let m = c.u8().unwrap();
                    act.truncate(comun);
                    act.extend_from_slice(c.trozo(m).unwrap());
                    let m = c.u8().unwrap();
                    let s = c.trozo(m).unwrap();
                    assert!(k == 0 || antes < act, "{idioma}: {k} desordenada");
                    assert_eq!(lista.buscar(&act), Some(s), "{idioma}: {k}");
                    antes.clone_from(&act);
                }
                assert_eq!(c.i, lista.cuerpo.len(), "{idioma}");
            }
        }
    }

    #[test]
    fn nada_provoca_fallos() {
        for (_, l) in todas() {
            for w in ["", "a", "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz", "ñandú", "日本", "l'été", "''"] {
                let mut v = Vec::new();
                if let Some(s) = l.leer(w) {
                    l.segmentos(&s, &mut v);
                }
            }
        }
    }
}
