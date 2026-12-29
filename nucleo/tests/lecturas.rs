//! Lectura de frases en los idiomas con lectura aprendida: palabras que se
//! escriben igual y se dicen de dos maneras, formas débiles y enlaces.

use tiresias::fonemas::transcripcion;
use tiresias::motor::Config;
use tiresias::texto::analizar;

fn leer(idioma: &str, texto: &str) -> String {
    let mut c = Config { idioma: tiresias::idiomas::buscar(idioma).unwrap(), ..Config::default() };
    c.ajustes.fijar(tiresias::voces::param::ABREVIATURAS, tiresias::voces::lectura::COMPLETA);
    let cl = analizar(texto, &c.ajustes, c.idioma, &c.diccionario, false);
    cl.iter().map(|x| transcripcion(&x.segs)).collect::<Vec<_>>().join(" | ")
}

fn comprobar(idioma: &str, casos: &[(&str, &str)]) {
    let mal: Vec<String> = casos
        .iter()
        .filter_map(|&(texto, esperada)| {
            let leida = leer(idioma, texto);
            (leida != esperada).then(|| format!("{texto} {leida} (se esperaba {esperada})"))
        })
        .collect();
    assert!(mal.is_empty(), "{idioma}, lecturas distintas:\n{}", mal.join("\n"));
}

#[test]
fn ingles() {
    // Nombre y verbo que se escriben igual.
    comprobar("en-US", &[
        ("Record the screen.", "ɹɨkˈɔɹd ðɨ skɹˈin"),
        ("The record.", "ðɨ ɹˈɛkɝd"),
        ("Object navigation", "ˈɑbdʒɨkt nˌævɨgˈeʃɨn"),
        ("Use of", "jˈus ˈʌv"),
        ("Live region", "lˈaˌjv ɹˈidʒən"),
        ("Mark as read", "mˈɑɹk əz ɹˈɛd"),
        ("I want to go.", "aˌj wˈɑnt tə gˈo"),
        ("the end", "ði ˈɛnd"),
        // «Read» es pasado tras el sujeto, salvo con auxiliar o conjunción.
        ("He read the letter.", "hi ɹˈɛd ðɨ lˈɛɾɝ"),
        ("I will read it.", "aˌj wɨl ɹˈiɾ ɨt"),
        ("if you read this", "ɪf ju ɹˈid ðˈɪs"),
        ("Read more", "ɹˈid mˈɔɹ"),
        // Las que dependen de la palabra de al lado o de la mayúscula.
        ("lead paint", "lˈɛd pˈent"),
        ("Lead the way", "lˈid ðɨ wˈe"),
        ("Bow down.", "bˈaˌw dˈaˌwn"),
        ("a bow and arrow", "ə bˈo ənd ˈeɹo"),
        ("He wound up in jail.", "hi wˈaˌwnd ˈʌp ɨn dʒˈel"),
        ("wound care", "wˈund kˈeɹ"),
        ("I am content.", "aˌj əm kɨntˈɛnt"),
        ("Main content", "mˈen kˈɑntˌɛnt"),
        ("the Polish flag", "ðɨ pˈolɨʃ flˈæg"),
        ("Polish the shoes.", "pˈɑlɨʃ ðɨ ʃˈuz"),
        ("Send your resume.", "sˈɛnd jɝ ɹˈɛzəmˌe"),
        ("the resume button", "ðɨ ɹɨzˈum bˈʌʔn̩"),
        ("navigator object to", "nˈævɨgˌeɾɝ ˈɑbdʒɨkt tˈu"),
        ("The lives of saints.", "ðɨ lˈaˌjvz əv sˈents"),
        // «To» según la vocal que siga.
        ("Talk to a friend.", "tˈɔk tu ə fɹˈɛnd"),
        ("To add.", "tɨ ˈæd"),
        ("Law and order.", "lˈɔ ənd ˈɔɹɾɝ"),
    ]);
    // La erre que solo suena ante vocal, y la que en el Reino Unido enlaza sin estar escrita.
    comprobar("en-GB", &[
        ("car alarm", "kˈɑɹ əlˈɑm"),
        ("the far end", "ðə fˈɑɹ ˈɛnd"),
        ("Law and order.", "lˈɔɹ ənd ˈɔdə"),
        ("The camera is on.", "ðə kˈæmɹəɹ ɨz ˈɔn"),
        ("To add.", "tu ˈæd"),
    ]);
}

#[test]
fn preguntas_que_bajan() {
    use tiresias::acustica::Tonema;
    let tono = |modo: i32, idioma: &str, t: &str| {
        let mut c = Config { idioma: tiresias::idiomas::buscar(idioma).unwrap(), ..Config::default() };
        c.ajustes.fijar(tiresias::voces::param::PREGUNTAS, modo);
        analizar(t, &c.ajustes, c.idioma, &c.diccionario, false).last().unwrap().tonema
    };
    for (i, t) in [
        ("en-US", "What's new?"), ("en-US", "Where're you going?"), ("en-GB", "Who's there?"), ("es-ES", "¿Qué es esto?"),
        ("es-ES", "¿Para qué sirve?"), ("it-IT", "Quando parti?"), ("pt-BR", "O que é isso?"), ("fr-FR", "Où es-tu ?"),
        ("de-DE", "Was ist das?"), ("fi-FI", "Mitä kuuluu?"), ("ca-ES", "Què vols?"), ("gl-ES", "Que queres?"), ("eu-ES", "Nor da?"),
    ] {
        assert_eq!(tono(0, i, t), Tonema::InterrogacionParcial, "{i}: {t}");
        // Como en Reloq-C, en inglés de Estados Unidos y en alemán suben todas si no se pide otra cosa.
        let suben = matches!(i, "en-US" | "de-DE");
        assert_eq!(tono(2, i, t) == Tonema::Interrogacion, suben, "{i}: {t}");
    }
    for (i, t) in [("en-US", "Is it new?"), ("es-ES", "¿Es esto?"), ("it-IT", "Parti domani?"), ("pt-BR", "É isso?"), ("de-DE", "Darfst du das?")] {
        assert_eq!(tono(0, i, t), Tonema::Interrogacion, "{i}: {t}");
    }
}

#[test]
fn aleman() {
    comprobar("de-DE", &[
        ("Der Weg.", "deʁ vˈek"),
        ("Geh weg!", "gˈe vˈɛk"),
        ("Das Buch und die Bücher.", "das bˈux ʊnt di bˈyçʌ"),
        ("Überschrift Ebene 2", "ˈybʌʃʁˌɪft ˈebənə tsvˈaˌj"),
        // El verbo modal lleva el acento de la frase cuando lo demás es débil.
        ("Das kann ich nicht.", "das kˈan ɪç nɪçt"),
        ("Darfst du das?", "dˈaʁfst du das"),
    ]);
}

