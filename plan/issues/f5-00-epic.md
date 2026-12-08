---
title: F5 epic: packages and the v0.1 launch
milestone: F5 · Packages and v0.1 launch
labels: type:epic, area:launch, P0, later
---
Tracking issue for milestone F5.

**Goal.** Version 0.1 as the owner defined it: a file becomes a graph; kernels and community detection run inside a budget; the map opens in a browser; the command line and the Python package install on Linux, macOS and Windows. F5 packages what F0–F4 built and launches it (`docs/research/review-2026-12/REPORT.md` § 9.1). 0.1 is the first frozen release: the `.eg` and `.egmap` formats and the public names freeze here. Unfrozen pre-releases of the engine, the command line and Python come out after F2 ({{#f2-98-pre-release}}).

**The user's whole contract** (owner, 2026-11-30): `eg.read(...)` or `eg.open(...)`, `g.pagerank()`, `g.communities()`, `g.map().show()`; nothing to configure; optional `eg.config(memory=...)` and `g.explain()`. The command line lists the same operations, from the same registry.

**Issues, in order of work**
- Python: {{#f5-01-python-core}}, {{#m6-03-arrow-interop}}, {{#m6-04-in-memory-constructors}}, {{#m6-05-import-export}}, {{#m6-09-api-gaps}}, {{#m2-37-columns-by-position}}
- Packages and the public API: {{#f5-02-api-stability}} (the wheels are built in F2, {{#m6-02-wheels}})
- The `.eg` freeze: {{#m2-36-format-freeze}} (its decisions were taken in F1)
- Command line: {{#m8-12-cli-rest}} (`doctor`, stopping, completions; `map` and `open` are F4's, {{#f4-04-map-entry-points}})
- Rust: {{#f5-06-rust-embedding-api}} (the embedding API of `docs/api-sketch.md` § 4 over the registry)
- Map out of the engine: {{#f5-03-map-export-gephi}}
- Documentation (quickstart included): {{#m8-02-docs-site}}, {{#m8-16-previews-follow-contract}}, {{#m8-14-brand-files}}
- Evidence: {{#m8-03-public-benchmarks}}, {{#m8-04-showcase-wikipedia}}, {{#f5-04-v01-acceptance}}
- Owner's hands: {{#m8-10-legal-opinions}}, {{#f5-07-organization-repositories}}
- Close and release: {{#f5-05-close}}, then {{#m8-08-release}}

**Exit criteria of 0.1** (REPORT § 9.1; there are no numeric targets)
- [ ] The guarantees of REPORT § 8.2 hold in every cell of the validation subset, on this host restricted and on the GitHub runners (Linux, macOS, Windows): {{#f5-04-v01-acceptance}}
- [ ] The owner's 0.1 works end to end: a file becomes a graph; every 0.1 operation runs inside a budget, also on a graph of more than 2^27 nodes; communities run on Friendster under a budget smaller than in RAM; the map of a 10^9-edge graph is built under a budget and opens from a static URL: {{#f5-04-v01-acceptance}}
- [ ] `pip install everygraph` works on Linux, macOS and Windows; the CLI and Python list the same operations from one registry: {{#m6-02-wheels}}, {{#f5-01-python-core}}
- [ ] The oracle's certificates catch the wrong outputs of r7 E3; the paired-round gate runs on benchmark changes (built in F2; checked again in {{#f5-04-v01-acceptance}})
- [ ] Every kernel has an official like-for-like comparison with the best known implementation, and every gap is recorded with its cause and an issue: {{#m8-03-public-benchmarks}}
- [ ] F0 is closed, and the last simplification pass found no unused or duplicated code: {{#f5-05-close}}

**Beside 0.1, not a gate:** the Graphalytics track ({{#m8-11-graphalytics-eligibility}}, milestone G).

**After 0.1:** {{#v02-00-epic}}; the later threads {{#x-scale-00-epic}}, {{#x-dyn-00-epic}}, {{#x-ui-00-epic}}, {{#x-an-00-epic}}, {{#x-proj-00-epic}}; research {{#rs-00-epic}}.
