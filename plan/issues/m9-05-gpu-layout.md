---
title: Experiment: optional GPU acceleration for layout, native and WebGPU
milestone: Research
labels: type:experiment, area:map, P2, risk:medium, size:M
---
**Goal.** Decide, with measurements, whether an optional GPU path for layout (native and in the browser) is worth its code. The engine never requires a GPU.

**Context**
- Layout is already cheap on CPU (lj in 3.3 s in the lab), so this is not on any critical path. It matters for interactive re-layout of a view.
- The WebGPU line of {{#m9-01-browser-tier}} moved here (audit `issues.md` #108, #112).
- Where a GPU cannot help, by arithmetic (`docs/research/sota-review-2026-11.md` § 5; nothing measured): a graph larger than RAM is bound by the drive; a graph in RAM but larger than VRAM crosses PCIe, below this host's DRAM bandwidth. One case could win: a compressed graph that fits in VRAM (Friendster's compressed store is 10.4 GB, ADR 0029; an RTX 4090 has 24 GB). It needs a GPU Stream VByte decoder.
- WGSL has no f64, so a browser GPU path cannot give our f64 results. CubeCL (one Rust kernel, compiled to CUDA, HIP, Metal, Vulkan or WebGPU) is pre-1.0.

**Design**
- Production practice: cosmos.gl and Graphistry run force layout on the GPU and mark results as interactive.
- A prototype of sibling force solves and leaf placement with `wgpu` (Vulkan, Metal, DX12, WebGPU), behind a feature flag outside the default build.
- Its results are either identical to the CPU layout or marked interactive-only and never stored.

**Acceptance criteria**
- [ ] Interleaved A/B of CPU and GPU layout on lj, orkut and a Friendster-size layout on this host's RTX 4090, and with software rendering (Mesa llvmpipe, SwiftShader) as the lower bound; results files under `lab/`.
- [ ] A go/no-go note. If go, an issue for the product path; if no-go, the prototype is deleted.

**Depends on** {{#m5-01-layout}}, {{#m8-08-release}}
