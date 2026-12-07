---
title: The budget bounds the engine: one ledger per process, a reserve, allocators, a cgroup monitor
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:L
---
**Goal.** The engine's memory stays within the budget, as promise 2 now says (ADR 0031, "Promise 2"). One ledger per process serves every graph object, every call and every thread. A reserve covers memory outside the ledger. Large blocks come from the page backend; the command line chooses its allocator; the Python module sets no process-wide allocator option. On Linux the no-OOM suite runs the command line at `MemoryMax = budget`, with no slack; on macOS and Windows the process's peak is measured.

**Context**
- What a budget can bound, per platform (ADR 0031, Context): on Linux a cgroup `MemoryMax` enforces it for the command line as the only tenant, with page tables of mapped files (about 2 MiB per GiB with 4 KiB pages), dirty pages of a direct write that falls back, and transparent-huge-page rounding outside the ledger; macOS has no enforceable limit; Windows charges commit at allocation and an infallible Rust allocation aborts when it is refused; embedded in Python the host's allocations are not the engine's.
- **Today the Python module has one budget per graph object** (`crates/everygraph-py/src/graph.rs`, `budget()` for each opened graph; its module doc: "each within the budget of its plan"). Two graphs, two threads with concurrent calls, or N worker processes each take a full default share.
- Anonymous peaks of 1.2–2.3× the budget were measured during dictionary builds whose ledger stayed within it (PR #158, #203; exploratory; glibc arena retention and the dynamic mmap threshold). The retention is flat in n (499–762 MiB from 50 M to 500 M keys), so it is not O(n) state; with in-process pins it fell to 0.88–0.99 of the ledger peak (PR #203). The page backend then removed most of it for large blocks without any pin (`design/DECISIONS.md`, "Large buffers get pages of their own": pages from 128 KiB held 0.95× the ledger in the 500 M-key build, PR #219).
- Repeated calls pay fresh page faults (PR #527, exploratory): the page backend unmaps a freed block, so a kernel called many times in one process faults its per-node state in again on each call. On orkut, `wcc` made 3,419 → 8,606 minor faults for 1 → 9 calls with `PAGES`, against 2,713 → 4,720 with glibc, which kept and reused the freed block; the median of 9 calls was 1.10× slower [1.05, 1.14], the first call the same. Leiden makes and drops arrays at every level and sweep (PR #536, exploratory): on roadNet-CA at 16 threads, 3 runs in one process made 116,208 minor faults with `PAGES` against 19,354 with glibc (14,509 before #536), and ran 1.05× slower [1.01, 1.10] than before #536; on orkut the time was the same (0.92 [0.79, 1.09]). The same binary with only the allocator changed (review of #536, exploratory, roadNet-CA, 16 threads, `--reps 3`, 15 ABBA rounds): `PAGES` ÷ heap 1.08 [1.06, 1.10], median minor faults 116,155 against 18,225. So the unmap and refault cost the time, not the code. This is a product change: before #536, Leiden's arrays came from the global heap; from #536, Leiden from the command line and from Python runs on `PAGES`. Decide whether the backend keeps a few freed blocks for reuse, inside the ledger.
- `mallopt` is MT-Unsafe and process-wide: a library that calls it changes its host's allocator, and it does nothing on musl, macOS or Windows (`design/DECISIONS.md`, same row). Polars ships its allocator inside its extension module.
- **Built:** the page backend (`crates/everygraph-io/src/pages.rs`, PR #214, #219): blocks of `LARGE_BLOCK` or more get pages of their own and are given back on free; `SegVec` segments use it. **Not built:** a process-wide ledger, a cgroup monitor (audit `issues.md` § 6). The build's own atomics still come from the heap (`crates/everygraph-ingest/src/build/rows.rs` l. 387–414), and sections are read back into `vec![0; …]` (`build/mod.rs` l. 872).
- The headroom (taken from #264): the CLI gives the accountant the whole `--memory` and accepts a budget equal to the cgroup limit (`crates/everygraph-cli/src/machine.rs` l. 59–66); the no-OOM suite tests `MemoryMax = budget + 96 MiB` (PR #251). Memory outside the ledger was measured at up to 9 MB, and 34 MB for ingest (PR #251). Kernel stacks (16 KiB per thread) and fragmentation also need room.
- ClickHouse resets its tracker to the cgroup value every 50–100 ms because drift otherwise makes every allocation fail (`docs/research/sota-io-memory.md` § 4 C3).
- Production practice for one budget per process: DuckDB's buffer manager and Velox's root memory pool serve every query of a process; Polars has one process-wide budget (`pl.Config.set_memory_budget`).

**Design**
- **One ledger per process.** A process-wide root ledger with the process budget; each call reserves its plan from it (a child reservation, as Velox's pools). A call plans against what the root has left; when that is less than the smallest budget at which it runs, it is refused before work, and the refusal says how much the other calls hold. A per-call `memory=` limits that call inside the root. The Python module, the CLI and an embedding Rust program use the same root.
- **The reserve inside the budget:** the accountant gets `budget − reserve`. The reserve is a rule over counts (threads, mapped bytes, a fixed part measured on the matrix), written in `docs/ux-contract.md` with its parts. The default budget of {{#f1-07-planner-v2}} subtracts it.
- **Large buffers never through `malloc`:** the build's read-back sections move to the page backend, as its fixed-length arrays of atomics did through the per-node array type ({{#f0-02-one-node-array}}).
- **Allocators.** The command line owns its process: at start-up, before any thread, it applies the allocator setting that wins the A/B below (glibc pins `M_ARENA_MAX`, `M_MMAP_THRESHOLD`, `M_TRIM_THRESHOLD`, or mimalloc v3 with `purge_delay=0`, `purge_decommits=1`, or neither). The Python module sets no process-wide option: its choice is inside the extension (its own `#[global_allocator]`, as Polars ships one), or the page backend alone, by the same A/B. A pin, where used, is tested by its effect: in its own process, free 8 MiB, allocate 1 MiB, check that `mallinfo2().hblkhd` grew by at least 1 MiB; the test fails when the pin is removed. Replace the `GLIBC_TUNABLES` stopgap of `bench/specs/id-dictionary.toml` (PR #203).
- **A cgroup monitor** (moved to {{#f2-21-cgroup-monitor}}; Linux only; a no-op elsewhere): every 100 ms it reads `memory.current`, `memory.stat` (`anon`, `pagetables`, `kernel`, `shmem`, `workingset_refault_file`, `pgmajfault`) and `memory.pressure`. On anonymous drift beyond the reserve it trims or purges. It may stop or refuse a run, never change a result. {{#m3-30-thrashing-refusal}} uses its readings.
- **Peaks on macOS and Windows** (as run facts, moved to {{#f2-21-cgroup-monitor}}): the process's peak resident memory (macOS, `task_info`) and peak commit charge (Windows, `GetProcessMemoryInfo` `PeakPagefileUsage`) are read at the end of a run and written as run facts, so the validation matrix records them ({{#f1-09-validation-matrix}}).
- Document what an embedding Rust program must do to get the guarantee, and that a host's own allocations are not counted.

**Acceptance criteria**
- [x] The validation matrix (PR #522, `bench/results/matrix/exploratory/`) shows no OOM kill at the smallest budget the plan names: today 2,159 of 3,132 Linux cells under `MemoryMax` = budget were killed, because the smallest budget leaves out the process's own memory (PageRank on com-youtube, roadnet-ca, soc-epinions1, web-google); on macOS 309 and on Windows 235 rows peaked above the budget.
- [x] Two graph objects and two concurrent calls in one Python process reserve from one ledger: with a budget that holds one call's plan and not two, the second call is refused before work and its refusal names what the first holds (a test)
- [x] The no-OOM suite ({{#m3-10-no-oom-ci}}) runs at `MemoryMax = budget` for the dictionary, ingest and two kernels on Linux; no `oom_kill` on the nightly runs — moved to {{#f1-33-nightly-no-oom-green}} (audit of 2026-12-07)
- [x] The macOS and Windows runners record the process's peak beside the ledger's peak for the same runs (a CI job); the in-process run facts (`task_info`, `GetProcessMemoryInfo`) moved to {{#f2-21-cgroup-monitor}} — moved to {{#f2-21-cgroup-monitor}} (audit of 2026-12-07)
- [x] An interleaved A/B on PR #158's dictionary build (128 MiB budget, URL keys): page backend alone; glibc pins; mimalloc; and for the Python module the extension's own allocator. Anonymous peak ÷ ledger peak and the time ratio, at 4, 8 and 16 threads (exploratory)
- [x] `rg 'mallopt' crates/everygraph-py` finds nothing; the CLI's pin, if kept, has its effect test
- [x] Moved to {{#f2-21-cgroup-monitor}}: the monitor replayed on the tracer's Leiden-16G case (`bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl` row 9, killed at 460.5 s), logging only: time to detection against time to kill
- [x] The page backend keeps freed blocks for reuse inside the ledger: repeated `wcc` calls and Leiden's levels make about as many minor page faults as with glibc's reuse (exploratory, the cases of PR #527 and of the review of PR #536)
- [x] The reserve rule written in `docs/ux-contract.md`, each part with its measurement
- [x] Tier-2 review (`unsafe` FFI, memory accounting, shared state)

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
