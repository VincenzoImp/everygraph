// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A job that stops and continues (`docs/ux-contract.md` § 5): its scratch directory
//! `.everygraph-ID`, the manifest that names the phases kept there, and the checks of
//! R-7 that decide what a new run of the same job uses.
//!
//! # The protocol
//!
//! A later run trusts the directory only through these steps, in this order, so that a
//! crash at any moment leaves a state that the next run reads correctly. The model in
//! `tests/all/crash.rs` replays every crash state of every step, ALICE-style.
//!
//! 1. A kept file is written and synced before a manifest names it.
//! 2. The manifest is written to `manifest.json.tmp`, synced, and renamed over
//!    `manifest.json` by [`everygraph_io::persist`], which then syncs the directory. So
//!    a manifest is always whole, the old one or the new one, and the files it names in
//!    the directory are durable entries.
//! 3. A run uses a kept file only once its size and hash match the manifest (R-7).
//! 4. On success the kept files are removed, then the manifest, then the directory;
//!    then the graph takes its name. A crash in between leaves a manifest that names
//!    missing files, or no manifest, and the next run starts again.
//!
//! A directory with no manifest and no live owner holds nothing a run can use: the
//! next run of a job whose name it has takes it over.

use std::collections::BTreeMap;
use std::fmt;
use std::fs::File;
use std::io::{self, BufWriter, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Instant, UNIX_EPOCH};

use everygraph_core::{ByteSink, ByteSource, Memory, MemoryKind, widen};
use everygraph_format::container::{Container, Input};
use everygraph_io::{FileSink, MmapSource, now_ns};
use serde_json::{Map, Value, json};
use xxhash_rust::xxh3::Xxh3;

use super::{JobScratch, WriteError, io_error};
use crate::build::{BuildError, BuildPhase, KeyCounts, Keys, Progress, Regime, Report, Stoppable};
use crate::ids::Dictionary;
use crate::text::{TextOptions, TextReader};

/// The version of the algorithm of each phase whose output a job keeps (R-4, R-7).
/// Raise one when a change makes that phase write other bytes, or read its kept files
/// otherwise: a run then makes the phase again instead of using what an older
/// Everygraph kept.
const VERSIONS: [(BuildPhase, u64); 3] = [
    (BuildPhase::Reading, 1),
    (BuildPhase::Identifiers, 2),
    (BuildPhase::Building, 1),
];

const MANIFEST: &str = "manifest.json";
const MANIFEST_TMP: &str = "manifest.json.tmp";
const LOCK: &str = "lock";
/// The digest of each block's identifiers ([`Keys::blocks`]).
const BLOCKS: &str = "blocks";
/// The plain copy of a compressed input.
const PLAIN: &str = "plain";

/// The file operations of a job's directory: [`Disk`], or in a test a store that fails
/// or that models what a crash keeps.
pub trait Store: Sync {
    /// A file being written.
    type File: ByteSink + Send + Sync;
    /// A file read back.
    type Source: ByteSource + Send + Sync;
    /// What holds a directory for one run.
    type Lock: Send + Sync;

    /// Makes the directory `path`; fails with [`io::ErrorKind::AlreadyExists`] if it is
    /// there.
    ///
    /// # Errors
    ///
    /// The directory cannot be made.
    fn create_dir(&self, path: &Path) -> io::Result<()>;

    /// Whether `path` is a directory of the user running this process, and not a link:
    /// the only kind of directory a job takes over, empties or removes.
    fn owned(&self, path: &Path) -> bool;

    /// Holds the lock file `path`, made if needed, until the lock is dropped, and writes
    /// `mark` in it: `None` when a live process holds it.
    ///
    /// # Errors
    ///
    /// The file cannot be made, locked or written.
    fn lock(&self, path: &Path, mark: &str) -> io::Result<Option<Self::Lock>>;

    /// Makes `path` empty, or a new file.
    ///
    /// # Errors
    ///
    /// The file cannot be made.
    fn create(&self, path: &Path) -> io::Result<Self::File>;

    /// Opens `path` to read.
    ///
    /// # Errors
    ///
    /// The file cannot be opened.
    fn open(&self, path: &Path) -> io::Result<Self::Source>;

    /// Renames `from` over `to` and syncs the directory of `to`
    /// ([`everygraph_io::persist`]).
    ///
    /// # Errors
    ///
    /// The rename or the sync failed.
    fn persist(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Removes the file `path`.
    ///
    /// # Errors
    ///
    /// The file cannot be removed.
    fn remove_file(&self, path: &Path) -> io::Result<()>;

    /// Removes the empty directory `path`.
    ///
    /// # Errors
    ///
    /// The directory cannot be removed.
    fn remove_dir(&self, path: &Path) -> io::Result<()>;

    /// The names in the directory `path`.
    ///
    /// # Errors
    ///
    /// The directory cannot be read.
    fn list(&self, path: &Path) -> io::Result<Vec<String>>;
}

/// The file system.
#[derive(Clone, Copy, Debug, Default)]
pub struct Disk;

impl Store for Disk {
    type File = FileSink;
    type Source = MmapSource;
    type Lock = File;

    /// Private to the user on Unix (0700).
    fn create_dir(&self, path: &Path) -> io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            std::fs::DirBuilder::new().mode(0o700).create(path)
        }
        #[cfg(not(unix))]
        {
            std::fs::DirBuilder::new().create(path)
        }
    }

    /// On Unix: a directory, not a link, of this user, that no one else can write. On
    /// Windows the owner is not checked: a directory there is the user's if the user
    /// chose its folder.
    fn owned(&self, path: &Path) -> bool {
        let Ok(meta) = std::fs::symlink_metadata(path) else {
            return false;
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            meta.is_dir()
                && meta.uid() == rustix::process::geteuid().as_raw()
                && meta.mode() & 0o022 == 0
        }
        #[cfg(not(unix))]
        {
            meta.is_dir()
        }
    }

    /// The file locked is the one at `path` once the lock is taken: a run that removed
    /// it (`close`) in between leaves a file no other run will find, so the lock is
    /// taken again on the file now there.
    fn lock(&self, path: &Path, mark: &str) -> io::Result<Option<File>> {
        // A file removed under each try means runs are ending and starting: busy.
        for _ in 0..8 {
            let mut file = File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(path)?;
            match file.try_lock() {
                Ok(()) => {}
                Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
                Err(std::fs::TryLockError::Error(e)) => return Err(e),
            }
            if !still_named(&file, path)? {
                continue;
            }
            file.set_len(0)?;
            file.write_all(mark.as_bytes())?;
            return Ok(Some(file));
        }
        Ok(None)
    }

    fn create(&self, path: &Path) -> io::Result<FileSink> {
        FileSink::create(path)
    }

    fn open(&self, path: &Path) -> io::Result<MmapSource> {
        MmapSource::open(path)
    }

    fn persist(&self, from: &Path, to: &Path) -> io::Result<()> {
        everygraph_io::persist(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        std::fs::remove_dir(path)
    }

    fn list(&self, path: &Path) -> io::Result<Vec<String>> {
        std::fs::read_dir(path)?
            .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
            .collect()
    }
}

