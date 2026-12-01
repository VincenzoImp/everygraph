// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The counts that only kept results give (`hints`): the largest component and the
//! levels reach the planner's view of a graph, and its plan document, from the results
//! the file serves; they are unknown without one, and a result of another graph never
//! gives one.

#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::disallowed_methods,
    reason = "test code: small graphs"
)]

use std::num::NonZeroUsize;

use everygraph_core::{Memory, MemorySource};
use everygraph_engine::call;
use everygraph_engine::hints::{Hint, Hints};
use everygraph_engine::planner::{self, Graph, Machine, Origin, Request};
use everygraph_engine::run::{Call, Lanes, Table, key, run, store};
use everygraph_format::adjacency::{AdjacencyIndex, encode};
use everygraph_format::container::{Container, Kind, Provenance, Writer};
use everygraph_format::identity;
use everygraph_kernels::edge_map::{Plan, Raw, Settings};
use everygraph_kernels::operation::{Fact, Shape, Value as Arg};
use serde_json::Value;

type File = Container<MemorySource<Vec<u8>>>;

/// Symmetric lists of the undirected graph of `n` nodes and `edges`.
fn lists(n: u32, edges: &[(u32, u32)]) -> (Vec<u64>, Vec<u32>) {
    let mut adj = vec![Vec::new(); n as usize];
    for &(a, b) in edges {
        adj[a as usize].push(b);
        adj[b as usize].push(a);
    }
    let mut offsets = vec![0_u64];
    let mut targets = Vec::new();
    for mut l in adj {
        l.sort_unstable();
        l.dedup();
        targets.extend(l);
        offsets.push(targets.len() as u64);
    }
    (offsets, targets)
}

/// A road-like graph: a `w` × `h` grid, with every node of the last `cut` columns cut
/// off from the rest, so that it has several components.
fn grid(w: u32, h: u32, cut: u32) -> (u32, Vec<(u32, u32)>) {
    let id = |x: u32, y: u32| y * w + x;
    let mut edges = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if x + 1 < w && x + 1 != w - cut {
                edges.push((id(x, y), id(x + 1, y)));
            }
            if y + 1 < h && x < w - cut {
                edges.push((id(x, y), id(x, y + 1)));
            }
        }
    }
    (w * h, edges)
}

/// A forest of paths of the given lengths: a graph of another family, with no giant.
fn paths(lengths: &[u32]) -> (u32, Vec<(u32, u32)>) {
    let mut edges = Vec::new();
    let mut first = 0;
    for &len in lengths {
        edges.extend((first..first + len - 1).map(|v| (v, v + 1)));
        first += len;
    }
    (first, edges)
}

/// The nodes of the largest component, by union-find: an oracle independent of the
/// kernel.
fn largest_component(n: u32, edges: &[(u32, u32)]) -> u64 {
    let mut parent: Vec<u32> = (0..n).collect();
    fn root(p: &mut [u32], mut v: u32) -> u32 {
        while p[v as usize] != v {
            p[v as usize] = p[p[v as usize] as usize];
            v = p[v as usize];
        }
        v
    }
    for &(a, b) in edges {
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        parent[ra as usize] = rb;
    }
    let mut size = vec![0_u64; n as usize];
    for v in 0..n {
        size[root(&mut parent, v) as usize] += 1;
    }
    size.into_iter().max().unwrap_or(0)
}

/// A writer of a graph file holding the undirected graph `lists`, sealed as a build
/// seals it.
fn graph_file(w: &mut Writer<MemorySource<Vec<u8>>>, (offsets, targets): &(Vec<u64>, Vec<u32>)) {
    let e = encode(offsets, targets).unwrap();
    for name in ["adjacency.out.index", "adjacency.out.data", "p"] {
        if w.get(name).is_some() {
            w.remove(name).unwrap();
        }
    }
    w.add_section("adjacency.out.index", Kind::ADJACENCY_INDEX, &e.index, None)
        .unwrap();
    w.add_section("adjacency.out.data", Kind::ADJACENCY_DATA, &e.data, None)
        .unwrap();
    let mut record = Provenance::default();
    record.parameters.insert("directed".into(), "false".into());
    identity::seal(w, "p", record, false, &Memory::unlimited()).unwrap();
}

/// The result of `op` on `lists`.
fn computed(op: &Call, (offsets, targets): &(Vec<u64>, Vec<u32>)) -> Table {
    let csr = Raw::new(offsets, targets).unwrap();
    let memory = Memory::unlimited();
    let output = Plan::with(&csr, &memory, Settings::default(), |plan| {
        run(op, &Lanes::out(&plan, false), &memory)
    })
    .unwrap();
    let shape = Shape {
        directed: false,
        in_lists: false,
    };
    Table::new(op.result(shape), output, (offsets.len() - 1) as u32).unwrap()
}

/// A count fact of `table`.
fn fact(table: &Table, name: &str) -> u64 {
    match table.fact(name) {
        Some(Fact::Count(n)) => n,
        other => panic!("{name}: {other:?}"),
    }
}

/// A file of `lists` that keeps the results of `ops`, with each result.
fn kept(lists: &(Vec<u64>, Vec<u32>), ops: &[Call]) -> (File, Vec<Table>) {
    let mut w = Writer::create(MemorySource::new(Vec::new())).unwrap();
    graph_file(&mut w, lists);
    let graph = w.graph_identity().unwrap();
    let memory = Memory::unlimited();
    let tables: Vec<Table> = ops
        .iter()
        .map(|op| {
            let table = computed(op, lists);
            store(
                &mut w,
                op,
                (graph, false),
                &Provenance::default(),
                &table,
                &memory,
            )
            .unwrap();
            table
        })
        .collect();
    w.commit().unwrap();
    (Container::open(w.into_sink()).unwrap(), tables)
}

