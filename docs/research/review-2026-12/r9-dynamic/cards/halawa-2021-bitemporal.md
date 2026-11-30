---
id: halawa-2021-bitemporal
title: "Position Paper: Bitemporal Dynamic Graph Analytics"
authors: Hassan Halawa, Matei Ripeanu
year: 2021
venue: GRADES-NDA 2021 (SIGMOD workshop), 12 pages
doi: 10.1145/3461837.3464514
record: doi and authors printed on the paper's first page; found.tsv (coordinator, 2026-11-30)
fulltext: https://people.ece.ubc.ca/matei/papers/grades2021.pdf (accepted version)
local: /home/tux/graphlab/papers/found/10_1145_3461837_3464514.pdf sha256:3a060f7080b7201fbd13d3f2c4ffbaf1ac98323fabd847a3120f6d290f6a75bd
code: none (prototype of the two data structures mentioned, not released)
read: full
read_parts: [all sections §1–§8, Figures 1–2, Tables 1–2]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
found_via: missing.md (medium) → owner download via found.tsv; queue pass 1 (S2)
cites: [rost-2021-bitemporal]
cited_by: []
---
**Problem and contract.** A graph analytics system that answers three kinds of query
while it ingests events that arrive late and out of order: *current state*, *historical*
(a past valid time, given what is known now) and *audit* (a past valid time, given what
was known at an earlier transaction time). No measurements: a position paper.

**How it works.** (§3–§5.) Every event carries a valid time TV (set at the source) and a
transaction time TT (assigned at ingest, monotone). Invariants: TT increases, TV ≤ TT,
history is never overwritten (§4). A query is a point (TV, TT). Two persistent
structures suffice: a *bitemporal value* (an ordered map keyed by (TV, TT)) and a
*bitemporal set* (a persistent interval tree over element lifetimes [TV_start, TV_end],
one version per TT, queried by segment stabbing), with log-time operations and
O(C log C) space (Table 2). Figure 1 shows a fraud-ring cycle that a TT-only model never
records and a TV-only model records although no operator could have seen it.

**Results, with their conditions.** None measured. The argument is by example (Fig. 1)
and by complexity (Table 2). The authors list the costs plainly: space and time for
keeping all history, poor locality of copy-on-write structures, and no layout
optimisation for current-state queries (§6).

**Limits.** No implementation numbers; physical clocks assumed loosely synchronised;
pattern-over-time queries (temporal algebra) are out of scope (§6).

**Takeaways for Everygraph.**
- *R5 confirmed from the primary source, with names.* Valid time = the event-time
  column; transaction time = the batch (segment) number. Everygraph can already answer
  all three queries from the manifest for append-only files: current state = all runs;
  historical = `window(None, T)` over all runs; **audit = `window(None, T)` over runs
  1…k** (what file version k knew). Writing the third one into the m7-05/m9-04 design note
  costs nothing and is the query the crypto-compliance use case needs (§2 uses exactly
  the owner's domain: wallets, late labels, "prove a decision was correct given what was
  known"). Cost: text.
- *Lifetimes as intervals* (the bitemporal set) is the interval-edge model of R7, applied
  to presence. An end-time role is the file-level form of it.
- *Keep the audit view reproducible*: the paper's invariant "history is never
  overwritten" is ADR 0028's append-only rule; R1's identity chain makes "as of batch k"
  nameable by `id_k`.

**Safe claims and do-not-claim.** Safe: "Bitemporal modelling distinguishes current,
historical and audit queries over late-arriving graph events (Halawa and Ripeanu,
GRADES-NDA 2021)." Do not claim any performance of the design: none is reported.

**Citation leads.** Jensen et al. temporal-database glossary [43]; Gradoop bitemporal
support (card rost-2021-bitemporal); temporal algebra (Moffitt and Stoyanovich 2017).

**Decision proposed.** adopt the three query names (current, historical, audit) in the
m7-05/m9-04 design note; no format change.
