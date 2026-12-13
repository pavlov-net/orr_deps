//! Compresses data over several GDeflate pages and decodes it back, through every binding the
//! round trip passes.
#![cfg(feature = "compress")]

use core::ffi::c_void;
use core::ptr;

use libdeflate_gdeflate_sys::*;

/// GDeflate's page size.
const PAGE: usize = 65536;

#[test]
fn round_trip() {
    // Compressible but not trivial: a repeating ramp with a slowly changing offset, ending in a
    // partial page.
    let input: Vec<u8> = (0..3 * PAGE + 1000)
        .map(|i| (i % 251) as u8 ^ (i / 4096) as u8)
        .collect();

    unsafe {
        let c = libdeflate_alloc_gdeflate_compressor(12);
        assert!(!c.is_null());
        let mut npages = 0;
        let bound = libdeflate_gdeflate_compress_bound(c, input.len(), &mut npages);
        assert_eq!(npages, input.len().div_ceil(PAGE));
        // The reported bound is 256 bytes per page short; see the crate docs.
        let page_bound = bound / npages + 256;
        let mut out = vec![0u8; page_bound * npages];
        let in_pages: Vec<_> = input
            .chunks(PAGE)
            .map(|p| libdeflate_gdeflate_in_page {
                data: p.as_ptr().cast(),
                nbytes: p.len(),
            })
            .collect();
        let mut out_pages: Vec<_> = out
            .chunks_mut(page_bound)
            .map(|p| libdeflate_gdeflate_out_page {
                data: p.as_mut_ptr().cast(),
                nbytes: p.len(),
            })
            .collect();
        let done =
            libdeflate_gdeflate_compress_ex(c, in_pages.as_ptr(), out_pages.as_mut_ptr(), npages);
        assert_eq!(done, npages);
        libdeflate_free_gdeflate_compressor(c);

        let mut compressed: Vec<_> = out_pages
            .iter()
            .map(|p| libdeflate_gdeflate_in_page {
                data: p.data.cast_const(),
                nbytes: p.nbytes,
            })
            .collect();
        let total: usize = compressed.iter().map(|p| p.nbytes).sum();
        assert!(
            total < input.len() / 2,
            "{total} bytes from {}",
            input.len()
        );

        let d = libdeflate_alloc_gdeflate_decompressor();
        assert!(!d.is_null());
        let mut decoded = vec![0u8; input.len()];
        let mut written = 0;
        let r = libdeflate_gdeflate_decompress(
            d,
            compressed.as_mut_ptr(),
            npages,
            decoded.as_mut_ptr().cast::<c_void>(),
            decoded.len(),
            &mut written,
        );
        libdeflate_free_gdeflate_decompressor(d);
        assert_eq!(r, LIBDEFLATE_SUCCESS);
        assert_eq!(written, input.len());
        assert!(decoded == input);

        // A null compressor's bound covers every level.
        assert_eq!(
            libdeflate_gdeflate_compress_bound(ptr::null_mut(), input.len(), ptr::null_mut()),
            bound
        );
    }
}
