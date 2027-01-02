//! Idiomas: reglas de pronunciación, números, fechas y nombres de símbolos.
//!
//! Cada idioma implementa el rasgo [`Idioma`]. El normalizador de texto
//! (`texto.rs`) es común y solo pide a cada idioma lo que es propio de él.

use crate::acustica::Rasgos;
use crate::fonemas::Seg;
use std::collections::HashMap;
use std::sync::OnceLock;

pub mod es;
pub mod ca;
pub mod de;
pub mod en;
pub mod eu;
pub mod fi;
pub mod fr;
pub mod gl;
pub mod it;
pub mod pt;

/// Palabras sueltas que el normalizador necesita en cada idioma.
pub struct Palabras {
    pub menos: &'static str,
    /// Cómo se dice el separador decimal («coma», «point»).
    pub decimal_dicho: &'static str,
    /// Carácter separador decimal habitual del idioma.
    pub decimal: char,
    /// Carácter separador de millares habitual del idioma.
    pub miles: char,
    pub punto: &'static str,
    pub barra: &'static str,
    pub dos_puntos: &'static str,
    pub guion: &'static str,
    pub por_ciento: &'static str,
    pub mayuscula: &'static str,
    pub espacio: &'static str,
    pub tabulador: &'static str,
    pub nueva_linea: &'static str,
    /// Nombre genérico para un carácter desconocido.
    pub simbolo: &'static str,
    /// «veces», para las repeticiones: «guion, 5 veces».
    pub veces: &'static str,
    /// Texto de muestra para las pantallas de configuración.
    pub muestra: &'static str,
}

/// Tabla de emojis y símbolos de CLDR de un idioma.
pub struct TablaEmojis {
    propia: HashMap<&'static str, &'static str>,
    base: Option<&'static TablaEmojis>,
}

impl TablaEmojis {
    fn cargar(texto: &'static str, base: Option<&'static TablaEmojis>) -> TablaEmojis {
        let mut propia = HashMap::with_capacity(texto.len() / 40);
        for linea in texto.lines() {
            if let Some((k, v)) = linea.split_once('\t') {
                propia.insert(k, v);
            }
        }
        TablaEmojis { propia, base }
    }
    pub fn buscar(&self, secuencia: &str) -> Option<&'static str> {
        match self.propia.get(secuencia) {
            Some(v) => Some(v),
            None => self.base.and_then(|b| b.buscar(secuencia)),
        }
    }
    pub fn len(&self) -> usize {
        self.propia.len() + self.base.map(|b| b.len()).unwrap_or(0)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

macro_rules! tabla {
    ($nombre:ident, $fichero:literal) => {
        pub fn $nombre() -> &'static TablaEmojis {
            static T: OnceLock<TablaEmojis> = OnceLock::new();
            T.get_or_init(|| TablaEmojis::cargar(include_str!(concat!("../../datos/", $fichero)), None))
        }
    };
    ($nombre:ident, $fichero:literal, $base:ident) => {
        pub fn $nombre() -> &'static TablaEmojis {
            static T: OnceLock<TablaEmojis> = OnceLock::new();
            T.get_or_init(|| TablaEmojis::cargar(include_str!(concat!("../../datos/", $fichero)), Some($base())))
        }
    };
}

tabla!(emojis_es, "emojis_es.tsv");
tabla!(emojis_es_419, "emojis_es_419.tsv", emojis_es);
tabla!(emojis_es_mx, "emojis_es_MX.tsv", emojis_es_419);
tabla!(emojis_en, "emojis_en.tsv");
tabla!(emojis_pt, "emojis_pt.tsv");
tabla!(emojis_pt_pt, "emojis_pt_PT.tsv", emojis_pt);
tabla!(emojis_it, "emojis_it.tsv");
tabla!(emojis_fr, "emojis_fr.tsv");
tabla!(emojis_de, "emojis_de.tsv");
tabla!(emojis_ca, "emojis_ca.tsv");
tabla!(emojis_gl, "emojis_gl.tsv");
tabla!(emojis_eu, "emojis_eu.tsv");
tabla!(emojis_fi, "emojis_fi.tsv");

