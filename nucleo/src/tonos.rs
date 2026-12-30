//! Melodía aprendida: qué figura dibuja el tono en cada acento.
//!
//! La melodía de una cláusula son unos pocos puntos unidos por rectas. Cada
//! palabra que destaca hace una figura de niveles fijos (valle, pico, caída),
//! y lo que cambia de una frase a otra es qué palabras destacan, qué figura
//! toca y en qué sonido cae cada punto. Tres pasos:
//!
//! 1. Cuánto destaca cada palabra (nada, a medias o del todo) y con qué tipo de
//!    tono. Un árbol de decisión mira la clase de la palabra (`Clases`: si es un
//!    nombre, un verbo, un artículo...), las que tiene al lado y las sílabas que
//!    las separan.
//! 2. Qué figura hace cada zona: el arranque, cada acento y el acento final.
//!    Otro árbol mira el sitio del acento, la entonación de la frase y los
//!    sonidos que lo rodean, y elige una de las figuras del idioma: cuántos
//!    puntos tiene y si sube, baja o sigue llana. Cada punto tiene un árbol
//!    pequeño que da su nivel.
//! 3. Dónde cae cada punto. Se cuenta en sonidos, no en milisegundos, desde
//!    un sonido de referencia (la vocal tónica, el final de la palabra...):
//!    «0,4» es a cuatro décimas del ancla. Así la figura se encoge con la
//!    frase al subir la velocidad.
//!
//! Los datos de cada idioma (`nucleo/datos/tonos_*.bin` y `acentos_*.txt`) los
//! genera `pruebas/referencia/entrenar_tonos.py` ajustando medidas de la voz de
//! referencia; no se editan a mano. El gallego y el euskera, que no tienen
//! referencia, usan la melodía del español con dos retoques medidos en hablantes
//! nativos (`Rasgos::adelanto` y `Rasgos::valle`); el catalán tiene la suya. Sus `acentos_*.txt`, escritos
//! a mano, dicen a qué palabra española equivale cada una de las suyas
//! (`Clases::segun`). El portugués de Portugal usa la de Brasil.
//!
//! Los niveles usan la escala de `melodia`: tantos por ciento de una ventana
//! que depende del tono y de la inflexión de la voz.
//!
//! # Formato de los ficheros
//!
//! Enteros en orden «little endian». Cabecera de 8 bytes: `TONO`, versión (2),
//! rasgos de palabra, rasgos de zona y número de anclas. Siguen cinco enteros
//! de 32 bits: dónde está el bosque de los acentos, dónde el de las figuras,
//! dónde el índice de figuras (un entero de 32 bits por figura), cuántas hay y
//! cuánto tiene que destacar una palabra para hacer figura. Un bosque es un entero
//! con su número de árboles y, detrás, dónde está cada uno: vale lo que diga la
//! mayoría y, si empatan, el que antes salga. Una hoja del bosque de los acentos vale lo que destaca la palabra más cuatro veces su tipo de tono.
//! Una figura es una lista de enteros de 32 bits: su número de puntos y, por
//! punto, el árbol de su nivel (en décimas), su ancla y el árbol de su sitio (en
//! centésimas de sonido). Los nodos ocupan 4 bytes, como en `plantillas`; el
//! valor de una hoja es un entero de 16 bits. Aquí un rasgo que se compara por
//! igualdad lleva sumado 128, no 64.

use crate::acustica::{Clausula, Tonema};
use crate::fonemas::Clase;

/// Rasgos de una palabra para saber si destaca.
pub const N_PALABRA: usize = 69;
/// Rasgos de una zona para elegir su figura y el sitio de sus puntos.
pub const N_ZONA: usize = 86;
/// Sonidos desde los que se puede contar el sitio de un punto.
pub const N_ANCLAS: usize = 9;
/// Milisegundos que vale un «sonido» detrás del último de la cláusula.
const PASO_COLA: f32 = 100.0;
/// Marca de las hojas.
const HOJA: u8 = 255;
/// Tipos de tono que puede distinguir un idioma.
const MAX_TIPO: i16 = 31;
/// Árboles que puede tener un bosque.
const MAX_ARBOLES: usize = 32;
/// Lo que es una palabra, que es el resto de dividir su clase entre `GRUPOS`.
pub const GRUPOS: u8 = 8;
pub mod grupo {
    pub const NOMBRE: u8 = 0;
    pub const VERBO: u8 = 1;
    pub const PREPOSICION: u8 = 2;
    pub const ARTICULO: u8 = 3;
    pub const CONJUNCION: u8 = 4;
    pub const PRONOMBRE: u8 = 5;
    pub const ADVERBIO: u8 = 6;
    pub const DUDOSA: u8 = 7;
}

/// Clase de «o», «or», «oder»: una pregunta que da a elegir acaba bajando.
pub const DISYUNTIVA: u8 = 244;

/// Una palabra de la cláusula: segmentos `ini..fin`.
#[derive(Clone, Debug, Default)]
pub struct Palabra {
    pub ini: usize,
    pub fin: usize,
    /// Vocal tónica.
    pub tonica: Option<usize>,
    /// Sílabas de antes y de después de la tónica (todas en `antes` si no hay).
    pub antes: usize,
    pub despues: usize,
    pub contenido: bool,
    /// Clase de la palabra (`Clases`).
    pub clase: u8,
    /// Una más que la clase de lo que lleva delante con apóstrofo («l'», «dell'»).
    pub prefijo: u8,
    /// Clase tonal escrita a mano (`fonemas::tonal`).
    pub tonal: u8,
    /// Cuánto destaca en la melodía: 0 nada, 1 a medias, 2 del todo.
    pub destaca: u8,
    /// Con qué tipo de tono, de los que distingue el idioma (0, el normal).
    pub tipo: u8,
}

/// Una zona de la melodía: lo que va de un acento al siguiente.
#[derive(Clone, Debug)]
pub struct Zona {
    pub r: [u8; N_ZONA],
    pub anclas: [usize; N_ANCLAS],
}

fn tope(x: usize, m: usize) -> u8 {
    x.min(m) as u8
}

/// Palabras de una cláusula, todavía sin saber cuáles destacan.
pub fn palabras(cl: &Clausula) -> Vec<Palabra> {
    let mut out: Vec<Palabra> = Vec::new();
    let mut abierta = false;
    for (i, s) in cl.segs.iter().enumerate() {
        if s.fon.es_silencio() {
            abierta = false;
            continue;
        }
        if s.ini_palabra || !abierta {
            out.push(Palabra { ini: i, tonal: s.tonal, ..Palabra::default() });
            abierta = true;
        }
        let p = out.last_mut().unwrap();
        p.fin = i + 1;
        // `texto` da a lo que va antes del apóstrofo su propia clase.
        if i > p.ini && s.lexica != cl.segs[i - 1].lexica {
            p.prefijo = 1 + cl.segs[i - 1].lexica;
        }
        p.clase = s.lexica;
        if s.fon.es_nucleo() {
            if s.acento == 1 && p.tonica.is_none() {
                p.tonica = Some(i);
                p.contenido = s.contenido;
            } else if p.tonica.is_some() {
                p.despues += 1;
            } else {
                p.antes += 1;
            }
        }
    }
    out
}

