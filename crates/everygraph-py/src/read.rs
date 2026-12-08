// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `eg.read` of a text edge list (`docs/api-sketch.md` § 3.1): a `.eg` file when `out`
//! is given or the plain text is large, else a graph in memory. Where the graph goes is
//! decided once, before the plan, and kept: the plain text of a compressed input, known
//! only once it is copied, counts as the model's guess that its plan is made on. An
//! existing file built
//! from the same input with the same options is the cache and is opened; any other file
//! in the way is never replaced unless `overwrite` says so (§ 2.7).

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use everygraph_core::{Budget, ByteSource, Memory, MemoryKind};
use everygraph_engine::planner::{self, BuildInput, Origin, RefusedAt, Request};
use everygraph_format::container::{Input, Provenance};
use everygraph_host::MODEL_COMPRESSION_RATIO;
use everygraph_host::message::PythonCall;
use everygraph_host::render;
use everygraph_ingest::build::BuildError;
use everygraph_ingest::build::{
    self, BuildOptions, BuildPhase, DirectedFrom, Duplicates, GraphOptions, Report, Sample,
    SelfLoops,
};
use everygraph_ingest::ids::KeyKind;
use everygraph_ingest::native::{self, Call, Held, Leftover, Output, Spec, WriteError, Written};
use everygraph_ingest::text::{ColumnSelector, Compression, IdType, TextOptions, TextReader};
use everygraph_io::FileSource;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::error::{self, Fail, Failure};
use crate::graph::{self, Graph, Shared};
use crate::run::{Event, Events, run};

/// Plain text at least this large is built into `NAME.eg` beside the input when `out`
/// is not given; less stays in memory (`docs/api-sketch.md` § 2.8, a † value). The
/// plain text of a compressed input is [`MODEL_COMPRESSION_RATIO`] times its size.
const FILE_FROM_BYTES: u64 = 100_000_000;

/// The phases of a build, in order.
const PHASES: [BuildPhase; 4] = [
    BuildPhase::Reading,
    BuildPhase::Identifiers,
    BuildPhase::Building,
    BuildPhase::Checking,
];

/// What was asked of `eg.read`; checked by the package.
struct Ask {
    path: PathBuf,
    out: Option<PathBuf>,
    text: TextOptions,
    directed: Option<bool>,
    self_loops: SelfLoops,
    duplicates: Duplicates,
    /// This call, and the command that makes the same job (`docs/ux-contract.md` § 5.4).
    call: Call,
}

impl Ask {
    fn new(
        path: PathBuf,
        out: Option<PathBuf>,
        [source, target, weight, time]: [Option<&str>; 4],
        directed: Option<bool>,
        [self_loops, duplicates, ids]: [&str; 3],
    ) -> Self {
        let text = |s: &str| format!("{s:?}");
        let mut python = vec![text(&path.display().to_string())];
        let mut command = vec![
            "everygraph".to_owned(),
            "ingest".to_owned(),
            path.display().to_string(),
        ];
        for (key, value) in [
            ("source", source),
            ("target", target),
            ("weight", weight),
            ("time", time),
        ] {
            if let Some(value) = value {
                python.push(format!("{key}={}", text(value)));
                command.push(format!("--{key} {value}"));
            }
        }
        if let Some(directed) = directed {
            python.push(format!(
                "directed={}",
                if directed { "True" } else { "False" }
            ));
            command.push(
                if directed {
                    "--directed"
                } else {
                    "--undirected"
                }
                .into(),
            );
        }
        for (key, value, default) in [
            ("self_loops", self_loops, "drop"),
            ("duplicates", duplicates, "events"),
            ("ids", ids, "auto"),
        ] {
            if value != default {
                python.push(format!("{key}={}", text(value)));
                command.push(format!("--{} {value}", key.replace('_', "-")));
            }
        }
        if let Some(out) = &out {
            python.push(format!("out={}", text(&out.display().to_string())));
            command.push(format!("--out {}", out.display()));
        }
        let call = Call {
            python: format!("eg.read({})", python.join(", ")),
            command: command.join(" "),
        };
        Self {
            call,
            text: TextOptions {
                source: source.map(ColumnSelector::from),
                target: target.map(ColumnSelector::from),
                weight: weight.map(ColumnSelector::from),
                time: time.map(ColumnSelector::from),
                ids: if ids == "string" {
                    IdType::String
                } else {
                    IdType::Auto
                },
                ..TextOptions::default()
            },
            self_loops: if self_loops == "keep" {
                SelfLoops::Keep
            } else {
                SelfLoops::Drop
            },
            duplicates: match duplicates {
                "collapse" => Duplicates::Collapse,
                "sum" => Duplicates::Sum,
                _ => Duplicates::Events,
            },
            path,
            out,
            directed,
        }
    }
}

