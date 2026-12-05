---
title: LDBC Graphalytics: every algorithm on every dataset of the official set
milestone: G · Graphalytics
labels: type:feature, area:bench, P1, risk:medium, size:L, later
---
**Goal.** Everygraph runs the full Graphalytics suite on one machine: all six algorithms on every official dataset up to graph500-30 (447 M nodes, 17 B edges), which does not fit in this host's 61 GB. Not to win on time against clusters: to be a valid, fully disclosed entry (owner, 2026-11-26).

**Context**
- REPORT § 9.2: a breadth campaign beside 0.1, not a gate; it starts when its dependencies close (f2-06 ingest, the segment lift, CDLP, LCC). Its code is mostly F1–F2 work, listed in **Depends on**. Vendors use Graphalytics as marketing and no audited results exist (r6 § 7).
- Today every operation is refused above 2^27 nodes (audit C1); graph500-30 has 2^30 node ids. The segment lift removes that ({{#f1-03-node-array}}; r8 E1 ran 2^29-node WCC and PageRank in memory). The index passes one 1 GiB section at about 0.57 B nodes (D-22, {{#m2-32-large-sections}}).
- A directed file with in-lists streams only components today (audit C4, L6): {{#f2-02-directed-streams}}.
- {{#m1-20-ldbc-graphalytics}} validated kernels against reference outputs and recorded the run rules from specification v1.0.5 (§ 2.2.3, § 2.5.3, § 3.2.1).
- LDBC does not audit Graphalytics results; it runs competitions with full disclosure (`docs/research/sota-review-2026-11.md` S14).

**Design**
- Production practice: the Graphalytics platform driver interface, as the GraphBLAS (LAGraph) reference platform implements it.
- Six algorithms with Graphalytics semantics: BFS, PageRank (f64, fixed iterations, the specified dangling-node rule), WCC, CDLP ({{#m4-09-label-propagation}}: initial label = vertex id, ties to the smallest label), LCC (directed and undirected definitions, {{#m3-08-triangles}}), SSSP (weighted datasets only).
- Graphalytics' file format (`.v`, `.e`, `.properties`) read by the ingest.
- A platform driver (load, run, write output) outside the product crates; licence and location decided in the PR.
- The run rules as recorded by {{#m1-20-ldbc-graphalytics}}: three runs per algorithm and graph; the specification's time limit per size class, a timeout reporting the limit as its time; per run T_l, T_p, T_m, SLA breach (timeout or failed validation), EVPS = (n + m) / T_p. "LDBC Benchmark Result" is never used.
- Datasets and disk planned before the first large run: every official dataset in `datasets/datasets.toml` with its download size; for graph500-30, the `.eg` size and the build's scratch estimated first from bytes per edge (labelled estimates), and the build refused by the preflight if the drive cannot hold them.
- The work under the driver is in the track's own issues: datasets and their ingest ({{#g-01-datasets-ingest}}), BFS and SSSP past RAM ({{#g-02-traversal-past-ram}}), LCC past RAM, the known weak case of random access to many lists ({{#g-03-lcc-past-ram}}; {{#m1-17-chunked-hub-records}} measured where chunked hub records gain). CDLP is built in F2 ({{#m4-09-label-propagation}}).

**Acceptance criteria**
- [ ] A table "dataset × algorithm → completed, T_p, T_m, validated, SLA" for the full official set on this host, with result files under `bench/results/`. SLA failures are reported with their cause and an issue.
- [ ] Every output validated by the Graphalytics validator and by `everygraph-oracle ldbc` before a time is reported.
- [ ] Each published run has the full disclosure of the specification (v1.0.6-draft § 3.4): target scale, environment, versions, non-default options, T_p, T_m and SLA per run, with Graphalytics' own summaries.
- [ ] A same-host run of the LAGraph reference platform on the S and M datasets beside ours, like for like; dropped if it does not run here in two days, with the reason recorded.
- [ ] "These are not LDBC Benchmark Results" wherever the results appear; the table feeds {{#m8-03-public-benchmarks}}.

**Depends on** {{#g-01-datasets-ingest}}, {{#g-02-traversal-past-ram}}, {{#g-03-lcc-past-ram}}, {{#f1-03-node-array}}, {{#m2-32-large-sections}}, {{#f2-02-directed-streams}}, {{#m3-08-triangles}}, {{#m4-09-label-propagation}}, {{#f1-08-cli-planner}}

**Informs it, does not block it.** {{#m1-17-chunked-hub-records}} (no chunks in version 1; LCC on hub lists past RAM may need a later codec value).