/// Tonema como número, de más conclusivo a más abierto.
fn tonema(cl: &Clausula) -> u8 {
    match cl.tonema {
        Tonema::Punto => 0,
        Tonema::DosPuntos => 1,
        Tonema::Suspensivos => 2,
        Tonema::Exclamacion => 3,
        Tonema::InterrogacionParcial => 4,
        Tonema::Continua => 5,
        Tonema::Coma => 6,
        Tonema::Interrogacion => 7,
    }
}

/// Si la cláusula es una coletilla («por favor», «dijo Juan»), 1, o la que va
/// justo delante de una, 2: la primera se dice baja y sin relieve, y la
/// segunda acaba como si la frase terminara en ella.
pub(crate) fn coletilla(cl: &Clausula) -> u8 {
    if cl.matiz.coletilla {
        1
    } else {
        2 * cl.matiz.ante_coletilla as u8
    }
}

fn matiz(cl: &Clausula) -> u8 {
    if cl.matiz.suben {
        4
    } else if cl.matiz.inciso {
        3
    } else if cl.matiz.punto_y_coma {
        2
    } else {
        cl.matiz.coma_debil as u8
    }
}

/// Si la cláusula da a elegir («¿café o té?») y a qué lado de la palabra `k`:
/// 0 no, 1 antes, 2 después, 3 a los dos. Sin palabra, todo queda después.
fn da_a_elegir(p: &[Palabra], k: Option<usize>) -> u8 {
    let hay = |r: std::ops::Range<usize>| p[r].iter().any(|q| q.clase == DISYUNTIVA) as u8;
    k.map(|k| hay(0..k)).unwrap_or(0) + 2 * hay(k.map(|k| k + 1).unwrap_or(0)..p.len())
}

/// Rasgos de la palabra `k`. Las anteriores ya tienen decidido si destacan.
pub fn rasgos_palabra(cl: &Clausula, p: &[Palabra], k: usize) -> [u8; N_PALABRA] {
    let n = p.len();
    let fuerza = |j: Option<usize>| j.and_then(|j| p.get(j)).map(|q| if q.tonica.is_none() { 1 } else if q.contenido { 3 } else { 2 }).unwrap_or(0);
    let clase = |j: Option<usize>| j.and_then(|j| p.get(j)).map(|q| 1 + q.clase).unwrap_or(0);
    let silabas = |q: &Palabra| q.antes + q.despues + q.tonica.is_some() as usize;
    let lleva = |j: usize| p[j].tonica.is_some() && p[j].contenido;
    let sig = (k + 1..n).find(|&j| lleva(j));
    let ant = (0..k).rev().find(|&j| lleva(j));
    let con_acento = (0..k).rev().find(|&j| p[j].destaca == 2);
    // Sílabas que hay entre las tónicas de dos palabras.
    let hueco = |a: usize, b: usize| p[a].despues + p[a + 1..b].iter().map(silabas).sum::<usize>() + p[b].antes;
    let q = &p[k];
    // Palabras que hay hasta la primera que cumple algo, hacia un lado y hacia el otro.
    let es = |j: usize, g: &[u8]| g.contains(&(p[j].clase % GRUPOS));
    let tras = |g: &[u8]| (k + 1..n).find(|&j| es(j, g)).map(|j| tope(j - k, 9)).unwrap_or(10);
    let tras_de = |g: &[u8]| (0..k).rev().find(|&j| es(j, g)).map(|j| tope(k - j, 9)).unwrap_or(10);
    // Lo que queda del grupo del nombre, y lo que ya va: hasta un verbo, una conjunción o un pronombre.
    const CORTAN: &[u8] = &[grupo::VERBO, grupo::CONJUNCION, grupo::PRONOMBRE];
    // Las clases de alrededor, con lo que va antes de un apóstrofo como una palabra más.
    let mut fila: Vec<u8> = Vec::with_capacity(n + 4);
    let mut yo = 0;
    for (j, q) in p.iter().enumerate() {
        if q.prefijo > 0 {
            fila.push(q.prefijo - 1);
        }
        if j == k {
            yo = fila.len();
        }
        fila.push(q.clase);
    }
    let lado = |d: isize| yo.checked_add_signed(d).and_then(|j| fila.get(j)).copied();
    let mut r = [0u8; N_PALABRA];
    r[0] = q.clase;
    r[1] = clase(k.checked_sub(1));
    r[2] = clase(Some(k + 1));
    r[3] = clase(Some(k + 2));
    r[4] = fuerza(Some(k));
    r[5] = fuerza(k.checked_sub(1));
    r[6] = fuerza(Some(k + 1));
    r[7] = fuerza(Some(k + 2));
    r[8] = tope(silabas(q), 7);
    r[9] = tope(q.antes, 5);
    r[10] = tope(q.despues, 5);
    r[11] = tope(k, 6);
    r[12] = tope(n - 1 - k, 6);
    r[13] = tope((0..k).filter(|&j| lleva(j)).count(), 6);
    r[14] = tope((k + 1..n).filter(|&j| lleva(j)).count(), 6);
    r[15] = sig.map(|j| tope(hueco(k, j), 9)).unwrap_or(10);
    r[16] = ant.map(|j| tope(hueco(j, k), 9)).unwrap_or(10);
    r[17] = sig.map(|j| 1 + p[j].clase).unwrap_or(0);
    r[18] = ant.map(|j| 1 + p[j].clase).unwrap_or(0);
    r[19] = sig.map(|j| tope(silabas(&p[j]), 7)).unwrap_or(0);
    r[20] = tonema(cl);
    r[21] = cl.matiz.sigue as u8;
    r[22] = matiz(cl);
    r[23] = con_acento.map(|j| tope(hueco(j, k), 9)).unwrap_or(10);
    r[24] = con_acento.map(|j| tope(k - j, 5)).unwrap_or(0);
    r[25] = ant.map(|j| 1 + p[j].destaca).unwrap_or(0);
    let sig2 = sig.and_then(|s| (s + 1..n).find(|&j| lleva(j)));
    r[26] = sig.zip(sig2).map(|(a, b)| tope(hueco(a, b), 9)).unwrap_or(10);
    r[27] = tope(p[..k].iter().map(silabas).sum::<usize>() + q.antes, 12);
    r[28] = tope(p[k + 1..].iter().map(silabas).sum::<usize>() + q.despues, 12);
    r[29] = sig.map(|j| tope(j - k, 5)).unwrap_or(0);
    r[30] = q.prefijo;
    r[31] = p.get(k + 1).map(|q| q.prefijo).unwrap_or(0);
    r[32] = k.checked_sub(1).map(|j| 1 + p[j].tipo).unwrap_or(0);
    r[33] = ant.map(|j| 1 + p[j].tipo).unwrap_or(0);
    r[34] = clase(k.checked_sub(2));
    r[35] = clase(Some(k + 3));
    r[36] = tras(&[grupo::VERBO]);
    r[37] = tras_de(&[grupo::VERBO]);
    r[38] = tras(&[grupo::PREPOSICION]);
    r[39] = tras_de(&[grupo::PREPOSICION]);
    r[40] = tope((k + 1..n).take_while(|&j| !es(j, CORTAN)).filter(|&j| lleva(j)).count(), 6);
    r[41] = tope((0..k).rev().take_while(|&j| !es(j, CORTAN)).filter(|&j| lleva(j)).count(), 6);
    r[42] = sig2.map(|j| 1 + p[j].clase).unwrap_or(0);
    r[43] = ant.and_then(|a| (0..a).rev().find(|&j| lleva(j))).map(|j| 1 + p[j].clase).unwrap_or(0);
    r[44] = q.clase % GRUPOS;
    r[45] = tope((0..k).filter(|&j| p[j].destaca == 2).count(), 6);
    r[46] = q.tonal;
    r[47] = tope(p.iter().map(silabas).sum::<usize>(), 30);
    r[48] = tras(&[grupo::CONJUNCION, grupo::PRONOMBRE]);
    r[49] = tras_de(&[grupo::CONJUNCION, grupo::PRONOMBRE]);
    for (x, d) in [-1, 1, 2, 3, -2, -3, 4].into_iter().enumerate() {
        r[50 + x] = lado(d).map(|c| 1 + c).unwrap_or(0);
        r[57 + x] = lado(d).map(|c| 1 + c % GRUPOS).unwrap_or(0);
    }
    // Cómo empieza la cláusula: «¿para qué...», «est-ce que...».
    r[64] = da_a_elegir(p, Some(k));
    r[65] = clase(Some(0));
    r[66] = clase(Some(1));
    r[67] = p[0].prefijo;
    r[68] = coletilla(cl);
    r
}

