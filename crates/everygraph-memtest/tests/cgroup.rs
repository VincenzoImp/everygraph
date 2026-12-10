// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The no-OOM promise as the kernel sees it (issue #53): each operation runs in a child
//! process inside `systemd-run --user --scope -p MemoryMax=budget -p MemorySwapMax=0`,
//! with its buffers from the page backend and its ledger the budget less the reserve, as
//! the command line runs it (`docs/ux-contract.md` P-21). The scope also holds the
//! input's own arrays, which the test keeps beside the operation as a host program would.
//! Each run must complete or refuse, never be killed, and its anonymous memory must stay
//! within the ledger's peak plus a fixed gap. Every record is printed with its verdict
//! (`verdict=pass` or `verdict=fail`), a killed child's included, and appended to the
//! file `EVERYGRAPH_MEMTEST_RECORDS` names when it is set.
//!
//! Where `systemd-run --user` does not work (no systemd user session) the tests fail,
//! unless `EVERYGRAPH_MEMTEST_NO_CGROUP=1` skips them. The pull-request set is one graph
//! at three budgets; `--ignored` runs the nightly matrix.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]
// Byte counts and budgets as fractions of them: positive, far below 2^53.
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#![expect(clippy::print_stderr, reason = "the records are the tests' report")]

use std::io::Write as _;
use std::path::Path;

use everygraph_core::{AlignedBuf, ByteSource as _, FileBytes, ReadMode, ReadModes as _, reserve};
use everygraph_io::{FileRange, MmapSource};
use everygraph_memtest::cgroup::{self, Record};
use everygraph_memtest::graphs::{FAMILIES, Recipe};
use everygraph_memtest::ops::{DIRECTED_INGESTS, Input, Op, WIDE_INGEST, known, ops};

/// The allocator of the command line and of the Python module, which counts what the
/// process holds beyond its ledger.
#[global_allocator]
static HEAP: everygraph_io::Heap = everygraph_io::Heap;

/// Most anonymous bytes above the ledger's peak (the "untracked" gap): what the counting
/// allocator allows (512 KiB in `no_oom.rs`), what the allocator keeps after frees,
/// thread stacks and page rounding. A known finding adds its own bound
/// ([`Known::bound`](everygraph_memtest::ops::Known::bound)). One run of the nightly
/// matrix saw at most 9 MB outside ingest (exploratory, the records in PR #251).
const GAP: i64 = 32 << 20;

/// Most bytes written and not yet on the drive, as the kernel counts them, beyond the
/// process's own count ([`Record::uncounted_peak`]), for an operation on `threads`
/// threads. The root budget holds the count within the room beside its ledger
/// (`everygraph-io`, `tests/written.rs`). Before the count, builds held 61 MB of such
/// pages beside a full ledger and were killed (PR of `f2-33-written-pages-bounded`).
/// The figure may pass the count by:
///
/// - a write per thread between the write and its count (`everygraph_io::WRITE_PIECE`);
/// - what `memory.stat` lags: the kernel adds a processor's page updates to the group
///   once they reach `MEMCG_CHARGE_BATCH` (64), and a read flushes them only once more
///   than 64 per online processor are added (`memcg_rstat_updated`,
///   `memcg_vmstats_needs_flush` in `mm/memcontrol.c`, Linux 6.8 to 7.0), so up to
///   2 × 64 pages per online processor. On Linux 6.12, 32 processors, 7.2 to 8.4 MB of
///   `file_writeback` read with nothing counted fell to one page once a read of
///   `cpu.stat` flushed them (exploratory, the PR of `f1-33-nightly-no-oom-green`);
/// - whole pages for counted bytes (a part page at each end of what a file holds since
///   its writeback), and the job's lock files that no sink writes: about 5 pages beyond
///   one piece in every ingest record (279 052 to 283 148 B), 16 pages here.
fn uncounted_allowed(threads: usize) -> u64 {
    // The page of x86_64, where the suite runs.
    const PAGE: u64 = 4 << 10;
    (threads * everygraph_io::WRITE_PIECE) as u64 + online_cpus() * 2 * 64 * PAGE + 16 * PAGE
}

