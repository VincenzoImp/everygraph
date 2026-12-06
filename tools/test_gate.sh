#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Tests of the host's test lock of tools/gate.sh, with a fake `cargo` on the PATH and a
# lock file of its own: two gates at once run their nextest step one after the other, the
# second says that it waits and for how long; `fast` takes no lock.
#
#   tools/test_gate.sh
set -euo pipefail
# This test may run inside a gate step; its gates take their own lock file.
unset EVERYGRAPH_GATE_LOCKED
src=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/test-gate.XXXXXX")
pids=()
# shellcheck disable=SC2317  # called by the trap
cleanup() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done; rm -rf "$tmp"; }
trap cleanup EXIT
fails=0
expect() {  # expect NAME WANTED ACTUAL
  if [ "$2" = "$3" ]; then echo "ok: $1"; else echo "FAIL: $1: wanted [$2], got [$3]"; fails=$((fails + 1)); fi
}
# Waits, at most 60 s, until the file $1 holds the line pattern $2.
await() {
  local _
  for _ in $(seq 600); do grep -q "$2" "$1" 2>/dev/null && return 0; sleep 0.1; done
  echo "FAIL: no [$2] in $1 after 60 s"; cat "$1" 2>/dev/null; exit 1
}

# The fake test step: says it started, waits for its release file (60 s at most), ends.
mkdir -p "$tmp/bin"
cat >"$tmp/bin/cargo" <<EOF
#!/bin/sh
echo "start \$FAKE" >>"$tmp/steps"
for _ in \$(seq 600); do [ -e "$tmp/release-\$FAKE" ] && break; sleep 0.1; done
echo "end \$FAKE" >>"$tmp/steps"
EOF
cp "$tmp/bin/cargo" "$tmp/bin/rustfmt"
chmod +x "$tmp/bin/cargo" "$tmp/bin/rustfmt"
export PATH=$tmp/bin:$PATH EVERYGRAPH_GATE_LOCK=$tmp/gate.lock
: >"$tmp/steps"
gate() {  # gate ID ARGS...: tools/gate.sh ARGS... with its stderr in $tmp/err-ID
  local id=$1; shift
  FAKE=$id EVERYGRAPH_GATE_LOG=$tmp/log-$id "$src/tools/gate.sh" "$@" 2>"$tmp/err-$id" | tail -n 1 |
    sed 's/ log=.*//; s/ [0-9a-f]\{7,\}//'
}

gate a full --only nextest >"$tmp/out-a" & pids+=($!)
await "$tmp/steps" "start a"
gate b full --only nextest >"$tmp/out-b" & pids+=($!)
await "$tmp/err-b" "waits for the host's test lock"
expect "the second gate waits while the first runs its test step" "start a" "$(cat "$tmp/steps")"
expect "the waiting gate names the holder" 1 \
  "$(grep -c "held by pid [0-9]*, step nextest of the gate in $src" "$tmp/err-b")"
touch "$tmp/release-a" "$tmp/release-b"
wait "${pids[@]}"; pids=()
expect "the test steps ran one after the other" "start a,end a,start b,end b" \
  "$(paste -sd, "$tmp/steps")"
expect "both gates are green" "gate: green full,gate: green full" \
  "$(cat "$tmp/out-a" "$tmp/out-b" | paste -sd,)"
expect "the second gate says how long it waited" 1 \
  "$(grep -c "nextest waited [0-9]* s for the host's test lock" "$tmp/err-b")"
expect "the first gate did not wait" 0 "$(grep -c wait "$tmp/err-a" || true)"

# While another holds the lock: `fast` runs without it; a test step gives up after
# $EVERYGRAPH_GATE_LOCK_WAIT seconds.
: >"$tmp/steps"
touch "$tmp/release-c" "$tmp/release-d"
exec 7>>"$tmp/gate.lock"
flock -n 7
expect "fast takes no lock" "gate: green fast" \
  "$(EVERYGRAPH_GATE_LOCK_WAIT=0 gate c fast --only fmt)"
expect "a test step fails when the lock stays taken" "gate: red full failed=nextest" \
  "$(EVERYGRAPH_GATE_LOCK_WAIT=1 gate d full --only nextest || true)"
expect "and does not run" 0 "$(grep -c "start d" "$tmp/steps" || true)"
exec 7>&-

if [ $fails = 0 ]; then echo "test_gate: all passed"; else echo "test_gate: $fails failed"; exit 1; fi
