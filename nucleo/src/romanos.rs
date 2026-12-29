//! Números romanos («siglo XX», «Felipe VI», «Kapitel IV») y ordinales que se
//! escriben con un punto («am 1. Januar», «20. mendea»).
//!
//! La misma cifra romana se dice de varias maneras según lo que tenga al lado:
//! «Alfonso X» es décimo y «Alfonso XII», doce; «II República» es segunda y
//! «fase II», dos. En inglés el rey lleva artículo («Henry the eighth») y en
//! alemán, además, caso («von Ludwig dem vierzehnten»). Por eso se miran las
//! palabras vecinas y no solo la cifra.

use crate::idiomas::de::ordinal_de;
use crate::idiomas::fi;
use crate::idiomas::Idioma;

/// Valor de una cifra romana bien escrita («XIV», no «IIX»).
pub fn valor(w: &[char]) -> Option<u64> {
    const T: [(&str, u64); 13] = [
        ("M", 1000),
        ("CM", 900),
        ("D", 500),
        ("CD", 400),
        ("C", 100),
        ("XC", 90),
        ("L", 50),
        ("XL", 40),
        ("X", 10),
        ("IX", 9),
        ("V", 5),
        ("IV", 4),
        ("I", 1),
    ];
    if w.is_empty() || w.len() > 15 {
        return None;
    }
    let s: String = w.iter().collect();
    let (mut resto, mut n) = (s.as_str(), 0);
    for (letras, v) in T {
        while let Some(r) = resto.strip_prefix(letras) {
            resto = r;
            n += v;
        }
    }
    // Solo vale la escritura normal: se vuelve a escribir y se compara.
    if !resto.is_empty() || n >= 4000 {
        return None;
    }
    let (mut m, mut otra) = (n, String::new());
    for (letras, v) in T {
        while m >= v {
            otra.push_str(letras);
            m -= v;
        }
    }
    (otra == s).then_some(n)
}

/// Reyes, papas y demás personas que llevan número, en todos los idiomas del
/// motor. Van sin orden: la búsqueda se hace pocas veces.
const REYES: &[&str] = &[
    "abderramán", "abdul", "abdulaziz", "adolf", "adolfo", "adolphe", "adrian", "adriano", "adrien", "adrià", "afonso", "agustín", "akihito",
    "albert", "alberto", "albrecht", "alejandro", "alessandro", "alexander", "alexandre", "alfons", "alfonso", "alfontso", "alfred", "alfredo",
    "alphonse", "amadeo", "amadeu", "amedeo", "amenhotep", "amenofi", "amenophis", "aménophis", "anastasio", "antioco", "antíoco", "antso",
    "artajerjes", "artaserse", "artaxerxes", "artaxerxès", "august", "augusto", "baldovino", "balduin", "balduino", "balduíno", "baldwin",
    "basil", "basilio", "baudouin", "bayaceto", "bela", "benedetto", "benedict", "benedicto", "benedikt", "benedikto", "benet", "benito", "benoît",
    "bento", "berenguer", "bermudo", "bernard", "bieito", "bonifacio", "bonifacius", "bonifatius", "boniface", "bonifaci", "bonifácio", "boris",
    "borrell", "calixt", "calixte", "calixto", "callisto", "callixtus", "carles", "carlo", "carlos", "carol", "casimir", "casimiro", "celestine",
    "celestino", "childéric", "chilpéric", "charles", "christian", "christophe", "ciro", "clemens", "clement", "clemente", "climent", "clément",
    "clotaire", "clovis", "coelestin", "conrad", "conrado", "constantin", "constantine", "constantino", "constantí", "corrado", "costantino",
    "cristián", "cristiano", "cyrus", "célestin", "dagobert", "dareios", "dario", "darius", "darío", "dinis", "duarte", "dário", "eduard", "eduardo",
    "edward", "emanuel", "emanuele", "emmanuel", "enric", "enrico", "enrike", "enrique", "eric", "erich", "erico", "erik", "estevan", "esteban",
    "esteve", "estêvão", "eugen", "eugene", "eugenio", "eugène", "eugénio", "eugênio", "federico", "felip", "felipe", "ferdinand", "ferdinando",
    "fernando", "ferran", "filipe", "filipo", "filippo", "frances", "francesc", "francesco", "francis", "francisco", "françois", "frantzisko", "franz",
    "frederic", "frederick", "frederico", "frederik", "friedrich", "frédéric", "garcía", "gartzia", "geoffroy", "georg", "george", "georges",
    "giacomo", "giorgio", "giovanni", "giulio", "giuseppe", "gregor", "gregori", "gregorio", "gregory", "gregório", "grégoire", "guglielmo",
    "guilhem", "guilherme", "guillaume", "guillem", "guillermo", "gustau", "gustav", "gustave", "gustavo", "haakon", "hadrian", "harald", "harold",
    "hassan", "hasán", "heinrich", "henri", "henrique", "henry", "heraclio", "heraclius", "honorio", "honorius", "hugues", "humbert", "humberto",
    "humbert", "innocent", "innocenzo", "innocenci", "innozenz", "inocencio", "inocêncio", "ivan", "iván", "iwan", "jacobo", "jacques", "jaime",
    "jakob", "jakue", "james", "jaume", "jean", "jerjes", "joan", "johann", "johannes", "john", "jordi", "jorge", "josef", "josep", "joseph",
    "josé", "joão", "juan", "jules", "julio", "julius", "justinian", "justiniano", "júlio", "kalixt", "karl", "karlos", "kasimir", "konrad",
    "konstantin", "kyros", "ladislao", "ladislas", "ladislau", "ladislaus", "leo", "leon", "leone", "leopold", "leopoldo", "león", "leão", "lleó",
    "lluís", "lothar", "lothaire", "louis", "lucio", "lucius", "ludwig", "luigi", "luis", "luís", "léon", "léopold", "magnus", "mahmud", "malcolm",
    "manoel", "manuel", "maometto", "maomé", "marcello", "marcellus", "marcelo", "martin", "martino", "martí", "martín", "massimiliano", "maximilian",
    "maximiliano", "maximilien", "maximilià", "mehmed", "michael", "michel", "michele", "miguel", "miquel", "mohamed", "mohammed", "muhammad", "murad",
    "napoleon", "napoleone", "napoleón", "napoleão", "napoleó", "napoléon", "naruhito", "nicholas", "nicola", "nicolae", "nicolas", "nicolau",
    "nicolás", "niccolò", "nikolaus", "olaf", "olav", "ordoño", "oscar", "oskar", "othon", "otto", "ottone", "otão", "otón", "otó", "pablo", "paolo",
    "pau", "paul", "paulo", "pedro", "pere", "peter", "philip", "philipp", "philippe", "pie", "pierre", "pietro", "pio", "pius", "ptolemaios",
    "ptolemeu", "ptolemy", "ptolomeo", "ptolomeu", "ptolémée", "pío", "radama", "rama", "ramiro", "ramon", "ramsès", "ramses", "ramsés", "ramón",
    "rameses", "ramesses", "ricard", "ricardo", "riccardo", "richard", "robert", "roberto", "rodolf", "rodolfo", "rodolphe", "rudolf", "rudolph",
    "ruggero", "sancho", "sanç", "sargón", "sebastian", "sebastião", "segimon", "segismundo", "selim", "serse", "seti", "sigismond", "sigismondo",
    "sigismund", "sigismundo", "silvestre", "simeon", "simeón", "sisto", "sixte", "sixto", "sixtus", "solimán", "stefano", "stephan", "stephen",
    "sylvester", "teodoro", "teodosio", "teodosi", "teodósio", "theodore", "theodosius", "théodose", "thierry", "thoutmôsis", "thutmose", "thutmosis",
    "tiago", "tolomeo", "tutmosis", "tutmés", "umberto", "urban", "urbain", "urbano", "urbà", "victor", "viktor", "vittorio", "víctor", "vítor",
    "wilhelm", "willem", "william", "xaime", "xerxes", "xerxès", "xoán", "xosé", "xulio", "xurxo", "xurxo", "édouard", "étienne",
    // Finés.
    "aleksanteri", "benedictus", "eerik", "filip", "fredrik", "henrik", "juhana", "kaarle", "kristian", "kustaa", "ludvig", "maunu", "nikolai", "paavali",
    "vilhelm", "viljami", "yrjö",
];

