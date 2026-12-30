//! De fonemas a parámetros acústicos: duraciones, entonación y articulación.
//!
//! Una cláusula (grupo de fonemas terminado en un signo de puntuación) se
//! convierte en un `Plan`: una pista por parámetro del sintetizador, hecha de
//! tramos rectos entre puntos de quiebre, como en los sintetizadores de
//! reglas clásicos. Cada sonido aporta dos objetivos por formante: el primero
//! se alcanza tras una transición de duración fija y el segundo al terminar
//! el sonido, de modo que el interior absorbe la duración que le toque. Las
//! fuentes (voz, aspiración, fricación) siguen patrones propios de cada
//! clase de sonido: cierre y explosión en las oclusivas, arco en las
//! sibilantes, contactos en las vibrantes, etc.

use crate::fonemas::{datos, por_vocal, Clase, DatosFon, Fon, Seg};
use crate::sintetizador::{Cuadro, NF};
use crate::voces::{param, Ajustes, Voz};

/// Contorno final de la cláusula.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tonema {
    /// Enunciativa: descenso final.
    Punto,
    /// Continuación: ligero ascenso.
    Coma,
    /// Pregunta de sí o no: ascenso final.
    Interrogacion,
    /// Pregunta con palabra interrogativa: descenso.
    InterrogacionParcial,
    /// Exclamación.
    Exclamacion,
    /// Dos puntos o punto y coma: semidescenso.
    DosPuntos,
    /// Puntos suspensivos: suspensión.
    Suspensivos,
    /// Sin frontera prosódica (la frase sigue sin pausa).
    Continua,
}

/// Rasgos fonéticos que dependen del idioma. Cada idioma parte de los
/// valores por omisión (los del español) y cambia lo que necesite.
#[derive(Clone, Copy, Debug)]
pub struct Rasgos {
    /// Oclusivas sordas aspiradas ante vocal tónica (inglés, alemán).
    pub aspirar: bool,
    /// Melodía aprendida del idioma (véase `tonos`).
    pub tonos: Option<&'static crate::tonos::Tonos>,
    /// Sílabas que tiene que haber entre dos acentos de la melodía. En portugués
    /// de Portugal solo destacan de verdad la primera palabra y la última; las
    /// de en medio, de vez en cuando. 0 = todas las que diga la melodía.
    pub sin_acentuar: u8,
    /// Con la melodía de un vecino, cuántos sonidos antes que en él sube el tono en
    /// los acentos anteriores al último.
    pub adelanto: f32,
    /// Con la melodía de un vecino, lo más que baja el tono antes del último acento.
    pub valle: f32,
    /// Ajuste de los datos acústicos de un fonema para este idioma
    /// (objetivos, duraciones, amplitudes). Se aplica sobre la tabla común.
    pub ajuste: Option<fn(Fon, &mut DatosFon)>,
    /// Duración en ms de la vocal de una palabra de una sola sílaba que se
    /// dice sola («web», «build»): recibe los sonidos y el puesto de la vocal.
    /// Donde devuelve algo, vale en lugar de la duración aprendida.
    pub vocal_suelta: Option<fn(&[Seg], usize) -> Option<f32>>,
    /// Duración en ms de la última vocal de la frase cuando es átona y la
    /// cierra una consonante («Alcántar», «túnel»): recibe los sonidos, el
    /// puesto de la vocal y si la frase queda en el aire (coma, pregunta o
    /// puntos suspensivos). Donde devuelve algo, vale en lugar de la aprendida.
    pub vocal_final: Option<fn(&[Seg], usize, bool) -> Option<f32>>,
    /// Lo menos que dura, en ms, la explosión de «p», «t» y «k» por mucha
    /// velocidad que haya. Más breve que un cuadro de la voz (`paso_ms`) puede
    /// caer entre dos y no oírse: «tiene» suena a «iene». 0 = sin mínimo.
    pub explosion_minima: f32,
    /// Nivel más alto de la melodía de una palabra de una sílaba acabada en
    /// vocal que se dice sola («te», «e», «hoy»). 0 = lo que diga `tonos`.
    pub pico_suelto: f32,
    /// Duración de la aspiración tras oclusiva sorda, en ms: ante vocal
    /// tónica (o a principio de palabra) y ante vocal átona.
    pub vot: [f32; 2],
    /// Alargamiento de la vocal tónica final: en sílaba abierta, en
    /// monosílabo trabado y en sílaba trabada de palabra más larga.
    pub final_tonica: [f32; 3],
    /// Lo que se suma a la proporción de una vocal átona final.
    pub final_atona: f32,
    /// Proporción de duración de las vocales: tónica, con acento secundario y átona.
    pub proporcion: [f32; 3],
    /// Alargamiento de la consonante final ante pausa.
    pub final_consonante: f32,
    /// Factor general de duración de vocales y de consonantes.
    pub escala_dur: [f32; 2],
    /// Las oclusivas sordas finales se sueltan con un soplo (inglés): ms del soplo.
    pub soplo_final: f32,
    /// Ese soplo es más flojo y la «t» pierde en él casi todo su chasquido
    /// (español «robot», catalán «nit»).
    pub soplo_suave: bool,
    /// Semivocal tras vocal: proporción de duración (diptongos decrecientes).
    pub deslizada_final: f32,
    /// Soltura de la oclusiva sonora final (inglés «dog»): ms de soplo tras
    /// la explosión; 0 = no hay.
    pub soplo_final_sonora: f32,
    /// Las fricativas sonoras pierden la voz ante pausa (inglés «is», «was»).
    pub ensordecer_final: bool,
    /// Alargamiento de la vocal tónica cuando la sílaba la cierra una
    /// consonante sonora (inglés «big» frente a «bit»). 1 = no hay.
    pub ante_sonora: f32,
    /// Las sibilantes distintas de «s» también suben y bajan de nivel.
    pub arco_sibilantes: bool,
    /// dB que pierde una fricativa ante pausa.
    pub caida_final_fricativa: f32,
    /// Tras pausa, la consonante arranca de una posición neutra y va hacia
    /// la vocal (español). Si es falso, está desde el principio en el lugar
    /// que le corresponde ante esa vocal (italiano, francés).
    pub inicio_neutro: bool,
    /// Duración de la cola con que se apaga la voz al final, en ms.
    pub cola_final: f32,
    /// Colas medidas en la voz de referencia según el último sonido (véase
    /// `colas`). Donde no hay medida valen `cola_final` y los soplos de arriba.
    pub colas: &'static [crate::colas::Cola],
    /// Plantillas acústicas por contexto (véase `plantillas`). Los sonidos
    /// que no tengan plantilla siguen las reglas generales.
    pub plantillas: Option<&'static crate::plantillas::Juego>,
    /// Cómo se elige la plantilla de un sonido. Un idioma pone aquí lo que
    /// quiere que suene mejor que en la voz de referencia (véase `idiomas::en`).
    pub elegir: crate::plantillas::Elegir,
    /// Signos que en la transcripción de este idioma se escriben de otra
    /// manera (véase `idiomas::eu`).
    pub signos: &'static [(&'static str, &'static str)],
    /// Cada cuántos ms cambia de valores la voz con las transiciones clásicas.
    /// La de referencia (Reloq-C recién instalado) los cambia cada 5 en
    /// castellano y catalán, que es el reloj de la voz original, y cada 1 en
    /// los demás idiomas. Gallego y euskera siguen al castellano.
    pub paso_ms: f32,
}

impl Rasgos {
    /// Transcripción fonética de unos segmentos con los signos del idioma.
    pub fn transcripcion(&self, segs: &[Seg]) -> String {
        self.signos.iter().fold(crate::fonemas::transcripcion(segs), |t, (de, a)| t.replace(de, a))
    }
}

impl Default for Rasgos {
    fn default() -> Self {
        Rasgos {
            aspirar: false,
            tonos: None,
            sin_acentuar: 0,
            adelanto: 0.0,
            valle: 0.0,
            ajuste: None,
            vocal_suelta: None,
            vocal_final: None,
            explosion_minima: 0.0,
            pico_suelto: 0.0,
            vot: [45.0, 22.0],
            final_tonica: [1.9, 1.6, 1.1],
            final_atona: 0.3,
            proporcion: [1.0, 0.6, 0.2],
            final_consonante: 1.0,
            escala_dur: [1.0, 1.0],
            soplo_final: 0.0,
            soplo_suave: false,
            deslizada_final: 1.9,
            soplo_final_sonora: 0.0,
            ensordecer_final: false,
            ante_sonora: 1.0,
            arco_sibilantes: true,
            caida_final_fricativa: 8.0,
            inicio_neutro: true,
            cola_final: 60.0,
            colas: &[],
            plantillas: None,
            elegir: crate::plantillas::Juego::elegir,
            signos: &[],
            paso_ms: 5.0,
        }
    }
}

/// Ajustes locales introducidos por órdenes dentro del texto.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub tono: f32,
    pub tempo: f32,
    pub volumen: f32,
}

impl Default for Local {
    fn default() -> Self {
        Local { tono: 1.0, tempo: 1.0, volumen: 1.0 }
    }
}

/// Una cláusula lista para sintetizar.
#[derive(Clone, Debug)]
pub struct Clausula {
    pub segs: Vec<Seg>,
    pub tonema: Tonema,
    /// Pausa posterior en ms a velocidad normal.
    pub pausa_ms: f32,
    /// Marcas de índice: (posición del segmento, número de marca).
    pub marcas: Vec<(usize, i32)>,
    pub local: Local,
    pub rasgos: Rasgos,
    /// Si está presente, la cláusula se canta en una nota.
    pub canto: Option<Canto>,
    /// Matices de la melodía que no caben en el tonema.
    pub matiz: Matiz,
}

