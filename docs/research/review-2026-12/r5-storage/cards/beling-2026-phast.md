---
id: beling-2026-phast
title: "PHast – Perfect Hashing made fast"
authors: Piotr Beling, Peter Sanders
year: 2026
venue: 2026 Proceedings of the SIAM Symposium on Algorithm Engineering and Experiments (ALENEX), pp. 1–14
doi: 10.1137/1.9781611978957.1
arxiv: 2504.17918
record: crossref:10.1137/1.9781611978957.1 (arXiv API and Semantic Scholar returned 429 on 2026-11-30)
fulltext: https://arxiv.org/abs/2504.17918 (v6, 22 Oct 2025; extended version with §6–7, longer than the 14-page ALENEX paper)
local: /home/tux/graphlab/papers/ingest-query/2025-beling-phast.pdf sha256:a983677c992afe14ce2dcc3f1ee8d19408cd1c31cbbb333b99fd0e0be6f11dd5
code: https://github.com/beling/bsuccinct-rs @ eea2cc91088011f7bc33a0dc7662d8a66917d09d (2026-11-26), crate `ph` 0.11.0 (MIT OR Apache-2.0); shallow clone /home/tux/graphlab/scratch/competitors/bsuccinct-rs
read: full
read_parts: [abstract, §1–8, Tables 3.1, 5.1–5.5, Figs. 3.1–3.3, 4.1, 5.1–5.7 (plots as text), reference list; code ph/Cargo.toml, ph/src/phast/builder.rs:19–60, 246–300, function2.rs:130–170, 424–447]
retrieved: 2026-11-30
area: r5-storage
cites: [grootkoerkamp-2025-ptrhash, lehmann-2026-mphfsurvey]
cited_by: [vigna-2026-phastr, grootkoerkamp-2025-ptrhash, lehmann-2026-mphfsurvey]
---
**Problem and contract.** A (minimal) perfect hash function with the fastest possible query,
fast parallel build and < 2 bits/key (abstract). Static keys, no membership test, 64-bit hash
codes that may collide (u = log n + O(1) suffices, §1).

