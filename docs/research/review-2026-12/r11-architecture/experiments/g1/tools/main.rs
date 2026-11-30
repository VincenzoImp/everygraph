//! Lab tool for G1 (review 2026-12): makes the lab CSR directories (`offsets.u64`,
//! `targets.u32`, `ids.u64`, `meta.json`, format glab-csr-v0) of the new graphs.
//!
//! ```text
//! g1tool bv2csr BASENAME OUT            LAW BVGraph -> directed out-lists (as twitter-dir)
//! g1tool sym IN OUT                     union of out- and in-lists, dedup, no self loops
//! g1tool metis OUT < file.graph         METIS text (DIMACS10) -> symmetric CSR
//! g1tool edges FILE OUT                 "u v" text edge list -> symmetric CSR, ids compacted
//! g1tool kron SCALE EF A B C SEED OUT   R-MAT/Kronecker, ids permuted -> symmetric CSR
//! g1tool forest LOG2N ALPHA CAP SEED OUT  many small components (Pareto sizes), ids permuted
//! g1tool stats DIR                      nodes, entries, degrees, components
//! ```

use std::fs::File;
use std::io::{BufRead, BufWriter, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use lender::for_;
use rayon::prelude::*;
use webgraph::graphs::bvgraph::BvGraphSeq;

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        splitmix(self.0)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: u64) -> u64 {
        ((self.next() as u128 * n as u128) >> 64) as u64
    }
}

fn map_words<T: Copy>(path: &Path) -> (memmap2::Mmap, usize) {
    let f = File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let m = unsafe { memmap2::Mmap::map(&f) }.expect("map");
    let n = m.len() / std::mem::size_of::<T>();
    (m, n)
}

fn as_u64(m: &memmap2::Mmap) -> &[u64] {
    let (a, b, c) = unsafe { m.align_to::<u64>() };
    assert!(a.is_empty() && c.is_empty());
    b
}
fn as_u32(m: &memmap2::Mmap) -> &[u32] {
    let (a, b, c) = unsafe { m.align_to::<u32>() };
    assert!(a.is_empty() && c.is_empty());
    b
}

fn write_meta(out: &Path, n: u64, entries: u64, symmetric: bool, extra: &str, source: &str) {
    let m = if symmetric { format!("{}", entries / 2) } else { "null".into() };
    let text = format!(
        "{{\n  \"directed\": {},\n  \"entries\": {entries},\n  \"format\": \"glab-csr-v0\",\n  \"m_undirected\": {m},\n  \"n\": {n},\n  \"sorted\": true,\n  \"symmetric\": {symmetric},\n{extra}  \"source\": \"{source}\"\n}}\n",
        !symmetric
    );
    std::fs::write(out.join("meta.json"), text).expect("meta");
}

fn write_ids(out: &Path, n: u64) {
    let mut w = BufWriter::with_capacity(1 << 22, File::create(out.join("ids.u64")).expect("ids"));
    for i in 0..n {
        w.write_all(&i.to_le_bytes()).expect("write");
    }
    w.flush().expect("flush");
}

/// Writes a CSR from sorted, deduplicated `pairs` (u << 32 | v), `n` nodes.
fn write_pairs(out: &Path, n: u64, pairs: &[u64]) -> u64 {
    std::fs::create_dir_all(out).expect("out");
    let mut off = BufWriter::with_capacity(1 << 22, File::create(out.join("offsets.u64")).expect("o"));
    let mut tg = BufWriter::with_capacity(1 << 22, File::create(out.join("targets.u32")).expect("t"));
    let mut i = 0usize;
    for u in 0..n {
        off.write_all(&(i as u64).to_le_bytes()).expect("w");
        while i < pairs.len() && pairs[i] >> 32 == u {
            tg.write_all(&(pairs[i] as u32).to_le_bytes()).expect("w");
            i += 1;
        }
    }
    off.write_all(&(i as u64).to_le_bytes()).expect("w");
    assert_eq!(i, pairs.len());
    off.flush().expect("f");
    tg.flush().expect("f");
    write_ids(out, n);
    i as u64
}

