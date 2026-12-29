//! Género de lo que se cuenta: «dos carpetas» no pide lo mismo que «duas
//! pastas», «dues carpetes» o «eine Datei».
//!
//! Se deduce de la terminación y de listas de excepciones escritas a mano y
//! contrastadas con el artículo que lleva cada nombre en textos corrientes.
//! Todas las funciones devuelven `Some(true)` si la palabra es un nombre (o un
//! adjetivo) femenino, `Some(false)` si es masculino y `None` si no parece un
//! nombre: tras «1 de», «21 y» o «3 es» el número va suelto.

/// ¿Acaba la palabra en alguna de estas terminaciones?
fn acaba(p: &str, fines: &[&str]) -> bool {
    fines.iter().any(|f| p.ends_with(f))
}

/// Busca la palabra y su singular (sin «s», sin «es», «-ces» → «-z»).
fn esta(p: &str, lista: &[&str]) -> bool {
    if lista.contains(&p) {
        return true;
    }
    let Some(sin_s) = p.strip_suffix('s') else { return false };
    if lista.contains(&sin_s) {
        return true;
    }
    match sin_s.strip_suffix('e') {
        Some(raiz) => lista.contains(&raiz) || raiz.strip_suffix('c').is_some_and(|r| lista.contains(&format!("{r}z").as_str())),
        None => false,
    }
}

/// Masculinos en «-a» de origen griego y otros, comunes a las lenguas
/// romances salvo en detalles de escritura (que también están).
const EN_A: &[&str] = &[
    "día", "dia", "mapa", "planeta", "planeda", "cometa", "problema", "tema", "sistema", "programa", "programma", "idioma", "clima", "drama",
    "dramma", "poema", "esquema", "schema", "diagrama", "diagramma", "fantasma", "dilema", "dilemma", "lema", "teorema", "síntoma", "sintoma",
    "síntoma", "símptoma", "diploma", "emblema", "crucigrama", "telegrama", "telegramma", "panorama", "pijama", "pigiama", "pixama", "anagrama",
    "organigrama", "organigramma", "pentagrama", "holograma", "pictograma", "aroma", "axioma", "cisma", "scisma", "cromosoma", "enigma",
    "estigma", "prisma", "trauma", "genoma", "hematoma", "ematoma", "monograma", "fonema", "morfema", "carisma", "dogma", "plasma", "cinema",
    "cine", "quilograma", "kilograma", "tranvía", "sofá", "papá", "gorila", "koala", "panda", "puma", "guardia", "yoga", "vodka", "delta",
    "pirata", "poeta", "atleta", "profeta", "colega", "collega", "camarada", "cura", "papa", "monarca", "patriarca", "chá", "crachá", "aba",
     "chilogramma", "cinéma",
];

/// Masculinos en «-a»: los de la lista y los de oficio («-ista»).
fn en_a(p: &str) -> bool {
    p != "aba" && p != "abas" && esta(p, EN_A) || acaba(p, &["ista", "istas"]) && !matches!(p, "lista" | "listas" | "vista" | "vistas" | "pista" | "pistas" | "revista" | "revistas" | "conquista" | "conquistas" | "llista" | "llistes" | "autopista" | "autopistas" | "autopistes" | "pistes" | "vistes" | "revistes" | "entrevistes" | "conquistes" | "arestes" | "entrevista" | "entrevistas" | "arista" | "aristas")
}

// ---------------------------------------------------------------------------
// Español
// ---------------------------------------------------------------------------

const NO_ES: &[&str] = &[
    "del", "que", "por", "para", "con", "sin", "son", "era", "fue", "como", "más", "mas", "menos", "entre", "hasta", "desde", "sobre", "the",
    "los", "las", "una", "uno", "unos", "unas", "nos", "está", "están", "hay", "han", "pero", "cuando", "donde", "punto", "coma", "según",
    "contra", "ante", "bajo", "tras", "durante", "mediante", "hacia", "aunque", "porque", "pues", "sino", "también", "tampoco", "muy", "aquí",
    "allí", "ahora", "hoy", "ayer", "mañana", "siempre", "nunca", "este", "esta", "esto", "ese", "esa", "eso", "ella", "ellos", "ellas", "ser",
    "será", "sería", "sea", "tiene", "tienen", "puede", "pueden", "debe", "hace", "había", "fueron", "eran", "igual", "cada", "todo", "toda",
    "quien", "quién", "cual", "cuál", "mil", "millón", "millones", "medio", "media", "barra", "guion", "guión",
];

/// Femeninos que no lo parecen por su terminación.
const FEM_ES: &[&str] = &[
    "clase", "subclase", "frase", "base", "fase", "noche", "tarde", "calle", "nube", "parte", "gente", "llave", "clave", "nave", "aeronave",
    "nieve", "leche", "carne", "sangre", "muerte", "suerte", "fuente", "corriente", "mente", "serpiente", "torre", "sede", "red", "pared", "sed",
    "ley", "luz", "cruz", "voz", "paz", "raíz", "raiz", "vez", "nariz", "matriz", "cicatriz", "actriz", "lombriz", "perdiz", "nuez", "piel",
    "sal", "señal", "cárcel", "miel", "imagen", "virgen", "orden", "órden", "mujer", "flor", "coliflor", "labor", "razón", "sinrazón", "mano",
    "foto", "moto", "radio", "web", "app", "url", "madre", "ave", "fiebre", "liebre", "higiene", "tos", "res", "col", "cal", "vocal", "central",
    "sucursal", "terminal", "espiral", "diagonal", "credencial", "catedral", "postal", "tribu", "salud", "costumbre", "índole", "mole", "peste",
    "hélice", "catástrofe", "variante", "constante", "patente", "vertiente", "pendiente", "ubre", "legumbre", "merced", "libido", "dinamo",
    "crin", "sien", "sartén", "comezón", "quemazón", "faz", "hoz", "coz", "tez", "niñez", "vejez", "validez", "rapidez", "timidez", "estupidez",
    "escasez", "superficie", "multimedia", "sim", "wifi", "cama", "ip", "wiki", "beta", "alarma", "interfaz", "interface", "caché",
];

