//! La ventana de ajustes: una hoja de propiedades de Windows, con sus pestañas y
//! sus botones Aceptar, Cancelar y Aplicar. Todos los controles son los normales
//! de Windows, cada uno con su etiqueta delante, para que cualquier lector de
//! pantalla los lea sin ayuda.

use crate::actualizador;
use std::cell::RefCell;
use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use tiresias::idiomas;
use tiresias::motor::Motor;
use tiresias::voces::VOCES;
use tiresias_comun::preferencias::{carpeta, Preferencias, AJUSTES, DICCIONARIO};
use tiresias_sapi::com::ancha;
use tiresias_comun::opciones::{self, Que, Textos, Valores, PESTANAS};
use tiresias_sapi::registro::{en_espanol, Seleccion, SISTEMA};

pub type Ventana = *mut c_void;

#[link(name = "user32")]
extern "system" {
    fn SendDlgItemMessageW(v: Ventana, id: i32, m: u32, w: usize, l: isize) -> isize;
    fn GetDlgItemInt(v: Ventana, id: i32, bien: *mut i32, signo: i32) -> u32;
    fn SetDlgItemInt(v: Ventana, id: i32, n: u32, signo: i32) -> i32;
    fn GetDlgCtrlID(v: Ventana) -> i32;
    fn GetParent(v: Ventana) -> Ventana;
    fn GetFocus() -> Ventana;
    fn GetKeyState(tecla: i32) -> i16;
    fn SendMessageW(v: Ventana, m: u32, w: usize, l: isize) -> isize;
    fn MessageBoxW(v: Ventana, texto: *const u16, titulo: *const u16, tipo: u32) -> i32;
    fn SetWindowLongPtrW(v: Ventana, i: i32, valor: isize) -> isize;
    fn GetMessageW(m: *mut Mensaje, v: Ventana, a: u32, b: u32) -> i32;
    fn TranslateMessage(m: *const Mensaje) -> i32;
    fn DispatchMessageW(m: *const Mensaje) -> isize;
    fn DestroyWindow(v: Ventana) -> i32;
    fn IsWindowEnabled(v: Ventana) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    fn PropertySheetW(c: *const Hoja) -> isize;
    fn InitCommonControlsEx(x: *const [u32; 2]) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteExW(x: *mut Ejecutar) -> i32;
}

#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(datos: *const u8, m: *mut c_void, como: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
    fn GetExitCodeProcess(h: *mut c_void, codigo: *mut u32) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
}

#[repr(C)]
struct Mensaje {
    ventana: Ventana,
    clase: u32,
    w: usize,
    l: isize,
    hora: u32,
    punto: [i32; 2],
}

/// `PROPSHEETPAGEW`, con la plantilla de la página en memoria.
#[repr(C)]
struct Pagina {
    tam: u32,
    modo: u32,
    modulo: *mut c_void,
    plantilla: *const u32,
    icono: *const c_void,
    titulo: *const u16,
    atiende: unsafe extern "system" fn(Ventana, u32, usize, isize) -> isize,
    dato: isize,
    aviso: *const c_void,
    cuenta: *const u32,
}

/// `PROPSHEETHEADERW`.
#[repr(C)]
struct Hoja {
    tam: u32,
    modo: u32,
    padre: Ventana,
    modulo: *mut c_void,
    icono: *const c_void,
    titulo: *const u16,
    n: u32,
    primera: usize,
    paginas: *const Pagina,
    aviso: *const c_void,
}

/// `SHELLEXECUTEINFOW`.
#[repr(C)]
struct Ejecutar {
    tam: u32,
    modo: u32,
    ventana: Ventana,
    verbo: *const u16,
    fichero: *const u16,
    argumentos: *const u16,
    carpeta: *const u16,
    mostrar: i32,
    modulo: *mut c_void,
    lista: *const c_void,
    clase: *const u16,
    clave: *const c_void,
    tecla: u32,
    monitor: *const c_void,
    proceso: *mut c_void,
}

/// `LVITEMW` y `LVCOLUMNW`.
#[repr(C)]
struct Elemento {
    mascara: u32,
    i: i32,
    sub: i32,
    estado: u32,
    cuales: u32,
    texto: *const u16,
    resto: [usize; 8],
}
#[repr(C)]
struct Columna {
    mascara: u32,
    formato: i32,
    ancho: i32,
    texto: *const u16,
    resto: [usize; 4],
}