#[test]
fn italiano() {
    comprobar("it-IT", &[
        ("Ho capito.", "ɔ kapˈito"),
        ("Lui legge.", "lˈui lˈɛdʒːe"),
        ("La legge.", "la lˈedʒːe"),
        ("C'è l'amico.", "tʃˈɛ lamˈiko"),
        // El acento escrito manda: «àncora» y «ancora», «prìncipi» y «principi».
        ("àncora", "ˈankoɾa"),
        ("ancora", "ankˈoɾa"),
        ("prìncipi", "pɾˈintʃipi"),
        ("dell'àncora", "delːˈankoɾa"),
        ("pèsca", "pˈɛska"),
        ("nòcciolo", "nˈɔtʃːolo"),
        // Nombre o verbo según lo que siga.
        ("Legge di bilancio.", "lˈedʒːe di bilˈantʃo"),
        ("Legge il testo.", "lˈɛdʒːe il tˈɛsto"),
        // Condicionales, acentos y apellidos ingleses.
        ("Saprei.", "sapɾˈɛi"),
        ("Verrei.", "verˈɛi"),
        ("Metterei.", "metːeɾˈɛi"),
        ("Accetta il valore.", "atʃːˈɛtːa il valˈoɾe"),
        ("Il circuito.", "il tʃiɾkˈuito"),
        ("La valuta.", "la valˈuta"),
        ("Johnson.", "dʒˈɔnson"),
        ("Hamilton.", "ˈamilton"),
        ("Canton.", "kantˈon"),
        // El demostrativo ante «di» y el «quando» que pregunta llevan acento.
        ("Quello di ieri.", "kwˈelːo di jˈɛɾi"),
        ("Quando parti?", "kwˈando pˈaɾti"),
        ("Quando arrivo, mangio.", "kwando arˈivo | mˈandʒo"),
    ]);
}

#[test]
fn portugues() {
    comprobar("pt-BR", &[
        ("O jogo.", "u ʒˈogu"),
        ("Eu jogo.", "ew ʒˈɔgu"),
        ("Os jogos.", "uz ʒˈɔgus"),
        ("Eu gosto do gosto.", "ew gˈɔstu du gˈostu"),
        ("Os amigos.", "uz amˈigus"),
        ("O que é isso?", "u kˈe ɛ ˈisu"),
        ("A sede da empresa.", "a sˈɛdʒi da ɛ̃pɾˈeza"),
        ("Tenho sede.", "tˈeɲu sˈedʒi"),
    ]);
}

#[test]
fn espanol() {
    // «No» va con acento o sin él según la frase, y «muy», «uno» o «dentro»
    // pierden el suyo, como en la voz de referencia.
    comprobar("es-ES", &[
        ("No hay red.", "nˈo ˈaj rˈeð"),
        ("No seleccionado.", "no selekθjonˈaðo"),
        ("No se puede abrir.", "no se pwˈeðe aβɾˈiɾ"),
        ("Todavía no hay red.", "toðaβˈia no ˈaj rˈeð"),
        ("Creo que no.", "kɾˈeo ke no"),
        ("No.", "nˈo"),
        ("No es muy importante.", "nˈo ˈez muj impoɾtˈante"),
        ("Cada uno tiene lo suyo.", "kˈaða uno tjˈene lo sˈuʝo"),
        ("Está dentro de la caja.", "estˈa ðentɾo ðe la kˈaxa"),
        // La «y» inicial es suave tras vocal y fuerte tras consonante o tras otra «y».
        ("Una yegua.", "una ʝˈeɣwa"),
        ("Y yo.", "i ʝˈo"),
        ("Con yeso.", "kon ʝːˈeso"),
        ("Voy yo.", "bˈoj ʝːˈo"),
    ]);
    comprobar("es-MX", &[("No seleccionado.", "no seleksjonˈaðo"), ("No hay red.", "nˈo ˈaj rˈeð"), ("Una yegua.", "una jˈeɣwa")]);
}

#[test]
fn fuerza_en_la_frase() {
    // Palabras pequeñas fuertes o débiles según la frase, como en la voz de referencia.
    comprobar("en-US", &[
        ("What is it?", "wˈʌɾ ˈɪz ɨt"),
        ("I know what it is.", "aˌj nˈo wʌɾ ɨɾ ˈɪz"),
        ("Did he go?", "dɪɾ i gˈo"),
        ("We have to go.", "wi hæf tə gˈo"),
        ("I used to live there.", "aˌj jˈust tɨ lˈɪv ðˈeɹ"),
        ("Look at it.", "lˈʊk æɾ ɨt"),
        ("Press it, and then release it.", "pɹˈɛs ɨt | æn ðˈɛn ɹɨlˈis ɨt"),
        ("It works from anywhere.", "ɨt wˈɝks fɹʌm ˈɛniwˌeɹ"),
        ("How are you?", "haˌw ɑɹ jˈu"),
        ("This is it.", "ðˈɪs ɨz ˈɪt"),
        ("Do you know?", "du ju nˈo"),
        ("them", "ðˈɛm"),
        ("was", "wˈʌz"),
        ("an", "ˈæn"),
    ]);
    comprobar("de-DE", &[("Er geht mit mir.", "eʁ gˈet mɪt mˈiʁ"), ("Was ist das?", "vas ɪst dˈas")]);
    comprobar("it-IT", &[("Cos'è?", "kozˈɛ"), ("Dov'è la chiave?", "dovˈɛ la kjˈave")]);
    // En portugués la «s» final se sonoriza también ante una palabra de fuera.
    comprobar("pt-BR", &[("Um deles.", "ˈũ dˈelis"), ("Outros apps.", "ˈowtɾuz ˈɛpis"), ("Acesse o menu.", "asˈɛsi u menˈu")]);
    comprobar("fi-FI", &[("Tämä on hyvä.", "tæmæ on hˈyvæ"), ("Minä näin sen eilen.", "minæ nˈæˌjn sen ˈeˌjlen")]);
}

