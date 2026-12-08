# r3-communities: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## akhremtsev-2014-semiexternal

```yaml
title: Semi-External and External Memory Graph Partitioning and Clustering
authors: Yaroslav Akhremtsev, Peter Sanders, Christian Schulz
year: 2014 (ALENEX 2015)
venue: ALENEX 2015 (arXiv 2014)
doi: 10.1137/1.9781611973754.4
arxiv: 1404.4887
fulltext: https://arxiv.org/abs/1404.4887
local: /home/tux/graphlab/papers/communities/2014-akhremtsev-semiexternal.pdf sha256:78f447d02bbde344e944730331fc8884c05ef6e13fedfbc56eb8d281cdf58bf9
code: none read
read: full
read_parts: [whole body: §1–§7, Appendices A–C, Tables 1–3, Figs. 1–5]
retrieved: 2026-11-30
record: openalex W293820751
cites: []
cited_by: [chhabra-2025-clustre]
area: r3-communities
```

**Problem and contract.** Size-constrained label propagation (for multilevel partitioning
and clustering) when the edges do not fit in RAM. Semi-external: O(n) state in RAM.
External: nothing of size n in RAM.

**How it works.** Semi-external LP (§4.1): cluster ids and sizes in RAM; one iteration
reads the edge array once, Scan(|E|) I/Os. Parallel version: **a disk block of edges is
split into equal ranges, threads compute moves for their range, and the moves of the block
are then applied sequentially** (to keep size constraints exact). So the disk block is a
synchronous sub-round, and the blocks are visited in storage order. External LP uses time-
forward processing with two external priority queues (Sort(|E|) per iteration). The
colouring variant (§4.2) processes colour classes (independent sets) as buckets of tuples,
Sort(|E|) per iteration.

**Results, with their conditions.** Not re-read for this card (the earlier review read the
results: no modularity against in-RAM at Friendster scale).

**Limits.** Label propagation, not modularity local moving. The block boundaries are disk
blocks (bytes), so the result depends on the block size and the encoding; determinism
across thread counts is not discussed.

**Takeaways for Everygraph.**
- It is the closest published precedent for "a sub-round is a contiguous piece of storage,
  read once per sweep". Where: the design note (`synthesis.md` § 2), option A.
- For D14 the block must be defined by the graph, not by bytes: a run of consecutive nodes
  with about E adjacency entries (prefix sums of degrees), so every source and codec gives
  the same blocks. Cost: none extra. Risk: neighbours inside one block decide together.
- The cheapest test is the one in `synthesis.md` § 5 (E1).

**Safe claims and do-not-claim.** Safe: "semi-external LP costs one scan of the edges per iteration; the parallel version batches a disk block (§4.1)". Do not claim it is deterministic or that it evaluates modularity quality at scale.

**Citation leads.** KaHIP external-memory follow-ups; Akhremtsev's thesis (2019); buffered streaming partitioners (HeiStream, BuffCut); time-forward processing.

**Decision proposed.** experiment (as the I/O shape of option A), not as an algorithm.

**Full read (round 2, 2026-11-30).** Whole body and appendices read. The parallel semi-external LP (§4.1) splits each 1 MB
disk block into equal ranges, threads compute moves for their range, and the moves are
**stored and then applied sequentially at the end of the block** (to keep cluster sizes
exact). So decisions inside a block are synchronous against the state at the block's
start, and blocks follow one another in storage order: a Jacobi-inside, Gauss–Seidel-
across schedule. It is option A of the synthesis with sub-rounds = consecutive blocks in
storage order. It is not deterministic as written (thread ranges and sequential approval
depend on thread count) but becomes so with a fixed block and a fixed approval order
[I]. External LP uses time-forward processing (Sort(|E|) per round); the colouring-based
bucket algorithm is slower (20-byte tuples). Results: one run each; semi-external
partitioning cuts about 1% more edges than KaHIP on average, worst 9%; 16 threads
approach the I/O bound on uk-2007. Modularity in semi-external memory is named as future
work, not done. TeraPart (salwasser-2024-terapart Table IV) later measured this
algorithm as about 10× slower than in-RAM compressed TeraPart on equivalent hardware.

## anzt-2012-blockasync

```yaml
title: A Block-Asynchronous Relaxation Method for Graphics Processing Units
authors: Hartwig Anzt, Stanimire Tomov, Jack Dongarra, Vincent Heuveline
year: 2012
venue: Euro-Par 2012 workshops / IPDPS 2012 workshops (venue not resolved through an API)
record: none (author copy on netlib; DOI not resolved)
fulltext: https://netlib.org/utk/people/JackDongarra/PAPERS/europar-2012-block-asunc-relax-gpu.pdf
local: /home/tux/graphlab/papers/r3-communities/2012-anzt-blockasync.pdf sha256:a9fe1ab6f2380cd9381a3e93d7412e2bbc8ff9d3d446a633fa30f989408aeaee
code: none
read: abstract
read_parts: [abstract, §I, method paragraph on async-(k) (local Jacobi iterations inside a thread block, asynchronous updates across blocks)]
retrieved: 2026-11-30
cites: []
cited_by: []
area: r3-communities
```

Linear relaxation on GPUs: several local iterations inside each block (subdomain),
asynchronous updates across blocks. **Takeaway.** Only a loose precedent for option B:
the local/global split is the same idea, but across blocks it is asynchronous (not
deterministic), and it solves linear systems, not a combinatorial objective. **Safe
claims.** "Block-local iteration with coarser global coupling is an established
relaxation scheme". **Do not claim** it supports deterministic block schedules.
**Citation leads.** Chazan–Miranker (chaotic relaxation); domain decomposition.
**Decision proposed.** reject as evidence for B beyond the analogy.

## aref-2023-heuristics

```yaml
title: Analysis of modularity heuristics against exact optima
authors: Samin Aref, Mahdi Mostajabdaveh, Hriday Chheda
year: 2023
venue: arXiv
arxiv: 2310.10898
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2023-aref-modularity-heuristics-analysis.pdf sha256:86013b5c427bcb2cb4c18d93bb74c147b027833fe45ba71b863aa5ecd326caf7
code: none read here
read: secondary
read_parts: [results read by the first review]
retrieved: 2026-11-30
record: openalex W4394566534
cites: []
cited_by: []
area: r3-communities
```

Leiden finds an optimal partition on 64.4% of 104 small networks; near-optimal partitions are 'disproportionately dissimilar' to optimal ones. **Takeaway.** Small-graph exact optima (Bayan) calibrate the oracle; dissimilarity argues for seed-ensemble stability metrics. 
**Safe claims and do-not-claim.** Safe: the 64.4% figure on 104 small networks. Do not extend it to large graphs.

**Citation leads.** Bayan (Aref 2022).

**Decision proposed.** adopt for oracle calibration on tiny graphs.

## barik-2020-reordering

```yaml
title: Vertex Reordering for Real-World Graphs and Applications: An Empirical Evaluation
authors: Reet Barik, Marco Minutoli, Mahantesh Halappanavar, Nathan R. Tallent, Ananth Kalyanaraman
year: 2020
venue: IISWC 2020
doi: 10.1109/IISWC50251.2020.00031
fulltext: https://eecs.wsu.edu/~ananth/papers/Barik_IISWC20.pdf (author copy)
local: /home/tux/graphlab/papers/r3-communities/2020-barik-reordering.pdf sha256:506e42f98203c156b62d99b9797e4b7bcab6d8ae1e21a0abba80dbea6620538a
code: none read
read: partial
read_parts: [abstract, §I, §III orderings list, §VI-B community detection (Fig. 9 text, key observations)]
retrieved: 2026-11-30
record: openalex W3106919645
cites: []
cited_by: []
area: r3-communities
```

**Problem and contract.** How vertex orderings (RCM, degree sort, Rabbit Order, Gorder,
METIS, Grappolo-induced, ND, SlashBurn, natural, random) change the time, iterations and
quality of Louvain (Grappolo) and influence maximization. In RAM, multithreaded.

**How it works.** Each ordering relabels the input; Grappolo runs on it; first-phase metrics
are reported as heat maps (phase time, iteration time, iteration count, modularity, Work%,
work per edge), plus memory-latency counters.

**Results, with their conditions.** §VI-B: "For modularity, no ordering is clearly better,
though RCM and Natural edge the others"; the modularity spread is usually small. Phase and
iteration times: the Grappolo (community) ordering beats degree sort "at times by factors
2×–4× or more", explained better by parallel efficiency than by memory latency. Abstract:
up to 4× runtime and up to 10× iteration count differences across orderings.

**Limits.** Grappolo visits in parallel-schedule order, so the ordering changes both the
memory pattern and the visiting order; the two effects are not separated. First phase only.

**Takeaways for Everygraph.**
- Consistent with m1-09: a locality order helps time; quality moves little for Grappolo.
  Our own data disagree for async storage-order visits on input ids (lj −2.0, orkut −2.1
  points, ADR 0015), so "order does not matter for quality" does not transfer to our
  async mode. For the deterministic mode the visiting order inside a sub-round does not
  matter (frozen state), which is why it can be I/O-ordered.

**Safe claims and do-not-claim.** Safe: "orderings change Louvain run time up to 4× and
iterations up to 10× (Grappolo, their graphs)". Do not claim they leave modularity
unchanged in general: Fig. 9 is first phase only.

**Citation leads.** Rabbit Order (Arai 2016); "Locality-based graph reordering" (arXiv
2111.12281); Koohi Esfahani's locality analysis.

**Decision proposed.** monitor.

## chhabra-2025-clustre

```yaml
title: Partitioning-Based Streaming Graph Clustering (CluStRE)
authors: Adil Chhabra, Shai Dorian Peretz, Christian Schulz
year: 2025
venue: SEA 2025
doi: 10.4230/LIPIcs.SEA.2025.11
arxiv: 2502.06879
fulltext: https://arxiv.org/abs/2502.06879
local: /home/tux/graphlab/papers/communities/2025-chhabra-clustre.pdf sha256:44b62373ab1e23676e8dcb0ac5304ab9ec33c2e966362935619a2533142ce73b
code: https://github.com/KaHIP/CluStRE v1.0.1 (MIT; README read by the earlier review)
read: full
read_parts: [whole arXiv v1: §1–§5, Algorithms 1–3, Tables 1–2, Figs. 1–5]
retrieved: 2026-11-30
record: openalex W7109953953
cites: [hamann-2018-dslm, akhremtsev-2014-semiexternal]
cited_by: []
area: r3-communities
```

Node-stream modularity clustering with Θ(n) state and a quotient graph; Light+ re-streams
nodes whose neighbourhood changed; Strong adds a memetic step. Friendster: Light 0.5229,
Light+ 0.5839, Strong 0.5871 (Table 1, Xeon Silver 4216, one core). Wall-clock limits
(`--ls_time_limit=600`, `--ext_algorithm_time=300`) make it non-deterministic. Our lab
out-of-core Leiden reached Q ≈ 0.60–0.61 on Friendster under 4 GiB (FINDINGS § M1-02).

**Takeaway.** Its one-pass-per-restream I/O shape is what option A of `synthesis.md` § 2
achieves for Leiden without giving up quality. **Safe claims:** "streaming clustering is
4–7 points below in-memory Louvain on social graphs (their Table 1)". **Do not claim** a
same-machine comparison: never run here. **Citation leads:** HeiStream, BuffCut (buffered
streaming partitioners). **Decision proposed.** reject as a fallback (unchanged); monitor.

**Full read (round 2, 2026-11-30).** Whole arXiv v1 read (§1–§5, Algorithms 1–3, Tables 1–2, Figs. 1–5). Friendster
modularity: Light 0.5229, Light+ 0.5839, Evo 0.5459, Strong 0.5871 (Louvain and VieClus
ran out of 100 GB there); our in-RAM and out-of-core Leiden reach 0.6038–0.6055 at one
iteration (m4-01, m1-04 finding 8). On lj, Strong is 0.7079–0.7196 against Louvain
0.7626–0.7639; on webbase 0.8088 against 0.9822. So the streaming route stays 2–17 points
below in-memory multilevel methods on social and some web graphs; the "96% of Louvain"
is a geometric mean of ratios. Memory is the gain: uk-2007 (3.3 G edges) in 2.18 GB
peak. One core. **Two time cut-offs (15 s of memetic rounds, 10 min of local search)
make Evo and Strong results depend on machine speed**, so only Light and Light+ (stream
order, then re-streams of active nodes) can be deterministic [I]. Re-streams read only
the active nodes' lists after the first, which is selective I/O, the same pattern as our
active sets. The decision stands: streaming is a low-memory fallback, not a replacement
for out-of-core Leiden.

## chhabra-2025-streamcpi

```yaml
title: Partitioning Trillion Edge Graphs on Edge Devices
authors: Adil Chhabra, Florian Kurpicz, Christian Schulz, Dominik Schweisgut, Daniel Seemaier
year: 2025
venue: SIAM SEA/ACDA proceedings 2025 (DOI below); arXiv 2410.07732
doi: 10.1137/1.9781611979084.6
arxiv: 2410.07732
fulltext: https://arxiv.org/pdf/2410.07732
local: /home/tux/graphlab/papers/r3-communities/2025-trillion-edge-devices.pdf sha256:9bd7328893aecafc8ee7c974753283dd12c5a0968351ae4bba75e9c422ecbabb
code: github.com/KaHIP/CompressedStreamingGraphPartitioning (not read)
read: full
read_parts: [whole arXiv v1: §1–§5.3, Algorithm 1, Tables 1–2, Figs. 1–5]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [akhremtsev-2014-semiexternal]
cited_by: []
area: r3-communities
```

**Problem and contract.** One-pass streaming partitioners (Fennel) still keep an O(n) block-assignment array; shrink it.

**How it works.** Store the assignment array run-length compressed (run heads plus a learned compressed bit vector, la_vector, made appendable); optionally bias Fennel toward the previous node's block (κ) to lengthen runs; alternative: an external-memory priority queue with time-forward processing.

**Results, with their conditions.** Test set (orkut to webbase): κ = 20 uses 9.7× less memory than the plain array at 1.5× the time and, because the inputs have high id locality, cuts 76% fewer edges; κ = 1 uses 2.2× less memory at 8.2× the time; the external PQ uses 5.8× less memory at 12× the time. Raspberry Pi 5 (8 GB): uk-2014, clueweb12, gsh-2015 and generated 1-trillion-edge graphs, where the plain array runs out of memory.

