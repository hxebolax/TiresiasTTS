//! Lo mismo escrito de otra manera.
//!
//! Un texto puede traer una palabra corriente con signos que no lo son: las
//! letras pegadas de los PDF («ﬁnal»), el guion invisible que las páginas web y
//! los libros ponen donde se puede cortar una palabra, los acentos sueltos
//! detrás de la letra, las letras decorativas de las redes sociales («𝐇𝐨𝐥𝐚»),
//! los subíndices de «H₂O» o las potencias de «10⁶». `llano` lo deja escrito
//! con las letras y las cifras de siempre.
//!
//! `adaptar` se ocupa de las palabras con letras que el idioma no tiene
//! («Čapek», «Łódź», «Привет», «λόγος»): las escribe como las escribiría él
//! para que suenen parecidas, en vez de comerse la letra.

use crate::idiomas::Idioma;
use crate::letras::CON_MARCA;

/// La letra sin su marca y la marca: «č» es «c» con U+030C.
fn separar(c: char) -> Option<(char, char)> {
    CON_MARCA.binary_search_by_key(&c, |f| f.0).ok().map(|k| (CON_MARCA[k].1, CON_MARCA[k].2))
}

/// La letra que resulta de poner una marca a otra, que ya puede llevar alguna:
/// «ệ» es «ê» con un punto o «ẹ» con un circunflejo.
fn juntar(base: char, marca: char) -> Option<char> {
    let una = |b: char, m: char| CON_MARCA.iter().find(|f| f.1 == b && f.2 == m).map(|f| f.0);
    una(base, marca).or_else(|| {
        let (b, m) = separar(base)?;
        una(una(b, marca)?, m)
    })
}

/// La letra sin ninguna marca.
pub fn desnuda(mut c: char) -> char {
    while let Some((base, _)) = separar(c) {
        c = base;
    }
    c
}

fn es_marca(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c) || ('\u{20d0}'..='\u{20df}').contains(&c)
}

/// ¿Puede que haya que cambiar algo en un texto con este carácter?
fn sospechoso(c: char) -> bool {
    match c as u32 {
        0..=0xac => false,
        0xad | 0xb2 | 0xb3 | 0xb5 | 0xb9 => true,
        0xae..=0x131 => false,
        0x132 | 0x133 | 0x13f | 0x140 | 0x149 | 0x1c4..=0x1cc | 0x1f1..=0x1f3 => true,
        0x134..=0x25f => false,
        0x2010..=0x2017 | 0x2019 | 0x201c | 0x201d | 0x2022 | 0x2026 | 0x20ac | 0x2122 => matches!(c, '\u{2010}' | '\u{2011}'),
        _ => true,
    }
}

/// Cifra o letra pequeña de arriba, como la de «10⁶» o «1ᵉʳ».
fn de_arriba(c: char) -> Option<char> {
    const PARES: &str = "⁰0¹1²2³3⁴4⁵5⁶6⁷7⁸8⁹9⁺+⁻−⁼=⁽(⁾)ⁿnⁱiᵃaᵇbᶜcᵈdᵉeᶠfᵍgʰhʲjᵏkˡlᵐmᵒoᵖpʳrˢsᵗtᵘuᵛvʷwˣxʸyᶻz\
        ᴬAᴮBᴰDᴱEᴳGᴴHᴵIᴶJᴷKᴸLᴹMᴺNᴼOᴾPᴿRᵀTᵁUⱽVᵂW";
    del_par(PARES, c)
}

/// Cifra o letra pequeña de abajo, como la de «H₂O».
fn de_abajo(c: char) -> Option<char> {
    del_par("₀0₁1₂2₃3₄4₅5₆6₇7₈8₉9₊+₋−₌=₍(₎)ₐaₑeₕhᵢiⱼjₖkₗlₘmₙnₒoₚpᵣrₛsₜtᵤuᵥvₓx", c)
}

/// Versalitas y otras letras sueltas que se usan de adorno.
fn de_adorno(c: char) -> Option<char> {
    del_par(
        "ᴀaʙbᴄcᴅdᴇeꜰfɢgʜhɪiᴊjᴋkʟlᴍmɴnᴏoᴘpǫqʀrꜱsᴛtᴜuᴠvᴡwʏyᴢz\
         ℂCℊgℋHℌHℍHℎhℏhℐIℑIℒLℓlℕNℙPℚQℛRℜRℝRℤZℨZKKÅÅℬBℭCℯeℰEℱFℳMℴoⅅDⅆdⅇeⅈiⅉjΩΩ",
        c,
    )
}

fn del_par(pares: &str, c: char) -> Option<char> {
    let mut it = pares.chars();
    while let (Some(de), Some(a)) = (it.next(), it.next()) {
        if de == c {
            return Some(a);
        }
    }
    None
}

/// Letras y cifras de los alfabetos matemáticos (U+1D400 a U+1D7FF) y las de
/// ancho completo.
fn de_molde(c: char) -> Option<char> {
    let u = c as u32;
    let v = match u {
        0x1d400..=0x1d6a3 => {
            let k = (u - 0x1d400) % 52;
            if k < 26 { 0x41 + k } else { 0x61 + k - 26 }
        }
        0x1d6a4 => 0x69,
        0x1d6a5 => 0x6a,
        0x1d6a8..=0x1d7cb => {
            // Griego: 25 mayúsculas (con la theta en el puesto 17), nabla, 25
            // minúsculas y siete variantes.
            let k = (u - 0x1d6a8) % 58;
            match k {
                17 => 0x398,
                0..=24 => 0x391 + k,
                25 => 0x2207,
                26..=50 => 0x3b1 + k - 26,
                51 => 0x2202,
                52 => 0x3b5,
                53 => 0x3b8,
                54 => 0x3ba,
                55 => 0x3c6,
                56 => 0x3c1,
                _ => 0x3c0,
            }
        }
        0x1d7ce..=0x1d7ff => 0x30 + (u - 0x1d7ce) % 10,
        0xff01..=0xff5e => u - 0xfee0,
        _ => return None,
    };
    char::from_u32(v)
}

/// Cifras de otros sistemas de escritura.
fn cifra_ajena(c: char) -> Option<char> {
    let u = c as u32;
    let k = [0x660, 0x6f0, 0x966, 0x9e6, 0xe50].into_iter().find(|&b| (b..b + 10).contains(&u)).map(|b| u - b)?;
    char::from_u32(0x30 + k)
}

