//! Lector de SSML: lo convierte en un guion para el motor. No comprueba que el
//! documento sea correcto: lo que no entiende se lo salta y dice el texto.

use crate::guion::{Guion, Marca, Prosodia};

/// Convierte un documento SSML en un guion. El texto sin etiquetas también vale.
pub fn a_guion(ssml: &str) -> Guion {
    let mut g = Guion::default();
    // Una entrada por etiqueta abierta: su nombre y lo que había antes de ella.
    let mut pila: Vec<(String, Estado)> = Vec::new();
    let mut e = Estado::default();
    let mut resto = ssml;
    while !resto.is_empty() {
        let corte = resto.find('<').unwrap_or(resto.len());
        if !e.callado && corte > 0 {
            e.poner(&mut g);
            g.texto(&sin_entidades(&resto[..corte]));
        }
        resto = &resto[corte..];
        if resto.is_empty() {
            break;
        }
        // Comentarios, secciones CDATA, declaraciones y etiquetas.
        if let Some(r) = resto.strip_prefix("<!--") {
            resto = r.split_once("-->").map_or("", |x| x.1);
        } else if let Some(r) = resto.strip_prefix("<![CDATA[") {
            let (dentro, fuera) = r.split_once("]]>").unwrap_or((r, ""));
            if !e.callado {
                e.poner(&mut g);
                g.texto(dentro);
            }
            resto = fuera;
        } else if let Some(fin) = fin_de_etiqueta(resto) {
            let etiqueta = &resto[1..fin];
            resto = &resto[fin + 1..];
            if etiqueta.starts_with(['!', '?']) {
                continue;
            }
            if let Some(nombre) = etiqueta.strip_prefix('/') {
                let nombre = local(nombre.trim());
                if let Some(k) = pila.iter().rposition(|p| p.0 == nombre) {
                    if matches!(nombre.as_str(), "p" | "s" | "paragraph" | "sentence") {
                        g.texto("\n");
                    }
                    e = pila.swap_remove(k).1;
                    pila.truncate(k);
                }
                continue;
            }
            let sola = etiqueta.ends_with('/');
            let etiqueta = etiqueta.trim_end_matches('/');
            let corte = etiqueta.find(char::is_whitespace).unwrap_or(etiqueta.len());
            let nombre = local(&etiqueta[..corte]);
            let atributos = atributos(&etiqueta[corte..]);
            let antes = e.clone();
            e.abrir(&nombre, &atributos, &mut g);
            if sola {
                e = antes;
            } else {
                pila.push((nombre, antes));
            }
        } else {
            // Un «<» suelto: es texto.
            if !e.callado {
                e.poner(&mut g);
                g.texto("<");
            }
            resto = &resto[1..];
        }
    }
    g
}

#[derive(Clone, Default)]
struct Estado {
    prosodia: Prosodia,
    idioma: String,
    deletrea: bool,
    callado: bool,
}

impl Estado {
    fn poner(&self, g: &mut Guion) {
        g.idioma(&self.idioma);
        g.prosodia(self.prosodia);
        g.deletrear(self.deletrea);
    }

    fn abrir(&mut self, nombre: &str, atributos: &[(String, String)], g: &mut Guion) {
        let de = |k: &str| atributos.iter().find(|a| a.0 == k).map(|a| a.1.as_str());
        if let Some(l) = de("lang") {
            self.idioma = l.to_string();
        }
        match nombre {
            "mark" => {
                if let Some(n) = de("name") {
                    g.marca(Marca::Nombre(n.to_string()));
                }
            }
            "break" => g.pausa(match (de("time"), de("strength")) {
                (Some(t), _) => milisegundos(t).unwrap_or(250),
                (_, Some("none")) => 0,
                (_, Some("x-weak")) => 50,
                (_, Some("weak")) => 100,
                (_, Some("strong")) => 500,
                (_, Some("x-strong")) => 1000,
                _ => 250,
            }),
            "prosody" => {
                let p = &mut self.prosodia;
                if let Some(f) = de("rate").and_then(|v| factor(v, &[("x-slow", 0.5), ("slow", 0.75), ("fast", 1.5), ("x-fast", 2.0)], false)) {
                    p.velocidad *= f;
                }
                if let Some(f) = de("pitch").and_then(|v| factor(v, &[("x-low", 0.7), ("low", 0.85), ("high", 1.2), ("x-high", 1.4)], false)) {
                    p.tono *= f;
                }
                if let Some(f) = de("volume").and_then(|v| factor(v, &[("silent", 0.0), ("x-soft", 0.25), ("soft", 0.5), ("loud", 1.2), ("x-loud", 1.5)], true)) {
                    p.volumen *= f;
                }
            }
            "say-as" => self.deletrea |= matches!(de("interpret-as"), Some("characters" | "spell-out" | "verbatim" | "tts:char" | "tts:key")),
            "sub" => {
                if let Some(a) = de("alias").filter(|_| !self.callado) {
                    self.poner(g);
                    g.texto(a);
                    self.callado = true;
                }
            }
            "audio" | "desc" | "metadata" | "lexicon" | "meta" => self.callado = true,
            _ => {}
        }
    }
}

/// Fin de la etiqueta que abre `t`, sin contar los «>» que van entre comillas.
fn fin_de_etiqueta(t: &str) -> Option<usize> {
    if !t[1..].starts_with(|c: char| c.is_alphabetic() || matches!(c, '/' | '!' | '?' | '_')) {
        return None;
    }
    let mut comilla = None;
    t.char_indices().find(|&(_, c)| {
        match comilla {
            Some(q) if q == c => comilla = None,
            None if matches!(c, '"' | '\'') => comilla = Some(c),
            _ => {}
        }
        c == '>' && comilla.is_none()
    }).map(|x| x.0)
}

