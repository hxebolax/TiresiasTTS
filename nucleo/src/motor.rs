//! Motor: une el análisis de texto, la planificación acústica y el
//! sintetizador, y entrega el sonido en bloques pequeños para que la
//! respuesta sea inmediata y la cancelación, instantánea.

use crate::acustica::{Clausula, Plan};
use crate::idiomas::{self, Idioma};
use crate::sintetizador::{Fuente, Sintetizador, FM_BASE};
use crate::texto::{self, Diccionario};
use crate::voces::{buscar_voz, param, Ajustes, Voz, VOCES};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Frecuencias de muestreo admitidas.
pub const FRECUENCIAS: [u32; 8] = [8000, 11025, 16000, 22050, 24000, 32000, 44100, 48000];

/// Lo que el motor entrega mientras habla.
pub enum Evento<'a> {
    /// Bloque de sonido PCM de 16 bits, mono.
    Audio(&'a [i16]),
    /// Se ha alcanzado una marca de índice.
    Marca(i32),
}

/// Configuración completa de una voz. Es barata de copiar.
#[derive(Clone)]
pub struct Config {
    pub ajustes: Ajustes,
    pub voz: Voz,
    pub idioma: &'static dyn Idioma,
    pub diccionario: Arc<Diccionario>,
    pub modo_caracter: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            ajustes: Ajustes::default(),
            voz: VOCES[0],
            idioma: idiomas::lista()[0],
            diccionario: Arc::new(Diccionario::new()),
            modo_caracter: false,
        }
    }
}

impl Config {
    pub fn fijar_voz(&mut self, id: &str) -> bool {
        match buscar_voz(id) {
            Some(v) => {
                self.voz = *v;
                true
            }
            None => false,
        }
    }
    pub fn fijar_idioma(&mut self, codigo: &str) -> bool {
        match idiomas::buscar(codigo) {
            Some(i) => {
                self.idioma = i;
                true
            }
            None => false,
        }
    }
    /// Frecuencia de muestreo efectiva (la admitida más cercana a la pedida).
    pub fn frecuencia(&self) -> u32 {
        let pedida = self.ajustes.leer(param::FRECUENCIA_MUESTREO).max(0) as u32;
        *FRECUENCIAS.iter().min_by_key(|&&f| f.abs_diff(pedida)).unwrap_or(&22050)
    }
    /// Carga el diccionario del usuario: una entrada por línea, «palabra=texto».
    /// Las líneas vacías y las que empiezan por «#» se ignoran.
    pub fn cargar_diccionario(&mut self, contenido: &str) -> usize {
        let mut d = Diccionario::new();
        for linea in contenido.lines() {
            let linea = linea.trim();
            if linea.is_empty() || linea.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = linea.split_once('=') {
                let k = k.trim().to_lowercase();
                let v = v.trim();
                if !k.is_empty() && k.chars().count() <= 64 && v.chars().count() <= 256 {
                    d.insert(k, v.to_string());
                }
            }
        }
        let n = d.len();
        self.diccionario = Arc::new(d);
        n
    }
}

/// Resultado de una síntesis.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fin {
    Completo,
    Cancelado,
}

