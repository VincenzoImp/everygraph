---
id: wattenberg-2016-tsne
title: How to use t-SNE effectively
authors: Martin Wattenberg, Fernanda Viégas, Ian Johnson
year: 2016
venue: Distill 1(10)
doi: 10.23915/distill.00002
record: openalex:W2542768043
fulltext: https://distill.pub/2016/misread-tsne/ (CC BY 2.0)
local: /home/tux/graphlab/papers/r10-users/2016-wattenberg-tsne.html sha256:fc0fc797b11ef2bd4cf74aeeb296a07f74bb91b557b4b8ec0af5df75ce441c7d (HTML, text extracted to txt/2016-wattenberg-tsne.txt; interactive figures not run)
read: full
read_parts: [all text sections 1–6, conclusion; figures seen only as described in the text]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [hograefer-2020-maplike]
---
**Problem and contract.** An explanatory essay on misreading t-SNE plots, using synthetic data
with known structure. No user study.

**How it works.** Runs of t-SNE (tsnejs) on Gaussians, lines, nested clusters, knots, at
several perplexities and step counts; the reader compares the plot with the known truth.

**Results, with their conditions.**
- Hyperparameters change the picture; runs stopped early give "pinched" shapes (§1).
- "Cluster sizes in a t-SNE plot mean nothing": clusters 10× apart in spread look the same size
  (§2).
- "Distances between well-separated clusters … may mean nothing"; no single perplexity shows
  global geometry when cluster sizes differ (§3).
- Random noise can look clustered at low perplexity (§4).
- Topology may need several plots; some runs break a knot into pieces (§6).

**Limits.** About t-SNE only; illustrative, not measured; no readers tested.

**Takeaways for Everygraph.**
- *Everygraph's map avoids two of the six traps by construction*: disc area is exact (count),
  and the layout is deterministic (D17). It shares the third: distance between top regions
  means little (D17's own measurement). The caption should say both what is exact (area,
  nesting, counts) and what is not (distance between unrelated regions). Saying what is exact
  is a cheap way to earn calibrated trust.
- *Determinism is not stability.* One deterministic picture hides how much the picture would
  change under a different but equivalent input (node order, a seed in Leiden). The essay's
  practice — look at several runs — maps onto a metamorphic check (mcnutt-2020-mirages): permute
  node ids, recompute, compare sibling placement. Where: an issue under `plan/issues/` (lab
  experiment, small). Test: rank correlation of sibling positions across 5 permutations on lj.
- *"Noise can look like clusters"* is the visual form of the resolution-limit and
  random-graph-communities point m5-12 already plans for the docs.

**Safe claims and do-not-claim.** Safe: "for t-SNE, cluster sizes and between-cluster distances
can be meaningless". Do not transfer to Everygraph's disc packing without measuring (area there
is exact by design).

**Citation leads.** Kobak & Berens 2019 (art of using t-SNE); McInnes UMAP docs on
interpretation; Chari & Pachter 2023 ("specious art" of single-cell embeddings).

**Decision proposed.** adopt (caption wording: list what is exact; plus a permutation-stability
lab check).