/// Nombre sin el espacio de nombres, en minúsculas.
fn local(n: &str) -> String {
    n.rsplit(':').next().unwrap_or(n).trim().to_ascii_lowercase()
}

fn atributos(mut t: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    while let Some((k, r)) = t.split_once('=') {
        let r = r.trim_start();
        let Some(q) = r.chars().next().filter(|c| matches!(c, '"' | '\'')) else { break };
        let Some((valor, fuera)) = r[1..].split_once(q) else { break };
        v.push((local(k), sin_entidades(valor).trim().to_string()));
        t = fuera;
    }
    v
}

fn sin_entidades(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    let mut resto = t;
    while let Some(i) = resto.find('&') {
        s.push_str(&resto[..i]);
        resto = &resto[i..];
        let c = resto.find(';').filter(|&f| f <= 10).and_then(|f| {
            let c = match &resto[1..f] {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                n => {
                    let n = n.strip_prefix('#')?;
                    let cp = n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())?;
                    char::from_u32(cp)?
                }
            };
            Some((c, f + 1))
        });
        let (c, largo) = c.unwrap_or(('&', 1));
        s.push(c);
        resto = &resto[largo..];
    }
    s + resto
}

fn milisegundos(t: &str) -> Option<u32> {
    let t = t.trim();
    let (n, veces) = match t.strip_suffix("ms") {
        Some(n) => (n, 1.0),
        None => (t.strip_suffix('s')?, 1000.0),
    };
    n.trim().parse::<f32>().ok().filter(|x| x.is_finite()).map(|x| (x * veces).max(0.0) as u32)
}

/// Multiplicador de un valor de prosodia: una palabra («fast»), un porcentaje
/// («80%» es 0,8 y «+20%», 1,2), semitonos («+2st»), decibelios («-6dB») o un
/// número, que en el volumen va de 0 a 100 y en lo demás es ya el multiplicador.
fn factor(v: &str, palabras: &[(&str, f32)], volumen: bool) -> Option<f32> {
    let v = v.trim();
    if let Some(p) = palabras.iter().find(|p| p.0 == v) {
        return Some(p.1);
    }
    let relativo = v.starts_with(['+', '-']);
    let numero = |t: &str| t.trim().parse::<f32>().ok().filter(|x| x.is_finite());
    let f = if let Some(n) = v.strip_suffix('%') {
        numero(n)? / 100.0 + relativo as u8 as f32
    } else if let Some(n) = v.strip_suffix("st") {
        2f32.powf(numero(n)? / 12.0)
    } else if let Some(n) = v.strip_suffix("dB") {
        10f32.powf(numero(n)? / 20.0)
    } else if volumen {
        numero(v)? / 100.0 + relativo as u8 as f32
    } else {
        numero(v).filter(|_| !relativo)?
    };
    Some(f.clamp(0.0, 20.0))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn dicho(s: &str) -> String {
        a_guion(s).texto.replace('\u{1b}', "~")
    }

    #[test]
    fn texto_entidades_y_marcas() {
        let g = a_guion("<?xml version=\"1.0\"?><speak>Uno &amp; dos &lt;tres&#33; <mark name=\"__spd_0\"/>AT&T &#xF1;u <!-- no --><![CDATA[<b>]]></speak>");
        assert_eq!(g.texto.replace('\u{1b}', "~"), "Uno & dos <tres! ~{i=0}AT&T ñu <b>");
        assert_eq!(g.marcas, [Marca::Nombre("__spd_0".into())]);
        assert_eq!(dicho("3 < 5 y 7 > 2"), "3 < 5 y 7 > 2");
    }

    #[test]
    fn prosodia_anidada_vuelve_a_lo_de_antes() {
        assert_eq!(
            dicho("<speak><prosody rate=\"150%\">a<prosody pitch='+20%' rate=\"0.5\">b</prosody>c</prosody>d</speak>"),
            "~{v=150}a~{v=75}~{t=120}b~{v=150}~{t=100}c~{v=100}d"
        );
        assert_eq!(dicho("<prosody pitch='+12st' volume='-6dB'>x</prosody>"), "~{t=200}~{g=50}x");
        assert_eq!(dicho("<prosody rate='rara' pitch='+30Hz'>x</prosody>"), "x");
    }

    #[test]
    fn pausas_idiomas_deletreo_y_sustitutos() {
        assert_eq!(dicho("a<break time=\"1.5s\"/>b<break/>c"), "a~{p=1500}b~{p=250}c");
        assert_eq!(dicho("<speak xml:lang=\"en-US\">a<voice xml:lang='es-MX'>b</voice>c</speak>"), "~{l=en-US}a~{l=es-MX}b~{l=en-US}c");
        assert_eq!(dicho("<say-as interpret-as=\"characters\">nvda</say-as> x"), "~{c=1}nvda~{c=0} x");
        assert_eq!(dicho("<sub alias=\"dos\">2</sub> x<audio src='a.wav'>no</audio>"), "dos x");
    }

    #[test]
    fn nada_lo_rompe() {
        for t in ["", "<", "<a", "<a b=", "<a b='", "</x>", "</>", "&", "&#xFFFFFF;", "<!--", "<![CDATA[", "<break time='-9s'/>", "<a/><//a>", "<ñ>é</ñ>", "&ñññññññññ;"] {
            a_guion(t);
        }
    }
}
