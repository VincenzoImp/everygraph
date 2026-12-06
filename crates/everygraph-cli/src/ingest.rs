// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `everygraph ingest FILE` (`docs/api-sketch.md` § 5): a text edge list to `NAME.eg`,
//! with the summary, the plan, progress lines and the result block of
//! `docs/ux-contract.md` §§ 3–4, and its errors (§ 6.1).
//!
//! The graph is written as `NAME.eg.partial`, committed, read back and checked, then
//! renamed (C-1): a stop at any moment leaves no `NAME.eg` that is not whole. The job
//! keeps its finished phases, and the same command again continues from them (§ 5).

use std::fs::File;
use std::io::{self, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

use everygraph_core::{ByteSource, Memory, par};
use everygraph_engine::planner;
use everygraph_format::container::{Container, Provenance};
use everygraph_ingest::build::{
    self, BuildError, BuildOptions, Duplicates, GraphOptions, Phase, Progress, Report, SelfLoops,
};
use everygraph_ingest::ids::KeyKind;
use everygraph_ingest::native::{
    self, Call, Job, JobError, Left, Other, Restart, Spec, WriteError,
};
use everygraph_ingest::text::{Column, IdType, TextOptions, TextReader};
use everygraph_io::FileSource;
use serde_json::{Map, Value, json};

use clap::builder::{PossibleValuesParser, TypedValueParser};

use crate::args::Common;
use crate::failure::{self, Failure};
use crate::plan::Plan;
use crate::progress::Lines;
use crate::render::{Style, WIDTH, age, counted, duration, size, wrap};
use crate::stop::{self, Reason};

/// What was asked.
#[derive(Debug, clap::Args)]
#[command(override_help = HELP)]
pub(crate) struct Args {
    #[arg(value_name = "FILE")]
    pub(crate) input: PathBuf,
    #[arg(long, value_name = "NAME")]
    pub(crate) source: Option<String>,
    #[arg(long, value_name = "NAME")]
    pub(crate) target: Option<String>,
    #[arg(long)]
    directed: bool,
    #[arg(long, conflicts_with = "directed")]
    undirected: bool,
    #[arg(long = "self-loops", default_value = "drop", value_parser = PossibleValuesParser::new(["drop", "keep"])
        .map(|s| if s == "keep" { SelfLoops::Keep } else { SelfLoops::Drop }))]
    pub(crate) self_loops: SelfLoops,
    #[arg(long, default_value = "events", value_parser = PossibleValuesParser::new(["events", "collapse", "sum"])
        .map(|s| match s.as_str() { "collapse" => Duplicates::Collapse, "sum" => Duplicates::Sum, _ => Duplicates::Events }))]
    pub(crate) duplicates: Duplicates,
    #[arg(long, default_value = "auto", value_parser = PossibleValuesParser::new(["auto", "string"])
        .map(|s| if s == "string" { IdType::String } else { IdType::Auto }))]
    pub(crate) ids: IdType,
    #[arg(long, value_name = "DIR")]
    pub(crate) temp_dir: Option<PathBuf>,
    #[arg(long)]
    pub(crate) dry_run: bool,
    #[arg(long, value_name = "NAME")]
    pub(crate) weight: Option<String>,
    #[arg(long, value_name = "NAME")]
    pub(crate) time: Option<String>,
    #[command(flatten)]
    pub(crate) common: Common,
}

impl Args {
    /// `--directed`, `--undirected`, or neither.
    pub(crate) fn directed(&self) -> Option<bool> {
        match (self.directed, self.undirected) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }
}

/// Runs the command; returns the exit status.
pub(crate) fn main(args: &Args) -> u8 {
    run(args).unwrap_or_else(|failure| failure.report(args.common.json))
}

const HELP: &str = "\
Read a file of edges and build a graph (.eg) beside it.

Usage
  everygraph ingest FILE [OPTIONS]

