---
id: orlanski-2026-librarydesign
title: "Can Agents Design Libraries for Agents?"
authors: Gabriel Orlanski, Alex L. Zhang, Avi Trost, Vincent Sunn Chen, Frederic Sala, Aws Albarghouthi, Ludwig Schmidt
year: 2026
venue: arXiv preprint (cs.AI), 29 Sep 2026; not peer reviewed
doi: 10.48550/arXiv.2609.36730
arxiv: 2609.36730
fulltext: https://arxiv.org/pdf/2609.36730
local: /home/tux/graphlab/papers/r12-interfaces/2026-agents-libraries.pdf sha256:cf3848a67a7e905e2548de505ea5f9f76a5f18df4d63844f7408990545c3af4d
read: full
read_parts: [§1-6 with Tables 1-3 and Fig. 1-6; Appendix H (how agents search libraries, Tables 10-11); Appendices A-G, I-J skimmed]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (rank 209, linked to 3 seeds); arXiv:2609.36730
cites: [ellis-2007-factory, piccioni-2013-apiusability, robillard-2009-hardtolearn, myers-2016-apiusability]
cited_by: []
---
**Problem and contract.** How good is a library for *agent* users, and do agents use a
library well? LibraryDesignBench: 15 library-design tasks in 4 languages (one is a Rust
CLI parser scored against clap), 242 expert-validated downstream problems. A library is
scored only by how correct and how small the programs of three downstream agents are
(score = tests-passed² × simplicity against an idiomatic reference built on the
production library; simplicity averages four static measures).

**Results, with their conditions.** (Table 1; three designs per task, 95% CIs.)
Correctness does not separate libraries (84-87% of tests pass everywhere, 86.4% with no
library). Production libraries add 12.3 points over no library, by shorter programs. An
audit of 810 too-long solutions: 64% of excess code comes from **rigid or verbose
interfaces**, 14% from missing capabilities. Appendix H (10,164 trials, 412,802 shell
commands): agents **search by identifier-shaped names they already expect** (64-87% of
grep patterns); with a minimal prompt 24% of trials never open a well-known library and
import it from memory; 88-91% of "the library lacks X" claims come before the first
write, and only 22-38% follow a search for X; solutions import from the library root in
91% of Python cases, copying the documented idiom (`import pandas as pd`). Higher
reasoning effort reads 15 files instead of 2.

**Limits.** Preprint; agents only, specific 2026 models and harnesses (the same designer
scores 47.5 or 39.9 by harness); static simplicity, not runtime or maintainability; three
runs per task.

**Takeaways for Everygraph.**
- Agents are a stated user group (ux-contract, r10). For a new library they cannot recall,
  they find functions by guessing names from libraries they know. This strengthens T13:
  NetworkX and igraph names as aliases or search keywords in the docs and stubs, so a
  grep for `betweenness_centrality` or `community_multilevel` lands on Everygraph's name.
- Agents copy the README idiom and import from the root: `import everygraph as eg` and
  every common call reachable as `eg.x` or `g.x` (api-sketch already does this) — keep
  the README's first example the canonical one.
- Agents conclude early that a capability is missing. Errors for unknown names should
  name the closest existing operation (as Python's own "Did you mean" does), and
  `eg.help()`-style listings help; cheap, and it serves humans too (T14).
- Rigid or verbose interfaces, not missing features, made agents write more code: an
  argument for one-call operations with good defaults (api-sketch's `g.pagerank()`) over
  builder chains.

**Safe claims and do-not-claim.** Safe: "in a 2026 benchmark (preprint), most excess code
agents wrote came from rigid or verbose interfaces (64%), and agents searched libraries by
names they already expected". Do not transfer the scores to humans, and do not cite the
model rankings.

**Citation leads.** Ma et al. 2026 (agents pass tests while leaving the library unused);
Trivedi and Schmitt 2026 (cognitive complexity and agent effort); LibraryUseBench.

**Decision proposed.** adopt (name aliases in docs and stubs; "did you mean" errors),
both inside T13 and T14.
