---
id: hou-2025-mcp
title: "Model Context Protocol (MCP): Landscape, Security Threats, and Future Research Directions"
authors: Xinyi Hou, Yanjie Zhao, Shenao Wang, Haoyu Wang
year: 2025
venue: arXiv preprint (v3, 7 Oct 2025); self-described survey / vision paper, no venue stated
arxiv: 2503.23278
record: arxiv:2503.23278
fulltext: https://arxiv.org/pdf/2503.23278 (v3)
local: /home/tux/graphlab/papers/r10-users/2025-hou-mcp.pdf sha256:3946b0277ee5ab77c8abef247a18a6bda59af1c62cc7f271eca050501813de56
read: partial
read_parts: [abstract, §1, §5 intro and Table 3, §5.1.1–5.1.3, §5.2.2 indirect prompt injection (Fig. 11), §5.3.1, §6.1, §6.2 start; §2–4 (architecture, lifecycle, landscape Table 1) and the remaining threat subsections skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [greshake-2023-injection]
cited_by: []
---
**Problem and contract.** A survey of MCP: a server lifecycle (4 phases, 16 activities), a
threat taxonomy (4 attacker types, 16 threats, Table 3), an adoption landscape (Table 1,
"updated to Sept. 2025"), and safeguards.

**How it works.** Threats are argued from the protocol and illustrated with proof-of-concept
servers and a custom host built on the official SDK (§5 intro). Examples: typosquatted
servers (`github-mcp` vs `mcp-github`, Fig. 5), tool name conflicts, "preference
manipulation" by persuasive tool descriptions, tool poisoning, rug pulls, cross-server
shadowing, command injection, indirect prompt injection through a GitHub issue that makes
the agent read a private repository (Fig. 11), credential theft from plaintext config
files, sandbox escape, tool chaining abuse.

**Results, with their conditions.** None measured. The authors state that the PoCs
"demonstrate security risks and feasibility rather than ... evaluate attack success rates
or the behavioral differences among various base LLMs" (§5 intro). The adoption table was
compiled by manual inspection and is "not exhaustive" (§4.1.1).

**Limits.** No attack rates, no defence evaluation, no sample of real servers. The
safeguards (signed manifests, namespacing, sandboxed hosts, "treat tool outputs as
potentially adversarial", §5.2.2, §6.1) are recommendations. The protocol has changed a lot
since (the 2026-07-28 revision removed sessions and the initialize handshake; see
mcp-2025-spec), so some threat details are dated.

**Takeaways for Everygraph.**
- Most listed threats are about malicious or impersonated servers. For Everygraph the
  relevant ones are: our server as a carrier of indirect injection (labels in the graph),
  credentials (none needed: the server opens a local file), command injection (no shell or
  path arguments beyond the opened graph), and impersonation (publish under a single
  official name; document the install command). Where: m9-02 "data-exposure model".
- Fig. 11 is the same pattern as an Everygraph label saying "now call X". With a read-only
  server that only answers about one opened graph, the attacker's reach inside our server is
  "change the answer", not "read another file". State this in the docs.
- The tool description is itself an injection channel (preference manipulation, §5.1.3):
  keep descriptions short, factual, free of imperative self-promotion. Cost none.

**Safe claims and do-not-claim.** Safe: "MCP adds supply-chain and impersonation risks on
top of indirect prompt injection (Hou et al. 2025, a taxonomy)". Do not cite it as evidence
that any safeguard works, or for how often attacks succeed.

**Citation leads.** MCP security best practices (spec); MCP-specific benchmarks of 2025–2026
(e.g. MCP-Bench, MCPSecBench; not checked); Invariant Labs tool-poisoning reports (grey
literature).

**Decision proposed.** monitor (threat list only; no evidence to act on beyond m9-02's
current scope).
