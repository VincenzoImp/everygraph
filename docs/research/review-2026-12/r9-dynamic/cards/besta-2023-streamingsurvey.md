---
id: besta-2023-streamingsurvey
title: "Practice of Streaming Processing of Dynamic Graphs: Concepts, Models, and Systems"
authors: Maciej Besta, Marc Fischer, Vasiliki Kalavri, Michael Kapralov, Torsten Hoefler
year: 2023
venue: IEEE Transactions on Parallel and Distributed Systems 34(6), 2023 (arXiv 1912.12740)
arxiv: 1912.12740
doi: 10.1109/TPDS.2021.3131677
record: crossref:10.1109/tpds.2021.3131677; arxiv:1912.12740v4
fulltext: https://arxiv.org/pdf/1912.12740
local: /home/tux/graphlab/papers/r9-dynamic/2023-besta-streaming-survey.pdf sha256:1ecd906a5a9bc32842780a19eef3624be6c94cfd65a3ff29edb3901ba5aa6b5c
code: none
read: partial
read_parts: [abstract, §1, §2 terminology (batch, snapshot), historical-graph exclusion paragraph, §3 models of dynamic computation (batch-dynamic, sliding window)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen, han-2014-chronos]
cited_by: []
---
**Problem and contract.** Taxonomy of streaming and dynamic graph processing frameworks:
architectures, concurrency of updates and queries, data organization, update types,
models of dynamic computation.

**How it works.** A survey of more than 50 frameworks along those axes (§1–§5).

**Results, with their conditions.** A conceptual split worth recording: *historical*
(temporal) graph systems store all past data to query the graph at any past time;
*streaming/dynamic* systems keep one present state, and their snapshots serve ingestion,
not history (historical-graph paragraph, §2). The survey excludes the historical line.

**Limits.** Excludes historical/temporal analytics; many frameworks are distributed.

**Takeaways for Everygraph.** Everygraph sits on the historical side by construction:
every event keeps its time, and every commit stays readable until compaction. That is
why the right analogues are Chronos/LLAMA/DeltaGraph and the table formats, not the
high-rate streaming stores. A sentence for the m9-04 design note: "segments are history,
not an ingestion buffer".

**Safe claims and do-not-claim.** Safe: "Streaming graph systems keep a present state;
historical graph systems keep all past states (Besta et al., §2)." Do not cite it for
historical-system coverage (excluded there).

**Citation leads.** The framework tables (for coverage of storage designs); Kalavri's
stream-processing work (sliding windows).

**Decision proposed.** adopt the framing; monitor.