/// Both directions of each undirected edge, sorted, deduplicated, no self loops.
fn symmetric_pairs(edges: &[(u32, u32)]) -> Vec<u64> {
    let mut p: Vec<u64> = Vec::with_capacity(edges.len() * 2);
    for &(u, v) in edges {
        if u != v {
            p.push((u as u64) << 32 | v as u64);
            p.push((v as u64) << 32 | u as u64);
        }
    }
    p.par_sort_unstable();
    p.dedup();
    p
}

fn bv2csr(base: &str, out: &Path) {
    std::fs::create_dir_all(out).expect("out");
    let graph = BvGraphSeq::with_basename(base).load().expect("BVGraph");
    let mut off = BufWriter::with_capacity(1 << 22, File::create(out.join("offsets.u64")).expect("o"));
    let mut tg = BufWriter::with_capacity(1 << 24, File::create(out.join("targets.u32")).expect("t"));
    let mut e: u64 = 0;
    let mut n: u64 = 0;
    let mut loops: u64 = 0;
    let mut last_ok = true;
    for_!((src, succ) in graph {
        assert_eq!(src as u64, n);
        off.write_all(&e.to_le_bytes()).expect("w");
        let mut prev: Option<usize> = None;
        for d in succ {
            if let Some(p) = prev { last_ok &= d > p; }
            prev = Some(d);
            if d == src { loops += 1; }
            tg.write_all(&(d as u32).to_le_bytes()).expect("w");
            e += 1;
        }
        n += 1;
    });
    off.write_all(&e.to_le_bytes()).expect("w");
    off.flush().expect("f");
    tg.flush().expect("f");
    assert!(last_ok, "successor lists not strictly increasing");
    write_ids(out, n);
    let extra = format!("  \"arcs\": {e},\n  \"self_loop_count\": {loops},\n  \"self_loops\": {},\n", loops > 0);
    write_meta(out, n, e, false, &extra, &format!("LAW BVGraph {base}.graph, node ids = BV ids (ids.u64 is identity); out-lists"));
    println!("{{\"nodes\": {n}, \"arcs\": {e}, \"self_loops\": {loops}}}");
}

