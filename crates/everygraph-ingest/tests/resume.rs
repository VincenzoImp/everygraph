// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A job that stops and continues (`docs/ux-contract.md` § 5, the tests of § 8 that it
//! assigns to #40): a stop at each phase, then the same job under another thread count
//! and a smaller budget, gives the bytes of an uninterrupted build, on every graph of
//! the oracle's CI corpus; the fingerprint (R-4); each row of the checks of R-7; the
//! warning about other scratch (R-10); and what is left after a success, a failure or a
//! stop (C-3, C-8, C-9, R-9).

#![cfg(all(feature = "native", not(miri)))]
#![forbid(unsafe_code)]

use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use everygraph_core::{Budget, Memory, MemorySource};
use everygraph_format::container::{Input, Provenance};
use everygraph_format::verify::{Depth, verify};
use everygraph_ingest::build::{
    self, BuildError, BuildOptions, Duplicates, GraphOptions, Phase, Progress, Report, SelfLoops,
};
use everygraph_ingest::native::{
    self, Disk, Job, JobError, Output, Restart, Spec, Store, WriteError, others,
};
use everygraph_ingest::text::{TextOptions, TextReader};
use everygraph_io::FileSource;
use everygraph_oracle::corpus::{Tier, specs};
use everygraph_oracle::generators::generate;

#[path = "support/stores.rs"]
mod stores;
use stores::{Quick, Unsynced};

/// A fresh directory for one test.
fn dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("resume")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The job of building `text` with `graph` into `out`.
fn spec(text: &[u8], graph: GraphOptions, out: &Path, budget: u64, threads: usize) -> Spec {
    let reader = TextReader::open(MemorySource::new(text), &TextOptions::default()).unwrap();
    Spec {
        operation: "ingest",
        input: Input {
            name: "edges".into(),
            bytes: u64::try_from(text.len()).unwrap(),
            algorithm: "xxh3-128".into(),
            digest: xxhash_rust::xxh3::xxh3_128(text).to_le_bytes().to_vec(),
            ..Input::default()
        },
        output: out.display().to_string(),
        parameters: build::parameters(&graph, reader.layout()),
        budget_bytes: budget,
        threads,
        ..Spec::default()
    }
}

/// Stops the build once phase `at` has begun: at its first check.
struct StopAt {
    at: Option<Phase>,
    asked: AtomicBool,
}

impl StopAt {
    fn new(at: Option<Phase>) -> Self {
        Self {
            asked: AtomicBool::new(at == Some(Phase::Reading)),
            at,
        }
    }
}

impl Progress for StopAt {
    fn end(&self, phase: Phase, _: u64) {
        let next = match phase {
            Phase::Reading => Phase::Identifiers,
            Phase::Identifiers => Phase::Building,
            _ => Phase::Checking,
        };
        if self.at == Some(next) {
            self.asked.store(true, Ordering::Relaxed);
        }
    }

    fn stopped(&self) -> bool {
        self.asked.load(Ordering::Relaxed)
    }
}

/// What one run made, or why it did not; and the phases it found kept.
type Ran = (Result<(Vec<u8>, Report), WriteError>, Option<Vec<Phase>>);

/// One run of the job: the file's bytes and the report, or the error.
fn run_on<F: Store>(
    store: F,
    text: &[u8],
    graph: GraphOptions,
    root: &Path,
    (budget, threads): (u64, usize),
    progress: &dyn Progress,
) -> Ran {
    let out = root.join("g.eg");
    let reader = TextReader::open(MemorySource::new(text), &TextOptions::default()).unwrap();
    let job = match Job::open_in(store, root, &spec(text, graph, &out, budget, threads)) {
        Ok(job) => job,
        Err(e) => return (Err(e.into()), None),
    };
    let kept = job.found().kept.clone();
    let memory = Memory::from(Arc::new(Budget::new(budget)));
    let options = BuildOptions::new(graph, NonZeroUsize::new(threads).unwrap());
    let written = native::write(
        &reader,
        &options,
        &memory,
        job.scratch(),
        &job,
        Output::File(&out),
        Provenance::default(),
        progress,
        &|| true,
    );
    match written {
        Ok((_, report, _)) => (Ok((std::fs::read(&out).unwrap(), report)), Some(kept)),
        Err(e) => {
            if matches!(e, WriteError::Build(BuildError::Stopped)) {
                let _ = job.stop();
            } else {
                let _ = job.fail(false);
            }
            (Err(e), Some(kept))
        }
    }
}

