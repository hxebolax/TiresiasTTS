//! Finés (fi-FI).
//!
//! El finés se escribe casi como suena, y lo que se aparta de la letra lo
//! aprende el módulo `lectura` de una lista de palabras leídas: la «n» ante
//! «k», la consonante que se dobla tras muchas palabras acabadas en «e»
//! («herne» + «keitto» suena «hernekkeitto»), los extranjerismos y el acento
//! secundario. Aquí están los números, que se declinan: «5:n» es «viiden» y
//! «3 päivän», «kolmen päivän». También las fechas, las horas y las letras.
//!
//! Los números se escriben con «·» entre sus partes («kaksi·sataa·neljä»):
//! cada parte se lee como una palabra, y solo la primera lleva el acento
//! principal.

use super::{Idioma, Palabras, TablaEmojis};
use crate::acustica::Rasgos;
use crate::fonemas::Seg;
use crate::lectura::{self, Lectura};
use crate::plantillas::Juego;
use crate::tonos::{Clases, Tonos};

/// Plantillas acústicas (véase `plantillas`).
static PLANTILLAS: Juego = Juego::nuevo(include_bytes!("../../datos/plantillas_fi_FI.bin"));
/// Melodía aprendida y clases de palabras (véase `tonos`).
static TONOS: Tonos = Tonos::nuevo(include_bytes!("../../datos/tonos_fi_FI.bin"));
static CLASES: Clases = Clases::nuevas(include_str!("../../datos/acentos_fi_FI.txt"), None);

pub struct Fines;

pub static FI_FI: Fines = Fines;

static PALABRAS: Palabras = Palabras {
    menos: "miinus",
    decimal_dicho: "pilkku",
    decimal: ',',
    miles: '.',
    punto: "piste",
    barra: "kauttaviiva",
    dos_puntos: "kaksoispiste",
    guion: "viiva",
    por_ciento: "prosenttia",
    mayuscula: "iso",
    espacio: "väli",
    tabulador: "sarkain",
    nueva_linea: "rivinvaihto",
    simbolo: "symboli",
    veces: "kertaa",
    muestra: "Hei, olen Tiresias, ruudunlukijoille suunniteltu ääni. Kuuletko minut hyvin?",
};

// ---------------------------------------------------------------------------
// Casos
// ---------------------------------------------------------------------------

/// Casos del finés que puede tomar un número.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Caso {
    Nominativo,
    Genitivo,
    Partitivo,
    Inesivo,
    Elativo,
    Ilativo,
    Adesivo,
    Ablativo,
    Alativo,
    Esivo,
    Traslativo,
}

use Caso::*;

/// Un nombre o número con sus dos raíces: la débil («viide-n») y la fuerte
/// («viite-en»). `delante` dice si sus terminaciones llevan «ä».
struct Nombre {
    nominativo: &'static str,
    partitivo: &'static str,
    debil: &'static str,
    fuerte: &'static str,
    delante: bool,
}

const fn nombre(nominativo: &'static str, partitivo: &'static str, debil: &'static str, fuerte: &'static str, delante: bool) -> Nombre {
    Nombre { nominativo, partitivo, debil, fuerte, delante }
}

impl Nombre {
    fn en(&self, caso: Caso) -> String {
        let t = match caso {
            Nominativo => return self.nominativo.to_string(),
            Partitivo => return self.partitivo.to_string(),
            // «viiteen», «sataan»: la vocal final se alarga.
            Ilativo => {
                let v = self.fuerte.chars().last().unwrap_or('e');
                return format!("{}{v}n", self.fuerte);
            }
            Esivo => return format!("{}{}", self.fuerte, if self.delante { "nä" } else { "na" }),
            Genitivo => "n",
            Inesivo => "ssa",
            Elativo => "sta",
            Adesivo => "lla",
            Ablativo => "lta",
            Alativo => "lle",
            Traslativo => "ksi",
        };
        let t = if self.delante { t.replace('a', "ä") } else { t.to_string() };
        format!("{}{t}", self.debil)
    }

    /// Tras un número: «viisi euroa», «viidessä eurossa».
    fn contado(&self, caso: Caso) -> String {
        self.en(if caso == Nominativo { Partitivo } else { caso })
    }
}

const NUMEROS: [Nombre; 10] = [
    nombre("nolla", "nollaa", "nolla", "nolla", false),
    nombre("yksi", "yhtä", "yhde", "yhte", true),
    nombre("kaksi", "kahta", "kahde", "kahte", false),
    nombre("kolme", "kolmea", "kolme", "kolme", false),
    nombre("neljä", "neljää", "neljä", "neljä", true),
    nombre("viisi", "viittä", "viide", "viite", true),
    nombre("kuusi", "kuutta", "kuude", "kuute", false),
    nombre("seitsemän", "seitsemää", "seitsemä", "seitsemä", true),
    nombre("kahdeksan", "kahdeksaa", "kahdeksa", "kahdeksa", false),
    nombre("yhdeksän", "yhdeksää", "yhdeksä", "yhdeksä", true),
];
const DIEZ: Nombre = nombre("kymmenen", "kymmentä", "kymmene", "kymmene", true);
const CIEN: Nombre = nombre("sata", "sataa", "sada", "sata", false);
const MIL: Nombre = nombre("tuhat", "tuhatta", "tuhanne", "tuhante", false);
const GRANDES: [(u64, Nombre); 5] = [
    (1_000_000_000_000_000_000, nombre("triljoona", "triljoonaa", "triljoona", "triljoona", false)),
    (1_000_000_000_000_000, nombre("biljardi", "biljardia", "biljardi", "biljardi", false)),
    (1_000_000_000_000, nombre("biljoona", "biljoonaa", "biljoona", "biljoona", false)),
    (1_000_000_000, nombre("miljardi", "miljardia", "miljardi", "miljardi", false)),
    (1_000_000, nombre("miljoona", "miljoonaa", "miljoona", "miljoona", false)),
];
const PORCIENTO: Nombre = nombre("prosentti", "prosenttia", "prosenti", "prosentti", false);
const EURO: Nombre = nombre("euro", "euroa", "euro", "euro", false);

/// Cardinal menor que mil, declinado.
fn hasta_999(n: u64, caso: Caso, partes: &mut Vec<String>) {
    let (c, d, u) = (n / 100, n / 10 % 10, n % 10);
    if c > 0 {
        if c > 1 {
            partes.push(NUMEROS[c as usize].en(caso));
        }
        partes.push(if c > 1 { CIEN.contado(caso) } else { CIEN.en(caso) });
    }
    match (d, u) {
        (0, 0) => {}
        (0, _) => partes.push(NUMEROS[u as usize].en(caso)),
        (1, 0) => partes.push(DIEZ.en(caso)),
        (1, _) => {
            partes.push(NUMEROS[u as usize].en(caso));
            partes.push("toista".to_string());
        }
        _ => {
            partes.push(NUMEROS[d as usize].en(caso));
            partes.push(DIEZ.contado(caso));
            if u > 0 {
                partes.push(NUMEROS[u as usize].en(caso));
            }
        }
    }
}