/// Where the graph goes.
#[derive(Clone, Debug)]
enum Target {
    File(PathBuf),
    Memory,
}

/// The input opened, and what follows from its first lines.
struct Opened {
    reader: TextReader<FileSource>,
    graph: GraphOptions,
    from: DirectedFrom,
    /// The parameters its build records (`build::parameters`): the cache's key, with
    /// the input's identity.
    parameters: BTreeMap<String, String>,
    /// The input's identity (R-6), taken once, now.
    identity: Input,
    target: Target,
    /// The job's identifier (`docs/ux-contract.md` R-4, G-19): the input, the output and
    /// every option that changes the graph, never the budget or the threads.
    job: String,
    /// The output that names the job: the file, or `memory`.
    output: String,
}

fn open_input(ask: &Ask) -> Result<Opened, Fail> {
    let input = &ask.path;
    let os = |e| Fail::Os(e, input.display().to_string());
    let (source, identity) = native::open_input(input).map_err(os)?;
    let reader = TextReader::open(source, &ask.text).map_err(|e| error::text(input, e))?;
    let layout = reader.layout();
    let (directed, from) = build::infer_direction(layout, ask.directed);
    let graph = GraphOptions {
        directed,
        self_loops: ask.self_loops,
        duplicates: ask.duplicates,
    };
    let parameters = build::parameters(&graph, layout);
    let plain = match layout.compression {
        Compression::None => identity.bytes,
        _ => identity.bytes.saturating_mul(MODEL_COMPRESSION_RATIO),
    };
    let target = match &ask.out {
        Some(out) => Target::File(native::canonical(out)),
        None if plain < FILE_FROM_BYTES => Target::Memory,
        None => Target::File(native::default_output(input)),
    };
    let output = match &target {
        Target::File(out) => native::canonical(out).display().to_string(),
        Target::Memory => "memory".into(),
    };
    let spec = Spec {
        operation: "ingest",
        input: identity.clone(),
        output: output.clone(),
        parameters: parameters.clone(),
        ..Spec::default()
    };
    let job = format!("{:016x}", spec.fingerprint() >> 64);
    Ok(Opened {
        output,
        reader,
        graph,
        from,
        parameters,
        identity,
        target,
        job,
    })
}

/// The job of a read of the text edge list at `path`, from its first lines, before any
/// work: its fingerprint (`docs/ux-contract.md` G-19), and the call as the ways forward
/// of its errors write it again, with every argument that says where the graph goes
/// and what it holds.
#[pyfunction]
#[pyo3(signature = (path, *, out, source, target, weight, time, directed, self_loops, duplicates,
                    ids))]
#[expect(clippy::too_many_arguments, reason = "the keywords of eg.read")]
pub(crate) fn inspect(
    py: Python<'_>,
    path: PathBuf,
    out: Option<PathBuf>,
    source: Option<&str>,
    target: Option<&str>,
    weight: Option<&str>,
    time: Option<&str>,
    directed: Option<bool>,
    self_loops: &str,
    duplicates: &str,
    ids: &str,
) -> PyResult<(String, String)> {
    let columns = [source, target, weight, time];
    let ask = Ask::new(path, out, columns, directed, [self_loops, duplicates, ids]);
    let job = open_input(&ask).map_err(|e| e.into_err(py))?.job;
    Ok((job, ask.call.python))
}

/// Reads the text edge list at `path`; the arguments are those of the package's
/// `everygraph.read`, already checked by it, and with `summary` the read sends the
/// headline and summary of its input first, from the sample its build plans with.
/// Returns the graph and what was read.
#[pyfunction]
#[pyo3(signature = (path, *, out, source, target, weight, time, directed, self_loops, duplicates,
                    ids, memory, memory_from, threads, temp_dir, temp_from, overwrite, summary,
                    on_event))]
