// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A graph file made from a file: its name, its job, and a file that appears whole or
//! not at all.

#![cfg(all(feature = "native", not(miri)))]

use std::num::NonZeroUsize;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use everygraph_core::{Memory, MemorySource};
use everygraph_format::container::{Input, Provenance};

use everygraph_ingest::build::{
    self, BuildError, BuildOptions, Checked, GraphOptions, Report, Silent,
};
use everygraph_ingest::ids::Scratch;
use everygraph_ingest::native::*;
use everygraph_ingest::text::{ColumnSelector, TextOptions, TextReader};

/// A directory of its own under the system's temporary directory, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let pid = std::process::id();
        let dir = std::env::temp_dir().join(format!("eg-native-{name}-{pid}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temporary directory");
        Self(dir)
    }

    fn names(&self) -> Vec<std::ffi::OsString> {
        let entries = std::fs::read_dir(&self.0).expect("the directory");
        entries.map(|e| e.expect("an entry").file_name()).collect()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn spec(name: &str) -> Spec {
    Spec {
        operation: "ingest",
        input: Input {
            name: name.into(),
            ..Input::default()
        },
        output: name.into(),
        parameters: BTreeMap::new(),
        call: Call::default(),
        budget_bytes: u64::MAX,
        threads: 1,
    }
}

fn write_text(
    text: &str,
    dir: &Dir,
    output: Output<'_>,
) -> Result<(Written, Report, Checked), WriteError> {
    let source = MemorySource::new(text.as_bytes());
    let reader = TextReader::open(source, &TextOptions::default()).expect("an edge list");
    let options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::MIN);
    let job = Job::open(&dir.0, &spec(text), &Silent).expect("a job");
    let memory = Memory::unlimited();
    let provenance = Provenance::default();
    write(
        &reader,
        &options,
        &memory,
        job.scratch(),
        &job,
        output,
        provenance,
        &Silent,
        &|| true,
    )
}

/// A killed run can leave a scratch file under the first name the next run makes
/// (`a_killed_ingest_leaves_no_damaged_graph` once failed so).
#[test]
fn a_scratch_file_left_by_a_stopped_run_is_skipped() {
    let dir = Dir::new("stale-scratch");
    let job = job_id(&["stale"]);
    let left = dir.0.join(format!(".everygraph-{job}"));
    std::fs::create_dir(&left).expect("the stopped run's directory");
    std::fs::write(left.join("00000000-ids"), b"stale").expect("its file");
    let scratch = JobScratch::create(&dir.0, &job).expect("taken over");
    scratch
        .create("ids")
        .expect("a new file beside the stale one");
    drop(scratch);
    assert!(dir.names().is_empty(), "{:?}", dir.names());
}

#[test]
fn the_output_drops_the_extensions_of_an_edge_list() {
    let out = |p| default_output(Path::new(p));
    assert_eq!(out("a/transfers.csv.gz"), Path::new("a/transfers.eg"));
    assert_eq!(out("lj.txt"), Path::new("lj.eg"));
    assert_eq!(out("graph.v2.tsv"), Path::new("graph.v2.eg"));
    assert_eq!(out(".csv"), Path::new(".csv.eg"));
}

/// A job's identifier is the first 16 hexadecimal digits of its fingerprint, the same
/// from its parts, from its `Spec` and from the open job; the fingerprint is XXH3-128
/// of the parts joined by NUL, and does not change across releases (a known answer).
#[test]
fn a_job_id_is_the_first_sixteen_hex_digits_of_its_fingerprint() {
    let id = job_id(&["a", "b"]);
    assert_eq!(id, format!("{:032x}", fingerprint(&["a", "b"]))[..16]);
    assert_eq!(id, "39797789ed4c7ea0");
    assert_eq!(fingerprint(&["a", "b"]), 0x3979_7789_ed4c_7ea0_d5a0_6cd0_7812_5351);
    assert_ne!(id, job_id(&["ab"]));
    let mut s = spec("id");
    s.parameters.insert("weight".into(), "w".into());
    assert_eq!(s.job_id(), job_id(&["ingest", "id", "id", "weight=w"]));
    assert_eq!(s.fingerprint(), fingerprint(&["ingest", "id", "id", "weight=w"]));
    let dir = Dir::new("job-id");
    let job = Job::open(&dir.0, &s, &Silent).expect("a job");
    assert_eq!(job.id(), s.job_id());
}