**Limits.** One-pass Fennel quality (far below multilevel; TeraPart measured HeiStream 3.1–14.8× worse); compression depends entirely on id locality; the κ bias would lose quality on low-locality orders (authors' note).

**Takeaways for Everygraph.** For the owner's budget concern: O(n) state that follows storage locality (community ids on locality-rich graphs) can be held compressed, trading time for memory smoothly; on Friendster, whose ids carry no locality (§ 1.4 of the synthesis), runs would be short and the gain small [I]. Time-forward processing is the textbook fully external fallback at 12× the time. Neither changes the Leiden design now.

**Safe claims and do-not-claim.** Safe: "run-length compressing the O(n) assignment array cut streaming-partitioner memory 2.2–9.7× at 1.5–8.2× the time on high-locality inputs". Do not claim it for modularity clustering or for low-locality graphs.

**Citation leads.** HeiStream (Faraj & Schulz 2022, pending); CluStRE (chhabra-2025-clustre); Fennel (Tsourakakis 2014).

**Decision proposed.** monitor (r1-ooc for compressed O(n) state).

## clustlibreville-2026

```yaml
title: clust-libreville-rs — a parallel, seeded, deterministic Leiden (software)
authors: Ben Carrillo
year: 2026
venue: software (crates.io clust-libreville-rs 0.1.1; PyPI sc-cluster-libreville; Zenodo)
doi: 10.5281/zenodo.23516379
record: Zenodo DOI (README badge); not resolved through OpenAlex
fulltext: https://github.com/btraven00/clust-libreville-rs
local: /home/tux/graphlab/scratch/competitors/clust-libreville-rs (shallow clone)
code: https://github.com/btraven00/clust-libreville-rs @ f78346f9961398538e82b01178ed01a0f6b212fd (2026-11-28) (MIT)
read: code
read_parts: [README.md, docs/design.md l. 1–120, src/moving.rs l. 1–40 and 225–330, src/assess.rs l. 1–40, src/champ.rs l. 1–15]
retrieved: 2026-11-30
cites: [traag-2019-leiden, sahu-2024-gveleiden, gottesburen-2022-detmtkahypar, traag-2013-significant-scales]
cited_by: []
area: r3-communities
```

**Problem and contract.** Leiden (modularity, resolution γ) for single-cell kNN graphs
(10^4–10^6 vertices). "Same graph, same options, same seed: the same labels, at any
thread count; on the CPU, across machines by design (checked on x86_64 and aarch64)"
(design.md, "The guarantee"). In RAM only; no memory budget.

**How it works.**
- Local moving by **colour groups** (independent sets from a seeded greedy colouring,
  computed in parallel by Jones–Plassmann): decide in parallel against the frozen state,
  then apply in group order with a gain re-check (`Apply::Sequential`), or accept against
  frozen totals made pessimistic by earlier proposals with fixed-point prefix sums
  (`Apply::OrderFree`, after Mt-KaHyPar) (`src/moving.rs` l. 1–17, 239–330).
- Refinement parallel across communities, sequential inside each; exp by eight squarings
  for platform-independent draws. Every random choice a function of (seed, stream, step,
  vertex); every float sum in a fixed order.
- `assess.rs`: closed-form scores of a given partition from its block edge-count matrix,
  one pass over the edges: DC-SBM log-likelihood (BESTest statistic, Peel et al. 2017),
  **microcanonical DC-SBM description length** (Peixoto 2017) "so it ranks nested
  annotations", Traag significance, per-block **label surprise** under the configuration
  model (a Poisson tail, after Lancichinetti et al. 2010), neoSBM. `champ.rs`: CHAMP (Weir
  et al. 2017) picks the partition of a pool that is best at each γ.
- Thread tests at 1, 2, 3, 4, 8, 16 threads; fixtures reproduced on aarch64; CI on Linux
  x86_64 and macOS aarch64.

**Results, with their conditions.** README: within 1.5× of GVE-Leiden's time; on par up
to 100k cells, 1.25–1.45× at 1M (1 and 8 threads, medians of 5, their machine). Not run here.

**Limits.** Pre-release (0.1.1); kNN graphs of degree 10–30; colour classes scatter over
the id space, so the schedule has today's I/O shape out of core; no budget; colouring is a
serial-order computation reproduced in parallel.

**Takeaways for Everygraph.**
- **Our novelty claim needs narrowing.** The earlier reviews said nobody publishes a Leiden
  with refinement bit-identical for any thread count and platform. This crate claims exactly
  that, with tests, under MIT, in Rust, since November 2026. What stays ours: identity
  across sources and memory budgets, out of core, at 10^9 edges (sota-communities § 5 must
  be revised). Where: README/DESIGN claims, r6-systems matrix.
- **The cheap answer to Q3 is in `assess.rs`:** per-level description length and per-block
  label surprise need only the block edge-count matrix, which our hierarchy store already
  writes as each level's quotient. Cost: O(quotient entries) per level. Where: m4-07, m4-16,
  m4-05. Test: E5 in `synthesis.md`.
- A same-machine A/B (ours vs this crate, lj and orkut, 16 threads) belongs to the
  experiments step.

**Safe claims and do-not-claim.** Safe: "an MIT Rust Leiden claims thread- and
platform-independent labels (clust-libreville-rs 0.1.1, docs/design.md)". Do not claim it is
slower or worse than ours: not run. Do not keep the claim "no deterministic parallel Leiden
exists".

**Citation leads.** leiden-rs 0.8.1 (MIT/Apache-2.0, its colouring skeleton); CHAMP (Weir et
al. 2017); Peel et al. 2017 (BESTest, neoSBM); Peixoto 2017 (microcanonical SBM);
Lancichinetti et al. 2010 (C-score); PyGenStability (NVI scores).

**Decision proposed.** monitor as a competitor (r6-systems); adopt the closed-form
assessment scores (experiment E5); reject colouring for the out-of-core path.

## cordasco-2011-semisync

```yaml
title: Community Detection via Semi-Synchronous Label Propagation Algorithms
authors: Gennaro Cordasco, Luisa Gargano
year: 2011
venue: IEEE BASNA 2010 (arXiv 2011)
arxiv: 1103.4550
record: arXiv 1103.4550
fulltext: https://arxiv.org/pdf/1103.4550
local: /home/tux/graphlab/papers/r3-communities/2011-cordasco-semisync.pdf sha256:6524511e02bc8baf465e36fe572ec82d60964608e5b3ee85dc01a36202ac690b
code: none
read: full
read_parts: [whole paper: §I–§VII, Algorithms 1–3, Theorem 1, Table I, Figs. 1–6]
retrieved: 2026-11-30
cites: []
cited_by: []
area: r3-communities
```

**Problem and contract.** Synchronous LPA oscillates; asynchronous LPA is hard to
parallelize and unstable. A semi-synchronous LPA should do both.

**How it works.** Colour the graph; within a propagation step, colour classes run one after
another (each class synchronously, since it is an independent set), each reading the
labels already updated by earlier classes (Algorithm 3). Theorem 1: with stop criterion
(c1) it converges whatever the tie rule; the proof counts monochromatic edges, which no
step can decrease because adjacent vertices never update together.

**Results, with their conditions.** Seven small real networks (≤ 40 K nodes); quality
comparable to asynchronous LPA.

**Limits.** Small graphs; colouring-based, so its stages scatter in storage.

**Takeaways for Everygraph.** The convergence argument says what option B (synchronous
blocks, sequential inside a block) keeps and loses: inside a block, sequential moves keep
the potential argument; across blocks of one sub-round, adjacent nodes may still move
together, so oscillation stays possible on cross-block edges, as today. Hence swap
prevention on cross-block pairs (krause-2025-detjet). Where: synthesis § 2.

**Safe claims and do-not-claim.** Safe: "semi-synchronous LPA converges because adjacent
vertices never update together (Theorem 1)". Do not claim the theorem covers modularity
local moving or block schedules.

**Citation leads.** Its citers on parallel LPA; Leung et al. 2009 (LM09); Raghavan 2007.

**Decision proposed.** adopt as rationale for swap prevention in option B.

**Full read (round 2, 2026-11-30).** Whole paper read. Confirms the card: convergence (Theorem 1) needs that no two adjacent
vertices update together, which a proper colouring gives; the potential is the count of
monochromatic edges. Synchronous LPA-Max oscillates with period at most 2 (Poljak–Sura),
which is the case swap prevention removes. Experiments are on 7 graphs of at most 31,163
vertices, 100 runs each: semi-synchronous modularity is within the asynchronous spread,
with lower standard deviation. Nothing at our scale.

## dey-2025-landscape

```yaml
title: On the Landscape of Graph Clustering at Scale
authors: Saikat Dey, Sonal Jha, Frank Wanye, Wu-chun Feng
year: 2025
venue: IPDPS Workshops 2025
doi: 10.1109/IPDPSW66978.2025.00125
fulltext: https://vtechworks.lib.vt.edu/bitstreams/7d21b638-86e4-4bb3-a7cc-45cc3a15ad31/download
local: /home/tux/graphlab/papers/r3-communities/2025-landscape-clustering.pdf sha256:ac5b27039f7667893066d9fbddab3e5ae4dd7c11bd6661e41010c0dda9abb336
code: Vite, Grappolo, RelaxMap, GossipMap, IntegratedSBP (not read)
read: full
read_parts: [whole paper: §I–§VI, Tables I–V, Figs. 1–7, Characterizations 1–11]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [lu-2015-grappolo, peixoto-2021-descriptive, guimera-2004-fluctuations]
cited_by: []
area: r3-communities
```

**Problem and contract.** Same-hardware comparison of parallel and distributed Louvain (Grappolo, Vite), Infomap (RelaxMap, GossipMap) and stochastic block partitioning (SBP), up to 45 M edges.

**How it works.** Quality by modularity and by iNDL = 1 − H_alg / H_null, the DC-SBM description length (graph-tool) of the result against one block; iNDL ≤ 0 means "no more informative than one cluster".

**Results, with their conditions.** Louvain (distributed) gives iNDL ≤ 0 on 9 of 23 real graphs and Infomap on 15; SBP on 1. Modularity stays positive (≈ 0.4 for Louvain on wiki-Talk) where iNDL says there is no structure (Characterization 6). On synthetic Graph Challenge graphs with ≥ 10^6 vertices, the Louvain codes returned modularity near 0 or negative even on easy graphs (Table IV) — a sign the implementations, not Louvain, failed. SBP is 2–3 orders slower; all three plateau before 96 threads; Louvain spends > 70% in MPI on 32 nodes.

**Limits.** Weak Louvain implementations (Vite/Grappolo), no Leiden, directed graphs symmetrized by the tools, one machine type, ≤ 45 M edges.

**Takeaways for Everygraph.** Independent support for T12: a description-length test on the produced partition separates "structure" from "no structure" where modularity cannot, and it is computed from block edge counts only. Where: m4-07 / m4-16, E5. Do not use its Louvain numbers as evidence about Louvain quality.

**Safe claims and do-not-claim.** Safe: "on 23 graphs ≤ 45 M edges, the tested Louvain and Infomap codes often scored iNDL ≤ 0 while modularity stayed positive". Do not claim "Louvain is uninformative" in general.

**Citation leads.** Wanye et al. SamBaS (sampling SBP, TNSE 2024); Peixoto & Kirkley 2023 (implicit models, cheap lunches); Ghosh et al. HPEC 2019 (scaling and quality of modularity methods).

**Decision proposed.** adopt iNDL (or the per-level description length of T12) as the non-informative flag in E5.

## dindoost-2026-wcc

```yaml
title: Well-Connected Community Detection at Extreme Scale: Shared- and Distributed-Memory Parallel Algorithms
authors: Mohammad Dindoost, Oliver Alvarado Rodriguez, Asif Uddin, Bartosz Bryg, Haotian Yi, Minhyuk Park, George Chacko, Tandy Warnow, David A. Bader
year: 2026
venue: Applied Network Science (2026)
doi: not recorded (article in press; open access)
fulltext: https://davidbader.net/publication/2026-drubypcwb/2026-drubypcwb.pdf (author copy, "Article in Press")
local: /home/tux/graphlab/papers/r3-communities/2026-dindoost-wcc-extreme.pdf sha256:d55ab9af78df2baf89abd61d75d6e8603d1ddc8751c3271fd3e40ef72f46f982
code: https://github.com/Bears-R-Us/arkouda-njit (Arachne; not read)
read: full
read_parts: [whole article in press: §1–§7, Algorithms 1–5, Tables 1–9, Fig. 1]
retrieved: 2026-11-30
record: none (no DOI; author page)
cites: [park-2024-wellconnected]
cited_by: []
area: r3-communities
```

Parallel WCC and CM (well-connectedness post-processing by recursive min-cut bisection),
shared and distributed memory, on graphs up to about 2 B edges (Open-Alex). Leiden-CPM
inside CM. **Takeaway.** The well-connectedness check scales; the metric belongs in the
quality protocol (park-2024-wellconnected). **Do not claim** numbers: not read past the
abstract. 
**Safe claims and do-not-claim.** See the body.

**Citation leads.** CM++ (JOSS 2024); arXiv 2509.02590 (shared-memory WCC/CM).

**Decision proposed.** monitor.

**Full read (round 2, 2026-11-30).** Whole article in press read (§1–§7, Algorithms 1–5, Tables 1–9). It prices the
well-connectedness check (E6). On 128 cores of a dual EPYC 7713, Chapel shared memory,
WCC on Leiden-CPM clusterings takes 78–109 s on LiveJournal, 72–85 s on Orkut and
1,130–1,963 s on Open-Alex (2.1 G edges); the original C++ pipeline needed more than
250 GB and failed on every billion-edge graph. The minimum cut (VieCut) is the dominant
per-cluster cost, is sequential per cluster, has a **non-deterministic early exit**
(8% run-to-run time spread) and **memory leaks and data races** that crash it on
Open-Alex, Open-Citations and Wikipedia-Links. Clusterings were CPM at 0.001 and 0.01
(many small clusters); modularity clusterings have fewer, larger clusters, so the cost
per cluster rises (park-2024 Fig. 1) [I]. The load lesson: sort clusters by n + m and
deal them round-robin; LPT by any weight left one worker idle. For our protocol: run E6
on all communities of lj and orkut (minutes), and on a sample on Friendster; a min-cut
code with a determinism guarantee would be needed before it becomes a product feature.

## fortunato-2007-resolution

```yaml
title: Resolution limit in community detection
authors: Santo Fortunato, Marc Barthélemy
year: 2007
venue: PNAS 104(1):36–41
doi: 10.1073/pnas.0605965104
arxiv: physics/0607100
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2007-fortunato-resolution-limit.pdf sha256:671548dadcf465431b0f5ac5b6a100840ac3acd01c3ec24308d3982abe7bc5c9
code: none read here
read: secondary
read_parts: [discussion and conclusion read by the first review]
retrieved: 2026-11-30
record: openalex W2128366083
cites: []
cited_by: [traag-2019-leiden, traag-2013-significant-scales, schaub-2017-facets]
area: r3-communities
```

Modularity cannot resolve modules with fewer than about √(2L) internal links; they suggest checking each module by constrained optimization inside it, 'not safe but may give useful indications'. **Takeaway.** Supports per-region recursion as a heuristic with honest labels (D16). 
**Safe claims and do-not-claim.** Safe: the √(2L) scale. Do not call per-module re-optimization safe; the authors say it is not.

**Citation leads.** Kumpula et al. 2007; Lancichinetti and Fortunato 2011 (limits of modularity).

**Decision proposed.** adopt as rationale.

## gates-2019-clusim

```yaml
title: Element-centric clustering comparison unifies overlaps and hierarchy
authors: Alexander J. Gates, Ian B. Wood, William P. Hetrick, Yong-Yeol Ahn
year: 2019
venue: Scientific Reports 9:8574
doi: 10.1038/s41598-019-44892-y
fulltext: https://www.nature.com/articles/s41598-019-44892-y.pdf
local: /home/tux/graphlab/papers/r3-communities/2019-gates-clusim.pdf sha256:25a3a943c2ae79e58c0a8d39ab8aa8e2618f3e352cfe662c24d6f9d9ed970a6b
code: CluSim (Python; not read)
read: full
read_parts: [whole main text: bias examples (Figs. 1–2), element-centric framework (Eq. 1–8, Fig. 3), applications (Figs. 4–5), Summary; Supplementary Information not read]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-quality.tsv)
cites: [lancichinetti-2008-lfr]
cited_by: []
area: r3-communities
```

**Problem and contract.** Common similarity measures (NMI, ARI, Jaccard, F, FM, ONMI) are biased by cluster count and size skew, and none handles hierarchies well.

**How it works.** Build the element–cluster affiliation graph (hierarchy levels weighted by e^{r·l}), project it to elements, run personalized PageRank (α = 0.9) per element, compare the two affinity vectors by a corrected L1; the score is the mean over elements (Eq. 5–6). For flat partitions the affinity has a closed form (Eq. 4): it depends only on the sizes of the element's clusters, so each element's score needs |A(i)|, |B(i)| and |A(i) ∩ B(i)| [I: from Eq. 4–5]. Per-element "frustration" over a set of clusterings (Eq. 8) marks elements that runs cannot agree on.

**Results, with their conditions.** Synthetic tests on 1,024 elements (100 runs): only the element-centric score behaves as intended in all three bias scenarios; NMI rises with the number of clusters, ARI and ONMI hit 0 under partial shuffling. Applications are small (Facebook100 colleges, 48 brain networks).

**Limits.** Hierarchical and overlapping cases need PPR per element, expensive at 10^9 nodes; the "intuition" it is tuned to is the authors' choice.

**Takeaways for Everygraph.** (1) For seed comparison and rebuild comparison (m4-05, m4-06), the flat-partition element score is O(n) with a contingency count and gives a per-node stability map; per-node frustration across seeds is exactly "which nodes the map should mark as unstable" [I]. (2) NMI should not be the protocol's headline similarity across hierarchy levels (it rewards more clusters). Where: synthesis § 4 protocol; m4-07 hierarchy comparison.

**Safe claims and do-not-claim.** Safe: "NMI is biased toward clusterings with more clusters; element-centric similarity avoids the three tested biases on 1,024-element examples". Do not claim it scales to hierarchies at our size.

**Citation leads.** CluSim package; Bassett et al. nodal association matrix; Newman–Cantwell–Young reduced mutual information.

**Decision proposed.** adopt (flat element-centric score and per-node frustration in the protocol; NMI only beside it).

## gilbert-2026-pleiden

```yaml
title: pLouvain and pLeiden — GPU community detection with a parallel refinement that keeps Leiden's guarantees
authors: Gilbert, Madduri
year: 2026
venue: arXiv
arxiv: 2608.01503
fulltext: https://arxiv.org/abs/2608.01503
local: /home/tux/graphlab/papers/communities/2026-plouvain-pleiden-gpu.pdf sha256:5dfeaccc6cb78f50e6db2e83f54f4fbe24e764c583da57d239cab72a219b4bed
code: not read
read: full
read_parts: [whole body: §I–§VIII, Algorithms 1–6, Lemmas 1–2, Theorem 1, Tables I–II, Figs. 1–3]
retrieved: 2026-11-30
record: openalex W7166731789
cites: [traag-2019-leiden, krause-2025-detjet, sahu-2024-gveleiden, staudt-2016-plm]
cited_by: []
area: r3-communities
```

**Problem and contract.** Louvain and Leiden for λ-correlation clustering (modularity
included) on one GPU. pLeiden claims all of Leiden's guarantees (Theorem 1). Determinism
is not claimed.

**How it works.**
- Local moving is bulk-synchronous, with **no sub-rounds**: every candidate decides
  against the same state, then the Jet **afterburner** (Algorithm 3) re-scores each
  candidate v as if every adjacent candidate u with a better rank had moved (four cases on
  C and D), and keeps v only if the new gain is ≥ 0. Rank = gain, ties by a hash.
- pLeidenR, the refinement (§V, Algorithm 6): each vertex picks one random admissible
  edge inside its constraint cluster (a forest after keeping only edges toward a lower
  random rank), trees are found by pointer jumping, the vertices of a tree are sorted by
  rank, and the longest prefix that stays well connected is committed with two prefix
  sums. Lemma 1–2: pLeidenR can produce a clustering if and only if sequential LeidenR can.
- The stricter afterburner of §V considers all prior vertices, not only adjacent ones;
  it is needed for the per-iteration guarantees.

**Results, with their conditions.** B200 GPU; CPU competitors on a Ryzen 9 9950X3D at 32
threads; 57 graphs, symmetrized, unit weights, largest component only (§VI-B–C). Earlier
review: without the afterburner, Q falls by 0.41 on average (Table II). Absolute lj and
orkut modularity of pLouvain are not stated in the text read.

**Limits.** GPU design; memory model is "everything in VRAM". No determinism claim; no
out-of-core path. The afterburner sees only adjacent interactions (stated by the authors).

**Takeaways for Everygraph.**
- **pLeidenR is the refinement with the best I/O shape we found.** By our reading it needs
  two passes over the level-0 lists in any order (choose one edge per vertex; then the
  weight of each vertex to the lower-ranked members of its tree), plus O(n) state in RAM
  (tree parent, rank, cluster). With seeded hashes for the choices it is deterministic
  for any thread count and any visiting order. Today's deterministic refinement re-reads
  each 4 KiB frame about 20 times per pass out of core (ADR 0029, and the model in
  `synthesis.md` § 1). Where: m4-04 (#60), m4-12 S8. Cost: about 300–500 lines (earlier
  estimate), proof obligations, a quality A/B against greedy refinement.
- Bulk-synchronous local moving with the afterburner is the extreme form of option C in
  `synthesis.md` § 2: two storage-order scans per sweep. Quality risk is high on a CPU
  (m1-04: fewer sub-rounds raised work 1.4–2.3× and capped coarse levels).
- Cheapest test: the pLeidenR lab prototype on lj and orkut in RAM (Q, refined community
  count, hash at 1/4/16 threads), then bytes read on Friendster at 8 GiB.

**Safe claims and do-not-claim.** Safe: "pLeidenR has the same support as sequential LeidenR, so Leiden's guarantees hold (Theorem 1)"; "without the afterburner pLouvain loses 0.41 Q on average (Table II, B200)". Do not claim pLeiden is deterministic (not claimed) or that its quality transfers to CPU synchronous sweeps.

**Citation leads.** Jet (Gilbert et al. 2024, GPU partitioner); ν-Louvain; GALA; cuGraph Leiden; Leiden's Appendix proofs; pLeiden+ uncoarsening.

**Decision proposed.** experiment (pLeidenR as the out-of-core refinement); monitor the
bulk-synchronous local move.

**Full read (round 2, 2026-11-30).** Whole body read (§I–§VIII, Tables I–II, Figs. 1–3). New facts beyond the earlier parts:
(1) **Uncoarsening (Louvain+) is the largest quality lever in the paper**: local moving
again on each level while projecting back raises modularity by 0.0127 on average for
+29% time, more than the gap between pLouvain and the next competitor; doubling the
coarsening passes instead gives 0.0082 less for +16% (Table II). pLeiden without
uncoarsening is mid-pack in modularity; pLeiden+ (with it) beats every competitor on
56 of 57 graphs. (2) Symmetry breaking matters: with none, 41% slower and much worse;
MLH instead of the afterburner loses about a fifth of the lead; 80% of the afterburner's
benefit comes from the temperature (accepting slightly negative moves). (3) pLeidenR is
13.8% of pLeiden's time; Leiden processes 29.1% more edges than Louvain because it
coarsens more slowly. (4) Their synchronous runs vary little: modularity sd 0.0002
across seeds. (5) NetworKit Leiden locks whole clusters (no speedup past 32 threads) and
its refinement lacks the random join, so it loses the asymptotic guarantees; GVE-Leiden's
refinement has races that can violate them. Test set includes lj, orkut, roadUSA,
europeOsm, uk-2002, arabic-2005 (largest connected component, unit weights). Determinism
is not claimed by the authors.

## good-2010-degeneracy

```yaml
title: Performance of modularity maximization in practical contexts
authors: Benjamin H. Good, Yves-Alexandre de Montjoye, Aaron Clauset
year: 2010
venue: Physical Review E 81, 046106
doi: 10.1103/PhysRevE.81.046106
arxiv: 0910.0165
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2010-good-modularity-degeneracy.pdf sha256:ef2dcc72f62a9a839c5a3289aa9712978f5ba48a14d485cb13658d69556ed8ab
code: none read here
read: abstract
read_parts: [abstract (first review); not re-read]
retrieved: 2026-11-30
record: openalex W2061099285
cites: []
cited_by: [zhang-2014-significant, peixoto-2021-descriptive]
area: r3-communities
```

Modularity has exponentially many high-scoring, structurally different partitions and typically no clear maximum. **Takeaway.** One deterministic run is repeatable, not stable: stability needs seed ensembles (quality protocol). 
**Safe claims and do-not-claim.** Safe: modularity's landscape is degenerate. Do not claim a numeric degeneracy for our graphs.

**Citation leads.** Calatayud et al. 2019 (solution landscape).

**Decision proposed.** adopt as rationale.

## gottesburen-2022-detmtkahypar

```yaml
title: Deterministic Parallel Hypergraph Partitioning
authors: Lars Gottesbüren, Michael Hamann
year: 2022
venue: Euro-Par 2022 (arXiv 2021)
doi: 10.1007/978-3-031-12597-3_19
arxiv: 2112.12704
fulltext: https://arxiv.org/abs/2112.12704
local: /home/tux/graphlab/papers/communities/2022-gottesbueren-detmtkahypar.pdf sha256:7598e4f87694d9c1b60b5569bbba5848da6b48f7836d1bd0ca0994680d6cf707
code: https://github.com/kahypar/mt-kahypar @ master 2026-11-26 (MIT); files read by the earlier review: mt-kahypar/partition/preprocessing/community_detection/local_moving_modularity.cpp l. 113–170, presets/deterministic_preset.ini (copies in /home/tux/graphlab/sota-2026-11-26/papers/communities/code/)
read: full
read_parts: [whole body: §1–§5, Algorithms 1–6, Figs. 1–7]
retrieved: 2026-11-30
record: openalex W4288951584
cites: [hamann-2018-dslm, staudt-2016-plm]
cited_by: [krause-2025-detjet]
area: r3-communities
```

**Problem and contract.** Multilevel hypergraph partitioning whose result does not depend
on the thread count. Its Louvain preprocessing is the closest deterministic Louvain.

**How it works.** Random splitting into sub-rounds: the input range is cut into 256
equal chunks "regardless of number of threads"; each chunk seeds an RNG with (seed, first
index) and draws an 8-bit tag **per element**; a counting sort by tag gives the sub-rounds
(§2). Louvain: best moves computed in parallel per sub-round, volumes and assignments
applied after a barrier; volume updates sorted by (cluster, node) because volumes are
floats (code l. 137–170). Preset: 16 sub-rounds for Louvain, at most 5 sweeps per pass,
stop below 1% moved nodes; 3 sub-rounds for coarsening. Refinement reverts a sub-round
whose moves made the objective worse (§3), and suggests more sub-rounds when that
happens. Active sets: next round only neighbours of moved vertices, sorted for determinism.

**Results, with their conditions.** 2 × 64-core EPYC 7742, 1 TB; 94 hypergraphs. The
earlier review read: fewer sub-rounds do not hurt or even help quality (Fig. 1); whole
partitioner within 2× of the non-deterministic one.

**Limits.** Partitioning objective; the Louvain is a preprocessing step. Everything in
RAM. The per-element tag gives no storage locality: it is our ADR 0029 problem in RAM.
m1-04 measured that its constant 16 sub-rounds do not transfer to our Leiden (work 1.4–2.3×,
capped coarse levels).

**Takeaways for Everygraph.**
- Confirms that a sub-round assignment may be any fixed function of the element index and
  the seed. A **block-granular** assignment (one tag per block of consecutive elements)
  is the same construction with a coarser key; it keeps D14 if the block is defined by the
  graph. Where: `synthesis.md` § 2 option A.
- "Revert a bad sub-round" is a cheap keep-best rule at sub-round grain; it needs the exact
  objective change, which our integer sums give. Where: m4-12 S8 (oscillation).

**Safe claims and do-not-claim.** Safe: "Mt-KaHyPar splits elements into sub-rounds with per-element tags from 256 thread-independent chunks (§2)". Do not claim its 16 sub-rounds suit Leiden (m1-04 measured the opposite).

**Citation leads.** RandSort/RandDist [11 of the paper]; Mt-KaHyPar journal (TOPC 2023, arXiv 2303.17679); krause-2025-detjet.

**Decision proposed.** adopt as design reference for D14 constructions (no code reuse
needed); experiment with sub-round revert only after the afterburner A/B.

**Full read (round 2, 2026-11-30).** Whole body read. Like-for-like numbers: Mt-KaHyPar-S (same algorithms, non-deterministic)
is faster than SDet on all but 158 of 564 instances and never by more than 2× (§4.6,
Fig. 6, 64 threads); no geometric mean of the time ratio is given. Sub-rounds: Louvain
preprocessing 16, coarsening 3 (2 is best in quality but 12% slower; 1 oscillates),
refinement 5 (1 narrowly best). "The number of sub-rounds is not a trade-off": fewer
sub-rounds did not lose quality in any phase (Fig. 1). Deterministic preprocessing (a
synchronous Louvain on the bipartite representation) even **improves** quality over the
non-deterministic one (Fig. 5); the loss is in coarsening (one round, no back-out).
Floating-point community volumes are made deterministic by sorting updates by
(community, node) — our fixed-point integer adds avoid this sort. Sub-round split: 256
fixed chunks, seeded per chunk, 8-bit tags, stable counting sort. Speedups 28.7 (geo
mean) on 64 threads. Their lesson that "16 is enough" did not transfer to our local
moving: m1-04 finding 1 measured 1.4–2.3× more work with 4–16 sub-rounds
(`9f0476a5d069:lab/m1-04-det-leiden-scaling/README.md`).

## guimera-2004-fluctuations

```yaml
title: Modularity from fluctuations in random graphs and complex networks
authors: Roger Guimerà, Marta Sales-Pardo, Luís A. Nunes Amaral
year: 2004
venue: Physical Review E 70, 025101(R)
doi: 10.1103/PhysRevE.70.025101
arxiv: cond-mat/0403660
record: openalex W2111642621 (arXiv cond-mat/0403660)
fulltext: https://arxiv.org/pdf/cond-mat/0403660
local: /home/tux/graphlab/papers/r3-communities/2004-guimera-fluctuations.pdf sha256:e449e76db345cbcfcba2610ea1c44140aaf3d9adb067c4a0e4938d22bc7acc95
code: none
read: full
read_parts: [whole letter: Eq. 1–21, Figs. 1–2, note [20]]
retrieved: 2026-11-30
cites: []
cited_by: [zhang-2014-significant]
area: r3-communities
```

**Problem and contract.** How much modularity does a graph with no community structure
reach, only from fluctuations?

**How it works.** Analytic treatment for Erdős–Rényi graphs checked by simulated annealing.
Eq. 19 (ansatz): M_ER(S, p) = (1 − 2/√S) · (2/(pS))^(2/3), where S is the node count and
pS the mean degree. Scale-free (preferential attachment) graphs also reach finite
modularity; no closed form beyond m = 1 (Eq. 20–21).

**Results, with their conditions.** Fig. 1: Eq. 19 agrees with annealing values for
2/S < p ≪ 1. Arithmetic from Eq. 19 (ours): mean degree 55 (Friendster) gives about 0.11;
mean degree 4 gives about 0.63; mean degree 10 gives about 0.34.

**Limits.** ER graphs; real graphs have skewed degrees and clustering, which raise the
null value. The annealing optimum is higher than what Leiden finds on the same graph,
so the bound is a reference, not a test statistic.

**Takeaways for Everygraph.** A free, closed-form flag for a map region: if the modularity
of a region's split (with the region's own degrees) is not clearly above M_ER at the
region's internal mean degree, the split may be noise. Most at risk: deep regions with
small internal mean degree. Where: m4-07 (tile labels "subdivision"), m4-05. Cost: none.
Calibrate with one rewired-copy Leiden run per region on a sample (`synthesis.md` § 4).