/// How a job was asked for: what names it (R-4) and what its manifest records (R-5).
/// The default names no input, no output and no parameter: a job of a test or a tool.
#[derive(Clone, Debug, Default)]
pub struct Spec {
    /// `ingest`.
    pub operation: &'static str,
    /// The input's identity ([`super::open_input`]); its name is the canonical path.
    pub input: Input,
    /// The destination: a canonical path, or the words a caller uses when it decides
    /// later.
    pub output: String,
    /// Every parameter that changes what a phase writes ([`crate::build::parameters`]).
    pub parameters: BTreeMap<String, String>,
    /// The call, as the stop block and the `old-scratch` warning quote it.
    pub call: Call,
    /// The memory budget of this run.
    pub budget_bytes: u64,
    /// The threads of this run.
    pub threads: usize,
}

/// The same job asked for on each surface (`docs/ux-contract.md` § 5.4, `resume`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Call {
    /// `eg.read("transfers.parquet", …)`.
    pub python: String,
    /// `everygraph ingest transfers.parquet …`.
    pub command: String,
}

impl Spec {
    /// The job's fingerprint (R-4): XXH3-128 of the operation, the input's path, the
    /// output and the parameters. Not the input's identity, the phases' versions, the
    /// budget or the threads: those are checked against the manifest (R-7).
    #[must_use]
    pub fn fingerprint(&self) -> u128 {
        let mut parts = vec![
            self.operation.to_owned(),
            self.input.name.clone(),
            self.output.clone(),
        ];
        parts.extend(self.parameters.iter().map(|(k, v)| format!("{k}={v}")));
        super::fingerprint(&parts)
    }
}

/// Why kept work is not used (the four cases of R-7 after the first two, in their
/// order), and the phase that runs again first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restart {
    /// The input is not the one the kept work was made of: the directory was removed.
    InputChanged,
    /// The algorithm of this phase, or of one before it, changed.
    Version(BuildPhase),
    /// This phase's kept layout does not fit the budget.
    Layout(BuildPhase),
    /// A file of this phase is missing or damaged.
    Missing(BuildPhase),
}

/// What a job found when it was opened.
#[derive(Clone, Debug, PartialEq)]
pub struct ResumePoint {
    /// The phases kept, in order: the run begins after them.
    pub kept: Vec<BuildPhase>,
    /// When the run that kept them stopped, in nanoseconds since 1970-01-01 UTC; `None`
    /// for a new job.
    pub stopped: Option<i64>,
    /// Kept work not used, with why.
    pub restarts: Vec<Restart>,
}

/// Why a job could not be opened.
#[derive(Debug)]
pub enum JobError {
    /// Another run of this job holds the directory (R-7).
    Busy(PathBuf),
    /// The caller asked to stop while the kept work was checked; nothing was changed,
    /// and this is what the directory keeps.
    Stopped(Leftover),
    /// The directory could not be made, read or written.
    Io {
        /// The file or directory.
        path: PathBuf,
        /// What the system said.
        error: io::Error,
    },
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy(dir) => write!(f, "another run of this job holds {}", dir.display()),
            Self::Stopped(_) => f.write_str("stopped at the caller's request"),
            Self::Io { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for JobError {}

fn job_io(path: &Path) -> impl FnOnce(io::Error) -> JobError + '_ {
    move |error| JobError::Io {
        path: path.to_path_buf(),
        error,
    }
}

/// What a clean stop left (`docs/ux-contract.md` § 5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leftover {
    /// The phases kept.
    pub kept: Vec<BuildPhase>,
    /// The scratch directory, when it holds kept work.
    pub scratch: Option<PathBuf>,
    /// Its bytes.
    pub bytes: u64,
    /// `NAME.eg.partial`, when it is kept.
    pub partial: Option<PathBuf>,
}

/// One kept file: its name in the directory, its bytes and its hash.
#[derive(Clone, Debug, PartialEq, Eq)]
struct KeptFile {
    name: String,
    bytes: u64,
    hash: String,
}

/// What one phase of a job wrote, and how long it took ([`Job::wrote`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseWrite {
    /// The phase.
    pub phase: BuildPhase,
    /// The bytes it wrote: the files it keeps and its spills.
    pub bytes: u64,
    /// The seconds it took, measured when it ran.
    pub seconds: f64,
}

/// What an ingest wrote, as its report gives it (`docs/ux-contract.md` § 4.7, `written`):
/// the bytes in all, the bytes per edge of the `edges` stored, and for each phase its
/// bytes and its measured write rate, the bytes over the seconds it took; a rate or a
/// share that cannot be computed is null.
#[must_use]
pub fn written(wrote: &[PhaseWrite], edges: u64) -> Value {
    #[expect(clippy::cast_precision_loss, reason = "a printed rate")]
    let ratio = |bytes: u64, of: f64| (of > 0.0).then(|| bytes as f64 / of);
    let total: u64 = wrote.iter().map(|w| w.bytes).sum();
    #[expect(clippy::cast_precision_loss, reason = "a count of edges, for a ratio")]
    let edges = edges as f64;
    let phases: Vec<Value> = wrote
        .iter()
        .map(|w| {
            json!({
                "phase": w.phase.name(),
                "bytes": w.bytes,
                "seconds": w.seconds,
                "bytes_per_second": ratio(w.bytes, w.seconds),
            })
        })
        .collect();
    json!({"bytes": total, "bytes_per_edge": ratio(total, edges), "phases": phases})
}

/// One finished phase in the manifest.
#[derive(Clone, Debug, PartialEq)]
struct Done {
    phase: BuildPhase,
    finished: i64,
    elapsed_seconds: f64,
    detail: Map<String, Value>,
    layout: Map<String, Value>,
    files: Vec<KeptFile>,
}

/// The manifest of R-5.
#[derive(Clone, Debug, PartialEq)]
struct Manifest {
    fingerprint: String,
    operation: String,
    parameters: BTreeMap<String, String>,
    call: Call,
    engine: String,
    versions: Vec<(String, u64)>,
    input: Input,
    output: String,
    partial: Option<PathBuf>,
    done: Vec<Done>,
    budget_bytes: u64,
    threads: usize,
    started: i64,
    stopped: Option<i64>,
    owner: Option<(String, u32)>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The name of this computer, as the manifest's `owner` records it.
fn host() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .map_or_else(String::new, |h| h.trim().to_owned())
}

