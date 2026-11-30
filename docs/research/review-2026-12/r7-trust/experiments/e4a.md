# r7-trust E4a: the planner's estimates over a budget sweep

**Question** (`synthesis.md` § 3.2, § 7 E4a). Does the planner's estimate change
monotonically with the budget, and where does it jump? Each jump is a named regime switch
or a bug. This is the estimate side of "no cliff at 63 vs 64 GiB"; real cliffs need the
measured sweep (E4b).

**Label: model output, no execution.** Nothing was run on a graph; every number below is
the planner's estimate, not a measurement. `origin/main` at 8635d09d.

## 1. Method

- Code: `e4a/e4a_sweep.patch` adds a lab example
  `crates/everygraph-kernels/examples/e4a_sweep.rs` that calls `planner::plan` and prints
  CSV. `e4a/analyse.py` flags the steps.

  ```text
  git apply e4a/e4a_sweep.patch
  CARGO_BUILD_JOBS=2 cargo run -p everygraph-kernels --example e4a_sweep > sweep.csv
  python3 -I e4a/analyse.py sweep.csv > e4a/result.md
  ```

- Operations: PageRank (f64, default parameters, pairs), WCC, BFS (out, source 0),
  k-core. Thread cap 1, 8, 16 (`Request::threads`; the planner may take fewer).
  Budgets 1 GiB to 64 GiB in 64 MiB steps (1,009 budgets). 48 series, 48,432 plans.
- Machine: 16 cores, 32 hardware threads, NVMe, **memory unknown** (`memory: None`, as
  in `tests/planner.rs`), so no budget is refused as above the machine. On this host
  (61.9 GiB) budgets above that are a usage error (P-16), by design.
- Graph facts from headers, not from `.eg` files (no product `.eg` file of these graphs
  exists on this host):

  | Graph | Nodes | Entries | Data bytes | Longest list |
  |---|---|---|---|---|
  | lj | 3,997,962 | 69,362,378 | 153,374,478 (store-m113) | 14,815 |
  | orkut | 3,072,441 | 234,370,166 | 484,427,514 (store-m113) | 33,313 |
  | twitter-sym | 41,652,230 | 2,405,026,092 | ≈ 6.92e9 (**estimate**: Friendster's 2.878 B/entry) | 2,997,487 |
  | friendster | 65,608,366 | 3,612,134,270 | 10,394,238,087 (store-m113) | 5,214 |

  Nodes and entries: `csr/*/meta.json`; longest list: store-m113 `meta.json`, and for
  twitter-sym the offsets of `csr/twitter-sym`. Data bytes: the m1-13 prototype files,
  the same codec as the product. `held` (the index the open file keeps):
  `index_bytes_bound(nodes, entries, data) / 2`, an estimate; `opened` = 0, as the
  product sets it. Undirected, nothing kept, no session copy.
- Flags between neighbouring budgets: estimated time rises (non-monotone); a plan that
  fits becomes refused; the thread count falls; the time changes by more than 1.2×.

## 2. Results

From `e4a/result.md`; filtered raw rows (every whole GiB and both sides of every change)
in `e4a/sweep-filtered.csv`.

- **No non-monotone step.** Over 48 series and 48,384 steps, no estimated time rises with
  the budget, no plan that fits becomes refused, and no thread count falls.
- **lj and orkut**: in memory at every budget from 1 GiB, constant estimate. The sweep
  says nothing about them; their switches are below 1 GiB, which was not swept.
- **Friendster**: smallest budget that fits 1.62 GiB (WCC) to 3.69 GiB (k-core); streamed,
  then in memory from 11.31–13.38 GiB. **No step above 1.2×.** The streamed estimate falls
  linearly with the budget (the model charges the uncached share of the data part,
  `cost::seconds`, `uncached`), so it meets the in-memory estimate almost exactly at the
  switch: PageRank 16 threads 21.70 s → 21.39 s at 11.75 → 11.88 GiB, WCC 0.658 → 0.643 s.
  From the smallest fitting budget to 64 GiB the estimate falls 1.05× (k-core, 1 thread)
  to 9.17× (WCC, 16 threads), smoothly.
- **twitter-sym: 14 flagged steps, all time falling**, in two kinds:

  | Kind | Kernel, cap | Step (GiB) | Ratio | Before → after |
  |---|---|---|---|---|
  | thread steps at the smallest budgets | PageRank 8, 16 | 1.38 → 1.44 | 1.97× | streamed 1 → 4 threads |
  | | WCC 8, 16 | 1.06 → 1.12 | 1.60× | streamed 1 → 4 threads |
  | | BFS 8, 16 | 1.94 → 2.00 | 2.17× | streamed 1 → 3 threads |
  | | BFS 8, 16 | 2.12 → 2.19 | 1.20× | streamed 5 → 7 threads |
  | | k-core 8, 16 | 2.69 → 2.75 | 1.38× | **mapped** 1 → streamed 2 threads |
  | | k-core 8, 16 | 2.75 → 2.81 | 1.20× | streamed 2 → 3 threads |
  | streamed → in memory | PageRank 16 | 7.94 → 8.00 | 1.23× | 17.51 → 14.24 s |
  | | WCC 16 | 7.62 → 7.69 | 1.32× | |

  The thread steps come from the per-thread readers: on twitter-sym (longest list
  3.0 M entries) each extra thread costs about 25 MiB of budget, so just above the
  smallest budget the planner adds threads a few at a time; Friendster (longest list
  5,214) gets all 16 threads at its smallest budget. The streamed → in-memory jump on
  twitter-sym at 16 threads is a real model discontinuity: the streamed estimate at the
  last streamed budget still charges 3.3 s of reads of the uncached data (the streamed
  plan's peak is 0.32 GiB above the in-memory one, so less of the data part counts as
  cached), which the in-memory plan does not.
- k-core on twitter-sym at 2.69 GiB is the only *fitting* plan in the mapped regime in
  the sweep (its pages are outside the budget); one step later it streams.

## 3. What it confirms or refutes

- **The estimates are monotone in the budget** for these four kernels, four graph
  shapes and three thread caps: the CERT-style relation of § 3.2 holds at the
  estimate level, so it can become a cheap property test (a sweep in the planner's
  tests).
- **Cliff list of the estimate** (the input for E4b): twitter-sym near its smallest
  budgets (1.06–2.81 GiB, thread steps up to 2.17×) and its streamed → in-memory switch
  at 7.6–8.0 GiB (1.23–1.32×, 16 threads). Friendster has **no** estimate cliff above
  1.2×; its switches (11.3–13.4 GiB) are where E4b should look for real cliffs that the
  model smooths over, since the linear "uncached share" model is the part most likely to
  differ from the machine.
- Nothing near 63–64 GiB: every series is flat there.
- Limits: header facts with an estimated `held`; twitter-sym's data bytes are an
  estimate (the cliff positions on it move with that number); one source node for BFS;
  memory set to unknown; no budgets below 1 GiB.
