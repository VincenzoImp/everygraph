use super::*;

// ---- Documents ----------------------------------------------------------------------

#[test]
fn plans_and_refusals_are_valid_against_the_closed_schemas() {
    let s = small();
    let mut m = machine();
    m.memory = Some(SystemMemory::new(
        64_000_000_000,
        16_000_000_000,
        Some(32_000_000_000),
        None,
    ));
    let mut directed = s.graph();
    directed.directed = true;
    let mut kept = s.graph();
    kept.kept = true;
    let raw = Force {
        tier: Some(Tier::Raw),
        ..Force::default()
    };
    for op in operations(7) {
        for (graph, budget, force) in [
            (s.graph(), PLENTY.min(1 << 30), Force::default()),
            (s.graph(), 1 << 30, raw),
            (s.graph(), 100, Force::default()),
            (directed.clone(), 1 << 30, Force::default()),
            (kept.clone(), 1 << 30, Force::default()),
        ] {
            let plan = planner::plan(&op, &graph, &m, &request(budget, force)).unwrap();
            let doc = json(&plan.to_json());
            let high = holders_add_up(&doc, plan.stages(), plan.refusal(), plan.fits());
            assert_eq!(high, plan.high_bytes(), "{doc}");
            let value = plan.peak_bytes();
            let capped = high.unwrap_or(u64::MAX).min(budget).max(value);
            assert_eq!(
                doc["estimate"]["peak_memory_bytes"]["high"], capped,
                "{doc}"
            );
            // The text form is the step table of `explain`.
            let text = plan.to_string();
            assert!(
                text.starts_with(&format!("Plan for {}() on test.eg", op.name())),
                "{text}"
            );
        }
    }
    // The plan of a build, admitted or refused before any work, on integer and text
    // identifiers: its holders are its own, its basis is the sample's, and it reads no
    // graph file.
    for (directed, prefix, budget) in [
        (false, "", 1 << 30),
        (true, "n", 1 << 30),
        (true, "", 40 << 20),
        (false, "n", 1 << 20),
    ] {
        use everygraph_ingest::build::DirectedFrom;
        use everygraph_ingest::hooks::open_with_chunk;
        use everygraph_ingest::text::TextOptions;
        let (text, input) = build_keys(5_000, 1_000, 4_096, directed, prefix);
        let reader =
            open_with_chunk(MemorySource::new(&text[..]), &TextOptions::default(), 4_096).unwrap();
        let site = planner::BuildSite {
            python: "eg.read(\"e.txt\")",
            command: "everygraph ingest e.txt",
            input: std::path::Path::new("e.txt"),
            input_bytes: text.len() as u64,
            layout: reader.layout(),
            kept: &[],
            directed_from: DirectedFrom::Caller,
            scratch: std::path::Path::new("."),
            scratch_from: Origin::Default,
            scratch_storage: Some(Storage {
                memory_backed: false,
                free_bytes: 1 << 40,
            }),
            output: Some(std::path::Path::new("e.eg")),
            output_storage: None,
        };
        let plan = planner::build(&input, &m, &request(budget, Force::default())).unwrap();
        let doc = json(&plan.to_json(&site));
        // The per-node state has no bound before the input is read. Admitted, the build
        // holds its budget until its cut decides it; refused, it needs its largest stage
        // at the least, which is above the budget.
        let high = holders_add_up(&doc, plan.stages(), plan.refusal(), plan.fits());
        assert_eq!(high, None, "{doc}");
        let peak = &doc["estimate"]["peak_memory_bytes"];
        let least = largest_stage(&doc);
        if plan.fits() {
            assert!(least <= budget, "{doc}");
            assert_eq!(
                (&peak["value"], &peak["high"]),
                (&budget.into(), &budget.into())
            );
        } else {
            assert!(least > budget, "{doc}");
            assert_eq!(
                (&peak["value"], &peak["high"]),
                (&least.into(), &least.into())
            );
        }
        for e in ["peak_memory_bytes", "scratch_bytes", "output_bytes"] {
            assert_eq!(doc["estimate"][e]["basis"], "sampled", "{doc}");
        }
        let regime = &doc["regime"];
        assert!(regime["read_mode"].is_null() && regime["read_mode_reason"].is_null());
        assert_eq!(regime["resident_share"], 0);
        assert_eq!(doc["detected"]["edges"]["directed"], directed);
        let kind = if prefix.is_empty() { "integer" } else { "text" };
        assert_eq!(doc["detected"]["ids"]["kind"], kind);
        assert_eq!(doc["fits"], budget == 1 << 30, "{doc}");
    }
}