const MASC_ES: &[&str] = &[
    "camión", "avión", "guion", "guión", "gorrión", "embrión", "anfitrión", "bastión", "sarampión", "pie", "análisis", "énfasis", "oasis",
    "paréntesis", "éxtasis", "apocalipsis", "ciempiés", "alias", "noventa",
];

/// Singular sin tilde desplazada: «imágenes» → «imagen», «canciones» → «cancion».
fn llana(p: &str) -> String {
    p.replace('á', "a").replace('é', "e").replace('í', "i").replace('ó', "o").replace('ú', "u")
}

pub fn espanol(p: &str) -> Option<bool> {
    if p.chars().count() < 3 || NO_ES.contains(&p) {
        return None;
    }
    if en_a(p) || MASC_ES.contains(&p) {
        return Some(false);
    }
    let l = llana(p);
    let en = |lista: &[&str]| esta(p, lista) || esta(&l, lista) || lista.iter().any(|x| llana(x) == l || format!("{}es", llana(x)) == l);
    if en(MASC_ES) {
        return Some(false);
    }
    let fem = acaba(p, &["a", "as", "ión", "iones", "dad", "dades", "tad", "tades", "tud", "tudes", "umbre", "umbres", "ie", "ies", "triz", "trices", "sis", "itis"]);
    Some(fem || en(FEM_ES))
}

/// «Un aula», «un área»: femeninos que empiezan por «a» tónica.
pub fn a_tonica(p: &str) -> bool {
    matches!(
        p,
        "agua" | "águila" | "aula" | "arma" | "área" | "hacha" | "alma" | "ala" | "ave" | "ancla" | "hada" | "habla" | "arpa" | "asa" | "alga" | "ánima" | "ansia" | "arca" | "aspa" | "hambre" | "acta"
    )
}

// ---------------------------------------------------------------------------
// Gallego
// ---------------------------------------------------------------------------

const NO_GL: &[&str] = &[
    "que", "por", "para", "con", "sen", "son", "era", "foi", "como", "máis", "mais", "menos", "entre", "ata", "dende", "desde", "sobre", "dos",
    "das", "nos", "nas", "aos", "unha", "uns", "unhas", "está", "están", "hai", "pero", "cando", "onde", "punto", "coma", "segundo",
    "contra", "ante", "baixo", "tras", "durante", "cara", "aínda", "porque", "pois", "senón", "tamén", "tampouco", "moi", "aquí", "agora",
    "hoxe", "onte", "mañá", "sempre", "nunca", "este", "esta", "isto", "ese", "esa", "iso", "ela", "eles", "elas", "ser", "será", "sexa", "ten",
    "teñen", "pode", "poden", "debe", "fai", "había", "igual", "cada", "todo", "toda", "quen", "cal", "mil", "millón", "millóns", "medio",
    "media", "barra", "guión", "non", "nin", "polo", "pola", "polos", "polas",
];

const FEM_GL: &[&str] = &[
    "clase", "frase", "base", "fase", "noite", "medianoite", "tarde", "nube", "parte", "xente", "chave", "clave", "nave", "neve", "carne", "morte",
    "sorte", "fonte", "ponte", "corrente", "mente", "serpe", "torre", "sede", "rede", "parede", "lei", "luz", "cruz", "voz", "paz", "raíz",
    "vez", "matriz", "cicatriz", "actriz", "noz", "pel", "sal", "man", "foto", "moto", "radio", "web", "app", "url", "nai", "muller", "ave",
    "febre", "lebre", "hixiene", "vocal", "central", "sucursal", "terminal", "espiral", "diagonal", "catedral", "postal", "tribo", "saúde",
    "flor", "coliflor", "labor", "dor", "cor", "calor", "suor", "orde", "orixe", "árbore", "crise", "análise", "hipótese", "tese", "síntese",
    "dose", "elipse", "paréntese", "catástrofe", "variante", "constante", "vertente", "pendente", "imaxe", "mensaxe", "viaxe", "paisaxe",
    "linguaxe", "personaxe", "pasaxe", "vantaxe", "desvantaxe", "porcentaxe", "aprendizaxe", "homenaxe", "montaxe", "reportaxe", "marxe",
    "irmá", "curmá", "mazá", "campá", "ventá", "la", "ra", "acrópole", "metrópole", "canle", "interface", "interfaz", "internet", "lente", "ligazón", "caché", "fin", "tos", "cal", "col", "sen", "razón", "sede", "peste", "arte", "sebe", "ponte", "gripe", "couve",
    "nova", "superficie", "serie", "especie", "calidade", "idade", "señal", "wifi", "alma",
];

const MASC_GL: &[&str] = &["camión", "avión", "guión", "embrión", "anfitrión", "bastión", "pé", "corazón", "sinal", "traxe"];

pub fn gallego(p: &str) -> Option<bool> {
    if p.chars().count() < 3 || NO_GL.contains(&p) {
        return None;
    }
    let sin_s = p.strip_suffix('s').unwrap_or(p);
    if en_a(p) || MASC_GL.contains(&p) || MASC_GL.contains(&sin_s) {
        return Some(false);
    }
    let fem = acaba(p, &["a", "as", "ión", "ións", "dade", "dades", "tade", "tades", "tude", "tudes", "ie", "ies", "triz", "trices", "sis", "itis", "axe", "axes"]);
    Some(fem || esta(p, FEM_GL) || esta(p, &["razón", "ligazón"]))
}

// ---------------------------------------------------------------------------
// Portugués
// ---------------------------------------------------------------------------

const NO_PT: &[&str] = &[
    "que", "por", "para", "com", "sem", "são", "era", "foi", "como", "mais", "menos", "entre", "até", "desde", "sobre", "dos", "das", "nos",
    "nas", "aos", "uma", "uns", "umas", "está", "estão", "tem", "têm", "mas", "quando", "onde", "ponto", "vírgula", "segundo", "contra",
    "ante", "sob", "trás", "durante", "embora", "porque", "pois", "senão", "também", "tampouco", "muito", "aqui", "ali", "agora", "hoje",
    "ontem", "amanhã", "sempre", "nunca", "este", "esta", "isto", "esse", "essa", "isso", "ela", "eles", "elas", "ser", "será", "seja", "pode",
    "podem", "deve", "faz", "havia", "igual", "cada", "todo", "toda", "quem", "qual", "mil", "milhão", "milhões", "meio", "meia", "barra",
    "hífen", "não", "nem", "pelo", "pela", "pelos", "pelas",
];

