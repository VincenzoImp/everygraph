---
id: mcp-2025-spec
title: "Model Context Protocol specification, revision 2026-07-28 (security sections; compared with 2025-11-25)"
authors: Model Context Protocol maintainers
year: 2026
venue: specification (modelcontextprotocol.io); id kept as mcp-2025-spec as agreed in the cluster
record: url:https://modelcontextprotocol.io/specification/2026-07-28
fulltext: https://modelcontextprotocol.io/specification/2026-07-28.md and the pages listed in local
local: /home/tux/graphlab/papers/r10-users/mcpspec/ specification_2026-07-28.md sha256:3367805038b443c1d2100d683eebe7d582c9cdf3354b4b53cb9e6f11b64dbbb6; specification_2026-07-28_server_tools.md sha256:e4fcffe263254cb7cc6b95854436091a541e77ea88cd53431ab26f9e2429f9b7; specification_2026-07-28_basic_security_best_practices.md sha256:65dfe1b8774e47cb461fa706998a08aa8ae17b1baed5035f9e3be0489bc9c6e7; specification_2026-07-28_basic_transports_streamable-http.md sha256:30ca2d07f890ed66bede3cf6703af5169fe3fa86fb8e06c602c001bd743ce798; specification_2026-07-28_changelog.md sha256:fd286a50738078eb7d8a815b13a547eaa430e4abb517d3989bb25983466da37a; 2025-11-25 HTML pages also saved
read: partial
read_parts: [index "Security and Trust & Safety"; Tools: user interaction model, Tool, Tool Result, Resource Links, Structured Content, Output Schema, Error Handling, Security Considerations; Security Best Practices: Local MCP Server Compromise (other sections are OAuth, listed only); Streamable HTTP security warning; changelog 2026-07-28]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** The normative text an Everygraph MCP server must follow. The
latest revision is 2026-07-28 (the site's version menu, 2026-11-30); m9-02 was written
against older revisions.

**How it works (what it requires).**
- Tools are "model-controlled". There SHOULD always be a human able to deny tool calls;
  hosts must get consent before invoking tools (Tools, User Interaction Model; index, Key
  Principles).
- Servers MUST validate all tool inputs, implement access controls, rate limit tool
  invocations, and sanitize tool outputs. Clients SHOULD validate tool results before
  passing them to the LLM, implement timeouts, show tool inputs, log tool use (Tools,
  Security Considerations).
- Tool annotations (e.g. read-only hints) MUST be treated as untrusted by clients unless
  the server is trusted (Tools, Tool).
- Results: `content` (text, image, resource links, embedded resources) and
  `structuredContent` (any JSON value); if an `outputSchema` is declared the server MUST
  conform and clients SHOULD validate; a structured result SHOULD also be serialized in a
  text block (Tools, Structured Content, Output Schema). A tool MAY return resource links
  (URIs) (Resource Links).
- Errors: protocol errors (unknown tool, malformed request) vs tool execution errors
  returned with `isError: true` and "actionable feedback that language models can use to
  self-correct"; clients SHOULD pass execution errors to the model (Error Handling).
- Lists are paginated with cursors; servers SHOULD return `tools/list` in a deterministic
  order (changelog minor 3).
- Local servers: use stdio to limit access to the client; if HTTP, require a token or use
  Unix sockets (Security Best Practices, Local MCP Server Compromise). Streamable HTTP:
  servers MUST validate `Origin` (DNS rebinding) and answer 403 if invalid; SHOULD bind to
  127.0.0.1 only; SHOULD authenticate all connections.
- 2026-07-28 removed protocol sessions and the initialize handshake, moved tasks to an
  extension, and deprecated Roots, Sampling and Logging (changelog).

**Results, with their conditions.** A specification: no evidence of effectiveness. "Sanitize
tool outputs" is not defined.

**Limits.** OAuth sections not read (Everygraph's local server needs none). The spec moves
fast (four revisions in 2025–2026); pin a revision.

**Takeaways for Everygraph.**
- m9-02 "loopback HTTP" is not enough: add Origin validation (MUST), a per-session token
  (SHOULD), stdio as the default. Cost small. Test: a request with a foreign Origin gets 403.
- Tool results: return the table as `structuredContent` with an `outputSchema` (columns,
  `truncated`, `total_rows`, `budget_used`), plus a short text rendering. This is the
  spec's own shape for m9-02's "tables with a truncated flag".
- Budget overruns and bad arguments are tool execution errors with `isError: true` and an
  actionable message (what limit, what to change); this matches `ux-contract` § 6.1's error
  pattern.
- "Open this on the map" maps to resource links. Do not use deprecated Sampling.
- "Rate limit tool invocations" (MUST) is a new item for m9-02 beyond per-call budgets.
- Labels: the spec asks servers to "sanitize tool outputs" without a method. A server cannot
  make free text safe (debenedetti-2024-agentdojo); it can cap label length, keep labels in
  their own field, and strip control characters.

**Safe claims and do-not-claim.** Safe: quote the MUST/SHOULD lines with the revision. Do not
claim compliance with "MCP" without a revision number.

**Citation leads.** SEP-2575 (stateless MCP), SEP-2106 (schemas), MRTR pattern page,
pagination page.

**Decision proposed.** adopt (pin 2026-07-28 or later in m9-02; add Origin check, token,
rate limit, structured output with schema, isError messages, resource links).
