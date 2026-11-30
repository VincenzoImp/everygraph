---
id: jasny-2026-iouring
title: "High-Performance DBMSs with io_uring: When and How to use it"
authors: Matthias Jasny, Muhammad El-Hindi, Tobias Ziegler, Viktor Leis, Carsten Binnig
year: 2026
venue: PVLDB 19
arxiv: 2512.04859
fulltext: https://arxiv.org/abs/2512.04859
local: /home/tux/graphlab/papers/io-memory/2026-jasny-iouring-dbms.pdf sha256:24cfdc25e8bb736cfd16287076468089b5d8be1cc311fffdd660b7cce531aa8f
code: not read
record: S2:6ec3cae1802220a06b1cad7562e4f1e5cb3c740c (arXiv 2512.04859)
read: secondary
read_parts: [the earlier review read it (helper; network part skimmed)]
retrieved: 2026-11-30
area: r1-ooc
cites: [leis-2023-vmcache]
cited_by: []
---
**Problem and contract.** When and how io_uring pays in a DBMS.

**How it works (secondary).** Fibers or batching; registered buffers, passthrough, IOPOLL,
SQPOLL.

**Results, with their conditions.** Earlier review: fibers +10× over synchronous;
registered buffers +11%, passthrough +20%, IOPOLL +21%, SQPOLL +32% with an extra core
(EPYC 9654P, 8× CM7-R); "io_uring is not a panacea".

**Limits.** Many-drive server; our host has one NVMe.

**Takeaways for Everygraph.** Confirms #263's decision (no io_uring; a `pread` pool within
1–6% of io_uring here). For the streamed regime (synthesis H1–H2), direct reads and
overlap matter, not the system call interface.

**Safe claims and do-not-claim.** Safe: io_uring needs batching or fibers to pay. Do not
claim its gains on one drive.

**Citation leads.** Didona'22; Haas and Leis'23; vmcache.

**Decision proposed.** reject io_uring for now (as #263); monitor.