fn version(phase: BuildPhase) -> u64 {
    VERSIONS
        .iter()
        .find(|(p, _)| *p == phase)
        .map_or(0, |(_, v)| *v)
}

fn phase_named(name: &str) -> Option<BuildPhase> {
    [
        BuildPhase::Reading,
        BuildPhase::Identifiers,
        BuildPhase::Building,
        BuildPhase::Checking,
    ]
    .into_iter()
    .find(|p| p.name() == name)
}

impl Manifest {
    fn new(spec: &Spec, fingerprint: u128) -> Self {
        Self {
            fingerprint: format!("{fingerprint:032x}"),
            operation: spec.operation.to_owned(),
            parameters: spec.parameters.clone(),
            call: spec.call.clone(),
            engine: format!("everygraph {}", env!("CARGO_PKG_VERSION")),
            versions: VERSIONS
                .iter()
                .map(|(p, v)| (p.name().to_owned(), *v))
                .collect(),
            input: spec.input.clone(),
            output: spec.output.clone(),
            partial: None,
            done: Vec::new(),
            budget_bytes: spec.budget_bytes,
            threads: spec.threads,
            started: now_ns().unwrap_or(0),
            stopped: None,
            owner: Some((host(), std::process::id())),
        }
    }

    fn to_json(&self) -> Value {
        let input = &self.input;
        let phases: Vec<Value> = [
            BuildPhase::Reading,
            BuildPhase::Identifiers,
            BuildPhase::Building,
        ]
        .into_iter()
        .map(|phase| match self.done.iter().find(|d| d.phase == phase) {
            Some(d) => json!({
                "name": phase.name(),
                "state": "done",
                "finished": d.finished,
                "elapsed_seconds": d.elapsed_seconds,
                "detail": d.detail,
                "layout": d.layout,
                "files": d.files.iter().map(|f| json!({
                    "name": f.name, "bytes": f.bytes, "hash": f.hash,
                })).collect::<Vec<_>>(),
            }),
            None => json!({"name": phase.name()}),
        })
        .collect();
        json!({
            "schema": 1,
            "fingerprint": self.fingerprint,
            "operation": self.operation,
            "parameters": self.parameters,
            "call": {"python": self.call.python, "command": self.call.command},
            "engine": self.engine,
            "phase_versions": self.versions.iter().map(|(k, v)| (k.clone(), Value::from(*v))).collect::<Map<String, Value>>(),
            "input": {
                "path": input.name,
                "bytes": input.bytes,
                "modified": input.modified,
                "sample_hash": format!("{}:{}", input.algorithm, hex(&input.digest)),
            },
            "output": {
                "path": self.output,
                "partial": self.partial.as_ref().map(|p| p.display().to_string()),
            },
            "phases": phases,
            "budget_bytes": self.budget_bytes,
            "threads": self.threads,
            "deterministic": true,
            "started": self.started,
            "stopped": self.stopped,
            "owner": self.owner.as_ref().map(|(host, pid)| json!({"host": host, "pid": pid})),
        })
    }

    /// The manifest in `bytes`; `None` for anything else, which a run never trusts.
    fn parse(bytes: &[u8]) -> Option<Self> {
        let v: Value = serde_json::from_slice(bytes).ok()?;
        if v["schema"] != 1 {
            return None;
        }
        let text = |v: &Value| v.as_str().map(str::to_owned);
        let int = |v: &Value| v.as_i64();
        let count = |v: &Value| v.as_u64();
        let input = &v["input"];
        let (algorithm, digest) = input["sample_hash"].as_str()?.split_once(':')?;
        let digest = (0..digest.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(digest.get(i..i + 2)?, 16).ok())
            .collect::<Option<Vec<u8>>>()?;
        let mut done = Vec::new();
        for p in v["phases"].as_array()? {
            if p["state"] != "done" {
                continue;
            }
            let files = p["files"]
                .as_array()?
                .iter()
                .map(|f| {
                    Some(KeptFile {
                        name: text(&f["name"])?,
                        bytes: count(&f["bytes"])?,
                        hash: text(&f["hash"])?,
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            done.push(Done {
                phase: phase_named(p["name"].as_str()?)?,
                finished: int(&p["finished"])?,
                elapsed_seconds: p["elapsed_seconds"].as_f64()?,
                detail: p["detail"].as_object()?.clone(),
                layout: p["layout"].as_object()?.clone(),
                files,
            });
        }
        let owner = match &v["owner"] {
            Value::Null => None,
            o => Some((text(&o["host"])?, u32::try_from(count(&o["pid"])?).ok()?)),
        };
        Some(Self {
            fingerprint: text(&v["fingerprint"])?,
            operation: text(&v["operation"])?,
            parameters: v["parameters"]
                .as_object()?
                .iter()
                .map(|(k, v)| Some((k.clone(), text(v)?)))
                .collect::<Option<_>>()?,
            call: Call {
                python: text(&v["call"]["python"])?,
                command: text(&v["call"]["command"])?,
            },
            engine: text(&v["engine"])?,
            versions: v["phase_versions"]
                .as_object()?
                .iter()
                .map(|(k, v)| Some((k.clone(), count(v)?)))
                .collect::<Option<_>>()?,
            input: Input {
                name: text(&input["path"])?,
                bytes: count(&input["bytes"])?,
                modified: int(&input["modified"]),
                algorithm: algorithm.to_owned(),
                digest,
            },
            output: text(&v["output"]["path"])?,
            partial: text(&v["output"]["partial"]).map(PathBuf::from),
            done,
            budget_bytes: count(&v["budget_bytes"])?,
            threads: usize::try_from(count(&v["threads"])?).ok()?,
            started: int(&v["started"])?,
            stopped: int(&v["stopped"]),
            owner,
        })
    }

    /// When the run that wrote this stopped: its stop, else its last phase, else its
    /// start (a hard stop records nothing).
    fn stopped_at(&self) -> i64 {
        self.stopped
            .or_else(|| self.done.iter().map(|d| d.finished).max())
            .unwrap_or(self.started)
    }
}

fn order(phase: BuildPhase) -> usize {
    match phase {
        BuildPhase::Reading => 0,
        BuildPhase::Identifiers => 1,
        BuildPhase::Building => 2,
        BuildPhase::Checking => 3,
    }
}

/// The first phase of the checkpoint that holds `phase`: `reading` and `identifiers`
/// are kept together, since what `reading` makes is the dictionary's to keep.
fn checkpoint_start(phase: BuildPhase) -> BuildPhase {
    match phase {
        BuildPhase::Identifiers => BuildPhase::Reading,
        other => other,
    }
}

/// Size and hash of the file at `path` (XXH3-128 of its bytes), read through `store`
/// until `progress` asks to stop.
fn file_hash<F: Store>(
    store: &F,
    path: &Path,
    progress: &dyn Progress,
) -> io::Result<(u64, String)> {
    let source = Stoppable {
        source: store.open(path)?,
        progress,
    };
    let mut hasher = Xxh3::new();
    let mut buf = vec![0_u8; 1 << 20];
    let mut at = 0;
    while at < source.len() {
        let n = usize::try_from((source.len() - at).min(widen(buf.len()))).unwrap_or(0);
        source
            .read_at(at, &mut buf[..n])
            .map_err(io::Error::other)?;
        hasher.update(&buf[..n]);
        at += widen(n);
    }
    Ok((source.len(), format!("{:032x}", hasher.digest128())))
}

/// Size and hash of the graph file at `path`: its length and XXH3-128 of its table of
/// contents (names, kinds, lengths and BLAKE3 hashes of its sections). With `verify`,
/// every section is first read against its hash, until `verify` asks to stop.
fn graph_hash<F: Store>(
    store: &F,
    path: &Path,
    verify: Option<&dyn Progress>,
) -> io::Result<(u64, String)> {
    let source = store.open(path)?;
    let len = source.len();
    let file = Container::open(source).map_err(io::Error::other)?;
    if let Some(progress) = verify {
        let source = Stoppable {
            source: file.source(),
            progress,
        };
        Container::open(source)
            .and_then(|f| f.verify_all())
            .map_err(io::Error::other)?;
    }
    let mut hasher = Xxh3::new();
    for e in file.entries() {
        hasher.update(e.name.as_bytes());
        hasher.update(&[0]);
        hasher.update(&e.kind.code().to_le_bytes());
        hasher.update(&e.len.to_le_bytes());
        hasher.update(&e.hash);
    }
    Ok((len, format!("{:032x}", hasher.digest128())))
}

/// Writes through a [`ByteSink`] front to back, and hashes what it wrote; fails once
/// `progress` asks to stop.
struct Appender<'a, K> {
    sink: &'a mut K,
    at: u64,
    hasher: Xxh3,
    progress: &'a dyn Progress,
}

impl<K: ByteSink> io::Write for Appender<'_, K> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.progress.stopped() {
            // Not `Interrupted`, which `write_all` retries.
            return Err(io::Error::other("stopped at the caller's request"));
        }
        self.sink.write_at(self.at, buf).map_err(io::Error::other)?;
        self.hasher.update(buf);
        self.at += widen(buf.len());
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A job: its directory, held for this run, and its manifest.
pub struct Job<F: Store = Disk> {
    store: F,
    dir: PathBuf,
    scratch: JobScratch,
    id: String,
    found: ResumePoint,
    state: Mutex<State<F>>,
}

struct State<F: Store> {
    manifest: Manifest,
    /// The directory, held for this run; `None` once it is closed or left.
    lock: Option<F::Lock>,
    /// The plain copy of a compressed input, written and not yet synced.
    plain: Option<(F::File, KeptFile)>,
    /// When this run's current phase began.
    since: Instant,
    /// The directory could not be removed: on Windows, a file in it was still open or
    /// mapped. Tried again when the job is dropped.
    leftover: bool,
}

impl<F: Store> fmt::Debug for Job<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Job")
            .field("dir", &self.dir)
            .field("found", &self.found)
            .finish_non_exhaustive()
    }
}