const FEM_PT: &[&str] = &[
    "classe", "subclasse", "frase", "base", "fase", "noite", "tarde", "nuvem", "parte", "gente", "chave", "nave", "neve", "carne", "morte",
    "sorte", "fonte", "ponte", "corrente", "mente", "semente", "serpente", "torre", "sede", "rede", "parede", "lei", "luz", "cruz", "voz", "paz",
    "raiz", "vez", "matriz", "cicatriz", "atriz", "noz", "pele", "mão", "foto", "moto", "web", "url", "mãe", "mulher", "colher", "ave", "febre",
    "greve", "higiene", "vogal", "central", "filial", "espiral", "diagonal", "catedral", "tribo", "saúde", "flor", "cor", "dor", "ordem",
    "origem", "árvore", "crise", "análise", "hipótese", "tese", "síntese", "dose", "elipse", "catástrofe", "variante", "constante", "vertente",
    "maçã", "manhã", "irmã", "lã", "rã", "avó", "arte", "gripe", "couve", "série", "espécie", "superfície", "variável", "fé", "tevê", "tv",
    "estante", "enchente", "lente", "patente", "fome", "vontade", "metade", "tosse", "face", "interface", "nota", "razão", "gravidez",
    "timidez", "rapidez", "validez", "sensatez", "wiki", "posse", "chance", "tomada", "live", "playlist", "tag", "dica", "senha",
    "sigla", "sílaba", "crase", "faringe", "laringe", "estirpe", "plebe", "prole", "índole", "mercê",
    "performance", "frente", "palavra-passe", "interfaces", "solidão", "multidão", "escuridão", "certidão", "gratidão", "servidão", "mansidão", "aptidão", "lentidão", "exatidão", "retidão", "imensidão",
    "questão", "gestão", "sugestão", "digestão", "combustão", "congestão", "exaustão",
    "solidões", "multidões", "escuridões", "certidões", "aptidões", "questões", "gestões", "sugestões", "razões",
];

const MASC_PT: &[&str] = &[
    "coração", "corações", "caixão", "caixões", "anfitrião", "anfitriões", "extra", "extras", "avião", "aviões", "espião", "espiões", "escorpião", "escorpiões", "camião", "camiões", "gavião", "gaviões", "pião",
    "piões", "brasão", "brasões", "artesão", "artesãos", "parmesão", "fã", "fãs", "ímã", "ímãs", "divã", "talismã", "homem", "homens", "pajem",
     "lobisomem", "quebra-cabeça", "quebra-cabeças", "guarda-roupa", "guarda-chuva", "pé", "pés", "mês", "meses", "telefonema",
    "telefonemas", "crachá", "crachás", "chá", "chás", "sofá", "sofás",
];

pub fn portugues(p: &str) -> Option<bool> {
    if p.chars().count() < 3 || NO_PT.contains(&p) {
        return None;
    }
    if en_a(p) || MASC_PT.contains(&p) {
        return Some(false);
    }
    let fem = acaba(
        p,
        &[
            "a", "as", "ção", "ções", "são", "sões", "ião", "iões", "dade", "dades", "tude", "tudes", "gem", "gens", "ice", "ices", "ie", "ies", "triz",
            "trizes", "ite", "ose", "xão", "xões", "ância", "ência",
        ],
    ) && !matches!(p, "índice" | "índices" | "vértice" | "vértices" | "apêndice" | "apêndices" | "limite" | "limites" | "site" | "sites" | "satélite" | "satélites" | "convite" | "convites" | "cálice" | "website" | "websites" | "palpite" | "granite" | "apetite" | "componente");
    let nuvens = p.strip_suffix("ns").map(|r| format!("{r}m"));
    Some(fem || esta(p, FEM_PT) || nuvens.is_some_and(|n| FEM_PT.contains(&n.as_str())))
}

// ---------------------------------------------------------------------------
// Catalán
// ---------------------------------------------------------------------------

const NO_CA: &[&str] = &[
    "de", "en", "el", "al", "la", "li", "es", "és", "ha", "he", "on", "si", "no", "ni", "ja", "jo", "tu", "ho", "hi", "us", "et", "em", "un", "ens", "els", "les",
    "del", "dels", "que", "per", "amb", "sense", "són", "era", "fou", "com", "més", "menys", "entre", "fins", "des", "sobre",
    "als", "una", "uns", "unes", "està", "estan", "però", "quan", "on", "punt", "coma", "segons", "contra", "davant", "sota",
    "rere", "durant", "cap", "encara", "perquè", "doncs", "sinó", "també", "tampoc", "molt", "aquí", "allà", "ara", "avui", "ahir", "demà",
    "sempre", "mai", "aquest", "aquesta", "això", "aquell", "ella", "ells", "elles", "ser", "serà", "sigui", "pot", "poden", "deu", "fa",
    "havia", "igual", "cada", "tot", "tota", "qui", "qual", "mil", "milió", "milions", "mig", "mitja", "barra", "guió", "pel", "pels",
    "va", "van", "han",
];

