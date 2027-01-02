//! Pruebas del español: cómo se lee cada tipo de texto.

use tiresias::idiomas;
use tiresias::motor::Config;
use tiresias::texto::normalizar;
use tiresias::voces::param;

fn leer_con(cfg: &Config, texto: &str) -> String {
    normalizar(texto, &cfg.ajustes, cfg.idioma, &cfg.diccionario, cfg.modo_caracter)
}

fn leer(texto: &str) -> String {
    leer_con(&Config::default(), texto)
}

#[test]
fn numeros_y_cantidades() {
    assert_eq!(leer("0"), "cero.");
    assert_eq!(leer("21"), "veintiuno.");
    assert_eq!(leer("101"), "ciento uno.");
    assert_eq!(leer("1.234"), "mil doscientos treinta y cuatro.");
    assert_eq!(leer("1.234,56"), "mil doscientos treinta y cuatro coma cincuenta y seis.");
    assert_eq!(leer("3,14"), "tres coma catorce.");
    assert_eq!(leer("3,05"), "tres coma cero cinco.");
    assert_eq!(leer("1.5"), "uno punto cinco.");
    assert_eq!(leer("1000000"), "un millón.");
    assert_eq!(leer("2500000"), "dos millones quinientos mil.");
    assert_eq!(leer("1000000000000"), "un billón.");
    assert_eq!(leer("-5"), "menos cinco.");
    assert_eq!(leer("007"), "cero cero siete.");
    assert_eq!(leer("100%"), "cien por ciento.");
    assert_eq!(leer("3 + 4 = 7"), "tres más cuatro igual siete.");
}

#[test]
fn numeros_enormes_no_fallan() {
    let t = leer("123456789012345678901234567890");
    assert!(t.starts_with("uno dos tres"));
    assert_eq!(leer("999999999999999999").split(' ').next(), Some("novecientos"));
}

#[test]
fn modos_de_numeros() {
    let mut c = Config::default();
    c.ajustes.fijar(param::NUMEROS, 1);
    assert_eq!(leer_con(&c, "2026"), "dos cero dos seis.");
    c.ajustes.fijar(param::NUMEROS, 2);
    assert_eq!(leer_con(&c, "2026"), "veinte veintiséis.");
    assert_eq!(leer_con(&c, "612345678"), "seis doce treinta y cuatro cincuenta y seis setenta y ocho.");
}

#[test]
fn fechas_y_horas() {
    assert_eq!(leer("12/11/2026"), "doce de noviembre de dos mil veintiséis.");
    assert_eq!(leer("2026-11-12"), "doce de noviembre de dos mil veintiséis.");
    assert_eq!(leer("1-1-99"), "uno de enero de mil novecientos noventa y nueve.");
    assert_eq!(leer("10:30"), "las diez y treinta.");
    assert_eq!(leer("10:00"), "las diez.");
    assert_eq!(leer("1:05"), "la una y cinco.");
    // Una fecha imposible se lee como números sueltos, sin fallar.
    assert_eq!(leer("32/13/2026"), "treinta y dos barra trece barra dos mil veintiséis.");
}

#[test]
fn monedas_y_unidades() {
    assert_eq!(leer("15,50 €"), "quince euros con cincuenta céntimos.");
    assert_eq!(leer("1 €"), "un euro.");
    assert_eq!(leer("21 €"), "veintiún euros.");
    assert_eq!(leer("1.000.000 €"), "un millón de euros.");
    assert_eq!(leer("$5"), "cinco dólares.");
    assert_eq!(leer("£200"), "doscientas libras.");
    assert_eq!(leer("5 km"), "cinco kilómetros.");
    assert_eq!(leer("1 kg"), "un kilogramo.");
    assert_eq!(leer("21 h"), "veintiuna horas.");
    assert_eq!(leer("20 °C"), "veinte grados centígrados.");
}