#[expect(clippy::too_many_arguments, reason = "the keywords of eg.read")]
pub(crate) fn read<'py>(
    py: Python<'py>,
    path: PathBuf,
    out: Option<PathBuf>,
    source: Option<&str>,
    target: Option<&str>,
    weight: Option<&str>,
    time: Option<&str>,
    directed: Option<bool>,
    self_loops: &str,
    duplicates: &str,
    ids: &str,
    memory: u64,
    memory_from: &str,
    threads: NonZeroUsize,
    temp_dir: Option<PathBuf>,
    temp_from: &str,
    overwrite: bool,
    summary: bool,
    on_event: Bound<'py, PyAny>,
) -> PyResult<(Graph, Bound<'py, PyDict>)> {
    let columns = [source, target, weight, time];
    let ask = Ask::new(path, out, columns, directed, [self_loops, duplicates, ids]);
    // The build's ledger leaves out the reserve, which no ledger counts (P-21).
    let budget = graph::budget(everygraph_core::ledger_within(memory, threads.get(), 0));
    let run_on = Run {
        memory: (memory, crate::kernels::origin(memory_from)),
        budget: Arc::clone(&budget),
        build: BuildPeak::default(),
        threads,
        temp_dir,
        temp_from: crate::kernels::origin(temp_from),
        overwrite,
        summary,
    };
    let untracked = everygraph_core::untracked::Measure::start();
    let left = Mutex::new(None);
    let made = run(
        py,
        threads,
        || run_on.peak(),
        &on_event,
        |events| make(&ask, &run_on, events, &left),
    );
    let made = made.inspect_err(|_| {
        // A stop: the package's stop event and block name what it left (C-3).
        if let Some(left) = left.lock().unwrap_or_else(PoisonError::into_inner).take() {
            let kept: Vec<&str> = left.kept.iter().map(|p| p.name()).collect();
            let scratch = left.scratch.map(|d| d.display().to_string());
            let partial = left.partial.map(|p| p.display().to_string());
            let _ = on_event.call_method1("left", (kept, scratch, left.bytes, partial));
        }
    })?;
    let (graph, report) = made.map_err(|e| failed(py, e, &on_event))?;
    let info = PyDict::new(py);
    info.set_item("cached", report.is_none())?;
    if let Some((r, written)) = report {
        info.set_item("written", written)?;
        for (key, value) in [
            ("rows", r.rows),
            ("rejected", r.rejected),
            ("dropped_self_loops", r.dropped_self_loops),
            ("dropped_duplicates", r.dropped_duplicates),
            ("merged", r.merged),
            ("spilled_bytes", r.spilled_bytes),
        ] {
            info.set_item(key, value)?;
        }
    }
    info.set_item("peak_memory_bytes", run_on.peak())?;
    info.set_item("estimate", run_on.build.estimate())?;
    info.set_item("untracked_peak_bytes", untracked.peak())?;
    Ok((Graph(Arc::new(graph)), info))
}

/// The exception of a read that failed. An error of the operating system stays Python's
/// own `OSError`, which has no error document (`docs/api-sketch.md` § 2.7): the `error`
/// event that ends the events (G-16) carries the `IoError` document, with the path and
/// the exception's own text.
fn failed(py: Python<'_>, e: Fail, on_event: &Bound<'_, PyAny>) -> PyErr {
    let path = match &e {
        Fail::Os(_, path) => Some(path.clone()),
        Fail::Engine(_) => None,
    };
    let err = e.into_err(py);
    if let Some(path) = path {
        let send = || -> PyResult<()> {
            let document = PyDict::new(py);
            document.set_item("schema", 1)?;
            document.set_item("error", "IoError")?;
            document.set_item("message", err.value(py).to_string())?;
            document.set_item("path", path)?;
            document.set_item("ways_forward", pyo3::types::PyList::empty(py))?;
            document.set_item("changed", false)?;
            on_event.call_method1("error", (document,))?;
            Ok(())
        };
        // The read raises its own exception, whatever the progress function does.
        let _ = send();
    }
    err
}