/// `NMHDR` seguido de lo que interesa de `NMLISTVIEW`.
#[repr(C)]
struct Aviso {
    quien: Ventana,
    id: usize,
    codigo: u32,
    i: i32,
    sub: i32,
    nuevo: u32,
    viejo: u32,
}

const INICIAR: u32 = 0x110;
const ORDEN: u32 = 0x111;
const DESLIZA: u32 = 0x114;
const NOTIFICA: u32 = 0x4E;
const AYUDA: u32 = 0x53;

const IDIOMAS: i32 = 101;
const VOCES_ID: i32 = 102;
const PROBAR: i32 = 201;
const DICCIO: i32 = 202;
const FABRICA: i32 = 203;
const ACTUALIZAR: i32 = 204;
const AL_ABRIR: i32 = 205;
/// Los controles de las opciones van desde aquí, por orden.
const OPCION: i32 = 1000;
/// Las flechas de los números, a esta distancia de su cuadro.
const FLECHAS: i32 = 500;

/// Lo que comparten las páginas. Las listas se guardan aquí al salir de cada una.
struct Estado {
    preferencias: Preferencias,
    seleccion: Seleccion,
    registrada: Seleccion,
    /// Ventana de cada página ya creada, y si se están rellenando sus controles.
    paginas: [Ventana; 4],
    rellenando: bool,
    /// Elemento con el foco en la lista de idiomas y en la de voces.
    foco: [usize; 2],
    sonido: Vec<u8>,
    /// Si se buscan versiones nuevas al abrir esta ventana.
    al_abrir: bool,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

/// Usa el estado un momento. Nunca se manda un mensaje a un control desde dentro:
/// Windows responde llamando otra vez a esta ventana.
fn con<T>(f: impl FnOnce(&mut Estado) -> T) -> Option<T> {
    ESTADO.with(|e| e.try_borrow_mut().ok()?.as_mut().map(f))
}

pub fn t(x: Textos) -> &'static str {
    x[!en_espanol() as usize]
}

pub const TITULO: Textos = ["Voces de Tiresias TTS para Windows", "Tiresias TTS voices for Windows"];

pub fn mensaje(padre: Ventana, texto: &str, icono: u32) -> i32 {
    unsafe { MessageBoxW(padre, ancha(texto).as_ptr(), ancha(t(TITULO)).as_ptr(), icono) }
}

// ---------------------------------------------------------------- plantillas

/// Una plantilla de diálogo en memoria, como la escribiría el compilador de recursos.
struct Plantilla(Vec<u16>, u16);

impl Plantilla {
    const ANCHO: i16 = 270;
    const ALTO: i16 = 232;

    fn nueva() -> Plantilla {
        let mut p = Plantilla(Vec::new(), 0);
        // DS_SETFONT | DS_3DLOOK | WS_CHILD | WS_CAPTION | WS_DISABLED, y WS_EX_CONTROLPARENT.
        p.largo(0x48C0_0044);
        p.largo(0x0001_0000);
        p.0.extend([0, 0, 0, Self::ANCHO as u16, Self::ALTO as u16, 0, 0, 0, 8]);
        p.0.extend(ancha("MS Shell Dlg"));
        p
    }
    fn largo(&mut self, x: u32) {
        self.0.extend([x as u16, (x >> 16) as u16]);
    }
    /// Añade un control, visible siempre. `estilo` no lleva ni WS_CHILD ni WS_VISIBLE.
    fn control(&mut self, clase: &str, texto: &str, id: i32, estilo: u32, [x, y, an, al]: [i16; 4]) {
        if self.0.len() % 2 == 1 {
            self.0.push(0);
        }
        self.largo(0x5000_0000 | estilo);
        self.largo(0);
        self.0.extend([x as u16, y as u16, an as u16, al as u16, id as u16]);
        self.0.extend(ancha(clase));
        self.0.extend(ancha(texto));
        self.0.push(0);
        self.1 += 1;
    }
    fn botones(&mut self) {
        let textos: [(Textos, i32); 3] =
            [(["Pro&bar la voz", "Tr&y the voice"], PROBAR), (["&Abrir el diccionario", "Open t&he dictionary"], DICCIO), (["Valores de fábr&ica", "&Factory values"], FABRICA)];
        for (i, (texto, id)) in textos.into_iter().enumerate() {
            self.control("Button", t(texto), id, PARADA, [7 + 87 * i as i16, Self::ALTO - 21, 82, 14]);
        }
    }
    /// Alineada a cuatro bytes, como la quiere Windows.
    fn lista(mut self) -> Vec<u32> {
        self.0[4] = self.1;
        self.0.push(0);
        self.0.chunks_exact(2).map(|c| c[0] as u32 | (c[1] as u32) << 16).collect()
    }
}

