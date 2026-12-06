#!/usr/bin/env python3
"""Check the drift that the repository sweeps find most often (standard library only).

Checks:
  1. Code under crates/, tools/ and bench/ names no closed issue: a `TODO(#N)` tag, a #N
     in a string literal or an `issues/N` link fails when N is closed and the same line
     names no open issue. Closed issues are those GitHub lists as closed (`gh`) and
     those that --closes names ("Closes #N" in a pull request).
  2. No open issue under plan/issues/ cites a line number of a file in the repository
     ("l. 85", "lines 3-4", "path.rs:447", "#L12"): line numbers go stale after a
     refactor, so cite the item (function, type, section) instead. A line of code
     outside the repository (a cited paper's code) may keep its number.
  Checks 1 and 2 need the closed issues: when `gh` is offline or not logged in, they are
  skipped with a notice.
  4. Every card id of the review of 2026-12 that a tracked text file cites names a card:
     a word shaped like an id (`zheng-2015-flashgraph`: a name, a year, a word) is a
     `## <id>` heading of some `docs/research/review-2026-12/*/cards.md`, unless
     NOT_CARDS lists it; a link `cards.md#<id>` names a heading of the file it points to.
  3. Every Rust file outside lab/ that allows `unsafe_code` says in its module comment
     (`//!`) why safe code is not enough ("Why safe code is not enough" or "Why
     `unsafe`") and which Miri test reaches its `unsafe` code ("Miri test", or why none
     is possible). These files are the list of `unsafe` modules: --unsafe prints it.

A finding that an open pull request fixes, in a file that pull request changes, is listed
in WAITING with the pull request's number. An entry that no longer matches a finding
fails, so the list empties as those pull requests merge.

Usage: python3 docs/tools/check_drift.py [--root REPO] [--closes TEXT] [--unsafe]
Exit status 0 when every check passes, 1 otherwise.
"""

import argparse
import json
import pathlib
import posixpath
import re
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_adrs  # noqa: E402  (the closed issues, from GitHub)

# (path, issue number or cited text) -> the open pull request that removes it.
WAITING = {}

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
ALLOW_UNSAFE = re.compile(r"#!?\[\s*(?:allow|expect)\s*\([^)]*\bunsafe_code\b")
UNSAFE_REASON = re.compile(r"Why (?:safe code is not enough|`unsafe`)")
MIRI_TEST = re.compile(r"\bMiri test\b")
REVIEW = "docs/research/review-2026-12"
CARD_HEAD = re.compile(r"^## ([a-z0-9-]+)$", re.M)
CARD_ID = re.compile(r"(?<![\w/.#-])[a-z][a-z0-9]*-(?:19|20)\d\d-[a-z][a-z0-9]*(?:-[a-z0-9]+)*"
                     r"(?![\w-]|\.[a-z])")
CARD_LINK = re.compile(r"\]\(((?:[\w.-]+/)*cards\.md)#([^)]+)\)")
TEXT_EXT = {".md", ".py", ".rs", ".toml", ".yml", ".yaml", ".txt", ".sh", ".html", ".js", ".mjs"}
# Words shaped like a card id that name something else.
NOT_CARDS = {"sk-2005-sym": "a LAW graph", "gsh-2015-host": "a LAW graph"}


def tracked(root):
    try:
        out = subprocess.run(["git", "-C", str(root), "ls-files"], capture_output=True,
                             text=True, check=True).stdout
        return out.split()
    except (OSError, subprocess.CalledProcessError):
        return [str(p.relative_to(root)) for p in root.rglob("*") if p.is_file()]


def issue_sets(root, closes, closed):
    """The published issues, the closed ones (with those `closes` names) and the open ones;
    the last two are None when `closed` is None."""
    published = json.loads((root / "plan" / "published.json").read_text())
    if closed is None:
        return published, None, None
    closed = set(closed) | {int(n) for n in CLOSING.findall(closes or "")}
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


