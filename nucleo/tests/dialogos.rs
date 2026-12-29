//! Diálogos: la pausa ante una coletilla («por favor», «señora», «dijo
//! Juan»), tras una cita y tras una interrogación a la que la oración sigue.
//! Lo que se espera en cada caso está medido en la voz de referencia.

use tiresias::idiomas;
use tiresias::motor::Config;

/// Lo que dura la pausa de una coma, la que queda ante una coletilla, la del
/// vocativo francés, la del punto y coma y la que cierra una frase.
const COMA: u32 = 147;
const BREVE: u32 = 48;
const VOCATIVO: u32 = 33;
const PUNTO_Y_COMA: u32 = 247;
const FRASE: u32 = 397;

fn clausulas(idioma: &str, texto: &str) -> Vec<tiresias::acustica::Clausula> {
    let cfg = Config { idioma: idiomas::buscar(idioma).unwrap_or_else(|| panic!("no hay {idioma}")), ..Config::default() };
    tiresias::texto::analizar(texto, &cfg.ajustes, cfg.idioma, &cfg.diccionario, false)
}

/// La pausa, en ms, tras cada cláusula menos la última.
fn pausas(idioma: &str, texto: &str) -> Vec<u32> {
    let cls = clausulas(idioma, texto);
    cls[..cls.len().saturating_sub(1)].iter().map(|c| c.pausa_ms.round() as u32).collect()
}

fn comprobar(idioma: &str, casos: &[(&str, &[u32])]) {
    for (texto, esperadas) in casos {
        assert_eq!(pausas(idioma, texto), *esperadas, "{idioma}: {texto}");
    }
}

#[test]
fn formulas_y_vocativos() {
    comprobar(
        "es-ES",
        &[
            ("Abre la ventana, por favor.", &[BREVE]),
            ("Abre, por favor, la ventana.", &[BREVE, COMA]),
            ("Gracias, señora.", &[BREVE]),
            ("Dime, abuela, qué pasó.", &[BREVE, COMA]),
            ("Abre la ventana, que hace calor.", &[COMA]),
        ],
    );
    comprobar("es-MX", &[("Abre la ventana, por favor.", &[BREVE])]);
    // En inglés el vocativo solo cuenta si con él acaba la frase.
    comprobar(
        "en-US",
        &[
            ("Open the window, however.", &[BREVE]),
            ("Open the window, sir.", &[BREVE]),
            ("Open the window, sir, and wait.", &[COMA, COMA]),
            ("The man left, in fact.", &[BREVE]),
            ("The man left, finally.", &[COMA]),
            ("However, the man left.", &[COMA]),
        ],
    );
    comprobar("en-GB", &[("Open the window, sir.", &[BREVE])]);
    // «das heißt» es una frase de continuación, y no acorta nada.
    comprobar("de-DE", &[("Komm her, Liebling.", &[BREVE]), ("Wir kommen, das heißt.", &[COMA]), ("Komm her, es ist warm.", &[COMA])]);
    comprobar("it-IT", &[("Grazie, signora.", &[BREVE]), ("Apri la finestra, poi parte.", &[COMA])]);
    comprobar("pt-BR", &[("Abre a janela, por favor.", &[BREVE]), ("Abre a janela, amigo.", &[BREVE]), ("Abre a janela, que ela chegava.", &[COMA])]);
    // El vocativo francés deja la pausa más corta aún.
    for idioma in ["fr-FR", "fr-CA"] {
        comprobar(idioma, &[("Bravo, en effet.", &[BREVE]), ("Bravo, monsieur.", &[VOCATIVO]), ("Bravo, puis il part.", &[COMA])]);
    }
}