/// Letras y números dentro de un círculo o de un cuadro.
fn en_redondel(c: char) -> Option<String> {
    let u = c as u32;
    let letra = |k: u32, base: u32| char::from_u32(base + k).map(String::from);
    match u {
        0x2460..=0x2473 => Some((u - 0x2460 + 1).to_string()),
        0x2474..=0x2487 => Some((u - 0x2474 + 1).to_string()),
        0x2488..=0x249b => Some((u - 0x2488 + 1).to_string()),
        0x249c..=0x24b5 => letra(u - 0x249c, 0x61),
        0x24b6..=0x24cf => letra(u - 0x24b6, 0x41),
        0x24d0..=0x24e9 => letra(u - 0x24d0, 0x61),
        0x24ea | 0x24ff => Some("0".into()),
        0x24eb..=0x24f4 => Some((u - 0x24eb + 11).to_string()),
        0x24f5..=0x24fe => Some((u - 0x24f5 + 1).to_string()),
        0x2776..=0x277f => Some((u - 0x2776 + 1).to_string()),
        0x2780..=0x2789 => Some((u - 0x2780 + 1).to_string()),
        0x278a..=0x2793 => Some((u - 0x278a + 1).to_string()),
        0x1f110..=0x1f129 => letra(u - 0x1f110, 0x41),
        0x1f130..=0x1f149 => letra(u - 0x1f130, 0x41),
        0x1f150..=0x1f169 => letra(u - 0x1f150, 0x41),
        0x1f170..=0x1f189 => letra(u - 0x1f170, 0x41),
        _ => None,
    }
}

/// Signos que son varias letras juntas. Los que miden algo se separan del
/// número que llevan delante.
fn compuesto(c: char) -> Option<&'static str> {
    Some(match c {
        'ﬀ' => "ff",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        'ﬅ' | 'ﬆ' => "st",
        'Ĳ' => "IJ",
        'ĳ' => "ij",
        'Ŀ' => "L·",
        'ŀ' => "l·",
        'ŉ' => "'n",
        'Ǆ' => "DŽ",
        'ǅ' => "Dž",
        'ǆ' => "dž",
        'Ǉ' => "LJ",
        'ǈ' => "Lj",
        'ǉ' => "lj",
        'Ǌ' => "NJ",
        'ǋ' => "Nj",
        'ǌ' => "nj",
        'Ǳ' => "DZ",
        'ǲ' => "Dz",
        'ǳ' => "dz",
        'Ⅰ' | 'ⅰ' => "I",
        'Ⅱ' | 'ⅱ' => "II",
        'Ⅲ' | 'ⅲ' => "III",
        'Ⅳ' | 'ⅳ' => "IV",
        'Ⅴ' | 'ⅴ' => "V",
        'Ⅵ' | 'ⅵ' => "VI",
        'Ⅶ' | 'ⅶ' => "VII",
        'Ⅷ' | 'ⅷ' => "VIII",
        'Ⅸ' | 'ⅸ' => "IX",
        'Ⅹ' | 'ⅹ' => "X",
        'Ⅺ' | 'ⅺ' => "XI",
        'Ⅻ' | 'ⅻ' => "XII",
        'Ⅼ' | 'ⅼ' => "L",
        'Ⅽ' | 'ⅽ' => "C",
        'Ⅾ' | 'ⅾ' => "D",
        'Ⅿ' | 'ⅿ' => "M",
        _ => return None,
    })
}

fn medida(c: char) -> Option<&'static str> {
    Some(match c {
        '℃' => "°C",
        '℉' => "°F",
        '㎎' => "mg",
        '㎏' => "kg",
        '㎜' => "mm",
        '㎝' => "cm",
        '㎞' => "km",
        '㎡' => "m²",
        '㎥' => "m³",
        '㎠' => "cm²",
        '㎤' => "cm³",
        '㎢' => "km²",
        '㎖' => "ml",
        '㎗' => "dl",
        '㎘' => "kl",
        '㎐' => "Hz",
        '㎑' => "kHz",
        '㎒' => "MHz",
        '㎓' => "GHz",
        '㎾' => "kW",
        '㎷' => "mV",
        '㎍' => "µg",
        '㎛' => "µm",
        '㎳' => "ms",
        '㎲' => "µs",
        '㏄' => "cm³",
        '㏈' => "dB",
        '⅓' => "1/3",
        '⅔' => "2/3",
        '⅕' => "1/5",
        '⅖' => "2/5",
        '⅗' => "3/5",
        '⅘' => "4/5",
        '⅙' => "1/6",
        '⅚' => "5/6",
        '⅐' => "1/7",
        '⅛' => "1/8",
        '⅜' => "3/8",
        '⅝' => "5/8",
        '⅞' => "7/8",
        '⅑' => "1/9",
        '⅒' => "1/10",
        _ => return None,
    })
}

/// «Diez elevado a seis».
fn elevado(codigo: &str) -> &'static str {
    match &codigo[..2] {
        "es" | "pt" | "gl" => "elevado a",
        "ca" => "elevat a",
        "it" => "elevato a",
        "fr" => "puissance",
        "de" => "hoch",
        "en" => "to the power of",
        "eu" => "ber",
        "fi" => "potenssiin",
        _ => "",
    }
}

fn numero(codigo: &str) -> &'static str {
    match &codigo[..2] {
        "ca" | "es" | "gl" | "pt" => "número",
        "it" | "fi" => "numero",
        "fr" => "numéro",
        "de" => "Nummer",
        "en" => "number",
        "eu" => "zenbaki",
        _ => "",
    }
}

fn es_griega(c: char) -> bool {
    ('\u{370}'..='\u{3ff}').contains(&c) || ('\u{1f00}'..='\u{1fff}').contains(&c)
}

