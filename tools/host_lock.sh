# shellcheck shell=bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The host's lock for the heavy test runs, sourced by tools/gate.sh (its test steps) and
# tools/mutants.sh (a whole run): runs at once queue instead of each taking every core.
# The lock is a flock(1) on $EVERYGRAPH_GATE_LOCK, by default everygraph-gate.lock in
# $XDG_RUNTIME_DIR (else in the common git directory). A run waits for it at most
# $EVERYGRAPH_GATE_LOCK_WAIT seconds (default 10800), says that it waits and for how long.
# Its holder writes who it is into the file.

host_lock=${EVERYGRAPH_GATE_LOCK:-${XDG_RUNTIME_DIR:-$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --path-format=absolute --git-common-dir)}/everygraph-gate.lock}

# take_host_lock PREFIX HOLDER: takes the lock on descriptor 8; status 1 when it stays
# taken. Messages start with PREFIX; the file then says "held by pid P, HOLDER in DIR".
take_host_lock() {
  local t0=$SECONDS
  exec 8>>"$host_lock"
  if ! flock -n 8; then
    echo "$1 waits for the host's test lock $host_lock ($(cat "$host_lock" 2>/dev/null))" >&2
    if ! flock -w "${EVERYGRAPH_GATE_LOCK_WAIT:-10800}" 8; then
      exec 8>&-
      echo "$1: the host's test lock is still taken after $((SECONDS - t0)) s" >&2
      return 1
    fi
    echo "$1 waited $((SECONDS - t0)) s for the host's test lock" >&2
  fi
  echo "held by pid $$, $2 in $PWD, since $(date +%T)" >"$host_lock"
}
