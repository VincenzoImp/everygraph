---
id: steer-2023-raphtory
title: "Raphtory: The temporal graph engine for Rust and Python"
authors: Ben Steer, Naomi A. Arnold, Cheick Tidiane Ba, Renaud Lambiotte, Haaroon Yousaf, Lucas Jeub, Fabian Murariu, Shivam Kapoor, Pedro Rico, Rachel Chan, Louis Chan, James Alford, Richard G. Clegg, Felix Cuadrado, Matthew Russell Barnes, Peijie Zhong, John Pougué-Biyong, Alhamza Alnaimi
year: 2024
venue: Journal of Open Source Software 9(95), 2024 (arXiv 2306.16309)
doi: 10.21105/joss.05940
arxiv: 2306.16309
record: crossref:10.21105/joss.05940; arxiv:2306.16309
fulltext: https://arxiv.org/abs/2306.16309
local: /home/tux/graphlab/papers/dynamic/2023-steer-raphtory.pdf sha256:60cc49bb17aaf9268be5eaf91da7b19ecfec51c209d61a8222b3a45b393e2238
code: https://github.com/Pometry/Raphtory @ 8f19cb62447916c2dde628b7befc6ecab918ec93 (GPL-3.0)
read: full (short paper) + code
read_parts: [whole paper; raphtory-api/src/core/storage/timeindex.rs (EventTime); raphtory/src/db/api/view/internal/time_semantics/ (module list, persistent_semantics.rs functions and doc comments)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** A temporal graph library: a base graph that logs every
update in time order, and views over it — windows, rolling and expanding windows,
layers — with several semantics for deletions. Rust core, Python API.

**How it works.** Every update is stamped with `EventTime(timestamp: i64, event_id:
usize)`; the second field orders updates with equal timestamps
(raphtory-api/src/core/storage/timeindex.rs:32). Views choose a *time semantics*
module (time_semantics/: `event_semantics.rs`, `persistent_semantics.rs`,
`window_time_semantics.rs`, `multi_window_time_semantics.rs`). Under *event*
semantics an edge exists only at its update times. Under *persistent* semantics an
edge is alive from an addition until a deletion; a window includes an edge alive at the
window's start; a property keeps its last value before t unless the edge was deleted
since (`last_before`, `last_prop_value_before`, `persisted_prop_value_at`, doc comments
lines 187–232).

**Results, with their conditions.** The paper makes no performance claims.

**Limits.** GPL-3.0: no code reuse in Everygraph (MIT/Apache) without a licence
decision; reading is fine.

**Takeaways for Everygraph.**
- *(time, event id) ordering* is the same as Everygraph's (time, input order) for the
  events of a pair (graph-semantics § 2.5). Confirms the choice.
- *Two time semantics over one store.* Everygraph 0.1 has only the event semantics
  (a window keeps the events inside it). The persistent semantics — an edge or a value
  holds until it is retracted or replaced — needs deletions (retraction events) and
  "last value" properties. Both are absent from 0.1 and both would be new event kinds,
  not new adjacency layouts. Reserve, in m9-04's retraction note, that a retraction is
  an event of its pair (so the pair/event layout of ADR 0028 carries it) and that the
  semantics is chosen by the view, not by the file.
- *Rolling and expanding windows* are named in m7-05 as after 0.1. The engine shape that
  serves them is Chronos-style batched state or a time-sorted sweep (see
  `han-2014-chronos`, `wu-2014-temporalpaths`).
- Architecture: time semantics is one internal trait with one module per semantics,
  plugged into every view (`time_semantics/mod.rs`). A clean extension point worth
  copying in spirit when Everygraph adds a second semantics.

**Safe claims and do-not-claim.** Safe: "Raphtory offers event and persistent time
semantics as views over one temporal log (code, 2026)." Do not quote Raphtory
performance; none is published in the paper.

**Citation leads.** Raphtory documentation (persistent graph, deletions); Pometry
benchmarks; DyNetX, Teneto, pathpy (named in the paper as related tools).

**Decision proposed.** adopt the vocabulary (event vs persistent semantics) for m7-05's
design note; reserve retractions as events; no code reuse (GPL).