/// How the build runs: these never change the graph.
struct Run {
    /// The budget asked for, and where it came from; the read's ledger is `budget`,
    /// this less the reserve.
    memory: (u64, Origin),
    /// What the read holds beside the build: the plain copy of a compressed input in
    /// scratch held in memory, and the graph it opens.
    budget: Arc<Budget>,
    /// The build's own budget, which its admission takes from the process's ledger.
    build: BuildPeak,
    threads: NonZeroUsize,
    temp_dir: Option<PathBuf>,
    /// Where `temp_dir` came from: the argument or `EVERYGRAPH_TEMP_DIR`; the default
    /// when it is not given.
    temp_from: Origin,
    overwrite: bool,
    /// The read sends the summary of its input (`Event::Input`).
    summary: bool,
}

impl Run {
    /// The most bytes the read's budget or the build's has held.
    fn peak(&self) -> u64 {
        self.budget.peak().max(self.build.peak())
    }
}

/// The build's own budget as the read's result records it (`docs/ux-contract.md` P-9):
/// its peak, read from the budget while the build holds it and kept once the build gives
/// it back, and what the plan counted for it: the whole budget when the build is
/// admitted, then what its checkpoints counted. The budget is never held beyond the
/// build, so its claim on the process's ledger ends with the build. A read that its
/// graph file serves has no build: its two figures are of the graph it opened.
#[derive(Default)]
struct BuildPeak(Mutex<Measured>);

#[derive(Default)]
struct Measured {
    budget: Option<Arc<Budget>>,
    peak: u64,
    estimate: Option<u64>,
}

impl BuildPeak {
    /// Reads the peak of `budget`, for which the plan counted `estimate` bytes, until
    /// the guard it returns is dropped.
    fn hold(&self, budget: &Arc<Budget>, estimate: u64) -> Holding<'_> {
        let mut measured = self.lock();
        measured.budget = Some(Arc::clone(budget));
        measured.estimate = Some(estimate);
        Holding(self)
    }

    /// Records what the plans of the build's checkpoints counted for its budget, once it
    /// has counted: `estimate` bytes (`planner::Checkpoint::run_bytes`).
    fn counted(&self, estimate: u64) {
        self.lock().estimate = Some(estimate);
    }

    /// Records a read that its graph file serves: the plan counted `estimate` bytes
    /// for the opening of the graph, and the read's budget held `peak` at the most.
    fn served(&self, estimate: u64, peak: u64) {
        let mut measured = self.lock();
        measured.estimate = Some(estimate);
        measured.peak = peak;
    }

    fn peak(&self) -> u64 {
        let measured = self.lock();
        let held = measured.budget.as_ref().map_or(0, |b| b.peak());
        held.max(measured.peak)
    }

    /// What the plan counted for the build's budget, and the most that budget held;
    /// `None` when no build was admitted and no file served the read.
    fn estimate(&self) -> Option<(u64, u64)> {
        let estimate = self.lock().estimate?;
        Some((estimate, self.peak()))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Measured> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Keeps the peak of the build's budget and lets the budget go.
struct Holding<'a>(&'a BuildPeak);

impl Drop for Holding<'_> {
    fn drop(&mut self) {
        let mut measured = self.0.lock();
        if let Some(b) = measured.budget.take() {
            measured.peak = measured.peak.max(b.peak());
        }
    }
}

/// The error that a stopped call carries: never shown, since the call raises what
/// stopped it.
fn stopped() -> Fail {
    Failure::new("EverygraphError")
        .text("message", "Stopped.")
        .into()
}

fn output_exists(out: &Path, held: Held) -> Fail {
    let holds = if held == Held::OtherGraph {
        "other graph"
    } else {
        "not ours"
    };
    Failure::new("OutputExists")
        .text("path", out.display())
        .text("holds", holds)
        .into()
}

