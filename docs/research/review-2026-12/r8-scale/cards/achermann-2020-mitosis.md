---
id: achermann-2020-mitosis
title: "Mitosis: Transparently self-replicating page-tables for large-memory machines"
authors: Reto Achermann, Ashish Panwar, Abhishek Bhattacharjee, Timothy Roscoe, Jayneel Gandhi
year: 2020
venue: ASPLOS 2020 (read as arXiv 1910.05398)
doi: 10.1145/3373376.3378468
arxiv: 1910.05398
record: arXiv:1910.05398
fulltext: https://arxiv.org/abs/1910.05398
local: /home/tux/graphlab/papers/r8-scale/2020-achermann-mitosis.pdf sha256:e82e5c5931f79b1a63824d693b389bdcefff0bde6cc397fb30598a064fde834f
code: https://zenodo.org/records/3558908 (Linux patch artifact)
read: partial
read_parts: [abstract, §1–2 (page-table placement analysis, Table 1 workloads incl. Graph500 and PageRank), §6 results summary (1.34×, 3.24×), 2 MB page remarks]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** On multi-socket machines with large memory, page tables live on
one socket, so TLB misses pay remote page-table walks.

**How it works.** A Linux kernel extension that replicates and migrates page tables per
socket, transparently to applications.

**Results.** Up to 1.34× on multi-socket workloads (Graph500, PageRank among them) and up
to 3.24× when a process is migrated across sockets (abstract, §6). With 2 MB pages the
walk overhead is smaller but remains.

**Limits.** Needs a patched kernel; not available to a user-space engine.

**Takeaways for Everygraph.** Nothing to build. Two consequences: huge pages for state
reduce page-table walks and so also reduce this remote-walk cost; and on a server, pinning
threads to sockets and not letting the OS migrate the process matters (gill-2020-optane
found the same for page migration).

**Safe claims and do-not-claim.** Safe: the speedups as the authors' claims on their
machines.

**Decision proposed.** monitor.
