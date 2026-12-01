// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The validation matrix: the slow drive's rate limiter, the cell on graphs of several
//! families at every budget, regime, thread count and read mode, the report's guarantee
//! checks against rows that break each one, and `bench/matrix.toml` against the
//! registry.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use everygraph_bench::datasets::Registry;
use everygraph_bench::matrix::cell::{self, Cell, Forced, Op, Read};
use everygraph_bench::matrix::report::{guarantees, regrets, steps};
use everygraph_bench::matrix::throttle::Throttle;
use everygraph_core::{Budget, ByteSource, Memory, MemorySource};
use everygraph_format::container::Provenance;
use everygraph_ingest::build::{self, BuildOptions, Duplicates, GraphOptions, SelfLoops, Silent};
use everygraph_ingest::ids::MemoryScratch;
use everygraph_ingest::text::{TextOptions, TextReader};
use serde_json::{Value, json};

fn scratch(tag: &str) -> PathBuf {
    let p =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("matrix-{tag}-{}", std::process::id()));
    let _ignored = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("scratch");
    p
}

/// Bytes read in reads of one size from several threads, each on its own range.
fn read_all<S: ByteSource + Sync>(source: &S, chunk: usize, threads: usize) -> Vec<u8> {
    let len = usize::try_from(source.len()).expect("small");
    let mut out = vec![0_u8; len];
    let parts: Vec<&mut [u8]> = out.chunks_mut(len.div_ceil(threads)).collect();
    std::thread::scope(|s| {
        for (i, part) in parts.into_iter().enumerate() {
            let start = (i * len.div_ceil(threads)) as u64;
            s.spawn(move || {
                for (j, c) in part.chunks_mut(chunk).enumerate() {
                    source.read_at(start + (j * chunk) as u64, c).expect("read");
                }
            });
        }
    });
    out
}

#[test]
fn the_rate_limiter_reads_every_byte_once_at_the_rate_it_is_given() {
    let bytes: Vec<u8> = (0..4_u32 << 20).map(|i| (i % 251) as u8).collect();
    let total = bytes.len() as u64;
    let chunk = 64 << 10;
    let rate = 16_u64 << 20;
    let slow = Throttle::new(MemorySource::new(&bytes[..]), Some(rate));
    let started = Instant::now();
    assert_eq!(read_all(&slow, chunk, 4), bytes);
    let wall = started.elapsed().as_secs_f64();
    let t = slow.traffic();
    assert_eq!(t.bytes, total);
    assert_eq!(t.reads, total / chunk as u64);
    // Every read waits for its share, so the span is at least total / rate; the last
    // read may finish one read's time early, which bounds the error above.
    let measured = t.rate().expect("reads");
    let limit = rate as f64;
    let error = chunk as f64 / total as f64;
    assert!(
        measured <= limit * (1.0 + error),
        "{measured} above {limit}"
    );
    assert!(measured >= limit * 0.9, "{measured} far below {limit}");
    assert!(wall >= (total - chunk as u64) as f64 / limit);

    let fast = Throttle::new(MemorySource::new(&bytes[..]), None);
    assert_eq!(read_all(&fast, chunk, 4), bytes);
    assert_eq!(fast.traffic().bytes, total);
    assert!(fast.as_slice().is_none(), "a slice would bypass the drive");
}

/// A graph file of `edges`, built as `everygraph ingest` builds one.
fn graph_file(dir: &Path, name: &str, edges: &[(u32, u32)], directed: bool) -> PathBuf {
    let text: String = edges.iter().map(|(u, v)| format!("{u}\t{v}\n")).collect();
    let memory = Memory::from(Arc::new(Budget::new(1 << 30)));
    let reader = TextReader::open(
        MemorySource::new(text.into_bytes()),
        &TextOptions::default(),
    )
    .expect("text");
    let options = BuildOptions::new(
        GraphOptions {
            directed,
            self_loops: SelfLoops::Drop,
            duplicates: Duplicates::Collapse,
        },
        NonZeroUsize::new(2).expect("2"),
    );
    let built = build::build(
        &reader,
        &options,
        &memory,
        &MemoryScratch,
        MemorySource::new(Vec::new()),
        &Silent,
    )
    .expect("build");
    let (sink, _) = built.commit(Provenance::default()).expect("commit");
    let path = dir.join(format!("{name}.eg"));
    std::fs::write(&path, sink.into_inner()).expect("write");
    path
}

