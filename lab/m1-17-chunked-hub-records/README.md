# m1-17: chunked hub records, decided before the `.eg` freeze (#174)

**Question.** Should a long adjacency list be stored as chunks with restart points in
its record (Ligra+, GBBS), so that one hub list decodes on several threads and an
intersection skips chunks? The decision goes into `docs/spec/eg-adjacency.md` § 4
before the format freezes (#273, `plan/issues/m2-36-format-freeze.md`).

**Answer: no-go for version 1.** A list stays one record, decoded from its start.

1. **Counts on `main`** (prefix decode merged, PR #291). The decode surplus of
   compressed BFS from the node of largest degree fell from 8.5–20.6× (#266) to
   1.47–1.87× on orkut, twitter-sym and Friendster. None of it is whole-block decode now
   (decoded = handed on every run). All of it is list tails: the pieces of prefix
   decode overshoot the entry a body needs. Long lists decoded serially are a small
   part: the span model gives 1.00–1.08× for chunks of 1,024 in BFS and WCC on every
   graph but the small rmat-20-a570 (1.24×). Only k-core on the hub-heavy graphs
   (twitter-sym, sk-2005) is dominated, in the model, by serial hub decode. So the
   issue's step 3 ran.
2. **Timed A/B** (interleaved, exploratory, a loaded machine). Chunked records gave no
   gain on any whole-graph kernel: BFS, 3-hop, k-core, `PageRank` and the forward lists
   of triangle counting are within the noise on twitter-sym, sk-2005 and Friendster, at
   16 and 1 threads, and chunks of 256 are slower on twitter-sym (`PageRank` 1.41×,
   forward lists 1.35×). The model's k-core gain does not appear: decode is a small part
   of k-core's time.
3. **Where chunks gain**, one query reads one hub (twitter-sym, sk-2005): reading a
   hub's whole list at 16 threads takes 0.42–0.54× the time (its chunks decode in
   parallel), and common neighbours of a hub and a small node 0.001–0.003× with chunks of
   1,024 (a few chunks instead of the whole list). Hub lists held raw beside the store
   need no format change and give 0.28–0.29× and 0.001–0.005× (0.0047 against 0.0035
   with chunks for common neighbours on twitter-sym), at a memory cost: 4.0 GB on
   twitter-sym and 5.5 GB on sk-2005, against 1.6 and 1.7 GB of compressed hub records.
   Where that memory fits, residency (r5 T5) covers the case.
4. **Cost.** Restart offsets cost 0.011 bits per entry at 1,024 entries per chunk
   (0.055–0.069 at 256; 32 bits per extra chunk), so size is not the reason.
5. **The case left open:** an intersection against a hub that is not held raw (out of
   core, the browser tier). A later block codec value can carry a chunk directory:
   version-1 readers refuse an unknown codec value, so it needs no new version
   (`eg-adjacency.md` § 4, § 6), and a list above 65,536 entries already has a block of
   its own.

All numbers here are **exploratory**: counts of work, and time ratios between arms
interleaved in one process, on a shared machine (load average 4–74 during the runs).

## Conditions

- Product kernels at `main` b84efff3. Counts: the kernels crate built with the feature
  `frontier-counters` (`ch run`); times: built without it (`ch ab`). Release build,
  LTO, 16 threads unless said.
- Graphs, all undirected, compressed with the product codec: `com-orkut`, `com-friendster`,
  `roadnet-ca`, `europe-osm`, `kron-25`, `rmat-20-a570` from their `.eg` files
  (`datasets/README.md`); twitter-sym and sk-2005 (symmetrized) encoded by `ch encode`
  from the `glab-csr-v0` directories. Four families: social, web, road, Kronecker.
- Memory: every run under `systemd-run --user --scope -p MemoryMax=16G -p MemorySwapMax=0`.
- BFS from the node of largest degree (`bfs-hub`, as #266) and from a fixed other node
  (`bfs-rand`). WCC with default options. k-core as in the product. PageRank: strength
  and 5 iterations, `tol = 0`.

## Step 1: the decode surplus on `main`, by cause

`ch run` wraps the compressed source in a counting source (`src/main.rs`, `Count`). It
sees every list, prefix and part handed out. Pieces of one list that one task reads in a
row (a prefix, then later parts, each needing the entry before it) form a **chain**:
work one task must do in order. Tasks are put into the kernel's steps by the entries
handed out so far, which the product counters record at each step; for k-core, into its
frontier calls. Per step the wrapper's entries equal the product's handed entries
exactly, and per k-core call they equal the call's entries (checked by `summarize.py`).

Three causes:

- **whole-block decode**: decoded / handed, entries decoded but never handed to a body;
- **list tails**: handed / examined, entries handed after the last one the body needs;
- **long lists decoded serially**: the span model below.

**Span model** at P = 16, in entries, summed over steps (an estimate, not a
measurement: it weighs a decoded entry and an entry of the body alike, and ignores the
cost per call, memory bandwidth and contention):

- now: max(D / P, largest task), D the entries decoded in the step;
- tight: max(X / P, largest task), X the entries examined;
- lists: max(D / P, longest chain): tasks cut by entries, each list still decoded by one
  task (a driver change, no format change);
- chunked(C): max(D / P, longest chain cut at C): what restart points allow.

So now / tight is the cost of tails, and lists / chunked(1,024) the cost of serial
decode that only restart points remove.

| graph | kernel | decoded | handed | examined | decoded / examined | decoded / handed | handed / examined | decoded in chains > 1,024 | longest chain | span now (M) | tight | lists | chunked 256 / 1,024 / 4,096 | now / tight | lists / chunked 1,024 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| rmat-20-a570 | bfs-hub | 4,088,759 | 4,088,759 | 835,237 | 4.90 | 1.00 | 4.90 | 1.6% | 64,893 | 0.32 | 0.11 | 0.32 | 0.26 / 0.26 / 0.26 | 2.80 | 1.24 |
| rmat-20-a570 | bfs-rand | 4,634,774 | 4,634,774 | 1,049,157 | 4.42 | 1.00 | 4.42 | 0.6% | 27,408 | 0.32 | 0.09 | 0.32 | 0.29 / 0.29 / 0.29 | 3.41 | 1.09 |
| rmat-20-a570 | wcc | 4,929,007 | 4,929,007 | 3,043,461 | 1.62 | 1.00 | 1.62 | 0.0% | 43 | 0.31 | 0.19 | 0.31 | 0.31 / 0.31 / 0.31 | 1.62 | 1.00 |
| rmat-20-a570 | kcore | 64,009,283 | | | | | | 43.6% | 64,893 | 8.66 | | 8.66 | 8.06 / 8.06 / 8.09 | | 1.07 |
| rmat-20-a570 | pr | 188,407,020 | | | | | | 42.5% | 64,893 | 11.78 | | 11.78 | 11.78 / 11.78 / 11.78 | | 1.00 |
| roadnet-ca | bfs-hub | 5,520,776 | 5,520,776 | 5,520,776 | 1.00 | 1.00 | 1.00 | 0.0% | 12 | 0.56 | 0.56 | 0.35 | 0.35 / 0.35 / 0.35 | 1.00 | 1.00 |
| roadnet-ca | bfs-rand | 5,520,776 | 5,520,776 | 5,520,776 | 1.00 | 1.00 | 1.00 | 0.0% | 12 | 0.60 | 0.60 | 0.35 | 0.35 / 0.35 / 0.35 | 1.00 | 1.00 |
| roadnet-ca | wcc | 5,533,214 | 5,533,214 | 5,533,214 | 1.00 | 1.00 | 1.00 | 0.0% | 12 | 0.35 | 0.35 | 0.35 | 0.35 / 0.35 / 0.35 | 1.00 | 1.00 |
| roadnet-ca | kcore | 11,066,428 | | | | | | 0.0% | 12 | 0.69 | | 0.69 | 0.69 / 0.69 / 0.69 | | 1.00 |
| roadnet-ca | pr | 33,199,284 | | | | | | 0.0% | 12 | 2.07 | | 2.07 | 2.07 / 2.07 / 2.07 | | 1.00 |
| europe-osm | bfs-hub | 108,109,585 | 108,109,585 | 108,109,570 | 1.00 | 1.00 | 1.00 | 0.0% | 13 | 11.25 | 11.25 | 6.76 | 6.76 / 6.76 / 6.76 | 1.00 | 1.00 |
| europe-osm | bfs-rand | 108,109,585 | 108,109,585 | 108,109,570 | 1.00 | 1.00 | 1.00 | 0.0% | 13 | 9.60 | 9.60 | 6.76 | 6.76 / 6.76 / 6.76 | 1.00 | 1.00 |
| europe-osm | wcc | 108,109,320 | 108,109,320 | 108,109,320 | 1.00 | 1.00 | 1.00 | 0.0% | 13 | 6.76 | 6.76 | 6.76 | 6.76 / 6.76 / 6.76 | 1.00 | 1.00 |
| europe-osm | kcore | 216,218,640 | | | | | | 0.0% | 13 | 13.72 | | 13.72 | 13.72 / 13.72 / 13.72 | | 1.00 |
| europe-osm | pr | 648,655,920 | | | | | | 0.0% | 13 | 40.54 | | 40.54 | 40.54 / 40.54 / 40.54 | | 1.00 |
| orkut | bfs-hub | 86,133,484 | 86,133,484 | 58,439,862 | 1.47 | 1.00 | 1.47 | 3.3% | 33,313 | 5.41 | 3.68 | 5.41 | 5.38 / 5.38 / 5.39 | 1.47 | 1.01 |
| orkut | bfs-rand | 83,615,582 | 83,615,582 | 48,007,868 | 1.74 | 1.00 | 1.74 | 0.5% | 25,200 | 5.23 | 3.00 | 5.23 | 5.23 / 5.23 / 5.23 | 1.74 | 1.00 |
| orkut | wcc | 44,130,632 | 44,130,632 | 25,114,976 | 1.76 | 1.00 | 1.76 | 0.0% | 16 | 2.76 | 1.57 | 2.76 | 2.76 / 2.76 / 2.76 | 1.76 | 1.00 |
| orkut | kcore | 469,267,331 | | | | | | 4.0% | 33,313 | 61.07 | | 61.07 | 60.66 / 60.66 / 60.69 | | 1.01 |
| orkut | pr | 1,406,220,996 | | | | | | 3.9% | 33,313 | 87.89 | | 87.89 | 87.89 / 87.89 / 87.89 | | 1.00 |
| kron-25 | bfs-hub | 177,304,708 | 177,304,708 | 50,154,329 | 3.54 | 1.00 | 3.54 | 7.8% | 47,591 | 11.13 | 3.18 | 11.13 | 11.08 / 11.08 / 11.08 | 3.50 | 1.00 |
| kron-25 | bfs-rand | 187,037,572 | 187,037,572 | 48,388,143 | 3.87 | 1.00 | 3.87 | 6.0% | 47,591 | 11.72 | 3.05 | 11.69 | 11.69 / 11.69 / 11.69 | 3.84 | 1.00 |
| kron-25 | wcc | 275,366,740 | 275,366,740 | 165,513,780 | 1.66 | 1.00 | 1.66 | 0.0% | 74 | 17.21 | 10.34 | 17.21 | 17.21 / 17.21 / 17.21 | 1.66 | 1.00 |
| kron-25 | kcore | 2,147,966,515 | | | | | | 11.9% | 47,591 | 135.59 | | 135.59 | 135.25 / 135.25 / 135.27 | | 1.00 |
| kron-25 | pr | 6,441,701,676 | | | | | | 11.9% | 47,591 | 402.61 | | 402.61 | 402.61 / 402.61 / 402.61 | | 1.00 |
| twitter-sym | bfs-hub | 589,569,973 | 589,569,973 | 317,497,148 | 1.86 | 1.00 | 1.86 | 0.5% | 2,997,487 | 39.66 | 22.65 | 39.66 | 36.85 / 36.85 / 36.85 | 1.75 | 1.08 |
| twitter-sym | bfs-rand | 349,586,351 | 349,586,351 | 171,095,127 | 2.04 | 1.00 | 2.04 | 16.3% | 1,885,832 | 22.48 | 11.32 | 22.48 | 21.85 / 21.85 / 21.85 | 1.99 | 1.03 |
| twitter-sym | wcc | 435,427,260 | 435,427,260 | 258,413,554 | 1.69 | 1.00 | 1.69 | 0.0% | 1,512 | 27.22 | 16.15 | 27.21 | 27.21 / 27.21 / 27.21 | 1.68 | 1.00 |
| twitter-sym | kcore | 8,335,279,489 | | | | | | 66.3% | 2,997,487 | 1578.14 | | 1533.95 | 558.17 / 558.17 / 559.41 | | 2.75 |
| twitter-sym | pr | 14,430,156,552 | | | | | | 41.6% | 2,997,487 | 1167.02 | | 901.88 | 901.88 / 901.88 / 901.88 | | 1.00 |
| sk-2005-sym | bfs-hub | 3,787,211,225 | 3,787,211,225 | 3,332,454,183 | 1.14 | 1.00 | 1.14 | 29.1% | 8,563,816 | 244.74 | 216.32 | 244.73 | 236.70 / 236.70 / 236.70 | 1.13 | 1.03 |
| sk-2005-sym | bfs-rand | 744,333,444 | 744,333,444 | 605,104,200 | 1.23 | 1.00 | 1.23 | 34.1% | 8,563,816 | 46.87 | 38.16 | 46.86 | 46.52 / 46.52 / 46.52 | 1.23 | 1.01 |
| sk-2005-sym | wcc | 630,191,520 | 630,191,520 | 372,603,311 | 1.69 | 1.00 | 1.69 | 0.2% | 80,671 | 39.39 | 23.29 | 39.39 | 39.39 / 39.39 / 39.39 | 1.69 | 1.00 |
| sk-2005-sym | kcore | 10,638,067,440 | | | | | | 57.8% | 8,563,816 | 1082.09 | | 1082.09 | 781.72 / 781.72 / 781.81 | | 1.38 |
| sk-2005-sym | pr | 21,720,759,960 | | | | | | 38.0% | 8,563,816 | 1357.55 | | 1357.55 | 1357.55 / 1357.55 / 1357.55 | | 1.00 |
| friendster | bfs-hub | 987,661,754 | 987,661,754 | 526,761,026 | 1.87 | 1.00 | 1.87 | 0.2% | 5,214 | 61.73 | 32.93 | 61.73 | 61.73 / 61.73 / 61.73 | 1.87 | 1.00 |
| friendster | bfs-rand | 1,012,836,353 | 1,012,836,353 | 564,557,805 | 1.79 | 1.00 | 1.79 | 1.0% | 3,430 | 63.33 | 35.31 | 63.30 | 63.30 / 63.30 / 63.30 | 1.79 | 1.00 |
| friendster | wcc | 593,760,904 | 593,760,904 | 355,638,905 | 1.67 | 1.00 | 1.67 | 0.0% | 51 | 37.11 | 22.23 | 37.11 | 37.11 / 37.11 / 37.11 | 1.67 | 1.00 |
| friendster | kcore | 7,224,268,540 | | | | | | 9.3% | 5,214 | 487.29 | | 487.29 | 487.29 / 487.29 / 487.29 | | 1.00 |
| friendster | pr | 21,672,805,620 | | | | | | 9.3% | 5,214 | 1354.55 | | 1354.55 | 1354.55 / 1354.55 / 1354.55 | | 1.00 |

Against #266 (same kernels, `main` 50c15cd, before prefix decode): BFS decoded /
examined was 8.47 (orkut), 16.25 (twitter-sym) and 20.60 (Friendster); WCC 1.95, 1.98
and 2.75 (both steps). WCC now draws its sampled neighbour from the first piece of a
list (16 entries), so its examined entries are fewer than in #266.

What the counts say:

- **Whole-block decode is gone** (1.00 everywhere): `decode_prefixes` reads only the
  records of nodes that pass the filter.
- **Tails are the surplus left**: 1.47–2.04× for BFS on the social graphs (from either
  node), 1.14–1.23× on sk-2005, 3.5–4.9× on the Kronecker graphs, 1.6–1.8× for WCC.
  They come from the piece sizes of `Plan::scan_until`: the first piece is 16 entries
  (`PREFIX`), then each piece is 4× the last (`GROWTH`). In the main bottom-up step of
  BFS on rmat-20-a570 a list is examined for 1.3 entries on average and decoded for 6.8.
  Road graphs have no tails (degree ≤ 13).
- **Long lists decoded serially** cost 1.00–1.08× of span in BFS and WCC (1.09–1.24× on
  the small rmat-20-a570, whose first step is one list of 64,893 entries): the largest is
  twitter-sym's BFS from the hub, whose first step decodes the 3.0 M-entry hub in one
  task. **k-core** is the exception in the model: lists / chunked(1,024) is 2.75× on
  twitter-sym and 1.38× on sk-2005 (1.00–1.07× elsewhere). Its exact counts decode each
  sampled hub in one task (on twitter-sym 1,173 calls decode 3.5 G entries, 1.47× the
  graph), and a sub-round copies a long list out of one task before its parts run. The
  timed A/B below does not confirm it.
- WCC's counts vary by a few hundred entries between runs: its union–find races, and
  the sampling then reads other lists. BFS and k-core counts repeat exactly.
- **PageRank's** largest task on twitter-sym holds 194.5 M entries (a block of nodes
  with many hubs) against 150 M per thread: a task-cutting effect of the driver, which
  cutting tasks by entries removes without a format change (lists = chunked).

Sizes and the arithmetic cost of restart offsets (counts, from the index):

| graph | nodes | entries | largest degree | entries in lists > 256 / 1,024 / 4,096 / 65,536 | chunk offsets, bits per entry (32 bits per extra chunk), C = 256 / 1,024 / 4,096 | bits per entry now |
|---|---|---|---|---|---|---|
| rmat-20-a570 | 645,696 | 31,401,170 | 64,893 | 63.6% / 42.5% / 8.4% / 0.0% | 0.067 / 0.011 / 0.001 | 16.22 |
| roadnet-ca | 1,965,206 | 5,533,214 | 12 | 0.0% / 0.0% / 0.0% / 0.0% | 0.000 / 0.000 / 0.000 | 15.57 |
| europe-osm | 50,912,018 | 108,109,320 | 13 | 0.0% / 0.0% / 0.0% / 0.0% | 0.000 / 0.000 / 0.000 | 18.05 |
| orkut | 3,072,441 | 234,370,166 | 33,313 | 26.5% / 3.9% / 1.3% / 0.0% | 0.027 / 0.001 / 0.000 | 16.64 |
| kron-25 | 29,480,377 | 1,073,616,946 | 47,591 | 38.4% / 11.9% / 1.6% / 0.0% | 0.039 / 0.003 / 0.000 | 23.61 |
| twitter-sym | 41,652,230 | 2,405,026,092 | 2,997,487 | 60.8% / 41.6% / 21.8% / 11.2% | 0.069 / 0.011 / 0.002 | 16.09 |
| sk-2005-sym | 50,636,154 | 3,620,126,660 | 8,563,816 | 46.1% / 38.0% / 32.9% / 12.0% | 0.055 / 0.011 / 0.002 | 11.09 |
| friendster | 65,608,366 | 3,612,134,270 | 5,214 | 44.9% / 9.3% / 0.0% / 0.0% | 0.045 / 0.002 / 0.000 | 23.17 |

## Step 3: chunked records against resident hub lists, timed

`ch ab` (`src/arms.rs`) runs product kernels on three arms of one source, interleaved in
one process, the order of arms rotated each round:

- **base**: the compressed adjacency as it is.
- **chunked-C**: every list above C entries also stored as chunks of C entries, each a
  record that decodes without the chunks before it (each hub's chunks are a small
  adjacency of their own, written and read by the product codec, so decode speed is the
  product's). A whole hub list decodes its chunks in parallel (at least 4 chunks); a
  prefix or a part decodes only the chunks it meets. For common neighbours, the chunk
  heads (first entry of each chunk) locate the one chunk to decode.
- **resident-T**: every list above T entries held raw beside the store (r5 T5).

Kernels: `bfs-hub`, `bfs-rand`, `hop3` (BFS to 3 hops), `kcore`, `pr`, `forward` (the
forward lists of triangle counting, built and counted: the storage arm changes only
that scan; the intersections run on the built lists), `common` (common neighbours of
each of the 32 largest hubs with 256 fixed nodes: 8,192 point queries) and `hubs` (the
64 largest lists read one after the other through one reader: the latency of a point
query on a hub). The result hash of every kernel is equal across arms in every run.

Each cell: time of the arm over time of base **in the same round**, the median over
rounds (5 at 16 threads, 3 at 1 thread), and the smallest and largest in brackets. Base's
median time is for scale only (a loaded machine). Each graph ran in one process per
thread count; twitter-sym in two (chunks of 1,024 with raw lists above 1,024; chunks of
256 and 4,096 with raw lists above 4,096), each with its own base. At one thread,
`PageRank` and k-core were left out (minutes per run).

What each arm holds beside the compressed adjacency (MB; a chunked arm's extra bytes
are its chunk records, to compare with the hub records they repeat):

| graph | arm | hubs | hub entries | hub records (MB) | arm's extra bytes (MB) | chunk heads (MB) |
|---|---|---|---|---|---|---|
| twitter-sym | chunked-1024 | 292,028 | 999,748,799 | 1,593.6 | 1,595.6 | 4.60 |
| twitter-sym | resident-1024 | 292,028 | 999,748,799 | 1,593.6 | 3,999.0 | 0.00 |
| twitter-sym | chunked-256 | 1,250,645 | 1,461,456,293 | 2,541.7 | 2,553.5 | 25.72 |
| twitter-sym | chunked-4096 | 27,186 | 524,858,699 | 750.0 | 750.3 | 0.58 |
| twitter-sym | resident-4096 | 27,186 | 524,858,699 | 750.0 | 2,099.4 | 0.00 |
| sk-2005-sym | chunked-1024 | 160,832 | 1,373,892,810 | 1,722.7 | 1,726.4 | 5.72 |
| sk-2005-sym | resident-1024 | 160,832 | 1,373,892,810 | 1,722.7 | 5,495.6 | 0.00 |
| friendster | chunked-1024 | 218,496 | 335,783,137 | 801.9 | 802.2 | 1.88 |
| friendster | resident-1024 | 218,496 | 335,783,137 | 801.9 | 1,343.1 | 0.00 |

| graph | threads | kernel | base (s, median) | chunked-256 | chunked-1024 | chunked-4096 | resident-1024 | resident-4096 | hashes |
|---|---|---|---|---|---|---|---|---|---|
| twitter-sym | 16 | bfs-hub | 0.511 | 1.118 (1.022–1.137) | 0.835 (0.460–1.172) | 1.025 (0.866–1.067) | 1.024 (0.670–1.351) | 0.995 (0.902–1.008) | equal |
| twitter-sym | 16 | bfs-rand | 0.554 | 1.048 (0.993–1.358) | 1.062 (1.001–1.097) | 1.027 (0.574–1.298) | 1.011 (0.977–1.099) | 1.039 (0.630–1.054) | equal |
| twitter-sym | 16 | hop3 | 0.441 | 0.875 (0.505–1.055) | 0.997 (0.838–1.313) | 0.931 (0.591–1.177) | 1.022 (0.805–1.193) | 0.863 (0.660–1.072) | equal |
| twitter-sym | 16 | kcore | 14.993 | 1.047 (0.751–1.202) | 1.057 (0.835–1.429) | 1.004 (0.695–1.047) | 1.071 (0.784–1.275) | 0.930 (0.718–1.032) | equal |
| twitter-sym | 16 | pr | 10.117 | 1.408 (1.240–1.706) | 1.079 (0.938–1.342) | 0.939 (0.879–1.207) | 0.992 (0.909–1.133) | 0.906 (0.860–0.998) | equal |
| twitter-sym | 16 | forward | 2.500 | 1.352 (1.085–1.702) | 1.089 (0.707–1.623) | 1.125 (0.634–1.599) | 0.896 (0.827–1.149) | 1.095 (0.564–1.185) | equal |
| twitter-sym | 16 | common | 1.713 | 0.002 (0.002–0.003) | 0.003 (0.003–0.008) | 0.007 (0.006–0.007) | 0.005 (0.002–0.007) | 0.002 (0.002–0.003) | equal |
| twitter-sym | 16 | hubs | 0.043 | 0.490 (0.433–0.592) | 0.415 (0.399–0.484) | 0.447 (0.382–0.608) | 0.286 (0.267–0.301) | 0.300 (0.256–0.402) | equal |
| twitter-sym | 1 | bfs-rand | 4.573 | 1.122 (1.064–1.288) | 0.917 (0.907–0.983) | 0.986 (0.897–1.109) | 0.866 (0.852–1.075) | 0.997 (0.966–1.087) | equal |
| twitter-sym | 1 | hop3 | 2.402 | 0.977 (0.820–1.120) | 0.967 (0.912–1.064) | 1.005 (0.713–1.068) | 0.994 (0.923–1.025) | 0.985 (0.754–0.990) | equal |
| twitter-sym | 1 | forward | 13.522 | 1.092 (0.923–1.131) | 0.992 (0.325–1.315) | 1.160 (0.839–1.182) | 1.030 (0.616–1.409) | 0.940 (0.800–1.192) | equal |
| twitter-sym | 1 | common | 5.196 | 0.009 (0.009–0.009) | 0.013 (0.013–0.014) | 0.027 (0.026–0.030) | 0.010 (0.010–0.011) | 0.009 (0.009–0.010) | equal |
| twitter-sym | 1 | hubs | 0.046 | 0.931 (0.717–0.955) | 0.690 (0.679–1.130) | 0.770 (0.704–0.775) | 0.383 (0.310–0.430) | 0.299 (0.299–0.329) | equal |
| sk-2005-sym | 16 | bfs-hub | 0.902 |  | 0.965 (0.918–0.992) |  | 0.919 (0.870–0.983) |  | equal |
| sk-2005-sym | 16 | bfs-rand | 0.447 |  | 1.035 (0.892–1.303) |  | 0.925 (0.844–1.082) |  | equal |
| sk-2005-sym | 16 | hop3 | 0.141 |  | 0.904 (0.758–1.141) |  | 0.796 (0.724–1.179) |  | equal |
| sk-2005-sym | 16 | kcore | 6.836 |  | 0.976 (0.686–1.156) |  | 0.844 (0.605–0.924) |  | equal |
| sk-2005-sym | 16 | pr | 1.822 |  | 1.007 (0.868–1.135) |  | 0.965 (0.721–1.100) |  | equal |
| sk-2005-sym | 16 | forward | 0.309 |  | 1.046 (0.949–1.110) |  | 0.913 (0.763–1.019) |  | equal |
| sk-2005-sym | 16 | common | 1.315 |  | 0.001 (0.001–0.001) |  | 0.001 (0.001–0.001) |  | equal |
| sk-2005-sym | 16 | hubs | 0.032 |  | 0.535 (0.414–0.705) |  | 0.281 (0.263–0.289) |  | equal |
| sk-2005-sym | 1 | bfs-rand | 2.874 |  | 0.977 (0.917–0.987) |  | 0.959 (0.883–0.964) |  | equal |
| sk-2005-sym | 1 | hop3 | 0.256 |  | 1.025 (1.016–1.027) |  | 0.945 (0.942–0.954) |  | equal |
| sk-2005-sym | 1 | forward | 4.112 |  | 0.986 (0.918–1.014) |  | 0.890 (0.841–0.910) |  | equal |
| sk-2005-sym | 1 | common | 3.129 |  | 0.004 (0.004–0.004) |  | 0.002 (0.002–0.002) |  | equal |
| sk-2005-sym | 1 | hubs | 0.033 |  | 0.769 (0.768–0.883) |  | 0.276 (0.270–0.280) |  | equal |
| friendster | 16 | bfs-hub | 0.854 |  | 1.001 (0.823–1.239) |  | 1.007 (0.827–1.237) |  | equal |
| friendster | 16 | bfs-rand | 0.801 |  | 1.002 (0.878–1.045) |  | 1.001 (0.885–1.030) |  | equal |
| friendster | 16 | hop3 | 0.069 |  | 0.997 (0.939–1.029) |  | 0.999 (0.919–1.017) |  | equal |
| friendster | 16 | kcore | 13.538 |  | 1.027 (0.953–1.392) |  | 1.040 (0.936–1.435) |  | equal |
| friendster | 16 | pr | 32.082 |  | 0.812 (0.716–1.123) |  | 0.960 (0.581–1.277) |  | equal |
| friendster | 16 | forward | 5.193 |  | 1.001 (0.984–1.916) |  | 1.078 (0.968–2.125) |  | equal |
| friendster | 16 | common | 0.002 |  | 0.714 (0.417–0.765) |  | 0.261 (0.222–0.412) |  | equal |
| friendster | 16 | hubs | 0.001 |  | 1.125 (0.833–1.429) |  | 0.850 (0.667–1.250) |  | equal |
| friendster | 1 | bfs-rand | 13.514 |  | 0.914 (0.841–0.965) |  | 0.893 (0.869–0.942) |  | equal |
| friendster | 1 | hop3 | 0.106 |  | 0.949 (0.887–0.998) |  | 1.029 (0.919–1.104) |  | equal |
| friendster | 1 | forward | 32.951 |  | 1.122 (0.994–1.152) |  | 1.141 (1.039–1.143) |  | equal |
| friendster | 1 | common | 0.014 |  | 0.789 (0.653–0.879) |  | 0.246 (0.205–0.258) |  | equal |
| friendster | 1 | hubs | 0.001 |  | 1.000 (0.350–1.000) |  | 0.833 (0.750–0.833) |  | equal |

What the times say:

- **The noise is large.** Other agents loaded the machine (load average up to 74). At one
  thread a chunk cannot add parallelism and decodes the same entries, yet the rounds of
  the forward lists on twitter-sym at one thread range from 0.33 to 1.32 with chunks and
  from 0.62 to 1.41 with raw lists: that spread is load, not the arm. Read a median
  only where its range stays on one side of 1.
- **Whole-graph kernels: no gain from chunks.** At 16 threads, no chunked cell of BFS,
  3-hop, k-core, `PageRank` or the forward lists has its whole range below 1 except BFS
  from the hub on sk-2005 (0.97×, 0.92–0.99), where raw lists give 0.92×: the skipped
  target check (below) is that large, so it is not a gain of chunks. At one thread,
  where chunks cannot add parallelism, BFS from a fixed node gives 0.91–0.98× with chunks
  and 0.87–0.96× with raw lists: that small gain is the skipped target check (below), not
  restart points. Chunks of 256 are slower on twitter-sym in `PageRank` (1.41×, range
  1.24–1.71) and the forward lists (1.35×, 1.09–1.70): more records per list, each with
  its index lookup. Raw hub lists help k-core on sk-2005 (0.84×, 0.61–0.92) and
  `PageRank` on twitter-sym with T = 4,096 (0.91×, 0.86–1.00); elsewhere they are within
  the noise too.
- **One hub, one query: chunks gain, raw lists gain more.** `hubs` (the 64 largest lists,
  one at a time) takes 0.42× (twitter-sym) and 0.54× (sk-2005) of base at 16 threads with
  chunks of 1,024, and 0.28–0.29× with the lists raw. `common` takes 0.003× and 0.001×
  with chunks, 0.005× and 0.001× raw. On Friendster, whose largest list has 5,214
  entries, `hubs` is under 1 ms on every arm and `common` gains 0.71× with chunks, 0.26×
  raw.
- Both lab arms skip the product source's check that every target is below `n` (their
  lists come from checked lists at build), which favours them by the cost of one pass
  over the list. That is why `hubs` gains at one thread too (0.69–0.77× with chunks).
  The no-gain result above holds despite this bias.

## Verdict

- **Step 2 of the issue.** For BFS and components the surplus left is list tails, not
  long lists decoded serially: no-go by the issue's rule. k-core on the hub-heavy graphs
  looked like the exception in the span model, so step 3 ran.
- **Step 3.** In memory, chunked records gave no gain on any whole-graph kernel, and
  every gain they gave on hub queries, hub lists held raw also gave, larger. Raw hub
  lists need no format change; the planner can hold them when the budget allows (r5 T5;
  `plan/issues/rs-02-frontier-residency.md`).
- **So `eg-adjacency.md` § 4 keeps "no list is ever split"** and records these counts.
  The case for chunks that remains, an intersection against a hub that is not held raw,
  is not measured here (no out-of-core run). It can come later as a block codec value,
  which version-1 readers refuse, without breaking the 0.1 promise (`m2-36-format-freeze`
  allows a codec value that 0.1 readers refuse).
- **What would change most, without a format change** (proposals, not built here):
  the piece sizes of prefix decode (the tails are the whole surplus: 1.5–2.0× on social
  graphs, 3.5–4.9× on Kronecker graphs); `common_neighbors` that searches the longer list
  instead of decoding and merging both (the product query decodes both whole lists); and
  full scans whose tasks are cut by entries (`PageRank` on twitter-sym: the largest task
  holds 194.5 M entries against 150 M per thread).

## Not measured, and what failed

- **Out of core and the browser tier:** not run. That is where an intersection against a
  hub that is not held raw would read a few chunks instead of a whole record.
- **Times are from a loaded machine** (load average 4–74). Ranges are wide; only
  medians whose range stays on one side of 1 are read as effects. No official run.
- **Friendster at 16 GB** holds its 10.4 GB store, the arms and the kernel state close to
  the limit, so page reclaim adds noise. Chunks of 256 and lists above 4,096 entries were
  not run on Friendster: the first do not fit beside the store, the second do not exist.
- **The chunked arm is a lab construction.** Each hub's chunks are a small adjacency of
  their own; their first word is coded against the chunk's number, not the list's node
  (0.1–0.5% more data bytes than the hub's record). A whole hub list decodes its chunks
  with nested parallel tasks inside the driver's task. A driver that hands each chunk to
  its own task without decoding the list first (`push_with`'s parts) was not built.
- **The span model overstated k-core:** it weighs a decoded entry like an entry the body
  reads at random, and decode is the cheaper by far. The timed A/B decides.
- **Discarded runs.** Three earlier timed sets were discarded and re-run in full: the
  chunked arm zero-filled and freed its buffer for every hub; the start nodes and
  degrees were computed inside the timed region; and a prefix of a hub decoded its
  whole first chunk for each piece. Each favoured one arm or diluted every ratio.
- `common` is a lab kernel (sorted merge, chunk search or binary search), not the product
  query. SSSP, Leiden, k-core and `PageRank` at one thread were not run.

## Reproduce

```sh
lab/m1-17-chunked-hub-records/run.sh      # counts, about 30 minutes; results/runs.jsonl.gz
lab/m1-17-chunked-hub-records/run-ab.sh   # times, 1–2 hours on a loaded machine; results/ab.jsonl
python3 -I lab/m1-17-chunked-hub-records/summarize.py lab/m1-17-chunked-hub-records/results
```

`run.sh` builds `ch` with the counters, encodes twitter-sym and sk-2005 under
`/home/tux/graphlab/scratch/m1-17/stores`, and runs five kernels on eight graphs.
`run-ab.sh` builds `ch` without the counters and runs the arms. `summarize.py` prints the
tables of this file and writes `results/summary.json`.
