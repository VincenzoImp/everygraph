---
id: mckeeman-1998-differential
title: Differential Testing for Software
authors: William M. McKeeman
year: 1998
venue: Digital Technical Journal 10(1), 100-107
doi: none
record: s2:fc881e8d0432ea8e4dd5fda4979243cac5e4b9e3 (DBLP journals/dtj/McKeeman98; not in Crossref)
fulltext: http://web.archive.org/web/20230306000947/https://www.hpl.hp.com/hpjournal/dtj/vol10num1/vol10num1art9.pdf (archived publisher page, HP Labs DTJ archive; the live URL no longer answers)
local: /home/tux/graphlab/papers/r7-trust/1998-mckeeman-differential.pdf sha256:6654673b0a9930c9dfbe24a9ed25bc2ed237fb982c4b957c5f5c64915ad13694
read: full
read_parts: [all 8 pages, Table 1]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [zhuang-2023-gamera, hua-2023-gdsmith, ba-2024-dqp, rigger-2022-intramorphic]
---
**Problem and contract.** The oracle for random tests of C compilers at DIGITAL: feed the same
generated program to several comparable compilers; a differing output, a crash or a hang is a
candidate bug. Crashes and hangs of the tested compiler count; those of comparison compilers
are discarded.

**How it works.** Seven levels of generated input: random characters, lexemes, syntactically
correct, type-correct, statically conforming, dynamically conforming, "model-conforming" C.
A stochastic grammar with rule probabilities; recursion weighted so expected lengths are finite.
Undefined behaviour is filtered after the fact: a differing test is regenerated with each
operator replaced by a checking function; if a check fires, the test is discarded (level 6).
Level 7 starts from a template that prints every variable, so differences become visible;
floats printed to a few digits to ignore rounding. Results are sorted into crash, loop, abend
and diff directories; each candidate is reduced by 23 transformations (remove a statement,
change a constant to 1, ...) until a fixed point; 500-600-line programs shrink to a few lines,
often using 10,000+ compiler runs.

**Results, with their conditions.** Table 1 lists bugs reproducible by short inputs:
spurious diagnostics, wrong constant folding, crashes on `1E1000`, ignored `++`, a 20-minute
compile for `1 >> INT_MAX`, nested parentheses (10 → spurious diagnostic, 100 → crash,
10,000 → server crash). No counts of bugs or runs.

**Limits.** Experience report; no numbers on yield. Differential testing needs comparable
systems and misses bugs common to all of them; implementation-defined behaviour gives false
alarms. The author also notes the social side: teams with a backlog reject robot-found bugs.

**Takeaways for Everygraph.**
1. *Our references are this.* NetworkX/igraph/scipy references are differential testing; the
   semantics table (`oracle/SEMANTICS.md`) is the "implementation-defined" filter McKeeman
   applied after the fact. Keep the filter explicit: a difference in a convention (loop
   weight, tie-break) is a semantics row, not a tolerance.
2. *Reduce before reporting.* Our proptest shrinking covers generated graphs; failures on
   corpus or fuzz graphs need a reducer too (delete an edge, delete a node, renumber, merge
   components) applied until a fixed point. Where: `everygraph-oracle` (a `reduce` command).
   Cost: ~150 lines. Test: reduce a failing case of each `toy.rs` bug; expect ≤ 10 edges.
3. *Inputs include flags.* "The very first test with generated compiler flags" found a bug:
   generate configurations (threads, chunk size, budget, storage) with the graph, as the
   determinism grid does; sample them per test (groce-2012-swarm).
4. *Size extremes.* The parentheses row is a reminder: generate a few extreme shapes (path of
   10^5 nodes, hub of 2^16) in the nightly tier for recursion and stack depth.

**Safe claims and do-not-claim.** Safe: "differential testing compares comparable systems on
generated inputs; it needs filtering of undefined behaviour and test reduction (McKeeman
1998)". Do not cite it for any effectiveness number; it has none.

**Citation leads.** (from memory, verify) Csmith (Yang et al. PLDI 2011); C-Reduce (Regehr et al. PLDI 2012) for
reduction; Rigger's NoREC/PQS/TLP and DQP (ba-2024-dqp) as the modern database descendants.

**Decision proposed.** adopt (automatic reducer for oracle failures; keep semantics filter
explicit).