/// Dos palabras seguidas de la misma frase.
#[derive(Clone, Copy, Debug)]
pub struct Vecinas<'a> {
    /// La que iba delante de `anterior`, o nada.
    pub previa: &'a str,
    pub anterior: &'a str,
    pub actual: &'a str,
    /// Las une un guion: «faut-il».
    pub guion: bool,
    /// La anterior ya iba tras un guion: «vont-ils arriver».
    pub tras_guion: bool,
    /// La anterior es la primera de la oración.
    pub abre: bool,
}

/// Una palabra de una cláusula ya entera.
#[derive(Clone, Copy, Debug)]
pub struct Puesta<'a> {
    pub palabra: &'a str,
    /// 0 débil, 1 fuerte y 2 fuerte con la vocal entera (véase `fuerza`).
    pub fuerza: u8,
    /// Su clase para la melodía (véase `tonos::Clases`).
    pub clase: u8,
    /// Va unida con guion a la palabra anterior: «parle-moi».
    pub guion: bool,
}

/// Qué hay delante de una cláusula dentro de su oración.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arranque {
    /// Abre la oración o sigue a un punto y coma o a dos puntos.
    Frase,
    /// Sigue a una coma.
    Coma,
    /// Es un inciso entre paréntesis.
    Inciso,
}

/// Lo que cada idioma debe saber hacer.
pub trait Idioma: Send + Sync {
    /// Código BCP 47, por ejemplo «es-ES».
    fn codigo(&self) -> &'static str;
    /// Nombre del idioma en español y en inglés.
    fn nombre(&self) -> [&'static str; 2];
    fn rasgos(&self) -> Rasgos {
        Rasgos::default()
    }
    fn palabras(&self) -> &'static Palabras;
    fn emojis(&self) -> &'static TablaEmojis;

    /// Convierte una palabra en fonemas y los añade a `out`.
    /// La palabra llega en minúsculas y solo contiene letras, apóstrofos o
    /// guiones interiores.
    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>);

    /// Lo mismo, sabiendo qué palabra lleva delante (vacía si abre la frase) y
    /// si está escrita con mayúscula inicial. Lo aprovechan las lenguas con
    /// palabras que se escriben igual y no suenan igual («o jogo», «eu jogo»).
    fn fonemas_en(&self, palabra: &str, _previa: &str, _mayuscula: bool, out: &mut Vec<Seg>) {
        self.fonemas(palabra, out)
    }