const FEM_CA: &[&str] = &[
    "mà", "mans", "nit", "llum", "veu", "llei", "clau", "nau", "pau", "creu", "neu", "sal", "mel", "pell", "part", "sort", "mort", "gent",
    "font", "ment", "dent", "serp", "carn", "sang", "fam", "foto", "moto", "ràdio", "tribu", "imatge", "base", "frase", "classe", "fase",
    "febre", "torre", "sèrie", "espècie", "superfície", "crisi", "tesi", "dosi", "hipòtesi", "anàlisi", "síntesi", "app", "url", "web", "tos",
    "arrel", "vall", "ordre", "flor", "olor", "suor", "calor", "remor", "por", "mare", "dona", "salut", "virtut", "joventut",
     "catedral", "postal", "vocal", "central", "sucursal", "terminal", "espiral", "diagonal", "set", "pols", "presó", "cançó",
    "raó", "lliçó", "llavor", "claror", "xocolata", "constant", "variant", "actriu", "matriu", "cicatriu", "institutriu",
    "directriu", "falç", "calç", "veritat", "meitat", "edat", "ciutat", "amistat", "allau", "son", "sang", "host", "crin", "xarxa",
    "síl·laba", "au", "clau", "cua", "aigua", "llengua", "nació", "estació", "llar", "mar", "claus", "neus", "ments", "aptitud", "actitud",
    "llet", "fe", "clariana", "imatge", "piràmide", "catàstrofe", "massacre", "tele", "marató", "platja", "ordres", "caixa", "classe", "wifi", "wiki", "sim", "fi", "merda", "higiene", "multitud", "arma",
];

const MASC_CA: &[&str] = &[
    "estat", "resultat", "soldat", "tractat", "comitat", "dictat", "jurat", "mandat", "certificat", "home", "pare", "nom", "número", "lloc",
    "arxipèlag", "avió", "camió", "guió", "embrió", "amfitrió", "bastió", "campió", "peó", "germà", "capità", "estiu", "riu", "motiu", "arxiu",
    "objectiu", "èmfasi", "oasi", "parèntesi", "èxtasi", "pseudònim", "sostre", "llibre", "centre", "metre", "nombre", "ministre", "mestre",
    "registre", "quadre", "arbre", "timbre", "canvi", "text", "temps", "dilluns", "dimarts", "dimecres", "dijous", "divendres", "dissabte",
    "diumenge", "nens", "vespre", "membre", "encontre", "altre", "poble", "exemple", "títol", "article", "vehicle", "cercle", "segle", "doble",
    "moble", "cable", "simple", "triple", "deute", "dubte", "compte", "ritme", "terme", "volum", "bloc", "museu", "esforç", "estàndard", "sou",
    "exèrcit", "gest", "coet", "carrer", "peu", "peus", "dia", "dies", "gener", "febrer", "març", "abril", "maig", "juny", "juliol", "agost",
    "setembre", "octubre", "novembre", "desembre", "exemples", "col·legi", "home", "jove", "monstre", "príncep", "client", "agent", "pacient",
    "accent", "moment", "element", "document", "import", "aeroport", "transport", "esport", "suport", "port", "sector", "autobus", "mes",
    "mesos", "interès", "interessos", "país", "països", "accés", "accessos", "procés", "processos", "ingrés", "ingressos", "anglès", "francès",
    "congrés", "congressos", "gas", "vas", "cas", "pas", "nas", "braç", "peix", "calaix", "reflex", "índex", "codi", "servei", "remei", "dret",
    "minut", "segon", "pa", "pla", "ple", "vi", "camp", "grup", "equip", "tipus", "virus", "campus", "bonus", "focus", "corpus",
    "missatges",
    // Singular en «-e»: su plural en «-es» se confunde con el femenino.
    "cotxe", "conte", "missatge", "metge", "oncle", "regne", "informe", "comte", "beure", "aire", "contacte", "salvatge", "acte", "assumpte",
    "efecte", "lladre", "deure", "diable", "jutge", "aspecte", "rellotge", "eix", "eixe", "projecte", "miracle", "rastre", "deute", "desastre",
    "quilòmetre", "producte", "uniforme", "contracte", "somriure", "pollastre", "afecte", "vidre", "formatge", "objecte", "ostatge", "rostre",
    "avantatge", "marge", "delicte", "signe", "temple", "subjecte", "combustible", "impacte", "garatge", "districte", "xantatge", "període",
    "angle", "rifle", "setge", "mètode", "tatuatge", "fetge", "conflicte", "tigre", "llenguatge", "equipatge", "pacte", "còmplice", "massatge",
    "centímetre", "mil·límetre", "ventre", "desordre", "triangle", "concepte", "mascle", "passatge", "dinosaure", "orfe", "percentatge",
    "paisatge", "litre", "defecte", "torpede", "colze", "oracle", "obstacle", "maquillatge", "drone", "culte", "arquitecte", "organisme",
    "mecanisme", "abisme", "gènere", "vincle", "filtre", "asteroide", "insecte", "descompte", "trimestre", "espectre", "habitatge", "cogombre",
    "algoritme", "algorisme", "fusible", "engranatge", "cilindre", "cofre", "orgasme", "sastre", "paràmetre", "mode", "androide", "iframe",
    "nexe", "annexe", "índice", "sistema", "lector", "termòmetre", "perímetre", "astre", "dígraf", "ministeri", "nadó",
    "paraigua", "rentavaixella", "seu", "teu", "meu", "nostre", "vostre", "col·lapse", "eclipsi", "reflexe", "codi", "bosc", "gos", "peatge",
    "viatge", "personatge", "muntatge", "doblatge", "aprenentatge", "voltatge", "muscle", "circuit", "satèl·lit", "deixeble",
];

