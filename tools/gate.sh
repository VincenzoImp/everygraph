#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The local gate: the Linux x86_64 checks of CI's `ci-ok`, in one list.
#
#   tools/gate.sh fast        fmt, the commands of the lint job, the Windows-target clippy,
#                             the nested crates: before every push (tools/hooks/pre-push)
#   tools/gate.sh full [--miri] [--oracle]
#                             every Linux x86_64 check of `ci-ok` and of docs.yml: once
#                             before a pull request opens; tools/merge.sh runs it on the
#                             merge result
#   tools/gate.sh list        the steps, one `TIER JOB NAME COMMAND` per line
#
# Each step names the ci.yml jobs it runs locally; tools/check_gate_coverage.py, a step of
# `full`, fails when a Linux job of `ci-ok` has no step here. `--miri` adds the jobs
# sanitizers and miri-core, `--oracle` the job oracle. GitHub alone runs macOS, Windows,
# Linux aarch64 and the no-OOM nightly sizes. Run `full` under a hard memory limit:
#
#   systemd-run --user --scope -p MemoryMax=16G -p MemorySwapMax=0 tools/gate.sh full
#
# A green `full` run on a work tree with no change against HEAD records its tree with
# tools/green_tree.sh; tools/merge.sh then skips the gate on that tree.
#
# The log is $EVERYGRAPH_GATE_LOG, or a new file under $TMPDIR. The last line is
#   gate: green|red MODE COMMIT [failed=A,B] [skipped=C] log=PATH
set -euo pipefail
cd "$(dirname "$0")/.."

usage() { echo "usage: tools/gate.sh fast | full [--miri] [--oracle] | list" >&2; exit 2; }
mode=${1:-}; [ $# -gt 0 ] && shift
case $mode in fast | full | list) ;; *) usage ;; esac
miri=0 oracle=0
for a in "$@"; do
  case $a in --miri) miri=1 ;; --oracle) oracle=1 ;; *) usage ;; esac
done

# A condition of a step: status 0 and no output runs it. A reason on the output skips it
# and lists it as skipped; a failure with no output leaves it out as not needed.
i686_libc() {
  [ "$(gcc -m32 -print-file-name=crtn.o 2>/dev/null)" != crtn.o ] ||
    echo "no 32-bit C runtime (gcc-multilib)"
}
msrv_differs() { [ "$(rustc +1.100 -V)" != "$(rustc -V)" ]; }

pass=0 failed=() skipped=()
# A green `full` run on a clean work tree is recorded for tools/merge.sh.
tree=""
[ "$mode" != full ] || tree=$(tools/green_tree.sh tree)
if [ "$mode" != list ]; then
  log=${EVERYGRAPH_GATE_LOG:-$(mktemp "${TMPDIR:-/tmp}/gate.XXXXXX")}
  mkdir -p "$(dirname "$log")"; : >"$log"
  out=$log.step
  trap 'rm -f "$out"' EXIT
fi

# s TIER JOB[,JOB] NAME [if:CONDITION] COMMAND...
s() {
  local tier=$1 job=$2 name=$3 cond="" why t0; shift 3
  if [[ $1 == if:* ]]; then cond=${1#if:}; shift; fi
  if [ "$mode" = list ]; then printf '%s %s %s' "$tier" "$job" "$name"; printf ' %q' "$@"; echo; return; fi
  case $tier in
    fast) ;; full) [ "$mode" = full ] || return 0 ;;
    miri) [ $miri = 1 ] || return 0 ;; oracle) [ $oracle = 1 ] || return 0 ;;
  esac
  if [ -n "$cond" ]; then
    local run=1; why=$($cond) || run=0
    if [ -n "$why" ]; then skipped+=("$name"); echo "[gate] $name skipped: $why" >&2; return 0; fi
    [ $run = 1 ] || return 0
  fi
  t0=$SECONDS
  if "$@" </dev/null >"$out" 2>&1; then
    pass=$((pass + 1)); echo "[gate] $name ok ($((SECONDS - t0)) s)" >&2
  else
    failed+=("$name"); echo "[gate] $name FAILED ($((SECONDS - t0)) s): $*" >&2
    tail -n 40 "$out" | sed 's/^/    /' >&2
  fi
  { echo "=== $name: $*"; cat "$out"; } >>"$log"
}

nightly=$(cat tools/nightly-toolchain)
tree_borrows="-Zmiri-tree-borrows -Zmiri-ignore-leaks"

