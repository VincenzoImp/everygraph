# r9-dynamic: synthesis

Graphs that change and temporal graphs: dynamic storage, snapshots and versions,
incremental and dependency-driven recomputation, temporal windows and segments, map
stability after an update — and above all what the core must reserve now so that these
features need no format break later.

This file is research, not a decision (PROTOCOL.md, "Rules"). Every number below is a
paper's, on that paper's machine; nothing was built, run or measured here.

## 1. What was covered, and how deeply

- **82 cards** (`cards.md`). Read depth, honestly: **20 read in full** (3 before the
  continuation round of 2026-11-30, 12 in it, 5 late papers from the owner's downloads:
  LLAMA, the 2025 landscape survey, the 2026 TKDE survey, Bubble and Sallinen et al.'s
  real-time PageRank), 62 read in part (Bw-Graph, Spruce and MBFGraph are among them:
  their method sections were skimmed, their result sections read) (named sections: abstract,
  method, the tables or text that carry the numbers quoted). Two of the partial cards are the Iceberg and Delta
  specifications, read in every section on versions, identity, lineage and deletes and
  not in the rest, by choice. The coordinator's target for this round is 15–25 full
  reads per area (2026-11-30), not the earlier 50; it is met at 15. The full reads are
  the works behind the decision-changing rules R1–R8 and § 5; § 3 states the read depth
  behind each rule.
- Every number this synthesis uses for a takeaway was checked at its table or text line
  in the copy named in the card. Two DOIs and four author lists first written from memory
  were wrong and were corrected against Crossref or the paper (search-log row 4).
- Three search passes: pass 1 = the citation graph of 29 seeds, two hops, through Semantic
  Scholar (5,710 candidates, top 500 triaged in `queue.md`); pass 3 = the coordinator's
  OpenAlex two-hop graph (400 ranked candidates: 294 already in the queue, 106 new, all
  triaged, none promoted to a card); pass 2 = adjacent-community queries on Crossref
  (history independence, compact temporal graphs, LSM compaction, versioned data,
  dynamic graph drawing, reproducibility). Plus GitHub specifications of two table
  formats (Iceberg, Delta) and code of LLAMA and Raphtory.
  A fourth, independent coverage check: the 2025 IEEE Access survey of dynamic graph
  processing (`dossantos-2025-landscape`, read in full); every framework it groups as
  relevant already had a card or a queue row. A fifth: the 2026 TKDE survey
  (`zhang-2026-dynsurvey`, read in full), the most-connected node of the citation graph.
  Of the roughly 65 stores and incremental systems it names, all but five have a card or
  a queue row; the five (Wind-Bell Index, GraphTau, QRelevant, Grapin, GPMA/LPMA) are
  GPU-only or single-edge index structures and bear on no decision (queue.md, last
  section).
- **Plan issues mapped**: m7-05 (temporal windows; segments designed), m9-04 (segments and
  incremental appends), m9-11 (compaction never changes a result); and the dynamic parts
  of m2-01 (container § 13), m2-07/ADR 0008 (dictionary growth), m2-12 (artifact cache),
  m3-01 (multi-run `Source`), m3-29 (non-key provenance fields), m4-06 (hierarchy
  aggregates), m5-02/m5-03 (map identity after an update), m7-04 (views, zone maps).

## 2. The answer in brief

1. **The 0.1 format is close to right for appends**, and its reservations are already in
   code (required bit 0 and kind 6 are refused by readers and never written:
   `crates/everygraph-format/src/container/read.rs:429–436`, `write.rs:182–184`).
2. **One reservation is wrong and must change before 1.0 freezes: the graph identity of a
   segmented file.** eg-container § 6 defines it as BLAKE3 of the manifest's entry
   (`docs/spec/eg-container.md` lines 257–258), and § 13 says 1.0 fixes it (line 640). The manifest lists the runs' section hashes, so every merge or compaction
   changes the identity, and every stored result stops being served — although ADR 0028
   S4 promises that merging never changes a result. The identity must be a function of the
   ordered batches, not of their physical runs (§ 3, R1).
3. **Four more rules cost only text now** and avoid a format break: edge ids assigned once
   and kept across merges, with a width rule for crossing 2^32 (R3); ids never reused
   (R4); two named clocks, batch (version) time and event time (R5); retractions as
   events (R6). Two more are cheap options: an end-time role for interval edges (R7), and
   results that name the results they were derived from (R8).
