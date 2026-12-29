//! `sd_tiresias`: módulo de voz para Speech Dispatcher, el servicio que usan Orca y
//! los demás programas de Linux para hablar.
//!
//! El servicio lo arranca, le habla por la entrada estándar y escucha por la
//! salida. El sonido se le entrega a él, que es quien lo reproduce. El protocolo
//! está en la documentación de Speech Dispatcher y en su `module_process.c`.
//!
//! Hay dos hilos: uno lee las órdenes y el otro habla. Mientras habla, mira entre
//! bloque y bloque si ha llegado una orden de callar; las demás esperan su turno.

mod mensaje;

use mensaje::{Clase, Pedido};
use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use tiresias::idiomas;
use tiresias::motor::{Evento, Motor};
use tiresias::voces::VOCES;
use tiresias_comun::guion::Marca;
use tiresias_comun::preferencias::{carpeta, Preferencias};

fn main() {
    let (manda, ordenes) = channel();
    std::thread::spawn(move || {
        let mut entrada = std::io::stdin().lock();
        loop {
            let mut b = Vec::new();
            match entrada.read_until(b'\n', &mut b) {
                Ok(n) if n > 0 => {
                    while b.last().is_some_and(|c| matches!(c, b'\n' | b'\r')) {
                        b.pop();
                    }
                    if manda.send(String::from_utf8_lossy(&b).into_owned()).is_err() {
                        return;
                    }
                }
                _ => return, // el servicio se ha ido
            }
        }
    });
    // El servicio pasa como argumento el fichero del módulo; al lado están los
    // ajustes de todo el equipo, y por encima mandan los de la persona.
    let mut carpetas = vec![PathBuf::from("/etc/tiresias")];
    carpetas.extend(carpeta());
    let mut m = Modulo { ordenes, espera: VecDeque::new(), salida: std::io::BufWriter::new(std::io::stdout().lock()), motor: Motor::nuevo(), pedido: Pedido::default(), carpetas };
    std::process::exit(if m.atender().is_some() { 0 } else { 1 });
}

struct Modulo<S: Write> {
    ordenes: Receiver<String>,
    /// Órdenes que llegaron mientras hablaba.
    espera: VecDeque<String>,
    salida: S,
    motor: Motor,
    pedido: Pedido,
    carpetas: Vec<PathBuf>,
}

/// Cómo ha terminado de hablar.
enum Fin {
    Entero,
    Callado,
    Pausado,
}

impl<S: Write> Modulo<S> {
    fn linea(&mut self) -> Option<String> {
        self.espera.pop_front().or_else(|| self.ordenes.recv().ok())
    }

    /// Contesta. Si el servicio ya no escucha, devuelve `None` y el módulo termina.
    fn di(&mut self, t: &str) -> Option<()> {
        writeln!(self.salida, "{t}").ok()?;
        self.salida.flush().ok()
    }

    /// Las líneas que siguen hasta la que solo tiene un punto.
    fn bloque(&mut self) -> Option<Vec<String>> {
        let mut v = Vec::new();
        loop {
            let l = self.linea()?;
            if l == "." {
                return Some(v);
            }
            // El servicio dobla el punto del principio de una línea.
            v.push(l.strip_prefix('.').map(str::to_string).unwrap_or(l));
        }
    }

    /// Bucle principal. `Some` si el servicio pide terminar; `None` si se corta.
    fn atender(&mut self) -> Option<()> {
        if self.linea()? != "INIT" {
            return None;
        }
        self.di(&format!("299-Tiresias TTS {}\n299 OK LOADED SUCCESSFULLY", env!("CARGO_PKG_VERSION")))?;
        loop {
            let l = self.linea()?;
            match l.trim_end() {
                "SPEAK" => self.hablar(Clase::Texto)?,
                "CHAR" => self.hablar(Clase::Caracter)?,
                "KEY" => self.hablar(Clase::Tecla)?,
                "SOUND_ICON" => self.hablar(Clase::Icono)?,
                // Ya no hay nada sonando aquí: lo que quede lo corta el servicio.
                "STOP" | "PAUSE" => {}
                "SET" => {
                    self.di("203 OK RECEIVING SETTINGS")?;
                    for l in self.bloque()? {
                        if let Some((k, v)) = l.split_once('=') {
                            self.pedido.fijar(k, v);
                        }
                    }
                    self.di("203 OK SETTINGS RECEIVED")?;
                }
                "AUDIO" => {
                    self.di("207 OK RECEIVING AUDIO SETTINGS")?;
                    // Solo se entrega el sonido al servicio, que lo sabe hacer desde la 0.11.
                    let bien = self.bloque()?.iter().any(|l| l == "audio_output_method=server");
                    self.di(if bien { "203 OK AUDIO INITIALIZED" } else { "303 ERROR INVALID PARAMETER OR VALUE" })?;
                }
                "LOGLEVEL" => {
                    self.di("207 OK RECEIVING LOGLEVEL SETTINGS")?;
                    self.bloque()?;
                    self.di("203 OK LOGLEVEL SET")?;
                }
                l if l.starts_with("DEBUG ON") => self.di("200 OK DEBUGGING ON")?,
                l if l.starts_with("DEBUG") => self.di("200 OK DEBUGGING OFF")?,
                l if l.starts_with("LIST VOICES") => self.voces(&l["LIST VOICES".len()..])?,
                "QUIT" => return self.di("210 OK QUIT"),
                _ => self.di("300 ERR UNKNOWN COMMAND")?,
            }
        }
    }

