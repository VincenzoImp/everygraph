# r9-dynamic: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## acar-2019-batchconnectivity

```yaml
title: "Parallel Batch-Dynamic Graph Connectivity"
authors: Umut A. Acar, Daniel Anderson, Guy E. Blelloch, Laxman Dhulipala
year: 2019
venue: SPAA 2019 (arXiv 1903.08794)
doi: 10.1145/3323165.3323196
arxiv: 1903.08794
record: s2 citegraph row (DOI 10.1145/3323165.3323196); arxiv:1903.08794
fulltext: https://arxiv.org/abs/1903.08794
local: /home/tux/graphlab/papers/dynamic/2019-acar-batch-dynamic-connectivity.pdf sha256:594cf4d6042f5b782cc05cf490b56996b89482fda444ecaefd1cfcec768d3d5c
code: none
read: partial
read_parts: [abstract, §1, model and result statements]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [zhang-2024-slidingcc]
```

**Problem and contract.** Connectivity under batches of edge insertions and deletions,
in parallel, work-efficient against the sequential HDT algorithm.

**How it works.** A parallel batch version of Holm–de Lichtenberg–Thorup levels over
batch-parallel Euler-tour trees; randomized (abstract).

**Results, with their conditions.** O(lg n lg(1 + n/Δ)) expected amortized work per
update (Δ the average deletion batch size) and O(lg³ n) depth w.h.p.; k queries in
O(k lg(1 + n/k)) expected work (abstract). Theory; no implementation measured in the
parts read.

**Limits.** Complex, randomized; needed only for deletions.

**Takeaways for Everygraph.** Under appends only, connectivity needs nothing of this:
union-find over the appended edges is exact, linear and deterministic (with min-id
labels the labels equal a fresh run). Fully dynamic structures become relevant only if
retractions are built, and even then sliding windows can avoid deletions
(`zhang-2024-slidingcc`).

**Safe claims and do-not-claim.** Safe: "Parallel batch-dynamic connectivity is
work-efficient against HDT (Acar et al. 2019)." Do not imply it is needed for appends.

**Citation leads.** "Towards Scalable and Practical Batch-Dynamic Connectivity" (PVLDB
2024, pending); HDT; GraphZeppelin.

**Decision proposed.** reject (not needed for appends).

## afarin-2023-commongraph

```yaml
title: "CommonGraph: Graph Analytics on Evolving Data"
authors: Mahbod Afarin, Chao Gao, Shafiur Rahman, Nael Abu-Ghazaleh, Rajiv Gupta
year: 2023
venue: ASPLOS 2023
doi: 10.1145/3575693.3575713
record: crossref:10.1145/3575693.3575713
fulltext: https://www.cs.ucr.edu/~nael/pubs/asplos23.pdf
local: /home/tux/graphlab/papers/dynamic/2023-afarin-commongraph.pdf sha256:f5de2133e7a4a47015301f740bd6fea6e48f1a3c39fea5cdb99529299e9c2969
code: none checked
read: full
read_parts: [all sections §1–§7, Tables 2–5, Figures 8–11 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [vora-2017-kickstarter]
cited_by: []
```

**Problem and contract.** Evaluate a monotone query (BFS, SSSP, SSWP, SSNP, Viterbi) on
many snapshots of an evolving graph over a time window.

**How it works.** Deletions cost about 3× additions in KickStarter's incremental model
(§2, Fig. 2, "nearly 3×"). CommonGraph computes the query once on the intersection of
all snapshots (the "common graph", a CSR that is never mutated), then reaches each
snapshot by *adding* its missing edges, kept as separate CSR batches (§3). Direct hop:
each snapshot from the common graph independently and in parallel. Work sharing: a
"triangular grid" of shared addition batches and a Steiner-tree schedule over it (§4,
Algorithm 1).

**Results, with their conditions.** 56-core Intel Xeon E5-2680, 520 GB (§5). 1.38–8.17×
over KickStarter (abstract). With a fixed total of updates, 75K-edge batches for 50
snapshots favour work sharing; 375K-edge batches for 10 snapshots favour direct hop
(§5, Fig. 9 text); work sharing wins beyond 23–35 snapshots depending on the benchmark.

**Limits.** Monotone kernels only. The common graph must be built first. Compared only
against KickStarter.

**Takeaways for Everygraph.**
- *For an append-only file the common graph is the earliest snapshot*, so every
  snapshot transition is additions only, and the transitions are exactly the runs. The
  as-of sweep of m7-05 (one pass over events in time order for monotone kernels) is
  CommonGraph's direct hop specialised to a chain. Evidence for m7-05 C5; no change.
- *Immutable base + per-batch CSR* is again the representation (as LSMGraph, LLAMA).
- If retraction runs ever exist, CommonGraph's trick — compute on the intersection, add
  forward — keeps the monotone kernels cheap; record it in the retraction note.

**Safe claims and do-not-claim.** Safe: "CommonGraph is 1.38–8.17× faster than
KickStarter on 5 monotone benchmarks over many snapshots (56-core Xeon)." Do not claim
anything for non-monotone kernels such as PageRank.

**Citation leads.** MEGA / "work-sharing over evolving graphs" follow-ups by the same
group (2024–2025); Tegra; Chronos; "stable vertex values" (Afarin et al. 2025).

**Full read (2026-11-30, continuation round).** The evaluation (§ 5 results, Tables 2–5, Figures 8–11),
related work and conclusion were read now; with the earlier read of § 1–§ 5 setup the
paper is read in full. New points: (1) *The setup is a mixed feed.* 50 snapshots, each
75,000 changes split evenly between additions and deletions (about 0.01% of LiveJournal);
host with 56 cores and 520 GB (§ 5). Speed-ups over KickStarter: 1.02–7.91× with direct
hops, 1.38–8.17× with work sharing (Table 4); direct hop wins below about 23–35
snapshots, work sharing above (Fig. 8). The gain grows with the share of deletions
(Fig. 10), and the breakdown shows it comes from avoiding deletion processing and graph
mutation (Fig. 11). (2) *Consequence for Everygraph.* An append-only `.eg` file has nested
snapshots: the common graph of any set of snapshots is the earliest one, and every hop is
additions only. CommonGraph's main gain (turning deletions into additions) is therefore
already free for Everygraph; what transfers is the parallel direct hop from one stored
result to each later time point (Table 5 estimates 51–396× with enough cores, the
longest single hop against sequential KickStarter), which is the monotone continuation of
§ 5 of the synthesis applied per time point. (3) Memory use of the per-snapshot results is
not reported. Only monotone kernels (BFS, SSSP, SSWP, SSNP, Viterbi) are evaluated.
Takeaway unchanged; its weight for append-only data is lower than the headline suggests.

**Decision proposed.** adopt as evidence for the as-of sweep; no format change.

## afarin-2025-stablevalues

```yaml
title: "Analysis of Stable Vertex Values: Fast Query Evaluation Over An Evolving Graph"
authors: Mahbod Afarin, Chao Gao, Xizhe Yin, Zhijia Zhao, Nael Abu-Ghazaleh, Rajiv Gupta
year: 2025
venue: arXiv preprint 2502.10579 (a related IPDPS 2026 paper is "UVVs", missing)
arxiv: 2502.10579
record: arxiv:2502.10579
fulltext: https://arxiv.org/abs/2502.10579
local: /home/tux/graphlab/papers/dynamic/2025-stable-vertex-values.pdf sha256:af90ba72a6369067da92afc624cc7e81b806aaee161cca194e2e65f7b1546478
code: none checked
read: partial
read_parts: [abstract, §1 (intersection-union analysis), scope (path-based monotone algorithms)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [afarin-2023-commongraph]
cited_by: []
```

**Problem and contract.** Evaluate a path-based monotone query (BFS, SSSP and similar)
over a sequence of 25–100 snapshots faster, by finding vertices whose value never
changes across the snapshots.

**How it works.** Run the query on the intersection graph and on the union graph of all
snapshots; for monotone path algorithms these give lower and upper bounds of every
vertex's value in every snapshot; where the bounds are equal the value is known for all
snapshots; only the others are computed per snapshot (§1).

**Results, with their conditions.** 53.2% to 99.8% of vertices have stable values over
25 to 100 snapshots (§1, lines 77–78 of our text copy).

**Limits.** Monotone path algorithms only; preprint.

**Takeaways for Everygraph.** For append-only runs the intersection is the earliest
snapshot and the union the latest, so the bounds are two ordinary runs. A cheap,
exact precheck for as-of sweeps of BFS/SSSP: compute at the first and last time point;
vertices with equal values are done. Complements the one-pass sweep of m7-05 C5.

**Safe claims and do-not-claim.** Safe: "For monotone path queries, intersection and union
graphs bound every snapshot's values; 53.2–99.8% of vertices were stable over 25–100
snapshots (Afarin et al. 2025)." Do not claim it for PageRank.

**Citation leads.** UVVs (IPDPS 2026, missing); CommonGraph; MEGA accelerator (excluded,
hardware).

**Decision proposed.** adopt as an optional precheck in the as-of design; experiment
later.

## ahmed-2022-graphtango

