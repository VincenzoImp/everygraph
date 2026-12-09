# Golden transcripts of the command

Written by `tests/all/commands.rs` (`EVERYGRAPH_BLESS=1` writes them again); checked by
`docs/tools/check_transcripts.py`. Times, dates, ages and the sizes of kept
results (the figures of their runs) are masked. The plans count pages of 16 KiB
on every platform.
On a terminal under `TERM=dumb`: no colour.

```console
$ everygraph run pagerank g.eg --top 3
  pagerank     76 iterations                            kept
node   pagerank   rank
c         0.205      1
e         0.204      2
a         0.138      3

3 of 8 rows shown
full result: g.eg (cached) · export with --out pagerank.parquet
```

```console
$ everygraph run bfs g.eg a
4 nodes reached · the farthest 2 hops away

node   distance   parent
a             0        -
b             1        a
c             1        a
i             2        c
d             -        -
e             -        -
f             -        -
h             -        -

8 of 8 rows shown
export with --out bfs.parquet
```

```console
$ everygraph info g.eg
g.eg · 119 kB · created <date> from g.txt

  nodes     8
  edges     6 · undirected · duplicates kept as events · self-loops dropped
  ids       text
  file      generation 1 · 23 sections

  computed so far
    components  <kept> · 3 components · <time> · <date> · <age>
    kcore       <kept> · largest core 2 · <time> · <date> · <age>
    pagerank    <kept> · 76 iterations · <time> · <date> · <age>
```

```console
$ everygraph explain components g.eg --memory 1GB
Plan for components() on g.eg
  fits     peak 18.9 MB of 1.0 GB budget (--memory)
  plan     in memory — the graph fits the memory budget
  known    largest component 4 nodes (50.00%), from components()

  1  read the kept result  memory  32.8 kB

  stages
    opening                                                    18.9 MB
    components                                                 18.9 MB
      graph indexes                                              219 B
      kept result                                            ≤ 32.8 kB
      outside the ledger         reserve                       18.9 MB
    result, at its peak                                        18.9 MB
      graph indexes                                              219 B
      result                                                 ≤ 32.8 kB
      rows                                                      2.1 kB
      outside the ledger         reserve                       18.9 MB

  why      8 nodes × 17 bytes = 136 B of state
           the edges (19 B) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  1 · reads: components read-ahead asked
  measured 1 pass
  elapsed  <time>
Dry run: nothing was written.
  to run it: the same command with run in place of explain
```
