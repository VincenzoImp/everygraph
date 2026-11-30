---
id: hundepool-2026-sdchandbook
title: Handbook on Statistical Disclosure Control, second edition
authors: Anco Hundepool, Josep Domingo-Ferrer, Luisa Franconi, Sarah Giessing, Rainer Lenz, Jane Naylor, Eric Schulte Nordholt, Giovanni Seri, Peter-Paul De Wolf, Reinhard Tent, Andrzej Młodak, Johannes Gussenbauer, Kamil Wilak
year: 2026
venue: Center of Excellence on SDC (ESS / Eurostat STACE project), June 2026; first edition in book form Wiley 2012
doi: none for this edition (first edition book: 10.1002/9781118348239)
record: crossref:10.1002/9781118348239 (first edition, Wiley 2012; the second edition has no API record)
fulltext: https://sdctools.github.io/HandbookSDC/Handbook-on-Statistical-Disclosure-Control.pdf
local: /home/tux/graphlab/papers/r10-users/2026-hundepool-sdchandbook.pdf sha256:1dafc992520d029ca87452964c57bc05acf3e1e6354629a78d18c25199211d8f
read: partial
read_parts: [Ch. 5 §5.1–5.4 in full (frequency tables: risks, differencing, methods, cell key method), Tables 5.1–5.17; Ch. 4 §4.2.1 (sensitivity rules, intro and p% rule), §4.2.2 (secondary suppression, feasibility intervals), Tables 4.3–4.4]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** The European statistical offices' practice for protecting published
tables. Chapter 5: frequency tables (counts of people); chapter 4: magnitude tables (sums such as
turnover) and cell suppression. Full-coverage sources (registers, census) are the hardest case
(§5.2): there is no sampling uncertainty.

**How it works / results (the parts that matter here).**
- Risks (§5.2, Table 5.14): identification (cells of 1, or a 1 reached "through subtraction or
  deduction"); attribute disclosure (a row or column dominated by zeros); **group attribute
  disclosure** (all of a group falls in one category, Table 5.3: "all married individuals work
  full time"), which needs no identification; **disclosure by differencing** in three forms:
  geographical (two tables over slightly different areas; Tables 5.4–5.6 subtract to a table of
  2, 2, 0, 1, 0, 0), linking (tables sharing a population; Tables 5.7–5.10 reveal a unique
  female), and sub-populations or recoded categories (Tables 5.11–5.13 reveal a unique male in a
  derived 20–24 hours band). "If a cell requires protection in one table then it will require
  protection in all tables."
- Methods (§5.3, Table 5.15): **table redesign** (aggregate geography, collapse categories,
  thresholds) keeps counts exact and additive, but "provides relatively less disclosure control
  protection than other methods" and is used mostly for sample data. Cell suppression needs
  secondary suppression and "does not protect against disclosure by differencing". Post-tabular
  methods must be checked against every other output.
- **Cell key method** (§5.4): each record gets a random key; a cell's noise is a fixed function
  of the sum of its records' keys, so "the same cell is perturbed in the same way even when it
  appears across different tables". Totals are then not additive; restoring additivity is "not
  generally recommended". Publishing the maximum deviation is risky.
- Magnitude tables (§4.2.1): a minimum-frequency rule plus a (1,k) dominance rule is
  "inadequate"; the second-largest contributor can estimate the largest by subtraction (Example
  1: total 100,000, contributions 50,000 and 49,000, estimate 51,000, 2% off). The p% rule is
  recommended; its parameters must stay confidential. §4.2.2: from a table with suppressed cells
  one can always compute a **feasibility interval** for each hidden cell by linear programming
  (Table 4.3 example: bounds 3 and 6); a suppression pattern is valid only if those intervals
  are wide enough.

**Limits.** Written for statistical offices and tables of people with attributes, not graphs.
The chapter on frequency tables gives no numeric guidance on k. I read the chapters asked for,
not microdata (ch. 3) or output checking (ch. 6).

**Takeaways for Everygraph.**
- m5-15's design is **table redesign plus threshold** in SDC terms. It keeps exactness (our
  promise) but is the weakest family, and graphs loaded into Everygraph are usually
  full-coverage. Say so in the DECISIONS row and the docs.
- **Merging must not leave a single small group alone**: the aggregate or "other" made of
  below-k children must itself hold ≥ k nodes (and ≥ 2 members), or it is a cell recoverable by
  subtraction; same for "other" in a matrix row with one member. That is secondary suppression,
  in merging form. Add to m5-15 scope.
- **Differencing across two summary maps is the main open hole.** Two exports of the same graph
  with different k, resolution, seed or version are "geographical differencing" (overlapping
  regions) and "linking". Options: (a) document "one summary map per graph version", with the
  file recording an input digest kept private (not in the shared file) so the tool can warn on a
  second export with other parameters; (b) later, cell-key-style deterministic noise keyed by a
  secret, which fits D14 (same input, same output) and blocks averaging, but breaks exact
  additivity. (b) belongs to m9-12.
- **Magnitudes**: `internal` and `volume` are magnitude cells; a dominance or p% check on
  `volume` (largest member degree vs. the rest) catches hub disclosure. Add to m5-15.
- **Group attribute disclosure**: a region with zero internal edges, or whose only partner holds
  all its outside weight, tells something about every member. Report such regions at export.
- Publishing k: the handbook warns against publishing parameters of concentration rules and
  noise; for a plain size threshold the risk is low. Keep k in the caption (m5-15), do not
  publish any dominance threshold.

**Safe claims and do-not-claim.** Safe: "summary maps use threshold merging, a standard table-
redesign method of statistical disclosure control; it does not by itself protect against
differencing between releases". Do not claim merging "follows statistical-office standards" as
if that meant safety.

**Citation leads.** Brown 2003 and Duke-Williams & Rees 1998 (differencing); Costemalle 2019
(geographic differencing); Möhler et al. 2024 (geo-referenced SDC); Giessing 2016 (p-tables);
R packages `ptable`, `cellKey`; τ-ARGUS.

**Decision proposed.** adopt — merging rules, differencing warning and dominance check into m5-15;
cell-key method as an option in m9-12.