/// Número cardinal en el caso pedido: «kaksi·tuhatta kaksi·kymmentä·kuusi».
pub fn cardinal(n: u64, caso: Caso) -> String {
    if n == 0 {
        return NUMEROS[0].en(caso);
    }
    let mut palabras = Vec::new();
    let mut resto = n;
    for (valor, grande) in &GRANDES {
        let k = resto / valor;
        resto %= valor;
        if k == 1 {
            palabras.push(grande.en(caso));
        } else if k > 1 {
            palabras.push(cardinal(k, caso));
            palabras.push(grande.contado(caso));
        }
    }
    let (miles, resto) = (resto / 1000, resto % 1000);
    if miles > 0 {
        let mut p = Vec::new();
        if miles > 1 {
            hasta_999(miles, caso, &mut p);
        }
        p.push(if miles > 1 { MIL.contado(caso) } else { MIL.en(caso) });
        palabras.push(p.join("·"));
    }
    if resto > 0 {
        let mut p = Vec::new();
        hasta_999(resto, caso, &mut p);
        palabras.push(p.join("·"));
    }
    palabras.join(" ")
}

/// Ordinal de una raíz («viide-s», «viide-nnen», «viide-nteen»).
fn en_orden(raiz: &str, caso: Caso, delante: bool) -> String {
    // «Ensimmäinen» y «toinen» van como los adjetivos en «-nen».
    if let Some(r) = raiz.strip_suffix("nen") {
        return match caso {
            Nominativo => raiz.to_string(),
            Partitivo => format!("{r}s{}", if delante { "tä" } else { "ta" }),
            Ilativo => format!("{r}seen"),
            Esivo => format!("{r}se{}", if delante { "nä" } else { "na" }),
            _ => {
                let n = Nombre { nominativo: "", partitivo: "", debil: "", fuerte: "", delante };
                format!("{r}se{}", n.en(caso))
            }
        };
    }
    let t = match caso {
        Nominativo => "s",
        Genitivo => "nnen",
        Partitivo => "tta",
        Inesivo => "nnessa",
        Elativo => "nnesta",
        Ilativo => "nteen",
        Adesivo => "nnella",
        Ablativo => "nnelta",
        Alativo => "nnelle",
        Esivo => "ntena",
        Traslativo => "nneksi",
    };
    format!("{raiz}{}", if delante { t.replace('a', "ä") } else { t.to_string() })
}

/// Partes de un ordinal menor que mil.
fn orden_999(n: u64, caso: Caso, partes: &mut Vec<String>) {
    // «Kolmas» cambia la vocal de «kolme».
    let cifra = |k: u64| (if k == 3 { "kolma" } else { NUMEROS[k as usize].debil }, NUMEROS[k as usize].delante);
    let (c, d, u) = (n / 100, n / 10 % 10, n % 10);
    if c > 0 {
        if c > 1 {
            let (r, a) = cifra(c);
            partes.push(en_orden(r, caso, a));
        }
        partes.push(en_orden("sada", caso, false));
    }
    if d == 1 && u > 0 {
        let (r, a) = cifra(u);
        partes.push(en_orden(r, caso, a));
        partes.push("toista".to_string());
        return;
    }
    if d > 0 {
        if d > 1 {
            let (r, a) = cifra(d);
            partes.push(en_orden(r, caso, a));
        }
        partes.push(en_orden("kymmene", caso, true));
    }
    match u {
        0 => {}
        1 => partes.push(en_orden("ensimmäinen", caso, true)),
        2 => partes.push(en_orden("toinen", caso, false)),
        _ => {
            let (r, a) = cifra(u);
            partes.push(en_orden(r, caso, a));
        }
    }
}

/// Número ordinal en el caso pedido: «kahdes·kymmenes·ensimmäinen».
pub fn ordinal(n: u64, caso: Caso) -> Option<String> {
    if n == 0 || n > 1_000_000 {
        return None;
    }
    if n == 1_000_000 {
        return Some(en_orden("miljoona", caso, false));
    }
    let (miles, resto) = (n / 1000, n % 1000);
    let mut palabras = Vec::new();
    if miles > 0 {
        let mut p = Vec::new();
        if miles > 1 {
            orden_999(miles, caso, &mut p);
        }
        p.push(en_orden("tuhanne", caso, false));
        palabras.push(p.join("·"));
    }
    if resto > 0 {
        let mut p = Vec::new();
        orden_999(resto, caso, &mut p);
        palabras.push(p.join("·"));
    }
    Some(palabras.join(" "))
}

/// Caso que marca una terminación pegada con dos puntos («5:n», «EU:ssa») y si
/// es la de un ordinal («5:nnen»).
pub fn terminacion(s: &str) -> Option<(Caso, bool)> {
    Some(match s {
        "n" => (Genitivo, false),
        "a" | "ä" | "ta" | "tä" | "aa" | "ää" | "ea" | "eä" | "tta" | "ttä" => (Partitivo, false),
        "ssa" | "ssä" => (Inesivo, false),
        "sta" | "stä" => (Elativo, false),
        "en" | "een" | "aan" | "ään" | "iin" | "oon" | "uun" | "hin" | "han" | "hun" | "hon" | "hen" | "hän" | "hyn" | "teen" | "seen" => (Ilativo, false),
        "lla" | "llä" => (Adesivo, false),
        "lta" | "ltä" => (Ablativo, false),
        "lle" => (Alativo, false),
        "na" | "nä" => (Esivo, false),
        "ksi" => (Traslativo, false),
        "s" | "nen" => (Nominativo, true),
        "nnen" | "sen" => (Genitivo, true),
        "nnessa" | "nnessä" | "sessa" | "sessä" => (Inesivo, true),
        "nnesta" | "nnestä" | "sesta" | "sestä" => (Elativo, true),
        "nteen" => (Ilativo, true),
        "nnella" | "nnellä" | "sella" | "sellä" => (Adesivo, true),
        "nnelta" | "nneltä" => (Ablativo, true),
        "nnelle" | "selle" => (Alativo, true),
        "ntena" | "ntenä" | "senä" | "sena" => (Esivo, true),
        "nneksi" | "seksi" => (Traslativo, true),
        _ => return None,
    })
}

/// Palabras que acaban como un caso y no lo son.
const SIN_CASO: &[&str] = &[
    "on", "kun", "kuin", "niin", "sitten", "vain", "noin", "jälkeen", "ennen", "mukaan", "asti", "saakka", "joten", "ilman", "kuitenkin", "myös", "yksin",
    "kassa", "massa", "ilta", "valta", "silta", "kaksi", "yksi", "hyvin", "vielä", "min", "en", "hän", "minun", "sinun", "hänen", "avain", "jäsen", "olen",
    "olin", "ollaan", "jolloin", "aikaan", "eteenpäin", "taaksepäin", "alaspäin", "ylöspäin", "lisäksi", "vuoksi", "takia", "vasta", "alta",
    "kyllä", "tällä", "sillä", "siellä", "täällä", "jossa", "josta", "jolla", "jolta", "jolle", "jonka", "johon", "missä", "mistä", "millä",
];

