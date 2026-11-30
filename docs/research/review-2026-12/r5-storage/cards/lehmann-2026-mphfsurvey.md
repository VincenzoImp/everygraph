---
id: lehmann-2026-mphfsurvey
title: "Modern Minimal Perfect Hashing: A Survey"
authors: Hans-Peter Lehmann, Thomas Mueller, Rasmus Pagh, Giulio Ermanno Pibiri, Peter Sanders, Sebastiano Vigna, Stefan Walzer
year: 2026
venue: ACM Computing Surveys 58(10), 1–36
doi: 10.1145/3797036
arxiv: 2506.06536
record: crossref:10.1145/3797036
fulltext: https://arxiv.org/abs/2506.06536 (v3, 5 Feb 2026)
local: /home/tux/graphlab/papers/ingest-query/2025-lehmann-mphf-survey.pdf sha256:2f83203a7258ccb031217715bf66eb0565b7bb8578210676157a435c49f92a91
code: https://github.com/ByteHamster/MPHF-Experiments @ 8fd76faa296b3543651bc66a6acdc5289b86a182 (GPL, per the survey §9; licence file not checked)
read: full
read_parts: [§1–10, Tables 1–7, Figs. 1–12, app. A–F, reference list; txt copy, figures only as text]
retrieved: 2026-11-30
area: r5-storage
cites: [pibiri-2024-pthashem]   # also cites PtrHash, PHast, Consensus-RecSplit, BBHash: sibling H cards, ids to reconcile
cited_by: []
---
**Problem and contract.** A survey of static minimal perfect hash functions (MPHF): a bijection
from a fixed key set S of n keys to [n], undefined on keys outside S, with no key storage.
Lower bound n·log2(e) ≈ 1.443 bits/key (§1). It sorts methods into three families: through
retrieval (BPZ, GOV, SicHash, ShockHash, MorphisHash; §5), through brute force (bucket
placement: FCH, CHD, PTHash, PHOBIC, PtrHash, PHast; recursive splitting: RecSplit,
SIMDRecSplit, Consensus-RecSplit; §6), and through fingerprinting (BBHash, FMPH, FMPHGO, FiPS;
§7). It adds asymptotics (§8, Table 5) and one shared benchmark (§9, app. C–F).

