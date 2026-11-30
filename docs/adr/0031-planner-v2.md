# ADR 0031 — The planner: exact memory, the obvious choice, adaptation from measured rates

- **Status:** accepted, partly validated
- **Decision:** § 4 in [DESIGN.md](../DESIGN.md#4-decisions), row D27 (amends D11 and D13: how the regime and the thread count are chosen)
- **Date:** 2026-11-30

## Context

The planner of M3 (#45) chose once, by thresholds, from a time model: about 2,100 lines
in `crates/everygraph-kernels/src/planner/`, with rates fitted on orkut on this host
(`cost.rs`) and a storage kind guessed from the device name. The review of 2026-12
measured that model (`docs/research/review-2026-12/REPORT.md` § 1, § 6.7–6.8):

- Out of sample it is off by 0.36–7.8× (r11 E3). The per-entry cost of random-state
  kernels grows 11× from orkut to Friendster; two pass counts are wrong.
- It hides a measured 1.20× step at the streamed → in-memory switch where its estimate is
  smooth (r11 E4b).
- On free GitHub runners every time estimate failed; one moved 23× between two runs of
  the same runner label because the guessed storage kind changed; in-memory estimates
  were 4–22× low (runner probe).
- Its estimates never compared two plans (`planner/mod.rs`).

Production systems do not plan this way:

- **DuckDB** sets a memory limit by default (a share of RAM) and lets its operators spill
  when they reach it. It does not probe the hardware.
- **Spark's adaptive query execution** re-plans at stage boundaries from statistics
  measured while the query runs.
- **Neo4j GDS** estimates the memory of each algorithm exactly (`.estimate`) and refuses a
  run that does not fit.
- **Velox and DataFusion** run operators inside memory pools that refuse or spill.
- **PostgreSQL's** hand-set cost constants (`random_page_cost`, `seq_page_cost`) are the
  known anti-example: right on one machine, wrong on the next.

## Decision

The planner has three steps, in this order.

1. **Feasibility: exact and machine-independent.** Every holder of a run declares its
   bytes from the registry's counted work (ADR 0032) and the graph statistics stored in
   the file. If no plan fits the budget, the planner refuses before any work and names
   the smallest budget that fits.
2. **The obvious choice.** In memory if it fits the budget; streamed otherwise
   (ADR 0011). The read mode is chosen per run (ADR 0011): direct when the memory the
   operating system could give the page cache is smaller than the store's data bytes, or
   the operation reads the data once; buffered otherwise; buffered on macOS, Windows and
   file systems that refuse direct I/O. That memory is a query of the operating system,
   like the default budget. A streamed frontier kernel (BFS, k-core) is planned only
   within a pass bound: the levels known from a stored result, else the bound of its
   registry entry. Random access under a budget
   follows ADR 0029. The thread count is ADR 0013's default.
3. **Adaptation at pass boundaries.** During the first streamed pass the executor
   measures the read rate, the compute time per byte, and the fixed cost of a call.
   From them it computes the resident share `f* = max(0, 1 − C·B / S)` (ADR 0011). If
   `f* > 0` and budget is left, later passes keep the most re-read data resident. A switch
   happens only at a pass boundary, never changes the result (ADR 0014), and is recorded
   in the result's run facts (`f1-02-result-model`). A one-pass operation needs no measured rate.
   When a streamed frontier kernel passes its bound, the run continues in memory if
   that fits, else it is refused with the smallest budget at which it runs in memory.

**No probe before the run, no stored machine profile, no machine constants, no predicted
seconds.** The planner knows of the machine only what the operating system states: the
memory the process may use, its CPUs, the page size. Every rate comes from the run
that uses it.

**Default budget:** a share of the memory the process may use (the cgroup or job limit
if set, else physical memory) minus the headroom that the allocator policy counts (#167).
Linux, macOS and Windows report these figures; reading them is a query of the operating
system, not a probe of the hardware. The user may set a budget; nothing else is required.

**Explain** shows the holders and their bytes, the regime, the read mode, the resident
share, and the counted bytes and passes; after a run, the measured rates and any
adaptation. It shows no predicted seconds.

**Expert overrides** (force a regime, a read mode, a tier) are off by default, always
shown by `explain`, and added only for a measured case where the default is wrong.

**Deleted:** the time model and its constants (`planner/cost.rs` rates; audit D-15), the
storage-kind guess, and choices made by comparing seconds.

**Kept as research, entered only with measured benefit:** a cost model across many plans,
a budget split across holders by an LP (r11 T4), a robust pick among near-best plans, a
cached machine profile. Each enters only if the validation matrix (ADR 0030) shows that
the three steps lose time against the best measured plan, and only in the form that
removes that loss.

## Evidence

- r11 E3 (`docs/research/review-2026-12/r11-architecture/experiments/e3.md`): the time
  model off 0.36–7.8× out of sample; pass counts wrong for PageRank (it counts
  iterations + 2; the kernel reads 11.005 parts for 10 iterations) and for components.
- r11 E4b (`…/e4b.md`, Friendster sweep): PageRank 1.20× slower from 10.75 to 11 GiB
  (streamed → in RAM) where the estimate's step is 1.13× like its neighbours; between 8
  and 10 GiB the estimate falls 1.76× and the measured time 1.08×. Peaks follow the plan.
- Runner probe (`…/runner-probe.md`): bits and peaks carry across five machines; time
  estimates do not. The storage kind cannot be guessed; the rate can be measured.
- r7 E4a (`docs/research/review-2026-12/r7-trust/experiments/e4a.md`): memory estimates
  are monotone in the budget over 48,384 steps. A planner oracle needs no timing.
- r11 E2 and r1 P1–P3 (ADR 0011): the read mode and the resident share are the levers,
  and f* separates the kernels that gain from residency from those that do not.
- r11 G1 (`docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md`):
  on a web and a road graph and five machine shapes, f* from measured rates holds and its value changes with graph, drive and
  cores; neither read mode wins everywhere (ADR 0011); streamed BFS and k-core read the
  data once per level, 3 to more than 708 times; pass counts are PageRank iterations + 1
  and 1–2 for sampled components; the time model is off 0.22–112× on seven graphs.
- r8 E1 (ADR 0002): with one large segment, engine peaks are within 0.3% of the planner's
  estimate for PageRank at 2^29 nodes.

Labels: all exploratory, on the cases each file names. No official run.

## Consequences

- The planner is rebuilt as `f1-07-planner-v2`, on the registry (`f1-01-engine-registry`)
  and the graph statistics (`f1-05-graph-stats`). The CLI plans through it
  (`f1-08-cli-planner`; audit D-14, D-16, D-17).
- The F0 rework deletes the time model and its constants (REPORT § 6.13).
- The executor measures every pass and writes the rates into the provenance and
  `explain`. The plan document of `docs/ux-contract.md` gains the read mode, the resident
  share and the holders, and shows seconds, if ever, only as a measured range.
- The no-OOM suite (#53) checks the guarantee on the product sources, and the matrix
  (ADR 0030) records regret and steps. The monotone-estimate test stays.
- Thrashing is refused, and a run switches to direct streams at a pass boundary when the
  cgroup monitor sees reclaim (#296).
- Machine-specific choices that remain (huge pages, NUMA placement) are taken from what
  the operating system states, never from a probe of rates.

## What would change our mind

- The matrix shows a clear regret of the three steps against the best measured plan on
  some cells, and the regret has one cause that a cost model would remove: that model
  enters, in the form the regret needs, by an amendment.
- Short runs lose too much because the first pass is spent measuring: a cached profile of
  measured rates enters, keyed by machine and drive, and invalidated on change.

## Closed by

#53 (no OOM on the product sources); `f1-02-result-model` (the plan and its adaptations
in the run facts); #296 (thrash refusal); `f1-07-planner-v2`; the matrix of ADR 0030.
