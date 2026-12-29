//! Las opciones que enseñan los programas de ajustes de Windows y de macOS: una
//! tabla por pestaña. Los nombres son los del complemento para NVDA y llevan un
//! «&» delante de su letra de acceso. Cada opción lee y escribe
//! parámetros del motor, así que añadir una es añadir una línea aquí.

use crate::preferencias::Preferencias;
use tiresias::voces::{param::*, Ajustes};

/// Un texto en español y en inglés.
pub type Textos = [&'static str; 2];

/// Parámetro que no es del motor: cuánto acelera la velocidad máxima del sistema.
pub const VELOCIDAD_MAXIMA: i32 = -1;

pub enum Que {
    /// Deslizador, con el valor del motor tal cual.
    Barra(i32),
    /// Número escrito: parámetro, mínimo, máximo y cuánto vale 50 en el motor.
    Numero { id: i32, min: i32, max: i32, cincuenta: i32 },
    Casilla(i32),
    /// Lista: cada opción fija uno o varios parámetros.
    Lista(&'static [(Textos, &'static [(i32, i32)])]),
}

pub struct Opcion {
    pub nombre: Textos,
    pub ayuda: Textos,
    pub que: Que,
}

pub struct Pestana {
    pub titulo: Textos,
    pub opciones: &'static [Opcion],
}

const fn o(nombre: Textos, que: Que, ayuda: Textos) -> Opcion {
    Opcion { nombre, ayuda, que }
}

