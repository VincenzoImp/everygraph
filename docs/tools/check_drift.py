#!/usr/bin/env python3
"""Check the drift that the repository sweeps find most often (standard library only).

Checks:
  1. Code under crates/, tools/ and bench/ names no closed issue: a `TODO(#N)` tag, a #N
     in a string literal or an `issues/N` link fails when N is closed and the same line
     names no open issue. Closed issues are those of plan/closed.json (written by
     `plan/board.py sync`) and those that --closes names ("Closes #N" in a pull request).
  2. No open issue under plan/issues/ cites a line number of a file in the repository
     ("l. 85", "lines 3-4", "path.rs:447", "#L12"): line numbers go stale after a
     refactor, so cite the item (function, type, section) instead. A line of code
     outside the repository (a cited paper's code) may keep its number.
  3. The CI table of CONTRIBUTING.md ("## CI") has one row per workflow file under
     .github/workflows/, and each row names an existing file.

A finding that an open pull request fixes, in a file that pull request changes, is listed
in WAITING with the pull request's number. An entry that no longer matches a finding
fails, so the list empties as those pull requests merge.

Usage: python3 docs/tools/check_drift.py [--root REPO] [--closes TEXT]
Exit status 0 when every check passes, 1 otherwise.
"""

import argparse
import json
import pathlib
import re
import subprocess
import sys

# (path, issue number or cited text) -> the open pull request that removes it.
WAITING = {
    ("crates/everygraph-engine/src/run.rs", "169"): 551,
    ("crates/everygraph-kernels/src/edge_map/mod.rs", "169"): 551,
    ("crates/everygraph-kernels/src/edge_map/view.rs", "169"): 551,
    ("crates/everygraph-query/src/views.rs", "169"): 551,
    ("plan/issues/f1-07-planner-v2.md", "l. 32, 396–398"): 546,
    ("plan/issues/f1-08-cli-planner.md", "l. 200–203, 362, 370–383"): 550,
    ("plan/issues/f1-08-cli-planner.md", "l. 21–22"): 550,
    ("plan/issues/f1-08-cli-planner.md", "l. 245–251"): 550,
    ("plan/issues/f1-07-planner-v2.md", "l. 389–448"): 546,
    ("plan/issues/m2-19-allocator-policy.md", "l. 387–414"): 546,
    ("plan/issues/m2-19-allocator-policy.md", "l. 872"): 546,
    ("plan/issues/m2-19-allocator-policy.md", "l. 59–66"): 546,
}

CODE_DIRS = ("crates", "tools", "bench")
CODE_EXT = {".rs", ".py", ".pyi", ".sh", ".toml", ".yml", ".yaml", ".js", ".mjs", ".ts"}
SKIP_DIRS = ("bench/results/",)
TODO_REF = re.compile(r"\b(?:TODO|FIXME)\(#(\d+)\)")
LINK_REF = re.compile(r"\bissues/(\d+)\b")
ISSUE_REF = re.compile(r"(?<![\w/&#])#(\d+)\b")
STRING = re.compile(r'"(?:[^"\\]|\\.)*"' r"|'(?:[^'\\\n]|\\.){2,}'")
CLOSING = re.compile(r"\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s+#(\d+)", re.I)
RANGE = r"\d+(?:\s?[-–]\s?\d+)?(?:,\s?\d+(?:\s?[-–]\s?\d+)?)*"
LINE_CITE = re.compile(rf"\bl\.\s?{RANGE}|\b[Ll]ines?\s{RANGE}|(?<=[\w)])\.[A-Za-z]{{1,5}}:{RANGE}"
                       rf"|#L\d+")
BACKTICK = re.compile(r"`([^`]+)`")
WORKFLOW_ROW = re.compile(r"^\| `([^`]+\.ya?ml)` \|", re.M)


def tracked(root):
    try:
        out = subprocess.run(["git", "-C", str(root), "ls-files"], capture_output=True,
                             text=True, check=True).stdout
        return out.split()
    except (OSError, subprocess.CalledProcessError):
        return [str(p.relative_to(root)) for p in root.rglob("*") if p.is_file()]


def issue_sets(root, closes):
    published = json.loads((root / "plan" / "published.json").read_text())
    closed_file = root / "plan" / "closed.json"
    if not closed_file.exists():
        raise SystemExit("plan/closed.json is missing: run `python3 plan/board.py sync`")
    closed = set(json.loads(closed_file.read_text()))
    closed |= {int(n) for n in CLOSING.findall(closes or "")}
    open_ = {n for n in published.values() if n not in closed}
    return published, closed, open_