/// The largest stage of the plan document `doc` at its least: its holders' least added up.
fn largest_stage(doc: &Value) -> u64 {
    let mut sums: BTreeMap<&str, u64> = BTreeMap::new();
    for h in doc["holders"].as_array().unwrap() {
        *sums.entry(h["stage"].as_str().unwrap()).or_default() +=
            h["least_bytes"].as_u64().unwrap();
    }
    sums.into_values().max().unwrap_or(0)
}

/// Checks the plan document `doc` of a plan of `stages`, refused as `refusal`, against
/// the closed plan schema and § 3.6: holders come stage by stage, each stage's name its
/// own; the least of the peak is its largest stage at the least; a refusal is the error
/// document. Returns the largest stage at the most, `None` without a bound.
fn holders_add_up(
    doc: &Value,
    stages: &[Stage],
    refusal: Option<&Refusal>,
    fits: bool,
) -> Option<u64> {
    check_schema("plan:1", doc);
    assert_eq!(doc["fits"], Value::Bool(fits));
    let mut sums: BTreeMap<&str, (u64, Option<u64>)> = BTreeMap::new();
    let mut order: Vec<&str> = doc["holders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["stage"].as_str().unwrap())
        .collect();
    order.dedup();
    let ran: Vec<&str> = stages.iter().map(|s| s.name).collect();
    assert_eq!(order, ran, "{doc}");
    for h in doc["holders"].as_array().unwrap() {
        let (least, most) = sums
            .entry(h["stage"].as_str().unwrap())
            .or_insert((0, Some(0)));
        *least += h["least_bytes"].as_u64().unwrap();
        *most = most.zip(h["most_bytes"].as_u64()).map(|(a, b)| a + b);
    }
    let low = sums.values().map(|s| s.0).max();
    assert_eq!(
        low,
        doc["estimate"]["peak_memory_bytes"]["low"].as_u64(),
        "{doc}"
    );
    match refusal {
        Some(r) => {
            check_schema("error:1", &json(&r.to_json()));
            assert_eq!(doc["refusal"], json(&r.to_json()));
        }
        None => assert!(doc["refusal"].is_null()),
    }
    sums.values().try_fold(0, |high, s| Some(high.max(s.1?)))
}

#[test]
fn a_refusal_states_its_arithmetic() {
    let s = small();
    let op = wcc();
    let plan = planner::plan(&op, &s.graph(), &machine(), &request(10, Force::default())).unwrap();
    let doc = json(&plan.refusal().unwrap().to_json());
    assert_eq!(doc["error"], "InsufficientBudget");
    assert_eq!(doc["arithmetic"]["count"], 7);
    // 7 × 12 bytes, the roots' offsets (24) and one partial value (8): 116 bytes, 16 a
    // node.
    assert_eq!(doc["arithmetic"]["bytes_each"], 16);
    assert_eq!(doc["smallest_budget_bytes"], plan.peak_bytes());
    assert_eq!(doc["changed"], Value::Bool(false));
}

/// Both forms of a plan, whole: the step table of `explain` and the plan document. They
/// predict no time (P-19), name no storage kind, and are valid against the closed plan
/// schema.
#[test]
fn both_forms_of_a_plan_match_the_contract_without_a_predicted_time() {
    let s = small();
    let mut m = machine();
    m.memory = Some(SystemMemory::new(
        64_000_000_000,
        16_000_000_000,
        Some(32_000_000_000),
        None,
    ));
    let one = Force {
        threads: Some(threads(1)),
        ..Force::default()
    };
    let plan = |op, budget| planner::plan(&op, &s.graph(), &m, &request(budget, one)).unwrap();
    let (fits, refused) = (plan(pagerank("full"), 1 << 30), plan(wcc(), 100));
    assert_eq!(
        fits.to_string(),
        "\
Plan for pagerank() on test.eg — damping 0.85, max_iter 100, precision full, tol 0.000001
  fits     peak 18.9 MB of 1.1 GB budget (--memory)
  plan     in memory — the graph fits the memory budget

  1  keep per-node state              memory              248 B
  2  compute ranks                    memory            12.4 kB   at most 101 passes
  3  write the result                 disk                    —

  stages
    pagerank, at its peak                                      18.9 MB
      graph indexes                                              136 B
      strengths                  7 × 8 bytes                      56 B
      ranks                      7 × 24 bytes                    168 B
      node sets                                                   16 B
      partial values                                             ≤ 8 B
      read buffers               1 × 12.4 kB                 ≤ 12.4 kB
      outside the ledger         reserve                       18.9 MB

  why      7 nodes × 35 bytes = 248 B of state
           the edges (20 B) fit the memory budget
  reads    mapped · in place, through the graph file's memory map
  threads  1 · reads: pagerank warmed ahead"
    );
    assert_eq!(
        refused.to_string(),
        "\
Plan for components() on test.eg
  fits     no — needs 18.9 MB, the budget is 100 B

  1  keep per-node state              memory              116 B
  2  join components                  edges from disk   12.4 kB   1 pass
  3  write the result                 disk                    —

  stages
    components, at its peak                                    18.9 MB
      graph indexes                                              136 B
      labels, sizes and numbers                                  108 B
      partial values                                             ≤ 8 B
      read buffers               1 × 12.4 kB                 ≤ 12.4 kB
      outside the ledger         reserve                       18.9 MB

  why      7 nodes × 16 bytes = 116 B of state
           the edges (20 B) stay on disk and are read as needed
  reads    mapped · in place, through the graph file's memory map
  threads  1 · reads: components default read-ahead

  Ways forward:
    --memory 19MB            the smallest budget that works"
    );
    let doc = json(&fits.to_json());
    assert_eq!(
        doc,
        json(
            r#"{"schema":1,"operation":"pagerank",
            "parameters":{"damping":0.85,"max_iter":100,"precision":"full","tol":1e-6},
            "input":null,
            "graph":{"path":"graphs/test.eg","bytes":20,"nodes":7,"edges":14,"directed":false,
                "hints":{"largest_component":null,"levels":null}},
            "detected":null,
            "machine":{"cores":16,"hardware_threads":32,"memory_bytes":32000000000,
                "memory_free_bytes":16000000000,"memory_limit_bytes":32000000000},
            "budget":{"memory_bytes":1073741824,"memory_from":"argument","above_free":false,
                "threads":1,"threads_from":"default"},
            "regime":{"name":"in_memory","reason":"the graph fits the memory budget",
                "working_bytes":20,"ratio":1.862645149230957e-8,"read_mode":"mapped",
                "read_mode_reason":"in place, through the graph file's memory map",
                "resident_share":0},
            "holders":[
                {"name":"graph indexes","stage":"pagerank","least_bytes":136,"most_bytes":136,
                    "elastic":false,"reclaimable":false},
                {"name":"strengths","stage":"pagerank","least_bytes":56,"most_bytes":56,
                    "elastic":false,"reclaimable":false},
                {"name":"ranks","stage":"pagerank","least_bytes":168,"most_bytes":168,
                    "elastic":false,"reclaimable":false},
                {"name":"node sets","stage":"pagerank","least_bytes":16,"most_bytes":16,
                    "elastic":false,"reclaimable":false},
                {"name":"partial values","stage":"pagerank","least_bytes":0,"most_bytes":8,
                    "elastic":false,"reclaimable":false},
                {"name":"read buffers","stage":"pagerank","least_bytes":0,"most_bytes":12424,
                    "elastic":false,"reclaimable":false},
                {"name":"memory outside the ledger","stage":"pagerank","least_bytes":18874369,
                    "most_bytes":18874394,"elastic":false,"reclaimable":false}],
            "steps":[
                {"step":"keep per-node state","where":"memory","memory_bytes":248,"work":null},
                {"step":"compute ranks","where":"memory","memory_bytes":12424,
                    "work":"at most 101 passes"},
                {"step":"write the result","where":"disk","memory_bytes":null,"work":null}],
            "phases":[{"name":"pagerank","kept":false,"regime":"in_memory",
                "bytes_read":{"value":2020,"low":40,"high":2020,"basis":"model"}}],
            "estimate":{
                "peak_memory_bytes":{"value":18887202,"low":18874745,"high":18887202,"basis":"model"},
                "scratch_bytes":{"value":0,"low":0,"high":0,"basis":"exact"},
                "output_bytes":{"value":56,"low":56,"high":56,"basis":"model"}},
            "scratch":{"path":"graphs","from":"default","memory_backed":false,
                "free_bytes":1099511627776},
            "output":{"path":"graphs/test.eg","kind":"result","free_bytes":1099511627776},
            "fits":true,"refusal":null,"measured":null}"#
        )
    );
    for plan in [&fits, &refused] {
        let doc = json(&plan.to_json());
        check_schema("plan:1", &doc);
        if let Some(r) = plan.refusal() {
            check_schema("error:1", &doc["refusal"]);
            assert_eq!(doc["refusal"], json(&r.to_json()));
        }
        assert!(!doc.to_string().contains("seconds"), "{doc}");
    }
    // The closed schema refuses a predicted time.
    let mut timed = doc["estimate"].clone();
    timed["seconds"] = doc["estimate"]["scratch_bytes"].clone();
    assert!(!schema_errors("plan:1#/properties/estimate", &timed).is_empty());
}