/// WS_TABSTOP y WS_BORDER.
const PARADA: u32 = 0x1_0000;
const BORDE: u32 = 0x80_0000;

fn plantilla_de_voces() -> Vec<u32> {
    let mut p = Plantilla::nueva();
    let textos: [(Textos, i32); 2] = [(["I&diomas de las voces", "&Languages of the voices"], IDIOMAS), (["&Voces", "&Voices"], VOCES_ID)];
    for (i, (texto, id)) in textos.into_iter().enumerate() {
        let y = 5 + 91 * i as i16;
        p.control("Static", t(texto), -1, 0, [7, y, 256, 9]);
        // LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOCOLUMNHEADER
        p.control("SysListView32", t(texto).replace('&', "").as_str(), id, PARADA | BORDE | 0x400D, [7, y + 10, 256, 76]);
    }
    p.control("Button", t(["Buscar act&ualizaciones", "Check for &updates"]), ACTUALIZAR, PARADA, [7, 190, 100, 14]);
    p.control("Button", t(["Bu&scar al abrir esta ventana", "Che&ck when this window opens"]), AL_ABRIR, PARADA | 3, [115, 191, 148, 12]);
    p.botones();
    p.lista()
}

fn plantilla_de(opciones: &[tiresias_comun::opciones::Opcion]) -> Vec<u32> {
    let mut p = Plantilla::nueva();
    for (i, op) in opciones.iter().enumerate() {
        let (id, y) = (OPCION + i as i32, 5 + 20 * i as i16);
        if let Que::Casilla(_) = op.que {
            p.control("Button", t(op.nombre), id, PARADA | 3, [7, y, 256, 12]);
            continue;
        }
        p.control("Static", t(op.nombre), -1, 0, [7, y + 2, 142, 17]);
        match op.que {
            // TBS_AUTOTICKS | TBS_TOOLTIPS
            Que::Barra(_) => p.control("msctls_trackbar32", "", id, PARADA | 0x101, [150, y, 113, 16]),
            // CBS_DROPDOWNLIST con barra de desplazamiento
            Que::Lista(_) => p.control("ComboBox", "", id, PARADA | 0x20_0003, [150, y, 113, 120]),
            _ => {
                p.control("Edit", "", id, PARADA | BORDE | 0x2000, [150, y, 50, 13]);
                // UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_AUTOBUDDY | UDS_ARROWKEYS | UDS_NOTHOUSANDS
                p.control("msctls_updown32", "", id + FLECHAS, 0xB6, [0, 0, 0, 0]);
            }
        }
    }
    p.botones();
    p.lista()
}

// ------------------------------------------------------------------ controles

unsafe fn llenar_lista(v: Ventana, id: i32, filas: &[(String, bool)], foco: usize) {
    // Casillas y fila entera: LVM_SETEXTENDEDLISTVIEWSTYLE.
    SendDlgItemMessageW(v, id, 0x1036, 0x24, 0x24);
    let columna = Columna { mascara: 2, formato: 0, ancho: 360, texto: null(), resto: [0; 4] };
    SendDlgItemMessageW(v, id, 0x1061, 0, &raw const columna as isize);
    for (i, (texto, si)) in filas.iter().enumerate() {
        let texto = ancha(texto);
        let e = Elemento { mascara: 1, i: i as i32, sub: 0, estado: 0, cuales: 0, texto: texto.as_ptr(), resto: [0; 8] };
        SendDlgItemMessageW(v, id, 0x104D, 0, &raw const e as isize);
        marcar(v, id, i, if *si { 0x2000 } else { 0x1000 }, 0xF000);
    }
    marcar(v, id, foco, 3, 3);
}

/// LVM_SETITEMSTATE: la casilla (0xF000) o la selección y el foco (3).
unsafe fn marcar(v: Ventana, id: i32, i: usize, estado: u32, cuales: u32) {
    let e = Elemento { mascara: 8, i: i as i32, sub: 0, estado, cuales, texto: null(), resto: [0; 8] };
    SendDlgItemMessageW(v, id, 0x102B, i, &raw const e as isize);
}

