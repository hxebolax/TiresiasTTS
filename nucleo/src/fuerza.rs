//! Palabras pequeñas: cuándo van fuertes y cuándo débiles.
//!
//! «What» es débil en «I know what you want» y fuerte en «What do you want?»;
//! «is», en «Where is it?», se lleva el acento de la pregunta. Lo mismo pasa
//! con «è» («non è vero»), «da» («ich bin da») o «qui» («avec qui»). Lo que
//! decide son las palabras de alrededor, el sitio en la cláusula y el signo que
//! la cierra, así que solo se sabe al terminarla.
//!
//! Cada palabra que cambia tiene un árbol pequeño que hace preguntas del tipo
//! «¿es la siguiente *there*?»; en alemán hay uno común a todas.
//! Los ajusta `pruebas/referencia/entrenar_fuerza.py`, donde está también el
//! formato del fichero.

use crate::acustica::Tonema;
use std::sync::OnceLock;

/// Número de una palabra que no está en la tabla.
const NADA: u16 = 0;
/// Lo que hay fuera de la cláusula.
const BORDE: u16 = 1;
const SIN_CLASE: u16 = 255;
/// Letras con que empieza una palabra de vocal inicial.
const VOCALES: &str = "aeiouàáâãäåæèéêëìíîïòóôõöøùúûüœ";
const N_RASGOS: usize = 30;

/// Datos de un idioma, ya situados.
pub struct Fuerza {
    /// Palabras por orden y nodo donde empieza su árbol.
    palabras: Vec<(&'static str, Option<u16>)>,
    nodos: &'static [u8],
}

/// Una palabra de la cláusula, como la ve el árbol.
#[derive(Clone, Copy, Debug)]
pub struct Vista {
    numero: u16,
    clase: u8,
    /// Cómo empieza: 0 consonante, 1 vocal y 2 hache.
    inicio: u8,
    /// Va unida con guion a la anterior: «prends-la».
    guion: bool,
    /// Se decide aquí si va fuerte.
    pub cambia: bool,
    /// Va fuerte. En las que cambian, falso hasta que se decide.
    pub fuerte: bool,
}

/// Lo que se sabe de la cláusula entera.
#[derive(Clone, Copy, Debug)]
pub struct Entorno {
    pub tonema: Tonema,
    /// La anterior acababa en coma.
    pub sigue: bool,
}

impl Fuerza {
    fn nueva(d: &'static [u8]) -> Option<Fuerza> {
        let u16_en = |i: usize| Some(u16::from_le_bytes([*d.get(i)?, *d.get(i + 1)?]));
        if d.get(..5)? != b"TFUE\x01" {
            return None;
        }
        let n = u16_en(5)? as usize;
        let mut i = 7;
        let mut palabras = Vec::with_capacity(n);
        for _ in 0..n {
            let largo = *d.get(i)? as usize;
            let texto = std::str::from_utf8(d.get(i + 1..i + 1 + largo)?).ok()?;
            let raiz = u16_en(i + 1 + largo)?;
            palabras.push((texto, (raiz != u16::MAX).then_some(raiz)));
            i += 3 + largo;
        }
        let n = u16_en(i)? as usize;
        Some(Fuerza { palabras, nodos: d.get(i + 2..i + 2 + n * 5)? })
    }

    /// Prepara una palabra: su número en la tabla, su clase para la melodía y
    /// si la hemos leído con acento.
    pub fn vista(&self, palabra: &str, clase: u8, acentuada: bool, guion: bool) -> Vista {
        let puesto = self.palabras.binary_search_by(|p| p.0.as_bytes().cmp(palabra.as_bytes())).ok();
        let cambia = puesto.is_some_and(|k| self.palabras[k].1.is_some());
        let inicio = match palabra.chars().next().and_then(|c| c.to_lowercase().next()) {
            Some('h') => 2,
            Some(c) if VOCALES.contains(c) => 1,
            _ => 0,
        };
        Vista { numero: puesto.map_or(NADA, |k| k as u16 + 2), clase, inicio, guion, cambia, fuerte: acentuada && !cambia }
    }

