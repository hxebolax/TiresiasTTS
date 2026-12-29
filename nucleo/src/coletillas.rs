//! Coletillas: lo que, dicho tras una coma, va casi pegado a lo anterior.
//!
//! «Abre la ventana, por favor», «Vendré mañana, madre», «No lo sé, dijo
//! Juan», "I don't know," said John: la voz de referencia deja ante ellas una
//! pausa de 48 ms y no los 147 de las demás comas. Son de dos clases:
//!
//! * fórmulas y vocativos, que son listas cerradas («por favor», «señora»,
//!   «however», «darling») y no una regla que se pueda adivinar: lo hace ante
//!   «señor» o «madre» y no ante «doctor» o «gracias»;
//! * la frase que dice quién habla, que se arma con un verbo de decir y, según
//!   la lengua, su sujeto delante («ella dijo», «he said», «hän sanoi»),
//!   detrás («said John», «sagte er», «dit-il») o ninguno («dijo»).
//!
//! Unas acortan la pausa estén donde estén; otras, solo si con ellas acaba la
//! frase. Tras una interrogación o una exclamación que no cierran la oración
//! («¿Vienes? preguntó ella.») solo cuenta la frase de decir. Las palabras y
//! el orden de cada lengua están en `datos/coletillas.txt`, y se han medido
//! en la voz de referencia, una a una, con
//! `pruebas/referencia/medir_coletillas.py`.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Cuándo acorta una coletilla la pausa que la precede.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cuando {
    /// Esté donde esté: «Abre, por favor, la ventana».
    Siempre,
    /// Solo si con ella acaba la frase: «No lo sé, dijo.».
    AlFinal,
}

/// Qué es una coletilla.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clase {
    /// Una fórmula, o un vocativo que se trata igual: «por favor», «señora».
    Formula,
    /// Un vocativo con pausa propia, más corta aún: «Bravo, monsieur».
    Vocativo,
    /// La frase que dice quién habla: «dijo Juan», «he said».
    Decir,
}

/// Una coletilla reconocida.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coletilla {
    pub clase: Clase,
    pub cuando: Cuando,
}

/// Lo que queda de la pausa de la coma ante una coletilla: 48 ms de 147.
pub const BREVE: f32 = 48.0 / 147.0;
/// Y ante un vocativo del francés: 33 ms.
pub const BREVE_VOCATIVO: f32 = 33.0 / 147.0;

/// Qué cierres de cita acortan la pausa aunque no siga un verbo de decir.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Comillas {
    /// La coma va antes de la comilla: "I don't know," she told me.
    pub dentro: bool,
    /// La coma va detrás de la comilla: «No lo sé», me contó.
    pub fuera: bool,
    /// La cita acaba en interrogación o exclamación: "Stop!" she told me.
    pub pregunta: bool,
}

/// El verbo solo: «dijo».
const V: u8 = 1;
/// Sujeto y verbo: «ella dijo», «the man said».
const SV: u8 = 2;
/// Un pronombre y el verbo, y nada más: «ele disse».
const PV: u8 = 4;
/// Verbo y sujeto: «said John», «sagte er», «dit-il».
const VS: u8 = 8;
/// Auxiliar, participio y sujeto: «a dit Jean», «a-t-il dit».
const INICIO: u8 = 16;

/// Lo más largo que puede ser una coletilla, en palabras.
pub const LARGO: usize = 5;
/// Y la frase de decir del francés, de la que solo cuenta cómo empieza.
const LARGO_INICIO: usize = 7;

#[derive(Default)]
struct Lengua {
    fijas: HashMap<String, (Clase, Cuando)>,
    formas: HashSet<String>,
    solo_vs: HashSet<String>,
    raices: Vec<&'static str>,
    terminaciones: HashSet<&'static str>,
    encliticos: Vec<&'static str>,
    participios: HashSet<&'static str>,
    auxiliares: HashSet<&'static str>,
    sujetos: HashSet<&'static str>,
    nexos: HashSet<&'static str>,
    cliticos: HashSet<&'static str>,
    adverbios: HashSet<&'static str>,
    complementos: HashSet<String>,
    preposiciones: HashSet<&'static str>,
    tras_preposicion: HashSet<String>,
    locuciones: HashSet<String>,
    objetos: HashSet<&'static str>,
    ser: HashSet<&'static str>,
    iniciales: HashSet<&'static str>,
    segun: Vec<Vec<&'static str>>,
    orden: u8,
    decir_siempre: bool,
    sin_pregunta: bool,
    tras_raya: bool,
    como_punto: bool,
    decir_como_coma: bool,
    comillas: Comillas,
}

