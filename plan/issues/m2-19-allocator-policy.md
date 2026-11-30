---
title: The budget bounds the process: headroom, allocator pins, a cgroup monitor, MemoryMax = budget
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** A run under budget B never needs more than B of real memory: the no-OOM suite runs at `MemoryMax = budget`, with no slack. The ledger, the allocator, the headroom and a monitor together make that true on Linux, and as far as each platform allows elsewhere.

**Context**
- Promise 2 covers the process, not only the ledger (`design/DECISIONS.md`, "The memory promise covers the process"). Anonymous peaks of 1.2–2.3× the budget were measured during dictionary builds whose ledger stayed within it (PR #158, #203; exploratory; glibc arena retention and the dynamic mmap threshold). The retention is flat in n (499–762 MiB from 50 M to 500 M keys), so it is not O(n) state; with the in-process pins it fell to 0.88–0.99 of the ledger peak (PR #203, `id_dictionary --keys ethbin`, 16 threads, loaded machine).
- **Built:** the page backend (`crates/everygraph-io/src/pages.rs`, PR #214, #219): blocks of `LARGE_BLOCK` or more get pages of their own and are given back on free; `SegVec` segments use it. The workspace MSRV allows the `Allocator` trait (PR #214).
- **Not built:** `mallopt` pins, a cgroup monitor (audit `issues.md` § 6, #167). The build's own atomics still come from the heap (`crates/everygraph-ingest/src/build/rows.rs` l. 387–414), and sections are read back into `vec![0; …]` (`build/mod.rs` l. 872).
- The headroom (taken from #264): the CLI gives the accountant the whole `--memory` and accepts a budget equal to the cgroup limit (`crates/everygraph-cli/src/machine.rs` l. 59–66); the no-OOM suite tests `MemoryMax = budget + 96 MiB` (PR #251). Memory outside the ledger was measured at up to 9 MB, and 34 MB for ingest (PR #251). Page tables of file maps (about 2 MiB per GiB touched with 4 KiB pages), kernel stacks (16 KiB per thread) and fragmentation also need room.
- ClickHouse resets its tracker to the cgroup value every 50–100 ms because drift otherwise makes every allocation fail (`docs/research/sota-io-memory.md` § 4 C3).

**Design**
- **Headroom inside the budget:** the accountant gets `budget − headroom`. The headroom is a rule over counts (threads, mapped bytes, a fixed part measured on the matrix), written in `docs/ux-contract.md` with its parts. The default budget of {{#f1-07-planner-v2}} is computed after it.
- **Large buffers never through `malloc`:** the build's atomics and read-back sections move to the per-node array type ({{#f0-02-one-node-array}}) or the page backend.
- **glibc pinned in the CLI and the Python module at start-up**, before any thread: `mallopt(M_ARENA_MAX, 2)`, fixed `M_MMAP_THRESHOLD` and `M_TRIM_THRESHOLD`, `malloc_trim(0)` between stages. The pin is tested by its effect, not by `mallopt`'s return code: in its own process, free 8 MiB, allocate 1 MiB, check that `mallinfo2().hblkhd` grew by at least 1 MiB; the test fails when the pin is removed. A fixed threshold of 2–4 MiB is an A/B candidate against 128 KiB. Replace the `GLIBC_TUNABLES` stopgap of `bench/specs/id-dictionary.toml` (PR #203).
- **mimalloc v3** (`purge_delay=0`, `purge_decommits=1`) as an A/B candidate for the CLI only; it compiles C, so it is never the core's allocator.
- **A cgroup monitor** (Linux only; a no-op elsewhere): every 100 ms it reads `memory.current`, `memory.stat` (`anon`, `pagetables`, `kernel`, `shmem`, `workingset_refault_file`, `pgmajfault`) and `memory.pressure`. On anonymous drift beyond the headroom it trims or purges. It may stop or refuse a run, never change a result. {{#m3-30-thrashing-refusal}} uses its readings.
- Document what an embedding Rust program must do to get the guarantee.

**Acceptance criteria**
- [ ] The no-OOM suite ({{#m3-10-no-oom-ci}}) runs at `MemoryMax = budget` for the dictionary, ingest and two kernels; no `oom_kill` on the nightly runs
- [ ] An interleaved A/B on PR #158's dictionary build (128 MiB budget, URL keys): glibc default; pins; pins + page backend; mimalloc. Anonymous peak ÷ ledger peak and the time ratio, at 4, 8 and 16 threads (exploratory)
- [ ] The pin's effect test
- [ ] The monitor replayed on the tracer's Leiden-16G case (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` row 9, killed at 460.5 s), logging only: time to detection against time to kill
- [ ] The headroom rule written in `docs/ux-contract.md`, each part with its measurement
- [ ] Tier-2 review (`unsafe` FFI, memory accounting)

**Evidence** (PR #203; exploratory runs, not for documents). Setup:
- `id_dictionary --keys ethbin --scratch dir:… --layout split`, 16 threads.
- Each run in its own `systemd-run --scope` with `MemoryMax=5G`, no swap.
- Budget 4 GiB × n / 500 M. Load average 17–37, so the times are not comparable between rows.
- b = `--build-only yes`.
- Variants: "pin env" is `MALLOC_ARENA_MAX=1 MALLOC_TRIM_THRESHOLD_=0`; "in-process" is `mallopt` of the mmap and trim thresholds at 128 KiB.
- Binaries: main 32d965d; pre f477378, before PR #158's second-review fixes. "scratch fix" removes the 1 MiB `BufWriter` that the benchmark's scratch put behind each of about 190 open writers.

| n | binary | glibc | result | anon peak | ÷ ledger peak |
|---|---|---|---|---|---|
| 50 M b | main | default | ok | 909, 974 MiB | 2.22, 2.38 |
| 50 M b | main | `MALLOC_MMAP_THRESHOLD_=131072` only | ok | 367 MiB | 0.89 |
| 50 M b | main | `MALLOC_ARENA_MAX=2` only | ok | 570 MiB | 1.39 |
| 50 M b | main | `ARENA_MAX=2`, mmap and trim 128 KiB | ok | 456 MiB | 1.11 |
| 50 M b | main | pin env | ok | 404 MiB | 0.98 |
| 50 M b | scratch fix | default | ok | 749 MiB | 1.83 |
| 50 M b | scratch fix | in-process | ok | 405 MiB | 0.99 |
| 100 M | main / pre | default | ok | 1366 / 1395 MiB | 1.67 / 1.70 |
| 200 M | main / pre | default | ok | 2177 / 2266 MiB | 1.33 / 1.38 |
| 200 M b | scratch fix | default / in-process | ok | 2136 / 1554 MiB | 1.30 / 0.95 |
| 500 M | main | default | ok, 262 MiB from the limit | 4858 MiB | 1.19 |
| 500 M | pre | default | OOM-killed at 94 s | 4991 MiB | 1.22 |
| 500 M | main / pre | pin env | ok | 3619 / 3659 MiB | 0.88 / 0.89 |
| 500 M | scratch fix | default | ok | 4852 MiB | 1.18 |
| 500 M | scratch fix | in-process (2 runs) | ok | 3755, 3590 MiB | 0.92, 0.88 |

Retention: anonymous peak − ledger peak, main, default glibc.

| n | 50 M | 100 M | 200 M | 500 M |
|---|---|---|---|---|
| MiB | 499, 544, 564 | 546 | 537, 656 | 762 |

It is flat in n, so it is not O(n) state. In the 500 M runs the anonymous memory peaked in phase C (2.4 ↔ 4.8 GiB against a ledger of 3.84–3.87 GiB). That this is where the official run died (`bench/results/id-dictionary/20261125T220117Z-c855fdd77cf9.jsonl`, killed at 47 s, phase not recorded) is an inference from the exploratory runs.

A counting allocator showed that the library's own heap stays within its ledger: 0 MiB above it at 50 M with the scratch fix, 4 MiB at 500 M. With the 1 MiB buffers, the heap went up to 114 MiB above the ledger at 50 M.

Cost of the in-process pin: interleaved A/B, 4 rounds, 15 M hex keys, `--scratch memory`, load about 28. `phases_s` went from 1.39–1.47 s to 1.65–1.75 s, `build_s` from a mean of 2.89 s to 2.97 s, and cgroup `memory.peak` from 3.2 GB to 2.6 GB.

**Pointers.** `docs/research/sota-io-memory.md` § 3, § 4 C2 and C3; `docs/research/README.md` B8, B9; mallopt(3) and glibc `malloc.c`; the evidence above.

**Depends on** {{#f0-02-one-node-array}}