Options
  --source NAME         the source column (default: from, source, or the first)
  --target NAME         the target column (default: to, target, or the second)
  --weight NAME         a weight column, stored with the edges
  --time NAME           a time column, stored with the edges
  --directed            the edges have a direction
  --undirected          they do not (default unless the columns say from/to)
  --self-loops drop|keep    edges from a node to itself (default: drop)
  --duplicates events|collapse|sum
                        repeated edges (default: events)
  --ids auto|string     how identifiers are read (default: auto)
  --out FILE            where the graph goes (default: NAME.eg beside FILE)
  --memory SIZE         the memory budget, for example 8GB
  --threads N           the most threads to use
  --temp-dir DIR        where scratch files go (default: beside the output)
  --dry-run             print the plan and the estimate, then stop
  --json                print the result as JSON, with nothing around it
  --overwrite           replace a file that is in the way
  --progress plain      progress as one line per finished phase, never redrawn
  -h, --help            this text

Short forms: -o for --out, -m for --memory, -t for --threads.
";

fn run(args: &Args) -> Result<u8, Failure> {
    let started = Instant::now();
    let started_at = everygraph_host::now_ns();
    let (source, input) =
        native::open_input(&args.input).map_err(|e| failure::io("read", &args.input, &e))?;
    let options = TextOptions {
        source: args.source.as_deref().map(Column::from),
        target: args.target.as_deref().map(Column::from),
        weight: args.weight.as_deref().map(Column::from),
        time: args.time.as_deref().map(Column::from),
        ids: args.ids,
        ..TextOptions::default()
    };
    let reader = TextReader::open(source, &options).map_err(|e| failure::text(&args.input, e))?;
    let directed = build::infer_direction(reader.layout(), args.directed());
    let output = args
        .common
        .out
        .clone()
        .unwrap_or_else(|| native::default_output(&args.input));
    if output.exists() && !args.common.overwrite {
        return Err(failure::output_exists(&output, is_graph(&output)));
    }
    let root = match &args.temp_dir {
        Some(dir) => dir.clone(),
        None => output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf),
    };
    let machine = everygraph_host::machine(None);
    let plan = Plan::new(args, &reader, &machine, directed, (&output, &root))?;
    if args.dry_run {
        return Ok(dry_run(args, &reader, &plan, &output));
    }
    let err = crate::render::stderr();
    if !plan.fits() {
        let _ = writeln!(
            io::stderr(),
            "{}",
            plan.text(args, &reader, err, plan.long())
        );
        return Err(plan.refusal());
    }
    // The build takes its budget from the process's ledger in one reservation (ADR 0031,
    // "Promise 2").
    let ledger =
        planner::process_ledger(plan.budget(), everygraph_io::PAGES).map_err(|refused| {
            failure::memory("Everygraph", plan.budget(), plan.machine_memory(), &refused)
        })?;
    let (admitted, budget) = plan
        .build
        .admit(&ledger)
        .map_err(|p| failure::refused(p.refusal().expect("a plan that was not admitted")))?;
    let threads = admitted.threads();
    let graph = GraphOptions {
        directed: directed.0,
        self_loops: args.self_loops,
        duplicates: args.duplicates,
    };
    let spec = Spec {
        operation: "ingest",
        input,
        output: native::canonical(&output).display().to_string(),
        parameters: build::parameters(&graph, reader.layout()),
        call: call(args),
        budget_bytes: plan.budget(),
        threads: threads.get(),
    };
    stop::handle().map_err(|e| failure::internal(&format!("Cannot handle signals: {e}.")))?;
    let lines = Lines::new(err.progress(args.common.plain()));
    let job = Job::open(&root, &spec, &lines).map_err(|e| match e {
        JobError::Busy(_) => Failure::new(
            "EverygraphError",
            "Another run of this job is in progress.".into(),
            failure::FAILED,
        )
        .ways(vec![(
            "wait for it to end, then run the same command again".into(),
            String::new(),
        )]),
        JobError::Io { path, error } => failure::io("write", &path, &error),
        // Stopped while the kept work was checked: nothing changed.
        JobError::Stopped(left) => {
            let reason = stop::requested().unwrap_or(Reason::Interrupt);
            let id = format!("{:016x}", spec.fingerprint() >> 64);
            let stop = Stop {
                args,
                output: &output,
                job: &id,
                style: err,
            };
            stop.block(reason, Phase::Reading.name(), None, &left);
            Failure::stopped(reason.status())
        }
    })?;
    if plan.long() {
        old_scratch(&root, job.dir());
    }
    let text = plan.text(args, &reader, err, plan.long());
    let found = job.found();
    let headline = text.lines().next().unwrap_or_default();
    let since = found.stopped.map_or(0, seconds_since);
    if !found.restarts.is_empty() {
        // The kept work that cannot be used, then a full run's summary and plan.
        let mut lines = String::new();
        for restart in &found.restarts {
            lines.push_str(&wrap("  ", 2, &restart_line(*restart, since), WIDTH));
            lines.push('\n');
        }
        let rest = text.split_once('\n').map_or("", |(_, rest)| rest);
        let _ = writeln!(io::stderr(), "{headline}\n{lines}{rest}");
    } else if found.kept.is_empty() {
        let _ = writeln!(io::stderr(), "{text}");
    } else {
        let line = format!(
            "Continuing the run stopped {}: the file has not changed since.",
            age(since)
        );
        let _ = writeln!(io::stderr(), "{headline}\n{}\n", wrap("  ", 2, &line, WIDTH));
    }

    let run = Run {
        args,
        plan: &plan,
        admitted: &admitted,
        memory: Memory::from(budget),
        refused: OnceLock::new(),
        threads,
        output: &output,
        started,
        started_at,
        style: err,
        graph,
        job: &job,
        lines,
    };
    for phase in &found.kept {
        run.lines.kept(phase.name(), &kept_detail(&job, *phase));
    }
    let blocks = reader.blocks().map_err(|e| failure::text(&args.input, e))?;
    let written = if blocks.is_some() {
        in_pool(threads, || run.write(&reader))
    } else {
        // A compressed input is read once into a plain copy in the scratch directory.
        in_pool(threads, || {
            if !job.kept(Phase::Reading) {
                run.lines.begin(Phase::Reading, None);
            }
            let plain = job.plain(&reader, &options, &run.lines)?;
            run.write(&plain)
        })
    };
    match written {
        Ok(()) => Ok(0),
        Err(e) => Err(run.end(e)),
    }
}

