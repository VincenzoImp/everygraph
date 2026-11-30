---
id: xu-2020-provenancesurvey
title: "Survey on the Analysis of User Interactions and Visualization Provenance"
authors: Kai Xu, Alvitta Ottley, Conny Walchshofer, Marc Streit, Remco Chang, John Wenskovitch
year: 2020
venue: EuroVis 2020 STAR (Computer Graphics Forum 39(3):757–783)
doi: 10.1111/cgf.14035
record: crossref:10.1111/cgf.14035
fulltext: https://osf.io/jux76/download (OSF author copy)
local: /home/tux/graphlab/papers/r10-users/2020-xu-provenancesurvey.pdf sha256:3749e848d96104b6bc23c72835aaa98f7495680dd047a74aad021b3a1d563a98
read: full
read_parts: [§1–11, Fig. 1–2, Table 1 (paper list; tag cells not recoverable from text), references skimmed for leads; Fig. 3–4 per-category counts garbled in the text extraction]
retrieved: 2026-11-30
area: r10-users
cites: [ragan-2016-provenance, gratzl-2016-clue, shrinivasan-2008-aruvi, callahan-2006-vistrails]
cited_by: []
---
**Problem and contract.** A state-of-the-art report on *analysis* of interaction and
provenance data in visualization, organised as WHY (goals), WHAT (encodings), HOW
(analysis methods). Scope is narrow by design: only work that does "meta-analysis" (Ragan's
sixth purpose) on logs from many users or long series from one user (§3). Plain recording
and sharing, collaborative sensemaking without log analysis, and undo/redo ("the most
simplistic cases", §8) are out of scope. So the survey says little about recall, action
recovery or presentation, which are Everygraph's real questions.

**How it works.** Systematic screening of 4 journals and 5 venues, 2009–2019 (§4.1), plus
known work and the Dagstuhl 18462 report. Three tagging rounds after Beck et al. (§4.2):
266 candidate papers, 105 kept (§4.2, Table 1). Two authors coded each venue they were not
first assigned to; disagreements were discussed; no agreement statistic is given.
- WHY (§6): understanding the user; evaluation of systems and algorithms; adaptive
  systems; model steering; replication, verification and re-application; report
  generation and storytelling.
- WHAT (§7): sequence (interaction type, application state, user state, taxonomy-based,
  image space, temporal signal), grammar (logic rules, scripts, specifications), model,
  graph (entity/concept graphs, history graphs).
- HOW (§8): classification, pattern analysis, probabilistic models, program synthesis,
  interactive visual analysis.

**Results, with their conditions.** What is shown to work, as reported (all second-hand;
the survey runs no study and does not grade evidence):
- Recall: Ragan, Goodall, Tung 2015 found a visual history aid gave "a substantial
  benefit" to memory of the process (§8.4); Chen et al. 2014 reported better recall of the
  chronological states with their parametric model (§8.4). No effect sizes are given.
- Understanding the user: Dou et al. 2009 recovered parts of analysts' findings and
  strategies from logs (§6.1); classification of users from low-level mouse data (§7.1.1).
- Adaptive systems: Battle et al. ForeCache, provenance-aware prefetching "improved system
  latency by 430%" (§6.3). Only system-side numbers appear in the survey.
- Replication / re-application: described by systems (VisTrails, Wrangler, KnowledgePearls,
  §6.5), not by evaluations.
- Interview evidence: Madanagopal, Ragan, Benjamin 2019 found provenance needs change during
  the analysis and with the analyst's role (§8.4).
- Open problems the authors state:
  - Inferring high-level provenance (tasks, insight) from low-level logs and asking users
    to externalize through notes "Neither approach has been very successful": poor
    inference ("even human experts can only achieve about 2/3 accuracy", no citation
    attached) and "the distraction and cognitive load introduced by the externalization"
    (§10.2).
  - Chunking a session into analysis steps is unsolved (§10.3).
  - No cross-tool provenance format exists; trade-off between screenshot (compatible, poor
    semantics) and rich state (§10.4).
  - Provenance analysis can infer personal traits; privacy risk is under-studied (§9).
  - Few surveyed papers release code or data, so the field itself is hard to reproduce (§9).

**Limits.** Scope excludes the purposes Everygraph most needs (§3). Per-category counts
(Fig. 3–4) could not be read from the text extraction, so I report none. No quality
grading of the 105 papers; "shown to work" claims are the cited authors' claims. The venue
list (§4.1) omits CSCW and database venues, where much reproducibility work sits. The 2/3 accuracy figure has no visible source.

**Takeaways for Everygraph.**
1. Do not build automatic insight capture or "smart" history (chunking, intent inference,
   recommendations). The survey's own verdict is that it does not work reliably (§10.2,
   §10.3). Where: non-goal line in `docs/api-sketch.md` § 8. Cost: none.
2. Annotation has a real cost: externalization distracts (§10.2). So if notes come, make
   them optional and short: a text note on a region id, never a prompt. Defer to after 0.1
   (`plan/issues/m9-06-desktop-app.md` already plans annotations).
3. Store *application state*, not interaction events (§7.1.2): Everygraph's viewer state
   is small (position, zoom, selection, colour mode; `plan/issues/m5-06-viewer-ux.md`), so a
   snapshot per step is cheap and readable. Logging clicks would serve meta-analysis,
   which Everygraph does not need, and adds a privacy surface (§9).
4. The format trade-off (§10.4) argues for both: m5-06's PNG/SVG export (compatible) should
   carry the view URL and the graph identity in its caption or metadata (semantic link).
   Cost: small. Risk: the graph digest is a fingerprint; for `reveal="summary"` do not
   embed it (see the earlier warning in `docs/research/sota-human-factors.md`).
5. Cheapest falsifiable test for (3): a round-trip property test: for random view states,
   encode to URL, decode, re-render; region ids and selection must be equal. It fails if
   any state field is lost. No users needed.

**Safe claims and do-not-claim.** Safe: "a 2020 survey of 105 papers found that inferring
analysts' high-level reasoning from logs, or asking them to annotate, has not been very
successful (Xu et al. 2020, §10.2)"; "no common provenance format exists across tools".
Do not claim: that the survey shows history features improve analysis (it scopes them out);
any per-category paper count; the 430 % figure as a user benefit (it is latency).

**Citation leads.** Ragan, Goodall, Tung CHI 2015; Madanagopal, Ragan, Benjamin CG&A 2019
(provenance in practice); Stitz et al. KnowledgePearls TVCG 2019; Mathisen et al.
InsideInsights 2019; Fekete et al. Dagstuhl 18462 report 2019; Heer et al. graphical
histories TVCG 2008; Battle et al. ForeCache 2016; Gotz and Zhou 2009 (action taxonomy).

**Decision proposed.** adopt as a negative constraint (no automatic insight capture, no
interaction logging in 0.1); monitor for later work on chunking and standards.
