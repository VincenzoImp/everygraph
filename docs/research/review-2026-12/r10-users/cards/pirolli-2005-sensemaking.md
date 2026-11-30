---
id: pirolli-2005-sensemaking
title: The sensemaking process and leverage points for analyst technology as identified through cognitive task analysis
authors: Peter Pirolli, Stuart Card
year: 2005
venue: Proceedings of the International Conference on Intelligence Analysis, MITRE, McLean VA, May 2005 (6 pp.)
doi: none
record: none found — Crossref bibliographic search returned no match; Semantic Scholar and OpenAlex rate-limited on 2026-11-30 (see searches-tasks.md)
fulltext: http://web.archive.org/web/20110811113026/https://analysis.mitre.org/proceedings/Final_Papers_Files/206_Camera_Ready_Paper.pdf (Wayback copy of the conference's own open proceedings page)
local: /home/tux/graphlab/papers/r10-users/2005-pirolli-sensemaking.pdf sha256:8be15bbfcb88ecb582d3f57a30bd6031488ca530f8d6d8e5caeaf5bbe588c9ed
read: full
read_parts: [§1–3 (all six pages), Fig. 1–6 captions]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [brehmer-2013-typology, alspaugh-2019-futzing]
---
**Problem and contract.** A "broad brush" model of how intelligence analysts make sense of
large data, and where technology could help. Preliminary results.

**How it works.** Cognitive task analysis and think-aloud protocols with intelligence
analysts (§1). The paper gives no number of analysts, no tasks, no protocol details.
Examples of analysts' own schemas: people and organisations to predict a coup; link maps of
phones, persons and addresses; maps of drug cartels (§2.1).

**Results, with their conditions.** A notional model (Fig. 2): data flows from external
sources → "shoebox" → evidence file → schema → hypotheses → presentation. Two loops: a
foraging loop (search and filter, read and extract) and a sensemaking loop (schematize,
build case, tell story), driven both bottom-up and top-down (re-evaluate, search for
support, evidence, relations, information). Leverage points (§3): the
explore–enrich–exploit trade-off (focus+context helps); the cost of scanning and
recognising items (pre-attentive highlighting); the cost of shifting attention and of
follow-up searches; working-memory limits for evidence and hypotheses (external visual
memory helps); failure to generate alternative hypotheses; confirmation bias. Two caveats
stated: much daily work is extract-and-repackage, and expert schemas act at every step.

**Limits.** Six pages, preliminary, no participant count, no data shown; the model is
notional. Domain is text-based intelligence analysis. Brehmer and Munzner (§5) note that
observed behaviour does not follow such cycles strictly.

**Takeaways for Everygraph.**
- Foraging on a large graph is what the map does: overview, then narrowing (region →
  sub-region → nodes), then detail. The "explore–enrich–exploit" frame is a good way to
  explain the viewer in docs (m5-12): explore = map, enrich = select/filter/window,
  exploit = panel, table, Python.
- The sensemaking loop has almost no surface in 0.1: no shoebox (a saved node set), no
  evidence file (notes), no case (a named collection of paths and regions). Python holds
  node sets as tables, so a scripter builds the shoebox in code; a viewer user cannot.
  Cheapest version: "pin" selections into a named list kept in the URL state or the
  notebook, exportable as a table. Where: a new viewer issue after m5-06; cost medium;
  risk: pins in a shared map must obey `reveal`.
- Confirmation bias: the m5-12 "structure strength against a degree-preserving shuffle"
  is a disconfirmation aid — cite this as its rationale.

**Safe claims and do-not-claim.** Safe: the two-loop model and the leverage points, as a
frame. Do not cite it as an empirical result about how many analysts do what.

**Citation leads.** Russell et al. 1993, cost structure of sensemaking; Pirolli and Card
1999, information foraging; Patterson, Roth, Woods 2001; Klein's data/frame theory.

**Decision proposed.** adopt as a frame for docs; experiment later with pinned selections.