#[test]
fn a_file_appears_whole_and_the_scratch_goes() {
    let dir = Dir::new("whole");
    let out = dir.0.join("g.eg");
    let (written, report, checked) =
        write_text("1 2\n2 3\n", &dir, Output::File(&out)).expect("a graph");
    let Written::File(_, bytes) = written else {
        panic!("a file")
    };
    assert_eq!(bytes, std::fs::metadata(&out).expect("the file").len());
    assert_eq!((report.nodes, report.edges, checked.nodes), (3, 2, 3));
    assert_eq!(dir.names(), ["g.eg"], "no partial file and no scratch");
}

#[test]
fn a_failed_build_leaves_nothing() {
    let dir = Dir::new("failed");
    let out = dir.0.join("g.eg");
    let failed = write_text("1 2\n3\n", &dir, Output::File(&out));
    let refused = matches!(failed, Err(WriteError::Build(BuildError::Text(_))));
    assert!(refused, "{failed:?}");
    assert!(dir.names().is_empty(), "{:?}", dir.names());
}

#[test]
fn a_graph_in_memory_is_checked_too() {
    let dir = Dir::new("memory");
    let (written, _, checked) = write_text("1 2\n", &dir, Output::Memory).expect("a graph");
    assert!(matches!(written, Written::Memory(b) if !b.is_empty()));
    assert_eq!(checked.nodes, 2);
}

/// A graph's provenance says when its last section was written, not when the caller
/// made the provenance: its `finished` is not before the end of the phase `building`,
/// whose last step writes the last section, whatever the caller set there. A
/// provenance that records no start records no finish.
#[test]
fn the_provenance_finishes_once_the_last_section_is_written() {
    use std::sync::Mutex;

    use everygraph_format::container::Container;
    use everygraph_ingest::build::{BuildPhase, PROVENANCE, Progress};

    #[derive(Default)]
    struct Built(Mutex<Option<i64>>);
    impl Progress for Built {
        fn end(&self, phase: BuildPhase, _: u64) {
            if phase == BuildPhase::Building {
                *self.0.lock().expect("the time") = everygraph_io::now_ns();
            }
        }
    }

    let dir = Dir::new("finished");
    let out = dir.0.join("g.eg");
    for output in [Output::Memory, Output::File(&out)] {
        let reader = TextReader::open(
            MemorySource::new(&b"1 2\n2 3\n"[..]),
            &TextOptions::default(),
        )
        .expect("an edge list");
        let options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::MIN);
        let job = Job::open(&dir.0, &spec("finished"), &Silent).expect("a job");
        let built = Built::default();
        let provenance = Provenance {
            started: Some(0),
            finished: Some(0),
            ..Provenance::default()
        };
        let memory = Memory::unlimited();
        let (written, ..) = write(
            &reader,
            &options,
            &memory,
            job.scratch(),
            &job,
            output,
            provenance,
            &built,
            &|| true,
        )
        .expect("a graph");
        let stored = match written {
            Written::Memory(bytes) => Container::open(MemorySource::new(bytes))
                .expect("a container")
                .read_provenance(PROVENANCE),
            Written::File(path, _) => {
                Container::open(everygraph_io::FileSource::open(&path).expect("the file"))
                    .expect("a container")
                    .read_provenance(PROVENANCE)
            }
        }
        .expect("a provenance");
        let built = built.0.into_inner().expect("the time");
        assert!(built.is_some());
        assert!(
            stored.finished >= built,
            "{:?} before {built:?}",
            stored.finished
        );
    }
    let (Written::Memory(bytes), ..) = write_text("1 2\n", &dir, Output::Memory).expect("a graph")
    else {
        panic!("in memory")
    };
    let untimed = Container::open(MemorySource::new(bytes))
        .expect("a container")
        .read_provenance(PROVENANCE)
        .expect("a provenance");
    assert_eq!((untimed.started, untimed.finished), (None, None));
}

