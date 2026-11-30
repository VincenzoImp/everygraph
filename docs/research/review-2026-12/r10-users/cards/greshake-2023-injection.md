---
id: greshake-2023-injection
title: "Not What You've Signed Up For: Compromising Real-World LLM-Integrated Applications with Indirect Prompt Injection"
authors: Kai Greshake, Sahar Abdelnabi, Shailesh Mishra, Christoph Endres, Thorsten Holz, Mario Fritz
year: 2023
venue: AISec '23 (16th ACM Workshop on Artificial Intelligence and Security, with CCS 2023)
doi: 10.1145/3605764.3623985
arxiv: 2302.12173
record: crossref:10.1145/3605764.3623985
fulltext: https://arxiv.org/pdf/2302.12173 (v2)
local: /home/tux/graphlab/papers/human-factors/2023-greshake-indirect-prompt-injection.pdf sha256:428e23e8c7e4f89310e113e38d082b3f65548a8b887188ebc536099061800e81
read: partial
read_parts: [abstract, §1, §2, §3 (injection methods, threat taxonomy, Fig. 2–3), §4 setup and key messages, §5 discussion and "mitigations" paragraphs; attack demonstrations §4.x and appendix prompts skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [debenedetti-2024-agentdojo, hou-2025-mcp]
---
**Problem and contract.** LLM applications that retrieve data (web pages, email, code,
documents) mix data and instructions in one context. The paper names this "indirect prompt
injection": an attacker who never talks to the model plants instructions in data the model
will retrieve. It gives a threat taxonomy and demonstrations.

**How it works.** Taxonomy (Fig. 2): injection methods (passive by retrieval, active such as
email, user-driven by copy-paste, hidden by multi-stage fetches, encoding, images); threats
(information gathering, fraud, intrusion, malware, manipulated content, availability).
Demonstrations against Bing Chat (GPT-4), code completion, and synthetic apps built on
text-davinci-003 (LangChain, ReAct) and gpt-4 (plain chat format with tool descriptions).
Tools in the synthetic apps: search, view the current page, read and send email, read
address book, a key-value memory (Fig. 8 persistence).

**Results, with their conditions.** All results are qualitative demonstrations. The authors
say quantifying success rate "can be challenging" in interactive sessions (§5). Their three
remarks: injected instructions steer the model; prompts that the chat interface filters are
not filtered when they arrive indirectly; the model keeps the injection over a session.
Bing Chat "seems to employ additional filtering on the input-output channels without
considering the model's external input" (§5).

**Limits.** No success rates, no counts of trials, no model comparison. 2023 models. Real
products (365 Copilot, ChatGPT plugins) were not tested. Defences are only discussed:
filtering retrieved inputs for instructions and an LLM supervisor that detects attacks. The
authors call a foolproof solution "hard to imagine" and say the efficacy of these defences
"still need[s] to be thoroughly investigated".

**Takeaways for Everygraph.**
- The threat model of m9-02 is right: node labels and properties of a user's graph (wallet
  tags, Telegram channel names, Nostr profiles) are attacker-written text that the agent
  will retrieve. Where: m9-02 data-exposure model. Cost: none to state.
- This paper does not show that any defence works. "Mark labels as untrusted" has no
  evidence here. For measured defences see debenedetti-2024-agentdojo.
- Exfiltration needs a channel. An MCP server that is read-only and has no network or file
  tools removes the "send email" class of harm from the server side; the agent host can
  still have other tools. Test: one injected label in the 30-question set (already planned).

**Safe claims and do-not-claim.** Safe: "retrieved data is an injection channel; labels in a
graph are attacker-controlled text (Greshake et al. 2023)". Do not claim it measured attack
rates or evaluated any defence.

**Citation leads.** Hines et al. 2024 spotlighting (arXiv 2403.14720); Perez and Ribeiro
2022 "Ignore previous prompt"; Kang et al. 2024 programmatic behavior of LLMs; Liu et al.
2023 formalizing prompt injection (arXiv 2310.12815).

**Decision proposed.** adopt (as the threat model already in m9-02), with the note that it
supports the threat only, not a defence.
