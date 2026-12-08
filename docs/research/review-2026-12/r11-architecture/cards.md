# r11-architecture: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## avnur-2000-eddies

```yaml
title: "Eddies: Continuously Adaptive Query Processing"
authors: Ron Avnur, Joseph M. Hellerstein
year: 2000
venue: SIGMOD 2000, pp. 261–272
doi: 10.1145/342009.335420
record: Crossref 10.1145/342009.335420
fulltext: owner download (2026-11-30); https://dsf.berkeley.edu/papers/sigmod00-eddy.pdf
local: /home/tux/graphlab/papers/r11-architecture/2000-avnur-eddies.pdf sha256:c0277ee9428fd0f3bb3a49b08e20450c99c21043fb78c1a2e15d8403ad998a19
read: full
read_parts: [§1–§6, Figs. 1–13, Table 1]
cites: []
cited_by: [raman-2004-pop, markl-2004-pop]
retrieved: 2026-11-30
area: r11-architecture
```

**Problem and contract.** Reorder the pipelined operators of one query while it runs,
because costs, selectivities and input rates change during the run (wide-area sources,
correlated predicates, disk zones). The goal is adaptivity, not best-case speed: "we
favor adaptivity over best-case performance" (§2).

**How it works.**
- *Moments of symmetry* (§2.1): points where an operator can swap its inputs without
  changing its state (the end of an inner loop in a nested-loops join; every tuple in a
  pipelined hash join). *Synchronization barriers*: points where one input waits for the
  other. Eddies choose join algorithms with frequent symmetry and few barriers (ripple
  joins); hybrid hash join (blocking) and merge join are excluded (§2.2.3).
- An eddy is an n-ary tuple router between the inputs and the operators. Each tuple carries
  Ready and Done bits; ordering constraints are kept by the Ready bits (§3.2).
- Routing (§4): back-pressure of fixed-size queues alone captures cost but not
  selectivity; a lottery (one ticket per tuple given, one taken back per tuple returned)
  captures both; a window scheme (banked and escrow tickets) forgets old history.

**Results, with their conditions.** One Sun Ultra-1, 160 MB RAM, synthetic tables of
10,000–80,000 tuples, artificial spin-loop costs.
- Static costs and selectivities: the lottery eddy "nearly" matches the best static order
  (Figs. 4, 5, 7, 8); the naive eddy lands between best and worst on selectivity (Fig. 5).
- Changing costs: the windowed eddy beats both static plans (Figs. 10, 11).
- Failure, stated by the authors: with a delayed input the eddy routes most tuples to the
  wrong join and fills its hash table (Figs. 12, 13); "our eddy … does not adapt to
  initial delays … as well as it could".
- The routing is randomized (lottery): two runs can route the same tuple differently.

**Limits.** Single site, in memory, no spill. The pre-optimizer still fixes the spanning
tree and join algorithms. POP's authors note that eddies pay "a big overhead in steady
state" and route greedily per row without the overall cost (`markl-2004-pop` §1.2).

**Takeaways for Everygraph.**
- Rejection for kernels stands, now on the full text: the order of work is chosen per
  tuple by a lottery, which is the opposite of a fixed order of arithmetic (D14).
- The useful idea is the vocabulary. Adapt only at a *moment of symmetry*, where the state
  allows a change without rework. In Everygraph these are pass and phase boundaries: the
  per-node arrays are complete and no reader holds a window. This is the same rule as
  T12 ("only at pass and phase boundaries") and POP's lazy checks at materialization
  points (`markl-2004-pop` §3.1).
- The failure with a delayed input is a warning for any learned routing: a rule that
  learns from recent rates can lock in a bad choice when the rates are transient. Kohn's
  rule extrapolates from a whole measured pass, which is a longer window.

**Safe claims and do-not-claim.** Safe: "Eddies reorder operators per tuple at moments
of symmetry, with a lottery; they matched the best static order in static tests and lost
with a delayed input (Avnur and Hellerstein 2000, Figs. 4–13)." Do not claim any speed-up
outside the synthetic single-site tests.

**Citation leads.** Ripple joins (Haas, Hellerstein 1999); Kabra–DeWitt mid-query
re-optimization (SIGMOD 1998); Query Scrambling; Rdb competition (Antoshenkov 1996);
`markl-2004-pop` (read).

**Decision proposed.** reject for kernels; adopt the "moment of symmetry" wording for
T12's boundaries.

## babcock-2005-robust

```yaml
title: "Towards a Robust Query Optimizer: A Principled and Practical Approach"
authors: Brian Babcock, Surajit Chaudhuri
year: 2005
venue: SIGMOD 2005, pp. 119–130
doi: 10.1145/1066157.1066172
record: Crossref 10.1145/1066157.1066172
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/2005-babcock-robust.pdf sha256:297863ee356289b1aac17103cfe7b7c937a38a94db87eca5842444e6f7878468
read: full
read_parts: [§1–§7, Figs. 1–12]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

**Problem and contract.** Optimizers treat estimates as exact. Choose plans with the
uncertainty in view, and let the user choose between speed on average and predictability.

**How it works.**
- Selectivity is a probability distribution, from a precomputed uniform sample (500 tuples,
  join synopses) and Bayes' rule with Jeffreys' prior: k of n matches gives
  Beta(k + ½, n − k + ½) (§3.3).
- A **confidence threshold** T: each plan is costed at the T-th percentile of its cost
  distribution (§3.1). If cost grows monotonically with selectivity, this equals the cost
  at the T-th percentile of the selectivity, so the optimizer runs once with one changed
  input; plan search and costing are untouched (§3.1.1).
- High T prefers plans whose cost depends little on the unknown (a scan over an index
  intersection).

**Results, with their conditions.** Analysis (§5) and SQL Server with the estimator
replaced; TPC-H SF 1 (one table, three-way join with a correlated column) and a synthetic
star schema, 10 M fact rows; results averaged over 12–20 samples.
- Higher T always lowered the standard deviation of query time (Figs. 6, 9b, 10b, 11).
- The lowest *mean* time was at T = 80%, not 50% (Fig. 6, Fig. 9b); 50–80% best on the
  star join (§6.2.3).
- The histogram optimizer always chose the risky plan and was worse in mean and spread.
- With a 50-tuple sample the method always chose the safe plan: uncertainty itself steers
  away from plans good only in a narrow range (§6.2.4).
- Optimization time +30–40% in the prototype (§6.1).

**Limits.** Selectivity only; foreign-key joins; needs monotone cost; one benchmark family.

**Takeaways for Everygraph** (T17). Our uncertain inputs are the drive's effective rate
and the compute per entry; our costs are monotone in both. Babcock's result gives T17 a
cheap form: cost each candidate plan at a pessimistic percentile of the calibrated rate
(for example the 80th percentile of the measured read-time spread), instead of adding a
separate sensitivity tie-break. The planner code stays one costing pass with one changed
input.
- Where: `planner/cost.rs` inputs; the `explain` output names the percentile.
- Cost: a calibration that records spread, not only a mean (E3 can record it).
- Risk: with too few calibration samples the rule always picks the streamed plan (their
  50-tuple case); state the sample count in the plan.
- Test: E3 runs at the 50th and 80th percentile rates; compare mean and spread of time
  over the lab graphs.

**Safe claims and do-not-claim.** Safe: "under monotone cost, ranking plans by a cost
percentile only needs the parameter at that percentile (§3.1.1)"; "T = 80% gave the
lowest mean on their queries". Do not claim 80% is a general best.

**Citation leads.** Chu, Halpern, Gehrke 2002 (least expected cost); Acharya et al. 1999
(join synopses).

**Decision proposed.** experiment, folded into T17 and E3.

## beamer-2015-gail

```yaml
title: "GAIL: The Graph Algorithm Iron Law"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: IA^3 2015 (5th Workshop on Irregular Applications: Architectures and Algorithms), pp. 1–4
doi: 10.1145/2833179.2833187
record: Crossref 10.1145/2833179.2833187
fulltext: http://www.scottbeamer.net/pubs/beamer-iaaa2015.pdf (author's copy, accepted version)
local: /home/tux/graphlab/papers/found/10_1145_2833179_2833187.pdf sha256:abc1bda7b95907f620f9edd3d7219a2564b04861f63774e14ee6e8fffdcf6a9c
read: full
read_parts: [§1–§5, Table 2, Fig. 1, FAQ]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [beamer-2016-thesis]
```

Obtained by the owner's download pass (found.tsv). Was in missing.md (low priority).

**Problem and contract.** A way to explain graph kernel time, not to predict it.

**How it works.** time/kernel = edges/kernel × memory requests/edge × seconds/memory
request (§2). Count traversed edges, not vertices; count prefetches as requests; the last
term is inverse bandwidth, not latency. "The memory bottleneck is due to memory latency
much more often than it is due to memory bandwidth", because a modest hit rate leaves too
few misses in flight (§2).

**Results, with their conditions.** GAP BFS on kron (128 M vertices), 16 cores, 2-socket
Ivy Bridge (Table 2): the bitmap version is 1.75× faster with the same edges and fewer
requests per edge (0.243 against 0.780); direction-optimizing traverses 23× fewer edges
but is only 5.3× faster, because requests per edge rise to 1.140. Strong scaling (Fig. 1):
road slows down past one socket as requests per edge rise.

**Limits.** Explanatory; needs hardware counters; four pages, three graphs, one kernel.
The FAQ says that for semi-external implementations "counting blocks read from storage
could be more useful" as the middle term.

**Takeaways for Everygraph.**
- `cost.rs` charges time per entry as one constant from orkut. GAIL shows the middle term
  (requests per edge) changes with locality, so a constant per entry is the wrong shape
  across graphs. This is the cause offered for the 6.3× miss on Friendster (state larger
  than the last-level cache; synthesis § 2.3).
- For the streamed regime the middle term becomes bytes read per entry, which the planner
  already knows exactly. So the model has two well-measured terms (work, bytes) and one
  rate to calibrate per machine and state size (E3).
- Where: `planner/cost.rs`. Cost: a recalibration, not new code. Test: E3.

**Safe claims and do-not-claim.** Safe: "GAIL factors time into work, memory requests per
edge and time per request." Do not claim GAIL predicts time, or that it gives our
constants.

**Citation leads.** "Locality exists in graph processing" (IISWC 2015; covered by the
thesis Ch. 5); GAP benchmark suite.

**Decision proposed.** adopt as the shape of the recalibrated time model (with E3).

## beamer-2016-thesis

```yaml
title: Understanding and Improving Graph Algorithm Performance (PhD thesis; includes GAIL, the Graph Algorithm Iron Law)
authors: Scott Beamer
year: 2016
venue: UC Berkeley, Technical Report UCB/EECS-2016-153 (GAIL first published at IA3 2015, doi 10.1145/2833179.2833187)
doi: 10.1145/2833179.2833187 (the GAIL workshop paper; not open, Unpaywall is_oa false)
record: Crossref 10.1145/2833179.2833187
fulltext: https://www2.eecs.berkeley.edu/Pubs/TechRpts/2016/EECS-2016-153.pdf
local: /home/tux/graphlab/papers/r11-architecture/2016-beamer-thesis.pdf sha256:e33cdf14ed979286269a33f63ada9dd572a0e5b80432774017723c6ece98b3fd
read: partial
read_parts: [Ch. 1 overview, Ch. 6 §6.1–6.2 (GAIL definition), list of figures of Ch. 5–6]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

**Problem and contract.** Why graph kernels run as fast as they do on a real server, and
a simple model that attributes the time.

**How it works.** GAIL factors kernel time into three measured terms (§6.2):
time = traversed edges × memory requests per traversed edge × seconds per memory request.
The first term is the algorithm's work; the second is cache effectiveness (DRAM requests,
prefetches included); the third is the inverse of the memory bandwidth used. Chapter 5's
characterization finds graph kernels usually latency-bound, not bandwidth-bound: the
cache hit rate, which depends on the graph and the kernel, sets the second term.

**Results, with their conditions.** Case studies on an Ivy Bridge server (Ch. 6) show the
middle term changing with the graph and the implementation; the figures were not read in
detail.

**Limits.** Needs hardware counters to measure the middle term. Not a predictive model by
itself: it explains a run after the fact.

**Takeaways for Everygraph.**
- Our time model (`planner/cost.rs:537-570`) uses one constant per entry per kernel,
  measured on orkut only (`cost.rs:34-42`). It hides GAIL's middle term, which grows when
  the per-node state stops fitting the last-level cache. On Friendster the in-heap
  PageRank costs about 0.96 ns per entry per iteration (34.67 s, 10 iterations,
  3.61 × 10^9 entries, f32, 16 threads; `bench/results/semi-external/
  20261127T002845Z-2510b9c16c0a.jsonl`, `pr-ram`), while the model's constant is
  0.126 ns (`cost.rs:48`, orkut, f64). The official orkut run gives 0.097 ns
  (0.452 s, 20 iterations, f64, mmap, 16 threads; `9f0476a5d069:bench/results/edge-map/
  20261127T000435Z-2510b9c16c0a.jsonl`, `planner-kernels/kernel=pr64/source=mmap/t16`).
  So the per-entry cost differs by about 8–10× between the two graphs (different
  precision too: f32 against f64; arithmetic on official result files).
- An explainable cost model for the planner should carry GAIL's shape: work (entries per
  pass × passes) × a cost per entry chosen by the ratio of the random-access state to the
  cache, calibrated on at least two graphs on either side of the cache size.
- Cheapest test: the existing `planner-kernels` benchmark on orkut, twitter-sym and
  Friendster; fit the per-entry cost against state bytes ÷ L3 bytes.

**Safe claims and do-not-claim.** Safe: "GAIL factors graph-kernel time into edges,
memory requests per edge and seconds per request." Do not claim GAIL predicts time before
a run.

**Citation leads.** Beamer, Asanović, Patterson, "Locality exists in graph processing:
workload characterization on an Ivy Bridge server", IISWC 2015 (Ch. 5 of the thesis);
GAP Benchmark Suite (r2-kernels).

**Decision proposed.** adopt GAIL's factorization as the shape of the time model;
experiment E3 calibrates it.

## behm-2022-photon

```yaml
title: Photon: A Fast Query Engine for Lakehouse Systems
authors: Alexander Behm, Shoumik Palkar, Utkarsh Agarwal, et al. (23 authors)
year: 2022
venue: SIGMOD 2022
doi: 10.1145/3514221.3526054
record: Semantic Scholar 7c902c4fd3d09a988d3a85917dd1c03a7e45338f
fulltext: https://people.eecs.berkeley.edu/~matei/papers/2022/sigmod_photon.pdf
local: /home/tux/graphlab/papers/r11-architecture/2022-behm-photon.pdf sha256:0d1c5a77986ede93eee5cfbac03bff0ef5984e4b28ad77988cae4595ffff8468
read: partial
read_parts: [§2.2, §4.6, §5.3, §5.5]
cites: []
cited_by: [xue-2024-aqe]
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area.

**Memory (§5.3).** Reservations are separate from allocations. A reservation may force any
consumer to spill; to free N bytes the policy sorts consumers by memory held, ascending,
and spills the first that holds at least N. Each batch has a reservation phase, where
spilling may happen, then an allocation phase, where it may not.

**Adaptivity (§4.6, §5.5).** Kernel variants chosen per batch by data properties (no
nulls, ASCII); Photon exports statistics for Spark's stage-boundary re-planning.

**Takeaways for Everygraph.** Reserve at the start of a pass, allocate freely inside it:
no holder shrinks inside a pass, which keeps reclaim simple and away from the arithmetic.
The victim rule (the smallest holder that frees enough) is a cheap, explainable rule for
reclaim. **Safe claims and do-not-claim.** Do not claim Photon introduced AQE.
**Decision proposed.** adopt reserve-then-allocate per pass; monitor the rest.

## belady-1966-min

```yaml
title: A Study of Replacement Algorithms for a Virtual-Storage Computer
authors: L. A. Belady
year: 1966
venue: IBM Systems Journal 5(2):78–101
doi: 10.1147/sj.52.0078
record: Crossref 10.1147/sj.52.0078
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/1966-belady-replacement.pdf sha256:10d63d2e833fd454ae8518c7b0c6cf60cb418b22e274521558f772b7f520ca1e
read: full
read_parts: [all 24 pages of the scan as text: probabilistic model (pp. 81–83), Class 1–3 algorithms (pp. 83–86), MIN and its special version (pp. 86–89), simulation (pp. 89–100), summary, appendix; the text layer of some figure pages is garbled, so figure values are not quoted]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [switakowski-2012-pbm]
```

**Problem and contract.** Which block to push out of memory when a new block must be
pulled in, for one program in a paged ("virtual-storage") machine with c blocks of memory
and s blocks of program. Cost = the number of pulls (misses); a special version also
counts pushes of changed blocks (write-backs).

**How it works.**
- Three classes of online rules (p. 81): Class 1 uses no history (RAND, FIFO); Class 2
  uses recent use (bits P "referenced" and A "changed": S-3, AR-1, T, ML; LT is LRU);
  Class 3 also keeps history of blocks outside memory (the Atlas rule).
- **MIN** (pp. 86–89) is offline: it needs the whole reference string from a pre-run. It
  delays each push decision until enough later references single out the block to
  push: a block referenced again before the next pull is "disqualified"; when c − 1 blocks
  are disqualified, the remaining one is the right victim. The steps use three registers
  (current, complete, temporary) and one index per block. Output: the minimum number of
  pulls k (k − c pushes for s > c) and, if wanted, the sequence of pushes.
- A special MIN marks changed blocks as active and minimizes pulls plus pushes; it can
  need slightly more pulls than plain MIN (p. 89).
- **Efficiency** of a rule = MIN pulls / the rule's pulls, so 0 < efficiency ≤ 1 (p. 89).

**Results, with their conditions.** IBM 7094 programs (8 sample programs, appendix)
traced by an interpreter (SIM). "In most cases, the simulated algorithms generated only
two to three times as many replacements as the theoretical minimum" (summary, p. 100).
Replacements fall steeply as blocks get smaller (about u/c^k with 1.5 < k < 2.5 across
half a dozen programs, p. 94), but drum latency and table size limit small blocks.
"Too much reliance on cumulative information actually resulted in lower efficiency"
(p. 100). The probabilistic model (random references) gives RAND's efficiency as a
function of s/c (Fig. 3).

**Limits.** One program at a time; 1960s programs; the paper does not state MIN in the
"evict the block used farthest in the future" form that later texts use, and it does not
analyse cyclic scans.

**Takeaways for Everygraph.** A pass over the adjacency in node order is fully known in
advance, so MIN is computable for it. The earlier helper's simulation (100 pages with 40
cached, 1,000 with 400; 4 and 11 passes) gave the same hits per pass after the first for
MIN, MRU, a pinned set and LRU with alternating direction (the cache size, when misses
bypass the cache), and 0 for forward LRU. That is our derivation, not Belady's text; the
script was not kept. Arithmetic check: for a pinned set of C bytes out of D, a pass reads
D − C; MRU on a cyclic string keeps C − 1 or C pages for the same reason. The full read
adds one point: Belady's special MIN counts write-backs too. Our streamed passes are
read-only, so plain MIN (pulls only) is the right bound for O1; if a holder ever spills
dirty state, the bound must count pushes as well.

**Safe claims and do-not-claim.** Safe: "MIN is optimal for the number of pulls given the
future reference string (Belady 1966, pp. 86–89)"; "heuristic rules made two to three
times the minimum number of replacements on Belady's programs". Do not claim that Belady
states the cyclic-scan result, or the "farthest next use" wording.

**Citation leads.** Mattson, Gecsei, Slutz, Traiger 1970 (stack algorithms, doi
10.1147/sj.92.0078, not fetched).

**Decision proposed.** adopt as the bound the cost model and its tests use (unchanged).

## borovica-2015-smoothscan

```yaml
title: "Smooth Scan: Statistics-Oblivious Access Paths"
authors: Renata Borovica-Gajic, Stratos Idreos, Anastasia Ailamaki, Marcin Zukowski, Campbell Fraser
year: 2015
venue: ICDE 2015, pp. 315–326 (extended: VLDB Journal 2018, 10.1007/s00778-018-0507-8)
doi: 10.1109/ICDE.2015.7113294
record: Crossref 10.1109/icde.2015.7113294
fulltext: https://infoscience.epfl.ch/bitstreams/224605bc-f886-4f08-8f84-e7139f039d5d/download (EPFL repository)
local: /home/tux/graphlab/papers/r11-architecture/2015-borovica-smoothscan.pdf sha256:4d449d5aae1fa9398e05a1ef5d4b951d8405f178cdc63095b65fe72945e58494
read: partial
read_parts: [abstract, §I–§III (Switch Scan, Smooth Scan modes and morphing policies), §VIII conclusion; the evaluation was scanned for its claims, its figures not read]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Found via the coordinator's citation graph (score 18).

