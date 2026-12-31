fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    // Enforce System32-first static DLL loading (pre-entrypoint) on Windows binary targets.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    tauri_build::build()
}
