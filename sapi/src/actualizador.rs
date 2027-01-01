//! Versiones nuevas de las voces, publicadas en GitHub y firmadas por el autor.
//!
//! 1. Se lee el manifiesto de la última versión: una línea `firma=` y, debajo, el
//!    texto firmado, con la versión, el tamaño, el SHA-256 y las novedades. Lo hace
//!    `nvda/firmar.py sapi`, con la misma clave que las del complemento de NVDA.
//! 2. Si es más nueva y la persona quiere, se descarga el instalador y se compara
//!    con lo firmado. Sin la firma del autor no se abre nada.
//! 3. El instalador pide el permiso de administrador y hace el resto.
//!
//! La red y la criptografía son las de Windows (WinHTTP y CNG).

use crate::ventana::{ejecutar, escribir, mensaje, ruta, t, Ventana, TITULO};
use std::ffi::c_void;
use std::io::{Error, ErrorKind, Read, Result};
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tiresias_comun::preferencias::parejas;
use tiresias_sapi::com::ancha;

const SERVIDOR: &str = "github.com";
const PUBLICADO: &str = "/hxebolax/TiresiasTTS/releases";
const MANIFIESTO: &str = "TiresiasTTS-SAPI5-actualizacion.txt";
const PROGRAMA: &str = "TiresiasTTS-SAPI5";
/// Lo que se recuerda entre una vez y otra, en la carpeta de los ajustes.
const FICHERO: &str = "actualizaciones.txt";
const CADA_S: u64 = 6 * 3600;
const MAXIMO: usize = 128 << 20;

/// La clave pública del autor: la de `nvda/addon/globalPlugins/tiresias/firma.py`.
const CLAVE_PUBLICA: &str = concat!(
    "lqEdMeiuiEvQCpsF+SQWt+ms2OxPWacJx8zWGdlg1xyvpOaQNhCHjDv3XdCc3QBqWLk5SQutSHbDj1MItRMwIDI6Hwmo5AzA",
    "N91biEJKdA3jBDyqCJTo2BZHRDmC3v/nlsDjAiUfyrflhIhysTCOJEauH4kBsg/Ess6uuRg5DKv0WB5yykD8dvbFOm+usLPa",
    "XqrqCtknXk5pizITm1SK9Ipf4FJd9lvu7hAqAJzk/rT8JX7jEtlnjDfNbghKjaONpu2oVFei9EbfNWlG5qBThNQAAXIoJQNp",
    "m2AneS0lMTGOywDbCMpOcYiBAoADTm+AHT3FtSbkm9tLK+J/j3qXBk+5B/pnr5emZBH+JB6BEORbbMMTHEbxM/y07a5sj5os",
    "UwwzS8zjZZDoLRaC/ccEZ3+/2iW6YPEul2WLnArdXj+SIoV6zBEUIXKzKQwWpfKk4h3mB6k9jmHXJVgMyV/EwAUuWmsiwp7F",
    "4cpGPP7GQtayj5ppLJqJqW2FLL6MGs5r",
);

type Asa = *mut c_void;

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(agente: *const u16, proxy: u32, a: *const u16, b: *const u16, modo: u32) -> Asa;
    fn WinHttpConnect(s: Asa, servidor: *const u16, puerto: u16, r: u32) -> Asa;
    fn WinHttpOpenRequest(c: Asa, verbo: *const u16, ruta: *const u16, version: *const u16, desde: *const u16, tipos: *const c_void, modo: u32) -> Asa;
    fn WinHttpSendRequest(p: Asa, cabeceras: *const u16, n: u32, datos: *const c_void, m: u32, total: u32, dato: usize) -> i32;
    fn WinHttpReceiveResponse(p: Asa, r: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(p: Asa, cual: u32, nombre: *const u16, valor: *mut u32, tam: *mut u32, i: *mut u32) -> i32;
    fn WinHttpReadData(p: Asa, b: *mut u8, n: u32, leidos: *mut u32) -> i32;
    fn WinHttpCloseHandle(h: Asa) -> i32;
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptHash(alg: usize, secreto: *const u8, s: u32, datos: *const u8, n: u32, salida: *mut u8, m: u32) -> i32;
    fn BCryptImportKeyPair(alg: usize, con: *const c_void, tipo: *const u16, clave: *mut Asa, datos: *const u8, n: u32, modo: u32) -> i32;
    fn BCryptVerifySignature(clave: Asa, relleno: *const *const u16, resumen: *const u8, n: u32, firma: *const u8, m: u32, modo: u32) -> i32;
    fn BCryptDestroyKey(clave: Asa) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(nombre: *const u16) -> Asa;
    fn GetProcAddress(m: Asa, nombre: *const u8) -> *const c_void;
}

