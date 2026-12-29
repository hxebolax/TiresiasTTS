//! Sintetizador de formantes de Tiresias.
//!
//! Es un sintetizador fuente-filtro de la familia Klatt (KLSYN88), escrito
//! desde cero con las ecuaciones publicadas (D. H. Klatt 1980; Klatt y Klatt
//! 1990) y con la misma arquitectura que hizo famosas a las voces clásicas de
//! los lectores de pantalla:
//!
//! * trabaja internamente a 11 025 Hz con cinco formantes en cascada;
//! * la fuente sonora es la derivada del pulso glotal polinómico de Klatt,
//!   con cociente de apertura, inclinación espectral y diplofonía;
//! * la aspiración entra por la cascada y la fricación por una rama en
//!   paralelo con ganancias de signo alterno y un paso directo;
//! * hay una pareja polo-cero nasal y otra traqueal;
//! * el sonido se lleva después a la frecuencia de salida con un filtro sinc;
//! * de 16 kHz en adelante la voz gana presencia y las consonantes, una banda
//!   propia por encima de los 5,5 kHz, donde no llega el tracto (`BandaAlta`).
//!
//! El sintetizador recibe «cuadros» de parámetros en las unidades habituales
//! (Hz y dB) y produce muestras PCM de 16 bits. Entre un cuadro y el siguiente
//! puede deslizar los valores (`generar`) o dejarlos quietos y saltar
//! (`sostener`), que es lo que hacían las voces clásicas y lo que les da su
//! ataque seco.

use std::f32::consts::PI;

/// Frecuencia interna de síntesis.
pub const FM_BASE: u32 = 11025;
/// Número de formantes de la cascada.
pub const NF: usize = 5;
/// Muestras internas entre dos actualizaciones de coeficientes.
const SUBBLOQUE: usize = 11;
/// Muestras que tardan los formantes en saltar de un cuadro al siguiente
/// cuando los valores se sostienen (0,36 ms): lo justo para que no chasquen.
const SALTO: usize = 4;
/// Nivel por debajo del cual lo que queda en un resonador ya no se oye.
const INAUDIBLE: f32 = 1.0e-6;

/// Parámetros instantáneos del tracto vocal y de la fuente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cuadro {
    /// Frecuencia fundamental en Hz.
    pub f0: f32,
    /// Amplitud de la voz en dB (0 = sin voz).
    pub av: f32,
    /// Cociente de apertura de la glotis, en tanto por ciento del periodo.
    pub oq: f32,
    /// Inclinación espectral de la fuente: dB de atenuación a 3 kHz (0 a 35).
    pub tl: f32,
    /// Diplofonía en tanto por ciento (periodos alternos retrasados y débiles).
    pub di: f32,
    /// Amplitud de la aspiración en dB.
    pub ah: f32,
    /// Amplitud de la fricación en dB.
    pub af: f32,
    /// Frecuencias de los formantes F1..F5 en Hz.
    pub f: [f32; NF],
    /// Anchos de banda de los formantes en Hz (0 = la voz no tiene ese formante).
    pub b: [f32; NF],
    /// Polo y cero nasales (frecuencia y ancho). Iguales = sin nasalidad.
    pub fnp: f32,
    pub bnp: f32,
    pub fnz: f32,
    pub bnz: f32,
    /// Polo y cero traqueales.
    pub ftp: f32,
    pub btp: f32,
    pub ftz: f32,
    pub btz: f32,
    /// Ganancias en dB de la rama en paralelo (fricación) para F1..F5.
    pub a: [f32; NF],
    /// Ganancia en dB del paso directo de la fricación.
    pub ab: f32,
    /// Anchos de banda de la rama en paralelo.
    pub bf: [f32; NF],
    /// Ganancia general lineal (volumen).
    pub ganancia: f32,
    /// Realce del ruido de las consonantes en dB (claridad). Se suma después
    /// del tope de las ganancias de fricación, así que siempre se nota.
    pub realce: f32,
}

impl Cuadro {
    pub const SILENCIO: Cuadro = Cuadro {
        f0: 100.0,
        av: 0.0,
        oq: 56.0,
        tl: 0.0,
        di: 0.0,
        ah: 0.0,
        af: 0.0,
        f: [500.0, 1500.0, 2500.0, 3600.0, 3900.0],
        b: [80.0, 100.0, 150.0, 330.0, 260.0],
        fnp: 200.0,
        bnp: 90.0,
        fnz: 200.0,
        bnz: 90.0,
        ftp: 250.0,
        btp: 90.0,
        ftz: 250.0,
        btz: 90.0,
        a: [0.0; NF],
        ab: 0.0,
        bf: [80.0, 200.0, 350.0, 500.0, 500.0],
        ganancia: 1.0,
        realce: 0.0,
    };

    /// ¿Hay alguna fuente de sonido activa en este cuadro?
    pub fn suena(&self) -> bool {
        self.av > 0.0 || self.ah > 0.0 || self.af > 0.0
    }
}

/// Interpolación lineal de todos los parámetros de dos cuadros.
pub fn mezclar(a: &Cuadro, b: &Cuadro, u: f32) -> Cuadro {
    let l = |x: f32, y: f32| x + (y - x) * u;
    let mut c = *a;
    c.f0 = l(a.f0, b.f0);
    c.av = l(a.av, b.av);
    c.oq = l(a.oq, b.oq);
    c.tl = l(a.tl, b.tl);
    c.di = l(a.di, b.di);
    c.ah = l(a.ah, b.ah);
    c.af = l(a.af, b.af);
    for i in 0..NF {
        c.f[i] = l(a.f[i], b.f[i]);
        c.b[i] = l(a.b[i], b.b[i]);
        c.a[i] = l(a.a[i], b.a[i]);
        c.bf[i] = l(a.bf[i], b.bf[i]);
    }
    c.fnp = l(a.fnp, b.fnp);
    c.bnp = l(a.bnp, b.bnp);
    c.fnz = l(a.fnz, b.fnz);
    c.bnz = l(a.bnz, b.bnz);
    c.ftp = l(a.ftp, b.ftp);
    c.btp = l(a.btp, b.btp);
    c.ftz = l(a.ftz, b.ftz);
    c.btz = l(a.btz, b.btz);
    c.ab = l(a.ab, b.ab);
    c.ganancia = l(a.ganancia, b.ganancia);
    c.realce = l(a.realce, b.realce);
    c
}

/// Decibelios a amplitud lineal. Cero o menos significa «apagado».
#[inline]
pub fn db(valor: f32) -> f32 {
    if valor <= 0.0 {
        0.0
    } else {
        10f32.powf(valor / 20.0)
    }
}

/// Resonador digital de segundo orden: y = A·x + B·y1 + C·y2.
#[derive(Clone, Copy, Default)]
struct Resonador {
    a: f32,
    b: f32,
    c: f32,
    y1: f32,
    y2: f32,
}

