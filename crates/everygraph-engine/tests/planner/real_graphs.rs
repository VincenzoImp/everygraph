use super::*;

/// This machine, as `everygraph_io` probes it, with the storage of `dir`.
fn probed(dir: &std::path::Path) -> Machine {
    use everygraph_core::MemoryProbe;
    let hardware = std::thread::available_parallelism().unwrap();
    Machine {
        cores: everygraph_io::physical_cores(),
        hardware_threads: hardware,
        memory: everygraph_io::SystemMemoryProbe::new().probe().ok(),
        storage: everygraph_io::storage(dir),
        pages: everygraph_io::PAGES.rounding(),
    }
}

/// Exploratory, on the graphs of the dataset registry: what each operation reserves
/// against what its plan names, and the iterations `PageRank` runs. Both are counts that
/// do not depend on the machine's load.
#[test]
#[ignore = "reads export/lj and export/orkut under $EVERYGRAPH_DATA; run under a memory limit"]
fn the_plan_bounds_what_runs_reserve_on_real_graphs() {
    let data = std::path::PathBuf::from(std::env::var("EVERYGRAPH_DATA").unwrap());
    let words = |path: std::path::PathBuf, width: usize| -> Vec<u64> {
        let bytes = std::fs::read(path).unwrap();
        bytes
            .chunks_exact(width)
            .map(|c| c.iter().rev().fold(0, |x, &b| x << 8 | u64::from(b)))
            .collect()
    };
    for name in ["lj", "orkut"] {
        let dir = data.join("export").join(name);
        let offsets = words(dir.join("offsets.u64"), 8);
        let targets = words(dir.join("targets.u32"), 4)
            .into_iter()
            .map(|t| t as u32)
            .collect();
        let s = Stored::new(offsets, targets, false);
        let force = Force {
            threads: Some(threads(16)),
            ..Force::default()
        };
        // A session builds the raw copy when asked, then reads it.
        let bfs = search(0, None, "out");
        let mut session = Session::new();
        let mut first = None;
        let raw = Force {
            tier: Some(Tier::Raw),
            ..force
        };
        for (run, force) in [force, raw, force].into_iter().enumerate() {
            let (plan, out, peak) = planned(&s, &bfs, 8 << 30, force, &mut session);
            let out = out.unwrap();
            assert_eq!(*first.get_or_insert_with(|| out.clone()), out);
            eprintln!(
                "{name} bfs run {run}: {:?}, builds {}, reserved {peak} of {}",
                plan.tier(),
                plan.builds(Representation::Raw),
                plan.peak_bytes()
            );
        }
        for op in operations(s.nodes()) {
            let (plan, out, peak) = planned(&s, &op, PLENTY, force, &mut Session::new());
            // Strong components: an undirected graph has no direction to use.
            if op.needs(false).is_err() {
                let r = plan.refusal().map(|r| r.error);
                assert_eq!(r, Some("Unsupported"), "{name} {}", op.name());
                assert!(matches!(out, Err(RunError::Refused(_))) && peak == 0);
                continue;
            }
            assert!(
                out.is_ok() && peak <= plan.peak_bytes(),
                "{name} {}",
                op.name()
            );
            let out = out.unwrap();
            let iterations = out[0];
            // The other choices give the same bits, on a graph of the registry too.
            for (tier, regime, t) in [
                (Tier::Raw, Regime::InMemory, 3),
                (Tier::Compressed, Regime::Mapped, 5),
            ] {
                let other = Force {
                    tier: Some(tier),
                    regime: Some(regime),
                    threads: Some(threads(t)),
                    ..Force::default()
                };
                let got = planned(&s, &op, PLENTY, other, &mut Session::new()).1;
                assert!(
                    got.unwrap() == out || !op.deterministic(),
                    "{name} {} {tier:?} {regime:?}",
                    op.name()
                );
            }
            if name == "orkut" && op.name() == "pagerank" {
                let probed = probed(&dir);
                for budget in [None, Some((50_000_000, Origin::Argument))] {
                    let r = Request {
                        memory: budget,
                        ..Request::default()
                    };
                    let plan = planner::plan(&op, &s.graph(), &probed, &r).unwrap();
                    eprintln!("{plan:?}\n{}\n", plan.to_json());
                }
            }
            eprintln!(
                "{name} {:10} {:?} planned {:>12} reserved {:>12} ({:.2}) iterations {iterations}",
                op.name(),
                op.parameters(),
                plan.peak_bytes(),
                peak,
                peak as f64 / plan.peak_bytes() as f64,
            );
        }
    }
}

/// Exploratory, on the twitter-2010 graph file (1.47 B entries): a forced raw copy of
/// its out-lists fits the budget, and its parts each hold at most one segment of
/// targets (`Raw::PART_ENTRIES`, ADR 0002). The plan reads the file's statistics.
#[test]
#[ignore = "opens twitter-2010/twitter-2010.eg under $EVERYGRAPH_DATA (6 GB, mapped); run under a memory limit"]
fn twitter_plans_a_raw_copy_in_parts_of_one_segment() {
    let data = std::path::PathBuf::from(std::env::var("EVERYGRAPH_DATA").unwrap());
    let path = data.join("twitter-2010/twitter-2010.eg");
    let memory = Memory::unlimited();
    let file =
        everygraph_ingest::graph::Graph::open(MmapSource::open(&path).unwrap(), &memory).unwrap();
    let index = file.index();
    let offsets: Vec<u64> = (0..=index.nodes())
        .map(|v| index.entry_offset(everygraph_core::NodeId::new(v)).get())
        .collect();
    let parts = Raw::parts(&offsets).unwrap();
    for r in &parts {
        let entries = offsets[r.end as usize] - offsets[r.start as usize];
        assert!(entries <= Raw::PART_ENTRIES, "{r:?}: {entries} entries");
    }
    let graph = view(&file, std::fs::metadata(&path).unwrap().len());
    assert_eq!(graph.entries, *offsets.last().unwrap());
    let bfs = search(0, None, "out");
    let budget = 16 << 30;
    for tier in [None, Some(Tier::Raw)] {
        let force = Force {
            tier,
            ..Force::default()
        };
        let r = Request {
            threads: Some((threads(16), Origin::Argument)),
            ..request(budget, force)
        };
        let plan = planner::plan(&bfs, &graph, &machine(), &r).unwrap();
        eprintln!(
            "twitter bfs, tier {tier:?}: {:?}, builds {}, peak {}",
            plan.tier(),
            plan.builds(Representation::Raw),
            plan.peak_bytes()
        );
        assert_eq!(plan.tier(), tier.unwrap_or(Tier::Compressed));
        assert!(plan.fits() && plan.peak_bytes() <= budget);
    }
    eprintln!("twitter raw copy: {} parts", parts.len());
}
