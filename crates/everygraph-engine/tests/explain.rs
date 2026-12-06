// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The text of `explain` (`docs/ux-contract.md` § 3.4, `design/preview/explain.md`), whole,
//! for the plans of the preview, made by the planner on the counts of three graphs of
//! the preview and a machine of 16 cores: a plan in memory at the default budget, a plan
//! that streams, a plan that builds the in-lists first, a refusal with its two budgets on
//! either surface, a plan after a run, and an experimental operation whose state grows
//! with the entries and the threads. The plan decided after counting is in
//! `tests/planner/checkpoints.rs`, beside the entry with a checkpoint.
//!
//! The goldens are plans of entries declared in the tests (`tests/declared`), whose
//! holders are fixed: their text changes only when the planner or its text does. One
//! figure of theirs is the edge-map framework's, not the entry's: the partial values, one
//! per reduction block (`edge_map::blocks`); it is shown as `#`, and the totals hold it
//! far below their rounding. The plans of the registry's own entries keep the
//! words and the layout of the preview, whatever their figures (`shape`).

#![forbid(unsafe_code)]

use std::num::NonZeroUsize;

use everygraph_core::{Rounding, Storage, SystemMemory};
use everygraph_engine::hints::Hints;
use everygraph_engine::planner::{self, Force, Graph, Machine, Origin, Plan, Request, Surface};
use everygraph_engine::run::{Call, RunFacts};
use everygraph_kernels::operation::Value as Arg;
use serde_json::Value;

mod declared;

const GB: u64 = 1_000_000_000;
const MB: u64 = 1_000_000;

/// A machine of 16 cores and 61 GB, 40 GB of it available, in a container of `limit`
/// bytes when there is one.
fn machine(limit: Option<u64>) -> Machine {
    let n = |n| NonZeroUsize::new(n).unwrap();
    Machine {
        cores: n(16),
        hardware_threads: n(32),
        memory: Some(SystemMemory::new(61 * GB, 40 * GB, limit, limit)),
        storage: Some(Storage {
            memory_backed: false,
            free_bytes: 500 * GB,
        }),
        pages: Rounding {
            from: 1 << 16,
            page: 1 << 12,
        },
    }
}

/// A graph file `name` of `nodes` nodes and `entries` entries in lists of at most
/// `longest`, whose data part holds `data` bytes, cold in the page cache.
fn file(
    name: &str,
    (nodes, entries, longest): (u32, u64, u32),
    data: u64,
    directed: bool,
) -> Graph {
    let n = u64::from(nodes);
    Graph {
        path: Some(format!("graphs/{name}")),
        bytes: data + 13 * n,
        nodes,
        edges: if directed { entries } else { entries / 2 },
        entries,
        data_bytes: data,
        max_degree: longest,
        directed,
        repeats: false,
        kept: false,
        held: 6 * n,
        opened: 23 * n,
        inn: None,
        in_size: None,
        hints: Hints::default(),
        stored: Some(planner::Stored {
            cached: Some(0),
            direct: Ok(()),
        }),
    }
}

/// com-orkut: 3,072,441 nodes, 117,185,083 edges, edges 481 MB (PR #625).
fn orkut() -> Graph {
    file(
        "com-orkut.eg",
        (3_072_441, 234_370_166, 33_313),
        481 * MB,
        false,
    )
}

/// twitter-2010, directed, without its in-lists (`docs/FINDINGS.md`).
fn twitter() -> Graph {
    file(
        "twitter-2010.eg",
        (41_652_230, 1_468_365_182, 2_997_469),
        5_800 * MB,
        true,
    )
}

fn call(name: &str) -> Call {
    everygraph_engine::call(name, Vec::new()).unwrap()
}

/// The bytes of a budget as a way forward types it: `39MB`, `1.5GB`.
fn typed_bytes(text: &str) -> u64 {
    let number = text.trim_end_matches(char::is_alphabetic);
    let unit: u64 = match &text[number.len()..] {
        "kB" => 1_000,
        "MB" => 1_000_000,
        "GB" => 1_000_000_000,
        other => panic!("a unit: {other}"),
    };
    let (whole, tenths) = number.split_once('.').unwrap_or((number, "0"));
    whole.parse::<u64>().unwrap() * unit + tenths.parse::<u64>().unwrap() * unit / 10
}

/// The plan of `name` on `graph`, with the budget `memory` given, else the default.
fn plan(name: &str, graph: &Graph, limit: Option<u64>, memory: Option<u64>) -> Plan {
    plan_of(&call(name), graph, limit, memory)
}

