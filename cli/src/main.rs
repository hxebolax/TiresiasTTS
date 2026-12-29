//! Herramienta de línea de órdenes de Tiresias.
//!
//! Convierte texto en un fichero WAV, lista voces, idiomas y parámetros, y
//! mide el rendimiento del motor. Sirve para probar la voz sin lector de
//! pantalla y para automatizar pruebas.

use tiresias::idiomas;
use tiresias::motor::{Evento, Motor};
use tiresias::voces::{PARAMETROS, VOCES};
use std::io::{Read, Write};
use std::time::Instant;

const AYUDA: &str = "\
Tiresias - sintetizador de voz por formantes

Uso:
  tiresias-cli [opciones] \"texto que se va a decir\"

Opciones:
  -o, --salida FICHERO     Fichero WAV de salida (por defecto, salida.wav)
  -f, --archivo FICHERO    Lee el texto de un fichero UTF-8 («-» = entrada estándar)
  -v, --voz ID             Voz (véase --voces)
  -i, --idioma CODIGO      Idioma: es-ES, es-MX, en-US... (véase --idiomas)
  -p, --param CLAVE=VALOR  Fija un parámetro; puede repetirse (véase --parametros)
  -d, --diccionario FICH   Diccionario de pronunciación (líneas «palabra=texto»)
      --deletrear          Deletrea todo el texto
      --voces              Lista las voces
      --idiomas            Lista los idiomas
      --parametros         Lista los parámetros con su rango y valor inicial
      --cantar FICHERO     Canta una partitura (véase docs/es/canto.md) y escribe un WAV estéreo
      --medir              Mide latencia y velocidad de síntesis y no escribe WAV
      --normalizar         Muestra cómo se va a leer el texto y no escribe WAV
      --fonemas            Muestra la transcripción fonética y no escribe WAV
      --por-linea          Con --fonemas: una línea de salida por línea de texto
      --muestra            Muestra el texto de ejemplo del idioma elegido
      --cuadros FICHERO    Vuelca los parámetros del sintetizador cada 5 ms (diagnóstico)
      --segmentos          Muestra la duración de cada segmento y pausa (diagnóstico)
      --tonos              Muestra el contexto melódico de cada palabra (diagnóstico)
      --version            Muestra la versión
  -h, --help               Muestra esta ayuda

Ejemplos:
  tiresias-cli \"Hola, mundo.\"
  tiresias-cli -v manto -p velocidad=70 -o prueba.wav \"Texto rápido.\"
  tiresias-cli -i en-US \"Hello, world.\"
";

fn escribir_wav(ruta: &str, muestras: &[i16], fm: u32, canales: u16) -> std::io::Result<()> {
    let mut f = std::io::BufWriter::new(std::fs::File::create(ruta)?);
    let datos = (muestras.len() * 2) as u32;
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + datos).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&canales.to_le_bytes())?;
    f.write_all(&fm.to_le_bytes())?;
    f.write_all(&(fm * 2 * canales as u32).to_le_bytes())?;
    f.write_all(&(2 * canales).to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&datos.to_le_bytes())?;
    for m in muestras {
        f.write_all(&m.to_le_bytes())?;
    }
    f.flush()
}

fn error(msg: &str) -> ! {
    eprintln!("Error: {msg}");
    std::process::exit(2);
}