/// Graphs of several families, a few thousand edges each.
fn families(dir: &Path) -> Vec<PathBuf> {
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = |n: u32| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        u32::try_from(x % u64::from(n)).expect("below n")
    };
    let random: Vec<(u32, u32)> = (0..6000).map(|_| (next(2000), next(2000))).collect();
    let skewed: Vec<(u32, u32)> = (0..6000)
        .map(|_| {
            let hub = next(2000) + 1;
            (next(hub), next(2000))
        })
        .collect();
    let path: Vec<(u32, u32)> = (0..3000).map(|i| (i, i + 1)).collect();
    let star: Vec<(u32, u32)> = (1..3000).map(|i| (0, i)).collect();
    let pieces: Vec<(u32, u32)> = (0..3000)
        .filter(|i| i % 5 != 4)
        .map(|i| (i, i + 1))
        .collect();
    vec![
        graph_file(dir, "random", &random, false),
        graph_file(dir, "skewed-directed", &skewed, true),
        graph_file(dir, "path", &path, false),
        graph_file(dir, "star", &star, false),
        graph_file(dir, "pieces", &pieces, false),
    ]
}

fn run(
    graph: &Path,
    op: Op,
    memory: u64,
    threads: Option<usize>,
    regime: Option<Forced>,
    read: Read,
) -> Value {
    cell::run(&Cell {
        graph: graph.to_path_buf(),
        op,
        memory: Some(memory),
        threads: threads.and_then(NonZeroUsize::new),
        regime,
        read,
        read_rate: None,
        repetitions: 2,
    })
    .expect("cell")
}

#[test]
fn a_cell_gives_one_result_at_every_budget_regime_thread_count_and_read_mode() {
    let dir = scratch("cells");
    for graph in families(&dir) {
        let mut seen = BTreeMap::new();
        for op in [Op::Pagerank, Op::Wcc, Op::Kcore] {
            let sweep = cell::sweep(&graph, op, None).expect("sweep");
            assert_eq!(sweep["violations"], json!([]), "{sweep}");
            let smallest = sweep["smallest_bytes"].as_u64().expect("a smallest budget");
            let need = sweep["in_memory_bytes"]
                .as_u64()
                .expect("an in-memory need");
            let below = run(&graph, op, smallest - 1, None, None, Read::Buffered);
            assert_eq!(below["status"], "refused", "{below}");
            assert_eq!(below["refusal"]["smallest_budget_bytes"], smallest);
            let mut hashes = BTreeSet::new();
            let mut regimes = BTreeSet::new();
            for budget in [smallest, (smallest + need) / 2, need, 2 * need] {
                for regime in [
                    None,
                    Some(Forced::InMemory),
                    Some(Forced::Mapped),
                    Some(Forced::Streamed),
                ] {
                    for threads in [None, Some(1), Some(3)] {
                        for read in [Read::Buffered, Read::Direct, Read::Map] {
                            let r = run(&graph, op, budget, threads, regime, read);
                            if r["status"] != "ok" {
                                assert!(
                                    regime.is_some(),
                                    "the chosen plan at {budget} did not run: {r}"
                                );
                                assert!(
                                    ["refused", "unsupported"]
                                        .contains(&r["status"].as_str().unwrap_or("")),
                                    "{r}"
                                );
                                continue;
                            }
                            let ran = r["regime"].as_str().expect("regime").to_owned();
                            if let Some(f) = regime {
                                assert_eq!(
                                    json!(ran),
                                    json!(
                                        format!("{f:?}")
                                            .replace("InMemory", "in_memory")
                                            .to_lowercase()
                                    )
                                );
                            }
                            if ran == "streamed" && read != Read::Map {
                                assert!(r["read"]["bytes"].as_u64() > Some(0), "{r}");
                            }
                            assert!(
                                r["ledger_peak_bytes"].as_u64() <= r["budget_bytes"].as_u64(),
                                "{r}"
                            );
                            regimes.insert(ran);
                            hashes.insert(r["hash"].as_str().expect("hash").to_owned());
                        }
                    }
                }
            }
            assert_eq!(hashes.len(), 1, "{} {op:?}: {hashes:?}", graph.display());
            // A stream reads the out-lists only: on a directed graph, an operation that
            // reads the in-lists too runs held or mapped.
            let undirected = below["directed"] == false;
            assert!(
                regimes.len() == 3 || (!undirected && regimes.len() == 2),
                "{} {op:?} ran {regimes:?}",
                graph.display()
            );
            seen.insert(format!("{op:?}"), hashes.into_iter().next());
        }
        let distinct: BTreeSet<_> = seen.values().collect();
        assert_eq!(
            distinct.len(),
            seen.len(),
            "two operations hash alike: {seen:?}"
        );
    }
}

