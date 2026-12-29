//! Cantidades y grupos de cifras que no se leen número a número.
//!
//! - Importes con la magnitud abreviada o la moneda en letras: «$2.5M»,
//!   «5 M€», «R$ 20», «20 USD», «15 mill. de euros».
//! - Teléfonos y tarjetas, que se dicen cifra a cifra.
//! - Fechas con el mes abreviado o sin preposiciones: «23 dic 2024», «May 5».
//! - Los signos que unen dos números: «10-20» (diez a veinte), «1920x1080».
//!
//! Aquí solo se decide qué se dice; de decirlo se encarga `texto`.

use crate::idiomas::{Idioma, Palabras};
use crate::unidades;

/// Palabras que cada idioma pone entre dos números o detrás de ellos.
pub struct Nexos {
    /// «Diez a veinte». Vacío si el idioma no dice nada.
    pub hasta: &'static str,
    /// «Mil novecientos veinte por mil ochenta».
    pub por: &'static str,
    /// Conjunción, para «&» entre palabras.
    pub y: &'static str,
    /// «Dos millones de archivos». Vacío si no lleva nada.
    de: &'static str,
    /// «Deux millions d'euros».
    elide: bool,
}

impl Nexos {
    /// «De archivos», «d'euros», o el nombre solo donde no hace falta nada.
    pub fn de(&self, nombre: &str) -> String {
        let vocal = nombre.chars().next().is_some_and(|c| "aeiouàâéèêëíîïóòôúùûüœhAEIOUH".contains(c));
        match self.de {
            "" => nombre.to_string(),
            _ if vocal && self.elide => format!("d'{nombre}"),
            de => format!("{de} {nombre}"),
        }
    }
}

pub fn nexos(codigo: &str) -> Nexos {
    let (hasta, por, y, de) = match &codigo[..2] {
        "es" => ("a", "por", "y", "de"),
        "gl" => ("a", "por", "e", "de"),
        "pt" => ("a", "por", "e", "de"),
        "ca" => ("a", "per", "i", "de"),
        "fr" => ("à", "par", "et", "de"),
        "it" => ("", "per", "e", "di"),
        "de" => ("bis", "mal", "und", ""),
        "en" => ("to", "by", "and", ""),
        "eu" => ("", "bider", "eta", ""),
        "fi" => ("viiva", "kertaa", "ja", ""),
        _ => ("", "", "", ""),
    };
    Nexos { hasta, por, y, de, elide: matches!(&codigo[..2], "fr" | "ca") }
}

/// Cuántas cifras seguidas hay a partir de `c[k]`.
pub fn cifras(c: &[char], k: usize) -> usize {
    c[k.min(c.len())..].iter().take_while(|x| x.is_ascii_digit()).count()
}

pub fn es_cifra(c: &[char], k: usize) -> bool {
    c.get(k).is_some_and(|x| x.is_ascii_digit())
}

/// ¿Hay un espacio, normal, fijo o fino, en `c[k]`?
pub fn espacio(c: &[char], k: usize) -> bool {
    matches!(c.get(k), Some(' ' | '\u{a0}' | '\u{202f}' | '\u{2009}'))
}

pub fn alfanumerico(c: &[char], k: usize) -> bool {
    c.get(k).is_some_and(|x| x.is_alphanumeric())
}

pub fn es_moneda(c: char) -> bool {
    matches!(c, '€' | '$' | '£' | '¥')
}

/// Valor de unas cifras, si caben.
pub fn valor(d: &[char]) -> Option<u64> {
    if d.is_empty() || d.len() > 18 {
        return None;
    }
    d.iter().try_fold(0u64, |v, c| Some(v * 10 + c.to_digit(10)? as u64))
}

// ---------------------------------------------------------------------------
// Cómo está escrito un número
// ---------------------------------------------------------------------------

/// Un número tal como está escrito, con sus millares y sus decimales.
pub struct Escrito<'a> {
    /// Dónde acaba.
    pub fin: usize,
    pub entera: Vec<char>,
    /// Las cifras decimales y cómo se llama el signo que las separa.
    pub decimal: Option<(&'a [char], &'static str)>,
    /// Lleva los millares separados («1.995»): no puede ser un año.
    pub millares: bool,
    /// Ni millares ni decimales: «192.168.1.1». Quedan los grupos y sus signos.
    pub partes: bool,
    pub grupos: Vec<&'a [char]>,
    pub signos: Vec<char>,
}

/// Dónde acaba un número con los millares separados por espacios, como manda
/// la norma internacional («10 000 euros», «1 234 567»), si empieza en `i` y
/// sus primeras cifras acaban en `a`. Si no lo es, devuelve `a`.
fn millares_con_espacios(c: &[char], i: usize, a: usize) -> usize {
    // «912 345 678»: ya se ha dicho el primer grupo.
    let en_grupo = i >= 2 && c[i - 1] == ' ' && c[i - 2].is_ascii_digit();
    if a - i > 3 || c[i] == '0' || en_grupo {
        return a;
    }
    let (mut fin, mut grupos, mut fijo) = (a, 0, true);
    while espacio(c, fin) && cifras(c, fin + 1) == 3 {
        fijo &= c[fin] != ' ';
        fin += 4;
        grupos += 1;
    }
    // Con espacios corrientes puede ser un teléfono: «912 345 678», «+34 912 345 678».
    let nacional = a - i == 3 && grupos == 2 && c[fin - 3..fin] != ['0'; 3];
    let internacional = i > 0 && c[i - 1] == '+' && grupos > 1;
    let telefono = !fijo && (nacional || internacional);
    // «2 100 200 300» seguido de más cifras tampoco es un número.
    let sigue = matches!(c.get(fin), Some(' ')) && cifras(c, fin + 1) > 0;
    if telefono || sigue {
        a
    } else {
        fin
    }
}

/// Lee el número que empieza en `c[i]`, que es una cifra.
pub fn escrito<'a>(c: &'a [char], i: usize, p: &Palabras) -> Escrito<'a> {
    let a = i + cifras(c, i);
    let mut fin = millares_con_espacios(c, i, a);
    let espaciado = fin > a;
    let mut seps: Vec<(usize, char)> = Vec::new();
    while matches!(c.get(fin), Some('.' | ',')) && es_cifra(c, fin + 1) {
        seps.push((fin, c[fin]));
        fin = fin + 1 + cifras(c, fin + 1);
        if espaciado {
            // Los millares ya van con espacios: tras el decimal no hay más.
            break;
        }
    }
    let mut grupos: Vec<&[char]> = Vec::with_capacity(seps.len() + 1);
    let mut ini = i;
    for &(pos, _) in &seps {
        grupos.push(&c[ini..pos]);
        ini = pos + 1;
    }
    grupos.push(&c[ini..fin]);
    let signos: Vec<char> = seps.iter().map(|s| s.1).collect();
    let mut e = Escrito { fin, entera: Vec::new(), decimal: None, millares: espaciado, partes: false, grupos, signos };
    let miles_ok = |gs: &[&[char]]| gs.len() >= 2 && (1..=3).contains(&gs[0].len()) && gs[0][0] != '0' && gs[1..].iter().all(|g| g.len() == 3);
    let nombre = |s: char| {
        if s == p.decimal {
            p.decimal_dicho
        } else if s == '.' {
            p.punto
        } else {
            ""
        }
    };
    if espaciado {
        // «1 234 567,89».
        e.entera.extend(e.grupos[0].iter().filter(|x| x.is_ascii_digit()));
        e.decimal = e.grupos.get(1).map(|&d| (d, p.decimal_dicho));
        return e;
    }
    let Some(&ultimo) = e.signos.last() else {
        e.entera.extend_from_slice(e.grupos[0]);
        return e;
    };
    let ng = e.grupos.len();
    if e.signos.iter().all(|&s| s == ultimo) {
        // Varias comas solo pueden ser de millares: «1,234,567».
        if miles_ok(&e.grupos) && (ultimo == p.miles || ultimo == ',' && ng > 2) {
            e.entera = e.grupos.concat();
            e.millares = true;
        } else if ng == 2 {
            e.entera.extend_from_slice(e.grupos[0]);
            let dicho = nombre(ultimo);
            e.decimal = Some((e.grupos[1], if dicho.is_empty() { p.decimal_dicho } else { dicho }));
        } else {
            e.partes = true;
        }
    } else {
        // Dos separadores distintos: el último es el decimal.
        let previos = &e.signos[..ng - 2];
        if previos.iter().all(|&s| s != ultimo && s == previos[0]) && miles_ok(&e.grupos[..ng - 1]) {
            e.entera = e.grupos[..ng - 1].concat();
            e.decimal = Some((e.grupos[ng - 1], p.decimal_dicho));
            e.millares = true;
        } else {
            e.partes = true;
        }
    }
    e
}

/// Las cifras decimales en letras.
pub fn decimales(idioma: &dyn Idioma, d: &[char]) -> String {
    if let Some(t) = idioma.decimales(d) {
        return t;
    }
    let ceros = d.iter().take_while(|&&x| x == '0').count();
    let una = |x: &char| idioma.cardinal(x.to_digit(10).unwrap_or(0) as u64, false);
    if d.len() - ceros <= 3 && d.len() <= 6 {
        let mut v: Vec<String> = d[..ceros].iter().map(una).collect();
        if let Some(r) = valor(&d[ceros..]) {
            v.push(idioma.cardinal(r, false));
        }
        v.join(" ")
    } else {
        d.iter().map(una).collect::<Vec<_>>().join(" ")
    }
}

/// Cifras que cuentan de un número: «2,5» → (25, 1); «3» → (3, 0).
fn exacto(e: &Escrito) -> Option<(u64, u32)> {
    let Some((d, _)) = e.decimal else { return Some((valor(&e.entera)?, 0)) };
    let mut todas = e.entera.clone();
    todas.extend_from_slice(d);
    let (mut v, mut n) = (valor(&todas)?, d.len() as u32);
    while n > 0 && v % 10 == 0 {
        v /= 10;
        n -= 1;
    }
    Some((v, n))
}

// ---------------------------------------------------------------------------
// Dinero
// ---------------------------------------------------------------------------

