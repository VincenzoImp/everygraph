---
title: Frontier kernels out of core: active-list reads, sparse or dense per level by bytes
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:high, size:M, lab-evidence
---
**Goal.** BFS, SSSP and k-core run when the graph does not fit the budget, on graphs of any diameter, with the same bits as in RAM. Each level reads only the lists of active nodes, by their offsets (sparse) or by a scan of the data part (dense), whichever reads fewer bytes. The pass bound of planner v2 stays as a safety net, not as the regime.

**Context**
- Streamed with full scans, a frontier kernel reads the data part once per level: BFS 3–4 parts on low-diameter graphs, 78 on roadNet-CA and more than 708 on europe-osm (stopped unfinished after 120 s); k-core 12.5 (sk-2005) to 195 (roadNet-CA) (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 3, exploratory). With only a pass bound, 0.1 would refuse BFS, k-core and SSSP on every high-diameter graph that does not fit (ADR 0031, Context).
- Out-of-core graph systems read active lists and choose per level by bytes: FlashGraph (selective reads of active vertices' lists), Graphene (I/O-aware frontier requests), GridGraph (skip blocks with no active node). Seraph (FAST 2024) reads lists on demand through offsets. These are papers; no production engine streams frontier kernels (`docs/research/review-2026-12/coherence.md` § 5).
- Built: on-demand reads of active lists through the Elias–Fano offsets in the compressed stream (PR #254), one compressed source since {{#f0-01-sources}}. The frontier layer and the direction switch for kernels with a unique answer are {{#f0-05-frontier-primitive}}'s; bucketing for k-core and SSSP is there too.
- Review S6 (`docs/research/sota-review-2026-11.md`, from m3-22): choose the direction of each BFS step by the bytes it reads, not by the edges it examines. BFS, SSSP distances and core numbers are unique answers (ADR 0014), so the order of reads and skipped lists cannot change them.
- Which records to keep resident for frontier kernels is open (high-degree picks lost to a page-utility pick in Basc; r1 T11, coherence § 3.4). This issue keeps no resident set for frontiers unless its lab arm shows a gain.
- This scope was the design half of {{#g-02-traversal-past-ram}}, moved here so that 0.1 runs frontier kernels out of core; g-02 keeps the Graphalytics runs.

**Design**
- **Per level, by bytes.** The frontier layer knows the active nodes and, from the offsets index, the bytes of their lists. Sparse: sort the active nodes, coalesce neighbouring lists into reads of at least one aligned block, read them in the plan's read mode. Dense: one scan of the data part, skipping blocks with no active node (GridGraph's active-block skipping). The level takes whichever reads fewer bytes; the choice is a count, not a timer.
- **Kernels.** BFS (levels and parents through {{#f2-04-bfs-parents}}'s rule), SSSP (buckets through the bucketing primitive), k-core (peeling through the bucketing primitive; the SemiCore* passes of {{#f2-03-streamed-kcore}} use the same reads).
- **Counted work.** Each entry declares bytes per level as a bound over the graph statistics, and a pass bound as the safety net: past it the run continues in memory if that fits, else it is refused with the smallest in-memory budget, or the message says the graph has too many levels for a streamed run on this machine ({{#f1-07-planner-v2}}).
- **Node state** stays in memory; only edges are out of core.

**Acceptance criteria**
- [ ] A lab arm on Friendster at 8 GiB from a cold cache and on europe-osm and roadNet-CA: bytes read per level for full scans, sparse only, dense only and the per-level choice; result hashes identical. Counts in the lab README
- [ ] BFS, SSSP and k-core streamed on roadNet-CA (a test) and europe-osm (the matrix) under a budget below the data part complete with active-list reads and give the in-memory hashes; bytes read are recorded against the full-scan count
- [ ] The per-level choice is a run fact (sparse or dense, bytes) and `explain` after a run shows it
- [ ] The safety net: a test with a forced low pass bound continues in memory when it fits, else refuses with the smallest in-memory budget, and a run at that budget gives the in-memory hash
- [ ] The determinism grid gives the in-memory hashes on every source, at 1 and 16 threads and two budgets ({{#m3-11-determinism-ci}})
- [ ] A recorded comparison with GAP's BFS and SSSP in RAM on the same graphs and threads, labelled as out of core against in RAM
- [ ] Tier-2 review (kernels, direct I/O)
- [ ] A streamed k-core peels level-synchronously, without local queues, so its subrounds are the synchronous peel rounds and the run reports them: today streamed k-core reads 110 data parts against 37 rounds on a random graph and 153 against 199 on a grid (PR #890's lane, exploratory)
- [ ] An operation whose passes are open (k-core's peel since PR #890) still counts its known floor (the degrees pass) in `bytes_read`, so the host's `long` check prints the plan block of a 0.5–1 GB streamed k-core; the comments of `choose.rs` and `stage.rs` that read None as "a search" are exact (the review of PR #890)
- [ ] A frontier kernel reads beside little room without thrashing: per round by its bytes, sparse rounds read exact ranges (k-core's local-queue reads included) or advise random access, dense rounds keep read-ahead; paired rounds on an idle host, k-core, BFS and SSSP, four families, 1 and 16 threads. Today k-core on the map at its smallest budget re-reads its lists 91× to 204× (22–37 pages a fault, the kernel's 128 KiB read-around; with no read-around still 10–34×), and k-core's cells on the map were 59 % of the F1 close's cell time (streamed k-core another 29 %); room short of the lists already cuts the re-reads (com-orkut: 37× at 240 MB above the smallest budget against 198× at it); MADV_RANDOM for the whole phase cut refaults 4–10× with times undecided on a loaded host — an idle-host A/B decides it (PR #906 and its review). It takes #851's thrash box and settles DESIGN D11 and ADR 0029's sentence that the planner advises random access over its budget, which no code does today

**Depends on** {{#f0-05-frontier-primitive}}, {{#f1-04-source-seal}}, {{#f1-07-planner-v2}}, {{#f2-04-bfs-parents}}
