//! Da de alta las voces solo para esta persona, sin permiso de administrador, para
//! probar la DLL recién compilada. Con `quitar`, las borra. SAPI no las enseña en
//! su lista, pero se pueden usar por su ruta:
//! `HKEY_CURRENT_USER\SOFTWARE\Microsoft\Speech\Voices\Tokens\TiresiasTTS_es-ES_tiresias`.
#[cfg(windows)]
fn main() {
    use tiresias_sapi::registro::*;
    let d = Destino { raiz: USUARIO, voces: SISTEMA.voces, programa: r"SOFTWARE\TiresiasTTS-pruebas" };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let hecho = match &args[..] {
        [x] if x == "quitar" => d.quitar(),
        [dll_64, dll_32] => d.registrar(&Seleccion::de_listas("es-ES,en-US,fr-FR", "tiresias,manto").unwrap(), dll_64.as_ref(), dll_32.as_ref()),
        _ => panic!("uso: registrar_usuario DLL_64 DLL_32 | quitar"),
    };
    hecho.unwrap();
}
#[cfg(not(windows))]
fn main() {}
