//! Canto: interpreta una partitura de texto con una o varias voces.
//!
//! Formato de la partitura (texto UTF-8):
//!
//! ```text
//! # Las líneas que empiezan por almohadilla son comentarios.
//! tempo=96                      (negras por minuto; puede repetirse para cambiarlo)
//!
//! [parte] voz=manto idioma=es-ES volumen=80 pan=-30 transporte=0 coro=1
//! la3/1 Ho  si3/1 la  | do4/2 mun  la3/2 do  | -/1
//! ```
//!
//! - Cada nota se escribe `altura/duración` seguida de la sílaba que se canta.
//! - Altura: do re mi fa sol la si (o c d e f g a b), con `#` o `b` opcional y
//!   la octava (do4 es el do central). Un guion `-` es un silencio.
//! - Duración en tiempos: 1 = negra, 0.5 = corchea, 2 = blanca, 1.5 = negra con puntillo.
//! - La sílaba `_` (o ninguna) mantiene la vocal anterior en la nota nueva.
//! - Una sílaba terminada en guion (`can-`) se une a la siguiente para formar
//!   la palabra: así cada sílaba se pronuncia como dentro de la palabra
//!   («co- ro» suena «coro», con erre suave).
//! - La barra `|` separa compases y se ignora.
//! - Opciones de cada parte: `voz`, `idioma`, `volumen` (0-100), `pan`
//!   (−100 izquierda a 100 derecha), `transporte` (semitonos), `coro`
//!   (número de cantantes al unísono), `vibrato` (0-100) y cualquier
//!   parámetro del motor por su clave (`brillo=70`, `soplo=10`…).
//!
//! Todas las partes empiezan a la vez y se mezclan en estéreo.

use crate::acustica::{Canto, Clausula, Plan, Tonema};
use crate::fonemas::{Clase, Fon, Seg};
use crate::idiomas::{self, Idioma};
use crate::sintetizador::{Cuadro, Fuente, Sintetizador, FM_BASE};
use crate::voces::{buscar_voz, param, Ajustes, Voz, PARAMETROS, VOCES};

/// Frecuencia de muestreo del canto.
pub const FM_CANTO: u32 = 44100;

struct Nota {
    /// Frecuencia en Hz; 0 = silencio.
    hz: f32,
    /// Duración en tiempos.
    tiempos: f32,
    /// Tempo vigente (negras por minuto).
    tempo: f32,
    silaba: String,
}

struct Parte {
    voz: Voz,
    idioma: &'static dyn Idioma,
    ajustes: Ajustes,
    volumen: f32,
    pan: f32,
    transporte: f32,
    coro: usize,
    vibrato: f32,
    notas: Vec<Nota>,
}

fn semitono(nombre: &str) -> Option<(i32, usize)> {
    const SOLFEO: [(&str, i32); 7] = [("sol", 7), ("do", 0), ("re", 2), ("mi", 4), ("fa", 5), ("la", 9), ("si", 11)];
    for (n, s) in SOLFEO {
        if nombre.starts_with(n) {
            return Some((s, n.len()));
        }
    }
    let s = match nombre.chars().next()? {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    };
    Some((s, 1))
}

/// Convierte «la3», «do#4», «sib3», «c4» en número MIDI.
fn altura(texto: &str) -> Option<i32> {
    let t = texto.to_lowercase();
    let (mut semi, usado) = semitono(&t)?;
    let mut resto = &t[usado..];
    if let Some(r) = resto.strip_prefix('#').or_else(|| resto.strip_prefix('♯')) {
        semi += 1;
        resto = r;
    } else if let Some(r) = resto.strip_prefix('b').or_else(|| resto.strip_prefix('♭')) {
        semi -= 1;
        resto = r;
    }
    let octava: i32 = resto.parse().ok()?;
    if !(0..=8).contains(&octava) {
        return None;
    }
    Some(12 * (octava + 1) + semi)
}

