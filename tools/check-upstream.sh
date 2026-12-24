#!/usr/bin/env bash
# Checks that each crate names the upstream its submodule is pinned to, a release in its version and
# a commit in a constant, and that the submodules pinned to a release tag are at that tag's commit.
set -euo pipefail

cd "$(dirname "$0")/.."
fail=0

metadata() { # crate: the part of its version after `+`
  sed -n 's/^version = "[^+"]*+\(.*\)"/\1/p' "crates/$1/Cargo.toml"
}
pinned() { # submodule path: the commit the repository pins it to
  git ls-files --stage -- "$1" | cut -d' ' -f2
}
expect() { # crate, the build metadata its submodule calls for
  if [ "$(metadata "$1")" != "$2" ]; then
    echo "crates/$1/Cargo.toml: the version ends in +$(metadata "$1"), but its submodule calls for +$2"
    fail=1
  fi
}
commit() { # crate, the constant naming the commit, submodule path
  local named
  named=$(sed -n "s/^pub const $2: &str = \"\(.*\)\";/\1/p" "crates/$1/src/lib.rs")
  if [ "$named" != "$(pinned "$3")" ]; then
    echo "crates/$1/src/lib.rs: $2 is $named, but the submodule is at $(pinned "$3")"
    fail=1
  fi
}
at_tag() { # submodule name: its pinned commit must be the commit of the tag in .gitmodules
  local path url tag commit
  path=$(git config -f .gitmodules "submodule.$1.path")
  url=$(git config -f .gitmodules "submodule.$1.url")
  tag=$(git config -f .gitmodules "submodule.$1.branch")
  # An annotated tag's peeled line (^{}) names its commit, and comes last.
  commit=$(git ls-remote --tags "$url" "refs/tags/$tag" "refs/tags/$tag^{}" | tail -n1 | cut -f1)
  if [ "$commit" != "$(pinned "$path")" ]; then
    echo "$path is at $(pinned "$path"), but $tag is ${commit:-missing}"
    fail=1
  fi
}

commit libdeflate-gdeflate-sys GDEFLATE_COMMIT crates/libdeflate-gdeflate-sys/vendor/libdeflate
commit openpbr-bsdf-src OPENPBR_BSDF_COMMIT crates/openpbr-bsdf-src/vendor/openpbr-bsdf
commit meshoptimizer-nv-sys MESHOPTIMIZER_NV_COMMIT crates/meshoptimizer-nv-sys/vendor/vk_forest_ray_tracing
at_tag VulkanMemoryAllocator
at_tag Vulkan-Headers
at_tag OpenSubdiv
expect vulkan-memory-allocator-sys "$(git config -f .gitmodules submodule.VulkanMemoryAllocator.branch | sed 's/^v//')"
# OpenSubdiv's tags spell 3.8.0 as v3_8_0.
expect opensubdiv-core-sys "$(git config -f .gitmodules submodule.OpenSubdiv.branch | sed 's/^v//; s/_/./g')"

exit "$fail"