pub fn catalan(p: &str) -> Option<bool> {
    if p.chars().count() < 2 || NO_CA.contains(&p) {
        return None;
    }
    let sin_s = p.strip_suffix('s').unwrap_or(p);
    // «Dies», «problemes», «homes»: masculinos con el plural en «-es».
    let en_es = p.strip_suffix("es").map(|r| format!("{r}a"));
    if en_a(p) || en_es.as_deref().is_some_and(|x| EN_A.contains(&x) || en_a(x)) {
        return Some(false);
    }
    if MASC_CA.contains(&p) || MASC_CA.contains(&sin_s) {
        return Some(false);
    }
    // «Mans», «raons», «cançons»: el plural recupera la «n».
    let sin_ns = p.strip_suffix("ns").map(|r| (format!("{r}ó"), format!("{r}n")));
    if esta(p, FEM_CA) || sin_ns.is_some_and(|(a, b)| FEM_CA.contains(&a.replace("oó", "ó").as_str()) || FEM_CA.contains(&b.as_str())) {
        return Some(true);
    }
    if acaba(p, &["atge", "atges"]) {
        return Some(matches!(p, "imatge" | "imatges"));
    }
    if acaba(p, &["dors"]) {
        return Some(false);
    }
    let fem = acaba(
        p,
        &[
            "a", "ció", "cions", "sió", "sions", "gió", "gions", "nió", "nions", "xió", "xions", "stió", "stions", "itat", "itats", "etat", "etats",
            "ltat", "ltats", "rtat", "rtats", "ntat", "ntats", "utat", "utats", "tud", "tuds", "ícia", "ie", "driu", "itis", "es",
        ],
    );
    // «-res» de «-re» («llibres», «metres») y «-bles» de «-ble» son masculinos casi siempre.
    let dudoso = acaba(p, &["bres", "ples", "cles", "bles", "gles", "tges"]) && !matches!(p, "taules" | "regles" | "obres" | "tecles" | "ombres" | "cambres" | "febres" | "fibres" | "síl·labes" | "etiquetes" | "ordres");
    Some(fem && !dudoso)
}

// ---------------------------------------------------------------------------
// Italiano (solo cambia «un», «uno» y «una»)
// ---------------------------------------------------------------------------

const NO_IT: &[&str] = &[
    "del", "della", "dello", "dei", "degli", "delle", "che", "per", "con", "senza", "sono", "era", "come", "più", "meno", "tra", "fra", "fino",
    "sino", "sopra", "sotto", "gli", "una", "uno", "nel", "nella", "nei", "nelle", "alla", "allo", "agli", "alle", "dal", "dalla", "dai", "sul",
    "sulla", "sui", "sulle", "sta", "stanno", "hanno", "però", "quando", "dove", "punto", "virgola", "secondo", "contro", "durante", "anche",
    "ancora", "perché", "poi", "molto", "qui", "ora", "oggi", "ieri", "domani", "sempre", "mai", "questo", "questa", "quello", "quella", "lei",
    "lui", "loro", "essere", "sarà", "sia", "può", "possono", "deve", "fa", "aveva", "ogni", "tutto", "tutta", "chi", "quale", "mille",
    "milione", "milioni", "mezzo", "mezza", "barra", "trattino", "non", "né", "ha", "su", "si", "è",
];

const FEM_IT: &[&str] = &[
    "chiave", "classe", "sottoclasse", "frase", "base", "fase", "notte", "parte", "gente", "mente", "fonte", "morte", "arte", "carne", "neve",
    "nave", "legge", "rete", "luce", "voce", "croce", "pace", "estate", "madre", "moglie", "torre", "febbre", "sede", "fede", "siepe", "volpe",
    "lente", "sorte", "corrente", "sorgente", "foto", "moto", "auto", "radio", "mano", "mail", "email", "e-mail", "app", "chat", "password",
    "analisi", "crisi", "tesi", "ipotesi", "sintesi", "url", "webcam", "demo", "serie", "specie", "superficie", "immagine", "origine",
    "indagine", "vertigine", "fuliggine", "ruggine", "radice", "cornice", "matrice", "vernice", "cicatrice", "attrice", "lavatrice", "calcolatrice",
    "stampante", "variante", "costante", "patente", "tangente", "sfaccettatura", "pelle", "valle", "stelle", "cenere", "polvere",
    "opinione", "unione", "riunione", "regione", "religione", "ragione", "stagione", "prigione", "canzone", "playlist", "live", "newsletter", "console", "cache", "fine", "percentuale", "emoji",
    "wifi", "sim", "tv", "band", "star", "gang", "community", "privacy", "query", "capitale", "vocale", "cattedrale", "diagonale", "spirale",
     "biro", "metro", "dinamo", "gru", "virtù", "gioventù", "tribù", "servitù", "schiavitù",
];

pub fn italiano(p: &str) -> Option<bool> {
    if p.chars().count() < 3 || NO_IT.contains(&p) {
        return None;
    }
    if en_a(p) || acaba(p, &["campione", "camione", "copione", "scorpione", "milione", "ismi"]) {
        return Some(false);
    }
    Some(acaba(p, &["a", "zione", "sione", "gione", "nione", "stione", "ssione", "tudine", "tà", "aggine", "trice", "ie"]) && !matches!(p, "pie" | "caffè") || FEM_IT.contains(&p))
}

// ---------------------------------------------------------------------------
// Francés
// ---------------------------------------------------------------------------

const NO_FR: &[&str] = &[
    "des", "que", "par", "pour", "avec", "sans", "sont", "est", "était", "fut", "comme", "plus", "moins", "entre", "jusque", "depuis", "sur",
    "sous", "les", "une", "uns", "aux", "dans", "ont", "mais", "quand", "où", "point", "virgule", "selon", "contre", "devant", "derrière",
    "pendant", "vers", "chez", "encore", "parce", "donc", "sinon", "aussi", "très", "ici", "là", "maintenant", "aujourd'hui", "hier", "demain",
    "toujours", "jamais", "cet", "cette", "ces", "cela", "elle", "elles", "ils", "être", "sera", "soit", "peut", "peuvent", "doit", "fait",
    "avait", "chaque", "tout", "toute", "qui", "quel", "quelle", "mille", "million", "millions", "demi", "demie", "barre", "tiret", "pas",
    "ni", "car", "puis", "alors", "ou", "et", "de", "du", "en", "au", "à", "a", "y", "ne", "se", "sa", "son", "ses", "leur", "leurs", "il",
];