#[link(name = "user32")]
extern "system" {
    fn SendMessageW(v: Ventana, m: u32, w: usize, l: isize) -> isize;
    fn PostMessageW(v: Ventana, m: u32, w: usize, l: isize) -> i32;
}

// ------------------------------------------------------------ firma y manifiesto

#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    numero: String,
    tamano: usize,
    sha256: [u8; 32],
    novedades: [String; 2],
}

fn sha256(datos: &[u8]) -> Option<[u8; 32]> {
    let mut s = [0; 32];
    // BCRYPT_SHA256_ALG_HANDLE
    (unsafe { BCryptHash(0x41, null(), 0, datos.as_ptr(), u32::try_from(datos.len()).ok()?, s.as_mut_ptr(), 32) } == 0).then_some(s)
}

fn de_base64(t: &str) -> Option<Vec<u8>> {
    let t = t.trim_end_matches('=');
    let (mut b, mut junto, mut bits) = (Vec::with_capacity(t.len() * 3 / 4), 0u32, 0);
    for c in t.bytes() {
        let n = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        junto = junto << 6 | n as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            b.push((junto >> bits) as u8);
        }
    }
    Some(b)
}

/// RSA con PKCS#1 v1.5 y SHA-256.
fn firma_valida(datos: &[u8], firma: &str) -> bool {
    let (Some(firma), Some(modulo), Some(resumen)) = (de_base64(firma), de_base64(CLAVE_PUBLICA), sha256(datos)) else { return false };
    // BCRYPT_RSAPUBLIC_BLOB: la cabecera, el exponente 65537 y el módulo.
    let mut blob: Vec<u8> = [0x3141_5352, modulo.len() as u32 * 8, 3, modulo.len() as u32, 0, 0].iter().flat_map(|x: &u32| x.to_le_bytes()).collect();
    blob.extend([1, 0, 1]);
    blob.extend(&modulo);
    let (tipo, alg, mut clave) = (ancha("RSAPUBLICBLOB"), ancha("SHA256"), null_mut());
    unsafe {
        // BCRYPT_RSA_ALG_HANDLE
        if BCryptImportKeyPair(0xE1, null(), tipo.as_ptr(), &mut clave, blob.as_ptr(), blob.len() as u32, 0) != 0 {
            return false;
        }
        let relleno = alg.as_ptr();
        let bien = BCryptVerifySignature(clave, &relleno, resumen.as_ptr(), 32, firma.as_ptr(), firma.len() as u32, 2) == 0;
        BCryptDestroyKey(clave);
        bien
    }
}

/// «1.3.10» → [1, 3, 10, 0]. Solo cifras y puntos: el número va en una dirección.
fn numeros(v: &str) -> Option<[u32; 4]> {
    let mut n = [0; 4];
    let partes: Vec<&str> = v.split('.').collect();
    if !(2..=4).contains(&partes.len()) {
        return None;
    }
    for (x, p) in n.iter_mut().zip(partes) {
        if p.is_empty() || p.len() > 4 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *x = p.parse().ok()?;
    }
    Some(n)
}