/// The call that makes this job, on each surface: what the stop block and the
/// `old-scratch` warning quote (§ 5.4).
pub(crate) fn call(args: &Args) -> Call {
    let quote = |s: &str| {
        if !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./=:,+@%".contains(c))
        {
            s.to_owned()
        } else {
            format!("'{}'", s.replace('\'', "'\\''"))
        }
    };
    let words: Vec<String> = std::env::args().skip(1).map(|a| quote(&a)).collect();
    let text = |s: &str| serde_json::to_string(s).unwrap_or_default();
    let mut python = vec![text(&args.input.display().to_string())];
    for (key, value) in [
        ("source", &args.source),
        ("target", &args.target),
        ("weight", &args.weight),
        ("time", &args.time),
    ] {
        if let Some(value) = value {
            python.push(format!("{key}={}", text(value)));
        }
    }
    if let Some(directed) = args.directed() {
        python.push(format!(
            "directed={}",
            if directed { "True" } else { "False" }
        ));
    }
    if args.self_loops == SelfLoops::Keep {
        python.push("self_loops=\"keep\"".into());
    }
    match args.duplicates {
        Duplicates::Collapse => python.push("duplicates=\"collapse\"".into()),
        Duplicates::Sum => python.push("duplicates=\"sum\"".into()),
        Duplicates::Events => {}
    }
    if args.ids == IdType::String {
        python.push("ids=\"string\"".into());
    }
    if let Some(out) = &args.common.out {
        python.push(format!("out={}", text(&out.display().to_string())));
    }
    Call {
        python: format!("eg.read({})", python.join(", ")),
        command: format!("everygraph {}", words.join(" ")),
    }
}

fn seconds_since(ns: i64) -> u64 {
    let now = everygraph_host::now_ns().unwrap_or(ns);
    u64::try_from(now.saturating_sub(ns) / 1_000_000_000).unwrap_or(0)
}

