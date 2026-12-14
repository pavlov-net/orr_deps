//! Compiles OpenSubdiv's Sdc, Vtr and Far sources from `vendor/OpenSubdiv`, and hands dependents'
//! build scripts the include directory as `DEP_OPENSUBDIV_INCLUDE` and whether it defined `NDEBUG`
//! as `DEP_OPENSUBDIV_NDEBUG` (`1` or `0`).

use std::path::Path;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=vendor/OpenSubdiv/opensubdiv/version.h");

    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("vendor/OpenSubdiv");
    let mut files = Vec::new();
    for dir in ["sdc", "vtr", "far"] {
        println!("cargo::rerun-if-changed=vendor/OpenSubdiv/opensubdiv/{dir}");
        let dir = root.join("opensubdiv").join(dir);
        for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|x| x == "cpp") {
                files.push(path);
            }
        }
    }
    files.sort();
    // The definitions OpenSubdiv's CMake build passes on Windows, which change nothing elsewhere.
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        .include(&root)
        .define("_USE_MATH_DEFINES", None)
        .define("NOMINMAX", None)
        .files(files)
        .warnings(false);
    // Its release builds compile out its asserts. Cargo at this crate's minimum Rust version leaves
    // the variable unset, so this script's own profile covers it there.
    let ndebug =
        !cfg!(debug_assertions) && std::env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_none();
    if ndebug {
        build.define("NDEBUG", None);
    }
    build.compile("opensubdiv");
    println!("cargo::metadata=include={}", root.display());
    println!("cargo::metadata=ndebug={}", u8::from(ndebug));
}
