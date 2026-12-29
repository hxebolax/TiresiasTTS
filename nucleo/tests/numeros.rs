//! Números romanos, ordinales con punto y letras sueltas en todos los idiomas.

use tiresias::idiomas;
use tiresias::texto::{normalizar, Diccionario};
use tiresias::voces::{lectura, param, Ajustes};

fn comprobar(codigo: &str, casos: &[(&str, &str)]) {
    let idioma = idiomas::buscar(codigo).unwrap_or_else(|| panic!("falta {codigo}"));
    let (mut aj, dicc) = (Ajustes::default(), Diccionario::default());
    aj.fijar(param::ABREVIATURAS, lectura::COMPLETA);
    let mal: Vec<String> = casos
        .iter()
        .filter_map(|(texto, espera)| {
            let sale = normalizar(texto, &aj, idioma, &dicc, false);
            (sale.trim_end_matches('.') != *espera).then(|| format!("  «{texto}»: «{sale}» y no «{espera}»"))
        })
        .collect();
    assert!(mal.is_empty(), "{codigo}\n{}", mal.join("\n"));
}

#[test]
fn romanos_en_espanol() {
    comprobar(
        "es-ES",
        &[
            ("siglo XX", "siglo veinte"),
            ("siglo V", "siglo quinto"),
            ("Capítulo IV", "capítulo cuarto"),
            ("Luis XIV", "luis catorce"),
            ("Felipe VI", "felipe sexto"),
            ("Juan Pablo II", "juan pablo segundo"),
            ("Alfonso X", "alfonso décimo"),
            ("Isabel II", "isabel segunda"),
            ("la II Guerra Mundial", "la segunda guerra mundial"),
            ("I Congreso", "primer congreso"),
            ("III Congreso", "tercer congreso"),
            ("V Jornadas", "quintas jornadas"),
            ("XXV edición", "vigésima quinta edición"),
            ("el XX aniversario", "el vigésimo aniversario"),
            ("fase III", "fase tres"),
            ("Rocky IV", "rocky cuatro"),
            ("año MCMXCII", "año mil novecientos noventa y dos"),
            ("siglos XIX y XX", "siglos diecinueve y veinte"),
            ("capítulos I, II y III", "capítulos primero, segundo y tercero"),
            ("Carlos I de España y V de Alemania", "carlos primero de españa y quinto de alemania"),
        ],
    );
}

#[test]
fn no_todo_lo_que_parece_romano_lo_es() {
    comprobar(
        "es-ES",
        &[
            ("CD", "ce de"),
            ("DVD", "de uve de"),
            ("talla XL", "talla equis ele"),
            ("Malcolm X", "malcolm equis"),
            ("MI CASA", "mi casa"),
            ("VI A MARÍA", "vi a maría"),
            ("MIL", "mil"),
            ("vitamina C", "vitamina ce"),
        ],
    );
    comprobar("en-US", &[("I am", "i am"), ("What did I say", "what did i say"), ("MIX", "mix"), ("Vitamin C", "vitamin c")]);
    comprobar("fr-FR", &[("Le Mans", "le mans"), ("CE", "ce")]);
    comprobar("it-IT", &[("I ragazzi", "i ragazzi")]);
}

#[test]
fn romanos_en_los_demas_idiomas() {
    comprobar(
        "en-US",
        &[
            ("Henry VIII", "henry the eighth"),
            ("John Paul II", "john paul the second"),
            ("World War II", "world war two"),
            ("World War I", "world war one"),
            ("chapter IV", "chapter four"),
            ("the XXI century", "the twenty first century"),
        ],
    );
    comprobar(
        "fr-FR",
        &[
            ("Louis XIV", "louis quatorze"),
            ("chapitre IV", "chapitre quatre"),
            ("XXe siècle", "vingtième siècle"),
            ("François Ier", "françois premier"),
            ("Ire partie", "première partie"),
            ("Ve République", "cinquième république"),
        ],
    );
    comprobar(
        "it-IT",
        &[("Luigi XIV", "luigi quattordicesimo"), ("XX secolo", "ventesimo secolo"), ("Elisabetta II", "elisabetta seconda"), ("parte II", "parte seconda")],
    );
    comprobar("pt-BR", &[("século XX", "século vinte"), ("Dom Pedro II", "dom pedro segundo"), ("II Guerra Mundial", "segunda guerra mundial")]);
    comprobar("ca-ES", &[("segle XX", "segle vint"), ("Jaume I", "jaume primer"), ("II República", "segona república")]);
    comprobar("gl-ES", &[("século XX", "século vinte"), ("Afonso X", "afonso décimo"), ("II República", "segunda república")]);
}

