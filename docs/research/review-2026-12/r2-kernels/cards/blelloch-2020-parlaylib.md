---
id: blelloch-2020-parlaylib
title: ParlayLib – A Toolkit for Parallel Algorithms on Shared-Memory Multicore Machines
authors: Guy E. Blelloch, Daniel Anderson, Laxman Dhulipala
year: 2020
venue: SPAA 2020 (brief announcement)
doi: 10.1145/3350755.3400254
record: openalex:W3041215255
local: /home/tux/graphlab/papers/kernels/2020-blelloch-parlaylib.pdf sha256:9787fcd74561c0618115df0c7fe42f4b773bc4fb36f1bc18377c4bac65f10915
code: https://github.com/cmuparlay/parlaylib @ 5101769 (MIT), cloned to scratch/competitors/parlaylib
read: full
read_parts: [paper; sequence_ops.h:197, random.h:56, collect_reduce.h:53] (delegated to a helper)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Sequences, delayed sequences, primitives with bounds, work stealing, automatic granularity by a ≥ 1 µs time probe.

**Results, with their conditions.** 72-core machine: 1.43× over ParallelSTL on average.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Determinism by code: reduce blocks = max(1024, 4√n), a function of n only (bit-stable across threads); counter-based RNG per index; collect_reduce blocks depend on the worker count (not stable); granularity by timing. Audit rule for us: hash every float result at 1, 2, 7 and 16 threads (the determinism crate does this for kernels; extend it to the planner and community).

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** adopt the patterns (n-only blocking, counter RNG); experiment: extend the thread-count hash test.