impl Resonador {
    #[inline]
    fn fijar(&mut self, f: f32, bw: f32, periodo: f32) {
        let r = (-PI * bw * periodo).exp();
        self.c = -r * r;
        self.b = 2.0 * r * (2.0 * PI * f * periodo).cos();
        self.a = 1.0 - self.b - self.c;
    }
    /// Pone los coeficientes a una fracción `u` del camino entre dos juegos.
    /// Los pesos de cualquier punto intermedio siguen siendo los de un filtro
    /// estable, así que no hace falta volver a calcular senos.
    #[inline]
    fn entre(&mut self, a: &Resonador, b: &Resonador, u: f32) {
        self.b = a.b + (b.b - a.b) * u;
        self.c = a.c + (b.c - a.c) * u;
        self.a = 1.0 - self.b - self.c;
    }
    #[inline]
    fn paso(&mut self, x: f32) -> f32 {
        let y = self.a * x + self.b * self.y1 + self.c * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
    /// Paso con ganancia de entrada propia (rama en paralelo).
    #[inline]
    fn paso_g(&mut self, x: f32, g: f32) -> f32 {
        let y = self.a * g * x + self.b * self.y1 + self.c * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
    fn limpiar(&mut self) {
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// Antirresonador (par de ceros): inverso del resonador.
#[derive(Clone, Copy, Default)]
struct Antirresonador {
    a: f32,
    b: f32,
    c: f32,
    x1: f32,
    x2: f32,
}

impl Antirresonador {
    #[inline]
    fn fijar(&mut self, f: f32, bw: f32, periodo: f32) {
        let r = (-PI * bw * periodo).exp();
        let c = -r * r;
        let b = 2.0 * r * (2.0 * PI * f * periodo).cos();
        let a = 1.0 - b - c;
        self.a = 1.0 / a;
        self.b = -b / a;
        self.c = -c / a;
    }
    /// Como `Resonador::entre`, con los pesos del resonador del que es inverso.
    #[inline]
    fn entre(&mut self, a: &Antirresonador, b: &Antirresonador, u: f32) {
        let polo = |z: &Antirresonador| (-z.b / z.a, -z.c / z.a);
        let ((b0, c0), (b1, c1)) = (polo(a), polo(b));
        let (pb, pc) = (b0 + (b1 - b0) * u, c0 + (c1 - c0) * u);
        let g = 1.0 - pb - pc;
        self.a = 1.0 / g;
        self.b = -pb / g;
        self.c = -pc / g;
    }
    #[inline]
    fn paso(&mut self, x: f32) -> f32 {
        let y = self.a * x + self.b * self.x1 + self.c * self.x2;
        self.x2 = self.x1;
        self.x1 = x;
        y
    }
    fn limpiar(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
    }
}

/// Filtro bicuadrático con las fórmulas de R. Bristow-Johnson.
#[derive(Clone, Copy, Default)]
struct Bicuadratico {
    b: [f32; 3],
    a: [f32; 2],
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Bicuadratico {
    fn nuevo(b: [f32; 3], a: [f32; 3]) -> Self {
        Bicuadratico { b: b.map(|x| x / a[0]), a: [a[1] / a[0], a[2] / a[0]], ..Default::default() }
    }

    /// Seno y coseno de la frecuencia de corte.
    fn giro(f: f32, fm: f32) -> (f32, f32) {
        (2.0 * PI * (f / fm).min(0.49)).sin_cos()
    }

    fn paso_alto(f: f32, q: f32, fm: f32) -> Self {
        let (s, c) = Self::giro(f, fm);
        let al = s / (2.0 * q);
        Self::nuevo([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al])
    }

    fn paso_bajo(f: f32, q: f32, fm: f32) -> Self {
        let (s, c) = Self::giro(f, fm);
        let al = s / (2.0 * q);
        Self::nuevo([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al])
    }

    /// Realce (o recorte) de todo lo que queda por encima de `f`.
    fn estante_agudo(f: f32, q: f32, decibelios: f32, fm: f32) -> Self {
        let (s, c) = Self::giro(f, fm);
        let g = 10f32.powf(decibelios / 40.0);
        let r = g.sqrt() * s / q;
        let (mas, menos) = (g + 1.0, g - 1.0);
        Self::nuevo(
            [g * (mas + menos * c + r), -2.0 * g * (menos + mas * c), g * (mas + menos * c - r)],
            [mas - menos * c + r, 2.0 * (menos - mas * c), mas - menos * c - r],
        )
    }

    /// Realce (o recorte) de todo lo que queda por debajo de `f`.
    fn estante_grave(f: f32, decibelios: f32, fm: f32) -> Self {
        let (s, c) = Self::giro(f, fm);
        let g = 10f32.powf(decibelios / 40.0);
        let r = 2.0 * g.sqrt() * s * std::f32::consts::FRAC_1_SQRT_2;
        let (mas, menos) = (g + 1.0, g - 1.0);
        Self::nuevo(
            [g * (mas - menos * c + r), 2.0 * g * (menos - mas * c), g * (mas - menos * c - r)],
            [mas + menos * c + r, -2.0 * (menos + mas * c), mas + menos * c - r],
        )
    }

    #[inline]
    fn paso(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.b[1] * self.x1 + self.b[2] * self.x2 - self.a[0] * self.y1 - self.a[1] * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }

    fn limpiar(&mut self) {
        (self.x1, self.x2, self.y1, self.y2) = (0.0, 0.0, 0.0, 0.0);
    }

    /// Otro filtro con la memoria de este, para que el cambio no suene.
    fn sin_perder_memoria(&self, mut otro: Bicuadratico) -> Bicuadratico {
        (otro.x1, otro.x2, otro.y1, otro.y2) = (self.x1, self.x2, self.y1, self.y2);
        otro
    }
}

// Con 16 kHz o más hay sitio por encima del tracto, y las voces clásicas no
// suenan ahí como a 11 025: medida banda a banda, la referencia (Reloq-C) da
// a la voz unos 5 dB más de presencia a partir de los 3 kHz, y procura que los
// ruidos no crezcan tanto (la «s» sube 1 o 2 dB, no 5). Es igual, dB arriba o
// abajo, a 16, 22, 32, 44 y 48 kHz.
/// Desde qué frecuencia de salida se aplica.
const ANCHA_DESDE: u32 = 16000;
/// La presencia: dónde empieza (Hz), con qué pendiente (Q) y cuánto sube (dB).
const PRESENCIA: (f32, f32, f32) = (3080.0, 0.81, 5.3);
/// Lo que se baja a cambio la voz y lo que se bajan los ruidos.
const PESO_VOZ: f32 = 0.91;
const PESO_RUIDO: f32 = 0.75;

/// Lo que les falta a las consonantes por encima de los 5,5 kHz: el tracto
/// trabaja a 11 025 Hz y ahí se corta en seco. Es un ruido que se hace ya a la
/// frecuencia de salida, con el nivel que lleva la fricación cerca de los
/// 5 kHz. Se apaga pronto, desde los 6 kHz, como en la voz de referencia; con
/// los agudos extendidos llega más fuerte y más arriba.
struct BandaAlta {
    altos: [Bicuadratico; 2],
    bajos: [Bicuadratico; 2],
    azar: Azar,
    fm: f32,
    escala: f32,
    /// Muestras seguidas en silencio: pasada la cola del filtro no se calcula.
    callada: u32,
}

/// Dónde se mide el nivel de la fricación para prolongarla, en Hz.
const EMPALME: f32 = 5100.0;

impl BandaAlta {
    /// Por debajo de 16 kHz no hay sitio para ella.
    fn nueva(salida: u32) -> Option<BandaAlta> {
        let fm = salida as f32;
        (salida >= ANCHA_DESDE).then(|| {
            let mut b = BandaAlta {
                // Butterworth de cuarto orden en dos mitades.
                altos: [Bicuadratico::paso_alto(5500.0, 0.541, fm), Bicuadratico::paso_alto(5500.0, 1.307, fm)],
                bajos: [Bicuadratico::default(); 2],
                azar: Azar::nuevo(0x5EED_0A1D),
                fm,
                // Misma densidad de ruido por hercio que dentro.
                escala: (fm / FM_BASE as f32).sqrt(),
                callada: u32::MAX,
            };
            b.abrir(0.0);
            b
        })
    }

    /// Hasta dónde llega, según los agudos extendidos (de 0 a 1).
    fn abrir(&mut self, extendidos: f32) {
        let corte = (6200.0 + 3300.0 * extendidos).min(0.46 * self.fm);
        for (f, q) in self.bajos.iter_mut().zip([0.541, 1.307]) {
            *f = f.sin_perder_memoria(Bicuadratico::paso_bajo(corte, q, self.fm));
        }
    }

    fn limpiar(&mut self) {
        self.altos.iter_mut().chain(&mut self.bajos).for_each(Bicuadratico::limpiar);
        self.azar = Azar::nuevo(0x5EED_0A1D);
        self.callada = u32::MAX;
    }

    #[inline]
    fn paso(&mut self, g: f32) -> f32 {
        self.callada = if g > 0.0 { 0 } else { self.callada.saturating_add(1) };
        if self.callada > 256 {
            return 0.0;
        }
        let mut y = self.azar.uniforme() * g * self.escala;
        for f in self.altos.iter_mut().chain(&mut self.bajos) {
            y = f.paso(y);
        }
        y
    }
}

/// Generador pseudoaleatorio pequeño y determinista.
#[derive(Clone, Copy)]
pub struct Azar(u32);

impl Azar {
    pub fn nuevo(semilla: u32) -> Self {
        Azar(if semilla == 0 { 0x9E37_79B9 } else { semilla })
    }
    #[inline]
    pub fn u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// Uniforme en [-1, 1).
    #[inline]
    pub fn uniforme(&mut self) -> f32 {
        (self.u32() >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    }
}

/// Rasgos de la fuente que dependen de la voz y no del fonema.
#[derive(Clone, Copy, Debug)]
pub struct Fuente {
    /// Ondulación lenta y determinista del tono (0 a 1).
    pub temblor: f32,
    /// Irregularidad ciclo a ciclo del periodo y de la amplitud (0 a 1).
    pub aspereza: f32,
    /// Voz susurrada: la sonoridad se convierte en aspiración.
    pub susurro: bool,
    /// Canto: periodos exactos (sin rejilla de muestras) para afinar bien.
    pub afinado: bool,
    /// Sobremuestreo «de época»: repite muestras y deja las imágenes agudas.
    pub agudos_clasicos: bool,
    /// Realce de agudos a la salida (0 a 1): más nitidez en las consonantes.
    pub realce: f32,
    /// Agudos que el sintetizador clásico no tiene (0 a 1): la banda de las
    /// consonantes por encima de 5,5 kHz y algo más de presencia en la voz.
    pub extendidos: f32,
    /// Decibelios que se dan o se quitan a los graves.
    pub graves: f32,
}

impl Default for Fuente {
    fn default() -> Self {
        Fuente {
            temblor: 0.0,
            aspereza: 0.0,
            susurro: false,
            afinado: false,
            agudos_clasicos: false,
            realce: 0.0,
            extendidos: 0.0,
            graves: 0.0,
        }
    }
}

// Constantes de nivel: relacionan los dB de los cuadros con la amplitud de
// cada fuente. Están ajustadas para que una vocal plena (AV ≈ 50 dB) quede
// hacia un tercio de la escala y las fricativas guarden su proporción.
const K_VOZ: f32 = 0.000_061_9;
const K_ASP: f32 = 0.744 * K_VOZ;
const K_FRIC: f32 = 0.000_006_67 * K_VOZ;
/// Lo que la fuente suma al nivel de los ruidos, en dB: el soplo suena con
/// `AH + BASE_RUIDO` y cada rama de fricación con `AF + AkF + BASE_RUIDO`.
/// Las ganancias no tienen tope: el nivel sigue a los cuadros decibelio a
/// decibelio, de modo que la subida y la bajada de AF dentro de una
/// fricativa se oyen y cada rama guarda su distancia con las demás (en una
/// «s», la de 2,5 kHz queda 10 dB por debajo de la de 3,5 kHz).
const BASE_RUIDO: f32 = 4.0;
/// Frecuencias entre las que se mide la inclinación espectral (TL).
const TL_BAJA: f32 = 300.0;
const TL_ALTA: f32 = 3000.0;

/// Filtro de inclinación para 0..=35 dB: ancho de banda del resonador y
/// factor que corrige su ganancia. La inclinación es lo que cae la voz entre
/// 300 Hz y 3 kHz, y el filtro deja los 300 Hz como estaban; por debajo de
/// esa frecuencia la voz gana algo (hasta 5,6 dB en continua con 35 dB), que
/// es lo que da cuerpo al zumbido de «b», «d» y «g».
fn tabla_inclinacion(fm: f32) -> [(f32, f32); 36] {
    let mut t = [(5400f32, 1f32); 36];
    // Respuesta (lineal) a `f` de un resonador con F = 3/8 del ancho de
    // banda y ganancia 1 en continua.
    let respuesta = |bw: f32, f: f32| -> f32 {
        let w = 2.0 * PI * f / fm;
        let r = (-PI * bw / fm).exp();
        let c = -r * r;
        let b = 2.0 * r * (2.0 * PI * 0.375 * bw / fm).cos();
        let a = 1.0 - b - c;
        let re = 1.0 - b * w.cos() - c * (2.0 * w).cos();
        let im = b * w.sin() + c * (2.0 * w).sin();
        a / (re * re + im * im).sqrt()
    };
    let caida = |bw: f32| 20.0 * (respuesta(bw, TL_ALTA) / respuesta(bw, TL_BAJA)).log10();
    for (db, x) in t.iter_mut().enumerate().skip(1) {
        // Búsqueda por bisección del ancho que da −db entre las dos frecuencias.
        let (mut lo, mut hi) = (60.0f32, 12000.0f32);
        for _ in 0..40 {
            let m = 0.5 * (lo + hi);
            if caida(m) < -(db as f32) {
                lo = m;
            } else {
                hi = m;
            }
        }
        let bw = 0.5 * (lo + hi);
        *x = (bw, 1.0 / respuesta(bw, TL_BAJA));
    }
    t
}

/// Conversor de frecuencia de muestreo con filtro sinc enventanado.
struct Remuestreador {
    entrada: u32,
    salida: u32,
    /// Núcleo polifásico: `FASES` filas de `TOMAS` coeficientes.
    nucleo: Vec<f32>,
    hist: Vec<f32>,
    /// Nivel de la banda alta en cada muestra de `hist` (vacío si no se usa).
    hist_alta: Vec<f32>,
    alta: Option<BandaAlta>,
    /// Posición de la próxima muestra de salida, en muestras de entrada,
    /// relativa al final del historial.
    pos: f64,
    paso: f64,
}

const TOMAS: usize = 64;
const FASES: usize = 128;
/// Dónde cae la primera muestra de salida: justo sobre la primera de entrada.
/// Lo de antes sería solo el eco previo del filtro sobre el silencio, y sin él
/// el sonido dura y empieza igual a cualquier frecuencia de muestreo.
const ARRANQUE: f64 = (TOMAS / 2 + 1) as f64;

fn bessel_i0(x: f64) -> f64 {
    let mut s = 1.0;
    let mut t = 1.0;
    let mut k = 1.0;
    while t > 1e-12 * s {
        t *= (x / (2.0 * k)) * (x / (2.0 * k));
        s += t;
        k += 1.0;
    }
    s
}

impl Remuestreador {
    fn nuevo(entrada: u32, salida: u32) -> Self {
        let corte = 0.97 * (salida.min(entrada) as f64) / (entrada as f64); // respecto a Nyquist de entrada
        let beta = 8.0;
        let i0b = bessel_i0(beta);
        let mut nucleo = vec![0f32; TOMAS * (FASES + 1)];
        for fase in 0..=FASES {
            let frac = fase as f64 / FASES as f64;
            let mut suma = 0.0;
            let mut fila = [0f64; TOMAS];
            for (k, h) in fila.iter_mut().enumerate() {
                // Distancia de la toma k al punto que se interpola.
                let d = (k as f64) - (TOMAS as f64 / 2.0 - 1.0) - frac;
                let x = std::f64::consts::PI * d * corte;
                let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
                let r = d / (TOMAS as f64 / 2.0);
                let w = if r.abs() >= 1.0 { 0.0 } else { bessel_i0(beta * (1.0 - r * r).sqrt()) / i0b };
                *h = sinc * w * corte;
                suma += *h;
            }
            for (k, h) in fila.iter().enumerate() {
                nucleo[fase * TOMAS + k] = (*h / suma) as f32;
            }
        }
        Remuestreador {
            entrada,
            salida,
            nucleo,
            hist: vec![0.0; TOMAS],
            hist_alta: Vec::new(),
            alta: BandaAlta::nueva(salida).filter(|_| entrada != salida),
            pos: ARRANQUE,
            paso: entrada as f64 / salida as f64,
        }
    }

    fn limpiar(&mut self) {
        self.hist.clear();
        self.hist.resize(TOMAS, 0.0);
        self.hist_alta.clear();
        if let Some(a) = self.alta.as_mut() {
            a.limpiar();
        }
        self.pos = ARRANQUE;
    }

    /// Añade muestras de entrada y escribe en `out` las de salida ya listas.
    /// `alta` lleva el nivel de la banda alta en cada una, o está vacío.
    fn procesar(&mut self, entrada: &[f32], alta: &[f32], out: &mut Vec<i16>, clasico: bool) {
        if self.entrada == self.salida {
            out.extend(entrada.iter().map(|&x| a_i16(x)));
            return;
        }
        if !alta.is_empty() || !self.hist_alta.is_empty() {
            self.hist_alta.resize(self.hist.len(), 0.0);
            self.hist_alta.extend_from_slice(alta);
            self.hist_alta.resize(self.hist.len() + entrada.len(), 0.0);
        }
        self.hist.extend_from_slice(entrada);
        // El punto `pos` se mide desde hist[TOMAS/2 - 1].
        let centro = TOMAS / 2 - 1;
        loop {
            let i = self.pos.floor() as usize;
            if i + TOMAS > self.hist.len() {
                break;
            }
            let v = if clasico {
                // Retención de orden cero: el brillo «de época».
                self.hist[i + centro]
            } else {
                let frac = self.pos - i as f64;
                let ff = frac * FASES as f64;
                let f0 = ff.floor() as usize;
                let u = (ff - f0 as f64) as f32;
                let a = &self.nucleo[f0 * TOMAS..(f0 + 1) * TOMAS];
                let b = &self.nucleo[(f0 + 1) * TOMAS..(f0 + 2) * TOMAS];
                let x = &self.hist[i..i + TOMAS];
                let mut s0 = 0.0f32;
                let mut s1 = 0.0f32;
                for k in 0..TOMAS {
                    s0 += x[k] * a[k];
                    s1 += x[k] * b[k];
                }
                s0 + (s1 - s0) * u
            };
            let v = match (self.alta.as_mut(), self.hist_alta.get(i + centro)) {
                (Some(a), Some(&g)) => v + a.paso(g),
                _ => v,
            };
            out.push(a_i16(v));
            self.pos += self.paso;
        }
        // Descarta el historial ya consumido.
        let consumido = (self.pos.floor() as usize).min(self.hist.len().saturating_sub(TOMAS - 1));
        if consumido > 0 {
            self.hist.drain(..consumido);
            if !self.hist_alta.is_empty() {
                self.hist_alta.drain(..consumido);
                if self.hist_alta.iter().all(|&g| g == 0.0) && self.alta.as_ref().is_some_and(|a| a.callada > 256) {
                    self.hist_alta.clear();
                }
            }
            self.pos -= consumido as f64;
        }
    }

    /// Retardo del filtro en muestras de entrada.
    fn retardo(&self) -> usize {
        if self.entrada == self.salida {
            0
        } else {
            TOMAS / 2
        }
    }
}

/// Limitador suave y conversión a 16 bits.
#[inline]
fn a_i16(x: f32) -> i16 {
    let a = x.abs();
    let y = if a <= 0.75 {
        x
    } else {
        let e = a - 0.75;
        let v = 0.75 + 0.245 * (e / (e + 0.245));
        if x < 0.0 {
            -v
        } else {
            v
        }
    };
    (y * 32767.0) as i16
}

/// Estado completo del sintetizador.
pub struct Sintetizador {
    fm_salida: u32,
    periodo: f32,
    cascada: [Resonador; NF],
    paralelo: [Resonador; NF],
    polo_nasal: Resonador,
    cero_nasal: Antirresonador,
    polo_traqueal: Resonador,
    cero_traqueal: Antirresonador,
    nasal: bool,
    traqueal: bool,
    inclinacion: Resonador,
    inclinacion_activa: bool,
    tabla_tl: [(f32, f32); 36],
    // Fuente glotal.
    /// Muestras transcurridas desde el comienzo del periodo actual.
    t: f32,
    /// Duración del periodo actual y de su fase abierta, en muestras.
    dur_periodo: f32,
    dur_abierta: f32,
    /// Silencio antes del pulso (diplofonía).
    retraso: f32,
    amp_pulso: f32,
    /// Lo que se resta a cada muestra del periodo para que el pulso, ya
    /// muestreado, sume cero (véase `nuevo_periodo`).
    cc_pulso: f32,
    arrastre: f32,
    alterno: bool,
    hay_periodo: bool,
    azar: Azar,
    tiempo: f64,
    // Cuadros para la interpolación.
    actual: Cuadro,
    iniciado: bool,
    // Ganancias en curso (lineales).
    g_asp: f32,
    g_par: [f32; NF],
    g_dir: f32,
    g_alta: f32,
    volumen: f32,
    // Salida.
    cc_x: f32,
    cc_y: f32,
    realce_x: f32,
    /// Ecualización de graves y de presencia, y con qué ajustes está hecha.
    graves: Bicuadratico,
    presencia: Bicuadratico,
    con_presencia: bool,
    ecualizado: Option<(f32, f32)>,
    /// Lo que se multiplican la voz y los ruidos (`PESO_VOZ`, `PESO_RUIDO`).
    pesos: (f32, f32),
    bloque: Vec<f32>,
    /// Nivel de la banda alta en cada muestra de `bloque`.
    bloque_alta: Vec<f32>,
    conversor: Remuestreador,
    pub fuente: Fuente,
}

impl Sintetizador {
    pub fn nuevo(frecuencia_salida: u32) -> Self {
        let fm_salida = frecuencia_salida.clamp(8000, 48000);
        let fm = FM_BASE as f32;
        let mut s = Sintetizador {
            fm_salida,
            periodo: 1.0 / fm,
            cascada: [Resonador::default(); NF],
            paralelo: [Resonador::default(); NF],
            polo_nasal: Resonador::default(),
            cero_nasal: Antirresonador::default(),
            polo_traqueal: Resonador::default(),
            cero_traqueal: Antirresonador::default(),
            nasal: false,
            traqueal: false,
            inclinacion: Resonador::default(),
            inclinacion_activa: false,
            tabla_tl: tabla_inclinacion(fm),
            t: 0.0,
            dur_periodo: 0.0,
            dur_abierta: 0.0,
            retraso: 0.0,
            amp_pulso: 0.0,
            cc_pulso: 0.0,
            arrastre: 0.0,
            alterno: false,
            hay_periodo: false,
            azar: Azar::nuevo(0x1234_ABCD),
            tiempo: 0.0,
            actual: Cuadro::SILENCIO,
            iniciado: false,
            g_asp: 0.0,
            g_par: [0.0; NF],
            g_dir: 0.0,
            g_alta: 0.0,
            volumen: 1.0,
            cc_x: 0.0,
            cc_y: 0.0,
            realce_x: 0.0,
            graves: Bicuadratico::default(),
            presencia: Bicuadratico::default(),
            con_presencia: false,
            ecualizado: None,
            pesos: if fm_salida >= ANCHA_DESDE { (PESO_VOZ, PESO_RUIDO) } else { (1.0, 1.0) },
            bloque: Vec::with_capacity(256),
            bloque_alta: Vec::new(),
            conversor: Remuestreador::nuevo(FM_BASE, fm_salida),
            fuente: Fuente::default(),
        };
        s.coeficientes(&Cuadro::SILENCIO);
        s
    }

    /// Frecuencia de muestreo de la salida.
    pub fn frecuencia_muestreo(&self) -> u32 {
        self.fm_salida
    }

    /// Borra la memoria de los filtros (al empezar a hablar o tras cancelar).
    pub fn reiniciar(&mut self) {
        self.callar();
        self.arrastre = 0.0;
        self.alterno = false;
        self.azar = Azar::nuevo(0x1234_ABCD);
        self.tiempo = 0.0;
    }

    /// Deja todos los filtros sin memoria: lo siguiente parte del silencio.
    /// El azar y el reloj siguen, para que el ruido no se repita tras una pausa.
    fn callar(&mut self) {
        for r in self.cascada.iter_mut().chain(self.paralelo.iter_mut()) {
            r.limpiar();
        }
        self.polo_nasal.limpiar();
        self.cero_nasal.limpiar();
        self.polo_traqueal.limpiar();
        self.cero_traqueal.limpiar();
        self.inclinacion.limpiar();
        self.t = 0.0;
        self.dur_periodo = 0.0;
        self.hay_periodo = false;
        self.iniciado = false;
        self.cc_x = 0.0;
        self.cc_y = 0.0;
        self.realce_x = 0.0;
        self.graves.limpiar();
        self.presencia.limpiar();
        self.conversor.limpiar();
    }

    /// ¿Queda sonido sin cerrar? Lo hay desde el primer tramo hasta `apagar`.
    pub fn sonando(&self) -> bool {
        self.iniciado
    }

    /// Cierra lo dicho antes de un silencio. Durante `n` muestras internas el
    /// tracto se queda sin fuentes de sonido y se apaga solo, como una
    /// campana, en vez de cortarse con la onda todavía viva (eso es un
    /// chasquido). En la segunda mitad la salida baja además hasta el cero
    /// exacto. Después saca lo que quede en el conversor y deja los filtros
    /// sin memoria, de modo que lo siguiente parte del silencio.
    pub fn apagar(&mut self, n: usize, salida: &mut Vec<i16>) {
        if !self.iniciado {
            return;
        }
        if n > 0 {
            let mut c = self.actual;
            (c.av, c.ah, c.af, c.ab) = (0.0, 0.0, 0.0, 0.0);
            c.a = [0.0; NF];
            self.preparar(&c);
            self.fijar_ganancias(&c);
            self.coeficientes(&c);
            self.subbloque(&c, &c, n);
            let desde = n / 2;
            let largo = (n - desde) as f32;
            for i in desde..n {
                let g = 0.5 * (1.0 + (PI * (i - desde + 1) as f32 / largo).cos());
                self.bloque[i] *= g;
                if let Some(a) = self.bloque_alta.get_mut(i) {
                    *a *= g;
                }
            }
            // El último valor es cero exacto, sin depender del redondeo.
            self.bloque[n - 1] = 0.0;
            self.entregar(c, salida);
        }
        self.vaciar(salida);
        self.callar();
    }

    fn coeficientes(&mut self, c: &Cuadro) {
        let t = self.periodo;
        let tope = FM_BASE as f32 * 0.4535; // 5000 Hz
        for i in 0..NF {
            let f = c.f[i].clamp(60.0, tope);
            if c.b[i] <= 0.0 {
                // Formante que esta voz no tiene: deja pasar la señal tal cual.
                (self.cascada[i].a, self.cascada[i].b, self.cascada[i].c) = (1.0, 0.0, 0.0);
            } else {
                self.cascada[i].fijar(f, c.b[i].clamp(20.0, 4000.0), t);
            }
            self.paralelo[i].fijar(f, c.bf[i].clamp(20.0, 4000.0), t);
        }
        self.nasal = (c.fnp - c.fnz).abs() > 0.5 || (c.bnp - c.bnz).abs() > 0.5;
        if self.nasal {
            self.polo_nasal.fijar(c.fnp.clamp(60.0, tope), c.bnp.clamp(20.0, 4000.0), t);
            self.cero_nasal.fijar(c.fnz.clamp(60.0, tope), c.bnz.clamp(20.0, 4000.0), t);
        }
        self.traqueal = (c.ftp - c.ftz).abs() > 0.5 || (c.btp - c.btz).abs() > 0.5;
        if self.traqueal {
            self.polo_traqueal.fijar(c.ftp.clamp(60.0, tope), c.btp.clamp(20.0, 4000.0), t);
            self.cero_traqueal.fijar(c.ftz.clamp(60.0, tope), c.btz.clamp(20.0, 4000.0), t);
        }
    }

    /// Prepara el siguiente periodo glotal con los valores de `c`.
    fn nuevo_periodo(&mut self, c: &Cuadro) {
        let fu = self.fuente;
        let fm = FM_BASE as f32;
        let mut f0 = c.f0.clamp(25.0, 1800.0);
        if fu.temblor > 0.0 {
            let t = self.tiempo as f32;
            f0 *= 1.0
                + fu.temblor
                    * 0.012
                    * ((2.0 * PI * 12.7 * t).sin() + (2.0 * PI * 7.1 * t).sin() + (2.0 * PI * 4.7 * t).sin());
        }
        let mut amp = db(c.av);
        if fu.aspereza > 0.0 {
            f0 *= 1.0 + fu.aspereza * 0.06 * self.azar.uniforme();
            amp *= 1.0 + fu.aspereza * 0.25 * self.azar.uniforme();
        }
        let oq = (c.oq * 0.01).clamp(0.1, 1.0);
        let exacto = fm / f0;
        let (periodo, abierta);
        if fu.afinado {
            periodo = exacto;
            abierta = exacto * oq;
        } else {
            // Rejilla de muestras con arrastre de la fracción, como en los
            // sintetizadores clásicos: el periodo es un número entero de
            // muestras y el error se compensa en el siguiente.
            // El tramo abierto descuenta la misma fracción.
            let p = (exacto - self.arrastre).ceil().max(2.0);
            abierta = (exacto * oq + 0.499 - self.arrastre).floor().clamp(1.0, p);
            self.arrastre += p - exacto;
            periodo = p;
        }
        // Diplofonía: un periodo sí y otro no, el pulso llega tarde y débil.
        let di = (c.di * 0.01).clamp(0.0, 1.0);
        self.retraso = 0.0;
        if di > 0.0 {
            if self.alterno {
                let r = di * (periodo - abierta);
                self.retraso = if fu.afinado { r } else { r.floor() };
                amp *= 1.0 - di;
            }
            self.alterno = !self.alterno;
        } else {
            self.alterno = false;
        }
        self.dur_periodo = periodo;
        self.dur_abierta = abierta;
        self.amp_pulso = amp * K_VOZ * self.pesos.0;
        // El pulso muestreado no suma cero del todo: le sobran amp·6·(N−1)/N
        // por periodo (N, las muestras con la glotis abierta), y eso es una
        // componente continua. Se quita aquí, repartida por todo el periodo:
        // los armónicos no cambian. Quitarla a la salida con un filtro pasa
        // altos dejaba, al callar la voz, una cola lenta de decenas de ms
        // donde tiene que haber silencio (el cierre de una «p», una pausa).
        self.cc_pulso = if fu.afinado { 0.0 } else { self.amp_pulso * 6.0 * (abierta - 1.0) / (abierta * periodo) };
        self.hay_periodo = true;
        // Inclinación espectral: se fija al abrirse la glotis.
        let tl = c.tl.clamp(0.0, 35.0);
        if tl >= 0.5 {
            let i = (tl.floor() as usize).min(34);
            let u = tl - i as f32;
            let ((bw0, g0), (bw1, g1)) = (self.tabla_tl[i], self.tabla_tl[i + 1]);
            let bw = bw0 * (1.0 - u) + bw1 * u;
            self.inclinacion.fijar(0.375 * bw, bw, self.periodo);
            self.inclinacion.a *= g0 * (1.0 - u) + g1 * u;
            self.inclinacion_activa = true;
        } else {
            self.inclinacion_activa = false;
        }
    }

    /// Genera `n` muestras internas (a 11 025 Hz) avanzando desde el cuadro
    /// anterior hasta `siguiente`, y añade a `salida` el sonido ya convertido
    /// a la frecuencia de salida.
    pub fn generar(&mut self, siguiente: &Cuadro, n: usize, salida: &mut Vec<i16>) {
        if n == 0 {
            return;
        }
        self.preparar(siguiente);
        let ini = self.actual;
        let fin = *siguiente;
        let inv = 1.0 / n as f32;
        let mut pos = 0usize;
        while pos < n {
            let m = SUBBLOQUE.min(n - pos);
            let c0 = mezclar(&ini, &fin, pos as f32 * inv);
            let c1 = mezclar(&ini, &fin, (pos + m) as f32 * inv);
            self.coeficientes(&c0);
            self.subbloque(&c0, &c1, m);
            pos += m;
        }
        self.entregar(fin, salida);
    }

    /// Genera `n` muestras internas con los valores de `c` quietos. Todo salta
    /// al empezar, menos los formantes, que tardan `SALTO` muestras.
    pub fn sostener(&mut self, c: &Cuadro, n: usize, salida: &mut Vec<i16>) {
        if n == 0 {
            return;
        }
        let primero = !self.iniciado;
        self.preparar(c);
        let c = *c;
        self.fijar_ganancias(&c);
        let (cascada, polo_n, cero_n) = (self.cascada, self.polo_nasal, self.cero_nasal);
        let (polo_t, cero_t) = (self.polo_traqueal, self.cero_traqueal);
        let (nasal, traqueal) = (self.nasal, self.traqueal);
        self.coeficientes(&c);
        let mut hecho = 0usize;
        if !primero && (self.actual.f, self.actual.b) != (c.f, c.b) || nasal && self.nasal || traqueal && self.traqueal {
            let (cascada1, polo_n1, cero_n1) = (self.cascada, self.polo_nasal, self.cero_nasal);
            let (polo_t1, cero_t1) = (self.polo_traqueal, self.cero_traqueal);
            while hecho + 1 < SALTO && hecho < n {
                let u = (hecho + 1) as f32 / SALTO as f32;
                for k in 0..NF {
                    self.cascada[k].entre(&cascada[k], &cascada1[k], u);
                }
                if nasal && self.nasal {
                    self.polo_nasal.entre(&polo_n, &polo_n1, u);
                    self.cero_nasal.entre(&cero_n, &cero_n1, u);
                }
                if traqueal && self.traqueal {
                    self.polo_traqueal.entre(&polo_t, &polo_t1, u);
                    self.cero_traqueal.entre(&cero_t, &cero_t1, u);
                }
                self.subbloque(&c, &c, 1);
                hecho += 1;
            }
            let fijar = |r: &mut Resonador, v: &Resonador| (r.a, r.b, r.c) = (v.a, v.b, v.c);
            let fijar_cero = |r: &mut Antirresonador, v: &Antirresonador| (r.a, r.b, r.c) = (v.a, v.b, v.c);
            for k in 0..NF {
                fijar(&mut self.cascada[k], &cascada1[k]);
            }
            fijar(&mut self.polo_nasal, &polo_n1);
            fijar_cero(&mut self.cero_nasal, &cero_n1);
            fijar(&mut self.polo_traqueal, &polo_t1);
            fijar_cero(&mut self.cero_traqueal, &cero_t1);
        }
        if hecho < n {
            self.subbloque(&c, &c, n - hecho);
        }
        self.entregar(c, salida);
    }

    /// Pone de golpe las ganancias de ruido de un cuadro.
    fn fijar_ganancias(&mut self, c: &Cuadro) {
        (self.g_asp, self.g_par, self.g_dir) = self.ganancias(c);
        self.g_alta = if self.con_alta() { self.nivel_alta(&self.g_par, self.g_dir, c.f[4]) } else { 0.0 };
    }

    /// Lo que hay que tener listo antes de un tramo: el primer cuadro tras
    /// el silencio y la ecualización que pida el usuario.
    fn preparar(&mut self, siguiente: &Cuadro) {
        if !self.iniciado {
            self.actual = *siguiente;
            self.volumen = siguiente.ganancia;
            self.g_asp = 0.0;
            self.g_par = [0.0; NF];
            self.g_dir = 0.0;
            self.g_alta = 0.0;
            self.iniciado = true;
        }
        let fu = self.fuente;
        if self.ecualizado != Some((fu.graves, fu.extendidos)) {
            let fm = FM_BASE as f32;
            self.graves = self.graves.sin_perder_memoria(Bicuadratico::estante_grave(260.0, fu.graves, fm));
            let (f, q, ancha) = PRESENCIA;
            let ancha = if self.fm_salida >= ANCHA_DESDE { ancha } else { 0.0 };
            self.presencia = self.presencia.sin_perder_memoria(Bicuadratico::estante_agudo(f, q, ancha + 3.0 * fu.extendidos, fm));
            self.con_presencia = ancha + fu.extendidos > 0.0;
            if let Some(alta) = self.conversor.alta.as_mut() {
                alta.abrir(fu.extendidos);
            }
            self.ecualizado = Some((fu.graves, fu.extendidos));
        }
        self.bloque.clear();
        self.bloque_alta.clear();
    }

    /// Cierra un tramo: convierte `bloque` a la frecuencia de salida.
    fn entregar(&mut self, fin: Cuadro, salida: &mut Vec<i16>) {
        self.actual = fin;
        let clasico = self.fuente.agudos_clasicos;
        let bloque = std::mem::take(&mut self.bloque);
        self.conversor.procesar(&bloque, &self.bloque_alta, salida, clasico);
        self.bloque = bloque;
    }

    /// Empuja silencio por el conversor para que salga la cola del filtro.
    pub fn vaciar(&mut self, salida: &mut Vec<i16>) {
        let n = self.conversor.retardo();
        if n > 0 {
            let ceros = vec![0f32; n];
            let clasico = self.fuente.agudos_clasicos;
            self.conversor.procesar(&ceros, &[], salida, clasico);
        }
    }

    /// Nivel con que la fricación llega al empalme con la banda alta.
    fn nivel_alta(&self, par: &[f32; NF], dir: f32, f5: f32) -> f32 {
        if dir <= 0.0 && par.iter().all(|&g| g <= 0.0) {
            return 0.0;
        }
        let (s, c) = (2.0 * PI * EMPALME * self.periodo).sin_cos();
        let (s2, c2) = (2.0 * s * c, 2.0 * c * c - 1.0);
        // El paso directo solo (la «f», la «z») es un ruido llano, y no sigue
        // por arriba con toda su fuerza.
        let llano = if par.iter().all(|&g| g <= 0.0) { 0.5 } else { 1.0 };
        let (mut re, mut im, mut signo) = (-llano * dir, 0.0f32, 1.0f32);
        for (r, &g) in self.paralelo.iter().zip(par) {
            // Respuesta del resonador: A / (1 − B·z⁻¹ − C·z⁻²).
            let (x, y) = (1.0 - r.b * c - r.c * c2, r.b * s + r.c * s2);
            let k = signo * g * r.a / (x * x + y * y);
            re += k * x;
            im -= k * y;
            signo = -signo;
        }
        // El realce de agudos y la presencia también suben el empalme; con los
        // agudos extendidos, algo más de lo que daría una prolongación natural.
        let e = self.fuente.extendidos;
        // En los tractos pequeños el quinto formante sube hasta el empalme y lo
        // hincha; lo que hay por encima no crece con él.
        let subida = (3900.0 / f5.max(3900.0)).powf(3.5);
        subida * 16.0 * (re * re + im * im).sqrt() * (1.0 + 1.8 * self.fuente.realce) * (1.4 + 0.9 * e)
    }

    /// ¿Hay que calcular la banda alta de las consonantes?
    fn con_alta(&self) -> bool {
        self.conversor.alta.is_some()
    }

    /// Ganancias lineales de un cuadro: aspiración, rama en paralelo y paso directo.
    fn ganancias(&self, c: &Cuadro) -> (f32, [f32; NF], f32) {
        let (de_voz, de_ruido) = (K_ASP * self.pesos.0, K_FRIC * self.pesos.1);
        let soplo = if c.ah > 0.0 { c.ah + BASE_RUIDO } else { 0.0 };
        let asp = if self.fuente.susurro { db(soplo.max(c.av - 12.0)) } else { db(soplo) } * de_voz;
        let nivel = |a: f32| if c.af > 0.0 && a > 0.0 { db(c.af + a + BASE_RUIDO + c.realce) * de_ruido } else { 0.0 };
        (asp, c.a.map(nivel), nivel(c.ab))
    }

    /// Hace `n` muestras con los coeficientes ya puestos. Las ganancias de
    /// ruido van en línea recta desde donde estaban hasta las de `c1`.
    fn subbloque(&mut self, c0: &Cuadro, c1: &Cuadro, n: usize) {
        let fu = self.fuente;
        let (asp1, par1, dir1) = self.ganancias(c1);
        let con_alta = self.con_alta();
        let alta1 = if con_alta { self.nivel_alta(&par1, dir1, c1.f[4]) } else { 0.0 };
        let inv = 1.0 / n as f32;
        let d_asp = (asp1 - self.g_asp) * inv;
        let mut d_par = [0f32; NF];
        for k in 0..NF {
            d_par[k] = (par1[k] - self.g_par[k]) * inv;
        }
        let d_dir = (dir1 - self.g_dir) * inv;
        let d_alta = (alta1 - self.g_alta) * inv;
        let d_vol = (c1.ganancia - self.volumen) * inv;
        let hay_fric = dir1 > 0.0
            || self.g_dir > 0.0
            || par1.iter().chain(&self.g_par).any(|&x| x > 0.0)
            // Cerrado el ruido, los resonadores se apagan a su paso.
            || self.paralelo.iter().any(|r| r.y1.abs() + r.y2.abs() > INAUDIBLE);
        if !hay_fric {
            self.paralelo.iter_mut().for_each(Resonador::limpiar);
        }
        let sonoro = c0.av > 0.0 && !fu.susurro;

        for i in 0..n {
            let u = i as f32 * inv;
            // --- Fuente sonora ---
            let mut voz = 0.0f32;
            let mut cerrada = true;
            if sonoro || self.hay_periodo {
                if !self.hay_periodo || self.t >= self.dur_periodo {
                    if self.hay_periodo {
                        self.t -= self.dur_periodo;
                    } else {
                        self.t = 0.0;
                    }
                    if sonoro {
                        let c = mezclar(c0, c1, u);
                        self.nuevo_periodo(&c);
                    } else {
                        self.hay_periodo = false;
                        self.t = 0.0;
                    }
                }
                if self.hay_periodo {
                    let tp = self.t - self.retraso;
                    if tp >= 0.0 && tp < self.dur_abierta {
                        let x = tp / self.dur_abierta;
                        voz = self.amp_pulso * 36.0 * x * (0.666_667 - x);
                        cerrada = false;
                    } else if fu.afinado && tp >= self.dur_abierta && tp < self.dur_abierta + 1.0 {
                        // Corrección del escalón de cierre cuando cae entre
                        // dos muestras (solo en canto, con periodos exactos).
                        let d = tp - self.dur_abierta;
                        voz = -self.amp_pulso * 12.0 * (1.0 - d) * (1.0 - d) * 0.5;
                    }
                    voz -= self.cc_pulso;
                    self.t += 1.0;
                }
            }
            if self.inclinacion_activa {
                voz = self.inclinacion.paso(voz + 1.0e-18);
            }

            // --- Ruido ---
            let mut ruido = self.azar.uniforme();
            if sonoro && cerrada {
                ruido *= 0.5;
            }

            // --- Rama en cascada ---
            let mut y = voz + ruido * self.g_asp + 1.0e-18;
            if self.nasal {
                y = self.polo_nasal.paso(y);
                y = self.cero_nasal.paso(y);
            }
            if self.traqueal {
                y = self.polo_traqueal.paso(y);
                y = self.cero_traqueal.paso(y);
            }
            for k in (0..NF).rev() {
                y = self.cascada[k].paso(y);
            }

            // --- Rama en paralelo (fricación y explosiones) ---
            if hay_fric {
                let fr = ruido * 16.0;
                let mut signo = 1.0f32;
                for k in 0..NF {
                    if self.g_par[k] > 0.0 || self.paralelo[k].y1 != 0.0 {
                        y += self.paralelo[k].paso_g(fr, signo * self.g_par[k]);
                    }
                    signo = -signo;
                }
                y -= fr * self.g_dir;
            }

            // --- Salida: aplica el realce, los tonos y el volumen ---
            // En el habla la voz ya sale sin continua (`cc_pulso`). En el
            // canto los pulsos caen entre muestras y se filtra aquí.
            let sal = if fu.afinado { y - self.cc_x + 0.995 * self.cc_y } else { y };
            self.cc_x = y;
            self.cc_y = sal;
            let mut realzada = sal + fu.realce * 0.9 * (sal - self.realce_x);
            self.realce_x = sal;
            if fu.graves != 0.0 {
                realzada = self.graves.paso(realzada);
            }
            if self.con_presencia {
                realzada = self.presencia.paso(realzada);
            }
            self.bloque.push(realzada * self.volumen);
            if con_alta {
                let g = self.g_alta * if sonoro && cerrada { 0.5 } else { 1.0 };
                self.bloque_alta.push(g * self.volumen);
                self.g_alta += d_alta;
            }

            self.g_asp += d_asp;
            for k in 0..NF {
                self.g_par[k] += d_par[k];
            }
            self.g_dir += d_dir;
            self.volumen += d_vol;
        }
        self.g_asp = asp1;
        self.g_par = par1;
        self.g_dir = dir1;
        self.g_alta = alta1;
        self.volumen = c1.ganancia;
        self.tiempo += n as f64 * self.periodo as f64;
        if self.tiempo > 3600.0 {
            self.tiempo -= 3600.0;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Medio segundo de un cuadro fijo y otro medio de silencio.
    fn sonar(c: Cuadro, fm: u32) -> Vec<i16> {
        let mut s = Sintetizador::nuevo(fm);
        let mut x = Vec::new();
        for _ in 0..100 {
            s.sostener(&c, 55, &mut x);
        }
        for _ in 0..100 {
            s.sostener(&Cuadro::SILENCIO, 55, &mut x);
        }
        s.vaciar(&mut x);
        x
    }

    /// Nivel en dB de una banda, sumando la transformada en frecuencias sueltas.
    fn banda(x: &[i16], fm: u32, de: f32, a: f32) -> f32 {
        let mut e = 0.0f64;
        let mut f = de;
        while f < a {
            let w = 2.0 * std::f64::consts::PI * f as f64 / fm as f64;
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (k, &v) in x.iter().enumerate() {
                let h = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * k as f64 / x.len() as f64).cos();
                re += v as f64 * h * (w * k as f64).cos();
                im += v as f64 * h * (w * k as f64).sin();
            }
            e += (re * re + im * im) / (x.len() as f64).powi(2);
            f += 10.0;
        }
        10.0 * e.log10() as f32
    }

    fn vocal() -> Cuadro {
        Cuadro { av: 60.0, f: [650.0, 1300.0, 2500.0, 3500.0, 3900.0], ..Cuadro::SILENCIO }
    }

    fn ese() -> Cuadro {
        Cuadro { af: 50.0, a: [0.0, 0.0, 30.0, 50.0, 55.0], ..Cuadro::SILENCIO }
    }

    #[test]
    fn la_inclinacion_se_mide_entre_300_y_3000() {
        // Con TL la voz conserva los 300 Hz y pierde a 3 kHz justo eso.
        for (db, &(bw, x)) in tabla_inclinacion(11025.0).iter().enumerate().skip(1) {
            let g = |f: f32| {
                let w = 2.0 * PI * f / 11025.0;
                let r = (-PI * bw / 11025.0).exp();
                let (b, c) = (2.0 * r * (2.0 * PI * 0.375 * bw / 11025.0).cos(), -r * r);
                let (re, im) = (1.0 - b * w.cos() - c * (2.0 * w).cos(), b * w.sin() + c * (2.0 * w).sin());
                20.0 * (x * (1.0 - b - c) / (re * re + im * im).sqrt()).log10()
            };
            assert!(g(300.0).abs() < 0.05, "TL {db}: {} dB a 300 Hz", g(300.0));
            assert!((g(3000.0) + db as f32).abs() < 0.3, "TL {db}: {} dB a 3 kHz", g(3000.0));
        }
    }

    #[test]
    fn el_ruido_crece_con_af_sin_tope() {
        // Cada 6 dB de AF son 6 dB de sonido, también en las eses más fuertes.
        let nivel = |af: f32| banda(&sonar(Cuadro { af, ..ese() }, 11025)[1000..5000], 11025, 3000.0, 4500.0);
        for af in [38.0, 44.0, 50.0] {
            let d = nivel(af + 6.0) - nivel(af);
            assert!((d - 6.0).abs() < 0.7, "de {af} a {}: {d} dB", af + 6.0);
        }
    }

    #[test]
    fn al_callar_queda_silencio_exacto() {
        for fm in [8000, 11025, 16000, 22050, 32000, 44100, 48000] {
            for c in [vocal(), ese(), Cuadro { tl: 25.0, ..vocal() }] {
                let x = sonar(c, fm);
                let mudo = &x[(fm as usize * 7 / 10)..];
                assert!(mudo.iter().all(|&v| v == 0), "a {fm} Hz queda sonando {:?}", mudo.iter().map(|v| v.unsigned_abs()).max());
            }
        }
    }

    #[test]
    fn desde_16_khz_la_voz_gana_presencia() {
        // Lo mismo que hace Reloq-C: entre 3 y 5 kHz, unos 4 dB más que a 11025; por debajo, casi igual.
        let nivel = |fm: u32, de: f32, a: f32| {
            let x = sonar(vocal(), fm);
            banda(&x[fm as usize / 10..fm as usize * 4 / 10], fm, de, a)
        };
        for fm in [16000, 22050, 48000] {
            let (grave, agudo) = (nivel(fm, 100.0, 2000.0) - nivel(11025, 100.0, 2000.0), nivel(fm, 3000.0, 4500.0) - nivel(11025, 3000.0, 4500.0));
            assert!((-1.6..0.2).contains(&grave), "{fm} Hz: {grave} dB en los graves");
            assert!((2.5..6.0).contains(&agudo), "{fm} Hz: {agudo} dB en los agudos");
        }
    }
}
