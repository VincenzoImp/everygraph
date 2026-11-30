---
title: Drive state against drive: is ADR 0026's sustained write rate the drive's or this host's?
milestone: M1 · De-risking lab, round 2
labels: type:experiment, area:bench, P1, risk:low, size:S
---
**Closed by the review of 2026-12.** Scope moved to {{#f1-06-measured-rates}} and {{#f1-09-validation-matrix}}.

The question (is ADR 0026's sustained write rate the drive's or this host's?) no longer needs an answer: the product does not state a drive rate. Ingest measures its write rate during the run and reports bytes written per edge beside it ({{#f1-06-measured-rates}}). The arithmetic of this issue supports that form: on ADR 0026's own numbers, "ingest time ≈ bytes written ÷ sustained write rate" held within 4% at 8 and 32 GB budgets.

The drive and CPU state of a benchmark row (firmware, file-system fill, time since the last trim, scaling driver and EPP, temperatures) goes into the harness rows with the validation matrix ({{#f1-09-validation-matrix}}). The fixed dates of the old method are dropped.