    /// Cómo va la palabra `k`: 0 débil, 1 fuerte y 2 fuerte con la vocal entera
    /// (el «him» de «it's for him» frente al de «call him»). `None` si no es de
    /// las que cambian. Las de antes tienen que estar ya decididas.
    pub fn decidir(&self, c: &[Vista], k: usize, e: Entorno) -> Option<u8> {
        let raiz = self.palabras.get((c.get(k)?.numero as usize).checked_sub(2)?)?.1?;
        let n = c.len();
        // Dicha sola, cualquiera lleva la vocal entera: «them», «was».
        if n == 1 {
            return Some(2);
        }
        let fija = |i: &usize| c[*i].fuerte && !c[*i].cambia;
        let (detras, delante) = ((k + 1..n).find(fija), (0..k).rev().find(fija));
        let debiles = c[..k].iter().rev().take_while(|v| !v.fuerte).count();
        let cuantas = |v: &[Vista], tope: usize| v.iter().filter(|v| v.fuerte && !v.cambia).count().min(tope) as u16;
        let numero = |i: Option<usize>| i.and_then(|i| c.get(i)).map_or(BORDE, |v| v.numero);
        let clase = |i: Option<usize>| i.and_then(|i| c.get(i)).map_or(SIN_CLASE, |v| v.clase as u16);
        let grupo = |i: Option<usize>| i.and_then(|i| c.get(i)).map_or(8, |v| v.clase as u16 % 8);
        let (a, a2, s, s2) = (k.checked_sub(1), k.checked_sub(2), Some(k + 1), Some(k + 2));
        let signo = match e.tonema {
            Tonema::Punto | Tonema::Continua => 0,
            Tonema::Coma => 1,
            Tonema::Interrogacion | Tonema::InterrogacionParcial => 2,
            Tonema::Exclamacion => 3,
            Tonema::DosPuntos => 4,
            // Con su propio número, como al aprender: en alemán la primera
            // palabra lleva acento ante unos puntos suspensivos («Ich weiß
            // nicht...») y no ante un punto ni ante una coma.
            Tonema::Suspensivos => 5,
        };
        // Si el árbol pregunta si la última es ella misma, es para saber si está al
        // final. En «los niños y los», eso no vale para el primer «los».
        let ultima = if k + 1 < n && c[n - 1].numero == c[k].numero { NADA } else { numero(Some(n - 1)) };
        // Los mismos rasgos y en el mismo orden que en `entrenar_fuerza.py`.
        let r: [u16; N_RASGOS] = [
            numero(a),
            clase(a),
            grupo(a),
            numero(s),
            clase(s),
            grupo(s),
            numero(a2),
            grupo(a2),
            numero(s2),
            grupo(s2),
            k.min(5) as u16,
            (n - 1 - k).min(5) as u16,
            n.min(7) as u16,
            signo,
            e.sigue as u16,
            a.map_or(2, |a| c[a].fuerte as u16),
            numero(Some(0)),
            ultima,
            numero(Some(k)),
            clase(Some(k)),
            grupo(Some(k)),
            cuantas(&c[k + 1..], 3),
            cuantas(&c[..k], 3),
            detras.map_or(0, |i| (i - k).min(6) as u16),
            clase(detras),
            debiles.min(6) as u16,
            clase(delante),
            c[k + 1..].iter().filter(|v| v.cambia).count().min(5) as u16,
            c.get(k + 1).map_or(3, |v| v.inicio as u16),
            c[k].guion as u16 + 2 * c.get(k + 1).is_some_and(|v| v.guion) as u16,
        ];
        let mut i = raiz as usize;
        // Cada paso avanza en la lista: no puede haber bucles.
        loop {
            let q = self.nodos.get(i * 5..i * 5 + 5)?;
            let (valor, derecha) = (u16::from_le_bytes([q[1], q[2]]), u16::from_le_bytes([q[3], q[4]]) as usize);
            if q[0] == 255 {
                return Some(valor.min(2) as u8);
            }
            i = if *r.get(q[0] as usize)? == valor { derecha.max(i + 1) } else { i + 1 };
        }
    }
}

macro_rules! datos {
    ($nombre:ident, $fichero:literal) => {
        pub fn $nombre() -> Option<&'static Fuerza> {
            static T: OnceLock<Option<Fuerza>> = OnceLock::new();
            T.get_or_init(|| Fuerza::nueva(include_bytes!(concat!("../datos/", $fichero)))).as_ref()
        }
    };
}

datos!(en_us, "fuerza_en_US.bin");
datos!(en_gb, "fuerza_en_GB.bin");
datos!(de, "fuerza_de_DE.bin");
datos!(fr, "fuerza_fr_FR.bin");
datos!(fr_ca, "fuerza_fr_CA.bin");
datos!(it, "fuerza_it_IT.bin");
datos!(pt_br, "fuerza_pt_BR.bin");
datos!(es, "fuerza_es_ES.bin");
datos!(es_mx, "fuerza_es_MX.bin");
datos!(fi, "fuerza_fi_FI.bin");

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn datos_enteros_y_en_orden() {
        let todas = [en_us(), en_gb(), de(), fr(), fr_ca(), it(), pt_br(), es(), es_mx(), fi()];
        for (idioma, f) in ["en-US", "en-GB", "de", "fr", "fr-CA", "it", "pt-BR", "es-ES", "es-MX", "fi"].into_iter().zip(todas) {
            let f = f.unwrap_or_else(|| panic!("datos de {idioma}"));
            assert!(f.palabras.windows(2).all(|p| p[0].0.as_bytes() < p[1].0.as_bytes()), "{idioma}: desordenadas");
            let n = f.nodos.len() / 5;
            for (i, q) in f.nodos.chunks(5).enumerate() {
                let d = u16::from_le_bytes([q[3], q[4]]) as usize;
                assert!(q[0] == 255 || (q[0] as usize) < N_RASGOS && d > i + 1 && d < n, "{idioma}: nodo {i}");
            }
            assert!(f.palabras.iter().all(|p| p.1.is_none_or(|r| (r as usize) < n)), "{idioma}: raíces");
            // Con cualquier cláusula, todas las que cambian acaban en una hoja.
            let c: Vec<Vista> = f.palabras.iter().map(|p| f.vista(p.0, 3, false, false)).collect();
            for (k, p) in f.palabras.iter().enumerate() {
                let e = Entorno { tonema: Tonema::Punto, sigue: false };
                assert_eq!(f.decidir(&c, k, e).is_some(), p.1.is_some(), "{idioma}: {}", p.0);
            }
        }
    }
}
