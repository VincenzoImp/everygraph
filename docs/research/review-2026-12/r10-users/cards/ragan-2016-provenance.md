---
id: ragan-2016-provenance
title: "Characterizing Provenance in Visualization and Data Analysis: An Organizational Framework of Provenance Types and Purposes"
authors: Eric D. Ragan, Alex Endert, Jibonananda Sanyal, Jian Chen
year: 2016
venue: IEEE TVCG 22(1):31–40 (VAST 2015)
doi: 10.1109/TVCG.2015.2467551
record: crossref:10.1109/tvcg.2015.2467551
fulltext: https://www.osti.gov/servlets/purl/1286885 (OSTI copy of the accepted manuscript)
local: /home/tux/graphlab/papers/r10-users/2016-ragan-provenance.pdf sha256:ff1cf64926a8b61d9a76e2081bb187a6a6256786b1458d262a49fb0fdd95faad
read: full
read_parts: [§1–6, references; Tables 1–2 are images and their cells are not in the text extraction]
retrieved: 2026-11-30
area: r10-users
cites: [callahan-2006-vistrails, shrinivasan-2008-aruvi]
cited_by: [xu-2020-provenancesurvey, gratzl-2016-clue]
---
**Problem and contract.** The word "provenance" means different things in different
visualization communities (workflow history, data lineage, view history, interaction logs,
insight). The paper gives a shared vocabulary: five *types* of provenance information and
six *purposes* for using it. It is a conceptual framework, not a system and not a user study.

**How it works.** Literature coding (§3). A first set of 25 papers was coded (selective
coding: terms, focus, purposes, domain), a preliminary category set was built, 25 more
papers were added, and axial coding was run over the 50, with category revisions after
each pass. A wider informal review was used for scope; "records of the process were not
recorded" (§3). No inter-rater agreement is reported.
- Types (§4.1): data (incl. workflow and execution environment), visualization (view
  states), interaction (actions, incl. undo/redo/bookmarks as "command history"),
  insight (findings), rationale (reasons). Data, visualization and interaction can be
  logged automatically; insight and rationale need user input or inference (§5.1).
- Purposes (§4.2): recall, replication, action recovery, collaborative communication,
  presentation, meta-analysis. Recall is "the most generic" and part of the others.
- Table 2 maps a sample of papers to types and purposes. Its shading was "subjectively
  derived from our notes" (§5.2).

**Results, with their conditions.** Evidence of value, per purpose, as the paper reports it.
The paper itself proves nothing; it points to studies (I did not read them; second-hand):
- Recall: Ragan, Goodall, Tung CHI 2015 [77] (level of detail of visual history vs
  process memory) and Lipford et al. VAST 2010 [58] (WireVis, recall of insights,
  interactions, rationale) (§5.3). These are the only purpose with more than one study named.
- Action recovery: Groth and Streefkerk 2006 [39] compared recovery techniques in a
  spatial inspection task (§5.3). Undo is also backed by general usability
  principle (Nielsen [68], §4.2.3), not by a provenance study.
- Collaborative communication: Sarvghad and Tory 2015 [83] compared tools to understand
  other analysts' histories (§5.3).
- Replication: argued (§4.2.2), no evaluation named.
- Presentation and meta-analysis: "few projects" focus on them (§5.2); Isenberg et al.
  found 2.9 % of evaluation papers in the VDAR category and none that assessed
  communication through visualization (§5.3).
- Interaction logs carry some reasoning: Dou et al. [26] recovered parts of an analyst's
  reasoning from logs; Fink et al. [33] found "save" and "save as" marked milestones for
  cyber-security analysts (§2.4). Glass Box [20]: capture of all low-level events worked,
  but analysis of the logs "remained an open challenge" (§2.4).
- The authors' own verdict: "a limited amount of work providing thorough and convincing
  evaluations of provenance tools" (§5.2).

**Limits.** Framework from 50 papers coded by the authors; no reliability measure; the
informal part is not documented (§3). Categories overlap by the authors' admission (§4.1,
§6). Table 2 is subjective and samples a subset. Evidence counts are not given per
purpose, so "strong support for recall, replication, action recovery" (§5.2) means many
*systems*, not many *evaluations*. Ten years old (2015 corpus). The anecdote that
annotations matter most for "unexpected occurrences" (§4.1.5) is the authors' experience,
not data.

**Takeaways for Everygraph.**
1. Name the purposes in the design. Everygraph's "reproduce" and "share" map to
   replication and collaborative communication/presentation; m5-06 URL state covers only
   the *visualization* type for *recall/communication*. Action recovery (back/undo) is not
   covered, and it is the cheapest purpose to serve. Where: a row in `design/DECISIONS.md`
   ("History and provenance in the viewer") that lists, per purpose, what 0.1 does and
   does not do. Cost: one page. Risk: none.
2. Minimal design (the framework supports layering, not a provenance graph): (a) push each
   committed navigation step (zoom into region, select, change colour mode; not every pan
   frame) to the browser history so Back/Forward walk the URL states of m5-06; (b) the
   `.eg` provenance record (`docs/spec/eg-container.md` § 6) already serves the *data* type
   for replication; (c) leave insight/rationale (notes) out of 0.1. Cost of (a): small,
   inside m5-06. Alternatives: an in-app undo stack (duplicates browser history); a CLUE-style
   provenance graph (see gratzl-2016-clue; much larger).
3. The framework says to state what is recorded, what can be inferred and what is not
   captured (§5.1). Apply to `docs/api-sketch.md` § 2.8: say plainly that view and BFS
   results and derived tables are not kept, and that a URL does not carry the graph identity.
4. Cheapest falsifiable test for (2a): 5–6 people, one drill-down task ("find region X,
   compare with its sibling, come back"), viewer with and without Back wired to view states;
   count disorientation events ("where was I") and time to return. Hypothesis fails if
   no difference is seen in the counts. Can run inside m5-06's usability check.

**Safe claims and do-not-claim.** Safe: "provenance in visualization serves at least six
distinct purposes (Ragan et al. 2016)"; "the authors found few thorough evaluations of
provenance tools". Do not claim: that this paper shows provenance features help users; that
replication or presentation support is empirically validated; any numbers from Table 2
(image only, subjective).

**Citation leads.** Ragan, Goodall, Tung CHI 2015 (recall vs level of detail); Lipford
et al. VAST 2010 (recall of reasoning); Sarvghad and Tory GI 2015 (history for
collaboration); Groth and Streefkerk TVCG 2006 (action recovery); Heer et al. TVCG 2008
graphical histories (log analysis of real Tableau use); Dou et al. CG&A 2009; Ragan and
Goodall BELIV 2014 (evaluation method for provenance recall/communication).

**Decision proposed.** adopt (as vocabulary for the DECISIONS row and for scoping), because
it is cheap and makes the gaps in "reproduce/share" explicit. It is not evidence for any feature.
