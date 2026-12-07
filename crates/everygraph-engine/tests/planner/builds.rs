use super::*;

// ---- Builds -------------------------------------------------------------------------

/// The threads of machine `m`, forced: the tests that sweep a build's budgets keep its
/// threads, which otherwise fall where its plan does not fit on them all
/// (`a_build_refused_before_any_work_offers_one_thread_its_threads_or_a_machine`).
fn forced(m: &Machine) -> Force {
    Force {
        threads: Some(m.cores),
        ..Force::default()
    }
}

/// The input of a build of `rows` random rows of `nodes` identifiers, read in blocks of
/// `block` bytes, and its text.
fn build_input(rows: u64, nodes: u64, block: usize, directed: bool) -> (Vec<u8>, BuildInput) {
    build_keys(rows, nodes, block, directed, "")
}

/// What an input stores beside its pairs, and how its rows fall.
#[derive(Clone, Copy, Debug)]
struct InputShape {
    weight: bool,
    time: bool,
    duplicates: everygraph_ingest::build::Duplicates,
    /// The rows start at one of 8 nodes, whose out-lists are long; or end at node 0,
    /// whose in-list is long.
    hubs: Option<Hubs>,
}

/// Which lists of the 8 hubs of an input are long.
#[derive(Clone, Copy, Debug)]
enum Hubs {
    Out,
    In,
}

/// How the text of an input is read: a header, when it starts with one, names the
/// weight and time columns read.
fn text_options(text: &[u8]) -> everygraph_ingest::text::TextOptions {
    use everygraph_ingest::text::{Header, TextOptions};
    let header = text.split(|&b| b == b'\n').next().unwrap_or_default();
    if !header.starts_with(b"source ") {
        return TextOptions::default();
    }
    let named = |name: &str| {
        let mut fields = header.split(|&b| b == b' ');
        fields.any(|f| f == name.as_bytes()).then(|| name.into())
    };
    TextOptions {
        header: Header::Present,
        weight: named("weight"),
        time: named("time"),
        ..TextOptions::default()
    }
}

/// The input of a build of `rows` rows of `nodes` identifiers, text ones (`n<i>`) or
/// integers, read in blocks of `block` bytes, as `shape` says, and its text: a weight
/// and a time column, named in a header, and rows from 8 nodes or into one.
fn build_shaped(
    rows: u64,
    nodes: u64,
    block: usize,
    (directed, text_keys): (bool, bool),
    shape: InputShape,
) -> (Vec<u8>, BuildInput) {
    use everygraph_ingest::build::{BuildOptions, GraphOptions, Sample};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::KeyKind;
    let prefix = if text_keys { "n" } else { "" };
    let mut state = rows ^ nodes;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % nodes
    };
    let mut text = Vec::new();
    if shape.weight || shape.time {
        text.extend_from_slice(b"source target");
        if shape.weight {
            text.extend_from_slice(b" weight");
        }
        if shape.time {
            text.extend_from_slice(b" time");
        }
        text.push(b'\n');
    }
    for row in 0..rows {
        let (s, t) = match (next(), next(), shape.hubs) {
            (s, t, Some(Hubs::Out)) => (s % 8, t),
            (s, _, Some(Hubs::In)) => (s, 0),
            (s, t, None) => (s, t),
        };
        let mut line = format!("{prefix}{s} {prefix}{t}");
        if shape.weight {
            line += &format!(" {}", (row % 64) as f64 / 16.0);
        }
        if shape.time {
            line += &format!(" {}", row % 1_000);
        }
        line.push('\n');
        text.extend_from_slice(line.as_bytes());
    }
    let reader =
        open_with_chunk(MemorySource::new(&text[..]), &text_options(&text), block).unwrap();
    let sample = Sample::of(&reader).unwrap().unwrap();
    let graph = GraphOptions {
        directed,
        duplicates: shape.duplicates,
        ..GraphOptions::default()
    };
    let mut options = BuildOptions::new(graph, threads(1));
    if text_keys {
        options.ids = options.ids.with_kind(KeyKind::Bytes);
    }
    let input = BuildInput { sample, options };
    (text, input)
}

/// The shapes of the inputs of the build properties: no column, a weight, a time or
/// both, under each `duplicates` option; rows from 8 hubs one time in three, and into
/// one one time in three.
fn shapes() -> impl Strategy<Value = InputShape> {
    use everygraph_ingest::build::Duplicates;
    let duplicates = prop_oneof![
        Just(Duplicates::Events),
        Just(Duplicates::Sum),
        Just(Duplicates::Collapse)
    ];
    let hubs = prop_oneof![Just(None), Just(Some(Hubs::Out)), Just(Some(Hubs::In))];
    (any::<(bool, bool)>(), duplicates, hubs).prop_map(|((weight, time), duplicates, hubs)| {
        InputShape {
            weight,
            time,
            duplicates,
            hubs,
        }
    })
}

/// How a build ends, run as the command line runs it: planned, admitted into a process
/// ledger of its budget, and decided at its checkpoints.
#[derive(Debug, PartialEq, Eq)]
enum Built {
    /// It completed, with the graph's bytes.
    Done(Vec<u8>),
    /// Refused before any work.
    Before,
    /// Refused at a checkpoint: once its identifiers are read, its cut, or the
    /// transposition's.
    AtCut(Named),
    /// A reservation was refused before the cut.
    Failed(String),
    /// A reservation was refused past the cut.
    Past(String),
}

/// What a refusal at a checkpoint names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Named {
    /// Whether the build was refused once its identifiers were read, naming the least
    /// that reaches its cut.
    identifiers: bool,
    /// The budget it names on the build's threads.
    needs: u64,
    /// Whether that budget is the exact smallest (`smallest_budget_bytes`).
    exact: bool,
    /// The budget it names on one thread, when it names one apart.
    one: Option<u64>,
    /// What it says of that budget.
    one_note: Option<planner::Note>,
}

/// The progress of a build that, each time the build's claim is lowered at a
/// checkpoint, gives all the process's ledger has left to another call: the build then
/// has only the plan of what it counted. At the cut it also calls `at_cut` with what was
/// counted.
struct Rival<'a> {
    checkpoint: &'a planner::Checkpoint<'a>,
    root: &'a Arc<Budget>,
    at_cut: &'a (dyn Fn(&everygraph_ingest::build::Cut<'_>) + Sync),
    others: [OnceLock<Budget>; 2],
}

impl Rival<'_> {
    /// Another call takes what the ledger has left after checkpoint `at`.
    fn take(&self, at: usize) {
        let left = self.root.available();
        let other = Budget::within(self.root, left, left).expect("what the ledger has left");
        assert!(self.others[at].set(other).is_ok(), "one checkpoint {at}");
    }
}

impl everygraph_ingest::build::Progress for Rival<'_> {
    fn identifiers(
        &self,
        read: &everygraph_ingest::build::Identifiers,
    ) -> Result<(), InsufficientBudget> {
        self.checkpoint.identifiers(read)
    }

    fn checkpoint(
        &self,
        cut: &everygraph_ingest::build::Cut<'_>,
    ) -> Result<everygraph_ingest::build::MappedRows, InsufficientBudget> {
        (self.at_cut)(cut);
        let rows = self.checkpoint.checkpoint(cut)?;
        self.take(0);
        Ok(rows)
    }

    fn transposition(
        &self,
        cut: &everygraph_ingest::build::Transposition<'_>,
    ) -> Result<(), InsufficientBudget> {
        self.checkpoint.transposition(cut)?;
        self.take(1);
        Ok(())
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
    measured(text, block, input, cores, budget, at_cut).0
}