**Safe claims and do-not-claim.** Safe: "sparse random graphs have high maximum
modularity; at mean degree 4 about 0.6 (Eq. 19)". Do not use Eq. 19 as a p-value.

**Citation leads.** Reichardt and Bornholdt 2006 "When are networks truly modular?";
McDiarmid and Skerman (modularity of random graphs, 2018–2020).

**Decision proposed.** adopt as a cheap flag; experiment for calibration.

**Full read (round 2, 2026-11-30).** Whole letter read. Eq. 19 is an ansatz, M_ER(S, p) = (1 − 2/√S)(2/(pS))^(2/3), checked
against simulated annealing only for S ≤ 200 (Fig. 1a); the large-S curve (Fig. 1b,
S ≤ 20,000) comes from the counting argument Eq. 9–16, not from optimization. Two points
the synthesis did not use: (1) **low-dimensional lattices are highly modular with no
fluctuation at all** (Eq. 4–6: M_1D = 1 − 2/√S; M_dD → 1 as S grows), and the authors use
the road network of Europe as their example. So on road graphs a high Q says nothing
about communities beyond geometry, and an ER bound cannot flag that; only a spatial or
lattice null could. (2) For growing scale-free (BA) graphs the modularity is
a + (1 − a)/m times (1 − 2/√S) with a = 0.165 (Eq. 21, S ≤ 400), so the ER bound at
the same mean degree under-estimates the null for skewed graphs, as the synthesis's
failure-mode note already says.

## hamann-2018-dslm

```yaml
title: Distributed Graph Clustering using Modularity and Map Equation
authors: Michael Hamann, Ben Strasser, Dorothea Wagner, Tim Zeitz
year: 2018
venue: Euro-Par 2018
doi: 10.1007/978-3-319-96983-1_50
arxiv: 1710.09605
fulltext: https://arxiv.org/abs/1710.09605
local: /home/tux/graphlab/papers/communities/2018-hamann-distributed-dslm.pdf sha256:1e3a3c8dc9c9aeee7ed249b88d711095f87891250c06df3bc68cdef5e08bf18f
code: https://github.com/kit-algo/distributed_clustering_thrill (not read)
read: full
read_parts: [whole body: §1–§5, Fig. 1–3, Tables 1–3]
retrieved: 2026-11-30
record: openalex W2887897489
cites: [staudt-2016-plm, rosvall-2011-hierinfomap]
cited_by: [gottesburen-2022-detmtkahypar, chhabra-2025-clustre]
area: r3-communities
```

**Problem and contract.** Louvain-style modularity and map-equation clustering on graphs
that do not fit one machine. Distributed (Thrill), randomized by a global seed.

**How it works.** Synchronous local moving (§3.1): a global hash of (node id, completed
rounds, seed) maps each node to one of a few sub-rounds. In a sub-round, active nodes move
against the clustering of the previous sub-round. A sub-round is a dataflow over two
distributed arrays sorted by node id (graph, clustering): zip, aggregate by cluster, emit
bids, aggregate by node, zip. So **every sub-round is a full sort-and-scan pass over the
graph**, and no step does random access. Thrill can spill to local SSD (§3, l. 151). Four
sub-rounds; "Using less results in problems with the convergence. Using more does not
significantly improve quality but increases running time" (§4). At most 8 rounds per
level. Preprocessing removes degree-zero nodes, compacts ids and randomizes the order.

**Results, with their conditions.** 2×14-core Xeon E5-2660 v4 hosts, 128 GiB, 16 threads
per host, 10 seeds. Table 2, modularity: Friendster Louvain 0.622, PLM 0.627, DSLM-Mod
0.616; LiveJournal 0.752 / 0.752 / 0.749. Infomap, directed Infomap and RelaxMap: "oom" on
Friendster and uk-2007-05 (Table 1–2). §4.2: synchronous moves avoid the high-degree
"accumulation" seen in sequential local moving on LFR graphs.

**Limits.** Distributed; times not comparable with one machine. Quality is a mean of 10
seeds; no stability across thread or host counts is claimed. The 4-sub-round count is
tuned for a sort-based pass, where each sub-round costs a whole graph pass.

**Takeaways for Everygraph.**
- The I/O shape of synchronous local moving is a choice. DSLM pays one full graph pass
  per sub-round (fully external: state is not in RAM either). In a semi-external design
  (state in RAM), a sub-round only needs the lists of its own nodes, so the whole sweep can
  cost one store read if a sub-round's nodes are contiguous in storage. Where: the design
  note of this area (`synthesis.md` § 2).
- A fully external Leiden (state not in RAM, r8-scale) would look like DSLM: few sub-rounds,
  each a sort-based pass. Cost: about 4 graph passes per sweep. Test: none now (defer to r8).
- The Infomap "oom" is from 2018 code on 128 GiB hosts; it is evidence for scale, not for
  today's Infomap memory use.

**Safe claims and do-not-claim.** Safe: "DSLM uses four hashed sub-rounds; fewer do not converge (§4)"; "Friendster PLM 0.627, Louvain 0.622, DSLM-Mod 0.616 (Table 2, mean of 10 seeds)". Do not claim DSLM is deterministic across host counts: not stated.

**Citation leads.** Thrill (external-memory dataflow); Hamann's thesis; Zeitz's distributed Leiden follow-ups; uk-2007-05 results; the preliminary sub-round study [24] of the paper.

**Decision proposed.** monitor (as the reference for a fully external design); use its
evidence on sub-round counts in the I/O design note.

**Full read (round 2, 2026-11-30).** Whole body read. Details that matter: DSLM uses 4 sub-rounds and at most 8 rounds per
level; fewer gave convergence problems. Its preprocessing **randomizes the node order**
"to be independent of input order and to improve load balancing", which removes any
locality, as option E does. Modularity (Table 2, 10 seeds): LiveJournal DSLM-Mod 0.749
vs PLM 0.752; Orkut 0.658 vs 0.666; Friendster 0.616 vs 0.627 (Louvain 0.622). On LFR,
synchronous first-level moving avoided the high-degree "accumulation" of sequential
local moving and recovered the ground truth better; after contraction it merged true
clusters (resolution limit). Seed-to-seed ARI of modularity optimizers is low on social
graphs (Table 3: e.g. Orkut 0.63–0.66 for PLM and Louvain), high on web graphs (≈ 0.99).
Infomap and RelaxMap ran out of 128 GB on Friendster and uk-2007.

## jeub-2018-consensus

```yaml
title: Multiresolution Consensus Clustering in Networks
authors: Lucas G. S. Jeub, Olaf Sporns, Santo Fortunato
year: 2018
venue: Scientific Reports 8:3259
doi: 10.1038/s41598-018-21352-7
arxiv: 1710.02249
record: openalex W2963041679 (arXiv 1710.02249)
fulltext: https://arxiv.org/pdf/1710.02249
local: /home/tux/graphlab/papers/r3-communities/2018-jeub-consensus.pdf sha256:87ce6a43b8166c883e3c37e06b6d105be56298855dcd159102f6085c4b58cc0f
code: none read
read: partial
read_parts: [abstract, introduction (contributions, relation to LF consensus and ModBP), Fig. 1 setup, ensemble-size discussion]
retrieved: 2026-11-30
cites: [lancichinetti-2012-consensus, zhang-2014-significant]
cited_by: []
area: r3-communities
```

