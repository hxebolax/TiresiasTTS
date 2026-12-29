//! Ajustes que la persona guarda, en un fichero de texto con una línea
//! `clave=valor` por ajuste. Las claves numéricas son las del motor, que lista
//! `tiresias-cli --parametros`, más `velocidad_maxima`, `voz` e `idioma`.

use std::path::PathBuf;
use tiresias::motor::Config;
use tiresias::voces::{param, PARAMETROS};

/// Nombre del fichero de los ajustes y del diccionario, dentro de [`carpeta`].
pub const AJUSTES: &str = "ajustes.txt";
pub const DICCIONARIO: &str = "diccionario.txt";

/// Cuántas veces el ritmo normal se alcanza con la velocidad del sistema a tope.
pub const VELOCIDAD_MAXIMA: (i32, i32, i32) = (3, 12, 6);

#[derive(Clone)]
pub struct Preferencias {
    pub config: Config,
    pub velocidad_maxima: i32,
}

impl Default for Preferencias {
    fn default() -> Self {
        Preferencias { config: Config::default(), velocidad_maxima: VELOCIDAD_MAXIMA.2 }
    }
}

/// Las parejas clave y valor de un fichero de ajustes. Se saltan las líneas
/// vacías y los comentarios, que empiezan por «#». Entre la clave y el valor
/// puede ir un igual o un espacio.
pub fn parejas(t: &str) -> impl Iterator<Item = (&str, &str)> {
    t.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| {
        let (k, v) = l.split_once(['=', ' ', '\t'])?;
        Some((k.trim(), v.trim_start_matches([' ', '\t', '=']).trim().trim_matches('"')))
    })
}

impl Preferencias {
    /// Aplica un fichero de ajustes sobre los que hay. Lo que no se entiende se
    /// deja como estaba: un fichero estropeado nunca deja a nadie sin voz.
    pub fn aplicar(&mut self, t: &str) {
        for (k, v) in parejas(t) {
            match k {
                "voz" => _ = self.config.fijar_voz(v),
                "idioma" => _ = self.config.fijar_idioma(v),
                _ => {
                    let Ok(n) = v.parse::<i32>() else { continue };
                    if k == "velocidad_maxima" {
                        self.velocidad_maxima = n.clamp(VELOCIDAD_MAXIMA.0, VELOCIDAD_MAXIMA.1);
                    } else if let Some(p) = PARAMETROS.iter().find(|p| p.clave == k) {
                        self.config.ajustes.fijar(p.id, n);
                    }
                }
            }
        }
    }

    /// Los ajustes de fábrica, los de los ficheros que haya en estas carpetas, por
    /// orden, y el diccionario de la última que lo tenga.
    pub fn cargar(carpetas: &[PathBuf]) -> Preferencias {
        let mut p = Preferencias::default();
        let leer = |f: PathBuf| std::fs::read(f).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
        for c in carpetas {
            if let Some(t) = leer(c.join(AJUSTES)) {
                p.aplicar(&t);
            }
            if let Some(t) = leer(c.join(DICCIONARIO)) {
                p.config.cargar_diccionario(t.trim_start_matches('\u{feff}'));
            }
        }
        p
    }

    /// El fichero de ajustes con lo que se aparta de los de fábrica.
    pub fn a_texto(&self) -> String {
        let mut t = String::from("# Ajustes de las voces de Tiresias TTS. Una línea por ajuste: clave=valor\n");
        let otros = PARAMETROS.iter().map(|p| (p.clave, self.config.ajustes.leer(p.id), p.defecto));
        for (clave, v, fabrica) in otros.chain([("velocidad_maxima", self.velocidad_maxima, VELOCIDAD_MAXIMA.2)]) {
            if v != fabrica {
                t += &format!("{clave}={v}\n");
            }
        }
        t
    }

    /// Multiplicador de ritmo para la velocidad que pide el sistema, de −1 a 1.
    /// Con 0 es el ritmo configurado; con 1, `velocidad_maxima` veces más, y con
    /// −1, un tercio.
    pub fn ritmo(&self, v: f32) -> f32 {
        let v = v.clamp(-1.0, 1.0);
        if v < 0.0 { 3f32.powf(v) } else { (self.velocidad_maxima as f32).powf(v) }
    }

    /// Multiplica la velocidad de la voz por `veces`.
    pub fn acelerar(&mut self, veces: f32) {
        let aj = &mut self.config.ajustes;
        let pedido = aj.tempo() * veces;
        aj.fijar(param::ACELERAR, 0);
        // La escala del motor es exponencial, con un codo: se busca el valor.
        let cual = (0..=250).min_by(|&a, &b| {
            let mut dista = |v| {
                aj.fijar(param::VELOCIDAD, v);
                (aj.tempo() - pedido).abs()
            };
            dista(a).total_cmp(&dista(b))
        });
        aj.fijar(param::VELOCIDAD, cual.unwrap_or(50));
    }
}

/// Carpeta de los ajustes de la persona.
pub fn carpeta() -> Option<PathBuf> {
    let var = |v: &str| std::env::var_os(v).filter(|x| !x.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        var("APPDATA").map(|c| c.join("TiresiasTTS"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|c| c.join(".config"))).map(|c| c.join("tiresias"))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_leen_los_dos_formatos_y_se_ignora_lo_raro() {
        let mut p = Preferencias::default();
        p.aplicar("\u{feff}# comentario\n\ntono = 60\r\nbrillo 70\nvoz \"manto\"\nidioma=fr-CA\nvelocidad_maxima=99\ngraves=mucho\nnada\nvolumen=500\n");
        let aj = &p.config.ajustes;
        assert_eq!((aj.leer(param::TONO), aj.leer(param::BRILLO), aj.leer(param::GRAVES), aj.leer(param::VOLUMEN)), (60, 70, 50, 100));
        assert_eq!((p.config.voz.id, p.config.idioma.codigo(), p.velocidad_maxima), ("manto", "fr-CA", 12));
    }

    #[test]
    fn lo_guardado_se_vuelve_a_leer_igual() {
        let mut p = Preferencias::default();
        p.aplicar("tono=71\nemojis=0\nvelocidad_maxima=9");
        let t = p.a_texto();
        assert_eq!(t.lines().count(), 4);
        let mut q = Preferencias::default();
        q.aplicar(&t);
        assert_eq!(q.a_texto(), t);
    }

    #[test]
    fn la_velocidad_pedida_es_la_que_sale() {
        for veces in [0.4, 1.0, 1.5, 3.0, 6.0] {
            let mut p = Preferencias::default();
            p.acelerar(veces);
            let sale = p.config.ajustes.tempo();
            assert!((sale / veces - 1.0).abs() < 0.02, "{veces}: {sale}");
        }
        let p = Preferencias::default();
        assert_eq!((p.ritmo(0.0), p.ritmo(1.0), p.ritmo(9.0)), (1.0, 6.0, 6.0));
        assert!((p.ritmo(-1.0) - 1.0 / 3.0).abs() < 1e-4);
    }
}
