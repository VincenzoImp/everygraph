// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `segstate`: r8-scale E1 (#169). Per-node state in one allocation (`one`) against the
//! product's `SegVec` with its default 1 GiB segments (`seg`), on a synthetic graph
//! held once in RAM and shared by both layouts. Two kernels:
//!
//! - `pr`: the pull iteration of PageRank in f32 (as `lab/m2-04-segvec`): random reads of
//!   `contrib[u]`, sequential writes of `next`. State: two f32 arrays.
//! - `wcc`: union–find with link-to-the-smaller-root by compare-and-swap and path halving,
//!   then a full compression; labels are the smallest node of each component, so every
//!   layout gives the same labels. State: one `AtomicU32` array. `seg` indexes it as
//!   `SegVec` does (segment `i >> 28`, offset `i & (2^28 − 1)`, 1 GiB segments).
//!
//! Graphs (`--graph`): `uniform` (each node has `--degree` targets drawn uniformly,
//! sorted; random access to state) and `path` (lists `{v − 1, v + 1}`; local access).
//!
//! Layouts run in turn, the order reversed every round (ABBA), after one untimed run each.
//! One JSON line per kernel.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Instant;

use everygraph_core::{Memory, SegVec, par};
use rayon::prelude::*;

const DAMPING: f32 = 0.85;
const GRAIN: NonZeroUsize = NonZeroUsize::new(4096).unwrap();
/// Elements of a 1 GiB segment of a 4-byte type: `SegVec`'s default for f32 and u32.
const SEG_BITS: u32 = 28;

