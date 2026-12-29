//! Plantillas acústicas: cómo se mueve cada parámetro del sintetizador
//! durante un sonido, según los sonidos que tiene alrededor.
//!
//! Una «g» no se pronuncia igual en «lago» que en «la gata», ni una «n» igual
//! ante «t» que entre vocales. Las reglas generales de `acustica` describen
//! cada clase de sonido; las plantillas afinan esas reglas con valores propios
//! de cada contexto: a dónde llegan los formantes tras la transición, a media
//! altura y al final, cuándo se corta o arranca la voz, cuánto dura la
//! explosión y con qué ruido.
//!
//! Los valores van en cinco grupos (formantes y nasalidad, anchos de banda,
//! voz, ruido, y voz quebrada) y cada fonema tiene para cada grupo un árbol de
//! decisión pequeño que mira el contexto y elige los valores. Otro árbol da lo
//! que dura el sonido. Los de cada idioma (`nucleo/datos/plantillas_*.bin`) los
//! genera `pruebas/referencia/entrenar_plantillas.py` ajustando medidas de la
//! voz de referencia; no se editan a mano. Un fonema sin árbol, un idioma sin
//! plantillas y el canto siguen las reglas generales.
//!
//! # Formato de los ficheros
//!
//! Enteros en orden «little endian». Cabecera de 8 bytes: `TPLA`, versión (3),
//! número de fonemas, número de rasgos de contexto y número de grupos. Por cada
//! grupo, tres enteros de 32 bits: dónde empieza su índice, dónde sus valores y
//! cuántos valores tiene cada fila. El índice es un entero de 32 bits por
//! fonema: dónde empieza su árbol (0 = no tiene). Los nodos ocupan 4 bytes y
//! los valores 2.

use crate::acustica::{Clausula, Tonema};
use crate::fonemas::{tonal, Clase, Fon};

/// Número de rasgos de contexto.
pub const N_CTX: usize = 58;
/// Rasgo con lo que dura el sonido a velocidad normal (ms entre 2). Se rellena
/// cuando ya se sabe: los demás árboles pueden mirarlo.
pub const R_DUR: usize = 47;
/// Número de valores de una plantilla.
pub const N_VAL: usize = val::DI + 3 * val::N_OQ;
/// Sin sonido vecino (principio, fin o silencio).
pub const FRONTERA: u8 = 250;

/// Posición de cada valor dentro de una plantilla. Tiempos en ms a velocidad
/// normal, frecuencias en Hz y niveles en dB.
///
/// Las curvas de la voz y del ruido van en trozos rectos de tres valores:
/// comienzo (`NADA` si no se usa), nivel al empezar y nivel al acabar.
pub mod val {
    // --- Formantes y nasalidad ---
    /// Transición de los formantes desde el sonido anterior.
    pub const TR: usize = 0;
    /// F1 a F4 al acabar la transición y al final del sonido.
    pub const FA: usize = 1;
    pub const FB: usize = 5;
    pub const F5: usize = 9;
    /// Hasta dos puntos intermedios: ms antes del final (0 = no se usa) y F1 a
    /// F4 en él. Las vocales nasales se quedan quietas y cambian al acabar.
    pub const T1: usize = 10;
    pub const F1M: usize = 11;
    pub const T2: usize = 15;
    pub const F2M: usize = 16;
    /// Cero nasal tras la transición, en los dos puntos y al final.
    pub const FNZ: usize = 20;
    // --- Anchos de banda B1 a B5 ---
    pub const B: usize = 24;
    // --- Voz ---
    /// Voz, en hasta cinco trozos: así caben los golpes de la erre, el corte
    /// del cierre y el arranque tras una sorda.
    pub const AV: usize = 29;
    pub const N_AV: usize = 5;
    /// Aspiración.
    pub const AH: usize = AV + 3 * N_AV;
    pub const N_AH: usize = 4;
    /// Voz durante la explosión (los tiempos cuentan desde que empieza).
    pub const AVX: usize = AH + 3 * N_AH;
    pub const N_AVX: usize = 3;
    /// Inclinación espectral.
    pub const TL: usize = AVX + 3 * N_AVX;
    pub const N_TL: usize = 3;
    // --- Ruido ---
    /// Roce hasta la explosión, y ganancias de las ramas 1 a 5 y del paso
    /// directo.
    pub const AF: usize = TL + 3 * N_TL;
    pub const N_AF: usize = 4;
    pub const GS: usize = AF + 3 * N_AF;
    /// Explosión: duración (0 = no hay), roce (los tiempos cuentan desde que
    /// empieza) y ganancias.
    pub const EX: usize = GS + 6;
    pub const AFX: usize = EX + 1;
    pub const N_AFX: usize = 4;
    pub const GX: usize = AFX + 3 * N_AFX;
    // --- Voz quebrada ---
    /// Apertura de la glotis (% del periodo) y diplofonía: el arranque brusco
    /// de una vocal que empieza palabra en alemán o en inglés.
    pub const OQ: usize = GX + 6;
    pub const DI: usize = OQ + 3 * N_OQ;
    pub const N_OQ: usize = 4;
}

