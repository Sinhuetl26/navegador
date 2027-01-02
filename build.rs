fn main() {
    println!("cargo:rerun-if-changed=assets/navegador.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = std::env::var("CARGO_PKG_VERSION").expect("Cargo sets the package version");
    let mut resource = winres::WindowsResource::new();
    resource
        .set_icon("assets/navegador.ico")
        .set("CompanyName", "Sinhuetl26")
        .set("FileDescription", "Mazatl, navegador web para Windows")
        .set("InternalName", "navegador")
        .set("OriginalFilename", "navegador.exe")
        .set("ProductName", "Mazatl")
        .set("FileVersion", &version)
        .set("ProductVersion", &version);
    resource
        .compile()
        .expect("failed to embed Windows resources");
}