    /// El mismo idioma para cuando se apaga el ajuste «extranjerismos», si
    /// entonces lee de otra manera alguna letra.
    fn sin_extranjerismos(&self) -> Option<&'static dyn Idioma> {
        None
    }

    /// Acaba de llegar `actual` y con ella se sabe mejor cómo se lee la palabra
    /// de antes («record the screen»). `previa` es la que iba delante de
    /// `anterior`. Devuelve dónde empieza ahora la palabra actual.
    fn releer(&self, _previa: &str, _anterior: &str, _actual: &str, _segs: &mut Vec<Seg>, inicio: usize) -> usize {
        inicio
    }

    /// Enlace entre dos palabras seguidas de la misma frase (liaison,
    /// sonorización de la «s» final ante vocal...). `segs[inicio..]` es la
    /// palabra `actual` recién añadida y lo anterior termina en `anterior`.
    /// Puede insertar, quitar o cambiar segmentos en la frontera y devuelve
    /// el índice donde empieza ahora la palabra actual.
    fn enlace(&self, _anterior: &str, _actual: &str, _segs: &mut Vec<Seg>, inicio: usize) -> usize {
        inicio
    }

    /// Lo mismo, para el idioma al que le importa cómo van escritas las dos
    /// palabras o si la primera abre la frase (en francés, «faut-il»).
    fn enlazar_vecinas(&self, v: &Vecinas, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        self.enlace(v.anterior, v.actual, segs, inicio)
    }

    /// Palabras átonas (artículos, preposiciones, clíticos).
    fn atona(&self, palabra: &str) -> bool;

    /// Clase de la palabra para la melodía de la frase (constantes de
    /// `fonemas::tonal`): auxiliares y demostrativos que no destacan,
    /// verbos copulativos, negación y numerales.
    fn clase_tonal(&self, _palabra: &str) -> u8 {
        0
    }

    /// Clases de palabras de la melodía aprendida (véase `tonos`).
    fn clases(&self) -> Option<&'static crate::tonos::Clases> {
        None
    }

    /// Lectura aprendida, si el idioma la tiene (véase `lectura`).
    fn lectura_aprendida(&self) -> Option<&'static crate::lectura::Lectura> {
        None
    }

    /// ¿Se dicen como una sola palabra los compuestos con guion? En alemán
    /// «Braille-Zeile» lleva un solo acento principal, en la primera parte.
    fn une_los_compuestos(&self) -> bool {
        false
    }

    /// Parte de un compuesto con guion que va sin acento («Schritt-für-Schritt»).
    fn atona_en_compuesto(&self, _parte: &str) -> bool {
        false
    }

    /// Compuesto de dos partes con el acento principal en la segunda
    /// («Baden-Württemberg»).
    fn compuesto_agudo(&self, _primera: &str, _segunda: &str) -> bool {
        false
    }

    /// ¿Son una sola palabra las dos partes de un nombre escrito con una
    /// mayúscula en medio? «YouTube» y «JavaScript» llevan en inglés un solo
    /// acento principal, en la primera parte.
    fn une_las_jorobas(&self) -> bool {
        false
    }

    /// ¿Es una palabra corriente del idioma? «HEllo», con dos mayúsculas por
    /// error, no se parte como «QWidget».
    fn conocida(&self, palabra: &str) -> bool {
        self.clases().is_some_and(|c| c.lista(palabra)) || self.lectura_aprendida().is_some_and(|l| l.corta(palabra) == Some(false) || l.es_excepcion(palabra))
    }

    /// ¿Cuenta por tónica, aunque no lleve acento, esa palabra que abre una
    /// cláusula? De ello depende cómo se apaga la anterior: en el inglés
    /// británico una «p», una «t» o una «k» finales callan antes si sigue una
    /// palabra átona («Stop, and go»), pero no ante estas («Stop, in fact»).
    fn abre_con_fuerza(&self, _palabra: &str) -> bool {
        false
    }

    /// ¿Hace de raya el guion pegado a una sola palabra? En español «-el
    /// nuevo-» y «pre- y postoperatorio» llevan la pausa de una coma; en las
    /// demás lenguas de la voz de referencia ese guion no se oye.
    fn raya_con_guion(&self) -> bool {
        matches!(&self.codigo()[..2], "es" | "ca" | "gl" | "eu")
    }

    /// ¿Va siempre con su acento la media palabra que lleva un guion colgando
    /// («Vor- und Nachteile», «in- and output»)? En francés «sous- et sur-»
    /// siguen siendo palabras pequeñas.
    fn fuerte_con_guion(&self) -> bool {
        !self.codigo().starts_with("fr")
    }

    /// ¿Lleva acento esta palabra pequeña si la cláusula acaba en ella?
    fn fuerte_al_final(&self, _palabra: &str) -> bool {
        false
    }

    /// Cuándo van fuertes las palabras pequeñas (véase `fuerza`).
    fn fuerza(&self) -> Option<&'static crate::fuerza::Fuerza> {
        None
    }

    /// ¿Hay que llamar a `rematar`?
    fn remata(&self) -> bool {
        false
    }

    /// Últimos retoques, con la cláusula entera dicha y la fuerza repartida.
    /// `segs` son los sonidos de cada palabra. Devuelve las que ha cambiado.
    fn rematar(&self, _c: &[Puesta], _segs: &mut [Vec<Seg>], _arranque: Arranque) -> Vec<usize> {
        Vec::new()
    }

    /// Conjunciones ante las que una coma no hace subir el tono («, y», «, pero»).
    fn conjuncion_debil(&self, _palabra: &str) -> bool {
        false
    }

    /// Si, con el ajuste «preguntas» en su valor inicial, sube el final de todas las
    /// preguntas, también el de las que empiezan por una palabra interrogativa.
    fn preguntas_suben(&self) -> bool {
        false
    }

    /// ¿La palabra abre una pregunta parcial («qué», «who»)?
    fn interrogativa(&self, _palabra: &str) -> bool {
        false
    }

    /// Palabra cortada que se escribe con apóstrofo detrás («di'», «fa'»): cómo
    /// se lee, si no es como sin él. El apóstrofo no llega a `fonemas`.
    fn cortada(&self, _palabra: &str) -> Option<&'static str> {
        None
    }

    /// Palabras que pueden ir delante de una interrogativa sin que la pregunta
    /// deje de ser parcial: «¿y qué?», «¿para qué sirve?». «¿Sabes qué hora es?»
    /// se contesta con sí o no.
    fn ante_interrogativa(&self, _palabra: &str) -> bool {
        false
    }

    /// La cláusula es una pregunta y la palabra que pregunta es `palabra`: cambia
    /// sus sonidos si ahí suena de otra manera («Quando parti?», «O que é isso?»).
    /// `abre` dice si es la primera de la cláusula.
    fn al_preguntar(&self, _palabra: &str, _abre: bool, _segs: &mut [Seg]) {}

    /// Número cardinal en letras. `femenino` solo importa en algunos idiomas.
    fn cardinal(&self, n: u64, femenino: bool) -> String;

    /// Cardinal en la forma que precede a un nombre («un», «veintiún», «una»).
    fn cardinal_ante(&self, n: u64, femenino: bool) -> String {
        self.cardinal(n, femenino)
    }

    /// Lo mismo para un nombre concreto («uno studente», «un amico») y según la
    /// palabra que va delante («mit einem Klick»).
    fn cardinal_con(&self, n: u64, femenino: bool, _nombre: &str, _previa: &str) -> String {
        self.cardinal_ante(n, femenino)
    }

    /// Palabras unidas con guiones en `c[i..]` que se dicen de una vez, y dónde
    /// acaban: «vingt-quatre» se lee como 24.
    fn unido(&self, _c: &[char], _i: usize) -> Option<(String, usize)> {
        None
    }

    /// Número de cuatro cifras escrito sin separador, si el idioma lo lee de
    /// otra manera: «1995» es «nineteen ninety-five» y «1,995», no. `ante` dice
    /// si le sigue un nombre y su género (véase `genero_tras_numero`).
    fn cardinal_junto(&self, _n: u64, _ante: Option<bool>) -> Option<String> {
        None
    }

    /// Decimales en letras, si el idioma los dice de una manera propia
    /// («three point one four»). Llegan como cifras.
    fn decimales(&self, _cifras: &[char]) -> Option<String> {
        None
    }

    /// Fracción corriente («1/2», «2 3/4»), si el idioma la lee como tal.
    fn fraccion(&self, _entero: Option<u64>, _a: u64, _b: u64) -> Option<String> {
        None
    }

    /// Terminación pegada a unas cifras que cambia cómo se leen: «the 1990s»,
    /// «die 80er Jahre». Recibe las cifras, lo que las sigue y lo que las
    /// precede; devuelve lo que se dice y cuántos caracteres de `resto` ocupa.
    fn con_sufijo(&self, _cifras: &[char], _resto: &[char], _antes: &[char]) -> Option<(String, usize)> {
        None
    }

    /// ¿Se deletrea esta palabra escrita toda en mayúsculas?
    fn sigla(&self, palabra: &[char]) -> bool {
        crate::texto::sigla_generica(palabra)
    }

    /// ¿Qué forma toma un número ante esta palabra? `Some(false)` = forma
    /// masculina apocopada («un perro», «veintiún días»), `Some(true)` =
    /// femenina («una casa»), `None` = la forma normal («uno»).
    fn genero_tras_numero(&self, _palabra: &str) -> Option<bool> {
        None
    }

    /// Grafías que se leen como una palabra y que no son abreviaturas con
    /// punto final («c/» = calle, «n.º» = número). La clave va en minúsculas.
    fn grafia(&self, _token: &str) -> Option<&'static str> {
        None
    }

    /// Número ordinal en letras, si el idioma lo sabe decir.
    fn ordinal(&self, _n: u64, _femenino: bool) -> Option<String> {
        None
    }

    /// Reconoce el sufijo ordinal que sigue a un número («º», «ª», «st», «er»).
    /// Devuelve (caracteres consumidos, femenino).
    fn sufijo_ordinal(&self, _resto: &[char]) -> Option<(usize, bool)> {
        None
    }

    /// Nombre de una letra (en minúscula) al deletrear.
    fn letra(&self, c: char) -> Option<String>;

    /// Nombre propio del idioma para un símbolo; si devuelve `None` se usa CLDR.
    fn simbolo(&self, _c: char) -> Option<&'static str> {
        None
    }

    /// Expansión de una abreviatura (sin el punto final), si se reconoce.
    fn abreviatura(&self, _abrev: &str) -> Option<&'static str> {
        None
    }

    /// Nombre completo de una tecla rotulada con una abreviatura que no se
    /// puede leer tal cual («Ctrl», «Supr», «Strg»).
    fn tecla(&self, abrev: &str) -> Option<&'static str> {
        tecla(self.codigo(), abrev)
    }

    /// Fecha completa en letras. `None` si no es válida.
    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String>;

    /// ¿Las fechas numéricas llevan el mes delante (inglés de EE. UU.)?
    fn mes_primero(&self) -> bool {
        false
    }

    /// Hora en letras.
    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String;

    /// Cantidad de dinero en letras. `None` si no se conoce la moneda.
    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String>;

    /// Alfabeto de deletreo («alfa», «bravo»…), si se quiere uno propio.
    fn deletreo(&self, c: char) -> Option<&'static str> {
        deletreo_internacional(c)
    }
}

