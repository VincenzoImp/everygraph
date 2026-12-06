---
title: The viewer is checked on WebKit and on an integrated GPU and Apple silicon
milestone: 0.2 · Queries and the live map
labels: type:infra, area:viewer, P2, risk:medium, size:S, later
---
**Goal.** The viewer's frame times, caps and accessibility probes are confirmed on the browsers and hardware that 0.1 could not reach: WebKit (Safari), an integrated GPU and Apple silicon.

**Context**
- {{#m5-11-perf-accessibility}} runs Chromium and Firefox headless, with WebKit through Playwright only if its libraries are present on this host, "otherwise after 0.1"; a real integrated-GPU or Apple-silicon machine is "advisable after 0.1 (owner's hardware)". The software-renderer caps (`design/DECISIONS.md`, "The viewer without a usable GPU") were measured on SwiftShader only: "Integrated GPUs, Apple silicon and Safari were not available".
- ADR 0018 names the viewer on an integrated GPU, Firefox and Safari among what closes it.
- Free GitHub-hosted macOS runners have Apple silicon and Safari, but no GPU acceleration in a headless session; a real machine is the owner's hardware (CLAUDE.md § 8).

**Acceptance criteria**
- [ ] The scripted sessions of {{#m5-11-perf-accessibility}} run in Playwright's WebKit (on a macOS runner if this host lacks its libraries); frame times, caps and the probe results are in a result file.
- [ ] On an integrated GPU and on Apple silicon (the owner's hardware, or a named machine): frame times and the caps of "The viewer without a usable GPU" confirmed or changed, with a `design/DECISIONS.md` row if they change.

**Depends on** {{#m5-11-perf-accessibility}}
