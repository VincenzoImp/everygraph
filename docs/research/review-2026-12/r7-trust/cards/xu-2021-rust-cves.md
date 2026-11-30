---
id: xu-2021-rust-cves
title: "Memory-Safety Challenge Considered Solved? An In-Depth Study with All Rust CVEs"
authors: Hui Xu, Zhuangbin Chen, Mingshen Sun, Yangfan Zhou, Michael R. Lyu
year: 2021
venue: ACM TOSEM 31(1), 2022 (preprint 2021)
doi: 10.1145/3466642
arxiv: 2003.03296
record: arxiv:2003.03296 (v6); crossref:10.1145/3466642
fulltext: https://arxiv.org/pdf/2003.03296
local: /home/tux/graphlab/papers/r7-trust/2021-xu-rust-cves.pdf sha256:ae1f0fc7a0fef0fcfb6b0b48c5c06059e9ade149d2d7a6dd713035ac688ff16b
read: partial
read_parts: [abstract, §1, §3 (dataset), §4 Table 1 (culprits × consequences), §5 categories]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [bae-2021-rudra]
---
**Problem and contract.** Does Rust keep its memory-safety promise in practice? 186
memory-safety bug reports: all Rust CVEs to 2020-12-31 plus std-lib and other reports.

**How it works.** Manual analysis of each bug: culprit pattern × consequence (Table 1).

**Results, with their conditions.** Every memory-safety bug needs unsafe code; many are
"mild soundness issues" that only make unsafe outcomes possible from safe code (abstract).
Culprit counts (Table 1): insufficient bound of generic 36 (mostly missing Send/Sync
bounds → use-after-free/data races); bad drop at normal block 22; bad function signature
17; bad drop at cleanup block (panic unwinding) 13; unsoundness by FFI 12; boundary check
12; generic vulnerable to a specific type 10; no special-case handling 9; unsound trait 6;
arithmetic overflow 5; exception handling 4.

**Limits.** Data to 2020; CVE-filed bugs only, biased to libraries; manual labels.

**Takeaways for Everygraph.** Our unsafe code is concentrated: SIMD decoders
(`everygraph-format/src/adjacency/simd.rs`, 68 occurrences of `unsafe`), mmap pages
(`everygraph-io/src/pages.rs`), the edge-map sources (`unsafe trait Source`), the counting
allocator. The classes that apply to it: **boundary checks and arithmetic overflow** in
decoders fed by file bytes (the fuzz targets and Miri address them); **drop on the cleanup
path** (a panic between `set_len` and initialization) in any code that builds buffers with
uninitialized memory. Generic Send/Sync bounds matter little: we have no public generic
containers with `unsafe impl Send/Sync` (grep, 2026-11-30). Cheapest action: a review
checklist line in CONTRIBUTING for unsafe blocks: "what if a panic unwinds here?", and a
`panic = "abort"`-independent test that triggers a panic inside each decoder callback.

**Safe claims and do-not-claim.** Safe: "all Rust memory-safety CVEs to 2020 involved
unsafe code." Do not claim safe Rust code cannot have memory bugs through an unsound
dependency.

**Citation leads.** RUDRA (SOSP 2021); Qin et al. PLDI 2020; Evans et al. ICSE 2020; RustSec
database; rust-fuzz trophy case.

**Decision proposed.** monitor — our policy (documented unsafe blocks, Miri, fuzzing) fits
the classes found; add the panic-path checklist line.