const FEM_FR: &[&str] = &[
    "page", "image", "plage", "cage", "nage", "rage", "fois", "main", "nuit", "clé", "clef", "voix", "croix", "noix", "paix", "loi", "foi", "fin",
    "fleur", "mer", "cour", "part", "plupart", "mort", "dent", "forêt", "soif", "faim", "vis", "souris", "photo", "moto", "radio", "vidéo",
    "auto", "météo", "appli", "app", "application", "touche", "ligne", "barre", "lettre", "fenêtre", "règle", "liste", "étape", "piste", "note",
    "minute", "seconde", "heure", "adresse", "commande", "demande", "zone", "carte", "boîte", "table", "case", "base", "phase", "phrase",
    "classe", "masse", "tasse", "bouche", "branche", "tranche", "couche", "tâche", "tache", "recherche", "marche", "démarche", "approche", "poche",
    "cloche", "langue", "banque", "marque", "remarque", "plaque", "attaque", "époque", "bibliothèque", "requête", "enquête", "fête", "tête",
    "bête", "tempête", "conquête", "route", "goutte", "faute", "côte", "porte", "sorte", "perte", "alerte", "offre", "montre", "rencontre",
    "ombre", "chambre", "couleur", "valeur", "erreur", "longueur", "largeur", "hauteur", "chaleur", "douleur", "saveur", "odeur", "peur",
    "lueur", "rumeur", "humeur", "faveur", "épaisseur", "grandeur", "profondeur", "vigueur", "rigueur", "terreur", "horreur", "fureur", "sueur",
    "sœur", "personne", "colonne", "couronne", "ville", "île", "aile", "toile", "étoile", "voile", "salle", "balle", "malle", "école", "parole",
    "boule", "poule", "foule", "formule", "cellule", "molécule", "virgule", "cible", "chaîne", "scène", "peine", "veine", "reine", "graine",
    "laine", "semaine", "douzaine", "dizaine", "vingtaine", "trentaine", "centaine", "femme", "flamme", "gamme", "somme", "pomme", "forme",
    "plateforme", "norme", "alarme", "arme", "larme", "ferme", "firme", "langue", "digue", "ligue", "vague", "blague", "bague", "chose", "dose",
    "rose", "pause", "cause", "clause", "crise", "prise", "surprise", "entreprise", "valise", "chemise", "église", "réponse", "course", "bourse",
    "source", "ressource", "force", "place", "face", "surface", "trace", "glace", "race", "préface", "interface", "menace", "pièce", "nièce",
    "espèce", "police", "justice", "notice", "annonce", "balance", "chance", "avance", "danse", "défense", "dépense", "licence", "science",
    "corde", "méthode", "période", "aide", "bande", "viande", "légende", "onde", "seconde", "bibliographie",
    "roue", "joue", "boue", "rue", "vue", "revue", "statue", "avenue", "tenue", "eau", "peau", "oreille", "bouteille", "feuille", "famille",
    "fille", "taille", "bataille", "paille", "maille", "médaille", "grille", "cheville", "vanille", "encre", "ancre", "fièvre", "lèvre", "chèvre",
    "poudre", "foudre", "mère", "prière", "matière", "manière", "lumière", "rivière", "frontière", "barrière", "bière", "pierre", "guerre", "terre",
    "serre", "colère", "misère", "étagère", "sphère", "atmosphère", "tour", "url", "tv", "playlist", "newsletter", "story",
    "date", "pâte", "patte", "chatte", "datte", "veste", "sieste", "queue", "banlieue", "nappe", "enveloppe", "coupe", "soupe",
    "jupe", "loupe", "équipe", "pipe", "pompe", "lampe", "crampe", "rampe", "file", "pile", "huile", "tuile", "argile", "vaisselle", "eau",
    "leçon", "façon", "boisson", "chanson", "maison", "saison", "raison", "prison", "trahison", "cloison", "livraison", "comparaison", "liaison",
    "combinaison", "conjugaison", "moisson", "rançon", "tradition", "vertu", "tribu", "glu", "souris", "brebis", "jument", "saynète",
    "planète", "comète", "baguette", "cachette", "chaussette", "dette", "recette", "cuisine", "machine", "piscine", "vitrine", "colline",
    "racine", "ruine", "marine", "farine", "médecine", "origine", "narine", "épine", "copine", "cousine", "routine", "usine", "mine", "ruse",
    "excuse", "buse", "muse", "douche", "mouche", "souche", "fourche", "hanche", "manche", "planche", "vache", "hache", "tâche", "moustache",
    "pêche", "flèche", "crèche", "brèche", "mèche", "sèche", "caisse", "saisse", "graisse", "laisse", "baisse", "hausse", "housse", "mousse",
    "secousse", "trousse", "messe", "presse", "tresse", "promesse", "faiblesse", "jeunesse", "vieillesse", "richesse", "vitesse", "caresse",
    "déesse", "princesse", "sagesse", "politesse", "tristesse", "coulisse", "cuisse", "saucisse", "nourrice", "cicatrice",
    "matrice", "actrice", "directrice", "vapeur", "boucle", "caméra", "console", "droite", "gauche", "frappe", "sauvegarde",
    "synthèse", "suite", "plate-forme", "thèse", "hypothèse", "analyse", "ellipse", "éclipse", "entorse", "réponse", "facture", "garde", "alarme",
];

