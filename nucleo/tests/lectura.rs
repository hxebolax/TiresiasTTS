//! Los tres modos de lectura (`abreviaturas`): tal como está escrito, como la
//! voz clásica y todo desarrollado. Y la velocidad del deletreo.

use tiresias::idiomas;
use tiresias::motor::Motor;
use tiresias::texto::{normalizar, Diccionario};
use tiresias::voces::{lectura, param, Ajustes};

fn leer(codigo: &str, modo: i32, texto: &str) -> String {
    let mut aj = Ajustes::default();
    aj.fijar(param::ABREVIATURAS, modo);
    aj.fijar(param::PUNTUACION, 0);
    normalizar(texto, &aj, idiomas::buscar(codigo).unwrap(), &Diccionario::default(), false).trim_end_matches('.').to_string()
}

#[test]
fn tres_maneras_de_leer() {
    let casos = [
        // Texto, literal, clásica, completa.
        ("1 GB", "uno ge be", "uno ge be", "un gigabyte"),
        ("500 MB/s", "quinientos eme be ese", "quinientos eme be ese", "quinientos megabytes por segundo"),
        ("5 km", "cinco ka eme", "cinco kilómetros", "cinco kilómetros"),
        ("100 km/h", "cien ka eme hache", "cien kilómetros por hora", "cien kilómetros por hora"),
        ("20 °C", "veinte grados ce", "veinte grados centígrados", "veinte grados centígrados"),
        ("1200 W", "mil doscientos uve doble", "mil doscientos uve doble", "mil doscientos vatios"),
        ("10 USD", "diez u ese de", "diez u ese de", "diez dólares"),
        ("25 €", "veinticinco euros", "veinticinco euros", "veinticinco euros"),
        ("Ctrl+C", "ce te erre ele más ce", "ce te erre ele más ce", "control más ce"),
        ("RRHH", "erre erre hache hache", "erre erre hache hache", "recursos humanos"),
        ("Dr. López", "de erre lópez", "doctor lópez", "doctor lópez"),
        ("EE. UU.", "e e u u", "estados unidos", "estados unidos"),
        ("Luis XIV", "luis equis i uve", "luis catorce", "luis catorce"),
        ("12/11/2026", "doce once dos mil veintiséis", "doce de noviembre de dos mil veintiséis", "doce de noviembre de dos mil veintiséis"),
        ("10:30", "diez treinta", "las diez y treinta", "las diez y treinta"),
        ("NVDA", "ene uve de a", "ene uve de a", "ene uve de a"),
        ("avda. del Mar", "avda del mar", "avenida del mar", "avenida del mar"),
        ("s/n", "s ene", "sin número", "sin número"),
        ("n.º 5", "número cinco", "número cinco", "número cinco"),
        ("US$ 20", "veinte dólares", "veinte dólares", "veinte dólares"),
        ("20 US$", "veinte dólares", "veinte dólares", "veinte dólares"),
    ];
    for (texto, literal, clasica, completa) in casos {
        assert_eq!(leer("es-ES", lectura::LITERAL, texto), literal, "literal: {texto}");
        assert_eq!(leer("es-ES", lectura::CLASICA, texto), clasica, "clásica: {texto}");
        assert_eq!(leer("es-ES", lectura::COMPLETA, texto), completa, "completa: {texto}");
    }
}

/// Los signos de moneda compuestos no son letras: se dicen en los tres modos.
#[test]
fn monedas_con_signo_compuesto() {
    for modo in 0..=2 {
        assert_eq!(leer("pt-BR", modo, "R$ 15,50"), "quinze reais e cinquenta centavos", "{modo}");
    }
}

/// «1 GB» no se desarrolla en ningún idioma si no se pide, y «5 km», sí.
#[test]
fn en_todos_los_idiomas() {
    for i in idiomas::lista() {
        let c = i.codigo();
        for sigla in ["1 GB", "3 GHz", "10 USD"] {
            let (literal, clasica, completa) = (leer(c, 0, sigla), leer(c, 1, sigla), leer(c, 2, sigla));
            assert_eq!(literal, clasica, "{c}: {sigla}");
            assert_ne!(clasica, completa, "{c}: {sigla}");
        }
        assert_eq!(leer(c, 1, "5 km"), leer(c, 2, "5 km"), "{c}");
        assert_ne!(leer(c, 0, "5 km"), leer(c, 1, "5 km"), "{c}");
    }
}

#[test]
fn el_deletreo_tiene_su_velocidad() {
    let dura = |valor: i32, texto: &str| {
        let mut m = Motor::nuevo();
        m.config.ajustes.fijar(param::VELOCIDAD_DELETREO, valor);
        m.a_muestras(texto).len()
    };
    let letras = "\u{1b}{c=1}abc\u{1b}{c=0}";
    assert!(dura(50, letras) > dura(100, letras) && dura(100, letras) > dura(200, letras));
    assert!(dura(50, "ñ") > dura(200, "ñ"), "una letra sola también");
    // La lectura corriente no cambia, ni antes ni después de unas letras.
    let frase = "Hola, buenos días.";
    assert_eq!(dura(50, frase), dura(200, frase));
}

/// NVDA manda la palabra «y» con dos espacios y una marca detrás. Como palabra es
/// la conjunción; como carácter, «i griega». En los dos casos el tono baja.
#[test]
fn una_letra_sola_como_palabra_y_como_caracter() {
    let lee = |idioma: &str, texto: &str| {
        let mut m = Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        let c = &m.config;
        let cl = tiresias::texto::analizar(texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter);
        let con_voz = cl.into_iter().find(|x| !x.segs.is_empty()).expect("algo se dice");
        assert_eq!(con_voz.tonema, tiresias::acustica::Tonema::Punto, "{idioma} {texto:?}");
        con_voz.segs.len()
    };
    for idioma in ["es-ES", "es-MX"] {
        assert_eq!(lee(idioma, "\u{1b}{c=0}y  \u{1b}{i=1}"), 1);
        assert_eq!(lee(idioma, "\u{1b}{c=0}Y  \u{1b}{i=1}"), 1);
        assert_eq!(lee(idioma, "\u{1b}{c=0}a  \u{1b}{i=1}"), 1);
        assert_eq!(lee(idioma, "\u{1b}{c=1}y\u{1b}{c=0}\u{1b}{i=1}"), 7);
        assert_eq!(lee(idioma, "y  \u{1b}{i=1}"), 7, "sin avisar, su nombre");
        lee(idioma, "5  \u{1b}{i=1}");
    }
}