#[test]
fn quien_habla() {
    comprobar(
        "es-ES",
        &[
            ("No lo sabe, dijo.", &[BREVE]),
            ("No lo sabe, ella dijo.", &[BREVE]),
            ("No lo sabe, añadió.", &[BREVE]),
            // El infinitivo y el gerundio, también con pronombres pegados.
            ("No lo sabe, anunciarlo.", &[BREVE]),
            ("No lo sabe, preguntándole.", &[BREVE]),
            ("No lo sabe, anunciárselo.", &[BREVE]),
            ("No lo sabe, diciéndolo.", &[BREVE]),
            ("No lo sabe, decirlo.", &[COMA]),
            ("No lo sabe, dígame.", &[COMA]),
            // Ni con el sujeto detrás, ni «dice», ni en medio de la oración.
            ("No lo sabe, dijo ella.", &[COMA]),
            ("No lo sabe, dice.", &[COMA]),
            ("No lo sabe, dijo, y se fue.", &[COMA, COMA]),
            // Con un complemento corriente tampoco estorba; con un nombre
            // propio, un pronombre o un verbo, sí.
            ("No lo sé, dijo a todos.", &[BREVE]),
            ("Yo qué sé, pregunta a otro.", &[BREVE]),
            ("No lo sé, dijo a los demás.", &[BREVE]),
            ("No lo sé, dijo con calma.", &[BREVE]),
            ("No lo sé, dijo en voz alta.", &[BREVE]),
            ("No lo sé, ella dijo de pronto.", &[BREVE]),
            ("No lo sé, dijo a Juan.", &[COMA]),
            ("No lo sé, dijo a ella.", &[COMA]),
            ("No lo sé, dijo a su madre.", &[COMA]),
            ("No lo sé, dijo en voz baja.", &[COMA]),
            ("No lo sé, dijo sin dudar.", &[COMA]),
            ("No lo sé, dijo a todos y se fue.", &[COMA]),
        ],
    );
    comprobar("es-MX", &[("No lo sé, dijo a todos.", &[BREVE]), ("No lo sé, dijo a Juan.", &[COMA])]);
    // «he said» y «said John»; «replied» solo delante del sujeto.
    for idioma in ["en-US", "en-GB"] {
        comprobar(
            idioma,
            &[
                ("I know, he said.", &[BREVE]),
                ("I know, said John.", &[BREVE]),
                ("I know, replied John.", &[BREVE]),
                ("I know, he replied.", &[COMA]),
                ("I know, he said softly.", &[BREVE]),
                ("I know, he said, and left.", &[COMA, COMA]),
            ],
        );
    }
    comprobar("de-DE", &[("Ich weiß es, sagte er.", &[BREVE]), ("Ich weiß es, er sagte.", &[COMA])]);
    comprobar("it-IT", &[("Apri la finestra, insiste lui.", &[BREVE])]);
    comprobar("pt-BR", &[("Abre a janela, ele disse.", &[BREVE]), ("Abre a janela, disse ele.", &[COMA])]);
    comprobar("fi-FI", &[("Minä tiedän, hän sanoi.", &[BREVE]), ("Minä tiedän, mutta odota.", &[COMA])]);
}

/// En francés basta con que la frase empiece por el verbo de decir, y vale
/// también en medio de la oración.
#[test]
fn quien_habla_en_frances() {
    for idioma in ["fr-FR", "fr-CA"] {
        comprobar(
            idioma,
            &[
                ("Bravo, dit-il.", &[BREVE]),
                ("Bravo, dit-il, puis il part.", &[BREVE, COMA]),
                ("Bravo, dit-il à sa mère.", &[BREVE]),
                ("Bravo, m'a dit hier ma mère.", &[BREVE]),
                ("Bravo, s'est-il écrié.", &[BREVE]),
                ("Bravo, a-t-il alors dit.", &[BREVE]),
                ("Bravo, comme disait ma mère.", &[BREVE]),
                ("Bravo, dit le vieux monsieur du grand village.", &[BREVE]),
                ("Il part, d'après lui.", &[BREVE]),
                ("Il part, d'après le directeur.", &[BREVE]),
                // Con el sujeto delante, con «nous» o «vous», o si es larga.
                ("Bravo, il m'a dit.", &[COMA]),
                ("Bravo, nous dit-il.", &[COMA]),
                ("Il part, d'après ce que je sais.", &[COMA]),
                ("Bravo, dit le vieux monsieur du village en riant.", &[COMA]),
            ],
        );
    }
}

#[test]
fn la_coma_que_cierra_una_cita() {
    // En inglés y en francés, la coma de dentro; en español, la de fuera; en
    // alemán, las dos.
    comprobar(
        "en-US",
        &[("\"Stop,\" she told me.", &[BREVE]), ("\"Stop\", she told me.", &[COMA]), ("“Stop,” she told me.", &[BREVE]), ("'Stop,' she told me.", &[BREVE])],
    );
    comprobar("es-ES", &[("«Para», ella llegaba.", &[BREVE]), ("\"Para\", ella llegaba.", &[BREVE]), ("\"Para,\" ella llegaba.", &[COMA])]);
    comprobar("de-DE", &[("\"Nein\", erzählte sie.", &[BREVE]), ("\"Nein,\" erzählte sie.", &[BREVE])]);
    comprobar("fr-FR", &[("\"Tu pars,\" puis il part.", &[BREVE]), ("\"Tu pars\", puis il part.", &[COMA]), ("\"Merci,\" puis il part.", &[BREVE])]);
    comprobar("it-IT", &[("\"Basta\", poi parte.", &[BREVE]), ("\"Basta,\" poi parte.", &[COMA])]);
}