/// [`gated_with`], and the two figures a read's result compares (P-9): the most the
/// build's own budget held, and what its plans counted for that budget.
fn measured(
    text: &[u8],
    block: usize,
    input: &BuildInput,
    cores: usize,
    budget: u64,
    at_cut: &(dyn Fn(&everygraph_ingest::build::Cut<'_>) + Sync),
) -> (Built, u64, u64) {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    let m = Machine {
        cores: threads(cores),
        ..machine()
    };
    let plan = planner::build(input, &m, &request(budget, forced(&m))).unwrap();
    if !plan.fits() {
        return (Built::Before, 0, 0);
    }
    let root = planner::process_ledger(budget, Pages::HEAP).unwrap();
    let (plan, claim) = plan.admit(&root).unwrap();
    let memory = Memory::from(Arc::clone(&claim));
    let reader = open_with_chunk(MemorySource::new(text), &text_options(text), block);
    let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent).measuring(&claim);
    let rival = Rival {
        checkpoint: &checkpoint,
        root: &root,
        at_cut,
        others: [OnceLock::new(), OnceLock::new()],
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
    assert!(
        !checkpoint.replanned(),
        "at {budget}: the dictionary failed on its budget once the identifiers were read"
    );
    // What the plans of the checkpoints count for the build's own budget is what the
    // peak of that budget measures (P-9): never below it, and within the budget.
    let (estimate, peak) = (checkpoint.run_bytes(), claim.peak());
    assert!(
        peak <= estimate && estimate <= plan.ledger(),
        "at {budget}: a peak of {peak}, an estimate of {estimate}"
    );
    let built = match (built, checkpoint.refusal()) {
        (Ok(bytes), None) => {
            // A build that reached its cut has counted what it holds: the plan made
            // there has a bound, which the plan before the read has not.
            let counted = checkpoint.counted().expect("a build that completed");
            assert!(counted.bounded() && !plan.bounded(), "at {budget}");
            Built::Done(bytes)
        }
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
            let one_note = (ways.len() == 2).then(|| ways[0].note);
            let identifiers = checkpoint.identified().is_some_and(|p| !p.fits());
            Built::AtCut(Named {
                identifiers,
                needs,
                exact,
                one,
                one_note,
            })
        }
        (Err(e), None) if rival.others[0].get().is_some() => Built::Past(e.to_string()),
        (Err(e), None) => Built::Failed(e.to_string()),
        (Ok(_), Some(refusal)) => panic!("a build that completed was refused: {refusal:?}"),
    };
    (built, peak, estimate)
}

/// The bytes of the graph of `text` as `input` built on `cores` threads with no limit.
fn unlimited(text: &[u8], block: usize, input: &BuildInput, cores: usize) -> Vec<u8> {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    let reader = open_with_chunk(MemorySource::new(text), &text_options(text), block);
    let mut options = input.options;
    options.threads = threads(cores);
    par::with_threads(threads(cores), || {
        build(
            &reader.unwrap(),
            &options,
            &Memory::unlimited(),
            &MemoryScratch,
            MemorySource::new(Vec::new()),
            &Silent,
        )
        .and_then(|u| u.commit(Provenance::default()))
        .map(|(sink, _)| sink.into_inner())
    })
    .unwrap()
    .unwrap()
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
    /// with the reserve of the build's threads, on the most threads up to those asked that
    /// fit (all of them when none fits), and with the rows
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
        // A stage's bytes on `t` threads: its holders, each at its least (the test's
        // machine rounds no pages), and the reserve of the threads beside them.
        let peak = |declared: &everygraph_ingest::build::BuildNeeds, t| {
            declared.stages.iter().map(|s| {
                let held: u64 = s.needs.iter().map(|n| n.least).sum();
                held + reserve(t, 0, held)
            }).max().unwrap()
        };
        let fits_on = |t| {
            let mut options = input.options;
            options.threads = threads(t);
            peak(&needs(&input.sample, &options, 0), t) <= budget
        };
        let t = (1..=cores).rev().find(|&t| fits_on(t)).unwrap_or(cores);
        prop_assert_eq!(plan.threads().get(), t);
        let peak = |declared: &everygraph_ingest::build::BuildNeeds| peak(declared, t);
        let kept = needs(&input.sample, plan.options(), everygraph_core::ledger_within(budget, t, 0));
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
            prop_assert_eq!(stage.bytes, planned + reserve(t, 0, planned));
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
            // Threads fall until the plan fits: one thread does not.
            prop_assert!(one > budget);
            let ways = &refusal.ways_forward;
            let apart = cores > 1 && planner::rounded(one) != planner::rounded(all);
            prop_assert_eq!(ways.len(), if apart { 2 } else { 1 }, "{:?}", ways);
            let on = |w: &planner::Way, cores| {
                let budget = w.needs_bytes.unwrap().max(budget);
                let m = Machine { cores: threads(cores), ..m };
                planner::build(&input, &m, &request(budget, Force::default())).unwrap()
            };
            if apart {
                let way = &ways[0];
                prop_assert_eq!(way.needs_bytes, Some(one));
                let alone = planner::Change::Budget {
                    memory: Some(one),
                    threads: Some(threads(1)),
                };
                prop_assert_eq!(way.change, alone);
                prop_assert!(on(way, 1).fits());
            }
            let way = ways.last().unwrap();
            prop_assert_eq!(way.needs_bytes, Some(all));
            let every = planner::Change::Budget {
                memory: Some(all),
                threads: None,
            };
            prop_assert_eq!(way.change, every);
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
    let at = |budget| planner::build(&input, &m, &request(budget, forced(&m))).unwrap();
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

/// A build run in a budget its plan does not fit, as a caller that does not admit it
/// first would run it, ends before its first read (`Progress::admit`): it begins no phase,
/// holds nothing, and its checkpoint gives the plan's refusal. At half the least and one
/// byte below it, on one thread and on four, on one block and on several.
#[test]
fn a_build_below_its_least_is_refused_before_its_first_read() {
    use everygraph_ingest::build::{BuildError, Phase, Progress, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    /// The phases begun.
    #[derive(Default)]
    struct Begun(Mutex<Vec<Phase>>);
    impl Progress for Begun {
        fn begin(&self, phase: Phase, _: Option<u64>) {
            self.0.lock().unwrap().push(phase);
        }
    }
    for (rows, nodes, block) in [(100_000, 300_000, 4 << 20), (20_000, 5_000, 1 << 14)] {
        let (text, input) = build_input(rows, nodes, block, false);
        for cores in [1, 4] {
            let least = admitted_least(&input, cores);
            for budget in [least / 2, least - 1] {
                let m = Machine {
                    cores: threads(cores),
                    ..machine()
                };
                let plan = planner::build(&input, &m, &request(budget, forced(&m))).unwrap();
                assert!(!plan.fits(), "{cores} threads at {budget}");
                let ledger = everygraph_core::ledger_within(budget, cores, 0);
                let claim = Arc::new(Budget::new(ledger));
                let memory = Memory::from(Arc::clone(&claim));
                let begun = Begun::default();
                let checkpoint = planner::Checkpoint::new(&plan, &memory, &begun);
                let reader =
                    open_with_chunk(MemorySource::new(&text[..]), &text_options(&text), block)
                        .unwrap();
                let built = par::with_threads(threads(cores), || {
                    let sink = MemorySource::new(Vec::new());
                    build(
                        &reader,
                        plan.options(),
                        &memory,
                        &MemoryScratch,
                        sink,
                        &checkpoint,
                    )
                    .map(|_| ())
                })
                .unwrap();
                let what = format!("{rows} rows, {cores} threads at {budget} of {least}");
                assert!(
                    matches!(built, Err(BuildError::Budget(_))),
                    "{what}: {built:?}"
                );
                assert!(begun.0.lock().unwrap().is_empty(), "{what}");
                assert_eq!(claim.peak(), 0, "{what}");
                assert_eq!(checkpoint.refusal(), plan.refusal(), "{what}");
            }
        }
    }
}

/// A build whose threads fell below those asked and that is refused at a checkpoint
/// names those threads in its ways: each way followed as written, its budget and its
/// threads as the most threads, completes, or is refused at the next checkpoint with a
/// way that does. Before, a way named the budget alone, and the build planned again took
/// more threads, which that budget did not hold (review of PR #788: 1, 2, then 3
/// threads). 250,000 rows `i i+1000000` in one block, on up to 8 threads, at budgets
/// between the least on one thread and the least on eight.
#[test]
fn a_way_of_a_build_whose_threads_fell_completes_as_written() {
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    let text: Vec<u8> = (0..250_000_u64)
        .flat_map(|i| format!("{i} {}\n", i + 1_000_000).into_bytes())
        .collect();
    let block = 1 << 22;
    let input = {
        let reader = open_with_chunk(MemorySource::new(&text[..]), &text_options(&text), block);
        let sample = everygraph_ingest::build::Sample::of(&reader.unwrap())
            .unwrap()
            .unwrap();
        let graph = everygraph_ingest::build::GraphOptions::default();
        let options = everygraph_ingest::build::BuildOptions::new(graph, threads(1));
        BuildInput { sample, options }
    };
    let m = Machine {
        cores: threads(8),
        ..machine()
    };
    // The build at `budget` on at most `most` threads: its threads, and the refusal of its
    // checkpoint, if any.
    let run = |budget: u64, most: NonZeroUsize| {
        let ask = Request {
            memory: Some((budget, Origin::Argument)),
            threads: Some((most, Origin::Argument)),
            ..Request::default()
        };
        let plan = planner::build(&input, &m, &ask).unwrap();
        assert!(plan.fits(), "at {budget} on {most} threads");
        let root = planner::process_ledger(budget, Pages::HEAP).unwrap();
        let (plan, claim) = plan.admit(&root).unwrap();
        let memory = Memory::from(claim);
        let reader =
            open_with_chunk(MemorySource::new(&text[..]), &text_options(&text), block).unwrap();
        let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
        let built = par::with_threads(plan.threads(), || {
            let sink = MemorySource::new(Vec::new());
            build(
                &reader,
                plan.options(),
                &memory,
                &MemoryScratch,
                sink,
                &checkpoint,
            )
            .and_then(|u| u.commit(Provenance::default()))
            .map(|_| ())
        })
        .unwrap();
        assert_eq!(built.is_ok(), checkpoint.refusal().is_none(), "at {budget}");
        (plan.threads(), checkpoint.refusal().cloned())
    };
    let one = admitted_least(&input, 1);
    let all = admitted_least(&input, 8);
    let mut refused = 0;
    for budget in [one, one + (all - one) / 3, one + (all - one) * 2 / 3] {
        let (fell, refusal) = run(budget, threads(8));
        assert!(fell < threads(8), "at {budget}");
        let Some(refusal) = refusal else { continue };
        refused += 1;
        for way in &refusal.ways_forward {
            let mut way = way.clone();
            for step in 0..3 {
                let planner::Change::Budget {
                    memory,
                    threads: on,
                } = way.change
                else {
                    panic!("at {budget}: {way:?}");
                };
                // A way that names no threads keeps those asked.
                let on = on.unwrap_or(threads(8));
                let at = memory.unwrap_or(budget);
                let (took, again) = run(at, on);
                assert_eq!(took, on, "at {budget}, step {step}: the threads named");
                match again {
                    None => break,
                    Some(r)
                        if step < 2
                            && r.shortfall
                                .as_ref()
                                .unwrap()
                                .smallest_budget_bytes
                                .is_none() =>
                    {
                        way = r.ways_forward.last().unwrap().clone();
                    }
                    Some(r) => panic!("at {budget}, step {step}: followed {at} on {on}: {r:?}"),
                }
            }
        }
    }
    assert!(
        refused > 0,
        "no budget of the band was refused at a checkpoint"
    );
}

/// The smallest budget a build of `input` on `cores` threads is admitted in.
fn admitted_least(input: &BuildInput, cores: usize) -> u64 {
    let m = Machine {
        cores: threads(cores),
        ..machine()
    };
    let admits = |b| {
        planner::build(input, &m, &request(b, forced(&m)))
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

    /// A build admitted before any work is decided at its checkpoints (P-22): it
    /// completes, or it is refused with `when: "checkpoint"` and a smallest budget S, the
    /// same at every budget below S that reaches that checkpoint. At S and at any larger
    /// budget it completes, with the bytes of a build with no limit, in the plan of what
    /// it counted once another call holds the rest of the process's ledger; the least it
    /// names on one thread completes on one thread. At the cut, the plan of what was
    /// counted fits exactly the budgets from its smallest on: none below, every one
    /// above, also where the rows the counting pass keeps mapped are kept at one budget
    /// and not at a smaller one (the larger inputs). Below the smallest budget that
    /// reaches the cut it is refused before any work, but where the input has several
    /// blocks and the first has fewer identifiers than the input, where a holder those
    /// identifiers size may still be refused before the cut. With an in-adjacency to
    /// follow, whose transposition makes a cut of its own, the first cut names the least
    /// the out-adjacency needs and does not call it exact; at that least the build
    /// completes, or the transposition's cut refuses it with an exact S.
    #[test]
    fn a_build_is_decided_at_its_cut_with_the_exact_smallest_budget(
        rows in prop_oneof![3 => 1_u64..20_000, 1 => 40_000_u64..300_000],
        nodes in 1_u64..300_000,
        block in prop_oneof![3 => 4_096_usize..65_536, 1 => 65_536_usize..(4 << 20)],
        (directed, in_adjacency) in (any::<bool>(), any::<bool>()),
        text_keys: bool,
        shape in shapes(),
        cores in 1_usize..9,
        (between, above) in (0_u64..1_000, 0_u64..(4 << 20)),
    ) {
        // Rows into one node come by the 100,000, with the in-adjacency that holds them:
        // the transposition's cut binds.
        let (rows, directed, in_adjacency) = match shape.hubs {
            Some(Hubs::In) => (100_000 + rows % 200_000, true, true),
            _ => (rows, directed, in_adjacency),
        };
        let (text, mut input) = build_shaped(rows, nodes, block, (directed, text_keys), shape);
        input.options.in_adjacency = in_adjacency;
        let follows = directed && in_adjacency;
        let m = Machine { cores: threads(cores), ..machine() };
        let admitted = admitted_least(&input, cores);
        prop_assert_eq!(gated(&text, block, &input, cores, admitted - 1), Built::Before);
        let mut reach = admitted;
        // What the plan of what was counted says at the cut, budget by budget, and the
        // smallest budget it fits.
        let swept: Mutex<(Vec<(u64, bool)>, u64)> = Mutex::new((Vec::new(), 0));
        let named = loop {
            let sweep = |cut: &everygraph_ingest::build::Cut<'_>| {
                let plan = planner::build(&input, &m, &request(reach, forced(&m))).unwrap();
                let at = |b: u64| {
                    let plan = planner::build(&input, &m, &request(b, forced(&m))).unwrap();
                    plan.counted(cut).fits()
                };
                let s = plan.counted(cut).refusal().map_or(reach, |r| {
                    r.shortfall.as_ref().unwrap().needs_bytes
                });
                let mut points: Vec<u64> = (0..=128).map(|i| reach + (s + (4 << 20) - reach) * i / 128).collect();
                points.extend([s - 1, s, s + 1]);
                points.retain(|&b| b >= reach);
                *swept.lock().unwrap() = (points.into_iter().map(|b| (b, at(b))).collect(), s);
            };
            match gated_with(&text, block, &input, cores, reach, &sweep) {
                // The least that reaches the cut, which the build reaches there.
                Built::AtCut(named) if named.identifiers => {
                    prop_assert!(reach == admitted && named.needs > reach && !named.exact, "at {}: {:?}", reach, named);
                    reach = named.needs;
                }
                Built::AtCut(named) => break Some(named),
                Built::Done(..) => break None,
                Built::Failed(e) => prop_assert!(false, "refused before the cut at {}: {}", reach, e),
                Built::Past(e) => prop_assert!(false, "refused past the cut at {}: {}", reach, e),
                Built::Before => prop_assert!(false, "{} admitted, then not", reach),
            }
        };
        // The plan of what was counted at the first cut fits from its smallest budget on,
        // and nowhere below that the build reaches its cut. A refusal names it, but for
        // the transposition's, which comes once the first cut fits.
        let (points, first) = std::mem::take(&mut *swept.lock().unwrap());
        for &(b, fits) in &points {
            prop_assert_eq!(fits, b >= first, "at {} the counted plan fits: {}; S = {}", b, fits, first);
        }
        match named {
            Some(n) if follows && n.exact => prop_assert!(first <= reach, "{} {}", first, reach),
            Some(n) => prop_assert_eq!(n.needs, first),
            None => prop_assert_eq!(first, reach),
        }
        // The budgets from which the refusal that names S is made.
        let (from, named) = match named {
            Some(n) if !n.exact => {
                prop_assert!(follows, "not exact without an in-adjacency: {:?}", n);
                match gated(&text, block, &input, cores, n.needs) {
                    Built::AtCut(then) => {
                        prop_assert!(then.exact, "at {}: {:?}", n.needs, then);
                        (n.needs, Some(then))
                    }
                    Built::Done(..) => (n.needs, None),
                    other => return Err(TestCaseError::fail(format!("at {}: {other:?}", n.needs))),
                }
            }
            named => (reach, named),
        };
        let least = named.map_or(from, |n| n.needs);
        let bytes = match gated(&text, block, &input, cores, least) {
            Built::Done(bytes) => bytes,
            other => return Err(TestCaseError::fail(format!("at {least}: {other:?}"))),
        };
        let options = *planner::build(&input, &m, &request(least, forced(&m))).unwrap().options();
        let with = BuildInput { options, ..input.clone() };
        prop_assert!(bytes == unlimited(&text, block, &with, cores), "the graph differs from the one built with no limit");
        let larger = gated(&text, block, &input, cores, least + above);
        prop_assert!(matches!(larger, Built::Done(..)), "at {} + {}: {:?}", least, above, larger);
        if let Some(named) = named {
            // The same S at every budget below it that reaches its checkpoint.
            for b in [least - 1, from + (least - from) * between / 1_000] {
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
    let refused = planner::build(&input, &m, &request(2 << 30, forced(&m))).unwrap_err();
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
    let plan = planner::build(&input, &m, &request(3 * least, forced(&m))).unwrap();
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
    let within = planner::build(&input, &m, &request(2 * least, forced(&m))).unwrap();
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
            let input = BuildInput { sample, options };
            let m = Machine {
                cores: threads(cores),
                ..machine()
            };
            let admits = |b| planner::build(&input, &m, &request(b, forced(&m))).unwrap();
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

/// A build of `input` on `cores` threads at the smallest budget it is admitted in, or at
/// the least that reaches its cut where its read names one: what a refusal at its cut
/// names, and that budget.
///
/// # Panics
///
/// The build fails, or is refused once its identifiers are read at the least named
/// there.
fn first_cut(text: &[u8], block: usize, input: &BuildInput, cores: usize) -> (Option<Named>, u64) {
    let mut least = admitted_least(input, cores);
    let mut built = gated(text, block, input, cores, least);
    if let Built::AtCut(named) = built
        && named.identifiers
        && named.needs > least
    {
        least = named.needs;
        built = gated(text, block, input, cores, least);
    }
    match built {
        Built::AtCut(named) if !named.identifiers => (Some(named), least),
        Built::Done(..) => (None, least),
        other => panic!("{cores} threads at {least}: {other:?}"),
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
    let plan = planner::build(input, &m, &request(budget, forced(&m))).unwrap();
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
/// - the budget named on one thread completes on one thread, or reaches the cut there and
///   is refused with a budget that completes: the dictionary's working set at the cut is
///   the room it was built in (text identifiers on 4 threads);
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

    // The least a refusal names on one thread completes there, or reaches the cut and
    // is refused with an exact budget that completes.
    let block = 4096;
    let (text, input) = build_keys(40_000, 16_133, block, false, "n");
    let at = gated(&text, block, &input, 4, admitted_least(&input, 4));
    let Built::AtCut(Named { one: Some(one), .. }) = at else {
        panic!("a lower bound on one thread: {at:?}");
    };
    match gated(&text, block, &input, 1, one) {
        Built::Done(..) => {}
        Built::AtCut(named) if named.exact => done(&text, block, &input, 1, named.needs),
        other => panic!("1 thread at {one}: {other:?}"),
    }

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

/// A build whose first block names 2 identifiers, of an input that names 100,000, is
/// decided once its identifiers are read, where its dictionary's passes bind: at the
/// least it is admitted in, it is refused there with the least that reaches its cut; a
/// byte below that least it is refused there again; at it, on 2 threads in blocks of
/// 64 KiB, the build completes with the bytes of a build with no limit. Seeded bug: with
/// the passes planned an eighth short from there (`building -= building / 8` in
/// `Identifiers::needs`), the build fails inside them at the least named.
#[test]
fn a_build_whose_dictionary_binds_once_its_identifiers_are_read_completes_at_the_least_named() {
    use everygraph_ingest::build::{BuildOptions, GraphOptions, Sample};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::KeyKind;
    let (block, cores) = (64 << 10, 2);
    let mut text = b"a b\n".repeat(block / 4);
    for i in (0..100_000).step_by(2) {
        text.extend_from_slice(format!("n{i} n{}\n", i + 1).as_bytes());
    }
    let reader = open_with_chunk(MemorySource::new(&text[..]), &text_options(&text), block);
    let mut options = BuildOptions::new(GraphOptions::default(), threads(1));
    options.ids = options.ids.with_kind(KeyKind::Bytes);
    let input = BuildInput {
        sample: Sample::of(&reader.unwrap()).unwrap().unwrap(),
        options,
    };
    let least = admitted_least(&input, cores);
    let at = gated(&text, block, &input, cores, least);
    let Built::AtCut(Named {
        identifiers: true,
        needs,
        exact: false,
        ..
    }) = at
    else {
        panic!("at {least}: {at:?}");
    };
    let below = gated(&text, block, &input, cores, needs - 1);
    assert!(
        matches!(below, Built::AtCut(Named { identifiers: true, needs: n, .. }) if n == needs),
        "at {}: {below:?}",
        needs - 1
    );
    let done = gated(&text, block, &input, cores, needs);
    assert!(
        done == Built::Done(unlimited(&text, block, &input, cores)),
        "at {needs}: {done:?}"
    );
}

/// A directed build with its in-adjacency, the default, is decided at the transposition's
/// cut, its second checkpoint: refused at its first cut, it names the least the
/// out-adjacency needs and does not call it exact, counting the in pass's longest list
/// (within 1 % of S below); there the transposition's cut refuses it with an exact
/// smallest budget S, also one byte below S, and S completes, on one
/// thread and on several, with the bytes of a build with no limit. At S the claim is
/// lowered to the plan of what the transposition counted, which holds the graph
/// identity's pass over the out-adjacency, as the format counts it. The inputs: in-lists
/// far longer than the out-lists (2,000,000 rows from 1,000 nodes to node 0), on 1 and 4
/// threads; and out-lists far longer than the in-lists (800,000 rows from 8 nodes), on 8
/// threads, whose plan before any work holds the transposition already.
#[test]
fn a_build_with_its_in_adjacency_is_decided_at_the_transposition_cut() {
    use everygraph_ingest::build::{BuildOptions, GraphOptions, Sample, Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    let block = 1 << 20;
    let in_hub: Vec<u8> = (0..2_000_000_u64)
        .flat_map(|i| format!("{} 0\n", 1 + i % 1_000).into_bytes())
        .collect();
    let sample = {
        let reader = open_with_chunk(
            MemorySource::new(&in_hub[..]),
            &text_options(&in_hub),
            block,
        );
        Sample::of(&reader.unwrap()).unwrap().unwrap()
    };
    let graph = GraphOptions {
        directed: true,
        ..GraphOptions::default()
    };
    let input = BuildInput {
        sample,
        options: BuildOptions::new(graph, threads(1)),
    };
    let in_hub = (in_hub, input);
    let out_hubs: Vec<u8> = (0..800_000_u64)
        .flat_map(|i| format!("{} {}\n", i % 8, 8 + i / 8).into_bytes())
        .collect();
    let sample = {
        let reader = open_with_chunk(
            MemorySource::new(&out_hubs[..]),
            &text_options(&out_hubs),
            block,
        );
        Sample::of(&reader.unwrap()).unwrap().unwrap()
    };
    let input = BuildInput {
        sample,
        options: BuildOptions::new(graph, threads(1)),
    };
    let out_hubs = (out_hubs, input);
    // Each input, whether its in-lists are the long ones, and the threads.
    for ((text, input), in_lists, cores) in [
        (&in_hub, true, 1),
        (&in_hub, true, 4),
        (&out_hubs, false, 8),
    ] {
        let reader =
            open_with_chunk(MemorySource::new(&text[..]), &text_options(text), block).unwrap();
        let (named, least) = first_cut(text, block, input, cores);
        let budget = match named {
            Some(n) if !n.exact => n.needs,
            _ => least,
        };
        let s = match gated(text, block, input, cores, budget) {
            Built::AtCut(then) => {
                assert!(then.exact, "{cores} threads: {then:?}");
                // The out cut counted the in pass's longest list: the least it named falls
                // short of the transposition's smallest budget only by what the in pass
                // holds beside it (the out-adjacency's index and statistics).
                let out = named.map_or(least, |n| n.needs);
                assert!(
                    then.needs - out <= then.needs / 100,
                    "{cores} threads: {out} named at the out cut, {} at the transposition's",
                    then.needs
                );
                let below = gated(text, block, input, cores, then.needs - 1);
                assert!(
                    matches!(below, Built::AtCut(n) if n.needs == then.needs && n.exact),
                    "{cores} threads: {below:?}"
                );
                if let Some(one) = then.one {
                    let alone = gated(text, block, input, 1, one);
                    assert!(
                        matches!(alone, Built::Done(..)),
                        "1 thread at {one}: {alone:?}"
                    );
                }
                then.needs
            }
            Built::Done(..) if !in_lists => budget,
            other => panic!("{cores} threads: not refused at the transposition's cut: {other:?}"),
        };
        let bytes = match gated(text, block, input, cores, s) {
            Built::Done(bytes) => bytes,
            other => panic!("{cores} threads at {s}: {other:?}"),
        };
        assert!(
            bytes == unlimited(text, block, input, cores),
            "{cores} threads"
        );
        // The claim, from the transposition's cut on.
        let m = Machine {
            cores: threads(cores),
            ..machine()
        };
        let plan = planner::build(input, &m, &request(s, forced(&m))).unwrap();
        let root = planner::process_ledger(s, Pages::HEAP).unwrap();
        let (plan, claim) = plan.admit(&root).unwrap();
        let memory = Memory::from(claim);
        let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
        par::with_threads(threads(cores), || {
            build(
                &reader,
                plan.options(),
                &memory,
                &MemoryScratch,
                MemorySource::new(Vec::new()),
                &checkpoint,
            )
        })
        .unwrap()
        .unwrap();
        let transposed = checkpoint.transposed().expect("the transposition's cut");
        assert!(transposed.fits() && transposed.ahead_bytes() <= plan.budget());
        assert_eq!(root.used(), transposed.ahead_bytes(), "{cores} threads");
        // The graph identity's pass over the out-adjacency written, as the format
        // counts it, is held once the lists are written.
        let file = Container::open(MemorySource::new(&bytes[..])).unwrap();
        let section = |name| file.section(name).unwrap().as_slice().unwrap().to_vec();
        let out = AdjacencyIndex::parse(&section("adjacency.out.index")).unwrap();
        let events = file.get("adjacency.out.events").map(|_| {
            let bytes = section("adjacency.out.events");
            AdjacencyEvents::parse(&bytes, &out).unwrap().events()
        });
        let mut longest: Vec<u64> = out.degrees(0..out.nodes()).map(u64::from).collect();
        longest.sort_unstable_by(|a, b| b.cmp(a));
        longest.truncate(cores);
        let pass = identity::pass_bytes(
            u64::from(out.nodes()),
            out.entries(),
            out.data_bytes(),
            events,
            &longest,
            Rounding::NONE,
        );
        let sealing = transposed
            .stages()
            .iter()
            .find(|s| s.name == "sealing")
            .unwrap();
        let held: u64 = sealing
            .holders
            .iter()
            .filter(|h| h.name == "graph identity")
            .map(|h| h.least)
            .sum();
        assert!(
            held >= pass,
            "{cores} threads: {held} held for a pass of {pass}"
        );
    }
}

/// The out-of-memory test of `SQLite` on a build (`docs/ux-contract.md` P-22): with the
/// k-th reservation of the build refused, for every k up to the last, the build fails
/// with the memory error of that reservation, or with the refusal of its checkpoint, and
/// its output holds no graph, nothing that opens as a graph file; or it goes on without
/// that memory (a holder that takes more only when the budget has room) and writes the
/// bytes of a build with no limit, which `verify --deep` accepts. Either way the
/// process's ledger holds what it held before. A build with no reservation refused
/// completes.
/// Integer and text identifiers, undirected and directed with its in-adjacency, in
/// memory and with items spilled to scratch, in the least budget the build completes in.
#[test]
fn a_build_whose_kth_reservation_is_refused_writes_no_graph() {
    use everygraph_core::MemoryError;
    use everygraph_format::verify::{Depth, verify};
    use everygraph_ingest::build::{BuildError, Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
    use everygraph_io::{FileSink, FileSource};

    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("planner-build-faults");
    std::fs::create_dir_all(&dir).unwrap();
    let block = 1 << 12;
    let (mut failed, mut went_on) = (0, 0);
    for (case, (rows, nodes, directed, prefix, spill)) in [
        (4000, 600, false, "", false),
        (4000, 600, true, "n", false),
        (30_000, 2000, true, "", true),
    ]
    .into_iter()
    .enumerate()
    {
        let (text, input) = build_keys(rows, nodes, block, directed, prefix);
        let expected = unlimited(&text, block, &input, 1);
        let m = Machine {
            cores: threads(1),
            ..machine()
        };
        let path = dir.join(format!("{}-{case}.eg", std::process::id()));
        // The build within `budget` with its `k`-th reservation refused: the bytes it
        // spilled, or its error; the budget its checkpoint named, when that refused the
        // build; and whether the build asked for a `k`-th reservation. The build wrote
        // the graph of a build with no limit, or no graph, and the ledger is back at
        // its start.
        let attempt = |budget: u64, k: u64| {
            let what = format!("case {case}, {budget} bytes, reservation {k}");
            let root = planner::process_ledger(budget, Pages::HEAP).unwrap();
            let baseline = root.used();
            let plan = planner::build(&input, &m, &request(budget, forced(&m))).unwrap();
            let (plan, claim) = plan.admit(&root).unwrap();
            let failing = Failing::new(claim, k);
            let memory = failing.memory();
            let reader = open_with_chunk(MemorySource::new(&text[..]), &text_options(&text), block);
            let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
            let built = par::with_threads(threads(1), || {
                build(
                    &reader.unwrap(),
                    plan.options(),
                    &memory,
                    &MemoryScratch,
                    FileSink::create(&path).unwrap(),
                    &checkpoint,
                )
                .and_then(|unfinished| unfinished.commit(Provenance::default()))
                .map(|(_, report)| report.spilled_bytes)
            })
            .unwrap();
            // A dictionary that failed on its budget is planned again, and refused there.
            let named = checkpoint
                .refusal()
                .map(|r| r.shortfall.as_ref().unwrap().needs_bytes);
            drop(memory);
            let refused = failing.hook.failed();
            drop(failing);
            assert_eq!(root.used(), baseline, "{what}");
            let written = FileSource::open(&path).unwrap();
            match &built {
                Ok(_) => {
                    let bytes = written.as_slice().map_or_else(
                        || {
                            let mut bytes = vec![0; written.len() as usize];
                            written.read_at(0, &mut bytes).unwrap();
                            bytes
                        },
                        <[u8]>::to_vec,
                    );
                    assert_eq!(bytes, expected, "{what}");
                    let report = verify(&written, Depth::Deep, &Memory::unlimited()).unwrap();
                    assert!(report.is_intact() && named.is_none(), "{what}");
                }
                Err(e) => {
                    let typed = matches!(
                        e,
                        BuildError::Budget(_) | BuildError::Memory(MemoryError::Budget(_))
                    );
                    assert!(typed || named.is_some(), "{what}: {e:?}");
                    assert!(
                        Container::open(written).is_err(),
                        "{what}: a graph was written"
                    );
                }
            }
            (built, named, refused)
        };
        // A budget that holds every item, or the least the build completes in. The
        // least it is admitted in is not that budget: a checkpoint that refuses the
        // build names the budget that goes on (P-22), at most once each.
        let mut budget = if spill {
            admitted_least(&input, 1)
        } else {
            1 << 30
        };
        let mut checkpoints = 0;
        let spilled = loop {
            match attempt(budget, u64::MAX) {
                (Ok(spilled), ..) => break spilled,
                (Err(e), Some(named), _) if named > budget && checkpoints < 3 => {
                    assert!(spill, "case {case} at {budget}: {e:?}");
                    budget = named;
                    checkpoints += 1;
                }
                (Err(e), named, _) => panic!("case {case} at {budget}: {e:?}, named {named:?}"),
            }
        };
        assert_eq!(spilled > 0, spill, "case {case} at {budget}: {spilled}");
        for k in 1.. {
            let (built, _, refused) = attempt(budget, k);
            // The build asked for fewer reservations: none was refused, so it is the
            // build that completes in this budget.
            if !refused {
                assert!(
                    built.is_ok(),
                    "case {case} at {budget}: {built:?} with no reservation refused"
                );
                break;
            }
            match built {
                Ok(_) => went_on += 1,
                Err(_) => failed += 1,
            }
        }
        let _ = std::fs::remove_file(&path);
    }
    assert!(
        failed > 100 && went_on > 0,
        "{failed} failed, {went_on} went on"
    );
}

/// The estimate of a read's result is what the read builds, not its budget (P-9): a
/// build whose items all fit in memory holds the same bytes at a budget of 1 GiB and at
/// 16 times that, and its plans count the same bytes for it at both, below either
/// ledger; the peak is never above the estimate. On inputs of text and of integer
/// identifiers, undirected and with an in-adjacency, on 1 thread and on 4.
#[test]
fn the_estimate_of_a_build_is_what_it_builds_not_its_budget() {
    for (rows, nodes, directed, cores) in [
        (30_000, 2_000, false, 1),
        (30_000, 2_000, true, 4),
        (200_000, 150_000, true, 4),
        (200_000, 150_000, false, 2),
    ] {
        let what = format!("{rows} rows of {nodes} nodes, directed: {directed}, {cores} threads");
        let (text, input) = build_input(rows, nodes, 1 << 16, directed);
        let at = |budget: u64| {
            let (built, peak, estimate) = measured(&text, 1 << 16, &input, cores, budget, &|_| {});
            assert!(matches!(built, Built::Done(_)), "{what} at {budget}");
            (peak, estimate)
        };
        let (small, large) = (1 << 30, 1 << 34);
        let (peak, estimate) = at(small);
        assert!(peak <= estimate, "{what}: {peak} above {estimate}");
        assert_eq!(at(large), (peak, estimate), "{what}");
        let ledger = everygraph_core::ledger_within(small, cores, 0);
        assert!(estimate < ledger, "{what}: {estimate} of {ledger}");
    }
}

/// The ways forward of a build refused before any work (P-13, P-14), on each side of
/// every rule: one way when the build is on one thread, or when the least on one thread
/// is above the budget and rounds to the least on all; else one thread first, with its
/// budget when the budget given is below it, and the least for all the threads when the
/// machine has it; a machine with the least on one thread when this one has less. The
/// refusal names the largest holders of the largest stage of the build on its threads.
/// A budget that holds the least on fewer threads than asked is a refusal only when the
/// threads are forced: otherwise the build takes the most threads that fit.
#[test]
fn a_build_refused_before_any_work_offers_one_thread_its_threads_or_a_machine() {
    use planner::{Change, Note, Parts, Then, Way};

    let plan = |input: &BuildInput, cores: usize, budget: u64, force: Option<usize>| {
        let m = Machine {
            cores: threads(cores),
            ..machine()
        };
        let force = Force {
            threads: force.map(threads),
            ..Force::default()
        };
        planner::build(input, &m, &request(budget, force)).unwrap()
    };
    let refused = |input: &BuildInput, cores: usize, budget: u64, total: Option<u64>| {
        let m = Machine {
            cores: threads(cores),
            memory: total.map(|t| SystemMemory::new(t, t, None, None)),
            ..machine()
        };
        let force = Force {
            threads: Some(threads(cores)),
            ..Force::default()
        };
        let plan = planner::build(input, &m, &request(budget, force)).unwrap();
        plan.refusal().expect("a plan that does not fit").clone()
    };
    let needs = |r: &Refusal| r.shortfall.as_ref().unwrap().needs_bytes;
    let budget = |bytes: u64, note: Note, then: Then| Way {
        change: Change::Budget {
            memory: Some(bytes),
            threads: None,
        },
        note,
        then,
        needs_bytes: Some(bytes),
    };
    let on_one = |memory: Option<u64>, least: u64, note: Note| Way {
        change: Change::Budget {
            memory,
            threads: Some(NonZeroUsize::MIN),
        },
        note,
        then: Then::PerNode,
        needs_bytes: Some(least),
    };

    // An input whose least on one thread and on four round apart.
    let (_, input) = build_input(30_000, 2_000, 1 << 16, false);
    let (least, all) = (
        needs(&refused(&input, 1, 1, None)),
        needs(&refused(&input, 4, 1, None)),
    );
    assert!(planner::rounded(least) < planner::rounded(all));
    let for_all = budget(all, Note::LeastForAll(4), Then::Nothing);
    let below = on_one(Some(least), least, Note::Least(Some(1)));
    let within = on_one(None, least, Note::LeastOnOne(least));
    // Not forced, the threads fall to the most that fit: none below the least on one
    // thread, one at that least, and all four at the least for all of them.
    assert_eq!(
        plan(&input, 4, least - 1, None).refusal(),
        plan(&input, 4, least - 1, Some(4)).refusal()
    );
    for (given, most) in [(least, 1), (all - 1, 3), (all, 4)] {
        let fits = plan(&input, 4, given, None);
        assert!(fits.fits(), "{given}");
        let t = fits.threads().get();
        assert!(
            t >= most && (t == 4 || !plan(&input, 4, given, Some(t + 1)).fits()),
            "{given}: {t}"
        );
    }
    // On one thread: its least, the one way.
    let one = refused(&input, 1, least - 1, None);
    let alone = budget(least, Note::Least(Some(1)), Then::PerNode);
    assert_eq!(one.ways_forward, [alone]);
    for (given, total, ways) in [
        (1, None, vec![below.clone(), for_all.clone()]),
        (least - 1, None, vec![below.clone(), for_all.clone()]),
        (least, None, vec![within.clone(), for_all.clone()]),
        (all - 1, None, vec![within.clone(), for_all.clone()]),
        // The machine has the least for all the threads, or only that on one.
        (1, Some(all), vec![below.clone(), for_all.clone()]),
        (1, Some(all - 1), vec![below.clone()]),
        (least, Some(all - 1), vec![within.clone()]),
        (1, Some(least), vec![below.clone()]),
    ] {
        let r = refused(&input, 4, given, total);
        assert_eq!(r.ways_forward, ways, "{given} of {total:?}");
        assert_eq!(r.when, planner::When::Before);
        let shortfall = r.shortfall.as_ref().unwrap();
        assert_eq!(
            (
                shortfall.needs_bytes,
                shortfall.threads,
                shortfall.budget_bytes
            ),
            (all, 4, given)
        );
        assert_eq!(
            shortfall.smallest_budget_bytes, None,
            "a build has no bound"
        );
        assert!(!shortfall.beyond_machine, "{given} of {total:?}");
        assert_eq!(r.machine_memory_bytes, total);
    }
    // A machine with less than the least on one thread: no budget on it is enough.
    let beyond = refused(&input, 4, 1, Some(least - 1));
    let larger = Way {
        change: Change::Machine(least),
        note: Note::None,
        then: Then::Nothing,
        needs_bytes: Some(least),
    };
    assert_eq!(beyond.ways_forward, [larger]);
    assert!(beyond.shortfall.as_ref().unwrap().beyond_machine);

    // The parts are the two largest holders of the stage that is the peak of the build
    // on its threads, and the memory outside the ledger.
    let m4 = Machine {
        cores: threads(4),
        ..machine()
    };
    let fits = planner::build(&input, &m4, &request(all, Force::default())).unwrap();
    assert!(fits.fits() && fits.peak_bytes() == all);
    let peak = fits.stages().iter().find(|s| s.bytes == all).unwrap();
    let (outside, ledger) = peak.holders.split_last().unwrap();
    let mut by_size: Vec<&planner::Holder> = ledger.iter().collect();
    by_size.sort_by_key(|h| std::cmp::Reverse(h.planned()));
    let expected: Vec<(&str, u64)> = by_size[..2]
        .iter()
        .chain([&outside])
        .map(|h| (h.name, h.planned()))
        .collect();
    let Some(Parts::Holders(parts)) = &refused(&input, 4, 1, None).shortfall.unwrap().parts else {
        panic!("a build's refusal names holders");
    };
    let named: Vec<(&str, u64)> = parts.iter().map(|p| (p.name, p.bytes)).collect();
    assert_eq!(named, expected);
    // Another stage of the build has other holders: the stage matters.
    let others = fits.stages().iter().filter(|s| s.bytes != all);
    assert!(others.clone().count() > 0);
    for stage in others {
        let top = stage
            .holders
            .iter()
            .max_by_key(|h| h.planned())
            .map(|h| (h.name, h.planned()));
        assert_ne!(top, Some(named[0]), "{}", stage.name);
    }

    // An input of many more rows and identifiers: the least on one thread and on two
    // round to one budget. Above the budget, one way, on the build's threads; within
    // it, one thread is the way, and the least for both.
    let mut large = input.clone();
    large.sample.rows *= 40_000;
    large.sample.blocks *= 40_000;
    large.sample.nodes *= 40_000;
    let (least, all) = (
        needs(&refused(&large, 1, 1, None)),
        needs(&refused(&large, 2, 1, None)),
    );
    assert!(least < all && planner::rounded(least) == planner::rounded(all));
    let together = budget(all, Note::Least(Some(2)), Then::PerNode);
    let for_both = budget(all, Note::LeastForAll(2), Then::Nothing);
    let within = on_one(None, least, Note::LeastOnOne(least));
    for (given, ways) in [
        (1, vec![together.clone()]),
        (least - 1, vec![together.clone()]),
        (least, vec![within.clone(), for_both.clone()]),
        (all - 1, vec![within.clone(), for_both.clone()]),
    ] {
        assert_eq!(
            refused(&large, 2, given, None).ways_forward,
            ways,
            "{given}"
        );
    }
}

/// The plan document of a build (§ 3.6), figure by figure against what the plan holds.
/// The rows and the identifiers say how they are known: exact for a sample that is the
/// whole input, sampled with a range for more blocks, a model's guess with no range for
/// rows that were not read (no identifier sampled). The regime is `in_memory` when every
/// item stays in the ledger, with no scratch; else `on_disk`, with the items the ledger
/// does not hold as scratch, and the ratio of the items to the budget either way. The
/// parameters are typed, the phases the job keeps are marked, and the plan of a read
/// that its graph file serves keeps every phase, in one stage, with exact figures.
#[test]
fn the_document_of_a_build_says_its_sample_its_regime_and_its_kept_phases() {
    use everygraph_ingest::build::{DirectedFrom, ITEMS, Phase, resident_bytes};
    use everygraph_ingest::hooks::open_with_chunk;

    let (text, input) = build_input(200_000, 150_000, 1 << 16, true);
    let reader =
        open_with_chunk(MemorySource::new(&text[..]), &text_options(&text), 1 << 16).unwrap();
    let site = |kept: &'static [Phase]| planner::BuildSite {
        python: "eg.read(\"e.txt\")",
        command: "everygraph ingest e.txt",
        input: std::path::Path::new("e.txt"),
        input_bytes: text.len() as u64,
        layout: reader.layout(),
        kept,
        directed_from: DirectedFrom::Caller,
        scratch: std::path::Path::new("."),
        scratch_from: Origin::Default,
        scratch_storage: None,
        output: None,
        output_storage: None,
    };
    let m = Machine {
        cores: threads(2),
        ..machine()
    };
    let planned = |input: &BuildInput, budget: u64| {
        planner::build(input, &m, &request(budget, forced(&m))).unwrap()
    };
    let document = |plan: &planner::BuildPlan, kept| json(&plan.to_json(&site(kept)));
    let figure = |value: f64, low: f64, high: f64, basis: &str| serde_json::json!({"value": value, "low": low, "high": high, "basis": basis});
    let no_bound = u64::MAX as f64;

    // How the rows and the identifiers are known.
    for (rows, distinct, blocks, of_rows, of_ids, basis) in [
        (
            0,
            0,
            1,
            figure(0.0, 0.0, 0.0, "exact"),
            figure(0.0, 0.0, 0.0, "sampled"),
            "sampled",
        ),
        (
            1000,
            0,
            4,
            figure(1000.0, 0.0, no_bound, "model"),
            figure(1000.0, 0.0, no_bound, "model"),
            "model",
        ),
        (
            1000,
            100,
            1,
            figure(1000.0, 1000.0, 1000.0, "exact"),
            figure(100.0, 100.0, 2000.0, "sampled"),
            "sampled",
        ),
        (
            1000,
            100,
            3,
            figure(1000.0, 700.0, 1300.0, "sampled"),
            figure(300.0, 100.0, 2000.0, "sampled"),
            "sampled",
        ),
        (
            1000,
            900,
            3,
            figure(1000.0, 700.0, 1300.0, "sampled"),
            figure(2000.0, 900.0, 2000.0, "sampled"),
            "sampled",
        ),
    ] {
        let mut sampled = input.clone();
        (
            sampled.sample.rows,
            sampled.sample.distinct,
            sampled.sample.blocks,
        ) = (rows, distinct, blocks);
        let doc = document(&planned(&sampled, 1 << 30), &[]);
        let what = format!("{rows} rows, {distinct} identifiers, {blocks} blocks");
        let number = |v: &Value| v.as_f64().unwrap();
        for (got, expected) in [
            (&doc["input"]["rows"], &of_rows),
            (&doc["detected"]["ids"]["distinct"], &of_ids),
        ] {
            for key in ["value", "low", "high"] {
                assert_eq!(number(&got[key]), number(&expected[key]), "{what}: {got}");
            }
            assert_eq!(got["basis"], expected["basis"], "{what}: {got}");
        }
        for e in ["peak_memory_bytes", "scratch_bytes", "output_bytes"] {
            assert_eq!(doc["estimate"][e]["basis"], basis, "{what}");
        }
        // An input that was not read claims no range for what it writes.
        let scratch = &doc["estimate"]["scratch_bytes"];
        let output = &doc["estimate"]["output_bytes"];
        assert_eq!(
            scratch["high"] == u64::MAX,
            basis == "model",
            "{what}: {scratch}"
        );
        assert_eq!(
            output["high"] == u64::MAX,
            basis == "model",
            "{what}: {output}"
        );
        assert_eq!(
            output["low"] == 0,
            basis == "model" || rows == 0,
            "{what}: {output}"
        );
    }

    // In memory at a large budget; on disk at the least a build of a hundred times the
    // rows is admitted in.
    let mut many = input.clone();
    many.sample.rows *= 100;
    many.sample.blocks *= 100;
    let mut regimes = Vec::new();
    for (input, budget) in [(&input, 1 << 30), (&many, admitted_least(&many, 2))] {
        let plan = planned(input, budget);
        assert!(plan.fits());
        let doc = document(&plan, &[Phase::Reading]);
        let regime = &doc["regime"];
        let working = regime["working_bytes"].as_u64().unwrap();
        assert!(working > 0);
        // The items the ledger holds, by the build's rule, beside the other holders of
        // the stages that hold items.
        let ledger = everygraph_core::ledger_within(budget, 2, 0);
        let others = plan
            .stages()
            .iter()
            .filter(|s| s.holders.iter().any(|h| h.name == ITEMS))
            .map(|s| {
                let (_, in_ledger) = s.holders.split_last().unwrap();
                let others = in_ledger.iter().filter(|h| h.name != ITEMS);
                others.map(planner::Holder::planned).sum::<u64>()
            })
            .max()
            .unwrap();
        let resident = resident_bytes(ledger - others);
        let scratch = working.saturating_sub(resident);
        let in_memory = working <= resident;
        let name = if in_memory { "in_memory" } else { "on_disk" };
        let because = if in_memory { "build_fits" } else { "ratio" };
        assert_eq!(
            (&regime["name"], &regime["because"]["code"]),
            (&name.into(), &because.into())
        );
        assert_eq!(doc["estimate"]["scratch_bytes"]["value"], scratch, "{doc}");
        assert_eq!(doc["estimate"]["scratch_bytes"]["high"], working, "{doc}");
        let ratio = regime["ratio"].as_f64().unwrap();
        assert!(
            (ratio * budget as f64 - working as f64).abs() < 1.0,
            "{ratio}"
        );

        // The phases the job keeps are marked; each says the regime.
        let phases: Vec<(&str, bool, &str)> = doc["phases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                let text = |key: &str| p[key].as_str().unwrap();
                (text("name"), p["kept"].as_bool().unwrap(), text("regime"))
            })
            .collect();
        let names = ["reading", "identifiers", "building", "checking"];
        let expected: Vec<(&str, bool, &str)> =
            names.iter().map(|&p| (p, p == "reading", name)).collect();
        assert_eq!(phases, expected);
        // The parameters are typed: a flag is a boolean.
        assert_eq!(doc["parameters"]["directed"], true);
        regimes.push(name);
    }
    assert_eq!(regimes, ["in_memory", "on_disk"]);
    // On disk below 1×, at every budget from the least to the one in memory, the reason
    // says what the rest of the build leaves for the items (E17 of
    // `design/preview/explain.md`): what the build's rule gives them of the ledger less
    // the other holders of the stages that hold items, never 0 B.
    let least = admitted_least(&many, 2);
    let mut below = 0;
    // Refused budgets too, of the small input below its least: there the other holders
    // take the budget, and the items may get nothing.
    let small = admitted_least(&input, 2);
    let refused = [small / 8, small / 4, small / 2, small - 1].map(|b| (&input, b));
    let sweep = (0..64).map(|i| (&many, least + least * i / 8));
    for (input, budget) in refused.into_iter().chain(sweep) {
        let plan = planned(input, budget);
        let doc = document(&plan, &[Phase::Reading]);
        let regime = &doc["regime"];
        let working = regime["working_bytes"].as_u64().unwrap();
        let others = plan
            .stages()
            .iter()
            .filter(|s| s.holders.iter().any(|h| h.name == ITEMS))
            .map(|s| {
                let (_, in_ledger) = s.holders.split_last().unwrap();
                let others = in_ledger.iter().filter(|h| h.name != ITEMS);
                others.map(planner::Holder::planned).sum::<u64>()
            })
            .max()
            .unwrap();
        let room = everygraph_core::ledger_within(budget, 2, 0).saturating_sub(others);
        let resident = resident_bytes(room);
        let on_disk = regime["name"] == "on_disk";
        let left = (on_disk && working < budget && resident > 0).then_some(resident);
        assert_eq!(regime["because"]["bytes"].as_u64(), left, "{doc}");
        // What the items may hold is less than the items: they are on disk for that.
        assert!(left.is_none_or(|l| l < working), "{doc}");
        below += u32::from(left.is_some());
    }
    assert!(below > 0, "no build on disk below 1×");
    let (_, undirected) = build_input(1_000, 100, 1 << 16, false);
    let doc = document(&planned(&undirected, 1 << 30), &[]);
    assert_eq!(doc["parameters"]["directed"], false);

    // A read that its graph file serves, from a plan that its budget refused: one stage,
    // the opening, every phase kept, and exact figures.
    let refused = planned(&input, 1 << 20);
    assert!(!refused.fits());
    let (held, output) = (123_456, 7_654_321);
    let served = refused.served(held, output);
    assert!(served.fits() && served.refusal().is_none());
    assert_eq!(served.run_bytes(), held);
    let stages: Vec<&str> = served.stages().iter().map(|s| s.name).collect();
    assert_eq!(stages, ["opening"]);
    let doc = document(&served, &[]);
    check_schema("plan:1", &doc);
    let kept: Vec<bool> = doc["phases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["kept"].as_bool().unwrap())
        .collect();
    assert_eq!(kept, [true; 4]);
    let regime = &doc["regime"];
    assert_eq!(
        (&regime["name"], &regime["because"]["code"]),
        (&"in_memory".into(), &"fits".into())
    );
    assert_eq!(
        (regime["working_bytes"].as_u64(), regime["ratio"].as_f64()),
        (Some(0), Some(0.0))
    );
    let exact = |value: u64| serde_json::json!({"value": value, "low": value, "high": value, "basis": "exact"});
    assert_eq!(
        doc["estimate"]["peak_memory_bytes"],
        exact(served.peak_bytes())
    );
    assert_eq!(doc["estimate"]["scratch_bytes"], exact(0));
    assert_eq!(doc["estimate"]["output_bytes"], exact(output));
    assert!(served.peak_bytes() > held && served.peak_bytes() < refused.peak_bytes());
}

/// At a cut, a build on several threads that does not fit also names a budget on one
/// thread, and the build completes at it on one thread. The way passes the checkpoints
/// before the cut (`BuildPlan::first_one`): where the cut needs less on one thread than
/// the admission or the identifiers do, the way is their least, and one byte below it
/// the build on one thread is refused before its cut. A budget is called the smallest
/// on one thread only when one byte less does not complete there; where it rests on the
/// dictionary's working set, or is the budget given at the transposition's cut, it is
/// one that works, and one byte less completes too.
#[test]
fn the_way_on_one_thread_at_a_cut_passes_the_checkpoints_before_it() {
    use planner::Note;

    /// What one byte below the way does on one thread.
    #[derive(Debug, PartialEq)]
    enum Below {
        /// Refused at the same cut, with the way as its smallest budget.
        Cut,
        /// Refused before the cut: before any work, or once the identifiers are read.
        Before,
        Completes,
    }
    for (nodes, text_keys, block, cores, transposed, smallest, below) in [
        // The cut binds on one thread too.
        (2_000, false, 4 << 20, 2, false, true, Below::Cut),
        (260_000, true, 4 << 20, 8, false, true, Below::Cut),
        // The admission, then the identifiers, bind on one thread.
        (40_000, false, 4_096, 8, false, true, Below::Before),
        (40_000, true, 4_096, 8, false, true, Below::Before),
        // The dictionary's working set; the budget given at the transposition's cut.
        (260_000, true, 4_096, 8, false, false, Below::Completes),
        (2_000, false, 4_096, 8, true, false, Below::Completes),
    ] {
        let prefix = if text_keys { "n" } else { "" };
        let (text, mut input) = build_keys(140_000, nodes, block, transposed, prefix);
        input.options.in_adjacency = transposed;
        let what = format!("{nodes} nodes, text: {text_keys}, blocks of {block}, {cores} threads");
        // From the least the build is admitted in, the budgets its checkpoints name up
        // to the first refusal that names one thread apart.
        let mut budget = admitted_least(&input, cores);
        let named = loop {
            match gated(&text, block, &input, cores, budget) {
                Built::AtCut(named) if named.identifiers || named.one.is_none() => {
                    assert!(named.needs > budget, "{what}: {named:?}");
                    budget = named.needs;
                }
                Built::AtCut(named) => break named,
                other => panic!("{what} at {budget}: {other:?}"),
            }
        };
        let one = named.one.expect("a way on one thread");
        assert!(named.exact && !named.identifiers, "{what}: {named:?}");
        let note = if smallest {
            Note::SmallestOnOne(one)
        } else {
            Note::WorksOnOne(one)
        };
        assert_eq!(named.one_note, Some(note), "{what}");
        assert!(admitted_least(&input, 1) <= one && one <= budget, "{what}");
        let on_one = |budget| gated(&text, block, &input, 1, budget);
        assert!(matches!(on_one(one), Built::Done(_)), "{what}");
        let under = match on_one(one - 1) {
            Built::Done(_) => Below::Completes,
            Built::Before => Below::Before,
            Built::AtCut(n) if n.identifiers => Below::Before,
            Built::AtCut(n) if n.exact && n.needs == one && n.one.is_none() => Below::Cut,
            other => panic!("{what} at {}: {other:?}", one - 1),
        };
        assert_eq!(under, below, "{what}");
    }
}