/// Reinas y papisas de los números: «Isabel segunda».
const REINAS: &[&str] = &[
    "ana", "anna", "anne", "beatrix", "berenguela", "catalina", "catarina", "caterina", "catherine", "christina", "christine", "cleopatra", "cristina",
    "elisabet", "elisabete", "elisabeth", "elisabetta", "elizabeth", "isabel", "isabella", "isabelle", "joana", "johanna", "juana", "juliana",
    "katharina", "margaret", "margarethe", "margarita", "margherita", "margrethe", "maria", "marie", "mary", "maría", "urraca", "victoria",
    "viktoria", "vittoria", "vitória", "wilhelmina", "élisabeth",
    "katariina", "kristiina", "maaria", "margareeta",
];

/// Tras estos nombres, el número pequeño se dice como ordinal: «siglo quinto».
const CON_ORDINAL: &[&str] = &[
    "siglo", "século", "segle", "secolo", "milenio", "milênio", "milénio", "mil·lenni", "millennio", "capítulo", "capítol", "capitolo", "tomo", "tom",
    "título", "títol", "titolo", "acto", "acte", "ato", "atto", "libro", "livro", "llibre", "canto", "cant", "artículo", "artigo", "article",
    "articolo", "vaticano", "vaticà", "dinastía", "dinastia", "legislatura", "legión", "legião", "legió", "legione", "parte", "cuarteto",
];

/// Tras estos, siempre como cardinal: «fase dos», «chapter four».
const CON_CARDINAL: &[&str] = &[
    // Español, gallego, portugués, catalán e italiano.
    "tipo", "tipus", "fase", "nivel", "nivell", "nível", "livello", "clase", "classe", "grupo", "grup", "gruppo", "grado", "grao", "grau", "categoría",
    "categoria", "zona", "escena", "cena", "scena", "anexo", "annex", "allegato", "apéndice", "apêndice", "apèndix", "appendice", "versión", "versão",
    "versió", "versione", "volumen", "volume", "volum", "sección", "seção", "secção", "secció", "sezione", "apartado", "apartat", "tabla", "táboa",
    "tabela", "taula", "tabella", "figura", "punto", "tema", "lección", "lição", "lliçó", "lezione", "unidad", "unidade", "unitat", "unità", "bloque",
    "bloco", "bloc", "blocco", "etapa", "tappa", "estadio", "estádio", "estadi", "stadio", "mundial", "mondiale", "ley", "lei", "legge", "part",
    // Inglés, francés y alemán.
    "chapter", "volume", "section", "type", "phase", "war", "book", "act", "scene", "appendix", "title", "class", "level", "stage", "grade", "group",
    "figure", "table", "unit", "bowl", "schedule", "tier", "zone", "category", "mark", "division", "chapitre", "partie", "tome", "livre", "scène",
    "annexe", "titre", "niveau", "groupe", "stade", "tableau", "kapitel", "teil", "band", "typ", "buch", "akt", "szene", "anhang", "artikel", "klasse",
    "stufe", "gruppe", "abschnitt", "tabelle", "abbildung", "hartz", "sgb",
    // Vasco.
    "kapitulua", "mota", "maila", "taldea", "atala", "eranskina",
    // Finés.
    "luku", "osa", "luokka", "taso", "tyyppi", "vaihe", "liite", "taulukko", "kuva",
];

