//! The source of [adobe/openpbr-bsdf](https://github.com/adobe/openpbr-bsdf), the reference
//! implementation of the OpenPBR surface's BSDF, for build scripts that compile it.
//!
//! Add this crate under `[build-dependencies]`, put [`SOURCE_DIR`] on the compiler's include path
//! and include `openpbr.h`. The lookup tables are in `impl/data/` under it, and adobe's license is
//! `LICENSE` there.

#![no_std]

/// The directory that holds openpbr-bsdf's files, unchanged.
pub const SOURCE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/openpbr-bsdf");