4. **Storage: immutable compressed runs merged by levels remain the right design**, but
   the earlier report's main argument was overstated. With many threads and a common
   algorithm layer, good dynamic containers are only 1.11–1.44× slower than CSR on average
   (`wheatman-2024-byo`, 64 cores), not 2.4–11× (`su-2025-revisiting`, single-threaded).
   The case rests on space, out-of-core reading, canonical bytes and batch appends — not
   on in-memory speed: in BYO, compressed containers were 1.1–1.23× *slower* than
   uncompressed ones.
5. **Exact incremental maintenance is possible only for a known class**: Z-set aggregates
   (degrees, multiplicities, counts, integer and decimal sums) and monotone results under
   insertions (WCC with min-id labels, BFS levels, SSSP with non-negative weights,
   reachability, exact core numbers). PageRank, Leiden and layout are not exactly
   incremental: their incremental results depend on history and on floating-point order.
   They need a history key or recomputation. The reason to recompute PageRank is the
   determinism contract, not speed: a specialised delta PageRank stayed faster than
   recomputation up to 20% changed edges in Ingress (`gong-2021-ingress`).
6. **Cheap reuse is the better first step than incremental algorithms**: carry a stored
   result forward to the new graph when an exact check proves it unchanged (R2).

## 3. What the core must fix or reserve now

