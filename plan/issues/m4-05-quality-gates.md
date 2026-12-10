---
title: Community quality protocol and references on six graph families
milestone: F3 · Communities and hierarchy
labels: type:infra, area:community, P0, risk:medium, size:M, lab-evidence
---
**Goal.** One routine measures the quality of our partitions and of the reference tools' partitions, on the same graphs, and records the comparison per release. A change of our deterministic output is never silent.

**Context.**
- The official references file has no row for the product Leiden: it holds `leiden-lab`, `leiden-lab-det`, `leiden-gve`, `leiden-networkit` and `louvain-networkit` (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`; audit `issues.md` notes on #61, #259).
- Modularity alone is not evidence of correct communities: it ranks ground-truth communities "in nearly reverse order" (Yang–Leskovec), and high-scoring partitions are rearrangements of shared building blocks (riolo-2020-consistency).
- Seed variance: deterministic Q varies 2–3× more from seed to seed than fast varies from run to run (m1-04 finding 7). A single deterministic run is repeatable, not stable.
- Known gap: on w-karate (34 nodes) the deterministic default is 5.0% below igraph's mean, the quality mode 0.9%; CPM 5.4% and 3.4% (PR #294).
- The protocol is r3's (`r3-communities/synthesis.md` § 3, § 4; T9, T12, T17), checked by the second reading (`coherence.md`).
- Production practice: NetworKit and igraph publish partition-comparison tools and benchmark on LFR; Graphalytics checks outputs against reference outputs; clusim (gates-2019-clusim) gives element-centric similarity.

**Design.** One evaluation routine applied to every partition, ours and the references':
- modularity at γ (and CPM where used), number of communities, disconnected communities, size distribution;
- seed spread over 7 seeds: mean, min, max of Q; element-centric similarity and per-node frustration across seeds (gates-2019); NMI only beside them;
- the fast-vs-deterministic Q gap, stated beside D14;
- well-connectedness: the share of communities with min cut ≤ log10 n (park-2024-wellconnected), on lj and orkut, a sample of 1,000 on Friendster (r3 E6);
- conductance (median) and precision/recall against SNAP's top-5,000 ground-truth groups on lj, orkut and Friendster, reported as agreement with one kind of metadata, not accuracy (peel-2017-metadata);
- planted recovery on LFR and nested SBM across mixing levels, after checking the planted communities are connected (lancichinetti-2008-lfr); Bayan's exact optimum on graphs ≤ 3,000 edges as an oracle calibration;
- an id-permutation and seed check (r10 M7, mcnutt-2020-mirages): permute node ids, change the seed, and report how many regions and pairs keep their meaning.

References with pinned versions, run on this host on the same CSR and preprocessing, thread count stated: NetworKit ParallelLeiden and PLM, igraph Leiden and multilevel, leidenalg, GVE-Leiden (f32 noted). The product Leiden gets its row in the references spec. Graph families from {{#m1-10-graph-families}}: social, web, road, bipartite, weighted, directed.

Gate: a deterministic result is pinned per graph and seed (hash and Q). CI fails when either changes unless the pull request updates the pinned values and adds a FINDINGS line saying why. The comparison with the references is recorded per release, never gated by a fixed ratio (REPORT § 8.2).

**Decisions.** No ADR changes: the protocol is evidence, not a product rule. The pinned-result gate is a check: its row in `docs/checks.md` ("When each check runs") comes with it. A gap is a finding with a cause and an issue, never a bar (`docs/WORKER.md` § 1).

**Lane.** The product Leiden is measured through its registry entry, which exists ({{#f3-01-leiden-registry}}'s first box, 2026-12-08), so this issue no longer waits for that issue's other boxes. Quality (`docs/ROADMAP.md`, "F3's and F4's lanes"): the routine under `oracle/` (Python), the references' specs under `bench/specs/`, a workflow file of its own; no crate. The pinned-result gate is a test of `everygraph-community` and is built by the Community lane's block 2 from this lane's routine. The large runs go to the long-run queue.

**Acceptance criteria**
- [ ] The routine gives the same numbers for a partition read from any tool's output (test on oracle partitions against scikit-learn and igraph).
- [ ] The quality table for the six families exists as a result file, with each reference's tool, version, iterations, repetitions and machine named.
- [ ] Small graphs run in a scheduled GitHub-hosted workflow within the free quota; Friendster and the large families run in the coordinator's window.
- [ ] The pinned-result gate fails on a seeded change of one Leiden decision (mutation test) and passes when the values and the FINDINGS line are updated.
- [ ] The w-karate gap and every other recorded gap name a cause or an open issue.
- [ ] "No relabelling at ingest" (FINDINGS § M1-14: block order on input ids against a BP and a random stored order, measured on lj and orkut only) is checked on the web, road and weighted families: Q per stored order with the seed spread; a family where a locality order wins beyond the spread is recorded with an issue (2026-12-06)

**Depends on** {{#m1-10-graph-families}}
