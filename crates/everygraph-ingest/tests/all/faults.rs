// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Error paths of a build to a file, swept (issue #190, #40): the text reader's spills,
//! the dictionary build and the CSR build all write to the job's scratch; the job writes
//! its manifest and its kept files, and the partial graph, through its store. Every
//! write, sync and read of all of them is made to fail in turn — a write with `ENOSPC`,
//! a sync or a read with `EIO`, a read short. For each: the build ends in a typed error,
//! never in success; the job's scratch directory and the `.partial` file are gone
//! (`docs/ux-contract.md` C-8, C-9); and the graph file already at the output reads as
//! before, intact.
//!
//! Not run under Miri: the build runs hundreds of times.

#![cfg(all(feature = "native", not(miri)))]
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fs::File;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use everygraph_core::Memory;
use everygraph_format::container::Input;
use everygraph_format::container::Provenance;
use everygraph_format::verify::{Depth, verify};
use everygraph_ingest::build::{BuildError, BuildOptions, GraphOptions, Silent};
use everygraph_ingest::ids::Scratch;
use everygraph_ingest::native::{
    self, Call, Disk, Job, JobScratch, Output, Spec, Store, WriteError,
};
use everygraph_ingest::text::{TextOptions, TextReader};
use everygraph_io::faults::{FaultPlan, Faults, Faulty, FaultyWriter, Op};
use everygraph_io::{FileSource, MmapSource, ScratchFile};
use everygraph_oracle::rng::SplitMix64;

use crate::support;

use support::names;
use support::stores::{Quick, Unsynced};

/// The job's scratch, with every write and read of its files counted in one plan.
struct FaultyScratch<'a> {
    inner: &'a JobScratch,
    faults: Arc<Faults>,
}

impl Scratch for FaultyScratch<'_> {
    type Source = Faulty<MmapSource>;
    type Writer = FaultyWriter<ScratchFile>;

    fn create(&self, purpose: &'static str) -> io::Result<Self::Writer> {
        let file = self.inner.create(purpose)?;
        Ok(FaultyWriter::sharing(file, Arc::clone(&self.faults)))
    }

    fn seal(&self, writer: Self::Writer) -> io::Result<Self::Source> {
        let source = self.inner.seal(writer.into_inner())?;
        Ok(Faulty::sharing(source, Arc::clone(&self.faults)))
    }
}

/// The job's directory and the partial graph, counted in the same plan.
struct FaultyStore(Arc<Faults>);

impl Store for FaultyStore {
    type File = Faulty<Unsynced>;
    type Source = Faulty<MmapSource>;
    type Lock = File;

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        Disk.create_dir(path)
    }

    fn owned(&self, path: &Path) -> bool {
        Disk.owned(path)
    }

    fn lock(&self, path: &Path, mark: &str) -> io::Result<Option<File>> {
        Disk.lock(path, mark)
    }

    fn create(&self, path: &Path) -> io::Result<Self::File> {
        Ok(Faulty::sharing(Quick.create(path)?, Arc::clone(&self.0)))
    }

    fn open(&self, path: &Path) -> io::Result<Self::Source> {
        Ok(Faulty::sharing(Disk.open(path)?, Arc::clone(&self.0)))
    }

    fn persist(&self, from: &Path, to: &Path) -> io::Result<()> {
        Quick.persist(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        Disk.remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        Disk.remove_dir(path)
    }

    fn list(&self, path: &Path) -> io::Result<Vec<String>> {
        Disk.list(path)
    }
}

/// An edge list of string identifiers (so that the dictionary is built) on a random
/// graph and a star.
fn edges() -> String {
    let mut rng = SplitMix64::new(190);
    let mut text = String::new();
    for _ in 0..600 {
        let (a, b) = (rng.below(300), rng.below(300));
        text.push_str(&format!("user-{a} user-{b}\n"));
    }
    for leaf in 0..100 {
        text.push_str(&format!("hub leaf-{leaf}\n"));
    }
    text
}

