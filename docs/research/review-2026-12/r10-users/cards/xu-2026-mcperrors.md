---
id: xu-2026-mcperrors
title: "MCP Error Messages Written for Developers Hurt the Most Capable Agents Most"
authors: Xiaonan Xu, Wenjing Wu
year: 2026
venue: arXiv preprint (v2, 29 Sep 2026), cs.SE
arxiv: 2609.35381
record: openalex:W7214802591 (arXiv API rate-limited)
fulltext: https://arxiv.org/pdf/2609.35381 (v2)
local: /home/tux/graphlab/papers/r10-users/2026-mcperrormessages.pdf sha256:dd898ac1a490d45c67c025fb31d1d351f671cd1357182e9b71b5bff4169ddc45
code: https://github.com/WenJing95/tool-error-text (not read)
read: full
read_parts: [§1–8, Tables 1–6, filter prompt §4.3; references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [mcp-2025-spec]
cited_by: []
---
**Problem and contract.** MCP servers often wrap developer APIs, and their error messages
tell the reader to run a command, edit a config, open a page or wait. An agent that can
only call tools cannot do these. Does the "next step" in an error message help or hurt
such agents? Added on a lead from the area agent.

**How it works.** (1) Survey: 150 most-starred MCP servers using an official SDK, up to 30
error sites each, 3,001 messages, labelled by OpenAI Codex agents with a released codebook
(§3). (2) Experiment: 168 scenarios from BFCL v4 multi-turn tasks (24 per failure type,
7 types), replayed to a failing call, then six error texts per scenario: generic notice,
cause only, correct step (two phrasings), incorrect step (executable, unavailable) (Tables
2–3). Five OpenAI models, reasoning effort high, three samples each, 15,120 trials; agents
have only the task's tools. Success = BFCL state check. 95% intervals by bootstrap over
scenarios (§4.4). (3) A one-sentence prompt that deletes the "what to do" sentences.

**Results, with their conditions.**
- Survey (Table 1): 949 of 3,001 messages give a next step; 477 of these depend on the
  caller. Credential errors: 62 of 67 steps ask for config, web page or terminal. Rate
  limits: 20 of 30 say "wait and retry" without naming the call (§3).
- Expired credentials (Table 4, mean of five models): cause only 82% recovery; cause + a
  terminal command 45%; cause + "Call ticket_login first." 84%; command deleted by the
  filter prompt 82%. The loss from the command grew with model capability: 18 points
  (GPT-5.5) to 69 (GPT-6 Astra, 6% recovery).
- Rate limit (Table 5): "Wait before retrying." 6%; "Wait a few seconds and call <tool>
  again" 88%, at about one extra call (1.42 vs 0.37 calls per trial).
- When the error lies in the agent's own call (wrong unit, missing field, wrong tool,
  missing resource), text hardly mattered: within 4 points of the generic notice (Table 6).
  When the failure is invisible in the call (permission, rate limit), the cause alone left
  most tasks unrecovered: a named repair step was needed (missing permission 53% vs 28%
  for "Please re-authorize").

**Limits.** One model family (OpenAI), BFCL tasks only, one turn. Survey labels from LLM
agents, not people (no agreement figure in the parts read). Preprint; two authors. Model
behaviour may shift with new releases (the paper's own point). The "capable models stop
most" explanation rests on vendor statements, not on a mechanism test.

**Takeaways for Everygraph.**
- m9-02's budgets create exactly the "invisible" failure class: a call that hits a row,
  byte or time limit fails or truncates for a reason the agent cannot see in its own
  arguments. Every budget error and every `truncated: true` must name the next tool call
  ("call `neighbours(node, limit=…, cursor=…)` for the next page", "call
  `region_card(id)` for a summary") rather than a vague hint. Where: m9-02, and
  `docs/ux-contract.md` § 6.1 for MCP and Python messages. Cost small.
- Never put shell commands, config edits or "see the docs at URL" as the only step in an
  MCP error. The Python and CLI messages of `ux-contract` § 6.1 may name commands for
  humans; the MCP layer needs its own wording. Test: replay the m9-02 evaluation with
  forced budget errors; measure recovery with "cause only" vs "cause + named tool call".
- Errors in the agent's own arguments (unknown node id, bad metric name) are mostly
  self-correcting from the cause; a short cause plus the valid choices is enough.

**Safe claims and do-not-claim.** Safe: "naming the tool call to repeat raised recovery on
rate limits from 6% to 88% (Xu and Wu 2026, Table 5, five OpenAI models, BFCL tasks)". Do
not generalize the model ranking to other vendors.

**Citation leads.** RFC 9457 problem details; Anthropic "writing tools for agents" guide;
MCP tool-description defect studies (ref. 15) and REST-wrapping study (ref. 18) in the
paper; BFCL v4.

**Decision proposed.** adopt (error wording rule for m9-02 and the MCP part of
`ux-contract` § 6.1).