/// Alfabeto radiofónico internacional.
pub fn deletreo_internacional(c: char) -> Option<&'static str> {
    Some(match c.to_ascii_lowercase() {
        'a' => "alfa",
        'b' => "bravo",
        'c' => "charlie",
        'd' => "delta",
        'e' => "eco",
        'f' => "foxtrot",
        'g' => "golf",
        'h' => "hotel",
        'i' => "india",
        'j' => "juliet",
        'k' => "kilo",
        'l' => "lima",
        'm' => "maik",
        'n' => "november",
        'o' => "oscar",
        'p' => "papa",
        'q' => "quebec",
        'r' => "romeo",
        's' => "sierra",
        't' => "tango",
        'u' => "uniform",
        'v' => "victor",
        'w' => "whisky",
        'x' => "xilófono",
        'y' => "yanqui",
        'z' => "zulú",
        _ => return None,
    })
}

/// Idiomas disponibles: (código, objeto).
pub fn lista() -> &'static [&'static dyn Idioma] {
    static L: &[&dyn Idioma] = &[
        &es::ES_ES,
        &es::ES_MX,
        &en::EN_US,
        &en::EN_GB,
        &pt::PT_BR,
        &pt::PT_PT,
        &fr::FR_FR,
        &it::IT_IT,
        &de::DE_DE,
        &ca::CA_ES,
        &gl::GL_ES,
        // Variantes regionales e idiomas añadidos después: van al final para
        // no cambiar los índices de los anteriores.
        &es::ES_AN,
        &es::ES_IC,
        &es::ES_US,
        &es::ES_AR,
        &es::ES_CO,
        &es::ES_CU,
        &es::ES_CL,
        &es::ES_PE,
        &es::ES_419,
        &ca::CA_VALENCIA,
        &ca::CA_BALEAR,
        &eu::EU_ES,
        &fr::FR_CA,
        &fi::FI_FI,
    ];
    L
}

