//! The core of [OpenSubdiv](https://github.com/PixarAnimationStudios/OpenSubdiv), its Sdc
//! (subdivision rules), Vtr (refinement tables) and Far (patch and stencil tables) layers, built
//! from source for C++ code in another crate to link against. Their API is C++, so this crate has
//! no Rust bindings: the crate that depends on it compiles its own C++ against
//! OpenSubdiv's headers and exposes what it needs over a C interface.
//!
//! In that crate's build script, put `DEP_OPENSUBDIV_INCLUDE` on the include path and include
//! headers as `<opensubdiv/far/...>`. Compile with `_USE_MATH_DEFINES` and `NOMINMAX` defined,
//! as this crate does, and with `NDEBUG` defined when `DEP_OPENSUBDIV_NDEBUG` is `1`, so that the
//! headers' inline code matches the library's. In its Rust code, write `use opensubdiv_core_sys as _;` so that rustc links
//! this crate's library even though nothing names it.
//!
//! The crate version's build metadata is the OpenSubdiv release, and
//! `<opensubdiv/version.h>` defines it too.

#![no_std]
