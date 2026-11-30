---
id: deque-2021-coverage
title: "The Automated Accessibility Coverage Report" (with its companion "The Semi-Automated Accessibility Testing Coverage Report")
authors: Deque Systems (no named authors)
year: 2021
venue: Vendor technical report (grey literature), document id CommonAccessibilityIssues-3.9.21-v1
doi: none
record: none (grey literature; no scholarly record exists). Cited as [Deq21a] by elavsky-2022-chartability.
fulltext: https://accessibility.deque.com/hubfs/Accessibility-Coverage-Report.pdf ; https://accessibility.deque.com/hubfs/Semi-Automated-Accessibility-Testing-Coverage-Report.pdf
local: /home/tux/graphlab/papers/r10-users/2021-deque-coverage.pdf sha256:4309aa30d6df72d3130be2ee6d02e7c2f07bf54ab178098282de9dcf77b6a8a5 ; /home/tux/graphlab/papers/r10-users/2021-deque-coverage-semi.pdf sha256:49082f2fec9a99d71557715a2aa67ad5ac479842b8656c714a7b7968e067b586
read: full
read_parts: [Automated report pp. 1-10 incl. Tables 1-3; semi-automated report pp. 1-8 incl. IGT table and "What's left to test"]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [elavsky-2022-chartability]
---
**Problem and contract.** How much of accessibility testing can a rules engine
(axe-core) do? The usual answer is 20-30%, counted as the share of WCAG success
criteria (SC) a tool can test. Deque, which sells axe, argues for counting issues
by volume instead (p. 1-3). This is the primary source of the "57%" figure.

**How it works.** Anonymized data from more than 2,000 first-time audits by Deque,
13,000+ pages or page states, 294,958 issues (Table 1). Only the first audit of a
page counts. Issues on shared templates count once (p. 5). Automated issues are
axe-core findings with no false positives: items needing manual review and "best
practice" items are excluded (p. 5). HTML pages only; WCAG 2.0/2.1 A and AA (p. 2).
No dates of the audits, no list of sites, no axe-core version, no inter-auditor
agreement, no confidence intervals.

**Results, with their conditions.**
- 57.38% of issues (169,242 of 294,958) were found by automated tests (Table 1).
- Automated issues appeared for 16 of the 50 WCAG 2.1 A/AA SC (p. 3). This is the
  criterion-level coverage, about 32%.
- The total is dominated by a few SC: 1.4.3 contrast is 30.08% of all issues and
  83.11% of it is automated; 4.1.2 name/role/value 16.37% (54.42% automated);
  1.3.1 12.33% (45.17%); 4.1.1 parsing 11.69% (90.28%); 1.1.1 8.04% (67.57%)
  (Table 1). The top 5 SC are 78.51% of issues.
- SC with 0% automated issues include 2.4.3 focus order (9,553 issues), 2.4.7
  focus visible (7,312), 1.4.11 non-text contrast (4,539), 1.3.2 meaningful
  sequence (3,313) (Table 1), and 1.4.10 reflow, 2.1.2 no keyboard trap, 2.1.4
  character key shortcuts, 2.5.x pointer criteria, 4.1.3 status messages (1,337
  issues) (Tables 2-3). 2.1.1 keyboard: 2.49% automated (234 of 9,412). 1.4.1 use
  of colour: 12.17%.
- 1,668 axe failures for 1.4.4 resize text were dropped because the rule became a
  best practice in axe 3.5 (Table 2 note).
- Semi-automated "Intelligent Guided Tests" (a paid product) add 23.01%, total
  80.39% (semi report p. 2). The five most common issues still left to manual
  testing: 1.4.11 contrast of active state, 1.4.3 contrast on hover/focus, 4.1.3
  status message not announced, 1.4.11 icon parts below 3:1, 1.4.4 content lost at
  200% zoom (semi report p. 5).

**Limits.** A vendor measuring its own product, with its own auditors, its own
manual issue library and its own customers. Counting by volume rewards what is
frequent and easy to detect: contrast alone is 30%. 4.1.1 parsing (11.69% of
issues, 90% automated) is "obsolete and removed" in WCAG 2.2 (w3c-2023-wcag22,
§ 4.1.1), so against WCAG 2.2 the automated share would be lower; the report does
not allow recomputing it per site. Issues the manual auditors did not find are
invisible to both sides. No user testing: issues are conformance failures, not
barriers met by people. HTML pages only; a canvas or WebGL map is one element to
axe-core.

**Takeaways for Everygraph.**
- m5-11 (issue): every item in its WCAG list (1.4.11 on the canvas, 2.5.7, 1.4.10,
  4.1.3, 2.3.3, 200% zoom) sits in a row with 0% automated detection here, or
  outside WCAG A/AA. axe-core in CI will therefore catch names, roles, labels and
  text contrast in the HTML around the map, and almost nothing on the list. Each
  item needs its own Playwright probe: pixel sampling of outlines and focus rings
  from screenshots against the canvas colour; a scripted keyboard pass that pans
  and leaves the map with Tab (2.1.2, 2.5.7); viewport 320 CSS px (1.4.10);
  accessibility-tree snapshots after loading (4.1.3); `reducedMotion: 'reduce'`.
  Cost: one or two days of test code. Cheapest falsifiable test: run axe-core on
  `viewer.html` now and list which of the m5-11 items it reports; the prediction
  from this report is none of the canvas items.
- The acceptance line "CI fails when an automated WCAG 2.2 AA check of the list
  above fails, axe-core included" should name the probes, not axe-core, as what
  carries the list.

**Safe claims and do-not-claim.** Safe: "in Deque's own audit data, axe-core
found 57% of issues by count, and issues for 16 of 50 WCAG 2.1 AA criteria."
Do not write "automated tools catch 57% of accessibility problems": it is issues
by volume, from one vendor, on HTML pages, against WCAG 2.1 including 4.1.1.

**Citation leads.** GDS 2017 "What we found when we tested tools on the world's
least-accessible webpage" (accessibility.blog.gov.uk, 2017-02-24; data on
github.com/alphagov/accessibility-tool-audit). LinkedIn engineering 2020 on
automated testing. WebAIM Million. Vigo et al. 2013 (vigo-2013-benchmarking).

**Decision proposed.** adopt as the evidence that axe-core in CI is a floor, not
the check; the m5-11 list must be carried by custom probes and hand checks.
