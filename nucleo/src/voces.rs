//! Voces (personajes) y ajustes configurables por el usuario.

/// Definición de una voz: rasgos fijos del hablante, en la misma escala de
/// 0 a 100 que usan los ajustes.
#[derive(Clone, Copy, Debug)]
pub struct Voz {
    pub id: &'static str,
    pub nombre: &'static str,
    /// Descripción breve en español e inglés.
    pub descripcion: [&'static str; 2],
    /// Tracto vocal: 0 = hombre, 1 = mujer, 2 = niño.
    pub genero: u8,
    /// Tamaño de la cabeza (50 = normal; más = voz más honda).
    pub cabeza: i32,
    /// Tono de base (65 ≈ 118 Hz, 81 ≈ 205 Hz).
    pub tono: i32,
    /// Amplitud de la entonación (0 = monótona).
    pub inflexion: i32,
    /// Rugosidad: voz cascada.
    pub rugosidad: i32,
    /// Soplo: voz velada; 100 = susurro.
    pub soplo: i32,
    /// Ondulación lenta del tono, 0 a 1.
    pub temblor: f32,
}

/// Lista de voces incluidas. La primera es la predeterminada.
pub const VOCES: &[Voz] = &[
    Voz {
        id: "tiresias", nombre: "Tiresias", descripcion: ["Hombre adulto, voz clara y firme", "Adult male, clear and firm"],
        genero: 0, cabeza: 50, tono: 65, inflexion: 30, rugosidad: 0, soplo: 0, temblor: 0.0,
    },
    Voz {
        id: "manto", nombre: "Manto", descripcion: ["Mujer adulta", "Adult female"],
        genero: 1, cabeza: 50, tono: 81, inflexion: 30, rugosidad: 0, soplo: 50, temblor: 0.0,
    },
    Voz {
        id: "icaro", nombre: "Ícaro", descripcion: ["Niño", "Child"],
        genero: 2, cabeza: 22, tono: 93, inflexion: 35, rugosidad: 0, soplo: 0, temblor: 0.0,
    },
    Voz {
        id: "atlas", nombre: "Atlas", descripcion: ["Hombre de voz grave y honda", "Deep, low male"],
        genero: 0, cabeza: 86, tono: 56, inflexion: 47, rugosidad: 0, soplo: 0, temblor: 0.0,
    },
    Voz {
        id: "orfeo", nombre: "Orfeo", descripcion: ["Hombre joven, algo más agudo", "Young male, slightly higher"],
        genero: 0, cabeza: 50, tono: 69, inflexion: 34, rugosidad: 0, soplo: 0, temblor: 0.0,
    },
    Voz {
        id: "dafne", nombre: "Dafne", descripcion: ["Mujer joven, voz suave", "Young female, soft"],
        genero: 1, cabeza: 56, tono: 89, inflexion: 35, rugosidad: 0, soplo: 40, temblor: 0.0,
    },
    Voz {
        id: "hecuba", nombre: "Hécuba", descripcion: ["Mujer mayor", "Elderly female"],
        genero: 1, cabeza: 45, tono: 68, inflexion: 30, rugosidad: 3, soplo: 40, temblor: 0.0,
    },
    Voz {
        id: "nestor", nombre: "Néstor", descripcion: ["Hombre mayor, voz cascada", "Elderly male, creaky"],
        genero: 0, cabeza: 30, tono: 61, inflexion: 44, rugosidad: 18, soplo: 20, temblor: 0.0,
    },
    Voz {
        id: "eco", nombre: "Eco", descripcion: ["Voz susurrada, sin sonoridad", "Whispered voice"],
        genero: 0, cabeza: 46, tono: 65, inflexion: 30, rugosidad: 0, soplo: 100, temblor: 0.0,
    },
    Voz {
        id: "talos", nombre: "Talos", descripcion: ["Voz monótona de tono fijo, tipo robot", "Monotone, fixed-pitch robot voice"],
        genero: 0, cabeza: 55, tono: 62, inflexion: 0, rugosidad: 0, soplo: 0, temblor: 0.0,
    },
];

/// Tono de base en Hz para un valor de 0 a 100.
pub fn tono_hz(t: f32) -> f32 {
    // Ajuste (error menor de 0,1 Hz) de la escala clásica medida punto a
    // punto: 40 Hz en 0, 78,6 en 50, 118,9 en 65 y 422 en 100.
    let x = t.clamp(0.0, 100.0) / 100.0;
    const C: [f32; 6] = [0.53545, 1.03848, 0.85324, 2.01719, -3.30517, 1.21735];
    let mut p = 0.0;
    for c in C.iter().rev() {
        p = (p + c) * x;
    }
    40.0 * p.exp()
}

pub fn buscar_voz(id: &str) -> Option<&'static Voz> {
    let id = id.trim().to_ascii_lowercase();
    VOCES.iter().find(|v| v.id == id)
}

