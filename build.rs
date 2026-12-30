fn main() {
    println!("cargo:rerun-if-changed=assets/xxii.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    use sha2::{Digest, Sha256};
    for name in [
        "gigabyte",
        "msi",
        "logitech",
        "windows",
        "steelseries",
        "wled",
        "govee",
        "hue",
        "coolermaster",
    ] {
        let path = format!("adapter-stage/xxii_{name}.dll");
        println!("cargo:rerun-if-changed={path}");
        println!(
            "cargo:rustc-env=SIZE_{name}={}",
            std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0)
        );
        let digest = std::fs::read(path)
            .map(|bytes| format!("{:x}", Sha256::digest(bytes)))
            .unwrap_or_default();
        println!("cargo:rustc-env=XXII_{name}={digest}");
    }
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/xxii.ico");
    res.set("ProductName", "XXII ARGB Studio");
    res.set("FileDescription", "XXII ARGB Studio");
    #[cfg(not(windows))]
    res.set_toolkit_path(".")
        .set_windres_path("x86_64-w64-mingw32-windres")
        .set_ar_path("x86_64-w64-mingw32-ar");
    res.compile().expect("could not embed application icon");
    // GNU ld can discard an archive containing only resources. Link the object directly.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        println!(
            "cargo:rustc-link-arg={}/resource.o",
            std::env::var("OUT_DIR").unwrap()
        );
    }
}