/// Builds `text` to `output` with a scratch failing as `plan` says, in `root`, and, if
/// `store`, the job's files and the partial graph counted in the same plan. Returns the
/// outcome and the count.
fn build(
    text: &str,
    root: &Path,
    output: &Path,
    plan: FaultPlan,
    store: bool,
) -> (Result<(), WriteError>, Arc<Faults>) {
    let reader = TextReader::open(
        everygraph_core::MemorySource::new(text.as_bytes()),
        &TextOptions::default(),
    )
    .expect("an edge list");
    let mut options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::new(2).unwrap());
    options.in_adjacency = true;
    let faults = Faults::new(plan);
    let spec = Spec {
        operation: "ingest",
        input: Input {
            name: "faults".into(),
            ..Input::default()
        },
        output: output.display().to_string(),
        parameters: Default::default(),
        call: Call::default(),
        budget_bytes: u64::MAX,
        threads: 2,
    };
    let store = FaultyStore(if store {
        Arc::clone(&faults)
    } else {
        Faults::new(FaultPlan::NONE)
    });
    let job = match Job::open_in(store, root, &spec, &Silent) {
        Ok(job) => job,
        Err(e) => return (Err(e.into()), faults),
    };
    let scratch = FaultyScratch {
        inner: job.scratch(),
        faults: Arc::clone(&faults),
    };
    let outcome = native::write(
        &reader,
        &options,
        &Memory::unlimited(),
        &scratch,
        &job,
        Output::File(output),
        Provenance::default(),
        &Silent,
        &|| true,
    );
    if outcome.is_err() {
        let _ = job.fail(false);
    }
    (outcome.map(drop), faults)
}

/// The error's kind and, for an I/O error, what the system said.
fn path_of(error: &WriteError) -> String {
    match error {
        WriteError::Build(e) => format!("{e:?}").split('(').next().unwrap().to_owned(),
        WriteError::Io { error, .. } => format!("Io {:?}", error.kind()),
        WriteError::Withdrawn => "Withdrawn".to_owned(),
    }
}

#[test]
fn every_failing_scratch_write_or_read_of_a_build_is_reported_and_leaves_no_trace() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ingest-faults-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let output = root.join("g.eg");
    let text = edges();
    // The previous graph at the output, and the count of a clean run.
    let (clean, faults) = build(&text, &root, &output, FaultPlan::NONE, true);
    clean.unwrap();
    let ops = faults.ops();
    assert!(ops > 10, "the build used the scratch {ops} times");
    let previous = std::fs::read(&output).unwrap();
    let mut paths = BTreeSet::new();
    let (mut runs, mut reads) = (0, Vec::new());
    for short_read in [false, true] {
        let ks: Vec<u64> = if short_read {
            std::mem::take(&mut reads)
        } else {
            (0..ops).collect()
        };
        for k in ks {
            let plan = FaultPlan {
                short_read,
                ..FaultPlan::at(k)
            };
            let (outcome, faults) = build(&text, &root, &output, plan, true);
            runs += 1;
            let op = faults.failed().expect("operation k was reached");
            if op == Op::Read && !short_read {
                reads.push(k);
            }
            match outcome {
                Err(error) => {
                    assert!(!matches!(error, WriteError::Withdrawn), "k = {k}");
                    paths.insert(format!("{op:?}: {}", path_of(&error)));
                }
                // A read the container does without: the other of its two headers.
                Ok(()) if op == Op::Read => {
                    paths.insert("Read: tolerated".to_owned());
                }
                Ok(()) => panic!("k = {k}: {op:?} failed and the build succeeded"),
            }
            assert_eq!(
                names(&root),
                ["g.eg"],
                "k = {k}: scratch or partial file left"
            );
            assert_eq!(std::fs::read(&output).unwrap(), previous, "k = {k}");
        }
    }
    let source = FileSource::open(&output).unwrap();
    assert!(
        verify(&source, Depth::Deep, &Memory::unlimited())
            .unwrap()
            .is_intact()
    );
    #[expect(
        clippy::print_stderr,
        reason = "the count of error paths is the test's report"
    )]
    {
        eprintln!(
            "ingest: {runs} runs, {} distinct error paths: {paths:?}",
            paths.len()
        );
    }
    std::fs::remove_dir_all(&root).unwrap();
}

