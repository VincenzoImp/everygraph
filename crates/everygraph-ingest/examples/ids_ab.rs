// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Lab arm of issue f0-07 (#412): today's dictionary mapping (A) against a mapping by
//! sorting (B), interleaved in one process, on the same Friendster-shaped endpoint
//! stream. Prints one JSON line per run. Research code: deleted with the arm that loses.
//!
//! ```text
//! ids_ab --keys eth|user --edges E --nodes N --budget 4G --scratch DIR [--reps R] [--arms AB]
//! ```
//!
//! Input: edge `e` has source node `e·N/E` (sources in increasing order, as a sorted
//! edge list) and a target drawn with density ∝ 1/√x; node `v` names key
//! `(v·P + 12345) mod N`. Endpoint positions are `2e` and `2e + 1`.
//!
//! A: `Collector` (spilling hash tables) and `Distinct::build` (the stored dictionary,
//! first-appearance order), then every endpoint mapped with `id_of_member`.
//! B: endpoints partitioned by key hash to files; per partition sorted by (key,
//! position) and grouped (distinct keys, first position); first positions ranked by a
//! distribution by position (ids); endpoint records distributed by position and placed
//! (the mapped stream in input order). B builds no stored dictionary.
//! Both arms fold `mix(position, id)` over every endpoint: equal sums mean equal ids.

#![forbid(unsafe_code)]
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::too_many_lines,
    reason = "lab code"
)]

#[cfg(target_os = "linux")]
mod lab {
    use std::fs::File;
    use std::io::{self, BufWriter, Read, Write};
    use std::num::NonZeroUsize;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
    use std::time::Instant;

    use everygraph_core::{Budget, MemoryAccountant, MemoryKind, par};
    use everygraph_ingest::ids::{
        BuildOptions, Collector, ColumnType, IdOrder, Key, KeyKind, SAMPLE_SIZE, Scratch,
    };

    pub(crate) type BoxError = Box<dyn std::error::Error + Send + Sync>;

    static WRITTEN: AtomicU64 = AtomicU64::new(0);
    static READ: AtomicU64 = AtomicU64::new(0);

    struct Args {
        keys: String,
        edges: u64,
        nodes: u64,
        budget: u64,
        scratch: PathBuf,
        reps: u32,
        arms: String,
    }

