---
id: soilandreyes-2022-rocrate
title: "Packaging research artefacts with RO-Crate"
authors: Stian Soiland-Reyes, Peter Sefton, Mercè Crosas, Leyla Jael Castro, Frederik Coppens, José M. Fernández, Daniel Garijo, Björn Grüning, Marco La Rosa, Simone Leo, Eoghan Ó Carragáin, Marc Portier, Ana Trisovic, RO-Crate Community, Paul Groth, Carole Goble
year: 2022
venue: Data Science 5(2):97–138
doi: 10.3233/DS-210053
arxiv: 2108.06503
record: crossref:10.3233/ds-210053
fulltext: https://arxiv.org/abs/2108.06503 (arXiv copy)
local: /home/tux/graphlab/papers/r10-users/2022-soilandreyes-rocrate.pdf sha256:05460cb6db71e5e4fdecbff58065d508c33b69e0f292c878ab45f40a197ff1d6
read: full
read_parts: [§1–7 in full, Listing 1, Table 1, Figs. 1–4, Appendix A (formalization) read, Appendix B and contributor list skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [lebo-2013-provo]
cited_by: []
---
**Problem and contract.** A light convention to package research artefacts (files,
directories, links) with machine-readable metadata, so others can find, reuse and
reproduce them. It is a specification and community paper. It has no user evaluation;
"simplicity" was "checked and confirmed through an informal community review" (§2.2.5),
and user studies are future work (§7). The arXiv copy read may differ from the journal
version in pagination.

**How it works.**
- An RO-Crate is a directory (the root) with one file `ro-crate-metadata.json` (§2.2.2).
  It may be zipped, put in BagIt or OCFL, or published on the Web.
- The file is JSON-LD in a fixed shape: `@context` pointing to the RO-Crate context, and
  one flat `@graph` array of entities, each with an `@id` (§2.3.1–2.3.2, Listing 1). A
  flat list lets a program treat it as plain JSON and look entities up by `@id`.
- Required, per the paper: a metadata-file descriptor that `conformsTo` the spec version
  and is `about` the root; a root data entity of type `Dataset` with `name`,
  `description`, `datePublished`, and a `license` that is a contextual entity (§2.2.2,
  Appendix A.2). Every contextual entity (person, licence, place) has at least a type and
  a name, so a renderer need not follow links (§2.2.3).
- Data entities (`File`, `Dataset`) are listed under `hasPart`; not every file must be
  listed; checksums and completeness are left to BagIt manifests (§4.2).
- Vocabulary is schema.org through RO-Crate's own context; extensions by profile (§2.2.6).
- Provenance: the planned Workflow Run profile uses "high level Schema.org provenance"
  only at the input/output boundary of the whole run ("Level 1"); detailed W3C PROV
  traces go in separate files described as data entities (§4.1.2). A full PROV bundle
  "might become overwhelming" inside the metadata file (§2.2.6).
- A human-readable HTML preview can be generated from the metadata (ro-crate-html-js,
  §3, §4.3).

**Results, with their conditions.** Adoption evidence only: 19 tools listed in Table 1,
mostly Alpha or Beta, one Release Candidate, as assessed by the authors (§3). Profiles in
use for workflows (WorkflowHub), regulatory submissions (BioCompute Objects), cultural
heritage (PARADISEC, more than 500,000 files in more than 16,000 items, §4.3), data
management plans, and Harvard Dataverse (§4). Community above 50 members in October 2021
(§2.4.3). No measure of effort, error rate, or reproduction success.

**Limits.** Written by the specification's authors; claims of simplicity are not tested
with users. Spec 1.1 at the time; 1.2 with formal profiles was pending (§7). The
"Re-runnable / Repeatable / Reproducible / Reusable" ladder (§5.3) is cited, not studied.
The RO-Crate is a directory convention: metadata embedded inside another format is not a
conforming crate.

**Takeaways for Everygraph.**
1. *Minimal metadata for a shared artefact* (from §2.2.2): name, description, date,
   licence, the software that made it, and what it was made from. `.egmap` metadata
   (`docs/spec/egmap.md` § 2.2) has name, description and attribution; it lacks date,
   licence, engine version, operation and parameters. Minimal design: add optional keys
   `created` (date), `license` (SPDX id given by the user, else absent), `engine`
   (`everygraph x.y.z`), `method` (operation, algorithm version, seed, deterministic).
   The metadata already allows extra keys, so this is a spec point release, not a new
   format. Cost: tens of lines in the writer, a few hundred bytes per file.
2. *RO-Crate-style descriptor, cheaply.* A conforming RO-Crate needs a directory or zip
   with `ro-crate-metadata.json`; Everygraph can write one as a sidecar on request
   (`m.export(..., crate=True)` or a CLI flag) next to the `.egmap`, using the same keys
   mapped to schema.org (`Dataset`, `SoftwareApplication`, a `CreateAction` with
   `instrument` and `result`). Embedding JSON-LD inside the PMTiles metadata would be
   "RO-Crate-shaped" but not RO-Crate; do not call it that. Cost of the sidecar: one
   function, no dependency (plain JSON). Risk: a licence field Everygraph cannot know;
   leave it to the user and say "absent" plainly.
3. *Provenance at the boundary, details elsewhere* (§4.1.2) matches what Everygraph
   should share: the result's cache-key parameters and engine version, not the per-input
   records. Where: an issue next to `m5-15-summary-export`, and the "About this map"
   panel in m5-06.
4. *Privacy with `reveal="summary"`.* Never copy input paths, sizes or mtimes from
   `eg-container.md` § 6 into a shared map (the earlier review warned of this). Also do
   not put the `.eg` graph identity (BLAKE3) in a summary map: anyone who holds a
   candidate graph can recompute it and confirm the source. For a full map it is useful
   (it ties the map to the `.eg`); for a summary map write it only if the user opts in.
Cheapest falsifiable test: write the sidecar for one example map and load it with the
ro-crate-py library listed in Table 1; it either parses as a valid crate or it does not.
Second test, for value: show 3 people a map's "About this map" panel built from these
keys and ask "which graph, which algorithm, which version, when". All four answered in a
minute, or the keys are not enough.

**Safe claims and do-not-claim.** Safe: "RO-Crate requires name, description,
datePublished and a licence on the root entity, in a flat JSON-LD graph (§2.2.2, §2.3)."
Safe: "RO-Crate's workflow-run profile keeps high-level provenance in the metadata and
moves detailed PROV traces to separate files (§4.1.2)." Do not claim that RO-Crate is
proven easy for users or that it improves reproducibility: the paper measures neither.

**Citation leads.** RO-Crate 1.1 provenance page and Workflow Run Crate profile
(forward). CWLProv [35] for PROV-in-a-package. Trisovic et al. on R reproducibility in
Dataverse (author overlap; forward search). BagIt RFC 8493 for checksums.

**Decision proposed.** experiment: add the optional `.egmap` keys and an opt-in RO-Crate
sidecar after 0.1, behind the summary-map privacy rule above; adopt now the rule that no
input path, mtime or graph identity enters a summary map.
