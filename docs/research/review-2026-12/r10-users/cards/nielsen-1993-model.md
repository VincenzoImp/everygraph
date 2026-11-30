---
id: nielsen-1993-model
title: "A mathematical model of the finding of usability problems"
authors: Jakob Nielsen, Thomas K. Landauer
year: 1993
venue: INTERCHI '93 (Proceedings of the SIGCHI Conference on Human Factors in Computing Systems), pp. 206–213
doi: 10.1145/169059.169166
record: crossref:10.1145/169059.169166
fulltext: none read. ACM marks it open (Unpaywall: publisher, publishedVersion), but dl.acm.org returns a bot page to scripts and 403 to WebFetch.
local: none
read: secondary
read_parts: [description in hertzum-2001-evaluatoreffect §5.2 (preprint p. 10)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [hertzum-2001-evaluatoreffect, faulkner-2003-fiveuser]
---
**Problem and contract.** How many test users or heuristic evaluators find how many
problems. Not read.

**How it works.** As described by Hertzum & Jacobsen (p. 10): the number of problems found
with u users is modelled as N(1 − (1 − p)^u), where N is the total number of problems and
p the chance that one average user reveals an average problem (Nielsen & Landauer 1993,
with Virzi 1992 and Lewis 1994).

**Results, with their conditions.** None quoted: no table of this paper was read. The
popular "5 users find 85%" figure is not taken from here.

**Limits.** The model assumes one p for all problems and users, and independence between
sessions. Hertzum & Jacobsen show that the count also grows with the number of evaluators
(Fig. 1, p. 11), so N estimated with one evaluator is too low. For illustration only, the
formula gives 1 − (1 − p)^5 = 0.84 at p = 0.31 and 0.41 at p = 0.10
(`/home/tux/graphlab/scratch/r10-users/stats/binom_ci_evalmethods.py`); p is not known
for Everygraph's viewer.

**Takeaways for Everygraph.** The "about five sessions" habit rests on this model and on a
high per-user p. With a low p (rare problems, or a narrow persona set) five sessions find
far less. For agent sessions, p and independence are both unknown. Where: m5-06, m8-08.

**Safe claims and do-not-claim.** Safe: "problem discovery is often modelled as
1 − (1 − p)^n". Do not claim that five sessions find 85% of the viewer's problems.

**Citation leads.** Virzi 1992 (Human Factors 34(4)); Lewis 1994 (Human Factors 36(2));
Lewis 2001 (IJHCI 13(4)) on adjusting p from small samples.

**Decision proposed.** monitor (full text in missing-evalmethods.md).