#[test]
fn la_oracion_sigue_tras_la_interrogacion() {
    comprobar(
        "es-ES",
        &[
            ("¿Vienes? no lo sé.", &[COMA]),
            ("¿Vienes? No lo sé.", &[FRASE]),
            ("¡Ven aquí!, me contó ayer.", &[COMA]),
            ("¿Vienes?; no sé.", &[COMA]),
            // La frase de decir, solo con su sujeto.
            ("¿Vienes? ella preguntó.", &[BREVE]),
            ("¿Vienes? dijo.", &[COMA]),
            // Un punto sí cierra la frase aunque siga una minúscula.
            ("Vienes. no lo sé.", &[FRASE]),
        ],
    );
    comprobar(
        "en-US",
        &[
            ("What? no way.", &[COMA]),
            ("What do you want? she asked.", &[BREVE]),
            ("\"Stop!\" she told me.", &[BREVE]),
            ("\"Stop!\" Then she left.", &[FRASE]),
            ("Stop! she told me.", &[COMA]),
        ],
    );
    // En alemán la frase de decir no acorta nada ahí, pero la cita sí.
    comprobar("de-DE", &[("Kommst du? sagte er.", &[COMA]), ("\"Halt!\" erzählte sie.", &[BREVE])]);
    comprobar(
        "fr-FR",
        &[
            ("Tu pars ? dit-il.", &[BREVE]),
            ("Tu pars ! dit-il.", &[BREVE]),
            ("Tu pars ? dit.", &[COMA]),
            ("Tu pars ? puis il part.", &[COMA]),
            ("\"Tu pars?\" puis il part.", &[BREVE]),
            // La comilla suelta, con sus espacios, cierra la oración.
            ("« Tu pars ? » dit-il.", &[FRASE]),
        ],
    );
}

/// Entre los grupos de un teléfono la pausa es mínima: 25 ms.
#[test]
fn los_grupos_de_un_telefono() {
    comprobar("en-US", &[("Call 555-123-4567 now.", &[25, 25]), ("Call (555) 123-4567 now.", &[25, 25])]);
}

/// En italiano, portugués y finés una raya, un guion suelto, un paréntesis o
/// unos puntos suspensivos valen ante la coletilla por una coma.
#[test]
fn rayas_y_puntos_suspensivos() {
    comprobar(
        "it-IT",
        &[
            ("Apri la finestra —insiste lui.", &[BREVE]),
            ("Apri la finestra - signora.", &[BREVE]),
            ("Apri la finestra... signora.", &[BREVE]),
            ("Apri la finestra… signora.", &[BREVE]),
            ("Apri la finestra; signora.", &[PUNTO_Y_COMA]),
            ("Apri la finestra —poi parte.", &[COMA]),
        ],
    );
    comprobar("pt-BR", &[("Abre a janela... por favor.", &[BREVE]), ("Abre a janela — amigo.", &[BREVE]), ("Abre a janela (por favor).", &[BREVE]), ("Abre a janela; por favor.", &[PUNTO_Y_COMA])]);
    comprobar("fi-FI", &[("Minä tiedän — hän sanoi.", &[BREVE]), ("Minä tiedän... hän sanoi.", &[BREVE]), ("Minä tiedän; hän sanoi.", &[PUNTO_Y_COMA])]);
    // En las demás, no.
    comprobar("es-ES", &[("Abre la ventana... por favor.", &[COMA]), ("Abre la ventana —dijo.", &[COMA])]);
    comprobar("en-US", &[("Open the window... sir.", &[COMA]), ("Open the window —he said.", &[COMA])]);
    comprobar("de-DE", &[("Komm her... Liebling.", &[COMA])]);
    comprobar("fr-FR", &[("Bravo... monsieur.", &[COMA]), ("Non —dit-il.", &[COMA])]);
}

