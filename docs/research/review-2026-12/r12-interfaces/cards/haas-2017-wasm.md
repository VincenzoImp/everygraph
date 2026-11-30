---
id: haas-2017-wasm
title: "Bringing the Web up to Speed with WebAssembly"
authors: Andreas Haas, Andreas Rossberg, Derek L. Schuff, Ben L. Titzer, Michael Holman, Dan Gohman, Luke Wagner, Alon Zakai, J. F. Bastien
year: 2017
venue: PLDI 2017
doi: 10.1145/3062341.3062363
fulltext: https://people.mpi-sws.org/~rossberg/papers/Haas,%20Rossberg,%20Schuff,%20Titzer,%20Gohman,%20Wagner,%20Zakai,%20Bastien,%20Holman%20-%20Bringing%20the%20Web%20up%20to%20Speed%20with%20WebAssembly.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2017-haas-wasm.pdf sha256:622cc5863c002b338c6616e6b013cbe7fd6cf07063fb73073e5499ce084e8ce9
read: partial
read_parts: [§1, §2.2 linear memory, §2.5 determinism, §2.6 omissions, §7 implementation notes on bounds checks]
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

**Results, with their conditions.** The performance section (§8) was not read here;
Jangda et al. 2019 measured whole programs later (`jangda-2019-notsofast`).

**Limits.** Pre-threads, pre-SIMD, pre-memory64.

**Takeaways for Everygraph.**
- ADR 0014's determinism promise across platforms holds on wasm32 only if results never
  depend on NaN bits (sota-numerics R-rules already) and if a failed memory growth is
  handled as a refusal, not a crash. The browser tier's memory planner (#108) must treat
  `grow_memory` failure as "budget smaller than planned" and refuse with ways forward —
  the same contract as native `InsufficientBudget`. Where: m9-01 scope. Test: a wasm
  build in Node with a capped `--max-memory`.
- Explicit growth with failure maps cleanly onto Everygraph's memory accountant: the
  browser budget is the most the linear memory may grow to.

**Safe claims and do-not-claim.** Safe: "Wasm's only sources of non-determinism in its
2017 design were NaN payload bits, resource exhaustion and host calls". Do not extend
that to threaded Wasm or relaxed SIMD (non-deterministic by design, sota-coverage).

**Citation leads.** Watt et al. (Weakening WebAssembly, OOPSLA 2019) on the threads
memory model; Wasm 3.0 deterministic profile; memory64 proposal.

**Decision proposed.** adopt (failed growth = refusal, in m9-01).