| # | Where | Rule to write | Why (evidence) | Cost |
|---|---|---|---|---|
| R1 | eg-container § 6, § 13 | **Identity of a segmented file = a chain over its batches**: `id_0` = the identity of the base as defined today for an unsegmented file; `id_k = BLAKE3(id_{k−1} ‖ digest_k)`, where `digest_k` is the hash of batch k's run as first written (recorded in the manifest at append and never recomputed). A merge or a compaction never changes the identity. A file whose runs were all merged keeps its manifest and bit 0, so it keeps `id_k`. Counter-argument recorded: today's definition also protects stored results against a faulty merge; R1 moves that protection to A3 and to `verify` checking merged runs byte for byte. | Today's manifest-hash identity changes on every merge, so S4's "merging never changes a result" holds for the bits but every stored result is lost. Iceberg marks compaction `replace` ("without changing table data") and keeps each file's *data* sequence number unchanged on rewrite, apart from the *file* sequence number of the commit that wrote it; Delta names states by contiguous version numbers that checkpoints and log compaction never renumber, and marks data compaction `dataChange = false` (`iceberg-2026-spec`, `delta-2026-protocol`). LSMGraph's own correctness argument during compaction is that the merged file holds the same data as its inputs (`yu-2024-lsmgraph` § 4.3). The chain also tells a reader that a result keyed by `id_j`, j < k, is about a *prefix* of the current graph — the basis of R2. | Text in § 6 and § 13 before 1.0; no code in 0.1 (segments are not written). |
| R2 | eg-container § 6 (results); m2-12; m3-29 | **Carried-forward results**: a stored result may be re-keyed to a later identity when an exact check proves it unchanged; its record then names the identity it was computed on and the check. Checks to list: (a) a window or as-of-T result (today kept for the session only, api-sketch § 2.8), when every appended run has `t_min > T` (manifest only; new nodes then have no event in the window); (b) BFS/SSSP with a parent column, when every appended edge is "safe" (cannot improve its target; `feng-2021-risgraph` § 5), the result extended with unreachable rows for new nodes; (c) WCC with min-id labels, when no appended edge joins two old components, the result extended with labels for new nodes computed from the appended edges alone. | Reuse without incremental algorithms, exact and deterministic. Out-of-order feeds make (a) fail more often (`khan-2024-oooupdates`); (b) passes only for small batches, since 0–13% (up to 50%) of updates change monotone results (`feng-2021-risgraph` Table 4), and RisGraph's own lead over recomputation ends around batches of 2M updates for BFS on Twitter-2010 (§ 6.4); beyond that, continue the monotone computation from the stored result (§ 5). Measure (E2, E3). | A non-key provenance field (m3-29 already adds one); text now, code with m9-04. |
| R3 | eg-columns § 4; ADR 0028 | **Edge ids are assigned once and kept**: in a segmented file the edge id of an event is the run's first edge id plus its position in the batch's input order; merges and compaction copy it; a removed (retracted) event leaves a gap. **Width**: an edge-id column is `u64` in every run of a segmented file, or its width is recorded per run. | Today the edge id is "the index in `edges` of each stored event", `uint32` below 2^32 events and `uint64` from there (`docs/spec/eg-columns.md` lines 259–260) — positional and global, so an append that crosses 2^32 changes the type of the whole column, and a compaction that drops events renumbers them. Iceberg v3 copies `_row_id` on rewrite; Delta separates fresh (positional) from stable ids; LLAMA's ids embed the level (`iceberg-2026-spec`, `delta-2026-protocol`, `macko-2015-llama`). | Text now. |
| R4 | ADR 0003, ADR 0008, graph-semantics § 2.3 | **Node and edge ids are never reused.** A node with no remaining events after retractions keeps its id (a tombstone). | LSMGraph, LiveGraph and RisGraph recycle deleted vertex ids (`yu-2024-lsmgraph` § 5.1); every Everygraph result and map is an array indexed by node id, so a reused id would silently change what an old result describes. | One sentence. |
| R5 | m7-05/m9-04 design note; api-sketch (later) | **Two clocks, named**: *transaction time* = batch (segment) number, *valid time* = the event-time column. "As of batch k" (what the file held after k appends) and "window(None, T)" (events with time ≤ T) are different questions; both are answerable from the manifest (segment number, `t_min`, `t_max`). Their combination is the *audit* query: `window(None, T)` over runs 1…k, what file version k knew about time T (`halawa-2021-bitemporal`). | Bitemporal models keep both (`rost-2021-bitemporal`, `halawa-2021-bitemporal`); HAL stores a write time and a stream time per edge entry (`khan-2024-oooupdates` § 4.2); DBSP's time is the transaction counter (`budiu-2023-dbsp`); late events make the two differ (`khan-2024-oooupdates`). | Words in the design note. |
| R6 | m9-04 (retraction runs) | **A retraction is an event** of its pair with weight −1, naming the edge id it retracts; the semantics a view gives it (event or persistent) is chosen by the view, not by the file. Alternative to compare: a per-run deletion bitmap over event offsets. | Z-sets make maintenance exact under deletions (`budiu-2023-dbsp`); Raphtory implements event and persistent semantics over one log (`steer-2023-raphtory`, `time_semantics/`); Delta uses deletion vectors (`delta-2026-protocol`); pairing a deletion with its insertion is a real problem with late data: when a deletion names only the pair, HAL must guess "the most likely" insertion and re-pair when late updates arrive, and ignores updates older than its garbage-collection horizon, so its state depends on arrival timing (`khan-2024-oooupdates` § 5–6). Naming the edge id removes that ambiguity. | Text; the run flag is already reserved. |
| R7 | graph-semantics § 2.6 (roles) | **Reserve an end-time (or duration) role** beside the time role, for interval edges; a window keeps an interval edge that overlaps it; time buckets and rolling windows are half-open. | Contact sequences and interval graphs are the two standard models (`holme-2012-temporal` § II); temporal paths use a traversal time (`wu-2014-temporalpaths` § 2); TVG has presence and latency (`casteigts-2012-tvg`). The single window stays closed at both ends (approved decision). | Text; no 0.1 code. |
| R8 | eg-container § 6 (provenance `inputs`) | **A derived result names its input results** (layout ← hierarchy ← Leiden) by key and section hash, so that invalidation and carry-forward can walk the chain. | Tegra keeps computation state in the versioned store by snapshot (`iyer-2021-tegra`); dependency-driven systems need the chain (`mariappan-2019-graphbolt`). | Text: the record's `inputs` list already holds names and digests. |
| — | egmap | **No reservation needed.** A stable region key array and an `anchor` metadata key can be added in a minor version: readers ignore unknown arrays and keys (egmap § 5.1, § 8). Pass to r4. | Region ids are positional today (egmap § 3.2), so they change when sizes change (`hu-2014-dynamicmaps`). | None now. |

