//! Compiles the simplifier of NVIDIA's meshoptimizer fork from
//! `vendor/vk_forest_ray_tracing/external/meshoptimizer`, its symbols renamed by `src/rename.h`.
//! Sets `MESHOPTIMIZER_RECORD_COMMIT`.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/rename.h");
    println!("cargo::rerun-if-changed=src/record.cpp");
    println!("cargo::rerun-if-changed=vendor");

    // The version's build metadata is the submodule's commit, which CI checks.
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let (_, commit) = version
        .split_once('+')
        .expect("the version ends in +<vk_forest_ray_tracing commit>");
    println!("cargo::rustc-env=MESHOPTIMIZER_RECORD_COMMIT={commit}");

    cc::Build::new()
        .cpp(true)
        .include("src")
        .include("vendor/vk_forest_ray_tracing/external/meshoptimizer/src")
        .file("src/record.cpp")
        .warnings(false)
        .compile("meshoptimizer_record");
}
