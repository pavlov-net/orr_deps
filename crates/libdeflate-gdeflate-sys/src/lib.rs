//! Raw bindings to the GDeflate codec in [NVIDIA's libdeflate fork](https://github.com/NVIDIA/libdeflate/tree/gdeflate),
//! the CPU codec that Microsoft's DirectStorage builds on.
//!
//! The decoder is always built. The encoder comes with the `compress` feature.
//!
//! `libdeflate_gdeflate_compress_bound` reports 256 bytes per page less than the encoder can
//! write: it adds GDeflate's sub-stream packets to the plain DEFLATE bound, which leaves out the
//! two extra packets per sub-stream that GDeflate's own copy of that bound adds. Size each output
//! page at least 256 bytes larger than its share of the reported bound. `libdeflate_gdeflate_compress_ex`
//! can then fill the page; `libdeflate_gdeflate_compress` still limits the encoder to the reported
//! share, so it can fail on pages that barely compress.
//!
//! The library defines libdeflate's own symbols too (`libdeflate_set_memory_allocator`, and with
//! `compress` the plain DEFLATE compressor's), so it can't be linked into a binary that holds
//! another build of libdeflate.

#![no_std]
#![allow(non_camel_case_types, missing_docs, clippy::all, clippy::pedantic)]

// The bindings are generated for a 64-bit target, where libdeflate uses the C calling convention.
#[cfg(not(target_pointer_width = "64"))]
compile_error!("libdeflate-gdeflate-sys supports only 64-bit targets");

/// The commit of NVIDIA/libdeflate that the codec is built from.
pub const GDEFLATE_COMMIT: &str = "8ba9502fb30d2bf728592d121f0d402e40c8cb05";

include!("bindings.rs");

#[cfg(feature = "compress")]
include!("bindings_compress.rs");