**How it works.** Shared tools (§3.1): a master hash of 64 or 128 bits makes the build
independent of the key distribution and of key length; partitioning by hash (with prefix sums,
or PtrHash's equal output range per part and a remap of the slots past n); remapping of a
non-minimal function by rank or by a list of free slots (PTHash's way). Bucket placement (§6.1,
Table 2): map keys to buckets with a skewed function, place buckets by falling size, search a
per-bucket seed ("pilot") by brute force, store the seeds in a compressed array. PtrHash stores
one byte per bucket and evicts placed buckets cuckoo-style when no seed in 0..255 works; PHast
uses uniform buckets, fixed-width seeds, no partitions, a small output window per bucket, and
takes the seed with the smallest hash values; PHast+ uses additive placement and bit-parallel
seed tests. Consensus (§6.2) encodes all seeds jointly with backtracking and reaches 1.444
bits/key.

**Results, with their conditions.** One machine for the main results: Intel i7-11700, 8 cores
/ 16 threads, clock pinned at 2.5 GHz, 2 memory channels, L3 16 MiB; GCC 14.2, Rust 1.85;
code state of 12 Oct 2025 (§9 p. 22). Keys: synthetic strings of uniform random length
10–50 bytes, random bytes except 0. Single-threaded; n = 10^8 for the main table. What is
counted: build time from keys in RAM to the finished structure (no I/O, no dedupe: keys are
distinct by construction); query time per key, measured as throughput, warm. No figure or
table reports peak build memory. No claim about determinism appears anywhere in the text.
- Table 6 (app. C, p. 38; bits/key, build ns/key, query ns, L1 misses): PtrHash λ=3.0 linear
  vec 2.990 / 141 / 45 / 1.0; PtrHash λ=4.0 cubic EF 2.118 / 358 / 47 / 1.0; PHast S=7 λ=3.7
  1.998 / 750 / 43 / 1.1; PHast+ δ=2 S=8 λ=4.35 2.074 / 181 / 38 / 1.1; PTHash λ=6 α=0.95 EF
  2.150 / 1125 / 119; PTHash-HEM same config 2.150 / 1137 / 126; PHOBIC λ=6 IC Rice 2.076 / 603
  / 123; FMPH γ=1.5 3.013 / 103 / 139; FiPS γ=1.5 3.119 / 103 / 123; SicHash α=0.97 2.080 /
  349 / 140; bipartite ShockHash-RS ℓ=128 1.489 / 371,678 / 296; Consensus k=32768 1.444 /
  71,301 / 445.
- Guidance (§9.1 p. 23): "Because PtrHash and PHast cover such a large range of
  configurations, they are a good initial choice in practice." App. C: "PtrHash a good
  choice optimizing the overall trade-off." §9.2: PHast is the query winner, "almost three
  times faster than most other competitors, and only PtrHash gets close".
- Scaling in n (§9.3, Fig. 8, 10^6 to 2·10^8 keys): bucket-placement builds scale almost
  linearly; PtrHash and PHast queries drop past 10^7 keys when the structure leaves the cache;
  FMPH, BBHash and CHD builds slow down most with n (random access to a large bit vector).
- Parallel build (§9.4, Fig. 9; self-speedups only, no absolute times): strong scaling at
  10^8 keys and weak scaling at 10^7 keys per thread, up to 16 threads. BBHash, PTHash (direct
  parallel), FMPH and FMPHGO reach about 5× at 16 threads; PTHash-HEM scales best among
  externally partitioned methods; PtrHash scales well but gains little from hyperthreading;
  PHast scales because each thread works on a window with a gap to the next one. App. E
  (Fig. 11): the same on an EPYC 7702P, 64 cores, 8 channels, up to 1.28·10^9 keys in weak
  scaling, again only as self-speedups.
- Small sets (app. D, Table 7, 10^4 keys): PHOBIC's interleaved coding costs 40–62 bits/key,
  PHast and PHast+ builds cost 44,000–60,700 ns/key (start-up cost); PtrHash stays at 3.16
  bits/key and 147 ns/key.
- ARM (app. F, Ampere Altra): same ranking; PtrHash queries slightly slower there.

**Limits.** Authors: absolute times depend on clock pinning (app. F notes that an earlier
version without pinning gave different results); multi-threaded numbers are biased by how
well each code partitions (§9.4). Ours: the survey has no external-memory section and no
external-memory experiment; external memory appears only as a property of PTHash-HEM [146],
EMPHF and GOV in the related text. It does not measure peak build memory, determinism across
thread counts, or behaviour with duplicate keys. Keys are synthetic and distinct; there is no
real string set (URLs, hex addresses). The parallel plots give only self-speedups, so no
parallel ns/key can be read from them. The survey lists implementations by paper, not by
language, except "FMPH ... in the Rust programming language" (§7).

**Takeaways for Everygraph.**
1. ADR 0008 choice confirmed by an independent source: the PtrHash construction is one of the
   two methods the survey recommends first (§9.1). Our 2.61 bits/key at λ=3.5 cubic, 8-bit
   pilots sits between Table 6's two PtrHash rows (2.99 at λ=3.0 linear; 2.12 at λ=4.0 cubic
   with EF-coded remap). No change to ADR 0008.
2. Size: at our scale the hash function is not where the bytes are. Our dictionary is 24.3
   bytes/key at 500 M 20-byte keys (ADR 0008 official re-run); the function is 0.33 bytes/key
   (1.3 %). The smallest practical bucket-placement row (PHast, 1.85–2.0 bits/key) would save
   about 0.08 bytes/key, about 40 MB at 500 M keys, and Consensus (1.444) about 0.15
   bytes/key at 100–1,500× the build time. Not worth a second solver.
3. Query: the survey's query numbers are for the function alone. Our verified forward lookup
   also reads slot→id and compares the key in the key store, so PHast's 43 ns against
   PtrHash's 45–47 ns (Table 6) does not move our lookup or the 3.6 B mapping loop. The
   mapping loop is DRAM-bound on slot→id; see #m2-25 (staged loop).
4. Build: Table 6 gives PtrHash 141–358 ns/key single-threaded at 2.5 GHz; our solver
   measured 5.69 M keys/s on one thread (about 176 ns/key; different machine and clock;
   ADR 0008 review evidence). No surveyed method with ≤ 2.6 bits/key is clearly faster to
   build per thread; PHast+ δ=2 (181 ns/key, 2.07 bits) is level. The 76 s of the 500 M build
   is dominated by dedupe and key-store work, not by the solver (ADR 0008: the dedupe pass is
   the ingest bottleneck).
