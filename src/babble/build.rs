extern crate bindgen;

use std::env;
use std::path::PathBuf;

/// Links against isl (0.26 or 0.27) and generates its Rust bindings.
///
/// The isl install prefix is taken from `ISL_PREFIX` (a directory holding
/// `include/isl/*.h` and `lib/libisl.*`). It defaults to `../isl`, i.e. `src/isl`
/// next to this crate, which `scripts/setup_isl.sh` creates. Extra clang flags
/// for bindgen (for example a system include directory) go in the standard
/// `BINDGEN_EXTRA_CLANG_ARGS` variable.
fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let prefix = env::var("ISL_PREFIX")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("../isl"));
    let lib = prefix.join("lib");
    let include = prefix.join("include");

    println!("cargo:rerun-if-env-changed=ISL_PREFIX");
    println!("cargo:rerun-if-changed=bindgen_wrapper.h");
    println!("cargo:rustc-link-search={}", lib.display());
    println!("cargo:rustc-link-lib=isl");
    println!("cargo:rustc-link-arg=-Wl,-rpath={}", lib.display());

    let bindings = bindgen::Builder::default()
        .clang_arg(format!("-I{}", include.display()))
        .header("bindgen_wrapper.h")
        .generate()
        .expect("Unable to generate isl bindings (is ISL_PREFIX set, and LIBCLANG_PATH if needed?)");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
