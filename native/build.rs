fn main() {
    println!("cargo:rerun-if-changed=../assets/leoni-logo.ico");
    println!("cargo:rerun-if-changed=../assets/leoni-logo.svg");
    println!("cargo:rerun-if-changed=../assets/leoni-hero.svg");
    println!("cargo:rerun-if-changed=../assets/leoni-icon-64.png");
    println!("cargo:rerun-if-changed=ui/index.html");
    println!("cargo:rerun-if-changed=ui/styles.css");
    println!("cargo:rerun-if-changed=ui/app.js");

    let target = |key: &str| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo:rustc-link-arg-bin=leoni-launcher=/DEPENDENTLOADFLAG:0x800");
    }

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/leoni-logo.ico");
        res.set("ProductName", "PROJECT LEONI v3.7.1");
        res.set("FileDescription", "PROJECT LEONI v3.7.1 - Unified Xbox Series PC Runtime Launcher");
        res.set("FileVersion", "3.7.1.0");
        res.set("ProductVersion", "3.7.1");
        res.set("OriginalFilename", "LEONI.exe");
        res.set("InternalName", "LEONI");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Could not embed Windows icon resource: {err}");
        }
    }
}
