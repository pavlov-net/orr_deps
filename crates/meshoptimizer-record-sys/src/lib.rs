//! Raw bindings to `meshopt_simplifyWithRecord` in [NVIDIA's meshoptimizer fork](https://github.com/nvpro-samples/vk_forest_ray_tracing/tree/main/external/meshoptimizer),
//! the edge collapse record behind the foliage simplification of NVIDIA's "Real-time Path Tracing
//! of Massive Dynamic Foliage" sample.
//!
//! The fork's simplifier is built with every symbol it defines renamed from `meshopt_` to
//! `meshopt_record_`, so it links beside an upstream meshoptimizer build. Types and option
//! constants keep their upstream names.

#![no_std]
#![allow(
    non_camel_case_types,
    non_upper_case_globals,
    missing_docs,
    clippy::all,
    clippy::pedantic
)]

/// The commit of nvpro-samples/vk_forest_ray_tracing that the simplifier is built from.
pub const MESHOPTIMIZER_RECORD_COMMIT: &str = env!("MESHOPTIMIZER_RECORD_COMMIT");

include!("bindings.rs");
