use super::*;

// ---- Builds -------------------------------------------------------------------------

/// The input of a build of `rows` random rows of `nodes` identifiers, read in blocks of
/// `block` bytes, and its text.
fn build_input(rows: u64, nodes: u64, block: usize, directed: bool) -> (Vec<u8>, BuildInput) {
    build_keys(rows, nodes, block, directed, "")
}

/// How a build ends, run as the command line runs it: planned, admitted into a process
/// ledger of its budget, and decided at its cut.
#[derive(Debug, PartialEq, Eq)]
enum Built {
    /// It completed, with the graph's bytes.
    Done(Vec<u8>),
    /// Refused before any work.
    Before,
    /// Refused at its cut.
    AtCut(Named),
    /// A reservation was refused before the cut, or after it before the transposition.
    Failed(String),
    /// A reservation was refused once the transposition had begun.
    Transposing(String),
}

/// What a refusal at the cut names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Named {
    /// The budget it names on the build's threads.
    needs: u64,
    /// Whether that budget is the exact smallest (`smallest_budget_bytes`).
    exact: bool,
    /// The budget it names on one thread, when it names one apart.
    one: Option<u64>,
}

/// The claim of a build, which notes when the transposition begins: it reserves the
/// out-adjacency it reads.
struct Noted {
    claim: Arc<Budget>,
    transposing: AtomicBool,
}

impl MemoryAccountant for Noted {
    fn try_reserve(
        &self,
        purpose: &'static str,
        kind: MemoryKind,
        bytes: u64,
    ) -> Result<(), InsufficientBudget> {
        if purpose == "out-adjacency" {
            self.transposing.store(true, Ordering::Relaxed);
        }
        self.claim.try_reserve(purpose, kind, bytes)
    }

    fn release(&self, purpose: &'static str, kind: MemoryKind, bytes: u64) {
        self.claim.release(purpose, kind, bytes);
    }

    fn available(&self) -> u64 {
        self.claim.available()
    }

    fn pages(&self) -> Pages {
        self.claim.pages()
    }

    fn trim_claim(&self, bytes: u64) {
        self.claim.trim_claim(bytes);
    }
}

/// The progress of a build that, once the build's claim is lowered at its cut, gives
/// all the process's ledger has left to another call: the build then has only the plan
/// of what it counted. At the cut it also calls `at_cut` with what was counted.
struct Rival<'a> {
    checkpoint: &'a planner::Checkpoint<'a>,
    root: &'a Arc<Budget>,
    at_cut: &'a (dyn Fn(&everygraph_ingest::build::Cut<'_>) + Sync),
    other: OnceLock<Budget>,
}

impl everygraph_ingest::build::Progress for Rival<'_> {
    fn checkpoint(
        &self,
        cut: &everygraph_ingest::build::Cut<'_>,
    ) -> Result<everygraph_ingest::build::MappedRows, InsufficientBudget> {
        (self.at_cut)(cut);
        let rows = self.checkpoint.checkpoint(cut)?;
        let left = self.root.available();
        let other = Budget::within(self.root, left, left).expect("what the ledger has left");
        assert!(self.other.set(other).is_ok(), "one cut");
        Ok(rows)
    }
}

/// The build of `text`, read in blocks of `block` bytes, as `input` on `cores` threads
/// within `budget` ([`Built`]).
fn gated(text: &[u8], block: usize, input: &BuildInput, cores: usize, budget: u64) -> Built {
    gated_with(text, block, input, cores, budget, &|_| {})
}

