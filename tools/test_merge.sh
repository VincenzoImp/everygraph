#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Tests of tools/merge.sh, tools/promote.sh and tools/hooks/pre-push, in a scratch
# repository with a local origin: no network, no GitHub. The gate is a stub that fails
# when the merge result has the file `marker/bad`; a red batch must be halved down to
# the pull request that adds it.
#
#   tools/test_merge.sh
set -euo pipefail
# The scratch repository has its own lock: this test may run inside tools/merge.sh's gate.
unset EVERYGRAPH_MERGE_LOCKED
src=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/test-merge.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
fails=0
expect() {  # expect NAME WANTED ACTUAL
  if [ "$2" = "$3" ]; then echo "ok: $1"; else echo "FAIL: $1: wanted [$2], got [$3]"; fails=$((fails + 1)); fi
}
last() { tail -n 1 | sed 's/ log=[^ ]*//g'; }

export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.org
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.org
git init -q --bare -b main "$tmp/origin.git"
git clone -q "$tmp/origin.git" "$tmp/repo" 2>/dev/null
cd "$tmp/repo"
git config user.name test; git config user.email test@example.org
mkdir -p tools/hooks
cp "$src/tools/merge.sh" "$src/tools/promote.sh" tools/
cp "$src/tools/hooks/pre-push" tools/hooks/
printf 'one\ntwo\n' >base.txt
git add -A; git commit -q -m base; git push -q origin main
for b in a b bad d; do
  git switch -q -c "$b" main; mkdir -p marker; echo "$b" >"marker/$b"
  git add -A; git commit -q -m "add $b"
done
for b in e f; do
  git switch -q -c "$b" main; printf 'one\n%s\n' "$b" >base.txt; git commit -q -am "edit $b"
done
git switch -q main

runs=$tmp/gate-runs
: >"$runs"
cat >"$tmp/gate" <<EOF
#!/bin/sh
echo run >>"$runs"
test ! -e marker/bad
EOF
chmod +x "$tmp/gate"
export EVERYGRAPH_MERGE_WT=$tmp/wt EVERYGRAPH_MERGE_GATE=$tmp/gate

out=$(tools/merge.sh --dry-run --head a b bad d 2>/dev/null || true)
expect "a red batch is halved down to the pull request that breaks it" \
  "merge: tested a b d red bad" "$(last <<<"$out")"
expect "the gate runs on a b bad d, a b, a b bad d, a b bad, a b d" 5 "$(wc -l <"$runs")"
expect "the merge worktree is left reset to origin/main" \
  "$(git rev-parse origin/main) 0" \
  "$(git -C "$tmp/wt" rev-parse HEAD) $(git -C "$tmp/wt" status --porcelain | wc -l)"

: >"$runs"
out=$(tools/merge.sh --dry-run --head e f 2>/dev/null || true)
expect "a pull request that does not apply is left out" "merge: tested e conflict f" "$(last <<<"$out")"
expect "one gate run when the batch is green" 1 "$(wc -l <"$runs")"

out=$(flock "$(git rev-parse --git-common-dir)/everygraph-merge.lock" tools/merge.sh --dry-run --head a 2>/dev/null || true)
expect "a second run is refused while one holds the lock" "merge: busy" "$out"
out=$(tools/merge.sh --lock -- tools/merge.sh --dry-run --head a 2>/dev/null || true)
expect "merge.sh under its own lock is refused, not deadlocked" \
  "merge: refused: already under the merge lock (a nested lock deadlocks)" "$out"
out=$(tools/merge.sh --dry-run 12 --head a 2>&1 || true)
expect "numbers and --head do not mix" "usage:" "${out%% *}"

# promote.sh, with a stub `gh` whose push run of main passed at $GREEN.
mkdir "$tmp/bin"
cat >"$tmp/bin/gh" <<'STUB'
#!/bin/sh
echo "$GREEN"
STUB
chmod +x "$tmp/bin/gh"
export PATH=$tmp/bin:$PATH
git config core.hooksPath tools/hooks
first=$(git rev-parse main)
echo 3 >>base.txt; git commit -q -am three; git push -q --no-verify origin main
expect "no stable branch: promote says so" "promote: no stable branch" "$(GREEN=$first tools/promote.sh)"
git push -q --no-verify origin "$first:refs/heads/stable"
out=$(git push -q origin main:stable 2>&1 | head -n 1 || true)
expect "the pre-push hook refuses a push to stable" "pre-push: only tools/promote.sh pushes to stable" "$out"
expect "a dry run says where stable would move" "promote: stable would move $first -> $(git rev-parse main)" \
  "$(GREEN=$(git rev-parse main) tools/promote.sh --dry-run)"
expect "promote moves stable to the green commit" "promote: stable $first -> $(git rev-parse main)" \
  "$(GREEN=$(git rev-parse main) tools/promote.sh)"
expect "an older green commit leaves stable" "promote: stable at $(git rev-parse main)" \
  "$(GREEN=$first tools/promote.sh)"
git switch -q -c side "$first"; echo side >side.txt; git add side.txt; git commit -q -m side
git push -q --no-verify origin side
git -C "$tmp/origin.git" update-ref refs/heads/stable "$(git rev-parse side)"
git switch -q main
expect "stable off the line of main is refused, never forced" \
  "promote: refused: stable $(git rev-parse side) is not an ancestor of $(git rev-parse main)" \
  "$(GREEN=$(git rev-parse main) tools/promote.sh || true)"

echo "test_merge: $fails failed"
[ $fails = 0 ]
