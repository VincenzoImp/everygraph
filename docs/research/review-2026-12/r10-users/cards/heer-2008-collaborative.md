---
id: heer-2008-collaborative
title: "Design Considerations for Collaborative Visual Analytics"
authors: Jeffrey Heer, Maneesh Agrawala
year: 2008
venue: Information Visualization 7(1):49–62 (extended from VAST 2007)
doi: 10.1057/palgrave.ivs.9500167
record: crossref:10.1057/palgrave.ivs.9500167
fulltext: https://idl.cs.washington.edu/files/2008-DesignCollabVis-IVS.pdf (author group copy)
local: /home/tux/graphlab/papers/r10-users/2008-heer-collaborative.pdf sha256:0cfdcd76d7f47d177b4b70d9c3a37908c4ac1d0e2b7290d5a85cd3c44b5eb0f1
read: full
read_parts: [all sections (unnumbered), Table 1, Fig. 1–5 captions, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Design considerations for *asynchronous* collaboration around
visualizations, drawn from social psychology, CSCW and early web systems (sense.us, Many
Eyes, Swivel, Spotfire Posters, Wikimapia; Fig. 1). Seven areas: division of work; common
ground and awareness; reference and deixis; incentives; identity and reputation; group
dynamics; consensus. Summary in Table 1. A position paper: no new study.
(The VAST 2007 conference version is cited by shrinivasan-2008-aruvi; this is the journal version.)

**How it works.** Literature argument. The parts that bear on history, annotation and sharing:
- Common ground: collaborators must see the same view. "At minimum, the ability to easily
  pass around pointers (e.g., URLs) to specific views is indispensable", so a tool must
  "explicitly represent and export their internal state space".
- Discussion models: independent (text links to view), embedded (marker in view), and
  doubly linked (comments link to a state and appear when that state is visited). The
  benefit of doubly linked commentary is stated as a hypothesis, not tested.
- Graphical annotation: freeform marks persist over pan and zoom but "may become
  meaningless" after filtering or drill-down unless tied to data. Recommends data-aware
  annotation (selections as tuples or queries) that can be re-shown in other views (Fig. 5).
- Selections should be part of the shared state (Brushing and dynamic queries).
- Artifact histories and notifications for coordination (Awareness).
- Presentation: tools should let users build and *export* stories from saved views;
  sense.us and GeoTime Stories could not export them.

**Results, with their conditions.** No own data. Second-hand evidence it cites:
- Willett et al. (Scented Widgets): in a controlled experiment, comment and visitation
  cues increased revisits to others' states; visitation cues gave more unique discoveries
  on unfamiliar data, but rates equalized over later trials (Awareness section).
- Benbunan-Fich et al.: asynchronous groups produced broader discussions and more complete
  reports than face-to-face (Introduction).
- Observation of existing sites: the longest discussions happen around screenshots posted
  on external blogs (Group management).
- Content analysis of sense.us: comments were mainly observations, questions, hypotheses
  (Consensus).
No sample sizes are given for these in this paper.

**Limits.** Design guidance, not evidence; the key hypotheses (doubly linked comments,
data-aware annotations) are explicitly untested. Context is public web sites of 2007 and
intelligence analysis; Everygraph's sharing is mostly file and link based, often with one
author and passive readers.

**Takeaways for Everygraph.**
1. m5-06's URL state is the minimum this paper asks for. Make sure the selection is in the
   URL (it is, per m5-06) and that the URL is the thing every export carries.
2. If annotations come (after 0.1), anchor them to region ids and node ids, not to screen
   positions: zoom, colour-mode change and re-layout would break pixel anchors. Region ids
   must then be stable across rebuilds, or the note must say which map build it belongs to
   (graph digest + map parameters in `.egmap`, `docs/spec/egmap.md` § 2.2). Where: a
   decision row in `design/DECISIONS.md` before any annotation work. Cost: design only now.
3. Since discussion happens outside the tool (blogs, email), export with a link back beats
   in-tool comments. Everygraph has no server and lists no desktop app before m9-06
   (`docs/api-sketch.md` § 8); so no comment system, only good exports. Cost: small.
4. Cheapest falsifiable test for (2): rebuild a map with the same graph and parameters and
   check region ids are identical (determinism test); rebuild with a different seed or
   resolution and check the viewer flags notes or links made for the old build. Fails if
   a note silently points at a different region.

**Safe claims and do-not-claim.** Safe: "Heer and Agrawala (2008) argue that sharing
pointers (URLs) to specific views is the minimum support for collaboration, and that
annotations tied to data survive view changes better than freeform marks". Do not claim:
that these were shown to improve collaboration; any numbers.

**Citation leads.** Heer, Viégas, Wattenberg CHI 2007 (sense.us, usage observations);
Willett, Heer, Agrawala InfoVis 2007 (Scented Widgets, controlled study); Viégas et al.
Many Eyes 2007; Willett et al. CommentSpace CHI 2011; Wattenberg and Kriss 2006; Mahyar and
Tory 2014 (communication in collaborative sensemaking).

**Decision proposed.** adopt (1) and (3) as design principles; defer (2) to the annotation
work after 0.1 but record the anchoring rule now.