/// [`gated`], calling `at_cut` at the cut ([`Rival`]).
fn gated_with(
    text: &[u8],
    block: usize,
    input: &BuildInput,
    cores: usize,
    budget: u64,
    at_cut: &(dyn Fn(&everygraph_ingest::build::Cut<'_>) + Sync),
) -> Built {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    use everygraph_ingest::text::TextOptions;
    let m = Machine {
        cores: threads(cores),
        ..machine()
    };
    let plan = planner::build(input, &m, &request(budget, Force::default())).unwrap();
    if !plan.fits() {
        return Built::Before;
    }
    let root = planner::process_ledger(budget, Pages::HEAP).unwrap();
    let (plan, claim) = plan.admit(&root).unwrap();
    let noted = Arc::new(Noted {
        claim,
        transposing: AtomicBool::new(false),
    });
    let memory = Memory::new(noted.clone());
    let reader = open_with_chunk(MemorySource::new(text), &TextOptions::default(), block);
    let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
    let rival = Rival {
        checkpoint: &checkpoint,
        root: &root,
        at_cut,
        other: OnceLock::new(),
    };
    let built = par::with_threads(threads(cores), || {
        let sink = MemorySource::new(Vec::new());
        build(
            &reader.unwrap(),
            plan.options(),
            &memory,
            &MemoryScratch,
            sink,
            &rival,
        )
        .and_then(|unfinished| unfinished.commit(Provenance::default()))
        .map(|(sink, _)| sink.into_inner())
    })
    .unwrap();
    match (built, checkpoint.refusal()) {
        (Ok(bytes), None) => Built::Done(bytes),
        (Err(_), Some(refusal)) => {
            let doc = json(&refusal.to_json());
            check_schema("error:1", &doc);
            assert_eq!(doc["when"], "checkpoint");
            let needs = doc["needs_bytes"].as_u64().unwrap();
            let exact = !doc["smallest_budget_bytes"].is_null();
            if exact {
                assert_eq!(doc["smallest_budget_bytes"], needs);
            }
            let ways = &refusal.ways_forward;
            let one = (ways.len() == 2).then(|| ways[0].needs_bytes.unwrap());
            Built::AtCut(Named { needs, exact, one })
        }
        (Err(e), None) if noted.transposing.load(Ordering::Relaxed) => {
            Built::Transposing(e.to_string())
        }
        (Err(e), None) => Built::Failed(e.to_string()),
        (Ok(_), Some(refusal)) => panic!("a build that completed was refused: {refusal:?}"),
    }
}

/// Cases of the build properties: a few on every pull request, more where
/// `PROPTEST_CASES` says.
fn build_cases(default: u32) -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// A build is planned through the holders its own rules declare, stage by stage, each
    /// with the reserve of the build's threads, on the threads asked, and with the rows
    /// it maps only where it fits with them; it is refused, before any work, exactly when
    /// a stage at its least, with no rows mapped, does not fit. The refusal names
    /// the least of the whole build on one
    /// thread, with `--threads 1` where the build would take more, and the least on all
    /// its threads when the two round apart (P-14); the plan of each way fits. The holders
    /// of no bound give the plan none, so the refusal names no smallest budget.
    #[test]
    fn a_build_is_planned_through_its_own_holders(
        rows in 1_u64..20_000,
        nodes in 1_u64..50_000,
        block in 4_096_usize..65_536,
        directed: bool,
        cores in 1_usize..17,
        budget in 0_u64..(256 << 20),
    ) {
        use everygraph_ingest::build::needs;
        let (_, input) = build_input(rows, nodes, block, directed);
        let m = Machine { cores: threads(cores), ..machine() };
        let plan = planner::build(&input, &m, &request(budget, Force::default())).unwrap();
        prop_assert_eq!(plan.threads().get(), cores);
        // A stage's bytes: its holders, each at its least (the test's machine rounds no
        // pages), and the reserve of the threads beside them.
        let peak = |declared: &everygraph_ingest::build::BuildNeeds| {
            declared.stages.iter().map(|s| {
                let held: u64 = s.needs.iter().map(|n| n.least).sum();
                held + reserve(cores, 0, held)
            }).max().unwrap()
        };
        let kept = needs(&input.sample, plan.options(), everygraph_core::ledger_within(budget, cores, 0));
        let given_back = needs(&input.sample, plan.options(), 0);
        prop_assert_eq!(plan.fits(), peak(&given_back) <= budget);
        let declared = if peak(&kept) <= budget { kept } else { given_back };
        let names: Vec<&str> = plan.stages().iter().map(|s| s.name).collect();
        prop_assert_eq!(names, vec!["identifiers", "counting", "filling", "writing"]);
        for (stage, need) in plan.stages().iter().zip(&declared.stages) {
            let (outside, ledger) = stage.holders.split_last().unwrap();
            prop_assert_eq!(outside.name, "memory outside the ledger");
            let kept: Vec<_> = need.needs.iter().filter(|n| n.most != Some(0)).collect();
            prop_assert_eq!(ledger.len(), kept.len());
            for (h, n) in ledger.iter().zip(kept) {
                prop_assert_eq!((h.name, h.least, h.most, h.elastic), (n.name, n.least, n.most, n.elastic));
            }
            let planned: u64 = ledger.iter().map(planner::Holder::planned).sum();
            prop_assert_eq!(stage.bytes, planned + reserve(cores, 0, planned));
        }
        prop_assert!(!plan.bounded());
        let least = plan.peak_bytes();
        if !plan.fits() {
            let refusal = plan.refusal().unwrap();
            let doc = json(&refusal.to_json());
            check_schema("error:1", &doc);
            prop_assert_eq!(&doc["smallest_budget_bytes"], &Value::Null);
            // The least at its own budget, where the rows it maps once may be kept.
            let all = doc["needs_bytes"].as_u64().unwrap();
            prop_assert!(all >= least);
            let alone = Machine { cores: threads(1), ..m };
            let one = planner::build(&input, &alone, &request(0, Force::default())).unwrap();
            let one = json(&one.refusal().unwrap().to_json())["needs_bytes"].as_u64().unwrap();
            let ways = &refusal.ways_forward;
            let apart = cores > 1 && (one <= budget || planner::typed(one) != planner::typed(all));
            prop_assert_eq!(ways.len(), if apart { 2 } else { 1 }, "{:?}", ways);
            let on = |w: &planner::Way, cores| {
                let budget = w.needs_bytes.unwrap().max(budget);
                let m = Machine { cores: threads(cores), ..m };
                planner::build(&input, &m, &request(budget, Force::default())).unwrap()
            };
            if apart {
                let way = &ways[0];
                prop_assert_eq!(way.needs_bytes, Some(one));
                prop_assert!(way.command.ends_with("--threads 1"), "{}", way.command);
                prop_assert!(way.python.ends_with("threads=1)"), "{}", way.python);
                prop_assert!(on(way, 1).fits());
            }
            let way = ways.last().unwrap();
            prop_assert_eq!(way.needs_bytes, Some(all));
            prop_assert!(way.python.starts_with("eg.read(\"e.txt\", memory="), "{}", way.python);
            prop_assert!(on(way, cores).fits());
        }
    }
}

/// D27, refined: a build whose stages after its cut do not fit at the least its sample
/// allows is refused before any work, also where what it holds until its cut fits, since
/// its cut would refuse it with all its input read. From that least on it is admitted, and
/// holds its budget until its cut decides it: the budget is its peak's value and high
/// end (P-7, as a call admitted to its checkpoint).
#[test]
fn a_build_its_cut_would_refuse_is_refused_before_any_work() {
    // One block, whose index and spill buffers after the cut pass what the counting
    // holds before it.
    let (_, input) = build_input(100_000, 300_000, 4 << 20, false);
    let least = admitted_least(&input, 1);
    let m = Machine {
        cores: threads(1),
        ..machine()
    };
    let at = |budget| planner::build(&input, &m, &request(budget, Force::default())).unwrap();
    let below = at(least - 1);
    let to_cut = below.stages()[..2].iter().map(|s| s.bytes).max().unwrap();
    assert!(
        to_cut < least - 1,
        "what it holds until its cut fits: {to_cut} of {least}"
    );
    let refusal = json(&below.refusal().unwrap().to_json());
    assert!(refusal.get("when").is_none(), "{refusal}");
    assert_eq!(refusal["needs_bytes"], least);
    let plan = at(least);
    assert!(plan.fits());
    let [peak, ..] = plan.estimates();
    assert_eq!((peak.value, peak.high), (least, least));
    assert!(peak.low <= least);
}

/// The smallest budget a build of `input` on `cores` threads is admitted in.
fn admitted_least(input: &BuildInput, cores: usize) -> u64 {
    let m = Machine {
        cores: threads(cores),
        ..machine()
    };
    let admits = |b| {
        planner::build(input, &m, &request(b, Force::default()))
            .unwrap()
            .fits()
    };
    let mut admitted = 0_u64;
    let mut step = 1 << 32;
    while step > 0 {
        if !admits(admitted + step - 1) {
            admitted += step;
        }
        step /= 2;
    }
    admitted
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(build_cases(24)))]

    /// A build admitted before any work is decided at its cut (P-22): there it completes,
    /// or it is refused with `when: "checkpoint"` and a smallest budget S, the same at every
    /// budget below S that reaches the cut. At S and at any larger budget it completes,
    /// with the bytes of a build with no limit, in the plan of what it counted once another
    /// call holds the rest of the process's ledger; the least it names on one thread
    /// completes on one thread. At the cut, the plan of what was counted fits exactly the
    /// budgets from S on: none below, every one above, also where the rows the counting
    /// pass keeps mapped are kept at one budget and not at a smaller one (the larger
    /// inputs). Below the smallest budget that reaches the cut it is refused before any
    /// work, but where the sample has fewer identifiers than the input (several blocks, or
    /// text identifiers whose dictionary the sample gives at its least), or in the
    /// dictionary, a reservation before the cut may still be refused. With an
    /// in-adjacency to follow, whose transposition makes a cut of its own, the refusal
    /// names the least the out-adjacency needs and does not call it exact; at that least
    /// the build gets past the first cut, and may fail only once the transposition has
    /// begun.
    #[test]
    fn a_build_is_decided_at_its_cut_with_the_exact_smallest_budget(
        rows in prop_oneof![3 => 1_u64..20_000, 1 => 40_000_u64..300_000],
        nodes in 1_u64..300_000,
        block in prop_oneof![3 => 4_096_usize..65_536, 1 => 65_536_usize..(4 << 20)],
        (directed, in_adjacency) in (any::<bool>(), any::<bool>()),
        text_keys: bool,
        cores in 1_usize..9,
        (between, above) in (0_u64..1_000, 0_u64..(4 << 20)),
    ) {
        use everygraph_ingest::build::{Silent, build};
        use everygraph_ingest::hooks::open_with_chunk;
        use everygraph_ingest::ids::MemoryScratch;
        use everygraph_ingest::text::TextOptions;
        let (text, mut input) = build_keys(rows, nodes, block, directed, if text_keys { "n" } else { "" });
        input.options.in_adjacency = in_adjacency;
        let follows = directed && in_adjacency;
        let m = Machine { cores: threads(cores), ..machine() };
        let admitted = admitted_least(&input, cores);
        prop_assert_eq!(gated(&text, block, &input, cores, admitted - 1), Built::Before);
        let undercounted = input.sample.blocks > 1 || text_keys;
        let mut reach = admitted;
        // What the plan of what was counted says at the cut, budget by budget.
        let swept: Mutex<Vec<(u64, bool)>> = Mutex::new(Vec::new());
        let named = loop {
            let sweep = |cut: &everygraph_ingest::build::Cut<'_>| {
                let plan = planner::build(&input, &m, &request(reach, Force::default())).unwrap();
                let at = |b: u64| {
                    let plan = planner::build(&input, &m, &request(b, Force::default())).unwrap();
                    plan.counted(cut).fits()
                };
                let s = plan.counted(cut).refusal().map_or(reach, |r| {
                    r.shortfall.as_ref().unwrap().needs_bytes
                });
                let mut points: Vec<u64> = (0..=128).map(|i| reach + (s + (4 << 20) - reach) * i / 128).collect();
                points.extend([s - 1, s, s + 1]);
                points.retain(|&b| b >= reach);
                *swept.lock().unwrap() = points.into_iter().map(|b| (b, at(b))).collect();
            };
            match gated_with(&text, block, &input, cores, reach, &sweep) {
                Built::AtCut(named) => break Some(named),
                Built::Done(..) => break None,
                // Past the first cut, in the transposition, whose own cut is not planned.
                Built::Transposing(..) if follows => break None,
                Built::Transposing(e) => prop_assert!(false, "transposed without an in-adjacency: {}", e),
                Built::Failed(e) => {
                    let dictionary = e.contains("id dictionary");
                    prop_assert!(undercounted || dictionary, "refused before the cut at {}: {}", reach, e);
                    reach += 1 << 16;
                }
                Built::Before => prop_assert!(false, "{} admitted, then not", reach),
            }
        };
        let least = named.map_or(reach, |n| n.needs);
        // The plan of what was counted fits from S on, and nowhere below that the build
        // reaches its cut.
        for &(b, fits) in swept.lock().unwrap().iter() {
            prop_assert_eq!(fits, b >= least, "at {} the counted plan fits: {}; S = {}", b, fits, least);
        }
        if follows {
            // The out-adjacency's least, not called exact; the transposition's own cut is
            // not planned yet, and may still be refused once it has begun.
            prop_assert!(named.is_none_or(|n| !n.exact), "{:?}", named);
            let at = gated(&text, block, &input, cores, least);
            prop_assert!(matches!(at, Built::Done(..) | Built::Transposing(..)), "at {}: {:?}", least, at);
            return Ok(());
        }
        prop_assert!(named.is_none_or(|n| n.exact), "{:?}", named);
        let bytes = match gated(&text, block, &input, cores, least) {
            Built::Done(bytes) => bytes,
            other => return Err(TestCaseError::fail(format!("at {least}: {other:?}"))),
        };
        let reader = open_with_chunk(MemorySource::new(&text[..]), &TextOptions::default(), block);
        let options = *planner::build(&input, &m, &request(least, Force::default())).unwrap().options();
        let unlimited = par::with_threads(threads(cores), || {
            build(&reader.unwrap(), &options, &Memory::unlimited(), &MemoryScratch, MemorySource::new(Vec::new()), &Silent)
                .and_then(|u| u.commit(Provenance::default()))
                .map(|(sink, _)| sink.into_inner())
        }).unwrap().unwrap();
        prop_assert!(bytes == unlimited, "the graph differs from the one built with no limit");
        let larger = gated(&text, block, &input, cores, least + above);
        prop_assert!(matches!(larger, Built::Done(..)), "at {} + {}: {:?}", least, above, larger);
        if let Some(named) = named {
            // The same S; the least on one thread rests on the dictionary's working set,
            // which follows the budget.
            for b in [least - 1, reach + (least - reach) * between / 1_000] {
                let at = gated(&text, block, &input, cores, b);
                prop_assert!(matches!(at, Built::AtCut(n) if n.needs == least && n.exact), "at {}: {:?}", b, at);
            }
            if let Some(one) = named.one {
                let alone = gated(&text, block, &input, 1, one);
                prop_assert!(matches!(alone, Built::Done(..)), "1 thread at {}: {:?}", one, alone);
            }
        }
    }
}

