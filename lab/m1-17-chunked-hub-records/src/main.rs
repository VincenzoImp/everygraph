// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `ch`: the counts of experiment #174 (m1-17). Runs one product kernel on a compressed
//! adjacency, with the kernels' feature `frontier-counters` and a counting wrapper of
//! the compressed source, and prints one JSON line.
//!
//! ```text
//! ch encode --csr DIR --out STORE          # glab-csr-v0 directory -> adjacency.{index,data}
//! ch run --kernel K (--store STORE | --eg FILE) --threads T --graph NAME
//!     K: bfs-hub | bfs-rand | wcc | kcore | pr
//! ch ab (--store STORE | --eg FILE) --graph NAME --arms A,B,.. --kernels K,.. --threads T,..
//!     --rounds R      # timed, interleaved; arms: base | chunked-C | resident-T (`arms.rs`)
//!     K also: hop3 (BFS to 3 hops from a fixed node), forward (the forward lists of
//!     triangle counting, counted), common (common neighbours of 32 hubs and 256 nodes),
//!     hubs (the 64 largest lists read one after the other)
//! ```
//!
//! The wrapper sees every list, prefix or part that the source hands out. It joins the
//! pieces of one list that one task reads in a row (a prefix, then its parts) into a
//! **chain**: work that one task must do in order, because each part needs the entry
//! before it. Per task (one use of a reader slot) it keeps the entries, the longest
//! chain and, for each chunk size C, the entries of chains beyond their first C (what
//! chunked records could hand to other tasks). Tasks are put into the kernel's steps by
//! the entries handed out so far, which the product counters record at each step.

#![allow(
    unsafe_code,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]
#![cfg_attr(not(feature = "counters"), allow(dead_code, unused_imports))]

mod arms;

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use everygraph_core::{ByteSource, Memory, NodeId, par};
use everygraph_format::adjacency::{Adjacency, AdjacencyIndex, encode};
use everygraph_format::container::Container;
use everygraph_io::MmapSource;
use everygraph_kernels::components::{WccOptions, wcc};
#[cfg(feature = "counters")]
use everygraph_kernels::edge_map::counters;
use everygraph_kernels::edge_map::{Compressed, DecodeReader, Error, Plan, Settings, Source};
use everygraph_kernels::kcore::kcore;
use everygraph_kernels::pagerank::{self, PageRank};
use everygraph_kernels::traversal::{Bfs, bfs};

/// Chunk sizes of the issue.
const CS: [u64; 3] = [256, 1024, 4096];
/// Chain-length buckets: bucket b holds chains of length in [2^(b−1), 2^b); lists hold
/// fewer than 2^31 entries here.
const BUCKETS: usize = 32;

#[derive(Clone, Copy, Default)]
struct Task {
    entries: u64,
    chains: u64,
    max_chain: u64,
    /// Σ max(0, chain − C) per C.
    excess: [u64; 3],
    /// Σ chain over chains > C, per C.
    long: [u64; 3],
}

#[derive(Default)]
struct Local {
    task: Task,
    chain: Option<(u32, u64)>,
    hist_entries: [u64; BUCKETS],
    hist_chains: [u64; BUCKETS],
}

impl Local {
    fn close(&mut self) {
        if let Some((_, n)) = self.chain.take() {
            let t = &mut self.task;
            t.entries += n;
            t.chains += 1;
            t.max_chain = t.max_chain.max(n);
            for (i, c) in CS.iter().enumerate() {
                if n > *c {
                    t.excess[i] += n - c;
                    t.long[i] += n;
                }
            }
            let b = (64 - n.leading_zeros()) as usize;
            self.hist_entries[b] += n;
            self.hist_chains[b] += 1;
        }
    }
}

thread_local! {
    static LOCAL: RefCell<Local> = RefCell::new(Local::default());
}

static HANDED: AtomicU64 = AtomicU64::new(0);
static RECORDS: Mutex<Vec<(u64, Task)>> = Mutex::new(Vec::new());
static HIST: Mutex<([u64; BUCKETS], [u64; BUCKETS])> = Mutex::new(([0; BUCKETS], [0; BUCKETS]));

