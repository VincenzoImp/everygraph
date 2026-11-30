---
id: raasveldt-2018-fair
title: "Fair benchmarking considered difficult: common pitfalls in database performance testing"
authors: Mark Raasveldt, Pedro Holanda, Tim Gubner, Hannes Muehleisen
year: 2018
venue: DBTest '18 (Workshop on Testing Database Systems, with SIGMOD/PODS), pp. 1-6
doi: 10.1145/3209950.3209955
record: crossref:10.1145/3209950.3209955 (s2:754f189ccdcf2b2bed853daebbd58d214c605e1f)
fulltext: https://ir.cwi.nl/pub/27862/27862.pdf (open copy per S2)
local: /home/tux/graphlab/papers/measurement/2018-raasveldt-fair-benchmarking.pdf sha256:61bcd5efe39428c445e61da5cd413c37b55072c230ff34a071a4a01b3c6eae49
read: full
read_parts: [§1-4, pitfalls §3.1-3.8, Fig. 1-3 described in text, Appendix A checklist]
retrieved: 2026-11-30
area: r7-trust
cites: [hoefler-2015-benchmarking, vanderkouwe-2018-crimes]
cited_by: []
---
**Problem and contract.** Common ways in which DBMS speed comparisons become unfair, each
shown with a mock experiment, and a checklist (App. A). Setup: i7-2600K, Fedora 26,
kernel 4.14, GCC 7.3.1; MariaDB, MonetDB, SQLite, PostgreSQL; one thread per system;
median with nonparametric quantile-based 95% CIs (§ 3 setup).

**How it works.** Pitfalls (§ 3): 3.1 non-reproducibility (closed data, "DeWitt clause");
3.2 failure to optimize (debug builds and compiler flags, default configuration - Fig. 2
shows large effects of an unoptimized MonetDB build and of PostgreSQL settings); 3.3
apples vs oranges (a stand-alone program without overflow checks, transactions or
parsing vs a full system); 3.4 overly-specific tuning to a benchmark; 3.5 cold vs hot runs;
3.6 cold vs warm (OS page cache: stop server, drop caches, restart, time one query);
3.7 ignoring preprocessing time (index creation, loading); 3.8 incorrect code (verify
results against a reference).

**Results, with their conditions.** Illustrations, not a survey; the effect sizes come from
their own mock runs (figures; magnitudes not copied here because the numeric labels are not
legible in the text extract). It cites van der Kouwe's 50-paper survey ("various issues
found in 96% of papers").

**Limits.** Short workshop paper; DBMS focus; no statistics on how often each pitfall
changes a published conclusion.

**Takeaways for Everygraph.** Fairness pitfalls our plan still risks (m3-26, m8-03,
bench/README.md "Comparison runners"):
1. 3.2 failure to optimize: references are built without `-march=native` and the native
   variant exists but no case runs it (m3-26 progress). Run both, or state the gap in every
   table. Get maintainer review of each tool's configuration (already planned in m8-03).
2. 3.3 apples vs oranges: Python-wrapped tools (igraph, NetworKit, rustworkx) include
   interpreter and conversion work; we time "the tool's call alone" - say so per row.
   GFQL has no shortest path; rustworkx 2-hop is a Python loop (README already says so).
3. 3.4 overly-specific tuning: our defaults (chunk sizes, thread counts) were tuned on
   lj/orkut/Friendster, the same graphs we report. Add at least one held-out graph per
   family (road, web) that was not used for tuning.
4. 3.5/3.6 cold vs hot: the harness separates warm and cold cases and evicts private copies
   (no drop_caches). Keep cold and hot tables separate in public reports.
5. 3.7 preprocessing: report `.eg` build time next to kernel time for us and the tools'
   load and relabelling time for them (T_l, T_p, T_m of the earlier review's protocol).
6. 3.8 incorrect code: `runners/run.py validate` covers this - keep it mandatory.

**Safe claims and do-not-claim.** Safe: "we follow Raasveldt et al.'s fair-benchmarking
checklist (DBTest 2018), items ...". Do not claim fairness without maintainer sign-off.

**Citation leads.** Gray (ed.), The Benchmark Handbook (O'Neil's checklist, ch. 5);
DeWitt clause discussions; DuckDB/MonetDB benchmarking notes.

**Decision proposed.** adopt the checklist in m8-03; add a held-out tuning-free graph.