#[test]
fn frances_segun_la_frase() {
    // Enlaces que dependen de la cláusula entera, no solo de las dos palabras.
    comprobar("fr-FR", &[
        ("Il peut aussi venir.", "il pˈøt osˈi vœnˈiʁ"),
        ("Il peut aussi.", "il pˈø osˈi"),
        ("Il n'est plus annoncé.", "il nɛ plˈy ˌanɔ̃sˈe"),
        ("Il n'est plus annoncé par la commande.", "il nɛ plˈyz ˌanɔ̃sˈe paʁ la kɔmˈɑ̃d"),
        ("Les gestes effectués.", "le ʒˈɛstz ˌefɛktɥˈe"),
        ("Les gestes effectués sur un bord.", "le ʒˈɛst ˌefɛktɥˈe syʁ ɛ̃ bˈɔʁ"),
        ("Chez elle.", "ʃez ˈɛl"),
        ("Tout ou rien.", "tˈu u ʁjˈɛ̃"),
        ("Un ou deux.", "ˈɛ̃ u dˈø"),
        ("Nous sommes ici.", "nu sˈɔmz isˈi"),
        // La «e» final tras dos consonantes.
        ("Lorsque vous partez.", "lˈɔʁskə vu paʁtˈe"),
        ("Le texte lu.", "lœ tˈɛkst lˈy"),
        ("Il reste dix jours.", "il ʁˈɛstə dˈi ʒˈuʁ"),
        ("La porte verte.", "la pˈɔʁtə vˈɛʁt"),
    ]);
    // En Canadá la palabra sin acento de frase pierde la vocal larga, y la
    // «e» final solo se oye entre dos líquidas.
    comprobar("fr-CA", &[
        ("Dois-je continuer ?", "dwˈaʒ kˌɔ̃tsinɥˈe"),
        ("Il est encore là.", "ɪl ɛt ɑ̃kˈɔʁ lˈɑ"),
        ("Pas encore.", "pɑz ɑ̃ːkˈɔːʁ"),
        ("Il est toujours là.", "ɪl ɛ tuʒˈʊʁ lˈɑ"),
        ("À peu près.", "a pø pʁˈɛ"),
        ("Les fenêtres ouvertes.", "le fœnˈɛːtʁz uvˈɛʁt"),
        ("Les autres amis.", "lez ˈoːtʁəz amˈi"),
        ("Il parle lentement.", "ɪl pˈaʁlə lɑ̃ːtmˈɑ̃ː"),
        ("Il ouvre la porte.", "ɪl ˈuːvʁə la pˈɔʁt"),
        ("L'un d'eux est parti.", "lˈœ̃ː dˈøː ɛ paʁtsˈi"),
        ("Nous allons partir.", "nuz alˈɔ̃ paʁtsˈiːʁ"),
        ("Nous y allons.", "nuz i alˈɔ̃ː"),
    ]);
}

#[test]
fn frances() {
    // El verbo y el pronombre con guion se enlazan siempre; el pronombre, con lo de detrás, nunca.
    comprobar("fr-FR", &[
        ("Est-ce que tu viens ?", "ɛs kœ ty vjˈɛ̃"),
        ("Faut-il redémarrer ?", "fˈot ˈil ʁˌœdemaʁˈe"),
        ("Y a-t-il un fichier ?", "i a tˈil ɛ̃ fiʃjˈe"),
        ("Vont-ils arriver ?", "vˈɔ̃t ˈil ˌaʁivˈe"),
        ("Allez-y.", "alˈez ˈi"),
        ("Mis à jour.", "mˈiz a ʒˈuʁ"),
        ("Un fichier non assigné.", "ɛ̃ fiʃjˈe nɔn ˌasiɲˈe"),
        ("Où est le fichier ?", "ˈu ɛ lœ fiʃjˈe"),
        ("Les touches de navigation.", "le tˈuʃ dœ nˌavigasjˈɔ̃"),
        ("Internet Explorer.", "ˌɛ̃tɛʁnˈɛt ɛksplɔʁˈœʁ"),
        ("Explorer le dossier.", "ˌɛksplɔʁˈe lœ dɔsjˈe"),
    ]);
    // En Canadá la «e» final solo suena entre dos líquidas y los números van a su manera.
    comprobar("fr-CA", &[
        ("La table blanche.", "la tˈabl blˈɑ̃ːʃ"),
        ("Suivre la page.", "sɥˈiːvʁə la pˈaːʒ"),
        ("Quand il pleut.", "kˈɑ̃ːts ɪl plˈøː"),
        ("Voici 22 fichiers.", "vwasˈi vɛ̃ːndˈøː fiʃjˈe"),
        ("Voici 77 fichiers.", "vwasˈi swˌasɑ̃ndzisˈɛt fiʃjˈe"),
        ("Voici 500 fichiers.", "vwasˈi sˈɛ̃ːk sˈɑ̃ː fiʃjˈe"),
        ("Voici 6 fichiers.", "vwasˈi sˈi fiʃjˈe"),
    ]);
}

#[test]
fn frances_doble_lectura() {
    // Se escriben igual y suenan distinto según la frase.
    comprobar("fr-FR", &[
        ("Je me sens bien.", "ʒœ mœ sˈɑ̃ bjˈɛ̃"),
        ("Le sens.", "lœ sˈɑ̃s"),
        ("Lis ce texte.", "lˈi sœ tˈɛkst"),
        ("La vis.", "la vˈis"),
        ("vis-à-vis", "vˈiz a vˈi"),
        ("les os", "lez ˈo"),
        ("un os", "ɛ̃n ˈɔs"),
        ("Jean Dupont", "ʒˈɑ̃ dypˈɔ̃"),
        ("un jean", "ɛ̃ dʒˈin"),
        ("En fait.", "ɑ̃ fˈɛt"),
        ("Il en fait trop.", "il ɑ̃ fˈɛ tʁˈo"),
        ("Non plus.", "nɔ̃ plˈy"),
        ("Deux plus deux.", "dˈø plˈys dˈø"),
        ("Il n'y a plus que deux fichiers.", "il ni a plˈy kœ dˈø fiʃjˈe"),
        ("À l'est de Paris.", "a lˈɛst dœ paʁˈi"),
        ("Il l'est.", "il lˈɛ"),
        ("Ils sont tous là.", "il sɔ̃ tˈus lˈa"),
        ("tous les fichiers", "tˈu le fiʃjˈe"),
        ("des mentions", "de mɑ̃sjˈɔ̃"),
        ("fils électriques", "fˈil ˌelɛktʁˈik"),
        ("un fils", "ɛ̃ fˈis"),
    ]);
    // Los nombres y adjetivos en «-ent» y «-tions» que también son verbos.
    comprobar("fr-FR", &[
        ("Les gens qui ferment.", "le ʒˈɑ̃ ki fˈɛʁm"),
        ("Ils président.", "il pʁezˈid"),
        ("Le président.", "lœ pʁˌezidˈɑ̃"),
        ("Un excellent repas.", "ɛ̃n ˌɛksɛlˈɑ̃ ʁœpˈa"),
        ("Nous portions.", "nu pɔʁtjˈɔ̃"),
        ("Les portions.", "le pɔʁsjˈɔ̃"),
        ("Il ne peut pas supporter ça.", "il nœ pˈø pˈa sˌypɔʁtˈe sˈa"),
        ("Le supporter.", "lœ sˌypɔʁtˈɛʁ"),
    ]);
}