**Read depth behind each rule** (full = whole paper read; spec-full = every section of
the specification on versions, identity, lineage and deletes):
R1 — LSMGraph full, Iceberg and Delta spec-full; R2 — RisGraph full, KickStarter full,
Khan et al. full; R3 — Iceberg and Delta spec-full, LLAMA full (paper and code); R4 — LSMGraph full,
Graphsurge full (views must keep node ids, § 3.2); R5 — DBSP full, Khan et al. full,
Halawa & Ripeanu full, Rost et al. partial; R6 — DBSP full, Raphtory full, Khan et al.
full, Delta spec-full; R7 — **partial only** (Holme & Saramäki § II, Wu et al. § 2,
Casteigts et al.), plus Chronos full (its activity records carry a validity interval);
R7 is a cheap option, not a must, so the partial reads do not block it; R8 — GraphBolt
full, Tegra **partial** (§ 1–3). No full read contradicted a rule; three made one
narrower or more precise (R2's batch limit, R6's edge id, R5's audit query).

Rules already right, confirmed by this review: required bit 0 and kind 6 (a 1.0 reader
must refuse a file it would read as an older graph); `seg/` names; the sparse-index flag
(LSMGraph stores `⟨src, offset⟩` per segment, `yu-2024-lsmgraph` § 4.2.1); byte-identical
merges A3 (a canonical, strongly history-independent encoding, `naor-2001-antipersistence`);
no appends to float pair sums S1 (exact maintenance needs a group, `budiu-2023-dbsp`);
the layered dictionary S5; per-run `t_min`/`t_max`.

## 4. Storage for a graph that grows by batches

- **Design**: a base run and segment runs, each in the D4 compressed format with the sparse
  index; leveled merging with size ratio T ≈ 10 and at most about 5 levels
  (`yu-2024-lsmgraph`; leveling gave analytics "comparable to static ChunkGraph" in
  `huang-2025-bach`, while tiering suits writes). With T = 10 the last two levels hold
  about 99% of the edges, so most lists live in one or two runs.
- **The merge policy is four written rules** (trigger, layout, granularity, which run to
  move: `sarkar-2021-lsmcompaction`), all deterministic functions of the manifest, so two
  users with the same batches get the same physical file.
- **Read cost, corrected.** Single-threaded, CSR was 2.4–11.0× faster and 3.3–10.8× smaller
  than five dynamic stores (`su-2025-revisiting`, Tables 5 and 9). In parallel, through
  one algorithm layer, dynamic containers were 1.11–1.44× slower than CSR; compression
  halves space but costs 1.1–1.23× time in memory (`wheatman-2024-byo`, Table 5 and
  § 6.5; 1 TiB host, so nothing was out of core). Sortledton's own and a third party's
  measurement differ by more than 2× (`fuchs-2022-sortledton`). Do not quote one of these
  without the other.
- **Reads over several runs, out of core.** The one published measurement: in LLAMA, on
  an SSD with Twitter-2010 out of memory, PageRank slowed about 1.2% per snapshot over
  the first 11 snapshots and 0.08% per snapshot after; BFS 1.8%, then 0.25%
  (`macko-2015-llama` §V-C, Fig. 4; one system, one graph, uncompressed lists). What grew
  was space: a dense node index per version took the store from about 12 GB to 187 GB at
  201 versions. So a few runs cost little time; the per-version index is what to avoid.
  Everygraph keeps a sparse index per run, not a dense one per version.
- **What Everygraph has that the field does not**: a compressed canonical run format
  (23.2 bits per entry on Friendster against 34.7 for PaC-trees and 45 for Aspen,
  `dhulipala-2022-pactrees` Table 4, arithmetic in the card) inside one crash-safe file
  with readable older commits. Per-edge versions and in-place containers buy transactions
  and single-edge latency, which Everygraph does not sell.
- **Late reads that confirm the run design** (2026-11-30). Bubble builds sorted segments
  from L2-sized sorts and merges them when Σ Lᵢ / max Lᵢ ≥ α; with α = 2 both the run count
  and the rewrites per edge are at most log₂(N/L), and its packed runs used 55–66% of
  LSGraph's memory even with both endpoints stored (`deng-2025-bubble` §3.3.3, Table 2;
  insert-only, in memory, 80 threads). This is a second derivation of the merge bound for
  m9-11, beside the leveling rule. Spruce, the most space-saving in-place store, is
  1.0–3.0× slower than a static CSR on its own BFS/PR/SSSP/WCC runs (`shi-2024-spruce`
  Table 3), inside the BYO band. Bw-Graph packs pages by a KaMinPar + Gorder partition
  instead of by id and cut CDLP 8.8× on one graph (`wang-2026-bwgraph` Fig. 17c): a merge
  must keep the run's node order, so that a build-time locality reorder survives merges.
  MBFGraph's per-block Bloom filters are for unsorted edge files; sorted runs with a
  sparse index already skip blocks exactly (`liu-2023-mbfgraph`).

## 5. Results after an append: reuse, update, or recompute

