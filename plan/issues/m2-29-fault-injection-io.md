---
title: Fault-injecting ByteSource and ByteSink for tests
milestone: F2 · Engine on every machine
labels: type:infra, area:engine, P1, risk:low, size:S
---
**Why.** Error paths that are never exercised drop errors: Gunawi et al. (FAST'08) found 13% of error-propagating calls dropped in Linux 2.6.15 file systems, 19.6% on sync, wait and write paths. Nothing in the product code makes a write fail with ENOSPC or a read with EIO. The only injection is the container test's `Recording` sink (`crates/everygraph-format/tests/container.rs`): it fails one chosen sink operation (a write, a length change or a sync) with a generic error, and never a read. After a failed `fsync`, ext4 and XFS keep the new data in the page cache and btrfs reverts it, and a retry is useless (Rebello et al., ATC'20). `ByteSource` and `ByteSink` (D2) are already the seam a simulator needs; FoundationDB attributes its record to exactly this style of testing (SIGMOD'21 § 4).

**Scope**
- [x] In a test-support module: a wrapper over any `ByteSource`/`ByteSink`, driven by a seed, that returns `ENOSPC` at the k-th write or `set_len`, `EIO` at the k-th read or sync, a short read, or (for the HTTP source) a transient error; and, after a failed sync, serves either the new bytes (ext4/XFS behaviour) or the old ones (btrfs)
- [x] Swept over every k up to the operation count of a small run for: ingest and its spills ({{#m2-05-text-reader}}, {{#m2-08-csr-build}}), the dictionary build ({{#m2-07-id-mapping}}), the container writer and `compact` (#28, {{#m2-01-container-spec}}), resume manifests ({{#m2-13-preflight-resume}})
- [x] Assertions per k: a typed error; scratch cleaned (`docs/ux-contract.md` C-8, C-9); the previous `.eg` intact; never a "success" after a failed sync
- [x] A count of the error paths each sweep reaches (a `TEST()`-style counter, FoundationDB § 4), reported by the test
- [x] A real ENOSPC on Linux without root, tried once: an unprivileged user namespace with a `size=`-limited tmpfs (`/proc/sys/kernel/unprivileged_userns_clone` is 1 on the lab machine; not tried by the report). On GitHub-hosted runners, `sudo mount -t tmpfs -o size=…`

**Acceptance**
- The sweep runs in seconds to a minute in CI, for every k, on the text reader's spill and the container writer first
- No sweep ends in a panic, a leaked scratch file or a damaged previous file

**Left after PR #212 (2026-11-26).** PR #212 built `everygraph_io::faults` (feature `faults`), swept the container writer, `compact` and the reader over every k (`crates/everygraph-format/tests/faults.rs`), and added a real ENOSPC test on a small tmpfs (`crates/everygraph-io/tests/enospc.rs`). Still open, each with `everygraph_io::faults`:
- [x] The spills of ingest and of the CSR build ({{#m2-05-text-reader}}, {{#m2-08-csr-build}}) and the dictionary build ({{#m2-07-id-mapping}}), with the check that no scratch file is left behind: `crates/everygraph-ingest/tests/faults.rs`, on real scratch files (the plain copy of a compressed input is not swept)
- [x] The `.partial` file of a build: removed after every swept failure (`crates/everygraph-ingest/tests/faults.rs`). The resume manifests and the partial graph are swept by the same test since {{#m2-13-preflight-resume}}, through the job's store
- [x] The `sudo mount -t tmpfs` variant of the ENOSPC test on GitHub-hosted runners, where user namespaces are refused

**Added by the review of 2026-12** (r7 § 4.5, `docs/research/review-2026-12/r7-trust/synthesis.md`; r5 T17, `…/r5-storage/synthesis.md`). Each is a fate the wrapper can produce and a test that sweeps it:
- [x] **Lost synced writes:** a write acknowledged by a successful sync is lost (13 of 15 SSDs lost acknowledged writes under power faults, zheng-2013-ssd). The promise tested is "never a silent mix": the reader reports the damage
- [x] **A lost header write after an acknowledged flush** (r5 T17): today undetected; the test shows what the reader does, and the container specification states it
- [x] **All pairs of pending writes** replayed in `crash_images`, and the double-crash test widened (10 of 11 mid-call bugs needed one replayed write, leblanc-2023-chipmunk)
- [x] **Continuing after a failed sync:** Linux marks the failed pages clean and never writes them (rebello-2020-fsync); `Faulty::sync` must not treat data as durable after a later successful sync
- [x] **An ALICE-style multi-file model** for `persist` and the resume manifests: built by {{#m2-13-preflight-resume}} (`crates/everygraph-ingest/crates/everygraph-ingest/tests/crash.rs`); `everygraph_io::faults::Faults` shares one count over several files

**Feeds.** {{#m2-13-preflight-resume}}, {{#m2-04-arrays-accountant}} (the k-th reservation failure of {{#m3-10-no-oom-ci}} is the same pattern for memory), #28, {{#m8-12-cli-rest}} (C-8).

**Pointers.** `docs/research/sota-testing.md` § 2 ("Devices and errors", "Deterministic simulation"), § 3 (D2 row), § 4 challenge 4; `crates/everygraph-core` (`ByteSource`, `ByteSink`), `crates/everygraph-io`.

**Depends on** {{#m2-02-io-layer}}
