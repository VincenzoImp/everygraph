---
id: heer-2008-histories
title: "Graphical Histories for Visualization: Supporting Analysis, Communication, and Evaluation"
authors: Jeffrey Heer, Jock D. Mackinlay, Chris Stolte, Maneesh Agrawala
year: 2008
venue: IEEE InfoVis 2008 (IEEE TVCG 14(6))
doi: 10.1109/TVCG.2008.137
record: crossref:10.1109/tvcg.2008.137
fulltext: https://idl.cs.washington.edu/files/2008-GraphicalHistories-InfoVis.pdf
local: /home/tux/graphlab/papers/r10-users/2008-heer-histories.pdf sha256:7583db13375e77246e8ca4384b1a721644c00b0fa2964f95f33881b34ebe4fc7
read: full
read_parts: [§1–5, Table 1, Figs. 1–10]
retrieved: 2026-11-30
area: r10-users
cites: []   # cites a VisTrails workshop paper (Callahan et al., "Managing the evolution of dataflows"), not the SIGMOD demo
cited_by: [cutler-2020-trrack]
---
**Problem and contract.** What history mechanism should a visualization tool have, and how
should it look? The paper gives a design space (§2), a design study in Tableau (§3), and an
analysis of usage logs (§4). It assumes a tool whose whole view is a declarative state (a
VizQL statement), which makes state-based history cheap.

**How it works.**
- Design space (§2): history of *states*, *actions*, or both; organization as stack, timeline
  or branching tree; grouping (hierarchical command objects); local vs global history;
  presentation as text, thumbnails (about 120 px, after a web-browsing study cited as [15]),
  comic strip or tree; operations: navigation, editing, metadata and annotation, search and
  filter, export. §2.1.1 notes that identical views can come from different parameters, and
  that a data-driven state depends on the data, so a history must either update with the data
  or keep an extract.
- Tableau design (§3): hybrid model, each item stores the full VizQL state plus an action
  label from a five-category taxonomy (shelf, data, analysis, worksheet, formatting). Branching
  per worksheet; a comic strip with branches inline, at the bottom, hideable. Four modes:
  worksheets, worksheet history, all histories, bookmarks. Right-click bookmark or text note.
  Filter history by data field and chart type (indexing VizQL). Export selected states as a
  Tableau file, images, or PowerPoint slides.
- Scaling (§3.4): **undo-as-delete** (an undone state leaves the display unless redone;
  bookmarking or annotating protects it) and **chunking** rules (formatting runs; sort/filter
  within 30 s; shelf actions within 5 s; long pauses or a bookmark break a chunk).

**Results, with their conditions.**
- Logs from a Tableau build with the history *model* but **without the graphical history
  interface**: 36 users (9 Tableau employees, 27 customers), 20,192 actions, median 350 per
  user; 17,401 visual history items (§4.3).
- Undo 1,023 vs redo 82: undo about 12.5 times more common than redo (§4.3.1).
- Formatting is 23.8% of actions, and 73.6% of formatting actions are followed by another (§4.3.2).
- Table 1: the culling rules would remove or merge 10,740 of 17,401 items (61.7%):
  undo-as-delete 941 (5.4%), formatting chunks 4,139 (23.8%), filter/sort chunks 1,432 (8.2%),
  shelf chunks 4,228 (24.3%). The authors say this is an estimate from logs, without manual
  deletion, bookmarks or notes.
- ShowMe: 560 mark-type changes among 8,248 shelf changes (6.8%) (§4.3.3).

**Limits.** The graphical history interface itself was **never evaluated with users**: no
study of whether people use it, find past states faster, or communicate better. All numbers
come from logs of a build without that interface. 36 self-selected users, no task control.
The undo/redo ratio supports "undone states are rarely revisited" only for Tableau's undo; it
does not show how often analysts would revisit a *branch*. Chunking rules are hand-made for
Tableau (the authors say so, §5).

**Takeaways for Everygraph.**
1. *The viewer's state is small and declarative*, like VizQL: position, zoom, selection, colour
   mode, time window (m5-06 URL state). A state-based history is then nearly free: a list of
   URL states. **Minimal design:** make each *meaningful* view change (select, fly-to, colour
   mode, time window, level change; not every pan/zoom frame) push a browser history entry, so
   the browser's Back and Forward are undo and redo, and a link is a bookmark. Chunk pan/zoom
   (replace, not push) as Heer chunks formatting. Cost: small in m5-06; risk: a noisy Back
   button if chunking is wrong. Where: m5-06 scope line "URL state" (add "Back returns to the
   previous selection or view; pan and zoom within a view do not add entries").
2. *Undo-as-delete argues against a branching history tree in 0.1.* Redo is rare (82 of 1,105).
   A linear back stack covers the common case; a tree view is not justified by this evidence.
3. *Bookmarks and notes are the cheap metadata.* A named bookmark is a URL state with a label.
   That is enough for "project files remembering views and annotations" (m9-06): a JSON list
   of `{label, note, url_state}` beside the `.egmap`. Defer to m9-06; do not build in 0.1.
4. *Export of selected states to images* is what Tableau shipped for communication. m5-06
   already has PNG/SVG export with caption and scale; adding the URL (or a short state text)
   to the caption makes an exported figure traceable to its view. Cost: one line of text.
5. *History depends on the data* (§2.1.1). A URL state for a map is valid only for that map
   file. Put a short map identifier (e.g. the first hex digits of a hash of the map file's
   arrays) in the URL state so a link opened against another map says so instead of showing
   a wrong selection. Test: open a link made on map A against map B; the viewer must warn.
- Cheapest falsifiable test for 1: in the agent-driven m5-06 sessions, add a task "go back to
  the region you inspected two steps ago"; success rate with and without pushed history entries.

**Safe claims and do-not-claim.** Safe: "In Tableau logs of 36 users, undo was 12.5 times more
frequent than redo (Heer et al. 2008, §4.3.1)"; "a design space for history tools". Do not
claim that graphical histories were shown to help analysts: the paper has no user evaluation
of the interface.

**Citation leads.** Kurlander and Feiner 1988 (editable graphical histories, chunking);
Jankun-Kelly, Ma, Gertz 2007 (parameter-state model of visualization exploration); Kaasten,
Greenberg, Edwards 2002 (thumbnail size for revisitation, the 120 px source); Shipman and
Hsieh 2000 (quick undo is a delete); Card et al. 2001 (web behavior graphs).

**Decision proposed.** adopt — a linear, URL-backed back/forward history with chunked
pan/zoom in m5-06; defer bookmarks with notes to m9-06; reject a branching history view for 0.1.