s fast lint fmt tools/check_fmt.sh
s fast lint clippy cargo clippy --workspace --all-targets --locked -- -D warnings
s fast lint clippy-core-nodefault cargo clippy -p everygraph-core --no-default-features --all-targets --locked -- -D warnings
s fast lint clippy-core-i686 cargo clippy -p everygraph-core --target i686-unknown-linux-gnu --all-targets --locked -- -D warnings
s fast lint clippy-core-i686-nodefault cargo clippy -p everygraph-core --target i686-unknown-linux-gnu --no-default-features --all-targets --locked -- -D warnings
s fast lint clippy-format-i686 cargo clippy -p everygraph-format --target i686-unknown-linux-gnu --all-targets --locked -- -D warnings
s fast lint clippy-kernels-i686 cargo clippy -p everygraph-kernels --target i686-unknown-linux-gnu --all-targets --locked -- -D warnings
s fast lint clippy-engine-i686 cargo clippy -p everygraph-engine --target i686-unknown-linux-gnu --all-targets --locked -- -D warnings
s fast lint portability python3 tools/check_core_portability.py
s fast lint numerics-lint python3 tools/numerics_lint.py --check
s fast lint deny cargo deny --locked check
s fast lint machete cargo machete crates tools bench/references
s fast lint doc env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
# The lint job's check that the nested lock files are current: check_nested_crates.sh
# builds each of them with --locked.
s fast nested nested-crates tools/check_nested_crates.sh
s fast platforms clippy-windows cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu --exclude everygraph-bench --locked -- -D warnings

s full gate gate-coverage python3 tools/check_gate_coverage.py
s full gate merge-test tools/test_merge.sh
s full gate start-test tools/test_start.sh
s full docs docs-adrs python3 docs/tools/check_adrs.py
s full docs docs-drift python3 docs/tools/check_drift.py
s full docs docs-drift-tests python3 docs/tools/test_check_drift.py
s full docs docs-api-sketch python3 docs/tools/check_api_sketch.py
s full docs docs-graph-semantics python3 docs/tools/check_graph_semantics.py
s full docs docs-transcripts python3 docs/tools/check_transcripts.py docs/ux-contract.md
s full docs docs-schemas uv run -q --no-project --with jsonschema==4.26.0 python3 docs/tools/check_schemas.py docs/ux-contract.md docs/api-sketch.md
s full docs plan-publish python3 plan/publish.py VincenzoImp/everygraph --dry-run
s full docs design-build python3 design/system/tools/build.py --check
s full docs design-measure node design/system/tools/measure.mjs
s full docs design-colours python3 design/system/tools/lint_colours.py
s full test,build nextest cargo nextest run --workspace --locked
s full doctests doctest cargo test --workspace --doc --locked
s full doctests test-core-nodefault cargo test -p everygraph-core --no-default-features --locked
s full wasm wasm-core cargo build -p everygraph-core --target wasm32-unknown-unknown --no-default-features --locked
s full wasm wasm-ingest cargo build -p everygraph-ingest --target wasm32-unknown-unknown --locked
s full wasm wasm-crate cargo build -p everygraph-wasm --target wasm32-unknown-unknown --locked
s full wasm clippy-format-wasm cargo clippy -p everygraph-format --target wasm32-unknown-unknown --locked -- -D warnings
s full wasm clippy-format-simd128 env RUSTFLAGS="-C target-feature=+simd128" CARGO_TARGET_DIR=target/wasm-simd128 \
  cargo clippy -p everygraph-format --target wasm32-unknown-unknown --locked -- -D warnings
s full wasm clippy-kernels-wasm cargo clippy -p everygraph-kernels --target wasm32-unknown-unknown --locked -- -D warnings
s full wasm clippy-engine-wasm cargo clippy -p everygraph-engine --target wasm32-unknown-unknown --locked -- -D warnings
s full wasm clippy-community-wasm cargo clippy -p everygraph-community --target wasm32-unknown-unknown --locked -- -D warnings
s full wasm clippy-map-wasm cargo clippy -p everygraph-map --target wasm32-unknown-unknown --locked -- -D warnings
s full wasm clippy-query-wasm cargo clippy -p everygraph-query --target wasm32-unknown-unknown --locked -- -D warnings
s full wasm wasm-toy python3 tools/check_wasm_toy.py
s full wasm wasm-codec python3 tools/check_wasm_codec.py
s full readers container python3 tools/check_container_python.py
s full readers columns-python uv run -q --script tools/check_columns_python.py
s full readers egmap-readers uv run -q --script tools/check_egmap_readers.py
s full readers python-package tools/check_python_package.sh
s full canary canary python3 tools/check_portability_canary.py
s full i686 i686-core if:i686_libc cargo test -p everygraph-core --target i686-unknown-linux-gnu --locked
s full i686 i686-core-nodefault if:i686_libc cargo test -p everygraph-core --target i686-unknown-linux-gnu --no-default-features --locked
s full i686 i686-format if:i686_libc cargo test -p everygraph-format --target i686-unknown-linux-gnu --locked
s full release release cargo build --workspace --release --locked
# While 1.100 is the current stable, the nextest and doctest steps already ran on it.
s full msrv msrv if:msrv_differs cargo +1.100 nextest run --workspace --locked
s full msrv msrv-doctest if:msrv_differs cargo +1.100 test --workspace --doc --locked
s full fuzz-replay fuzz-replay tools/fuzz.sh replay
s full fuzz-release fuzz-compare-format tools/fuzz.sh compare adjacency container columns hierarchy egmap
s full fuzz-release fuzz-compare-ingest tools/fuzz.sh compare text parquet
s full fuzz-release fuzz-readers python3 tools/check_fuzz_readers.py