/// The line of § 5.4 that says why kept work is not used.
fn restart_line(restart: Restart, since: u64) -> String {
    let ago = age(since);
    match restart {
        Restart::InputChanged => {
            format!("The file has changed since the run stopped {ago}: starting again.")
        }
        Restart::Version(p) => format!(
            "Everygraph has changed since the run stopped {ago}: starting again from {}.",
            p.name()
        ),
        Restart::Layout(p) => format!(
            "The kept {} was laid out for a larger memory budget: starting again from {}.",
            p.name(),
            p.name()
        ),
        Restart::Missing(p) => format!(
            "Part of the scratch from the run stopped {ago} is missing: starting again \
             from {}.",
            p.name()
        ),
    }
}

/// The detail of a kept phase's line: what it made.
fn kept_detail(job: &Job, phase: Phase) -> String {
    let detail = job.detail(phase).unwrap_or_default();
    let n = |key: &str| detail.get(key).and_then(Value::as_u64).unwrap_or(0);
    match phase {
        Phase::Reading => counted(n("rows"), "row", "rows"),
        Phase::Identifiers => counted(n("identifiers"), "identifier", "identifiers"),
        _ => counted(n("buckets"), "part", "parts"),
    }
}

/// The `old-scratch` warning (R-10, § 6.2) for each scratch directory of `root` that no
/// live run holds, other than `ours`, on standard error.
fn old_scratch(root: &Path, ours: &Path) {
    let style = crate::render::stderr();
    let text = old_scratch_text(&native::others(root, ours), style);
    let _ = io::stderr().write_all(style.symbols(&text).as_bytes());
}

/// The warnings for `others`: at most three, then how many more.
fn old_scratch_text(others: &[Other], style: Style) -> String {
    const SHOWN: usize = 3;
    let mut text = String::new();
    for other in others.iter().take(SHOWN) {
        let name = shown(&other.dir);
        let when = other
            .stopped
            .map_or_else(String::new, |t| format!(", {}", age(seconds_since(t))));
        let what = format!(
            "Another stopped run left {} of scratch here{when}.",
            size(other.bytes)
        );
        text.push_str(&format!("{} {}\n\n", style.warning(), style.bold(&what)));
        let why = match &other.call {
            Some(call) => format!(
                "{}\n\n{}",
                wrap("  ", 2, &format!("It is {name}, from: {}", call.command), WIDTH),
                wrap(
                    "  ",
                    2,
                    &format!(
                        "Running that command again continues it; to free the space \
                         instead, delete the directory {name}"
                    ),
                    WIDTH,
                )
            ),
            None => wrap(
                "  ",
                2,
                &format!("It is {name}. To free the space, delete the directory {name}"),
                    WIDTH,
                ),
        };
        text.push_str(&format!("{why}\n\n  Continuing with this run.\n\n"));
    }
    if others.len() > SHOWN {
        text.push_str(&format!("  and {} more\n\n", others.len() - SHOWN));
    }
    text
}

