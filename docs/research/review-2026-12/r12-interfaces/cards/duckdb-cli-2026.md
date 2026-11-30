---
id: duckdb-cli-2026
title: "DuckDB command line: output modes, interruption, and an 'agent mode' for AI coding agents (code)"
authors: DuckDB developers
year: 2026
venue: software (DuckDB HEAD, tools/shell)
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT); tools/shell/shell.cpp:335, 351-371, 695-730, 825-826, 1817-1853, 3405-3535; tools/shell/shell_command_line_option.cpp:351, 366
read: code
read_parts: [the lines above]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
---
**Problem and contract.** How the most used analytical command line renders results for
people, programs and, since November 2026, AI coding agents.

**How it works.**
- Output modes chosen by flag or `.mode`: `duckbox` (default on a terminal: boxed,
  middle rows elided), `csv`, `json`, `jsonlines`, `markdown`, `table`, `box`, `line`,
  `html`, `latex`, `insert`, … (shell.cpp:695-730, 1817-1853).
- Interruption: SIGINT stops the running query and printing stops "after seeing an
  interrupt" (shell.cpp:351-371).
- **Agent mode** (shell.cpp:3405-3535, file last changed 2026-11-26). Detected when
  stdout is not a terminal, no output-mode flag was given, and one of the environment
  markers agents set is present (`AI_AGENT`, `AGENT`, `CLAUDECODE`, `CODEX_*`,
  `CURSOR_AGENT`, `GEMINI_CLI`, `COPILOT_*`); `-agent`/`-no-agent` and `DUCKDB_AGENT_MODE`
  override. It switches to compact markdown tables capped at 1,000 rows / 10,000 bytes /
  500 characters per cell, **"capped, but loudly"**: first and last rows plus a footer with
  the total row count and, when the whole result was read, an order-independent hash;
  errors as JSON on stderr; for queries estimated to read over 1 M rows, an estimate
  line and progress lines on stderr. One line on startup says the mode is on, why, and
  how to turn it off. The code comment gives the reason: "A silent cut (the duckbox's
  dotted middle) is what a reader that cannot ask for more acts on as if it were the
  whole result."

**Results, with their conditions.** None measured.

**Limits.** New and unreleased at the commit read; no evidence yet that agents do better.

**Takeaways for Everygraph.**
- Everygraph's piped form prints every row (api-sketch § 5.3): `everygraph run pagerank
  big.eg | …` in an agent's shell would pour 212 M rows into its context. The
  agent-driven dogfood passes and usability sessions that the project relies on
  (`design/DECISIONS.md`, "Usability, accessibility and hardware checks") are exactly
  this reader. Options: (a) document `--json` (already bounded: first rows,
  `rows_total`, `stored_in`) as the agent interface; (b) adopt DuckDB's detection and
  print a loud, bounded table with the total and where the rest is. Where: m8-12 and
  ux-contract § 2.2 (a fifth rendering). Cost: small for (a), moderate for (b) plus
  golden tests. Test: an agent session that answers a question from a 1 M-row result.
- An order-independent hash in the footer matches Everygraph's result hash (#54) and
  determinism promise; printing it lets a reader confirm two runs agree.
- "Capped, but loudly" is the same principle as api-sketch § 2.5 (results cut short are
  marked in the result itself).

**Safe claims and do-not-claim.** Safe: "DuckDB's CLI detects AI coding agents through
environment variables and caps its output loudly (code, 2026-11)". Do not claim it helps
agents; not measured.

**Citation leads.** r10-users (agents as users); the AGENT/AI_AGENT environment
convention.

**Decision proposed.** experiment (an agent rendering or documented `--json` path, tested
in the next agent-driven dogfood pass).
