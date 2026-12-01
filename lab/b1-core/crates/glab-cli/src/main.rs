use glab_core::{edge_chunks, ingest, Csr, LoadMode};
use rayon::prelude::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

fn args_map(args: &[String]) -> HashMap<String, String> {
    let mut m = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let k = args[i].trim_start_matches("--").to_string();
        if i + 1 < args.len() && !args[i + 1].starts_with("--") {
            m.insert(k, args[i + 1].clone());
            i += 2;
        } else {
            m.insert(k, "1".to_string());
            i += 1;
        }
    }
    m
}

fn loadavg() -> f64 {
    std::fs::read_to_string("/proc/loadavg").ok().and_then(|s| s.split_whitespace().next().and_then(|x| x.parse().ok())).unwrap_or(-1.0)
}

fn emit(mut v: Value, a: &HashMap<String, String>) {
    v["loadavg_1m_at_end"] = json!(loadavg());
    if let Some(l) = a.get("label") {
        v["label"] = json!(l);
    }
    let s = serde_json::to_string(&v).unwrap();
    println!("{s}");
    if let Some(p) = a.get("json") {
        use std::io::Write;
        let mut f = std::fs::File::options().create(true).append(true).open(p).expect("json out");
        writeln!(f, "{s}").unwrap();
    }
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    if argv.len() < 2 {
        eprintln!("usage: glab <ingest|verify|evict> [--key value ...]");
        std::process::exit(2);
    }
    let a = args_map(&argv[2..]);
    if a.get("thp").map(|s| s == "off").unwrap_or(false) {
        // disable transparent huge pages for the whole process (probe d)
        unsafe { libc::prctl(libc::PR_SET_THP_DISABLE, 1, 0, 0, 0) };
    }
    let threads: usize = a.get("threads").map(|s| s.parse().unwrap()).unwrap_or_else(|| std::thread::available_parallelism().map(|x| x.get()).unwrap_or(1));
    rayon::ThreadPoolBuilder::new().num_threads(threads).build_global().unwrap();
    match argv[1].as_str() {
        "ingest" => cmd_ingest(&a, threads),
        "verify" => cmd_verify(&a),
        "evict" => {
            let dir = PathBuf::from(&a["graph"]);
            for f in ["targets.u32", "offsets.u64", "ids.u64"] {
                let _ = glab_core::evict_file(&dir.join(f));
            }
        }
        x => {
            eprintln!("unknown command {x}");
            std::process::exit(2);
        }
    }
}

fn cmd_ingest(a: &HashMap<String, String>, threads: usize) {
    let inp = &a["input"];
    let input = if inp == "-" {
        ingest::Input::Stdin
    } else if a.contains_key("gz-inproc") {
        ingest::Input::GzInProc(PathBuf::from(inp))
    } else {
        ingest::Input::File(PathBuf::from(inp))
    };
    let out_dir = PathBuf::from(&a["out"]);
    let cfg = ingest::Config {
        input,
        tmp_dir: a.get("tmp").map(PathBuf::from).unwrap_or_else(|| out_dir.join("tmp")),
        out_dir,
        mem_budget: (a.get("mem-gb").map(|s| s.parse::<f64>().unwrap()).unwrap_or(8.0) * (1u64 << 30) as f64) as u64,
        threads,
        fsync: a.contains_key("fsync"),
        parse_only: a.contains_key("parse-only"),
        bucket_mb: a.get("bucket-mb").map(|s| s.parse().unwrap()).unwrap_or(4),
        out_mmap: a.contains_key("out-mmap"),
        direct_in: a.contains_key("direct-in"),
        direct_tmp: a.contains_key("direct-tmp"),
        prealloc: a.contains_key("prealloc"),
    };
    match ingest::run(&cfg) {
        Ok(mut v) => {
            v["cmd"] = json!("ingest");
            v["input"] = json!(inp);
            emit(v, a);
        }
        Err(e) => {
            eprintln!("ingest failed: {e}");
            std::process::exit(1);
        }
    }
}

/// Structural validation of a glab-csr-v0 directory: offsets monotone, targets in range, strictly
/// increasing per node (sorted + deduplicated), no self loops, symmetric (order-independent hash of
/// (u,v) pairs must equal that of (v,u) pairs), ids strictly increasing.
fn cmd_verify(a: &HashMap<String, String>) {
    let dir = PathBuf::from(&a["graph"]);
    let g = Csr::load(&dir, LoadMode::Mmap).expect("load");
    let n = g.n;
    let h = |u: u64, v: u64| -> u64 {
        let mut x = (u << 32 | v).wrapping_mul(0x9E3779B97F4A7C15);
        x ^= x >> 29;
        x = x.wrapping_mul(0xBF58476D1CE4E5B9);
        x ^ (x >> 32)
    };
    let chunks = edge_chunks(&g.offsets, 1 << 18);
    let (bad, fwd, rev, xor_t) = chunks
        .par_iter()
        .map(|&(a0, b0)| {
            let (mut bad, mut fwd, mut rev, mut x) = (0u64, 0u64, 0u64, 0u64);
            for u in a0..b0 {
                if g.offsets[u + 1] < g.offsets[u] {
                    bad += 1;
                    continue;
                }
                let mut prev: i64 = -1;
                for &v in g.nbrs(u) {
                    if v as usize >= n || v as usize == u || (v as i64) <= prev {
                        bad += 1;
                    }
                    prev = v as i64;
                    fwd = fwd.wrapping_add(h(u as u64, v as u64));
                    rev = rev.wrapping_add(h(v as u64, u as u64));
                    x = x.wrapping_add((v as u64 + 1).wrapping_mul(g.offsets[u] | 1));
                }
            }
            (bad, fwd, rev, x)
        })
        .reduce(|| (0, 0, 0, 0), |p, q| (p.0 + q.0, p.1.wrapping_add(q.1), p.2.wrapping_add(q.2), p.3.wrapping_add(q.3)));
    let ids = std::fs::read(dir.join("ids.u64")).expect("ids");
    let ids_ok = ids.len() == n * 8 && ids.par_chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect::<Vec<_>>().windows(2).all(|w| w[0] < w[1]);
    let maxdeg = g.deg(g.max_degree_node());
    let ok = bad == 0 && fwd == rev && ids_ok && g.offsets[0] == 0;
    emit(json!({"cmd": "verify", "graph": dir.to_string_lossy(), "n": n, "entries": g.entries(), "m_undirected": g.entries() / 2,
        "violations": bad, "symmetric": fwd == rev, "ids_strictly_increasing": ids_ok, "max_degree": maxdeg,
        "pair_hash": format!("{fwd:016x}"), "content_hash": format!("{xor_t:016x}"), "ok": ok}), a);
    if !ok {
        std::process::exit(1);
    }
}