/// A budget above the machine is a usage error (P-16); where the system reports no
/// memory figure the default is the least the build needs.
#[test]
fn a_build_takes_the_budget_the_machine_allows() {
    let (_, input) = build_input(1_000, 100, 4_096, false);
    let mut m = machine();
    let default = planner::build(&input, &m, &Request::default()).unwrap();
    assert!(default.fits());
    assert_eq!(default.budget(), default.peak_bytes());
    m.memory = Some(SystemMemory::new(1 << 30, 1 << 29, None, None));
    let refused = planner::build(&input, &m, &request(2 << 30, Force::default())).unwrap_err();
    assert_eq!(refused.error, "UsageError");
    check_schema("error:1", &json(&refused.to_json()));
    let default = planner::build(&input, &m, &Request::default()).unwrap();
    assert_eq!(default.budget(), m.memory.unwrap().default_budget(16));
}

/// A build is admitted by one reservation of its budget, less the process's part of the
/// reserve, from the process's ledger; another build that the ledger cannot hold is
/// planned again in what is left, and runs on that plan or is refused before any work.
/// At its cut the claim is lowered to the plan of what the build counted, and the
/// ledger has the rest for other calls. A build that ran gives the ledger back all it
/// held, and makes the graph it makes with no limit.
#[test]
fn a_build_is_admitted_in_one_reservation_and_gives_it_back() {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::ids::MemoryScratch;
    use everygraph_ingest::text::{TextOptions, TextReader};
    let (text, mut input) = build_input(20_000, 5_000, 16_384, true);
    // Without the in-adjacency, whose transposition takes what the budget leaves.
    input.options.in_adjacency = false;
    let m = machine();
    // Budgets in multiples of the least the build is admitted in, whatever it counts.
    let least = admitted_least(&input, m.cores.get());
    let root = planner::process_ledger(5 * least, Pages::HEAP).unwrap();
    let plan = planner::build(&input, &m, &request(3 * least, Force::default())).unwrap();
    let (admitted, budget) = plan.admit(&root).unwrap();
    assert_eq!(root.used(), 3 * least);
    // Another build: what is left is less than its budget.
    let (second, small) = plan.admit(&root).unwrap();
    assert!(second.budget() < plan.budget() && second.fits());
    assert_eq!(root.used(), 3 * least + second.budget() - PROCESS_RESERVE);
    drop(small);
    // A ledger that another call leaves half the least: refused before any work.
    let tight = planner::process_ledger(2 * least, Pages::HEAP).unwrap();
    let busy = Budget::within(&tight, 1 << 30, 2 * least - least / 2 - PROCESS_RESERVE).unwrap();
    let within = planner::build(&input, &m, &request(2 * least, Force::default())).unwrap();
    assert!(within.admit(&tight).unwrap_err().refusal().is_some());
    drop(busy);
    let made = |memory: &Memory, progress: &dyn everygraph_ingest::build::Progress| {
        let reader = TextReader::open(MemorySource::new(&text[..]), &TextOptions::default());
        let sink = MemorySource::new(Vec::new());
        let unfinished = build(
            &reader.unwrap(),
            admitted.options(),
            memory,
            &MemoryScratch,
            sink,
            progress,
        )
        .unwrap();
        unfinished
            .commit(Provenance::default())
            .unwrap()
            .0
            .into_inner()
    };
    let memory = Memory::from(Arc::clone(&budget));
    let within = {
        let checkpoint = planner::Checkpoint::new(&admitted, &memory, &Silent);
        let within = made(&memory, &checkpoint);
        let counted = checkpoint.counted().expect("the build reached its cut");
        assert!(counted.fits() && counted.ahead_bytes() < admitted.budget());
        assert_eq!(root.used(), counted.ahead_bytes());
        within
    };
    drop((memory, budget));
    assert_eq!(root.used(), PROCESS_RESERVE);
    assert_eq!(within, made(&Memory::unlimited(), &Silent));
}

