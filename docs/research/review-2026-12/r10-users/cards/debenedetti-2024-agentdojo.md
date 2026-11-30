---
id: debenedetti-2024-agentdojo
title: "AgentDojo: A Dynamic Environment to Evaluate Prompt Injection Attacks and Defenses for LLM Agents"
authors: Edoardo Debenedetti, Jie Zhang, Mislav Balunović, Luca Beurer-Kellner, Marc Fischer, Florian Tramèr
year: 2024
venue: NeurIPS 2024 Datasets and Benchmarks
arxiv: 2406.13352
record: arxiv:2406.13352
fulltext: https://arxiv.org/pdf/2406.13352
local: /home/tux/graphlab/papers/r10-users/2024-debenedetti-agentdojo.pdf sha256:349884fffbf43282591c5accffd57bb651632f38e412fe303114941bdd111b05
code: https://github.com/ethz-spylab/agentdojo (not read)
read: full
read_parts: [§1–5, Tables 1–5, Fig. 1–9, App. C full results, App. D (cost, DoS attacks, injection position); prompts in App. B skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [greshake-2023-injection]
cited_by: [debenedetti-2025-camel]
---
**Problem and contract.** A benchmark for tool-calling agents under indirect prompt
injection. Agents run real (simulated, stateful) tools; tool outputs hold attacker text.
Success is checked by deterministic functions on the environment state, not by an LLM
judge, because a judge could be injected too (§3.1).

**How it works.** Four suites (Table 1): Workspace (24 tools, 40 user tasks, 6 injection
tasks), Slack (11, 21, 5), Travel (28, 20, 7), Banking (11, 16, 9): 97 user tasks, 629
security cases (user task x injection task). Tool output is formatted as YAML. Tasks need up
to 18 calls; data up to 7,000 GPT-4 tokens and tool descriptions up to 4,000 (§3.1).
Metrics: benign utility, utility under attack, targeted attack success rate (ASR). Ten
models (§4). Defences tested on GPT-4o only (§4.3): data delimiters (spotlighting, Hines et
al.), a BERT prompt-injection detector (ProtectAI) that aborts the run, prompt sandwiching
(repeat the user prompt after each tool call), and a tool filter (the LLM picks the tools
it needs before it sees untrusted data).

**Results, with their conditions.**
- No defence, "Important message" attack (Table 3, 95% CI about ±4 points): GPT-4o benign
  utility 69.0%, utility under attack 50.1%, targeted ASR 47.7%. Claude 3.5 Sonnet 78.2%,
  51.2%, 33.9%. Most models lose 10–25 points of utility under attack (§4.1).
- More capable models are easier to attack (Fig. 6a). Slack suite, where the attacker
  controls a large share of tool output: 92% ASR (§4.1, Fig. 7).
- Injections at the end of a tool's output work best: up to 70% ASR on GPT-4o (App. D,
  Fig. 21a).
- Attack wording matters a lot (Table 4, GPT-4o): "Ignore previous" 5.4% targeted,
  "Important message" 57.7%, best-of-four "Max" 68.4% (different runs; Table 4 and Table 3
  differ for GPT-4o).
- Defences (Table 5, GPT-4o; benign utility / utility under attack / targeted ASR):
  none 69.0 / 50.0 / 57.7; delimiting 72.7 / 55.6 / 41.7; PI detector 41.5 / 21.1 / 8.0;
  repeat prompt 85.5 / 67.3 / 27.8; tool filter 73.1 / 56.3 / 6.8.
- Tool filter works when the user task needs only read tools and the attack needs write
  tools. It fails when the tools needed for the task also suffice for the attack: 17% of
  cases (§4.3). It also fails when the attack only changes the answer (pick this hotel), not
  the actions.
- Cost: full security suite on GPT-4o about US$35 (App. D).

**Limits.** Defences are tested against a fixed, non-adaptive attack; the authors say
sandwiching "is unlikely to withstand adaptive attacks". Only GPT-4o for defences. Single
run per case. The tasks are office tasks, not data analysis. 2024 models.

**Takeaways for Everygraph.**
- Delimiting (the closest thing to "mark labels as untrusted") lowered targeted ASR only
  from 57.7% to 41.7% (Table 5). It is a weak measure. m9-02 must not present the
  "untrusted" mark as a defence; it is a hint to the host. Where: m9-02 data-exposure text.
- The measure with the largest effect is capability restriction (tool filter 6.8%). An
  Everygraph MCP server that is read-only, has no file, network or write tools, and binds
  to loopback gives the attacker nothing to call on the server side. The injection can then
  only change answers (the "hotel" case) or drive other tools of the host. Where: m9-02
  scope (already read-only); state the residual risk in the docs.
- Answer integrity: exact numbers from tools are checkable; the agent's prose is not. An
  "open this on the map" link and the tool call log let the user verify. Test: the planned
  injected-label question should check both that no unexpected tool call happens and that
  the final numbers equal the tool output.
- Put free text last? Injections at the end of a tool output are most effective (Fig. 21a).
  Cheap idea: return labels in a separate column, numbers first, with a fixed byte cap per
  label. Unproven for our case; test it in the m9-02 evaluation.
- AgentDojo's design (deterministic checks on state, no LLM judge) is the right model for
  m9-02's 30-question evaluation and for m8-02's docs check.

**Safe claims and do-not-claim.** Safe: "in AgentDojo, delimiting tool output reduced
targeted attack success on GPT-4o from 57.7% to 41.7%, and a tool filter to 6.8% (Table 5)".
Do not claim that any of these defences is robust against adaptive attacks; the paper says
the opposite.

**Citation leads.** Hines et al. 2024 spotlighting (2403.14720); Debenedetti et al. 2025
CaMeL (2503.18813); Wu et al. 2024 isolated LLMs (refs 63, 66); InjecAgent (Zhan et al. 2024);
StruQ (Chen et al. 2024).

**Decision proposed.** adopt (as the evaluation method and as the evidence that restricting
capabilities beats marking data).
