## Gate as built: calibrate delta on one A/A pair, test on the disjoint pair

| calibrate | test | cases | alarms (OUTSIDE) | rate |
|---|---|---|---|---|
| R1 vs R2 | R3a vs R3b | 68 | 37 | 54% |
| R1 vs R3a | R2 vs R3b | 68 | 31 | 46% |
| R1 vs R3b | R2 vs R3a | 68 | 28 | 41% |
| R2 vs R3a | R1 vs R3b | 68 | 34 | 50% |
| R2 vs R3b | R1 vs R3a | 68 | 33 | 49% |
| R3a vs R3b | R1 vs R2 | 68 | 29 | 43% |
| all six | | 408 | 192 | 47% |

Each of the six rows tests one direction of one of the three partitions, so a case
alarms in exactly one direction of each partition unless the two extents tie.

Calibrated delta on R1 vs R2: median 2.4%, min 0.3%, max 66.4% over 68 cases.

| calibrate | test (shares a run) | alarms | rate |
|---|---|---|---|
| R1 vs R2 | R1 vs R3a | 39 of 68 | 57% |
| R1 vs R2 | R1 vs R3b | 39 of 68 | 57% |
| R1 vs R2 | R2 vs R3a | 34 of 68 | 50% |
| R1 vs R2 | R2 vs R3b | 45 of 68 | 66% |

Gate as built, fixed delta 2%, all six A/A pairs: 215 of 408 OUTSIDE (53%).
Gate as built, fixed delta 5%, all six A/A pairs: 98 of 408 OUTSIDE (24%).

## Paired-round rule on the same pseudo-runs (all six A/A pairs)

| delta | cases x pairs | regression | improvement | within | inconclusive | false-alarm rate | Holm, suite-wide alarms (pairs with >= 1) |
|---|---|---|---|---|---|---|---|
| 1% | 396 | 6 | 2 | 47 | 341 | 2.0% | 0 of 6 |
| 2% | 396 | 4 | 2 | 127 | 263 | 1.5% | 0 of 6 |
| 5% | 396 | 0 | 0 | 261 | 135 | 0.0% | 0 of 6 |

Cases that alarmed under the calibrated gate (count over the six tests):
- `ingest-variants/graph=orkut/variant=budget0.25GB/t32`: 3
- `ingest-variants/graph=orkut/variant=gz-inprocess/t32`: 3
- `ingest-friendster/budget=8/t32`: 3
- `kernels-orkut/algo=pr32/t1`: 3
- `kernels-orkut/algo=pr32/t2`: 3
- `kernels-orkut/algo=pr32/t4`: 3
- `kernels-orkut/algo=pr32/t32`: 3
- `kernels-orkut/algo=pr64/t4`: 3
- `kernels-orkut/algo=wcc/t1`: 3
- `kernels-orkut/algo=wcc/t8`: 3
- `kernels-orkut/algo=wcc/t16`: 3
- `kernels-orkut/algo=wcc/t32`: 3
- `kernels-orkut/algo=bfs/t1`: 3
- `kernels-orkut/algo=bfs/t8`: 3
- `kernels-orkut/algo=bfs/t16`: 3
- `kernels-orkut/algo=bfs/t32`: 3
- `kernels-orkut/algo=kcore/t1`: 3
- `kernels-orkut/algo=kcore/t2`: 3
- `kernels-orkut/algo=kcore/t4`: 3
- `kernels-orkut/algo=kcore/t8`: 3
- `kernels-orkut/algo=tc/t4`: 3
- `kernels-orkut/algo=tc/t8`: 3
- `kernels-orkut/algo=tc/t32`: 3
- `probes-orkut/algo=pr32/probe=mmap/t32`: 3
- `probes-orkut/algo=pr32/probe=ids-u64/t32`: 3
- `probes-orkut/algo=pr64/probe=thp-off/t32`: 3
- `probes-orkut/algo=pr64/probe=ids-u64/t32`: 3
- `probes-orkut/algo=pr64/probe=order-random/t32`: 3
- `kernels-friendster/algo=bfs/t32`: 3
- `kernels-friendster/algo=pr32/t32`: 3
- `semiext-pr-friendster/limit=48G/t32`: 3
- `semiext-pr-friendster/limit=8G/t32`: 3
- `mmap-naive-friendster-8g`: 3
- `ingest-variants/graph=orkut/variant=pigz-pipe/t32`: 3
- `kernels-orkut/algo=pr32/t16`: 3
- `kernels-orkut/algo=bfs/t2`: 3
- `kernels-orkut/algo=kcore/t16`: 3
- `kernels-orkut/algo=kcore/t32`: 3
- `probes-orkut/algo=pr32/probe=order-degree/t32`: 3
- `probes-orkut/algo=pr64/probe=mmap/t32`: 3
- `probes-orkut/algo=pr64/probe=order-bfs/t32`: 3
- `kernels-friendster/algo=wcc/t32`: 3
- `mmap-naive-friendster-16g`: 3
- `kernels-orkut/algo=pr32/t8`: 3
- `semiext-wcc-friendster`: 3
- `ingest-text/graph=lj/t32`: 3
- `ingest-text/graph=orkut/t32`: 3
- `ingest-variants/graph=lj/variant=budget0.25GB/t32`: 3
- `ingest-variants/graph=lj/variant=parse-only/t32`: 3
- `ingest-variants/graph=lj/variant=pigz-pipe/t32`: 3
- `ingest-variants/graph=lj/variant=gz-inprocess/t32`: 3
- `ingest-variants/graph=orkut/variant=parse-only/t32`: 3
- `ingest-1thread/graph=lj/t1`: 3
- `ingest-1thread/graph=orkut/t1`: 3
- `ingest-friendster/budget=32/t32`: 3
- `kernels-orkut/algo=pr64/t8`: 3
- `kernels-orkut/algo=pr64/t16`: 3
- `kernels-orkut/algo=wcc/t2`: 3
- `kernels-orkut/algo=bfs/t4`: 3
- `kernels-orkut/algo=pr64/t32`: 2
- `kernels-orkut/algo=wcc/t4`: 2
- `probes-orkut/algo=pr32/probe=thp-off/t32`: 2
- `probes-orkut/algo=pr64/probe=order-degree/t32`: 2
- `semiext-pr-friendster/limit=16G/t32`: 2
- `semiext-pr-friendster/limit=2G/t32`: 2
- `kernels-orkut/algo=tc/t16`: 2
- `probes-orkut/algo=pr32/probe=order-bfs/t32`: 1