/// Genitivos que acaban como un ilativo («maan», «kuun»).
const GENITIVOS: &[&str] = &["maan", "pään", "jään", "kuun", "puun", "suun", "maailmaan"];

/// Partitivos que acaban como un elativo («kerrosta») y que no reconoce `partitivo_en_sta`.
const PARTITIVOS: &[&str] = &[
    "kerrosta", "tulosta", "lopputulosta", "hakutulosta", "muutosta", "annosta", "luonnosta", "ostosta", "piirrosta", "teosta", "laitosta", "päätöstä",
    "näytöstä", "mainosta", "kierrosta", "rikosta", "kudosta", "kaaosta", "hevosta", "ihmistä", "miestä", "lakimiestä", "herrasmiestä", "lasta",
    "asiakasta", "asukasta", "ehdokasta", "potilasta", "oppilasta", "sotilasta", "vierasta", "varasta", "lounasta", "hammasta", "lammasta", "varvasta",
    "porsasta", "rengasta", "kangasta", "kuningasta", "saapasta", "opasta", "patsasta", "allasta", "tehdasta", "lipasta", "rakasta", "raskasta",
    "laadukasta", "tehokasta", "voimakasta", "arvokasta", "puhdasta", "sairasta", "rikasta", "kallista", "kaunista", "valmista", "ruumista", "jänistä",
    "kirvestä", "kärpästä", "sinistä", "läntistä", "erillistä", "entistä", "teknistä", "fyysistä", "aktiivista", "positiivista", "negatiivista",
    "kysymystä", "näkemystä", "kokemusta",
];

/// Una palabra en «-sta» que tras un número es un partitivo («viisi ilmoitusta»,
/// «kolme naista») y no un elativo («viidestä talosta»). Con los plurales da lo
/// mismo: en «kolme niistä» o «kolme tiedostoista» el número tampoco se declina.
fn partitivo_en_sta(w: &str) -> bool {
    let c: Vec<char> = w.chars().collect();
    let n = c.len();
    let previa = if n >= 5 { c[n - 5] } else { ' ' };
    match (c[n - 4], n) {
        // Nombres en «-us»: «ilmoitusta», «sopimusta», «kokousta». «Luvusta» y «kuusta», no.
        ('u' | 'y', 6..) => {
            matches!(previa, 't' | 'a' | 'ä' | 'd' | 'i' | 'r' | 'e' | 'm' | 'n' | 'h' | 'o' | 'ö')
                && !matches!(w, "perusta" | "surusta" | "kruunusta" | "kannusta" | "tunnusta" | "aamusta" | "tausta" | "kauhusta" | "narusta")
        }
        // Palabras en «-nen»: «naista», «suomalaista», «tavallista», «tekemistä».
        ('i', 5..) => {
            matches!(previa, 'a' | 'ä' | 'e' | 'o' | 'ö' | 'u' | 'y')
                || w.ends_with("uksista")
                || w.ends_with("yksistä")
                || ((w.ends_with("llista") || w.ends_with("llistä")) && n >= 9 && !matches!(w, "hotellista" | "motellista" | "autotallista"))
        }
        _ => false,
    }
}

/// Tiempos y veces en esivo: «3. päivänä».
const ESIVOS: &[&str] = &[
    "päivänä", "vuotena", "vuonna", "kertana", "kuukautena", "viikkona", "tuntina", "yönä", "iltana", "aamuna", "sijana", "jäsenenä", "osana", "hetkenä",
    "jouluna", "kesänä", "talvena", "keväänä", "syksynä", "luokkana", "vuosina", "päivinä", "viikonloppuna",
];

/// Caso de la palabra que sigue a un número, por su terminación.
pub fn caso_de(w: &str) -> Caso {
    let t = |s: &str| w.ends_with(s);
    if SIN_CASO.contains(&w) || w.chars().count() < 4 && !matches!(w, "yön" | "työn") {
        return Nominativo;
    }
    if ESIVOS.contains(&w) {
        return Esivo;
    }
    if t("ssa") || t("ssä") {
        return Inesivo;
    }
    if t("sta") || t("stä") {
        return if PARTITIVOS.contains(&w) || partitivo_en_sta(w) { Partitivo } else { Elativo };
    }
    if t("lla") || t("llä") {
        return Adesivo;
    }
    if t("lta") || t("ltä") {
        return Ablativo;
    }
    if t("lle") {
        return Alativo;
    }
    if t("ksi") {
        return Traslativo;
    }
    if t("aa") || t("ää") {
        return if t("maa") || t("pää") { Nominativo } else { Partitivo };
    }
    if matches!(w, "vuotta" | "kuukautta" | "jäsentä" | "kieltä" | "kertaa") {
        return Partitivo;
    }
    // «-nen» es nominativo; «-taan», «-tiin», formas del verbo.
    if !t("n") || t("nen") || t("taan") || t("tään") || t("ttiin") || t("stiin") || t("daan") || t("dään") {
        return Nominativo;
    }
    if GENITIVOS.contains(&w) || w.ends_with("kuun") {
        return Genitivo;
    }
    if ["aan", "ään", "iin", "oon", "uun", "yyn", "öön", "kseen", "seen"].iter().any(|s| t(s)) || matches!(w, "vuoteen" | "kieleen" | "puoleen" | "maahan") {
        return Ilativo;
    }
    Genitivo
}

/// Tras estas palabras el número es un rótulo, no cuenta lo que sigue.
const ROTULOS: &[&str] = &[
    "vuonna", "vuosi", "vuoden", "vuoteen", "vuodesta", "versio", "version", "versiossa", "versiosta", "versioon", "luku", "luvussa", "luvun", "sivu", "sivun",
    "sivulla", "sivulle", "sivulta", "kanava", "kanavalla", "numero", "numeron", "nro", "kohta", "kohdassa", "kohdan", "taso", "tason", "tasolla", "rivi", "rivin",
    "rivillä", "riville", "sarake", "sarakkeen", "sarakkeessa", "osa", "osassa", "kappale", "luokka", "huone", "windows", "office", "android", "klo", "kello",
];

fn siguiente(c: &[char], mut i: usize) -> String {
    while i < c.len() && matches!(c[i], ' ' | '\u{a0}') {
        i += 1;
    }
    c[i..].iter().take_while(|x| x.is_alphabetic()).collect()
}

fn anterior(c: &[char], i: usize) -> String {
    let mut j = i;
    while j > 0 && matches!(c[j - 1], ' ' | '\u{a0}') {
        j -= 1;
    }
    let mut k = j;
    while k > 0 && c[k - 1].is_alphabetic() {
        k -= 1;
    }
    c[k..j].iter().collect::<String>().to_lowercase()
}

