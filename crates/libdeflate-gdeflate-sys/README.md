# libdeflate-gdeflate-sys

Raw Rust bindings to the GDeflate codec in [NVIDIA's libdeflate fork](https://github.com/NVIDIA/libdeflate/tree/gdeflate), the CPU codec that Microsoft's DirectStorage builds on.

The fork's sources are included, so building needs only a C compiler. The decoder is always built, and the `compress` feature adds the encoder. There is no safe wrapper, and everything is named as in libdeflate's C API, including the `_ex` functions that work on caller-split pages. `GDEFLATE_COMMIT` names the fork's commit (also the version's build metadata), for keying caches on the codec's exact output.

The crate docs cover a short page bound in the encoder and the symbols that clash with other libdeflate builds.

## License

This crate's own code is MIT. The fork is MIT and Apache-2.0; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
