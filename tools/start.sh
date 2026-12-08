#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Starts a worker on one issue, only when its pieces are free: one open code pull request
# per crate, one owner at a time for each lock of tools/locks.txt.
#
#   tools/start.sh N --crates A,B --locks X,Y [--worktree PATH]
#   tools/start.sh --list               what is held, and by whom
#   tools/start.sh --release BRANCH     remove the record of BRANCH (tools/merge.sh does
#                                       this after a merge)
#
# N is the GitHub number of an issue of plan/published.json. The worktree (default
# wt-<branch> in $EVERYGRAPH_SCRATCH, by default the `scratch` beside $EVERYGRAPH_DATA)
# gets a new branch named after the issue file, from origin/dev. The record is
# <common git dir>/everygraph-starts/<branch>, never committed. Refused when a started
# issue or an open pull request holds one of the crates or locks. An open pull request
# holds the crates its diff touches (crates/<name>/), and the locks of its record, or
# without a record those whose paths its diff touches.
# The last line is `start: BRANCH at PATH` or `start: refused ...`.
set -euo pipefail
cd "$(dirname "$0")/.."

usage() { echo "usage: tools/start.sh N --crates A,B --locks X,Y [--worktree PATH] | --list | --release BRANCH" >&2; exit 2; }
common=$(git rev-parse --path-format=absolute --git-common-dir)
records=$common/everygraph-starts
mkdir -p "$records"
exec 9>>"$common/everygraph-starts.lock"
flock -w 60 9 || { echo "start: busy"; exit 75; }

declare -A lockpaths
while read -r name paths; do
  case $name in '' | '#'*) continue ;; esac
  lockpaths[$name]=$paths
done <tools/locks.txt

field() { sed -n "s/^$2 //p" "$1"; }  # field RECORD KEY

# The locks whose paths the diff of pull request $1 touches; $2 holds its file names.
pr_locks() {
  local lock pat file patch="" out=()
  for lock in "${!lockpaths[@]}"; do
    for pat in ${lockpaths[$lock]}; do
      local word=""
      if [[ $pat == *:* ]]; then word=${pat#*:}; pat=${pat%%:*}; fi
      [[ $pat == */ ]] && pat+="*"
      for file in $2; do
        # shellcheck disable=SC2053  # $pat is a glob
        [[ $file == $pat ]] || continue
        if [ -n "$word" ]; then
          [ -n "$patch" ] || patch=$(gh pr diff "$1")
          awk -v f="$file" -v w="$word" '
            /^diff --git / { on = ($NF == "b/" f) }
            on && /^[-+][^-+]/ && index($0, w) { found = 1 }
            END { exit !found }' <<<"$patch" || continue
        fi
        out+=("$lock"); continue 3
      done
    done
  done
  [ ${#out[@]} = 0 ] || printf '%s\n' "${out[@]}" | sort | tr '\n' ' '
}

# Every holder: one line each of `LABEL|CRATES|LOCKS`.
holders() {
  local -A seen
  local n branch r names crates locks
  while read -r n branch; do
    [ -n "$n" ] || continue
    names=$(gh pr diff "$n" --name-only)
    crates=$(sed -n 's|^crates/\([^/]*\)/.*|\1|p' <<<"$names" | sort -u | tr '\n' ' ')
    r=$records/$branch
    if [ -f "$r" ]; then
      seen[$branch]=1
      crates=$(tr ' ' '\n' <<<"$crates $(field "$r" crates)" | sed '/^$/d' | sort -u | tr '\n' ' ')
      locks=$(field "$r" locks)
      echo "PR #$n $branch (started #$(field "$r" issue))|$crates|$locks"
    else
      echo "PR #$n $branch|$crates|$(pr_locks "$n" "$names")"
    fi
  done < <(gh pr list --state open -L 200 --json number,headRefName -q '.[] | "\(.number) \(.headRefName)"')
  for r in "$records"/*; do
    [ -f "$r" ] || continue
    branch=${r##*/}
    [ -z "${seen[$branch]:-}" ] || continue
    echo "#$(field "$r" issue) $branch (started)|$(field "$r" crates)|$(field "$r" locks)"
  done
}

case ${1:-} in
  --list)
    [ $# = 1 ] || usage
    holders | while IFS='|' read -r who crates locks; do
      read -ra c <<<"$crates"; read -ra l <<<"$locks"
      echo "$who: crates ${c[*]:-none}; locks ${l[*]:-none}"
    done
    exit 0 ;;
  --release)
    [ $# = 2 ] || usage
    if [ -f "$records/$2" ]; then rm -f "$records/$2"; echo "start: released $2"; fi
    exit 0 ;;
esac

[[ ${1:-} =~ ^[0-9]+$ ]] || usage
issue=$1; shift
crates="" locks="" wt=""
while [ $# -gt 0 ]; do
  [ $# -ge 2 ] || usage
  case $1 in
    --crates) crates=${2//,/ } ;;
    --locks) locks=${2//,/ } ;;
    --worktree) wt=$2 ;;
    *) usage ;;
  esac
  shift 2
done

git fetch -q origin dev
branch=$(git show origin/dev:plan/published.json |
  jq -r --argjson n "$issue" 'to_entries[] | select(.value == $n) | .key')
[ -n "$branch" ] || { echo "start: refused: #$issue is not in plan/published.json"; exit 2; }
for c in $crates; do
  git cat-file -e "origin/dev:crates/$c" 2>/dev/null || { echo "start: refused: no crate $c"; exit 2; }
done
for l in $locks; do
  [ -n "${lockpaths[$l]:-}" ] || { echo "start: refused: no lock $l (tools/locks.txt)"; exit 2; }
done
[ ! -e "$records/$branch" ] || { echo "start: refused: $branch is already started"; exit 1; }

conflicts=()
while IFS='|' read -r who held_crates held_locks; do
  for c in $crates; do [[ " $held_crates " != *" $c "* ]] || conflicts+=("crate $c by $who"); done
  for l in $locks; do [[ " $held_locks " != *" $l "* ]] || conflicts+=("lock $l by $who"); done
done < <(holders)
if [ ${#conflicts[@]} -gt 0 ]; then
  printf '%s\n' "${conflicts[@]/#/held: }" >&2
  echo "start: refused: ${#conflicts[@]} held (tools/start.sh --list)"; exit 1
fi

if [ -z "$wt" ]; then
  scratch=${EVERYGRAPH_SCRATCH:-$(dirname "${EVERYGRAPH_DATA:?set EVERYGRAPH_SCRATCH or EVERYGRAPH_DATA}")/scratch}
  wt=$scratch/wt-$branch
fi
git worktree add -q -b "$branch" "$wt" origin/dev
printf 'issue %s\ncrates %s\nlocks %s\nworktree %s\n' "$issue" "$crates" "$locks" "$wt" >"$records/$branch"
echo "start: $branch at $wt"
