---
id: vigna-2026-phastr
title: "PHastR: Faster Minimal Perfect Hashing with Rotated Layouts"
authors: Sebastiano Vigna
year: 2026
venue: arXiv preprint (cs.DS), v4 17 Nov 2026
arxiv: 2610.17833
record: arxiv:2610.17833 — NOT confirmed by an API: arXiv API and Semantic Scholar returned 429 on 2026-11-30; title, author and version taken from the PDF title page. Coordinator: re-check.
fulltext: https://arxiv.org/abs/2610.17833 (v4)
local: /home/tux/graphlab/papers/ingest-query/2026-vigna-phastr.pdf sha256:035bc106fdbfd160e2f5f6906bf16ac53e612cd38d6b8281c4a3bd3b9ddd0fef
code: crates.io sux 0.15.4 (Apache-2.0 OR MIT), local registry ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/sux-0.15.4/src/func/phastr/; benchmarks https://github.com/vigna/phastr-bench (not cloned)
read: full
read_parts: [abstract, §1–8, Tables 1–7, Figs. 1–5 (plots as text), proofs of Props. 1–3 skimmed, reference list; code sux src/func/phastr/builder.rs:160–184, 265–310, 585–690, 762–767, stream.rs:25–37, mod.rs:355–390, 564–610, Cargo.toml features]
retrieved: 2026-11-30
area: r5-storage
cites: [beling-2026-phast, grootkoerkamp-2025-ptrhash, pibiri-2024-pthashem, lehmann-2026-mphfsurvey]
cited_by: []
---
**Problem and contract.** An MPHF of the PHast family (fixed-width seeds, slices, bumping to
next levels, Elias–Fano remap) with bit-parallel seed search like PHast+, but with almost no
self-collisions (§1). Static keys; 64-bit hash plus a second hash for bumped keys; duplicates
are detected (§3 "Colliding hashes").

**How it works.** Bucket = hi(h·B), slice start = hi(h·(m−L+1)); the free low half o = lo(h·B)
gives R = 4 independent in-slice offsets ("layouts"), 16 bits each (§3). Seed s: low 2 bits pick
the layout, the rest a rotation j that moves all keys of the bucket by j·T along their "ring"
(slots ≡ base slot mod T), wrapping inside the slice. The used-slot bitmap is stored by residue
class mod T, so a key's ring is one 64-bit word; OR of the cyclically shifted words gives all
free rotations of a layout at once (Fig. 3). Among free rotations the sweep takes the one with
the least sum of log-distances from the bucket origin (table lookup, order-independent); ties go
to the first layout and rotation (§3 "Search"). Buckets enter a 256-wide window in index order;
FIFO queues per bucket size replace the heap. Hashes are bucket-sorted lazily during the sweep
(≤ 256 parts, regions per thread batch, ~150 KB cache parts). Levels after the first rehash once
from (h, h′). Parallel build: chunks separated by gaps of ⌈LB/(m−L+1)⌉+1 buckets; chunks swept
in parallel, then all gaps in parallel (§3 "Parallel construction"). Offline (§6): 16-byte
records (h, h′) spilled to ≤ 16 files by partition; each partition is sorted in memory when
the sweep reaches it; the structure is identical to the in-memory one when the chunks are the
same.

**Results, with their conditions.** Machine: AWS m8a.metal-24xl, one AMD EPYC 9R45, 96 cores,
384 MiB L3 (32 MiB per 8 cores), 384 GiB RAM; Rust "1.100", opt 3, thin LTO, native CPU (§5).
Keys: distinct u64 (index × odd constant ⊕ constant), all methods hashed with GxHash; build
time includes hashing; queries one at a time over consecutive keys, median of 9 rounds of
2·10^6 (§5). 10^9-key builds are a single run.
- Table 3 (10^9 keys): PHastR S=8, L=1024, λ=4.25: 1.942 bits/key, build 42 ns/key (1 t),
  6.2 (8 t), query 15.4 ns. PtrHash compact λ=3.9: 2.143, 125, 23.8, 29.3. PtrHash default
  (2.1.2, λ=3, linear, Vec, single part): 2.990, 405, 399.8, 16.5. PHast S=8: 1.885, 533, 70.9,
  17.1. PHast+ wrap δ=7: 1.939, 113, 17.9, 23.4.
- Table 4: first-level keys cost ~14 ns at 10^9 for all; a bumped key costs +220–260 ns
  (dependent misses into level 2 and the EF remap). PHastR bumps 0.5% (λ=4.25), PHast 1.0%,
  PHast+ wrap 4.2%.
- Table 6 (10^9 keys, S=8, build ns/key by threads 1/8/64/96): PHastR 42.1/6.3/1.9/1.7
  (speedup 22.2 at 64 t); PtrHash compact 125.2/23.6/4.0/3.2; PtrHash default flat ~398.
  Peak RSS with 8 threads 10.6 bytes/key excluding keys (PtrHash not measured).
- §6: offline on 10^9 keys allocates ≤ 0.38 B/key (1 t) and 0.41 (8 t), 46.7 / 15.8 ns/key.
  10^12 keys, 48 threads, r8a.metal-24xl, 16 TB temp on EBS gp3: 9.3 h (33.4 ns/key), peak RSS
  463 GB (0.46 B/key), 1.942 bits/key, query 48.5 ns.
