// Incrusta el icono en el .exe de Windows. Se decide por el target (no por el host),
// así también funciona cuando se compila para Windows desde Linux con cargo-xwin.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon/icon.ico");
        if let Err(e) = res.compile() {
            panic!("no se pudo incrustar el icono en el .exe: {e}");
        }
    }
}
