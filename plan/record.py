#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""The plan's part of a batch's record (CLAUDE.md § 2), written into plan/issues/.

usage: python3 plan/record.py N...           (the repository of `gh`)
       python3 plan/record.py --undo N...

For each pull request N:
- each box that its body ticks is ticked in the file of an issue that it closes or is part
  of (`Closes #M` or `Part of #M` at the start of a line), matched by its text (`tick`),
  with ` — done: PR #N` and the evidence of the body's line;
- each line `BOX <slug>: <text>` of its body and of the owner's `Review:` comments adds an
  open box to plan/issues/<slug>.md, before its "**Depends on**" line;
- each line `ISSUE <prefix>-xx-<slug>: <title>` is printed, for the coordinator to write.
Then it prints what it could not match, the open boxes left in each issue that a pull
request closes, and `git diff` of plan/issues. `--undo N...` unticks the boxes that
` — done: PR #N` ticked, for a pull request that the batch did not merge.

Only the text of the account the coordinator works as is read: a pull request by any other
account is refused, and a comment by another account is skipped.
"""

from __future__ import annotations

import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ISSUES = ROOT / "plan" / "issues"
KEYWORD = re.compile(r"^\s*(?:[-*]\s+)?(?:\*\*)?(close[sd]?|fix(?:e[sd])?|resolve[sd]?|part of) #(\d+)", re.I | re.M)
TICKED = re.compile(r"^\s*- \[[xX]\] (.+)$", re.M)
OPEN = re.compile(r"^- \[ \] (.+)$")
BOX = re.compile(r"^\s*BOX ([a-z0-9][a-z0-9-]*): (.+?)\s*$", re.M)
ISSUE = re.compile(r"^\s*ISSUE ([a-z0-9]+-xx-[a-z0-9-]+): (.+?)\s*$", re.M)
DEPENDS = ("**Depends on**", "**Blocked by")
SAME = 60


def words(text: str) -> str:
    return " ".join(text.split())


def keywords(body: str) -> list[tuple[bool, int]]:
    """The issues that BODY names at the start of a line: (closes it, its number)."""
    return [(not k.lower().startswith("part"), int(n)) for k, n in KEYWORD.findall(body)]


def tick(text: str, ticked: list[str], pr: int) -> tuple[str, list[str]]:
    """TEXT with the open box of each line of TICKED ticked; and the lines of TICKED used.

    A line ticks the open box with which it shares the longest start, when that start is
    the whole box or at least SAME characters of it: a body may shorten a box's end. The
    line's evidence follows its first ` — ` after that start."""
    lines = text.splitlines(keepends=True)
    boxes = {k: m.group(1) for k, m in ((k, OPEN.match(x.rstrip("\n"))) for k, x in enumerate(lines)) if m}
    used = []
    for t in ticked:
        w = words(t)
        fits = [(len(os.path.commonprefix([w, words(box)])), k) for k, box in boxes.items()]
        fits = [(n, k) for n, k in fits if n >= min(len(words(boxes[k])), SAME)]
        if not fits:
            continue
        n, k = max(fits)
        box = boxes.pop(k)
        dash = w.find("—", n)
        evidence = w[dash + 1:].strip() if dash >= 0 else w[n:].strip(" –-:;,") if n == len(words(box)) else ""
        lines[k] = f"- [x] {box} — done: PR #{pr}" + (f": {evidence}" if evidence else "") + "\n"
        used.append(t)
    return "".join(lines), used


def untick(text: str, pr: int) -> str:
    done = re.compile(rf"^- \[x\] (.*?) — done: PR #{pr}(?!\d)(?::.*)?$", re.M)
    return done.sub(r"- [ ] \1", text)


def add_box(text: str, box: str) -> str:
    """TEXT with the open box BOX after the last line before its "**Depends on**" line, or at
    its end; unchanged when it holds a box with that text."""
    lines = text.splitlines()
    if any(re.match(r"^- \[[ x]\] ", x) and words(x[6:]) == words(box) for x in lines):
        return text
    at = next((k for k, x in enumerate(lines) if x.startswith(DEPENDS)), len(lines))
    while at > 0 and not lines[at - 1].strip():
        at -= 1
    lines.insert(at, f"- [ ] {box}")
    return "\n".join(lines) + "\n"


def open_boxes(text: str) -> int:
    return sum(1 for x in text.splitlines() if OPEN.match(x))


def record(pr: int, body: str, reviews: list[str], files: dict[str, str],
           slugs: dict[int, str]) -> list[str]:
    """Applies the record of pull request PR to FILES (slug: text); returns what it says."""
    said = []
    named = keywords(body)
    ticked = TICKED.findall(body)
    used: list[str] = []
    for _, n in named:
        slug = slugs.get(n)
        if slug is None or slug not in files:
            said.append(f"#{pr}: #{n} is not an issue of plan/published.json")
            continue
        files[slug], hit = tick(files[slug], [t for t in ticked if t not in used], pr)
        used += hit
    said += [f"#{pr}: no open box matches: {words(t)[:100]}" for t in ticked if t not in used]
    for source, text in [(f"PR #{pr}", body)] + [(f"the review of PR #{pr}", r) for r in reviews]:
        for slug, box in BOX.findall(text):
            if slug not in files:
                said.append(f"#{pr}: BOX for an unknown issue {slug}: {box[:80]}")
                continue
            files[slug] = add_box(files[slug], f"{box} ({source})")
        said += [f"#{pr}: write plan/issues/{s}.md (a number for xx): {t}" for s, t in ISSUE.findall(text)]
    for closes, n in named:
        slug = slugs.get(n)
        if closes and slug in files and open_boxes(files[slug]):
            said.append(f"#{pr} closes #{n} {slug}, which has {open_boxes(files[slug])} open boxes: "
                        "move them, or write Part of")
    return said


def reviews(comments: list[dict], owner: str) -> list[str]:
    """The owner's `Review:` comments: no other account's text is a record."""
    return [c["body"] for c in comments if c["author"]["login"] == owner and c["body"].startswith("Review:")]


def run(*argv: str) -> str:
    return subprocess.run(argv, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def main(argv: list[str]) -> int:
    undo = argv[:1] == ["--undo"]
    numbers = argv[1:] if undo else argv
    if not numbers or not all(x.isdigit() for x in numbers):
        print(__doc__.split("\n\n")[1], file=sys.stderr)
        return 2
    files = {p.stem: p.read_text(encoding="utf-8") for p in sorted(ISSUES.glob("*.md"))}
    before = dict(files)
    said = []
    if undo:
        for n in numbers:
            for slug in files:
                files[slug] = untick(files[slug], int(n))
    else:
        owner = run("gh", "api", "user", "-q", ".login").strip()
        published = json.loads((ROOT / "plan" / "published.json").read_text())
        slugs = {n: s for s, n in published.items()}
        for n in numbers:
            pr = json.loads(run("gh", "pr", "view", n, "--json", "author,body,comments"))
            if pr["author"]["login"] != owner:
                said.append(f"#{n}: refused, by {pr['author']['login']}, not {owner}")
                continue
            said += record(int(n), pr["body"], reviews(pr["comments"], owner), files, slugs)
    for slug, text in files.items():
        if text != before[slug]:
            (ISSUES / f"{slug}.md").write_text(text, encoding="utf-8")
    print("\n".join(said) or "record: every ticked box matched")
    print(run("git", "diff", "--", "plan/issues"), end="")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