#[test]
fn frances_enlaces() {
    comprobar("fr-FR", &[
        ("Quand est-ce que tu viens ?", "kɑ̃t ˈɛs kœ ty vjˈɛ̃"),
        ("Quand est-il parti ?", "kˈɑ̃ ɛt il paʁtˈi"),
        ("À quelle heure ?", "a kˈɛl ˈœʁ"),
        ("Quelles options ?", "kɛlz ɔpsjˈɔ̃"),
        ("Quelle est la date ?", "kˈɛl ɛ la dˈat"),
        ("Il est tard il faut partir.", "il ɛ tˈaʁ il fˈo paʁtˈiʁ"),
        ("Quand il arrive.", "kˈɑ̃t il aʁˈiv"),
        ("dans et hors", "dɑ̃z e ˈɔʁ"),
        ("vous et moi", "vˈu e mwˈa"),
        ("huit et neuf", "ɥˈit e nˈœf"),
        ("de haut en bas", "dœ ˈot ɑ̃ bˈa"),
        ("cinq cents", "sˈɛ̃ sˈɑ̃"),
        ("les ouistitis", "le wˌistitˈi"),
    ]);
    comprobar("fr-CA", &[
        ("Quand est-ce que tu viens ?", "kɑ̃t ˈɛs kə tsy vjˈɛ̃ː"),
        ("Quelles options ?", "kˈɛlz ɔpsjˈɔ̃ː"),
        ("À quelle heure ?", "a kˈɛl ˈœːʁ"),
        ("Dois-je continuer ?", "dwˈaʒ kˌɔ̃tsinɥˈe"),
        ("tous types de fichiers", "tˈʊs tsˈɪp də fiʃjˈe"),
        ("nous portions", "nu pɔʁtsjˈɔ̃ː"),
        ("Aujourd'hui.", "ˌoʒuʁdzɥˈi"),
        ("Ils vent.", "ɪl vˈɑ̃ː"),
    ]);
}

#[test]
fn aleman_compuestos_de_braille() {
    comprobar("de-DE", &[
        ("Braillezeile", "bʁˈaˌjlətsˌaˌjlə"), ("Braillezeilen", "bʁˈaˌjlətsˌaˌjlən"),
        ("Brailleschrift", "bʁˈaˌjləʃʁˌɪft"), ("Brailletabelle", "bʁˈaˌjlətabˌɛlə"),
    ]);
}

#[test]
fn aleman_compuestos_con_guion() {
    // Son una sola palabra: el acento principal va en la primera parte y las
    // demás lo llevan secundario; las palabras pequeñas de dentro, ninguno.
    comprobar("de-DE", &[
        ("Die Braille-Zeile ist an.", "di bʁˈaˌjlətsˌaˌjlə ɪst ˈan"),
        ("Die Schritt-für-Schritt-Anleitung ist da.", "di ʃʁˈɪtfyʁʃʁˌɪtˌanlˌaˌjtʊŋ ɪst dˈɑ"),
        ("Die Ein-Buchstaben-Navigation hilft.", "di ˈaˌjnbuxʃtˌɑbənːˌavigatsjˌon hˈɪlft"),
        ("Nicht-öffentliche Daten.", "nˈɪçtˌœfəntlɪçə dˈɑtən"),
        // Dos consonantes iguales se dicen como una larga.
        ("Die Alt-Taste halten.", "di ˈaltːˌastə hˈaltən"),
        // De la sigla solo se une la última letra; el número va aparte.
        ("Die PDF-Datei öffnen.", "di pˈe dˈe ˈɛfdatˌaˌj ˈœfnən"),
        ("Die 5-Tage-Woche kommt.", "di fˈɨnf tˈɑgəvˌɔxə kˈɔmt"),
        // Unos pocos pares llevan el acento principal en la segunda parte.
        ("Ein rot-grünes Licht.", "aˌjn ʁˌotgʁˈynəs lˈɪçt"),
        ("Baden-Württemberg ist groß.", "bˌɑdənvˈɨʁtəmbˌɛʁk ɪst gʁˈos"),
        // La media palabra con el guion colgando lleva su acento.
        ("Die Vor- und Nachteile sind klar.", "di fˈoʁ ʊnt nˈɑxtˌaˌjlə zɪnt klˈɑʁ"),
    ]);
}

#[test]
fn guiones_segun_el_idioma() {
    // El guion suelto entre espacios y los paréntesis cortan como una coma en
    // todos los idiomas.
    comprobar("es-ES", &[
        ("Menú - Archivo.", "menˈu | aɾtʃˈiβo"),
        ("El archivo (el nuevo) no abre.", "el aɾtʃˈiβo | el nwˈeβo | nˈo ˈaβɾe"),
        // En español también el guion pegado a una sola palabra, que hace de raya.
        ("El archivo -el nuevo- no abre.", "el aɾtʃˈiβo | el nwˈeβo | nˈo ˈaβɾe"),
        ("Los pre- y postoperatorios.", "los pɾˈe | i postopeɾatˈoɾjos"),
        ("Usa la opción -v para ver más.", "ˈusa la opθjˈon | ˈuβe paɾa βˈeɾ mˈas"),
        // El signo de un número y el intervalo no son rayas.
        ("Hace -5 grados.", "ˈaθe mˈenos θˈiŋko ɣɾˈaðos"),
        ("Páginas 3-5.", "pˈaxinas tɾˈes a θˈiŋko"),
        // El signo que abre en mitad de la frase corta como una coma.
        ("Entonces ¿vienes?", "entˈonθes | bjˈenes"),
        ("Bueno ¡vamos!", "bwˈeno | bˈamos"),
    ]);
    comprobar("ca-ES", &[
        ("L'arxiu -el nou- no obre.", "lʌɾʃˈiw | ʌl nˈɔw | nˈo ˈɔβɾʌ"),
    ]);
    // En las demás lenguas ese guion no se oye.
    comprobar("en-US", &[
        ("Menu - File.", "mˈɛnju | fˈaˌjl"),
        ("The file (the new one) does not open.", "ðɨ fˈaˌjl | ðɨ nˈu wˈʌn | dʌz nˈɑɾ ˈopən"),
        ("The file -the new one- does not open.", "ðɨ fˈaˌjl ðɨ nˈu wˈʌn dʌz nˈɑɾ ˈopən"),
        ("Use the option -v to see more.", "jˈuz ði ˈɑpʃɨn vˈi ɾə sˈi mˈɔɹ"),
        ("The in- and output are slow.", "ði ˈɪn ənd ˈaˌwtpˌʊɾ ɑɹ slˈo"),
    ]);
    comprobar("de-DE", &[
        ("Menü - Datei.", "menˈy | datˈaˌj"),
        ("Die Datei -die neue- öffnet nicht.", "di datˈaˌj di nˈɔˌjə ˈœfnət nɪçt"),
    ]);
    comprobar("it-IT", &[
        ("Il file -quello nuovo- non si apre.", "il fˈajl kwelːo nwˈɔvo nˈɔn si ˈapɾe"),
        ("I pre- e postoperatori sono lunghi.", "i pɾˈɛ e postopeɾatˈoɾi sˈono lˈungi"),
    ]);
    comprobar("pt-BR", &[
        ("O arquivo -o novo- não abre.", "u aɾkˈivu u nˈovu nɑ̃ˌw ˈabɾi"),
    ]);
    comprobar("fi-FI", &[
        ("Tiedosto -se uusi- ei aukea.", "tˈiedosto se ˈuːsi ˈeˌj ˈɑˌwkeɑ"),
        ("Meno- ja paluulippu maksaa.", "mˈeno jɑ pˈɑluːlˌipːu mˈɑksɑː"),
    ]);
    comprobar("fr-FR", &[
        ("Le fichier -le nouveau- ne s'ouvre pas.", "lœ fiʃjˈe lœ nuvˈo nœ sˈuvʁə pˈa"),
        ("Les sous- et sur-estimations sont rares.", "le suz e syʁ ˌɛstimasjˈɔ̃ sɔ̃ ʁˈaʁ"),
    ]);
}

