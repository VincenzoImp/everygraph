#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Tests of plan/record.py on made-up issue files and pull request bodies: no network.

The source of truth is the issue file as the coordinator wrote it by hand: the box that a
body ticks, with ` — done: PR #N` and its evidence, and nothing else changed.

usage: python3 plan/test_record.py
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import record  # noqa: E402

ISSUE = """---
title: t
labels: type:feature, area:engine, P0, risk:low, size:S
---
**Acceptance criteria**
- [ ] The planner refuses a plan
- [ ] The planner refuses a plan past its budget, with the smallest budget
- [x] Already met — done: PR #1
- [ ] A box no body ticks

**Depends on** nothing.
"""


class Tick(unittest.TestCase):
    def test_a_ticked_line_ticks_the_longest_open_box_it_starts_with_and_keeps_its_evidence(self):
        body = ("Part of #40\n\n- [x] The planner refuses a plan past its budget, with the smallest"
                " budget — `planner::tests::refusal`\n- [ ] A box no body ticks\n")
        files = {"f2-01-a": ISSUE}
        said = record.record(7, body, [], files, {40: "f2-01-a"})
        self.assertEqual(said, [])
        self.assertIn("- [x] The planner refuses a plan past its budget, with the smallest budget"
                      " — done: PR #7: `planner::tests::refusal`\n", files["f2-01-a"])
        self.assertIn("- [ ] The planner refuses a plan\n", files["f2-01-a"])
        self.assertEqual(record.open_boxes(files["f2-01-a"]), 2)
        changed = [a for a, b in zip(ISSUE.splitlines(), files["f2-01-a"].splitlines()) if a != b]
        self.assertEqual(len(changed), 1)

    def test_a_body_that_shortens_the_end_of_a_box_still_ticks_it(self):
        issue = ("- [ ] The text reader holds heap in proportion to what it decodes on damaged zstd input"
                 " (found by the fuzz heap bound, PR #515).\n- [ ] The text reader holds heap in proportion"
                 " to what it decodes on valid input\n")
        body = ("Part of #40\n- [x] The text reader holds heap in proportion to what it decodes on damaged"
                " zstd input — `heap_peak::zstd`\n- [x] The text reader holds heap — too short to tell\n")
        files = {"f2-01-a": issue}
        said = record.record(12, body, [], files, {40: "f2-01-a"})
        self.assertEqual(files["f2-01-a"].splitlines(), [
            "- [x] The text reader holds heap in proportion to what it decodes on damaged zstd input"
            " (found by the fuzz heap bound, PR #515). — done: PR #12: `heap_peak::zstd`",
            "- [ ] The text reader holds heap in proportion to what it decodes on valid input"])
        self.assertEqual(said, ["#12: no open box matches: The text reader holds heap — too short to tell"])

    def test_a_box_with_no_evidence_and_a_line_that_matches_no_box(self):
        body = "Closes #40\n- [x] The planner refuses a plan\n- [x] Something the issue never asked\n"
        files = {"f2-01-a": ISSUE}
        said = record.record(8, body, [], files, {40: "f2-01-a"})
        self.assertIn("- [x] The planner refuses a plan — done: PR #8\n", files["f2-01-a"])
        self.assertEqual(said, ["#8: no open box matches: Something the issue never asked",
                                "#8 closes #40 f2-01-a, which has 2 open boxes: move them, or write Part of"])

    def test_only_a_keyword_at_the_start_of_a_line_names_an_issue(self):
        self.assertEqual(record.keywords("Closes #4\n- Part of #5\n**Fixes #6**\nas `Closes #7` says"),
                         [(True, 4), (False, 5), (True, 6)])

    def test_undo_unticks_only_the_boxes_of_its_pull_request(self):
        files = {"f2-01-a": ISSUE}
        record.record(9, "Part of #40\n- [x] A box no body ticks: a test\n", [], files, {40: "f2-01-a"})
        record.record(90, "Part of #40\n- [x] The planner refuses a plan\n", [], files, {40: "f2-01-a"})
        undone = record.untick(files["f2-01-a"], 9)
        self.assertIn("- [ ] A box no body ticks\n", undone)
        self.assertIn("— done: PR #90\n", undone)
        self.assertEqual(record.untick(record.untick(files["f2-01-a"], 9), 90), ISSUE)


class Boxes(unittest.TestCase):
    def test_box_lines_of_the_body_and_the_reviews_add_open_boxes_before_depends_on(self):
        files = {"f2-01-a": ISSUE, "f2-02-b": "---\ntitle: b\n---\nNo boxes yet.\n"}
        said = record.record(11, "Part of #40\nBOX f2-02-b: The reader names its file\n",
                             ["Review: approve, 0 must-fixes (Opus high)\nBOX f2-01-a: A test of the refusal"
                              "\nBOX f2-99-z: Nowhere\nISSUE f2-xx-new-thing: A new thing works"],
                             files, {40: "f2-01-a"})
        self.assertTrue(files["f2-01-a"].endswith(
            "- [ ] A box no body ticks\n- [ ] A test of the refusal (the review of PR #11)\n\n"
            "**Depends on** nothing.\n"))
        self.assertEqual(files["f2-02-b"], "---\ntitle: b\n---\nNo boxes yet.\n"
                                           "- [ ] The reader names its file (PR #11)\n")
        self.assertEqual(said, ["#11: BOX for an unknown issue f2-99-z: Nowhere",
                                "#11: write plan/issues/f2-xx-new-thing.md (a number for xx): A new thing works"])
        comments = [{"author": {"login": "owner"}, "body": "Review: approve\nBOX f2-01-a: x"},
                    {"author": {"login": "someone"}, "body": "Review: approve\nBOX f2-01-a: y"},
                    {"author": {"login": "owner"}, "body": "A note\nBOX f2-01-a: z"}]
        self.assertEqual(record.reviews(comments, "owner"), ["Review: approve\nBOX f2-01-a: x"])
        again = dict(files)
        record.record(11, "BOX f2-02-b: The reader names its file\n", [], again, {})
        self.assertEqual(again, files)


if __name__ == "__main__":
    unittest.main()
