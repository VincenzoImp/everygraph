---
id: linux-2026-workingset-mglru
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
---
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