#[test]
fn frances_palabritas_que_se_funden() {
    comprobar("fr-FR", &[
        // «Ne» pierde la vocal tras el pronombre: «je ne» [ʒœn].
        ("Je ne sais pas.", "ʒœn sˈɛ pˈa"),
        ("Je ne peux pas le croire.", "ʒœn pˈø pˈa lœ kʁwˈaʁ"),
        ("Ça ne marche pas.", "sˈan mˈaʁʃə pˈa"),
        ("Cela ne va pas.", "sœlˈan vˈa pˈa"),
        // No tras «il», ni ante una forma con apóstrofo, ni ante otra «n», ni
        // cuando el pronombre ya ha perdido su vocal.
        ("Il ne sait pas.", "il nœ sˈɛ pˈa"),
        ("Je ne l'ai pas.", "ʒœ nœ le pˈa"),
        ("Je ne nie pas.", "ʒœ nœ nˈi pˈa"),
        ("Dis-je ne pas venir ?", "dˈiʒ nœ pˈa vœnˈiʁ"),
        // «Pas de», «pas le» y «beaucoup de» ante nombre o adjetivo.
        ("Il n'a pas de chance.", "il na pˈad ʃˈɑ̃s"),
        ("Ce n'est pas le cas.", "sœ nɛ pˈal kˈa"),
        ("Il n'a pas de changement.", "il na pˈad ʃɑ̃ʒmˈɑ̃"),
        ("Il n'a pas de rendez-vous.", "il na pˈad ʁɑ̃dˈe vˈu"),
        ("Il y a beaucoup de monde.", "il i a bokˈud mˈɔ̃d"),
        // No ante la misma consonante, ni ante adverbio.
        ("Il n'a pas de doute.", "il na pˈa dœ dˈut"),
        ("Ce n'est pas le livre.", "sœ nɛ pˈa lœ lˈivʁə"),
        ("Il a beaucoup de temps.", "il a bokˈu dœ tˈɑ̃"),
        ("Il n'a pas de très bons amis.", "il na pˈa dœ tʁˈɛ bˈɔ̃z amˈi"),
        ("Il n'a pas de vraiment.", "il na pˈa dœ vʁɛmˈɑ̃"),
        // Tras «tout», solo en las frases hechas.
        ("Tout le monde est là.", "tˈul mˈɔ̃d ɛ lˈa"),
        ("Tout de suite.", "tˈud sɥˈit"),
        ("Je mange tout le gâteau.", "ʒœ mˈɑ̃ʒ tˈu lœ gatˈo"),
        // «Ce» tras «c'est» y «tout», salvo ante [s].
        ("C'est ce que je veux.", "sɛs kœ ʒœ vˈø"),
        ("Tout ce que je veux.", "tˈus kœ ʒœ vˈø"),
        ("Jusqu'à ce que tu viennes.", "ʒyskas kœ ty vjˈɛn"),
        ("Je sais que c'est ce soir.", "ʒœ sˈɛ kœ sɛ sœ swˈaʁ"),
    ]);
    comprobar("fr-CA", &[
        ("Je ne sais pas.", "ʒən sɛ pˈɑ"),
        ("Il n'a pas de chance.", "ɪl na pˈɑd ʃˈɑ̃ːs"),
        ("Tout le monde est là.", "tˈul mˈɔ̃ːd ɛ lˈɑ"),
    ]);
}

#[test]
fn frances_verbo_con_pronombre() {
    // Con guion, la «e» del verbo se oye tras dos consonantes.
    comprobar("fr-FR", &[
        ("Parle-moi de toi.", "pˈaʁlə mwˈa dœ twˈa"),
        ("Cherche-le.", "ʃˈɛʁʃə lˈœ"),
        ("Donne-moi le livre.", "dˈɔn mwˈa lœ lˈivʁə"),
    ]);
    comprobar("fr-CA", &[
        ("Parle-moi.", "pˈaʁlə mwˈa"),
        ("Regarde-moi.", "ʁœgˈaʁdə mwˈa"),
    ]);
}

#[test]
fn palabras_que_preguntan() {
    // Quien pregunta lleva acento aunque se escriba sin tilde; la conjunción, no.
    comprobar("gl-ES", &[
        ("Que queres?", "kˈe kˈɛɾes"),
        ("Que veña.", "ke βˈeɲa"),
        ("Como estás?", "kˈomo estˈas"),
        ("Quen é?", "kˈeŋ ˈɛ"),
    ]);
    comprobar("ca-ES", &[("Què vols?", "kˈɛ βˈɔls"), ("Com estàs?", "kˈɔm ʌstˈas")]);
    comprobar("eu-ES", &[("Nor da?", "nˈor ða")]);
    // Una «é» que cierra la frase es el verbo, no el nombre de la letra.
    comprobar("pt-PT", &[("Não é.", "nˈʌ̃w̃ ˈɛ")]);
    comprobar("pt-BR", &[("Não é.", "nɑ̃ˌw ˈɛ")]);
    comprobar("it-IT", &[("Non è.", "nˈɔn ˈɛ")]);
}

