# Review of 2026-12: coherence pass (second reader)

This file is the second reading that the review protocol's coverage criterion 3 asks for, for all
twelve areas at once. It was written on 2026-11-30 from `origin/main` at 8c2e8cdd by one
reader who wrote none of the areas. Nothing here is a decision (the review protocol, "Not a
decision document").

**What "checked" means here.** For each takeaway I read the card or the synthesis row,
then opened the cited place myself: the PDF under `/home/tux/graphlab/papers/` (text
layer, by `pdftotext` and search), the code of the other project under
`/home/tux/graphlab/scratch/competitors/`, our code and specifications on `origin/main`,
or the raw summary of an experiment. No experiment was run again (an experiment agent
held the machine). The verdicts are:
- **confirmed**: the cited place says what the takeaway says;
- **corrected**: it does not, or the takeaway is wider than its evidence; the note says how;
- **not re-read**: I did not open the primary source, and the note says why. This is not
  a doubt about the takeaway. It means criterion 3 is not met for that row.

## 1. Summary

- 47 takeaways were looked at. 34 are confirmed at the place they cite, 4 are corrected,
  8 were not re-read, and 1 has no source to check. No takeaway was found false at its
  source. The four corrections are about scope or a later experiment, not about wrong
  numbers. Three of the 34 are our own experiments, read at their write-ups and not run
  again.
- **The most important correction: "direct reads first" (r1 T2, r11 T13, option O0) is
  proven for one case only.** That case is `PageRank` on Friendster on this host's NVMe,
  a kernel bound by compute. For a kernel bound by the drive, a direct stream reads
  every byte again in every run. E2 measured components at 3.40× of in RAM with direct
  reads. The audit reads the official buffered row as 2.1× (`audit/claims.md` P2b:
  repeated runs in one process, page cache partly warm; I did not open the result file). So O0 without O1 can make repeated streamed components slower than
  today. O0 must be chosen per kernel by f*, or land together with a resident set for
  kernels with f* > 0.
- **Six known conflicts are resolved** (§ 3): streamed WCC reads; the cost of
  deterministic Leiden; the eviction order; the resident set for frontier kernels; the
  m9-07 verdict; O1a against O1b. Three syntheses still carried the old side of a conflict
  in one place; those lines are corrected (§ 9).
- **Five new conflicts** were found (§ 3.7–3.11). The two that touch a format freeze are:
  `.egmap` F2 (node ids in hierarchy order) against r9 R4 (ids never change); and r5's
  flat index (12 B per node) against the 1 GiB segment rule, which it meets at
  89 million nodes.
- **Generality (§ 4) is the weakest side of the review.** Almost every measured ratio
  comes from four social graphs and one machine (16 cores, one socket, one fast NVMe,
  Linux). Mechanisms and counts are general; the constants are not. Nothing was measured
  on a web graph, on a slow drive, on a NUMA machine, on macOS or Windows, or above 2^27
  nodes.
- **Coverage:** every area is covered enough for the decisions that 0.1 needs, with named
  exceptions (§ 7). Five areas did not declare saturation (r2, r3, r6, r10, r11). Four
  open issues have no area (#332, #122, #257, #115).

## 2. Verification table

"Gen." is the generality mark of § 4: **M** = a mechanism, a count or a code fact that
holds for any graph and machine; **S** = a constant or ratio measured on few graphs or on
this host only.

### 2.1 The planner and the use of the budget

| # | Takeaway | Area | Primary source opened | Verdict | Gen. | Note |
|---|---|---|---|---|---|---|
| 1 | The streamed `PageRank` gap comes from buffered reads; direct reads give 1.08× against 1.40× | r1 T1–T2, r11 T1, T13 | `r1-ooc/experiments/p1-p3/summary.txt` (18 runs, one hash) | confirmed for this case; **scope corrected** | S | Exploratory, load 8.6–17 during the rounds. P1, P2 and E2 together give 1.07–1.11×: carry the range, not 1.08. One kernel, one graph, one drive, Linux, a cgroup at the budget. See § 1 for the drive-bound case |
| 2 | No product code opens the streamed data with direct reads; #46's tick is false | r1 T3 | `rg open_direct crates` on 8c2e8cdd | confirmed | M | Only `io/file.rs` (definition) and three `examples/` call it |
| 3 | `PageRank` reads 11.005 data parts for 10 iterations; the model counts iterations + 2 and 2 passes for components | r1 T4, r11 E3 | `summary.txt` (`kread_parts`); `planner/cost.rs` l. 545, 554 | confirmed | M | Two model errors, independent of calibration |
| 4 | Resident fraction: f* = 0 for `PageRank` here; components fall from 3.40× to 1.44× with a smooth knee | r1 T5, r11 T3 | `r11-architecture/experiments/e2.md` § 2–4 | confirmed (file read, not run again) | S | The formula is general. C, B and k are this host's. One graph. For a one-pass kernel the prefix pays only over repeated runs |
| 5 | O1's form is O1a (copy into the window) | r11 § 2.4, § 5 | `e2.md` § 4–5 | **corrected** | S | E2: a copied resident byte costs 0.66 core-s per GB; O1a at F = 1 is 1.15× of in RAM. The form is open again. Synthesis corrected (§ 9) |
| 6 | The eviction order must follow the phase's cost; "clean first" is best with one query and worst with four | r1 T6, r11 T16 | Kuiper et al., ICDE 2024, § VII (PDF p. 8): 69.8 / 72.1 / 66.8 s with one connection, 216.4 / 135.9 / 293.5 s with four | confirmed (numbers); the rule is an inference | M | The "worst" case is four concurrent queries. Everygraph runs one plan, which is nearer the one-connection case, where clean-first won by 4%. DuckDB's code today still orders its queues by buffer type (`buffer_pool.cpp` l. 303, 421: persistent blocks first). The safe part is narrower: never evict clean data that the running phase reads again |
| 7 | Divide the budget at plan time by a cost over holders | r11 T4 | — | not re-read | M | Kuiper's thesis Ch. 5 is long and was read in full by r11. The evidence is relational joins; the transfer to graph holders is r11's inference, and it says so |
| 8 | The time model is off 4–7.8× out of sample; no plan choice by seconds yet | r11 T2, E3 | `e3.md` § 6; `cost.rs` | confirmed (file read) | S | Three graphs cannot fit an L3 term. This blocks r11 T11 and T17 (§ 3.9) |
| 9 | Planner estimates are monotone in the budget; cliffs of the estimate on twitter-sym | r7 T3, E4a | `r7-trust/experiments/e4a.md` § 3 | confirmed (file read) | S | Swept over budgets with this host's machine facts only |
| 10 | Gem's bound-based pruning is point-to-point only; drop it from #46 | r1 T10 | Gem, PDF § 1 and § 2.1 (UB(src → dest), "point-to-point queries") | confirmed | M | |
| 11 | Which records to keep resident for frontier kernels is disputed | r1 T11 | Basc, ATC 2019, § 5.1 (HighD, LowD, GVS); ChunkGraph TOS § 3 ("mini vertices", threshold 2) | confirmed | M | Basc adds: low-degree selection "generally is a sound choice". IOE-Order and ACGraph were not opened |
| 12 | `mmap` under eviction is 2–20× below direct reads | r1 T7 | Crotty et al., CIDR 2022, § 4.2 | confirmed | S | 20× is with 10 SSDs; about 2× with one |
| 13 | Graph systems size memory at plan time | r1 T14 | — | not re-read | M | Supports only; no decision rests on it alone |

### 2.2 Leiden: I/O and the cost of determinism

| # | Takeaway | Area | Primary source opened | Verdict | Gen. | Note |
|---|---|---|---|---|---|---|
| 14 | Per-node refinement draws cause about 70% of the deterministic level-0 bytes | r3 T1 | ADR 0029 l. 245 (85.7 GB, 302 GB); `community/src/level.rs` l. 89, 584 | confirmed | S | (302 − 85.7) / 302 = 72%. One graph, one budget, one cache size; the model fits two points |
| 15 | Like for like, deterministic clustering costs 1.16–1.24×, with more sub-rounds than ours | r3 T14, r7 T4 | DetJet (arXiv 2025) § 6 and § 7.2: "16%, respectively 24% slower"; § 7.5: DetJet 15% slower than Default; Gottesbüren et al. 2022 § 4.4 (16, 3, 5 sub-rounds) and § 4.6 (158 of 564, never more than 2×) | confirmed | S | "About 200 sub-rounds" is r3's arithmetic from "100 initial sub-rounds, then doubling to 1%"; the paper gives no count. The clustering is hypergraph coarsening with weight limits, not Leiden: the transfer is an inference |
| 16 | Our deterministic Leiden costs 2.4–3.0× at 16 threads and 0.95–1.24× at one; fewer sub-rounds cost 1.4–2.3× more work | r3 § 2.5, r7 § 2.2 | `9f0476a5d069:lab/m1-04-det-leiden-scaling/README.md` l. 5, 63, 98 | confirmed | S | lj and orkut, exploratory, loaded machine |
| 17 | Deterministic parallel Leiden exists outside Everygraph | r3 T11, r6 T12 | `clust-libreville-rs` README l. 26 and `docs/design.md` l. 11–19; MAGE `leiden.cpp` l. 65, 268 | confirmed | M | In RAM, no budget |
| 18 | Option B (block-sequential sub-rounds) reads about one store per sweep and keeps quality | r3 T2 | none exists | not verifiable | — | A construction with analogies. Only E1 can support it |

### 2.3 `.egmap`, `.eg` identity and ids

| # | Takeaway | Area | Primary source opened | Verdict | Gen. | Note |
|---|---|---|---|---|---|---|
| 19 | F1: readers refuse unknown element codes, against the specification | r4 F1 | `map/src/egmap/sections.rs` l. 43–51, 240–241; `tools/egmap.py` l. 355; `docs/spec/egmap.md` l. 453–454 | confirmed | M | A real mismatch of code and specification |
| 20 | Tiles need no edge pass | r4 § 1.2 | `docs/spec/egmap.md` § 3.7 l. 329 | confirmed | M | |
| 21 | F2–F14 as a freeze list | r4 § 2 | — | not re-read, except F2, F7, F10 | M | F2 conflicts with r9 R4 (§ 3.7); F10 depends on r10 M1 (§ 3.8) |
| 22 | The identity of a segmented file changes on every merge | r9 R1 | `docs/spec/eg-container.md` l. 257–262, 638–641; ADR 0028 l. 85 (S4) | confirmed | M | S4 is about result bits, so the specification does not contradict itself; the effect is that stored results stop being served |
| 23 | Edge ids are positional and change width at 2^32 events | r9 R3 | `docs/spec/eg-columns.md` l. 258–260 | confirmed | M | |
| 24 | ADR 0003 says the id type is a type parameter; the code has `NodeId(u32)` | r8 L10 | `docs/adr/0003-dense-u32-ids.md` l. 32; `core/src/ids.rs` l. 27 | confirmed | M | |
| 25 | Nothing runs above 2^27 nodes | r8 L1 | `kernels/src/run.rs` l. 379; `core/src/seg_vec.rs` l. 18 | confirmed | M | r8 cites `seg_vec/mod.rs`; the file has moved. The cost of the remedy is not measured (E1) |
| 26 | LadybugDB accepts Arrow CSR only as UINT64 | r6 T1 | `ladybug/src/storage/table/arrow_rel_table.cpp` l. 158–172 | confirmed | M | |
| 27 | Zero-copy external CSR only for `u32` targets | r5 T3 | — | not re-read | M | `source.rs` l. 258–290 not opened |

### 2.4 Oracle, tests and measurement

| # | Takeaway | Area | Primary source opened | Verdict | Gen. | Note |
|---|---|---|---|---|---|---|
| 28 | The oracle cannot hold a zero weight although the semantics allow it; its invariants accept ten wrong outputs | r7 T2, E3 | `everygraph-oracle/src/graph.rs` l. 111; `docs/spec/graph-semantics.md` l. 341; `e3.md` § 2 | confirmed (code); E3's table read, not run again | M | |
| 29 | The regression gate's δ gives about 50% false alarms | r7 T1, E5 | `bench/src/harness/compare.rs` l. 219; `e5.md` § 3 (192 of 408) | confirmed (code); the 47% read, not recomputed | S | The cause is general; the rate is from three runs on this host |
| 30 | Fuzzing has no hang bound; release builds do not check overflow | r7 T5 | `tools/fuzz.sh` (no `-timeout`); `Cargo.toml` (no `overflow-checks`) | confirmed | M | |
| 31 | The public KADABRA sampler picks predecessors with a constant weight | r2 T16 | `kadabra-orig/src/Sp_sampler.cpp` l. 182 (`cur_pred += n_paths[v]`) | confirmed | M | SILVAN and NetworKit were not opened |

### 2.5 Kernels and storage

| # | Takeaway | Area | Primary source opened | Verdict | Gen. | Note |
|---|---|---|---|---|---|---|
| 32 | GAP's bottom-up step gives the smallest parent; only top-down races | r2 T5 | `gapbs/src/bfs.cc` l. 46–89 | confirmed | M | Our 4.3–5.4× gap is orkut on this host (S) |
| 33 | GPOP gathers each destination in ascending source order | r2 T1 | `gpop/include/gas.h` l. 386–411; `partition.h` l. 182–199; `pr/pr.cpp` l. 12 | confirmed | M | Holds in the `DENSE` build only, which `PageRank` uses. Bit-identity with our four lanes is a design inference, not tested |
| 34 | Toggle Tree's k-core is about 2× faster than Liu's code | r2 T6 | Toggle Tree (arXiv 2611.33738) Table 4 | **corrected** | S | orkut 0.265 against 0.435 s is confirmed. On the two graphs nearest ours the gain is 1.18× (Friendster, 2.67 against 3.14 s) and 1.33× (Twitter). Four sockets, 192 hyper-threads, a preprint five days old. Synthesis corrected (§ 9) |
| 35 | Sampled components read once on symmetric lists and twice on directed out-lists | r2 T8, C17 | `kernels/src/run.rs` l. 824–827; `r2-kernels/experiments/c17.md` § 2 | confirmed | M / S | The byte counts are a mechanism. The speed rule rests on two graphs that each have one giant component (§ 4) |
| 36 | `neighbors()` does two Elias–Fano selects and a full decode | r5 T1 | `format/src/adjacency/index.rs` l. 280–283, 329–332; `ef.rs` l. 287–302; `decode.rs` l. 443–512 | confirmed | M | The split of the time is a hypothesis; the 2.1–2.5× is orkut, exploratory |
| 37 | Dynamic containers cost 1.11–1.44× against CSR; compressed CSR 1.23× | r5 T16, T19; r9 § 2 | BYO (PVLDB 2024) Table 5 and § 6 text | confirmed | S | 64 cores, their graphs |
| 38 | m9-07: 2-D against a combined spill is open and depends on the graph | r8 #3 | Chen, Gan and Suel 2002 § 5.4, § 6.2; DFOGraph § 5.4 (6 hours against 23 minutes; 8%); G-Store § III-C (65 GB start-edge file) | confirmed | S | NXgraph, V-Part and Seraph were not opened. The measured side is from 2002 (§ 5) |
| 39 | r2 T3, T4, T9, T17, T18 (PCPM gain, CoroGraph's number, Δ tuning, RRB, FastCC) | r2 | — | not re-read | S | Each leads to an experiment (P1, P7, P9) or to a lab arm, not to a build decision |

### 2.6 Competitors, interfaces, users

| # | Takeaway | Area | Primary source opened | Verdict | Gen. | Note |
|---|---|---|---|---|---|---|
| 40 | ArcadeDB's "Leiden" is Louvain plus a split into connected components | r6 T4 | `AlgoLeiden.java` l. 38–41, 114–115 | confirmed | M | |
| 41 | Bugscope's analytics run on a 10,000-edge prefix | r6 T3 | `bugscope` `backend.rs` l. 91 | confirmed | M | |
| 42 | No competitor offers smooth partial residency | r6 T5 | r1 § 2.2 and its cards | **corrected** | M | GraphMP, NXgraph, G-Store, ChunkGraph and TurboGraph++ size a resident set from the budget. What is missing everywhere is a fraction chosen by a cost model, and any of this in a product. Synthesis corrected (§ 9) |
| 43 | Our lead over NetworKit on orkut; Kùzu's buffer manager costs 1.2–2.1×; NeuG's table | r6 § 1, § 10 | result file exists; papers not opened | not re-read | S | Positioning numbers. Do not publish them from the synthesis; take them from the result file or the paper at the time of writing |
| 44 | The piped TSV form does not escape tabs or newlines | r12 T6 | `cli/src/table.rs` l. 387–400 | confirmed | M | |
| 45 | A NetworkX backend that lacks a function converts back | r12 T1 | `networkx/utils/backends.py` l. 629–790, 1446 | confirmed that the path exists | M | The cost was not measured; T1 asks for that |
| 46 | Reused region colours read as "related" | r10 M1, r4 § 11 | — | not re-read | S | One study from 2006 with 48 people on point displays, not on network maps (§ 5) |
| 47 | Two stable-ABI wheels per platform (PEP 803) | r12 T3 | — | not re-read | M | Corrected once already by r12's own full read |

## 3. Contradictions and their resolutions

### 3.1 Streamed WCC reads (r2 T8 against the audit, C17). Resolved.

- r2 first said the streamed kernel reads the data twice. The audit said 0.65 parts a run.
- Code: the product always samples (`run.rs` l. 824–827). Experiment C17 (direct reads,
  so bytes are exact): symmetric lists 1.000 part with or without sampling; directed
  out-lists 2.001 parts sampled and 1.000 one-pass.
- **Both were partly wrong.** The audit's 0.65 mixed cold and warm runs of one process.
  r2's "twice" holds only for directed out-lists.
- Rule that follows: sample on symmetric lists, one pass on directed out-lists. The cost
  model's "2 passes" (`cost.rs` l. 554) is wrong for the symmetric case.
- Limit: see § 4, row G7.

### 3.2 The cost of deterministic Leiden (r3 against r7). Resolved for r3.

- r7 T4 read the literature as "1.15–2× with 1–16 sub-rounds". The sources say otherwise
  (table row 15): 1.15× compares two different refinement algorithms; like for like it is
  1.16–1.24×, with more sub-rounds than ours, not fewer.
- r7 has taken the correction. Both areas now say the same thing: our 2.4–3.0× is not a
  law, the number of sub-rounds is not the lever, and a phase profile (r3's E1) comes
  before any change to ADR 0014's trigger.
- What stays unknown: where our time goes. At one thread we pay 0.95–1.24×, so the price
  is in parallel execution.

### 3.3 The eviction order (r1 § 3 and T6, r11 T16, r1 § 5). Resolved, with a narrower rule.

- r1 § 3 and r11 withdrew "clean first". r1 § 5 still listed "clean before dirty" as the
  fit for Everygraph. That row is corrected (§ 9).
- The source supports less than "no fixed order is safe" (table row 6). The rule the
  evidence supports is: read-ahead windows first; never evict clean data that the running
  phase will read again; otherwise prefer clean data, because it needs no write.
- The Leiden split experiment of r1 § 3 should run both orders, as r1 says.

### 3.4 The resident set (r1 T11, r5 T5, r3 T6, r11 T3). Resolved by separating three questions.

| Question | Answer | Evidence |
|---|---|---|
| Whole scans, out of core | any fixed subset; a prefix is the simplest; only its size matters | ACGraph's trace study and ChunkGraph (r1, full reads); E2 |
| Frontier kernels, out of core | open. High-degree picks lost to a page-utility pick; low-degree picks were "generally sound"; two systems keep lists of degree ≤ 2 in the index | Basc § 5.1 and ChunkGraph § 3, opened here; IOE-Order says the opposite (partial read) |
| Hub lists held raw beside the compressed store, in RAM | a decode question (restart points for parallel splits), not an I/O question | r5 § 6 counts |

r5's sentence that degree-proportional access "favours hubs" was written without that
limit; it now points to r1 T11 (§ 9). E-R2's frontier variant decides the second row.

### 3.5 The m9-07 verdict (r8 round 1, r8 round 2, r1 § 7). Resolved for r8 round 2.

- r8 round 2: the choice between the 2-D form and a combined spill is open; it depends on
  the graph's locality; determinism does not separate the two forms; E3 (pair counts)
  decides. The three sources I opened support this (table row 38).
- r1 § 7 still said "the deterministic form is the 2-D grid", and its late-papers note
  said "r8's m9-07 verdict stands" without saying which. Both are corrected (§ 9).
- The plan's m9-07 note must not fix the form before E3. The regime stays deferred.

### 3.6 O1a against O1b after E2. Resolved: reopened.

r11 chose O1a from P1 ("the copy costs no user time"). E2 shows that P1 saw no CPU copy at
all: the device wrote into the window. A real copy costs 0.66 core-s per GB. r11's
synthesis is corrected in three places (§ 9). If a resident set is built, the resident
records must be decoded in place, or the in-memory regime must be the F = 1 end.

### 3.7 New: `.egmap` F2 against r9 R4 and r3 T18.

- r4 F2, first option: require node ids in hierarchy DFS order (the graph compacted with
  `--order`).
- r9 R4: node ids are never reused or changed, because every stored result and map is an
  array indexed by node id. r3 T18 wants stable community ids across rebuilds.
- After an append and a new hierarchy, the DFS order changes. The first option would then
  renumber the graph and lose every stored result.
- Resolution: only F2's second option (`order.map`, `order.inverse` and `regions.first`
  inside the `.egmap`) is compatible with appends. A reordered copy of the graph stays
  what m1-09 says it is: a derived representation for speed, not the map's contract.

### 3.8 New: r4 F10 against r10 M1.

r4 F10 says the baked region colour (0–4) is "fine" and costs nothing to decide later.
r10 M1 and r4 § 11 say five reused colours invite a false reading and propose a hue per
top-level ancestor. If M1's second option is taken, either the viewer derives the hue from
`regions.parent` (no format change) or the baked field changes meaning. F10 and M1 must be
decided together before the freeze. M1's evidence is dated (§ 5).

### 3.9 New: r11 T11 and T17 against r11's own E3; the coordinator's queued edit 22.

T11 (`explain` shows a time-against-budget curve) and T17 (prefer the plan least sensitive
to the rates) need estimates of seconds. E3 found those estimates off by 4–7.8× out of
sample and says: no plan choice by seconds until the model is fitted on at least five
graphs. The queued plan edit "use `cost::seconds` to choose the fewer-threads fallback"
has the same dependency. Resolution: T11 and T17 stand as designs, gated on the fit;
until then `explain` may show bytes and passes (exact) but not seconds as a promise.

### 3.10 New: r5 T1 (flat index) against r8 L1 (the 1 GiB segment).

A flat index of 12 B per node is one array. It reaches 1 GiB at 89.5 million nodes
(arithmetic: 2^30 / 12). Friendster (65.6 million) and Twitter-2010 (41.7 million)
fit. A graph between 89.5 and 134 million nodes runs today and could not hold the
index. So the flat index depends on L1's remedy for the larger graphs, where r5 predicts
its largest gain. Do them in that order, or build the index in
segments from the start.

### 3.11 New: r2 T1 (lane bits in the derived layout) against r8 § 2 (the lane rule).

r2's partition-centric `PageRank` stores each entry's lane (position mod 4) so that it
reproduces today's bits. r8 shows the four lanes multiply the fully external state I/O by
four and proposes to measure a one-lane sum (its E2), which would change D14's bits once.
The layout of r2's P1 must not be frozen before r8's E2 answers.

### 3.12 Smaller ones

- r6 T5 against r1 § 2.2 (partial residency exists in research systems): corrected,
  table row 42.
- r1 § 7 and § 11 said Seraph's TOS version was missing; r1 § 12 reads it. Corrected.
- r2 T8 and § 9 said the directed case was "not measured"; C17 measured it. Corrected.
- Ids: r8 (public u64 ids before 0.1), r4 F7 (`.egmap` stays u32 in 1.x), r11 A3 and r6 T1
  agree once written as one rule: u32 inside, u64-capable outside. One piece has no
  owner: stored result columns in `.eg` are `u32` node ids by specification (r8 L9), and
  the `.eg` freeze must say whether a 1.x reader will meet `u64` there.
- r5 T16: BYO finds compressed CSR 1.23× slower; our M1-13 finds 0.73–0.97×. r5 keeps
  both with their conditions. No resolution is possible without a run on our host with
  their codec, and none is needed: ADR 0004's case is the budget.

## 4. Generality

The owner's rule (2026-11-30): Everygraph is for every graph and every machine. Each
decision-changing takeaway is marked M or S in § 2. This section lists the S kind, what
each rests on, and what must be validated before the takeaway becomes a default.

**What the review measured on.** Graphs: lj, orkut, twitter-sym, Friendster (four social
graphs, symmetric, one giant component each; Friendster's ids carry no locality);
twitter-2010 directed in C17; roadNet-CA and web-google in one count (r3 § 1.4). Machine:
one Ryzen 9 7950X (16 cores, 32 threads, one socket, 64 MB of L3), 61 GB, one NVMe drive
at about 7 GB/s, Linux, transparent huge pages on.

**What no experiment touched.** Web graphs in crawl order (directed, strong id locality,
in-degree hubs); road and other high-diameter graphs as kernel inputs; graphs with many
components or none giant (k-mer graphs, forests, transaction graphs); bipartite and
temporal graphs; Kronecker graphs; small graphs (10^3 to 10^6 edges, where fixed costs
rule); anything above 2^27 nodes. Machines: a laptop with 4–8 cores and 8–16 GB; a SATA
SSD, a hard disk or network storage; two or more sockets; several drives; macOS (arm64,
16 KiB pages) and Windows; a browser.

| # | Takeaway (S kind) | Rests on | Validate before it is a default |
|---|---|---|---|
| G1 | Direct reads close the streamed gap (1.07–1.11×) | one kernel, one graph, one NVMe, Linux with a cgroup | a drive-bound kernel (components, BFS); a slow drive; a file system that refuses direct I/O; macOS `F_NOCACHE` and Windows; repeated runs in a session against a warm page cache |
| G2 | f* = 0 for `PageRank`: residency buys nothing | C from 16 cores, B from this drive | f* is a formula; test its two ends: a SATA SSD (r1 predicts 0.85) and a server with more cores (C falls, so f* rises) |
| G3 | A resident byte costs 0.66 core-s per GB to copy | this host's memory | only the sign matters for O1a against O1b; one run on a second machine |
| G4 | The time model's constants, and the L3 term E3 proposes | three graphs, one L3 size | at least five graphs with one held out (E3 says so) and a second cache size; otherwise keep seconds out of plan choices |
| G5 | The planner's estimate has no cliff near 63–64 GiB | a sweep over budgets with this host's machine facts | sweep the estimate over machine profiles too (4 cores and 8 GB; 128 cores and 1 TB). It costs no timing |
| G6 | Threads are capped at physical cores | orkut, this CPU (no gain from 16 to 32) | a CPU without SMT gain is one data point; check an arm64 and a server part |
| G7 | Components: sample on symmetric lists | two graphs, each with one giant component | a symmetric graph with many components, where the finish cannot skip most lists; a high-diameter graph. The byte counts for the directed case are general |
| G8 | 70% of deterministic Leiden's bytes are refinement; block draws read about one store per sweep | Friendster at 8 GiB with a 2.5 GiB cache; a model through two points | a graph with id locality (web or road), another budget, the product's id order (the counts used lab CSRs) |
| G9 | Deterministic Leiden costs 2.4–3.0× | lj and orkut, 16 threads, a loaded machine | the phase profile of E1, at 1, 4, 16 threads, plus a road and a web graph (47.7% of roadNet-CA's edges already decide together) |
| G10 | Partition-centric `PageRank` gains "nearer 1.75× than 4×"; 36–70 GB on Friendster | Friendster's poor aggregation in input order; partition sizes tied to L2 | a web graph (aggregates well, so the gain and the memory differ) and a second cache size |
| G11 | Toggle Tree's k-core gain | 4 sockets, 192 hyper-threads; 1.18× on Friendster to 3.9× elsewhere | P6 on our host; expect the low end on large social graphs |
| G12 | BFS with parents costs 4.3–5.4× of GAP | orkut | the mechanism (find the parent in the traversal) is general; confirm the gain on a high-diameter graph, where top-down steps dominate |
| G13 | Point queries are 2.1–2.5× slower compressed; the flat index should bring that under 1.5× | orkut, 16 threads, loaded; an index that fits this L3 | Friendster and a graph above 89 million nodes (§ 3.10); a machine with a small L3 |
| G14 | Hub lists held raw: 1.25 GiB for 9% of Friendster's entries | degree distributions of four social graphs (Friendster has no list above 4,096) | web graphs: in-degree hubs of 10^7 and more change both columns |
| G15 | m9-07: 2-D for social graphs, spill for web graphs | arithmetic from other papers' factors; a 2002 measurement | r8's E3 pair counts on our graphs and on the WDC host graph |
| G16 | NUMA rules (interleave by default, replicate read-only data on weak links) | papers on 2- and 4-socket machines; this host has one socket | cannot be validated here (r8's E5 needs rented machines: owner) |
| G17 | The 1 GiB segment remedy (one budget-sized segment on 64-bit) | not measured; segmented indexing cost 1.71–1.84× at 2^16-element segments only | r8's E1; and its behaviour where memory is committed eagerly (Windows) and on wasm32 |
| G18 | The gate's false-alarm rate (47%) and the paired-round rule (1.5–2.0%) | three runs on this host | the cause is general; the rates need the official runner (GitHub-hosted, per the owner's decision) |
| G19 | Compressed CSR is faster than raw for `PageRank` (0.73–0.97×) | our codec, 16 threads, this host; BYO finds 1.23× slower on 64 cores | keep ADR 0004's speed claim tied to its conditions (r5 T16 already says so) |
| G20 | Our lead over NetworKit (5.4× on `PageRank`) | orkut, this host | two more graphs and one more machine before it is a public sentence |
| G21 | Map-reading findings (colour, distance, area) | studies with 6–48 people on small static displays | no study exists at our scale; adopt as caption and legend rules only (r4 § 11 and r10 § 12 say so) |

**The M kind** needs no such validation: code and specification facts (rows 2, 3, 19, 20,
22–26, 28, 30, 31, 44), the read of other projects' code (rows 10, 17, 32, 33, 40, 41),
byte and pass counts under direct reads, and format arithmetic. Their only limit is the
commit that was read.

**One page-size note, as a question.** Several numbers assume 4 KiB units (ADR 0029's
frames, direct-read alignment, "26 Friendster nodes per frame"). macOS on arm64 has
16 KiB pages. I did not check whether the code assumes 4 KiB anywhere it must not; an
area should.

## 5. Dated takeaways

The owner's rule: a source from before about 2015 may support a principle only if a
recent paper or a current system confirms it.

**Old source, modern confirmation found (not flagged):**
- Belady 1966 and DBMIN 1985 behind the resident prefix (r11 T3): ACGraph 2025's trace
  study, ChunkGraph 2026, CoorDL 2021, and E2.
- Sacco–Schkolnick 1986 (step-shaped fault curves): the same.
- Dageville 2002 and DBMIN behind the cost-based division (r11 T4): Kuiper 2026 Ch. 5
  and DuckDB's `temporary_memory_manager.cpp` today.
- Pang et al. 1993 (the operator, not a pager, gives memory back): DuckDB spills by
  partition today; Crotty 2022 and FastMap 2020 for the mapped side.
- Wills 1996 and Heer 2008 behind the selection model (r4 § 3): Mosaic 2024, Mosaic
  selections 2025 and Vega-Lite. Wills's gesture rules match Vega-Lite's defaults as I
  know them (a point selection toggles with shift-click; an interval selection has no
  toggle); I did not open Vega-Lite's documentation in this pass.
- Blelloch 2012 and Shun 2013 (structural determinism is cheap) for the design: GAP's
  current code and Toggle Tree's 2026 code use the same write-min pattern.
- Meyer–Sanders 1998/2003 on Δ: Wasp 2025 and "Mind the Gap" 2026.
- Naor–Teague 2001 (history independence), Guimerà 2004 and Traag 2013 (significance),
  Lancichinetti 2012 (matching): each has a 2021–2026 source beside it in its row.

**Flagged as dated: the takeaway rests only on old sources.**

| Takeaway | Old source | What is missing | Blocks a decision? |
|---|---|---|---|
| r11 T4, refinement: across phases a greedy split loses to equal shares; use an LP or a grid | Nag–DeWitt 1998 (simulation) | any modern system or measurement | no: a grid search over two or three holders is cheap either way |
| r11 T4, refinement: price memory per GiB·second; I/O windows by a floor | Davison–Graefe 1995 | the same; DuckDB's minimum reservations confirm only the "minimum allocation" part | no |
| r11 T12 guard: re-plan at most a few times, only outside the validity range | POP 2004 (17 of 39 queries regressed) | whether Spark's or Photon's adaptive execution has such guards was not read | no: the takeaway is "after 0.1" |
| r11 T17: cost plans at the 80th percentile of the rate | Babcock–Chaudhuri 2005 | a modern optimizer that does it | no: gated on E3 anyway |
| r2 T11: deterministic BFS costs 1.07–1.17×, write-min 1.2–2×, a generic deterministic runtime 2.4–4.2× | Blelloch 2012, Shun 2013, Nguyen 2014, on machines of that time | a current measurement; DetJet 2025 covers clustering only | no for the design; **yes for the numbers**: ADR 0014's rationale should quote our own P2 result, not these |
| r2 T10: fixed-order Gauss–Seidel halves the sweeps | McSherry 2005, Gleich 2010 (partial) | modern confirmation | no: proposed as "defer" |
| r2 T7: streamed k-core, 8 B per node, 62–63 passes on Twitter | SemiCore 2016, Khaouid 2015, Montresor 2013 | a current system that streams k-core | no: P8 counts passes on our graphs first |
| r5 § 2: "a 2× penalty is the normal price of compressed random access" | WebGraph 2004, Table 8 | a modern number (webgraph-rs code was read, not measured) | no: the flat-index A/B measures our own case |
| r5 T17: a lost header write after an acknowledged flush | Bairavasundaram 2008 (disks of that time) | evidence for NVMe | no: a cheap fault-injection test |
| r5 T6: the ski-rental rule for building a derived representation | "a standard result" with no card | any source at all; any system that uses it | no: but it needs a card before an ADR cites it |
| r8 § 2: the spill beat the 2-D form when memory was far below the data | Chen–Gan–Suel 2002, one disk, a 2001 crawl | a modern measurement; NXgraph 2016 is a model, never run with state above memory | no: E3 decides and the regime is deferred |
| r8 § 2: BFS and SSSP have no sort-like bound with external state | Vitter 2008 | a modern fully external system that runs them well, or fails to | no: "do not promise them" is the cautious side |
| r8 § 6: the checkpoint interval √(2δM) − δ | Young 1974, Daly 2006 | it is a formula; still standard in HPC practice, which I did not verify in a source | no: m9-18 is after 0.1 |
| r10 M1–M4: colour, borders, distance and ribbons as read by users | Fabrikant 2004 and 2006, Montello 2003; also McGrath 1997, Blythe 1996 | any study after 2015, any study on network maps | **partly**: M1 would change an approved visual rule; it can be adopted only "on principle", as r10 says |
| r10 E4: KLM as a path cost | Card et al. 1980, **original not read** | a read of the source or a modern restatement | no: it limits a claim |
| r10 S1: interval wording for completion rates | Sauro–Lewis 2005 | none needed: statistics, recomputed by r10 | no |
| r10 W6, W7, W9: ranked lists per selection, context size on hits, small-to-large tutorials | Perer 2008, van Ham 2009, Bonsignore 2009 (no user studies) | modern confirmation | no: small interface items |
| r12 T20: final phases keep reporting progress | Harrison 2007 | modern confirmation | no |
| r4 label rule wording | Been 2006 and 2010 | none needed: the takeaway removes a claim of optimality | no |

## 6. Partial-read dependencies

Decision-changing takeaways that still rest on a partial, abstract, delegated or
secondary read.

| Takeaway | The weak read | Blocks the decision? |
|---|---|---|
| r1 T11 (resident set for frontier kernels) | IOE-Order: partial | no: an experiment decides |
| r1 T6 (eviction order) | DuckDB's current priority queues: code only, their evaluation unread | no: the narrower rule of § 3.3 needs none |
| r11 T3 | CoorDL: § 6.1 and Fig. 12 only | no: E2 measured it |
| r11 T11 | the two PQO papers: theorems only | no |
| r11 T12 | Photon: § 5.3 only | no |
| r2 T6, T5 (Toggle Tree) | the paper was read by a helper; the area author re-checked two rows and the code; proofs skimmed; a five-day-old preprint | **yes for any speed target** taken from it; no for the design arms of P6 |
| r2 T10, T11, T12 | Gleich 2010, Nguyen 2014, Gill 2020: the deciding parts only | no |
| r3 T8, T10 | Peixoto 2021: partial | no: T8 is "adopt on principle" |
| r3 T12 (description length per level) | Peixoto 2017: the formula only | no: an experiment (E5) |
| r3 T2 (option B) | no source; Anzt 2012 from the abstract | **yes**: nothing but E1 supports it |
| r4 § 5 (progressive rule) | Fekete 2016 and Moritz 2017: partial | no for the wording |
| r4 § 6 (static, live, WASM) | Graphia secondary; the WASM memory limits are vendor or single-benchmark facts | **yes for ADR 0022's tier limits**: measure before fixing them |
| r5 T14 | Barik 2020: abstract only (not load-bearing); GraphCSR partial | no |
| r5 T20 | Ringo's Table 5 "not re-checked by this agent" | no: it corrects an earlier report |
| r6 T2 and the rows marked [S] | helper reads; graph-bench result files unread | no for the plan; **yes before any public comparison** |
| r6 § 10 (query side) | QbS and GPC: partial; one helper pass | no: it routes work to m7 and m9 |
| r7 T2 | McConnell 2011: partial | no: E3 ran the cases |
| r7 T6 | Zheng 2023: partial; the arrow-rs issues were re-read | no |
| r7 T7 (energy) | Lipp 2021 and Schöne 2021: partial | no: the proposal is to not claim energy numbers |
| r8 takeaway 6 (resume) | Mokhov 2018: § 2 and § 4 | no |
| r8 takeaway 7 (acceptance graphs) | Software Heritage 2024 sizes: secondary | **yes before 39 B nodes / 604 B arcs becomes an acceptance target** |
| r8 takeaway 8 (map pipeline at scale) | TeraHAC: § 1 and § 5 | no: after 0.1 |
| r9 R7, R8 | Holme–Saramäki, Wu, Casteigts: partial; Tegra: § 1–3 | no: both are text options |
| r9 as a whole | 62 of 82 cards partial | no for R1–R8, whose sources are full or specification-full |
| r10 E4 | Card 1980: not read | no |
| r12 T11 | the Rust API guidelines: checklist only | no |

## 7. Coverage verdict per area

"Criterion 3" is the second reading. After this pass it is met for the rows of § 2 marked
confirmed or corrected, and not met for the rows marked "not re-read".

| Area | Saturation | Covered for decisions? | Why, and what is left |
|---|---|---|---|
| a0-audit | — | yes | 206 issue files and 206 rows agree (checked by script). 137 open issues: 133 have an area, 4 have none (#332 CI build time, #122 legal opinions, #257 brand files, #115 sustainability). Queries and views had no area by name; r6 § 10 and r5 § 2 now cover them. Release engineering (#105) still has no area |
| r1-ooc | declared for decisions (27 full) | yes | The takeaways rest on our own experiments, which I read at the raw summaries. Left: the scope of O0 (§ 1); E-R2's frontier variant; no slow drive on this host |
| r2-kernels | not declared (five works unread) | yes for 0.1, no for speed targets | Code-based takeaways (T1, T5, T8, T16) confirmed. T3, T4, T9, T17, T18 not re-read; each leads to an experiment. Toggle Tree's numbers are weak evidence (§ 6) |
| r3-communities | not declared (third pass due) | yes for the diagnosis, no for the remedy | The I/O diagnosis and the correction of r7 are confirmed. Option B has no source; E1 is the decision |
| r4-maps | not declared in the lines I read; "pass 2 frontier" in its queue | yes for the freeze list | F1 confirmed in code. Open before the freeze: F2 (§ 3.7), F10 with M1 (§ 3.8). § 6 (WASM limits) is partial |
| r5-storage | see its § 11 (not read by me) | yes | T1 confirmed in code; BYO confirmed. Left: the flat index against the segment rule (§ 3.10); the dated "2×" (§ 5) |
| r6-systems | stopped once without saturation; round 3 added reads; not declared | yes for the plan, no for public claims | Five code claims confirmed (T1, T3, T4, T12, the uint64 rule). Positioning numbers were not re-read; many rows rest on helper reads |
| r7-trust | declared | yes | Code facts confirmed (oracle, gate, fuzz, overflow). T4 corrected by r3 and accepted. E3 and E5 read, not run again |
| r8-scale | 21 full; frontier listed | yes for what 0.1 needs (L1, L2, L3, L10, the array type); the rest is deferred by design | L1 and L10 confirmed in code; three m9-07 sources confirmed. NUMA cannot be tested on this host |
| r9-dynamic | declared for decisions (20 full, 62 partial) | yes | R1 and R3 confirmed in the specifications. The rules cost text only. Conflict with r4 F2 (§ 3.7) |
| r10-users | not saturated | yes as caption, legend and wording rules; no as evidence about our map | Nothing was re-read here. The area says itself that no study exists at our scale. M1 is dated and would change an approved rule |
| r11-architecture | not reached | yes for the order O0, E-experiments, schema room; no for T11 and T17 until the time model is fitted | E2 and E3 changed two of its conclusions (§ 3.6, § 3.9). Its T4 evidence is relational |
| r12-interfaces | declared | yes | T1 and T6 confirmed in code. T3 not re-read. Usability evidence transfers from small Java and .NET studies (its § 6) |

## 8. What the final report must state as uncertain

1. **Direct reads.** 1.07–1.11× is exploratory, for one compute-bound kernel on one graph
   and one fast NVMe under Linux. No official run exists. For drive-bound kernels a
   direct stream can be slower than today's buffered stream on repeated runs. Nothing is
   known for slow drives, macOS or Windows.
2. **Partial residency.** The model's shape holds below the knee on one graph. Whether a
   resident set pays inside one run of a one-pass kernel: it does not (E2). Its form is
   open (O1a or O1b). No frontier kernel was measured.
3. **The planner's seconds.** Off by up to 7.8× out of sample. Any feature that compares
   or prints seconds waits for a fit on five or more graphs and a second machine.
4. **Deterministic Leiden.** Where the 2.4–3.0× goes is not known. Option B is a
   construction that no source and no run supports yet. Its quality on road and web
   graphs is unmeasured, and today's rule already decides 48% of roadNet-CA's edges
   together.
5. **The eviction order.** One paper, a relational workload; the modern system it comes
   from uses the fixed order the paper found worst under load. No graph evidence.
6. **m9-07.** Open between two forms. The only measurement that favours the spill is
   from 2002. The lane rule may have to change D14's bits at that scale.
7. **Scale.** Nothing has run above 2^27 nodes. The remedy for the segment rule is
   unmeasured. Software Heritage's sizes come from a secondary source.
8. **NUMA and many cores.** All from papers; this host has one socket.
9. **Kernel frontier numbers.** Toggle Tree (a preprint, another machine, 1.18× on
   Friendster), FastCC, the partition-centric gain and RRB are leads for lab arms, not
   targets.
10. **Competitors.** Code facts are confirmed at the commits read. Speed comparisons
    (NetworKit, Icebug, NeuG, Kùzu) were not re-read and are not publishable from the
    syntheses.
11. **Maps and users.** No study of how people read a zoomable map of millions of nodes
    exists. The colour finding is from 2006 with 48 people. Agent sessions are not
    evidence of usability (r10 § 7).
12. **Generality.** § 4: four social graphs, one host.
13. **Second reading.** Eight rows of § 2 were not re-read. Among them only r11 T4 (the
    cost-based division) carries a design that 0.1 may build on.

## 9. Corrections made by this pass

All are in `synthesis.md` files; no card was changed.

| File | Place | Change |
|---|---|---|
| `r11-architecture/synthesis.md` | § 2.4 "Form: O1a" | added: reopened by E2 (the copy costs 0.66 core-s per GB) |
| `r11-architecture/synthesis.md` | § 5, row T3 | "a new source (O1a)" → form reopened by E2 |
| `r11-architecture/synthesis.md` | § 5, "Takeaways changed by full reads" | "decided by P1: O1a" → reopened by E2 |
| `r1-ooc/synthesis.md` | § 5 table, eviction row | "clean before dirty" → an order from the phase's cost, to match § 3 and T6 |
| `r1-ooc/synthesis.md` | § 7 | "the deterministic form is the 2-D grid" → r8 round 2 leaves the choice open |
| `r1-ooc/synthesis.md` | § 7 and § 11 | Seraph TOS "still missing" → read later (§ 12) |
| `r1-ooc/synthesis.md` | § 12, late papers | "r8's m9-07 verdict stands" → the round-2 verdict (open until E3) is unchanged |
| `r1-ooc/synthesis.md` | § 12, row T5 | added E2's result |
| `r2-kernels/synthesis.md` | § 3, row T6 | added Table 4's Friendster (1.18×) and Twitter (1.33×) ratios |
| `r2-kernels/synthesis.md` | § 3, row T8; § 9 | "not measured" → measured by C17 |
| `r6-systems/synthesis.md` | § 5; § 8, row T5 | "no competitor" → no product-class competitor; research systems size a resident set from the budget |
| `r5-storage/synthesis.md` | § 6, "a smooth tier" | "favours hubs" limited to decode cost in RAM, with a pointer to r1 T11 |

Not changed, but noted: r8 cites `crates/everygraph-core/src/seg_vec/mod.rs:18`; on
8c2e8cdd the constant is at `seg_vec.rs:18`.
