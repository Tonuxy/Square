fn main() {
    let dir = std::env::var_os("SQUARE_FERN_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "../../Fern".into());
    println!("cargo:rerun-if-env-changed=SQUARE_FERN_DIR");
    let mut build = cc::Build::new();
    for name in ["fern_encoder.cpp", "fern_decoder.cpp"] {
        assert!(
            dir.join(name).is_file(),
            "Set SQUARE_FERN_DIR to the private Fern 1.0 source directory"
        );
        println!("cargo:rerun-if-changed={}", dir.join(name).display());
    }
    for name in [
        "src/pack.cpp",
        "src/unpack.cpp",
        "src/windows.cpp",
        "src/desktop.cpp",
        "src/controls.cpp",
        "src/watch.cpp",
    ] {
        println!("cargo:rerun-if-changed={name}");
        build.file(name);
    }
    build
        .cpp(true)
        .std("c++17")
        .flag("/EHsc")
        .flag("/Gy")
        .flag("/Gw")
        .define("_CRT_SECURE_NO_WARNINGS", None)
        .include(dir)
        .compile("native");
    for lib in [
        "pdh", "dxgi", "psapi", "comdlg32", "crypt32", "bcrypt", "ole32", "shell32", "user32",
        "gdi32", "comctl32", "wintrust", "dwmapi", "advapi32",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }
    tauri_build::build()
}
