---
title: Routes past 10^10 edges for frontier kernels, Leiden and the map, each with a measured design or a recorded no-go
milestone: Research
labels: type:experiment, area:engine, P2, risk:high, size:L, later
---
**Goal.** For each of BFS and SSSP (frontier kernels), Leiden and the map build, answer one question: is there a route on one workstation (64–128 GB of RAM, 1–2 TB of disk) to graphs of 10^10 to 10^11 edges that keeps D14, and what does it read per pass? Each answer is a design note with counts and a go, which opens a product issue, or a no-go with its measured blocker.

**Context**
- ROADMAP goal 3 is the target scale: billions of nodes and hundreds of billions of edges on one workstation (REPORT § 6.12). {{#x-scale-00-epic}} covers PageRank and WCC (they scan, and their node state is the only thing in memory), and says frontier kernels, Leiden, triangles and the map have no route at 10^10 edges and more; each gets one only through an issue with a measured design. No issue asked the question until this one.
- Frontier kernels out of core read active lists by offset or scan the data part, whichever reads fewer bytes ({{#f2-15-frontier-out-of-core}}); past RAM their node state and frontier may not fit ({{#rs-02-frontier-residency}}, {{#x-scale-02-external-node-state}}).
- Leiden beyond RAM keeps O(n) state in memory ({{#m4-04-ooc-leiden}}): at 16 B per node about 8 G nodes fit 128 GB (arithmetic). The quotient levels shrink geometrically on social graphs; TeraHAC converges in at most 17 rounds at web scale (r8 § 7, `dhulipala-2024-terahac` § 1.1).
- The map's phases (hierarchy shaping, layout, tiles) are serial in places (r8 § 7; {{#m9-13-server-cartography}}); the WDC 2012 map is {{#m9-14-web-hyperlink-map}}.

**Design.** Counts first, no timing claims: for each kernel, the bytes read per pass and the node state per node, by arithmetic from our measured per-node and per-entry costs (labelled), then a lab run on the largest generated graph this host can hold on disk, forced past RAM, checked bit for bit against the in-RAM result on a smaller graph. Production practice and the measured references first (GBBS and its semi-external results, Graphalytics platforms on graph500-30, TeraHAC); papers second.

**Acceptance criteria**
- [ ] A design note per kernel family (frontier, Leiden, map) with bytes per pass, node state per node and disk per graph at 10^10 and 10^11 edges (arithmetic, labelled), and the route chosen or the blocker named.
- [ ] For each go: a lab prototype past RAM whose result hash equals the in-RAM result, and a product issue filed with its dependencies.
- [ ] For each no-go: the measured blocker recorded in `docs/FINDINGS.md`, and {{#x-scale-00-epic}} updated.

**Depends on** {{#rs-04-fully-external-form}}, {{#m8-08-release}}
