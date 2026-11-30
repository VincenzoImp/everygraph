# r10-users: synthesis

Area: human factors of graph analysis and exploration. Review of 2026-12, pass 1 and part
of pass 2, 2026-11-30. This file is the area's answer; every claim points to a card under
`cards/`, and each card says how much of the source was read. It is not a decision
document (PROTOCOL.md, "Rules").

## 1. What was read

| Cluster | Question | Cards | Read in full | Partial | Abstract, secondary or inaccessible |
|---|---|---|---|---|---|
| tasks | what analysts do with graphs; task taxonomies | 14 | 10 | 2 | 2 |
| tools | evaluated exploration tools; workflow steps | 14 | 13 | 1 | 0 |
| misreading | what people infer from node-link, region and map displays; trust | 19 | 18 | 1 | 0 |
| nonvisual | non-visual access to charts, networks and maps | 13 | 12 | 0 | 1 |
| a11y | accessibility audits; low vision, colour vision, cognition, CLI | 14 | 9 | 2 | 3 |
| provenance | history, annotation, sharing, notebook reproducibility | 17 | 16 | 1 | 0 |
| privacy | what a shared map reveals | 19 | 6 | 12 | 1 |
| llmgraphs | graphs for LLM agents; tool use; prompt injection; MCP | 20 | 10 | 10 | 0 |
| evalmethods | evaluation with people; statistics; heuristics; KLM | 16 | 11 | 1 | 4 |
| agentusers | LLM agents as test users and evaluators | 16 | 6 | 10 | 0 |
| other | latency, progress, error messages, gap sources | 4 | 2 | 0 | 2 |
| **total** | | **166** | **113** | **40** | **13** |

Late papers f (2026-11-30, branch `research/late-papers-f`): AlKadi et al. 2022 and
Chundury et al. 2022 were read in full, and the 1-page Abowd abstract. AlKadi moves W4 up
(evidence from an observation study) and supports m5-12 as it is; Chundury adds N8.
Late papers (2026-11-30, branch `research/late-papers-b`): purchase-1997-aesthetic and
blythe-1996-layout were read in full from the owner's downloads; both confirm existing rows
of § 3 and change no takeaway. The CMV survey (Roberts 2007) was read in full under
r4-maps, which owns coordinated views.

The exact list is `queue.md` (accepted rows) and `references.bib`. Counts are taken from the cards' `read:` field. "Partial" means the main text was read and
some sections or appendices were not; each card names them.

**What could not be done.** The OpenAlex citation-graph pass (`citegraph/seeds.txt`, 28
seeds, two hops) did not complete: the keyless OpenAlex budget shared by every area ran out
on 2026-11-30. Pass 2 used Semantic Scholar (one hop both ways from six central works), the
Crossref and arXiv APIs and, logged as a fallback, web search. The coordinator will run the
OpenAlex pass when a key is in place (`search-log.md`). The sources that stayed closed are
in `missing.md`; the most important are Card–Moran–Newell 1980 (KLM operator table) and Fabrikant–Montello 2008
(instructions and distance reading).

## 2. The answer in short