impl Job<Disk> {
    /// Opens the job `spec` in `root` on the file system ([`Job::open_in`]).
    ///
    /// # Errors
    ///
    /// As [`Job::open_in`].
    pub fn open(root: &Path, spec: &Spec, progress: &dyn Progress) -> Result<Self, JobError> {
        Self::open_in(Disk, root, spec, progress)
    }
}

impl<F: Store> Job<F> {
    /// Opens the job `spec` in `root`, through `store`: finds its directory
    /// `.everygraph-ID` (`ID` the first four hexadecimal digits of the fingerprint, more
    /// when that name holds another job), holds it for this run, and decides with the
    /// checks of R-7 which kept phases this run uses; `progress` can stop the checks.
    /// Files of the directory that no kept phase lists are removed, and a kept partial
    /// graph that is not used. A name that is a link, or another user's directory, is
    /// passed over.
    ///
    /// # Errors
    ///
    /// [`JobError::Busy`] when a live run holds the directory; [`JobError::Stopped`]
    /// when `progress` asked to stop; [`JobError::Io`] when it cannot be made, read or
    /// written.
    pub fn open_in(
        store: F,
        root: &Path,
        spec: &Spec,
        progress: &dyn Progress,
    ) -> Result<Self, JobError> {
        let fingerprint = spec.fingerprint();
        let full = format!("{fingerprint:032x}");
        for digits in 4..=full.len() {
            let dir = root.join(format!(".everygraph-{}", &full[..digits]));
            let made = match store.create_dir(&dir) {
                Ok(()) => true,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => false,
                Err(e) => return Err(job_io(&dir)(e)),
            };
            if !made && !store.owned(&dir) {
                continue;
            }
            let manifest = if made {
                None
            } else {
                store
                    .open(&dir.join(MANIFEST))
                    .ok()
                    .and_then(|s| read_all(&s))
                    .and_then(|b| Manifest::parse(&b))
            };
            if manifest.as_ref().is_some_and(|m| m.fingerprint != full) {
                continue;
            }
            let lock = store.lock(&dir.join(LOCK), &full).map_err(job_io(&dir))?;
            let Some(lock) = lock else {
                // A live run: of this job unless its lock file names another.
                if holder(&store, &dir).is_some_and(|other| other != full) {
                    continue;
                }
                return Err(JobError::Busy(dir));
            };
            return Self::held(store, dir, lock, manifest, spec, fingerprint, progress);
        }
        Err(JobError::Io {
            path: root.to_path_buf(),
            error: io::Error::new(
                io::ErrorKind::AlreadyExists,
                "every name of this job's scratch directory is taken",
            ),
        })
    }