/// Busca el idioma que mejor corresponde a un código («es», «es_MX», «en-GB»).
pub fn buscar(codigo: &str) -> Option<&'static dyn Idioma> {
    let c = codigo.trim().replace('_', "-").to_ascii_lowercase();
    if c.is_empty() {
        return None;
    }
    let l = lista();
    if let Some(i) = l.iter().find(|i| i.codigo().to_ascii_lowercase() == c) {
        return Some(*i);
    }
    let partes: Vec<&str> = c.split('-').collect();
    let base = partes.first().copied().unwrap_or("");
    // La región es el primer subcódigo de dos letras o de tres cifras; así
    // se saltan los de escritura («es-Latn-MX»).
    let es_region = |p: &&str| {
        (p.len() == 2 && p.chars().all(|x| x.is_ascii_alphabetic())) || (p.len() == 3 && p.chars().all(|x| x.is_ascii_digit()))
    };
    let region = partes.iter().skip(1).find(|p| es_region(p)).copied().unwrap_or("");
    // Español: cada país se asigna a la variante más cercana.
    if matches!(base, "es" | "spa") {
        if region.is_empty() || region == "es" {
            let sub = partes.iter().skip(1).find(|p| **p != "es" && p.len() >= 5).copied().unwrap_or("");
            return Some(es::variante_de_espana(sub));
        }
        return Some(es::variante_de_region(region));
    }
    if matches!(base, "ca" | "cat") {
        let sub = partes.iter().skip(1).find(|p| p.len() >= 5).copied().unwrap_or("");
        return Some(ca::variante(region, sub));
    }
    if matches!(base, "eu" | "eus" | "baq") {
        return Some(&eu::EU_ES);
    }
    if base == "pt" && region == "br" {
        return Some(&pt::PT_BR);
    }
    if base == "pt" && !region.is_empty() {
        return Some(&pt::PT_PT);
    }
    if base == "en" && matches!(region, "gb" | "au" | "nz" | "ie" | "za" | "in") {
        return Some(&en::EN_GB);
    }
    l.iter().find(|i| i.codigo().to_ascii_lowercase().split('-').next() == Some(base)).copied()
}