**How it works.** Key k → 64-bit hash c; bucket i = ⌊βc⌋ (linear, no skew function); seed
s = seeds[i], an S-bit fixed-width array (S = 8 is a byte array). Value = slice start
⌊(m−L+1)c/2^64⌋ + p(s, c), with p ∈ [0, L), slice length L ≈ 1024 (eq. 3.1). Seed 0 means
"bumped": the keys go to a next "map-or-bump" level with its own hash function; the last level
never bumps (§3.2). Values ≥ n1 are remapped into the holes below n1 with an Elias–Fano array
(PTHash's method). Seed choice (§3.1): buckets enter a window of W = 256 in index order; a
max-priority queue (size weight ℓ(s) − 1024·index) picks the next bucket; it gets the feasible
seed that *minimises the sum of its values* (not the first feasible one). A cyclic bitmap covers
only the window's value range, so the search is cache-friendly. PHast+ (§3.4) uses additive
placement p = c mod L + s − 1 or (c + δs) mod L (wrapping), so 64 seeds are tested at once by
OR-ing 64-bit words of the used-value bitmap (Fig. 3.3). Parallel build (§4, Fig. 4.1): the
seed array is cut into t chunks separated by gaps of ⌈LB/(m−L+1)⌉ buckets; chunks are solved in
parallel with no communication; then the gaps are solved. External memory (§6) is only
outlined, not implemented: scan keys, external sort by bucket, sweep, scan again for bumped keys.

**Results, with their conditions.** Machine: AMD Ryzen 5 5600G, 6 cores / 12 threads, 16 MB L3,
Rust 1.84.1, `target-cpu=native`, 12 threads for parallel runs (§5). Keys: MPHF-Experiments
random strings of 10–50 bytes (§5.2), GxHash for all Rust methods; parameter tuning (§5.1) used
10^? random u64 keys (exponent garbled in the txt). Size and query columns are averages of the
1- and 12-thread builds, which shows that the output differs with the thread count (§5.2).
- Table 5.3 (5·10^8 keys): PHast+ (3.3) δ=2, S=8, λ=4.35, EF: 2.07 bits/key, 26 ns query,
  98 ns/key build on 1 thread, 22 at 12 threads. PtrHash λ=3.5 cubic cEF on the same table:
  2.40, 32, 100, 20. PHast S=8, λ=4.3, EF: 1.94, 25, 623, 73. PHast+ (3.2) S=8: 2.24, 35, 74, 20.
- Table 5.2 (5·10^7 keys, fits L3 better): PHast S=8 λ=4.2 C: 2.05 bits/key, 9 ns; PtrHash
  default 2.40, 15 ns.
- Table 5.4: seed assignment is 76–99% of PHast build time; for PHast+ it falls to 16–63%, and
  hashing + picking bumped keys reach up to 48% each with ~30-byte strings at 5·10^8 keys.
- Table 5.5 (ablation, 5·10^7 u64, S=8, λ=4.5): first-feasible seed instead of min-sum raises
  1.92 → 2.39 bits/key; without slices (L = ∞) 3.47.
Not counted: queries are one at a time (no batching, listed as future work §8); peak memory is
not reported; no cold-cache runs; the external construction is not measured.

**Limits.** The ALENEX/arXiv tables mix 1- and 12-thread structures. Worst-case query time
depends on the number of levels (footnote 2). §7: smarter searches gave ≤ 0.08 bits/key at
≥ 10× build time. Vigna (vigna-2026-phastr §5) had to fix the parallel build of `ph`: "without
it, all threads but the first choose seeds using wrong bucket indices, and space grows with the
number of threads"; I did not check whether commit eea2cc9 contains that fix. Our code checks:
- **Determinism vs threads: no.** `build_mt` sets `threads_num = threads_num.min(rayon::
  current_num_threads()).min(buckets/4096).max(1)` (ph/src/phast/builder.rs:252), and chunk
  bounds follow from it (builder.rs:258–275). The `*_mt` constructors pass
  `std::thread::available_parallelism()` (function2.rs:429–431, 444–446). The same keys thus
  give a different function on a different machine or pool. A fixed `threads_num` gives a fixed
  result only if the rayon pool is at least that large. Single-threaded builds are deterministic.
- Gaps are re-swept serially after the parallel phase (builder.rs:283–293).
- `unsafe`: 101 occurrences in ph/src. `rayon` and `voracious_radix_sort` (multithread feature)
  are non-optional dependencies (ph/Cargo.toml:26–41). Licence MIT OR Apache-2.0. wasm32 not
  tested here.

**Takeaways for Everygraph.**
1. *ADR 0008 (our solver).* PHast's two ideas that transfer to our per-part design: fixed-width
   seeds made possible by **bumping** (no eviction loop, so no cycle risk and no RNG), and
   **min-sum seed choice in index order**, which is what saves space (Table 5.5). Both are
   deterministic functions of the key set. Cost: a second level per part (or global) and an
   Elias–Fano remap with dependent misses for ~1% of keys (PHastR Table 4 text: +220–260 ns per
   bumped query at 10^9 keys).
2. *Compatibility with deterministic, thread-independent parts.* The method is compatible: the
   chunk/gap split is a pure function of (n, L, B, t), so fixing t from n (not from the pool)
   makes the output thread-independent; PHastR's implementation does exactly this
   (`sweep_chunks`). The `ph` crate does not: its chunk count follows the pool. Inside our
   2^15-key parts, PHast would need L ≤ 512 for small n (§5.1: L = 512 for n < 140 000) and a
   per-part bumped level; space gains shrink at that size. Do not adopt `ph` as a dependency
   (rayon, `unsafe`, thread-dependent output).
3. *m2-25.* No batched/streamed query in PHast; its query reads one seed byte (plus the slice
   arithmetic) for ~99% of keys, so the staged-loop idea applies unchanged.
4. Space gain over our 2.61 bits/key is ~0.6 bits/key, ~0.3% of a 20-byte-key dictionary.

**Safe claims and do-not-claim.** Safe: "on 5·10^8 string keys (Ryzen 5600G, 12 threads),
PHast+ δ=2 S=8 uses 2.07 bits/key with 26 ns queries and builds at 22 ns/key; PtrHash default
2.40, 32, 20 (Table 5.3)"; "bumping permits fixed-width seeds and linear bucket mapping".
Do not claim: that PHast output is independent of the thread count (the `ph` crate is not);
that PHast queries beat PtrHash on large sets (at 5·10^8 the paper says the difference blurs,
§5.2 conclusions); that the external-memory build exists (outlined only, §6).

**Citation leads.** PHOBIC (ESA 2024, doi 10.4230/LIPIcs.ESA.2024.69; medium); SlickHash
(arXiv 2304.09283; low); bumped ribbon retrieval (Dillinger et al., SEA 2022, doi
10.4230/LIPIcs.SEA.2022.4; medium, the bumping origin); MPHF-Experiments fork with PHast+
(figshare 10.6084/m9.figshare.30272380.v6; low); Consensus-RecSplit (ESA 2025,
doi 10.4230/LIPIcs.ESA.2025.109; low for us).

**Decision proposed.** monitor. Borrow bumping and min-sum seed choice only if our solver shows
eviction trouble in m2-25's count; do not take the `ph` crate.