/// Una cláusula sin ninguna palabra que destaque acentúa la última que
/// pueda llevar acento, o su última sílaba.
fn asegurar_acento(cl: &Clausula, p: &mut [Palabra]) {
    if p.iter().any(|q| q.destaca == 2) {
        return;
    }
    let k = p.iter().rposition(|q| q.tonica.is_some() && q.contenido).or_else(|| p.iter().rposition(|q| q.tonica.is_some()));
    if let Some(k) = k {
        p[k].destaca = 2;
        return;
    }
    let nucleo = |q: &Palabra| (q.ini..q.fin).rev().find(|&i| cl.segs[i].fon.es_nucleo());
    if let Some((k, v)) = (0..p.len()).rev().find_map(|k| nucleo(&p[k]).map(|v| (k, v))) {
        p[k].tonica = Some(v);
        p[k].antes = p[k].antes.saturating_sub(1);
        p[k].destaca = 2;
    }
}

/// Quita acentos de en medio de la frase para que entre dos seguidos haya al
/// menos `hueco` sílabas. El primero y el último se quedan siempre.
fn espaciar(p: &mut [Palabra], hueco: usize) {
    let acentos: Vec<usize> = (0..p.len()).filter(|&k| p[k].destaca == 2).collect();
    let silabas = |a: usize, b: usize| p[a].despues + p[a + 1..b].iter().map(|q| q.antes + q.despues + q.tonica.is_some() as usize).sum::<usize>() + p[b].antes;
    let (Some(&primero), Some(&ultimo)) = (acentos.first(), acentos.last()) else { return };
    let mut anterior = primero;
    let mut sobran = Vec::new();
    for &k in acentos.iter().filter(|&&k| k != primero && k != ultimo) {
        if silabas(anterior, k) < hueco || silabas(k, ultimo) < hueco {
            sobran.push(k);
        } else {
            anterior = k;
        }
    }
    for k in sobran {
        p[k].destaca = 0;
    }
}

/// Clase de un sonido para la melodía: 0 frontera, 1 vocal, 2 nasal, 3 líquida
/// o semivocal, 4 oclusiva sonora, 5 otra sonora, 6 oclusiva sorda, 7 otra
/// sorda, 8 cualquier otra cosa.
fn tipo(cl: &Clausula, k: Option<usize>) -> u8 {
    let Some(s) = k.and_then(|k| cl.segs.get(k)) else { return 0 };
    let d = cl.dato(s.fon);
    if s.fon.es_nucleo() {
        return 1;
    }
    match (d.clase, d.sonora) {
        (Clase::Silencio, _) => 8,
        (Clase::Nasal, _) => 2,
        (Clase::Liquida | Clase::Deslizada | Clase::Percusiva | Clase::Vibrante | Clase::Vocal, _) => 3,
        (Clase::Oclusiva, true) => 4,
        (_, true) => 5,
        (Clase::Oclusiva, false) => 6,
        (_, false) => 7,
    }
}