/// Nombres de las monedas que no tienen un signo propio de una letra:
/// «código uno|varios», con «*» si es femenina.
fn tabla_monedas(codigo: &str) -> &'static str {
    match &codigo[..2] {
        "es" => "USD dólar|dólares;BRL real|reales;MXN peso mexicano|pesos mexicanos;ARS peso argentino|pesos argentinos;CLP peso chileno|pesos chilenos;COP peso colombiano|pesos colombianos;CUP peso cubano|pesos cubanos;UYU peso uruguayo|pesos uruguayos;PEN sol|soles;CHF franco suizo|francos suizos;CAD dólar canadiense|dólares canadienses;AUD dólar australiano|dólares australianos;CNY yuan|yuanes;SEK *corona sueca|coronas suecas;NOK *corona noruega|coronas noruegas;DKK *corona danesa|coronas danesas;PLN esloti|eslotis;INR *rupia|rupias;RUB rublo|rublos;TRY *lira turca|liras turcas;BTC bitcoin|bitcoins",
        "gl" => "USD dólar|dólares;BRL real|reais;MXN peso mexicano|pesos mexicanos;ARS peso arxentino|pesos arxentinos;CLP peso chileno|pesos chilenos;COP peso colombiano|pesos colombianos;CUP peso cubano|pesos cubanos;UYU peso uruguaio|pesos uruguaios;PEN sol|soles;CHF franco suízo|francos suízos;CAD dólar canadense|dólares canadenses;AUD dólar australiano|dólares australianos;CNY iuan|iuans;SEK *coroa sueca|coroas suecas;NOK *coroa norueguesa|coroas norueguesas;DKK *coroa danesa|coroas danesas;PLN esloti|eslotis;INR *rupia|rupias;RUB rublo|rublos;TRY *lira turca|liras turcas;BTC bitcoin|bitcoins",
        "ca" => "USD dòlar|dòlars;BRL real|reals;MXN peso mexicà|pesos mexicans;ARS peso argentí|pesos argentins;CLP peso xilè|pesos xilens;COP peso colombià|pesos colombians;CUP peso cubà|pesos cubans;UYU peso uruguaià|pesos uruguaians;PEN sol|sols;CHF franc suís|francs suïssos;CAD dòlar canadenc|dòlars canadencs;AUD dòlar australià|dòlars australians;CNY iuan|iuans;SEK *corona sueca|corones sueques;NOK *corona noruega|corones noruegues;DKK *corona danesa|corones daneses;PLN zloty|zlotys;INR *rupia|rupies;RUB ruble|rubles;TRY *lira turca|lires turques;BTC bitcoin|bitcoins",
        "pt" => "USD dólar|dólares;BRL real|reais;MXN peso mexicano|pesos mexicanos;ARS peso argentino|pesos argentinos;CLP peso chileno|pesos chilenos;COP peso colombiano|pesos colombianos;CUP peso cubano|pesos cubanos;UYU peso uruguaio|pesos uruguaios;PEN sol|sóis;CHF franco suíço|francos suíços;CAD dólar canadense|dólares canadenses;AUD dólar australiano|dólares australianos;CNY iuane|iuanes;SEK *coroa sueca|coroas suecas;NOK *coroa norueguesa|coroas norueguesas;DKK *coroa dinamarquesa|coroas dinamarquesas;PLN zlóti|zlótis;INR *rupia|rupias;RUB rublo|rublos;TRY *lira turca|liras turcas;BTC bitcoin|bitcoins",
        "it" => "USD dollaro|dollari;BRL real|real;MXN peso messicano|pesos messicani;ARS peso argentino|pesos argentini;CLP peso cileno|pesos cileni;COP peso colombiano|pesos colombiani;CUP peso cubano|pesos cubani;UYU peso uruguaiano|pesos uruguaiani;PEN sol|sol;CHF franco svizzero|franchi svizzeri;CAD dollaro canadese|dollari canadesi;AUD dollaro australiano|dollari australiani;CNY yuan|yuan;SEK *corona svedese|corone svedesi;NOK *corona norvegese|corone norvegesi;DKK *corona danese|corone danesi;PLN zloty|zloty;INR *rupia|rupie;RUB rublo|rubli;TRY *lira turca|lire turche;BTC bitcoin|bitcoin",
        "fr" => "USD dollar|dollars;BRL réal|réals;MXN peso mexicain|pesos mexicains;ARS peso argentin|pesos argentins;CLP peso chilien|pesos chiliens;COP peso colombien|pesos colombiens;CUP peso cubain|pesos cubains;UYU peso uruguayen|pesos uruguayens;PEN sol|sols;CHF franc suisse|francs suisses;CAD dollar canadien|dollars canadiens;AUD dollar australien|dollars australiens;CNY yuan|yuans;SEK *couronne suédoise|couronnes suédoises;NOK *couronne norvégienne|couronnes norvégiennes;DKK *couronne danoise|couronnes danoises;PLN zloty|zlotys;INR *roupie|roupies;RUB rouble|roubles;TRY *livre turque|livres turques;BTC bitcoin|bitcoins",
        "de" => "USD Dollar|Dollar;BRL Real|Real;MXN mexikanischer Peso|mexikanische Pesos;ARS argentinischer Peso|argentinische Pesos;CLP chilenischer Peso|chilenische Pesos;COP kolumbianischer Peso|kolumbianische Pesos;CUP kubanischer Peso|kubanische Pesos;UYU uruguayischer Peso|uruguayische Pesos;PEN Sol|Sol;CHF Schweizer Franken|Schweizer Franken;CAD kanadischer Dollar|kanadische Dollar;AUD australischer Dollar|australische Dollar;CNY Yuan|Yuan;SEK *schwedische Krone|schwedische Kronen;NOK *norwegische Krone|norwegische Kronen;DKK *dänische Krone|dänische Kronen;PLN Zloty|Zloty;INR *Rupie|Rupien;RUB Rubel|Rubel;TRY *türkische Lira|türkische Lira;BTC Bitcoin|Bitcoin",
        "en" => "USD dollar|dollars;BRL real|reals;MXN Mexican peso|Mexican pesos;ARS Argentine peso|Argentine pesos;CLP Chilean peso|Chilean pesos;COP Colombian peso|Colombian pesos;CUP Cuban peso|Cuban pesos;UYU Uruguayan peso|Uruguayan pesos;PEN sol|soles;CHF Swiss franc|Swiss francs;CAD Canadian dollar|Canadian dollars;AUD Australian dollar|Australian dollars;CNY yuan|yuan;SEK Swedish krona|Swedish kronor;NOK Norwegian krone|Norwegian kroner;DKK Danish krone|Danish kroner;PLN zloty|zlotys;INR rupee|rupees;RUB ruble|rubles;TRY Turkish lira|Turkish lira;BTC bitcoin|bitcoins",
        "eu" => "USD dolar|dolar;BRL real|real;MXN peso mexikar|peso mexikar;ARS peso argentinar|peso argentinar;CLP peso txiletar|peso txiletar;COP peso kolonbiar|peso kolonbiar;CUP peso kubatar|peso kubatar;UYU peso uruguaitar|peso uruguaitar;PEN sol|sol;CHF franko suitzar|franko suitzar;CAD dolar kanadar|dolar kanadar;AUD dolar australiar|dolar australiar;CNY yuan|yuan;SEK koroa suediar|koroa suediar;NOK koroa norvegiar|koroa norvegiar;DKK koroa daniar|koroa daniar;PLN zloty|zloty;INR errupia|errupia;RUB errublo|errublo;TRY lira turkiar|lira turkiar;BTC bitcoin|bitcoin",
        "fi" => "USD dollari|dollaria;BRL real|realia;MXN Meksikon peso|Meksikon pesoa;ARS Argentiinan peso|Argentiinan pesoa;CLP Chilen peso|Chilen pesoa;COP Kolumbian peso|Kolumbian pesoa;CUP Kuuban peso|Kuuban pesoa;UYU Uruguayn peso|Uruguayn pesoa;PEN sol|solia;CHF Sveitsin frangi|Sveitsin frangia;CAD Kanadan dollari|Kanadan dollaria;AUD Australian dollari|Australian dollaria;CNY juan|juania;SEK Ruotsin kruunu|Ruotsin kruunua;NOK Norjan kruunu|Norjan kruunua;DKK Tanskan kruunu|Tanskan kruunua;PLN zloty|zlotya;INR rupia|rupiaa;RUB rupla|ruplaa;TRY Turkin liira|Turkin liiraa;BTC bitcoin|bitcoinia",
        _ => "",
    }
}

/// Una moneda y cómo se nombra.
#[derive(Clone)]
struct Moneda {
    /// Signo de una letra si el idioma sabe decirla entera («€», «$»…).
    signo: Option<char>,
    uno: String,
    varios: String,
    femenina: bool,
}

/// La moneda del signo `s` tal como la dice el idioma: «$» son pesos en México.
fn de_signo(idioma: &dyn Idioma, s: char) -> Option<Moneda> {
    // «dos euros» → «euros», «euro bat» → «euro».
    let nombre = |n: u64| -> Option<String> {
        let t = idioma.moneda(s, n, None)?;
        Some(if idioma.codigo().starts_with("eu") && n == 1 { t.rsplit_once(' ')?.0.to_string() } else { t.split_once(' ')?.1.to_string() })
    };
    Some(Moneda { signo: Some(s), uno: nombre(1)?, varios: nombre(2)?, femenina: s == '£' })
}

/// Nombre, en plural, de la moneda de un signo: «euros».
pub fn nombre_moneda(idioma: &dyn Idioma, s: char) -> Option<String> {
    de_signo(idioma, s).map(|m| m.varios)
}

/// La moneda de un código internacional: «USD», «EUR».
fn de_codigo(idioma: &dyn Idioma, iso: &str) -> Option<Moneda> {
    match iso {
        "EUR" => return de_signo(idioma, '€'),
        "GBP" => return de_signo(idioma, '£'),
        "JPY" => return de_signo(idioma, '¥'),
        _ => {}
    }
    let propia = de_signo(idioma, '$')?;
    let codigo = idioma.codigo();
    let casa = matches!((iso, codigo), ("MXN", "es-MX") | ("ARS", "es-AR") | ("CLP", "es-CL") | ("COP", "es-CO") | ("CUP", "es-CU") | ("CAD", "fr-CA"));
    let (nombres, femenina) = tabla_monedas(codigo).split(';').find_map(|x| x.strip_prefix(iso)?.strip_prefix(' ')).map(|x| match x.strip_prefix('*') {
        Some(y) => (y, true),
        None => (x, false),
    })?;
    let (uno, varios) = nombres.split_once('|')?;
    if casa || propia.varios == varios {
        return Some(propia);
    }
    Some(Moneda { signo: None, uno: uno.to_string(), varios: varios.to_string(), femenina })
}

