// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Error paths of a build to a file, swept (issue #190): the text reader's spills, the
//! dictionary build and the CSR build all write to the job's scratch, and every write
//! and every read of a scratch file is made to fail in turn — a write with `ENOSPC`, a
//! read with `EIO` or as a short read. For each: the build ends in a typed error, never
//! in success; the job's scratch directory and the `.partial` file are gone
//! (`docs/ux-contract.md` C-8, C-9); and the graph file already at the output reads as
//! before, intact. The failures of the output file itself are swept by
//! `everygraph-format`'s `tests/faults.rs`.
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
use everygraph_format::container::Provenance;
use everygraph_format::verify::{Depth, verify};
use everygraph_ingest::build::{BuildOptions, GraphOptions, Silent};
use everygraph_ingest::ids::Scratch;
use everygraph_ingest::native::{self, JobScratch, Output, WriteError};
use everygraph_ingest::text::{TextOptions, TextReader};
use everygraph_io::faults::{Faults, Faulty, FaultyWriter, Plan};
use everygraph_io::{FileSource, MmapSource};
use everygraph_oracle::rng::SplitMix64;

/// The job's scratch, with every write and read of its files counted in one plan.
struct FaultyScratch {
    inner: JobScratch,
    faults: Arc<Faults>,
}

impl Scratch for FaultyScratch {
    type Source = Faulty<MmapSource>;
    type Writer = FaultyWriter<File>;

    fn create(&self, purpose: &'static str) -> io::Result<Self::Writer> {
        let file = self.inner.create(purpose)?;
        Ok(FaultyWriter::sharing(file, Arc::clone(&self.faults)))
    }

    fn seal(&self, writer: Self::Writer) -> io::Result<Self::Source> {
        let source = self.inner.seal(writer.into_inner())?;
        Ok(Faulty::sharing(source, Arc::clone(&self.faults)))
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

/// Builds `text` to `output` with a scratch failing as `plan` says, in `root`. Returns
/// the outcome and the count.
fn build(
    text: &str,
    root: &Path,
    output: &Path,
    plan: Plan,
) -> (Result<(), WriteError>, Arc<Faults>) {
    let reader = TextReader::open(
        everygraph_core::MemorySource::new(text.as_bytes()),
        &TextOptions::default(),
    )
    .expect("an edge list");
    let mut options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::new(2).unwrap());
    options.in_adjacency = true;
    let faults = Faults::new(plan);
    let scratch = FaultyScratch {
        inner: JobScratch::create(root, "faults").expect("scratch"),
        faults: Arc::clone(&faults),
    };
    let outcome = native::write(
        &reader,
        &options,
        &Memory::unlimited(),
        &scratch,
        Output::File(output),
        Provenance::default(),
        &Silent,
        &|| true,
    );
    (outcome.map(drop), faults)
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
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
    let (clean, faults) = build(&text, &root, &output, Plan::NONE);
    clean.unwrap();
    let ops = faults.ops();
    assert!(ops > 10, "the build used the scratch {ops} times");
    let previous = std::fs::read(&output).unwrap();
    let mut paths = BTreeSet::new();
    for short_read in [false, true] {
        for k in 0..ops {
            let plan = Plan {
                short_read,
                ..Plan::at(k)
            };
            let (outcome, faults) = build(&text, &root, &output, plan);
            let op = faults.failed().expect("operation k was reached");
            let error =
                outcome.expect_err(&format!("k = {k}: {op:?} failed and the build succeeded"));
            assert!(!matches!(error, WriteError::Withdrawn), "k = {k}");
            paths.insert(format!("{op:?}: {}", path_of(&error)));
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
            "ingest: {} runs, {} distinct error paths: {paths:?}",
            2 * ops,
            paths.len()
        );
    }
    std::fs::remove_dir_all(&root).unwrap();
}
