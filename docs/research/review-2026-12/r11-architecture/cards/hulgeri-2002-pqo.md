---
id: hulgeri-2002-pqo
title: Parametric Query Optimization for Linear and Piecewise Linear Cost Functions
authors: Arvind Hulgeri, S. Sudarshan
year: 2002
venue: VLDB 2002, pp. 167–178
doi: 10.1016/B978-155860869-6/50023-8
record: Semantic Scholar 630b85d3695f10d2d74b7653c8b2cc4f3ba5d7cc
fulltext: https://www.vldb.org/conf/2002/S06P01.pdf
local: /home/tux/graphlab/papers/r11-architecture/2002-hulgeri-pqo-piecewise.pdf sha256:9bbe850589f1a11809aa842cf12edfff1d38e831833478d76d7c6dbfa2d5e295
read: partial
read_parts: [abstract, §1, §2–3 (Theorems 3.1–3.5), §4–5]
cites: [ioannidis-1992-pqo]
cited_by: [hulgeri-2003-anipqo]
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. With linear costs, regions of optimality are convex and few optimizer calls find
them all (Theorems 3.4–3.5); with piecewise-linear costs, optimizers can carry cost
functions instead of numbers. The paper names "merge-sort when its input becomes bigger
than memory" as a typical discontinuity. **For Everygraph:** our time arms are
piecewise-linear in the budget (`cost.rs:565-569`: work plus reads × (data − room)⁺). Keep
them so on purpose: exact plan diagrams, validity ranges and cliff tests (E1) are then
cheap and provable. **Decision proposed.** adopt as a design rule: cost arms piecewise-
linear in the budget.