fn text_of(g: &everygraph_oracle::graph::Graph) -> Vec<u8> {
    let mut text = Vec::new();
    for (u, v) in g.src.iter().zip(&g.dst) {
        text.extend_from_slice(format!("{u}\t{v}\n").as_bytes());
    }
    text
}

const PHASES: [Phase; 4] = [
    Phase::Reading,
    Phase::Identifiers,
    Phase::Building,
    Phase::Checking,
];

/// R-1 – R-3, R-8, C-3 and the identities of `docs/spec/graph-semantics.md` § 2.8: on
/// every graph of the CI corpus, a stop at each phase keeps the phases before it, and
/// the same job under a smaller budget and another thread count continues to the bytes
/// of an uninterrupted build, which the strictest reader finds intact.
#[test]
fn a_stop_at_each_phase_continues_to_the_same_bytes_on_every_oracle_graph() {
    let root = dir("corpus");
    let budgets = [(96 << 20, 4), (32 << 20, 2)];
    for (g_at, spec) in specs(Tier::Ci).into_iter().enumerate() {
        let g = generate(&spec);
        let text = text_of(&g);
        for (p_at, at) in PHASES.into_iter().enumerate() {
            let options = [SelfLoops::Drop, SelfLoops::Keep]
                .into_iter()
                .flat_map(|self_loops| {
                    [Duplicates::Events, Duplicates::Collapse, Duplicates::Sum].map(|duplicates| {
                        GraphOptions {
                            directed: g.directed,
                            self_loops,
                            duplicates,
                        }
                    })
                })
                .nth((g_at + p_at) % 6)
                .unwrap();
            let case = format!("{} {options:?}, stopped in {}", g.name, at.name());
            let (reference, _) =
                run_on(Quick, &text, options, &root, budgets[0], &StopAt::new(None));
            let (reference, report) = reference.unwrap_or_else(|e| panic!("{case}: {e:?}"));
            assert_eq!(names(&root), ["g.eg"], "{case}");
            std::fs::remove_file(root.join("g.eg")).unwrap();

            let (stopped, _) = run_on(
                Quick,
                &text,
                options,
                &root,
                budgets[0],
                &StopAt::new(Some(at)),
            );
            assert!(
                matches!(stopped, Err(WriteError::Build(BuildError::Stopped))),
                "{case}: {stopped:?}"
            );
            let (again, kept) =
                run_on(Quick, &text, options, &root, budgets[1], &StopAt::new(None));
            let expected = match at {
                Phase::Reading | Phase::Identifiers => vec![],
                Phase::Building => vec![Phase::Reading, Phase::Identifiers],
                Phase::Checking => vec![Phase::Reading, Phase::Identifiers, Phase::Building],
            };
            assert_eq!(kept, Some(expected), "{case}");
            let (bytes, again) = again.unwrap_or_else(|e| panic!("{case}: {e:?}"));
            assert!(bytes == reference, "{case}: other bytes");
            assert_eq!(again, report, "{case}");
            assert_eq!(
                report.rows,
                report.rejected
                    + report.dropped_self_loops
                    + report.dropped_duplicates
                    + report.merged
                    + report.edges,
                "{case}"
            );
            assert_eq!(report.edges, report.pairs + report.repeated, "{case}");
            let file = FileSource::open(root.join("g.eg")).unwrap();
            let deep = verify(&file, Depth::Deep, &Memory::unlimited()).unwrap();
            assert!(deep.is_intact(), "{case}");
            assert_eq!(names(&root), ["g.eg"], "{case}");
            std::fs::remove_file(root.join("g.eg")).unwrap();
        }
    }
}

