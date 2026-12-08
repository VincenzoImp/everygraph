// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The plan of an ingest (`docs/ux-contract.md` § 3): what was understood of the input,
//! the machine, the budget, the regime and the estimates, as text (§ 3.4) and as the
//! plan document (§ 3.6). The plan, its regime and its document are the engine's
//! (`everygraph_engine::planner::build`), through the build's own holders.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use everygraph_core::{ByteSource, Storage};
use everygraph_engine::planner::{self, BuildPlan, BuildSite, Origin, Request};
use everygraph_host::build;
use everygraph_host::message::PythonCall;
use everygraph_host::render::{Event, Input, Surface, render};
use everygraph_ingest::build::{BuildOptions, DirectedFrom, GraphOptions, Sample};
use everygraph_ingest::text::TextReader;
use serde_json::Value;

use crate::failure::{self, Failure};
use crate::ingest::Args;
use crate::machine::{Machine, UNKNOWN_FREE_BUDGET};
use crate::render::{Style, WIDTH};

/// The plan of one ingest.
pub(crate) struct IngestPlan {
    pub(crate) build: BuildPlan,
    machine: Machine,
    /// The build's sample, and whether its count of rows is exact.
    sample: (Sample, bool),
    directed: (bool, DirectedFrom),
    scratch_root: PathBuf,
    scratch: Option<Storage>,
    output: PathBuf,
    output_disk: Option<Storage>,
}

impl IngestPlan {
    /// The plan of `args` on `reader` on `machine`, writing `output`, with scratch in
    /// `scratch_root`.
    pub(crate) fn new<S: ByteSource + Sync>(
        args: &Args,
        reader: &TextReader<S>,
        machine: &planner::Machine,
        directed: (bool, DirectedFrom),
        (output, scratch_root): (&Path, &Path),
    ) -> Result<Self, Failure> {
        let sample = build::sample(reader).map_err(|e| failure::text(&args.input, e))?;
        let graph = GraphOptions {
            directed: directed.0,
            self_loops: args.self_loops,
            duplicates: args.duplicates,
        };
        let options = BuildOptions::new(graph, NonZeroUsize::MIN);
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
        let python = crate::ingest::call(args).python;
        let build = build::plan(sample.0, options, machine, &request)
            .map_err(|r| failure::refused(&r, PythonCall::Read(&python), &args.input))?;
        Ok(Self {
            build,
            machine: Machine::from(machine),
            sample,
            directed,
            scratch: everygraph_io::storage(scratch_root),
            scratch_root: scratch_root.to_path_buf(),
            output_disk: everygraph_io::storage(build::directory(output)),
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

    /// Whether the plan block is printed without being asked (P-3), as for every
    /// operation (`everygraph_host::render::long`).
    pub(crate) fn long(&self, args: &Args, reader: &TextReader<impl ByteSource + Sync>) -> bool {
        everygraph_host::render::long(&self.document(args, reader))
    }

    /// The machine's memory in all, if known.
    pub(crate) fn machine_memory(&self) -> Option<u64> {
        self.machine.total()
    }

    /// The refusal of a budget below the least the build needs, for `args`.
    pub(crate) fn refusal(&self, args: &Args) -> Failure {
        let refusal = self.build.refusal().expect("a plan that does not fit");
        let python = crate::ingest::call(args).python;
        failure::refused(refusal, PythonCall::Read(&python), &args.input)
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
        let document = self.document(args, reader);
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
    /// output of `args`, and its words.
    pub(crate) fn document(
        &self,
        args: &Args,
        reader: &TextReader<impl ByteSource + Sync>,
    ) -> Value {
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
        everygraph_host::document::build(&self.build, &site)
    }
}

/// The last lines of a dry run (§ 3.4): the notice, and the way to run it only when the
/// plan `fits`; a plan that does not fit is followed by its refusal instead.
pub(crate) fn dry_run_end(fits: bool, run_it: &str) -> String {
    let mut text = String::from("Dry run: nothing was written.\n");
    if fits {
        text.push_str(&format!("  to run it: {run_it}\n"));
    }
    text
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

        use super::IngestPlan;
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
            IngestPlan::new(&args, &reader, machine, (false, DirectedFrom::Default), to).unwrap()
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