const MASC_FR: &[&str] = &[
    "million", "camion", "avion", "lion", "espion", "pion", "champion", "scorpion", "bastion", "côté", "été", "comté", "traité", "comité",
    "député", "pâté", "karaté", "invité", "arrêté", "musée", "lycée", "trophée", "apogée", "génie", "incendie", "parapluie", "murmure",
    "mercure", "silence", "prélude", "interlude", "squelette", "espace", "palace", "graphique", "générique", "lexique", "portique", "moustique",
    "disque", "périphérique", "historique", "répertoire", "territoire", "laboratoire", "accessoire", "interrogatoire", "cimetière", "caractère",
    "père", "frère", "portefeuille", "modèle", "verre", "tonnerre", "beurre", "chiffre", "coffre", "groupe", "type", "principe", "participe",
    "programme", "gramme", "kilogramme", "diagramme", "problème", "système", "thème", "poème", "rythme", "volume", "costume",
    "légume", "parfum", "homme", "royaume", "atome", "arôme", "dôme", "symptôme", "fantôme", "diplôme", "code", "épisode", "monde",
    "guide", "vide", "stade", "grade", "malade", "remède", "suicide", "dividende", "domaine", "capitaine", "moine", "téléphone", "microphone",
    "cyclone", "trône", "cône", "clone", "mode", "braille", "bogue", "ligure", "patrimoine", "magazine", "platine", "signe", "cygne", "règne", "peigne", "champagne", "satellite",
    "site", "mérite", "rite", "ermite", "termite", "granite", "gîte", "compte", "conte", "texte", "contexte", "prétexte", "doute", "geste",
    "reste", "poste", "test", "acte", "pacte", "contraste", "enthousiasme", "microbe", "globe", "cube", "tube", "verbe", "adverbe", "proverbe",
    "manque", "masque", "casque", "risque", "cirque", "catalogue", "dialogue", "collègue", "fleuve", "rêve", "élève", "glaive", "refuge",
    "siège", "piège", "collège", "privilège", "cortège", "manège", "mélange", "échange", "ange", "archange", "linge", "singe", "orage",
    "caractère", "stère", "mystère", "ministère", "critère", "cratère", "hélicoptère", "repère", "ulcère", "bulletin", "matin", "jardin",
    "magasin", "chemin", "vin", "pain", "bain", "train", "grain", "gain", "terrain", "copain", "écrivain", "humain", "pays", "bois", "mois",
    "poids", "choix", "prix", "dos", "corps", "temps", "bras", "repas", "tas", "cas", "pas", "lieu", "milieu", "feu", "jeu", "vœu", "neveu",
    "beurre", "leurre", "stage", "étage", "message", "village", "visage", "voyage", "passage", "ménage", "nuage", "mariage", "garage", "langage",
    "chauffage", "parapluie", "foie", "sosie", "messie", "amphibie", "coude", "rire", "sourire", "navire", "empire", "cimetière", "cinéma",
    "opéra", "agenda", "panda", "cobra", "visa", "schéma", "panorama", "karma", "coma", "drama", "delta", "bazar",
];

pub fn frances(p: &str) -> Option<bool> {
    if p.chars().count() < 3 || NO_FR.contains(&p) {
        return None;
    }
    let sin_s = p.strip_suffix('s').unwrap_or(p);
    if MASC_FR.contains(&p) || MASC_FR.contains(&sin_s) {
        return Some(false);
    }
    if FEM_FR.contains(&p) || FEM_FR.contains(&sin_s) {
        return Some(true);
    }
    // «-eur» de persona o aparato («utilisateur») es masculino.
    Some(acaba(
        sin_s,
        &[
            "ion", "té", "tié", "ée", "ie", "ue", "ure", "ance", "ence", "ade", "ude", "ette", "elle", "enne", "onne", "esse", "ise", "ose", "ause", "ace",
            "ique", "ine", "aine", "oire", "ière", "ille", "euille", "asse", "ousse", "trice", "euse", "ère", "ête", "ive", "ouche", "anche", "otte",
            "ante", "ente", "onde", "ande", "inte", "ointe", "erte", "elle", "ale",
        ],
    ) && !acaba(sin_s, &["isme", "aire", "logue", "graphe", "logue"]))
}

// ---------------------------------------------------------------------------
// Alemán (solo cambia «ein» y «eine»)
// ---------------------------------------------------------------------------

/// Femeninos sin terminación que los delate. También valen como última parte
/// de un compuesto: «Systemnachricht», «Uhrzeit».
const FEM_DE: &[&str] = &[
    "nachricht", "zahl", "anzahl", "wahl", "stadt", "hand", "wand", "maus", "form", "art", "zeit", "person", "frau", "mail", "app", "sms",
    "antwort", "arbeit", "ansicht", "sicht", "nummer", "regel", "nacht", "macht", "kraft", "luft", "lust", "brust", "kunst", "wurst", "angst",
    "faust", "frist", "schrift", "pflicht", "schicht", "bank", "burg", "fahrt", "flut", "frucht", "gefahr", "haut", "kuh", "last", "mauer",
    "dauer", "feier", "trauer", "milch", "mutter", "tochter", "schwester", "butter", "kamera", "wut", "not", "naht", "nuss", "spur", "tür",
    "uhr", "qual", "welt", "post", "tat", "stirn", "schuld", "geduld", "axt", "bucht", "sucht", "schlacht", "tracht", "couch", "box", "firma",
    "pizza", "oma", "mama", "villa", "feder", "kammer", "klammer", "nadel", "tafel", "insel", "gabel", "kugel", "wurzel", "schüssel", "muschel",
    "zwiebel", "kartoffel", "vokabel", "formel", "url", "cd", "dvd", "led", "website", "datei", "pdf-datei", "ziffer", "rückkehr",
    "abfahrt", "ankunft", "auskunft", "zukunft", "herkunft", "unterkunft", "vernunft", "schnur", "figur", "fabrik", "gegenwart", "haft",
    "jugend", "tugend", "gegend", "wahl", "geburt", "gewalt", "gestalt", "vielfalt", "sorgfalt", "party", "story", "hotline", "software",
    "hardware", "cloud", "community", "playlist", "bar", "polizei", "partei", "pause", "ip", "id", "schraube", "gans", "hochzeit", "matrix", "notiz", "miliz", "justiz", "distanz",
];

const MASC_DE: &[&str] = &[
    // En «-e».
    "name", "buchstabe", "kunde", "junge", "kollege", "gedanke", "glaube", "wille", "friede", "funke", "same", "hase", "löwe", "affe", "neffe",
    "erbe", "zeuge", "experte", "franzose", "russe", "türke", "käse", "biologe", "psychologe", "bote", "pate", "sklave", "riese", "zwerge", "ochse",
    "ende", "auge", "gebäude", "interesse", "image", "finale", "regime", "erbe", "café", "deutsche", "beamte", "angestellte", "smartphone",
    "interface", "update", "file", "template", "release", "feature", "archive", "game", "genie", "knie", "wochenende", "getränke",
    // En «-ei», «-ik», «-ur», «-anz».
    "ei", "brei", "blei", "mai", "hai", "geschrei", "streik", "abitur", "flur", "tanz", "kranz", "glanz", "schwanz", "mosaik", "purpur",
    // Acaban como un femenino de la lista.
    "band", "strand", "brand", "rand", "stand", "verstand", "abstand", "zustand", "gegenstand", "widerstand", "aufstand", "land", "pfand", "sand",
    "bart", "start", "schach", "tag", "standard", "formular", "leder", "bruder", "hammer", "sommer", "kummer", "schalter", "zettel", "ast",
    "gast", "palast", "ballast", "knast", "mast", "kontrast", "email", "detail", "computer", "adapter", "rat", "staat", "salat", "apparat", "format",
    "zertifikat", "resultat", "mandat", "attentat", "zitat", "quadrat", "vertrag", "monat", "kompost", "rost", "frost", "trost", "ost",
];

