// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of an ingest (`docs/ux-contract.md` § 3): what was understood of the input,
//! the machine, the budget, the regime and the estimates, as text (§ 3.4) and as the
//! plan document (§ 3.6). The figures come from the engine's plan of the build
//! (`everygraph_engine::planner::build`), through the build's own holders.

use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use everygraph_core::ByteSource;
use everygraph_engine::planner::{self, BuildInput, BuildPlan, Origin, Request};
use everygraph_ingest::build::{self, DirectedFrom, Duplicates, SelfLoops};
use everygraph_ingest::text::{Compression, IdType, TextError, TextReader};

use crate::failure::{self, Failure};
use crate::ingest::Args;
use crate::machine::{Disk, Machine, UNKNOWN_FREE_BUDGET, disk};
use crate::render::{Style, count, json_string, rough_count, rough_size, size, to_f64};

/// A compressed edge list holds about this many times its size in text, in lines of
/// about this many bytes (placeholders of the cost model).
const MODEL_COMPRESSION_RATIO: u64 = 4;
const MODEL_LINE_BYTES: u64 = 15;
/// The phases of an ingest, in order.
const PHASES: [&str; 4] = ["reading", "identifiers", "building", "checking"];
/// An ingest that reads at least this many bytes of text is long and prints its plan
/// (`docs/ux-contract.md` § 1, `B_PLAN`, and P-3; a placeholder).
const LONG_BYTES: u64 = 1_000_000_000;

/// What the start of the input says about its rows.
struct Sample {
    build: build::Sample,
    exact: bool,
}

fn sample<S: ByteSource + Sync>(reader: &TextReader<S>) -> Result<Sample, TextError> {
    let bytes = reader.source().len();
    let block_bytes = u64::try_from(reader.block_bytes()).unwrap_or(u64::MAX);
    match build::Sample::of(reader)? {
        Some(sample) => Ok(Sample {
            exact: sample.blocks <= 1,
            build: sample,
        }),
        None => {
            let rows = bytes * MODEL_COMPRESSION_RATIO / MODEL_LINE_BYTES;
            let blocks = (bytes * MODEL_COMPRESSION_RATIO).div_ceil(block_bytes);
            Ok(Sample {
                build: build::Sample::new(reader, rows, blocks),
                exact: false,
            })
        }
    }
}

/// Where an argument came from (`origin` of § 3.6).
fn origin(given: bool) -> &'static str {
    if given { "argument" } else { "default" }
}

/// The plan of one ingest.
pub(crate) struct Plan {
    pub(crate) build: BuildPlan,
    machine: Machine,
    sample: Sample,
    /// Bytes of text the build reads: the counted work of P-3.
    text_bytes: u64,
    directed: (bool, DirectedFrom),
    scratch_root: PathBuf,
    scratch: Option<Disk>,
    output: PathBuf,
    output_disk: Option<Disk>,
}

