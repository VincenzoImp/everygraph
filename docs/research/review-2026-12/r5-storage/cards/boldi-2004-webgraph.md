---
id: boldi-2004-webgraph
title: "The WebGraph Framework I: Compression Techniques"
authors: Paolo Boldi, Sebastiano Vigna
year: 2004
venue: WWW 2004, pp. 595–602
doi: 10.1145/988672.988752
record: openalex:W1994727615; crossref:10.1145/988672.988752
fulltext: https://vigna.di.unimi.it/ftp/papers/WebGraphI.pdf
local: /home/tux/graphlab/papers/storage/2004-boldi-webgraph.pdf sha256:919c0ac0313924f112668bc971e303924ce1b5a970120dfc55b67d5a2fced5b4
code: https://github.com/vigna/webgraph-rs @ e143cbc8f08e7f2e2fa3d604544e159c2bb674f9 (Apache-2.0 OR MIT) — current Rust heir, read for flags only
read: full
read_parts: [§1–8, Tables 1–8, Fig. 1–2]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [barik-2020-vertexreordering, besta-2018-compressionsurvey, brisaboa-2009-k2trees, carmona-2026-k2treedfs, chen-2023-compressgraph, koohiesfahani-2024-paragrapher, koohiesfahani-2025-pgfuse, li-2025-graphar, mehrotra-2024-graphbenchsok, webgraph-rs-2026, xu-2024-laconic, zhang-2025-frontorder]
---
**Problem and contract.** Lossless in-memory representation of a directed web graph and its
transpose, with sequential scan and random access to successor lists. Nodes are numbered in
lexicographic URL order. Successor lists are sets (sorted, no duplicates); original link order
is lost (footnote 2, p. 597).

**How it works.** Per node x (Table 6, p. 598): outdegree d; reference r ∈ [0, W] to a previous
list S(x−r); a copy list coded as copy blocks (run lengths of the copy bits, last block
implied); extra nodes split into intervals of length ≥ L_min (left extreme as gap from the
previous right extreme minus 2, length minus L_min) and residuals as gaps (first residual
relative to x through ν(z) = 2z or 2|z|−1). All integers use instantaneous codes; residuals use
ζ_k codes (ζ_3 in Table 7). Parameters: window W, maximum reference chain R, L_min. Offsets are
bit offsets, kept for every J-th node; outdegrees of a J-block are stored at the block start so
skipping needs no recursion (§5). Lazy iterators merge intervals, residuals and the masked
reference iterator, so no referenced list is expanded (§6).

**Results, with their conditions.** Java, 2.4 GHz Pentium, 512 MiB RAM, one thread, two web
crawls only (.uk 18.5 M pages / 300 M links; WebBase 118 M / 1 G).
- Size (Table 7, L_min = 3, ζ_3): .uk W=7: R=∞ 2.22 bits/link, R=3 3.00, R=1 3.46; W=1, R=1
  5.05. Transpose W=7: 1.98 / 2.10 / 2.22. WebBase W=7: 3.08 / 3.74 / 4.17; transpose 2.89 /
  3.10 / 3.28. So R=∞→R=1 costs +56 % on .uk but only +12 % on its transpose: the transpose
  lives on intervals, the graph on references.
- Average reference chain at R=∞ is 171–199 lists (.uk), 85–120 (WebBase).
- Access time per link (Table 8, .uk): sequential 198 ns (R=∞), 206 (R=3), 233 (R=1). Random
  access with J=1: 31 237 ns (R=∞), 611 (R=3), 442 (R=1). Random / sequential = 158×, 3.0×,
  1.9×. Transpose R=3: 342 vs 171 ns (2.0×). J=4 offsets (4× smaller offset array) add 18–45 %.
- Compression speed (footnote 2, p. 599): 111 000 nodes/s at W=1, 54 000 at W=7.
Left out: any ablation of intervals alone or references alone; any non-web graph; any order
other than URL order; decode cost in CPU cycles; cold cache; the effect of the code choice
(only ζ_3 reported).

**Limits.** The authors: Java timings, maybe 2× slower than C; comparisons with LINK and
others are across languages and machines. Ours: the gains rest on URL-order locality and
similarity. Social graphs in input order have neither; the paper gives no evidence for them.
Bit-granular codes decode one integer at a time, with branches.

**Takeaways for Everygraph.**
- Point-query cost. WebGraph's own random access is 1.9–3.0× its sequential access at R ≤ 3.
  Everygraph's compressed point queries are 2.1–2.5× slower than raw CSR with no references
  at all. Adding references would multiply the decode work of a point query by up to R+1
  lists. Any copy scheme in `.eg` must cap R at 1–3 and must count the chain in the ADR 0004
  point-query trigger.
- Intervals are cheap to test. They fit the per-node record without cross-list state, so they
  keep D14 and random access intact. Where: `docs/spec/eg-adjacency.md` (a run token). Helps
  only when runs of consecutive ids are common, which needs a locality order (Leiden-DFS or
  BP, `lab/m1-09-hierarchy-order`).
- References and copy blocks: they need W previous lists at decode time and break the
  "no list depends on another" property of `.eg`. Batched decode for scans can keep a
  window; random access cannot.
- Cheapest falsifiable test (offline, no format change): on lj, orkut, twitter-sym and
  Friendster, in input order and in the planned BP order, count (a) entries inside runs of ≥ 4
  consecutive ids and (b) entries coverable by the best previous list within W = 7 under
  R = 1. If (a)+(b) < 15 % of entries in the orders Everygraph will ship, drop both ideas.
- Licence: webgraph-rs is Apache-2.0 OR MIT; the format is documented; reimplementation is
  allowed. No C/C++ needed.

**Safe claims and do-not-claim.** Citable, with conditions (Java, one thread,
2004 Pentium, two URL-ordered web crawls): .uk at W = 7, L_min = 3, ζ_3 is 2.22 bits/link
at R = ∞ and 3.46 at R = 1 (Table 7); random access at J = 1 costs 1.9× sequential at
R = 1 and 158× at R = ∞ (Table 8). Do not claim: these sizes for social graphs or for any
order other than URL order, or that references are cheap for random access.

**Citation leads.** Boldi–Vigna, "Codes for the World Wide Web"
(Internet Math. 2005) and "The WebGraph framework II" (DCC 2004) for ζ codes; LLP, Zuckerli,
"WebGraph: the next generation" (queue). Most paper cards of this review cite it (see
`cited_by`); it is the hub of the local citation graph.

**Decision proposed.** experiment (measurement only, as above). Adopt nothing until the
coverage numbers exist for social graphs in shipped orders.
