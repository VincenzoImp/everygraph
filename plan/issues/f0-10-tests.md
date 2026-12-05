---
title: Test audit of the product crates: mutants, property and oracle tests, tests where they belong
milestone: F0 · Rework to the new design
labels: type:infra, area:foundations, P0, risk:low, size:L
---
**Goal.** Every test in the product crates that F1 does not rewrite (core, io, format, ingest) can fail. Tests that no mutation can make fail are rewritten or removed. Lists of hand-written cases that check one property become one property or oracle test. Tests live where CLAUDE.md § 6 says.

**Context**
- Test lines today (`tests/` + in-source `tests.rs`, `wc -l` at `45aa0d7c`): format 5,610 + 403; kernels 5,454 + 812; community 4,250 + 452; ingest 890 + 3,101; query 2,195; CLI 1,962; io 1,646; map 1,573; core 168 + 1,475.
- The mutation tooling exists (`tools/mutants.sh`, `.github/workflows/mutants.yml`, CONTRIBUTING.md "Mutation testing"; built by {{#m3-17-cargo-mutants}}). No product crate has had a full audit; the M2 cleanup ({{#m2-31-cleanup-audit}}) planned one for core, format, io and ingest and did not run it.
- REPORT § 6.13 (Tests: "many hand-written cases" → "oracle, metamorphic and property tests; mutation audit removes tests that check nothing"); § 9.1 F0: "with the tests moved to the oracle and property style".
- The oracle's checkers accepted 10 of 10 wrong outputs (r7 E3, `docs/research/review-2026-12/r7-trust/experiments/e3.md`). Certificates that fix that are {{#m3-16-metamorphic-oracle}}'s; this issue does not add new oracles.

**Scope.** Core, io, format and ingest. Kernels, community, the CLI and Python are rewritten in F1 (the registry, the planner, the CLI and Python derived from the registry), so their audit is the mutation audit of the F1 close ({{#f1-12-close}}); map and query are audited at the close of the milestone that changes them. Ingest's `ids/` is audited by {{#f0-07-ingest-ids}} when it lands.

**Design.** Per crate in scope, after the F0 rework of its code:
1. Run `cargo mutants` (`tools/mutants.sh crate CRATE`, or `gh workflow run mutants.yml -f package=CRATE`). Keep each run's `missed.txt`. The py crate's tests are Python (`crates/everygraph-py/tests/`), which cargo-mutants does not run: its audit runs them as the test command, or records why it is skipped.
2. Every surviving mutant: killed by a new or changed test, or explained in the pull request (equivalent mutant, unreachable code to delete).
3. A test that no mutant makes fail is rewritten to check something, or removed.
4. A run of hand-written cases that checks one property becomes one `proptest` or one oracle comparison, where that is shorter and checks more.
5. Tests of public behaviour move to `tests/`; in-source test modules keep only private helpers. Shared helpers (byte generators, temporary files, child-process runners) live once, in a `tests/support` module or a dev-only crate.

One pull request per crate or a few crates together. Tools (bench, oracle plumbing, memtest) are out of scope.

**Acceptance criteria**
- [ ] For core, io, format and ingest (without `ids/`): the `missed.txt` of each run, each surviving mutant killed or explained
- [ ] Test lines per crate before and after; tests removed and added, with the reason for each removal
- [ ] No in-source test module above about 150 lines; no test helper defined twice (`rg` evidence in the pull request)
- [ ] CI time of the pull-request workflow before and after (`gh run view`)

**Depends on** {{#f0-02-one-node-array}}, {{#f0-06-block-cache}}

**Left after the survivors' audit (2026-12).** Every missed mutant of core, io, format and ingest is killed or explained in the pull request of `f0-10-tests-survivors` (its table and the four `missed.txt`). The real gaps below are behaviour no test checks yet; each is small, and none is a known bug. By crate, file and function:
- core: `byte_sink.rs` `<impl ByteSink for &mut S>::sync` (a sync dropped on the way); `par.rs` `FirstFailure::record` (which error wins when several blocks fail at once); `memory/budget.rs` `Budget::within` (an inner budget's `pages`), `Budget::report` (order of an anonymous and a file-backed entry of one purpose).
- io: `sink.rs` `persist` (to a bare file name); `file.rs` `FileSource::is_direct` (of a buffered source); `sys.rs` `same_file` (a locked path replaced meanwhile), `lock_holder` (the holder named in the busy error).
- format: `adjacency/decode.rs` `Adjacency::decode_part` (entry count, byte end and error range after a part), `Adjacency::window` (the `expected` figure), `Batch::is_empty`; `adjacency/events.rs` `AdjacencyEvents::entries`; `adjacency/stats.rs` `AdjacencyStats::check` (one degree class damaged); `adjacency/stream.rs` `out_of_memory`; `columns/check.rs` `Column::check_values` (chunks past `ROWS` rows in a batch), `check_value` (damaged dictionary codes), `check_derived` and `first_after_last` (a pair with first after last), `verify_columns` and `check_column`; `columns/stats.rs` `ColumnStats::is_clean` (a negative minimum), `WideSum::to_f64` and `low_bits_set` (a tie decided by the sticky bit); `columns/write.rs` `check_values` (`u16`/`u32` dictionary codes, decimal256 precision), `write_column` (values of another type or count), `ColumnWriter::finish` (a batch left open); `container/mod.rs` `Codec::is_known`; `container/result.rs` `StoredResult::name`, `is_empty`, `results`, `changed_inputs`; `container/stored.rs` `column_error`, `ResultColumns::column`, `find_columns` (an input changed after storing), `check_result`; `container/write.rs` `copy_section` (a section above `COPY_CHUNK`, or a source without slices), `Writer::poison`, `SectionWriter::is_empty`; `identity.rs` `scan` (the leaves with the digest); `verify.rs` `check_records`, `check_names`, `check_adjacency`.
- ingest: `build/mod.rs` `From<DictionaryError> for BuildError`, `keys` (`InvalidKeys` under refuse), `lists_tuned` (report counts, `order` parameter), `parameters` (`ids` parameter); `build/columns.rs` `Copied::key`, `Out::ty` (`edges` under sum), `clash`; `build/estimate.rs` `Sample::of`, `estimate_for`; `build/fill.rs` `write_spills` (spilled bytes); `build/layout.rs` `Layout::bucket_of` (several buckets per window); `build/rows.rs` `items`, `each_block` (row counts); `build/transpose.rs` `Values::read`, `Reversed::event_of`, `Reversed::each` (unmapped source); `native/job.rs` `Disk::owned` (a writable or foreign root), `now_ns`, `host`, `Manifest::stopped_at`, `file_hash` (files above 1 MiB), `Appender::write`, the accessors `id`, `input`, `kept`, `detail`, `bytes`, `keep_keys`, `keys`, `kept_graph`, the clean-up in `succeed_in_memory`, `leave`, `remove`, `close`, `usable` (a kept file whose hash differs), `others`; `native/mod.rs` `user_root`, `user_root_in` (the fall-back), `canonical` (a file not yet made); `text/decompress.rs` `detect` (a skippable frame first), `error`, `read_bytes` and `frame_end` (frames ruzstd does not write); `text/detect.rs` `detect` (a sample ending inside a line), `guess_delimiter` (exactly half of the lines); `text/mod.rs` `block_bytes`, `piece_rows`, `Tally::rows`; `text/parse.rs` `split_fields` (span of `TextAfterQuote`), `parse_lines` (a line of exactly `max_line` bytes).
- `columns/stats.rs` `compose`: its overflow and subnormal branches cannot be reached by the sums that use it (integers, decimals up to 10^171); delete them or keep them as a defence.