1. **Workflow.** Everygraph covers import, analyze, query, map and share with care. Four
   steps that analysts do have no surface: *annotate* (notes and flags on a node or region),
   *compare* (two partitions, two windows, two graphs; #64 is not exposed in 0.1),
   *reshape* the network before analysis (projection, node–edge conversion), and *resume a
   viewer session* (history beyond URL state). Only annotate and a small form of session
   (back stack, copy as code) have evidence strong enough to act on before 0.1 (§ 3).
2. **The map invites three misreadings that the design can reduce:** reused region colours
   read as "related" (fabrikant-2006-regions), distance between bubbles read as similarity
   when the layout does not support it (montello-2003-firstlaw), and crisp outlines read as
   strong structure when the partition is weak (soni-2018-perception,
   venturini-2021-networks). The approved V2 reason against Cells ("a shared border looks
   like related") is not supported by the one test found (§ 4).
3. **Non-visual access.** The m5-16 design (a navigable tree over the capped hierarchy) is
   design guidance from small qualitative studies, not a tested effect; the plan's "211% /
   61%" figure is misquoted; several cheap additions are well supported (§ 5).
4. **Accessibility checks.** axe-core finds issues for 16 of 50 WCAG 2.1 AA criteria and
   none on m5-11's own list; two of m5-11's items are not WCAG AA; magnification users are
   not covered (§ 6).
5. **Agent-driven sessions** find a different, smaller subset of problems than people,
   miss most interaction and discovery problems, inflate success and are rated as more
   human than they are. The owner's decision to use them as formative checks stands; their
   wording, protocol and gates need tightening (§ 7).
6. **Shared maps.** `reveal="summary"` is a generalized graph in Hay et al.'s sense; that
   bounds what can be claimed for one file. Differencing across two exports, naming of
   regions by linking, degenerate blocks and the graph identity hash are open (§ 8).
7. **LLM agents (m9-02, after 0.1).** Exact tools beat graph-as-text; "labels marked
   untrusted" is not a defence; result shapes and error text matter as much as the tools
   (§ 8).

## 3. Workflow completeness

Rows are the steps of QUESTIONS.md ("import, inspect, analyze, query, map, compare, share
and reproduce") plus the steps the task literature adds. "Surface" is what Everygraph's
approved design offers (`docs/api-sketch.md`, `design/preview/`, the plan).

| Step | What analysts do (evidence) | Everygraph's surface | Verdict |
|---|---|---|---|
| Wrangle and import | Build a network from tables, promote attributes to nodes, project bipartite data, merge duplicates (bigelow-2019-origraph, no user study; kandel-2012-enterprise: data quality and wrangling dominate; li-2023-kgpractice: data quality the top challenge, 15 of 19) | edges from columns, `duplicates=`, `self_loops=`, ingest checks | **Partial.** No projection or node–edge conversion; no story starts from two tables. After 0.1. |
| Inspect and profile | Distributions, ranges, outliers before analysis (kandel-2012-enterprise "profile"; amar-2005-lowlevel via lee-2006-graphtasks); initial exploration done as tables, in the analyst's own environment (batch-2018-visgap: none of 8 analysts used interactive visualization first) | `everygraph info`, `degrees()` table; statistics left to the table library | **Level for Python, gap in the viewer** (no distribution of a measure per region). |
| Statistics beside the picture | Move back and forth between a ranked measure or a threshold and the picture (perer-2008-statistics, 4 long-term case studies; bonsignore-2009-nodexl § V-A: the two-way link drew the most praise) | colour by measure, exact counts in the panel | **Gap:** no ranked list linked both ways to the map. |
| Analyze | Centrality, paths, components, communities, subgraph matching (sahu-2019-ubiquity Table 10) | Methods on the graph; CLI | **Level** for the five most-run computations; subgraph matching is a deliberate non-goal. |
| Query and search | Lookup, locate, browse, explore (brehmer-2013-typology) | search with fly-to, `neighbors`, `khop`, filters | **Level.** |
| Explore bottom-up | Start from a known node, grow by relevance, group by exemplars (chau-2011-apolo, n = 6 + 6; vanham-2009-doi, a design pattern without a user study; pienta-2015-sensemaking) | viewer is top-down; Python has `khop`, `personalize=` | **Gap in the viewer**; m9-16 (local topological view) is the place. After 0.1. Node-link path reading fails above about 50–100 nodes (yoghourdjian-2021-scalability § 4.1, 22 participants), so a local view needs a size cap. |
| Learn | Novices are blocked by no undo, missing legends and a steep jump from small to large graphs (bonsignore-2009-nodexl § V: 9 of 12 said the jump was too steep) | tutorials (m7-10), legend, caption | **Partial:** undo is W1; tutorials should grow from small to large. |
| Compare | Two partitions, windows, graphs (lee-2006-graphtasks § 5; pretorius-2014-mvntasks) | #64 not exposed in 0.1 | **Gap.** Area r4-maps owns comparison views. |
| Annotate | Notes and flags on entities that survive a rebuild (li-2023-kgpractice § 5; brehmer-2013-typology "annotate"; bounegru-2017-narrating: text is what makes a shared map readable) | none before m9-06 | **Gap.** Evidence for *building a history view* is weak (§ 3.1), but notes anchored to stable region ids are cheap and asked for. |
| Session and history | Return to earlier states; read a colleague's path (heer-2008-histories, logs only; dunne-2012-graphtrail; block-2022-provenance: a shared history view did not improve conclusions) | URL state (m5-06) | **Partial.** URL state plus a browser back stack is the minimum that pays off. |
| Share | Links to a view, a picture with caption, a file (heer-2008-collaborative: view URLs "indispensable"; viegas-2007-manyeyes; rule-2018-notebooks: results go by email and slides) | `export(reveal=)`, URL state, PNG/SVG with caption | **Level**, with privacy limits (§ 8) and no "how this was made" link in a shared map. |
| Reproduce | Re-run the same analysis (pimentel-2019-jupyter: 24.11% of 863,878 notebooks ran, 4.03% reproduced; samuel-2024-jupyter: 5.56%) | deterministic results, provenance records in `.eg`, `meta` | **Ahead on results, level on environment.** Failures in practice are imports and missing files, not algorithms. |
| Report | Analysts still report with node-link pictures (dunne-2012-graphtrail field study) | PNG/SVG export with caption (m5-06, m5-12) | **Level.** |

### 3.1 History and annotation: what the evidence supports

The evidence for elaborate history or provenance views is thin and partly negative:
ragan-2016-provenance found "recall" the only purpose with more than one study;
xu-2020-provenancesurvey § 10.2 says automatic insight capture and asking users to annotate
"has not been very successful"; block-2022-provenance (36 students) found a shared history
view produced more dependent analyses and no better conclusions;
narechania-2025-provenancelens: 10 of 16 participants did not use the provenance
attributes. What is supported: view URLs (heer-2008-collaborative,
viegas-2007-manyeyes), backtracking (shrinivasan-2008-aruvi, n = 4), and notes the user
writes, anchored to entities. Trrack's URL sharing, promised in cutler-2020-trrack, is a
stub in its v2 code (provenance card).

**Proposal (W1, m5-06):** push a browser history entry for each meaningful view change
(selection, fly-to, colour mode, time window, level) and replace it for pan and zoom, so
Back and Forward are undo and redo; put a short map identifier in the URL so a link opened
on another map says so. **Proposal (W2, m5-06/m5-10):** "copy as code" for the current
selection, so a viewer path can be replayed in the notebook (dunne-2012-graphtrail:
authors read their own history from layout, colleagues need the operations). **Proposal
(W3, after 0.1, m9-06):** notes and flags as `{region or node id, label, note,
url_state}` in a side file; never inside a `reveal="summary"` map (free text is not covered
by k-merging).

## 4. Honest maps: misreading and trust

These findings feed m5-12 (owned by r4-maps) and the approved visual rules.

| Finding | Evidence | Size and conditions | Proposal |
|---|---|---|---|
| Same hue reads as related | fabrikant-2006-regions, Exp. 2 classed trials, Fig. 5 | equal distance, same-hue region rated 6.8 on a 9-point scale (5 neutral), t(47) = 8.51; still preferred when the other point was closer (5.7) | **M1.** The approved "five reused region colours" rule invites a false reading. Either give colour no meaning (state it in the legend) or give each top-level ancestor its own hue and show depth by lightness. Test first: a triad-rating test with agents is *not* valid evidence (§ 7); this needs people or must be decided on principle. |
| Shared borders are not read as related | fabrikant-2006-regions Exp. 1 subset 6 | 5.2, not significant, **two trials only** | **M2.** The V2 rationale against Cells is unsupported; better reasons exist (area of Cells is approximate; hogrefer-2020-maplike: map-like views invite map-reading rules). Record the corrected reason in DECISIONS. |
| Near means related, by default | montello-2003-firstlaw §2.2–3.2 | distance–similarity r = .43 to .70 untrained; grouping overrides distance (6.4–6.7 inside a cluster) | **M3.** m5-12's caption must say what distance means in the bubble layout (D17 measures layout-to-hop-distance agreement of 0.03 on lj). |
| With links drawn, readers follow link length and width | fabrikant-2004-network Tables 1–3 | path length r = .49; straight-line .14; width overrides (r = .05) | **M4.** The "strongest links" ribbons drive the reading; set their width by coupling, not raw count (on lj raw-count ribbons mostly touch the largest region; DECISIONS "Connections with nothing selected"). |
| Structure strength is hard to see | soni-2018-perception Table 2; alnaami-2024-saliency Fig. 8; venturini-2021-networks | clustering differences of about 0.25–0.38 needed to be told apart; cluster counting 67–80% median accuracy | **M5.** Show a weak level as weak on the map itself (outline style or caption at that level), not only in "About this map". |
| Position changes judged centrality, mostly for weakly connected nodes | mcgrath-1997-spatial Tables 5, 10, A.1; blythe-1996-layout (full; mean rank order held, values moved) | 40.9% judged C less prominent than E in one arrangement, against the truth | keep exact rankings beside the map (already the design). |
| Recall and trust gains of map styles are fragile | saket-2015-recall (+13.6 points, n = 40) vs borner-2018-metaphors (null, p = 0.49); jianu-2014-groups (labels, not style, drove memory) | — | Do not claim "maps are easier to remember". |
| Beauty raises trust regardless of correctness | mayr-2019-trust, elhamdadi-2022-trust, pandey-2023-trust | — | **M6.** Aim for calibrated trust; if trust is ever measured, measure behaviour (belief change), not a Likert scale. |
| Layout and partition can be artefacts of seeds and ids | mcnutt-2020-mirages, wattenberg-2016-tsne | — | **M7.** A metamorphic lab check: permute node ids and change the Leiden seed; report how many regions and pairs keep their meaning. Overlaps r3/r4; filed as their experiment. |

## 5. Non-visual access (m5-16)

What holds (zong-2022-screenreader, zhao-2024-tada, elavsky-2023-datanavigator,
yang-2020-tactilenetwork, thompson-2023-chartreader, srinivasan-2023-azimuth,
lundgard-2022-fourlevel, li-2024-altgeoviz, biggs-2022-audiom,
ducasse-2018-interactivemaps): a structure to navigate, the table kept beside it, the
position spoken ("3 of 64"), summary first, the level spoken only on change. Nobody has
studied blind access to a large zoomable network map; the plan's sentence stands.

Corrections:
- **The "211% more time, 61% lower accuracy" figure is misused** (sharif-2021-screenreader
  §6.1–6.2, Tables 4–5). It pools charts with a title only, with nothing, and with a hidden
  table; no condition had descriptive alt text plus a table. Screen-reader users reached
  34% accuracy vs 87%; with a table they reached 73% vs 86%. "Alt text plus a data table
  fails" in m5-16 and `sota-human-factors.md` § 2 overclaims; zong-2022-screenreader § 6.1
  calls alt text plus tables "a good baseline".
- **The tree is guidance, not a measured gain.** In Zong's 13-person study the tree
  prototypes were harder to learn than the table (Friedman p < 0.01) and better on no item;
  order fixed; no accuracy or time. Zong's prototypes speak through `aria-live`, not an ARIA
  tree, because nested ARIA structures are poorly supported (§4): the ARIA-tree vs
  live-region choice is open and m5-16 should make it on purpose.
- Data Navigator renders only the focused node, not its siblings (§3.3.3), has no user
  study, and was measured up to 20,300 points: "suits millions of marks" is an
  extrapolation.

Additions supported (all cheap; m5-16):
**N1** a verbosity toggle and a re-read key ("where am I"), Home/End/Page keys and an edge
cue at the ends of a list (thompson-2023-chartreader, srinivasan-2023-azimuth);
**N2** computed answer keys: largest child, strongest link, total
(sharif-2022-voxlens: question-and-answer was 71.9% of mode use, sonification 5.5%);
**N3** a "jump to the most connected sibling" move (elavsky-2023-datanavigator § 3.1.2;
biggs-2022-audiom: 6 of 13 asked for it);
**N4** an optional computed level-3 sentence (a trend or shape) in the template; never
level 4 (lundgard-2022-fourlevel Table 4, § 4.4);
**N5** a short delta on each move, the full description on request, and "zooming in shows
…" (li-2024-altgeoviz, n = 5);
**N6** a sortable children table; local questions answered by lists, global ones by the
tree and computed answers, not by long neighbour lists (yang-2020-tactilenetwork Table 12).
**N8** keep interface feedback (focus moved, level changed) distinct in wording or sound
from data feedback (chundury-2022-sensory D4, read in full; 10 blind O&M instructors,
interviews only).
**N7** settle the key conflict: m5-16 sends Home to the root; the WAI-ARIA tree pattern and
Chart Reader send Home to the first sibling (w3c-2026-apg). A DECISIONS row should choose.
Defer sonification (no evidence on maps).

## 6. Accessibility checks (m5-11)

- **axe-core cannot carry the list** (deque-2021-coverage Tables 1–3): in Deque's own audit
  data automated tests found 57.38% of issues by count, but issues for only 16 of 50 WCAG
  2.1 AA criteria; contrast alone is 30% of the count. Every item on m5-11's list (1.4.11,
  1.4.10, 4.1.3, 2.1.2, 2.1.4, 2.5.x, focus) has no automated detection, and the canvas is
  one element to axe. pool-2023-metatesting: nine tools agree only in part. **A1:** name the
  custom Playwright probes in m5-11's acceptance (pixel-sampled contrast of outlines and
  focus rings, a keyboard script with a trap check, a 320 px viewport, accessibility-tree
  snapshots, `forcedColors` and `reducedMotion` emulation), with axe-core as one probe.
- **Two labels are wrong** (w3c-2023-wcag22): 2.3.3 is AAA, not AA; text drawn inside the
  canvas is exempt from 1.4.3 and 1.4.4 does not apply to it, so "200% zoom scales map
  text" and label contrast are product rules to state in DECISIONS, not WCAG checks. 1.4.10
  exempts the map but not its panels. **A2:** say "passes axe-core X.Y and these listed
  checks", never "WCAG 2.2 AA conformant", unless every A and AA criterion was checked.
- **Magnification is an unplanned need** (wang-2024-lowvision n = 11,
  sechayk-2026-oncursor n = 22): magnifier users lose legend, units and overview; thin
  light lines vanish (a 0.2-alpha line is about 1.6:1; Everygraph's outlines are 1.5 px at
  12% tint); inversion and high-contrast modes break overlays. **A3:** the focused region's
  name and count next to the focus (m5-06); outlines at least 3:1 and 2 px; forced-colours
  and inverted screenshots in m5-11.
- **Colour vision:** claim "the palette passes simulated colour-vision-deficiency floors",
  not "colour-blind safe" (angerbauer-2022-cvd: raters agreed unanimously on a CVD issue
  for 0.2% of images). Cognitive access is not evaluated in 0.1 and the docs should say so
  (wu-2021-idd).
- **Command line** (sampath-2021-cli, full text; 11 people, weak statistics): `TERM=dumb`
  and `--progress=plain` should also switch to the ASCII symbol set of `ux-contract` § 2.3
  (screen readers speak `✓ ✗ · → … —`); document `--json` as the flat-table route; no
  regular expressions in error text. **A4** (m8-01, ux-contract § 2.2).
- Expert auditors agree only moderately (fan-2023-covid Table 1, κ 0.58–0.65). **A5:** use
  Chartability (elavsky-2022-chartability) as the fixed checklist of the agent pass, beside
  Nielsen's heuristics, and report the agent's agreement with itself across runs.

## 7. Evaluating usability: what agent sessions and studies can claim

The owner decided (DECISIONS, 2026-11-26) that agent-driven sessions replace people as
checks, are formative, and never become a usability claim. The evidence supports that
decision and argues for a tighter protocol.

What the evidence says about agent stand-ins:
- They find a different and smaller subset of problems: GPT-4 heuristic evaluation recall
  0.38 at precision 0.60 vs one expert 0.34 at 0.83 (duan-2024-uifeedback Table 2); GPT-4o
  from screenshots found 21.2% of experts' issues with 24.3% false positives, weakest on
  control and efficiency (guerino-2025-gpt4oheuristic); simulated web agents found 9 of 17
  seeded issues vs 11 for a 10-person study's report, 2 of 7 discovery and interaction
  issues vs 5 of 7 (holter-2026-uxcascade).
- They make tasks look easier and products better: agent success up to 77.8% against a
  451-person baseline of 63.6%; ratings inflated (zhou-2026-sim2real); results vary by up
  to 9 points with the simulator model (seshadri-2026-lostinsimulation).
- Their text is convincing but narrow: judged more human than human text, less diverse
  (hamalainen-2023-synthetic); personas of people with impaired vision answered like
  outsiders imitating them in 18 of 24 comparisons (wang-2025-misportray).
- From pixels they misread structure (li-2024-visiongraph: edge errors exceed correct
  reads) but judge overall look near human level (miller-2026-mllmstress); asked "is
  anything wrong?" they over-flag (lo-2025-misleading).
- Reviewers over-trust a replay that looks successful: 2 of 10 testers caught a wrong step
  (taeb-2024-axnav § 6.4).
- Agent results become evidence only with a human sample and a statistical correction
  (hullman-2026-llmsimulations).

What the methods with people say (evalmethods cluster): the evaluator effect makes a
single judge weak (hertzum-2001-evaluatoreffect: any-two agreement 5–65%, severity rank
agreement 0.23–0.31); exploration value is a data-analysis question better served by an
insight-based study or a long-term case study than by task rates (lam-2012-scenarios,
saraiya-2005-insight, shneiderman-2006-mils); demonstrations dominate toolkit papers
(ledo-2018-toolkits: 66 of 68 use demonstration, 19 alone; usage studies 35).

**Statistics** (sauro-2005-completionrates, script
`/home/tux/graphlab/scratch/r10-users/stats/binom_ci_evalmethods.py`): the plan's
Clopper–Pearson numbers are right as two-sided 95% intervals (4/5 → 0.284–0.995; 3/3 →
0.292–1.000; 18/20 → 0.683–0.988) but are worded as "exact 95% lower bound", which reads as
one-sided (0.343, 0.368, 0.717). Sauro and Lewis recommend the adjusted Wald interval for
small samples and keep the exact interval when at least 95% coverage must be guaranteed.
"≥ 4 of 5 sessions succeed" passes with probability 0.53 when the true rate is 0.7, and
five runs of one model are not independent draws of people. "n ≥ 20 per task" has no
source; state a target precision instead (20 of 20 still gives a lower end of 0.83).

Proposals:
- **E1 (DECISIONS row, m5-06, m7-10, m8-08 wording).** An agent session is a smoke test
  and a problem finder: report failures as findings, never success as a rate; record the
  model and version; a failure is first checked by a person (it may be the agent's).
- **E2 (m5-06 protocol).** The agent acts in the viewer and reads the accessibility tree
  and panels for every count and identity; screenshots only for the overall look. Success
  is checked by a script against the expected end state (selected region id, panel text),
  not by the agent or a video. Two independent judge runs (or two models) with agreement
  reported; Nielsen's ten plus vis-specific heuristics (Forsell's set via wall-2019-value,
  Chartability for access).
- **E3 (calibrate the harness).** Plant known defects in a copy of the viewer (a missing
  focus ring, an off-by-one caption count, an Esc trap) and count how many the sessions find
  (holter-2026-uxcascade's seeded-issue method). Cheap; tells what an agent pass misses.
- **E4 (KLM).** KLM time is an expert, error-free time for the path the agent took
  (card-1980-klm, original not read): fine as a path-cost measure, not as m7-10's "first map
  in under five minutes", which is a novice claim. Name the operator table used.
- **E5 (latency).** Add a selection-to-panel response budget to m5-11 beside frame rate:
  zoom and pan tolerate delay; brushing and linked updates do not (liu-2014-latency, n = 16,
  +500 ms). People do not notice latency yet change behaviour; agents cannot feel it at all.
- **E6 (after 0.1).** If a study with people is run, run the same tasks through the agent
  harness at the same time, so the agent results can later be calibrated
  (hullman-2026-llmsimulations). Plaisant's case for three untrained people trying the
  m5-06 tasks once before the 0.1 freeze (plaisant-2004-challenge pp. 6–7) needs the
  owner's hands and is advisable, not a gate.

## 8. Shared maps and agents

### 8.1 What a shared map reveals (m5-15, m9-12, m8-09; issues owned by r4-maps)

- **Bound of the claim** (hay-2008-resisting § 6.2, Def. 3): a summary map that publishes
  only counts inside and between groups of at least k nodes is a generalized graph; from
  this one file, structure cannot narrow a node to fewer than k. Safe wording: "regions
  of at least k nodes with exact counts; from this file alone, structure cannot narrow a
  node to fewer than k". It must hold for every leaf, `aggregate` and `other`.
- **P1 (m5-15).** Merged groups must themselves hold ≥ k nodes and ≥ 2 members, else they
  are recoverable by subtraction (hundepool-2026-sdchandbook § 5.3, secondary suppression).
  Detect blocks of density 0 or 1 (every pair known) and hubs that dominate a small
  region's volume (dominance check, § 4.2.1; liu-2008-identity).
- **P2 (m5-15 test).** The reconstruction test should bound every hidden count with a
  linear or integer program (a feasibility interval), not only try subtraction:
  garfinkel-2019-reconstruction shows a table with rule-of-three suppression still had one
  solution.
- **P3 (open hole).** Two summary maps of the same graph (another k, seed, resolution or
  version) can be differenced (handbook Tables 5.4–5.13; dinur-2003-revealing Thm 3;
  abowd-2018-census). For 0.1: one summary map per graph version is the documented rule,
  and re-export warns. Later (m9-12): cell-key noise keyed by a secret fits D14, since the
  same cell always gets the same noise.
- **P4 (wording).** Linking with outside data names regions
  (nilizadeh-2014-community § 4.1.2): the connections matrix is exactly an attacker's
  community graph. Add "does not hide which real group a region is".
- **P5 (format).** The graph identity hash (BLAKE3) is a fingerprint: anyone holding a
  candidate graph can confirm the match. A summary map must leave it out, with paths and
  modification times (provenance cluster). A full map should carry `engine`, the graph
  identity and the map parameters, so it links back to how it was made
  (soilandreyes-2022-rocrate; `docs/spec/egmap.md` § 2.2 has none of these).
- **Withdraw** `sota-human-factors.md` § 5's claim that k-merging into aggregates is "new
  as a map technique": it is Hay 2008's partition and SDC's table redesign.
- m9-12 has a concrete template in boninsegna-2025-topdown and the Census TopDown
  (consistent integer counts per level); conditions: the hierarchy public or computed
  privately (nguyen-2016-dpcommunities); edge-DP protects a relationship, not a person.

### 8.2 Graphs for LLM agents (m9-02 after 0.1; m8-02)

- Exact tools are right: text encodings lose accuracy fast with size
  (wang-2023-nlgraph Table 2: 94% → 77% at 26–35 nodes; tang-2025-grapharena Table 1:
  GPT-4o 76.9% → 43.5% at 20–50 nodes). The `sota-human-factors.md` wording of Fatemi is
  ambiguous: 4.8–61.8 are the per-task gaps in points between the best and worst encoding
  (fatemi-2024-talklikeagraph Table 1, δ column; checked by the area agent).
- **"Labels marked untrusted" is not a defence**: delimiting cut targeted attack success
  only from 57.7% to 41.7% (debenedetti-2024-agentdojo Table 5); adaptive attacks broke all
  twelve defences tested (nasr-2025-attackermovessecond § 5.1); CaMeL reaches near zero at
  a cost in task success and tokens (debenedetti-2025-camel). **L1 (m9-02):** read-only
  server, no file, network or shell tools; typed output schemas; labels in their own fields,
  never in server-written prose; the "untrusted" mark kept as a hint; the remaining risk
  stated in the docs.
- **L2 (m9-02 vs the MCP spec of 2026-07-28):** check Origin over HTTP, bind to 127.0.0.1
  with a token, stdio by default; rate-limit tool calls; `structuredContent` with an
  `outputSchema`; `isError` with an actionable message; no sampling (mcp-2025-spec).
- **L3 (result shape):** "shown X of Y, not a sample, call `tool(…)` for more"; restate the
  semantics used (direction, weight); naming the exact call to repeat raised recovery from
  6% to 88% on rate limits (xu-2026-mcperrors Table 5); models read "not listed" as "not
  connected" (wang-2023-nlgraph Table 4).
- **L4 (evaluation):** score with deterministic checks of expected calls and answers,
  never an LLM judge, per category, over several runs, naming host and model
  (shi-2025-gdsagent, debenedetti-2024-agentdojo). m9-02's "≥ 80% correct" looks
  ambitious (tan-2026-gabench: about 30% on retrieval and graph-theory tasks; harness
  changes move results by tens of points).
- **L5 (m8-02 docs check):** run the generated code and report pass rate, accuracy and
  exception classes (li-2024-prograph; meng-2025-revisiting does not execute, and its
  human agreement, Spearman 0.75 and 0.71 over 7 platforms, has exact p = 0.066 and 0.088).
- Region cards are justified by cost and exact numbers, not by answer quality: GraphRAG's
  gain over vector RAG comes from map-reduce over source text (edge-2024-graphrag Table 6);
  flat search beat top-down traversal in RAPTOR's one comparison (sarthi-2024-raptor
  Fig. 3). **L6:** offer both a drill and a flat search, and compare them.

## 9. Takeaways table

| Id | Takeaway | Primary source (checked) | Where | Cost | Proposed | 0.1? |
|---|---|---|---|---|---|---|
| W1 | Back/Forward as undo over view states; map id in URL | heer-2008-collaborative; cutler-2020-trrack code | m5-06 | S | adopt | yes |
| W2 | Copy viewer selection as code | dunne-2012-graphtrail | m5-06, m5-10 | S | experiment | yes |
| W3 | Notes and flags in a side file, keyed by stable ids | li-2023-kgpractice § 5; bounegru-2017-narrating | m9-06 | M | defer | no |
| W4 | Projection / wrangling story; first among post-0.1 wrangling items | bigelow-2019-origraph (no user study); alkadi-2022-barriers (full: 13% of 534 logged sessions never built a network; abstraction the most frequent course barrier, 6 of 24) | r2/r12 catalogue | M | defer | no |
| W5 | Seed-driven local view | chau-2011-apolo | m9-16 | M | defer | no |
| M1 | Region colour carries no false "related" | fabrikant-2006-regions Fig. 5 (checked: 6.8, t(47) = 8.51) | DECISIONS, m5-06, m5-12 | S | adopt | yes |
| M2 | Correct V2's reason against Cells | fabrikant-2006-regions Exp. 1 | DECISIONS | S | adopt | yes |
| M3–M5 | Caption says what distance and outlines mean; weak levels marked on the map; ribbons by coupling | montello-2003-firstlaw; soni-2018-perception; fabrikant-2004-network | m5-12 | S | adopt | yes |
| M7 | Permutation and seed stability check | mcnutt-2020-mirages | lab, with r3/r4 | S | experiment | no |
| N1–N7 | m5-16 additions; ARIA-tree vs live-region choice; Home key | thompson-2023-chartreader; sharif-2022-voxlens; zong-2022-screenreader | m5-16, DECISIONS | S–M | adopt / experiment | yes |
| N0 | Correct the 211%/61% citation | sharif-2021-screenreader (checked: 34% vs 87%) | m5-16, sota-human-factors | S | adopt | yes |
| A1 | Name Playwright probes; axe-core is one probe | deque-2021-coverage (checked: 57.38%, 16 of 50) | m5-11 | S | adopt | yes |
| A2 | Fix WCAG labels; no "AA conformant" claim | w3c-2023-wcag22 | m5-11, docs | S | adopt | yes |
| A3 | Magnification: context at focus, 3:1 and 2 px outlines, forced colours | wang-2024-lowvision; sechayk-2026-oncursor | m5-06, m5-11 | S | adopt | yes |
| A4 | Plain CLI mode uses ASCII symbols | sampath-2021-cli | m8-01, ux-contract § 2.2 | S | adopt | yes |
| A5 | Chartability as the agent's checklist | elavsky-2022-chartability | m5-11 | S | adopt | yes |
| E1–E3 | Agent sessions: wording, protocol, seeded-defect calibration | zhou-2026-sim2real; holter-2026-uxcascade; duan-2024-uifeedback (Table 2 read) | DECISIONS, m5-06, m7-10, m8-08 | S | adopt | yes |
| E4 | KLM as path cost only | card-1980-klm (original not read) | m5-06, m7-10 | S | adopt | yes |
| E5 | Selection latency budget | liu-2014-latency | m5-11 | S | adopt | yes |
| E6 | Paired human and agent study after 0.1 | hullman-2026-llmsimulations | m8-08 | M (people) | defer | no |
| S1 | Interval wording; no "≥ 4 of 5" as a pass; precision target instead of n ≥ 20 | sauro-2005-completionrates (checked by recomputation) | m5-06, m7-10, m8-08, DECISIONS | S | adopt | yes |
| P1–P2 | Secondary suppression, degenerate blocks, dominance; LP/ILP bounds in the test | hay-2008-resisting; hundepool-2026-sdchandbook; garfinkel-2019-reconstruction | m5-15 | M | adopt | yes |
| P3 | One summary map per graph version; warn on re-export | dinur-2003-revealing; handbook § 5 | m5-15, docs | S | adopt | yes |
| P4–P5 | Wording on linking; no identity hash in summary maps; engine and parameters in full maps | nilizadeh-2014-community; soilandreyes-2022-rocrate | m5-15, `.egmap` spec | S | adopt | yes, before the freeze |
| L1–L6 | m9-02 security model, spec gaps, result shape, deterministic scoring, drill plus flat | debenedetti-2024-agentdojo; mcp-2025-spec; xu-2026-mcperrors | m9-02, m8-02 | M | adopt in m9-02 | no (L5 yes, m8-02) |
| W6 | Ranked "top nodes by measure" list per selection, linked both ways to the map | perer-2008-statistics; bonsignore-2009-nodexl (author-run narratives, n small) | m5-06 | S | adopt | yes |
| W7 | Search hits show their context size; a ranking and cap rule for expansion | vanham-2009-doi (no user study) | m5-04, m5-06, m9-16 | S | adopt | yes (hits) |
| W8 | Local node-link views state a size cap | yoghourdjian-2021-scalability | m9-16 | S | adopt | no |
| W9 | Tutorials from small to large graphs, with set goals | bonsignore-2009-nodexl | m7-10 | S | adopt | yes |
| W10 | The view state readable in Python (`m.view`), not only the selection | batch-2018-visgap | m5-10 | S | experiment | yes |
| R1 | Error messages: § 6.1 is level with the published guidelines | becker-2019-errormessages (secondary) | none | — | record | — |

"Checked" means the area agent re-read the figure at its table or page, beyond the reader
who wrote the card. The other figures were checked once, by the card's reader.

## 10. Corrections to `docs/research/sota-human-factors.md`

1. § 2 and m5-16: "alt text plus a data table fails … 211% more time and 61% lower
   accuracy" overclaims (§ 5).
2. § 2: Ledo's counts are 66 of 68 papers with demonstration (19 alone, 47 combined), not
   "demonstration 47".
3. § 2: Fatemi's 4.8–61.8 are best-to-worst encoding gaps per task, in points.
4. § 2: Li et al. 2023 "consumers preferred tables" rests on 2 consumers and one team's
   report; soften.
5. § 2: Data Navigator "suits a canvas with millions of marks" is an extrapolation.
6. § 4 challenge 1 and § 5: "leaves nothing to subtract" holds within one file and only
   with the ≥ k and ≥ 2 rule for merged groups; "new as a map technique" is withdrawn.
7. § 4 challenge 5: the list mixes WCAG AA, AAA (2.3.3) and product rules (map text zoom).
8. § 3 CLI row: the gap is larger than `TERM=dumb` (symbols, tables).
9. § 3 m9-02 row: "labels marked untrusted" no longer counts as a security measure.
10. H4: the interval is two-sided; "n ≥ 20 per task" has no source.

## 11. QUESTIONS.md, as far as this area answers them

- **Is the whole workflow efficient, complete and accessible?** Complete for import,
  analyze, query, map and share; incomplete for annotate, compare, reshape and sessions
  (§ 3); accessible by design intent, with corrections to the checks and claims (§ 5–6).
  Efficiency of the human workflow was not measured by anyone for graph tools of this
  scale; the closest evidence is latency (§ 7, E5).
- **Honest maps.** § 4: three named misreadings with sizes, and the moves that reduce them.
- **Representations, coordinated views, selection model, comparison.** Owned by r4-maps;
  this area adds the human evidence of § 4 and the comparison gap of § 3.
- **Guarantees: safety.** Privacy of shared maps (§ 8.1) and of agent sessions (§ 8.2).
- **Does every piece of complexity have a measurable benefit?** Applied here: a branching
  history view, interaction logging, automatic insight tours and sonification have no
  measured benefit; do not build them for 0.1. URL state, a back stack, a children table
  and computed answer keys have support and low cost.
- **Which decisions must come before 0.1?** Before the `.egmap` freeze: P4–P5 (what a
  summary map leaves out, what a full map carries) and P1 (merging rules that the format's
  `other` kind must express). Before the viewer is built: M1 (colour rule), N7 (Home key),
  A2 (what is claimed). Before release: E1, S1 (wording of usability claims).
- **Which issues should be revised?** m5-06, m5-11, m5-16, m7-10, m8-02, m8-08 (wording
  and checks); m5-15 and m9-02 (owned elsewhere; evidence supplied); none dropped.
- **Graphalytics, resources and the budget.** Outside this area. The owner's two
  cross-cutting concerns touch it only through latency budgets (E5) and the modularity of
  the session harness (agent, probes and scripted end-state checks as separate parts).

## 12. Open doubts and coverage status

- Not saturated yet: the OpenAlex graph pass is pending; pass 2 ran one hop from six works
  on Semantic Scholar and three contrastive web queries; it found new works mainly in the
  agent-users cluster (four of seven kept were 2025–2026), which says that cluster is
  still moving.
- Anti-echo-chamber checks: seeds span project-specific (sahu, li-2023), seminal
  (lee-2006, mcgrath-1997, backstrom-2007) and recent (2025–2026) works; adjacent
  communities queried (cognitive geography, statistical disclosure control, geographic map
  accessibility, software-engineering research methods); negative queries run (failed
  replications in misreading, provenance views users ignore, simulated users vs people);
  one dominance to state: the visualization venues (TVCG, CHI, CGF) dominate because the
  questions are about visual interfaces; the privacy cluster balances them with database
  and security venues. A re-inspection of rejected near-misses is still to do (pass 2
  rejections are listed in `search-log.md`).
- The largest unknown is unchanged: nobody has studied how people, sighted or not, read a
  zoomable map of a graph with millions of nodes. Everygraph's claims about its map must
  stay at "exact numbers, declared omissions" until a study with people exists.