/// Importe con una moneda sin signo propio: «veinte reais e cinquenta centavos».
fn importe(idioma: &dyn Idioma, m: &Moneda, entero: u64, centimos: Option<u32>) -> Option<String> {
    if let Some(s) = m.signo {
        return idioma.moneda(s, entero, centimos);
    }
    let lengua = &idioma.codigo()[..2];
    let contar = |n: u64, uno: &str, varios: &str, fem: bool| -> String {
        if n == 1 && lengua == "eu" {
            return format!("{uno} bat");
        }
        let redondo = n >= 1_000_000 && n % 1_000_000 == 0;
        let de = if redondo { nexos(idioma.codigo()).de(varios) } else { varios.to_string() };
        format!("{} {}", idioma.cardinal_ante(n, fem), if n == 1 { uno } else { &de })
    };
    let (cent, cents) = match lengua {
        "es" | "gl" | "pt" => ("centavo", "centavos"),
        "ca" => ("cèntim", "cèntims"),
        "it" => ("centesimo", "centesimi"),
        "en" => ("cent", "cents"),
        "eu" => ("zentimo", "zentimo"),
        "fi" => ("sentti", "senttiä"),
        "fr" => ("centime", "centimes"),
        _ => ("Cent", "Cent"),
    };
    let c = centimos.filter(|&c| c > 0).map(|c| c as u64);
    if let (0, Some(c)) = (entero, c) {
        return Some(contar(c, cent, cents, false));
    }
    let base = contar(entero, &m.uno, &m.varios, m.femenina);
    let Some(c) = c else { return Some(base) };
    Some(match lengua {
        "fr" | "de" => format!("{base} {}", idioma.cardinal(c, false)),
        "fi" => format!("{base} {}", contar(c, cent, cents, false)),
        _ => {
            let y = match lengua {
                "es" | "gl" => "con",
                "ca" => "amb",
                _ => nexos(idioma.codigo()).y,
            };
            format!("{base} {y} {}", contar(c, cent, cents, false))
        }
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Magnitud {
    Mil,
    Millon,
    /// Mil millones.
    Millardo,
    /// Un millón de millones.
    Billon,
}

/// ¿Lleva delante su moneda el número que acaba en `c[k]`? «$2.5b».
fn tras_moneda(c: &[char], k: usize) -> bool {
    let mut k = k;
    while k > 0 && (c[k - 1].is_ascii_digit() || matches!(c[k - 1], '.' | ',') || espacio(c, k - 1)) {
        k -= 1;
    }
    k > 0 && es_moneda(c[k - 1])
}

/// Magnitud escrita en `c[k..]`: cuál, dónde acaba y si se entiende sola,
/// sin una moneda al lado («15 mill.», «3 Mrd.»).
fn magnitud(codigo: &str, c: &[char], k: usize) -> Option<(Magnitud, usize, bool)> {
    use Magnitud::*;
    let largo = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
    let mut j = k + largo;
    let t: String = c[k..j].iter().collect();
    let lengua = &codigo[..2];
    let m = match t.as_str() {
        "K" | "k" => (Mil, false),
        "T" if lengua == "de" => (Mil, false),
        "M" | "MM" => (Millon, false),
        "m" if lengua == "en" => (Millon, false),
        "m" if matches!(c.get(j), Some('€' | '$' | '£')) => (Millon, false),
        "B" | "bn" | "Bn" | "BN" => (Millardo, false),
        "b" if lengua == "en" && tras_moneda(c, k) => (Millardo, false),
        "T" | "tn" => (Billon, false),
        "Md" | "Mds" | "MdE" | "mds" | "MRD" => (Millardo, false),
        _ => {
            let min = t.to_lowercase();
            match (lengua, min.as_str()) {
                ("es" | "gl", "mill" | "mills" | "mlls" | "millon") => (Millon, true),
                ("es", "millón" | "millones") | ("gl", "millón" | "millóns") | ("ca", "milió" | "milions") => (Millon, false),
                ("es" | "gl", "mil") | ("ca", "mil") | ("pt", "mil") | ("it", "mila" | "mille") | ("fr", "mille") => (Mil, false),
                ("es", "billón" | "billones") | ("gl", "billón" | "billóns") | ("ca", "bilió" | "bilions") => (Billon, false),
                ("pt", "mi" | "milhão" | "milhões") => (Millon, false),
                ("pt", "bi" | "bilhão" | "bilhões") => (Millardo, false),
                ("pt", "tri" | "trilhão" | "trilhões" | "bilião" | "biliões") => (Billon, false),
                ("it", "mln") => (Millon, true),
                ("it", "mld" | "mrd") => (Millardo, true),
                ("it", "milione" | "milioni") => (Millon, false),
                ("it", "miliardo" | "miliardi") => (Millardo, false),
                ("it", "bilione" | "bilioni") => (Billon, false),
                ("fr", "mio") => (Millon, true),
                ("fr", "mrd") => (Millardo, true),
                ("fr", "million" | "millions") => (Millon, false),
                ("fr", "milliard" | "milliards") => (Millardo, false),
                ("fr", "billion" | "billions") => (Billon, false),
                ("de", "tsd") => (Mil, true),
                ("de", "mio") => (Millon, true),
                ("de", "mrd") => (Millardo, true),
                ("de", "bio") => (Billon, false),
                ("de", "tausend") => (Mil, false),
                ("de", "million" | "millionen") => (Millon, false),
                ("de", "milliarde" | "milliarden") => (Millardo, false),
                ("de", "billion" | "billionen") => (Billon, false),
                ("en", "thousand") => (Mil, false),
                ("en", "mn" | "mil" | "million") => (Millon, false),
                ("en", "billion") => (Millardo, false),
                ("en", "trillion") => (Billon, false),
                ("eu", "mila") => (Mil, false),
                ("eu", "milioi") => (Millon, false),
                ("eu", "bilioi") => (Billon, false),
                ("fi", "milj" | "mn") => (Millon, true),
                ("fi", "mrd") => (Millardo, true),
                ("fi", "tuhat" | "tuhatta" | "t") => (Mil, false),
                ("fi", "miljoona" | "miljoonaa") => (Millon, false),
                ("fi", "miljardi" | "miljardia") => (Millardo, false),
                _ => return None,
            }
        }
    };
    let (mut cual, sola) = m;
    // «2 mil millones».
    if cual == Mil && t.len() == 3 && espacio(c, j) {
        if let Some((Millon, fin, _)) = magnitud(codigo, c, j + 1).filter(|_| cifras(c, j + 1) == 0) {
            cual = Millardo;
            j = fin;
        }
    }
    if c.get(j) == Some(&'.') && t.chars().count() > 1 && sola {
        j += 1;
    }
    Some((cual, j, sola))
}

/// «Dos coma cinco millones», «mil quinientos millones», «eine Million».
/// Devuelve también si es uno solo.
fn con_magnitud(idioma: &dyn Idioma, e: &Escrito, m: Magnitud) -> Option<String> {
    let codigo = idioma.codigo();
    let lengua = &codigo[..2];
    let (v, dec) = exacto(e)?;
    // Escala larga: no hay palabra para mil millones.
    let larga = matches!(lengua, "es" | "gl" | "ca" | "eu") || codigo == "pt-PT";
    if larga && m == Magnitud::Millardo && dec <= 3 {
        let miles = v.checked_mul(10u64.pow(3 - dec))?;
        let nombre = nombre_magnitud(codigo, Magnitud::Millon, miles != 1);
        return Some(format!("{} {nombre}", idioma.cardinal_ante(miles, false)));
    }
    let numero = match e.decimal.filter(|_| dec > 0) {
        Some((d, coma)) => {
            let d = &d[..dec as usize];
            format!("{} {coma} {}", idioma.cardinal(valor(&e.entera)?, false), decimales(idioma, d))
        }
        None => idioma.cardinal_ante(v, lengua == "de" && v == 1),
    };
    // «1,5 million», «1,5 milhão»: singular por debajo de dos en francés y en Brasil.
    let singular = if dec == 0 { v == 1 } else { (lengua == "fr" || codigo == "pt-BR") && valor(&e.entera)? < 2 };
    Some(format!("{numero} {}", nombre_magnitud(codigo, m, !singular)))
}

fn nombre_magnitud(codigo: &str, m: Magnitud, plural: bool) -> &'static str {
    use Magnitud::*;
    let (uno, varios) = match (&codigo[..2], m) {
        ("es", Millon) => ("millón", "millones"),
        ("es", Millardo) => ("mil millones", "mil millones"),
        ("es", Billon) => ("billón", "billones"),
        ("gl", Millon) => ("millón", "millóns"),
        ("gl", Millardo) => ("mil millóns", "mil millóns"),
        ("gl", Billon) => ("billón", "billóns"),
        ("ca", Millon) => ("milió", "milions"),
        ("ca", Millardo) => ("mil milions", "mil milions"),
        ("ca", Billon) => ("bilió", "bilions"),
        ("pt", Millon) => ("milhão", "milhões"),
        ("pt", Millardo) if codigo == "pt-PT" => ("mil milhões", "mil milhões"),
        ("pt", Millardo) => ("bilhão", "bilhões"),
        ("pt", Billon) if codigo == "pt-PT" => ("bilião", "biliões"),
        ("pt", Billon) => ("trilhão", "trilhões"),
        ("it", Millon) => ("milione", "milioni"),
        ("it", Millardo) => ("miliardo", "miliardi"),
        ("it", Billon) => ("bilione", "bilioni"),
        ("fr", Millon) => ("million", "millions"),
        ("fr", Millardo) => ("milliard", "milliards"),
        ("fr", Billon) => ("billion", "billions"),
        ("de", Millon) => ("Million", "Millionen"),
        ("de", Millardo) => ("Milliarde", "Milliarden"),
        ("de", Billon) => ("Billion", "Billionen"),
        ("en", Millon) => ("million", "million"),
        ("en", Millardo) => ("billion", "billion"),
        ("en", Billon) => ("trillion", "trillion"),
        ("eu", Millon) => ("milioi", "milioi"),
        ("eu", Millardo) => ("mila milioi", "mila milioi"),
        ("eu", Billon) => ("bilioi", "bilioi"),
        ("fi", Millon) => ("miljoona", "miljoonaa"),
        ("fi", Millardo) => ("miljardi", "miljardia"),
        ("fi", Billon) => ("biljoona", "biljoonaa"),
        _ => ("", ""),
    };
    if plural {
        varios
    } else {
        uno
    }
}

/// Moneda escrita con un signo compuesto («US$», «R$»): su código y dónde acaba.
fn signo_compuesto(c: &[char], i: usize) -> Option<(&'static str, usize)> {
    const COMPUESTAS: [(&str, &str); 16] = [
        ("US$", "USD"), ("U$S", "USD"), ("U$D", "USD"), ("USD$", "USD"), ("R$", "BRL"), ("CA$", "CAD"), ("CAD$", "CAD"), ("C$", "CAD"), ("AU$", "AUD"),
        ("A$", "AUD"), ("MX$", "MXN"), ("MXN$", "MXN"), ("AR$", "ARS"), ("CL$", "CLP"), ("COL$", "COP"), ("CN¥", "CNY"),
    ];
    let casa = |t: &str| t.chars().enumerate().all(|(k, x)| c.get(i + k) == Some(&x));
    COMPUESTAS.iter().find(|(t, _)| casa(t)).map(|(t, iso)| (*iso, i + t.chars().count()))
}

fn codigo_iso(c: &[char], i: usize) -> Option<(&'static str, usize)> {
    const ISO: [&str; 24] = [
        "EUR", "USD", "GBP", "JPY", "BRL", "MXN", "ARS", "CLP", "COP", "CUP", "UYU", "PEN", "CHF", "CAD", "AUD", "CNY", "SEK", "NOK", "DKK", "PLN",
        "INR", "RUB", "TRY", "BTC",
    ];
    let t: String = c.get(i..i + 3)?.iter().collect();
    let libre = !alfanumerico(c, i + 3) && (i == 0 || !c[i - 1].is_alphabetic());
    ISO.iter().find(|x| **x == t && libre).map(|x| (*x, i + 3))
}

/// ¿Hay en `c[k..]` una palabra que nombra una moneda? «Dólares», «pesos».
fn palabra_moneda(idioma: &dyn Idioma, c: &[char], k: usize) -> Option<(Moneda, usize)> {
    let largo = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
    if !(3..=9).contains(&largo) {
        return None;
    }
    let t: String = c[k..k + largo].iter().collect::<String>().to_lowercase();
    if matches!(&idioma.codigo()[..2], "es" | "gl" | "pt") && matches!(t.as_str(), "peso" | "pesos") {
        return Some((Moneda { signo: None, uno: "peso".into(), varios: "pesos".into(), femenina: false }, k + largo));
    }
    ['€', '$', '£']
        .iter()
        .filter_map(|&s| de_signo(idioma, s))
        .chain(de_codigo(idioma, "USD"))
        .chain(de_codigo(idioma, "BRL"))
        .find(|m| m.uno.to_lowercase() == t || m.varios.to_lowercase() == t)
        .map(|m| (m, k + largo))
}

/// Importes que un número y un signo no explican por sí solos. `None` si no
/// hay nada especial: un número corriente o «5 €» siguen su camino. Con
/// `abrevia` a falso no se interpretan las magnitudes («$2M»), y con `codigos`
/// a falso, tampoco los códigos de moneda («10 USD»).
pub fn dinero(idioma: &dyn Idioma, c: &[char], i: usize, abrevia: bool, codigos: bool) -> Option<(String, usize)> {
    let codigo = idioma.codigo();
    if i > 0 && alfanumerico(c, i - 1) {
        return None;
    }
    // Moneda delante: «$2M», «US$ 20», «EUR 5».
    let mut especial = false;
    let mut moneda = None;
    let mut k = i;
    if es_moneda(c[i]) {
        moneda = de_signo(idioma, c[i]);
        k += 1;
    } else if c[i].is_ascii_uppercase() {
        let (iso, fin) = signo_compuesto(c, i).or_else(|| codigo_iso(c, i).filter(|(iso, _)| codigos && !matches!(*iso, "PEN" | "COP" | "TRY")))?;
        moneda = de_codigo(idioma, iso);
        k = fin;
        especial = true;
    } else if !c[i].is_ascii_digit() {
        return None;
    }
    let delante = k > i;
    if delante && espacio(c, k) {
        k += 1;
    }
    if !es_cifra(c, k) || delante && moneda.is_none() {
        return None;
    }
    let e = escrito(c, k, idioma.palabras());
    if e.partes || e.entera.len() > 1 && e.entera[0] == '0' && e.decimal.is_none() {
        return None;
    }
    // «CAD 2024» es un programa; «CAD 20», dinero.
    if c[i] == 'C' && c.get(i + 1) == Some(&'A') && !e.millares && e.decimal.is_none() && valor(&e.entera).is_some_and(|v| (1990..2050).contains(&v)) {
        return None;
    }
    let mut fin = e.fin;
    // Magnitud.
    let mut mag = None;
    let salta = fin + espacio(c, fin) as usize;
    if let Some((m, j, sola)) = magnitud(codigo, c, salta) {
        let corta = !["mil", "mila", "mille", "tausend", "thousand", "tuhat", "tuhatta"].contains(&c[salta..j].iter().collect::<String>().to_lowercase().as_str()) && j - salta < 5;
        if !alfanumerico(c, j) && (abrevia || !corta) {
            mag = Some((m, sola));
            fin = j;
        }
    }
    // Moneda detrás: «5 M€», «20 USD», «$20 pesos», «2 millones de €».
    let mut despues = fin + espacio(c, fin) as usize;
    if mag.is_some() && despues > fin {
        // «$2 millones de pesos», «5 M d'€».
        let tras = match (c.get(despues), c.get(despues + 1), c.get(despues + 2)) {
            (Some('d'), Some('e' | 'i'), Some(' ' | '\u{a0}')) => 3,
            (Some('d'), Some('\'' | '’'), _) => 2,
            _ => 0,
        };
        let sigue = despues + tras;
        if tras > 0 && (c.get(sigue).is_some_and(|&x| es_moneda(x)) || delante && palabra_moneda(idioma, c, sigue).is_some()) {
            despues = sigue;
        }
    }
    let detras = if let Some(&s) = c.get(despues).filter(|&&s| es_moneda(s)) {
        // «5 €» corriente: que lo diga el camino de siempre.
        de_signo(idioma, s).filter(|_| mag.is_some() && !delante).map(|m| (m, despues + 1))
    } else if let Some((iso, j)) = signo_compuesto(c, despues).or_else(|| codigo_iso(c, despues).filter(|_| codigos)) {
        especial = true;
        de_codigo(idioma, iso).map(|m| (m, j))
    } else if delante && despues > fin {
        palabra_moneda(idioma, c, despues).inspect(|_| especial = true)
    } else {
        None
    };
    if let Some((m, j)) = detras {
        moneda = Some(m);
        fin = j;
    }
    match (mag, moneda) {
        (Some((Magnitud::Mil, _)), Some(m)) => {
            // «$3.5K» son tres mil quinientos dólares.
            let (v, dec) = exacto(&e)?;
            if dec > 3 {
                return None;
            }
            Some((importe(idioma, &m, v.checked_mul(10u64.pow(3 - dec))?, None)?, fin))
        }
        (Some((mg, _)), Some(m)) => {
            let nombre = nexos(codigo).de(&m.varios);
            Some((format!("{} {nombre}", con_magnitud(idioma, &e, mg)?), fin))
        }
        // «15 mill. de euros», «3 Mrd. Menschen».
        (Some((Magnitud::Mil, true)), None) => {
            let (v, dec) = exacto(&e)?;
            Some((idioma.cardinal_ante(v.checked_mul(10u64.checked_pow(3u32.checked_sub(dec)?)?)?, false), fin))
        }
        (Some((mg, true)), None) => Some((con_magnitud(idioma, &e, mg)?, fin)),
        (None, Some(m)) if especial => {
            let cent = match e.decimal {
                None => None,
                Some((d, _)) if d.len() == 1 => Some(d[0].to_digit(10)? * 10),
                Some((d, _)) if d.len() == 2 => Some(valor(d)? as u32),
                Some(_) => return None,
            };
            Some((importe(idioma, &m, valor(&e.entera)?, cent)?, fin))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Teléfonos y tarjetas
// ---------------------------------------------------------------------------

/// Si en `c[i]` empieza un teléfono o un número de tarjeta, devuelve sus
/// grupos de cifras (principio y fin de cada uno) y dónde sigue el texto.
pub fn telefono(codigo: &str, c: &[char], i: usize) -> Option<(Vec<(usize, usize)>, usize)> {
    let abre = c[i] == '(';
    if !abre && !c[i].is_ascii_digit() || i > 0 && (c[i - 1].is_alphanumeric() || matches!(c[i - 1], '-' | '.' | ',' | '/' | ':')) {
        return None;
    }
    // «(555) 555-5555» tras otra cifra no empieza aquí.
    if i > 1 && c[i - 1] == ' ' && c[i - 2].is_ascii_digit() {
        return None;
    }
    let mut g: Vec<(usize, usize)> = Vec::new();
    let mut signos: Vec<char> = Vec::new();
    let mut k = i + abre as usize;
    loop {
        let fin = k + cifras(c, k);
        if fin == k {
            return None;
        }
        g.push((k, fin));
        k = fin;
        if abre && g.len() == 1 {
            if c.get(k) != Some(&')') {
                return None;
            }
            k += 1;
            signos.push(')');
            k += matches!(c.get(k), Some(' ' | '-' | '\u{a0}')) as usize;
            continue;
        }
        match c.get(k) {
            Some(&s @ (' ' | '-' | '.' | '\u{a0}' | '/')) if es_cifra(c, k + 1) => {
                signos.push(if s == '\u{a0}' { ' ' } else { s });
                k += 1;
            }
            // «+1 (555) 555-5555».
            Some(' ') if c.get(k + 1) == Some(&'(') && g.len() == 1 && i > 0 && c[i - 1] == '+' => {
                let n = cifras(c, k + 2);
                if n == 0 || c.get(k + 2 + n) != Some(&')') {
                    return None;
                }
                g.push((k + 2, k + 2 + n));
                signos.push(' ');
                signos.push(' ');
                k += 3 + n;
                k += matches!(c.get(k), Some(' ' | '-')) as usize;
            }
            _ => break,
        }
    }
    if alfanumerico(c, k) || c.get(k) == Some(&':') || g.len() < 2 {
        return None;
    }
    let l: Vec<usize> = g.iter().map(|(a, b)| b - a).collect();
    let total: usize = l.iter().sum();
    let todos = |s: char| signos.iter().all(|&x| x == s);
    let ingles = codigo.starts_with("en") || codigo == "es-US";
    let cifra = |k: usize| c[g[k].0];
    let numero = |k: usize| valor(&c[g[k].0..g[k].1]).unwrap_or(0);
    let es = if abre {
        (2..=4).contains(&l[0]) && (8..=12).contains(&total) && l[1..].iter().any(|&n| n >= 3)
    } else if i > 0 && c[i - 1] == '+' {
        (8..=15).contains(&total) && (l.iter().any(|&n| n > 3) || matches!(&codigo[..2], "en" | "de" | "fi"))
    } else {
        let conocido = match l.as_slice() {
            [3, 3, 4] => todos('-') || todos('.') || ingles && todos(' '),
            [1, 3, 3, 4] => matches!(cifra(0), '0' | '1') && !signos.contains(&'/'),
            // «555-1200», pero no «250-1000», que es un tramo.
            [3, 4] if ingles => todos('-') && numero(0) >= 200 && !(numero(0) % 50 == 0 && numero(1) % 50 == 0),
            [3, 2, 4] if ingles => todos('-'),
            [4 | 5, 4] if codigo.starts_with("pt") => {
                todos('-') && cifra(0) > '1' && !(2000..=2100).contains(&numero(0)) && !(numero(0) % 100 == 0 && numero(1) % 100 == 0)
            }
            [2, 4, 4] if codigo.starts_with("es") => todos(' ') || todos('-'),
            [4, 4, 4, 4] => todos(' ') || todos('-'),
            _ => false,
        };
        // «030 12345678», «040/1234567»; no «01.02.2024» ni los pares franceses.
        let con_cero = cifra(0) == '0'
            && l[0] > 1
            && (8..=13).contains(&total)
            && !signos.contains(&'.')
            && !l.iter().all(|&n| n == 2)
            && !matches!(l.as_slice(), [2, 2, 4]);
        conocido || con_cero
    };
    es.then_some((g, k))
}

// ---------------------------------------------------------------------------
// Fechas con el nombre del mes
// ---------------------------------------------------------------------------

/// Nombre de cada mes y sus abreviaturas corrientes, en minúsculas.
fn meses(codigo: &str) -> [&'static str; 12] {
    match &codigo[..2] {
        "es" => ["enero ene", "febrero feb", "marzo mar", "abril abr", "mayo may", "junio jun", "julio jul", "agosto ago", "septiembre setiembre sep sept", "octubre oct", "noviembre nov", "diciembre dic"],
        "gl" => ["xaneiro xan", "febreiro feb", "marzo mar", "abril abr", "maio mai", "xuño xuñ", "xullo xul", "agosto ago", "setembro set sep", "outubro out", "novembro nov", "decembro dec"],
        "pt" => ["janeiro jan", "fevereiro fev", "março mar", "abril abr", "maio mai", "junho jun", "julho jul", "agosto ago", "setembro set", "outubro out", "novembro nov", "dezembro dez"],
        "ca" => ["gener gen", "febrer febr feb", "març mar", "abril abr", "maig mai", "juny jun", "juliol jul", "agost ag ago", "setembre set", "octubre oct", "novembre nov", "desembre des"],
        "fr" => ["janvier janv jan", "février févr fév", "mars", "avril avr", "mai", "juin", "juillet juil", "août", "septembre sept", "octobre oct", "novembre nov", "décembre déc"],
        "it" => ["gennaio gen", "febbraio feb", "marzo mar", "aprile apr", "maggio mag", "giugno giu", "luglio lug", "agosto ago", "settembre sett set", "ottobre ott", "novembre nov", "dicembre dic"],
        "de" => ["januar jan jän jänner", "februar feb", "märz mär mrz", "april apr", "mai", "juni jun", "juli jul", "august aug", "september sep sept", "oktober okt", "november nov", "dezember dez"],
        "en" => ["january jan", "february feb", "march mar", "april apr", "may", "june jun", "july jul", "august aug", "september sep sept", "october oct", "november nov", "december dec"],
        "eu" => ["urtarrila urt", "otsaila ots", "martxoa mar", "apirila api", "maiatza mai", "ekaina eka", "uztaila uzt", "abuztua abu", "iraila ira", "urria urr", "azaroa aza", "abendua abe"],
        _ => [""; 12],
    }
}

/// ¿Es `w` un mes escrito entero?
pub fn es_mes(idioma: &dyn Idioma, w: &str) -> bool {
    !w.is_empty() && meses(idioma.codigo()).iter().any(|m| m.split(' ').next() == Some(w))
}

/// Días de la semana abreviados: lunes, martes…
fn dias(codigo: &str) -> [&'static str; 7] {
    match &codigo[..2] {
        "es" => ["lunes lun", "martes mar", "miércoles mié mie", "jueves jue", "viernes vie", "sábado sáb sab", "domingo dom"],
        "gl" => ["luns lun", "martes mar", "mércores mér mer", "xoves xov", "venres ven", "sábado sáb", "domingo dom"],
        "pt" => ["segunda seg", "terça ter", "quarta qua", "quinta qui", "sexta sex", "sábado sáb", "domingo dom"],
        "ca" => ["dilluns dl", "dimarts dt", "dimecres dc", "dijous dj", "divendres dv", "dissabte ds", "diumenge dg"],
        "fr" => ["lundi lun", "mardi mar", "mercredi mer", "jeudi jeu", "vendredi ven", "samedi sam", "dimanche dim"],
        "it" => ["lunedì lun", "martedì mar", "mercoledì mer", "giovedì gio", "venerdì ven", "sabato sab", "domenica dom"],
        "de" => ["montag mo", "dienstag di", "mittwoch mi", "donnerstag do", "freitag fr", "samstag sa", "sonntag so"],
        "en" => ["monday mon", "tuesday tue tues", "wednesday wed", "thursday thu thur thurs", "friday fri", "saturday sat", "sunday sun"],
        "eu" => ["astelehena al", "asteartea ar", "asteazkena az", "osteguna og", "ostirala or", "larunbata lr", "igandea ig"],
        "fi" => ["maanantai ma", "tiistai ti", "keskiviikko ke", "torstai to", "perjantai pe", "lauantai la", "sunnuntai su"],
        _ => [""; 7],
    }
}

/// Salta los espacios que haya en `k`.
fn salta(c: &[char], mut k: usize) -> usize {
    while espacio(c, k) {
        k += 1;
    }
    k
}

/// Día de la semana escrito en `c[k..]`: cuál, si está abreviado y dónde acaba.
fn dia_semana(codigo: &str, c: &[char], k: usize) -> Option<(usize, bool, usize)> {
    if k > 0 && alfanumerico(c, k - 1) || matches!(&codigo[..2], "en" | "de") && !c.get(k)?.is_uppercase() {
        return None;
    }
    en_lista(c, k, &dias(codigo)).filter(|x| !alfanumerico(c, x.2) && !matches!(c.get(x.2), Some('\'' | '’')))
}

/// Palabras que unen dos días («lun. a vie.», «Sa. und So.»).
fn une_dias(codigo: &str, w: &str) -> bool {
    match &codigo[..2] {
        "es" => matches!(w, "a" | "al" | "y" | "e" | "o" | "hasta"),
        "gl" => matches!(w, "a" | "ao" | "e" | "ou" | "ata"),
        "pt" => matches!(w, "a" | "ao" | "e" | "ou" | "até"),
        "ca" => matches!(w, "a" | "al" | "i" | "o" | "fins"),
        "fr" => matches!(w, "à" | "au" | "et" | "ou"),
        "it" => matches!(w, "a" | "al" | "e" | "o"),
        "de" => matches!(w, "bis" | "und" | "oder"),
        "en" => matches!(w, "to" | "and" | "or" | "thru" | "through"),
        "eu" => matches!(w, "eta" | "edo"),
        "fi" => matches!(w, "ja" | "tai"),
        _ => false,
    }
}

/// ¿Hay delante de `c[i]` otro día unido a este: «lun, mié», «Sa. und So.»?
fn tras_otro_dia(codigo: &str, c: &[char], i: usize) -> bool {
    let atras = |mut k: usize| {
        while k > 0 && espacio(c, k - 1) {
            k -= 1;
        }
        k
    };
    let palabra = |fin: usize| fin - c[..fin].iter().rev().take_while(|x| x.is_alphabetic()).count();
    let mut k = atras(i);
    if k == 0 {
        return false;
    }
    if matches!(c[k - 1], ',' | '&' | '+' | '/' | '-' | '–') {
        k = atras(k - 1);
    } else {
        let ini = palabra(k);
        if ini == 0 || !espacio(c, ini - 1) || !une_dias(codigo, &c[ini..k].iter().collect::<String>()) {
            return false;
        }
        k = atras(ini);
    }
    k -= (k > 0 && c[k - 1] == '.') as usize;
    let ini = palabra(k);
    ini < k && dia_semana(codigo, c, ini).is_some_and(|x| x.2 >= k)
}

/// «Lunes a viernes», «Montag bis Freitag», «astelehenetik ostiralera».
fn tramo_de_dias(codigo: &str, a: usize, b: usize, previa: &str) -> String {
    let lista = dias(codigo);
    let (x, y) = (lista[a].split(' ').next().unwrap_or_default(), lista[b].split(' ').next().unwrap_or_default());
    match &codigo[..2] {
        "de" => format!("{x} bis {y}"),
        "en" if codigo == "en-GB" => format!("{x} to {y}"),
        "en" => format!("{x} through {y}"),
        "fr" if previa == "du" => format!("{x} au {y}"),
        "fr" => format!("du {x} au {y}"),
        "it" if matches!(previa, "da" | "dal") => format!("{x} a {y}"),
        "it" => format!("da {x} a {y}"),
        "eu" => {
            const DESDE: [&str; 7] = ["astelehenetik", "asteartetik", "asteazkenetik", "ostegunetik", "ostiraletik", "larunbatetik", "igandetik"];
            const HASTA: [&str; 7] = ["astelehenera", "asteartera", "asteazkenera", "ostegunera", "ostiralera", "larunbatera", "igandera"];
            format!("{} {}", DESDE[a], HASTA[b])
        }
        "fi" => {
            const DESDE: [&str; 7] = ["maanantaista", "tiistaista", "keskiviikosta", "torstaista", "perjantaista", "lauantaista", "sunnuntaista"];
            const HASTA: [&str; 7] = ["maanantaihin", "tiistaihin", "keskiviikkoon", "torstaihin", "perjantaihin", "lauantaihin", "sunnuntaihin"];
            format!("{} {}", DESDE[a], HASTA[b])
        }
        _ => format!("{x} a {y}"),
    }
}

/// Días de una letra, como en los horarios: «L-V 9:00-14:00», «M-F 9-5».
fn dias_de_una_letra(codigo: &str, c: &[char], i: usize) -> Option<(usize, usize, usize)> {
    let letras: &[char] = match &codigo[..2] {
        "es" | "gl" => &['L', 'M', 'X', 'J', 'V', 'S', 'D'],
        "en" => &['M', '\0', '\0', '\0', 'F'],
        _ => return None,
    };
    let dia = |k: usize| letras.iter().position(|x| Some(x) == c.get(k)).filter(|_| !alfanumerico(c, k + 1));
    let a = dia(i)?;
    let k = if matches!(c.get(i + 1), Some('-' | '–')) {
        i + 2
    } else if codigo.starts_with("es") && c.get(i + 1..i + 4) == Some(&[' ', 'a', ' '][..]) {
        i + 4
    } else {
        return None;
    };
    let b = dia(k).filter(|&b| b > a)?;
    // Detrás tiene que venir una hora.
    let h = salta(c, k + 1 + matches!(c.get(k + 1), Some(':' | ',' | '.')) as usize);
    let h = if c.get(h..h + 3) == Some(&['d', 'e', ' '][..]) { h + 3 } else { h };
    ((i == 0 || !alfanumerico(c, i - 1) && !matches!(c[i - 1], '-' | '/' | '.')) && es_cifra(c, h)).then_some((a, b, k + 1))
}

/// Días de la semana abreviados que van juntos: «lun-vie», «Mo. bis Fr.»,
/// «Sat & Sun», «lun, mié y vie». Sueltos no se tocan, porque muchos son también
/// otra palabra. Devuelve lo que se dice (el tramo entero si lo une un guion, o
/// solo este día) y dónde sigue el texto.
pub fn dias_juntos(idioma: &dyn Idioma, c: &[char], i: usize) -> Option<(String, usize)> {
    let codigo = idioma.codigo();
    if let Some((a, b, fin)) = dias_de_una_letra(codigo, c, i) {
        return Some((tramo_de_dias(codigo, a, b, &anterior(c, i)), fin));
    }
    let (a, corta, fin) = dia_semana(codigo, c, i)?;
    // El punto de «de lun. a vie.» cierra también la frase.
    let cerrar = |fin: usize| fin - (c[fin - 1] == '.' && c.get(salta(c, fin)).is_none_or(|x| x.is_uppercase()) && !codigo.starts_with("de")) as usize;
    let k = salta(c, fin);
    let signo = c.get(k).copied();
    if matches!(signo, Some('-' | '–')) && espacio(c, fin) == espacio(c, k + 1) {
        if let Some((b, _, f)) = dia_semana(codigo, c, salta(c, k + 1)).filter(|x| corta || x.1) {
            return Some((tramo_de_dias(codigo, a, b, &anterior(c, i)), cerrar(f)));
        }
    }
    if !corta {
        return None;
    }
    let sigue = if matches!(signo, Some(',' | '&' | '+' | '/')) {
        salta(c, k + 1)
    } else {
        let largo = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
        if k > fin && largo > 0 && espacio(c, k + largo) && une_dias(codigo, &c[k..k + largo].iter().collect::<String>()) { salta(c, k + largo) } else { c.len() }
    };
    let junto = dia_semana(codigo, c, sigue).is_some() || tras_otro_dia(codigo, c, i);
    junto.then(|| (dias(codigo)[a].split(' ').next().unwrap_or_default().to_string(), cerrar(fin)))
}

/// ¿Va el número `c[k..]` detrás de un día («Mon-Fri 9-5», «L-V: 9-14»)?
fn tras_dia(codigo: &str, c: &[char], k: usize) -> bool {
    let mut k = k;
    while k > 0 && (espacio(c, k - 1) || matches!(c[k - 1], ':' | ',' | '.')) {
        k -= 1;
    }
    let ini = k - c[..k].iter().rev().take_while(|x| x.is_alphabetic()).count();
    ini < k && (dia_semana(codigo, c, ini).is_some() || k == ini + 1 && ini > 1 && dias_de_una_letra(codigo, c, ini - 2).is_some())
}

/// ¿Está el guion `c[i]` entre dos horas inglesas: «9 AM-5 PM»?
pub fn tras_am_pm(c: &[char], i: usize) -> bool {
    if !es_cifra(c, salta(c, i + 1)) {
        return false;
    }
    let antes: String = c[i.saturating_sub(8)..i].iter().filter(|x| !matches!(x, '.' | ' ' | '\u{a0}' | '\u{202f}')).collect::<String>().to_lowercase();
    antes.strip_suffix("am").or_else(|| antes.strip_suffix("pm")).is_some_and(|x| x.ends_with(|y: char| y.is_ascii_digit()))
}

/// «9:00-14:00»: de las nueve a las catorce. Devuelve cómo se dice y dónde
/// acaba, o `None` si basta con leer las dos horas y el guion.
pub fn tramo_de_horas(idioma: &dyn Idioma, c: &[char], i: usize) -> Option<(String, usize)> {
    let codigo = idioma.codigo();
    let hora = |k: usize| {
        let n = cifras(c, k);
        let h = valor(&c[k..k + n]).filter(|h| (1..=2).contains(&n) && *h <= 24)? as u32;
        let m = valor(c.get(k + n + 1..k + n + 3)?).filter(|m| c[k + n] == ':' && cifras(c, k + n + 1) == 2 && *m < 60)? as u32;
        Some((h, m, k + n + 3))
    };
    let (h1, m1, k) = hora(i)?;
    let k = salta(c, k);
    if !matches!(c.get(k), Some('-' | '–' | '—')) {
        return None;
    }
    let (h2, m2, mut fin) = hora(salta(c, k + 1))?;
    if alfanumerico(c, fin) || matches!(c.get(fin), Some(':' | '.' | ',' | '-' | '–')) && es_cifra(c, fin + 1) {
        return None;
    }
    let previa = anterior(c, i);
    let en_punto = m1 == 0 && m2 == 0;
    let dicha = |h, m| idioma.hora(h, m, None);
    let (a, b) = (dicha(h1, m1), dicha(h2, m2));
    let entre = matches!(previa.as_str(), "entre" | "tra" | "fra");
    let ya = matches!(previa.as_str(), "de" | "desde" | "del" | "da" | "das" | "dalle" | "des");
    let t = match &codigo[..2] {
        "es" | "ca" | "fr" if entre => format!("{a} {} {b}", nexos(codigo).y),
        "es" | "ca" => format!("{}{a} a {b}", if ya { "" } else { "de " }),
        "fr" => format!("{}{a} à {b}", if ya { "" } else if h1 == 11 { "d'" } else { "de " }),
        // «Das nove ás catorce», «da unha ás dúas».
        "gl" if entre => format!("{a} e {b}"),
        "gl" => {
            let ultima = b.strip_prefix("as ").map(|x| format!("ás {x}")).or_else(|| b.strip_prefix("a ").map(|x| format!("á {x}")))?;
            format!("{}{a} {ultima}", if ya { "" } else { "d" })
        }
        "pt" => {
            let ini = if en_punto { a.trim_end_matches(" horas").trim_end_matches(" hora") } else { a.as_str() };
            if entre {
                format!("{ini} e {b}")
            } else {
                format!("{}{ini} {} {b}", if ya { "" } else if h1 == 1 { "da " } else { "das " }, if h2 == 1 { "à" } else { "às" })
            }
        }
        "it" => {
            let (a, b) = (a.trim_end_matches(" in punto"), b.trim_end_matches(" in punto"));
            if entre {
                format!("{a} e {b}")
            } else {
                format!("{}{a} {}{b}", if ya { "" } else if h1 == 1 { "dall'" } else { "dalle " }, if h2 == 1 { "all'" } else { "alle " })
            }
        }
        "eu" if en_punto => {
            let raiz = |h: u32| match h {
                1 => "ordu bat".to_string(),
                2 => "ordu biet".to_string(),
                _ => {
                    let n = idioma.cardinal(h as u64, false);
                    let r = if n.ends_with('r') || matches!(n.as_str(), "hiru" | "lau" | "hamahiru" | "hamalau") { "r" } else { "" };
                    format!("{}{r}et", n.strip_suffix('a').unwrap_or(&n))
                }
            };
            format!("{} {}", if h1 == 1 { "ordu batetik".to_string() } else { raiz(h1) + "atik" }, if h2 == 1 { "ordu batera".to_string() } else { raiz(h2) + "ara" })
        }
        "fi" if en_punto => crate::idiomas::fi::tramo_de_horas(h1, h2),
        _ => return None,
    };
    // «9:00-14:00 h»: ya está dicho.
    let k = salta(c, fin);
    let tras: String = c[k.min(c.len())..].iter().take(4).take_while(|x| x.is_alphabetic()).collect::<String>().to_lowercase();
    if matches!(tras.as_str(), "h" | "hs" | "hrs" | "horas" | "hores" | "ore" | "heures") {
        fin = k + tras.chars().count();
    }
    Some((t, fin))
}

/// Coordenadas: «40° 26′ 46″ N», «3°42'13.7"W», «N 40° 26.767'».
pub fn coordenada(idioma: &dyn Idioma, c: &[char], i: usize) -> Option<(String, usize)> {
    let codigo = idioma.codigo();
    #[rustfmt::skip]
    let (grado, grados, rumbos) = match &codigo[..2] {
        "es" => ("grado", "grados", ["norte", "sur", "este", "oeste"]),
        "gl" => ("grao", "graos", ["norte", "sur", "leste", "oeste"]),
        "pt" => ("grau", "graus", ["norte", "sul", "leste", "oeste"]),
        "ca" => ("grau", "graus", ["nord", "sud", "est", "oest"]),
        "it" => ("grado", "gradi", ["nord", "sud", "est", "ovest"]),
        "fr" => ("degré", "degrés", ["nord", "sud", "est", "ouest"]),
        "de" => ("Grad", "Grad", ["Nord", "Süd", "Ost", "West"]),
        "en" => ("degree", "degrees", ["north", "south", "east", "west"]),
        "eu" => ("gradu", "gradu", ["ipar", "hego", "ekialde", "mendebalde"]),
        "fi" => ("aste", "astetta", ["pohjoista", "etelää", "itää", "länttä"]),
        _ => return None,
    };
    // Un número con decimales, y dónde acaba.
    let leer = |k: usize, max: usize| -> Option<(u64, String, usize)> {
        let n = cifras(c, k);
        let v = valor(&c[k..k + n]).filter(|_| (1..=max).contains(&n))?;
        let mut fin = k + n;
        let mut dec = String::new();
        if matches!(c.get(fin), Some('.' | ',')) && es_cifra(c, fin + 1) {
            let m = cifras(c, fin + 1);
            dec = format!(" {} {}", idioma.palabras().decimal_dicho, decimales(idioma, &c[fin + 1..fin + 1 + m]));
            fin += 1 + m;
        }
        Some((v, dec, fin))
    };
    let parte = |(v, dec): (u64, &str), uno: &str, varios: &str, fem: bool| {
        let nombre = if v == 1 && dec.is_empty() { uno } else { varios };
        let n = if dec.is_empty() { idioma.cardinal_con(v, fem, nombre, "") } else { idioma.cardinal(v, false) };
        format!("{n}{dec} {nombre}")
    };
    let (g, dec, k) = leer(i, 3).filter(|x| x.0 <= 360)?;
    if !matches!(c.get(k), Some('°' | 'º' | '˚')) {
        return None;
    }
    let mut dicho = parte((g, &dec), grado, grados, false);
    let mut fin = k + 1;
    let mut preciso = !dec.is_empty();
    if let Some((m, dm, k)) = leer(salta(c, fin), 2).filter(|x| x.0 < 60 && matches!(c.get(x.2), Some('′' | '\'' | '’' | '´'))) {
        let (uno, fem) = unidades::nombre(codigo, "min", false)?;
        dicho = format!("{dicho} {}", parte((m, &dm), uno, unidades::nombre(codigo, "min", true)?.0, fem));
        fin = k + 1;
        preciso = true;
        if let Some((s, ds, k)) = leer(salta(c, fin), 2).filter(|x| x.0 < 60 && matches!(c.get(x.2), Some('″' | '"' | '”' | '\'' | '′'))) {
            let (uno, fem) = unidades::nombre(codigo, "s", false)?;
            dicho = format!("{dicho} {}", parte((s, &ds), uno, unidades::nombre(codigo, "s", true)?.0, fem));
            fin = k + 1 + matches!(c.get(k + 1), Some('\'' | '′')) as usize;
        }
    }
    let r = salta(c, fin);
    let rumbo = match c.get(r) {
        Some('N') => Some(0),
        Some('S') => Some(1),
        Some('E') => Some(2),
        Some('O') if codigo.starts_with("de") => Some(2),
        Some('W' | 'O') => Some(3),
        _ => None,
    };
    if let Some(n) = rumbo.filter(|_| preciso && !alfanumerico(c, r + 1)) {
        dicho = format!("{dicho} {}", rumbos[n]);
        fin = r + 1;
    }
    // Unos grados sin minutos ni rumbo los lee el camino de siempre.
    (preciso && fin > k + 1).then_some((dicho, fin))
}

/// Busca la palabra que hay en `c[k..]` en una de las listas anteriores:
/// su posición, si está abreviada y dónde acaba (con el punto de abreviatura).
fn en_lista(c: &[char], k: usize, lista: &[&'static str]) -> Option<(usize, bool, usize)> {
    let largo = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).count();
    if largo < 2 || largo > 10 {
        return None;
    }
    let t: String = c[k..k + largo].iter().collect::<String>().to_lowercase();
    let n = lista.iter().position(|x| x.split(' ').any(|y| y == t))?;
    let corta = lista[n].split(' ').next() != Some(t.as_str());
    let punto = corta && c.get(k + largo) == Some(&'.');
    Some((n, corta, k + largo + punto as usize))
}

/// ¿Son también otra palabra? «3 set», «diez», «el mar».
fn dudosa(t: &[char]) -> bool {
    matches!(t, ['s', 'e', 't'] | ['m', 'a', 'r'] | ['d', 'e', 's'] | ['d', 'e', 'z'] | ['o', 'u', 't'] | ['m', 'a', 'g'])
}

/// Año de cuatro cifras en `c[k..]` y dónde acaba.
fn anio(c: &[char], k: usize) -> Option<(u32, usize)> {
    let fin = k + 4;
    let sigue = alfanumerico(c, fin) || matches!(c.get(fin), Some(':' | '.' | ',')) && es_cifra(c, fin + 1);
    if cifras(c, k) != 4 || sigue {
        return None;
    }
    valor(&c[k..fin]).filter(|a| (1000..3000).contains(a)).map(|a| (a as u32, fin))
}

/// Fecha con el mes en letras que no se lee bien palabra por palabra:
/// «23 dic 2024» (veintitrés de diciembre de dos mil veinticuatro), «1 gennaio»
/// (primo gennaio), «May 5» (May fifth), «dic 2024», «lun 23 dic». Con
/// `abrevia` a falso los meses abreviados se dejan como están.
pub fn fecha(idioma: &dyn Idioma, c: &[char], i: usize, abrevia: bool) -> Option<(String, usize)> {
    if i > 0 && (c[i - 1].is_alphanumeric() || matches!(c[i - 1], '/' | '-' | '.' | ',' | ':' | '\'' | '’')) {
        return None;
    }
    if c[i].is_ascii_digit() {
        dia_y_mes(idioma, c, i, abrevia)
    } else {
        mes_y_dia(idioma, c, i, abrevia)
    }
}

/// «23 dic 2024», «23-dic-24», «1 de janeiro».
fn dia_y_mes(idioma: &dyn Idioma, c: &[char], i: usize, abrevia: bool) -> Option<(String, usize)> {
    let codigo = idioma.codigo();
    let n = cifras(c, i);
    let sep = *c.get(i + n)?;
    if n > 2 || !espacio(c, i + n) && !matches!(sep, '-' | '/') || !c.get(i + n + 1)?.is_alphabetic() {
        return None;
    }
    let dia = valor(&c[i..i + n])? as u32;
    if !(1..=31).contains(&dia) {
        return None;
    }
    let mut k = i + n + 1;
    // «1 de enero» solo cambia donde el día uno es «primero».
    let con_de = dia == 1 && c.get(k..k + 3) == Some(&['d', 'e', ' ']);
    if con_de {
        k += 3;
    }
    let lista = meses(codigo);
    let (mes, corta, fin) = en_lista(c, k, &lista)?;
    if matches!(&codigo[..2], "en" | "de") && !c[k].is_uppercase() || alfanumerico(c, fin) || corta && !abrevia {
        return None;
    }
    if codigo.starts_with("en") && mes == 4 && !may_es_mes(c, i, fin) {
        return None;
    }
    let sola = idioma.fecha(dia, mes as u32 + 1, None)?;
    if con_de {
        let igual = sola == format!("{} de {}", idioma.cardinal(1, false), lista[mes].split(' ').next()?);
        return (!corta && !igual).then_some((sola, fin));
    }
    if codigo.starts_with("en") {
        // «The 5 May»: ya lleva el artículo.
        let t = if anterior(c, i) == "the" { sola.strip_prefix("the ").unwrap_or(&sola).to_string() } else { sola };
        return Some((t, fin));
    }
    // Año detrás, con el mismo signo.
    let mut a = None;
    if c.get(fin) == Some(&sep) || espacio(c, fin) {
        a = anio(c, fin + 1);
        if a.is_none() && !espacio(c, fin) && cifras(c, fin + 1) == 2 && !alfanumerico(c, fin + 3) {
            let v = valor(&c[fin + 1..fin + 3])? as u32;
            a = Some((if v < 50 { 2000 + v } else { 1900 + v }, fin + 3));
        }
    }
    // «3 set» son tres sets; «5 mar» puede ser cualquier cosa: hace falta el año.
    if corta && a.is_none() && espacio(c, i + n) && dudosa(&c[k..fin]) {
        return None;
    }
    let t = idioma.fecha(dia, mes as u32 + 1, a.map(|x| x.0))?;
    Some((crate::romanos::declinar_fecha(idioma, t, dia, c, i), a.map_or(fin, |x| x.1)))
}

/// «On 20 May», «20 May 2024», pero no «iPhone 20 May Be Thinner».
fn may_es_mes(c: &[char], i: usize, fin: usize) -> bool {
    const VERBOS: &[&str] = &[
        "also", "be", "cause", "change", "come", "contain", "get", "go", "have", "help", "include", "just", "look", "make", "need", "never",
        "not", "now", "only", "require", "see", "seem", "soon", "still", "take", "use", "vary", "want", "well",
    ];
    const ANTES: &[&str] = &[
        "after", "and", "before", "between", "by", "dated", "for", "from", "of", "on", "or", "since", "the", "this", "through", "till", "to",
        "until",
    ];
    let largo = if espacio(c, fin) { c[fin + 1..].iter().take_while(|x| x.is_alphabetic()).count() } else { 0 };
    if largo == 0 {
        return true;
    }
    let sigue: String = c[fin + 1..fin + 1 + largo].iter().collect::<String>().to_lowercase();
    let previa = anterior(c, i);
    !VERBOS.contains(&sigue.as_str()) && (previa.is_empty() || ANTES.contains(&previa.as_str()) || en_lista(c, i.saturating_sub(previa.len() + 1), &dias("en")).is_some())
}

/// «May 5», «Dec 23, 2024», «dic 2024», «abe 23», «lun 23 dic».
fn mes_y_dia(idioma: &dyn Idioma, c: &[char], i: usize, abrevia: bool) -> Option<(String, usize)> {
    let codigo = idioma.codigo();
    let ingles = codigo.starts_with("en");
    let largo = c[i..].iter().take(11).take_while(|x| x.is_alphabetic()).count();
    if !(2..=10).contains(&largo) || matches!(&codigo[..2], "en" | "de") && !c[i].is_uppercase() {
        return None;
    }
    // Detrás de la palabra tiene que venir un número, o al menos otro nombre.
    let mut k = i + largo;
    k += matches!(c.get(k), Some('.' | ',')) as usize;
    if !espacio(c, k) || !alfanumerico(c, k + 1) {
        return None;
    }
    let sigue = k + 1;
    let n = cifras(c, sigue);
    if n == 0 && largo > 5 {
        return None;
    }
    let lista = meses(codigo);
    let dia = if (1..=2).contains(&n) { valor(&c[sigue..sigue + n]).filter(|d| (1..=31).contains(d)) } else { None };
    // Día de la semana abreviado, si detrás viene de verdad una fecha.
    if let Some((d, true, fin)) = en_lista(c, i, &dias(codigo)).filter(|_| abrevia) {
        // En finés el mes lo dice «kuuta»: «ti 5. maaliskuuta».
        let fines = |k: usize| codigo.starts_with("fi") && c[k..].iter().take_while(|x| x.is_alphabetic()).collect::<String>().ends_with("kuuta");
        let con_mes = |k: usize| en_lista(c, k, &lista).or_else(|| fines(k).then_some((0, false, k))).filter(|x| fines(k) || !alfanumerico(c, x.2));
        let tras_dia = sigue + n;
        let tras_dia = tras_dia + (c.get(tras_dia) == Some(&'.')) as usize;
        let es_fecha = match dia {
            Some(_) if espacio(c, tras_dia) => con_mes(tras_dia + 1).is_some() || c.get(tras_dia + 1..tras_dia + 4) == Some(&['d', 'e', ' ']) && con_mes(tras_dia + 4).is_some(),
            Some(_) => matches!(c.get(sigue + n), Some('.' | '/' | '-')) && (es_cifra(c, sigue + n + 1) || con_mes(sigue + n + 1).is_some()),
            None => con_mes(sigue).is_some_and(|x| espacio(c, x.2) && es_cifra(c, x.2 + 1)),
        };
        if es_fecha {
            return Some((dias(codigo)[d].split(' ').next()?.to_string(), fin));
        }
    }
    let (mes, corta, fin) = en_lista(c, i, &lista)?;
    if n == 0 || c.get(i + largo) == Some(&',') || corta && !abrevia {
        return None;
    }
    let nombre = lista[mes].split(' ').next()?;
    if let Some((a, tras)) = anio(c, sigue) {
        // En inglés el año lo dice el camino de siempre.
        if ingles {
            return corta.then(|| (nombre.to_string(), fin));
        }
        let de = match &codigo[..2] {
            "es" | "gl" | "pt" | "ca" => "de ",
            _ => "",
        };
        return corta.then(|| (format!("{nombre} {de}{}", anio_dicho(idioma, a)), tras));
    }
    let tras = sigue + n;
    if alfanumerico(c, tras) || matches!(c.get(tras), Some(':' | '.' | ',' | '/' | '-')) && es_cifra(c, tras + 1) {
        return None;
    }
    let dia = dia?;
    if ingles {
        // «In May 5 people…»: el número cuenta personas.
        if anterior(c, i) == "in" {
            return None;
        }
        let the = if codigo == "en-GB" { "the " } else { "" };
        return Some((format!("{nombre} {the}{}", idioma.ordinal(dia, false)?), tras));
    }
    if codigo.starts_with("eu") {
        return idioma.fecha(dia as u32, mes as u32 + 1, None).map(|t| (t, tras));
    }
    (corta && !dudosa(&c[i..i + largo])).then(|| (nombre.to_string(), fin))
}

/// Año en letras: el que se diría escrito sin separador.
fn anio_dicho(idioma: &dyn Idioma, a: u32) -> String {
    idioma.cardinal_junto(a as u64, None).unwrap_or_else(|| idioma.cardinal(a as u64, false))
}

/// Palabra que hay justo antes de `c[i]`, en minúsculas.
pub fn anterior(c: &[char], i: usize) -> String {
    let mut k = i;
    while k > 0 && espacio(c, k - 1) {
        k -= 1;
    }
    let fin = k;
    while k > 0 && c[k - 1].is_alphabetic() {
        k -= 1;
    }
    c[k..fin].iter().collect::<String>().to_lowercase()
}

// ---------------------------------------------------------------------------
// Fracciones
// ---------------------------------------------------------------------------

/// Fracción escrita en `c[k..]`, «1/2» o «½»: sus dos partes y dónde acaba.
pub fn quebrado(c: &[char], k: usize) -> Option<(u64, u64, usize)> {
    let una = match c.get(k)? {
        '½' => (1, 2),
        '⅓' => (1, 3),
        '⅔' => (2, 3),
        '¼' => (1, 4),
        '¾' => (3, 4),
        '⅛' => (1, 8),
        '⅜' => (3, 8),
        '⅝' => (5, 8),
        '⅞' => (7, 8),
        _ => (0, 0),
    };
    if una.0 > 0 {
        return Some((una.0, una.1, k + 1));
    }
    let a = k + cifras(c, k);
    let b = a + 1 + cifras(c, a + 1);
    let vale = (1..=2).contains(&(a - k)) && matches!(c.get(a), Some('/' | '⁄')) && (1..=2).contains(&(b - a - 1));
    let sigue = alfanumerico(c, b) || matches!(c.get(b), Some('/' | '-' | '.' | ',' | ':')) && es_cifra(c, b + 1);
    if !vale || sigue || k > 0 && (alfanumerico(c, k - 1) || matches!(c[k - 1], '/' | '.' | ',' | '-')) {
        return None;
    }
    Some((valor(&c[k..a])?, valor(&c[a + 1..b])?, b))
}

/// Una fracción delante de lo que mide: «1/2 taza» (media taza), «3/4 de hora»
/// (tres cuartos de hora). `sigue` es la palabra que viene detrás.
pub fn quebrado_de(codigo: &str, a: u64, b: u64, sigue: &str, femenino: bool) -> Option<String> {
    // La hora catalana por cuartos: «2/4 de 6» son «dos quarts de sis».
    if codigo.starts_with("ca") && (a, b) == (2, 4) && matches!(sigue, "de" | "d") {
        return Some("dos quarts".to_string());
    }
    let k = match (a, b) {
        (1, 2) => return medio(codigo, femenino).filter(|_| !matches!(sigue, "de" | "di" | "d")).map(str::to_string),
        (1, 3) => 0,
        (2, 3) => 1,
        (1, 4) => 2,
        (3, 4) => 3,
        _ => return None,
    };
    if codigo.starts_with("es") && matches!(sigue, "parte" | "partes") {
        return Some(["una tercera", "dos terceras", "una cuarta", "tres cuartas"][k].to_string());
    }
    let t = match &codigo[..2] {
        "es" => ["un tercio", "dos tercios", "un cuarto", "tres cuartos"],
        "gl" => ["un terzo", "dous terzos", "un cuarto", "tres cuartos"],
        "pt" => ["um terço", "dois terços", "um quarto", "três quartos"],
        "ca" => ["un terç", "dos terços", "un quart", "tres quarts"],
        "it" => ["un terzo", "due terzi", "un quarto", "tre quarti"],
        "fr" => ["un tiers", "deux tiers", "un quart", "trois quarts"],
        _ => return None,
    }[k];
    if matches!(sigue, "de" | "di" | "del" | "della" | "du" | "d" | "do" | "da") {
        return Some(t.to_string());
    }
    if matches!(sigue, "parte" | "partes" | "parts" | "parti" | "part") {
        return None;
    }
    // Se queda sin el nombre: «tres cuartos de», «trois quarts d'».
    let de = nexos(codigo).de(sigue);
    Some(format!("{t} {}", de.strip_suffix(sigue)?.trim_end()))
}

fn medio(codigo: &str, femenino: bool) -> Option<&'static str> {
    Some(match (&codigo[..2], femenino) {
        ("es" | "gl", false) => "medio",
        ("es" | "gl", true) => "media",
        ("pt", false) => "meio",
        ("pt", true) => "meia",
        ("ca", false) => "mig",
        ("ca", true) => "mitja",
        ("it", false) => "mezzo",
        ("it", true) => "mezza",
        ("fr", false) => "un demi",
        ("fr", true) => "une demi",
        ("fi", _) => "puoli",
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Signos entre dos números
// ---------------------------------------------------------------------------

/// Cuánto vale el número u hora que empieza en `c[k]` y dónde acaba.
fn cuanto(idioma: &dyn Idioma, c: &[char], k: usize) -> Option<(f64, usize)> {
    let k = k + c.get(k).is_some_and(|&x| es_moneda(x)) as usize;
    if !es_cifra(c, k) {
        return None;
    }
    let a = k + cifras(c, k);
    if c.get(a) == Some(&':') && cifras(c, a + 1) == 2 {
        return Some((valor(&c[k..a])? as f64 * 60.0 + valor(&c[a + 1..a + 3])? as f64, a + 3));
    }
    let e = escrito(c, k, idioma.palabras());
    if e.partes || e.entera.len() > 1 && e.entera[0] == '0' {
        return None;
    }
    let (v, dec) = exacto(&e)?;
    Some((v as f64 / 10f64.powi(dec as i32), e.fin))
}

/// Lo que se dice entre el número `c[ini..fin]` y el que lo sigue, y dónde
/// empieza este: «10-20» → «a», «1920x1080» → «por». `guion` indica que el
/// usuario ya oye los guiones por su nombre.
/// ¿Va detrás de «entre» el número que empieza en `c[ini]`?
fn entre(c: &[char], ini: usize) -> bool {
    let k = if ini > 0 && es_moneda(c[ini - 1]) { ini - 1 } else { ini };
    matches!(anterior(c, k).as_str(), "entre" | "between" | "zwischen" | "tra" | "fra")
}

/// «00:20:48.526»: con décimas de segundo no es una hora del día, sino lo que
/// dura algo: «veinte minutos y cuarenta y ocho coma quinientos veintiséis segundos».
pub fn duracion(idioma: &dyn Idioma, h: u32, m: u32, s: u32, decimas: &[char]) -> Option<String> {
    let parte = |n: u32, u: &str| {
        let (nombre, fem) = unidades::nombre(idioma.codigo(), u, n != 1)?;
        let numero = idioma.cardinal_ante(n as u64, fem);
        // En euskera, «minutu bat».
        Some(if n == 1 && idioma.codigo().starts_with("eu") { format!("{nombre} {numero}") } else { format!("{numero} {nombre}") })
    };
    let mut v = Vec::new();
    if h > 0 {
        v.push(parte(h, "h")?);
    }
    if m > 0 {
        v.push(parte(m, "min")?);
    }
    let segundos = if decimas.iter().all(|&x| x == '0') {
        parte(s, "s")?
    } else {
        let coma = idioma.palabras().decimal_dicho;
        format!("{} {coma} {} {}", idioma.cardinal(s as u64, false), decimales(idioma, decimas), unidades::nombre(idioma.codigo(), "s", true)?.0)
    };
    Some(if v.is_empty() { segundos } else { format!("{} {} {segundos}", v.join(" "), nexos(idioma.codigo()).y) })
}

/// Fecha escrita de corrido en el nombre de un archivo: «IMG_20231205_123456»,
/// «Screenshot_20231205-123456», «20231205T1015». Devuelve día, mes y año.
pub fn fecha_pegada(c: &[char], i: usize) -> Option<(u32, u32, u32)> {
    if cifras(c, i) != 8 || i > 0 && c[i - 1].is_ascii_digit() {
        return None;
    }
    let num = |x: usize, y: usize| valor(&c[i + x..i + y]).unwrap_or(0) as u32;
    let (a, m, d) = (num(0, 4), num(4, 6), num(6, 8));
    let antes = i > 0 && (matches!(c[i - 1], '_' | '-') || c[i - 1].is_alphabetic());
    let tras = match c.get(i + 8) {
        Some('_') => true,
        Some('-') => c.get(i + 9).is_some_and(|x| x.is_alphanumeric()),
        Some('T') => es_cifra(c, i + 9),
        Some(' ') => i == 0 && matches!(c.get(i + 9), Some('-' | '–')) && espacio(c, i + 10),
        _ => false,
    };
    ((antes || tras) && (1970..2100).contains(&a) && (1..=12).contains(&m) && (1..=31).contains(&d)).then_some((d, m, a))
}

/// La hora que va detrás de una de esas fechas: horas, minutos, segundos y
/// dónde acaba.
pub fn hora_pegada(c: &[char], i: usize) -> Option<(u32, u32, Option<u32>, usize)> {
    let n = cifras(c, i);
    let tras_fecha = i >= 9 && matches!(c[i - 1], '_' | '-' | 'T' | ' ') && fecha_pegada(c, i - 9).is_some();
    if !tras_fecha || !matches!(n, 4 | 6 | 9) {
        return None;
    }
    let num = |x: usize| valor(&c[i + x..i + x + 2]).unwrap_or(99) as u32;
    let s = (n > 4).then(|| num(4));
    (num(0) < 24 && num(2) < 60 && s.is_none_or(|s| s < 60)).then_some((num(0), num(2), s, i + n))
}

pub fn entre_numeros(idioma: &dyn Idioma, c: &[char], ini: usize, fin: usize, guion: bool) -> Option<(&'static str, usize)> {
    let antes = espacio(c, fin);
    let k = fin + antes as usize;
    let s = *c.get(k)?;
    let despues = espacio(c, k + 1);
    let j = k + 1 + despues as usize;
    if antes != despues {
        return None;
    }
    let n = nexos(idioma.codigo());
    match s {
        'x' | 'X' | '×' if es_cifra(c, j) && !(fin == ini + 1 && c[ini] == '0') && !n.por.is_empty() => Some((n.por, j)),
        '-' | '–' if !guion && (!n.hasta.is_empty() || entre(c, ini)) => {
            let token = ini == 0 || c[ini - 1].is_whitespace() || matches!(c[ini - 1], '(' | '[' | '«' | '"' | '~' | '≈') || es_moneda(c[ini - 1]);
            if !token {
                return None;
            }
            let (v1, _) = cuanto(idioma, c, ini)?;
            let (v2, f2) = cuanto(idioma, c, j)?;
            // «10-20-30» y «3-4/5» no son tramos.
            let sigue = matches!(c.get(f2), Some('-' | '–' | '/')) && es_cifra(c, f2 + 1);
            // «Entre 10-20 €» es entre diez y veinte.
            // «Mon-Fri 9-5»: de nueve a cinco.
            let horas = v1 <= 24.0 && v2 <= 24.0 && !n.hasta.is_empty() && tras_dia(idioma.codigo(), c, ini);
            ((v2 > v1 || horas) && !sigue).then_some((if entre(c, ini) { n.y } else { n.hasta }, j))
        }
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::idiomas;

    fn letras(t: &str) -> Vec<char> {
        t.chars().collect()
    }

    fn comprobar(f: fn(&dyn Idioma, &[char], usize) -> Option<(String, usize)>, codigo: &str, casos: &[(&str, &str, &str)]) {
        let idioma = idiomas::buscar(codigo).unwrap();
        let mal: Vec<String> = casos
            .iter()
            .filter_map(|(texto, espera, resto)| {
                let c = letras(texto);
                let sale = f(idioma, &c, 0).map(|(t, k)| (t.replace("'v", "").replace("'c", ""), c[k..].iter().collect::<String>()));
                let bien = match &sale {
                    None => espera.is_empty(),
                    Some((t, r)) => t == espera && r == resto,
                };
                (!bien).then(|| format!("  «{texto}»: {sale:?} y no «{espera}» + «{resto}»"))
            })
            .collect();
        assert!(mal.is_empty(), "{codigo}\n{}", mal.join("\n"));
    }

    #[test]
    fn importes() {
        comprobar(|l, c, i| dinero(l, c, i, true, true), "es-ES", &[
            ("$2.5M", "dos punto cinco millones de dólares", ""),
            ("5 M€ más", "cinco millones de euros", " más"),
            ("1 M€", "un millón de euros", ""),
            ("20 K€", "veinte mil euros", ""),
            ("2 millones €", "dos millones de euros", ""),
            ("US$ 20", "veinte dólares", ""),
            ("20 USD", "veinte dólares", ""),
            ("20,50 CHF", "veinte francos suizos con cincuenta centavos", ""),
            ("EUR 1.200", "mil doscientos euros", ""),
            ("15 mill. de euros", "quince millones", " de euros"),
            ("1,5 B€", "mil quinientos millones de euros", ""),
            ("R$ 21", "veintiún reales", ""),
            ("$20 pesos", "veinte pesos", ""),
            ("$2 millones de pesos", "dos millones de pesos", ""),
            ("5 €", "", ""),
            ("5 MB", "", ""),
            ("20", "", ""),
            ("5M", "", ""),
        ]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "es-MX", &[("$2,500.50 pesos", "dos mil quinientos pesos con cincuenta centavos", ""), ("20 USD", "veinte dólares", ""), ("20 MXN", "veinte pesos", ""), ("$2 millones", "dos millones de pesos", "")]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "en-US", &[
            ("$2B", "two billion dollars", ""),
            ("$2.5M", "two point five million dollars", ""),
            ("$2 million dollars", "two million dollars", ""),
            ("$3.5K", "three thousand five hundred dollars", ""),
            ("£20m", "twenty million pounds", ""),
            ("20 USD", "twenty dollars", ""),
            ("C$5", "five Canadian dollars", ""),
        ]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "de-DE", &[("1 Mio. €", "eine Million Euro", ""), ("2,5 Mrd. Euro", "zwei Komma fünf Milliarden", " Euro"), ("5 Tsd. €", "fünf·tausend Euro", "")]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "fr-FR", &[("1,5 M€", "un virgule cinq million d'euros", ""), ("2 Md€", "deux milliards d'euros", ""), ("5 M$", "cinq millions de dollars", "")]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "it-IT", &[("5 mln di euro", "cinque milioni", " di euro"), ("€ 2 milioni", "due milioni di euro", "")]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "pt-BR", &[("R$ 5 mi", "cinco milhões de reais", ""), ("R$ 5,50", "cinco reais e cinquenta centavos", ""), ("R$ 1,5 bilhão", "um vírgula cinco bilhão de reais", "")]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "ca-ES", &[("2 M€", "dos milions d'euros", "")]);
        comprobar(|l, c, i| dinero(l, c, i, true, true), "fi-FI", &[("5 milj. €", "viisi miljoonaa euroa", "")]);
    }

    #[test]
    fn fechas() {
        comprobar(|l, c, i| fecha(l, c, i, true), "es-ES", &[
            ("23 dic 2024", "veintitrés de diciembre de dos mil veinticuatro", ""),
            ("23-dic-24", "veintitrés de diciembre de dos mil veinticuatro", ""),
            ("5 ene", "cinco de enero", ""),
            ("dic 2024", "diciembre de dos mil veinticuatro", ""),
            ("lun 23 dic", "lunes", " 23 dic"),
            ("mar 5 dic", "martes", " 5 dic"),
            ("23 diciembre", "veintitrés de diciembre", ""),
            ("3 mar", "", ""),
            ("5 de mayo", "", ""),
            ("1 de enero", "", ""),
            ("5 días", "", ""),
        ]);
        comprobar(|l, c, i| fecha(l, c, i, true), "es-MX", &[("1 de enero", "primero de enero", "")]);
        comprobar(|l, c, i| fecha(l, c, i, true), "en-US", &[
            ("May 5, 1999", "may fifth", ", 1999"),
            ("5 May 1999", "May fifth", " 1999"),
            ("Dec 23", "december twenty-third", ""),
            ("Dec 2024", "december", " 2024"),
            ("Mon, Dec 23", "monday", ", Dec 23"),
            ("May 500", "", ""),
            ("may 5", "", ""),
        ]);
        comprobar(|l, c, i| fecha(l, c, i, true), "en-GB", &[("May 5", "may the fifth", ""), ("5 May", "the fifth of May", "")]);
        comprobar(|l, c, i| fecha(l, c, i, true), "it-IT", &[("1 gennaio", "primo gennaio", ""), ("3 set", "", "")]);
        comprobar(|l, c, i| fecha(l, c, i, true), "fr-FR", &[("1 janvier 2024", "premier janvier deux mille vingt·quatre", "")]);
        comprobar(|l, c, i| fecha(l, c, i, true), "pt-BR", &[("1 de janeiro", "primeiro de janeiro", ""), ("5 fev 2024", "cinco de fevereiro de dois mil e vinte e quatro", "")]);
        comprobar(|l, c, i| fecha(l, c, i, true), "de-DE", &[("23 Dez 2024", "drei·und·zwanzigster Dezember zwei·tausend vier·und·zwanzig", "")]);
    }

    #[test]
    fn fracciones() {
        assert_eq!(quebrado(&letras("1/2 kg"), 0), Some((1, 2, 3)));
        assert_eq!(quebrado(&letras("½"), 0), Some((1, 2, 1)));
        assert_eq!(quebrado(&letras("1/2/2024"), 0), None);
        assert_eq!(quebrado_de("es-ES", 1, 2, "taza", true).as_deref(), Some("media"));
        assert_eq!(quebrado_de("es-ES", 3, 4, "de", false).as_deref(), Some("tres cuartos"));
        assert_eq!(quebrado_de("fr-FR", 3, 4, "heure", true).as_deref(), Some("trois quarts d'"));
        assert_eq!(quebrado_de("it-IT", 1, 4, "ora", true).as_deref(), Some("un quarto di"));
        assert_eq!(quebrado_de("en-US", 1, 4, "mile", false), None);
    }

    #[test]
    fn telefonos() {
        let es = |codigo: &str, t: &str| telefono(codigo, &letras(t), 0).map(|(g, k)| (g.len(), k == t.chars().count()));
        for t in ["(555) 555-5555", "555-555-5555", "800.555.1234", "555-1234", "555-1200", "555 123 4567"] {
            assert!(es("en-US", t).is_some_and(|x| x.1), "{t}");
        }
        assert_eq!(es("en-US", "1-800-555-1234"), Some((4, true)));
        assert_eq!(es("pt-BR", "(11) 98765-4321"), Some((3, true)));
        assert_eq!(es("pt-BR", "98765-4321"), Some((2, true)));
        assert_eq!(es("de-DE", "030 12345678"), Some((2, true)));
        assert_eq!(es("fi-FI", "040 123 4567"), Some((3, true)));
        assert_eq!(es("es-MX", "55 1234 5678"), Some((3, true)));
        for (l, t) in [("en-US", "100-200"), ("en-US", "2024-12-25"), ("pt-BR", "2019-2024"), ("de-DE", "01.02.2024"), ("fr-FR", "01 23 45 67 89"), ("es-ES", "912 345 678"), ("en-US", "200-1000"), ("pt-BR", "2500-3000"), ("es-ES", "01/02/2024")] {
            assert_eq!(es(l, t), None, "{t}");
        }
    }

    #[test]
    fn signos_entre_numeros() {
        let une = |codigo: &str, t: &str, fin: usize| entre_numeros(idiomas::buscar(codigo).unwrap(), &letras(t), 0, fin, false).map(|x| x.0);
        assert_eq!(une("es-ES", "10-20", 2), Some("a"));
        assert_eq!(une("es-ES", "20-10", 2), None);
        assert_eq!(une("es-ES", "10-20-30", 2), None);
        assert_eq!(une("es-ES", "1,5-2,5", 3), Some("a"));
        assert_eq!(une("es-ES", "10:30-12:00", 5), Some("a"));
        assert_eq!(une("en-US", "1990–1995", 4), Some("to"));
        assert_eq!(une("de-DE", "10 - 20", 2), Some("bis"));
        assert_eq!(une("it-IT", "10-20", 2), None);
        assert_eq!(une("es-ES", "1920x1080", 4), Some("por"));
        assert_eq!(une("en-US", "10 x 20", 2), Some("by"));
        assert_eq!(une("es-ES", "0x20", 1), None);
        assert_eq!(une("es-ES", "3x", 1), None);
    }

    #[test]
    fn como_estan_escritos() {
        let p = idiomas::buscar("es-ES").unwrap().palabras();
        let ver = |t: &str| {
            let c = letras(t);
            let e = escrito(&c, 0, p);
            (e.entera.iter().collect::<String>(), e.decimal.map(|d| d.0.iter().collect::<String>()), e.partes)
        };
        assert_eq!(ver("1.234,5"), ("1234".into(), Some("5".into()), false));
        assert_eq!(ver("1,234,567"), ("1234567".into(), None, false));
        assert_eq!(ver("3.5"), ("3".into(), Some("5".into()), false));
        assert!(ver("192.168.1.1").2);
        assert_eq!(ver("10 000"), ("10000".into(), None, false));
    }
}
