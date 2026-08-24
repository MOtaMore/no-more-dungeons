fn main() {
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" && target_arch != "wasm32" {
        if std::path::Path::new("src/nomoredungeons.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("src/nomoredungeons.ico");
            res.compile().expect("Failed to compile Windows resources");
        }
    }
}