pub const PESTANAS: &[Pestana] = &[
    Pestana {
        titulo: ["Voz", "Voice"],
        opciones: &[
            o(["&Velocidad normal (50: natural)", "&Normal rate (50: natural)"], Que::Barra(VELOCIDAD),
              ["Lo deprisa que habla cuando el programa pide su velocidad normal. Los programas la suben y la bajan a partir de aquí.",
               "How fast it speaks when the program asks for its normal rate. Programs raise and lower it from here."]),
            o(["Velocidad &máxima, en veces la normal", "Ma&ximum rate, in times the normal one"], Que::Numero { id: VELOCIDAD_MAXIMA, min: 3, max: 12, cincuenta: 50 },
              ["Cuántas veces más deprisa que la normal habla la voz cuando el programa pone su velocidad al máximo. De 3 a 12; el valor inicial es 6.",
               "How many times faster than normal the voice speaks when the program sets its rate to the maximum. From 3 to 12; the initial value is 6."]),
            o(["&Tono (50: el de cada voz)", "&Pitch (50: that of each voice)"], Que::Barra(TONO),
              ["Hace la voz más aguda o más grave. Con 50, cada voz tiene su propio tono.", "Makes the voice higher or lower. With 50, each voice keeps its own pitch."]),
            o(["&Entonación (50: la de cada voz)", "&Inflection (50: that of each voice)"], Que::Barra(ENTONACION),
              ["Cuánto sube y baja el tono al hablar. Los valores bajos cansan menos al leer muy deprisa.", "How much the voice rises and falls while speaking. Low values tire less when reading very fast."]),
            o(["V&olumen", "V&olume"], Que::Barra(VOLUMEN),
              ["Lo fuerte que suena la voz. Con 92, el valor inicial, suena como los sintetizadores clásicos; de ahí a 100 suena más fuerte sin distorsionar.",
               "The loudness of the voice. At 92, the initial value, it is as loud as the classic synthesizers; from there to 100 it gets louder without distorting."]),
            o(["Tamaño de cabe&za (50: el de cada voz)", "Hea&d size (50: that of each voice)"], Que::Barra(CABEZA),
              ["El tamaño de la cabeza que habla. Con valores más altos la voz es más grande y honda; con más bajos, más pequeña y delgada.",
               "The size of the head that speaks. Higher values give a larger, deeper voice; lower values, a smaller and thinner one."]),
            o(["&Rugosidad", "&Roughness"], Que::Barra(ASPEREZA),
              ["Hace la voz ronca o cascada. Con 0 es limpia, que es lo más claro a velocidades altas.", "Makes the voice hoarse or creaky. With 0 it is clean, which is the clearest choice at high rates."]),
            o(["&Soplo", "&Breathiness"], Que::Barra(SOPLO),
              ["Añade aire a la voz; con 100 susurra. Con 0 la voz es firme.", "Adds air to the voice; at 100 it whispers. With 0 the voice is firm."]),
        ],
    },
    Pestana {
        titulo: ["Sonido", "Sound"],
        opciones: &[
            o(["Ca&rácter del sonido", "Sound cha&racter"], Que::Lista(&[
                (["Como Eloquence", "Like Eloquence"], &[(AGUDOS_CLASICOS, 0), (TRANSICIONES, 0), (AGUDOS_EXTENDIDOS, 0)]),
                (["Rasposo, como en los años 90", "Grainy, as in the 1990s"], &[(AGUDOS_CLASICOS, 1), (TRANSICIONES, 0), (AGUDOS_EXTENDIDOS, 0)]),
                (["Suave", "Soft"], &[(AGUDOS_CLASICOS, 0), (TRANSICIONES, 1), (AGUDOS_EXTENDIDOS, 0)]),
                (["Nítido, con más agudos", "Crisp, with extra treble"], &[(AGUDOS_CLASICOS, 0), (TRANSICIONES, 0), (AGUDOS_EXTENDIDOS, 100)]),
              ]),
              ["El color general de la voz. «Como Eloquence», el valor inicial, ataca los sonidos de forma seca y definida. «Suave» desliza cada sonido hacia el siguiente. «Rasposo» y «Nítido» solo se notan desde 16000 hercios.",
               "The general colour of the voice. \"Like Eloquence\", the initial value, has a crisp, dry attack. \"Soft\" makes each sound glide into the next. \"Grainy\" and \"Crisp\" are only noticeable from 16000 hertz."]),
            o(["&Frecuencia de muestreo", "&Sample rate"], Que::Lista(&[
                (["8000 Hz", "8000 Hz"], &[(FRECUENCIA_MUESTREO, 8000)]),
                (["11025 Hz, el sonido clásico", "11025 Hz, the classic sound"], &[(FRECUENCIA_MUESTREO, 11025)]),
                (["16000 Hz", "16000 Hz"], &[(FRECUENCIA_MUESTREO, 16000)]),
                (["22050 Hz", "22050 Hz"], &[(FRECUENCIA_MUESTREO, 22050)]),
                (["44100 Hz", "44100 Hz"], &[(FRECUENCIA_MUESTREO, 44100)]),
                (["48000 Hz", "48000 Hz"], &[(FRECUENCIA_MUESTREO, 48000)]),
              ]),
              ["Desde 16000 la voz es más brillante y la ese, la efe y la te tienen más aire. El cambio se nota al volver a elegir la voz en cada programa.",
               "From 16000 up the voice is brighter and s, f and t have more air. The change takes effect when each program selects the voice again."]),
            o(["Ag&udos (50: neutro)", "&Treble (50: neutral)"], Que::Barra(BRILLO),
              ["Refuerza o suaviza los agudos. Súbalo si la voz suena apagada en sus altavoces; bájelo si le molestan las eses.", "Boosts or softens the high frequencies. Raise it if the voice sounds dull on your speakers; lower it if the s sounds bother you."]),
            o(["&Graves (50: neutro)", "&Bass (50: neutral)"], Que::Barra(GRAVES),
              ["Refuerza o debilita los graves. Bájelo si la voz retumba en sus auriculares; súbalo si suena delgada en altavoces pequeños.", "Strengthens or weakens the low frequencies. Lower it if the voice booms in your headphones; raise it if it sounds thin on small speakers."]),
            o(["C&laridad de las consonantes (50: neutra)", "Consonant c&larity (50: neutral)"], Que::Barra(CLARIDAD),
              ["Hace las consonantes algo más largas y más fuertes. Entre 60 y 80 es una buena elección si lee muy deprisa.", "Makes the consonants a little longer and louder. Between 60 and 80 is a good choice if you read very fast."]),
            o(["Te&nsión de la voz (50: neutra)", "Voice te&nsion (50: neutral)"], Que::Barra(TENSION),
              ["Va de una voz relajada a una voz tensa y apretada.", "Goes from a relaxed voice to a tense, pressed one."]),
            o(["&Énfasis (50: neutro)", "&Emphasis (50: neutral)"], Que::Barra(ENFASIS),
              ["Cuánto destacan las sílabas tónicas, alargándolas.", "How much the stressed syllables stand out, by making them longer."]),
        ],
    },
    Pestana {
        titulo: ["Lectura", "Reading"],
        opciones: &[
            o(["&Lectura del texto", "&Text reading"], Que::Lista(&[
                (["Tal como está escrito", "Exactly as written"], &[(ABREVIATURAS, 0)]),
                (["Como Eloquence", "Like Eloquence"], &[(ABREVIATURAS, 1)]),
                (["Todo desarrollado", "Everything in full"], &[(ABREVIATURAS, 2)]),
              ]),
              ["Cuánto se desarrolla lo que está escrito en corto. «Tal como está escrito»: 5 km se lee cinco ka eme. «Como Eloquence»: 5 km y Dr. se dicen enteros, pero 1 GB se deletrea. «Todo desarrollado»: 1 GB se lee un gigabyte.",
               "How much of what is written in short form is said in full. \"Exactly as written\": 5 km is read five k m. \"Like Eloquence\": 5 km and Dr. are said in full, but 1 GB is spelled. \"Everything in full\": 1 GB is read one gigabyte."]),
            o(["Lectura de &números", "&Number reading"], Que::Lista(&[
                (["Como cantidades", "As quantities"], &[(NUMEROS, 0), (CIFRAS_DESDE, 0)]),
                (["Cifra a cifra", "Digit by digit"], &[(NUMEROS, 1), (CIFRAS_DESDE, 0)]),
                (["Por pares", "In pairs"], &[(NUMEROS, 2), (CIFRAS_DESDE, 0)]),
                (["Números largos, cifra a cifra", "Long numbers digit by digit"], &[(NUMEROS, 0), (CIFRAS_DESDE, 5)]),
              ]),
              ["Cómo se leen los números. Con «Números largos, cifra a cifra», 2026 sigue siendo una cantidad, pero las cifras de un teléfono se leen una a una.",
               "How numbers are read. With \"Long numbers digit by digit\", 2026 is still a quantity, but the digits of a telephone number are read one by one."]),
            o(["Entonación de las pre&guntas", "&Question intonation"], Que::Lista(&[
                (["Como al hablar", "As in everyday speech"], &[(PREGUNTAS, 0)]),
                (["Suben todas", "Every question goes up"], &[(PREGUNTAS, 1)]),
                (["Como la voz clásica", "As the classic voice"], &[(PREGUNTAS, 2)]),
              ]),
              ["Cómo termina la voz las preguntas. «Como al hablar»: suben las que se contestan con sí o no y bajan las demás. «Suben todas»: la voz sube al final de todas.",
               "How the voice ends questions. \"As in everyday speech\": those answered with yes or no go up, and the others go down. \"Every question goes up\": the voice goes up at the end of all of them."]),
            o(["Pausa al final de la &frase, en milisegundos", "Pause at the end of a &sentence, in milliseconds"], Que::Numero { id: PAUSA_FRASE, min: 0, max: 2000, cincuenta: 400 },
              ["Cuánto espera la voz tras un punto, una pregunta o una exclamación, a velocidad normal. La pausa natural es 400.", "How long the voice waits after a full stop, a question or an exclamation, at normal rate. The natural pause is 400."]),
            o(["Pausa tras una co&ma, en milisegundos", "Pause after a &comma, in milliseconds"], Que::Numero { id: PAUSA_COMA, min: 0, max: 800, cincuenta: 150 },
              ["Cuánto espera la voz tras una coma, a velocidad normal. La pausa natural es 150.", "How long the voice waits after a comma, at normal rate. The natural pause is 150."]),
            o(["&Emojis", "&Emojis"], Que::Lista(&[
                (["No leer", "Do not read"], &[(EMOJIS, 0), (TONOS_PIEL, 0)]),
                (["Leer sin el tono de piel", "Read without the skin tone"], &[(EMOJIS, 1), (TONOS_PIEL, 0)]),
                (["Leer completos", "Read in full"], &[(EMOJIS, 1), (TONOS_PIEL, 1)]),
              ]),
              ["Qué hace la voz con los emojis del texto.", "What the voice does with the emojis in the text."]),
            o(["&Velocidad del deletreo, en porcentaje", "Spelling &rate, as a percentage"], Que::Numero { id: VELOCIDAD_DELETREO, min: 25, max: 200, cincuenta: 50 },
              ["La velocidad de las letras sueltas comparada con la de lectura. Con 100 es la misma; con 50, las letras duran el doble.", "The rate of single letters compared with the rate of reading. With 100 they are the same; with 50, letters take twice as long."]),
            o(["C&ontar los emojis repetidos", "C&ount repeated emojis"], Que::Casilla(REPETICIONES),
              ["Si está marcada, varios emojis iguales seguidos se leen una vez y se dice cuántos hay.", "When checked, several equal emojis in a row are read once, followed by how many there are."]),
            o(["Leer las &palabras inglesas y las marcas como se dicen", "Read En&glish words and brands as people say them"], Que::Casilla(EXTRANJERISMOS),
              ["Si está marcada, palabras como YouTube o software se leen como se dicen en cada idioma. Si no, con las reglas del idioma.", "When checked, words such as YouTube or software are read as people say them in each language. Otherwise, with the spelling rules of the language."]),
            o(["&Deletreo fonético (alfa, bravo, charlie)", "&Phonetic spelling (alfa, bravo, charlie)"], Que::Casilla(DELETREO_FONETICO),
              ["Si está marcada, al deletrear se usan palabras como alfa, bravo o charlie en lugar de los nombres de las letras.", "When checked, spelling uses words such as alfa, bravo or charlie instead of the names of the letters."]),
        ],
    },
];