/// Deja el texto con las letras y las cifras de siempre.
pub fn llano(c: Vec<char>, codigo: &str) -> Vec<char> {
    if !c.iter().any(|&x| sospechoso(x)) {
        return c;
    }
    let mut t: Vec<char> = Vec::with_capacity(c.len() + 16);
    let n = c.len();
    let mut i = 0;
    let pon = |t: &mut Vec<char>, s: &str| t.extend(s.chars());
    // Separa lo que viene de la palabra o del número que haya delante.
    let aparta = |t: &mut Vec<char>| {
        if t.last().is_some_and(|x| x.is_alphanumeric()) {
            t.push(' ');
        }
    };
    while i < n {
        let ch = c[i];
        if !sospechoso(ch) {
            t.push(ch);
            i += 1;
            continue;
        }
        let ant = t.last().copied();
        let sig = c.get(i + 1).copied();
        let sig_alnum = sig.is_some_and(|x| x.is_alphanumeric());
        i += 1;
        match ch {
            // Invisibles: el guion que solo se ve al cortar la línea, los espacios
            // sin ancho y las marcas de dirección del texto.
            '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{180e}' | '\u{200b}' | '\u{200c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0d}' | '\u{feff}' => {}
            // El que une emojis se queda; entre letras no hace nada.
            '\u{200d}' if ant.is_some_and(|x| x.is_alphanumeric()) || sig_alnum => {}
            '\u{2010}' | '\u{2011}' | '\u{fe63}' => t.push('-'),
            '\u{2000}'..='\u{2008}' | '\u{200a}' | '\u{205f}' | '\u{3000}' => t.push(' '),
            '\u{2028}' | '\u{2029}' => t.push('\n'),
            '„' | '‟' => t.push('“'),
            '‚' | '‛' => t.push('‘'),
            '‹' | '《' | '「' | '『' => t.push('«'),
            '›' | '》' | '」' | '』' => t.push('»'),
            '⋯' | '‥' => t.push('…'),
            '‣' | '⁃' | '◦' | '▪' | '▫' | '∙' | '⦁' | '●' | '○' | '■' | '□' if n > 1 => t.push('•'),
            '∕' | '⁄' => t.push('/'),
            '\u{2116}' => {
                aparta(&mut t);
                pon(&mut t, numero(codigo));
                t.push(' ');
            }
            // «µ» es la letra griega o el signo de las unidades.
            'µ' | 'μ' => {
                let unidad = sig.is_some_and(|x| x.is_ascii_alphabetic()) && !ant.is_some_and(es_griega);
                t.push(if unidad { 'µ' } else { 'μ' });
            }
            _ if es_marca(ch) => {
                // Una marca suelta se junta con su letra; si no hay tal letra
                // («h̶o̶l̶a̶»), se deja pasar.
                if ch == '\u{20e3}' {
                    t.push(ch);
                } else if let Some(j) = ant.and_then(|a| juntar(a, ch)) {
                    t.pop();
                    t.push(j);
                }
            }
            _ if de_arriba(ch).is_some() => i = arriba(&c, i - 1, &mut t, codigo),
            _ if de_abajo(ch).is_some() => {
                let x = de_abajo(ch).unwrap_or(ch);
                if x.is_alphabetic() {
                    // «xᵢ» es «equis i», no «xi».
                    aparta(&mut t);
                    t.push(x);
                    if sig_alnum {
                        t.push(' ');
                    }
                } else {
                    t.push(x);
                }
            }
            _ if de_molde(ch).is_some() => t.extend(de_molde(ch)),
            _ if de_adorno(ch).is_some() => t.extend(de_adorno(ch)),
            _ if cifra_ajena(ch).is_some() => t.extend(cifra_ajena(ch)),
            _ if compuesto(ch).is_some() => pon(&mut t, compuesto(ch).unwrap_or_default()),
            _ if medida(ch).is_some() => {
                if ant.is_some_and(|x| x.is_ascii_digit()) {
                    t.push(' ');
                }
                pon(&mut t, medida(ch).unwrap_or_default());
                if sig_alnum {
                    t.push(' ');
                }
            }
            _ => match en_redondel(ch) {
                // «🅰» suelta es un emoji, el del grupo sanguíneo; varias seguidas, letras.
                Some(_)
                    if ch as u32 >= 0x1f000
                        && !sig.is_some_and(|x| en_redondel(x).is_some())
                        && !(i >= 2 && en_redondel(c[i - 2]).is_some()) =>
                {
                    t.push(ch)
                }
                Some(s) => {
                    let numero = s.starts_with(|x: char| x.is_ascii_digit());
                    if numero {
                        aparta(&mut t);
                    }
                    pon(&mut t, &s);
                    if numero && sig_alnum {
                        t.push(' ');
                    }
                }
                None => t.push(ch),
            },
        }
    }
    t
}

/// Lo escrito en pequeño arriba a partir de `c[i]`: una potencia, el final de
/// un ordinal o una llamada a una nota. Devuelve dónde acaba.
fn arriba(c: &[char], i: usize, t: &mut Vec<char>, codigo: &str) -> usize {
    let largo = c[i..].iter().take_while(|&&x| de_arriba(x).is_some()).count();
    let fin = i + largo;
    // «²» y «³» sueltos ya tienen nombre propio: «al cuadrado», «al cubo».
    let fraccion = c.get(fin) == Some(&'⁄');
    if largo == 1 && matches!(c[i], '¹' | '²' | '³') && !fraccion {
        t.push(c[i]);
        return fin;
    }
    let s: Vec<char> = c[i..fin].iter().filter_map(|&x| de_arriba(x)).collect();
    let ant = t.last().copied();
    let letras = t.iter().rev().take_while(|x| x.is_alphabetic()).count();
    if fraccion {
        if ant.is_some_and(|x| x.is_ascii_digit()) {
            t.push(' ');
        }
        t.extend(s);
        return fin;
    }
    let tras_cifra = ant.is_some_and(|x| x.is_ascii_digit());
    let base = tras_cifra || matches!(ant, Some(')' | ']')) || (1..=3).contains(&letras);
    let signo_al_final = matches!(s.last(), Some('+' | '−'));
    if s.iter().all(|x| x.is_alphabetic()) {
        match (s.as_slice(), ant) {
            // «1ᵃ», «nᵒ».
            (['a'], Some(a)) if a.is_ascii_digit() => t.push('ª'),
            (['o'], Some(a)) if a.is_ascii_digit() || matches!(a, 'n' | 'N') && letras == 1 => t.push('º'),
            (['n' | 'x' | 'i' | 'k' | 'm'], Some(_)) if tras_cifra || letras == 1 => potencia(&s, t, codigo),
            _ => t.extend(s),
        }
    } else if base && !signo_al_final {
        potencia(&s, t, codigo);
    } else {
        // «Ca²⁺», o la llamada a una nota: «texto¹²».
        if ant.is_some_and(|x| x.is_alphanumeric()) {
            t.push(' ');
        }
        for x in s {
            if matches!(x, '+' | '−') {
                t.push(' ');
            }
            t.push(x);
        }
    }
    if c.get(fin).is_some_and(|x| x.is_alphanumeric()) && t.last().is_some_and(|x| x.is_ascii_digit()) {
        t.push(' ');
    }
    fin
}

fn potencia(s: &[char], t: &mut Vec<char>, codigo: &str) {
    t.push(' ');
    t.extend(elevado(codigo).chars());
    t.push(' ');
    t.extend(s);
}

// --- Letras de otros idiomas -------------------------------------------------

/// Letras con marcas que las reglas de cada idioma ya leen.
fn propias(codigo: &str) -> &'static str {
    match &codigo[..2] {
        "en" => "ñçàáâãäåæèéêëìíîïòóôõöøùúûüýÿœ",
        "de" => "ßçñàáâãäåæèéêëìíîïòóôõöøùúûüýÿœčšž",
        "fr" => "çàáâãäåæèéêëìíîïòóôõöøùúûüýÿœñ",
        "it" => "çàáâãäåæèéêëìíîïòóôõöøùúûüýÿ",
        "fi" => "àáäåèéëìíîïòóôöùúýÿš",
        "eu" => "ßçñàáâãäèéêëìíîïòóôõöùúûü",
        "pt" => "çñàáâãäåèéêëìíîïòóôõöøùúûüýÿ",
        _ => "çñàáâãäèéêëìíîïòóôõöùúûü",
    }
}

/// Sonidos de las letras ajenas, que cada idioma escribe a su manera.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Son {
    /// Se escribe con esta letra en todos.
    Letra(char),
    /// «Š», «ш».
    Sh,
    /// «Č», «ч».
    Ch,
    /// «Ž», «ж».
    Zh,
    /// «Ț», «ц».
    Ts,
    /// «Đ» serbocroata, «џ».
    Dj,
    /// «Ň», «њ».
    Ny,
    /// «Љ».
    Ly,
    /// «Х», «χ».
    Kh,
    /// «Θ», «þ».
    Th,
    /// La «y» de «ya», «ю», «й».
    I,
    /// «Ø», «œ».
    Oe,
    /// «Æ».
    Ae,
    /// «Ü» en los idiomas que no la tienen.
    Ue,
    /// No suena.
    Nada,
}