    fn held(
        store: F,
        dir: PathBuf,
        lock: F::Lock,
        old: Option<Manifest>,
        spec: &Spec,
        fingerprint: u128,
        progress: &dyn Progress,
    ) -> Result<Self, JobError> {
        let mut manifest = Manifest::new(spec, fingerprint);
        let mut found = ResumePoint {
            kept: Vec::new(),
            stopped: None,
            restarts: Vec::new(),
        };
        if let Some(old) = old {
            found.stopped = Some(old.stopped_at());
            manifest.started = old.started;
            let i = &old.input;
            let same_input = (&i.name, i.bytes, i.modified, &i.algorithm, &i.digest)
                == (
                    &spec.input.name,
                    spec.input.bytes,
                    spec.input.modified,
                    &spec.input.algorithm,
                    &spec.input.digest,
                );
            if same_input {
                let (done, partial, restarts) =
                    usable(&store, &dir, &old, spec.budget_bytes, progress)?;
                found.restarts = restarts;
                manifest.done = done;
                manifest.partial = partial;
            } else {
                found.restarts.push(Restart::InputChanged);
                manifest.started = now_ns().unwrap_or(0);
            }
            // The fingerprint matched: a kept partial graph that is not used is this
            // job's, and nothing else will name it (C-3).
            if let Some(partial) = old.partial.filter(|p| manifest.partial.as_ref() != Some(p)) {
                let _ = store.remove_file(&partial);
            }
        }
        found.kept = manifest
            .done
            .iter()
            .map(|d| d.phase)
            .collect::<Vec<BuildPhase>>();
        let id = format!("{:016x}", fingerprint >> 64);
        let job = Self {
            scratch: JobScratch::within(dir.clone()),
            store,
            dir,
            id,
            found,
            state: Mutex::new(State {
                manifest,
                lock: Some(lock),
                plain: None,
                since: Instant::now(),
                leftover: false,
            }),
        };
        job.sweep(&job.state())?;
        job.write_manifest(&job.state())?;
        Ok(job)
    }