/// Una frase para probar la voz en un idioma.
pub fn frase_de_prueba(idioma: &str) -> &'static str {
    match idioma.split('-').next().unwrap_or("") {
        "es" => "Hola, así suena mi voz con estos ajustes. ¿Te gusta?",
        "pt" => "Olá, é assim que soa a minha voz com estes ajustes. Você gosta?",
        "fr" => "Bonjour, voici ma voix avec ces réglages. Elle vous plaît ?",
        "it" => "Ciao, ecco la mia voce con queste impostazioni. Ti piace?",
        "de" => "Hallo, so klingt meine Stimme mit diesen Einstellungen. Gefällt sie dir?",
        "ca" => "Hola, així sona la meva veu amb aquests ajustos. T'agrada?",
        "gl" => "Ola, así soa a miña voz con estes axustes. Gústache?",
        "eu" => "Kaixo, horrela entzuten da nire ahotsa ezarpen hauekin. Gustatzen zaizu?",
        "fi" => "Hei, tältä ääneni kuulostaa näillä asetuksilla. Pidätkö siitä?",
        _ => "Hello, this is how my voice sounds with these settings. Do you like it?",
    }
}

/// Lo que se ajusta: los parámetros del motor y la velocidad máxima.
#[derive(Clone)]
pub struct Valores {
    pub ajustes: Ajustes,
    pub velocidad_maxima: i32,
}

