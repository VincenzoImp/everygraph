---
id: gill-2020-optane
title: "Single machine graph analytics on massive datasets using Intel Optane DC persistent memory"
authors: Gurbinder Gill, Roshan Dathathri, Loc Hoang, Ramesh Peri, Keshav Pingali
year: 2020
venue: PVLDB 13(8):1304–1318, 2020
doi: 10.14778/3389133.3389145
record: crossref:10.14778/3389133.3389145
fulltext: https://www.vldb.org/pvldb/vol13/p1304-gill.pdf
local: /home/tux/graphlab/papers/kernels/2020-gill-optane-galois.pdf sha256:d79b72798bdb3ded5230729ff24f5e4ebc7320d22cbc1a543299e831c28c3e5f
code: https://github.com/IntelligentSoftwareSystems/Galois (not cloned here)
read: full
read_parts: [§1–8, Tables 1–4, Figs. 3–11; the guidelines list of §8]
retrieved: 2026-11-30
area: r8-scale
cites: [dhulipala-2018-gbbs]
cited_by: [dhulipala-2020-sage]
---
**Problem and contract.** Can one large-memory machine (6 TB of Optane PMM in Memory Mode
behind 384 GB DRAM) replace a cluster for graph analytics on the largest public graphs?
Which runtime choices matter at that scale?

**How it works.** A measurement study with Galois, GAP, GraphIt and GBBS, against
D-Galois on a cluster and GridGraph on Optane in App Direct mode. Main machine: 2 × 24-core
Cascade Lake (96 threads), 384 GB DDR4, 6 TB Optane (§3). Inputs (Table 3): kron30
(1,073 M / 10.8 B), clueweb12 (978 M / 42.6 B), uk14 (788 M / 47.6 B), iso_m100, rmat32
(4,295 M / 68.7 B), wdc12 (3,563 M / 128.7 B; 1 TB in CSR binary).

**Results, with their conditions.**
- *NUMA allocation* (§4.1, Fig. 4): "local" allocation fails for allocations larger than
  one socket's memory. At t ≤ 24 threads, first-touch "blocked" puts all 320 GB on one
  socket and is 39× slower than at 48 threads on Optane; interleaved is 9× better than
  blocked there. At 48 threads blocked beats interleaved (fewer remote accesses). On DRAM
  both policies are similar.
- *NUMA page migration* (§4.2, Figs. 5–6): turning automatic migration off helps in most
  cases (up to 53% on one Optane case); it adds kernel time (TLB shootdowns) and moves
  local near-memory hits by less than 1%.
- *Page size* (§4.3): 2 MB pages always helped on large graphs; TLB misses fell 3.2×
  (clueweb12), 11.2× (uk14), 1.9× (wdc12); page-walk cycles fell 7.3×, 12.5×, 8.8×. The
  gain is larger on Optane than on DRAM. 1 GB pages were not tried (4 TLB entries).
- *Id width* (§6.1): GAP and GraphIt could not run wdc12 because they use signed 32-bit
  ids (limit 2^31 − 1). Galois was on average 3.8×, 1.9×, 1.6× faster than GraphIt, GAP
  and GBBS; Galois alone uses explicit 2 MB pages and NUMA-blocked allocation.
- *Against a cluster* (§6.3, Table 4): one Optane machine has a geomean 1.7× speedup over
  D-Galois on the minimum hosts that hold the graph (5 hosts, 20 for wdc12); PageRank is
  the exception, where the cluster's bandwidth wins.
- *Synthetic graphs mislead* (§5, §8): kron/rmat have tiny diameters; web crawls do not.

**Limits.** Optane PMM is discontinued (2022), so the absolute times have no successor
hardware; the lessons on NUMA, migration and page size carry to large DRAM machines (the
authors say so, §8, and repeat some on the 4-socket "Entropy" DRAM machine). Galois's
asynchronous algorithms are not deterministic.

**Takeaways for Everygraph.**
1. *The engine must own placement on a NUMA server* (§8 guideline). Concretely: allocate
   per-node state with explicit huge pages (our `SegVec` segments come from one page
   backend, m2-19, which already plans 2 MiB-aligned anonymous maps); choose interleave
   for random-access state and blocked (owner-socket) for partitioned scans; tell users to
   disable automatic NUMA balancing for long runs, or set `MPOL` explicitly so it does not
   migrate. Where: m9-13 and m2-19. Cost: tens of lines in the page backend, `unsafe`
   (mbind/madvise). Licence: n/a. Test: PageRank on a ≥ 1 B-node synthetic graph with
   interleave vs blocked vs default, 2 MB vs 4 KB, on a rented 2-socket machine.
2. *Ids: a signed 32-bit id limit already excludes wdc12 for two reference codes.* Our u32
   allows 4.29 B, which covers wdc12 (3.56 B), but our 2^27-node state limit (#169) does
   not. Where: #169 first, then m9-07.
3. *Use real web crawls, not only RMAT, for m9-07 and m9-13 acceptance*; RMAT is fine for
   the > 2^32 id test only.

**Safe claims and do-not-claim.** Safe: "on a 2-socket Optane machine, 2 MB pages cut TLB
misses of BFS by 1.9–11.2× on three web crawls (Gill et al. 2020, §4.3)"; "GAP and GraphIt
could not load wdc12 because of signed 32-bit ids (§6.1)". Do not claim: these gains for
DRAM-only machines without measuring; any time of ours against theirs.

**Citation leads.** D-Galois/Gluon; Peng et al. (Optane graph analytics, synthetic only);
Malicevic et al. (NVM emulation); Sage (dhulipala-2020-sage); Izraelevitz et al. Optane
characterization.

**Decision proposed.** adopt (the three runtime guidelines as m9-13 design inputs, to be
re-measured on DRAM servers).