/// Zonas de la cláusula: el arranque y una por cada palabra que destaca al
/// menos `umbral`. `dur` son las duraciones de los segmentos a velocidad normal.
pub fn zonas(cl: &Clausula, p: &[Palabra], dur: &[f32], umbral: u8) -> Vec<Zona> {
    let m = cl.segs.len();
    let nuc: Vec<usize> = (0..m).filter(|&i| cl.segs[i].fon.es_nucleo()).collect();
    let acentos: Vec<usize> = (0..p.len()).filter(|&k| p[k].destaca >= umbral && p[k].tonica.is_some()).collect();
    if nuc.is_empty() || acentos.is_empty() {
        return Vec::new();
    }
    let ultimo = *nuc.last().unwrap();
    let ms = |k: Option<usize>| k.and_then(|k| dur.get(k)).map(|d| (d / 2.0).min(249.0) as u8).unwrap_or(0);
    let t = |k: usize| tipo(cl, Some(k));
    let na = acentos.len();
    let mut out = Vec::with_capacity(na + 1);
    for z in 0..=na {
        // Acento propio (ninguno en el arranque) y acento siguiente.
        let propio = z.checked_sub(1).map(|j| &p[acentos[j]]);
        let sig = acentos.get(z).map(|&k| &p[k]);
        let v = propio.and_then(|q| q.tonica);
        let nv = sig.and_then(|q| q.tonica).unwrap_or(m);
        let (inip, finp) = propio.map(|q| (q.ini, q.fin)).unwrap_or((0, 0));
        let inw = sig.map(|q| q.ini).unwrap_or(m);
        // Orden de la vocal tónica entre las de la cláusula (1 = la primera).
        let q = v.map(|v| nuc.iter().filter(|&&x| x <= v).count()).unwrap_or(0);
        let qn = if nv < m { nuc.iter().filter(|&&x| x <= nv).count() } else { nuc.len() + 1 };
        let vs = nuc.get(q).copied().unwrap_or(m);
        let va = if nv < m { nuc[qn.saturating_sub(2)] } else { ultimo };
        // Donde empieza la sílaba del acento siguiente.
        let mut atq = nv;
        if nv < m {
            while atq > inw && !cl.segs[atq - 1].fon.es_nucleo() {
                atq -= 1;
            }
        }
        // Distancia desde la vocal tónica; en el arranque, desde el principio.
        let v1 = v.map(|v| v as isize).unwrap_or(-1);
        let lejos = |x: usize, m: usize| tope((x as isize - v1).max(0) as usize, m);
        let mas = |d: usize| Some((v1 + d as isize) as usize);
        let mut r = [0u8; N_ZONA];
        r[0] = if z == 0 { 0 } else if z == na { 2 } else { 1 };
        r[1] = tope(z.saturating_sub(1), 9);
        r[2] = tope(na - z, 6);
        r[3] = tope(qn - q, 12);
        r[4] = lejos(vs, 9);
        r[5] = lejos(finp, 9);
        r[6] = lejos(nv, 12);
        r[7] = tope(nv - atq, 9);
        r[8] = if atq >= finp { tope(atq - finp + 1, 10) } else { 0 };
        r[9] = propio.map(|q| tope(q.despues, 6)).unwrap_or(0);
        r[10] = propio.map(|q| tope(q.antes, 6)).unwrap_or(0);
        r[11] = v.map(|v| tope(v - inip, 9)).unwrap_or(0);
        r[12] = tope(nv - inw, 9);
        r[13] = sig.map(|q| tope(q.antes, 6)).unwrap_or(0);
        r[14] = tope(acentos.get(z).copied().unwrap_or(p.len()) + 1 - z.checked_sub(1).map(|j| acentos[j] + 1).unwrap_or(0), 9);
        r[15] = tipo(cl, mas(1));
        r[16] = tipo(cl, mas(2));
        r[17] = tipo(cl, mas(3));
        r[18] = v.and_then(|v| v.checked_sub(1)).map(t).unwrap_or(0);
        r[19] = nv.checked_sub(1).map(t).unwrap_or(0);
        r[20] = nv.checked_sub(2).map(t).unwrap_or(0);
        r[21] = t(atq);
        r[22] = atq.checked_sub(1).map(t).unwrap_or(0);
        r[23] = finp.checked_sub(1).map(t).unwrap_or(0);
        r[24] = t(finp);
        r[25] = ms(v);
        r[26] = ms(mas(1));
        r[27] = ms(mas(2));
        r[28] = ms(nv.checked_sub(1));
        r[29] = ms(nv.checked_sub(2));
        r[30] = ms(Some(atq));
        r[31] = ms(Some(va));
        r[32] = ms(m.checked_sub(1));
        r[33] = t(m - 1);
        r[34] = m.checked_sub(2).map(t).unwrap_or(0);
        r[35] = tonema(cl);
        r[36] = cl.matiz.sigue as u8;
        r[37] = matiz(cl);
        r[38] = tope(nuc.len(), 12);
        r[39] = lejos(m, 9);
        r[40] = cl.segs[ultimo].acento;
        r[41] = propio.map(|q| q.clase).unwrap_or(0);
        let hasta = |a: usize, b: usize| (dur.get(a..b).map(|d| d.iter().sum::<f32>()).unwrap_or(0.0) / 4.0).min(249.0) as u8;
        r[42] = v.map(|v| hasta(v, finp)).unwrap_or(0);
        r[43] = tope(nuc.iter().filter(|&&x| x as isize >= v1 && x < nv && cl.segs[x].acento == 2).count(), 3);
        r[44] = (Some(ultimo) == v) as u8;
        r[45] = ms(Some(ultimo));
        r[46] = (nuc[0] == 0) as u8;
        r[47] = ms(Some(nv));
        r[48] = hasta((v1 + 1) as usize, atq.max((v1 + 1) as usize));
        r[49] = v.map(|v| cl.segs[v].largo as u8 + 2 * cl.segs[v].nasal as u8).unwrap_or(0);
        r[50] = sig.map(|q| q.clase).unwrap_or(0);
        r[51] = v.map(|v| tope(nuc.iter().filter(|&&x| x >= inip && x < v && cl.segs[x].acento == 2).count(), 2)).unwrap_or(0);
        r[52] = tope(p.len(), 9);
        r[53] = hasta((v1 + 1) as usize, m);
        r[54] = propio.map(|q| q.destaca).unwrap_or(0);
        r[55] = sig.map(|q| q.destaca).unwrap_or(0);
        r[56] = acentos.get(z + 1).map(|&k| p[k].destaca).unwrap_or(0);
        r[57] = z.checked_sub(2).map(|j| p[acentos[j]].destaca).unwrap_or(0);
        r[58] = tope(acentos.iter().take(z.saturating_sub(1)).filter(|&&k| p[k].destaca == 2).count(), 9);
        r[59] = tope(acentos.iter().skip(z).filter(|&&k| p[k].destaca == 2).count(), 9);
        // Tipo de tono y clase de los acentos vecinos y de las palabras que los rodean.
        let en = |j: Option<usize>| j.and_then(|j| acentos.get(j)).copied();
        let (yo, sig1, sig2, ant) = (en(z.checked_sub(1)), en(Some(z)), en(Some(z + 1)), en(z.checked_sub(2)));
        let tipo_de = |k: Option<usize>| k.map(|k| 1 + p[k].tipo).unwrap_or(0);
        let clase_de = |k: Option<usize>| k.and_then(|k| p.get(k)).map(|q| 1 + q.clase).unwrap_or(0);
        let prefijo = |k: Option<usize>| k.map(|k| p[k].prefijo).unwrap_or(0);
        let silabas = |k: Option<usize>| k.map(|k| tope(p[k].antes + p[k].despues + 1, 9)).unwrap_or(0);
        let orden = |k: Option<usize>| k.and_then(|k| p[k].tonica).map(|v| nuc.iter().filter(|&&x| x <= v).count());
        r[60] = tipo_de(yo);
        r[61] = tipo_de(sig1);
        r[62] = tipo_de(sig2);
        r[63] = tipo_de(ant);
        r[64] = clase_de(yo.map(|k| k + 1));
        r[65] = clase_de(sig1.and_then(|k| k.checked_sub(1)));
        r[66] = prefijo(yo);
        r[67] = prefijo(sig1);
        r[68] = clase_de(ant);
        r[69] = clase_de(sig2);
        r[70] = silabas(yo);
        r[71] = silabas(sig1);
        r[72] = silabas(sig2);
        r[73] = orden(yo).zip(orden(ant)).map(|(a, b)| tope(a - b, 12)).unwrap_or(0);
        r[74] = orden(sig2).zip(orden(sig1)).map(|(a, b)| tope(a - b, 12)).unwrap_or(0);
        r[75] = tope(q, 24);
        r[76] = tope(nuc.len() - q, 24);
        r[77] = propio.map(|q| q.tonal).unwrap_or(0);
        r[78] = sig.map(|q| q.tonal).unwrap_or(0);
        r[79] = clase_de(yo.and_then(|k| k.checked_sub(1)));
        // Cómo empieza y cómo acaba la cláusula: «¿para qué...», «..., n'est-ce pas?».
        r[80] = da_a_elegir(p, yo);
        r[81] = clase_de(Some(0));
        r[82] = clase_de(Some(1));
        r[83] = p[0].prefijo;
        r[84] = clase_de(p.len().checked_sub(1));
        r[85] = coletilla(cl);
        out.push(Zona { r, anclas: [v.unwrap_or(0), vs, finp, atq, nv, va, m, ultimo, 0] });
    }
    out
}

