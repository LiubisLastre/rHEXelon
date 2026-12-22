//! Incrusta el icono y los datos de versión propios en el ejecutable.
//!
//! El recurso `ICON` 1 lo cargan `rhex-platform::apply_app_icon` (ventana) y
//! la bandeja; Explorer y el Administrador de tareas usan el icono del propio
//! ejecutable. El archivo se genera a partir de `assets/app-icon*.svg` (D‑059).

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
    resource.set("FileDescription", "rHEXelon");
    resource.set("ProductName", "rHEXelon");
    resource.set("InternalName", "rHEXelon");
    resource.set("OriginalFilename", "rHEXelon.exe");
    resource.set("CompanyName", "Liubis Lastre");
    resource.set("LegalCopyright", "Copyright (c) 2026 Liubis Lastre");
    let version = std::env::var("CARGO_PKG_VERSION").expect("Cargo define CARGO_PKG_VERSION");
    resource.set("FileVersion", &version);
    resource.set("ProductVersion", &version);
    resource
        .compile()
        .expect("no se pudo incrustar el icono propio en rhex-app");
}
