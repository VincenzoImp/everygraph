#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Moves the branch `stable` to the newest commit of main whose ci.yml push run passed:
# fast-forward only, never forced. tools/merge.sh runs it first; nothing else pushes to
# `stable` (tools/hooks/pre-push refuses a push to it without EVERYGRAPH_PROMOTE=1).
#
#   tools/promote.sh [--dry-run]
#
# The last line is `promote: stable at SHA`, `promote: stable SHA -> SHA` (or `would move`
# in a dry run), `promote: no stable branch` or `promote: refused ...`.
set -euo pipefail
cd "$(dirname "$0")/.."
dry=0
case ${1:-} in --dry-run) dry=1 ;; "") ;; *) echo "usage: tools/promote.sh [--dry-run]" >&2; exit 2 ;; esac

git fetch -q origin main
rc=0; git ls-remote -q --exit-code origin refs/heads/stable >/dev/null || rc=$?
if [ $rc = 2 ]; then echo "promote: no stable branch"; exit 0; fi
[ $rc = 0 ] || { echo "promote: refused: git ls-remote failed"; exit 1; }
git fetch -q origin stable
stable=$(git rev-parse FETCH_HEAD)
green=$(gh run list --workflow ci.yml --branch main --event push --status success -L 1 \
  --json headSha -q '.[0].headSha // ""')
[ -n "$green" ] || { echo "promote: refused: no successful push run of ci.yml on main"; exit 1; }
git cat-file -e "$green^{commit}" 2>/dev/null || git fetch -q origin "$green"
if ! git merge-base --is-ancestor "$green" origin/main; then
  echo "promote: refused: $green is not on main"; exit 1
fi
if [ "$green" = "$stable" ] || git merge-base --is-ancestor "$green" "$stable"; then
  echo "promote: stable at $stable"; exit 0
fi
if ! git merge-base --is-ancestor "$stable" "$green"; then
  echo "promote: refused: stable $stable is not an ancestor of $green"; exit 1
fi
if [ $dry = 1 ]; then echo "promote: stable would move $stable -> $green"; exit 0; fi
EVERYGRAPH_PROMOTE=1 git push -q origin "$green:refs/heads/stable"
echo "promote: stable $stable -> $green"