/// Tonos de un idioma.
#[derive(Debug)]
pub struct Tonos {
    datos: &'static [u8],
}

impl Tonos {
    pub const fn nuevo(datos: &'static [u8]) -> Tonos {
        Tonos { datos }
    }

    fn u32(&self, donde: usize) -> Option<usize> {
        self.datos.get(donde..donde + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }

    /// Valor de la hoja a la que lleva un árbol.
    fn hoja(&self, arbol: usize, r: &[u8]) -> Option<i16> {
        if arbol == 0 {
            return None;
        }
        let mut i = 0usize;
        // Cada paso avanza en la lista: no puede haber bucles.
        loop {
            let b = self.datos.get(arbol + 4 * i..arbol + 4 * i + 4)?;
            let (prueba, valor) = (b[0], b[1]);
            if prueba == HOJA {
                return Some(i16::from_le_bytes([b[2], b[3]]));
            }
            let derecha = u16::from_le_bytes([b[2], b[3]]) as usize;
            let rasgo = *r.get((prueba & 127) as usize)?;
            let a_la_derecha = if prueba < 128 { rasgo > valor } else { rasgo == valor };
            i = if a_la_derecha { derecha.max(i + 1) } else { i + 1 };
        }
    }

    /// Lo que decide la mayoría de los árboles de un bosque, entre lo que `vale`.
    fn votar(&self, bosque: usize, r: &[u8], vale: impl Fn(i16) -> bool) -> Option<i16> {
        let n = self.u32(bosque)?.min(MAX_ARBOLES);
        let mut votos = [(0i16, 0u8); MAX_ARBOLES];
        let mut distintos = 0;
        for k in 0..n {
            let x = self.hoja(self.u32(bosque + 4 + 4 * k)?, r)?;
            match votos[..distintos].iter_mut().find(|v| v.0 == x) {
                Some(v) => v.1 += 1,
                None => {
                    votos[distintos] = (x, 1);
                    distintos += 1;
                }
            }
        }
        // `max_by_key` se queda con el último de los iguales; aquí vale el primero.
        votos[..distintos].iter().rev().filter(|v| vale(v.0)).max_by_key(|v| v.1).map(|v| v.0)
    }

    /// ¿Acaba esta figura subiendo, y arriba, en esta zona?
    fn sube(&self, figura: i16, r: &[u8]) -> bool {
        let nivel = |q: usize| {
            let de = self.u32(self.u32(16)? + 4 * figura as usize)?;
            let ultimo = self.u32(de)?.checked_sub(1 + q)?;
            self.hoja(self.u32(de + 4 + 12 * ultimo)?, r)
        };
        matches!((nivel(0), nivel(1)), (Some(b), Some(a)) if b > a && b >= ALTO)
    }

    /// Palabras de la cláusula con los acentos ya decididos.
    pub fn acentos(&self, cl: &Clausula) -> Vec<Palabra> {
        let mut p = palabras(cl);
        let bosque = self.u32(8).unwrap_or(0);
        for k in 0..p.len() {
            if p[k].tonica.is_some() {
                (p[k].destaca, p[k].tipo) = match self.votar(bosque, &rasgos_palabra(cl, &p, k), |_| true) {
                    Some(x) => ((x & 3).min(2) as u8, (x >> 2).clamp(0, MAX_TIPO) as u8),
                    None => (2 * p[k].contenido as u8, 0),
                };
            }
        }
        asegurar_acento(cl, &mut p);
        espaciar(&mut p, cl.rasgos.sin_acentuar as usize);
        p
    }

    /// Puntos (ms, nivel) de la melodía de una cláusula. `ini_seg` da el
    /// comienzo de cada segmento y el final del último; `tempo`, cuántas veces
    /// más rápido que a velocidad normal se habla.
    pub fn puntos(&self, cl: &Clausula, ini_seg: &[f32], tempo: f32) -> Option<Vec<(f32, f32)>> {
        let m = cl.segs.len();
        let dur: Vec<f32> = (0..m).map(|i| (ini_seg[i + 1] - ini_seg[i]) * tempo).collect();
        let fin = ini_seg[m];
        let ms = |u: f32| -> f32 {
            if u <= 0.0 {
                0.0
            } else if u >= m as f32 {
                fin + (u - m as f32) * PASO_COLA / tempo
            } else {
                let k = u as usize;
                ini_seg[k] + (u - k as f32) * (ini_seg[k + 1] - ini_seg[k])
            }
        };
        if let Some(pts) = silaba_suelta(cl, ini_seg) {
            return Some(pts);
        }
        let (figuras, indice, cuantas) = (self.u32(12)?, self.u32(16)?, self.u32(20)?);
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut zonas = zonas(cl, &self.acentos(cl), &dur, self.u32(24)?.clamp(1, 2) as u8);
        if let Some(z) = zonas.last_mut().filter(|_| cl.matiz.sube) {
            como_pregunta_total(&mut z.r);
        }
        let ultima = zonas.len().saturating_sub(1);
        let mut falta_subida = false;
        for (n, z) in zonas.into_iter().enumerate() {
            let subiendo = if cl.matiz.sube && n == ultima { self.votar(figuras, &z.r, |f| self.sube(f, &z.r)) } else { None };
            falta_subida |= cl.matiz.sube && n == ultima && subiendo.is_none();
            let figura = subiendo.or_else(|| self.votar(figuras, &z.r, |_| true))? as usize;
            if figura >= cuantas {
                return None;
            }
            let de = self.u32(indice + 4 * figura)?;
            for q in 0..self.u32(de)?.min(16) {
                let b = de + 4 + 12 * q;
                let nivel = self.hoja(self.u32(b)?, &z.r)? as f32 / 10.0;
                let ancla = *z.anclas.get(self.u32(b + 4)?)?;
                let sitio = self.hoja(self.u32(b + 8)?, &z.r)? as f32 / 100.0;
                let (antes, nivel) = if n < ultima { (cl.rasgos.adelanto, nivel.max(cl.rasgos.valle)) } else { (0.0, nivel) };
                let t = ms(ancla as f32 + sitio - if n > 0 { antes } else { 0.0 });
                // Un punto nunca cae antes que el anterior.
                let t = pts.last().map(|p| t.max(p.0 + 1.0)).unwrap_or(t);
                pts.push((t, nivel));
            }
        }
        // Una lengua sin figuras que suban (finés): sube al final de la voz.
        if falta_subida && pts.len() > 1 {
            let desde = fin - SUBIDA / tempo;
            let nivel = pts.last().map_or(0.0, |p| p.1);
            while pts.len() > 1 && pts.last().is_some_and(|p| p.0 > desde) {
                pts.pop();
            }
            pts.push((fin, nivel));
        }
        if let Some(u) = pts.last_mut().filter(|_| cl.matiz.sube) {
            u.1 = u.1.max(SUBE);
        }
        if pts.is_empty() {
            return None;
        }
        // En una palabra suelta los árboles aciertan casi siempre, pero a veces
        // se saltan un punto. Si se apartan de la figura, vale la figura.
        match palabra_suelta(cl, ini_seg, tempo) {
            Some(figura) if distancia(&pts, &figura, fin) > APARTE => Some(figura),
            _ => Some(pts),
        }
    }
}

/// Distancia media de niveles desde la que una palabra suelta se aparta de su
/// figura: unos dos hercios.
const APARTE: f32 = 6.0;

/// Diferencia media de nivel entre dos melodías, de 0 a `fin`.
fn distancia(a: &[(f32, f32)], b: &[(f32, f32)], fin: f32) -> f32 {
    let nivel = |p: &[(f32, f32)], t: f32| match p.iter().position(|q| q.0 > t) {
        Some(0) => p[0].1,
        Some(k) => p[k - 1].1 + (p[k].1 - p[k - 1].1) * (t - p[k - 1].0) / (p[k].0 - p[k - 1].0),
        None => p.last().map_or(0.0, |q| q.1),
    };
    const PASOS: usize = 40;
    (0..PASOS).map(|k| fin * (k as f32 + 0.5) / PASOS as f32).map(|t| (nivel(a, t) - nivel(b, t)).abs()).sum::<f32>() / PASOS as f32
}

/// Melodía de una palabra de una sílaba acabada en vocal o en semivocal que se
/// dice sola, como una letra al deletrear («te», «e», «hoy»). Es siempre la
/// misma: sube durante el primer tercio de la vocal, baja en el segundo y se
/// apaga al acabar. Sin consonante delante, empieza ya arriba.
fn silaba_suelta(cl: &Clausula, ini_seg: &[f32]) -> Option<Vec<(f32, f32)>> {
    let pico = cl.rasgos.pico_suelto;
    let m = &cl.matiz;
    let con_matiz = m.sigue || m.punto_y_coma || m.inciso || m.sube || m.suben || m.coletilla || m.ante_coletilla || m.interior;
    if pico <= 0.0 || con_matiz {
        return None;
    }
    let exclama = cl.tonema == Tonema::Exclamacion;
    // El pico y los dos niveles por los que cae.
    let (pico, codo, suelo) = match cl.tonema {
        Tonema::Punto | Tonema::DosPuntos => (pico, -0.3, -40.6),
        Tonema::Exclamacion => (170.0, -10.5, -50.7),
        _ => return None,
    };
    let v = cl.segs.iter().position(|s| s.fon.es_nucleo())?;
    let libre = cl.segs[v + 1..].iter().all(|s| !s.fon.es_nucleo() && cl.dato(s.fon).clase == Clase::Deslizada);
    if !libre || cl.segs.iter().any(|s| s.fon.es_silencio()) || cl.segs[1..].iter().any(|s| s.ini_palabra) {
        return None;
    }
    const ARRANQUE: f32 = 49.8;
    let (ini, largo) = (ini_seg[v], ini_seg[cl.segs.len()] - ini_seg[v]);
    let sube = if v > 0 { ini_seg[1] } else { 0.0 };
    let de = if v > 0 || exclama { ARRANQUE } else { pico };
    Some(vec![(0.0, de), (sube, de), (ini + 0.35 * largo, pico), (ini + 0.7 * largo, codo), (ini + 0.99 * largo, suelo)])
}

/// Melodía de una palabra de varias sílabas que se dice sola («azúcar»,
/// «fácil»), para los idiomas con `pico_suelto`. La figura es siempre la misma:
/// sube hasta la vocal tónica, baja hasta la última y se apaga. Con dos
/// sílabas o más delante de la tónica, empieza arriba y hace antes un valle.
fn palabra_suelta(cl: &Clausula, ini_seg: &[f32], tempo: f32) -> Option<Vec<(f32, f32)>> {
    let m = &cl.matiz;
    let con_matiz = m.sigue || m.punto_y_coma || m.inciso || m.sube || m.suben || m.coletilla || m.ante_coletilla || m.interior;
    let segs = &cl.segs;
    let n = segs.len();
    if cl.rasgos.pico_suelto <= 0.0 || con_matiz || segs.iter().any(|s| s.fon.es_silencio()) || segs.iter().skip(1).any(|s| s.ini_palabra) || !matches!(cl.tonema, Tonema::Punto | Tonema::DosPuntos) {
        return None;
    }
    let (pico, codo, suelo) = (cl.rasgos.pico_suelto, -0.3, -40.6);
    let nucleos: Vec<usize> = (0..n).filter(|&i| segs[i].fon.es_nucleo()).collect();
    let tonicas: Vec<usize> = nucleos.iter().copied().filter(|&i| segs[i].acento == 1).collect();
    let (&t, &ultima) = (tonicas.last()?, nucleos.last()?);
    let antes = nucleos.iter().filter(|&&i| i < t).count();
    if nucleos.len() < 2 {
        return None;
    }
    // Momento a una fracción del sonido `i`.
    let en = |i: usize, x: f32| ini_seg[i] + x * (ini_seg[i + 1] - ini_seg[i]);
    let deslizada = |i: usize| i < n && cl.dato(segs[i].fon).clase == Clase::Deslizada;
    // Dónde acaba la vocal, con la semivocal que la siga en su sílaba («baile»,
    // «estoy», pero no «oye»).
    let fin_de = |i: usize| if deslizada(i + 1) && !(i + 2 < n && segs[i + 2].fon.es_nucleo()) { i + 2 } else { i + 1 };
    let (fin_t, fin_u) = (fin_de(t), fin_de(ultima));
    let cerrada = fin_u < n;
    let ante_erre = fin_t < n && cl.dato(segs[fin_t].fon).clase == Clase::Percusiva;
    let ante_ele = fin_t < n && cl.dato(segs[fin_t].fon).clase == Clase::Liquida;
    // Ante «r» final cuentan los milisegundos y no la parte de la vocal: «amor»
    // y «cantar» suben y bajan igual de deprisa.
    let ante_r = |ms: f32| ms / tempo / (ini_seg[fin_t] - ini_seg[t]).max(1.0);
    // A qué altura de la vocal cae el pico: antes si acaba la palabra, y
    // después si va pegada a otra vocal («ahí»).
    let arriba = if t == ultima && !cerrada {
        0.35
    } else if t == ultima && ante_erre {
        ante_r(49.0)
    } else if t == 0 {
        0.55
    } else if fin_t > t + 1 {
        0.42
    } else {
        0.46
    } + if t > 0 && segs[t - 1].fon.es_nucleo() { 0.1 } else { 0.0 };
    let cima = ini_seg[t] + arriba * (ini_seg[fin_t] - ini_seg[t]);
    let baja = match (t == ultima, cerrada) {
        (true, false) => 0.71,
        (true, true) if ante_erre => ante_r(101.0),
        (true, true) if ante_ele => 0.8,
        (true, true) => 0.97,
        (false, false) => 0.29,
        (false, true) => 0.55,
    };
    let codo_t = ini_seg[ultima] + baja * (ini_seg[fin_u] - ini_seg[ultima]);
    let mut pts: Vec<(f32, f32)> = Vec::new();
    let previa = nucleos[..antes].last().copied();
    match (tonicas.len(), previa) {
        (1, None) => {
            // «casa», «ojos»: sin consonante delante, empieza ya arriba.
            if t > 0 {
                pts.extend([(0.0, BAJO), (ini_seg[1], BAJO)]);
            } else {
                pts.push((0.0, pico));
            }
        }
        (1, Some(p)) if antes == 1 => pts.extend([(0.0, BAJO), (if p > 0 { ini_seg[p] + 5.0 / tempo } else { ini_seg[1] + 25.0 / tempo }, BAJO)]),
        (1, Some(p)) => pts.extend([(0.0, MEDIO), (ini_seg[nucleos[0]], MEDIO), (ini_seg[p] + 5.0 / tempo, BAJO)]),
        (2, Some(p)) if acaba_en_mente(segs, t) => {
            let t1 = tonicas[0];
            primer_acento(cl, ini_seg, t1, &nucleos, &mut pts);
            if p > t1 {
                pts.push((ini_seg[p] + 5.0 / tempo, BAJO));
            }
        }
        _ => return None,
    }
    pts.push((cima, pico));
    // «teléfono»: otro codo tras la sílaba de en medio, que en «vámonos» es el único.
    let media = nucleos.iter().copied().find(|&i| i > t && i != ultima);
    if let Some(i) = media {
        pts.push((en(i + 1, 0.13), codo + 4.0));
    }
    if media.is_none() || !cerrada {
        pts.push((codo_t, codo));
    }
    pts.push((ini_seg[ultima] + 0.99 * (ini_seg[n] - ini_seg[ultima]), suelo));
    // Ningún punto cae antes que el anterior.
    for i in 1..pts.len() {
        pts[i].0 = pts[i].0.max(pts[i - 1].0 + 1.0);
    }
    Some(pts)
}

/// Niveles de arranque de una palabra suelta: con una sílaba o ninguna delante
/// de la tónica, y con más.
const BAJO: f32 = 49.4;
const MEDIO: f32 = 69.7;

/// ¿Es un adverbio en «-mente», con su segundo acento en `t`?
fn acaba_en_mente(segs: &[crate::fonemas::Seg], t: usize) -> bool {
    use crate::fonemas::Fon;
    let fon = |i: usize| segs.get(i).map(|s| s.fon);
    t > 0 && fon(t - 1) == Some(Fon::M) && fon(t) == Some(Fon::E) && fon(t + 1) == Some(Fon::N) && fon(t + 2) == Some(Fon::T) && fon(t + 3) == Some(Fon::E) && segs.len() == t + 4
}

/// El primer acento de un adverbio en «-mente» dicho solo («realmente»), el más
/// alto de los dos. En España el pico cae al acabar la sílaba; en América, al
/// empezarla, y al acabar ya ha bajado.
fn primer_acento(cl: &Clausula, ini_seg: &[f32], t1: usize, nucleos: &[usize], pts: &mut Vec<(f32, f32)>) {
    let segs = &cl.segs;
    let en = |i: usize, x: f32| ini_seg[i] + x * (ini_seg[i + 1] - ini_seg[i]);
    let vocalica = |i: usize| matches!(cl.dato(segs[i].fon).clase, Clase::Vocal | Clase::Deslizada);
    let trabada = !vocalica(t1 + 1) && !segs[t1 + 2].fon.es_nucleo() && cl.dato(segs[t1 + 2].fon).clase != Clase::Percusiva;
    let final_silaba = if trabada { en(t1 + 1, 0.3) } else { en(t1, 0.78) };
    let previa = nucleos.iter().copied().rfind(|&i| i < t1);
    // La consonante con que empieza la sílaba; en un hiato, la propia vocal.
    let ataque = previa.map_or(t1, |p| (p + 1..t1).rfind(|&i| !vocalica(i)).unwrap_or(t1));
    let americano = cl.rasgos.pico_suelto > 100.0;
    pts.push((0.0, MEDIO));
    pts.push((ini_seg[nucleos[0]], MEDIO));
    if !americano {
        if previa.is_some() {
            pts.push((en(ataque, 0.2), CASI_MEDIO));
        }
        pts.push((final_silaba, 177.0));
    } else if t1 > 0 {
        if let Some(p) = previa {
            pts.push((en(p, 0.5), CASI_MEDIO));
        }
        pts.push((en(ataque, if previa.is_some() { 0.45 } else { 0.3 }), 156.5));
        pts.push((final_silaba, CASI_MEDIO));
    }
}

/// Nivel desde el que arranca el primer acento de un adverbio en «-mente».
const CASI_MEDIO: f32 = 79.0;

/// Nivel en que acaba como poco una pregunta que tiene que subir.
const SUBE: f32 = 130.0;
/// Nivel (en décimas) desde el que un final cuenta como alto.
const ALTO: i16 = 1000;
/// Milisegundos que tarda en subir donde el idioma no tiene una figura para ello.
const SUBIDA: f32 = 150.0;

/// Borra de una zona lo que delata que la pregunta no es de sí o no: las
/// clases de sus palabras y si da a elegir.
fn como_pregunta_total(r: &mut [u8; N_ZONA]) {
    for k in [41, 50, 77, 78] {
        r[k] = 0;
    }
    for k in [64, 65, 68, 69, 79, 81, 82, 84] {
        r[k] = r[k].min(1);
    }
    for k in [66, 67, 80, 83] {
        r[k] = 0;
    }
}

/// Clases de palabras de un idioma: cómo trata la melodía a cada una.
///
/// El texto lleva una clase por línea: su número y sus palabras. Una entrada
/// que empieza por «-» vale para las palabras que acaban así y no están en la
/// lista; gana la terminación más larga. Las que no aparecen son de clase 0. El
/// resto de dividir la clase entre `GRUPOS` dice si es un nombre, un verbo...
///
/// Un idioma sin melodía propia usa la de un vecino. Su texto dice en cada línea
/// a qué palabra del vecino equivalen las suyas: «pero però», «hace fa».
#[derive(Debug)]
pub struct Clases {
    texto: &'static str,
    /// Clase de las palabras escritas con mayúscula inicial dentro de la frase
    /// (los nombres del alemán); `None` si la mayúscula no dice nada.
    pub mayuscula: Option<u8>,
    /// Las clases del vecino del que se toma la melodía.
    vecino: Option<&'static Clases>,
    tabla: std::sync::OnceLock<std::collections::HashMap<&'static str, u8>>,
    iguales: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>>,
}

/// Lo que dice una tabla de una palabra, o de su terminación más larga.
fn mirar<T: Copy>(t: &std::collections::HashMap<&'static str, T>, palabra: &str) -> Option<T> {
    if let Some(&x) = t.get(palabra) {
        return Some(x);
    }
    let mut clave = String::with_capacity(palabra.len() + 1);
    for (i, _) in palabra.char_indices().skip(1) {
        clave.clear();
        clave.push('-');
        clave.push_str(&palabra[i..]);
        if let Some(&x) = t.get(clave.as_str()) {
            return Some(x);
        }
    }
    None
}

impl Clases {
    pub const fn nuevas(texto: &'static str, mayuscula: Option<u8>) -> Clases {
        Clases { texto, mayuscula, vecino: None, tabla: std::sync::OnceLock::new(), iguales: std::sync::OnceLock::new() }
    }