impl Plan {
    /// The plan of `args` on `reader` on `machine`, writing `output`, with scratch in
    /// `scratch_root`.
    pub(crate) fn new<S: ByteSource + Sync>(
        args: &Args,
        reader: &TextReader<S>,
        machine: &planner::Machine,
        directed: (bool, DirectedFrom),
        (output, scratch_root): (&Path, &Path),
    ) -> Result<Self, Failure> {
        let sample = sample(reader).map_err(|e| failure::text(&args.input, e))?;
        let graph = build::GraphOptions {
            directed: directed.0,
            ..build::GraphOptions::default()
        };
        let input = BuildInput {
            sample: sample.build,
            options: build::BuildOptions::new(graph, NonZeroUsize::MIN),
            python: format!(
                "{}, ",
                crate::ingest::call(args).python.trim_end_matches(')')
            ),
        };
        let asked = args.common.memory.as_ref();
        let memory = match (asked, machine.memory) {
            (Some((bytes, _)), _) => Some((*bytes, Origin::Argument)),
            // Where the system reports no memory figure, the least of a build is not a
            // budget it is known to work in before its cut: the command line keeps its
            // own default there (`f1-08-cli-planner`).
            (None, None) => Some((UNKNOWN_FREE_BUDGET, Origin::Default)),
            (None, Some(_)) => None,
        };
        let request = Request {
            memory,
            threads: args.common.threads.map(|t| (t, Origin::Argument)),
            ..Request::default()
        };
        let build = planner::build(&input, machine, &request).map_err(|r| failure::refused(&r))?;
        let text_bytes = match reader.layout().compression {
            Compression::None => reader.source().len(),
            _ => reader.source().len() * MODEL_COMPRESSION_RATIO,
        };
        Ok(Self {
            build,
            machine: Machine::from(machine),
            sample,
            text_bytes,
            directed,
            scratch: disk(scratch_root),
            scratch_root: scratch_root.to_path_buf(),
            output_disk: output.parent().and_then(|p| {
                disk(if p.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    p
                })
            }),
            output: output.to_path_buf(),
        })
    }

    /// Whether the budget holds what the build needs before it can know the nodes.
    pub(crate) fn fits(&self) -> bool {
        self.build.fits()
    }

    /// The memory budget.
    pub(crate) fn budget(&self) -> u64 {
        self.build.budget()
    }

    /// Whether the plan block is printed without being asked (P-3).
    pub(crate) fn long(&self) -> bool {
        self.text_bytes >= LONG_BYTES
    }

    /// The machine's memory in all, if known.
    pub(crate) fn machine_memory(&self) -> Option<u64> {
        self.machine.total()
    }

    /// The refusal of a budget below the least the build needs.
    pub(crate) fn refusal(&self) -> Failure {
        failure::refused(self.build.refusal().expect("a plan that does not fit"))
    }

    fn ratio(&self) -> f64 {
        to_f64(self.build.working_bytes()) / to_f64(self.budget().max(1))
    }

    fn reason(&self, times: &str) -> String {
        let ratio = self.ratio();
        if self.build.in_memory() {
            format!("the graph fits the memory budget ({ratio:.1}{times})")
        } else {
            format!("the graph is {ratio:.1}{times} the memory budget")
        }
    }

    /// The headline, the summary and, with `block`, the plan block (§ 3.4).
    pub(crate) fn text(
        &self,
        args: &Args,
        reader: &TextReader<impl ByteSource + Sync>,
        style: Style,
        block: bool,
    ) -> String {
        let dot = style.dot();
        let layout = reader.layout();
        let name = args
            .input
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let rows = self.sample.build.rows;
        let rows = if self.sample.exact {
            format!("{} rows", count(rows))
        } else {
            format!("~{} rows", rough_count(rows))
        };
        let mut out = format!(
            "{}{dot}{}{dot}{rows}\n\n",
            style.bold(&name),
            size(reader.source().len())
        );
        let ids = match (layout.ids, layout.ids_note()) {
            (IdType::String, Some(note)) => format!("text ({note})"),
            (IdType::String, None) => "text".to_owned(),
            _ => "integers".to_owned(),
        };
        let _ = writeln!(out, "  {}       {ids}", style.dim("ids"));
        let direction = match self.directed {
            (true, DirectedFrom::ColumnNames) => "directed (from the column names)",
            (false, DirectedFrom::Default) => "undirected (the column names give no direction)",
            (true, _) => "directed",
            (false, _) => "undirected",
        };
        let (duplicates, loops) = (duplicates_text(args), loops_text(args));
        let value = format!("{direction}{dot}duplicates {duplicates}{dot}self-loops {loops}");
        if 12 + value.chars().count() <= 80 {
            let _ = writeln!(out, "  {}     {value}", style.dim("edges"));
        } else {
            // A second line, aligned with the first value, when one does not fit.
            let _ = writeln!(out, "  {}     {direction}", style.dim("edges"));
            let _ = writeln!(
                out,
                "            duplicates {duplicates}{dot}self-loops {loops}"
            );
        }
        let arrow = style.arrow();
        let roles = [
            ("source", Some(layout.source)),
            ("target", Some(layout.target)),
            ("weight", layout.weight),
            ("time", layout.time),
        ];
        let columns: Vec<String> = roles
            .iter()
            .filter_map(|&(role, at)| Some(format!("{} {arrow} {role}", layout.column_name(at?))))
            .collect();
        let _ = writeln!(out, "  {}   {}", style.dim("columns"), columns.join(dot));
        if !block {
            return out;
        }
        out.push('\n');
        let memory = match self.machine.memory {
            Some(m) => format!(
                "{} RAM ({} free)",
                rough_size(m.machine_total),
                rough_size(m.available())
            ),
            None => "memory unknown".into(),
        };
        let disk = self
            .output_disk
            .as_ref()
            .map_or_else(String::new, |d| format!("{dot}{} free", rough_size(d.free)));
        let _ = writeln!(
            out,
            "  {}   {} cores{dot}{memory}{disk}",
            style.dim("machine"),
            self.machine.cores
        );
        let from = if args.common.memory.is_some() {
            "--memory"
        } else {
            "default"
        };
        let _ = writeln!(
            out,
            "  {}    {} memory ({from})",
            style.dim("budget"),
            size(self.budget())
        );
        if let Some(free) = self.machine.memory.map(|m| m.available()) {
            if self.budget() > free {
                let _ = writeln!(
                    out,
                    "            more than the {} free now: the system may swap",
                    rough_size(free)
                );
            } else if self.budget() == 0 && args.common.memory.is_none() {
                // P-11: the default is 0 when less than the process's reserve is free.
                let _ = writeln!(
                    out,
                    "            the {} free now is less than the process's reserve",
                    rough_size(free)
                );
            }
        }
        let regime = if self.build.in_memory() {
            "build in memory"
        } else {
            "build on disk"
        };
        let _ = writeln!(
            out,
            "  {}      {regime} {} {}",
            style.dim("plan"),
            style.dash(),
            self.reason(style.times())
        );
        let scratch = match self.build.scratch_bytes() {
            0 => "no scratch".to_owned(),
            bytes => format!("{} scratch", rough_size(bytes)),
        };
        let _ = writeln!(
            out,
            "  {}     peak {}{dot}{scratch}{dot}result {}",
            style.dim("needs"),
            rough_size(self.build.reach_bytes()),
            rough_size(self.build.output_bytes())
        );
        out
    }

    /// The plan document (§ 3.6), with `refusal` when the plan does not fit.
    pub(crate) fn document(
        &self,
        args: &Args,
        reader: &TextReader<impl ByteSource + Sync>,
        refusal: Option<&Failure>,
    ) -> String {
        let layout = reader.layout();
        let regime = if self.build.in_memory() {
            "in_memory"
        } else {
            "on_disk"
        };
        let rows = self.sample.build.rows;
        let rows = if self.sample.exact {
            estimate_json(to_f64(rows), "exact")
        } else {
            estimate_json(to_f64(rows), "sampled")
        };
        let memory = self.machine.memory;
        let source = layout.column_name(layout.source);
        let target = layout.column_name(layout.target);
        let compression = match layout.compression {
            Compression::None => "none",
            Compression::Gzip => "gzip",
            Compression::Zstd => "zstd",
        };
        let distinct = {
            let low = to_f64(self.sample.build.distinct);
            let high = to_f64(self.sample.build.rows.saturating_mul(2)).max(low);
            let value = (low * to_f64(self.sample.build.blocks)).clamp(low, high);
            format!("{{\"value\":{value},\"low\":{low},\"high\":{high},\"basis\":\"sampled\"}}")
        };
        let phases: Vec<String> = PHASES
            .iter()
            .map(|name| format!("{{\"name\":\"{name}\",\"kept\":false,\"regime\":\"{regime}\"}}"))
            .collect();
        let ids_kind = if layout.ids == IdType::String {
            "text"
        } else {
            "integer"
        };
        let directed_from = match self.directed.1 {
            DirectedFrom::Caller => "caller",
            DirectedFrom::ColumnNames => "column names",
            DirectedFrom::Default => "default",
        };
        let memory_backed = self.scratch.is_some_and(|d| d.memory_backed);
        let mut out = String::new();
        let _ = write!(
            out,
            "{{\"schema\":1,\"operation\":\"ingest\",\
             \"parameters\":{{\"source\":{s},\"target\":{t},\"directed\":{dir},\
             \"self_loops\":\"{loops}\",\"duplicates\":\"{dups}\",\"ids\":\"{ids}\"}},\
             \"input\":{{\"path\":{path},\"bytes\":{bytes},\"format\":\"text\",\
             \"compression\":\"{compression}\",\"rows\":{rows}}},\
             \"graph\":null,\
             \"detected\":{{\"ids\":{{\"kind\":\"{ids_kind}\",\"distinct\":{distinct}}},\
             \"edges\":{{\"directed\":{dir},\"directed_from\":\"{directed_from}\",\
             \"duplicates\":\"{dup_text}\",\"self_loops\":\"{loop_text}\"}},\
             \"columns\":[{columns}]}},\
             \"machine\":{machine},\
             \"budget\":{{\"memory_bytes\":{budget},\"memory_from\":\"{memory_from}\",\
             \"above_free\":{above},\"threads\":{threads},\"threads_from\":\"{threads_from}\"}},\
             \"regime\":{{\"name\":\"{regime}\",\"reason\":{reason},\
             \"working_bytes\":{working},\"ratio\":{ratio}}},\
             \"phases\":[{phases}],\
             \"estimate\":{{\"peak_memory_bytes\":{peak},\
             \"scratch_bytes\":{scratch},\"output_bytes\":{output_bytes}}},\
             \"scratch\":{{\"path\":{scratch_path},\"from\":\"{scratch_from}\",\
             \"memory_backed\":{memory_backed}{scratch_free}}},\
             \"output\":{{\"path\":{output}{output_free},\"kind\":\"graph\"}},\
             \"fits\":{fits},\"refusal\":{refusal}}}",
            s = json_string(&source),
            t = json_string(&target),
            columns = [
                ("source", Some(layout.source)),
                ("target", Some(layout.target)),
                ("weight", layout.weight),
                ("time", layout.time),
            ]
            .iter()
            .filter_map(|&(role, at)| {
                let name = json_string(&layout.column_name(at?));
                Some(format!("{{\"name\":{name},\"role\":\"{role}\"}}"))
            })
            .collect::<Vec<_>>()
            .join(","),
            dir = self.directed.0,
            loops = match args.self_loops {
                SelfLoops::Drop => "drop",
                SelfLoops::Keep => "keep",
            },
            dups = match args.duplicates {
                Duplicates::Events => "events",
                Duplicates::Collapse => "collapse",
                Duplicates::Sum => "sum",
            },
            ids = if args.ids == IdType::String {
                "string"
            } else {
                "auto"
            },
            path = json_string(&args.input.display().to_string()),
            bytes = reader.source().len(),
            dup_text = duplicates_text(args),
            loop_text = loops_text(args),
            machine = machine_json(&self.machine),
            budget = self.budget(),
            memory_from = origin(args.common.memory.is_some()),
            above = memory.is_some_and(|m| self.budget() > m.available()),
            threads = self.build.threads(),
            threads_from = origin(args.common.threads.is_some()),
            reason = json_string(&self.reason("×")),
            working = self.build.working_bytes(),
            ratio = self.ratio(),
            phases = phases.join(","),
            peak = estimate_json(to_f64(self.build.reach_bytes()), "model"),
            scratch = estimate_json(to_f64(self.build.scratch_bytes()), "model"),
            output_bytes = output_json(self.build.output_bytes(), self.build.entries()),
            scratch_free = free_bytes(self.scratch),
            output_free = free_bytes(self.output_disk),
            scratch_path = json_string(&self.scratch_root.display().to_string()),
            scratch_from = origin(args.temp_dir.is_some()),
            output = json_string(&self.output.display().to_string()),
            fits = self.fits(),
            refusal = refusal.map_or_else(|| "null".to_owned(), |r| r.document().to_string()),
        );
        out
    }
}

