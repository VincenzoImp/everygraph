---
id: callahan-2006-vistrails
title: "VisTrails: Visualization meets Data Management"
authors: Steven P. Callahan, Juliana Freire, Emanuele Santos, Carlos E. Scheidegger, Cláudio T. Silva, Huy T. Vo
year: 2006
venue: SIGMOD 2006 (demonstration), pp. 745–747
doi: 10.1145/1142473.1142574
record: crossref:10.1145/1142473.1142574
fulltext: https://www.sci.utah.edu/~csilva/papers/sigmod2006.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2006-callahan-vistrails.pdf sha256:542e2453795ed33ce11818a26f2c35b86a72e8535bf20387c8eddd261f9c6e3b
read: full
read_parts: [§1–6, Fig. 1–3 captions]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [ragan-2016-provenance, xu-2020-provenancesurvey, shrinivasan-2008-aruvi]
---
**Problem and contract.** A three-page demo paper. Scientists produce many visualizations
with ad-hoc scripts; the result is a bitmap whose only provenance is a caption, so it often
cannot be reproduced (§1). Motivating case: an ocean-forecasting group whose composite
figures are pasted into PowerPoint by hand, with scale mismatches across runs (§2).

**How it works.** (§4, Fig. 1–3)
- A *vistrail* is a version tree of dataflows. Each edge stores the change actions from
  parent to child, not the dataflow itself (like the DARCS version system). Users can show
  the whole tree or only versions that were given a name ("annotated changes").
- Specifications are XML, so vistrails can be queried, shared and published with an image.
- A cache manager keys work on operations and their parameters; only new combinations are
  executed; spreadsheet cells share the cache.
- A visualization spreadsheet compares many dataflow instances side by side.

**Results, with their conditions.** None measured. The demo claims VisTrails "improves
usability, enables reproducibility, and greatly reduces the time" (§5) without data. An
alpha release was "being tested by a select group of domain scientists" (§5).

**Limits.** Demo abstract: no evaluation, no numbers, no user study. Design is for
scientific dataflows, not interactive navigation. Fuller descriptions are in Bavoil et al.
Vis 2005 and Callahan et al. SciFlow 2006 (not read).

**Takeaways for Everygraph.**
1. Everygraph's `.eg` provenance record and cache key (`docs/spec/eg-container.md` § 6)
   already follow the VisTrails idea for the *data* side: parameters plus inputs identify
   a result, and a cache hit is shown. Nothing to add there.
2. The failure VisTrails names, "all the scientist is left with is the bitmap" (§1), is
   the open gap in Everygraph's export path: m5-06's PNG/SVG of the view carries a caption
   and scale but not the source identity. Minimal fix: write into the exported SVG/PNG
   metadata (and optionally the caption) the view URL, `.egmap` name, engine version and,
   for `reveal="full"` only, the graph digest. Where: `plan/issues/m5-06-viewer-ux.md`
   criterion. Cost: small. Risk: privacy (paths and mtimes from `.eg` must never be
   copied; the digest is a fingerprint).
3. "Only named versions" filtering of a long history (§4) is a cheap way to keep history
   readable: the bookmark list idea (see shrinivasan-2008-aruvi).
4. Cheapest falsifiable test for (2): export a PNG, open it with a metadata reader, follow
   the stored URL, compare the rendered view to the export (same region ids, same
   selection). Fails if the URL does not restore the view.

**Safe claims and do-not-claim.** Safe: "VisTrails stores a version tree of dataflows as
change actions and shares them as XML (Callahan et al. 2006)". Do not claim: that VisTrails
was shown to improve reproducibility or speed (no data in this paper).

**Citation leads.** Bavoil et al. Vis 2005 (VisTrails main paper); Scheidegger et al.
2008 (three-layer provenance model); Freire et al. CiSE 2008 (provenance survey);
Koop et al. on VisTrails provenance for publications ("executable papers").

**Decision proposed.** adopt (2) as a small m5-06 criterion; the rest is background.