/// `path` relative to the working directory when it is inside it, absolute otherwise
/// (§ 5.4, `discard:`).
fn shown(path: &Path) -> String {
    let path = native::canonical(path);
    std::env::current_dir()
        .ok()
        .map(|cwd| native::canonical(&cwd))
        .and_then(|cwd| path.strip_prefix(cwd).ok().map(Path::to_path_buf))
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Whether `path` is a graph file.
pub(crate) fn is_graph(path: &Path) -> bool {
    File::open(path)
        .ok()
        .and_then(|f| FileSource::from_file(f).ok())
        .is_some_and(|s| Container::open(s).is_ok())
}

/// Prints the plan and what would happen, writes nothing, and returns the exit status
/// (§ 2.1: all of it on standard output; with `--json` the plan document there and
/// the text on standard error).
fn dry_run(args: &Args, reader: &TextReader<FileSource>, plan: &Plan, output: &Path) -> u8 {
    let style = if args.common.json {
        crate::render::stderr()
    } else {
        crate::render::stdout()
    };
    let mut text = plan.text(args, reader, style, true);
    let arrow = style.arrow();
    text.push_str(&format!(
        "\n  {}    reading {arrow} identifiers {arrow} building {arrow} checking\n  {}    {}\n\n\
         Dry run: nothing was written.\n  to run it: the same command without --dry-run\n",
        style.dim("phases"),
        style.dim("result"),
        output.display()
    ));
    let refusal = (!plan.fits()).then(|| plan.refusal());
    if args.common.json {
        let _ = io::stderr().write_all(text.as_bytes());
        let document = plan.document(args, reader);
        let _ = writeln!(io::stdout(), "{document}");
    } else {
        let _ = io::stdout().write_all(text.as_bytes());
    }
    match refusal {
        Some(refusal) => {
            refusal.print_text();
            refusal.status()
        }
        None => 0,
    }
}

/// Runs `f` on a pool of `threads` threads: the binary decides how many exist, and the
/// build reserves its buffers for that many.
fn in_pool(
    threads: NonZeroUsize,
    f: impl FnOnce() -> Result<(), WriteError> + Send,
) -> Result<(), WriteError> {
    par::with_threads(threads, f).unwrap_or_else(|e| {
        Err(WriteError::Io {
            path: PathBuf::from("the threads"),
            error: io::Error::other(e.to_string()),
        })
    })
}

/// What a run needs once its plan fits and its job is open.
struct Run<'a> {
    args: &'a Args,
    plan: &'a Plan,
    /// The plan admitted, the budget it was admitted in, and its threads.
    admitted: &'a planner::BuildPlan,
    memory: Memory,
    /// The refusal at the build's checkpoint, when it did not fit with what it counted.
    refused: OnceLock<planner::Refusal>,
    threads: NonZeroUsize,
    output: &'a Path,
    started: Instant,
    started_at: Option<i64>,
    style: Style,
    graph: GraphOptions,
    job: &'a Job,
    lines: Lines,
}

impl Run<'_> {
    /// Ends the job after `e`: a stop keeps the finished phases and prints the stop
    /// block (§ 5.4); a failure removes the scratch, unless the disk filled up and
    /// finished phases can be used once there is room (C-8).
    fn end(&self, e: WriteError) -> Failure {
        let full = native::disk_full(&e);
        let failure = match e {
            WriteError::Build(BuildError::Stopped) | WriteError::Withdrawn => {
                let reason = stop::requested().unwrap_or(Reason::Interrupt);
                let (during, fraction) = self.lines.running().unwrap_or(("checking", None));
                let left = self.job.stop();
                let stop = Stop {
                    args: self.args,
                    output: self.output,
                    job: self.job.id(),
                    style: self.style,
                };
                stop.block(reason, during, fraction, &left);
                return Failure::stopped(reason.status());
            }
            WriteError::Build(e) => match self.refused.get() {
                Some(refusal) => failure::refused(refusal),
                None => failure::build(
                    &self.args.input,
                    self.plan.budget(),
                    self.plan.machine_memory(),
                    e,
                ),
            },
            WriteError::Io { path, error } => failure::io("write", &path, &error),
        };
        let left = self.job.fail(full);
        match &left.scratch {
            Some(dir) => {
                let kept: Vec<&str> = left.kept.iter().map(|p| p.name()).collect();
                failure.left(format!(
                    "Kept {} in {}: once there is room, run the same command again.",
                    kept.join(", "),
                    shown(dir)
                ))
            }
            None => failure,
        }
    }

    /// Builds the graph from `reader` into `NAME.eg.partial`, checks it, and renames it.
    fn write<S: ByteSource + Sync>(&self, reader: &TextReader<S>) -> Result<(), WriteError> {
        let (args, output, job) = (self.args, self.output, self.job);
        let mut options = BuildOptions::new(self.graph, self.threads);
        if args.ids == IdType::String {
            options.ids = options.ids.with_kind(KeyKind::Bytes);
        }
        let provenance = Provenance {
            engine: format!("everygraph {}", env!("CARGO_PKG_VERSION")),
            started: self.started_at,
            finished: everygraph_host::now_ns(),
            inputs: vec![job.input()],
            ..Provenance::default()
        };
        let checkpoint = planner::Checkpoint::new(self.admitted, &self.memory, &self.lines);
        let written = native::write(
            reader,
            &options,
            &self.memory,
            job.scratch(),
            job,
            native::Output::File(output),
            provenance,
            &checkpoint,
            // A signal that came before the graph takes its name stops the run (C-2).
            &|| stop::requested().is_none(),
        );
        if let Some(refusal) = checkpoint.refusal() {
            let _ = self.refused.set(refusal.clone());
        }
        let (written, report, _) = written?;
        let bytes = match written {
            native::Written::File(_, bytes) => bytes,
            native::Written::Memory(b) => b.len() as u64,
        };
        let elapsed = self.started.elapsed().as_secs_f64();
        result_block(output, bytes, &report, elapsed, self.style);
        if args.common.json {
            let kept: Vec<&str> = job.found().kept.iter().map(|p| p.name()).collect();
            let mut document = file_document(job.id(), output, bytes, &report, &kept, elapsed);
            document["written"] = native::written(&job.wrote(), report.edges);
            let _ = writeln!(io::stdout(), "{document}");
        }
        Ok(())
    }
}