#[test]
fn ordinales_alemanes() {
    comprobar(
        "de-DE",
        &[
            ("1. Januar", "erster januar"),
            ("am 1. Januar", "am ersten januar"),
            ("der 14. Tag", "der vierzehnte tag"),
            ("vom 5. bis 7. Mai", "vom fünften bis siebten mai"),
            ("die 1. Zeile", "die erste zeile"),
            ("in der 2. Klasse", "in der zweiten klasse"),
            ("ein 2. Versuch", "ein zweiter versuch"),
            ("im 19. Jahrhundert", "im neunzehnten jahrhundert"),
            ("am 24.12.", "am vier·und·zwanzigsten dezember"),
            ("am 24.12. kommt er", "am vier·und·zwanzigsten dezember kommt er"),
            ("Er ist 14. Sie ist 15.", "er ist vierzehn. sie ist fünfzehn"),
            ("Seite 5. Danach", "seite fünf. danach"),
            ("Ludwig XIV. war König", "ludwig der vierzehnte war könig"),
            ("von Ludwig XIV.", "von ludwig dem vierzehnten"),
            ("im II. Weltkrieg", "im zweiten weltkrieg"),
            ("Kapitel IV", "kapitel vier"),
        ],
    );
}

#[test]
fn ordinales_y_terminaciones_vascas() {
    comprobar(
        "eu-ES",
        &[
            ("XX. mendea", "hogeigarren mendea"),
            ("I. mendea", "lehen mendea"),
            ("Felipe VI.a", "felipe seigarrena"),
            ("2. kapitulua", "bigarren kapitulua"),
            ("Hori da 5. Gero", "hori da bost. gero"),
            ("urtarrilaren 5a", "urtarrilaren bosta"),
            ("10ean", "hamarrean"),
            // También en las horas: el caso lo lleva el último número dicho.
            ("Bilera 10:30ean da", "bilera hamar eta hogeita hamarrean da"),
            ("Goizeko 8:00etan", "goizeko zortzietan"),
            ("17:45ean hasiko da", "hamazazpi eta berrogeita bostean hasiko da"),
            ("Bilera 10:30 da", "bilera hamar eta hogeita hamar da"),
        ],
    );
}

#[test]
fn letras_sueltas() {
    comprobar(
        "es-ES",
        &[
            ("la tecla y", "la tecla i griega"),
            ("Juan y María", "juan y maría"),
            ("Ctrl+Y", "control más i griega"),
            ("pulsa A, y B", "pulsa a, y be"),
            ("ejes x, y, z", "ejes x, i griega, zeta"),
            // NVDA dice «punto» donde hay uno suelto: la «Y» que sigue es la conjunción.
            ("Punto Y este es un ejemplo", "punto y este es un ejemplo"),
            ("Tú Y yo", "tú y yo"),
            ("Pulse Y para seguir", "pulse i griega para seguir"),
            ("El eje Y es vertical", "el eje i griega es vertical"),
            // La tilde que se omite en las mayúsculas.
            ("Angel y Los Angeles", "ángel y los ángeles"),
            ("EL ULTIMO", "el último"),
        ],
    );
    comprobar("de-DE", &[("Strg+Entf", "steuerung plus entfernen")]);
}

