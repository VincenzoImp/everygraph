---
title: Frontier and bucketing primitives: the frontier loop and the buckets written once, bodies that return an error, one union-find
milestone: F0 · Rework to the new design
labels: type:feature, area:algorithms, P0, risk:medium, size:L
---
**Goal.** The frontier loop that four kernels repeat lives once in the edge-map framework, and so do the buckets that k-core and SSSP each keep. Bodies return their error instead of storing it in a shared mutex. Union–find exists once.

**Context**
- The "list the next frontier, clear, repeat" idiom is written four times: BFS (`crates/everygraph-kernels/src/traversal.rs` l. 144, 169), SCC (`scc.rs` l. 398), SSSP (`sssp.rs` l. 161–175) and k-core (`kcore.rs` l. 373–424) (r11 synthesis § 3.1 fact 7; `docs/research/review-2026-12/r2-kernels/primitives.md` § 2 item 2).
- Errors inside parallel bodies are captured in a `Mutex<Option<Error>>` (`kcore.rs` l. 247, and SSSP; primitives.md § 2 item 6).
- `unite` is written twice: `components.rs` l. 74 and `crates/everygraph-community/src/level.rs` l. 1232.
- GBBS's BFS is about 40 lines because `edgeMap` owns these idioms (Ligra `ligra.h` l. 236–271; gbbs `vertex_subset.h`; REPORT § 6.4). A registry shortens the wiring; only primitives shorten the kernels.
- Bucketing already has two users: k-core's peeling (`kcore.rs`) and SSSP's buckets (`sssp.rs`). GBBS owns it once as Julienne (Dhulipala, Blelloch and Shun, SPAA 2017): nodes in buckets by an integer priority, the lowest non-empty bucket processed next, moves between buckets batched. ADR 0012 lists it among the primitives.

**Design.** The primitives of REPORT § 6.4 items 2 and 6, in the simplest form that serves today's four kernels:
- a frontier layer above the drivers: a node subset (today's `NodeSet`/`NodeList`), a "for each round" combinator that owns the listing and clearing, and the direction switch of BFS, offered only to kernels whose answer is unique (BFS, components, k-core, SCC, SSSP distances; never to float kernels, whose order of additions would change);
- bodies that return `ControlFlow<Error>`, so the framework stops a pass at the first error and returns it;
- one `unite`, public in the framework, used by components and by Leiden;
- a bucketing primitive over the frontier layer (Julienne's interface: get the next bucket, update the buckets of a set of nodes), used by k-core's peeling and SSSP's buckets. Its order of processing within a bucket does not change either kernel's answer (unique answers, ADR 0014).

Each kernel keeps its own rule (BFS's deterministic parent, SSSP's relaxation, k-core's degree updates) and drops the loop and the buckets around it. The other primitives of § 6.4 (public edge-balanced hub splitting, a deterministic group-by, sorted-list intersection) land with their second user ({{#m3-08-triangles}}, label propagation), not here.

**Acceptance criteria**
- [ ] BFS, SCC, SSSP and k-core use the frontier layer; `rg 'list_into' crates/everygraph-kernels/src --glob '!edge_map/*'` finds no kernel loop of its own
- [ ] `rg 'Mutex<Option<' crates/everygraph-kernels/src crates/everygraph-community/src` finds nothing
- [ ] One `unite` in the workspace
- [ ] k-core and SSSP use the bucketing primitive; neither keeps buckets of its own (code read in the pull request)
- [ ] The determinism grid and the oracle corpus give the same hashes as before, on every source and thread count
- [ ] An interleaved A/B per ported kernel, before and after, orkut and twitter-sym at 16 threads (exploratory, ratios with intervals in the pull request); kernel lines before and after
- [ ] Tier-2 review (kernels and parallel state)

**Depends on** {{#f0-01-sources}}, {{#f0-02-one-node-array}}