**Problem and contract.** An access path that never makes a binary index-or-scan choice,
so that one more qualifying tuple never causes a large step in time.

**How it works.** Three modes (§III-A): read every tuple of each fetched page; then
"flatten" random reads by also reading adjacent pages; then double the prefetch region
each time the local selectivity exceeds the global one (§III-B). It names the problem
plainly: a Switch Scan that changes strategy at a threshold bounds the worst case but
"even a single extra result tuple can bring a drastically different performance result";
"We refer to the effect of a sudden increase in execution time as a performance cliff".

**Results, with their conditions.** Implemented in PostgreSQL; synthetic and TPC-H.
Motivation (Fig. 1): in a commercial DBMS, tuning changed one access path in TPC-H Q12
and took it from a minute to 11 hours. "Near-optimal performance throughout the entire
range of possible selectivities" (conclusion). Evaluation figures not read here.

**Limits.** Disk-era access paths; selectivity is the only uncertain input.

**Takeaways for Everygraph.**
- Supporting evidence for the shape of O1: a threshold switch between two physical
  strategies is a cliff by construction; a strategy that morphs with a continuous
  parameter is not. Our in-memory/streamed switch at `mod.rs:507-515` is a Switch Scan
  over the budget axis.
- A possible use for frontier kernels in the streamed regime (cliff C12): read the lists
  of a sparse frontier by random reads, and widen to sequential runs as the frontier
  grows, as Smooth Scan's flattening does. This is r1-ooc's question; recorded here as a
  lead.

**Safe claims and do-not-claim.** Safe: "Smooth Scan replaces the index-or-scan switch by
gradual morphing to avoid performance cliffs." Do not quote its speed-ups: the evaluation
was not read.

**Citation leads.** VLDB Journal 2018 version; "Access path selection in main-memory
optimized data systems: should I scan or should I probe?" (SIGMOD 2017).