/// Comienzo de un trozo que no se usa.
pub const NADA: i16 = 999;

pub type Plantilla = [i16; N_VAL];

/// Función que elige la plantilla de un fonema en un contexto.
pub type Elegir = fn(&Juego, Fon, &[u8; N_CTX]) -> Option<Plantilla>;

/// Parte de la plantilla (desde, hasta) que forma cada grupo. Cada grupo se
/// elige con su árbol: lo que decide a dónde van los formantes no es lo mismo
/// que lo que decide cuándo se corta la voz.
pub const GRUPOS: [(usize, usize); 5] = [(val::TR, val::B), (val::B, val::AV), (val::AV, val::AF), (val::AF, val::OQ), (val::OQ, N_VAL)];

/// Grupo de las duraciones: un solo valor, ms a velocidad normal por 10.
const DURACION: usize = GRUPOS.len();

/// Marca de las hojas (véase `Juego::fila`).
const HOJA: u8 = 255;

/// Plantillas de un idioma.
///
/// Cada nodo de un árbol es (prueba, valor, nodo de la derecha):
///
/// - Prueba menor que 64: va a la izquierda (el nodo siguiente) si el rasgo es
///   menor o igual que el valor.
/// - Prueba de 64 a 127: va a la derecha si el rasgo «prueba − 64» es
///   exactamente el valor.
/// - `HOJA`: el tercer campo es el número de la fila de valores del grupo.
#[derive(Debug)]
pub struct Juego {
    datos: &'static [u8],
}

impl Juego {
    pub const fn nuevo(datos: &'static [u8]) -> Juego {
        Juego { datos }
    }