fn see(v: u32, len: usize, part: bool) {
    LOCAL.with(|l| {
        let mut l = l.borrow_mut();
        match l.chain {
            Some((u, n)) if part && u == v => l.chain = Some((u, n + len as u64)),
            _ => {
                l.close();
                l.chain = Some((v, len as u64));
            }
        }
    });
}

fn flush() {
    LOCAL.with(|l| {
        let mut l = l.borrow_mut();
        l.close();
        if l.task.chains == 0 {
            return;
        }
        let t = std::mem::take(&mut l.task);
        let snap = HANDED.fetch_add(t.entries, Relaxed) + t.entries;
        RECORDS.lock().unwrap().push((snap, t));
        let mut h = HIST.lock().unwrap();
        for b in 0..BUCKETS {
            h.0[b] += l.hist_entries[b];
            h.1[b] += l.hist_chains[b];
        }
        l.hist_entries = [0; BUCKETS];
        l.hist_chains = [0; BUCKETS];
    });
}

/// The compressed source, counted.
struct Count<'a>(Compressed<'a>);

// SAFETY: every list handed out is one the wrapped source handed out, unchanged.
unsafe impl Source for Count<'_> {
    type Reader = DecodeReader;

    fn nodes(&self) -> u32 {
        self.0.nodes()
    }
    fn entries(&self) -> u64 {
        self.0.entries()
    }
    fn entry_offset(&self, v: u32) -> u64 {
        self.0.entry_offset(v)
    }
    fn degree(&self, v: u32) -> u32 {
        self.0.degree(v)
    }
    fn degrees(&self, nodes: Range<u32>, f: impl FnMut(u32, u32)) {
        self.0.degrees(nodes, f);
    }
    fn reader(&self, memory: &Memory, batch: usize, lists: usize) -> Result<DecodeReader, Error> {
        self.0.reader(memory, batch, lists)
    }
    fn list_bytes(&self, entries: u64, part: u64, batch: usize) -> u64 {
        self.0.list_bytes(entries, part, batch)
    }
    fn begin_task(&self, r: &mut DecodeReader, nodes: Range<u32>) {
        self.0.begin_task(r, nodes);
    }
    fn scan(
        &self,
        r: &mut DecodeReader,
        nodes: Range<u32>,
        filter: impl Fn(u32) -> bool,
        mut f: impl FnMut(u32, u64, &[u32]),
    ) -> Result<(), Error> {
        self.0.scan(r, nodes, filter, |v, e, l| {
            see(v, l.len(), false);
            f(v, e, l);
        })
    }
    fn scan_prefixes(
        &self,
        r: &mut DecodeReader,
        nodes: Range<u32>,
        filter: impl Fn(u32) -> bool,
        len: usize,
        mut f: impl FnMut(u32, u64, &[u32], u32),
    ) -> Result<(), Error> {
        self.0.scan_prefixes(r, nodes, filter, len, |v, e, l, d| {
            see(v, l.len(), false);
            f(v, e, l, d);
        })
    }
    fn lists(
        &self,
        r: &mut DecodeReader,
        nodes: &[u32],
        mut f: impl FnMut(u32, u64, &[u32]),
    ) -> Result<(), Error> {
        self.0.lists(r, nodes, |v, e, l| {
            see(v, l.len(), false);
            f(v, e, l);
        })
    }
    fn list<'r>(&'r self, r: &'r mut DecodeReader, v: u32) -> Result<(u64, &'r [u32]), Error> {
        let (e, l) = self.0.list(r, v)?;
        see(v, l.len(), false);
        Ok((e, l))
    }
    fn list_part<'r>(
        &'r self,
        r: &'r mut DecodeReader,
        v: u32,
        from: (usize, u32),
        to: usize,
    ) -> Result<&'r [u32], Error> {
        let l = self.0.list_part(r, v, from, to)?;
        see(v, l.len(), true);
        Ok(l)
    }
    fn prefetch(&self, nodes: &[u32]) {
        self.0.prefetch(nodes);
    }
    fn idle(&self, r: &mut DecodeReader) {
        flush();
        self.0.idle(r);
    }
}

type Args = HashMap<String, String>;