fn analizar(partitura: &str) -> Result<Vec<Parte>, String> {
    let mut partes: Vec<Parte> = Vec::new();
    let mut tempo = 100.0f32;
    for (num, linea) in partitura.lines().enumerate() {
        let linea = linea.trim();
        let donde = |m: &str| format!("línea {}: {m}", num + 1);
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        if let Some(v) = linea.strip_prefix("tempo=") {
            tempo = v.trim().parse::<f32>().map_err(|_| donde("el tempo debe ser un número"))?.clamp(20.0, 400.0);
            continue;
        }
        if let Some(opciones) = linea.strip_prefix("[parte]") {
            let mut p = Parte {
                voz: VOCES[0],
                idioma: idiomas::lista()[0],
                ajustes: Ajustes::default(),
                volumen: 0.8,
                pan: 0.0,
                transporte: 0.0,
                coro: 1,
                vibrato: 0.5,
                notas: Vec::new(),
            };
            p.ajustes.fijar(param::FRECUENCIA_MUESTREO, FM_CANTO as i32);
            for op in opciones.split_whitespace() {
                let (k, v) = op.split_once('=').ok_or_else(|| donde("las opciones se escriben clave=valor"))?;
                let n = || v.parse::<f32>().map_err(|_| donde(&format!("«{k}» necesita un número")));
                match k {
                    "voz" => p.voz = *buscar_voz(v).ok_or_else(|| donde(&format!("no existe la voz «{v}»")))?,
                    "idioma" => p.idioma = idiomas::buscar(v).ok_or_else(|| donde(&format!("no existe el idioma «{v}»")))?,
                    "volumen" => p.volumen = (n()? / 100.0).clamp(0.0, 1.5),
                    "pan" => p.pan = (n()? / 100.0).clamp(-1.0, 1.0),
                    "transporte" => p.transporte = n()?.clamp(-36.0, 36.0),
                    "coro" => p.coro = (n()? as usize).clamp(1, 8),
                    "vibrato" => p.vibrato = (n()? / 100.0).clamp(0.0, 1.0),
                    otra => {
                        let info = PARAMETROS.iter().find(|x| x.clave == otra).ok_or_else(|| donde(&format!("opción desconocida «{otra}»")))?;
                        p.ajustes.fijar(info.id, n()? as i32);
                    }
                }
            }
            partes.push(p);
            continue;
        }
        let parte = partes.last_mut().ok_or_else(|| donde("hay notas antes de la primera línea [parte]"))?;
        let fichas: Vec<&str> = linea.split_whitespace().filter(|f| *f != "|").collect();
        let mut k = 0;
        while k < fichas.len() {
            let f = fichas[k];
            let (alt, dur) = f.split_once('/').ok_or_else(|| donde(&format!("«{f}» no es una nota (altura/duración)")))?;
            let tiempos: f32 = dur.parse().map_err(|_| donde(&format!("duración no válida en «{f}»")))?;
            if !(tiempos > 0.0 && tiempos <= 64.0) {
                return Err(donde(&format!("duración fuera de rango en «{f}»")));
            }
            let hz = if matches!(alt, "-" | "s" | "r") {
                0.0
            } else {
                let midi = altura(alt).ok_or_else(|| donde(&format!("altura no válida en «{f}»")))? as f32;
                440.0 * 2f32.powf((midi + parte.transporte - 69.0) / 12.0)
            };
            k += 1;
            let mut silaba = String::from("_");
            if hz > 0.0 && k < fichas.len() && !fichas[k].contains('/') {
                silaba = fichas[k].to_string();
                k += 1;
            }
            parte.notas.push(Nota { hz, tiempos, tempo, silaba });
        }
    }
    if partes.is_empty() {
        return Err("la partitura no tiene ninguna línea [parte]".to_string());
    }
    Ok(partes)
}

/// Reparte los fonemas de una palabra entre sus sílabas cantadas. Devuelve
/// `None` si el número de vocales no coincide con el de sílabas escritas.
fn repartir(segs: &[Seg], silabas: usize) -> Option<Vec<Vec<Seg>>> {
    let nucleos: Vec<usize> = (0..segs.len()).filter(|&i| segs[i].fon.es_vocal()).collect();
    if nucleos.len() != silabas || silabas == 0 {
        return None;
    }
    let mut cortes = vec![0usize];
    for j in 1..silabas {
        let previo = nucleos[j - 1];
        let mut q = nucleos[j];
        // Las deslizadas pegadas a la vocal van con ella («nue», «dia»).
        while q > previo + 1 && segs[q - 1].fon.clase() == Clase::Deslizada {
            q -= 1;
        }
        // Una consonante de ataque.
        if q > previo + 1 {
            q -= 1;
            // Grupo de oclusiva o «f» más líquida: «tra», «pla», «fri».
            let liquida = matches!(segs[q].fon.clase(), Clase::Liquida | Clase::Percusiva);
            let obstruyente = q > previo + 1
                && (segs[q - 1].fon.clase() == Clase::Oclusiva || matches!(segs[q - 1].fon, Fon::F | Fon::Bv | Fon::Dh | Fon::Gh));
            if liquida && obstruyente {
                q -= 1;
            }
        }
        cortes.push(q);
    }
    cortes.push(segs.len());
    Some((0..silabas).map(|j| segs[cortes[j]..cortes[j + 1]].to_vec()).collect())
}