```yaml
title: "GraphTango: A Hybrid Representation Format for Efficient Streaming Graph Updates and Analysis"
authors: Alif Ahmed, Farzana Ahmed Siddique, Kevin Skadron
year: 2022
venue: arXiv 2212.11935; journal version International Journal of Parallel Programming 2024 (DOI 10.1007/s10766-024-00768-x)
arxiv: 2212.11935
record: arxiv:2212.11935v1 (authors from the paper)
fulltext: https://arxiv.org/pdf/2212.11935
local: /home/tux/graphlab/papers/r9-dynamic/2022-islam-graphtango.pdf sha256:7c3e12371788bcfd584bdeb47d90976f5d4ed8a9b61ee594c9b725e5b39d66ae
code: none checked
read: partial
read_parts: [abstract, §1, design (three degree classes), §5 setup (Ryzen 3900X, 12 cores, SAGA-Bench)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** A streaming graph representation with good update and
analytics throughput on any degree distribution.

**How it works.** Three formats by degree: low-degree vertices keep edges inline in one
cache line; medium-degree vertices use adjacency lists; high-degree vertices use an
adjacency list plus an open-addressing hash table for constant-time update lookups
(abstract). Evaluated inside SAGA-Bench on a Ryzen 3900X, 12 cores (§5).

**Results, with their conditions.** Faster than SAGA-Bench's formats on updates and
analytics (abstract); tables not read.

**Limits.** In memory; uncompressed.

**Takeaways for Everygraph.** Same family as Terrace (degree-adaptive containers). The
only transferable point: high-degree vertices dominate update cost; in Everygraph's runs
they dominate merge cost, which the per-list k-way merge handles. No change.

**Safe claims and do-not-claim.** Safe: "GraphTango switches representation by degree."
No numbers.

**Citation leads.** SAGA-Bench; Terrace.

**Decision proposed.** reject as a store.

## archambault-2014-dynamicgd

```yaml
title: "On the Application of Experimental Results in Dynamic Graph Drawing"
authors: Daniel Archambault, Helen C. Purchase
year: 2014
venue: GViP workshop 2014 (CEUR-WS Vol-1244)
record: CEUR-WS Vol-1244 (no DOI found in Crossref search)
fulltext: http://ceur-ws.org/Vol-1244/GViP-paper5.pdf
local: /home/tux/graphlab/papers/dynamic/2014-archambault-application-dynamic-gd.pdf sha256:e47dabbd7ca8fa729bdcbfdcada3a5b1c4306971a7bbfb47155e961ac085c54e
code: none
read: full
read_parts: [whole paper (short)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** A review of user studies on dynamic graph drawing: animation vs
small multiples, and mental-map preservation.

**How it works.** Summarizes the authors' and others' experiments (§2–§4).

**Results, with their conditions.** Mental-map preservation helps tasks of locating and
following nodes when several un-highlighted targets matter; it does not help
memorability; small multiples were faster than animation; the studies use small graphs
(earlier report's reading; the paper's text confirms the animation vs small-multiples
framing, §2).

**Limits.** All studies on small graphs.

**Takeaways for Everygraph.** The only user evidence says stability helps orientation
tasks, which are the map's main use; but there is no evidence at Everygraph's scale. Any
claim that anchored maps help users must be labelled as an extrapolation.

**Safe claims and do-not-claim.** Safe: "In small-graph studies, stable layouts helped
locate-and-follow tasks." Do not claim it for maps of millions of nodes.

**Citation leads.** Archambault & Purchase GD 2012 (closed, missing earlier); Beck et al.
STAR; Bach et al. GraphDiaries.

**Decision proposed.** monitor (r10 users scope for any study).

## bahmani-2010-incrementalpagerank

```yaml
title: "Fast Incremental and Personalized PageRank"
authors: Bahman Bahmani, Abdur Chowdhury, Ashish Goel
year: 2010
venue: PVLDB 4(3) 2010
doi: 10.14778/1929861.1929864
record: crossref:10.14778/1929861.1929864
fulltext: https://www.vldb.org/pvldb/vol4/p173-bahmani.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2010-bahmani-incremental-pagerank.pdf sha256:c9bfdc50743f7930f647b114f6f1d96d7d0fff33c000760b70445e9598913317
code: none
read: partial
read_parts: [abstract, §1, §2 model (random arrival order, Monte Carlo with stored walks), main theorem statements]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** Keep PageRank (and personalized PageRank, SALSA) estimates
current as edges arrive in a social network, in distributed shared memory.

**How it works.** Monte Carlo: store R random walk segments per node; when an edge
arrives, only walks through its source that would now take it are re-simulated. With
adversarially chosen edges arriving in random order and reset probability ε, the expected
total work to keep estimates of every node's PageRank is O(n ln m / ε²) over m arrivals;
naive power-iteration recomputation per edge needs Ω(m² / ln(1/(1−ε))) and naive Monte
Carlo O(mn/ε) (abstract). Deletions are handled as efficiently.

**Results, with their conditions.** Theoretical bounds plus experiments on Twitter-like
data (not read).

**Limits.** Randomized estimates; random-arrival assumption.

**Takeaways for Everygraph.** The classic incremental PageRank is randomized and
approximate; it cannot meet the deterministic contract. Relevant only if Everygraph adds
an explicitly approximate, seeded PageRank family (api-sketch § 2.8 already defines how
approximate results are labelled). Record as "approximate incremental: yes, with seed
and stored walks" in the capability sheet.

**Safe claims and do-not-claim.** Safe: "Monte Carlo PageRank with stored walks updates
in O(n ln m / ε²) total expected work under random edge arrival (Bahmani et al. 2010)."
Do not claim exactness.

**Citation leads.** Zhang, Lofgren, Goel (dynamic PPR, KDD 2016); FAST-PPR.

**Decision proposed.** reject for the default; note for approximate variants.

## beck-2014-dynamicstar

```yaml
title: "The State of the Art in Visualizing Dynamic Graphs"
authors: Fabian Beck, Michael Burch, Stephan Diehl, Daniel Weiskopf
year: 2014
venue: EuroVis 2014 STAR (journal version: Computer Graphics Forum 36(1), 2017)
record: EuroVis 2014 STAR (Eurographics digital library; no DOI found in Crossref search)
fulltext: author PDF, local copy
local: /home/tux/graphlab/papers/dynamic/2014-beck-star-dynamic-graphs.pdf sha256:fb4d7ceeac361c21a76fc3e65e68ae02288ed3b4a1c11806a598ec7a228aa779
code: none
read: partial
read_parts: [§1 taxonomy (animation vs timeline), layout and evaluation sections]
retrieved: 2026-11-30
area: r9-dynamic
cites: [archambault-2014-dynamicgd]
cited_by: []
```

**Problem and contract.** Survey and taxonomy of dynamic graph visualization: animated
diagrams vs static timelines, node-link vs matrix, and their layouts.

**How it works.** A taxonomy and a catalogue of techniques (§1–§5).

**Results, with their conditions.** A survey; no own measurements.

**Limits.** 2014 version read; the CGF 2017 version was not reachable earlier.

**Takeaways for Everygraph.** Timelines (small multiples, "time as a dimension") and
animation are both legitimate; for a whole-graph map, a change layer on one anchored map
plus timelines of community sizes is within the surveyed design space. Pass to r4.

**Safe claims and do-not-claim.** Safe: "Dynamic graph visualizations split into animated
and timeline-based families (Beck et al.)." Nothing else.

**Citation leads.** CGF 2017 version; GraphDiaries; TimeArcs.

**Decision proposed.** monitor (r4 scope).

## bender-2016-antipersistence

```yaml
title: "Anti-Persistence on Persistent Storage: History-Independent Sparse Tables and Dictionaries"
authors: Michael A. Bender, Jonathan W. Berry, Rob Johnson, Thomas M. Kroeger, Samuel McCauley, Cynthia A. Phillips, Bertrand Simon, Shikha Singh, David Zage
year: 2016
venue: PODS 2016
doi: 10.1145/2902251.2902276
record: crossref:10.1145/2902251.2902276; unpaywall → OSTI 1365241
fulltext: https://www.osti.gov/servlets/purl/1365241
local: /home/tux/graphlab/papers/r9-dynamic/2016-bender-antipersistence.pdf sha256:f580177957d433e3f3fafe992f2f273bd3beba7807cb181a6fd38917cb09fb71
code: none checked
read: partial
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r9-dynamic
cites: [naor-2001-antipersistence]
cited_by: []
```

**Problem and contract.** History-independent external-memory structures: a packed-memory
array, a cache-oblivious B-tree and an external-memory skip list whose on-disk bits
reveal only their content.

**How it works.** A history-independent PMA (randomized rebalancing whose layout depends
only on the set and random bits), used to build the B-tree; amortized O(log² N) element
moves per update w.h.p. (abstract).

**Results, with their conditions.** Simple experiments suggest the practical cost of
history independence over a normal PMA is "not too large" (abstract).

**Limits.** Randomized; small experiments.

**Takeaways for Everygraph.** History independence on storage is achievable even for
mutable structures, at a moderate cost; Everygraph gets it for free because its runs are
immutable and canonically encoded. Evidence only.

**Safe claims and do-not-claim.** Safe: "History-independent PMAs and B-trees exist for
external memory (PODS 2016)." No numbers.

**Citation leads.** Naor & Teague; history-independent dynamic partitioning (PACMMOD
2024).

**Decision proposed.** monitor.

## besta-2023-streamingsurvey

```yaml
title: "Practice of Streaming Processing of Dynamic Graphs: Concepts, Models, and Systems"
authors: Maciej Besta, Marc Fischer, Vasiliki Kalavri, Michael Kapralov, Torsten Hoefler
year: 2023
venue: IEEE Transactions on Parallel and Distributed Systems 34(6), 2023 (arXiv 1912.12740)
arxiv: 1912.12740
doi: 10.1109/TPDS.2021.3131677
record: crossref:10.1109/tpds.2021.3131677; arxiv:1912.12740v4
fulltext: https://arxiv.org/pdf/1912.12740
local: /home/tux/graphlab/papers/r9-dynamic/2023-besta-streaming-survey.pdf sha256:1ecd906a5a9bc32842780a19eef3624be6c94cfd65a3ff29edb3901ba5aa6b5c
code: none
read: partial
read_parts: [abstract, §1, §2 terminology (batch, snapshot), historical-graph exclusion paragraph, §3 models of dynamic computation (batch-dynamic, sliding window)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen, han-2014-chronos]
cited_by: []
```

**Problem and contract.** Taxonomy of streaming and dynamic graph processing frameworks:
architectures, concurrency of updates and queries, data organization, update types,
models of dynamic computation.

**How it works.** A survey of more than 50 frameworks along those axes (§1–§5).

**Results, with their conditions.** A conceptual split worth recording: *historical*
(temporal) graph systems store all past data to query the graph at any past time;
*streaming/dynamic* systems keep one present state, and their snapshots serve ingestion,
not history (historical-graph paragraph, §2). The survey excludes the historical line.

**Limits.** Excludes historical/temporal analytics; many frameworks are distributed.

**Takeaways for Everygraph.** Everygraph sits on the historical side by construction:
every event keeps its time, and every commit stays readable until compaction. That is
why the right analogues are Chronos/LLAMA/DeltaGraph and the table formats, not the
high-rate streaming stores. A sentence for the m9-04 design note: "segments are history,
not an ingestion buffer".

**Safe claims and do-not-claim.** Safe: "Streaming graph systems keep a present state;
historical graph systems keep all past states (Besta et al., §2)." Do not cite it for
historical-system coverage (excluded there).

**Citation leads.** The framework tables (for coverage of storage designs); Kalavri's
stream-processing work (sliding windows).

**Decision proposed.** adopt the framing; monitor.

## bokov-2025-ldleiden

```yaml
title: "LD-Leiden: Local Parallel Community Detection in Large Dynamic Networks"
authors: Grigoriy Bokov, Aleksandr Konovalov, Anna Uporova, Stanislav Moiseev, Ivan Safonov, Alexander Radionov
year: 2025
venue: arXiv preprint (revised 2026)
arxiv: 2502.18497
record: arxiv:2502.18497
fulltext: https://arxiv.org/abs/2502.18497
local: /home/tux/graphlab/papers/dynamic/2025-ld-leiden.pdf sha256:345b546786bcc9f3573b998c8bd53c7d0795c1759abd5b723e712e8cf24308ca
code: none checked
read: partial
read_parts: [abstract, §I contributions, §III method (frozen snapshot stages, mini-batch acceptance, linear aggregate repair), Table IV, stability paragraph (lines 470–490 of our text copy)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sahu-2024-dfleiden]
cited_by: []
```

**Problem and contract.** Local dynamic Leiden that keeps refinement and aggregation
state, repairs aggregates exactly, and states a deterministic consistency rule for
additive updates.

**How it works.** Parallel stages read a fixed snapshot of community state; accepted
moves are applied in mini-batches in which no community is both a source and a target;
by linearity the repaired aggregate weights equal those of a full rebuild (§III, lines
64–72, 208, 275 of our text copy).

**Results, with their conditions.** 48.77× faster than warm-started leidenalg over nine
100-batch real streams, 6.94× faster than DF-Leiden, final modularity ratio 0.996
(Table IV); 5.22× mean speed-up from 1 to 64 threads; final modularity varies 0.38% on
average and 1.49% at worst across 1–64 threads, against 5.11% and 11.87% for DF-Leiden
(stability paragraph). All confirmed at the text.

**Limits.** Still not bit-identical across thread counts; the authors call the method
path-dependent and recommend periodic full refresh (earlier report; not re-located in
this pass).

**Takeaways for Everygraph.** The closest published design to a deterministic
incremental Leiden: frozen-state rounds plus a conflict-free acceptance rule. The
remaining nondeterminism (0.38% Q) comes from what is not ordered; Everygraph would need
a total order on moves within a round. The exact aggregate repair needs integer weights
(m4-06). Supports m9-04's research item; no reservation.

**Safe claims and do-not-claim.** Safe: "LD-Leiden's final modularity varies 0.38% on
average across 1–64 threads, against 5.11% for DF-Leiden." Do not call it deterministic.

**Citation leads.** r3 has this paper too (`2025-bokov-ld-leiden.pdf`); Grappolo;
NetworKit PLM.

**Decision proposed.** monitor; cite in the m9-04 research note.

## budiu-2023-dbsp

```yaml
title: "DBSP: Automatic Incremental View Maintenance for Rich Query Languages"
authors: Mihai Budiu, Tej Chajed, Frank McSherry, Leonid Ryzhyk, Val Tannen (Crossref; arXiv v1 lists four, without Chajed)
year: 2023
venue: PVLDB 16(7) 2023; extended in VLDB Journal 2025
doi: 10.14778/3587136.3587137 (journal: 10.1007/s00778-025-00922-y)
arxiv: 2203.16684
record: crossref:10.14778/3587136.3587137; arxiv:2203.16684 (v1 read)
fulltext: https://arxiv.org/pdf/2203.16684
local: /home/tux/graphlab/papers/r9-dynamic/2023-budiu-dbsp.pdf sha256:ceb677b7e611ea774106554aaa66a1d69dd39e061897f5a6e1cefe4bda2de7ce
code: https://github.com/feldera/feldera [licence not asserted by GitHub, checked through the GitHub API] (successor of the DBSP prototype; not cloned)
read: full
read_parts: [all sections §1–§10 of the PVLDB paper; technical-report appendices not read]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [mcsherry-2013-differential]
cited_by: []
```

**Problem and contract.** A small algebra in which any query (relational, aggregation,
recursion) over a database that changes by transactions gets an incremental version
mechanically, with work proportional to the change for linear operators.

**How it works.** Time is "a counter of the sequence of transactions", not wall-clock
time; the database at time t is the integral I of the stream of changes (§1). Values must
form a commutative group (§2, line 318 of our text copy). Collections are Z-sets: maps
from rows to integer weights, so a deletion is a negative weight (§4). The incremental
version of a query Q is Q^Δ = D ∘ Q ∘ I; linear operators are their own incremental
versions; the chain rule (S1 ∘ S2)^Δ = S1^Δ ∘ S2^Δ composes them (§3). Recursion needs
nested time (§5, not read).

**Results, with their conditions.** A formal framework; performance is not the point of
the parts read.

**Limits.** The theory needs a group: floating-point addition is not associative, so
float aggregates are outside its exactness. It maintains views; it does not define
iterative numeric fixed points such as PageRank.

**Takeaways for Everygraph.**
- *Two clocks.* DBSP's time is the batch counter. Everygraph's appended file has the same
  clock (segment number), and separately an event-time column. "As of batch k" (what the
  file held after k appends) and "as of time T" (events with time ≤ T) are different
  questions; m7-05/m9-04 speak only of the second. Reserve the word and the field: the
  manifest's segment number is the version clock; the graph identity after batch k is a
  function of batches 1…k (see synthesis).
- *Exact maintenance needs a group.* Degrees, multiplicities, event counts and integer or
  decimal pair sums are Z-set aggregates: they update exactly under appends and also under
  retractions (negative weights). This is the formal reason behind ADR 0028 S1 ("no
  appends to float sums"). Keep S1.
- *Retractions as negative weights* fit the reserved retraction runs: a retraction is an
  event with weight −1 for its pair, so multiplicity stays exact. Write this into the
  retraction reservation of m9-04 (text only).

**Safe claims and do-not-claim.** Safe: "Incremental view maintenance is exact and
mechanical for operators over commutative groups (DBSP §2–3)." Do not claim that DBSP
covers floating-point aggregates or iterative graph kernels.

**Citation leads.** Differential Dataflow (McSherry et al., CIDR 2013); Naiad (SOSP
2013); Feldera; incremental Datalog (DRed, counting algorithm); Graphsurge (DD-based
views).

**Full read (2026-11-30, continuation round).** The parts not read before (§ 4.2–§ 4.4, § 5 recursion, § 6
incremental recursive programs and their complexity, § 7 aggregation, grouping,
antijoin, streaming windows and while loops, § 8 implementation, § 9 related work, § 10)
were read now; the appendices of the technical report were not. New points:
(1) *Linearity of SUM assumes exact arithmetic.* SUM is "a linear transformation between
the group Z[A] and the result group (Z, and R respectively)" (§ 7.2); IEEE floating-point
addition is not associative, so it is not a group in practice. DBSP's guarantee that an
incremental SUM equals the recomputed one therefore holds for integers and exact
decimals, not for floats. This is the precise reason behind ADR 0028 S1 (no appends to
float pair sums), now stated from the source. (2) *MIN is not incremental under
deletions*: it is computed "by brute force" with work proportional to the whole
relation (§ 7.2). So a min-label WCC is cheap to maintain under insertions only;
retractions (R6) need per-component state or recomputation. (3) *Recursive queries keep
per-iteration state*: an incremental recursive query does as many fixed-point iterations
as the batch one in the worst case, and its memory grows with the number of iterations,
because it caches the changes of every earlier iteration (§ 6.2), the same cost class as
GraphBolt's per-iteration state. (4) *Time.* DBSP inputs arrive in logical time order;
unlike Differential Dataflow, past values cannot be updated (§ 9); windows are defined on
physical timestamps carried in the data and use bounded memory only when the clock θ is
monotone (§ 7.6.1). Both points support R5: the transaction clock and the event-time
column are distinct, and out-of-order event times break the bounded-window argument.
Takeaways stand; the S1 argument is sharpened.

**Decision proposed.** adopt as the conceptual model for appends and retractions
(text in the m9-04 design note); no code.

## casteigts-2012-tvg

```yaml
title: "Time-Varying Graphs and Dynamic Networks"
authors: Arnaud Casteigts, Paola Flocchini, Walter Quattrociocchi, Nicola Santoro
year: 2012
venue: International Journal of Parallel, Emergent and Distributed Systems 27(5), 2012
doi: 10.1080/17445760.2012.668546
arxiv: 1012.0009
record: crossref:10.1080/17445760.2012.668546; arxiv:1012.0009
fulltext: https://arxiv.org/pdf/1012.0009
local: /home/tux/graphlab/papers/r9-dynamic/2012-casteigts-tvg.pdf sha256:ab4f2e91c20bf08fc21727eb5a8efb29fec1af56b033c8a8231e1ed882c739f5
code: none
read: partial
read_parts: [abstract, §1, §2 the TVG model (presence and latency functions, node presence), §3 journeys (definitions), §3.4 evolving graphs as snapshot sequences]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [latapy-2018-streamgraphs, wu-2014-temporalpaths]
```

**Problem and contract.** A unified model of time-varying graphs from delay-tolerant,
opportunistic and social networks, and a hierarchy of TVG classes by their dynamics.

**How it works.** A TVG is (V, E, T, ρ, ζ): ρ(e, t) says whether edge e is present at t
(presence function), ζ(e, t) how long it takes to cross e starting at t (latency
function); optional node presence and node latency (§2). A *journey* is a sequence of
edges crossed at increasing dates; foremost, shortest and fastest journeys are its
optima (§3). A sequence of static snapshots (an "evolving graph") is a special case
(§3.4).

**Results, with their conditions.** A formal framework.

**Limits.** No storage or algorithmic cost model.

**Takeaways for Everygraph.** The presence/latency pair is the general form of the
"time + duration" reservation of `wu-2014-temporalpaths`: an event with a start and a
latency covers instantaneous contacts (ζ fixed), flights (ζ per event) and intervals.
Use "journey" vocabulary in m7-05's definition, and cite this model as the general case
that Everygraph's event + optional end-time roles approximate.

**Safe claims and do-not-claim.** Safe: "In the TVG model an edge has a presence and a
latency function over time (§2)." Do not claim TVG classes matter for analytics.

**Citation leads.** Xuan, Bui, Ferreira, Jarry (2003, journeys); Holme & Saramäki;
Latapy et al.

**Decision proposed.** monitor; vocabulary only.

## chen-2024-mergegraph

```yaml
title: "Enabling Window-Based Monotonic Graph Analytics with Reusable Transitional Results for Pattern-Consistent Queries (MergeGraph)"
authors: Zheng Chen, Feng Zhang, Yang Chen, Xiaokun Fang, Guanyu Feng, Xiaowei Zhu, Wenguang Chen, Xiaoyong Du
year: 2024
venue: PVLDB 17(11) 2024, pp. 3003–3016
doi: 10.14778/3681954.3681979
record: crossref:10.14778/3681954.3681979
fulltext: https://www.vldb.org/pvldb/vol17/p3003-zhang.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2024-zhang-window-monotonic.pdf sha256:bc70dc6378b34e351d5828b012969f0d46697bf79b8e239fadde0c579ed80519
code: none checked
read: partial
read_parts: [abstract, §1 (Alipay slices, merge cost, three insights), merge-continue-compute model overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: [feng-2021-risgraph]
cited_by: []
```

**Problem and contract.** Monotone graph queries over time windows of a graph stored as
time slices (Alipay: hundreds of millions of transactions a day), where windows recur in
regular patterns.

**How it works.** When a slice is imported, compute *transitional results* for it (the
monotone query's partial result on the slice alone); a window query merges the
transitional results of its slices and continues the computation ("merge-continue-
compute"), instead of merging the slices' graph structure and computing from scratch.
The window's graph is never materialized (§1).

**Results, with their conditions.** Merging graph structure took 72.66% of a window
query over 32 Stack Overflow slices; streaming systems were 8.74× slower than static
recomputation when an update is as large as a slice; MergeGraph averages 11.30× over the
best earlier methods on four applications and seven datasets (§1, abstract).

**Limits.** Monotone queries; patterns of windows known in advance.

**Takeaways for Everygraph.**
- *Per-run partial results computed at append time* are the natural incremental unit
  for a file of segments: a segment could carry, as a result section keyed by the run's
  content, its WCC forest, its degree and event counts, its time histogram. As-of and
  window queries then merge partials. This needs nothing reserved now: result keys are
  free parameters (eg-container § 6), and a run-scoped key can name the run's section
  hashes. Record it as the preferred design for m7-05/m9-04 "many windows".
- Evidence that a large append is better handled by recompute (8.74×) than by a
  streaming system, matching m9-04's "recompute otherwise".

**Safe claims and do-not-claim.** Safe: "Per-slice transitional results merged per window
gave 11.30× on average over earlier methods (MergeGraph, PVLDB 2024)." Do not extend to
non-monotone queries.

**Citation leads.** Tegra; Graphsurge; sliding-window aggregation.

**Decision proposed.** adopt as the design direction for many windows (after 0.1).

## deleo-2021-teseo

```yaml
title: "Teseo and the Analysis of Structural Dynamic Graphs"
authors: Dean De Leo, Peter Boncz
year: 2021
venue: PVLDB 14(6) 2021, pp. 1053–1066
doi: 10.14778/3447689.3447708
record: crossref:10.14778/3447689.3447708
fulltext: https://www.vldb.org/pvldb/vol14/p1053-leo.pdf
local: /home/tux/graphlab/papers/dynamic/2021-deleo-teseo.pdf sha256:2e73c812413df8a83b368d236f31a41eac667fb8a180a2cbc2595fcb20a661da
code: https://github.com/cwida/teseo [GPL-3.0, checked through the GitHub API]; GFE driver https://github.com/cwida/gfe_driver (not cloned)
read: partial
read_parts: [abstract, §1, design overview (sparse arrays in a fat tree, no vertex table)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [su-2025-revisiting, fuchs-2022-sortledton]
```

**Problem and contract.** Transactional storage and analysis of dynamic structural graphs
in main memory.

**How it works.** Edges are stored as (source, destination) keys in sparse arrays —
large arrays with gaps — inside a fat tree; there is no vertex table as primary index.
The authors argue that a vertex table "implies several constraints, often neglected"
on generality and robustness, such as dense ids (abstract).

**Results, with their conditions.** Comparable or better update throughput and scan
latency than other dynamic systems (abstract). Su et al.: 13.19 s vs CSR 4.66 s on lj
PageRank single-threaded (Table 5).

**Limits.** In memory; analytics gap to CSR (third-party measurement).

**Takeaways for Everygraph.** Teseo avoids a dense vertex table because external ids are
sparse and arbitrary. Everygraph keeps dense ids and pays for a dictionary, which is
what lets results and maps be arrays indexed by node; with appends the dictionary grows
by layers (ADR 0028 S5). Teseo's argument does not apply to an analytics engine, but it
names the constraint that matters: dense ids must never be reused or reassigned.

**Safe claims and do-not-claim.** Safe: "Teseo has no vertex table; edges are keyed by
(source, destination) in a fat tree of sparse arrays." No own numbers quoted.

**Citation leads.** GFE driver; Sortledton; Su et al.

**Decision proposed.** reject as a store.

## delta-2026-protocol

```yaml
title: "Delta Transaction Log Protocol"
authors: The Delta Lake project
year: 2026
venue: specification (delta-io/delta, PROTOCOL.md)
record: github:delta-io/delta@6a62fd86d58eea07a57720a80320b29f1130924e (PROTOCOL.md, 2026-09-30)
fulltext: https://raw.githubusercontent.com/delta-io/delta/master/PROTOCOL.md
local: /home/tux/graphlab/papers/r9-dynamic/web/delta-protocol.md sha256:d9b84610c444852888eaa342c079b9efc1f69df2d533a103f2802aca1712cc7c
code: https://github.com/delta-io/delta @ 6a62fd86 (Apache-2.0)
read: partial
read_parts: [outline; Overview; Delta Table Specification intro; Log Compaction Files; Last Checkpoint; Version Checksum intro; Add File and Remove File (dataChange, tombstones); Action Reconciliation; Deletion Vectors (intro, reader rules); Row Tracking (Row IDs, Row Commit Versions)]
read_scope_note: "partial by choice: every section on versions, log replay, compaction, deletes and row ids was read (continuation round, 2026-11-30); column mapping, catalog-managed tables, CDC, clustering and other table features were not, because no takeaway depends on them"
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** A log of atomic commits (actions `add`, `remove`, metadata)
over immutable Parquet files; a table version is the replay of the log.

**How it works.** A `remove` stays as a tombstone until it expires, so readers of an
older version keep working ("Add File and Remove File"). An action with
`dataChange = false` "only rearranges existing data or adds new statistics" — compaction
is declared as no logical change. *Deletion vectors* mark rows of a data file as deleted
without rewriting it; readers must skip them. *Row tracking* distinguishes a "fresh" row
id (base row id of the file + position; changes when a row is copied, e.g. by OPTIMIZE)
from a "stable" row id (materialized in a hidden column when a row is copied, so it
survives rewrites), plus a row commit version.

**Results, with their conditions.** A specification; no measurements.

**Limits.** Many-writer, object-store design.

**Takeaways for Everygraph.**
- Same two lessons as `iceberg-2026-spec`, from an independent design: (1) a commit that
  only rewrites storage is declared as "no data change", so caches and readers can keep
  using results; (2) positional ids are unstable under compaction, and stability needs
  either "never move rows" or a materialized id. For Everygraph's edge ids, materialize
  them (they already are a stored per-event column when cold columns exist).
- *Deletion vectors = retraction runs in bitmap form.* For Everygraph, a retraction that
  targets specific events could be a per-run bitmap over event offsets, rather than
  negative events; which form to use is m9-04's choice. Reserve only the flag.

**Safe claims and do-not-claim.** Safe: "Delta distinguishes fresh and stable row ids;
only stable ids survive compaction." Do not claim performance properties.

**Citation leads.** Delta Lake VLDB 2020 paper (Armbrust et al.); Lance; Iceberg.

**Continuation read (2026-11-30).** Read in addition: Overview, the table-specification
intro, Log Compaction Files, Last Checkpoint, Version Checksum and Action Reconciliation.
Three points support R1. (1) *A table's history is "a single serial history of atomic
versions, named using contiguous, monotonically-increasing integers"*; the snapshot at a
version is defined by replaying the log up to it (Delta Table Specification; Action
Reconciliation). (2) *Compaction never renumbers.* A log compaction file
`<x>.<y>.compacted.json` and checkpoints only aggregate the actions of a range and may
replace the commit files when reading; the versions x…y and their snapshots are
unchanged (Log Compaction Files). Data-file compaction is a commit with
`dataChange = false`. So the *name* of a state is the version number of the logical
history, never a hash of the physical files: R1's chain plays the same role with a
content-derived name. (3) *The log is append-only*, and an optional version checksum
file per commit lets readers detect non-compliant modifications (Version Checksum File):
the analogue of `verify` checking that merged runs equal the batches they replace, the
protection R1 moves away from the identity. Read in part, by choice: column mapping,
catalog-managed tables and the other table features carry no takeaway.

**Decision proposed.** adopt the lessons as reservations; no code.

## deng-2025-bubble

```yaml
title: "Bubble: Towards Scalable Evolving Graph Processing via Mini-Batch Sorting"
authors: Long Deng, Yongkun Li, Zaigui Zhang, Yinlong Xu, John C. S. Lui
year: 2025
venue: SC 2025, pp. 1553–1571
doi: 10.1145/3712285.3759897
record: crossref:10.1145/3712285.3759897
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2025-deng-bubble.pdf sha256:617a21f9e0a11f6718c55d984bd3a58c9c323046d6a1bc2723771abb8b1a6375
code: https://github.com/ldeng-ustc/bubble (not read; licence not checked)
read: full
read_parts: [§1–§6, Figs. 1–14, Tables 1–2; artifact appendix skimmed]
retrieved: 2026-11-30
area: r9-dynamic
cites: [qi-2024-lsgraph, kumar-2019-graphone, pandey-2021-terrace, dhulipala-2019-aspen, yu-2024-lsmgraph]
cited_by: [zhang-2026-dynsurvey]
```

**Problem and contract.** In-memory ingestion of edge *insertions* in batches on many
cores, with analytics between batches. No deletions are described. Results are the
usual GAP kernels on the current graph.

**How it works.** (§3.) Vertex-range partitions; each partition is a MuSEA, one edge
array of (src, dst) pairs split into segments. New edges are appended to an unsorted
tail; when the tail reaches an L2-sized threshold it is sorted in place (pdqsort) and
gets a sparse "adaptive" index (one offset per *g* vertices, index size 1/8 of the
segment). Segments are merged (TimSort's merge) when the *merge efficiency*
Σ Lᵢ / max Lᵢ ≥ α; with α = 2, both the number of segments and the times any edge is
rewritten are at most log₂(N/L) (§3.3.3). Dispatch is lock-free (each dispatcher
reserves blocks at the array tail; holes are filled after the batch, §3.4.1); idle
workers steal sorting work, not merging (§3.4.2). Analytics use a horizontal scan over
segments, a k-way heap iterator for ordered neighbours, and cached degrees (§3.5).

**Results, with their conditions.** Two-socket Xeon Gold 5218R (2×20 cores, 80
threads), 220 GB, data preloaded, batches of 2¹⁶, 4-byte ids, shuffled edges (§4.1).
- Ingestion: 2.46–8.86× the throughput of LSGraph, XPGraph and GraphOne; 90 M edges/s
  on Protein2 (4.2 B edges) (Fig. 11). Bubble-U stops scaling above about 100 M edges/s
  at the memory-bandwidth limit (§4.4).
- Analytics (BFS, PR, CC, TC, GAP code): 0.77–3.29× the competitors; XPGraph is faster
  on PageRank on PR2 (82.9% of Bubble-O's time, Fig. 12b); LSGraph
  is faster on TC and CC on skewed graphs, which the authors attribute to OpenCilk.
- Memory: 55–66% of LSGraph's resident size and 58–96% of GraphOne's, although Bubble
  stores both endpoints, because it keeps no reserved slack (Table 2). On dense PR2
  the per-segment index makes it larger than GraphOne.
- α from 2 to 4 on Friendster: +11.7% ingestion, +13.4% BFS time (Fig. 14).
No comparison with a static CSR; no out-of-core case.

**Limits.** Insert-only. The competitors are other dynamic stores. The ingestion
measure includes all sorts and merges finished.

**Takeaways for Everygraph.**
- *Sorted runs built from cache-sized sorts, merged by a size-ratio rule, are what wins
  ingestion on many cores in memory.* This is the same shape as Everygraph's batch runs
  merged by levels (synthesis § 4), now with a stated bound: a merge rule with
  efficiency ≥ α bounds both write amplification and run count by log_α(N/L). Where:
  m9-04 / m9-11 merge-policy text, as a second derivation beside
  `sarkar-2021-lsmcompaction`. Conditions: append-only batches. Cost: text. Licence:
  idea only. Alternatives: fixed T = 10 leveling (current text). Test: count rewrites
  per edge in the m9-04 merge test.
- *No reserved slack is a space win.* Packed runs used less memory than PMA and block
  stores even with 8-byte edges. Supports keeping runs packed (no gaps).

**Safe claims and do-not-claim.** Safe: "with α = 2, Bubble bounds both segment count
and per-edge rewrites by log₂(N/L) (SC 2025, §3.3.3)." Do not claim it beats CSR or
handles deletions.

**Citation leads.** GastCoCo (queued); LSGraph and Terrace (carded); XPGraph (queued).

**Decision proposed.** monitor; adopt the α bound as a second justification in the
merge-policy text.

## dhulipala-2019-aspen

```yaml
title: "Low-latency graph streaming using compressed purely-functional trees"
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2019
venue: PLDI 2019
doi: 10.1145/3314221.3314598
arxiv: 1904.08380
record: crossref:10.1145/3314221.3314598
fulltext: https://arxiv.org/abs/1904.08380 (full version)
local: /home/tux/graphlab/papers/dynamic/2019-dhulipala-aspen.pdf sha256:bc0454b9ca55954b587c8dfbf3d9374edea2c11e34f9c1e95ccd49b863774d2b
code: https://github.com/ldhulipala/aspen [no licence file, checked through the GitHub API] (not cloned in this pass)
read: partial
read_parts: [abstract, §1, §3 C-trees definition and properties, §7 setup, Tables 1, 2, 12 text, §7.5 Stinger memory, summary bullets]
retrieved: 2026-11-30
area: r9-dynamic
cites: [Ediger et al. 2012, STINGER (no card), macko-2015-llama]
cited_by: [dhulipala-2022-pactrees, su-2025-revisiting]
```

**Problem and contract.** A graph that takes batches of edge inserts and deletes from
one writer while any number of readers run whole-graph queries on consistent
snapshots. In memory. Compressed.

**How it works.** A purely functional vertex tree whose values are edge trees. Each edge
tree is a C-tree: an element becomes a chunk head when a hash of it falls in a 1/b
range; the elements after a head up to the next head form its chunk, stored as a
difference-encoded array (§3). So the chunk contents are a function of the set and the
hash function only, not of the order of the updates. A snapshot is a pointer to the
root; updates copy a path. A "flat snapshot" (an array of pointers to every vertex's edge
tree, O(n) work) removes the log-cost vertex lookup for global algorithms (§1, §5.1).

**Results, with their conditions.** 72-core 4 × Xeon E7-8867 v4, 144 threads (§7).
Memory: Twitter (2.41 B directed edges) 9.42 GB with difference encoding, 15.6 GB
without, 73.5 GB uncompressed trees (Table 2). Global algorithms 1.51× slower than Ligra+
on average (1.2–1.7×) and 1.45× on local ones (§7.7 text); 1.4× faster than GAP and 12×
faster than Galois on average. Batch updates 105–442 M updates/s for batches of 2 B on
com-Orkut (§7.4). 8.5–11.4× less memory than Stinger, 2.8–15.1× faster than LLAMA
(§1).

**Limits.** In memory; one writer; no on-disk format or durability; snapshots live only
while referenced. Its compressed size on Friendster is 19.1 GiB (PaC-trees paper,
Table 4), about 45 bits per directed entry — about twice Everygraph's 23.2.

**Takeaways for Everygraph.**
- *History independence by construction.* Hash-chosen chunk heads make the chunked
  layout of a set independent of update order. Everygraph gets the same property more
  simply: its encoder is a pure function of the lists (ADR 0028 A3, "a merged run is
  byte-identical to the run an encoder writes"). Keep A3; it is what makes `verify` able
  to check a merge byte for byte.
- *Snapshots as a root pointer* = Everygraph's commit (TOC + header flip). Readers of an
  older commit keep reading (eg-container § 11). Nothing to add.
- *Flat snapshot* = the cost of making a multi-run source look like one array. In
  Everygraph the analogue is a merged per-node view over runs (m9-11).

**Safe claims and do-not-claim.** Safe: "Aspen stores Twitter in 9.42 GB and runs global
algorithms 1.51× slower than Ligra+ on average (72 cores)." Do not claim that Aspen is
"comparable to static frameworks" without the 1.2–1.7× range.

**Citation leads.** PaC-trees/CPAM (2022); Ligra+; Stinger; LLAMA; batch-dynamic
algorithms built on Aspen (k-core, connectivity).

**Decision proposed.** reject as Everygraph's store (2× bits, in memory); adopt its
lesson on history-independent layouts (already A3).

## dhulipala-2022-pactrees

```yaml
title: "PaC-trees: supporting parallel and compressed purely-functional collections"
authors: Laxman Dhulipala, Guy E. Blelloch, Yan Gu, Yihan Sun
year: 2022
venue: PLDI 2022
doi: 10.1145/3519939.3523733
arxiv: 2204.06077
record: crossref:10.1145/3519939.3523733; arxiv:2204.06077
fulltext: https://arxiv.org/abs/2204.06077
local: /home/tux/graphlab/papers/dynamic/2022-dhulipala-pac-trees.pdf sha256:6f469e90b12c8986b86c4fe70b2ec54688bb925c4cf832784e700a613fff6820
code: https://github.com/ParAlg/CPAM [MIT, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §4 blocked-leaf definition and space bound, §7 batch bound, §10.5 graphs, Table 4, Fig. 11 text]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen]
cited_by: []
```

**Problem and contract.** Purely functional ordered sets and maps with leaves blocked
into arrays of B to 2B entries, optionally difference-encoded, with parallel batch
operations. Used for streaming graphs as a two-level tree.

**How it works.** A join-based balanced tree whose leaves are compressed blocks (§4).
The space bound on blocks is deterministic, unlike the expectation-only bound of C-trees
(§4, after Theorem 4.2). Batch insert or delete of m elements has the bounds of §7.

**Results, with their conditions.** Memory in GiB (Table 4): Friendster (65.6 M nodes,
3.61 B entries) 14.6 vs Aspen 19.1 (1.30×); Twitter 7.59 vs 9.42. That is about 34.7
bits per entry on Friendster (arithmetic: 14.6 GiB × 8 × 2^30 / 3.61 × 10^9). GBBS's
static difference-encoded arrays are the baseline in Fig. 11; PaC-trees are 1.3–2.6×
smaller than Aspen (§10.5).

**Limits.** "Deterministic chunking" here means a deterministic bound, not a layout that
is independent of the update history: block boundaries depend on the sequence of
joins and splits. The earlier review (sota-dynamic § 0.3 A3) said PaC-trees "chose
deterministic chunking for the same reason" as A3; that reading overstates the paper.
In memory only.

**Takeaways for Everygraph.**
- Even the best functional compressed store costs about 1.5× Everygraph's bits on
  Friendster (34.7 vs 23.2 bits per entry). Static runs remain the cheaper read path.
- Correction for the record: history independence is not a property PaC-trees claim.
  A3 stands on Everygraph's own encoder (a pure function of the lists), not on PaC-trees.

**Safe claims and do-not-claim.** Safe: "PaC-trees store Friendster in 14.6 GiB, 1.3×
less than Aspen (Table 4)." Do not claim that PaC-tree layouts are history independent.

**Citation leads.** CPAM code; "deterministic sampling" references; join-based trees
(Blelloch, Ferizovic, Sun).

**Decision proposed.** reject as a store; monitor.

## dossantos-2025-landscape

```yaml
title: The Current Landscape of Scalable Dynamic Graph Processing
authors: Gabriel G. dos Santos, César A. F. De Rose, Kartik Lakhotia
year: 2025
venue: IEEE Access 13:140364–140381, 2025
doi: 10.1109/ACCESS.2025.3596871
record: crossref:10.1109/access.2025.3596871
fulltext: owner download 2026-11-30 (open access, CC BY 4.0)
local: /home/tux/graphlab/papers/r9-dynamic/2025-dossantos-landscape.pdf sha256:f52680ef7ec713bfdce18a13d7cbcba49a6f9751626a786894fbba587d0e2045
read: full
read_parts: [§I–§VII, Tables 2, 4, 5 and 6 (4 and 5 read as images), Fig. 1; reference list scanned for coverage]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, dhulipala-2019-aspen, vora-2017-kickstarter, mariappan-2019-graphbolt, mariappan-2021-dzig, feng-2021-risgraph, gong-2021-ingress, afarin-2023-commongraph, han-2014-chronos, iyer-2021-tegra, besta-2023-streamingsurvey, hanauer-2022-dynamicsurvey, fan-2017-doable]
cited_by: []
```

**Problem and contract.** A survey of dynamic graph processing (data structures,
frameworks, graph databases, single algorithms), with a small experiment comparing
open-source frameworks.

**How it works.** Papers found in IEEE Xplore, ACM DL and Springer with "dynamic graph"
and "dynamic network", filtered by title and abstract, plus frequently cited works (§III).
Categories: streaming (one version) against temporal (many versions); online against
offline analytics; dependency-based incremental processing; snapshot isolation.

**Results, with their conditions.** Two Xeon Gold 5118 (24 cores), 192 GB. Load 90% of a
static graph, then one batch of the remaining 10%, half insertions and half deletions
(§V). Tables 4–5 (Twitter-2010, BFS):
- Aspen, which recomputes BFS from scratch on its snapshot (no incremental algorithm):
  8.9 s total, 11.4 GB peak;
- KickStarter/GraphBolt/DZiG (dependency trees): 41.3 s, 17.3 GB; RisGraph: 34.5 s,
  25.3 GB; Ingress: 5,824 s total (its incremental step alone ≈ 0.6 s), 10.6 GB.
- Deletions dominate the update time of the dependency-tree systems (4.78 of 5.25 s on
  Twitter).
The authors: "Although we cannot generalize that Aspen is superior … since we only
compared it on a single algorithm."

**Limits.** One batch, one large and mixed (10% of edges, 50% deletions), which favours
recomputation; one algorithm for Aspen; no repetitions or variance reported. The survey
itself does not cover LSM-based stores (LSMGraph, BACH), compression or exactness.

**Takeaways for Everygraph.**
- Third-party evidence for the planner rule of synthesis § 5: on a large batch,
  recomputing on a good snapshot beat the incremental frameworks in time and memory,
  because their dependency structures cost memory and deletions are slow. It does not
  change a rule; it is the first measurement in the area not made by a system's own
  authors.
- Benchmarking warning (§VI-B1): no common procedure exists (base 50–90%, often 10%
  deletions, different metrics); systems are compared indirectly against KickStarter or
  STINGER. Any speed-up from one paper in § 5 is to be quoted with its batch size and
  update mix.
- Coverage check passed: every framework the survey groups as relevant to Everygraph
  (snapshots, temporal frameworks, incremental monotone algorithms) already has a card
  or a queue row, except VeilGraph, LLTGraph, IncGraph and GraphFly, all streaming
  frameworks for online queries, which are out of scope (queue.md).

**Safe claims and do-not-claim.** Safe: "In one 10% mixed batch on Twitter-2010, Aspen
recomputing BFS took 8.9 s and 11.4 GB, against 34.5–41.3 s and 17.3–25.3 GB for
dependency-based incremental systems (dos Santos et al. 2025, Tables 4–5)." Do not
generalize beyond BFS and this batch.

**Citation leads.** Kumar and Revillar (fair comparison of streaming frameworks);
GraphFly (dependency flow); LLTGraph (initial values for incremental PageRank); Ammar et
al. 2022 (memory-bounded differential computation).

**Decision proposed.** no change to rules; use as coverage check and as third-party
evidence for § 5.

## fan-2017-doable

```yaml
title: "Incremental Graph Computations: Doable and Undoable"
authors: Wenfei Fan, Chunming Hu, Chao Tian
year: 2017
venue: SIGMOD 2017, pp. 155–169; extended as ACM TODS 47(2), Article 6, 44 pp., 2022 (Fan and Tian), doi 10.1145/3500930, read 2026-11-30
doi: 10.1145/3035918.3035944
record: crossref:10.1145/3500930 (TODS); SIGMOD doi printed on the paper's first page; author list from the paper; found.tsv (coordinator, 2026-11-30)
fulltext: https://homepages.inf.ed.ac.uk/wenfei/papers/sigmod17-Inc.pdf (accepted version)
local: /home/tux/graphlab/papers/found/10_1145_3035918_3035944.pdf sha256:ee0b18c5fc30afe08c65553e31b62d9b1f457544a452cfcc7b64b6d936d3f657; TODS version /home/tux/graphlab/papers/r9-dynamic/2022-fan-doable-tods.pdf sha256:631fdd8ed9726f7c906ba809f25da45850de83f80a26165b80549c9b8fcd803a (owner download 2026-11-30)
code: none (Java prototypes, not released)
read: full
read_parts: [SIGMOD: all sections §1–§7, Figures 1–8 as text; TODS: §1 (what the extension adds), §3 (Theorem 3.1 and the boundedness model), §5.3 (IncSCC, correctness and complexity, node updates), §6 (all experiments), §7, Table 2; the TODS proofs of §3 and §4–§5.2, §5.4 not re-read]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
found_via: missing.md (high) → owner download via found.tsv; cited by feng-2021-risgraph and sahu-2021-graphsurge
cites: []
cited_by: [feng-2021-risgraph, sahu-2021-graphsurge, gong-2021-ingress]
```

**Problem and contract.** For a query class Q, given G, Q(G) and an update ΔG, compute
the output change ΔO with Q(G ⊕ ΔG) = Q(G) ⊕ ΔO. The paper asks when this can be cheaper
than recomputation *with a guarantee*, not on average.

**How it works.** (§1, §3–§5.) Three measures. *Bounded*: cost polynomial in |ΔG| + |ΔO|
and |Q| (the classical notion). *Localizable*: cost decided by the d_Q-hop neighbourhood
of the updated nodes. *Relatively bounded*: cost polynomial in |ΔG|, |Q| and |AFF|, the
change in the data that a given batch algorithm T inspects. Proofs use a new
"Δ-reduction" that preserves boundedness (Lemma 2).

**Results, with their conditions.** Negative (Theorem 1): regular path queries, strongly
connected components and keyword search are *unbounded* already under a single edge
insertion or a single deletion. Known results quoted (§1, §3): bounded algorithms exist
only for shortest paths with positive lengths; single-source reachability is bounded
under insertions and unbounded under deletions. Positive (Theorems 3–4): keyword search
and subgraph isomorphism are localizable; RPQ and SCC are bounded relative to their batch
algorithms (NFA traversal, Tarjan), at O(|AFF| log |AFF|) per unit insertion for SCC.
Experiments (§6): Java, EC2 r3.4xlarge, 122 GB; DBpedia (4.3M nodes, 40.3M edges) and
LiveJournal (4.9M, 68.5M); random updates with equal insertions and deletions. The
incremental algorithms beat their batch counterparts up to |ΔG| = 25–35% of |G| and are
2.4–11.6× faster at 5–20%; for SCC on LiveJournal only 1.2–2.3×, because large SCCs (77% of
the graph) must be split.

**Limits.** No floating-point kernels (PageRank and other iterative numeric results are
outside the paper). Updates are random; no append-only feed. The batch-update
optimisations are 1.6× on average over unit-by-unit processing.

**TODS 2022 extension (read 2026-11-30).** What it adds (§1 "Related work"): full proofs
of Theorem 3.1; the IncSCC algorithm in detail (§5.3); maximum cardinality matching in
bipartite graphs (MCM), unbounded and bounded relative to Hopcroft–Karp (§3, §5.4); node
insertions and deletions for every algorithm; more experiments.
- *The unboundedness results assume locally persistent algorithms* (§3): per-node
  auxiliary state and pointers to neighbours only, no global index. An algorithm with a
  global structure is outside the theorem.
- *IncSCC under insertions only merges.* Only inter-component insertions can merge
  components and only intra-component deletions can split one; insertions are handled
  on the contracted graph (condensation) with topological ranks, in
  O(|AFF|(|ΔG| + log |AFF|)) (§5.3, Table 2).
- *Experiments* (§6): single-threaded, Xeon 2.3 GHz, 122 GB; DBpedia, LiveJournal,
  MovieLens (20 M edges), synthetic up to 50 M nodes / 100 M edges; insertions = deletions.
  At 5–20% changed edges the incremental algorithms were 1.7–11.6× faster than batch on
  average and stayed faster up to 25–35%; against GraphBolt-based versions they were
  1.3–1.9× faster; on *unit* updates they were 37× (SCC) to 393× (subgraph isomorphism)
  faster than batch; IncSCC was 5.7× faster than the dynamic SCC algorithm DynSCC on unit
  updates. On LiveJournal, IncSCC gained only 1.2–2.3× (77% of nodes in large SCCs).

What changes for Everygraph: with appends only, an SCC result can be *updated* by
merging components on the stored condensation — a relatively bounded method — instead
of "recompute as the only safe default". The result is exact and unique (SCCs do not
depend on order), so it is not a history-keyed result. The capability-sheet entry for
SCC becomes "after an append: update (merge on the condensation), relatively bounded".
Cost: an incremental SCC kernel, only if appends become frequent (m9-04 b); recompute
stays the 0.1 behaviour. Test: after a random append, merged SCC labels equal a full
Tarjan run.

**Takeaways for Everygraph.**
- *Give the capability sheet a precise vocabulary.* The field "after an append" proposed
  in synthesis § 5 can name the guarantee class: **bounded** (cost in the size of the
  change), **relatively bounded** (cost in the change of what the batch kernel reads),
  **localizable** (cost in a neighbourhood), or **none**. For Everygraph's catalog: BFS
  levels and reachability are bounded under insertions only (an append-only `.eg` gives
  only insertions); SSSP with non-negative weights is bounded; SCC is unbounded even
  under one insertion, so an SCC result after an append is "relatively bounded at best";
  under appends only it can be updated by merging on the condensation (TODS § 5.3,
  above), and recomputation stays the 0.1 default. Cost: text in the capability sheet.
- *Insertions and deletions differ in kind*, not only in speed (single-source
  reachability). This supports keeping retractions (R6) out of 0.1 and out of the first
  maintenance issue (m9-04 b): with appends only, the bounded cases apply.
- *Batch the update*: processing a batch together beats unit-by-unit by 1.3–2.6× (§6);
  Everygraph's batches are natural units.

**Safe claims and do-not-claim.** Safe: "SCC, RPQ, keyword search and bipartite matching are
unbounded incremental problems for locally persistent algorithms, even under one edge
update (Fan, Hu, Tian, SIGMOD 2017; Fan and Tian, TODS 2022); single-
source reachability is bounded under insertions only." Do not claim that incremental SCC
is always faster: on LiveJournal the gain was 1.2–2.3×.

**Citation leads.** Ramalingam and Reps (bounded incremental computation, 1996), cited as
[38, 39]; Fan et al. 2011 (incremental pattern matching); the TODS 2022 extension (now read);
Fan et al., "Incrementalizing graph algorithms" (SIGMOD 2021; no card, listed in missing.md).

**Decision proposed.** adopt the vocabulary (bounded / relatively bounded / localizable /
none) for the per-algorithm capability field; no format consequence.

## feng-2021-risgraph

```yaml
title: "RisGraph: A Real-Time Streaming System for Evolving Graphs to Support Sub-millisecond Per-update Analysis at Millions Ops/s"
authors: Guanyu Feng, Zixuan Ma, Daixuan Li, Shengqi Chen, Xiaowei Zhu, Wentao Han, Wenguang Chen
year: 2021
venue: SIGMOD 2021
doi: 10.1145/3448016.3457263
arxiv: 2004.00803
record: crossref:10.1145/3448016.3457263; unpaywall → arXiv 2004.00803v2
fulltext: https://arxiv.org/pdf/2004.00803
local: /home/tux/graphlab/papers/r9-dynamic/2021-feng-risgraph.pdf sha256:31e9bf7feb357e6cf261fd0ec03c379387739c4f8f4c2b693ef6696b7ad57a2e
code: https://github.com/thu-pacman/RisGraph [Apache-2.0, checked through the GitHub API] (not cloned)
read: full
read_parts: [all sections §1–§9; Tables 3–9 and Fig. 10–14 as text; § 1–§ 6.1 read in pass 1, the rest in the continuation round]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [vora-2017-kickstarter]
cited_by: [yu-2024-lsmgraph]
```

**Problem and contract.** Per-update analysis for monotone algorithms (BFS, SSSP, SSWP,
WCC): after each single edge update, the result of the new version is available, at
millions of updates per second.

**How it works.** Results are kept with a dependency tree (one parent per vertex, as in
KickStarter); a deletion of a tree edge invalidates the subtree (§3). Updates are
classified without scanning: an insertion is *safe* if the new edge cannot give a better
value to its destination than the current one; a deletion is safe if the edge is not on
the dependency tree; everything else is unsafe (§5, Fig. 8). Each epoch applies all
safe updates in parallel, then unsafe ones one at a time. Storage: indexed adjacency
lists (per-vertex arrays plus a hash index for high-degree vertices) and sparse arrays
of results; versions are queryable by `version_id` (`get_value`, `get_parent`, §2).

**Results, with their conditions.** Two dual-socket Xeon Gold 6126 servers (24 cores
each), 576 GB, Optane SSD (§6.1). Graphs up to UK-2007 (3.74 B edges) (Table 3). Over
99.9% of updates finish within 20 ms; "2–4 orders of magnitude" over earlier systems for
per-update analysis; better than KickStarter and Differential Dataflow with batches of up
to 20 M updates (§1). Indexes cost 3.25× the raw data in memory (§4 text, line 697 of
our text copy).

Table 4 ("the proportion of updates which modify the results"): with 10%, 50% or 90%
of the edges preloaded, the share of updates that change BFS, SSSP, SSWP or WCC results
is 0.00–0.13 on most graphs and up to 0.50 (BitCoin, WCC, 10% preloaded).

**Limits.** Monotone algorithms only; in memory; high index memory. A batch is "all safe"
only if every one of its updates is; with a few percent of result-changing updates, a
batch of thousands of edges is almost never all safe.

**Takeaways for Everygraph.**
- *A cheap validity test for stored results.* For monotone results stored with a parent
  column (BFS, SSSP), a batch of insertions whose every edge is "safe" leaves the result
  unchanged, and checking that is O(batch) with random reads of two result values per
  edge. By Table 4 this passes only for small batches; for larger ones, continuing the
  monotone computation from the stored result is the exact and cheap path. So after an append, Everygraph could re-key such a result to the new graph
  identity without recomputing it, when the check passes. This needs the result's
  provenance to name the graph identity it was computed on, and a rule that a result may
  be *carried forward* to a later identity with a record of the check. Proposed as a
  reservation (see synthesis: "carried-forward results").
- Single-update latency is not Everygraph's product; batch epochs are.

**Safe claims and do-not-claim.** Safe: "For monotone algorithms, whether an update can
change the result is decidable from the update's endpoints and the current result
(RisGraph §5)." Do not claim RisGraph's latency numbers for batch workloads.

**Citation leads.** KickStarter; Tripoline; GraphFly; Differential Dataflow baseline;
LiveGraph.

**Full read (2026-11-30, continuation round).** The parts not read before (§ 6.2–§ 6.4, § 7 discussion, § 8
related work, § 9 conclusion) were read now; with the earlier read of § 1–§ 6.1 and
Tables 3–4 the paper is read in full. New points: (1) *Crossover with batch size.*
RisGraph's advantage over KickStarter and Differential Dataflow shrinks as batches grow
and holds only up to about 20M updates; for BFS on Twitter-2010, processing a batch of 2M
updates takes about the time of one full recompute in GraphOne (0.76 s); the authors
conclude that "incremental computing does not always optimize the analyzing performance
when processing large batches" (§ 6.4, Fig. 14). This is direct support for the planner
rule "a large append is better recomputed" and for R2(b)'s limit to small batches.
(2) *Why small affected areas.* Under the assumption that updated edges are uniform
samples of the edge set, the mean number of vertices modified per update is bounded by
about D_T/d (dependency-tree depth over mean degree) (§ 7). Real feeds are not uniform
(new edges attach to new nodes), so this bound is optimistic for append-only feeds.
(3) *Road graphs are much worse*: on the USA road network the throughput falls to 26.7K
ops/s for BFS and 4.10K for SSSP, against millions on power-law graphs (§ 7).
(4) *Memory*: 3.25× the raw edge data for unweighted graphs (16 bytes per edge raw),
3.38× for weighted, mostly indexes plus a transpose (§ 6.3, Table 9). An mmap prototype
on UK-2014 (47.6B edges) ran WCC at 262K safe updates per second (§ 6.3).
(5) *Update split used in the tables*: 90% loaded, the oldest 10% deleted and the latest
10% inserted when timestamps exist (§ 6.1); so Table 4's safe rates are for that
mix, not for append-only feeds. Takeaways unchanged; R2(b) gains the explicit batch-size
limit and E3 must measure the safe rate on an append-only replay.

**Decision proposed.** adopt the safe-update test as a design idea for m9-04's
"incremental where cheap"; reject the system design.

## fuchs-2022-sortledton

```yaml
title: "Sortledton: a Universal, Transactional Graph Data Structure"
authors: Per Fuchs, Domagoj Margan, Jana Giceva
year: 2022
venue: PVLDB 15(6) 2022, pp. 1173–1186
doi: 10.14778/3514061.3514065
record: crossref:10.14778/3514061.3514065
fulltext: https://www.vldb.org/pvldb/vol15/p1173-fuchs.pdf
local: /home/tux/graphlab/papers/dynamic/2022-fuchs-sortledton.pdf sha256:b4cf3b014be787cbee34ce34de99c20fcf902ca2e95869df51d2e375766f755d
code: https://github.com/PerFuchs/gfe_driver [GPL-3.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §3 access-pattern study (block size ≥ 256), memory table, §5 MVCC and garbage collection]
retrieved: 2026-11-30
area: r9-dynamic
cites: [deleo-2021-teseo, zhu-2020-livegraph]
cited_by: [su-2025-revisiting]
```

**Problem and contract.** One transactional graph structure for analytics, traversals
and pattern matching on a dynamic graph.

**How it works.** Per-vertex sorted neighbour sets in blocks of at least 256 edges
(below that, block size hurts scans; §3), under a skip-list-like index; MVCC versions
per edge; garbage collected by writer threads (§5).

**Results, with their conditions.** 1.22× of CSR on average for common workloads; memory
2.1× of CSR (abstract); millions of transactional updates per second. The memory table
(around line 245 of our text copy) lists com-friendster among the graphs.

**Limits.** Su et al. measured a larger gap in their framework (`su-2025-revisiting`,
Table 5: 13.06 s vs CSR 4.66 s on lj PageRank, single-threaded) and attribute part of
Sortledton's own result to its adaptive indexing and simpler concurrency protocol (§6.1
of that paper). The gap depends on who measures.

**Takeaways for Everygraph.** Two independent measurements of the same structure differ
by more than 2× relative to CSR — a warning for any number Everygraph quotes about
dynamic stores. Use only the comparison in the same harness. No change to the plan.

**Safe claims and do-not-claim.** Safe: "Sortledton reports 1.22× of CSR on average and
2.1× its memory (PVLDB 2022); Su et al. measure 2.8× on lj PageRank single-threaded."
Do not quote either alone.

**Citation leads.** GFE driver (benchmark framework); Teseo; LiveGraph.

**Decision proposed.** reject as a store.

## gong-2021-ingress

```yaml
title: "Automating Incremental Graph Processing with Flexible Memoization (Ingress)"
authors: Shufeng Gong, Chao Tian, Qiang Yin, Wenyuan Yu, Yanfeng Zhang, Liang Geng, Song Yu, Ge Yu, Jingren Zhou
year: 2021
venue: PVLDB 14(9) 2021; extended as "Ingress: an automated incremental graph processing system", VLDB Journal 2024
doi: 10.14778/3461535.3461550 (journal: 10.1007/s00778-024-00838-z)
record: crossref:10.1007/s00778-024-00838-z; PVLDB doi from the paper's own reference line
fulltext: http://www.vldb.org/pvldb/vol14/p1613-gong.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2021-gong-ingress.pdf sha256:d0b65b15e634c8d419fcfbc893e7124eba7ddce1ce3b78b0ef96495c37a6f4d7
code: none found in this pass (a guessed repository URL did not exist)
read: full
read_parts: [all sections §1–§8, Algorithms 1–2, Theorems 1–3, Figures 5–10 and Table 3 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [mariappan-2019-graphbolt, vora-2017-kickstarter]
cited_by: []
```

**Problem and contract.** Turn a batch vertex-centric algorithm into an incremental one
automatically, choosing how much of the old run to remember.

**How it works.** An update is modelled as *cancellation* of old messages that are now
invalid and *compensation* with new messages (§3). Four memoization policies (§1):
memoization-free (keep only the final result; fits delta-based PageRank, whose sum
aggregation lets negative and positive deltas be applied to the old result),
memoization-path (keep the messages that form the parent paths; fits SSSP),
memoization-vertex (all vertex states per round; GCN forward), memoization-edge (all old
messages; the default, e.g. GraphSAGE with mean). Sufficient conditions for each policy are
checked with the Z3 SMT solver (§1).

**Results, with their conditions.** Twitter-2009, 1% updates: 8.89× faster than GraphBolt
on PageRank and 28.28× faster than KickStarter on SSSP, with 2.26% and 34.26% of their
space (Table 1, §1). Average 15.93× over earlier incremental systems (abstract).

**Limits.** Convergence-based PageRank: the incremental run reaches the same fixed point
within the tolerance, not the same bits. Distributed (GRAPE-based) runtime.

**Takeaways for Everygraph.**
- *Which results can be updated from the result alone* is a property of the algorithm:
  PageRank (sum aggregation, unique fixed point) needs no extra state; SSSP/BFS need the
  parent column; others need per-round state. This belongs in the per-algorithm capability
  sheet that r2/r11 propose (QUESTIONS.md, "a capability sheet per algorithm"): a field
  "update after append: none | from result | from result + parents | per-round state |
  recompute", with "result is equal to from-scratch: exact | to tolerance | no".
- For Everygraph's bit-identity promise, a PageRank updated by deltas is a *different
  result kind* (equal to tolerance only). It may serve as a warm start whose final
  iterations are recomputed, but then the bits depend on the start, so the planner must
  never use it silently for a deterministic request (same rule as the "fast" mode).

**Safe claims and do-not-claim.** Safe: "Delta-based PageRank can be incrementalized
without memoizing anything beyond the result (Ingress §1–2)." Do not claim equality
of the bits with a fresh run.

**Citation leads.** Layph (SIGMOD 2023, same group, layered incremental processing);
GRAPE incremental (Fan et al., "incrementalization of graph algorithms", SIGMOD 2017 /
TODS); delta-based PageRank (Maiter).

**Full read (2026-11-30, continuation round).** The parts not read before (§ 3 policy details, § 4.1–4.3
conditions C1–C5, algorithms and Theorems 1–3, § 5 system and Z3 policy selection, § 6
experiments, § 7, § 8) were read now. New points: (1) *A ladder of state sizes.* Beyond
the previous result, the auxiliary state is O(1) for memoization-free, O(|V|) for
memoization-path, O(r|V|) for memoization-vertex and O(r|E|) for memoization-edge, r the
number of rounds (§ 3, "Space complexity"); the policy is chosen per algorithm from
sufficient conditions (inverse of the update function, partial aggregation, traceability,
single effective message), checked by Z3 in under 50 ms (§ 5.2, § 6.2). PageRank and PHP
are memoization-free (a delta restart from the converged values with cancellation and
compensation messages, § 4.1); SSSP and CC are memoization-path (§ 4.2). (2) *Correctness
is stated in exact arithmetic.* Theorems 1–3 say the restarted computation "converges to
the correct result"; floating-point order and the convergence tolerance are not
discussed. For PageRank the result is equal to a fresh run only to tolerance, as the card
already says. (3) *Speed against recomputation is not the argument for recomputing
PageRank.* With memoization-free PageRank, Ingress stayed faster than recomputation up to
|ΔG| = 20% of |G| on the Euro-Road graph (§ 6.3, Fig. 7), and was 1.07–47.55× faster than
its own recompute baseline at 1% updates (§ 6.2). Only GCN-forward (memoization-vertex)
became slower than recomputation, from 10% updates on. So Everygraph's rule "recompute
PageRank" rests on the determinism contract (equal to a fresh run), not on speed; the
synthesis is corrected accordingly. (4) Tornado "returns erroneous results" for SSSP and
CC because their output depends on the initial state (§ 6.1): independent evidence that
restarting a non-unique fixed point from an old state is unsafe. (5) Setup: AliCloud 52
vCPU, 384 GB; updates are random, equal numbers of insertions and deletions, 1% of |G| by
default (§ 6.1); policy-selection time is excluded from response times.

**Decision proposed.** adopt the capability-sheet field; defer the engine.

## hahn-2014-stablevoronoi

```yaml
title: "Visualization of Varying Hierarchies by Stable Layout of Voronoi Treemaps"
authors: Sebastian Hahn, Jonas Trümper, Dominik Moritz, Jürgen Döllner
year: 2014
venue: IVAPP 2014
doi: 10.5220/0004686200500058
record: crossref:10.5220/0004686200500058
fulltext: author PDF (hpi.de), local copy
local: /home/tux/graphlab/papers/dynamic/2014-hahn-stable-voronoi-treemaps.pdf sha256:3c9880b62247710e1e029dc2ee4137619749621fb8cea96fa66b4a0b5a4fb053
code: none
read: partial
read_parts: [§1, §3 path-based unique identifier and hashed initial sites (lines 185–245 of our text copy)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** Voronoi treemaps of software hierarchies that stay similar
across revisions.

**How it works.** Each node's initial site is derived from a hash of its path in the
hierarchy (a unique identifier per path), so the same node gets the same seed in every
revision and the iterative layout converges near the old result (§3).

**Results, with their conditions.** Visual examples only (Chromium revisions).

**Limits.** No metric; depends on stable paths.

**Takeaways for Everygraph.** *Content-derived seeds give stability without storing the
old map.* For new regions in an anchored update, a seed from a hash of a stable region
key keeps placement deterministic and history-light. It requires the stable region key
noted in `hu-2014-dynamicmaps`.

**Safe claims and do-not-claim.** Safe: "Hash-of-path seeds give stable Voronoi treemaps
across revisions (visual evidence only)." Do not claim measured stability.

**Citation leads.** Balzer and Deussen Voronoi treemaps; Sondag.

**Decision proposed.** adopt as an idea for new regions; no measurement.

## halawa-2021-bitemporal

```yaml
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
```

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

## han-2014-chronos

```yaml
title: "Chronos: A Graph Engine for Temporal Graph Analysis"
authors: Wentao Han, Youshan Miao, Kaiwei Li, Ming Wu, Fan Yang, Lidong Zhou, Vijayan Prabhakaran, Wenguang Chen, Enhong Chen
year: 2014
venue: EuroSys 2014
doi: 10.1145/2592798.2592799
record: crossref:10.1145/2592798.2592799
fulltext: http://pacman.cs.tsinghua.edu.cn/papers_cwg/eurosys2014.pdf
local: /home/tux/graphlab/papers/dynamic/2014-han-chronos.pdf sha256:61318ce954c937eaea9406ca77f5fe679a68f59153ad46629cf90651e48dbbca
code: none
read: full
read_parts: [all sections §1–§8, Tables 1–6, Figures 5–8 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: []
cited_by: [afarin-2023-commongraph]
```

**Problem and contract.** Run iterative graph computations (PageRank and others) on
many snapshots of a temporal graph, in memory, faster than one run per snapshot.

**How it works.** A temporal graph is a series of *activities* — add, delete or modify a
vertex, an edge, or their data, at a time (§4.1). On disk it is a series of *snapshot
groups*: a checkpoint of the whole graph at t1 plus all updates to t2; reading a time t
inside a group merges the checkpoint with the updates up to t; a "redundancy ratio" bounds
the size of a group (§4.1). Both on disk and in memory, the *time-locality* layout puts
the versions of one vertex's data and edges side by side, with a bitmap of the snapshots
that contain each edge (§2, §4.2). *LABS* (locality-aware batch scheduling) processes
all snapshots of a vertex together, one pass over the edges per iteration for all
snapshots (§3).

**Results, with their conditions.** "More than 10 times" faster single-threaded than
running each snapshot separately; "more than a factor of 2" faster on 16 cores than
embarrassingly parallel per-snapshot runs (§1; 4 temporal graphs with billions of edges).

**Limits.** In-memory computation; snapshots must be chosen up front; per-snapshot state
multiplies vertex memory by the number of snapshots.

**Takeaways for Everygraph.**
- *k snapshots of a non-monotone kernel for about one scan per iteration*, at k × the
  vertex state: m7-05 already cites this for PageRank at k time points, budgeted by the
  planner as k × n × 8 bytes. It is also a clean case for the owner's budget concern: the
  planner can pick the batch width k′ ≤ k that fits the budget and run ⌈k/k′⌉ passes —
  graceful degradation, not a cliff.
- *Snapshot groups with a redundancy ratio* are a checkpoint policy: Everygraph's
  levelled merge plays the same role (a merged run is a checkpoint). Nothing to add.
- *"Modify" activities* (last value wins) are a different semantics from events that
  accumulate. Everygraph's columns are per event with sums per pair; a property that is
  overwritten over time (an account's label, an edge's current weight) has no rule yet.
  Note it as an open semantic for m9-04 (not a format reservation).

**Safe claims and do-not-claim.** Safe: "Chronos runs iterative computations on many
snapshots more than 10× faster single-threaded than per-snapshot runs (EuroSys 2014)."
Do not claim the factor for out-of-core runs.

**Citation leads.** ImmortalGraph (TOS 2015 journal version); Kineograph; LLAMA;
DeltaGraph.

**Full read (2026-11-30, continuation round).** The parts not read before (§ 3 parallel and incremental
subsections, § 4.3, § 5 implementation modes, § 6 evaluation, § 7 related work, § 8)
were read now. New points: (1) *The batch width is a measured knob with an optimum.*
Single-threaded gains grow with the batch size, to more than 20× for SSSP on Weibo (pull
mode) at 32 snapshots (§ 6.1, Fig. 5); edge-array accesses for the first PageRank
iteration fall from 757M to 40M on Wiki between batch 1 and 32 (Table 3). With
incremental starts (each batch starts from the result of the previous batch's first
snapshot), gains exceed 60% over plain sequential incremental, but fall when the batch
is too wide, because later snapshots drift from the start (§ 6.1, Fig. 6): "a system
should strike a balance". So the planner's k′ has a cost on both sides, not only memory.
(2) *Insert-only incremental via the intersection.* When snapshots are known in advance,
start from the intersection (or union) of the batch, so that each snapshot is reached by
insertions only (or deletions only) (§ 3.3). For append-only Everygraph data the
snapshots are nested prefixes, so the intersection is the earliest snapshot and the
monotone continuation of § 5 applies directly. (3) *Exactness is not discussed.* Batched
runs keep separate state per snapshot, so a batched result equals a per-snapshot run
only if each snapshot's reduction order is kept; incremental starts are exact only for
monotone kernels. The claim "exact per instance if each keeps its canonical order" in
the synthesis is Everygraph's requirement, not a Chronos result. (4) *Setup*: 2× E5-2665,
16 cores, 128 GB; Wiki 1.87M vertices / 40M edge activities, Weibo 27.7M / 4.9B
(Table 1); X-Stream could not fit Weibo in 128 GB (§ 6.2). Distributed gain is smaller,
up to about 3× (Table 6). (5) The on-disk activity records carry a link `t_u` to the next
activity of the same edge (§ 4.2): a per-edge validity interval, i.e. the interval-edge
model of R7, derived from a log of activities. Takeaways stand.

**Decision proposed.** adopt batched snapshot state as the design for many time points
(m7-05); defer implementation.

## hanauer-2022-dynamicsurvey

```yaml
title: "Recent Advances in Fully Dynamic Graph Algorithms – A Quick Reference Guide"
authors: Kathrin Hanauer, Monika Henzinger, Christian Schulz
year: 2022
venue: ACM Journal of Experimental Algorithmics 27 (arXiv 2102.11169)
arxiv: 2102.11169
doi: 10.1145/3555806
record: crossref:10.1145/3555806; arxiv:2102.11169v6
fulltext: https://arxiv.org/pdf/2102.11169
local: /home/tux/graphlab/papers/r9-dynamic/2022-hanauer-dynamic-survey.pdf sha256:08b5cb464238dba853e677dd775b9fa0fb7c6282ad6fc30c23b9c5e45fb64c5e
code: none
read: partial
read_parts: [abstract, §1, list of §3 problem sections (3.1–3.13), §3.5 k-core, §3.11 graph clustering, §3.12 centralities (opening)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sariyuce-2013-streamingkcore]
cited_by: []
```

**Problem and contract.** A reference guide to theory and engineering results on fully
dynamic graph algorithms (insertions and deletions) per problem: connectivity and BFS/DFS
trees, cycle detection, matching, k-core, subgraph counting, diameter, independent set,
shortest paths, flows, clustering, centralities, partitioning (§3.1–§3.13).

**How it works.** Per problem: theory bounds, then experimental studies (§3).

**Results, with their conditions.** The authors' own diagnosis: theory results "have
received very little attention from the practical perspective. Few of the algorithms are
implemented and tested on real datasets" (abstract). For dynamic clustering (§3.11),
the engineering line is modularity-based (Louvain warm starts, Aynaud and Guillaume's
stability-driven initialisation), with stability between snapshots named as the key
problem.

**Limits.** Quick reference; per-problem depth varies.

**Takeaways for Everygraph.**
- *Negative result for the plan*: for most kernels in Everygraph's catalog, fully dynamic
  algorithms that are both practical and exact are rare; the practical ones handle
  insertions (connectivity, k-core, SSSP with non-negative weights) or are approximate.
  This supports "incremental where cheap (degrees, components, core numbers by exact
  insertion), recompute otherwise" in m9-04, and an honest "recompute" entry in each
  capability sheet.
- Stability as a goal of dynamic clustering is old (Aynaud & Guillaume); Everygraph's
  determinism is a stronger, different property (same input, same output) and does not
  give stability across appends by itself.

**Safe claims and do-not-claim.** Safe: "Few fully dynamic graph algorithms have been
implemented and evaluated on real data (Hanauer et al. 2022)." Do not cite it for
specific speed-ups.

**Citation leads.** Rossetti & Cazabet survey of dynamic community detection (ACM CSUR
2018); Aynaud & Guillaume (stable Louvain); dynamic SSSP experimental studies.

**Decision proposed.** adopt as evidence for the capability-sheet entries.

## hao-2025-rapidstore

```yaml
title: "RapidStore: An Efficient Dynamic Graph Storage System for Concurrent Queries"
authors: Chiyu Hao, Jixian Su, Shixuan Sun, Hao Zhang, Sen Gao, Jianwen Zhao, Chenyi Zhang, Jieru Zhao, Chen Chen, Minyi Guo
year: 2025
venue: arXiv preprint 2507.00839 (venue not confirmed in this pass)
arxiv: 2507.00839
record: arxiv:2507.00839
fulltext: https://arxiv.org/abs/2507.00839
local: /home/tux/graphlab/papers/dynamic/2025-rapidstore.pdf sha256:b8fec00762ab68d23e3f14d1c84c12b38f8defc8e01422dfbc0ae7c589a7963b
code: none checked
read: partial
read_parts: [abstract, §1 problem statement (per-edge versioning cost), design overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: [su-2025-revisiting]
cited_by: []
```

**Problem and contract.** In-memory dynamic graph storage for read-heavy workloads with
concurrent writes.

**How it works.** Decouples read and write management and keeps version data apart from
graph data, instead of per-edge MVCC versions whose checks slow every scan (§1).

**Results, with their conditions.** "Fast and scalable concurrent graph queries"
(abstract); tables not read in this pass.

**Limits.** In memory; venue not confirmed.

**Takeaways for Everygraph.** The same group that measured the 2.4–11× CSR gap
(`su-2025-revisiting`) concludes that per-edge versions must go and versions must be
coarse and separate. Everygraph's commit-level versions (whole runs) are the extreme of
that direction. Evidence only.

**Safe claims and do-not-claim.** Safe: "RapidStore separates version data from graph
data to avoid per-edge version checks." No numbers quoted.

**Citation leads.** su-2025-revisiting; GTX; Spruce.

**Decision proposed.** monitor.

## holme-2012-temporal

```yaml
title: "Temporal Networks"
authors: Petter Holme, Jari Saramäki
year: 2012
venue: Physics Reports 519(3)
doi: 10.1016/j.physrep.2012.03.001
arxiv: 1108.1780
record: crossref:10.1016/j.physrep.2012.03.001; arxiv:1108.1780
fulltext: https://arxiv.org/pdf/1108.1780
local: /home/tux/graphlab/papers/r9-dynamic/2012-holme-temporal-networks.pdf sha256:19e62d667ef3dd20c5380a467fc3990d648d94ae5387d94b66e2c2c1977107f2
code: none
read: partial
read_parts: [§I introduction, §II representations (contact sequences, interval graphs, aggregated graph), §III.A time-respecting paths and reachability, §III.B waiting-time limits, list of randomized reference models (§IV.C headings)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [wu-2014-temporalpaths]
```

**Problem and contract.** A review of networks whose edges are active at given times,
from physics and network science.

**How it works.** Two base representations (§II, Fig. 4): a *contact sequence* — triples
(i, j, t) of negligible duration, equivalently a set of pairs each with a non-empty set
of contact times — and an *interval graph* — pairs with sets of activity intervals
(t, t′). The "aggregated graph" has an edge wherever a pair ever had a contact.
Time-respecting paths (also "journeys", "non-decreasing paths") make reachability
non-transitive and asymmetric (§III.A, Fig. 1); some processes also bound the waiting
time at a node (§III.B). Randomized reference models (shuffled times, randomized
contacts, edge randomization) serve as null models (§IV.C).

**Results, with their conditions.** A review; no new measurements.

**Limits.** Physics-oriented; little on storage or computation at scale.

**Takeaways for Everygraph.**
- *Everygraph's event model is exactly the contact sequence:* ADR 0028's pairs in the
  adjacency with their events (times) beside them is Holme's "set of edges E and, for
  e ∈ E, a non-empty set of times of contacts". The analytic graph of the kernels is the
  aggregated graph. This is evidence that ADR 0028 chose the standard model; no change.
- *Interval graphs are the second standard model* and are not expressible today (a time
  is one instant). Reserve an end-time role beside the time role (same reservation as
  `wu-2014-temporalpaths`), and state that a window over interval edges keeps an edge
  whose interval overlaps the window — a semantic choice to write down when the role is
  added, not now.
- *Waiting-time limits* (Δt) are a parameter of temporal reachability; m7-05's
  definition of time-respecting paths should list it.
- *Temporal null models* (time shuffling) are relevant to honest maps on temporal data
  (r3/r4 scope; pass the lead on).

**Safe claims and do-not-claim.** Safe: "Contact sequences and interval graphs are the
two standard representations of temporal networks (Holme & Saramäki 2012, §II)." Do not
claim the review covers systems or storage.

**Citation leads.** Holme 2015 "Modern temporal network theory: a colloquium" (EPJ B);
Casteigts et al. TVG; Latapy et al. stream graphs; Pan & Saramäki (waiting times);
Kempe, Kleinberg, Kumar (2002).

**Decision proposed.** adopt (vocabulary and model check); reserve the end-time role.

## hou-2024-aeong

```yaml
title: "AeonG: An Efficient Built-in Temporal Support in Graph Databases"
authors: Jiamin Hou, Zhanhao Zhao, Zhouyu Wang, Wei Lu, Guodong Jin, Dong Wen, Xiaoyong Du
year: 2024
venue: PVLDB 17(6) 2024
doi: 10.14778/3648160.3648187
arxiv: 2304.12212
record: s2 citegraph row (DOI 10.14778/3648160.3648187); arxiv:2304.12212v2
fulltext: https://arxiv.org/pdf/2304.12212
local: /home/tux/graphlab/papers/r9-dynamic/2023-hou-aeong.pdf sha256:aa035114f32ad6b98f290a99dd75b03a79a4b25e03742fb14dc7fa50d1a3ec6d
code: none checked
read: partial
read_parts: [abstract, §1 contributions, §2 related work on snapshot+delta, §3 overview of the hybrid storage]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [li-2026-tva]
```

**Problem and contract.** A transactional graph database (built on Memgraph) that keeps
the whole history of vertices, edges and properties and answers temporal queries.

**How it works.** Current storage holds the newest versions; historical storage holds
older ones, moved there asynchronously. History is stored as "anchor + delta": a full
version of an object periodically, and the changes between anchors (§1, §3).

**Results, with their conditions.** 5.73× lower storage and 2.57× lower temporal query
latency than the systems it compares against (abstract).

**Limits.** OLTP database; per-object versions; not an analytics engine.

**Takeaways for Everygraph.** Anchor + delta per object is Chronos's snapshot groups at
object granularity. For Everygraph's append-only events no per-object versions are
needed; the only "modified value" case is a property that is overwritten (see
`han-2014-chronos`), which could later be stored as events with "last value"
semantics. No reservation.

**Safe claims and do-not-claim.** Safe: "AeonG keeps current and historical versions
apart and stores history as anchors plus deltas." Do not compare its latencies with
analytics engines.

**Citation leads.** TVA (2026, same group); Clock-G; T-GQL; Aion.

**Decision proposed.** reject (OLTP); monitor.

## hu-2014-dynamicmaps

```yaml
title: "Embedding, Clustering and Coloring for Dynamic Maps"
authors: Yifan Hu, Stephen G. Kobourov, Sankar Veeramoni
year: 2014
venue: Journal of Graph Algorithms and Applications 18(1) (PacificVis 2012 conference version)
doi: 10.7155/jgaa.00315
record: crossref:10.7155/jgaa.00315
fulltext: http://yifanhu.net/PUB/HuKobourovVeeramoni2014.18.1.pdf
local: /home/tux/graphlab/papers/dynamic/2014-hu-dynamic-maps-jgaa.pdf sha256:5cd70e61c1fc496f3ca782036aeec2ef639bcb6b813f2d9264d8ccf7b42bdf82
code: none (Graphviz-based)
read: partial
read_parts: [§1, §3 clustering heuristic and Rand distance, §4 colour matching (Hungarian) and its evaluation, §5 Procrustes and the s = 0.5 blend, displacement numbers]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [mashima-2011-dynamicmaps]
```

**Problem and contract.** Keep a GMap-style map (clusters drawn as countries) stable
when the graph changes: positions, cluster membership and colours.

**How it works.** (1) Clustering warm-started from the previous one (the first modularity
level only merges pairs that were together before) (§3). (2) Colours: maximum-weight
bipartite matching between old and new clusters by overlap, solved by the Hungarian
algorithm (§4). (3) Layout: start from previous positions, then a Procrustes
transformation (rotation, scale, translation) to the previous drawing, with the scale
blended (s = 0.5) because scaling compounds (§5). New nodes start at their closest
surviving node.

**Results, with their conditions.** Rand distance between successive clusterings 0.0631
without the heuristic, 0.0252 with it (§3; DNA data, 39 nodes, 100 steps). Nodes keeping
their colour: 16.4 → 34.27 of 39 (DNA) and 4.55 → 78.27 of 100 (TV, 38 map pairs)
(§4). Mean node travel 21.41 → 13.19 → 8.43 pixels for independent, initialised, and
Procrustes-aligned layouts (§5). All confirmed at the text.

**Limits.** Graphs of tens to a hundred nodes; no user study.

**Takeaways for Everygraph.** The core recipe for C7 (anchored map update): match regions
by maximum overlap with a fixed tie-break, inherit identity and colour, align positions.
For the `.egmap` this needs a region identity that survives a rebuild: region ids today
are positional (breadth first, larger first; egmap § 3.2), so they change when sizes
change. A u64 `regions.key` array and an `anchor` metadata key can be added in a minor
version (egmap § 5.1: readers ignore unknown arrays; § 8: a minor version may add an
array or a key), so no reservation is needed now. Pass to r4.

**Safe claims and do-not-claim.** Safe: "Overlap matching kept 78 of 100 node colours
against 4.55 at random (Hu et al., TV data)." Do not generalize from ≤ 100-node graphs.

**Citation leads.** Mashima et al.; GMap (Gansner, Hu, Kobourov 2010); TwitterScope.

**Decision proposed.** adopt the recipe for the research issue on map updates (C7).

## huang-2025-bach

```yaml
title: "BACH: Bridging Adjacency List and CSR Format using LSM-Trees for HGTAP Workloads"
authors: Jianfeng Huang, Yihao Cao, Shubing Ren, Baohua Wu, Dongjing Miao
year: 2025
venue: PVLDB 18(5) 2025, pp. 1509–1521
doi: 10.14778/3718057.3718076
record: crossref:10.14778/3718057.3718076
fulltext: https://www.vldb.org/pvldb/vol18/p1509-miao.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2025-miao-bach.pdf sha256:eed1f7eb64c3296129427d113626909ed60d3c2201b0e4551cb14eef39f41a98
code: https://github.com/2600254/BACH [no licence file, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §2 LSM background (tiering vs leveling), §3 overview, §8 setup, §8.2–8.3 result text]
retrieved: 2026-11-30
area: r9-dynamic
cites: [yu-2024-lsmgraph, macko-2015-llama, zhu-2020-livegraph]
cited_by: []
```

**Problem and contract.** A disk-based graph database for mixed transactional and
analytical work: fast edge writes with snapshot isolation, and analytics close to a
static CSR.

**How it works.** A "graph-aware real-time LSM-tree": the memory level holds
adjacency-list tables (writes); a frozen table is compacted into an immutable CSR table
and flushed; deeper levels hold CSR tables of growing size. The merge policy is
"elastic": tiering-like (lower write amplification) or leveling-like (better reads),
chosen from the workload and degree skew (§3, §6). Reads touch at most L runs (L < 5 in
all tests), plus T runs per level under tiering (§8.3).

**Results, with their conditions.** Xeon E7-8860, 384 GB, SATA SSD at 400 MB/s, every
system under a 16 GB cgroup, 32 threads (setup). Transactions: tiering-based BACH 1.08×
leveling, 34.12× LiveGraph, 5.15× LLAMA (without deletions), 12.73× RocksDB (§8.2).
Analytics: leveling-based BACH "comparable to static ChunkGraph" and better than the
others (§8.3 text).

**Limits.** "Comparable" is from figures, not a stated ratio; ChunkGraph is a static
disk-based baseline, not a compressed one.

**Takeaways for Everygraph.**
- *Leveling for reads, tiering for writes* is the standard LSM trade-off, and it holds
  for graph runs: with leveling and fewer than 5 levels, analytics stayed close to a
  static disk store. For a read-mostly engine, m9-04 should choose leveling (as LSMGraph,
  T = 10). Cheapest test: the m9-04 lab experiment with 1, 2, 4, 11 runs.
- The memory budget appears as the size of the in-memory level; a planner can size it
  from what is left of the budget (owner's concern on smooth use of memory).

**Safe claims and do-not-claim.** Safe: "With leveling and fewer than 5 levels, BACH's
analytics were comparable to a static disk CSR (ChunkGraph) under a 16 GB cgroup." Do
not quote a ratio for that comparison.

**Citation leads.** Dostoevsky / LSM design space (Dayan; Sarkar); ChunkGraph (r1);
Aster (SIGMOD 2025, LSM graph DB); LSM-Community (ICDE 2025).

**Decision proposed.** adopt leveling as m9-04's default merge policy (evidence).

## iceberg-2026-spec

```yaml
title: "Apache Iceberg Table Spec (format versions 1–4)"
authors: The Apache Iceberg project
year: 2026
venue: specification (apache/iceberg, format/spec.md)
record: github:apache/iceberg@0ff724da9d835b11de2a472e80ddc45245c4010d (format/spec.md, 2026-11-21)
fulltext: https://raw.githubusercontent.com/apache/iceberg/main/format/spec.md
local: /home/tux/graphlab/papers/r9-dynamic/web/iceberg-spec.md sha256:3dfacf3a154d4ee7d8b5cee91a4505216cf23aa6163b40b1db842dbc457b07d7
code: https://github.com/apache/iceberg @ 0ff724da (Apache-2.0)
read: partial
read_parts: [Overview: optimistic concurrency, sequence numbers, row-level deletes; Row lineage (assignment, example, upgraded tables); Inheritance (sequence numbers, first row id); Snapshots (fields, operation types); Snapshot row ids; Scan planning (delete scope rules); Snapshot references; Retention policy; Deleting files; Table metadata (table-uuid)]
read_scope_note: "partial by choice: every section on versions, identity, lineage and deletes was read in full (continuation round, 2026-11-30); types, partitioning, constraints, statistics, encryption and catalogs were not, because no takeaway depends on them"
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** A table format of immutable data files tracked by manifests;
each commit is a snapshot; readers see the snapshot they loaded; writers commit by an
atomic swap of the metadata pointer. Rows are deleted by delete files (deletion vectors
from v3).

**How it works.** Every commit gets a monotonically increasing *sequence number*,
inherited by the files it adds; delete files apply only to data files with a lower
sequence number ("Sequence numbers"). A snapshot records its `operation`: `append`
(files added only), `replace` (files added and removed "without changing table data;
i.e., compaction"), `overwrite`, `delete` ("Snapshots"). *Row lineage* (v3): each row has
a `_row_id`, assigned at its first commit as the data file's `first_row_id` plus the row's
position, and a `_last_updated_sequence_number`; when a row is moved to another file
(compaction), the writer must copy its existing `_row_id`, so ids survive rewrites ("Row
lineage assignment", rules 1–3). Snapshots can be tagged or branched; retention expires
old snapshots, and a file is deleted only when no retained snapshot uses it.

**Results, with their conditions.** A specification; no measurements.

**Limits.** Designed for object stores and many writers; much of it (catalogs, retries)
does not apply to one local file with one writer.

**Takeaways for Everygraph.**
- *Logical vs physical change.* Iceberg marks compaction as `replace`: same data, new
  files. Everygraph's graph identity for a segmented file is BLAKE3 of the manifest
  (eg-container § 6), so a merge or compaction changes the identity and every stored
  result stops being served, although ADR 0028 S4 promises the results do not change.
  Define the identity of a segmented file from the batches (a chain over batch content
  hashes), not from the runs, before segments are specified (see synthesis R1).
- *Stable row ids across compaction.* Everygraph's edge id is "the index in `edges` of
  each stored event" (eg-columns § 4). With appends it must become
  "first edge id of the run + position", assigned once and copied by merges, as Iceberg
  does; otherwise a compaction that drops retracted events, or reorders runs, renumbers
  edges. Also its width: u32 below 2^32 events, u64 from there (ADR 0028) — an append
  that crosses 2^32 changes the type of the whole column unless the width is per run.
  Reserve both rules (synthesis R3).
- *A version clock separate from event time*: sequence numbers ≈ Everygraph's segment
  numbers; "as of batch k" is a different query from "events with time ≤ T".
- *Named snapshots* (tags) would let a map keep its anchor graph readable after
  compaction; not needed now.

**Safe claims and do-not-claim.** Safe: "Iceberg v3 preserves row ids across compaction
by copying them; positional ids are assigned only at first commit." Do not claim Iceberg
is a model for single-file local formats in general.

**Citation leads.** Delta Lake protocol (row tracking, deletion vectors); Lance format
(stable row ids); DuckLake; Hudi.

**Continuation read (2026-11-30).** Read in addition: § Inheritance and § Scan Planning,
and the `table-uuid` field. Two points sharpen R1 and R6. (1) *Two sequence numbers per
file.* The data sequence number "represents a relative age of the file content", "must
not change unless a column file is added", and is kept when a file is written to a new
manifest; the file sequence number records the snapshot that added the file
(§ Sequence Number Inheritance). So Iceberg already separates *the age of the content*
(stable under rewrites) from *the physical commit that wrote it*. R1's chain over the
batches as first written is the same split applied to the graph identity. (2) *Deletes
are scoped by data sequence number*: a position delete or deletion vector applies to data
files whose data sequence number is less than or equal to its own, an equality delete
only to strictly older ones (§ Scan Planning). This is the "retraction applies to what
came before it" rule that R6 needs, expressed with an order, not a time. (3) *Table
identity is a UUID* generated at creation, checked on refresh; Iceberg does not derive
identity from content. Everygraph's content-derived identity is stricter, which is why
R1 must define it over batches. The spec is read in part, by choice: the rest is
types, partitioning, statistics and catalog rules that no takeaway uses.

**Decision proposed.** adopt the three ideas as reservations (identity by batches,
stable edge ids, a version clock); no code now.

## iyer-2021-tegra

```yaml
title: "Tegra: Efficient Ad-Hoc Analytics on Evolving Graphs"
authors: Anand Padmanabha Iyer, Qifan Pu, Kishan Patel, Joseph E. Gonzalez, Ion Stoica
year: 2021
venue: NSDI 2021
record: usenix:nsdi21/presentation/iyer (no DOI)
fulltext: https://www.usenix.org/system/files/nsdi21-iyer.pdf
local: /home/tux/graphlab/papers/dynamic/2021-iyer-tegra.pdf sha256:da2220ecc7130a59e2cd8bf21467a8b16d7da568d7f67b7909f39c6db11aea4a
code: none checked
read: partial
read_parts: [abstract, §1, §2 limitations of earlier systems, §3 Timelapse abstraction, state-store overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: [han-2014-chronos, mcsherry-2013-differential, vora-2017-kickstarter, mariappan-2019-graphbolt]
cited_by: []
```

**Problem and contract.** Ad-hoc queries on arbitrary time windows of an evolving graph,
and on many related windows, interactively.

**How it works.** *Timelapse*: the graph is a sequence of immutable snapshots; every
operation on a snapshot yields a new snapshot, and users may create their own timelapses
for what-if analysis (§3). A versioned, distributed graph state store built on
persistent (path-copying) data structures holds both graph versions and intermediate
computation state, which an incremental model reuses across windows (abstract, §1).

**Results, with their conditions.** Up to 30× faster than earlier systems on ad-hoc
window workloads (abstract).

**Limits.** Distributed (Spark/GraphX lineage); in memory.

**Takeaways for Everygraph.**
- *Results as snapshots in the same versioned store* — Tegra keeps computation state in
  the versioned store keyed by snapshot. Everygraph already keeps results as sections
  keyed by graph identity; the missing piece is a key that names "which version" in a
  way that survives compaction (synthesis R1).
- What-if snapshots (user-made changes) are out of Everygraph's scope; views cover
  filtering, not edits.

**Safe claims and do-not-claim.** Safe: "Tegra keeps graph versions and computation state
in one persistent versioned store (NSDI 2021)." Do not quote 30× beyond ad-hoc windows.

**Citation leads.** GraphX; ART-based persistent structures; Graphsurge.

**Decision proposed.** monitor.

## khan-2024-oooupdates

```yaml
title: "Dynamic Graph Databases with Out-of-order Updates"
authors: Angelos Christos Anadiotis, Muhammad Ghufran Khan, Ioana Manolescu
year: 2024
venue: PVLDB 17(13) 2024, pp. 4799–4812
doi: 10.14778/3704965.3704984
record: crossref:10.14778/3704965.3704984
fulltext: https://www.vldb.org/pvldb/vol17/p4799-khan.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2024-khan-ooo-updates.pdf sha256:52ffe36cf72255e121b5ed16fa5748afb9d30e569c2adee8b0a0e19174a6678b
code: none checked
read: full
read_parts: [all sections §1–§9, Tables 2–3, Figures 2–13 as text; technical report not read]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [zhu-2020-livegraph, kumar-2019-graphone]
cited_by: []
```

**Problem and contract.** An in-memory dynamic graph database (HAL, "History Adjacency
List") that accepts insertions and deletions arriving out of order relative to their
source ("stream") time, and still answers snapshot queries by stream time.

**How it works.** Each update has a stream time ST (when the source emitted it) and a
database time WT (when it arrived). An update is out of order if it is a deletion
without a received insertion, or if an update with a later ST already arrived (§3).
Insertions and deletions of an edge are paired by a best guess from their stream times;
a late update may "steal" its partner (§3). Per-source history lists keep versions.

**Results, with their conditions.** Dual-socket Xeon E5-2640 v4, 40 threads, 256 GB
(§8.1); graph500 SF 22–26 and three real graphs. Up to 73× higher update throughput and
357× faster analytics than comparable systems (abstract).

**Limits.** In memory; transactional single-update design.

**Takeaways for Everygraph.**
- *Real feeds arrive out of order in event time.* An appended segment may hold events
  older than events of earlier segments. Everygraph's manifest keeps `t_min`/`t_max` per
  run (eg-container § 13), so "as of T" in event time stays correct (filter the runs with
  `t_min ≤ T`), but late data widens the overlap and erodes the "whole runs" shortcut.
  m9-04's design note should measure how many runs a typical feed makes "boundary" runs.
- *Two clocks again*: ST = event time, WT = batch (version) time. An as-of-T result
  depends on both: a later batch can add events before T. Rule to write: a stored
  windowed or as-of result is keyed by the graph identity (version), and may be *carried
  forward* to a later version when every appended run has `t_min > T` (a check on the
  manifest alone). This is a cheap, exact reuse test.
- Retraction pairing (a deletion without its insertion yet) is a real problem for
  retraction runs; if they are ever built, a retraction must name the event it retracts
  (by edge id), not only the pair.

**Safe claims and do-not-claim.** Safe: "Out-of-order arrival in event time is common in
multi-stream feeds and needs explicit handling (Anadiotis et al. 2024, §1, §3)." Do not
quote the 73×/357× without the systems compared.

**Citation leads.** "Catching up with Disorder" (SIGMOD 2025 demo, same group);
bitemporal graph models; stream processing watermarks (Akidau et al., Dataflow model).

**Full read (2026-11-30, continuation round).** The parts not read before (§ 4 data structures, § 5
insertions, § 6 deletions and garbage collection, § 7 queries, § 8.2–§ 8.8 results, § 9)
were read now; the paper is read in full (the technical report [2] was not).
New points: (1) *Both clocks are stored per entry*: every edge entry metadata holds the
write (transaction) time WT and the stream time ST, and a deletion's invalidation record
holds both again (§ 4.2). Snapshot reads filter on WT, while the order of entries
follows ST (§ 7). Direct evidence for R5. (2) *Why the design is hard: deletions name only
the pair.* A deletion of s→d must be paired with "the most likely" insertion of s→d; a
later out-of-order update may "steal" that pairing, and unpaired operations wait in a
staging area (§ 3, § 5.2, § 6, Table 2's ten cases). If a retraction names the edge id it
retracts, as R6 proposes, this ambiguity disappears; R6's "naming the edge id" is thus
not a detail but the rule that keeps retractions deterministic. (3) *Results can depend
on arrival time.* An out-of-order update older than the last garbage-collected version
of its edge is ignored, because it "had already been assumed" (§ 5.2.2, § 6); garbage
collection runs when no running query is older (§ 6.1). The stored state therefore
depends on when updates arrived relative to queries, which Everygraph's contract cannot
accept; batch files with a deterministic order avoid it. (4) *Costs*: per-edge
metadata about 15 GB at the end of the g500-24 update run, and memory keeps growing
because hash-table records are never removed (§ 8.4, Fig. 10); out-of-order insertions
cost up to 20% of insert throughput and 1.3× PageRank time at 90% out-of-order (§ 8.7,
Fig. 13). The out-of-order workloads are synthetic swaps, not a real feed (§ 8.7–8.8).
(5) Setup: 2× E5-2640 v4, 40 threads, 256 GB; GAP kernels through Teseo's LDBC driver
(§ 8.1). Takeaways stand; R6 and R5 gain direct support.

**Decision proposed.** adopt the two rules (carry-forward test by `t_min`; retractions
name events); no format change.

## khurana-2013-deltagraph

```yaml
title: "Efficient Snapshot Retrieval over Historical Graph Data"
authors: Udayan Khurana, Amol Deshpande
year: 2013
venue: ICDE 2013 (arXiv 1207.5777)
arxiv: 1207.5777
doi: 10.1109/ICDE.2013.6544892
record: crossref:10.1109/icde.2013.6544892; arxiv:1207.5777
fulltext: https://arxiv.org/pdf/1207.5777
local: /home/tux/graphlab/papers/r9-dynamic/2013-khurana-deltagraph.pdf sha256:78cd28056acbb62860c33a7df17b5c16bc71ec5abdff96dec2680fa8f06d5620
code: none checked
read: partial
read_parts: [abstract, §1 (DeltaGraph and GraphPool overview), §3 data model (eventlists)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [khurana-2016-hgs]
```

**Problem and contract.** Store the whole history of an evolving network and retrieve
snapshots at arbitrary past times, singly or many at once.

**How it works.** DeltaGraph: a rooted hierarchy whose leaves are snapshots (not
stored), interior nodes are combinations of lower graphs, and edges carry deltas; a
snapshot is built along any root-to-leaf path. Parameters trade disk space against
retrieval time, and parts can be materialized in memory at run time ("adaptively
respond to changing resource characteristics") (§1). History is a sequence of
chronological eventlists (§3). GraphPool overlays many retrieved snapshots on one
in-memory union graph with bitmaps (§1, §6).

**Results, with their conditions.** Analytical models for space and retrieval time
(abstract); measurements not read in this pass.

**Limits.** Distributed key-value backend; snapshot retrieval, not analytics on the
stored form.

**Takeaways for Everygraph.**
- *Materialization of intermediate states chosen at run time by resources* is the same
  idea as a levelled merge plus optional materialized as-of views; it is a smooth use of
  memory (more materialized nodes, faster retrieval), not a cliff. For Everygraph, an
  as-of view over many runs can be materialized when the budget allows and streamed
  otherwise (m7-04's mask-or-materialize decision, extended to time).
- *Union graph with per-snapshot bitmaps* (GraphPool) is the in-memory twin of Chronos's
  layout; for append-only data, a first-snapshot index per event replaces the bitmap.

**Safe claims and do-not-claim.** Safe: "DeltaGraph trades storage for snapshot retrieval
time through a tunable delta hierarchy (Khurana & Deshpande 2013)." No numbers quoted.

**Citation leads.** HGS/TGI (2016); Chronos; LLAMA.

**Decision proposed.** monitor; supports mask-or-materialize for as-of views.

## khurana-2016-hgs

```yaml
title: "Storing and Analyzing Historical Graph Data at Scale"
authors: Udayan Khurana, Amol Deshpande
year: 2016
venue: EDBT 2016 (arXiv 1509.08960)
arxiv: 1509.08960
record: arxiv:1509.08960
fulltext: https://arxiv.org/pdf/1509.08960
local: /home/tux/graphlab/papers/r9-dynamic/2016-khurana-hgs.pdf sha256:49f53e25b55cea4d36e0a4a80cdb172e2ddbf64f8de51a067e8f6c2368f74bea
code: none checked
read: partial
read_parts: [abstract, §1, TGI overview (partitioned deltas, version chains)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [khurana-2013-deltagraph]
cited_by: []
```

**Problem and contract.** Store large historical graphs and run temporal analytics:
snapshots at any past time, histories of single nodes or neighbourhoods.

**How it works.** The Temporal Graph Index (TGI) partitions and encodes the differences
between versions, stored in Cassandra; a Spark-based framework runs temporal analysis
(abstract, §1).

**Results, with their conditions.** Not read in this pass.

**Limits.** Distributed; snapshot retrieval oriented.

**Takeaways for Everygraph.** *Node histories* (all changes of one node over time) are a
query family beside snapshots. In Everygraph's layout, a node's history is its lists in
every run (by event time) — cheap with the sparse per-run index, no new structure. Note
it as a supported access path in m9-04's reading rules.

**Safe claims and do-not-claim.** Safe: "TGI supports snapshots and per-node histories
from partitioned deltas (EDBT 2016)." No numbers.

**Citation leads.** DeltaGraph; Gradoop; Clock-G.

**Decision proposed.** monitor.

## kumar-2019-graphone

```yaml
title: "GraphOne: A Data Store for Real-time Analytics on Evolving Graphs"
authors: Pradeep Kumar, H. Howie Huang
year: 2019
venue: FAST 2019; extended in ACM Transactions on Storage 15(4), 2019
doi: 10.1145/3364180 (TOS version)
record: crossref:10.1145/3364180
fulltext: https://www.usenix.org/system/files/fast19-kumar.pdf
local: /home/tux/graphlab/papers/dynamic/2019-kumar-graphone.pdf sha256:42785384c510181d9a9bbf75bc72cffcc114fc161195fb554be6584b6600c350
code: https://github.com/the-data-lab/GraphOne [GPL-3.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §3 hybrid store, §4, §5.1 phases incl. 5.1.3 durability and 5.1.4 compaction, deletion paragraphs]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [yu-2024-lsmgraph]
```

**Problem and contract.** One store for both batch analytics (on a consistent snapshot)
and stream analytics (on the latest edges), with tunable data visibility.

**How it works.** Updates go to a small circular edge log in arrival order (§4). When
the non-archived edges pass an archiving threshold, worker threads move them into a
per-vertex chained adjacency list, one snapshot per epoch, with versioned degree arrays
shared across epochs (§5.1). Deletions are tombstones: the log entry has a delete bit;
the adjacency list stores the deleted edge as an addition with a negated id, and vertex
deletion adds all its edges as deleted (§4, deletion paragraphs). Durability: the log is
appended to a file by a separate thread with buffered writes and no `fsync` on each
update; "the durable edge log is a prefix of the whole ingested data", and recovery
replays the lost suffix from an upstream source such as Kafka (§5.1.3). Compaction
of per-vertex chains happens much later (§5.1.4).

**Results, with their conditions.** 5.36× higher update rate than a comparable baseline
(abstract); not re-checked at its table in this pass.

**Limits.** In memory with an NVMe log; per-vertex chains degrade scans until compaction;
deletions as negated entries make every reader filter them.

**Takeaways for Everygraph.**
- *Durable prefix + replay* matches Everygraph's crash rule for appends: a commit holds
  whole batches, and the manifest's input fingerprints say which inputs a segment came
  from, so a lost batch is re-appended from its source. Nothing new to reserve; the
  manifest already lists input fingerprints per segment (eg-container § 13).
- *Deletion as a negated or flagged entry in a later run* is the common pattern (also
  LSMGraph's marker). It costs every reader a filter. For Everygraph, retraction runs
  stay reserved, not built (m9-04 C8).

**Safe claims and do-not-claim.** Safe: "GraphOne keeps a log and an archived adjacency
list, and recovers by replaying an upstream source." Do not quote 5.36× without its
table.

**Citation leads.** XPGraph (persistent-memory successor); GraphOne TOS version;
"data visibility" as a term.

**Decision proposed.** reject as a store design; adopt nothing new.

## latapy-2018-streamgraphs

```yaml
title: "Stream Graphs and Link Streams for the Modeling of Interactions over Time"
authors: Matthieu Latapy, Tiphaine Viard, Clémence Magnien
year: 2018
venue: Social Network Analysis and Mining 8(1), 2018
doi: 10.1007/s13278-018-0537-7
arxiv: 1710.04073
record: crossref:10.1007/s13278-018-0537-7; arxiv:1710.04073
fulltext: https://arxiv.org/pdf/1710.04073
local: /home/tux/graphlab/papers/r9-dynamic/2018-latapy-stream-graphs.pdf sha256:250ae1950cf76a734f0b38ef9afd6bc79dcd10498c1378b261b0204ac7b0631c
code: none (the authors' group maintains the "Straph" library; not checked)
read: partial
read_parts: [abstract, §1, §2 notations, §3 stream graphs and link streams, contents of §4–§19 (headings), §19 Δ-analysis and instantaneous links (intro)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [holme-2012-temporal, casteigts-2012-tvg]
cited_by: []
```

**Problem and contract.** A formalism that generalizes graph concepts (density, degree,
paths, components, cliques, clustering, k-cores, centralities) to interactions over
time, consistent with graph theory when time is trivial.

**How it works.** A stream graph S = (T, V, W, E): a time span T, nodes V, node
presence W ⊆ T × V and link presence E ⊆ T × V ⊗ V; a link stream is the case where
every node is present all the time (§3). Sizes are measures over time (lengths of
intervals in continuous time, counts in discrete time, §2). Instantaneous links (zero
duration) are handled by Δ-analysis: each link is taken to last Δ (§19).

**Results, with their conditions.** A formalism; no measurements.

**Limits.** No algorithms at scale; many concepts have no efficient algorithm.

**Takeaways for Everygraph.**
- *Node presence over time* is a distinct concept from link presence. Everygraph's
  window keeps "only nodes that still have an edge" (`design/DECISIONS.md`, "Nodes in a
  view"), i.e. node presence derived from links — the link-stream view. That is a valid,
  standard choice; write it as such in m7-05's design note. No node time column is
  needed for 0.1.
- *Instantaneous events need a Δ* for some measures (temporal degree over a window
  of length Δ): this is m7-05's "time buckets" for aggregates. Consistent; no change.

**Safe claims and do-not-claim.** Safe: "Stream graphs separate node presence from link
presence (Latapy et al. 2018, §3)." Do not claim that the formalism gives efficient
algorithms.

**Citation leads.** Straph library; Viard's temporal cliques; temporal k-cores
(Galimberti span-cores).

**Decision proposed.** monitor; use as vocabulary.

## li-2026-tva

```yaml
title: "TVA: A Version-aware Temporal Graph Storage System for Real-time Analytics"
authors: Wenhao Li, Zhanhao Zhao, Jinhao Dong, Jiamin Hou, Wei Lu, Yunhai Wang, Xiaoyong Du
year: 2026
venue: arXiv preprint 2607.00406 (cited as PVLDB 2026 in Semantic Scholar)
arxiv: 2607.00406
record: arxiv:2607.00406
fulltext: https://arxiv.org/pdf/2607.00406
local: /home/tux/graphlab/papers/r9-dynamic/2026-tva.pdf sha256:ba4a48296954dd4bd342a5892565b844c3c3feca94f2c5663d682c2b37b9e1c2
code: none checked
read: partial
read_parts: [abstract, §1 challenges and contributions, §2 query model (snapshot queries by validity interval), storage overview, §6 setup line and summary numbers]
retrieved: 2026-11-30
area: r9-dynamic
cites: [hou-2024-aeong]
cited_by: []
```

**Problem and contract.** Temporal graph storage with versioned vertices, edges and
properties, for snapshot and time-range queries, with snapshot isolation.

**How it works.** Version metadata is separated from property values; per-vertex
"temporal tables" and hopscotch hashing hold the version metadata of adjacent edges;
"version skipping" reuses what earlier scans found; the store sits on an LSM-tree
whose ordering keeps history readable (abstract, §1, line 1465 of our text copy).

**Results, with their conditions.** Xeon Gold 5220, 128 GB (setup). Up to 9.9× lower
temporal query latency and 2.2× lower storage overhead than AeonG, Clock-G and T-GQL
(abstract, §6).

**Limits.** Transactional store with per-object versions; no analytic kernels at scale.

**Takeaways for Everygraph.** Confirms that the temporal-database line pays per-object
version metadata for updates and deletes that Everygraph does not sell. A snapshot query
there returns "all vertices and edges whose validity intervals intersect t_q" (§2):
interval semantics, which needs the end-time role reserved in `wu-2014-temporalpaths`.

**Safe claims and do-not-claim.** Safe: "TVA reports up to 9.9× lower temporal query
latency than AeonG and others (2026)." Do not treat it as peer-reviewed until the venue
is confirmed.

**Citation leads.** Clock-G; T-GQL; Aion (EDBT 2024).

**Decision proposed.** reject (OLTP); monitor.

## lin-2026-hitleiden

```yaml
title: "Maintaining Leiden Communities in Large Dynamic Graphs"
authors: Chunxu Lin, Yumao Xie, Yixiang Fang, Yongmin Hu, Yingqian Hu, Cheng Chen
year: 2026
venue: arXiv preprint
arxiv: 2601.08554
record: arxiv:2601.08554
fulltext: https://arxiv.org/abs/2601.08554
local: /home/tux/graphlab/papers/dynamic/2026-lin-maintaining-leiden.pdf sha256:d01978b44bc018c874dba7e2db93701e88c09076b69b81cd62a61abc67873e95
code: none checked
read: partial
read_parts: [abstract, §I, method overview (incremental movement, incremental refinement, incremental aggregation with per-level connected components), experiment setup line, production case studies (Fig. 23–24 text)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sahu-2024-dfleiden]
cited_by: []
```

**Problem and contract.** Keep a Leiden hierarchy current under batches of edge updates
at ByteDance scale (anomaly detection, social recommendation, Graph-RAG summaries).

**How it works.** The whole hierarchy is kept: per level, the sub-communities as
super-vertices, and the connected components that refinement needs; updates propagate
level by level (incremental movement, refinement, aggregation) (abstract, §I).

**Results, with their conditions.** "Up to five orders of magnitude" faster than earlier
dynamic Leiden on small batches (abstract); 7.7× in one production case and 56.1× for
Graph-RAG with 0.8% of the token cost (Fig. 23–24 text); Intel Xeon Platinum (setup
line). The implementation is sequential.

**Limits.** Sequential; no determinism discussion; equality with a static run not
claimed.

**Takeaways for Everygraph.** Keeping the hierarchy and per-level aggregates is the
right state for incremental community updates — the same state Everygraph's hierarchy
artifact (m4-06) stores with integer weights. Evidence that the stored hierarchy is
"incrementally useful" if Everygraph ever builds this. No reservation beyond keeping
m4-06's exact integer aggregates.

**Safe claims and do-not-claim.** Safe: "HIT-Leiden maintains the full hierarchy with
per-level component information." Do not quote "five orders of magnitude" without
"up to" and the batch size.

**Citation leads.** Production users (ByteDance); Graph-RAG community summaries.

**Decision proposed.** monitor.

## liu-2022-batchkcore

```yaml
title: "Parallel Batch-Dynamic Algorithms for k-Core Decomposition and Related Graph Problems"
authors: Quanquan C. Liu, Jessica Shi, Shangdi Yu, Laxman Dhulipala, Julian Shun
year: 2022
venue: SPAA 2022 (arXiv 2106.03824)
arxiv: 2106.03824
doi: 10.1145/3490148.3538569
record: crossref:10.1145/3490148.3538569; arxiv:2106.03824
fulltext: https://arxiv.org/abs/2106.03824
local: /home/tux/graphlab/papers/dynamic/2022-liu-batch-dynamic-kcore.pdf sha256:71cc7e87b6f0e3230aa8e672f472b116be07c2cdf5efec8dc3c669aee6e42b2c
code: in GBBS (not cloned)
read: partial
read_parts: [abstract, §1 contributions and results summary, §4 level data structure (overview), deterministic-version paragraphs]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sariyuce-2013-streamingkcore]
cited_by: []
```

**Problem and contract.** Maintain a (2 + ε)-approximation of every vertex's core
number under batches of insertions and deletions, in parallel.

**How it works.** A parallel level data structure (PLDS), inspired by sequential level
structures: vertices sit on O(log² n) levels and move level by level in synchronous
rounds; randomized and deterministic versions are given (§1, §4).

**Results, with their conditions.** 30-core machine with two-way hyper-threading, 11
graphs: up to 114.52× over the best parallel implementation, 544.22× over the best
approximate sequential algorithm, 723.72× over the best exact sequential one (abstract);
graphs orders of magnitude larger than earlier studies.

**Limits.** Approximate; the approximate values depend on the update history.

**Takeaways for Everygraph.** Fast parallel core maintenance exists only in approximate
form. Everygraph's core numbers are exact (m3-07); for appends, either exact sequential
maintenance (`sariyuce-2013-streamingkcore`) for small batches or recomputation. A
labelled approximate variant is possible later but not needed.

**Safe claims and do-not-claim.** Safe: "PLDS maintains (2 + ε)-approximate core numbers
under batches, up to 114.52× faster than the best parallel baseline (30 cores)." Do not
call it exact.

**Citation leads.** GBBS; Sarıyüce et al.; Hanauer et al. survey.

**Decision proposed.** reject for the default; monitor.

## liu-2023-mbfgraph

```yaml
title: "MBFGraph: An SSD-based External Graph System for Evolving Graphs"
authors: Chun-Yi Liu, Wonil Choi, Soheil Khadirsharbiyani, Mahmut Kandemir
year: 2023
venue: SC 2023, pp. 1–13 (the PDF's own title reads "An SSD-Based Analytics System for Evolving Graphs")
doi: 10.1145/3581784.3607070
record: crossref:10.1145/3581784.3607070
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2023-liu-mbfgraph.pdf sha256:38459365f5420c0551469f1e093d2cc4f18b8d1cd61ad1aded25f2f597014969
code: not checked
read: partial
read_parts: [§1–§4, §5 overview (MBF-query, MBF-construct, MBF-sort), §6.1 setup, §6.3 static and evolving results, FPR analysis]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [yu-2024-lsmgraph, zhang-2026-dynsurvey]
```

**Problem and contract.** Fully external analytics (X-Stream model) on an SSD with a
few GB of RAM, where the edge file is not sorted because the graph keeps changing.

**How it works.** (§5.) One Bloom filter of source ids per 1–2 KB edge block — millions
of filters. In an iteration with few active vertices, the active set is tested against
every filter (SIMD) and only matching blocks are read; above a threshold of active
vertices (2.7 M) the plain full scan is used. MBF-sort groups edges by filter hash to
lower false positives without a full sort. Updates are appended to the edge file;
deletions are purged.

**Results, with their conditions.** 4-core i7-4790, one SATA SSD (Samsung 870 EVO,
≈500 MB/s), 4 GB RAM; graphs 15–475 GB (§6.1). On the 475 GB web graph, 24% less time
than GridGraph for BFS and 60% for PageRank (Fig. 9c). The false-positive rate grows with
the frontier: 0.0001% → 20% over the first six BFS iterations (12 to 945,268 active
vertices). Evolving case: 10 M insertions or deletions on two graphs.

**Limits.** SATA-class device and an X-Stream baseline; the win is in sparse iterations
only; an evolving test of 10 M edges is small against 63 B.

**Takeaways for Everygraph.**
- *A sorted run with a sparse index already gives exact block skipping*; Bloom filters
  are for data that is not sorted. Everygraph sorts every run at append time, so the
  technique has no place. It would matter only if an unsorted append log were read by
  kernels before its merge — which synthesis § 4 avoids. Where: none. Licence: idea.
- The frontier-size switch (skip-by-index below a threshold, full scan above) matches the
  direction-optimizing and r1-ooc sparse/dense rules; nothing new.

**Safe claims and do-not-claim.** Safe: "per-block Bloom filters cut BFS 24% and PageRank
60% against GridGraph on a 475 GB graph with 4 GB RAM on one SATA SSD (SC 2023)." Do not
generalise to NVMe or to sorted layouts.

**Citation leads.** GraphSSD; LUMOS (r1-ooc).

**Decision proposed.** reject.

## macko-2015-llama

```yaml
title: "LLAMA: Efficient graph analytics using Large Multiversioned Arrays"
authors: Peter Macko, Virendra J. Marathe, Daniel W. Margo, Margo I. Seltzer
year: 2015
venue: ICDE 2015, pp. 363–374
doi: 10.1109/ICDE.2015.7113298
record: crossref:10.1109/icde.2015.7113298; s2:c96bc5bc307d802f8dc6d1abb2ded9f2fc60109c
fulltext: owner download 2026-11-30 (Harvard DASH open-access copy, http://nrs.harvard.edu/urn-3:HUL.InstRepos:22713050)
local: /home/tux/graphlab/papers/r9-dynamic/2015-macko-llama.pdf sha256:5495d17ca4e715d05967f71408b72346341db75e088807494614db076ed22898; code at /home/tux/graphlab/scratch/competitors/llama
code: https://github.com/goatdb/llama @ cbc97393442d810d68cf9f92f238d9424586b45d (BSD-style, Harvard College and Oracle Labs, 2014)
read: full
read_parts: [paper §I–§VII, Tables I–III, Figs. 1–8; code read earlier: README.txt, ll_mlcsr_helpers.h, ll_mlcsr_sp.h, ll_mlcsr_graph.h]
retrieved: 2026-11-30
area: r9-dynamic
cites: [khurana-2013-deltagraph, han-2014-chronos]
cited_by: [yu-2024-lsmgraph, su-2025-revisiting, dhulipala-2019-aspen]
```

**Problem and contract.** A mutable graph store based on CSR that stays close to static
CSR speed in memory, works out of memory, and keeps each batch of updates as a
read-only snapshot for whole-graph analysis on a consistent view (§I).

**How it works (paper and code agree).**
- *Snapshots as levels* (§II): the first load is snapshot 0; each later batch is a delta
  snapshot holding only the new edges. A node's list is a chain of fragments; each delta
  fragment ends with a 16-byte continuation record to the older fragment.
- *Vertex table* (§II-A): one multiversioned array (LAMA), copy-on-write by pages through
  an indirection array; a snapshot copies only the indirection array. Each vertex entry
  holds (snapshot, offset, fragment length, degree). 16 snapshots per file on disk; data
  loaded by `mmap`.
- *Deletions* (§II-B): by default the whole list is rewritten into the new snapshot
  without the edge; optionally a deletion vector ("deleted in snapshot k"), stored in the
  top 16 bits of a 64-bit target id.
- *Writes* go to an in-memory delta map; a snapshot is cut from it. Merging (§II-E):
  "for each vertex, read its adjacency list, sort it … and write it out"; only the
  most recent snapshots can be merged.
- Design choices measured (§III): writing only new edges per snapshot beat writing whole
  lists once the graph falls out of memory; an own buffer pool with pin counts or hazard
  pointers cost 50% (PageRank) to 200% (triangle counting) over `mmap` *in memory*
  (§III-D); the LAMA indirection cost 5.0% on triangle counting and nothing measurable
  on PageRank (§III-C).

**Results, with their conditions.** Commodity: Core i3, 4 threads, 8 GB RAM, Samsung 840
Pro SSD; BigMem: 64-core Opteron, 256 GB. Twitter-2010 (1.47 B edges, 11.9 GB in LLAMA)
is out of memory on Commodity.
- One snapshot, Twitter on Commodity (Table I-b): PageRank 10 iterations 607.6 s vs
  GraphChi 1,260.9 and X-Stream 1,942.9; BFS 233.8 vs 1,334.9 and 1,124.7. In memory on
  BigMem, LLAMA is 3% (PageRank) to 18% (BFS) slower than Green-Marl's immutable CSR on
  Twitter (§V-B).
- *Many snapshots* (§V-C, Figs. 3–4; Twitter, Commodity, 80% base + 20% spread uniformly
  over the other snapshots, the authors' worst case): PageRank slows 1.2% per snapshot
  from 1 to 11 snapshots, then 0.08% per snapshot to 101 and 0.04% to 201; BFS 1.8%, then
  0.25% and 0.09%. Size grows from about 12 GB (1 snapshot) to 22 GB (11) and 187 GB
  (201), mostly the per-snapshot vertex tables; keeping only the newest vertex table
  gives about 14.5 GB at 201 (21% over one snapshot). Merging all snapshots takes almost
  the same time at any count (I/O bound).
- Steady state proposed: a snapshot every 10 s and merges of 12 at a time keep at most
  24 snapshots (§V-C).

**Limits.** Ids are 64-bit by default; deletions with persistence are "currently broken"
in the released code's README; LSMGraph reports LLAMA "cannot handle deletion operations
correctly" (`yu-2024-lsmgraph` §5.2). Only recent snapshots can be merged. Third parties
measured Aspen 2.8–15.1× faster (`dhulipala-2019-aspen` §1) and LLAMA at 4.2× LSMGraph's
space (`yu-2024-lsmgraph` §5.4).

**Takeaways for Everygraph.**
- *Reads over several runs cost little, out of core, on an SSD*: about 1–2% per run for
  the first ten runs and much less after (PageRank, BFS; one graph). This is the closest
  published answer to E1 (§ 10 of the synthesis) and supports leveled merging with a
  small number of runs. It is one system and one graph; E1 is still needed for
  Everygraph's compressed runs and canonical merged order.
- *Space, not speed, is what many versions cost*: a full vertex index per version grew the
  store 15× at 201 versions. Everygraph keeps a sparse index per run and readable older
  commits; it must not keep a dense per-version node index.
- *Edge ids must not depend on run position* (R3): LLAMA's code encodes edges as
  `(level, index)`, which changes meaning on merge.
- A deletion as "visible until snapshot k" in the edge record is one more form of
  retraction to compare in m9-04 (R6).

**Safe claims and do-not-claim.** Safe: "In LLAMA, PageRank slowed about 1.2% per
snapshot over the first 11 snapshots and about 0.08% per snapshot after, out of core on an
SSD (Macko et al. 2015, §V-C)." Do not generalize to compressed runs or to other graphs.

**Citation leads.** Macko's PhD thesis (Harvard 2015); Lin, Chau, Kang (mmap for graph
computation, BigData 2013); GraphOne; LSMGraph.

**Decision proposed.** reject as a design; adopt its multi-snapshot measurement as prior
evidence for E1.

## mariappan-2019-graphbolt

```yaml
title: "GraphBolt: Dependency-Driven Synchronous Processing of Streaming Graphs"
authors: Mugilan Mariappan, Keval Vora
year: 2019
venue: EuroSys 2019
doi: 10.1145/3302424.3303974
record: crossref:10.1145/3302424.3303974
fulltext: https://www.cs.sfu.ca/~keval/contents/papers/graphbolt-eurosys19.pdf (author page)
local: /home/tux/graphlab/papers/r9-dynamic/2019-mariappan-graphbolt.pdf sha256:6914edd93f2d5ef9610e021aa5301f6abb364bb4f71de42e2afc65f45aa8f955
code: https://github.com/pdclab/graphbolt [MIT, checked through the GitHub API] (not cloned)
read: full
read_parts: [§1–§4 incl. Theorem 4.1 statement, Algorithms 1–2, §5.1 setup, §5.2 Table 5 text]
retrieved: 2026-11-30
area: r9-dynamic
cites: [vora-2017-kickstarter, mcsherry-2013-differential]
cited_by: [mariappan-2021-dzig, gong-2021-ingress]
```

**Problem and contract.** Update the result of an iterative synchronous (BSP) algorithm
— PageRank, belief propagation, CoEM, collaborative filtering, label propagation,
triangle counting — after a batch of edge insertions and deletions, so that the result
equals what BSP would produce on the new graph for the same number of iterations.

**How it works.** Reusing the old fixed point as a warm start gives wrong values for
non-monotone algorithms: Table 1 shows 1.6 M vertices with relative error above a
threshold after a stream of updates (§2.2). GraphBolt instead records, per vertex and
iteration, the *aggregated* input value g_i(v) (not per-edge contributions), which cuts
the tracked state from O(|E|·t) to O(|V|·t) for t iterations (§3.2). After a mutation it
replays iterations: for each iteration it `retract`s the old contributions of deleted or
changed edges and `propagate`s new ones into g_i, then recomputes the vertex values
(Algorithm 2, §4.2). Horizontal pruning stops tracking after some iteration; vertical
pruning drops values that stopped changing; past the tracked iterations it falls back to
plain change propagation ("hybrid execution", §3.2–4.2). Theorem 4.1 states that each
refined g_i^T uses the correct previous values; the proof is omitted.

**Results, with their conditions.** System A: 32 cores, 231 GB; System B (r5.24xlarge):
96 cores, 748 GB (Table 3). 50% of edges loaded, the rest streamed with mixed deletions;
10 iterations (5 on Yahoo) (§5.1). GraphBolt beats GB-Reset (same engine, restart) by
1.2–32× depending on algorithm and graph (Table 5, e.g. BP on Twitter 10.48–14.39×), with
1K–100K mutations per batch. Correctness was "validated … by comparing final results"
(§5.1); the paper does not say whether the comparison was exact or within a tolerance.

**Limits.** The equivalence holds in exact arithmetic: retract-then-propagate in floating
point does not give the same bits as a fresh sum in a fixed order. Memory grows with
iterations × vertices that change. Fixed iteration counts only; convergence-based stops
are outside the theorem.

**Takeaways for Everygraph.**
- *A result can be "incrementally exact" only for fixed-iteration BSP and exact
  arithmetic.* For floating-point kernels, Everygraph's bit-identity promise and
  GraphBolt-style refinement conflict, unless the per-iteration aggregates are kept in
  integer or fixed point (m4-02 weights resolution) or the update re-sums the touched
  vertices' inputs in canonical order (cost: re-reading those lists). Record this as a
  rule for m9-04: an incrementally updated float result is a different result kind (keyed
  by its batch history), unless it is recomputed in canonical order.
- *The state an updatable result needs* is per-iteration per-vertex aggregates, O(|V|·t)
  values before pruning. For PageRank on Friendster at 20 iterations in f64 that is
  65.6 M × 20 × 8 B ≈ 10.5 GB (arithmetic, not measured) — far more than the result
  (0.5 GB). Not worth storing in `.eg` by default; at most a planner option.
- Nothing must be reserved in the format for this now; a stored result's provenance
  only needs to say which graph identity and which batch history it reflects (see
  synthesis, identity rules).

**Safe claims and do-not-claim.** Safe: "GraphBolt keeps per-iteration vertex
aggregates (O(|V|·t)) to give BSP-equivalent incremental results." Do not claim:
"GraphBolt's incremental results are bit-identical to recomputation" (not stated; false
in floating point in general).

**Citation leads.** DZiG (sparsity); KickStarter; Differential Dataflow comparison
(§5); GraphIn; Ingress (automates the choice of memoization).

**Decision proposed.** defer (research only); adopt the rule on exactness above.

## mariappan-2021-dzig

```yaml
title: "DZiG: Sparsity-Aware Incremental Processing of Streaming Graphs"
authors: Mugilan Mariappan, Joanna Che, Keval Vora
year: 2021
venue: EuroSys 2021
doi: 10.1145/3447786.3456230
record: crossref:10.1145/3447786.3456230
fulltext: https://www.cs.sfu.ca/~keval/contents/papers/dzig-eurosys21.pdf (author page)
local: /home/tux/graphlab/papers/r9-dynamic/2021-mariappan-dzig.pdf sha256:aa83a37e276a3b3bb564dd6cf3280794175821dd44d5f0c8d6232e22fbe5804c
code: none checked
read: partial
read_parts: [abstract, §1 contributions, §2 problem, §4 DelZero definition and correctness paragraph, §5 dependency tracking]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mariappan-2019-graphbolt, vora-2017-kickstarter]
cited_by: []
```

**Problem and contract.** GraphBolt-style dependency-driven refinement with BSP
guarantees, made efficient when changes are sparse.

**How it works.** It treats a change smaller than a user threshold as a "DelZero" and does
not propagate it, so the refinement keeps the sparsity of convergent iterations; it
switches adaptively to plain change propagation when work becomes very sparse; it uses
dynamic adjacency lists (§1, §4). The paper says plainly that with a float threshold
(1e-2 in its PageRank example), "the values visible to the target vertices … may not be
exactly equivalent to the aggregation values of the source vertices" (§5).

**Results, with their conditions.** Effective up to more than 10 million simultaneous
mutations, faster than GraphBolt, Aspen, GraphOne, LLAMA and Stinger on its benchmarks
(§1 claims; tables not re-checked in this pass).

**Limits.** Equivalence to BSP holds only modulo the DelZero threshold: it is BSP with
selective scheduling, not BSP on the new graph from scratch.

**Takeaways for Everygraph.** Confirms the rule written in
`mariappan-2019-graphbolt`: dependency-driven incremental results of float kernels are
not the from-scratch result. Everygraph should not promise "incremental PageRank equals
fresh PageRank"; at most it can offer a labelled, history-keyed variant.

**Safe claims and do-not-claim.** Safe: "DZiG skips changes below a threshold, so its
results are equivalent to BSP only up to that threshold." Do not claim bit-equivalence.

**Citation leads.** Tornado; GraphBolt; follow-ups by Vora's group (e.g., MEGA, Jetstream).

**Decision proposed.** defer.

## mashima-2011-dynamicmaps

```yaml
title: "Visualizing Dynamic Data with Maps"
authors: Daisuke Mashima, Stephen G. Kobourov, Yifan Hu
year: 2011
venue: IEEE PacificVis 2011 (journal version in IEEE TVCG 2012)
doi: 10.1109/PACIFICVIS.2011.5742385
record: crossref:10.1109/pacificvis.2011.5742385 (TVCG 2012 version: 10.1109/tvcg.2011.288)
fulltext: http://www2.cs.arizona.edu/~kobourov/pacvis11.pdf
local: /home/tux/graphlab/papers/dynamic/2011-mashima-dynamic-data-maps.pdf sha256:860327d019669c1ddf384f044fee8ec66887dba45a3d41962f82180ccc10c1ba
code: none
read: partial
read_parts: [§1, §3 pipeline (canonical map, base map, daily frames; Fig. 1), §4 heat map and staged transitions]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [hu-2014-dynamicmaps]
```

**Problem and contract.** Show how a large dataset (last.fm artists) changes over time on
a map that users can keep reading.

**How it works.** One "canonical map" is built from all crawled artists and refreshed
rarely; each frame takes the top 250 artists of a day and places them at their canonical
positions; a heat map and staged appear/disappear transitions show change (§3, Fig. 1).
The authors note that too much stability hides change, hence the explicit change layer.

**Results, with their conditions.** A system and examples; no user study.

**Limits.** The canonical map must be refreshed eventually ("updating a canonical map is
anyway mandatory"), which breaks continuity.

**Takeaways for Everygraph.** The simplest deterministic policy for map updates: keep
the map built at version k as the anchor, place new data on it, and rebuild it on a
schedule or when its quality falls; always show what changed. Deterministic as a
function of (graph, anchor map). It needs the anchor map to stay readable after
compaction — the map file itself is the anchor, so nothing in `.eg` must change.

**Safe claims and do-not-claim.** Safe: "A fixed canonical map with a change layer was
used for daily data (Mashima et al. 2011)." Do not claim it scales beyond its 18,000
artists.

**Citation leads.** TVCG 2012 version; GMap; TwitterScope.

**Decision proposed.** adopt as the baseline policy for map updates (research issue).

## mcsherry-2013-differential

```yaml
title: "Differential dataflow"
authors: Frank McSherry, Derek G. Murray, Rebecca Isaacs, Michael Isard
year: 2013
venue: CIDR 2013
record: cidrdb:cidr2013/Papers/CIDR13_Paper111 (no DOI; S2 citegraph row "Differential Dataflow", 2013)
fulltext: https://www.cidrdb.org/cidr2013/Papers/CIDR13_Paper111.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2013-mcsherry-differential.pdf sha256:611ac8e9cf0eb8a1c83a28e7e9c0d4b26de2a50f10446da205cb8b49ada92055
code: https://github.com/TimelyDataflow/differential-dataflow (Rust, MIT; not cloned)
read: partial
read_parts: [abstract, §1, §2 differential computation (versions as a partial order, difference traces), Fig. 1 discussion (connected components on Twitter)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [mariappan-2019-graphbolt, budiu-2023-dbsp, sahu-2021-graphsurge]
```

**Problem and contract.** Incrementally maintain the output of iterative dataflow
programs (with nested loops) as the input changes, so that the output for each input
version equals the output of running the program on that version.

**How it works.** State is indexed by multi-dimensional logical timestamps ("versions"),
for example (input epoch, loop iteration), under a partial order; each operator keeps
the differences for every version instead of consolidating into one current state, so
work from earlier epochs and earlier iterations can be reused in any combination (§1–§2).

**Results, with their conditions.** For connected components on a 24-hour window of
tweets, the differences per iteration decay after about the eighth iteration, and the
differential approach does little work in later iterations and epochs (Fig. 1 text).

**Limits.** Stores differences for many versions (memory); exact semantics need an
abelian group for the data (integer multiplicities), as `budiu-2023-dbsp` formalises.

**Takeaways for Everygraph.**
- *Semantics, not mechanism*: "the output at version t equals the computation on the
  input at version t" is the promise Everygraph makes for files built by appends (ADR
  0028 S4) — with versions = batch prefixes. Differential dataflow shows the promise is
  achievable for exact data and iterative programs, and that the price is per-version
  differences. Everygraph keeps the promise more cheaply by recomputing, and by reusing
  only results that are provably unchanged (carry-forward tests).
- Rust, MIT: the reference implementation could serve a later experiment; reuse is a
  separate licence decision.

**Safe claims and do-not-claim.** Safe: "Differential dataflow maintains iterative
computations over a partial order of versions (CIDR 2013)." Do not claim it is cheap in
memory.

**Citation leads.** Naiad (SOSP 2013); Graphsurge (uses DD); DBSP; "Shared arrangements"
(McSherry et al., PVLDB 2020).

**Decision proposed.** adopt as the semantic reference; no code.

## naor-2001-antipersistence

```yaml
title: "Anti-persistence: History Independent Data Structures"
authors: Moni Naor, Vanessa Teague
year: 2001
venue: STOC 2001
doi: 10.1145/380752.380844
record: crossref:10.1145/380752.380844 (via Crossref search, pass 2)
fulltext: https://www.wisdom.weizmann.ac.il/~naor/PAPERS/history.pdf (author page, full version of 9 August 2001)
local: /home/tux/graphlab/papers/r9-dynamic/2001-naor-antipersistence.pdf sha256:3eb7bd3447f6a54c8a47c90fe473d38faa87adf606640698db925aee901d863c
code: none
read: partial
read_parts: [abstract, §1, §2 definitions (weak and strong history independence), canonical representations discussion]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [bender-2016-antipersistence]
```

**Problem and contract.** Data structures whose memory representation reveals nothing
about the order of past operations — only the current content.

**How it works.** Definitions of weak and strong history independence (§2); a structure
is strongly history independent when every sequence of operations reaching the same
content yields the same distribution of representations — canonical representations
are the simplest way. Constructions: open-addressing hash tables, dynamic perfect
hashing, history-independent memory allocation.

**Results, with their conditions.** Theory and constructions; no system measurements.

**Limits.** Privacy motivation; dictionaries only.

**Takeaways for Everygraph.**
- *Vocabulary for ADR 0028 A3.* "A merged run is byte-identical to the run an encoder
  writes for the same pairs" means the run encoding is a canonical representation:
  strongly history independent with respect to how runs were merged. Write it that way
  in m9-11, and test it as such (any merge order, same bytes).
- *But Everygraph's ids are deliberately history-dependent*: graph order after appends is
  "the base, then each segment's new ids in first-appearance order" (S3). So the whole
  file is history independent only *given the batch sequence*. The graph identity should
  reflect exactly that: a function of the ordered batches, not of the physical runs
  (synthesis R1).

**Safe claims and do-not-claim.** Safe: "A canonical representation is strongly history
independent (Naor & Teague 2001)." Do not claim privacy properties for `.eg`.

**Citation leads.** Hartline et al. (Algorithmica 2005, characterization; missing);
Bender et al. 2016 (history-independent PMA and B-tree).

**Decision proposed.** adopt the vocabulary for m9-11.

## pandey-2021-terrace

```yaml
title: "Terrace: A Hierarchical Graph Container for Skewed Dynamic Graphs"
authors: Prashant Pandey, Brian Wheatman, Helen Xu, Aydin Buluç
year: 2021
venue: SIGMOD 2021
doi: 10.1145/3448016.3457313
record: crossref:10.1145/3448016.3457313
fulltext: https://users.cs.utah.edu/~pandey/courses/cs6968/spring23/papers/terrace.pdf (course mirror of the authors' paper)
local: /home/tux/graphlab/papers/dynamic/2021-pandey-terrace.pdf sha256:c2a16d3f263a098627fa6e36fac99fc6e55cbad4e5b17322ebb76722efb372b0
code: https://github.com/PASSIONLab/terrace [BSD-3-Clause, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, §2 design (inline, shared PMA, per-vertex B-trees by degree), §3 PMA and B-tree background]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen]
cited_by: [tench-2022-graphzeppelin, qi-2024-lsgraph]
```

**Problem and contract.** An in-memory container for streaming graphs whose degree
distribution is skewed; batch updates and analytics on the updated graph.

**How it works.** Three levels by degree: a few neighbours inline in the vertex
record; a shared packed memory array (PMA, an array with gaps) for medium degrees;
a per-vertex B-tree for high degrees (§2). Vertices move between levels as they grow.

**Results, with their conditions.** Faster batch inserts than Aspen for batches up to
1 M; analytics 1.7–2.6× faster than Aspen and 0.5–1.3× as fast as Ligra (abstract).

**Limits.** In memory; uncompressed; Ligra is up to 2× faster on some kernels.

**Takeaways for Everygraph.** Degree-adaptive containers help when updates are small and
frequent. Everygraph appends large batches into immutable runs, so the read path stays a
static compressed array; Terrace's own numbers (0.5–1.3× of Ligra) show the cost of
mutability even in the best design. No change.

**Safe claims and do-not-claim.** Safe: "Terrace's analytics ran at 0.5–1.3× of Ligra's
speed (SIGMOD 2021)." Do not claim it matches static systems.

**Citation leads.** BYO (2024, same group); CPMA; PCSR; PPMA.

**Decision proposed.** reject as a store.

## qi-2024-lsgraph

```yaml
title: "LSGraph: A Locality-centric High-performance Streaming Graph Engine"
authors: Hao Qi, Yiyang Wu, Ligang He, Yu Zhang, Kang Luo, Minzhi Cai, Hai Jin, Zhan Zhang, Jin Zhao
year: 2024
venue: EuroSys 2024
doi: 10.1145/3627703.3650076
record: crossref:10.1145/3627703.3650076
fulltext: https://theqihao.github.io/files/LSGraph.pdf (author page)
local: /home/tux/graphlab/papers/dynamic/2024-qi-lsgraph.pdf sha256:61c114984a6826420f7ba1c6ed94e0c089efb28445b44f54d5de9dcbf8777fb9
code: none checked
read: partial
read_parts: [abstract, §1 contributions, §3 representation (gapped arrays, redundant indexed array RIA), §6 summary of results]
retrieved: 2026-11-30
area: r9-dynamic
cites: [pandey-2021-terrace, dhulipala-2019-aspen, dhulipala-2022-pactrees]
cited_by: []
```

**Problem and contract.** An in-memory streaming graph engine with ordered neighbours,
fast updates and good locality for analytics.

**How it works.** Per-vertex ordered gapped arrays with a hierarchical index; a
"redundant indexed array" (RIA, learned-index style) locates insert positions; updates
bound how far data moves (§3).

**Results, with their conditions.** Against Terrace, Aspen and PaC-tree: update speedups
2.98–81.08×, 1.46–12.56×, 1.26–10.31×; analytics speedups 1.02–4.28×, 1.58–3.55×,
1.20–2.72× (abstract, §6).

**Limits.** No comparison with a static CSR or compressed format in the parts read;
in memory.

**Takeaways for Everygraph.** Faster dynamic containers keep appearing, but they compare
against each other, not against a static compressed baseline. Nothing here changes the
choice of immutable runs. Monitor only.

**Safe claims and do-not-claim.** Safe: "LSGraph reports 1.20–2.72× faster analytics than
PaC-trees (EuroSys 2024)." Do not infer its distance from static CSR.

**Citation leads.** RadixGraph; DCSR; Bubble.

**Decision proposed.** reject as a store; monitor.

## rost-2021-bitemporal

```yaml
title: "Bitemporal Property Graphs to Organize Evolving Systems"
authors: Christopher Rost, Philip Fritzsche, Lucas Schons, Maximilian Zimmer, Dieter Gawlick, Erhard Rahm
year: 2021
venue: arXiv preprint 2111.13499
arxiv: 2111.13499
record: arxiv:2111.13499
fulltext: https://arxiv.org/pdf/2111.13499
local: /home/tux/graphlab/papers/r9-dynamic/2021-bitemporal-property-graphs.pdf sha256:9845df72bc464680fdf6175bbd3538bfc58e7116008265c92360cfba69bc1070
code: none checked (Gradoop TPGM is the earlier open implementation)
read: partial
read_parts: [abstract, §1, §2 TPGM+ model and integrity constraints]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** A bitemporal property graph model (TPGM+), a temporal query
language, continuous event detection, and a prototype database, from an
Oracle–Leipzig project.

**How it works.** Two time domains: valid time (when a fact holds in the world) and
transaction time (when the database learned it). Each vertex, edge and property value
has a closed-open period [t_s, t_e) per domain; integrity rules require an edge's period
to lie inside its endpoints' periods (§2).

**Results, with their conditions.** A model; no measurements in the parts read.

**Limits.** Short summary paper.

**Takeaways for Everygraph.**
- *Valid time vs transaction time* is the standard name for Everygraph's two clocks:
  the event-time column is valid time; the segment number (and the commit's write time
  in provenance) is transaction time. m9-04's design note should use these names and
  say which "as of" each operation means.
- *Closed-open periods* compose without double counting. Everygraph's single window is
  closed at both ends by an approved decision (`design/DECISIONS.md`, "Time windows");
  that is fine for one window, but time buckets and rolling windows (not in 0.1) must be
  half-open so that every event falls in exactly one bucket. Note it for m7-05.

**Safe claims and do-not-claim.** Safe: "Bitemporal graph models keep valid time and
transaction time separately (TPGM+, §2)." Do not claim TPGM+ is a standard.

**Citation leads.** Gradoop TPGM (Rost et al. VLDB J 2022); "Position paper: bitemporal
dynamic graph analytics" (GRADES-NDA 2021; ACM, missing); Snodgrass's temporal
database work.

**Decision proposed.** adopt the vocabulary and the half-open rule for buckets.

## sahu-2021-graphsurge

```yaml
title: "Graphsurge: Graph Analytics on View Collections Using Differential Computation"
authors: Siddhartha Sahu, Semih Salihoglu
year: 2021
venue: SIGMOD 2021
doi: 10.1145/3448016.3452837
arxiv: 2004.05297
record: crossref:10.1145/3448016.3452837; arxiv:2004.05297
fulltext: https://arxiv.org/abs/2004.05297
local: /home/tux/graphlab/papers/dynamic/2021-sahu-graphsurge.pdf sha256:e3e1d96620cfe7d6d45d3cfd37ed5e83319c19dd0745fb84eb947d39a054198b
code: https://github.com/dsg-uwaterloo/graphsurge [Apache-2.0, checked through the GitHub API] (not cloned)
read: full
read_parts: [all sections §1–§8, Tables 1–4, Figures 7–10 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [mcsherry-2013-differential]
cited_by: []
```

**Problem and contract.** Run the same analytic on a collection of graph views (for
example yearly windows) using Differential Dataflow, faster than from scratch on each.

**How it works.** Views are defined over an input graph; their edge differences feed
Differential Dataflow (§1–§2). *Collection ordering*: order views to minimize the total
differences between consecutive views — NP-hard, approximated (§4). *Collection
splitting*: at run time, decide per view whether to continue differentially or restart
from scratch (adaptive optimizer, §5).

**Results, with their conditions.** Strongly connected components over 5 years of Stack
Overflow: 431 s from scratch vs 43 s in Graphsurge (§1). On a collection with large
differences, BFS is faster differentially but PageRank faster from scratch, "because
PageRank is a less stable algorithm than BFS": one added edge changes every message of
its source in PageRank, one message in BFS (§5, Table 2 text).

**Limits.** Timely/Differential Dataflow runtime; distributed-capable stack.

**Takeaways for Everygraph.**
- *Per-kernel choice between incremental and from-scratch, decided by the size of the
  difference*: a planner rule for multi-window and as-of sweeps. Monotone kernels
  (BFS, WCC) favour incremental; PageRank favours recomputation unless views are very
  similar. Matches the exactness argument (only monotone kernels are exactly
  incremental) and adds a cost argument.
- Ordering many windows to minimise differences matters only for arbitrary view sets;
  time windows are already ordered.

**Safe claims and do-not-claim.** Safe: "Graphsurge ran SCC over five yearly Stack
Overflow views in 43 s vs 431 s from scratch; PageRank was faster from scratch on
dissimilar views." Do not generalize the 10× beyond that collection.

**Citation leads.** Differential Dataflow; Tegra; CommonGraph.

**Full read (2026-11-30, continuation round).** All sections were read (§ 1–§ 8, Tables 1–4, Figures 7–10
as text). Corrections to the partial card: the section numbers above are shifted (the
ordering problem is § 4, splitting § 5, Table 2 sits in § 5, not § 6). New points:
(1) *The splitting decision is a cost model, not a rule.* Two linear models, fitted at
run time from measured (size of view, time from scratch) and (size of difference, time
differential) pairs, pick the cheaper option for each view; decisions are made for 10
views at a time (§ 5). Adaptive matched the better of diff-only and scratch in all but
two runs and beat both by up to 1.9× on a mixed collection (Table 3). This is a concrete
pattern for the owner's "cost models that choose" and for E5's planner.
(2) *Asymmetric risk.* Differential runs can be up to k× faster than k runs from scratch
but are at worst about 2× slower (undo, then redo), so differential is the safe default
when stable (§ 5). Measured: diff-only 1.5–13.9× faster on growing windows; scratch at
most 2.5× faster on disjoint windows (§ 6.2, Fig. 7). PageRank is the exception again.
(3) *Views must keep node ids.* GVDL views are filters only, so "a node with ID u in a
view maps to the node with ID u in every view"; without a shared id space the difference
stream cannot be built (§ 3.2). Independent support for R4 (ids never reused) and for
Everygraph's views over one id space. (4) *The dataflow timestamp is not the
application's time* (footnote 2, § 3.2): support for R5. (5) *Against GraphBolt*: up to
6.4× faster for SSSP, up to 13.5× slower for PageRank on Twitter with 1,000 small
diffs (§ 6.5): specialised delta PageRank beats generic differential computation.
(6) Ordering: TSP (Christofides) over Hamming distances, a 3-approximation; 3.4–16.8×
fewer differences and 1.3–9.8× faster than random order, at 1.3–1.8× collection-build
cost (§ 4, § 6.4, Table 4). Machine: 2× E5-2670, 32 logical cores, 256 GB; memory use of
DD state is not reported. Takeaways stand; the planner rule gains the cost-model form.

**Decision proposed.** adopt the planner rule (incremental only for monotone kernels or
small differences) for the m7-05/m9-04 design note.

## sahu-2024-dfleiden

```yaml
title: "A Starting Point for Dynamic Community Detection with Leiden Algorithm"
authors: Subhajit Sahu
year: 2024
venue: arXiv preprint
arxiv: 2405.11658
record: arxiv:2405.11658
fulltext: https://arxiv.org/abs/2405.11658
local: /home/tux/graphlab/papers/dynamic/2024-sahu-df-leiden.pdf sha256:6fd1795776f3bad61d6d20354eeddfa9e1592c6a89fabfcf6ca1b029da961c60
code: https://github.com/puzzlef (author's repositories; not cloned)
read: partial
read_parts: [abstract, §4 method (changedCommunities, affected-vertex marking), §5.1 setup, §5.2 results text and Fig. 9 caption]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [sahu-2024-heuristicleiden, bokov-2025-ldleiden, lin-2026-hitleiden]
```

**Problem and contract.** Update a Leiden partition after a batch of edge insertions and
deletions by re-processing only affected vertices: Naive-dynamic (ND), Delta-screening
(DS) and Dynamic Frontier (DF) variants.

**How it works.** Memberships, vertex weights and community totals from the previous
snapshot seed the next run; the variants differ in which vertices are marked affected
(all, delta-screened, or a frontier that grows with moves) (§4). Only the first pass's
local moving is incremental. The implementation is asynchronous: "threads independently
… increasing variability in the final result" (line 605 of our text copy).

**Results, with their conditions.** 64-core AMD EPYC 7742. Mean speedups over static
Leiden of 1.37×, 1.47× and 1.98× (ND, DS, DF) on large graphs with random batch updates;
up to 3.72× at small batches; 1.20× and 1.33× (DS, DF) on real temporal graphs
(abstract and §5; all confirmed at the text).

**Limits.** Not deterministic; batches applied independently to the base graph, so
drift over a long sequence is not measured.

**Takeaways for Everygraph.** The speed-ups are modest (≤ 2× on average) for a large
loss: determinism. For Everygraph, a deterministic incremental Leiden must use
synchronous rounds; the attainable gain is bounded by this paper's numbers plus the
cost of synchrony. Supports "research, after #60" (m9-04), not a 0.x feature.

**Safe claims and do-not-claim.** Safe: "DF Leiden is 1.98× faster on average than
static Leiden on large graphs with random batches (64-core EPYC 7742)." Do not claim
the result equals a static run.

**Citation leads.** Sahu's GVE-Leiden (r3); DF-Louvain; HIT-Leiden; LD-Leiden.

**Decision proposed.** defer (research).

## sahu-2024-dfpagerank

```yaml
title: "An Incrementally Expanding Approach for Updating PageRank on Dynamic Graphs"
authors: Subhajit Sahu
year: 2024
venue: arXiv preprint 2401.03256 ("Real-Time PageRank on Dynamic Graphs", HPDC 2023, is a different paper by Sallinen, Luo and Ripeanu: card sallinen-2023-realtimepagerank)
arxiv: 2401.03256
record: arxiv:2401.03256
fulltext: https://arxiv.org/abs/2401.03256
local: /home/tux/graphlab/papers/dynamic/2024-sahu-df-pagerank.pdf sha256:68b9c6c98aea5a4a92c22d1066227bba1d3117ee616ce4d508d2657e17d5cb22
code: https://github.com/puzzlef (not cloned)
read: partial
read_parts: [abstract, §4.1 Dynamic Frontier approach and example (Fig. 1), §5 frontier tolerance study (Fig. 3), synchronous vs asynchronous (Fig. 2)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** Update PageRank after a batch of edge updates by recomputing
only vertices reachable from changed ones, expanding the frontier while ranks move.

**How it works.** Mark the endpoints of changed edges; in each iteration recompute
marked vertices; if a vertex's rank changes by more than a frontier tolerance τ_f, mark
its out-neighbours (§4.1, Fig. 1). τ_f = τ/10^4 or τ/10^5 gives errors no higher than
static PageRank against a reference (§5, Fig. 3). Synchronous versions (two vectors,
swapped per iteration) are deterministic; the paper uses asynchronous ones because they
are faster (§5, "Synchronous vs Asynchronous").

**Results, with their conditions.** 64-core AMD EPYC 7742; 7.8×, 2.9× and 3.9× faster
than static, naive-dynamic and dynamic-traversal PageRank on random batches of
10^-7 |E| to 10^-3 |E| (abstract).

**Limits.** The result is within tolerance of a static run, not equal to it; the
frontier rule depends on float comparisons.

**Takeaways for Everygraph.** A deterministic DF PageRank is possible (synchronous,
ordered reductions), but its output still depends on the start vector and so on the
history; it can never be served for a deterministic `pagerank()` call on the new graph.
At most: an explicitly labelled `pagerank(update_from=…)` variant, keyed by its history.
The planner may use the old result as a warm start only where the contract allows a
different bit pattern, which for the default contract it does not.

**Safe claims and do-not-claim.** Safe: "DF PageRank is 7.8× faster than static PageRank
on small random batches (64-core EPYC 7742), within the same error tolerance." Do not
claim identical results.

**Citation leads.** HPDC 2023 version (missing); Bahmani et al. 2010; Ohsaka et al. 2015
(PageRank tracking).

**Decision proposed.** defer (labelled variant only, if ever).

## sahu-2024-heuristicleiden

```yaml
title: "Heuristic-based Dynamic Leiden Algorithm for Efficient Tracking of Communities on Evolving Graphs"
authors: Subhajit Sahu
year: 2024
venue: arXiv preprint
arxiv: 2410.15451
record: arxiv:2410.15451
fulltext: https://arxiv.org/abs/2410.15451
local: /home/tux/graphlab/papers/dynamic/2024-sahu-heuristic-dynamic-leiden.pdf sha256:7c70340a5ac491e1b4b65ee59d3ff5561d6960de26a08e67a1e539815adf93c0
code: none checked
read: partial
read_parts: [abstract, §4 refinement threshold and id tracking, §5 results text incl. membership-match paragraph]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sahu-2024-dfleiden]
cited_by: []
peer_reviewed_version: r3-communities card sahu-2026-tracking (HPDC 2026, read in full 2026-11-30)
```

**Problem and contract.** As `sahu-2024-dfleiden`, plus refining only communities whose
accumulated change exceeds a threshold, and tracking community ids across snapshots.

**How it works.** A per-community cumulative change; refine above τ_re (0.6 suggested,
§4); keep old ids where possible.

**Results, with their conditions.** Mean speedups 3.9×, 4.4× and 6.1× (ND, DS, DF) on
large graphs with random batches (abstract). The decisive measurement for Everygraph:
after deleting a batch and reinserting it, memberships match those of static Leiden on
the identical graph 84% (batch 10^-7 |E|) down to 44% (0.1 |E|) with id tracking, and
"near zero" without (lines 326–331 of our text copy).

**Limits.** Same non-determinism as DF Leiden.

**Takeaways for Everygraph.** *Path dependence is measured*: the same graph reached by
a different history gives a different partition. So an incrementally maintained
partition cannot be cached under the graph identity alone; it must be keyed by the
history (base + ordered batches) or be labelled a different result kind. This is
already in m9-04's text; this card is its primary source.

**Peer-reviewed version.** The HPDC 2026 paper (`sahu-2026-tracking` in r3-communities,
read in full) keeps the same method and the same figures: 84% to 44% match for DF Leiden
with tracking, near zero without (its Fig. 2); mean speed-ups 3.9×, 4.4×, 6.1×. It also
shows the tracking step itself is not deterministic (parallel Boyer–Moore votes, new ids
claimed from random start points with compare-and-swap).

**Safe claims and do-not-claim.** Safe: "After delete-and-reinsert, memberships matched
static Leiden 84% to 44% depending on batch size (Sahu 2024; Sahu, HPDC 2026, Fig. 2)." Do not generalize to
deterministic or synchronous implementations.

**Citation leads.** Community-tracking literature (Greene et al. 2010); r3's
sahu-2026-tracking.

**Decision proposed.** adopt as evidence for history-keyed incremental results.

## sallinen-2023-realtimepagerank

```yaml
title: "Real-Time PageRank on Dynamic Graphs"
authors: Scott Sallinen, Juntong Luo, Matei Ripeanu
year: 2023
venue: HPDC 2023, pp. 239–251
doi: 10.1145/3588195.3593004
record: crossref:10.1145/3588195.3593004
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2023-sallinen-realtime-pagerank.pdf sha256:1f08ef509fc38199341dae372201a491211bac0fcdc05ff4a1cb4c57cc984ad9
code: https://github.com/ScottSallinen/lollipop (Go; not read; licence not checked)
read: full
read_parts: [§1–§8, Algs. 1–3, Tables 1–5, Figs. 1–6]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mariappan-2019-graphbolt, kumar-2019-graphone, besta-2023-streamingsurvey, hanauer-2022-dynamicsurvey]
cited_by: []
```

Note: missing.md and queue.md had this DOI as "the published version of Sahu's DF
PageRank". It is not: it is a different paper by a different group.

**Problem and contract.** Keep PageRank (global or personalised, directed, with sinks)
up to date while edge insertions and deletions arrive one by one, and answer a query at
any event. The answer equals the power-iteration result to a tolerance ε (default 10⁻³,
not normalised by |V|), after a final pass for sinks and normalisation (§2, §4).

**How it works.** PageRank as flow: each vertex keeps absorbed mass and a residual; it
absorbs (1−α) of incoming flow and pushes α to its out-neighbours when the change exceeds
ε (Alg. 1, after McSherry's delta formulation). An edge insertion at u sends a negative
delta to u's old targets and the new share to the new target; a deletion does the
reverse (Alg. 2). Flow is conserved except when a vertex becomes or stops being a sink;
sinks are resolved in closed form at query time (Alg. 3). §4.3–4.6 argue correctness
from a "deconstructed" path-sum view: with FIFO order per edge, the final state does not
depend on the order of concurrent changes. Messages to the same target are summed;
topology changes are merged; the update rides on the topology event (§5.3).

**Results, with their conditions.** 16-core Ryzen 9 5950X, 128 GB, NVMe; Go prototype
(Lollipop) with hash-assigned vertex owners (§6).
- From scratch on the final graph: 0.64–0.82× Galois' async PageRank time, Galois'
  CSR conversion excluded (Table 3).
- Tracking every event costs 1.00–1.63× building the final graph and computing once
  (Table 4: Twitter 342.9 s against 210.0 s); so it pays from the second query.
- Against GraphBolt and GraphOne on Wikipedia with many queries: up to 78× and 11×
  shorter batch times (Fig. 6). Tracking error stayed at average L1 1e-11–1e-9 against an
  oracle at each of 2,193 daily queries (Fig. 3).
- §2.2 (citing their earlier work): PageRank in GraphLab, GraphChi, Galois, TOTEM,
  HavoqGT, GraphOne and GraphBolt was correct only for undirected graphs; sinks in
  directed graphs were handled wrongly.

**Limits.** Results are to tolerance, and float sums in message order are not
bit-reproducible. ε is absolute, so larger graphs get relatively more precise answers.
Prototype storage is simple slices.

**Takeaways for Everygraph.**
- *An exact-to-tolerance incremental PageRank needs only O(|V|) state* (mass and residual
  per vertex) and covers deletions — the cheapest "update" in the § 5 table. It is still
  tolerance-only and order-dependent in floats, so synthesis § 5 keeps "recompute for a
  deterministic request; an updated PageRank is a history-keyed result". Where: the
  capability sheet row for PageRank names this as the update method if one is ever
  offered (m9-04 b). Cost: none now.
- *Sink handling is a common bug.* Add a directed graph with sinks (and a vertex that
  becomes a sink after an update) to the PageRank oracle tests. Where: r7-trust /
  m3-16 metamorphic oracle. Cost: one test. Test: sum of scores = 1 and agreement with a
  dense power iteration on a 10-node graph with two sinks.

**Safe claims and do-not-claim.** Safe: "tracking PageRank event by event cost at most
1.63× a single recomputation on the final graph (HPDC 2023, Table 4)." Do not claim
bit-identical results, or the 78× without its condition (many small queries).

**Citation leads.** Their sink-handling paper (ref [39]); Ohsaka et al. 2015 (dynamic
PPR, Gauss–Southwell); Guo et al. 2017 (dynamic PPR on GPU); HavoqGT.

**Decision proposed.** monitor; add the sink test now.

## sariyuce-2013-streamingkcore

```yaml
title: "Streaming Algorithms for k-core Decomposition"
authors: Ahmet Erdem Sarıyüce, Buğra Gedik, Gabriela Jacques-Silva, Kun-Lung Wu, Ümit V. Çatalyürek
year: 2013
venue: PVLDB 6(6) 2013
doi: 10.14778/2536336.2536344
record: crossref:10.14778/2536336.2536344
fulltext: https://www.vldb.org/pvldb/vol6/p433-sariyuce.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2013-sariyuce-streaming-kcore.pdf sha256:cdb8e7886d0ff3f664c7e99131fb7466f774a34ea78441ec51efdc891888354f
code: none
read: partial
read_parts: [abstract, §1, §3 theorems (K changes by at most 1 per inserted or removed edge), §4 subcore and purecore algorithms (Algorithms 3–4)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [liu-2022-batchkcore]
```

**Problem and contract.** Keep the exact core number of every vertex as edges are
inserted and removed, one at a time (including edges leaving a time window).

**How it works.** Inserting or removing one edge changes the core number K of any vertex
by at most 1, and only vertices with K equal to the smaller endpoint's K that are
connected to it through such vertices (the "subcore") can change (§3). Algorithms
traverse the subcore (or a smaller "purecore") and update K exactly (§4, Algorithms 3–4).

**Results, with their conditions.** Speedups up to orders of magnitude over
recomputation, reaching "a million times" on a graph of about 16 million vertices (§1).

**Limits.** One edge at a time, sequential; a batch is a sequence of single updates.

**Takeaways for Everygraph.** *Exact incremental core numbers exist and are exact*: the
core decomposition is a function of the graph, so applying the edges of an append in
any order gives the same result as recomputation. This places core numbers in the
"exactly incremental under appends" group with degrees and WCC (m9-04 "incremental where
cheap"), at the cost of a sequential traversal per edge; for large appends, recompute.
Deterministic by construction.

**Safe claims and do-not-claim.** Safe: "One edge insertion or removal changes any core
number by at most 1, and exact maintenance needs only the subcore (Sarıyüce et al.
2013)." Do not quote "a million times" without its graph and update rate.

**Citation leads.** Order-based core maintenance (Zhang et al. ICDE 2017); parallel
batch core maintenance (IPDPS 2021, pending); PLDS (approximate, `liu-2022-batchkcore`).

**Decision proposed.** adopt as evidence for the "exactly incremental" list.

## sarkar-2021-lsmcompaction

```yaml
title: "Constructing and Analyzing the LSM Compaction Design Space"
authors: Subhadeep Sarkar, Dimitris Staratzis, Zichen Zhu, Manos Athanassoulis
year: 2021
venue: PVLDB 14(11) 2021
doi: 10.14778/3476249.3476274
arxiv: 2202.04522
record: crossref:10.14778/3476249.3476274 (via Crossref search, pass 2); unpaywall → arXiv 2202.04522
fulltext: https://arxiv.org/pdf/2202.04522
local: /home/tux/graphlab/papers/r9-dynamic/2021-sarkar-lsm-compaction.pdf sha256:c50a19f5f4b45bc1fb6a4118d5c31c4e13f67a9d343c412b6cf1a0cd844bd4e6
code: none checked
read: partial
read_parts: [abstract, §1 incl. key takeaways A–C, §2 background (leveling, tiering, hybrid; full vs partial compaction, Fig. 2)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [huang-2025-bach]
```

**Problem and contract.** Define the design space of LSM compaction and evaluate
strategies on write amplification, throughput, lookups, space amplification and deletes.

**How it works.** Four primitives define any compaction strategy: the trigger, the data
layout (leveling, tiering, 1-leveling, L-leveling, hybrid), the granularity (full level
or partial files), and the data-movement policy (which file to compact) (abstract, §2).

**Results, with their conditions.** Takeaways (§1): no compaction strategy is best for
every workload; treat compaction as primitives, not a black box; switching strategy as
the workload changes can help significantly.

**Limits.** Key-value LSMs (RocksDB); graph runs differ (per-vertex merge).

**Takeaways for Everygraph.** m9-04's merge policy should be specified by these four
primitives, each a written rule, so that merges are a pure function of the manifest and
the policy (a determinism requirement: ADR 0028 A3 requires byte-identical merged runs,
and the *choice* of runs to merge must also be deterministic, or two users with the same
batches get different physical files — harmless for results under S4, but it changes
the manifest and, today, the graph identity). For a read-mostly engine: leveling,
partial compaction by node range, trigger by size ratio T.

**Safe claims and do-not-claim.** Safe: "Any LSM compaction strategy is defined by
trigger, layout, granularity and movement policy (Sarkar et al. 2021)." Do not transfer
key-value performance numbers to graph runs.

**Citation leads.** Dostoevsky (Dayan & Idreos 2018); Monkey; Bentley–Saxe.

**Decision proposed.** adopt the four-primitive specification for m9-04's merge policy.

## shi-2024-spruce

```yaml
title: "Spruce: a Fast yet Space-saving Structure for Dynamic Graph Storage"
authors: Jifan Shi, Biao Wang, Yun Xu
year: 2024
venue: Proc. ACM Manag. Data 2(1) (SIGMOD 2024), Article 27
doi: 10.1145/3639282
record: crossref:10.1145/3639282
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r9-dynamic/2024-shi-spruce.pdf sha256:ec2ca0c10adf6f142f884cd6bcfb5547072fedfe47b891ae2a84a0223050ba6c
code: not checked
read: partial
read_parts: [§1–§3, §4 overview, §6 (setup, Table 2, insertion and deletion throughput, memory, Table 3 analytics, scalability); §4–§5 algorithm details skimmed]
retrieved: 2026-11-30
area: r9-dynamic
cites: [fuchs-2022-sortledton, deleo-2021-teseo, kumar-2019-graphone, zhu-2020-livegraph]
cited_by: [su-2025-revisiting, hao-2025-rapidstore, xie-2026-radixgraph, zhang-2026-dynsurvey]
```

**Problem and contract.** An in-memory dynamic graph store for single-edge insertions
and deletions with concurrent readers, aiming at low memory.

**How it works.** (§3.3–§5.) Vertex index modelled on a van Emde Boas tree: blocks of
bitvectors and pointer arrays, high id bits through a hash, low bits through the
bitvector levels; nodes never split or merge. Per vertex, edges sit in a small unsorted
*buffer block* plus a sorted, compact *sorted block* (CSR-like). Concurrency: ROWEX
(readers take no lock) combined with optimistic locks; edge timestamps stored inline.

**Results, with their conditions.** Two-socket Xeon Gold 5120 (2×14 cores, 56 threads),
500 GB; GFE driver; LDBC Graphalytics kernels (§6).
- Insertion: up to 2.4× Sortledton, 3.2× Teseo, 7.5× GraphOne (§6.2).
- Memory: 5.5–28.7% less than Sortledton on synthetic graphs, up to 38.5% less on real
  ones (Fig. 10).
- Analytics against a static CSR baseline (Table 3): Spruce is 1.01–3.04× slower on BFS,
  PageRank, SSSP and WCC, and up to 5.5× on LCC; on orkut WCC 3.04×.
These are the authors' own numbers; `su-2025-revisiting` measured Spruce among five
stores single-threaded and found CSR 2.4–11× faster overall.

**Limits.** In-memory, single-edge path; no persistence or out-of-core; comparisons are
with other dynamic stores and an uncompressed CSR.

**Takeaways for Everygraph.**
- *Confirms the class result, nothing new.* Even the most space-saving dynamic store
  stays 1–3× slower than CSR on its own benchmark, inside the band of
  `wheatman-2024-byo`. No change to synthesis § 4. "CSR-like space" in the title means
  "close to uncompressed CSR"; Everygraph's compressed runs are below that.
- Reject the structure (single-edge latency, which Everygraph does not sell).

**Safe claims and do-not-claim.** Safe: "Spruce's own analytics were 1.0–3.0× slower than
a static CSR on BFS, PR, SSSP and WCC (SIGMOD 2024, Table 3)." Do not cite its space
claim against compressed formats.

**Citation leads.** RadixGraph and RapidStore (carded); Wind-Bell Index; CuckooGraph.

**Decision proposed.** reject (class covered by `su-2025-revisiting` and `wheatman-2024-byo`).

## sondag-2018-stabletreemaps

```yaml
title: "Stable Treemaps via Local Moves"
authors: Max Sondag, Bettina Speckmann, Kevin Verbeek
year: 2018
venue: IEEE TVCG 24(1) (InfoVis 2017)
doi: 10.1109/TVCG.2017.2745140
record: crossref:10.1109/tvcg.2017.2745140
fulltext: https://pure.tue.nl/ws/files/90606317/StableTreemapCorrected.pdf
local: /home/tux/graphlab/papers/dynamic/2018-sondag-stable-treemaps-local-moves.pdf sha256:86d01eb870e15625fd77b1aa3a662dcaa56d46c4f06c99786446ed2ce5c07bda
code: none checked
read: partial
read_parts: [abstract, §1, §3 layouts and local moves, §4 algorithm incl. the aspect-ratio threshold c = 4, stability measure (relative positions)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [vernier-2020-timetreemaps]
```

**Problem and contract.** Update a treemap when weights change, keeping it stable and of
good quality.

**How it works.** Keep the old layout and repair it with local moves (flip, stretch);
accept a move only when it improves quality enough; treat levels one by one. The
experiments use c = 4 for the aspect-ratio threshold (§4, line 361 of our text copy).
A new stability measure uses the relative positions of pairs of rectangles (§2).

**Results, with their conditions.** Real-world data; more stable than all but
slice-and-dice on the relative-position measure (earlier report; tables not re-read).

**Limits.** Rectangles; hundreds of items.

**Takeaways for Everygraph.** Hysteresis (move only above a margin) is the rule that
prevents a map from drifting on every append; the margin must be measured on our own
maps. Relative-position change is a better stability metric than absolute travel for
nested layouts.

**Safe claims and do-not-claim.** Safe: "Local moves with a quality threshold keep
treemaps stable (Sondag et al. 2018)." Do not transfer the threshold value.

**Citation leads.** Vernier et al. 2020; Hahn et al. 2014; Bubble treemaps.

**Decision proposed.** adopt hysteresis for the map-update research issue.

## steer-2023-raphtory

```yaml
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
```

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

## su-2025-revisiting

```yaml
title: "Revisiting the Design of In-Memory Dynamic Graph Storage"
authors: Jixian Su, Chiyu Hao, Shixuan Sun, Hao Zhang, Sen Gao, Jiaxin Jiang, Yao Chen, Chenyi Zhang, Bingsheng He, Minyi Guo
year: 2025
venue: Proc. ACM Manag. Data 3(1) (SIGMOD 2025), article 70
doi: 10.1145/3709720
arxiv: 2502.10959
record: crossref:10.1145/3709720; arxiv:2502.10959
fulltext: https://arxiv.org/abs/2502.10959
local: /home/tux/graphlab/papers/dynamic/2025-su-revisiting-dgs.pdf sha256:7eb807b94f4d683732cd46d8cebbd71fda1818f4f3576185f2393a5c7a4feeb4
code: https://github.com/SJTU-Liquid/DynamicGraphStorage [MIT, checked through the GitHub API] (not cloned in this pass)
read: partial
read_parts: [abstract, §1, §5.1, §5.2, §6.1 Tables 5–6 and summary, §6.3, §6.4 Table 9]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, dhulipala-2019-aspen, zhu-2020-livegraph, deleo-2021-teseo, fuchs-2022-sortledton]
cited_by: []
```

**Problem and contract.** A systematic study of in-memory dynamic graph stores (LLAMA,
Aspen, LiveGraph, Teseo, Sortledton) inside one abstraction (vertex index, neighbour
index, concurrency control), against two static baselines: CSR and a sorted adjacency
list (AdjLst).

**How it works.** A C++ test framework (about 7,800 lines) with adapters for the original
codes and a "sandbox" that re-implements each technique so that they can be combined
(§5.1). Analytic queries run single-threaded "to focus on the DGS's" cost (§5.2, line 725
of our text copy). Graphs from 16.5 M to 265 M edges; Friendster was omitted "since
existing DGS methods frequently run out of memory" (§5.2).

**Results, with their conditions.** AMD EPYC 7543, 32 cores, 128 GB. PageRank on lj
(Table 5): CSR 4.66 s, AdjLst 9.00 s, LiveGraph 11.88 s, Aspen 13.72 s, Teseo 13.19 s,
Sortledton 13.06 s (with its optimizations). On every graph, AdjLst — a plain vector per
vertex — is already 1.03–3.5× slower than CSR on PageRank (Table 5, dl 1.43/1.39 to ct
6.58/1.88). Segmented containers have more cache misses and up to 2.6× the instructions
of CSR (Table 6, Aspen with optimizations on lj: 21.36 vs 8.27 billion). Memory (Table 9,
RSS): Aspen 3.3–11.0× CSR (§6.4; the abstract says 3.3–10.8×); the best fine-grained
method 4.1–8.9× CSR. Batches (§6.3, Fig. 19): Aspen's single writer wins above 2^8
updates per batch; lock-based methods lose throughput as batches grow.

**Limits.** In-memory only; no compressed static baseline; single-threaded analytics, so
the gap with many threads is not shown; no out-of-core case; the largest graph is
265 M edges.

**Takeaways for Everygraph.**
- The read path of a batch-grown graph should stay a contiguous array format. Even an
  uncompressed vector per vertex costs about 2× CSR on PageRank (Table 5). This supports
  m9-04's "immutable runs in the D4 format" and rejects in-place containers for the
  analytic path. No change; evidence for the existing plan.
- Batched updates suit coarse-grained snapshots (whole-batch versions); single-edge
  transactions do not fit Everygraph's product. Consistent with segments committed per
  batch.
- Cheapest test of the residual risk (reads over k runs): the m9-04 lab experiment, not a
  re-run of this study.

**Safe claims and do-not-claim.** Safe: "In a single-threaded study on graphs up to
265 M edges, CSR was 2.4–11.0× faster on queries and 3.3–10.8× smaller than five
dynamic stores (Su et al. 2025)." Do not claim: that the gap holds with many threads, on
Friendster, or against compressed formats (not measured).

**Citation leads.** The DynamicGraphStorage repository; RapidStore (same group, 2025);
GTX; Spruce; VCSR/PCSR; LSMGraph (not in their study).

**Decision proposed.** adopt as evidence (keep static runs as the read path); monitor
the group's follow-ups (RapidStore).

## tench-2022-graphzeppelin

```yaml
title: "GraphZeppelin: Storage-Friendly Sketching for Connected Components on Dynamic Graph Streams"
authors: David Tench, Evan West, Victor Zhang, Michael A. Bender, Abiyaz Chowdhury, J. Ahmed Dellas, Martin Farach-Colton, Tyler Seip, Kenny Zhang
year: 2022
venue: SIGMOD 2022 (extended in ACM TODS 2024)
doi: 10.1145/3514221.3526146
arxiv: 2203.14927
record: s2 citegraph row (DOI 10.1145/3514221.3526146; arXiv 2203.14927)
fulltext: https://arxiv.org/pdf/2203.14927
local: /home/tux/graphlab/papers/r9-dynamic/2022-tench-graphzeppelin.pdf sha256:3c03269aef5f492c18374653dbad15f13a5c905f4d6084d68a6e242401aef871
code: https://github.com/GraphStreamingProject/GraphZeppelin [no licence file, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1 motivation (Fig. 1, 16 GB), contributions, §2 CubeSketch overview, failure-probability paragraphs]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2019-aspen, pandey-2021-terrace]
cited_by: []
```

**Problem and contract.** Connected components of a graph given as a stream of edge
insertions and deletions, in space O(V polylog V) instead of O(E), in RAM or on SSD.

**How it works.** Each vertex keeps a linear ℓ0-sampling sketch ("CubeSketch") of its
incidence vector mod 2; an update XORs into two sketches; at query time Borůvka rounds
sample an outgoing edge per component from merged sketches (§2). Sketches are linear,
so insertions and deletions cost the same.

**Results, with their conditions.** The space crossover with Aspen and Terrace is at a
budget of 32–64 GB, on dense graphs of several hundred thousand nodes; there it is 40%
more compact than Aspen; ingest of dense streams on 2^18 nodes is 24× faster than
Terrace and 2× faster than Aspen (§1). Answers are correct with high probability, not
deterministically (failure-probability paragraphs).

**Limits.** Wins only on dense graphs; real large graphs are sparse (their own Fig. 1:
nearly all published graphs fit in 16 GB as adjacency lists). Randomized.

**Takeaways for Everygraph.** Not a fit: Everygraph's graphs are sparse and its results
are deterministic. Kept as the reference point for "memory-bounded dynamic connectivity"
— for appends only, union-find over the new events is exact, deterministic and O(V)
memory, which beats sketches on every axis Everygraph cares about.

**Safe claims and do-not-claim.** Safe: "Linear sketches handle insertions and deletions
of connectivity in O(V polylog V) space, with a failure probability (GraphZeppelin)."
Do not claim gains on sparse graphs.

**Citation leads.** Ahn–Guha–McGregor sketches; Landscape (follow-up); GraphZeppelin
TODS 2024.

**Decision proposed.** reject.

## then-2017-sams

```yaml
title: "Automatic Algorithm Transformation for Efficient Multi-Snapshot Analytics on Temporal Graphs"
authors: Manuel Then, Timo Kersten, Stephan Günnemann, Alfons Kemper, Thomas Neumann
year: 2017
venue: PVLDB 10(8) 2017, pp. 877–888
doi: 10.14778/3090163.3090166
record: crossref:10.14778/3090163.3090166
fulltext: https://vldb.org/pvldb/vol10/p877-then.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2017-then-multisnapshot.pdf sha256:dd97a55e662494fbdad91fe9aeaa5368fd22bed5c8dcf5caa210bb03b7924e31
code: rule system "available for download" (§1; not checked)
read: partial
read_parts: [abstract, §1 incl. contributions, §3 SAMS overview, §4 transformation rules (overview), §5 bitset data structures, §6 setup line and headline result]
retrieved: 2026-11-30
area: r9-dynamic
cites: [han-2014-chronos]
cited_by: []
```

**Problem and contract.** Run one graph algorithm on many snapshots of a temporal graph
at once, with the same results as running it per snapshot.

**How it works.** SAMS ("single algorithm multiple snapshots") transforms an algorithm
automatically so that its instances, one per snapshot, run instruction-synchronously:
shared data is accessed once, per-instance state is collocated, and bitsets mark which
instances are active or which snapshots contain an edge; wide SIMD executes interleaved
statements (§1, §4–§5). The instruction order within each instance is unchanged, so each
instance computes its original result (§1).

**Results, with their conditions.** Two Xeon E5-2660 v2, 20 threads, 256 GB (§6). "Up to
two orders of magnitude" over snapshot-at-a-time (§1); nearly 200× in one sweep over
the number of snapshots ω (§6).

**Limits.** In memory; gains depend on snapshot similarity.

**Takeaways for Everygraph.**
- *Batched snapshots that keep per-instance results exact.* Because each instance keeps
  its own instruction order, the result for each snapshot is the snapshot-at-a-time
  result. This is the property Everygraph needs for k-time-point PageRank: Chronos-style
  batching does not break bit-identity if each instance's reduction order is the
  canonical one. Write this condition into m7-05's design note.
- Edge-presence bitsets per snapshot are the in-memory form of "which runs contain this
  event"; for append-only runs, an event's first snapshot index is enough (a prefix
  property), smaller than a bitset.

**Safe claims and do-not-claim.** Safe: "SAMS runs many snapshot instances
instruction-synchronously without changing each instance's result (Then et al. 2017)."
Do not quote "200×" without its sweep parameters.

**Citation leads.** Chronos; Kickstarter; Graphsurge; vectorized multi-source BFS (Then
et al. VLDB 2015, MS-BFS).

**Decision proposed.** adopt the exactness condition for batched time points (m7-05).

## trindade-2024-kairos

```yaml
title: "Kairos: Efficient Temporal Graph Analytics on a Single Machine"
authors: Joana M. F. da Trindade, Julian Shun, Samuel Madden, Nesime Tatbul
year: 2024
venue: arXiv preprint 2401.02563
arxiv: 2401.02563
record: arxiv:2401.02563
fulltext: https://arxiv.org/pdf/2401.02563
local: /home/tux/graphlab/papers/r9-dynamic/2024-kairos.pdf sha256:1395e931f9b50dcec91f94fbd0ba0a428dde3571ac0e96143366c7c349ef9854
code: none checked
read: partial
read_parts: [abstract, §1, §2 temporal model (Allen's interval relations, temporal paths), §3 architecture, §3.1 TGER index, §3.2 selective indexing (overview)]
retrieved: 2026-11-30
area: r9-dynamic
cites: [wu-2014-temporalpaths]
cited_by: []
```

**Problem and contract.** Temporal graph analytics (earliest arrival, latest departure,
fastest path, temporal queries) on one shared-memory machine, built on Ligra-style
primitives (a "temporal edgeMap").

**How it works.** Edges carry a validity interval; queries use Allen's interval
relations (§2). A naive temporal CSR filters every neighbour by the time predicate; TGER
("temporal graph edge registry") indexes a vertex's temporal edges with priority search
trees. *Selective indexing*: a cost model, with a cardinality estimator, decides which
vertices get an index and, at run time, which access method to use per vertex (§3,
Fig. 2).

**Results, with their conditions.** 24-core server; up to 60× faster than a
shared-memory approach and orders of magnitude faster than distributed systems on graphs
that fit one server (abstract).

**Limits.** Preprint; in memory; interval edges.

**Takeaways for Everygraph.**
- *Selective, cost-based derived structures.* A per-vertex time index pays only for
  high-degree vertices whose windows are selective; a planner with a cost model picks
  them. This is the "derived representation that pays for itself" question of
  QUESTIONS.md, applied to time. For Everygraph: the per-block min/max of the time column
  (m7-04 zone maps) first; a per-vertex time index only for vertices whose degree times
  window selectivity crosses a break-even, chosen by the planner.
- Same Ligra-style "temporal edgeMap" extension point as Everygraph's edge-map: a time
  predicate on the source of edges, not a new engine.

**Safe claims and do-not-claim.** Safe: "Kairos indexes only some vertices' temporal
edges, chosen by a cost model (arXiv 2024)." Do not quote 60× as peer-reviewed.

**Citation leads.** Priority search trees (McCreight); Tink; TGX; Wu et al. 2014.

**Decision proposed.** experiment later (selective time index); adopt the idea that time
predicates plug into edge-map.

## vaziri-2021-memoryfootprint

```yaml
title: "Controlling Memory Footprint of Stateful Streaming Graph Processing"
authors: Pourya Vaziri, Keval Vora
year: 2021
venue: USENIX ATC 2021
record: usenix:atc21/presentation/vaziri (no DOI; USENIX open proceedings)
fulltext: https://www.usenix.org/system/files/atc21-vaziri.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2021-vaziri-memory-footprint.pdf sha256:89da817e37a3acf9c1c918c8260f6fecef43a86fed3e05430e34b77b6b942da1
code: built in GraphBolt (§1); not cloned
read: partial
read_parts: [abstract, §1 incl. Fig. 1 discussion, §2 selective and minimal stateful models (overview), result summary in §1]
retrieved: 2026-11-30
area: r9-dynamic
cites: [mariappan-2019-graphbolt]
cited_by: []
```

**Problem and contract.** The intermediate state that dependency-driven incremental
systems keep is large; bound it by the memory available while keeping the same results
as the full stateful model (BSP-equivalent).

**How it works.** *Selective stateful model*: keep the per-iteration state of only some
vertices, chosen by how much recomputation each saves, sized to the available memory;
a "selective incremental processing" technique computes correct updates for vertices
without saved state by recomputing them (§1–§2). *Minimal stateful model*: for some
algorithms keep state only for vertices where mutations happen (§2).

**Results, with their conditions.** In GraphBolt, the intermediate state takes at least
2× the memory of the input graph, over 4× for collaborative filtering and over 10× for
label propagation and multi-manifold ranking; three algorithms ran out of 320 GB on one
graph (§1, Fig. 1). Keeping 20% of the state makes the footprint 35–70% smaller; the
minimal model saves 28–58% (§1).

**Limits.** GraphBolt-based; float results are BSP-equivalent in exact arithmetic only
(see `mariappan-2019-graphbolt`).

**Takeaways for Everygraph.**
- *Graceful use of a memory budget for incremental state* — the owner's concern in
  another form: the saved state is a cache whose size follows the budget, and missing
  entries cost recomputation, not failure. If Everygraph ever keeps "updatable" result
  state, it should be such a budgeted cache, owned by the memory arbiter (r1/r11), never
  a fixed requirement.
- The numbers (≥ 2× the graph) also say why updatable state is not stored in `.eg` by
  default: it would dwarf the graph.

**Safe claims and do-not-claim.** Safe: "Incremental state in GraphBolt takes at least 2×
the input graph's memory; keeping 20% of it saves 35–70% of the footprint (Vaziri & Vora
2021)." Do not claim the same ratios for other systems.

**Citation leads.** GraphBolt; DZiG; budget-aware caching (r1).

**Decision proposed.** adopt the principle (budgeted, optional incremental state) for the
m9-04 design note; no code.

## vernier-2020-timetreemaps

```yaml
title: "Quantitative Comparison of Time-Dependent Treemaps"
authors: Eduardo Vernier, Max Sondag, João Comba, Bettina Speckmann, Alexandru Telea, Kevin Verbeek
year: 2020
venue: Computer Graphics Forum 39(3) (EuroVis 2020)
arxiv: 1906.06014
doi: 10.1111/cgf.13989
record: crossref:10.1111/cgf.13989; arxiv:1906.06014
fulltext: https://arxiv.org/abs/1906.06014
local: /home/tux/graphlab/papers/dynamic/2020-vernier-time-dependent-treemaps.pdf sha256:a51ae9882dbea34bc6baa38d1df13ccef39d3b8968c5d448ff571e3903b33b76
code: none checked
read: partial
read_parts: [abstract, §1 contributions (14 algorithms), §3 metrics, state-aware vs stateless discussion]
retrieved: 2026-11-30
area: r9-dynamic
cites: [sondag-2018-stabletreemaps]
cited_by: []
```

**Problem and contract.** Compare rectangular treemap algorithms on time-dependent data
for quality and stability.

**How it works.** 14 algorithms on many datasets; corner travel normalised by the
diagonal, and a data-aware stability score relative to a baseline that keeps the old
structure; algorithms split into state-aware (use the previous layout) and stateless
(§1, §3).

**Results, with their conditions.** State-aware algorithms are stable but their quality
decays over time; no algorithm is best on both (earlier report; summary text confirmed
in §1).

**Limits.** Treemaps, not graphs.

**Takeaways for Everygraph.** The decay of state-aware layouts is the reason a map
update needs a rebuild rule (quality margin or schedule). The two metrics (normalised
travel, baseline-relative stability) are cheap to compute on `.egmap` region discs.

**Safe claims and do-not-claim.** Safe: "State-aware treemaps trade quality for
stability over time (Vernier et al. 2020)." Do not claim a ranking for nested discs.

**Citation leads.** Sondag 2018; Hahn 2014; dynamic circle packing (not found yet).

**Decision proposed.** adopt the metrics for the map-update research issue.

## vora-2017-kickstarter

```yaml
title: "KickStarter: Fast and Accurate Computations on Streaming Graphs via Trimmed Approximations"
authors: Keval Vora, Rajiv Gupta, Guoqing Xu
year: 2017
venue: ASPLOS 2017
doi: 10.1145/3037697.3037748 (proceedings); Crossref lists the SIGPLAN Notices copy as 10.1145/3093336.3037748
record: crossref:10.1145/3093336.3037748
fulltext: https://www.cs.sfu.ca/~keval/contents/papers/kickstarter-asplos17.pdf (author page)
local: /home/tux/graphlab/papers/r9-dynamic/2017-vora-kickstarter.pdf sha256:d34a5de58d1f161c64641ccbba5d62c6a091f1d456065e74f0441831bcd2e5df
code: none found in this pass
read: full
read_parts: [all sections §1–§6, Tables 1–7, Figures 8–12 as text]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: []
cited_by: [mariappan-2019-graphbolt, feng-2021-risgraph]
```

**Problem and contract.** Keep the results of monotone path algorithms (SSSP, BFS,
SSWP, connected components, and others in Table 1, all with min/max selection
aggregations) correct under a stream of edge insertions *and deletions*.

**How it works.** With insertions only, the old value is between the initial value and
the new fixed point, so continuing from it is correct and fast (Fig. 1(a), §1). A deletion
can leave a value that is "better" than any path that still exists, and the computation
then stabilises at a wrong value (Fig. 1(b), §2; also CC with cycles). KickStarter trims:
(1) tag-and-reset propagates a bit from the deleted edge's target and resets tagged
vertices; (2) value dependence trees record, per vertex, the edge that gave it its value
and its level; on a deletion only the subtree below the cut is reset to a safe value from
other in-neighbours (§3.2–3.3, Theorem 3.1). The state is O(|V|): one parent and one
level per vertex.

**Results, with their conditions.** 16-node EC2 cluster, 8 cores and 16 GB each (§4.1);
50% of edges loaded, then 100K updates with 30% deletions per query (§4.1). Dependence
trees (VAD) are 17.7× (SSWP) and 10× (CC) faster than full reset on average (Table 4
text, §4.3); overall 8.5–23.7× over the Tornado-style baseline (abstract).

**Limits.** Monotone selection algorithms only. Distributed setting; not comparable to a
single machine.

**Takeaways for Everygraph.**
- *Under appends only, monotone kernels are exactly incremental with no extra state*:
  BFS levels, SSSP with non-negative weights, reachability and WCC labels (min-id) can
  continue from the stored result. The fixed point is unique, so the result equals a
  fresh run, bit for bit for integer outputs. This supports m9-04's "incremental where
  cheap" for those kernels and m7-05's as-of sweep.
- *Deletions need a parent per vertex.* If retraction runs are ever built, the stored
  BFS/SSSP result must keep its parent column (BFS already returns `parent`,
  api-sketch § 2.12). Note this as a condition in m9-04's retraction reservation.

**Safe claims and do-not-claim.** Safe: "For monotone min/max path algorithms, insertions
never invalidate the old values; deletions can, and a per-vertex dependence parent
suffices to repair them." Do not claim KickStarter's speed-ups for a single machine.

**Citation leads.** Tornado (SIGMOD 2016); GraphIn; RisGraph (single-machine,
per-update); Tripoline (triangle-inequality incremental queries).

**Full read (2026-11-30, continuation round).** The parts not read before (§ 3.1 overview, § 3.3.1–3.3.2
dependence trees and safe values, § 3.4 trimming for performance, § 3.5 safety proof, § 4
evaluation including Tables 2–7 and Figures 8–12, § 5 related work, § 6) were read now;
with the earlier parts the paper is read in full. New points: (1) *Insertions need no
state and no trimming*: "the approximation maintained in the presence of edge additions
is always recoverable", so continuing from the old values on the grown graph gives the
correct result (§ 3.1). This is the exact source for synthesis § 5 row 2 (continue
from the stored result after an append). (2) *The cost of being ready for deletions*:
always-on dependence tracking (a parent per vertex plus its tree level) added 13% to
query time on an insert-only stream (§ 4.6, Fig. 12b). For Everygraph, a parent column
is optional and only pays when retractions exist (R6), so it should not be stored by
default. (3) *Safety rests on a single-parent selection*: every monotone kernel listed
(reachability, BFS, SSSP, CC, widest path, MST, facility location) selects one incoming
edge per value; trimming uses tree levels as a conservative cycle test (§ 3.3, Theorem
3.1). (4) Results: value-dependence trimming was 17.7× (SSWP) and 10× (CC) faster than
resetting all impacted vertices, and 23.7× (SSSP) and 8.5× (BFS) faster than Tornado
(§ 4.2–4.3). Setup: ASPIRE on a 16-node EC2 cluster, 8 cores and 16 GB per node; 50% of
edges loaded first, then 100K updates per query with 30% deletions (§ 4.1). CC resets
up to 25.9M vertices without value dependences, because component labels spread through
fat dependence trees (§ 4.4). Takeaways stand.

**Decision proposed.** adopt the insertion-only rule as evidence; defer deletions.

## wang-2026-bwgraph

```yaml
title: "Bw-Graph: An Efficient Graph Storage System Harmonizing Topology-Aware Tree with Paged CSR"
authors: Songyao Wang, Chaokun Wang, Zecheng Li, Aoqi Zhang
year: 2026
venue: Proc. ACM Manag. Data 4(3) (SIGMOD 2026), Article 148
doi: 10.1145/3802025
record: crossref:10.1145/3802025
fulltext: owner download 2026-11-30 (ACM DL; the paper is CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/r9-dynamic/2026-wang-bwgraph.pdf sha256:357eac1637315f72361d71cb609190f0933d1ee535cd3023ab3e3208bb196ea1
code: https://github.com/yaoyaowong/Bw-Graph (not read; licence not checked)
read: partial
read_parts: [§1–§3, §4.2 (weight-constrained partitioning, Alg. 1), §7 (all experiments, Tables 2–3, Figs. 9–17), §8; §4.3–§6 (index, SMOs, MVCC) skimmed]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, zhu-2020-livegraph, yu-2024-lsmgraph]
cited_by: []
```

**Problem and contract.** A disk-resident transactional graph store (snapshot isolation,
WAL) that also runs whole-graph analytics, with vertex and edge insertions and
deletions.

**How it works.** (§3–§4.) A Bw-tree-like index whose leaves are CSR pages. Updates go
to append-only Δ pages chained to each CSR page in an in-memory mapping table;
consolidation merges a chain into its page when it passes a length threshold, and an
overfull page is split along a low-cut partition. Page contents are chosen by a
*weight-constrained partition*: KaMinPar coarse blocks, then Gorder inside each block,
then sequential packing into pages of bounded weight (Alg. 1); upper tree levels
partition the page graph again. A multi-version vertex index keeps readers unblocked
during splits. Degree-stratified compression for hub and regular vertices.

**Results, with their conditions.** Xeon E5-2630 2.2 GHz, 256 GB, buffer pool = half the
dataset, one disk; seven graphs up to UK-2007 (3.7 B edges) (§7.1). Workload: load 80%,
insert 20%, delete 10%.
- Update throughput: 745K ops/s on UK, 19× Aster (LSM-based); 16.8× lower neighbour-scan
  latency than LLAMA on DG (Fig. 9).
- Analytics: WCC on UK in 19.3 s against GridGraph's 122 s (Fig. 11). Thread counts and
  GridGraph's memory setting are not stated in the parts read.
- Ablation (Fig. 17c, YT): topology-aware page packing against ID-order packing cut CDLP
  from 3.8 s to 0.43 s (8.8×). Modularity of synthetic inputs from 0.3 to 0.8 changed
  WCC time by 3.2% (Fig. 17b).
- Disk footprint: 27 MB on RN against LLAMA's 28.5 MB (Table 3).

**Limits.** Most baselines are databases (Neo4j, Kuzu, LiveGraph) or LSM stores; the
GridGraph comparison does not say it gave GridGraph the same memory. The ablation is one
small graph. The partitioning cost at build time is not reported in the parts read.

**Takeaways for Everygraph.**
- *Topology-aware placement of runs pays most for label-propagation-like kernels.* An
  8.8× CDLP gain from packing by KaMinPar + Gorder rather than by id supports doing the
  locality reorder once at build time and keeping it across merges (r2/r5 own the
  reorder decision; r9's point is that merges must not undo it). Where: m9-04 merge
  text ("a merge keeps the run's node order"). Cost: text. Test: run a kernel on a
  merged file and on a rebuilt one; same order, same time.
- *Δ chains per page are a single-edge-latency design.* Everygraph sells batch appends,
  not transactions; reject the page-delta structure.

**Safe claims and do-not-claim.** Safe: "packing pages by a locality partition instead of
by id cut CDLP time 8.8× on one graph in Bw-Graph (SIGMOD 2026, Fig. 17c)." Do not claim
it beats GridGraph under equal memory.

**Citation leads.** Aster (Poly-LSM); BG3 (Bw-tree graph store); DGraph (SCC-ordered
storage).

**Decision proposed.** reject the structure; monitor the placement result.

## wheatman-2023-cpma

```yaml
title: "CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers"
authors: Brian Wheatman, Randal Burns, Aydın Buluç, Helen Xu
year: 2024
venue: PPoPP 2024 (arXiv 2305.05055v3)
arxiv: 2305.05055
doi: 10.1145/3627535.3638492
record: crossref:10.1145/3627535.3638492; arxiv:2305.05055
fulltext: https://arxiv.org/pdf/2305.05055
local: /home/tux/graphlab/papers/r9-dynamic/2023-wheatman-cpma.pdf sha256:273f37b7ead06ea081bd22a3a6d80dcd40716eacf9adbdd8f4563499a44c5990
code: F-Graph (not cloned)
read: partial
read_parts: [abstract, §1 incl. F-Graph summary, PMA background]
retrieved: 2026-11-30
area: r9-dynamic
cites: [dhulipala-2022-pactrees, dhulipala-2019-aspen]
cited_by: [wheatman-2024-byo]
```

**Problem and contract.** A compressed, dynamic, ordered set with batch-parallel updates
and fast scans, without pointers.

**How it works.** A packed memory array (array with gaps) whose segments are
difference-compressed, with batch-parallel insertion that rebalances by regions; F-Graph
is a dynamic graph system built on it (§1).

**Results, with their conditions.** 3× faster batch inserts and 4× faster range queries
than compressed PaC-trees on average; F-Graph 1.2× faster on graph algorithms and 2×
faster on batch inserts than compressed PaC-trees, and 1.3× / 2× against Aspen (abstract).

**Limits.** In memory.

**Takeaways for Everygraph.** The best compressed in-memory dynamic graphs are now within
a small factor of static ones, at about the bits of PaC-trees. If Everygraph ever needs
in-place growth inside one run (it does not today), a compressed PMA is the reference.
Not a decision now.

**Safe claims and do-not-claim.** Safe: "F-Graph (CPMA) is 1.2× faster than compressed
PaC-trees on graph algorithms (PPoPP 2024)." Do not compare its space with Everygraph's
without a common graph.

**Citation leads.** BYO; PCSR/PPCSR (Wheatman & Xu); VCSR.

**Decision proposed.** monitor.

## wheatman-2024-byo

```yaml
title: "BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers"
authors: Brian Wheatman, Xiaojun Dong, Zheqi Shen, Laxman Dhulipala, Jakub Łącki, Prashant Pandey, Helen Xu
year: 2024
venue: PVLDB 17(9) 2024, pp. 2307–2320
doi: 10.14778/3665844.3665859
record: crossref:10.14778/3665844.3665859
fulltext: https://www.vldb.org/pvldb/vol17/p2307-wheatman.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2024-wheatman-byo.pdf sha256:3aa84f738d7734f140a918c15230e88112eba33af543f1c4bf982114066f7015
code: BYO on top of GBBS (not cloned)
read: full
read_parts: [all sections §1–§7, Tables 1–6, figure captions]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [dhulipala-2019-aspen, dhulipala-2022-pactrees, pandey-2021-terrace, wheatman-2023-cpma]
cited_by: []
```

**Problem and contract.** An apples-to-apples comparison of graph *containers*, not
systems: the same 10 GBBS algorithms over 20+ containers and 10 graphs, through one
small API.

**How it works.** BYO implements the Ligra/GBBS interface on top of a minimal container
API (a few neighbourhood operations), so any container plugs in; optimizations such as
"inline" small neighbour sets are made available to all (§1–§2).

**Results, with their conditions.** Dual Xeon Gold 6338, 64 cores, 128 hyper-threads,
1 TiB (setup). Over 100 settings (10 algorithms × 10 graphs), the specialized dynamic
containers (PaC-trees, Terrace, DHB, CPMA, SSTGraph, Aspen) are 1.11–1.44× slower than
CSR on average; an off-the-shelf B-tree with the inline optimization is 1.22× slower;
the best is a vector of uncompressed PaC-trees + inline at 1.11× (§6, Table 5 text).
A reduced API costs 1.16× (abstract). Compression halves space; bytes per edge vary 2–10×
across graphs for one container (§6).

**Limits.** In memory (1 TiB host); no out-of-core case; compares against uncompressed CSR; undirected, unweighted graphs only.

**Takeaways for Everygraph.**
- *Anti-echo correction.* With many threads and a common algorithm layer, the read cost
  of good dynamic containers is 1.1–1.4× of CSR, not the 2.4–11× of the single-threaded
  `su-2025-revisiting`. The case for immutable compressed runs in Everygraph must
  therefore rest on space (compression, out of core), determinism (byte-identical runs,
  canonical order) and batch appends — not on a large read-speed gap. Correct the
  earlier report's framing (sota-dynamic § 2.1) in the synthesis.
- *A container layer costs little, if it keeps early exit and parallel maps.* The layer
  itself costs about 1.05× (BYO vs GBBS) and one indirection per list about 1.07×; a
  reduced API without early exit and parallel per-list maps costs 1.16× on average and up
  to 3.1× (Table 4). Evidence for Everygraph's edge-map `Source` design: a multi-run
  source should keep both operations.
- *Compression is for fit, not for in-memory speed*: 1.1–1.23× slower in memory (§ 6.5).
  Everygraph's compressed runs must be justified by space and out-of-core reads.

**Safe claims and do-not-claim.** Safe: "In BYO (64 cores, GBBS algorithms), dynamic
containers ran 1.11–1.44× slower than CSR on average." Do not quote it against
compressed or out-of-core formats.

**Citation leads.** CPMA/F-Graph; SSTGraph; DHB; GBBS.

**Full read (2026-11-30, continuation round).** Every section was read (§ 1–§ 7, Tables 1–6 as text, Figures 2,
3 and 6 captions). Two points of the partial card were too loose and are corrected here:
(1) *What 1.16× measures.* It is the cost of a **reduced API on top of CSR** (only
`map_neighbors`, `num_vertices`, `degree`, `num_edges`) against the full API with
early-exit and parallel maps (Table 4). The worst case is 3.1× (LDD on Kron, no early
exit) and k-core on Twitter loses 1.8× without parallel map (§ 6.3). The cost of the
abstraction layer itself is smaller: BYO is within about 1.05× of GBBS (§ 6.4), and a
vector of vectors (one indirection per list) is 1.07× slower than CSR (§ 6.5,
"Advantages of GraphContainer API"). So the evidence for a multi-run `Source` is: the
layer costs about 1.05×, an extra indirection per list about 1.07×, **and** the source
must offer early exit and parallel per-list maps or skewed graphs lose up to 2–3×.
(2) *Compression costs time in memory.* Compressed CSR, Aspen, PaC-trees and PMA were
1.1–1.23× slower than their uncompressed versions, and the paper says so against earlier
claims of speed-ups from compression (§ 6.5, "Effect of compression"); compression is
"important for feasibility", and halves space. This measures in-memory runs on a 1 TiB,
64-core host; it says nothing about out-of-core reads, where Everygraph's case for
compression rests. New detail: the GAP gap is 1.6× on average but mostly CC (Afforest
vs union-find); 1.15× without CC (§ 6.4). Batch inserts: semi-sorted batches are fastest
for large batches; the batch-parallel PMA is 2–5× faster than an Abseil B-tree on large
batches (§ 6.6). All graphs undirected and unweighted; 3 trials plus a warm-up (§ 6.2).
Takeaway 1 (read cost 1.11–1.44×) stands. Takeaway 2 is narrowed as above.

**Decision proposed.** adopt as the corrected evidence on read cost.

## wu-2014-temporalpaths

```yaml
title: "Path Problems in Temporal Graphs"
authors: Huanhuan Wu, James Cheng, Silu Huang, Yiping Ke, Yi Lu, Yanyan Xu
year: 2014
venue: PVLDB 7(9) 2014
doi: 10.14778/2732939.2732945
record: crossref:10.14778/2732939.2732945
fulltext: https://www.vldb.org/pvldb/vol7/p721-wu.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2014-wu-temporal-paths.pdf sha256:5d66b18410fa21f797a7635f0fcec80f18cd0275b734ffa4ff4fe5bac8ccb54c
code: none found
read: partial
read_parts: [abstract, §1, §2 temporal graph model, §3 definitions and Lemmas 1–4, §4.1 edge stream, §4.2 Algorithm 1 and its bounds]
retrieved: 2026-11-30
area: r9-dynamic
cites: [holme-2012-temporal, casteigts-2012-tvg]
cited_by: []
```

**Problem and contract.** Four "minimum temporal paths" from a source over a time
interval [tα, tω]: earliest arrival, latest departure, fastest (least elapsed time) and
shortest (least total traversal time). A temporal edge is (u, v, t, λ): start time t and
traversal time λ; a path must have t_i + λ_i ≤ t_{i+1} (§2–3).

**How it works.** Subpaths of optimal temporal paths need not be optimal (Lemmas 1–4),
so Dijkstra-style greedy fails. Earliest-arrival and latest-departure paths are computed
in one scan of the *edge stream* — all temporal edges sorted by start time — in
O(n + M) time and O(n) space (Algorithm 1, §4.2); fastest paths need one scan per
distinct start time of the source's out-edges; shortest paths need per-vertex sorted
lists (§4.3–4.4).

**Results, with their conditions.** Not read in this pass (§6).

**Limits.** Single source; the edge-stream order is a global time order, not the
per-vertex neighbour order of a CSR.

**Takeaways for Everygraph.**
- *Time-respecting paths need a global time order of events*, not the neighbour-sorted
  adjacency. m7-05 defines temporal path semantics ("define, do not implement"). The
  storage consequence: a time-sorted event permutation (one u32/u64 per event) or a
  time-sorted copy of the event layer — the same structure m7-05's as-of sweep needs.
  One permutation serves both; m7-05's design note should say so.
- *Durations.* Many temporal datasets (calls, flights, sessions) have a traversal time or
  an end time. Everygraph's time role is one instant (graph-semantics § 2.6). Reserve a
  second time role (`end` or `duration`) in the column roles, so that interval edges do
  not need a format change later. Text only.
- *Semantics to fix in the definition:* strict (t_i + λ_i < t_{i+1}) or non-strict (≤),
  and whether λ = 0 is allowed; Wu uses ≤ and λ ≠ 0 (§2).

**Safe claims and do-not-claim.** Safe: "Earliest-arrival paths from one source take one
pass over the time-sorted events and O(n) memory (Wu et al. 2014, §4.2)." Do not claim
the same for fastest or shortest temporal paths.

**Citation leads.** Xuan, Ferreira, Jarry (journeys, 2003); TopChain reachability
(Wu et al. ICDE 2016); temporal betweenness (Buß et al. KDD 2020); Holme & Saramäki.

**Decision proposed.** adopt (definitions for m7-05's design note; reserve the duration
role and the time-sorted permutation); implementation deferred.

## xie-2026-radixgraph

```yaml
title: "RadixGraph: A Fast, Space-Optimized Data Structure for Dynamic Graph Storage"
authors: Haoxuan Xie, Junfeng Liu, Siqiang Luo, Kai Wang
year: 2026
venue: Proc. ACM Manag. Data (per Semantic Scholar); arXiv 2601.01444
arxiv: 2601.01444
record: arxiv:2601.01444
fulltext: https://arxiv.org/abs/2601.01444
local: /home/tux/graphlab/papers/dynamic/2026-radixgraph.pdf sha256:f147ade8e9520b5edab23cc8a2b52c17026518ec0393b53658fe7b0aeb109092
code: https://github.com/ForwardStar/RadixGraph [Apache-2.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1 design summary (SORT vertex index, snapshot-log edge storage), §3 snapshot-log compaction bound]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** A fast, memory-efficient in-memory dynamic graph structure.

**How it works.** A space-optimized radix-tree vertex index; per-vertex edge storage as
a "snapshot" array plus a log of recent updates; when a log fills, compaction rewrites
the snapshot, with the new log size chosen so that compaction cost is amortized O(1)
per update (§3, lines 317–373 of our text copy).

**Results, with their conditions.** Up to 16.27× faster ingest than the best baseline and
40.1% less memory on average (abstract).

**Limits.** In memory; analytics only "competitive".

**Takeaways for Everygraph.** Snapshot + log with amortized compaction, again — at the
per-vertex level. Everygraph does the same at file level (base run + segment runs). A
radix-tree vertex index addresses sparse external ids, which Everygraph handles with
its dictionary and dense ids. No change.

**Safe claims and do-not-claim.** Safe: "RadixGraph keeps a snapshot array and an update
log per vertex, compacted with amortized O(1) cost." Do not claim analytics parity with
CSR.

**Citation leads.** Spruce (cited as buffering inserts in a fixed array); ART (adaptive
radix tree).

**Decision proposed.** reject as a store.

## yoghourdjian-2018-limits

```yaml
title: "Exploring the Limits of Complexity: A Survey of Empirical Studies on Graph Visualisation"
authors: Vahan Yoghourdjian, Daniel Archambault, Stephan Diehl, Tim Dwyer, Karsten Klein, Helen C. Purchase, Hsiang-Yun Wu
year: 2018
venue: Visual Informatics 2(4), 2018 (arXiv 1809.00270)
arxiv: 1809.00270
record: arxiv:1809.00270
fulltext: https://arxiv.org/abs/1809.00270
local: /home/tux/graphlab/papers/dynamic/2018-yoghourdjian-limits-complexity.pdf sha256:eab6010caaf6f4fa994a3eaf55db39be66e2e5d004bb4cc6f448a67c03ba0964
code: none
read: partial
read_parts: [abstract, §3 method (152 studies), §4 graph sizes in evaluations]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** Survey of the sizes of graphs used in empirical studies of
graph visualization.

**How it works.** 152 studies coded by graph size and task (§3).

**Results, with their conditions.** Most studies use small graphs; about 80% use at most
100 nodes (§4; "100 nodes in their evaluations", line 348 of our text copy).

**Limits.** Counts, not effects.

**Takeaways for Everygraph.** Evidence that user findings on stability (and most layout
findings) come from small graphs. Any map-update design rests on extrapolation; label it.

**Safe claims and do-not-claim.** Safe: "Most of 152 empirical graph-visualization studies
use graphs of at most about 100 nodes." Do not quote 80% without "about".

**Citation leads.** r10 (users) for studies at scale.

**Decision proposed.** monitor.

## yu-2023-layph

```yaml
title: "Layph: Making Change Propagation Constraint in Incremental Graph Processing by Layering Graph"
authors: Song Yu, Shufeng Gong, Yanfeng Zhang, Wenyuan Yu, Qiang Yin, Chao Tian, Qian Tao, Yongze Yan, Ge Yu, Jingren Zhou
year: 2023
venue: ICDE 2023 (arXiv 2304.07458)
doi: 10.1109/ICDE55515.2023.00212
arxiv: 2304.07458
record: s2 citegraph row (DOI 10.1109/ICDE55515.2023.00212); arxiv:2304.07458
fulltext: https://arxiv.org/pdf/2304.07458
local: /home/tux/graphlab/papers/r9-dynamic/2023-layph.pdf sha256:23e71cd1c475c4fdcbc52171d1575839258a2edc5a7f5b46b5ac91eb58ff9bd3
code: none checked
read: partial
read_parts: [§1 introduction incl. the two-layer idea and headline result]
retrieved: 2026-11-30
area: r9-dynamic
cites: [gong-2021-ingress]
cited_by: []
```

**Problem and contract.** Incremental iterative processing (SSSP, PageRank) where a small
change propagates over much of the graph.

**How it works.** Two layers: an upper "skeleton" graph that summarizes dense subgraphs
with shortcut edges, and lower disjoint subgraphs; changes propagate globally only over
the skeleton, then locally in the touched subgraphs (§1).

**Results, with their conditions.** 9.08× faster response on average, up to 36.66×, than
earlier incremental systems (§1).

**Limits.** Needs a precomputed layering; convergence semantics (to tolerance) for
PageRank.

**Takeaways for Everygraph.** A hierarchy of communities (m4-06) is a natural skeleton:
propagation over the quotient graph, then inside touched communities. Interesting for a
future approximate update path; it does not change the exactness rules.

**Safe claims and do-not-claim.** Safe: "Layph limits change propagation to a skeleton
plus touched subgraphs, 9.08× faster on average (ICDE 2023)." No exactness claim.

**Citation leads.** Ingress; Maiter; hierarchical PageRank.

**Decision proposed.** monitor.

## yu-2024-lsmgraph

```yaml
title: "LSMGraph: A High-Performance Dynamic Graph Storage System with Multi-Level CSR"
authors: Song Yu, Shufeng Gong, Qian Tao, Sijie Shen, Yanfeng Zhang, Wenyuan Yu, Pengxi Liu, Zhixin Zhang, Hongfu Li, Xiaojian Luo, Ge Yu, Jingren Zhou
year: 2024
venue: Proc. ACM Manag. Data 2(6) (SIGMOD 2025 issue), article 243
doi: 10.1145/3698818
arxiv: 2411.06392
record: crossref:10.1145/3698818; s2 search/match (2026-11-30)
fulltext: https://arxiv.org/abs/2411.06392
local: /home/tux/graphlab/papers/dynamic/2024-yu-lsmgraph.pdf sha256:31244be9caf373de6ecea2623d4813a47c6566f6584ef437ce266cc09828f9be
code: not checked in this pass
read: full
read_parts: [all sections §1–§7 and acknowledgments; figures as text; references skimmed for leads]
retrieved: 2026-11-30
full_read: 2026-11-30 (continuation round)
area: r9-dynamic
cites: [macko-2015-llama, zhu-2020-livegraph]
cited_by: [su-2025-revisiting]
```

**Problem and contract.** A disk-resident dynamic graph store that takes single-edge
inserts and deletes at high rate and still serves analytics (SSSP, BFS, CC, SCAN).
Snapshot isolation per edge (a timestamp per edge). No compression. 8-byte vertex ids by
default.

**How it works.** (§3.2, §4.) An in-memory MemGraph (64 MB; hash map of vertex → first
edge; low-degree vertices in fixed-size array segments in arrival order, high-degree ones
in a skip list) is flushed to level 0 as a CSR file without merging. Levels 1…4 each hold
one CSR, split into segment files by vertex range so that one vertex's edges sit in one
segment; capacity grows by T = 10 per level, at most 5 levels (§5.1). Compaction merges
the overlapping level-0 files with level 1 in one pass, and later moves one segment at a
time to the next level ("vertex-aware compaction": k-way merge by source, then by
destination). A segment file stores `⟨src, offset⟩` pairs only for the vertices it holds
(not a dense offset array), a Bloom filter, and per-edge records `⟨dst, ts, offset,
marker⟩`: the insert timestamp, the offset of the edge's properties, and a delete
marker (§4.2.1, Fig. 6). A multi-level index keeps per vertex: the first level-0 file,
one (file, offset) position, and a pointer into 4 KiB pages for further positions,
because the last two levels hold about 99% of edges when T = 10 (§4.2.2). The index is
updated in place and rebuilt from the files after a crash. A version chain covers the
MemGraph and level 0; deeper levels are versioned per vertex through the index (§4.3).
Deleted vertex ids are recycled for new vertices, as in LiveGraph and RisGraph (§5.1).

**Results, with their conditions.** AliCloud ecs.i2.4xlarge, 16 vCPU, cgroup 16 GB,
SSD at about 500 MB/s; IT-2004, UK-2007, Twitter, Friendster; 80% inserted as base, the
rest measured (§5.1). Insert throughput: §5.2 text says 50.56× (up to 58.71×) over
LiveGraph and 11.60× over RocksDB; the introduction says 36.12× over LiveGraph, 2.85×
over LLAMA, 8.07× over RocksDB (line 183 of our text copy) — the two sections disagree
for LiveGraph and RocksDB. Analytics: 24.4× over LiveGraph and 3.1× over LLAMA on
average (introduction). On SCAN, LLAMA and LSMGraph are "comparable" (§5.3). Space:
45% of LiveGraph, 24% of LLAMA, 27% more than MBFGraph (which stores no timestamps)
(§5.4, Fig. 14). LLAMA cannot handle deletions in its released code, so it is absent from
the mixed test (§5.2).

**Limits.** No comparison against a static CSR or a compressed static format on the same
data, so the read cost of the levels is never isolated. Per-edge timestamps and markers
cost space that a batch-append design does not need. Vertex-id recycling breaks any
stored result that is indexed by vertex id. The two speed-ups for the same comparison
disagree inside the paper.

**Takeaways for Everygraph.**
- *Sparse per-run index* (`⟨src, offset⟩` only for present vertices) is the design the
  reserved `sparse` flag (eg-adjacency § 3, ADR 0028 A1) anticipates. Confirmed as the
  practice; no change.
- *Levelled merge with T = 10 and few levels* is a reasonable default for m9-04. Their
  observation that the last two levels hold about 99% of edges means most lists live in
  one or two runs, which bounds the k-way merge per list that m9-11 requires. Cheapest
  test: the m9-04 lab experiment (base 90% + ten 1% runs).
- *Do not recycle ids.* LSMGraph, LiveGraph and RisGraph recycle deleted vertex ids.
  Everygraph's stored results and maps are indexed by dense id; a recycled id would make
  an old result describe a different node. Write "ids are never reused; a deleted node
  keeps its id as a tombstone" into the id rules before segments are built (ADR 0003/0008
  scope). Cost: text only.
- *Deletion as a marker in a later run* is the simplest retraction model; it needs a
  lookup on write (§5.2 notes the cost). For Everygraph the reserved "retractions" run
  flag of m9-04 is the place.

**Safe claims and do-not-claim.** Safe: "LSMGraph keeps one CSR per level with T = 10
and at most 5 levels, and a sparse per-file vertex index." Do not claim: any read-cost
ratio of LSMGraph against a static CSR (not measured); "2.85× over LLAMA" without saying
it is the introduction's average for inserts.

**Citation leads.** LLAMA (ICDE 2015); GraphSSD; MBFGraph; RisGraph (id recycling);
Bentley–Saxe / LSM theory (O'Neil 1996); later work citing LSMGraph (2025–2026 graph
LSM stores).

**Full read (2026-11-30, continuation round).** Every section was read, from the abstract to § 7, with the
figures as text. The partial read is confirmed on every point above; nothing in it is
contradicted. New points from the parts not read before:
(1) *Merge equivalence is their correctness argument.* During a compaction, a reader of v0
may see the new file while a reader of v1 still sees the old ones; this is correct only
because "the data in file fid 6 is identical to that in files fid 4, fid 5, and fid 3"
(§ 4.3, Example 3). It is the same invariant as ADR 0028 S4, stated for content, not
bytes; LSMGraph does not test it. (2) *Merge granularity.* All overlapping level-0
files go to level 1 in one compaction; deeper levels move one segment at a time (partial
merge leveling, § 4.2.1, § 6 "Filter in LSM-tree"). This is a real instance of the
"granularity" and "which run" primitives of `sarkar-2021-lsmcompaction`. (3) *Snapshots
are transaction time only.* A reader takes the latest timestamp τ and reads edges with
`ts ≤ τ` and no delete marker (§ 4.3); there is no event-time notion (supports R5:
these are two different clocks). (4) *The index is a cache.* It is not persisted and is
rebuilt from the per-file `⟨src, offset⟩` pairs after a crash (§ 4.2.2); only the run
files are the truth, as in Everygraph's design. (5) *Ablations.* The multi-level index
beats Bloom filters by 1.05–1.32× on SSSP and SCAN (Fig. 17); the hybrid MemGraph
beats array-only and skip-list-only buffers (Fig. 15, numbers only in the figure).
(6) *Machine and setup*: 13,000 lines of C++, 8-byte ids, properties stored as strings,
16 threads (8 read, 8 write in mixed tests), cgroup 16 GB on a 128 GB host, 500 MB/s
SSD (§ 5.1). (7) *The read cost of k runs against one run is still not measured*: every
analytics comparison is against other dynamic stores, and SCAN is only "comparable" to
LLAMA (§ 5.3). E1 stays necessary. (8) *Id recycling* is confirmed in § 5.1 text
("the IDs of deleted vertices are reused"). Takeaways unchanged; the "no id reuse" rule
(R4) and the levelled design stand.

**Decision proposed.** adopt (levelled runs, sparse index; already in m9-04) and adopt
the "no id reuse" rule as a reservation; reject per-edge timestamps and id recycling.

## zarayeneh-2021-deltascreening

```yaml
title: "Delta-Screening: A Fast and Efficient Technique to Update Communities in Dynamic Graphs"
authors: Neda Zarayeneh, Ananth Kalyanaraman
year: 2021
venue: IEEE Transactions on Network Science and Engineering 8(2), 2021
doi: 10.1109/TNSE.2021.3067665
record: crossref:10.1109/tnse.2021.3067665
fulltext: https://par.nsf.gov/servlets/purl/10223359
local: /home/tux/graphlab/papers/dynamic/2021-zarayeneh-delta-screening.pdf sha256:99f71a123047eeb99b374e97bab88d67892344616b0753e68b32cd706e465e72
code: none checked
read: partial
read_parts: [abstract, method (screening of affected vertices for Louvain and SLM), results Table rows with Q values, order-of-processing paragraph]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [sahu-2024-dfleiden]
```

**Problem and contract.** Pick the vertices whose community may change after a batch,
then run Louvain or SLM seeded from the previous partition on those only.

**How it works.** A screening rule over the endpoints of inserted and deleted edges
selects vertices to re-evaluate; the static method runs restricted to them.

**Results, with their conditions.** Up to 38× over static (earlier report; not
re-checked here). On one batch, processing deletions first gives Q = 0.658227, additions
first 0.652412 (method paragraph and table rows, lines 604–605 and 843–855 of our text
copy).

**Limits.** Sequential; quality depends on the order of updates inside a batch.

**Takeaways for Everygraph.** Even a sequential, fully ordered incremental method
depends on the order inside a batch. Everygraph's history key for incremental results
must therefore include a canonical order of events within each batch (it has one: the
storage order of the run), not only the batch boundaries.

**Safe claims and do-not-claim.** Safe: "Delta-screening's result changed with the
order of updates within one batch (Q 0.658227 vs 0.652412)." Do not quote the 38×
without its table.

**Citation leads.** Kalyanaraman's Grappolo; dynamic Louvain (Aynaud & Guillaume).

**Decision proposed.** adopt as evidence (order inside a batch is part of the history).

## zhang-2024-slidingcc

```yaml
title: "Incremental Sliding Window Connectivity over Streaming Graphs"
authors: Chao Zhang, Angela Bonifati, M. Tamer Özsu
year: 2024
venue: PVLDB 17(10) 2024 (extended version on arXiv)
arxiv: 2406.06754
record: arxiv:2406.06754 (PVLDB DOI not confirmed)
fulltext: https://arxiv.org/pdf/2406.06754
local: /home/tux/graphlab/papers/r9-dynamic/2024-sliding-window-connectivity.pdf sha256:198866d9a34f67b65ad535374aa1c1d72a342aa8f625f27906cea01feda105be
code: artifact named in the paper (not checked)
read: partial
read_parts: [abstract, §1, §2 BIC model (chunks, forward and backward buffers, Fig. 2), §3 challenges C1–C2]
retrieved: 2026-11-30
area: r9-dynamic
cites: [acar-2019-batchconnectivity]
cited_by: []
```

**Problem and contract.** Connectivity queries (same component or not) over a sliding
window of a stream (window size, slide interval), with high throughput and low latency.

**How it works.** The "bidirectional incremental computation" (BIC) model splits the
stream into chunks aligned with the slide. Per chunk it keeps a *forward* buffer
(union-find over the chunk's edges in time order) and a *backward* buffer (union-find
over the chunk's edges in reverse time order, one state per suffix). A window is the
suffix of one chunk plus the prefix of the next; a query merges one backward and one
forward buffer. No edge is ever deleted: expiry is handled by choosing which buffers to
merge (§1–§2). It avoids fully dynamic connectivity structures (HDT, HK).

**Results, with their conditions.** 14× higher throughput and up to 3,900× lower P95
latency than the best earlier indexes (abstract).

**Limits.** Connectivity only (any monotone, mergeable summary would work the same way);
backward buffers cost memory (§3, challenge C1).

**Takeaways for Everygraph.** *Rolling windows over append-only data need no deletions.*
For m7-05's rolling windows (after 0.1), monotone results (WCC, reachability, event
counts) can be computed per time chunk forward and backward and merged — the classic
two-stack sliding-window aggregation, specialised to union-find. With chunks aligned to
segments or to time buckets, this gives every window of a rolling sweep for about two
passes over the events. It needs the time-sorted event order already noted
(`wu-2014-temporalpaths`). Deterministic if union-find uses min-id labels.

**Safe claims and do-not-claim.** Safe: "Sliding-window connectivity can be answered
from forward and backward union-find buffers per chunk without deleting edges (BIC)."
Do not quote the 3,900× outside its latency setting.

**Citation leads.** Sliding-window aggregation (Tangwongsan et al., "two stacks",
FiBA); "Low-Latency Sliding Window Connectivity" (2024, same group); HDT.

**Decision proposed.** adopt as the design for rolling windows of monotone results
(m7-05 design note); implementation after 0.1.

## zhang-2026-dynsurvey

```yaml
title: "A Comprehensive Survey on Dynamic Graph Processing: Storage and Analytics"
authors: Yuan Zhang, Huawei Cao, Yue Shen, Sibo Li, Yang Feng, Chunxiang Wang, Xuejun An, Xiaochun Ye
year: 2026
venue: IEEE TKDE 38(5):2488–2507, May 2026
doi: 10.1109/TKDE.2026.3667713
record: crossref:10.1109/tkde.2026.3667713
fulltext: owner download 2026-11-30 (IEEE Xplore, institutional access)
local: /home/tux/graphlab/papers/r9-dynamic/2026-zhang-dynsurvey-tkde.pdf sha256:3f49f8ea05e1efcf1ca29f3b5fea71341bce95cda54b892ca14504e6639b2908
code: https://github.com/yzhang610/DynGraphSurvey (reading list; not read)
read: full
read_parts: [§I–§VII, Tables I–III, Figs. 1–7; § IV-B (graph databases) read for the names it lists only]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, deleo-2021-teseo, yu-2024-lsmgraph, huang-2025-bach, kumar-2019-graphone, zhu-2020-livegraph, feng-2021-risgraph, fuchs-2022-sortledton, shi-2024-spruce, dhulipala-2019-aspen, dhulipala-2022-pactrees, iyer-2021-tegra, pandey-2021-terrace, qi-2024-lsgraph, deng-2025-bubble, wheatman-2023-cpma, liu-2023-mbfgraph, vora-2017-kickstarter, mariappan-2019-graphbolt, mariappan-2021-dzig, afarin-2023-commongraph, yu-2023-layph, gong-2021-ingress, chen-2024-mergegraph, besta-2023-streamingsurvey, su-2025-revisiting, wheatman-2024-byo]
cited_by: []
```

**Problem and contract.** A taxonomy of dynamic graph *storage* (CPU: CSR-like, AL-like,
other; GPU; graph databases) and dynamic graph *analytics* (CPU and GPU incremental
systems, streaming partitioners), plus design principles and open problems (§I, Fig. 2).
It is a catalogue: no measurements of its own.

**How it works.** §II defines evolving graphs (snapshots) and streaming graphs
(operation tuples with +, −, ∗). §III lists principles (space, locality, indexing,
consistency; latency, parallelism, scalability). §IV-A describes about 40 stores in one
paragraph each (Fig. 6 and Table III); §V-A about 25 incremental systems (Fig. 7); §V-B
three streaming partitioners (2PS-L, CUTTANA, SP5). §VI-A discusses how storage and
analytics constrain each other.

**Results, with their conditions.** None measured. Its summary claims (§IV-C, §V-D):
CSR-like stores favour reads, AL-like stores favour updates at a memory cost; GPU
dynamic storage is little explored; incremental analytics is "dominated by CPU-based
systems built on shared memory". §II-A.5 records the usual evaluation method: load 50–80%
of a static graph, then stream the rest in batches; benchmarks named are GBBS, BYO, the
GFE driver and LDBC.

**Limits.** Descriptive; no head-to-head numbers, no failures or negative results, and
no word on determinism, result keys or reproducibility. Several system descriptions are
one or two sentences from the abstracts. The § VI-A point that "logical graph views or
execution planners" can decouple storage from analytics is stated, not shown.

**Takeaways for Everygraph.**
- *Coverage check (the reason it was on missing.md).* Every store and incremental system
  it names already has a card or a queue row here, except Wind-Bell Index, GraphTau,
  QRelevant, Grapin and the GPU stores GPMA/LPMA. None of these bears on a format,
  result-key or capability-sheet decision (GPU-only, or single-edge index structures
  of the class `su-2025-revisiting` already covers). Where: synthesis § 1 and § 11.
  Cost: none. Test: none needed.
- *No new technique.* The survey's own open problems (heterogeneous hardware,
  concurrency, dynamic pattern matching, DGNNs) are outside Everygraph's scope.

**Safe claims and do-not-claim.** Safe: "a 2026 survey of dynamic graph storage and
analytics groups stores into CSR-like, adjacency-list-like and tree/hybrid classes and
reports no measurement of its own." Do not cite it for any speed or memory number.

**Citation leads.** Wind-Bell Index [93]; GraphTau [137]; QRelevant [141]; Grapin [149];
IncBoost [28] and ACGraph [140] (already queued); LSM-Community [80] (queued).

**Decision proposed.** monitor. It closes the coverage check; it changes no rule.

## zhu-2020-livegraph

```yaml
title: "LiveGraph: A Transactional Graph Storage System with Purely Sequential Adjacency List Scans"
authors: Xiaowei Zhu, Guanyu Feng, Marco Serafini, Xiaosong Ma, Jiping Yu, Lei Xie, Ashraf Aboulnaga, Wenguang Chen
year: 2020
venue: PVLDB 13(7) 2020
doi: 10.14778/3384345.3384351
arxiv: 1910.05773
record: crossref:10.14778/3384345.3384351
fulltext: https://arxiv.org/abs/1910.05773
local: /home/tux/graphlab/papers/dynamic/2020-zhu-livegraph.pdf sha256:c345f84bba3c82d059510065438726171b87534731ffbf70dfdd091dbcf63b67
code: https://github.com/thu-pacman/LiveGraph [Apache-2.0, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, Transactional Edge Log design overview]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [yu-2024-lsmgraph, su-2025-revisiting, huang-2025-bach]
```

**Problem and contract.** A transactional graph store whose adjacency scans stay purely
sequential, for real-time analytics on fresh data.

**How it works.** Each vertex's edges live in a Transactional Edge Log (TEL), an
append-only per-vertex log with per-edge creation/invalidation timestamps and a Bloom
filter; concurrency control uses the TEL layout (§1). Deleted vertex ids are recycled
(reported by `yu-2024-lsmgraph` §5.1).

**Results, with their conditions.** Not re-read in this pass. Third parties: LSMGraph is
36–51× faster at inserts on disk; Su et al. measure LiveGraph at 2.5× CSR on lj PageRank
single-threaded (11.88 vs 4.66 s, Table 5).

**Limits.** Per-edge timestamps and version checks on every scan.

**Takeaways for Everygraph.** Per-edge timestamps serve transactions; Everygraph's
per-event *time* column serves windows and is a different thing (data, not concurrency).
Do not merge the two notions. Id recycling, which LiveGraph introduced, is the practice
Everygraph must exclude (see `yu-2024-lsmgraph`).

**Safe claims and do-not-claim.** Safe: "LiveGraph keeps a per-vertex append-only edge log
with timestamps." Do not quote its own numbers (not re-read).

**Citation leads.** RisGraph (same group); Teseo; GFE driver.

**Decision proposed.** reject as a store.

## zhuang-2019-dynamo

```yaml
title: "DynaMo: Dynamic Community Detection by Incrementally Maximizing Modularity"
authors: Di Zhuang, J. Morris Chang, Mingchen Li
year: 2019
venue: IEEE TKDE (online 2019; arXiv 1709.08350)
arxiv: 1709.08350
doi: 10.1109/tkde.2019.2951419
record: crossref:10.1109/tkde.2019.2951419; arxiv:1709.08350
fulltext: https://arxiv.org/pdf/1709.08350
local: /home/tux/graphlab/papers/r9-dynamic/2019-zhuang-dynamo.pdf sha256:660102f60cfb176ba35d33cd44be9a5d0c4e44006555899babdc87b2cd598634
code: https://github.com/nogrady/dynamo [MIT, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, method overview (incremental modularity gain per change type)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
```

**Problem and contract.** Update a modularity-based partition after edge and node
changes, as good as rerunning Louvain on each snapshot but faster.

**How it works.** Each kind of change (intra- or inter-community edge addition or
removal, node addition or removal) gets a rule for which vertices to re-examine, with
incremental modularity gains; then Louvain-style moves on those (method section).

**Results, with their conditions.** Better than Louvain and five dynamic algorithms on 6
real and 10,000 synthetic networks (abstract); tables not read.

**Limits.** Sequential; history-dependent like every incremental method.

**Takeaways for Everygraph.** One more instance of the pattern "warm start + affected
set": nothing beyond `sahu-2024-dfleiden`. Confirms the family; no new decision.

**Safe claims and do-not-claim.** Safe: "DynaMo updates modularity communities by rules
per change type." No numbers.

**Citation leads.** Aynaud & Guillaume; Rossetti & Cazabet survey.

**Decision proposed.** monitor.