/// Pone en los controles de una página lo que hay en el estado.
unsafe fn rellenar(v: Ventana, pagina: usize) {
    let Some((valores, sel, foco, al_abrir)) = con(|e| {
        e.rellenando = true;
        (Valores::de(&e.preferencias), e.seleccion.clone(), e.foco, e.al_abrir)
    }) else {
        return;
    };
    if pagina == 0 {
        for (i, x) in idiomas::lista().iter().enumerate() {
            marcar(v, IDIOMAS, i, if sel.idiomas.iter().any(|s| s == x.codigo()) { 0x2000 } else { 0x1000 }, 0xF000);
        }
        for (i, x) in VOCES.iter().enumerate() {
            marcar(v, VOCES_ID, i, if sel.voces.iter().any(|s| s == x.id) { 0x2000 } else { 0x1000 }, 0xF000);
        }
        SendDlgItemMessageW(v, AL_ABRIR, 0xF1, al_abrir as usize, 0);
        marcar(v, IDIOMAS, foco[0], 3, 3);
        marcar(v, VOCES_ID, foco[1], 3, 3);
    } else {
        for (i, op) in PESTANAS[pagina - 1].opciones.iter().enumerate() {
            let (id, n) = (OPCION + i as i32, valores.ver(&op.que));
            match op.que {
                Que::Barra(_) => _ = SendDlgItemMessageW(v, id, 0x405, 1, n.min(100) as isize),
                Que::Lista(_) => _ = SendDlgItemMessageW(v, id, 0x14E, n as usize, 0),
                Que::Casilla(_) => _ = SendDlgItemMessageW(v, id, 0xF1, (n != 0) as usize, 0),
                Que::Numero { .. } => _ = SetDlgItemInt(v, id, n as u32, 0),
            }
        }
    }
    con(|e| e.rellenando = false);
}

unsafe fn preparar(v: Ventana, pagina: usize) {
    con(|e| {
        e.paginas[pagina] = v;
        e.rellenando = true;
    });
    if pagina == 0 {
        let l = !en_espanol() as usize;
        let filas: Vec<_> = idiomas::lista().iter().map(|i| (i.nombre()[l].to_string(), false)).collect();
        llenar_lista(v, IDIOMAS, &filas, 0);
        let filas: Vec<_> = VOCES.iter().map(|x| (format!("{}: {}", x.nombre, x.descripcion[l]), false)).collect();
        llenar_lista(v, VOCES_ID, &filas, 0);
    } else {
        for (i, op) in PESTANAS[pagina - 1].opciones.iter().enumerate() {
            let id = OPCION + i as i32;
            match &op.que {
                Que::Barra(_) => {
                    SendDlgItemMessageW(v, id, 0x406, 0, 100 << 16); // de 0 a 100
                    SendDlgItemMessageW(v, id, 0x414, 10, 0); // una marca cada diez
                    SendDlgItemMessageW(v, id, 0x415, 0, 10); // avance de página
                }
                Que::Numero { min, max, .. } => _ = SendDlgItemMessageW(v, id + FLECHAS, 0x46F, *min as usize, *max as isize),
                Que::Lista(l) => l.iter().for_each(|x| _ = SendDlgItemMessageW(v, id, 0x143, 0, ancha(t(x.0)).as_ptr() as isize)),
                Que::Casilla(_) => {}
            }
        }
    }
    rellenar(v, pagina);
}

