use super::*;

// ---- Builds -------------------------------------------------------------------------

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
    let input = BuildInput {
        sample,
        options,
        python: "eg.read(\"e.txt\", ".to_owned(),
    };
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
    use everygraph_ingest::build::{Silent, build};
    use everygraph_ingest::hooks::open_with_chunk;
    use everygraph_ingest::ids::MemoryScratch;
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
    let memory = Memory::from(claim);
    let reader = open_with_chunk(MemorySource::new(text), &text_options(text), block);
    let checkpoint = planner::Checkpoint::new(&plan, &memory, &Silent);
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
            let identifiers = checkpoint.identified().is_some_and(|p| !p.fits());
            Built::AtCut(Named {
                identifiers,
                needs,
                exact,
                one,
            })
        }
        (Err(e), None) if rival.others[0].get().is_some() => Built::Past(e.to_string()),
        (Err(e), None) => Built::Failed(e.to_string()),
        (Ok(_), Some(refusal)) => panic!("a build that completed was refused: {refusal:?}"),
    }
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
            let apart =
                cores > 1 && (one <= budget || planner::rounded(one) != planner::rounded(all));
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
                    memory: (one > budget).then_some(one),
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
        let options = *planner::build(&input, &m, &request(least, Force::default())).unwrap().options();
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
        panic!("a least on one thread: {at:?}");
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
        python: "eg.read(\"e.txt\", ".to_owned(),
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
/// out-adjacency needs and does not call it exact; there the transposition's cut refuses
/// it with an exact smallest budget S, also one byte below S, and S completes, on one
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
        python: "eg.read(\"e.txt\", ".to_owned(),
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
        python: "eg.read(\"e.txt\", ".to_owned(),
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
        let plan = planner::build(input, &m, &request(s, Force::default())).unwrap();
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
            let plan = planner::build(&input, &m, &request(budget, Force::default())).unwrap();
            let (plan, claim) = plan.admit(&root).unwrap();
            let failing = Failing::new(claim, k);
            let memory = Memory::new(Arc::clone(&failing) as Arc<dyn MemoryAccountant>);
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
            let refused = failing.failed();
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