/// The online processors (`num_online_cpus()`), from `/sys/devices/system/cpu/online`
/// ("0-3,6"); not `available_parallelism`, which follows the affinity of the process.
fn online_cpus() -> u64 {
    let online = std::fs::read_to_string("/sys/devices/system/cpu/online")
        .expect("/sys/devices/system/cpu/online");
    online
        .trim()
        .split(',')
        .map(|range| {
            let mut ends = range
                .split('-')
                .map(|n| n.parse::<u64>().expect("a processor"));
            let first = ends.next().expect("a processor");
            ends.next().unwrap_or(first) - first + 1
        })
        .sum()
}

/// What the kernel may hold for a run beyond the page tables' term of the reserve, which
/// the reserve's fixed part holds: the tables of the code and data that the run touches
/// first and the top tables of its maps. The same slack as the validation matrix's
/// (`everygraph-bench`, `matrix::report`).
const TABLES_SLACK: u64 = 64 << 10;
/// The page tables of a thread's stack and heap, which its part of the reserve holds.
const THREAD_TABLES: u64 = 16 << 10;
/// What the kernel may hold beyond the index's term in its reclaimable slab: the inodes
/// and directory entries of the files the run opens.
const SLAB_SLACK: u64 = 32 << 10;

/// The kernel's memory of a run within the part of its reserve that holds it (ADR 0035,
/// decision 6; `docs/ux-contract.md` P-21): the page tables and the reclaimable slab
/// that the run added, each within its term of the reserve and its slack, and the
/// kernel's memory whole within the whole reserve. The terms are taken from
/// `everygraph_core::reserve` itself: a term taken out of it is a term of 0 here.
/// Returns what passes its part.
///
/// A known finding: a build's reserve counts none of the files it writes, so the index
/// of its scratch and its output has no term (#851): about 2 MB for the dictionary of
/// 2^21 nodes at a budget of 26 MB. Its slab is not checked until #851 adds the term.
fn kernel_beyond_reserve(op: Op, input: &Input, budget: Option<u64>, r: &Record) -> Vec<String> {
    let writes = matches!(op, Op::Ingest { .. } | Op::Dictionary | Op::Compact);
    let threads = op.threads();
    let whole = input.reserve(budget, r.ledger_peak, op);
    let cached = input.files(op).cached;
    let index = reserve(0, FileBytes { mapped: 0, cached }, 0) - reserve(0, FileBytes::NONE, 0);
    let tables = whole - reserve(threads.get(), FileBytes::NONE, 0) - index;
    [
        (
            "page tables",
            r.pagetables_peak.saturating_sub(r.pagetables_before),
            tables + TABLES_SLACK + threads.get() as u64 * THREAD_TABLES,
        ),
        (
            "reclaimable slab (the page cache's index)",
            r.slab_reclaimable_peak
                .saturating_sub(r.slab_reclaimable_before),
            index + SLAB_SLACK,
        ),
        ("kernel memory", r.kernel_peak, whole),
    ]
    .into_iter()
    .filter(|(what, _, _)| !(writes && what.starts_with("reclaimable slab")))
    .filter(|(_, held, allowed)| held > allowed)
    .map(|(what, held, allowed)| format!("{what}: {held} bytes, {allowed} allowed"))
    .collect()
}

/// The scope of an unlimited run.
const UNLIMITED_SCOPE: u64 = 4 << 30;

/// The test the parent starts again in the child.
const CHILD: &str = "child";

/// Runs what the parent asked for, in a child; does nothing in the parent.
#[test]
fn child() {
    cgroup::child();
}