/// Pasa al estado lo que hay en los controles de las páginas ya abiertas.
unsafe fn recoger() {
    let Some(paginas) = con(|e| e.paginas) else { return };
    for (k, &v) in paginas.iter().enumerate().filter(|p| !p.1.is_null()) {
        if k == 0 {
            // LVM_GETITEMSTATE, solo la casilla.
            let si = |id, i: usize| SendDlgItemMessageW(v, id, 0x102C, i, 0xF000) == 0x2000;
            let foco = |id| SendDlgItemMessageW(v, id, 0x100C, usize::MAX, 1).max(0) as usize;
            let s = Seleccion {
                idiomas: idiomas::lista().iter().enumerate().filter(|x| si(IDIOMAS, x.0)).map(|x| x.1.codigo().to_string()).collect(),
                voces: VOCES.iter().enumerate().filter(|x| si(VOCES_ID, x.0)).map(|x| x.1.id.to_string()).collect(),
            };
            let f = [foco(IDIOMAS), foco(VOCES_ID)];
            let al_abrir = SendDlgItemMessageW(v, AL_ABRIR, 0xF0, 0, 0) == 1;
            con(|e| (e.seleccion, e.foco, e.al_abrir) = (s, f, al_abrir));
        } else {
            for (i, op) in PESTANAS[k - 1].opciones.iter().enumerate() {
                let id = OPCION + i as i32;
                let n = match op.que {
                    Que::Barra(_) => SendDlgItemMessageW(v, id, 0x400, 0, 0) as i32,
                    Que::Lista(_) => SendDlgItemMessageW(v, id, 0x147, 0, 0) as i32,
                    Que::Casilla(_) => SendDlgItemMessageW(v, id, 0xF0, 0, 0) as i32,
                    Que::Numero { .. } => {
                        let mut bien = 0;
                        let n = GetDlgItemInt(v, id, &mut bien, 0);
                        if bien == 0 {
                            continue; // vacío: se queda lo que había
                        }
                        n.min(100_000) as i32
                    }
                };
                con(|e| {
                    let mut x = Valores::de(&e.preferencias);
                    // Un valor mayor que el del deslizador, puesto a mano, se respeta.
                    if x.ver(&op.que).min(if matches!(op.que, Que::Barra(_)) { 100 } else { i32::MAX }) != n {
                        x.poner(&op.que, n);
                        x.a(&mut e.preferencias);
                    }
                });
            }
        }
    }
}

// ------------------------------------------------------------------- acciones

unsafe fn probar() {
    recoger();
    // Se para lo que suene antes de cambiar el sonido, que Windows lee de aquí.
    PlaySoundW(null(), null_mut(), 0);
    con(|e| {
        let mut m = Motor::nuevo();
        m.config = e.preferencias.config.clone();
        let (idioma, voz) = (idiomas::lista()[e.foco[0].min(idiomas::lista().len() - 1)], VOCES[e.foco[1].min(VOCES.len() - 1)]);
        m.config.fijar_idioma(idioma.codigo());
        m.config.fijar_voz(voz.id);
        let texto = opciones::frase_de_prueba(idioma.codigo());
        let muestras = m.a_muestras(texto);
        e.sonido = onda(&muestras, m.frecuencia());
        // SND_ASYNC | SND_NODEFAULT | SND_MEMORY
        PlaySoundW(e.sonido.as_ptr(), null_mut(), 7);
    });
}

fn onda(m: &[i16], hz: u32) -> Vec<u8> {
    let n = (m.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + m.len() * 2);
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    b.extend(hz.to_le_bytes());
    b.extend((hz * 2).to_le_bytes());
    b.extend(b"\x02\0\x10\0data");
    b.extend(n.to_le_bytes());
    b.extend(m.iter().flat_map(|x| x.to_le_bytes()));
    b
}

pub fn ruta(nombre: &str) -> std::io::Result<PathBuf> {
    let c = carpeta().ok_or_else(|| std::io::Error::from_raw_os_error(3))?;
    std::fs::create_dir_all(&c)?;
    Ok(c.join(nombre))
}

/// Escribe el fichero de una vez: o queda el nuevo entero o sigue el de antes.
pub fn escribir(nombre: &str, texto: &str) -> std::io::Result<()> {
    let r = ruta(nombre)?;
    let nuevo = r.with_extension("nuevo");
    std::fs::write(&nuevo, texto)?;
    std::fs::rename(nuevo, r)
}

/// Abre un fichero o un programa. Con `espera`, espera a que termine y devuelve su código.
pub fn ejecutar(padre: Ventana, verbo: &str, fichero: &str, argumentos: &str, espera: bool) -> std::io::Result<u32> {
    let (verbo, fichero, argumentos) = (ancha(verbo), ancha(fichero), ancha(argumentos));
    let mut x = Ejecutar {
        tam: size_of::<Ejecutar>() as u32,
        modo: if espera { 0x40 } else { 0 },
        ventana: padre,
        verbo: verbo.as_ptr(),
        fichero: fichero.as_ptr(),
        argumentos: argumentos.as_ptr(),
        carpeta: null(),
        mostrar: 1,
        modulo: null_mut(),
        lista: null(),
        clase: null(),
        clave: null(),
        tecla: 0,
        monitor: null(),
        proceso: null_mut(),
    };
    unsafe {
        if ShellExecuteExW(&mut x) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut codigo = 0;
        if espera && !x.proceso.is_null() {
            WaitForSingleObject(x.proceso, u32::MAX);
            GetExitCodeProcess(x.proceso, &mut codigo);
            CloseHandle(x.proceso);
        }
        Ok(codigo)
    }
}

