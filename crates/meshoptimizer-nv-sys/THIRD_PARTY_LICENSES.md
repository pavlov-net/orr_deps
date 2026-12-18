# Third-party licenses

## NVIDIA's meshoptimizer fork

`vendor/vk_forest_ray_tracing/` holds <https://github.com/nvpro-samples/vk_forest_ray_tracing>,
branch `main`, at the commit in the crate version's build metadata, unchanged. The crate builds
`external/meshoptimizer/src/simplifier.cpp` with its header, and `src/bindings.rs` is generated
from that header.

Arseny Kapoulkine's meshoptimizer is under the MIT license in
`vendor/vk_forest_ray_tracing/external/meshoptimizer/LICENSE.md`. NVIDIA's changes, marked
`NVIDIA BEGIN`/`NVIDIA END` or `// NVIDIA` in the sources, are licensed Apache-2.0, as that file
says; `LICENSE-APACHE` holds the license, as does the sample's own `LICENSE`.
