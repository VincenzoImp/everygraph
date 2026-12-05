---
title: Showcase map 1: the Wikipedia link graph
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:launch, P0, risk:medium, size:M, later
---
**Goal.** One public map that everyone understands at a glance, with real labels, built by the released tools under a budget, from a script anyone can run.

**Context**
- English Wikipedia's link graph is about 10^7 nodes and several 10^8 links (estimate from the dumps' sizes): in range for one machine, and labelled by article titles, which shows semantic zoom.
- Approved as the first public showcase (`design/preview/choices.md` D3).
- The honest-map rules ({{#m5-12-honest-map}}) apply: captions say what the map shows and what it does not.

**Design**
- A script in the repository: the public dumps (pagelinks and page tables) → `.eg` with titles as ids and namespace and category as properties → communities → map → static export with search by title.
- Region labels from the top-PageRank titles of each region.
- Built with the CLI only, under a budget below the in-memory need of the build, with the default settings.
- A short write-up: what the map shows, what it does not, how to rebuild it.

**Acceptance criteria**
- [ ] The script rebuilds the map from the dumps; two runs give byte-identical `.egmap` files.
- [ ] Build time, peak memory (cgroup), bytes read and written and file sizes per phase are recorded in a result file, with the budget used.
- [ ] The link opens on desktop and in a mobile emulation in Playwright; searching an article flies to it (scripted check).
- [ ] The honest-map checklist of {{#m5-12-honest-map}} is filled in the PR.

**Depends on** {{#m8-12-cli-rest}}, {{#m5-04-search-index}}, {{#m5-12-honest-map}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/choices.md` D3; the viewer and export pages under `design/preview/style/`.