fn sym(inp: &Path, out: &Path) {
    std::fs::create_dir_all(out).expect("out");
    let (om, _) = map_words::<u64>(&inp.join("offsets.u64"));
    let (tm, _) = map_words::<u32>(&inp.join("targets.u32"));
    let offs = as_u64(&om);
    let tg = as_u32(&tm);
    let n = offs.len() - 1;
    // In-degrees.
    let indeg: Vec<AtomicU64> = (0..=n).map(|_| AtomicU64::new(0)).collect();
    tg.par_chunks(1 << 20).for_each(|c| {
        for &v in c {
            indeg[v as usize + 1].fetch_add(1, Relaxed);
        }
    });
    let mut ioff: Vec<u64> = indeg.into_iter().map(AtomicU64::into_inner).collect();
    for i in 1..=n {
        ioff[i] += ioff[i - 1];
    }
    let cursor: Vec<AtomicU64> = ioff[..n].iter().map(|&x| AtomicU64::new(x)).collect();
    let itg: Vec<AtomicU32> = (0..tg.len()).into_par_iter().map(|_| AtomicU32::new(0)).collect();
    (0..n).into_par_iter().with_min_len(4096).for_each(|u| {
        for &v in &tg[offs[u] as usize..offs[u + 1] as usize] {
            let p = cursor[v as usize].fetch_add(1, Relaxed);
            itg[p as usize].store(u as u32, Relaxed);
        }
    });
    drop(cursor);
    let mut itg: Vec<u32> = itg.into_iter().map(AtomicU32::into_inner).collect();
    {
        // Sort each in-list.
        let mut rest: &mut [u32] = &mut itg;
        let mut lists: Vec<&mut [u32]> = Vec::with_capacity(n);
        for u in 0..n {
            let (a, b) = rest.split_at_mut((ioff[u + 1] - ioff[u]) as usize);
            lists.push(a);
            rest = b;
        }
        lists.par_iter_mut().for_each(|l| l.sort_unstable());
    }
    // Merge in blocks, written in order.
    let mut off = BufWriter::with_capacity(1 << 22, File::create(out.join("offsets.u64")).expect("o"));
    let mut tw = BufWriter::with_capacity(1 << 24, File::create(out.join("targets.u32")).expect("t"));
    let block = 1 << 14;
    let group = 256;
    let mut e: u64 = 0;
    let blocks: Vec<usize> = (0..n.div_ceil(block)).collect();
    for g in blocks.chunks(group) {
        let parts: Vec<(Vec<u64>, Vec<u32>)> = g
            .par_iter()
            .map(|&b| {
                let mut degs = Vec::with_capacity(block);
                let mut t = Vec::new();
                for u in b * block..((b + 1) * block).min(n) {
                    let a = &tg[offs[u] as usize..offs[u + 1] as usize];
                    let c = &itg[ioff[u] as usize..ioff[u + 1] as usize];
                    let before = t.len();
                    let (mut i, mut j) = (0, 0);
                    let mut last = u64::MAX;
                    while i < a.len() || j < c.len() {
                        let x = if j >= c.len() || (i < a.len() && a[i] <= c[j]) {
                            i += 1;
                            a[i - 1]
                        } else {
                            j += 1;
                            c[j - 1]
                        };
                        if x as usize != u && x as u64 != last {
                            t.push(x);
                            last = x as u64;
                        }
                    }
                    degs.push((t.len() - before) as u64);
                }
                (degs, t)
            })
            .collect();
        for (degs, t) in parts {
            for d in degs {
                off.write_all(&e.to_le_bytes()).expect("w");
                e += d;
            }
            for x in t {
                tw.write_all(&x.to_le_bytes()).expect("w");
            }
        }
    }
    off.write_all(&e.to_le_bytes()).expect("w");
    off.flush().expect("f");
    tw.flush().expect("f");
    write_ids(out, n as u64);
    write_meta(out, n as u64, e, true, "  \"self_loops\": false,\n", &format!("symmetrized from {} (union of out- and in-arcs, dedup, self-loops removed)", inp.display()));
    println!("{{\"nodes\": {n}, \"entries\": {e}}}");
}

fn metis(out: &Path) {
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    let mut header = None;
    for l in lines.by_ref() {
        let l = l.expect("line");
        if l.starts_with('%') || l.trim().is_empty() {
            continue;
        }
        header = Some(l);
        break;
    }
    let header = header.expect("header");
    let h: Vec<u64> = header.split_whitespace().map(|x| x.parse().expect("n m")).collect();
    let (n, m) = (h[0], h[1]);
    std::fs::create_dir_all(out).expect("out");
    let mut off = BufWriter::with_capacity(1 << 22, File::create(out.join("offsets.u64")).expect("o"));
    let mut tw = BufWriter::with_capacity(1 << 24, File::create(out.join("targets.u32")).expect("t"));
    let mut e: u64 = 0;
    let mut u: u64 = 0;
    let mut buf: Vec<u32> = Vec::new();
    for l in lines {
        let l = l.expect("line");
        if l.starts_with('%') {
            continue;
        }
        if u >= n {
            assert!(l.trim().is_empty(), "extra line");
            continue;
        }
        buf.clear();
        buf.extend(l.split_whitespace().map(|x| x.parse::<u32>().expect("id") - 1));
        buf.sort_unstable();
        buf.dedup();
        off.write_all(&e.to_le_bytes()).expect("w");
        for &v in &buf {
            if v as u64 != u {
                tw.write_all(&v.to_le_bytes()).expect("w");
                e += 1;
            }
        }
        u += 1;
    }
    assert_eq!(u, n, "node lines");
    off.write_all(&e.to_le_bytes()).expect("w");
    off.flush().expect("f");
    tw.flush().expect("f");
    write_ids(out, n);
    write_meta(out, n, e, true, "  \"self_loops\": false,\n", "DIMACS10 METIS file (1-based ids minus 1)");
    println!("{{\"nodes\": {n}, \"entries\": {e}, \"header_m\": {m}}}");
}