**Problem and contract.** Build a hierarchy of significant communities from an ensemble of
partitions across resolutions.

**How it works.** Sample resolutions evenly in the "event" space of modularity; build the
co-classification of node pairs; cluster it with a modularity whose null model is the
ensemble itself, so only co-classification above chance counts; recurse inside each
cluster until no significant sub-cluster remains. It does not find communities in random
networks (introduction).

**Results, with their conditions.** Synthetic benchmarks of 1,000–10,000 nodes with
ensembles of 250–1,000 partitions. The smallest detectable community depends on the
ensemble size and the significance level.

**Limits.** Hundreds of runs; co-classification over node pairs. Not for 10^9 edges.

**Takeaways for Everygraph.** Same stop principle as zhang-2014-significant, from
ensembles. A cheap restriction: co-classification only on edges (what FastEnsemble does),
O(runs × m). For the map, the per-edge support (share of seeds that keep an edge inside
one region) is an uncertainty layer that costs R runs. Where: m4-05, a future m9-10.

**Safe claims and do-not-claim.** Safe: "an ensemble-based null avoids communities in
random graphs (Jeub et al. 2018)". Do not claim feasibility at Friendster scale.

**Citation leads.** lancichinetti-2012-consensus; ModBP; tabatabaee-2025-fastensemble; ECG.

**Decision proposed.** defer (offline evaluator on small graphs).

## krause-2025-detjet

```yaml
title: Deterministic Parallel High-Quality Hypergraph Partitioning
authors: Robert Krause, Lars Gottesbüren, Nikolai Maas
year: 2025
venue: arXiv (ALENEX-style engineering paper)
arxiv: 2504.12013
fulltext: https://arxiv.org/abs/2504.12013
local: /home/tux/graphlab/sota-2026-11-26/papers/communities/2025-krause-det-mtkahypar.pdf sha256:dfc1e18f636396b04297a8787d036aefc55fc9d9e0eac3ae1066e557e942c538
code: https://github.com/kahypar/mt-kahypar (presets since v1.5.2; not read here)
read: full
read_parts: [whole body: §1–§8, Algorithms 1–4, Table 1, Figs. 1–12, Appendices A–C]
retrieved: 2026-11-30
record: openalex W4416542748
cites: [gottesburen-2022-detmtkahypar]
cited_by: [gilbert-2026-pleiden]
area: r3-communities
```

**Problem and contract.** Close the quality gap of deterministic Mt-KaHyPar (Jet
refinement made deterministic; better deterministic coarsening).

**How it works.** (i) Jet's afterburner: a synchronous filter that recomputes each
candidate's gain as if higher-priority candidates had moved. (ii) Prefix doubling (§6):
100 sub-rounds of one vertex each (sequential), then each sub-round doubles in size up to
1% of the vertices, so early decisions see clusters that already formed. (iii) Swap
prevention (§6): pairs with T[u] = v and T[v] = u are found before the commit and one of
them stays.

**Results, with their conditions.** §7.2: the old deterministic coarsening was 1.5%
below non-deterministic in the geometric mean (0.6% on graphs); bug fix + swap
prevention + prefix doubling close the gap; prefix doubling improves initial partitions,
not final ones; deterministic coarsening 16% (old) and 24% (new) slower than
non-deterministic (EPYC 9684X, 64 cores, their set).

**Limits.** Partitioning, hypergraphs; refinement downstream compensates bad coarsening,
which Leiden's level 0 does not have.

**Takeaways for Everygraph.**
- Swap prevention is the cheap generalization of our singleton smaller-label rule; it
  matters more if sub-rounds become block-granular (more neighbours decide together).
  Where: m4-12 S8; the I/O design (`synthesis.md` § 2). Cost: one pass over the sub-round's
  targets. Test: E1 with and without it.
- Prefix doubling adds barriers and many tiny serial sub-rounds; out of core each tiny
  sub-round is a dependent read. It conflicts with block-granular I/O unless the tiny
  sub-rounds are blocks too.

**Safe claims and do-not-claim.** Safe: "swap prevention and a bug fix closed a 1.5% deterministic coarsening gap; prefix doubling improved only initial partitions (§7.2)". Do not claim the gains for modularity or Leiden.

**Citation leads.** Jet (GPU, Gilbert et al.); Mt-KaHyPar releases v1.5.2–v1.6 changelogs; Appendix B ablation.

**Decision proposed.** experiment (swap prevention together with E1); defer prefix doubling.