/// Matices de la melodía de una cláusula según el texto que la rodea.
#[derive(Clone, Copy, Debug, Default)]
pub struct Matiz {
    /// Va detrás de una coma de la misma oración: arranca más bajo.
    pub sigue: bool,
    /// La coma que la cierra precede a una conjunción («, y», «, pero»): no sube.
    pub coma_debil: bool,
    /// La cierra un punto y coma: semidescenso.
    pub punto_y_coma: bool,
    /// Es un inciso entre paréntesis: acentos rebajados y final suspendido.
    pub inciso: bool,
    /// Pregunta que acaba subiendo aunque el idioma la haga bajar (ajuste «preguntas»).
    pub sube: bool,
    /// Pregunta en un idioma que las hace subir todas (`Idioma::preguntas_suben`): su
    /// melodía es la aprendida para eso, no la que el idioma daría a esa pregunta.
    pub suben: bool,
    /// Va detrás de la pausa breve de una coma o de unos puntos suspensivos:
    /// en inglés la «p», la «t» y la «k» que la abren conservan su cierre.
    pub tras_breve: bool,
    /// Es la última del texto: tras ella la voz calla del todo, aunque el
    /// signo que la cierra sea una coma o unos puntos suspensivos.
    pub ultima: bool,
    /// Es una coletilla pegada a lo anterior: «por favor», «dijo Juan».
    pub coletilla: bool,
    /// Lo que la sigue es una coletilla: «Abre la ventana, por favor.».
    pub ante_coletilla: bool,
    /// La cierra una interrogación o una exclamación tras las que la oración
    /// sigue («¿Vienes? preguntó ella.»): la voz se apaga como ante una coma.
    pub interior: bool,
    /// Aunque la cierra una coma, dura y se apaga como ante un punto: en
    /// francés, la que precede a una coletilla («Merci, monsieur.»).
    pub como_punto: bool,
    /// Lo que la sigue empieza por una palabra átona: «Stop, and go.».
    pub ante_atona: bool,
}

/// Datos de una nota cantada.
#[derive(Clone, Copy, Debug)]
pub struct Canto {
    /// Frecuencia de la nota en Hz.
    pub hz: f32,
    /// Frecuencia de la nota anterior (0 si viene de un silencio).
    pub desde_hz: f32,
    /// Duración total de la nota en ms.
    pub dur_ms: f32,
    /// Instante de comienzo dentro de la canción (para la fase del vibrato).
    pub t0_ms: f32,
    /// Profundidad del vibrato, de 0 a 1.
    pub vibrato: f32,
}

impl Clausula {
    /// Datos acústicos de un fonema, con el ajuste propio del idioma.
    pub fn dato(&self, f: Fon) -> DatosFon {
        let mut d = datos(f);
        if let Some(ajuste) = self.rasgos.ajuste {
            ajuste(f, &mut d);
        }
        d
    }