/// Rows in which every guarantee holds: a refusal and its smallest budget, the chosen
/// plan and a forced one at two budgets, and a sweep.
fn good_rows() -> Vec<Value> {
    let machine = json!({"id": "m1"});
    let row = |role: &str, budget: u64, status: &str, hash: &str, s: f64, regime: &str| {
        json!({
            "kind": "cell", "role": role, "round": 1, "machine": machine,
            "matrix": {"shape": "host", "graph": "g", "op": "pagerank", "threads": "default",
                       "read": "buffered", "budget": budget.to_string(), "budget_bound": true},
            "cell": {"status": status, "hash": hash, "seconds_all": [s, s], "budget_bytes": budget,
                     "regime": regime, "refusal": {"smallest_budget_bytes": 100},
                     "asked": {"memory_bytes": budget, "regime": if role == "chosen" { Value::Null } else { json!(regime) }}},
            "process": {"peak_kind": "peak resident", "peak_bytes": budget, "exit_code": 0},
        })
    };
    vec![
        row("chosen", 99, "refused", "", 0.0, "mapped"),
        row("chosen", 100, "ok", "h", 2.0, "mapped"),
        row("forced:in_memory", 100, "refused", "", 0.0, "in_memory"),
        row("chosen", 200, "ok", "h", 1.5, "streamed"),
        row("forced:mapped", 200, "ok", "h", 1.0, "mapped"),
        json!({"kind": "sweep", "machine": machine, "matrix": {"graph": "g", "op": "pagerank"},
               "sweep": {"violations": [], "findings": []}}),
    ]
}

#[test]
fn the_report_names_each_broken_guarantee_and_only_it() {
    assert_eq!(guarantees(&good_rows()), vec![]);
    let broken = |change: &dyn Fn(&mut Vec<Value>)| {
        let mut rows = good_rows();
        change(&mut rows);
        guarantees(&rows)
            .into_iter()
            .map(|b| b.guarantee)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        broken(&|r| r[3]["process"]["oom_kills"] = json!(1)),
        ["no OOM"]
    );
    assert_eq!(
        broken(&|r| r[4]["cell"]["hash"] = json!("other")),
        ["the same bits"]
    );
    assert_eq!(
        broken(&|r| {
            r.remove(1);
        }),
        ["a refusal's smallest budget runs"]
    );
    assert_eq!(
        broken(&|r| r[1]["process"]["oom"] = json!(true)),
        ["a refusal's smallest budget runs", "no OOM"]
    );
    assert_eq!(
        broken(&|r| r[3]["process"]["peak_bytes"] = json!(201)),
        ["the process within its budget"]
    );
    assert_eq!(
        broken(&|r| r[3]["matrix"]["budget_bound"] = json!(false)),
        Vec::<&str>::new()
    );
    assert_eq!(
        broken(&|r| r[4]["process"]["exit_code"] = json!(1)),
        ["runs or refuses"]
    );
    assert_eq!(
        broken(&|r| r[5]["sweep"]["violations"] = json!([{"what": "x", "from": 1, "to": 2}])),
        ["estimates monotone in the budget"]
    );
}

#[test]
fn regret_is_the_chosen_plan_over_the_best_and_a_step_the_largest_jump() {
    let rows = good_rows();
    let regret = regrets(&rows);
    assert_eq!(regret.len(), 1, "only the cell at 200 timed a forced plan");
    assert_eq!(regret[0].best, "forced:mapped");
    assert_eq!(regret[0].chosen, "streamed");
    assert!((regret[0].ratio - 1.5).abs() < 1e-12);
    let step = steps(&rows);
    assert_eq!(step.len(), 1);
    assert_eq!((step[0].below.0, step[0].above.0), (100, 200));
    assert!((step[0].ratio - 0.75).abs() < 1e-12);
}

#[test]
fn the_subsets_name_registered_graphs_and_calibration_is_disjoint_from_validation() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bench/matrix.toml");
    let matrix: toml::Value =
        toml::from_str(&std::fs::read_to_string(path).expect("matrix.toml")).expect("TOML");
    let registry = Registry::embedded().expect("registry");
    let shapes: BTreeSet<&str> = matrix["shape"]
        .as_array()
        .expect("shapes")
        .iter()
        .map(|s| s["name"].as_str().expect("name"))
        .collect();
    let mut graphs = BTreeMap::new();
    for s in matrix["subset"].as_array().expect("subsets") {
        let name = s["name"].as_str().expect("name");
        let names: BTreeSet<&str> = s["graphs"]
            .as_array()
            .expect("graphs")
            .iter()
            .map(|g| g.as_str().expect("graph"))
            .collect();
        if s.get("unavailable").is_none() {
            for g in &names {
                assert!(
                    registry.get(g).is_some(),
                    "{name}: {g} is not in the registry"
                );
            }
        }
        for sh in s["shapes"].as_array().expect("shapes") {
            assert!(
                shapes.contains(sh.as_str().expect("shape")),
                "{name}: no shape {sh}"
            );
        }
        for op in s["ops"].as_array().expect("ops") {
            assert!(["pagerank", "wcc", "kcore", "degrees"].contains(&op.as_str().expect("op")));
        }
        graphs.insert(name, names);
    }
    assert!(graphs["calibration"].is_disjoint(&graphs["validation"]));
    let families = |set: &BTreeSet<&str>| -> BTreeSet<String> {
        set.iter()
            .filter_map(|g| registry.get(g))
            .map(|d| d.family.as_str().to_owned())
            .collect()
    };
    assert!(
        families(&graphs["runner"]).len() >= 8,
        "{:?}",
        families(&graphs["runner"])
    );
}
