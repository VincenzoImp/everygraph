---
id: grootkoerkamp-2025-ptrhash
title: "PtrHash: Minimal Perfect Hashing at RAM Throughput"
authors: Ragnar Groot Koerkamp
year: 2025
venue: 23rd International Symposium on Experimental Algorithms (SEA 2025), LIPIcs 338, pp. 21:1–21:21
doi: 10.4230/LIPIcs.SEA.2025.21
arxiv: 2502.15539
record: datacite:10.4230/lipics.sea.2025.21; s2:075da9a0f00a0b1ac9928afe440f397551eec680 (DBLP conf/wea/Koerkamp25). Crossref has no record (404); arXiv API returned 429.
fulltext: https://arxiv.org/abs/2502.15539 (v2, 27 May 2025, the SEA camera-ready with appendices)
local: /home/tux/graphlab/papers/ingest-query/2025-grootkoerkamp-ptrhash.pdf sha256:aa9a1cad7b06187d09dce7d58fc87be8c8ab72ead3420085ea42debccfdd9001
code: crates.io ptr_hash 2.1.5 (MIT), local registry ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ptr_hash-2.1.5 (upstream https://github.com/RagnarGrootKoerkamp/PtrHash)
read: full
read_parts: [abstract, §1–5, Tables 1–2, Figs. 1–7 (captions; plots as text), app. A (A.1–A.3), app. B (B.1), reference list; code src/build.rs:100–330, src/lib.rs:225–300, 379–389, 550–600, 640–680, Cargo.toml]
retrieved: 2026-11-30
area: r5-storage
cites: [fontana-2024-webgraphrs, pibiri-2024-pthashem]
cited_by: [beling-2026-phast, vigna-2026-phastr, lehmann-2026-mphfsurvey]
---
**Problem and contract.** A static minimal perfect hash function (MPHF) over n distinct keys,
tuned first for query throughput, second for build speed, with space up to 3 bits/key
(§1 "Problem statement"). No membership test: a foreign key gets some value in [0, n).
Main target: 64-bit integer keys (k-mers); strings are hashed to 64 or 128 bits first.

**How it works.** Keys are hashed to 64 bits (FxHash multiply for integers, GxHash for strings,
128-bit GxHash above ~4·10^9 keys, §3.1). The hash range is cut into P equal parts; each part
has the same number S of slots and B of buckets, so no part-offset table is read at query time
(§3.1, eq. 1–2; the same idea as Vigna's ε-cost sharding). A bucket assignment function γ
skews bucket sizes; the "cubic" γ3 is a cheap approximation of PHOBIC's optimum (§3.3).
Each bucket stores one 8-bit pilot; slot = part·S + reduce(h ⊕ C·(pilot ⊕ seed), S) (eq. 2–3).
Construction (§3.2): per part, sort buckets large to small; give each the first pilot in
[0, 256) that maps its keys to free slots (bit vector of taken slots). If none exists, choose
the pilot with the least weighted collisions (weight s² per colliding bucket of size s), evict
the colliding buckets onto the priority queue, and protect the 16 most recently placed buckets
against eviction. A part fails after 10·S evictions (§4.1.2); the code then tries the next
global seed (lib.rs:640–680, at most 10 tries, seeds from `ChaCha8Rng::seed_from_u64(31415)`).
α ≈ 0.99 gives ~1% spare slots; keys landing at slots ≥ n are remapped into the holes below
n through one global table, a plain `Vec<u32>` or CacheLineEF (44 values per 64-byte line,
11.6 bits/value, §3.4). Part size: αS ≥ 80 000·ln(n/80 000) keys (eq. 4), far larger than
2^15. Streaming queries (app. A): hash key i, prefetch its pilot line 32 iterations ahead,
then finish key i−32; batching (two passes over a block) is the slower alternative (Fig. 6).
Sharding (app. B): split hashes by range into shards of ~2^31–2^32 keys, solved one by one, by
re-hashing the keys per shard (in-memory) or by spilling hashes to disk (hybrid); the final
structure does not depend on the strategy.

**Results, with their conditions.** Machine for all: i7-10750H, 6 cores, HT off, 2.6 GHz pinned,
12 MiB L3, 64 GiB DDR4-3200 (§4). Integer keys are random u64 hashed by FxHash, so key hashing
costs almost nothing.
- Table 1 (n = 10^9 u64, MPHF incl. remap, one thread): Default (λ=3.5, γ3) pilots 2.29 + Vec
  0.33 bits/key; loop 20.0 ns, streamed 8.6 ns; with CacheLineEF 0.12 (2.41 total), 21.0/8.7 ns.
  Fast (λ=3.0, γ1, Vec): 2.67 + 0.33; loop 12.5, streamed 8.8. Compact (λ=4.0): 2.00 + 0.12.
- Build: "converges to around 19 ns/key" for small λ at 6 threads (Fig. 5 text, §4.1.2), split
  1 hash / 5 sort / 12 pilot search / 1 remap. The Default point is not given as a number in the
  text; Fig. 5 only. Compact ≈ 50 ns/key; λ = 4.0 "sometimes ends up in endless eviction cycles".
- Table 2 (3·10^8 random strings of 10–50 bytes, 6-thread build, one query at a time via
  MPHF-Experiments; PtrHash streamed is a modified harness): Default 2.40 bits/key, 32 ns/key
  build, 37 ns query, 23 ns streamed. Fast 2.99, 27, 33, 16. Compact 2.12, 63, 35, 23. String
  hashing dominates queries: 12–18 ns (u64) become 33–35 ns (§4.2).
- App. A: the "8 ns/key" is Fig. 6, n = 10^9, one thread, *PHF without remap*, streaming with
  lookahead ≥ 16; the bound is 7.4 ns per random line on this CPU. With many threads all
  variants converge to the 25.6 GB/s DRAM limit, about 2.5 ns/key (Fig. 7, §5). Queries are
  over a key list known in advance; the paper says the usual for-loop measures throughput, not
  latency (A.2).
- App. B.1: 5·10^10 u64 keys, 6 threads, 64 GB laptop, 24 shards: 2.40 bits/key (15 GB),
  peak ~50 GB RAM; 3098 s in-memory sharding, 2494 s hybrid with 128 GB of disk.
What is not counted: key generation; for integers, no real hashing; no I/O of keys; peak
memory is not reported except in B.1; no thread-count study of build time.

**Limits.** No theory for eviction convergence (§5). Compact parameters can loop forever.
CacheLineEF needs BMI2 PDEP, slow on AMD Zen 2 (footnote 7). Build memory is dominated by the
keys and their hashes (§4.1). The crate differs from the paper: (1) the `Default` params are
now `default_fast` (λ = 3.0, linear, lib.rs:225–242, 296–300), and the paper's Default is
`default_balanced`; (2) `PtrHash` has `SINGLE_PART = true` by default (lib.rs:379, 389), which
builds on one thread: PHastR's Table 3 measures PtrHash 2.1.2 default at 405 ns/key with no
speedup from 1 to 96 threads (vigna-2026-phastr Table 6). Our checks of 2.1.5:
- **Nondeterministic eviction RNG**: `let mut rng = fastrand::Rng::new();` (src/build.rs:139),
  used only on the eviction path: `let p0 = rng.u8(..) as u64;` "Start at a random pilot to
  prevent eviction cycles" (src/build.rs:223–224). `fastrand::Rng::new()` is seeded per call
  from a thread-local generator, so parts that need evictions get different pilots run to run.
  The global seed is fixed (lib.rs:651). The 10·S abort is at build.rs:176.
- `unsafe`: 25 occurrences in src/ (12 in build.rs, `get_unchecked` in the hot loops).
- Licence MIT; non-optional deps include `colored`, `rand` 0.10, `rand_chacha`, `fastrand`,
  `gxhash` and several hash crates (Cargo.toml:111–200). ADR 0008 amendment lists the wasm32
  and `cargo deny` failures.
- The PDF title page prints DOI 10.4230/LIPIcs.SEA.2025.19; DataCite gives .19 to another paper
  ("GreedyML") and .21 to PtrHash. Cite .21.

**Takeaways for Everygraph.**
1. *ADR 0008 amended (own solver).* The same construction is used: 8-bit pilots, λ = 3.5, cubic
   γ, α ≈ 0.99, remap of slots ≥ n. Our 2.61 bits/key equals Table 1 Default + Vec (2.29 + 0.33)
   plus a part table (~0.008 bits/key). Two real differences: our parts are ~2^15 keys with
   per-part slot counts and a part-table row per part (mphf.rs:7–25), which PtrHash avoids by
   design to save one lookup (§3.1); and our eviction scan starts at pilot 0 with ties to the lowest pilot (mphf.rs:345–365), not a
   random pilot. The paper's eviction scheme (random start, s² weights, 16 protected buckets,
   10·S limit) is needed against cycles; a seeded start from hash(seed, bucket, eviction count)
   keeps determinism. Our limit is 20n + 10 000 (mphf.rs:280), not 10·S: m2-25 says "10·S as in
   PtrHash", so either the issue or the code must change. Cheapest test: m2-25's eviction count
   over 1 000 parts of 2^15 keys, pilot-0 vs hashed start.
2. *m2-25 (staged loop).* Correct the citation: 8 ns/key is single-thread, u64 keys, PHF without
   remap, streaming with prefetch (Fig. 6); MPHF is 8.6–8.8 ns (Table 1); string keys streamed
   are 16–23 ns (Table 2). The paper picks *streaming* (prefetch 32 ahead), not batching. Our
   loop does at least two random DRAM lines per endpoint (pilot, then slot→id), so its floor is
   bandwidth: 3.6·10^9 × 2 × 64 B = 461 GB. At the paper's 25.6 GB/s that is 18 s; the review's
   "6–8 s" assumes ≥ 58–77 GB/s of random-line throughput, which must be measured on the bench
   machine. The official run already meets the target (34–38 s, ADR 0008); expected gain is at
   most ~2×, not "3–4×", unless the machine has much more bandwidth. Prefetch from safe Rust is
   not shown here: without it, gains come only from out-of-order overlap (the for-loop rows).
3. *Determinism.* App. B states the shard strategy does not change the output; this is true only
   when no part needs the RNG eviction path. A crate-level fix would be one seeded RNG per part.
4. *Space.* At 500 M keys the pilots take ~143 MB against ~24 B/key for the whole dictionary
   (MPHF ≈ 1.3%). Space work on the MPHF does not pay.

**Safe claims and do-not-claim.** Safe: "PtrHash streams MPHF queries at 8.6 ns/key on 10^9 u64
keys with one thread on an i7-10750H (Table 1)"; "multi-threaded queries reach the 25.6 GB/s
DRAM limit, ~2.5 ns/key (Fig. 7)"; "Default uses 2.29 bits/key of pilots plus 0.33 (Vec) or
0.12 (CacheLineEF)". Do not claim: "8 ns/key" for minimal hashing or for string keys; that our
id-mapping loop can reach 8 ns/key (it does two dependent structures and 20-byte keys); that
PtrHash output is deterministic or shard-strategy independent in ptr_hash 2.1.5; that PtrHash
builds in parallel by default (crate default is single part).

**Citation leads.** Vigna, ε-cost sharding, arXiv 2503.18397 (part sizing formula eq. 4,
high: governs part size vs. oversubscription); Hermann MSc thesis 2023, doi 10.5445/IR/1000164413
(independent 8-bit pilots + cuckoo eviction, §4.5, §5 analysis; medium); PHOBIC ESA 2024
doi 10.4230/LIPIcs.ESA.2024.69 (optimal γ; medium); Groot Koerkamp et al., non-minimal
k-perfect hashing ESA 2026 (local PDF 2026-grootkoerkamp-nonminimal-kperfect; medium, static
hash tables); epserde (Vigna, Fontana) for zero-copy stored forms (low).

**Decision proposed.** adopt (as the design reference, already adopted in ADR 0008); fix two
issue details: m2-25's 8 ns citation and its "10·S as in PtrHash" vs our 20n + 10 000 limit.
