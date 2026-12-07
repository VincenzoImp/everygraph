// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `everygraph-bench export` against an oracle: the raw CSR of each graph's lists,
//! computed from its edge list alone, on graphs of several families, directed and not,
//! with self-loops and with nodes whose only edge is a self-loop.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use everygraph_bench::export::{FORMAT, Lists, NAMED, export};
use everygraph_ingest::build::{Duplicates, GraphOptions, SelfLoops};

use crate::support;

fn scratch(tag: &str) -> PathBuf {
    let p =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("export-{tag}-{}", std::process::id()));
    let _ignored = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("scratch");
    p
}

/// The raw CSR the export must write: dense ids in increasing key order (the order of a
/// graph file's integer keys), the chosen lists without self-loops, and the ids of
/// nodes left without an entry dropped when asked.
fn oracle(
    edges: &[(u32, u32)],
    directed: bool,
    lists: Lists,
    drop_isolated: bool,
) -> (Vec<u64>, Vec<u32>) {
    let keys: BTreeSet<u32> = edges.iter().flat_map(|&(u, v)| [u, v]).collect();
    let mut adj: BTreeMap<u32, BTreeSet<u32>> =
        keys.iter().map(|&k| (k, BTreeSet::new())).collect();
    for &(u, v) in edges.iter().filter(|(u, v)| u != v) {
        let (out, inn) = (
            !directed || lists != Lists::In,
            !directed || lists != Lists::Out,
        );
        if out {
            adj.get_mut(&u).expect("a key").insert(v);
        }
        if inn {
            adj.get_mut(&v).expect("a key").insert(u);
        }
    }
    let kept: Vec<u32> = keys
        .iter()
        .copied()
        .filter(|k| !drop_isolated || !adj[k].is_empty())
        .collect();
    let id = |k: u32| u32::try_from(kept.binary_search(&k).expect("kept")).expect("small");
    let (mut offsets, mut targets) = (vec![0_u64], Vec::new());
    for k in &kept {
        targets.extend(adj[k].iter().map(|&t| id(t)));
        offsets.push(targets.len() as u64);
    }
    (offsets, targets)
}

fn read<const W: usize, T>(path: &Path, from: fn([u8; W]) -> T) -> Vec<T> {
    std::fs::read(path)
        .expect("read")
        .chunks_exact(W)
        .map(|c| from(c.try_into().expect("W bytes")))
        .collect()
}

/// Edge lists of several families, with self-loops, repeats and two nodes (9001, 9002)
/// whose only edges are self-loops.
fn families() -> Vec<(&'static str, Vec<(u32, u32)>)> {
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = |n: u32| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        u32::try_from(x % u64::from(n)).expect("below n")
    };
    let loops = [(9001, 9001), (9002, 9002)];
    let random: Vec<(u32, u32)> = (0..5000).map(|_| (next(700) * 3, next(700) * 3)).collect();
    let skewed: Vec<(u32, u32)> = (0..5000)
        .map(|_| {
            let hub = next(2000) + 1;
            (next(hub), next(2000))
        })
        .collect();
    let path: Vec<(u32, u32)> = (0..2000).map(|i| (i + 1, i)).collect();
    let star: Vec<(u32, u32)> = (1..2000).map(|i| (i, 0)).collect();
    [
        ("random", random),
        ("skewed", skewed),
        ("path", path),
        ("star", star),
    ]
    .into_iter()
    .map(|(name, mut e)| {
        e.extend(loops);
        (name, e)
    })
    .collect()
}

#[test]
fn an_export_is_the_raw_csr_of_the_chosen_lists() {
    let dir = scratch("oracle");
    for (name, edges) in families() {
        for directed in [false, true] {
            let options = GraphOptions {
                directed,
                self_loops: SelfLoops::Keep,
                duplicates: Duplicates::Collapse,
            };
            let tag = format!("{name}-{directed}");
            let graph = support::graph_file(&dir, &tag, &edges, options);
            for lists in [Lists::Out, Lists::In, Lists::Both] {
                for drop_isolated in [false, true] {
                    let out = dir.join(format!("{tag}-{lists:?}-{drop_isolated}"));
                    let made = export(&graph, lists, drop_isolated, &out);
                    if !directed && lists == Lists::In {
                        assert!(made.expect_err("no in-lists").contains("no in-lists"));
                        continue;
                    }
                    if directed && lists != Lists::Both && drop_isolated {
                        assert!(
                            made.expect_err("not symmetric")
                                .contains("symmetric lists only")
                        );
                        continue;
                    }
                    let meta = made.expect("export");
                    let (offsets, targets) = oracle(&edges, directed, lists, drop_isolated);
                    let case = format!("{tag} {lists:?} drop_isolated={drop_isolated}");
                    assert_eq!(
                        read(&out.join("offsets.u64"), u64::from_le_bytes),
                        offsets,
                        "{case}"
                    );
                    assert_eq!(
                        read(&out.join("targets.u32"), u32::from_le_bytes),
                        targets,
                        "{case}"
                    );
                    assert_eq!(meta["format"], FORMAT);
                    assert_eq!(meta["n"], offsets.len() as u64 - 1, "{case}");
                    assert_eq!(meta["entries"], targets.len() as u64, "{case}");
                    assert_eq!(
                        meta["symmetric"],
                        !directed || lists == Lists::Both,
                        "{case}"
                    );
                    assert_eq!(
                        meta["isolated_dropped"],
                        if drop_isolated { 2 } else { 0 },
                        "{case}"
                    );
                    let looped: BTreeSet<u32> =
                        edges.iter().filter(|(u, v)| u == v).map(|e| e.0).collect();
                    assert_eq!(meta["self_loops_dropped"], looped.len(), "{case}");
                    assert!(!out.with_extension("part").exists(), "{case}");
                }
            }
        }
    }
}

#[test]
fn an_export_of_the_same_graph_is_kept_and_another_graph_replaces_it() {
    let dir = scratch("kept");
    let options = GraphOptions {
        directed: false,
        self_loops: SelfLoops::Drop,
        duplicates: Duplicates::Collapse,
    };
    let a = support::graph_file(&dir, "a", &[(0, 1), (1, 2)], options);
    let b = support::graph_file(&dir, "b", &[(0, 1), (1, 2), (2, 0)], options);
    let out = dir.join("x");
    let first = export(&a, Lists::Out, false, &out).expect("export");
    std::fs::write(out.join("targets.u32"), b"kept").expect("mark");
    assert_eq!(export(&a, Lists::Out, false, &out).expect("again"), first);
    assert_eq!(
        std::fs::read(out.join("targets.u32")).expect("read"),
        b"kept"
    );
    let other = export(&b, Lists::Out, false, &out).expect("other graph");
    assert_ne!(other["adjacency_sha256"], first["adjacency_sha256"]);
    assert_eq!(other["entries"], 6);
    assert_eq!(
        std::fs::metadata(out.join("targets.u32"))
            .expect("stat")
            .len(),
        24
    );
}

#[test]
fn every_named_export_reads_a_registry_dataset_and_names_are_unique() {
    let registry = everygraph_bench::datasets::Registry::embedded().expect("registry");
    let mut names = BTreeSet::new();
    for e in NAMED {
        assert!(names.insert(e.name), "{} twice", e.name);
        let ds = registry
            .get(e.dataset)
            .unwrap_or_else(|| panic!("{} is not registered", e.dataset));
        assert!(
            ds.directed || e.lists == Lists::Out,
            "{}: an undirected graph has out-lists only",
            e.name
        );
    }
}