**Decision proposed.** monitor (supports O1's shape; the frontier idea goes to r1-ooc).

## chou-1985-dbmin

```yaml
title: An Evaluation of Buffer Management Strategies for Relational Database Systems
authors: Hong-Tai Chou, David J. DeWitt
year: 1985
venue: VLDB 1985, pp. 127–141 (journal version Algorithmica 1(1–4), 1986)
doi: none for VLDB; journal 10.1007/BF01840450
record: Crossref 10.1007/bf01840450 (journal version)
fulltext: https://www.vldb.org/conf/1985/P127.PDF
local: /home/tux/graphlab/papers/r11-architecture/1985-chou-dbmin.pdf sha256:d61053c8cc979b7aa95b30817b6cab1deb96479395d4def0774c0a9b254eed04
read: full
read_parts: [§1–§5 in the OCR text; the figures of §4 (throughput curves) are not legible in the scan and were not used]
retrieved: 2026-11-30
area: r11-architecture
cites: [sacco-1982-hotset]
cited_by: [oneil-1993-lruk, zukowski-2007-cscans]
```

First read by a helper agent of this area. Read in full by the area on 2026-11-30
(continuation round) from the OCR text: §4 (simulation, six algorithms, load control) and
§5 added. The "looping sequential … MRU" statement is at lines 822–829 and 1014 of
`txt/1985-chou-dbmin.txt`.

**Problem and contract.** How to split one buffer pool among concurrent queries whose
access patterns are known from their plans.

**How it works.** The query locality set model splits each query's references into simple
patterns per file: straight, clustered, looping sequential, random. DBMIN gives each
file instance a locality set with a size and a local policy. For looping sequential
access: "The entire file that is being repeatedly scanned should be kept in memory if
possible. If the file is too large to fit in memory, an MRU replacement algorithm should
be used." A load controller admits a query only when the sum of its locality sets fits.

**Results, with their conditions.** Multi-user simulation of 1985: DBMIN 7–13% more
throughput than the hot-set algorithm; RAND, FIFO and CLOCK thrashed without load
control. No hit-against-memory curve for one looping scan was read.

§4.3 adds load control to the simple algorithms: with it, every simple algorithm beat the
working-set algorithm and came close to the hot set algorithm. The authors warn against
reading this literally: a feedback load controller "can only respond after an undesirable
condition has been detected", reacts badly to many small queries, and costs run-time
sampling, where DBMIN's controller is predictive (§4.3).

**Limits.** Small simulated relations; MRU argued from earlier work, not measured on one
long cyclic scan; locality-set sizes fixed in advance.

**Takeaways for Everygraph.** The planner already is a DBMIN-like admission controller:
each operation declares its state and readers, and the plan is refused when they do not
fit. The missing part is the policy for the looping-sequential adjacency when it does
not fit: MRU in an owned buffer, which hits as much as a pinned prefix
(`belady-1966-min` card's arithmetic). Where: a resident-prefix source (synthesis, design note 1).

**Safe claims and do-not-claim.** Safe: "QLSM/DBMIN recommends keeping a looping-
sequential file resident when possible and MRU otherwise." Do not claim that the paper
measured hits against buffer size for one looping scan.

**Citation leads.** Thorington and Irwin 1972 (MRU for cyclic references, not traced);
Sacco and Schkolnick, TODS 1986 (missing.md).

The full read adds one argument for planning the division before the run: predictive
admission from declared locality sets avoids the lag and the oscillation of a feedback
controller (§4.3). This matches T4's rule 4 (divide at plan time from the index).

**Decision proposed.** adopt as the model of the planner's memory allocation: a declared
locality set per holder, with admission control on their sum.

## dageville-2002-oracle

```yaml
title: SQL Memory Management in Oracle9i
authors: Benoît Dageville, Mohamed Zaït
year: 2002
venue: VLDB 2002, pp. 962–973
doi: 10.1016/B978-155860869-6/50095-0
record: Semantic Scholar 357f10dce47c812d5c16a0e517b1ee85c5a05c80
fulltext: https://www.vldb.org/conf/2002/S29P03.pdf
local: /home/tux/graphlab/papers/r11-architecture/2002-dageville-oracle9i-sql-memory.pdf sha256:74b7af8be50413518856210cb7b65fa44910301183da8c0f3c50ca6e4b1a572f
read: full
read_parts: [§1–§7, Figs. 1, 2, 5–13, Eqs. 1–2]
cites: [pang-1993-sort]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. The coordinator of the area checked the one-pass and cache thresholds (§1–2)
and the 5% cap in the text copy.

**Problem and contract.** The administrator sets one global target for the memory of all
sort and hash work areas. The system sizes every work area so that the total stays near
the target, for a workload that is unknown and changes.

**How it works.**
- Each work area publishes a profile: minimum, one-pass and cache (fully in memory)
  sizes, and its degree of parallelism.
- A daemon recomputes, every 3 s, a bound B: the largest value whose expected sizes,
  summed over all profiles, stay within the target (§4.2.2, Eq. 1).
- Expected size (§4.2.1): never below the minimum, never above the cache size, otherwise
  B; but a sort gets only its one-pass size between one-pass and cache, because a sort
  gains nothing there. Times the degree of parallelism; capped at 5% of the target
  (serial) or 30% (parallel).
- When usage drifts more than ±10% from the target, a running query recomputes the
  bound itself (§4.3). Operators adapt their memory while they run (§4.4).
- An advisor replays the workload history at fractions and multiples of the target and
  shows the administrator a curve of "cache hit %" against target (§5, Fig. 9).

**Results, with their conditions.**
- Figs. 1–2: a sort's time is flat from one-pass to cache, then drops at the cache point:
  a cliff by design. A hash join's time falls in steps between one-pass and cache, one
  step per partition kept in memory.
- Figs. 10–11 (SUN E4000, 2 GB RAM, TPC-H 30 GB, a Q9 variant at parallelism 10): with
  one user, manual 5 MB work areas 51 min, manual 15 MB 26 min, automatic (1.5 GB target)
  11 min; manual 15 MB pages from 6 users; automatic stays on target.
- Fig. 13 (10 hours, 10 GB target): allocation never exceeds the target by more than
  5.5%.
- Fig. 9: a knee near 500 MB; at 3 GB, one more GB adds about 2 points of hit rate.

**Limits.** The study is "not comprehensive" (the authors). The bound algorithm is not
given in detail. Multi-user setting.

**Takeaways for Everygraph.**
- The profile (minimum, partial, full, and the benefit curve between) is the declaration
  § 2.5 of the synthesis asks of each holder. Rule 3 generalizes: give no memory where a
  holder's curve is flat; give it to a holder whose curve slopes.
- The advisor curve is the explainable plan: evaluate the closed-form model at several
  budgets and print time against budget, so the user sees the next cliff.
- Figs. 1–2 name the cause of cliffs: an operator with a flat middle. The cure is an
  operator whose curve slopes, as a resident fraction does (O1).
- Test: E1 and E2 of the synthesis.

**Safe claims and do-not-claim.** Safe: "Oracle9i sizes work areas from one global target,
with a bound recomputed periodically and per-operator minimum, one-pass and cache
thresholds; it showed administrators a curve of hit rate against target." Do not claim the
bound algorithm is published or that adaptation overheads were measured.

**Citation leads.** Oracle 11g automatic memory management; SQL Server memory grants and
grant feedback.

**Decision proposed.** adopt the holder profiles, the division rule and the advisor curve.

## datafusion-2026-extension-traits

```yaml
title: Apache DataFusion crate layout, UDF traits and function registry
authors: Apache DataFusion contributors
year: 2026
venue: software
code: https://github.com/apache/datafusion @ b95ddfbbbd5857a980ff0cc7b0ef335d7dd1cdcb (Apache-2.0)
record: https://github.com/apache/datafusion @ b95ddfbb; paper Crossref doi:10.1145/3626246.3653368 (SIGMOD Companion 2024)
read: code
read_parts: [datafusion/expr/src/udf.rs:169-382, 499-861, expr/src/udaf.rs:451, expr/src/udwf.rs:302-324, expr/src/registry.rs:27-61, physical-plan/src/execution_plan.rs:89-260, 427-440, 688-780, 1510-1523, session/src/physical_optimizer.rs:118-145, session/src/table.rs:42-57, 180, 341-355, core/src/execution/session_state.rs:1192, 1348-1375, 1437-1580, functions/src/macros.rs:43-124, functions/src/lib.rs:150-177, functions-nested/src/lib.rs:32, 87, 175, 220, ffi/src (file list)]
retrieved: 2026-11-30
area: r11-architecture
cites: [datafusion-2026-memorypool]
cited_by: []
```

Read by a helper agent of this area; the coordinator of the area checked commit
`cf1c43a95` with `git show --stat` (4 files: 174 + 3 + 165 + 33 lines, as stated).

**Problem and contract.** A scalar function implements `ScalarUDFImpl`: `name`,
`signature`, `return_type`, `invoke_with_args` are required; about 15 more methods have
defaults (`udf.rs:522-861`). Operators implement `ExecutionPlan` (`execution_plan.rs:
89-147, 260, 427, 688`); sources implement `TableProvider`; planner rules implement
`PhysicalOptimizerRule`.

**How it works.**
- The workspace is cut by layer: traits in `expr` and `expr-common`; implementations in
  `functions`, `functions-aggregate`, `functions-nested`, `functions-window`,
  `functions-table`; planning and execution in `physical-plan`, `physical-optimizer`,
  `optimizer`, `session`; `core` puts them together; `ffi` mirrors the traits over a C
  ABI. Traits sit below the implementations; the session above collects them.
- Registry: each implementation crate exports a `functions()` list;
  `all_default_functions()` chains them (`functions/src/lib.rs:153-163`), and
  `register_all` inserts them into a `FunctionRegistry` (`registry.rs:27-61`). A macro
  makes a lazily created singleton per function (`macros.rs:101-119`). No link-time
  registration.
- Plan properties the optimizer reads: partitioning, ordering, boundedness, emission and
  scheduling type (`execution_plan.rs:1510-1523`).
- Memory is not declared ahead of time; operators reserve at run time
  (datafusion-2026-memorypool).
- User documentation is a proc-macro attribute from which the SQL reference is generated.

**Results, with their conditions.** About 204 trait implementations in the function
crates (grep; may include tests). Commit `cf1c43a95` (`array_avg`): implementation 174
lines in 1 file, registration 3 lines in `lib.rs`, tests 165, docs 33 (generated),
bindings 0. Commit `67947b6b9` (an aggregate): 125, 3, 57, 24.

**Limits.** A UDF declares neither memory nor cost. The Rust traits are not a stable ABI;
only `ffi` aims at one. The traits are wide (about 20 methods).

**Takeaways for Everygraph.**
- The layering Everygraph lacks: an operation trait in a low crate; kernels and community
  each export a list of their operations; a crate above both collects them and owns the
  planner and dispatch. This removes the "kernels cannot dispatch Leiden" inversion
  (`engine.txt` Q9). Cost: one trait and a mechanical migration of the match arms.
  Licence: Apache-2.0, ideas only.
- Explicit per-crate lists cost one line per operation and need no linker tricks (which
  also keeps wasm simple).
- Few required methods, the rest defaulted; but the memory estimate must be required.
- Cheapest falsifiable test: move PageRank and Leiden to the trait; CLI and Python list
  both from the registry with no per-operation code.

**Safe claims and do-not-claim.** Safe: "DataFusion's registry is explicit per-crate lists
collected by the session; a new built-in function cost 3 wiring lines (cf1c43a95)." Do not
claim that DataFusion UDFs declare memory or that its Rust traits are a stable ABI.

**Citation leads.** Lamb et al., SIGMOD Companion 2024 (doi:10.1145/3626246.3653368); the
`datafusion-ffi` crate; Comet and Ballista as downstream extension users.

**Decision proposed.** adopt the layering and the explicit per-crate lists.

## datafusion-2026-memorypool

```yaml
title: DataFusion MemoryPool, MemoryReservation and spill on refusal
authors: Apache DataFusion contributors
year: 2026
venue: software
code: https://github.com/apache/datafusion @ b95ddfbbbd5857a980ff0cc7b0ef335d7dd1cdcb (Apache-2.0)
record: https://github.com/apache/datafusion @ b95ddfbbbd5857a980ff0cc7b0ef335d7dd1cdcb
read: code
read_parts: [datafusion/execution/src/memory_pool/mod.rs:1-560, pool.rs:1-275, 400-420, 583-628, drift.rs:1-40, execution/src/runtime_env.rs:417-423, physical-plan/src/sorts/sort.rs:593-618, 1208-1267, physical-plan/src/aggregates/single_stream.rs:330-372, 430-450, partial_reduce_stream.rs:205-255]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Read by a helper agent of this area.

**Problem and contract.** Operators that buffer data register a `MemoryConsumer` and grow
a `MemoryReservation`. When `try_grow` fails, the operator "must either first free memory
(e.g. by spilling to local disk) and try again, or error" (`mod.rs:70-72`). Streaming
batches are not tracked; the docs advise about 10% headroom (`mod.rs:44-62`).

**How it works.**
- `MemoryPool`: register, unregister, infallible `grow`, `shrink`, fallible `try_grow`
  (`mod.rs:182-222`). No callbacks: a pool cannot ask a holder to give memory back.
- `GreedyMemoryPool`: one atomic counter, first come first served (`pool.rs:64-117`).
  `FairSpillPool`: each spillable reservation may hold at most
  `(pool − unspillable) / spillers` (`pool.rs:223-268`); its docs say it "will cause spills
  even when there was sufficient memory" (`:131-135`).
- Default with a limit: `TrackConsumersPool(GreedyMemoryPool(limit × fraction))`
  (`runtime_env.rs:417-423`).
- The refused operator degrades itself: `ExternalSorter` spills all buffered batches and
  retries once (`sort.rs:1225-1253`); single-stage aggregation spills the whole table
  (`single_stream.rs:342-367`); partial aggregation emits early (`partial_reduce_stream.rs:
  211-255`).
- All decisions at run time.

**Results, with their conditions.** None found.

**Limits.** No reclaim from holders that are not asking. Spill points depend on
scheduling order. Accounting is voluntary (`drift.rs:7-11`). mod.rs and pool.rs are
1,764 lines with tests.

**Takeaways for Everygraph.** DataFusion's model is our model: a ledger with try-reserve
and no callbacks, where the requester degrades itself. It confirms that this model alone
gives step-wise behaviour. `FairSpillPool`'s equal share is the simplest fraction rule;
a cost model that chooses each holder's fraction is better for us because our holders
are few and known at plan time.

**Safe claims and do-not-claim.**
- Safe: "DataFusion's pools only refuse; the refused operator spills or errors; no pool
  asks a holder to release memory (code @ b95ddfb)."
- Do not claim that `FairSpillPool` guarantees fair shares, or that the default pool is
  fair (it is greedy).

**Citation leads.** Lamb et al., "Apache Arrow DataFusion: a fast, embeddable, modular
analytic query engine", SIGMOD Companion 2024 (extension architecture: see the card of
the extension helper). DataFusion issue #25650 (untracked memory).

**Decision proposed.** reject as a design to copy (it is today's step-wise model).
monitor issue #25650.

## davison-1994-mcrhj

```yaml
title: Memory-Contention Responsive Hash Joins
authors: Diane L. Davison, Goetz Graefe
year: 1994
venue: VLDB 1994, pp. 379–390
doi: none
record: Semantic Scholar 2b9ade12f758aae5bc76270c392659624ab42005
fulltext: https://www.vldb.org/conf/1994/P379.PDF
local: /home/tux/graphlab/papers/r11-architecture/1994-davison-memory-contention-hashjoin.pdf sha256:d3fdda4aa50257cba4ceeb8dbca24efd8d68988187f91505385f0ddb358f4be1
read: partial
read_parts: [abstract, §1, §3, §5 summaries, §5.3, start of §6]
cites: [pang-1993-pphj, pang-1993-sort]
cited_by: [zhang-1997-mergesort]
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area.

**Problem and result.** Hash joins under changing memory should cut I/O time, not only
I/O volume. The join varies its I/O unit with the memory available, keeping
partition-level spilling and restoring. Simulation: better than fixed I/O units at medium
to high contention; the main rule is "avoid very small cluster sizes" (§5.3).

**Takeaways for Everygraph.** When the budget shrinks, two knobs compete: the stream window
and the resident fraction. Shrink the resident fraction first and keep the window above a
measured floor (cliff C11). Test: read throughput against window size on the lab drive;
never plan a window below the knee.

**Safe claims and do-not-claim.** Simulated; no real-system gains.

**Citation leads.** Davison and Graefe, SIGMOD 1995, the resource broker (missing.md).

**Decision proposed.** experiment (cheap): a window floor from a measured curve.

## davison-1995-brokering

```yaml
title: Dynamic Resource Brokering for Multi-User Query Execution
authors: Diane L. Davison, Goetz Graefe
year: 1995
venue: SIGMOD 1995, pp. 281–292
doi: 10.1145/223784.223845
record: Crossref 10.1145/223784.223845
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/1995-davison-brokering.pdf sha256:96f01e8f3a766155ba2be15c0b340632490e8e9451ae2c3975b8496f16ef7c85
read: full
read_parts: [§1–§7, Figs. 2–9, Tables 1–3; the cost function T(M) is in the thesis [Dav95], not in the paper]
retrieved: 2026-11-30
area: r11-architecture
cites: [davison-1994-mcrhj]
cited_by: []
```

**Problem and contract.** Many hash-join queries share one machine. Divide memory and disk
bandwidth among the running operators, and decide when a new query may start, so that
mean slowdown (multi-user time / single-user time) is low and spread evenly (fairness =
standard deviation of the slowdowns).

**How it works.**
- A *broker* sells resources to operators in a currency derived from the objective, so
  maximum profit = best performance (§3). Operators bid repeatedly while they run (every 5
  s, before a spill, before each overflow file) and must adapt to more or less memory; the
  broker never takes an operator below its minimum (§3, §4.4).
- Currency = **Return on Consumption** (Yu and Cornell 1993): ROC(M) = (T(Mmin) − T(M)) /
  (M·T(M) − Mmin·T(Mmin)), the time saved per unit of extra *space-time* (§4.2).
- ROC curves have a "hook": just above the minimum, extra memory buys less than the
  baseline. So each join has a *minimum effective allocation* below which it is not cut,
  and an initial allocation at its highest ROC; small joins get their maximum, large ones
  their minimum, and large ones may buy idle memory until a higher bidder needs it
  (§4.2.1, Fig. 2).
- **Memory first, then disk bandwidth** (§4.2.2): memory fixes the amount of I/O work, so
  it is decided first; then I/O buffers (for asynchronous I/O) are given with a second ROC
  that peaks at 4 buffers (Fig. 3). Disk ROC differs little between joins, so "a simple
  policy such as equal allocation would be effective" for it.
- Only the highest bidder buys and only the lowest sells, to avoid chains of reallocation
  (§4.4). Admission picks the waiting query with the highest slowdown (§4.3).

**Results, with their conditions.** Simulator (Awesime), 50 MIPS CPU, **8 MB memory**,
6 disks, two-way joins only, 3 hours simulated, 90% confidence within a few percent
(Table 1, §6). Against ROC (Yu–Cornell, fixed allocations, FCFS) and Class (Mehta–DeWitt),
both brokers give the lowest and most stable slowdown and fairness as users grow
(Figs. 4, 8, 9). Queries saw 2.16–8.12 memory changes each on average. Bid overhead about
0.01% of CPU (from the thesis).

**Limits.** Simulation only, tiny memory, two-way joins, no pipelines. Multi-user: the
objective is fairness across queries, not one job under a budget. T(M) is not given.

**Takeaways for Everygraph** (T4: dividing one budget among holders of one plan).
- **Price memory by space-time, not by bytes.** ROC divides the time saved by memory ×
  duration. This is the measure T4's "saving per GiB" lacks when holders live for
  different phases (the case where Nag–DeWitt's per-phase greedy lost): a holder that
  lives for one phase costs less than one that lives for the whole run.
- **Curves are not concave near the minimum** (the hook). A greedy by slope from the
  minimum can stop too early; evaluate each holder's best point (initial allocation) and
  its minimum effective allocation, as T4's corrected form (exact solution or grid)
  already does.
- **Memory first, I/O buffers second, and equal I/O shares are good enough**: matches
  davison-1994-mcrhj's window floor; the read-ahead window gets its floor, not a share of
  the optimization.
- Where: `planner/` cost model (T4); cost: a change of formula; test: on E2's two holders,
  compare the division by saving/GiB and by saving/(GiB·s) on a two-phase run.
- Not applicable: bidding, admission and run-time reallocation (one job, budget known at
  plan time; T12 adapts only at pass boundaries).

**Safe claims and do-not-claim.** Safe: "a broker using return on consumption (time saved
per space-time) beat fixed allocations in simulation, with memory decided before I/O
bandwidth (Davison and Graefe 1995, §4.2, §6)". Do not quote its numbers as real-system
results.

**Citation leads.** Yu and Cornell 1993, "Buffer management based on return on
consumption", VLDB Journal 2(1) (the ROC definition); Mehta and DeWitt VLDB 1993; Pang et
al. SIGMOD 1994 (PMM).

**Decision proposed.** adopt the space-time measure into T4's cost; reject the broker
mechanism.

## dryden-2021-nopfs

```yaml
title: Clairvoyant Prefetching for Distributed Machine Learning I/O
authors: Nikoli Dryden, Roman Böhringer, Tal Ben-Nun, Torsten Hoefler
year: 2021
venue: SC 2021
doi: 10.1145/3458817.3476181
arxiv: 2101.08734
record: Crossref 10.1145/3458817.3476181
fulltext: https://arxiv.org/abs/2101.08734
local: /home/tux/graphlab/papers/r11-architecture/2021-dryden-nopfs.pdf sha256:04a7ee957c3a9609e7f719b84588418e01fb5301d22fb118351f375f310fda12
read: abstract
read_parts: [abstract, §3 skimmed]
retrieved: 2026-11-30
area: r11-architecture
```

The access sequence follows from the seed, so placement can be "clairvoyant"
(Belady-style). Confirms that a known future makes the optimal policy implementable;
nothing beyond `belady-1966-min` for one machine. **Decision proposed.** monitor.

## duckdb-2026-extensions

```yaml
title: DuckDB extension loader, function catalog and C extension API
authors: DuckDB contributors
year: 2026
venue: software
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT)
record: https://github.com/duckdb/duckdb @ 16b8f5f1; paper Crossref doi:10.1145/3299869.3320212 (SIGMOD 2019 demo)
read: code
read_parts: [src/include/duckdb/main/extension.hpp:15-41, main/extension/extension_loader.hpp:39-109, 161, function/table_function.hpp:75-90, 351-430, 442-556, function/function_set_base.hpp:28, function/function_set.hpp:21, 74, function/scalar_function.hpp:161-300, optimizer/optimizer_extension.hpp:21-49, planner/operator_extension.hpp:26-40, main/capi/extension_api.hpp:8-644, duckdb.h:7882-7965, main/extension_entries.hpp:29-43, 138, extension/core_functions/function_list.cpp:1-51, 117, core_functions_extension.cpp:6-34, scalar/math/functions.json:1-20, src/function/register_function_list.cpp:54-104]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Read by a helper agent of this area; the coordinator of the area checked commit
`06dccacac8f` with `git show --stat` (6 files, 139 lines, as stated).

**Problem and contract.** An extension subclasses `Extension` with `Load(ExtensionLoader&)`
and `Name()` (`extension.hpp:18-24`). The loader has a typed `RegisterFunction` for each
kind: scalar, aggregate, window, table, pragma, copy, macro (`extension_loader.hpp:71-103`).
C++ extensions must match the host version exactly; C-struct extensions need the same or
a higher API version (`extension.hpp:30-41`).

**How it works.**
- Built-in functions are a static array of `StaticFunctionDefinition` made by macros, one
  line per function (`function_list.cpp:28-51, 117`), generated from per-category
  `functions.json` files (name, parameters, description, example, aliases). Even the core
  functions are an extension (`core_functions_extension.cpp:6-34`). A name-to-extension
  table allows autoloading (`extension_entries.hpp:29-43`).
- A table function has one function pointer per phase: `bind` (parameters to a typed
  output schema and bind data), `init_global` and `init_local` (state), `function` (fill
  a chunk) (`table_function.hpp:351-367, 470-490`). Optional pointers give cardinality,
  statistics, pushdown and progress (`:363-430, 495-556`). Parallelism is declared only by
  `MaxThreads()` (`:75-85`).
- Scalar functions carry properties the optimizer reads: stability, null handling, error
  mode (`scalar_function.hpp:240-283`).
- Optimizer rules and custom logical operators plug in through `OptimizerExtension` and
  `OperatorExtension` (`optimizer_extension.hpp:32-49`, `operator_extension.hpp:26-40`).
- The stable C ABI is a versioned struct of 548 function pointers
  (`capi/extension_api.hpp:8-638`).
- Results are typed column sets (`DataChunk`), with the schema fixed at bind time.

**Results, with their conditions.** 373 entries in the core function list. Commit
`06dccacac8f` ("Add binom"): implementation 47 lines, registration 19 lines in 4 files
(JSON 7, generated header 10, list 1, autoload table 1), test 73, docs and bindings 0.
Commit `27486db173b` (an aggregate): implementation 359, registration 19, tests 197.

**Limits.** No function declares its memory; the only resource hint is `MaxThreads`. Cost
information is cardinality and statistics. The C API is stable but wide (548 entries).

**Takeaways for Everygraph.**
- A declarative entry per operation, next to the kernel, from which the list, the
  documentation and the bindings follow. In Rust, a typed `static` is better than JSON.
- Bind, init, execute: bind validates parameters and gives the result schema and the
  memory and time estimate; init reserves; execute runs. DuckDB has no memory in bind;
  Everygraph needs it (the planner's cost arms move into bind).
- Capability properties the planner reads, as plain flags.
- No stable C ABI before 0.1 (548 maintained entry points).
- Cheapest falsifiable test: port PageRank to such an entry; the lines outside the
  kernel's own file must be 20 or fewer.

**Safe claims and do-not-claim.** Safe: "DuckDB registers built-in functions from a
generated static table; a new scalar function cost 19 wiring lines in 4 files
(06dccacac8f); table functions have bind, init and execute phases." Do not claim that
DuckDB functions declare memory, that its C API is small, or that every DuckDB function
is generated (only `core_functions` was read).

**Citation leads.** Raasveldt and Mühleisen, SIGMOD 2019 (doi:10.1145/3299869.3320212);
the DuckDB extension template repository; the C API v2 (not read).

**Decision proposed.** adopt the declarative registry and the bind, init, execute phases,
with memory and time estimates in bind. reject a stable C ABI before 0.1.

## duckdb-2026-tempmem

```yaml
title: DuckDB TemporaryMemoryManager — dividing the memory limit among operators by a cost function
authors: DuckDB contributors
year: 2026
venue: software
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT)
record: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67
read: code
read_parts: [src/include/duckdb/storage/temporary_memory_manager.hpp:1-143, src/storage/temporary_memory_manager.cpp:95-354, src/execution/operator/join/physical_hash_join.cpp:895-916 and 1180-1205, grep of every SetMinimumReservation / SetRemainingSizeAndUpdateReservation / SetMaterializationPenalty caller in src/]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

**Problem and contract.** Several operators that can spill (hash join, hash aggregate,
sort) run at once under one memory limit. Each one would run fastest fully in memory.
The manager decides how many bytes each one may hold, so that the sum stays within the
limit and the total slowdown is small. Operators that receive less than they want keep
part of their data in memory and spill the rest. Results do not depend on the grant.

**How it works.**
- Each operator registers a `TemporaryMemoryState` with three numbers
  (`temporary_memory_manager.hpp:59-66`):
  - `remaining_size`: the bytes it would need to run fully in memory;
  - `minimum_reservation`: the bytes it needs to run at all (for the hash join: the
    largest partition's table, the probe side's partitioning buffers and the dictionary,
    `physical_hash_join.cpp:908-911`);
  - `materialization_penalty`: a weight for the cost of each byte that does not fit (the
    hash join uses the probe tuple width, `physical_hash_join.cpp:914`).
- The default minimum is the smaller of 512 blocks per thread and 1/16 of the limit
  (`.hpp:80-86`). The manager uses at most 0.9 of the limit, and gives one state at most
  0.9 of what is free (`.hpp:88-94`).
- `UpdateState` (`.cpp:118-159`):
  - without a temporary directory, the operator gets all it asks for (no spill is
    possible);
  - when the reservations already overshoot, it gets its lower bound;
  - otherwise it gets the minimum of its remaining size, the per-query limit and 0.9 of
    the free memory. Only when the sum of all remaining sizes exceeds the limit does it
    run the optimizer `ComputeReservation`.
- `ComputeReservation` (`.cpp:219-339`) minimizes a closed-form cost (`.cpp:185-217`):
  `cost = Σ_i penalty_i · (1 − r_i/s_i) · (1 − geomean_i(r_i/s_i))`, where `r_i` is the
  reservation and `s_i` the remaining size. The quantity `r_i/s_i` is called the
  "throughput". The search is greedy: in `5 n` rounds it gives a slice of the free memory
  to the state with the steepest derivative (`.cpp:250-294`). A second pass bounds each
  state so that room stays for 8 to 32 other minimum reservations (`.cpp:296-335`).
- Operators update their sizes at run time, at points where their state is known
  (`physical_hash_join.cpp:1180-1205`: the join re-registers its size after it builds a
  dictionary). So the split is recomputed during the query, not only at plan time.
- The hash join then keeps as many partitions in memory as the reservation holds and
  spills the others: partial residency by partition (hybrid hash join). That half is in
  the join code, read only around the lines named.

**Results, with their conditions.** The code holds no measurements. The cost function's
shape is a modelling choice stated in a comment (`.cpp:205-208`), not a fitted curve.
r1-ooc carries DuckDB's published results on graceful spilling (Kuiper et al. 2024,
2025); this card does not restate them.

**Limits.**
- The cost assumes that an operator's time rises linearly with the fraction it does not
  hold (`1 − r/s`). That is the hybrid-hash-join shape. It is not checked against
  measurements in the code.
- The split depends on which operators are active at that moment, and on the order of
  their updates (`.cpp:296-302` admits that "order matters"). So the grants are not a
  function of the plan alone. Results do not change; times can.
- Only spilling operators take part. Persistent data in the buffer pool competes through
  eviction, not through this cost.

**Takeaways for Everygraph.**
- The shape to copy: each memory holder declares `(minimum, wanted, penalty per byte not
  held)`, and one function divides the budget. In Everygraph the holders of one run are
  few and known at plan time: per-node state (minimum = wanted), the resident part of the
  adjacency (minimum 0, wanted = data bytes, penalty = passes × stream cost per byte), a
  raw copy (penalty = decode saving per traversal), a block cache for random access, and
  the stream windows. Where: `planner/cost.rs`, replacing the step at
  `planner/mod.rs:507-515`. Cost: about 100–200 lines (estimate). Licence: MIT, ideas
  only.
- Make the division a pure function of the plan's inputs, computed once at plan time.
  DuckDB recomputes at run time because its sizes are unknown before the build; ours are
  known from the index. So we keep determinism of the plan, which DuckDB does not need.
- Our cost per byte must be measured, not assumed linear: the stream's cost per byte on
  Friendster is CPU, not drive time (synthesis, design note 1).
- Cheapest falsifiable test: a resident-fraction sweep (experiment E2 of the synthesis).
  If time is not close to linear in the resident fraction, the linear cost is wrong for
  us.

**Safe claims and do-not-claim.**
- Safe: "DuckDB divides its memory limit among concurrent spilling operators with a
  greedy minimization of a closed-form cost over the fraction each operator holds
  (code @ 16b8f5f1)."
- Do not claim that DuckDB's split is optimal, measured or deterministic. Do not claim
  that it covers the buffer pool's persistent pages.

**Citation leads.** Kuiper, Boncz, Mühleisen, "Robust external hash aggregation in the
solid state age" (ICDE 2024) and "Saving private hash join" (PVLDB 2025): r1-ooc cards.
Hybrid hash join (DeWitt et al. 1984; Shapiro 1986). DuckDB pull requests that added the
materialization penalty (search "TemporaryMemoryManager" in duckdb/duckdb pull requests).

**Decision proposed.** adopt the shape (declared minimum, wanted and penalty per holder,
one division function) for the planner, as a plan-time function; experiment first on
the cost per byte (E2).

## dutt-2014-bouquets

```yaml
title: "Plan Bouquets: Query Processing without Selectivity Estimation (SIGMOD 2014); Plan Bouquets: A Fragrant Approach to Robust Query Processing (TODS 2016)"
authors: Anshuman Dutt, Jayant R. Haritsa
year: 2014
venue: SIGMOD 2014, pp. 1039–1050; extended in ACM TODS 41(2), article 11, 2016
doi: 10.1145/2588555.2588566
record: Crossref 10.1145/2588555.2588566; Crossref 10.1145/2901738 (TODS)
fulltext: owner download of both versions (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/2014-dutt-bouquets-sigmod.pdf sha256:bdd70b0489c215c21e43c0430a680e118f101dd4fe6769d16a00f54a4c630a52; /home/tux/graphlab/papers/r11-architecture/2016-dutt-bouquets-tods.pdf sha256:7b86afdd610abcb717b0290b28c3b98497e54f29daf868969c7d8113a3636f73
read: full
read_parts: [SIGMOD: §1–§8, Theorems 1–3, Tables 1–3, Figs. 2–19; TODS: §4 randomized variants (Lemmas 4.1–4.2, Theorem 4.3, Table II) read in full, the rest compared with the SIGMOD text and not re-read line by line]
cites: []
cited_by: [haritsa-2020-rqp]
retrieved: 2026-11-30
area: r11-architecture
```

**Problem and contract.** Selectivity estimates can be wrong by orders of magnitude, and
the plan chosen on them can be ~100× slower than the best plan. Instead of estimating the
error-prone selectivities, discover them at run time with a sequence of cost-limited
partial executions, and bound the worst case. Metric: MSO, the maximum over all actual
locations of (cost paid, including all partial runs) / (cost of the best plan there).

**How it works.**
- Compile time: find the optimal plans over the selectivity space (POSP), draw the
  minimum-cost curve (PIC), cut it with isocost steps IC1 … ICm in a geometric progression
  of ratio r; the plans at the cuts are the bouquet (§1, §4). A "anorexic" reduction (plans
  within 1 + λ, λ = 20%) keeps about 10 plans.
- Run time (Fig. 7, Fig. 13): run the plan of step k with budget cost(ICk); if it does not
  finish, throw away its work and go to step k + 1. Needs plan cost monotonicity: cost
  grows with selectivity (§2).
- **Bounds.** 1D: MSO ≤ r²/(r − 1), minimal at r = 2 with MSO = 4 (Theorem 1), and no
  deterministic online algorithm does better than 4 (Theorem 2). With ρ plans on the
  densest contour, MSO ≤ 4ρ (Theorem 3). With a cost model off by a factor δ, the bound
  grows by (1 + δ)² (§3.4).
- TODS §4 adds randomization: shifting the whole geometric sequence by a random factor
  gives an expected bound MESO = ρ·r/ln r, 2.72ρ at r = e (Lemma 4.2), while the worst case
  stays r²/(r − 1)·ρ. The SIGMOD text names repeatability as a main benefit (§1).

**Results, with their conditions.** PostgreSQL 8.4 with selectivity injection, TPC-H 1 GB
and TPC-DS 100 GB, 3–5 error-prone join selectivities, one Sun Ultra 24 with 8 GB.
- MSO from 10³–10⁷ (native) to below 10 on all 10 queries (Fig. 14); 5D_DS_Q19: 10⁶ → about
  10. Average sub-optimality mostly below 4 (Fig. 15).
- Harm: up to 4× worse than the native optimizer's worst case at under 1% of locations
  (Fig. 17).
- Measured run (2D_H_Q8a, Table 3): native 579.4 s, basic bouquet 116.5 s (18 partial
  runs), optimized 68.7 s, optimal 16.1 s.
- The bounds count discarded work; the authors note reuse of partial results as possible
  but do not do it.

**Limits.** Starts from the origin, so slower than re-optimization when errors are small
(§8). Results arrive only at the end. Compile-time cost grows exponentially with the
number of dimensions (hours for 5D). A larger database moves the space and needs a
rebuild. Randomized placement improves the expected case but makes the plan sequence
differ between runs.

**Takeaways for Everygraph.** The uncertain quantities in our planner are the iteration
count and the effective read rate, not selectivity, and both make cost monotone. The
bouquet result gives the rule if T12's run-time switch ever has to *restart* work: run the
cheap plan under a budget, and on overrun double the budget (r = 2), which bounds the
worst case at 4× the best plan for one uncertain quantity, counting the wasted runs. Our
iterative kernels keep completed passes when they switch (T12 switches only at pass
boundaries), so the bound for us is better than 4; the doubling rule matters only where
work is thrown away. Do not use the randomized variant: it breaks the repeatable plan
sequence that D14 and the provenance record need.
- Where: T12 (planner adaptation, after 0.1).
- Cost: nothing now.
- Test: on the lab, a deliberately wrong iteration estimate with doubling budgets; the
  total time against the time of the right plan.

**Safe claims and do-not-claim.** Safe: "with geometric budgets of ratio 2, a sequence of
cost-limited runs is within 4× of the best plan for one monotone unknown, and no
deterministic online rule does better (Dutt and Haritsa 2014, Theorems 1–2)". Do not claim
the bound for non-monotone costs, or the measured gains outside PostgreSQL and TPC.

**Citation leads.** Lotker et al. 2008 (the randomized placement, TODS ref.); SpillBound
and later work of the same group (Haritsa 2020 survey, read).

**Decision proposed.** defer (it confirms T12's shape; the bound applies only when work
is discarded).

## gbbs-2026-layout

```yaml
title: GBBS repository layout — one directory per algorithm, shared primitives, no registry
authors: Laxman Dhulipala, Guy Blelloch, Julian Shun and contributors
year: 2026
venue: software
code: https://github.com/ParAlg/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (MIT)
record: https://github.com/ParAlg/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da
read: code
read_parts: [tree of benchmarks/ and gbbs/, gbbs/benchmark.h:103-184, gbbs/interface.h:1-60, benchmarks/KCore/JulienneDBS17/{KCore.cc, KCore.h (outline), BUILD, unit_tests/*} (line counts), benchmarks/Connectivity/ (listing)]
retrieved: 2026-11-30
area: r11-architecture
cites: [dhulipala-2018-gbbs (r2-kernels)]
cited_by: []
```

**Problem and contract.** A suite of parallel graph algorithms on one framework
(edgeMap, vertexSubset, buckets, histograms) over raw or compressed graphs (Ligra+). Each
algorithm is a benchmark binary. The framework itself is carded by r2-kernels; this
card covers only how the code is organized and what adding an algorithm costs.

**How it works.**
- Layout: `benchmarks/<Problem>/<Algorithm>/` holds a header with the algorithm, a short
  runner, a Bazel `BUILD` file and `unit_tests/`. The shared primitives live in `gbbs/`
  (`interface.h`, `edge_map_*.h`, `bucket.h`, `julienne.h`, `vertex_subset.h`,
  `intersect.h`, `contract.h`).
- No registry: the runner ends with a macro, `generate_symmetric_main(KCore_runner,
  false)` (`KCore.cc`), that expands into a `main` reading the flags `-s -c -m -b
  -rounds` and loading the graph in the asked form (`benchmark.h:103-184`). The
  algorithm is a template over the graph type, so raw, compressed and memory-mapped
  inputs share one body.
- One problem, several strategies, by folder: `Connectivity/` holds 9 algorithms
  (`BFSCC`, `ConnectIt`, `LabelPropagation`, `LiuTarjan`, `ShiloachVishkin`,
  `SimpleUnionAsync`, `UnionFind`, `WorkEfficientSDB14`) with a shared `common.h`;
  `SpanningForest/` 7, `ApproximateDensestSubgraph/` 3. 46 algorithm directories in all,
  57 `BUILD` files. The user, not a planner, picks the strategy.
- Cost of one algorithm, measured on k-core: `KCore.h` 254 lines, `KCore.cc` 70 (mostly
  printing parameters and timing), `BUILD` 20, test 40 + 19 lines of `BUILD`.

**Results, with their conditions.** Counts above (`wc -l`, `find`). No measurement of
speed in this card.

**Limits.** No memory budget, no plan, no result model beyond what each runner prints; no
shared dispatch, so a library user calls templates directly. The flags are parsed per
binary.

**Takeaways for Everygraph.**
- The marginal cost of one GBBS algorithm is about 400 lines in one directory, with no
  edit to any shared file. Everygraph's k-core cost 695 kernel lines plus 381 of a new
  primitive, and its wiring touches about 8 shared files (synthesis, design note 2). The
  difference is the wiring, not the kernel.
- "One contract, several strategies" works in GBBS as a folder convention plus a shared
  check. Everygraph needs it only when a second real strategy exists (WCC: Afforest
  against ConnectIt sampling).
- What not to copy: a binary per algorithm and per-binary flag parsing. Everygraph's
  users call one engine with a plan and a budget.

**Safe claims and do-not-claim.** Safe: "GBBS adds an algorithm as one directory with no
shared-file edit; k-core is about 400 lines in all (@ dbd1dca)." Do not claim that GBBS
has a planner, a registry or memory accounting.

**Citation leads.** Dhulipala, Blelloch, Shun, "Theoretically efficient parallel graph
algorithms can be fast and scalable" (SPAA 2018; TOPC 2021): r2-kernels. Ligra (PPoPP
2013), Julienne (SPAA 2017): r2-kernels.

**Decision proposed.** adopt the principle (an algorithm lives in one place and does not
edit shared dispatch files); reject the binary-per-algorithm form.

## gdal-2026-algorithm-registry

```yaml
title: GDAL's algorithm registry (`GDALAlgorithm`, `GDALAlgorithmRegistry`) behind the unified `gdal` command
authors: Even Rouault and GDAL contributors
year: 2026
venue: software (GDAL master; the `gdal` command since 3.11, RFC 104)
code: https://github.com/OSGeo/gdal @ 92efe385040845f5cea42b4222a165ee959732a1 (MIT); files fetched to /home/tux/graphlab/scratch/competitors/gdal-r11/
record: none (software)
read: code
read_parts: [gcore/gdalalgorithm_cpp.h (GDALAlgorithmRegistry, lines 2335–2395; GetUsageForCLI, GetUsageAsJSON, ParseCommandLineArguments, lines 2453–2700), apps/gdalalg_raster_info.cpp (whole), apps/gdalalg_raster.cpp (registration), swig/include/Algorithm.i (lines 360–405)]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Code check of r12-interfaces' card `gdal-2026-cli` (read there through summaries), because
its T9 feeds proposal A1.

**Problem and contract.** One definition per command, from which the command line, the
help, a JSON usage description and the language bindings follow.

**How it works.**
- Each algorithm is a class. Its constructor declares every argument once with `AddArg`
  (name, alias, description, bound variable, choices, default, minimum, category,
  mutual-exclusion group) and validation actions (`gdalalg_raster_info.cpp`, the
  constructor, about 90 lines for 20 arguments).
- `GDALAlgorithmRegistry::Register<MyAlgorithm>()` stores the name, aliases and a factory
  (`gdalalgorithm_cpp.h:2361-2371`). A group registers its members one line each:
  `gdalalg_raster.cpp` has 45 `RegisterSubAlgorithm<…>()` lines.
- The base class derives `ParseCommandLineArguments`, `GetUsageForCLI` and
  `GetUsageAsJSON` from the declared arguments (`gdalalgorithm_cpp.h:2646-2699`).
- The SWIG binding is generic: one `Algorithm` wrapper exposes `ParseCommandLineArguments`
  and `Run` for every algorithm (`swig/include/Algorithm.i:367-401`); no per-algorithm
  binding code.

**Results, with their conditions.** Wiring cost of one algorithm, read from the code: one
registration line plus the class. No memory or cost declaration exists.

**Limits.** Arguments are declared imperatively in a constructor, not as data; the C++
class holds both the declaration and the run.

**Takeaways for Everygraph.**
- Confirms the shape of A1 with code: declare parameters once beside the operation; derive
  CLI parsing, help and a machine-readable usage from that declaration; keep bindings
  generic over operations. Everygraph writes each operation's options in 4 places (r12
  T9) and names each operation in 8 files (synthesis § 3.1 fact 2).
- What GDAL lacks and we need: a memory and cost declaration in the same entry (T7).
- Where: A1, A2; m6-01, m8-12. Cost: medium. Test: add one operation by touching its
  kernel module and one registration line; CLI help and Python list it.

**Safe claims and do-not-claim.** Safe: "GDAL derives CLI parsing, usage text and JSON
usage from arguments declared once per algorithm, and registers each algorithm with one
line." Do not claim GDAL generates Python signatures per algorithm: its binding is
generic.

**Citation leads.** RFC 104; clap's derive API as the Rust counterpart (r12).

**Decision proposed.** adopt as evidence for A1.

## gunrock-2026-operators

```yaml
title: Gunrock (essentials) — problem and enactor structure, operators with selectable load-balancing schedules
authors: Gunrock contributors
year: 2026
venue: software
code: https://github.com/gunrock/gunrock @ 845c062d40afabc72d129634c556d7d72bb7c68c (Apache-2.0)
record: https://github.com/gunrock/gunrock @ 845c062d; paper: Wang et al., "Gunrock: GPU graph analytics", ACM TOPC 2017 (not looked up)
read: code
read_parts: [include/gunrock/framework/operators/configs.hxx:20-113, include/gunrock/framework/operators/ (listing), include/gunrock/algorithms/bfs.hxx:30-149, line counts of algorithms/bfs.hxx, algorithms/pr.hxx, examples/algorithms/bfs/bfs.cu]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

**Problem and contract.** A GPU graph framework (GPU ideas only, as the handoff asks). An
algorithm is a `param_t`, a `result_t`, a `problem_t` (data, `init`, `reset`) and an
`enactor_t` (`prepare_frontier`, `loop`, convergence) (`bfs.hxx:30-149`).

**How it works.** The loop body calls bulk-synchronous operators on lambdas: `advance`,
`filter`, `uniquify`, `neighborreduce`, `for`, `batch` (operators directory). Each operator
takes a schedule from enums (`configs.hxx`):
- load balancing: thread-, warp- or block-mapped, bucketing, merge-path
  (`:52-58`);
- direction: push, pull, or push-pull optimized (`:78-82`);
- frontier input and output type (`:66-71`);
- filter algorithm (`:93-98`).

The BFS reads the load-balancing choice and the filter choice from run-time options
(`bfs.hxx:139-145`). So schedule choices are parameters of the operator call, set by the
user, not by a planner.

**Results, with their conditions.** Counts only: BFS 217 lines, PageRank 268, the BFS
example driver 132 (`wc -l`). 16 algorithm directories under `examples/algorithms/`.

**Limits.** No cost model chooses the schedule; no memory accounting beyond device
vectors; GPU-only.

**Takeaways for Everygraph.**
- The same separation as GraphIt's, in a library: physical choices are enum parameters of
  the operator, and the algorithm body does not change with them. Everygraph's
  `Settings` is this for the CPU; the planner then chooses what Gunrock leaves to the user.
- The problem / enactor split (state and its reset, apart from the loop) is a form A4's
  primitives could take for iterative kernels. Not needed before a second iterative
  kernel family repeats the pattern.

**Safe claims and do-not-claim.** Safe: "Gunrock's operators take their load-balancing and
direction schedule as enum parameters, chosen by run-time options in its BFS (@ 845c062)."
Do not claim that Gunrock has a planner or chooses schedules by cost.

**Citation leads.** Wang et al., TOPC 2017; Osama et al., "Essentials of parallel graph
analytics" (IPDPSW 2022), not looked up.

**Decision proposed.** monitor; nothing to adopt beyond what `Settings` already does.

## haritsa-2020-rqp

```yaml
title: Robust Query Processing: Mission Possible
authors: Jayant R. Haritsa
year: 2020
venue: PVLDB 13(12), pp. 3425–3428 (tutorial)
doi: 10.14778/3415478.3415561
record: Semantic Scholar 61f92a36a8ad8f176a380d6540f77cb5598134d4
fulltext: https://www.vldb.org/pvldb/vol13/p3425-haritsa.pdf
local: /home/tux/graphlab/papers/r11-architecture/2020-haritsa-robust-qp-tutorial.pdf sha256:e9e2f72d9ebcebb595e2fb04f1937543a65869c91e7c1ccc35de683f390fee5f
read: full
read_parts: [whole tutorial abstract]
cites: [dutt-2014-bouquets]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. Robustness has competing meanings: "graceful degradation, as opposed to
performance cliffs", worst-case bounds, or theoretical guarantees. Robust operators
(SmoothScan morphs from index access to scan as selectivity grows), robust plans,
robust execution (bouquets, SpillBound). Example: TPC-DS Q19 on PostgreSQL is over 10^6
times slower than an oracle in the worst case. **For Everygraph:** two metrics for the
planner's tests: budget sub-optimality, T(plan(B), B) ÷ min over plans of T(p, B); and the
cliff ratio, T(B − 1 GiB) ÷ T(B). SmoothScan is the operator-level analogue of a resident
fraction: one operator whose behaviour morphs continuously. **Decision proposed.** adopt
both metrics as benchmark gates (E1, E2).

## hulgeri-2002-pqo

```yaml
title: Parametric Query Optimization for Linear and Piecewise Linear Cost Functions
authors: Arvind Hulgeri, S. Sudarshan
year: 2002
venue: VLDB 2002, pp. 167–178
doi: 10.1016/B978-155860869-6/50023-8
record: Semantic Scholar 630b85d3695f10d2d74b7653c8b2cc4f3ba5d7cc
fulltext: https://www.vldb.org/conf/2002/S06P01.pdf
local: /home/tux/graphlab/papers/r11-architecture/2002-hulgeri-pqo-piecewise.pdf sha256:9bbe850589f1a11809aa842cf12edfff1d38e831833478d76d7c6dbfa2d5e295
read: partial
read_parts: [abstract, §1, §2–3 (Theorems 3.1–3.5), §4–5]
cites: [ioannidis-1992-pqo]
cited_by: [hulgeri-2003-anipqo]
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. With linear costs, regions of optimality are convex and few optimizer calls find
them all (Theorems 3.4–3.5); with piecewise-linear costs, optimizers can carry cost
functions instead of numbers. The paper names "merge-sort when its input becomes bigger
than memory" as a typical discontinuity. **For Everygraph:** our time arms are
piecewise-linear in the budget (`cost.rs:565-569`: work plus reads × (data − room)⁺). Keep
them so on purpose: exact plan diagrams, validity ranges and cliff tests (E1) are then
cheap and provable. **Decision proposed.** adopt as a design rule: cost arms piecewise-
linear in the budget.

## hulgeri-2003-anipqo

```yaml
title: AniPQO: Almost Non-intrusive Parametric Query Optimization for Nonlinear Cost Functions
authors: Arvind Hulgeri, S. Sudarshan
year: 2003
venue: VLDB 2003, pp. 766–777
doi: 10.1016/B978-012722442-8/50073-2
record: Semantic Scholar f7991290e9555c18f5093de1d0c6c49bd1ad0bf0
fulltext: https://www.vldb.org/conf/2003/papers/S23P02.pdf
local: /home/tux/graphlab/papers/r11-architecture/2003-hulgeri-anipqo.pdf sha256:94fb16a4d5fd7480493c41e9178a2e5b112ffd00c1b1e0a329004074564ac337
read: partial
read_parts: [abstract, §1, §3, summary of experiments]
cites: [hulgeri-2002-pqo]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. Keeping only plans within a threshold t of optimal shrinks the plan set; on TPC-D
the worst loss was 3.5%, and t = 10% cut optimization cost much. **For Everygraph:**
prefer one plan within a few percent of the best over a wide budget interval to many
fragile plan switches. **Decision proposed.** monitor (a tolerance in the plan diagram).

## ioannidis-1992-pqo

```yaml
title: Parametric Query Optimization
authors: Yannis E. Ioannidis, Raymond T. Ng, Kyuseok Shim, Timos K. Sellis
year: 1992
venue: VLDB 1992, pp. 103–114 (journal version VLDB J. 6(2), 1997, doi 10.1007/s007780050037)
doi: none for the conference version
record: Semantic Scholar 0685db30b47d0b389fdebcc9fbc0097894abb52a
fulltext: https://www.vldb.org/conf/1992/P103.PDF
local: /home/tux/graphlab/papers/r11-architecture/1992-ioannidis-parametric-qo.pdf sha256:c8713911209ed030b2d4355e5a967c24dff777753175fea14132d8056b1003da
read: partial
read_parts: [abstract, §1, §3 with Fig. 1, §4.1–4.2, §7]
cites: []
cited_by: [hulgeri-2002-pqo, hulgeri-2003-anipqo]
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. **Problem.** The buffer size is unknown when the plan is made: produce plans that
are each optimal over a range of buffer sizes, pick one at run time. **Result.** Fig. 1
(ten 20-join queries, 2 to 150 buffer pages): a plan optimal at one buffer size degrades
"significantly" away from it. **For Everygraph:** the budget is our parameter, and our plan
space is tiny, so a plan diagram along the budget axis is a scan of a closed-form model;
no randomized search is needed. **Decision proposed.** adopt a one-dimensional plan
diagram over the budget (shown by `explain`).

## johnson-1994-2q

```yaml
title: "2Q: A Low Overhead High Performance Buffer Management Replacement Algorithm"
authors: Theodore Johnson, Dennis Shasha
year: 1994
venue: VLDB 1994, pp. 439–450
doi: none
record: Semantic Scholar 5fa357b43c8351a5d8e7124429e538ad7d687abc
fulltext: https://www.vldb.org/conf/1994/P439.PDF
local: /home/tux/graphlab/papers/r11-architecture/1994-johnson-2q.pdf sha256:98fa2c32a6ea1b1eb63522bf69a7ec2c63b6c863f1279e262ea2a765e4b329a7
read: partial
read_parts: ["Mixed Zipf/Scans" experiment, text of Figs. 3–4]
retrieved: 2026-11-30
area: r11-architecture
cites: [oneil-1993-lruk]
cited_by: [megiddo-2003-arc]
```

Read by a helper agent of this area. **Problem and result.** A FIFO admission queue and a
ghost list keep one-time scan pages out of the main LRU. With a third of the references
from scans (50,000 pages; Zipf 0.5 with 10,000 slots or 0.86 with 5,000), 2Q kept about
70% of its scan-free hit rate and LRU about 60%. **For us.** A cyclic reuse distance
longer than the ghost list plus the cache never promotes a page (inference): no help for
repeated full passes. **Safe claims.** The numbers above; no cyclic-scan benefit.
**Decision proposed.** reject.

## khan-2023-shade

```yaml
title: "SHADE: Enable Fundamental Cacheability for Distributed Deep Learning Training"
authors: Redwan Ibne Seraj Khan, Ahmad Hossein Yazdani, et al. (author list to be checked against the PDF)
year: 2023
venue: USENIX FAST 2023
doi: none
record: none
fulltext: https://www.usenix.org/system/files/fast23-khan.pdf
local: /home/tux/graphlab/papers/r11-architecture/2023-khan-shade.pdf sha256:13bb9d6cb9c444810ef318f1db069d4e0ea9922f72982e498fca8f3d01bca63b
read: abstract
read_parts: [abstract]
retrieved: 2026-11-30
area: r11-architecture
```

Caches samples by importance (up to 4.5× hit ratio over LRU, abstract). Uniform full
passes have no importance signal, so it does not transfer. **Decision proposed.** reject.

## kohn-2018-adaptive

```yaml
title: Adaptive Execution of Compiled Queries
authors: André Kohn, Viktor Leis, Thomas Neumann
year: 2018
venue: ICDE 2018, pp. 197–208
doi: 10.1109/ICDE.2018.00027
record: Semantic Scholar a1695c5519ce8080d0300d17a45c53d17d3db616
fulltext: https://db.in.tum.de/~leis/papers/adaptiveexecution.pdf
local: /home/tux/graphlab/papers/r11-architecture/2018-kohn-adaptive-execution.pdf sha256:22c52605219990006a75f88477ccf41103a078776bbfe385e2635d81212dd658
read: full
read_parts: [§I–§VII, Figs. 1–15, Tables I–II; §IV (the bytecode VM and its register allocation) read for completeness, not used]
cites: [leis-2015-optimizers]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

First read by a helper agent of this area (§I–§III). Read in full by the area on
2026-11-30 (continuation round).

**Problem and contract.** Choose per pipeline between a bytecode interpreter, unoptimized
and optimized machine code, without trusting the optimizer's estimates. A switch loses no
work: all modes "semantically execute the same instructions on the same data structures",
and the VM "must behave 100% identical to native machine code" (§III, §IV).

**How it works (§III).**
- Work is cut into morsels. A handle per worker function holds every compiled variant; the
  dispatch code picks the fastest variant available for each morsel (Fig. 5). Switching is
  a pointer change.
- One worker thread re-evaluates after every morsel, starting 1 ms into the pipeline.
  It averages the measured tuple rates of all threads and extrapolates the remaining time
  of each option (Fig. 7):
  `t0 = n / r0 / w`;
  `t1 = c1 + max(n − (w−1)·r0·c1, 0) / r1 / w` (the other threads keep working while one
  compiles). It takes the minimum.
- Compile time comes from a near-linear fit on instruction count (Fig. 6); speed-ups are
  measured constants. "Adaptive execution only requires rough extrapolations."
- The remaining work n is always known, because the size of the scanned relation or hash
  table is recorded when the pipeline starts.

**Results, with their conditions.** HyPer, 8-core Ryzen 7 1700X, 32 GB:
- TPC-H, all 22 queries, SF 0.01 to 30, 8 threads (Fig. 13): adaptive execution matches
  the best static mode at every scale factor (it never compiles at SF 0.01–0.1) and beats
  both compiled modes at SF 30.
- TPC-H Q11, SF 1, 4 threads (Fig. 14): 10%, 40% and 80% faster than unoptimized
  compilation, bytecode and optimized compilation; it compiles 2 of the 7 pipelines.
- Bytecode is 3.6× slower than unoptimized and 5.0× slower than optimized code
  (geometric mean, Table II).
- Very large generated queries (Fig. 15): optimized compilation passes 4 s at 10,000
  instructions; bytecode runs the largest query in 0.9 s.

**Limits.** Morsel order is not deterministic; the paper does not address bit-identity.
The decision uses measured rates, so it needs a first slice of work before it can act.
The constants (speed-ups, compile-time fit) come from TPC-H and TPC-DS only.

**Takeaways for Everygraph.**
- The template for run-time adaptation: at each pass boundary, measure the pass time,
  extrapolate the remaining passes, and switch a physical choice when "setup + remaining
  at the new rate" wins. Uses: build the raw copy mid-run (a dynamic `break_even`); grow
  the resident fraction once the first pass shows the drive is the limit (r1-ooc's f*).
  Bits stay the same because every source hands out the same lists (D14).
- It reduces how much the plan-time model must be right: the first pass measures the rate
  that `cost.rs` guesses (6× off in memory on Friendster, synthesis § 2.3). "Rough
  extrapolations" are enough when the options differ by large factors.
- Where: `run.rs` (pass loop), the monitor of #296, provenance (#295). Cost: small once
  the source can change between passes (synthesis § 2.7 mechanism gaps). Licence: idea
  only. Alternative: plan-time choice only (today). Test: PageRank with `max_iter` 50
  on a graph planned compressed; a switch to the raw tier at pass 3 against a fixed plan;
  same hash, lower time.

**Safe claims and do-not-claim.** Safe: "Kohn et al. switch execution modes per pipeline
from measured progress and match the best static choice across TPC-H scale factors."
Do not claim the paper handles memory budgets or deterministic results.

**Citation leads.** "Permutable compiled queries" (PVLDB 2020, rejected: compile-time
trade-offs); HotSpot-style tiered compilation (the paper's own analogy).

**Decision proposed.** experiment: pass-boundary extrapolation for the raw copy and the
resident fraction, after 0.1.

## kuiper-2026-thesis

```yaml
title: Analytical Query Processing Beyond Main Memory (PhD thesis), Chapter 5 "Query Plan Memory Management"
authors: Laurens Kuiper
year: 2026
venue: PhD thesis, Radboud University (Radboud Dissertation Series); Chapter 5 is the thesis form of "Saving Private Hash Join" (PVLDB 18(8), 2025)
doi: 10.54195/9789465152929
record: Crossref 10.54195/9789465152929
fulltext: https://books.radbouduniversitypress.nl/index.php/rup/catalog/download/428/887/535 (open access)
local: /home/tux/graphlab/papers/r11-architecture/2026-kuiper-thesis.pdf sha256:a776a55429bf044e222e2081034992ea2f6c83fd4d1c66505ab85d6fd679e5fb
code: https://github.com/duckdb/duckdb (MIT), `src/storage/temporary_memory_manager.cpp` (card duckdb-2026-tempmem)
read: partial
read_parts: [Ch. 5 in full (§5.1–§5.11 with Fig. 5.3, Fig. 5.5, Table 5.1, Fig. 5.6); table of contents; Ch. 4 not read here (r1-ooc's card kuiper-2024-aggregation covers its paper)]
retrieved: 2026-11-30
area: r11-architecture
cites: [dageville-2002-oracle, leis-2015-optimizers]
cited_by: [duckdb-2026-tempmem]
```

Found via the coordinator's citation graph (r11-architecture-seeds.tsv, score 16). The
primary source of the DuckDB `TemporaryMemoryManager` (TMM) that design note 1 builds on.

**Problem and contract.** Several memory-hungry operators (hash joins probed in one
pipeline) are active at once under one memory limit. Divide the memory so that the query
degrades gradually past the limit instead of aborting or switching to a much slower
external algorithm (§5.1).

**How it works.**
- One join algorithm for in memory and out of core (hybrid hash join over a spillable page
  layout), so the optimizer never chooses between two algorithms with "vastly different
  performance characteristics" (§5.2).
- Cost model (§5.6). For join i with materialized size s_i and assignment a_i:
  materialization M = Σ w_i (1 − a_i/s_i); throughput T = (Π a_i/s_i)^(1/N), the
  geometric mean; cost C = M · (1 − T). w_i is the probe-side width. Worked cases with
  L = 1 GB: two 1 GB joins → 500/500; 200 MB and 1,800 MB → 200/800; 1 GB and 2 GB →
  666/333. The model favours small holders without starving large ones, because one zero
  assignment drives T to 0.
- The inputs are observed sizes, not estimates. The model "does not attempt to account
  for variables such as estimated selectivity or memory and storage bandwidths", because
  they may not stay constant (§5.6).
- When: hash-table construction of all joins of one pipeline is deferred until all their
  build sides are materialized (spillable); then each requests an assignment. So only
  joins of the same pipeline compete, and the problem stays left-deep (§5.6).
- Solver: start each a_i at its minimum, then a fixed number of steps that give a fraction
  of the free memory to the holder with the lowest gradient, never above s_i. Runs only
  when the sizes exceed the limit, so in-memory runs pay nothing (§5.6).
- The TMM returns a limit; the operator owns its memory and promises not to exceed it.
  One TMM is shared by all connections (§5.6).
- Eviction (§5.3): later hash partitions are spilled first, because partitions are
  processed in order; LRU within a partition; persistent pages always before temporary
  ones. (r1-ooc's full read of Kuiper'24 § VII shows the last rule is best with one query
  and worst with four; synthesis § 2.7.)

**Results, with their conditions.** AWS EC2, Ubuntu 24.04, median of 5, 1,000 s timeout
(§5.7). Nine left-deep pipelines whose inner sizes sum to about 2× memory (Table 5.1;
outer 500 M rows, α = 0.5 skew):
- equal sizes (s40, s20/20, s10/10/10/10): all four policies similar; WeightedCost slightly
  ahead (Fig. 5.5);
- one large and small joins (s30/10, s30/5/5, s30/5/2.5/2.5): the cost model keeps the
  small joins in RAM, near s40's time; Equality spills the 50 M join in the last case;
  Equity (memory proportional to size) gets worse with each join;
- s20/10/10: WeightedCost 267 s, UnweightedCost 357 s, Equality 390 s; s20/5/5/5/5:
  Equality times out; Equity times out in the last group.
- TPC-H SF 1,000 (Fig. 5.6): DuckDB's slowest query 241 s (Q9); HyPer, which switches to an
  external algorithm, takes 875 s on Q13 and times out on Q7, Q9, Q10, Q18. Only Q9, Q13
  and Q18 spill in DuckDB, "and despite spilling … their execution time is not much
  higher".

**Limits.** Relational joins only; the policies compared are DuckDB-internal (no Oracle or
Nag–DeWitt baseline run); one machine type; the TMM's eviction rules are not ablated.
The TPC-H comparison mixes the memory policy with other differences between DuckDB and
HyPer (e.g. a filter pushdown in Q7).

**Takeaways for Everygraph.**
- **The division rule of T4 has a primary source with measurements.** A cost over
  fractions held, solved greedily from minimums, beats equal shares by up to 1.46× (267
  against 390 s) and avoids the timeouts of both naive policies. Where: `planner/`,
  synthesis § 2.5. Conditions: several holders whose savings differ. Cost: small (few
  holders; the solver is a loop). Licence: MIT code, idea free.
- **Where our case differs.** DuckDB divides at run time because its sizes are unknown
  before the run. Ours are known from the index, so the same division can run at plan
  time and be printed; the reasons Kuiper gives against static division (cardinality
  errors) do not apply to sizes. They do apply to our *time* constants: Kuiper keeps
  bandwidths out of the model on purpose. So the division should use exact sizes, and
  treat any rate constant as uncertain (re-measured at the first pass boundary,
  `kohn-2018-adaptive`).
- **One algorithm across the memory range.** "Implementing a single algorithm for
  in-memory and larger-than-memory joins leads to more robustness." Our counterpart: one
  source whose resident fraction moves from 0 to all, not a switch between `Compressed`
  and `CompressedStream` (O1).
- Test: E1's sweep with two holders (resident adjacency and a random-access cache) whose
  savings differ; the division must give the cheaper saving nothing until the dearer one
  is full.

**Safe claims and do-not-claim.** Safe: "DuckDB's TMM divides memory among the joins of
a pipeline by a cost over the fractions held; on nine synthetic pipelines it beat equal
and proportional shares, which spilled more or timed out (Kuiper 2026, Fig. 5.5)." Do not
claim the gains transfer to graph kernels, or that the model is optimal: it is a
heuristic.

**Citation leads.** Aguilar-Saborit et al., "Exploiting pipeline interruptions for
efficient memory allocation", CIKM 2008 (static assignment before execution; missing.md);
Nag and DeWitt, CIKM 1998 (read: `nag-1998-memalloc`); Storm et al., DB2 self-tuning memory, VLDB 2006
(workload-level, not per plan); Kuschewski et al., spilling on NVMe arrays, 2024 (r1-ooc).

**Decision proposed.** adopt the cost-over-fractions division for T4, computed at plan
time from exact sizes.

## kumar-2020-quiver

```yaml
title: "Quiver: An Informed Storage Cache for Deep Learning"
authors: Abhishek Vijaya Kumar, Muthian Sivathanu
year: 2020
venue: USENIX FAST 2020, pp. 283–296
doi: none
record: none (API lookups failed)
fulltext: https://www.usenix.org/system/files/fast20-kumar.pdf
local: /home/tux/graphlab/papers/r11-architecture/2020-kumar-quiver.pdf sha256:a8d937f8acacaec013b9829c515bc8e3872207230add73fdaf6097e675726c6f
read: partial
read_parts: [abstract, §2]
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. A partial cache under a new random order each epoch
thrashes; Quiver serves any cached item not yet used in the epoch instead of the one
asked for ("substitutable hits"). For us, the same lesson as cooperative scans: when a
pass is order-free, serve the resident part first. Order-freedom must be a declared
property of the kernel that the planner reads. **Decision proposed.** monitor.

## lagraph-2026-graph-object

```yaml
title: LAGraph graph object, cached properties, Basic and Advanced API, experimental tier
authors: LAGraph contributors
year: 2026
venue: software
code: https://github.com/GraphBLAS/LAGraph @ 7543de1f310371c540c23ff5da82705aa4e94ea0 (BSD-2-Clause)
record: https://github.com/GraphBLAS/LAGraph @ 7543de1f; paper Crossref doi:10.1109/ipdpsw52791.2021.00046, arXiv:2104.01661
read: code
read_parts: [include/LAGraph.h:186-224, 235-372, 534-587, 655-745, 2105-2164, src/utility/LG_internal.h:64-93, 157-190, src/algorithm/LAGr_PageRank.c:18-89, 145, 183, src/algorithm/LAGraph_TriangleCount.c:40-45, src/algorithm/LAGr_ConnectedComponents.c:25-44, experimental/README.txt:1-30, src/CMakeLists.txt:18, experimental/CMakeLists.txt:20]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Read by a helper agent of this area; the coordinator of the area checked the file counts (`ls src/algorithm`: 15, `ls experimental/algorithm`: 57).

**Problem and contract.** Every function returns an `int` status and fills a message
buffer (`LAGraph.h:268`); custom codes include `SYMMETRIC_STRUCTURE_REQUIRED` and
`NOT_CACHED` (`:186-224`).

**How it works.**
- `LAGraph_Graph` holds the matrix, its kind, and cached properties: the transpose,
  out- and in-degrees, a tri-state "symmetric structure", the self-edge count, and weight
  bounds with a state of value, bound or unknown (`LAGraph.h:534-587, 655-731`). One
  `LAGraph_Cached_*` function computes each.
- Basic (`LAGraph_*`) routines choose their parameters and compute the properties they
  need (`LAGraph_TriangleCount.c:40-45`); Advanced (`LAGr_*`) routines take explicit
  choices, do not modify the graph, and fail with `NOT_CACHED` when a property is absent
  (`LAGr_PageRank.c:85-89`; `LAGraph.h:2105-2164`).
- Variants hide behind a thin public function chosen at compile time by `#if`
  (`LAGr_ConnectedComponents.c:36-44`).
- New work goes into `experimental/` and moves to `src/` "when finished and polished"
  (`experimental/README.txt:5-10`). CMake collects sources by glob.

**Results, with their conditions.** `src/algorithm`: 15 files, 51 public prototypes;
`experimental/algorithm`: 57 files, 71 prototypes. One promotion found in the history
read (commit `9929c06f`). An experimental algorithm (commit `f8460325`): 79 lines, a
12-line prototype, 42 lines of tests, 90 of benchmark.

**Limits.** No names, versions, parameter schemas, memory or cost. Variant choice at
compile time. A new cached property changes the struct. Most work stays experimental.

**Takeaways for Everygraph.**
- Cached graph properties with tri-state knowledge are the closest precedent for
  capability metadata the planner reads: each registry entry declares the properties it
  needs (in-lists, symmetric, weights, degrees); the planner prices the missing ones in
  memory and time; the library path refuses with a typed error. Licence: BSD-2-Clause,
  ideas only. Test: PageRank declares "in-lists"; its plan includes their cost when they
  are absent and not when present.
- Basic and Advanced: CLI and Python are Basic (the planner decides); the Rust library
  can take forced choices (Everygraph's `Force` already is this).
- A stability tier (experimental or stable) on each registry entry, with written
  promotion criteria; LAGraph shows that without criteria most work stays experimental.

**Safe claims and do-not-claim.** Safe: "LAGraph Advanced methods fail with NOT_CACHED
when a required property is absent; Basic methods compute what they need; experimental
holds about 4× more algorithm files than src." Do not claim that LAGraph has a cost model,
a registry, or a documented promotion process.

**Citation leads.** Szárnyas et al., IPDPSW 2021 (doi:10.1109/ipdpsw52791.2021.00046,
arXiv:2104.01661); Mattson et al., GABB 2019 (not verified).

**Decision proposed.** adopt declared required properties, the Basic and Advanced split
and a stability tier; reject compile-time variant choice.

## lang-2007-grouping

```yaml
title: Increasing Buffer-Locality for Multiple Relational Table Scans through Grouping and Throttling
authors: Christian A. Lang, Bishwaranjan Bhattacharjee, Tim Malkemus, Sriram Padmanabhan, Kwai Wong
year: 2007
venue: ICDE 2007, pp. 1136–1145
doi: 10.1109/ICDE.2007.368972
record: Crossref 10.1109/icde.2007.368972
fulltext: owner download from IEEE Xplore under the university licence (2026-11-30); the text is OCR with errors in places
local: /home/tux/graphlab/papers/r11-architecture/2007-lang-grouping.pdf sha256:2986a4fd73096f570a4e53942505d983587e8b7e4cf739cbc05ab3477e20c5f6 (licensed copy: keep local, do not redistribute)
read: full
read_parts: [§1–§7, Figs. 1–11, pseudocode of the scan, regroup and throttle procedures]
retrieved: 2026-11-30
area: r11-architecture
cites: [zukowski-2007-cscans, sacco-1982-hotset, chou-1985-dbmin]
cited_by: [switakowski-2012-pbm]
```

**Problem and contract.** Many concurrent table scans over the same large table, with a
shared buffer of about 5% of the table (§3.1). Make the scans share pages without a new
buffer manager: the buffer stays a "black box" with page priorities.

**How it works.**
- *Wrapping scans* (§3.2): a scan may start in the middle of the table, run to the end,
  wrap and stop at its start. Four calls into a "scan group management module": start
  scan (choose the start page), update location (about every 100 pages), get page
  priority (about every 500 pages), end scan.
- *Groups* (§3.3, §4): scans close together form a group; the leader reads pages in and
  releases them with high priority, the trailer releases them with low priority, so the
  pages between leader and trailer stay cached. The sum of the groups' spans must fit the
  buffer. When a scan cannot join a group, groups grow; if that fails, a regroup sorts
  scans by location and pairs them by increasing distance until the buffer is used up,
  O(n log n). Priority used: 10 for all scans but the trailer, 1 for the trailer, which
  "gave the most consistent results".
- *Throttling* (§5): when a leader is further than the allowed group size ahead of the
  median of its group, it waits for the others to catch up (time = distance / group
  speed). A scan is never throttled for more than 10% of its expected isolated time.
  The authors say the right rule weighs the delay against the extra reads, and that their
  10% rule is a simple heuristic.

**Results, with their conditions.** DB2 UDB V8 prototype, TPC-H 100 GB.
- Atomic test (4 machines, 16 logical nodes): five Q1/Q6 scans submitted 30 s apart; I/O
  wait falls from about 15% to about 5% (Fig. 5); the scans form three groups by speed
  (Figs. 6–7).
- Five-stream throughput run (4-way SMP, HP-UX): elapsed time −24%, disk reads −33% on
  average, seeks −36%, scan-buffer hit ratio 61% against 35% (Figs. 8–11).
- No numbers on a single scan, on CPU-bound runs or on the cost of throttling.

**Limits.** Many concurrent scans of one table; a shared buffer much smaller than the
table; disks where seeks matter. The 10% throttle cap and the priority values are tuned
by hand.

**Takeaways for Everygraph.**
- One Everygraph run is one scan per pass, so grouping does not apply today. It applies
  only if two kernels (or two sessions) ever share one adjacency stream (scan sharing,
  QUESTIONS.md "The engine"); then the design to copy is this one, because it needs only
  a start offset, a location report and a release priority from the reader.
- A detail that fits T3: in a cyclic scan over a buffer smaller than the data, the
  trailer's pages are the ones to drop first. This is the same "keep a fixed part, drop
  what was just read" rule that makes a resident prefix optimal for one cyclic scan
  (`belady-1966-min`, `chou-1985-dbmin`), seen from many scans.
- Throttling trades one scan's speed for fewer reads. A deterministic engine can use the
  same idea without changing bits (a pause changes timing, not order), but only with a
  cost rule; the paper does not give one.

**Safe claims and do-not-claim.** Safe: "In a DB2 prototype, grouping and throttling
concurrent scans cut elapsed time 24% and disk reads 33% on a five-stream TPC-H 100 GB
run (Lang et al. 2007, Figs. 8–11)." Do not claim gains for a single scan or for SSDs:
not measured.

**Citation leads.** QPipe (Harizopoulos 2005); Cooperative Scans (`zukowski-2007-cscans`);
Red Brick and Teradata scan synchronization (vendor material); DB2 index-scan sharing
(Lang et al., VLDB 2007, read in part).

**Decision proposed.** defer (only if scan sharing is ever built).

## leis-2015-optimizers

```yaml
title: How Good Are Query Optimizers, Really?
authors: Viktor Leis, Andrey Gubichev, Atanas Mirchev, Peter Boncz, Alfons Kemper, Thomas Neumann
year: 2015
venue: PVLDB 9(3), pp. 204–215
doi: 10.14778/2850583.2850594
record: Semantic Scholar 888764f05a60d770cfc0b49944308fd92ed45ee5
fulltext: https://www.vldb.org/pvldb/vol9/p204-leis.pdf
local: /home/tux/graphlab/papers/r11-architecture/2015-leis-query-optimizers.pdf sha256:c7f5f654f506ca0f84249205f3c1702d2f5839a34c2aae95595c91331c5af32b
read: partial
read_parts: [§4.1–4.2, §5 with Fig. 8]
cites: []
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. JOB on IMDB, PostgreSQL 9.4, fully cached: with true cardinalities, the default cost
model's median error is 38%, 30% after tuning; a trivial tuple-count model gave plans 34%
faster than the default model; cardinality errors dwarf both. Advice (§4.1): "query
processing algorithms should, if possible, automatically determine their parameters at
runtime". **For Everygraph:** our sizes are exact (the index gives them), so a simple,
calibrated model is enough; effort belongs to the shape of the memory curve, not to more
constants. Avoid options with a small upside and a large downside (Mapped on a slow disk).
**Decision proposed.** adopt as a principle.

## linux-2026-workingset-mglru

```yaml
title: Linux workingset detection (mm/workingset.c) and the multi-generational LRU (Documentation/mm/multigen_lru.rst, admin-guide)
authors: Johannes Weiner (workingset), Yu Zhao (MGLRU), Linux contributors
year: 2026
venue: Linux kernel source, torvalds/linux master
doi: none
record: https://github.com/torvalds/linux (master as of 2026-11-30)
fulltext: https://raw.githubusercontent.com/torvalds/linux/master/mm/workingset.c; Documentation/mm/multigen_lru.rst; Documentation/admin-guide/mm/multigen_lru.rst
local: /home/tux/graphlab/papers/r11-architecture/txt/linux-mm-workingset.c sha256:134b3417e05c26944e242268ddf4cb654bc7d78a4925b4d0fa37c6c41495425a; /home/tux/graphlab/papers/r11-architecture/txt/linux-mm-multigen_lru.rst sha256:1ae7095fdc6914cfbc5b504df8c0daaef2c9b0ead11b36cd3eb5cdb299bf57a0; /home/tux/graphlab/papers/r11-architecture/txt/linux-admin-multigen_lru.rst sha256:f5a6d283b1711a692fa79c0e0f988cfe78b978ff0daeb1ebfce4588fa47eb93d
read: full
read_parts: [workingset.c header comment, both MGLRU documents]
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area.

**What Linux does.** Classic LRU: a refaulting file page is activated only when its
refault distance is at most the active file and anonymous pages; the comment says that
when "the average access distance … is bigger than the size of memory there is nothing
that can be done". MGLRU (on, on this machine: `lru_gen/enabled` = 0x0007) puts pages
read N times through a file descriptor in tier log2(N) and protects tiers whose refault
rate is high.

**Inference for a file scanned cyclically under a cgroup limit smaller than it** (the
helper's reading, not a documented guarantee): forward scans keep about nothing;
alternating scans keep up to about the cache per pass; what is kept depends on anonymous
pressure, the cgroup, read-ahead and kernel version. Our measurement fits partial
retention with alternation: at 8 GiB, 68 GB read against 77–86 GB forward
(`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`, `pr-order` rows).

**Takeaways for Everygraph.** The page cache is not a ledger item and gives no
guaranteed hit fraction. A resident part that the plan counts must be owned memory;
the streamed rest is better read around the page cache (direct I/O) so that it does not
compete.

**Safe claims and do-not-claim.** Do not claim that Linux implements MRU or guarantees any
hit fraction for cyclic scans.

**Decision proposed.** adopt: treat the page cache as unaccounted and best-effort.

## markl-2004-pop

```yaml
title: Robust Query Processing through Progressive Optimization
authors: Volker Markl, Vijayshankar Raman, David Simmen, Guy Lohman, Hamid Pirahesh, Miso Cilimdzic
year: 2004
venue: SIGMOD 2004, pp. 659–670
doi: 10.1145/1007568.1007642
record: Crossref 10.1145/1007568.1007642
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/2004-markl-pop.pdf sha256:cfb85aab11a80e5aafb18ee64261432833468b13f90d686e96ad84e58a3f2116
read: full
read_parts: [§1–§8, Figs. 1–16, Table 1]
cites: [avnur-2000-eddies, hulgeri-2002-pqo]
cited_by: [raman-2004-pop]
retrieved: 2026-11-30
area: r11-architecture
```

The main paper behind the demonstration `raman-2004-pop`.

**Problem and contract.** A plan chosen from wrong cardinality estimates can be orders of
magnitude slow. POP checks estimates during execution and re-optimizes when a plan is
proven suboptimal, reusing the work done.

**How it works.**
- *Validity range* (§2.2): when the optimizer prunes plan P_alt in favour of P_opt with
  the same properties, it finds the input cardinality where their cost curves cross and
  narrows the range of each input edge. Real cost functions are thousands of lines, not
  smooth and not piecewise linear, so the crossing is found numerically: a modified
  Newton–Raphson, capped at 3 iterations, conservative (it never reports a false
  suboptimality; Fig. 5). Ranges are only against *structurally equivalent* plans (same
  edges: other join methods, swapped inputs), not other join orders, to avoid guesses
  about unseen correlations (theorem in §2.2).
- *CHECK operators* (§3, Table 1): lazy checks above materialization points (SORT, TEMP,
  hash-join build: no rework, results reused); lazy checks with an added materialization
  on the outer of a nested-loops join; eager checks (buffered, without compensation, with
  deferred compensation by an anti-join). Default: only the two lazy kinds; eager kinds
  are off because they may throw away arbitrary work.
- Partial results become temporary materialized views; the optimizer chooses by cost
  whether to reuse them, because a wrong join order may have built a huge result that is
  cheaper to discard (§2.3).
- At most 3 re-optimizations per query (§7).
- CHECK can watch other quantities than cardinality: "memory consumption, execution time,
  or even the overall system load" (§8).

**Results, with their conditions.** DB2 prototype.
- TPC-H Q10 with a parameter marker (Power3 375 MHz, 3 GB): POP stays within 2× of the
  plan chosen with correct estimates over all selectivities, and up to about 4× faster
  than the plan without POP (Fig. 11).
- Overhead of lazy checks with re-optimization: about 2–3% (Fig. 12); of added
  materializations on nested-loops outers: under 3% (Fig. 13).
- Real workload (department of motor vehicles, 39 queries, 7.4 GB, 8-way Power4): 22
  queries faster, **17 slower** ("slight to moderate"); speed-ups up to almost two orders
  of magnitude, worst regression 5× (Figs. 15–16). Causes given: better estimates after
  re-optimization picked a worse plan because two errors had cancelled before, and an
  over-eager cost model for reuse. The longest query fell from over 20 to under 5 minutes.

**Limits.** Cardinality only in the prototype; validity ranges miss crossings with other
join orders; counters need global synchronization on parallel systems (§7).

**Takeaways for Everygraph.**
- Confirms T11, now on the main paper: a plan's validity range comes from the crossings
  of cost curves. POP needs a numeric root-finder because its costs are not piecewise
  linear; Everygraph's one-parameter, piecewise-linear arms make the crossings exact. This
  is a reason to keep them that way (T11 already says so).
- Qualifies T12. Run-time re-planning has a real regression risk even when each check is
  sound: 17 of 39 real queries got slower, one 5×. So: (a) adapt only at points with no
  rework (POP's lazy checks at materialization points = our pass boundaries, the
  "moments of symmetry" of `avnur-2000-eddies`); (b) cap the number of switches per run
  (POP: 3); (c) switch only when the measured rate is outside the plan's validity range,
  not on any difference; (d) log each switch (T12 already says so). Everygraph's re-plans
  change only physical choices whose results are identical, so the risk is time, never
  bits.
- The "distress" event of T12 (memory near the budget) is the same mechanism as a CHECK
  on memory consumption, which POP names as an extension (§8).

**Safe claims and do-not-claim.** Safe: "POP's lazy checks cost about 2–3%; on 39 real
queries 22 got faster and 17 slower, worst 5× (Markl et al. 2004, Figs. 12, 15–16)." Do
not claim POP results on graph workloads.

**Citation leads.** Kabra–DeWitt 1998; LEO (Stillger et al. 2001); Babu et al.,
proactive re-optimization 2005 (queue, missing); Tukwila (Ives 2002).

**Decision proposed.** adopt validity ranges (T11); adopt the cap and the range test for
T12's switches.

## megiddo-2003-arc

```yaml
title: "ARC: A Self-Tuning, Low Overhead Replacement Cache"
authors: Nimrod Megiddo, Dharmendra S. Modha
year: 2003
venue: USENIX FAST 2003, pp. 115–130
doi: none (related: IEEE Computer 2004, 10.1109/MC.2004.1297303)
record: Crossref 10.1109/mc.2004.1297303 (Computer version)
fulltext: https://www.usenix.org/legacy/events/fast03/tech/full_papers/megiddo/megiddo.pdf
local: /home/tux/graphlab/papers/r11-architecture/2003-megiddo-arc.pdf sha256:e3c6ca6287121136051f159a34a18aa4cb01f4209326f789e1eae143b8862c33
read: partial
read_parts: [abstract, §III-D scan resistance, Table VIII]
retrieved: 2026-11-30
area: r11-architecture
cites: [oneil-1993-lruk, johnson-1994-2q]
cited_by: []
```

Read by a helper agent of this area. **Result.** Table VIII, SPC1-like trace (long
sequential scans mixed with random requests), 4 GiB cache: LRU 9.19% hits, ARC 20.00%,
the best offline fixed policy 20.11%. **For us.** Scan resistance for one-time scans;
a cyclic file longer than twice the cache gains nothing (inference). ZFS's ARC will not
make repeated passes cheaper. **Decision proposed.** reject.

## mohan-2021-coordl

```yaml
title: Analyzing and Mitigating Data Stalls in DNN Training
authors: Jayashree Mohan, Amar Phanishayee, Ashish Raniwala, Vijay Chidambaram
year: 2021
venue: PVLDB 14(5):771–784
doi: 10.14778/3446095.3446100
record: Crossref 10.14778/3446095.3446100
fulltext: https://www.vldb.org/pvldb/vol14/p771-mohan.pdf
local: /home/tux/graphlab/papers/r11-architecture/2021-mohan-coordl.pdf sha256:b19e3e98409b832acabd60e1000f24964ef53472fdb7988d086adfef052dc026
read: partial
read_parts: [§4.3.2, §4.4 and Fig. 10, §5.1 Eq. 1, §6.1 MinIO and Fig. 12, §7.1–7.2 cache-miss numbers]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [khan-2023-shade, dryden-2021-nopfs]
```

Read by a helper agent of this area; the coordinator of the area verified the two MinIO
sentences in the text copy (lines 912 and 919).

**Problem and contract.** Training reads every item once per epoch, for many epochs, from
a dataset larger than memory. Goal: the fewest storage reads per epoch.

**How it works.** MinIO: "items, once cached, are never replaced"; misses after the first
epoch are read from storage and not inserted, so "every epoch beyond the first gets
exactly as many hits as the number of items in the cache", and reads per epoch fall to
the dataset minus the cache. User-space cache, not a kernel policy. Eq. 1 of DS-Analyzer
predicts the fetch time per epoch from the cached fraction x:
T = D·x/C + D·(1 − x)/S (C the cache rate, S the storage rate).

**Results, with their conditions.** §4.3.2: with 35% of a 146 GiB dataset cacheable, the
ideal is 65% read per epoch; the Linux page cache read 85%. §7.2 (ShuffleNet on
OpenImages, 65% cacheable): MinIO 35% misses, DALI with shuffling 53%, DALI sequential
66%. The paper calls sequential access "a pathological case for the Linux LRU page
cache". Up to 1.8× faster training on one server.

**Limits.** Random order within an epoch; kernels of 2020, before MGLRU was common;
speedups mix I/O and preprocessing.

**Takeaways for Everygraph.**
- The direct precedent for a resident-prefix source: a fixed fraction held in an owned
  buffer charged to the ledger, the rest streamed (with direct I/O, so that it does not
  compete in the page cache). The bytes read per pass become exactly (1 − f)·D:
  deterministic and explainable.
- Eq. 1 is the shape of the cost per pass; for us the rates are CPU-bound costs per byte,
  measured, not drive rates (synthesis, design note 1).
- Over an ideal page cache with alternating scans, the saving in bytes is about zero; the
  gain must come from avoiding page-cache CPU work and copies. That is what E2 measures.

**Safe claims and do-not-claim.** Safe: "for pass-based access, a never-evict cache gives
exactly its size in hits per later pass; in their setup the Linux page cache missed about
20 points more than ideal." Do not claim this transfers unchanged to sequential order on
MGLRU kernels.

**Citation leads.** The DS-Analyzer technical report (their ref. 55); Quiver; NoPFS.

**Decision proposed.** adopt the resident-prefix design and the per-pass cost shape,
after experiment E2.

## nag-1998-memalloc

```yaml
title: Memory Allocation Strategies for Complex Decision Support Queries
authors: Biswadeep Nag, David J. DeWitt
year: 1998
venue: CIKM 1998, pp. 116–123
doi: 10.1145/288627.288647
record: Crossref 10.1145/288627.288647
fulltext: owner download (2026-11-30); a page scan with no text layer
local: /home/tux/graphlab/papers/r11-architecture/1998-nag-memalloc.pdf sha256:df9d3f06f6ec7d48fa895f7770397151f1cf9d90599285985115b6844bc4b8ee
read: full
read_parts: [all 8 pages, §1–§7, Figs. 1–12, read as page images (tesseract is not installed, so no OCR text was made); numbers below are read off bar charts and are approximate]
cites: []
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

**Problem and contract.** One query plan with several hash joins and a group-by gets a
fixed memory grant M, smaller than the sum of its operators' maximum needs. Split M among
the operators so that the query finishes soonest. The plan and its schedule are fixed
first ("two phase": optimize, then allocate memory), because putting memory into the
optimizer explodes the plan space and makes plans unstable (§2).

**How it works.**
- The schedule cuts a left-deep plan into *shelves*: sets of operator phases that run at
  the same time (Fig. 2). A hash join's build is in one shelf and its probe in the next,
  and the probe keeps the build's memory (no pre-emption; §3).
- Constraints: each operator gets between its minimum and maximum; each shelf's sum is at
  most M (Defs. 3.5–3.6).
- The cost of hybrid hash join and of hash aggregation is linear in the memory given,
  between minimum and maximum (cost model of Fig. 4; measured in Paradise, Figs. 5–6:
  observed time against memory is close to a straight line). The slope is the operator's
  *benefit* per page (Results 4.1–4.2).
- Four algorithms (§4):
  - EQUAL: per shelf, split the excess over the minimums equally.
  - BENEFIT: per shelf, give the excess to the operators with the steepest slope first.
  - LINEAR: one linear program over all operators and all shelves (maximize the sum of
    benefit × memory; simplex). Optimal for the model.
  - SMALL: per shelf, give the excess to the operators with the smallest maximum first
    (they tend to have the steepest slope, and they fill up and release memory soon).
- The slopes are calibrated per machine by least squares over 15 runs per operator type
  (§5.1).

**Results, with their conditions.** Paradise on a 200 MHz Pentium Pro, 128 MB RAM, a
32 MB buffer pool on purpose; random queries over 4, 6 and 8 tables of about 300,000
tuples; 10 queries per set, 5 runs each, geometric mean (§5.2).
- Order, best to worst, in all three sets: LINEAR, SMALL, EQUAL, BENEFIT (Figs. 7–9).
  Approximate times from the bars: 4 tables ≈ 155, 190, 300, 400 s; 6 tables ≈ 260,
  320, 450, 550 s; 8 tables ≈ 350, 420, 550, 680 s.
- BENEFIT, the greedy by slope, lost even to EQUAL. Cause (§5.3): it decides one shelf at
  a time; a join it starved in shelf i holds little memory, and one it fed in shelf i
  keeps that memory into shelf i+1, where a steeper join then cannot get it. Its memory
  utilization was the lowest (Figs. 10–12).
- The query's benefit function (Eq. 5) correlated negatively with time in every
  experiment, so the linear model ranked the allocations correctly.
- Allocation time: milliseconds, even for LINEAR.

**Limits.** One query; a uniprocessor; synthetic tables; costs assumed linear; no
pre-emption of memory between phases; sizes of intermediate results must be known (the
paper says SMALL is less sensitive to their errors). §6 extends LINEAR to shared-nothing
clusters on paper only.

**Takeaways for Everygraph.**
- This is the closest published work to the division of § 2.5, and it qualifies rule 2
  ("divide the rest greedily by saving per byte"). A greedy by slope is optimal only when
  there is *one* capacity constraint (a fractional knapsack). When holders live in
  different phases and some keep their memory from one phase into the next, there are
  several constraints, and a phase-by-phase greedy lost to equal shares here.
- Everygraph's holders are few and their savings are piecewise linear (§ 2.5 table), so
  the exact answer is a small linear program over (holder, phase), or simply a search over
  a small grid of divisions with the cost model. Either is microseconds. Keep the greedy
  only for the case where all holders live for the whole run.
- Calibrate slopes per machine by a least-squares fit over a few runs: the same method E3
  needs for C and B.

**Safe claims and do-not-claim.** Safe: "With linear costs, an LP division of memory beat
equal shares and a phase-by-phase greedy by benefit; the greedy was worst (Nag and DeWitt
1998, Figs. 7–9)." Do not quote the bar heights as exact numbers: they were read off the
figures.

**Citation leads.** Yu and Cornell 1993 (return on consumption, the basis of SMALL);
Mehta and DeWitt 1993 (memory for multiple query workloads); Davison and Graefe 1994
(memory-contention responsive hash joins); Zeller and Gray 1990 (adaptive hash join).

**Decision proposed.** adopt as a correction to T4's rule 2.

## neo4j-gds-2026-memest

```yaml
title: Neo4j Graph Data Science — memory estimation per algorithm and the memory guard
authors: Neo4j contributors
year: 2026
venue: software
code: https://github.com/neo4j/graph-data-science @ 76a1681e4b48523e5bd2f656bc6226dc4727cf4b (GPL-3.0 for third parties, LICENSE.txt)
record: https://github.com/neo4j/graph-data-science @ 76a1681e
read: code
read_parts: [memory-usage/src/main/java/org/neo4j/gds/mem/MemoryEstimateDefinition.java:20-25, MemoryEstimation.java:20-50, MemoryEstimations.java:180-400 (builder API, by grep), algo/src/main/java/org/neo4j/gds/scc/SccMemoryEstimateDefinition.java:20-56, applications/algorithms/machinery/src/main/java/org/neo4j/gds/applications/algorithms/machinery/DefaultMemoryGuard.java:40-92, counts by find and grep]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

**Problem and contract.** GDS runs graph algorithms on an in-memory projection inside the
Neo4j JVM. Before an algorithm runs, the memory guard checks its estimated memory against
a tracker of what other jobs hold, and refuses if it does not fit. Every algorithm can
also be called in "estimate" mode, which returns the estimate as a tree.

**How it works.**
- Each algorithm has a `MemoryEstimateDefinition` with one method, `memoryEstimation()`
  (`MemoryEstimateDefinition.java:22-25`). 48 files in `algo/` implement it (`find`).
- A `MemoryEstimation` has a description, nested components, and
  `estimate(GraphDimensions, Concurrency) -> MemoryTree` (`MemoryEstimation.java:31-49`).
  The tree gives a `MemoryRange` (minimum and maximum) per component.
- Estimates are built from the data structures' own estimation functions, not restated
  by hand. The SCC definition declares `perNode("index", HugeLongArray::memoryEstimation)`,
  `perNode("visited", Estimate::sizeOfBitset)`, two stacks, and a range per graph
  dimension for its work stack, whose upper bound its comment calls "very-very-very loose"
  (`SccMemoryEstimateDefinition.java:35-53`). The builder offers fixed, per-node,
  per-thread and per-dimension terms (`MemoryEstimations.java:225-400`).
- The guard (`DefaultMemoryGuard.java:62-91`): it computes the requirement from the
  estimate, the graph's dimensions and the concurrency, takes the minimum or the maximum
  of the range by a setting, and asks the tracker to reserve it. A `sudo` flag bypasses
  the check. An algorithm without an estimate logs "estimate not available … skipping
  guard" and runs (`:88-90`).

**Results, with their conditions.** Counts only: 48 estimate definitions in `algo/`;
the memory-usage module is 1,864 lines (`wc -l`). No accuracy measurement was read.

**Limits.**
- Estimates are ranges; loose upper bounds (SCC) make the guard refuse runs that would
  fit, or the minimum lets runs through that may not.
- A missing estimate skips the guard: a silent bypass of the budget.
- The estimate covers the JVM heap of the algorithm; the projection is already in memory.
  No out-of-core path.
- GPL-3.0 for third parties: ideas only, no code.

**Takeaways for Everygraph.**
- The closest precedent for Everygraph's declared memory per operation (T7 in the
  synthesis), and it answers engine.txt's finding that `cost.rs` restates each kernel's
  allocations by hand. Build the estimate from the containers the kernel uses (each
  per-node array type exposes its bytes per node; a frontier exposes its bound), so the
  estimate and the code cannot drift. Where: the bind step of the registry entry (A1).
  Cost: medium; it needs A4's single per-node array type first.
- A range, not a point: Everygraph's `Estimate` already has `low`/`high` (P-7). GDS shows
  that the guard must say which end it uses.
- Never skip the guard when an estimate is missing: make the estimate a required part of
  the registry entry (DataFusion-style required method). GDS's skip is the failure mode
  Everygraph's promise forbids.
- Cheapest test: re-express PageRank's and SCC's arms as compositions of their
  containers' estimates; compare with `Budget::peak` on the oracle corpus, as
  `tests/planner.rs` (`the_plan_bounds_what_runs_reserve_on_real_graphs`) already does.

**Safe claims and do-not-claim.** Safe: "Neo4j GDS declares a memory estimate per
algorithm, composed from its data structures' estimates, and guards runs with it; an
algorithm without an estimate skips the guard (@ 76a1681e)." Do not claim GDS estimates
are accurate, or that GDS bounds memory out of core.

**Citation leads.** The GDS manual's "Memory estimation" page; r6-systems' cards on GDS
as a competitor.

**Decision proposed.** adopt: estimates composed from container estimates, required in
every registry entry, never skipped.

## networkit-2026-algorithm-base

```yaml
title: NetworKit Algorithm and Centrality base classes, module layout and Cython bindings
authors: NetworKit contributors
year: 2026
venue: software
code: https://github.com/networkit/networkit @ 0c622017978899c9e8dfc052ee16ae62d935990d (MIT)
record: https://github.com/networkit/networkit @ 0c622017; paper Crossref doi:10.1017/nws.2016.20, arXiv:1403.3005
read: code
read_parts: [include/networkit/base/Algorithm.hpp:9-40, include/networkit/centrality/Centrality.hpp:18-126, networkit/cpp/centrality/Centrality.cpp:22-60, networkit/base.pyx:21-60, networkit/base.pxd:6-10, networkit/centrality.pyx:40-46, 2599-2649, include/networkit/centrality/ForestCentrality.hpp:21-31]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Read by a helper agent of this area; the coordinator of the area checked `Algorithm.hpp:9-35` (`hasRun`, `run()`, `assureFinished()`).

**Problem and contract.** An algorithm subclasses `Algorithm`, implements `run()` and sets
`hasRun` (`Algorithm.hpp:9-20`); `assureFinished()` throws if `run()` was not called
(`:27-35`). Inputs go to the constructor; results come from accessors after `run()`.

**How it works.** `Centrality` stores score vectors and gives `scores()`, `ranking()`,
`score(v)`, `maximum()`, `centralization()` (`Centrality.hpp:47-120`). 34 module
directories under `networkit/cpp/`; public headers in `include/networkit/<module>/`;
tests beside each module. Registration is one CMake source line. Python bindings are
hand-written Cython, one `.pyx` per module; `run()` releases the GIL (`base.pyx:46-50`).
The result type is per class: scores, a `Partition`, a tree.

**Results, with their conditions.** About 94 headers derive from `Algorithm` or
`Centrality` (grep). Commit `1c4cfa1e` (ForestCentrality): implementation 261 lines,
registration 1 CMake line, tests 55, bindings 52. Commit `48c53920` (Steiner tree,
2026-11): 361, 1, 382, 80. Commit `710b0d0a` (a new module): 1,177 implementation,
1,569 tests, bindings deferred. The binding tail is 20–30% of the implementation, by
hand, for every algorithm.

**Limits.** Stateful `run()`; some classes refuse a second run (`ForestCentrality.hpp:
21`). No memory or time metadata, no registry, so names and parameters cannot be
enumerated. Templating on the graph type arrived late (commits 5d602e69, 1a7860c2,
7b74f6af).

**Takeaways for Everygraph.**
- Put derived helpers (ranking, top-k, maximum) on the shared per-node-column result
  type, once, not on each operation.
- Reject the stateful object model; keep `run(source, parameters) -> result`.
- Generate bindings from a registry's parameter schema; NetworKit's 50–80 hand-written
  Cython lines per algorithm are the tail to avoid.

**Safe claims and do-not-claim.** Safe: "NetworKit algorithms follow
constructor–run–accessor with a hasRun guard; each needs about 50–80 hand-written Cython
lines (1c4cfa1e, 48c53920)." Do not claim that NetworKit has a registry or a planner.

**Citation leads.** Staudt, Sazonovs, Meyerhenke, Network Science 2016
(doi:10.1017/nws.2016.20); NetworKit templating pull requests #1449, #1571, #1584.

**Decision proposed.** adopt the result helpers on a typed result; reject the object
model and hand-written bindings.

## oneil-1993-lruk

```yaml
title: The LRU-K Page Replacement Algorithm for Database Disk Buffering
authors: Elizabeth J. O'Neil, Patrick E. O'Neil, Gerhard Weikum
year: 1993
venue: SIGMOD 1993, pp. 297–306
doi: 10.1145/170035.170081
record: Crossref 10.1145/170035.170081
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/1993-oneil-lruk.pdf sha256:009e3b51298ed6188f2fec5e07015a46896a528e0ab96881ebf21e5fc1bb9922
read: full
read_parts: [§1–§5, Fig. 2.1 pseudocode, Tables 4.1–4.3, references]
retrieved: 2026-11-30
area: r11-architecture
cites: [chou-1985-dbmin, sacco-1982-hotset]
cited_by: [johnson-1994-2q, megiddo-2003-arc]
```

**Problem and contract.** LRU keeps a page for a long time after one reference, so it
cannot tell frequently used pages from rarely used ones (Example 1.1: B-tree leaves
against record pages) and lets one-time scans flush hot pages (Example 1.2). LRU-K ranks
pages by their backward K-distance, the time back to the K-th most recent reference.

**How it works.**
- Victim = the page with the largest backward K-distance; pages with fewer than K
  references (distance ∞) go first, with LRU among them (Def. 2.2).
- *Correlated Reference Period* (§2.1.1): references within a short time-out (about 5 s)
  count as one, and a new page is not dropped inside it.
- *Retained Information Period* (§2.1.2): the history HIST(p) is kept for pages that are no
  longer in memory (about 200 s, from the Five Minute Rule), otherwise a page referenced
  at intervals just above its residence time is never seen twice.
- Fig. 2.1 gives the pseudocode; a search tree finds the victim in practice.
- Optimality (§3): under the *independent reference model* (each page has a fixed
  reference probability), LRU-K is the best rule given the last K references; the
  expected cost with m buffers is below any other rule's with m − 1 buffers (Theorem 3.3,
  proof in the technical report).

**Results, with their conditions.** Simulation of a prototype buffer manager.
- Two pools (100 hot, 10,000 cold pages, alternating references; Table 4.1): at B = 60
  buffers LRU-2 hits 0.291; LRU-1 needs about 140 buffers for the same ratio, so
  B(1)/B(2) = 2.3. LRU-3 is closer to the optimum A0, but adapts more slowly.
- Zipf 80-20 over 1,000 pages (Table 4.2): smaller gains (milder skew).
- One-hour OLTP trace of a bank, about 470,000 references to a 20 GB CODASYL database
  (Table 4.3): LRU-2 more than doubles the hit ratio of LRU-1 at ≤ 600 buffers; at 1,400
  buffers (the Five-Minute-Rule size) B(1)/B(2) = 1.5; above about 3,000 the policies tie.

**Limits.** The optimality result rests on the independent reference model. A cyclic scan
breaks it completely: every page has the same reference interval, longer than the cache.
In such a scan each page is evicted before its second reference, so LRU-K behaves as LRU
and keeps nothing (our inference; the paper does not test cyclic scans). History for
non-resident pages costs memory the paper leaves open (§5).

**Takeaways for Everygraph.** It does not address our case, where the scanned file is the
working set. Relevant only if a cache ever holds hot lists beside a scan (for example
point queries beside a streamed kernel). Then the two ideas worth copying are the
correlated-reference time-out and the retained history, not K > 2.

**Safe claims and do-not-claim.** Safe: "LRU-K resists one-time scans and, under the
independent reference model, is optimal given the last K references (O'Neil et al. 1993,
§3)". Do not claim it helps cyclic scans larger than the cache.

**Decision proposed.** reject for this problem (confirmed by the full read).

## pang-1993-pphj

```yaml
title: Partially Preemptible Hash Joins
authors: HweeHwa Pang, Michael J. Carey, Miron Livny
year: 1993
venue: SIGMOD 1993, pp. 59–68
doi: 10.1145/170035.170051
record: Semantic Scholar 241cfb755f29a206819739c8e507fde39371584c
fulltext: not obtained (missing.md)
local: none
read: secondary
read_parts: [described in davison-1994-mcrhj §3]
cites: []
cited_by: [pang-1993-sort, zhang-1997-mergesort, davison-1994-mcrhj]
retrieved: 2026-11-30
area: r11-architecture
```

Known only through Davison and Graefe 1994: a hash join that adapts to memory loss by
spilling whole partitions and to memory gain by restoring them, with priority spooling;
restoration gave the largest gain. It is the origin of partition-level residency, whose
time falls in steps (dageville-2002-oracle Fig. 2). Cite only through the secondary
source until the full text is read. **Decision proposed.** monitor.

## pang-1993-sort

```yaml
title: Memory-Adaptive External Sorting
authors: HweeHwa Pang, Michael J. Carey, Miron Livny
year: 1993
venue: VLDB 1993, pp. 618–629
doi: none
record: Semantic Scholar 2e8b99e1c07b4ef63606cc983b736f24f0de72e0
fulltext: https://www.vldb.org/conf/1993/P618.PDF (copy fetched by the earlier review)
local: /home/tux/graphlab/papers/io-memory/1993-pang-memory-adaptive-sort.pdf sha256:e69831ecf8e8d8ea09a670d2acc306ad0dc6a7cc5f1beaf9c92befe0480c7268
read: partial
read_parts: [§1–§3, start of §5.2–5.3, Tables 6–7, §7]
cites: [pang-1993-pphj]
cited_by: [zhang-1997-mergesort, davison-1994-mcrhj]
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area.

**Problem and contract.** The system takes memory from a running external sort and gives
it back; the sort keeps running.

**How it works.** In the split phase, replacement selection can release memory at once;
quicksort must finish its run first. In the merge phase: suspension, MRU paging of input
buffers, or dynamic splitting of a merge step into sub-steps that fit, combined again when
memory returns.

**Results, with their conditions.** Simulation. With fixed memory, response time is flat
from 0.6 MB until 20 MB, where it drops suddenly because the relation then sorts in
memory (Table 6 text): a cliff. Under fluctuating memory, dynamic splitting 178 s, paging
228 s, suspension 307 s (Table 7, quicksort with naive merge). Adaptation delay under
1 ms.

**Takeaways for Everygraph.** Evidence that "flat, then a drop at full fit" is structural
for algorithms that only gain from memory when everything fits. Splitting work into units
that fit is the shape O1 copies: resident blocks and streamed blocks.

**Safe claims and do-not-claim.** Safe: "in simulation, dynamic splitting beat paging and
suspension." Do not claim real-system measurements.

**Decision proposed.** monitor (background on the cliff mechanism).

## polars-2026-ooc

```yaml
title: Polars polars-ooc — memory manager, memory grants and spill tokens
authors: Polars contributors
year: 2026
venue: software
code: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2 (MIT)
record: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2
read: code
read_parts: [crates/polars-ooc/src/lib.rs:1-49, memory_grant.rs:1-67, dirty_limit.rs:1-66, global_alloc.rs:1-103, memory_manager.rs:1-330, 400-560, spill_context/stats.rs:484-530, crates/polars-config/src/lib.rs:72-110, 425-450, 857-890, crates/polars-stream/src/nodes/joins/equi_join/build.rs:225-335, crates/polars-stream/src/nodes/joins/tuning.rs:1-185, crates/polars-python/src/c_api/allocator.rs:1-15]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Read by a helper agent of this area; the coordinator of the area verified
`memory_grant.rs:17-45` and `tuning.rs:168-180` (the helper gave a wrong path for the
latter).

**Problem and contract.** The streaming engine keeps the process under one budget:
the smaller of 0.8 × total memory and `POLARS_OOC_MEMORY_BUDGET_MB`
(`polars-config/lib.rs:83-86, 429-435`). Spilling and prefetch are lossless.

**How it works.**
1. Measured usage and spilling. Python Polars installs a counting global allocator
   (`polars-python/src/c_api/allocator.rs:7-8`; error bound 4 MiB × threads,
   `global_alloc.rs:5-20`). Operators wrap buffered data as spill tokens in a spill
   context (`lib.rs:22-38`). At safe points the manager spills while usage plus
   reservations exceed the budget (`memory_manager.rs:68-90, 122-159`); `reserve(bytes)`
   spills until the work fits (`:186-208`). Prefetch reloads spilled values while usage is
   below half the budget (`:92-101`). The victim context is chosen by Thompson sampling
   (`:400-422`; `stats.rs:484-530`).
2. Grants for unspillable work. `MemoryGrant::take(wanted, f)` grants
   `min(wanted, f × free)` of a pool of 0.75 × budget, never waits, may grant 0, and frees
   on drop (`memory_grant.rs:17-42`, verified).
- Partial residency in the hash join: the build asks for
  `min(table bytes, 2/3 × grant pool)` (`build.rs:248-254`), picks a partition count
  from the budget, and keeps resident the longest prefix of partitions, in partition
  order, whose bytes fit the grant (`tuning.rs:168-180`, verified); the rest is stored.
- Sizes are chosen at run time, when the build side is complete.

**Results, with their conditions.** None found in code or docs.

**Limits.** Grants depend on concurrent grants at call time; victim choice is random.
Results stay correct because spilling is lossless, but times and spill patterns are not
reproducible. A hard out-of-memory threshold aborts the process (`global_alloc.rs:76-89`).
Core 894 lines; the whole crate 3,895.

**Takeaways for Everygraph.**
- The closest code to the owner's request: a grant that is a fraction of what is free,
  and a join that keeps the prefix of partitions that fits the grant. For us: a resident
  prefix of adjacency blocks that fits the grant, the rest streamed. Where: the planner
  and a hybrid source (synthesis, design note 1). Licence: MIT, ideas only.
- Unlike Polars, compute the grant at plan time from the budget and the index, never
  from live free memory, and pick victims in a fixed order. Then the plan and its times
  are reproducible, and results are bit-identical as long as both paths hand out the
  same lists.
- The helper's predicted gain for a resident fraction (">1.5× at 75%") is not supported:
  on Friendster PageRank the whole in-RAM run is only 1.35–1.47× faster than the stream
  (synthesis, design note 1). The test is E2.

**Safe claims and do-not-claim.**
- Safe: "Polars (code @ 96bfd1f) has a global memory budget with lossless spilling, and
  grants of min(wanted, fraction × free); its hash join keeps resident the partitions
  that fit the grant."
- Do not claim priorities, fair shares, determinism, documented defaults, or any
  performance number.

**Citation leads.** Polars pull requests that introduced `polars-ooc` and `MemoryGrant`;
hybrid hash join (DeWitt et al. 1984; Shapiro 1986).

**Decision proposed.** experiment: the resident-prefix source with a plan-time grant
(E2), then adopt if the time curve is close to linear in the resident fraction.

## polars-2026-plugins

```yaml
title: Polars expression plugins, and the wiring tail of a built-in expression
authors: Polars contributors
year: 2026
venue: software
code: https://github.com/pola-rs/polars @ 96bfd1f73e2255f0dc40132d095c33536ebd9af2 (MIT); https://github.com/pola-rs/pyo3-polars @ e1f2272507b584d6d26f536c34a8fa73f23e56bd (MIT, archived 2025-07-28, vendored into polars/pyo3-polars)
record: same repositories and commits; no paper
read: code
read_parts: [polars/pyo3-polars/pyo3-polars-derive/src/lib.rs:84-343, attr.rs:10-59, crates/polars-ffi/src/version_0.rs:9-13, 202-215, crates/polars-plan/src/plans/aexpr/function_expr/plugin.rs:17-60, 101-109, 134-281, py-polars/src/polars/plugins.py:24-106, crates/polars-python/src/functions/misc.rs:18-45, pyo3-polars example expression_lib (expressions.rs:28-241, date_util.py:14-32)]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Read by a helper agent of this area; the coordinator of the area checked commit `6ac1e79`
with `git show --stat` (18 files, 234 insertions).

**Problem and contract.** A plugin is a Rust function over columns marked
`#[polars_expr(output_type = …)]` or with an output-type function (`attr.rs:25-52`). The
macro exports C symbols for the call and for the output field, catches panics
(`lib.rs:205-300`), and data crosses as the Arrow C data interface (`version_0.rs:9-13`).
The host loads the library, reads a version symbol and refuses unknown major versions
(`plugin.rs:101-109`).

**How it works.** From Python, `register_plugin_function` builds an expression with
capability flags (`is_elementwise`, `changes_length`, `returns_scalar`, …;
`plugins.py:24-36`) that map onto the planner's function flags
(`polars-python/src/functions/misc.rs:37-45`). The output type is known before the
plugin runs. A plugin cannot add optimizer rules or plan nodes, and declares no memory
or cost.

**Results, with their conditions.**
- A plugin function in the example: about 40 lines in 3 files (commit `870da1e` of
  pyo3-polars, minus its macro change).
- A built-in expression, commit `6ac1e79` ("str.from_code_point"): implementation 22
  lines in 1 file; enum and plan wiring 18 lines in 6 files; Python bindings 67 lines in
  5 files; SQL 9; docs 30; tests 91. In all 234 lines in 18 files for a 22-line kernel.

**Limits.** Plugins see materialized columns, declare only an output type and flags, and
must be rebuilt on an FFI major change; unsafe plugin code can still crash the host.

**Takeaways for Everygraph.**
- `6ac1e79` is measured evidence that enum dispatch spreads one function over many files
  even in a mature Rust project. Everygraph's `Operation` enum has the same shape (each
  operation is named in 8 files; synthesis, design note 2).
- Capability flags as plain booleans that the planner reads; the result schema known
  from the parameters before the run.
- Third-party plugins: not before 0.1. A graph handle across an FFI is harder than
  columns, because the `Source` trait is generic.

**Safe claims and do-not-claim.** Safe: "Polars plugins declare an output type and
planner flags, not memory; a built-in Polars expression touched 18 files for a 22-line
kernel (6ac1e79)." Do not claim that plugins are safe or that their ABI is stable.

**Citation leads.** The Polars plugins tutorial (M. Gorelli); Polars IO plugins
(`crates/polars-io/src/io_plugin_ffi.rs`, not read); the Arrow C data interface.

**Decision proposed.** adopt capability flags and the output schema known before the
run; defer third-party plugins until after 0.1.

## raman-2004-pop

```yaml
title: Progressive Optimization in Action (demonstration of POP)
authors: Vijayshankar Raman, Volker Markl, David Simmen, Guy Lohman, Hamid Pirahesh
year: 2004
venue: VLDB 2004 (demonstration), pp. 1337–1340
doi: none from an API (the main paper is SIGMOD 2004, doi 10.1145/1007568.1007642)
record: Crossref 10.1145/1007568.1007642 (main paper)
fulltext: https://www.vldb.org/conf/2004/DEMP22.PDF
local: /home/tux/graphlab/papers/r11-architecture/2004-raman-pop-demo.pdf sha256:22b4ac1d94ae0dd6765c52294acd1aa464db1e23328e3ae63aae22b42bde99e1
read: full
read_parts: [the 4-page demonstration; the SIGMOD paper is read in full in markl-2004-pop]
cites: [markl-2004-pop]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. When the optimizer prunes one plan in favour of another, it finds the cardinality
where their cost curves cross; these crossings give each plan a validity range. CHECK
operators compare the actual cardinality with the range and trigger re-optimization.
**For Everygraph:** a validity range over the budget ("this plan stays best between a and
b GiB") is cheap for a closed-form, one-parameter model, and `explain` can print it: the
user then sees where the next cliff is. A run-time CHECK on bytes per second or on
iterations can trigger the kohn-2018-adaptive switch. The SIGMOD paper's results are in `markl-2004-pop`
(read in full 2026-11-30), including its 17 regressions out of 39 real queries. **Decision proposed.** adopt budget validity ranges in `explain`.

## sacco-1982-hotset

```yaml
title: A Mechanism for Managing the Buffer Pool in a Relational Database System Using the Hot Set Model
authors: Giovanni Maria Sacco, Mario Schkolnick
year: 1982
venue: VLDB 1982, pp. 257–262
doi: none
record: none from APIs (Crossref returns only the TODS 1986 follow-up, 10.1145/7239.7336)
fulltext: https://www.vldb.org/conf/1982/P257.PDF
local: /home/tux/graphlab/papers/r11-architecture/1982-sacco-hotset.pdf sha256:6c9b6f82b0b70f47f879710fe5c37e67c31e764e0506ed2fc0d2fd3182f73bc8
read: partial
read_parts: [§1, §2, §3 mechanism, Figs. 1–4 as described in the text]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [chou-1985-dbmin, oneil-1993-lruk]
```

Read by a helper agent of this area.

**Problem and contract.** Under LRU, a process that cycles through more pages than the
buffer holds faults on every reference ("internal thrashing").

**How it works.** The optimizer predicts a hot set size, the largest "hot point" (a jump
in faults against buffer size) below the available buffer; each process gets its own LRU
chain capped at it.

**Results, with their conditions.** Figures 1–3 (System R queries, 20-page buffer) show
faults jumping at hot points. Figure 4 shows the best join order changing with the
buffer size (5,000 against 44,000 units for one plan below 10 frames).

**Limits.** The hot points are an artefact of LRU (Chou and DeWitt's critique).

**Takeaways for Everygraph.** LRU over a cyclic scan gives exactly the cliff the owner
wants to avoid: no hits until the whole loop fits. The plan and its memory grant must be
chosen together.

**Safe claims and do-not-claim.** Safe: "plan cost depends on the memory grant; an LRU
cyclic set larger than the buffer faults on every reference." Do not quote throughput
numbers (not read).

**Citation leads.** Sacco and Schkolnick, TODS 1986 (missing.md).

**Decision proposed.** adopt the principle (choose plan and grant together).

## spark-2026-aqe-docs

```yaml
title: Spark SQL performance tuning: adaptive query execution (documentation, 4.3.0)
authors: Apache Spark project
year: 2026
venue: spark.apache.org documentation
doi: none
record: https://spark.apache.org/docs/latest/sql-performance-tuning.html
fulltext: https://spark.apache.org/docs/latest/sql-performance-tuning.html
local: /home/tux/graphlab/papers/r11-architecture/2026-spark-sql-performance-tuning-4.3.0.html sha256:56c3360ba2a692d52f99acd1fb1045501f25e77fc4c9e3e242555f5089e23c8e
read: full
read_parts: [the AQE section]
cites: []
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area. AQE is on by default since 3.2.0. Each adaptive rule is named, has documented
thresholds (coalescing toward 64 MB; skew when a partition is over 5× the median and over
256 MB) and can be switched off. For Everygraph: every run-time adaptation needs a name,
a threshold in the documentation, and an off switch (`Force` exists for plan-time
choices). **Decision proposed.** monitor.

## switakowski-2012-pbm

```yaml
title: From Cooperative Scans to Predictive Buffer Management
authors: Michał Świtakowski, Peter Boncz, Marcin Zukowski
year: 2012
venue: PVLDB 5(12):1759–1770
doi: 10.14778/2367502.2367515
record: Crossref 10.14778/2367502.2367515
fulltext: https://vldb.org/pvldb/vol5/p1759_michalswitakowski_vldb2012.pdf
local: /home/tux/graphlab/papers/r11-architecture/2012-switakowski-pbm.pdf sha256:aeb9a0308948e26a032681e2833cbddb85aab2489a01ca5f2360d5120294f4d5
read: partial
read_parts: [§1, §3 PBM, §4.1 microbenchmarks (buffer size, I/O bandwidth)]
retrieved: 2026-11-30
area: r11-architecture
cites: [belady-1966-min, zukowski-2007-cscans]
cited_by: []
```

Read by a helper agent of this area.

**Problem and contract.** Approximate the optimal policy for scans without changing their
order.

**How it works.** A page's priority is its estimated time of next use (distance to each
scan's cursor over the scan's speed); evict the page needed last, in groups.

**Results, with their conditions.** Fig. 11 (8 streams, about 1,550 MB of data, buffer
10–100%): LRU falls clearly below 80% buffer; PBM and cooperative scans stay nearly flat
down to 40%; at 10% PBM falls to LRU's level. Above about 2 GB/s of I/O the policies
converge, because the system is CPU-bound.

**Limits.** Multi-stream, Vectorwise.

**Takeaways for Everygraph.** For one cyclic scan the next-use time is exact, and PBM
reduces to keeping what lies farthest behind the cursor: MRU, which is a pinned set. The
bandwidth result matches our own: on Friendster, drive reads fell from 123 to 68 GB and
time only from 51.0 to 46.8 s (synthesis, design note 1). Once the drive is fast, the
policy that saves bytes saves little time; CPU per byte decides.

**Safe claims and do-not-claim.** Safe: "known future positions make near-optimal
replacement practical; policy gains vanish when the system is CPU-bound." Do not claim
gains at a 10% buffer.

**Decision proposed.** adopt as an argument (deterministic next use = pinning for one
scan).

## velox-2026-arbitration

```yaml
title: Velox SharedArbitrator, memory pool hierarchy and operator reclaim
authors: Velox contributors
year: 2026
venue: software
code: https://github.com/facebookincubator/velox @ c0bcd46019cb186706b03e095280bd7da6ec18e7 (Apache-2.0)
record: https://github.com/facebookincubator/velox @ c0bcd46019cb186706b03e095280bd7da6ec18e7
read: code
read_parts: [velox/common/memory/SharedArbitrator.h:1-716, SharedArbitrator.cpp:453-500, 528-766, 767-1117, 1227-1532, ArbitrationParticipant.cpp:125-340, MemoryArbitrator.cpp:234-300, exec/OrderBy.cpp:79-97, exec/HashAggregation.cpp:623-680, exec/HashBuild.cpp:1349-1420, common/memory/MemoryAllocator.cpp:215-240, common/caching/AsyncDataCache.h:860-882, docs/develop/memory.rst:1-700]
retrieved: 2026-11-30
area: r11-architecture
cites: [Pedreira et al. 2022, Velox (no card; docs/research/sota-io-memory.md)]
cited_by: []
```

Read by a helper agent of this area; the coordinator of the area spot-checked
`SharedArbitrator.cpp:1227-1242`.

**Problem and contract.** Many queries share one process. Each query's root pool has a
capacity and a maximum capacity; the sum of capacities stays within the arbitrator's
capacity (`SharedArbitrator.h:45-51`). When a pool needs more, the arbitrator grows it
from free capacity, takes back unused capacity from others, makes others spill, or
aborts a query. Spilling is lossless; an abort fails the query.

**How it works.**
- Two numbers per query: capacity (granted) and used (reserved within it). Unused
  capacity above a kept headroom of `min(0.25 × capacity, 128 MB)` is reclaimable without
  any data movement (`ArbitrationParticipant.cpp:171-186`).
- Growth is demand-driven, not fair: a request asks for `max(request, capacity)` while
  `2 × capacity ≤ 512 MB`, then `max(request, 0.25 × capacity)`
  (`ArbitrationParticipant.cpp:192-213`). Older queries are served first when others
  wait (`SharedArbitrator.cpp:736-742`).
- On refusal (`SharedArbitrator.cpp:846-936`): grow from free capacity; then take back
  unused capacity of every pool, the cheap path (`:1227-1242`, verified); then, with
  global arbitration, queue the request and spill victims in parallel, grouped by size,
  ordered by priority and reclaimable bytes (`:541-591`, `:1255-1344`); after half the
  maximum arbitration time (default 5 min) switch to abort, youngest query first
  (`:641-708`, `:1042-1052`).
- Operators reclaim coarsely: `OrderBy::reclaim` and `HashAggregation::reclaim` spill
  their whole state and ignore the target (`OrderBy.cpp:79-97`,
  `HashAggregation.cpp:623-680`).
- The file cache lives in the slack: the query limit is set below the allocator limit,
  and a failed allocation evicts cache pages and retries (`MemoryAllocator.cpp:225-233`,
  `AsyncDataCache.h:868-877`).
- Every decision is made at run time.

**Results, with their conditions.** None in code or docs.

**Limits.** The developer documentation is partly stale (memory.rst:577-628 describes a
`handleOOM` that the code no longer has). Victim choice depends on timing and wall-clock
thresholds. Reclaim is all-or-nothing per operator. About 4,700 lines of C++ for
multi-tenant servers.

**Takeaways for Everygraph.**
- Split a holder's entry into "granted" and "in use", and take back granted-but-unused
  bytes first, with no callback. Then ask reclaimable holders (cache, raw copy, resident
  adjacency) to drop bytes; for us dropping means freeing bytes that can be read again,
  not writing to disk. Where: `everygraph-core` `Budget`, a `Reclaim` hook on holders.
  Risk: reclaim during a parallel phase needs a safe point (Velox's non-reclaimable
  sections, memory.rst:676-685).
- A cache in the slack, evicted on any refused reservation, uses leftover memory without
  a regime change.
- Velox shows that timing-dependent victim choice is acceptable only because reclaim is
  lossless. Everygraph must keep the same rule: reclaim changes time, never the bytes a
  kernel sees. Prefer a fixed victim order for reproducible times.
- Cheapest falsifiable test: force reclaims of the cache or raw copy at random safe
  points during PageRank and BFS, compare result hashes (must be identical).

**Safe claims and do-not-claim.**
- Safe: "Velox arbitrates query capacity at run time: unused capacity first, then
  spilling, then abort of the youngest low-priority query (code @ c0bcd46)."
- Do not claim that Velox divides memory fairly (the docs say so; the code does not), or
  that it aborts the largest query (stale docs). Do not quote any performance number.

**Citation leads.** Pedreira et al., "Velox: Meta's unified execution engine", PVLDB 15
(2022), local copy `/home/tux/graphlab/papers/io-memory/2022-pedreira-velox.pdf`;
Prestissimo and Gluten use this arbitrator.

**Decision proposed.** reject a port (multi-query, heavy). experiment with two ideas:
granted/used split with free-first reclaim, and a cache in the slack evicted on refusal.

## wolf-2018-robustness

```yaml
title: Robustness Metrics for Relational Query Execution Plans
authors: Florian Wolf, Michael Brendle, Norman May, Paul R. Willems, Kai-Uwe Sattler, Michael Grossniklaus
year: 2018
venue: PVLDB 11(11), pp. 1360–1372
doi: 10.14778/3236187.3236191
record: Crossref 10.14778/3236187.3236191
fulltext: https://kops.uni-konstanz.de/server/api/core/bitstreams/7b3bdccd-e3f8-4584-861e-ee0f43e09dd0/content (KOPS repository copy)
local: /home/tux/graphlab/papers/r11-architecture/2018-wolf-robustness-metrics.pdf sha256:4d32f41b622c051f1cb9b2bfbd155087f4cddbea68dee4755a9a5642766a0997
read: full
read_parts: [§1–§7, Defs. 1–14, Theorems 1–2, Figs. 1–12, Tables 1–2]
retrieved: 2026-11-30
area: r11-architecture
cites: [hulgeri-2002-pqo, leis-2015-optimizers, dutt-2014-bouquets]
cited_by: []
```

Found via the coordinator's citation graph (score 27, 9 seeds).

**Problem and contract.** Pick a plan that stays good when the cost model's inputs are
wrong, using only quantities available at optimization time.

**How it works.**
- A parametric cost function (PCF) is the plan's cost as a function of one uncertain
  input (a cardinality or a selectivity on one edge) (Def. 5).
- Three metrics (§4): the sum over edges of the PCF's slope at the estimate, weighted by
  how error-prone the edge is (cardinality-slope); the same against selectivity
  (selectivity-slope, weights by the edge's maximum output); the integral of the PCF
  between a lower and an upper bound (cardinality-integral, which trades cost against
  robustness).
- Three consistency requirements for any robustness metric (§3): the chosen plan's error
  factor beats the estimated optimum's; it dominates the candidates; the metric bounds the
  error factor from above.
- Selection (§5): enumerate the k cheapest plans (k = 500), keep those within λ = 1.2 of
  the estimated optimum for the slope metrics, and run the one with the smallest metric.

**Results, with their conditions.** Own dynamic-programming join optimizer and
main-memory engine, 2-socket Xeon E5-2660 v3, median of 101 runs. Join Order Benchmark
(31 pure join queries, movie id limited to 100,000): best speedup 1.47 (slope) and 1.83
(selectivity-slope and integral); worst regressions 2.98 (one query) and 1.52 (§6.1,
Fig. 9). The chosen plan reduces the cost error factor in 29–30 of 31 queries (Fig. 10).
Synthetic chain, cycle, snowflake and random 10-table joins: better total time than the
estimated optimum for all three metrics. Optimization overhead small relative to
execution (Table 1).

**Limits.** Join order under cardinality errors only; one optimizer and engine; the edge
weights (1 for m:n joins, 0 otherwise) are set by hand; regressions exist.

**Takeaways for Everygraph.**
- Our planner has exact sizes but uncertain *rates* (per-entry cost, drive rate, CPU cost
  per byte; synthesis § 2.3). The same method transfers with the rate as the parameter:
  among plans within λ of the estimated best (λ = 1.2 here, as in "cost-stable plans"),
  prefer the one whose estimated time is least sensitive to the uncertain rate. Example:
  between a plan that needs the drive at 7 GB/s and one that does not, prefer the second
  when their estimates are close. This is AniPQO's "one plan within a few percent over a
  wide interval" (`hulgeri-2003-anipqo`) made computable from one plan.
- The three consistency requirements give E1 (the planner sweep) a precise pass/fail
  form once E3 gives measured times.
- Where: `planner/mod.rs` choice of threads, tier and regime; `document.rs` could print
  the slope as "sensitivity to drive rate". Cost: small (the cost arms are closed-form, so
  the slope is a derivative). Licence: idea. Alternative: always take the estimated
  optimum (today).
- Test: E1 with the drive rate swept ±50%; count plans whose choice flips and the worst
  regret of the λ-robust choice against the estimated optimum.

**Safe claims and do-not-claim.** Safe: "slope- and integral-based robustness metrics,
computed at optimization time, chose plans with smaller cost error than the estimated
optimum in most JOB queries (Wolf et al. 2018)." Do not claim they never regress
(worst 2.98× on one query).

**Citation leads.** Abhirama et al., "On the stability of plan costs and the costs of plan
stability" (PVLDB 2010, cost-stable plans, λ = 1.2); Babcock–Chaudhuri 2005 and Babu
et al. 2005 (both missing.md).

**Decision proposed.** adopt as a tie-break rule inside the planner's grid search, and as
the form of E1's assertions. Low priority before 0.1.

## xue-2024-aqe

```yaml
title: Adaptive and Robust Query Execution for Lakehouses at Scale
authors: Maryann Xue, Yingyi Bu, Abhishek Somani, Wenchen Fan, et al. (23 authors)
year: 2024
venue: PVLDB 17(12), pp. 3947–3959
doi: 10.14778/3685800.3685818
record: Crossref 10.14778/3685800.3685818
fulltext: https://www.vldb.org/pvldb/vol17/p3947-bu.pdf
local: /home/tux/graphlab/papers/r11-architecture/2024-xue-lakehouse-aqe.pdf sha256:4a6bde795d79c0c47f7c2b273658f23c5b5224f5e1302d072dd3fbbf1cdc7f38
read: full
read_parts: [§1–§8 (§8 to the end of its dynamic re-optimization paragraph), Listings 1–4, Figs. 1–9, Table 1; §9 conclusion not read]
cites: [behm-2022-photon]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

First read by a helper agent of this area. Read in full by the area on 2026-11-30
(continuation round); two numbers of the helper's card were corrected (overhead range;
the 64 MB target, which is in Spark's documentation, not in this paper).

**Problem and contract.** Spark and Databricks adaptive query execution: re-plan at run
time with exact statistics at materialization points (shuffle stages), for speed and for
graceful degradation instead of failure. The only peer-reviewed source on Spark's AQE the
helper found.

**How it works.**
- The plan is cut into QueryStages at shuffle boundaries. A completed stage becomes a leaf
  with exact statistics; plans are immutable and rules return new plans (§4.1).
- An event loop (Listing 2) waits for an event (stage done, stage failed, or a metric of a
  running stage), re-optimizes the unfinished logical plan with the same static rules,
  re-plans it physically, and cancels running stages that are no longer needed (§4.2–4.3).
  Completed stages are never re-run (idempotence).
- Rules: dynamic join filters by a benefit-to-overhead test (§5.1); empty and one-row
  relations folded away (§5.2); join algorithm re-selection both ways (§5.3); coalescing
  of small shuffle partitions, a logical merge with no data moved (§5.4).
- Robustness (§6): the metric framework "proactively raises a re-optimization event,
  before executors actually run out of memory" when a broadcast build side grows (§6.1);
  a fallback that adds a shuffle when effective parallelism is 2 instead of 200 (§6.2);
  skew splitting (§6.3). "The crucial step is to identify signs of distress early and
  frame them as re-optimization events."
- Operations (§7.3): users see the plan's evolution history; internal logs record stage
  statistics and each rule decision; new rules ship gradually.

**Results, with their conditions.** Table 1, Photon with AQE on against off: TPC-H SF1000
up to 9× per query and 1.56× in total; SF3000 12× and 1.72×; TPC-DS SF3000 without
statistics 25× and 1.33×. Re-optimization overhead 0.1–0.9% at the median and 0.5–3.2% at
P95 on those rows.

**Limits.** A distributed engine with stage barriers; plans may change join algorithms.
No ablation per rule; no numbers for the robustness rules of §6 (described, not measured).

**Takeaways for Everygraph.** Re-plan only at natural barriers: pass and phase boundaries.
Raise a "distress" event before failure (the ledger near its budget, or the read rate
below plan) and fall back to a physical plan that needs less memory (a smaller resident
fraction, no raw copy). Log every re-plan with its trigger in the provenance (#295), and show the plan's history
to the user, as §7.3 does. The barrier must be a natural one: AQE needs "synchronous
pipeline breakers" (§3.3); our pass boundaries are such barriers.

**Safe claims and do-not-claim.** Safe: "Databricks reports up to 25× per query and
1.2–1.7× in total from stage-boundary re-optimization (Photon on in both arms)." Do not
claim open-source Spark reaches these numbers.

**Citation leads.** Kabra and DeWitt, mid-query re-optimization (SIGMOD 1998); Lyu et al.,
PVLDB 17 (arXiv 2403.00995).

**Decision proposed.** adopt barrier-only re-planning of physical choices, logged.
experiment with the distress fallback.

## yin-2015-survey

```yaml
title: "Robust Query Optimization Methods With Respect to Estimation Errors: A Survey"
authors: Shaoyi Yin, Abdelkader Hameurlain, Franck Morvan
year: 2015
venue: ACM SIGMOD Record 44(3), pp. 25–36
doi: 10.1145/2854006.2854012
record: Crossref 10.1145/2854006.2854012
fulltext: https://sigmodrecord.org/publications/sigmodRecord/1509/pdfs/06_surveys_Yin.pdf (final)
local: /home/tux/graphlab/papers/found/10_1145_2854006_2854012.pdf sha256:5d843ead5734eb2f0bf9413ee3f898dc7c782cc383bf38af8e32f3fea6b3fd2d
read: partial
read_parts: [§1, §2 (classification framework and criteria); §3–§6 skimmed for categories and for memory as an error source]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
```

Obtained by the owner's download pass. Used as an anti-echo-chamber check: does the map
of the robust-optimization field hold a family this area missed?

**Problem and contract.** Classifies methods that keep plans good despite estimation
errors.

**How it works.** Single-plan methods: cardinality injection (feedback or partial
execution), plan re-optimization at run time, robust plan selection. Multi-plan methods:
deferred plan choice, tuple routing (Eddies), optimizer-controlled data partitioning (§2.1).
Error sources include unavailable resources; adapted decisions include memory allocation
and degree of parallelism (§2.2 criteria).

**Results, with their conditions.** A survey; no new measurements.

**Limits.** Read in part. Up to 2015; relational; the focus is cardinality.

**Takeaways for Everygraph.** Every family it lists is already covered by a card of this
area (re-optimization: `kohn-2018-adaptive`, `xue-2024-aqe`, `raman-2004-pop`; robust
selection: `wolf-2018-robustness`, `hulgeri-2003-anipqo`; multi-plan: `dutt-2014-bouquets`,
`avnur-2000-eddies`). No missed family. Our planner's main uncertainty is rates, not
cardinalities, which the survey treats only as "resources".

**Safe claims and do-not-claim.** Safe as a map of the field to 2015. Do not cite it for
any method's numbers.

**Citation leads.** Babu et al., proactive re-optimization (SIGMOD 2005); Kabra and DeWitt
(SIGMOD 1998); both in missing.md.

**Decision proposed.** monitor (map only).

## zhang-1997-mergesort

```yaml
title: Dynamic Memory Adjustment for External Mergesort
authors: Weiye Zhang, Per-Åke Larson
year: 1997
venue: VLDB 1997, pp. 376–385
doi: none
record: Semantic Scholar 09649ced3a284432cea922b4636102ad901509b8
fulltext: copy fetched by the earlier review
local: /home/tux/graphlab/papers/io-memory/1997-zhang-dynamic-memory-mergesort.pdf sha256:5f0cd9d88ee84b6e980d650753ac6a136d2a31d72baa2031a36e9d2a765256d9
read: partial
read_parts: [§1, §2.2–2.3, §3.3, start of §3.4, §4]
cites: [pang-1993-sort, pang-1993-pphj, davison-1994-mcrhj]
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
```

Read by a helper agent of this area.

**Problem and contract.** A real sort implementation that adapts its memory to its input
size and to competing sorts.

**How it works.** Seven sort stages with priorities ranked by how much extra memory helps
in each; per-stage minimum and maximum bounds; an even share per active sort; wait
queues; no memory cut in the middle of a merge step.

**Results, with their conditions.** DEC Alpha 3000/500S, one disk: the static sort goes
external at 3,585 KB, the adaptive one at 29 MB; throughput falls from about 6 to just
over 1 Mb/s when a sort goes external.

**Takeaways for Everygraph.** Rank holders by memory sensitivity per phase (Leiden's local
moving and its aggregation, for example, have different curves). Add a phase field to the
holder profiles of dageville-2002-oracle.

**Safe claims and do-not-claim.** 1997 hardware; do not carry the ratio over to NVMe.

**Decision proposed.** monitor; fold per-phase profiles into the division of § 2.5.

## zukowski-2007-cscans

```yaml
title: "Cooperative Scans: Dynamic Bandwidth Sharing in a DBMS"
authors: Marcin Zukowski, Sándor Héman, Niels Nes, Peter Boncz
year: 2007
venue: VLDB 2007, pp. 723–734
doi: none found via Crossref
record: no API record
fulltext: https://www.vldb.org/conf/2007/papers/research/p723-zukowski.pdf
local: /home/tux/graphlab/papers/r11-architecture/2007-zukowski-cscans.pdf sha256:c44df8da56d38ca3aa6167ca492b2354e4a86f4fd0e94077d1e4eb9905052b2f
read: partial
read_parts: [§1, §3 normal, attach and elevator policies, §4 Fig. 3 relevance functions, §5 buffer-capacity experiment (Fig. 6 text)]
retrieved: 2026-11-30
area: r11-architecture
cites: [chou-1985-dbmin]
cited_by: [switakowski-2012-pbm]
```

Read by a helper agent of this area.

**Problem and contract.** Many concurrent scans of one table, served with the fewest
reads. The scan operator accepts chunks in any order.

**How it works.** An active buffer manager chooses which chunk to load, which to hand to
which scan, and which to keep, by relevance functions that favour chunks already loaded
and needed by many scans.

**Results, with their conditions.** Average latency 3× better than LRU ("normal") and 2×
better than shared circular scans ("attach"). With the buffer varied from 12.5% to 100%
of a 2 GB table, the CPU-bound mix stays nearly flat down to 12.5%.

**Limits.** Concurrent scans, 2007 disk array.

**Takeaways for Everygraph.** A pass whose result does not depend on the order of its
blocks (Jacobi PageRank: each node's sum is in one call, and the reduction blocks are
fixed) can process the resident blocks first and the streamed blocks while they arrive.
Our drivers already run tasks in any order (`Settings::alternate`,
`edge_map/mod.rs:392-396`), so the change is the task order, not the arithmetic. It
overlaps reads with compute. It must not be used for kernels whose result depends on
order inside a pass (Leiden's sub-rounds, asynchronous label propagation). Cheapest test:
one pass with resident tasks first against node order, at a fixed resident fraction.

**Safe claims and do-not-claim.** Safe: "relaxing the order lets a scan consume buffered
chunks first." Do not claim single-scan gains from this paper (it measures concurrent
scans).

**Citation leads.** Lang et al., ICDE 2007; Świtakowski et al., PVLDB 2012.

**Decision proposed.** experiment: resident-first task order for order-free passes.