pub fn aleman(p: &str) -> Option<bool> {
    let mayus = p.chars().next().is_some_and(|c| c.is_uppercase());
    let min = p.to_lowercase();
    if !mayus {
        // «1 neue Nachricht», «1 neuer Tag»: manda la terminación del adjetivo.
        const NO: &[&str] = &[
            "ohne", "heute", "bitte", "beide", "alle", "habe", "hatte", "würde", "könnte", "sollte", "wurde", "konnte", "möchte", "siehe",
            "gerade", "danke", "eine", "keine", "seine", "ihre", "meine", "diese", "jede", "eure", "viele", "einige", "mehrere", "welche",
            "solche", "lange", "aber", "oder", "über", "unter", "hinter", "wieder", "immer", "leider", "sicher", "weiter", "später", "bevor",
            "mithilfe", "alles", "etwas", "dieses", "jedes", "dieser", "jeder", "unser", "euer", "seiner", "ihrer", "einer", "eines", "beste",
            "stunde", "wäre", "werde", "wollte", "müsste", "dürfte", "ende",
        ];
        if min.chars().count() < 4 || NO.contains(&min.as_str()) {
            return None;
        }
        return if min.ends_with('e') { Some(true) } else { acaba(&min, &["er", "es"]).then_some(false) };
    }
    let ultima = min.rsplit('-').next().unwrap_or(&min).to_string();
    let cola = |lista: &[&str]| lista.iter().any(|x| ultima == *x || x.len() >= 4 && ultima.len() >= x.len() + 3 && ultima.ends_with(x));
    if cola(MASC_DE) {
        return Some(false);
    }
    if cola(FEM_DE) {
        return Some(true);
    }
    // «Gebäude», «Gemüse», «Gebirge»: neutros con «Ge-».
    if ultima.starts_with("ge") && ultima.ends_with('e') && !acaba(&ultima, &["geschichte", "gemeinde", "geige", "geste", "gesten"]) {
        return Some(false);
    }
    Some(acaba(
        &ultima,
        &[
            "ung", "heit", "keit", "schaft", "ei", "ion", "tät", "ik", "ur", "enz", "anz", "ie", "erin", "ärin", "istin", "entin", "antin", "orin", "ündin", "ögin", "e",
            "itis", "sis",
        ],
    ))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn comprobar(f: fn(&str) -> Option<bool>, fem: &[&str], masc: &[&str], ninguno: &[&str]) {
        for (lista, espera) in [(fem, Some(true)), (masc, Some(false)), (ninguno, None)] {
            let mal: Vec<&&str> = lista.iter().filter(|p| f(p) != espera).collect();
            assert!(mal.is_empty(), "{espera:?}: {mal:?}");
        }
    }

    #[test]
    fn todos_los_idiomas() {
        comprobar(
            espanol,
            &["casa", "carpetas", "imágenes", "imagen", "canciones", "luces", "leyes", "calles", "noches", "clases", "frases", "series", "crisis", "manos", "fotos", "redes", "flores", "ciudades", "razones", "señales", "órdenes", "aulas"],
            &["día", "días", "archivos", "camiones", "aviones", "problemas", "análisis", "meses", "pies", "turistas", "correos", "botones", "lápices", "peces", "mensajes"],
            &["de", "por", "que", "son", "entre", "millones"],
        );
        comprobar(
            portugues,
            &["pasta", "pastas", "mãos", "fotos", "luzes", "leis", "noites", "flores", "versões", "chaves", "imagens", "páginas", "opções", "nuvens", "árvores", "questões", "regiões"],
            &["dia", "dias", "arquivos", "botões", "cartões", "corações", "aviões", "homens", "problemas", "índices", "sites", "meses", "limites"],
            &["de", "por", "que", "são"],
        );
        comprobar(gallego, &["carpetas", "imaxes", "mans", "noites", "opcións", "cidades", "irmás", "chaves"], &["días", "ficheiros", "camións", "problemas", "traxes"], &["de", "por", "que"]);
        comprobar(
            catalan,
            &["pàgines", "carpetes", "persones", "imatges", "opcions", "ciutats", "mans", "nits", "claus", "cançons", "raons", "dones", "taules"],
            &["llibres", "dies", "missatges", "homes", "problemes", "resultats", "fitxers", "metres", "camions", "noms", "exemples"],
            &["de", "per", "que", "són"],
        );
        comprobar(italiano, &["pagina", "chiave", "opzione", "città", "immagine", "mano", "serie"], &["file", "giorno", "problema", "nome", "mese", "camione", "turista"], &["per", "che", "con"]);
        comprobar(
            frances,
            &["page", "pages", "image", "ligne", "application", "personne", "photo", "année", "nuit", "clé", "couleur", "minute", "heure", "fenêtre", "fois"],
            &["jour", "fichier", "message", "camion", "musée", "ordinateur", "élément", "graphique", "ans", "mois", "euro"],
            &["de", "par", "que", "sont"],
        );
        comprobar(
            aleman,
            &["Datei", "Nachricht", "Systemnachricht", "Seite", "Einstellung", "Minute", "Uhr", "Version", "neue", "Möglichkeit", "E-Mail", "Person"],
            &["Tag", "Klick", "Name", "Ordner", "Gebäude", "Ende", "Wochenende", "Element", "Fenster", "neuer", "Monat", "Buchstabe", "Dokument"],
            &["oder", "bis", "und", "aber"],
        );
    }
}
