---
id: delta-2026-protocol
title: "Delta Transaction Log Protocol"
authors: The Delta Lake project
year: 2026
venue: specification (delta-io/delta, PROTOCOL.md)
record: github:delta-io/delta@6a62fd86d58eea07a57720a80320b29f1130924e (PROTOCOL.md, 2026-09-30)
fulltext: https://raw.githubusercontent.com/delta-io/delta/master/PROTOCOL.md
local: /home/tux/graphlab/papers/r9-dynamic/web/delta-protocol.md sha256:d9b84610c444852888eaa342c079b9efc1f69df2d533a103f2802aca1712cc7c
code: https://github.com/delta-io/delta @ 6a62fd86 (Apache-2.0)
read: partial
read_parts: [outline; Overview; Delta Table Specification intro; Log Compaction Files; Last Checkpoint; Version Checksum intro; Add File and Remove File (dataChange, tombstones); Action Reconciliation; Deletion Vectors (intro, reader rules); Row Tracking (Row IDs, Row Commit Versions)]
read_scope_note: "partial by choice: every section on versions, log replay, compaction, deletes and row ids was read (continuation round, 2026-11-30); column mapping, catalog-managed tables, CDC, clustering and other table features were not, because no takeaway depends on them"
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** A log of atomic commits (actions `add`, `remove`, metadata)
over immutable Parquet files; a table version is the replay of the log.

**How it works.** A `remove` stays as a tombstone until it expires, so readers of an
older version keep working ("Add File and Remove File"). An action with
`dataChange = false` "only rearranges existing data or adds new statistics" — compaction
is declared as no logical change. *Deletion vectors* mark rows of a data file as deleted
without rewriting it; readers must skip them. *Row tracking* distinguishes a "fresh" row
id (base row id of the file + position; changes when a row is copied, e.g. by OPTIMIZE)
from a "stable" row id (materialized in a hidden column when a row is copied, so it
survives rewrites), plus a row commit version.

**Results, with their conditions.** A specification; no measurements.

**Limits.** Many-writer, object-store design.

**Takeaways for Everygraph.**
- Same two lessons as `iceberg-2026-spec`, from an independent design: (1) a commit that
  only rewrites storage is declared as "no data change", so caches and readers can keep
  using results; (2) positional ids are unstable under compaction, and stability needs
  either "never move rows" or a materialized id. For Everygraph's edge ids, materialize
  them (they already are a stored per-event column when cold columns exist).
- *Deletion vectors = retraction runs in bitmap form.* For Everygraph, a retraction that
  targets specific events could be a per-run bitmap over event offsets, rather than
  negative events; which form to use is m9-04's choice. Reserve only the flag.

**Safe claims and do-not-claim.** Safe: "Delta distinguishes fresh and stable row ids;
only stable ids survive compaction." Do not claim performance properties.

**Citation leads.** Delta Lake VLDB 2020 paper (Armbrust et al.); Lance; Iceberg.

**Continuation read (2026-11-30).** Read in addition: Overview, the table-specification
intro, Log Compaction Files, Last Checkpoint, Version Checksum and Action Reconciliation.
Three points support R1. (1) *A table's history is "a single serial history of atomic
versions, named using contiguous, monotonically-increasing integers"*; the snapshot at a
version is defined by replaying the log up to it (Delta Table Specification; Action
Reconciliation). (2) *Compaction never renumbers.* A log compaction file
`<x>.<y>.compacted.json` and checkpoints only aggregate the actions of a range and may
replace the commit files when reading; the versions x…y and their snapshots are
unchanged (Log Compaction Files). Data-file compaction is a commit with
`dataChange = false`. So the *name* of a state is the version number of the logical
history, never a hash of the physical files: R1's chain plays the same role with a
content-derived name. (3) *The log is append-only*, and an optional version checksum
file per commit lets readers detect non-compliant modifications (Version Checksum File):
the analogue of `verify` checking that merged runs equal the batches they replace, the
protection R1 moves away from the identity. Read in part, by choice: column mapping,
catalog-managed tables and the other table features carry no takeaway.

**Decision proposed.** adopt the lessons as reservations; no code.
