# openpbr-bsdf-src

The source of [adobe/openpbr-bsdf](https://github.com/adobe/openpbr-bsdf), the reference implementation of the OpenPBR surface's BSDF, for build scripts that compile it in C++, Slang, GLSL, MSL or CUDA.

Add it under `[build-dependencies]` and put `openpbr_bsdf_src::SOURCE_DIR` on the include path. The lookup tables are in `impl/data/` under it, and `openpbr_bsdf_src::OPENPBR_BSDF_COMMIT` names adobe's commit. The crate holds no Rust bindings and builds nothing.

## License

This crate's own code is MIT. openpbr-bsdf is Apache-2.0; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
