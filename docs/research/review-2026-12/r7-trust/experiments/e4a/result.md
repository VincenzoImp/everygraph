| graph | kernel | thread cap | budget step | what | ratio | before | after |
|---|---|---|---|---|---|---|---|
| twitter-sym | pagerank | 8 | 1.38->1.44 GiB | jump > 1.2x (time falls) | 1.97x | Streamed/1t | Streamed/4t |
| twitter-sym | pagerank | 16 | 1.38->1.44 GiB | jump > 1.2x (time falls) | 1.97x | Streamed/1t | Streamed/4t |
| twitter-sym | pagerank | 16 | 7.94->8.00 GiB | jump > 1.2x (time falls) | 1.23x | Streamed/16t | InMemory/16t |
| twitter-sym | wcc | 8 | 1.06->1.12 GiB | jump > 1.2x (time falls) | 1.60x | Streamed/1t | Streamed/4t |
| twitter-sym | wcc | 16 | 1.06->1.12 GiB | jump > 1.2x (time falls) | 1.60x | Streamed/1t | Streamed/4t |
| twitter-sym | wcc | 16 | 7.62->7.69 GiB | jump > 1.2x (time falls) | 1.32x | Streamed/16t | InMemory/16t |
| twitter-sym | bfs | 8 | 1.94->2.00 GiB | jump > 1.2x (time falls) | 2.17x | Streamed/1t | Streamed/3t |
| twitter-sym | bfs | 8 | 2.12->2.19 GiB | jump > 1.2x (time falls) | 1.20x | Streamed/5t | Streamed/7t |
| twitter-sym | bfs | 16 | 1.94->2.00 GiB | jump > 1.2x (time falls) | 2.17x | Streamed/1t | Streamed/3t |
| twitter-sym | bfs | 16 | 2.12->2.19 GiB | jump > 1.2x (time falls) | 1.20x | Streamed/5t | Streamed/7t |
| twitter-sym | kcore | 8 | 2.69->2.75 GiB | jump > 1.2x (time falls) | 1.38x | Mapped/1t | Streamed/2t |
| twitter-sym | kcore | 8 | 2.75->2.81 GiB | jump > 1.2x (time falls) | 1.20x | Streamed/2t | Streamed/3t |
| twitter-sym | kcore | 16 | 2.69->2.75 GiB | jump > 1.2x (time falls) | 1.38x | Mapped/1t | Streamed/2t |
| twitter-sym | kcore | 16 | 2.75->2.81 GiB | jump > 1.2x (time falls) | 1.20x | Streamed/2t | Streamed/3t |

48 series, 14 flagged steps, 27 regime or tier switches between neighbouring budgets.

Per series: smallest budget that fits, regime at 1 GiB, regime and time at 64 GiB, time at the smallest fitting budget / time at 64 GiB.

