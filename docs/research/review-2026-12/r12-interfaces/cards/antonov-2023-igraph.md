---
id: antonov-2023-igraph
title: "igraph enables fast and robust network analysis across programming languages"
authors: Michael Antonov, Gábor Csárdi, Szabolcs Horvát, Kirill Müller, Tamás Nepusz, Daniel Noom, Maëlle Salmon, Vincent Traag, Brooke Foucault Welles, Fabio Zanini
year: 2023
venue: arXiv preprint (cs.SI)
arxiv: 2311.10260
fulltext: https://arxiv.org/pdf/2311.10260
local: /home/tux/graphlab/papers/r12-interfaces/2023-antonov-igraph.pdf sha256:34eb776d04284a47db2362be45b189cc828eeb7b44b87f2fda0230751b4c9db8
code: https://github.com/igraph/python-igraph @ b2abfefeaa9a5eb1aeb9205ba76834f6ddd9151d (GPL-2.0); src/_igraph/igraphmodule.c:145-163, 1200-1202
read: full
read_parts: [all text, Fig. 1-3; code: interrupt and progress hooks, grep of Py_BEGIN_ALLOW_THREADS]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2311.10260
cites: []
cited_by: []
---
**Problem and contract.** Status report of igraph: a C core (about 1,100 user-facing
functions) with interfaces in Python (about 600 functions), R (about 750) and Mathematica.

**How it works.** One C core, thin per-language layers. 64-bit integers throughout (a
3.2 B-edge lattice built in 4 minutes on one core, Fig. 1; 512 GB machine). Python
interface: Jupyter support, plotting through Cairo, matplotlib and plotly, in-memory
conversion to and from NetworkX and graph-tool that keeps attributes, so a user can
"convert, call a function, convert back" (Fig. 3). Testing: CI on three OSes with address
sanitizers, 85% coverage of the C core, pixel tests of plots. In the code (not the
paper): the C core calls an interruption hook that runs `PyErr_CheckSignals()`, and a
progress hook that calls a Python handler; an exception in the handler interrupts the
computation (igraphmodule.c:145-163). The Python module never releases the GIL (no
`Py_BEGIN_ALLOW_THREADS` in src/_igraph).

**Results, with their conditions.** Download counts and line counts only (methods
paragraph). No usability study.

**Limits.** Self-report. Static numbered arrays, weak for dynamic graphs (Discussion).
Holding the GIL blocks other Python threads during a long call.

**Takeaways for Everygraph.**
- Converters both ways (to and from NetworkX, graph-tool) are what users of a big-graph
  library expect; Everygraph plans only the outbound direction plus readers
  (`m6-05-import-export`). An inbound `eg.from_networkx(G)` for small graphs costs little
  and removes a dead end; the size guard applies the other way. Where: m6-05 scope. Test:
  round trip of the oracle graphs with attributes.
- The progress-callback-raises-to-stop rule is the same as api-sketch § 2.9; igraph has
  shipped it for years, a sign it is workable.
- Releasing the GIL (Everygraph, D19) is an advantage over igraph and rustworkx that the
  comparison page can state.

**Safe claims and do-not-claim.** Safe: "igraph's Python interface converts to and from
NetworkX and graph-tool with attributes". Do not cite the paper's scalability figure as
an analysis benchmark: it measures graph construction only.

**Citation leads.** IGraph/M (Horvát 2023); Traag's leidenalg; the igraph governance
documents.

**Decision proposed.** experiment (an inbound converter in m6-05), otherwise monitor.
