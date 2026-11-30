---
id: iceberg-2026-spec
title: "Apache Iceberg Table Spec (format versions 1–4)"
authors: The Apache Iceberg project
year: 2026
venue: specification (apache/iceberg, format/spec.md)
record: github:apache/iceberg@0ff724da9d835b11de2a472e80ddc45245c4010d (format/spec.md, 2026-11-21)
fulltext: https://raw.githubusercontent.com/apache/iceberg/main/format/spec.md
local: /home/tux/graphlab/papers/r9-dynamic/web/iceberg-spec.md sha256:3dfacf3a154d4ee7d8b5cee91a4505216cf23aa6163b40b1db842dbc457b07d7
code: https://github.com/apache/iceberg @ 0ff724da (Apache-2.0)
read: partial
read_parts: [Overview: optimistic concurrency, sequence numbers, row-level deletes; Row lineage (assignment, example, upgraded tables); Snapshots (fields, operation types); Snapshot row ids; Snapshot references; Retention policy; Deleting files]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** A table format of immutable data files tracked by manifests;
each commit is a snapshot; readers see the snapshot they loaded; writers commit by an
atomic swap of the metadata pointer. Rows are deleted by delete files (deletion vectors
from v3).

**How it works.** Every commit gets a monotonically increasing *sequence number*,
inherited by the files it adds; delete files apply only to data files with a lower
sequence number ("Sequence numbers"). A snapshot records its `operation`: `append`
(files added only), `replace` (files added and removed "without changing table data;
i.e., compaction"), `overwrite`, `delete` ("Snapshots"). *Row lineage* (v3): each row has
a `_row_id`, assigned at its first commit as the data file's `first_row_id` plus the row's
position, and a `_last_updated_sequence_number`; when a row is moved to another file
(compaction), the writer must copy its existing `_row_id`, so ids survive rewrites ("Row
lineage assignment", rules 1–3). Snapshots can be tagged or branched; retention expires
old snapshots, and a file is deleted only when no retained snapshot uses it.

**Results, with their conditions.** A specification; no measurements.

**Limits.** Designed for object stores and many writers; much of it (catalogs, retries)
does not apply to one local file with one writer.

**Takeaways for Everygraph.**
- *Logical vs physical change.* Iceberg marks compaction as `replace`: same data, new
  files. Everygraph's graph identity for a segmented file is BLAKE3 of the manifest
  (eg-container § 6), so a merge or compaction changes the identity and every stored
  result stops being served, although ADR 0028 S4 promises the results do not change.
  Define the identity of a segmented file from the batches (a chain over batch content
  hashes), not from the runs, before segments are specified (see synthesis R1).
- *Stable row ids across compaction.* Everygraph's edge id is "the index in `edges` of
  each stored event" (eg-columns § 4). With appends it must become
  "first edge id of the run + position", assigned once and copied by merges, as Iceberg
  does; otherwise a compaction that drops retracted events, or reorders runs, renumbers
  edges. Also its width: u32 below 2^32 events, u64 from there (ADR 0028) — an append
  that crosses 2^32 changes the type of the whole column unless the width is per run.
  Reserve both rules (synthesis R3).
- *A version clock separate from event time*: sequence numbers ≈ Everygraph's segment
  numbers; "as of batch k" is a different query from "events with time ≤ T".
- *Named snapshots* (tags) would let a map keep its anchor graph readable after
  compaction; not needed now.

**Safe claims and do-not-claim.** Safe: "Iceberg v3 preserves row ids across compaction
by copying them; positional ids are assigned only at first commit." Do not claim Iceberg
is a model for single-file local formats in general.

**Citation leads.** Delta Lake protocol (row tracking, deletion vectors); Lance format
(stable row ids); DuckLake; Hudi.

**Decision proposed.** adopt the three ideas as reservations (identity by batches,
stable edge ids, a version clock); no code now.
