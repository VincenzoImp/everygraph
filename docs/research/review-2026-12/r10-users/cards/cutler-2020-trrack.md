---
id: cutler-2020-trrack
title: "Trrack: A Library for Provenance-Tracking in Web-Based Visualizations"
authors: Zach Cutler, Kiran Gadhave, Alexander Lex
year: 2020
venue: IEEE VIS 2020 (short paper)
doi: 10.1109/VIS47514.2020.00030   # the brief's 10.1109/VIS47514.2020.00024 is a different paper (COVID decision making)
record: crossref:10.1109/vis47514.2020.00030
fulltext: https://osf.io/wnctb/download (OSF preprint, doi:10.31219/osf.io/wnctb)
local: /home/tux/graphlab/papers/r10-users/2020-cutler-trrack.pdf sha256:275870c3550225f2f98f0e68e59b03e07a04b2187642e7be036162e61ae31dbb
code: https://github.com/Trrack/trrack @ 916fc6185bd45c5cd4a64626a414902e255f8178 (BSD-3-Clause; @trrack/core 1.4.0, v2 rewrite) and https://github.com/visdesignlab/trrack @ d5c35146667bfc40bd67293a643ef91dc09c2262 (BSD-3-Clause; v1, the version of the paper); clones in /home/tux/graphlab/scratch/competitors/trrack and trrack-v1
read: full
read_parts: [§1–10, Figs. 1–2; code: packages/core/src/provenance/trrack.ts (v2), packages/trrack-core/src/Provenance/ProvenanceCreator.ts and FirebaseFunctions.ts (v1)]
retrieved: 2026-11-30
area: r10-users
cites: [ragan-2016-provenance, xu-2020-provenancesurvey, heer-2008-histories, gratzl-2016-clue]
cited_by: []
---
**Problem and contract.** Web visualizations rarely have undo, history or shareable state,
because each team builds it by hand. Trrack is a TypeScript library that records a provenance
graph of application states, so that a tool gets undo/redo, jump-to-state, URL sharing,
annotation and bookmarks, export for logging, and a tree view (TrrackVis). The developer must
define one state object that fully describes the application. A short "applications note": no
user evaluation, no performance measurement.

**How it works.**
- A branching provenance graph: each recorded action makes a node; moving to an old node and
  acting makes a branch (§4).
- Storage by *differential states*: a node holds either a full state ("checkpoint") or a
  JSON-patch from the last checkpoint. Code (v2, `trrack.ts` `determineSaveStrategy`): a patch
  is stored if the number of distinct top-level keys changed is less than half the state's
  top-level keys, else a checkpoint. Reading a node applies the patches along the tree path
  from its checkpoint (`getState`, `getPath` via lowest common ancestor).
- Metadata per node: label, event type, annotation strings, bookmark flag, free metadata,
  "artifacts" (v2 `annotations`, `bookmarks`, `artifact` APIs). "Ephemeral" actions (hover) are
  logged but skipped by undo (§4).
- Sharing: in v1 (`ProvenanceCreator.ts`, option `loadFromUrl`), the *current* state is
  serialized, LZ-compressed into a URL parameter, and written with `history.replaceState`
  on every change; loading a URL with the parameter restores that state. Only the current
  state travels, not the history. Persistence: v1 has a Firebase logger; both versions export
  and import the whole graph as JSON (`export()`, `import()`).
- Uses (§6): four tools, including a crowdsourced study of multivariate network visualization
  where Trrack logged study-level and task-level provenance.

**Results, with their conditions.** There are no user or performance results. The one number:
URL sharing "successfully tested ... with over 150 keys describing a state" (§8). No size in
bytes, no browser limit tested.

**Code reading (what the paper claims vs what ships).**
- In the current repository (v2, @trrack/core 1.4.0, last commit 2026-04-09), URL sharing is
  not implemented: `done()` prints `'Setup later for URL sharing.'`. Firebase persistence is
  gone. Only JSON export/import remains.
- v1 uses `replaceState`, so the browser's Back button never moves through states; undo is
  only through the library's own UI.
- The save-strategy threshold is a fixed "half the top-level keys" rule; the paper lists the
  checkpoint frequency as an open question (§9).
- Tests: a few unit-test files in `packages/core/src` (counts of `it(`/`test(`: 2–6 per file).

**Limits.** Authors: not for data provenance (a derived dataset is either stored in the graph,
which bloats it, or referenced externally, which is brittle) (§8); URL size; no per-user
attribution, no synchronous collaboration (§9). What I see: no evidence that end users use
the history tree or annotations; the claimed purposes (reproducibility, collaboration) are
design goals, not results. The feature the paper puts first for sharing did not survive the
rewrite, which suggests a URL of the current state is what teams actually use, and the
full graph is mostly used for study logging.

**Takeaways for Everygraph.**
1. *State, not actions.* Trrack confirms Heer: if the viewer state is one small object
   (m5-06: position, zoom, selection, colour mode, time window), store states; diffs are a
   size optimization the viewer does not need (a map URL state is a few hundred bytes).
   Do not adopt the library: Everygraph's viewer is its own code, the state is tiny, and
   Trrack adds immer and fast-json-patch for features we do not ship in 0.1. Licence would
   allow it (BSD-3-Clause).
2. *URL state is the sharing primitive; history is local.* Encode only the current view in the
   URL (as Trrack v1 did); keep the back stack in the browser session. Unlike Trrack v1, use
   `pushState` for meaningful changes so browser Back works (see heer-2008-histories).
3. *Separate logging from undo* ("ephemeral" actions). Relevant to the m5-06 agent-driven
   usability sessions: record every action for the session log, but only meaningful changes in
   the user's history. Cost: a flag per action type.
4. *Data provenance vs interaction provenance.* Trrack has only the second; Everygraph `.eg`
   has only the first. A view link should carry a reference to the map (its identity) so the two
   meet, without copying `.eg` provenance into the URL.
- Cheapest falsifiable test: encode the worst-case m5-06 state (a long node id selected, colour
  by attribute, time window) and check the URL stays under 2,000 characters; open it in a fresh
  browser and compare a screenshot hash.

**Safe claims and do-not-claim.** Safe: "Trrack is an open-source (BSD-3) library that records a
branching state graph with diffs, annotations and bookmarks". Do not claim it was shown to help
analysts, or that it shares state by URL today (v2 does not).

**Citation leads.** Gratzl et al. 2016 CLUE (its precursor); Gadhave et al. 2021 "Predicting
intent behind selections in scatterplot visualizations" (uses Trrack); Nobre et al. 2019/2020
multivariate network study (mvnv-study, Trrack logs); Ha, Cutler, Lex et al. "reVISit" (study
platform built on Trrack, forward lead); Lyra and Data Illustrator (undo absence reduced exploration, per §1).

**Decision proposed.** reject (as a dependency); adopt the ideas: URL holds the current state,
browser history holds the back stack, a flag separates logged-only actions.
