---
id: gratzl-2016-clue
title: "From Visual Exploration to Storytelling and Back Again"
authors: Samuel Gratzl, Alexander Lex, Nils Gehlenborg, Nicola Cosgrove, Marc Streit
year: 2016
venue: EuroVis 2016 (Computer Graphics Forum 35(3):491–500)
doi: 10.1111/cgf.12925
record: crossref:10.1111/cgf.12925
fulltext: https://www.biorxiv.org/content/biorxiv/early/2016/04/20/049585.full.pdf (bioRxiv preprint 049585, version of 2016-04-20, CC-BY-NC-ND)
local: /home/tux/graphlab/papers/r10-users/2016-gratzl-storytelling.pdf sha256:a4ac7c6252f7e6265f2d7accb8ca2071a41f92550c882428e60b3cb507d2159d
read: full
read_parts: [preprint §1–9, Fig. 1–7 captions, references]
retrieved: 2026-11-30
area: r10-users
cites: [ragan-2016-provenance, shrinivasan-2008-aruvi]
cited_by: [xu-2020-provenancesurvey]
---
**Problem and contract.** Analysts explore in one tool, then make screenshots or videos
in another to present. The presentation has no back-link to the exploration, so a reader
cannot verify or extend the finding (§1, Fig. 2). CLUE (Capture, Label, Understand,
Explain) keeps one provenance graph and lets the user move freely between exploration,
authoring and presentation modes (§3, Fig. 3). A "Vistory" is a story built from states of
that graph. Note: the copy read is the bioRxiv preprint, not the published CGF version.
The preprint's abstract describes motif-based aggregation of data-provenance graphs, which
the body does not contain; the abstract seems to belong to another work. I relied on the body.

**How it works.**
- Data model (§4.1, Fig. 5): four node types: *state*, *action*, *object*, *slide*. An
  action creates, updates or removes objects and moves one state to another. Objects are
  typed data, visual, layout, logic or selection.
- **State serialization** (§4.1): a state is *the sequence of actions that leads to it*,
  not a snapshot. Restoring a state replays its actions. Jumping between states reverts to
  the common ancestor and replays forward. Before replay the sequence is compressed (five
  selections become the last one; create+remove of one object cancel).
- The app must implement every recordable action with the command pattern (§5). The graph
  is stored server-side in MongoDB; PhantomJS replays actions to make thumbnails (§5).
- **URL** (§4): "the current exploration state along with the mode used are encoded in
  the URL", so states and Vistories are shared as links. The preprint does not say whether
  the URL holds the state itself or an id into the server store; the dependence on MongoDB
  suggests an id.
- Provenance view (§4.2, Fig. 6): vertical node-link tree; the path from root to the
  selected state is aligned on one side; a degree-of-interest function picks one of four
  node detail levels (bullet, action icon, label, thumbnail).
- The graph is append-only "to ensure reproducibility": editing an old state creates a
  branch; a sub-branch can be dragged onto another state to replay it, when possible (§4.2).
- Bookmarks, tags and notes on states; they filter states when authoring (§4.2).
- Story editor (§4.3): text slides and state slides; slide height = playback duration;
  annotations (text, arrow, box) are anchored to app-defined anchor points (data marks),
  not to pixels, so they survive resolution changes.
- Code: github.com/Caleydo/caleydo_clue (not read).

**Results, with their conditions.** No user study of any kind. Two usage scenarios written
by the authors (§6): a Gapminder-style scatterplot, and StratomeX, where the authors
"successfully reproduced Supplementary Figures 6(a) and 6(b)" of their own Nature Methods
paper (§6.2) and judge the Vistory "much easier and faster to produce" than the original
video (§6.2; no time measured). DoI view judged "useful for managing medium-sized
provenance graphs" (§7), size not stated.

**Limits.** Authors' own (§7): the graph grows quickly and a scalable view is open; dataset
versions, external tools and the application version are *not tracked*, so states are not
truly reproducible; authoring/presentation actions are not tracked; picking key states
for a story is unsolved; only sequential (one-at-a-time) collaboration. Mine: no users, no
measures, authors reproducing their own work; action replay ties the provenance to the
exact application code (an action log from version N may not replay in version N+1); the
command-pattern requirement touches every interaction.

**Takeaways for Everygraph.**
1. CLUE is the closest design to m5-06's URL state, and its key gap is the one Everygraph
   already solves on the data side: CLUE does not record data and app versions (§7);
   Everygraph's `.eg` records inputs, digests, algorithm version and parameters
   (`docs/spec/eg-container.md` § 6). The missing link is in the other direction: the URL
   and the `.egmap` metadata (`docs/spec/egmap.md` § 2.2) do not name the graph identity or
   engine version. Minimal fix: add graph digest, engine version, map-build parameters to
   the `.egmap` metadata and a short map id to the URL, so a stale link can be detected and
   reported ("this link was made for another build"). Not for `reveal="summary"` (digest is
   a fingerprint). Where: an issue under `plan/issues/` (egmap spec change). Cost: small.
2. Use **snapshot state, not action replay**. Everygraph's view state is a handful of
   fields; a snapshot in the URL is self-contained, needs no server and survives code
   changes better than replaying actions. CLUE needs replay because its states are large
   (§4.1). Where: `design/DECISIONS.md` row. Alternative: CLUE's action graph (reject for 0.1).
3. Minimal history: Back/Forward over URL snapshots (linear, browser history). CLUE's
   branching tree is the heavy version; neither CLUE nor the papers it cites show users
   need branches in a navigation-only viewer. Defer branching.
4. Named bookmarks = a list of (title, URL snapshot), exportable as a small JSON session
   file; a "story" is then just that ordered list played as steps. This gives most of a
   Vistory at a fraction of the cost. Defer to after 0.1 (m9-06 project files); keep the
   URL format stable so such a file can be built later. Annotations, if any, anchor to region
   ids, as CLUE anchors to data marks (§4.3).
5. Cheapest falsifiable test for (1): build two maps from one graph with different
   parameters; open a URL of map A on map B; the viewer must warn. Fails if it silently
   shows a different region under the same id.

**Safe claims and do-not-claim.** Safe: "CLUE links stories to the exploration states that
produced them and shares them as URLs"; "CLUE does not track data or application versions
(§7)". Do not claim: that Vistories improve reproducibility or communication for users
(never tested); that the design scales (open by the authors' account); details of the
published version beyond the preprint.

**Citation leads.** Stitz et al. KnowledgePearls TVCG 2019 (query over CLUE-style
provenance graphs); Lee et al. CG&A 2015 (storytelling process); Heer et al. graphical
histories 2008; Kreuseler et al. InfoVis 2004 (history mechanism); Wohlfart and Hauser
EuroVis 2007 (story from recorded volume interaction); Dunne et al. GraphTrail CHI 2012
(history for network exploration); Satyanarayan and Heer Ellipsis 2014; Caleydo trrack /
provenance libraries (later JKU work; search "trrack provenance library").

**Decision proposed.** experiment: adopt (1) and (2) now as cheap design decisions; defer
bookmarks/stories (4) to after 0.1; reject the action-replay provenance graph.
