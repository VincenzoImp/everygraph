---
title: Command line: --events as JSON Lines, and the query transcripts
milestone: 0.2 · Queries and the live map
labels: type:feature, area:cli, P2, risk:low, size:S, later
---
**Goal.** A program that drives the command line can follow a long command's progress as it happens, one JSON object per line, as the Python package already can.

**Context**
- The events of a long command already exist as JSON objects (plan, progress, warning, result, error; `docs/ux-contract.md` § 4.6), and Python receives them. The CLI gives one JSON document at the end with `--json`, but no machine-readable progress stream (r12 § 2.7, T8; `docs/ux-contract.md` § 9 item 12).
- ripgrep's `--json` emits JSON Lines; GDAL's unified CLI streams progress (r12 T8).
- `query neighbors`, `query khop` and `query path` come from the registry ({{#f2-07-expose-kernels}}, {{#m7-02-shortest-paths}}); their golden transcripts are not written yet.

**Design**
- Production practice: ripgrep's `--json` lines with a `type` field.
- `--events` on every long command: each event of § 4.6 as one line on standard error (standard output keeps the result), flushed per line, validated by the event schema. It combines with `--json`.
- A result cut short exits with 0 and carries `truncated` (M-10, M-11); `UnknownNode` exits with 6.

**Acceptance criteria**
- [ ] Every line of `--events` validates against the event schema (test over `ingest`, `run`, `map`, `query`), and the last line is the result or the error.
- [ ] A stopped command's last event is the stop event (test with SIGINT).
- [ ] Golden transcripts for `query neighbors|khop|path` pass `docs/tools/check_transcripts.py`.

**Depends on** {{#f2-07-expose-kernels}}, {{#m7-02-shortest-paths}}, {{#m8-12-cli-rest}}, {{#m8-08-release}}

**Design reference.** `docs/ux-contract.md` § 4.6, § 9 item 12; `design/preview/cli.md`.
