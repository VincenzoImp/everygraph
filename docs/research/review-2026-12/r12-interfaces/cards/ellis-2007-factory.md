---
id: ellis-2007-factory
title: "The Factory Pattern in API Design: A Usability Evaluation"
authors: Brian Ellis, Jeffrey Stylos, Brad Myers
year: 2007
venue: ICSE 2007, 302-312
doi: 10.1109/ICSE.2007.85
fulltext: https://www.cs.cmu.edu/~NatProg/papers/Ellis2007FactoryUsability.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-ellis-factory.pdf sha256:7b302fc88377185d1af9f9338f2840a450eb931802cd7a026ad5ff91194b6de9
read: full
read_parts: [all sections §1-8; §2-3 and §5.6-8 completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: [myers-2016-apiusability]
---
**Problem and contract.** Is creating objects through factories harder than through
constructors? Twelve participants, Java, randomized conditions.

**Results, with their conditions.** Factories took significantly more time (p = 0.005).
In the abstract "thingies" task the median time to construct with a factory was 7:10 vs
1:20 with a constructor (§5.3). All twelve wrote a constructor call when asked to sketch
the code first.

§6.1: every participant first tried a constructor. The compiler message "Cannot
instantiate the type SSLSocket" was "the single most frequently heard comment"; it made
participants think they had a wrong import or a typo, and the documentation phrase "Used
only by subclasses" sent six of twelve to write subclasses. The authors name the message
that would have helped ("the constructor SSLSocket() is protected"). §2.3 and §6: a
**class cluster** (the constructor picks a private subclass) keeps the factory's benefits
with a constructor's usability. §6.3: half the participants still *preferred* the factory
in the debriefing, including those who struggled most: stated preference did not follow
performance.

**Limits.** n = 12; abstract factories in Java, not module-level functions in Python.

**Takeaways for Everygraph.**
- `eg.read(...)`, `eg.open(...)`, `eg.from_edges(...)` are module functions, the pandas
  idiom (`pd.read_csv`), not abstract factories; the study does not speak against them.
  But users who try `eg.Graph("x.eg")` first (the constructor reflex this study shows)
  should get a helpful error that names `eg.open` and `eg.read`. Today `eg.Graph("x.eg")`
  fails with a `TypeError` about the missing keyword-only arguments `memory`, `threads`
  and `temp_dir` (crates/everygraph-py/python/everygraph/_graph.py:287-294), which names
  internals and no way forward. Where: m6-01. Cost:
  one `__init__` that raises with ways forward. Test: a golden message test.

- The full read sharpens the fix: the study's worst cost was a misleading error, not the
  factory itself. Two options, both cheap: (a) `Graph.__init__` raises an error that
  names `eg.open(path)` and `eg.read(path)`; (b) a class-cluster constructor,
  `eg.Graph(path)` dispatching to `eg.open`. (a) keeps one way to do each thing; (b)
  removes the error. Proposed: (a), because (b) adds a second spelling of `open` with
  its own keyword set.
- §6.3 warns against judging an API by asking users which design they prefer; a usability
  check of the Python API needs tasks, not opinion polls (for r10 and T12).

**Safe claims and do-not-claim.** Safe: "in a Java study (n = 12), factories slowed object
creation versus constructors". Do not claim Python module functions are factories in
this sense.

**Citation leads.** Calcite (Mooty et al. 2010) as a mitigation.

**Decision proposed.** experiment (a guiding `Graph.__init__` error).
