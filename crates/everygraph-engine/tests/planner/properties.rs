use super::*;

// ---- Properties on synthetic counts ---------------------------------------------------

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// The plan is monotone at every budget: once it fits, it fits at every budget above,
    /// and every refusal below names the same smallest budget S, at which it fits and at
    /// S − 1 not. The holders of each stage add up to the stage, and the largest stage is
    /// the plan's peak at the least, as planned and at the most.
    #[test]
    fn plans_on_synthetic_counts_are_monotone_and_add_up(
        g in counts(),
        pick in any::<prop::sample::Index>(),
        steps in prop::collection::vec(0..4096_u64, 1..12),
    ) {
        let ops = operations(g.nodes);
        let op = &ops[pick.index(ops.len())];
        let plan = |b| planner::plan(op, &g, &machine(), &request(b, Force::default())).unwrap();
        let named = match plan(1).refusal() {
            Some(Refusal { shortfall: Some(s), .. }) => s.smallest_budget_bytes,
            Some(_) => return Ok(()),
            None => Some(1),
        };
        if let Some(s) = named {
            prop_assert!(plan(s).fits(), "{} at its smallest budget {s}", op.name());
            if s > 1 {
                let below = plan(s - 1);
                let r = below.refusal().and_then(|r| r.shortfall.as_ref());
                prop_assert_eq!(r.map(|r| r.smallest_budget_bytes), Some(Some(s)));
            }
        }
        let scale = named.unwrap_or_else(|| plan(1).peak_bytes()).max(1);
        let mut budgets: Vec<u64> = steps.iter().map(|x| scale / 1024 * x + 1).collect();
        budgets.sort_unstable();
        let mut fitted = false;
        for b in budgets {
            let p = plan(b);
            prop_assert!(!fitted || p.fits(), "{} fits, then not at {b}", op.name());
            fitted = p.fits();
            prop_assert!(!fitted || p.peak_bytes() <= b);
            if let Some(r) = p.refusal().and_then(|r| r.shortfall.as_ref()) {
                prop_assert_eq!(r.smallest_budget_bytes, named);
            }
            for stage in p.stages() {
                let least: u64 = stage.holders.iter().map(|h| h.least).sum();
                let most: Option<u64> = stage.holders.iter().map(|h| h.most).sum();
                prop_assert_eq!((least, most), (stage.least(), stage.most()));
                prop_assert!(least <= stage.bytes && most.is_none_or(|m| stage.bytes <= m));
            }
            let stages = p.stages().iter();
            prop_assert_eq!(Some(p.least_bytes()), stages.clone().map(Stage::least).max());
            prop_assert_eq!(Some(p.peak_bytes()), stages.clone().map(|s| s.bytes).max());
            let high = stages.map(Stage::most).collect::<Option<Vec<u64>>>();
            prop_assert_eq!(p.high_bytes(), high.and_then(|h| h.into_iter().max()));
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// The obvious choice (ADR 0031, step 2) on synthetic counts and machine figures. A
    /// plan that fits is in memory exactly when its holders fit and its data part S is in
    /// memory: a graph never written, or S ≤ M, where M = min(machine available, limit
    /// available) − the ledger's use elsewhere − the in-memory plan's peak; each figure
    /// counts the cached bytes once, so what the page cache holds does not decide alone. A streamed plan reads direct exactly when M of its own
    /// peak is less than S and the page cache does not hold S. The thread count of a plan
    /// that fits never falls as the budget rises, so the switch to in memory keeps it.
    #[test]
    fn the_obvious_choice_follows_the_page_cache_beside_the_run(
        g in counts(),
        pick in any::<prop::sample::Index>(),
        steps in prop::collection::vec(0..4096_u64, 1..12),
        figures in (0..4096_u64, prop::option::of(0..4096_u64), 0..=1024_u64, 0..64_u64),
        written in any::<bool>(),
    ) {
        let ops = operations(g.nodes);
        let op = &ops[pick.index(ops.len())];
        let (available, left, share, elsewhere) = figures;
        let unknown = planner::plan(op, &g, &machine(), &request(1, Force::default())).unwrap();
        let scale = unknown.peak_bytes().max(1);
        let unit = scale.saturating_add(g.data_bytes) / 2048;
        let cached = g.data_bytes / 1024 * share;
        let g = Graph {
            stored: written.then_some(planner::Stored { cached: Some(cached), direct: Ok(()) }),
            ..g
        };
        let left = left.map(|l| unit * l);
        let memory = SystemMemory::new(u64::MAX, unit * available, left.map(|_| u64::MAX), left);
        let m = Machine { memory: Some(memory), ..machine() };
        let elsewhere = unit * elsewhere;
        let free = |peak: u64| {
            let room = left.map_or(memory.machine_available, |l| memory.machine_available.min(l));
            room.saturating_sub(elsewhere.saturating_add(peak))
        };
        let plan = |b, force| {
            let request = Request { elsewhere, ..request(b, force) };
            planner::plan(op, &g, &m, &request).unwrap()
        };
        let mut budgets: Vec<u64> = steps.iter().map(|x| scale / 1024 * x + 1).collect();
        budgets.sort_unstable();
        let mut threads = NonZeroUsize::MIN;
        for b in budgets {
            let p = plan(b, Force::default());
            if !p.fits() {
                continue;
            }
            prop_assert!(p.threads() >= threads, "{} at {b}: threads fell", op.name());
            threads = p.threads();
            if p.kept() || p.tier() != Tier::Compressed {
                continue;
            }
            prop_assert!(p.peak_bytes() <= b);
            let data = json(&p.to_json())["regime"]["working_bytes"].as_u64().unwrap();
            let held = Force {
                regime: Some(Regime::InMemory),
                threads: Some(p.threads()),
                ..Force::default()
            };
            let held = plan(b, held).peak_bytes();
            let resident = !written || data <= free(held);
            prop_assert_eq!(
                p.regime() == Regime::InMemory,
                resident && held <= b,
                "{} at {}: {:?}", op.name(), b, p
            );
            if p.regime() == Regime::Streamed {
                let direct = free(p.peak_bytes()) < data && cached < data;
                prop_assert_eq!(p.read_mode() == ReadMode::Direct, direct, "{:?}", p);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// The default budget (P-11) on synthetic counts and machine figures. With figures it
    /// is the rule of `SystemMemory::default_budget` on the threads the plan would take
    /// with no limit. With none it is the smallest budget that fits on those threads: the
    /// plan fits wherever the plan with no limit does and keeps its threads, a byte less
    /// does not fit on them, a written graph with edges is never planned in memory, and
    /// a graph never written is.
    #[test]
    fn the_default_budget_follows_the_figures_or_is_the_smallest_that_fits(
        g in counts(),
        pick in any::<prop::sample::Index>(),
        figures in (1..=u64::MAX, any::<u64>(), prop::option::of(any::<u64>()), any::<u64>()),
        commit in prop::option::of(any::<u64>()),
        written in any::<bool>(),
        elsewhere in 0..=1_u64 << 40,
    ) {
        let ops = operations(g.nodes);
        let op = &ops[pick.index(ops.len())];
        let g = Graph {
            stored: written.then_some(planner::Stored { cached: Some(0), direct: Ok(()) }),
            ..g
        };
        let plan = |m: &Machine, memory: Option<u64>, force| {
            let request = Request {
                memory: memory.map(|b| (b, Origin::Argument)),
                elsewhere,
                force,
                ..Request::default()
            };
            planner::plan(op, &g, m, &request).unwrap()
        };
        let unlimited = plan(&machine(), Some(u64::MAX), Force::default());
        let first = unlimited.threads();

        let (total, available, limit, left) = figures;
        let memory = SystemMemory::new(total, available % total, limit, limit.map(|l| left % l.max(1)));
        let memory = commit.map_or(memory, |c| memory.with_commit(c));
        let known = Machine { memory: Some(memory), ..machine() };
        let p = plan(&known, None, Force::default());
        prop_assert_eq!(p.budget(), memory.default_budget(first.get()), "{:?}", memory);
        prop_assert!(p.budget() <= memory.available());
        prop_assert!(p.threads() <= first);

        let p = plan(&machine(), None, Force::default());
        prop_assert_eq!(p.budget(), unlimited.peak_bytes());
        prop_assert_eq!(p.threads(), first, "{:?}", p);
        prop_assert_eq!(p.fits(), unlimited.fits(), "{:?}", p);
        if p.fits() {
            prop_assert!(p.peak_bytes() <= p.budget(), "{:?}", p);
            let fixed = Force { threads: Some(first), ..Force::default() };
            let below = plan(&machine(), Some(p.budget() - 1), fixed);
            prop_assert!(!below.fits(), "{} fits a byte below its default: {:?}", op.name(), below);
            let data = json(&p.to_json())["regime"]["working_bytes"].as_u64().unwrap();
            if !p.kept() && p.tier() == Tier::Compressed {
                prop_assert_eq!(p.regime() == Regime::InMemory, !written || data == 0, "{:?}", p);
            }
        }
    }
}

/// No figure saturates at 2^32 − 1 nodes and 2^40 entries: each plan's least, peak and
/// high are far below 2^64, and above those of a graph of half the counts.
#[test]
fn plans_do_not_saturate_at_the_largest_counts() {
    for directed in [false, true] {
        let large = counted_graph(u32::MAX, 1 << 40, u32::MAX, directed, true);
        let half = counted_graph(u32::MAX / 2, 1 << 39, u32::MAX / 2, directed, true);
        for op in operations(u32::MAX) {
            let plan = |g: &Graph| {
                planner::plan(&op, g, &machine(), &request(1, Force::default())).unwrap()
            };
            let (p, q) = (plan(&large), plan(&half));
            if p.refusal().is_some_and(|r| r.error == "Unsupported") {
                continue;
            }
            let what = format!("{} {:?} directed {directed}", op.name(), op.parameters());
            assert_eq!(p.bounded(), q.bounded(), "{what}");
            let highs = p.high_bytes().zip(q.high_bytes());
            let pairs = [
                (p.least_bytes(), q.least_bytes()),
                (p.peak_bytes(), q.peak_bytes()),
            ];
            for (a, b) in pairs.into_iter().chain(highs) {
                assert!(a < 1 << 60 && a > b, "{what}: {a} against {b}");
            }
        }
    }
}
