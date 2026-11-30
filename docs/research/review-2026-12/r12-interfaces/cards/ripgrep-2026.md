---
id: ripgrep-2026
title: "ripgrep: exit statuses, closed pipes, JSON Lines output, generated man page and completions (code)"
authors: Andrew Gallant and contributors
year: 2026
venue: software (ripgrep, HEAD)
code: https://github.com/BurntSushi/ripgrep @ 3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f (MIT OR Unlicense)
read: code
read_parts: [crates/core/main.rs:43-100, 129, 214, 264, 333, 341-381; crates/core/flags/defs.rs:2401-2445; crates/printer/src/json.rs:145, 385-450]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: [clig-2026]
---
**Problem and contract.** A widely used Rust command line whose conventions users carry
into other tools.

**How it works.**
- Exit statuses: 0 a match, 1 no match, 2 an error (main.rs:93-100). A broken pipe ends
  with 0 and no message, because Rust ignores SIGPIPE and gets an I/O error instead; the
  code walks the error chain for `BrokenPipe` (main.rs:46-63).
- `--json` streams **JSON Lines**: one object per line with a `type` of `begin`, `match`,
  `context`, `end` or `summary` (json.rs:145, 385-450). Output can be as large as the
  search.
- `--generate man|complete-bash|complete-zsh|complete-fish|complete-powershell|
  complete-nushell` writes the man page and completions from the same flag definitions
  that produce `-h` and `--help` (defs.rs:2401-2445; main.rs:367-381).

**Results, with their conditions.** None measured.

**Limits.** A search tool; its 1 = "nothing found" convention is grep's, not general.

**Takeaways for Everygraph.**
- Closed pipe → 0, quietly: same as `design/DECISIONS.md` "A closed pipe" and
  crates/everygraph-cli/src/table.rs (piped writer). Confirmed practice.
- Everygraph's `--json` prints one bounded document (first rows; the full data by
  `--out`, api-sketch § 5.3). ripgrep streams JSON Lines instead. For results, a bounded
  document plus Parquet is right at graph scale. For **progress**, the CLI exposes no
  machine stream: ux-contract § 9 item 12 says machine-readable progress is the Python
  event stream only, though the events already exist as JSON objects (golden
  transcripts store them one per line, ux-contract § 8). A `--events FILE|-` option
  writing those objects as JSON Lines would serve workflow engines, the desktop shell
  (m9-06) and GUIs without new design. Where: m8-12. Cost: small. Test: the S-1 test
  with the events file validated against the § 4.6 schemas.
- Man page and completions generated from the one definition of the flags: m8-12 plans
  it from `clap`; ripgrep shows a `--generate` subcommand is enough, no build-time step.

**Safe claims and do-not-claim.** Safe: "ripgrep exits 0 on a broken pipe and streams
JSON Lines with --json". Do not claim its exit codes as a standard.

**Citation leads.** clig.dev; the JSON Lines specification; sysexits.h.

**Decision proposed.** experiment (`--events` JSON Lines on the CLI).
