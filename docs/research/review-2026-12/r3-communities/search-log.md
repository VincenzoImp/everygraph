# r3-communities: search log

All queries on 2026-11-30. "Kept" names the card or queue row it fed.

## Starting material (read before searching)

- `docs/research/sota-communities.md`, `/home/tux/graphlab/sota-2026-11-26/communities.md`,
  `docs/research/sota-review-2026-11.md` (§ 0, § 1, S8, § 9), the coverage audit of 2026-11-25
  (community rows; in git history), the audit `/home/tux/graphlab/review-2026-12/community.txt`, the handoff.
- ADR 0029 (whole, with "The cache as built"), ADR 0015, FINDINGS § B2 and § M1-02,
  `lab/m1-04-det-leiden-scaling/README.md` and `results/seeds-lj-orkut.jsonl`,
  `lab/m1-09-hierarchy-order/results/README.md`, plan issues m1-04, m1-09, m1-14, m2-23,
  m4-04, m4-12, m4-19.
- Code: `crates/everygraph-community/src/level.rs` (l. 1–120, 240–320, 540–730, 840–960,
  990–1230), `aggregate.rs` (l. 1–30, 205–335); lab `b2-leiden/src/main.rs` (bucket shift).

## Gap from earlier reviews

- "Sahu (HPDC'26)" (sota-review-2026-11.md § 9, not accessible): two HPDC '26 papers by
  Sahu exist (OpenAlex author query by ORCID 0000-0001-5140-6578). Both ACM texts answer 403
  to scripts; their arXiv preprints were read (sahu-2026-tracking secondary,
  sahu-2026-lowmemlpa partial). Both in `missing.md`.

## Pass 1 — out of core, semi-external, deterministic schedules

| tool | terms | filters | hits | kept | why |
|---|---|---|---|---|---|
| curl | dl.acm.org/doi/pdf/10.1145/3806645.3807601 | — | 403 | missing.md #1 | anti-bot wall |
| OpenAlex | works/doi:10.1145/3806645.3807601 | — | 1 | sahu-2026-tracking (record) | OA hybrid, no pdf_url |
| WebSearch | Sahu "Efficient Tracking of Communities on Evolving Graphs with Leiden" HPDC 2026 | — | 10 | sahu-2026-tracking | finds the second HPDC'26 paper |
| arXiv | abs/2410.15451 | — | 1 | sahu-2026-tracking | only v1 (2024) |
| OpenAlex | works?filter=authorships.author.orcid:0000-0001-5140-6578, from 2025 | — | 15 | sahu-2026-lowmemlpa, sahu-2024-sketches | author sweep |
| WebSearch | νMG-LPA νBM-LPA memory efficient GPU label propagation Sahu arXiv | — | 9 | sahu-2026-lowmemlpa | arXiv 2411.19901 |
| WebSearch | out-of-core Louvain community detection single machine SSD billion edges | — | 9 | dindoost-2026-wcc (lead) | no out-of-core Louvain found; only in-RAM or distributed |
| WebSearch | semi-external memory Leiden algorithm community detection larger than memory | — | 10 | sahu-2024-sketches | no semi-external Leiden found |
| WebSearch | deterministic parallel label propagation clustering reproducible independent of thread count | — | 9 | queue (TeraPart, KaMinPar) | an `ursa` PR with 64 fixed sub-rounds (software, not kept: no paper, no evaluation beyond planted graphs) |
| WebSearch | cache locality graph reordering speeds up Louvain Leiden community detection vertex ordering study | — | 9 | barik-2020-reordering; queue (Rabbit Order) | the only systematic ordering study with Louvain |
| WebSearch | "Well-connected community detection at extreme scale" Bader 2026 | — | 9 | dindoost-2026-wcc | — |
| WebSearch | buffered streaming graph partitioning HeiStream BuffCut label propagation blocks one pass memory | — | 10 | queue (HeiStream, BuffCut) | adjacent community (partitioning) |
| WebSearch | block Gauss-Seidel hybrid synchronous asynchronous label propagation deterministic graph clustering blocks | — | 9 | queue (Cordasco–Gargano; Anzt–Dongarra) | adjacent communities for option B |
| local count | same-group adjacency share for G = 1…65,536 on lj, orkut, twitter-sym, Friendster, web-google, roadNet-CA | `MemoryMax` 4–6G | 6 rows | `data/locality.jsonl` | load-independent evidence for § 1.4 |
| citegraph.py | seeds `citegraph/seeds-algorithms.txt` (19), `--hops 2`, keywords out-of-core, external memory, semi-external, locality, cache, deterministic, Leiden, Louvain, label propagation, streaming, I/O, synchronous | default `--max-citing 400` | stopped after about 35 minutes with no output: OpenAlex's shared keyless budget ran out (repeated `failed:` lines; brief, third addendum) | — | **pending**: the coordinator runs it once a key is in place; a hop-1 retry was stopped at once |

Hand chasing, one hop: pLeiden → Jet afterburner, Krause 2025 (carded); DSLM → Thrill,
Akhremtsev (carded); Mt-KaHyPar 2022 → RandSort/RandDist (queue); Barik → Rabbit Order
(queue); clust-libreville-rs → leiden-rs 0.8.1, CHAMP, Peel 2017, Peixoto 2017, Karrer–Newman,
Lancichinetti 2010 (queue).

## Pass 2 — quality, stability, significance, maps

