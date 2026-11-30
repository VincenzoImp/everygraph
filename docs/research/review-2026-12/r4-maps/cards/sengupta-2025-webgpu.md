---
id: sengupta-2025-webgpu
title: "From WebGL to WebGPU: A Reality Check of Browser-Based GPU Acceleration"
authors: Sthitadhi Sengupta, Nan Wu, Matteo Varvello, Krish Jana, Songqing Chen, Bo Han
year: 2025
venue: ACM Internet Measurement Conference (IMC) 2025, pp. 1018–1024
doi: 10.1145/3730567.3764504
record: crossref doi:10.1145/3730567.3764504
fulltext: owner download (CC BY 4.0, 2026-11-30)
local: /home/tux/graphlab/papers/r4-maps/2025-sengupta-webgpu.pdf sha256:b1fb5d14117d47d95a8b175cedc592325c041dbc51f02ed311c749b4b09b657b
code: none found
read: full
read_parts: [§1–§7, Table 1, Figs. 1–4]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Is WebGPU faster than WebGL for general-purpose *compute* in a
browser? Rendering is out of scope.

**How it works.** 16 PolyBench kernels and 2 CHStone functions (SHA-256, AES-128) in C++,
each as CPU, WebGL (fragment shaders) and WebGPU (compute shaders), compiled with
Emscripten to JavaScript and to WebAssembly: six configurations, five input sizes, mean of
5 runs (§3). One machine: Ryzen 9 5900, RTX 3080, Windows 11, Chrome 135, April 2025.

**Results, with their conditions.**
- Fixed setup: about 0.2 s for WebGPU (adapter and device), 0.1 s for WebGL (context)
  (§4.1). So the CPU wins for small inputs; GPU APIs win for large ones.
- Large inputs: WebGPU more than 10% faster than WebGL on some kernels (Covariance, Bicg,
  Doitgen) through workgroup control (§4.2).
- Loops driven from the CPU (Jacobi, heat, FDTD …): WebGPU more than 37% faster, because
  WebGL cannot keep intermediate data on the GPU between iterations (§4.2).
- WebGL lost its context (out of GPU memory) on several large inputs (Fig. 3).
- WebAssembly vs JavaScript matters little once the work is on the GPU (§4.3).

**Limits.** One machine and one browser; compute only; averages of 5 runs without spread;
float32 only.

**Takeaways for Everygraph** (r4 synthesis § 6, rendering stack).
- Nothing here bears on drawing tiles: keep the WebGL 2 core.
- If the viewer ever computes in the browser (client-side filtering, aggregation or layout
  refinement over iterations), use WebGPU compute, not WebGL tricks; budget a 0.2 s
  start-up; keep data on the GPU across iterations.
- WebGL context loss on GPU memory exhaustion is a real failure mode: the viewer's GPU
  caches must be sized to the device and the viewer must handle `webglcontextlost`.
- Where: § 6 note; m5 viewer robustness. Cost: a handler and a cap. Test: force a context
  loss in a Playwright run.

**Safe claims and do-not-claim.** Safe: "on one RTX 3080 in Chrome 135, WebGPU setup cost
about 0.2 s and WebGPU was faster than WebGL for large and loop-driven compute kernels
(§4)". Do not claim anything about rendering speed or other GPUs and browsers.

**Citation leads.** GraphWaGu (Dyken et al. 2022, WebGPU graph layout and rendering);
GL2GPU (WWW 2025).

**Decision proposed.** monitor; adopt the context-loss handling.
