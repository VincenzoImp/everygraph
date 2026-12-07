#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Tests of tools/gate.sh with a fake `cargo` on the PATH and a lock file of its own. The
# host's test lock: two gates at once run their nextest step one after the other, the
# second says that it waits and for how long; `fast` takes no lock. The lanes: steps of
# two lanes run at once, and the messages, the log, the failed and the skipped lists keep
# the order of the list, also when two steps fail at once.
#
#   tools/test_gate.sh
set -euo pipefail
# This test may run inside a gate step; its gates take their own lock file and logs.
unset EVERYGRAPH_GATE_LOCKED EVERYGRAPH_GATE_LOG EVERYGRAPH_GATE_LOGS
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
: >"$tmp/steps"
EVERYGRAPH_GATE_LOCK_WAIT=1 "$src/tools/mutants.sh" crate x >/dev/null 2>"$tmp/err-m" && status=0 || status=$?
expect "tools/mutants.sh takes the same lock, says that it waits, and gives up" \
  "75 1 1 0" "$status $(grep -c "^\[mutants\] crate waits for the host's test lock $tmp/gate.lock" "$tmp/err-m") \
$(grep -c "^\[mutants\] crate: the host's test lock is still taken after" "$tmp/err-m") \
$(grep -c "start" "$tmp/steps" || true)"
exec 7>&-

# Without $EVERYGRAPH_GATE_LOG, the log is a new file of $EVERYGRAPH_GATE_LOGS, which keeps
# the last 20.
mkdir "$tmp/logs"
for i in $(seq 25); do touch -d "-$i hours" "$tmp/logs/old-$i.log"; done
out=$(FAKE=c EVERYGRAPH_GATE_LOGS=$tmp/logs "$src/tools/gate.sh" fast --only fmt 2>/dev/null | tail -n 1)
expect "the new log is in the directory" "$tmp/logs" "$(dirname "${out##* log=}")"
expect "which keeps the last 20" "20 old-19.log" \
  "$(find "$tmp/logs" -name '*.log' | wc -l) $(find "$tmp/logs" -name 'old-*.log' -printf '%f\n' | sort -t- -k2 -n | tail -n 1)"

# The lanes. clippy-windows (lane platforms) ends only once clippy (lane lint) has started,
# and clippy only once clippy-windows has ended (60 s at most each): clippy ends last but
# comes first in the list. deny comes after clippy in lane lint; the fake gcc has no
# 32-bit C runtime, so i686-core is skipped. The fake cargo fails when its step is in $FAIL.
mkdir -p "$tmp/lanes"
cat >"$tmp/lanes/cargo" <<EOF
#!/bin/sh
case "\$*" in *windows*) k=clippy-windows ;; *--manifest-path*) k=nested ;; clippy*) k=clippy ;; *) k=\$1 ;; esac
echo "start \$k" >>"$tmp/steps"
case \$k in clippy) after="end clippy-windows" ;; clippy-windows) after="start clippy" ;; *) after="" ;; esac
if [ -n "\$after" ]; then
  for _ in \$(seq 600); do grep -qx "\$after" "$tmp/steps" && break; sleep 0.1; done
fi
echo "end \$k" >>"$tmp/steps"
case " \$FAIL " in *" \$k "*) echo "\$k fails"; exit 1 ;; esac
EOF
printf '#!/bin/sh\necho crtn.o\n' >"$tmp/lanes/gcc"
chmod +x "$tmp/lanes/cargo" "$tmp/lanes/gcc"
lanes() {  # lanes ID FAIL: four steps of three lanes, the steps in FAIL failing
  : >"$tmp/steps"
  PATH=$tmp/lanes:$PATH FAIL=$2 gate "$1" full --only clippy,deny,clippy-windows,i686-core || true
}
messages() { grep -oE '^\[gate\] [a-z0-9-]+ (ok|FAILED|skipped)' "$tmp/err-$1" | cut -d' ' -f2,3 | paste -sd,; }
expect "a green run with a skipped step" "gate: green full skipped=i686-core" "$(lanes e "")"
expect "the steps of two lanes run at once" "start clippy,start clippy-windows" \
  "$(grep -v deny "$tmp/steps" | head -n 2 | sort | paste -sd,)"
expect "the messages keep the order of the list" "clippy ok,deny ok,clippy-windows ok,i686-core skipped" \
  "$(messages e)"
expect "the log keeps the order of the list" "clippy,deny,clippy-windows" \
  "$(grep -oE '^=== [a-z0-9-]+' "$tmp/log-e" | cut -c5- | paste -sd,)"
expect "a failed step is named" "gate: red full failed=clippy-windows skipped=i686-core" \
  "$(lanes f clippy-windows)"
expect "with its output" 1 "$(grep -c '^    clippy-windows fails$' "$tmp/err-f")"
expect "two steps that fail at once are both named, in the order of the list" \
  "gate: red full failed=clippy,clippy-windows skipped=i686-core" "$(lanes g "clippy clippy-windows")"
expect "a lane goes on after its failed step" "clippy FAILED,deny ok,clippy-windows FAILED,i686-core skipped" \
  "$(messages g)"
expect "the count" 1 "$(grep -c '^\[gate\] full: 1 passed, 2 failed, 1 skipped$' "$tmp/err-g")"
: >"$tmp/steps"
PATH=$tmp/lanes:$PATH gate h merge --only deny,nextest,release >/dev/null
expect "merge runs the steps of fast and merge, not those of full" "deny ok,nextest ok" "$(messages h)"
PATH=$tmp/lanes:$PATH gate i full --only miri-io-allocation >/dev/null
expect "--only runs a step of --miri without the flag" "miri-io-allocation ok" "$(messages i)"
PATH=$tmp/lanes:$PATH gate j full --only nested,deny >/dev/null
expect "--only takes a job's name for its steps" "deny ok,nested-crates ok" "$(messages j)"

if [ $fails = 0 ]; then echo "test_gate: all passed"; else echo "test_gate: $fails failed"; exit 1; fi