/// Transcripción fonética de cada cláusula de un texto.
fn transcribir(texto: &str, motor: &Motor) -> Vec<(String, tiresias::acustica::Clausula)> {
    let c = &motor.config;
    tiresias::texto::analizar(texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter)
        .into_iter()
        .map(|cl| (cl.rasgos.transcripcion(&cl.segs), cl))
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut motor = Motor::nuevo();
    let mut salida = String::from("salida.wav");
    let mut texto: Option<String> = None;
    let mut medir = false;
    let mut cantar: Option<String> = None;
    let mut normalizar = false;
    let mut fonemas = false;
    let mut por_linea = false;
    let mut muestra = false;
    let mut cuadros: Option<String> = None;
    let mut segmentos = false;
    let mut tonos = false;
    let mut i = 0;
    let valor = |i: &mut usize| -> String {
        *i += 1;
        args.get(*i).cloned().unwrap_or_else(|| error("falta el valor de la última opción"))
    };
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print!("{AYUDA}");
                return;
            }
            "--version" => {
                println!("Tiresias {}", tiresias::VERSION);
                return;
            }
            "--voces" => {
                for v in VOCES {
                    println!("{}\t{}\t{}", v.id, v.nombre, v.descripcion[0]);
                }
                return;
            }
            "--idiomas" => {
                for l in idiomas::lista() {
                    println!("{}\t{}", l.codigo(), l.nombre()[0]);
                }
                return;
            }
            "--parametros" => {
                for p in PARAMETROS {
                    println!("{}\tde {} a {}\tinicial {}", p.clave, p.min, p.max, p.defecto);
                }
                return;
            }
            "--cantar" => {
                let ruta = valor(&mut i);
                let partitura = match std::fs::read(&ruta) {
                    Ok(b) => String::from_utf8_lossy(&b).into_owned(),
                    Err(e) => error(&format!("no puedo leer {ruta}: {e}")),
                };
                cantar = Some(partitura);
            }
            "--medir" => medir = true,
            "--muestra" => muestra = true,
            "--normalizar" => normalizar = true,
            "--fonemas" => fonemas = true,
            "--por-linea" => por_linea = true,
            "--cuadros" => cuadros = Some(valor(&mut i)),
            "--segmentos" => segmentos = true,
            "--tonos" => tonos = true,
            "--deletrear" => motor.config.modo_caracter = true,
            "-o" | "--salida" => salida = valor(&mut i),
            "-f" | "--archivo" => {
                let ruta = valor(&mut i);
                let mut s = String::new();
                let r = if ruta == "-" {
                    std::io::stdin().read_to_string(&mut s).map(|_| ())
                } else {
                    std::fs::read(&ruta).map(|b| s = String::from_utf8_lossy(&b).into_owned())
                };
                if let Err(e) = r {
                    error(&format!("no puedo leer {ruta}: {e}"));
                }
                texto = Some(s);
            }
            "-v" | "--voz" => {
                let v = valor(&mut i);
                if !motor.config.fijar_voz(&v) {
                    error(&format!("no existe la voz «{v}»; use --voces"));
                }
            }
            "-i" | "--idioma" => {
                let v = valor(&mut i);
                if !motor.config.fijar_idioma(&v) {
                    error(&format!("no existe el idioma «{v}»; use --idiomas"));
                }
            }
            "-d" | "--diccionario" => {
                let ruta = valor(&mut i);
                match std::fs::read(&ruta) {
                    Ok(b) => {
                        motor.config.cargar_diccionario(&String::from_utf8_lossy(&b));
                    }
                    Err(e) => error(&format!("no puedo leer {ruta}: {e}")),
                }
            }
            "-p" | "--param" => {
                let v = valor(&mut i);
                let Some((k, n)) = v.split_once('=') else { error("el parámetro debe escribirse clave=valor") };
                let Some(p) = PARAMETROS.iter().find(|p| p.clave == k.trim()) else {
                    error(&format!("no existe el parámetro «{k}»; use --parametros"))
                };
                let Ok(n) = n.trim().parse::<i32>() else { error("el valor del parámetro debe ser un número entero") };
                motor.config.ajustes.fijar(p.id, n);
            }
            "--" => {
                texto = Some(args[i + 1..].join(" "));
                break;
            }
            otro if otro.starts_with("--") && otro.len() > 2 && otro[2..].chars().all(|c| c.is_ascii_lowercase() || c == '-') && !otro[2..].starts_with('-') => {
                error(&format!("opción desconocida: {otro}"))
            }
            otro => texto = Some(otro.to_string()),
        }
        i += 1;
    }
    if let Some(partitura) = cantar {
        match tiresias::canto::interpretar(&partitura) {
            Ok(m) => {
                if let Err(e) = escribir_wav(&salida, &m, tiresias::canto::FM_CANTO, 2) {
                    error(&format!("no puedo escribir {salida}: {e}"));
                }
                println!("{salida}: {:.2} s, {} Hz, estéreo", m.len() as f64 / 2.0 / tiresias::canto::FM_CANTO as f64, tiresias::canto::FM_CANTO);
            }
            Err(e) => error(&e),
        }
        return;
    }
    if muestra {
        println!("{}", motor.config.idioma.palabras().muestra);
        return;
    }
    let Some(texto) = texto else {
        print!("{AYUDA}");
        std::process::exit(2);
    };
    if normalizar {
        let c = &motor.config;
        println!("{}", tiresias::texto::normalizar(&texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter));
        return;
    }
    if let Some(ruta) = cuadros {
        // Diagnóstico: vuelca los parámetros del sintetizador cada 5 ms.
        let c = &motor.config;
        let mut t = String::from("step	f0	av	oq	tl	di	ah	af	f1	b1	f2	b2	f3	b3	f4	b4	f5	a1f	a2f	a3f	a4f	a5f	ab	fnz
");
        for cl in tiresias::texto::analizar(&texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter) {
            let mut plan = tiresias::acustica::Plan::nuevo(&cl, &c.voz, &c.ajustes);
            let mut ms = 0.0f32;
            while ms < plan.duracion_ms {
                let q = plan.cuadro(ms);
                t.push_str(&format!(
                    "5	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}	{:.0}
",
                    q.f0 * 10.0, q.av, q.oq, q.tl, q.di, q.ah, q.af, q.f[0], q.b[0], q.f[1], q.b[1], q.f[2], q.b[2], q.f[3], q.b[3], q.f[4],
                    q.a[0], q.a[1], q.a[2], q.a[3], q.a[4], q.ab, q.fnz
                ));
                ms += 5.0;
            }
        }
        if let Err(e) = std::fs::write(&ruta, t) {
            error(&format!("no puedo escribir {ruta}: {e}"));
        }
        return;
    }
    if tonos {
        // Diagnóstico para `entrenar_tonos.py`. El texto lleva una frase por
        // línea y, tras un tabulador, el acento de cada palabra («0,2,5|2»: lo
        // que destaca, 0, 1 o 2, más cuatro veces su tipo de tono, y «|» entre
        // cláusulas); sin eso, lo decide el motor. Por cada frase
        // salen los rasgos de sus palabras (P), los de sus zonas (1 si hacen
        // figura las que destacan a medias, 2 si solo las que destacan del
        // todo) y una línea vacía.
        let c = &motor.config;
        let lista = |r: &[u8]| r.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
        for l in texto.lines() {
            let (frase, dados) = l.split_once('\t').unwrap_or((l, ""));
            for (k, cl) in tiresias::texto::analizar(frase, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter).iter().enumerate() {
                let plan = tiresias::acustica::Plan::nuevo(cl, &c.voz, &c.ajustes);
                let dur: Vec<f32> = plan.inicios.windows(2).map(|x| x[1] - x[0]).collect();
                let mut p = tiresias::tonos::palabras(cl);
                let dado: Vec<u8> = dados.split('|').nth(k).unwrap_or("").split(',').filter_map(|x| x.parse().ok()).collect();
                match Some(dado).filter(|d| d.len() == p.len()) {
                    Some(d) => p.iter_mut().zip(d).filter(|(p, _)| p.tonica.is_some()).for_each(|(p, d)| (p.destaca, p.tipo) = ((d & 3).min(2), d >> 2)),
                    None => {
                        if let Some(t) = cl.rasgos.tonos {
                            p = t.acentos(cl);
                        }
                    }
                }
                for j in 0..p.len() {
                    println!("P\t{k}\t{}\t{}", p[j].destaca + 4 * p[j].tipo, lista(&tiresias::tonos::rasgos_palabra(cl, &p, j)));
                }
                for umbral in [1, 2] {
                    for z in tiresias::tonos::zonas(cl, &p, &dur, umbral) {
                        println!("{umbral}\t{k}\t{}\t{}", lista(&z.r), z.anclas.map(|x| x.to_string()).join(","));
                    }
                }
            }
            println!();
        }
        return;
    }
    if segmentos {
        // Diagnóstico: una línea por segmento (fonema, clase, acento, inicio
        // y duración en ms) y una línea «pausa» tras cada cláusula.
        let c = &motor.config;
        let cls = tiresias::texto::analizar(&texto, &c.ajustes, c.idioma, &c.diccionario, c.modo_caracter);
        let mut t0 = 0.0f32;
        for (k, cl) in cls.iter().enumerate() {
            let plan = tiresias::acustica::Plan::nuevo(cl, &c.voz, &c.ajustes);
            let plan_ctx = tiresias::plantillas::contextos(cl);
            for (j, s) in cl.segs.iter().enumerate() {
                let (a, b) = (plan.inicios[j], plan.inicios[j + 1]);
                let vecinos: Vec<String> = plan_ctx[j].iter().map(|x| x.to_string()).collect();
                println!(
                    "{}\t{:?}\t{}\t{:.1}\t{:.1}\t{}\t{}\t{}\t{}",
                    s.fon.afi(),
                    cl.dato(s.fon).clase,
                    s.acento,
                    t0 + a,
                    b - a,
                    if s.ini_palabra { "p" } else { "" },
                    if s.largo { "L" } else { "" },
                    s.fon as u8,
                    vecinos.join(",")
                );
            }
            let fin = plan.inicios.last().copied().unwrap_or(0.0);
            // El punto y coma lleva el tonema de los dos puntos; aquí se dice cuál es.
            let signo = if cl.matiz.punto_y_coma { "PuntoYComa".to_string() } else { format!("{:?}", cl.tonema) };
            println!("cola\tCola\t0\t{:.1}\t{:.1}\t{signo}", t0 + fin, plan.duracion_ms - fin);
            t0 += plan.duracion_ms;
            if k + 1 < cls.len() {
                let p = tiresias::motor::pausa_real(cl, &c.ajustes);
                println!("pausa\tPausa\t0\t{:.1}\t{:.1}\t", t0, p);
                t0 += p;
            }
        }
        return;
    }
    if fonemas {
        if por_linea {
            // Una línea de salida por cada línea del texto, con «|» entre cláusulas.
            for l in texto.lines() {
                let v: Vec<String> = transcribir(l, &motor).into_iter().map(|(s, _)| s).collect();
                println!("{}", v.join(" | "));
            }
        } else {
            for (linea, cl) in transcribir(&texto, &motor) {
                println!("{linea}  [{:?}, pausa {:.0} ms]", cl.tonema, cl.pausa_ms);
            }
        }
        return;
    }
    let fm = motor.frecuencia();
    if medir {
        let ini = Instant::now();
        let mut primero = None;
        let mut total = 0usize;
        motor.hablar(&texto, |e| {
            if let Evento::Audio(a) = e {
                if primero.is_none() {
                    primero = Some(ini.elapsed());
                }
                total += a.len();
            }
            true
        });
        let dur = ini.elapsed();
        let audio = total as f64 / fm as f64;
        println!("Primer bloque de sonido: {:.3} ms", primero.map(|p| p.as_secs_f64() * 1000.0).unwrap_or(0.0));
        println!("Sonido generado: {audio:.2} s en {:.1} ms", dur.as_secs_f64() * 1000.0);
        if dur.as_secs_f64() > 0.0 {
            println!("Velocidad: {:.0} veces más rápido que el tiempo real", audio / dur.as_secs_f64());
        }
        return;
    }
    let muestras = motor.a_muestras(&texto);
    if let Err(e) = escribir_wav(&salida, &muestras, fm, 1) {
        error(&format!("no puedo escribir {salida}: {e}"));
    }
    println!("{salida}: {:.2} s, {fm} Hz", muestras.len() as f64 / fm as f64);
}