#[test]
fn ordinales_y_abreviaturas() {
    assert_eq!(leer("1º"), "primero.");
    assert_eq!(leer("2ª"), "segunda.");
    assert_eq!(leer("21º"), "vigésimo primero.");
    assert_eq!(leer("El Sr. Pérez"), "el señor pérez.");
    assert_eq!(leer("etc."), "etcétera.");
    assert_eq!(leer("Frutas, p. ej. peras."), "frutas, por ejemplo peras.");
    assert_eq!(leer("Vive en EE.UU. desde 2020."), "vive en estados unidos desde dos mil veinte.");
    assert_eq!(leer("A las 5 p.m. vuelvo."), "a las cinco pe eme vuelvo.");
    // Un punto seguido de otra frase no se toma por abreviatura doble.
    assert_eq!(leer("Hola Sr. Ana vino."), "hola señor ana vino.");
}

#[test]
fn siglas_y_compuestos() {
    assert_eq!(leer("DNI"), "de ene i.");
    assert_eq!(leer("PDF"), "pe de efe.");
    assert_eq!(leer("ONU"), "onu.");
    assert_eq!(leer("NVDA"), "ene uve de a.");
    // Una palabra de fuera conocida va entera; un compuesto cualquiera, por partes.
    assert_eq!(leer("TalkBack"), "talkback.");
    assert_eq!(leer("MiCasaAzul"), "mi casa azul.");
    let mut c = Config::default();
    c.ajustes.fijar(param::SIGLAS, 0);
    assert_eq!(leer_con(&c, "ONU"), "onu.");
}

#[test]
fn direcciones() {
    assert_eq!(leer("https://ejemplo.es"), "hache te te pe ese dos puntos barra barra ejemplo punto es.");
    assert_eq!(leer("ana.perez@gmail.com"), "ana punto perez arroba gmail punto com.");
    assert_eq!(leer("192.168.1.1"), "ciento noventa y dos punto ciento sesenta y ocho punto uno punto uno.");
    assert_eq!(leer("archivo.txt"), "archivo punto te equis te.");
    assert_eq!(leer("nvda.es"), "ene uve de a punto es.");
    assert_eq!(leer("la comunidad de nvda"), "la comunidad de ene uve de a.");
}

#[test]
fn puntuacion_y_entonacion() {
    assert_eq!(leer("¿Vienes?"), "vienes?");
    assert_eq!(leer("¿Cuándo llegas?"), "cuándo llegas¿?");
    assert_eq!(leer("¡Claro!"), "claro!");
    assert_eq!(leer("Bueno... no sé."), "bueno... no sé.");
    assert_eq!(leer("uno, dos; tres: cuatro"), "uno, dos: tres: cuatro.");
    assert_eq!(leer("?!?!"), "");
    assert_eq!(leer("...."), "");
}

#[test]
fn niveles_de_puntuacion() {
    let mut c = Config::default();
    c.ajustes.fijar(param::PUNTUACION, 0);
    assert_eq!(leer_con(&c, "a_b (c)"), "a b, ce.");
    c.ajustes.fijar(param::PUNTUACION, 1);
    assert_eq!(leer_con(&c, "a_b"), "a guion subrayado b.");
    c.ajustes.fijar(param::PUNTUACION, 2);
    assert_eq!(leer_con(&c, "(hola)"), "abrir paréntesis hola cerrar paréntesis.");
    c.ajustes.fijar(param::PUNTUACION, 3);
    assert_eq!(leer_con(&c, "sí, no."), "sí coma, no punto.");
}

#[test]
fn caracteres_sueltos() {
    assert_eq!(leer("a"), "a.");
    assert_eq!(leer("B"), "be.");
    assert_eq!(leer("ñ"), "eñe.");
    assert_eq!(leer("á"), "a con acento.");
    assert_eq!(leer("."), "punto.");
    assert_eq!(leer(","), "coma.");
    assert_eq!(leer(" "), "espacio.");
    assert_eq!(leer("\t"), "tabulador.");
    assert_eq!(leer("7"), "siete.");
    assert_eq!(leer("@"), "arroba.");
    assert_eq!(leer("("), "abrir paréntesis.");
    let mut c = Config::default();
    c.ajustes.fijar(param::DECIR_MAYUSCULA, 1);
    assert_eq!(leer_con(&c, "B"), "mayúscula be.");
    c.ajustes.fijar(param::DELETREO_FONETICO, 1);
    assert_eq!(leer_con(&c, "b"), "bravo.");
}

