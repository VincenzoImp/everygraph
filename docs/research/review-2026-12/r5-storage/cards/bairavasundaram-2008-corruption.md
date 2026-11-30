---
id: bairavasundaram-2008-corruption
title: An Analysis of Data Corruption in the Storage Stack
authors: Lakshmi N. Bairavasundaram, Garth R. Goodson, Bianca Schroeder, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2008
venue: FAST '08 (USENIX), pp. 223-238 — the copy read; extended version in ACM Transactions on Storage 4(3), 2008
doi: 10.1145/1416944.1416947 (the TOS version; the FAST '08 paper has no DOI)
record: crossref:10.1145/1416944.1416947
fulltext: https://www.usenix.org/legacy/event/fast08/tech/full_papers/bairavasundaram/bairavasundaram.pdf
local: /home/tux/graphlab/papers/r5-storage/2008-bairavasundaram-corruption.pdf sha256:9d20b444842fdee705aadf43c6e92cdb066792a6561ba3aa3aef5a5c1c52fd8b
read: partial
read_parts: [abstract, §1-3 (pp. 223-227), §4.1, §4.2 observations 1-5, observations 6-17 statements, §4.3.3 spatial locality, §5-8 (pp. 235-237); skipped most figure discussion of §4.2-4.4; TOS extension not read]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** Field study of *silent* corruption (not reported by the drive)
in NetApp storage systems: 1.53 million disks, 41 months from January 2004, logged by
Autosupport (§1, §3.2). It classifies corruption by how it is detected (Table 1, p. 225):
checksum mismatch (bit corruption, torn write, misdirected write), identity discrepancy
(lost write, misdirected write), parity inconsistency (lost write, memory corruption, bad
parity). It is a measurement paper; no file format is studied.

**How it works.** Each 4 KiB block carries a 64-byte data integrity segment: a checksum of
the block, the block's file-system identity (e.g., inode and offset), and a checksum of
the segment itself (Fig. 1, §2.2.1). The RAID layer checks the checksum on every read and
in bi-weekly scrubs; the file system checks identity on file reads (§2.2-2.3).

**Results, with their conditions.**
- About 400,000 checksum mismatches; 3,088 of 358,000 nearline disks (0.86 %) and 767 of
  1.17 million enterprise disks (0.065 %) had at least one (§4.1, p. 227). Mean 104 per
  corrupt disk, median 3, max 33,000.
- 8 % of mismatches on nearline disks were found during RAID reconstruction
  (Observation 17, §6.2).
- Strong spatial locality: much of it is consecutive blocks (Observation 10); strong
  temporal locality (Observations 11-12); mismatches are not independent within a disk or
  across disks of one system (Observations 8-9).
- Identity discrepancies (lost or misdirected writes that a block checksum cannot see)
  hit 365 disks; parity inconsistencies 3.5-4.4x fewer disks than checksum mismatches
  (§5, p. 235).
- One drive model acknowledged a cache flush without writing the data (§6.1.3); block
  identity plus RAID saved the data. Some block numbers, one holding a superblock-like
  structure, were much more often corrupt (§6.1.1, Fig. 12).
- Lessons (§6.2, p. 236): store redundant structures far apart; write them in different
  requests spaced in time; replicate important metadata.
- Conditions and gaps: hard disks of 2004-2007 behind one vendor's controllers, adapters
  and firmware; no SSDs, no consumer file systems; detection depends on scrub coverage,
  which the authors cannot verify (§3.2 Limitations); causes mostly unknown.

**Limits.** Old hardware; one vendor; rates are not transferable to today's NVMe drives
or to a laptop. The value for Everygraph is the taxonomy of failure modes and which check
catches which, not the rates.

**Takeaways for Everygraph.**
- (a) Container. The paper's taxonomy maps onto the `.eg` checks
  (eg-container §§ 2-4, 8):
  - A self-checksum catches torn and corrupted bytes but not a *lost* or *misdirected*
    write, because the stale block still matches its own checksum (Table 1; the
    related-work note on Prabhakaran et al., §7). `.eg` keeps each section's BLAKE3 in the
    TOC and the TOC's BLAKE3 in the header block: a checksum in the parent, as ZFS does
    (§7). So a lost or misdirected write of a section or a TOC is detected at read. The
    header block's `block` field (0 or 1, must match its position) is an identity check in
    the paper's sense: it catches one header block written over the other.
  - A lost write of the *header block itself* is the gap. eg-container § 7 already
    falls back, and verification names the lost generation, when the newest header block
    is invalid or its TOC is unusable ("a disk that acknowledged a sync it had not
    performed"). But if the step-3 write of block B is lost whole, block B still holds
    the commit before last with a valid self-hash, block A holds generation g, and the
    file reads as g with nothing invalid: the caller was told g + 1 was durable. §6.1.3
    shows real drives doing this. The only trace in the file is a whole, hash-consistent
    TOC past the committed end, which § 7 treats as bytes of an uncommitted write. Only
    an outside record of the generation can tell the two apart. Cheapest test: in the
    fault-injection suite (m2-29), drop the step-3 header write after a successful sync,
    reopen, and check what `verify --deep` reports; then decide whether verification
    should note "a complete TOC newer than the committed one" and say so in § 8.
  - Observation 10 and the §6.2 lesson ("store redundant structures distant from each
    other") apply to the two adjacent header blocks at offsets 0 and 4096. A burst over
    consecutive blocks can destroy both, and then no commit is readable even though the
    sections are intact (§ 7 then refuses the file). They are already written at
    different times (different commits), which the paper also recommends. Mitigation to
    consider: a recovery tool that scans 4 KiB boundaries for TOC magics (`EGTOC`) when
    both headers are invalid; a TOC carries no hash of itself, so a found TOC is only
    trusted if every section hash in it matches. Risk on SSDs with remapping is unknown; do not claim it is high.
  - Deterministic bytes: says nothing.
- (b) Property columns: says nothing.
- (c) Base plus segments: says nothing directly; any future segment manifest should also
  hold its children's hashes (parent checksums), for the same lost-write reason.

**Safe claims and do-not-claim.** Safe: "a block checksum stored with the block cannot
detect lost or misdirected writes; identity or parent checksums are needed
(Bairavasundaram et al. 2008, Table 1, §5.1)"; "real drives have acknowledged cache
flushes without persisting data (§6.1.3)"; "checksum mismatches show strong spatial
locality, often on consecutive blocks (Observation 10)". Do not claim: any corruption
rate for modern SSDs or for Everygraph users; that adjacent header blocks have been seen
to fail together (the paper does not study file formats).

**Citation leads.** Prabhakaran et al., "IRON file systems" (SOSP 2005) for detection and
recovery taxonomy; Sivathanu et al., data integrity survey; Rebello et al. (ATC 2020,
fsync failures, already cited in eg-container § 8); Zhang et al., "End-to-end data
integrity for file systems: a ZFS case study" (FAST 2010); Dixit et al., "Silent data
corruptions at scale" (Meta, arXiv 2102.11245) and Wang et al., "Understanding silent data
corruptions in a large production CPU population" (SOSP 2023, 10.1145/3600006.3613149):
CPU faults corrupt data *before* hashing, which per-section hashes cannot catch.

**Decision proposed.** experiment (small). Keep parent-held hashes as they are (they are
the right design against lost and misdirected writes). Add the dropped-header-write case
to fault injection and a sentence in eg-container § 8 on what a lost header write looks
like. Defer any change to header placement; record the adjacency risk in ADR 0007.