/// Las palabras de una fórmula o de lo dicho, sin apóstrofos ni guiones:
/// «n'est-ce pas» y «dit-il» se comparan palabra por palabra.
fn trozos(texto: &str) -> impl Iterator<Item = &str> {
    texto.split(|c: char| c.is_whitespace() || matches!(c, '\'' | '’' | '-' | '‑')).filter(|x| !x.is_empty())
}

fn clave(texto: &str) -> String {
    trozos(texto).collect::<Vec<_>>().join(" ")
}

impl Lengua {
    /// Si esas palabras son una forma de un verbo de decir. `delante` dice que
    /// el verbo abre la frase, donde valen también las que solo se usan así.
    fn verbo(&self, p: &[&str], delante: bool) -> bool {
        let junto = p.join(" ");
        if self.formas.contains(&junto) || delante && self.solo_vs.contains(&junto) {
            return true;
        }
        let [w] = p else { return false };
        let conjugada = |w: &str| self.raices.iter().any(|r| w.strip_prefix(r).is_some_and(|t| self.terminaciones.contains(t)));
        conjugada(w) || self.sin_encliticos(w).is_some_and(|b| self.formas.contains(&b) || conjugada(&b))
    }

    /// «Anunciarlo», «preguntándole», «anunciárselo»: el infinitivo o el
    /// gerundio que queda al quitar uno o dos pronombres pegados detrás.
    fn sin_encliticos(&self, w: &str) -> Option<String> {
        let llana = |b: &str| {
            let s: String = b.chars().map(|c| match c { 'á' => 'a', 'é' => 'e', 'í' => 'i', c => c }).collect();
            (s.ends_with('r') || s.ends_with("ndo")).then_some(s)
        };
        self.encliticos.iter().filter_map(|e| w.strip_suffix(e)).find_map(|b| llana(b).or_else(|| self.encliticos.iter().filter_map(|e| b.strip_suffix(e)).find_map(llana)))
    }

