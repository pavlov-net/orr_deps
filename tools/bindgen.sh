#!/usr/bin/env bash
# Runs the pinned bindgen with the flags every crate's bindings share:
#   tools/bindgen.sh HEADER OUTPUT [BINDGEN OPTIONS...] [-- CLANG OPTIONS...]
# Headers are parsed for x86_64 Linux on every host, so the output doesn't depend on the host.
# Needs clang (CLANG, else clang on PATH, else the default LLVM install on Windows). Installs the
# pinned bindgen-cli into target/tools on first use, or set BINDGEN to use another copy of that
# version.
set -euo pipefail

bindgen_version=0.73.2

repo="$(cd "$(dirname "$0")/.." && pwd)"
header="$1"
out="$2"
shift 2

bindgen="${BINDGEN:-}"
if [ -z "$bindgen" ]; then
  bindgen_root="$repo/target/tools/bindgen-cli-$bindgen_version"
  bindgen="$bindgen_root/bin/bindgen"
  if [ ! -x "$bindgen" ] && [ ! -x "$bindgen.exe" ]; then
    cargo install --quiet --locked --root "$bindgen_root" bindgen-cli --version "$bindgen_version"
  fi
fi

clang="${CLANG:-clang}"
if ! command -v "$clang" > /dev/null && [ -x "/c/Program Files/LLVM/bin/clang.exe" ]; then
  clang="/c/Program Files/LLVM/bin/clang.exe"
fi

resource_dir="$("$clang" -print-resource-dir)"

# Bindgen options come first, clang options after `--`.
bindgen_args=()
while [ $# -gt 0 ] && [ "$1" != "--" ]; do
  bindgen_args+=("$1")
  shift
done
[ $# -gt 0 ] && shift

"$bindgen" "$header" \
  --rust-target 1.85 \
  --rust-edition 2024 \
  --use-core \
  --no-layout-tests \
  --no-doc-comments \
  --formatter prettyplease \
  ${bindgen_args[@]+"${bindgen_args[@]}"} \
  -o "$out.tmp" \
  -- \
  --target=x86_64-unknown-linux-gnu -ffreestanding \
  -isystem "$resource_dir/include" \
  "$@"
tr -d '\r' < "$out.tmp" > "$out"
rm "$out.tmp"
echo "bindings in $out"