fn small() -> Vec<u8> {
    b"a b\nb c\nc a\nhub a\nhub b\na b\n".to_vec()
}

/// The directory of the only job in `root`.
fn job_dir(root: &Path) -> PathBuf {
    let found: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".everygraph-")
        })
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].clone()
}

/// Stops `small()` in `building`, leaving `reading` and `identifiers` kept in `root`.
fn stopped_in_building(root: &Path) {
    let (stopped, _) = run_on(
        Quick,
        &small(),
        GraphOptions::default(),
        root,
        (64 << 20, 1),
        &StopAt::new(Some(Phase::Building)),
    );
    assert!(matches!(
        stopped,
        Err(WriteError::Build(BuildError::Stopped))
    ));
}

/// R-4: what changes the job's fingerprint, and what does not.
#[test]
fn the_fingerprint_names_the_work_and_nothing_else() {
    let out = Path::new("/data/g.eg");
    let base = spec(&small(), GraphOptions::default(), out, 1 << 30, 4);
    let same = [
        Spec {
            budget_bytes: 1 << 20,
            ..base.clone()
        },
        Spec {
            threads: 1,
            ..base.clone()
        },
        Spec {
            input: Input {
                bytes: 7,
                modified: Some(1),
                digest: vec![1],
                ..base.input.clone()
            },
            ..base.clone()
        },
        Spec {
            call: native::Call {
                python: "eg.read(\"edges\")".into(),
                command: "everygraph ingest edges".into(),
            },
            ..base.clone()
        },
    ];
    for other in same {
        assert_eq!(other.fingerprint(), base.fingerprint(), "{other:?}");
    }
    let mut parameter = base.parameters.clone();
    parameter.insert("duplicates".into(), "sum".into());
    let differ = [
        Spec {
            operation: "map",
            ..base.clone()
        },
        Spec {
            input: Input {
                name: "other".into(),
                ..base.input.clone()
            },
            ..base.clone()
        },
        Spec {
            output: "/data/h.eg".into(),
            ..base.clone()
        },
        Spec {
            parameters: parameter,
            ..base.clone()
        },
    ];
    for other in differ {
        assert_ne!(other.fingerprint(), base.fingerprint(), "{other:?}");
    }
}

