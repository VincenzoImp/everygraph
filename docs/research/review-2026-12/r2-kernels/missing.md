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
- Update 2026-11-30: the file supplied as `papers/found/10_1145_3380942.pdf` is arXiv v3
  (first page "arXiv:1806.08092v3"), byte-identical to the file supplied for the PPoPP'19
  DOI (sha256 394b92e8…). The journal text is still missing; please download the PDF from
  the ACM link above by hand.

## 2. Locality and convergence sources (priority: low to medium)

All searched at the DOI page, the authors' pages, OpenAlex/Unpaywall and Semantic Scholar
by the reader agents on 2026-11-30. None blocks a decision on its own: the #22 experiment
answers the question on our machine.

| Work | DOI or id | URLs tried | Why it matters | Blocks |
|---|---|---|---|---|
| **Closed 2026-11-30 (owner download; read in full).** Jamet et al., Practically tackling memory bottlenecks of graph-processing workloads (IPDPS'24) | 10.1109/IPDPS57955.2024.00096 | upcommons.upc.edu/bitstreams/9101bd3c-4ffc-4121-8479-5be07d35f6b3/download (security check); hdl.handle.net/2117/411973 (HTTP 418); recercat.cat/handle/2117/411973 (403); bsc.es publication page (Anubis) | named gap of the coverage audit of 2026-11-25; hardware, so low | nothing |
| **Closed 2026-11-30 (owner download; read in full).** Graptor (ICS'20; sole author Vandierendonck, not Koohi Esfahani) | 10.1145/3392717.3392753 | https://dl.acm.org/doi/pdf/10.1145/3392717.3392753 (403); blogs.qub.ac.uk/dipsa/category/graptor/ (no PDF) | vectorized pull and push, claims 2.33× over GraphIt | nothing (monitor) |
| **Closed 2026-11-30 (owner download; read in full).** Software-defined floating-point formats (ICS'22) | 10.1145/3524059.3532360 | https://dl.acm.org/doi/pdf/10.1145/3524059.3532360 (403) | fewer bytes per node for PageRank state | a later precision decision |
| Chen et al., Syze (IEEE TPDS 2023) | ieeexplore 10012415 | https://www.cs.nthu.edu.tw/~ychung/Journal/2023-IEEE-TPDS.pdf (403) | claims up to 2.81× over GPOP | the choice of arm in the #22 prototype (weakly) |
| Huang, Liu, Wu, APPR (ICPADS 2020) | – | https://liuzhidan.github.io/files/2020-ICPADS-APPR.pdf (404) | claims a large gain over PCPM | nothing |
| Locality analysis of graph reordering (IISWC'21) | 10.1109/iiswc53511.2021.00020 | blogs.qub.ac.uk/DIPSA/wp-content/uploads/sites/319/2023/02/Locality-Analysis-AuthorsCopy.pdf (HTTP 500 twice) | ordering and PageRank locality (shared with r5) | nothing |
| Del Corso, Gullì, Romani, fast PageRank computation via a sparse linear system (Internet Math. 2(3), 2005) | Project Euclid im/1150474883 | projecteuclid.org …/im/1150474883.full (Incapsula bot wall); pages.di.unipi.it/delcorso/cur.html (no PDF) | Gauss–Seidel and block iteration counts with reordering: the most valuable missing convergence source | the block Gauss–Seidel experiment's prior (weakly) |
| **Closed 2026-11-30 (owner download; read in full).** McSherry, a uniform approach to accelerated PageRank computation (WWW'05) | 10.1145/1060745.1060829 | https://dl.acm.org/doi/pdf/10.1145/1060745.1060829 | Gauss–Seidel-like propagation order | nothing |
| **Closed 2026-11-30 (owner download; read in full).** GoGraph, TKDE version | 10.1109/TKDE.2025.3623928 | Unpaywall is_oa false; ieeexplore closed | the title suggests changed content ("incremental reordering") | nothing |
| **Closed 2026-11-30 (owner download; read in full).** Fuad, Vedadi Gargary, BFSBlitz (FCPC'25) | 10.1145/3711708.3723444 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723444 | direct BFS engineering; abstract compares with serial only | nothing |
| Zhang, Qin, Zhang, Liu, HisOrder (FCPC'25) | 10.1145/3711708.3723445 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723445 | BFS-aware ordering (r5) | nothing |
| Loukil, Sfaxi, Robbana, Scaling down to scale up (Computing 2025) | 10.1007/s00607-025-01510-2 | OpenAlex: closed, no open copy | the only reproduction-style single-machine framework benchmark found (anti-echo-chamber check) | nothing |

## 3. Kernel frontier sources (priority: low unless noted)

| Work | DOI | URLs tried | Part missing | Blocks |
|---|---|---|---|---|
| **Closed 2026-11-30 (owner download; read in full).** Kabir, Madduri, PKC (IPDPSW'17) | 10.1109/IPDPSW.2017.151 | OpenAlex (closed); Semantic Scholar (CLOSED); cse.psu.edu/~kxm85/ (no PDF; publications_bib 404); etda.libraries.psu.edu/catalog/15185hzk134 (Cloudflare 403); ResearchGate (request only) | full method and evaluation | nothing: secondary sources suffice |
| **Closed 2026-11-30 (owner download; read in full).** Dasari, Ranjan, Zubair, ParK (BigData'14) | 10.1109/BigData.2014.7004366 | ResearchGate (request only); digitalcommons.odu.edu/cgi/viewcontent.cgi?article=1052&context=computerscience_etds (Cloudflare 403); IEEE Xplore (paywall) | full text | nothing |
| **Closed 2026-11-30 (owner download; read in full).** Jia et al., FastCC (TACO'26) | 10.1145/3803020 | https://dl.acm.org/doi/pdf/10.1145/3803020 (403); arXiv (no hit) | everything beyond the abstract | whether the WCC frontier moved (medium priority: the only >10× claim over ConnectIt) |
| Chen, Chung, Rebo (IPDPS'26) | 10.1109/IPDPS65963.2026.00088 | IEEE CSDL (paywall); yuang-chen.github.io; arXiv | baselines, machine | the PageRank frontier check (medium) |
| **Closed 2026-11-30 (owner download; read in full).** Luo, Hu, Feng, Fast-SCC (SSRN 2026) | 10.2139/ssrn.6277055 | papers.ssrn.com (403) | evaluation setup | nothing |
| FCPC'25 papers (7, e.g. cache-optimized BFS) | 10.1145/3711708.3723443 – 3723452 | ACM DL (403) | full texts | nothing likely |
| **Closed 2026-11-30 (owner download; read in full).** A deterministic work–depth tradeoff for SCC (SPAA'25) | 10.1145/3694906.3743350 | https://dl.acm.org/doi/pdf/10.1145/3694906.3743350 | full text | nothing (theory) |
| Montresor et al., TPDS journal version | 10.1109/TPDS.2012.124 | IEEE (paywall); arXiv 1103.5320 (6-page version read) | journal extensions | nothing |
| Algorithm 1037, final ACM version | 10.1145/3577195 | https://dl.acm.org/doi/pdf/10.1145/3577195 (403); the 2022 preprint read | differences from the preprint, if any | nothing |
| **Closed 2026-11-30 (owner download; read in full).** Meyer, Sanders, Δ-stepping (J. Algorithms 49(1), 2003) | 10.1016/S0196-6774(03)00076-2 | the Elsevier text link from Crossref (blocked by the local permission classifier); KIT author directory (only ESA'98 and Euro-Par'00 copies) | full analysis and experiments; the owner can fetch https://www.sciencedirect.com/science/article/pii/S0196677403000762 (open archive) | nothing |
| **Closed 2026-11-30 (owner download; read in full).** Vedadi Gargary, Fuad, Hyb-Stepping (FCPC'25) | 10.1145/3711708.3723447 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723447 | full text (a candidate that claims to beat ρ/Δ*) | the SSSP frontier check (low) |
| Hu, Li, Du, Ji, Adaptive optimizations for parallel SSSP (FCPC'25) | 10.1145/3711708.3723450 | https://dl.acm.org/doi/pdf/10.1145/3711708.3723450 | full text | the SSSP frontier check (low) |
| **Closed 2026-11-30 (owner download; read in full).** Grimes et al., QPID (SPAA'26 BA) | 10.1145/3816782.3819208 | https://dl.acm.org/doi/pdf/10.1145/3816782.3819208 | full text | nothing |
| **Closed 2026-11-30 (owner download; read in full).** Inariba, Akiba, Yoshida, Random-radius ball method for estimating closeness centrality (AAAI'17) | 10.1609/aaai.v31i1.10498 | https://ojs.aaai.org/index.php/AAAI/article/view/10498/10357 (anti-bot page); Semantic Scholar (429) | full text: it claims HyperBall's centrality estimates are biased | #52's default estimator (medium priority) |
| Borassi, Natale, KADABRA (ACM JEA 2019) | 10.1145/3284359 | https://dl.acm.org/doi/pdf/10.1145/3284359 | journal extensions (arXiv v4 read) | nothing |
| Yang et al., Oasis extension (ACM TOS 2026) | 10.1145/3813113 | https://dl.acm.org/doi/pdf/10.1145/3813113 | extensions (FAST'25 read) | nothing |
| HoneyComb parallel WCOJ (SIGMOD'25) | 10.1145/3725307 | https://dl.acm.org/doi/pdf/10.1145/3725307 | full text | nothing |

## Added 2026-11-30 (citation-graph triage)

Each was searched at the DOI page, arXiv (export API, title words) and the open-access
column of the citation-graph TSV; none has an open copy there.

| Priority | Title | Authors, year, venue | DOI and URLs | Why it matters; part missing; decision it blocks |
|---|---|---|---|---|
| high | Accelerating SpMV for Scale-Free Graphs with Optimized Bins | ICDE 2024 | 10.1109/ICDE60146.2024.00190; https://doi.org/10.1109/ICDE60146.2024.00190 | A binning SpMV newer than propagation blocking and PCPM; whole paper; the arm list and the kill threshold of P1 |
| medium | Speeding Up SpMV for Power-Law Graph Analytics by Enhancing Locality & Vectorization | SC 2020 | 10.1109/SC41405.2020.00090; https://doi.org/10.1109/SC41405.2020.00090 | Locality plus SIMD for pull SpMV; whole paper; P1 arms |
| medium | Thrifty Label Propagation: Fast Connected Components for Skewed-Degree Graphs | Koohi Esfahani, Kilpatrick, Vandierendonck, Cluster 2021 | 10.1109/CLUSTER48925.2021.00042; https://pure.qub.ac.uk/en/publications/e1058742-5117-4ad8-85d2-2d12e274f1ce (Cloudflare) | Claims faster WCC than Afforest on skewed graphs; Tables of the evaluation; the WCC row of synthesis § 2 |
| medium | Connectivity-Aware Link Analysis for Skewed Graphs | ICPP 2023 | 10.1145/3605573.3605579; https://dl.acm.org/doi/pdf/10.1145/3605573.3605579 | PageRank on skewed graphs from the iHTL group; whole paper; P1 arms |
| low | The Implications of Page Size Management on Graph Analytics | IISWC 2022 | 10.1109/IISWC55918.2022.00026; https://doi.org/10.1109/IISWC55918.2022.00026 | THP vs explicit huge pages on graph kernels; whole paper; P4 (prior already set by beamer-2015-locality) |

## Second late-papers round, 2026-11-30

The owner's downloads closed the 13 rows marked above; each has a card read in full
(jia-2026-fastcc, inariba-2017-rrb, kabir-2017-pkc, zhou-2024-gograph,
vandierendonck-2020-graptor, vandierendonck-2022-sdfp, jamet-2024-sdc, luo-2026-fastscc,
fuad-2025-bfsblitz, vedadi-gargary-2025-hybstepping, grimes-2026-qpid,
karczmarz-2025-detscc, mcsherry-2005-uniform). Every file was the expected paper; none
was a duplicate. The other rows stay open here. HisOrder and Loukil et al. are among the
owner's downloads but belong to other areas' rounds (r5, r7).