    /// La frase sin el complemento que en español puede seguir al verbo de
    /// decir: una locución («en voz alta», «con una sonrisa») o una
    /// preposición con una de las palabras medidas («a todos», «con calma»,
    /// «a los demás»). Con otra cosa detrás («a Juan», «a su madre», «en voz
    /// baja») la pausa ya no se acorta.
    fn sin_complemento<'a, 'b>(&self, p: &'a [&'b str]) -> &'a [&'b str] {
        for k in 1..p.len().min(5) {
            let (resto, c) = p.split_at(p.len() - k);
            if self.locuciones.contains(&c.join(" ")) || k >= 2 && self.preposiciones.contains(c[0]) && self.tras_preposicion.contains(&c[1..].join(" ")) {
                return resto;
            }
        }
        p
    }

    /// Si esas palabras pueden ser el sujeto: un pronombre, con otros a lo
    /// sumo («ella me»), o un nombre de hasta tres palabras sin nexos dentro
    /// («el viejo hombre», «John Smith»).
    fn sujeto(&self, p: &[&str]) -> bool {
        let Some(primera) = p.first() else { return false };
        if p.len() > 3 {
            return false;
        }
        if self.sujetos.contains(primera) {
            return p[1..].iter().all(|w| self.sujetos.contains(w) || self.adverbios.contains(w));
        }
        p.iter().all(|w| !self.nexos.contains(w) && !self.adverbios.contains(w) && !self.sujetos.contains(w) && !self.verbo(&[w], true))
    }

    /// La frase de decir del francés, de la que basta el principio: «dit-il
    /// en riant», «m'a dit hier ma mère», «s'est-il écrié», «comme disait
    /// Jean»; y «d'après lui», que es entera.
    fn al_inicio(&self, p: &[&str]) -> bool {
        if p.len() > LARGO_INICIO {
            return false;
        }
        for s in &self.segun {
            if let Some(resto) = p.strip_prefix(s.as_slice()) {
                // «d'après lui», «d'après le directeur», y no «d'après ce que je sais».
                return resto.len() == 1 || resto.len() == 2 && !self.nexos.contains(resto[1]);
            }
        }
        let p = match p {
            [a, resto @ ..] if self.iniciales.contains(a) => resto,
            _ => p,
        };
        let (objeto, p) = match p {
            [a, resto @ ..] if self.objetos.contains(a) => (true, resto),
            _ => (false, p),
        };
        let Some((v, resto)) = p.split_first() else { return false };
        if self.verbo(&[v], true) {
            return true;
        }
        // «a dit», «a-t-il alors dit», «s'est écrié».
        if !(self.auxiliares.contains(v) || objeto && self.ser.contains(v)) {
            return false;
        }
        let resto = match resto {
            [a, r @ ..] if self.sujetos.contains(a) => r,
            _ => resto,
        };
        let resto = match resto {
            [a, r @ ..] if self.adverbios.contains(a) => r,
            _ => resto,
        };
        resto.first().is_some_and(|w| self.participios.contains(w))
    }

    /// Si lo dicho es la frase que dice quién habla.
    fn decir(&self, p: &[&str]) -> bool {
        if self.orden & INICIO != 0 {
            return self.al_inicio(p);
        }
        if p.len() > LARGO {
            return false;
        }
        let p = self.sin_complemento(p);
        // «whispered Mary softly to them»: ni el complemento ni el adverbio
        // cambian nada.
        let p = match p {
            [resto @ .., a, b] if resto.len() >= 2 && self.complementos.contains(&format!("{a} {b}")) => resto,
            _ => p,
        };
        let p = match p {
            [resto @ .., ultima] if resto.len() >= 2 && self.adverbios.contains(ultima) => resto,
            _ => p,
        };
        let n = p.len();
        if self.orden & V != 0 && self.verbo(p, false) {
            return true;
        }
        // El verbo puede ser de dos palabras: «va dir», «esan zuen».
        for k in [2, 1] {
            if n <= k {
                continue;
            }
            if self.orden & (SV | PV) != 0 && self.verbo(&p[n - k..], false) {
                let s = &p[..n - k];
                let vale = if self.orden & SV != 0 {
                    self.sujeto(s) && !self.cliticos.contains(s[s.len() - 1])
                } else {
                    s.len() == 1 && self.sujetos.contains(s[0])
                };
                if vale {
                    return true;
                }
            }
            if self.orden & VS != 0 && self.verbo(&p[..k], true) && self.sujeto(&p[k..]) {
                return true;
            }
        }
        false
    }
}

type Tabla = HashMap<&'static str, Lengua>;