/// Terminación pegada con dos puntos en `c[i..]`: («ssa», dónde acaba).
pub fn pegada(c: &[char], i: usize) -> Option<(String, usize)> {
    if c.get(i) != Some(&':') {
        return None;
    }
    let s: String = c[i + 1..].iter().take_while(|x| x.is_alphabetic()).collect();
    let fin = i + 1 + s.chars().count();
    if s.is_empty() || !s.chars().all(|x| x.is_lowercase()) || !(terminacion(&s).is_some() || s == "t") {
        None
    } else {
        Some((s, fin))
    }
}

/// Número `n`, escrito en `c[i..fin]`, con el caso que le toca: por lo que
/// lleva pegado («5:n», «5 %:lla») o por la palabra que cuenta («3 päivän»).
/// Devuelve el texto y dónde seguir, o `None` si va en nominativo.
pub fn declinado(c: &[char], i: usize, fin: usize, n: u64) -> Option<(String, usize)> {
    if let Some((s, j)) = pegada(c, fin) {
        let (caso, orden) = terminacion(&s)?;
        return Some((if orden { ordinal(n, caso)? } else { cardinal(n, caso) }, j));
    }
    let k = fin + matches!(c.get(fin), Some(' ' | '\u{a0}' | '\u{202f}')) as usize;
    let medida = match c.get(k) {
        Some('%') => Some(&PORCIENTO),
        Some('€') => Some(&EURO),
        _ => None,
    };
    if let Some(m) = medida {
        if let Some((s, j)) = pegada(c, k + 1) {
            let caso = terminacion(&s)?.0;
            return Some((format!("{} {}", cardinal(n, caso), m.en(caso)), j));
        }
        return if c[k] == '%' { Some((format!("{} {}", cardinal(n, Nominativo), if n == 1 { m.nominativo } else { m.partitivo }), k + 1)) } else { None };
    }
    if c.get(fin) != Some(&' ') || ROTULOS.contains(&anterior(c, i).as_str()) {
        return None;
    }
    let w = siguiente(c, fin);
    if !w.chars().next()?.is_lowercase() {
        return None;
    }
    match caso_de(&w) {
        Nominativo | Partitivo => None,
        caso => Some((cardinal(n, caso), fin)),
    }
}

/// Raíces de las unidades y monedas, por su última parte: «kilo·metri».
const CONTADAS: &[Nombre] = &[
    nombre("ampeeri", "ampeeria", "ampeeri", "ampeeri", false),
    nombre("aste", "astetta", "astee", "astee", false),
    nombre("bitti", "bittiä", "biti", "bitti", true),
    nombre("desibeli", "desibeliä", "desibeli", "desibeli", true),
    nombre("dollari", "dollaria", "dollari", "dollari", false),
    EURO,
    nombre("gramma", "grammaa", "gramma", "gramma", false),
    nombre("hehtaari", "hehtaaria", "hehtaari", "hehtaari", false),
    nombre("hertsi", "hertsiä", "hertsi", "hertsi", true),
    nombre("jeni", "jeniä", "jeni", "jeni", true),
    nombre("kalori", "kaloria", "kalori", "kalori", false),
    nombre("litra", "litraa", "litra", "litra", false),
    nombre("maili", "mailia", "maili", "maili", false),
    nombre("metri", "metriä", "metri", "metri", true),
    nombre("minuutti", "minuuttia", "minuuti", "minuutti", false),
    nombre("pikseli", "pikseliä", "pikseli", "pikseli", true),
    PORCIENTO,
    nombre("punta", "puntaa", "punna", "punta", false),
    nombre("päivä", "päivää", "päivä", "päivä", true),
    nombre("sekunti", "sekuntia", "sekunni", "sekunti", false),
    nombre("tavu", "tavua", "tavu", "tavu", false),
    nombre("tonni", "tonnia", "tonni", "tonni", false),
    nombre("tunti", "tuntia", "tunni", "tunti", false),
    nombre("tuuma", "tuumaa", "tuuma", "tuuma", false),
    nombre("viikko", "viikkoa", "viiko", "viikko", false),
    nombre("voltti", "volttia", "volti", "voltti", false),
    nombre("vuosi", "vuotta", "vuode", "vuote", false),
    nombre("watti", "wattia", "wati", "watti", false),
];

/// «50 €:n», «2 km:n», «3 h:ssa»: el número y lo que cuenta, los dos en el caso
/// que marca la terminación. `fin` es donde acaba el número.
pub fn medida_declinada(c: &[char], fin: usize, n: u64) -> Option<(String, usize)> {
    let k = fin + matches!(c.get(fin), Some(' ' | '\u{a0}' | '\u{202f}')) as usize;
    let (uno, j) = match c.get(k)? {
        '€' => ("euro".to_string(), k + 1),
        '$' => ("dollari".to_string(), k + 1),
        '£' => ("punta".to_string(), k + 1),
        _ => crate::unidades::leer("fi-FI", c, k, true).map(|m| (m.uno, m.fin))?,
    };
    let (s, j) = pegada(c, j)?;
    let caso = terminacion(&s)?.0;
    // «Kilometri tunnissa»: se declina la primera palabra.
    let (cabeza, resto) = uno.split_once(' ').map_or((uno.as_str(), String::new()), |(a, b)| (a, format!(" {b}")));
    let raiz = CONTADAS.iter().find(|x| cabeza.ends_with(x.nominativo))?;
    let delante = &cabeza[..cabeza.len() - raiz.nominativo.len()];
    // «Asteeseen»: tras vocal larga, el ilativo lleva «seen».
    let dicho = if caso == Ilativo && raiz.fuerte.ends_with("ee") { format!("{}seen", raiz.fuerte) } else { raiz.en(caso) };
    Some((format!("{} {delante}{dicho}{resto}", cardinal(n, caso)), j))
}

/// «9:00-14:00»: «yhdeksästä neljääntoista».
pub fn tramo_de_horas(a: u32, b: u32) -> String {
    format!("{} {}", cardinal(a as u64, Elativo), cardinal(b as u64, Ilativo))
}

/// Ordinal escrito con punto («3. luokalla»), en el caso de la palabra que
/// sigue. `None` si el punto cierra la frase.
pub fn con_punto(c: &[char], j: usize, n: u64) -> Option<(String, usize)> {
    if !matches!(c.get(j + 1), Some(' ' | '\u{a0}')) {
        return None;
    }
    let sig = siguiente(c, j + 1);
    if !sig.chars().next()?.is_lowercase() {
        return None;
    }
    // «12. joulukuuta»: el día va en nominativo.
    let caso = if sig.ends_with("kuuta") { Nominativo } else { caso_de(&sig) };
    Some((ordinal(n, caso)?, j + 1))
}

