---
title: Friendster map hierarchy: memory and size on disk of the stored levels
milestone: F3 · Communities and hierarchy
labels: type:experiment, area:community, P0, risk:low, size:S
---
**Goal.** The Friendster hierarchy and its map tree are stored with memory that does not grow with the levels, under a budget below the in-RAM need, and their sizes and peaks are recorded.

**Context.** The last acceptance criterion of {{#m4-06-hierarchy-artifact}}: the Friendster map hierarchy is written with memory that does not grow with the number of levels, and its size on disk is reported against the tracer's 42.5 GB (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` row 14). It needs more memory than the 8 GB of an implementation agent, so it runs in the coordinator's window. On lj and orkut (exploratory, PR #268) the writer's reserved peak is below Leiden's, and the files are 3.8× and 4.8× smaller than the lab's layout of the same levels.

**Lane.** An experiment (`experimenter`, Opus medium: it only counts) in the long-run queue, under the limits its boxes name; it changes no code. Its third box waits for the Community lane's block 2 ({{#f3-01-leiden-registry}}'s tight plan with {{#m4-19-leiden-thread-budget}}) or block 4 ({{#m4-04-ooc-leiden}}). F4's {{#m5-17-coordinate-precision}} reads its tree.

**Acceptance criteria**
- [ ] `leiden_bench encode` and `leiden_bench run --source mmap --hier FILE` on Friendster (the commands of PR #268), under `MemoryMax=48G`: Leiden's and the writer's reserved peaks, the anonymous peak of the process, the file's bytes, and the time of each table read, cold and warm.
- [ ] The map tree of {{#m4-07-map-hierarchy}} (PR #285) on Friendster under `MemoryMax=16G`: `map_bench --mmap STORE --threads 16 --store FILE --export DIR` (the commands of PR #285; the example was deleted by PR #795: `git show ffc6c8bf4^:crates/everygraph-community/examples/map_bench.rs`, or the product's map command once {{#f4-04-map-entry-points}} builds it): the build's reserved peak and the anonymous peak of the process, the stored map's bytes against the tracer's map-shaped 42.5 GB, `everygraph verify --deep` intact, and the lab layout (`9f0476a5d069:lab/e-map/gmap layout --hier DIR`) placing every parent under 16 GiB. This closes the last criteria of {{#m4-07-map-hierarchy}}.
- [ ] The map on Friendster under `MemoryMax=16G`: today it needs 25.3 GB anonymous on 1 thread and 26.6 GB on 4 threads (2026-12-06, comment on #182), so it waits for a Leiden that holds less ({{#f3-01-leiden-registry}}'s tight plan and shared tables, or {{#m4-04-ooc-leiden}} beyond RAM)

- [ ] The numbers are in FINDINGS with their result file, and `everygraph verify --deep` finds the file intact

**Depends on** {{#m4-06-hierarchy-artifact}}, {{#f0-02-one-node-array}}, {{#f0-08-leiden-variants}}, {{#f3-01-leiden-registry}}
