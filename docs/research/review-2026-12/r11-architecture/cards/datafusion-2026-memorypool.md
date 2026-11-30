---
id: datafusion-2026-memorypool
title: DataFusion MemoryPool, MemoryReservation and spill on refusal
authors: Apache DataFusion contributors
year: 2026
venue: software
code: https://github.com/apache/datafusion @ b95ddfbbbd5857a980ff0cc7b0ef335d7dd1cdcb (Apache-2.0)
record: https://github.com/apache/datafusion @ b95ddfbbbd5857a980ff0cc7b0ef335d7dd1cdcb
read: code
read_parts: [datafusion/execution/src/memory_pool/mod.rs:1-560, pool.rs:1-275, 400-420, 583-628, drift.rs:1-40, execution/src/runtime_env.rs:417-423, physical-plan/src/sorts/sort.rs:593-618, 1208-1267, physical-plan/src/aggregates/single_stream.rs:330-372, 430-450, partial_reduce_stream.rs:205-255]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: []
---
Read by a helper agent of this area.

**Problem and contract.** Operators that buffer data register a `MemoryConsumer` and grow
a `MemoryReservation`. When `try_grow` fails, the operator "must either first free memory
(e.g. by spilling to local disk) and try again, or error" (`mod.rs:70-72`). Streaming
batches are not tracked; the docs advise about 10% headroom (`mod.rs:44-62`).

**How it works.**
- `MemoryPool`: register, unregister, infallible `grow`, `shrink`, fallible `try_grow`
  (`mod.rs:182-222`). No callbacks: a pool cannot ask a holder to give memory back.
- `GreedyMemoryPool`: one atomic counter, first come first served (`pool.rs:64-117`).
  `FairSpillPool`: each spillable reservation may hold at most
  `(pool − unspillable) / spillers` (`pool.rs:223-268`); its docs say it "will cause spills
  even when there was sufficient memory" (`:131-135`).
- Default with a limit: `TrackConsumersPool(GreedyMemoryPool(limit × fraction))`
  (`runtime_env.rs:417-423`).
- The refused operator degrades itself: `ExternalSorter` spills all buffered batches and
  retries once (`sort.rs:1225-1253`); single-stage aggregation spills the whole table
  (`single_stream.rs:342-367`); partial aggregation emits early (`partial_reduce_stream.rs:
  211-255`).
- All decisions at run time.

**Results, with their conditions.** None found.

**Limits.** No reclaim from holders that are not asking. Spill points depend on
scheduling order. Accounting is voluntary (`drift.rs:7-11`). mod.rs and pool.rs are
1,764 lines with tests.

**Takeaways for Everygraph.** DataFusion's model is our model: a ledger with try-reserve
and no callbacks, where the requester degrades itself. It confirms that this model alone
gives step-wise behaviour. `FairSpillPool`'s equal share is the simplest fraction rule;
a cost model that chooses each holder's fraction is better for us because our holders
are few and known at plan time.

**Safe claims and do-not-claim.**
- Safe: "DataFusion's pools only refuse; the refused operator spills or errors; no pool
  asks a holder to release memory (code @ b95ddfb)."
- Do not claim that `FairSpillPool` guarantees fair shares, or that the default pool is
  fair (it is greedy).

**Citation leads.** Lamb et al., "Apache Arrow DataFusion: a fast, embeddable, modular
analytic query engine", SIGMOD Companion 2024 (extension architecture: see the card of
the extension helper). DataFusion issue #25650 (untracked memory).

**Decision proposed.** reject as a design to copy (it is today's step-wise model).
monitor issue #25650.