/// Hora escrita con punto tras «klo» o «kello»: «klo 14.05». Devuelve hora,
/// minutos y dónde sigue el texto.
pub fn hora_con_punto(c: &[char], i: usize) -> Option<(u32, u32, usize)> {
    let cifras = |k: usize| c[k.min(c.len())..].iter().take_while(|x| x.is_ascii_digit()).count();
    let numero = |k: usize, n: usize| c[k..k + n].iter().fold(0, |a, x| a * 10 + x.to_digit(10).unwrap_or(0));
    let a = cifras(i);
    if !(1..=2).contains(&a) || c.get(i + a) != Some(&'.') || cifras(i + a + 1) != 2 {
        return None;
    }
    let fin = i + a + 3;
    if c.get(fin) == Some(&'.') && cifras(fin + 1) > 0 {
        return None;
    }
    // «klo 9.00–17.00»: vale también para la segunda hora.
    let mut j = i;
    while j > 0 && (c[j - 1].is_ascii_digit() || matches!(c[j - 1], '.' | '-' | '–' | ' ' | '\u{a0}')) {
        j -= 1;
    }
    let antes = anterior(c, j);
    // «Kello on 10.30».
    let de_reloj = matches!(antes.as_str(), "klo" | "kello") || antes == "on" && {
        let mut k = j;
        while k > 0 && !c[k - 1].is_alphabetic() {
            k -= 1;
        }
        anterior(c, k.saturating_sub(2)) == "kello"
    };
    let (h, m) = (numero(i, a), numero(i + a + 1, 2));
    if h < 25 && m < 60 && de_reloj {
        Some((h, m, fin))
    } else {
        None
    }
}

const MESES: [&str; 12] = [
    "tammikuuta", "helmikuuta", "maaliskuuta", "huhtikuuta", "toukokuuta", "kesäkuuta", "heinäkuuta", "elokuuta", "syyskuuta", "lokakuuta", "marraskuuta",
    "joulukuuta",
];

/// Lo que puede ir delante de una interrogativa.
const ANTE_INTERROGATIVA: &[&str] = &[
    "entä", "ja", "mutta", "no", "tai", "vai",
];

const INTERROGATIVAS: &[&str] = &[
    "mitä", "mikä", "minkä", "mitkä", "kuka", "kenen", "kenelle", "keneltä", "ketä", "ketkä", "missä", "mistä", "mihin", "minne", "milloin", "koska", "miksi", "miten",
    "kuinka", "montako", "paljonko", "kumpi", "kumman", "kumpaa", "millainen", "millaista", "minkälainen", "mille", "millä", "miltä", "monesko", "kauanko",
];

// ---------------------------------------------------------------------------
// Letras
// ---------------------------------------------------------------------------

/// Nombres de las letras, tal como se leen.
fn letra_fi(c: char) -> Option<String> {
    let simple = match c {
        'a' => "aa",
        'b' => "bee",
        'c' => "see",
        'd' => "dee",
        'e' => "ee",
        'f' => "äf",
        'g' => "gee",
        'h' => "hoo",
        'i' => "ii",
        'j' => "jii",
        'k' => "koo",
        'l' => "äl",
        'm' => "äm",
        'n' => "än",
        'o' => "oo",
        'p' => "pee",
        'q' => "kuu",
        'r' => "är",
        's' => "äs",
        't' => "tee",
        'u' => "uu",
        'v' => "vee",
        'w' => "tupla vee",
        'x' => "äks",
        'y' => "yy",
        'z' => "tset",
        'å' => "ruotsalainen oo",
        'ä' => "ää",
        'ö' => "öö",
        'ß' => "kaksois äs",
        'æ' => "ää ee",
        'œ' => "oo ee",
        'ø' => "tanskalainen öö",
        _ => "",
    };
    if !simple.is_empty() {
        return Some(simple.to_string());
    }
    let (b, marca) = super::diacritico(c)?;
    let nombre = letra_fi(b)?;
    let m = match marca {
        1 => "akuutti",
        2 => "gravis",
        3 => "sirkumfleksi",
        4 => "treema",
        5 => "tilde",
        6 => "sedilji",
        7 => "yläpuolinen rengas",
        8 => "hattu",
        _ => crate::tipografia::nombre_marca("fi", marca),
    };
    Some(format!("{nombre} {m}"))
}

/// Cómo suena la última letra de una sigla con su terminación: «PDF:n» acaba
/// en «äfän» y «EU:ssa» en «uussa».
pub fn letra_declinada(c: char, s: &str) -> Option<String> {
    let nombre = letra_fi(c.to_lowercase().next()?)?;
    let consonante = matches!(nombre.chars().last()?, 'f' | 'l' | 'm' | 'n' | 'r' | 's' | 'k');
    Some(if consonante && !matches!(s, "a" | "ä" | "aa" | "ää" | "tä" | "ta" | "ään" | "aan" | "iin" | "en") {
        format!("{nombre}ä{s}")
    } else {
        format!("{nombre}{s}")
    })
}

fn es_vocal(c: char) -> bool {
    matches!(super::diacritico(c).map(|x| x.0).unwrap_or(c), 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'æ' | 'œ' | 'ø')
}

/// Lecturas propias, que mandan sobre lo aprendido.
const PROPIAS: &[(&str, &str)] = &[];

/// Lee una palabra con la lectura aprendida.
fn leer(l: &Lectura, palabra: &str, out: &mut Vec<Seg>) {
    let limpia: String = palabra.chars().flat_map(|c| c.to_lowercase()).map(|c| if c == '’' { '\'' } else { c }).collect();
    for (k, parte) in limpia.split('-').filter(|p| !p.is_empty()).enumerate() {
        let antes = out.len();
        if parte.chars().any(es_vocal) && parte.chars().count() > 1 {
            // «kaksi·sataa», «vaa'an»: solo el primer trozo lleva el acento principal.
            for (j, trozo) in parte.split(['·', '\'']).filter(|t| !t.is_empty()).enumerate() {
                let aqui = out.len();
                l.palabra(trozo, PROPIAS, out);
                if j > 0 {
                    let numero = parte.contains('·');
                    for s in out[aqui..].iter_mut().filter(|s| s.acento == 1) {
                        s.acento = if numero { 2 } else { 0 };
                    }
                }
                if let Some(s) = out.get_mut(aqui) {
                    s.ini_palabra = false;
                }
            }
        } else {
            // Una letra suelta o una palabra sin vocales: se deletrea.
            for (j, c) in parte.chars().filter(|c| c.is_alphabetic()).enumerate() {
                for (m, w) in letra_fi(c).unwrap_or_default().split(' ').filter(|w| !w.is_empty()).enumerate() {
                    let aqui = out.len();
                    l.palabra(w, PROPIAS, out);
                    if let Some(s) = out.get_mut(aqui) {
                        s.ini_palabra = j + m > 0;
                    }
                }
            }
        }
        if let Some(s) = out.get_mut(antes) {
            s.ini_palabra = k > 0;
        }
    }
}