fn abrir_diccionario(padre: Ventana) {
    let hecho = (|| {
        let r = ruta(DICCIONARIO)?;
        if !r.exists() {
            let ayuda = t([
                "# Diccionario de las voces de Tiresias TTS para Windows.\r\n# Una palabra por línea, un igual y cómo quiere que suene. Por ejemplo:\r\n# nvda=ene uve de a\r\n# Las líneas que empiezan por almohadilla no cuentan. Guarde el fichero al terminar.\r\n",
                "# Dictionary of the Tiresias TTS voices for Windows.\r\n# One word per line, an equals sign and how you want it to sound. For example:\r\n# nvda=en vee dee ay\r\n# Lines that start with a number sign do not count. Save the file when you finish.\r\n",
            ]);
            // La marca del principio hace que cualquier editor sepa que es UTF-8.
            std::fs::write(&r, format!("\u{feff}{ayuda}"))?;
        }
        ejecutar(padre, "open", &r.to_string_lossy(), "", false)
    })();
    if let Err(e) = hecho {
        mensaje(padre, &format!("{} {e}", t(["No se pudo abrir el diccionario.", "The dictionary could not be opened."])), 0x10);
    }
}

/// Guarda todo. Devuelve si se ha podido.
unsafe fn guardar(padre: Ventana) -> bool {
    recoger();
    let Some((texto, nueva, registrada)) = con(|e| (e.preferencias.a_texto(), e.seleccion.clone(), e.registrada.clone())) else { return true };
    if nueva.idiomas.is_empty() || nueva.voces.is_empty() {
        mensaje(padre, t(["Marque al menos un idioma y una voz en la pestaña Voces.", "Check at least one language and one voice in the Voices tab."]), 0x30);
        return false;
    }
    if let Err(e) = escribir(AJUSTES, &texto).and_then(|_| actualizador::fijar_al_abrir(con(|e| e.al_abrir) != Some(false))) {
        mensaje(padre, &format!("{} {e}", t(["No se pudieron guardar los ajustes.", "The settings could not be saved."])), 0x10);
        return false;
    }
    if nueva == registrada {
        return true;
    }
    let yo = std::env::current_exe().unwrap_or_default();
    let args = format!("/registrar {} {}", nueva.idiomas.join(","), nueva.voces.join(","));
    let fallo = match ejecutar(padre, "runas", &yo.to_string_lossy(), &args, true) {
        Ok(0) => {
            con(|e| e.registrada = nueva);
            return true;
        }
        Ok(n) => std::io::Error::from_raw_os_error(n as i32),
        Err(e) => e,
    };
    let aviso = t([
        "Los ajustes se han guardado, pero la lista de voces no ha cambiado: hace falta el permiso de administrador.",
        "The settings were saved, but the list of voices has not changed: administrator permission is needed.",
    ]);
    // 1223: la persona ha dicho que no.
    mensaje(padre, &if fallo.raw_os_error() == Some(1223) { aviso.to_string() } else { format!("{aviso}\n{fallo}") }, 0x30);
    false
}

/// Propone la versión nueva. Si se empieza a instalar, este programa termina,
/// porque el instalador tiene que sustituirlo.
unsafe fn proponer(padre: Ventana, nueva: &actualizador::Version) {
    if actualizador::instalar(padre, nueva, || guardar(padre)) {
        std::process::exit(0);
    }
}

unsafe fn de_fabrica(v: Ventana) {
    let pregunta = t([
        "Todos los ajustes de las pestañas Voz, Sonido y Lectura volverán a sus valores de fábrica. Los idiomas, las voces y el diccionario no cambiarán. ¿Quiere continuar?",
        "All the settings of the Voice, Sound and Reading tabs will return to their factory values. The languages, the voices and the dictionary will not change. Do you want to continue?",
    ]);
    if MessageBoxW(v, ancha(pregunta).as_ptr(), ancha(t(TITULO)).as_ptr(), 0x24) != 6 {
        return;
    }
    recoger();
    let Some(paginas) = con(|e| {
        Valores::de(&Preferencias::default()).a(&mut e.preferencias);
        e.paginas
    }) else {
        return;
    };
    for (k, &p) in paginas.iter().enumerate().skip(1).filter(|p| !p.1.is_null()) {
        rellenar(p, k);
    }
    cambiado(v);
}

