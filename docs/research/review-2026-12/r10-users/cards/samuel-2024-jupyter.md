---
id: samuel-2024-jupyter
title: Computational reproducibility of Jupyter notebooks from biomedical publications
authors: Sheeba Samuel, Daniel Mietchen
year: 2024
venue: GigaScience 13 (2024), giad113
doi: 10.1093/gigascience/giad113
record: crossref:10.1093/gigascience/giad113
fulltext: https://www.db-thueringen.de/servlets/MCRFileNodeServlet/dbt_derivate_00064153/giad113.pdf (CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2024-samuel-jupyter.pdf sha256:b069adc73e4ba5ae48bf08f5814fbab759afb4b013b623d87d287fd934d4b92d
read: full
read_parts: [Background, Methods, Results, Discussion (limitations, implications), Conclusions, Tables 2–5, Figs. 2, 19–21, 27–28]
retrieved: 2026-11-30
area: r10-users
cites: [pimentel-2019-jupyter, rule-2018-notebooks]
cited_by: []
---
**Problem and contract.** Pimentel 2019 measured all of GitHub. This study measures notebooks
that are cited by peer-reviewed biomedical papers (PubMed Central), and repeats its own pipeline
two years apart (2021 run, 2023 rerun). It targets "methods reproducibility": same code, same
data source, results equal to those stored in the notebook.

**How it works.** PMC search "(ipynb OR jupyter OR ipython) AND github" on 2023-03-27 (first run
2021-02-24). Extract GitHub links from full text, clone the default branch, collect notebooks.
Python notebooks with dependency files (`requirements.txt`, `setup.py`, `Pipfile`) get a conda
environment with the declared Python version; others get Anaconda. Cells run once, top to
bottom; outputs compared with nbdime. Only the first error is counted. No Docker images used
even where present.

**Results, with their conditions** (2023 rerun; Fig. 2, Results).
- 3,467 publications, 2,660 repositories with notebooks, 27,271 notebooks; 22,578 Python;
  15,817 with declared dependencies were attempted; for 10,388 every dependency installed.
- 1,203 ran without error (7.61% of 15,817); 879 gave identical results (5.56%), 324 differed
  (2.05%). The 2021 run: 396 ran (9.50%), 245 identical (5.88%).
- Exceptions: 9,100 of 10,388 (87.6%). ModuleNotFoundError plus ImportError: 6,588 (41.65%);
  FileNotFoundError/IOError: 1,249 (7.9%); NameError: 390 (2.47%) (Results, Fig. 19, Table 5).
- 122 repositories cited in papers no longer existed; the 49 missing in 2021 were still missing.
- Table 2: among notebooks that ran, 344 of 879 identical ones had `setup.py` and 353 had
  `requirements.txt`; among the 324 that differed, 0 and 1. The identical group also had a
  higher markdown/code ratio (0.73 vs 0.49).
- The authors name the causes of "ran but differed": unpinned versions, random functions,
  dynamic data, cells run more than once or in another order originally (Results, after Fig. 28).

**Limits.** Authors: Python only, GitHub only, default branch only, PMC only; first error only;
no manual fixes; no Docker; unpinned dependencies get the newest version; no inferential
reproducibility. What I see: the percentages use different denominators (of 15,817 attempted,
of 10,388 installed) and are easy to misquote; Table 2 is descriptive with no test; the
dependency-file effect is confounded with "authors who care" (markdown ratio, recency). The
rerun took 43 days with cluster outages and some notebooks were excluded for hanging, which is
itself a reproducibility hazard of the method.

**Takeaways for Everygraph.**
1. *Peer review does not catch it.* Even in reviewed papers, about 5.6% of attempted notebooks
   reproduce. Everygraph's users in research will cite maps and tables. The cheapest thing that
   helps is to make the version and input identity travel with every output: the `.eg` result
   provenance already has it; the shared `.egmap` metadata (`egmap.md` § 2.2) does not (only
   name, description, attribution). Proposal: add `engine` (version) and `graph` (the graph
   identity hash of `eg-container.md` § 6) to the `.egmap` metadata for `reveal="full"`, and
   `engine` alone for `"summary"` (the identity hash of the graph is a fingerprint and needs a
   privacy decision; a BLAKE3 hash does not reveal content but lets someone holding the same
   file confirm it). Cost: two JSON keys. Test: a reader shown a shared map can state which
   Everygraph version and which input made it. Where: `docs/spec/egmap.md` § 2.2, decision row
   next to "What a shared map reveals".
2. *Code rot of dependencies dominates.* Most failures are imports. Everygraph pins its own
   kernels by version (`version` in the cache key); a minor release that changes a kernel
   result must change `version`, or old notebooks silently change. This is already in § 2.10–2.11;
   a CI test that re-runs a stored notebook from the previous release would hold it.
3. *Missing repositories.* 122 cited repositories vanished. A shared `.egmap` + `viewer.html`
   is self-contained (one static file plus viewer), which is the right shape: nothing to
   install to view. Keep `viewer.html` free of CDN dependencies (m5-09), or a shared map rots
   like these notebooks.

**Safe claims and do-not-claim.** Safe: "Of 15,817 Python notebooks from biomedical papers that
declared dependencies, 1,203 ran without error and 879 reproduced their stored results (Samuel
and Mietchen 2024, Fig. 2)". Do not claim it measures all notebooks of those papers (22,578
Python notebooks; those without dependency files were not run in the rerun as described in the
abstract), or that dependency files cause reproducibility (Table 2 is correlational).

**Citation leads.** Samuel and Mietchen 2022 preprint (arXiv 2209.04308, the 2021 run);
ReproduceMeGit (Samuel and König-Ries 2021); Goodman et al. 2016 "What does research
reproducibility mean?"; eLife Executable Research Articles; nbdime.

**Decision proposed.** experiment — add `engine` and (for full maps) the graph identity to the
`.egmap` metadata, and test with a "which version made this map" reader task.
