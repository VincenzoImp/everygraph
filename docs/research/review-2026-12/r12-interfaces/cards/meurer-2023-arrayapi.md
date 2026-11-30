---
id: meurer-2023-arrayapi
title: "Python Array API Standard: Toward Array Interoperability in the Scientific Python Ecosystem"
authors: Aaron Meurer, Athan Reines, Ralf Gommers, Yao-Lung L. Fang, John Kirkham, Matthew Barber, Stephan Hoyer, Andreas Müller, Sheng Zha, Stephannie Jiménez Gacha, Leo Fang, Tyler Reddy, Saul Shanabrook, Hameer Abbasi, Alexandre Passos
year: 2023
venue: Proceedings of the 22nd Python in Science Conference (SciPy 2023)
doi: 10.25080/gerudo-f2bc6f59-001
fulltext: https://pdfs.semanticscholar.org/6229/daf67ded2d5796191b6a63d2cb31de905332.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2023-meurer-arrayapi.pdf sha256:0aaedf1e12442932870713ce0cc77277a577cc79225e3239b5403aa8b07e3f42
read: full
read_parts: [all sections: introduction, history, objectives, design principles, methodology, the standard, status, adoption, tooling (test suite, array-api-compat), discussion with Fig. 2, future work, conclusion; completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.25080/gerudo-f2bc6f59-001 (author list as printed; confirm in references.bib)
cites: [harris-2020-numpy]
cited_by: []
---
**Problem and contract.** Many array libraries copied NumPy and drifted apart. A
consortium specifies a common array API so that consuming libraries (SciPy,
scikit-learn) accept arrays of any conforming library.

**How it works.** Objectives (consumers accept many array libraries; shared APIs; a ready
API for new libraries; low switching cost) and explicit non-objectives: no merging of
libraries, **no backend-switching system ("switch via a single setting")**, no mixing of
libraries in one call. Principles: standalone functions, a minimal array object, no
dependencies, compilable signatures (output type predictable from inputs), consistency,
deference to existing standards (IEEE 754), universality (only what most libraries
already have). Method: extract the public APIs of seven libraries and intersect them;
instrument downstream test suites to count which functions and arguments are used, and
rank by use. Consumers get the namespace from the array (`xp = x.__array_namespace__()`)
and exchange data through DLPack.

**Results, with their conditions.** A specification and a test suite; usage counts from
downstream test suites (NetworkX among them).

Fig. 2 (i9-9900K, RTX 2080, 10 runs averaged): scikit-learn LDA ported to the standard runs
1.9× (PyTorch CPU) to 45.1× (PyTorch GPU) faster than NumPy for fit. SciPy's Welch method
is 1.4× to 52.4× faster with library-specific stride tricks, but **12-25× slower than
NumPy on every non-NumPy backend when written strictly with standard APIs** (Fig. 2d).
The authors conclude the standard "will never fully eliminate" library-specific code.
Tooling: a Hypothesis-based conformance suite that runs against any conforming library,
and `array-api-compat`, a thin vendorable layer that wraps only the non-compliant calls
and passes compliant ones through.

**Limits.** A standard is slow; consumers still special-case libraries. The benchmarks are
two kernels on one machine, with no variance reported.

**Takeaways for Everygraph.**
- Two interop models exist in Python. NetworkX dispatch switches the implementation
  behind one API by configuration; the array API explicitly refused that model and
  standardized a namespace taken from the object. For Everygraph the object model fits
  the Arrow PyCapsule (`__arrow_c_stream__`) route already chosen in D19: interop by a
  data protocol, not by taking over another library's functions.
- Their method (rank functions by recorded use in downstream test suites) is a cheap,
  evidence-based way to pick the first ~60 NetworkX functions of `m6-06-networkx-backend`
  instead of "by usage" guesses. Where: m6-06 scope. Cost: run a few downstream suites
  with NetworkX instrumented. Test: the ranked list.
- The full read adds a caution for T1: code written against a portable interface lost
  12-25× against code using one library's internals (Fig. 2d). A NetworkX backend gives
  native speed only where it implements the call; generic NetworkX code that walks
  `G.adj` dicts stays slow or forces reification. This supports measuring m1-19 with
  real scripts, not with implemented calls only.
- The standard prefers standalone functions to methods ("function-based APIs are
  generally preferred", design principles). This is a rule for code written against many
  array libraries, not for end users of one library; it does not contradict Choice 3,
  whose evidence is a study of end users (`stylos-2008-placement`).
- `array-api-compat`'s pattern (pass compliant calls through, wrap the rest) is the same
  shape as nx-cugraph's compat graph (`nxcugraph-2026`).
- "Output type predictable from inputs" matches our rule that every result is a table
  with fixed columns (api-sketch § 3.4).

**Safe claims and do-not-claim.** Safe: "the array API standard deliberately excludes a
backend-switching system". Do not claim it covers dataframes or graphs.

**Citation leads.** NEP 18/47; dataframe interchange protocol; DLPack; array-api-compat;
scikit-learn array API dispatch.

**Decision proposed.** adopt (usage-ranked function list for m6-06).
