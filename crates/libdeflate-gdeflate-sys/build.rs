//! Compiles the GDeflate codec of NVIDIA's libdeflate fork from `vendor/libdeflate`: the decoder
//! always, and the encoder with the `compress` feature. Sets `GDEFLATE_COMMIT`.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=vendor");

    // The version's build metadata is the submodule's commit, which CI checks.
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let (_, commit) = version
        .split_once('+')
        .expect("the version ends in +<libdeflate commit>");
    println!("cargo::rustc-env=GDEFLATE_COMMIT={commit}");

    // Each CPU feature file compiles to nothing on other architectures.
    let mut files = vec![
        "lib/gdeflate_decompress.c",
        "lib/utils.c",
        "lib/arm/cpu_features.c",
        "lib/x86/cpu_features.c",
    ];
    if std::env::var_os("CARGO_FEATURE_COMPRESS").is_some() {
        // The GDeflate page bound calls the plain DEFLATE bound in `deflate_compress.c`.
        files.extend(["lib/gdeflate_compress.c", "lib/deflate_compress.c"]);
    }
    cc::Build::new()
        .include("vendor/libdeflate")
        .files(files.iter().map(|f| format!("vendor/libdeflate/{f}")))
        .warnings(false)
        .compile("libdeflate_gdeflate");
}
