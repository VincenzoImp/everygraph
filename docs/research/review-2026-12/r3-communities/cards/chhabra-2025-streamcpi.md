---
id: chhabra-2025-streamcpi
title: Partitioning Trillion Edge Graphs on Edge Devices
authors: Adil Chhabra, Florian Kurpicz, Christian Schulz, Dominik Schweisgut, Daniel Seemaier
year: 2025
venue: SIAM SEA/ACDA proceedings 2025 (DOI below); arXiv 2410.07732
doi: 10.1137/1.9781611979084.6
arxiv: 2410.07732
fulltext: https://arxiv.org/pdf/2410.07732
local: /home/tux/graphlab/papers/r3-communities/2025-trillion-edge-devices.pdf sha256:9bd7328893aecafc8ee7c974753283dd12c5a0968351ae4bba75e9c422ecbabb
code: github.com/KaHIP/CompressedStreamingGraphPartitioning (not read)
read: full
read_parts: [whole arXiv v1: §1–§5.3, Algorithm 1, Tables 1–2, Figs. 1–5]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [akhremtsev-2014-semiexternal]
cited_by: []
area: r3-communities
---
**Problem and contract.** One-pass streaming partitioners (Fennel) still keep an O(n) block-assignment array; shrink it.

**How it works.** Store the assignment array run-length compressed (run heads plus a learned compressed bit vector, la_vector, made appendable); optionally bias Fennel toward the previous node's block (κ) to lengthen runs; alternative: an external-memory priority queue with time-forward processing.

**Results, with their conditions.** Test set (orkut to webbase): κ = 20 uses 9.7× less memory than the plain array at 1.5× the time and, because the inputs have high id locality, cuts 76% fewer edges; κ = 1 uses 2.2× less memory at 8.2× the time; the external PQ uses 5.8× less memory at 12× the time. Raspberry Pi 5 (8 GB): uk-2014, clueweb12, gsh-2015 and generated 1-trillion-edge graphs, where the plain array runs out of memory.

**Limits.** One-pass Fennel quality (far below multilevel; TeraPart measured HeiStream 3.1–14.8× worse); compression depends entirely on id locality; the κ bias would lose quality on low-locality orders (authors' note).

**Takeaways for Everygraph.** For the owner's budget concern: O(n) state that follows storage locality (community ids on locality-rich graphs) can be held compressed, trading time for memory smoothly; on Friendster, whose ids carry no locality (§ 1.4 of the synthesis), runs would be short and the gain small [I]. Time-forward processing is the textbook fully external fallback at 12× the time. Neither changes the Leiden design now.

**Safe claims and do-not-claim.** Safe: "run-length compressing the O(n) assignment array cut streaming-partitioner memory 2.2–9.7× at 1.5–8.2× the time on high-locality inputs". Do not claim it for modularity clustering or for low-locality graphs.

**Citation leads.** HeiStream (Faraj & Schulz 2022, pending); CluStRE (chhabra-2025-clustre); Fennel (Tsourakakis 2014).

**Decision proposed.** monitor (r1-ooc for compressed O(n) state).