#[test]
fn letras_con_acento_que_son_palabras() {
    // «è», «é» y «à» son el verbo o la preposición si detrás viene otra palabra,
    // aunque delante haya «opción» o «tecla»; la letra, solo si cierran.
    comprobar(
        "it-IT",
        &[
            ("L'opzione è attiva", "l'opzione è attiva"),
            ("Il tasto è premuto", "il tasto è premuto"),
            ("La lettera è arrivata", "la lettera è arrivata"),
            ("Premi il tasto è", "premi il tasto e con accento grave"),
        ],
    );
    comprobar(
        "fr-FR",
        &[
            ("La touche à gauche", "la touche à gauche"),
            ("Une lettre à écrire", "une lettre à écrire"),
            ("Un message vocal à écouter", "un message vocal à écouter"),
            ("Appuyez sur maj à nouveau", "appuyez sur maj à nouveau"),
            ("Appuyez sur la touche à", "appuyez sur la touche a accent grave"),
        ],
    );
    for codigo in ["pt-BR", "pt-PT"] {
        comprobar(
            codigo,
            &[
                ("A opção é válida", "a opção é válida"),
                ("A coluna à direita", "a coluna à direita"),
                ("A tecla é usada", "a tecla é usada"),
                ("Pressione a tecla é", "pressione a tecla é com acento agudo"),
            ],
        );
    }
    comprobar("gl-ES", &[("A opción é válida", "a opción é válida"), ("A columna á dereita", "a columna á dereita")]);
}

#[test]
fn millares_con_espacios() {
    comprobar(
        "es-ES",
        &[
            ("10 000 euros", "diez mil euros"),
            ("Son 1 234 567,89 en total", "son un millón doscientos treinta y cuatro mil quinientos sesenta y siete coma ochenta y nueve en total"),
            ("10\u{a0}000 y 20\u{202f}000", "diez mil y veinte mil"),
            ("+10 000", "más diez mil"),
            // Un teléfono no son millones.
            ("912 345 678", "novecientos doce trescientos cuarenta y cinco seiscientos setenta y ocho"),
            ("+34 912 345 678", "más treinta y cuatro novecientos doce trescientos cuarenta y cinco seiscientos setenta y ocho"),
            ("912 34 56 78", "novecientos doce treinta y cuatro cincuenta y seis setenta y ocho"),
            ("en 2024 100 metros", "en dos mil veinticuatro cien metros"),
        ],
    );
    comprobar("en-US", &[("1 234 567,89", "one million two hundred thirty four thousand five hundred sixty seven point eight nine"), ("10 000", "ten thousand")]);
    comprobar("de-DE", &[("10 000 Euro", "zehn·tausend euro")]);
    comprobar("fr-FR", &[("10 000 habitants", "dix'c mille habitants")]);
}

#[test]
fn abreviaturas_de_una_letra() {
    comprobar(
        "es-ES",
        &[
            ("ver p. 5 y pp. 6", "ver página cinco y páginas seis"),
            ("s. XV, s. V", "siglo quince, siglo quinto"),
            ("D. Juan y J. D. Salinger", "don juan y jota de salinger"),
            ("J. P. García y D. H. Lawrence", "jota pe garcía y de hache lawrence"),
        ],
    );
    comprobar("de-DE", &[("siehe S. 5", "siehe seite fünf")]);
    comprobar("en-US", &[("see p. 5", "see page five")]);
    comprobar("fr-FR", &[("M. Dupont et p. 5", "monsieur dupont et page cinq")]);
    comprobar("it-IT", &[("sec. V, s. XX", "secolo quinto, secolo ventesimo")]);
}

#[test]
fn siglas_con_puntos() {
    comprobar(
        "es-ES",
        &[
            ("el D.N.I. y la O.N.U.", "el de ene i y la onu"),
            ("J.R.R. Tolkien", "jota erre erre tolkien"),
            ("en EE. UU. y EE.UU.", "en estados unidos y estados unidos"),
            ("una S.L. y una S.A.", "una sociedad limitada y una sociedad anónima"),
            ("a.C., a. C. y d. de C.", "antes de cristo, antes de cristo y después de cristo"),
            ("archivo.txt", "archivo punto te equis te"),
        ],
    );
    comprobar("en-US", &[("the U.S. Army", "the u s army"), ("a Ph.D. at 5 p.m.", "a p h d at five p m"), ("main.c", "main dot c")]);
    comprobar("fr-FR", &[("c.-à-d. en 50 av. J.-C.", "c'est à dire en cinquante avant jésus christ")]);
    comprobar("de-DE", &[("50 v. Chr., z.B.", "fünfzig vor christus, zum beispiel")]);
}