fn edges(path: &Path, out: &Path) {
    let mut text = String::new();
    File::open(path).expect("edges").read_to_string(&mut text).expect("read");
    let raw: Vec<(u64, u64)> = text
        .par_lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with('%'))
        .map(|l| {
            let mut it = l.split_whitespace();
            (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap())
        })
        .collect();
    drop(text);
    let mut ids: Vec<u64> = raw.par_iter().flat_map(|&(a, b)| [a, b]).collect();
    ids.par_sort_unstable();
    ids.dedup();
    let n = ids.len() as u64;
    let e: Vec<(u32, u32)> = raw
        .par_iter()
        .map(|&(a, b)| (ids.binary_search(&a).unwrap() as u32, ids.binary_search(&b).unwrap() as u32))
        .collect();
    let p = symmetric_pairs(&e);
    let m = write_pairs(out, n, &p);
    write_meta(out, n, m, true, "  \"self_loops\": false,\n", &format!("{} (ids compacted in increasing order of the original id; nodes without edges dropped)", path.display()));
    println!("{{\"nodes\": {n}, \"entries\": {m}, \"input_edges\": {}}}", raw.len());
}

fn permutation(n: u64, seed: u64) -> Vec<u32> {
    let mut p: Vec<u32> = (0..n as u32).collect();
    let mut r = Rng(seed);
    for i in (1..p.len()).rev() {
        let j = r.below(i as u64 + 1) as usize;
        p.swap(i, j);
    }
    p
}

fn kron(scale: u32, ef: u64, a: f64, b: f64, c: f64, seed: u64, out: &Path) {
    let n = 1u64 << scale;
    let m = n * ef;
    let perm = permutation(n, seed ^ 0xABCD);
    let e: Vec<(u32, u32)> = (0..m)
        .into_par_iter()
        .map(|i| {
            let mut r = Rng(splitmix(seed.wrapping_mul(0x1000_0000_01B3) ^ i));
            let (mut u, mut v) = (0u64, 0u64);
            for _ in 0..scale {
                let x = r.unit();
                let (bu, bv) = if x < a {
                    (0, 0)
                } else if x < a + b {
                    (0, 1)
                } else if x < a + b + c {
                    (1, 0)
                } else {
                    (1, 1)
                };
                u = u << 1 | bu;
                v = v << 1 | bv;
            }
            (perm[u as usize], perm[v as usize])
        })
        .collect();
    drop(perm);
    let p = symmetric_pairs(&e);
    drop(e);
    let ent = write_pairs(out, n, &p);
    let extra = format!("  \"generator\": \"R-MAT scale {scale} edge factor {ef} a {a} b {b} c {c} seed {seed}, ids permuted\",\n  \"self_loops\": false,\n");
    write_meta(out, n, ent, true, &extra, "g1tool kron");
    println!("{{\"nodes\": {n}, \"entries\": {ent}, \"generated_edges\": {m}}}");
}

