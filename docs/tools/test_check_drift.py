#!/usr/bin/env python3
"""Tests of check_drift.py: each check fails on a planted example and passes without it.

Usage: python3 docs/tools/test_check_drift.py
"""

import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_drift  # noqa: E402

CONTRIBUTING = """# Contributing

## CI

| Workflow | When | Jobs |
|---|---|---|
| `ci.yml` | always | lint |
| `docs.yml` | always | check |

## Crates
"""


class Repo:
    """A tiny repository: issue 5 closed, issues 7 and 8 open (8 is `b-open.md`)."""

    def __init__(self, path):
        self.root = pathlib.Path(path)
        self.write("plan/published.json", json.dumps({"a-done": 5, "b-open": 8, "c-open": 7}))
        self.write("plan/issues/a-done.md", "Was in `x.rs` l. 3.\n")
        self.write("plan/issues/b-open.md", "Open work.\n")
        self.write("CONTRIBUTING.md", CONTRIBUTING)
        self.write(".github/workflows/ci.yml", "jobs:\n")
        self.write(".github/workflows/docs.yml", "jobs:\n")
        self.write("crates/a/src/x.rs", 'fn f() { g("#1"); }\n')

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def errors(self, closes=""):
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        subprocess.run(["git", "-C", str(self.root), "add", "-A"], check=True)
        return check_drift.check(self.root, closes, waiting={}, closed={5})[0]


class Drift(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = Repo(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def assertFails(self, needle, closes=""):
        errors = self.repo.errors(closes)
        self.assertTrue(any(needle in e for e in errors), errors)

    def test_clean_repository_passes(self):
        self.assertEqual(self.repo.errors(), [])

    def test_closed_issue_in_code(self):
        for rel, line in [
            ("crates/a/src/y.rs", "// TODO(#5): grow the buffer\n"),
            ("tools/t.py", 'raise SystemExit("#5 lifts this limit")\n'),
            ("bench/specs/s.toml", 'see = "https://github.com/o/r/issues/5"\n'),
        ]:
            with self.subTest(rel=rel):
                self.repo.write(rel, line)
                self.assertFails(f"{rel}:1: #5 is closed")
                (self.repo.root / rel).unlink()
        self.assertEqual(self.repo.errors(), [])

    def test_an_open_issue_on_the_line_keeps_it(self):
        self.repo.write("crates/a/src/y.rs", "// TODO(#5): the rest is #7\n")
        self.assertEqual(self.repo.errors(), [])

    def test_the_pull_request_closes_count_as_closed(self):
        self.repo.write("crates/a/src/y.rs", "// TODO(#7): grow the buffer\n")
        self.assertEqual(self.repo.errors(), [])
        self.assertFails("#7 is closed", closes="Fixes a bug.\n\nCloses #7")

    def test_without_gh_the_issue_checks_are_skipped(self):
        self.repo.write("crates/a/src/y.rs", "// TODO(#5): grow the buffer\n")
        self.assertFails("#5 is closed")
        real, check_drift.check_adrs.closed_issues = (check_drift.check_adrs.closed_issues,
                                                      lambda root: None)
        try:
            errors, summary = check_drift.check(self.repo.root, waiting={})
        finally:
            check_drift.check_adrs.closed_issues = real
        self.assertEqual(errors, [])
        self.assertIn("gh offline", summary)

    def test_line_number_in_an_open_issue(self):
        for text in ["The loop (`crates/a/src/x.rs` l. 12–14).",
                     "In `x.rs:12-14`, the loop.",
                     "Lines 3, 9 of `x.rs`."]:
            with self.subTest(text=text):
                self.repo.write("plan/issues/b-open.md", text + "\n")
                self.assertFails("plan/issues/b-open.md:1: cites a line number")
        # Code outside the repository keeps its line numbers; closed issues are history.
        self.repo.write("plan/issues/b-open.md", "Ligra (`ligra.h` l. 236–271).\n")
        self.assertEqual(self.repo.errors(), [])

    def test_ci_table_matches_the_workflows(self):
        self.repo.write(".github/workflows/fuzz.yml", "jobs:\n")
        self.assertFails("has 0 rows for .github/workflows/fuzz.yml")
        (self.repo.root / ".github/workflows/fuzz.yml").unlink()
        (self.repo.root / ".github/workflows/docs.yml").unlink()
        self.assertFails("names docs.yml, which is not a file")


if __name__ == "__main__":
    unittest.main()
