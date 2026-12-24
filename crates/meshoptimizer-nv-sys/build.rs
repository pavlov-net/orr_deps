//! Compiles the simplifier of NVIDIA's meshoptimizer fork from
//! `vendor/vk_forest_ray_tracing/external/meshoptimizer`, its symbols renamed by `src/rename.h`.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/rename.h");
    println!("cargo::rerun-if-changed=src/record.cpp");
    println!("cargo::rerun-if-changed=vendor");

    cc::Build::new()
        .cpp(true)
        .include("src")
        .include("vendor/vk_forest_ray_tracing/external/meshoptimizer/src")
        .file("src/record.cpp")
        .warnings(false)
        .compile("meshoptimizer_nv");
}