#[test]
fn a_withdrawn_graph_leaves_the_file_in_the_way_as_it_was() {
    let dir = Dir::new("withdrawn");
    let out = dir.0.join("g.eg");
    std::fs::write(&out, b"mine").expect("a file");
    let source = MemorySource::new(&b"1 2\n"[..]);
    let reader = TextReader::open(source, &TextOptions::default()).expect("an edge list");
    let options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::MIN);
    let job = Job::open(&dir.0, &spec("w"), &Silent).expect("a job");
    let memory = Memory::unlimited();
    let output = Output::File(&out);
    let provenance = Provenance::default();
    let withdrawn = write(
        &reader,
        &options,
        &memory,
        job.scratch(),
        &job,
        output,
        provenance,
        &Silent,
        &|| false,
    );
    assert!(
        matches!(withdrawn, Err(WriteError::Withdrawn)),
        "{withdrawn:?}"
    );
    let _ = job.fail(false);
    drop(job);
    assert_eq!(std::fs::read(&out).expect("the file"), b"mine");
    assert_eq!(dir.names(), ["g.eg"]);
}

/// What a path holds for a build: nothing only where there is no file, the same graph
/// only for the same input and every parameter the same both ways (a weight column the
/// build of the file read and the new build does not is another graph).
#[test]
fn only_a_missing_path_holds_nothing() {
    let dir = Dir::new("held");
    let input = dir.0.join("e.txt");
    let text = b"1 2 5\n";
    std::fs::write(&input, text).expect("an input");
    let (_, identity) = open_input(&input).expect("its identity");
    let weighted = TextOptions {
        weight: Some(ColumnSelector::Index(2)),
        ..TextOptions::default()
    };
    let layout = |options: &TextOptions| {
        TextReader::open(MemorySource::new(&text[..]), options)
            .expect("an edge list")
            .layout()
            .clone()
    };
    let plain = build::parameters(&GraphOptions::default(), &layout(&TextOptions::default()));
    let parameters = build::parameters(&GraphOptions::default(), &layout(&weighted));
    assert_eq!(
        held(&dir.0.join("none.eg"), &identity, &parameters),
        Held::Nothing
    );
    assert_eq!(held(&input, &identity, &parameters), Held::NotOurs);
    assert_eq!(
        held(&dir.0, &identity, &parameters),
        Held::NotOurs,
        "a directory"
    );
    let out = dir.0.join("g.eg");
    let reader = TextReader::open(MemorySource::new(&text[..]), &weighted).expect("an edge list");
    let options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::MIN);
    let job = Job::open(&dir.0, &spec("h"), &Silent).expect("a job");
    let provenance = Provenance {
        inputs: vec![identity.clone()],
        ..Provenance::default()
    };
    let memory = Memory::unlimited();
    write(
        &reader,
        &options,
        &memory,
        job.scratch(),
        &job,
        Output::File(&out),
        provenance,
        &Silent,
        &|| true,
    )
    .expect("a graph");
    assert_eq!(held(&out, &identity, &parameters), Held::Same);
    assert_eq!(held(&out, &identity, &plain), Held::OtherGraph, "no weight");
    let directed = GraphOptions {
        directed: true,
        ..GraphOptions::default()
    };
    let other = build::parameters(&directed, &layout(&weighted));
    assert_eq!(held(&out, &identity, &other), Held::OtherGraph);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let locked = dir.0.join("locked.eg");
        std::fs::write(&locked, b"mine").expect("a file");
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).expect("mode");
        let readable = std::fs::File::open(&locked).is_ok();
        if !readable {
            assert_eq!(held(&locked, &identity, &parameters), Held::NotOurs);
        }
    }
}

#[test]
fn the_identity_sees_a_change_of_the_same_size_and_time() {
    let dir = Dir::new("identity");
    let input = dir.0.join("e.txt");
    std::fs::write(&input, b"1,2\n2,3\n").expect("an input");
    let (_, first) = open_input(&input).expect("its identity");
    let time = std::fs::metadata(&input)
        .and_then(|m| m.modified())
        .expect("a time");
    std::fs::write(&input, b"1,2\n2,4\n").expect("the same size");
    let file = std::fs::File::options()
        .write(true)
        .open(&input)
        .expect("the file");
    file.set_modified(time).expect("the old time");
    let (_, second) = open_input(&input).expect("its identity");
    assert_eq!(
        (first.bytes, first.modified),
        (second.bytes, second.modified)
    );
    assert_ne!(first.digest, second.digest);
    assert_eq!(
        open_input(&dir.0.join(".").join("e.txt"))
            .expect("again")
            .1
            .name,
        first.name
    );
}
