// Icono y manifiesto ya compilados con tools-win/launcher-icon.py.
fn main() {
    let r = format!("{}/assets/launcher.res", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rerun-if-changed={r}");
    println!("cargo:rustc-link-arg-bins={r}");
}
