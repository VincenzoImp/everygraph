---
id: brisaboa-2009-k2trees
title: "k²-trees for Compact Web Graph Representation"
authors: Nieves R. Brisaboa, Susana Ladra, Gonzalo Navarro
year: 2009
venue: SPIRE 2009 (LNCS 5721)
doi: 10.1007/978-3-642-03784-9_3
record: openalex:W1582690601; crossref:10.1007/978-3-642-03784-9_3
fulltext: https://users.dcc.uchile.cl/~gnavarro/ps/spire09.1.pdf
local: /home/tux/graphlab/papers/storage/2009-brisaboa-k2trees.pdf sha256:85509b573d96875bd7dc0a4a4f36b81df49e98840e8268a91cac9d6ecc5cd2db (text: /home/tux/graphlab/papers/storage/txt/2009-brisaboa-k2trees.txt)
read: full
read_parts: [§1–7, Fig. 1–3 incl. Tables 3(a), 3(b), 3(f)]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: [besta-2018-compressionsurvey, carmona-2026-k2treedfs, chen-2023-compressgraph, xu-2024-laconic]
---
**Problem and contract.** The k²-tree is a static, lossless, in-memory representation of the
adjacency matrix. It answers direct neighbours, reverse neighbours, a single edge, and range
queries with one structure (§2.1, §6). Out-lists come out sorted. There is no parallelism and
no external memory.

**How it works.** An MX-quadtree splits the matrix k×k at each level. One bit per node shows
whether a submatrix is non-empty. The upper levels form a bitvector T with rank support, and the
last level forms a bitvector L. child_i(x) = rank(T,x)·k² + i (Lemma 1). A row query goes down
k children per level, and a column query goes down the transposed k children (Fig. 2). A hybrid
variant uses k=4 at the top levels and k=2 below (§4). The worst-case size is
k²m(log_{k²}(n²/m)+O(1)) bits (§3.1). The paper describes a linear-time build from the matrix or
from adjacency lists with n cursors, in about the final size (§3.4). It gives no measured build
time or build memory.

**Results, with their conditions.** Machine: 2 GHz Xeon (8 cores), 16 GB, gcc -O9, single thread
(§5). Web graphs only: CNR, EU, Indochina, UK-2002. Space with a 5% rank overhead: 3.3–5.3 bpe,
4.22 on UK (§5.2). On EU, 2×2 gives 5.21 bpe with 2.56 µs per direct neighbour and 2.47 µs per
reverse neighbour. 4×4 gives 7.22 bpe with 1.47/1.42 µs (Table 3(b)). The time per neighbour is
measured by fetching the lists of *all* pages in random order, divided by m. So it is a full-scan
cost in random order, about 2.5 µs per edge in 2009. Whole list vs "Smaller" (Asano):
0.048 ms/page vs 2.34 ms/page on CNR (Table 3(f)). The baselines are WebGraph×2 and RePair×2,
which store graph plus transpose. Those are faster but larger (Fig. 3(d)).

**Limits.** Authors: no worst-case bound better than O(n) per row. The uniform-distribution
average is O(√m) (§3.3). Ours: (a) web graphs with URL order only. The space depends on clustering,
and social graphs with random-like ids get no measurement here. (b) No build time, so no
break-even can be computed from this paper. (c) A full scan at microseconds per edge is about
three orders of magnitude slower than a sequential CSR or Stream-VByte scan. That comparison
rests on general knowledge of CSR scans (about 1 ns per edge on current CPUs), not on this paper,
and the machines are 17 years apart.

**Takeaways for Everygraph.** (1) It is the only structure here where one copy serves both out- and
in-adjacency at the same cost (Table 3(b), direct ≈ reverse). It could replace a stored transpose
for *point* reverse queries on clustered graphs. (2) It is not a candidate for the kernel path:
PageRank-style full scans are microseconds per edge (but see carmona-2026-k2treedfs for a
depth-first layout that scans at about 9 ns per edge). (3) Pure Rust and wasm are easy:
bitvectors plus rank (sux-rs already has rank). The build is deterministic. Cheapest falsifiable
test: build a 2×2 k²-tree of twitter-sym and Friendster in input order (offline, 8 GB limit).
Compare bpe with the .eg out-list plus in-list bits per entry. If it is not below the sum, drop it.

**Safe claims and do-not-claim.** Citable, with conditions (2 GHz Xeon, one
thread, four URL-ordered web graphs): 3.3–5.3 bits per edge with a 5% rank overhead, and
direct and reverse neighbour lists at about the same cost, 2.56 and 2.47 µs per neighbour
on EU at 2×2 (Table 3(b)); those times are full scans in random order divided by m. Do not
claim: any build time or build memory (none measured), any result for social graphs, or a
comparison with CSR from this paper (the CSR figure in the card is our estimate).

**Citation leads.** Journal version: Brisaboa, Ladra, Navarro,
"Compact representation of Web graphs with extended functionality", Inf. Syst. 2014
(10.1016/j.is.2013.08.003), likely with build times. Claude–Navarro TWEB 2010 (the RePair
baseline). Citers here: besta-2018-compressionsurvey, carmona-2026-k2treedfs,
chen-2023-compressgraph, xu-2024-laconic.

**Decision proposed.** reject as primary storage. monitor as an optional reverse-index for
web-like, clustered graphs, pending the bpe test on our social graphs.
