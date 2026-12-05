# Preview — the text of `explain`

**Not approved yet: for the owner's eye** (slice 6 of #424, `plan/issues/f1-07-planner-v2.md`,
Design step 7). It shows `explain` with what the planner now knows: stages, holders with
their least and most, derived representations, the regime and its reason, the read mode
and its reason, the counted passes, and the two budgets of a refusal. Nothing here is
built yet.

**The figures** are real counts where they exist and computed from the registry's
formulas otherwise: com-orkut (3,072,441 nodes, 117,185,083 edges, edges 481 MB, PR #625),
twitter-2010 (41,652,230 nodes, 1,468,365,182 arcs; the in-lists 6.2 GB, `docs/FINDINGS.md`),
com-friendster (65,608,366 nodes, 1,806,067,135 edges; a plan of 9.0 GB, PR #638). The
machine (16 cores, 61 GB, 40 GB free, so a default budget of 40.0 GB) is invented, and
so are the read rate, the compute per byte, the elapsed times and the counted figure of
§ 5. No operation counts at a checkpoint yet, so § 5 is the shape, not a run.

**How to read the blocks.** Each block is what the terminal shows, with one column added
in front: `+` (green) marks a line that is **NEW** and needs the owner's eye; a blank
marks a line that is **already approved** (word for word, in `notebook.html`, `cli.md`,
`docs/ux-contract.md` or `design/DECISIONS.md`) or already printed by `main`. Python and
the command line print the same text (`docs/ux-contract.md` § 3.4); in Python the plan is
the repr of the `Plan` that `g.explain(...)` returns.

**What changes against `main` today** (`crates/everygraph-engine/src/planner/document.rs`):

- the `fits` line names where the budget came from: `(default)`, `(memory=)`, `(--memory)`;
- a `plan` line gives the regime and its reason, in the words of the plan block (P-6);
- a `stages` block lists each stage with its holders, their counts, `≤` for a bound and
  `least … most` for a range (the rows the owner chose on 2026-12-01);
- a refusal gives two budgets when they differ, in the words of `cli.md` § 2
  (`(1 thread)`, not `main`'s `, on 1 thread`), and a refused plan in Python lists Python
  calls, not `--memory`;
- the line of a plan that is decided at its checkpoint, and the refusal there.

The step table, `why`, `reads`, `threads` and the `measured` lines keep their words.
Seen while preparing this page, and not changed by it: `main`'s headline lists every
parameter, and a step-table row with a long `work` text, so both can pass the 80 columns
of `docs/ux-contract.md` § 2.4 (94 columns for PageRank's headline). That is wording
inside an approved layout, for the slice that builds this page.

---

## 1. A plan in memory, at the default budget

PageRank on a social graph. The page cache can keep the edges beside the run, so the plan
is in memory and the edges are not counted in the budget.

```diff
 >>> g = eg.open("com-orkut.eg")
 >>> g.explain("pagerank")
 Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
+  fits     peak 172 MB of 40.0 GB budget (default)
+  plan     in memory — the page cache can keep the graph: 39.9 GB free
 
   1  keep per-node state              memory            98.7 MB
   2  compute ranks                    memory             2.2 MB   at most 101 passes
   3  write the result                 disk                    —
 
+  stages
+    opening                                                    71.0 MB
+    pagerank, at its peak                                       172 MB
+      graph indexes                                            19.2 MB
+      strengths                  3,072,441 × 8 bytes           24.6 MB
+      ranks                      3,072,441 × 24 bytes          73.7 MB
+      node sets                                                 384 kB
+      partial values                                           ≤ 98 kB
+      page rounding                                           ≤ 2.1 MB
+      outside the ledger         reserve                       51.5 MB
 
   why      3,072,441 nodes × 32 bytes = 98.7 MB of state
            the edges (481 MB) are read from the page cache, beside the budget
   reads    mapped · in place, through the graph file's memory map
   threads  16 · reads: pagerank warmed ahead
```

- `stages` lists every stage of the run in order with its total; the largest is marked
  `at its peak`, the words of `cli.md` § 2. A stage that only opens the file is one line.
- A holder's count is shown when its figure is one count times a size (`3,072,441 × 8
  bytes`, `16 × 4.2 MB`); a figure made of several terms shows the figure alone.
- `≤` marks a holder whose figure is an upper bound with no known least (`cli.md` § 2).
- Holder names are the registry's (`graph indexes`, `strengths`, `ranks`). The reserve
  is the row `outside the ledger · reserve` of `cli.md` § 2.
- Sizes are powers of 10 everywhere (`cli.md` Choice 9): `cli.md`'s `16 × 4 MiB` becomes
  `16 × 4.2 MB`.

> **E1 — where the budget's origin goes.**
> ★ **A.** On the `fits` line, as above: `peak 172 MB of 40.0 GB budget (default)`. One
> line fewer; the budget is printed once.
> **B.** A `budget` line, as in the plan block of a run:
>
> ```diff
>  Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
>    fits     peak 172 MB of 40.0 GB budget
> +  budget   40.0 GB memory (default) · 16 threads
> +  plan     in memory — the page cache can keep the graph: 39.9 GB free
>    …
> ```

> **E2 — the regime.** ★ A `plan` line under `fits`, as above, in the words of the plan
> block (`docs/ux-contract.md` § 3.2, P-6). Or no `plan` line: the `why` lines already
> say where the edges are, but not the regime's name nor the figure it was chosen on.
> Decided by Claude unless the owner objects: P-6 asks that a regime is never shown
> without its reason, and `explain` is where people look for it.

> **E3 — every stage, or the peak only.**
> ★ **B.** Every stage with its holders, as above. A run that builds something first has
> a second large stage (§ 3), and the holders of both explain the run. The acceptance
> criterion asks for each stage and its holders, and there is no verbose switch to put
> them behind (`cli.md` Choice 2).
> **A.** The stages on one line and the holders of the peak only, under `at its peak`;
> the rest in `--json` and `plan.to_dict()`:
>
> ```diff
>    …
> +  stages   opening 71.0 MB · pagerank 172 MB
>    at its peak
> +    graph indexes                                              19.2 MB
> +    strengths                    3,072,441 × 8 bytes           24.6 MB
> +    ranks                        3,072,441 × 24 bytes          73.7 MB
> +    node sets                                                   384 kB
> +    partial values                                             ≤ 98 kB
> +    page rounding                                             ≤ 2.1 MB
> +    outside the ledger           reserve                       51.5 MB
>    …
> ```

## 2. A plan that streams: the budget is below the edges

The same call with a budget of 400 MB, in a container of 400 MB (PR #625 ran this case
under `MemoryMax`). The edges (481 MB) do not fit, so they stay on disk and are read in
passes; the page cache cannot keep them either, so the reads go around it.

```diff
 >>> g.explain("pagerank", memory="400MB")    # in a container of 400 MB
 Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
+  fits     peak 238 MB of 400 MB budget (memory=)
+  plan     edges on disk, read in passes — the graph is 1.2× the memory budget
 
   1  keep per-node state              memory            98.7 MB
   2  compute ranks                    edges from disk   69.3 MB   at most 101 passes
   3  write the result                 disk                    —
 
+  stages
+    opening                                                    71.0 MB
+    pagerank, at its peak                                       238 MB
+      graph indexes                                            19.2 MB
+      strengths                  3,072,441 × 8 bytes           24.6 MB
+      ranks                      3,072,441 × 24 bytes          73.7 MB
+      node sets                                                 384 kB
+      read buffers               16 × 4.2 MB                 ≤ 67.1 MB
+      partial values                                           ≤ 98 kB
+      page rounding                                           ≤ 2.1 MB
+      outside the ledger         reserve                       50.7 MB
 
   why      3,072,441 nodes × 32 bytes = 98.7 MB of state
            the edges (481 MB) stay on disk and are read in passes, 4.2 MB at a time
   reads    direct · the page cache cannot keep the edges: 132 MB free
   threads  16 · reads: pagerank read in order
```

- The read mode and its reason are the `reads` line, unchanged (`docs/ux-contract.md`
  § 3.2 lists the reasons).
- The counted passes are in the step table: `at most 101 passes` (one for the strengths,
  at most 100 iterations). No time is predicted (P-19).
- `read buffers` shows the readers behind its figure: 16 threads, one window each.

## 3. A plan that builds a derived representation

PageRank on a directed graph reads the in-lists, which `twitter-2010.eg` does not hold.
The run builds them first (`transposing`) and keeps them for later calls. The build is
the largest stage, so it is the peak.

```diff
 >>> g = eg.open("twitter-2010.eg")             # directed
 >>> g.explain("pagerank")
 Plan for pagerank() on twitter-2010.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
+  fits     peak 12.7 GB of 40.0 GB budget (default)
+  plan     in memory — the page cache can keep the graph: 27.3 GB free
 
   1  keep per-node state              memory             1.3 GB
   2  transpose the edges into memory  memory             6.2 GB   once, kept for later calls
   3  compute ranks                    memory             3.4 MB   at most 100 passes
   4  write the result                 disk                    —
 
+  stages
+    opening                                                     384 MB
+    transposing, at its peak                                   12.7 GB
+      graph indexes                                             333 MB
+      edges turned around                                    ≤ 12.3 GB
+      outside the ledger         reserve                       87.0 MB
+    pagerank                                                    7.9 GB
+      graph indexes                                             333 MB
+      edges turned around                                     ≤ 6.2 GB
+      strengths                  41,652,230 × 8 bytes           333 MB
+      ranks                      41,652,230 × 24 bytes          1.0 GB
+      partial values                                          ≤ 1.3 MB
+      page rounding                                           ≤ 2.1 MB
+      outside the ledger         reserve                       77.6 MB
 
   why      41,652,230 nodes × 32 bytes = 1.3 GB of state
            the edges (5.8 GB) are read from the page cache, beside the budget
   reads    mapped · in place, through the graph file's memory map
   threads  16 · reads: transposing read in order, pagerank warmed ahead
```

- The step `transpose the edges into memory … once, kept for later calls` is `main`'s.
- With E3 A, only the `transposing` rows would show, and the 1.0 GB of ranks would not.

## 4. A refusal before any work: two budgets

The budget is below what the plan holds. The smallest budget that works is on one thread;
the default 16 threads need more. Each line is a command to run as it is: with the
smaller budget the planner takes fewer threads by itself.

```diff
 $ everygraph run pagerank com-orkut.eg --memory 100MB   # 400 MB container
 ✗ Not enough memory for this step.
 
+  pagerank needs 238 MB on 16 threads: 98.7 MB for per-node state (3,072,441
   nodes × 32 bytes), and 139 MB for buffers and the graph's indexes. The budget
   is 100 MB. The edges stay on disk either way.
 
   Ways forward:
     --memory 200MB           the smallest budget that works (1 thread)
     --memory 300MB           the budget for all 16 threads
 
 Nothing was changed.
```

The same in Python (`docs/ux-contract.md` § 6.1):

```diff
 >>> g.pagerank(memory="100MB")
 Traceback (most recent call last):
   …
+InsufficientBudget: pagerank() needs 238 MB on 16 threads: 98.7 MB for per-node
 state (3,072,441 nodes × 32 bytes), and 139 MB for buffers and the graph's
 indexes; the budget is 100 MB.
 The edges stay on disk either way.
 
   Ways forward:
     g.pagerank(memory="200MB")    the smallest budget that works (1 thread)
     g.pagerank(memory="300MB")    the budget for all 16 threads
 
 Nothing was changed.
```

`explain` returns the refused plan instead of raising it; its `Ways forward` are Python
calls in Python:

```diff
 >>> g.explain("pagerank", memory="100MB")
 Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
   fits     no — needs 238 MB, the budget is 100 MB
   …  the same steps, stages, why, reads and threads as above
 
   Ways forward:
+    g.pagerank(memory="200MB")    the smallest budget that works (1 thread)
+    g.pagerank(memory="300MB")    the budget for all 16 threads
```

- The two lines are word for word `cli.md` § 2. Only one line is printed when both round
  to the same budget (P-14): here 141 MB rounds to `200MB` and 238 MB to `300MB`.
- **NEW:** `needs 238 MB on 16 threads`. Without `on 16 threads`, `needs 238 MB` above
  `the smallest budget that works` of 200 MB reads as a contradiction.
- The error document keeps its keys: `smallest_budget_bytes` is the one-thread figure,
  and each way has its `needs_bytes`.

## 5. A plan decided after counting, and a refusal there

Some sizes are known only after the run has counted them. Triangles will count their
forward lists first (#424 slice 5b, `f2-29-tight-registry-bounds`). With 7 GB the run
can count them (2.1 GB), but what comes after can reach 9.0 GB, so it goes on only if
the counted figure fits. The plan says that in plain words.

```diff
 >>> g = eg.open("com-friendster.eg")
 >>> g.explain("triangles", memory="7GB")
 Plan for triangles() on com-friendster.eg
+  fits     2.1 GB of 7.0 GB budget (memory=) to count the forward lists,
+           then up to 9.0 GB: decided once they are counted
+  plan     in memory — the page cache can keep the graph: 31.0 GB free
 
   1  keep per-node state              memory             8.4 GB
   2  count triangles                  memory             2.6 MB   2 passes
   3  write the result                 disk                    —
 
+  stages
+    opening                                                     580 MB
+    triangles, at its peak                             2.1 GB … 9.0 GB
+      graph indexes                                             525 MB
+      neighbours                 65,608,366 × 4 bytes           262 MB
+      forward lists and counters, then the result
+                                 counted first         1.3 GB … 8.1 GB
+      counts per list position   1 × 481 kB                   ≤ 481 kB
+      page rounding                                           ≤ 2.1 MB
+      outside the ledger         reserve                       57.0 MB
 
+  why      8.4 GB of state, counted per holder above
            the edges (10.2 GB) are read from the page cache, beside the budget
   reads    mapped · in place, through the graph file's memory map
   threads  1 · reads: triangles warmed ahead
```

- The `why` line is the new one of § 7: this state grows with the edges too.
- The holder that is counted first says so: `counted first`, with its range
  `1.3 GB … 8.1 GB`.
- Until the count, the run takes fewer threads so that more of the budget is left for the
  rest (PR #647), so `threads 1`. The line says only the number, as today.

> **E5 — the `fits` line of a plan decided after counting.**
> ★ **B.** Two lines, as above: what counting needs, what it counts, and the most after.
> Each line fits 80 columns.
> **A.** One line, as `main` prints it now (provisional, `design/DECISIONS.md` row of
> 2026-12-05 on admission). With these figures it is 82 columns, and "peak … 9.0 GB of
> 7.0 GB budget" reads as if it did not fit:
>
> ```diff
>  Plan for triangles() on com-friendster.eg
>    fits     peak between 2.1 GB and 9.0 GB of 7.0 GB budget: decided after counting
>    …
> ```

The counted figure is above the budget: the run stops there, after its progress line,
with the figure now counted exactly. The shape is `cli.md` § 2's, approved on 2026-12-01;
only the sentence that says what was counted is new.

```diff
 $ everygraph run triangles com-friendster.eg --memory 7GB
   triangles     ██████░░░░░░░░░░  counting                     41 s
 
 ✗ Not enough memory to go on.
 
+  The forward lists of 65,608,366 nodes hold 1,806,067,135 entries:
+  triangles needs 7.8 GB, now counted exactly. The budget is 7.0 GB.
 
   Ways forward:
     --memory 8GB             the smallest budget that works for this graph
 
 Nothing was changed.
```

```diff
 >>> g.triangles(memory="7GB")
 Traceback (most recent call last):
   …
+InsufficientBudget: triangles() cannot go on: the forward lists of 65,608,366
+nodes hold 1,806,067,135 entries, so it needs 7.8 GB, now counted exactly;
+the budget is 7.0 GB.
 
   Ways forward:
     g.triangles(memory="8GB")     the smallest budget that works for this graph
 
 Nothing was changed.
```

- The document of this error is the same as before any work, with `"when": "checkpoint"`
  (P-22); the text says it as `to go on` and `now counted exactly`, never "checkpoint".
- One budget only: on 16 threads the counted plan rounds to the same `8GB`.

## 6. After a run: what was measured

The lines of `notebook.html` (approved), under the same plan. A run in memory reads no
bytes, so it shows its passes only (`design/DECISIONS.md`, 2026-12-05, "What a run
measures"):

```diff
 >>> pr = g.pagerank()
 >>> g.explain("pagerank")
 Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
   fits     peak 172 MB of 40.0 GB budget (default)
   …  the same lines as before the run
   threads  16 · reads: pagerank warmed ahead
   measured 21 passes
   elapsed  1 s
```

A run that streamed shows the bytes it read, the read rate and the compute per byte:

```diff
 >>> pr = g.pagerank(memory="400MB")
 >>> g.explain("pagerank", memory="400MB")
 Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
   fits     peak 238 MB of 400 MB budget (memory=)
   …  the same lines as before the run
   threads  16 · reads: pagerank read in order
   measured 21 passes · 10.1 GB read at 2.4 GB/s · 0.9 core-s per GB
            core-s per GB: processor seconds for each GB read
   elapsed  5 s
```

- `21 passes · 10.1 GB read` is PR #625's figure for this case; the rate, the compute per
  byte and the elapsed times are invented.
- A `changes` line appears only when the run changed something at a pass boundary
  (`f2-14-planner-adaptation`), as `notebook.html` shows it.

## 7. Leiden (experimental)

Leiden's entry (`crates/everygraph-community/src/entry.rs`) declares every holder as an
upper bound from the counts; on lj and orkut a run reserved a tenth to a sixth of it
(`plan/issues/f3-01-leiden-registry.md`). The same form shows that:

```diff
 >>> g.explain("communities")
 Plan for communities() on com-orkut.eg — resolution 1, iterations 1, repeatable true
+  fits     peak 9.8 GB of 40.0 GB budget (default)
+  plan     in memory — the page cache can keep the graph: 30.2 GB free
+  note     experimental: these figures are upper bounds; a run holds far less
 
   1  keep per-node state              memory             9.7 GB
   2  find communities                 memory             2.2 MB   at most 24 passes
   3  write the result                 disk                    —
 
+  stages
+    opening                                                    71.0 MB
+    communities, at its peak                                    9.8 GB
+      graph indexes                                            19.2 MB
+      strengths                  3,072,441 × 8 bytes         ≤ 24.6 MB
+      levels                     3,072,441 × 36 bytes         ≤ 111 MB
+      quotient graphs                                         ≤ 5.7 GB
+      level state                3,072,441 × 126 bytes        ≤ 388 MB
+      community tables           16 × 218 MB                  ≤ 3.5 GB
+      partial values                                           ≤ 98 kB
+      page rounding                                           ≤ 2.1 MB
+      outside the ledger         reserve                       70.2 MB
 
+  why      9.7 GB of state, counted per holder above
            the edges (481 MB) are read from the page cache, beside the budget
   reads    mapped · in place, through the graph file's memory map
   threads  16 · reads: communities warmed ahead
```

- **NEW `why` line.** Leiden's state grows with the edges (`quotient graphs`) and the
  threads (`community tables`), so `3,072,441 nodes × 3,161 bytes`, which `main` would
  print, is true arithmetic but misleading. Where the state is not per node only, the
  `why` line points to the rows instead.
- `community tables` is per thread: `16 × 218 MB`. That is why the two budgets of a
  refusal differ so much here:

```diff
 >>> g.communities(memory="6GB")
   …
+InsufficientBudget: communities() needs 9.8 GB on 16 threads: 5.7 GB for the
+quotient graphs, 3.5 GB for the community tables (16 × 218 MB) and 0.6 GB for
+the rest; the budget is 6.0 GB.
 
   Ways forward:
     g.communities(memory="7GB")   the smallest budget that works (1 thread)
     g.communities(memory="10GB")  the budget for all 16 threads
 
 Nothing was changed.
```

- **NEW refusal sentence.** P-13's `X for per-node state (n nodes × b bytes)` does not fit
  a state that is mostly per edge and per thread; the sentence names the two largest
  holders with their counts instead.

> **E7 — how `explain` says that an operation is experimental.**
> ★ **B.** A `note` line, as above, that also says what it means for the figures.
> **A.** One word on the `fits` line, and nothing about the figures:
>
> ```diff
>  Plan for communities() on com-orkut.eg — resolution 1, iterations 1, repeatable true
> +  fits     peak 9.8 GB of 40.0 GB budget (default) · experimental
>    …
> ```

## 8. In a notebook

The repr of a `Plan` is the text above. Displayed on its own, it is the plan card of
`notebook.html` (cell 3), which keeps its head, its `Fits` status with the bar, its step
table and its foot. NEW: the card adds the regime under the status, and a **Stages**
table under the steps, one row per holder, grouped by stage, the peak stage open and the
other stages folded (the card can fold; text cannot). For § 1:

| **Plan for `pagerank()`** · nothing has run yet | damping 0.85 · max_iter 100 · precision full · tol 0.000001 |
|---|---|
| **✓ Fits** · peak **172 MB** of the **40.0 GB** budget (default) | the bar, 0.4 % full |
| *NEW:* In memory: the page cache can keep the graph, 39.9 GB free | |

| Stage · holder | Count | Memory |
|---|---|--:|
| ▸ opening | | 71.0 MB |
| ▾ **pagerank, at its peak** | | **172 MB** |
| graph indexes | | 19.2 MB |
| strengths | 3,072,441 × 8 bytes | 24.6 MB |
| ranks | 3,072,441 × 24 bytes | 73.7 MB |
| node sets | | 384 kB |
| partial values | | ≤ 98 kB |
| page rounding | | ≤ 2.1 MB |
| outside the ledger | reserve | 51.5 MB |

A plan decided after counting (§ 5) shows the status **Decided after counting** in the
warning colour, with the bar to 2.1 GB solid and to 9.0 GB hatched past the budget's
mark. A refused plan is the error card of `notebook.html` (cell 7) with the two ways as
two numbered ways forward. After a run the card adds the `measured` rows of
`notebook.html` unchanged.

## 9. Ranges: how a holder with a least and a most is written

`least … most` appears where a holder has a known least: triangles' forward lists, and
Leiden's holders once `f2-29-tight-registry-bounds` gives them one.

> **E4 — the form of a range.**
> ★ **A.** `1.3 GB … 8.1 GB`, and `≤ 481 kB` when no least is known, in the figure column
> (§ 5). `…` is already the form of a range in `everygraph info` (`2024-01-01 …
> 2024-12-31`), and the column stays one figure wide.
> **B.** Words, on lines of their own:
>
> ```diff
> +      forward lists and counters, then the result
> +                                 counted first            up to 8.1 GB
> +                                                       at least 1.3 GB
> +      counts per list position   1 × 481 kB               up to 481 kB
> ```

## Questions for the owner

1. **Stages:** every stage with its holders, always (E3 B ★) — or the holders of the
   peak stage only, the other stages on one line (E3 A)?
2. **Budget origin:** `(default)` at the end of the `fits` line (E1 A ★) — or a separate
   `budget` line, as in the plan block of a run (E1 B)?
3. **Ranges:** `1.3 GB … 8.1 GB` and `≤ 481 kB` (E4 A ★) — or `up to 8.1 GB` / `at least
   1.3 GB` in words (E4 B)?
4. **A plan decided after counting:** two lines that say what is counted (E5 B ★) — or
   one line, as `main` prints it now (E5 A)?
5. **Experimental:** a `note` line that says the figures are upper bounds (E7 B ★) — or
   one word, `experimental`, on the `fits` line (E7 A)?
