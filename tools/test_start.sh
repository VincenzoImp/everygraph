#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Tests of tools/start.sh and its release by tools/merge.sh, in a scratch repository with
# a local origin and a stub `gh`: no network, no GitHub. The stub's open pull requests are
# the lines `N BRANCH DRAFT` of $STUB/prs; the diff of N is $STUB/names-N and $STUB/patch-N.
#
#   tools/test_start.sh
set -euo pipefail
unset EVERYGRAPH_MERGE_LOCKED
src=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/test-start.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fails=0
expect() {  # expect NAME WANTED ACTUAL
  if [ "$2" = "$3" ]; then echo "ok: $1"; else echo "FAIL: $1: wanted [$2], got [$3]"; fails=$((fails + 1)); fi
}

export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.org
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.org
git init -q --bare -b dev "$tmp/origin.git"
git clone -q "$tmp/origin.git" "$tmp/repo" 2>/dev/null
cd "$tmp/repo"
git config user.name test; git config user.email test@example.org
mkdir -p tools plan crates/a crates/b crates/c
cp "$src/tools/start.sh" "$src/tools/locks.txt" "$src/tools/merge.sh" "$src/tools/promote.sh" tools/
echo '{"i-one": 101, "i-two": 102, "i-three": 103, "i-four": 104, "i-five": 105}' >plan/published.json
for c in a b c; do echo "$c" >"crates/$c/lib.rs"; done
git add -A; git commit -q -m base; git push -q origin dev

export STUB=$tmp/stub
mkdir -p "$STUB" "$tmp/bin"
: >"$STUB/prs"
cat >"$tmp/bin/gh" <<'EOF'
#!/bin/sh
case "$1 $2" in
  "pr list") cat "$STUB/prs" ;;
  "pr diff") if [ "${4:-}" = --name-only ]; then cat "$STUB/names-$3"; else cat "$STUB/patch-$3"; fi ;;
  "repo view") echo test ;;
  "api user") echo test ;;
  "pr view") printf '{"author":{"login":"test"},"headRepositoryOwner":{"login":"test"},"isCrossRepository":false,"state":"OPEN","baseRefName":"dev","headRefName":"%s","title":"t","body":""}' \
    "$(awk -v n="$3" '$1 == n { print $2 }' "$STUB/prs")" ;;
  "pr merge") git -C "$EVERYGRAPH_MERGE_WT" push -q origin HEAD:dev ;;
esac
EOF
chmod +x "$tmp/bin/gh"
export PATH=$tmp/bin:$PATH

expect "a free start makes the worktree on a branch named after the issue file" \
  "start: i-one at $tmp/w1 i-one" \
  "$(tools/start.sh 101 --crates a --locks planner --worktree "$tmp/w1") $(git -C "$tmp/w1" branch --show-current)"
expect "a second start on a held crate is refused" "start: refused: 1 held (tools/start.sh --list)" \
  "$(tools/start.sh 102 --crates a,b --worktree "$tmp/w2" 2>/dev/null || true)"
expect "the refused start makes no worktree" no "$([ -e "$tmp/w2" ] && echo yes || echo no)"
expect "the same issue is not started twice" "start: refused: i-one is already started" \
  "$(tools/start.sh 101 --crates c 2>/dev/null || true)"

# An open pull request not started with start.sh: its locks come from the paths of its diff.
pr=7 issue=101  # in variables: docs/tools/check_drift.py reads a literal number sign as an issue
echo "7 other false" >"$STUB/prs"
printf 'crates/b/lib.rs\nCargo.lock\nCargo.toml\n' >"$STUB/names-7"
printf 'diff --git a/Cargo.toml b/Cargo.toml\n--- a/Cargo.toml\n+++ b/Cargo.toml\n-rust-version = "1.99"\n+rust-version = "1.100"\n' >"$STUB/patch-7"
expect "a lock held by an open pull request is refused" "held: lock cargo-lock by PR #$pr other" \
  "$(tools/start.sh 102 --crates c --locks cargo-lock 2>&1 >/dev/null || true)"
expect "--list names each holder" \
  "PR #$pr other [in review]: crates b; locks cargo-lock toolchain|#$issue i-one (started) [building]: crates a; locks planner" \
  "$(tools/start.sh --list | tr '\n' '|' | sed 's/|$//')"
printf 'diff --git a/Cargo.toml b/Cargo.toml\n--- a/Cargo.toml\n+++ b/Cargo.toml\n-version = "1"\n+version = "2"\n' >"$STUB/patch-7"
expect "Cargo.toml without a rust-version line holds no toolchain lock" "PR #$pr other [in review]: crates b; locks cargo-lock" \
  "$(tools/start.sh --list | head -n 1)"