#[test]
fn portugues_de_portugal() {
    // «B», «d» y «g» cierran del todo, y la vocal nasal acaba en una nasal hecha
    // donde la consonante que sigue.
    comprobar("pt-PT", &[
        ("O cabo da cidade.", "u kˈabu dʌ sidˈadɨ"),
        ("O campo branco.", "u kˈʌ̃mpu bɾˈʌ̃ŋku"),
        ("O mundo inteiro pensa.", "u mˈũndu ĩntˈejɾu pˈẽnsʌ"),
        ("As mãos e o jardim.", "ʌʒ mˈʌ̃w̃z i u ʒʌɾdˈĩŋ"),
        // La vocal cambia del nombre al verbo.
        ("O jogo de que gosto.", "u ʒˈogu dɨ kɨ gˈɔʃtu"),
        ("Eu jogo com gosto.", "ˈew ʒˈɔgu kõŋ gˈoʃtu"),
        ("A sede da empresa.", "ʌ sˈɛdɨ dʌ ẽmpɾˈezʌ"),
        ("Tenho sede.", "tˈeɲu sˈedɨ"),
    ]);
}

#[test]
fn tch_de_fuera() {
    comprobar("ca-ES", &[("Match i patch.", "mˈatʃ i pˈatʃ")]);
    comprobar("gl-ES", &[("Match e kitsch.", "mˈatʃ e kˈitʃ")]);
    comprobar("it-IT", &[("Patch e match.", "pˈatʃː e mˈatʃː")]);
    comprobar("fi-FI", &[("Match ja kitsch.", "mˈɑtʃ jɑ kˈitʃ")]);
    comprobar("eu-ES", &[("Match eta kitsch.", "mˈatʃ eta kˈitʃ")]);
}

/// Dos maneras de escribir lo mismo suenan igual.
fn iguales(idioma: &str, casos: &[(&str, &str)]) {
    let mal: Vec<String> = casos
        .iter()
        .filter_map(|&(raro, corriente)| {
            let (a, b) = (leer(idioma, raro), leer(idioma, corriente));
            (a != b || a.is_empty()).then(|| format!("{raro}: {a} (se esperaba {b})"))
        })
        .collect();
    assert!(mal.is_empty(), "{idioma}, lecturas distintas:\n{}", mal.join("\n"));
}

#[test]
fn letras_y_signos_raros() {
    for i in tiresias::idiomas::lista() {
        // Letras pegadas, guiones invisibles, acentos sueltos y letras de adorno.
        iguales(i.codigo(), &[
            ("el ﬁlm", "el film"),
            ("in\u{ad}for\u{ad}ma", "informa"),
            ("ha\u{200b}bla", "habla"),
            ("cafe\u{301} noir", "café noir"),
            ("𝐌𝐨𝐧𝐝 ⓜⓞⓝⓓ", "mond mond"),
            ("H₂O", "H2O"),
            ("kitsch", "kitsch"),
        ]);
        for t in ["Привет", "λόγος", "日本語", "Čapek", "Łódź", "Škoda", "№ 5", "α", "5 m²", "5 km/h", "10⁶", "20 €/m²"] {
            assert!(!leer(i.codigo(), t).is_empty(), "{}: {t}", i.codigo());
        }
    }
}

#[test]
fn unidades_de_medida() {
    iguales("es-ES", &[
        ("80 m² útiles", "ochenta metros cuadrados útiles"),
        ("80 m2 útiles", "ochenta metros cuadrados útiles"),
        ("90 km/h", "noventa kilómetros por hora"),
        ("5 kWh", "cinco kilovatios hora"),
        ("5 µm", "cinco micrómetros"),
        ("120 mg/dl", "ciento veinte miligramos por decilitro"),
        ("1.200 €/mes", "mil doscientos euros al mes"),
        ("8 l/100 km", "ocho litros a los cien kilómetros"),
        ("2 ha de viña", "dos hectáreas de viña"),
        ("el 2 ha llegado", "el dos ha llegado"),
        ("cable de 1,5 A", "cable de uno coma cinco amperios"),
        ("10⁻⁶ m", "diez elevado a menos seis metros"),
        ("el m² sale caro", "el metro cuadrado sale caro"),
    ]);
    iguales("en-US", &[("80 m²", "eighty square meters"), ("1013 hPa", "one thousand thirteen hectopascals"), ("$20/month", "twenty dollars a month")]);
    iguales("de-DE", &[("80 m²", "achtzig Quadratmeter"), ("1 kWh", "eine Kilowattstunde"), ("20 €/Monat", "zwanzig Euro pro Monat")]);
    iguales("it-IT", &[("90 km/h", "novanta chilometri all'ora"), ("20 €/kg", "venti euro al chilogrammo")]);
    iguales("fr-FR", &[("80 m²", "quatre-vingts mètres carrés"), ("20 €/mois", "vingt euros par mois")]);
    iguales("eu-ES", &[("1 km", "kilometro bat"), ("90 km/h", "laurogeita hamar kilometro orduko")]);
    iguales("fi-FI", &[("90 km/h", "yhdeksänkymmentä kilometriä tunnissa")]);
}

#[test]
fn palabras_con_mayusculas_en_medio() {
    // La sigla se deletrea y la palabra que sigue se lee: es lo que dice el
    // nombre. Las marcas de siempre («YouTube», «iPhone») son una palabra.
    comprobar("en-US", &[
        ("HTMLElement", "ˈetʃ tˈi ˈɛm ˈɛl ˈɛlɨmɨnt"),
        ("NVDAObject", "ˈɛn vˈi dˈi ˈe ˈɑbdʒɨkt"),
        ("PDFViewer", "pˈi dˈi ˈɛf vjˈuɝ"),
        ("JavaScript", "dʒˈɑvəskɹˌɪpt"),
        ("macOS", "mˈæk ˈo ˈɛs"),
        ("YouTube", "jˈutˌub"),
        ("iPhone", "ˈaˌjfˌon"),
        ("QWidget", "kjˈu wˈɪdʒɨt"),
        ("XBox", "ˈɛks bˈɑks"),
        ("GObject", "dʒˈi ˈɑbdʒɨkt"),
        ("IPv4", "ˈaˌj pˈi vˈi fˈɔɹ"),
        ("VMware", "vˈiˌɛmwˌeɹ"),
        ("MySQL", "mˈaˌj ˈɛs kjˈu ˈɛl"),
        ("Three MP3s.", "θɹˈi ˈɛm pˈi θɹˈiz"),
    ]);
    comprobar("es-ES", &[
        ("HTMLElement", "ˈatʃe tˈeʔ ˈemeʔ ˈeleʔ elemˈent"),
        ("QWidget", "kˈu wˈiʝet"),
        ("IPv4", "ˈi pˈe ˈuβe kwˈatɾo"),
    ]);
    comprobar("de-DE", &[("QWidget", "kˈu vˈɪdʒət")]);
    comprobar("fr-FR", &[("QString", "kˈy stʁˈiŋ")]);
}

