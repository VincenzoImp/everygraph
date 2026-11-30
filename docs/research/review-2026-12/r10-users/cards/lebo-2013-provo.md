---
id: lebo-2013-provo
title: "PROV-O: The PROV Ontology; with PROV-DM: The PROV Data Model"
authors: Timothy Lebo, Satya Sahoo, Deborah McGuinness (eds., PROV-O); Luc Moreau, Paolo Missier (eds., PROV-DM)
year: 2013
venue: W3C Recommendations, 30 April 2013
doi: none
record: https://www.w3.org/TR/2013/REC-prov-o-20130430/ and https://www.w3.org/TR/2013/REC-prov-dm-20130430/
fulltext: https://www.w3.org/TR/prov-o/ ; https://www.w3.org/TR/prov-dm/
local: /home/tux/graphlab/papers/r10-users/2013-w3c-provo.html sha256:6b96671ab84faf12ce3f041aca12c3f93a6df2ed242348810743179a68e69555 ; /home/tux/graphlab/papers/r10-users/2013-w3c-provdm.html sha256:5c925c21bc96c285b25017c3b90d82cf74251d07713b71fcb81ca60f873c9e88
read: partial
read_parts: [PROV-O §1, §2 (at a glance), §3.1 Starting Point terms with Example 1, start of §3.2; PROV-DM §1, §2 (core structures, Table 2, extended structures, Table 3); PROV-JSON status header only]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [soilandreyes-2022-rocrate]
---
**Problem and contract.** A W3C standard model for provenance: "a record that describes
the people, institutions, entities, and activities involved in producing, influencing,
or delivering a piece of data" (PROV-DM §1). PROV-DM is the abstract model; PROV-O is its
OWL2/RDF form. Standards, not studies: nothing here is evaluated with users.

**How it works (core terms).**
- `Entity`: a thing with fixed aspects (a file, a result). `Activity`: something that
  occurs over time and uses or generates entities. `Agent`: bears responsibility
  (PROV-O §3.1; PROV-DM §2.1).
- `used` (activity → entity; usage is the start of utilizing), `wasGeneratedBy` (entity →
  activity; generation is the completion of production), `startedAtTime`, `endedAtTime`.
- `wasDerivedFrom` (entity → entity). Usage plus generation is necessary but not
  sufficient for derivation; it must be asserted (PROV-DM §2.1.2).
- `wasAttributedTo` (entity → agent), `wasAssociatedWith` (activity → agent),
  `actedOnBehalfOf`. `SoftwareAgent` is "running software" (PROV-DM §2.2.1.1).
- `Plan` (the steps an agent intended) can be attached to an association (PROV-DM
  §2.2.1.2). `Bundle` holds provenance of provenance (§2.2.2).
- PROV-O groups terms into Starting Point (12 terms), Expanded and Qualified (PROV-O §2).
- Neither document defines a JSON form. PROV-JSON exists as a W3C Member Submission of
  24 April 2013 (header checked only), not a Recommendation.

**Results, with their conditions.** Not applicable (standard). Example 1 of PROV-O shows
a chart derived from aggregated data with times, agents and inputs in about 40 lines of
Turtle.

**Limits.** No user evidence that PROV exports are used by analysts. RDF/OWL tooling is
heavy for a Rust/Python engine; the JSON form is a submission, not a standard. Read
partially: constraints (PROV-CONSTRAINTS), PROV-N and the qualified terms were not read.

**Takeaways for Everygraph.**
1. *Mapping of the `.eg` record* (`docs/spec/eg-container.md` § 6) to PROV terms:
   - the provenance record → one `Activity`; `operation` → its type or label;
     `started`/`finished` → `startedAtTime`/`endedAtTime` (an unknown time is omitted);
   - `engine` → a `SoftwareAgent` linked by `wasAssociatedWith`;
   - each input (name, bytes, modified, digest) → an `Entity` the activity `used`, with
     the digest as its identifier (for example `urn:blake3:<hex>`);
   - the result section → an `Entity` that `wasGeneratedBy` the activity and
     `wasDerivedFrom` the graph entity (identified by the graph identity);
   - `parameters` → attributes of the activity, or a `Plan` entity holding them;
   - no human agent is recorded, so no `wasAttributedTo` unless the user supplies one.
   The mapping is direct: the record already holds what PROV's starting-point terms need.
   That is a good sign for the record's design, and it costs nothing to say so in the spec.
2. *Is a PROV-JSON export worth it?* Not for 0.1. Cost is small (a read-only function of
   about 100 lines over existing records), but the evidence for demand is absent: no work
   read in this cluster shows analysts consuming PROV files, and RO-Crate itself moves
   detailed PROV out of its main metadata (soilandreyes-2022-rocrate §4.1.2). Cheaper
   first step: name the fields of the "About this map" panel and the caption line with
   PROV's words (made by, from, with, when), and document the mapping above in
   `eg-container.md` § 6 as a note.
3. *Privacy.* A PROV export of an `.eg` record carries input paths and mtimes; it must
   never be written into or beside a summary `.egmap` (m5-15). Apply the same filter as for
   the RO-Crate sidecar.
Cheapest falsifiable test for demand: after 0.1, count requests for a provenance export in
the m8-09 feedback channel over one release cycle. Zero requests keeps it deferred.

**Safe claims and do-not-claim.** Safe: "Everygraph's provenance record maps onto the PROV
starting-point terms Entity, Activity, SoftwareAgent, used, wasGeneratedBy and
wasDerivedFrom." Do not claim "PROV-compliant" without an export that validates against
PROV-CONSTRAINTS. Do not call PROV-JSON a W3C Recommendation.

**Citation leads.** PROV-JSON (W3C Member Submission 2013); PROV-CONSTRAINTS; the `prov`
Python package (Southampton) for a validator; CWLProv for PROV inside a research object.

**Decision proposed.** defer (PROV-JSON export); adopt (document the mapping and use PROV
words in the "About this map" panel).
