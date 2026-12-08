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
  5. No document cites in backticks a repository path or a test that is gone. The
     documents are the tracked Markdown files outside the records (lab/, bench/results/,
     docs/research/, docs/reports/, plan/) and the open issues under plan/issues/ (those
     not yet published too; skipped with checks 1 and 2 when `gh` is offline). Only
     inline code spans count: fenced blocks hold commands and outputs, and a ticked box
     (`- [x]`) is a record of what was done.
     - A path is a word of a span made of names joined by `/`, or one file name with a
       known extension (FILE_EXT). A word with a variable, a glob or a placeholder (`$`,
       `*`, `?`, `{`, `<`, `…`, `~`), an absolute path and a URL are not paths; a
       trailing `:LINE`, `#anchor` or `::item` is dropped. Paths under lab/ (history)
       and bench/results/ (old runs) are not checked.
     - A test name is a span that is one snake_case word of four parts or more, the shape
       of this repository's test names, after a `path::` prefix or `()` is dropped.
     - A citation fails only when it is gone: a path that git history deleted or moved
       (renames count as deletions) and that no tracked file or directory outside lab/
       now ends with, under its crate too (`core/src` is `everygraph-core/src`); a test
       name that a removed `fn` or `def` line held and that no code file outside the
       records still names. A path or name that never existed passes: a file that a run
       creates (`results.txt`, `.env.local`), a path of the data root, a file or test
       that an open issue will add. A shallow clone sees less history, so it finds
       less, never more.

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
# PR #827 adds check 5; the coordinator fixes these plan citations when it merges it.
WAITING = {
    ("plan/issues/f1-12-close.md", "level.rs"): 827,
    ("plan/issues/f1-12-close.md", "community/src/level.rs"): 827,
    ("plan/issues/f1-36-planner-v2-leftovers.md", "tests/planner.rs"): 827,
    ("plan/issues/f1-36-planner-v2-leftovers.md", "planner/build.rs"): 827,
    ("plan/issues/f1-39-ingest-holds-what-it-plans.md", "planner/build.rs"): 827,
    ("plan/issues/f2-31-read-advice.md", "crates/everygraph-engine/tests/explain.rs"): 827,
    ("plan/issues/f2-34-f0-close-leftovers.md", "crates/everygraph-io/tests/conformance.rs"): 827,
    ("plan/issues/f2-44-progress-and-stop-checks.md",
     "crates/everygraph-engine/src/planner/build.rs"): 827,
    ("plan/issues/m2-14-verify.md", "crates/everygraph-format/tests/verify.rs"): 827,
    ("plan/issues/m2-14-verify.md", "crates/everygraph-cli/tests/verify.rs"): 827,
    ("plan/issues/m3-32-kernel-memory-bounds.md", "crates/everygraph-community/src/level.rs"): 827,
    ("plan/issues/m7-11-stream-list-part.md", "crates/everygraph-query/tests/budget.rs"): 827,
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
ALLOW_UNSAFE = re.compile(r"#!?\[\s*(?:allow|expect)\s*\([^)]*\bunsafe_code\b")
UNSAFE_REASON = re.compile(r"Why (?:safe code is not enough|`unsafe`)")
MIRI_TEST = re.compile(r"\bMiri test\b")
REVIEW = "docs/research/review-2026-12"
CARD_HEAD = re.compile(r"^## ([a-z0-9-]+)$", re.M)
CARD_ID = re.compile(r"(?<![\w/.#-])[a-z][a-z0-9]*-(?:19|20)\d\d-[a-z][a-z0-9]*(?:-[a-z0-9]+)*"
                     r"(?![\w-]|\.[a-z])")
CARD_LINK = re.compile(r"\]\(((?:[\w.-]+/)*cards\.md)#([^)]+)\)")
TEXT_EXT = {".md", ".py", ".rs", ".toml", ".yml", ".yaml", ".txt", ".sh", ".html", ".js", ".mjs"}
DOC_RECORDS = ("lab/", "bench/results/", "docs/research/", "docs/reports/", "plan/")
CODE_RECORDS = ("lab/", "bench/results/", "docs/research/")
FENCE = re.compile(r"^\s*(```|~~~)")
TICKED = re.compile(r"^\s*[-*] \[[xX]\]")
PATH_WORD = re.compile(r"[\w.+-]+(?:/[\w.+-]+)*/?")
PLACEHOLDER = set("$*?{}[]<>…%~|=")
FILE_EXT = {".rs", ".py", ".pyi", ".md", ".toml", ".yml", ".yaml", ".json", ".sh", ".txt",
            ".lock", ".html", ".js", ".mjs", ".ts", ".css", ".svg", ".tsv", ".csv"}
TEST_NAME = re.compile(r"[a-z][a-z0-9]*(?:_[a-z0-9]+){3,}")
WORD = re.compile(r"\w+")
REMOVED_DEF = re.compile(r"^-.*?\b(?:fn|def)\s+(\w+)", re.M)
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


def documents(root, files, published, closed):
    """The documents of check 5: Markdown outside the records, and the open issues (none
    when `closed` is None)."""
    out = [f for f in files if f.endswith(".md") and not f.startswith(DOC_RECORDS)]
    if closed is not None:
        out += [f for f in files if f.startswith("plan/issues/") and f.endswith(".md")
                and published.get(pathlib.PurePath(f).stem) not in closed]
    return out


def spans(text):
    """(line number, inline code span) of a Markdown text, outside fenced blocks and
    ticked boxes."""
    fenced = False
    for k, line in enumerate(text.splitlines(), 1):
        if FENCE.match(line):
            fenced = not fenced
        elif not fenced and not TICKED.match(line):
            for span in BACKTICK.findall(line):
                yield k, span


def cited_path(word):
    """The repository path a word of a span cites, or None."""
    word = word.strip("\"'(),;.")
    word = re.sub(r"(?:::[\w:]+|#[\w-]+|:\d+(?:[-–]\d+)?)$", "", word)
    if word.startswith("./"):
        word = word[2:]
    if (not word or word.startswith("/") or "://" in word or PLACEHOLDER & set(word)
            or not PATH_WORD.fullmatch(word) or word.startswith(".") and "/" not in word):
        return None
    if "/" in word.rstrip("/") or pathlib.PurePath(word).suffix in FILE_EXT:
        return word
    return None


def history(root):
    """The paths that git history deleted (renames count as deletions), and the names of
    the Rust functions and Python definitions it removed."""
    def git(*args):
        return subprocess.run(["git", "-C", str(root), *args], capture_output=True,
                              text=True).stdout
    paths = git("log", "--format=", "--name-only", "--no-renames", "--diff-filter=D")
    removed = git("log", "--format=", "-p", "--no-renames", "--", "*.rs", "*.py")
    names = set(REMOVED_DEF.findall(removed))
    return set(paths.split()), names


def suffixes(paths):
    """Each path, each of its directories, and every tail of these after a `/`."""
    out = set()
    for p in paths:
        parts = p.split("/")
        for end in range(1, len(parts) + 1):
            for start in range(end):
                out.add("/".join(parts[start:end]))
    return out


def check_citations(root, files, docs):
    deleted, removed = history(root)
    live = [f for f in files if not f.startswith("lab/")]
    present = suffixes(live)
    gone = suffixes(p for p in deleted if not p.startswith("lab/"))
    words = set()
    for rel in live:
        if rel.startswith(CODE_RECORDS) or pathlib.PurePath(rel).suffix not in CODE_EXT:
            continue
        try:
            words |= set(WORD.findall((root / rel).read_text(encoding="utf-8")))
        except (UnicodeDecodeError, FileNotFoundError):
            continue
    crates = {f.split("/")[1][len("everygraph-"):] for f in live
              if f.startswith("crates/everygraph-")}
    out = []
    for rel in docs:
        here = posixpath.dirname(rel)
        for k, span in spans((root / rel).read_text(encoding="utf-8")):
            name = re.sub(r"^(?:[\w./-]+::)+|\(\)$", "", span)
            if TEST_NAME.fullmatch(name):
                if name in removed and name not in words:
                    out.append((rel, k, name, f"cites the test `{name}`, which no code "
                                              f"names any more"))
                continue
            for word in span.split():
                path = cited_path(word)
                if path is None or path.startswith(("lab/", "bench/results/")):
                    continue
                path = path.rstrip("/")
                forms = {path}
                if path.startswith("../"):
                    forms = {posixpath.normpath(posixpath.join(here, path))}
                elif path.split("/")[0] in crates:
                    forms.add(f"everygraph-{path}")
                if not forms & present and forms & gone:
                    out.append((rel, k, path, f"cites `{path}`, which no longer exists"))
    return out


def check(root, closes="", waiting=WAITING, closed=None):
    """Errors and a summary. `closed` is the set of closed issues; None asks GitHub."""
    files = tracked(root)
    if closed is None:
        closed = check_adrs.closed_issues(root)
    published, closed, open_ = issue_sets(root, closes, closed)
    findings = (check_unsafe(root, files) + check_card_ids(root, files)
                + check_citations(root, files, documents(root, files, published, closed)))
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
