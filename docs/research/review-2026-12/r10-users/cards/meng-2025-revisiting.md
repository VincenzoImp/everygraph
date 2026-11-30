---
id: meng-2025-revisiting
title: Revisiting Graph Analytics Benchmark
authors: Lingkai Meng, Yu Shao, Long Yuan, Longbin Lai, Peng Cheng, Xue Li, Wenyuan Yu, Wenjie Zhang, Xuemin Lin, Jingren Zhou
year: 2025
venue: Proceedings of the ACM on Management of Data 3(3) (SIGMOD 2025), Article 208
doi: 10.1145/3725345
arxiv: 2506.21811
record: crossref:10.1145/3725345
fulltext: https://arxiv.org/abs/2506.21811
local: /home/tux/graphlab/papers/human-factors/2025-meng-revisiting-graph-analytics-benchmark.pdf sha256:73c7dba831837b31d7f88441aef1a5e7b26f48b38e98b8d1ecb5f4895367fb60
read: partial
read_parts: [abstract, §1, §5 (LLM-based API usability framework, Fig. 4–5), §8.4 (Fig. 13, Table 12); §2–4, §6–7 skimmed by the earlier review]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** A new graph analytics benchmark (r2/r6 cover its data generator
and performance part). This card covers only its claim to measure **API usability** with
LLMs instead of people.

**How it works (§5.2).** (1) An LLM is instruction-tuned per platform on that platform's
docs, papers and examples, with platform identifiers masked; human evaluators iterate
"until the LLM consistently generates code that complies with platform standards".
(2) Four prompt levels (junior: task only; intermediate: API names; senior: API details
and example code; expert: plus pseudo-code) make it write PageRank, SSSP, etc. (3) A second
LLM scores the code against a standard implementation: compliance 35%, correctness 35%,
readability 30%. Correctness is judged by the LLM evaluator; the paper does not say the
code was run.

**Results, with their conditions (§8.4, Table 12).** Seven platforms (GraphX, PowerGraph,
Flash, Grape, Pregel+, Ligra, G-thinker). Over 80 students and developers scored the same
generated code on a 1–5 scale, platform names masked. Rank agreement LLM vs humans:
Spearman 0.75 (intermediate), 0.714 (senior). With n = 7 platforms, the exact two-sided
permutation p-values are 0.066 and 0.088 (our computation,
`/home/tux/graphlab/scratch/r10-users/tools/meng_spearman.py`, from Table 12's ranks):
not significant at 0.05. Visible disagreements: PowerGraph is 2nd by the LLM and 5th by
humans at the intermediate level; 6th vs 5th at senior with large score gaps.

**Limits.** The humans judged code written by the LLM; no human ever used the APIs, so
the "human" side is a code-reading rating, not usability. Only 7 platforms; the tuning loop
with human feedback per platform is not described in enough detail to replicate; the code
is not executed.

**Takeaways for Everygraph.**
- m8-02's LLM-in-the-loop docs check is right to execute the generated code and count
  wrong calls; Meng's design does not, and its agreement with people is weak and not
  significant at n = 7. The DECISIONS row and m8-02 quote "Spearman 0.75 / 0.71": add "over
  7 platforms, p ≈ 0.07–0.09, and the humans rated generated code, they did not use the
  APIs". Where: `plan/issues/m8-02-docs-site.md`, `design/DECISIONS.md` "Usability,
  accessibility and hardware checks". Cost: wording only.
- Prompt levels (task only, names, details, pseudo-code) are a cheap way to separate
  "the API is guessable" from "the docs are sufficient"; m8-02 could run its ten stories
  at two levels: task only, and task plus the docs page. Test: count executed-and-correct
  stories per level per release.

**Safe claims and do-not-claim.** Safe: "an LLM ranking of seven platforms' API usability
correlated with human ratings of generated code at Spearman 0.75 and 0.71". Do not claim
LLM usability scores agree with users, or that the agreement is significant.

**Citation leads.** Myers & Stylos 2016 (API usability); Piccioni et al. 2013; Rauf et al.
2019 API usability evaluation methods (area r12 may hold these).

**Decision proposed.** adopt the protocol idea (executed code, prompt levels); reject its
agreement figure as evidence.