/// The `machine` object of the plan document. A value the platform does not report
/// is absent, never 0 (`docs/ux-contract.md` § 3.6).
fn machine_json(machine: &Machine) -> String {
    let memory = machine.memory;
    format!(
        "{{\"cores\":{},\"hardware_threads\":{}{},\"memory_limit_bytes\":{}}}",
        machine.cores,
        machine.hardware_threads,
        memory.map_or_else(String::new, |m| format!(
            ",\"memory_bytes\":{},\"memory_free_bytes\":{}",
            m.machine_total,
            m.available()
        )),
        memory
            .and_then(|m| m.limit)
            .map_or_else(|| "null".to_owned(), |l| l.to_string()),
    )
}

/// The `free_bytes` key of a disk, or nothing where its free space is not known.
fn free_bytes(disk: Option<Disk>) -> String {
    disk.map_or_else(String::new, |d| format!(",\"free_bytes\":{}", d.free))
}

/// The `duplicates` value of `detected.edges`.
fn duplicates_text(args: &Args) -> &'static str {
    match args.duplicates {
        Duplicates::Events => "kept as events",
        Duplicates::Collapse => "collapsed",
        Duplicates::Sum => "summed",
    }
}

/// The `self_loops` value of `detected.edges`.
fn loops_text(args: &Args) -> &'static str {
    match args.self_loops {
        SelfLoops::Drop => "dropped",
        SelfLoops::Keep => "kept",
    }
}