    /// Clases de un idioma que usa la melodía de otro.
    pub const fn segun(texto: &'static str, vecino: &'static Clases) -> Clases {
        Clases { texto, mayuscula: None, vecino: Some(vecino), tabla: std::sync::OnceLock::new(), iguales: std::sync::OnceLock::new() }
    }

    /// La palabra del idioma vecino que hace el mismo papel que esta.
    pub fn equivale(&self, palabra: &str) -> Option<&'static str> {
        self.vecino?;
        let t = self.iguales.get_or_init(|| {
            let mut t = std::collections::HashMap::new();
            for l in self.texto.lines().filter(|l| !l.starts_with('#')) {
                let mut w = l.split_whitespace();
                if let Some(suya) = w.next() {
                    t.extend(w.map(|w| (w, suya)));
                }
            }
            t
        });
        // «Dona-me-la»: cuenta el verbo.
        let palabra = palabra.split('-').next().unwrap_or(palabra);
        mirar(t, palabra).or_else(|| t.get("-").copied())
    }

    /// Clase de una palabra cuando abre una pregunta, si en el idioma se escribe
    /// igual que cuando no pregunta («como» en gallego).
    pub fn pregunta(&self, palabra: &str) -> Option<u8> {
        let igual = self.equivale(&format!("¿{palabra}"))?.strip_prefix('¿')?;
        Some(self.vecino?.de(igual, false))
    }

