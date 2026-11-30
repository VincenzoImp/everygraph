# r11-architecture: search log

Every query or sweep, in order. Tool, date, terms, filters, hits, kept, why.

| # | Date | Tool | Query or action | Hits | Kept | Why |
|---|---|---|---|---|---|---|
| 1 | 2026-11-30 | repository read | planner (`crates/everygraph-kernels/src/planner/{mod,cost,document}.rs`), `run.rs`, `edge_map/{mod,source,compressed_stream}.rs`, `everygraph-core` memory and block cache, `cli/src/run.rs`, `py/src` | – | – | Our code, read in full for planner and run path; edge_map and memory read where the design questions touch them (read parts in synthesis § 0) |
| 2 | 2026-11-30 | result files | `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` (all 36 rows), `bench/results/edge-map/20261127T000435Z-2510b9c16c0a.jsonl` (planner rows) | 2 files | 2 | The measured shape of time against budget; the calibration graph of the cost model |
| 3 | 2026-11-30 | git history | `git log`, line counts per crate and layer, `Operation::` sites per file, `/home/tux/graphlab/review-2026-12/q8-history.txt` | – | – | Measured cost of adding and wiring an operation (design note 2) |
| 4 | 2026-11-30 | code (clone) | DuckDB `TemporaryMemoryManager` and its callers (`duckdb` @ 16b8f5f1) | 1 | 1 | The one engine found that divides a budget by a cost over the fraction each holder keeps |
| 5 | 2026-11-30 | code (helper) | Velox `common/memory`, DataFusion `memory_pool`, Polars `polars-ooc` | 3 | 3 | Memory arbitration designs (helper agent; coordinator spot-checked lines) |
| 6 | 2026-11-30 | code | GBBS `benchmarks/` and `gbbs/` layout (@ dbd1dca) | 1 | 1 | Cost of adding an algorithm without a registry |
| 7 | 2026-11-30 | full text (local) | GraphIt OOPSLA 2018 (`/home/tux/graphlab/papers/kernels/2018-zhang-graphit.pdf`) §4, §6.4, §7.3 | 1 | covered by r2-kernels' card `zhang-2018-graphit` | Scheduling language and autotuner; card not duplicated |
| 8 | 2026-11-30 | citegraph.py (OpenAlex) | 26 seeds (`citegraph/seeds.txt`), 2 hops, keywords memory, adaptive, robust, optimizer, budget, spill, graph, parametric, extension, plugin, cost model, scheduling, autotuning | 0 | 0 | **Failed**: OpenAlex answered "Rate limit exceeded … free daily budget shared by everyone on your network's IP … resets at midnight UTC" for every seed; run stopped (PID 354924). Semantic Scholar answered HTTP 429 at the same time. Crossref answers. To re-run after 00:00 UTC |