/// An estimate triple (P-7): exact, or a model's value with a factor of two each way.
fn estimate_json(value: f64, basis: &str) -> String {
    let (low, high) = match basis {
        "exact" => (value, value),
        "sampled" => (value * 0.7, value * 1.3),
        _ => (value / 2.0, value * 2.0),
    };
    format!("{{\"value\":{value},\"low\":{low},\"high\":{high},\"basis\":\"{basis}\"}}")
}

/// The `output_bytes` estimate of the plan document: at most the bound of the records of
/// `entries` entries, the sample's (`record_bound`), and at least their control bytes and
/// a byte each.
fn output_json(bound: u64, entries: u64) -> String {
    let low = entries.saturating_add(entries.div_ceil(4)).min(bound);
    format!("{{\"value\":{bound},\"low\":{low},\"high\":{bound},\"basis\":\"sampled\"}}")
}

#[cfg(test)]
mod tests {
    use everygraph_core::SystemMemory;
    use serde_json::Value;

    use super::{free_bytes, machine_json};
    use crate::machine::{Disk, Machine};

    /// Where the system reports no memory figure, `ingest` takes the command line's own
    /// default, as `info`, `export` and `verify` do, until its cut decides the build
    /// (`f1-08-cli-planner`): the least of its plan is not a budget it is known to work in
    /// (review of #689, M1). With a figure, the default is the machine's.
    #[test]
    fn with_no_memory_figure_ingest_takes_the_command_lines_default() {
        use std::ffi::OsString;
        use std::path::Path;

        use everygraph_core::MemorySource;
        use everygraph_ingest::build::DirectedFrom;
        use everygraph_ingest::text::{TextOptions, TextReader};

        use super::Plan;
        use crate::args::{Command, parse};
        use crate::machine::UNKNOWN_FREE_BUDGET;

        let text: Vec<u8> = (0..3_000_u64)
            .flat_map(|i| format!("{i} {}\n", i + 1).into_bytes())
            .collect();
        let reader = TextReader::open(MemorySource::new(text), &TextOptions::default()).unwrap();
        let words: Vec<OsString> = ["ingest", "e.txt"].iter().map(OsString::from).collect();
        let Ok(Ok(Command::Ingest(args))) = parse(&words) else {
            panic!("ingest parses");
        };
        let mut machine = everygraph_host::machine(None);
        let plan = |machine: &_| {
            let to = (Path::new("e.eg"), Path::new("."));
            Plan::new(&args, &reader, machine, (false, DirectedFrom::Default), to).unwrap()
        };
        machine.memory = None;
        let unknown = plan(&machine);
        assert_eq!(unknown.budget(), UNKNOWN_FREE_BUDGET);
        assert!(unknown.fits());
        let memory = SystemMemory::new(64 << 30, 32 << 30, None, None);
        machine.memory = Some(memory);
        let known = plan(&machine);
        assert_eq!(known.budget(), memory.default_budget(machine.cores.get()));
    }

    #[test]
    fn a_value_the_platform_does_not_report_is_absent() {
        let unknown = Machine {
            cores: 2,
            hardware_threads: 2,
            memory: None,
        };
        let doc: Value = serde_json::from_str(&machine_json(&unknown)).unwrap();
        assert!(doc.get("memory_bytes").is_none(), "{doc}");
        assert!(doc.get("memory_free_bytes").is_none(), "{doc}");
        let known = Machine {
            memory: Some(SystemMemory::new(100, 60, None, None)),
            ..unknown
        };
        let doc: Value = serde_json::from_str(&machine_json(&known)).unwrap();
        assert_eq!(doc["memory_bytes"], 100, "{doc}");
        assert_eq!(doc["memory_free_bytes"], 60, "{doc}");
        assert_eq!(free_bytes(None), "");
        let disk = Disk {
            free: 7,
            memory_backed: false,
        };
        assert_eq!(free_bytes(Some(disk)), ",\"free_bytes\":7");
    }
}