- Table 7 / Prop. 3: with slices of W slots, any placement bumps ≥ ~n/2W keys (0.049% at
  W = 1024); PHastR bumps ~10× that, so ≤ ~0.05 bits/key remain for better searches.
Not counted: batched queries (not a design goal, §5; but sux 0.15.4 has `get_batch` with
prefetch, mod.rs:600–610); string keys (only u64); cold cache.

**Limits.** Only u64 keys in the paper; strings would add hashing cost as in PtrHash Table 2.
The default structure depends on the thread count (§3: "The structure built depends on the
chunks, and thus, by default, on the number of threads"). The paper benchmarks PtrHash in
configurations that do not match PtrHash's paper (default = single part, no streaming), which
makes PtrHash's build look 64× slower at 8 threads. Code checks (sux 0.15.4):
- **Determinism.** `max_sweep_chunks()` = `sweep_chunks.unwrap_or_else(num_threads)`
  (builder.rs:292–294), and `num_threads()` is `rayon::current_num_threads()` (builder.rs:762–
  767). With `sweep_chunks` set, the chunk count is `min(max_chunks, buckets / max(64·gap,
  4096)).max(1)` (builder.rs:670–674): a function of the level geometry only, so the function is
  the same for any pool. The doc remark on `sweep_chunks` (builder.rs:160–184): levels too small
  for that many chunks use fewer chunks "depending only on their size"; each extra chunk costs a
  gap sweep, "on 10⁸ keys with one thread, construction in 16 chunks is about 3% slower than in
  one chunk, and in 64 chunks about 10% slower, using 0.003 more bits per key"; advice: set it to
  the largest thread count you will use. stream.rs:25–37: offline output equals in-memory output
  given the same pool size or a fixed `sweep_chunks`; seed choice depends on the multiset of
  signatures, not their order. I found no RNG in the phastr module.
- `unsafe`: 36 occurrences in src/func/phastr, 675 in sux/src. Licence Apache-2.0 OR MIT.
  Default features pull `rayon`, `flate2` and `zstd` (zstd links C code); they can be disabled.
  Non-optional deps include `tempfile`, `rand`, `rdst`, `crossbeam-channel`, `xxhash-rust`.

**Takeaways for Everygraph.**
1. *Verified numbers.* sota-ingest-query.md § 2.1 rows for PHastR (1.942, 42 / 6.2 at 8 t, 15.4;
   PtrHash compact 2.143, 125 / 23.8, 29.3, Table 3) and "10^12 keys, ≤ 0.46 B/key RSS" (§6) are
   correct. Add: queries are one at a time and on u64 keys only.
2. *Compatibility with deterministic thread-independent parts: yes, by construction.* The
   output is a function of (hash seed, key multiset, chunk count), and the chunk count can be
   fixed from n. Two ways for us: (a) one global PHastR with a chunk count derived from n
   (cost: ≤ 10% build, +0.003 bits/key at 64 chunks); (b) PHastR inside each 2^15-key part
   (slice L shrinks to the smallest power of two > m/2, §3 "Slice length"; parts that small need
   their own level 2 and remap, so most of the space gain is lost). (a) also gives an offline
   mode at < 0.5 B/key, which fits our 4 GiB budget better than 10.6 B/key in memory.
3. *ADR 0008.* Gain over our solver: 2.61 → 1.94 bits/key (−42 MB at 500 M keys, ~0.3% of the
   dictionary) and build 42 vs ~176 ns/key/thread (our 5.69 M keys/s). In the 76.4 s 500 M-key
   build, solving is a few seconds at 16 threads. Not worth a rewrite now; C11 stands.
4. *m2-25.* For 99.5% of keys a PHastR query reads one seed byte and no remap; ours reads a
   part-table row (cache-resident), a pilot and, for ~1% of keys, the remap. Both then need the
   slot → id read. So the DRAM floor of our mapping loop (two random lines per endpoint) is the
   same with either MPHF: changing the MPHF does not fix m2-25.

**Safe claims and do-not-claim.** Safe: "PHastR (S=8, λ=4.25) uses 1.942 bits/key, builds at
42 ns/key on one EPYC 9R45 thread and 6.2 at 8, and answers single queries in 15.4 ns on 10^9
u64 keys (Table 3)"; "its output is thread-independent when the number of sweep chunks is fixed
(§3; sux builder.rs:160–184)". Do not claim: that PHastR is deterministic by default; that it
is faster than PtrHash's *streamed* queries (never compared); that it was measured on strings;
that PtrHash "does not scale" (only its single-part default does not).

**Citation leads.** Vigna, ε-cost sharding, arXiv 2503.18397 (high, part sizing; cited by
PtrHash too); Genuzio, Ottaviano, Vigna, Information and Computation 273:104517 (2020) (offline
bucketing by fixed-point multiply; medium); Groot Koerkamp et al., non-minimal k-perfect
hashing, ESA 2026 LIPIcs 388 20:1–20:23 (medium; local PDF exists); phastr-bench repository
(medium: exact PtrHash settings used).

**Decision proposed.** monitor. Keep our solver (ADR 0008 amended). Revisit with option (a)
only if m2-25 or a 3·10^9-key build shows MPHF solve > ~20% of dictionary wall time (C11), or
the memory budget forces an offline build.