    fn parse_bytes(s: &str) -> Result<u64, BoxError> {
        let (num, unit) = s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()));
        let shift = match unit {
            "" => 0,
            "M" => 20,
            "G" => 30,
            _ => return Err(format!("bad size {s}").into()),
        };
        Ok(num.parse::<u64>()? << shift)
    }

    fn parse_args() -> Result<Args, BoxError> {
        let mut a = Args {
            keys: "eth".into(),
            edges: 1 << 20,
            nodes: 1 << 15,
            budget: 4 << 30,
            scratch: PathBuf::from("."),
            reps: 1,
            arms: "AB".into(),
        };
        let mut it = std::env::args().skip(1);
        while let Some(flag) = it.next() {
            let v = it.next().ok_or("flag needs a value")?;
            match flag.as_str() {
                "--keys" => a.keys = v,
                "--edges" => a.edges = v.parse()?,
                "--nodes" => a.nodes = v.parse()?,
                "--budget" => a.budget = parse_bytes(&v)?,
                "--scratch" => a.scratch = v.into(),
                "--reps" => a.reps = v.parse()?,
                "--arms" => a.arms = v,
                _ => return Err(format!("unknown flag {flag}").into()),
            }
        }
        Ok(a)
    }

    fn splitmix(mut z: u64) -> u64 {
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn mix(pos: u64, id: u32) -> u64 {
        splitmix(pos.wrapping_mul(0x1000_0000_01B3) ^ u64::from(id))
    }

    const HEX: &[u8; 16] = b"0123456789abcdef";
    const SITES: [&str; 6] = [
        "https://twitter.com/",
        "https://www.instagram.com/",
        "https://github.com/",
        "https://www.facebook.com/profile/",
        "https://t.me/",
        "https://mastodon.social/@",
    ];

    /// The input: endpoint keys as text, computed on demand.
    struct Input {
        eth: bool,
        edges: u64,
        nodes: u64,
    }

    impl Input {
        fn node(&self, pos: u64) -> u64 {
            let e = pos / 2;
            if pos % 2 == 0 {
                ((u128::from(e) * u128::from(self.nodes)) / u128::from(self.edges)) as u64
            } else {
                let u = (splitmix(e ^ 0x7777) >> 11) as f64 / (1_u64 << 53) as f64;
                ((u * u * self.nodes as f64) as u64).min(self.nodes - 1)
            }
        }

        fn key<'b>(&self, pos: u64, out: &'b mut Vec<u8>) -> &'b [u8] {
            let v = self.node(pos);
            let i = ((u128::from(v) * 1_000_000_007 + 12_345) % u128::from(self.nodes)) as u64;
            out.clear();
            if self.eth {
                out.extend_from_slice(b"0x");
                for j in 0..3_u64 {
                    let w = splitmix(i ^ ((j + 1) << 56)).to_le_bytes();
                    for &x in &w[..if j == 2 { 4 } else { 8 }] {
                        out.push(HEX[usize::from(x >> 4)]);
                        out.push(HEX[usize::from(x & 15)]);
                    }
                }
            } else {
                out.extend_from_slice(SITES[(splitmix(i) % 6) as usize].as_bytes());
                out.extend_from_slice(b"user");
                out.extend_from_slice(i.to_string().as_bytes());
            }
            out
        }

        /// The normalized bytes the dictionary stores: 20 bytes for an address, the text
        /// otherwise.
        fn normalized<'b>(&self, text: &[u8], out: &'b mut Vec<u8>) -> &'b [u8] {
            out.clear();
            if self.eth {
                let d = |c: u8| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
                for p in text[2..].chunks_exact(2) {
                    out.push(d(p[0]) << 4 | d(p[1]));
                }
            } else {
                out.extend_from_slice(text);
            }
            out
        }
    }

    static ANON_PEAK: AtomicU64 = AtomicU64::new(0);

    fn rss_anon() -> u64 {
        let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        s.lines()
            .find_map(|l| l.strip_prefix("RssAnon:"))
            .and_then(|v| v.trim().trim_end_matches(" kB").trim().parse::<u64>().ok())
            .unwrap_or(0)
            << 10
    }

    /// Samples the anonymous resident memory every 10 ms (the kernel keeps no peak of it;
    /// VmHWM also counts the mapped scratch).
    fn start_sampler() {
        std::thread::spawn(|| {
            loop {
                ANON_PEAK.fetch_max(rss_anon(), Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        });
    }

    // ---- scratch for arm A, counted ----

    struct DirScratch {
        dir: PathBuf,
        next: AtomicU64,
    }

    struct DirWriter {
        file: File,
        path: PathBuf,
    }

    impl Write for DirWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let n = self.file.write(buf)?;
            WRITTEN.fetch_add(n as u64, Ordering::Relaxed);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.file.flush()
        }
    }

    impl Scratch for DirScratch {
        type Source = everygraph_io::MmapSource;
        type Writer = DirWriter;
        fn create(&self, purpose: &'static str) -> io::Result<DirWriter> {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            let path = self
                .dir
                .join(format!("a{i:08}-{}", purpose.replace(' ', "-")));
            Ok(DirWriter {
                file: File::create(&path)?,
                path,
            })
        }
        /// Mapped, as the product's job scratch does. Reads through the map are not
        /// counted: each sealed file counts once as read (a lower bound).
        fn seal(&self, w: DirWriter) -> io::Result<everygraph_io::MmapSource> {
            let DirWriter { file, path } = w;
            drop(file);
            let file = File::open(&path)?;
            READ.fetch_add(file.metadata()?.len(), Ordering::Relaxed);
            let source = everygraph_io::MmapSource::from_file(&file)?;
            std::fs::remove_file(&path)?;
            Ok(source)
        }
    }

    const CHUNK: u64 = 1 << 15; // edges per task of the input passes

    struct Outcome {
        n: u64,
        sum: u64,
        phase1_s: f64,
        phase2_s: f64,
        total_s: f64,
        ledger_peak: u64,
    }

    fn arm_a(args: &Args, input: &Input, budget: &Budget) -> Result<Outcome, BoxError> {
        let dir = args.scratch.join("a");
        std::fs::create_dir_all(&dir)?;
        let scratch = DirScratch {
            dir,
            next: AtomicU64::new(0),
        };
        let column = ColumnType::Utf8;
        let mut b = Vec::new();
        let sample: Vec<Vec<u8>> = (0..(SAMPLE_SIZE as u64).min(2 * args.edges))
            .map(|p| input.key(p, &mut b).to_vec())
            .collect();
        let kind = KeyKind::detect(column, sample.iter().map(|k| Key::Bytes(k)));
        let options = BuildOptions::default().with_order(IdOrder::Natural);
        let t0 = Instant::now();
        let collector = Collector::new(column, kind, &options, budget, &scratch)?;
        let chunks = args.edges.div_ceil(CHUNK) as usize;
        let res: Vec<Result<(), BoxError>> = par::map_ranges(chunks, NonZeroUsize::MIN, |r| {
            let mut w = collector.worker()?;
            let mut buf = Vec::with_capacity(96);
            let e0 = r.start as u64 * CHUNK;
            for pos in 2 * e0..2 * (e0 + CHUNK).min(args.edges) {
                w.add(pos, Key::Bytes(input.key(pos, &mut buf)))?;
            }
            Ok(())
        });
        res.into_iter().collect::<Result<(), _>>()?;
        let dict = collector.finish()?.build()?;
        let phase1_s = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let sums: Vec<Result<u64, String>> = par::map_ranges(chunks, NonZeroUsize::MIN, |r| {
            let mut buf = Vec::with_capacity(96);
            let e0 = r.start as u64 * CHUNK;
            let mut s = 0_u64;
            for pos in 2 * e0..2 * (e0 + CHUNK).min(args.edges) {
                let id = dict
                    .id_of_member(Key::Bytes(input.key(pos, &mut buf)))
                    .map_err(|e| e.to_string())?
                    .ok_or("missing")?;
                s = s.wrapping_add(mix(pos, id.get()));
            }
            Ok(s)
        });
        let mut sum = 0_u64;
        for s in sums {
            sum = sum.wrapping_add(s?);
        }
        let phase2_s = t1.elapsed().as_secs_f64();
        Ok(Outcome {
            n: u64::from(dict.len()),
            sum,
            phase1_s,
            phase2_s,
            total_s: t0.elapsed().as_secs_f64(),
            ledger_peak: budget.peak(),
        })
    }

    // ---- arm B: mapping by sorting ----

    /// Bytes reserved in the budget until dropped.
    struct Held<'a> {
        budget: &'a Budget,
        bytes: u64,
    }

    impl<'a> Held<'a> {
        fn new(budget: &'a Budget, bytes: u64) -> Result<Self, BoxError> {
            budget.try_reserve("lab sort arm", MemoryKind::Anonymous, bytes)?;
            Ok(Self { budget, bytes })
        }
    }

    impl Drop for Held<'_> {
        fn drop(&mut self) {
            self.budget
                .release("lab sort arm", MemoryKind::Anonymous, self.bytes);
        }
    }

    struct Files {
        writers: Vec<Mutex<(BufWriter<CountedFile>, u64)>>,
        paths: Vec<PathBuf>,
    }

    struct CountedFile(File);

    impl Write for CountedFile {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let n = self.0.write(buf)?;
            WRITTEN.fetch_add(n as u64, Ordering::Relaxed);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }

    impl Files {
        fn new(dir: &Path, prefix: &str, count: usize) -> Result<Self, BoxError> {
            let mut writers = Vec::with_capacity(count);
            let mut paths = Vec::with_capacity(count);
            for i in 0..count {
                let p = dir.join(format!("{prefix}{i:05}"));
                writers.push(Mutex::new((
                    BufWriter::with_capacity(64 << 10, CountedFile(File::create(&p)?)),
                    0,
                )));
                paths.push(p);
            }
            Ok(Self { writers, paths })
        }

        fn append(&self, i: usize, bytes: &[u8], records: u64) -> io::Result<()> {
            let mut g = self.writers[i].lock().expect("lock");
            g.1 += records;
            g.0.write_all(bytes)
        }

        /// Flushes every file and returns the record count of each.
        fn close(self) -> Result<(Vec<PathBuf>, Vec<u64>), BoxError> {
            let mut counts = Vec::with_capacity(self.writers.len());
            for w in self.writers {
                let (mut bw, c) = w.into_inner().expect("lock");
                bw.flush()?;
                counts.push(c);
            }
            Ok((self.paths, counts))
        }
    }

    fn read_file(path: &Path) -> Result<Vec<u8>, BoxError> {
        let mut f = File::open(path)?;
        let len = f.metadata()?.len() as usize;
        let mut v = Vec::with_capacity(len);
        f.read_to_end(&mut v)?;
        READ.fetch_add(len as u64, Ordering::Relaxed);
        std::fs::remove_file(path)?;
        Ok(v)
    }

    fn arm_b(args: &Args, input: &Input, budget: &Budget) -> Result<Outcome, BoxError> {
        let dir = args.scratch.join("b");
        std::fs::create_dir_all(&dir)?;
        let threads = rayon_threads();
        let m = 2 * args.edges;
        let t0 = Instant::now();
        // Sizes from the first keys, as a product would sample them.
        let mut b1 = Vec::new();
        let mut b2 = Vec::new();
        let sample = 1 << 12;
        let avg_key = (0..sample.min(m))
            .map(|p| input.normalized(input.key(p, &mut b1), &mut b2).len() as u64)
            .sum::<u64>()
            / sample.min(m);
        // A task holds its file, a record index of 16 bytes each, and its outputs'
        // staging buffers: about 3x the file per thread at a time.
        let per_task = budget.available() / (threads as u64) / 4;
        let rec = avg_key + 1 + 8;
        let parts = (m * rec).div_ceil(per_task).next_power_of_two().max(1) as usize;
        let part_bits = parts.trailing_zeros();
        // Position buckets: each holds 12-byte records and a 4-byte id per position.
        let span = (per_task / 16).max(1 << 16);
        let pos_buckets = m.div_ceil(span) as usize;
        let _writers = Held::new(budget, ((parts + 2 * pos_buckets) * (64 << 10)) as u64)?;

        // Pass 1: endpoints to key partitions as [len u8][key][pos u64].
        let key_files = Files::new(&dir, "k", parts)?;
        let chunks = args.edges.div_ceil(CHUNK) as usize;
        let staging = (2 * CHUNK * (rec + 8 + 2)) * threads as u64;
        let held = Held::new(budget, staging)?;
        let res: Vec<Result<(), BoxError>> = par::map_ranges(chunks, NonZeroUsize::MIN, |r| {
            let (mut t, mut nb) = (Vec::with_capacity(96), Vec::with_capacity(96));
            let e0 = r.start as u64 * CHUNK;
            let range = 2 * e0..2 * (e0 + CHUNK).min(args.edges);
            let mut recs: Vec<(u32, u32)> = Vec::with_capacity(range.clone().count());
            let mut data = Vec::with_capacity(range.clone().count() * rec as usize);
            for pos in range {
                let k = input.normalized(input.key(pos, &mut t), &mut nb);
                let h = xxhash_rust::xxh3::xxh3_64(k);
                let p = if part_bits == 0 {
                    0
                } else {
                    (h >> (64 - part_bits)) as u32
                };
                recs.push((p, data.len() as u32));
                data.push(k.len() as u8);
                data.extend_from_slice(k);
                data.extend_from_slice(&pos.to_le_bytes());
            }
            recs.sort_unstable_by_key(|&(p, _)| p);
            let mut out = Vec::with_capacity(data.len());
            let mut i = 0;
            while i < recs.len() {
                let p = recs[i].0;
                out.clear();
                let mut c = 0;
                while i < recs.len() && recs[i].0 == p {
                    let at = recs[i].1 as usize;
                    let len = data[at] as usize;
                    out.extend_from_slice(&data[at..at + 1 + len + 8]);
                    i += 1;
                    c += 1;
                }
                key_files.append(p as usize, &out, c)?;
            }
            Ok(())
        });
        res.into_iter().collect::<Result<(), _>>()?;
        drop(held);
        let (key_paths, _) = key_files.close()?;
        let phase1_s = t0.elapsed().as_secs_f64();

        // Pass 2, per key partition: sort by (key, pos), group. Endpoint records go to
        // position buckets as [pos - base u32][gid u64]; each key's first position to
        // the distinct buckets as [pos - base u32][gid u64].
        let t1 = Instant::now();
        let ends = Files::new(&dir, "e", pos_buckets)?;
        let firsts = Files::new(&dir, "f", pos_buckets)?;
        let distinct_per_part: Vec<AtomicU32> = (0..parts).map(|_| AtomicU32::new(0)).collect();
        let res: Vec<Result<(), BoxError>> = par::map_ranges(parts, NonZeroUsize::MIN, |r| {
            let p = r.start;
            let size = std::fs::metadata(&key_paths[p])?.len();
            let records = size / rec.max(1) + 1;
            let _h = Held::new(
                budget,
                size + records * 16 + 2 * (pos_buckets as u64) * 4096,
            )?;
            let data = read_file(&key_paths[p])?;
            let mut idx: Vec<(u32, u64)> = Vec::with_capacity(records as usize);
            let mut at = 0;
            while at < data.len() {
                let len = data[at] as usize;
                let pos = u64::from_le_bytes(data[at + 1 + len..at + 9 + len].try_into()?);
                idx.push((at as u32, pos));
                at += 9 + len;
            }
            let key = |a: u32| {
                let a = a as usize;
                &data[a + 1..a + 1 + data[a] as usize]
            };
            idx.sort_unstable_by(|x, y| key(x.0).cmp(key(y.0)).then(x.1.cmp(&y.1)));
            let mut e_out: Vec<Vec<u8>> = vec![Vec::new(); pos_buckets];
            let mut f_out: Vec<Vec<u8>> = vec![Vec::new(); pos_buckets];
            let mut d: u64 = 0;
            let mut prev: Option<u32> = None;
            let emit = |files: &Files, outs: &mut Vec<Vec<u8>>, pos: u64, gid: u64| {
                let bkt = (pos / span) as usize;
                let o = &mut outs[bkt];
                o.extend_from_slice(&((pos % span) as u32).to_le_bytes());
                o.extend_from_slice(&gid.to_le_bytes());
                if o.len() >= 4096 - 12 {
                    files.append(bkt, o, (o.len() / 12) as u64)?;
                    o.clear();
                }
                Ok::<(), io::Error>(())
            };
            for &(a, pos) in &idx {
                if prev.is_none_or(|q| key(q) != key(a)) {
                    if prev.is_some() {
                        d += 1;
                    }
                    emit(&firsts, &mut f_out, pos, (p as u64) << 32 | d)?;
                    prev = Some(a);
                }
                emit(&ends, &mut e_out, pos, (p as u64) << 32 | d)?;
            }
            let n = if prev.is_some() { d + 1 } else { 0 };
            distinct_per_part[p].store(n as u32, Ordering::Relaxed);
            for (bkt, o) in e_out.iter().enumerate() {
                ends.append(bkt, o, (o.len() / 12) as u64)?;
            }
            for (bkt, o) in f_out.iter().enumerate() {
                firsts.append(bkt, o, (o.len() / 12) as u64)?;
            }
            Ok(())
        });
        res.into_iter().collect::<Result<(), _>>()?;
        let (end_paths, _) = ends.close()?;
        let (first_paths, first_counts) = firsts.close()?;

        // Pass 3: ids are the ranks of first positions; each bucket ranks its own after
        // the counts of the buckets before it.
        let n: u64 = first_counts.iter().sum();
        let _ids_mem = Held::new(budget, n * 4)?;
        let gid_to_id: Vec<Vec<AtomicU32>> = distinct_per_part
            .iter()
            .map(|c| {
                (0..c.load(Ordering::Relaxed))
                    .map(|_| AtomicU32::new(0))
                    .collect()
            })
            .collect();
        let mut base = Vec::with_capacity(pos_buckets);
        let mut acc = 0_u64;
        for c in &first_counts {
            base.push(acc);
            acc += c;
        }
        let res: Vec<Result<(), BoxError>> = par::map_ranges(pos_buckets, NonZeroUsize::MIN, |r| {
            let bkt = r.start;
            let size = std::fs::metadata(&first_paths[bkt])?.len();
            let _h = Held::new(budget, size * 2)?;
            let data = read_file(&first_paths[bkt])?;
            let mut v: Vec<(u32, u64)> = data
                .chunks_exact(12)
                .map(|c| {
                    (
                        u32::from_le_bytes(c[..4].try_into().expect("4")),
                        u64::from_le_bytes(c[4..].try_into().expect("8")),
                    )
                })
                .collect();
            v.sort_unstable_by_key(|x| x.0);
            for (rank, &(_, gid)) in v.iter().enumerate() {
                gid_to_id[(gid >> 32) as usize][(gid & 0xFFFF_FFFF) as usize]
                    .store((base[bkt] + rank as u64) as u32, Ordering::Relaxed);
            }
            Ok(())
        });
        res.into_iter().collect::<Result<(), _>>()?;

        // Pass 4: each position bucket places its ids and streams them in input order.
        let sums: Vec<Result<u64, BoxError>> =
            par::map_ranges(pos_buckets, NonZeroUsize::MIN, |r| {
                let bkt = r.start;
                let size = std::fs::metadata(&end_paths[bkt])?.len();
                let _h = Held::new(budget, size + span * 4)?;
                let data = read_file(&end_paths[bkt])?;
                let mut ids = vec![u32::MAX; span as usize];
                for c in data.chunks_exact(12) {
                    let off = u32::from_le_bytes(c[..4].try_into().expect("4")) as usize;
                    let gid = u64::from_le_bytes(c[4..].try_into().expect("8"));
                    ids[off] = gid_to_id[(gid >> 32) as usize][(gid & 0xFFFF_FFFF) as usize]
                        .load(Ordering::Relaxed);
                }
                let start = bkt as u64 * span;
                let mut s = 0_u64;
                for (i, &id) in ids.iter().enumerate().take((m - start).min(span) as usize) {
                    s = s.wrapping_add(mix(start + i as u64, id));
                }
                Ok(s)
            });
        let mut sum = 0_u64;
        for s in sums {
            sum = sum.wrapping_add(s?);
        }
        let phase2_s = t1.elapsed().as_secs_f64();
        eprintln!("B: {parts} key partitions, {pos_buckets} position buckets, span {span}");
        Ok(Outcome {
            n,
            sum,
            phase1_s,
            phase2_s,
            total_s: t0.elapsed().as_secs_f64(),
            ledger_peak: budget.peak(),
        })
    }

    fn rayon_threads() -> usize {
        std::env::var("RAYON_NUM_THREADS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(16)
    }

    fn load() -> String {
        std::fs::read_to_string("/proc/loadavg")
            .unwrap_or_default()
            .split_whitespace()
            .next()
            .unwrap_or("?")
            .to_string()
    }

    pub(crate) fn main() -> Result<(), BoxError> {
        let args = parse_args()?;
        let input = Input {
            eth: args.keys == "eth",
            edges: args.edges,
            nodes: args.nodes,
        };
        start_sampler();
        for rep in 0..args.reps {
            for arm in args.arms.chars() {
                let budget = Budget::new(args.budget).with_pages(everygraph_io::PAGES);
                WRITTEN.store(0, Ordering::Relaxed);
                READ.store(0, Ordering::Relaxed);
                ANON_PEAK.store(rss_anon(), Ordering::Relaxed);
                let load_before = load();
                let o = match arm {
                    'A' => arm_a(&args, &input, &budget)?,
                    _ => arm_b(&args, &input, &budget)?,
                };
                let m = 2 * args.edges;
                println!(
                    "{{\"arm\":\"{arm}\",\"rep\":{rep},\"keys\":\"{}\",\"endpoints\":{m},\"n\":{},\"budget\":{},\"threads\":{},\"sum\":\"{:016x}\",\"phase1_s\":{:.2},\"phase2_s\":{:.2},\"total_s\":{:.2},\"ledger_peak\":{},\"anon_peak\":{},\"scratch_written\":{},\"scratch_read\":{},\"written_per_edge\":{:.2},\"load\":\"{load_before}-{}\"}}",
                    args.keys,
                    o.n,
                    args.budget,
                    rayon_threads(),
                    o.sum,
                    o.phase1_s,
                    o.phase2_s,
                    o.total_s,
                    o.ledger_peak,
                    ANON_PEAK.load(Ordering::Relaxed),
                    WRITTEN.load(Ordering::Relaxed),
                    READ.load(Ordering::Relaxed),
                    WRITTEN.load(Ordering::Relaxed) as f64 / args.edges as f64,
                    load(),
                );
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn main() -> Result<(), lab::BoxError> {
    lab::main()
}

#[cfg(not(target_os = "linux"))]
fn main() {}
