fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app.ico")
            .set("ProductName", "Sonar Discord Fix")
            .set("FileDescription", "Sonar Discord Fix")
            .set("CompanyName", "CodeXart Studio's")
            .set("LegalCopyright", "CodeXart Studio's");
        res.compile().expect("failed to compile Windows resources");
    }
}
