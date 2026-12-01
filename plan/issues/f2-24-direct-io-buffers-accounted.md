---
title: Direct-I/O bounce buffers are reserved in the ledger
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:S
---
**Merged into {{#f0-11-close}}.** The two direct-I/O bounce buffers (`io/src/file.rs`, `io/src/sink.rs`) are two of the three `TODO(#416)` buffers that {{#f0-11-close}} already routes through the accountant; the measurement of PR #546's second review (1 MiB per thread for reads, 1 MiB per write) and the acceptance below move there.
