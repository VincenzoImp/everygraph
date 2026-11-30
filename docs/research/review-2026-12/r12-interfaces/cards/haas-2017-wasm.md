---
id: haas-2017-wasm
title: "Bringing the Web up to Speed with WebAssembly"
authors: Andreas Haas, Andreas Rossberg, Derek L. Schuff, Ben L. Titzer, Michael Holman, Dan Gohman, Luke Wagner, Alon Zakai, J. F. Bastien
year: 2017
venue: PLDI 2017
doi: 10.1145/3062341.3062363
fulltext: https://people.mpi-sws.org/~rossberg/papers/Haas,%20Rossberg,%20Schuff,%20Titzer,%20Gohman,%20Wagner,%20Zakai,%20Bastien,%20Holman%20-%20Bringing%20the%20Web%20up%20to%20Speed%20with%20WebAssembly.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2017-haas-wasm.pdf sha256:622cc5863c002b338c6616e6b013cbe7fd6cf07063fb73073e5499ce084e8ce9
read: full
read_parts: [§1-2, §5 binary format, §6 embedding, §7 implementation, §8 measurements with Fig. 5-6, §9 related work, §10 future directions; §3-4 formal execution and validation rules skimmed; completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (seed resolution returned the SIGPLAN Notices twin 10.1145/3140587.3062363; the PLDI DOI is 10.1145/3062341.3062363)
cites: []
cited_by: [jangda-2019-notsofast]
---
**Problem and contract.** The design of WebAssembly: a portable, safe, fast low-level
target for the web, with a formal semantics.

**How it works.** One linear memory per module, in 64 KiB pages, grown explicitly; growth
can fail and returns -1 (§2.2). Addresses are 32-bit; every access is checked, cheaply
through virtual-memory guard regions on 64-bit hosts (§7). Determinism (§2.5): corner
cases of hardware (shifts, division by zero, conversions, alignment) are given one
semantics; three sources of non-determinism remain — NaN bit patterns (canonical NaNs
with a non-deterministic sign), resource exhaustion (`grow_memory` may fail) and host
functions; threads were not yet defined.

**Results, with their conditions.** §8 (two 12-core Xeons, Clang 3.8, Emscripten
1.37.3, 15 runs): on the PolyBenchC kernels, 7 benchmarks run within 10% of native and
"nearly all" within 2×; Wasm is 33.7% faster than asm.js; Wasm code is 85.3% of x86-64
size on average. These are small numeric kernels; Jangda et al. 2019 measured whole
programs later and found larger gaps (`jangda-2019-notsofast`). §7: validation runs at
75-150 MiB/s single-threaded; engines compile ahead of time in parallel (5-6× with 8
threads); compiled modules can be cached in IndexedDB, "an order of magnitude" faster
warm start. On 64-bit hosts the engines reserve 8 GiB of virtual address space per
memory to drop bounds checks.

**Limits.** Pre-threads, pre-SIMD, pre-memory64. The performance figures are the
designers' own, on kernels.

**Takeaways for Everygraph.**
- ADR 0014's determinism promise across platforms holds on wasm32 only if results never
  depend on NaN bits (sota-numerics R-rules already) and if a failed memory growth is
  handled as a refusal, not a crash. The browser tier's memory planner (#108) must treat
  `grow_memory` failure as "budget smaller than planned" and refuse with ways forward —
  the same contract as native `InsufficientBudget`. Where: m9-01 scope. Test: a wasm
  build in Node with a capped `--max-memory`.
- Explicit growth with failure maps cleanly onto Everygraph's memory accountant: the
  browser budget is the most the linear memory may grow to.

- Full-read addition: the browser tier's second load of a map should be fast if the
  compiled module is cached (IndexedDB, or the browser's own code cache for streamed
  compilation); m9-01 should measure cold and warm start separately. Do not quote the
  "within 10% of native" kernels as the expected speed of graph kernels: use Jangda 2019.

**Safe claims and do-not-claim.** Safe: "Wasm's only sources of non-determinism in its
2017 design were NaN payload bits, resource exhaustion and host calls". Do not extend
that to threaded Wasm or relaxed SIMD (non-deterministic by design, sota-coverage).

**Citation leads.** Watt et al. (Weakening WebAssembly, OOPSLA 2019) on the threads
memory model; Wasm 3.0 deterministic profile; memory64 proposal.

**Decision proposed.** adopt (failed growth = refusal, in m9-01).
