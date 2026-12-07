use super::*;

/// The raw copy is built only when a plan forces it; a later search of the whole graph
/// reads the copy the session holds while its plan fits the budget. Scans and a search
/// cut at a depth never read it.
#[test]
fn the_raw_copy_is_built_only_on_request_and_read_while_it_fits() {
    let s = small();
    let bfs = search(0, None, "out");
    let reference = bits(&s.in_memory(&bfs).unwrap());
    let force = Force {
        threads: Some(threads(4)),
        ..Force::default()
    };
    let raw = Force {
        tier: Some(Tier::Raw),
        ..force
    };
    let mut session = Session::new();
    for _ in 0..8 {
        let (plan, got, _) = planned(&s, &bfs, PLENTY, force, &mut session);
        assert_eq!(got.unwrap(), reference);
        assert!(plan.tier() == Tier::Compressed && !plan.builds_raw());
    }
    let (plan, got, _) = planned(&s, &bfs, PLENTY, raw, &mut session);
    assert_eq!(got.unwrap(), reference);
    assert!(plan.builds_raw());
    let names: Vec<&str> = plan.phases().iter().map(|p| p.name).collect();
    assert_eq!(names, ["decoding", "bfs"]);
    let (plan, got, _) = planned(&s, &bfs, PLENTY, force, &mut session);
    assert_eq!(got.unwrap(), reference);
    assert!(plan.tier() == Tier::Raw && !plan.builds_raw());
    let near = search(0, Some(1), "out");
    for op in [wcc(), near] {
        let (plan, got, _) = planned(&s, &op, PLENTY, force, &mut session);
        assert!(got.is_ok() && plan.tier() == Tier::Compressed && !plan.builds_raw());
    }
    // A held copy is read exactly while the plan on it fits.
    let on_copy = planned(&s, &bfs, PLENTY, raw, &mut session).0;
    assert!(!on_copy.builds_raw());
    let tight = on_copy.peak_bytes();
    let tier = |budget, session: &mut Session| planned(&s, &bfs, budget, force, session).0.tier();
    assert_eq!(tier(tight, &mut session), Tier::Raw);
    assert_eq!(tier(tight - 1, &mut session), Tier::Compressed);
    // At that budget, on a graph whose arrays take many pages, each stage of the run on
    // the copy reserves no more than the plan counts.
    let s = path(200_000);
    let mut session = Session::new();
    planned(&s, &bfs, PLENTY, raw, &mut session).1.unwrap();
    let tight = planned(&s, &bfs, PLENTY, raw, &mut session).0.peak_bytes();
    let (plan, got, accountant) = planned_budget(&s, &bfs, tight, force, &mut session);
    assert!(plan.tier() == Tier::Raw && !plan.builds_raw(), "{plan:?}");
    assert_eq!(got.unwrap(), bits(&s.in_memory(&bfs).unwrap()));
    check_stages(&plan, &accountant, s.graph().held, "bfs on a held copy");
}

/// A search builds the raw copy, then k-core runs in the same budget: the copy counts
/// in its plan, it does not fit beside k-core, so the plan drops it first and the run
/// fits. Beside an operation it fits with, the copy is kept and counted.
#[test]
fn a_held_copy_counts_in_every_plan_and_is_dropped_when_it_does_not_fit() {
    let s = path(20_001);
    let bfs = search(0, None, "out");
    let core = kcore();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let raw = Force {
        tier: Some(Tier::Raw),
        ..one
    };
    let ledger = |p: Plan| p.peak_bytes() - p.reserve();
    let with_raw = ledger(planned(&s, &bfs, PLENTY, raw, &mut Session::new()).0);
    let alone = ledger(planned(&s, &core, PLENTY, one, &mut Session::new()).0);
    let room = (with_raw * 10 / 9 + 1).max(alone);
    let budget = room + everygraph_core::reserve(1, s.graph().bytes, room);
    let accountant = Arc::new(Budget::new(budget));
    let memory = Memory::from(Arc::clone(&accountant));
    let mut session = Session::new();
    let (plan, got) = planned_in(&s, &bfs, budget, raw, &mut session, &memory);
    assert!(got.is_ok() && plan.builds_raw(), "{plan:?}");
    let held = session.raw_bytes().expect("the copy is built");
    assert!(
        alone + held > room,
        "the test needs a copy that does not fit beside"
    );
    let (plan, got) = planned_in(&s, &core, budget, one, &mut session, &memory);
    assert!(plan.fits() && plan.drops(Rep::Raw), "{plan:?}");
    assert_eq!(got.unwrap(), bits(&s.in_memory(&core).unwrap()));
    assert!(session.raw_bytes().is_none());
    // Beside an operation that fits with it, the copy is kept and counted.
    let mut kept = Session::new();
    let _ = planned(&s, &bfs, PLENTY, raw, &mut kept);
    let held = kept.raw_bytes().unwrap();
    let (plan, _, _) = planned(&s, &degrees(), PLENTY, one, &mut kept);
    let degrees = planned(&s, &degrees(), PLENTY, one, &mut Session::new()).0;
    let ledger = |p: &Plan| p.peak_bytes() - p.reserve();
    assert!(!plan.drops(Rep::Raw) && ledger(&plan) == ledger(&degrees) + held);
    assert!(kept.raw_bytes().is_some());
}

