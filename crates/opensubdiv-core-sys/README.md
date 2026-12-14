# opensubdiv-core-sys

The core of [Pixar's OpenSubdiv](https://github.com/PixarAnimationStudios/OpenSubdiv), its Sdc (subdivision rules), Vtr (refinement tables) and Far (patch and stencil tables) layers, built from source with `cc`, for C++ code in other crates to link against. The release's sources are included, so building needs only a C++ compiler, and the crate version's build metadata names the release.

Their API is C++, so there are no Rust bindings. Depend on this crate, and in your build script put `DEP_OPENSUBDIV_INCLUDE` on the include path of your own C++ shim, with `_USE_MATH_DEFINES` and `NOMINMAX` defined, and `NDEBUG` when `DEP_OPENSUBDIV_NDEBUG` is `1`. In your Rust code, `use opensubdiv_core_sys as _;` makes rustc link the library.

## License

This crate's own code is MIT. OpenSubdiv is under Pixar's Tomorrow Open Source Technology License 1.0, which has the same terms as the SPDX `Pixar` license; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
