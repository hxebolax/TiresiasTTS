//! Melodía (frecuencia fundamental) de una cláusula.
//!
//! El modelo es el de los sintetizadores de reglas clásicos: la melodía es
//! una sucesión de tonos, cada uno un punto (instante, nivel), unidos por
//! rectas. El nivel se mide en tantos por ciento de una «ventana» que depende
//! de la voz:
//!
//! - tono de la voz `P` (Hz) e inflexión `I` (0 a 100);
//! - ventana `V = P · I / 100` y base `B = P − 0,9 · V`;
//! - un tono de nivel `n` suena a `B + n · V / 100`, nunca por debajo de `P / 2`.
//!
//! Con inflexión 0 la melodía es plana en `P`. La velocidad no cambia los
//! niveles: solo acerca los puntos. La base cae unas tres décimas de hercio
//! por sílaba (declinación).
//!
//! Qué tonos lleva cada cláusula se aprende por idioma (véase `tonos`).

use crate::acustica::Clausula;
use crate::voces::{param, tono_hz, Ajustes, Voz};

/// Parte del tono que mueve cada punto de inflexión: 100 niveles son
/// `VENTANA · tono · inflexión / 100` (medido en la voz de referencia).
const VENTANA: f32 = 0.9967;

/// Curva de entonación de una cláusula hablada: lista de puntos (ms, Hz).
/// `ini_seg` da el comienzo de cada segmento (y el final del último) y
/// `total` la duración de la cláusula con su cola.
pub(crate) fn curva(cl: &Clausula, voz: &Voz, aj: &Ajustes, ini_seg: &[f32], total: f32) -> Vec<(f32, f32)> {
    let n = cl.segs.len();
    let tono = (voz.tono as f32 + (aj.leer(param::TONO) as f32 - 50.0)).clamp(0.0, 100.0);
    let inflexion = (voz.inflexion as f32 + (aj.leer(param::ENTONACION) as f32 - 50.0)).clamp(0.0, 100.0);
    let p0 = tono_hz(tono);
    let ventana = VENTANA * p0 * inflexion / 100.0;
    let base = p0 - 0.9 * ventana;
    let suelo = p0 * 0.5;
    // Declinación: la base pierde 0,3 Hz por sílaba, en pasos de 1/2048 de
    // logaritmo y con un tope de 127 pasos.
    // Sin inflexión no hay declinación: la melodía es plana.
    let paso = if base > 6.0 && ventana > 0.0 { (2048.0 * (base / (base - 3.0)).ln() / 10.0).floor() } else { 0.0 };
    let nucleos: Vec<usize> = (0..n).filter(|&i| cl.segs[i].fon.es_nucleo()).collect();
    let hz = |t: f32, nivel: f32| -> f32 {
        let silaba = nucleos.iter().take_while(|&&i| ini_seg[i] <= t).count().saturating_sub(1);
        let b = base * (-(paso * silaba as f32).min(127.0) / 2048.0).exp();
        ((b + nivel * ventana / 100.0).max(suelo) * cl.local.tono).clamp(30.0, 700.0)
    };
    let tempo = (aj.tempo() * cl.local.tempo).clamp(0.2, 12.0);
    let puntos = if nucleos.is_empty() { None } else { cl.rasgos.tonos.and_then(|t| t.puntos(cl, ini_seg, tempo)) };
    let Some(pts) = puntos else {
        // Sin vocales no hay melodía: un tono sostenido.
        return vec![(0.0, hz(0.0, 90.0)), (total.max(1.0), hz(0.0, 90.0))];
    };
    let mut curva: Vec<(f32, f32)> = Vec::with_capacity(pts.len() + 2);
    curva.push((0.0, hz(0.0, pts[0].1)));
    curva.extend(pts.iter().filter(|p| p.0 > 0.0).map(|&(t, nivel)| (t, hz(t, nivel))));
    let (t, f) = curva[curva.len() - 1];
    curva.push((total.max(t + 1.0), f));
    curva
}