impl Idioma for Fines {
    fn codigo(&self) -> &'static str {
        "fi-FI"
    }
    fn nombre(&self) -> [&'static str; 2] {
        ["Finés", "Finnish"]
    }
    fn clases(&self) -> Option<&'static Clases> {
        Some(&CLASES)
    }
    /// «Tämä», «minä», «sinä» y sus casos van sin acento dentro de la frase.
    fn fuerza(&self) -> Option<&'static crate::fuerza::Fuerza> {
        crate::fuerza::fi()
    }

    fn rasgos(&self) -> Rasgos {
        Rasgos {
            aspirar: false,
            inicio_neutro: false,
            tonos: Some(&TONOS),
            plantillas: Some(&PLANTILLAS),
            colas: crate::colas::de("fi-FI"),
            paso_ms: 1.0,
            ..Rasgos::default()
        }
    }
    fn palabras(&self) -> &'static Palabras {
        &PALABRAS
    }
    fn emojis(&self) -> &'static TablaEmojis {
        super::emojis_fi()
    }

    fn fonemas(&self, palabra: &str, out: &mut Vec<Seg>) {
        if let Some(l) = lectura::fi() {
            leer(l, palabra, out);
        }
    }

    fn enlace(&self, anterior: &str, _actual: &str, segs: &mut Vec<Seg>, inicio: usize) -> usize {
        match lectura::fi() {
            Some(l) => l.debilitar(anterior, segs, lectura::principio(segs, inicio), inicio),
            None => inicio,
        }
    }

    fn atona(&self, _palabra: &str) -> bool {
        // Las palabras se debilitan al recibir otra detrás (`enlace`).
        false
    }

    fn interrogativa(&self, palabra: &str) -> bool {
        INTERROGATIVAS.contains(&palabra)
    }

    fn ante_interrogativa(&self, palabra: &str) -> bool {
        ANTE_INTERROGATIVA.contains(&palabra)
    }

    fn cardinal(&self, n: u64, _femenino: bool) -> String {
        cardinal(n, Nominativo)
    }

    fn ordinal(&self, n: u64, _femenino: bool) -> Option<String> {
        ordinal(n, Nominativo)
    }

    fn sigla(&self, palabra: &[char]) -> bool {
        // Aquí la «y» es una vocal como las demás: «TYÖ», «SYY».
        let w: Vec<char> = palabra.iter().map(|&c| if c.to_ascii_lowercase() == 'y' { 'U' } else { c }).collect();
        // Ninguna palabra finesa acaba en estas letras: «YK», «SAK», «SOK».
        let final_rara = w.len() <= 4 && w.last().is_some_and(|c| "bcdfghjkmpqvwxz".contains(c.to_ascii_lowercase()));
        final_rara || crate::texto::sigla_generica(&w)
    }

    fn letra(&self, c: char) -> Option<String> {
        letra_fi(c)
    }

    fn grafia(&self, t: &str) -> Option<&'static str> {
        Some(match t {
            "klo" => "kello",
            "nro" => "numero",
            "kpl" => "kappaletta",
            "hra" => "herra",
            "rva" => "rouva",
            "nti" => "neiti",
            "tri" => "tohtori",
            "snt" => "senttiä",
            "mk" => "markkaa",
            "mrd" => "miljardia",
            "milj" => "miljoonaa",
            "oy" => "oo yy",
            "oyj" => "oo yy jii",
            "ab" => "aa bee",
            "tms" => "tai muuta sellaista",
            _ => return None,
        })
    }

    fn simbolo(&self, c: char) -> Option<&'static str> {
        Some(match c {
            '.' => "piste",
            ',' => "pilkku",
            ';' => "puolipiste",
            ':' => "kaksoispiste",
            '-' => "viiva",
            '_' => "alaviiva",
            '/' => "kauttaviiva",
            '\\' => "kenoviiva",
            '|' => "pystyviiva",
            '(' => "alkusulku",
            ')' => "loppusulku",
            '[' => "alkuhakasulku",
            ']' => "loppuhakasulku",
            '{' => "alkuaaltosulku",
            '}' => "loppuaaltosulku",
            '<' => "pienempi kuin",
            '>' => "suurempi kuin",
            '=' => "yhtä suuri kuin",
            '+' => "plus",
            '*' => "tähti",
            '#' => "risuaita",
            '%' => "prosentti",
            '‰' => "promille",
            '$' => "dollari",
            '€' => "euro",
            '£' => "punta",
            '¥' => "jeni",
            '¢' => "sentti",
            '&' => "et-merkki",
            '@' => "ät-merkki",
            '!' => "huutomerkki",
            '¡' => "käänteinen huutomerkki",
            '?' => "kysymysmerkki",
            '¿' => "käänteinen kysymysmerkki",
            '"' => "lainausmerkki",
            '\'' => "heittomerkki",
            '`' => "gravis",
            '´' => "akuutti",
            '^' => "sirkumfleksi",
            '~' => "aaltoviiva",
            '¨' => "treema",
            '°' => "astetta",
            'º' => "maskuliininen järjestysluku",
            'ª' => "feminiininen järjestysluku",
            '×' => "kertaa",
            '÷' => "jaettuna",
            '±' => "plus miinus",
            '−' => "miinus",
            '½' => "puoli",
            '¼' => "yksi neljäsosa",
            '¾' => "kolme neljäsosaa",
            '²' => "toiseen",
            '³' => "kolmanteen",
            '¹' => "yläindeksi yksi",
            '…' => "kolme pistettä",
            '—' => "pitkä ajatusviiva",
            '–' => "ajatusviiva",
            '•' => "luettelomerkki",
            '·' => "keskipiste",
            '§' => "pykälä",
            '¶' => "kappalemerkki",
            '©' => "copyright",
            '®' => "rekisteröity tavaramerkki",
            '™' => "tavaramerkki",
            'µ' => "mikro",
            '«' => "vasen kulmalainausmerkki",
            '»' => "oikea kulmalainausmerkki",
            '“' => "vasen lainausmerkki",
            '”' => "oikea lainausmerkki",
            '‘' => "vasen puolilainausmerkki",
            '’' => "oikea puolilainausmerkki",
            '←' => "nuoli vasemmalle",
            '→' => "nuoli oikealle",
            '↑' => "nuoli ylös",
            '↓' => "nuoli alas",
            '↔' => "nuoli vasemmalle ja oikealle",
            '⇒' => "kaksoisnuoli oikealle",
            '✓' | '✔' => "valintamerkki",
            '✗' | '✘' => "rasti",
            '≠' => "eri suuri kuin",
            '≤' => "pienempi tai yhtä suuri kuin",
            '≥' => "suurempi tai yhtä suuri kuin",
            '≈' => "likimäärin yhtä suuri kuin",
            '∞' => "ääretön",
            '√' => "neliöjuuri",
            'π' => "pii",
            '¬' => "ei",
            '¦' => "katkoviiva",
            '†' => "risti",
            '‡' => "kaksoisristi",
            '★' => "musta tähti",
            '☆' => "valkoinen tähti",
            '■' => "musta neliö",
            '□' => "valkoinen neliö",
            '●' => "musta ympyrä",
            '○' => "valkoinen ympyrä",
            '▲' => "musta kolmio",
            '▼' => "alaspäin osoittava musta kolmio",
            '♪' => "nuotti",
            _ => return None,
        })
    }

    fn abreviatura(&self, a: &str) -> Option<&'static str> {
        Some(match a {
            "esim" => "esimerkiksi",
            "ym" => "ynnä muuta",
            "yms" => "ynnä muuta sellaista",
            "jne" => "ja niin edelleen",
            "mm" => "muun muassa",
            "ks" => "katso",
            "ts" => "toisin sanoen",
            "tms" => "tai muuta sellaista",
            "ns" => "niin sanottu",
            "vrt" => "vertaa",
            "em" => "edellä mainittu",
            "ko" => "kyseinen",
            "ao" => "asianomainen",
            "ent" => "entinen",
            "huom" => "huomaa",
            "nro" => "numero",
            "os" => "osoite",
            "puh" => "puhelin",
            "prof" => "professori",
            "tri" => "tohtori",
            "hra" => "herra",
            "rva" => "rouva",
            "nti" => "neiti",
            "synt" => "syntynyt",
            "max" | "maks" => "enintään",
            "min" => "vähintään",
            "milj" => "miljoonaa",
            "mrd" => "miljardia",
            "ekr" => "ennen Kristusta",
            "jkr" => "jälkeen Kristuksen",
            _ => return None,
        })
    }

    fn fecha(&self, dia: u32, mes: u32, anio: Option<u32>) -> Option<String> {
        if !(1..=31).contains(&dia) || !(1..=12).contains(&mes) {
            return None;
        }
        let mut s = format!("{} {}", ordinal(dia as u64, Nominativo)?, MESES[(mes - 1) as usize]);
        if let Some(a) = anio {
            s.push(' ');
            s.push_str(&cardinal(a as u64, Nominativo));
        }
        Some(s)
    }

    fn hora(&self, h: u32, m: u32, s: Option<u32>) -> String {
        let mut t = cardinal(h as u64, Nominativo);
        t.push(' ');
        if m < 10 {
            t.push_str("nolla ");
        }
        t.push_str(&cardinal(m as u64, Nominativo));
        if let Some(sg) = s {
            t.push_str(" ja ");
            t.push_str(&cardinal(sg as u64, Nominativo));
            t.push_str(if sg == 1 { " sekunti" } else { " sekuntia" });
        }
        t
    }

    fn moneda(&self, simbolo: char, entero: u64, centimos: Option<u32>) -> Option<String> {
        let (uno, varios, cent, cents) = match simbolo {
            '€' => ("euro", "euroa", "sentti", "senttiä"),
            '$' => ("dollari", "dollaria", "sentti", "senttiä"),
            '£' => ("punta", "puntaa", "penny", "pennyä"),
            '¥' => ("jeni", "jeniä", "", ""),
            _ => return None,
        };
        let sueltos = centimos.filter(|&c| c > 0 && !cent.is_empty());
        if let (0, Some(c)) = (entero, sueltos) {
            return Some(format!("{} {}", cardinal(c as u64, Nominativo), if c == 1 { cent } else { cents }));
        }
        let mut s = format!("{} {}", cardinal(entero, Nominativo), if entero == 1 { uno } else { varios });
        if let Some(c) = centimos {
            if c > 0 && !cent.is_empty() {
                s.push(' ');
                s.push_str(&cardinal(c as u64, Nominativo));
                s.push(' ');
                s.push_str(if c == 1 { cent } else { cents });
            }
        }
        Some(s)
    }

    /// Alfabeto de deletreo tradicional finés.
    fn deletreo(&self, c: char) -> Option<&'static str> {
        Some(match c.to_lowercase().next()? {
            'a' => "Aarne",
            'b' => "Bertta",
            'c' => "Celsius",
            'd' => "Daavid",
            'e' => "Eemeli",
            'f' => "Faarao",
            'g' => "Gideon",
            'h' => "Heikki",
            'i' => "Iivari",
            'j' => "Jussi",
            'k' => "Kalle",
            'l' => "Lauri",
            'm' => "Matti",
            'n' => "Niilo",
            'o' => "Otto",
            'p' => "Paavo",
            'q' => "kuu",
            'r' => "Risto",
            's' => "Sakari",
            't' => "Tyyne",
            'u' => "Urho",
            'v' => "Vihtori",
            'w' => "viski",
            'x' => "äksä",
            'y' => "Yrjö",
            'z' => "tseta",
            'å' => "Åke",
            'ä' => "äiti",
            'ö' => "öljy",
            _ => return None,
        })
    }

    /// «Puoli», «kaksi ja puoli», «kolme neljäsosaa».
    fn fraccion(&self, entero: Option<u64>, a: u64, b: u64) -> Option<String> {
        if a == 0 || a >= b {
            return None;
        }
        let parte = match b {
            2 => return Some(entero.map_or("puoli".into(), |e| format!("{} ja puoli", cardinal(e, Nominativo)))),
            3 => "kolmasosa",
            4 => "neljäsosa",
            5 => "viidesosa",
            6 => "kuudesosa",
            8 => "kahdeksasosa",
            10 => "kymmenesosa",
            _ => return None,
        };
        let t = format!("{} {parte}{}", cardinal(a, Nominativo), if a > 1 { "a" } else { "" });
        Some(entero.map_or(t.clone(), |e| format!("{} ja {t}", cardinal(e, Nominativo))))
    }
}

