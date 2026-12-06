use super::*;

// ---- Admission ------------------------------------------------------------------------

/// The text of a plan decided after counting (`design/preview/explain.md` § 5): two
/// `fits` lines, with what counting holds and what it counts, then the most after; the
/// holder counted first with its range, on a line of its own under a long name, and the
/// stage with the range of the two, aligned alike in ASCII; and at the checkpoint, the
/// refusal of what the run counted, with one budget on the threads it was forced to.
#[test]
fn a_plan_decided_after_counting_says_what_it_counts() {
    use counting::KEPT;

    let op = counting::COUNTING.call([]).unwrap();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let g = counted_graph(1 << 20, 1 << 24, 1000, false, false);
    let plenty = planner::plan(&op, &g, &machine(), &request(PLENTY, one)).unwrap();
    let budget = plenty.counting_bytes().midpoint(plenty.peak_bytes());
    let p = planner::plan(&op, &g, &machine(), &request(budget, one)).unwrap();
    assert_eq!(p.band(), planner::Band::Checkpoint);
    let text = p.shown(planner::Surface::Python).to_string();
    let lines: Vec<&str> = text.lines().collect();
    // What counting holds, the budget between it and the most, and the most hold the
    // readers' buffers, the kernels' figure: they are `#`.
    assert_eq!(
        lines[1..3].iter().map(|l| hidden(l)).collect::<Vec<_>>(),
        [
            "  fits     # of # budget (memory=) to count the entries it keeps,",
            "           then up to #: decided once they are counted",
        ],
        "{text}"
    );
    let (header, stages) = text
        .split_once("  stages\n")
        .unwrap()
        .1
        .split_once('\n')
        .unwrap();
    assert_eq!(
        hidden(header),
        "    counting, at its peak                             # … #"
    );
    assert!(
        stages.starts_with(
            "      graph indexes                                             1.0 MB
      counts                     1,048,576 × 8 bytes            8.4 MB
      kept entries, 8 bytes each and a node
                                 counted first         8.4 MB … 143 MB
      spare                      1,048,576 × 64 bytes        ≤ 67.1 MB
"
        ),
        "{text}"
    );
    // In ASCII, `<=` and `...` take the room of the padding: each figure ends where it
    // does in Unicode.
    let ascii = p.shown(planner::Surface::Python).ascii().to_string();
    assert_eq!(ascii.lines().count(), lines.len());
    for (a, u) in ascii.lines().zip(&lines) {
        let swapped = u.replace('≤', "<=").replace('…', "...");
        let words = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(a.chars().count(), u.chars().count(), "{a}");
        assert_eq!(words(a), words(&swapped), "{a}");
    }
    // The run counts more than the budget holds: refused there, with what it counted.
    let refused = p.counted(&[(KEPT, 8 << 24)]);
    let r = refused.refusal().unwrap();
    assert_eq!(r.message, "Not enough memory to go on.");
    assert_eq!(
        hidden(&r.why),
        "counting needs #, now counted exactly. The budget is #."
    );
    let ways: Vec<(String, &str)> = r
        .ways_forward
        .iter()
        .map(|w| (hidden(&w.command), w.note.as_str()))
        .collect();
    assert_eq!(
        ways,
        [(
            "--memory #".to_owned(),
            "the smallest budget that works for this graph"
        )]
    );
}

