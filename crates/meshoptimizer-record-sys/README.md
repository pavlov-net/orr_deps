# meshoptimizer-record-sys

Raw Rust bindings to `meshopt_simplifyWithRecord` in NVIDIA's meshoptimizer fork, from the [vk_forest_ray_tracing](https://github.com/nvpro-samples/vk_forest_ray_tracing) sample of "Real-time Path Tracing of Massive Dynamic Foliage". It runs meshoptimizer's edge collapse simplifier and records, per vertex, the vertex it moved to and the error, which the sample's foliage simplification builds on.

The fork's simplifier sources are included, so building needs only a C++ compiler. Only the simplifier is built, with every symbol it defines renamed from `meshopt_` to `meshopt_record_`, so the crate links beside an upstream meshoptimizer build such as the `meshopt` crate's. There is no safe wrapper. `MESHOPTIMIZER_RECORD_COMMIT` names the sample's commit (also the version's build metadata), for keying caches on the simplifier's exact output.

## License

This crate's own code is MIT. The fork is MIT and Apache-2.0; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