    pub fn nueva(tonema: Tonema) -> Self {
        Clausula {
            segs: Vec::new(),
            tonema,
            pausa_ms: 0.0,
            marcas: Vec::new(),
            local: Local::default(),
            rasgos: Rasgos::default(),
            canto: None,
            matiz: Matiz::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// Pistas de puntos de quiebre
// ---------------------------------------------------------------------------

/// Una pista: valores unidos por tramos rectos. Dos puntos en el mismo
/// instante forman un salto.
#[derive(Clone, Debug)]
struct Pista {
    p: Vec<(f32, f32)>,
    cur: usize,
}

impl Pista {
    fn nueva(v: f32) -> Pista {
        Pista { p: vec![(0.0, v)], cur: 0 }
    }
    #[inline]
    fn ultimo(&self) -> f32 {
        self.p[self.p.len() - 1].1
    }
    #[inline]
    fn t_ultimo(&self) -> f32 {
        self.p[self.p.len() - 1].0
    }
    /// Tramo recto desde el último punto hasta (t, v).
    fn linea(&mut self, t: f32, v: f32) {
        if self.p.len() == 1 && self.p[0].1.is_nan() {
            // Primer valor de la pista: no hay de dónde venir.
            self.p[0].1 = v;
        }
        let t = t.max(self.t_ultimo());
        self.p.push((t, v));
    }
    /// Mantiene el valor hasta `t`.
    fn mantener(&mut self, t: f32) {
        let u = self.ultimo();
        if t > self.t_ultimo() {
            self.p.push((t, u));
        }
    }
    /// Mantiene el valor hasta `desde` y va en línea recta hasta (t, v).
    fn rampa(&mut self, desde: f32, t: f32, v: f32) {
        if self.p.len() == 1 && self.p[0].1.is_nan() {
            self.p[0].1 = v;
        }
        self.mantener(desde);
        self.linea(t, v);
    }
    /// Mantiene el valor hasta `t` y salta a `v`.
    fn salto(&mut self, t: f32, v: f32) {
        if self.p.len() == 1 && self.p[0].1.is_nan() {
            self.p[0].1 = v;
            return;
        }
        self.mantener(t);
        let t = self.t_ultimo();
        self.p.push((t, v));
    }
    /// Valor en el instante `t`. Debe llamarse con `t` creciente.
    fn valor(&mut self, t: f32) -> f32 {
        let n = self.p.len();
        while self.cur + 1 < n && self.p[self.cur + 1].0 <= t {
            self.cur += 1;
        }
        let (t0, v0) = self.p[self.cur];
        if self.cur + 1 >= n {
            return v0;
        }
        let (t1, v1) = self.p[self.cur + 1];
        if t1 <= t0 {
            v1
        } else {
            v0 + (v1 - v0) * ((t - t0) / (t1 - t0)).clamp(0.0, 1.0)
        }
    }
}

// Índices de las pistas.
const F1: usize = 0;
/// Hasta dónde llegan el cuarto y el quinto formante de una mujer o de un niño.
const TOPE_F4: f32 = 4200.0;
const TOPE_F5: f32 = 4600.0;
const F4: usize = 3;
const F5: usize = 4;
const B1: usize = 5;
const AV: usize = 9;
const AH: usize = 10;
const AF: usize = 11;
const A1: usize = 12;
const AB: usize = 17;
const FNZ: usize = 18;
const TL: usize = 19;
const F0: usize = 20;
/// Ancho del quinto formante, apertura de la glotis y diplofonía.
const B5: usize = 21;
const OQ: usize = 22;
const DI: usize = 23;
/// Realce del ruido de las consonantes.
const RE: usize = 24;
const NPISTAS: usize = 25;

/// Formantes y anchos de banda de reposo.
const F_REPOSO: [f32; 5] = [500.0, 1500.0, 2500.0, 3600.0, 3900.0];
const B_REPOSO: [f32; 4] = [120.0, 100.0, 150.0, 330.0];
/// Apertura de la glotis (% del periodo) de la voz masculina normal.
const OQ_NORMAL: f32 = 56.0;
/// Aspiración que acompaña a la voz en vocales y sonantes.
const AH_VOCAL: f32 = 34.0;

/// Plan acústico de una cláusula.
pub struct Plan {
    pistas: Vec<Pista>,
    /// Marcas: (instante en ms, número).
    pub marcas: Vec<(f32, i32)>,
    pub duracion_ms: f32,
    /// Instante de comienzo de cada segmento, en ms, más el final del
    /// último (diagnóstico: `tiresias-cli --segmentos`).
    pub inicios: Vec<f32>,
    perfil: Perfil,
}

/// Rasgos de la voz ya combinados con los ajustes del usuario.
#[derive(Clone, Copy, Debug)]
struct Perfil {
    genero: u8,
    escala: f32,
    oq: f32,
    /// Tamaño de la cabeza, de 0 a 100.
    cabeza: f32,
    /// Soplo, de 0 a 100.
    soplo: f32,
    /// Atenuación de los agudos en las vocales, en dB.
    fondo: f32,
    di: f32,
    susurro: bool,
    ganancia: f32,
    realce: Realce,
}

/// Lo que el ajuste de claridad suma a las consonantes, en dB: al roce, a las
/// explosiones y a las sonoras (nasales, líquidas y aproximantes).
///
/// Reforzar así las consonantes, y más las explosiones que lo demás, es lo que
/// mejor ayuda a distinguirlas con ruido o a mucha velocidad (Hazan y Simpson,
/// 1996). Por debajo del punto neutro solo se suaviza el ruido.
#[derive(Clone, Copy, Debug)]
struct Realce {
    roce: f32,
    explosion: f32,
    sonora: f32,
}

impl Realce {
    fn nuevo(claridad: f32) -> Realce {
        let k = if claridad > 0.0 { [6.0, 10.0, 3.0] } else { [6.0, 6.0, 0.0] };
        Realce { roce: k[0] * claridad, explosion: k[1] * claridad, sonora: k[2] * claridad }
    }
}

impl Perfil {
    /// Formante `k` de un sonido (F1 es el 0) en el tracto de esta voz. El tamaño de la
    /// cabeza los mueve todos por igual; los de mujer y niño suben además unos más que
    /// otros, y cuanto más altos, más.
    fn formante(&self, k: usize, f: f32) -> f32 {
        // Hasta qué frecuencia vale cada proporción.
        const PRIMERO: [(f32, f32); 4] = [(350.0, 1.07), (500.0, 1.10), (650.0, 1.18), (f32::MAX, 1.25)];
        const SEGUNDO: [(f32, f32); 4] = [(1100.0, 1.07), (1300.0, 1.15), (1700.0, 1.17), (f32::MAX, 1.21)];
        let x = f * self.escala;
        if self.genero == 0 {
            return x;
        }
        let tramo = |t: &[(f32, f32)]| t.iter().find(|(hasta, _)| x <= hasta + 0.5).map_or(x, |(_, por)| x * por);
        match k {
            0 => tramo(&PRIMERO),
            1 => tramo(&SEGUNDO),
            2 => x * 1.19,
            // Los dos últimos suben más en reposo; el tope se lo pone `cuadro`.
            3 if f == F_REPOSO[3] => x * 1.25,
            4 if f == F_REPOSO[4] => x * 1.25,
            _ => x * 1.15,
        }
    }

    fn nuevo(voz: &Voz, aj: &Ajustes, volumen_local: f32) -> Perfil {
        let cabeza = (voz.cabeza + aj.leer(param::CABEZA) - 50).clamp(0, 100) as f32;
        let soplo = (voz.soplo + aj.leer(param::SOPLO)).clamp(0, 100) as f32;
        let rugosidad = (voz.rugosidad + aj.leer(param::ASPEREZA)).clamp(0, 100) as f32;
        let brillo = aj.leer(param::BRILLO) as f32 - 50.0;
        let tension = aj.leer(param::TENSION) as f32 - 50.0;
        let oq_base = match voz.genero {
            0 => OQ_NORMAL,
            _ => 99.0,
        };
        Perfil {
            genero: voz.genero,
            escala: 1.0 + ((50.0 - cabeza) * 0.5).trunc() / 100.0,
            oq: (oq_base - tension * 0.36).clamp(20.0, 99.0),
            soplo,
            fondo: (soplo * 0.35 - brillo * 0.3).clamp(0.0, 35.0),
            cabeza,
            di: (rugosidad * 0.4).clamp(0.0, 60.0),
            susurro: soplo >= 100.0,
            ganancia: (crate::voces::ganancia(aj.leer(param::VOLUMEN)) * volumen_local).clamp(0.0, 2.8),
            realce: Realce::nuevo((aj.leer(param::CLARIDAD) as f32 - 50.0) / 50.0),
        }
    }
}

fn es_nucleo(s: &Seg) -> bool {
    s.fon.es_nucleo()
}

fn consonante_real(c: Clase) -> bool {
    !matches!(c, Clase::Vocal | Clase::Deslizada | Clase::Silencio)
}

fn vocalica(c: Clase) -> bool {
    matches!(c, Clase::Vocal | Clase::Deslizada)
}

/// Duración de la explosión de una oclusiva, en ms.
fn explosion(f: Fon) -> f32 {
    match f {
        Fon::K => 20.0,
        Fon::G => 10.0,
        Fon::B => 14.0,
        Fon::D => 6.0,
        _ => 10.0,
    }
}

/// Plantillas del idioma y contexto de cada segmento de la cláusula.
type Contextos = (&'static crate::plantillas::Juego, Vec<[u8; crate::plantillas::N_CTX]>);

/// Calcula la duración en ms de cada segmento.
fn duraciones(cl: &Clausula, aj: &Ajustes, plantillas: Option<&Contextos>) -> Vec<f32> {
    let n = cl.segs.len();
    if let Some(canto) = cl.canto {
        // Canto: las consonantes duran lo justo y las vocales llenan la nota.
        let mut out: Vec<f32> = cl
            .segs
            .iter()
            .map(|s| if s.fon.es_vocal() { 0.0 } else { cl.dato(s.fon).dur.min(110.0) })
            .collect();
        let vocales = cl.segs.iter().filter(|s| s.fon.es_vocal()).count();
        let mut cons: f32 = out.iter().sum();
        let tope = if vocales > 0 { canto.dur_ms * 0.62 } else { canto.dur_ms };
        if cons > tope && cons > 0.0 {
            let k = tope / cons;
            for x in out.iter_mut() {
                *x *= k;
            }
            cons = tope;
        }
        if vocales > 0 {
            let cada = ((canto.dur_ms - cons) / vocales as f32).max(20.0);
            for (i, s) in cl.segs.iter().enumerate() {
                if s.fon.es_vocal() {
                    out[i] = cada;
                }
            }
        }
        return out;
    }
    let tempo = (aj.tempo() * cl.local.tempo).clamp(0.2, 12.0);
    let enfasis = aj.n(param::ENFASIS) * 2.0; // 1 = neutro
    let claridad = (aj.leer(param::CLARIDAD) as f32 - 50.0) / 50.0;
    let ultimo_nucleo = cl.segs.iter().rposition(es_nucleo);
    let nucleos = cl.segs.iter().filter(|s| es_nucleo(s)).count();
    let frontera = cl.tonema != Tonema::Continua;
    let en_el_aire = !matches!(cl.tonema, Tonema::Punto | Tonema::DosPuntos | Tonema::Exclamacion);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let s = &cl.segs[i];
        let d = cl.dato(s.fon);
        let clase = d.clase;
        // La palabra suelta de una sílaba lleva su propia medida, y se alarga
        // ante una coma o en una pregunta.
        let suelta = (nucleos == 1 && frontera && s.acento == 1)
            .then(|| cl.rasgos.vocal_suelta.and_then(|f| f(&cl.segs, i)))
            .flatten()
            .map(|ms| if en_el_aire { ms * 1.095 } else { ms });
        let ultima = (nucleos > 1 && frontera && s.acento == 0 && ultimo_nucleo == Some(i))
            .then(|| cl.rasgos.vocal_final.and_then(|f| f(&cl.segs, i, en_el_aire)))
            .flatten();
        if let Some(ms) = suelta.or(ultima).or_else(|| plantillas.and_then(|(j, ctx)| j.duracion(s.fon, &ctx[i]))) {
            // Los ajustes del usuario siguen contando.
            let k = match clase {
                Clase::Vocal if s.acento == 1 => 1.0 + (enfasis - 1.0) * 0.4,
                Clase::Vocal | Clase::Deslizada => 1.0,
                _ => 1.0 + 0.15 * claridad,
            };
            // La que abre la voz necesita sitio para su explosión entera.
            let abre = clase == Clase::Oclusiva && !d.sonora && (i == 0 || cl.dato(cl.segs[i - 1].fon).clase == Clase::Silencio);
            let minimo = if abre && cl.rasgos.explosion_minima > 0.0 { cl.rasgos.explosion_minima + 3.0 } else { 4.0 };
            out.push((ms * k / tempo).max(minimo));
            continue;
        }
        // Sin duración aprendida (un sonido de otra lengua): las reglas generales.
        let prev = if i > 0 { Some(cl.dato(cl.segs[i - 1].fon).clase) } else { None };
        let sig = if i + 1 < n { Some(cl.dato(cl.segs[i + 1].fon).clase) } else { None };
        let tras_silencio = matches!(prev, None | Some(Clase::Silencio));
        let ante_silencio = matches!(sig, None | Some(Clase::Silencio));
        if clase == Clase::Silencio {
            let base = if s.fon == Fon::Pau { 70.0 } else { d.dur };
            out.push((base / tempo).max(4.0));
            continue;
        }
        if clase == Clase::Oclusiva && d.sonora && tras_silencio {
            // Ante semivocal («bien», «dueño») no hay explosión: solo la barra de voz.
            let ante_deslizada = sig == Some(Clase::Deslizada) && s.fon == Fon::B;
            let base = match s.fon {
                _ if ante_deslizada => 30.0,
                Fon::B => 45.0,
                Fon::D => 55.0,
                _ => 78.0,
            };
            out.push((base / tempo).max(8.0));
            continue;
        }
        if s.fon == Fon::Jj && tras_silencio {
            out.push((56.0 / tempo).max(8.0));
            continue;
        }
        // Africada sorda tras silencio: un cierre mínimo y el roce.
        if clase == Clase::Africada && !d.sonora && tras_silencio {
            out.push((56.0 / tempo).max(8.0));
            continue;
        }
        // Oclusiva sorda tras silencio: no hay cierre que oír, solo la explosión.
        if clase == Clase::Oclusiva && !d.sonora && tras_silencio {
            out.push(((5.0 + explosion(s.fon)) / tempo).max(4.0));
            continue;
        }
        let final_de_clausula = frontera && ultimo_nucleo.map(|u| i >= u).unwrap_or(false);
        let mut pct;
        if clase == Clase::Vocal {
            let [ton, sec, ato] = cl.rasgos.proporcion;
            pct = match s.acento {
                1 => ton + (enfasis - 1.0) * 0.4,
                2 => sec,
                _ => ato,
            };
            if !s.contenido && s.acento != 1 {
                pct *= 0.8;
            }
            if s.acento == 0 && s.ini_palabra && !final_de_clausula {
                // Vocal átona que abre palabra («es-cribir», «a-dmiten»): muy breve.
                pct -= 0.15;
            }
            if final_de_clausula {
                // Alargamiento ante pausa.
                let trabada = sig.map(consonante_real).unwrap_or(false);
                let ft = cl.rasgos.final_tonica;
                pct = if s.acento == 1 {
                    if !trabada {
                        pct * ft[0]
                    } else if nucleos <= 1 {
                        pct * ft[1]
                    } else {
                        pct * ft[2]
                    }
                } else {
                    pct + cl.rasgos.final_atona
                };
            } else if nucleos <= 1 {
                pct *= 1.5;
            }
            if sig.map(consonante_real).unwrap_or(false) && i + 2 < n && consonante_real(cl.dato(cl.segs[i + 2].fon).clase) {
                // Sílaba trabada por dos consonantes: vocal algo más breve.
                pct *= 0.9;
            }
            if s.nasal {
                pct *= 1.2;
            }
            if cl.rasgos.ante_sonora != 1.0 && s.acento == 1 && i + 1 < n {
                let sd = cl.dato(cl.segs[i + 1].fon);
                let cierra = i + 2 >= n || !cl.segs[i + 2].fon.es_vocal();
                if consonante_real(sd.clase) && sd.sonora && cierra {
                    pct *= cl.rasgos.ante_sonora;
                }
            }
            if s.largo {
                pct *= 1.7;
            }
        } else if clase == Clase::Deslizada {
            pct = 1.0;
            // Semivocal tras vocal (diptongo decreciente): más larga.
            if prev == Some(Clase::Vocal) {
                pct = cl.rasgos.deslizada_final;
            }
        } else {
            pct = 1.0;
            if prev.map(consonante_real).unwrap_or(false) || sig.map(consonante_real).unwrap_or(false) {
                pct *= 0.85;
            }
            // Tras nasal, el cierre de una oclusiva es más breve («cinco», «campo»).
            if clase == Clase::Oclusiva && prev == Some(Clase::Nasal) {
                pct *= 0.72;
            }
            if final_de_clausula && ante_silencio {
                pct *= cl.rasgos.final_consonante
                    * match clase {
                        Clase::Nasal => 1.25,
                        Clase::Percusiva => 2.0,
                        Clase::Aproximante => 1.7,
                        _ => 1.5,
                    };
            }
            if s.largo {
                pct *= if s.fon == Fon::Jj {
                    1.25
                } else if matches!(clase, Clase::Nasal | Clase::Liquida | Clase::Fricativa) {
                    2.0
                } else {
                    1.7
                };
            }
            pct *= 1.0 + 0.15 * claridad;
        }
        // La velocidad escala todo por igual, como en los sintetizadores
        // clásicos: es lo que mantiene las proporciones del habla.
        let escala = cl.rasgos.escala_dur[if matches!(clase, Clase::Vocal | Clase::Deslizada) { 0 } else { 1 }];
        let dur = (d.min + (d.dur - d.min) * pct) * escala / tempo;
        out.push(dur.max(4.0));
    }
    out
}

/// Vocal o semivocal más próxima a `i` en la dirección dada, dentro del
/// mismo grupo (sin cruzar silencios).
fn vocal_vecina(cl: &Clausula, i: usize, adelante: bool) -> Option<usize> {
    let n = cl.segs.len();
    let mut j = i;
    for _ in 0..3 {
        if adelante {
            j += 1;
            if j >= n {
                return None;
            }
        } else {
            if j == 0 {
                return None;
            }
            j -= 1;
        }
        let c = cl.dato(cl.segs[j].fon).clase;
        if vocalica(c) {
            return Some(j);
        }
        if c == Clase::Silencio {
            return None;
        }
    }
    None
}

/// Pone las ganancias del roce de un sonido: de golpe en `desde`, o en rampa
/// hasta `hasta`. Las ramas que el sonido no usa se apagan, para que no se
/// cuele el timbre del ruido anterior (la «c» de «texto» en su «s»).
fn ganancias(p: &mut [Pista], d: &DatosFon, desde: f32, hasta: Option<f32>) {
    for k in 0..=NF {
        let g = if k < NF { d.g[k] } else { d.ab };
        if g > 0.0 || p[A1 + k].ultimo() > 0.0 {
            match hasta {
                Some(t) => p[A1 + k].rampa(desde, t, g.max(0.0)),
                None => p[A1 + k].salto(desde, g.max(0.0)),
            }
        }
    }
}

/// Dibuja en las pistas un sonido con su plantilla (véase `plantillas::val`).
/// `s` y `dur` son el comienzo y la duración en ms; `ktr` acorta los tiempos
/// propios de la plantilla igual que la velocidad acorta el sonido, y `ex_min`
/// es lo menos que dura su explosión, si la tiene.
fn por_plantilla(p: &mut [Pista], h: &crate::plantillas::Plantilla, s: f32, dur: f32, ktr: f32, ex_min: f32, re: Realce, sonante: bool) {
    use crate::plantillas::{val, NADA};
    let v = |k: usize| h[k] as f32;
    let fin = s + dur;
    // Explosión al final del sonido y transición al principio. Si el sonido
    // ha quedado muy breve, ninguna de las dos se come a la otra.
    let ex = (v(val::EX) * ktr).max(ex_min.min(v(val::EX))).min(dur * 0.7);
    let te = fin - ex;
    let tr = (v(val::TR) * ktr).min(dur);

    // --- Formantes, cero nasal y anchos de banda ---
    let mut puntos = [(s + tr, val::FA, val::FNZ); 4];
    let mut n = 1;
    for (t, f, z) in [(val::T1, val::F1M, val::FNZ + 1), (val::T2, val::F2M, val::FNZ + 2)] {
        let x = fin - v(t) * ktr;
        if h[t] > 0 && x > puntos[n - 1].0 + 0.3 {
            puntos[n] = (x, f, z);
            n += 1;
        }
    }
    if fin > puntos[n - 1].0 {
        puntos[n] = (fin, val::FB, val::FNZ + 3);
        n += 1;
    }
    for &(t, f, z) in &puntos[..n] {
        for k in 0..4 {
            p[F1 + k].linea(t, v(f + k));
        }
        if v(z) != 200.0 || p[FNZ].ultimo() != 200.0 {
            if p[FNZ].t_ultimo() < s {
                p[FNZ].mantener(s);
            }
            p[FNZ].linea(t, v(z));
        }
    }
    for k in 0..4 {
        p[B1 + k].rampa(s, s + tr.min(30.0 * ktr), v(val::B + k));
    }
    p[B5].rampa(s, s + tr.min(30.0 * ktr), v(val::B + 4));
    p[F5].rampa(s, s + tr, v(val::F5));

    // --- Curvas por trozos ---
    let trozos = |p: &mut Pista, (de, cuantos): (usize, usize), (desde, hasta): (f32, f32), nivel: &dyn Fn(f32) -> f32| {
        for k in 0..cuantos {
            let j = de + 3 * k;
            let t0 = desde + v(j) * ktr;
            if h[j] >= NADA || t0 >= hasta {
                break;
            }
            let t1 = if k + 1 < cuantos && h[j + 3] < NADA { (desde + v(j + 3) * ktr).min(hasta) } else { hasta };
            let (a, b) = (nivel(v(j + 1)), nivel(v(j + 2)));
            if (a - p.ultimo()).abs() > 0.5 {
                p.salto(t0, a);
            } else {
                p.mantener(t0);
            }
            p.linea(t1, b);
        }
    };
    let igual = |x: f32| x;
    let mas = if sonante { re.sonora } else { 0.0 };
    let voz = |x: f32| if x > 0.0 { x + mas } else { x };
    trozos(&mut p[AV], (val::AV, val::N_AV), (s, te), &voz);
    trozos(&mut p[AH], (val::AH, val::N_AH), (s, te), &igual);
    trozos(&mut p[TL], (val::TL, val::N_TL), (s, te), &igual);
    trozos(&mut p[OQ], (val::OQ, val::N_OQ), (s, fin), &igual);
    trozos(&mut p[DI], (val::DI, val::N_OQ), (s, fin), &igual);

    // --- Roce y explosión ---
    let af0 = p[AF].ultimo();
    trozos(&mut p[AF], (val::AF, val::N_AF), (s, te), &igual);
    // Las ganancias siguen al roce: si el del sonido anterior se va apagando,
    // no cambian hasta que calla.
    let apaga = af0 > 0.0 && v(val::AF + 1) > 0.0 && v(val::AF + 2) <= 0.0;
    let mut tg = if apaga && h[val::AF + 3] < NADA { (s + v(val::AF + 3) * ktr).min(te) } else { (s + tr).min(te) };
    if af0 <= 0.0 {
        // Tras un sonido sin roce entran a la vez que él, aunque los formantes sigan
        // moviéndose: si no, la jota de «Ángel» empieza muda y parece una «k».
        let n = (0..val::N_AF).take_while(|&k| h[val::AF + 3 * k] < NADA).count();
        let tope = (0..n).map(|k| v(val::AF + 3 * k + 1).max(v(val::AF + 3 * k + 2))).fold(0.0, f32::max);
        let llega = (0..n).find_map(|k| {
            let j = val::AF + 3 * k;
            let acaba = if k + 1 < n { s + v(j + 3) * ktr } else { te };
            (v(j + 1) >= tope - 3.0).then_some(s + v(j) * ktr).or((v(j + 2) >= tope - 3.0).then_some(acaba))
        });
        tg = tg.min(llega.unwrap_or(tg));
    }
    for k in 0..6 {
        let g = v(val::GS + k);
        if g != p[A1 + k].ultimo() {
            p[A1 + k].rampa(s, tg, g);
        }
    }
    if ex > 0.0 {
        p[RE].salto(te, re.explosion);
        trozos(&mut p[AF], (val::AFX, val::N_AFX), (te, fin), &igual);
        trozos(&mut p[AV], (val::AVX, val::N_AVX), (te, fin), &igual);
        p[AH].salto(te, 0.0);
        p[TL].salto(te, 0.0);
        for k in 0..6 {
            if v(val::GX + k) != p[A1 + k].ultimo() {
                p[A1 + k].salto(te, v(val::GX + k));
            }
        }
    }
}

/// Objetivo propio de una vocal según su acento.
fn objetivo_vocal(s: &Seg, d: &DatosFon) -> [f32; 3] {
    let mut f = if s.acento >= 1 { d.f } else { d.fa };
    if s.nasal {
        f[0] = (f[0] + 40.0).min(700.0);
    }
    f
}

impl Plan {
    /// Planifica una cláusula completa.
    pub fn nuevo(cl: &Clausula, voz: &Voz, aj: &Ajustes) -> Plan {
        // Una palabra átona dicha sola («con», «por», «el») se pronuncia
        // con acento: no tiene a qué apoyarse.
        let propia;
        let cl = if cl.canto.is_none() && !cl.segs.iter().any(|s| s.acento == 1) && cl.segs.iter().any(es_nucleo) {
            let mut c = cl.clone();
            let palabras = c.segs.iter().filter(|s| s.ini_palabra).count();
            if palabras <= 1 {
                if let Some(k) = c.segs.iter().rposition(es_nucleo) {
                    // En «para», «sobre», «desde» el acento va en la penúltima.
                    let nucleos: Vec<usize> = (0..c.segs.len()).filter(|&i| es_nucleo(&c.segs[i])).collect();
                    let elegido = if nucleos.len() >= 2 && !consonante_real(c.segs[c.segs.len() - 1].fon.clase()) {
                        nucleos[nucleos.len() - 2]
                    } else {
                        k
                    };
                    c.segs[elegido].acento = 1;
                    for s in c.segs.iter_mut() {
                        s.contenido = true;
                    }
                }
            }
            propia = c;
            &propia
        } else {
            cl
        };
        let n = cl.segs.len();
        // Plantillas del idioma para el contexto de cada sonido.
        let plantillas: Option<Contextos> = match cl.rasgos.plantillas {
            Some(j) if cl.canto.is_none() => Some((j, crate::plantillas::contextos(cl))),
            _ => None,
        };
        let durs = duraciones(cl, aj, plantillas.as_ref());
        let perfil = Perfil::nuevo(voz, aj, cl.local.volumen);
        let tempo = if cl.canto.is_some() { 1.0 } else { (aj.tempo() * cl.local.tempo).clamp(0.2, 12.0) };
        // Las transiciones se acortan con la velocidad igual que lo demás.
        let ktr = if tempo > 1.0 { 1.0 / tempo } else { 1.0 };
        let mut p: Vec<Pista> = (0..NPISTAS)
            .map(|k| match k {
                0..=4 => Pista::nueva(f32::NAN),
                5..=8 => Pista::nueva(B_REPOSO[k - B1]),
                FNZ => Pista::nueva(200.0),
                B5 => Pista::nueva(Cuadro::SILENCIO.b[4]),
                OQ => Pista::nueva(OQ_NORMAL),
                _ => Pista::nueva(0.0),
            })
            .collect();
        let mut ini = Vec::with_capacity(n + 1);
        let mut t = 0f32;
        for d in &durs {
            ini.push(t);
            t += d;
        }
        ini.push(t);
        let fin_habla = t;
        // Aspiración pendiente tras una oclusiva aspirada (ms).
        let mut vot = 0f32;

        for i in 0..n {
            let seg = &cl.segs[i];
            let d = cl.dato(seg.fon);
            let s = ini[i];
            let dur = durs[i];
            let fin = s + dur;
            let sonante = matches!(d.clase, Clase::Nasal | Clase::Liquida | Clase::Aproximante);
            if p[RE].ultimo() != perfil.realce.roce {
                p[RE].salto(s, perfil.realce.roce);
            }
            if let Some(h) = plantillas.as_ref().and_then(|(j, ctx)| (cl.rasgos.elegir)(j, seg.fon, &ctx[i])) {
                let ex_min = if d.clase == Clase::Oclusiva && !d.sonora { cl.rasgos.explosion_minima } else { 0.0 };
                por_plantilla(&mut p, &h, s, dur, ktr, ex_min, perfil.realce, sonante);
                vot = 0.0;
                continue;
            }
            let prev_d = if i > 0 { Some(cl.dato(cl.segs[i - 1].fon)) } else { None };
            let sig_d = if i + 1 < n { Some(cl.dato(cl.segs[i + 1].fon)) } else { None };
            let prev_clase = prev_d.map(|x| x.clase);
            let sig_clase = sig_d.map(|x| x.clase);
            let tras_silencio = matches!(prev_clase, None | Some(Clase::Silencio));
            let ante_silencio = matches!(sig_clase, None | Some(Clase::Silencio));
            let sonoro_antes = p[AV].ultimo() > 1.0;
            // Tras nasal la boca ya está cerrada: el cierre empieza enseguida.
            let tras_nasal = prev_clase == Some(Clase::Nasal);

            // --- Formantes y anchos de banda ---
            let mut tr;
            match d.clase {
                Clase::Vocal | Clase::Deslizada => {
                    let propio = objetivo_vocal(seg, &d);
                    let mut a = propio;
                    let mut b = propio;
                    if d.ff[1] > 0.0 && seg.acento >= 1 {
                        b = d.ff;
                    }
                    let anterior = propio[1] > 1650.0;
                    tr = 30.0;
                    if let Some(pd) = prev_d {
                        if consonante_real(pd.clase) && pd.f2v[2] > 0.0 {
                            let k = pd.coart * if anterior { 0.5 } else { 1.0 };
                            a[1] += k * (por_vocal(&pd.f2v, propio[1]) - propio[1]);
                            a[2] += k * 0.4 * (por_vocal(&pd.f3v, propio[1]) - propio[2]);
                            tr = pd.trs;
                        } else if vocalica(pd.clase) {
                            // Diptongo o hiato: deslizamiento amplio.
                            tr = if d.clase == Clase::Deslizada { 75.0 } else { 45.0 };
                        }
                    }
                    if d.clase == Clase::Deslizada && !vocalica(prev_clase.unwrap_or(Clase::Silencio)) {
                        tr = d.tr;
                    }
                    if let Some(sd) = sig_d {
                        if consonante_real(sd.clase) && sd.f2v[2] > 0.0 {
                            let k = sd.coart * if anterior { 0.5 } else { 1.0 };
                            b[1] += k * (por_vocal(&sd.f2v, propio[1]) - propio[1]);
                            b[2] += k * 0.4 * (por_vocal(&sd.f3v, propio[1]) - propio[2]);
                        }
                    }
                    if let Some(c) = cl.canto {
                        // Al cantar agudo, el primer formante sube con la nota.
                        if d.clase == Clase::Vocal && a[0] < c.hz * 1.04 {
                            a[0] = (c.hz * 1.04).min(950.0);
                            b[0] = a[0];
                        }
                    }
                    tr = (tr * ktr).min(dur * 0.75);
                    for k in 0..3 {
                        p[F1 + k].linea(s + tr, a[k]);
                        p[F1 + k].linea(fin, b[k]);
                    }
                    p[F4].rampa(s, s + tr, if d.f4 > 0.0 { d.f4 } else { F_REPOSO[3] });
                    p[F5].rampa(s, s + tr, if d.f5 > 0.0 { d.f5 } else { F_REPOSO[4] });
                    for k in 0..4 {
                        let mut bw = if d.b[k] > 0.0 { d.b[k] } else { B_REPOSO[k] };
                        if seg.nasal && k == 0 {
                            bw += 60.0;
                        }
                        p[B1 + k].rampa(s, s + tr, bw);
                    }
                    if seg.nasal {
                        p[FNZ].rampa(s, s + tr, 400.0);
                        p[FNZ].mantener(fin);
                        p[FNZ].linea(fin + 40.0, 200.0);
                    }
                }
                Clase::Silencio => {
                    tr = 0.0;
                }
                _ => {
                    let va = vocal_vecina(cl, i, false);
                    let vs = vocal_vecina(cl, i, true);
                    let f2_de = |j: usize| objetivo_vocal(&cl.segs[j], &cl.dato(cl.segs[j].fon))[1];
                    // Sin vocal delante, la consonante arranca de una posición
                    // neutra (más cerrada en las labiales) y va hacia la vocal.
                    let neutra = if d.f2v[2] > 0.0 && d.f2v[2] < 1100.0 { 800.0 } else { 1375.0 };
                    let mut f2a = va.map(f2_de).unwrap_or(if vs.is_some() && tras_silencio && cl.rasgos.inicio_neutro {
                        neutra
                    } else {
                        vs.map(f2_de).unwrap_or(1375.0)
                    });
                    if va.is_none() && !tras_silencio {
                        f2a = vs.map(f2_de).unwrap_or(1375.0);
                    }
                    let mut f2b = vs.or(va).map(f2_de).unwrap_or(1375.0);
                    if matches!(seg.fon, Fon::Dh | Fon::L | Fon::Ly | Fon::Lv) {
                        // Estas consonantes no cruzan de un lugar a otro: se
                        // quedan a medio camino entre las dos vocales.
                        let medio = 0.5 * (f2a + f2b);
                        f2a = medio;
                        f2b = medio;
                    }
                    tr = (d.tr * ktr).min(dur * 0.6);
                    if tras_silencio {
                        tr = tr.min(5.0);
                    }
                    let rotica = matches!(d.clase, Clase::Percusiva | Clase::Vibrante);
                    let tras_rotica = matches!(prev_clase, Some(Clase::Percusiva));
                    let prev_cons = prev_clase.map(consonante_real).unwrap_or(false);
                    let sig_cons = sig_d.filter(|x| consonante_real(x.clase));
                    if tras_rotica && !rotica {
                        tr = tr.min(10.0 * ktr.max(0.3));
                    }
                    if d.clase == Clase::Percusiva && prev_cons {
                        // Erre tras consonante («tren»): toda ella es transición.
                        tr = dur;
                    }
                    // Erre en coda ante consonante: termina camino de esa consonante.
                    let coda = if d.clase == Clase::Percusiva && !prev_cons { sig_cons } else { None };
                    if rotica {
                        // El primer formante de la erre sigue al de la vocal vecina.
                        let f1_de = |j: usize| objetivo_vocal(&cl.segs[j], &cl.dato(cl.segs[j].fon))[0];
                        let f1v = if coda.is_some() { va.or(vs) } else { vs.or(va) }.map(f1_de).unwrap_or(600.0);
                        let f1r = (0.62 * f1v + 130.0).clamp(300.0, 550.0);
                        p[F1].linea(s + tr, f1r);
                        match coda {
                            Some(c) if c.f1[0] > 0.0 => p[F1].linea(fin, c.f1[0]),
                            _ => p[F1].linea(fin, f1r),
                        }
                    } else {
                        if d.f1[0] > 0.0 {
                            p[F1].linea(s + tr, d.f1[0]);
                        }
                        if d.f1[1] > 0.0 {
                            p[F1].linea(fin, d.f1[1]);
                        }
                    }
                    if d.f2v[2] > 0.0 {
                        let (r2, r3) = if rotica && ante_silencio {
                            // Ante pausa la erre acaba en posición neutra.
                            (por_vocal(&d.f2v, 1375.0), por_vocal(&d.f3v, 1375.0))
                        } else {
                            (por_vocal(&d.f2v, f2b), por_vocal(&d.f3v, f2b))
                        };
                        p[F1 + 1].linea(s + tr, por_vocal(&d.f2v, f2a));
                        if !rotica {
                            p[F1 + 2].linea(s + tr, por_vocal(&d.f3v, f2a));
                        }
                        match coda {
                            Some(c) if c.f2v[2] > 0.0 => {
                                let c2 = por_vocal(&c.f2v, f2b);
                                let c3 = por_vocal(&c.f3v, f2b);
                                p[F1 + 1].linea(fin, r2 + 0.43 * (c2 - r2));
                                p[F1 + 2].linea(fin, r3 + 0.8 * (c3 - r3));
                            }
                            _ => {
                                p[F1 + 1].linea(fin, r2);
                                p[F1 + 2].linea(fin, r3);
                            }
                        }
                    }
                    if rotica {
                        // El cuarto formante baja durante la erre.
                        let f4b = if f2b < 1100.0 { 2300.0 } else { 2450.0 };
                        if d.clase == Clase::Percusiva && prev_cons {
                            p[F4].rampa(s, fin, f4b);
                        } else {
                            p[F4].rampa(s, s + tr, f4b + 200.0);
                            p[F4].linea(fin, if coda.is_some() { F_REPOSO[3] } else { f4b });
                        }
                    } else {
                        p[F4].rampa(s, s + tr, if d.f4 > 0.0 { d.f4 } else { F_REPOSO[3] });
                    }
                    p[F5].rampa(s, s + tr, if d.f5 > 0.0 { d.f5 } else { F_REPOSO[4] });
                    for k in 0..4 {
                        p[B1 + k].rampa(s, s + tr.min(25.0), if d.b[k] > 0.0 { d.b[k] } else { B_REPOSO[k] });
                    }
                }
            }

            // Restos de fricación del sonido anterior que este no continúa.
            let propia_fric = d.af > 0.0 && !matches!(d.clase, Clase::Oclusiva | Clase::Africada);
            if !propia_fric && p[AF].ultimo() > 0.0 {
                let cola = match d.clase {
                    Clase::Vocal | Clase::Deslizada => tr.max(10.0),
                    Clase::Silencio => 30.0f32.min(dur),
                    _ => 10.0f32.min(dur),
                };
                p[AF].rampa(s, s + cola, 0.0);
                for k in A1..=AB {
                    if p[k].ultimo() > 0.0 {
                        p[k].rampa(s, s + cola, 0.0);
                    }
                }
            }

            // --- Fuentes ---
            match d.clase {
                Clase::Vocal | Clase::Deslizada => {
                    let mut base = d.av - if seg.acento == 0 && d.clase == Clase::Vocal { 3.0 } else { 0.0 };
                    if cl.canto.is_some() {
                        base += 2.0;
                    }
                    if vot > 0.0 {
                        // Aspiración tras oclusiva: el tracto ya es el de la
                        // vocal, pero todavía no hay voz.
                        let v = if d.clase == Clase::Deslizada { dur * 0.9 } else { (vot * ktr).min(dur * 0.5) };
                        p[AH].salto(s, 49.0);
                        p[AH].mantener(s + v);
                        p[AV].mantener(s + v);
                        p[AV].rampa(s + v, s + v + 6.0 * ktr, base);
                        p[AH].rampa(s + v, s + v + 6.0 * ktr, AH_VOCAL);
                        vot = 0.0;
                    } else if sonoro_antes {
                        p[AV].salto(s + 1.0, base);
                        p[AH].salto(s + 1.0, AH_VOCAL);
                    } else {
                        p[AV].mantener(s);
                        p[AV].linea(s + 6.0 * ktr.max(0.5), base);
                        p[AH].mantener(s);
                        p[AH].linea(s + 6.0 * ktr.max(0.5), AH_VOCAL);
                    }
                    p[AV].linea(fin, base - 2.0);
                    p[AH].mantener(fin);
                    if p[TL].ultimo() > 0.0 {
                        p[TL].salto(s + 1.0, 0.0);
                    }
                }
                Clase::Oclusiva
                    if !d.sonora
                        && !tras_silencio
                        && if cl.rasgos.aspirar {
                            matches!(sig_clase, Some(Clase::Oclusiva | Clase::Africada))
                        } else {
                            matches!(sig_clase, Some(Clase::Oclusiva | Clase::Fricativa | Clase::Africada | Clase::Nasal))
                        } =>
                {
                    // En coda ante otra consonante («acto», «apto») no llega
                    // a explotar: queda un roce débil en su lugar.
                    let cierre = s + if tras_nasal { 1.0 } else { tr };
                    p[AV].salto(cierre, 0.0);
                    p[AH].salto(cierre, 0.0);
                    p[TL].salto(cierre, 0.0);
                    p[AF].rampa(s, cierre, d.af - 14.0);
                    p[AF].mantener(fin);
                    ganancias(&mut p, &d, s, Some(cierre));
                }
                Clase::Oclusiva if !d.sonora => {
                    let cierre = s + if tras_nasal { 1.0 } else { tr };
                    p[AV].salto(cierre, 0.0);
                    p[AH].salto(cierre, 0.0);
                    p[TL].salto(cierre, 0.0);
                    let ex = (explosion(seg.fon) * ktr).max(3.0).min(dur * 0.5);
                    let b0 = fin - ex;
                    p[RE].salto(b0, perfil.realce.explosion);
                    p[AF].salto(b0, d.af);
                    p[AF].linea(fin, d.af - if seg.fon == Fon::K { 10.0 } else { 0.0 });
                    ganancias(&mut p, &d, b0, None);
                    if cl.rasgos.aspirar && matches!(sig_clase, Some(Clase::Vocal | Clase::Deslizada | Clase::Liquida)) {
                        let tras_s = i > 0 && cl.segs[i - 1].fon == Fon::S;
                        if !tras_s {
                            vot = if cl.segs[i + 1].acento == 1 || seg.ini_palabra { cl.rasgos.vot[0] } else { cl.rasgos.vot[1] };
                        }
                    }
                }
                Clase::Oclusiva => {
                    // Sonora: barra de sonoridad durante el cierre y explosión débil.
                    let cierre = if sonoro_antes { s + tr } else { s + 1.0 };
                    p[AV].salto(cierre, d.av);
                    p[AH].salto(cierre, 0.0);
                    p[TL].salto(cierre, d.tl);
                    if tras_silencio && sig_clase == Some(Clase::Deslizada) && seg.fon == Fon::B {
                        p[AV].mantener(fin);
                        continue;
                    }
                    let ex = (explosion(seg.fon) * ktr).max(3.0).min(dur * 0.4);
                    let b0 = fin - ex;
                    p[AV].salto(b0, 0.0);
                    p[TL].salto(b0, 0.0);
                    p[RE].salto(b0, perfil.realce.explosion);
                    p[AF].salto(b0, d.af);
                    ganancias(&mut p, &d, b0, None);
                }
                Clase::Africada => {
                    let cierre = s + if tras_nasal { 1.0 } else { tr };
                    if d.sonora {
                        p[AV].salto(cierre, d.av);
                        p[TL].salto(cierre, d.tl);
                    } else {
                        p[AV].salto(cierre, 0.0);
                    }
                    p[AH].salto(cierre, 0.0);
                    let b0 = if tras_silencio { s + tr } else { s + tr + (dur - tr) * 0.42 };
                    let medio = b0 + (fin - b0) * 0.5;
                    p[AF].salto(b0, d.af - 4.0);
                    p[AF].linea(medio, d.af + 2.0);
                    p[AF].linea(fin, d.af - 8.0);
                    ganancias(&mut p, &d, b0, None);
                    if d.sonora {
                        p[TL].salto(b0, 12.0);
                    }
                }
                Clase::Fricativa => {
                    let ini_ruido = s + tr;
                    if seg.fon == Fon::H {
                        // Aspiración: el tracto es el de la vocal vecina.
                        p[AV].salto(s + tr.min(5.0), 0.0);
                        p[AH].salto(s + tr.min(5.0), 52.0);
                        p[AH].mantener(fin);
                    } else {
                        if d.sonora && ante_silencio && cl.rasgos.ensordecer_final {
                            // Ante pausa pierde la voz: queda solo el roce.
                            p[AV].mantener(ini_ruido);
                            p[AV].linea((ini_ruido + 40.0 * ktr).min(fin), 0.0);
                        } else if d.sonora {
                            p[AV].mantener(ini_ruido);
                            p[AV].linea(ini_ruido + 10.0, d.av);
                            p[TL].salto(ini_ruido, d.tl);
                        } else {
                            p[AV].salto(ini_ruido, 0.0);
                        }
                        p[AH].salto(ini_ruido, 0.0);
                        let sibilante = seg.fon == Fon::S || (cl.rasgos.arco_sibilantes && matches!(seg.fon, Fon::Z | Fon::Sh | Fon::Zh));
                        let mut nivel = d.af;
                        if ante_silencio {
                            nivel -= cl.rasgos.caida_final_fricativa;
                        }
                        if sibilante {
                            p[AF].rampa(s, ini_ruido, nivel - 7.0);
                            p[AF].linea(ini_ruido + (fin - ini_ruido) * 0.5, nivel + 3.0);
                            p[AF].linea(fin, nivel - 7.0);
                        } else {
                            p[AF].rampa(s, ini_ruido, nivel);
                            p[AF].mantener(fin);
                        }
                        ganancias(&mut p, &d, s, Some(ini_ruido));
                    }
                }
                Clase::Aproximante if seg.fon == Fon::Jj && (seg.largo || tras_silencio || matches!(prev_clase, Some(Clase::Nasal)) || matches!(cl.segs[i - 1].fon, Fon::L)) => {
                    // «y» y «ll» tras pausa, nasal o ele: se refuerzan hasta
                    // casi una africada, con cierre sonoro y soltura.
                    let cierre = if sonoro_antes { s + tr.min(dur * 0.3) } else { s + 1.0 };
                    p[AV].salto(cierre, 45.0);
                    p[AH].salto(cierre, 0.0);
                    p[TL].salto(cierre, 35.0);
                    let b0 = fin - (20.0 * ktr).max(5.0).min(dur * 0.45);
                    p[AV].salto(b0, 0.0);
                    p[TL].salto(b0, 0.0);
                    p[AF].salto(b0, 63.0);
                    p[AF].linea(fin, 50.0);
                    p[A1 + 3].salto(b0, 46.0);
                    p[AB].salto(b0, 53.0);
                }
                Clase::Aproximante
                    if matches!(seg.fon, Fon::Bv | Fon::Dh | Fon::Gh)
                        && matches!(sig_clase, Some(Clase::Nasal | Clase::Oclusiva | Clase::Africada)) =>
                {
                    // Ante nasal u oclusiva («admiten», «obtener») es un cierre
                    // sonoro sin soltura ni roce.
                    let ini_c = s + tr;
                    if sonoro_antes {
                        p[AV].mantener(ini_c);
                    }
                    p[AV].salto(ini_c, d.av + 3.0);
                    p[AV].mantener(fin);
                    p[AH].salto(ini_c, 0.0);
                    p[TL].salto(ini_c, 35.0);
                    p[F1].linea(fin, 200.0);
                }
                Clase::Aproximante => {
                    let ini_c = s + tr;
                    if sonoro_antes {
                        p[AV].mantener(ini_c);
                    } else {
                        p[AV].salto(s + 1.0, d.av);
                    }
                    p[AV].linea(ini_c + (fin - ini_c) * 0.4, d.av);
                    if ante_silencio && seg.fon == Fon::Dh {
                        // «-d» final: se desvanece.
                        p[AV].linea(fin, 2.0);
                    } else {
                        p[AV].mantener(fin);
                    }
                    if seg.fon != Fon::Jj {
                        p[AH].salto(ini_c, 0.0);
                    }
                    if d.tl > 0.0 {
                        p[TL].salto(ini_c, d.tl);
                    }
                    if d.af > 0.0 {
                        // Tras pausa o nasal el roce es más firme.
                        let mas = if tras_silencio { 4.0 } else { 0.0 };
                        p[AF].rampa(s, ini_c, d.af + mas);
                        p[AF].mantener(fin);
                        ganancias(&mut p, &d, s, Some(ini_c));
                    }
                }
                Clase::Nasal => {
                    let ini_c = s + tr;
                    if sonoro_antes {
                        p[AV].mantener(ini_c);
                    } else {
                        p[AV].salto(s + 1.0, d.av);
                    }
                    if ante_silencio {
                        p[AV].linea((fin - 10.0).max(ini_c), d.av - 6.0);
                        p[AV].linea(fin, 0.0);
                    } else {
                        p[AV].linea(fin, d.av);
                    }
                    p[AH].salto(ini_c, 0.0);
                    if d.tl > 0.0 {
                        p[TL].salto(ini_c, d.tl);
                    }
                    let pico = s + (d.tnz * ktr).min(dur);
                    p[FNZ].rampa(s, pico, d.fnz);
                    p[FNZ].linea(pico + 55.0 * ktr, 200.0);
                }
                Clase::Liquida => {
                    let ini_c = s + tr;
                    if vot > 0.0 {
                        // Tras oclusiva aspirada la líquida empieza ensordecida.
                        let v = (vot * ktr).min(dur * 0.6);
                        p[AH].salto(s, 49.0);
                        p[AH].mantener(s + v);
                        p[AV].mantener(s + v);
                        p[AV].linea(s + v + 6.0 * ktr, d.av);
                        p[AH].linea(s + v + 6.0 * ktr, AH_VOCAL);
                        vot = 0.0;
                    } else if sonoro_antes {
                        p[AV].salto(ini_c, d.av);
                    } else {
                        p[AV].salto(s + 1.0, d.av);
                        p[AH].salto(s + 1.0, AH_VOCAL);
                    }
                    p[AV].mantener(fin);
                }
                Clase::Percusiva => {
                    let tras_cons = prev_clase.map(consonante_real).unwrap_or(false);
                    let ante_cons = sig_clase.map(consonante_real).unwrap_or(false);
                    if tras_cons || tras_silencio {
                        // Tras consonante: elemento vocálico de apoyo y contacto.
                        p[AV].mantener(s);
                        p[AV].linea(s + 10.0f32.min(dur * 0.3), 50.0);
                        let c = s + dur * 0.72;
                        p[AV].salto(c, 40.0);
                        p[AH].salto(c, 20.0);
                    } else if ante_cons && sig_d.map(|x| x.sonora).unwrap_or(false) {
                        // En coda ante consonante sonora: un contacto breve.
                        let c0 = s + tr;
                        p[AV].salto(c0, 40.0);
                        p[AH].salto(c0, 30.0);
                        let c1 = (c0 + 20.0 * ktr.max(0.4)).min(fin);
                        p[AV].salto(c1, 50.0);
                        p[AH].salto(c1, 0.0);
                    } else if ante_cons || ante_silencio {
                        // En coda: contacto y soltura con algo de roce.
                        let c0 = s + tr;
                        let c1 = (c0 + 16.0 * ktr.max(0.4)).min(fin);
                        if ante_silencio {
                            // Final: contacto, soltura soplada y desvanecimiento.
                            p[AV].salto(c0, 20.0);
                            p[AH].salto(c0, 25.0);
                            p[AV].salto(c1, 35.0);
                            p[AH].salto(c1, 45.0);
                            let c2 = (c1 + 10.0 * ktr.max(0.4)).min(fin);
                            p[AV].mantener(c2);
                            p[AH].mantener(c2);
                            p[AV].linea(fin, 5.0);
                            p[AH].linea(fin, 35.0);
                        } else {
                            // Ante consonante sorda: contacto y soltura con roce.
                            p[AV].salto(c0, 20.0);
                            p[AH].salto(c0, 0.0);
                            p[AV].salto(c1, 40.0);
                            p[AF].salto(c1, 55.0);
                            p[A1 + 2].rampa(s, c1, 65.0);
                            p[A1 + 3].rampa(s, c1, 45.0);
                        }
                    } else {
                        let c = s + tr;
                        p[AV].salto(c, d.av);
                        p[AH].salto(c, 20.0);
                    }
                }
                Clase::Vibrante => {
                    let c = if sonoro_antes { s + tr } else { s + 1.0 };
                    let resto = fin - c;
                    // Contactos de unos 20 ms separados por aperturas.
                    let mut fases = (resto / (20.0 * ktr).max(6.0)).round() as usize;
                    if fases < 3 {
                        fases = 3;
                    }
                    if fases % 2 == 0 {
                        fases -= 1;
                    }
                    let paso = resto / fases as f32;
                    for k in 0..fases {
                        let t0 = c + paso * k as f32;
                        if k % 2 == 0 {
                            p[AV].salto(t0, d.av);
                            p[AH].salto(t0, 20.0);
                        } else {
                            p[AV].salto(t0, 50.0);
                            p[AH].salto(t0, 0.0);
                        }
                    }
                }
                Clase::Silencio => {
                    if seg.fon == Fon::Glo {
                        p[AV].salto(s, 0.0);
                        p[AH].salto(s, 0.0);
                    } else {
                        if sonoro_antes {
                            let cola = 60.0f32.min(dur);
                            p[AH].salto(s, 35.0);
                            p[AV].linea(s + cola, 0.0);
                            p[AH].salto(s + cola, 0.0);
                        } else {
                            p[AV].salto(s, 0.0);
                            p[AH].salto(s, 0.0);
                        }
                        p[TL].salto(s, 0.0);
                    }
                }
            }
        }

        // Soltura final: la voz se apaga en unos milisegundos. Cuántos, lo
        // dice la medida de la voz de referencia para ese sonido, si la hay.
        let mut total = fin_habla;
        let cierre = match cl.tonema {
            _ if cl.matiz.como_punto => Tonema::Punto,
            _ if cl.matiz.interior => Tonema::Coma,
            t => t,
        };
        let medida = match (cl.segs.last(), crate::colas::signo(cierre, cl.matiz.punto_y_coma, cl.matiz.ultima)) {
            (Some(u), Some(signo)) if cl.canto.is_none() && !cl.rasgos.colas.is_empty() => {
                let previo = n.checked_sub(2).map(|k| cl.segs[k].fon);
                let nasal = (u.nasal && u.fon.es_vocal()).then(|| crate::colas::nasal(cl.rasgos.colas, signo)).flatten();
                let atona = cl.matiz.ante_atona.then(|| crate::colas::ante_atona(cl.rasgos.colas, u.fon, u.largo, signo)).flatten();
                nasal.or(atona).or_else(|| crate::colas::buscar(cl.rasgos.colas, u.fon, u.largo, signo, previo, |f| cl.dato(f).clase))
            }
            _ => None,
        };
        // Una oclusiva sonora con cola larga se suelta con voz, aunque el
        // idioma no lo pida para las demás: «la robe».
        let suelta_sonora = cl.rasgos.soplo_final_sonora > 0.0 || medida.is_some_and(|m| m > 45.0);
        if suelta_sonora && n > 0 && cl.canto.is_none() {
            let ultimo = cl.dato(cl.segs[n - 1].fon);
            if ultimo.clase == Clase::Oclusiva && ultimo.sonora {
                // «dog», «red»: tras la explosión, un resto de voz y soplo.
                let fin_soplo = fin_habla + medida.unwrap_or(cl.rasgos.soplo_final_sonora) * ktr;
                p[AV].salto(fin_habla, 35.0);
                p[AV].mantener(fin_habla + 30.0 * ktr);
                p[AV].salto(fin_habla + 30.0 * ktr, 0.0);
                p[AH].salto(fin_habla, 38.0);
                p[AH].mantener(fin_soplo);
                p[AH].salto(fin_soplo, 0.0);
                p[AF].rampa(fin_habla, fin_soplo, 0.0);
                for k in A1..=AB {
                    if p[k].ultimo() > 0.0 {
                        p[k].rampa(fin_habla, fin_soplo, 0.0);
                    }
                }
                total = fin_soplo + 3.0;
            }
        }
        if cl.rasgos.soplo_final > 0.0 && n > 0 && cl.canto.is_none() {
            let ultimo = cl.dato(cl.segs[n - 1].fon);
            if ultimo.clase == Clase::Oclusiva && !ultimo.sonora {
                // La oclusiva final se suelta con un soplo breve.
                let fin_soplo = fin_habla + medida.unwrap_or(cl.rasgos.soplo_final) * ktr;
                p[AH].salto(fin_habla, if cl.rasgos.soplo_suave { 40.0 } else { 50.0 });
                p[AH].mantener(fin_soplo);
                p[AH].salto(fin_soplo, 0.0);
                p[AF].rampa(fin_habla, fin_soplo, 0.0);
                if cl.rasgos.soplo_suave && cl.segs[n - 1].fon == Fon::T {
                    for (k, nivel) in [(A1 + 2, 0.0), (A1 + 3, 46.0), (A1 + 4, 47.0)] {
                        if p[k].ultimo() > nivel {
                            p[k].salto(fin_habla, nivel);
                        }
                    }
                }
                for k in A1..=AB {
                    if p[k].ultimo() > 0.0 {
                        p[k].rampa(fin_habla, fin_soplo, 0.0);
                    }
                }
                total = fin_soplo + 3.0;
            }
        }
        if n > 0 {
            // La cola
            // depende de en qué acaba la cláusula y se acorta con la
            // velocidad igual que todo lo demás: 60 ms tras vocal ante
            // punto, 30 ante coma (la vocal se sostiene más y se corta
            // antes), 45 tras erre y 30 tras las demás consonantes.
            let hablada = cl.canto.is_none();
            let cola_voz = if cl.canto.is_some() {
                25.0
            } else if let Some(ms) = medida {
                (ms * ktr).max(3.0)
            } else if hablada {
                let base = match cl.dato(cl.segs[n - 1].fon).clase {
                    Clase::Vocal | Clase::Deslizada => {
                        if matches!(cl.tonema, Tonema::Coma | Tonema::Suspensivos) {
                            cl.rasgos.cola_final * 0.5
                        } else {
                            cl.rasgos.cola_final
                        }
                    }
                    Clase::Percusiva | Clase::Vibrante => 45.0,
                    _ => 30.0,
                };
                (base * ktr).max(3.0)
            } else {
                (cl.rasgos.cola_final * ktr).max(20.0)
            };
            let cola_ruido = match medida {
                Some(ms) => (ms * ktr).max(3.0),
                None if hablada => (30.0 * ktr).max(3.0),
                None => 30.0,
            };
            if p[AV].ultimo() > 1.0 {
                p[AH].salto(fin_habla, 35.0);
                p[AV].rampa(fin_habla, fin_habla + cola_voz, 0.0);
                p[AH].salto(fin_habla + cola_voz, 0.0);
                total = fin_habla + cola_voz + 3.0;
            } else if p[AH].ultimo() > 0.0 {
                p[AH].rampa(fin_habla, fin_habla + cola_ruido, 0.0);
                total = fin_habla + cola_ruido + 3.0;
            } else if cl.dato(cl.segs[n - 1].fon).clase == Clase::Nasal && cl.canto.is_none() {
                // Tras una nasal final queda un soplo breve al abrir la boca.
                let cola = if hablada || medida.is_some() { cola_ruido } else { (30.0 * ktr).max(10.0) };
                p[AH].salto(fin_habla, 38.0);
                p[AH].mantener(fin_habla + cola);
                p[AH].salto(fin_habla + cola, 0.0);
                total = fin_habla + cola + 3.0;
            }
            if p[AF].ultimo() > 0.0 {
                p[AF].rampa(fin_habla, fin_habla + cola_ruido, 0.0);
                for k in A1..=AB {
                    if p[k].ultimo() > 0.0 {
                        p[k].rampa(fin_habla, fin_habla + cola_ruido, 0.0);
                    }
                }
                total = total.max(fin_habla + cola_ruido + 3.0);
            }
        }
        // Las pistas de formantes que nadie tocó quedan en reposo.
        for k in 0..5 {
            if p[k].p[0].1.is_nan() {
                p[k].p[0].1 = F_REPOSO[k];
            }
        }

        // El tamaño del tracto cambia los objetivos de cada sonido, no el camino entre ellos.
        for k in 0..NF {
            for punto in p[F1 + k].p.iter_mut() {
                punto.1 = perfil.formante(k, punto.1);
            }
        }

        // Entonación.
        for (t, hz) in curva_f0(cl, voz, aj, &ini, total) {
            if p[F0].p.len() == 1 && p[F0].p[0].1 == 0.0 {
                p[F0].p[0] = (0.0, hz);
            }
            p[F0].linea(t, hz);
        }
        // Microprosodia: tras una consonante sorda el tono arranca algo más alto.
        let marcas = cl.marcas.iter().map(|&(pos, m)| (ini[pos.min(n)], m)).collect();
        Plan { pistas: p, marcas, duracion_ms: total, inicios: ini, perfil }
    }

    /// Evalúa el plan en el instante `t` (ms). Debe llamarse con `t` creciente.
    pub fn cuadro(&mut self, t: f32) -> Cuadro {
        let pf = self.perfil;
        let p = &mut self.pistas;
        let mut c = Cuadro::SILENCIO;
        for k in 0..NF {
            c.f[k] = p[F1 + k].valor(t);
            c.a[k] = p[A1 + k].valor(t);
        }
        for k in 0..4 {
            c.b[k] = p[B1 + k].valor(t);
        }
        // Una recta que se prolonga un poco más allá de su final puede bajar de cero.
        c.av = p[AV].valor(t).max(0.0);
        c.ah = p[AH].valor(t).max(0.0);
        c.af = p[AF].valor(t).max(0.0);
        c.ab = p[AB].valor(t).max(0.0);
        c.fnz = p[FNZ].valor(t);
        c.tl = p[TL].valor(t);
        c.f0 = p[F0].valor(t);
        c.b[4] = p[B5].valor(t);
        // La voz quebrada de una plantilla se suma a la que tenga la voz.
        c.oq = (pf.oq * p[OQ].valor(t) / OQ_NORMAL).max(10.0);
        c.di = pf.di.max(p[DI].valor(t));
        c.ganancia = pf.ganancia;
        c.realce = p[RE].valor(t);

        // --- Transformación según la voz ---
        if pf.genero != 0 {
            tracto_pequeno(&mut c, pf.cabeza);
        } else if pf.cabeza <= 40.0 {
            // El quinto formante roza el final de la banda: se ensancha para
            // que no silbe.
            c.b[4] *= 8.0;
        }
        // En una cabeza pequeña el quinto formante ya no cabe en la banda, y el
        // ruido que llevaba pasa al cuarto.
        let borde = if pf.genero == 0 { 30.0 } else { 35.0 };
        let pequena = pf.cabeza <= borde;
        // La «s» portuguesa reparte su ruido en más bandas y lo conserva.
        let repartida = pequena && c.a[4] > 0.0 && c.a[1] > 0.0;
        if pf.genero != 0 {
            c.f[3] = c.f[3].min(TOPE_F4);
            c.f[4] = c.f[4].min(TOPE_F5);
        }
        if repartida && pf.genero == 0 {
            c.a[3] = c.a[3].min(50.0);
        } else if repartida {
            c.a[2] = c.a[2].max(50.0);
        } else if pequena && c.a[4] > 0.0 {
            if c.a[2] > 0.0 {
                c.a[2] = 0.0;
                c.a[3] *= 0.77;
                c.a[4] = 0.0;
            } else if pf.genero != 0 {
                c.a[3] = c.a[3].max(c.a[4]);
                c.a[4] = 0.0;
            }
        }
        if pf.genero != 0 && pequena && !repartida {
            c.b[4] = 0.0;
        }
        soplar(&mut c, pf);
        // Equilibrio entre voz, aire y ruido: con un tracto pequeño la voz va
        // algo más fuerte y el ruido de las consonantes bastante más flojo.
        if pf.genero != 0 {
            let (voz, aire, ruido) = if pf.cabeza < 30.0 { (2.0, 1.0, -8.0) } else { (1.0, -1.0, -10.0) };
            for (nivel, mas) in [(&mut c.av, voz), (&mut c.ah, aire), (&mut c.af, ruido)] {
                if *nivel > 0.0 {
                    *nivel = (*nivel + mas).max(0.0);
                }
            }
            if c.av > 0.0 && c.tl < 30.0 {
                c.tl += 1.0;
            }
        }
        if pf.susurro && c.av > 0.0 {
            c.ah = c.ah.max(c.av + 1.0);
            c.av = 0.0;
        }
        c
    }
}

/// Valor de `x` en una línea quebrada; fuera de ella sigue la proporción del extremo.
fn quebrada(x: f32, puntos: &[(f32, f32)]) -> f32 {
    let (a, z) = (puntos[0], puntos[puntos.len() - 1]);
    if x <= a.0 {
        return x * a.1 / a.0;
    }
    for w in puntos.windows(2) {
        if x <= w[1].0 {
            return w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0);
        }
    }
    x * z.1 / z.0
}

/// Tracto de mujer o de niño: los anchos de banda crecen y la aspiración de base
/// desaparece. Los formantes ya vienen cambiados (`Perfil::formante`).
fn tracto_pequeno(c: &mut Cuadro, cabeza: f32) {
    c.b[0] = quebrada(c.b[0], &[(80.0, 80.0), (108.0, 270.0), (120.0, 300.0), (220.0, 450.0), (320.0, 550.0)]);
    c.b[1] *= 2.0;
    c.b[2] = quebrada(c.b[2], &[(300.0, 300.0), (550.0, 1100.0)]);
    c.b[3] = quebrada(c.b[3], &[(200.0, 200.0), (280.0, 250.0), (330.0, 300.0)]);
    c.b[4] += 240.0;
    // El par nasal se abre con el tamaño del tracto.
    if c.fnz > 200.0 {
        c.fnp += (c.fnz - 200.0).min(50.0);
        c.fnz = quebrada(c.fnz, &[(200.0, 200.0), (290.0, 350.0), (350.0, 450.0), (400.0, 500.0)]);
    }
    // El ruido de «s» y de «f» baja un poco.
    let ancho = c.a[2] > 0.0 && c.a[3] > 0.0 && c.a[4] > 0.0 && c.ab > 0.0;
    let grave = c.a[0] > 0.0 && c.a[1] > 0.0 && c.ab <= 0.0;
    if ancho || grave {
        c.af *= 0.918;
    }
    if c.av > 0.0 && c.tl < 1.0 {
        c.tl = 1.0;
    }
    if cabeza <= 40.0 {
        c.oq *= 0.85;
        c.b[3] *= 1.6;
    }
    if cabeza < 30.0 {
        // Voz de niño: menos aire en los graves, los formantes altos anchos y
        // los agudos apagados.
        c.b[0] = quebrada(c.b[0], &[(80.0, 80.0), (270.0, 180.0), (300.0, 200.0), (450.0, 350.0), (550.0, 450.0)]);
        c.b[1] *= 0.5;
        c.b[2] = quebrada(c.b[2], &[(90.0, 210.0), (150.0, 350.0), (300.0, 500.0), (1100.0, 550.0)]);
        c.b[3] = quebrada(c.b[3], &[(320.0, 320.0), (400.0, 690.0), (480.0, 800.0)]);
        if c.av > 0.0 && c.tl < 18.0 {
            c.tl = 17.0 + c.tl.min(4.0);
        }
    }
}

/// La aspiración propia de la voz: el nivel que llevan las vocales.
fn es_ah_de_voz(ah: f32) -> bool {
    (ah - AH_VOCAL).abs() < 0.5
}

/// Soplo: la voz se apaga hacia los agudos y se llena de aire, mientras que las
/// consonantes aspiradas pierden fuerza para no taparla.
fn soplar(c: &mut Cuadro, pf: Perfil) {
    let s = pf.soplo;
    if c.av > 0.0 {
        let fondo = pf.fondo;
        let roce = c.af > 0.0;
        if fondo > 0.0 {
            c.tl = if roce {
                fondo + c.tl.min(1.0)
            } else if c.tl < 30.0 {
                fondo + c.tl * (1.0 - fondo / 30.0)
            } else {
                c.tl
            };
        }
        if c.ah > 0.0 && (roce || es_ah_de_voz(c.ah)) {
            let de_voz = if pf.genero == 0 { AH_VOCAL + 0.2 * s } else { (0.48 * s + 1.0).min(50.0) };
            c.ah *= de_voz / AH_VOCAL;
        } else if c.ah > AH_VOCAL + 2.0 || c.ah < AH_VOCAL {
            c.ah = (c.ah - 0.17 * s).max(0.0);
        }
    } else if c.ah > 0.0 {
        let k = if pf.genero == 0 { 0.0 } else { 1.8 };
        c.ah = (c.ah - 0.18 * s - k).max(0.0);
    }
}

/// Con la variable de entorno `TIRESIAS_DEPURA_F0`, `curva_f0` escribe en la
/// salida de errores los segmentos de cada cláusula (herramientas de medida).
fn depura_f0() -> bool {
    static D: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *D.get_or_init(|| std::env::var_os("TIRESIAS_DEPURA_F0").is_some())
}

/// Curva de entonación: lista de puntos (ms, Hz).
fn curva_f0(cl: &Clausula, voz: &Voz, aj: &Ajustes, ini_seg: &[f32], total: f32) -> Vec<(f32, f32)> {
    if let Some(canto) = cl.canto {
        // Canto: nota sostenida, con un breve ligado desde la anterior y
        // vibrato que entra poco a poco.
        let mut puntos = Vec::with_capacity((total / 8.0) as usize + 4);
        let ligado = 45.0f32.min(total * 0.3);
        let mut t = 0.0f32;
        while t <= total {
            let base = if canto.desde_hz > 0.0 && t < ligado {
                let u = t / ligado;
                let u = u * u * (3.0 - 2.0 * u);
                canto.desde_hz * (canto.hz / canto.desde_hz).powf(u)
            } else {
                canto.hz
            };
            let entrada = ((t - 160.0) / 220.0).clamp(0.0, 1.0);
            let fase = 2.0 * std::f32::consts::PI * 5.6 * (canto.t0_ms + t) / 1000.0;
            let v = 1.0 + 0.022 * canto.vibrato * entrada * fase.sin();
            puntos.push((t, (base * v).clamp(40.0, 1400.0)));
            t += 8.0;
        }
        puntos.push((total.max(1.0), puntos.last().map(|p| p.1).unwrap_or(canto.hz)));
        return puntos;
    }
    if depura_f0() {
        // Diagnóstico para pruebas/referencia/tonos.py: los segmentos de la cláusula.
        let n = cl.segs.len();
        let s: Vec<String> = (0..n)
            .map(|i| {
                let g = &cl.segs[i];
                format!("{:?}/{}{}{}/{:.0}", g.fon, g.acento, if g.contenido { "c" } else { "f" }, if g.ini_palabra { "i" } else { "" }, ini_seg[i])
            })
            .collect();
        eprintln!("SEGS {:?} {:.0} {:.0} {}", cl.tonema, ini_seg[n], total, s.join(" "));
    }
    crate::melodia::curva(cl, voz, aj, ini_seg, total)
}