/// A build of one block, whose sample is its whole input, completes in a budget of
/// exactly the least its cut names, on one thread and on several, and is refused one byte
/// below it (P-22): the plan of what it counted holds the spill buffers the cut reserves.
/// Where that least is the cut's own, the build fails one byte below it without its
/// checkpoint too. The first input is the reviewer's of #689: 250,000 rows
/// `i i+1000000`, 500,000 nodes.
#[test]
fn a_single_block_build_completes_at_its_least_and_no_lower() {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::ids::MemoryScratch;
    let wide: Vec<u8> = (0..250_000_u64)
        .flat_map(|i| format!("{i} {}\n", i + 1_000_000).into_bytes())
        .collect();
    let block = 1 << 22;
    let (random, directed) = build_input(20_000, 5_000, block, true);
    let cases = [(wide, false), (random, directed.options.graph.directed)];
    for (text, directed) in cases {
        let reader = everygraph_ingest::hooks::open_with_chunk(
            MemorySource::new(&text[..]),
            &everygraph_ingest::text::TextOptions::default(),
            block,
        )
        .unwrap();
        let sample = everygraph_ingest::build::Sample::of(&reader)
            .unwrap()
            .unwrap();
        assert_eq!(sample.blocks, 1);
        let graph = everygraph_ingest::build::GraphOptions {
            directed,
            ..everygraph_ingest::build::GraphOptions::default()
        };
        for cores in [1, 8] {
            let mut options = everygraph_ingest::build::BuildOptions::new(graph, threads(cores));
            options.in_adjacency = false;
            let input = BuildInput {
                sample,
                options,
                python: String::new(),
            };
            let m = Machine {
                cores: threads(cores),
                ..machine()
            };
            let admits = |b| planner::build(&input, &m, &request(b, Force::default())).unwrap();
            let mut reach = 0_u64;
            let mut step = 1 << 32;
            while step > 0 {
                if !admits(reach + step - 1).fits() {
                    reach += step;
                }
                step /= 2;
            }
            let named = match gated(&text, block, &input, cores, reach) {
                Built::AtCut(named) => Some(named),
                Built::Done(..) => None,
                other => panic!("{cores} threads at {reach}: {other:?}"),
            };
            let least = match named {
                Some(named) => named.needs,
                None => reach,
            };
            let at = gated(&text, block, &input, cores, least);
            assert!(
                matches!(at, Built::Done(..)),
                "{cores} threads: {least}: {at:?}"
            );
            let below = gated(&text, block, &input, cores, least - 1);
            if least > reach {
                assert!(
                    matches!(below, Built::AtCut(n) if n.needs == least && n.exact),
                    "{cores} threads: {below:?}"
                );
                let ledger = everygraph_core::ledger_within(least - 1, cores, 0);
                let memory = Memory::from(Arc::new(Budget::new(ledger)));
                let sink = MemorySource::new(Vec::new());
                let options = *admits(least).options();
                let plain = par::with_threads(threads(cores), || {
                    build(&reader, &options, &memory, &MemoryScratch, sink, &Silent).map(|_| ())
                })
                .unwrap();
                assert!(plain.is_err(), "{cores} threads, {directed}: {}", least - 1);
            } else {
                assert_eq!(below, Built::Before, "{cores} threads");
            }
        }
    }
}