def unsafe_modules(root, files):
    """The tracked Rust files outside lab/ that allow `unsafe_code`."""
    out = []
    for rel in files:
        if not rel.endswith(".rs") or rel.startswith("lab/"):
            continue
        try:
            text = (root / rel).read_text(encoding="utf-8")
        except (UnicodeDecodeError, FileNotFoundError):
            continue
        code = (line for line in text.splitlines() if not line.lstrip().startswith("//"))
        if any(ALLOW_UNSAFE.search(line) for line in code):
            out.append(rel)
    return sorted(out)


def check_unsafe(root, files):
    out = []
    for rel in unsafe_modules(root, files):
        doc = "\n".join(line.lstrip()[3:] for line in
                        (root / rel).read_text(encoding="utf-8").splitlines()
                        if line.lstrip().startswith("//!"))
        doc = " ".join(doc.split())
        for pattern, what in ((UNSAFE_REASON, "why safe code is not enough"),
                              (MIRI_TEST, "its Miri test")):
            if not pattern.search(doc):
                out.append((rel, 0, what, f"allows `unsafe_code`; its module comment (//!) "
                                          f"must say {what} ('{pattern.pattern}')"))
    return out


def check_card_ids(root, files):
    cards = {rel: set(CARD_HEAD.findall((root / rel).read_text(encoding="utf-8")))
             for rel in files if rel.startswith(REVIEW + "/") and rel.endswith("/cards.md")}
    ids = set().union(*cards.values())
    out = []
    for rel in files:
        if pathlib.PurePath(rel).suffix not in TEXT_EXT:
            continue
        try:
            text = (root / rel).read_text(encoding="utf-8")
        except (UnicodeDecodeError, FileNotFoundError):
            continue
        for k, line in enumerate(text.splitlines(), 1):
            if rel in cards and CARD_HEAD.fullmatch(line):
                continue
            for key in CARD_ID.findall(line):
                if key not in ids and key not in NOT_CARDS:
                    out.append((rel, k, key, f"cites '{key}', which is no card of the review "
                                             f"of 2026-12 (a `## {key}` in a cards.md)"))
            for target, key in CARD_LINK.findall(line):
                path = posixpath.normpath(posixpath.join(posixpath.dirname(rel), target))
                if key not in cards.get(path, ()):
                    out.append((rel, k, key, f"links {target}#{key}, which is no heading "
                                             f"of {path}"))
    return out


def check(root, closes="", waiting=WAITING, closed=None):
    """Errors and a summary. `closed` is the set of closed issues; None asks GitHub."""
    files = tracked(root)
    if closed is None:
        closed = check_adrs.closed_issues(root)
    published, closed, open_ = issue_sets(root, closes, closed)
    findings = check_unsafe(root, files) + check_card_ids(root, files)
    if closed is not None:
        findings = (check_code(root, files, closed, open_)
                    + check_issue_lines(root, files, published, closed) + findings)
    errors, used = [], set()
    for path, line, key, msg in findings:
        if (path, key) in waiting:
            used.add((path, key))
            continue
        errors.append(f"{path}:{line}: {msg}" if line else f"{path}: {msg}")
    for path, key in sorted(waiting.keys() - used):
        errors.append(f"{path}: WAITING lists '{key}' (PR #{waiting[path, key]}), which is "
                      f"no longer found; remove the entry")
    issues = (f"{len(open_)} open and {len(closed)} closed issues" if closed is not None
              else "no issues (gh offline)")
    summary = f"{issues}, {len(used)} findings waiting on open pull requests"
    return errors, summary


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", type=pathlib.Path,
                    default=pathlib.Path(__file__).resolve().parents[2],
                    help="repository root (default: two levels above this script)")
    ap.add_argument("--closes", default="",
                    help="text whose 'Closes #N' issues count as closed (a pull request body)")
    ap.add_argument("--unsafe", action="store_true",
                    help="print the Rust files that allow `unsafe_code`, and nothing else")
    args = ap.parse_args()
    if args.unsafe:
        print("\n".join(unsafe_modules(args.root.resolve(), tracked(args.root.resolve()))))
        return 0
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