#[test]
fn erratas_con_dos_mayusculas() {
    // El dedo que tarda en soltar la tecla no hace una sigla.
    comprobar("es-ES", &[("HOla", "ˈola"), ("ESto", "ˈesto"), ("ENtonces", "entˈonθes"), ("OBrigado", "oβɾiɣˈaðo")]);
    comprobar("en-US", &[("HEllo", "hˌɛlˈo"), ("WHen", "wˈɛn"), ("THe", "ðˈʌ"), ("EMail", "ˈimˌel")]);
    comprobar("de-DE", &[("HAllo", "hˈalo"), ("KAnn", "kˈan")]);
    comprobar("pt-BR", &[("OBrigado", "obɾigˈadu")]);
    comprobar("fr-FR", &[("BOnjour", "bɔ̃ʒˈuʁ")]);
    comprobar("it-IT", &[("CIao", "tʃˈao")]);
    comprobar("fi-FI", &[("HEi", "hˈeˌj")]);
}

#[test]
fn letras_con_cifra_y_formulas() {
    // La letra de un tamaño, una casilla o un modelo se dice con su nombre.
    comprobar("es-ES", &[
        ("La A4 está cortada.", "la ˈa kwˈatɾo estˈa koɾtˈaða"),
        ("Peón a e4.", "peˈon a ˈe kwˈatɾo"),
        ("Voy a casa.", "bˈoj a kˈasa"),
        // Dos mayúsculas ante una cifra son dos letras; tres o más, la palabra.
        ("El CO2 y el H2O.", "el θˈe ˈo ðˈos i el ˈatʃe ðˈos ˈo"),
        ("El AM4.", "el ˈa ˈeme kwˈatɾo"),
        ("WIN10", "wˈin djˈeθ"),
        ("FIFA23", "fˈifa βejntitɾˈes"),
        // Fórmulas: símbolos y cifras.
        ("H2SO4", "ˈatʃe ðˈos ˈese ˈo kwˈatɾo"),
        ("Fe2O3", "ˈefeʔ ˈe ðˈos ˈo tɾˈes"),
        ("CH3COOH", "θˈe ˈatʃe tɾˈes θˈe ˈoʔ ˈo ˈatʃe"),
    ]);
    comprobar("en-US", &[
        ("Print an A4 sheet.", "pɹˈɪnt ən ˈe fˈɔɹ ʃˈit"),
        // «I5» no es el pronombre.
        ("The I5 chip.", "ði ˈaˌj fˈaˌjv tʃˈɪp"),
        ("I am here.", "aˌj əm hˈiɹ"),
        ("The CO2 and the H2O.", "ðɨ sˈi ˈo tˈu ənd ði ˈetʃ tˈu ˈo"),
        ("MI5", "ˈɛm ˈaˌj fˈaˌjv"),
        ("WIN10", "wˈɪn tˈɛn"),
    ]);
    comprobar("de-DE", &[("Das CO2 und das H2O.", "das tsˈe ˈo tsvˈaˌj ʊnt das hˈɑ tsvˈaˌj ˈo")]);
    comprobar("fr-FR", &[("Le CO2 et le H2O.", "lœ sˈe ˈo dˈø e lœ ˈaʃ dˈø ˈo")]);
    comprobar("it-IT", &[("Il CO2 e il H2O.", "il tʃˈi ˈo dˈue e il ˈakːa dˈue ˈo"), ("Un i5 nuovo.", "un ˈi tʃˈinkwe nwˈɔvo")]);
    comprobar("pt-BR", &[("O CO2 e o H2O.", "u sˈe ˈɔ dˈojz i u agˈa dˈojz ˈɔ")]);
    comprobar("fi-FI", &[("CO2 on kaasu.", "sˈeː ˈoː kˈɑksi on kˈɑːsu")]);
}

#[test]
fn letras_de_sigla_con_toda_su_fuerza() {
    // «a», «e», «i», «o», «u» son palabras débiles; en una sigla, letras.
    comprobar("es-ES", &[("La IA y la UE son nuevas.", "la ˈi ˈa i la ˈu ˈe sˈon nwˈeβas"), ("Agua o vino.", "ˈaɣwa o βˈino")]);
    comprobar("pt-BR", &[("A IA e a UE são novas.", "a ˈi ˈa i a ˈu ˈɛ sˈɑ̃ˌw nˈɔvas")]);
    comprobar("en-US", &[
        ("The API and the ID work.", "ði ˈe pˈi ˈaˌj ənd ði ˈaˌj dˈi wˈɝk"),
        ("Use the UI and the AI.", "jˈuz ðɨ jˈu ˈaˌj ənd ði ˈe ˈaˌj"),
    ]);
}

#[test]
fn fines_siglas_que_se_dicen() {
    comprobar("fi-FI", &[
        ("SIM-kortti on tässä.", "sˈim kˈoɾtːi on tˈæsːæ"),
        ("PUK-koodi", "pˈuk kˈoːdi"),
        ("COM-portti", "kˈom pˈoɾtːi"),
        ("RAM-muisti", "ˈæɾ ˈɑː ˈæm mˈuˌjsti"),
        ("eSIM on uusi.", "ˈeː sˈim on ˈuːsi"),
        ("Esim. tämä.", "ˈesimˌeɾkiksi tˈæmæ"),
    ]);
}

#[test]
fn italiano_formas_con_apostrofo() {
    // «L'ho», «c'era», «cos'hai»: sin acento ante otra palabra, con el suyo al final.
    comprobar("it-IT", &[
        ("Non l'ho visto.", "nˈɔn lɔ vˈisto"),
        ("Non l'ho.", "nˈɔn lˈɔ"),
        ("Non c'era nessuno.", "nˈɔn tʃɛɾa nesːˈuno"),
        ("Che cos'hai fatto?", "ke kɔzai fˈatːo"),
        ("Che cos'hai?", "ke kozˈai"),
        ("Cos'altro vuoi?", "kɔzaltɾo vwˈɔi"),
        ("Dov'era ieri?", "dovɛɾa jˈɛɾi"),
        ("S'è visto tutto.", "sɛ vˈisto tˈutːo"),
        // «Dov'eri», «quand'era»: esdrújulas y con la vocal cerrada.
        ("Dov'eri ieri?", "dˈoveɾi jˈɛɾi"),
        ("Quand'era piccolo.", "kwˈandeɾa pˈikːolo"),
        // «Altro» tras apóstrofo: sin acento ante la palabra a la que acompaña,
        // con él ante una átona o tras más de una sílaba.
        ("Parla dell'altro giorno.", "pˈaɾla delːaltɾo dʒˈoɾno"),
        ("L'una dall'altra per sempre.", "luna dalːˈaltɾa peɾ sˈempɾe"),
        ("Nessun'altra cosa.", "nesːunˈaltɾa kˈɔza"),
        ("Senz'altro verrà domani.", "sɛntsaltɾo verˈa domˈani"),
        ("Qualcos'altro manca.", "kwalkosˈaltɾo mˈanka"),
        // «Com'è», «cos'hanno» guardan su acento.
        ("Com'è bello.", "komˈɛ bˈɛlːo"),
        ("Cos'hanno detto?", "kozˈanːo dˈetːo"),
    ]);
}

