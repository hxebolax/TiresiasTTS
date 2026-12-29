//! Abreviaturas, días de la semana, horarios, coordenadas y grados en todos los
//! idiomas. Cada caso dice cómo tiene que quedar el texto antes de pasarlo a
//! sonidos.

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
fn espanol() {
    comprobar("es-ES", &[
        ("n° 5 y N.º 6 y nº7", "número cinco y número seis y número siete"),
        ("Compró pan, leche, etc. Luego se fue.", "compró pan, leche, etcétera. luego se fue"),
        ("Compró pan, etc. y se fue.", "compró pan, etcétera y se fue"),
        ("JJ. OO. y RR. HH.", "juegos olímpicos y recursos humanos"),
        ("Excmo. Sr. D. Juan", "excelentísimo señor don juan"),
        ("J. D. Salinger", "jota de salinger"),
        ("vive en la C/Mayor, 5", "vive en la calle mayor, cinco"),
        ("c/ Mayor, 5", "calle mayor, cinco"),
        ("café c/ leche", "café con leche"),
        ("pp. 5 y ss.", "páginas cinco y siguientes"),
        ("hnos. García", "hermanos garcía"),
        ("Tlf. 91 123 45 67", "teléfono noventa y uno ciento veintitrés cuarenta y cinco sesenta y siete"),
        ("murió en el 300 a. C. El imperio cayó.", "murió en el trescientos antes de cristo. el imperio cayó"),
        ("3 uds. de pan y 1 ud. de leche", "tres unidades de pan y una unidad de leche"),
        ("¿Cómo está Ud.?", "cómo está usted¿?"),
        ("120 hab./km²", "ciento veinte habitantes por kilómetro cuadrado"),
        ("siglos XVI-XVIII", "siglos dieciséis a dieciocho"),
        ("Unidad D: llena", "unidad de: llena"),
    ]);
}

#[test]
fn grados_y_ordinales() {
    comprobar("es-ES", &[
        ("1° de mayo", "primero de mayo"),
        ("5° piso", "quinto piso"),
        ("3° izquierda", "tercero izquierda"),
        ("a 5° bajo cero", "a cinco grados bajo cero"),
        ("gira 90° a la derecha", "gira noventa grados a la derecha"),
        ("20º C", "veinte grados centígrados"),
        ("20° C de máxima", "veinte grados centígrados de máxima"),
        ("-5º C", "menos cinco grados centígrados"),
        ("Calle Mayor 5, 3º C", "calle mayor cinco, tercero ce"),
    ]);
    comprobar("it-IT", &[("Oggi ci sono 20°", "oggi ci sono venti gradi"), ("il 5° piano", "il quinto piano"), ("20° C", "venti gradi centigradi")]);
    comprobar("pt-BR", &[("1° de maio", "primeiro de maio"), ("5° andar", "quinto andar")]);
    comprobar("fr-FR", &[("20° C", "vingt degrés celsius")]);
}

#[test]
fn coordenadas() {
    comprobar("es-ES", &[
        ("40° 26′ 46″ N", "cuarenta grados veintiséis minutos cuarenta y seis segundos norte"),
        ("40.4168° N, 3.7038° W", "cuarenta coma cuatro uno seis ocho grados norte, tres coma siete cero tres ocho grados oeste"),
    ]);
    comprobar("en-US", &[("40° 26′ 46″ N", "forty degrees twenty six minutes forty six seconds north"), ("He is 5'10\"", "he is five ten")]);
    comprobar("de-DE", &[("52° 31′ N, 13° 24′ O", "zwei·und·fünfzig grad ein·und·dreißig minuten nord, dreizehn grad vier·und·zwanzig minuten ost")]);
}