    fn state(&self) -> MutexGuard<'_, State<F>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Removes every file of the directory that the manifest does not list.
    fn sweep(&self, state: &State<F>) -> Result<(), JobError> {
        let listed: Vec<&str> = state
            .manifest
            .done
            .iter()
            .flat_map(|d| &d.files)
            .map(|f| f.name.as_str())
            .chain([MANIFEST, LOCK])
            .collect();
        for name in self.store.list(&self.dir).map_err(job_io(&self.dir))? {
            if !listed.contains(&name.as_str()) {
                let path = self.dir.join(&name);
                match self.store.remove_file(&path) {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => {
                        return Err(job_io(&path)(e));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /// Writes the manifest of `state` (steps 1 and 2 of the protocol).
    fn write_manifest(&self, state: &State<F>) -> Result<(), JobError> {
        let tmp = self.dir.join(MANIFEST_TMP);
        let text = serde_json::to_vec_pretty(&state.manifest.to_json()).expect("JSON");
        let mut file = self.store.create(&tmp).map_err(job_io(&tmp))?;
        let failed = |e| job_io(&tmp)(io::Error::other(e));
        file.write_at(0, &text).map_err(failed)?;
        file.sync().map_err(failed)?;
        drop(file);
        self.store
            .persist(&tmp, &self.dir.join(MANIFEST))
            .map_err(job_io(&self.dir))
    }

    /// The job's identifier in events and documents: the first 16 hexadecimal digits of
    /// its fingerprint (G-19).
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The directory.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The store of the directory, where the partial graph is written too.
    pub(super) fn store(&self) -> &F {
        &self.store
    }

    /// Where the build spills: files in the directory, unlinked once made.
    #[must_use]
    pub fn scratch(&self) -> &JobScratch {
        &self.scratch
    }

    /// The input's identity, as the job was asked for.
    #[must_use]
    pub fn input(&self) -> Input {
        self.state().manifest.input.clone()
    }

    /// What opening the job found.
    #[must_use]
    pub fn found(&self) -> &ResumePoint {
        &self.found
    }

    /// Whether `phase` is kept and this run does not make it again.
    #[must_use]
    pub fn kept(&self, phase: BuildPhase) -> bool {
        self.state().manifest.done.iter().any(|d| d.phase == phase)
    }

    /// What phase `phase` recorded when it finished, if it is kept: its counts.
    #[must_use]
    pub fn detail(&self, phase: BuildPhase) -> Option<Map<String, Value>> {
        let state = self.state();
        let done = state.manifest.done.iter().find(|d| d.phase == phase)?;
        Some(done.detail.clone())
    }

    /// What each finished phase wrote, in order, as its record says: the bytes of the
    /// files it keeps (the dictionary, the plain copy, the graph) and of what it spilled,
    /// and the seconds it took when it ran. A phase that wrote nothing is left out.
    #[must_use]
    pub fn wrote(&self) -> Vec<PhaseWrite> {
        self.state()
            .manifest
            .done
            .iter()
            .map(|d| {
                let spilled = d.detail.get("spilled_bytes").and_then(Value::as_u64);
                PhaseWrite {
                    phase: d.phase,
                    bytes: d.files.iter().map(|f| f.bytes).sum::<u64>() + spilled.unwrap_or(0),
                    seconds: d.elapsed_seconds,
                }
            })
            .filter(|w| w.bytes > 0)
            .collect()
    }

    /// The bytes the directory holds.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.state()
            .manifest
            .done
            .iter()
            .flat_map(|d| &d.files)
            .map(|f| f.bytes)
            .sum()
    }

    /// Records `phase` as finished with `files`, and writes the manifest.
    fn finish_phase(
        &self,
        state: &mut State<F>,
        phase: BuildPhase,
        detail: Map<String, Value>,
        files: Vec<KeptFile>,
    ) -> Result<(), JobError> {
        let elapsed_seconds = state.since.elapsed().as_secs_f64();
        state.since = Instant::now();
        state.manifest.done.push(Done {
            phase,
            finished: now_ns().unwrap_or(0),
            elapsed_seconds,
            detail,
            layout: Map::new(),
            files,
        });
        self.write_manifest(state)
    }

    /// The plain copy of the compressed input of `reader`, opened with `options`: the
    /// kept one when `identifiers` is kept, else a new one, kept with the dictionary.
    ///
    /// # Errors
    ///
    /// [`WriteError::Build`] when the input cannot be decompressed, or the copy read;
    /// [`WriteError::Io`] when the copy cannot be written.
    pub fn plain<S: ByteSource + Sync>(
        &self,
        reader: &TextReader<S>,
        options: &TextOptions,
        progress: &dyn Progress,
    ) -> Result<TextReader<F::Source>, WriteError> {
        let path = self.dir.join(PLAIN);
        let reopen = |path: &Path| {
            let copy = self.store.open(path).map_err(io_error(path))?;
            TextReader::open(copy, options).map_err(|e| WriteError::Build(e.into()))
        };
        if self.kept(BuildPhase::Identifiers) {
            return reopen(&path);
        }
        let mut file = self.store.create(&path).map_err(io_error(&path))?;
        let mut appender = Appender {
            sink: &mut file,
            at: 0,
            hasher: Xxh3::new(),
            progress,
        };
        let mut writer = BufWriter::with_capacity(1 << 20, &mut appender);
        reader.decompress_into(&mut writer).map_err(|e| {
            WriteError::Build(if progress.stopped() {
                BuildError::Stopped
            } else {
                BuildError::Text(e)
            })
        })?;
        writer.flush().map_err(|e| {
            if progress.stopped() {
                WriteError::Build(BuildError::Stopped)
            } else {
                io_error(&path)(e)
            }
        })?;
        drop(writer);
        let kept = KeptFile {
            name: PLAIN.to_owned(),
            bytes: appender.at,
            hash: format!("{:032x}", appender.hasher.digest128()),
        };
        self.state().plain = Some((file, kept));
        reopen(&path)
    }

    /// Keeps `keys`, what `reading` and `identifiers` made: the dictionary's sections
    /// and the blocks' digests as files, with the plain copy of a compressed input, all
    /// synced; then the manifest names them.
    ///
    /// # Errors
    ///
    /// [`WriteError::Io`] when a file cannot be written; [`WriteError::Build`] when a
    /// section cannot be read or `memory` cannot hold the copy's buffer.
    pub fn keep_keys<D: ByteSource>(
        &self,
        keys: &Keys<'_, D>,
        memory: &Memory,
    ) -> Result<(), WriteError> {
        const PIECE: usize = 1 << 20;
        let _held = memory
            .reserve("a kept file's copy", MemoryKind::Anonymous, widen(PIECE))
            .map_err(|e| WriteError::Build(e.into()))?;
        let mut buf = vec![0_u8; PIECE];
        let mut files = Vec::new();
        let blocks = keys.blocks();
        let sources = keys
            .dictionary()
            .sections()
            .map(|(name, s)| (name, s as &dyn ByteSource));
        let blocks_source = everygraph_core::MemorySource::new(&blocks[..]);
        for (name, source) in sources.chain([(BLOCKS, &blocks_source as &dyn ByteSource)]) {
            let path = self.dir.join(name);
            let mut file = self.store.create(&path).map_err(io_error(&path))?;
            let failed = |e| io_error(&path)(io::Error::other(e));
            let mut hasher = Xxh3::new();
            let mut at = 0;
            while at < source.len() {
                let n = usize::try_from((source.len() - at).min(widen(PIECE))).unwrap_or(0);
                source
                    .read_at(at, &mut buf[..n])
                    .map_err(|e| WriteError::Build(BuildError::scratch_read(e)))?;
                file.write_at(at, &buf[..n]).map_err(failed)?;
                hasher.update(&buf[..n]);
                at += widen(n);
            }
            file.sync().map_err(failed)?;
            files.push(KeptFile {
                name: name.to_owned(),
                bytes: at,
                hash: format!("{:032x}", hasher.digest128()),
            });
        }
        let mut state = self.state();
        if let Some((mut file, kept)) = state.plain.take() {
            let path = self.dir.join(PLAIN);
            file.sync()
                .map_err(|e| io_error(&path)(io::Error::other(e)))?;
            files.push(kept);
        }
        let counts = keys.counts();
        let rows = json!({"rows": counts.rows});
        let reading = rows.as_object().cloned().unwrap_or_default();
        state
            .manifest
            .done
            .retain(|d| d.phase != BuildPhase::Reading);
        state.manifest.done.push(Done {
            phase: BuildPhase::Reading,
            finished: now_ns().unwrap_or(0),
            elapsed_seconds: 0.0,
            detail: reading,
            layout: Map::new(),
            files: Vec::new(),
        });
        let detail = json!({
            "identifiers": keys.dictionary().len(),
            "rows": counts.rows,
            "invalid_rows": counts.invalid_rows,
        });
        let detail = detail.as_object().cloned().unwrap_or_default();
        self.finish_phase(&mut state, BuildPhase::Identifiers, detail, files)
            .map_err(WriteError::from)
    }

    /// The kept keys, opened within `memory`.
    ///
    /// # Errors
    ///
    /// [`WriteError::Build`] when `identifiers` is not kept, or a kept file cannot be
    /// read as it was written.
    pub fn keys<'m>(&self, memory: &'m Memory) -> Result<Keys<'m, F::Source>, WriteError> {
        let (files, detail) = {
            let state = self.state();
            let done = state
                .manifest
                .done
                .iter()
                .find(|d| d.phase == BuildPhase::Identifiers)
                .ok_or(WriteError::Build(BuildError::InputChanged))?;
            (done.files.clone(), done.detail.clone())
        };
        let open = |name: &str| {
            files
                .iter()
                .any(|f| f.name == name)
                .then(|| self.store.open(&self.dir.join(name)).ok())
                .flatten()
        };
        let dictionary =
            Dictionary::open(memory.accountant(), open).map_err(|e| WriteError::Build(e.into()))?;
        let blocks_path = self.dir.join(BLOCKS);
        let blocks = open(BLOCKS)
            .and_then(|s| read_all(&s))
            .ok_or_else(|| io_error(&blocks_path)(io::ErrorKind::NotFound.into()))?;
        let count = |key: &str| detail.get(key).and_then(Value::as_u64).unwrap_or(0);
        let counts = KeyCounts {
            rows: count("rows"),
            invalid_rows: count("invalid_rows"),
        };
        Keys::from_parts(dictionary, &blocks, counts, memory).map_err(WriteError::Build)
    }

    /// Keeps the committed graph at `partial` and its `report`, what `building` made:
    /// the manifest names it.
    ///
    /// # Errors
    ///
    /// [`WriteError::Io`] when the graph cannot be read back or the manifest written.
    pub fn keep_graph(&self, partial: &Path, report: &Report) -> Result<(), WriteError> {
        let (bytes, hash) = graph_hash(&self.store, partial, None).map_err(io_error(partial))?;
        // A run of the same job from another directory finds it too.
        let partial = &super::canonical(partial);
        let mut state = self.state();
        state.manifest.partial = Some(partial.to_path_buf());
        let file = KeptFile {
            name: partial.display().to_string(),
            bytes,
            hash,
        };
        self.finish_phase(
            &mut state,
            BuildPhase::Building,
            report_json(report),
            vec![file],
        )
        .map_err(WriteError::from)
    }

    /// The report of the kept graph, if `building` is kept.
    #[must_use]
    pub fn kept_graph(&self) -> Option<Report> {
        self.detail(BuildPhase::Building).map(|d| report_of(&d))
    }

    /// The job succeeded: removes its directory (step 4 of the protocol), then renames
    /// `partial` over `output`.
    ///
    /// # Errors
    ///
    /// [`WriteError::Io`] when the rename fails.
    pub fn succeed(&self, partial: &Path, output: &Path) -> Result<(), WriteError> {
        self.remove();
        self.store
            .persist(partial, output)
            .map_err(io_error(output))
    }

    /// The job succeeded with a graph in memory: removes its directory.
    pub fn succeed_in_memory(&self) {
        self.remove();
    }

    /// A clean stop: the files of the phase that was running are removed, the manifest
    /// records the stop, and the directory stays when it holds a finished phase
    /// (`docs/ux-contract.md` C-3). Returns what is left.
    #[must_use]
    pub fn stop(&self) -> Leftover {
        self.leave(&mut self.state())
    }

    /// The job failed: its directory is removed, unless `keep` and a phase is kept,
    /// which a run once the cause is fixed can use (C-8). Returns what is left.
    #[must_use]
    pub fn fail(&self, keep: bool) -> Leftover {
        let mut state = self.state();
        if !keep {
            state.manifest.done.clear();
        }
        self.leave(&mut state)
    }

    fn leave(&self, state: &mut State<F>) -> Leftover {
        if let Some(partial) = state.manifest.partial.clone() {
            if !state
                .manifest
                .done
                .iter()
                .any(|d| d.phase == BuildPhase::Building)
            {
                let _ = self.store.remove_file(&partial);
                state.manifest.partial = None;
            }
        }
        state.plain = None;
        let nothing = Leftover {
            kept: Vec::new(),
            scratch: None,
            bytes: 0,
            partial: None,
        };
        if state.lock.is_none() {
            return nothing;
        }
        let kept: Vec<BuildPhase> = state.manifest.done.iter().map(|d| d.phase).collect();
        if kept.is_empty() {
            close(&self.store, &self.dir, state);
            return nothing;
        }
        state.manifest.stopped = Some(now_ns().unwrap_or(0));
        state.manifest.owner = None;
        if self
            .sweep(state)
            .and_then(|()| self.write_manifest(state))
            .is_err()
        {
            state.manifest.done.clear();
            close(&self.store, &self.dir, state);
            return nothing;
        }
        state.lock = None;
        let files = state.manifest.done.iter().flat_map(|d| &d.files);
        let partial = state.manifest.partial.clone();
        let bytes = files
            .filter(|f| Some(Path::new(&f.name)) != partial.as_deref())
            .map(|f| f.bytes)
            .sum();
        Leftover {
            kept,
            scratch: Some(self.dir.clone()),
            bytes,
            partial,
        }
    }

    /// Removes the directory; the partial graph stays, for the caller to name.
    fn remove(&self) {
        let mut state = self.state();
        state.manifest.partial = None;
        close(&self.store, &self.dir, &mut state);
    }
}

/// Removes the directory of a held job, unless it is closed already: its files, then
/// the manifest, then the lock and the directory itself (step 4 of the protocol). The
/// partial graph the manifest names is removed too.
fn close<F: Store>(store: &F, dir: &Path, state: &mut State<F>) {
    let Some(lock) = state.lock.take() else {
        return;
    };
    state.plain = None;
    if let Some(partial) = state.manifest.partial.take() {
        let _ = store.remove_file(&partial);
    }
    let names = store.list(dir).unwrap_or_default();
    for name in names.iter().filter(|n| *n != MANIFEST && *n != LOCK) {
        let _ = store.remove_file(&dir.join(name));
    }
    let _ = store.remove_file(&dir.join(MANIFEST));
    if cfg!(unix) {
        // Removed while held: a run that opens it meanwhile finds its file gone when
        // it gets the lock, and takes the lock again on a new one (`Disk::lock`).
        let _ = store.remove_file(&dir.join(LOCK));
        drop(lock);
    } else {
        // Windows removes no file that is open.
        drop(lock);
        let _ = store.remove_file(&dir.join(LOCK));
    }
    state.leftover = store.remove_dir(dir).is_err();
}

impl<F: Store> Drop for Job<F> {
    /// A job dropped without [`Job::succeed`], [`Job::stop`] or [`Job::fail`] failed:
    /// nothing is kept.
    fn drop(&mut self) {
        let state = self.state.get_mut().unwrap_or_else(PoisonError::into_inner);
        close(&self.store, &self.dir, state);
        // Windows keeps a file that is mapped; Unix removes it.
        if cfg!(windows) && state.leftover {
            for name in self.store.list(&self.dir).unwrap_or_default() {
                let _ = self.store.remove_file(&self.dir.join(name));
            }
            let _ = self.store.remove_dir(&self.dir);
        }
    }
}

impl From<JobError> for WriteError {
    fn from(e: JobError) -> Self {
        match e {
            JobError::Io { path, error } => Self::Io { path, error },
            JobError::Busy(path) => Self::Io {
                path,
                error: io::Error::from(io::ErrorKind::ResourceBusy),
            },
            JobError::Stopped(_) => Self::Build(BuildError::Stopped),
        }
    }
}

/// The kept phases a run uses, its partial graph, and why the others are not used.
type Usable = (Vec<Done>, Option<PathBuf>, Vec<Restart>);

/// The phases of `old` that a run under `budget` can use, with its partial graph, and
/// why the others cannot be (R-7, the checks after the input's identity, in order).
fn usable<F: Store>(
    store: &F,
    dir: &Path,
    old: &Manifest,
    budget: u64,
    progress: &dyn Progress,
) -> Result<Usable, JobError> {
    let mut done = old.done.clone();
    done.sort_by_key(|d| order(d.phase));
    // Only a prefix of phases can be used, and only whole checkpoints.
    let prefix = done
        .iter()
        .enumerate()
        .take_while(|(i, d)| order(d.phase) == *i)
        .count();
    done.truncate(prefix);
    let mut restarts = Vec::new();
    let mut cut = |done: &mut Vec<Done>, at: usize, why: fn(BuildPhase) -> Restart| {
        let start = checkpoint_start(done[at].phase);
        done.retain(|d| order(d.phase) < order(start));
        restarts.push(why(start));
    };
    let versions: BTreeMap<&str, u64> =
        old.versions.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    if let Some(at) = done
        .iter()
        .position(|d| versions.get(d.phase.name()) != Some(&version(d.phase)))
    {
        cut(&mut done, at, Restart::Version);
    }
    if let Some(at) = done.iter().position(|d| {
        d.layout
            .get("memory_bytes")
            .and_then(Value::as_u64)
            .is_some_and(|needs| needs > budget)
    }) {
        cut(&mut done, at, Restart::Layout);
    }
    if let Some(at) = done.iter().position(|d| {
        d.files.iter().any(|f| {
            let graph = d.phase == BuildPhase::Building;
            let path = if graph {
                PathBuf::from(&f.name)
            } else {
                dir.join(&f.name)
            };
            let found = if graph {
                graph_hash(store, &path, Some(progress))
            } else {
                file_hash(store, &path, progress)
            };
            found.ok() != Some((f.bytes, f.hash.clone()))
        })
    }) {
        cut(&mut done, at, Restart::Missing);
    }
    if progress.stopped() {
        let mut kept: Vec<BuildPhase> = old.done.iter().map(|d| d.phase).collect();
        kept.sort_by_key(|p| order(*p));
        let files = old.done.iter().flat_map(|d| &d.files);
        let bytes = files
            .filter(|f| Some(Path::new(&f.name)) != old.partial.as_deref())
            .map(|f| f.bytes)
            .sum();
        return Err(JobError::Stopped(Leftover {
            kept,
            scratch: Some(dir.to_path_buf()),
            bytes,
            partial: old.partial.clone(),
        }));
    }
    // `reading` alone keeps nothing: it is used only with `identifiers`.
    if done.len() == 1 {
        done.clear();
    }
    let partial = old
        .partial
        .clone()
        .filter(|_| done.iter().any(|d| d.phase == BuildPhase::Building));
    Ok((done, partial, restarts))
}

/// The fingerprint that the live run holding the directory wrote in its lock file. A
/// run writes it just after it takes the lock, so an empty file is read again for up
/// to a second.
fn holder<F: Store>(store: &F, dir: &Path) -> Option<String> {
    for _ in 0..50 {
        let mark = store
            .open(&dir.join(LOCK))
            .ok()
            .and_then(|s| read_all(&s))
            .and_then(|b| String::from_utf8(b).ok())
            .filter(|m| !m.is_empty());
        if mark.is_some() {
            return mark;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    None
}

fn read_all<S: ByteSource>(source: &S) -> Option<Vec<u8>> {
    let mut bytes = vec![0; usize::try_from(source.len()).ok()?];
    source.read_at(0, &mut bytes).ok()?;
    Some(bytes)
}

fn report_json(r: &Report) -> Map<String, Value> {
    let regime = match r.regime {
        Regime::InMemory => "in-memory",
        Regime::OnDisk => "on-disk",
    };
    let v = json!({
        "rows": r.rows, "rejected": r.rejected, "dropped_self_loops": r.dropped_self_loops,
        "dropped_duplicates": r.dropped_duplicates, "merged": r.merged, "edges": r.edges,
        "self_loops": r.self_loops, "repeated": r.repeated, "pairs": r.pairs,
        "nodes": r.nodes, "isolates": r.isolates, "entries": r.entries, "events": r.events,
        "events_bytes": r.events_bytes, "multiplicity_max": r.multiplicity_max,
        "in_adjacency": r.in_adjacency, "regime": regime, "buckets": r.buckets,
        "spilled_bytes": r.spilled_bytes,
    });
    v.as_object().cloned().unwrap_or_default()
}

fn report_of(d: &Map<String, Value>) -> Report {
    let n = |key: &str| d.get(key).and_then(Value::as_u64).unwrap_or(0);
    Report {
        rows: n("rows"),
        rejected: n("rejected"),
        dropped_self_loops: n("dropped_self_loops"),
        dropped_duplicates: n("dropped_duplicates"),
        merged: n("merged"),
        edges: n("edges"),
        self_loops: n("self_loops"),
        repeated: n("repeated"),
        pairs: n("pairs"),
        nodes: n("nodes"),
        isolates: n("isolates"),
        entries: n("entries"),
        events: n("events"),
        events_bytes: n("events_bytes"),
        multiplicity_max: n("multiplicity_max"),
        in_adjacency: d.get("in_adjacency").and_then(Value::as_bool) == Some(true),
        regime: if d.get("regime").and_then(Value::as_str) == Some("on-disk") {
            Regime::OnDisk
        } else {
            Regime::InMemory
        },
        buckets: usize::try_from(n("buckets")).unwrap_or(usize::MAX),
        spilled_bytes: n("spilled_bytes"),
    }
}

/// Scratch that no run will find again, or not soon (R-10): a `.everygraph-*`
/// directory of `root` other than `ours`, with no live owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaleScratch {
    /// The directory.
    pub dir: PathBuf,
    /// The bytes of its files.
    pub bytes: u64,
    /// When its run stopped, in nanoseconds since 1970-01-01 UTC, if known.
    pub stopped: Option<i64>,
    /// The command that made it, if its manifest says.
    pub call: Option<Call>,
}

/// The other scratch directories of `root` that no live run holds (R-10), by name.
/// None is changed.
#[must_use]
pub fn others(root: &Path, ours: &Path) -> Vec<StaleScratch> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        let name = entry.file_name();
        let ours_too = dir == ours || Some(name.as_os_str()) == ours.file_name();
        let scratch = name.to_string_lossy().starts_with(".everygraph-");
        // Another user's directory, or a link, is not opened: what it holds could be a
        // FIFO that blocks an open, or a link to anywhere.
        if ours_too || !scratch || !Disk.owned(&dir) {
            continue;
        }
        let regular =
            |name: &str| std::fs::symlink_metadata(dir.join(name)).is_ok_and(|m| m.is_file());
        let live = regular(LOCK)
            && File::open(dir.join(LOCK)).is_ok_and(|f| match f.try_lock_shared() {
                Ok(()) => false,
                Err(std::fs::TryLockError::WouldBlock) => true,
                Err(std::fs::TryLockError::Error(_)) => false,
            });
        if live {
            continue;
        }
        let manifest = regular(MANIFEST)
            .then(|| std::fs::read(dir.join(MANIFEST)).ok())
            .flatten()
            .and_then(|b| Manifest::parse(&b));
        let bytes = std::fs::read_dir(&dir)
            .map(|d| {
                d.flatten()
                    .filter_map(|e| e.metadata().ok())
                    .map(|m| m.len())
                    .sum()
            })
            .unwrap_or(0);
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_nanos()).ok());
        found.push(StaleScratch {
            dir,
            bytes,
            stopped: manifest.as_ref().map(Manifest::stopped_at).or(modified),
            call: manifest.map(|m| m.call),
        });
    }
    found.sort_by(|a, b| a.dir.cmp(&b.dir));
    found
}

/// Whether the locked `file` is still the file at `path`. On Unix a run's `close`
/// removes the lock file while holding it, so a lock taken on the removed file is
/// worthless; elsewhere a locked file cannot be removed.
fn still_named(file: &File, path: &Path) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        let held = file.metadata()?;
        let named = std::fs::symlink_metadata(path).ok();
        Ok(named.is_some_and(|n| (n.dev(), n.ino()) == (held.dev(), held.ino())))
    }
    #[cfg(not(unix))]
    {
        let _ = (file, path);
        Ok(true)
    }
}