/// The plan of `call` on `graph`, with the budget `memory` given, else the default.
fn plan_of(call: &Call, graph: &Graph, limit: Option<u64>, memory: Option<u64>) -> Plan {
    let request = Request {
        memory: memory.map(|m| (m, Origin::Argument)),
        ..Request::default()
    };
    planner::plan(call, graph, &machine(limit), &request).unwrap()
}

fn ranking() -> Call {
    declared::RANKING.call([]).unwrap()
}

fn grouping() -> Call {
    declared::GROUPING.call([]).unwrap()
}

/// `text` with the figure of its partial values as `#`, where the figure ends: the
/// framework's figure, not the entry's.
fn masked(text: &str) -> String {
    let lines: Vec<String> = text
        .lines()
        .map(|l| match l.split_once('≤') {
            Some((head, _)) if head.trim_start().starts_with("partial values") => {
                let width = l.chars().count() - head.chars().count();
                format!("{head}{:>width$}", "≤ #")
            }
            _ => l.to_owned(),
        })
        .collect();
    lines.join("\n")
}

/// The words of `text`, each figure (a number and its unit) as `#`, one space between
/// words: what holds whatever the figures are.
fn shape(text: &str) -> String {
    const UNITS: [&str; 6] = ["bytes", "TB", "GB", "MB", "kB", "B"];
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c.is_ascii_digit() {
            rest = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == ',' || c == '.');
            if let Some(unit) = UNITS.iter().find(|u| {
                rest.strip_prefix(' ')
                    .and_then(|r| r.strip_prefix(**u))
                    .is_some_and(|r| !r.starts_with(char::is_alphanumeric))
            }) {
                rest = &rest[1 + unit.len()..];
            }
            out.push('#');
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// § 1: in memory at the default budget. The `fits` line names where the budget came
/// from; the `plan` line gives the regime and its reason; the stages list their holders,
/// with the count behind a figure that is one count times a size, `≤` before a bound
/// with no known least, and the stage of the peak marked. A stage that only opens the
/// file is one line. `PageRank` reads alike.
#[test]
fn a_plan_in_memory_at_the_default_budget() {
    let p = plan_of(&ranking(), &orkut(), None, None);
    assert_eq!(
        masked(&p.shown(Surface::Python).to_string()),
        "\
Plan for ranking() on com-orkut.eg — damping 0.85, max_iter 100
  fits     peak 172 MB of 39.9 GB budget (default)
  plan     in memory — the graph fits the memory budget

  1  keep per-node state              memory            98.5 MB
  2  compute ranks                    memory             3.4 MB   at most 101 passes
  3  write the result                 disk                    —

  stages
    opening                                                     122 MB
    ranking, at its peak                                        172 MB
      graph indexes                                            18.4 MB
      strengths                  3,072,441 × 8 bytes           24.6 MB
      ranks                      3,072,441 × 24 bytes          73.7 MB
      partial values                                               ≤ #
      read buffers               16 × 215 kB                  ≤ 3.4 MB
      page rounding                                           ≤ 131 kB
      outside the ledger         reserve                       51.6 MB

  why      3,072,441 nodes × 32 bytes = 98.5 MB of state
           the edges (481 MB) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  16 · reads: ranking warmed ahead"
    );
    let pagerank = plan("pagerank", &orkut(), None, None);
    assert_eq!(
        shape(&pagerank.shown(Surface::Python).to_string()),
        shape(
            "\
Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
  fits     peak 172 MB of 39.9 GB budget (default)
  plan     in memory — the graph fits the memory budget

  1  keep per-node state              memory            98.9 MB
  2  compute ranks                    memory             3.4 MB   at most 101 passes
  3  write the result                 disk                    —

  stages
    opening                                                     122 MB
    pagerank, at its peak                                       172 MB
      graph indexes                                            18.4 MB
      strengths                  3,072,441 × 8 bytes           24.6 MB
      ranks                      3,072,441 × 24 bytes          73.7 MB
      node sets                                                 390 kB
      partial values                                         ≤ 30.0 kB
      read buffers               16 × 215 kB                  ≤ 3.4 MB
      page rounding                                           ≤ 152 kB
      outside the ledger         reserve                       51.6 MB

  why      3,072,441 nodes × 32 bytes = 98.9 MB of state
           the edges (481 MB) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  16 · reads: pagerank warmed ahead"
        )
    );
}

/// § 2: a plan that streams, in a container of 400 MB with a budget of 400 MB. The
/// readers' buffers show the threads behind them; the origin of the budget is spelled as
/// each interface takes it. `PageRank` reads alike.
#[test]
fn a_plan_that_streams_names_the_budget_as_each_interface_takes_it() {
    let p = plan_of(&ranking(), &orkut(), Some(400 * MB), Some(400 * MB));
    let python = p.shown(Surface::Python).to_string();
    assert_eq!(
        masked(&python),
        "\
Plan for ranking() on com-orkut.eg — damping 0.85, max_iter 100
  fits     peak 286 MB of 400 MB budget (memory=)
  plan     edges on disk, read in passes — the graph is 1.2× the memory budget

  1  keep per-node state              memory            98.5 MB
  2  compute ranks                    edges from disk    117 MB   at most 101 passes
  3  write the result                 disk                    —

  stages
    opening                                                     122 MB
    ranking, at its peak                                        286 MB
      graph indexes                                            18.4 MB
      strengths                  3,072,441 × 8 bytes           24.6 MB
      ranks                      3,072,441 × 24 bytes          73.7 MB
      partial values                                               ≤ #
      read buffers               16 × 7.3 MB                  ≤ 117 MB
      page rounding                                           ≤ 131 kB
      outside the ledger         reserve                       51.8 MB

  why      3,072,441 nodes × 32 bytes = 98.5 MB of state
           the edges (481 MB) stay on disk and are read in passes, 7.0 MB at a time
  reads    direct · the page cache cannot keep the edges: 114 MB free
  threads  16 · reads: ranking read in order"
    );
    let command = python.replace(" budget (memory=)", " budget (--memory)");
    assert_eq!(p.to_string(), command);
    assert_eq!(p.shown(Surface::Command).to_string(), command);
    let pagerank = plan("pagerank", &orkut(), Some(400 * MB), Some(400 * MB));
    assert_eq!(
        shape(&pagerank.shown(Surface::Python).to_string()),
        shape(
            "\
Plan for pagerank() on com-orkut.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
  fits     peak 286 MB of 400 MB budget (memory=)
  plan     edges on disk, read in passes — the graph is 1.2× the memory budget

  1  keep per-node state              memory            98.9 MB
  2  compute ranks                    edges from disk    117 MB   at most 101 passes
  3  write the result                 disk                    —

  stages
    opening                                                     122 MB
    pagerank, at its peak                                       286 MB
      graph indexes                                            18.4 MB
      strengths                  3,072,441 × 8 bytes           24.6 MB
      ranks                      3,072,441 × 24 bytes          73.7 MB
      node sets                                                 390 kB
      partial values                                         ≤ 30.0 kB
      read buffers               16 × 7.3 MB                  ≤ 117 MB
      page rounding                                           ≤ 152 kB
      outside the ledger         reserve                       51.8 MB

  why      3,072,441 nodes × 32 bytes = 98.9 MB of state
           the edges (481 MB) stay on disk and are read in passes, 7.0 MB at a time
  reads    direct · the page cache cannot keep the edges: 114 MB free
  threads  16 · reads: pagerank read in order"
        )
    );
}

/// § 3: a directed graph whose file does not hold its in-lists. The build is a stage of
/// its own, here the peak, and the kernel's stage holds the in-lists it built. `PageRank`
/// reads alike.
#[test]
fn a_plan_that_builds_the_in_lists_lists_both_stages() {
    let p = plan_of(&ranking(), &twitter(), None, None);
    assert_eq!(
        masked(&p.shown(Surface::Python).to_string()),
        "\
Plan for ranking() on twitter-2010.eg — damping 0.85, max_iter 100
  fits     peak 13.4 GB of 39.9 GB budget (default)
  plan     in memory — the graph fits the memory budget

  1  keep per-node state              memory             1.3 GB
  2  transpose the edges into memory  memory             6.8 GB   once, kept for later calls
  3  compute ranks                    memory             2.9 GB   at most 101 passes
  4  write the result                 disk                    —

  stages
    opening                                                     1.0 GB
    transposing, at its peak                                   13.4 GB
      graph indexes                                             250 MB
      edges turned around                                    ≤ 13.0 GB
      outside the ledger         reserve                       88.6 MB
    ranking                                                    11.4 GB
      graph indexes                                             250 MB
      strengths                  41,652,230 × 8 bytes           333 MB
      ranks                      41,652,230 × 24 bytes         1000 MB
      partial values                                               ≤ #
      read buffers               16 × 179 MB                  ≤ 2.9 GB
      edges turned around                                     ≤ 6.8 GB
      page rounding                                           ≤ 131 kB
      outside the ledger         reserve                       84.7 MB

  why      41,652,230 nodes × 32 bytes = 1.3 GB of state
           the edges (5.8 GB) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  16 · reads: transposing warmed ahead, ranking warmed ahead"
    );
    let pagerank = plan("pagerank", &twitter(), None, None);
    assert_eq!(
        shape(&pagerank.shown(Surface::Python).to_string()),
        shape(
            "\
Plan for pagerank() on twitter-2010.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
  fits     peak 13.4 GB of 39.9 GB budget (default)
  plan     in memory — the graph fits the memory budget

  1  keep per-node state              memory             1.3 GB
  2  transpose the edges into memory  memory             6.8 GB   once, kept for later calls
  3  compute ranks                    memory             2.9 GB   at most 100 passes
  4  write the result                 disk                    —

  stages
    opening                                                     1.0 GB
    transposing, at its peak                                   13.4 GB
      graph indexes                                             250 MB
      edges turned around                                    ≤ 13.0 GB
      outside the ledger         reserve                       88.6 MB
    pagerank                                                   11.4 GB
      graph indexes                                             250 MB
      strengths                  41,652,230 × 8 bytes           333 MB
      ranks                      41,652,230 × 24 bytes         1000 MB
      partial values                                          ≤ 102 kB
      read buffers               16 × 179 MB                  ≤ 2.9 GB
      edges turned around                                     ≤ 6.8 GB
      page rounding                                           ≤ 131 kB
      outside the ledger         reserve                       84.7 MB

  why      41,652,230 nodes × 32 bytes = 1.3 GB of state
           the edges (5.8 GB) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  16 · reads: transposing warmed ahead, pagerank warmed ahead"
        )
    );
}

/// § 4: a refusal before any work. Its sentence says what the plan needs on the threads
/// it would take, so that a smaller smallest budget does not read as a contradiction. A
/// refused plan shows no regime. When the one-thread budget and the budget for all the
/// threads round to the same, it offers one. `PageRank`'s refusal reads alike.
#[test]
fn a_refusal_says_the_threads_of_what_it_needs() {
    let p = plan_of(&ranking(), &orkut(), Some(400 * MB), Some(100 * MB));
    let r = p.refusal().unwrap();
    assert_eq!(r.message, "Not enough memory for this step.");
    assert_eq!(
        r.why,
        "ranking needs 172 MB on 16 threads: 98.5 MB for per-node state (3,072,441 nodes × \
         32 bytes), and 73.5 MB for buffers and the graph's indexes. The budget is 100 MB. \
         The edges stay on disk either way."
    );
    let text = p.shown(Surface::Python).to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[1..3],
        ["  fits     no — needs 172 MB, the budget is 100 MB", ""]
    );
    assert!(
        text.ends_with(
            "  Ways forward:\n    g.ranking(memory=\"200MB\")     the smallest budget that works"
        ),
        "{text}"
    );
    assert!(
        p.to_string().ends_with(
            "  Ways forward:\n    --memory 200MB           the smallest budget that works"
        )
    );
    let pagerank = plan("pagerank", &orkut(), Some(400 * MB), Some(100 * MB));
    let r = pagerank.refusal().unwrap();
    assert_eq!(r.message, "Not enough memory for this step.");
    assert_eq!(
        shape(&r.why),
        shape(
            "pagerank needs 172 MB on 16 threads: 98.9 MB for per-node state (3,072,441 nodes \
             × 32 bytes), and 73.5 MB for buffers and the graph's indexes. The budget is 100 \
             MB. The edges stay on disk either way."
        )
    );
    let ways: Vec<(String, &str)> = r
        .ways_forward
        .iter()
        .map(|w| (shape(&w.command), w.note.as_str()))
        .collect();
    assert_eq!(
        ways,
        [("--memory #MB".to_owned(), "the smallest budget that works")]
    );
}