/// Descompone una letra con diacrítico en (letra base, marca).
/// Marcas: 1 agudo, 2 grave, 3 circunflejo, 4 diéresis, 5 tilde, 6 cedilla,
/// 7 anillo, 8 carón, 9 barra; las demás, las de `tipografia::letra_y_marca`.
pub fn diacritico(c: char) -> Option<(char, u8)> {
    const TABLA: &[(&str, char, u8)] = &[
        ("áéíóúýćńśźĺŕ", ' ', 1),
        ("àèìòù", ' ', 2),
        ("âêîôûŵŷ", ' ', 3),
        ("äëïöüÿ", ' ', 4),
        ("ãõñ", ' ', 5),
        ("çşţ", ' ', 6),
        ("åů", ' ', 7),
        ("čšžřěďťň", ' ', 8),
        ("øłđ", ' ', 9),
    ];
    const BASES: &[(&str, &str)] = &[
        ("áéíóúýćńśźĺŕ", "aeiouycnszlr"),
        ("àèìòù", "aeiou"),
        ("âêîôûŵŷ", "aeiouwy"),
        ("äëïöüÿ", "aeiouy"),
        ("ãõñ", "aon"),
        ("çşţ", "cst"),
        ("åů", "au"),
        ("čšžřěďťň", "cszredtn"),
        ("øłđ", "old"),
    ];
    for (k, (letras, _, marca)) in TABLA.iter().enumerate() {
        if let Some(pos) = letras.chars().position(|x| x == c) {
            let base = BASES[k].1.chars().nth(pos)?;
            return Some((base, *marca));
        }
    }
    crate::tipografia::letra_y_marca(c)
}

