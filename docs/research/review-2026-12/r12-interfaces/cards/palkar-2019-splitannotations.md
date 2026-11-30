---
id: palkar-2019-splitannotations
title: "Optimizing Data-Intensive Computations in Existing Libraries with Split Annotations"
authors: Shoumik Palkar, Matei Zaharia
year: 2019
venue: SOSP 2019
doi: 10.1145/3341301.3359652
fulltext: https://cs.stanford.edu/~matei/papers/2019/sosp_split_annotations.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2019-palkar-splitannotations.pdf sha256:96a0798d04cc2515288135d1d9cbea7daa30c263db067804a0b6fa0955bfa267
read: partial
read_parts: [abstract, §1, §2 overview, §4 (Future<T>, determining evaluation points in Python and C), §5 implementation size, §6 headline results]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/3341301.3359652 (seed resolution)
cites: []
cited_by: []
---
**Problem and contract.** Pipelining and parallelizing chains of calls to existing
libraries (NumPy, pandas, MKL, ImageMagick) without rewriting them: annotate each
function with how its arguments split into pieces.

**How it works.** Annotated functions return lazy placeholders (`Future<T>` in C; in
Python, objects whose `__getattribute__` forces evaluation); calls build a task graph;
on access, the runtime (Mozart) splits inputs into cache-sized pieces and runs the chain
piece by piece across threads (§4). About 3,000 lines of Rust plus 1,500 of Python.

**Results, with their conditions.** Up to 14.9× over single-threaded libraries and up to
4.7× over already-parallel ones by data movement; within 1.2× of compilers on most of
15 workloads and faster than them in two by reusing hand-tuned code (§6; 16 threads).

**Limits.** Gains need chains of element-wise or splittable steps; forcing points must be
caught everywhere (memory protection in C).

**Takeaways for Everygraph.**
- The API-level form of "scan sharing and operator fusion" (QUESTIONS.md, the engine):
  laziness at the call boundary lets a runtime fuse several calls into one pass. In
  Everygraph the lazy part is the view (api-sketch § 3.3); whole-graph results are eager.
  Fusing two kernels over one edge pass (for example `degrees` and `pagerank` on a view)
  would need lazy results or an explicit batch call. Proposal for r11: a batch form
  (`g.compute(["pagerank", "kcore"])` or the planner noticing repeated passes) rather than
  lazy results, which would break "results are eager and printed" (api-sketch § 2.6).
  Cost unknown; the edge-map framework decides feasibility.

**Safe claims and do-not-claim.** Safe: "lazy wrappers around existing library calls
enabled cross-call pipelining with up to 4.7× over parallel libraries (SOSP 2019)". Do
not transfer the speedups to graph kernels.

**Citation leads.** Weld (Palkar et al. CIDR 2017; VLDB 2018); Dask delayed; Polars lazy.

**Decision proposed.** defer (to r11: batch calls vs lazy results).
