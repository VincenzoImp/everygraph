---
id: vanderkouwe-2018-crimes
title: "Benchmarking crimes: an emerging threat in systems security"
authors: Erik van der Kouwe, Dennis Andriesse, Herbert Bos, Cristiano Giuffrida, Gernot Heiser
year: 2018
venue: arXiv preprint (cs.CR), v1 8 Jan 2018. Venue version (not read) - "SoK: Benchmarking flaws in systems security", IEEE EuroS&P 2019, pp. 310-325, doi 10.1109/EuroSP.2019.00031 (author order there: van der Kouwe, Heiser, Andriesse, Bos, Giuffrida)
arxiv: 1801.02381
record: arxiv:1801.02381; venue: crossref:10.1109/EuroSP.2019.00031 (s2:7f1902f4599287119f2fb49f1c507f4a48777dd8)
fulltext: https://arxiv.org/abs/1801.02381 (v1, the only arXiv version)
local: /home/tux/graphlab/papers/measurement/2018-vanderkouwe-benchmarking-crimes.pdf sha256:915270be60890682599c67c62abd8e9960a394bfdc950b5425aad0ad58af8e63
read: full
read_parts: [§I–VIII main text read (round 2, 2026-11-30: §V impact, §VI recommendations, §VII limitations added); Appendix A per-paper notes skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [hoefler-2015-benchmarking, mytkowicz-2009-wrongdata]
cited_by: [raasveldt-2018-fair]
---
**Problem and contract.** A taxonomy of 22 "benchmarking crimes" in six groups (A
selective benchmarking, B improper handling of results, C wrong benchmarks, D improper
comparison, E omissions, F missing information) and a survey of 50 systems-security
defense papers from USENIX Security, S&P, CCS and NDSS, sampled from 2010 and 2015.

**How it works.** Two reviewers classify each paper/crime pair as not applicable,
committed, underspecified or clean. Crimes that matter to a benchmark harness:
A2 subsetting without justification; A3 selective data set hiding deficiencies;
B1 microbenchmarks representing overall performance; B3 creative overhead accounting
(percentage points; 5 s -> 20 s is 300% not 75%); B4 no indication of significance;
B5 incorrect averaging across benchmark scores; C3 same data set for calibration and
validation; D1 no proper baseline; D3 unfair benchmarking of competitors; E3 false
positives/negatives not tested; F1 missing platform; F2 missing software versions;
F4 relative numbers only.

**Results, with their conditions.** Table III: crimes apply or are underspecified in 30% of
applicable paper/crime pairs in both years (77/255 in 2010, 179/596 in 2015); "an average
of five benchmarking crimes" per paper (abstract). B4 is the most common: 13 of 16 (81%)
2010 papers and 25 of 34 (74%) 2015 papers; "38 out of 50 papers (76%)" overall. A2: 24 of
33 (73%) in 2015.

**Limits.** Security defenses (overhead measurements), not engines; small sample; crime
names and numbering may differ in the EuroS&P version (not checked).

**Takeaways for Everygraph.** Crimes our plan still risks:
1. C3 in our own gate: `report --compare --write-deltas` sets delta from one A/A comparison,
   and the same A/A data then shows the gate passes. Validate delta on A/A runs not used
   to set it (held-out A/A).
2. E3 for the gate itself: its false-positive and false-negative rates are not measured.
   Add seeded slowdowns (e.g. an env-controlled extra pass of known cost in a test
   kernel) and held-out A/A runs; report FP and minimal detectable slowdown per case.
3. A2/A3: the headline spec picks graphs and kernels; state why, and keep weak cases
   (where we lose) in public tables (m8-03).
4. B1: kernel-only times quoted as tool speed; report load/build and end-to-end next to them
   (already in the m8-03 protocol).
5. B5/F4: ratios averaged with a geometric mean only, always next to absolute times.
6. F1: the fingerprint lacks EPP, scaling driver, drive firmware and temperatures.

**Safe claims and do-not-claim.** Safe: "lack of significance indication was the most
common crime, in 76% of 50 security papers (van der Kouwe et al. 2018)". Do not cite the
arXiv numbers as the EuroS&P SoK's numbers without checking that version.

**Citation leads.** The EuroS&P 2019 SoK (read it for final numbers); Heiser's
"Systems benchmarking crimes" web page (2010, the origin); Hoefler-Belli 2015.

**Decision proposed.** adopt as a checklist for m3-12 and m8-03, with C3 and E3 applied to
the regression gate.

**Round 2 (2026-11-30), full read.** §V: C3 ("same dataset for calibration and
validation") is rated "very serious" but too rare in their sample to judge its impact; E3
("false positives/negatives not tested") is "potentially a major issue". Both crimes are
defined for security-defense evaluations. Our use of them for the regression gate is by
analogy: our δ is calibrated and validated on the same A/A data, and the gate's false
alarm rate was never measured. The analogy supports the fix (held-out A/A runs), not a
number.