def check_code(root, files, closed, open_):
    """Findings as (path, line number, issue number as text, message)."""
    out = []
    for rel in files:
        if not rel.startswith(tuple(d + "/" for d in CODE_DIRS)) or rel.startswith(SKIP_DIRS):
            continue
        if pathlib.PurePath(rel).suffix not in CODE_EXT:
            continue
        try:
            text = (root / rel).read_text(encoding="utf-8")
        except (UnicodeDecodeError, FileNotFoundError):
            continue
        for k, line in enumerate(text.splitlines(), 1):
            refs = set(TODO_REF.findall(line)) | set(LINK_REF.findall(line))
            for s in STRING.findall(line):
                if " " in s:  # prose; a bare "#1" is data
                    refs |= set(ISSUE_REF.findall(s))
            stale = sorted(n for n in refs if int(n) in closed)
            if not stale:
                continue
            named = {int(n) for n in ISSUE_REF.findall(line) + LINK_REF.findall(line)}
            if named & open_:
                continue
            for n in stale:
                out.append((rel, k, n, f"#{n} is closed; name the open issue that holds "
                                       f"the rest, or remove the reference"))
    return out


def check_issue_lines(root, files, published, closed):
    basenames = {pathlib.PurePath(f).name for f in files}
    out = []
    for p in sorted((root / "plan" / "issues").glob("*.md")):
        if published.get(p.stem) in closed:
            continue
        rel = f"plan/issues/{p.name}"
        for k, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
            for m in LINE_CITE.finditer(line):
                before = BACKTICK.findall(line[:m.start()])
                cited = before[-1] if before else ""
                name = pathlib.PurePath(cited.split(":")[0]).name
                if "." in name and " " not in cited and name not in basenames:
                    continue  # a file outside the repository: its lines do not move
                out.append((rel, k, m.group(0).strip(),
                            f"cites a line number ('{m.group(0).strip()}'); "
                            f"cite the item instead"))
    return out


def check_ci_table(root):
    text = (root / "CONTRIBUTING.md").read_text(encoding="utf-8")
    m = re.search(r"^## CI\s*$(.*?)(?=^## |\Z)", text, re.M | re.S)
    rows = WORKFLOW_ROW.findall(m.group(1)) if m else []
    wf = root / ".github" / "workflows"
    files = sorted(p.name for p in wf.glob("*.y*ml"))
    out = []
    for f in files:
        if rows.count(f) != 1:
            out.append(("CONTRIBUTING.md", 0, f, f"the CI table has {rows.count(f)} rows "
                                                 f"for .github/workflows/{f}; it needs one"))
    for r in sorted(set(rows) - set(files)):
        out.append(("CONTRIBUTING.md", 0, r, f"the CI table names {r}, which is not a file "
                                             f"under .github/workflows/"))
    return out


def check(root, closes="", waiting=WAITING):
    files = tracked(root)
    published, closed, open_ = issue_sets(root, closes)
    findings = (check_code(root, files, closed, open_)
                + check_issue_lines(root, files, published, closed)
                + check_ci_table(root))
    errors, used = [], set()
    for path, line, key, msg in findings:
        if (path, key) in waiting:
            used.add((path, key))
            continue
        errors.append(f"{path}:{line}: {msg}" if line else f"{path}: {msg}")
    for path, key in sorted(waiting.keys() - used):
        errors.append(f"{path}: WAITING lists '{key}' (PR #{waiting[path, key]}), which is "
                      f"no longer found; remove the entry")
    summary = (f"{len(open_)} open and {len(closed)} closed issues, "
               f"{len(used)} findings waiting on open pull requests")
    return errors, summary


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", type=pathlib.Path,
                    default=pathlib.Path(__file__).resolve().parents[2],
                    help="repository root (default: two levels above this script)")
    ap.add_argument("--closes", default="",
                    help="text whose 'Closes #N' issues count as closed (a pull request body)")
    args = ap.parse_args()
    errors, summary = check(args.root.resolve(), args.closes)
    for e in errors:
        print(f"FAIL {e}")
    if errors:
        print(f"{len(errors)} problem(s); checked {summary}")
        return 1
    print(f"OK: {summary}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