/// A read of the scratch that fails, with an error or short, never ends the build in a
/// failed read of the input; a read of a spill file or of the dictionary's sections ends
/// it in a scratch read error that keeps the system's kind of error. (The dictionary's own reads end in its error, which does not
/// name the input.)
#[test]
fn a_failed_scratch_read_is_a_scratch_error() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ingest-scratch-reads-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let output = root.join("g.eg");
    let text = edges();
    let (clean, faults) = build(&text, &root, &output, FaultPlan::NONE, false);
    clean.unwrap();
    let mut scratch = 0;
    for k in 0..faults.ops() {
        for short_read in [false, true] {
            let plan = FaultPlan {
                short_read,
                ..FaultPlan::at(k)
            };
            let (outcome, faults) = build(&text, &root, &output, plan, false);
            if faults.failed() != Some(Op::Read) {
                break;
            }
            match outcome {
                Err(WriteError::Build(BuildError::ScratchRead(e))) => {
                    // EIO for a failed read, an early end for a short one.
                    let kind = if short_read {
                        io::ErrorKind::UnexpectedEof
                    } else {
                        io::ErrorKind::Other
                    };
                    assert_eq!(e.kind(), kind, "read {k}: {e}");
                    scratch += 1;
                }
                Err(WriteError::Build(BuildError::Text(_))) | Ok(()) => {
                    panic!("read {k}, short {short_read}: {outcome:?}")
                }
                Err(_) => {}
            }
        }
    }
    assert!(scratch > 0, "no failed read ended in a scratch error");
    std::fs::remove_dir_all(&root).unwrap();
}

/// A build refused at its cut (`docs/ux-contract.md` P-22) ends in a refusal for memory
/// and leaves no trace: no scratch, no `.partial` file, the graph already at the output
/// as it was, and every reservation given back. The refusal comes from the build's
/// checkpoint, as the engine gives it when what the build counted does not fit.
#[test]
fn a_build_refused_at_its_cut_leaves_no_trace() {
    use everygraph_core::{Budget, InsufficientBudget};
    use everygraph_ingest::build::{Cut, MappedRows, Progress};

    /// Refuses the build at its cut, once it has counted.
    struct Refuse(std::sync::atomic::AtomicU32);

    impl Progress for Refuse {
        fn checkpoint(&self, cut: &Cut<'_>) -> Result<MappedRows, InsufficientBudget> {
            self.0
                .store(cut.nodes(), std::sync::atomic::Ordering::Relaxed);
            Err(InsufficientBudget::new(
                "ingest",
                cut.available() + 1,
                cut.available(),
            ))
        }
    }

    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("ingest-cut-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let output = root.join("g.eg");
    let text = edges();
    let (clean, _) = build(&text, &root, &output, FaultPlan::NONE, false);
    clean.unwrap();
    let previous = std::fs::read(&output).unwrap();
    let reader = TextReader::open(
        everygraph_core::MemorySource::new(text.as_bytes()),
        &TextOptions::default(),
    )
    .unwrap();
    let options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::new(2).unwrap());
    let spec = Spec {
        operation: "ingest",
        input: Input {
            name: "cut".into(),
            ..Input::default()
        },
        output: output.display().to_string(),
        parameters: Default::default(),
        call: Call::default(),
        budget_bytes: 64 << 20,
        threads: 2,
    };
    let job = Job::open_in(Disk, &root, &spec, &Silent).unwrap();
    let ledger = Arc::new(Budget::new(64 << 20));
    let memory = Memory::from(Arc::clone(&ledger));
    let refuse = Refuse(0.into());
    let outcome = native::write(
        &reader,
        &options,
        &memory,
        job.scratch(),
        &job,
        Output::File(&output),
        Provenance::default(),
        &refuse,
        &|| true,
    );
    assert!(
        matches!(outcome, Err(WriteError::Build(BuildError::Budget(_)))),
        "{outcome:?}"
    );
    let nodes = everygraph_ingest::build::check(
        FileSource::open(&output).unwrap(),
        &Memory::unlimited(),
        &Silent,
    )
    .unwrap()
    .nodes;
    assert_eq!(
        refuse.0.into_inner(),
        nodes,
        "the cut counted every identifier"
    );
    let _ = job.fail(false);
    drop(job);
    assert_eq!(names(&root), ["g.eg"], "scratch or partial file left");
    assert_eq!(std::fs::read(&output).unwrap(), previous);
    assert_eq!(ledger.used(), 0, "a reservation was kept");
    std::fs::remove_dir_all(&root).unwrap();
}