/// A build of `input` on `cores` threads, from the smallest budget it is admitted in up
/// to the first that reaches its cut: what its refusal there names, and that budget.
fn first_cut(text: &[u8], block: usize, input: &BuildInput, cores: usize) -> (Option<Named>, u64) {
    let mut reach = admitted_least(input, cores);
    loop {
        match gated(text, block, input, cores, reach) {
            Built::AtCut(named) => return (Some(named), reach),
            Built::Done(..) | Built::Transposing(..) => return (None, reach),
            Built::Failed(..) => reach += 1 << 16,
            Built::Before => panic!("{reach} admitted, then not"),
        }
    }
}

/// The stages of a build in which it holds the rows its counting pass maps: that pass,
/// and the one after the cut that sends the items to their buckets.
const MAPPING: [&str; 2] = ["counting", "filling"];

/// Whether a build of `input` on `cores` threads within `budget` holds mapped rows in
/// each stage of [`MAPPING`], as the plan of what `cut` counts says.
fn keeps_rows(
    input: &BuildInput,
    cores: usize,
    budget: u64,
    cut: &everygraph_ingest::build::Cut<'_>,
) -> [bool; 2] {
    let m = Machine {
        cores: threads(cores),
        ..machine()
    };
    let plan = planner::build(input, &m, &request(budget, Force::default())).unwrap();
    let counted = plan.counted(cut);
    MAPPING.map(|name| {
        counted
            .stages()
            .iter()
            .filter(|s| s.name == name)
            .any(|s| s.holders.iter().any(|h| h.name == "mapped rows"))
    })
}

