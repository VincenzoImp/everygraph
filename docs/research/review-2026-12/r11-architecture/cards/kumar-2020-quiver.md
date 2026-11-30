---
id: kumar-2020-quiver
title: "Quiver: An Informed Storage Cache for Deep Learning"
authors: Abhishek Vijaya Kumar, Muthian Sivathanu
year: 2020
venue: USENIX FAST 2020, pp. 283–296
doi: none
record: none (API lookups failed)
fulltext: https://www.usenix.org/system/files/fast20-kumar.pdf
local: /home/tux/graphlab/papers/r11-architecture/2020-kumar-quiver.pdf sha256:a8d937f8acacaec013b9829c515bc8e3872207230add73fdaf6097e675726c6f
read: partial
read_parts: [abstract, §2]
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. A partial cache under a new random order each epoch
thrashes; Quiver serves any cached item not yet used in the epoch instead of the one
asked for ("substitutable hits"). For us, the same lesson as cooperative scans: when a
pass is order-free, serve the resident part first. Order-freedom must be a declared
property of the kernel that the planner reads. **Decision proposed.** monitor.
