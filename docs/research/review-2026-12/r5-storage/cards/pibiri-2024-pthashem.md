---
id: pibiri-2024-pthashem
title: "Parallel and External-Memory Construction of Minimal Perfect Hash Functions With PTHash"
authors: Giulio Ermanno Pibiri, Roberto Trani
year: 2024
venue: IEEE Transactions on Knowledge and Data Engineering 36(3), 1249–1259
doi: 10.1109/TKDE.2023.3303341
arxiv: 2106.02350
record: crossref:10.1109/TKDE.2023.3303341
fulltext: https://arxiv.org/abs/2106.02350 (v2, 6 Aug 2023)
local: /home/tux/graphlab/papers/ingest-query/2023-pibiri-pthash-parallel-em.pdf sha256:c6c65ba940c86fbd58a45ff1392df935310355e98dfa25bf6c6cd3983b5be060
code: https://github.com/jermp/pthash @ aea56137938e03b0b35ebd046f917b0d73169ce1 (MIT; code not read)
read: full
read_parts: [§1–6, Algs. 1–3, Tables 1–5, Figs. 1–4, appendix (proof of Theorem 1), references]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [lehmann-2026-mphfsurvey]
---
**Problem and contract.** Build a PTHash minimal perfect hash function (MPHF) for a set of n
distinct keys in four settings: sequential or parallel, internal or external memory (§1).
The output is the same kind of structure as sequential PTHash: a compressed pilot table P
and an Elias–Fano `free` list for the remap. Lookups need no keys. Duplicate keys are an
error the build checks for, not something it removes.

**How it works.** Alg. 1: Map, Merge, Search, Encode.
- *Map* (§3.1): hash each key to a pair ⟨bucket id, 64-bit hash⟩ (q = 12 bytes with a 4-byte
  id). Skewed buckets: about 60 % of keys into 30 % of m = ⌈c·n/log2 n⌉ buckets. Pairs are cut
  into K blocks, each sorted by (id, hash). A block is either one thread's share (internal
  memory) or one memory-full run flushed to disk (external memory, §4.3: blocks of ⌈M/q⌉
  pairs, so K = ⌈q·n/M⌉ files).
- *Merge* (§3.2): a K-way heap merge by (id, hash) groups each bucket's hashes. Equal hashes
  are adjacent, so one scan detects duplicate keys and 64-bit hash collisions. Buckets go
  into L buffers by size (L < 40 at billions of keys), written to L files when memory is
  full, so Search reads buckets sequentially from largest to smallest.
- *Search* (§3.3, Alg. 2): a bitmap `taken` of N = ⌈n/α⌉ bits; for each bucket try pilots
  k = 0, 1, 2, … until all its keys land on free slots at (h(x) ⊕ h(k)) mod N. Expected time
  O(n^(1+Θ(α/c))) (Theorem 1, appendix), so it is superlinear in n.
- *Parallel search* (§4.1, Fig. 2): K threads take consecutive buckets (thread i takes
  bucket j with j mod K = i). Each thread tries pilots against the current bitmap and
  pauses on the first pilot that fits; threads commit strictly in bucket order through a
  shared turn counter (busy waiting, no locks). A paused thread re-checks after each commit.
- *HEM* (§5.1): the folklore alternative. Partition keys by hash into parts of about
  b = 5·10^6 keys, build each part independently with ⌊m/r⌋ buckets so the total bucket
  count matches the unpartitioned function.
- *External memory* (§4.3): Map and Merge spill to disk; `taken` (N/8 bytes) and the
  positions array always stay in RAM; pilots ⟨id, pilot⟩ are buffered, spilled and merged
  by id at the end.
- *Encode* (§3.4): new partitioned compact (PC) coding: blocks of 256 pilots at the
  block's maximum bit width, plus an offset array; two memory accesses, no branch.

