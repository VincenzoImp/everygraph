// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `everygraph export GRAPH --out FILE [--topology-only]` (`docs/api-sketch.md`
//! § 5.1): the graph's edges as a table, `source` and `target`, in the format of
//! `FILE`'s extension. One row per connected pair, in graph order; an undirected pair
//! once, from its smaller node. The edge columns stored with the lists (a weight, a
//! time) are not exported yet: the command says which it leaves out. With
//! `--topology-only` it leaves them out on purpose, and prints that the output is not
//! anonymized (`design/DECISIONS.md`, "A structure-only export";
//! `docs/research/README.md` H7).

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use everygraph_core::{InsufficientBudget, Memory, MemoryKind, Reservation};
use everygraph_format::adjacency::{Adjacency, Batch};
use everygraph_io::table::{TableError, TableWriter};
use serde_json::json;

use crate::args::Common;
use crate::failure::{self, Failure, usage};
use crate::graph;
use crate::ingest::is_graph;
use crate::machine::{Limits, Machine};
use crate::progress::{self, Lines};
use crate::render::{counted, size};
use crate::table::{self, Nodes};
use everygraph_ingest::native;

const HELP: &str = "\
Write the edges of a graph to a file, in the format of its extension.

Usage
  everygraph export GRAPH --out FILE [OPTIONS]

Options
  --out FILE            where the edges go: .parquet, .arrow, .csv or .json
  --topology-only       the edges alone, without any property column; the output
                        is not anonymized: structure alone can identify people
  --overwrite           replace FILE if it is in the way
  --memory SIZE         the memory budget, for example 8GB
  --threads N           the most threads to use
  --json                print the file document, with nothing around it
  --progress plain      progress as one line per finished phase, never redrawn
  -h, --help            this text

Short forms: -o for --out, -m for --memory, -t for --threads.
";

/// Pairs per batch written.
const BATCH_ENTRIES: usize = 1 << 16;

/// What the command was asked.
#[derive(Debug, clap::Args)]
#[command(override_help = HELP)]
pub(crate) struct Args {
    #[arg(value_name = "GRAPH")]
    graph: PathBuf,
    #[arg(long)]
    topology_only: bool,
    #[command(flatten)]
    pub(crate) common: Common,
}

/// Runs the command; returns the exit status.
pub(crate) fn main(args: &Args) -> u8 {
    let outcome = if args.common.out.is_none() {
        Err(usage(
            "export needs --out FILE: the format follows its extension.".into(),
            "export",
        ))
    } else {
        run(&args.graph, &args.common, args.topology_only)
    };
    outcome.unwrap_or_else(|failure| failure.report(args.common.json))
}

fn run(path: &Path, common: &Common, topology: bool) -> Result<u8, Failure> {
    let started = Instant::now();
    let out = common.out.as_deref().unwrap_or(path);
    table::format_of(out)?;
    if out.exists() && !common.overwrite {
        return Err(failure::output_exists(out, is_graph(out)));
    }
    let machine = Machine::probe();
    let (budget, memory) = machine.accountant(common, machine.threads(common), path)?;
    let limits = (budget, machine.total());
    let graph = graph::open(path, &memory, limits)?;
    let nodes = Nodes::new(graph::dictionary(&graph, path, &memory, limits)?);
    let left_out = graph.edge_columns();
    if topology {
        let _ = writeln!(
            io::stderr(),
            "The output is not anonymized: structure alone can identify people."
        );
    } else if !left_out.is_empty() {
        let _ = writeln!(
            io::stderr(),
            "Not exported: the edge columns {}. The output holds source and target only.",
            left_out.join(", ")
        );
    }
    let data = graph.data().map_err(|e| graph::container_error(path, &e))?;
    let bytes = everygraph_core::ByteSource::as_slice(&data)
        .ok_or_else(|| failure::internal("The adjacency data is not in memory."))?;
    let adjacency = Adjacency::new(graph.index(), bytes).map_err(|e| failure::corrupt(path, &e))?;
    let lines = Lines::new(crate::render::stderr().progress(common.plain()));
    lines.start();
    let mut rows = 0_u64;
    let schema = [
        ("source", nodes.file_type(false)),
        ("target", nodes.file_type(false)),
    ];
    let refused = |e: &InsufficientBudget| failure::memory("The export", limits, e);
    let written = table::write(out, (&memory, &refused), &schema, |writer, failed| {
        rows = pairs(
            &adjacency,
            graph.directed(),
            &nodes,
            (&memory, limits),
            (writer, failed),
            path,
        )?;
        Ok(())
    })?;
    lines.done_if_long("writing", &counted(rows, "row", "rows"));

    let seconds = started.elapsed().as_secs_f64();
    progress::made(
        out,
        &[size(written), counted(rows, "edge", "edges")],
        seconds,
    );
    if common.json {
        let job = native::job_id(&[
            "export",
            &native::canonical(path).display().to_string(),
            &native::canonical(out).display().to_string(),
            &topology.to_string(),
        ]);
        let doc = json!({
            "schema": 1,
            "job": job,
            "operation": "export",
            "made": {"path": out.display().to_string(), "kind": "file", "bytes": written},
            "counts": {"rows": rows},
            "dropped": {},
            "kept": [],
            "elapsed_seconds": seconds,
        });
        println!("{doc}");
    }
    Ok(0)
}

