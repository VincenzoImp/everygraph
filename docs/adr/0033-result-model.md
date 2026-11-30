# ADR 0033 — The result model

- **Status:** accepted, partly validated
- **Decision:** § 4 in [DESIGN.md](../DESIGN.md#4-decisions), row D29
- **Date:** 2026-11-30

## Context

At 8c2e8cdd a result is one per-node column: `Column` is `U32`, `F64` or `F32`
(`crates/everygraph-kernels/src/run.rs`), one stored column per result, and one `VERSION`
constant covers every operation. It cannot hold a scalar, a table of pairs, a hierarchy
or a top-k list, so each operation that needs one invents its own shape, and an upgrade
of one algorithm changes the cache key of all (r11 § 3.1 fact 9, code read). The `.eg`
results section (`docs/spec/eg-container.md` § 6) and the Python types bind whatever is
decided, so it must be decided before the `.eg` freeze (#273) and 0.1.

Production systems fix the schema of a result from the parameters alone, before the run:
Polars' field function, DuckDB's bind step. NetworKit puts ranking and top-k once on the
shared algorithm base (r11 A3).

## Decision

**A result is a set of named, typed columns over a declared domain.** The domains:

- **nodes:** one row per node, in graph order;
- **pairs:** one row per pair or edge;
- **levels:** the levels of a hierarchy, with its parts (`eg-container.md` § 6, "Parts of
  a result");
- **node-keyed rows and groups:** a sparse set of rows, each keyed by a node id, alone or
  within a group key, for results that cover only some nodes or hold several rows per
  node: k-hop and BFS from a source (the nodes reached), top-k, paths (a group per path,
  its nodes in order), per-community tables (a group per community);
- **one row:** scalars, such as a count or a modularity.

The registry entry (ADR 0032) declares the schema from the parameters, before the run.

**The run's facts are attached** to the result: iterations, whether it converged, the
plan, the adaptations of the executor and the measured rates (`f1-02-result-model`). The facts never
enter the cache key.

**Each operation has its own version**, in its registry entry, and the version enters the
cache key. An upgrade that changes one algorithm keeps every other stored result.

**Ids in results** are graph ids or the user's external ids, never the ids of a derived
artifact (a reordered copy, a view's internal numbering). **Public ids are u64-capable**
(ADR 0003). Inside the engine they stay u32 until #114. A stored column of node ids is
`u32` while the graph has fewer than 2^32 nodes and `u64` otherwise, and every reader of
the 1.x format accepts both (`eg-container.md` § 6).

**One stored key per result**, which names its columns. Ranking, top-k and the maximum
are helpers on the shared type, written once.

**Before the `.eg` freeze** two choices about the stored form are taken, by
`f1-15-eg-identity-and-results`: whether results are stored as Arrow columns with a
column descriptor (name, type, domain) and a null rule, as property columns already are
(kinds 7–9, `eg-columns.md`), instead of the EGRES values of `eg-container.md` § 6; and
the graph identity as a logical digest computed at build, so that a re-encoding of the
same graph keeps every stored result.

## Evidence

- Code read at 8c2e8cdd (r11 § 3.1, fact 9): one column type, one version for all.
- The hierarchy result already needs parts (`eg-communities.md`); scalars and pair tables
  have no stored form today.
- r8 and r6 T1 (ADR 0021): external engines and Arrow consumers need u64 ids, so the
  public side must not be fixed at u32.

Nothing was measured for this decision; it is a schema.

## Consequences

- `f1-02-result-model` builds it, takes #248's run facts, and moves every existing
  result to it. `f1-15-eg-identity-and-results` decides its stored form; the `.eg` freeze
  (#273, in F5) fixes it.
- `docs/api-sketch.md` describes results by domain and schema; the Python `Table` and the
  CLI's table output read the schema from the registry.
- A derived result names the results it was computed from, by key and section hash
  (`eg-container.md` § 6, rule R8 of r9).

## What would change our mind

- An operation's result cannot be stated as columns over one of the five domains (a
  result whose shape depends on the data in a way the parameters cannot declare): the
  model gains a domain, by an amendment, before the `.eg` freeze if possible.

## Closed by

#273 (the `.eg` freeze fixes the stored form); `f1-02-result-model` (the result type and
the run's facts, with the plan in the provenance); `f1-15-eg-identity-and-results` (the
stored form).
