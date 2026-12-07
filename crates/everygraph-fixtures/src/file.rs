/// A graph file holding `lists` as its undirected adjacency, loops kept.
pub fn graph_file(lists: &Plain) -> Writer<Mem> {
    let encoded = encode(&lists.offsets, &lists.targets).unwrap();
    let mut w = Writer::create(Mem::default()).unwrap();
    let record = Provenance {
        engine: "everygraph test".into(),
        operation: "ingest".into(),
        parameters: [("directed", "false"), ("self_loops", "keep")]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
        ..Provenance::default()
    };
    for (name, kind, bytes) in [
        ("adjacency.out.index", Kind::ADJACENCY_INDEX, &encoded.index),
        ("adjacency.out.data", Kind::ADJACENCY_DATA, &encoded.data),
    ] {
        w.add_section(name, kind, bytes, None).unwrap();
    }
    identity::seal(
        &mut w,
        "provenance/ingest",
        record,
        false,
        &Memory::unlimited(),
    )
    .unwrap();
    w.commit().unwrap();
    w
}