/// Writes every pair of `adjacency` to `writer`; returns how many. On an undirected
/// graph each pair is in both lists and is written once, from its smaller node.
///
/// A batch decodes at most [`BATCH_ENTRIES`] lists. The rows go to `writer`
/// [`BATCH_ENTRIES`] at a time. Both are reserved in `memory`, within `limits`: the
/// rows, as pairs of nodes and as their identifiers, and the batch's buffer, which a
/// long list grows past [`BATCH_ENTRIES`] entries.
fn pairs<S: everygraph_core::ByteSource>(
    adjacency: &Adjacency<'_>,
    directed: bool,
    nodes: &Nodes<'_, S>,
    (memory, limits): (&Memory, Limits),
    (writer, failed): (&mut TableWriter, &dyn Fn(TableError) -> Failure),
    graph: &Path,
) -> Result<u64, Failure> {
    let n = adjacency.index().nodes();
    let corrupt = |e| failure::corrupt(graph, &e);
    let refused = |e| failure::memory("The export", limits, &e);
    let most = usize::try_from(adjacency.index().entries())
        .map_or(BATCH_ENTRIES, |e| e.min(BATCH_ENTRIES));
    let pairs = 2 * (most * size_of::<Option<u32>>()) as u64
        + 2 * nodes.ids_bytes(most).map_err(corrupt)?;
    // Declared first, the reservation is released after what it covers is freed.
    let mut held = Reservation::empty(memory, "export batch", MemoryKind::Anonymous);
    held.try_resize(pairs).map_err(refused)?;
    let mut batch = Batch::default();
    let (mut sources, mut targets) = (Vec::with_capacity(most), Vec::with_capacity(most));
    let mut rows = 0;
    let mut flush = |sources: &mut Vec<Option<u32>>, targets: &mut Vec<Option<u32>>| {
        let s = nodes.ids(sources.iter().copied()).map_err(corrupt)?;
        let t = nodes.ids(targets.iter().copied()).map_err(corrupt)?;
        writer.write(&[s.values(), t.values()]).map_err(failed)?;
        rows += sources.len() as u64;
        sources.clear();
        targets.clear();
        Ok::<(), Failure>(())
    };
    let lists = u32::try_from(BATCH_ENTRIES).expect("2^16");
    let mut next = 0;
    while next < n {
        let range = next..n.min(next.saturating_add(lists));
        let entries = adjacency.batch_entries(range.clone(), BATCH_ENTRIES);
        if entries > batch.capacity().0 {
            // The old buffers go first: a decode overwrites them.
            batch.shrink_to(0, 0);
            held.try_resize(pairs + Batch::bytes_for(entries, BATCH_ENTRIES) as u64)
                .map_err(refused)?;
            batch.reserve(entries, BATCH_ENTRIES);
        }
        next = adjacency
            .decode_nodes(range, BATCH_ENTRIES, &mut batch)
            .map_err(|e| failure::corrupt(graph, &e))?;
        for (u, list) in batch.iter() {
            for &v in list.iter().filter(|&&v| directed || u.get() <= v) {
                sources.push(Some(u.get()));
                targets.push(Some(v));
                if sources.len() == BATCH_ENTRIES {
                    flush(&mut sources, &mut targets)?;
                }
            }
        }
    }
    flush(&mut sources, &mut targets)?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use everygraph_core::untracked;

    use crate::args::{self, Command};
    use crate::table::tests::{RESOLUTION, cycle, long};

    /// An export allocates no more beyond its ledger than the counted allocator's
    /// resolution: a batch of pairs of identifiers of 4,000 bytes, as nodes and as text,
    /// is reserved before it is held.
    #[test]
    fn an_export_holds_its_rows_in_its_budget() {
        let dir = std::env::temp_dir().join(format!("everygraph-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let graph = cycle(&dir, "long", 2_000, long);
        let out = dir.join("edges.csv");
        let line: Vec<OsString> = ["export", &graph.display().to_string(), "--out"]
            .into_iter()
            .map(Into::into)
            .chain([out.into(), "--memory".into(), "1GB".into()])
            .collect();
        let Ok(Ok(Command::Export(export))) = args::parse(&line) else {
            panic!("not an export");
        };
        let measure = untracked::Measure::start();
        assert_eq!(super::main(&export), 0);
        let beyond = measure.peak().unwrap();
        assert!(beyond <= RESOLUTION, "{beyond} bytes beyond the ledger");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