// ---------------------------------------------------------------------------
// Pruebas
// ---------------------------------------------------------------------------

#[cfg(test)]
mod pruebas {
    use super::super::comprobar;
    use super::*;

    fn seguido(s: &str) -> String {
        s.replace('·', "")
    }

    #[test]
    fn palabras_usuales() {
        comprobar(&FI_FI, &[
            ("hei", "hˈeˌj"),
            ("minä", "mˈinæ"),
            ("yö", "ˈyø"),
            ("tyttö", "tˈytːø"),
            ("kaupunki", "kˈɑˌwpuŋki"),
            ("kuningas", "kˈuniŋɑs"),
            ("tuuli", "tˈuːli"),
            ("tuli", "tˈuli"),
            ("tulli", "tˈulːi"),
        ]);
    }

    #[test]
    fn cardinales() {
        let c = |n, k| seguido(&cardinal(n, k));
        assert_eq!(c(0, Nominativo), "nolla");
        assert_eq!(c(21, Nominativo), "kaksikymmentäyksi");
        assert_eq!(c(115, Nominativo), "sataviisitoista");
        assert_eq!(c(234, Nominativo), "kaksisataakolmekymmentäneljä");
        assert_eq!(c(1000, Nominativo), "tuhat");
        assert_eq!(c(2026, Nominativo), "kaksituhatta kaksikymmentäkuusi");
        assert_eq!(c(1_000_000, Nominativo), "miljoona");
        assert_eq!(c(2_500_000, Nominativo), "kaksi miljoonaa viisisataatuhatta");
        assert_eq!(c(5, Genitivo), "viiden");
        assert_eq!(c(20, Inesivo), "kahdessakymmenessä");
        assert_eq!(c(3, Ilativo), "kolmeen");
        assert_eq!(c(7, Ilativo), "seitsemään");
        assert_eq!(c(10, Esivo), "kymmenenä");
        assert_eq!(c(12, Traslativo), "kahdeksitoista");
        assert_eq!(c(1, Elativo), "yhdestä");
        assert_eq!(c(1000, Adesivo), "tuhannella");
        assert_eq!(c(2000, Genitivo), "kahdentuhannen");
        assert_eq!(c(100, Elativo), "sadasta");
        assert!(!c(u64::MAX, Genitivo).is_empty());
    }