impl Son {
    fn vocal(self) -> bool {
        matches!(self, Son::Letra(c) if "aeiouáéíóú".contains(c)) || matches!(self, Son::Oe | Son::Ae | Son::Ue)
    }
}

fn sonidos(c: char, serbocroata: bool, out: &mut Vec<Son>) {
    use Son::*;
    let una = match c {
        'š' | 'ş' | 'ș' | 'ś' | 'ŝ' | 'ʃ' => Sh,
        'č' | 'ć' | 'ĉ' => Ch,
        'ž' | 'ż' | 'ĵ' | 'ʒ' | 'ǧ' => Zh,
        'ź' => Letra('z'),
        'ţ' | 'ț' => Ts,
        'đ' => {
            if serbocroata {
                Dj
            } else {
                Letra('d')
            }
        }
        'ñ' | 'ň' | 'ń' | 'ņ' | 'ŋ' => Ny,
        'ç' => Letra('s'),
        'ß' => {
            out.push(Letra('s'));
            Letra('s')
        }
        'ř' => {
            out.push(Letra('r'));
            Zh
        }
        // La «ğ» turca solo alarga la vocal anterior.
        'ğ' | '\'' | '’' => Nada,
        'þ' => Th,
        'ð' => Letra('d'),
        'ł' => Letra('l'),
        'ħ' => Letra('h'),
        'ŧ' => Letra('t'),
        'ĸ' => Letra('k'),
        'ı' => Letra('i'),
        'ơ' => Letra('o'),
        'ư' => Letra('u'),
        'ə' | 'ɛ' => Letra('e'),
        'ɔ' => Letra('o'),
        'ą' => {
            out.push(Letra('o'));
            Letra('n')
        }
        'ę' => {
            out.push(Letra('e'));
            Letra('n')
        }
        'œ' | 'ø' | 'ö' | 'ő' => Oe,
        'æ' => Ae,
        'ü' | 'ű' => Ue,
        // Cirílico.
        'а' => Letra('a'),
        'б' => Letra('b'),
        'в' => Letra('v'),
        'г' | 'ґ' | 'ѓ' => Letra('g'),
        'д' => Letra('d'),
        'е' | 'э' => Letra('e'),
        'ё' => {
            out.push(I);
            Letra('o')
        }
        'ж' => Zh,
        'з' => Letra('z'),
        'и' | 'і' | 'ы' => Letra('i'),
        'ї' => {
            out.push(I);
            Letra('i')
        }
        'й' | 'ј' => I,
        'к' | 'ќ' => Letra('k'),
        'л' => Letra('l'),
        'м' => Letra('m'),
        'н' => Letra('n'),
        'о' => Letra('o'),
        'п' => Letra('p'),
        'р' => Letra('r'),
        'с' => Letra('s'),
        'т' => Letra('t'),
        'у' | 'ў' => Letra('u'),
        'ф' => Letra('f'),
        'х' => Kh,
        'ц' => Ts,
        'ч' | 'ћ' => Ch,
        'ш' | 'щ' => Sh,
        'ъ' | 'ь' => Nada,
        'ю' => {
            out.push(I);
            Letra('u')
        }
        'я' => {
            out.push(I);
            Letra('a')
        }
        'є' => {
            out.push(I);
            Letra('e')
        }
        'ђ' | 'џ' => Dj,
        'љ' => Ly,
        'њ' => Ny,
        // Griego.
        'α' => Letra('a'),
        'β' => Letra('v'),
        'γ' => Letra('g'),
        'δ' => Letra('d'),
        'ε' => Letra('e'),
        'ζ' => Letra('z'),
        'η' | 'ι' | 'υ' => Letra('i'),
        'θ' => Th,
        'κ' => Letra('k'),
        'λ' => Letra('l'),
        'μ' => Letra('m'),
        'ν' => Letra('n'),
        'ξ' => {
            out.push(Letra('k'));
            Letra('s')
        }
        'ο' | 'ω' => Letra('o'),
        'π' => Letra('p'),
        'ρ' => Letra('r'),
        'σ' | 'ς' => Letra('s'),
        'τ' => Letra('t'),
        'φ' => Letra('f'),
        'χ' => Kh,
        'ψ' => {
            out.push(Letra('p'));
            Letra('s')
        }
        'ά' => Letra('á'),
        'έ' => Letra('é'),
        'ή' | 'ί' | 'ύ' => Letra('í'),
        'ό' | 'ώ' => Letra('ó'),
        c if c.is_ascii() => Letra(c),
        c => match desnuda(c) {
            b if b == c => return,
            b => return sonidos(b, serbocroata, out),
        },
    };
    out.push(una);
}

