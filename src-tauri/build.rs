fn main() {
    // The Android entry point needs a cdylib. The Windows executable links
    // the Rust rlib directly. Do not auto-export internal symbols via MinGW.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu")
    {
        println!("cargo:rustc-cdylib-link-arg=-Wl,--exclude-all-symbols");
    }
    tauri_build::build()
}