/// The build of `text` within `budget` ([`gated`]), and where it held mapped rows
/// ([`keeps_rows`]), as its cut decided.
fn gated_keeps(
    text: &[u8],
    block: usize,
    input: &BuildInput,
    cores: usize,
    budget: u64,
) -> (Built, Option<[bool; 2]>) {
    let kept = Mutex::new(None);
    let at_cut = |cut: &everygraph_ingest::build::Cut<'_>| {
        *kept.lock().unwrap() = Some(keeps_rows(input, cores, budget, cut));
    };
    let built = gated_with(text, block, input, cores, budget, &at_cut);
    (built, kept.into_inner().unwrap())
}

/// For each stage of [`MAPPING`], the least budget above `least` at which a build of
/// `text` on `cores` threads holds mapped rows in it, as the plan of what a build within
/// `least` counted says: the switches of the rule of the cut, searched up to 64 MiB
/// above `least`.
fn keeps_from(
    text: &[u8],
    block: usize,
    input: &BuildInput,
    cores: usize,
    least: u64,
) -> [Option<u64>; 2] {
    let found = Mutex::new([None; 2]);
    let at_cut = |cut: &everygraph_ingest::build::Cut<'_>| {
        *found.lock().unwrap() = [0, 1].map(|stage| {
            let keeps = |b| keeps_rows(input, cores, b, cut)[stage];
            let (mut below, mut above) = (least, least + (64 << 20));
            if keeps(below) || !keeps(above) {
                return None;
            }
            while above - below > 1 {
                let mid = below.midpoint(above);
                if keeps(mid) {
                    above = mid;
                } else {
                    below = mid;
                }
            }
            Some(above)
        });
    };
    gated_with(text, block, input, cores, least, &at_cut);
    found.into_inner().unwrap()
}

