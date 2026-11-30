---
id: gunawi-2008-eio
title: "EIO: Error Handling is Occasionally Correct"
authors: Haryadi S. Gunawi, Cindy Rubio-González, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau, Ben Liblit
year: 2008
venue: FAST 2008 (6th USENIX Conference on File and Storage Technologies)
doi: none (USENIX open access; https://www.usenix.org/conference/fast-08/eio-error-handling-occasionally-correct)
record: s2:232ac001bcd047ae90735980c2f913bd0aef9bd9 (DBLP conf/fast/GunawiRAAL08)
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2008-gunawi-eio.pdf sha256:a387702f604b316b632a05aadd80bb74991d14e9147f55f06d9b61613965b3bc
read: partial
read_parts: [abstract, §1, §2 (EDP analysis), §4.1–4.3 (Tables 2 and 4, Fig. 6, examples: journal_recover, nfsd sync)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [rebello-2020-fsync]
---
**Problem and contract.** Do Linux file systems and storage drivers propagate error
codes (EIO, ENOMEM, …) or drop them? Static dataflow analysis (EDP) over Linux 2.6
file systems (51 directories) and 3 storage driver families.

**How it works.** EDP marks where error codes are generated, builds the call graph with
function pointers resolved, and flags "bad calls": a callee that can return an error
whose result the caller does not save.

**Results, with their conditions.** 1153 of the calls that propagate errors (13%) drop
them (abstract). Table 4: read-type calls drop errors 4.3% of the time; write-type calls
(write + sync + wait) 19.6% (sync 29.7%, wait 38.6%, write 13.4%);
`filemap_fdatawait` 75.9%, `filemap_fdatawrite` 63.8%, `sync_blockdev` 71.4%.
Examples: ext3 `journal_recover` ignores EIO from `sync_blockdev`; NFS server `dosync`
drops write failures, so clients never see them. Fig. 6: bad calls are not corner cases
(many callees are ignored consistently).

**Limits.** Static and unsound; some drops may be intentional; Linux 2.6 C code.

**Takeaways for Everygraph.**
1. Rust's `#[must_use]` on `Result` makes a silently dropped error a warning, but
   `let _ =`, `.ok()` and `unwrap_or_default()` still drop it. A grep of non-test code
   in `everygraph-io`, `-format`, `-ingest`, `-cli` (2026-11-30) finds drops only on
   stdout/stderr and `String` writes (e.g. `cli/src/ingest.rs` l. 215, 318: the JSON
   report to stdout). A report written to a full disk through a pipe would be lost
   without an exit code. Small; fix or document.
2. Sync and wait paths are where errors are lost (Table 4). Our error sweep covers them
   (`format/tests/faults.rs`: every op fails once, and the test asserts the error reaches
   the caller: "never in success"). Extend the same sweep to every writer of a durable
   file: spill logs, `table.rs` (`sync_all` l. 375), the egmap writer, and later the
   m2-13 manifest. The map and hierarchy tests already use `Faulty` (community/tests,
   map/tests).
3. Cheapest guard against new drops: clippy `let_underscore_must_use` (restriction lint)
   on the I/O crates.

**Safe claims and do-not-claim.** Safe: "in Linux 2.6 file systems, 19.6% of write/sync/
wait calls dropped error codes vs 4.3% of reads (Gunawi et al. 2008, Table 4)". Do not
apply the rates to Rust code.

**Citation leads.** Rubio-González et al. "Error propagation analysis for file systems"
(PLDI 2009); Prabhakaran et al. IRON (SOSP 2005); Jana et al. EPEx (USENIX Security 2016).

**Decision proposed.** adopt takeaways 2–3; fix the stdout report drop as a small issue.