#[test]
fn deletreo_completo() {
    let mut c = Config::default();
    c.modo_caracter = true;
    assert_eq!(leer_con(&c, "sol"), "ese o ele");
    assert_eq!(leer_con(&c, "a b"), "a espacio be");
}

#[test]
fn emojis() {
    assert_eq!(leer("😀"), "cara sonriendo.");
    assert_eq!(leer("Hola 😀"), "hola cara sonriendo.");
    assert_eq!(leer("👍🏽"), "pulgar hacia arriba tono de piel medio.");
    assert_eq!(leer("🇪🇸"), "bandera españa.");
    assert_eq!(leer("👨‍👩‍👧‍👦"), "familia hombre mujer niña niño.");
    assert_eq!(leer("😂😂😂"), "cara llorando de risa tres veces.");
    assert_eq!(leer("❤️"), "corazón rojo.");
    let mut c = Config::default();
    c.ajustes.fijar(param::TONOS_PIEL, 0);
    assert_eq!(leer_con(&c, "👍🏽"), "pulgar hacia arriba.");
    c.ajustes.fijar(param::EMOJIS, 0);
    assert_eq!(leer_con(&c, "Hola 😀"), "hola.");
    c.ajustes.fijar(param::EMOJIS, 1);
    c.ajustes.fijar(param::REPETICIONES, 0);
    assert_eq!(leer_con(&c, "😂😂"), "cara llorando de risa cara llorando de risa.");
}

#[test]
fn tabla_de_emojis_completa() {
    for l in idiomas::lista() {
        assert!(l.emojis().len() > 4000, "{} tiene pocos emojis", l.codigo());
    }
}

#[test]
fn diccionario_del_usuario() {
    let mut c = Config::default();
    assert_eq!(c.cargar_diccionario("# comentario\nnvda = ene uve de a\n\nGitHub=guit jab\nmal\n"), 2);
    assert_eq!(leer_con(&c, "Uso NVDA y github."), "uso ene uve de a y guit jab.");
}

#[test]
fn ordenes_incrustadas() {
    let cfg = Config::default();
    let cls = tiresias::texto::analizar("uno \u{1b}{i=7}dos\u{1b}{p=300} tres\u{1b}{i=8}", &cfg.ajustes, cfg.idioma, &cfg.diccionario, false);
    let marcas: Vec<i32> = cls.iter().flat_map(|c| c.marcas.iter().map(|m| m.1)).collect();
    assert_eq!(marcas, vec![7, 8]);
    assert!(cls.iter().any(|c| c.pausa_ms == 300.0));
    // Un ESC suelto o una orden mal formada no rompen nada.
    assert_eq!(leer("a\u{1b}b \u{1b}{ c"), "a b, c.");
    // Cambio de idioma dentro del texto.
    assert_eq!(leer("dos \u{1b}{l=en}two\u{1b}{l=} dos").matches("dos").count(), 2);
}

#[test]
fn variante_americana() {
    let mut c = Config::default();
    assert!(c.fijar_idioma("es_MX"));
    assert_eq!(leer_con(&c, "1,234.56"), "mil doscientos treinta y cuatro punto cincuenta y seis.");
    assert_eq!(leer_con(&c, "1/5/2026"), "primero de mayo de dos mil veintiséis.");
    assert!(c.fijar_idioma("es-AR"));
    assert_eq!(c.idioma.codigo(), "es-AR");
    assert!(c.fijar_idioma("es-GT"));
    assert_eq!(c.idioma.codigo(), "es-MX");
    assert!(c.fijar_idioma("es"));
    assert_eq!(c.idioma.codigo(), "es-ES");
    assert!(!c.fijar_idioma("xx"));
}