/// A forced choice meets the checks of an automatic one: a forced raw tier that cannot
/// run is refused, and a held copy counts beside a kept result. A list of 2^32 − 1
/// entries has a raw copy where a segment holds it: on 64-bit targets (ADR 0002).
#[test]
fn a_forced_choice_is_checked_as_an_automatic_one() {
    let s = path(1000);
    let bfs = search(0, None, "out");
    let raw = Force {
        tier: Some(Tier::Raw),
        threads: Some(threads(1)),
        ..Force::default()
    };
    let streamed = Force {
        regime: Some(Regime::Streamed),
        ..raw
    };
    let plan = planner::plan(&bfs, &s.graph(), &machine(), &request(PLENTY, streamed)).unwrap();
    assert_eq!(plan.refusal().map(|r| r.error), Some("Unsupported"));
    let mut hub = s.graph();
    hub.max_degree = u32::MAX;
    let plan = planner::plan(&bfs, &hub, &machine(), &request(PLENTY, raw)).unwrap();
    let refused = plan.refusal().map(|r| r.error);
    let expected = cfg!(target_pointer_width = "32").then_some("Unsupported");
    assert_eq!(refused, expected, "{plan:?}");
    let held = planner::Held {
        rep: Rep::Raw,
        bytes: 1000,
        usable: true,
    };
    let mut kept = s.graph();
    kept.kept = true;
    let op = wcc();
    let at = |force, held: Option<planner::Held>| {
        let r = Request {
            held: held.into_iter().collect(),
            ..request(PLENTY, force)
        };
        let plan = planner::plan(&op, &kept, &machine(), &r).unwrap();
        // The ledger's part: the reserve grows with it by its page tables.
        plan.peak_bytes() - plan.reserve()
    };
    assert_eq!(at(raw, Some(held)), at(raw, None) + 1000);
    assert_eq!(
        at(Force::default(), Some(held)),
        at(Force::default(), None) + 1000
    );
}

/// A session that built the raw copy of a path, asked for a BFS on a star, drops the
/// path's copy and gives the star's distances.
#[test]
fn a_session_belongs_to_one_graph() {
    let (p, s) = (path(1000), star(1000));
    let bfs = search(0, None, "out");
    let force = Force {
        threads: Some(threads(2)),
        ..Force::default()
    };
    let raw = Force {
        tier: Some(Tier::Raw),
        ..force
    };
    let mut session = Session::new();
    let _ = planned(&p, &bfs, PLENTY, raw, &mut session);
    assert!(session.raw_bytes().is_some());
    let (plan, got, _) = planned(&s, &bfs, PLENTY, force, &mut session);
    assert!(plan.drops(Rep::Raw) && plan.tier() == Tier::Compressed);
    assert_eq!(got.unwrap(), bits(&s.in_memory(&bfs).unwrap()));
    assert!(session.raw_bytes().is_none());
}

/// A plan sized for serving a kept result serves it from the file, by the lookup it was
/// made with; a plan told of a result that the file does not keep is refused, with
/// nothing reserved.
#[test]
fn a_kept_result_is_served_by_the_lookup_the_plan_was_made_with() {
    let mut s = path(20_001);
    let op = wcc();
    let shape = Shape {
        directed: false,
        in_lists: false,
    };
    let reference = Table::new(op.result(shape), s.in_memory(&op).unwrap(), s.nodes()).unwrap();
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    assert!(run::kept(&s.file, &op, false, s.nodes()).unwrap().is_none());
    s.file = graph_file(&s.out, Some((&op, &reference)));
    assert!(run::kept(&s.file, &op, false, s.nodes()).unwrap().is_some());
    assert!(
        run::kept(&s.file, &kcore(), false, s.nodes())
            .unwrap()
            .is_none()
    );
    let mut graph = s.graph();
    graph.kept = true;
    let heap = s.lists(false);
    let plan = planner::plan(&op, &graph, &machine(), &request(PLENTY, one)).unwrap();
    let served = plan.peak_bytes();
    let plan = planner::plan(&op, &graph, &machine(), &request(served, one)).unwrap();
    assert!(plan.fits() && plan.kept());
    let accountant = Arc::new(Budget::new(served));
    let memory = Memory::from(Arc::clone(&accountant));
    let got = execute(&plan, &heap, &memory, &mut Session::new(), &|_| {}, None).unwrap();
    assert_eq!(bits(&got), bits(&reference));
    // A kept result the file does not hold: refused before any reservation.
    let other = Stored::new(s.out.offsets.clone(), s.out.targets.clone(), false);
    let accountant = Arc::new(Budget::new(served));
    let memory = Memory::from(Arc::clone(&accountant));
    let lists = other.lists(false);
    let refused = execute(&plan, &lists, &memory, &mut Session::new(), &|_| {}, None);
    assert!(matches!(refused, Err(RunError::Refused(_))), "{refused:?}");
    assert_eq!(accountant.peak(), 0);
}
