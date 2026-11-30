---
id: mokhov-2018-buildsystems
title: "Build systems à la carte"
authors: Andrey Mokhov, Neil Mitchell, Simon Peyton Jones
year: 2018
venue: Proc. ACM Program. Lang. 2 (ICFP), article 79, 2018
doi: 10.1145/3236774
record: crossref:10.1145/3236774
fulltext: https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems-final.pdf
local: /home/tux/graphlab/papers/r8-scale/2018-mokhov-buildsystems.pdf sha256:d6c175a48cc908ca3f185e1fb4620e3278c5655218ac687d83dfa7f405624ede
read: partial
read_parts: [§1–2 (Make, Excel, Shake, Bazel; minimality; early cutoff; cloud builds), §4 traces (verifying, constructive, deep constructive) skimmed, §6 engineering aspects skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** A model of build systems as a scheduler plus a rebuilder, and the
correctness properties that let a build resume and reuse results: minimality (each task at
most once) and correctness (the result equals a from-scratch build).

**How it works.** Rebuilders keep traces: *verifying traces* (hashes of a task's inputs and
output, to decide whether to rerun), *constructive traces* (also store the output, so a
result can be fetched instead of rebuilt — cloud builds), *deep constructive traces* (key
on the final inputs only). *Early cutoff*: when a rebuilt task's output hash is unchanged,
its dependants are not rebuilt (§2.3). Determinism of tasks is the precondition for
sharing outputs.

**Limits.** A model of build tools, not of long numeric computations.

**Takeaways for Everygraph.** Our phases are build tasks: inputs (graph identity, options,
version), output (a section in the `.eg` file). Today the file already keys results by
graph identity and a cache key (m2-12, closed) — a constructive trace. m9-18 extends that
inside a phase: each subtree of the hierarchy and each tile range is a task with a
verifying trace (hash of its inputs and the code version) and a stored output. Early
cutoff gives a free optimization: if a re-run level of the hierarchy hashes equal, the
tiles below it are reused. Because D14 makes every task deterministic, constructive traces
are safe. Where: m9-18 and m2-13 design. Test: interrupt a tile build at random points,
resume, compare file hashes (m9-18's acceptance).

**Safe claims and do-not-claim.** Safe: the definitions of minimality, early cutoff and
trace kinds. Do not claim the paper studies resumable computations.

**Citation leads.** Shake (Mitchell 2012), Bazel remote cache, Nix; Salsa/Adapton
(incremental computation).

**Decision proposed.** adopt (vocabulary and design for m9-18 and m2-13).
