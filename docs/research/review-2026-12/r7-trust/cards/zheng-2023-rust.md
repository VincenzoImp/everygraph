---
id: zheng-2023-rust
title: A Closer Look at the Security Risks in the Rust Ecosystem
authors: Xiaoye Zheng, Zhiyuan Wan, Yun Zhang, Rui Chang, David Lo
year: 2023
venue: ACM Transactions on Software Engineering and Methodology 33(2), 1–30
doi: 10.1145/3624738
arxiv: 2308.15046
record: crossref:10.1145/3624738
fulltext: https://arxiv.org/pdf/2308.15046 (v1, 29 Aug 2023)
local: /home/tux/graphlab/papers/r7-trust/2023-zheng-rust-ecosystem-security.pdf sha256:f1b3371c5264f67a50d2e2f8e698f33c547b70f58582c1b610690f7f6b9f7ac5
read: partial
read_parts: [abstract, §3.1–3.3 (data collection from OSV, categorization; Table 1), §4.1 (Table 3), §4.2 locality (Table 7), §5 discussion "Practices towards safer Rust code"]
retrieved: 2026-11-30
area: r7-trust
cites: [xu-2021-rust-cves]
cited_by: []
---
**Problem and contract.** What kinds of vulnerabilities are disclosed in crates.io
packages, how long they live, where in the code they sit (safe or unsafe), and how they
are fixed. Data: OSV advisories 2014-11-11 to 2022-05-24 (776 collected, 433 unique Rust
vulnerabilities, 300 repositories, 218 fix commits).

**How it works.** CWE ids and RustSec categories mapped to 17 types via Software Fault
Patterns (Table 1); "Resource Management" = CWE-400, 404, 459, 672, 674, 770, 774, 772,
789 ↔ RustSec "denial-of-service". Fix commits located with git blame; vulnerable lines
mapped to safe/unsafe functions and blocks.

**Results, with their conditions.** Table 3 (360 categorized): memory management 40.0%,
memory access 39.2%, synchronization 20.6%, tainted input 12.8%, **resource management
40 (11.1%)**, exception management 10.6%. Median 693 days from introduction to
disclosure (§4.1). Table 7: resource-management fixes touch **no unsafe functions or
blocks**; §5: 86.67% of tainted-input and resource-management vulnerabilities are in
safe code.

**Limits.** Advisory-based: only what maintainers chose to report. Many projects do not
file advisories for panics or DoS. Example: arrow-rs's SECURITY.md (read 2026-11-30)
says panics, crashes and infinite loops on malformed input are "generally considered a
bug, not a security vulnerability". So advisory counts undercount DoS. Data ends May 2022.

**Takeaways for Everygraph (decision 3, Parquet/Arrow).**
1. RustSec record: `arrow` has 3 advisories (RUSTSEC-2021-0116/0117/0118, 2021: Binary,
   Decimal, FixedSizeBinary arrays without bound checks, out-of-bounds reads in safe code,
   fixed in 6.4.0); `parquet` has one (RUSTSEC-2026-0595, 2026-11-23: bloom filters
   written as plaintext in encrypted files; we do not encrypt; patched 58.4.2 for our
   58.x line). GitHub advisory DB: the same three for `arrow`, none for `arrow-ipc`,
   `arrow-buffer`, `arrow-array`, `arrow-data`. OSS-Fuzz has Arrow C++ only (project
   `arrow`), no arrow-rs project; arrow-rs has no fuzz directory (#5332, #9742 open).
2. The issue tracker shows the real record: 37 issues with "parquet" and "panic" in
   the title (2021–2026; some are writer bugs, many are malformed-input reads; GitHub
   search 2026-11-30); in 2026 alone: unchecked
   Thrift list sizes and footer counts in `Vec::with_capacity` (#9874, #11954), varints
   > 10 bytes wrapping (#12099), RLE run length overflow (#11516), a footer metadata
   length larger than the file (subtract overflow, #11690), dictionary indices out of
   range (#9434, #11689), and an **infinite loop** in `skip_records` (#12495, open);
   arrow-ipc zero-fills a declared 44 TB body before reading (#10921, open).
3. So our Parquet wrapper (m2-06) must bound by itself: (a) footer length ≤ file length
   and ≤ a cap before decoding metadata; (b) metadata decoded under `catch_unwind` (panic
   is the crate's documented failure mode) and converted to `InvalidInput`; (c) every
   column chunk's offset+length inside the file before reading; (d) uncompressed page
   size and row counts checked against the budget before allocation; (e) a work bound
   (rows and values produced ≤ c × bytes read) as the hang oracle; (f) run the reader in
   the counting-allocator fuzz target with `-malloc_limit_mb` and a `-timeout`. Pin
   parquet ≥ the release that closes #11954 and #9874 (version not checked here).
Cost: a wrapper of a few hundred lines; one fuzz target. Alternative: our own minimal
Parquet subset reader (much more work; no).

**Safe claims and do-not-claim.** Safe: "in crates.io advisories 2014–2022, DoS
(resource management) vulnerabilities were 11% and sat in safe code (Zheng et al. 2023,
Tables 3, 7)". Do not use advisory counts as a measure of a crate's robustness to
hostile input.

**Citation leads.** Xu et al. TOSEM 2021 (Rust CVEs); Li et al. TSE 2024 "Understanding
and detecting real-world safety issues in Rust" (110 panic errors); Ni et al. PanicFI
(arXiv 2408.03262); RustXec (MSR 2026); arrow-rs issues #5332, #9742, #10747.

**Decision proposed.** adopt wrapper rules (a)–(f) in m2-06; monitor arrow-rs fuzzing.

**Round 2 (2026-11-30), checked by the lead.** Table 3 re-read: "Resource Management" is
40 of 360 categorized vulnerabilities (11.11%); §5: "86.67% of the tainted input and
resource management vulnerabilities reside in safe code". The synthesis now says
"resource-management (the DoS class)" instead of "DoS", and "86.67% in safe code" instead
of "all". arrow-rs re-read the same day at commit 76d0ac0b: issues #10921 (arrow-ipc
zero-fills a declared 44 TB block body, open), #12495 (parquet `skip_records` loops
forever, open), #5332 and #9742 (fuzz tests requested, open); no fuzz directory at the top
level; SECURITY.md classes "panics, crashes, or infinite loops" from malformed input as
bugs, not vulnerabilities. T6 is now checked at the source by the lead.

