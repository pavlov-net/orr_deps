# orr_deps

Rust crates that build third-party native code from source, for [orr](https://github.com/pavlov-net/orr) and anyone else who needs them. Each upstream is a git submodule under its crate's `vendor/`, and the published crate packs the files it builds, unchanged, so a build needs only a C or C++ compiler.

Clone with `git clone --recursive`, or run `git submodule update --init` after cloning or pulling.

| Crate | Upstream |
| --- | --- |
| [vulkan-memory-allocator-sys](crates/vulkan-memory-allocator-sys) | AMD's Vulkan Memory Allocator |
| [libdeflate-gdeflate-sys](crates/libdeflate-gdeflate-sys) | The GDeflate codec in NVIDIA's libdeflate fork |
| [openpbr-bsdf-src](crates/openpbr-bsdf-src) | Adobe's OpenPBR BSDF reference |
| [opensubdiv-core-sys](crates/opensubdiv-core-sys) | The core of Pixar's OpenSubdiv (Sdc, Vtr and Far) |
| [meshoptimizer-nv-sys](crates/meshoptimizer-nv-sys) | The edge collapse record of NVIDIA's meshoptimizer fork |

## Versions and releases

Each crate has its own version. One that wraps an upstream release has that after the `+`, such as `0.2.1+3.5.0`. One that wraps a commit names it in a constant instead, since tools put the whole version in directory names and a commit takes some past the 260 characters Windows allows. Cargo ignores what comes after the `+` when it resolves versions, so a new upstream always comes with a new crate version.

Each crate is released on its own, from a tag such as `libdeflate-gdeflate-sys-v0.1.0`. Release Drafter keeps a draft release per crate from the pull requests that change it, and publishing that release publishes the crate to crates.io.

## Updating upstream

Renovate moves the submodules: libdeflate, openpbr-bsdf and NVIDIA's forest sample follow their branches, VMA, OpenSubdiv and the Vulkan headers follow release tags. For the branch followers, the same pull request updates the constant in `src/lib.rs`. For the others, put the new release version after the `+` in the crate's version and run `cargo update -p <crate>`. After a submodule moves by hand, update the same things. Then run the crate's `tools/gen-bindings.sh` if it has one. CI checks both.

## License

The crates' own code is MIT. Each crate's THIRD_PARTY_LICENSES.md covers what it vendors.
