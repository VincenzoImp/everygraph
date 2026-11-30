---
id: bratus-2017-parser
title: "Curing the Vulnerable Parser: Design Patterns for Secure Input Handling"
authors: Sergey Bratus, Lars Hermerschmidt, Sven M. Hallberg, Michael E. Locasto, Falcon D. Momot, Meredith L. Patterson, Anna Shubina
year: 2017
venue: ";login: The USENIX Magazine 42(1), Spring 2017, pp. 32–39 (magazine, editor-reviewed, not refereed)"
doi: none
record: s2:76032a3c02e77bf979312b5c25d65ba9fc36c8e7 (DBLP journals/usenix-login/BratusHHLMPS17)
fulltext: https://www.usenix.org/system/files/login/articles/login_spring17_08_bratus.pdf
local: /home/tux/graphlab/papers/r7-trust/2017-bratus-vulnerable-parser.pdf sha256:5b260989468af438782058e72400177a6d4993192cb0bfc5facf72650fed0936
read: full
read_parts: [whole article: anti-patterns, Recognizer pattern (Fig. 1), Most Restrictive Input Definition, parser combinators (Hammer, DNP3 example), Unparser pattern (Fig. 2)]
retrieved: 2026-11-30
area: r7-trust
cites: [sassaman-2013-langsec]
cited_by: []
---
**Problem and contract.** Why input-handling code is where exploits live, and three
design patterns that make it predictable: Recognizer, Most Restrictive Input Definition,
Unparser. "Trustworthy input is input with predictable effects."

**How it works.** Anti-patterns named: (1) input too complex to predict; (2) checking
nested structures with regular expressions; (3) **context sensitivity** — nested objects
each with a length field: all lengths must agree with each other and with the message,
"a quadratic number of checks"; Heartbleed (inner length not checked against the record),
GnuTLS CVE-2014-3466 (three nested lengths), OpenSSH 3.3 (option lengths overflowed an
allocation-size integer); (4) transformation before validation (XML entities: "billion
laughs", XXE); (5) the **shotgun parser**, where checks are spread through the code and
logic uses data before it is fully checked. Recognizer pattern (Fig. 1): a parser built
from the grammar accepts or rejects the whole input and only then calls the handler with
typed objects. Most Restrictive Input Definition: subset the format, remove variability.
Parser combinators (Hammer) write the grammar as code; the parser is also the constructor.

**Results, with their conditions.** Experience report (a DNP3 parser), not a measured
study. Counts quoted from keyword searches: 850 XML-related CVEs (216 XXE) vs 96 for JSON;
95 ASN.1 CVEs, 45 BER vs 26 DER.

**Limits.** No evaluation; CVE counts are crude keyword counts; the patterns cost
expressiveness ("you give up attempting to accept arbitrarily complex data").

**Takeaways for Everygraph.**
1. Rule R-recognize (`.eg`, `.egmap`, columns): validate the whole structure that a
   pointer graph depends on before any handler uses it. The container already does this
   for the TOC (spec § 7 list: every entry, name, overlap, provenance index checked before
   trust) and keeps section *content* for `verify` — the boundary is explicit. Test that
   proves it: container fuzz mode 2 asserts `verify` deep and `verify_all` agree
   (`fuzz_targets/container.rs`), i.e. two recognizers accept the same language.
2. Rule R-lengths: every length field is checked against the enclosing length **before**
   it is used (Heartbleed class). `.eg`: names length vs TOC length (done). Parquet (m2-06):
   arrow-rs #6255 (open since 2024) — column-chunk `byte_range` not checked against the
   file; #10921 (arrow-ipc) — a footer block's declared body length is zero-filled
   (44 TB request) before reading. Our wrapper must check every offset+length against the
   file length itself, before calling the crate.
3. Shotgun parsing is the risk in the text reader (options × dialects × compression).
   No change proposed; keep the line cap and typed errors.
Cost: none for rules 1–2 in `.eg`; Parquet wrapper checks are a few lines per field.

**Safe claims and do-not-claim.** Safe: "nested length fields make a format context-
sensitive and are a recurring exploit source (Heartbleed, GnuTLS, OpenSSH examples in
Bratus et al. 2017)". Do not cite the CVE counts as measured rates.

**Citation leads.** Sassaman et al. 2013 (IEEE Systems Journal); Nail (OSDI 2014);
Hammer; Momot et al. "The seven turrets of Babel" (SecDev 2016); LangSec workshop
papers (IEEE S&P workshops 2014–2025); Rust `nom`/`winnow`.

**Decision proposed.** adopt R-recognize and R-lengths as reader rules (doc text in
SECURITY.md or a reader ADR); no tool adoption.
