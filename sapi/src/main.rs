//! `TiresiasVoces.exe`: da de alta las voces de SAPI 5 y tiene sus ajustes.
//!
//! - Sin argumentos abre la ventana de ajustes.
//! - `/registrar` da de alta las voces guardadas, o las de fábrica.
//!   `/registrar es-ES,en-US manto,eco` cambia la selección.
//! - `/desregistrar` las quita todas.
//!
//! Las dos últimas necesitan permiso de administrador. El código de salida es 0
//! si todo va bien y, si no, el número de error de Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod actualizador;
#[cfg(windows)]
mod ventana;

#[cfg(windows)]
fn main() {
    use tiresias_sapi::registro::{Seleccion, SISTEMA};
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let hecho = match args[..] {
        ["/registrar"] => registrar(&SISTEMA.seleccion()),
        ["/registrar", idiomas, voces] => match Seleccion::de_listas(idiomas, voces) {
            Some(s) => registrar(&s),
            None => std::process::exit(87), // parámetro incorrecto
        },
        ["/desregistrar"] => SISTEMA.quitar(),
        _ => {
            ventana::abrir();
            Ok(())
        }
    };
    std::process::exit(hecho.err().map_or(0, |e| e.raw_os_error().unwrap_or(1)));
}

/// Las DLL están junto al programa: la de 64 bits en `x64` y la de 32 en `x86`.
#[cfg(windows)]
fn registrar(s: &tiresias_sapi::registro::Seleccion) -> std::io::Result<()> {
    let carpeta = std::env::current_exe()?.with_file_name("");
    let dll = |bits: &str| {
        let r = carpeta.join(bits).join("TiresiasSapi.dll");
        if r.is_file() { Ok(r) } else { Err(std::io::Error::from_raw_os_error(2)) }
    };
    tiresias_sapi::registro::SISTEMA.registrar(s, &dll("x64")?, &dll("x86")?)
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Este programa es solo para Windows.");
}