#[test]
fn dias_y_horarios() {
    comprobar("es-ES", &[
        ("L-V 9:00-14:00", "lunes a viernes de las nueve a las catorce"),
        ("Horario: L-V de 9 a 14 h", "horario: lunes a viernes de nueve a catorce horas"),
        ("Lun. a vie. Cerrado los domingos", "lunes a viernes. cerrado los domingos"),
        ("lun, mié y vie", "lunes, miércoles y viernes"),
        ("sol y mar", "sol y mar"),
        ("entre 9:00-14:00", "entre las nueve y las catorce"),
    ]);
    comprobar("en-US", &[
        ("Mon-Fri 9-5", "monday through friday nine to five"),
        ("Sat & Sun", "saturday and sunday"),
        ("Open 9:00 a.m. – 5:00 p.m.", "open nine ay m to five p m"),
        ("at 9am we", "at nine ay m we"),
        ("I am here", "i am here"),
    ]);
    comprobar("en-GB", &[("Mon-Fri 9-5", "monday to friday nine to five")]);
    comprobar("de-DE", &[("Mo-Fr 8-12 Uhr", "montag bis freitag acht bis zwölf uhr"), ("Mo, Mi, Fr", "montag, mittwoch, freitag"), ("Sa. und So. geschlossen", "samstag und sonntag geschlossen")]);
    comprobar("fr-FR", &[("lun-ven 9h-18h", "du lundi au vendredi neuf heures à dix·huit heures"), ("du lun. au ven.", "du lundi au vendredi")]);
    comprobar("it-IT", &[("lun-ven 9:00-14:00", "da lunedì a venerdì dalle nove alle quattordici"), ("1:00-2:30", "dall'una alle due e trenta")]);
    comprobar("pt-BR", &[("seg. a sex.", "segunda a sexta"), ("Aberto 9:00-14:00", "aberto das nove às catorze horas")]);
    comprobar("ca-ES", &[("dl-dv 9:00-14:00", "dilluns a divendres de les nou a les catorze")]);
    comprobar("gl-ES", &[("lun-ven 9:00-14:00", "luns a venres das nove ás catorce"), ("1:00-2:00", "da unha ás dúas")]);
    comprobar("eu-ES", &[("al-or 9:00-14:00", "astelehenetik ostiralera bederatzietatik hamalauretara")]);
    comprobar("fi-FI", &[("ma-pe 9:00-14:00", "maanantaista perjantaihin yhdeksästä neljään·toista"), ("ti 5. maaliskuuta", "tiistai viides maaliskuuta")]);
}

#[test]
fn aleman() {
    comprobar("de-DE", &[
        ("Das ist z. B. gut.", "das ist zum beispiel gut"),
        ("D. h. wir gehen.", "das heißt wir gehen"),
        ("D. H. Lawrence schrieb das.", "d h lawrence schrieb das"),
        ("Max u. Moritz", "max und moritz"),
        ("Äpfel, Birnen usw. Danach ging er.", "äpfel, birnen und so weiter. danach ging er"),
        ("i. d. R. gut", "in der regel gut"),
        ("im Jahr 50 v. Chr. Die Römer kamen.", "im jahr fünfzig vor christus. die römer kamen"),
        ("inkl. MwSt.", "inklusive mehrwertsteuer"),
        ("St. Pauli und St.-Pauli-Theater", "sankt pauli und sankt pauli theater"),
        ("in der Bahnhofstr. wohnt sie", "in der bahnhofstraße wohnt sie"),
        ("Karl-Marx-Str. 5", "karl marx straße fünf"),
        ("19. Jh. und 20. Jhd.", "neunzehntes jahrhundert und zwanzigstes jahrhundert"),
        ("Die franz. Küche, im engl. Text", "die französische küche, im englischen text"),
        ("Ich heiße Franz. Und du?", "ich heiße franz. und du?"),
        ("S. 5 ff.", "seite fünf und folgende"),
    ]);
}

