# r8-scale: synthesis (checkpoint 1)

Area: server scale, NUMA, huge pages, several NVMe drives, the fully external regime, ids
above 2^32, extreme public graphs, checkpoint and resume, and the map pipeline at server
scale (m9-07, m9-13, m9-14, m9-18, m2-13, m3-15).

Code read at origin/main `2c861d69`. Cards: 40 in `cards/`. Read depth: 8 full, 20
partial, 2 code, 3 secondary, 7 abstract (counts from the cards' `read:` field). This is
the first search pass. The area is **not covered** yet by PROTOCOL.md's rule: the
citation-graph passes are pending (OpenAlex budget spent), the second search pass is not
done, and the full-read count is below 50. Section 10 lists the frontier.

r1-ooc owns Seraph, GridGraph, X-Stream, Mosaic, FlashGraph, Graphene, CAVE, Blaze,
LUMOS and the CSUR survey; this area cites its cards (`yang-2024-seraph`,
`zhu-2015-gridgraph`, …) and read only the parts named below.

## 1. Which limits block scale today, and how to lift each

Checked at the lines named. "Audit" means `docs/research/review-2026-12/audit/cliffs.md`
on main (C-numbers). The order is the order in which a growing graph hits them.

| # | Limit | Where (verified) | Fires at | How to lift | Cost | When |
|---|---|---|---|---|---|---|
| L1 | Per-node state must fit one 1 GiB segment; every operation is refused | `kernels/src/run.rs:379` (`nodes*8 > MAX_ALLOCATION_BYTES`), `core/src/seg_vec.rs:18`, `edge_map/mod.rs:236-257` (`one_segment`) | n > 2^27 = 134,217,728 (audit C1, measured) | On 64-bit native targets, let a `SegVec` hold one segment as large as the budget allows (an anonymous map from the m2-19 page backend); keep 1 GiB segments on wasm32 only. The drivers then keep their slices. The alternative — segmented indexing in the hot loop — cost 1.71–1.84× at 2^16-element segments (#169 text) and is unmeasured at 1 GiB. Do the #169 measurement as an A/B of these two (experiment E1). | small code; ADR 0002 amendment | **before 0.1**: it blocks Graphalytics graph500-30, the WDC page graph, Software Heritage and every m9 goal |
| L2 | Per-entry weights in one segment; the plan says "fits", the run fails | `run.rs:715`, `run.rs:897-901` (audit C2, a defect) | weighted PageRank, entries > 2^27 | the same change as L1; the stop-gap is a refusal in `unsupported` | small | before 0.1 |
| L3 | Raw tier needs `8(n+1) ≤ 1 GiB` and max degree ≤ 2^28 | `planner/cost.rs:458-463` (audit C7, C22) | n > 2^27 | follows L1 | none extra | with L1 |
| L4 | Index and `.events` built as one allocation | `plan/issues/m2-32-large-sections.md` (#226, open) | about 1.2 B nodes (index > 2 GiB), 5.7 B entries (`.events`) — arithmetic in the issue | #226 as written | M | before any graph above 1 B nodes (WDC page graph: 3.56 B) |
| L5 | Map store: sibling graph in one segment | `community/src/map/store.rs:248-250` (audit C21) | sibling pairs > 1 GiB | segmented sibling graph, or the L1 rule | S | before m9-13 |
| L6 | Directed graphs with in-lists stream only WCC; PageRank, SCC, BFS go Mapped with no thrash guard | `planner/mod.rs:644-646` (audit C4, C18) | any directed graph whose data does not fit — **every large web graph is directed** | a second stream for the in-lists (`Plan::with_pair` exists, audit § 7); the M3-30 thrash guard (#296) | M | before m9-14 (WDC) |
| L7 | Readers hold a hub-sized buffer per thread | `planner/mod.rs:419-424`, `cost.rs:428-437` (audit C6) | hubs of 10^8 entries × many threads: ~0.8 GB per thread (audit arithmetic); at 128 threads ~100 GB | read long lists in parts (`list_part` exists) | M | before m9-13 |
| L8 | Leiden coarse levels in RAM; Leiden peak grows with threads | audit C19, C20; community `column.rs:24` (one allocation, not segmented, uncapped on 64-bit) | quotient > budget; 64–128 threads | #60 (out-of-core Leiden), m4-19 (#316) | L | m9-13 |
| L9 | u32 node ids everywhere | core `ids.rs:27` (`NodeId(u32)`); `Source::nodes() -> u32`, lists `&[u32]` (`edge_map/source.rs:66, 127, 175`); format `nodes < 2^32`, block starts `u32` (`docs/spec/eg-adjacency.md` header table and § "Opening"); ingest `ids/mod.rs:348` (MAX_NODES = 2^32 − 1); spill records `[local u16][item u32]` (`build/fill.rs:6-8`); `.egmap` ids `u32` (`docs/spec/egmap.md` element table); community results `u32` (`docs/spec/eg-communities.md`) | n ≥ 2^32 (audit C25) | §4 below: partition-local u32 ids with a u64 base, shared with the fully external grid | L | m9-07; only the public side before 0.1 |
| L10 | ADR 0003 says "the id type is a type parameter of the core from the start"; the code has a concrete `NodeId(u32)` | `docs/adr/0003-dense-u32-ids.md` (Consequences) vs core `ids.rs:27` | — | record the drift; amend ADR 0003 to the decision of §4 | doc | before 0.1 |
| L11 | No NUMA placement, no explicit huge pages, no thread pinning | grep: no `mbind`, `set_mempolicy`, `MADV_HUGEPAGE` in `crates/*/src` (only the harness reads THP mode) | any multi-socket server; any run under memory pressure | §3: placement as a property of the per-node array type; interleave by default; explicit huge pages for state | S–M | m9-13 (the type decision before 0.1) |
| L12 | One file on one device; several NVMe drives only through RAID-0/LVM | `io/src/read_pool.rs` (one pool of `pread` threads per process) | servers with several drives | treat a striped volume as one device in the cost model; a per-device queue only if an A/B shows the stripe loses | S | m9-13 |
| L13 | No resume inside a phase; ingest has no resume yet | m9-18 (open), m2-13 (#40, open) | runs of hours | §6 | M | m2-13 before 0.1 (promised by the UX contract); m9-18 after |
| L14 | Fully external regime absent: refusal when per-node state > budget | `planner/mod.rs:447-448` (audit C15) | state > budget | §2 | L | research; m9-07 |
| L15 | `.egmap` root directory and section table end in 16 KiB | audit C24 (#69) | many tiles (web-scale maps) | #69 | S | before the `.egmap` freeze |
| L16 | f32 map coordinates in one global frame, zoom 16 | m5-17 (#308, open) | deep hierarchies at billions of nodes | m5-17 as written | S | before the `.egmap` freeze |
| L17 | Ingest scratch disk | m1-21: 25.0–30.7 B written per edge on Friendster | WDC page graph: about 3.2–4.0 TB written for 128.7 B arcs (extrapolation from Friendster, not measured; directed with in-lists also emits 2 items per row) | a disk preflight (m2-13); ingest from the 56 GB BV form through webgraph-rs instead of 376 GB of gzip text | — | m9-14 feasibility |

**What to do before 0.1, from this table:** L1+L2+L3 (one change, plus the #169
measurement), L10 (record the drift), and the per-node array type with room for placement
(L11) and for u64 indexing (L9). Everything else waits for its milestone.

## 2. The fully external regime: the m9-07 design note checked

The note: "2-D streaming over a derived grid artifact. Destination ranges are held in RAM
in turn, and source state is read per block. … The alternative, vertex passing through
spill buckets (Seraph style), writes about 8 B per entry per iteration: about 29 GB per
PageRank iteration on Friendster (arithmetic), and its sum order depends on the buckets."

**Verdict: the choice is defensible, but two of its three reasons are wrong or
incomplete, and it omits two costs.**

1. *The scheme has a name and a known cost.* It is Haveliwala's block nested-loop
   PageRank (`haveliwala-1999-pagerank`, cost formula in `chen-2002-iopagerank` §5.2):
   per iteration `(d+1)·|V| + (1+ε)·|L|`, with d = |V|/M destination blocks and ε ≈ 0.1.
   The source vector is re-read d times, so the state I/O grows as n²w²/M.
2. *The 29 GB is the arithmetic of uncombined updates.* 3,612,134,270 entries × 8 B =
   28.9 GB is correct arithmetic, but no system sends one update per entry:
   - Split-Accumulate combines updates per (source block, destination): on a 2001 crawl
     the packet files were 1.9–2.4 × |V| and 12–15% of the link files
     (`chen-2002-iopagerank`, Table 6.2).
   - GraFBoost's sort-reduce removed > 90% of updates on WDC before the first flash
     write (`jun-2018-grafboost`, Fig. 14).
   - Seraph uses vertex passing only for chunks stored in row format, which hold few
     edges; dense chunks stay in grid format, and on web graphs most edges are on the
     diagonal chunks (Seraph FAST'24 §3.3.1–3.3.2, pp. 378–380; Twitter: 14 of 64 chunks
     in grid format; Eu2015: all chunks in row format). r1-ooc's `yang-2024-seraph` card
     repeats the 29 GB figure as a limit; it should be read as a worst case.
   The fair comparison is per iteration, with p = number of distinct (source block,
   destination) pairs, p ≤ min(m, d·n): 2-D state reads `d·n·w` against spill
   `2·p·(id + value)` bytes.
3. *Determinism is not what separates them.* In Split-Accumulate the packets for one
   destination arrive in ascending source-block order, and inside a block in ascending
   source order (`chen-2002-iopagerank` §5.4: packets from one `L_i` are written in
   destination order, phases run i = 0 … d−1). So the term order equals the in-RAM pull
   order. DFOGraph applies messages per batch on one thread in a fixed source-node order
   (`yu-2021-dfograph` §4). The bucket form is deterministic if it is built that way.
4. *Omitted cost 1: the four lanes.* Our pull sums each list in four lanes fixed by
   position, then `(s0+s1)+(s2+s3)`, with the `len % 4` remainder in lane 0
   (`kernels/src/pagerank.rs:527-567`, the sum at l. 563). Bit-identity across source blocks therefore needs
   four lane accumulators per destination (16 B in f32, 32 B in f64) while its block is
   open. That makes the 2-D scheme's d four times larger than the note implies, and its
   state I/O four times larger. Packets of a bucket form would carry the same four
   partials.
5. *Omitted cost 2: the grid depends on the budget.* d follows M, so the grid artifact
   either is rebuilt per budget or is built once at a fine granularity (fixed 2^k-node
   blocks) and grouped at run time. Fine grids have many near-empty cells: per-cell
   offsets need a doubly compressed form (`yu-2021-dfograph` DCSR; Seraph §3.2.1: 53.6%
   of Twitter's grid indexes point to empty lists).

**Arithmetic for the decision (estimates, w = 4 for f32, lanes included):**
- 2-D is cheaper than a lane-carrying spill (20 B packets) whenever `d·n·4 < 2·p·20`.
  With p = min(m, d·n): always when d·n ≤ m; otherwise until d > 10·k (k = average
  in-degree). Friendster k ≈ 55, WDC page graph k ≈ 36: the 2-D form wins until the state
  is hundreds of times larger than the budget. **So the note's choice stands; its reason
  changes to this inequality.**
- WDC page graph (n = 3.56 B), f32, budget 8 GiB: d = 4·n·4/M ≈ 7 → 7 × 14.3 GB ≈ 100 GB
  of state reads per iteration, against an adjacency of 257–370 GB at our measured 16–23
  bits per entry on social graphs (web graphs not measured). With one lane: d = 2 →
  29 GB.
- Software Heritage 2024 (n = 39 B), f32, budget 48 GiB: d = 13 (four lanes) → about
  2 TB of state reads per iteration; d = 4 (one lane) → about 0.6 TB. At this scale the
  lane rule costs more than reading the adjacency once (604 B arcs ≈ 0.37 TB at the
  4.9 bits/arc of BV, `boldi-2020-swhgraph`; our codec's rate on this graph is unknown).
- **The lane rule is a D14 decision with a scale cost.** Experiment E2 measures what one
  lane costs in RAM; pull PageRank is memory-latency bound, so the loss may be small.

**Partial residency, the owner's concern.** NXgraph's mixed-phase update keeps Q of P
intervals resident and spills only the (P−Q)² sub-shards whose two ends are on disk
(`chi-2016-nxgraph` §III-B3). In the 2-D form the same idea is: keep as many destination
blocks and as many source blocks resident as the budget allows; bytes moved fall smoothly
as the budget grows, with no step at "the state fits". GraFBoost shows the flattest
time-versus-memory curve once state exceeds memory, while the semi-external system is 2–4×
faster when it fits (`jun-2018-grafboost` §I-B, Fig. 13b). So: semi-external stays the
default; the fully external form is a graceful extension below the state size, not a
replacement.

**Which kernels the regime can cover** (`vitter-2008-emalgorithms` Tables 9.1–9.2):
- PageRank, eigenvector, Katz, degree statistics: scan plus routing per iteration; 2-D.
- Min-label WCC: the same, and order-free (unique fixpoint), so combining by `min` needs no
  lanes and is deterministic for free.
- k-core: peeling with external state is sort-like per round; feasible, not studied here.
- BFS, SSSP: no sort-like bound with external state; per-level costs dominate on
  high-diameter web graphs. Do not promise them in this regime.
- Leiden: the community array out of core is done by no system read here (r1-ooc § 7
  agrees).

**Recommendation.** Rewrite the m9-07 design note with: the Haveliwala name and cost
formula; the corrected comparison inequality; the lane cost; the fine-grid artifact; the
partial-residency form; the kernel list above. Keep the regime deferred. Run E2 and E3
first; they are cheap and they set the constants.

## 3. Many cores, NUMA, memory bandwidth, huge pages

Evidence:
- *Interleave beats NUMA-aware partitioning except for long dense kernels on ≥ 4 nodes.*
  NUMA partitioning gave PageRank 1.3× (2 nodes) and 2× (4 nodes) in algorithm time,
  but end to end paid only on 4 nodes; BFS was 1.8–3.5× slower end to end and 12× slower
  on US-Road, even in algorithm time (memory contention) (`malicevic-2017-multicore`
  §6, Figs. 9–10). GBBS scaled to 72 cores with `numactl -i all` alone
  (`dhulipala-2018-gbbs` §5).
- *On large machines the runtime must own placement.* First-touch put 320 GB on one
  socket and ran 39× slower at ≤ 24 threads; interleave fixed it; OS page migration
  mostly hurt (`gill-2020-optane` §4.1–4.2).
- *Replicate read-only arrays.* Replicated arrays doubled PGX PageRank on 2 sockets
  (`psaroudakis-2018-smartarrays` Fig. 1); Shoal replicates only read-only arrays and
  chooses placement statically from the access pattern, beating online migration
  (`kaestle-2015-shoal` §3, §5). Per-socket copies of a read-only graph were 6.2× faster
  than cross-socket reads on NVRAM (`dhulipala-2020-sage` §5.2; DRAM gain not measured).
- *Huge pages help only if the engine asks for them.* 2 MB pages cut TLB misses 1.9–11.2×
  on web crawls (`gill-2020-optane` §4.3). Under memory pressure (free memory 3 GB above
  the working set, 50% fragmented), THP gave 1.02× instead of 1.63×; selective huge pages
  for the hot part of the per-vertex array recovered 1.26–1.57× (`manocha-2022-pagesize`
  §1). **Every budgeted Everygraph run is that memory-pressure case.**
- *Bandwidth is not the roofline of random access; memory-level parallelism is*
  (`beamer-2015-locality` §1).
- *Scheduling*: morsels with NUMA-local preference and an elastic thread count
  (`leis-2014-morsel`). Our results do not depend on the schedule (D14), so NUMA-aware
  scheduling has no correctness risk.

Design proposal (for the per-node array type the audit asks to decide before 0.1):
- one array type for kernels (atomic and plain, segmented under the hood), with a
  **placement** property: default (first touch), interleaved, replicated read-only;
- its pages come from the m2-19 page backend: 2 MiB-aligned anonymous maps with
  `MADV_HUGEPAGE`, and `mbind` for placement; the ledger counts huge-page rounding;
- the planner chooses placement from the kernel's access pattern and prints it;
  interleave by default on more than one NUMA node; replication of the pull source vector
  only when the budget holds one copy per node;
- pin worker threads per node for long runs; tell users to turn automatic NUMA balancing
  off (or set an explicit policy, which it respects).

## 4. Ids above 2^32

- The reference frameworks pick the id width at compile time: GBBS `GBBSEDGELONG`, Ligra
  `EDGELONG` (`gbbs-2026`), GAP `typedef int32_t NodeID` (`gapbs-2026`). GAP and GraphIt
  could not load wdc12 because of signed 32-bit ids (`gill-2020-optane` §6.1).
  webgraph-rs uses `usize` (webgraph 0.7.0 `src/traits/graph.rs:145, 339`), so decoded
  lists are 8 B per entry.
- Graph500 requires at least 48 bits per vertex number (`graph500-2026-spec`).
- G-Store stores edges as 16-bit ids local to 2^16 × 2^16 tiles, so an 8.6 B-vertex graph
  needed no wider edges (`kumar-2016-gstore` §III-B, §VII-A).
- Our lab: u64 targets cost +71% (f64) to +87% (f32) on in-RAM PageRank (ADR 0003); the
  gap codec is width-agnostic on disk.

Options for m9-07:
1. *Generic `NodeId`, two monomorphized builds.* Simple to state; doubles kernel code size
   and compile time; the u64 build pays the +71–87% on every list decoded to u64.
2. *Partition-local u32 ids with a u64 base* (m9-07's "hybrid"). The graph is cut into
   node ranges below 2^32; a list is decoded as u32 offsets within the range of its
   targets' block plus a block base. This is the 2-D grid of §2: the same artifact serves
   ids above 2^32 and the fully external regime. Above 2^32 nodes an f32 state vector is
   ≥ 17 GB, so on anything but a large server those graphs are fully external anyway.
3. *u64 only in the public API.* Results and Python columns in external ids or u64 now,
   kernels unchanged (audit engine.txt "Ids").

Recommendation: before 0.1, decide option 3 (public side) and give the per-node array
type a u64-capable index; amend ADR 0003, whose "type parameter from the start" never
happened (L10). At m9-07, prefer option 2, because it shares its artifact with §2.

## 5. Extreme public graphs and the acceptance graphs

| Graph | Nodes | Arcs | Download / generation | Use |
|---|---|---|---|---|
| WDC 2012 host graph | 101 M | 2.04 B | 0.8 + 9.2 GB gzip (`webdatacommons-2012-hyperlinkgraph`) | first step of m9-14; fits this machine; blocked today only by L6 (directed) — 101 M < 2^27 |
| WDC 2012 page graph | 3,563 M | 128,736 M | BV 52 + 4 GB, or 45 + 331 GB gzip; Common Crawl terms (`meusel-2015-webstructure`, data page) | m9-14; near-limit u32 (83% of 2^32); blocked by L1, L4, L6, L17 |
| Graph500 Kronecker SCALE 33 | 8.59 B (2^33, fewer non-isolated) | 137 B (edgefactor 16) | generate, seeded per chunk, streamed into ingest; 2.2 TB as a 16 B/edge list if stored (arithmetic) | m9-07 synthetic acceptance above 2^32 (`graph500-2026-spec`, `funke-2019-kagen`) |
| Software Heritage 2024-05-16 | 38.98 B | 604.2 B | BV export on S3; size of the bare graph not confirmed (`swh-2024-graph`, secondary) | m9-07 real acceptance above 2^32; needs the webgraph-rs feature |

- Real versus synthetic: Kronecker/RMAT graphs have tiny diameter and no locality; they
  mislead on traversal kernels and on compression (`gill-2020-optane` §5, §8;
  `leskovec-2010-kronecker`). Use RMAT for the id-width test only.
- Single-machine precedent: GBBS ran Hyperlink2012 (3.56 B nodes, 225.8 B symmetrized
  edges) in 1 TB at < 1.5 B/edge, PageRank 13.1 s per iteration on 72 cores
  (`dhulipala-2018-gbbs` Table 1); a 69 B-edge Facebook graph was analysed on a 24-core,
  72 GiB machine with the graph memory-mapped and O(n) counters in RAM
  (`backstrom-2012-fourdegrees` §4) — our semi-external design, at our machine's size.
- Users: in 2017, 20 of 89 surveyed users had > 1 B-edge graphs; e-mails showed 17 users at
  10–100 B and 7 above 100 B (`sahu-2017-ubiquity` §4). The server band is real and rare.

## 6. Checkpoint and resume

- *Per-kernel resume classes under D14.*
  - Monotone fixpoints with a unique answer (min-label WCC, BFS levels, SSSP, k-core): a
    resume may start from any saved or partial state and still give identical bits.
    This is optimistic recovery (`schelter-2013-optimistic` §4) made exact by
    uniqueness.
  - Order-sensitive kernels (PageRank, Leiden, LPA): resume needs the exact state at an
    iteration or level boundary: n·w bytes written sequentially.
- *Interval.* τ ≈ √(2δM) − δ (Young; Daly) with δ the snapshot time and M the mean time
  to interruption. For δ = 5 s and M = 24 h: about 15 minutes (arithmetic, assumed
  values) (`daly-2006-checkpoint`, secondary). Never every iteration.
- *Fingerprints and reuse.* Build-system traces: a verifying trace (hash of inputs,
  options, code version) decides whether a task reruns; a constructive trace stores its
  output; early cutoff skips dependants whose inputs hash equal
  (`mokhov-2018-buildsystems` §2–4). The `.eg` file already keys results by graph
  identity and cache key (m2-12, closed). m9-18 extends that inside a phase: hierarchy
  subtrees and tile ranges become tasks with verifying traces. D14 makes every task
  deterministic, which is what makes stored outputs safe to reuse.
- *Process images* (DMTCP, CRIU) are the wrong tool: whole RSS per snapshot, no
  validation against inputs (`ansel-2009-dmtcp`).
- *Proposal for m2-13 and m9-18.* (a) Each long phase declares its resume class.
  (b) Snapshots: per-node state at iteration or level boundaries, at Daly's interval;
  finished subtrees and tile ranges as committed sections. (c) The fingerprint:
  graph identity, operation, options that change results, code version per operation
  (audit: one `VERSION` for every operation today — split it). (d) The test:
  `kill -9` at random points, resume under another thread count and budget, compare the
  file hash with an uninterrupted run (already in m2-13's acceptance; add it to m9-18 and
  to PageRank on Friendster).

## 7. The map pipeline at server scale (m9-13, m9-14)

- Serial phases to measure (m9-13 scope): Leiden aggregation and the coarse levels (L8),
  hierarchy shaping, the tile writer. Hierarchical clustering at web scale converges in
  few rounds with geometric shrinkage (TeraHAC: ≤ 17 rounds, `dhulipala-2024-terahac`
  §1.1); single-machine ParHAC reached "several billion vertices and about 100 billion
  edges" (same, §1). Test our first contraction ratio on Friendster and the WDC host
  graph: if level 0 shrinks the graph by 10× or more, level ≥ 1 fits in RAM when level 0
  streams.
- Report rules for m9-13: single-thread time of the same code and self-relative speedup
  (`mcsherry-2015-cost`); achieved bandwidth against an MLP ceiling, not only STREAM
  (`beamer-2015-locality`).
- Format limits that bite first at web scale: L15 (`.egmap` root directory) and L16 (f32
  coordinates), both before the `.egmap` freeze.

## 8. The owner's two cross-cutting concerns

- **Use of the budget.** For this area the smooth strategy is partial residency of state
  blocks (NXgraph MPU form, §2), explicit huge pages for hot state under pressure (§3),
  and replication only when spare memory exists. Nothing here forces use of all memory:
  each is chosen by the planner from the budget.
- **Architecture.** The best systems put placement and compression behind one array
  abstraction (smart arrays, Shoal) and keep algorithm code unchanged. For us: one
  per-node array type (audit: five types today) with placement, segmenting and a
  u64-capable index; the regime vocabulary of the plan document an open enum (audit
  engine.txt "Planner (i)"), so "external" can be added without a schema break.

## 9. Answers to QUESTIONS.md that apply

- *Resources from laptop to server; no avoidable cliffs.* No: today nothing runs above
  2^27 nodes at any budget (L1), directed graphs that do not fit fall to an unguarded
  Mapped regime (L6), and nothing uses NUMA or explicit huge pages (L11). L1 is the
  largest avoidable cliff in the product.
- *Semi-external versus fully external; what blocks fully external per kernel.* §2.
- *Determinism at least cost.* The 4-lane rule multiplies fully external destination
  memory by 4; measure one lane (E2).
- *Decisions before 0.1 to avoid rework.* The per-node array type (placement, segments,
  u64 index); u64 or external ids in every public result; the lane rule; the open regime
  enum; per-operation result versions; resume classes per operation.
- *If the whole plan were finished, what would still be missing here.* NUMA placement
  beyond "where it pays"; a fully external regime for anything but PageRank-like scans;
  BFS/SSSP with external state; an out-of-core Leiden community array; per-device I/O.
- *Milestones and the split of M9.* Split M9 into (a) server scale-up — L1-follow-ups,
  L5–L8, L11, L12, m9-13, m9-18 — and (b) research — ids above 2^32 and the fully
  external regime (m9-07), m9-14. (a) has evidence and moderate risk; (b) does not.
- *Graphalytics.* graph500-30 (447 M nodes) exceeds 2^27 nodes, and so, by its scale,
  does graph500-29 (not checked at the LDBC page): L1 blocks them today; after L1, graph500-30 is a semi-external case on this machine (earlier
  review, sota-review-2026-11.md § 7).

## 10. Experiments proposed

| # | Decides | Method | Cost |
|---|---|---|---|
| E1 | L1 / #169: one large segment vs 1 GiB segments | PageRank pull and WCC on a synthetic graph of 2^28–2^29 nodes, in RAM, interleaved A/B, 16 threads, `MemoryMax` 40 G | ~1 h of machine after the code change |
| E2 | lane rule (§2) | PageRank pull with 1 lane vs 4 lanes, in RAM, orkut and Friendster, f32 and f64, 16 threads, interleaved A/B | ~20 min of machine; a few lines of lab code |
| E3 | fully external constants (§2) | count distinct (source block, destination) pairs for d = 2…64 on Friendster, twitter-2010 and (after download) the WDC host graph | minutes of one core per graph |
| E4 | explicit huge pages under a budget (§3) | `MADV_HUGEPAGE` on state segments vs none, PageRank on orkut/Friendster, `MemoryMax` = budget + 1 GiB | ~30 min |
| E5 | NUMA placement and replication (§3) | rented 2- and 4-socket servers: PageRank, BFS, WCC at 16–128 threads; interleave vs first touch vs replicated source vector; single-thread COST baseline | a day of rental — **needs the owner (payment)** |
| E6 | codec on web graphs (§5, L17) | ingest the WDC host graph (10 GB download), report bits per entry and bytes written | ~1 h; 10 GB download; coordinate |
| E7 | resume (§6) | `kill -9` / resume digests for ingest (m2-13) and PageRank | part of the feature work |

## 11. Open doubts and the frontier not expanded

- Citation-graph passes: pending (OpenAlex budget). Seeds are in `citegraph/seeds.txt`.
- Not read, listed pending in queue.md: Polymer and TurboGraph++ (missing), Carrefour,
  HawkEye, Trident (1 GB pages), Chiang et al. 1995, Mehlhorn–Meyer external BFS,
  VENUS, GraphZ, Wonderland, HUS-Graph, TrillionG, Seshadhri et al. on Kronecker flaws,
  LAW crawls (gsh-2015, eu-2015, clueweb12), Common Crawl host graphs, ParHAC, Pregel
  and Zorro, CXL graph studies, io_uring across several devices.
- Not verified: G-Store's per-iteration time (text and Table III disagree); Software
  Heritage sizes at the primary page (anti-bot wall); Daly's formula at the primary
  source.
- One author group (Dhulipala, Blelloch, Shun) appears in three cards (GBBS, Sage,
  TeraHAC): it is the group that publishes single-machine web-scale results; the NUMA and
  fully external conclusions do not rest on it.
- Anti-echo checks done in this pass: adjacent communities (databases: morsels, build
  systems; operating systems: Ingens, Mitosis, TPP; HPC: Daly, DMTCP); negative results
  (NUMA-aware slower, THP useless under pressure, external techniques losing when data is
  only slightly larger than memory, GridGraph thrashing, GraFSoft 2–4× slower than
  semi-external). Not done: the re-look at rejected near-misses, and the second pass.