/// Fonemas de cada nota de una parte (vacío en los silencios).
fn fonemas_de_notas(p: &Parte) -> Vec<Vec<Seg>> {
    let limpiar = |t: &str| -> String { t.to_lowercase().chars().filter(|c| c.is_alphabetic() || *c == '\'').collect() };
    let n = p.notas.len();
    let mut out: Vec<Vec<Seg>> = vec![Vec::new(); n];
    let mut vocal_previa: Vec<Seg> = vec![Seg::nuevo(Fon::A)];
    let mut i = 0;
    while i < n {
        let nota = &p.notas[i];
        if nota.hz <= 0.0 {
            i += 1;
            continue;
        }
        if nota.silaba == "_" {
            out[i] = vocal_previa.clone();
            i += 1;
            continue;
        }
        // Reúne las sílabas unidas por guion.
        let mut j = i;
        while j + 1 < n && p.notas[j].silaba.ends_with('-') && p.notas[j + 1].hz > 0.0 && p.notas[j + 1].silaba != "_" {
            j += 1;
        }
        let palabra: String = (i..=j).map(|k| limpiar(&p.notas[k].silaba)).collect();
        let mut segs: Vec<Seg> = Vec::new();
        p.idioma.fonemas(&palabra, &mut segs);
        match repartir(&segs, j - i + 1) {
            Some(trozos) => {
                for (k, t) in trozos.into_iter().enumerate() {
                    out[i + k] = t;
                }
            }
            None => {
                for k in i..=j {
                    let mut v: Vec<Seg> = Vec::new();
                    p.idioma.fonemas(&limpiar(&p.notas[k].silaba), &mut v);
                    out[k] = if v.is_empty() { vocal_previa.clone() } else { v };
                }
            }
        }
        for k in i..=j {
            if let Some(v) = out[k].iter().rev().find(|x| x.fon.es_vocal()) {
                vocal_previa = vec![*v];
            }
        }
        i = j + 1;
    }
    out
}

