---
id: mcnutt-2020-mirages
title: Surfacing visualization mirages
authors: Andrew McNutt, Gordon Kindlmann, Michael Correll
year: 2020
venue: CHI 2020, 1–16
doi: 10.1145/3313831.3376420
record: openalex:W2999308857
fulltext: https://arxiv.org/pdf/2001.02316
local: /home/tux/graphlab/papers/r10-users/2020-mcnutt-mirages.pdf sha256:1a284173aac360024d42cbb7199377cea6f59ca88f183ad1751059f062ce9402
read: full
read_parts: [definition, narrative, pipeline model (Figs. 3–8), Table 1, metamorphic testing §§ (Figs. 9–14), discussion, limitations, conclusion; appendix Table 2 skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** A "mirage" is a chart whose cursory reading supports a message that
closer examination of the chart, data or process would undo. The paper models where mirages
arise (curating, wrangling, visualizing, reading) and proposes metamorphic tests to flag some of
them automatically.

**How it works.** A pipeline model with a catalogue of errors (Table 1; longer Table 2).
Metamorphic Testing for Visualization (MTV): perturb the data (α) or the chart (ω) and check an
equality (Eq) between results; based on Kindlmann & Scheidegger's algebraic visualization design
("hallucinators": small data change, big picture change; "confusers": the opposite). Proof of
concept on Vega-Lite bar charts: Shuffle (row order; pixel diff), Bootstrap, Contract Records,
Randomize. Simulation: 600 synthetic two-bar datasets varying mean, n, variance, outliers
(Fig. 14).

**Results, with their conditions.**
- Tests responded to the planted problems in the expected direction (Fig. 14); Shuffle found
  overdraw-dependent scatterplots (Fig. 12). Evidence is a simulation on bar charts, no user study.
- The discussion warns that users read the presence or absence of a warning as endorsement or
  criticism, so false positives and silent negatives both cost trust (UX/UI challenges).

**Limits.** Concept paper; bar charts only; no evaluation with people; bootstrapping is slow for
large data (authors).

**Takeaways for Everygraph.**
- *Mirage candidates in the map*, from the paper's pipeline: (1) curating — duplicate edges or
  ignored direction shape regions (DECISIONS records "direction ignored for communities"); (2)
  wrangling — a hierarchy level that is no stronger than shuffled edges still draws as crisp
  regions; (3) visualizing — packing order and stress placement make distance look meaningful;
  (4) reading — reused hues read as relation (fabrikant-2006-regions).
- *m5-12's modularity-against-shuffled-edges check is already an MTV "Randomize" test.* The paper
  supports extending the same idea: an id-permutation test for the layout (hallucinator check)
  and a Leiden-seed test for the partition. Where: one lab issue under `plan/issues/`; the result
  goes into the map's metadata and the "About" panel. Cost: re-running hierarchy + layout a few
  times on one graph — heavy on lj but only in the lab. Alternatives: report Leiden's own
  stability if the library gives it.
- *How to warn.* Linter-style, specific, can be dismissed; never a blanket disclaimer.

**Safe claims and do-not-claim.** Safe: "metamorphic tests can flag charts whose message is not
robust to trivial or null changes of the data". Do not claim they were shown to help readers.

**Citation leads.** Kindlmann & Scheidegger 2014 (algebraic visualization design); Correll &
Heer 2017 ("black hat" visualization); Zgraggen et al. 2018 (false discoveries in visual
analysis); Moritz 2017 is r4-maps'.

**Decision proposed.** experiment (layout/partition permutation check as a lab issue).