#[test]
fn frances_de_canada_elisiones_y_compuestos() {
    comprobar("fr-CA", &[
        // «T'y» lleva la «ts» de «tu»; «t'imagines», no.
        ("Tu t'y habitues.", "tsy tsi ˌabitsˈy"),
        ("Tu t'imagines.", "tsy tˌimaʒˈɪn"),
        // «Jusqu'à» lleva la «a» de la preposición y no la de «là».
        ("Jusqu'à demain.", "ʒɨska dœmˈɛ̃ː"),
        ("Il va à Paris.", "ɪl vɑ a paʁˈi"),
        ("Il est déjà là.", "ɪl ɛ deʒˈɑ lˈɑ"),
        // «Jusqu'» y «puisqu'», con la vocal relajada de «jusque» y «puisque».
        ("Jusqu'ici.", "ʒɨskisˈi"),
        ("Puisqu'il vient.", "pɥɪskɪl vjˈɛ̃ː"),
        // Los compuestos con guion guardan la «e», como en Francia.
        ("La garde-robe est pleine.", "la gˈaʁdə ʁˈɔb ɛ plˈɛn"),
        ("Le couvre-feu commence.", "lə kˈuːvʁə fˈøː kɔmˈɑ̃ːs"),
        ("Un porte-monnaie neuf.", "œ̃ pˈɔʁt mɔnˈɛ nˈœːf"),
        ("Votre livre.", "vˈɔtʁə lˈiːvʁ"),
    ]);
    comprobar("fr-FR", &[
        ("Jusqu'à demain.", "ʒyska dœmˈɛ̃"),
        ("Il t'y voit.", "il ti vwˈa"),
        ("La garde-robe est pleine.", "la gˈaʁdə ʁˈɔb ɛ plˈɛn"),
    ]);
}

#[test]
fn aleman_i_interior_y_palabras_inglesas() {
    comprobar("de-DE", &[
        // La «I» interior no parte la palabra.
        ("Die LehrerInnen kommen.", "di lˈeʁəʁɪnən kˈɔmən"),
        ("Eine StudentIn kommt.", "ˈaˌjnə ʃtudˈɛntɪn kˈɔmt"),
        // Otras mayúsculas interiores sí.
        ("JavaScript und macOS.", "jˈɑvaskʁɪpt ʊnt mˌɛkoˈɛs"),
        ("Mein Handy ist neu.", "maˌjn hˈændi ɪst nˈɔˌj"),
        // Ante unos puntos suspensivos la primera palabra lleva acento; ante un punto, no.
        ("Ich weiß nicht...", "ˈɪç vˈaˌjs nɪçt"),
        ("Ich weiß nicht.", "ɪç vˈaˌjs nɪçt"),
        ("Wird geladen… bitte warten.", "vˈɪʁt gəlˈɑdən | bˈɪtə vˈaʁtən"),
        // «ID» se dice a la inglesa; «KI» se deletrea.
        ("Deine ID ist falsch.", "dˈaˌjnə ˌaˌjdˈi ɪst fˈalʃ"),
        ("Die IDs fehlen.", "di ˌaˌjdˈis fˈelən"),
        ("Die KI lernt.", "di kˈɑ ˈi lˈɛʁnt"),
    ]);
}

/// Una sigla que se dice como palabra forma una sola con su plural o con su
/// caso; la que se deletrea, no.
#[test]
fn siglas_que_se_dicen_con_plural_o_caso() {
    comprobar("es-ES", &[
        ("Los PINs y las APIs.", "los pˈins i las ˈapis"),
        ("Los PDFs y los CDs.", "los pˈe ðˈeʔ ˈefes i los θˈe ðˈes"),
        ("NVDAHelper y JavaScript.", "ˈene ˈuβe ðˈe ˈa elpˈeɾ i ʝːaβaskɾˈipt"),
    ]);
    comprobar("de-DE", &[("Die PINs stimmen.", "di pˈins ʃtˈɪmən"), ("Die PCs und die CDs.", "di pˈe tsˈes ʊnt di tsˈe dˈes")]);
    comprobar("it-IT", &[("I PINs e le APIs.", "i pˈins e le ˈapis")]);
    comprobar("pt-BR", &[("Os PINs e as APIs.", "us pˈĩz i az apˈis")]);
    comprobar("fi-FI", &[
        ("WASAPIn käyttöä ARIAlle.", "wˈɑsɑpin kˈæˌɥtːøæ ˈɑɾiɑlːe"),
        ("NATOn ja NASAlle.", "nˈɑton jɑ nˈɑsɑlːe"),
        ("PDFn tiedosto.", "pˈeː dˈeː ˈæf ˈæn tˈiedosto"),
        ("HTMLElement ja JavaScript.", "hˈoː tˈeː ˈæm ˈæl ˈelement jɑ jˈɑvɑ skɾˈipt"),
    ]);
    comprobar("en-US", &[("The PINs and APIs.", "ðɨ pˈɪnz ənd ˈe pˈi ˈaˌjz")]);
}

#[test]
fn clausulas_segun_lo_que_las_rodea() {
    let c = Config { idioma: tiresias::idiomas::buscar("es-ES").unwrap(), ..Config::default() };
    let cl = |t: &str| analizar(t, &c.ajustes, c.idioma, &c.diccionario, false);
    // Solo la última cláusula con sonido cierra el texto.
    let v = cl("Bueno, ya veremos... Mañana.");
    let dichas: Vec<_> = v.iter().filter(|x| !x.segs.is_empty()).collect();
    assert_eq!(dichas.len(), 3);
    assert_eq!(dichas.iter().map(|x| x.matiz.ultima).collect::<Vec<_>>(), [false, false, true]);
    // Tras la pausa breve de una coma o de unos suspensivos, no tras un punto.
    assert_eq!(dichas.iter().map(|x| x.matiz.tras_breve).collect::<Vec<_>>(), [false, true, true]);
    let v = cl("Uno. Dos: tres; cuatro,");
    let dichas: Vec<_> = v.iter().filter(|x| !x.segs.is_empty()).collect();
    assert_eq!(dichas.iter().map(|x| x.matiz.tras_breve).collect::<Vec<_>>(), [false, false, false, false]);
    assert!(dichas[3].matiz.ultima);
}
