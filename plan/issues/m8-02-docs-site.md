---
title: Documentation site and published specifications
milestone: F5 · Packages and v0.1 launch
labels: type:docs, area:docs, P0, risk:low, size:M, later
---
**Goal.** A user can learn the product, look up any operation, and write an independent reader of our formats from the site alone.

**Context**
- Operation names, parameters and help come from the registry ({{#f1-01-engine-registry}}), so the API reference can be generated, not written (r12 T9).
- Users and agents look for functions by the names they know from other libraries (`horvath-2019-longtail`, `orlanski-2026-librarydesign`): the docs need a cross-library name map (r12 T13) and concept pages that state design intent (`robillard-2009-hardtolearn`).
- A docs check by an agent is a regression test when its generated code is run and failures are counted (r10 L5). LLM scores agreed with human reviewers only at Spearman 0.75 and 0.71 over 7 platforms, with exact p = 0.066 and 0.088, and the code never run (`meng-2025-revisiting`): never usability evidence.
- `explain()` shows bytes, passes, the read mode and measured rates, never predicted seconds (REPORT § 6.8). The concepts page must explain exactly that.

**Design**
- Production practice: Polars, DuckDB and GDAL generate their API reference from the code and run their examples in CI.
- The quickstart: `pip install`, read a file, PageRank, communities, `g.map().show()`; it names the default budget, how to change it, and what a refusal says. It runs in CI from a clean environment with the built wheel. The ten user-story tutorials are {{#m7-10-tutorials}} (0.2); the guides of 0.1 cut a story at the first step 0.1 does not support and link to that tutorial.
- Pages: the quickstart, task guides, concepts (the memory budget, regimes and read modes, what `explain` shows, determinism, how to read a map), the API reference (Python, Rust, CLI) generated from the registry and the stubs, format specifications (`.eg`, the adjacency codec, `.egmap`, the graph model).
- A cross-library name map: for each operation, the NetworkX, igraph and NetworKit names, used as search keywords and listed on the operation's page.
- "How it compares": fair, sourced comparisons and "use X instead when…" for NetworkX, igraph, NetworKit, Gephi, Neo4j, DuckDB/DuckPGQ, LadybugDB, cosmos.gl, Graphistry. Every performance statement links to its result in {{#m8-03-public-benchmarks}}.
- A limits page: what is not supported, and the known weak cases.
- Versioned docs, search, examples executed in CI. Styles, fonts, icons and the mark from `@everygraph/style` (`design/system/`); `design/system/tools/lint_colours.py` passes.
- The agent docs check (r10 L5): an agent given only the docs writes code for each user story; the code is run; pass rate, wrong results and exception classes are recorded per release.

**Acceptance criteria**
- [ ] Every operation of the registry has a generated reference page with its names in NetworkX, igraph and NetworKit where they exist (test: the page list equals the registry list).
- [ ] Every example on the site runs in CI; the quickstart runs from a clean environment with the built wheel on Linux, macOS and Windows runners.
- [ ] The landing page links each of the ten user stories to its guide or to the 0.2 issue that will add it.
- [ ] The format specifications are complete enough that the Python readers `tools/eg_container.py` and the `.egmap` reader are written from them alone (as done for {{#m2-01-container-spec}} and {{#m5-02-tile-format}}).
- [ ] The agent docs check runs in CI on demand and writes its counts to a result file; the docs never quote them as usability.
- [ ] `lint_colours.py` passes.
- [ ] The statements the ADRs require of the documentation are on the site: what out of core costs per kernel (ADR 0011: close to in RAM for compute-bound kernels, one read of the data per pass for drive-bound kernels unless data stays resident); what "deterministic" promises as ADR 0014's table says it (each property guaranteed, shown in the lab only, or not promised), and never more; random access under a budget smaller than its working set uses per-phase `MADV_RANDOM` and costs a few reads of the data per pass, never "mmap under pressure" (ADR 0029). A check lists each required statement and the page that holds it (2026-12-06)
- [ ] Every landscape claim the site makes about other tools is checked again against its source at release time, and `docs/FINDINGS.md` § R (web research, no measurement) is updated: a claim that no longer holds is corrected or removed (2026-12-06)

**Depends on** {{#f5-01-python-core}}, {{#m8-12-cli-rest}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/style/web.html`: headline "Every graph, every size, every machine." in ink, no performance numbers until the released software is measured, and a "When to use something else" section.