/// Canta una parte con una desafinación y un desfase dados. Devuelve mono.
fn cantar_parte(p: &Parte, desafinacion: f32, desfase_ms: f32, semilla: usize) -> Vec<f32> {
    let fm_salida = FM_CANTO as f32;
    let fm = FM_BASE as f64;
    let mut sint = Sintetizador::nuevo(FM_CANTO);
    let aj = &p.ajustes;
    let rugosidad = (p.voz.rugosidad + aj.leer(param::ASPEREZA)).clamp(0, 100) as f32 / 100.0;
    sint.fuente = Fuente {
        temblor: (p.voz.temblor * 0.6 + 0.08 * semilla as f32).clamp(0.0, 1.5),
        aspereza: (rugosidad * 0.5).clamp(0.0, 1.0),
        susurro: false,
        afinado: true,
        ..crate::motor::ecualizacion(aj)
    };
    let paso = 22usize;
    let mut pcm: Vec<i16> = Vec::new();
    // Reloj interno, en muestras a la frecuencia del sintetizador.
    let mut hechas = 0usize;
    let mut t_ms = 0f64;
    let mut hz_previo = 0f32;
    let fonemas = fonemas_de_notas(p);
    let mut ultimo = Cuadro::SILENCIO;
    for (indice, nota) in p.notas.iter().enumerate() {
        let dur_ms = 60_000.0 / nota.tempo as f64 * nota.tiempos as f64;
        let fin_ms = t_ms + dur_ms;
        let hasta = (fin_ms * fm / 1000.0) as usize;
        if nota.hz <= 0.0 {
            // Silencio: la voz se apaga en unos milisegundos.
            let mut c = ultimo;
            c.av = 0.0;
            c.af = 0.0;
            c.ah = 0.0;
            while hechas < hasta {
                let n = paso.min(hasta - hechas);
                sint.generar(&c, n, &mut pcm);
                hechas += n;
            }
            hz_previo = 0.0;
            t_ms = fin_ms;
            continue;
        }
        let mut cl = Clausula::nueva(Tonema::Continua);
        cl.rasgos = p.idioma.rasgos();
        cl.segs = fonemas[indice].clone();
        if cl.segs.is_empty() {
            cl.segs.push(Seg::nuevo(Fon::A));
        }
        for s in cl.segs.iter_mut() {
            s.acento = 1;
        }
        let disponible = (hasta.saturating_sub(hechas)) as f32 * 1000.0 / fm as f32;
        cl.canto = Some(Canto {
            hz: nota.hz * 2f32.powf(desafinacion / 1200.0),
            desde_hz: hz_previo * 2f32.powf(desafinacion / 1200.0),
            dur_ms: disponible.max(20.0),
            t0_ms: t_ms as f32,
            vibrato: p.vibrato,
        });
        let mut plan = Plan::nuevo(&cl, &p.voz, aj);
        let mut en_nota = 0usize;
        while hechas < hasta {
            let n = paso.min(hasta - hechas);
            en_nota += n;
            let mut c = plan.cuadro(en_nota as f32 * 1000.0 / fm as f32);
            // La nota siguiente continúa la voz: no se deja apagar al final.
            if c.av <= 0.0 && ultimo.av > 0.0 && en_nota as f32 * 1000.0 / fm as f32 > disponible - 30.0 {
                c.av = ultimo.av;
            }
            ultimo = c;
            sint.generar(&c, n, &mut pcm);
            hechas += n;
        }
        hz_previo = nota.hz;
        t_ms = fin_ms;
    }
    // Cola final.
    let mut c = ultimo;
    c.av = 0.0;
    c.af = 0.0;
    c.ah = 0.0;
    for _ in 0..40 {
        sint.generar(&c, paso, &mut pcm);
    }
    sint.vaciar(&mut pcm);
    let mut salida: Vec<f32> = vec![0.0; (desfase_ms.max(0.0) * fm_salida / 1000.0) as usize];
    salida.extend(pcm.iter().map(|&s| s as f32 / 32768.0));
    salida
}

/// Interpreta la partitura. Devuelve muestras estéreo entrelazadas
/// (izquierda, derecha) a [`FM_CANTO`] Hz, o un mensaje de error.
pub fn interpretar(partitura: &str) -> Result<Vec<i16>, String> {
    let partes = analizar(partitura)?;
    let mut izq: Vec<f32> = Vec::new();
    let mut der: Vec<f32> = Vec::new();
    for p in &partes {
        for k in 0..p.coro {
            // Cada cantante del coro va ligeramente desafinado y desplazado.
            let (desaf, desfase, pan_extra) = if p.coro == 1 {
                (0.0, 0.0, 0.0)
            } else {
                let x = k as f32 / (p.coro - 1) as f32 - 0.5;
                (x * 22.0, (k % 3) as f32 * 9.0, x * 0.5)
            };
            let mono = cantar_parte(p, desaf, desfase, k);
            let pan = (p.pan + pan_extra).clamp(-1.0, 1.0);
            let ang = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
            let g = p.volumen / (p.coro as f32).sqrt();
            let (gi, gd) = (ang.cos() * g, ang.sin() * g);
            if izq.len() < mono.len() {
                izq.resize(mono.len(), 0.0);
                der.resize(mono.len(), 0.0);
            }
            for (n, m) in mono.iter().enumerate() {
                izq[n] += m * gi;
                der[n] += m * gd;
            }
        }
    }
    let pico = izq.iter().chain(der.iter()).fold(0f32, |a, &b| a.max(b.abs()));
    let escala = if pico > 0.0 { (0.92 / pico).min(4.0) } else { 1.0 };
    let mut salida = Vec::with_capacity(izq.len() * 2);
    for n in 0..izq.len() {
        salida.push((izq[n] * escala * 32767.0) as i16);
        salida.push((der[n] * escala * 32767.0) as i16);
    }
    Ok(salida)
}
