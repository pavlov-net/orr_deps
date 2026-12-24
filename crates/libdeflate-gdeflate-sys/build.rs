//! Compiles the GDeflate codec of NVIDIA's libdeflate fork from `vendor/libdeflate`: the decoder
//! always, and the encoder with the `compress` feature.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=vendor");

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