fn leer(datos: &'static str) -> Tabla {
    let mut t = Tabla::new();
    let mut idioma = "";
    for l in datos.lines().map(str::trim) {
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Some(x) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            idioma = x;
            continue;
        }
        let Some((nombre, lista)) = l.split_once(':') else { continue };
        let suya = t.entry(idioma).or_default();
        let valores = lista.split('|').map(str::trim).filter(|x| !x.is_empty());
        match nombre.trim() {
            "siempre" => suya.fijas.extend(valores.map(|x| (clave(x), (Clase::Formula, Cuando::Siempre)))),
            "final" => suya.fijas.extend(valores.map(|x| (clave(x), (Clase::Formula, Cuando::AlFinal)))),
            "vocativos" => suya.fijas.extend(valores.map(|x| (clave(x), (Clase::Vocativo, Cuando::Siempre)))),
            "complementos" => suya.complementos.extend(valores.map(clave)),
            "preposiciones" => suya.preposiciones.extend(valores),
            "tras-preposicion" => suya.tras_preposicion.extend(valores.map(clave)),
            "locuciones" => suya.locuciones.extend(valores.map(clave)),
            "decir" => suya.formas.extend(valores.map(clave)),
            "decir-vs" => suya.solo_vs.extend(valores.map(clave)),
            "raices" => suya.raices.extend(valores),
            "terminaciones" => suya.terminaciones.extend(valores),
            "encliticos" => suya.encliticos.extend(valores),
            "participios" => suya.participios.extend(valores),
            "auxiliares" => suya.auxiliares.extend(valores),
            "sujetos" => suya.sujetos.extend(valores),
            "nexos" => suya.nexos.extend(valores),
            "cliticos" => suya.cliticos.extend(valores),
            "adverbios" => suya.adverbios.extend(valores),
            "objetos" => suya.objetos.extend(valores),
            "ser" => suya.ser.extend(valores),
            "iniciales" => suya.iniciales.extend(valores),
            "segun" => suya.segun.extend(valores.map(|x| trozos(x).collect())),
            "orden" => {
                for x in valores {
                    suya.orden |= match x {
                        "v" => V,
                        "sv" => SV,
                        "pv" => PV,
                        "vs" => VS,
                        "inicio" => INICIO,
                        _ => 0,
                    };
                }
            }
            "comillas" => {
                for x in valores {
                    match x {
                        "dentro" => suya.comillas.dentro = true,
                        "fuera" => suya.comillas.fuera = true,
                        "pregunta" => suya.comillas.pregunta = true,
                        _ => {}
                    }
                }
            }
            "opciones" => {
                for x in valores {
                    match x {
                        "decir-siempre" => suya.decir_siempre = true,
                        "sin-pregunta" => suya.sin_pregunta = true,
                        "tras-raya" => suya.tras_raya = true,
                        "como-punto" => suya.como_punto = true,
                        "decir-como-coma" => suya.decir_como_coma = true,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    t
}

fn tabla() -> &'static Tabla {
    static T: OnceLock<Tabla> = OnceLock::new();
    T.get_or_init(|| leer(include_str!("../datos/coletillas.txt")))
}

/// Las listas de la variante («es-MX») y, si no las tiene, las de la lengua («es»).
fn lengua(codigo: &str) -> Option<&'static Lengua> {
    let t = tabla();
    t.get(codigo).filter(|l| !l.fijas.is_empty() || l.orden != 0).or_else(|| t.get(codigo.get(..2)?))
}

/// Si la variante o su lengua tienen esa opción: el apartado de una variante
/// puede no llevar más que las opciones en que se aparta.
fn opcion(codigo: &str, cual: impl Fn(&Lengua) -> bool) -> bool {
    let t = tabla();
    t.get(codigo).is_some_and(&cual) || codigo.get(..2).and_then(|l| t.get(l)).is_some_and(&cual)
}

/// Si lo dicho en una cláusula (sus palabras en minúscula) es una coletilla
/// del idioma, de qué clase y cuándo acorta la pausa.
pub fn buscar(codigo: &str, palabras: &[&str]) -> Option<Coletilla> {
    let l = lengua(codigo)?;
    // «dit-il», «n'est-ce pas», «a-t-il dit»: palabra por palabra, y sin la
    // «t» que el francés pone entre el verbo y el pronombre.
    let p: Vec<&str> = palabras.iter().flat_map(|w| trozos(w)).filter(|w| !(*w == "t" && l.orden & INICIO != 0)).collect();
    if p.is_empty() {
        return None;
    }
    if let Some(&(clase, cuando)) = (p.len() <= LARGO).then(|| l.fijas.get(&p.join(" "))).flatten() {
        return Some(Coletilla { clase, cuando });
    }
    let cuando = if l.decir_siempre { Cuando::Siempre } else { Cuando::AlFinal };
    l.decir(&p).then_some(Coletilla { clase: Clase::Decir, cuando })
}

/// Qué cierres de cita acortan la pausa en ese idioma.
pub fn comillas(codigo: &str) -> Comillas {
    lengua(codigo).map(|l| l.comillas).unwrap_or_default()
}

/// Si la frase de decir acorta también la pausa de una interrogación o una
/// exclamación que no cierran la oración: «¿Vienes? preguntó ella.».
pub fn tras_pregunta(codigo: &str) -> bool {
    lengua(codigo).is_some() && !opcion(codigo, |l| l.sin_pregunta)
}

/// Si una raya, un guion suelto, un paréntesis o unos puntos suspensivos
/// valen ante la coletilla por una coma: «No —insiste lui.», «Apri... signora.».
pub fn tras_raya(codigo: &str) -> bool {
    opcion(codigo, |l| l.tras_raya)
}

/// Si la frase que precede a esa coletilla acaba como ante un punto: en
/// francés dura lo mismo y la voz se apaga igual, y por eso tras «Merci», cuya
/// «i» tarda entonces 150 ms en callar, la pausa parece no acortarse. En el
/// de Canadá la frase de decir no lo hace.
pub fn como_punto(codigo: &str, clase: Clase) -> bool {
    opcion(codigo, |l| l.como_punto) && !(clase == Clase::Decir && opcion(codigo, |l| l.decir_como_coma))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn es(codigo: &str, dicho: &str) -> Option<Coletilla> {
        buscar(codigo, &dicho.split(' ').collect::<Vec<_>>())
    }

    const FORMULA: Option<Coletilla> = Some(Coletilla { clase: Clase::Formula, cuando: Cuando::Siempre });
    const VOCATIVO: Option<Coletilla> = Some(Coletilla { clase: Clase::Formula, cuando: Cuando::AlFinal });
    const DECIR: Option<Coletilla> = Some(Coletilla { clase: Clase::Decir, cuando: Cuando::AlFinal });

    #[test]
    fn la_tabla_se_lee() {
        let t = leer("# nota\n[xx]\nsiempre: por favor | señor\nfinal: ma'am\nsiempre: ahora\norden: v | vs\ndecir: dijo | va dir\ncomillas: fuera\n[yy]\nopciones: sin-pregunta\n");
        let x = &t["xx"];
        assert_eq!(x.fijas.len(), 4);
        assert_eq!(x.fijas["por favor"], (Clase::Formula, Cuando::Siempre));
        assert_eq!(x.fijas["ma am"], (Clase::Formula, Cuando::AlFinal));
        assert_eq!(x.orden, V | VS);
        assert!(x.formas.contains("va dir"));
        assert_eq!(x.comillas, Comillas { dentro: false, fuera: true, pregunta: false });
        assert!(t["yy"].sin_pregunta && !x.sin_pregunta);
    }

    #[test]
    fn formulas_y_vocativos() {
        assert_eq!(es("es-ES", "por favor"), FORMULA);
        // La variante usa la lista de su lengua.
        assert_eq!(es("es-MX", "por favor"), FORMULA);
        assert_eq!(es("es-ES-andaluz", "señorita"), FORMULA);
        assert_eq!(es("es-ES", "de hecho"), FORMULA);
        // Las que se les parecen y no lo son.
        for no in ["gracias", "doctor", "luego", "mi amor", "sin embargo", "hola"] {
            assert_eq!(es("es-ES", no), None, "{no}");
        }
        assert_eq!(es("zz-ZZ", "por favor"), None);
        // En inglés la fórmula vale en medio de la frase y el vocativo solo al final.
        assert_eq!(es("en-US", "however"), FORMULA);
        assert_eq!(es("en-GB", "in other words"), FORMULA);
        assert_eq!(es("en-US", "darling"), VOCATIVO);
        assert_eq!(es("en-US", "ma'am"), VOCATIVO);
        assert_eq!(es("en-US", "your majesty"), VOCATIVO);
        assert_eq!(es("en-US", "doctor"), None);
        assert_eq!(es("de-DE", "das heißt"), None);
        assert_eq!(es("de-DE", "liebling"), VOCATIVO);
        assert_eq!(es("de-DE", "zum beispiel"), None);
        assert_eq!(es("fr-FR", "n'est-ce pas"), FORMULA);
        assert_eq!(es("fr-CA", "maman"), Some(Coletilla { clase: Clase::Vocativo, cuando: Cuando::Siempre }));
        assert_eq!(es("it-IT", "sua eccellenza"), VOCATIVO);
        assert_eq!(es("pt-BR", "não é"), FORMULA);
        assert_eq!(es("pt-PT", "por favor"), FORMULA);
        assert_eq!(es("ca-ES", "si us plau"), FORMULA);
        assert_eq!(es("gl-ES", "por favor"), FORMULA);
        assert_eq!(es("eu-ES", "mesedez"), FORMULA);
    }

    #[test]
    fn quien_habla_en_espanol() {
        for si in ["dijo", "preguntó", "anunció", "añadió", "afirmó", "ella dijo", "nos dijo", "juan dijo", "el hombre dijo", "el viejo hombre preguntó", "juan garcía dijo", "ella me dijo", "nadie dijo"] {
            assert_eq!(es("es-ES", si), DECIR, "{si}");
        }
        // Con el sujeto detrás, con un complemento o con otro verbo no lo es.
        for no in ["dijo juan", "dijo ella", "le dijo", "lo dijo", "se dijo", "y dijo", "dijo ayer", "ella dijo despacio", "la madre de juan dijo", "respondió", "gritó", "alegre", "digno", "dirección", "dicho"] {
            assert_eq!(es("es-ES", no), None, "{no}");
        }
    }

    /// Lo medido en la voz de referencia: tras el verbo de decir, una
    /// preposición con un nombre común, un cuantificador o un demostrativo no
    /// estorba, ni unas pocas locuciones; un nombre propio, un pronombre, un
    /// verbo u otra preposición sí.
    #[test]
    fn quien_habla_con_complemento() {
        for si in [
            "dijo a todos", "dijo a otro", "pregunta a otro", "preguntó a todos", "dijo a los demás", "dijo al otro", "dijo a la otra", "dijo a nadie", "dijo con todo",
            "dijo a los dos", "dijo a todo el mundo", "dijo a toda la gente", "dijo de los otros", "dijo sin los demás", "dijo del otro", "ella dijo a otro", "juan dijo a todos",
            "nos dijo a todos", "el hombre dijo a otro", "dijo con calma", "dijo con alegría", "dijo en silencio", "dijo de pronto", "dijo por fin", "dijo al fin", "dijo de nuevo",
            "dijo en broma", "dijo a gritos", "dijo en voz alta", "dijo con una sonrisa", "dijo por su parte", "dijo por otra parte", "dijo con voz clara", "dijo finalmente",
            "dijo también", "diciendo a todos", "dirá a todos", "anunció a todos", "afirmó con todo", "preguntándole a todos",
        ] {
            assert_eq!(es("es-ES", si), DECIR, "{si}");
            assert_eq!(es("es-MX", si), DECIR, "{si}");
        }
        for no in [
            "dijo a juan", "dijo a ella", "dijo a alguien", "dijo a uno", "dijo a su madre", "dijo a mi madre", "dijo en voz baja", "dijo con voz ronca", "dijo sin más",
            "dijo entre dientes", "dijo para sí", "dijo para todos", "dijo sobre todos", "dijo hasta otro", "dijo a su vez", "dijo por lo bajo", "dijo en ese momento",
            "dijo al mismo tiempo", "dijo a cada uno", "dijo a los demás hombres", "dijo sonriendo", "dijo sin dudar", "dijo con pesar", "dijo con voz firme", "dijo con gran calma",
            "dijo luego", "dijo entonces", "dijo ella a otro", "dijo juan a todos", "le dijo a otro", "dijo ella en voz alta", "dijo ella de pronto", "sugirió a todos",
            "respondió a todos", "contestó a otro", "dijo a todos que no", "dijo otro", "dijo todos", "dijo a",
        ] {
            assert_eq!(es("es-ES", no), None, "{no}");
        }
        // Las demás lenguas no lo hacen: «disse a tutti», «said to all».
        for (codigo, no) in [("it-IT", "disse a tutti"), ("pt-BR", "disse a todos"), ("en-US", "said to all"), ("de-DE", "sagte zu allen")] {
            assert_eq!(es(codigo, no), None, "{no}");
        }
    }

    #[test]
    fn quien_habla_en_ingles() {
        for si in ["he said", "she asked", "the man said", "said john", "said the man", "said john smith", "replied mary", "shouted the man", "he said softly", "said john quietly", "the little girl said", "someone asked", "he then said", "whispered mary softly to them", "he said to her"] {
            assert_eq!(es("en-US", si), DECIR, "{si}");
            assert_eq!(es("en-GB", si), DECIR, "{si}");
        }
        // «he replied» puede ser una oración corriente; «said softly» no tiene sujeto.
        for no in ["said", "he replied", "she shouted", "said softly", "he had said", "and he said", "he said it", "said john with a smile", "he told me", "the man shouted"] {
            assert_eq!(es("en-US", no), None, "{no}");
        }
    }

    #[test]
    fn quien_habla_en_las_demas() {
        for si in ["sagte er", "fragte sie", "dachte hans", "sagte der alte mann", "versprach er", "sagte niemand"] {
            assert_eq!(es("de-DE", si), DECIR, "{si}");
        }
        for no in ["er sagte", "sagte", "sagte er leise", "sagte ihr", "rief er", "denkmal er"] {
            assert_eq!(es("de-DE", no), None, "{no}");
        }
        // En francés acorta la pausa también en medio de la oración.
        let siempre = Some(Coletilla { clase: Clase::Decir, cuando: Cuando::Siempre });
        let si = [
            "dit-il",
            "dit",
            "répondit jean",
            "dit le garçon",
            "a dit jean",
            "a-t-il dit",
            "affirma-t-elle",
            "avait répondu le garçon",
            // Solo cuenta el principio.
            "dit-il en riant",
            "dit-il alors",
            "m'a dit hier ma mère",
            "lui dit-il",
            "s'écria-t-il",
            "s'est-il écrié",
            "a-t-il alors dit",
            "auraient dit les voisins",
            "comme disait ma mère",
            "dit le vieux monsieur du grand village",
            "d'après lui",
            "d'après le directeur",
            "d'après monsieur dupont",
        ];
        for si in si {
            assert_eq!(es("fr-FR", si), siempre, "{si}");
            assert_eq!(es("fr-CA", si), siempre, "{si}");
        }
        for no in ["il dit", "jean dit", "il a dit", "demanda-t-il", "nous dit-il", "nous a dit jean", "d'après ce que je sais", "dit le vieux monsieur du village en riant", "est venu jean"] {
            assert_eq!(es("fr-FR", no), None, "{no}");
        }
        for si in ["insiste lui", "insiste la ragazza", "insistiamo noi"] {
            assert_eq!(es("it-IT", si), DECIR, "{si}");
        }
        for no in ["lui insiste", "insiste", "disse lui"] {
            assert_eq!(es("it-IT", no), None, "{no}");
        }
        for si in ["ele disse", "ela falou", "eu disse", "você pensou"] {
            assert_eq!(es("pt-BR", si), DECIR, "{si}");
        }
        for no in ["disse ele", "disse", "o homem disse", "ele falar", "ele contra", "ele perguntou"] {
            assert_eq!(es("pt-BR", no), None, "{no}");
        }
        for si in ["hän sanoi", "matti kysyi", "vanha mies vastasi", "minä sanoi"] {
            assert_eq!(es("fi-FI", si), DECIR, "{si}");
        }
        for no in ["sanoi hän", "sanoi", "ja hän sanoi", "hän sanoi hiljaa"] {
            assert_eq!(es("fi-FI", no), None, "{no}");
        }
        for si in ["va dir", "ella va dir", "digué"] {
            assert_eq!(es("ca-ES", si), DECIR, "{si}");
        }
        assert_eq!(es("gl-ES", "dixo"), DECIR);
        assert_eq!(es("eu-ES", "esan zuen"), DECIR);
    }

    #[test]
    fn cierres_de_cita() {
        assert_eq!(comillas("en-GB"), Comillas { dentro: true, fuera: false, pregunta: true });
        assert_eq!(comillas("es-MX"), Comillas { dentro: false, fuera: true, pregunta: false });
        assert_eq!(comillas("de-DE"), Comillas { dentro: true, fuera: true, pregunta: true });
        assert_eq!(comillas("fi-FI"), Comillas { dentro: false, fuera: false, pregunta: true });
        assert_eq!(comillas("zz-ZZ"), Comillas::default());
        assert!(tras_pregunta("en-US") && tras_pregunta("es-ES") && !tras_pregunta("de-DE") && !tras_pregunta("zz-ZZ"));
        assert!(tras_raya("it-IT") && tras_raya("pt-BR") && tras_raya("fi-FI") && !tras_raya("es-ES") && !tras_raya("en-US"));
        assert!(como_punto("fr-FR", Clase::Formula) && como_punto("fr-FR", Clase::Decir) && !como_punto("es-ES", Clase::Formula));
        // El apartado de la variante solo trae la opción en que se aparta.
        assert!(como_punto("fr-CA", Clase::Vocativo) && !como_punto("fr-CA", Clase::Decir));
        assert_eq!(comillas("fr-CA"), comillas("fr-FR"));
    }

    #[test]
    fn la_tabla_no_tiene_erratas() {
        for (idioma, l) in tabla() {
            let minuscula = |x: &str| !x.is_empty() && x == x.to_lowercase();
            assert!(l.fijas.keys().chain(&l.complementos).all(|x| minuscula(x)), "{idioma}");
            if l.fijas.is_empty() && l.orden == 0 {
                continue;
            }
            assert!(l.formas.iter().chain(&l.solo_vs).all(|x| minuscula(x)), "{idioma}");
            // Una lengua con verbos de decir dice en qué orden van.
            assert_eq!(l.orden == 0, l.formas.is_empty() && l.raices.is_empty(), "{idioma}");
            assert_eq!(l.raices.is_empty(), l.terminaciones.is_empty(), "{idioma}");
            assert_eq!(l.orden & INICIO != 0, !l.participios.is_empty() && !l.auxiliares.is_empty(), "{idioma}");
        }
    }
}
