---
id: shanmugavelu-2024-nonassociativity
title: Impacts of floating-point non-associativity on reproducibility for HPC and deep learning applications
authors: Sanjif Shanmugavelu, Mathieu Taillefumier, Christopher Culver, Oscar Hernandez, Mark Coletti, Ada Sedova
year: 2024
venue: SC24-W: Workshops of the International Conference for High Performance Computing, Networking, Storage and Analysis, 170–179
doi: 10.1109/SCW63240.2024.00028
record: crossref:10.1109/scw63240.2024.00028 ; arxiv:2408.05148
fulltext: https://arxiv.org/abs/2408.05148 (v3, 30 Oct 2024)
local: /home/tux/graphlab/papers/r7-trust/2024-shanmugavelu-fp-nonassociativity.pdf sha256:9b2e598ad2ccf3545fa2705b8e54d01db323c8f1fd278bcde38c030040dc11b9
code: GitHub repository cited as [24] in the paper (not read)
read: full
read_parts: [§I–IV, Tables 1–4, Fig. 1–5, GNN case; §V LPU part skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Measure run-to-run variability from float non-associativity
in GPU parallel sums and PyTorch kernels, and the cost of deterministic alternatives.
Metrics: scalar V_s = 1 − |f_ND/f_D|; arrays: relative mean variation and the share of
differing elements V_c (§II).

**How it works.** Six CUDA/HIP sum variants (§III-A, Table 2): atomicAdd only (AO,
non-det), block tree + atomicAdd of partials (SPA, non-det), two kernels with the final
sum on CPU (TPRC, det), single pass with a retirement counter and a last-block tree
(SPTR, det) or sequential finish (SPRG, det), CUB (CU, det). OpenMP: `ordered` gives a
deterministic reduction on CPU (Table 3), but not across teams on devices.

**Results, with their conditions.**
- Table 4, 100 sums of 4,194,304 FP64 values, 10 runs: V100: SPA 6.456 ms, SPTR 6.469
  (−0.2%), TPRC 6.491 (−0.5%), CU 6.877 (−6.5%), AO 872 ms. GH200: SPA 3.019, CU 3.155
  (−4.5%), TPRC 3.226 (−6.9%), SPTR 3.254 (−7.8%). MI250X: TPRC fastest (6.275), SPA
  −1.9%. Conclusion: "no reason to calculate a parallel sum using nondeterministic
  atomicAdd operations, as the performance benefit is marginal at best".
- Variability of SPA tends to a normal distribution; AO does not (Fig. 1–2); max |V_s|
  grows like √n for U(0,10) inputs.
- PyTorch on H100: scatter_reduce and index_add (the GNN message-passing primitives) give
  V_c near 1 for many shapes (most runs differ); a GraphSAGE model on Cora trained 1,000
  times ends with 1,000 different weight sets (§IV). A deterministic scatter_reduce was
  unavailable (runtime error) despite the documentation.

**Limits.** GPU only; one-dimensional sums; timing excludes transfers; the LPU part is
vendor work (authors from Groq). The deterministic sums fix the tree; they are not
order-free accumulators (no exact or binned variant tested).

**Takeaways for Everygraph.**
1. For plain reductions, a fixed tree costs 0–8% against atomics on modern GPUs. That
   matches our CPU stance: fixed reduction blocks for per-node work, exact accumulators
   for globals. If GPU kernels come (m9-05), use a fixed tree or integer atomics, never
   float atomics.
2. GNN aggregation = our pull/push sums: scatter-add with float atomics is the failure
   mode R5 forbids. A citable, recent measurement that it changes results in practice
   (1,000 of 1,000 training runs differ).
3. Their V_c and relative-variation metrics are a cheap way to report the size of
   differences in `fast` mode (ADR 0014 "not promised") instead of only "hash differs".

**Safe claims and do-not-claim.** Safe: "deterministic GPU sums were within 0.2–7.8% of
atomic-based ones (Shanmugavelu et al. 2024, V100/GH200/MI250X)". Do not claim this for
scatter/segmented sums: they did not time deterministic scatter_reduce.

**Citation leads.** Villa et al. 2009 (Cray XMT CG drift); PyTorch reproducibility notes;
Coll et al. on deep-learning nondeterminism (their [8–10], titles not verified).

**Decision proposed.** monitor; cite in docs for the GPU and GNN cases.