/// Activa el botón Aplicar: PSM_CHANGED.
unsafe fn cambiado(v: Ventana) {
    if con(|e| e.rellenando) == Some(false) {
        SendMessageW(GetParent(v), 0x468, v as usize, 0);
    }
}

/// Explica el control que tiene el foco.
unsafe fn ayuda(padre: Ventana) {
    let foco = GetFocus();
    // El foco puede estar en una parte del control, como el cuadro de una lista.
    let (mut v, mut texto) = (foco, None);
    for _ in 0..3 {
        if v.is_null() {
            break;
        }
        let id = GetDlgCtrlID(v);
        texto = ayuda_de(GetParent(v), id);
        if texto.is_some() {
            break;
        }
        v = GetParent(v);
    }
    mensaje(padre, texto.unwrap_or(t(["Este control no tiene ayuda.", "There is no help for this control."])), 0x40);
}

fn ayuda_de(pagina: Ventana, id: i32) -> Option<&'static str> {
    let k = con(|e| e.paginas.iter().position(|&p| p == pagina))??;
    Some(t(match id {
        IDIOMAS => ["Los idiomas en los que los programas verán voces de Tiresias. Marque y desmarque con la barra espaciadora. Al aceptar, Windows pide permiso de administrador si ha cambiado la lista.",
            "The languages in which programs will find Tiresias voices. Check and uncheck with the space bar. When you accept, Windows asks for administrator permission if the list has changed."],
        VOCES_ID => ["Los personajes que verán los programas. Cada uno aparece una vez por cada idioma marcado.", "The characters that programs will show. Each one appears once for each checked language."],
        PROBAR => ["Dice una frase con estos ajustes, con el idioma y la voz en los que está la selección de la pestaña Voces. No guarda nada.", "Speaks a sentence with these settings, in the language and the voice selected in the Voices tab. It does not save anything."],
        DICCIO => ["Abre el diccionario en el editor de texto. Tiene una palabra por línea, un igual y cómo debe sonar.", "Opens the dictionary in the text editor. It has one word per line, an equals sign and how it should sound."],
        ACTUALIZAR => ["Pregunta a GitHub si hay una versión nueva de estas voces. Si la hay, dice qué cambia y ofrece descargarla e instalarla.", "Asks GitHub whether there is a new version of these voices. If there is one, it says what changes and offers to download and install it."],
        AL_ABRIR => ["Si está marcada, al abrir esta ventana se busca si hay una versión nueva, como mucho una vez cada seis horas. No se instala nada sin preguntar.", "If checked, opening this window looks for a new version, every six hours at most. Nothing is installed without asking."],
        FABRICA => ["Devuelve todos los ajustes a sus valores de fábrica, tras preguntar.", "Returns all the settings to their factory values, after asking."],
        _ => PESTANAS.get(k.checked_sub(1)?)?.opciones.get(usize::try_from(id - OPCION).ok()?)?.ayuda,
    }))
}

unsafe extern "system" fn atender(v: Ventana, m: u32, w: usize, l: isize) -> isize {
    match m {
        INICIAR => {
            // `dato` de la página: su número.
            preparar(v, (*(l as *const Pagina)).dato as usize);
            1
        }
        AYUDA => {
            ayuda(GetParent(v));
            1
        }
        DESLIZA => {
            cambiado(v);
            0
        }
        ORDEN => {
            let (id, aviso) = ((w & 0xFFFF) as i32, w >> 16);
            match id {
                PROBAR => probar(),
                DICCIO => abrir_diccionario(GetParent(v)),
                FABRICA => de_fabrica(v),
                ACTUALIZAR => {
                    if let Some(nueva) = actualizador::buscar_a_mano(GetParent(v)) {
                        proponer(GetParent(v), &nueva);
                    }
                }
                AL_ABRIR => cambiado(v),
                // Casilla pulsada (0), opción elegida (1) o texto cambiado (0x300).
                _ if id >= OPCION && matches!(aviso, 0 | 1 | 0x300) => cambiado(v),
                _ => {}
            }
            0
        }
        // La búsqueda del principio ha encontrado algo. Con otro mensaje abierto, se deja para otra vez.
        actualizador::HAY_NUEVA => {
            let padre = GetParent(v);
            if IsWindowEnabled(padre) != 0 {
                if let Some(nueva) = actualizador::encontrada() {
                    proponer(padre, &nueva);
                }
            }
            0
        }
        NOTIFICA => {
            let a = &*(l as *const Aviso);
            match a.codigo as i32 {
                // Ha cambiado una casilla de una lista: LVN_ITEMCHANGED.
                -101 if (a.nuevo ^ a.viejo) & 0xF000 != 0 => cambiado(v),
                // Aceptar o Aplicar. Avisa a todas las páginas: guarda la primera
                // abierta, que ya recoge las demás. PSN_APPLY.
                -202 => {
                    let primera = con(|e| e.paginas.iter().copied().find(|p| !p.is_null())).flatten();
                    let bien = primera != Some(v) || guardar(GetParent(v));
                    // DWLP_MSGRESULT: PSNRET_NOERROR o PSNRET_INVALID_NOCHANGEPAGE.
                    SetWindowLongPtrW(v, 0, if bien { 0 } else { 2 });
                    return 1;
                }
                _ => {}
            }
            0
        }
        _ => 0,
    }
}