# A crate in review takes one more lane whose paths meet no file of the diff in review.
refused() { tools/start.sh "$@" 2>&1 >/dev/null | head -n 1 || true; }
expect "--paths that meet the diff in review are refused" "held: crate b by PR #$pr other: crates/b/ meets crates/b/lib.rs" \
  "$(refused 104 --crates b --paths crates/b/ --worktree "$tmp/w4")"
expect "a glob meets a file in a directory under it" "held: crate b by PR #$pr other: crates/*.rs meets crates/b/lib.rs" \
  "$(refused 104 --crates b --paths 'crates/*.rs' --worktree "$tmp/w4")"
expect "without --paths a crate in review is refused" "held: crate b by PR #$pr other" \
  "$(refused 104 --crates b --worktree "$tmp/w4")"
expect "a lock stays exclusive with --paths" "held: lock cargo-lock by PR #$pr other" \
  "$(refused 104 --crates c --locks cargo-lock --paths crates/c/x/ --worktree "$tmp/w4")"
echo "7 other true" >"$STUB/prs"
expect "a draft pull request is building: no lane shares its crate" "held: crate b by PR #$pr other, building" \
  "$(refused 104 --crates b --paths crates/b/run/ --worktree "$tmp/w4")"
echo "7 other false" >"$STUB/prs"
expect "--paths that meet no file of the diff in review share the crate" "start: i-four at $tmp/w4" \
  "$(tools/start.sh 104 --crates b --paths crates/b/run/,crates/b/x.rs --worktree "$tmp/w4")"
expect "the record keeps the paths" "crates/b/run/ crates/b/x.rs" \
  "$(sed -n 's/^paths //p' "$(git rev-parse --git-common-dir)/everygraph-starts/i-four")"
expect "a lane that shares a crate is building: no third lane" "held: crate b by #104 i-four (started), building" \
  "$(refused 105 --crates b --paths crates/b/y/ --worktree "$tmp/w5")"
tools/start.sh --release i-four >/dev/null
printf '7 other false\n8 more false\n' >"$STUB/prs"
printf 'crates/b/run/a.rs\n' >"$STUB/names-8"
expect "at most two holders of a crate" "held: crate b by 2 pull requests in review" \
  "$(tools/start.sh 105 --crates b --paths crates/b/y/ --worktree "$tmp/w5" 2>&1 >/dev/null | grep -v meets | head -n 1 || true)"
git worktree remove "$tmp/w4"; git branch -q -D i-four

# The worker's pull request is merged: merge.sh releases its record.
echo change >"$tmp/w1/crates/a/lib.rs"; git -C "$tmp/w1" commit -q -am "change a"
git -C "$tmp/w1" push -q origin "HEAD:refs/pull/9/head"
echo "9 i-one false" >"$STUB/prs"
: >"$STUB/names-9"
export EVERYGRAPH_MERGE_WT=$tmp/mwt EVERYGRAPH_MERGE_GATE=true
expect "merge.sh merges" "merge: merged 9" "$(tools/merge.sh 9 2>/dev/null | tail -n 1)"
: >"$STUB/prs"
expect "a merge releases" "" "$(tools/start.sh --list)"
expect "the crate is free again" "start: i-two at $tmp/w2" "$(tools/start.sh 102 --crates a --worktree "$tmp/w2")"

# Without --worktree: wt-BRANCH in $EVERYGRAPH_SCRATCH, by default the `scratch` beside
# $EVERYGRAPH_DATA; neither set is an error before anything is made.
out=$(env -u EVERYGRAPH_SCRATCH -u EVERYGRAPH_DATA tools/start.sh 103 --crates c 2>&1 || true)
expect "without --worktree or a variable, start stops, says why and makes nothing" "1 no" \
  "$(grep -c 'set EVERYGRAPH_SCRATCH or EVERYGRAPH_DATA' <<<"$out") $(git show-ref -q refs/heads/i-three && echo yes || echo no)"
expect "the scratch beside EVERYGRAPH_DATA" "start: i-three at $tmp/scratch/wt-i-three" \
  "$(env -u EVERYGRAPH_SCRATCH EVERYGRAPH_DATA="$tmp/data" tools/start.sh 103 --crates c)"
tools/start.sh --release i-three >/dev/null
git worktree remove "$tmp/scratch/wt-i-three"; git branch -q -D i-three
expect "EVERYGRAPH_SCRATCH first" "start: i-three at $tmp/s2/wt-i-three" \
  "$(EVERYGRAPH_SCRATCH=$tmp/s2 EVERYGRAPH_DATA="$tmp/data" tools/start.sh 103 --crates c)"

echo "test_start: $fails failed"
[ $fails = 0 ]
