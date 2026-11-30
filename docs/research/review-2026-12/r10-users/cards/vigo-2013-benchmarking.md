---
id: vigo-2013-benchmarking
title: "Benchmarking web accessibility evaluation tools: measuring the harm of sole reliance on automated tests"
authors: Markel Vigo, Justin Brown, Vivienne Conway
year: 2013
venue: W4A '13 (10th International Cross-Disciplinary Conference on Web Accessibility), Article 1, pp. 1-10
doi: 10.1145/2461121.2461124
record: crossref:10.1145/2461121.2461124 (openalex:W2059464277, closed access)
fulltext: none legal found; abstract read at https://ro.ecu.edu.au/ecuworks2013/236/ (Edith Cowan University repository, metadata only)
local: none
read: abstract
read_parts: [Abstract (ECU repository record)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** How much of WCAG 2.0 conformance do automated tools
check, how much do they find, and how often are they wrong? Six tools (AChecker,
SortSite, Total Validator, TAW, Deque, AMP) on nine pages, compared with expert
evaluation (abstract; tool names from secondary listings, not verified).

**How it works.** Not read. The abstract defines three measures: coverage (share of
success criteria a tool tests), completeness (share of true violations found) and
correctness (share of reports that are true).

**Results, with their conditions.** From the abstract only: coverage is at most 50%
of success criteria; completeness ranges from 14% to 38%; the tools with higher
completeness have lower correctness (66-71%). The authors summarize: relying only
on automated tests means 1 of 2 success criteria is not analysed and, of those
analysed, about 4 of 10 violations are caught. Table values seen in a search-engine
excerpt are not used here: not read in the paper.

**Limits.** 2013 tools and WCAG 2.0; nine pages; the expert ground truth and its
agreement are not known to this reader. Tools have changed since (axe-core did not
exist in its current form).

**Takeaways for Everygraph.** Same direction as deque-2021-coverage from an
independent academic source: automated tools miss most violations and some report
false ones. For m5-11 this supports custom probes plus a hand audit. It does not
give a current figure for axe-core.

**Safe claims and do-not-claim.** Safe: "an academic benchmark found automated
tools covered at most half of WCAG 2.0 criteria and found 14-38% of violations
(Vigo et al. 2013, abstract)." Do not quote it as a figure for today's axe-core.

**Citation leads.** Power et al. CHI 2012 (guidelines are half the story);
Brajnik's work on evaluation methods; Frazao and Duarte W4A 2020 "Comparing
accessibility evaluation plug-ins" (10.1145/3371300.3383346); pool-2023-metatesting.

**Decision proposed.** monitor; full text in missing-a11y.md (medium priority). It
would sharpen, not change, the decision taken on deque-2021-coverage.