/// What the stop block of a job says (§ 5.4).
struct Stop<'a> {
    args: &'a Args,
    output: &'a Path,
    job: &'a str,
    style: Style,
}

impl Stop<'_> {
    /// The stop block on standard error, and with `--json` the stop document on
    /// standard output (§ 5.4).
    fn block(&self, reason: Reason, during: &str, fraction: Option<f64>, left: &Left) {
        let style = self.style;
        let first = match reason {
            Reason::Interrupt => format!("Stopped at your request, during {during}."),
            Reason::Terminate => format!("Stopped by a signal, during {during}."),
        };
        let kept: Vec<&str> = left.kept.iter().map(|p| p.name()).collect();
        let kept_line = match &left.scratch {
            Some(dir) => format!(
                "{}{}{} of scratch in {}",
                kept.join(", "),
                style.dot(),
                size(left.bytes),
                shown(dir)
            ),
            None => "nothing".to_owned(),
        };
        let at = fraction.map_or_else(String::new, |f| format!(" at {}%", (f * 100.0).floor()));
        let name = self
            .output
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let written = if self.output.exists() {
            format!("nothing: {name} is unchanged")
        } else {
            format!("nothing: there is no {name} yet")
        };
        let mut discard = Vec::new();
        if let Some(dir) = &left.scratch {
            discard.push(shown(dir));
        }
        if let Some(partial) = &left.partial {
            discard.push(shown(partial));
        }
        let mut text = format!(
            "{first}\n\n  kept      {kept_line}\n  dropped   {during}{at} {} that phase starts \
             again from its beginning\n  written   {written}\n\n  continue:  run the same \
             command again\n",
            style.dash()
        );
        if !discard.is_empty() {
            let what = match discard.as_slice() {
                [dir, partial] => format!("the directory {dir} and {partial}"),
                [one] if left.scratch.is_some() => format!("the directory {one}"),
                [one, ..] => one.clone(),
                [] => String::new(),
            };
            text.push_str(&format!("  discard:   delete {what}\n"));
        }
        let _ = writeln!(io::stderr(), "{}", style.symbols(&text));
        if self.args.common.json {
            let call = call(self.args);
            let document = json!({
                "schema": 1,
                "job": self.job,
                "operation": "ingest",
                "stopped": {
                    "reason": reason.name(),
                    "during": during,
                    "fraction": fraction,
                    "kept": kept,
                    "dropped": [during],
                    "scratch": left.scratch.as_ref().map(|dir| json!({
                        "path": shown(dir), "bytes": left.bytes,
                    })),
                    "partial": left.partial.as_ref().map(|p| shown(p)),
                    "written": [],
                    "resume": {"python": call.python, "command": call.command},
                    "discard": discard,
                },
            });
            let _ = writeln!(io::stdout(), "{document}");
        }
    }
}