| Result kind | After an append | Exact? | State needed | Source |
|---|---|---|---|---|
| Degrees, multiplicities, event counts, integer/decimal pair sums, column statistics | Update from the new run | yes (Z-set aggregates) | none | `budiu-2023-dbsp`; ADR 0028 S1–S2 |
| WCC (min-id labels), reachability, BFS levels, SSSP (w ≥ 0) | Continue from the stored result | yes; unique fixed point | none (insertions); a parent column for deletions | `vora-2017-kickstarter` § 1–2; `feng-2021-risgraph` |
| SCC | Recompute (0.1); after appends only, an update merges components on the stored condensation | yes; SCCs are unique | the condensation and topological ranks | `fan-2017-doable` (TODS 2022 § 5.3: relatively bounded, O(\|AFF\|(\|ΔG\| + log \|AFF\|)); unbounded for any locally persistent algorithm) |
| Core numbers | Exact sequential insertion per edge, or recompute for large appends | yes | none | `sariyuce-2013-streamingkcore` § 3–4; PLDS is approximate (`liu-2022-batchkcore`) |
| PageRank (and other float iterations) | Recompute; a delta update is a different, history-keyed result | no (tolerance only) | per-iteration aggregates (≥ 2× the graph in GraphBolt) or O(\|V\|) mass and residual (flow-based delta PageRank, insertions and deletions) | `mariappan-2019-graphbolt`, `mariappan-2021-dzig`, `gong-2021-ingress`, `sahu-2024-dfpagerank`, `vaziri-2021-memoryfootprint`, `sallinen-2023-realtimepagerank` (tracking cost ≤ 1.63× one recomputation, Table 4) |
| Leiden partition and hierarchy | Recompute; incremental Leiden is research and history-keyed | no (path-dependent) | full hierarchy with exact integer aggregates (m4-06) | `sahu-2024-heuristicleiden` (84%→44% match after delete-reinsert), `zarayeneh-2021-deltascreening` (order inside a batch changes Q), `bokov-2025-ldleiden` (0.38% Q spread over threads), `lin-2026-hitleiden` |
| Map (hierarchy layout, tiles) | Anchored update or rebuild; a function of (graph, previous map) | no | the previous map file | `hu-2014-dynamicmaps`, `mashima-2011-dynamicmaps`, `sondag-2018-stabletreemaps`, `vernier-2020-timetreemaps` |

Rules that follow:
- **Capability sheet field** (QUESTIONS.md, "a capability sheet per algorithm"): "after an
  append: update | continue | carry forward if check passes | recompute", and "equal to
  from-scratch: exact | to tolerance | no", plus the guarantee class of the update:
  "bounded | relatively bounded | localizable | none" (`fan-2017-doable`: reachability
  is bounded under insertions only; SCC is unbounded even under one insertion, but
  relatively bounded by merging on the condensation, TODS 2022 § 5.3). Ingress
  shows the right memo level is a property of the algorithm, from O(1) extra state for
  delta PageRank to O(rounds × |E|), chosen from checkable conditions
  (`gong-2021-ingress` § 3–5).
- **History keys.** A result that is not exactly incremental, when updated incrementally,
  is keyed by base identity + ordered batch list (the R1 chain gives this for free) and is
  never served for a plain deterministic request. The order inside a batch is the run's
  storage order (`zarayeneh-2021-deltascreening`).
- **Planner rule.** Prefer incremental for monotone kernels and small differences; a
  large append is better recomputed (8.74× in `chen-2024-mergegraph` § 1; RisGraph's lead
  ends near 2M updates for BFS on Twitter-2010, `feng-2021-risgraph` § 6.4). For PageRank,
  the speed evidence is mixed — generic differential computation lost to recomputation on
  large differences (`sahu-2021-graphsurge` § 5, Table 2), a specialised delta PageRank
  won up to 20% changes (`gong-2021-ingress` § 6.3) — so the rule "recompute PageRank"
  rests on the determinism contract. The one third-party comparison read: on a single
  10% batch, half deletions, Aspen recomputing BFS on a snapshot took 8.9 s and 11.4 GB on
  Twitter-2010, against 34.5–41.3 s and 17.3–25.3 GB for dependency-based incremental
  systems, whose deletions dominated their update time (`dossantos-2025-landscape`
  Tables 4–5; one algorithm, one batch). The choice can be a fitted cost model rather than a
  threshold: Graphsurge fits two linear models (time from scratch against view size,
  differential time against difference size) at run time and picks the cheaper one per
  view (§ 5), which is the owner's "cost model that chooses".
- **Do not pay for retractions before they exist.** Keeping parents ready for deletions
  cost KickStarter 13% on an insert-only stream (`vora-2017-kickstarter` § 4.6); with
  appends only, continuing a monotone result needs no extra state (§ 3.1).
- **Budget.** Incremental state, if ever kept, is an optional cache sized to the budget
  and owned by the memory arbiter (r1/r11): missing state costs recomputation, never
  failure (`vaziri-2021-memoryfootprint`: 20% of the state saves 35–70% of the
  footprint).

## 6. Time: windows, as-of, many time points, paths