/// Sintetiza `texto` con la configuración dada. El receptor devuelve `false`
/// para abortar. La señal `parar` puede activarse desde cualquier hilo.
pub fn sintetizar<F>(sint: &mut Sintetizador, cfg: &Config, parar: &AtomicBool, texto: &str, mut receptor: F) -> Fin
where
    F: FnMut(Evento) -> bool,
{
    let aj = &cfg.ajustes;
    let clausulas = texto::analizar(texto, aj, cfg.idioma, &cfg.diccionario, cfg.modo_caracter);
    let fm_salida = sint.frecuencia_muestreo() as f32;
    let fm = FM_BASE as f32;
    sint.reiniciar();
    sint.fuente = fuente_de(cfg);
    // (la velocidad se aplica en `pausa_real`)
    // Los valores de la voz se renuevan cada tantos ms: por pasos, como en las
    // voces clásicas, o cada 2,5 ms y deslizándose de unos a otros.
    let por_pasos = !aj.si(param::TRANSICIONES);
    let paso_ms = if por_pasos { cfg.idioma.rasgos().paso_ms } else { 2.5 };
    // Bloques de salida de unos 10 ms.
    let tam_bloque = (fm_salida * 0.010) as usize;
    let mut buf: Vec<i16> = Vec::with_capacity(tam_bloque * 2);
    let mut primero = true;
    // Muestras internas de la cola con que se apaga el sonido ante un silencio.
    let cola = (COLA_MS * fm / 1000.0) as usize;

    macro_rules! vaciar {
        () => {
            if !buf.is_empty() {
                let seguir = receptor(Evento::Audio(&buf));
                buf.clear();
                if !seguir {
                    return Fin::Cancelado;
                }
            }
        };
    }

    // Marcas de la cláusula siguiente que ya se avisaron antes de la pausa.
    let mut adelantadas = 0usize;
    for (num, cl) in clausulas.iter().enumerate() {
        if parar.load(Ordering::Relaxed) {
            return Fin::Cancelado;
        }
        let mut plan = Plan::nuevo(cl, &cfg.voz, aj);
        let marcas = plan.marcas.clone();
        let mut sig_marca = adelantadas.min(marcas.len());
        adelantadas = 0;
        let total = (plan.duracion_ms * fm / 1000.0) as usize;
        let mut hecho = 0usize;
        let mut cuadros = 0usize;
        while hecho < total {
            cuadros += 1;
            let n = ((cuadros as f32 * paso_ms * fm / 1000.0).round() as usize).min(total) - hecho;
            let t_ini = hecho as f32 * 1000.0 / fm;
            while sig_marca < marcas.len() && marcas[sig_marca].0 <= t_ini {
                vaciar!();
                if !receptor(Evento::Marca(marcas[sig_marca].1)) {
                    return Fin::Cancelado;
                }
                sig_marca += 1;
            }
            if por_pasos {
                sint.sostener(&plan.cuadro(t_ini), n, &mut buf);
            } else {
                sint.generar(&plan.cuadro((hecho + n) as f32 * 1000.0 / fm), n, &mut buf);
            }
            hecho += n;
            // El primer bloque sale cuanto antes: es lo que da la sensación
            // de respuesta inmediata.
            if buf.len() >= tam_bloque || (primero && buf.len() >= tam_bloque / 4) {
                primero = false;
                if parar.load(Ordering::Relaxed) {
                    return Fin::Cancelado;
                }
                vaciar!();
            }
        }
        while sig_marca < marcas.len() {
            vaciar!();
            if !receptor(Evento::Marca(marcas[sig_marca].1)) {
                return Fin::Cancelado;
            }
            sig_marca += 1;
        }
        // Las marcas que abren la cláusula siguiente señalan el final de
        // esta: se avisan ya, antes de la pausa, para que el lector de
        // pantalla no espere el silencio de puntuación.
        if let Some(sig) = clausulas.get(num + 1) {
            let primeras: Vec<i32> = sig.marcas.iter().take_while(|m| m.0 == 0).map(|m| m.1).collect();
            if !primeras.is_empty() {
                vaciar!();
                for m in &primeras {
                    if !receptor(Evento::Marca(*m)) {
                        return Fin::Cancelado;
                    }
                }
                adelantadas = primeras.len();
            }
        }
        // Pausa de puntuación: silencio explícito y cancelable. Tras la
        // última cláusula no se añade: quien llama decide qué viene después,
        // y un silencio final solo retrasaría la frase siguiente.
        if num + 1 == clausulas.len() {
            break;
        }
        let pausa_ms = pausa_real(cl, aj);
        let mut resto = (pausa_ms * fm_salida / 1000.0) as usize;
        if resto > 0 && sint.sonando() {
            // El sonido se apaga dentro de la pausa, que dura lo mismo.
            let antes = buf.len();
            sint.apagar(cola.min((pausa_ms * fm / 1000.0) as usize), &mut buf);
            resto = resto.saturating_sub(buf.len() - antes);
        }
        while resto > 0 {
            let n = resto.min(tam_bloque.max(1));
            buf.resize(buf.len() + n, 0);
            resto -= n;
            if parar.load(Ordering::Relaxed) {
                return Fin::Cancelado;
            }
            vaciar!();
        }
    }
    // Lo último que se dice también se apaga solo y acaba en cero.
    sint.apagar(cola, &mut buf);
    vaciar!();
    Fin::Completo
}

