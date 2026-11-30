---
id: jangda-2019-notsofast
title: "Not So Fast: Analyzing the Performance of WebAssembly vs. Native Code"
authors: Abhinav Jangda, Bobby Powers, Emery D. Berger, Arjun Guha
year: 2019
venue: USENIX ATC 2019, 107-120
fulltext: https://www.usenix.org/system/files/atc19-jangda.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2019-jangda-notsofast.pdf sha256:f3fd02bdff58579e7f01b59d67b2926939d9c1116d9edd56576db6719427ef8a
read: partial
read_parts: [abstract, §1 contributions, §4 setup and headline results, Table 2 caption]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref search (USENIX ATC 2019 has no DOI); https://www.usenix.org/conference/atc19/presentation/jangda
cites: []
cited_by: []
---
**Problem and contract.** How far WebAssembly is from native on whole programs, not
micro-kernels, and why.

**How it works.** Browsix-Wasm gives compiled Unix programs a kernel in the browser;
SPEC CPU runs under Chrome 74 and Firefox 66, compiled with Clang 4.0 natively and with
Emscripten for Wasm; five runs each (§4).

**Results, with their conditions.** Wasm is on average 1.55× slower than native in Chrome
and 1.45× in Firefox, peak 2.5× and 2.08× (abstract, §4). Causes: more loads and stores
(2.02× and 2.30× in Chrome) from register pressure and a weak allocator, more branches
from safety checks, more instruction-cache misses (§1).

**Limits.** 2019 engines, single-threaded, SPEC only. Engines have improved since; the
paper itself shows the 1.1×-of-native count rising from 7 to 13 kernels between 2017 and
2019.

**Takeaways for Everygraph.**
- ADR 0022's lab gap (lj end to end about 3 s in Chromium vs 1.3 s native at 32 threads)
  is in the range this paper predicts for single-thread code plus thread-count
  differences. It explains our number; it does not replace measuring Firefox (ADR 0022
  "not measured").
- Promise the browser tier by graph size and an approximate factor, never parity.

**Safe claims and do-not-claim.** Safe: "on SPEC CPU in 2019, Wasm was 1.45-1.55×
slower than native on average". Do not apply that factor to 2026 engines or to threaded
graph kernels.

**Citation leads.** Haas et al. 2017 (Wasm design); Yan et al. IMC 2021 (Wasm
performance); Wasm memory64 measurements.

**Decision proposed.** monitor.