**Results, with their conditions.** Machine: Intel i9-9900K, 8 cores at 3.6 GHz, 64 GB DDR3,
inputs on a 5,400 rpm HDD; disk cache cleared before each build, so construction includes
reading the keys cold from disk (§5 methodology). Builds: mean of 3 runs. Lookup: one core,
every input key, keys in RAM (in 8 GB batches for the large sets), warm structure, mean of
5 runs. PTHash parameters α = 0.94, c = 7.0. Datasets (Table 3): real strings, UK2005 URLs
(39.5 M, avg 71 B), ClueWeb09-B URLs (49.9 M), GoogleBooks 2-grams (666 M, 17 B), TweetsKB
IDs (1.98 G, 19 B), ClueWeb09-Full URLs (4.78 G, 67 B), GoogleBooks 3-grams (7.38 G, 23 B).
No peak memory or I/O volume is measured; memory is given only as formulas.
- Internal memory, Table 4: GoogleBooks 2-gr, PTHash (PC) 410 s sequential, 156 s at 8
  threads (2.6×), 2.67 bits/key, 69 ns lookup; PTHash-HEM (PC) 167 s sequential, 34 s at 8
  threads (4.9×), 2.67 bits/key, 80 ns. EF coding: 2.38 bits/key, 121 ns (PTHash) and 159 ns
  (HEM). D-D coding: 2.97 bits/key, 63 ns. HEM costs 10–16 % lookup time on most rows and no
  space (§5.1). On UK2005 URLs: 9 s (5 s at 8 threads), 2.82 bits/key, 49 ns.
- Parallel search used to shrink the function instead (Figs. 3–4): at the sequential c = 7
  time budget, 8 threads allow c = 5, D-D 2.97 → 2.63 bits/key (α = 0.94). With α = 0.99,
  c = 4 and EF: 1.98 bits/key (§5.1).
- External memory, Table 5, budget M = 16 GB of 64 GB ("no appreciable difference" with
  more or less memory, §5.2): GoogleBooks 3-gr (7.38 G keys), PTHash (PC) 163 min (98 min at
  8 threads), 2.56 bits/key, 143 ns lookup; PTHash-HEM (PC) 87 min (59 min at 8 threads),
  2.57 bits/key, 190 ns. TweetsKB: PTHash-HEM 17 min (10 min at 8 threads). GOV: 180 (108)
  min, 2.23 bits/key, 242 ns; EMPHF 629 min; BBHash γ=1 337 (160) min, 305 ns.
- Memory model (§4.2): internal-memory build peak max{n(q1+2q2)+m·q2, ⌈n/(8α)⌉ + 8m +
  8(⌈n/α⌉−n) + (n+m)q2} bytes, "at most 20n + 8m bytes" for α > 1/2: about 20 bytes/key.
  External memory: M bytes plus the resident bitmap of n/(8α) bytes (about 0.13 bytes/key,
  about 0.98 GB at 7.38 G keys at α = 0.94; our arithmetic).

**Limits.** Authors: partitioned functions are usually 30–50 % slower and 20 % larger (§1,
citing [16], [17]); parallel speedup is eroded by I/O in external memory (§5.2). Ours:
- 64-bit hashes. The paper reports no collision in its runs (§3.2 footnote 4). Our
  arithmetic: the expected number of colliding pairs is about n²/2^65, about 1.5 at
  7.38·10^9 keys and about 0.007 at 5·10^8. The build fails on a collision instead of
  retrying, as far as the paper says.
- The text and the tables disagree in places: §5.1 says HEM takes "170 seconds" where
  Table 4 says 167; §5.2's bullets say "seconds" where Table 5 is in minutes; the bullet
  "3× faster at lookup time (91 vs. 242 ns/key)" against BBHash γ=1 quotes GOV's 242 ns,
  while Table 5 gives BBHash 305 ns. Cite the tables.
- Times include a cold HDD read whose share is not separated; the 8-thread runs use 8
  cores with no SMT. All baselines are given at the authors' suggested parameters only.
- Determinism is not discussed. See the takeaways for what follows from the algorithm.

**Takeaways for Everygraph.**
1. *Deterministic parallel search is possible without parts, by ordered commit.* Our
   reading of Alg. 2 and §4.1: the bitmap only gains bits, so a pilot that fails against an
   earlier bitmap also fails against a later one; with commits in bucket order and a re-check
   after each commit, every bucket gets the same pilot as in the sequential search, for any
   K. The paper does not state this; it follows from the algorithm. It does not apply to
   PtrHash-style cuckoo eviction (our solver), where placing one bucket can evict another, so
   ordered commit would not reproduce the sequential result cheaply. Our independent parts
   of 2^15 keys (ADR 0008 amendment) remain the simpler way to the same property. No change.