- **0.1 semantics are standard.** Pairs with their events = a contact sequence
  (`holme-2012-temporal`); a window keeps the events inside it and the nodes that still
  have an edge = the link-stream view (`latapy-2018-streamgraphs`); (time, input order)
  for ties = Raphtory's `EventTime(timestamp, event_id)` (`steer-2023-raphtory`).
- **One time-sorted event permutation serves four later features**: as-of sweeps of
  monotone kernels (m7-05 C5; `afarin-2023-commongraph`, whose main gain — turning
  deletions into additions — is already free for append-only data, where snapshots are
  nested prefixes), time-respecting paths
  (`wu-2014-temporalpaths`, one pass, O(n) memory for earliest arrival), rolling windows of
  monotone results by forward and backward union-find per chunk, with no deletions
  (`zhang-2024-slidingcc`), and per-node histories (`khurana-2016-hgs`). Specify it once,
  as a derived artifact.
- **Many windows**: per-run partial results computed at append time and merged per window
  (`chen-2024-mergegraph`: 11.30× on average); k time points of PageRank by batched state
  (`han-2014-chronos`, `then-2017-sams`), with the batch width chosen from the budget — a
  smooth trade, not a cliff. Exactness per instance (each time point keeps its own
  canonical reduction order) is Everygraph's requirement; Chronos does not discuss it.
  Chronos also shows the width has an optimum on the time side: with incremental starts,
  too wide a batch repeats work (§ 6.1, Fig. 6). A precheck: values equal on the first and last snapshot are fixed for all
  (`afarin-2025-stablevalues`, monotone path queries only).
- **Selective time index**: per-block min/max of time first (m7-04); a per-vertex time
  index only where a cost model says it pays (`trindade-2024-kairos`).

## 7. Maps after an update

The recipe (match regions by overlap with a fixed tie-break, inherit identity and
colour, align positions, move only above a margin, rebuild on a schedule or when quality
falls, show the change) is unchanged from the earlier report and now has its primary
sources carded. Two cautions: the user evidence is from graphs of about 100 nodes or fewer
(`yoghourdjian-2018-limits`, `archambault-2014-dynamicgd`), so claims at map scale are
extrapolations; and nothing in `.eg` or `.egmap` must change now (§ 3, last row).

## 8. The owner's questions that apply

- **Avoid useless work.** R2's carry-forward checks skip recomputation when it is provably
  allowed; per-run partials and the time permutation skip rescans. *Evidence*: RisGraph
  § 5, MergeGraph § 1, CommonGraph.
- **Use the budget smoothly.** Batched time points choose their width from the budget;
  as-of views are masked or materialized (m7-04) as the budget allows
  (`khurana-2013-deltagraph` materializes parts of its hierarchy at run time); incremental
  state is a budgeted cache (`vaziri-2021-memoryfootprint`); the in-memory level of an LSM
  is sized from what is left (`huang-2025-bach`).
- **Guarantees (determinism).** S4 holds if R1 and A3 hold and per-node reductions follow
  canonical merged order (m9-11). Incremental float results cannot meet the default
  contract; they are labelled variants or not offered.
- **Decisions before 0.1 to avoid rework.** R1 (must), R3 and R4 (should), R5–R8 (text).
- **Architecture.** Extension points worth copying: one internal trait per time semantics
  (Raphtory `time_semantics/`); a container layer behind the algorithms costs about
  1.05× and one indirection per list about 1.07×, but a reduced API without early exit
  and parallel per-list maps costs 1.16× on average and up to 3.1× (`wheatman-2024-byo`
  Table 4, § 6.4–6.5): evidence that a multi-run `Source` behind edge-map (m3-01, m9-11)
  is the right boundary *if* it keeps those two operations; the merge policy as four separate primitives
  (`sarkar-2021-lsmcompaction`).
- **Is Everygraph competitive?** For appends, the plan is at or ahead of the field on
  format discipline (one file, canonical runs, crash-safe commits) and on the promise of
  S4, which no system read makes. It is behind on everything incremental, by design.

## 8a. What this means for the plan (proposals for the plan rewrite, not decisions)