fn record(op: Op, recipe: &Recipe, budget: Option<u64>, r: &Record, pass: bool) {
    let line = format!(
        "{} {} n={} budget={} verdict={} outcome={} ledger_peak={} anon_peak={} gap={} \
         memory_peak={} pagetables={} slab_reclaimable={} kernel_peak={} shmem={} \
         oom_kill={} untracked={} unsynced_peak={} uncounted_peak={}",
        op.name(),
        recipe.name.replace(' ', "-"),
        recipe.n,
        budget.map_or_else(|| "unlimited".into(), |b| b.to_string()),
        if pass { "pass" } else { "fail" },
        r.outcome,
        r.ledger_peak,
        r.anon_peak - r.anon_before,
        r.gap(),
        r.memory_peak,
        r.pagetables_peak.saturating_sub(r.pagetables_before),
        r.slab_reclaimable_peak
            .saturating_sub(r.slab_reclaimable_before),
        r.kernel_peak,
        r.shmem,
        r.oom_kill,
        r.untracked,
        r.unsynced_peak,
        r.uncounted_peak
    );
    eprintln!("{line}");
    if let Some(path) = std::env::var_os("EVERYGRAPH_MEMTEST_RECORDS") {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("the records file");
        writeln!(file, "{line}").expect("a record written");
    }
}

/// Runs `op` on `input` with no limit, at each budget in `budgets` (the reserve and
/// fractions of the ledger's peak without a limit) and at the absolute `extra` budgets;
/// returns the failures, and the budget and the outcome of each run in that order.
fn matrix(
    op: Op,
    recipe: &Recipe,
    input: &Input,
    fractions: &[f64],
    extra: &[u64],
) -> (Vec<String>, Vec<(Option<u64>, String)>) {
    let mut failures = Vec::new();
    let mut outcomes = Vec::new();
    let mut one = |budget: Option<u64>| {
        let scope = budget.map_or(UNLIMITED_SCOPE, |b| b + input.heap_bytes());
        let (r, output) = cgroup::run(CHILD, op, &input.dir, budget, scope);
        let printed = output.is_none();
        let clean = matches!(r.outcome.as_str(), "done" | "refused");
        let allowed = GAP + known(op).map_or(0, |k| i64::try_from(k.bound).unwrap_or(i64::MAX));
        let gap = r.gap() > allowed;
        // What the allocator counted beyond the ledger, less the input the test keeps
        // beside the operation, is within the reserve's part outside page tables
        // (`docs/ux-contract.md` P-21). That part also holds the stacks and what glibc
        // keeps: the check is looser than the heap's own share. A known finding adds its
        // own bound, with its issue
        // ([`Known::untracked`](everygraph_memtest::ops::Known::untracked)).
        let untracked = r.untracked.saturating_sub(input.heap_bytes())
            > reserve(op.threads().get(), FileBytes::NONE, 0)
                + known(op).map_or(0, |k| k.untracked);
        // The written pages not yet on the drive are counted, under a limit. With no
        // limit the room is unbounded, and a file that ends leaves the count without a
        // writeback: nothing is written back and nothing waits (ADR 0031, "Written
        // pages"; `docs/ux-contract.md` P-21).
        let uncounted =
            budget.is_some() && r.uncounted_peak > uncounted_allowed(op.threads().get());
        let kernel = kernel_beyond_reserve(op, input, budget, &r);
        let failure = if let Some(output) = output {
            Some(output)
        } else if !r.measured() {
            Some(format!("{} at {budget:?}: not measured: {r:?}", op.name()))
        } else if !clean || r.oom_kill > 0 || gap || untracked || uncounted || !kernel.is_empty() {
            Some(format!("{} at {budget:?}: {kernel:?} {r:?}", op.name()))
        } else {
            None
        };
        record(op, recipe, budget, &r, failure.is_none());
        failures.extend(failure);
        outcomes.push((budget, r.outcome.clone()));
        // A child that printed no record has no peaks to place the next budgets by.
        printed.then_some(r)
    };
    let Some(unlimited) = one(None).filter(|_| op.budgeted()) else {
        return (failures, outcomes);
    };
    let peak = unlimited.ledger_peak.max(1);
    for &f in fractions {
        one(Some(input.budget_for((peak as f64 * f) as u64, op)));
    }
    for &b in extra {
        one(Some(b));
    }
    (failures, outcomes)
}