/// § 4 and § 7: an entry whose tables are per thread has a budget for all the threads
/// well above the one-thread budget: the refusal offers both, as commands on the command
/// line and as calls in Python. Its state grows with the entries and the threads, so the
/// sentence names the two largest holders, with their counts. The error document keeps
/// its keys: the smallest budget is the one-thread figure, and each way has what it needs;
/// so it is for Leiden, whose sentence reads alike.
#[test]
fn a_refusal_offers_the_smallest_budget_and_the_one_for_all_threads() {
    let p = plan_of(&grouping(), &orkut(), None, Some(5 * GB));
    let r = p.refusal().unwrap();
    assert_eq!(
        r.why,
        "grouping needs 9.2 GB on 16 threads: 5.6 GB for the quotient graphs (234,370,166 × 24 \
         bytes), 3.2 GB for the group tables (16 × 200 MB) and 405 MB for the rest. The budget \
         is 5.0 GB. The edges stay on disk either way."
    );
    assert!(p.to_string().ends_with(
        "  Ways forward:
    --memory 6GB             the smallest budget that works (1 thread)
    --memory 10GB            the budget for all 16 threads"
    ));
    assert!(p.shown(Surface::Python).to_string().ends_with(
        "  Ways forward:
    g.grouping(memory=\"6GB\")      the smallest budget that works (1 thread)
    g.grouping(memory=\"10GB\")     the budget for all 16 threads"
    ));
    let communities = plan("communities", &orkut(), None, Some(6 * GB));
    assert_eq!(
        shape(&communities.refusal().unwrap().why),
        shape(
            "communities needs 10.1 GB on 16 threads: 5.7 GB for the quotient graphs, 3.5 GB \
             for the community tables (16 × 218 MB) and 892 MB for the rest. The budget is 6.0 \
             GB. The edges stay on disk either way."
        )
    );
    for (call, p) in [(grouping(), p), (call("communities"), communities)] {
        let r = p.refusal().unwrap();
        let s = r.shortfall.as_ref().unwrap();
        let name = format!("{} ", call.name());
        assert_eq!(
            s.needs,
            r.why
                .split_once(". The budget")
                .unwrap()
                .0
                .trim_start_matches(name.as_str())
        );
        let one = Force {
            threads: Some(NonZeroUsize::MIN),
            ..Force::default()
        };
        let request = Request {
            memory: Some((40 * GB, Origin::Argument)),
            force: one,
            ..Request::default()
        };
        let least = planner::plan(&call, &orkut(), &machine(None), &request)
            .unwrap()
            .peak_bytes();
        let doc: Value = serde_json::from_str(&r.to_json()).unwrap();
        assert_eq!(doc["smallest_budget_bytes"], least);
        assert_eq!(doc["needs_bytes"], p.peak_bytes());
        let needs: Vec<&Value> = doc["ways_forward"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| &w["needs_bytes"])
            .collect();
        assert_eq!(needs, [&Value::from(least), &Value::from(p.peak_bytes())]);
    }
}

/// A way forward never names a budget this machine does not have: with 8 GB in all, the
/// budget for all 16 threads (10 GB) is left out, and the one-thread budget stays; so it
/// is for Leiden.
#[test]
fn a_refusal_leaves_out_a_budget_the_machine_does_not_have() {
    let ways = |p: Plan| -> Vec<(String, String)> {
        p.refusal()
            .unwrap()
            .ways_forward
            .iter()
            .map(|w| (w.command.clone(), w.note.clone()))
            .collect()
    };
    let p = plan_of(&grouping(), &orkut(), Some(8 * GB), Some(5 * GB));
    assert_eq!(
        ways(p),
        [(
            "--memory 6GB".to_owned(),
            "the smallest budget that works (1 thread)".to_owned()
        )]
    );
    let communities = ways(plan("communities", &orkut(), Some(8 * GB), Some(6 * GB)));
    let shapes: Vec<(String, &str)> = communities
        .iter()
        .map(|(command, note)| (shape(command), note.as_str()))
        .collect();
    assert_eq!(
        shapes,
        [(
            "--memory #GB".to_owned(),
            "the smallest budget that works (1 thread)"
        )]
    );
}

/// A Python way forward is a call that runs as it is written: a flag set against its
/// default is spelled, also when it is set to false. `communities --fast` is
/// `deterministic=False`, which needs less than the repeatable mode, so the way names it.
#[test]
fn a_way_forward_in_python_is_a_call_that_runs() {
    let graph = file("random.eg", (20_000, 320_000, 60), 700_000, false);
    let fast =
        everygraph_engine::call("communities", [("deterministic", Arg::Bool(false))]).unwrap();
    let at = |memory| {
        let request = Request {
            memory: Some((memory, Origin::Argument)),
            ..Request::default()
        };
        planner::plan(&fast, &graph, &machine(None), &request).unwrap()
    };
    let refused = at(30 * MB);
    let ways = &refused.refusal().unwrap().ways_forward;
    assert!(!ways.is_empty());
    for w in ways {
        let (call, memory) = w.python.split_once("memory=\"").unwrap();
        assert_eq!(call, "g.communities(deterministic=False, ", "{w:?}");
        let p = at(typed_bytes(memory.trim_end_matches("\")")));
        assert!(p.refusal().is_none(), "{w:?}: {p}");
    }
}

/// The note on the figures of an experimental operation is there only where they are
/// upper bounds, as on Leiden (§ 7): not on triangles, whose figures hold an exact count
/// and a range (§ 5), nor on strong components, which hold pairs of no bound.
#[test]
fn only_figures_that_are_upper_bounds_say_so() {
    let strong = everygraph_engine::call("components", [("strong", Arg::Bool(true))]).unwrap();
    let request = Request::default();
    for p in [
        plan("triangles", &orkut(), None, None),
        planner::plan(&strong, &twitter(), &machine(None), &request).unwrap(),
    ] {
        let text = p.to_string();
        assert!(text.contains("\n  plan     "), "{text}");
        assert!(!text.contains("\n  note "), "{text}");
    }
}

/// § 6: after a run, the lines of what it measured, under the same plan.
#[test]
fn a_plan_after_a_run_shows_what_was_measured() {
    let facts = RunFacts {
        passes: Some(21),
        wall_ns: Some(1_200_000_000),
        ..RunFacts::default()
    };
    let p = plan("pagerank", &orkut(), None, None);
    let before = p.shown(Surface::Python).to_string();
    let after = p
        .with_measured(Some(facts))
        .shown(Surface::Python)
        .to_string();
    assert_eq!(
        after,
        format!("{before}\n  measured 21 passes\n  elapsed  1 s")
    );
}

/// § 7: an experimental operation whose entry declares each holder as an upper bound says
/// so with a note on its figures, and where its state grows with the entries or the
/// threads, the `why` line points to the holders. Leiden reads alike.
#[test]
fn an_experimental_operation_says_its_figures_are_upper_bounds() {
    let p = plan_of(&grouping(), &orkut(), None, None);
    assert_eq!(
        masked(&p.shown(Surface::Python).to_string()),
        "\
Plan for grouping() on com-orkut.eg
  fits     peak 9.2 GB of 39.9 GB budget (default)
  plan     in memory — the graph fits the memory budget
  note     experimental: these figures are upper bounds; a run holds far less

  1  keep per-node state              memory             9.1 GB
  2  find groups                      memory             6.9 MB   at most 24 passes
  3  write the result                 disk                    —

  stages
    opening                                                     122 MB
    grouping, at its peak                                       9.2 GB
      graph indexes                                            18.4 MB
      levels                     3,072,441 × 36 bytes         ≤ 111 MB
      quotient graphs            234,370,166 × 24 bytes       ≤ 5.6 GB
      group tables               16 × 200 MB                  ≤ 3.2 GB
      partial values                                               ≤ #
      read buffers               32 × 215 kB                  ≤ 6.9 MB
      page rounding                                           ≤ 200 MB
      outside the ledger         reserve                       69.2 MB

  why      9.1 GB of state, counted per holder above
           the edges (481 MB) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  16 · reads: grouping warmed ahead"
    );
    let communities = plan("communities", &orkut(), None, None);
    assert_eq!(
        shape(&communities.shown(Surface::Python).to_string()),
        shape(
        "\
Plan for communities() on com-orkut.eg — resolution 1, objective modularity, iterations 1, deterministic true, seed 0
  fits     peak 10.1 GB of 39.9 GB budget (default)
  plan     in memory — the graph fits the memory budget
  note     experimental: these figures are upper bounds; a run holds far less

  1  keep per-node state              memory            10.0 GB
  2  find communities                 memory             6.9 MB   at most 24 passes

  stages
    opening                                                     122 MB
    communities, at its peak                                   10.1 GB
      graph indexes                                            18.4 MB
      strengths                  3,072,441 × 8 bytes         ≤ 24.6 MB
      levels                     3,072,441 × 36 bytes         ≤ 111 MB
      quotient graphs                                         ≤ 5.7 GB
      level state                                             ≤ 388 MB
      community tables           16 × 218 MB                  ≤ 3.5 GB
      partial values                                         ≤ 53.1 MB
      read buffers               32 × 215 kB                  ≤ 6.9 MB
      page rounding                                           ≤ 219 MB
      outside the ledger         reserve                       70.9 MB

  why      10.0 GB of state, counted per holder above
               the edges (481 MB) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  16 · reads: communities warmed ahead"
        )
    );
}
