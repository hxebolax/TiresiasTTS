//! Duraciones: lo que dura cada sonido en frases medidas en la voz de
//! referencia. Los datos están en `tests/datos/duraciones_<idioma>.txt` y los
//! escribe `pruebas/referencia/exportar_duraciones.py`. Cada fichero lleva en
//! la cabecera el error que tenía el motor al escribirlo: la media en
//! milisegundos por sonido y el tanto por ciento de sonidos que se apartan
//! 15 ms o más. La prueba falla si el motor de hoy se aparta más que eso.
//!
//! Sirve para que un cambio en las reglas, o un aprendizaje nuevo de las
//! tablas, no estropee sin aviso una frase que ya coincidía. Si el cambio es
//! a propósito, se vuelven a escribir los ficheros y se miran las cifras.

use std::fs;
use std::path::{Path, PathBuf};

use tiresias::idiomas;
use tiresias::motor::Config;

/// Margen sobre las cifras de la cabecera: lo que puede moverse la media por
/// el redondeo, y nada más.
const MARGEN_MS: f64 = 0.02;
const MARGEN_PCT: f64 = 0.05;
/// A partir de cuántos milisegundos se cuenta que un sonido se aparta.
const LEJOS_MS: f32 = 15.0;
/// Frases de cada cien que pueden haber dejado de leerse como cuando se
/// midieron (porque se corrigió la lectura de una palabra) sin que falle.
const ROTAS_PCT: f64 = 2.0;

struct Frase {
    texto: String,
    /// Puesto del sonido en la frase, fonema y milisegundos en la referencia.
    sonidos: Vec<(usize, u8, f32)>,
}

struct Juego {
    idioma: String,
    error_ms: f64,
    lejos_pct: f64,
    frases: Vec<Frase>,
}

fn leer(ruta: &Path) -> Juego {
    let texto = fs::read_to_string(ruta).unwrap_or_else(|e| panic!("{}: {e}", ruta.display()));
    let mut j = Juego { idioma: String::new(), error_ms: 0.0, lejos_pct: 0.0, frases: Vec::new() };
    for linea in texto.lines() {
        if let Some(resto) = linea.strip_prefix('#') {
            if let Some((clave, valor)) = resto.trim().split_once('=') {
                match clave {
                    "idioma" => j.idioma = valor.to_string(),
                    "error_ms" => j.error_ms = valor.parse().expect("error_ms"),
                    "lejos_pct" => j.lejos_pct = valor.parse().expect("lejos_pct"),
                    _ => {}
                }
            }
            continue;
        }
        let Some((frase, datos)) = linea.split_once('\t') else { continue };
        let sonidos = datos
            .split(' ')
            .filter(|x| !x.is_empty())
            .map(|x| {
                let mut p = x.split(':');
                let mut dato = || p.next().unwrap_or_else(|| panic!("{}: «{x}»", ruta.display()));
                (dato().parse().expect("puesto"), dato().parse().expect("fonema"), dato().parse().expect("ms"))
            })
            .collect();
        j.frases.push(Frase { texto: frase.to_string(), sonidos });
    }
    assert!(!j.idioma.is_empty() && !j.frases.is_empty(), "{}: sin idioma o sin frases", ruta.display());
    j
}

/// Fonema y duración en ms de cada sonido de la frase, en orden.
fn duraciones(cfg: &Config, texto: &str) -> Vec<(u8, f32)> {
    let mut out = Vec::new();
    for cl in &tiresias::texto::analizar(texto, &cfg.ajustes, cfg.idioma, &cfg.diccionario, false) {
        let plan = tiresias::acustica::Plan::nuevo(cl, &cfg.voz, &cfg.ajustes);
        for (k, s) in cl.segs.iter().enumerate() {
            out.push((s.fon as u8, plan.inicios[k + 1] - plan.inicios[k]));
        }
    }
    out
}

#[test]
fn las_frases_medidas_duran_lo_mismo() {
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("datos");
    let mut ficheros: Vec<PathBuf> = fs::read_dir(&carpeta)
        .unwrap_or_else(|e| panic!("{}: {e}", carpeta.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("duraciones_") && n.ends_with(".txt")))
        .collect();
    ficheros.sort();
    assert!(!ficheros.is_empty(), "no hay ficheros de duraciones en {}", carpeta.display());
    let mut fallos = Vec::new();
    for ruta in &ficheros {
        let j = leer(ruta);
        let idioma = idiomas::buscar(&j.idioma).unwrap_or_else(|| panic!("no hay {}", j.idioma));
        let cfg = Config { idioma, ..Config::default() };
        let (mut n, mut suma, mut lejos, mut rotas) = (0usize, 0.0f64, 0usize, 0usize);
        let mut peores: Vec<(f32, String)> = Vec::new();
        for fr in &j.frases {
            let d = duraciones(&cfg, &fr.texto);
            if fr.sonidos.iter().any(|&(k, fon, _)| d.get(k).is_none_or(|x| x.0 != fon)) {
                rotas += 1;
                continue;
            }
            for &(k, _, ms) in &fr.sonidos {
                let e = (d[k].1 - ms).abs();
                n += 1;
                suma += e as f64;
                if e >= LEJOS_MS {
                    lejos += 1;
                    peores.push((e, format!("«{}» sonido {k}: {ms:.0} ms en la referencia, {:.0} aquí", fr.texto, d[k].1)));
                }
            }
        }
        let error = suma / n.max(1) as f64;
        let pct = 100.0 * lejos as f64 / n.max(1) as f64;
        let pct_rotas = 100.0 * rotas as f64 / j.frases.len() as f64;
        if error > j.error_ms + MARGEN_MS || pct > j.lejos_pct + MARGEN_PCT || pct_rotas > ROTAS_PCT {
            peores.sort_by(|a, b| b.0.total_cmp(&a.0));
            let muestra: Vec<String> = peores.iter().take(8).map(|x| format!("    {}", x.1)).collect();
            fallos.push(format!(
                "{}: error medio {error:.3} ms (era {:.3}); a {LEJOS_MS} ms o más {pct:.3} % (era {:.3}); {rotas} de {} frases ya no se leen igual\n{}",
                j.idioma,
                j.error_ms,
                j.lejos_pct,
                j.frases.len(),
                muestra.join("\n")
            ));
        }
    }
    assert!(fallos.is_empty(), "las duraciones se apartan de lo medido:\n{}", fallos.join("\n"));
}