pub fn abrir() {
    let preferencias = Preferencias::cargar(&carpeta().into_iter().collect::<Vec<_>>());
    let seleccion = SISTEMA.seleccion();
    // El foco empieza en la primera voz registrada, que es la que se prueba.
    let en = |v: usize| if v == usize::MAX { 0 } else { v };
    let foco = [
        en(idiomas::lista().iter().position(|i| seleccion.idiomas.first().is_some_and(|s| s == i.codigo())).unwrap_or(0)),
        en(VOCES.iter().position(|x| seleccion.voces.first().is_some_and(|s| s == x.id)).unwrap_or(0)),
    ];
    let estado = Estado { preferencias, registrada: seleccion.clone(), seleccion, paginas: [null_mut(); 4], rellenando: false, foco, sonido: Vec::new(), al_abrir: actualizador::al_abrir() };
    ESTADO.with(|e| *e.borrow_mut() = Some(estado));
    let titulos: Vec<Vec<u16>> = [["Voces", "Voices"]].into_iter().chain(PESTANAS.iter().map(|p| p.titulo)).map(|x| ancha(t(x))).collect();
    let plantillas: Vec<Vec<u32>> = [plantilla_de_voces()].into_iter().chain(PESTANAS.iter().map(|p| plantilla_de(p.opciones))).collect();
    let paginas: Vec<Pagina> = plantillas
        .iter()
        .zip(&titulos)
        .enumerate()
        .map(|(i, (p, titulo))| Pagina {
            tam: size_of::<Pagina>() as u32,
            modo: 0x1 | 0x8, // PSP_DLGINDIRECT | PSP_USETITLE
            modulo: null_mut(),
            plantilla: p.as_ptr(),
            icono: null(),
            titulo: titulo.as_ptr(),
            atiende: atender,
            dato: i as isize,
            aviso: null(),
            cuenta: null(),
        })
        .collect();
    let titulo = ancha(t(TITULO));
    let hoja = Hoja {
        tam: size_of::<Hoja>() as u32,
        modo: 0x8 | 0x400 | 0x0200_0000, // PSH_PROPSHEETPAGE | PSH_MODELESS | PSH_NOCONTEXTHELP
        padre: null_mut(),
        modulo: null_mut(),
        icono: null(),
        titulo: titulo.as_ptr(),
        n: paginas.len() as u32,
        primera: 0,
        paginas: paginas.as_ptr(),
        aviso: null(),
    };
    unsafe {
        InitCommonControlsEx(&[8, 0x37]);
        let v = PropertySheetW(&hoja) as Ventana;
        if v.is_null() || v as isize == -1 {
            mensaje(null_mut(), t(["No se pudo abrir la ventana de ajustes.", "The settings window could not be opened."]), 0x10);
            return;
        }
        if let Some(pagina) = con(|e| e.paginas[0]).filter(|p| !p.is_null()) {
            actualizador::buscar_sin_molestar(pagina);
        }
        let mut m = std::mem::zeroed::<Mensaje>();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            // Ctrl+H: la misma ayuda que F1.
            if m.clase == 0x100 && m.w == 0x48 && GetKeyState(0x11) < 0 {
                ayuda(v);
                continue;
            }
            // PSM_ISDIALOGMESSAGE
            if SendMessageW(v, 0x475, 0, &raw const m as isize) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            // PSM_GETCURRENTPAGEHWND: sin página, la ventana se ha cerrado.
            if SendMessageW(v, 0x476, 0, 0) == 0 {
                break;
            }
        }
        DestroyWindow(v);
        PlaySoundW(null(), null_mut(), 0);
    }
}