| tool | terms | filters | hits | kept | why |
|---|---|---|---|---|---|
| WebSearch | Zhang Moore "Scalable detection of statistically significant communities and hierarchies" arXiv | — | 10 | zhang-2014-significant | — |
| WebSearch | Park Tabatabaee Warnow "Well-connectedness and community detection" arXiv | — | 10 | park-2024-wellconnected; tabatabaee-2025-fastensemble | — |
| arXiv | 1403.5787, 2303.02813, 1611.07769, 1710.02249, 1203.6093, 0807.4052, 2409.02077, 2411.19901, 2410.15451, cond-mat/0403660, 1306.3398 | — | 11 PDFs | cards of the same ids | one duplicate (2410.15451 = the earlier review's file, same SHA-256), removed |
| author page | eecs.wsu.edu/~ananth/papers/Barik_IISWC20.pdf; davidbader.net/…/2026-drubypcwb.pdf | — | 2 PDFs | barik-2020-reordering, dindoost-2026-wcc | — |
| WebSearch (failures and reproductions) | Leiden algorithm results not reproducible nondeterministic different runs thread count issue | — | 9 | clustlibreville-2026 | finds a deterministic parallel Leiden that contradicts our novelty claim; scanpy issues on CPU-dependent results (not kept: anecdotes) |
| GitHub | btraven00/clust-libreville-rs, shallow clone @ f78346f | — | 1 | clustlibreville-2026 | code read |
| WebSearch (failures) | parallel Louvain Leiden poor quality road networks mesh graphs synchronous moves oscillation negative result | — | 9 | queue (Verweij 2020 thesis) | no published negative result on road graphs found; GVE reports only higher runtime per edge on road graphs |
| citegraph.py | seeds `citegraph/seeds-quality.txt` (17) | — | not run | — | **pending** (OpenAlex budget) |

## Anti-echo-chamber checks (status at checkpoint 1)

- Seeds span project-specific (ADR 0029, labs), seminal (Louvain, Leiden, Guimerà 2004,
  Fortunato 2007) and recent (pLeiden 2026, Sahu 2026, clust-libreville 2026): yes.
- Adjacent communities: partitioning (HeiStream, Mt-KaHyPar), numerical linear algebra
  (block-asynchronous relaxation), single-cell analysis (reproducibility issues): yes, at
  query level; their texts are still in the queue.
- Failures and negative results: one query (reproducibility); it found the most important
  new item. A second query on road graphs found no published negative result: our
  roadNet-CA count (§ 1.4 of the synthesis) is so far the only evidence, which makes E1's road arm
  necessary.
- Rejected near-misses re-examined: not yet.
- Dominance: Sahu (5 cards) and the KIT group (Mt-KaHyPar, DSLM, KaHIP family) dominate
  the algorithm side; this reflects who publishes parallel Leiden/Louvain engineering, but
  the queue adds GPU, physics and statistics groups.

Saturation is **not** declared.

## Round 2 (2026-11-30) — citation graph, full reads

| tool | terms | filters | hits | kept | why |
|---|---|---|---|---|---|
| citegraph.py (coordinator's run) | seeds `citegraph/seeds-algorithms.txt` (19), 2 hops | top 400 | 400 | 13 accepted, 9 frontier (queue.md, round-2 table) | most rows are classics, surveys, applications; rejected by group with reasons |
| citegraph.py (coordinator's run) | seeds `citegraph/seeds-quality.txt` (17), 2 hops | top 400 | 400 | 6 accepted, 10 frontier | same |
| direct download (arXiv, Nature, KIT, VT, PLOS) | 15 OA PDFs of accepted rows | legal OA only | 14 PDFs | `papers/r3-communities/` | two links returned HTML (UMN, UiB): listed |
| WebSearch | "Parallel Louvain Algorithms with Convergence Guarantee" IPDPS 2026 arXiv | — | 9 | niu-2026 (abstract) | no preprint; Semantic Scholar marks it closed |
| WebSearch | "C++ vs. Rust for Shared-Memory Community Detection with the Leiden Algorithm" | — | 9 | missing.md #4 | thesis PDF not fetchable by script |
| Semantic Scholar API | DOI:10.1109/IPDPS65963.2026.00019 | one request | 1 | abstract | — |

Second search pass result: new works, no new technique for the I/O design; two
takeaways changed (T14, T15). Saturation not declared (PROTOCOL.md needs two passes in a
row without a decision change).

### Anti-echo-chamber checks (round 2)

- Seeds: project-specific (ADR 0029, m1-04), seminal (Louvain, Leiden, Guimerà 2004, LFR
  2008, Newman 2016) and recent (DetJet 2025, pLeiden 2026, Niu 2026, Dindoost 2026):
  yes.
- Adjacent communities, read in full: partitioning (DetJet, SDet, TeraPart, StreamCpi),
  statistics (Riolo–Newman, Newman 2016, Gates), statistical physics (Guimerà), HPC
  benchmarking (Dey 2025): yes.
- Failures and negatives: GVE reports leidenalg's float-precision disconnections;
  Dey 2025 reports uninformative Louvain/Infomap results; Dindoost 2026 reports VieCut
  crashes; CluStRE's time cut-offs; NetworKit's lock-bound scaling: yes.
- Rejected near-misses re-examined: BiPart (kept rejected: dominated in two full reads);
  HPEC 2019 scaling study (kept rejected: same codes as Dey 2025); Hollocou SCoDA (kept
  rejected: Friendster Q 0.033 in CluStRE Table 1).
- Dominance: KIT/Heidelberg (8 full reads) and Sahu (5 cards) still dominate the
  algorithm side, because they publish most deterministic and parallel Leiden/Louvain
  engineering; the quality side is spread over Michigan, Leiden, UIUC, Virginia Tech,
  Northwestern.
| owner downloads (late papers, 2026-11-30) | Sahu, HPDC 2026 (ACM text) | — | 1 | sahu-2026-tracking: read in full | T18 gains a second candidate; the tracking step as published is not deterministic |