    /// Todas las voces en todos los idiomas, o solo en los del idioma pedido.
    fn voces(&mut self, filtro: &str) -> Option<()> {
        let mut filtro = filtro.split_whitespace();
        let (idioma, variante) = (filtro.next().map(str::to_lowercase), filtro.next().map(str::to_lowercase));
        let mut t = String::new();
        for i in idiomas::lista() {
            let c = i.codigo();
            let minusculas = c.to_lowercase();
            if idioma.as_ref().is_some_and(|p| *p != minusculas && Some(p.as_str()) != minusculas.split('-').next()) {
                continue;
            }
            for v in VOCES.iter().filter(|v| variante.as_ref().is_none_or(|x| x == v.id)) {
                t += &format!("200-{}\t{c}\t{}\n", mensaje::nombre(v, c), v.id);
            }
        }
        self.di(&if t.is_empty() { "304 CANT LIST VOICES".to_string() } else { t + "200 OK VOICE LIST SENT" })
    }

    fn hablar(&mut self, clase: Clase) -> Option<()> {
        self.di("202 OK RECEIVING MESSAGE")?;
        let texto = self.bloque()?.join("\n");
        if texto.is_empty() {
            return self.di("301 ERROR CANT SPEAK");
        }
        // Se leen en cada mensaje: un cambio en los ajustes se oye enseguida.
        self.motor.config = self.pedido.config(&Preferencias::cargar(&self.carpetas));
        let g = self.pedido.guion(&texto, clase);
        self.di("200 OK SPEAKING\n701 BEGIN")?;
        let hz = self.motor.frecuencia();
        let (ordenes, espera, salida) = (&self.ordenes, &mut self.espera, &mut self.salida);
        let mut fin = Some(Fin::Entero);
        // Se junta un poco de sonido en cada envío: 20 milésimas la primera vez,
        // para empezar enseguida, y 100 después.
        let mut junto: Vec<i16> = Vec::new();
        let mut tope = hz as usize / 50;
        self.motor.hablar(&g.texto, |e| {
            let enviado = match e {
                Evento::Audio(a) => {
                    junto.extend_from_slice(a);
                    if junto.len() < tope {
                        Ok(())
                    } else {
                        tope = hz as usize / 10;
                        enviar(salida, &mut junto, hz)
                    }
                }
                Evento::Marca(n) => match g.marcas.get(n as usize) {
                    Some(Marca::Nombre(n)) => enviar(salida, &mut junto, hz).and_then(|_| write!(salida, "700-{n}\n700 INDEX MARK\n")).and_then(|_| salida.flush()),
                    _ => Ok(()),
                },
            };
            if enviado.is_err() {
                fin = None;
                return false;
            }
            loop {
                match ordenes.try_recv() {
                    Ok(o) if o == "STOP" => fin = Some(Fin::Callado),
                    Ok(o) if o == "PAUSE" => fin = Some(Fin::Pausado),
                    Ok(o) => {
                        espera.push_back(o);
                        continue;
                    }
                    Err(TryRecvError::Empty) => return true,
                    Err(TryRecvError::Disconnected) => fin = None,
                }
                return false;
            }
        });
        let cierre = match fin? {
            Fin::Entero => {
                enviar(&mut self.salida, &mut junto, hz).ok()?;
                "702 END"
            }
            Fin::Callado => "703 STOP",
            Fin::Pausado => "704 PAUSE",
        };
        self.di(cierre)
    }
}