fn forest(log2n: u32, alpha: f64, cap: u64, seed: u64, out: &Path) {
    let n = 1u64 << log2n;
    let mut r = Rng(seed);
    let mut sizes = Vec::new();
    let mut total = 0u64;
    while total < n {
        let k = ((2.0 * r.unit().max(1e-12).powf(-1.0 / alpha)) as u64).clamp(2, cap).min(n - total).max(1);
        sizes.push(k);
        total += k;
    }
    let perm = permutation(n, seed ^ 0x5151);
    let mut starts = Vec::with_capacity(sizes.len());
    let mut s = 0u64;
    for &k in &sizes {
        starts.push(s);
        s += k;
    }
    let e: Vec<(u32, u32)> = sizes
        .par_iter()
        .zip(starts.par_iter())
        .enumerate()
        .flat_map_iter(|(ci, (&k, &st))| {
            let mut r = Rng(splitmix(seed ^ (ci as u64).wrapping_mul(0x9E37)));
            let mut v = Vec::new();
            for i in 1..k {
                let j = r.below(i);
                v.push((perm[(st + i) as usize], perm[(st + j) as usize]));
            }
            if k >= 3 {
                for _ in 0..3 * k {
                    let x = r.below(k);
                    let y = r.below(k);
                    v.push((perm[(st + x) as usize], perm[(st + y) as usize]));
                }
            }
            v
        })
        .collect();
    let p = symmetric_pairs(&e);
    drop(e);
    let ent = write_pairs(out, n, &p);
    let largest = sizes.iter().max().unwrap();
    let extra = format!("  \"generator\": \"forest of {} components, Pareto sizes (min 2, alpha {alpha}, cap {cap}), each a random tree plus 3k random inner pairs; seed {seed}; ids permuted\",\n  \"components\": {},\n  \"largest_component\": {largest},\n  \"self_loops\": false,\n", sizes.len(), sizes.len());
    write_meta(out, n, ent, true, &extra, "g1tool forest");
    println!("{{\"nodes\": {n}, \"entries\": {ent}, \"components\": {}, \"largest\": {largest}}}", sizes.len());
}

fn find(p: &mut [u32], mut x: u32) -> u32 {
    while p[x as usize] != x {
        let g = p[p[x as usize] as usize];
        p[x as usize] = g;
        x = g;
    }
    x
}

fn stats(dir: &Path) {
    let (om, _) = map_words::<u64>(&dir.join("offsets.u64"));
    let (tm, _) = map_words::<u32>(&dir.join("targets.u32"));
    let offs = as_u64(&om);
    let tg = as_u32(&tm);
    let n = offs.len() - 1;
    let mut maxd = 0u64;
    let mut isolated = 0u64;
    let mut p: Vec<u32> = (0..n as u32).collect();
    for u in 0..n {
        let d = offs[u + 1] - offs[u];
        maxd = maxd.max(d);
        if d == 0 {
            isolated += 1;
        }
        for &v in &tg[offs[u] as usize..offs[u + 1] as usize] {
            let (a, b) = (find(&mut p, u as u32), find(&mut p, v));
            if a != b {
                let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                p[hi as usize] = lo;
            }
        }
    }
    let mut size = vec![0u32; n];
    for u in 0..n {
        let r = find(&mut p, u as u32);
        size[r as usize] += 1;
    }
    let comps = size.iter().filter(|&&s| s > 0).count();
    let largest = size.iter().max().copied().unwrap_or(0);
    let nontrivial = size.iter().filter(|&&s| s > 1).count();
    println!(
        "{{\"graph\": \"{}\", \"nodes\": {n}, \"entries\": {}, \"max_degree\": {maxd}, \"isolated\": {isolated}, \"components\": {comps}, \"components_gt1\": {nontrivial}, \"largest_component\": {largest}, \"largest_fraction\": {:.4}}}",
        dir.display(),
        tg.len(),
        largest as f64 / n as f64
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = |i: usize| Path::new(&a[i]).to_path_buf();
    match a[1].as_str() {
        "bv2csr" => bv2csr(&a[2], &p(3)),
        "sym" => sym(&p(2), &p(3)),
        "metis" => metis(&p(2)),
        "edges" => edges(&p(2), &p(3)),
        "kron" => kron(
            a[2].parse().unwrap(),
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
            a[5].parse().unwrap(),
            a[6].parse().unwrap(),
            a[7].parse().unwrap(),
            &p(8),
        ),
        "forest" => forest(a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap(), &p(6)),
        "stats" => stats(&p(2)),
        other => panic!("unknown command {other}"),
    }
}