/// Cómo escribe un idioma un sonido, según lo que tiene al lado.
/// `ultima`: detrás solo queda una consonante.
fn grafia(codigo: &str, s: Son, ant: Option<Son>, sig: Option<Son>, ultima: bool) -> String {
    let l = &codigo[..2];
    let sig_vocal = sig.is_some_and(Son::vocal);
    let sig_ei = matches!(sig, Some(Son::Letra('e' | 'i' | 'é' | 'í') | Son::I | Son::Ae | Son::Ue));
    let ant_vocal = ant.is_some_and(Son::vocal);
    // «Gi», «ci» italianos: la «i» solo está para que suene así.
    let italiano = |g: &str, fin: &str| {
        if sig_ei {
            g.to_string()
        } else if sig_vocal {
            format!("{g}i")
        } else {
            fin.to_string()
        }
    };
    match s {
        // «Чехов» acaba en efe; «-ow» se leería como en «Pankow».
        Son::Letra('v') if l == "de" => if sig.is_none() { "ff" } else { "w" }.into(),
        // La «e» de esos idiomas nunca es muda.
        Son::Letra('e') if l == "fr" && sig.is_some_and(|x| x != Son::Letra('n') && x != Son::Letra('m')) && !ultima => "é".into(),
        Son::Letra('z') if matches!(l, "de" | "fi" | "gl") => "s".into(),
        // «G» suave de gato aunque vaya ante «e» o «i».
        Son::Letra('g') if sig_ei && matches!(l, "es" | "ca" | "gl" | "pt" | "fr") => "gu".into(),
        Son::Letra('g') if sig_ei && l == "it" => "gh".into(),
        Son::Letra('ó') if !matches!(l, "es" | "ca" | "gl" | "pt" | "it") => "o".into(),
        Son::Letra('á') if !matches!(l, "es" | "ca" | "gl" | "pt" | "it") => "a".into(),
        Son::Letra('í') if !matches!(l, "es" | "ca" | "gl" | "pt" | "it") => "i".into(),
        Son::Letra('é') if !matches!(l, "es" | "ca" | "gl" | "pt" | "it") => "e".into(),
        // El catalán, el portugués y el italiano ponen a la «a» otro acento.
        Son::Letra('á') if matches!(l, "ca" | "it") => "à".into(),
        Son::Letra('ó') if matches!(l, "ca" | "it") => "ò".into(),
        Son::Letra(c) => c.to_string(),
        Son::Sh => match l {
            "de" => "sch",
            "fr" if !sig_vocal && sig.is_some() => "sch",
            "fr" | "pt" => "ch",
            "ca" if ant_vocal && ant != Some(Son::Letra('i')) => "ix",
            "ca" | "eu" => "x",
            "gl" if sig_vocal || ant.is_none() => "x",
            "fi" => "š",
            _ => "sh",
        }
        .into(),
        Son::Ch => match l {
            "de" => "tsch".into(),
            "fr" | "pt" => "tch".into(),
            "en" if ant.is_some() => "tch".into(),
            "it" => italiano("c", "tch"),
            "ca" | "eu" => "tx".into(),
            "fi" => "tš".into(),
            _ => "ch".into(),
        },
        Son::Zh => match l {
            "es" => "y".into(),
            "en" => "zh".into(),
            "de" => "sch".into(),
            "it" => italiano("g", "sh"),
            "fr" | "pt" | "ca" => "j".into(),
            "fi" => "š".into(),
            _ => "x".into(),
        },
        Son::Ts => if matches!(l, "de" | "it") { "z" } else { "ts" }.into(),
        Son::Dj => match l {
            "es" | "gl" => "y".into(),
            "en" => "j".into(),
            "de" => "dsch".into(),
            "it" => italiano("g", "g"),
            "eu" => "j".into(),
            _ => "dj".into(),
        },
        // Ante consonante no se oye la diferencia: «Gdańsk».
        Son::Ny if !sig_vocal && !matches!(l, "es" | "gl" | "eu") || !sig_vocal && sig.is_some() => "n".into(),
        Son::Ny => match l {
            "es" | "gl" | "eu" => "ñ",
            "fr" | "it" => "gn",
            "pt" => "nh",
            "ca" | "en" => "ny",
            _ => "nj",
        }
        .into(),
        Son::Ly => match l {
            "pt" => "lh",
            "it" => "gli",
            "ca" | "es" | "gl" => "ll",
            "eu" => "il",
            "en" => "ly",
            "fr" => "li",
            _ => "lj",
        }
        .into(),
        Son::Kh => match l {
            "es" => "j",
            "de" => "ch",
            "fi" => "h",
            _ => "k",
        }
        .into(),
        Son::Th => if l == "en" { "th" } else { "t" }.into(),
        Son::I => match l {
            "de" | "fi" => "j",
            "es" | "en" if ant.is_none() || ant_vocal && sig_vocal => "y",
            _ => "i",
        }
        .into(),
        Son::Oe => match l {
            "de" | "fi" => "ö",
            "fr" => "eu",
            _ => "o",
        }
        .into(),
        Son::Ae => if l == "fi" { "ä" } else { "e" }.into(),
        Son::Ue => match l {
            "de" => "ü",
            "fi" => "y",
            _ => "u",
        }
        .into(),
        Son::Nada => String::new(),
    }
}

/// ¿Es una letra que las reglas del idioma no leen?
fn ajena(codigo: &str, c: char) -> bool {
    !c.is_ascii() && !matches!(c, '’' | '·' | 'ª' | 'º') && !propias(codigo).contains(c)
}

/// Escribe con las letras del idioma una palabra que lleva alguna de otro.
/// `None` si todas son suyas.
pub fn adaptar(codigo: &str, palabra: &[char]) -> Option<String> {
    if palabra.iter().all(|c| c.is_ascii()) {
        return None;
    }
    // «L'Škoda»: la elisión es del idioma. En ucraniano, el apóstrofo no suena.
    if let Some(k) = palabra.iter().position(|c| matches!(c, '\'' | '’')).filter(|&k| palabra[..k].iter().all(|c| c.is_ascii())) {
        let resto = adaptar(codigo, &palabra[k + 1..])?;
        return Some(format!("{}'{resto}", palabra[..k].iter().collect::<String>().to_lowercase()));
    }
    let min: Vec<char> = palabra.iter().flat_map(|c| c.to_lowercase()).filter(|&c| c != '\u{307}').collect();
    if !min.iter().any(|&c| ajena(codigo, c)) {
        return None;
    }
    let serbocroata = min.iter().any(|c| matches!(c, 'ć' | 'č' | 'š' | 'ž'));
    let griega = min.iter().any(|&c| es_griega(c));
    // Diptongos y grupos griegos que se leen de otra manera.
    let mut t: String = min.iter().collect();
    if griega {
        for (de, a) in [
            ("ου", "у"), ("ού", "у"), ("αι", "ε"), ("αί", "έ"), ("ει", "ι"), ("εί", "ί"), ("οι", "ι"), ("οί", "ί"), ("αυ", "αβ"), ("αύ", "άβ"),
            ("ευ", "εβ"), ("εύ", "έβ"), ("μπ", "б"), ("ντ", "нδ"), ("γγ", "нγ"), ("γκ", "γ"), ("τζ", "δζ"),
        ] {
            t = t.replace(de, a);
        }
    }
    // «Ą» y «ę» polacas: nasales, con «m» ante labial.
    let mut s: Vec<Son> = Vec::new();
    for c in t.chars() {
        if propias(codigo).contains(c) {
            s.push(Son::Letra(c));
        } else {
            sonidos(c, serbocroata, &mut s);
        }
    }
    s.retain(|&x| x != Son::Nada);
    let mut r = String::new();
    for (k, &x) in s.iter().enumerate() {
        let g = grafia(codigo, x, k.checked_sub(1).map(|j| s[j]), s.get(k + 1).copied(), k + 2 == s.len());
        r.push_str(&g);
    }
    // En francés, las consonantes finales son mudas si no llevan una «e»: «Привет», «Şahin».
    if codigo.starts_with("fr") {
        if let [.., Son::Letra(v), Son::Letra(f @ ('t' | 'd' | 'p' | 's' | 'z' | 'x' | 'g' | 'n' | 'm'))] = s[..] {
            if "aeiouáéíóú".contains(v) {
                if matches!(v, 'e' | 'é') {
                    r.push(f);
                }
                r.push('e');
            }
        }
    }
    (!r.is_empty()).then_some(r)
}

/// «Match», «kitsch», «matcha»: el sonido [tʃ] escrito a la inglesa o a la
/// alemana, con las letras del idioma. Con sus reglas, el catalán, el finés y
/// el alemán dirían «matk».
pub fn africada(codigo: &str, w: &str) -> Option<String> {
    let k = w.find("tch").or_else(|| w.find("tsch"))?;
    let propia = match &codigo[..2] {
        "ca" | "eu" => "tx",
        "es" | "gl" => "ch",
        "fi" => "tš",
        "it" | "pt" => "tch",
        "de" if w[k..].starts_with("tcha") || w[k..].starts_with("tcho") => "tsch",
        _ => return None,
    };
    Some(w.replace("tsch", "tch").replace("tch", propia))
}

/// ¿Es una palabra griega y no letras sueltas de una fórmula («αβγ», «Δt»)?
pub fn palabra_griega(w: &[char]) -> bool {
    let vocal = |c: &char| "αεηιουωάέήίόύώ".contains(desnuda_griega(*c)) || matches!(c, 'ά' | 'έ' | 'ή' | 'ί' | 'ό' | 'ύ' | 'ώ');
    let min: Vec<char> = w.iter().flat_map(|c| c.to_lowercase()).collect();
    min.len() >= 2 && min.iter().all(|&c| es_griega(c)) && min.iter().any(vocal) && !min.starts_with(&['α', 'β'])
}

