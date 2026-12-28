fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icone/icone.res");
    let var = |nome| std::env::var(nome).unwrap_or_default();
    // O linker da Microsoft recebe o .res direto; nos outros sistemas não há ícone no executável.
    if var("CARGO_CFG_TARGET_OS") == "windows" && var("CARGO_CFG_TARGET_ENV") == "msvc" {
        let raiz = var("CARGO_MANIFEST_DIR");
        println!("cargo:rustc-link-arg-bins={raiz}/assets/icone/icone.res");
    }
}