5. Determinism: the survey gives no help. For the Rust codes it names, PHast's parallel build
   in `ph` splits buckets by the thread count (`bsuccinct-rs/ph/src/phast/builder.rs:252–275`
   @ eea2cc9: `buckets_per_thread` from `threads_num`, which is also capped by
   `rayon::current_num_threads()`), so the stored seeds depend on the thread count. PtrHash's
   crate draws eviction randomness from a clock-seeded generator (ADR 0008 amendment). Our
   parts of 2^15 keys solved independently remain the deterministic option.
6. Pure Rust in the survey's set (crates.io, 2026-11-30): `ptr_hash` 2.1.5 (MIT; PtrHash);
   `ph` 0.11.0 (MIT OR Apache-2.0; FMPH, FMPHGO, PHast, PHast+; 101 `unsafe` occurrences in
   `ph/src` at eea2cc9; uses rayon); `sux` 0.15.5 (Apache-2.0 OR MIT; Vigna's PHastR and
   static functions; 675 `unsafe` occurrences in sux 0.15.4 `src`); `boomphf` 0.6.0 (MIT;
   BBHash port, last release 2023). `pthash` 0.4.0 on crates.io is a GPL-3.0 binding to the
   C++ code, not Rust. wasm32 builds were not checked. None is adoptable as is under our
   rules (deterministic output, own stored form, `cargo deny`).
- Cheapest falsifiable test: none needed for the decision. If the size question returns,
  compute the share of the hash function in the dictionary at the 65 M-key hex set; adopt a
  smaller function only if that share exceeds 5 %.

**Safe claims and do-not-claim.** Safe: "The 2026 MPHF survey recommends PtrHash and PHast as
a good initial choice (§9.1)"; "on 10^8 synthetic strings, single thread at 2.5 GHz, PtrHash
queries take 45–47 ns and PHast 43 ns (Table 6)"; "Consensus-RecSplit reaches 1.444 bits/key
at 71 µs/key build". Do not claim: that the survey evaluates external-memory construction,
determinism or peak memory (it does not); that its parallel figures give build rates (they
give self-speedups only); that its numbers transfer to real string sets or to unpinned
clocks. Do not mix its absolute times with those of the PtrHash, PHast or PHOBIC papers: the
earlier review (`docs/research/sota-ingest-query.md` § 2.1) lists Consensus-RecSplit at
"30,245 / – ns, 199 ns query" and PHOBIC at "254 / 40 at 8 t, 57" for the i7-11700; v3
Table 6 gives 71,301 ns and 445 ns for Consensus and 603 ns and 123 ns for PHOBIC λ=6. The
earlier figures come from other sources or an unpinned-clock version; cite Table 6 of v3 or
the journal version. The survey is now ACM CSUR 58(10), 2026, not only arXiv.

**Citation leads.** PHOBIC (Hermann et al., ESA 2024, 10.4230/LIPICS.ESA.2024.69): optimal
bucket function, small partitions. FiPS in Lehmann's thesis (10.5445/IR/1000176432):
sorting-based, cache-friendly construction, relevant to a bounded-memory build. Parallel BuRR
(Becht, Lehmann, Sanders, arXiv 2411.12365). PaCHash (Kurpicz, Lehmann, Sanders, ALENEX 2023,
10.1137/1.9781611977561.CH14): packed hash tables with few external accesses, relevant to the
`[key | id]` slot layout of #m2-07. Gaffney and Patel, "Is Perfect Hashing Practical for OLAP
Systems?" (CIDR 2024): MPHF inside a database engine. Botelho and Ziviani, external perfect
hashing (CIKM 2007, 10.1145/1321440.1321532). MorphisHash (arXiv 2503.10161). Citers of the
CSUR version were not chased (Crossref count 4 on 2026-11-30).

**Decision proposed.** monitor. The survey confirms the PtrHash construction of ADR 0008 and
shows no surveyed method with a better size/build/query trade-off that matters at our
dictionary size. Re-read only if the hash function's share of the dictionary grows (for
example integer keys with no key store) or if a deterministic parallel PHast-style build
appears.