s miri sanitizers miri-io-allocation cargo "+$nightly" miri test -p everygraph-io --test allocation_failure --locked
s miri sanitizers miri-io-pages-lib cargo "+$nightly" miri test -p everygraph-io --lib --locked pages::
s miri sanitizers miri-io-pages cargo "+$nightly" miri test -p everygraph-io --test pages --locked
s miri sanitizers miri-io-page-blocks cargo "+$nightly" miri test -p everygraph-io --test page_blocks --locked
s miri sanitizers miri-codec-scalar cargo "+$nightly" miri nextest run -p everygraph-format --locked --lib --test adjacency --test adjacency_index -E 'binary(adjacency) | binary(adjacency_index) | test(/^adjacency::/)'
s miri sanitizers miri-codec-ssse3 env RUSTFLAGS="-C target-feature=+ssse3" cargo "+$nightly" miri nextest run -p everygraph-format --locked --test adjacency
s miri sanitizers miri-ingest-heap env MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-disable-isolation -Zmiri-ignore-leaks" cargo "+$nightly" miri nextest run -p everygraph-ingest --test heap_peak --locked
s miri sanitizers miri-fill env MIRIFLAGS="$tree_borrows" cargo "+$nightly" miri nextest run -p everygraph-core --test node_array --locked
s miri sanitizers miri-edge-map env MIRIFLAGS="$tree_borrows" cargo "+$nightly" miri nextest run -p everygraph-kernels --lib --locked -E 'test(/^edge_map::/)'
s miri sanitizers miri-memtest env MIRIFLAGS="$tree_borrows" cargo "+$nightly" miri nextest run -p everygraph-memtest --test counting --test readers --locked
s miri sanitizers kernels-doc-nightly cargo "+$nightly" test -p everygraph-kernels --doc --locked
s miri sanitizers tsan python3 tools/check_tsan.py
s miri miri-core miri-core-nodefault cargo "+$nightly" miri nextest run -p everygraph-core --no-default-features --locked -E 'not test(full_size)'
s miri miri-core miri-core-nodefault-doc cargo "+$nightly" miri test -p everygraph-core --no-default-features --locked --doc
s miri miri-core miri-core-i686 cargo "+$nightly" miri nextest run -p everygraph-core --no-default-features --target i686-unknown-linux-gnu --locked -E 'not test(full_size)'
s miri miri-core miri-core-i686-doc cargo "+$nightly" miri test -p everygraph-core --no-default-features --target i686-unknown-linux-gnu --locked --doc
s miri miri-core miri-core-rayon env MIRIFLAGS="$tree_borrows" cargo "+$nightly" miri nextest run -p everygraph-core --locked -E 'not test(full_size)'
s miri miri-core miri-core-rayon-doc env MIRIFLAGS="$tree_borrows" cargo "+$nightly" miri test -p everygraph-core --locked --doc

s oracle oracle oracle oracle/run-ci.sh

[ "$mode" = list ] && exit 0
list() { local IFS=,; echo "$*"; }
verdict=green; [ ${#failed[@]} = 0 ] || verdict=red
echo "[gate] $mode: $pass passed, ${#failed[@]} failed, ${#skipped[@]} skipped" >&2
if [ $verdict = green ] && [ -n "$tree" ]; then
  flags=full; [ $miri = 0 ] || flags+=+miri; [ $oracle = 0 ] || flags+=+oracle
  tools/green_tree.sh record "$tree" "$flags"
fi
echo "gate: $verdict $mode $(git rev-parse --short HEAD)${failed[0]:+ failed=$(list "${failed[@]}")}${skipped[0]:+ skipped=$(list "${skipped[@]}")} log=$log"
[ $verdict = green ]