#[test]
fn pronunciacion() {
    use tiresias::fonemas::Seg;
    let es = idiomas::buscar("es-ES").unwrap();
    let afi = |w: &str| -> String {
        let mut v: Vec<Seg> = Vec::new();
        es.fonemas(w, &mut v);
        v.iter().map(|s| format!("{}{}", if s.acento == 1 { "ˈ" } else { "" }, s.fon.afi())).collect()
    };
    assert_eq!(afi("casa"), "kˈasa");
    assert_eq!(afi("queso"), "kˈeso");
    assert_eq!(afi("guitarra"), "gitˈara");
    assert_eq!(afi("pingüino"), "piŋgwˈino");
    assert_eq!(afi("zapato"), "θapˈato");
    assert_eq!(afi("cielo"), "θjˈelo");
    assert_eq!(afi("lluvia"), "ʝˈuβja");
    assert_eq!(afi("niño"), "nˈiɲo");
    assert_eq!(afi("perro"), "pˈero");
    assert_eq!(afi("pero"), "pˈeɾo");
    assert_eq!(afi("rosa"), "rˈosa");
    assert_eq!(afi("enredo"), "enrˈeðo");
    assert_eq!(afi("país"), "paˈis");
    assert_eq!(afi("ahora"), "aˈoɾa");
    assert_eq!(afi("hoy"), "ˈoj");
    assert_eq!(afi("buey"), "bwˈej");
    assert_eq!(afi("ciudad"), "θjuðˈað");
    assert_eq!(afi("reloj"), "relˈox");
    assert_eq!(afi("canción"), "kanθjˈon");
    assert_eq!(afi("árbol"), "ˈaɾβol");
    assert_eq!(afi("examen"), "eksˈamen");
    assert_eq!(afi("méxico"), "mˈexiko");
    assert_eq!(afi("un"), "ˈun");
    assert_eq!(afi("tengo"), "tˈeŋgo");
    assert_eq!(afi("invierno"), "imbjˈeɾno");
    let mx = idiomas::buscar("es-MX").unwrap();
    let mut v: Vec<Seg> = Vec::new();
    mx.fonemas("zapato", &mut v);
    assert_eq!(v[0].fon.afi(), "s");
}

#[test]
fn palabras_de_programar_y_hache_final() {
    let fonemas = |idioma: &str, texto: &str| -> String {
        let mut m = tiresias::motor::Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        let c = &m.config;
        let mut s = String::new();
        for cl in tiresias::texto::analizar(texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter) {
            for x in &cl.segs {
                if x.acento == 1 {
                    s.push('ˈ');
                }
                s.push_str(&format!("{:?} ", x.fon));
            }
        }
        s
    };
    assert_eq!(leer("__init__"), "guion subrayado guion subrayado init guion subrayado guion subrayado.");
    for idioma in ["es-ES", "es-MX"] {
        // «wxPython» es una sola palabra, y «python» se lee como se escribe.
        assert_eq!(fonemas(idioma, "wxPython"), fonemas(idioma, "wxpython"));
        assert_eq!(fonemas(idioma, "python"), fonemas(idioma, "piton"));
        // La hache muda del final no se lleva el acento.
        for con in ["Hannah", "Sarah", "Noah", "Deborah"] {
            let quitada = con.trim_end_matches('h').to_lowercase();
            assert_eq!(fonemas(idioma, con), fonemas(idioma, &quitada), "{con}");
        }
    }
}

#[test]
fn la_sh_sigue_el_ajuste_de_extranjerismos() {
    let fonemas = |idioma: &str, texto: &str, extranjerismos: i32| -> String {
        let mut m = tiresias::motor::Motor::nuevo();
        assert!(m.config.fijar_idioma(idioma));
        m.config.ajustes.fijar(tiresias::voces::param::EXTRANJERISMOS, extranjerismos);
        let c = &m.config;
        tiresias::texto::analizar(texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)
            .iter()
            .map(|cl| cl.rasgos.transcripcion(&cl.segs))
            .collect()
    };
    for palabra in ["share", "show", "flash", "sushi", "shopping"] {
        // Con el ajuste de fábrica, sonido inglés; apagado, la ese de siempre en España.
        assert!(fonemas("es-ES", palabra, 1).contains('ʃ'), "{palabra}");
        assert!(!fonemas("es-ES", palabra, 0).contains('ʃ'), "{palabra}");
        assert!(fonemas("es-MX", palabra, 0).contains('ʃ'), "{palabra}");
    }
    // «Audible» también es una palabra española.
    assert_eq!(fonemas("es-ES", "audible", 1), fonemas("es-ES", "audible", 0));
}
