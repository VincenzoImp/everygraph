---
id: iyer-2021-tegra
title: "Tegra: Efficient Ad-Hoc Analytics on Evolving Graphs"
authors: Anand Padmanabha Iyer, Qifan Pu, Kishan Patel, Joseph E. Gonzalez, Ion Stoica
year: 2021
venue: NSDI 2021
record: usenix:nsdi21/presentation/iyer (no DOI)
fulltext: https://www.usenix.org/system/files/nsdi21-iyer.pdf
local: /home/tux/graphlab/papers/dynamic/2021-iyer-tegra.pdf sha256:da2220ecc7130a59e2cd8bf21467a8b16d7da568d7f67b7909f39c6db11aea4a
code: none checked
read: partial
read_parts: [abstract, §1, §2 limitations of earlier systems, §3 Timelapse abstraction, state-store overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: [han-2014-chronos, mcsherry-2013-differential, vora-2017-kickstarter, mariappan-2019-graphbolt]
cited_by: []
---
**Problem and contract.** Ad-hoc queries on arbitrary time windows of an evolving graph,
and on many related windows, interactively.

**How it works.** *Timelapse*: the graph is a sequence of immutable snapshots; every
operation on a snapshot yields a new snapshot, and users may create their own timelapses
for what-if analysis (§3). A versioned, distributed graph state store built on
persistent (path-copying) data structures holds both graph versions and intermediate
computation state, which an incremental model reuses across windows (abstract, §1).

**Results, with their conditions.** Up to 30× faster than earlier systems on ad-hoc
window workloads (abstract).

**Limits.** Distributed (Spark/GraphX lineage); in memory.

**Takeaways for Everygraph.**
- *Results as snapshots in the same versioned store* — Tegra keeps computation state in
  the versioned store keyed by snapshot. Everygraph already keeps results as sections
  keyed by graph identity; the missing piece is a key that names "which version" in a
  way that survives compaction (synthesis R1).
- What-if snapshots (user-made changes) are out of Everygraph's scope; views cover
  filtering, not edits.

**Safe claims and do-not-claim.** Safe: "Tegra keeps graph versions and computation state
in one persistent versioned store (NSDI 2021)." Do not quote 30× beyond ad-hoc windows.

**Citation leads.** GraphX; ART-based persistent structures; Graphsurge.

**Decision proposed.** monitor.
