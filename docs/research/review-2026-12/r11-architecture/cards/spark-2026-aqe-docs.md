---
id: spark-2026-aqe-docs
title: Spark SQL performance tuning: adaptive query execution (documentation, 4.3.0)
authors: Apache Spark project
year: 2026
venue: spark.apache.org documentation
doi: none
record: https://spark.apache.org/docs/latest/sql-performance-tuning.html
fulltext: https://spark.apache.org/docs/latest/sql-performance-tuning.html
local: /home/tux/graphlab/papers/r11-architecture/2026-spark-sql-performance-tuning-4.3.0.html sha256:56c3360ba2a692d52f99acd1fb1045501f25e77fc4c9e3e242555f5089e23c8e
read: full
read_parts: [the AQE section]
cites: []
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. AQE is on by default since 3.2.0. Each adaptive rule is named, has documented
thresholds (coalescing toward 64 MB; skew when a partition is over 5× the median and over
256 MB) and can be switched off. For Everygraph: every run-time adaptation needs a name,
a threshold in the documentation, and an off switch (`Force` exists for plan-time
choices). **Decision proposed.** monitor.
