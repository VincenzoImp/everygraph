// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of an ingest (`docs/ux-contract.md` § 3): what was understood of the input,
//! the machine, the budget, the regime and the estimates, as text (§ 3.4) and as the
//! plan document (§ 3.6). The plan, its regime and its document are the engine's
//! (`everygraph_engine::planner::build`), through the build's own holders.

use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use everygraph_core::{ByteSource, Storage};
use everygraph_engine::planner::{self, BuildInput, BuildPlan, BuildSite, Origin, Request};
use everygraph_ingest::build::{self, DirectedFrom, Duplicates, SelfLoops};
use everygraph_ingest::text::{Compression, IdType, TextError, TextReader};

use crate::failure::{self, Failure};
use crate::ingest::Args;
use crate::machine::{Machine, UNKNOWN_FREE_BUDGET};
use crate::render::{Style, count, rough_count, rough_size, size};

/// A compressed edge list holds about this many times its size in text, in lines of
/// about this many bytes: placeholders until a compressed input is sampled before it is
/// decompressed, which is the ingest crate's (`f1-35-ingest-planner`).
const MODEL_COMPRESSION_RATIO: u64 = 4;
const MODEL_LINE_BYTES: u64 = 15;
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

/// The plan of one ingest.
pub(crate) struct Plan {
    pub(crate) build: BuildPlan,
    machine: Machine,
    sample: Sample,
    /// Bytes of text the build reads: the counted work of P-3.
    text_bytes: u64,
    directed: (bool, DirectedFrom),
    scratch_root: PathBuf,
    scratch: Option<Storage>,
    output: PathBuf,
    output_disk: Option<Storage>,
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
            self_loops: args.self_loops,
            duplicates: args.duplicates,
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
            scratch: everygraph_io::storage(scratch_root),
            scratch_root: scratch_root.to_path_buf(),
            output_disk: everygraph_io::storage(output_dir(output)),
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
        let duplicates = match args.duplicates {
            Duplicates::Events => "kept as events",
            Duplicates::Collapse => "collapsed",
            Duplicates::Sum => "summed",
        };
        let loops = match args.self_loops {
            SelfLoops::Drop => "dropped",
            SelfLoops::Keep => "kept",
        };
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
        let disk = self.output_disk.as_ref().map_or_else(String::new, |d| {
            format!("{dot}{} free", rough_size(d.free_bytes))
        });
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
        let _ = writeln!(
            out,
            "  {}      {}",
            style.dim("plan"),
            style.symbols(&self.build.regime_text())
        );
        let [peak, scratch, output] = self.build.estimates();
        let scratch = match scratch.value {
            0 => "no scratch".to_owned(),
            bytes => format!("{} scratch", rough_size(bytes)),
        };
        let _ = writeln!(
            out,
            "  {}     peak {}{dot}{scratch}{dot}result {}",
            style.dim("needs"),
            rough_size(peak.value),
            rough_size(output.value)
        );
        out
    }

    /// The plan document (§ 3.6): the engine's, with the input, the scratch and the
    /// output of `args`.
    pub(crate) fn document(
        &self,
        args: &Args,
        reader: &TextReader<impl ByteSource + Sync>,
    ) -> String {
        let call = crate::ingest::call(args);
        let site = BuildSite {
            python: &call.python,
            command: &call.command,
            input: &args.input,
            input_bytes: reader.source().len(),
            layout: reader.layout(),
            // A dry run opens no job: what a stopped run kept is told when it runs.
            kept: &[],
            directed_from: self.directed.1,
            scratch: &self.scratch_root,
            scratch_from: if args.temp_dir.is_some() {
                Origin::Argument
            } else {
                Origin::Default
            },
            scratch_storage: self.scratch,
            output: Some(&self.output),
            output_storage: self.output_disk,
        };
        self.build.to_json(&site)
    }
}

/// The directory a graph file goes in.
fn output_dir(output: &Path) -> &Path {
    match output.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

#[cfg(test)]
mod tests {
    /// Where the system reports no memory figure, `ingest` takes the command line's own
    /// default, as `info`, `export` and `verify` do, until its cut decides the build
    /// (`f1-08-cli-planner`): the least of its plan is not a budget it is known to work in.
    /// With a figure, the default is the machine's.
    #[test]
    fn with_no_memory_figure_ingest_takes_the_command_lines_default() {
        use std::ffi::OsString;
        use std::path::Path;

        use everygraph_core::{MemorySource, SystemMemory};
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
}