fn args() -> (String, Args) {
    let mut it = std::env::args().skip(1);
    let cmd = it.next().unwrap_or_default();
    let mut a = HashMap::new();
    while let Some(k) = it.next() {
        a.insert(
            k.trim_start_matches("--").to_owned(),
            it.next().unwrap_or_default(),
        );
    }
    (cmd, a)
}

fn words<T>(map: &MmapSource) -> &[T] {
    let bytes = map.as_slice().expect("a mapped file");
    // SAFETY: a map starts on a page boundary; any bytes are a valid u32 or u64.
    let (head, w, tail) = unsafe { bytes.align_to::<T>() };
    assert!(head.is_empty() && tail.is_empty(), "not whole words");
    w
}

fn fnv(words: impl Iterator<Item = u64>) -> u64 {
    words.fold(0xCBF2_9CE4_8422_2325, |h, w| {
        (h ^ w).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

/// The nodes and degrees the kernels start from, found before any timing.
struct Picks {
    /// The node of largest degree (the smallest of equal ones).
    hub: u32,
    /// A fixed node with a list, away from the hub: the first after n·φ mod n.
    rand: u32,
    /// Nodes by decreasing degree.
    tops: Vec<u32>,
    deg: Vec<u32>,
}

fn picks<S: Source>(s: &S) -> Picks {
    let n = s.nodes();
    let mut deg = Vec::with_capacity(n as usize);
    s.degrees(0..n, |_, d| deg.push(d));
    let mut tops: Vec<u32> = (0..n).collect();
    tops.sort_unstable_by_key(|&v| (std::cmp::Reverse(deg[v as usize]), v));
    let mut rand = ((u64::from(n) * 0x9E37_79B9) >> 32) as u32 % n.max(1);
    while deg[rand as usize] == 0 {
        rand = (rand + 1) % n;
    }
    Picks {
        hub: tops[0],
        rand,
        tops,
        deg,
    }
}

fn kernel<S: Source>(plan: &Plan<'_, '_, S>, k: &str, memory: &Memory, pk: &Picks) -> (u64, u32) {
    let s = plan.source();
    let atomics32 = |v: Vec<AtomicU32>| fnv(v.into_iter().map(|x| u64::from(x.into_inner())));
    let (hub, rand) = (pk.hub, pk.rand);
    match k {
        "bfs-hub" | "bfs-rand" | "hop3" => {
            let src = if k == "bfs-hub" { hub } else { rand };
            let p = Bfs {
                max_hops: (k == "hop3").then_some(3),
                ..Bfs::default()
            };
            let h = bfs(plan, Some(plan), src, &p, memory).expect("bfs");
            (atomics32(h.distance), src)
        }
        "hubs" => {
            // The whole lists of the 64 largest hubs, one after the other, through one
            // reader: the latency of a point query that reads a hub.
            let mut r = s.reader(memory, 1 << 13, 256).expect("a reader");
            let mut sum = 0u64;
            for &v in &pk.tops[..64.min(pk.tops.len())] {
                let (_, list) = s.list(&mut r, v).expect("a list");
                sum = sum.wrapping_add(list.iter().map(|&x| u64::from(x)).sum::<u64>());
            }
            (sum, 0)
        }
        "forward" => {
            // Entries u -> v with (degree, id) of v above u's: the forward lists that
            // triangle counting builds, counted.
            let deg = &pk.deg;
            let c: u64 = plan
                .scan(
                    (),
                    |_| true,
                    |c: &mut u64, (), _, row, _| {
                        let u = row.node.get();
                        let du = (deg[u as usize], u);
                        *c += row
                            .list
                            .iter()
                            .filter(|v| (deg[v.get() as usize], v.get()) > du)
                            .count() as u64;
                    },
                )
                .expect("scan");
            (c, 0)
        }
        "wcc" => (
            atomics32(wcc(plan, memory, WccOptions::default()).expect("wcc").0),
            0,
        ),
        "kcore" => (atomics32(kcore(plan, memory).expect("kcore").0), 0),
        "pr" => {
            let st = pagerank::strength(plan, None, false, memory).expect("strength");
            let st = st.as_slice().expect("one segment");
            let g = pagerank::Graph {
                lists: plan,
                weights: None,
                directed: false,
            };
            let p = PageRank {
                tol: 0.0,
                max_iter: 5,
                ..PageRank::default()
            };
            let r = pagerank::pagerank::<_, f64>(&g, st, &p, memory).expect("pagerank");
            (fnv(r.values.iter().map(|x| x.to_bits())), 0)
        }
        other => panic!("unknown --kernel {other}"),
    }
}

fn agg(recs: &[(u64, Task)]) -> String {
    let mut t = Task::default();
    let (mut max_task, mut max_chunked) = (0, [0u64; 3]);
    for (_, r) in recs {
        t.entries += r.entries;
        t.chains += r.chains;
        t.max_chain = t.max_chain.max(r.max_chain);
        max_task = max_task.max(r.entries);
        for i in 0..3 {
            t.excess[i] += r.excess[i];
            t.long[i] += r.long[i];
            max_chunked[i] = max_chunked[i].max(r.entries - r.excess[i]);
        }
    }
    format!(
        "\"tasks\":{},\"entries\":{},\"chains\":{},\"max_chain\":{},\"max_task\":{max_task},\
         \"excess\":{:?},\"long\":{:?},\"max_task_chunked\":{max_chunked:?}",
        recs.len(),
        t.entries,
        t.chains,
        t.max_chain,
        t.excess,
        t.long
    )
}

#[cfg(feature = "counters")]
fn run(a: &Args) {
    let k = a["kernel"].clone();
    let threads: usize = a
        .get("threads")
        .map_or(16, |s| s.parse().expect("--threads"));
    let threads = NonZeroUsize::new(threads).expect("--threads > 0");
    let memory = Memory::unlimited();
    let settings = Settings::default();
    let (index_bytes, map, range) = open(a);
    let index = AdjacencyIndex::parse(&index_bytes).expect("an index");
    let data = map.slice(range.clone()).expect("mapped");
    let source = Count(Compressed::new(
        Adjacency::new(&index, data).expect("data part"),
    ));
    let n = index.nodes();
    let m = index.entries();
    let deg: Vec<u64> = (0..n)
        .map(|v| u64::from(index.degree(NodeId::new(v))))
        .collect();
    let max_deg = deg.iter().copied().max().unwrap_or(0);
    let ge = |t: u64| deg.iter().filter(|&&d| d > t).sum::<u64>();
    // Extra chunks a chunked record needs: ⌈d / C⌉ − 1 per list.
    let chunks = |c: u64| {
        deg.iter()
            .map(|&d| d.div_ceil(c).saturating_sub(1))
            .sum::<u64>()
    };
    let pk = picks(&source);
    let t0 = std::time::Instant::now();
    let ((hash, src), c) = par::with_threads(threads, || {
        let _ = counters::take();
        let r = Plan::with(&source, &memory, settings, |p| kernel(&p, &k, &memory, &pk));
        (r, counters::take())
    })
    .expect("a thread pool");
    let secs = t0.elapsed().as_secs_f64();
    let mut recs = std::mem::take(&mut *RECORDS.lock().unwrap());
    recs.sort_by_key(|r| r.0);
    let mut marks = String::new();
    let mut at = 0;
    for (i, mk) in c.marks.iter().enumerate() {
        let end = recs[at..].partition_point(|r| r.0 <= mk.handed) + at;
        write!(
            marks,
            "{}{{\"tag\":\"{}\",\"key\":{},\"decoded\":{},\"handed\":{},\"examined\":{},{}}}",
            if i == 0 { "" } else { "," },
            mk.tag,
            mk.key,
            mk.decoded,
            mk.handed,
            mk.examined,
            agg(&recs[at..end])
        )
        .unwrap();
        at = end;
    }
    // Without marks (k-core), tasks go to frontier calls instead: the entries before the
    // first call are a scan, and each call hands out its `entries`.
    let by_call = c.marks.is_empty() && !c.calls.is_empty();
    let total: u64 = recs.iter().map(|r| r.1.entries).sum();
    let mut bound = total.saturating_sub(c.calls.iter().map(|x| x.entries).sum());
    let mut before = String::new();
    if by_call {
        let end = recs.partition_point(|r| r.0 <= bound);
        before = agg(&recs[..end]);
        at = end;
    }
    let mut calls = String::new();
    for (i, x) in c.calls.iter().enumerate() {
        let (mut got, mut chain, mut task) = (0, 0, 0);
        if by_call {
            bound += x.entries;
            let end = recs[at..].partition_point(|r| r.0 <= bound) + at;
            for (_, t) in &recs[at..end] {
                got += t.entries;
                chain = chain.max(t.max_chain);
                task = task.max(t.entries);
            }
            at = end;
        }
        write!(
            calls,
            "{}[\"{}\",{},{},{},{},{},{},{},{got},{chain},{task}]",
            if i == 0 { "" } else { "," },
            x.tag,
            x.key,
            x.nodes,
            x.runs,
            x.entries,
            x.max_run,
            x.max_list,
            x.max_chain
        )
        .unwrap();
    }
    let h = HIST.lock().unwrap();
    println!(
        "{{\"graph\":\"{}\",\"kernel\":\"{k}\",\"threads\":{threads},\"nodes\":{n},\"entries\":{m},\
         \"data_bytes\":{},\"index_bytes\":{},\"max_degree\":{max_deg},\"source_node\":{src},\
         \"entries_in_lists_gt\":{{\"256\":{},\"1024\":{},\"4096\":{},\"65536\":{}}},\
         \"extra_chunks\":{{\"256\":{},\"1024\":{},\"4096\":{}}},\
         \"hash\":\"{hash:016x}\",\"seconds_loaded_machine\":{secs:.3},\
         \"all\":{{{}}},\"before_calls\":{{{before}}},\"unassigned\":{{{}}},\"hist_entries\":{:?},\"hist_chains\":{:?},\
         \"marks\":[{marks}],\"calls\":[{calls}]}}",
        a.get("graph").cloned().unwrap_or_default(),
        data.len(),
        index_bytes.len(),
        ge(256),
        ge(1024),
        ge(4096),
        ge(65536),
        chunks(256),
        chunks(1024),
        chunks(4096),
        agg(&recs),
        agg(&recs[at..]),
        h.0,
        h.1,
    );
}

fn open(a: &Args) -> (Vec<u8>, MmapSource, Range<u64>) {
    if let Some(store) = a.get("store") {
        let store = PathBuf::from(store);
        let index = std::fs::read(store.join("adjacency.index")).expect("index");
        let map = MmapSource::open(store.join("adjacency.data")).expect("data");
        let len = map.len();
        (index, map, 0..len)
    } else {
        let map = MmapSource::open(&a["eg"]).expect("the graph file");
        let c = Container::open(&map).expect("a container");
        let e = c.get("adjacency.out.index").expect("an index");
        let index = c
            .source()
            .slice(e.offset..e.offset + e.len)
            .expect("mapped")
            .to_vec();
        let d = c.get("adjacency.out.data").expect("a data part");
        let range = d.offset..d.offset + d.len;
        assert!(c.get("adjacency.in.index").is_none(), "an undirected graph");
        drop(c);
        (index, map, range)
    }
}

/// The timed comparison of the storage arms (`arms.rs`): every kernel on every arm,
/// arms in a rotated order each round, one JSON line per run.
fn ab(a: &Args) {
    use rayon::prelude::*;
    let (index_bytes, map, range) = open(a);
    let index = AdjacencyIndex::parse(&index_bytes).expect("an index");
    let data = map.slice(range).expect("mapped");
    let adj = Adjacency::new(&index, data).expect("data part");
    let base = Compressed::new(Adjacency::new(&index, data).expect("data part"));
    let graph = a.get("graph").cloned().unwrap_or_default();
    let list = |k: &str| a[k].split(',').map(str::to_owned).collect::<Vec<_>>();
    let arms: Vec<arms::Arm<'_>> = list("arms")
        .iter()
        .map(|name| {
            let t0 = std::time::Instant::now();
            let arm = match name.split_once('-') {
                None => arms::Arm::base(&base),
                Some(("chunked", c)) => arms::Arm::chunked(&base, &adj, c.parse().expect("C")),
                Some(("resident", t)) => arms::Arm::resident(&base, &adj, t.parse().expect("T")),
                _ => panic!("unknown arm {name}"),
            };
            let hub_bytes: u64 = arm
                .hubs
                .iter()
                .map(|&h| {
                    let r = index.record_range(NodeId::new(h));
                    r.end - r.start
                })
                .sum();
            let hub_entries: u64 = arm
                .hubs
                .iter()
                .map(|&h| u64::from(index.degree(NodeId::new(h))))
                .sum();
            let (extra, heads) = arm.extra_bytes();
            println!(
                "{{\"graph\":\"{graph}\",\"arm\":\"{}\",\"hubs\":{},\"hub_entries\":{hub_entries},\
                 \"hub_record_bytes\":{hub_bytes},\"extra_bytes\":{extra},\"head_bytes\":{heads},\
                 \"build_seconds\":{:.2}}}",
                arm.name,
                arm.hubs.len(),
                t0.elapsed().as_secs_f64()
            );
            arm
        })
        .collect();
    let n = index.nodes();
    let pk = picks(&base);
    let deg = |v: u32| pk.deg[v as usize];
    let tops = &pk.tops[..32.min(pk.tops.len())];
    let picks: Vec<u32> = (0..256u64)
        .map(|i| {
            let mut v = ((i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20) % u64::from(n)) as u32;
            while deg(v) == 0 {
                v = (v + 1) % n;
            }
            v
        })
        .collect();
    let memory = Memory::unlimited();
    let rounds: usize = a.get("rounds").map_or(3, |r| r.parse().expect("--rounds"));
    for t in list("threads") {
        let threads = NonZeroUsize::new(t.parse().expect("--threads")).expect("> 0");
        for k in list("kernels") {
            for round in 0..rounds {
                for i in 0..arms.len() {
                    let arm = &arms[(i + round) % arms.len()];
                    let (secs, hash) = par::with_threads(threads, || {
                        let t0 = std::time::Instant::now();
                        let hash = if k == "common" {
                            let pairs: Vec<(u32, u32)> = tops
                                .iter()
                                .flat_map(|&h| picks.iter().map(move |&x| (x, h)))
                                .collect();
                            pairs
                                .par_iter()
                                .map_init(
                                    || (Vec::new(), Vec::new()),
                                    |b, &(x, h)| arms::common(arm, &adj, x, h, b),
                                )
                                .sum::<u64>()
                        } else {
                            Plan::with(arm, &memory, Settings::default(), |p| {
                                kernel(&p, &k, &memory, &pk)
                            })
                            .0
                        };
                        (t0.elapsed().as_secs_f64(), hash)
                    })
                    .expect("a thread pool");
                    println!(
                        "{{\"graph\":\"{graph}\",\"kernel\":\"{k}\",\"threads\":{threads},\
                         \"round\":{round},\"arm\":\"{}\",\"seconds\":{secs:.4},\"hash\":\"{hash:016x}\"}}",
                        arm.name
                    );
                }
            }
        }
    }
}

fn encode_store(a: &Args) {
    let csr = PathBuf::from(&a["csr"]);
    let out = PathBuf::from(&a["out"]);
    let off = MmapSource::open(csr.join("offsets.u64")).expect("offsets.u64");
    let tg = MmapSource::open(csr.join("targets.u32")).expect("targets.u32");
    let encoded = encode(words::<u64>(&off), words::<u32>(&tg)).expect("encode");
    std::fs::create_dir_all(&out).expect("store directory");
    std::fs::write(out.join("adjacency.index"), &encoded.index).expect("index");
    std::fs::write(out.join("adjacency.data"), &encoded.data).expect("data");
    println!(
        "{{\"data_bytes\":{},\"index_bytes\":{}}}",
        encoded.data.len(),
        encoded.index.len()
    );
}

fn main() {
    let (cmd, a) = args();
    match cmd.as_str() {
        #[cfg(feature = "counters")]
        "run" => run(&a),
        "encode" => encode_store(&a),
        "ab" => ab(&a),
        _ => panic!("usage: ch encode|run ... (see the source)"),
    }
}