    fn u32(&self, donde: usize) -> Option<usize> {
        let b = self.datos.get(donde..donde + 4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }

    /// Fila de valores a la que lleva el árbol de un fonema en un contexto.
    fn fila(&self, grupo: usize, fon: Fon, r: &[u8; N_CTX]) -> Option<usize> {
        let arbol = self.u32(self.u32(8 + 12 * grupo)? + 4 * fon as usize)?;
        if arbol == 0 {
            return None;
        }
        let mut i = 0usize;
        // Cada paso avanza en la lista: no puede haber bucles.
        loop {
            let b = self.datos.get(arbol + 4 * i..arbol + 4 * i + 4)?;
            let (prueba, valor, derecha) = (b[0], b[1], u16::from_le_bytes([b[2], b[3]]) as usize);
            if prueba == HOJA {
                return Some(derecha);
            }
            let rasgo = *r.get((prueba & 63) as usize)?;
            let a_la_derecha = if prueba < 64 { rasgo > valor } else { rasgo == valor };
            i = if a_la_derecha { derecha.max(i + 1) } else { i + 1 };
        }
    }

    /// Copia en `out` los valores de un grupo.
    fn copiar(&self, grupo: usize, fon: Fon, r: &[u8; N_CTX], out: &mut [i16]) -> Option<()> {
        let ancho = self.u32(8 + 12 * grupo + 8)?;
        let de = self.u32(8 + 12 * grupo + 4)? + 2 * ancho * self.fila(grupo, fon, r)?;
        let b = self.datos.get(de..de + 2 * ancho)?;
        if ancho != out.len() {
            return None;
        }
        for (x, y) in out.iter_mut().zip(b.chunks_exact(2)) {
            *x = i16::from_le_bytes([y[0], y[1]]);
        }
        Some(())
    }

    /// Plantilla de un fonema en un contexto, o `None` si no tiene árboles.
    pub fn elegir(&self, fon: Fon, r: &[u8; N_CTX]) -> Option<Plantilla> {
        let mut r = *r;
        r[R_DUR] = (self.duracion(fon, &r)? / 2.0).clamp(0.0, 249.0) as u8;
        let r = &r;
        let mut h = [0i16; N_VAL];
        for (g, &(a, b)) in GRUPOS.iter().enumerate() {
            self.copiar(g, fon, r, &mut h[a..b])?;
        }
        Some(h)
    }

    /// Duración en ms a velocidad normal, o `None` si no tiene árbol.
    pub fn duracion(&self, fon: Fon, r: &[u8; N_CTX]) -> Option<f32> {
        if (*self.datos.get(7)? as usize) <= DURACION {
            return None;
        }
        let mut v = [0i16];
        self.copiar(DURACION, fon, r, &mut v)?;
        Some(v[0] as f32 / 10.0)
    }
}

/// Tipos de sonido, para el contexto de sus vecinos.
pub mod tipo {
    pub const VOCAL: u8 = 0;
    pub const DESLIZADA: u8 = 1;
    pub const LIQUIDA: u8 = 2;
    pub const NASAL: u8 = 3;
    pub const FRIC_SORDA: u8 = 4;
    pub const FRIC_SONORA: u8 = 5;
    pub const APROXIMANTE: u8 = 6;
    pub const OCL_SORDA: u8 = 7;
    pub const OCL_SONORA: u8 = 8;
    pub const AFR_SORDA: u8 = 9;
    pub const AFR_SONORA: u8 = 10;
    pub const PERCUSIVA: u8 = 11;
    pub const VIBRANTE: u8 = 12;
    /// Principio o fin de la cláusula, o silencio.
    pub const FRONTERA: u8 = 13;
}

/// Tipo del segmento `j`; sin él, o en un silencio, frontera.
fn tipo_de(cl: &Clausula, j: Option<usize>) -> u8 {
    let Some(j) = j else { return tipo::FRONTERA };
    let d = cl.dato(cl.segs[j].fon);
    match d.clase {
        Clase::Vocal => tipo::VOCAL,
        Clase::Deslizada => tipo::DESLIZADA,
        Clase::Liquida => tipo::LIQUIDA,
        Clase::Nasal => tipo::NASAL,
        Clase::Fricativa => {
            if d.sonora {
                tipo::FRIC_SONORA
            } else {
                tipo::FRIC_SORDA
            }
        }
        Clase::Aproximante => tipo::APROXIMANTE,
        Clase::Oclusiva => {
            if d.sonora {
                tipo::OCL_SONORA
            } else {
                tipo::OCL_SORDA
            }
        }
        Clase::Africada => {
            if d.sonora {
                tipo::AFR_SONORA
            } else {
                tipo::AFR_SORDA
            }
        }
        Clase::Percusiva => tipo::PERCUSIVA,
        Clase::Vibrante => tipo::VIBRANTE,
        Clase::Silencio => tipo::FRONTERA,
    }
}

/// Zona de la boca en que se forma una consonante; 0 en las vocales.
fn lugar(f: Fon) -> u8 {
    match f {
        Fon::P | Fon::B | Fon::Bv | Fon::F | Fon::V | Fon::M => 1,
        Fon::T | Fon::D | Fon::Dh | Fon::Th => 2,
        Fon::S | Fon::Z | Fon::Ts | Fon::Dz | Fon::N | Fon::Nn | Fon::L | Fon::Lv | Fon::R | Fon::Rr | Fon::Ra => 3,
        Fon::Sh | Fon::Zh | Fon::Ch | Fon::Jh | Fon::Ny | Fon::Ly | Fon::Jj | Fon::Ch2 | Fon::J | Fon::Hw => 4,
        Fon::K | Fon::G | Fon::Gh | Fon::X | Fon::Ng | Fon::W => 5,
        Fon::Ru | Fon::H | Fon::Glo | Fon::Tg => 6,
        _ => 0,
    }
}

/// Contexto de cada segmento de la cláusula.
pub fn contextos(cl: &Clausula) -> Vec<[u8; N_CTX]> {
    let n = cl.segs.len();
    let callado = |j: usize| cl.dato(cl.segs[j].fon).clase == Clase::Silencio;
    let tipos: Vec<u8> = (0..n).map(|j| tipo_de(cl, Some(j))).collect();
    // Vocal más próxima en una dirección, sin cruzar silencios.
    let vocal = |i: usize, adelante: bool| -> Option<(usize, u8)> {
        let mut j = i;
        for paso in 0..5u8 {
            j = if adelante { j + 1 } else { j.checked_sub(1)? };
            if j >= n || callado(j) {
                return None;
            }
            if cl.segs[j].fon.es_vocal() {
                return Some((j, paso));
            }
        }
        None
    };
    let formantes = |v: Option<(usize, u8)>| -> (u8, u8, u8, u8) {
        match v {
            Some((j, d)) => {
                let s = &cl.segs[j];
                let dato = cl.dato(s.fon);
                let f = if s.acento >= 1 { dato.f } else { dato.fa };
                ((f[1] / 10.0).min(249.0) as u8, (f[0] / 5.0).min(249.0) as u8, d, s.acento)
            }
            None => (0, 0, 5, 0),
        }
    };
    let vecino = |i: Option<usize>| i.filter(|&j| j < n && !callado(j));

    // Palabras: (principio, fin, vocal tónica, si lleva acento en la melodía).
    let mut palabras: Vec<(usize, usize, Option<usize>, bool)> = Vec::new();
    let mut de_palabra = vec![usize::MAX; n];
    let mut abierta = false;
    for j in 0..n {
        let s = &cl.segs[j];
        if callado(j) {
            abierta = false;
            continue;
        }
        if s.ini_palabra || !abierta {
            palabras.push((j, j, None, false));
            abierta = true;
        }
        let p = palabras.last_mut().unwrap();
        p.1 = j + 1;
        if s.acento == 1 && s.fon.es_nucleo() {
            p.2 = p.2.or(Some(j));
            p.3 = s.contenido && s.tonal != tonal::ATONA;
        }
        de_palabra[j] = palabras.len() - 1;
    }
    // Con melodía aprendida se sabe mejor qué palabras destacan.
    let tonos = cl.rasgos.tonos.map(|t| t.acentos(cl)).unwrap_or_default();
    for (p, q) in palabras.iter_mut().zip(&tonos) {
        p.3 = q.destaca == 2;
    }
    let nuclear = palabras.iter().rposition(|p| p.3);
    let nucleo = |j: usize| !callado(j) && cl.segs[j].fon.es_nucleo();
    let total_nucleos = (0..n).filter(|&j| nucleo(j)).count();
    let mut van = 0usize;
    let tope = |x: usize, m: usize| x.min(m) as u8;

    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let s = &cl.segs[i];
        let ant = vecino(i.checked_sub(1));
        let sig = vecino(Some(i + 1));
        let ant2 = ant.and_then(|j| vecino(j.checked_sub(1)));
        let sig2 = sig.and_then(|j| vecino(Some(j + 1)));
        let fon = |j: Option<usize>| j.map(|j| cl.segs[j].fon as u8).unwrap_or(FRONTERA);
        let cla = |j: Option<usize>| j.map(|j| tipos[j]).unwrap_or(tipo::FRONTERA);
        let (f2a, f1a, da, _) = formantes(vocal(i, false));
        let (f2s, f1s, ds, acs) = formantes(vocal(i, true));
        let mut r = [0u8; N_CTX];
        r[0] = fon(ant);
        r[1] = fon(sig);
        r[2] = fon(ant2);
        r[3] = fon(sig2);
        r[4] = cla(ant);
        r[5] = cla(sig);
        r[6] = cla(ant2);
        r[7] = cla(sig2);
        r[8] = s.acento;
        // 2 si además abre una cláusula tras la pausa breve de una coma.
        r[9] = s.ini_palabra as u8 + (cl.matiz.tras_breve && s.ini_palabra && (0..i).all(callado)) as u8;
        r[10] = sig.map(|j| cl.segs[j].ini_palabra as u8).unwrap_or(2);
        r[11] = ant.map(|j| cl.segs[j].acento).unwrap_or(0);
        r[12] = sig.map(|j| cl.segs[j].acento).unwrap_or(0);
        r[13] = f2a;
        r[14] = f2s;
        r[15] = f1a;
        r[16] = f1s;
        r[17] = ds;
        r[18] = da;
        r[19] = sig.is_none() as u8;
        // 0 = palabra débil, 1 = plena, 2 = destaca en la melodía.
        r[20] = s.contenido as u8 + palabras.get(de_palabra[i]).map(|p| p.3 as u8).unwrap_or(0);
        r[21] = s.largo as u8;
        r[22] = s.nasal as u8;
        r[23] = ant.map(|j| cl.segs[j].nasal as u8).unwrap_or(0);
        r[24] = sig.map(|j| cl.segs[j].nasal as u8).unwrap_or(0);
        r[25] = acs;
        r[26] = ant.map(|j| lugar(cl.segs[j].fon)).unwrap_or(7);
        r[27] = sig.map(|j| lugar(cl.segs[j].fon)).unwrap_or(7);
        // Sitio en la palabra y en la frase: deciden sobre todo lo que dura.
        let es_nucleo = nucleo(i);
        if let Some(&(ini, fin, tonica, _)) = palabras.get(de_palabra[i]) {
            let k = de_palabra[i];
            let antes = (ini..i).filter(|&j| nucleo(j)).count();
            let despues = (i + 1..fin).filter(|&j| nucleo(j)).count();
            let atona = |p: &(usize, usize, Option<usize>, bool)| if p.2.is_some() { 0 } else { 1 };
            let sorda_o_cons = |j: usize| j < n && !callado(j) && !cl.segs[j].fon.es_nucleo() && cl.dato(cl.segs[j].fon).clase != Clase::Deslizada;
            r[28] = (es_nucleo && sorda_o_cons(i + 1) && (i + 2 >= n || callado(i + 2) || sorda_o_cons(i + 2))) as u8;
            r[29] = tope(antes + es_nucleo as usize + despues, 6);
            r[30] = tope(antes, 5);
            r[31] = tope(despues, 5);
            r[32] = tonica.map(|t| 1 + (i >= t) as u8 + (i > t) as u8).unwrap_or(0);
            r[39] = nuclear.map(|q| (k >= q) as u8 + (k > q) as u8).unwrap_or(3);
            r[40] = tope(palabras.len() - 1 - k, 5);
            r[41] = tope(k, 5);
            r[42] = palabras.get(k + 1).map(atona).unwrap_or(2);
            r[43] = k.checked_sub(1).map(|q| atona(&palabras[q])).unwrap_or(2);
            r[44] = tope(i - ini, 9);
            r[45] = tope(fin - 1 - i, 9);
            // Cuánto destacan la palabra y las de al lado, con qué tono y qué son: la
            // que cierra un grupo («el perro negro | ladra») se alarga.
            for (x, j) in [Some(k), Some(k + 1), k.checked_sub(1)].into_iter().enumerate() {
                if let Some(q) = j.and_then(|j| tonos.get(j)) {
                    r[48 + 3 * x] = 1 + q.destaca;
                    r[49 + 3 * x] = 1 + q.tipo;
                    r[50 + 3 * x] = 1 + q.clase % crate::tonos::GRUPOS;
                }
            }
        }
        r[33] = (0..i).rev().find(|&j| nucleo(j)).map(|j| 1 + cl.segs[j].acento).unwrap_or(0);
        r[34] = s.tonal;
        // La voz de referencia mide los puntos suspensivos como una coma.
        r[35] = match cl.tonema {
            // «Merci, monsieur.»: en francés, lo que precede a una coletilla.
            _ if cl.matiz.como_punto => Tonema::Punto as u8,
            Tonema::Suspensivos => Tonema::Coma as u8,
            t => t as u8,
        };
        r[36] = (van + es_nucleo as usize == total_nucleos) as u8;
        r[37] = tope(total_nucleos - van - es_nucleo as usize, 8);
        r[38] = tope(van, 8);
        r[46] = tope(palabras.len(), 5);
        // «Abre la ventana, por favor.»: la coletilla se dice más deprisa, y
        // lo que la precede no dura como ante una coma cualquiera.
        r[57] = crate::tonos::coletilla(cl);
        // r[R_DUR] se rellena en `Juego::elegir`.
        van += es_nucleo as usize;
        out.push(r);
    }
    out
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Todos los árboles de un fichero acaban en filas que existen.
    fn revisar(j: &Juego) {
        assert_eq!(&j.datos[..5], b"TPLA\x03");
        let (fonemas, rasgos, grupos) = (j.datos[5] as usize, j.datos[6] as usize, j.datos[7] as usize);
        assert_eq!(fonemas, Fon::CUANTOS, "ha cambiado la lista de fonemas: hay que entrenar de nuevo");
        // Una tabla aprendida con menos rasgos sigue valiendo: no mira los nuevos.
        assert!((57..=N_CTX).contains(&rasgos), "han cambiado los rasgos de contexto: hay que entrenar de nuevo");
        for g in 0..grupos {
            let (indice, valores, ancho) = (j.u32(8 + 12 * g).unwrap(), j.u32(12 + 12 * g).unwrap(), j.u32(16 + 12 * g).unwrap());
            for f in 0..fonemas {
                let arbol = j.u32(indice + 4 * f).unwrap();
                if arbol == 0 {
                    continue;
                }
                let mut pendientes = vec![0usize];
                while let Some(i) = pendientes.pop() {
                    let b = &j.datos[arbol + 4 * i..arbol + 4 * i + 4];
                    let d = u16::from_le_bytes([b[2], b[3]]) as usize;
                    if b[0] == HOJA {
                        assert!(valores + 2 * ancho * (d + 1) <= j.datos.len());
                    } else {
                        assert!(((b[0] & 63) as usize) < N_CTX && d > i + 1);
                        pendientes.push(i + 1);
                        pendientes.push(d);
                    }
                }
            }
        }
    }

    #[test]
    fn ficheros_enteros() {
        for l in crate::idiomas::lista() {
            if let Some(j) = l.rasgos().plantillas {
                revisar(j);
            }
        }
    }

    #[test]
    fn datos_rotos_no_provocan_fallos() {
        let r = [0u8; N_CTX];
        for d in [&b""[..], &b"TPLA\x03"[..], &[255u8; 200][..]] {
            let j = Juego { datos: Box::leak(d.to_vec().into_boxed_slice()) };
            assert!(j.elegir(Fon::A, &r).is_none());
            assert!(j.duracion(Fon::A, &r).is_none());
        }
    }
}
