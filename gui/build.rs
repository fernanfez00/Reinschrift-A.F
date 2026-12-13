//! Incrusta el icono y los datos de versión del ejecutable en Windows (si falla, solo avisa).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed();
    }
}

#[cfg(windows)]
fn embed() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "Reinschrift A.F.");
    res.set("FileDescription", "Reinschrift A.F.");
    if let Err(e) = res.compile() {
        println!("cargo:warning=no se pudo incrustar los recursos: {e}");
    }
}

#[cfg(not(windows))]
fn embed() {}
