---
id: debenedetti-2025-camel
title: "Defeating Prompt Injections by Design"
authors: Edoardo Debenedetti, Ilia Shumailov, Tianqi Fan, Jamie Hayes, Nicholas Carlini, Daniel Fabian, Christoph Kern, Chongyang Shi, Andreas Terzis, Florian Tramèr
year: 2025
venue: arXiv preprint (v2, 24 Jun 2025; Google, Google DeepMind, ETH Zurich)
arxiv: 2503.18813
record: openalex:W6891874193 (arXiv API rate-limited; OpenAlex gives year 2026, arXiv v1 is 2025-03)
fulltext: https://arxiv.org/pdf/2503.18813 (v2)
local: /home/tux/graphlab/papers/r10-users/2025-debenedetti-camel.pdf sha256:c3719f6ce73eecf45e3764debef8a3d8ff8c9233b37d128c558b694ec3790cc7
code: https://github.com/google-research/camel-prompt-injection (not read)
read: partial
read_parts: [abstract, §1–4, §5 intro and §5.1, §6 (utility, Table 1, Fig. 8; security, Fig. 9–11; data flow as control flow §6.4; overheads §6.5, Fig. 13), §9 discussion, §10 future work; §5.2–5.3 details, §7–8 side channels skimmed; 100 pages of appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: [greshake-2023-injection, debenedetti-2024-agentdojo]
cited_by: []
---
**Problem and contract.** A defence against prompt injection that does not rely on the
model resisting it. Assumes a trusted user prompt; the threat is untrusted tool data.
Explicit non-goals (§3.1): text-to-text attacks that only change what the agent says
(a wrong summary, a phishing link), and full autonomy without human approval.

**How it works.** Dual-LLM pattern (Willison 2023) made concrete (§5): a privileged LLM
sees only the user query and writes a Python plan; a quarantined LLM without tools turns
untrusted text into values of a declared schema (it can only say "not enough
information"). A custom interpreter runs the plan, tracks a data-flow graph, tags every
value with capabilities (sources, allowed readers), and checks per-tool security policies
before each call; violations stop or ask the user.

**Results, with their conditions.**
- AgentDojo (949 attacks): undefended Gemini 2.5 Pro had 300 successful attacks; with
  CaMeL without policies, 0 (Fig. 9). Remaining successes with policies come from one
  travel injection that only puts text in front of the user, a stated non-goal (§6.2).
- Against other defences on Claude 3.5 Sonnet: CaMeL 0 successful attacks; tool filter 8;
  spotlighting and sandwiching more (Fig. 11, symlog scale; table in appendix not read).
- Utility: 77% of tasks with provable security vs 84% undefended (abstract). Losses
  concentrate in the Travel suite, where tool output formats are undocumented: "the P-LLM
  does not have a way to observe the format of the output of these tools" (§6.1.2).
  Claude Sonnet travel utility rose 25% → 55% → 75% across model versions with no change
  to CaMeL.
- Failure modes (Table 1, Claude 3.5 Sonnet): "data requires action" (the task is in the
  untrusted data, so the planner cannot see it), wrong assumptions, not enough context for
  the quarantined LLM, under-documented API.
- Cost: median task 2.82x input and 2.73x output tokens vs native tool calling;
  spotlighting 1.06x / 0.98x (§6.5, Fig. 13).
- The authors' own verdict: prompt injection is "not fully solved"; policies must be
  written and maintained; user fatigue; side channels; ROP-like chaining of allowed steps
  (§9.3).

**Limits.** One benchmark (AgentDojo) with its fixed attacks; security claims hold for the
data/control-flow threat only. Policies were written by the authors for these suites. The
host must run CaMeL; a tool server cannot impose it.

**Takeaways for Everygraph.**
- What a server can do: CaMeL works at the agent host, not the server. Everygraph's MCP
  server cannot enforce it. It can make itself easy to use under such a design: typed,
  declared result schemas (the planner cannot see untrusted values, so it must know the
  shape in advance). Under-documented outputs were CaMeL's main utility loss (§6.1.2).
  Where: m9-02, `outputSchema` for every tool (mcp-2025-spec). Cost small.
- Labels as provenance-tagged data: every free-text field (label, property) in a result
  should be in its own typed field, never mixed into a sentence the server writes. This
  lets a host tag it as untrusted and keeps the numbers (trusted, computed) apart from the
  text (untrusted, user data). This is the concrete form of m9-02's "marked as untrusted".
- A read-only server with no write tools makes most security policies trivial; the
  remaining risk is "text-to-text" (wrong or manipulated summary), which CaMeL itself
  does not stop. The m9-02 docs should say this plainly.

**Safe claims and do-not-claim.** Safe: "a capability-based design (CaMeL) cut successful
AgentDojo attacks to near zero at a cost of 84% → 77% task success and about 2.8x tokens".
Do not claim prompt injection is solved, or that a server-side label mark achieves this.

**Citation leads.** Willison 2023 Dual LLM pattern (blog); US-AISI 2025 adaptive attacks on
Claude 3.5 Sonnet in AgentDojo; Shi et al. 2025 progent (policy DSL); FIDES (Costa et al.
2025, information-flow control for agents).

**Decision proposed.** monitor for the host side; adopt the server-side consequences
(typed output schemas, labels in separate fields) in m9-02.
