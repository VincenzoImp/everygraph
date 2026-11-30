---
id: meusel-2015-webstructure
title: "The graph structure in the web — analyzed on different aggregation levels"
authors: Robert Meusel, Sebastiano Vigna, Oliver Lehmberg, Christian Bizer
year: 2015
venue: Journal of Web Science 1(1):33–47, 2015 (extends WWW 2014 companion, DOI 10.1145/2567948.2576928)
doi: 10.1561/106.00000003
record: crossref:10.1561/106.00000003
fulltext: https://vigna.di.unimi.it/ftp/papers/GraphStructure.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2015-meusel-webstructure.pdf sha256:4bfc0939a192036a88d1d016460fce54d1aba1773a5f2df62b964d278fbddb04
code: https://webdatacommons.org/hyperlinkgraph/ (data)
read: partial
read_parts: [abstract, §1–4.4 (data set, extraction, Table with node and arc counts, compression, power-law fitting attempt), §4.4.4 distances skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** The structure (degree distributions, bow tie, components,
distances) of the 2012 Common Crawl hyperlink graph at page, host and pay-level-domain
level.

**How it works.** WebGraph "big" version (more than 2^31 nodes). BV compression in crawl
order.

**Results, with their conditions.**
- Sizes (Table in §3): page graph 3,563 M nodes, 128,736 M arcs; host graph 101 M nodes,
  2,043 M arcs; PLD graph 43 M nodes, 623 M arcs.
- BV in crawl order: 3.52 bits per link, 12.6% of the information-theoretic bound;
  57.5 GB for the page graph (§4).
- A power-law against log-normal comparison on a 1 TB, 40-core machine did not finish in
  seven days (§4.4.1 footnote).
- 20% of pages have in-degree zero because of the crawl seeds (§3).

**Limits.** One crawl; frontier pages included.

**Takeaways for Everygraph.**
1. *WDC page graph is a near-limit u32 test* (3.56 B = 83% of 2^32), as m9-07 already
   says. Today it is blocked first by #169 (2^27 nodes).
2. *Disk and RAM arithmetic for m9-14:* BV 57.5 GB; at our codec's measured 16–23 bits
   per entry on social graphs (DESIGN D4) the page graph would be 257–370 GB per
   direction (arithmetic; web graphs usually compress better, not measured here). The
   host graph (101 M nodes, 2.0 B arcs) fits this machine and is the right first step,
   as m9-14 says.
3. Some analyses at this scale do not terminate even on 1 TB machines; m9-14 must state
   which map questions are tractable.

**Safe claims and do-not-claim.** Safe: the counts and the 3.52 bits/link. Do not claim
our compression of it.

**Citation leads.** Lehmberg et al. WebSci 2014 (PLD graph); Broder et al. 2000 (bow tie);
Common Crawl host graphs (later releases).

**Decision proposed.** adopt (as the data reference for m9-14).
