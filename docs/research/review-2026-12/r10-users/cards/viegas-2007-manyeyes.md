---
id: viegas-2007-manyeyes
title: "Many Eyes: A Site for Visualization at Internet Scale"
authors: Fernanda B. Viégas, Martin Wattenberg, Frank van Ham, Jesse Kriss, Matt McKeon
year: 2007
venue: IEEE TVCG 13(6):1121–1128 (InfoVis 2007)
doi: 10.1109/TVCG.2007.70577
record: crossref:10.1109/tvcg.2007.70577
fulltext: https://research.tue.nl/p/file/document/3080757/Metis225961.pdf (TU/e repository, publisher's PDF)
local: /home/tux/graphlab/papers/r10-users/2007-viegas-manyeyes.pdf sha256:72652e1a4944c7933b032aa02b1e8a0c57a899db681e1f289a89efe352852c61
read: full
read_parts: [§1–7, Table 1, Table 2, Figs. 1–4]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [rahman-2025-annotations]
---
**Problem and contract.** A public web site where anyone uploads a table or text, makes an
interactive visualization, and discusses it. The aim is "scale the audience", not the
data. It is a design paper with a usage report of the first two months. There is no
controlled study.

**How it works.** Data model: one table of typed columns (text or numeric) or free text,
with user metadata (required title, source, description) (§3.1). Data sets are immutable:
an edit could invalidate visualizations and the comments on them (§3.3). Each data set,
visualization and comment has a fixed URL (§2). Sharing and pointing (§5.1.2):
- A new visualization's default view becomes a bookmark.
- When a user writes a comment, they can attach a "snapshot": a new unique URL that holds
  the state of the visualization (filtering, navigation, encoding parameters).
- A comment shows a thumbnail of its state; a click on it sets the live visualization to
  that state (Fig. 4).
- "Annotation" is a selection highlight (shift or control click) saved with the comment.
  In the network diagram a selected node also highlights its edges (§5.1.2).
- Off-site: every bookmark has its own URL; a "blog this" button gives HTML with a static
  image and a link back (§5.2). RSS feeds for new items and for comments on one item.
Graph component: force-directed layout in a zoomable view, "graphs up to a thousand
nodes in a couple of seconds"; input is an edge table `{From: T, To: T}` (§4.1.3,
Table 1).

**Results, with their conditions.** First two months after the 23 January 2007 launch
(§6). All counts are the authors' log figures; no method of counting is given.
- About 400,000 non-robot page views, 100,000 sessions, 1,463 registered users.
- About 2,100 data sets, 1,700 visualizations, about 450 comments. About 90% of comments
  are on visualizations, not data sets.
- 42% of registered users uploaded at least one data set; 29% made at least one
  visualization; 625 uploaded, 425 made a visualization, 113 left a comment. So about 8%
  of registered users commented, and there was about one comment per four
  visualizations (my arithmetic from §6).
- Of uploaders, 63% gave a source and 40% a source URL, with no requirement (§6).
- Table 2 (share of visualizations by type, lab members excluded): bubble chart 15%,
  network diagram 12%, tag cloud 11% (on the site one month), treemap 10%.
- Users "frequently" rearranged graph layouts by hand (§7); no number.
- Users asked to edit data; they uploaded many versions of one file to fix errors (§3.3).
What it does not report: how many comments carried a snapshot or a highlight, how often
snapshot URLs were opened, or any task success. So the paper shows the design exists and
was used a little; it does not show that state-in-comments helped.

**Limits.** Two months, a self-selected public audience, early publicity, counts rounded
("about"). No user study, no comparison. The authors call the annotation scheme
"extremely simple" (§7). The graph component is small (about 1,000 nodes) and the
content is not like Everygraph's large hierarchical maps. 2007 web (Java applets).

**Takeaways for Everygraph.**
1. *URL state is the floor, and a state needs a note.* Many Eyes joined the view state to
   a short text (snapshot plus comment). Everygraph's m5-06 already plans URL state
   (position, zoom, selection, colour mode). Minimal addition: an optional short text in
   the link or in the share dialog, shown in the caption strip when the link opens. Where:
   `plan/issues/m5-06-viewer-ux.md`. Cost: small (one URL field, one caption line).
   Risk: a long note in a URL; a note can name people. Alternative: no note; the sharer
   writes context in the chat message that carries the link (what most users do anyway).
2. *Immutability keeps pointers valid.* Many Eyes froze data sets so comments and
   bookmarks stay true. An Everygraph link with a region id is only valid for the same
   map. `docs/spec/egmap.md` § 2.2 holds no map or graph identity, so a viewer cannot
   tell a stale link from a good one. Minimal fix: a short content hash of the `.egmap`
   in the URL state; the viewer warns when it differs. Cost: one hash at export, one
   check at load. Privacy: a hash of the `.egmap` itself reveals nothing beyond the file;
   do not use the `.eg` graph identity for a summary map (it lets anyone with a candidate
   graph confirm the source, see soilandreyes-2022-rocrate).
3. *Static image plus link.* "Blog this" equals m5-06's PNG/SVG export with caption.
   Add the link (or the map name and date) to the caption, so the image points back.
4. *Selection highlight as annotation.* The cheapest "annotation" is a saved selection.
   For Everygraph that is selection in the URL state; it needs nothing more for 0.1.
Cheapest falsifiable test: in the m5-06 five-person session, one person must point a
colleague to one region and one link. Compare link only vs link with a one-line note.
Measure whether the receiver finds the right region and states the point within one
minute. If link only succeeds for 5 of 5, the note is not needed for 0.1.

**Safe claims and do-not-claim.** Safe: "Many Eyes shared view state through unique URLs
attached to comments and froze data sets so comments stay valid (§3.3, §5.1.2)." Safe:
"In two months about 450 comments were posted on about 1,700 visualizations (§6)." Do not
claim that bookmarks or annotations improved collaboration or understanding: no such
measure exists in the paper. Do not claim graph users needed these features.

**Citation leads.** Heer, Viégas, Wattenberg, "Voyagers and Voyeurs" (CHI 2007, sense.us;
view sharing, threaded comments, with usage data). Wattenberg and Kriss 2006 (social
data analysis). Later Many Eyes usage studies (Danis et al.) are worth a search.

**Decision proposed.** adopt (URL state with an optional note and a map hash, inside
m5-06); reject comment threads for 0.1 (they need a server; § 8 non-goals).
