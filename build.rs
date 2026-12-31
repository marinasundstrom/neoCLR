#[path = "src/source.rs"]
mod source;

fn main() {
    // The Windows debug interpreter can exhaust the default 1 MiB main stack
    // while executing ordinary IL. Reserve space without committing it up front.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
        && std::env::var("PROFILE").as_deref() == Ok("debug")
    {
        println!("cargo:rustc-link-arg-bin=neoclr=/STACK:8388608");
    }
    cc::Build::new()
        .file("runtime/native/environment/platform.c")
        .compile("neoclr_platform");
    println!("cargo:rerun-if-changed=runtime");
    println!("cargo:rerun-if-changed=src/source.rs");
    let text = source::read_source("runtime/legacy/bootstrap/System.neoil")
        .expect("expand System library sources");
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(output.join("System.neoil"), text).expect("write bundled System source");
}
