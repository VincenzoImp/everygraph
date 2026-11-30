---
id: mackenzie-2021-fasterbp
title: Faster Index Reordering with Bipartite Graph Partitioning
authors: Joel Mackenzie, Matthias Petri, Alistair Moffat
year: 2021
venue: SIGIR 2021 (Proc. 44th ACM SIGIR), pp. 1910–1914 (short paper)
doi: 10.1145/3404835.3462991
record: crossref:10.1145/3404835.3462991
fulltext: author copy (local PDF; origin as recorded in /home/tux/graphlab/papers/storage/)
local: /home/tux/graphlab/papers/storage/2021-mackenzie-fasterbp.pdf sha256:ebcd9ea41cbdc12947c3ae28518de7c8f2eba2f81ad3c647c6aabc1adc8d919e (txt: .../storage/txt/2021-mackenzie-fasterbp.txt)
code: https://github.com/mpetri/faster-graph-bisection @ 4ba3bb2c3f8479b61535b34601e861feebcbfe72 (MIT, LICENSE on raw.githubusercontent; crate name `rgb`; not cloned)
read: full
read_parts: [§1–4, Figs. 1–5, Tables 1–4]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2016-bp, mackenzie-2019-bpreproducibility, boldi-2004-webgraph, ottaviano-2014-pef, pibiri-2020-invertedsurvey]
cited_by: [mackenzie-2022-bptradeoffs]
---
**Problem and contract.** Make BP faster with the same or nearly the same LogGap. Indexes
only. The preliminary version of mackenzie-2022-bptradeoffs; the TKDE paper supersedes it
and adds web graphs.

**How it works.** Three changes (§2): (1) cooling: in iteration i swap only if the bias
difference exceeds i bits, which damps swap cycles (the f_l = f_r = 1 flip-flop, Table 1);
(2) two cheaper bias estimators, Eq. 4 (assumes equal halves, log2(1+x) ≈ 1.44x, four logs)
and Eq. 5 (log2 f_r − log2 f_l, two logs, symmetric); (3) sort-free swapping: with signed
biases on a common scale, the median (Floyd–Rivest, O(N) expected) splits the documents, so
the two sorts per iteration disappear (Fig. 3). Rust, Rayon work stealing.

**Results, with their conditions.** 2× Xeon Gold 6144, 512 GiB, 32 threads, in memory.
- Baseline BP (Eq. 2), URL input, Table 3: Wikipedia LogGap 3.33 in 352 s, Gov2 1.83 in
  1,967 s, CC-News-En 1.29 in 5,674 s.
- CC-News-En: 95 → 26 min (3.7×) "with no loss of compression effectiveness" (§1).
  Wikipedia: Eq. 4 + cooling 77 s (4.6×), LogGap 3.32 (§3). BIC sizes within 1% (§3).
- Median instead of sort (Table 4, Eq. 5, no cooling): CC-News 1,829 → 1,780 s; with a
  sequential sort 1,979 s. Sorting is a small part of the time.
- "Input order does not alter the experimental outcomes" (§3), not shown in a table.
- Left out: graphs, memory, determinism, thread scaling, any query speed.

**Limits.** Short paper; graph results appear only in the TKDE extension, where the gains
are smaller (2.7× on LiveJournal with 4% worse LogGap, mackenzie-2022-bptradeoffs Table 7).
The 3.7× headline is for a dense inverted index (M/N ≈ 200), the case where cooling and Eq.
5 help most. The three estimators give quite different orders (Fig. 5), so an estimator is a
format-visible choice if the order must be reproducible.

**Takeaways for Everygraph.** m2-24 cites this paper for "about 3.7× faster". For graphs,
cite mackenzie-2022-bptradeoffs instead (see its card). Our lab `bp.rs` already has cooling.
Determinism: Floyd–Rivest with a fixed pivot rule and an id tie-break is deterministic;
with random pivots it needs a seeded generator per subproblem (our inference). Cheapest
test: Eq. 4 against Eq. 2 in `bp.rs` on orkut (282 s lab baseline), bits and time.

**Safe claims and do-not-claim.** Safe: on CC-News-En (an inverted index) BP time fell
from 95 to 26 min at the same LogGap, 32 threads (§1, Table 3). Do not claim: "3.7× faster
BP on graphs"; that sort removal is the main speed-up (Table 4: about 3–10%).

**Citation leads.** Wang and Suel PVLDB 2019 (swap cycles); Arroyuelo et al. IP&M 2018
(hybrid lists for reordered collections); CIFF (Lin et al. SIGIR 2020).

**Decision proposed.** monitor: superseded by mackenzie-2022-bptradeoffs; keep only as the
origin of the "3.7×" figure that m2-24 quotes, which should be restated.