/// R-7, one row at a time: what the next run finds, in the order of the table.
#[test]
fn each_check_of_r7_decides_what_is_kept() {
    let graph = GraphOptions::default();
    let out = |root: &Path| root.join("g.eg");
    let open = |root: &Path, text: &[u8], budget: u64| {
        Job::open_in(Quick, root, &spec(text, graph, &out(root), budget, 2))
    };

    // No directory: a new run, nothing said.
    let root = dir("r7-new");
    let job = open(&root, &small(), 1 << 30).unwrap();
    assert_eq!((job.found().kept.len(), job.found().restarts.len()), (0, 0));
    assert_eq!(job.found().stopped, None);

    // A live run holds the directory: refused, nothing touched.
    let busy = open(&root, &small(), 1 << 30);
    assert!(matches!(busy, Err(JobError::Busy(_))), "{busy:?}");
    drop(job);
    assert!(names(&root).is_empty(), "{:?}", names(&root));

    // Kept, and used.
    let root = dir("r7-kept");
    stopped_in_building(&root);
    let job = open(&root, &small(), 1 << 20).unwrap();
    assert_eq!(job.found().kept, [Phase::Reading, Phase::Identifiers]);
    assert!(job.found().restarts.is_empty() && job.found().stopped.is_some());
    let _ = job.stop();

    // The input changed: the kept files are gone, the run starts from the first phase.
    let changed = b"a b\nb c\nc a\nhub a\nhub b\na c\n";
    let job = open(&root, changed, 1 << 30);
    let job = job.unwrap();
    assert_eq!(job.found().restarts, [Restart::InputChanged]);
    assert!(job.found().kept.is_empty());
    assert_eq!(names(job.dir()), ["lock", "manifest.json"]);
    drop(job);

    // A phase's version, its layout, a kept file: each makes that checkpoint again.
    let edit = |root: &Path, f: &dyn Fn(&mut serde_json::Value)| {
        let path = job_dir(root).join("manifest.json");
        let mut manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        f(&mut manifest);
        std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    };
    type Damage<'a> = &'a dyn Fn(&Path);
    let cases: [(&str, Damage<'_>, Restart); 3] = [
        (
            "version",
            &|root| edit(root, &|m| m["phase_versions"]["identifiers"] = 0.into()),
            Restart::Version(Phase::Reading),
        ),
        (
            "layout",
            &|root| {
                edit(root, &|m| {
                    m["phases"][1]["layout"]["memory_bytes"] = (1_u64 << 40).into();
                });
            },
            Restart::Layout(Phase::Reading),
        ),
        (
            "missing",
            &|root| std::fs::remove_file(job_dir(root).join("blocks")).unwrap(),
            Restart::Missing(Phase::Reading),
        ),
    ];
    for (name, damage, restart) in cases {
        let root = dir(&format!("r7-{name}"));
        stopped_in_building(&root);
        damage(&root);
        let job = open(&root, &small(), 1 << 30).unwrap();
        assert_eq!(job.found().restarts, [restart], "{name}");
        assert!(job.found().kept.is_empty(), "{name}");
        drop(job);
        assert!(names(&root).is_empty(), "{name}: {:?}", names(&root));
    }

    // A damaged partial graph: `building` again, the dictionary kept.
    let root = dir("r7-partial");
    let (stopped, _) = run_on(
        Quick,
        &small(),
        graph,
        &root,
        (64 << 20, 1),
        &StopAt::new(Some(Phase::Checking)),
    );
    assert!(matches!(
        stopped,
        Err(WriteError::Build(BuildError::Stopped))
    ));
    let partial = root.join("g.eg.partial");
    let len = std::fs::metadata(&partial).unwrap().len();
    std::fs::OpenOptions::new()
        .write(true)
        .open(&partial)
        .unwrap()
        .set_len(len - 1)
        .unwrap();
    let job = open(&root, &small(), 1 << 30).unwrap();
    assert_eq!(job.found().restarts, [Restart::Missing(Phase::Building)]);
    assert_eq!(job.found().kept, [Phase::Reading, Phase::Identifiers]);
}

/// R-10 and R-9: other scratch with no live owner is listed and never removed, by any
/// run; a live run's is not listed.
#[test]
fn other_scratch_is_reported_and_left_alone() {
    let root = dir("others");
    stopped_in_building(&root);
    let stopped = job_dir(&root);
    let old = root.join(".everygraph-dead");
    std::fs::create_dir(&old).unwrap();
    std::fs::write(old.join("x"), b"12345").unwrap();
    let file = std::fs::File::options()
        .write(true)
        .open(old.join("x"))
        .unwrap();
    file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000))
        .unwrap();

    let text = b"x y\n".to_vec();
    let live = Job::open_in(
        Quick,
        &root,
        &spec(
            &text,
            GraphOptions::default(),
            &root.join("h.eg"),
            1 << 30,
            1,
        ),
    )
    .unwrap();
    let listed = others(&root, live.dir());
    let dirs: Vec<&Path> = listed.iter().map(|o| o.dir.as_path()).collect();
    let mut expected = [old.as_path(), stopped.as_path()];
    expected.sort();
    assert_eq!(dirs, expected);
    let dead = listed.iter().find(|o| o.dir == old).unwrap();
    assert_eq!((dead.bytes, dead.call.is_none()), (5, true));
    assert!(
        listed
            .iter()
            .find(|o| o.dir == stopped)
            .unwrap()
            .call
            .is_some()
    );
    assert!(others(&root, &stopped).iter().all(|o| o.dir != live.dir()));
    let reader = TextReader::open(MemorySource::new(&text[..]), &TextOptions::default()).unwrap();
    native::write(
        &reader,
        &BuildOptions::new(GraphOptions::default(), NonZeroUsize::MIN),
        &Memory::unlimited(),
        live.scratch(),
        &live,
        Output::File(&root.join("h.eg")),
        Provenance::default(),
        &StopAt::new(None),
        &|| true,
    )
    .unwrap();
    assert!(old.join("x").exists() && stopped.join("manifest.json").exists());
}