/// Identificadores de los parámetros numéricos (estables: forman parte de la API).
pub mod param {
    pub const VELOCIDAD: i32 = 1;
    pub const TONO: i32 = 2;
    pub const ENTONACION: i32 = 3;
    pub const VOLUMEN: i32 = 4;
    pub const CABEZA: i32 = 5;
    pub const ASPEREZA: i32 = 6;
    pub const SOPLO: i32 = 7;
    pub const BRILLO: i32 = 8;
    pub const PAUSAS: i32 = 9;
    pub const CLARIDAD: i32 = 10;
    pub const TEMBLOR: i32 = 11;
    pub const ACELERAR: i32 = 12;
    pub const PUNTUACION: i32 = 13;
    pub const EMOJIS: i32 = 14;
    pub const NUMEROS: i32 = 15;
    pub const MAYUSCULAS_TONO: i32 = 16;
    pub const FRECUENCIA_MUESTREO: i32 = 17;
    /// Cuánto se desarrolla lo escrito: véase `lectura`.
    pub const ABREVIATURAS: i32 = 18;
    pub const DELETREO_FONETICO: i32 = 19;
    pub const TONOS_PIEL: i32 = 20;
    pub const PAUSA_FRASE: i32 = 21;
    pub const PAUSA_COMA: i32 = 22;
    pub const REPETICIONES: i32 = 23;
    pub const ENFASIS: i32 = 24;
    pub const DECIR_MAYUSCULA: i32 = 26;
    pub const SIGLAS: i32 = 27;
    pub const TENSION: i32 = 28;
    pub const AGUDOS_CLASICOS: i32 = 29;
    pub const EXTRANJERISMOS: i32 = 30;
    /// Agudos por encima de los de la voz clásica, para altavoces y auriculares buenos.
    pub const AGUDOS_EXTENDIDOS: i32 = 31;
    pub const GRAVES: i32 = 32;
    /// 0: cada idioma pregunta a su manera; 1: el final siempre sube.
    pub const PREGUNTAS: i32 = 33;
    /// Los números con esta cantidad de cifras o más se dicen cifra a cifra. 0: nunca.
    pub const CIFRAS_DESDE: i32 = 34;
    /// 0: la voz cambia por pasos, como las clásicas; 1: se desliza sin saltos.
    pub const TRANSICIONES: i32 = 35;
    /// Velocidad de las letras sueltas y del deletreo, en tanto por ciento de la de lectura.
    pub const VELOCIDAD_DELETREO: i32 = 36;
    pub const ULTIMO: i32 = 36;
}

/// Valores de `param::ABREVIATURAS`: cómo se lee lo que está escrito en corto.
pub mod lectura {
    /// Tal como está escrito: «1 km» es «uno ka eme» y «12/11/2026», tres números.
    pub const LITERAL: i32 = 0;
    /// Como la voz clásica: «5 km» son kilómetros y «Dr.», doctor, pero «1 GB» es
    /// «uno ge be» y «Ctrl» se deletrea.
    pub const CLASICA: i32 = 1;
    /// Todo desarrollado: «1 gigabyte», «10 dólares» por «10 USD», «control» por «Ctrl».
    pub const COMPLETA: i32 = 2;
}

/// Ganancia lineal de un volumen de 0 a 100. Hasta 92 sigue la escala de los
/// sintetizadores clásicos (algo menos de un tercio de decibelio por punto y,
/// desde 80, en línea recta), para que el mismo número suene igual de fuerte.
/// De ahí a 100 sube 6 dB, más que ellos, y con 0 calla del todo.
pub fn ganancia(volumen: i32) -> f32 {
    const EN_80: f32 = 0.4926;
    let v = volumen as f32;
    if v > 92.0 {
        10f32.powf(0.3 * (v - 92.0) / 8.0)
    } else if v > 80.0 {
        EN_80 + (1.0 - EN_80) * (v - 80.0) / 12.0
    } else {
        EN_80 * 10f32.powf(0.015_25 * (v - 80.0)) * (v / 5.0).clamp(0.0, 1.0)
    }
}

/// Información de un parámetro para construir interfaces de configuración.
pub struct InfoParam {
    pub id: i32,
    pub clave: &'static str,
    pub min: i32,
    pub max: i32,
    pub defecto: i32,
}