#[test]
fn frances() {
    comprobar("fr-FR", &[
        ("Mme Durand et Mlle Petit", "madame durand et mademoiselle petit"),
        ("M. et Mme Dupont", "monsieur et madame dupont"),
        ("St-Jean, Ste-Marie et St Paul", "saint jean, sainte marie et saint paul"),
        ("n° 5 et N°s 6 à 8", "numéro cinq et numéros six à huit"),
        ("p.ex. ceci", "par exemple ceci"),
        ("c.-à-d. ceci", "c'est à dire ceci"),
        ("au IIe s. av. J.-C. Les Romains", "au deuxième siècle avant jésus christ. les romains"),
        ("S.V.P.", "s'il vous plaît"),
        ("vol. 3, art. 5", "volume trois, article cinq"),
        ("C'est un vol. Il part.", "c'est un vol. il part"),
        ("Il habite le 5e arr. de Paris", "il habite le cinquième arrondissement de paris"),
        ("12, bd Voltaire", "douze, boulevard voltaire"),
    ]);
}

#[test]
fn italiano_y_portugues() {
    comprobar("it-IT", &[
        ("n° 5", "numero cinque"),
        ("p.zza Roma, v.le Italia, c.so Italia", "piazza roma, viale italia, corso italia"),
        ("f.lli Rossi e sig.na Bianchi", "fratelli rossi e signorina bianchi"),
        ("p.es. questo, ad es. quello", "per esempio questo, ad esempio quello"),
        ("cap. IV e cap. Rossi", "capitolo quattro e capitano rossi"),
    ]);
    comprobar("pt-BR", &[
        ("n° 5 e nº 6 e n.º 7", "número cinco e número seis e número sete"),
        ("R. Augusta, 5", "rua augusta, cinco"),
        ("c/ leite e s/ açúcar", "com leite e sem açúcar"),
        ("D. Pedro II e D. Maria", "dom pedro segundo e dona maria"),
        ("Sr.(a) Silva", "senhor ou senhora silva"),
    ]);
}

#[test]
fn ingles() {
    comprobar("en-US", &[
        ("coffee w/ milk, w/o sugar", "coffee with milk, without sugar"),
        ("Apples, pears, etc. Then he left.", "apples, pears, et cetera. then he left"),
        ("Sen. Smith and Rep. Jones", "senator smith and representative jones"),
        ("in the U.S. The company grew", "in the u s. the company grew"),
        ("in the U.S. Army", "in the u s army"),
        ("$3 per lb.", "three dollars per pound"),
        ("6 mo. later", "six months later"),
        ("2 tsp. salt", "two teaspoons salt"),
    ]);
}

#[test]
fn catalan_gallego_y_euskera() {
    comprobar("ca-ES", &[
        ("p. ex. això", "per exemple això"),
        ("a. C. i d. C.", "abans de crist i després de crist"),
        ("c/ Major, 5", "carrer major, cinc"),
        ("Què vols dir. Res.", "què vols dir. res"),
    ]);
    comprobar("gl-ES", &[("p. ex. isto", "por exemplo isto"), ("r/ Real, 5", "rúa real, cinco")]);
    comprobar("eu-ES", &[("K. a. 50", "kristo aurretik berrogeita hamar"), ("z. g.", "zenbakirik gabe")]);
}

#[test]
fn fines() {
    comprobar("fi-FI", &[
        ("50 €:n lasku", "viiden·kymmenen euron lasku"),
        ("20 €:lla", "kahdella·kymmenellä eurolla"),
        ("2 km:n matka", "kahden kilometrin matka"),
        ("3 h:n kuluttua", "kolmen tunnin kuluttua"),
        ("100 km/h:n nopeus", "sadan kilometrin tunnissa nopeus"),
        ("omenat, päärynät jne. Sitten hän lähti.", "omenat, päärynät ja niin edelleen. sitten hän lähti"),
        ("alv 24 %", "arvonlisävero kaksi·kymmentä·neljä prosenttia"),
    ]);
}
