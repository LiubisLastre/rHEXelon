//! Incrusta el icono propio en los binarios de prueba de la plataforma.
//!
//! El ejecutable final lo incrusta `rhex-app`; aquí se hace lo mismo para que
//! las pruebas nativas puedan cargar y comprobar el recurso `ICON` 1.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../assets/app-icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest_directory = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("Cargo define CARGO_MANIFEST_DIR"),
    );
    let icon = manifest_directory.join("../../assets/app-icon.ico");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(
        icon.canonicalize()
            .expect("falta el icono propio en assets/app-icon.ico")
            .to_str()
            .expect("la ruta del icono no es UTF-8"),
    );
    resource
        .compile()
        .expect("no se pudo incrustar el icono propio en los binarios de rhex-platform");
}
