#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The double-build check of a release (issue #441): two clean builds of the command line
# and of the Python wheel must give the same bytes. Run each build in a clean checkout at
# the same path, as a verifier rebuilding a release would; a different path ends up in
# the binary (paths of dependency sources in panic messages).
#
#   tools/check_reproducible.sh build OUT      a clean release build; artifacts into OUT
#   tools/check_reproducible.sh compare A B    the artifacts of two builds, byte for byte
#
# The build uses a fresh target directory ($CARGO_TARGET_DIR, default target/repro),
# which it deletes first, and no compiler wrapper: a cache hit would hide a difference.
# SOURCE_DATE_EPOCH is the time of the last commit, so the wheel's timestamps are fixed.
set -euo pipefail
cd "$(dirname "$0")/.."

build() {
  local out=$1
  export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target/repro}
  export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}
  unset RUSTC_WRAPPER CARGO_BUILD_RUSTC_WRAPPER
  rm -rf "$CARGO_TARGET_DIR" "$out"
  mkdir -p "$out"
  cargo build --release --locked -p everygraph-cli
  cp "$CARGO_TARGET_DIR/release/everygraph" "$out/"
  uvx --from maturin==1.16.0 maturin build --release --locked -q \
    -m crates/everygraph-py/Cargo.toml -o "$out"
  rustc --version > "$out/toolchain.txt"
  (cd "$out" && sha256sum everygraph ./*.whl)
}

compare() {
  local a=$1 b=$2 status=0
  diff "$a/toolchain.txt" "$b/toolchain.txt" || { echo "FAILED: the two builds used different compilers" >&2; exit 1; }
  for f in everygraph "$(cd "$a" && ls ./*.whl)"; do
    if cmp -s "$a/$f" "$b/$f"; then
      echo "same: $f $(sha256sum < "$a/$f" | cut -d' ' -f1)"
    else
      echo "FAILED: $f differs between the two builds; diffoscope $a/$f $b/$f shows where" >&2
      status=1
    fi
  done
  return $status
}

case ${1:-} in
  build) build "${2:?output directory}" ;;
  compare) compare "${2:?first build}" "${3:?second build}" ;;
  *) echo "usage: $0 build OUT | compare A B" >&2; exit 2 ;;
esac