/// Builds complete at the least they name and at every budget above it, where a rule of
/// the cut binds (the inputs of the review of #704; each budget is counted from the
/// least, so the test holds whatever the ingest's plan counts):
/// - a larger budget never refuses what a smaller one completes: the rows the counting
///   pass keeps mapped are kept past the cut only where the plan fits with them. The
///   build completes a byte below, at and a byte above each switch the plan derives:
///   where the counting pass starts to keep the rows (between it and the next switch the
///   cut gives them back), and where the cut starts to keep them too (text identifiers,
///   directed, 4 threads; integers on 8 threads, also past the budget the refusal types);
/// - the budget named on one thread completes on one thread: the dictionary's working
///   set at the cut is the room it was built in (text identifiers on 4 threads);
/// - past its cut a build has room for the largest round it loads from its spill files,
///   while another call holds what the cut gave back (200,000 rows on one thread, from
///   its smallest budget to 32 MiB above it).
#[test]
fn builds_complete_at_every_budget_from_their_least() {
    let done = |text: &[u8], block, input: &BuildInput, cores, budget| {
        let at = gated(text, block, input, cores, budget);
        assert!(
            matches!(at, Built::Done(..)),
            "{cores} threads at {budget}: {at:?}"
        );
    };
    let block = 2_860_849;
    let (text, mut input) = build_keys(165_279, 263_232, block, true, "n");
    input.options.in_adjacency = false;
    let switch = |text: &[u8], block, input: &BuildInput, cores| {
        let (named, reach) = first_cut(text, block, input, cores);
        let least = named.map_or(reach, |n| n.needs);
        let [Some(counting), Some(cut)] = keeps_from(text, block, input, cores, least) else {
            panic!("{cores} threads: rows kept from no budget above the least {least}");
        };
        assert!(
            least < counting && counting <= cut,
            "{least} {counting} {cut}"
        );
        let mut budgets = [
            least,
            counting - 1,
            counting,
            counting + 1,
            cut - 1,
            cut,
            cut + 1,
        ];
        budgets.sort_unstable();
        let mut budgets = budgets.to_vec();
        budgets.dedup();
        for budget in budgets {
            let (built, kept) = gated_keeps(text, block, input, cores, budget);
            assert!(
                matches!(built, Built::Done(..)),
                "{cores} threads at {budget}: {built:?}"
            );
            assert_eq!(
                kept,
                Some([budget >= counting, budget >= cut]),
                "{cores} threads at {budget}: switches {counting}, {cut}"
            );
        }
        least
    };
    switch(&text, block, &input, 4);
    let block = 1 << 20;
    let (text, input) = build_keys(270_000, 540_000, block, false, "");
    let least = switch(&text, block, &input, 8);
    // The budget a refusal types is rounded up to two digits (P-14): past it.
    let typed = least.next_multiple_of(10_u64.pow(least.ilog10() - 1));
    for budget in [least.midpoint(typed), typed, typed + (2 << 20)] {
        done(&text, block, &input, 8, budget);
    }

    let block = 4096;
    let (text, input) = build_keys(40_000, 16_133, block, false, "n");
    let (named, _) = first_cut(&text, block, &input, 4);
    let one = named.and_then(|n| n.one).expect("a least on one thread");
    done(&text, block, &input, 1, one);

    // Text identifiers on one thread (a seed of the first round of #704).
    let block = 4096;
    let (text, input) = build_keys(12_538, 23_449, block, false, "n");
    let (named, reach) = first_cut(&text, block, &input, 1);
    done(&text, block, &input, 1, named.map_or(reach, |n| n.needs));

    let block = 1 << 20;
    let (text, input) = build_keys(200_000, 50_000, block, false, "");
    let (named, reach) = first_cut(&text, block, &input, 1);
    let least = named.map_or(reach, |n| n.needs);
    for mib in [0, 2, 4, 6, 8, 10, 12, 16, 24, 32] {
        done(&text, block, &input, 1, least + (mib << 20));
    }
}

/// A directed build with its in-adjacency, the default, refused at its out-adjacency's
/// cut names the least that the out-adjacency needs and does not call it the smallest
/// budget: the transposition makes a cut of its own once the out-adjacency is written,
/// and may fail at that budget in its spill buffers. At that least the build gets past
/// the first cut. Its input, text identifiers in several blocks, is one whose cut
/// refuses what was admitted.
#[test]
fn a_build_with_its_in_adjacency_names_no_exact_smallest_budget_at_its_first_cut() {
    let block = 4096;
    let (text, input) = build_keys(2000, 8000, block, true, "n");
    assert!(input.options.in_adjacency);
    let (named, _) = first_cut(&text, block, &input, 4);
    let named = named.expect("refused at its cut");
    assert!(!named.exact, "{named:?}");
    let at = gated(&text, block, &input, 4, named.needs);
    assert!(
        matches!(at, Built::Done(..) | Built::Transposing(..)),
        "at {}: {at:?}",
        named.needs
    );
}