fn leer_manifiesto(datos: &[u8]) -> Option<Version> {
    let fin = datos.iter().position(|&b| b == b'\n')?;
    let firma = std::str::from_utf8(&datos[..fin]).ok()?.strip_prefix("firma=")?;
    let firmado = &datos[fin + 1..];
    if !firma_valida(firmado, firma) {
        return None;
    }
    let texto = std::str::from_utf8(firmado).ok()?;
    let campo = |k: &str| texto.lines().find_map(|l| l.split_once('=').filter(|x| x.0 == k)).map(|x| x.1);
    if campo("programa")? != PROGRAMA {
        return None;
    }
    let (numero, hexa) = (campo("version")?, campo("sha256")?);
    numeros(numero)?;
    if hexa.len() != 64 || !hexa.is_ascii() {
        return None;
    }
    let mut suma = [0; 32];
    for (i, x) in suma.iter_mut().enumerate() {
        *x = u8::from_str_radix(&hexa[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(Version {
        numero: numero.to_string(),
        tamano: campo("tamano")?.parse().ok().filter(|&n| n > 0 && n <= MAXIMO)?,
        sha256: suma,
        novedades: ["es", "en"].map(|k| campo(k).unwrap_or("").to_string()),
    })
}

// --------------------------------------------------------------------------- red

struct Abierta(Asa);
impl Abierta {
    fn nueva(h: Asa) -> Result<Abierta> {
        if h.is_null() { Err(Error::last_os_error()) } else { Ok(Abierta(h)) }
    }
}
impl Drop for Abierta {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Lo que comparten el trabajo de fondo y su ventana de espera.
#[derive(Default)]
struct Avance {
    parte: AtomicU32,
    cancelado: AtomicBool,
}

/// Descarga por HTTPS un fichero de GitHub, de `maximo` octetos como mucho.
fn descargar(direccion: &str, maximo: usize, avance: &Avance) -> Result<Vec<u8>> {
    let bien = |r: i32| if r == 0 { Err(Error::last_os_error()) } else { Ok(()) };
    unsafe {
        // Agente genérico: no dice nada de la persona ni de su equipo. Proxy, el de Windows.
        let sesion = Abierta::nueva(WinHttpOpen(ancha("TTS-updater").as_ptr(), 4, null(), null(), 0))?;
        let conexion = Abierta::nueva(WinHttpConnect(sesion.0, ancha(SERVIDOR).as_ptr(), 443, 0))?;
        // WINHTTP_FLAG_SECURE. Las redirecciones de HTTPS a HTTP no se siguen nunca.
        let p = Abierta::nueva(WinHttpOpenRequest(conexion.0, ancha("GET").as_ptr(), ancha(direccion).as_ptr(), null(), null(), null(), 0x80_0000))?;
        bien(WinHttpSendRequest(p.0, null(), 0, null(), 0, 0, 0))?;
        bien(WinHttpReceiveResponse(p.0, null_mut()))?;
        let (mut codigo, mut tam) = (0u32, 4u32);
        // WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER
        bien(WinHttpQueryHeaders(p.0, 0x2000_0013, null(), &mut codigo, &mut tam, null_mut()))?;
        match codigo {
            200 => {}
            404 => return Err(ErrorKind::NotFound.into()),
            _ => return Err(Error::other(format!("GitHub: {codigo}"))),
        }
        let (mut datos, mut trozo) = (Vec::new(), vec![0u8; 64 << 10]);
        loop {
            let mut n = 0;
            bien(WinHttpReadData(p.0, trozo.as_mut_ptr(), trozo.len() as u32, &mut n))?;
            if n == 0 {
                return Ok(datos);
            }
            datos.extend(&trozo[..n as usize]);
            if avance.cancelado.load(Relaxed) || datos.len() > maximo {
                return Err(ErrorKind::InvalidData.into());
            }
            avance.parte.store((datos.len() as u64 * 100 / maximo as u64) as u32, Relaxed);
        }
    }
}

/// La última versión, si es más nueva que `instalada`.
fn buscar(instalada: &str, avance: &Avance) -> Result<Option<Version>> {
    let datos = match descargar(&format!("{PUBLICADO}/latest/download/{MANIFIESTO}"), 64 << 10, avance) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None), // publicada sin manifiesto
        otro => otro?,
    };
    let v = leer_manifiesto(&datos).ok_or(ErrorKind::InvalidData)?;
    Ok((numeros(&v.numero) > numeros(instalada)).then_some(v))
}

fn bajar_instalador(v: &Version, avance: &Avance) -> Result<Vec<u8>> {
    let datos = descargar(&format!("{PUBLICADO}/download/v{0}/TiresiasTTS-{0}-SAPI5.exe", v.numero), v.tamano, avance)?;
    if es_la_firmada(v, &datos) { Ok(datos) } else { Err(ErrorKind::InvalidData.into()) }
}

fn es_la_firmada(v: &Version, datos: &[u8]) -> bool {
    datos.len() == v.tamano && sha256(datos) == Some(v.sha256)
}

// ------------------------------------------------------------- lo que se recuerda

fn recordado() -> (bool, u64) {
    let t = ruta(FICHERO).and_then(std::fs::read_to_string).unwrap_or_default();
    let ver = |k: &str| parejas(&t).find(|p| p.0 == k).and_then(|p| p.1.parse::<u64>().ok());
    (ver("al_abrir") != Some(0), ver("ultima").unwrap_or(0))
}

fn recordar(al_abrir: bool, ultima: u64) -> Result<()> {
    escribir(FICHERO, &format!("al_abrir={}\nultima={ultima}\n", al_abrir as u8))
}

pub fn al_abrir() -> bool {
    recordado().0
}

pub fn fijar_al_abrir(si: bool) -> Result<()> {
    let (antes, ultima) = recordado();
    if antes == si { Ok(()) } else { recordar(si, ultima) }
}

fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn anotar_busqueda() {
    // Si no se puede guardar, solo se buscará antes de lo debido.
    _ = recordar(al_abrir(), ahora());
}

/// Donde se deja el instalador. Es solo suya y se vacía cada vez.
fn carpeta_de_descarga() -> PathBuf {
    std::env::temp_dir().join("TiresiasTTS-actualizacion")
}

// ----------------------------------------------------------------- lo que se ve

/// Aviso a la página Voces de que la búsqueda del principio ha encontrado algo (WM_APP).
pub const HAY_NUEVA: u32 = 0x8000;
static ENCONTRADA: Mutex<Option<Version>> = Mutex::new(None);

pub fn encontrada() -> Option<Version> {
    ENCONTRADA.lock().ok()?.take()
}

/// Al abrir la ventana: si toca, busca de fondo. Sin conexión no dice nada.
pub fn buscar_sin_molestar(pagina: Ventana) {
    // Lo que quedara de la actualización anterior.
    _ = std::fs::remove_dir_all(carpeta_de_descarga());
    let (si, ultima) = recordado();
    if !si || (ultima..ultima.saturating_add(CADA_S)).contains(&ahora()) {
        return;
    }
    let pagina = pagina as usize;
    std::thread::spawn(move || {
        let Ok(nueva) = buscar(env!("CARGO_PKG_VERSION"), &Avance::default()) else { return };
        anotar_busqueda();
        if nueva.is_some() {
            if let Ok(mut e) = ENCONTRADA.lock() {
                *e = nueva;
            }
            unsafe { PostMessageW(pagina as Ventana, HAY_NUEVA, 0, 0) };
        }
    });
}

/// El botón «Buscar actualizaciones». Devuelve la versión nueva, si la hay.
pub fn buscar_a_mano(padre: Ventana) -> Option<Version> {
    let instalada = env!("CARGO_PKG_VERSION");
    match con_espera(padre, t(["Buscando si hay una versión nueva", "Checking for a new version"]), false, move |a| buscar(instalada, a))? {
        Ok(nueva) => {
            anotar_busqueda();
            if nueva.is_none() {
                mensaje(padre, &format!("{} {instalada}.", t(["Tiene la última versión, la", "You have the latest version,"])), 0x40);
            }
            nueva
        }
        Err(e) => {
            mensaje(padre, &format!("{}\n{}", t(["No se pudo buscar si hay una versión nueva.", "Could not check for a new version."]), motivo(&e)), 0x30);
            None
        }
    }
}

/// Por qué ha fallado, en lenguaje claro. Los errores de WinHTTP van del 12000 al 12199.
fn motivo(e: &Error) -> String {
    match (e.kind(), e.raw_os_error()) {
        (_, Some(12000..=12199)) => t(["No hay conexión con GitHub.", "There is no connection to GitHub."]).to_string(),
        (ErrorKind::InvalidData, _) => t([
            "Lo descargado no lleva la firma del autor o ha llegado incompleto, y no se instalará.",
            "The download does not have the author's signature or arrived incomplete, and will not be installed.",
        ])
        .to_string(),
        _ => e.to_string(),
    }
}

/// Pregunta, descarga, comprueba y abre el instalador. `antes` guarda lo que
/// haya cambiado en la ventana. Devuelve si el instalador está en marcha.
pub fn instalar(padre: Ventana, v: &Version, antes: impl FnOnce() -> bool) -> bool {
    let l = (t(["es", "en"]) == "en") as usize;
    let mb = v.tamano.div_ceil(1 << 20);
    let instalada = env!("CARGO_PKG_VERSION");
    let mut texto = if l == 0 {
        format!("Hay una versión nueva, la {}. Tiene la {instalada}.\n\n{}\n\nLa descarga ocupa {mb} MB. Después se guardarán los cambios de esta ventana, se cerrará y se abrirá el instalador.\n\n¿Quiere actualizar ahora?", v.numero, v.novedades[l])
    } else {
        format!("There is a new version, {}. You have {instalada}.\n\n{}\n\nThe download takes {mb} MB. Then the changes in this window will be saved, it will close and the installer will open.\n\nDo you want to update now?", v.numero, v.novedades[l])
    };
    if v.novedades[l].is_empty() {
        texto = texto.replacen("\n\n\n\n", "\n\n", 1);
    }
    if mensaje(padre, &texto, 0x24) != 6 {
        return false;
    }
    let esta = v.clone();
    let titulo = format!("{} {}", t(["Descargando la versión", "Downloading version"]), v.numero);
    let Some(bajado) = con_espera(padre, &titulo, true, move |a| bajar_instalador(&esta, a)) else { return false };
    let abierto = bajado.and_then(|datos| {
        let c = carpeta_de_descarga();
        _ = std::fs::remove_dir_all(&c);
        std::fs::create_dir(&c)?;
        let f = c.join(format!("TiresiasTTS-{}-SAPI5.exe", v.numero));
        std::fs::write(&f, datos)?;
        // Abierto así nadie lo puede cambiar entre la comprobación y el arranque (FILE_SHARE_READ).
        let mut abierto = std::fs::OpenOptions::new().read(true).share_mode(1).open(&f)?;
        let mut leido = Vec::with_capacity(v.tamano);
        abierto.read_to_end(&mut leido)?;
        if !es_la_firmada(v, &leido) {
            return Err(ErrorKind::InvalidData.into());
        }
        if !antes() {
            return Ok(false);
        }
        ejecutar(padre, "open", &f.to_string_lossy(), &format!("/LANG={}", t(["es", "en"])), false).map(|_| true)
    });
    match abierto {
        Ok(si) => si,
        // 1223: la persona no ha dado el permiso de administrador.
        Err(e) if e.raw_os_error() == Some(1223) => false,
        Err(e) => {
            mensaje(padre, &format!("{}\n{}", t(["No se pudo actualizar.", "Could not update."]), motivo(&e)), 0x30);
            false
        }
    }
}

/// `TASKDIALOGCONFIG`, que Windows declara sin huecos.
#[repr(C, packed)]
struct Cuadro {
    tam: u32,
    padre: Ventana,
    modulo: Asa,
    modo: u32,
    botones: u32,
    titulo: *const u16,
    icono: *const c_void,
    principal: *const u16,
    contenido: *const u16,
    n_botones: u32,
    mas_botones: *const c_void,
    defecto: i32,
    n_radios: u32,
    radios: *const c_void,
    radio: i32,
    textos: [*const u16; 4],
    icono_pie: *const c_void,
    pie: *const u16,
    atiende: unsafe extern "system" fn(Ventana, u32, usize, isize, isize) -> i32,
    dato: isize,
    ancho: u32,
}

struct Espera {
    avance: Arc<Avance>,
    acabado: Arc<AtomicBool>,
}

unsafe extern "system" fn latido(v: Ventana, aviso: u32, _w: usize, _l: isize, dato: isize) -> i32 {
    let e = &*(dato as *const Espera);
    match aviso {
        0 => _ = SendMessageW(v, 0x46B, 1, 0), // al crearse: que la barra sin fin se mueva
        4 => {
            // Cada 200 ms: el progreso, y se cierra solo al acabar.
            SendMessageW(v, 0x46A, e.avance.parte.load(Relaxed) as usize, 0);
            if e.acabado.load(Relaxed) {
                SendMessageW(v, 0x466, 2, 0);
            }
        }
        _ => {}
    }
    0
}

/// Hace un trabajo de fondo con el cuadro de espera de Windows, que tiene barra de
/// progreso y Cancelar. Devuelve `None` si se cancela.
fn con_espera<T: Send + 'static>(padre: Ventana, que: &str, con_parte: bool, f: impl FnOnce(&Avance) -> Result<T> + Send + 'static) -> Option<Result<T>> {
    let e = Espera { avance: Arc::default(), acabado: Arc::default() };
    let (avance, acabado) = (e.avance.clone(), e.acabado.clone());
    let (manda, recibe) = mpsc::channel();
    std::thread::spawn(move || {
        let r = f(&avance);
        _ = manda.send(r);
        acabado.store(true, Relaxed);
    });
    // Lo que acaba enseguida no enseña ningún cuadro.
    if let Ok(r) = recibe.recv_timeout(Duration::from_millis(400)) {
        return Some(r);
    }
    let (titulo, principal) = (ancha(t(TITULO)), ancha(que));
    unsafe {
        // Solo está en los controles modernos, que pide el manifiesto del programa.
        let funcion = GetProcAddress(GetModuleHandleW(ancha("comctl32").as_ptr()), c"TaskDialogIndirect".as_ptr().cast());
        if funcion.is_null() {
            return recibe.recv().ok();
        }
        let mostrar: unsafe extern "system" fn(*const Cuadro, *mut i32, *mut i32, *mut i32) -> i32 = std::mem::transmute(funcion);
        let c = Cuadro {
            tam: size_of::<Cuadro>() as u32,
            padre,
            modulo: null_mut(),
            // TDF_CALLBACK_TIMER, TDF_ALLOW_DIALOG_CANCELLATION y barra con progreso o sin fin
            modo: 0x800 | 0x8 | if con_parte { 0x200 } else { 0x400 },
            botones: 8, // Cancelar
            titulo: titulo.as_ptr(),
            icono: null(),
            principal: principal.as_ptr(),
            contenido: null(),
            n_botones: 0,
            mas_botones: null(),
            defecto: 0,
            n_radios: 0,
            radios: null(),
            radio: 0,
            textos: [null(); 4],
            icono_pie: null(),
            pie: null(),
            atiende: latido,
            dato: &raw const e as isize,
            ancho: 0,
        };
        if mostrar(&c, null_mut(), null_mut(), null_mut()) < 0 {
            return recibe.recv().ok();
        }
    }
    let r = recibe.try_recv().ok();
    e.avance.cancelado.store(true, Relaxed);
    r
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Firmado con la clave del autor (`nvda/firmar.py sapi`) para la versión 0.0.1.
    const MUESTRA: &str = include_str!("../pruebas/manifiesto_firmado.txt");

    #[test]
    fn solo_vale_lo_firmado_por_el_autor() {
        let v = leer_manifiesto(MUESTRA.as_bytes()).expect("la muestra es válida");
        assert_eq!((v.numero.as_str(), v.novedades[0].as_str(), v.novedades[1].as_str()), ("0.0.1", "Prueba: «Ángel» = bien.", "Test."));
        assert_eq!(size_of::<Cuadro>(), if cfg!(target_pointer_width = "64") { 160 } else { 96 });
        for (a, b) in [("version=0.0.1", "version=9.0.1"), ("sha256=", "sha256=0"), ("firma=", "firma=A"), ("firma=", "")] {
            assert_eq!(leer_manifiesto(MUESTRA.replacen(a, b, 1).as_bytes()), None, "{a}");
        }
        assert_eq!(leer_manifiesto(format!("{MUESTRA}es=otra\n").as_bytes()), None);
        assert_eq!(leer_manifiesto(b""), None);
    }

    #[test]
    fn la_clave_es_la_del_complemento_de_nvda() {
        let firma = include_str!("../../nvda/addon/globalPlugins/tiresias/firma.py");
        let suya: String = firma.split("CLAVE_PUBLICA = (").nth(1).and_then(|x| x.split(')').next()).into_iter().flat_map(str::chars).filter(|c| !c.is_whitespace() && *c != '"').collect();
        assert_eq!(suya, CLAVE_PUBLICA);
    }

    #[test]
    fn las_versiones_se_comparan_por_numeros() {
        assert!(numeros("1.3.10") > numeros("1.3.9") && numeros("1.4") > numeros("1.3.9") && numeros("1.3") == numeros("1.3.0"));
        for mala in ["", "1", "1.", "1.3/..", "1.3.3.3.3", "1.-3", "99999.1"] {
            assert_eq!(numeros(mala), None, "{mala}");
        }
    }

    /// Usa la red: `cargo test -p tiresias-sapi -- --ignored`.
    #[test]
    #[ignore]
    fn descarga_de_github() {
        let (a, que) = (Avance::default(), format!("{PUBLICADO}/download/v1.3.1/TiresiasTTS-1.3.1-SAPI5.exe"));
        let datos = descargar(&que, 23_439_904, &a).unwrap();
        assert_eq!((datos.len(), a.parte.load(Relaxed)), (23_439_904, 100));
        assert_eq!(&datos[..2], b"MZ");
        assert!(descargar(&que, 1000, &a).is_err());
        assert_eq!(descargar(&format!("{PUBLICADO}/download/v1.3.1/nada"), 1000, &a).unwrap_err().kind(), ErrorKind::NotFound);
        // Si la última versión trae manifiesto, su instalador es el firmado.
        if let Some(v) = buscar("0.0.1", &a).unwrap() {
            assert_eq!(bajar_instalador(&v, &a).unwrap().len(), v.tamano);
        }
    }
}