/// A store whose files at a name ending in `.partial` cannot be made: the disk is full.
struct FullDisk;

impl Store for FullDisk {
    type File = Unsynced;
    type Source = everygraph_io::MmapSource;
    type Lock = std::fs::File;

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        Quick.create_dir(path)
    }

    fn lock(&self, path: &Path) -> io::Result<Option<std::fs::File>> {
        Quick.lock(path)
    }

    fn create(&self, path: &Path) -> io::Result<Unsynced> {
        if path.to_string_lossy().ends_with(".partial") {
            return Err(io::ErrorKind::StorageFull.into());
        }
        Quick.create(path)
    }

    fn open(&self, path: &Path) -> io::Result<Self::Source> {
        Quick.open(path)
    }

    fn persist(&self, from: &Path, to: &Path) -> io::Result<()> {
        Quick.persist(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        Quick.remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        Quick.remove_dir(path)
    }

    fn list(&self, path: &Path) -> io::Result<Vec<String>> {
        Quick.list(path)
    }
}

/// C-8, C-9: a success leaves no scratch; a failure in each phase leaves none, or,
/// when the disk filled up and the caller keeps them, exactly the finished phases,
/// which the next run uses.
#[test]
fn what_success_failure_and_a_full_disk_leave() {
    let root = dir("cleanup");
    let graph = GraphOptions::default();
    let (built, _) = run_on(
        Disk,
        &small(),
        graph,
        &root,
        (64 << 20, 1),
        &StopAt::new(None),
    );
    built.unwrap();
    assert_eq!(names(&root), ["g.eg"]);
    std::fs::remove_file(root.join("g.eg")).unwrap();

    // An invalid row, in `reading`.
    let (failed, _) = run_on(
        Quick,
        b"a b\nc\n",
        graph,
        &root,
        (64 << 20, 1),
        &StopAt::new(None),
    );
    assert!(
        matches!(failed, Err(WriteError::Build(BuildError::Text(_)))),
        "{failed:?}"
    );
    assert!(names(&root).is_empty(), "{:?}", names(&root));

    // A budget that cannot hold the build.
    let (failed, _) = run_on(
        Quick,
        &small(),
        graph,
        &root,
        (4 << 10, 1),
        &StopAt::new(None),
    );
    assert!(
        matches!(failed, Err(WriteError::Build(BuildError::Budget(_)))),
        "{failed:?}"
    );
    assert!(names(&root).is_empty(), "{:?}", names(&root));

    // The disk fills up in `building`: kept, and used by the next run.
    let out = root.join("g.eg");
    let job = Job::open_in(FullDisk, &root, &spec(&small(), graph, &out, 1 << 30, 1)).unwrap();
    let text = small();
    let reader = TextReader::open(MemorySource::new(&text[..]), &TextOptions::default()).unwrap();
    let memory = Memory::unlimited();
    let failed = native::write(
        &reader,
        &BuildOptions::new(graph, NonZeroUsize::MIN),
        &memory,
        job.scratch(),
        &job,
        Output::File(&out),
        Provenance::default(),
        &StopAt::new(None),
        &|| true,
    );
    assert!(
        matches!(&failed, Err(WriteError::Io { error, .. }) if error.kind() == io::ErrorKind::StorageFull),
        "{failed:?}"
    );
    let left = job.fail(true);
    assert_eq!(left.kept, [Phase::Reading, Phase::Identifiers]);
    drop(job);
    let mut kept = names(&job_dir(&root));
    kept.retain(|n| n.starts_with("ids.") || n == "blocks");
    assert!(!kept.is_empty());
    let (built, found) = run_on(
        Quick,
        &small(),
        graph,
        &root,
        (64 << 20, 1),
        &StopAt::new(None),
    );
    built.unwrap();
    assert_eq!(found, Some(vec![Phase::Reading, Phase::Identifiers]));
    assert_eq!(names(&root), ["g.eg"]);
}
