---
id: wen-2020-memlock
title: "MemLock: Memory Usage Guided Fuzzing"
authors: Cheng Wen, Haijun Wang, Yuekang Li, Shengchao Qin, Yang Liu, Zhiwu Xu, Hongxu Chen, Xiaofei Xie, Geguang Pu, Ting Liu
year: 2020
venue: ICSE 2020 (42nd International Conference on Software Engineering)
doi: 10.1145/3377811.3380396
record: crossref:10.1145/3377811.3380396
fulltext: author copy taken by the earlier review (papers/testing)
local: /home/tux/graphlab/papers/testing/2020-wen-memlock.pdf sha256:7e4ecc133142631f41d2fff328244d290c1c8fd961792bb4a679d588dbb5ed3e
read: partial
read_parts: [abstract, §1–2 (motivating CVEs, Fig. 1–2), §3 (algorithm, seed update), §4.1–4.3 (setup, Table 1, Table 2 summary)]
retrieved: 2026-11-30
area: r7-trust
cites: [lemieux-2018-perffuzz, petsios-2017-slowfuzz]
cited_by: []
---
**Problem and contract.** Find inputs that make a C/C++ program use too much memory:
uncontrolled recursion (stack), uncontrolled memory allocation (heap size from input),
and leaks. Coverage-guided fuzzers miss these because a bigger allocation or a deeper
recursion often takes no new branch.

**How it works.** LLVM instrumentation adds edge coverage plus memory feedback: for each
edge, the maximum stack depth reached and the heap bytes allocated (malloc, calloc,
realloc, new) up to that edge (§3.1–3.2). A child input is kept if it gives new coverage
**or** raises a per-edge memory maximum (Algorithm 1, lines 9–17). Bugs are detected by
ASan (stack overflow), `allocator_may_return_null` (huge allocations) and LSan (§4.1).
Motivating case (Fig. 2, CVE-2018-4868, exiv2): `DataBuf data(subBox.length)` — a length
field from the file used as an allocation size "without checking".

**Results, with their conditions.** 14 programs (nm, cxxfilt, readelf, nasm, flex,
yaml-cpp, mjs, openjpeg, jasper, exiv2, bento4, libming, libsass, yara), 24 h per run,
5 repetitions, Xeon E5-1650 v3, 16 GB (§4.1). Table 1: 2009 unique memory-consumption
crashes, +40.5% to +98.1% over AFL, AFLFast, PerfFuzz, FairFuzz, Angora and QSYM; 72 of
102 Â12 values above 0.71. Table 2: 34 known vulnerabilities; MemLock best on 25; about
5.4 h per vulnerability on average, 2.07× to 3.76× faster than the others. Abstract: 15
new CVEs; inputs use about 150× more memory.

**Limits.** "Unique crashes" is the metric Klees et al. warn about (dedup by stack). Five
trials, not 30. C/C++ only; heap counted at allocation sites, so a Rust `Vec` that grows
by doubling looks like many sites. Time and CPU work are not targets.

**Takeaways for Everygraph.**
1. Rule R-alloc (all readers): **no allocation from a size the input declares before the
   bytes that justify it are read**; or bound it by bytes already read. This is
   MemLock's class. Our state: libFuzzer `-malloc_limit_mb=64` on every target
   (`tools/fuzz.sh` l. 30) catches a single large request; the zstd-window test
   (`ingest/tests/heap_peak.rs`, `zstd_frames_that_declare_a_large_window_do_not_get_it`)
   pins ruzstd's 128 MiB reservation. A growth loop of many small allocations (a `Vec`
   pushed from a declared count) is **not** caught by `malloc_limit`; it is caught only by
   `-rss_limit_mb=2048`, which is far above any input size. Cheapest test: in each fuzz
   target, wrap the call in the counting allocator and assert peak heap ≤ c × input
   length + constant (c chosen per format; 16 for text matches `expansion_cap`).
2. MemLock's seed rule (keep inputs that raise a memory maximum) is the fitness for
   m3-10's search (Challenge 3); counting allocator bytes, never RSS.
3. Parquet (m2-06): arrow-rs issues #9874, #11954 (2026) are this exact class — Thrift
   list sizes and `num_children` used in `Vec::with_capacity` before validation. Our
   wrapper must not rely on the crate version alone; see zheng-2023-rust.

**Safe claims and do-not-claim.** Safe: "memory-usage feedback finds allocation-size bugs
that coverage feedback misses (MemLock, 14 C/C++ programs, 24 h × 5)". Do not quote the
40.5% as a general fuzzer ranking.

**Citation leads.** MemFuzz (Coppik et al. 2019); Klees et al. CCS 2018; "Evocatio" and
later memory-guided fuzzers; CWE-789 (memory allocation with excessive size value).

**Decision proposed.** adopt rule R-alloc and the per-target heap/input-ratio assertion;
experiment with memory-max seed retention in m3-10.
