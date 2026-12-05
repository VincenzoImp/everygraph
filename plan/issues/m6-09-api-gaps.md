---
title: API gaps for v0.1 and the graph profile from the stats section
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:python, P1, risk:low, size:M, later
---
**Goal.** Each gap in the approved API gets a decided name, or a recorded decision not to offer it in 0.1. The graph profile, the one gap with real use and no building issue, is built.

**Context**
- The engines users compare us with have five things the approved API has no name for (`docs/research/sota-ingest-query.md` § 2.5, § 4 C9; `docs/api-sketch.md` § 7):
  - node tables (Kùzu, Neo4j GDS, igraph, graph-tool have node properties; {{#m2-06-parquet-reader}} reads node tables);
  - a public name for the edge-type column (Raphtory: layers; GDS: relationship types; Kùzu: rel tables);
  - a batch of path pairs on the multi-source BFS kernel (DuckPGQ runs bulk many-to-many paths this way);
  - a graph profile in one call;
  - bound parameters in filters (`g.filter(edges="value > $x", params={"x": 10})`, as GDS does).
- The graph profile had no building issue (audit `issues.md`, #183). Two precedents: NetworKit's profiles and NetworkX 3.7's `describe()` (r12 T18).
- The `.stats` sections ({{#f1-05-graph-stats}}, `docs/spec/eg-adjacency.md` § 3.3) are written at build: a degree histogram in log2 buckets for each adjacency (out, and in on a directed graph; the union is not written at build), the lists and entries above each power of two, and self-loops; the largest multiplicity is the provenance parameter `multiplicity.max`. So the degree part of the profile is read, not computed.

**Design**
- Naming rule: a method is named for what you get (`docs/api-sketch.md` § 2).
- `g.profile()` is a registry operation. It reads the stats section (degrees, loops, multiplicity) and, when asked, adds the component, core and community size distributions from stored results or by running those operations under the budget. Its result is a small table per distribution; `explain()` says which parts are read and which are computed.
- Node tables, the edge-type name, path pairs and bound parameters: a proposed name and signature each, the story it serves, the issue that builds it. The three that visibly add to the approved API (node tables, the profile, path pairs) get a preview page under `design/preview/` first, in the style of `design/preview/api.md`; the choices go into `design/DECISIONS.md` (CLAUDE.md § 8).
- `docs/api-sketch.md` § 6 gains a "Built" column that says which public names exist in the package.

**Acceptance criteria**
- [ ] `docs/api-sketch.md` § 7: each of the five gaps closed with its name, or kept open with the reason.
- [ ] Preview pages for node tables, the profile and path pairs exist, and `design/DECISIONS.md` records the choices.
- [ ] `g.profile()` and `everygraph run profile` exist from one registry entry. Its degree histogram equals the histogram of `degrees()` on the oracle graphs (test), and it reads no adjacency byte when only degrees are asked (I/O counter test).
- [ ] Every gap decided "build" has an issue that builds it.

**Depends on** {{#f1-05-graph-stats}}, {{#f1-01-engine-registry}}

**Design reference.** `docs/api-sketch.md` § 2, § 6, § 7; `design/preview/api.md`.
