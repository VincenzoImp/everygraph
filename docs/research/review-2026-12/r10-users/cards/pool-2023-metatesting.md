---
id: pool-2023-metatesting
title: "Accessibility Metatesting: Comparing Nine Testing Tools"
authors: Jonathan Robert Pool
year: 2023
venue: W4A '23 (20th International Web for All Conference), 4 pages
doi: 10.1145/3587281.3587282
record: crossref:10.1145/3587281.3587282 ; arxiv:2304.07591
fulltext: https://arxiv.org/pdf/2304.07591 (author's minor revision of the W4A paper)
local: /home/tux/graphlab/papers/r10-users/2023-pool-metatesting.pdf sha256:c6c0c6cec856f0cca1c31c204ae00b3ab60baef82c399f458f3423c1a8c272af
read: full
read_parts: [§1-6, Tables 1-5, appendices A-C]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Does one automated accessibility tool make the others
redundant? Nine free or cheap tools that can be driven by an API or npm: alfa,
axe-core, Continuum, Equal Access, HTML CodeSniffer, Nu Html Checker, QualWeb,
Tenon, WAVE (Table 1). The author works at CVS Health.

**How it works.** 1,327 tool tests mapped by hand to 245 "issues" (§4). 121 public
pages (a judgmental sample from 140: own, vendor, supplier, competitor pages;
pages that need login removed) (§4). Every tool runs on every page. No human
ground truth: each tool's reports are trusted as correct, and when two tools
report the same issue on a page, the smaller set is assumed to be a subset of the
larger (§4, stated as "naive").

**Results, with their conditions.** Issue instances reported per tool range from
3,089 (Continuum) to 23,715 (QualWeb); axe-core reports 12,364 (Table 2). Adding a
second tool to any first raised the instance count by 13% to 767% (Table 3) and
added 15 to 51 issue types (Table 4). Every tool found at least 7 issue types no
other tool found (Table 5; 112 such issues in total; axe-core 12). Only axe-core
found invisible form-control labels; only WAVE found pages with no landmarks
(§5.3). 49 of 1,089 page-tool runs (4%) failed (§5.3). Even for one shared issue,
counts differ widely: links without accessible names, WAVE 240, Nu 2 (§5.4).

**Limits.** No ground truth: false positives and true misses of all nine tools are
unknown, so "more instances" is not "more real problems". One company's sample.
Four pages. One author. Tools change quickly (Tenon closed to new users after the
study, §3).

**Takeaways for Everygraph.**
- m5-11: axe-core is one tool among several that disagree on the same pages. A
  green axe run says "no axe rule fired", nothing more. A second engine (IBM Equal
  Access `accessibility-checker` or QualWeb, both npm) costs one CI step and finds
  other issue types. Cheapest test: run axe-core and Equal Access on
  `design/preview/style/viewer.html` and count issues found by only one. Cost: an
  hour. Neither will see the canvas.
- Wording: the CI gate is "axe-core rules X.Y pass", not "WCAG 2.2 AA passes".

**Safe claims and do-not-claim.** Safe: "automated accessibility tools overlap only
in part; each finds issues the others miss (Pool 2023, 121 pages, 9 tools)." Do
not claim any coverage percentage from it: there is no ground truth.

**Citation leads.** Burkard, Zimmermann, Schwarzer 2021 (Frontiers in Computer
Science, monitoring tools); Silva et al. 2019 mapping of problems found by tools,
experts and users (10.1145/3357155.3358479); Kumar et al. 2021 (ten WCAG tools).

**Decision proposed.** experiment: add a second automated engine beside axe-core in
the m5-11 CI step if the one-hour comparison shows issue types axe misses on the
viewer's HTML.
