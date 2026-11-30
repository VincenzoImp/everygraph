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