/// `text` with each figure, a number and its unit, as `#`.
fn hidden(text: &str) -> String {
    const UNITS: [&str; 5] = ["TB", "GB", "MB", "kB", "B"];
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c.is_ascii_digit() {
            rest = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == ',' || c == '.');
            let unit = [" ", ""].into_iter().find_map(|gap| {
                let r = rest.strip_prefix(gap)?;
                let u = UNITS.iter().find(|u| {
                    r.strip_prefix(**u)
                        .is_some_and(|r| !r.starts_with(char::is_alphanumeric))
                })?;
                Some(gap.len() + u.len())
            });
            rest = &rest[unit.unwrap_or(0)..];
            out.push('#');
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// A run admitted to its checkpoint on one thread, refused there: the sentence says what
/// it counted on its thread, and when the budget for all the threads the call takes
/// rounds above the smallest, the refusal offers both (P-14), as before any work.
#[test]
fn a_refusal_at_the_checkpoint_offers_the_budget_for_all_threads() {
    use counting::KEPT;

    let op = counting::TALLYING.call([]).unwrap();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let g = counted_graph(1 << 20, 1 << 24, 1000, false, false);
    let alone = planner::plan(&op, &g, &machine(), &request(PLENTY, one)).unwrap();
    let budget = alone.counting_bytes().midpoint(alone.peak_bytes());
    let p = planner::plan(&op, &g, &machine(), &request(budget, Force::default())).unwrap();
    assert_eq!(
        (p.band(), p.threads()),
        (planner::Band::Checkpoint, threads(1))
    );
    let refused = p.counted(&[(KEPT, 8 << 24)]);
    assert_eq!(refused.threads(), threads(1));
    let r = refused.refusal().unwrap();
    assert_eq!(
        r.why,
        "tallying needs 247 MB, now counted exactly. The budget is 146 MB."
    );
    let ways: Vec<(&str, &str)> = r
        .ways_forward
        .iter()
        .map(|w| (w.command.as_str(), w.note.as_str()))
        .collect();
    assert_eq!(
        ways,
        [
            (
                "--memory 300MB",
                "the smallest budget that works for this graph (1 thread)"
            ),
            ("--memory 600MB", "the budget for all 16 threads"),
        ]
    );
}

/// The accountant of a run. When the run first reserves the entries it keeps, which is
/// after its checkpoint, it notes what the process's ledger holds, and another call
/// takes all that the ledger has left: from there on only the run's claim pays.
struct Watch {
    run: Arc<Budget>,
    root: Arc<Budget>,
    seen: Mutex<Option<(u64, everygraph_core::Reservation)>>,
}

impl MemoryAccountant for Watch {
    fn try_reserve(
        &self,
        purpose: &'static str,
        kind: MemoryKind,
        bytes: u64,
    ) -> Result<(), InsufficientBudget> {
        let mut seen = self.seen.lock().unwrap();
        if purpose == counting::KEPT && seen.is_none() {
            let (held, left) = (self.root.used(), self.root.limit() - self.root.used());
            let others = Memory::from(Arc::clone(&self.root));
            let other = others.reserve("a later call", MemoryKind::Anonymous, left);
            *seen = Some((held, other.unwrap()));
        }
        drop(seen);
        self.run.try_reserve(purpose, kind, bytes)
    }

    fn release(&self, purpose: &'static str, kind: MemoryKind, bytes: u64) {
        self.run.release(purpose, kind, bytes);
    }

    fn available(&self) -> u64 {
        self.run.available()
    }

    fn pages(&self) -> Pages {
        self.run.pages()
    }

    fn trim_claim(&self, bytes: u64) {
        self.run.trim_claim(bytes);
    }
}

/// What a call left: the result's bits or the error of its run, the estimate its run
/// recorded, the phases that began, what the process's ledger held for it when it was
/// admitted and when it reserved after its checkpoint, and what the ledger still held
/// for it once its grant was dropped, its session alive.
struct Admitted {
    plan: Plan,
    out: Result<Vec<u64>, RunError>,
    estimate: Option<u64>,
    began: usize,
    claimed: u64,
    counted: Option<u64>,
    left: u64,
}

/// Plans `op` on `s` under `budget` with `force` inside `root`, admits it and runs it in
/// its grant; the refusal of a plan that is not admitted. As its first phase begins,
/// another call takes all that the ledger has left, and a later call does so again once
/// the run has counted ([`Watch`]): an admitted call has its claim, and needs no more.
/// When the call is over, the ledger holds for it what its session keeps.
fn admitted(
    s: &Stored,
    op: &Call,
    (budget, force): (u64, Force),
    root: &Arc<Budget>,
) -> Result<Admitted, Box<Refusal>> {
    let mut session = Session::new();
    let ask = request(budget, force).within(root, s.graph().held);
    let plan = planner::plan(op, &s.graph(), &machine(), &ask).unwrap();
    let before = root.used();
    let grant = plan
        .admit(root, &mut session)
        .map_err(|refused| Box::new(refused.refusal().unwrap().clone()))?;
    let claimed = root.used() - before;
    let began = AtomicUsize::new(0);
    let lists = s.lists(grant.plan().regime() == Regime::Mapped);
    let (others, other) = (Memory::from(Arc::clone(root)), Mutex::new(None));
    let begin = |_: &planner::Phase| {
        if began.fetch_add(1, Ordering::Relaxed) == 0 {
            let left = root.limit() - root.used();
            *other.lock().unwrap() = Some(
                others
                    .reserve("another call", MemoryKind::Anonymous, left)
                    .unwrap(),
            );
        }
    };
    let watch = Arc::new(Watch {
        run: Arc::clone(grant.budget()),
        root: Arc::clone(root),
        seen: Mutex::new(None),
    });
    let memory = Memory::new(Arc::clone(&watch) as Arc<dyn MemoryAccountant>);
    let out = execute(grant.plan(), &lists, &memory, &mut session, &begin, None);
    let estimate = out.as_ref().ok().and_then(|o| o.run.estimate);
    let out = out.map(|o| bits(&o));
    assert!(grant.peak() <= grant.plan().budget(), "{}", op.name());
    let other = other.into_inner().unwrap().map_or(0, |held| held.bytes());
    let seen = watch.seen.lock().unwrap().take();
    let counted = seen.map(|(held, _)| held - before - other);
    let plan = grant.plan().clone();
    drop((memory, grant));
    let left = root.used() - before;
    assert_eq!(left, session.held_bytes(), "{}", op.name());
    Ok(Admitted {
        plan,
        out,
        estimate,
        began: began.into_inner(),
        claimed,
        counted,
        left,
    })
}

/// A directed graph whose file holds no in-lists: a run that needs them builds them.
fn one_way(n: u32, m: usize, seed: u64) -> Stored {
    Stored {
        inn: None,
        ..directed(n, m, seed)
    }
}

/// Admission in three bands (ADR 0031, step 1; ux-contract P-22), for every entry that
/// declares a checkpoint and has a bound, the registry's and one made here, on several
/// graphs, also on a raw copy and on in-lists that the run builds first. With `high` the
/// plan's peak and `least` what it holds until its checkpoint: a budget of `high` runs;
/// one below `least` is refused before any work, naming `high`; one in between runs to
/// the checkpoint, and there continues, or is refused with `when: "checkpoint"` and the
/// exact smallest budget S: every budget below S is refused there naming S, and S runs,
/// with S as the estimate its result records. A grant holds the whole budget until the
/// run is decided; a run that counted holds the plan of what it counted, and the ledger
/// has the rest for other calls. A refusal at either point leaves the ledger at what it
/// held before the call, whatever the run built, and the graph file byte for byte,
/// which `verify --deep` accepts.
#[test]
fn a_call_with_a_checkpoint_is_admitted_in_three_bands_and_refused_without_a_trace() {
    use everygraph_format::verify::{Depth, verify};

    let mut entries = everygraph_engine::operations();
    entries.push(&counting::COUNTING);
    let mut decided = [0, 0];
    let graphs = [
        (small(), Force::default()),
        (star(300), Force::default()),
        (path(300), Force::default()),
        (band(2000), Force::default()),
        (path(3000), raw_tier()),
        (star(300), raw_tier()),
        (one_way(3000, 4000, 7), Force::default()),
    ];
    for (s, force) in graphs {
        let file = s.file.source().as_slice().unwrap().to_vec();
        let held = s.graph().held;
        let own = held + PROCESS_RESERVE;
        let calls = entries
            .iter()
            .filter(|e| e.checkpoint.is_some())
            .flat_map(|e| e.variants(s.nodes() / 2));
        for op in calls {
            let what = format!(
                "{} {:?} on {} nodes, {:?}",
                op.name(),
                op.parameters(),
                s.nodes(),
                force.tier
            );
            let root = process(PLENTY, held);
            let baseline = root.used();
            let unchanged = |what: &str| {
                assert_eq!(root.used(), baseline, "{what}");
                assert_eq!(s.file.source().as_slice().unwrap(), &file[..], "{what}");
                let source = MemorySource::new(file.clone());
                let report = verify(&source, Depth::Deep, &Memory::unlimited()).unwrap();
                assert!(report.is_intact(), "{what}");
            };
            let wide = admitted(&s, &op, (PLENTY, force), &root).unwrap();
            let expected = wide.out.unwrap();
            let (least, high) = (wide.plan.counting_bytes(), wide.plan.peak_bytes());
            assert!(least < high, "{what}: nothing to count");
            assert_eq!(wide.plan.band(), planner::Band::Run, "{what}");
            let phases = wide.plan.phases().len();
            let builds = force.tier.is_some() || s.directed;
            assert_eq!(phases, 1 + usize::from(builds), "{what}");
            assert_eq!(wide.left > 0, builds, "{what}");

            // Within the budget: it runs, on a claim of its peak, lowered to the plan of
            // what it counted once it has.
            let fits = admitted(&s, &op, (high, force), &root).unwrap();
            assert_eq!(fits.plan.band(), planner::Band::Run, "{what}");
            assert_eq!(fits.claimed, high - own, "{what}");
            assert_eq!(fits.counted, fits.estimate.map(|e| e - own), "{what}");
            assert_eq!(fits.out.unwrap(), expected, "{what}");

            // The least above the budget: refused before any work.
            let refused = admitted(&s, &op, (least - 1, force), &root).err().unwrap();
            assert_eq!(refused.when, planner::When::Before, "{what}");
            let named = refused.shortfall.as_ref().unwrap().smallest_budget_bytes;
            assert_eq!(named, Some(high), "{what}");
            assert!(!refused.to_json().contains("\"when\""), "{what}");
            unchanged(&what);

            // In between: decided at the checkpoint, with the exact smallest budget.
            let (mut exact, mut smallest) = (None, None);
            let step = ((high - least) / 16).max(1);
            let mut budgets: Vec<u64> = (least..high).step_by(step as usize).collect();
            budgets.push(high - 1);
            for b in budgets {
                let run = admitted(&s, &op, (b, force), &root).unwrap();
                assert_eq!(run.plan.band(), planner::Band::Checkpoint, "{what} at {b}");
                assert_eq!(run.claimed, b - own, "{what} at {b}");
                assert_eq!(run.began, phases, "{what} at {b}");
                let doc = json(&run.plan.to_json());
                check_schema("plan:1", &doc);
                let peak = &doc["estimate"]["peak_memory_bytes"];
                assert_eq!(
                    (doc["fits"].as_bool(), peak["high"].as_u64()),
                    (Some(true), Some(b))
                );
                assert!(
                    run.plan
                        .to_string()
                        .contains("decided once they are counted")
                );
                match run.out {
                    Ok(bits) => {
                        assert_eq!(bits, expected, "{what} at {b}");
                        assert!(
                            exact.is_none_or(|s| s <= b),
                            "{what}: ran at {b} below {exact:?}"
                        );
                        exact = exact.or(Some(b));
                        // The estimate of a run that counted is the peak of what it
                        // counted, and so is what it holds of the ledger from there on.
                        let counted = run.estimate.unwrap();
                        assert!(counted <= b, "{what} at {b}: {counted}");
                        assert!(smallest.is_none_or(|s| s == counted), "{what} at {b}");
                        assert_eq!(run.counted, Some(counted - own), "{what} at {b}");
                        decided[0] += 1;
                    }
                    Err(RunError::Refused(r)) => {
                        assert_eq!(r.when, planner::When::Checkpoint, "{what} at {b}");
                        // The session keeps nothing the run built.
                        assert_eq!((run.left, run.counted), (0, None), "{what} at {b}");
                        let doc = json(&r.to_json());
                        check_schema("error:1", &doc);
                        assert_eq!(doc["when"], "checkpoint");
                        assert_eq!(doc["changed"], false);
                        let shortfall = r.shortfall.as_ref().unwrap();
                        assert_eq!(shortfall.budget_bytes, b);
                        let named = shortfall.smallest_budget_bytes.unwrap();
                        assert!(b < named && named <= high, "{what} at {b}: {named}");
                        assert!(smallest.is_none_or(|s| s == named), "{what} at {b}");
                        smallest = Some(named);
                        assert!(exact.is_none(), "{what}: refused at {b} above {exact:?}");
                        // The budget it names runs, and one byte less does not.
                        let at = admitted(&s, &op, (named, force), &root).unwrap();
                        assert_eq!(at.out.unwrap(), expected, "{what} at {named}");
                        let below = admitted(&s, &op, (named - 1, force), &root).unwrap();
                        let Err(RunError::Refused(again)) = below.out else {
                            panic!("{what}: ran below {named}");
                        };
                        let again = again.shortfall.as_ref().unwrap().smallest_budget_bytes;
                        assert_eq!(again, Some(named), "{what}");
                        decided[1] += 1;
                    }
                    Err(e) => panic!("{what} at {b}: {e}"),
                }
                unchanged(&what);
            }
        }
    }
    assert!(decided[0] > 0 && decided[1] > 0, "{decided:?}");
}

/// A call with a checkpoint ahead and a holder of no bound is decided at its checkpoint
/// at every budget, on a claim of its whole budget: its peak counts that holder at
/// nothing, so a claim of the peak would leave what the run counts to whichever call
/// takes it first. Once it has counted, it holds the plan of what it counted. Below
/// what it holds until its checkpoint it is refused before any work, with no smallest
/// budget; from there to the exact smallest budget S it is refused at the checkpoint
/// naming S, the ledger at what it held before; from S on it runs, though another call
/// holds all that the ledger has left. A run that says nothing of that holder at its
/// checkpoint still has no bound, and keeps its whole claim.
#[test]
fn a_call_without_a_bound_holds_its_whole_budget_until_it_has_counted() {
    for (s, force) in [
        (small(), Force::default()),
        (star(300), Force::default()),
        (path(3000), raw_tier()),
        (one_way(3000, 4000, 7), Force::default()),
    ] {
        let held = s.graph().held;
        let own = held + PROCESS_RESERVE;
        for op in counting::GATHERING.variants(0) {
            let what = format!("{:?} on {} nodes", op.parameters(), s.nodes());
            let root = process(PLENTY, held);
            let baseline = root.used();
            let wide = admitted(&s, &op, (PLENTY, force), &root).unwrap();
            assert!(!wide.plan.bounded(), "{what}");
            assert_eq!(wide.plan.band(), planner::Band::Checkpoint, "{what}");
            assert_eq!(wide.claimed, PLENTY - own, "{what}");
            if op.parameters().contains(&("keep", "unsaid".to_owned())) {
                // The plan of what it counted has no bound either: the claim stays.
                assert_eq!(wide.counted, Some(PLENTY - own), "{what}");
                assert_eq!(wide.estimate, Some(wide.plan.peak_bytes()), "{what}");
                assert!(wide.out.is_ok(), "{what}");
                continue;
            }
            let (least, exact) = (wide.plan.counting_bytes(), wide.estimate.unwrap());
            assert!(
                least <= wide.plan.peak_bytes() && wide.plan.peak_bytes() < exact,
                "{what}"
            );
            assert_eq!(wide.counted, Some(exact - own), "{what}");
            let expected = wide.out.unwrap();

            let refused = admitted(&s, &op, (least - 1, force), &root).err().unwrap();
            assert_eq!(refused.when, planner::When::Before, "{what}");
            assert_eq!(
                refused.shortfall.as_ref().unwrap().smallest_budget_bytes,
                None
            );
            for b in [least, least.midpoint(exact), exact - 1] {
                let run = admitted(&s, &op, (b, force), &root).unwrap();
                assert_eq!(run.plan.band(), planner::Band::Checkpoint, "{what} at {b}");
                assert_eq!(run.claimed, b - own, "{what} at {b}");
                let Err(RunError::Refused(r)) = run.out else {
                    panic!("{what}: ran at {b}, below {exact}");
                };
                assert_eq!(r.when, planner::When::Checkpoint, "{what} at {b}");
                let named = r.shortfall.as_ref().unwrap().smallest_budget_bytes;
                assert_eq!(named, Some(exact), "{what} at {b}");
                assert_eq!((run.left, root.used()), (0, baseline), "{what} at {b}");
            }
            for b in [exact, exact + 1, 2 * exact] {
                let run = admitted(&s, &op, (b, force), &root).unwrap();
                assert_eq!(run.plan.band(), planner::Band::Checkpoint, "{what} at {b}");
                assert_eq!(run.claimed, b - own, "{what} at {b}");
                assert_eq!(run.counted, Some(exact - own), "{what} at {b}");
                assert_eq!(run.estimate, Some(exact), "{what} at {b}");
                assert_eq!(run.out.unwrap(), expected, "{what} at {b}");
            }
            assert_eq!(root.used(), baseline, "{what}");
        }
    }
}

/// The plan of a run that counted is the plan of the run as it runs: on its threads, in
/// its regime, on its tier and with the read window of its stream, also where the same
/// call planned afresh with those counts would choose another regime, more threads or a
/// wider window. Here the page cache can keep the edges beside what the run counted, and
/// not beside its upper bound: the run streams, and its plan at the checkpoint counts
/// the stream. A count below a holder's least counts as its least, so the plan of what
/// a run counted is never below what the run holds until its checkpoint.
#[test]
fn the_plan_of_a_run_that_counted_keeps_its_threads_regime_tier_and_window() {
    use counting::KEPT;

    let op = counting::COUNTING.call([]).unwrap();
    let ask = request(PLENTY, Force::default());
    let same = |p: &Plan, counted: &Plan| {
        assert_eq!(
            (
                counted.threads(),
                counted.regime(),
                counted.tier(),
                counted.window()
            ),
            (p.threads(), p.regime(), p.tier(), p.window())
        );
        assert_eq!(counted.counting_bytes(), counted.peak_bytes());
    };
    for (nodes, entries) in [(1000, 50_000), (1 << 20, 1 << 26)] {
        let mut g = counted_graph(nodes, entries, 1000, false, false);
        g.stored = Some(planner::Stored {
            cached: Some(0),
            direct: Ok(()),
        });
        let in_memory = planner::plan(&op, &g, &machine(), &ask).unwrap();
        assert_eq!(in_memory.regime(), Regime::InMemory);
        let available = in_memory.peak_bytes() + g.data_bytes - 1;
        let m = Machine {
            memory: Some(SystemMemory::new(1 << 50, available, None, None)),
            ..machine()
        };
        let p = planner::plan(&op, &g, &m, &ask).unwrap();
        assert_eq!(p.regime(), Regime::Streamed, "{p}");
        let counted = p.counted(&[(KEPT, 0)]);
        same(&p, &counted);
        assert!(counted.fits() && counted.peak_bytes() + 8 * entries <= p.peak_bytes());
        // A run admitted to its checkpoint took fewer threads to fit: it keeps them.
        let one = Force {
            threads: Some(threads(1)),
            ..Force::default()
        };
        let high = planner::plan(&op, &g, &machine(), &request(PLENTY, one)).unwrap();
        let below = request(high.peak_bytes() - 1, Force::default());
        let p = planner::plan(&op, &g, &machine(), &below).unwrap();
        assert_eq!(
            (p.band(), p.threads().get()),
            (planner::Band::Checkpoint, 1)
        );
        let counted = p.counted(&[(KEPT, 0)]);
        same(&p, &counted);
        assert!(counted.fits());
        // The least of the kept entries is 8 bytes a node: a smaller count counts as it.
        let kept = |p: &Plan| {
            let phase = p.stages().last().unwrap();
            *phase.holders.iter().find(|h| h.name == KEPT).unwrap()
        };
        let least = 8 * u64::from(nodes);
        assert_eq!(
            (kept(&counted).least, kept(&counted).most),
            (least, Some(least))
        );
        let nothing = p.counted(&[(KEPT, 0), ("spare", 0)]);
        assert_eq!(nothing.peak_bytes(), p.counting_bytes());
        // A stream admitted to its checkpoint reads through the smallest window, and
        // its readers keep it: the plan of what it counted counts no wider one, though
        // the budget then has room for it.
        let stream = Force {
            regime: Some(Regime::Streamed),
            ..one
        };
        let floor = planner::plan(&op, &g, &machine(), &request(1, stream)).unwrap();
        let below = request(floor.peak_bytes() - 1, stream);
        let p = planner::plan(&op, &g, &machine(), &below).unwrap();
        assert_eq!(
            (p.band(), p.regime()),
            (planner::Band::Checkpoint, Regime::Streamed)
        );
        let wider = planner::plan(&op, &g, &machine(), &request(PLENTY, stream)).unwrap();
        assert!(p.window() < wider.window());
        let counted = p.counted(&[(KEPT, 0)]);
        same(&p, &counted);
        assert!(counted.fits());
    }
}