fn desnuda_griega(c: char) -> char {
    separar(c).map_or(c, |f| f.0)
}

/// Nombre de una letra griega.
pub fn letra_griega(codigo: &str, c: char) -> Option<&'static str> {
    const LETRAS: &str = "αβγδεζηθικλμνξοπρστυφχψω";
    let min = desnuda_griega(c.to_lowercase().next().unwrap_or(c));
    let min = match min {
        'ς' => 'σ',
        'ϑ' => 'θ',
        'ϕ' => 'φ',
        'ϵ' => 'ε',
        'ϰ' => 'κ',
        'ϱ' => 'ρ',
        'µ' => 'μ',
        x => x,
    };
    let k = LETRAS.chars().position(|x| x == min)?;
    let nombres = match &codigo[..2] {
        "es" => "alfa beta gamma delta épsilon dseta eta zeta iota kappa lambda mi ni xi ómicron pi ro sigma tau ípsilon fi ji psi omega",
        "gl" => "alfa beta gamma delta épsilon zeta eta theta iota kappa lambda mi ni xi ómicron pi ro sigma tau ípsilon fi khi psi omega",
        "ca" => "alfa beta gamma delta èpsilon zeta eta theta iota kappa lambda mi ni ksi òmicron pi ro sigma tau ípsilon fi khi psi omega",
        "pt" => "alfa beta gama delta épsilon zeta eta teta iota capa lambda mi ni csi ômicron pi rô sigma tau ípsilon fi qui psi ômega",
        "it" => "alfa beta gamma delta èpsilon zeta eta teta iota cappa lambda mu nu csi òmicron pi ro sigma tau ìpsilon fi chi psi omèga",
        "fr" => "alpha bêta gamma delta epsilon zêta êta thêta iota kappa lambda mu nu xi omicron pi rhô sigma tau upsilon phi khi psi oméga",
        "de" => "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mü nü xi omikron pi rho sigma tau ypsilon phi chi psi omega",
        "en" => "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon phi chi psi omega",
        "eu" => "alfa beta gamma delta epsilon zeta eta teta iota kappa lambda mu nu xi omikron pi ro sigma tau upsilon fi khi psi omega",
        "fi" => "alfa beeta gamma delta epsilon zeeta eeta theeta ioota kappa lambda myy nyy ksii omikron pii rhoo sigma tau ypsilon fii khii psii oomega",
        _ => return None,
    };
    nombres.split(' ').nth(k)
}

/// Letra base y marca de una letra que no está entre las corrientes, con los
/// números de `idiomas::diacritico` (9 barra, 10 breve, 11 doble agudo, 12
/// ogonek, 13 punto encima, 14 coma debajo, 15 macrón, 16 punto debajo, 17
/// gancho, 18 cuerno, 99 otra).
pub fn letra_y_marca(c: char) -> Option<(char, u8)> {
    if let Some(k) = "ħŧƀǥ".chars().position(|x| x == c) {
        return Some((b"htbg"[k] as char, 9));
    }
    let (base, marca) = separar(c)?;
    if es_griega(c) || ('\u{400}'..='\u{4ff}').contains(&c) {
        return None;
    }
    let k = match marca {
        '\u{301}' => 1,
        '\u{300}' => 2,
        '\u{302}' => 3,
        '\u{308}' => 4,
        '\u{303}' => 5,
        '\u{327}' => 6,
        '\u{30a}' => 7,
        '\u{30c}' => 8,
        '\u{306}' => 10,
        '\u{30b}' => 11,
        '\u{328}' => 12,
        '\u{307}' => 13,
        '\u{326}' => 14,
        '\u{304}' => 15,
        '\u{323}' => 16,
        '\u{309}' => 17,
        '\u{31b}' => 18,
        _ => 99,
    };
    Some((base, k))
}

/// Cómo se dice una marca de las menos corrientes detrás del nombre de la letra.
pub fn nombre_marca(codigo: &str, marca: u8) -> &'static str {
    let nombres = match &codigo[..2] {
        "es" => "con barra|con breve|con doble acento agudo|con ogonek|con punto encima|con coma debajo|con macrón|con punto debajo|con gancho|con cuerno|con signo",
        "gl" => "con barra|con breve|con dobre acento agudo|con ogonek|con punto enriba|con coma debaixo|con macrón|con punto debaixo|con gancho|con corno|con signo",
        "ca" => "amb barra|amb breu|amb doble accent agut|amb ogonek|amb punt a sobre|amb coma a sota|amb màcron|amb punt a sota|amb ganxo|amb banya|amb signe",
        "pt" => "com barra|com breve|com duplo acento agudo|com ogonek|com ponto em cima|com vírgula embaixo|com mácron|com ponto embaixo|com gancho|com chifre|com sinal",
        "it" => "barrata|con breve|con doppio accento acuto|con ogonek|con punto sopra|con virgola sotto|con macron|con punto sotto|con gancio|con corno|con segno",
        "fr" => "barré|brève|double accent aigu|ogonek|point suscrit|virgule souscrite|macron|point souscrit|crochet|cornu|diacritique",
        "de" => "mit Strich|mit Breve|mit Doppelakut|mit Ogonek|mit Punkt|mit Komma|mit Makron|mit Punkt darunter|mit Haken|mit Horn|mit Zeichen",
        "eu" => "marrarekin|breverekin|azentu zorrotz bikoitzarekin|ogonekarekin|goiko puntuarekin|beheko komarekin|makronarekin|beheko puntuarekin|kakoarekin|adarrarekin|ikurrarekin",
        "fi" => "poikkiviiva|lyhyysmerkki|kaksoisakuutti|ogonek|yläpiste|alapilkku|pituusmerkki|alapiste|koukku|sarvi|lisämerkki",
        _ => "stroke|breve|double acute|ogonek|dot above|comma below|macron|dot below|hook|horn|with mark",
    };
    let k = if (9..=18).contains(&marca) { marca as usize - 9 } else { 10 };
    nombres.split('|').nth(k).unwrap_or("")
}

/// Escrituras que el motor no lee: en qué idioma están.
fn escritura(c: char) -> Option<usize> {
    Some(match c as u32 {
        0x530..=0x58f => 0,
        0x590..=0x5ff | 0xfb1d..=0xfb4f => 1,
        0x600..=0x6ff | 0x750..=0x77f | 0xfb50..=0xfdff | 0xfe70..=0xfefe => 2,
        0x900..=0x97f => 3,
        0xe00..=0xe7f => 4,
        0x10a0..=0x10ff => 5,
        0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af => 6,
        0x3040..=0x30ff | 0x31f0..=0x31ff | 0xff66..=0xff9f => 7,
        0x3005..=0x3007 | 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x2fa1f => 8,
        _ => return None,
    })
}