    fn tabla(&self) -> &std::collections::HashMap<&'static str, u8> {
        self.tabla.get_or_init(|| {
            let mut t = std::collections::HashMap::new();
            for l in self.texto.lines().filter(|l| !l.starts_with('#')) {
                let mut w = l.split_whitespace();
                if let Some(c) = w.next().and_then(|c| c.parse::<u8>().ok()) {
                    t.extend(w.map(|w| (w, c)));
                }
            }
            t
        })
    }

    /// ¿Está la palabra, tal cual, en la tabla?
    pub fn lista(&self, palabra: &str) -> bool {
        match self.vecino {
            Some(_) => self.equivale(palabra).is_some() && self.iguales.get().is_some_and(|t| t.contains_key(palabra)),
            None => self.tabla().contains_key(palabra),
        }
    }

    pub fn de(&self, palabra: &str, mayuscula: bool) -> u8 {
        if let (Some(c), true) = (self.mayuscula, mayuscula) {
            return c;
        }
        if let Some(vecino) = self.vecino {
            return vecino.de(self.equivale(palabra).unwrap_or(palabra), false);
        }
        mirar(self.tabla(), palabra).unwrap_or(0)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::voces::Ajustes;

    fn clausula(idioma: &str, texto: &str) -> Clausula {
        let i = crate::idiomas::buscar(idioma).unwrap();
        crate::texto::analizar(texto, &Ajustes::default(), i, &Default::default(), false).remove(0)
    }

    #[test]
    fn palabras_y_zonas() {
        let cl = clausula("de-DE", "Der Hund bellt.");
        let mut p = palabras(&cl);
        assert_eq!(p.len(), 3);
        assert!(p[0].tonica.is_none() && p[1].tonica.is_some() && p[2].tonica.is_some());
        p[1].destaca = 1;
        p[2].destaca = 2;
        assert_eq!(zonas(&cl, &p, &vec![80.0; cl.segs.len()], 2).len(), 2);
        let z = zonas(&cl, &p, &vec![80.0; cl.segs.len()], 1);
        assert_eq!(z.iter().map(|z| z.r[0]).collect::<Vec<_>>(), [0, 1, 2]);
        assert_eq!(z[1].anclas[0], p[1].tonica.unwrap());
        assert_eq!(z[1].anclas[4], p[2].tonica.unwrap());
    }

    #[test]
    fn siempre_hay_un_acento() {
        for t in ["Der.", "die", "Hund", "3"] {
            let cl = clausula("de-DE", t);
            let mut p = palabras(&cl);
            asegurar_acento(&cl, &mut p);
            assert_eq!(p.iter().filter(|q| q.destaca == 2).count(), 1, "{t}");
        }
    }

    #[test]
    fn acentos_espaciados() {
        let palabra = |destaca| Palabra { tonica: Some(0), antes: 1, despues: 1, destaca, ..Palabra::default() };
        let mut p: Vec<Palabra> = [2, 2, 2, 2, 0, 2].map(palabra).to_vec();
        espaciar(&mut p, 0);
        assert_eq!(p.iter().filter(|q| q.destaca == 2).count(), 5);
        espaciar(&mut p, 5);
        assert_eq!(p.iter().map(|q| q.destaca).collect::<Vec<_>>(), [2, 0, 2, 0, 0, 2]);
        espaciar(&mut [], 5);
    }

    #[test]
    fn datos_rotos_no_provocan_fallos() {
        let cl = clausula("de-DE", "Der Hund bellt.");
        let ini: Vec<f32> = (0..=cl.segs.len()).map(|i| i as f32 * 80.0).collect();
        for d in [&b""[..], &b"TONO\x01"[..], &[255u8; 200][..], &[0u8; 64][..], &[1u8; 300][..]] {
            assert!(Tonos::nuevo(Box::leak(d.to_vec().into_boxed_slice())).puntos(&cl, &ini, 1.0).is_none());
        }
    }

    #[test]
    fn clases_segun_un_vecino() {
        static ES: Clases = Clases::nuevas("1 -aba come\n2 pero\n5 cómo\n7 como\n8 -mente\n", None);
        static GL: Clases = Clases::segun("# nota\npero mais\n¿cómo ¿como\n-mente -menta\ncome xanta\n", &ES);
        assert_eq!(["mais", "falaba", "como", "lentamenta", "xanta-lo", "mesa"].map(|w| GL.de(w, false)), [2, 1, 7, 8, 1, 0]);
        assert_eq!((GL.pregunta("como"), GL.pregunta("mais"), ES.pregunta("como")), (Some(5), None, None));
        assert_eq!((GL.equivale("mais"), GL.equivale("mesa")), (Some("pero"), None));
    }

    #[test]
    fn clases_por_palabra_y_terminacion() {
        let c = Clases::nuevas("# comentario\n1 immer oft\n2 -en\n3 -ten machen\n", Some(4));
        assert_eq!(["immer", "lesen", "arbeiten", "machen", "gut", "en"].map(|w| c.de(w, false)), [1, 2, 3, 3, 0, 0]);
        assert_eq!(c.de("lesen", true), 4);
    }
}