| graph | kernel | cap | smallest fit (GiB) | regimes in order | t(first fit)/t(64 GiB) |
|---|---|---|---|---|---|
| friendster | bfs | 1 | 2.94 | Streamed/1t from 2.94, InMemory/1t from 12.62 | 1.12 |
| friendster | bfs | 8 | 2.94 | Streamed/8t from 2.94, InMemory/8t from 12.62 | 1.70 |
| friendster | bfs | 16 | 2.94 | Streamed/16t from 2.94, InMemory/16t from 12.62 | 2.26 |
| friendster | kcore | 1 | 3.69 | Streamed/1t from 3.69, InMemory/1t from 13.31 | 1.05 |
| friendster | kcore | 8 | 3.69 | Streamed/8t from 3.69, InMemory/8t from 13.38 | 1.15 |
| friendster | kcore | 16 | 3.69 | Streamed/16t from 3.69, InMemory/16t from 13.38 | 1.21 |
| friendster | pagerank | 1 | 2.12 | Streamed/1t from 2.12, InMemory/1t from 11.81 | 1.46 |
| friendster | pagerank | 8 | 2.12 | Streamed/8t from 2.12, InMemory/8t from 11.81 | 4.06 |
| friendster | pagerank | 16 | 2.12 | Streamed/16t from 2.12, InMemory/16t from 11.81 | 6.77 |
| friendster | wcc | 1 | 1.62 | Streamed/1t from 1.62, InMemory/1t from 11.31 | 1.82 |
| friendster | wcc | 8 | 1.62 | Streamed/8t from 1.62, InMemory/8t from 11.31 | 5.59 |
| friendster | wcc | 16 | 1.62 | Streamed/16t from 1.62, InMemory/16t from 11.31 | 9.17 |
| lj | bfs | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| lj | bfs | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| lj | bfs | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| lj | kcore | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| lj | kcore | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| lj | kcore | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| lj | pagerank | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| lj | pagerank | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| lj | pagerank | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| lj | wcc | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| lj | wcc | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| lj | wcc | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| orkut | bfs | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| orkut | bfs | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| orkut | bfs | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| orkut | kcore | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| orkut | kcore | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| orkut | kcore | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| orkut | pagerank | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| orkut | pagerank | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| orkut | pagerank | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| orkut | wcc | 1 | 1.00 | InMemory/1t from 1.00 | 1.00 |
| orkut | wcc | 8 | 1.00 | InMemory/8t from 1.00 | 1.00 |
| orkut | wcc | 16 | 1.00 | InMemory/16t from 1.00 | 1.00 |
| twitter-sym | bfs | 1 | 1.94 | Streamed/1t from 1.94, InMemory/1t from 8.38 | 1.12 |
| twitter-sym | bfs | 8 | 1.94 | Streamed/1t from 1.94, Streamed/3t from 2.00, Streamed/4t from 2.06, Streamed/5t from 2.12, Streamed/7t from 2.19, Streamed/8t from 2.25, InMemory/8t from 8.50 | 6.49 |
| twitter-sym | bfs | 16 | 1.94 | Streamed/1t from 1.94, Streamed/3t from 2.00, Streamed/4t from 2.06, Streamed/5t from 2.12, Streamed/7t from 2.19, Streamed/8t from 2.25, Streamed/9t from 2.31, Streamed/11t from 2.38, Streamed/12t from 2.44, Streamed/13t from 2.50, Streamed/15t from 2.56, Streamed/16t from 2.62, InMemory/16t from 8.69 | 11.66 |
| twitter-sym | kcore | 1 | 2.69 | Mapped/1t from 2.69, Streamed/1t from 2.75, InMemory/1t from 9.12 | 1.05 |
| twitter-sym | kcore | 8 | 2.69 | Mapped/1t from 2.69, Streamed/2t from 2.75, Streamed/3t from 2.81, Streamed/4t from 2.88, Streamed/6t from 2.94, Streamed/7t from 3.00, Streamed/8t from 3.06, InMemory/8t from 9.31 | 2.92 |
| twitter-sym | kcore | 16 | 2.69 | Mapped/1t from 2.69, Streamed/2t from 2.75, Streamed/3t from 2.81, Streamed/4t from 2.88, Streamed/6t from 2.94, Streamed/7t from 3.00, Streamed/8t from 3.06, Streamed/10t from 3.12, Streamed/11t from 3.19, Streamed/12t from 3.25, Streamed/14t from 3.31, Streamed/15t from 3.38, Streamed/16t from 3.44, InMemory/16t from 9.50 | 4.11 |
| twitter-sym | pagerank | 1 | 1.38 | Streamed/1t from 1.38, InMemory/1t from 7.81 | 1.46 |
| twitter-sym | pagerank | 8 | 1.38 | Streamed/1t from 1.38, Streamed/4t from 1.44, Streamed/7t from 1.50, Streamed/8t from 1.56, InMemory/8t from 7.88 | 9.75 |
| twitter-sym | pagerank | 16 | 1.38 | Streamed/1t from 1.38, Streamed/4t from 1.44, Streamed/7t from 1.50, Streamed/9t from 1.56, Streamed/12t from 1.62, Streamed/15t from 1.69, Streamed/16t from 1.75, InMemory/16t from 8.00 | 18.37 |
| twitter-sym | wcc | 1 | 1.06 | Streamed/1t from 1.06, InMemory/1t from 7.50 | 1.82 |
| twitter-sym | wcc | 8 | 1.06 | Streamed/1t from 1.06, Streamed/4t from 1.12, Streamed/7t from 1.19, Streamed/8t from 1.25, InMemory/8t from 7.56 | 10.21 |
| twitter-sym | wcc | 16 | 1.06 | Streamed/1t from 1.06, Streamed/4t from 1.12, Streamed/7t from 1.19, Streamed/9t from 1.25, Streamed/12t from 1.31, Streamed/15t from 1.38, Streamed/16t from 1.44, InMemory/16t from 7.69 | 18.16 |