- **Before 1.0 of `.eg` (with m2-01's spec, or a small spec issue):** R1 (identity chain)
  must change § 6 and § 13; R3 and R4 should be written into eg-columns § 4, ADR 0003 and
  ADR 0008. Text only; no code in 0.1.
- **m7-05 (0.1 scope unchanged).** Its design note gains: the two clocks (R5), the
  end-time role and half-open buckets (R7), event vs persistent semantics, the one
  time-sorted permutation shared by as-of sweeps, temporal paths, rolling windows and node
  histories (§ 6), and per-run partial results for many windows.
- **m9-11 before m9-04: keep.** Add: merges chosen by a deterministic policy (four
  primitives), A3 tested as "any merge order gives the same bytes", and R1's identity
  invariance under merge as a test.
- **m9-04 (XL) is three issues of different risk:** (a) segments, manifest layout, leveled
  merge, layered dictionary, multi-run `Source` (format and engine, risk high); (b) result
  maintenance after an append: Z-set aggregates, continuation of monotone results,
  carry-forward checks R2, the capability-sheet field (engine, risk medium); (c) research
  only: incremental Leiden and anchored map updates, each allowed to close with "not
  worth it". Retractions stay reserved (R6) and out of all three.
- **Graphalytics and 0.1** are unaffected: nothing here is needed for 0.1 except text.

## 9. Corrections to earlier material

- `docs/research/sota-dynamic.md` § 0.3 A3 says PaC-trees "chose deterministic chunking
  for the same reason" as A3. PaC-trees claim a deterministic *space bound*, not a layout
  independent of history (`dhulipala-2022-pactrees`). A3 stands on Everygraph's own
  encoder.
- `sota-dynamic.md` § 2.1 bases "keep the read path static" on Su et al. alone; BYO's
  parallel measurement shows a 1.1–1.4× gap. The conclusion holds for other reasons (§ 4).
- LSMGraph's paper gives two different speed-ups for the same comparison (36.12× and
  50.56× over LiveGraph; 8.07× and 11.60× over RocksDB, introduction vs § 5.2).
- Confirmed at their tables: DF/heuristic/LD-Leiden, delta-screening, Hu et al., Aspen,
  PaC-trees, CommonGraph, Chronos numbers quoted in `sota-dynamic.md`.
- **Corrections from the full reads of 2026-11-30** (this file's own earlier text):
  - "A small container API costs 1.16×" was too loose: 1.16× is a *reduced* API on top
    of CSR (no early exit, no parallel per-list map), worst case 3.1×; the layer itself
    costs about 1.05× (`wheatman-2024-byo` Table 4, § 6.4). § 8 corrected.
  - "Compression halves space" omitted that compression cost 1.1–1.23× time in memory in
    the same study (`wheatman-2024-byo` § 6.5). § 2 and § 4 corrected.
  - "Recompute PageRank unless views are very similar" cited Graphsurge § 6; the table is
    in § 5, and it measures generic differential computation. Ingress's specialised delta
    PageRank beat recomputation up to 20% changes, so the rule now rests on determinism
    (§ 5).
  - "k time points … exact per instance (Chronos)" attributed Everygraph's requirement to
    Chronos, which does not discuss exactness (§ 6 corrected).
  - CommonGraph's headline gain comes from deletions; for append-only data it is free,
    so its weight in § 6 is lower than the earlier text implied.
  - No full read contradicted R1–R8.
- **Corrections from the late papers of 2026-11-30.**
  - `missing.md` and `queue.md` listed "Real-Time PageRank on Dynamic Graphs" (HPDC 2023,
    10.1145/3588195.3593004) as the published version of Sahu's DF PageRank. It is a
    different paper by Sallinen, Luo and Ripeanu (`sallinen-2023-realtimepagerank`);
    `sahu-2024-dfpagerank` is corrected.
  - `queue.md` gave Bubble's venue as ICS 2025; it is SC 2025.
  - § 5's SCC rule "recompute is the safe default" stays for 0.1, but it is not the only
    exact option: with appends only, merging on the condensation is exact and relatively
    bounded (`fan-2017-doable`, TODS § 5.3). The incremental algorithms there were 37×
    (SCC) to 393× faster than batch on unit updates and 1.7–11.6× at 5–20% changes,
    single-threaded.
  - Sallinen et al. report that the PageRank of GraphLab, GraphChi, Galois, TOTEM,
    HavoqGT, GraphOne and GraphBolt mishandled sinks in directed graphs (§ 2.2, citing
    their earlier work). Everygraph's PageRank oracle should include sinks and a vertex
    that becomes a sink (proposal for r7-trust / m3-16).

## 10. Experiments proposed (none run)

| # | Question | Smallest test | Cost |
|---|---|---|---|
| E1 | Do reads over k runs stay close to one run? (m9-04, m9-11) | lj and orkut with a random time per edge; base 90% + ten 1% runs (prior: LLAMA lost 1–2% per run for the first ten, `macko-2015-llama`); PageRank iteration and BFS on 1, 2, 4, 11 runs vs compacted, 16 threads; plus the hash of results on split vs merged at 1 and 32 threads | a lab prototype of a multi-run source (estimate: 2–3 days of work); minutes of machine time per graph (estimate) |
| E2 | How often does a real feed defeat the `t_min > T` carry-forward check? (R2a) | replay a SNAP temporal graph (sx-stackoverflow) in daily batches; count, for windows ending at past days, the batches that have events at or before T | a script over a CSV (estimate: under an hour); no engine code |
| E3 | Safe-update rate for BFS/WCC carry-forward (R2b, R2c) | same replay; per batch, the fraction of edges that are safe for a fixed BFS source and for WCC | a Python script with union-find and stored distances (estimate: a few hours) |
| E4 | One time permutation for four features | measure its size (4 or 8 bytes per event) and build time on the m8-06 blockchain sample | part of #240's temporal build; hours |
| E5 | Exactness of the as-of sweep | WCC component count at 100 time points, one sweep vs 100 `window(None, t)` runs, compare counts | from m7-05; after views exist |

## 11. Open doubts, saturation and the frontier

- **Read depth.** 20 cards read in full (§ 1, § 3 "Read depth behind each rule"); 62 in
  part. The partial reads behind a rule are R7's (Holme & Saramäki, Wu et al., Casteigts
  et al.) and R8's Tegra; both rules are cheap text options, so this does not block them.
  The Leiden, map and dynamic-drawing cards (§ 5 rows 5–6, § 7) are partial; their
  takeaways ("recompute", "anchored update or rebuild") are conservative defaults and
  would not change with a full read of the speed numbers.
