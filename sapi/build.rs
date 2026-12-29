//! Incrusta en `TiresiasVoces.exe` el manifiesto con los controles modernos de Windows.
fn main() {
    println!("cargo:rerun-if-changed=TiresiasVoces.manifest");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let carpeta = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{carpeta}\\TiresiasVoces.manifest");
        println!("cargo:rustc-link-arg-bins=/MANIFESTUAC:NO");
    }
}
