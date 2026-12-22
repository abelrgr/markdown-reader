//! On Windows, gives the executable its icon and file details.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../packaging/windows/markdown-reader.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../packaging/windows/markdown-reader.ico")
            .set("ProductName", "Markdown Reader")
            .set("FileDescription", "Markdown Reader")
            .set("LegalCopyright", "Abel Gallo Ruiz, MIT license");
        res.compile().expect("Windows resources");
    }
}
