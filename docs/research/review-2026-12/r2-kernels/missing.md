# r2-kernels: sources not obtained

Each entry was searched at the DOI page, arXiv, the authors' pages, OpenAlex and Semantic
Scholar. The ACM Digital Library returns HTTP 403 to scripts; the owner can download
these by hand.

## 1. GPOP, journal version (priority: medium)

- Title: GPOP: A Scalable Cache- and Memory-efficient Framework for Graph Processing over
  Parts
- Authors: Kartik Lakhotia, Rajgopal Kannan, Sourav Pati, Viktor Prasanna
- Year, venue: 2020, ACM Transactions on Parallel Computing 7(1)
- DOI: 10.1145/3380942
- Download: https://dl.acm.org/doi/pdf/10.1145/3380942
- Where searched: dl.acm.org (403 by script); OpenAlex (`is_oa: false`, closed, no
  repository copy); Semantic Scholar (`openAccessPdf: CLOSED`); arXiv 1806.08092 (v3 of
  2019-11-19 is the latest; its DOI field points to the PPoPP'19 poster
  10.1145/3293883.3299108, not to the journal).
- Why it matters: the owner's handoff cites "Tab. 3" of the ACM version for GPOP's
  Friendster time (8.05 s, 10 iterations). The arXiv v3 Table 3 has the same 8.05 s on a
  68.35 M-vertex, 2,568 M-edge "friend" graph, but does not say whether Table 3 used the
  36-core or the 16-core machine.
- Part missing: the journal's experimental setup and Table 3, to settle the machine and
  check for changes against arXiv v3.
- Decision it blocks: none directly. The #22 experiment does not depend on it; the
  scale check in the GPOP card stays labelled "machine not certain" until it is read.

## 2. Locality and convergence sources (priority: low to medium)

All searched at the DOI page, the authors' pages, OpenAlex/Unpaywall and Semantic Scholar
by the reader agents on 2026-11-30. None blocks a decision on its own: the #22 experiment
answers the question on our machine.

| Work | DOI or id | URLs tried | Why it matters | Blocks |
|---|---|---|---|---|
| Jamet et al., Practically tackling memory bottlenecks of graph-processing workloads (IPDPS'24) | 10.1109/IPDPS57955.2024.00096 | upcommons.upc.edu/bitstreams/9101bd3c-4ffc-4121-8479-5be07d35f6b3/download (security check); hdl.handle.net/2117/411973 (HTTP 418); recercat.cat/handle/2117/411973 (403); bsc.es publication page (Anubis) | named gap of sota-coverage; hardware, so low | nothing |
| Koohi Esfahani et al., Graptor (ICS'20) | 10.1145/3392717.3392753 | https://dl.acm.org/doi/pdf/10.1145/3392717.3392753 (403); blogs.qub.ac.uk/dipsa/category/graptor/ (no PDF) | vectorized pull and push, claims 2.33× over GraphIt | nothing (monitor) |
| Software-defined floating-point formats (ICS'22) | 10.1145/3524059.3532360 | https://dl.acm.org/doi/pdf/10.1145/3524059.3532360 (403) | fewer bytes per node for PageRank state | a later precision decision |
| Chen et al., Syze (IEEE TPDS 2023) | ieeexplore 10012415 | https://www.cs.nthu.edu.tw/~ychung/Journal/2023-IEEE-TPDS.pdf (403) | claims up to 2.81× over GPOP | the choice of arm in the #22 prototype (weakly) |
| Huang, Liu, Wu, APPR (ICPADS 2020) | – | https://liuzhidan.github.io/files/2020-ICPADS-APPR.pdf (404) | claims a large gain over PCPM | nothing |
| Locality analysis of graph reordering (IISWC'21) | 10.1109/iiswc53511.2021.00020 | blogs.qub.ac.uk/DIPSA/wp-content/uploads/sites/319/2023/02/Locality-Analysis-AuthorsCopy.pdf (HTTP 500 twice) | ordering and PageRank locality (shared with r5) | nothing |
| Del Corso, Gullì, Romani, fast PageRank computation via a sparse linear system (Internet Math. 2(3), 2005) | Project Euclid im/1150474883 | projecteuclid.org …/im/1150474883.full (Incapsula bot wall); pages.di.unipi.it/delcorso/cur.html (no PDF) | Gauss–Seidel and block iteration counts with reordering: the most valuable missing convergence source | the block Gauss–Seidel experiment's prior (weakly) |
| McSherry, a uniform approach to accelerated PageRank computation (WWW'05) | 10.1145/1060745.1060829 | https://dl.acm.org/doi/pdf/10.1145/1060745.1060829 | Gauss–Seidel-like propagation order | nothing |
| GoGraph, TKDE version | 10.1109/TKDE.2025.3623928 | Unpaywall is_oa false; ieeexplore closed | the title suggests changed content ("incremental reordering") | nothing |
| Fuad, Vedadi Gargary, BFSBlitz (FCPC'25) | 10.1145/3711708.3723444 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723444 | direct BFS engineering; abstract compares with serial only | nothing |
| Zhang, Qin, Zhang, Liu, HisOrder (FCPC'25) | 10.1145/3711708.3723445 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723445 | BFS-aware ordering (r5) | nothing |
| Loukil, Sfaxi, Robbana, Scaling down to scale up (Computing 2025) | 10.1007/s00607-025-01510-2 | OpenAlex: closed, no open copy | the only reproduction-style single-machine framework benchmark found (anti-echo-chamber check) | nothing |
