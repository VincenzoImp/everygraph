---
id: papon-2024-phdsym
title: "Enhancing Data Systems Performance by Exploiting SSD Concurrency & Asymmetry"
authors: Tarikul Islam Papon
year: 2024
venue: ICDE 2024 PhD Symposium
doi: 10.1109/ICDE60146.2024.00454
fulltext: https://cs-people.bu.edu/papon/pdfs/paper-icde24-phd-symposium.pdf
local: /home/tux/graphlab/papers/r1-ooc/2024-papon-phdsym.pdf sha256:4374c0ba0f9ae58723bbd5bc9081cdd21aeec0a4a57742cda44805b41c476574
code: none
record: S2:09dbf231c05ea0d1b8e10d13fb8fa75d243393d1
read: full
read_parts: [all 5 pages: §§ I–III and the CAVE summary, Figs. 1–6]
retrieved: 2026-11-30
area: r1-ooc
cites: [papon-2024-cave]
cited_by: []
---
**Problem and contract.** A thesis summary: storage-heavy systems ignore SSD read and write
**concurrency** (k_r, k_w) and **asymmetry** (α, write cost over read cost).

**How it works.** The Parametric I/O model PIO(M, k_r, k_w, α) (§ II). Two uses: ACE, a
buffer-pool manager that writes back k_w dirty pages concurrently when it must evict a dirty
page, evicts only clean pages, and may prefetch concurrently (§ III); and CAVE (card
`papon-2024-cave`).

**Results, with their conditions.** Device parameters measured on their server: Optane
P4800X α = 1.1, k_r = 6, k_w = 5; PCIe P4510 α = 2.8, k_r = 80, k_w = 8; SATA S4610
α = 1.5, k_r = 25, k_w = 9 (§ III-C). ACE in PostgreSQL 11.5: up to 32.1% lower latency on
the P4510; TPC-C mix 1.27–1.32× with four replacement policies; buffer misses up by at most
0.003%, writes by 0.12%. (CAVE's paper reports k_r = 60 for the same P4510; the symposium
text says 80.)

**Limits.** A 5-page summary of other papers; the PIO model and ACE are evaluated in full
elsewhere (ACE: ICDE 2023, not read).

**Takeaways for Everygraph.**
- Our device probe (#263, closed) measures read concurrency; it should also measure **write
  concurrency and asymmetry**, because spill-heavy phases (Leiden's buckets, #60) write.
  Batched concurrent write-back of k_w pages is the cheap lever there. Where: #60, #240.
- The two values of k_r for the same drive model (60 and 80) show that k is a measured
  setting, not a constant: the probe must run on the user's drive.

**Safe claims and do-not-claim.**
- Safe: on their P4510, writing back 8 dirty pages concurrently cut PostgreSQL workload
  latency by up to 32.1%.
- Do not claim: the PIO model's predictions for our drive.

**Citation leads.** ACE (ICDE'23); PIO model (Papon and Athanassoulis, DaMoN'21 / CIDR);
CAVE; ReStore.

**Decision proposed.** small addition to the device probe (k_w, α) when #60 spills in
production.