/// The graph of `ask`, and the build's report with what it wrote
/// (`everygraph_ingest::native::written`; `None` for the cache). A stop puts in `left` what
/// the job's directory keeps.
fn make(
    ask: &Ask,
    run: &Run,
    events: &Events,
    left: &Mutex<Option<Leftover>>,
) -> Result<(Shared, Option<(Report, String)>), Fail> {
    let input = &ask.path;
    let limit = run.memory.0;
    let opened = open_input(ask)?;
    if events.stopped() {
        return Err(stopped());
    }
    let reader = &opened.reader;
    // The input is sampled once: for its summary, which a read always prints (P-3), and
    // for the plan of its build. A compressed input has no blocks to sample before its
    // plain copy is written: its plan takes the model's guess, as the command's does.
    let sampled = Sample::of(reader).map_err(|e| error::text(input, e))?;
    let compressed = sampled.is_none();
    let (sample, exact) = everygraph_host::rows(reader, sampled);
    if run.summary {
        let name = input
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let summary = render::Input::of(
            name,
            opened.identity.bytes,
            reader.layout(),
            (sample.rows, exact),
            &opened.graph,
            opened.from,
        );
        events.send(Event::Input(crate::text::python(&[render::Event::Input(
            &summary,
        )])));
    }
    let root = match (&run.temp_dir, &opened.target) {
        (Some(dir), _) => dir.clone(),
        (None, Target::File(out)) => out
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
        // Not a shared directory: another user could name the job's scratch there.
        (None, Target::Memory) => native::user_root()
            .map_err(|e| Fail::Os(e, std::env::temp_dir().display().to_string()))?,
    };
    let mut options = BuildOptions::new(opened.graph, run.threads);
    if opened.parameters["ids"] == "string" {
        options.ids = options.ids.with_kind(KeyKind::Bytes);
    }
    let build = Build {
        ask,
        run,
        options: &options,
        opened: &opened,
        root: &root,
        events,
        left,
    };
    // What is in the way of the file the build writes: the cache is opened, anything
    // else refused, unless `overwrite`.
    if let Target::File(out) = &opened.target {
        let held = if run.overwrite {
            Held::Nothing
        } else {
            native::held(out, &opened.identity, &opened.parameters)
        };
        match held {
            Held::Same => {
                let graph = graph::open_path(out, Arc::clone(&run.budget), limit)?;
                build.served(&sample, out, &graph)?;
                return Ok((graph, None));
            }
            Held::Nothing => {}
            other => return Err(output_exists(out, other)),
        }
    }
    let spec = Spec {
        operation: "ingest",
        input: opened.identity.clone(),
        output: opened.output.clone(),
        parameters: opened.parameters.clone(),
        call: ask.call.clone(),
        budget_bytes: limit,
        threads: run.threads.get(),
    };
    // The build is planned and admitted before any work, and its plan is sent once its
    // job says which phases it keeps (G-16, P-12). The plan of a compressed input holds
    // the read's place in the ledger while the plain copy is written; the build is then
    // admitted again, on the sample of the copy.
    let target = match &opened.target {
        Target::File(out) => Output::File(out),
        Target::Memory => Output::Memory,
    };
    let admitted = build.admit(&sample, Some(&target))?;
    let job = match native::Job::open(&root, &spec, events) {
        Ok(job) => job,
        Err(e) => {
            // The plan the run was admitted with comes first, also when its job cannot
            // be opened (G-16).
            build.send(&admitted.plan, &target, &[]);
            return Err(match e {
                native::JobError::Busy(_) => {
                    Failure::new("EverygraphError").text("kind", "busy").into()
                }
                native::JobError::Io { path, error } => Fail::Os(error, path.display().to_string()),
                native::JobError::Stopped(kept) => {
                    *left.lock().unwrap_or_else(PoisonError::into_inner) = Some(kept);
                    stopped()
                }
            });
        }
    };
    let kept = &job.found().kept;
    build.send(&admitted.plan, &target, kept);
    // A run that continues a stopped one is served the phases it kept (G-17).
    for phase in kept {
        events.send(Event::Kept(phase.name()));
    }
    let (written, report) = if compressed {
        // A compressed input is first copied as plain text: part of `reading`.
        if !kept.contains(&BuildPhase::Reading) {
            events.send(Event::Begin(BuildPhase::Reading.name(), None));
        }
        let plain = job
            .plain(reader, &ask.text, events)
            .map_err(|e| build.end(&job, e))?;
        if events.stopped() {
            return Err(build.end(&job, WriteError::Build(BuildError::Stopped)));
        }
        let plain_bytes = plain.source().len();
        drop(admitted);
        // Scratch on a file system held in memory is memory (P-18). The plain size is
        // known only once the copy is written, so it is reserved then, before the build
        // allocates: the copy may pass the budget for as long as the decompression runs.
        let memory = Memory::from(Arc::clone(&run.budget));
        let _copy = everygraph_io::memory_backed(&root)
            .then(|| {
                let purpose = "the plain copy of the input, in scratch held in memory";
                memory.reserve(purpose, MemoryKind::Anonymous, plain_bytes)
            })
            .transpose()
            .map_err(|refused| error::budget(&refused, limit).text("temp_dir", root.display()))?;
        let sample = Sample::of(&plain)
            .map_err(|e| error::text(input, e))?
            .unwrap_or_else(|| Sample::new(&plain, 0, 0));
        let admitted = build.admit(&sample, None)?;
        build.write(&job, &plain, admitted, target)?
    } else {
        build.write(&job, reader, admitted, target)?
    };
    let wrote = native::written(&job.wrote(), report.edges).to_string();
    drop(job);
    let graph = match written {
        Written::File(path, _) => graph::open_path(&path, Arc::clone(&run.budget), limit)?,
        Written::Memory(bytes) => graph::in_memory(bytes, Arc::clone(&run.budget), limit)?,
    };
    Ok((graph, Some((report, wrote))))
}

