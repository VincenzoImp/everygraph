---
title: Long kernels resume after a stop from their last iteration or level boundary, with the same bits
milestone: 0.x · Scale
labels: type:feature, area:engine, P1, risk:medium, size:M, later
---
**Goal.** A PageRank, label propagation or Leiden run of hours that is stopped or killed continues from its last snapshot inside the phase, not from the phase's start, and gives the same bits as an uninterrupted run, under another thread count and budget.

**Context**
- The unit of resumption in 0.1 is the phase (`docs/ux-contract.md` R-1): a stopped kernel starts its phase again. At 10^11 edges one phase of PageRank is hours (r8 L13). {{#m9-18-map-pipeline-resume}} resumes the map phases (hierarchy subtrees, tile ranges); no issue resumes a kernel.
- r8 § 6 (`docs/research/review-2026-12/r8-scale/synthesis.md`): monotone fixpoints with a unique answer (min-label WCC, BFS levels, SSSP, k-core) may resume from any saved or partial state; order-sensitive kernels (PageRank, Leiden, label propagation) need the exact state at an iteration or level boundary, n·w bytes written sequentially (Friendster f64 state about 0.5 GB, arithmetic). The interval τ ≈ √(2δM) − δ (Young 1974, Daly 2006, both read in full); M is a guess on a desktop, so a fixed default plus "always at a phase end". Never every iteration.
- Seeds must be functions of position (iteration or level, node range), never of time (Pregel § 4.2), which D14 already requires. The fingerprint needs a code version per operation; today one `VERSION` covers every operation (audit).
- In the external regime resume is free: DFOGraph never overwrites state blocks (r8 § 6).

**Design.** Each long phase declares its resume class in its registry entry. Snapshots of the per-node state at iteration or level boundaries, at Daly's interval with a fixed default, written as scratch sections of the job (`docs/ux-contract.md` § 5.3), keyed by the job's fingerprint with a code version per operation. A resumed run reads the snapshot, checks it against the fingerprint, and continues.

**Acceptance criteria**
- [ ] Each registry entry with a long phase declares its resume class; the fingerprint carries a code version per operation.
- [ ] `kill -9` at random points of PageRank and Leiden on Friendster, then a run under another thread count and budget: the result hash equals an uninterrupted run's (r8 § 6, item d).
- [ ] The snapshot's cost (bytes written, time as a ratio to the run) recorded at the default interval (exploratory).
- [ ] `docs/ux-contract.md` R-1 is amended for resume inside a phase, with its words, through a preview first.

**Depends on** {{#m8-08-release}}, {{#x-scale-02-external-node-state}}
