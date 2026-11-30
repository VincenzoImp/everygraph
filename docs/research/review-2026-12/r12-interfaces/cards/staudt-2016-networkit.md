---
id: staudt-2016-networkit
title: "NetworKit: A tool suite for large-scale complex network analysis"
authors: Christian L. Staudt, Aleksejs Sazonovs, Henning Meyerhenke
year: 2016
venue: Network Science 4(4), 508-530 (arXiv 1403.3005, v4)
doi: 10.1017/nws.2016.20
arxiv: 1403.3005
fulltext: https://arxiv.org/pdf/1403.3005
local: /home/tux/graphlab/papers/r12-interfaces/2014-staudt-networkit.pdf sha256:b7fba3e11ff8b91f96980d71543ccce36aaa4bb2bc194b7259e122c9294ab36d
code: https://github.com/networkit/networkit @ 0c622017978899c9e8dfc052ee16ae62d935990d (MIT)
read: partial
read_parts: [§1-2, §3.4, §6, §7, §8.2 (memory and I/O paragraphs), §9; code: networkit/base.pyx:21-65, include/networkit/base/Algorithm.hpp, include/networkit/centrality/Centrality.hpp:20, networkit/cpp/auxiliary/SignalHandling.cpp]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:1403.3005; doi:10.1017/nws.2016.20
cites: []
cited_by: [angriman-2022-networkit]
---
**Problem and contract.** The design of NetworKit: a C++/OpenMP core with a Cython layer
and a Python front end, for interactive analysis of large networks in memory.

**How it works.** Two layers (§2.2, Fig. 1): C++ data structures and algorithms, Cython
wrappers, a "task-oriented" Python layer of about 4,000 lines over 45,000 lines of C++.
Algorithms are objects: construct with parameters, call `run()`, read the result
(`scores()`, `ranking()`). The C++ base class `Algorithm` holds only `run()` and
`hasFinished()`; `Centrality : Algorithm` holds the shared code, so a new centrality is
one subclass and gets derived measures (centralization, assortativity) "almost for free"
(§3.4). In the code, `Algorithm.run()` drops the GIL (`with nogil`, base.pyx:48).
Interruption is opt-in per algorithm: a RAII `SignalHandler` installs a SIGINT handler and
the algorithm polls `assureRunning()` (SignalHandling.cpp); 32 non-test source files use
it. Network profiles (§6.2) assemble many kernels into one report for Jupyter, HTML or
LaTeX: size, density, centrality distributions, their rank correlations, and the size
distributions of components, communities and k-shells. A node-link drawing is absent on
purpose.

**Results, with their conditions.** uk-2002 (260 M edges) occupies 9 GB in NetworKit,
93 GB in igraph and 14 GB in graph-tool (§8.2; 2014-era versions, machine in §8.1). The
authors note that loading a large graph "often takes far longer than the actual analysis"
(§8.2, GML input).

**Limits.** In-memory only. The three-step object pattern is verbose for one-off calls.
Interruption covers only the algorithms that poll it. The benchmark versions are old.

**Takeaways for Everygraph.**
- Network profile = the "graph profile in one call" of `m6-09-api-gaps`: a published,
  used precedent, with a list of contents. Where: m6-09. Cost: assembling kernels that
  0.1 has. Test: the profile of lj in one call within a few times the sum of its kernels.
- A base class with shared derived measures is the extension pattern r11 asks about:
  adding a centrality touches one subclass. Compare with Everygraph's registry (r11).
- Opt-in interruption is a known weakness: Everygraph's rule C-4 (every kernel checks at
  chunk boundaries) is stricter and should stay.
- Loading dominates analysis at scale: the same reason api-sketch constraint 3 makes
  loading through Everygraph the easy path.

**Safe claims and do-not-claim.** Safe: "NetworKit ships a one-call network profile";
"NetworKit's interruption is per algorithm". Do not quote the 2014 memory figures as
current.

**Citation leads.** Angriman 2022 (update); Koch et al. 2016 (NetworKit vs distributed
systems); Gephi streaming module.

**Decision proposed.** adopt (profile as precedent for m6-09); monitor the rest.