2. *The external-memory recipe is the one ADR 0008 already uses, and it is
   budget-independent by construction.* Map to (part, hash) pairs, spill sorted runs, merge
   by key: the merged stream is the same for any number of runs, so the output does not
   depend on M (our inference; the paper only says time did not change). Everygraph's
   spilling dedupe plus per-part solving has the same property. Confirms the 4 GiB design.
3. *Fuse the dedupe into the merge.* PTHash's merge finds duplicates in one scan because
   equal hashes become adjacent. Our dedupe pass (ADR 0008: the ingest bottleneck; first
   pass at about 15 M keys/s in RAM, spilling not yet measured at scale) could emit, per hash
   part, sorted (hash128, first input position) runs; a merge would drop duplicates (keep
   the smallest position, which gives first-appearance ids at any thread count) and hand
   each part straight to the solver. That saves one read of the distinct keys. Where: #m2-07
   follow-up or #m2-25. Cost: one more sort key; risk low; determinism preserved because the
   merge order is total. Cheapest test: on the 65 M hex set, time dedupe + MPHF as today
   against one fused pass, interleaved A/B, same budget; keep the fused path only if it is
   ≥ 15 % faster at 16 threads.
4. *Partitioning is faster for a superlinear search.* HEM is 2.45× faster sequentially and
   4.9× at 8 threads on 666 M keys (Table 4), at no space cost when the total bucket count
   is held. This supports our small parts. Our solver has near-linear expected time per part,
   so the gain there comes from cache locality, not from the n^(Θ(α/c)) term.
5. *Scale check, not like with like.* PTHash-HEM: 666 M real strings, cold from HDD, 8
   threads, 34 s, MPHF only (Table 4). Ours: 500 M 20-byte keys, 16 threads, 76.4 s for the
   whole dictionary (dedupe, MPHF, slot→id, key store) under a 4 GiB budget (ADR 0008
   official re-run). Different machines, threads, inputs and scope; no conclusion on speed.
   Memory: PTHash's internal build needs about 20 bytes/key, about 10 GB at 500 M keys
   (our arithmetic), so it would have to run in its external mode under our 4 GiB budget.
6. *Pure Rust.* None. The `pthash` crate (0.4.0, GPL-3.0-or-later, Software Heritage) is a
   binding to the C++ library; the C++ library is MIT. Not usable in our core (no C/C++).
7. *Encoding idea.* PC coding (per-256 bit width) is an option only if we ever compress
   pilots; with 8-bit pilots (PtrHash construction) the pilot array is already one byte per
   bucket. No action.

**Safe claims and do-not-claim.** Safe: "PTHash-HEM built an MPHF for 7.4·10^9 strings in
59 minutes at 8 threads with a 16 GB memory budget, 2.57 bits/key, reading from an HDD
(Table 5)"; "partitioning made the PTHash build 2.45× faster on 666 M keys at equal space
(Table 4)"; "the parallel search commits pilots in bucket order (§4.1)". Do not claim: that
the paper proves or tests thread-count independence (it is our inference from the
algorithm); that its times exclude I/O (they include a cold read); the §5.2 bullet
comparisons that contradict Table 5; peak-memory figures (only formulas are given). The
earlier review's "PTHash-HEM (7.4·10^9 strings, 16 GB budget, HDD)" is correct (Table 5,
§5.2); its venue "TKDE 2024" is correct per Crossref (36(3), March 2024).

**Citation leads.** Botelho, Pagh and Ziviani, "Practical perfect hashing in nearly optimal
space" (Inf. Syst. 2013, 10.1016/J.IS.2012.06.002): the HEM scheme and the 30–50 % /
20 % partition cost figures. Belazzougui et al., EMPHF, cache-oblivious peeling (DCC 2014,
10.1109/DCC.2014.48). Genuzio, Ottaviano, Vigna, GOV (SEA 2016; Information and Computation
2020): external, parallel static functions; Sux4J. Dietzfelbinger and Walzer, dense peelable
hypergraphs (ESA 2019). Citers (Crossref count 13 on 2026-11-30) not chased; likely PHOBIC,
PtrHash, the 2026 survey, SSHash-family k-mer dictionaries.

**Decision proposed.** monitor, plus one experiment for #m2-07/#m2-25: the fused
dedupe-and-partition pass (takeaway 3). The paper confirms ADR 0008's external-memory
pattern and gives no method that beats our size/build/query trade-off at 500 M keys.