/// Nombres de los idiomas de esas escrituras, y cómo se avisa de un texto entero.
fn nombre_escritura(codigo: &str, k: usize, texto: bool) -> String {
    let (nombres, delante, detras) = match &codigo[..2] {
        "es" => ("armenio hebreo árabe hindi tailandés georgiano coreano japonés chino", "texto en ", ""),
        "gl" => ("armenio hebreo árabe hindi tailandés xeorxiano coreano xaponés chinés", "texto en ", ""),
        "ca" => ("armeni hebreu àrab hindi tailandès georgià coreà japonès xinès", "text en ", ""),
        "pt" => ("armênio hebraico árabe hindi tailandês georgiano coreano japonês chinês", "texto em ", ""),
        "it" => ("armeno ebraico arabo hindi thailandese georgiano coreano giapponese cinese", "testo in ", ""),
        "fr" => ("arménien hébreu arabe hindi thaï géorgien coréen japonais chinois", "texte en ", ""),
        "de" => ("Armenisch Hebräisch Arabisch Hindi Thailändisch Georgisch Koreanisch Japanisch Chinesisch", "Text auf ", ""),
        "eu" => ("armeniera hebreera arabiera hindi thaiera georgiera koreera japoniera txinera", "", "zko testua"),
        "fi" => ("armenia heprea arabia hindi thai georgia korea japani kiina", "", "nkielinen teksti"),
        _ => ("Armenian Hebrew Arabic Hindi Thai Georgian Korean Japanese Chinese", "", " text"),
    };
    let nombre = nombres.split(' ').nth(k).unwrap_or("");
    if texto {
        format!("{delante}{nombre}{detras}")
    } else {
        nombre.to_string()
    }
}

/// Un trozo de texto en una escritura que el motor no lee, a partir de `c[i]`:
/// lo que se dice en su lugar («texto en chino») y dónde acaba.
pub fn otra_escritura(codigo: &str, c: &[char], i: usize) -> Option<(String, usize)> {
    let mut k = escritura(c[i])?;
    let mut fin = i;
    let mut j = i;
    while j < c.len() && c[j] != '\n' && c[j] != '\u{1b}' {
        match escritura(c[j]) {
            Some(x) => {
                // Los ideogramas junto a las sílabas japonesas son japonés.
                if x == 7 && k == 8 {
                    k = 7;
                }
                if x != k && !(k == 7 && x == 8) {
                    break;
                }
                fin = j + 1;
            }
            None if c[j].is_alphanumeric() => break,
            None if j > fin + 3 => break,
            None => {}
        }
        j += 1;
    }
    Some((nombre_escritura(codigo, k, true), fin))
}

/// Superíndices y subíndices, al deletrear.
fn de_nivel(codigo: &str, abajo: bool) -> &'static str {
    let (a, b) = match &codigo[..2] {
        "es" | "gl" => ("superíndice", "subíndice"),
        "ca" => ("superíndex", "subíndex"),
        "pt" => ("sobrescrito", "subscrito"),
        "it" => ("apice", "pedice"),
        "fr" => ("exposant", "indice"),
        "de" => ("hochgestellt", "tiefgestellt"),
        "eu" => ("goi-indizea", "azpiindizea"),
        "fi" => ("yläindeksi", "alaindeksi"),
        _ => ("superscript", "subscript"),
    };
    if abajo {
        b
    } else {
        a
    }
}

