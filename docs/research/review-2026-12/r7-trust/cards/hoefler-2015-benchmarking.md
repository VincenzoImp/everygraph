---
id: hoefler-2015-benchmarking
title: "Scientific benchmarking of parallel computing systems: twelve ways to tell the masses when reporting performance results"
authors: Torsten Hoefler, Roberto Belli
year: 2015
venue: SC '15 (International Conference for High Performance Computing, Networking, Storage and Analysis)
doi: 10.1145/2807591.2807644
record: crossref:10.1145/2807591.2807644
fulltext: local copy fetched for the earlier review (sota-measurement.md row 1; author version dated 2017-01-25 with an erratum note); source URL not recorded there
local: /home/tux/graphlab/papers/measurement/2015-hoefler-scientific-benchmarking.pdf sha256:1b5e6210d83c87f7eae495dd518e78b2be4a17bb2a71f820a59ce6c962a3051e
read: partial
read_parts: [abstract, survey summary (Table 1 text), rules 1-12 and the prose around them (statistics of normal and non-normal data, comparison, experimental design, number of measurements); plots and § on parallel time measurement skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [georges-2007-rigorous, kalibera-2013-rigorous, mytkowicz-2009-wrongdata]
cited_by: [raasveldt-2018-fair, papadopoulos-2019-principles]
---
**Problem and contract.** A rule book for reporting HPC performance so that a reader can
interpret it ("interpretability", weaker than reproducibility). It surveys 95 papers
(stratified random sample of HPDC, SC and PPoPP, 2011-2014) and gives 12 rules. No new experiment method; examples are
ping-pong latencies and reductions on Piz Dora, Piz Daint and Pilatus.

**How it works.** The rules that matter for a benchmark harness:
- Rule 1: state the speedup base (best serial or one parallel process) and its absolute time.
  Generalised: "never report ratios without absolute values".
- Rule 4: do not summarise ratios; summarise costs or rates; geometric mean only as a fallback.
- Rule 5: say if data is deterministic; else report CIs. Rule 6: do not assume normality
  without a check (Shapiro-Wilk plus Q-Q plot); 30-40 samples are not enough for the CLT
  in their data (Fig. 2).
- Median CI by ranks (Le Boudec), using a normal approximation with z(alpha/2) (formula
  garbled in the text extract; not quoted). The text says rank statistics need i.i.d. data.
- Rule 7: compare by non-overlapping CIs or ANOVA / Kruskal-Wallis; effect size suggested.
- Rule 9: document all varying factors; rule 10: report how parallel times are summarised.
- Number of measurements: for non-normal data, recompute the CI after every k runs and stop
  when it is narrow enough; "n > 5 measurements are needed to assess confidence" (the
  paragraph before § 5).

**Results, with their conditions.** Survey only. "Only two out of 95 papers report
confidence" intervals; 15 of 39 speedup papers (38%) omit the base's absolute time; none of
the 95 compare medians in a statistically sound way. Fig. 7 example: 10 repetitions gave a
95% CI within 5% of the mean.

**Limits.** No evidence that the rules change conclusions; no treatment of order, layout
or warm-up bias; the rank formula is the normal approximation (the paper says exact
intervals cannot be computed - an exact binomial rank interval exists and is what we use).
"Non-overlapping CIs" is a conservative and low-power comparison (it is also the test
Abedi-Brecht and Laaber use).

**Takeaways for Everygraph.**
1. Already met: median with rank CI (crates/everygraph-bench/src/harness/stats.rs uses the
   exact binomial form, which is stricter than the paper's), 6 repetitions default, ratios
   with intervals in `report --compare`.
2. Not met: adaptive stopping ("measure until the CI is within x%"). The harness prints
   `n for ±2%` but does not stop or extend a case by itself. Cheap: a `--target` mode that
   adds rounds until every case's 95% interval is within ±h or a cap is hit. Test: on
   kernels-orkut, compare the total time of fixed n = 6 with adaptive h = 2%.
3. Rule 1 / rule 4 for public pages (m8-03): every ratio next to both absolute times;
   geometric mean only of ratios across cases, and say so.

**Safe claims and do-not-claim.** Safe: "we report medians with exact rank intervals as
Hoefler and Belli's rules 5-7 ask". Do not claim the rules guarantee correct conclusions,
or that "n > 5" is a sufficient count (it is a floor for any interval).

**Citation leads.** Le Boudec, Performance Evaluation of Computer and Communication
Systems (2010), App. A; Kruskal-Wallis; Koenker quantile regression; Bailey "twelve ways to
fool the masses" (1991); Hunold and Carpen-Amarie on MPI benchmarking reproducibility.

**Decision proposed.** adopt (already largely adopted); experiment with adaptive stopping.