**Full read (round 2, 2026-11-30).** Whole body read, with Appendices A–C. Three facts change how this work is cited.
(1) **The 1.15× is not a price of determinism.** §7.5 compares DetJet (deterministic,
Jet refinement) with Mt-KaHyPar-Default (non-deterministic, parallel FM refinement):
two different refinement algorithms. The like-for-like numbers are in §7.2: the
deterministic coarsening (a synchronous clustering by local moving, the part closest to
Leiden's local moving) is 1.16× (old schedule) and 1.24× (prefix doubling) the time of
non-deterministic coarsening, 64 cores. Mt-KaHyPar-SDet (all phases synchronous label
propagation) is about 2× faster than DetJet, not slower.
(2) **Their sub-round count is not small.** Prefix doubling runs 100 one-vertex
sub-rounds, then doubles each sub-round up to 1% of the vertices; the rest takes about
100 more sub-rounds of 1%. That is about 200 sub-rounds per coarsening pass, more than
our 64–128 on lj and orkut. Few sub-rounds (r = 3) was the 2022 setting.
(3) Refinement dominates DetJet's time on large instances (Fig. 12), so the 1.15× is
diluted by the phase that is not local moving.
Other details: tie-breaks and selection by sort, prefix sum and binary search;
deterministic flows from the uniqueness of inclusion-minimal and -maximal min cuts
(Picard–Queyranne), with a non-deterministic flow solver; a subtle termination-check bug
that broke determinism. Instances include livejournal, orkut, twitter-2010, friendster.

## lancichinetti-2008-lfr

```yaml
title: Benchmark graphs for testing community detection algorithms
authors: Andrea Lancichinetti, Santo Fortunato, Filippo Radicchi
year: 2008
venue: Physical Review E 78:046110
doi: 10.1103/PhysRevE.78.046110
arxiv: 0805.4770
fulltext: https://arxiv.org/pdf/0805.4770
local: /home/tux/graphlab/papers/r3-communities/2008-lfr.pdf sha256:88445a51177b85d037e65e45a5e911fb7d4a6765c2cd670e69cb702e448a0633
code: none read here
read: full
read_parts: [whole paper: §I–§IV, construction steps 1–5, Figs. 1–8]
retrieved: 2026-11-30
record: openalex (citegraph, both seed files)
cites: [fortunato-2007-resolution]
cited_by: []
area: r3-communities
```

**Problem and contract.** The Girvan–Newman benchmark (128 nodes, equal degrees, equal groups) cannot separate methods.

**How it works.** Power-law degrees (exponent γ) via the configuration model; power-law community sizes (β); each node shares a fraction 1 − µ of its links inside its community; nodes are placed by a "homeless node" process and rewired to approach µ.

**Results, with their conditions.** Generation time linear in edges, practical to 10^5–10^6 nodes (2008). Simulated-annealing modularity starts to fail at small µ because of the resolution limit, worse for N = 5,000 than 1,000; the per-node µ is a bell curve, not exact.

**Limits.** Power-law assumptions; every node is in a community; later work found LFR's own ground-truth communities can be disconnected (park-2024-wellconnected).

**Takeaways for Everygraph.** The planted-graph arm of the quality protocol (synthesis § 4) should state which LFR parameters it uses and check that the planted communities are connected before scoring against them (park-2024). External-memory LFR generators exist up to 68 G edges (hamann-2018-dslm). Where: m4-05.

**Safe claims and do-not-claim.** Safe: "LFR adds heterogeneous degrees and community sizes, controlled by µ". Do not treat LFR ground truth as real-world truth.

**Citation leads.** Lancichinetti & Fortunato 2009 (directed/weighted LFR; comparative analysis, in communities/); Hamann et al. 2018 external-memory LFR.

**Decision proposed.** adopt for the planted arm of the protocol, with the connectivity check.

## lancichinetti-2012-consensus

```yaml
title: Consensus clustering in complex networks
authors: Andrea Lancichinetti, Santo Fortunato
year: 2012
venue: Scientific Reports 2:336
doi: 10.1038/srep00336
arxiv: 1203.6093
record: openalex W2070746915 (arXiv 1203.6093)
fulltext: https://arxiv.org/pdf/1203.6093
local: /home/tux/graphlab/papers/r3-communities/2012-lancichinetti-consensus.pdf sha256:a1b8aca40e4c74b7c83b9190eea846a52270f79234e89d786091cbd5eb5c44cb
code: none
read: full
read_parts: [whole paper: §I–§III, Methods, Appendices A–C, Figs. 1–12]
retrieved: 2026-11-30
cites: []
cited_by: [jeub-2018-consensus, tabatabaee-2025-fastensemble]
area: r3-communities
```

Run a stochastic method n_P times, build the consensus (co-classification) matrix,
threshold at τ, re-cluster, repeat until stable. More stable and more accurate on LFR.
**Takeaway.** The baseline of consensus methods; our determinism makes one run
repeatable, not stable, so a seed ensemble is still the way to measure stability.
**Safe claims.** "Consensus improves stability and accuracy on LFR". **Do not claim** it
is affordable at Friendster scale. 
**Citation leads.** ECG; FastConsensus; jeub-2018-consensus.

**Decision proposed.** defer (offline).

**Full read (round 2, 2026-11-30).** Whole paper with Methods and Appendices A–C read. The consensus matrix is n × n
(co-occurrence fraction over n_P runs), thresholded at τ, re-clustered until
block-diagonal; usually one iteration. Needs r ≈ 50 runs to stabilize (Fig. 7); τ is
method-dependent (low for Louvain). Tests: LFR with 1,000 and 5,000 nodes; stability on
C. elegans (453 nodes) and an APS subset (5,696 nodes) because the full APS graph
(445 k nodes) was "too computationally expensive". So the matrix form does not scale,
which the synthesis already says; the edge-restricted form (only pairs that are edges,
tabatabaee-2025-fastensemble) is the scalable variant. Useful for m4-06: clusters of
consecutive snapshots are matched by best Jaccard index in both directions, and a match
that is not mutual starts a new cluster — a simple, published rule for stable ids
across rebuilds.

## lu-2015-grappolo

```yaml
title: Parallel heuristics for scalable community detection (Grappolo)
authors: Hao Lu, Mahantesh Halappanavar, Ananth Kalyanaraman
year: 2015
venue: Parallel Computing 47
doi: 10.1016/j.parco.2015.03.003
arxiv: 1410.1237
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2015-lu-grappolo.pdf sha256:e6bf688c04e6e56561d1b43e520ec17e70a6adf3a0b3c46243e329369b423adb
code: none read here
read: secondary
read_parts: [results read by the first review; § 5.4 re-read by the second review (sota-2026-11-26/communities.md § 1)]
retrieved: 2026-11-30
record: openalex W2558632230
cites: []
cited_by: [sahu-2024-gveleiden]
area: r3-communities
```

Parallel Louvain with vertex following, colouring (conflict-free moves by colour class) and minimum-label tie rules. Without colouring, fully synchronous rounds plus the minimum-label rule are stable 'regardless of the number of cores' (§ 5.4). Colour classes give soc-LiveJournal 0.7514 vs 0.7268 for serial Louvain (8 threads).
**Takeaway.** Colouring removes adjacent conflicts, which block-granular sub-rounds create; but colour classes scatter in storage, so a colour-class sub-round has the I/O shape of today's sub-rounds. Prefer swap prevention or the afterburner for conflicts (synthesis § 2). **Safe claims:** 'synchronous Louvain with a min-label rule is thread-count independent (Grappolo § 5.4)'. 
**Citation leads.** Halappanavar et al. 2017 (Grappolo on Intel/ARM); Vite (ghosh 2018).

**Decision proposed.** reject colouring for the out-of-core path.

## mhembere-2019-graphyti

```yaml
title: Graphyti: A Semi-External Memory Graph Library for FlashGraph
authors: Disa Mhembere, Da Zheng, Carey E. Priebe, Joshua T. Vogelstein, Randal Burns
year: 2019
venue: arXiv
arxiv: 1907.03335
fulltext: https://arxiv.org/abs/1907.03335
local: /home/tux/graphlab/papers/communities/2019-mhembere-graphyti.pdf sha256:d2bd568e5b45318ecce2b904a105d89f918a71210ec3efa4b7f5e8672f42409d
code: https://github.com/flashxio/graphyti (not read)
read: full
read_parts: [whole paper: §1–§6, Figs. 1–8]
retrieved: 2026-11-30
record: openalex W2954861081
cites: []
cited_by: []
area: r3-communities
```

**Problem and contract.** Semi-external (O(n) in RAM, O(m) on SSD) graph algorithms on
FlashGraph, with asynchronous I/O and a page cache of its own.

**How it works.** Louvain (§4.6) never rewrites the graph: "Avoid graph structure
modification". Lazy deletion with a partitioned bitmap and a community representative
per community; higher levels are messages and metadata over the level-0 edges.

**Results, with their conditions.** Fig. 8: twice as fast as a version that writes each
level to a RAM disk. No modularity, no graph sizes for Louvain in the section read.

**Limits.** No quality evidence; deeper levels pay growing messaging cost (stated).

**Takeaways for Everygraph.** M1-02 rejected "never build level 1" (L4) on arithmetic
(about 3× the spill path). Nothing here changes that: Graphyti gives no Friendster-scale
number. The design rule that matters is the one already adopted: a sub-round's reads must
be known ahead (FlashGraph's selective, asynchronous reads), as ADR 0029's read-ahead does.

**Safe claims and do-not-claim.** Safe: "a semi-external Louvain exists that avoids
rewriting levels". Do not claim it reaches in-RAM quality: not reported.

**Citation leads.** FlashGraph (FAST'15); Zheng et al., SAFS.

**Decision proposed.** reject (L4 already rejected; nothing new).

**Full read (round 2, 2026-11-30).** Whole paper read (6 pages). The Louvain section (§4.6) is short: Graphyti avoids
rewriting the graph between levels by lazy deletion and a community representative per
cluster, so higher levels are messages and metadata over the level-0 store; it is 2×
faster than materializing each level into a RAM disk (Fig. 8), with the gain at early
levels and a growing messaging cost at deeper levels. No modularity values, no seed
spreads, no determinism, no graph size for Louvain stated beyond the Twitter set-up
(1.5 G edges, ≤ 4 GB RAM, 2 GB page cache). Other principles transfer: push instead of
pull to cut I/O (1.8× fewer bytes for PageRank), multi-source BFS to reuse fetched pages.
For us the "no materialized levels" idea is the opposite of our choice (levels ≥ 1 are
small and stay in RAM, aggregation writes them once); it is weak evidence because no
quality or byte counts are given for Louvain.

## newman-2016-equivalence

```yaml
title: "Community detection in networks: Modularity optimization and maximum likelihood are equivalent"
authors: M. E. J. Newman
year: 2016
venue: Physical Review E 94:052315
doi: 10.1103/PhysRevE.94.052315
arxiv: 1606.02319
fulltext: https://arxiv.org/pdf/1606.02319
local: /home/tux/graphlab/papers/r3-communities/2016-newman-equivalence.pdf sha256:6ba8cc38560046f3c003287de41ccf80d527d66f11335efef1ae1f7538b36065
code: none read here
read: full
read_parts: [whole paper: §I–§IV, Eq. 1–18, Fig. 1, Table I]
retrieved: 2026-11-30
record: openalex (citegraph, both seed files)
cites: [zhang-2014-significant, fortunato-2007-resolution, guimera-2004-fluctuations]
cited_by: []
area: r3-communities
```

**Problem and contract.** Give modularity a principled derivation and a value for its resolution γ.

**How it works.** Maximizing the degree-corrected planted-partition likelihood with known ω_in, ω_out equals maximizing generalized modularity Q(γ) with γ = (ω_in − ω_out)/(ln ω_in − ln ω_out) (Eq. 14–15). ω_in and ω_out are estimated from a partition by Eq. 17–18, which need only the in-group edge count, the between-group count and the community degree sums κ_r; iterate partition → γ → partition.

**Results, with their conditions.** On synthetic planted-partition graphs (q equal groups of 250) the iteration recovers the true γ; on 8 small real networks γ ranges 0.59–3.63, mostly ≠ 1, larger with more communities; usually within a few percent after one iteration, never more than ten (simulated annealing).

**Limits.** Assumes all communities statistically alike (one ω_in, one ω_out) and favours equal sizes; no convergence guarantee on real graphs; only small graphs.

**Takeaways for Everygraph.** (1) The γ estimate needs only quantities every hierarchy level already stores (internal weight and degree sum per community), so a "γ suggested by the data" can be reported per level for free — useful for m4-02 (objectives and resolution) and for labelling a map level whose γ is far from 1 [I]. (2) "Modularity assumes alike communities" is a stated limitation to put beside D16's choice of modularity for maps. Running the iteration costs one more Leiden per step.

**Safe claims and do-not-claim.** Safe: "modularity with resolution γ is the maximum-likelihood objective of the degree-corrected planted-partition model, with γ given by Eq. 15". Do not claim the iteration converges on real graphs.

**Citation leads.** Karrer & Newman 2011 (DC-SBM, pending); Newman & Reinert 2016 (number of communities); Zhang & Moore 2014.

**Decision proposed.** adopt as a reported diagnostic (γ per level from the quotient); experiment before using it to choose γ.

## nguyen-2021-parallelleiden

```yaml
title: Leiden-Based Parallel Community Detection (BSc thesis; NetworKit ParallelLeiden)
authors: Fabian Nguyen (advisors M. Hamann, L. Gottesbüren)
year: 2021
venue: Bachelor thesis, Karlsruhe Institute of Technology
fulltext: (KIT thesis PDF, copy of the earlier review)
local: /home/tux/graphlab/papers/communities/2021-nguyen-parallel-leiden.pdf sha256:72a46aa3970f87548432e75687b0512115716f13fa073f9b28b8103dbe2456bd
code: github (Ngu), merged into NetworKit as ParallelLeiden (not read)
read: full
read_parts: [whole thesis: chapters 1–6, Algorithms 3.1–4.2, Figs. 5.1–5.12, Table 5.1]
retrieved: 2026-11-30
record: none (thesis; cited by gilbert-2026-pleiden as NetworKit Leiden)
cites: [staudt-2016-plm, traag-2019-leiden]
cited_by: []
area: r3-communities
```

**Problem and contract.** Parallelize Leiden in NetworKit: local moving with the active-node queue, and the refinement.

**How it works.** Local moving = PLM's asynchronous loop plus a shared, locked queue of active nodes fed in batches of 1,000 (CAS on an in-queue flag). Refinement = **greedy** (no random choice: "not implemented in leidenalg and no noticeable effect"), fully parallel with one lock per refined community, a re-check that the node is still a singleton, and accepted stale choices of target. Coarsening from NetworKit. Explicit shuffling only within per-thread parts.

**Results, with their conditions.** 2 × 64-core machine, 3 iterations, 5 runs: modularity "virtually identical" to igraph and leidenalg; orkut ranges 0.6813–0.6944 across runs and implementations. uk-2007 (3.3 G edges): total speedup 15.8 at 64 threads; refinement 28× at 128, local moving at most 12.5× at 32 and slower beyond (Table 5.1). **Order matters for time**: on europe-osm a pre-shuffled id order takes 5–20% longer, and in-code shuffling made it 53 s instead of 36 s; modularity unchanged.

**Limits.** One student thesis; no determinism; greedy refinement gives up Leiden's asymptotic guarantees (gilbert-2026 notes NetworKit's lack of the random join); locking limits scaling past 32 threads.

**Takeaways for Everygraph.** (1) In-RAM evidence that id locality saves time on road graphs even for the asynchronous algorithm — the same locality our sub-round rule destroys in the deterministic mode (§ 1.4 of the synthesis) [P]. (2) Our greedy deterministic refinement follows the same compromise as NetworKit (no random join); m4-01 already plans the seeded randomized merge. (3) Local moving stops scaling around 32 threads in both PLM and this code, so the ceiling is not unique to our design.

**Safe claims and do-not-claim.** Safe: "NetworKit's parallel Leiden uses greedy, lock-based refinement and scaled to 15.8× on uk-2007". Do not claim it is deterministic or that it keeps Leiden's asymptotic guarantees.

**Citation leads.** Verweij 2020 MSc (lock-free parallel Leiden; pending); Hamann 2021 PhD "Scalable Community Detection" (KIT, DOI 10.5445/IR/1000133317, in the citation graph).

**Decision proposed.** adopt as evidence for locality (E1 road arm) and for the randomized-refinement item of m4-01.

## niu-2026-convergent-louvain

```yaml
title: Parallel Louvain Algorithms with Convergence Guarantee
authors: Jason Niu, M. Yusuf Özkaya, Ahmet Erdem Sarıyüce, Ümit V. Çatalyürek
year: 2026
venue: IPDPS 2026, pp. 73–86
doi: 10.1109/IPDPS65963.2026.00019
fulltext: none (closed; Semantic Scholar openAccessPdf CLOSED)
code: none read here
read: abstract
read_parts: [abstract from Semantic Scholar API]
retrieved: 2026-11-30
record: semantic scholar 28b5ded28f12628fb89af55fbca3f7e35930639e; dblp conf/ipps/NiuOSC26
cites: []
cited_by: []
area: r3-communities
```

**Problem and contract.** Parallel Louvain implementations lack convergence guarantees and use stale modularity data.

**How it works (abstract).** Two local-move schemes with provable convergence: distance-2 community colouring (exact but costly) and "community versioning" (version numbers enforce consistency). OpenMP.

**Results (abstract).** Versioning matches state-of-the-art speed and modularity on large real graphs. No numbers read.

**Takeaways for Everygraph.** Relevant to the coarse-level oscillation found in m1-04 (levels ending at the iteration cap): a convergence-guaranteed schedule may be the principled fix. Whether versioning is deterministic is unknown. The text is needed before any decision; listed in missing.md.

**Safe claims and do-not-claim.** Safe: "Niu et al. claim the first parallel Louvain with provable convergence". Do not claim anything about its cost or determinism.

**Citation leads.** qie-2022-isolatesets (distance-2 sets); cordasco-2011-semisync.

**Decision proposed.** read in full when the owner obtains the text (missing.md).

## noack-2009-layout

```yaml
title: Modularity clustering is force-directed layout
authors: Andreas Noack
year: 2009
venue: Physical Review E 79, 026102
doi: 10.1103/PhysRevE.79.026102
arxiv: 0807.4052
record: openalex W2047583926 (arXiv 0807.4052)
fulltext: https://arxiv.org/pdf/0807.4052
local: /home/tux/graphlab/papers/r3-communities/2009-noack-layout.pdf sha256:158bffb909d0f5cbe9cf67f63775286b6e8ce4c7c1d898eae141b946a149d615
code: none
read: partial
read_parts: [abstract, §II energy models and modularity, §III–IV main result statements, discussion of interpretability]
retrieved: 2026-11-30
cites: []
cited_by: []
area: r3-communities
```

**Problem and contract.** Relates layout quality (attraction–repulsion energy) to
clustering quality (modularity).

**How it works.** The (a, r)-energy models with edge attraction and degree-weighted
repulsion subsume modularity: layouts of optimal energy are relaxations of clusterings of
optimal modularity (LinLog when a = 0, r = −1).

**Results, with their conditions.** Theory plus small examples.

**Limits.** Optimal layouts and optimal clusterings, not what heuristics reach.

**Takeaways for Everygraph.** Supports Q2: a modularity hierarchy and a degree-repulsion
force layout tell the same story, so a map built from both is internally consistent. It
also means the layout will draw modularity's random-graph "communities" as visual clusters
too: the map's honesty cannot rely on the layout to expose weak splits. Where: r4-maps
(layout), m4-07.

**Safe claims and do-not-claim.** Safe: "modularity and LinLog-type layouts optimize
consistent objectives". Do not claim a ForceAtlas2 layout is a modularity relaxation
without checking its energy model.

**Citation leads.** Noack LinLog (2007); ForceAtlas2 (Jacomy 2014).

**Decision proposed.** adopt as rationale (no code).

## park-2024-wellconnected

```yaml
title: Well-connectedness and community detection
authors: Minhyuk Park, Yasamin Tabatabaee, Vikram Ramavarapu, Baqiao Liu, Vidya Kamath Pailodi, Rajiv Ramachandran, Dmitriy Korobskiy, Fabio Ayres, George Chacko, Tandy Warnow
year: 2024
venue: PLOS Complex Systems 1(3)
doi: 10.1371/journal.pcsy.0000009
arxiv: 2303.02813 (v2 "Well-Connected Communities in Real-World and Synthetic Networks")
record: openalex W4404059958 (Semantic Scholar 911bda526973cf9f5e5b910ec1b1b9da08e30442)
fulltext: https://arxiv.org/pdf/2303.02813 (latest arXiv version, not the journal text)
local: /home/tux/graphlab/papers/r3-communities/2024-park-wellconnected.pdf sha256:0d82d417eb469e4ce027f4784c94bc0b06ae2b14fcbc29c95a7f246a5d0c9ca9
code: CM pipeline (github.com/illinois-or-research-analytics/cm_pipeline; not read)
read: full
read_parts: [whole arXiv v2: Results, Discussion, Materials and Methods, Figs. 1–9, Table 1]
retrieved: 2026-11-30
cites: [traag-2019-leiden]
cited_by: [tabatabaee-2025-fastensemble, dindoost-2026-wcc]
area: r3-communities
```

**Problem and contract.** Are the clusters of common methods well connected (minimum edge
cut above a slowly growing bound)?

**How it works.** A cluster of n nodes is well connected if its minimum edge cut is above
f(n) = log10 n. The Connectivity Modifier (CM) post-processes a clustering: drop trees and
small clusters, split clusters by min cuts until well connected, re-cluster parts.

**Results, with their conditions.** Open Citations (75 M nodes), Leiden-modularity: "98.7%
of 2,184 clusters ... had a minimum edge cut size of 1". Leiden-CPM at high resolution:
well connected but lower node coverage. Infomap: 5% (orkut) to 92.4% well-connected
clusters, and disconnected clusters up to 75% on orkut.

**Limits.** The bound log10 n is a choice; min-cut cost per cluster; CM lowers coverage.

**Takeaways for Everygraph.** Our Leiden guarantees connectivity, not well-connectedness.
A map region with min cut 1 is a region held by one edge: the map should not show it as a
strong community. Add "share of regions with min cut ≤ log10 n" to the quality protocol
(m4-05), computed on a sample of regions (min cut per region in RAM). Cost: moderate.

**Safe claims and do-not-claim.** Safe: "modularity-Leiden clusters on a large citation
graph were almost all cut by one edge (their Fig. 1)". Do not generalize to social graphs
without our own count.

**Citation leads.** dindoost-2026-wcc; CM++ (JOSS 2024); Wedell et al. 2022; tabatabaee-2025-fastensemble.

**Decision proposed.** adopt the metric in the quality protocol; reject CM in the product (coverage loss).

**Full read (round 2, 2026-11-30).** Whole arXiv v2 read (2023; the card's DOI is the 2024 journal version, not re-read).
Facts for the protocol: f(n) = log10 n is chosen as a deliberately mild bound, below
Traag's CPM bound r(n − 1) for n ≥ 239; on Open Citations (75 M nodes, 1.36 G edges)
98.7% of 2,184 Leiden-modularity clusters of size ≥ 11 have min cut 1 (Fig. 1); lower
CPM resolution gives larger, less connected clusters. Infomap is well connected for only
5% of orkut clusters and leaves 75% of them disconnected; Leiden leaves none
disconnected. CM (remove degree ≤ f(n) nodes, VieCut min cut, recluster) keeps at most
68.7% (Open Citations) and 24.6% (CEN) node coverage. On LFR emulations of the same
graphs, coverage falls less than on the real graphs, and LFR's own ground truth is often
disconnected, so LFR accuracy is questionable as a proxy (Discussion). Min cuts were
computed per cluster with VieCut; no total cost is reported. For maps: "only portions of
a network may exhibit community structure" supports labelling weak regions rather than
forcing them (T8).

## peel-2017-metadata

```yaml
title: The ground truth about metadata and community detection in networks
authors: Leto Peel, Daniel B. Larremore, Aaron Clauset
year: 2017
venue: Science Advances 3(5): e1602548
doi: 10.1126/sciadv.1602548
arxiv: 1608.05878
record: openalex W2513567506
fulltext: https://arxiv.org/pdf/1608.05878
local: /home/tux/graphlab/papers/r3-communities/2017-peel-metadata.pdf sha256:5279dfe594b63f2c04bd63a7db108254ac1013809c362f50015b2c506a80d17d
code: BESTest and neoSBM re-implemented in clust-libreville-rs `src/assess.rs` (MIT; not Peel's code)
read: partial
read_parts: [abstract, introduction, Theorems 1 and 3 statements (no uniqueness; No Free Lunch), BESTest and neoSBM outlines]
retrieved: 2026-11-30
cites: [yang-2012-groundtruth]
cited_by: [clustlibreville-2026]
area: r3-communities
```

**Problem and contract.** Is it valid to score community detection by agreement with node
metadata treated as ground truth?

**How it works.** Theorem 1: for a fixed network, many generative partitions can produce
it, so no algorithm can uniquely recover "the" communities. Theorem 3: a No Free Lunch
theorem — no method is best over all community detection tasks. Two tools relate metadata
to structure: BESTest (a likelihood test of the metadata partition under the DC-SBM,
p-value by permuting labels) and neoSBM (how many nodes leave their metadata group as
leaving gets cheaper).

**Results, with their conditions.** Synthetic and real networks (small to medium).

**Limits.** Model-based tests; at our scale only the closed-form statistics are cheap.

**Takeaways for Everygraph.** The quality protocol must not treat SNAP ground-truth groups
(yang-2012-groundtruth) as truth: report precision/recall as agreement with one kind of
metadata, never as accuracy. BESTest's statistic is closed form from block edge counts,
so "does this metadata explain the graph as well as our level?" is cheap for a user's
attribute column (m4-08 community tools). Where: m4-05, m4-08.

**Safe claims and do-not-claim.** Safe: "metadata are not ground truth; no community
detection method is best for every task (Theorems 1 and 3)". Do not use it to dismiss
ground-truth comparisons altogether.

**Citation leads.** Newman and Clauset 2016 (structure and inference with metadata);
Hric, Darst, Fortunato 2014.

**Decision proposed.** adopt (protocol wording; metadata comparison as a tool later).

## peixoto-2014-nestedsbm

```yaml
title: Hierarchical block structures and high-resolution model selection in large networks
authors: Tiago P. Peixoto
year: 2014
venue: Physical Review X 4, 011047
doi: 10.1103/PhysRevX.4.011047
arxiv: 1310.4377
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2014-peixoto-nested-sbm.pdf sha256:633c0433fbb90a8734c9ca6878052fad05f860ba20219bf231cb112530d875fa
code: none read here
read: secondary
read_parts: [results read by the first review; not re-read]
retrieved: 2026-11-30
record: openalex W1928856156
cites: []
cited_by: [peixoto-2021-descriptive]
area: r3-communities
```

Nested SBM: a hierarchy of block models fitted by minimum description length; the hierarchy stops where a level with one block describes the data best. **Takeaway.** It is the principled answer to Q3 (a level is informative if it shortens the description). At our scale too slow on one machine (peixoto-2021-descriptive). 
**Safe claims and do-not-claim.** Safe: nested SBM selects hierarchy depth by description length. Do not quote speeds without the 2021 text.

**Citation leads.** graph-tool docs; Peixoto 2017 (non-parametric SBM).

**Decision proposed.** defer (offline evaluator on ≤ 10^7 edges).

## peixoto-2017-microcanonical

```yaml
title: Nonparametric Bayesian inference of the microcanonical stochastic block model
authors: Tiago P. Peixoto
year: 2017
venue: Physical Review E 95, 012317
doi: 10.1103/PhysRevE.95.012317
arxiv: 1610.02703
record: openalex W2531871281
fulltext: https://arxiv.org/pdf/1610.02703
local: /home/tux/graphlab/papers/r3-communities/2017-peixoto-microcanonical.pdf sha256:3302990bcb6f7b78081647e96fb5ca1b799ccfac9f15a0b62e80932d81f961f9
code: graph-tool (LGPL-3.0; not read); closed-form use in clust-libreville-rs `src/assess.rs`
read: partial
read_parts: [abstract, §I, §II (Eq. 13 description length, Eq. 17, 19, 21 priors), §II.D nested SBM hierarchies (start)]
retrieved: 2026-11-30
cites: [peixoto-2014-nestedsbm]
cited_by: [clustlibreville-2026]
area: r3-communities
```

**Problem and contract.** Infer the number of groups and their hierarchy without
overfitting, with a microcanonical SBM and nested priors.

**How it works.** The description length Σ = −log P(A | k, e, b) − log P(k | e, b) − log
P(e) − log P(b) (Eq. 13 and the priors of Eq. 17–21) charges both the data given the
partition and the partition itself. The nested SBM puts a prior on the block edge counts
e that is itself an SBM, level by level (§II.D): a level is kept only when it shortens Σ.

**Results, with their conditions.** Inference by MCMC; not re-checked here (the earlier
review quotes "up to 10^7 edges on a laptop" from peixoto-2021-descriptive).

**Limits.** Fitting is costly; **scoring a given partition is not**: Σ needs only the
degrees, the block sizes and the block edge-count matrix.

**Takeaways for Everygraph.** Scoring each stored hierarchy level by Σ (uniform-prior form,
as clust-libreville-rs does) is O(quotient entries) and gives the Q3 test "does this level
shorten the description?" (synthesis § 4, item 0; T12). Not a fit: our levels come from
Leiden, so a level that fails the test is reported as weakly supported, not replaced.
Where: m4-07, m4-16. Test: E5.

**Safe claims and do-not-claim.** Safe: "the description length of a fixed partition is a
closed form of degrees, sizes and block edge counts (Eq. 13 and priors)". Do not claim
our Leiden levels are SBM inferences.

**Citation leads.** Peixoto 2014 (nested SBM, carded); Karrer–Newman 2011 (DC-SBM, queue);
Peixoto "Bayesian stochastic blockmodeling" (2019 chapter).

**Decision proposed.** experiment (score levels in E5).

## peixoto-2021-descriptive

```yaml
title: Descriptive vs. inferential community detection in networks: pitfalls, myths and half-truths
authors: Tiago P. Peixoto
year: 2023
venue: Cambridge Elements (arXiv 2021)
arxiv: 2112.00183
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2021-peixoto-descriptive-inferential.pdf sha256:83d9dc845a476c01915bc28471216c6f4d840d2af60b02c22b7b24fefe093380
code: none read here
read: partial
read_parts: [first review: results on modularity and speed; re-read here: the performance paragraph (l. 2170–2182 of the text) and Fig. 17 caption]
retrieved: 2026-11-30
record: openalex W4297415453
cites: [good-2010-degeneracy, zhang-2014-significant, peixoto-2014-nestedsbm]
cited_by: []
area: r3-communities
```

Separates descriptive clustering (summarize a given graph) from inferential (explain how it was generated). Modularity overfits random graphs. Speed (laptop i9-9980HK): SBM inference 'up to 10^7 edges on a laptop, but in fact can scale to 10^9 or more on HPC systems'; the Bayesian planted-partition (PP) model 'comparatively fast'.
**Takeaways.** (1) Q2: the map is descriptive, the scientific output should offer an inferential option. (2) The rejection of nested SBM 'on scale' holds for one machine at 10^9 edges in reasonable time; the Bayesian PP model is the cheapest inferential alternative and should be checked as an offline evaluator (graph-tool, LGPL-3.0). **Safe claims:** 'modularity overfits; inference methods reach 10^7 edges on a laptop (Peixoto)'. **Do not claim** nested SBM cannot run at 10^9: the author says it can on HPC. 
**Citation leads.** Ghasemian et al. 2020 (overfit and underfit); Zhang and Peixoto 2020 (planted partition).

**Decision proposed.** defer (offline evaluator).

## qie-2022-isolatesets

```yaml
title: Isolate sets partition benefits community detection of parallel Louvain method
authors: Hang Qie, Shijie Li, Yong Dou, Jinwei Xu, Yunsheng Xiong, Zikai Gao
year: 2022
venue: Scientific Reports 12:8248
doi: 10.1038/s41598-022-11987-y
fulltext: https://www.nature.com/articles/s41598-022-11987-y.pdf
local: /home/tux/graphlab/papers/r3-communities/2022-isolate-sets.pdf sha256:8e1ca98bc9c38d1d4415a499fce321be7bd976b5c44eb998fb4dbe9fb6976d3e
code: none read here
read: full
read_parts: [whole paper: Results (Tables 1–3, Figs. 1–6), Discussion, Methods (Definitions 1–3, Lemmas 1–2, Theorem 1, Algorithm 1)]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [lu-2015-grappolo]
cited_by: []
area: r3-communities
```

**Problem and contract.** Parallel Louvain suffers stale information and community swaps; remove both.

**How it works.** Partition the vertices into "isolate sets": no two vertices of a set share a neighbour or are adjacent (a distance-2 independent set), built greedily by two-level BFS. Sets are processed one after another; inside a set all vertices move in parallel with exact, up-to-date gains — the parallel result equals a sequential visit in set order.

**Results, with their conditions.** 18 graphs up to 375 M edges, i9-9900K, 8 threads, **compiled without optimization**, Windows, 3 runs: mean speedup 2.69× over sequential Louvain (max 4.62×); highest modularity on 14 of 18 (e.g. com-lj 0.7504 vs 0.7163 sequential; com-orkut 0.6567 vs 0.6987 for the hash-table PLM). LiveJournal needs 450 isolate sets (90% of vertices in the first 17); Wikipedia 1,327 (90% in 13). Partitioning costs 3–6% of the time.

**Limits.** Unoptimized builds and 8 threads make the times weak evidence; the long tail of tiny sets means many barriers; no determinism claim, though the method is deterministic given a fixed set order and tie-break [I].

**Takeaways for Everygraph.** A distance-2 colouring is the exact way to make a parallel sub-round equal a sequential order (no conflicts at all, so no swap prevention needed); Niu et al. 2026 use the same idea and call it costly. Like colouring (option F), it scatters storage frames across sets, so it is rejected for out of core [I].

**Safe claims and do-not-claim.** Safe: "with distance-2 independent sets, parallel Louvain moves are conflict-free; 8-thread speedups of 1.2–4.6× were reported from unoptimized builds". Do not cite its times as performance evidence.

**Citation leads.** Niu, Özkaya, Sarıyüce, Çatalyürek 2026 (distance-2 community colouring and community versioning, IPDPS; text missing); Que et al. 2015 (hash-table PLM).

**Decision proposed.** reject for I/O; note as the exact-semantics bound in the schedule design.

## riolo-2020-consistency

```yaml
title: Consistency of community structure in complex networks
authors: Maria A. Riolo, M. E. J. Newman
year: 2020
venue: Physical Review E 101:052306
doi: 10.1103/PhysRevE.101.052306
arxiv: 1908.09867
fulltext: https://arxiv.org/pdf/1908.09867
local: /home/tux/graphlab/papers/r3-communities/2020-riolo-consistency.pdf sha256:d0f7f6c57e5e0c2a5be48f39c095dd4041edd3261732b1397368023180eb32aa
code: none read here
read: full
read_parts: [whole paper: §I–§IV, Eq. 1–8, Figs. 1–8]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-quality.tsv, 6 seeds)
cites: [good-2010-degeneracy, guimera-2004-fluctuations, zhang-2014-significant]
cited_by: []
area: r3-communities
```

**Problem and contract.** Many high-scoring partitions differ; does that make community detection unreliable?

**How it works.** Sample partitions from the DC-SBM posterior by Monte Carlo; find "building blocks" (node groups almost always together) by greedily maximizing the average reduced mutual information between the blocks and the sampled partitions (Eq. 8).

**Results, with their conditions.** Ring of 20 five-cliques: the blocks are exactly the cliques, although the best partitions merge cliques into groups of 10–25 nodes. Les Misérables (77 nodes): 8 blocks describe four competing partitions except for at most 7 nodes. A school friendship network: 9 blocks. Only small graphs; the sampler does about 10^6 steps/s.

**Limits.** No large graph; the posterior sampler is not a Leiden ensemble; blocks can be disconnected (disassortative groups).

**Takeaways for Everygraph.** Seed-to-seed ARI (our protocol, synthesis § 4) understates consistency when partitions are rearrangements of the same blocks. A cheap analogue at our scale is the co-membership of refined communities across R seeds: groups that stay together in every seed are the stable "atoms" a map can anchor ids and labels on. Where: m4-05 protocol, m4-06 stable ids. Cost: R runs plus one hash join of R labelings [I].

**Safe claims and do-not-claim.** Safe: "competing high-scoring partitions of small networks are built from shared blocks". Do not claim this was shown for 10^9-edge graphs or for modularity heuristics.

**Citation leads.** Newman, Cantwell, Young: reduced mutual information (arXiv 1907.12581); Riolo et al. 2017 (number of communities); Calatayud 2019 (solution landscape, pending).

**Decision proposed.** adopt as a protocol item: report block-level co-membership across seeds beside seed-ARI.

## rosvall-2011-hierinfomap

```yaml
title: Multilevel compression of random walks on networks reveals hierarchical organization in large integrated systems
authors: Martin Rosvall, Carl T. Bergstrom
year: 2011
venue: PLoS ONE 6(4): e18209
doi: 10.1371/journal.pone.0018209
arxiv: 1010.0431
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2011-rosvall-hierarchical-infomap.pdf sha256:3cfb8b06dfa8cf03769fe49a4532ce381838b77d7250777498fc2cfafab7789c
code: none read here
read: secondary
read_parts: [read in full by the first review; not re-read]
retrieved: 2026-11-30
record: openalex W1743429370
cites: []
cited_by: [hamann-2018-dslm, schaub-2017-facets]
area: r3-communities
```

Hierarchical map equation: a sub-level is added only when it shortens the description length of a random walk; largest network 5.5 M links (2011). **Takeaway.** An objective-based stop for hierarchy depth (Q3). Infomap rejection today: GPL-3.0, another objective, Friendster 'oom' in the 2018 DSLM study (128 GiB), and inner parallelization 'may produce a different partition' (second review). The OOM evidence is dated (2018 code); the licence and determinism reasons stand. 
**Safe claims and do-not-claim.** Safe: the hierarchical map equation stops depth by compression. Do not quote Infomap's current memory from 2018 data.

**Citation leads.** Infomap v2 docs; Rosvall and Bergstrom 2010 (significance clustering, in queue).

**Decision proposed.** reject in product; monitor as offline comparator.

## sahu-2024-gveleiden

```yaml
title: Fast Leiden Algorithm for Community Detection in Shared Memory Setting (GVE-Leiden)
authors: Subhajit Sahu, Kishore Kothapalli, Dip Sankar Banerjee
year: 2024
venue: ICPP 2024
doi: 10.1145/3673038.3673146
arxiv: 2312.13936
record: openalex W4401409316 (openalex (via citegraph seeds); arXiv 2312.13936)
fulltext: https://arxiv.org/abs/2312.13936
local: /home/tux/graphlab/papers/communities/2024-sahu-gve-leiden.pdf sha256:3985e6cf2d229e732e0a929405057922f4f917cc49a49aa82da02d806a1d424f
code: https://github.com/puzzlef/leiden-communities-openmp @ f741a40 (MIT); file read: inc/leiden.hxx (copy at /home/tux/graphlab/sota-2026-11-26/papers/communities/code/gve-leiden.hxx), l. 219, 255–259, 412–448, 533–598
read: full
read_parts: [whole paper (arXiv v8): §1–§6, Algorithms 1–4, Table 2, Figs. 1–10; code read earlier]
retrieved: 2026-11-30
cites: [traag-2019-leiden, staudt-2016-plm, lu-2015-grappolo]
cited_by: [gilbert-2026-pleiden, sahu-2026-tracking]
area: r3-communities
```

**Problem and contract.** The fastest published CPU Leiden for one machine with the graph
in RAM. Modularity, asynchronous, not deterministic.

**How it works.** OpenMP loop over vertices in id order, `schedule(dynamic, 2048)`
(l. 219); community totals updated with `omp atomic` float adds (l. 259, 338); refinement
is the same scan function with a `REFINE` flag (l. 412–415, 533–553) and moves only
singletons (`atomic capture` on the community total). Per-thread collision-free hash
tables of size n (stated in the sketches paper, sahu-2024-sketches).

**Results, with their conditions.** Same machine as ours (FINDINGS "Idle-machine re-runs"
A, 32 threads): lj 1.02 s Q 0.7223; orkut 1.45 s Q 0.6636. Paper: sk-2005 (3.8 B edges)
9.4 s on 2× Xeon Gold 6226R, 64 threads.

**Limits.** Graph and O(n)·threads tables in RAM; no budget. Id order costs 2–3 modularity
points on lj and orkut (ADR 0015). Connectivity is not guaranteed under races (earlier review).

**Takeaways for Everygraph.**
- It is the speed reference of DESIGN § 6 for in-RAM Leiden; it has nothing for out of core.
- Its id-order sweep is the most I/O-friendly order there is (one sequential read per
  sweep) and is also the order that loses quality on graphs with id locality. That is the
  tension of `synthesis.md` § 2.

**Safe claims and do-not-claim.** Safe: "GVE-Leiden visits in id order and is not
deterministic" (code). Do not claim: any GVE time on Friendster on our machine (never run).

**Citation leads.** Sahu's dynamic and low-memory papers (sahu-2026-tracking,
sahu-2026-lowmemlpa, sahu-2024-sketches); ν-Leiden (GPU).

**Decision proposed.** monitor (reference baseline; runs belong to the experiments step).

**Full read (round 2, 2026-11-30).** Paper (arXiv v8, ICPP'24 version) now read in full, beside the earlier code read.
Facts: asynchronous ("introduces variability into the final result"); per-thread
collision-free tables of size N (O(T·N) memory — the m4-19 pattern); threshold scaling
(start 0.01, divide by 10 per pass), at most 20 iterations per pass, stop aggregating
when communities shrink less than to 0.8×. **Greedy refinement beat randomized
refinement in both time and modularity on their 13 graphs (Figs. 1–2)** — evidence that
our greedy default costs no quality at one iteration, though it says nothing about the
asymptotic guarantees. Time split: 46% local moving, 19% refinement, 20% aggregation,
63% in the first pass. Two Xeon Gold 6226R (2 × 16 cores), 64 threads; sk-2005 (3.8 G
edges) in 9.4 s. Modularity vs NetworKit Leiden +25% on average, mainly road and k-mer
graphs (NetworKit's greedy, lock-based refinement is weak there); vs original Leiden
−0.3%. **Original leidenalg with ModularityVertexPartition produced disconnected
communities on webbase-2001 and sk-2005 through floating-point precision** (gains
scaled by total weight vanish) — independent support for our fixed-point integer gains
(`level.rs` `GAIN_SCALE`). Social graphs spend most time in aggregation.

## sahu-2024-sketches

```yaml
title: Memory-Efficient Community Detection on Large Graphs Using Weighted Sketches
authors: Subhajit Sahu
year: 2024 (IPDPSW 2026)
venue: IPDPS Workshops 2026
doi: 10.1109/ipdpsw71298.2026.00082
arxiv: 2411.02268
record: openalex W4404354208 (openalex (same author query))
fulltext: https://arxiv.org/abs/2411.02268
local: /home/tux/graphlab/papers/communities/2024-sahu-sketches.pdf sha256:165d8304eb1bc54c8dc9d4fe1b4019e645d22a01f7e9ab44bbc08457b9dc7942
code: https://github.com/puzzlef/leiden-lowmem-communities-openmp (not read)
read: abstract
read_parts: [abstract, §1, §2 (grep), search summary of the Leiden result]
retrieved: 2026-11-30
cites: []
cited_by: [sahu-2026-lowmemlpa]
area: r3-communities
```

Weighted Misra–Gries sketches replace GVE's per-thread O(n) tables in Louvain, Leiden and
LPA. A search summary reports Leiden with k = 64 slots 3.19× slower at about 1% lower
modularity (not checked at the table). Same verdict as sahu-2026-lowmemlpa: approximate
decisions, so not a strategy of the same contract. 
**Safe claims and do-not-claim.** See the body.

**Citation leads.** sahu-2026-lowmemlpa.

**Decision proposed.** reject (monitor).

## sahu-2026-lowmemlpa

```yaml
title: νMG-LPA and νBM-LPA — Memory Efficient GPU-based Label Propagation Algorithms for Community Detection
authors: Subhajit Sahu
year: 2026
venue: HPDC 2026, pp. 509–520
doi: 10.1145/3806645.3807602
arxiv: 2411.19901 (v1, 2024, "Memory Efficient GPU-based Label Propagation Algorithm (LPA) for Community Detection on Large Graphs")
record: crossref:10.1145/3806645.3807602; openalex W7168051348
fulltext: owner download 2026-11-30 (ACM DL, CC BY 4.0); arXiv v1 read earlier
local: /home/tux/graphlab/papers/r3-communities/2026-sahu-lowmem-lpa-hpdc.pdf sha256:9d954401bc0af4c6039f7d4854be07e547c0c0df1303144b4e156565d8420d55; arXiv v1 /home/tux/graphlab/papers/r3-communities/2026-sahu-lowmem-lpa.pdf sha256:792cf1d8420e2fd60476dc7e7b84d6a007fa9d1dc7bf296505af8ce6a8cb45a8
code: https://github.com/puzzlef/rak-lowmem-communities-cuda (not read)
read: full
read_parts: [HPDC version: §1–§6, Algorithm 1, Table 1, Figs. 1–6; kernel launch tuning (§4.6) read but not checked]
retrieved: 2026-11-30
cites: [sahu-2024-sketches, traag-2023-flpa]
cited_by: []
area: r3-communities
```

**Problem and contract.** LPA on one GPU when per-vertex (ν-LPA, O(|E|)) or per-thread
(GVE-LPA, O(T·|V|)) label tables do not fit. Unweighted or weighted undirected graphs;
stop when fewer than τ = 5% of labels change, at most 20 iterations. Not deterministic:
lockstep execution, atomics on shared sketches, and a symmetry-breaking rule.

**How it works.** (§4.) Each vertex's neighbour-label table becomes a weighted
Misra–Gries sketch with k = 8 slots (νMG8-LPA) or a weighted Boyer–Moore vote with one
slot (νBM-LPA). One cooperative group of k threads owns a sketch in shared memory;
warp votes find a matching or free slot, else every slot is decremented by the edge
weight. High-degree vertices (degree > 128) use several partial sketches merged at the
end (1.7× faster than one shared sketch, same modularity). The HPDC version drops the
second scan that would compute exact weights for the k candidates: the sketch's
heaviest label is taken directly (§4.4: 1.3× faster, "nearly identical" modularity).
Pick-Less (move only to a smaller label id) every ρ = 8 iterations stops label swaps.

**Results, with their conditions.** A100 80 GB with an EPYC 7742 host; CPU baselines on
a 2-socket Xeon Gold 6226R with 64 threads; 13 SuiteSparse graphs up to sk-2005 (3.8 B
edges after symmetrising), unit weights, five runs (§5).
- Memory (algorithm state only, input excluded): 2.2×, 98× and 44× less than NetworKit
  PLP, GVE-LPA and ν-LPA; ν-LPA ran out of memory on sk-2005 (Fig. 6d).
- νMG8-LPA: 51× and 2.4× faster than NetworKit and GVE-LPA, 1.1× slower than ν-LPA;
  modularity 8.4%, 4.7% and 2.9% lower. νBM-LPA: fastest (3.7× νMG8) but 20–27% lower
  modularity.
- Quality depends on the graph class: νMG8 is good on web and social graphs and poor on
  road networks and protein k-mer graphs; the author recommends GVE-LPA for road graphs
  and NetworKit for k-mer graphs (§5.2).
- k = 8 is 2.2× faster than k = 32 for 1.6% lower modularity (Fig. 1).

**Limits.** GPU only; no determinism; quality measured by modularity only (no NMI or
ground truth); LPA, not Leiden.

**Takeaways for Everygraph.** (Unchanged in substance by the full read; two details
added.)
- Our per-worker exact tables grow with the largest degree a worker met (m4-19). A
  bounded sketch would make the peak independent of degree and threads, at a quality
  cost and with an approximate decision: that breaks "same decision as the exact gain",
  so it would be a different algorithm, not a strategy. Prefer the m4-19 fix (cap
  per-worker tables, or fall back to fewer threads).
- *New:* the published method skips even the exact re-scoring of the k candidates, and
  its quality loss is concentrated on road and k-mer graphs — exactly the low-degree,
  many-community graphs where a map preview (m4-09) would most need clean clusters.
  This strengthens "reject for the map preview" beyond the determinism argument.
- *New:* the 98× memory gap is against GVE-LPA's O(T·|V|) per-thread tables (102–205 GB
  for 200 M vertices at 64 threads, §3.2). The cheaper fix for a CPU is the one already
  proposed: per-worker tables sized to the degree, not to |V|.

**Safe claims and do-not-claim.** Safe: "8-slot Misra–Gries sketches cut LPA state 44–98×
against hash-table LPAs at 3–5% lower modularity on average, with larger losses on road
and k-mer graphs (HPDC 2026, §5.2)." Do not claim the method is deterministic or that the
chosen label equals the exact best label.

**Citation leads.** sahu-2024-sketches (Louvain/Leiden version); Misra–Gries 1982;
Agarwal et al., "Mergeable summaries" (TODS 2013) for the partial-sketch merge.

**Decision proposed.** reject for Leiden decisions and for the map preview; monitor.

## sahu-2026-tracking

```yaml
title: Efficient Tracking of Communities on Evolving Graphs with Leiden Algorithm
authors: Subhajit Sahu (author block and Crossref); the running head reads "Sahu and Banerjee"
year: 2026
venue: HPDC 2026, pp. 498–508
doi: 10.1145/3806645.3807601
record: crossref:10.1145/3806645.3807601; openalex W7168028199 (CC BY)
fulltext: owner download 2026-11-30 (ACM, CC BY 4.0); preprint arXiv 2410.15451
local: /home/tux/graphlab/papers/r3-communities/2026-sahu-tracking-hpdc.pdf sha256:75eec58b50a59fa1d3aa371ec155801a55f99cad3dfdd9ac2a9c43a9bc185426
code: https://github.com/puzzlef/leiden-communities-openmp-heuristic-dynamic (not read)
read: full
read_parts: [§1–§6, Algorithms 1–5, Figs. 1–11, Table 1]
retrieved: 2026-11-30
cites: [sahu-2024-gveleiden, traag-2019-leiden]
cited_by: []
area: r3-communities
```

**Problem and contract.** Update Leiden communities after a batch of edge insertions and
deletions faster than recomputing, keep quality, and keep community ids stable so that
a community can be followed over time. Asynchronous and parallel; not deterministic.

**How it works.**
- Three dynamic variants warm-started from the previous membership: Naive-dynamic (all
  vertices), Delta-screening, Dynamic Frontier (DF: endpoints of relevant changes, then
  neighbours of vertices that move) (§3.5, Alg. 4).
- *Refine fewer communities* (§4.2): a community is refined only when its accumulated
  weight change since its last refinement exceeds τ_re of its total weight (τ_re = 0.6
  from a sweep, Fig. 5). Several small batches thus count like one large batch.
- *Split fewer communities* (§4.3): only communities with an internal deletion or a
  vertex that left are checked for disconnection, with "subset renumbering" so that ids
  stay unique.
- *Tracking* (§4.1, Alg. 1, Fig. 1), run after each update:
  1. for each old community, a weighted Boyer–Moore majority vote over its vertices
     (weight = the vertex's weighted degree) picks one current community;
  2. each current community takes, among the old communities that voted for it, the
     one with the largest vote weight, and inherits its id;
  3. current communities with no predecessor get a new id: each thread starts at a
     random id and probes with compare-and-swap.

**Results, with their conditions.** 64-core EPYC 7742, 512 GB, 64 threads; 12 graphs
from SuiteSparse (3.07–214 M vertices, 25.4 M–3.80 B edges, unit weights); random
batches of 10^-7 to 0.1 |E|, 80% insertions, 20% deletions; baseline GVE-Leiden.
- Mean speed-ups over static Leiden: ND 3.9×, DS 4.4×, DF 6.1×; at 10^-7 |E|: 4.7×,
  7.1×, 11.6× (Fig. 8a). Lower on social and k-mer graphs.
- Modularity within 0.002 of static Leiden on average; slightly higher on social graphs,
  because static Leiden is capped at 20 iterations per pass (§5.2, Fig. 9).
- Stability test (Fig. 2): static Leiden on G0; delete a random batch; update; reinsert
  the batch (G2 = G0); update again. Match of memberships with static Leiden on G0:
  DF with tracking 84% (10^-7 |E|) down to 44% (0.1 |E|); "near-zero" without tracking.
  Tracking overhead is "minimal" (Fig. 3; no number in the text).
- Strong scaling at 10^-3 |E|: 6.1–7.4× at 32 threads, about 1.44–1.49× per doubling;
  NUMA hurts at 64 (Fig. 11).

**Limits.** In memory; random batches only (no real temporal graph); unit weights;
no run-to-run variance reported. The tracking step itself is not deterministic:
Boyer–Moore over parallel vertices gives the order-dependent candidate unless one current
community holds a strict weighted majority of the old one, and new ids depend on random
probe starts and on thread timing. The authors argue the vote is "some sequential
ordering" of votes, which is true but means the result varies with the schedule.

**Takeaways for Everygraph.**
- Stable region ids across map rebuilds (m4-06, r9-dynamic): the method is a one-pass,
  O(n) overlap match, cheaper than mutual best Jaccard (`lancichinetti-2012-consensus`,
  T18), but it is not deterministic as published. A deterministic version is easy: count
  exact overlap weights per (old, new) pair (a sort or a hash of n pairs), choose the
  heaviest with ties broken by id, and give new ids in a fixed order (for example, by the
  smallest node id in the community). This keeps T18's baseline and adds Sahu's
  weighting (overlap measured in edge weight, not node count) as an option to compare.
- The "84% to 44%" figure is now confirmed in the peer-reviewed text: an incrementally
  maintained partition is path-dependent, even with id tracking. Same consequence as in
  r9 (`sahu-2024-heuristicleiden`): history-keyed results only.
- The refinement tolerance τ_re is a cheap way to bound work per batch; it trades quality
  for speed with no guarantee, so it is not for the default deterministic Leiden.

**Safe claims and do-not-claim.** Safe: "With id tracking, dynamic-frontier Leiden kept
84% to 44% of memberships equal to static Leiden after a delete-and-reinsert cycle,
for batches of 10^-7 to 0.1 |E| (Sahu, HPDC 2026, Fig. 2)." Do not call the tracking
procedure deterministic, and do not quote its overhead as a number.

**Citation leads.** Sahu et al., "Towards Dynamic Community Detection with Leiden
Algorithm" (SCI 2025); DF-Louvain (IPDPSW 2024); Mucha et al. 2010 (multislice); HIT-Leiden;
LD-Leiden.

**Decision proposed.** defer to r9-dynamic for incremental Leiden; adopt a deterministic
overlap match (heaviest overlap, id tie-break) as the second candidate beside T18's
Jaccard baseline.

## salwasser-2024-terapart

```yaml
title: Tera-Scale Multilevel Graph Partitioning (TeraPart)
authors: Daniel Salwasser, Daniel Seemaier, Lars Gottesbüren, Peter Sanders
year: 2024
venue: arXiv (IPDPS 2025)
arxiv: 2410.19119
record: arXiv 2410.19119
fulltext: https://arxiv.org/abs/2410.19119
local: /home/tux/graphlab/papers/communities/2024-salwasser-terapart.pdf sha256:8c3f40cf33e1d2fc68e10206e59a476f1094c107526235c12caeb1e6325d69c2
code: https://github.com/KaHIP/KaMinPar (MIT; not read)
read: full
read_parts: [whole body: §I–§VIII, Algorithms 1–2, Tables I–IV, Figs. 1–8]
retrieved: 2026-11-30
cites: [akhremtsev-2014-semiexternal]
cited_by: []
area: r3-communities
```

**Problem and contract.** Multilevel partitioning (KaMinPar) of graphs up to a trillion
edges on one machine; memory, not time, is the obstacle.

**How it works.** (i) Two-phase label propagation (§III-B, Algorithm 2): all vertices are
first processed in parallel with small fixed-capacity per-thread hash tables; a vertex
whose neighbourhood touches more than T_bump clusters is "bumped"; bumped vertices are
then processed one at a time with all threads over its edges and one shared sparse array.
Memory O(n + p·T_bump) instead of O(n·p). (ii) Contraction that builds the coarse graph in
one pass and does not store it twice. (iii) A sparse gain table for FM. (iv) A compressed
input graph.

**Results, with their conditions.** Abstract: up to 16× less peak memory; a trillion-edge
graph partitioned in under 8 minutes on one machine (their 96-core host; not re-checked at
the table).

**Limits.** Partitioning; label propagation, not modularity local moving.

**Takeaways for Everygraph.** Two-phase processing is the clean fix for m4-19 (Leiden's
reserved peak grows with threads because per-worker tables keep their largest size):
cap each worker's table at a constant, bump larger rows to a second pass in the same
sub-round that uses one shared table with all threads. In deterministic mode the bumped
nodes still decide against the frozen state, so the result does not change: it is a
physical strategy under one contract. Cost: moderate; the bump pass adds one barrier per
sub-round that has bumped nodes. Test: m4-19's acceptance test (1-thread peak budget at
8 and 16 threads), plus Friendster level-0 reserved peak.

**Safe claims and do-not-claim.** Safe: "two-phase LP needs O(n + p·T_bump) memory instead
of O(n·p) (§III-B)". Do not claim TeraPart's times for Leiden.

**Citation leads.** KaMinPar (gottesbüren 2021, queue); compressed-graph LP (Salwasser
follow-ups); TeraHAC (rejected).

**Decision proposed.** experiment (m4-19 fix).

**Full read (round 2, 2026-11-30).** Whole body read (§I–§VIII, Tables I–IV, Figs. 1–8). Beyond two-phase LP (T13), which is
confirmed (O(n + p·T_bump) instead of O(n·p); 11.8% faster on average, 23.2% on graphs
with Δ ≥ 10,000; 4.6× on eu-2015): (1) one-pass contraction with overcommitted virtual
memory and a 128-bit (d, s) counter writes the coarse CSR once; (2) gap + interval
encoding compresses inputs 3.2× on average (5–11× on web graphs) for +6% time and
24% less peak memory; (3) a semi-external partitioner (akhremtsev-2014) is an order of
magnitude slower than TeraPart in RAM (Table IV), and HeiStream cuts 3.1–14.8× more
edges. This is evidence for the owner's budget question: on graphs that fit compressed,
compression beats streaming from disk; semi-external is the fallback, and the authors
call combining the two future work.

## schaub-2017-facets

```yaml
title: The many facets of community detection in complex networks
authors: Michael T. Schaub, Jean-Charles Delvenne, Martin Rosvall, Renaud Lambiotte
year: 2017
venue: Applied Network Science 2:4
doi: 10.1007/s41109-017-0023-6
arxiv: 1611.07769
record: openalex W2550720082 (arXiv 1611.07769)
fulltext: https://arxiv.org/pdf/1611.07769
local: /home/tux/graphlab/papers/r3-communities/2017-schaub-facets.pdf sha256:744c5fe944875d784b0db3f10ce7cb7448360bf928c07606fb9a4163f7e374e9
code: none
read: full
read_parts: [§I–VII, Fig. 1]
retrieved: 2026-11-30
cites: [rosvall-2011-hierinfomap, fortunato-2007-resolution]
cited_by: []
area: r3-communities
```

**Problem and contract.** A position paper: "community detection" covers four different
goals, and methods should be chosen and compared by goal.

**How it works.** Four perspectives (Fig. 1): cut-based (few links between balanced
groups), clustering (dense groups), stochastic equivalence (SBM, inference), dynamical
(coarse-graining of a process on the graph). §VI example: for coarse-graining an epidemic,
"it does not matter whether or not random fluctuations generated the modules"; an SBM
view of the same ER graph would say there is nothing to find.

**Results, with their conditions.** No experiments. "No general purpose algorithm will
ever serve all applications" (§VII).

**Limits.** Conceptual; no metric to choose a perspective.

**Takeaways for Everygraph.** Answers Q2 directly: a map clustering is a descriptive
coarse-graining (cut/clustering/dynamical perspectives), not an inference claim. It may
split structure that a significance test would not support, as long as the map does not
present that split as a finding. So the map needs (a) bounded fan-out and stable
navigation, and (b) an honesty label per region from a significance flag; the scientific
output needs a significance-aware objective or test. Where: ADR 0016 (two outputs),
m4-07, m4-05.

**Safe claims and do-not-claim.** Safe: "the right community notion depends on the goal".
Do not claim it endorses modularity for maps.

**Citation leads.** Peixoto 2021 (descriptive vs inferential); Rosvall et al. 2019 "Different
approaches to community detection"; Delvenne et al. 2010 (Markov stability).

**Decision proposed.** adopt (framing for D16 and the quality protocol).

## shi-2021-parcorrclust

```yaml
title: Scalable Community Detection via Parallel Correlation Clustering
authors: Jessica Shi, Laxman Dhulipala, David Eisenstat, Jakub Łącki, Vahab Mirrokni
year: 2021
venue: PVLDB 14(11)
doi: 10.14778/3476249.3476282
arxiv: 2108.01731
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2021-shi-parcorrclust.pdf sha256:73317d9f08bf290db72a63545c37f10112fcdf8ba11f8602e46ae439a37e0635
code: none read here
read: secondary
read_parts: [§3.2 and §4 read by the first review]
retrieved: 2026-11-30
record: openalex W3196292518
cites: []
cited_by: []
area: r3-communities
```

Parallel LambdaCC/modularity in GBBS; synchronous moves lose 0.0015–5.84% against asynchronous and are up to 2.5× slower; speed-up over NetworKit mainly from parallel sort-based compression. **Takeaway.** Sort-based contraction is the parallel form of our bucket aggregation (m4-03, m4-04). 
**Safe claims and do-not-claim.** Safe: the 0.0015–5.84% synchronous loss (§4.2). Do not quote their NetworKit speed-up as ours.

**Citation leads.** GBBS; TeraHAC.

**Decision proposed.** monitor.

## staudt-2016-plm

```yaml
title: Engineering Parallel Algorithms for Community Detection in Massive Networks (PLP, PLM, EPP)
authors: Christian L. Staudt, Henning Meyerhenke
year: 2016
venue: IEEE TPDS 27(1)
doi: 10.1109/TPDS.2015.2390633
arxiv: 1304.4453
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2016-staudt-plm.pdf sha256:d6ba79210dcdb622bfdceb2bc12dbf667003c005079fedcbd48b1b59300a1831
code: none read here
read: full
read_parts: [whole body: §I–§VII, Algorithms 1–5, Figs. 1–11, Tables I–II]
retrieved: 2026-11-30
record: openalex W1989788024
cites: []
cited_by: [gilbert-2026-pleiden, gottesburen-2022-detmtkahypar, hamann-2018-dslm, sahu-2024-gveleiden]
area: r3-communities
```

**Problem and contract.** Shared-memory parallel label propagation (PLP), Louvain (PLM, PLMR with refinement after prolongation) and ensemble preprocessing (EPP), in NetworKit. Asynchronous, randomized order, not deterministic.
**Results (earlier review and DSLM Table 2).** Friendster PLM Q 0.627 (mean of 10 seeds, DSLM paper hardware). PLMR's prolongation refinement 'generally leads to a (sometimes significant) improvement'.
**Takeaways for Everygraph.** The quality reference beside GVE (DESIGN § 6). Prolongation refinement is a quality lever; out of core it costs one more level-0 read per level (earlier review challenge 2).
**Safe claims and do-not-claim.** Safe: 'PLM reaches 0.627 on Friendster (10 seeds, DSLM study)'. Do not claim our gap to PLM on this machine: never run here on Friendster.
**Citation leads.** NetworKit ParallelLeiden (Nguyen 2021 thesis).
**Decision proposed.** monitor (reference run in the experiments step).

**Full read (round 2, 2026-11-30).** Whole body read (arXiv v4, §I–§VII, Algorithms 1–5, Figs. 1–11). Facts: PLM is
asynchronous (moves on stale data, monotone gain not guaranteed; "independent sets would
be very small" was the reason not to colour); PLP relies on "randomization through
parallelism" (no explicit shuffle) and stops below θ = n·10⁻⁵ updated nodes; PLM keeps a
per-thread dense vector of community weights, O(p·n) memory, 2× faster than the
map-based PLM* — the same O(p·n) peak that m4-19 sees and TeraPart removes. **PLMR (a move
phase after each prolongation) "generally leads to a (sometimes significant) improvement"
for a small extra time (Fig. 6c)** — the same lever as pLouvain's uncoarsening
(gilbert-2026-pleiden: +0.0127 Q for +29% time). Our Leiden has it as `Options::prolong`
(off by default; `crates/everygraph-community/src/leiden.rs` l. 150–153) and m4-01 plans
its measurement. Machine: 2 × 8-core Xeon E5-2680, 32 threads; uk-2007-05 (3.3 G edges)
in 156 s (PLM), 168 s (PLMR), 52 s (PLP).

## tabatabaee-2025-fastensemble

```yaml
title: FastEnsemble: scalable ensemble clustering on large networks
authors: Yasamin Tabatabaee, Eleanor Wedell, Minhyuk Park, Tandy Warnow
year: 2025
venue: PLOS Complex Systems
doi: 10.1371/journal.pcsy.0000069
arxiv: 2409.02077
record: openalex W4414721365 (arXiv 2409.02077 (v2, 2025-02-23))
fulltext: https://arxiv.org/pdf/2409.02077
local: /home/tux/graphlab/papers/r3-communities/2025-tabatabaee-fastensemble.pdf sha256:62e8b5a58c991965164ba97a1028a01c588a65af63eca519d053b4de76d687c3
code: not read
read: partial
read_parts: [abstract, author summary, Algorithm section, Experiment 1 (threshold), runtime passages on the large networks]
retrieved: 2026-11-30
cites: [lancichinetti-2012-consensus, park-2024-wellconnected, traag-2019-leiden]
cited_by: []
area: r3-communities
```

**Problem and contract.** Consensus clustering that scales to millions of nodes.

**How it works.** np partitions (default 10) of the same graph; each edge is weighted by
the share of partitions that keep its endpoints together; edges below t (default 0.8) are
removed; the result is clustered once more.

**Results, with their conditions.** More accurate than ECG and FastConsensus in many LFR
conditions; works with modularity and CPM; mitigates the resolution limit. Runtime: on
networks of 35 K–3.8 M nodes, 7–28 hours (their single-thread setting, 48 h limit). The
paper states O(n²) runtime.

**Limits.** Slow implementation; edge-support threshold tuned on LFR.

**Takeaways for Everygraph.** The edge-support weight is cheap to compute in our engine
(one scan per run with the partitions in RAM): 10 runs of deterministic Leiden with
different seeds give, per edge and per region, a stability measure for the map and the
quality protocol. Cost: about 10× one Leiden. Where: m4-05 (stability metric), a later
"uncertainty layer" in the map. Test: on lj, compare per-region mean edge support with
the region's seed-ARI.

**Safe claims and do-not-claim.** Safe: "edge co-classification across 10 runs, thresholded,
improves accuracy on LFR (FastEnsemble)". Do not quote its speed as ours.

**Citation leads.** ECG (Poulin and Théberge 2019); FastConsensus (Tandon et al. 2019).

**Decision proposed.** experiment (stability layer, offline first).

## traag-2011-cpm

```yaml
title: Narrow scope for resolution-limit-free community detection
authors: V. A. Traag, P. Van Dooren, Y. Nesterov
year: 2011
venue: Physical Review E 84, 016114
doi: 10.1103/PhysRevE.84.016114
arxiv: 1104.3083
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2011-traag-cpm.pdf sha256:dab3559c4c56d9a65909768e994d3965591d836faee947661473067d704b0970
code: none read here
read: secondary
read_parts: [definition and conclusion read by the first review]
retrieved: 2026-11-30
record: openalex W2033947830
cites: []
cited_by: [traag-2019-leiden, traag-2013-significant-scales]
area: r3-communities
```

CPM is resolution-limit-free: an optimal partition stays optimal on induced subgraphs, so recursion on subgraphs is consistent. **Takeaway.** With CPM, per-region recursion of the map is exact, not heuristic (m4-02, m4-07). 
**Safe claims and do-not-claim.** Safe: CPM is resolution-limit-free. Do not claim modularity recursion is exact.

**Citation leads.** traag-2013-significant-scales.

**Decision proposed.** adopt (already planned).

## traag-2013-significant-scales

```yaml
title: Significant Scales in Community Structure
authors: V. A. Traag, G. Krings, P. Van Dooren
year: 2013
venue: Scientific Reports 3:2930
doi: 10.1038/srep02930
arxiv: 1306.3398
record: openalex W2146046001 (arXiv 1306.3398)
fulltext: https://arxiv.org/pdf/1306.3398
local: /home/tux/graphlab/papers/r3-communities/2013-traag-significant-scales.pdf sha256:60480ae6a099e65e80212f083cf3316355a8b6e90f7fcf8904a5298016a22697
code: leidenalg `SignificanceVertexPartition` (GPL-3.0; not read)
read: full
read_parts: [whole paper: §I–§IV, Theorems 1–6, Figs. 1–5]
retrieved: 2026-11-30
cites: [traag-2011-cpm, fortunato-2007-resolution]
cited_by: []
area: r3-communities
```

**Problem and contract.** Which resolution of a multi-resolution method (CPM) gives a
partition that is significant, and how to scan resolutions cheaply.

**How it works.** (i) CPM partitions stay optimal over intervals of γ, so the resolution
profile is found by bisection on γ (§II.A). (ii) Significance S(σ) = Σ_c C(n_c, 2)·D(p_c ‖ p)
(Eq. 8): the log-probability that an ER graph G(n, p) contains the found communities as
dense subgraphs of density p_c, from Eq. 5. It needs only community sizes and internal
edge counts. It can be optimized directly, or used to pick the γ of maximal significance.

**Results, with their conditions.** Benchmarks and European Parliament votes (not
re-checked here).

**Limits.** ER null (no degree correction), so hubs inflate significance; asymptotic
approximation.

**Takeaways for Everygraph.** A closed-form score per partition and per community, cheap
after aggregation (sizes and internal weights are already in the quotient). Two uses:
(a) a per-level "informative" number in the map hierarchy and in `explain()`; (b) choosing
CPM resolutions for map levels (m4-02 has CPM). Where: m4-07, m4-16 (community summary
stats), m4-05. Cost: O(communities). Test: compute S on lj/orkut levels and on a rewired
copy; a non-informative level should score near the rewired copy.

**Safe claims and do-not-claim.** Safe: "significance (Traag et al. 2013) scores a partition
against an ER null from sizes and internal densities". Do not call it a p-value under
degree heterogeneity.

**Citation leads.** Surprise (Aldecoa and Marín 2011); asymptotic surprise (Traag 2015).

**Decision proposed.** experiment (as a per-level flag).

**Full read (round 2, 2026-11-30).** Whole paper read with the Methods (§IV). Corrections to how T7 used it: (1) the random
baseline ⟨S⟩ ≈ n log n is **a conjecture from simulations** on ER graphs with n ≤ 10^4
(Fig. 3b); the authors say a proof and the standard error are missing. (2) The null is
Erdős–Rényi, not degree-corrected; the authors name degree correction as future work.
(3) Benchmarks are LFR with n = 1,000 and 5,000 only. So Eq. 8 is cheap (sizes and
internal edges per community) but its threshold is not established at our scale and is
biased on skewed degrees; a rewired copy (synthesis § 4, step 2) is needed to calibrate
it. Two useful tools not used before: Theorems 1–2 (CPM's cost is linear in γ, and
Σ n_c² is monotone in γ) give an exact bisection to find every γ where the CPM optimum
changes — a "resolution profile" whose long plateaus mark clear-cut scales; and
significance optimized directly by Louvain moves (§IV-B) is not resolution-limit-free.

## traag-2015-randomneighbour

```yaml
title: "Faster unfolding of communities: speeding up the Louvain algorithm"
authors: V. A. Traag
year: 2015
venue: Physical Review E 92:032801
doi: 10.1103/PhysRevE.92.032801
arxiv: 1503.01322
fulltext: https://arxiv.org/pdf/1503.01322
local: /home/tux/graphlab/papers/r3-communities/2015-ozaki-faster-unfolding.pdf sha256:fcf1a1e77359c15dee154aa86e456db8a2b6701b443f261e555d77dba85f1931
code: louvain-igraph (not read)
read: full
read_parts: [whole paper: §I–§V, Algorithms 1–2, Figs. 1–5, Table I, Appendix A]
retrieved: 2026-11-30
record: openalex (citegraph r3-communities-seeds-algorithms.tsv)
cites: [traag-2013-significant-scales, fortunato-2007-resolution]
cited_by: []
area: r3-communities
```

**Problem and contract.** Louvain spends about 95% of its time evaluating ΔH over every neighbouring community.

**How it works.** Evaluate only the community of one random neighbour (probability proportional to the links into it), move if ΔH > 0.

**Results, with their conditions.** Clique of n_c nodes: O(n_c log n_c) evaluations instead of O(n_c²) (Fig. 1, Appendix A, a lower bound that matches simulation); overall O(n log⟨k⟩) vs O(m) on clear structure. Benchmarks with n = 10^4–10^7: 2–3× faster for modularity, quality ratio ≈ 1; for significance and surprise the gain shrinks or reverses at µ = 0.8. Six real graphs (≤ 7.6 M edges): up to > 10× on web-BerkStan, none on web-Google. Weighted sampling adds nothing measurable. Sequential CPU time.

**Limits.** Sequential; quality reported as ratios of H, not seed spreads; no graph above 7.6 M edges.

**Takeaways for Everygraph.** It cuts the evaluation work, not the adjacency reads: ΔH for the sampled community still needs the node's weight into it, which needs a scan of its list unless cached, so out of core it saves CPU, not bytes [I]. It changes results, so in the deterministic mode it would be a seeded schedule change (D14 holds). Low priority beside block-granular schedules.

**Safe claims and do-not-claim.** Safe: "random-neighbour moves made sequential Louvain 2–3× faster on benchmarks at nearly equal modularity". Do not claim a gain for I/O or for parallel runs.

**Citation leads.** leidenalg (uses it in refinement and as an option); Waltman–van Eck SLM 2013.

**Decision proposed.** monitor.

## traag-2019-leiden

```yaml
title: From Louvain to Leiden: guaranteeing well-connected communities
authors: V. A. Traag, L. Waltman, N. J. van Eck
year: 2019
venue: Scientific Reports 9:5233
doi: 10.1038/s41598-019-41695-z
arxiv: 1810.08473
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2019-traag-leiden.pdf sha256:49d6a4d5092f68ef7a43fabb1975364a114ec76d21d2ef9ce738007f003ee58a
code: none read here
read: secondary
read_parts: [read in full by a helper of the first review (sota-communities.md § 1, 'full (A)'); not re-read here]
retrieved: 2026-11-30
record: openalex W2897249806
cites: [traag-2011-cpm, fortunato-2007-resolution]
cited_by: [gilbert-2026-pleiden, sahu-2024-gveleiden, tabatabaee-2025-fastensemble, park-2024-wellconnected]
area: r3-communities
```

**Problem and contract.** Louvain can give badly connected and disconnected communities. Leiden adds a refinement phase (random, θ-controlled merges of singletons inside each community, only into well-connected sets) and aggregates the refined partition, keeping the unrefined one as the start of the next level. Guarantees: γ-connected communities per iteration; uniform γ-density and subset optimality asymptotically, which need the randomized refinement (earlier review, § IV, App. D).
**Results (earlier review).** LiveJournal best of 10 × 10 iterations: Leiden 0.7739, Louvain 0.7653 (their machine).
**Takeaways for Everygraph.** The guarantees hold for any refinement with the same support as LeidenR, which is why pLeidenR (gilbert-2026-pleiden) is a valid deterministic refinement. Our greedy refinement forfeits the asymptotic guarantees (earlier review challenge 8).
**Safe claims and do-not-claim.** Safe: "Leiden guarantees connected communities". Do not claim our greedy-refinement mode has Leiden's asymptotic guarantees.
**Citation leads.** gilbert-2026-pleiden (Theorem 1); leidenalg.
**Decision proposed.** adopt (already the base).

## traag-2023-flpa

```yaml
title: Large network community detection by fast label propagation
authors: Vincent A. Traag, Lovro Šubelj
year: 2023
venue: Scientific Reports 13:2701
doi: 10.1038/s41598-023-29610-z
fulltext: https://www.nature.com/articles/s41598-023-29610-z.pdf
local: /home/tux/graphlab/papers/r3-communities/2023-traag-flpa.pdf sha256:da7f79cbe958d456d14c2817ddd420fbdcb02f54fe672d0be7c133ba646865ad
code: igraph (C), branch flpa (not read)
read: full
read_parts: [whole paper: algorithms 1–3, proof of maximality, theoretical graphs (Table 1), synthetic and empirical results (Figs. 1–5, Table 2), Methods]
retrieved: 2026-11-30
record: openalex (citegraph, both seed files)
cites: [traag-2019-leiden]
cited_by: []
area: r3-communities
```

**Problem and contract.** A faster label propagation with the same guarantee: at the end every node's label is a most frequent label among its neighbours.

**How it works.** A FIFO queue of nodes; when a node changes label, neighbours with a different label not yet queued are appended (the same trick as Leiden's fast local move). Sequential, asynchronous.

**Results, with their conditions.** 30–700× faster than igraph LPA and 4–16× faster than the retention variant on 7 graphs (Table 2; 2,000 runs each; Intel E5-2697): LiveJournal 74 s, us-patents 38 s vs 7.4 h. But the partitions are coarse on social graphs: the largest FLPA cluster holds **65.5% of LiveJournal**, 51.8% of twitter-sample, 24.3% of bitcoin; on roadNet-CA no cluster above 0.0%. Fitted scaling exponents 1.21–1.64 in m on synthetic graphs. Leiden (modularity) finds an order of magnitude fewer clusters than LPA and varies more between runs.

**Limits.** Sequential only; order-dependent (the queue); no determinism or parallel claim; quality judged by NMI on 5 tiny social graphs.

**Takeaways for Everygraph.** For m4-09 (LPA/CDLP as a fast preview): plain plurality LPA collapses into a giant cluster on social graphs (65% of lj), so it is a poor map preview; a size-constrained LPA (KaMinPar, akhremtsev-2014) or one Leiden level is safer [I]. The queue (active-node) trick is the same as Leiden's and as our deterministic "active set"; in a deterministic schedule the queue must be replaced by per-round active sets sorted by id (gottesburen-2022 §3.4) [I].

**Safe claims and do-not-claim.** Safe: "FLPA ran 30–700× faster than igraph LPA on 7 graphs up to 69 M edges, with a 65% giant cluster on LiveJournal". Do not claim FLPA is parallel or deterministic.

**Citation leads.** Raghavan 2007 (LPA, pending); Barber & Clark 2009 (LPA as modularity-like objective); Xie & Szymanski (LabelRank).

**Decision proposed.** monitor; for m4-09 prefer size-constrained or deterministic synchronous LPA over plain FLPA.

## yang-2012-groundtruth

```yaml
title: Defining and Evaluating Network Communities based on Ground-truth
authors: Jaewon Yang, Jure Leskovec
year: 2012
venue: ICDM 2012 (KAIS 2015)
doi: 10.1109/ICDM.2012.138
arxiv: 1205.6233
fulltext: (the copy at local)
local: /home/tux/graphlab/papers/communities/2012-yang-ground-truth.pdf sha256:a70efaa4593280622705cdb3d011a3ff9cd2adbf943d462ff50558c0820d4e92
code: none read here
read: secondary
read_parts: [results read by the first review]
retrieved: 2026-11-30
record: openalex W2620315948
cites: []
cited_by: []
area: r3-communities
```

Over 230 networks with functional ground-truth groups (incl. com-LiveJournal, com-Orkut, com-Friendster), conductance and triad-participation ratio track ground truth best; modularity ranks them poorly. **Takeaway.** The quality protocol adds conductance and precision/recall against SNAP's top-5,000 groups, with the caveat of peel-2017 (metadata is not ground truth; not read here, in queue). 
**Safe claims and do-not-claim.** Safe: conductance and TPR track their ground truth. Do not treat SNAP groups as true communities without Peel et al. 2017's caveat.

**Citation leads.** Peel, Larremore, Clauset 2017 (in queue).

**Decision proposed.** adopt (protocol item).

## zhang-2014-significant

```yaml
title: Scalable detection of statistically significant communities and hierarchies, using message passing for modularity
authors: Pan Zhang, Cristopher Moore
year: 2014
venue: PNAS 111(51):18144–18149
doi: 10.1073/pnas.1409770111
arxiv: 1403.5787
record: openalex W2156028561 (arXiv 1403.5787 (abstract page, v3 2014-12-27))
fulltext: https://arxiv.org/pdf/1403.5787
local: /home/tux/graphlab/papers/r3-communities/2014-zhang-significant.pdf sha256:4ae492b79d47fb7898d2b942c793b2c9ac3fe5b9116b7f273a70db22c3255abf
code: none read
read: partial
read_parts: [abstract, §I (Fig. 1), §II method (retrieval partition), §III.A phase diagram, Table I, §III.C hierarchical clustering, §III.D comparison]
retrieved: 2026-11-30
cites: [guimera-2004-fluctuations, good-2010-degeneracy]
cited_by: [jeub-2018-consensus, peixoto-2021-descriptive]
area: r3-communities
```

**Problem and contract.** Modularity maximization overfits: random graphs reach high
modularity, and near-optimal partitions disagree. The paper asks which communities are
statistically significant and how deep a hierarchy really goes.

**How it works.** Modularity is the energy of a Gibbs distribution at inverse temperature
β. Belief propagation (BP) estimates the node marginals; the "retrieval partition"
assigns each node its most likely group. In an Erdős–Rényi graph there is no retrieval
phase between the paramagnetic and spin-glass phases; with real structure there is.
The number of groups q* is where the retrieval modularity stops growing. Hierarchy:
apply recursively to each group and stop when a subgraph has no retrieval state (§III.C).

**Results, with their conditions.** Fig. 1: an ER graph (n = 5,000) reaches modularity
0.391 by simulated annealing, more than the true partition (0.333) of a planted graph of
the same size and degrees. Table I: web-Google (916,428 nodes, 4.3 M edges) q* = 5,
Q 0.724, 2,331 s, 505 iterations; Gnutella q* = 7 where Louvain finds 66 groups;
Epinions q* = 4 where Louvain finds 949. Political blogs: a 5-level hierarchy with 14
groups, recursion stopped by the test.

**Limits.** Cost grows with q and the number of BP iterations: 39 minutes for a 4.3 M-edge
graph (their machine, 2014). At Friendster scale (1.8 G edges) this is far outside a map
build. It finds few, large groups: a "significant" structure, not a navigation structure.

**Takeaways for Everygraph.**
- The principle is the right one for Q3 ("is this level or split informative?"): stop
  splitting a region when the split is not distinguishable from a random graph with the
  same degrees. Where: m4-07 (map hierarchy) and m4-05 (quality gates).
- The method itself is too slow at our scale. Cheaper stand-ins: the closed-form
  ER bound (guimera-2004-fluctuations) as a flag, and one Leiden run on a degree-preserving
  rewired copy of a region as the calibrated null. See `synthesis.md` § 4.

**Safe claims and do-not-claim.** Safe: "modularity finds illusory communities in random
graphs; a recursive significance test can stop a hierarchy (Zhang and Moore 2014)". Do not
claim it scales to billions of edges.

**Citation leads.** Reichardt and Bornholdt (2006, expected modularity); Decelle et al.
(2011, SBM detectability); Kawamoto and Kabashima (modularity BP, 2015–2017); Peixoto
nested SBM.

**Decision proposed.** adopt the principle (stop rule by significance); reject the BP
method at our scale.
