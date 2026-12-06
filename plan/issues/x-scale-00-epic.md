---
title: 0.x epic: scale to 10^11 edges on a workstation
milestone: 0.x · Scale
labels: type:epic, area:engine, P1, later
---
Tracking issue for the later thread "Scale".

**Goal.** The owner's target (REPORT § 6.12): graphs of billions of nodes and hundreds of billions of edges on one workstation with 64–128 GB of RAM and 1–2 TB of disk, and good use of larger servers when they exist.

**What the path covers.** PageRank and WCC first: they scan, and their node state is the only thing in memory. Frontier kernels, Leiden, triangles and the map have no route at 10^10 edges and more yet; each gets one only through an issue of its own with a measured design, and {{#rs-09-past-1e10-edges}} asks the question for frontier kernels, Leiden and the map. **Disk binds before RAM:** today's build writes 25–31 B of scratch per edge (about 2.5–3 TB at 10^11 edges, extrapolation from Friendster), and in-lists double the store; so ingest comes right after the segment lift.

**The path, each step an issue**
| Step | Limit it removes | Issue |
|---|---|---|
| segment lift | 2^27 nodes | {{#f1-03-node-array}} (F1) |
| ingest at 10^11 edges | building the file in bounded memory, and scratch within about 1–2× the output | {{#x-scale-01-ingest-at-scale}} |
| u32 node ids inside | 2^32 nodes | today's design |
| ids beyond 2^32 | more than 4.29 G nodes | {{#m9-07-u64-ids-server-scale}} |
| node state on disk | node state larger than the budget | {{#rs-04-fully-external-form}} (the form), then {{#x-scale-02-external-node-state}} |
| many cores, NUMA, several drives | one socket, one drive | {{#m9-13-server-cartography}} |
| resume inside long phases | restarts from a phase's start | {{#m9-18-map-pipeline-resume}} (the map), {{#x-scale-03-resumable-kernels}} (kernels) |
| the WDC 2012 map | the largest public graph we target | {{#m9-14-web-hyperlink-map}} |
| WebGraph input | gzip text of web graphs | {{#m2-15-webgraph-feature}} |
| a faster codec path | decode cost at scale | {{#m2-17-zstd-fast-path}} |
| node orders as a compaction step | bits per arc and locality of graphs in arrival order | {{#m2-24-bp-ordering}} |

**Exit criteria** (no numeric targets)
- [ ] A graph above 2^32 nodes and a graph of more than 10^11 edges ingest and run PageRank and WCC under a budget, with the guarantees of REPORT § 8.2.
- [ ] Every step above is closed or has a recorded stop with its measured blocker.

**Depends on** 0.1 ({{#m8-08-release}}).