struct Csr {
    offsets: Vec<u64>,
    targets: Vec<u32>,
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn build(kind: &str, n: usize, d: usize) -> Csr {
    match kind {
        "uniform" => {
            let offsets: Vec<u64> = (0..=n as u64).map(|v| v * d as u64).collect();
            let mut targets = vec![0_u32; n * d];
            targets
                .par_chunks_mut(d)
                .enumerate()
                .for_each(|(v, list)| {
                    for (k, t) in list.iter_mut().enumerate() {
                        *t = (mix((v * d + k) as u64) % n as u64) as u32;
                    }
                    list.sort_unstable();
                });
            Csr { offsets, targets }
        }
        "path" => {
            let mut offsets = Vec::with_capacity(n + 1);
            let mut targets = Vec::with_capacity(2 * n);
            offsets.push(0);
            for v in 0..n {
                if v > 0 {
                    targets.push((v - 1) as u32);
                }
                if v + 1 < n {
                    targets.push((v + 1) as u32);
                }
                offsets.push(targets.len() as u64);
            }
            Csr { offsets, targets }
        }
        other => panic!("unknown graph {other}"),
    }
}

/// Reads and chunked writes of an f32 array: a slice or a `SegVec`.
trait F32s: Sync + Send {
    fn at(&self, i: usize) -> f32;
    fn chunks_mut(&mut self, f: impl Fn(usize, &mut [f32]) + Send + Sync);
}

impl F32s for Vec<f32> {
    #[inline]
    fn at(&self, i: usize) -> f32 {
        self[i]
    }
    fn chunks_mut(&mut self, f: impl Fn(usize, &mut [f32]) + Send + Sync) {
        par::for_each_chunk_mut(self, GRAIN, f);
    }
}

impl F32s for SegVec<f32> {
    #[inline]
    fn at(&self, i: usize) -> f32 {
        self[i]
    }
    fn chunks_mut(&mut self, f: impl Fn(usize, &mut [f32]) + Send + Sync) {
        self.for_each_chunk_mut(GRAIN, f);
    }
}

struct Pr<F> {
    contrib: F,
    next: F,
}

impl<F: F32s> Pr<F> {
    /// `iterations` pull iterations from a uniform start; seconds and a hash of `next`.
    fn run(&mut self, g: &Csr, iterations: usize) -> (f64, u64) {
        let n = g.offsets.len() - 1;
        let degree = |v: usize| g.offsets[v + 1] - g.offsets[v];
        let start = Instant::now();
        self.contrib.chunks_mut(|s, c| {
            for (k, x) in c.iter_mut().enumerate() {
                let d = degree(s + k);
                *x = if d == 0 { 0.0 } else { 1.0 / n as f32 / d as f32 };
            }
        });
        let base = (1.0 - DAMPING) / n as f32;
        for _ in 0..iterations {
            let contrib = &self.contrib;
            self.next.chunks_mut(|s, c| {
                for (k, x) in c.iter_mut().enumerate() {
                    let v = s + k;
                    let (lo, hi) = (g.offsets[v] as usize, g.offsets[v + 1] as usize);
                    let mut sum = 0.0_f32;
                    for &u in &g.targets[lo..hi] {
                        sum += contrib.at(u as usize);
                    }
                    *x = base + DAMPING * sum;
                }
            });
            let next = &self.next;
            self.contrib.chunks_mut(|s, c| {
                for (k, x) in c.iter_mut().enumerate() {
                    let d = degree(s + k);
                    *x = if d == 0 { 0.0 } else { next.at(s + k) / d as f32 };
                }
            });
        }
        let secs = start.elapsed().as_secs_f64();
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for v in 0..n {
            h ^= u64::from(self.next.at(v).to_bits());
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        (secs, h)
    }
}

/// An array of `AtomicU32`: one allocation, or segments of 2^28 (1 GiB).
trait Cells: Sync + Send {
    fn cell(&self, i: usize) -> &AtomicU32;
}

struct One(Box<[AtomicU32]>);
struct Seg(Vec<Box<[AtomicU32]>>);

fn cells(n: usize) -> Box<[AtomicU32]> {
    (0..n).map(|_| AtomicU32::new(0)).collect()
}

impl Cells for One {
    #[inline]
    fn cell(&self, i: usize) -> &AtomicU32 {
        &self.0[i]
    }
}

impl Seg {
    fn new(n: usize) -> Self {
        let seg = 1_usize << SEG_BITS;
        Self((0..n.div_ceil(seg)).map(|s| cells(seg.min(n - s * seg))).collect())
    }
}

impl Cells for Seg {
    #[inline]
    fn cell(&self, i: usize) -> &AtomicU32 {
        &self.0[i >> SEG_BITS][i & ((1 << SEG_BITS) - 1)]
    }
}

fn find<C: Cells>(p: &C, mut x: u32) -> u32 {
    loop {
        let px = p.cell(x as usize).load(Relaxed);
        if px == x {
            return x;
        }
        let gp = p.cell(px as usize).load(Relaxed);
        if gp != px {
            // Path halving: x skips to its grandparent, an ancestor still.
            let _ = p.cell(x as usize).compare_exchange(px, gp, Relaxed, Relaxed);
        }
        x = gp;
    }
}

fn wcc<C: Cells>(p: &C, g: &Csr) -> (f64, u64) {
    let n = g.offsets.len() - 1;
    let start = Instant::now();
    (0..n).into_par_iter().with_min_len(4096).for_each(|v| p.cell(v).store(v as u32, Relaxed));
    (0..n).into_par_iter().with_min_len(4096).for_each(|v| {
        let (lo, hi) = (g.offsets[v] as usize, g.offsets[v + 1] as usize);
        for &u in &g.targets[lo..hi] {
            let (mut a, mut b) = (v as u32, u);
            loop {
                a = find(p, a);
                b = find(p, b);
                if a == b {
                    break;
                }
                let (hi, lo) = if a > b { (a, b) } else { (b, a) };
                if p.cell(hi as usize).compare_exchange(hi, lo, Relaxed, Relaxed).is_ok() {
                    break;
                }
            }
        }
    });
    (0..n).into_par_iter().with_min_len(4096).for_each(|v| {
        let r = find(p, v as u32);
        p.cell(v).store(r, Relaxed);
    });
    let secs = start.elapsed().as_secs_f64();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in 0..n {
        h ^= u64::from(p.cell(v).load(Relaxed));
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    (secs, h)
}

fn arg<T: std::str::FromStr>(name: &str, default: T) -> T {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map_or(default, |v| v.parse().ok().expect("a value"))
}

fn rss() -> String {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .filter(|l| l.starts_with("VmHWM") || l.starts_with("VmRSS"))
        .map(|l| l.split_whitespace().take(2).collect::<Vec<_>>().join(":"))
        .collect::<Vec<_>>()
        .join(",")
}

fn main() {
    let kind: String = arg("--graph", "uniform".to_string());
    let n: usize = arg("--nodes", 1_usize << 29);
    let d: usize = arg("--degree", 6);
    let rounds: usize = arg("--rounds", 4);
    let iterations: usize = arg("--iterations", 5);
    let threads: usize = arg("--threads", 16);
    let layouts: String = arg("--layouts", "one,seg".to_string());
    let kernels: String = arg("--kernels", "pr,wcc".to_string());
    let layouts: Vec<&str> = layouts.split(',').collect();
    rayon::ThreadPoolBuilder::new().num_threads(threads).build_global().unwrap();
    let t = Instant::now();
    let g = build(&kind, n, d);
    eprintln!(
        "built {kind} n={n} entries={} in {:.1} s; {}",
        g.targets.len(),
        t.elapsed().as_secs_f64(),
        rss()
    );
    let memory = Memory::unlimited();
    for kernel in kernels.split(',') {
        let mut times: Vec<Vec<f64>> = vec![Vec::new(); layouts.len()];
        let mut hashes: Vec<u64> = vec![0; layouts.len()];
        let mut segments = vec![0_usize; layouts.len()];
        match kernel {
            "pr" => {
                let mut one = layouts.contains(&"one").then(|| Pr {
                    contrib: vec![0.0_f32; n],
                    next: vec![0.0_f32; n],
                });
                let mut seg = layouts.contains(&"seg").then(|| {
                    let mut a = SegVec::with_segment_bits(&memory, "contrib", SEG_BITS);
                    a.try_resize(n, 0.0_f32).unwrap();
                    let mut b = SegVec::with_segment_bits(&memory, "next", SEG_BITS);
                    b.try_resize(n, 0.0_f32).unwrap();
                    Pr { contrib: a, next: b }
                });
                let mut go = |l: &str, it: usize| match l {
                    "one" => one.as_mut().unwrap().run(&g, it),
                    _ => seg.as_mut().unwrap().run(&g, it),
                };
                for l in &layouts {
                    go(l, 1);
                }
                for r in 0..rounds {
                    for k in 0..layouts.len() {
                        let i = if r % 2 == 0 { k } else { layouts.len() - 1 - k };
                        let (s, h) = go(layouts[i], iterations);
                        times[i].push(s);
                        hashes[i] = h;
                    }
                }
                for (i, l) in layouts.iter().enumerate() {
                    segments[i] = if *l == "one" {
                        1
                    } else {
                        seg.as_ref().unwrap().contrib.segments().len()
                    };
                }
            }
            "wcc" => {
                let one = layouts.contains(&"one").then(|| One(cells(n)));
                let seg = layouts.contains(&"seg").then(|| Seg::new(n));
                let go = |l: &str| match l {
                    "one" => wcc(one.as_ref().unwrap(), &g),
                    _ => wcc(seg.as_ref().unwrap(), &g),
                };
                for l in &layouts {
                    go(l);
                }
                for r in 0..rounds {
                    for k in 0..layouts.len() {
                        let i = if r % 2 == 0 { k } else { layouts.len() - 1 - k };
                        let (s, h) = go(layouts[i]);
                        times[i].push(s);
                        hashes[i] = h;
                    }
                }
                for (i, l) in layouts.iter().enumerate() {
                    segments[i] = if *l == "one" { 1 } else { seg.as_ref().unwrap().0.len() };
                }
            }
            other => panic!("unknown kernel {other}"),
        }
        let fields: Vec<String> = layouts
            .iter()
            .enumerate()
            .map(|(i, l)| {
                format!(
                    "\"{l}\": {{\"segments\": {}, \"hash\": \"{:016x}\", \"seconds\": {:?}}}",
                    segments[i], hashes[i], times[i]
                )
            })
            .collect();
        println!(
            "{{\"graph\": \"{kind}\", \"nodes\": {n}, \"entries\": {}, \"kernel\": \"{kernel}\", \"iterations\": {}, \"threads\": {threads}, {}, \"status\": \"{}\"}}",
            g.targets.len(),
            if kernel == "pr" { iterations } else { 0 },
            fields.join(", "),
            rss()
        );
    }
}
