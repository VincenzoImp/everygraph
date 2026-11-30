---
id: petsios-2017-slowfuzz
title: "SlowFuzz: Automated Domain-Independent Detection of Algorithmic Complexity Vulnerabilities"
authors: Theofilos Petsios, Jason Zhao, Angelos D. Keromytis, Suman Jana
year: 2017
venue: CCS 2017
doi: 10.1145/3133956.3134073
arxiv: 1708.08437
record: crossref:10.1145/3133956.3134073
fulltext: https://arxiv.org/abs/1708.08437 (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2017-petsios-slowfuzz.pdf sha256:43a9e97732155ccf8ba97bf3b7d99f443504daec61de713da229120711e1e622
read: full
read_parts: [abstract, §1–2 (problem, threat model, motivating example), §3 (fitness, mutation priority), §4 (implementation on libFuzzer: SanitizerCoverage 8-bit edge counters), §5.1–5.6 (Table 1, bzip2, regexes, hash tables, Fig. 10), §6–8; related work skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Evolutionary fuzzing that keeps inputs which raise the
executed-instruction count (libFuzzer, SanitizerCoverage 8-bit edge counters), to find
algorithmic-complexity bugs without domain knowledge.

**How it works.** Fitness = edge-count total; mutation operators and offsets chosen by
past success (ε = 0.5). Inputs of fixed size; one core.

**Results, with their conditions.** Table 1: bzip2 decompression about 300× slowdown;
insertion sort 41.59×; PCRE regexes with super-linear matching; PHP hash collisions. In
bzip2 a two-byte change made `BZ2_bzDecompress` be called 4845 times instead of once,
at the same input size (§5.5). §5.6, Fig. 10 (OpenBSD qsort, 64-byte inputs, 1 M
generations, 100 runs): coverage-only guidance reached 23.41% slowdown; **CPU-clock-time
fitness degraded from noise and never passed 23%**; edge counters reached 3.3×.

**Limits.** Small fixed-size inputs; bucketed counters are coarse (the authors' own
note); time measured with perf over 10 iterations only for the figure.

**Takeaways for Everygraph.** Decompressors have cost amplification per input byte, not
only memory amplification: bound work per decoded byte and per compressed byte in the
text reader (see fifield-2019-zipbomb, takeaway 2). Any hang or slowness oracle in tests
must be a deterministic count, never wall time (Fig. 10). Cheapest test: in the text fuzz
target, assert decoded bytes ≤ a stated ratio × compressed bytes, or else that the reader
reports progress in decoded bytes so a budget can stop it.

**Safe claims and do-not-claim.** Safe: "wall-clock fitness stalled at 23% where
instruction counts reached 3.3× (SlowFuzz Fig. 10)". Do not generalize 300× to other
decompressors.

**Citation leads.** PerfFuzz; Singularity; HotFuzz; Crosby & Wallach 2003 (hash DoS).

**Decision proposed.** adopt the "counts, not time" rule; no tool adoption.

**Round 2 (2026-11-30), full read.** §2.1: SlowFuzz maximizes "the number of executed
instructions or CPU usage", and its experiments count instructions with perf; §4: built
in 550 lines on libFuzzer, using SanitizerCoverage edge counters as a cheap resource
proxy. It confirms the card: resource-guided fuzzing needs a deterministic resource
count; nothing read changes T5.