fn name(file: &File, op: &Call) -> String {
    key(op, file.graph_identity().unwrap(), false)
        .unwrap()
        .section_name()
        .unwrap()
}

/// The plan document of an operation on the graph `lists`, whose view has `hints`.
fn document((offsets, targets): &(Vec<u64>, Vec<u32>), hints: Hints) -> Value {
    let index = AdjacencyIndex::parse(&encode(offsets, targets).unwrap().index).unwrap();
    let graph = Graph {
        hints,
        ..Graph::of(&index, Some("g.eg".into()), 0, index.entries() / 2)
    };
    let machine = Machine {
        cores: NonZeroUsize::new(4).unwrap(),
        hardware_threads: NonZeroUsize::new(4).unwrap(),
        memory: None,
        storage: None,
    };
    let request = Request {
        memory: Some((1 << 30, Origin::Argument)),
        ..Request::default()
    };
    let plan = planner::plan(&call("pagerank", []).unwrap(), &graph, &machine, &request).unwrap();
    serde_json::from_str::<Value>(&plan.to_json()).unwrap()["graph"]["hints"].clone()
}

#[test]
fn without_kept_results_both_counts_are_unknown() {
    let (n, edges) = grid(12, 9, 3);
    let road = lists(n, &edges);
    // A result the hints do not read: degrees.
    for ops in [vec![], vec![call("degrees", []).unwrap()]] {
        let (file, _) = kept(&road, &ops);
        let hints = Hints::of(&file).unwrap();
        assert_eq!(hints, Hints::default());
        let shown = document(&road, hints);
        assert_eq!(shown["largest_component"], Value::Null);
        assert_eq!(shown["levels"], Value::Null);
    }
}

#[test]
fn kept_results_give_the_counts_and_name_their_source() {
    let (gn, ge) = grid(12, 9, 3);
    let (pn, pe) = paths(&[1, 5, 17, 2, 9]);
    for (n, edges) in [(gn, ge), (pn, pe)] {
        let g = lists(n, &edges);
        let (components, kcore) = (call("components", []).unwrap(), call("kcore", []).unwrap());
        let (file, tables) = kept(&g, &[components.clone(), kcore.clone()]);
        let hints = Hints::of(&file).unwrap();
        let largest = largest_component(n, &edges);
        assert_eq!(fact(&tables[0], "largest"), largest);
        assert_eq!(
            hints.largest_component,
            Some(Hint {
                value: largest,
                from: name(&file, &components)
            })
        );
        let subrounds = fact(&tables[1], "subrounds");
        assert!(subrounds > 0);
        assert_eq!(
            hints.levels,
            Some(Hint {
                value: subrounds,
                from: name(&file, &kcore)
            })
        );
        let shown = document(&g, hints);
        assert_eq!(shown["largest_component"]["nodes"], largest);
        let share = shown["largest_component"]["share"].as_f64().unwrap();
        assert!((share - largest as f64 / f64::from(n)).abs() < 1e-12);
        assert_eq!(shown["largest_component"]["from"], name(&file, &components));
        assert_eq!(shown["levels"]["value"], subrounds);
        assert_eq!(shown["levels"]["from"], name(&file, &kcore));
    }
}

/// A BFS gives its hops and one; of two levels, the larger one is kept; strong
/// components give no largest component.
#[test]
fn the_most_levels_seen_are_kept() {
    let (n, edges) = paths(&[40, 3]);
    let g = lists(n, &edges);
    let bfs = call("bfs", [("source", Arg::Node(0))]).unwrap();
    let kcore = call("kcore", []).unwrap();
    let (file, tables) = kept(&g, &[bfs.clone(), kcore.clone()]);
    assert_eq!(fact(&tables[0], "hops"), 39);
    let subrounds = fact(&tables[1], "subrounds");
    let (value, from) = if 40 >= subrounds {
        (40, &bfs)
    } else {
        (subrounds, &kcore)
    };
    assert_eq!(
        Hints::of(&file).unwrap(),
        Hints {
            largest_component: None,
            levels: Some(Hint {
                value,
                from: name(&file, from)
            }),
        }
    );
}

/// A file whose graph was replaced keeps the results of the old graph: they give no
/// count, where the file of the old graph gave them.
#[test]
fn a_result_of_another_graph_is_never_used() {
    let (n, edges) = grid(8, 8, 2);
    let old = lists(n, &edges);
    let ops = [call("components", []).unwrap(), call("kcore", []).unwrap()];
    let (file, _) = kept(&old, &ops);
    assert!(Hints::of(&file).unwrap().largest_component.is_some());

    let (m, more) = grid(8, 8, 0);
    let mut w = Writer::update(file.source().clone()).unwrap();
    graph_file(&mut w, &lists(m, &more));
    w.commit().unwrap();
    let replaced = Container::open(w.into_sink()).unwrap();
    assert_ne!(
        replaced.graph_identity().unwrap(),
        file.graph_identity().unwrap()
    );
    let listed = replaced.results().unwrap();
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().all(|r| !r.of_this_graph));
    assert_eq!(Hints::of(&replaced).unwrap(), Hints::default());
}