/// Milisegundos que se dejan al sonido para apagarse solo antes de un
/// silencio. La voz de referencia tarda eso mismo en callar tras la última
/// vocal: sus resonadores siguen sonando sin fuente unos 10 ms.
pub const COLA_MS: f32 = 10.0;

/// Silencio en ms que sigue a una cláusula con los ajustes dados.
pub fn pausa_real(cl: &Clausula, aj: &Ajustes) -> f32 {
    if cl.pausa_ms <= 0.0 {
        return 0.0;
    }
    // La pausa se acorta con la velocidad igual que el habla. Los 3 ms con
    // que el plan cierra cada cláusula no se acortan: se descuentan aquí.
    ((cl.pausa_ms + 3.0) / (aj.tempo() * cl.local.tempo).max(0.2) - 3.0).max(0.0)
}

/// Rasgos de la fuente glotal que salen de la voz y de los ajustes.
pub fn fuente_de(cfg: &Config) -> Fuente {
    let aj = &cfg.ajustes;
    let rugosidad = (cfg.voz.rugosidad + aj.leer(param::ASPEREZA)).clamp(0, 100) as f32 / 100.0;
    Fuente {
        temblor: (cfg.voz.temblor + (aj.leer(param::TEMBLOR) as f32 - 50.0) / 50.0).clamp(0.0, 2.0),
        aspereza: (rugosidad * 0.5).clamp(0.0, 1.0),
        susurro: false,
        afinado: false,
        agudos_clasicos: aj.si(param::AGUDOS_CLASICOS),
        ..ecualizacion(aj)
    }
}

/// Brillo, agudos extendidos y graves de unos ajustes; lo demás, sin efecto.
pub(crate) fn ecualizacion(aj: &Ajustes) -> Fuente {
    Fuente {
        realce: ((aj.leer(param::BRILLO) as f32 - 50.0) / 50.0).clamp(0.0, 1.0),
        extendidos: aj.leer(param::AGUDOS_EXTENDIDOS) as f32 / 100.0,
        graves: match aj.leer(param::GRAVES) as f32 - 50.0 {
            // Quitar graves admite más recorrido que darlos.
            v if v < 0.0 => v * 0.2,
            v => v * 0.12,
        },
        ..Fuente::default()
    }
}

/// Motor completo para usar desde Rust: configuración más sintetizador.
pub struct Motor {
    pub config: Config,
    sint: Sintetizador,
    parar: Arc<AtomicBool>,
}

impl Default for Motor {
    fn default() -> Self {
        Self::nuevo()
    }
}

impl Motor {
    pub fn nuevo() -> Motor {
        let config = Config::default();
        let sint = Sintetizador::nuevo(config.frecuencia());
        Motor { config, sint, parar: Arc::new(AtomicBool::new(false)) }
    }
    pub fn frecuencia(&self) -> u32 {
        self.config.frecuencia()
    }
    /// Señal de parada que puede activarse desde otro hilo.
    pub fn parada(&self) -> Arc<AtomicBool> {
        self.parar.clone()
    }
    pub fn hablar<F: FnMut(Evento) -> bool>(&mut self, texto: &str, receptor: F) -> Fin {
        if self.sint.frecuencia_muestreo() != self.config.frecuencia() {
            self.sint = Sintetizador::nuevo(self.config.frecuencia());
        }
        self.parar.store(false, Ordering::Relaxed);
        sintetizar(&mut self.sint, &self.config, &self.parar, texto, receptor)
    }
    /// Sintetiza todo el texto y devuelve las muestras.
    pub fn a_muestras(&mut self, texto: &str) -> Vec<i16> {
        let mut v = Vec::new();
        self.hablar(texto, |e| {
            if let Evento::Audio(a) = e {
                v.extend_from_slice(a);
            }
            true
        });
        v
    }
}
