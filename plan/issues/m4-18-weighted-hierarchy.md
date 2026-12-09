---
title: Weighted hierarchies in the graph file
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P1, risk:medium, size:S
---
**Goal.** A community result computed with a weight column is stored, read back and verified like an unweighted one: the same table and modularity bit for bit, with its weight column and scale in its key and provenance.

**Context.** Leiden reads real weights as fixed-point integers ({{#m4-02-weights-resolution}}), but `hierarchy::store` refuses a weighted result: the stored volumes and quotient weights would be in units of `2^-s`, the key does not name the weight column, and `verify --deep` checks the conservation against the unweighted graph only. So `everygraph map` and `g.communities(weight=…)` cannot keep a weighted result today.

**Design.** Production practice: fixed-point weights with the scale stored beside the data (Parquet's decimal type; the i64 sums of {{#m4-02-weights-resolution}}), so that a reader rebuilds the same integers.
- The key of a weighted hierarchy names its weight column and its direction (`use_direction`), in the key form of the result model ({{#f1-02-result-model}}); the result records `weight_scale` in its provenance (`docs/research/sota-numerics.md`, challenge 8).
- The quotient graph's events are its integer weights at that scale, as today for unweighted graphs; a reader converts volumes and internal weights with `2^-s` (`docs/spec/eg-communities.md` gains the rule).
- `hierarchy::check` and `verify --deep` read the weight column and rebuild the same integers, so conservation is checked bit for bit.
- Directed weights: the skews per community are stored, or the Leicht–Newman value is recomputed from the graph; decided by the stored size against one pass over the graph, recorded in the pull request.

**Decisions.** `docs/spec/eg-communities.md` gains the weighted key and the scale rule (the `eg-format` lock by that path); it stays unfrozen until the `.eg` freeze. ADR 0016 is not changed.

**Lane.** Community, block 3 (`docs/ROADMAP.md`, "F3's and F4's lanes"), with {{#f3-04-level-strength}}: `everygraph-community`, the `eg-format` lock by the path `docs/spec/eg-communities.md`.

**Acceptance criteria**
- [ ] A weighted hierarchy, stored and read back, gives the table and the modularity of the run, bit for bit, on the oracle's weighted graphs with loops, directed ones included
- [ ] `verify --deep` refuses a file whose quotient weights were changed by one unit (a seeded change)
- [ ] The key names the weight column and the direction, and two results of one graph with different weight columns are two keys (test)
- [ ] The map tree of a weighted result is stored and verified the same way ({{#m4-07-map-hierarchy}}'s tree on a weighted oracle graph)
- [ ] The same bytes at 1, 4 and 16 threads

**Depends on** {{#m4-02-weights-resolution}}, {{#m4-06-hierarchy-artifact}}, {{#f1-02-result-model}}
