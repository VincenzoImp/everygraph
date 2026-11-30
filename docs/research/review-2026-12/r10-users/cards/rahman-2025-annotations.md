---
id: rahman-2025-annotations
title: "A Survey on Annotations in Information Visualization: Empirical Studies, Applications and Challenges"
authors: Md Dilshadur Rahman, Bhavana Doppalapudi, Ghulam Jilani Quadri, Paul Rosen
year: 2025
venue: IEEE TVCG 31(12):10439–10456
doi: 10.1109/TVCG.2025.3600957
arxiv: 2410.05579 (v1, 8 October 2024; title "... Empirical Insights, Applications, and Challenges")
record: crossref:10.1109/tvcg.2025.3600957
fulltext: https://arxiv.org/abs/2410.05579v1
local: /home/tux/graphlab/papers/r10-users/2025-rahman-annotations.pdf sha256:5f88a9976555170cc05c1b351eb9c396bcac9352de533e8a6da9a64b82bee582
read: full
read_parts: [§I–VII of arXiv v1, Tables I–IV, Figs. 1–9, reference list checked for the cited empirical studies]
retrieved: 2026-11-30
area: r10-users
cites: [viegas-2007-manyeyes, heer-2008-histories, heer-2008-collaborative, shrinivasan-2008-aruvi, gratzl-2016-clue]
cited_by: []
---
**Version.** Only arXiv v1 exists (checked on the arXiv API, 2026-11-30). The TVCG version
has a different title ("Empirical Studies" for "Empirical Insights") and 18 journal pages
(Crossref). Whether its content matches v1 is unknown; every statement below is from v1.
The arXiv metadata DOI (10.1109/VIS60296.2025.00053) points to another paper (AnnoGram).

**Problem and contract.** A literature survey of annotations in information
visualization: definitions, design spaces, empirical findings, tools. Cartography (label
placement), SciVis, immersive analytics and non-visualization annotation are excluded
(§II). It is not a meta-analysis.

**How it works.** Keyword search (annotate, annotated charts, annotation, annotations in
visualizations) in ACM, IEEE, EG/CGF, Sage and vispubs.com by two co-authors; screening
by one co-author with PRISMA (Fig. 3). Fig. 3's counts are approximate ("~400" searched,
"~50" other, "~250" after duplicates, "~25" excluded at full text) and the text says
"approximately 450 unique papers"; these do not add up cleanly. Final corpus 191 (Table I:
TVCG/VIS 78, CHI 50, CGF/EuroVis 14, IVJ 9, Visual Informatics 8, others 32). No quality
appraisal of studies, no extraction of samples or effect sizes. The authors used ChatGPT
3.5 to edit the text (Acknowledgment).

**Results, with their conditions.**
- Definition used: supplementary text, shapes or colour changes added to draw attention
  to parts of the data; data marks, axes and legends excluded (§III-A).
- Targets (Table II, after Ren et al. ChartAccent): data item/set/series, coordinate space,
  chart elements, prior annotations. Hullman et al.'s anchors: single point, group or
  region, whole view (§III-B). "Data-aware" annotations attached to data, not to pixels,
  can be reused across views (Heer, §III-C).
- Text types: *additive* (outside context) vs *observational* (about the shown data).
- Empirical claims (§IV, Table III) are narrative with no numbers in the survey text.
  As the survey reports them: annotations improve comprehension, memorability and recall
  [38, 103, 104]; additive annotations improved comprehension, observational ones "may
  not" beyond unannotated charts [135, Chun 2020]; readers prefer heavily annotated
  charts [37 Stokes 2022, 105, 107]; in graph comics annotations "significantly improve
  comprehension of dynamic network changes" [81, Bach 2016]; annotations help
  asynchronous collaboration and common ground [16, 20, 7]; annotations can mislead [121–124].
  The figure "302 participants" for Stokes et al. appears only inside an embedded image
  of that paper's first page (Fig. 7), not in the survey's own text.
- Provenance (§V-E): annotations linked to history states (Groth and Streefkerk,
  InsideInsights, Heer's graphical histories); Fujiwara et al. [211] use user annotations
  as keyframes to summarize interactive *network* analysis provenance.
- Gaps (§VI-B): optimal placement and quantity unknown; how professionals annotate is
  under-studied; effects vary by literacy and task.

**Limits.** No effect sizes, no sample sizes, no risk-of-bias assessment; single screener;
approximate PRISMA counts; most cited evidence is about static, author-made charts for
readers (news, storytelling), not analysts annotating during exploration. Graph and map
cases are few, and cartographic labelling is excluded although Everygraph's viewer is a
map. Version uncertainty (above).

**Takeaways for Everygraph.**
1. *The evidence supports reader-facing text, not analyst note-taking.* The best-backed
   claim is that a chart with a clear title and well-placed text is understood and
   remembered better. Everygraph already has the reader-facing slots: the `.egmap`
   `description`, the caption strip, the region names. Fill them well before adding an
   annotation system.
2. *Minimal annotation form.* A list of `{region id, text}` pairs (at most a few, each one
   line), anchored to data (a region of the hierarchy), not to screen coordinates, so a
   note survives zoom and re-layout. This is an "observational or additive text note with
   a data-item/set target" in the survey's terms. Where: an issue after 0.1, beside
   m9-06's "project files remembering views and annotations"; storage as an optional
   `.egmap` metadata key. Cost: a metadata key, a pin and a card in the viewer, one field
   in the share dialog. Risk: free text is not covered by the summary map's k-threshold
   (`egmap.md` § 7); an author can name a person or a small group in a note. A summary
   export must show the notes to the author and warn, or drop them by default. Annotations
   can also mislead (§IV-E): show who wrote a note and that it is not computed.
3. *Additive over observational.* If only one kind is offered, the evidence as reported
   (Chun 2020, via the survey) favours notes that add context the map cannot show.
Cheapest falsifiable test: before building, read the two primary studies that carry the
claim (Stokes et al. 2022; Chun 2020) for samples and effects. Then a formative test with
5 people: a shared map with three region notes vs the same map with only its description;
ask "what is the main finding". If both versions give the same answer rate, notes wait.

**Safe claims and do-not-claim.** Safe: "A 2024–2025 survey of 191 visualization papers
groups annotation targets into data items, coordinate space, chart elements and prior
annotations (Table II)." Do not cite this survey for effect sizes, for "annotations
improve analysis", or for graph or map annotation: it reports no numbers and few such
cases. Cite primary studies instead.

**Citation leads.** Fujiwara, Crnovrsanin, Ma, "Concise provenance of interactive network
analysis" (Visual Informatics 2018) [211]; Calliope-Net (TVCG 2023) [154]; Bach et al.,
graph comics (CHI 2016) [81]; Stokes et al., "Striking a balance" (TVCG 2023) [37]; Chun
2020 [135]; Kauer et al., "Discursive patinas" (TVCG 2024) [141]; Mathisen et al.,
InsideInsights (CGF 2019) [176]; Rahman et al., taxonomy of annotations (TVCG 2024) [41].

**Decision proposed.** defer (region text notes, after 0.1, with the summary-map rule);
monitor the primary studies listed.