/// The result block of a graph made (G-11 to G-13), on standard error.
fn result_block(output: &Path, bytes: u64, report: &Report, seconds: f64, style: Style) {
    let dot = style.dot();
    let name = output
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let mut text = format!(
        "\n{} {}{dot}{}{dot}{}{dot}{}{dot}{}\n",
        style.ok(),
        style.bold(&name),
        size(bytes),
        counted(report.nodes, "node", "nodes"),
        counted(report.edges, "edge", "edges"),
        duration(seconds)
    );
    let mut dropped = Vec::new();
    if report.dropped_self_loops > 0 {
        dropped.push(counted(
            report.dropped_self_loops,
            "self-loop",
            "self-loops",
        ));
    }
    if report.dropped_duplicates > 0 {
        dropped.push(counted(
            report.dropped_duplicates,
            "duplicate",
            "duplicates",
        ));
    }
    if report.rejected > 0 {
        dropped.push(counted(report.rejected, "rejected row", "rejected rows"));
    }
    if !dropped.is_empty() {
        text.push_str(&format!("  dropped: {}\n", dropped.join(dot)));
    }
    if report.merged > 0 {
        let merged = counted(report.merged, "duplicate", "duplicates");
        text.push_str(&format!("  merged: {merged}, summed into their pairs\n"));
    }
    let next = format!("everygraph map {}", output.display());
    text.push_str(&format!("  next: {}\n", style.bold(&next)));
    let _ = io::stderr().write_all(text.as_bytes());
}

/// The file document of `docs/ux-contract.md` § 4.7.
fn file_document(
    job: &str,
    output: &Path,
    bytes: u64,
    report: &Report,
    kept: &[&str],
    seconds: f64,
) -> Value {
    let mut counts = Map::new();
    let mut dropped = Map::new();
    for (key, value) in report.counts() {
        if let Some(key) = key.strip_prefix("counts.") {
            counts.insert(key.into(), value.into());
        } else if let Some(key) = key.strip_prefix("dropped.").filter(|_| value > 0) {
            dropped.insert(key.into(), value.into());
        }
    }
    json!({
        "schema": 1,
        "job": job,
        "operation": "ingest",
        "made": {"path": output.display().to_string(), "kind": "graph", "bytes": bytes},
        "counts": counts,
        "dropped": dropped,
        "kept": kept,
        "elapsed_seconds": seconds,
    })
}

// The worked example of § 6.2 is written with Unix paths; Windows renders the same
// directory with a drive letter.
#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// The worked example of § 6.2, and the count past three.
    #[test]
    fn other_scratch_is_named_with_its_command_and_counted_past_three() {
        let style = Style {
            unicode: true,
            colour: false,
            terminal: false,
            piped: true,
        };
        let days = 3 * 86_400 * 1_000_000_000;
        let other = |name: &str, call: Option<&str>| Other {
            dir: PathBuf::from("/data").join(name),
            bytes: 12_000_000_000,
            stopped: everygraph_host::now_ns().map(|now| now - days),
            call: call.map(|c| Call {
                command: c.into(),
                ..Call::default()
            }),
        };
        let one = [other(
            ".everygraph-31a0",
            Some("everygraph ingest transfers.parquet --undirected"),
        )];
        let text = old_scratch_text(&one, style);
        let expected = "! Another stopped run left 12.0 GB of scratch here, 3 days ago.\n\n  \
                        It is /data/.everygraph-31a0, from: everygraph ingest \
                        transfers.parquet\n  --undirected\n\n  Running that command again \
                        continues it; to free the space instead, delete the\n  directory \
                        /data/.everygraph-31a0\n\n  Continuing with this run.\n\n";
        assert_eq!(text, expected);
        let five: Vec<Other> = (0..5)
            .map(|i| other(&format!(".everygraph-{i}"), None))
            .collect();
        let text = old_scratch_text(&five, style);
        assert_eq!(text.matches("Another stopped run").count(), 3);
        assert!(text.ends_with("  and 2 more\n\n"), "{text}");
        assert!(
            text.contains("It is /data/.everygraph-0. To free the space"),
            "{text}"
        );
    }
}
