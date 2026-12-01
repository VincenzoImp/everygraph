#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Clippy over the crates outside the workspace that have their own lock file: the
# reference drivers under bench/references/, the programs of the wasm32 checks, the TSan
# canary and the fuzz packages. They build against the product crates of this commit, so
# a change of a product API breaks them; the workspace's checks never compile them. Lab
# prototypes and review experiments keep the lock they were measured with and are left
# out, as in the lint job's lock check.
#
#   tools/check_nested_crates.sh
set -euo pipefail
cd "$(dirname "$0")/.."
# Its clippy findings are not fixed yet; the fuzz jobs of CI build it.
skip=" crates/everygraph-format/fuzz "
target=${CARGO_TARGET_DIR:-target}
find . -name Cargo.lock -not -path ./Cargo.lock -not -path './lab/*' \
  -not -path './docs/research/*' -not -path '*/target/*' | sort | while read -r lock; do
  dir=$(dirname "${lock#./}")
  if [[ $skip == *" $dir "* ]]; then
    echo "skipped: $dir"
    continue
  fi
  # A fuzz package compiles with `--cfg fuzzing`, as `cargo fuzz` builds it.
  flags="" sub=nested
  if [[ $dir == */fuzz ]]; then flags="--cfg fuzzing" sub=nested-fuzzing; fi
  echo "clippy: $dir"
  RUSTFLAGS=$flags CARGO_TARGET_DIR=$target/$sub \
    cargo clippy --manifest-path "$dir/Cargo.toml" --all-targets --locked -- -D warnings
done
