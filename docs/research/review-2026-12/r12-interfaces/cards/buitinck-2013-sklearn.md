---
id: buitinck-2013-sklearn
title: "API design for machine learning software: experiences from the scikit-learn project"
authors: Lars Buitinck, Gilles Louppe, Mathieu Blondel, Fabian Pedregosa, Andreas C. Müller, Olivier Grisel, Vlad Niculae, Peter Prettenhofer, Alexandre Gramfort, Jaques Grobler, Robert Layton, Jake VanderPlas, Arnaud Joly, Brian Holt, Gaël Varoquaux
year: 2013
venue: ECML PKDD Workshop on Languages for Data Mining and Machine Learning
arxiv: 1309.0238
fulltext: https://arxiv.org/pdf/1309.0238
local: /home/tux/graphlab/papers/r12-interfaces/2013-buitinck-sklearn-api.pdf sha256:f22a7040cb0846330393f429dd8fffb1c94f2aaa8e6e1a05b06644f24c636940
read: full
read_parts: [§1-7]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:1309.0238
cites: []
cited_by: [bonald-2020-sknetwork]
---
**Problem and contract.** The design rules of the scikit-learn API, written by its
maintainers. It is a design report, not a study with users.

**How it works.** Five principles (§2.1): consistency (few methods, the same on every
object), inspection (parameters and learned values are public attributes), no
proliferation of classes (data stay NumPy arrays or SciPy sparse matrices), composition,
and sensible defaults. The public interface works on batches, never one sample per call,
because per-call overhead would tie the library to a slow implementation (§2.2). An
estimator's constructor only stores parameters; `fit` does the work and returns `self`
(§2.3). Extension is by duck typing: a third-party object that follows the conventions
plugs into pipelines without inheriting a class (§3.4). "A library, not a framework"
(§3.4). Few required dependencies (§4).

**Results, with their conditions.** No measurements of usability. Adoption figures of 2013
only (§1).

**Limits.** Self-report by the designers. The estimator/model fusion is defended on taste
and maintenance cost, not on a study (§2.3). Model persistence was unsolved (§6).

**Takeaways for Everygraph.**
- The batch rule (§2.2) is the same rule as api-sketch constraint 1 ("nothing takes or
  returns one node at a time"). It is a recognised design principle, not only our lab's
  finding. Where: `docs/api-sketch.md` intro. Cost: none.
- "Non-proliferation of classes": scikit-learn keeps data in the ecosystem's types. Our
  equivalent is returning Arrow tables instead of custom containers; the api-sketch already
  does it, but has ten object kinds (§3). Each kind should earn its place. Cheapest test:
  count the object kinds the ten stories really need.
- Duck-typed extension is the reason third parties can add estimators. Everygraph has no
  public extension point for algorithms in Python (api-sketch § 8: none planned). Monitor.
- Parameters as public, inspectable values: our `Table.meta["parameters"]` plays this role.

**Safe claims and do-not-claim.** Safe: "scikit-learn's designers argue for batch-only
public interfaces and few object kinds". Do not claim that the paper measured usability.

**Citation leads.** Pedregosa 2011 (JMLR); Gensim's iterator style (§5) as the
streaming alternative; later sklearn SLEPs on the array API dispatch.

**Decision proposed.** adopt (as supporting rationale for constraints already in the
api-sketch); no change.
