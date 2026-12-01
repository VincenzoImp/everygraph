// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Operations by name (`run`): a result is stored under the graph it was computed on,
//! and served only under its own operation and with one value per node.

#![forbid(unsafe_code)]

use everygraph_core::{Memory, MemorySource};
use everygraph_engine::call;
use everygraph_engine::run::{Column, Lanes, Output, key, run, store, stored};
use everygraph_format::adjacency::encode;
use everygraph_format::container::{Container, ContainerError, Kind, Provenance, Writer};
use everygraph_format::identity;
use everygraph_kernels::edge_map::{Plan, Raw, Settings};
use everygraph_kernels::operation::{Shape, Value};

fn values(output: &Output) -> &[u32] {
    match &output.columns[0].1 {
        Column::U32 { values, .. } => values.as_slice().unwrap(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_result_of_one_graph_is_not_stored_in_another() {
    let (offsets, targets) = ([0, 1, 2], [1, 0]);
    let csr = Raw::new(&offsets, &targets).unwrap();
    let memory = Memory::unlimited();
    let degrees = call("degrees", []).unwrap();
    let output = Plan::with(&csr, &memory, Settings::default(), |plan| {
        run(&degrees, &Lanes::out(&plan, false), &memory)
    })
    .unwrap();
    // A graph file of the lists `targets`, with the identity the build records.
    let file = |targets: &[u32]| {
        let e = encode(&[0, 1, 2], targets).unwrap();
        let mut w = Writer::create(MemorySource::new(Vec::new())).unwrap();
        w.add_section("adjacency.out.index", Kind::ADJACENCY_INDEX, &e.index, None)
            .unwrap();
        w.add_section("adjacency.out.data", Kind::ADJACENCY_DATA, &e.data, None)
            .unwrap();
        let record = Provenance::default();
        identity::seal(&mut w, "p", record, true, &Memory::unlimited()).unwrap();
        w
    };
    let graph = file(&[1, 0]).graph_identity().unwrap();
    // The file was replaced while the run computed: it now holds another graph.
    let mut replaced = file(&[1, 1]);
    let refused = store(
        &mut replaced,
        &degrees,
        graph,
        &Provenance::default(),
        &output,
    );
    assert!(
        matches!(refused, Err(ContainerError::InvalidResult(_))),
        "{refused:?}"
    );
}

#[test]
fn a_stored_result_is_found_under_its_own_operation_only() {
    // The triangle 0 1 2 and the edge 2 3, as symmetric lists.
    let (offsets, targets) = ([0, 2, 4, 7, 8], [1, 2, 0, 2, 0, 1, 3, 2]);
    let csr = Raw::new(&offsets, &targets).unwrap();
    let memory = Memory::unlimited();
    let degrees = call("degrees", []).unwrap();
    let output = Plan::with(&csr, &memory, Settings::default(), |plan| {
        run(&degrees, &Lanes::out(&plan, false), &memory)
    })
    .unwrap();
    assert_eq!(values(&output), [2, 2, 3, 1]);

    let mut writer = Writer::create(MemorySource::new(Vec::new())).unwrap();
    let graph = writer.graph_identity().unwrap();
    store(
        &mut writer,
        &degrees,
        graph,
        &Provenance::default(),
        &output,
    )
    .unwrap();
    writer.commit().unwrap();
    let file = Container::open(writer.into_sink()).unwrap();
    // A result is served only with one value per node.
    assert!(
        stored(&file, &degrees, false, 5, &memory)
            .unwrap()
            .is_none()
    );
    let found = stored(&file, &degrees, false, 4, &memory).unwrap().unwrap();
    assert_eq!(found.columns[0].0, "degree");
    assert_eq!(values(&found), [2, 2, 3, 1]);
    for other in [
        call("kcore", []).unwrap(),
        call("bfs", [("source", Value::Node(0))]).unwrap(),
    ] {
        assert!(stored(&file, &other, false, 4, &memory).unwrap().is_none());
    }
    let damped = |damping, weight| {
        let given = [
            ("damping", Value::Real(damping)),
            ("weight", Value::Choice(weight)),
        ];
        call("pagerank", given).unwrap()
    };
    let graph = file.graph_identity().unwrap();
    let key = |c: everygraph_engine::run::Call| key(&c, graph).unwrap();
    assert_ne!(key(damped(0.85, "pairs")), key(damped(0.5, "pairs")));
    // Counted edges give other ranks; pairs keep the key every earlier version wrote.
    assert_ne!(key(damped(0.85, "edges")), key(damped(0.85, "pairs")));
    assert!(
        !damped(0.85, "pairs")
            .parameters()
            .iter()
            .any(|(name, _)| *name == "weight")
    );
    let strong = call("components", [("strong", Value::Bool(true))]).unwrap();
    assert_ne!(key(strong), key(call("components", []).unwrap()));
    // One table per seed set, and three columns of a directed graph: never kept.
    let seeds = call("pagerank", [("personalize", Value::Nodes(vec![1]))]).unwrap();
    let kept = |c: &everygraph_engine::run::Call, directed| {
        c.result(Shape {
            directed,
            in_lists: directed,
        })
        .stored
    };
    assert!(!kept(&seeds, false) && kept(&damped(0.85, "pairs"), true));
    assert!(kept(&degrees, false) && !kept(&degrees, true));
}
