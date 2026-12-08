---
title: Every property column round-trips: typed columns, the edge-type column and cold edge columns
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P1, risk:medium, size:M
---
**Goal.** A property column of the input reaches the graph file and comes back out with the same values: every supported type, the edge-type column, and the edge columns the user did not declare. Split out of {{#f2-43-parquet-arrow-rest}} on 2026-12-08, which keeps the readers (Arrow batches, node tables, dictionary pages, datasets, codecs): one lane each.

**Context.** The bounded Parquet reader (`everygraph_ingest::parquet`, PR #643) reads the type and extra columns as bytes and refuses other column types. The columns' layout is `docs/spec/eg-columns.md`; per-event columns and edge ids are ADR 0028.

**Acceptance criteria**
- [ ] Typed property columns: every supported column type round-trips from Parquet input to Arrow output with identical values, identical up to `docs/spec/eg-container.md` § 1 (canonical NaN, no −0.0) (moved from {{#m2-10-property-columns}})
- [ ] Edge-type column: reading a column beyond source, target, weight and time needs a public option, which has no name yet and needs a preview before it is built (`docs/spec/graph-semantics.md` § 2.6, § 9 item 8)
- [ ] Cold edge columns: the build stores every undeclared edge column once, in the `edges` scope, in input order; the out-adjacency and the in-adjacency carry the edge id as a per-event column (`docs/spec/eg-columns.md` § 6, ADR 0028); a test reads a cold value from either direction (from m2-10 and m2-11)

**Depends on** {{#m2-06-parquet-reader}}