/// Entrega un trozo de sonido y lo vacía. En los datos, el salto de línea y el
/// octeto 0x7D van precedidos de 0x7D y con el bit 5 cambiado.
fn enviar(s: &mut impl Write, m: &mut Vec<i16>, hz: u32) -> std::io::Result<()> {
    if m.is_empty() {
        return Ok(());
    }
    write!(s, "705-bits=16\n705-num_channels=1\n705-sample_rate={hz}\n705-num_samples={}\n705-big_endian=0\n705-AUDIO\0", m.len())?;
    let mut b = Vec::with_capacity(m.len() * 2 + 64);
    for o in m.drain(..).flat_map(i16::to_le_bytes) {
        if matches!(o, b'\n' | 0x7D) {
            b.extend([0x7D, o ^ 0x20]);
        } else {
            b.push(o);
        }
    }
    s.write_all(&b)?;
    s.write_all(b"\n705 AUDIO\n")?;
    s.flush()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Pasa unas órdenes al módulo y devuelve lo que contesta, con el sonido aparte.
    fn charla(ordenes: &str) -> (String, usize) {
        let (manda, recibe) = channel();
        ordenes.lines().for_each(|l| manda.send(l.to_string()).unwrap());
        let mut m = Modulo { ordenes: recibe, espera: VecDeque::new(), salida: Vec::new(), motor: Motor::nuevo(), pedido: Pedido::default(), carpetas: Vec::new() };
        let _manda = manda; // el servicio sigue ahí
        m.atender();
        let (mut texto, mut octetos) = (String::new(), 0);
        for l in m.salida.split(|&c| c == b'\n') {
            if let Some(datos) = l.strip_prefix(b"705-AUDIO\0") {
                octetos += datos.len() - datos.iter().filter(|&&c| c == 0x7D).count();
            } else if !l.starts_with(b"705") {
                texto += std::str::from_utf8(l).unwrap();
                texto.push('\n');
            }
        }
        (texto, octetos)
    }

    #[test]
    fn conversacion_entera() {
        let (t, n) = charla("INIT\nAUDIO\naudio_output_method=server\n.\nSET\nrate=20\nlanguage=es\nsynthesis_voice=NULL\n.\nSPEAK\n<speak>Hola <mark name=\"__spd_0\"/>mundo.\n..5\n</speak>\n.\nQUIT");
        assert_eq!(
            t.trim_end().lines().skip(1).collect::<Vec<_>>(),
            [
                "299 OK LOADED SUCCESSFULLY", "207 OK RECEIVING AUDIO SETTINGS", "203 OK AUDIO INITIALIZED", "203 OK RECEIVING SETTINGS",
                "203 OK SETTINGS RECEIVED", "202 OK RECEIVING MESSAGE", "200 OK SPEAKING", "701 BEGIN", "700-__spd_0", "700 INDEX MARK", "702 END", "210 OK QUIT",
            ]
        );
        assert!(n > 22050, "{n}");
        assert_eq!(n % 2, 0);
    }

    #[test]
    fn callar_corta_y_lo_demas_espera() {
        let largo = "SPEAK\nUna frase muy larga que no se va a oír entera porque enseguida llega la orden de callar.\n.\n";
        let (t, n) = charla(&format!("INIT\n{largo}SET\nrate=0\n.\nSTOP\nQUIT"));
        assert!(t.contains("701 BEGIN\n703 STOP\n203 OK RECEIVING SETTINGS\n203 OK SETTINGS RECEIVED\n210 OK QUIT"), "{t}");
        assert!(n < 10_000, "{n}");
        assert!(charla(&format!("INIT\n{largo}PAUSE\nQUIT")).0.contains("704 PAUSE"));
    }

    #[test]
    fn lista_de_voces() {
        let cuantas = |f: &str| charla(&format!("INIT\nLIST VOICES{f}\nQUIT")).0.lines().filter(|l| l.starts_with("200-")).count();
        assert_eq!(cuantas(""), idiomas::lista().len() * VOCES.len());
        assert_eq!(cuantas(" en"), 2 * VOCES.len());
        assert_eq!(cuantas(" fr-CA manto"), 1);
        assert!(charla("INIT\nLIST VOICES ja\nQUIT").0.contains("304 CANT LIST VOICES"));
    }

    #[test]
    fn ordenes_raras() {
        assert!(charla("INIT\nBAILA\nSPEAK\n.\nDEBUG OFF \nQUIT").0.ends_with("300 ERR UNKNOWN COMMAND\n202 OK RECEIVING MESSAGE\n301 ERROR CANT SPEAK\n200 OK DEBUGGING OFF\n210 OK QUIT\n\n"));
        assert_eq!(charla("HOLA").0, "\n");
    }
}