/// «¿Vienes (hoy)?»: tras un paréntesis o una raya que se cierran viene el
/// signo, y es él quien acaba la cláusula, con su entonación y su pausa.
#[test]
fn el_signo_tras_un_parentesis() {
    let cfg = Config::default();
    let leer = |texto: &str| tiresias::texto::normalizar(texto, &cfg.ajustes, cfg.idioma, &cfg.diccionario, cfg.modo_caracter);
    assert_eq!(leer("¿Vienes (hoy)?"), "vienes, hoy?");
    assert_eq!(leer("¿Vienes (hoy)? No sé."), "vienes, hoy? no sé.");
    assert_eq!(leer("Lo dijo (creo). Y se fue."), "lo dijo, creo. y se fue.");
    assert_eq!(leer("Lo dijo [creo]. Y se fue."), "lo dijo, creo. y se fue.");
    assert_eq!(leer("Lo dijo —creo—. Y se fue."), "lo dijo, creo. y se fue.");
    assert_eq!(leer("Vino (ayer); creo."), "vino, ayer: creo.");
    assert_eq!(leer("Vino (ayer)..."), "vino, ayer...");
    // En medio de la oración sigue valiendo por una coma.
    assert_eq!(leer("Abre (por favor) la ventana."), "abre, por favor, la ventana.");
    assert_eq!(leer("Vino —dijo— ayer."), "vino, dijo, ayer.");
    comprobar("es-ES", &[("Lo dijo (creo). Y se fue.", &[COMA, FRASE]), ("Vino (ayer); creo.", &[COMA, PUNTO_Y_COMA])]);
    // Y el vocativo entre paréntesis acaba la frase.
    comprobar("it-IT", &[("Apri la finestra (signora).", &[BREVE]), ("Apri la finestra (signora) e aspetta.", &[COMA, COMA])]);
}

/// «Merci, monsieur.»: la frase que precede a una coletilla francesa dura y
/// se apaga como ante un punto. En la de Canadá, no ante la frase de decir.
#[test]
fn la_frase_anterior_del_frances_acaba_como_ante_un_punto() {
    let como_punto = |idioma: &str, texto: &str| clausulas(idioma, texto)[0].matiz.como_punto;
    for texto in ["Merci, monsieur.", "Merci, en effet.", "Merci, dit-il.", "Viens ici ! dit-il."] {
        assert!(como_punto("fr-FR", texto), "{texto}");
    }
    assert!(como_punto("fr-CA", "Merci, monsieur."));
    assert!(!como_punto("fr-CA", "Merci, dit-il."));
    assert!(!como_punto("fr-FR", "Merci, puis il part."));
    assert!(!como_punto("fr-FR", "\"Merci,\" puis il part."));
    assert!(!como_punto("es-ES", "Gracias, señora."));
    assert!(!como_punto("en-US", "Thanks, sir."));
}

/// «Stop, and go.»: la cláusula sabe si la que sigue empieza por una palabra
/// átona, que en el inglés británico apaga antes la «p» final.
#[test]
fn lo_que_sigue_empieza_por_palabra_atona() {
    let ante_atona = |texto: &str| clausulas("en-GB", texto)[0].matiz.ante_atona;
    for texto in ["Stop, and go.", "Stop, she told me.", "What? she replied.", "Stop... she came back."] {
        assert!(ante_atona(texto), "{texto}");
    }
    for texto in ["Stop, John.", "Stop, Mary told me.", "Stop, in fact.", "Stop, never."] {
        assert!(!ante_atona(texto), "{texto}");
    }
}

/// Las marcas con que la melodía reconoce la coletilla y lo que la precede.
#[test]
fn la_coletilla_queda_marcada() {
    let cls = clausulas("es-ES", "Abre la ventana, por favor.");
    assert!(cls[0].matiz.ante_coletilla && !cls[0].matiz.coletilla);
    assert!(cls[1].matiz.coletilla && !cls[1].matiz.ante_coletilla);
    let cls = clausulas("es-ES", "Abre la ventana, que hace calor.");
    assert!(!cls[0].matiz.ante_coletilla && !cls[1].matiz.coletilla);
    // La interrogación a la que la oración sigue se apaga como una coma.
    assert!(clausulas("es-ES", "¿Vienes? no lo sé.")[0].matiz.interior);
    assert!(!clausulas("es-ES", "¿Vienes? No lo sé.")[0].matiz.interior);
}