/// Nombre, al deletrear, de una letra o un signo que el idioma no tiene.
pub fn nombre(idioma: &dyn Idioma, c: char) -> Option<String> {
    let codigo = idioma.codigo();
    let c = c.to_lowercase().next().unwrap_or(c);
    let ordinal = |k: usize| {
        let t = match &codigo[..2] {
            "es" | "gl" => "ordinal femenino|ordinal masculino",
            "ca" => "ordinal femení|ordinal masculí",
            "pt" => "ordinal feminino|ordinal masculino",
            "it" => "ordinale femminile|ordinale maschile",
            "fr" => "indicateur ordinal féminin|indicateur ordinal masculin",
            "de" => "weibliches Ordinalzeichen|männliches Ordinalzeichen",
            "eu" => "ordinal femeninoa|ordinal maskulinoa",
            "fi" => "feminiininen järjestysmerkki|maskuliininen järjestysmerkki",
            _ => "feminine ordinal|masculine ordinal",
        };
        t.split('|').nth(k).map(String::from)
    };
    match c {
        'ª' => return ordinal(0),
        'º' => return ordinal(1),
        'ı' => {
            return Some(
                match &codigo[..2] {
                    "es" => "i sin punto",
                    "gl" => "i sen punto",
                    "ca" => "i sense punt",
                    "pt" => "i sem ponto",
                    "it" => "i senza punto",
                    "fr" => "i sans point",
                    "de" => "i ohne Punkt",
                    "eu" => "punturik gabeko i",
                    "fi" => "pisteetön i",
                    _ => "dotless i",
                }
                .into(),
            )
        }
        'ŋ' => return Some("eng".into()),
        'þ' => return Some("thorn".into()),
        'ð' => return Some("eth".into()),
        'ə' => return Some("schwa".into()),
        _ => {}
    }
    if let Some(t) = letra_griega(codigo, c) {
        return Some(t.into());
    }
    if let Some(k) = escritura(c) {
        return Some(nombre_escritura(codigo, k, false));
    }
    let suelto = |x: char| {
        if x.is_ascii_digit() {
            Some(idioma.cardinal(x as u64 - 48, false))
        } else if x.is_alphabetic() {
            idioma.letra(x.to_lowercase().next().unwrap_or(x))
        } else {
            idioma.simbolo(x).map(String::from).or_else(|| idioma.emojis().buscar(x.encode_utf8(&mut [0; 4])).map(String::from))
        }
    };
    if let Some(x) = de_arriba(c) {
        return Some(format!("{} {}", de_nivel(codigo, false), suelto(x)?));
    }
    if let Some(x) = de_abajo(c) {
        return Some(format!("{} {}", de_nivel(codigo, true), suelto(x)?));
    }
    // «ﬁ» son una efe y una i; «Ⓐ», una a.
    let otra = en_redondel(c).map_or_else(|| llano(vec![c], codigo), |s| s.chars().collect());
    if otra != [c] && !otra.is_empty() {
        let t: Vec<String> = otra.iter().filter(|x| **x != ' ').filter_map(|&x| suelto(x)).collect();
        return (!t.is_empty()).then(|| t.join(" "));
    }
    // Las cirílicas, por su sonido: «be», «che», «ya».
    let mut s = Vec::new();
    sonidos(c, false, &mut s);
    if let [Son::Letra(x)] = s[..] {
        return idioma.letra(x);
    }
    let t = adaptar(codigo, &[c])?;
    let vocal = t.chars().any(|x| "aeiouáéíóúäöü".contains(x));
    Some(if vocal { t } else { t + "e" })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn l(t: &str) -> String {
        llano(t.chars().collect(), "es-ES").into_iter().collect()
    }

    fn a(codigo: &str, t: &str) -> String {
        adaptar(codigo, &t.chars().collect::<Vec<_>>()).unwrap_or_else(|| t.to_lowercase())
    }

    #[test]
    fn la_tabla_esta_ordenada() {
        assert!(CON_MARCA.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn todos_los_idiomas_tienen_sus_textos() {
        for i in crate::idiomas::lista() {
            let c = i.codigo();
            assert!(!elevado(c).is_empty() && !numero(c).is_empty() && letra_griega(c, 'ω').is_some(), "{c}");
            for x in "ªº⁶₂ЖяλﬁⒶ日ğạıþ".chars() {
                let t = i.letra(x).or_else(|| nombre(*i, x));
                assert!(t.is_some_and(|t| !t.trim().is_empty()), "{c}: {x}");
            }
        }
    }

    #[test]
    fn letras_disfrazadas() {
        for (de, a) in [
            ("ﬁnal del eﬀecto", "final del effecto"),
            ("cons\u{ad}ti\u{ad}tución", "constitución"),
            ("cafe\u{301} man\u{303}ana", "café mañana"),
            ("Vie\u{302}\u{323}t", "Việt"),
            ("𝐇𝐨𝐥𝐚 𝓪𝓶𝓲𝓰𝓸 𝟚𝟘𝟚𝟞", "Hola amigo 2026"),
            ("ＡＢＣ　１２", "ABC 12"),
            ("ⓗⓞⓛⓐ 🅷🅾🅻🅰", "hola HOLA"),
            ("①uno ②dos", "1 uno 2 dos"),
            ("h̶o̶l̶a̶", "hola"),
            ("siglo Ⅻ", "siglo XII"),
            ("ʜᴏʟᴀ", "hola"),
            ("„Hallo‟ ‹oui›", "“Hallo“ «oui»"),
            ("teórico‑práctico", "teórico-práctico"),
            ("coŀlegi", "col·legi"),
            ("٣٤", "34"),
        ] {
            assert_eq!(l(de), a, "{de}");
        }
        // Lo corriente no se toca, ni los emojis.
        for t in ["Hola, ¿qué tal? «Bien» —dijo—… 5 € “ok” l’été", "👩\u{200d}💻 🅰 1️⃣ ☎️", "m² y m³"] {
            assert_eq!(l(t), t);
        }
    }

    #[test]
    fn potencias_y_subindices() {
        for (de, a) in [
            ("H₂O y CO₂", "H2O y CO2"),
            ("10⁶", "10 elevado a 6"),
            ("10⁻⁶ m", "10 elevado a −6 m"),
            ("10¹²", "10 elevado a 12"),
            ("m·s⁻²", "m·s elevado a −2"),
            ("2ⁿ", "2 elevado a n"),
            ("Ca²⁺", "Ca 2 +"),
            ("palabra¹²", "palabra 12"),
            ("1ᵉʳ Mᵐᵉ nᵒ 5 1ᵃ", "1er Mme nº 5 1ª"),
            ("¹⁄₂ y 3⅓", "1/2 y 3 1/3"),
            ("25㎏ y 5 ㎡", "25 kg y 5 m²"),
            ("20℃", "20 °C"),
            ("5 μm", "5 µm"),
            ("№ 5", "número  5"),
        ] {
            assert_eq!(l(de), a, "{de}");
        }
    }

    #[test]
    fn letras_de_otros_idiomas() {
        for (codigo, de, bien) in [
            ("es-ES", "Čapek", "chapek"),
            ("es-ES", "Škoda", "shkoda"),
            ("es-ES", "Đoković", "yokovich"),
            ("es-ES", "Łódź", "lódz"),
            ("es-ES", "Nguyễn", "nguyen"),
            ("es-ES", "Erdoğan", "erdoan"),
            ("es-ES", "Привет", "privet"),
            ("es-ES", "Горбачёв", "gorbachiov"),
            ("es-ES", "λόγος", "lógos"),
            ("es-ES", "Søren", "soren"),
            ("es-ES", "Gdańsk", "gdansk"),
            ("fr-FR", "Čapek", "tchapek"),
            ("fr-FR", "Škoda", "schkoda"),
            ("de-DE", "Şahin", "schahin"),
            ("de-DE", "Привет", "priwet"),
            ("de-DE", "Чехов", "tschechoff"),
            ("fr-FR", "Чехов", "tchékov"),
            ("fr-FR", "Привет", "privette"),
            ("fr-FR", "Şahin", "chahine"),
            ("it-IT", "Čapek", "ciapek"),
            ("it-IT", "Modrić", "modritch"),
            ("pt-BR", "Чехов", "tchekov"),
            ("ca-ES", "Milošević", "miloixevitx"),
            ("eu-ES", "Чехов", "txekov"),
            ("fi-FI", "Чехов", "tšehov"),
            ("en-GB", "Þór", "thor"),
        ] {
            assert_eq!(a(codigo, de), bien, "{codigo} {de}");
        }
        // Lo propio se queda como está.
        for (codigo, t) in [("es-ES", "pingüino"), ("fr-FR", "œuvre"), ("de-DE", "Straße"), ("fi-FI", "šakki"), ("en-US", "façade")] {
            assert!(adaptar(codigo, &t.chars().collect::<Vec<_>>()).is_none(), "{t}");
        }
    }

    #[test]
    fn nombres_al_deletrear() {
        let es = crate::idiomas::buscar("es-ES").expect("español");
        for (c, bien) in [('ﬁ', "efe i"), ('⁶', "superíndice seis"), ('Ж', "ye"), ('б', "be"), ('ч', "che"), ('日', "chino"), ('º', "ordinal masculino"), ('Ω', "omega")] {
            assert_eq!(nombre(es, c).as_deref(), Some(bien), "{c}");
        }
        assert_eq!(es.letra('ğ').as_deref(), Some("ge con breve"));
        assert_eq!(es.letra('ł').as_deref(), Some("ele con barra"));
    }

    #[test]
    fn otras_escrituras() {
        let c: Vec<char> = "日本語、テスト。 hola".chars().collect();
        assert_eq!(otra_escritura("es-ES", &c, 0), Some(("texto en japonés".into(), 7)));
        let c: Vec<char> = "你好 世界 hola".chars().collect();
        assert_eq!(otra_escritura("fi-FI", &c, 0), Some(("kiinankielinen teksti".into(), 5)));
        assert_eq!(otra_escritura("es-ES", &['a'], 0), None);
    }

    #[test]
    fn africadas() {
        for (codigo, de, bien) in [("ca-ES", "match", "matx"), ("fi-FI", "kitsch", "kitš"), ("es-ES", "kitsch", "kich"), ("pt-BR", "kitsch", "kitch"), ("de-DE", "matcha", "matscha")] {
            assert_eq!(africada(codigo, de).as_deref(), Some(bien));
        }
        assert_eq!(africada("de-DE", "deutsch"), None);
        assert_eq!(africada("fr-FR", "match"), None);
        assert_eq!(africada("es-ES", "mucho"), None);
    }

    #[test]
    fn letras_griegas() {
        assert_eq!(letra_griega("es-ES", 'Δ'), Some("delta"));
        assert_eq!(letra_griega("en-US", 'ω'), Some("omega"));
        let c = |t: &str| t.chars().collect::<Vec<_>>();
        assert!(palabra_griega(&c("λόγος")) && palabra_griega(&c("και")));
        assert!(!palabra_griega(&c("αβγ")) && !palabra_griega(&c("β")) && !palabra_griega(&c("Δt")));
    }
}