- **Missing** (`missing.md`; 5 found by the owner in the continuation round, 2 more in
  the late-papers round): top three now — Postmortem PageRank on temporal graphs
  (PageRank at many time points), Naiad (OpenAlex lists an ACM open-access URL that
  blocks scripts), TeGraph. LLAMA's paper, the 2025 IEEE Access survey and the 2026 TKDE
  survey arrived in the owner's downloads on 2026-11-30 and are read in full, with
  Bubble, Bw-Graph, Spruce, MBFGraph, Sallinen et al. and the TODS version of Fan et al.
- **Saturation: reached for the decision-relevant questions.** PROTOCOL's rule needs two
  passes of different query families and a snowball from the most relevant works that
  find nothing new that matters. Done: pass 1 (Semantic Scholar graph), pass 2 (Crossref,
  adjacent communities), pass 3 (OpenAlex graph seeded with LSMGraph, GraphBolt, RisGraph
  and the other core works): pass 3 added 106 new candidates and none changed a rule; the
  five found papers confirmed R5 and the capability-sheet field and changed no rule.
  The late round (seven papers, 2026-11-30) closed the coverage check against the 2026
  TKDE survey with no new decision-relevant system, and refined two rows of § 5 (SCC,
  PageRank state); no rule changed.
  The twelve full reads made three rules more precise and corrected five sentences of
  this file (§ 9), but overturned nothing.
- **Unexpanded frontier, recorded as such**: about 125 `pending` rows in `queue.md`
  (temporal graph management systems, time-versioned property-graph stores, dynamic
  connectivity studies, LSM-Subgraph); the 3 `accepted: to read` rows (Rossetti &
  Cazabet's survey of dynamic community discovery, arXiv 1707.03186; shared arrangements;
  Fan et al. 2021 "Incrementalizing graph algorithms", found);
  STINGER, PCSR/PPMA; dynamic circle-packing or nested-disc layouts (none found).
- **Anti-echo checks** (rerun in this round): seeds span project-specific (LSMGraph,
  Aspen), seminal (Holme & Saramäki, Wu et al., differential dataflow) and recent (2026)
  works; adjacent communities searched (table formats, history independence, IVM,
  sliding-window aggregation, temporal databases, bitemporal modelling); the OpenAlex pass
  is an independent index from the Semantic Scholar pass and found the same core set (294
  of 400 overlap). Negative and contrastive evidence is kept: BYO against Su; compression
  slower in memory (BYO); Sortledton's self-measurement against a third party; LSMGraph's
  inconsistent speed-ups and its missing comparison with a static CSR; Graphsurge losing
  13.5× to GraphBolt on PageRank; Tornado's wrong results (Ingress § 6.1); Fan et al.'s
  impossibility results. Group concentration: the Vora/UCR line (KickStarter, GraphBolt,
  DZiG, CommonGraph, stable values) and the Northeastern/Alibaba line (LSMGraph, Ingress)
  each hold several cards; their claims were checked against third parties where one
  exists (RisGraph and Ingress against KickStarter and GraphBolt).
