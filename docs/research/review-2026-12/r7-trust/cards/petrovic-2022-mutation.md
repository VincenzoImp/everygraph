---
id: petrovic-2022-mutation
title: "Practical Mutation Testing at Scale: A View from Google"
authors: Goran Petrović, Marko Ivanković, Gordon Fraser, René Just
year: 2022
venue: IEEE TSE 48(10), 3900-3912 (online 2021; arXiv 2102.11378)
doi: 10.1109/TSE.2021.3107634
record: crossref:10.1109/TSE.2021.3107634 (Crossref year 2022; the brief and sota-testing.md call it 2021)
fulltext: https://arxiv.org/abs/2102.11378 (v2, Feb 2021; local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2021-petrovic-mutation-google.pdf sha256:a9bdf44159a7b8a6f4b77d7e347650e52d9915bf68f765ff5333f7feee56a081
read: partial
read_parts: [abstract, §1, §2 (system), §3 (arid nodes, Table 2), §4 (selection), §5 RQ1-RQ4]
retrieved: 2026-11-30
area: r7-trust
cites: [just-2014-mutants]
cited_by: [goldstein-2024-pbt]
---
**Problem and contract.** Make mutation testing usable at Google scale: code review of
changelists, five operators (AOR, LCR, ROR, UOI, SBR), surviving mutants shown to the author
as review comments. Goal: few, actionable mutants - not a mutation score.

**How it works.** (1) Mutate only changed, covered lines (§2). (2) Do not mutate *arid* AST
nodes: an expert function with "more than a hundred rules" learned from "Not useful" feedback
(logging, caches, capacity arguments, time) plus a recursive rule over children (Eq. 1,
Table 2, §3). (3) At most one mutant per line, operator chosen by historical survival and
productivity in similar AST contexts (§4). "Productive" = developer clicked "Please fix";
"unproductive" = clicked "Not useful"; mutants without feedback are excluded (§5).

**Results, with their conditions.** Data from more than 24,000 developers, more than 1,000
projects, six years (abstract, §1).
- Median 7 mutants per changelist with suppression and one-per-line, against 820 with all
  operators (RQ1, §5.2; interquartile 3-19 vs 460-1,734).
- Productivity rose from about 15% to 80% with the three main suppression heuristics, then to
  89% (§3.2.5); 82% of surfaced mutants *with feedback* were marked productive (§5).
- Survival differs by operator (LCR nearly twice UOI) (RQ2); ROR 84.1% vs UOI 74.5%
  productive; Java 87.2% vs Python 70.6% (RQ3); context-based selection beats random (RQ4).

**Limits.** Productivity is self-reported clicks on the mutants that received feedback - a
selection bias the paper states but does not size. No link to real faults in this paper (it
cites just-2014-mutants for that). The arid rules are Google-specific and partly unsound by
design ("unsound heuristics", §3.2.5).

**Takeaways for Everygraph.**
1. *Our setup already follows it.* `.github/workflows/mutants.yml` runs `--in-diff` mutants on
   changed lines, 4 shards × 10 min, advisory; `.cargo/mutants.toml` marks Display/Debug and
   progress output arid and *keeps* capacity mutants (`skip_calls_defaults = false`), inverting
   Google's capacity rule on purpose for the memory promise. Level with the paper; nothing to
   adopt beyond what exists.
2. *Missing: a feedback loop.* Google's 15% → 89% came from recording "not useful" verdicts and
   turning them into rules. Add a short `tools/mutants-arid.md` (or comments in
   `mutants.toml`) where each new exclusion cites the PR whose mutants were judged not useful.
   Cost: process only.
3. *One mutant per line.* cargo-mutants generates all operators per line; for big diffs that
   blows the 10-minute box. If boxes time out often, sample one mutant per line (I know of no
   cargo-mutants option for this - not checked; a wrapper in `tools/mutants.sh` could filter
   `--list` output). Measure first: count timeouts over the last 20 PRs.
4. Do not report a per-PR mutation *score*; Google does not either.

**Safe claims and do-not-claim.** Safe: "diff-based mutation with suppression rules brought
Google to a median of 7 mutants per change, 82% judged productive by developers who gave
feedback". Do not claim this shows mutants find real bugs at Google, or that 89% generalises.

**Citation leads.** Petrović & Ivanković, "State of mutation testing at Google" (ICSE-SEIP
2018) [12]; "Does mutation testing improve testing practices?" (arXiv 2103.07189, seen in an
arXiv search, not read; venue not checked); cargo-mutants book (`in-diff.md`).

**Decision proposed.** monitor (we are level); adopt the arid-rule log.
