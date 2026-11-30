---
title: Storage probe: the device under btrfs, ZFS and overlayfs, and its read rate
milestone: M3 · Engine and kernels
labels: type:feature, area:engine, P2, risk:low, size:S
---
**Closed by the review of 2026-12.** Dropped: the planner no longer guesses a storage kind or keeps a device constant. It measures the read rate during the first streamed pass (REPORT § 6.7, § 6.8; {{#f1-07-planner-v2}}). The runner probe showed why: on one GitHub runner label the kind came out NVMe in one run and HDD in the next, with 0.41 GB/s measured in both, and one estimate moved 23× (`docs/research/review-2026-12/r11-architecture/experiments/runner-probe.md`). The defect it found, "free_bytes": 0 written for "not known" on macOS and Windows, is {{#f1-10-defects}}'s.