#[test]
fn duraciones_con_decimas() {
    comprobar(
        "es-ES",
        &[
            ("tardó 00:20:48.526", "tardó veinte minutos y cuarenta y ocho coma quinientos veintiséis segundos"),
            ("1:02:03,5", "una hora dos minutos y tres coma cinco segundos"),
            ("son 1:02,5 minutos", "son un minuto y dos coma cinco segundos"),
            ("a las 10:30:15", "a las diez y treinta y quince segundos"),
        ],
    );
    comprobar("en-US", &[("it took 00:20:48.526", "it took twenty minutes and forty eight point five two six seconds")]);
    comprobar("eu-ES", &[("1:01.5", "minutu bat eta bat koma bost segundo")]);
}

#[test]
fn fechas_en_nombres_de_archivo() {
    comprobar(
        "es-ES",
        &[
            ("IMG_20231205_123456", "i eme ge guion subrayado cinco de diciembre de dos mil veintitrés guion subrayado las doce y treinta y cuatro y cincuenta y seis segundos"),
            ("20231205T1015", "cinco de diciembre de dos mil veintitrés las diez y quince"),
            ("2023-12-05T10:15:30", "cinco de diciembre de dos mil veintitrés las diez y quince y treinta segundos"),
            // Sin nada alrededor es un número.
            ("20171111", "veinte millones ciento setenta y un mil ciento once"),
            ("ID_20239905", "i de guion subrayado veinte millones doscientos treinta y nueve mil novecientos cinco"),
        ],
    );
}

#[test]
fn tramos_y_meses_dudosos() {
    comprobar("es-ES", &[("entre 10-20 €", "entre diez y veinte euros"), ("de 10-20 €", "de diez a veinte euros"), ("abierto 24/7", "abierto veinticuatro siete")]);
    comprobar("it-IT", &[("tra 10-20 euro", "tra dieci e venti euro")]);
    comprobar(
        "en-US",
        &[
            ("between $10-$20", "between ten dollars and twenty dollars"),
            ("iPhone 20 May Be Thinner", "iphone twenty may be thinner"),
            ("on 20 May we go", "on may twentieth we go"),
            ("$2b", "two billion dollars"),
        ],
    );
    comprobar(
        "fi-FI",
        &[
            ("12,5 %", "kaksi·toista pilkku viisi prosenttia"),
            ("1 %", "yksi prosentti"),
            ("2 1/2", "kaksi ja puoli"),
            ("3/4", "kolme neljäsosaa"),
            ("10-20", "kymmenen viiva kaksi·kymmentä"),
        ],
    );
}

/// «The 737s»: el plural de un número, y no segundos, salvo donde se habla de tiempo.
#[test]
fn plurales_de_numeros_en_ingles() {
    comprobar(
        "en-US",
        &[
            ("The 737s are grounded", "the seven hundred thirty sevens are grounded"),
            ("Two 747s landed", "two seven hundred forty sevens landed"),
            ("Two 5s and three 10s", "two fives and three tens"),
            ("He got three 100s", "he got three one hundreds"),
            ("Too many 404s today", "too many four hundred fours today"),
            ("The 6s were sold", "the sixes were sold"),
            ("The F-16s flew", "the f sixteens flew"),
            ("In the 1990s it was new", "in the nineteen nineties it was new"),
            ("He is in his 40s", "he is in his forties"),
            ("It took 5s to load", "it took five seconds to load"),
            ("Wait 300s and retry", "wait three hundred seconds and retry"),
            ("The timeout is 30s", "the timeout is thirty seconds"),
            ("It lasted 1.5s in total", "it lasted one point five seconds in total"),
        ],
    );
    comprobar("en-GB", &[("The 737s are grounded", "the seven hundred and thirty sevens are grounded")]);
}

#[test]
fn etiquetas_ssml() {
    comprobar(
        "es-ES",
        &[
            ("<speak>Hola <emphasis>amigo</emphasis>, son 5 &lt; 6</speak>", "hola amigo, son cinco menor que seis"),
            ("un <b>texto</b>", "un menor que b mayor que texto menor que barra b mayor que"),
        ],
    );
}