/// Comprueba cómo se leen unas palabras sueltas (transcripción fonética, con
/// el acento ante la vocal).
#[cfg(test)]
pub fn comprobar(idioma: &'static dyn Idioma, casos: &[(&str, &str)]) {
    let mut fallos = Vec::new();
    for &(palabra, esperada) in casos {
        let mut segs = Vec::new();
        idioma.fonemas(palabra, &mut segs);
        let leida = idioma.rasgos().transcripcion(&segs);
        if leida != esperada {
            fallos.push(format!("{palabra}: {leida} (se esperaba {esperada})"));
        }
    }
    assert!(fallos.is_empty(), "lecturas distintas:\n{}", fallos.join("\n"));
}

/// Rótulos de las teclas en cada idioma (véase [`Idioma::tecla`]).
fn tecla(codigo: &str, abrev: &str) -> Option<&'static str> {
    let columna = match codigo.get(..2)? {
        "es" => 1,
        "en" => 2,
        "fr" => 3,
        "de" => 4,
        "it" => 5,
        "pt" => 6,
        "ca" => 7,
        "gl" => 8,
        "eu" => 9,
        "fi" => 10,
        _ => return None,
    };
    // El teclado de Portugal y el de Brasil llevan los rótulos en inglés.
    const T: &[[&str; 11]] = &[
        ["ctrl", "control", "control", "contrôle", "control", "control", "control", "control", "control", "kontrol", "control"],
        ["strg", "", "", "", "steuerung", "", "", "", "", "", ""],
        ["entf", "", "", "", "entfernen", "", "", "", "", "", ""],
        ["einfg", "", "", "", "einfügen", "", "", "", "", "", ""],
        ["supr", "suprimir", "", "", "", "", "", "suprimir", "suprimir", "ezabatu", ""],
        ["suppr", "", "", "supprimer", "", "", "", "", "", "", ""],
        ["impr", "imprimir", "", "imprimer", "", "", "", "imprimir", "imprimir", "inprimatu", ""],
        ["imprpant", "imprimir pantalla", "", "", "", "", "", "imprimir pantalla", "imprimir pantalla", "", ""],
        ["bloq", "bloqueo", "", "", "", "", "", "bloqueig", "bloqueo", "blokeatu", ""],
        ["blq", "bloqueo", "", "", "", "", "", "bloqueig", "bloqueo", "blokeatu", ""],
        ["bloqmayús", "bloqueo mayúsculas", "", "", "", "", "", "bloqueig majúscules", "bloqueo maiúsculas", "", ""],
        ["bloqnum", "bloqueo numérico", "", "", "", "", "", "bloqueig numèric", "bloqueo numérico", "", ""],
        ["avpág", "avance página", "", "", "", "", "", "avançar pàgina", "avance páxina", "", ""],
        ["repág", "retroceso página", "", "", "", "", "", "retrocedir pàgina", "retroceso páxina", "", ""],
        ["pgup", "page up", "page up", "page up", "page up", "page up", "page up", "page up", "page up", "page up", "page up"],
        ["pgdn", "page down", "page down", "page down", "page down", "page down", "page down", "page down", "page down", "page down", "page down"],
        ["prtsc", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen"],
        ["prtscn", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen", "print screen"],
    ];
    T.iter().find(|f| f[0] == abrev).map(|f| f[columna]).filter(|x| !x.is_empty())
}
