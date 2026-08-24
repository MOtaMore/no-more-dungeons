fn main() {
    // ── Windows icon embedding ──
    #[cfg(target_os = "windows")]
    {
        if std::path::Path::new("src/nomoredungeons.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("src/nomoredungeons.ico");
            res.compile().expect("Failed to compile Windows resources");
        }
    }
}