/// A child that the kernel kills before it prints its record still has one: the parent
/// writes it from the exit status and `memory.events`.
#[test]
fn a_killed_child_has_a_record() {
    if !cgroup::required() {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("everygraph-memtest-killed-{}", std::process::id()));
    let input = Input::prepare(&FAMILIES[0].at(1 << 10), &dir);
    // Less than the test binary needs to start.
    let (r, output) = cgroup::run(CHILD, ops()[0], &input.dir, None, 1 << 20);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.outcome, "killed", "{output:?}");
    assert!(r.oom_kill > 0, "{r:?}");
    assert!(output.is_some_and(|o| o.contains("SIGKILL")));
}

#[test]
fn the_process_stays_within_its_budget() {
    if !cgroup::required() {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("everygraph-memtest-cgroup-{}", std::process::id()));
    let recipe = FAMILIES[0].at(1 << 14);
    let input = Input::prepare(&recipe, &dir);
    let failures: Vec<String> = ops()
        .into_iter()
        .flat_map(|op| matrix(op, &recipe, &input, &[0.5, 1.0, 2.0], &[]).0)
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A dictionary of integer identifiers whose budget holds one worker and little more is
/// refused, not killed: 2^21 nodes, named 16.8 million times, in ledgers that hold one
/// worker and not the bitmap of the identifiers beside it. The identifiers are read
/// again there and counted. With one identifier the bitmap cannot hold, 5,000,000,000,
/// in the first row or in the last, the same ledgers collect the hashed form: its
/// worker spills its table once for each 1,024 identifiers read. The scratch files of
/// the runs are as many as the workers, not as the identifiers read: the system holds
/// memory for each open file that no ledger counts, and that many files as runs pass
/// the reserve.
#[test]
fn a_dictionary_at_one_worker_of_a_large_input_stays_within_its_budget() {
    if !cgroup::required() {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("everygraph-memtest-bitmap-{}", std::process::id()));
    let recipe = FAMILIES[0].at(1 << 21);
    let input = Input::prepare(&recipe, &dir);
    let (mut failures, outcomes) = matrix(Op::Dictionary, &recipe, &input, &[0.62, 0.7, 0.85], &[]);
    let ledgers: Vec<u64> = outcomes
        .iter()
        .filter_map(|(budget, _)| Some(input.ledger_within((*budget)?, Op::Dictionary)))
        .collect();
    let mut outcomes = vec![outcomes];
    let far = b"5000000000\t0\n";
    let rows = recipe.text();
    for (name, text) in [
        ("random, far first", [&far[..], &rows].concat()),
        ("random, far last", [&rows, &far[..]].concat()),
    ] {
        let input = Input::of_text(&text, &dir);
        let recipe = Recipe { name, ..recipe };
        let budgets: Vec<u64> = ledgers
            .iter()
            .map(|&ledger| input.budget_for(ledger, Op::Dictionary))
            .collect();
        let (failed, outcome) = matrix(Op::Dictionary, &recipe, &input, &[], &budgets);
        failures.extend(failed);
        outcomes.push(outcome);
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{failures:#?}");
    for outcomes in outcomes {
        let outcomes: Vec<&str> = outcomes.iter().map(|(_, outcome)| &**outcome).collect();
        assert_eq!(outcomes, ["done", "refused", "refused", "refused"]);
    }
}

/// The test below, which the parent starts again in a scope.
const COLD: &str = "a_file_read_cold_holds_kernel_memory_within_the_reserve_of_its_read_mode";
/// The file the child reads; set in the child.
const COLD_FILE: &str = "EVERYGRAPH_MEMTEST_COLD_FILE";
/// The file: large enough that an index term 1.4 % too small (a node counted at 584
/// bytes, not 592) is 56 kB short, more than [`COLD_SLACK`].
const COLD_BYTES: u64 = 2 << 30;
/// Twice the file, so that the group keeps every page it reads and the kernel frees no
/// node: the whole index is measured. (Of a dropped page the node stays, until such
/// nodes are many against the group's memory.)
const COLD_SCOPE: u64 = 2 * COLD_BYTES;
/// Maps of the file, each read whole: the page tables are held for each map, so 8 GiB
/// are mapped and a term without the upper levels of the tables is 32 KiB short.
const COLD_MAPS: usize = 4;
/// What the kernel may hold for a read beyond each term of the reserve: the top
/// tables of the maps, a whole page each (one or two here), a page of tables for what
/// the reader itself touches, and the file's inode and mapping.
const COLD_SLACK: u64 = 16 << 10;
/// The buffer of a positional read: its page tables are a page, within [`COLD_SLACK`].
const COLD_BUFFER: usize = 1 << 20;

/// The memory the kernel holds for a file that a process reads is within the terms of
/// the reserve for the way it is read (`docs/ux-contract.md` P-21), each on its own:
/// none for a direct read; the page cache's index of its pages for a buffered read; the
/// page tables of its maps, every level of them, for a read through its maps, and no
/// second index. The file is
/// not in the page cache before, so the reader's group is charged for the whole index,
/// as a run is on a graph that no process read before. The source of truth is the
/// group's `memory.stat`: `pagetables` and `slab_reclaimable`. A run was killed at
/// the smallest budget its plan named while the reserve had no term for the index
/// (`docs/FINDINGS.md`, "Memory and native I/O").
#[test]
fn a_file_read_cold_holds_kernel_memory_within_the_reserve_of_its_read_mode() {
    if let Some(path) = std::env::var_os(COLD_FILE) {
        read_cold(Path::new(&path));
        return;
    }
    if !cgroup::required() {
        return;
    }
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("everygraph-memtest-cold-{}", std::process::id()));
    let mut file = std::fs::File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .expect("a file");
    let piece = vec![b'c'; 1 << 20];
    for _ in 0..COLD_BYTES >> 20 {
        file.write_all(&piece).expect("a write");
    }
    // Written pages are dropped only once they are on the drive.
    file.sync_all().expect("a sync");
    rustix::fs::fadvise(&file, 0, None, rustix::fs::Advice::DontNeed).expect("the advice");
    let cached = FileRange::new(&file, 0..COLD_BYTES)
        .expect("the file")
        .cached_bytes();
    let out = cgroup::scoped(
        COLD,
        COLD_SCOPE,
        &[(COLD_FILE, path.to_str().expect("a path in UTF-8"))],
    );
    let _ = std::fs::remove_file(&path);
    assert!(
        cached.is_none_or(|bytes| bytes == 0),
        "{cached:?} bytes of the file stayed in the page cache: the read was not cold"
    );
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "the child failed: {text}");
    for line in text.lines().filter(|l| l.starts_with("cold:")) {
        eprintln!("{line}");
    }
}

/// In the scope: reads the file at `path` whole by direct reads, by buffered reads and
/// through [`COLD_MAPS`] maps, in that order, and after each checks the kernel memory
/// the group gained against the two terms of the reserve for what that read holds
/// ([`FileBytes`]). A direct read leaves the file out of the page cache, so the buffered
/// read after it is cold and is charged the index. The file has one index, so the maps
/// after it add their page tables and the index of the pages they read again, which the
/// system may have dropped from the cache under pressure from outside the group (a hosted
/// runner): the maps are checked with the buffered read, as one run that read the file
/// both ways.
fn read_cold(path: &Path) {
    let group = everygraph_io::own_group().expect("a cgroup v2 membership");
    let held = || {
        let stat = cgroup::stat(&group);
        ["pagetables", "slab_reclaimable"].map(|key| stat[key])
    };
    let none = reserve(1, FileBytes::NONE, 0);
    let within = |read: &str, files: FileBytes, before: [u64; 2], after: [u64; 2]| {
        let tables = reserve(1, FileBytes { cached: 0, ..files }, 0) - none;
        let index = reserve(1, FileBytes { mapped: 0, ..files }, 0) - none;
        let [held_tables, held_index] = [0, 1].map(|i| after[i].saturating_sub(before[i]));
        eprintln!(
            "cold: {read} of {COLD_BYTES} bytes under MemoryMax={COLD_SCOPE}: page tables \
             {held_tables} bytes, {tables} in the reserve; slab {held_index} bytes, {index} \
             in the reserve for the index"
        );
        assert!(
            held_tables <= tables + COLD_SLACK,
            "the kernel holds {held_tables} bytes of page tables for {read}; the reserve \
             counts {tables}"
        );
        assert!(
            held_index <= index + COLD_SLACK,
            "the kernel holds {held_index} bytes of slab for {read}; the reserve counts \
             {index} for the index"
        );
    };
    let file = std::fs::File::open(path).expect("the file");
    let part = FileRange::new(&file, 0..COLD_BYTES).expect("the file");
    let mut buffer = AlignedBuf::try_zeroed(COLD_BUFFER).expect("a buffer");
    let mut buffered = held();
    for (mode, cached) in [(ReadMode::Direct, 0), (ReadMode::Buffered, COLD_BYTES)] {
        let before = held();
        buffered = before;
        let (stream, read) = part.stream(mode);
        assert_eq!(read, mode, "{:?}", part.direct());
        for at in (0..COLD_BYTES).step_by(COLD_BUFFER) {
            stream
                .read_at(at, buffer.as_mut_slice())
                .expect("a read of the file");
            assert_eq!(buffer.as_slice()[0], b'c');
        }
        // A direct read caches nothing. A buffered read caches what it read, less the
        // pages the system dropped since under pressure from outside the group (a
        // hosted runner): the reserve counts the index of what was read either way.
        let kept = part.cached_bytes().expect("the page cache's count");
        if mode == ReadMode::Direct {
            assert_eq!(kept, 0, "bytes cached after the direct read");
        }
        eprintln!("cold: {kept} of {cached} bytes read by the {mode} read stayed cached");
        let files = FileBytes { mapped: 0, cached };
        within(&format!("a {mode} read"), files, before, held());
    }
    let maps: Vec<MmapSource> = (0..COLD_MAPS)
        .map(|_| MmapSource::open(path).expect("the file"))
        .collect();
    for map in &maps {
        let touched: u64 = map
            .as_slice()
            .expect("a whole-file map")
            .chunks(4 << 10)
            .map(|page| u64::from(page[0]))
            .sum();
        assert_eq!(touched, u64::from(b'c') * (COLD_BYTES >> 12));
    }
    // Each map holds its page tables; the file keeps one index.
    let files = FileBytes {
        mapped: COLD_BYTES * COLD_MAPS as u64,
        cached: COLD_BYTES,
    };
    within(
        &format!("a buffered read and {COLD_MAPS} maps"),
        files,
        buffered,
        held(),
    );
}

/// The nightly matrix: larger graphs of four families, budgets across each operation's
/// peak and the fixed budgets of issue #53 from 0.5 to 8 GiB, and the ingest of text
/// identifiers at 16 threads and directed at 4 and 16 threads too.
#[test]
#[ignore = "an hour, gigabytes: cargo test --release -p everygraph-memtest --test cgroup -- --ignored"]
fn the_process_stays_within_its_budget_nightly() {
    if !cgroup::required() {
        return;
    }
    const GIB: u64 = 1 << 30;
    let fixed = [GIB / 2, GIB, 2 * GIB, 4 * GIB, 8 * GIB];
    let mut failures = Vec::new();
    for recipe in [
        FAMILIES[0].at(1 << 22),
        FAMILIES[1].at(1 << 21),
        FAMILIES[3].at(1 << 20),
        FAMILIES[7].at(1 << 20),
    ] {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("everygraph-memtest-cgroup-{}", std::process::id()));
        let input = Input::prepare(&recipe, &dir);
        // Text identifiers make the largest blocks in flight, one per thread; a directed
        // graph reads blocks of out-lists too.
        let more = recipe
            .text
            .then_some([WIDE_INGEST, DIRECTED_INGESTS[0], DIRECTED_INGESTS[1]]);
        for op in ops().into_iter().chain(more.into_iter().flatten()) {
            let (failed, _) = matrix(
                op,
                &recipe,
                &input,
                &[0.25, 0.5, 0.9, 1.0, 1.1, 2.0],
                &fixed,
            );
            failures.extend(failed);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