/// Nombres que llevan delante el número aunque sea de una sola letra:
/// «I Congreso», «V Jornadas».
const CON_NUMERO_DELANTE: &[&str] = &[
    "congreso", "congresso", "congrés", "jornada", "xornada", "república", "repubblica", "guerra", "edición", "edição", "edició", "edizione",
    "aniversario", "aniversário", "aniversari", "anniversario", "centenario", "centenário", "centenari", "bienal", "biennal", "biennale", "feria",
    "feira", "fira", "fiera", "encuentro", "encontro", "encontre", "trobada", "incontro", "simposio", "simpósio", "simposi", "premio", "prémio",
    "prêmio", "premi", "concurso", "concurs", "concorso", "festival", "maratón", "maratona", "marató", "torneo", "torneio", "torneig", "copa",
    "coppa", "cumbre", "cúpula", "cimera", "cumio", "semana", "setmana", "settimana", "certamen", "certame", "conferencia", "conferência",
    "conferència", "conferenza", "reunión", "reunión", "reunião", "reunió", "riunione", "asamblea", "assembleia", "assemblea", "olimpiada",
    "olimpíada", "olimpiade", "juegos", "jogos", "jocs", "curso", "curs", "corso", "seminario", "seminário", "seminari", "foro", "fórum", "fòrum",
    "forum", "campeonato", "campionat", "campionato", "legislatura", "dinastía", "dinastia", "legión", "legião", "legió", "legione", "milenio",
    "milénio", "milênio", "siglo", "século", "segle", "secolo", "trofeo", "troféu", "trofeu", "gala", "muestra", "mostra", "convenio", "plan",
    "región", "distrito", "travesía", "carrera", "marcha", "salón", "taller", "obradoiro",
];

const ANIOS: &[&str] = &["año", "ano", "any", "anno", "year", "année", "an", "jahr", "urte", "urtea", "mundial", "bowl", "mmxx"];

/// Palabras tras las que un número romano va delante de su nombre («la II República»).
const DETERMINANTES: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "del", "al", "de", "en", "este", "esta", "su", "nuestro", "nuestra", "o", "a", "os", "as", "um", "uma", "do",
    "da", "dos", "das", "no", "na", "ao", "à", "dun", "dunha", "unha", "ó", "els", "les", "l", "dels", "il", "lo", "i", "gli", "le", "un", "uno",
    "dello", "della", "nel", "nella", "alla", "dal", "dalla", "sul", "sulla", "por", "pelo", "pela", "para", "per", "con", "com", "amb", "tras", "di",
];

/// Lo que nunca es el nombre al que acompaña el número.
const VACIAS: &[&str] = &[
    "y", "e", "i", "o", "u", "ou", "ed", "de", "del", "do", "da", "di", "en", "em", "a", "al", "ao", "es", "é", "è", "és", "fue", "foi", "fu", "que", "por",
    "para", "con", "com", "se", "no", "no", "não", "non", "como", "era", "ha", "está",
];

const CONJUNCIONES: &[&str] = &["y", "e", "i", "o", "u", "ou", "ed", "and", "et", "und", "eta", "or", "oder", "bis", "al", "a", "to", "à", "ao", "-", "–", ","];

/// Trozos de texto anteriores a `i`, del más cercano al más lejano: palabras,
/// comas y guiones. Se para en cualquier otro signo.
fn anteriores(c: &[char], mut i: usize, cuantos: usize) -> Vec<String> {
    let mut v = Vec::new();
    while i > 0 && v.len() < cuantos {
        let x = c[i - 1];
        if x == ' ' || x == '\u{a0}' {
            i -= 1;
        } else if x.is_alphanumeric() {
            let fin = i;
            while i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '·') {
                i -= 1;
            }
            v.push(c[i..fin].iter().collect());
        } else if matches!(x, ',' | '-' | '–') {
            v.push(x.to_string());
            i -= 1;
        } else if x == '.' && i >= 2 && c[i - 2].is_ascii_digit() {
            // «5. bis 7. Mai»: el punto es del ordinal.
            i -= 1;
        } else {
            break;
        }
    }
    v
}

/// Palabra que empieza en `i` tras uno o varios espacios.
fn siguiente(c: &[char], mut i: usize) -> String {
    while i < c.len() && matches!(c[i], ' ' | '\u{a0}') {
        i += 1;
    }
    c[i..].iter().take_while(|x| x.is_alphabetic() || **x == '·').collect()
}

