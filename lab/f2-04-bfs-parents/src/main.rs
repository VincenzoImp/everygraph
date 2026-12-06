// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Interleaved A/B of BFS with parents (#437), in one process, on a symmetric CSR
//! directory of the dataset registry (`offsets.u64`, `targets.u32`):
//!
//! - `found`: the product kernel, parents found during the traversal;
//! - `pass`: the kernel before #437, rebuilt from the product's public API: the
//!   traversal without parents, then the third pass over every reached node's list
//!   (`git show 2bff9311:crates/everygraph-kernels/src/traversal.rs`, verbatim);
//! - `hops`: the traversal without parents, the floor.
//!
//! ```text
//! f204 --graph DIR --sources FILE --threads T [--rounds R] [--arms found,pass,hops]
//! ```
//!
//! Per round and source the arms run in turn, the first arm rotating with the round.
//! Prints one JSON line per arm and round: the mean seconds per source, the lists and
//! entries the drivers handed to bodies (`Plan::work`), and the FNV-1a hash of every
//! source's parents in turn. Panics if `found` and `pass` give other parents on any
//! source.

#![allow(clippy::print_stdout, clippy::cast_precision_loss)]

use std::collections::HashMap;
use std::io::Read;
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Instant;

use everygraph_core::{Memory, NodeArray, par};
use everygraph_kernels::edge_map::{Plan, Raw, Settings, Source, one_segment_mut};
use everygraph_kernels::traversal::{Bfs, UNREACHED, bfs};

fn read_words<const W: usize, T>(path: &Path, from: fn([u8; W]) -> T) -> Vec<T> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|mut f| f.read_to_end(&mut bytes))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    bytes.as_chunks::<W>().0.iter().map(|&c| from(c)).collect()
}

fn fnv(h: u64, words: impl Iterator<Item = u32>) -> u64 {
    words.fold(h, |h, w| (h ^ u64::from(w)).wrapping_mul(0x0000_0100_0000_01B3))
}

/// The parents of the kernel before #437: its third pass, on the distances of a search
/// without parents.
fn third_pass<S: Source>(
    plan: &Plan<'_, '_, S>,
    depth: &mut [u32],
    memory: &Memory,
) -> NodeArray<u32> {
    let n = usize::try_from(plan.nodes()).unwrap();
    let mut parent = NodeArray::try_from_fn(memory, "bfs state", n, |_| UNREACHED).unwrap();
    let max_hops = u32::MAX - 1;
    let at = plan.per_node(AtomicU32::from_mut_slice(depth)).unwrap();
    let up = plan
        .per_node(AtomicU32::from_mut_slice(one_segment_mut(&mut parent).unwrap()))
        .unwrap();
    plan.scan(
        (),
        |u| at[u].load(Relaxed) < max_hops,
        |(): &mut (), (), _, row, _| {
            let d = at[row.node].load(Relaxed) + 1;
            for &v in row.list {
                if at[v].load(Relaxed) == d {
                    up[v].fetch_min(row.node.get(), Relaxed);
                }
            }
        },
    )
    .unwrap();
    parent
}

fn main() {
    let a: HashMap<String, String> = std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .chunks(2)
        .map(|kv| (kv[0].trim_start_matches("--").to_owned(), kv[1].clone()))
        .collect();
    let graph = Path::new(&a["graph"]);
    let threads = NonZeroUsize::new(a["threads"].parse().unwrap()).unwrap();
    let rounds: usize = a.get("rounds").map_or(3, |r| r.parse().unwrap());
    let sources: Vec<u32> = std::fs::read_to_string(&a["sources"])
        .unwrap()
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    let offsets = read_words(&graph.join("offsets.u64"), u64::from_le_bytes);
    let targets = read_words(&graph.join("targets.u32"), u32::from_le_bytes);
    let csr = Raw::new(&offsets, &targets).unwrap();
    let memory = Memory::unlimited();
    let name = graph.file_name().unwrap().to_string_lossy();
    let arms = ["found", "pass", "hops"];
    let run: Vec<usize> = a.get("arms").map_or(vec![0, 1, 2], |l| {
        l.split(',')
            .map(|x| arms.iter().position(|a| a == &x).expect("an arm"))
            .collect()
    });
    par::with_threads(threads, || {
        Plan::with(&csr, &memory, Settings::default(), |plan| {
            for round in 0..rounds {
                let mut secs = [0.0; 3];
                let mut entries = [0_u64; 3];
                let mut lists = [0_u64; 3];
                let mut hash = [0xCBF2_9CE4_8422_2325_u64; 3];
                let mut levels = 0_u64;
                for &s in &sources {
                    let mut parents: [Option<Vec<u32>>; 3] = [None, None, None];
                    for k in 0..run.len() {
                        let arm = run[(round + k) % run.len()];
                        let before = plan.work();
                        let t = Instant::now();
                        let p = Bfs {
                            parents: arm == 0,
                            ..Bfs::default()
                        };
                        let mut hops = bfs(&plan, Some(&plan), s, &p, &memory).unwrap();
                        let got = match arm {
                            0 => hops.parent.take(),
                            1 => Some(third_pass(
                                &plan,
                                one_segment_mut(&mut hops.distance).unwrap(),
                                &memory,
                            )),
                            _ => None,
                        };
                        secs[arm] += t.elapsed().as_secs_f64();
                        if k == 0 {
                            let deepest = hops.distance.iter().filter(|&&d| d != UNREACHED).max();
                            levels += u64::from(*deepest.unwrap()) + 1;
                        }
                        let after = plan.work();
                        entries[arm] += after.entries - before.entries;
                        lists[arm] += after.lists - before.lists;
                        let got: Option<Vec<u32>> = got.map(|p| p.iter().copied().collect());
                        if let Some(p) = &got {
                            hash[arm] = fnv(hash[arm], p.iter().copied());
                        }
                        parents[arm] = got;
                    }
                    if run.contains(&0) && run.contains(&1) {
                        assert!(parents[0] == parents[1], "source {s}: other parents");
                    }
                }
                for (k, arm) in arms.iter().enumerate() {
                    if !run.contains(&k) {
                        continue;
                    }
                    println!(
                        "{{\"graph\": \"{name}\", \"threads\": {threads}, \"round\": {round}, \
                         \"arm\": \"{arm}\", \"sources\": {}, \"seconds\": {}, \
                         \"lists\": {}, \"entries\": {}, \"levels\": {}, \"parents_hash\": \"{:016x}\"}}",
                        sources.len(),
                        secs[k] / sources.len() as f64,
                        lists[k] / sources.len() as u64,
                        entries[k] / sources.len() as u64,
                        levels / sources.len() as u64,
                        hash[k]
                    );
                }
            }
        })
    })
    .unwrap();
}