pub const PARAMETROS: &[InfoParam] = &[
    InfoParam { id: param::VELOCIDAD, clave: "velocidad", min: 0, max: 250, defecto: 50 },
    InfoParam { id: param::TONO, clave: "tono", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::ENTONACION, clave: "entonacion", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::VOLUMEN, clave: "volumen", min: 0, max: 100, defecto: 92 },
    InfoParam { id: param::CABEZA, clave: "cabeza", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::ASPEREZA, clave: "aspereza", min: 0, max: 100, defecto: 0 },
    InfoParam { id: param::SOPLO, clave: "soplo", min: 0, max: 100, defecto: 0 },
    InfoParam { id: param::BRILLO, clave: "brillo", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::PAUSAS, clave: "pausas", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::CLARIDAD, clave: "claridad", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::TEMBLOR, clave: "temblor", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::ACELERAR, clave: "acelerar", min: 0, max: 1, defecto: 0 },
    InfoParam { id: param::PUNTUACION, clave: "puntuacion", min: 0, max: 3, defecto: 1 },
    InfoParam { id: param::EMOJIS, clave: "emojis", min: 0, max: 1, defecto: 1 },
    InfoParam { id: param::NUMEROS, clave: "numeros", min: 0, max: 2, defecto: 0 },
    InfoParam { id: param::MAYUSCULAS_TONO, clave: "mayusculas_tono", min: 0, max: 100, defecto: 0 },
    InfoParam { id: param::FRECUENCIA_MUESTREO, clave: "frecuencia_muestreo", min: 8000, max: 48000, defecto: 22050 },
    InfoParam { id: param::ABREVIATURAS, clave: "abreviaturas", min: 0, max: 2, defecto: 1 },
    InfoParam { id: param::DELETREO_FONETICO, clave: "deletreo_fonetico", min: 0, max: 1, defecto: 0 },
    InfoParam { id: param::TONOS_PIEL, clave: "tonos_piel", min: 0, max: 1, defecto: 1 },
    InfoParam { id: param::PAUSA_FRASE, clave: "pausa_frase", min: 0, max: 300, defecto: 50 },
    InfoParam { id: param::PAUSA_COMA, clave: "pausa_coma", min: 0, max: 300, defecto: 50 },
    InfoParam { id: param::REPETICIONES, clave: "repeticiones", min: 0, max: 1, defecto: 1 },
    InfoParam { id: param::ENFASIS, clave: "enfasis", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::DECIR_MAYUSCULA, clave: "decir_mayuscula", min: 0, max: 1, defecto: 0 },
    InfoParam { id: param::SIGLAS, clave: "siglas", min: 0, max: 1, defecto: 1 },
    InfoParam { id: param::TENSION, clave: "tension", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::AGUDOS_CLASICOS, clave: "agudos_clasicos", min: 0, max: 1, defecto: 0 },
    InfoParam { id: param::EXTRANJERISMOS, clave: "extranjerismos", min: 0, max: 1, defecto: 1 },
    InfoParam { id: param::AGUDOS_EXTENDIDOS, clave: "agudos_extendidos", min: 0, max: 100, defecto: 0 },
    InfoParam { id: param::GRAVES, clave: "graves", min: 0, max: 100, defecto: 50 },
    InfoParam { id: param::PREGUNTAS, clave: "preguntas", min: 0, max: 2, defecto: 2 },
    InfoParam { id: param::CIFRAS_DESDE, clave: "cifras_desde", min: 0, max: 20, defecto: 0 },
    InfoParam { id: param::TRANSICIONES, clave: "transiciones", min: 0, max: 1, defecto: 0 },
    InfoParam { id: param::VELOCIDAD_DELETREO, clave: "velocidad_deletreo", min: 25, max: 200, defecto: 100 },
];

/// Ajustes del usuario. Todos son enteros para que la API sea uniforme.
#[derive(Clone, Debug)]
pub struct Ajustes {
    valores: [i32; (param::ULTIMO + 1) as usize],
}

impl Default for Ajustes {
    fn default() -> Self {
        let mut valores = [0; (param::ULTIMO + 1) as usize];
        for p in PARAMETROS {
            valores[p.id as usize] = p.defecto;
        }
        Ajustes { valores }
    }
}

impl Ajustes {
    pub fn leer(&self, id: i32) -> i32 {
        if (1..=param::ULTIMO).contains(&id) {
            self.valores[id as usize]
        } else {
            -1
        }
    }
    /// Fija un parámetro recortándolo a su rango. Devuelve `false` si no existe.
    pub fn fijar(&mut self, id: i32, valor: i32) -> bool {
        match PARAMETROS.iter().find(|p| p.id == id) {
            Some(p) => {
                self.valores[id as usize] = valor.clamp(p.min, p.max);
                true
            }
            None => false,
        }
    }
    /// Valor normalizado 0..1 de un parámetro de 0 a 100.
    #[inline]
    pub fn n(&self, id: i32) -> f32 {
        self.leer(id) as f32 / 100.0
    }
    #[inline]
    pub fn si(&self, id: i32) -> bool {
        self.leer(id) != 0
    }
    /// Multiplicador de velocidad (1 = ritmo normal, unas 176 palabras por
    /// minuto, con el valor 50). La escala es la clásica de 0 a 250: 100 son
    /// unas 2,7 veces el ritmo normal y 150 unas 7,2. El acelerador suma 60.
    pub fn tempo(&self) -> f32 {
        let mut v = self.leer(param::VELOCIDAD) as f32;
        if self.si(param::ACELERAR) {
            v += 60.0;
        }
        let t = ((v - 50.0) * 0.0202).exp();
        // Por encima de 110 la voz de referencia acelera algo menos de lo
        // que dice la fórmula (redondea cada tramo a milisegundos enteros,
        // con un mínimo): medido, un 2 % menos a 120, un 4 % a 140 y un 8 % a 170.
        if v > 110.0 {
            t / (1.0 + 0.0013 * (v - 110.0))
        } else {
            t
        }
    }
}
