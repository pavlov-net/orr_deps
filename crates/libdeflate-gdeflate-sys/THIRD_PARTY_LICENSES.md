# Third-party licenses

## NVIDIA's libdeflate fork

`vendor/libdeflate/` holds files from <https://github.com/NVIDIA/libdeflate>, branch `gdeflate`, at
the commit in the crate version's build metadata, unchanged. `src/bindings.rs` and `src/bindings_compress.rs` are
generated from them.

Eric Biggers' libdeflate is under the MIT license in `vendor/libdeflate/COPYING`. NVIDIA's files
(`gdeflate_compress.c`, `gdeflate_decompress.c`, `gdeflate_decompress_template.h`, and the GDeflate
changes in `deflate_compress.c` and `deflate_decompress.c`) are Copyright NVIDIA Corporation &
affiliates and marked `SPDX-License-Identifier: Apache-2.0`. The fork ships no copy of that
license, so `LICENSE-APACHE` holds it.
