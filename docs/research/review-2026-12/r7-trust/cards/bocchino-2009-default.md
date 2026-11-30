---
id: bocchino-2009-default
title: Parallel Programming Must Be Deterministic by Default
authors: Robert L. Bocchino Jr., Vikram S. Adve, Sarita V. Adve, Marc Snir
year: 2009
venue: 1st USENIX Workshop on Hot Topics in Parallelism (HotPar '09), 6 pages
doi: none
record: s2:756940aa22386c473e2eda967b6579c988f2e0da
fulltext: https://www.usenix.org/legacy/event/hotpar09/tech/full_papers/bocchino/bocchino.pdf
local: /home/tux/graphlab/papers/r7-trust/2009-bocchino-deterministic-default.pdf sha256:25e87bfc2f9ff8c9bbe4fd92faeb4e20851103b364b5961c80bc219e044ccb51
read: full
read_parts: [§1–7]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [blelloch-2012-internal, nguyen-2014-dig, gottesburen-2022-deterministic, arteaga-2014-bitrep]
---
**Problem and contract.** A position paper. A parallel program is deterministic if "for
a given input, every execution of the program produces identical externally visible
output" (§2). A model is deterministic by default if deterministic behavior is
guaranteed unless the programmer explicitly uses nondeterministic constructs.

**How it works (the argument).**
- Benefits (§2): reason about the program without interleavings; debug and test as
  sequential code; incremental parallelization; composition of deterministic parts.
- Costs are "not fundamental" (§2): static checks remove most runtime overhead; where
  speed needs internal nondeterminism, hide it behind an interface with deterministic
  external behavior (§4.2.1 "local nondeterminism": associative reductions, set inserts,
  connected components).
- Explicit nondeterminism (§5): constructs such as `foreach_nd` for algorithms with many
  acceptable answers, e.g. "graph clustering" and branch-and-bound; such code must be
  isolated so the rest stays deterministic.
- Mechanisms (§3–4): effect systems (Deterministic Parallel Java), runtime checks or
  speculation as fallback, encapsulated unsound operations.

**Results, with their conditions.** None; no measurements.

**Limits.** Language-level view; floating-point reassociation is not mentioned (their
"associative reductions" example is exactly where floats break the claim). No cost data.

**Takeaways for Everygraph.**
1. ADR 0014 is this paper's principle applied to a graph engine: deterministic default,
   `deterministic=False` (`fast`) as the explicit opt-in. Cite it as the origin of
   "deterministic by default" in ADR 0014 and the docs.
2. Their example of acceptable nondeterminism is "graph clustering": the mainstream view
   in 2009 put community detection on the nondeterministic side. Our choice to make
   Leiden deterministic by default goes beyond the paper; the price must stay stated
   (ADR 0014 already does: 2.4–3.0× at 16 threads).
3. Their "local nondeterminism behind a deterministic interface" is what our edge map
   does: threads finish in any order, but reductions run over fixed blocks and exact
   accumulators. Floats are the exception they missed; R4–R6 cover it.

**Safe claims and do-not-claim.** Safe: "deterministic-by-default parallel programming
was argued by Bocchino et al. (HotPar 2009)". Do not cite it for cost: it has no data.

**Citation leads.** Lee 2006 "The problem with threads"; Bocchino et al. OOPSLA 2009
(DPJ type and effect system); Bocchino et al. POPL 2011 (safe nondeterminism); Devietti
et al. DMP 2009; Olszewski et al. Kendo 2009.

**Decision proposed.** adopt (citation in ADR 0014 and docs; nothing to build).
