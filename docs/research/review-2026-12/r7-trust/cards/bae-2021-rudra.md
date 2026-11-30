---
id: bae-2021-rudra
title: "RUDRA: Finding Memory Safety Bugs in Rust at the Ecosystem Scale"
authors: Yechan Bae, Youngsuk Kim, Ammar Askar, Jungwon Lim, Taesoo Kim
year: 2021
venue: SOSP 2021
doi: 10.1145/3477132.3483570
record: crossref:10.1145/3477132.3483570
fulltext: https://gts3.org/assets/papers/2021/bae:rudra.pdf
local: /home/tux/graphlab/papers/r7-trust/2021-bae-rudra.pdf sha256:7266dceb00b48870e5ab8585e3d89939e7fa549c52496f17c3cf1435f6319ebe
read: partial
read_parts: [abstract, §1, §3 (three bug patterns: panic safety, higher-order invariant, Send/Sync variance), §6.2 (comparison with fuzzing and Miri)]
retrieved: 2026-11-30
area: r7-trust
cites: [xu-2021-rust-cves]
cited_by: [jung-2026-miri]
---
**Problem and contract.** Find memory-safety bugs in unsafe Rust across the whole registry,
fast, with tunable precision.

**How it works.** Two static analyses on Rust's HIR/MIR: unsafe dataflow (lifetime bypass
that can be observed by a panic or by a caller-supplied trait implementation) and Send/Sync
variance (an `unsafe impl Send/Sync` for a generic type with bounds weaker than its
fields need). Three bug patterns (§ 3): **panic safety** (a panic leaves an invalid state,
e.g. `set_len` before initialization, CVE-2020-36317 in `String::retain`), **higher-order
invariant** (unsafe code trusts a safe trait implementation — `Borrow`, `Read` — to behave),
**Send/Sync variance**.

**Results, with their conditions.** 43k packages scanned in 6.5 hours; 264 new memory-safety
bugs, 76 CVEs, 112 RustSec advisories (51.6% of memory-safety advisories since 2016)
(abstract). Fuzzing harnesses run 24 h with ASan/MSan/TSan found none of eight RUDRA bugs
in the six packages that had harnesses (Table 6); Miri with all tests found none of nine,
used 3.24× RUDRA's memory and 5 min to 20 h CPU per package (§ 6.2). Two lints went into
Clippy: `uninit_vec`, `non_send_fields_in_send_ty`.

**Limits.** Pattern-based: misses bugs outside the three patterns; false positives at low
precision settings.

**Takeaways for Everygraph.**
1. Dynamic tools miss these patterns: our Miri and fuzzing do not cover them. The patterns
   to review in our unsafe code: panic safety in buffer building and in decoders; the
   higher-order invariant of `unsafe trait Source` (edge-map kernels trust a source's
   lists to be in range). Making `Source` an `unsafe trait` is the remedy RUDRA's class
   calls for (the implementer promises) — **level**. Its five implementations
   (`edge_map/source.rs`, `compressed_stream.rs`, `view.rs`) are where the promise must be
   proved; the "hostile but decodable adjacency" fuzz target (sota-testing challenge 6)
   tests it.
2. Turn on `clippy::non_send_fields_in_send_ty` (nursery) in the workspace; `uninit_vec`
   is already deny-by-default (correctness group). Cost: one line; risk: none.
Licence: RUDRA is open source (not checked further; we would not ship it).

**Safe claims and do-not-claim.** Safe: "static patterns found unsafe-Rust bugs that
24-hour sanitizer fuzzing and Miri did not, in the packages compared." Do not generalize the
fuzzing/Miri comparison beyond those six to nine packages.

**Citation leads.** Miri (POPL 2026); Qin et al. PLDI 2020 (UAFDetector); SafeDrop; Rupair;
Lockbud (Qin et al.).

**Decision proposed.** adopt — one lint, and a panic-safety checklist for unsafe reviews.