fn esta(lista: &[&str], w: &str) -> bool {
    lista.contains(&w)
        // «Siglos», «capítulos», «parties», «chapters».
        || w.strip_suffix('s').is_some_and(|x| lista.contains(&x))
        || w.strip_suffix("es").is_some_and(|x| lista.contains(&x))
}

/// ¿Es femenino el nombre? Se mira la terminación.
fn femenino(codigo: &str, w: &str) -> bool {
    let w = w.strip_suffix('s').unwrap_or(w);
    if matches!(w, "día" | "dia" | "problema" | "programa" | "sistema" | "tema" | "planeta" | "pianeta" | "mapa" | "clima" | "idioma" | "poema") {
        return false;
    }
    let fin: &[&str] = match &codigo[..2] {
        "es" | "gl" => &["a", "ción", "sión", "xión", "dad", "dade", "tad", "tude", "tud", "umbre", "nave", "fase", "parte", "clase"],
        "pt" => &["a", "ção", "são", "dade", "tude", "gem", "fase", "parte", "classe"],
        "ca" => &["a", "ció", "sió", "tat", "tud", "fase", "part", "classe"],
        "it" => &["a", "zione", "sione", "tà", "tù", "trice", "fase", "parte", "classe", "legione"],
        _ => &["a"],
    };
    fin.iter().any(|x| w.ends_with(x))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Papel {
    Rey,
    Reina,
    Ordinal,
    Cardinal,
    Otro,
}

fn papel(w: &str) -> Papel {
    let min = w.to_lowercase();
    let mayuscula = w.chars().next().is_some_and(|x| x.is_uppercase());
    // En genitivo alemán: «Ludwigs XIV.».
    let raiz = min.strip_suffix('s').unwrap_or(&min);
    if mayuscula && (REYES.contains(&min.as_str()) || REYES.contains(&raiz)) {
        Papel::Rey
    } else if mayuscula && (REINAS.contains(&min.as_str()) || REINAS.contains(&raiz)) {
        Papel::Reina
    } else if esta(CON_ORDINAL, &min) {
        Papel::Ordinal
    } else if esta(CON_CARDINAL, &min) {
        Papel::Cardinal
    } else {
        Papel::Otro
    }
}

/// ¿Va delante «s.», «séc.» o «sec.» («s. XV»)?
fn siglo_abreviado(c: &[char], i: usize) -> bool {
    let antes: String = c[i.saturating_sub(6)..i].iter().collect::<String>().to_lowercase();
    let t = antes.trim_end();
    let palabra = |a: &str| t.strip_suffix(a).is_some_and(|r| !r.ends_with(|x: char| x.is_alphanumeric()));
    ["s.", "ss.", "sec.", "séc."].iter().any(|a| palabra(a))
}

/// Lee el número romano `c[i..j]`. Devuelve lo que hay que decir y dónde sigue
/// el texto, o `None` si eso no es un número.
pub fn leer(idioma: &dyn Idioma, c: &[char], i: usize, j: usize) -> Option<(String, usize)> {
    let codigo = idioma.codigo();
    let lengua = codigo.get(..2)?;
    if i > 0 && (c[i - 1].is_alphanumeric() || matches!(c[i - 1], '_' | '@' | '/' | '\\' | '.' | '\'' | '’' | '+')) {
        return None;
    }
    let tok = &c[i..j];
    let letras = tok.iter().take_while(|x| x.is_ascii_uppercase()).count();
    let n = valor(&tok[..letras])?;
    if letras < tok.len() {
        return if lengua == "fr" { sufijo_frances(idioma, &tok[..letras], &tok[letras..], n).map(|t| (t, j)) } else { None };
    }
    let sigue = c.get(j).copied();
    if sigue.is_some_and(|x| x.is_ascii_digit() || matches!(x, '_' | '@' | '/' | '\\' | '\'' | '’' | '+')) {
        return None;
    }
    let mut ant = anteriores(c, i, 7);
    if ant.is_empty() && matches!(lengua, "es" | "gl" | "pt" | "ca" | "it") && siglo_abreviado(c, i) {
        ant.push("siglo".to_string());
    }
    let sig = siguiente(c, j);
    // «Siglos XIX y XX», «capítulos I, II y III»: manda el nombre de delante.
    let es_romano = |w: &str| valor(&w.chars().collect::<Vec<_>>()).is_some();
    let salto = ant.iter().take_while(|w| es_romano(w) || CONJUNCIONES.contains(&w.to_lowercase().as_str())).count();
    let cadena = ant[..salto].iter().any(|w| es_romano(w));
    let nombre = ant.get(if cadena { salto } else { 0 }).cloned().unwrap_or_default();
    let nombre_min = nombre.to_lowercase();
    let mut papel = papel(&nombre);
    // «Carlos I de España y V de Alemania».
    if papel == Papel::Otro && ant.first().is_some_and(|w| CONJUNCIONES.contains(&w.as_str())) {
        if let Some(k) = (1..ant.len().saturating_sub(1)).find(|&k| es_romano(&ant[k])) {
            papel = match self::papel(&ant[k + 1]) {
                p @ (Papel::Rey | Papel::Reina) if matches!(sig.as_str(), "de" | "of" | "von" | "di" | "do" | "da" | "d") => p,
                _ => papel,
            };
        }
    }
    // Inicial de un apellido: «Juan V. Pérez».
    let inicial = letras == 1 && sigue == Some('.') && c.get(j + 1) == Some(&' ') && sig_mayuscula(c, j + 1);
    let gritada = |w: &str| w.chars().count() > 1 && w.chars().all(|x| x.is_uppercase()) && !es_romano(w);
    let sig_min = sig.to_lowercase();
    // «I» es también el artículo italiano y la «y» catalana.
    let encabeza = esta(CON_NUMERO_DELANTE, &sig_min) && !(tok[0] == 'I' && matches!(lengua, "it" | "ca")) && !matches!(lengua, "en" | "de" | "fr");
    let vale = if letras == 1 {
        matches!(tok[0], 'I' | 'V' | 'X')
            && !(inicial && lengua != "de")
            && (encabeza
                || lengua == "eu" && con_punto(idioma, c, i, j, n).is_some()
                || matches!(papel, Papel::Rey | Papel::Reina | Papel::Ordinal) && nombre_min != "malcolm" || papel == Papel::Cardinal && tok[0] != 'X')
    } else if tok.iter().all(|x| matches!(x, 'I' | 'V' | 'X')) {
        papel != Papel::Otro
            || match (lengua, tok) {
                (_, ['X', 'X', 'X']) => false,
                // «An IV drip»: suero intravenoso.
                ("en", ['I', 'V']) => nombre.chars().next().is_some_and(|x| x.is_uppercase()) && !gritada(&nombre),
                // «VI A MARÍA».
                (_, ['V', 'I']) => !gritada(&nombre) && (es_romano(&sig) || !sig.chars().next().is_some_and(|_| sig.chars().all(|x| x.is_uppercase()))),
                _ => true,
            }
    } else {
        papel != Papel::Otro || letras >= 4 && n >= 1000 || ANIOS.contains(&nombre_min.as_str())
    };
    if !vale {
        return None;
    }
    // ¿Va delante de su nombre? «La II República», «XXV edición».
    let delante = !sig.is_empty()
        && !es_romano(&sig)
        && !VACIAS.contains(&sig.to_lowercase().as_str())
        && !cadena
        && (nombre.is_empty() || nombre == "," || DETERMINANTES.contains(&nombre_min.as_str()));
    let cardinal = || idioma.cardinal(n, false);
    let texto = match lengua {
        "es" | "gl" | "pt" | "ca" | "it" => {
            let tope = if lengua == "it" { u64::MAX } else { 10 };
            if delante {
                let fem = femenino(codigo, &sig_min);
                let o = idioma.ordinal(n, fem)?;
                let plural = sig_min.ends_with('s') && lengua != "ca" && lengua != "it";
                match (lengua, plural) {
                    (_, true) => o.split(' ').map(|p| format!("{p}s")).collect::<Vec<_>>().join(" "),
                    ("es", _) if !fem => {
                        let o = o.replace("primero", "primer");
                        o.replace("tercero", "tercer")
                    }
                    _ => o,
                }
            } else {
                match papel {
                    Papel::Rey | Papel::Reina | Papel::Ordinal if n <= tope => {
                        let fem = papel == Papel::Reina || papel == Papel::Ordinal && femenino(codigo, &nombre_min);
                        // «Parte dos», pero «parte seconda».
                        if nombre_min.starts_with("parte") && lengua != "it" {
                            cardinal()
                        } else {
                            idioma.ordinal(n, fem)?
                        }
                    }
                    _ => cardinal(),
                }
            }
        }
        "fr" => match papel {
            Papel::Rey if n == 1 => "premier".to_string(),
            Papel::Reina if n == 1 => "première".to_string(),
            _ if n == 1 && matches!(nombre_min.as_str(), "chapitre" | "acte" | "livre" | "tome" | "article") => "premier".to_string(),
            _ => cardinal(),
        },
        "en" => match papel {
            Papel::Rey | Papel::Reina => format!("the {}", idioma.ordinal(n, false)?),
            _ if matches!(sig_min.as_str(), "century" | "centuries" | "olympiad" | "olympics" | "olympic") => idioma.ordinal(n, false)?,
            _ => cardinal(),
        },
        "de" => {
            let punto = sigue == Some('.');
            match papel {
                Papel::Rey | Papel::Reina => {
                    let t = rey_aleman(n, papel == Papel::Reina, &nombre_min, ant.get(1).map(|x| x.as_str()).unwrap_or(""))?;
                    return Some((t, j + punto_interno(c, j) as usize));
                }
                _ if punto => {
                    if let Some(r) = con_punto(idioma, c, i, j, n) {
                        return Some(r);
                    }
                    cardinal()
                }
                _ => cardinal(),
            }
        }
        "eu" => {
            if sigue == Some('.') {
                if let Some(r) = con_punto(idioma, c, i, j, n) {
                    return Some(r);
                }
            }
            match papel {
                Papel::Rey | Papel::Reina => format!("{}a", idioma.ordinal(n, false)?),
                _ => cardinal(),
            }
        }
        // «Kustaa toinen», «toisessa maailmansodassa».
        "fi" => match papel {
            Papel::Rey | Papel::Reina => idioma.ordinal(n, false)?,
            Papel::Otro if !sig.is_empty() && sig == sig_min && !cadena => fi::ordinal(n, fi::caso_de(&sig))?,
            _ => cardinal(),
        },
        _ => cardinal(),
    };
    Some((texto, j))
}

/// ¿Empieza por mayúscula la palabra que hay tras los espacios?
fn sig_mayuscula(c: &[char], i: usize) -> bool {
    siguiente(c, i).chars().next().is_some_and(|x| x.is_uppercase())
}

/// ¿El punto de `c[j]` es del número y no el final de la frase?
fn punto_interno(c: &[char], j: usize) -> bool {
    c.get(j) == Some(&'.')
        && match c.get(j + 1) {
            Some(' ' | '\u{a0}') => siguiente(c, j + 1).chars().next().is_some_and(|x| x.is_lowercase()),
            Some(x) => matches!(x, ',' | ';' | ':' | '-' | ')' | '?' | '!'),
            None => false,
        }
}

/// «XXe», «XIXème», «Ier», «Ire», «IInd».
fn sufijo_frances(idioma: &dyn Idioma, letras: &[char], sufijo: &[char], n: u64) -> Option<String> {
    let s: String = sufijo.iter().collect();
    // «Le», «Ce», «De», «Me» son palabras.
    if letras.len() == 1 && !matches!(letras[0], 'I' | 'V' | 'X') {
        return None;
    }
    match (n, s.as_str()) {
        (1, "er") => Some("premier".to_string()),
        (1, "re" | "ère" | "ere") => Some("première".to_string()),
        (2, "nd") => Some("second".to_string()),
        (2, "nde" | "de") => Some("seconde".to_string()),
        (2.., "e" | "ème" | "eme" | "ième" | "è") => idioma.ordinal(n, false),
        (2.., "es" | "èmes" | "emes" | "ièmes") => idioma.ordinal(n, false).map(|o| o + "s"),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Ordinales con punto: alemán y vasco
// ---------------------------------------------------------------------------

const MESES_DE: &[&str] = &[
    "Januar", "Jänner", "Februar", "Feber", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember", "Jan", "Feb",
    "Apr", "Jun", "Jul", "Aug", "Sep", "Sept", "Okt", "Nov", "Dez",
];

/// Nombres que casi siempre llevan delante un ordinal, con su género.
const TRAS_ORDINAL_DE: &[(&str, char)] = &[
    ("Jahrhundert", 'n'),
    ("Jahrtausend", 'n'),
    ("Jahrhunderts", 'n'),
    ("Jh", 'n'),
    ("Jhd", 'n'),
    ("Jhdt", 'n'),
    ("Weltkrieg", 'm'),
    ("Weltkrieges", 'm'),
    ("Weltkriegs", 'm'),
    ("Bundesliga", 'f'),
    ("Liga", 'f'),
    ("Klasse", 'f'),
    ("Etage", 'f'),
    ("Auflage", 'f'),
    ("Runde", 'f'),
    ("Generation", 'f'),
    ("Halbzeit", 'f'),
    ("Quartal", 'n'),
    ("Halbjahr", 'n'),
    ("Semester", 'n'),
    ("Lebensjahr", 'n'),
    ("Obergeschoss", 'n'),
    ("Stock", 'm'),
    ("Platz", 'm'),
    ("Geburtstag", 'm'),
    ("Jahrestag", 'm'),
    ("Advent", 'm'),
];

/// Palabras que abren frase: tras ellas el punto era un punto.
const ABREN_DE: &[&str] = &[
    "Der", "Die", "Das", "Den", "Dem", "Ein", "Eine", "Er", "Sie", "Es", "Ich", "Wir", "Ihr", "Dann", "Danach", "Wenn", "Und", "Aber", "In", "Im", "Am", "Auf",
    "Mit", "Bei", "Zu", "Für", "Von", "Nach", "Nun", "Jetzt", "Hier", "Dort", "Dies", "Diese", "Dieser", "Dieses", "Als", "Da", "So", "Wie", "Was", "Wer",
    "Wo", "Nicht", "Kein", "Keine", "Bitte", "Alle", "Um", "Ob", "Man", "Doch", "Seit",
];

const DATIVO_DE: &[&str] = &[
    "in", "an", "auf", "mit", "von", "bei", "nach", "aus", "zu", "vor", "hinter", "über", "unter", "neben", "zwischen", "seit", "während", "wegen", "trotz",
    "statt", "ab", "innerhalb", "außerhalb", "gegenüber",
];

/// Terminación del ordinal alemán según lo que lleve delante («am ersten»,
/// «der erste», «ein erster»). `None` si nada dice que sea un ordinal.
fn terminacion(ant: &[String], genero: char) -> Option<&'static str> {
    let p = ant.first().map(|x| x.to_lowercase()).unwrap_or_default();
    let p2 = ant.get(1).cloned().unwrap_or_default();
    let segun_genero = match genero {
        'f' => "e",
        'n' => "es",
        _ => "er",
    };
    Some(match p.as_str() {
        // «In der zweiten Klasse», «zu Beginn der zweiten Runde»; «der zweite Tag».
        "der" => {
            let sustantivo = ant.len() > 2 && p2.chars().next().is_some_and(|x| x.is_uppercase());
            if DATIVO_DE.contains(&p2.to_lowercase().as_str()) || sustantivo && genero != 'm' {
                "en"
            } else {
                "e"
            }
        }
        "die" | "das" | "ins" | "ans" | "aufs" | "fürs" | "durchs" | "diese" | "dieses" | "dieser" | "jede" | "jedes" | "jeder" | "jene" | "welche"
        | "welcher" | "welches" | "eine" | "keine" | "meine" | "deine" | "seine" | "ihre" | "unsere" | "eure" => "e",
        "am" | "im" | "vom" | "zum" | "zur" | "beim" | "den" | "dem" | "des" | "bis" | "ab" | "seit" | "von" | "nach" | "vor" | "mit" | "bei" => "en",
        "ein" | "kein" | "mein" | "dein" | "sein" | "ihr" | "unser" | "euer" => segun_genero,
        x if x.len() > 4 && (x.ends_with("em") || x.ends_with("en")) && ["ein", "kein", "mein", "dein", "sein", "ihr", "uns", "eur", "dies", "jed", "jen", "welch"].iter().any(|r| x.starts_with(r)) => "en",
        "einer" | "eines" | "einem" | "einen" | "seiner" | "ihrer" | "meiner" => "en",
        // «Der 5. und 6. Mai», «vom 5. bis 7. Mai»: como el anterior.
        "und" | "oder" | "," | "-" | "–" if ant.get(1).is_some_and(|x| x.chars().all(|y| y.is_ascii_digit())) => {
            return terminacion(&ant[2..], genero).or(Some(segun_genero));
        }
        _ => return None,
    })
}

/// Número con punto detrás, `c[i..j]`, que hace de ordinal: «1. Januar»,
/// «im 19. Jahrhundert», «2. kapitulua». `None` si el punto cierra la frase.
pub fn con_punto(idioma: &dyn Idioma, c: &[char], i: usize, j: usize, n: u64) -> Option<(String, usize)> {
    if n == 0 || c.get(j) != Some(&'.') {
        return None;
    }
    match idioma.codigo().get(..2)? {
        "de" => {
            if !matches!(c.get(j + 1), Some(' ' | '\u{a0}')) {
                return None;
            }
            let sig = siguiente(c, j + 1);
            let ant = anteriores(c, i, 6);
            let genero = TRAS_ORDINAL_DE.iter().find(|x| x.0 == sig).map(|x| x.1);
            let mes = MESES_DE.contains(&sig.as_str());
            let fin = terminacion(&ant, genero.unwrap_or('m'));
            let minuscula = sig.chars().next()?.is_lowercase();
            let es = mes || minuscula || genero.is_some() || fin.is_some() && !ABREN_DE.contains(&sig.as_str());
            // «1. bis 5.»: una enumeración también puede empezar así, pero
            // tras un punto de verdad vendría una mayúscula.
            if !es {
                return None;
            }
            let fin = fin.unwrap_or(match genero {
                Some('f') => "e",
                Some('n') => "es",
                // «Am Montag, 5. Mai».
                _ if mes && ant.iter().take(4).any(|x| matches!(x.to_lowercase().as_str(), "am" | "vom" | "zum" | "bis" | "ab" | "seit")) => "en",
                _ => "er",
            });
            Some((ordinal_de(n, fin)?, j + 1))
        }
        "fi" => fi::con_punto(c, j, n),
        "eu" => {
            // «VI.a», «3.ak»: la terminación va pegada.
            let pegado: String = c[j + 1..].iter().take_while(|x| x.is_alphabetic()).collect();
            if !pegado.is_empty() {
                let vale = ["a", "ak", "aren", "ari", "an", "en", "ean", "arekin", "eko", "ko", "era"].contains(&pegado.as_str());
                return if vale { Some((format!("{}{pegado}", idioma.ordinal(n, false)?), j + 1 + pegado.chars().count())) } else { None };
            }
            let sig = siguiente(c, j + 1);
            if c.get(j + 1) == Some(&' ') && sig.chars().next()?.is_lowercase() {
                return Some((idioma.ordinal(n, false)?, j + 1));
            }
            None
        }
        _ => None,
    }
}

/// Número escrito en `c[i..fin]` con su caso. En vasco lo dice la terminación
/// pegada: «5a» → «bosta», «2024ko» → «…lauko», «10ean» → «hamarrean»; en finés,
/// además, la palabra que cuenta. `None` si no hay nada que declinar.
pub fn declinado(idioma: &dyn Idioma, c: &[char], i: usize, fin: usize, n: u64) -> Option<(String, usize)> {
    if idioma.codigo().starts_with("fi") {
        return fi::declinado(c, i, fin, n);
    }
    if !idioma.codigo().starts_with("eu") {
        return None;
    }
    let pegado: String = c[fin..].iter().take_while(|x| x.is_alphabetic()).collect();
    const FINALES: &[&str] = &[
        "a", "ak", "ek", "ari", "ei", "eri", "aren", "en", "eren", "an", "ean", "etan", "ko", "eko", "ra", "era", "etara", "tik", "etik", "etatik", "rako",
        "erako", "raino", "eraino", "arekin", "ekin", "erekin", "ren", "ri", "rekin", "tan", "n", "k", "garren", "garrena", "garrenean", "garreneko",
    ];
    if !FINALES.contains(&pegado.as_str()) {
        return None;
    }
    let mut s = idioma.cardinal(n, false);
    let vocal = pegado.starts_with(['a', 'e', 'i', 'o', 'u']);
    if vocal && s.ends_with('r') {
        s.push('r');
    }
    // «Hamaika», «mila»: la «a» del artículo se funde con la del número.
    if s.ends_with('a') && pegado.starts_with('a') {
        s.pop();
    }
    if pegado.starts_with("garren") && s.ends_with("bost") {
        s.pop();
    }
    Some((s + &pegado, fin + pegado.chars().count()))
}

/// «50 €:n», «2 km:n»: el finés declina también lo que cuenta el número.
pub fn medida_declinada(idioma: &dyn Idioma, c: &[char], fin: usize, n: u64) -> Option<(String, usize)> {
    if idioma.codigo().starts_with("fi") { fi::medida_declinada(c, fin, n) } else { None }
}

/// ¿Sigue a un número romano otro mayor unido con un guion: «siglos XVI-XVIII»?
pub fn sigue_tramo(c: &[char], i: usize, j: usize) -> bool {
    let largo = c[(j + 1).min(c.len())..].iter().take_while(|x| x.is_alphanumeric()).count();
    matches!(c.get(j), Some('-' | '–')) && largo > 0 && valor(&c[i..j]).zip(valor(&c[j + 1..j + 1 + largo])).is_some_and(|(a, b)| b > a)
}

/// «Ludwig der vierzehnte», «von Ludwig dem vierzehnten», «Elisabeths der zweiten».
fn rey_aleman(n: u64, reina: bool, nombre: &str, antes: &str) -> Option<String> {
    let base = |x: &str| REYES.contains(&x) || REINAS.contains(&x);
    let genitivo = !base(nombre) && nombre.strip_suffix('s').is_some_and(base);
    let antes = antes.to_lowercase();
    let dativo = DATIVO_DE.contains(&antes.as_str()) || matches!(antes.as_str(), "vom" | "beim" | "zum" | "zur" | "dem");
    let acusativo = matches!(antes.as_str(), "für" | "gegen" | "durch" | "ohne" | "um" | "den");
    let (articulo, fin) = match (reina, genitivo, dativo, acusativo) {
        (false, true, ..) => ("des", "en"),
        (false, _, true, _) => ("dem", "en"),
        (false, _, _, true) => ("den", "en"),
        (false, ..) => ("der", "e"),
        (true, true, ..) | (true, _, true, _) => ("der", "en"),
        (true, ..) => ("die", "e"),
    };
    Some(format!("{articulo} {}", ordinal_de(n, fin)?))
}

/// Pone en su caso el día de una fecha alemana escrita con cifras en `c[i..]`:
/// «am 24.12.2024» → «am vierundzwanzigsten Dezember». En los demás idiomas
/// deja la fecha como está.
pub fn declinar_fecha(idioma: &dyn Idioma, fecha: String, dia: u32, c: &[char], i: usize) -> String {
    if !idioma.codigo().starts_with("de") {
        return fecha;
    }
    let fin = terminacion(&anteriores(c, i, 6), 'm').unwrap_or("er");
    match (ordinal_de(dia as u64, "er"), ordinal_de(dia as u64, fin)) {
        (Some(a), Some(b)) => fecha.strip_prefix(a.as_str()).map(|resto| format!("{b}{resto}")).unwrap_or(fecha),
        _ => fecha,
    }
}

/// Fecha alemana o finesa sin año, «24.12.»: devuelve día y mes si `c[i..]` lo es, y
/// dónde sigue el texto.
pub fn fecha_corta(idioma: &dyn Idioma, c: &[char], i: usize) -> Option<(u32, u32, usize)> {
    if !matches!(&idioma.codigo()[..2], "de" | "fi") {
        return None;
    }
    let cifras = |k: usize| c[k.min(c.len())..].iter().take_while(|x| x.is_ascii_digit()).count();
    let numero = |k: usize, n: usize| c[k..k + n].iter().fold(0, |a, x| a * 10 + x.to_digit(10).unwrap_or(0));
    let a = cifras(i);
    let b = cifras(i + a + 1);
    let fin = i + a + 1 + b;
    if !(1..=2).contains(&a) || !(1..=2).contains(&b) || c.get(i + a) != Some(&'.') || c.get(fin) != Some(&'.') || cifras(fin + 1) > 0 {
        return None;
    }
    let (dia, mes) = (numero(i, a), numero(i + a + 1, b));
    if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
        return None;
    }
    Some((dia, mes, fin + punto_interno(c, fin) as usize))
}

/// Hora finesa escrita con punto, «klo 14.05»: horas, minutos y dónde sigue.
pub fn hora_con_punto(idioma: &dyn Idioma, c: &[char], i: usize) -> Option<(u32, u32, usize)> {
    if idioma.codigo().starts_with("fi") { fi::hora_con_punto(c, i) } else { None }
}

/// Sigla finesa con su caso, `sigla` seguida de «:n» en `c[j..]`: cómo se dice
/// la última letra y dónde sigue el texto.
pub fn sigla_declinada(idioma: &dyn Idioma, sigla: &[char], c: &[char], j: usize) -> Option<(String, usize)> {
    if !idioma.codigo().starts_with("fi") {
        return None;
    }
    let (terminacion, fin) = fi::pegada(c, j)?;
    Some((fi::letra_declinada(*sigla.last()?, &terminacion)?, fin))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Option<u64> {
        valor(&s.chars().collect::<Vec<_>>())
    }

    #[test]
    fn valores() {
        for (s, n) in [("I", 1), ("IV", 4), ("IX", 9), ("XIV", 14), ("XIX", 19), ("XL", 40), ("XCIX", 99), ("MCMXCII", 1992), ("MMXXVI", 2026)] {
            assert_eq!(v(s), Some(n), "{s}");
        }
        for s in ["", "IIII", "IIX", "VX", "IC", "XXXX", "DVD", "LCD", "MIL", "CIVIL", "AB"] {
            assert_eq!(v(s), None, "{s}");
        }
    }
}
