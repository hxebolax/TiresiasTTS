//! Lo que pide Speech Dispatcher y cómo se le dice al motor.

use tiresias::motor::Config;
use tiresias::voces::{param, Voz, VOCES};
use tiresias_comun::guion::Guion;
use tiresias_comun::preferencias::Preferencias;
use tiresias_comun::ssml;

#[derive(Clone, Copy, PartialEq)]
pub enum Clase {
    Texto,
    Caracter,
    Tecla,
    Icono,
}

/// Los ajustes que manda el servicio antes de cada mensaje. Los números van de
/// −100 a 100 y el 0 es el valor configurado en Tiresias.
pub struct Pedido {
    velocidad: f32,
    tono: f32,
    entonacion: i32,
    volumen: i32,
    puntuacion: Option<i32>,
    deletrea: bool,
    mayusculas: i32,
    idioma: String,
    voz: String,
    tipo: String,
}

impl Default for Pedido {
    fn default() -> Self {
        Pedido { velocidad: 0.0, tono: 0.0, entonacion: 0, volumen: 100, puntuacion: None, deletrea: false, mayusculas: 0, idioma: String::new(), voz: String::new(), tipo: String::new() }
    }
}

/// Nombre de una voz en un idioma, como `Manto-es-ES`: sin espacios, porque el
/// servicio no los admite.
pub fn nombre(v: &Voz, idioma: &str) -> String {
    format!("{}-{idioma}", v.nombre)
}

impl Pedido {
    pub fn fijar(&mut self, clave: &str, v: &str) {
        let v = if v == "NULL" { "" } else { v.trim() };
        let numero = || v.parse::<i32>().unwrap_or(0).clamp(-100, 100);
        match clave.trim() {
            "rate" => self.velocidad = numero() as f32 / 100.0,
            "pitch" => self.tono = numero() as f32 / 100.0,
            "pitch_range" => self.entonacion = numero(),
            "volume" => self.volumen = numero(),
            "punctuation_mode" => self.puntuacion = ["none", "some", "most", "all"].iter().position(|x| *x == v).map(|x| x as i32),
            "spelling_mode" => self.deletrea = v == "on",
            "cap_let_recogn" => self.mayusculas = ["none", "spell", "icon"].iter().position(|x| *x == v).unwrap_or(0) as i32,
            "language" => self.idioma = v.to_string(),
            "synthesis_voice" => self.voz = v.to_string(),
            "voice" => self.tipo = v.to_ascii_lowercase(),
            _ => {}
        }
    }

    pub fn config(&self, p: &Preferencias) -> Config {
        let mut p = p.clone();
        p.acelerar(p.ritmo(self.velocidad));
        let mut c = p.config;
        // Primero el idioma y el tipo de voz; una voz pedida por su nombre manda más.
        c.fijar_idioma(&self.idioma);
        // «male1» es lo que manda el servicio si nadie ha elegido: la voz configurada.
        let de_tipo = match self.tipo.as_str() {
            "male2" => "orfeo",
            "male3" => "atlas",
            "female1" => "manto",
            "female2" => "dafne",
            "female3" => "hecuba",
            "child_male" | "child_female" => "icaro",
            _ => "",
        };
        c.fijar_voz(de_tipo);
        let (voz, idioma) = self.voz.split_once('-').unwrap_or((&self.voz, ""));
        if let Some(v) = VOCES.iter().find(|v| v.nombre.eq_ignore_ascii_case(voz) || v.id.eq_ignore_ascii_case(voz)) {
            c.fijar_voz(v.id);
            c.fijar_idioma(idioma);
        }
        let aj = &mut c.ajustes;
        aj.fijar(param::ENTONACION, aj.leer(param::ENTONACION) + self.entonacion / 2);
        if let Some(n) = self.puntuacion {
            aj.fijar(param::PUNTUACION, n);
        }
        match self.mayusculas {
            1 => _ = aj.fijar(param::DECIR_MAYUSCULA, 1),
            2 => _ = aj.fijar(param::MAYUSCULAS_TONO, 50),
            _ => {}
        }
        c
    }

    pub fn guion(&self, texto: &str, clase: Clase) -> Guion {
        // El tono y el volumen van delante del texto, y dentro mandan los del SSML.
        let tono = 100.0 * 2f32.powf(self.tono);
        let volumen = (self.volumen + 100) / 2;
        let cabeza = format!("<prosody pitch=\"{tono}%\" volume=\"{volumen}\">");
        let escapa = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;");
        let cuerpo = match clase {
            Clase::Texto if self.deletrea => format!("<say-as interpret-as=\"characters\">{texto}</say-as>"),
            Clase::Texto => texto.to_string(),
            Clase::Icono => escapa(&texto.replace(['-', '_'], " ")),
            Clase::Caracter => deletreado(&escapa(if texto == "space" { " " } else { texto })),
            // «control_a», «shift_kp_enter»: las teclas de una letra se deletrean.
            Clase::Tecla => texto
                .split('_')
                .map(|t| match t {
                    "" => deletreado("_"),
                    "space" => deletreado(" "),
                    t if t.chars().count() == 1 => deletreado(&escapa(t)),
                    t => escapa(t),
                })
                .collect::<Vec<_>>()
                .join(" "),
        };
        ssml::a_guion(&(cabeza + &cuerpo))
    }
}

fn deletreado(t: &str) -> String {
    format!("<say-as interpret-as=\"characters\">{t}</say-as>")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con(pares: &[(&str, &str)]) -> Pedido {
        let mut p = Pedido::default();
        pares.iter().for_each(|x| p.fijar(x.0, x.1));
        p
    }

    #[test]
    fn voz_e_idioma() {
        let de = |pares: &[(&str, &str)]| {
            let c = con(pares).config(&Preferencias::default());
            (c.voz.id, c.idioma.codigo())
        };
        assert_eq!(de(&[("language", "en-gb"), ("voice", "male1"), ("synthesis_voice", "NULL")]), ("tiresias", "en-GB"));
        assert_eq!(de(&[("language", "en"), ("voice", "female1")]), ("manto", "en-US"));
        assert_eq!(de(&[("language", "en"), ("synthesis_voice", "Orfeo-ca-ES-valencia")]), ("orfeo", "ca-ES-valencia"));
        assert_eq!(de(&[("language", "ja"), ("synthesis_voice", "nadie")]), ("tiresias", "es-ES"));
    }

    #[test]
    fn numeros_del_servicio() {
        let c = con(&[("rate", "100"), ("pitch_range", "-100"), ("punctuation_mode", "all")]).config(&Preferencias::default());
        assert!((c.ajustes.tempo() - 6.0).abs() < 0.1);
        assert_eq!((c.ajustes.leer(param::ENTONACION), c.ajustes.leer(param::PUNTUACION)), (0, 3));
    }

    #[test]
    fn letras_y_teclas() {
        let ve = |t, c| con(&[]).guion(t, c).texto.replace('\u{1b}', "~");
        assert_eq!(ve("<", Clase::Caracter), "~{c=1}<");
        assert_eq!(ve("space", Clase::Caracter), "~{c=1} ");
        assert_eq!(ve("control_a", Clase::Tecla), "control ~{c=1}a");
        assert_eq!(con(&[("pitch", "100"), ("volume", "0")]).guion("a &amp; b", Clase::Texto).texto.replace('\u{1b}', "~"), "~{t=200}~{g=50}a & b");
    }
}
