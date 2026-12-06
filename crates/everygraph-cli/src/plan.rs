// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of an ingest (`docs/ux-contract.md` § 3): what was understood of the input,
//! the machine, the budget, the regime and the estimates, as text (§ 3.4) and as the
//! plan document (§ 3.6). The plan, its regime and its document are the engine's
//! (`everygraph_engine::planner::build`), through the build's own holders.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use everygraph_core::{ByteSource, Storage};
use everygraph_engine::planner::{self, BuildInput, BuildPlan, BuildSite, Origin, Request};
use everygraph_host::render::{Event, Input, Surface, render};
use everygraph_ingest::build::{self, DirectedFrom, GraphOptions};
use everygraph_ingest::text::{Compression, TextReader};
use serde_json::Value;

use crate::failure::{self, Failure};
use crate::ingest::Args;
use crate::machine::{Machine, UNKNOWN_FREE_BUDGET};
use crate::render::{Style, WIDTH};

/// An ingest that reads at least this many bytes of text is long and prints its plan
/// (`docs/ux-contract.md` § 1, `B_PLAN`, and P-3; a placeholder).
const LONG_BYTES: u64 = 1_000_000_000;

/// The plan of one ingest.
pub(crate) struct Plan {
    pub(crate) build: BuildPlan,
    machine: Machine,
    /// The build's sample, and whether its count of rows is exact.
    sample: (build::Sample, bool),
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
        let sample = everygraph_host::sample(reader).map_err(|e| failure::text(&args.input, e))?;
        let graph = build::GraphOptions {
            directed: directed.0,
            self_loops: args.self_loops,
            duplicates: args.duplicates,
        };
        let input = BuildInput {
            sample: sample.0,
            options: build::BuildOptions::new(graph, NonZeroUsize::MIN),
            python: format!(
                "{}, ",
                crate::ingest::call(args).python.trim_end_matches(')')
            ),
        };
        let asked = args.common.memory.as_ref();
        let threads = args.common.threads.unwrap_or(machine.cores).get();
        crate::machine::within(asked, machine.memory.as_ref(), threads)?;
        let memory = match (asked, machine.memory) {
            (Some(given), _) => Some((given.bytes, given.origin)),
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
            _ => reader.source().len() * everygraph_host::MODEL_COMPRESSION_RATIO,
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
        let name = args
            .input
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let graph = GraphOptions {
            directed: self.directed.0,
            self_loops: args.self_loops,
            duplicates: args.duplicates,
        };
        let rows = (self.sample.0.rows, self.sample.1);
        let bytes = reader.source().len();
        let input = Input::of(name, bytes, reader.layout(), rows, &graph, self.directed.1);
        let document: Value =
            serde_json::from_str(&self.document(args, reader)).expect("the plan document is JSON");
        let mut events = vec![Event::Input(&input)];
        if block {
            events.push(Event::Plan {
                document: &document,
                long: true,
            });
        }
        render(&events, Surface::Command, style, WIDTH)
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
