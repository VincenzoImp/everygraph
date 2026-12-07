#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# rustfmt over the workspace and every crate outside it that CI formats: the lint job and
# tools/gate.sh run this one list.
#
#   tools/check_fmt.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all --check
for dir in tools/wasm-toy tools/wasm-codec bench/references/eg-driver bench/references/cost-line \
  tools/canary/tsan tools/fuzz-harness crates/everygraph-format/fuzz crates/everygraph-ingest/fuzz \
  crates/everygraph-engine/fuzz; do
  cargo fmt --manifest-path "$dir/Cargo.toml" --check
done
rustfmt --edition 2024 --check tools/canary/portability/*.rs