/// A build once its options are known.
struct Build<'a> {
    ask: &'a Ask,
    run: &'a Run,
    options: &'a BuildOptions,
    opened: &'a Opened,
    /// The scratch root.
    root: &'a Path,
    events: &'a Events,
    left: &'a Mutex<Option<Leftover>>,
}

/// A build admitted: its plan, the budget it took from the process's ledger, which it
/// holds until it is dropped, and what the process held elsewhere before.
struct Admitted<'a> {
    plan: planner::BuildPlan,
    budget: Arc<Budget>,
    _peak: Holding<'a>,
    elsewhere: u64,
}

impl Build<'_> {
    /// The plan of the build of the plain text sampled as `sample` (`planner::build`).
    fn plan(&self, sample: &Sample) -> Result<planner::BuildPlan, Fail> {
        let run = self.run;
        let input = BuildInput {
            sample: *sample,
            options: *self.options,
        };
        let request = Request {
            memory: Some(run.memory),
            threads: Some((run.threads, Origin::Argument)),
            ..Request::default()
        };
        planner::build(&input, &everygraph_host::machine(None), &request)
            .map_err(|r| crate::kernels::refused(&r, self.asked(), 0).into())
    }

    /// Plans the build of the plain text sampled as `sample` and takes its budget from
    /// the process's ledger. A plan that is refused is the error. When the read has
    /// sent no plan yet, the refusal comes before any work, and the plan is sent first,
    /// as the plan of a build into `first` (`docs/ux-contract.md` G-16). A read that
    /// has sent its plan has written the plain copy since: its refusal is at a
    /// checkpoint (P-22). The caller sends a plan admitted ([`Self::send`]).
    fn admit(&self, sample: &Sample, first: Option<&Output<'_>>) -> Result<Admitted<'_>, Fail> {
        let run = self.run;
        let plan = self.plan(sample)?;
        // The build takes its budget from the process's ledger in one reservation (ADR
        // 0031, "Promise 2"), and gives back the rest of it when it ends. Other graphs and
        // calls hold what the process's ledger holds beyond its reserve and the read's own
        // budget (the plain copy of a compressed input in scratch held in memory).
        let elsewhere = graph::root()
            .used()
            .saturating_sub(everygraph_core::PROCESS_RESERVE + run.budget.used());
        let (plan, budget) = match plan.admit(graph::root()) {
            Ok(admitted) => admitted,
            Err(refused) => {
                let when = match first {
                    Some(target) => {
                        self.send(&refused, target, &[]);
                        RefusedAt::Before
                    }
                    None => RefusedAt::Checkpoint,
                };
                let refusal = planner::Refusal {
                    when,
                    ..refused
                        .refusal()
                        .expect("a plan that was not admitted")
                        .clone()
                };
                return Err(crate::kernels::refused(&refusal, self.asked(), elsewhere).into());
            }
        };
        let peak = run.build.hold(&budget, plan.run_bytes());
        Ok(Admitted {
            plan,
            budget,
            _peak: peak,
            elsewhere,
        })
    }

    /// The events of a read that the graph file `out` serves, built from the same input
    /// with the same options and opened as `graph`: the plan of the build of the plain
    /// text sampled as `sample` with every phase kept (`BuildPlan::served`), and each
    /// phase as kept (G-16, G-17). Nothing is admitted: no phase runs, so the plan fits
    /// and its figures are those of the opening, which the result compares with what
    /// the read's budget held (P-9).
    fn served(&self, sample: &Sample, out: &Path, graph: &Shared) -> Result<(), Fail> {
        let peak = self.run.budget.peak();
        let bytes = graph.file().container().source().len();
        let plan = self.plan(sample)?.served(peak, bytes);
        self.run.build.served(plan.run_bytes(), peak);
        self.send(&plan, &Output::File(out), &[]);
        for phase in PHASES {
            self.events.send(Event::Kept(phase.name()));
        }
        Ok(())
    }

    /// The read as it was asked in Python, which the ways forward of a refusal write
    /// again.
    fn asked(&self) -> PythonCall<'_> {
        PythonCall::Read(&self.ask.call.python)
    }

    /// Sends the plan document of `plan` into `target`, with the phases `kept`.
    fn send(&self, plan: &planner::BuildPlan, target: &Output<'_>, kept: &[BuildPhase]) {
        let site = self.site(target, kept);
        let document = everygraph_host::document::build(plan, &site);
        self.events.send(Event::Plan(document.to_string()));
    }

    /// What the plan document says of the input, the scratch and `target`
    /// (`planner::BuildSite`), with the phases `kept`.
    fn site<'s>(&'s self, target: &Output<'s>, kept: &'s [BuildPhase]) -> planner::BuildSite<'s> {
        let output = match *target {
            Output::File(out) => Some(out),
            Output::Memory => None,
        };
        planner::BuildSite {
            python: &self.ask.call.python,
            command: &self.ask.call.command,
            input: &self.ask.path,
            input_bytes: self.opened.identity.bytes,
            layout: self.opened.reader.layout(),
            kept,
            directed_from: self.opened.from,
            scratch: self.root,
            scratch_from: if self.run.temp_dir.is_some() {
                self.run.temp_from
            } else {
                Origin::Default
            },
            scratch_storage: everygraph_io::storage(self.root),
            output,
            output_storage: output
                .and_then(Path::parent)
                .map(|p| {
                    if p.as_os_str().is_empty() {
                        Path::new(".")
                    } else {
                        p
                    }
                })
                .and_then(everygraph_io::storage),
        }
    }

    /// Builds the graph of the plain text `reader` into `target` as `admitted` plans it,
    /// in `job`. A file takes its name only if the call was not stopped.
    fn write<S: ByteSource + Sync>(
        &self,
        job: &native::Job,
        reader: &TextReader<S>,
        admitted: Admitted<'_>,
        target: Output<'_>,
    ) -> Result<(Written, Report), Fail> {
        let Admitted {
            plan,
            budget,
            elsewhere,
            ..
        } = &admitted;
        let memory = Memory::from(Arc::clone(budget));
        let provenance = Provenance {
            engine: format!("everygraph {}", env!("CARGO_PKG_VERSION")),
            started: everygraph_io::now_ns(),
            inputs: vec![self.opened.identity.clone()],
            ..Provenance::default()
        };
        let keep = || !self.events.stopped();
        let checkpoint = planner::Checkpoint::new(plan, &memory, self.events).measuring(budget);
        let built = native::write(
            reader,
            plan.options(),
            &memory,
            job.scratch(),
            job,
            target,
            provenance,
            &checkpoint,
            &keep,
        );
        // The result compares the build's peak with what the build counted, not with the
        // budget it was admitted in (P-9).
        self.run.build.counted(checkpoint.run_bytes());
        built
            .map(|(written, report, _)| (written, report))
            .map_err(|e| match checkpoint.refusal() {
                Some(refusal) => {
                    let _ = job.fail(false);
                    crate::kernels::refused(refusal, self.asked(), *elsewhere).into()
                }
                None => self.end(job, e),
            })
    }

    /// Ends `job` after `e`: a stop keeps the finished phases for the same call again; a
    /// failure keeps nothing.
    fn end(&self, job: &native::Job, e: WriteError) -> Fail {
        match e {
            WriteError::Withdrawn | WriteError::Build(BuildError::Stopped) => {
                *self.left.lock().unwrap_or_else(PoisonError::into_inner) = Some(job.stop());
                stopped()
            }
            e => {
                // A full disk keeps the finished phases for the same call (C-8).
                let _ = job.fail(native::disk_full(&e));
                error::write(&self.ask.path, self.run.memory.0, e)
            }
        }
    }
}
