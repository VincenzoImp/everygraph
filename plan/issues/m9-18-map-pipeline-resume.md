---
title: Resume inside the long map phases: hierarchy subtrees and tile ranges
milestone: 0.x · Scale
labels: type:feature, area:map, P2, risk:medium, size:M, later
---
**Goal.** A map build of hours that is interrupted restarts from its last checkpoint inside a phase, not from the phase's start, and gives the same bytes as an uninterrupted build.

**Context**
- Each phase already stores its result in the graph file, so an interrupted build reuses finished phases. A phase that runs for hours (the hierarchy of a 10^10-edge graph, its tiles) restarts from its beginning (r8 L13).
- r8 § 6: monotone fixpoints with a unique answer may resume from any saved state; order-sensitive kernels need the exact state at an iteration or level boundary. The checkpoint interval τ ≈ √(2δM) − δ (Young 1974, Daly 2006, both read in full); M is a guess on a desktop, so a fixed default plus "always at a phase end" is enough, never every iteration.
- Replay needs seeds that are functions of position, not of time (Pregel; r8 § 6).
- Build systems decide reruns by verifying traces: a hash of inputs, options and code version (`mokhov-2018-buildsystems` § 2–4).

**Design**
- Production practice: Pregel's superstep checkpoints; Bazel and Shake's verifying traces.
- Inside a phase, tasks are hierarchy subtrees and tile ranges. Each finished task is stored with a verifying trace (input identity, options, code version); a restart checks traces and skips finished tasks.
- Checkpoints at task ends, with the interval from Daly's rule and a fixed default for M, and always at a phase end.
- Every random draw seeded by position (subtree, tile range), never by time or order of completion.

**Acceptance criteria**
- [ ] A `kill -9` at random points of a map build, then a resume: the final `.egmap` is byte-identical to an uninterrupted build (test over several kill points).
- [ ] A change of input, option or version invalidates the affected tasks only (test).

**Depends on** {{#m5-03-tile-builder}}, {{#m4-07-map-hierarchy}}, {{#m8-08-release}}