    #[test]
    fn ordinales() {
        let o = |n, k| seguido(&ordinal(n, k).unwrap());
        assert_eq!(o(1, Nominativo), "ensimmäinen");
        assert_eq!(o(2, Genitivo), "toisen");
        assert_eq!(o(3, Nominativo), "kolmas");
        assert_eq!(o(3, Inesivo), "kolmannessa");
        assert_eq!(o(12, Nominativo), "kahdestoista");
        assert_eq!(o(21, Nominativo), "kahdeskymmenesensimmäinen");
        assert_eq!(o(21, Esivo), "kahdentenakymmenentenäensimmäisenä");
        assert_eq!(o(5, Ilativo), "viidenteen");
        assert_eq!(o(100, Nominativo), "sadas");
        assert_eq!(o(1, Ilativo), "ensimmäiseen");
        assert!(ordinal(0, Nominativo).is_none());
    }

    #[test]
    fn caso_de_la_palabra() {
        for (w, k) in [
            ("päivän", Genitivo),
            ("minuutissa", Inesivo),
            ("ilmoitusta", Partitivo),
            ("luvusta", Elativo),
            ("asiakasta", Partitivo),
            ("oppilasta", Partitivo),
            ("naista", Partitivo),
            ("miestä", Partitivo),
            ("suomalaista", Partitivo),
            ("sopimusta", Partitivo),
            ("kokousta", Partitivo),
            ("kysymystä", Partitivo),
            ("tiedostoista", Partitivo),
            ("talosta", Elativo),
            ("kaupungista", Elativo),
            ("minuutista", Elativo),
            ("hotellista", Elativo),
            ("taulusta", Elativo),
            ("kuusta", Elativo),
            ("metristä", Elativo),
            ("kirjaa", Partitivo),
            ("kirja", Nominativo),
            ("päivää", Partitivo),
            ("päivä", Nominativo),
            ("päivänä", Esivo),
            ("luokkaan", Ilativo),
            ("luokan", Genitivo),
            ("kerrokseen", Ilativo),
            ("huoneen", Genitivo),
            ("luokalla", Adesivo),
            ("julkaistiin", Nominativo),
            ("viimeinen", Nominativo),
            ("on", Nominativo),
        ] {
            assert_eq!(caso_de(w), k, "{w}");
        }
    }

    #[test]
    fn numeros_en_el_texto() {
        let d = |t: &str| {
            let c: Vec<char> = t.chars().collect();
            let i = c.iter().position(|x| x.is_ascii_digit()).unwrap();
            let fin = i + c[i..].iter().take_while(|x| x.is_ascii_digit()).count();
            let n = c[i..fin].iter().fold(0, |a, x| a * 10 + x.to_digit(10).unwrap() as u64);
            (if c.get(fin) == Some(&'.') { con_punto(&c, fin, n) } else { declinado(&c, i, fin, n) }).map(|x| seguido(&x.0))
        };
        assert_eq!(d("5:n").as_deref(), Some("viiden"));
        assert_eq!(d("20:ssä").as_deref(), Some("kahdessakymmenessä"));
        assert_eq!(d("5:nnen").as_deref(), Some("viidennen"));
        assert_eq!(d("5 %:lla").as_deref(), Some("viidellä prosentilla"));
        assert_eq!(d("50 €:n").as_deref(), Some("viidenkymmenen euron"));
        assert_eq!(d("1 %").as_deref(), Some("yksi prosentti"));
        assert_eq!(d("3 päivän kuluttua").as_deref(), Some("kolmen"));
        assert_eq!(d("5 ilmoitusta"), None);
        assert_eq!(d("vuonna 1995 suomen"), None);
        assert_eq!(d("versio 5 julkaistiin"), None);
        assert_eq!(d("3. luokalla").as_deref(), Some("kolmannella"));
        assert_eq!(d("12. joulukuuta").as_deref(), Some("kahdestoista"));
        assert_eq!(d("1. sija").as_deref(), Some("ensimmäinen"));
        assert_eq!(d("Vuosi 2026. Hän"), None);
        let h = |t: &str| {
            let c: Vec<char> = t.chars().collect();
            hora_con_punto(&c, c.iter().rposition(|x| *x == ' ' || *x == '–').unwrap() + 1).map(|x| (x.0, x.1))
        };
        assert_eq!(h("klo 14.05"), Some((14, 5)));
        assert_eq!(h("Kello on 10.30"), Some((10, 30)));
        assert_eq!(h("Tulos on 10.30"), None);
        assert_eq!(h("klo 9.00–17.30"), Some((17, 30)));
        assert_eq!(h("noin 14.05"), None);
    }

    #[test]
    fn letras_y_siglas() {
        assert_eq!(letra_declinada('F', "n").as_deref(), Some("äfän"));
        assert_eq!(letra_declinada('U', "ssa").as_deref(), Some("uussa"));
        assert_eq!(letra_declinada('A', "n").as_deref(), Some("aan"));
        for c in "abcdefghijklmnopqrstuvwxyzåäöšžéèüñçßæø".chars() {
            for p in FI_FI.letra(c).unwrap_or_default().split(' ') {
                let mut v = Vec::new();
                FI_FI.fonemas(p, &mut v);
                assert!(!v.is_empty(), "letra {c} sin sonido");
            }
        }
        let mut v = Vec::new();
        FI_FI.fonemas("pdf", &mut v);
        assert_eq!(v.iter().filter(|s| s.acento == 1).count(), 3);
    }

    #[test]
    fn todo_suena() {
        for n in (0..2000).chain([1_000_000, 2_000_000_000, 7_000_000_000_000, u64::MAX]) {
            for p in FI_FI.cardinal(n, false).split(' ') {
                let mut v = Vec::new();
                FI_FI.fonemas(p, &mut v);
                assert!(v.iter().any(|s| s.fon.es_vocal()), "{n}: {p}");
                assert_eq!(v.iter().filter(|s| s.acento == 1).count(), 1, "{n}: {p}");
            }
        }
        for r in ["", "'", "-", "·", "a·", "'a", "vaa'an", "show'n", "x", "中文", "привет", "ü", "-a-", "·-·"] {
            let mut v = Vec::new();
            FI_FI.fonemas(r, &mut v);
        }
        assert_eq!(FI_FI.fecha(6, 12, Some(2026)).map(|s| seguido(&s)).as_deref(), Some("kuudes joulukuuta kaksituhatta kaksikymmentäkuusi"));
        assert!(FI_FI.fecha(32, 1, None).is_none());
        assert_eq!(seguido(&FI_FI.hora(14, 5, None)), "neljätoista nolla viisi");
        assert_eq!(FI_FI.moneda('€', 12, Some(50)).map(|s| seguido(&s)).as_deref(), Some("kaksitoista euroa viisikymmentä senttiä"));
    }
}