impl Valores {
    pub fn de(p: &Preferencias) -> Valores {
        Valores { ajustes: p.config.ajustes.clone(), velocidad_maxima: p.velocidad_maxima }
    }
    pub fn a(self, p: &mut Preferencias) {
        (p.config.ajustes, p.velocidad_maxima) = (self.ajustes, self.velocidad_maxima);
    }

    fn leer(&self, id: i32) -> i32 {
        if id == VELOCIDAD_MAXIMA { self.velocidad_maxima } else { self.ajustes.leer(id) }
    }
    fn fijar(&mut self, id: i32, v: i32) {
        if id == VELOCIDAD_MAXIMA {
            self.velocidad_maxima = v;
        } else {
            self.ajustes.fijar(id, v);
        }
    }

    /// Lo que enseña el control: el valor, o el número de la opción elegida.
    pub fn ver(&self, q: &Que) -> i32 {
        match q {
            Que::Barra(id) | Que::Casilla(id) => self.leer(*id),
            Que::Numero { id, max, cincuenta, .. } => ((self.leer(*id) * cincuenta + 25) / 50).min(*max),
            Que::Lista(l) => l.iter().position(|(_, ps)| ps.iter().all(|&(id, v)| self.leer(id) == v)).map_or(-1, |i| i as i32),
        }
    }

    /// Guarda lo que hay en el control. Una lista sin nada elegido, porque el
    /// fichero se escribió a mano, no cambia nada.
    pub fn poner(&mut self, q: &Que, v: i32) {
        match q {
            Que::Barra(id) | Que::Casilla(id) => self.fijar(*id, v),
            Que::Numero { id, min, max, cincuenta } => self.fijar(*id, (v.clamp(*min, *max) * 50 + cincuenta / 2) / cincuenta),
            Que::Lista(l) => {
                if let Some((_, ps)) = usize::try_from(v).ok().and_then(|v| l.get(v)) {
                    ps.iter().for_each(|&(id, v)| self.fijar(id, v));
                }
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lo_que_se_pone_es_lo_que_se_ve() {
        let fabrica = Valores::de(&Preferencias::default());
        for op in PESTANAS.iter().flat_map(|p| p.opciones) {
            let inicial = fabrica.ver(&op.que);
            assert!(inicial >= 0, "{}: sin valor inicial", op.nombre[0]);
            let valores = match op.que {
                Que::Barra(_) => vec![0, 37, 100],
                Que::Casilla(_) => vec![0, 1],
                Que::Numero { min, max, .. } => vec![min, max],
                Que::Lista(l) => (0..l.len() as i32).collect(),
            };
            for v in valores.into_iter().chain([inicial]) {
                let mut x = fabrica.clone();
                x.poner(&op.que, v);
                assert_eq!(x.ver(&op.que), v, "{}", op.nombre[0]);
            }
        }
    }

    #[test]
    fn letras_de_acceso_sin_repetir() {
        for p in PESTANAS {
            for l in 0..2 {
                // Las de los tres botones y la de «Aplicar», que están en todas las pestañas.
                let mut vistas = [['b', 'a', 'i', 'c'], ['y', 'h', 'f', 'a']][l].to_vec();
                for op in p.opciones {
                    let n = op.nombre[l];
                    let c = n.split_once('&').unwrap_or_else(|| panic!("{n}: sin letra")).1.chars().next().unwrap().to_lowercase().next().unwrap();
                    assert!(!vistas.contains(&c), "{n}: letra repetida en {}", p.titulo[l]);
                    vistas.push(c);
                }
            }
        }
    }
}
